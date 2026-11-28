use crate::error::{AppError, AppResult};
use crate::git::cli::{build_git_command, decode_bytes};
use crate::git::repo::{is_binary_by_ext_or_header, open_git_repo};
use crate::models::{DiffHunk, DiffLine, DiffPayload, LargeFileChunk};
use git2::{DiffFormat, DiffOptions};
use memmap2::Mmap;
use std::fs::{self, File};
use std::path::Path;
use std::process::Stdio;
use tokio::io::AsyncWriteExt;

pub fn is_image_extension(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".png")
        || lower.ends_with(".jpg")
        || lower.ends_with(".jpeg")
        || lower.ends_with(".gif")
        || lower.ends_with(".webp")
        || lower.ends_with(".bmp")
        || lower.ends_with(".svg")
        || lower.ends_with(".ico")
}

pub fn get_file_diff(
    repo_path: &str,
    file_path: &str,
    staged: bool,
    large_threshold_bytes: u64,
    force_text: bool,
) -> AppResult<DiffPayload> {
    let repo = open_git_repo(repo_path)?;
    let workdir = repo
        .workdir()
        .ok_or_else(|| AppError::InvalidRepo("裸仓库不支持工作区 Diff".into()))?;
    let abs_path = workdir.join(file_path);
    let abs_str = abs_path.to_string_lossy().to_string();
    let file_size = fs::metadata(&abs_path).map(|m| m.len()).unwrap_or(0);
    let is_image = is_image_extension(file_path);

    if !force_text && file_size > large_threshold_bytes {
        return Ok(DiffPayload {
            file_path: file_path.to_string(),
            abs_path: abs_str,
            is_binary: is_binary_by_ext_or_header(&abs_path),
            is_image,
            is_large_file: true,
            file_size,
            additions: 0,
            deletions: 0,
            hunks: Vec::new(),
            raw_unified: String::new(),
        });
    }

    if is_image || (abs_path.is_file() && is_binary_by_ext_or_header(&abs_path)) {
        return Ok(DiffPayload {
            file_path: file_path.to_string(),
            abs_path: abs_str,
            is_binary: true,
            is_image,
            is_large_file: false,
            file_size,
            additions: 0,
            deletions: 0,
            hunks: Vec::new(),
            raw_unified: String::new(),
        });
    }

    let mut opts = DiffOptions::new();
    opts.pathspec(file_path)
        .context_lines(3)
        .include_untracked(true)
        .recurse_untracked_dirs(true)
        .show_untracked_content(true);

    let diff = if staged {
        let head_tree = repo.head().ok().and_then(|h| h.peel_to_tree().ok());
        repo.diff_tree_to_index(head_tree.as_ref(), None, Some(&mut opts))?
    } else {
        repo.diff_index_to_workdir(None, Some(&mut opts))?
    };

    parse_git2_diff(&diff, file_path, &abs_str, file_size, is_image)
}

pub fn parse_git2_diff(
    diff: &git2::Diff,
    file_path: &str,
    abs_path: &str,
    file_size: u64,
    is_image: bool,
) -> AppResult<DiffPayload> {
    let mut header_lines = Vec::new();
    let mut hunks: Vec<DiffHunk> = Vec::new();
    let mut additions = 0usize;
    let mut deletions = 0usize;
    let mut is_binary = false;
    let mut raw_unified = String::new();

    // 收集原始 patch header（diff --git / --- / +++）用于构造合法 Hunk patch
    diff.print(DiffFormat::Patch, |delta, hunk, line| {
        if delta.flags().is_binary() {
            is_binary = true;
            return true;
        }
        let origin = line.origin();
        let text = decode_bytes(line.content());

        if hunk.is_none() && matches!(origin, 'F' | 'H') {
            header_lines.push(text.clone());
        }
        raw_unified.push_str(&match origin {
            '+' | '-' | ' ' => format!("{}{}", origin, text),
            _ => text.clone(),
        });

        match origin {
            'H' => {
                if let Some(h) = hunk {
                    let h_header = decode_bytes(h.header()).trim_end_matches('\n').to_string();
                    hunks.push(DiffHunk {
                        index: hunks.len(),
                        header: h_header,
                        old_start: h.old_start(),
                        old_lines: h.old_lines(),
                        new_start: h.new_start(),
                        new_lines: h.new_lines(),
                        raw_patch: String::new(),
                        lines: Vec::new(),
                    });
                }
            }
            '+' | '-' | ' ' => {
                if origin == '+' {
                    additions += 1;
                } else if origin == '-' {
                    deletions += 1;
                }
                if let Some(current) = hunks.last_mut() {
                    current.lines.push(DiffLine {
                        origin: origin.to_string(),
                        old_lineno: line.old_lineno(),
                        new_lineno: line.new_lineno(),
                        content: text.trim_end_matches(['\r', '\n']).to_string(),
                    });
                }
            }
            _ => {}
        }
        true
    })?;

    // 构造标准可被 `git apply` 识别的每个 Hunk 独立 patch
    let patch_prefix = format!(
        "diff --git a/{p} b/{p}\n--- a/{p}\n+++ b/{p}\n",
        p = file_path
    );
    for h in &mut hunks {
        let mut p = patch_prefix.clone();
        p.push_str(&h.header);
        p.push('\n');
        for l in &h.lines {
            p.push_str(&l.origin);
            p.push_str(&l.content);
            p.push('\n');
        }
        h.raw_patch = p;
    }

    // 处理完全新建的未追踪文本文件（有时 libgit2 不带 diff header 时兜底）
    if hunks.is_empty() && !is_binary && Path::new(abs_path).is_file() && file_size > 0 {
        if let Ok(bytes) = fs::read(abs_path) {
            if !bytes.contains(&0) {
                let text = decode_bytes(&bytes);
                let lines: Vec<DiffLine> = text
                    .lines()
                    .enumerate()
                    .map(|(i, l)| DiffLine {
                        origin: "+".to_string(),
                        old_lineno: None,
                        new_lineno: Some((i + 1) as u32),
                        content: l.to_string(),
                    })
                    .collect();
                let count = lines.len() as u32;
                additions = count as usize;
                let header = format!("@@ -0,0 +1,{} @@", count);
                let mut raw_patch = format!(
                    "diff --git a/{p} b/{p}\nnew file mode 100644\n--- /dev/null\n+++ b/{p}\n{h}\n",
                    p = file_path,
                    h = header
                );
                for l in &lines {
                    raw_patch.push('+');
                    raw_patch.push_str(&l.content);
                    raw_patch.push('\n');
                }
                raw_unified = raw_patch.clone();
                hunks.push(DiffHunk {
                    index: 0,
                    header,
                    old_start: 0,
                    old_lines: 0,
                    new_start: 1,
                    new_lines: count,
                    raw_patch,
                    lines,
                });
            }
        }
    }

    Ok(DiffPayload {
        file_path: file_path.to_string(),
        abs_path: abs_path.to_string(),
        is_binary,
        is_image,
        is_large_file: false,
        file_size,
        additions,
        deletions,
        hunks,
        raw_unified,
    })
}

pub fn read_large_file_chunk(
    abs_path: &str,
    offset: u64,
    length: usize,
) -> AppResult<LargeFileChunk> {
    let file = File::open(abs_path)?;
    let total_size = file.metadata()?.len();
    if offset >= total_size || total_size == 0 {
        return Ok(LargeFileChunk {
            abs_path: abs_path.to_string(),
            offset,
            next_offset: None,
            total_size,
            content: String::new(),
        });
    }

    let mmap = unsafe { Mmap::map(&file)? };
    let start = offset as usize;
    let max_end = (start.saturating_add(length)).min(mmap.len());
    let mut end = max_end;

    // 尽量对齐到 UTF-8 字符边界以及换行符边界，提升阅读体验
    while end > start && end < mmap.len() && (mmap[end] & 0b1100_0000) == 0b1000_0000 {
        end -= 1;
    }
    if end == start {
        end = max_end;
    }

    let content = decode_bytes(&mmap[start..end]);
    let next_offset = if (end as u64) < total_size {
        Some(end as u64)
    } else {
        None
    };

    Ok(LargeFileChunk {
        abs_path: abs_path.to_string(),
        offset,
        next_offset,
        total_size,
        content,
    })
}

pub async fn apply_hunk_patch(
    repo_path: &str,
    raw_patch: &str,
    cached: bool,
    reverse: bool,
) -> AppResult<()> {
    let mut args = vec!["apply", "--unidiff-zero"];
    if cached {
        args.push("--cached");
    }
    if reverse {
        args.push("--reverse");
    }
    args.push("-");

    let mut cmd = build_git_command(Some(repo_path));
    cmd.args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(raw_patch.as_bytes()).await?;
    }
    let output = child.wait_with_output().await?;
    if output.status.success() {
        Ok(())
    } else {
        let err = decode_bytes(&output.stderr);
        Err(AppError::GitCli(format!("Hunk 应用失败: {}", err.trim())))
    }
}

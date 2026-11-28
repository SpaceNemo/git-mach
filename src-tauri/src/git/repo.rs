use crate::error::{AppError, AppResult};
use crate::git::cli::{run_git, run_git_with_progress};
use crate::git::locks::read_locks_map;
use crate::models::{FileStatusEntry, RepoSummary, TaskProgressEvent, WorkspaceStatus};
use git2::{BranchType, Repository, RepositoryState, Status, StatusOptions};
use rayon::prelude::*;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::time::Instant;

pub fn open_git_repo(repo_path: &str) -> AppResult<Repository> {
    Repository::open(repo_path)
        .map_err(|e| AppError::InvalidRepo(format!("{} ({})", repo_path, e.message())))
}

pub fn repo_state_str(state: RepositoryState) -> &'static str {
    match state {
        RepositoryState::Clean => "clean",
        RepositoryState::Merge => "merge",
        RepositoryState::Revert | RepositoryState::RevertSequence => "revert",
        RepositoryState::CherryPick | RepositoryState::CherryPickSequence => "cherry-pick",
        RepositoryState::Bisect => "bisect",
        RepositoryState::Rebase
        | RepositoryState::RebaseInteractive
        | RepositoryState::RebaseMerge => "rebase",
        RepositoryState::ApplyMailbox | RepositoryState::ApplyMailboxOrRebase => "apply-mailbox",
    }
}

pub fn get_repo_summary(repo_path: &str) -> AppResult<RepoSummary> {
    let repo = open_git_repo(repo_path)?;
    let workdir = repo
        .workdir()
        .unwrap_or_else(|| repo.path())
        .to_path_buf();
    let name = workdir
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| repo_path.to_string());

    let is_bare = repo.is_bare();
    let is_detached = repo.head_detached().unwrap_or(false);
    let mut head_branch = "未初始化 (无提交)".to_string();
    let mut head_sha = String::new();
    let mut ahead = 0usize;
    let mut behind = 0usize;

    if let Ok(head) = repo.head() {
        if let Some(oid) = head.target() {
            head_sha = oid.to_string();
        }
        if is_detached {
            let short = if head_sha.len() >= 7 {
                &head_sha[..7]
            } else {
                &head_sha
            };
            head_branch = format!("HEAD ({})", short);
        } else if let Some(shorthand) = head.shorthand() {
            head_branch = shorthand.to_string();
            if let Ok(local_branch) = repo.find_branch(shorthand, BranchType::Local) {
                if let Ok(upstream) = local_branch.upstream() {
                    if let (Some(l_oid), Some(u_oid)) =
                        (local_branch.get().target(), upstream.get().target())
                    {
                        if let Ok((a, b)) = repo.graph_ahead_behind(l_oid, u_oid) {
                            ahead = a;
                            behind = b;
                        }
                    }
                }
            }
        }
    }

    let state = repo.state();
    let repo_state = repo_state_str(state).to_string();

    let mut staged_count = 0usize;
    let mut unstaged_count = 0usize;
    let mut has_conflicts = false;

    if !is_bare {
        let mut opts = StatusOptions::new();
        opts.include_untracked(true)
            .recurse_untracked_dirs(false)
            .include_ignored(false);
        if let Ok(statuses) = repo.statuses(Some(&mut opts)) {
            for entry in statuses.iter() {
                let st = entry.status();
                if st.is_conflicted() {
                    has_conflicts = true;
                }
                if is_staged_status(st) {
                    staged_count += 1;
                }
                if is_unstaged_status(st) || st.is_wt_new() {
                    unstaged_count += 1;
                }
            }
        }
    }

    Ok(RepoSummary {
        path: repo_path.to_string(),
        name,
        head_branch,
        head_sha,
        is_detached,
        is_bare,
        ahead,
        behind,
        repo_state,
        has_conflicts,
        staged_count,
        unstaged_count,
    })
}

pub fn init_repo(path: &str) -> AppResult<RepoSummary> {
    let target = Path::new(path);
    if !target.exists() {
        fs::create_dir_all(target)?;
    }
    Repository::init(target)?;
    get_repo_summary(path)
}

pub async fn clone_repo<F>(
    url: &str,
    dest: &str,
    depth: Option<u32>,
    sparse_paths: Vec<String>,
    task_id: &str,
    mut on_progress: F,
) -> AppResult<RepoSummary>
where
    F: FnMut(TaskProgressEvent),
{
    let dest_path = Path::new(dest);
    if let Some(parent) = dest_path.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent)?;
        }
    }

    let cleaned_sparse: Vec<String> = sparse_paths
        .into_iter()
        .map(|s| s.trim().trim_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let mut args: Vec<String> = vec!["clone".into(), "--progress".into()];
    if let Some(d) = depth {
        if d > 0 {
            args.push("--depth".into());
            args.push(d.to_string());
        }
    }
    if !cleaned_sparse.is_empty() {
        args.push("--filter=blob:none".into());
        args.push("--no-checkout".into());
        args.push("--sparse".into());
    }
    args.push(url.to_string());
    args.push(dest.to_string());

    let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    run_git_with_progress(None, &arg_refs, task_id, "克隆仓库", |ev| {
        on_progress(ev);
    })
    .await?;

    if !cleaned_sparse.is_empty() {
        on_progress(TaskProgressEvent {
            task_id: task_id.to_string(),
            operation: "配置稀疏检出".to_string(),
            progress: Some(90),
            message: "正在应用稀疏检出目录...".to_string(),
            done: false,
        });
        run_git(Some(dest), &["sparse-checkout", "init", "--cone"]).await?;
        let mut set_args = vec!["sparse-checkout", "set"];
        for p in &cleaned_sparse {
            set_args.push(p.as_str());
        }
        run_git(Some(dest), &set_args).await?;
        run_git(Some(dest), &["checkout"]).await?;
        on_progress(TaskProgressEvent {
            task_id: task_id.to_string(),
            operation: "克隆仓库".to_string(),
            progress: Some(100),
            message: "稀疏克隆完成".to_string(),
            done: true,
        });
    }

    get_repo_summary(dest)
}

fn is_staged_status(st: Status) -> bool {
    st.intersects(
        Status::INDEX_NEW
            | Status::INDEX_MODIFIED
            | Status::INDEX_DELETED
            | Status::INDEX_RENAMED
            | Status::INDEX_TYPECHANGE,
    )
}

fn is_unstaged_status(st: Status) -> bool {
    st.intersects(
        Status::WT_MODIFIED
            | Status::WT_DELETED
            | Status::WT_RENAMED
            | Status::WT_TYPECHANGE,
    )
}

fn status_code_staged(st: Status) -> &'static str {
    if st.contains(Status::INDEX_NEW) {
        "added"
    } else if st.contains(Status::INDEX_DELETED) {
        "deleted"
    } else if st.contains(Status::INDEX_RENAMED) {
        "renamed"
    } else if st.contains(Status::INDEX_TYPECHANGE) {
        "typechange"
    } else {
        "modified"
    }
}

fn status_code_unstaged(st: Status) -> &'static str {
    if st.contains(Status::WT_DELETED) {
        "deleted"
    } else if st.contains(Status::WT_RENAMED) {
        "renamed"
    } else if st.contains(Status::WT_TYPECHANGE) {
        "typechange"
    } else {
        "modified"
    }
}

pub fn is_binary_by_ext_or_header(abs_path: &Path) -> bool {
    if let Some(ext) = abs_path.extension().and_then(|e| e.to_str()) {
        let lower = ext.to_ascii_lowercase();
        if matches!(
            lower.as_str(),
            "png"
                | "jpg"
                | "jpeg"
                | "gif"
                | "webp"
                | "bmp"
                | "ico"
                | "icns"
                | "psd"
                | "tga"
                | "dds"
                | "fbx"
                | "glb"
                | "gltf"
                | "obj"
                | "uasset"
                | "umap"
                | "mp3"
                | "wav"
                | "ogg"
                | "mp4"
                | "mov"
                | "avi"
                | "zip"
                | "7z"
                | "rar"
                | "tar"
                | "gz"
                | "exe"
                | "dll"
                | "so"
                | "dylib"
                | "pdb"
                | "pdf"
                | "woff"
                | "woff2"
                | "ttf"
                | "otf"
                | "sqlite"
                | "db"
        ) {
            return true;
        }
    }
    if let Ok(mut f) = File::open(abs_path) {
        let mut buf = [0u8; 512];
        if let Ok(n) = f.read(&mut buf) {
            return buf[..n].contains(&0);
        }
    }
    false
}

struct RawStatusRecord {
    path: String,
    old_path: Option<String>,
    bits: Status,
}

pub fn get_workspace_status(repo_path: &str, large_threshold_bytes: u64) -> AppResult<WorkspaceStatus> {
    let start = Instant::now();
    let repo = open_git_repo(repo_path)?;
    let workdir = repo
        .workdir()
        .ok_or_else(|| AppError::InvalidRepo("裸仓库没有工作区".into()))?
        .to_path_buf();

    let mut opts = StatusOptions::new();
    opts.include_untracked(true)
        .recurse_untracked_dirs(true)
        .renames_head_to_index(true)
        .renames_index_to_workdir(true)
        .include_ignored(false);

    let statuses = repo.statuses(Some(&mut opts))?;
    let locks_map = read_locks_map(repo_path);

    let mut records = Vec::with_capacity(statuses.len());
    for entry in statuses.iter() {
        let Some(path_str) = entry.path() else {
            continue;
        };
        let old_path = entry
            .head_to_index()
            .and_then(|d| d.old_file().path().map(|p| p.to_string_lossy().replace('\\', "/")))
            .or_else(|| {
                entry
                    .index_to_workdir()
                    .and_then(|d| d.old_file().path().map(|p| p.to_string_lossy().replace('\\', "/")))
            });
        records.push(RawStatusRecord {
            path: path_str.replace('\\', "/"),
            old_path: old_path.filter(|op| op != path_str),
            bits: entry.status(),
        });
    }

    // 并行读取文件 Metadata，避免阻塞与大文件全量读取
    let meta_info: Vec<(u64, bool, bool)> = records
        .par_iter()
        .map(|rec| {
            let abs = workdir.join(&rec.path);
            let size = fs::metadata(&abs).map(|m| m.len()).unwrap_or(0);
            let is_large = size > large_threshold_bytes;
            let is_bin = if is_large {
                // 大文件只检查扩展名或前 512 字节
                is_binary_by_ext_or_header(&abs)
            } else if abs.is_file() {
                is_binary_by_ext_or_header(&abs)
            } else {
                false
            };
            (size, is_large, is_bin)
        })
        .collect();

    let mut staged = Vec::new();
    let mut unstaged = Vec::new();
    let mut untracked = Vec::new();
    let mut conflicted = Vec::new();

    for (rec, (size_bytes, is_large_file, is_binary)) in records.into_iter().zip(meta_info) {
        let lock_info = locks_map.get(&rec.path).cloned();
        let st = rec.bits;

        if st.is_conflicted() {
            conflicted.push(FileStatusEntry {
                path: rec.path.clone(),
                old_path: rec.old_path.clone(),
                status: "conflicted".to_string(),
                staged: false,
                unstaged: false,
                untracked: false,
                conflicted: true,
                size_bytes,
                is_large_file,
                is_binary,
                lock_info: lock_info.clone(),
            });
            continue;
        }

        if is_staged_status(st) {
            staged.push(FileStatusEntry {
                path: rec.path.clone(),
                old_path: rec.old_path.clone(),
                status: status_code_staged(st).to_string(),
                staged: true,
                unstaged: false,
                untracked: false,
                conflicted: false,
                size_bytes,
                is_large_file,
                is_binary,
                lock_info: lock_info.clone(),
            });
        }

        if st.is_wt_new() {
            untracked.push(FileStatusEntry {
                path: rec.path.clone(),
                old_path: None,
                status: "untracked".to_string(),
                staged: false,
                unstaged: false,
                untracked: true,
                conflicted: false,
                size_bytes,
                is_large_file,
                is_binary,
                lock_info: lock_info.clone(),
            });
        } else if is_unstaged_status(st) {
            unstaged.push(FileStatusEntry {
                path: rec.path,
                old_path: rec.old_path,
                status: status_code_unstaged(st).to_string(),
                staged: false,
                unstaged: true,
                untracked: false,
                conflicted: false,
                size_bytes,
                is_large_file,
                is_binary,
                lock_info,
            });
        }
    }

    let total_changed = staged.len() + unstaged.len() + untracked.len() + conflicted.len();
    let elapsed_ms = start.elapsed().as_millis() as u64;

    Ok(WorkspaceStatus {
        staged,
        unstaged,
        untracked,
        conflicted,
        total_changed,
        elapsed_ms,
    })
}

pub async fn stage_files(repo_path: &str, paths: Vec<String>) -> AppResult<()> {
    if paths.is_empty() {
        return Ok(());
    }
    let mut args = vec!["add", "-A", "--"];
    let refs: Vec<&str> = paths.iter().map(|s| s.as_str()).collect();
    args.extend(refs);
    run_git(Some(repo_path), &args).await?;
    Ok(())
}

pub async fn stage_all(repo_path: &str) -> AppResult<()> {
    run_git(Some(repo_path), &["add", "-A"]).await?;
    Ok(())
}

pub async fn unstage_files(repo_path: &str, paths: Vec<String>) -> AppResult<()> {
    if paths.is_empty() {
        return Ok(());
    }
    let has_head = open_git_repo(repo_path)
        .map(|r| r.head().is_ok())
        .unwrap_or(false);
    if has_head {
        let mut args = vec!["reset", "HEAD", "--"];
        let refs: Vec<&str> = paths.iter().map(|s| s.as_str()).collect();
        args.extend(refs);
        run_git(Some(repo_path), &args).await?;
    } else {
        let mut args = vec!["rm", "--cached", "-r", "--"];
        let refs: Vec<&str> = paths.iter().map(|s| s.as_str()).collect();
        args.extend(refs);
        run_git(Some(repo_path), &args).await?;
    }
    Ok(())
}

pub async fn unstage_all(repo_path: &str) -> AppResult<()> {
    let has_head = open_git_repo(repo_path)
        .map(|r| r.head().is_ok())
        .unwrap_or(false);
    if has_head {
        run_git(Some(repo_path), &["reset", "HEAD"]).await?;
    } else {
        run_git(Some(repo_path), &["rm", "--cached", "-r", "."]).await?;
    }
    Ok(())
}

pub async fn discard_files(repo_path: &str, paths: Vec<String>, untracked: bool) -> AppResult<()> {
    if paths.is_empty() {
        return Ok(());
    }
    if untracked {
        let workdir = Path::new(repo_path);
        for rel in &paths {
            let full = workdir.join(rel);
            if full.is_dir() {
                fs::remove_dir_all(&full)?;
            } else if full.exists() {
                fs::remove_file(&full)?;
            }
        }
        return Ok(());
    }
    let mut args = vec!["checkout", "--"];
    let refs: Vec<&str> = paths.iter().map(|s| s.as_str()).collect();
    args.extend(refs);
    run_git(Some(repo_path), &args).await?;
    Ok(())
}

pub fn ignore_pattern(repo_path: &str, pattern: &str) -> AppResult<()> {
    let trimmed = pattern.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidArg("忽略规则不能为空".into()));
    }
    let gitignore = Path::new(repo_path).join(".gitignore");
    let existing = if gitignore.exists() {
        fs::read_to_string(&gitignore).unwrap_or_default()
    } else {
        String::new()
    };
    if existing.lines().any(|line| line.trim() == trimmed) {
        return Ok(());
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&gitignore)?;
    if !existing.is_empty() && !existing.ends_with('\n') {
        writeln!(file)?;
    }
    writeln!(file, "{}", trimmed)?;
    Ok(())
}

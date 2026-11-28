use crate::error::{AppError, AppResult};
use crate::models::TaskProgressEvent;
use std::path::Path;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub fn build_git_command(cwd: Option<&str>) -> Command {
    let mut cmd = Command::new("git");
    if let Some(dir) = cwd {
        if !dir.is_empty() && Path::new(dir).exists() {
            cmd.current_dir(dir);
        }
    }
    cmd.env("GIT_TERMINAL_PROMPT", "0");
    cmd.env("LC_ALL", "C.UTF-8");
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

fn combine_git_output(stderr: &str, stdout: &str) -> String {
    let err = stderr.trim();
    let out = stdout.trim();
    match (err.is_empty(), out.is_empty()) {
        (false, false) => format!("{}\n{}", err, out),
        (false, true) => err.to_string(),
        (true, false) => out.to_string(),
        (true, true) => "Git 命令返回非零退出码".to_string(),
    }
}

pub async fn run_git(repo_path: Option<&str>, args: &[&str]) -> AppResult<String> {
    let mut cmd = build_git_command(repo_path);
    cmd.args(args);
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    let output = cmd.output().await?;
    let stdout = decode_bytes(&output.stdout);
    let stderr = decode_bytes(&output.stderr);

    if output.status.success() {
        Ok(stdout)
    } else {
        Err(AppError::GitCli(combine_git_output(&stderr, &stdout)))
    }
}

pub async fn run_git_with_env(
    repo_path: Option<&str>,
    args: &[&str],
    envs: &[(&str, &str)],
) -> AppResult<String> {
    let mut cmd = build_git_command(repo_path);
    cmd.args(args);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    let output = cmd.output().await?;
    let stdout = decode_bytes(&output.stdout);
    let stderr = decode_bytes(&output.stderr);

    if output.status.success() {
        Ok(stdout)
    } else {
        Err(AppError::GitCli(combine_git_output(&stderr, &stdout)))
    }
}

pub async fn run_git_with_progress<F>(
    repo_path: Option<&str>,
    args: &[&str],
    task_id: &str,
    operation: &str,
    mut on_progress: F,
) -> AppResult<String>
where
    F: FnMut(TaskProgressEvent),
{
    let mut cmd = build_git_command(repo_path);
    cmd.args(args);
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    let mut child = cmd.spawn()?;
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let stdout_handle = tokio::spawn(async move {
        let mut buf = Vec::new();
        if let Some(mut out) = stdout {
            let _ = tokio::io::AsyncReadExt::read_to_end(&mut out, &mut buf).await;
        }
        buf
    });

    let mut stderr_lines = Vec::new();
    if let Some(err) = stderr {
        let mut reader = BufReader::new(err);
        let mut line_buf = Vec::new();
        loop {
            line_buf.clear();
            let n = read_until_cr_or_lf(&mut reader, &mut line_buf).await?;
            if n == 0 {
                break;
            }
            let text = decode_bytes(&line_buf).trim().to_string();
            if !text.is_empty() {
                let pct = parse_percentage(&text);
                on_progress(TaskProgressEvent {
                    task_id: task_id.to_string(),
                    operation: operation.to_string(),
                    progress: pct,
                    message: text.clone(),
                    done: false,
                });
                stderr_lines.push(text);
            }
        }
    }

    let status = child.wait().await?;
    let stdout_bytes = stdout_handle.await.unwrap_or_default();
    let stdout_str = decode_bytes(&stdout_bytes);

    if status.success() {
        on_progress(TaskProgressEvent {
            task_id: task_id.to_string(),
            operation: operation.to_string(),
            progress: Some(100),
            message: format!("{}完成", operation),
            done: true,
        });
        Ok(stdout_str)
    } else {
        let err_msg = stderr_lines
            .last()
            .cloned()
            .unwrap_or_else(|| stdout_str.trim().to_string());
        on_progress(TaskProgressEvent {
            task_id: task_id.to_string(),
            operation: operation.to_string(),
            progress: None,
            message: format!("{}失败: {}", operation, err_msg),
            done: true,
        });
        Err(AppError::GitCli(err_msg))
    }
}

async fn read_until_cr_or_lf<R: tokio::io::AsyncBufRead + Unpin>(
    reader: &mut R,
    buf: &mut Vec<u8>,
) -> std::io::Result<usize> {
    let mut total = 0;
    loop {
        let available = reader.fill_buf().await?;
        if available.is_empty() {
            return Ok(total);
        }
        if let Some(pos) = available.iter().position(|&b| b == b'\n' || b == b'\r') {
            buf.extend_from_slice(&available[..pos]);
            let consumed = pos + 1;
            reader.consume(consumed);
            total += consumed;
            return Ok(total);
        } else {
            let len = available.len();
            buf.extend_from_slice(available);
            reader.consume(len);
            total += len;
        }
    }
}

fn parse_percentage(text: &str) -> Option<u8> {
    let bytes = text.as_bytes();
    for (idx, &b) in bytes.iter().enumerate() {
        if b == b'%' && idx > 0 {
            let mut start = idx;
            while start > 0 && bytes[start - 1].is_ascii_digit() {
                start -= 1;
            }
            if start < idx {
                if let Ok(val) = text[start..idx].parse::<u8>() {
                    return Some(val.min(100));
                }
            }
        }
    }
    None
}

pub fn decode_bytes(bytes: &[u8]) -> String {
    if let Ok(s) = std::str::from_utf8(bytes) {
        return s.to_string();
    }
    let (decoded, _, _) = encoding_rs::GB18030.decode(bytes);
    decoded.into_owned()
}

use crate::error::{AppError, AppResult};
use crate::git::cli::run_git;
use crate::models::{AppSettings, CommitTemplate, GitUserConfig, ShortcutBinding};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::{AppHandle, Manager};

pub fn default_settings() -> AppSettings {
    AppSettings {
        theme: "obsidian-mach".to_string(),
        follow_system_theme: false,
        large_file_threshold_mb: 5,
        history_page_size: 150,
        external_diff_tool: String::new(),
        external_merge_tool: String::new(),
        terminal_app: String::new(),
        recent_repos: Vec::new(),
        open_repo_paths: Vec::new(),
        last_active_repo_path: None,
        commit_templates: vec![
            CommitTemplate {
                id: "tpl-feat".to_string(),
                name: "新功能 (feat)".to_string(),
                content: "feat(scope): 简述新增功能\n\n- 详细说明改动背景与实现要点".to_string(),
            },
            CommitTemplate {
                id: "tpl-fix".to_string(),
                name: "缺陷修复 (fix)".to_string(),
                content: "fix(scope): 修复问题描述\n\n原因：\n方案：".to_string(),
            },
            CommitTemplate {
                id: "tpl-perf".to_string(),
                name: "性能优化 (perf)".to_string(),
                content: "perf(scope): 性能优化说明\n\n优化前：\n优化后：".to_string(),
            },
        ],
        shortcuts: vec![
            ShortcutBinding {
                action: "command_palette".to_string(),
                label: "打开命令面板".to_string(),
                keys: "Ctrl+K".to_string(),
            },
            ShortcutBinding {
                action: "refresh".to_string(),
                label: "刷新仓库状态".to_string(),
                keys: "F5".to_string(),
            },
            ShortcutBinding {
                action: "commit".to_string(),
                label: "快捷提交".to_string(),
                keys: "Ctrl+Enter".to_string(),
            },
            ShortcutBinding {
                action: "view_workspace".to_string(),
                label: "切换到工作区".to_string(),
                keys: "Ctrl+1".to_string(),
            },
            ShortcutBinding {
                action: "view_history".to_string(),
                label: "切换到提交历史".to_string(),
                keys: "Ctrl+2".to_string(),
            },
            ShortcutBinding {
                action: "open_settings".to_string(),
                label: "打开设置中心".to_string(),
                keys: "Ctrl+,".to_string(),
            },
        ],
    }
}

fn settings_path(app: &AppHandle) -> AppResult<PathBuf> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| AppError::Task(format!("无法获取配置目录: {}", e)))?;
    if !dir.exists() {
        fs::create_dir_all(&dir)?;
    }
    Ok(dir.join("gitmach-settings.json"))
}

pub fn load_settings(app: &AppHandle) -> AppResult<AppSettings> {
    let path = settings_path(app)?;
    if !path.exists() {
        let def = default_settings();
        let _ = save_settings(app, &def);
        return Ok(def);
    }
    let raw = fs::read_to_string(&path)?;
    let parsed: AppSettings = serde_json::from_str(&raw).unwrap_or_else(|_| default_settings());
    Ok(parsed)
}

pub fn save_settings(app: &AppHandle, settings: &AppSettings) -> AppResult<()> {
    let path = settings_path(app)?;
    let json = serde_json::to_string_pretty(settings)?;
    fs::write(path, json)?;
    Ok(())
}

pub async fn get_git_user_config(
    repo_path: Option<String>,
    scope: &str,
) -> AppResult<GitUserConfig> {
    let scope_flag = if scope == "local" { "--local" } else { "--global" };
    let cwd = if scope == "local" {
        repo_path.as_deref()
    } else {
        None
    };

    let name = run_git(cwd, &["config", scope_flag, "--get", "user.name"])
        .await
        .unwrap_or_default()
        .trim()
        .to_string();
    let email = run_git(cwd, &["config", scope_flag, "--get", "user.email"])
        .await
        .unwrap_or_default()
        .trim()
        .to_string();
    let signing_key = run_git(cwd, &["config", scope_flag, "--get", "user.signingkey"])
        .await
        .unwrap_or_default()
        .trim()
        .to_string();
    let gpg_sign = run_git(cwd, &["config", scope_flag, "--get", "commit.gpgsign"])
        .await
        .unwrap_or_default()
        .trim()
        .eq_ignore_ascii_case("true");

    Ok(GitUserConfig {
        scope: scope.to_string(),
        name,
        email,
        signing_key,
        gpg_sign,
    })
}

pub async fn set_git_user_config(
    repo_path: Option<String>,
    cfg: GitUserConfig,
) -> AppResult<()> {
    let scope_flag = if cfg.scope == "local" {
        "--local"
    } else {
        "--global"
    };
    let cwd = if cfg.scope == "local" {
        repo_path.as_deref()
    } else {
        None
    };

    if !cfg.name.trim().is_empty() {
        run_git(cwd, &["config", scope_flag, "user.name", cfg.name.trim()]).await?;
    }
    if !cfg.email.trim().is_empty() {
        run_git(cwd, &["config", scope_flag, "user.email", cfg.email.trim()]).await?;
    }
    if !cfg.signing_key.trim().is_empty() {
        run_git(
            cwd,
            &["config", scope_flag, "user.signingkey", cfg.signing_key.trim()],
        )
        .await?;
    }
    run_git(
        cwd,
        &[
            "config",
            scope_flag,
            "commit.gpgsign",
            if cfg.gpg_sign { "true" } else { "false" },
        ],
    )
    .await?;

    Ok(())
}

pub fn open_in_explorer(target_path: &str) -> AppResult<()> {
    let path = Path::new(target_path);
    if !path.exists() {
        return Err(AppError::InvalidArg(format!("路径不存在: {}", target_path)));
    }
    #[cfg(target_os = "windows")]
    {
        if path.is_file() {
            Command::new("explorer")
                .arg(format!("/select,{}", target_path))
                .spawn()?;
        } else {
            Command::new("explorer").arg(target_path).spawn()?;
        }
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(target_path).spawn()?;
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open").arg(target_path).spawn()?;
    }
    Ok(())
}

pub fn open_in_terminal(repo_path: &str, terminal_app: Option<String>) -> AppResult<()> {
    let dir = Path::new(repo_path);
    if !dir.exists() {
        return Err(AppError::InvalidArg(format!("仓库路径不存在: {}", repo_path)));
    }
    #[cfg(target_os = "windows")]
    {
        let app = terminal_app.unwrap_or_default();
        let trimmed = app.trim();
        if !trimmed.is_empty() {
            Command::new(trimmed).current_dir(dir).spawn()?;
        } else {
            // 优先使用 Windows Terminal，回退到 PowerShell
            if Command::new("wt")
                .args(["-d", repo_path])
                .spawn()
                .is_err()
            {
                Command::new("cmd")
                    .args(["/C", "start", "powershell", "-NoExit"])
                    .current_dir(dir)
                    .spawn()?;
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        let app = terminal_app.filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "Terminal".to_string());
        Command::new("open").args(["-a", &app, repo_path]).spawn()?;
    }
    #[cfg(target_os = "linux")]
    {
        let app = terminal_app.filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "x-terminal-emulator".to_string());
        Command::new(app).current_dir(dir).spawn()?;
    }
    Ok(())
}

pub async fn open_external_diff(
    repo_path: &str,
    file_path: &str,
    tool_cmd: Option<String>,
) -> AppResult<()> {
    if let Some(tool) = tool_cmd.filter(|s| !s.trim().is_empty()) {
        let abs = Path::new(repo_path).join(file_path);
        Command::new(tool.trim())
            .arg(abs)
            .current_dir(repo_path)
            .spawn()?;
        return Ok(());
    }
    run_git(Some(repo_path), &["difftool", "-y", "--", file_path]).await?;
    Ok(())
}

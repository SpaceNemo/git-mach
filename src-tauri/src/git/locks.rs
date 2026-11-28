use crate::error::{AppError, AppResult};
use crate::models::FileLockEntry;
use chrono::Utc;
use git2::Repository;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

fn locks_file_path(repo_path: &str) -> AppResult<PathBuf> {
    let repo = Repository::open(repo_path)
        .map_err(|e| AppError::InvalidRepo(format!("{}: {}", repo_path, e)))?;
    Ok(repo.path().join("gitmach-locks.json"))
}

pub fn read_locks_map(repo_path: &str) -> HashMap<String, FileLockEntry> {
    let Ok(path) = locks_file_path(repo_path) else {
        return HashMap::new();
    };
    if !path.exists() {
        return HashMap::new();
    }
    let Ok(raw) = fs::read_to_string(path) else {
        return HashMap::new();
    };
    let entries: Vec<FileLockEntry> = serde_json::from_str(&raw).unwrap_or_default();
    entries.into_iter().map(|e| (e.path.clone(), e)).collect()
}

fn write_locks(repo_path: &str, map: &HashMap<String, FileLockEntry>) -> AppResult<()> {
    let path = locks_file_path(repo_path)?;
    let mut list: Vec<&FileLockEntry> = map.values().collect();
    list.sort_by(|a, b| a.path.cmp(&b.path));
    let json = serde_json::to_string_pretty(&list)?;
    fs::write(path, json)?;
    Ok(())
}

pub fn list_file_locks(repo_path: &str) -> AppResult<Vec<FileLockEntry>> {
    let mut list: Vec<FileLockEntry> = read_locks_map(repo_path).into_values().collect();
    list.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(list)
}

pub fn lock_file(
    repo_path: &str,
    file_path: &str,
    owner: Option<String>,
    reason: Option<String>,
) -> AppResult<FileLockEntry> {
    let repo = Repository::open(repo_path)
        .map_err(|e| AppError::InvalidRepo(format!("{}: {}", repo_path, e)))?;
    let default_owner = repo
        .config()
        .ok()
        .and_then(|c| c.get_string("user.name").ok())
        .unwrap_or_else(|| "当前用户".to_string());

    let mut map = read_locks_map(repo_path);
    let entry = FileLockEntry {
        path: file_path.replace('\\', "/"),
        owner: owner.filter(|s| !s.trim().is_empty()).unwrap_or(default_owner),
        reason: reason.unwrap_or_else(|| "二进制资源独占编辑锁".to_string()),
        locked_at: Utc::now().timestamp(),
    };
    map.insert(entry.path.clone(), entry.clone());
    write_locks(repo_path, &map)?;
    Ok(entry)
}

pub fn unlock_file(repo_path: &str, file_path: &str) -> AppResult<()> {
    let norm = file_path.replace('\\', "/");
    let mut map = read_locks_map(repo_path);
    map.remove(&norm);
    write_locks(repo_path, &map)?;
    Ok(())
}

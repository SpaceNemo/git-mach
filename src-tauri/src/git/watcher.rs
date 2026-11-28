use crate::error::{AppError, AppResult};
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

pub struct RepoWatcherState {
    inner: Mutex<Option<WatcherHandle>>,
}

struct WatcherHandle {
    _watcher: RecommendedWatcher,
    stop_flag: Arc<std::sync::atomic::AtomicBool>,
    watched_path: String,
}

impl RepoWatcherState {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(None),
        }
    }

    pub fn watch(&self, app: AppHandle, repo_path: String) -> AppResult<()> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|e| AppError::Task(format!("Watcher 锁失败: {}", e)))?;

        if let Some(ref existing) = *guard {
            if existing.watched_path == repo_path {
                return Ok(());
            }
            existing
                .stop_flag
                .store(true, std::sync::atomic::Ordering::Relaxed);
        }

        let (tx, rx) = mpsc::channel::<notify::Result<Event>>();
        let mut watcher = notify::recommended_watcher(tx)
            .map_err(|e| AppError::Task(format!("创建文件监控失败: {}", e)))?;

        watcher
            .watch(Path::new(&repo_path), RecursiveMode::Recursive)
            .map_err(|e| AppError::Task(format!("监听目录失败: {}", e)))?;

        let stop_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stop_clone = Arc::clone(&stop_flag);
        let watched_repo = repo_path.clone();

        std::thread::spawn(move || {
            let mut last_emit = Instant::now() - Duration::from_secs(5);
            let mut pending = false;

            loop {
                if stop_clone.load(std::sync::atomic::Ordering::Relaxed) {
                    break;
                }
                match rx.recv_timeout(Duration::from_millis(250)) {
                    Ok(Ok(event)) => {
                        let relevant = event.paths.iter().any(|p| {
                            let s = p.to_string_lossy();
                            !s.contains(".git\\objects")
                                && !s.contains(".git/objects")
                                && !s.ends_with(".lock")
                                && !s.contains("gitmach-cp-state")
                        });
                        if relevant {
                            pending = true;
                        }
                    }
                    Ok(Err(_)) => {}
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }

                if pending && last_emit.elapsed() >= Duration::from_millis(450) {
                    pending = false;
                    last_emit = Instant::now();
                    let _ = app.emit("workspace-changed", watched_repo.clone());
                }
            }
        });

        *guard = Some(WatcherHandle {
            _watcher: watcher,
            stop_flag,
            watched_path: repo_path,
        });
        Ok(())
    }

    pub fn unwatch(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            if let Some(ref existing) = *guard {
                existing
                    .stop_flag
                    .store(true, std::sync::atomic::Ordering::Relaxed);
            }
            *guard = None;
        }
    }
}

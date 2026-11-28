use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("无效的 Git 仓库路径: {0}")]
    InvalidRepo(String),

    #[error("Git 底层错误: {0}")]
    Git2(#[from] git2::Error),

    #[error("Git 命令执行失败: {0}")]
    GitCli(String),

    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("序列化错误: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("任务调度失败: {0}")]
    Task(String),

    #[error("无效参数: {0}")]
    InvalidArg(String),
}

#[derive(Debug, Serialize)]
struct SerializedError {
    code: String,
    message: String,
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let code = match self {
            AppError::InvalidRepo(_) => "INVALID_REPO",
            AppError::Git2(_) => "GIT2_ERROR",
            AppError::GitCli(_) => "GIT_CLI_ERROR",
            AppError::Io(_) => "IO_ERROR",
            AppError::Serde(_) => "SERDE_ERROR",
            AppError::Task(_) => "TASK_ERROR",
            AppError::InvalidArg(_) => "INVALID_ARG",
        };
        SerializedError {
            code: code.to_string(),
            message: self.to_string(),
        }
        .serialize(serializer)
    }
}

pub type AppResult<T> = Result<T, AppError>;

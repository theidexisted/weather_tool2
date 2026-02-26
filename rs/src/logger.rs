use chrono::Local;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

static LOG_FILE_PATH: OnceLock<PathBuf> = OnceLock::new();

/// 初始化日志系统，创建日志目录和文件
pub fn init() {
    let temp_dir = std::env::var("TEMP")
        .or_else(|_| std::env::var("TMP"))
        .unwrap_or_else(|_| std::env::temp_dir().to_string_lossy().into_owned());

    let log_dir = PathBuf::from(&temp_dir).join("weather_tool");
    fs::create_dir_all(&log_dir).ok();

    let log_path = log_dir.join("weather_tool.log");
    LOG_FILE_PATH.set(log_path.clone()).ok();

    info(&format!(
        "日志系统初始化完成, 日志文件: {}",
        log_path.display()
    ));
}

/// 获取日志文件路径
pub fn log_file_path() -> Option<&'static PathBuf> {
    LOG_FILE_PATH.get()
}

fn write_log(level: &str, message: &str) {
    let now = Local::now();
    let timestamp = now.format("%Y-%m-%d %H:%M:%S");
    let line = format!("[{}] {}  {}\n", timestamp, level, message);

    // 输出到 stderr（stdout 可能没有，因为是 GUI 子系统）
    eprint!("{}", line);

    if let Some(path) = LOG_FILE_PATH.get() {
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
            let _ = file.write_all(line.as_bytes());
            let _ = file.flush();
        }
    }
}

pub fn info(message: &str) {
    write_log("INFO", message);
}

pub fn warn(message: &str) {
    write_log("WARN", message);
}

pub fn error(message: &str) {
    write_log("ERROR", message);
}

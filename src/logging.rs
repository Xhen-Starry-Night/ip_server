use chrono::{DateTime, Local};
use std::fs::OpenOptions;
use std::io::Write;

// 记录日志的辅助函数
pub fn log_operation(log_file_path: &str, client_ip: &str, operation: &str, details: &str) {
    let local_time: DateTime<Local> = Local::now();
    let log_entry = format!(
        "[{}] IP: {}, Operation: {}, Details: {}\n",
        local_time.format("%Y-%m-%d %H:%M:%S"),
        client_ip,
        operation,
        details
    );

    if let Err(e) = append_to_log_file(log_file_path, &log_entry) {
        eprintln!("Failed to write to log file: {}", e);
    }
}

// 辅助函数：向日志文件追加内容
fn append_to_log_file(log_file_path: &str, content: &str) -> std::io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_file_path)?;
    file.write_all(content.as_bytes())?;
    file.flush()?;
    Ok(())
}

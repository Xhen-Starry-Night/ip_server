mod config;
mod errors;
mod handlers;
mod logging;
mod models;

use crate::config::load_or_create_config;
use crate::errors::AppError;
use crate::handlers::{get_device_ip_handler, health_handler, update_device_ip_handler};
use crate::models::AppState;
use axum::{
    Router,
    routing::{get, post},
};
use clap::Parser;
use dashmap::DashMap;
use std::sync::Arc;

// 定义命令行参数结构体
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// 设置授权码
    #[arg(short = 'a', long = "auth-code")]
    auth_code: Option<String>,

    /// 设置超时时间（秒）
    #[arg(short = 'e', long = "expire-time")]
    expire_time: Option<i32>,

    /// 是否将参数保存到配置文件
    #[arg(long = "save-config", default_value_t = false)]
    save_config: bool,
}

#[tokio::main]
async fn main() -> Result<(), AppError> {
    // 初始化日志系统
    env_logger::init();

    let args = Args::parse();

    // 加载或创建配置
    let app_config = load_or_create_config(args.auth_code, args.expire_time, args.save_config)?;

    // 获取日志文件路径
    let exe_dir = std::env::current_exe()
        .map_err(|_| AppError::ExecutablePathError)?
        .parent()
        .ok_or(AppError::ExecutablePathError)?
        .to_path_buf();
    let log_file_path = exe_dir.join(".log").to_string_lossy().into_owned();

    let config = Arc::new(app_config);
    let map_device_info = Arc::new(DashMap::<String, models::DeviceInfo>::new());

    let app_state = Arc::new(AppState {
        config,
        map_device_info,
        log_file_path,
    });

    let app = Router::new()
        .route("/", get(health_handler))
        .route("/get", post(get_device_ip_handler))
        .route("/update", post(update_device_ip_handler))
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("[::1]:3000")
        .await
        .map_err(|e| AppError::ConfigError(format!("Could not bind to address: {}", e)))?;

    if let Err(e) = axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await
    {
        eprintln!("Server error: {}", e);
    }

    Ok(())
}

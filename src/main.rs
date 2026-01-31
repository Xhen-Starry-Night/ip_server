use axum::{
    Router,
    extract::{ConnectInfo, Json, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use chrono::{DateTime, Local};
use clap::Parser;
use dashmap::DashMap;
use log::{info, warn};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use thiserror::Error;

// 自定义错误类型
#[derive(Error, Debug)]
pub enum AppError {
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("TOML serialization error: {0}")]
    TomlSerializationError(#[from] toml::ser::Error),

    #[error("TOML deserialization error: {0}")]
    TomlDeserializationError(#[from] toml::de::Error),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("Executable path error")]
    ExecutablePathError,

    #[error("Unauthorized access")]
    Unauthorized,

    #[error("Device not found")]
    DeviceNotFound,

    #[error("Device expired")]
    DeviceExpired,

    #[error("Log operation error: {0}")]
    LogOperationError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, error_message) = match self {
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized access"),
            AppError::DeviceNotFound => (StatusCode::NOT_FOUND, "Device not found"),
            AppError::DeviceExpired => (StatusCode::GONE, "Device expired"),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
        };

        (status, error_message).into_response()
    }
}

#[tokio::main]
async fn main() -> Result<(), AppError> {
    // 初始化日志系统
    env_logger::init();

    let args = Args::parse();

    // 获取可执行文件的目录路径
    let exe_dir = std::env::current_exe()
        .map_err(|_| AppError::ExecutablePathError)?
        .parent()
        .ok_or(AppError::ExecutablePathError)?
        .to_path_buf();

    let config_path = exe_dir.join("config.toml");

    // 从配置文件加载配置，如果没有则创建默认配置
    let config_from_file = if !config_path.exists() {
        let basic_config = Config {
            auth_code: "basic_auth_code".to_string(),
            expire_time: 24 * 3600,
        };
        let basic_config_str = toml::to_string(&basic_config)
            .map_err(AppError::TomlSerializationError)?;
        let mut file_config = File::create(&config_path)?;
        file_config.write_all(basic_config_str.as_bytes())?;
        basic_config
    } else {
        let file_config = File::open(&config_path)?;
        let config_str = io::read_to_string(file_config)?;
        toml::from_str(&config_str).map_err(AppError::TomlDeserializationError)?
    };

    // 创建应用使用的配置，优先使用命令行参数，否则使用配置文件中的值
    let app_config = Config {
        auth_code: args.auth_code.unwrap_or(config_from_file.auth_code),
        expire_time: args.expire_time.unwrap_or(config_from_file.expire_time),
    };

    // 如果指定了保存配置，则将当前使用的配置写入配置文件
    if args.save_config {
        let updated_config_str = toml::to_string(&app_config)
            .map_err(AppError::TomlSerializationError)?;
        let mut file_config = File::create(&config_path)?;
        file_config.write_all(updated_config_str.as_bytes())?;
    }

    let config = Arc::new(app_config);
    let map_device_info = Arc::new(DashMap::<String, DeviceInfo>::new());

    let log_file_path = exe_dir.join(".log").to_string_lossy().into_owned();

    let app_state = Arc::new(AppState {
        config,
        map_device_info,
        log_file_path,
    });

    let app = Router::new()
        .route("/", get(handler_get_health))
        .route("/get", post(handler_get_device_ip_with_addr)) // 改为POST请求
        .route("/update", post(handler_update_device_ip))
        .with_state(app_state);
    let listener = tokio::net::TcpListener::bind("[::1]:3000").await
        .map_err(|e| AppError::ConfigError(format!("Could not bind to address: {}", e)))?;
    if let Err(e) = axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await {
        eprintln!("Server error: {}", e);
    }
    Ok(())
}

async fn handler_get_health() -> String {
    "The server is running now.".to_string()
}
async fn handler_get_device_ip_with_addr(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(app_state): State<Arc<AppState>>,
    Json(payload): Json<RequestBodyData>,
) -> Result<String, AppError> {
    // 验证授权码
    if payload.auth_code != app_state.config.auth_code {
        log_operation(&app_state.log_file_path, &addr.ip().to_string(), "GET_IP", &format!("Unauthorized access attempt for device: {}", payload.device_name));
        return Err(AppError::Unauthorized);
    }

    // 获取设备信息
    let device_info = app_state.map_device_info.get(&payload.device_name);
    if device_info.is_none() {
        log_operation(&app_state.log_file_path, &addr.ip().to_string(), "GET_IP", &format!("Device not found: {}", payload.device_name));
        return Err(AppError::DeviceNotFound);
    }

    let device_info = device_info.unwrap();
    let time_now = SystemTime::now();
    let time_now_stamp = time_now.duration_since(UNIX_EPOCH).unwrap().as_secs();

    // 检查是否超时
    if time_now_stamp - device_info.time_stamp > app_state.config.expire_time as u64 {
        // 超时，移除设备并返回错误
        app_state.map_device_info.remove(&payload.device_name);
        log_operation(&app_state.log_file_path, &addr.ip().to_string(), "GET_IP", &format!("Request for device {} timed out", payload.device_name));
        return Err(AppError::DeviceExpired);
    }

    // 设备存在且未超时，返回IP地址
    log_operation(&app_state.log_file_path, &addr.ip().to_string(), "GET_IP", &format!("Successfully retrieved IP for device: {}, IP: {}", payload.device_name, device_info.ipv6_addr));
    Ok(device_info.ipv6_addr.clone())
}
async fn handler_update_device_ip(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(app_state): State<Arc<AppState>>,
    Json(payload): Json<RequestBodyData>,
) -> Result<String, AppError> {
    if payload.auth_code != app_state.config.auth_code {
        log_operation(&app_state.log_file_path, &addr.ip().to_string(), "UPDATE_IP", &format!("Unauthorized update attempt for device: {}", payload.device_name));
        return Err(AppError::Unauthorized);
    }

    // 保存设备名以便后续使用
    let device_name = payload.device_name.clone();
    let time_now = SystemTime::now();
    let time_stamp_now = time_now.duration_since(UNIX_EPOCH).unwrap().as_secs();
    let device_info = DeviceInfo {
        ipv6_addr: addr.ip().to_string(),
        time_stamp: time_stamp_now,
    };

    app_state
        .map_device_info
        .insert(device_name.clone(), device_info);

    log_operation(&app_state.log_file_path, &addr.ip().to_string(), "UPDATE_IP", &format!("Successfully updated IP for device: {}, IP: {}", device_name, addr.ip()));
    Ok("ok".to_string())
}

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

#[derive(Deserialize, Serialize, Clone)]
struct Config {
    auth_code: String,
    expire_time: i32,
}

struct AppState {
    config: Arc<Config>,
    map_device_info: Arc<DashMap<String, DeviceInfo>>,
    log_file_path: String,
}

#[derive(Clone)]
struct DeviceInfo {
    ipv6_addr: String,
    time_stamp: u64,
}

#[derive(Deserialize)]
struct RequestBodyData {
    auth_code: String,
    device_name: String,
}

// 记录日志的辅助函数
fn log_operation(log_file_path: &str, client_ip: &str, operation: &str, details: &str) {
    let local_time: DateTime<Local> = Local::now();
    let log_entry = format!("[{}] IP: {}, Operation: {}, Details: {}\n",
                            local_time.format("%Y-%m-%d %H:%M:%S"), client_ip, operation, details);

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

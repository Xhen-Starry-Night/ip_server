use axum::{
    Router,
    extract::{ConnectInfo, Json, State},
    http::StatusCode,
    routing::{get, post},
};
use clap::Parser;
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io;
use std::io::Write;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // 获取可执行文件的目录路径
    let exe_dir = std::env::current_exe()?
        .parent()
        .ok_or("Unable to determine executable directory")?
        .to_path_buf();

    let config_path = exe_dir.join("config.toml");

    // 从配置文件加载配置，如果没有则创建默认配置
    let config_from_file = if !config_path.exists() {
        let basic_config = Config {
            auth_code: "basic_auth_code".to_string(),
            expire_time: 24 * 3600,
        };
        let basic_config_str = toml::to_string(&basic_config).unwrap();
        let mut file_config = File::create(&config_path)?;
        file_config.write_all(&basic_config_str.into_bytes())?;
        basic_config
    } else {
        let file_config = File::open(&config_path)?;
        let config_str = io::read_to_string(file_config)?;
        toml::from_str(&config_str)?
    };

    // 创建应用使用的配置，优先使用命令行参数，否则使用配置文件中的值
    let app_config = Config {
        auth_code: args.auth_code.unwrap_or(config_from_file.auth_code),
        expire_time: args.expire_time.unwrap_or(config_from_file.expire_time),
    };

    // 如果指定了保存配置，则将当前使用的配置写入配置文件
    if args.save_config {
        let updated_config_str = toml::to_string(&app_config).unwrap();
        let mut file_config = File::create(&config_path)?;
        file_config.write_all(&updated_config_str.into_bytes())?;
    }

    let config = Arc::new(app_config);
    let map_device_info = Arc::new(DashMap::<String, DeviceInfo>::new());

    let app_state = Arc::new(AppState {
        config,
        map_device_info,
    });

    let app = Router::new()
        .route("/", get(handler_get_health))
        .route("/get", post(handler_get_device_ip)) // 改为POST请求
        .route("/update", post(handler_update_device_ip))
        .with_state(app_state);
    let listener = tokio::net::TcpListener::bind("[::1]:3000").await.unwrap();
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
    Ok(())
}

async fn handler_get_health() -> String {
    "The server is running now.".to_string()
}
async fn handler_get_device_ip(
    State(app_state): State<Arc<AppState>>,
    Json(payload): Json<RequestBodyData>,
) -> Result<String, StatusCode> {
    // 验证授权码
    if payload.auth_code != app_state.config.auth_code {
        return Err(StatusCode::UNAUTHORIZED);
    }

    // 获取设备信息
    let device_info = app_state.map_device_info.get(&payload.device_name);
    if device_info.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    let device_info = device_info.unwrap();
    let time_now = SystemTime::now();
    let time_now_stamp = time_now.duration_since(UNIX_EPOCH).unwrap().as_secs();

    // 检查是否超时
    if time_now_stamp - device_info.time_stamp > app_state.config.expire_time as u64 {
        // 超时，移除设备并返回错误
        app_state.map_device_info.remove(&payload.device_name);
        return Err(StatusCode::GONE);
    }

    // 设备存在且未超时，返回IP地址
    Ok(device_info.ipv6_addr.clone())
}
async fn handler_update_device_ip(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(app_state): State<Arc<AppState>>,
    Json(payload): Json<RequestBodyData>,
) -> Result<String, StatusCode> {
    if payload.auth_code != app_state.config.auth_code {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let time_now = SystemTime::now();
    let time_stamp_now = time_now.duration_since(UNIX_EPOCH).unwrap().as_secs();
    let device_info = DeviceInfo {
        ipv6_addr: addr.ip().to_string(),
        time_stamp: time_stamp_now,
    };

    app_state
        .map_device_info
        .insert(payload.device_name, device_info);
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

use crate::errors::AppError;
use crate::logging::log_operation;
use crate::models::{AppState, DeviceInfo, RequestBodyData};
use axum::extract::{ConnectInfo, Json, State};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

pub async fn health_handler() -> String {
    "The server is running now.".to_string()
}

pub async fn get_device_ip_handler(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(app_state): State<Arc<AppState>>,
    Json(payload): Json<RequestBodyData>,
) -> Result<String, AppError> {
    // 验证授权码
    if payload.auth_code != app_state.config.auth_code {
        log_operation(
            &app_state.log_file_path,
            &addr.ip().to_string(),
            "GET_IP",
            &format!(
                "Unauthorized access attempt for device: {}",
                payload.device_name
            ),
        );
        return Err(AppError::Unauthorized);
    }

    // 获取设备信息
    let device_info = app_state.map_device_info.get(&payload.device_name);
    if device_info.is_none() {
        log_operation(
            &app_state.log_file_path,
            &addr.ip().to_string(),
            "GET_IP",
            &format!("Device not found: {}", payload.device_name),
        );
        return Err(AppError::DeviceNotFound);
    }

    let device_info = device_info.unwrap();
    let time_now = SystemTime::now();
    let time_now_stamp = time_now.duration_since(UNIX_EPOCH).unwrap().as_secs();

    // 检查是否超时
    if time_now_stamp - device_info.time_stamp > app_state.config.expire_time as u64 {
        // 超时，移除设备并返回错误
        app_state.map_device_info.remove(&payload.device_name);
        log_operation(
            &app_state.log_file_path,
            &addr.ip().to_string(),
            "GET_IP",
            &format!("Request for device {} timed out", payload.device_name),
        );
        return Err(AppError::DeviceExpired);
    }

    // 设备存在且未超时，返回IP地址
    log_operation(
        &app_state.log_file_path,
        &addr.ip().to_string(),
        "GET_IP",
        &format!(
            "Successfully retrieved IP for device: {}, IP: {}",
            payload.device_name, device_info.ipv6_addr
        ),
    );
    Ok(device_info.ipv6_addr.clone())
}

pub async fn update_device_ip_handler(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(app_state): State<Arc<AppState>>,
    Json(payload): Json<RequestBodyData>,
) -> Result<String, AppError> {
    if payload.auth_code != app_state.config.auth_code {
        log_operation(
            &app_state.log_file_path,
            &addr.ip().to_string(),
            "UPDATE_IP",
            &format!(
                "Unauthorized update attempt for device: {}",
                payload.device_name
            ),
        );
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

    log_operation(
        &app_state.log_file_path,
        &addr.ip().to_string(),
        "UPDATE_IP",
        &format!(
            "Successfully updated IP for device: {}, IP: {}",
            device_name,
            addr.ip()
        ),
    );
    Ok("ok".to_string())
}

use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

// 应用状态结构
pub struct AppState {
    pub config: Arc<Config>,
    pub map_device_info: Arc<DashMap<String, DeviceInfo>>,
    pub log_file_path: String,
}

// 配置结构
#[derive(Deserialize, Serialize, Clone)]
pub struct Config {
    pub auth_code: String,
    pub expire_time: i32,
}

// 设备信息结构
#[derive(Clone)]
pub struct DeviceInfo {
    pub ipv6_addr: String,
    pub time_stamp: u64,
}

// HTTP请求体数据结构
#[derive(Deserialize)]
pub struct RequestBodyData {
    pub auth_code: String,
    pub device_name: String,
}

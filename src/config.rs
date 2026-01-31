use crate::models::Config as AppConfig;
use std::fs::File;
use std::io::{self, Write};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("TOML serialization error: {0}")]
    TomlSerialization(#[from] toml::ser::Error),

    #[error("TOML deserialization error: {0}")]
    TomlDeserialization(#[from] toml::de::Error),

    #[error("Executable path error")]
    ExecutablePath,
}

// 从配置文件加载配置或创建默认配置
pub fn load_or_create_config(
    args_auth_code: Option<String>,
    args_expire_time: Option<i32>,
    save_config: bool,
) -> Result<AppConfig, ConfigError> {
    let exe_dir = std::env::current_exe()
        .map_err(|_| ConfigError::ExecutablePath)?
        .parent()
        .ok_or(ConfigError::ExecutablePath)?
        .to_path_buf();

    let config_path = exe_dir.join("config.toml");

    let config_from_file = if !config_path.exists() {
        let basic_config = AppConfig {
            auth_code: "basic_auth_code".to_string(),
            expire_time: 24 * 3600,
        };
        let basic_config_str =
            toml::to_string(&basic_config).map_err(ConfigError::TomlSerialization)?;
        let mut file_config = File::create(&config_path)?;
        file_config.write_all(basic_config_str.as_bytes())?;
        basic_config
    } else {
        let file_config = File::open(&config_path)?;
        let config_str = io::read_to_string(file_config)?;
        toml::from_str(&config_str).map_err(ConfigError::TomlDeserialization)?
    };

    // 创建应用使用的配置，优先使用命令行参数，否则使用配置文件中的值
    let app_config = AppConfig {
        auth_code: args_auth_code.unwrap_or(config_from_file.auth_code),
        expire_time: args_expire_time.unwrap_or(config_from_file.expire_time),
    };

    // 如果指定了保存配置，则将当前使用的配置写入配置文件
    if save_config {
        let updated_config_str =
            toml::to_string(&app_config).map_err(ConfigError::TomlSerialization)?;
        let mut file_config = File::create(&config_path)?;
        file_config.write_all(updated_config_str.as_bytes())?;
    }

    Ok(app_config)
}

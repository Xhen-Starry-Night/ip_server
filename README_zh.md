# IP服务器

一款基于Rust的轻量级服务器，用于管理和检索设备的IP地址，通过认证API进行访问。

## 功能特性

- **IPv6支持**: 服务器默认监听IPv6地址
- **身份验证**: 所有API端点都需要使用认证码进行身份验证
- **设备跟踪**: 存储和检索设备IP地址，具有自动过期功能
- **RESTful API**: 具有GET/POST端点的简洁API
- **线程安全**: 使用DashMap进行并发访问
- **自包含配置**: 配置文件与可执行文件位于同一目录

## 先决条件

- Rust 2024版本
- Cargo

## 安装

1. 克隆仓库
2. 导航到项目目录
3. 构建项目:

```bash
cargo build --release
```

## 配置

服务器使用 `config.toml` 文件进行配置。该文件位于可执行文件的同一目录中。如果文件不存在，则会使用默认值创建:

```toml
auth_code = "basic_auth_code"
expire_time = 86400  # 24小时，以秒为单位
```

## API端点

### 健康检查

- **GET /** - 检查服务器是否正在运行

响应: `"The server is running now."`

### 更新设备IP

- **POST /update** - 注册或更新设备的IP地址

请求体:
```json
{
  "auth_code": "your_auth_code",
  "device_name": "device_identifier"
}
```

响应: 成功时返回 `"ok"`

状态码:
- 200: 成功
- 401: 无效的认证码

### 获取设备IP

- **POST /get** - 检索设备的IP地址

请求体:
```json
{
  "auth_code": "your_auth_code",
  "device_name": "device_identifier"
}
```

响应: 成功时返回设备的IP地址字符串

状态码:
- 200: 成功，返回IP地址
- 401: 无效的认证码
- 404: 设备未找到
- 410: 设备记录已过期并被删除

## 运行服务器

启动服务器:

```bash
cargo run
```

服务器将在 `[::1]:3000` (IPv6本地主机) 上监听。

示例用法:

```bash
# 更新设备IP
curl -X POST http://[::1]:3000/update \
  -H "Content-Type: application/json" \
  -d '{"auth_code": "basic_auth_code", "device_name": "my_device"}'

# 获取设备IP
curl -X POST http://[::1]:3000/get \
  -H "Content-Type: application/json" \
  -d '{"auth_code": "basic_auth_code", "device_name": "my_device"}'
```

## 架构

服务器使用Axum作为Web框架，Tokio用于异步运行时。设备信息存储在支持线程安全的DashMap中，在检索时进行自动过期检查。配置文件存储在与可执行文件相同的目录中。

## 许可证

MIT许可证
# IP Server

A lightweight Rust-based server for managing and retrieving IP addresses of devices using an authenticated API.

## Features

- **IPv6 Support**: The server listens on IPv6 addresses by default
- **Authentication**: All API endpoints require authentication with an auth code
- **Device Tracking**: Store and retrieve device IP addresses with automatic expiration
- **RESTful API**: Clean API with GET/POST endpoints
- **Thread-safe**: Uses DashMap for concurrent access
- **Self-contained Configuration**: Configuration file located with executable

## Prerequisites

- Rust 2024 Edition
- Cargo

## Installation

1. Clone the repository
2. Navigate to the project directory
3. Build the project:

```bash
cargo build --release
```

## Configuration

The server uses a `config.toml` file for configuration. The file is located in the same directory as the executable. If the file doesn't exist, it will be created with default values:

```toml
auth_code = "basic_auth_code"
expire_time = 86400  # 24 hours in seconds
```

## API Endpoints

### Health Check

- **GET /** - Check if the server is running

Response: `"The server is running now."`

### Update Device IP

- **POST /update** - Register or update a device's IP address

Request body:
```json
{
  "auth_code": "your_auth_code",
  "device_name": "device_identifier"
}
```

Response: `"ok"` on success

Status codes:
- 200: Success
- 401: Invalid auth code

### Get Device IP

- **POST /get** - Retrieve a device's IP address

Request body:
```json
{
  "auth_code": "your_auth_code",
  "device_name": "device_identifier"
}
```

Response: Device's IP address as string on success

Status codes:
- 200: Success, returns IP address
- 401: Invalid auth code
- 404: Device not found
- 410: Device record expired and removed

## Running the Server

Start the server:

```bash
cargo run
```

The server will listen on `[::1]:3000` (IPv6 localhost).

Example usage:

```bash
# Update device IP
curl -X POST http://[::1]:3000/update \
  -H "Content-Type: application/json" \
  -d '{"auth_code": "basic_auth_code", "device_name": "my_device"}'

# Get device IP
curl -X POST http://[::1]:3000/get \
  -H "Content-Type: application/json" \
  -d '{"auth_code": "basic_auth_code", "device_name": "my_device"}'
```

## Architecture

The server uses Axum as the web framework with Tokio for asynchronous runtime. Device information is stored in a thread-safe DashMap with automatic expiration checking on retrieval. Configuration file is stored in the same directory as the executable.

## License

MIT License
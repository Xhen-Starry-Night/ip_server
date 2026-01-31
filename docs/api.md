# API Documentation

This document describes the API endpoints of the IP Server.

## Base URL

The server runs on IPv6 localhost by default:
```
http://[::1]:3000
```

## Authentication

Most endpoints require authentication using an auth code.
The auth code can be specified either in the `config.toml` file or via command line arguments.
The configuration file is located in the same directory as the executable.
Command line arguments take precedence over configuration file values.

## Endpoints

### Health Check

#### GET /

Check if the server is running.

**Response:**
- Status: `200 OK`
- Body: `"The server is running now."`

### Update Device IP

#### POST /update

Register or update a device's IP address. The IP address is automatically captured from the client connection.

**Request:**
```json
{
  "auth_code": "string",
  "device_name": "string"
}
```

- `auth_code`: The authentication code (configured via CLI or `config.toml`)
- `device_name`: A unique identifier for the device

**Response:**
- Status: `200 OK`
- Body: `"ok"`

**Error Response:**
- Status: `401 Unauthorized`
- Body: `"Unauthorized access"`

### Get Device IP

#### POST /get

Retrieve the IP address of a registered device. The server will check if the device exists and if the record has expired.

**Request:**
```json
{
  "auth_code": "string",
  "device_name": "string"
}
```

- `auth_code`: The authentication code (configured via CLI or `config.toml`)
- `device_name`: The identifier of the device

**Response:**
- Status: `200 OK`
- Body: `"IP_ADDRESS"` (as string)

**Error Responses:**
- Status: `401 Unauthorized` - Invalid authentication code
- Status: `404 Not Found` - Device not found
- Status: `410 Gone` - Device record has expired and was removed
- Status: `500 Internal Server Error` - Server-side error

## Data Models

### Config

Configuration loaded from `config.toml` or CLI options:

| Field       | Type    | Description                        |
|-------------|---------|------------------------------------|
| auth_code   | string  | Authentication code                |
| expire_time | integer | Record expiration time in seconds  |

### DeviceInfo

Internal representation of device information:

| Field      | Type    | Description              |
|------------|---------|--------------------------|
| ipv6_addr  | string  | IPv6 address of device   |
| time_stamp | integer | Unix timestamp of update |

### RequestBodyData

Common request body format:

| Field       | Type   | Description                    |
|-------------|--------|--------------------------------|
| auth_code   | string | Authentication code            |
| device_name | string | Unique device identifier       |

## Status Codes

The API uses the following status codes:

| Code | Meaning                      |
|------|------------------------------|
| 200  | Success                      |
| 401  | Unauthorized - Invalid auth code |
| 404  | Not Found - Device not found |
| 410  | Gone - Device record expired |
| 500  | Internal Server Error - General server error |

## Examples

### Register a Device

```bash
curl -X POST http://[::1]:3000/update \
  -H "Content-Type: application/json" \
  -d '{"auth_code": "basic_auth_code", "device_name": "my_device"}'
```

### Retrieve Device IP

```bash
curl -X POST http://[::1]:3000/get \
  -H "Content-Type: application/json" \
  -d '{"auth_code": "basic_auth_code", "device_name": "my_device"}'
```

### Health Check

```bash
curl http://[::1]:3000/
```

## Command Line Options

The server accepts command line arguments that override configuration file settings:

```bash
./ip_server [OPTIONS]
```

Options:
- `-a, --auth-code <AUTH_CODE>`: Set authorization code
- `-e, --expire-time <EXPIRE_TIME>`: Set timeout in seconds
- `--save-config`: Save parameters to config file
- `-h, --help`: Show help information
- `-V, --version`: Show version information

## Logging

The server logs all operations to a `.log` file in the same directory as the executable. Each log entry contains:
- Timestamp of the operation
- Client IP address
- Operation type (GET_IP or UPDATE_IP)
- Detailed operation information

Example log entry:
```
[2026-02-01 01:45:24] IP: ::1, Operation: UPDATE_IP, Details: Successfully updated IP for device: test_device, IP: ::1
```

## Configuration & Deployment

- The `config.toml` file is located in the same directory as the executable
- Device records expire after the time specified in `expire_time` configuration (default: 24 hours)
- Expired records are automatically removed when accessed
- The system does not have rate limiting implemented
- Command-line arguments take precedence over configuration file settings
- The configuration and logging systems are self-contained within the executable's directory
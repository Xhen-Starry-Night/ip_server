# API Documentation

This document describes the API endpoints of the IP Server.

## Base URL

The server runs on IPv6 localhost by default:
```
http://[::1]:3000
```

## Authentication

Most endpoints require authentication using an auth code.
The auth code is specified in the `config.toml` file and must be provided in JSON requests.
The configuration file is located in the same directory as the executable.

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

- `auth_code`: The authentication code (configured in `config.toml`)
- `device_name`: A unique identifier for the device

**Response:**
- Status: `200 OK`
- Body: `"ok"`

**Error Response:**
- Status: `401 Unauthorized`
- Body: Empty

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

- `auth_code`: The authentication code (configured in `config.toml`)
- `device_name`: The identifier of the device

**Response:**
- Status: `200 OK`
- Body: `"IP_ADDRESS"` (as string)

**Error Responses:**
- Status: `401 Unauthorized` - Invalid authentication code
- Status: `404 Not Found` - Device not found
- Status: `410 Gone` - Device record has expired and was removed

## Data Models

### Config

Configuration loaded from `config.toml`:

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

## Configuration & Deployment

- The `config.toml` file is located in the same directory as the executable
- Device records expire after the time specified in `expire_time` configuration (default: 24 hours)
- Expired records are automatically removed when accessed
- The system does not have rate limiting implemented
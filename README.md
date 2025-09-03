# Rust Docker Server

A simple Rust web server built with Axum framework, containerized with Docker.

## Features

- **Health Check Endpoint**: `GET /health` - Returns server status
- **Hello Endpoint**: `GET /hello?name=YourName` - Personalized greeting
- **Echo Endpoint**: `POST /echo` - Echoes back JSON with timestamp
- **CORS Enabled**: Cross-origin requests supported
- **Structured Logging**: Using tracing for observability
- **Docker Ready**: Multi-stage build for optimized images

## Quick Start

### Using Docker Compose (Recommended)

```bash
# Build and run the server
docker-compose up --build

# Run in detached mode
docker-compose up -d --build

# View logs
docker-compose logs -f

# Stop the server
docker-compose down
```

### Using Docker directly

```bash
# Build the image
docker build -t rust-server .

# Run the container
docker run -p 3000:3000 rust-server
```

### Local Development

```bash
# Install dependencies and run
cargo run

# Run with debug logging
RUST_LOG=debug cargo run
```

## API Endpoints

### Health Check
```bash
curl http://localhost:3000/health
```

### Hello World
```bash
# Basic greeting
curl http://localhost:3000/hello

# Personalized greeting
curl "http://localhost:3000/hello?name=John"
```

### Echo Service
```bash
curl -X POST http://localhost:3000/echo \
  -H "Content-Type: application/json" \
  -d '{"message": "Hello Docker!"}'
```

## Environment Variables

- `PORT`: Server port (default: 3000)
- `RUST_LOG`: Logging level (default: info)

## Docker Features

- **Multi-stage build**: Separates build and runtime environments
- **Security**: Runs as non-root user
- **Health checks**: Built-in container health monitoring
- **Optimized size**: Uses slim Debian base image
- **Fast rebuilds**: Cached dependency builds

## Project Structure

```
.
├── src/
│   └── main.rs          # Main application code
├── Cargo.toml           # Rust dependencies
├── Dockerfile           # Multi-stage Docker build
├── docker-compose.yml   # Docker Compose configuration
├── .dockerignore        # Docker build context exclusions
└── README.md           # This file
```

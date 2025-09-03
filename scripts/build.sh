#!/bin/bash

# Build script for Rust Docker server

set -e

echo "🦀 Building Rust Docker Server..."

# Build the Docker image
docker build -t rust-server:latest .

echo "✅ Build completed successfully!"
echo "🚀 To run the server: docker-compose up"

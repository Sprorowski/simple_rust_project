#!/bin/bash

# Test script for the Rust server

set -e

SERVER_URL="http://localhost:3000"

echo "🧪 Testing Rust Docker Server..."

# Test health endpoint
echo "Testing health endpoint..."
curl -f "$SERVER_URL/health" || { echo "❌ Health check failed"; exit 1; }
echo "✅ Health check passed"

# Test hello endpoint
echo "Testing hello endpoint..."
curl -f "$SERVER_URL/hello" || { echo "❌ Hello endpoint failed"; exit 1; }
echo "✅ Hello endpoint passed"

# Test hello with name parameter
echo "Testing hello with name parameter..."
curl -f "$SERVER_URL/hello?name=Docker" || { echo "❌ Hello with name failed"; exit 1; }
echo "✅ Hello with name passed"

# Test echo endpoint
echo "Testing echo endpoint..."
curl -f -X POST "$SERVER_URL/echo" \
  -H "Content-Type: application/json" \
  -d '{"message": "Test message"}' || { echo "❌ Echo endpoint failed"; exit 1; }
echo "✅ Echo endpoint passed"

echo "🎉 All tests passed!"

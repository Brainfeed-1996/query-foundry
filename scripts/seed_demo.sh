#!/bin/bash
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

CSV_FILE="${PROJECT_ROOT}/benchmark_data.csv"
PARQUET_DIR="${PROJECT_ROOT}/data/parquet"

if [ ! -f "$CSV_FILE" ]; then
    echo "Generating benchmark data..."
    python3 "${SCRIPT_DIR}/generate_benchmark_data.py"
fi

echo "Copying CSV to parquet directory..."
mkdir -p "$PARQUET_DIR"
cp "$CSV_FILE" "${PARQUET_DIR}/"

echo "Running demo query..."
curl -X POST http://localhost:8080/query \
    -H "Content-Type: application/json" \
    -d '{"query": "SELECT * FROM users LIMIT 10"}' || echo "Server not running, skipping curl demo"

echo "Done!"
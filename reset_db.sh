#!/usr/bin/env bash
# Destroy and rebuild the database from scratch.
# Use during development / testing — all data is wiped.
set -euo pipefail

DB_PATH="${DATABASE_URL:-sqlite://./data/collection.db}"
DB_FILE="${DB_PATH#sqlite://}"

echo "==> Removing $DB_FILE"
rm -f "$DB_FILE"

echo "==> Running migrations"
sqlx migrate run --database-url "$DB_PATH"

echo "==> Done. Database rebuilt at $DB_FILE"

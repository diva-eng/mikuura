-- L5: persistent login attempt tracking (survives restarts)
CREATE TABLE IF NOT EXISTS login_attempts (
    id           TEXT PRIMARY KEY,
    ip           TEXT NOT NULL,
    attempted_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ','now'))
);
CREATE INDEX IF NOT EXISTS idx_login_attempts_ip_at ON login_attempts (ip, attempted_at);

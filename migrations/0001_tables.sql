-- Mikuura — table definitions (pre-v1.0, no backwards compatibility)
-- Rebuild from scratch: ./reset_db.sh

PRAGMA foreign_keys = ON;

-- ── Users ─────────────────────────────────────────────────────────────────────
CREATE TABLE users (
    id            TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    username      TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    role          TEXT NOT NULL DEFAULT 'user' CHECK(role IN ('admin','user')),
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    updated_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

-- ── Locations ─────────────────────────────────────────────────────────────────
-- Defined before items so items can FK into it.
CREATE TABLE locations (
    id         TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    parent_id  TEXT REFERENCES locations(id) ON DELETE SET NULL,
    name       TEXT NOT NULL,
    code       TEXT UNIQUE,   -- short reference code, e.g. "R1-S2-B3"
    notes      TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

-- ── Item types ────────────────────────────────────────────────────────────────
CREATE TABLE item_types (
    id         TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    name       TEXT NOT NULL UNIQUE,
    slug       TEXT NOT NULL UNIQUE,
    icon       TEXT,
    color      TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

-- field_type has no CHECK — validated at application level so new types
-- (multi-select, url, color, …) never need a schema migration.
CREATE TABLE item_type_fields (
    id         TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    type_id    TEXT    NOT NULL REFERENCES item_types(id) ON DELETE CASCADE,
    key        TEXT    NOT NULL,
    label      TEXT    NOT NULL,
    field_type TEXT    NOT NULL,
    options    TEXT,                      -- JSON array for select / multi-select
    required   INTEGER NOT NULL DEFAULT 0,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    UNIQUE(type_id, key)
);

-- ── Items ─────────────────────────────────────────────────────────────────────
CREATE TABLE items (
    id          TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    type_id     TEXT    NOT NULL REFERENCES item_types(id) ON DELETE RESTRICT,
    name        TEXT    NOT NULL,
    series      TEXT,
    condition   TEXT    NOT NULL CHECK(condition IN ('MINT','GOOD','FAIR','JUNK')),
    box_status  TEXT    NOT NULL DEFAULT 'UNKNOWN',
    source      TEXT,
    price_jpy   INTEGER,
    location_id TEXT    REFERENCES locations(id) ON DELETE SET NULL,
    notes       TEXT,
    asset_tag   TEXT    UNIQUE,
    barcode     TEXT,
    acquired_at TEXT,
    created_at  TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    updated_at  TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

-- ── EAV field values ──────────────────────────────────────────────────────────
CREATE TABLE item_field_values (
    id       TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    item_id  TEXT NOT NULL REFERENCES items(id)            ON DELETE CASCADE,
    field_id TEXT NOT NULL REFERENCES item_type_fields(id) ON DELETE CASCADE,
    value    TEXT,
    UNIQUE(item_id, field_id)
);

-- ── Item images ───────────────────────────────────────────────────────────────
CREATE TABLE item_images (
    id             TEXT    PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    item_id        TEXT    NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    filename       TEXT    NOT NULL,
    thumb_filename TEXT,
    is_primary     INTEGER NOT NULL DEFAULT 0,
    sort_order     INTEGER NOT NULL DEFAULT 0,
    uploaded_at    TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

-- ── Item history / audit log ──────────────────────────────────────────────────
CREATE TABLE item_history (
    id         TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    item_id    TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    field      TEXT NOT NULL,
    old_value  TEXT,
    new_value  TEXT,
    changed_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

-- ── API keys ──────────────────────────────────────────────────────────────────
CREATE TABLE api_keys (
    id           TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    label        TEXT NOT NULL,
    key_hash     TEXT NOT NULL UNIQUE,
    key_prefix   TEXT NOT NULL,        -- display-only (first 9 chars); key_hash is the real unique id
    last_used_at TEXT,
    expires_at   TEXT,                 -- ISO-8601; NULL = never expires
    scope        TEXT NOT NULL DEFAULT 'full',
    created_at   TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

-- ── Backup log ────────────────────────────────────────────────────────────────
CREATE TABLE backup_log (
    id         TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    operation  TEXT    NOT NULL CHECK(operation IN ('EXPORT','IMPORT')),
    filename   TEXT,
    item_count INTEGER,
    notes      TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

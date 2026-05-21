# DIVA COLLECTION MANAGEMENT SYSTEM — SCAFFOLDING PROMPT
# Paste this entire prompt into Claude Code to initialize the project.

---

You are scaffolding a self-hosted collection management system called **Diva CMS**.
Before writing any code, read this entire prompt. Then follow the phases in order.
Do not skip phases. Do not begin a later phase until the current phase is complete and compiles.

---

## PROJECT OVERVIEW

A self-hosted inventory and collection management system for anime figures, Dollfie Dream dolls,
merchandise, and other collectibles. Accessible via browser on LAN, with a REST API for
external clients (mobile apps, kiosk terminals). Single-user initially, login-protected.

---

## TECH STACK — NON-NEGOTIABLE

- **Backend**: Rust, Axum 0.7, Tokio async runtime
- **Database**: SQLite via SQLx 0.8 with compile-time query verification
- **Migrations**: sqlx-cli, versioned `.sql` files in `migrations/`
- **Auth**: JWT via `jsonwebtoken` crate, Argon2 password hashing, API key table for non-browser clients
- **Images**: `image` crate for thumbnail generation, served as Axum static files from `/data/images/`
- **Barcode/QR**: `qrcode` crate for asset tag generation, `rxing` for decode from uploaded images
- **Serialization**: `serde` + `serde_json` throughout
- **Validation**: `validator` crate with derive macros on all request structs
- **API Docs**: `utoipa` + `utoipa-swagger-ui` — all handlers annotated, Swagger UI at `/api/docs`
- **Logging**: `tracing` + `tracing-subscriber` with structured JSON output in release, pretty in dev
- **Error handling**: `anyhow` for internal errors, typed `AppError` enum that serializes to JSON for API responses
- **HTTP client**: `reqwest` for external barcode/JAN product lookup calls
- **Frontend**: SvelteKit static build served by Axum tower-http static file service from `/frontend/dist/`
- **Containerization**: Docker multi-stage build (builder stage → `debian:bookworm-slim` final), Docker Compose with Caddy reverse proxy

---

## DIRECTORY STRUCTURE

Scaffold exactly this layout. Create all files and directories even if initially empty:

```
diva-cms/
├── migrations/
│   ├── 0001_initial.sql
│   ├── 0002_item_types.sql
│   ├── 0003_images.sql
│   └── 0004_api_keys.sql
├── src/
│   ├── main.rs
│   ├── config.rs
│   ├── db.rs
│   ├── errors.rs
│   ├── auth/
│   │   ├── mod.rs
│   │   ├── middleware.rs
│   │   ├── handlers.rs
│   │   └── models.rs
│   ├── models/
│   │   ├── mod.rs
│   │   ├── item.rs
│   │   ├── item_type.rs
│   │   ├── field.rs
│   │   └── image.rs
│   ├── handlers/
│   │   ├── mod.rs
│   │   ├── items.rs
│   │   ├── types.rs
│   │   ├── fields.rs
│   │   ├── images.rs
│   │   ├── lookup.rs
│   │   └── tags.rs
│   ├── services/
│   │   ├── mod.rs
│   │   ├── image.rs
│   │   └── lookup.rs
│   └── router.rs
├── frontend/
│   └── .gitkeep
├── data/
│   └── images/
│       └── .gitkeep
├── Cargo.toml
├── Cargo.lock
├── .env.example
├── Dockerfile
├── docker-compose.yml
├── Caddyfile
├── CLAUDE.md
└── README.md
```

---

## DATABASE SCHEMA

Implement these migrations exactly. Use SQLite-compatible types throughout.

### 0001_initial.sql — Core tables

```sql
CREATE TABLE users (
    id          TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    username    TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    updated_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

CREATE TABLE items (
    id          TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    type_id     TEXT NOT NULL REFERENCES item_types(id) ON DELETE RESTRICT,
    name        TEXT NOT NULL,
    series      TEXT,
    condition   TEXT NOT NULL CHECK(condition IN ('MINT','GOOD','FAIR','JUNK')),
    box_status  TEXT NOT NULL DEFAULT 'UNKNOWN',
    source      TEXT,
    price_jpy   INTEGER,
    location    TEXT,
    notes       TEXT,
    asset_tag   TEXT UNIQUE,
    barcode     TEXT,
    acquired_at TEXT,
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    updated_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

CREATE INDEX idx_items_type_id ON items(type_id);
CREATE INDEX idx_items_asset_tag ON items(asset_tag);
CREATE INDEX idx_items_barcode ON items(barcode);
```

### 0002_item_types.sql — Custom type system with EAV field extensions

```sql
CREATE TABLE item_types (
    id          TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    name        TEXT NOT NULL UNIQUE,
    slug        TEXT NOT NULL UNIQUE,
    icon        TEXT,
    color       TEXT,
    sort_order  INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

-- Custom fields per item type (EAV schema)
CREATE TABLE item_type_fields (
    id          TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    type_id     TEXT NOT NULL REFERENCES item_types(id) ON DELETE CASCADE,
    key         TEXT NOT NULL,
    label       TEXT NOT NULL,
    field_type  TEXT NOT NULL CHECK(field_type IN ('text','number','select','date','bool','textarea')),
    options     TEXT,   -- JSON array of strings for field_type='select'
    required    INTEGER NOT NULL DEFAULT 0,
    sort_order  INTEGER NOT NULL DEFAULT 0,
    UNIQUE(type_id, key)
);

-- Extension values per item per field
CREATE TABLE item_field_values (
    id          TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    item_id     TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    field_id    TEXT NOT NULL REFERENCES item_type_fields(id) ON DELETE CASCADE,
    value       TEXT,
    UNIQUE(item_id, field_id)
);

CREATE INDEX idx_field_values_item ON item_field_values(item_id);

-- Seed default types
INSERT INTO item_types (id, name, slug, icon, sort_order) VALUES
    ('type-figure',  'Scale Figure',    'figure',  '🗿', 1),
    ('type-dd',      'Dollfie Dream',   'dd',      '🎎', 2),
    ('type-merch',   'Merchandise',     'merch',   '🛍', 3),
    ('type-game',    'Game / Media',    'game',    '🎮', 4);

-- Seed Dollfie Dream extended fields
INSERT INTO item_type_fields (type_id, key, label, field_type, required, sort_order) VALUES
    ('type-dd', 'head_type',   'Head Type',     'text',   0, 1),
    ('type-dd', 'body_type',   'Body Type',     'text',   0, 2),
    ('type-dd', 'eyes',        'Eyes',          'text',   0, 3),
    ('type-dd', 'wig',         'Wig',           'text',   0, 4),
    ('type-dd', 'faceup',      'Face-Up Status','select', 0, 5),
    ('type-dd', 'nails',       'Nail Status',   'select', 0, 6);

UPDATE item_type_fields SET options = '["ORIGINAL","CUSTOM DONE","NEEDS REDO","BARE / STRIPPED"]' WHERE key = 'faceup';
UPDATE item_type_fields SET options = '["NOT DONE","PRIMED","PAINTED","SEALED"]'                  WHERE key = 'nails';
```

### 0003_images.sql

```sql
CREATE TABLE item_images (
    id          TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    item_id     TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    filename    TEXT NOT NULL,
    thumb_filename TEXT,
    is_primary  INTEGER NOT NULL DEFAULT 0,
    sort_order  INTEGER NOT NULL DEFAULT 0,
    uploaded_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

CREATE INDEX idx_images_item ON item_images(item_id);
```

### 0004_api_keys.sql

```sql
CREATE TABLE api_keys (
    id          TEXT PRIMARY KEY DEFAULT (lower(hex(randomblob(16)))),
    label       TEXT NOT NULL,
    key_hash    TEXT NOT NULL UNIQUE,
    key_prefix  TEXT NOT NULL,   -- first 8 chars for display, e.g. "diva_abc1"
    last_used_at TEXT,
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);
```

---

## Cargo.toml

```toml
[package]
name    = "diva-cms"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "diva-cms"
path = "src/main.rs"

[dependencies]
axum              = { version = "0.7", features = ["multipart", "macros"] }
tokio             = { version = "1",   features = ["full"] }
tower             = "0.4"
tower-http        = { version = "0.5", features = ["fs", "cors", "compression-gzip", "trace"] }
sqlx              = { version = "0.8", features = ["sqlite", "runtime-tokio", "chrono", "uuid", "migrate"] }
serde             = { version = "1",   features = ["derive"] }
serde_json        = "1"
jsonwebtoken      = "9"
argon2            = "0.5"
uuid              = { version = "1",   features = ["v4"] }
chrono            = { version = "0.4", features = ["serde"] }
image             = { version = "0.25", default-features = false, features = ["jpeg", "png", "webp"] }
qrcode            = "0.14"
rxing             = { version = "0.6", default-features = false }
validator         = { version = "0.18", features = ["derive"] }
utoipa            = { version = "4",   features = ["axum_extras", "chrono", "uuid"] }
utoipa-swagger-ui = { version = "7",   features = ["axum"] }
reqwest           = { version = "0.12", features = ["json"] }
anyhow            = "1"
thiserror         = "1"
tracing           = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
dotenvy           = "0.15"
rand              = "0.8"
hex               = "0.4"

[profile.release]
opt-level = 3
lto       = true
codegen-units = 1
strip     = true
```

---

## API ROUTES

Implement all routes in `src/router.rs`. Group under `/api/v1/`.

```
POST   /api/auth/login              → auth::handlers::login
POST   /api/auth/logout             → auth::handlers::logout
GET    /api/auth/me                 → auth::handlers::me          [auth required]

GET    /api/v1/items                → handlers::items::list       [auth required]
POST   /api/v1/items                → handlers::items::create     [auth required]
GET    /api/v1/items/:id            → handlers::items::get        [auth required]
PUT    /api/v1/items/:id            → handlers::items::update     [auth required]
DELETE /api/v1/items/:id            → handlers::items::delete     [auth required]
GET    /api/v1/items/by-tag/:tag    → handlers::items::by_asset_tag [auth required]
GET    /api/v1/items/by-barcode/:bc → handlers::items::by_barcode [auth required]

GET    /api/v1/types                → handlers::types::list       [auth required]
POST   /api/v1/types                → handlers::types::create     [auth required]
GET    /api/v1/types/:id            → handlers::types::get        [auth required]
PUT    /api/v1/types/:id            → handlers::types::update     [auth required]
DELETE /api/v1/types/:id            → handlers::types::delete     [auth required]

GET    /api/v1/types/:id/fields     → handlers::fields::list      [auth required]
POST   /api/v1/types/:id/fields     → handlers::fields::create    [auth required]
PUT    /api/v1/types/:id/fields/:fid → handlers::fields::update   [auth required]
DELETE /api/v1/types/:id/fields/:fid → handlers::fields::delete   [auth required]

POST   /api/v1/items/:id/images     → handlers::images::upload    [auth required]
DELETE /api/v1/items/:id/images/:iid → handlers::images::delete   [auth required]
PUT    /api/v1/items/:id/images/:iid/primary → handlers::images::set_primary [auth required]

GET    /api/v1/lookup/barcode/:code → handlers::lookup::by_barcode [auth required]
GET    /api/v1/lookup/jan/:jan      → handlers::lookup::by_jan    [auth required]

GET    /api/v1/tags/:id/qr          → handlers::tags::qr_svg      [auth required]
GET    /api/v1/tags/:id/barcode     → handlers::tags::barcode_svg [auth required]

GET    /api/v1/keys                 → auth::handlers::list_keys   [auth required]
POST   /api/v1/keys                 → auth::handlers::create_key  [auth required]
DELETE /api/v1/keys/:id             → auth::handlers::delete_key  [auth required]

GET    /api/docs                    → utoipa swagger ui (no auth)
GET    /health                      → { "status": "ok" }          (no auth)

GET    /*                           → serve frontend/dist/ static files, fallback to index.html
```

---

## AUTH DESIGN

### JWT (browser sessions)
- Login: POST username/password → verify Argon2 hash → issue JWT (24h expiry) in `HttpOnly; SameSite=Strict` cookie
- Middleware: extract JWT from cookie → validate → inject `AuthUser` into request extensions
- Logout: clear cookie

### API Keys (programmatic access)
- Format: `diva_<random 32 hex chars>` — prefix `diva_` for easy identification
- Store: SHA-256 hash of full key in `api_keys.key_hash`, first 8 chars in `key_prefix` for display
- On create: return the full key ONCE — never stored in plaintext
- Auth middleware: check `Authorization: Bearer <key>` header → SHA-256 hash → lookup in DB
- Both JWT and API key middleware inject the same `AuthUser` type so handlers are auth-method-agnostic

---

## REQUEST / RESPONSE MODELS

Implement these Rust structs in `src/models/`. Derive `serde::Serialize`, `serde::Deserialize`,
`utoipa::ToSchema`, and `validator::Validate` where appropriate.

### Item
```rust
pub struct CreateItemRequest {
    pub name:        String,       // validate: length(min=1, max=500)
    pub type_id:     String,
    pub series:      Option<String>,
    pub condition:   Condition,    // enum: Mint, Good, Fair, Junk
    pub box_status:  String,
    pub source:      Option<String>,
    pub price_jpy:   Option<i64>,
    pub location:    Option<String>,
    pub notes:       Option<String>,
    pub barcode:     Option<String>,
    pub acquired_at: Option<String>,
    pub field_values: HashMap<String, serde_json::Value>, // key → value for EAV fields
}

pub struct ItemResponse {
    // all Item DB fields +
    pub item_type:    ItemTypeResponse,
    pub field_values: Vec<FieldValueResponse>,
    pub images:       Vec<ImageResponse>,
}
```

### Pagination
All list endpoints accept `?page=1&per_page=50&search=&type_id=&condition=&sort=name&order=asc`
and return:
```rust
pub struct PaginatedResponse<T> {
    pub data:       Vec<T>,
    pub total:      i64,
    pub page:       i64,
    pub per_page:   i64,
    pub total_pages: i64,
}
```

---

## CONFIG

`src/config.rs` — load from environment via `dotenvy`:

```rust
pub struct Config {
    pub database_url:     String,  // e.g. sqlite:///data/collection.db
    pub jwt_secret:       String,  // min 32 chars, panic if shorter
    pub data_dir:         PathBuf, // /data — images stored here
    pub host:             String,  // default: 0.0.0.0
    pub port:             u16,     // default: 3000
    pub log_level:        String,  // default: info
    pub admin_username:   String,  // for first-run seed
    pub admin_password:   String,  // hashed and inserted into users on first run if table empty
}
```

`.env.example`:
```
DATABASE_URL=sqlite:///data/collection.db
JWT_SECRET=change-me-to-a-random-32-char-string-minimum
DATA_DIR=/data
HOST=0.0.0.0
PORT=3000
LOG_LEVEL=info
ADMIN_USERNAME=admin
ADMIN_PASSWORD=changeme
```

---

## ERROR HANDLING

`src/errors.rs` — typed error enum that implements `IntoResponse`:

```rust
pub enum AppError {
    NotFound(String),
    Unauthorized,
    Forbidden,
    ValidationError(validator::ValidationErrors),
    DatabaseError(sqlx::Error),
    InternalError(anyhow::Error),
    Conflict(String),
}
```

All errors serialize to:
```json
{ "error": "NOT_FOUND", "message": "Item with id xyz not found" }
```

---

## IMAGE HANDLING

In `src/services/image.rs`:
- Accept multipart upload, validate mime type (jpeg/png/webp only), max 20MB
- Save original to `{data_dir}/images/{item_id}/{uuid}.{ext}`
- Generate thumbnail (max 400×400, preserve aspect ratio) to `{data_dir}/images/{item_id}/thumb_{uuid}.{ext}`
- Return both paths relative to data_dir for storage in DB
- Serve via Axum tower-http `ServeDir` at `/images/*path`

---

## BARCODE LOOKUP SERVICE

`src/services/lookup.rs` — external product lookup:

```rust
pub struct ProductInfo {
    pub name:         Option<String>,
    pub series:       Option<String>,
    pub manufacturer: Option<String>,
    pub image_url:    Option<String>,
    pub source:       String,   // "openfoodfacts" | "barcodelookup" | "unknown"
}
```

Try in order:
1. `https://world.openfoodfacts.org/api/v0/product/{barcode}.json`
2. If not found, return empty `ProductInfo` with `source: "unknown"` — do not error

---

## DOCKER

### Dockerfile — multi-stage:
```dockerfile
FROM rust:1.82-bookworm AS builder
WORKDIR /app
# cache dependencies layer first
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main(){}" > src/main.rs
RUN cargo build --release
RUN rm src/main.rs
# build real source
COPY src ./src
COPY migrations ./migrations
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/diva-cms .
COPY migrations ./migrations
VOLUME ["/data", "/app/frontend/dist"]
EXPOSE 3000
CMD ["./diva-cms"]
```

### docker-compose.yml:
```yaml
services:
  api:
    build: .
    restart: unless-stopped
    volumes:
      - ./data:/data
      - ./frontend/dist:/app/frontend/dist
    env_file: .env
    expose:
      - "3000"

  caddy:
    image: caddy:2-alpine
    restart: unless-stopped
    ports:
      - "80:80"
      - "443:443"
    volumes:
      - ./Caddyfile:/etc/caddy/Caddyfile
      - caddy_data:/data
      - caddy_config:/config
    depends_on:
      - api

volumes:
  caddy_data:
  caddy_config:
```

### Caddyfile:
```
:80 {
    reverse_proxy api:3000
}
```

---

## CLAUDE.md

Generate a `CLAUDE.md` at the project root with:
- Build command: `cargo build`
- Run command: `cargo run` (requires `.env`)
- Test command: `cargo test`
- Migration command: `sqlx migrate run --database-url $DATABASE_URL`
- Key architectural decisions made in this scaffold (EAV pattern, JWT+API key dual auth, SQLite first)
- Coding conventions: all handlers return `Result<impl IntoResponse, AppError>`, use `?` for propagation,
  no `unwrap()` in non-test code, all public types derive `utoipa::ToSchema`
- File structure notes
- Known TODOs for Phase 2 (SvelteKit frontend wiring, barcode scanner browser input, iOS companion API)

---

## PHASE ORDER — FOLLOW THIS SEQUENCE

**Phase 1 — Skeleton**
Scaffold all files and directories. Implement `main.rs` with Axum server startup,
config loading, SQLx pool init, migration runner, and a `/health` endpoint.
Run `cargo build`. Fix all compiler errors. Do not proceed until it compiles and
`curl localhost:3000/health` returns `{"status":"ok"}`.

**Phase 2 — Migrations + DB layer**
Write all four migration files. Implement `src/db.rs` pool setup.
Run `sqlx migrate run`. Verify all tables exist with `sqlite3 data/collection.db ".tables"`.

**Phase 3 — Auth**
Implement login, JWT cookie issuance, auth middleware, logout, and `/api/auth/me`.
Write a test that logs in and calls `/api/auth/me`. Fix until passing.

**Phase 4 — Item Types CRUD**
Implement `handlers/types.rs` and `handlers/fields.rs` with full CRUD.
Test creating a type and adding a custom field via curl. Fix until working.

**Phase 5 — Items CRUD**
Implement `handlers/items.rs`. Items must include EAV field values in all GET responses.
Test creating a DD item with `field_values`. Verify field values round-trip correctly.

**Phase 6 — Images**
Implement upload, thumbnail generation, delete, set-primary.
Test uploading a JPEG. Verify thumbnail exists on disk. Verify `/images/` serves it.

**Phase 7 — Asset Tags + Barcode Lookup**
Implement QR code generation (SVG output), barcode SVG generation for asset tags,
and the external barcode lookup service.

**Phase 8 — API Keys + Swagger**
Implement API key create/list/delete. Wire up utoipa with all handlers annotated.
Verify Swagger UI loads at `/api/docs`.

**Phase 9 — Hardening**
- Add `tower_http::limit::RequestBodyLimitLayer` (50MB max)
- Add `tower_http::cors::CorsLayer` configured from env
- Ensure all inputs are validated before DB writes
- Add structured tracing spans to all handlers
- Write `README.md` with full setup instructions

---

## CONSTRAINTS

- No `unwrap()` or `expect()` outside of tests. Use `?` and `AppError`.
- All DB queries use SQLx compile-time macros (`query!`, `query_as!`) where possible.
- IDs are UUID v4 strings, not integers.
- All timestamps are ISO 8601 strings stored as TEXT in SQLite.
- Pagination is required on all list endpoints — never return unbounded results.
- Image filenames must be UUIDs, never user-supplied filenames, to prevent path traversal.
- The `/api/docs` Swagger endpoint requires no auth (it's documentation).
- The `/health` endpoint requires no auth.
- All other `/api/` routes require auth (JWT cookie OR `Authorization: Bearer <api_key>`).
- Static file serving for the frontend is a catch-all after all API routes.

---

Begin with Phase 1. State clearly when each phase is complete before starting the next.

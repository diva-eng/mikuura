# Mikuura — Developer Reference

## Commands

```bash
cargo build                                          # compile
cargo run                                            # run (requires .env)
cargo test                                           # run tests
sqlx migrate run --database-url $DATABASE_URL        # apply migrations
sqlx migrate add <name>                              # create new migration
cargo sqlx prepare                                   # regenerate offline query cache (after schema changes)
```

## Environment

Copy `.env.example` to `.env` before first run.
`JWT_SECRET` must be >= 32 characters — process panics at startup otherwise.
`DATABASE_URL` must be a writable SQLite path, e.g. `sqlite://./data/collection.db`.

## What This Is

Personal collection management system for: scale figures, Dollfie Dream dolls/outfits/wigs/accessories,
CDs, Blu-rays, video games, game consoles, software, books/manga, merchandise, electronics.

- DOS/terminal-style browser UI — keyboard navigable, no icons, monospace, ASCII box characters
- Self-hosted on LAN, HTTPS via Caddy
- REST API for external clients (mobile, kiosk)
- Single-user; login protected

## Architecture

**EAV for custom fields** — `item_type_fields` defines schema per type; `item_field_values` stores values.
Allows adding fields per collection type (e.g. skin tone for DD dolls, catalog number for CDs) without migrations.

**Dual auth** — JWT cookie (browser, 24 h) + Bearer API key (programmatic).
Both inject `AuthUser` so handlers are auth-method-agnostic.
API key format: `miku_<32 hex chars>`, stored as SHA-256 hash.
Asset tag format: `MIKU-<8 hex chars>`, auto-assigned on item creation.

**Lookup stub** — `src/services/lookup.rs` returns empty `ProductInfo` with `source: "not_configured"`.
Wire in a real barcode/JAN API (GS1, Barcodelookup, custom scraper) when needed — handler interface is stable.

**HTTPS** — Caddy handles TLS termination. Edit `Caddyfile` to set your LAN hostname.
For internal-only cert: `tls internal`. For a real domain: Caddy auto-provisions Let's Encrypt.

**Backup** — `GET /api/v1/backup/export` streams a full JSON snapshot.
`POST /api/v1/backup/import` restores it (wipes current data first — use with care).

**Locations** — Hierarchical: Room > Shelf/Cabinet > Box/Drawer.
`GET /api/v1/locations/tree` returns nested structure.

**Statistics** — `GET /api/v1/stats` returns item counts, values, condition breakdown.

## File Structure

```
src/
  main.rs            startup: config, pool, migrations, admin seed, serve
  config.rs          Config struct from env via dotenvy
  db.rs              SqlitePool init
  errors.rs          AppError enum -> JSON IntoResponse
  router.rs          all routes + SwaggerUI + security headers
  auth/
    models.rs        AuthUser, Claims, ApiKey, request/response types
    middleware.rs    JWT cookie + Bearer API key auth
    handlers.rs      login, logout, me, API key CRUD
  models/
    item.rs          Item, CreateItemRequest, ItemResponse, PaginatedResponse
    item_type.rs     ItemType, CreateItemTypeRequest
    field.rs         ItemTypeField, FieldValueResponse, CreateFieldRequest
    image.rs         ItemImage, ImageResponse
  handlers/
    items.rs         CRUD + by_asset_tag + by_barcode
    types.rs         item type CRUD
    fields.rs        custom field CRUD per type
    images.rs        upload, delete, set_primary
    lookup.rs        barcode/JAN lookup (currently stubbed)
    tags.rs          QR + barcode SVG generation
    locations.rs     location CRUD + tree view
    stats.rs         collection statistics
    backup.rs        JSON export / import
  services/
    image.rs         multipart save + thumbnail (max 400x400)
    lookup.rs        external barcode lookup stub
migrations/
  0001_initial.sql       users, items
  0002_item_types.sql    item_types, EAV tables, seeds (13 types, no emoji)
  0003_images.sql        item_images
  0004_api_keys.sql      api_keys
  0005_locations.sql     locations (hierarchical)
  0006_backups.sql       backup_log
```

## API Routes Summary

```
POST   /api/auth/login
POST   /api/auth/logout
GET    /api/auth/me                      [auth]

GET    /api/v1/items                     [auth] ?page,per_page,search,type_id,condition
POST   /api/v1/items                     [auth]
GET    /api/v1/items/:id                 [auth]
PUT    /api/v1/items/:id                 [auth]
DELETE /api/v1/items/:id                 [auth]
GET    /api/v1/items/by-tag/:tag         [auth]
GET    /api/v1/items/by-barcode/:bc      [auth]

GET    /api/v1/types                     [auth]
POST   /api/v1/types                     [auth]
GET    /api/v1/types/:id                 [auth]
PUT    /api/v1/types/:id                 [auth]
DELETE /api/v1/types/:id                 [auth]

GET    /api/v1/types/:id/fields          [auth]
POST   /api/v1/types/:id/fields          [auth]
PUT    /api/v1/types/:id/fields/:fid     [auth]
DELETE /api/v1/types/:id/fields/:fid     [auth]

POST   /api/v1/items/:id/images          [auth] multipart, max 20MB, JPEG/PNG/WebP
DELETE /api/v1/items/:id/images/:iid     [auth]
PUT    /api/v1/items/:id/images/:iid/primary [auth]

GET    /api/v1/lookup/barcode/:code      [auth] (stubbed)
GET    /api/v1/lookup/jan/:jan           [auth] (stubbed)

GET    /api/v1/tags/:id/qr               [auth] -> SVG
GET    /api/v1/tags/:id/barcode          [auth] -> SVG

GET    /api/v1/locations                 [auth]
GET    /api/v1/locations/tree            [auth]
POST   /api/v1/locations                 [auth]
PUT    /api/v1/locations/:id             [auth]
DELETE /api/v1/locations/:id             [auth]

GET    /api/v1/stats                     [auth]

GET    /api/v1/backup/export             [auth] -> JSON download
POST   /api/v1/backup/import             [auth] DESTRUCTIVE — wipes and restores

GET    /api/v1/keys                      [auth]
POST   /api/v1/keys                      [auth]
DELETE /api/v1/keys/:id                  [auth]

GET    /api/docs                         swagger UI (no auth)
GET    /health                           (no auth)
GET    /*                                SvelteKit SPA fallback
```

## Coding Conventions

- All handlers return `Result<impl IntoResponse, AppError>` — use `?` everywhere, no `unwrap()`
- SQLx compile-time macros with `!` column overrides for SQLite NOT NULL TEXT columns
- IDs are UUID v4 strings; timestamps are ISO 8601 TEXT
- Image filenames are UUID-based (never user-supplied) to prevent path traversal
- Pagination required on all list endpoints

## Frontend (TODO)

SvelteKit with `adapter-static`. UI requirements:
- DOS/terminal aesthetic: black background, green/amber phosphor text, monospace font
- ASCII box-drawing characters for borders and panels (no CSS shadows/gradients)
- Full keyboard navigation: arrow keys, Tab, Enter, Esc, function keys F1-F10
- No icons, no emoji, no images in UI chrome
- Camera integration for asset tag scanning (html5-qrcode or ZXing WASM)
- Quick search bar always accessible (F3 or /)

## Phase TODO

- [ ] SvelteKit frontend (DOS terminal UI)
- [ ] Camera-based QR/barcode scanning for asset tag lookup
- [ ] Rate limiting (tower_governor or similar)
- [ ] Wire lookup service to real barcode API
- [ ] iOS / Android companion app using Bearer API key auth
- [ ] FTS5 full-text search on items
- [ ] Bulk CSV import
- [ ] Password change endpoint

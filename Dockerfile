# ── Stage 1: Build SvelteKit frontend ────────────────────────────────────────
FROM node:22-alpine AS frontend-builder
WORKDIR /app/frontend

# Install dependencies first (better layer caching)
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci

# Build static site
COPY frontend ./
RUN npm run build

# ── Stage 2: Build Rust backend ───────────────────────────────────────────────
FROM rust:1.82-bookworm AS backend-builder
WORKDIR /app

# Cache dependency compilation separately from source changes
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main(){}" > src/main.rs
ENV SQLX_OFFLINE=true
RUN cargo build --release
RUN rm -f src/main.rs

# Build the real binary
COPY .sqlx ./.sqlx
COPY src ./src
COPY migrations ./migrations
RUN touch src/main.rs && cargo build --release

# ── Stage 3: Minimal runtime image ───────────────────────────────────────────
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libssl3 wget \
    && rm -rf /var/lib/apt/lists/*

# Non-root user for security
RUN useradd --system --no-create-home --shell /sbin/nologin mikuura

WORKDIR /app

COPY --from=backend-builder --chown=mikuura:mikuura /app/target/release/mikuura ./
COPY --from=backend-builder --chown=mikuura:mikuura /app/migrations ./migrations
COPY --from=frontend-builder --chown=mikuura:mikuura /app/frontend/dist ./frontend/dist

# Persistent data directory — mount a volume here in production
RUN mkdir -p /data && chown mikuura:mikuura /data
VOLUME ["/data"]

USER mikuura
EXPOSE 3000

HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD wget -qO- http://localhost:3000/health || exit 1

CMD ["./mikuura"]

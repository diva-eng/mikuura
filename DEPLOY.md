# Mikuura — Deployment Guide

## Prerequisites

- Docker 24+ and Docker Compose v2, **or** a Kubernetes cluster (k3s, k8s, etc.)
- A LAN hostname or public domain pointing at the host

---

## Docker Compose (recommended for home servers / LAN)

### 1. Configure environment

```bash
cp .env.example .env
```

Edit `.env` — the values that **must** be changed before first run:

| Variable | Description |
|---|---|
| `JWT_SECRET` | Random string, minimum 32 characters |
| `ADMIN_PASSWORD` | Initial admin password (changed in the UI afterwards) |
| `CORS_ORIGINS` | Your domain, e.g. `https://mikuura.local` |

### 2. Set your domain

```bash
export DOMAIN=mikuura.local   # or whatever hostname / IP you use
```

Or add `DOMAIN=mikuura.local` to your `.env` file.

By default Caddy uses `tls internal` (self-signed). Your browser will warn once; accept the certificate. For a real domain with automatic Let's Encrypt, remove the `tls internal` line from `Caddyfile`.

### 3. Build and start

```bash
docker compose up -d --build
```

The first build compiles the frontend (Node 22) and backend (Rust 1.82) inside Docker — no local toolchain required. Subsequent starts use cached layers and are fast.

### 4. Access

Open `https://<DOMAIN>` in your browser. Log in with the admin credentials from `.env`.

### Common operations

```bash
# View logs
docker compose logs -f

# Stop
docker compose down

# Restart after config change
docker compose up -d

# Rebuild after code change
docker compose up -d --build

# Backup the database
docker compose exec api sh -c 'cp /data/collection.db /tmp/' \
  && docker compose cp api:/tmp/collection.db ./collection.db.bak

# Reset the database (wipe all data)
docker compose down
docker volume rm mikuura_data
docker compose up -d
```

---

## Kubernetes / k3s

The `k8s/` directory contains ready-to-use manifests managed with Kustomize.

### 1. Build and push the image

```bash
# Build
docker build -t ghcr.io/<youruser>/mikuura:latest .

# Push (use your registry)
docker push ghcr.io/<youruser>/mikuura:latest
```

Update the `image:` field in `k8s/deployment.yaml` to match.

### 2. Edit the manifests

| File | What to change |
|---|---|
| `k8s/secret.yaml` | `JWT_SECRET`, `ADMIN_PASSWORD` |
| `k8s/deployment.yaml` | `image:`, `CORS_ORIGINS` value |
| `k8s/ingress.yaml` | `host:` (both occurrences), `secretName:`, `ingressClassName:` |
| `k8s/pvc.yaml` | `storageClassName:` (match your cluster's provisioner) |

> **Tip:** Use [Sealed Secrets](https://github.com/bitnami-labs/sealed-secrets) or [External Secrets Operator](https://external-secrets.io) instead of committing `secret.yaml` with real values.

### 3. Apply

```bash
kubectl apply -k k8s/
```

Or apply resources individually:

```bash
kubectl apply -f k8s/namespace.yaml
kubectl apply -f k8s/secret.yaml
kubectl apply -f k8s/pvc.yaml
kubectl apply -f k8s/deployment.yaml
kubectl apply -f k8s/service.yaml
kubectl apply -f k8s/ingress.yaml
```

### 4. Verify

```bash
kubectl -n mikuura get pods
kubectl -n mikuura logs deploy/mikuura
kubectl -n mikuura get ingress
```

### Notes on SQLite in k8s

- `replicas: 1` is intentional — SQLite does not support concurrent writers.
- The Deployment uses `strategy: Recreate` so the old pod terminates before the new one starts (prevents two pods mounting the PVC at once).
- The PVC uses `accessModes: ReadWriteOnce` which enforces single-node access.
- If you ever need horizontal scaling, migrate to PostgreSQL first.

### Upgrading

```bash
docker build -t ghcr.io/<youruser>/mikuura:<new-tag> .
docker push ghcr.io/<youruser>/mikuura:<new-tag>
kubectl -n mikuura set image deployment/mikuura mikuura=ghcr.io/<youruser>/mikuura:<new-tag>
```

---

## LXC containers

LXC containers share the host kernel and can run the Docker Compose stack directly:

1. Create an LXC container with Debian/Ubuntu: `lxc launch ubuntu:24.04 mikuura`
2. Install Docker inside: `lxc exec mikuura -- bash -c "curl -fsSL https://get.docker.com | sh"`
3. Copy project files: `lxc file push -r . mikuura/opt/mikuura/`
4. Run: `lxc exec mikuura -- bash -c "cd /opt/mikuura && docker compose up -d --build"`

---

## Data persistence

All runtime data lives in the `data` volume (`/data` inside the container):

```
/data/
  collection.db      ← SQLite database
  images/            ← uploaded item photos and thumbnails
```

Back up this volume regularly. The built-in export (`Backup` tab → `Export`) produces a JSON snapshot of all metadata (images are not included in the JSON — back up `/data/images/` separately).

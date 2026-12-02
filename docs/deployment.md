# Deployment Guide

> [!IMPORTANT]
> This file documents the existing PostgreSQL/Coolify candidate and legacy
> Compose procedures. It is not the target deployment architecture; see the
> [ICP-native architecture PRD](refactor/icp-native-architecture-and-implementation-prd.md).
> Candidate procedures remain useful for maintaining the current deployment;
> they do not authorize a production cutover or legacy retirement. Candidate
> state and evidence are tracked in the [candidate completion guide](refactor/current-state-and-implementation.md).

## Existing PostgreSQL Kernel Candidate (Maintenance and Transition Path)

The Kernel candidate is isolated from the legacy project and data. Its base
manifest contains PostgreSQL/PostGIS and the native app, binds the app to
`127.0.0.1:8098`, and keeps PostgreSQL private. The `standard` overlay separates
the API and worker processes. Optional adapters are selected explicitly; see
the [profile planner guide](refactor/profile-selection.md) for current profile
selection and known acceptance limits.

The planner prints a command and does not run it, decrypt secrets, apply
migrations, seed data, or stop another project. Review each generated command
before copying it into a shell:

```bash
# Provide values from the encrypted local secret store; never put secrets here.
source scripts/load-secrets.sh

# Print and review the candidate configuration, then the start command.
python3 scripts/kernel-profile.py minimal --project kokonut-kernel-dev --action config
python3 scripts/kernel-profile.py minimal --project kokonut-kernel-dev --action up
```

On a fresh candidate volume, the app waits for the schema. The candidate does
not automatically apply migrations or seeds. Select the candidate Compose
project and manifest explicitly for host-side migration commands; the exact
procedure and rollback cautions are in
[Kernel candidate targeting](migrations.md#kernel-candidate-targeting) and
[candidate setup](refactor/kernel-candidate.md). Do not use the generic legacy
bootstrap or curated pilot-seed steps for a new candidate unless their scope
has been reviewed and separately authorized.

The planner's ARM64 option checks software/image compatibility. QEMU results do
not establish Raspberry Pi memory, storage, thermal, or sustained-workload
suitability. The `scale` selection currently fails closed pending topology,
failover, recovery, and sizing evidence.

## Local Development

The sections below document the **legacy** `docker-compose.yml` bundle. Its
service list and commands are not the Kernel candidate. Use them only when
working on legacy compatibility, and pin a Compose project name so services or
volumes cannot collide with the isolated Kernel project.

### Prerequisites

- Docker Desktop (with Docker Compose v2)
- 4GB+ RAM available for Docker
- Ports available for base Compose: 80, 443, and 50051; loopback ports 8055, 8099, and 8883 must also be available. PostgreSQL and ClickHouse are internal-only. Directus is bound to `127.0.0.1:8055`, gateway to `127.0.0.1:8099`, MQTT TLS to `127.0.0.1:8883`, and gRPC to host port `50051` in base Compose. Metabase is excluded unless its profile is explicitly enabled.

### Quick Start

```bash
# 1. Clone the repository
git clone https://github.com/wasalo/Kokonut-Intelligence.git
cd Kokonut-Intelligence

# 2. Configure environment
cp .env.example .env
# Use local-only values; for the Kernel use the encrypted secret loader instead.
# Pin a project name so this legacy bundle cannot share the Kernel project.
export COMPOSE_PROJECT_NAME=kokonut-legacy-dev

# 3. Start all services
docker compose up -d

# 4. Wait for health checks
docker compose ps

# 5. Apply schema, seed data, metrics, and MVP checks
./scripts/seed.sh
./scripts/seed-pilot.sh
./scripts/compute-metrics.sh
./scripts/verify-platform.sh
```

### Service URLs

| Service | Base Compose URL | Purpose |
|---------|------------------|---------|
| Caddy | `https://localhost` | TLS termination, reverse proxy, security headers |
| Field Collector | `https://localhost/mobile/` or `https://localhost/field/field-collector.html` | Offline-first mobile companion (LAN: `https://<lan-ip>/mobile/`) |
| Directus | `https://localhost` or `https://localhost/directus` | Schema management, API, admin |
| Directus admin | `https://localhost/admin` | Admin UI route through Caddy |
| Metabase (opt-in) | `http://localhost:3001` when enabled | BI dashboards; not routed through default Caddy |
| Directus direct | `http://127.0.0.1:8055` | Loopback-only API/admin access in base Compose |
| Gateway | `http://127.0.0.1:8099` | Loopback FastAPI gateway; Caddy proxies `/mobile` and `/api/mobile/*` |
| gRPC | `localhost:50051` | gRPC service; host exposure is removed by the production overlay |
| MQTT | `mqtts://127.0.0.1:8883` | Loopback-only TLS sensor broker |
| PostgreSQL | Docker service `database:5432` | Canonical data store |
| ClickHouse HTTP | Docker service `clickhouse:8123` | Analytical queries |
| ClickHouse Native | Docker service `clickhouse:9000` | Native protocol |

To enable Metabase locally, run `docker compose --profile metabase up -d metabase`. The default local override maps it to `http://localhost:3001`; default Compose and Caddy do not start or route it. Public sharing and static embedding are disabled by default. Enabling either requires a separate security decision; static embedding also requires a signing key injected through the approved secret path.

### Field Collector (mobile LAN access)

Base Compose includes the FastAPI `gateway` service and Caddy routes so phones on
the same network can open the offline-first companion app and sync without a
host-run process.

**Deploy (local / LAN)**

```bash
# 1. Legacy stack (gateway builds from Dockerfile.gateway)
# Use a project name distinct from any candidate and load only local secrets.
export COMPOSE_PROJECT_NAME=kokonut-legacy-dev
docker compose up -d --build gateway caddy

# 2. Confirm health
docker compose ps gateway caddy
curl -fsS http://127.0.0.1:8099/health
curl -kfsS https://localhost/mobile/ | head -c 200

# 3. Open on a phone (same Wi‑Fi as the host)
#    https://<host-lan-ip>/mobile/
```

Find the host LAN IP on macOS with `ipconfig getifaddr en0` (or `en1`). Dev
Caddy uses an internal CA (`tls internal`); accept the browser certificate
warning on the device the first time.

| URL | Use |
|-----|-----|
| `https://<lan-ip>/mobile/` | Preferred — HTML + `/api/mobile/*` same origin; `/mobile` redirects here so relative shell assets stay on the Gateway route |
| `https://<lan-ip>/field/field-collector.html` | Static HTML; API still via Caddy `/api/mobile/*` |
| `http://127.0.0.1:8099/mobile` | Host loopback only (not for phones) |

**What the reverse proxy exposes**

- Caddy: `/mobile*` and `/api/mobile/*` → `gateway:8099`
- Caddy: `/field/*` → static files from `services/mobile`
- Gateway host port `8099` is loopback-only in base Compose; production overlay
  removes the host binding entirely (`docker-compose.prod.yml`)

**Production (Caddy)**

```bash
# .env: CADDY_DOMAIN, PUBLIC_URL, KOKONUT_ENV=production, strong secrets
docker compose -f docker-compose.yml -f docker-compose.prod.yml up -d --build
# Field Collector: https://$CADDY_DOMAIN/mobile/
```

**Production (Traefik)**

```bash
docker compose -f docker-compose.yml -f docker-compose.prod.yml -f docker-compose.traefik.yml up -d --build
# Field Collector: https://$KOKONUT_DOMAIN/mobile/
```

Traefik labels route `PathPrefix(/mobile)` and `PathPrefix(/api/mobile)` to the
gateway with higher priority than the Directus catch-all host rule.

**Host-process fallback** (no Compose gateway):

```bash
python3 -m services.gateway.cli --serve --port 8099
# Point the app Settings → API URL at http://<lan-ip>:8099 if not behind Caddy
```

See `services/mobile/README.md` for API endpoints and device-token behavior.

### Stopping The Legacy Sandbox

```bash
docker compose -p YOUR_LEGACY_PROJECT -f docker-compose.yml down
```

Replace `YOUR_LEGACY_PROJECT` with the exact project used to start that stack.
This stops the legacy Compose project and preserves its volumes. Never add
`-v` as routine cleanup: that removes persistent database and upload data.
Confirm the exact project and volume ownership before any manual deletion.

## Repository Deployment Workflows

The GitHub deployment workflows exist, but their presence does not prove a
reachable runner, configured secrets, successful host deployment, or production
readiness:

- CI runs on pushes and pull requests targeting `main` and `develop`.
- Staging is manually dispatched from `main` with an explicit `yes` input on a
  self-hosted `ki-staging` runner. The workflow currently sets
  `DEPLOY_STAGING_ENABLED=no`, so it intentionally exits before deploying.
- Production is manually dispatched from `main` with an explicit `yes` input,
  uses the GitHub `production` environment, and connects to the `ki-prod` SSH
  alias using the protected environment host/key/known-host values. The
  workflow delegates deployment to `deploy/scripts/deploy-production.sh`.

Read `.github/workflows/deploy-staging.yml`,
`.github/workflows/deploy-production.yml`, and the deployment scripts before
changing these controls. Deployment workflows currently target the legacy
release path; do not treat them as an accepted Kernel rollout mechanism until
the Kernel production gates and workflow target are explicitly reviewed.

## Legacy Cloud Deployment Reference

The following VM and proxy examples apply to the legacy Compose bundle only.
They are retained for compatibility and are not a production runbook for the
Kernel candidate.

### Docker Compose on a VM

```bash
# On your cloud VM:
git clone https://github.com/wasalo/Kokonut-Intelligence.git
cd Kokonut-Intelligence
export COMPOSE_PROJECT_NAME=kokonut-legacy-prod

# Configure for production
cp .env.example .env
# Edit .env with production secrets
# Set PUBLIC_URL and CADDY_DOMAIN to your domain

# Start with production overrides
docker compose -f docker-compose.yml -f docker-compose.prod.yml up -d
```

### Reverse Proxy Options

The platform includes a built-in Caddy reverse proxy for TLS termination. For VPS environments that already run Traefik (or another reverse proxy), use the Traefik overlay instead.

**Option A: Built-in Caddy (default)**

Caddy binds to ports 80 and 443 by default. Change them via env vars if needed:

```bash
# .env
CADDY_DOMAIN=kokonut.example.com
CADDY_HTTP_PORT=80
CADDY_HTTPS_PORT=443

# Start with production overlay
docker compose -f docker-compose.yml -f docker-compose.prod.yml up -d
```

**Option B: External Traefik**

If your VPS already runs Traefik on ports 80/443, use the Traefik overlay to disable Caddy and let Traefik route to the internal services:

```bash
# .env
KOKONUT_DOMAIN=kokonut.example.com
KOKONUT_METABASE_DOMAIN=metabase.example.com
KOKONUT_TRAEFIK_NETWORK=traefik
KOKONUT_TLS_RESOLVER=letsencrypt
PUBLIC_URL=https://kokonut.example.com

# Start with production + Traefik overlays
docker compose -f docker-compose.yml -f docker-compose.prod.yml -f docker-compose.traefik.yml up -d
```

Prerequisites for Traefik:
1. An external Traefik container running on the host
2. A shared Docker network named `traefik` (or set `KOKONUT_TRAEFIK_NETWORK`)
3. Traefik `websecure` entrypoint (443) with TLS resolver configured
4. `KOKONUT_DOMAIN` must be set in `.env`
5. `PUBLIC_URL` must be set to the Directus HTTPS URL

The Traefik overlay creates routes:
- `Host(kokonut.example.com)` → Directus on port 8055
- `Host(kokonut.example.com)` + `/mobile` or `/api/mobile` → Gateway on port 8099
- `Host(metabase.kokonut.example.com)` → Metabase on port 3000

### Worker Container (Optional)

Python ingestion services (weather, market data, EAS indexer, RPC indexer, sensor ingester, anomaly detection, metrics computation) are CLI tools. By default, they run on the host via cron. For production isolation, use the worker container:

```bash
# Build and start both worker services
docker compose -f docker-compose.yml -f docker-compose.worker.yml --profile worker up -d
```

The worker container runs a cron daemon with jobs pre-configured in `config/worker/crontab`. Its metric entry invokes `python3 -m services.metrics --compute --all-locations` once and exits; cron supplies the repetition. Metric computation writes draft `metric_value` rows and does not verify them.

Backups are operator-owned and should run from the host or a dedicated backup service. The worker does not include the Docker CLI or Docker socket required by `scripts/backup.sh`.

To run ad-hoc commands inside the worker:

```bash
docker compose exec kokonut-worker python3 -m services.metrics --list
docker compose exec kokonut-worker python3 -m services.analytics --portfolio-summary
docker compose exec kokonut-worker bash scripts/health-check.sh
```

Alternatively, keep the host-based CLI approach (see Ingestion Scheduler below). Choose one scheduling owner for each job; do not run the same cron job in both places.

### Monitoring and Alerting

The platform includes `scripts/health-check.sh` for continuous health monitoring. In production, run it as a cron job with alerting:

```bash
# Cron entry — every 5 minutes
*/5 * * * * /opt/Kokonut-Intelligence/scripts/health-alert.sh
```

**What is checked:**
- PostgreSQL connection and key tables
- Directus server ping and health endpoint
- ClickHouse HTTP ping and query
- Metabase health endpoint (only when `HEALTH_CHECK_METABASE=true`)
- Docker container status (running + no crashed containers)
- Disk usage (alert at 90% by default, configurable via `DISK_THRESHOLD`)
- Memory usage (alert at 90% by default, configurable via `MEM_THRESHOLD`)

**Alert channels (configure in `.env`):**

| Channel | Env vars | Notes |
|---------|----------|-------|
| Webhook | `ALERT_WEBHOOK_URL` | Slack/Discord/Teams incoming webhook |
| Email | `ALERT_SMTP_HOST`, `ALERT_SMTP_PORT`, `ALERT_SMTP_TLS_MODE`, `ALERT_SMTP_USER`, `ALERT_SMTP_PASSWORD`, `ALERT_EMAIL_TO` | Verified STARTTLS by default; configure `implicit` for SMTPS. Plain SMTP requires explicit opt-in and cannot use authentication. |

Both channels can be active simultaneously. Alerts are only sent on failure — healthy checks produce no output (quiet cron).

**JSON output mode** for external monitoring integration:

```bash
./scripts/health-check.sh --json
# {"hostname":"vps-01","timestamp":"2026-06-29T12:00:00Z","pass":12,"fail":0,"failures":"","disk_pct":45,"mem_pct":62}
```

### Legacy Production Checklist

Before deploying to production:

- [ ] All secrets in `.env` set with strong values (24+ chars for passwords, 32+ chars for tokens)
- [ ] `KOKONUT_ENV=production` set
- [ ] `CADDY_DOMAIN` or `KOKONUT_DOMAIN` set to your domain
- [ ] TLS configured (Caddy auto-provisions or Traefik with cert resolver)
- [ ] `docker-compose.prod.yml` applied (no direct port exposure to host)
- [ ] Gateway healthy and Field Collector reachable at `https://$CADDY_DOMAIN/mobile/` (or Traefik host)
- [ ] Exactly one scheduling owner selected for each recurring job (worker cron, host cron, or database scheduler)
- [ ] `event-worker` running if queued events must be processed continuously
- [ ] Health-check cron with alerting configured
- [ ] Backup cron job configured (`scripts/backup.sh`)
- [ ] Resource limits reviewed for your VM size
- [ ] Directus `ADMIN_PASSWORD` changed from default
- [ ] If optional Metabase embedding is enabled, `METABASE_EMBEDDING_SECRET_KEY` is set to a strong value

### Legacy VM Sizing Notes

| Component | Minimum | Recommended |
|-----------|---------|-------------|
| CPU | 2 vCPU | 4 vCPU |
| RAM | 4GB | 8GB |
| Storage | 50GB SSD | 100GB SSD |
| Network | 1Gbps | 1Gbps |

### Ingestion Scheduler

Ingestion services are CLI tools. The worker overlay also defines a continuous event worker and an opt-in database scheduler:

1. **Worker container** (recommended for production) — see [Worker Container](#worker-container-optional) section above. All cron jobs are pre-configured in `config/worker/crontab`.

2. **Host-based cron** — schedule directly on the host or VM. Use the entries below as a starting point.

3. **Database scheduler** — start `kokonut-scheduler` with profile `scheduler` for jobs registered in the scheduler tables. Do not also schedule those jobs in worker or host cron.

The `worker` profile starts `kokonut-worker` and `event-worker`; the latter runs `python3 -m services.events --worker --worker-id event-worker`. Inspect event processing with `python3 -m services.events --stats` and scheduler state with `python3 -m services.scheduler.cli --status`. Avoid starting the scheduler profile until overlapping cron entries have been disabled.

Example cron entries for host-based scheduling (adjust paths and timezone as needed):

```cron
# Weather — every 6 hours
0 */6 * * * cd /opt/Kokonut-Intelligence && python3 -m services.ingestion.weather --all-locations >> /var/log/kokonut/weather.log 2>&1

# Market data — daily at 06:00 UTC
0 6 * * * cd /opt/Kokonut-Intelligence && python3 -m services.ingestion.market_data >> /var/log/kokonut/market.log 2>&1

# EAS indexer — every 15 minutes
*/15 * * * * cd /opt/Kokonut-Intelligence && python3 -m services.ingestion.eas_indexer >> /var/log/kokonut/eas.log 2>&1

# RPC wallet indexer — every 30 minutes
*/30 * * * * cd /opt/Kokonut-Intelligence && python3 -m services.ingestion.rpc_indexer >> /var/log/kokonut/rpc.log 2>&1

# Sensor readings are source-driven (CSV/manual, HTTP, or MQTT); do not schedule
# sensor_ingester without a configured recurring source adapter.
```

Ensure `KOKONUT_ENV=production` and all required secrets are set in the environment used by the scheduler. Use `./scripts/health-check.sh` after deploy to verify service connectivity.

For an explicit host-side metric run, set `KOKONUT_METRICS_EXECUTION=host ./scripts/compute-metrics.sh`. Without that setting, the script may launch a one-shot worker container when the Compose database is running. This is computation only; a reviewer must verify a value separately with `python3 -m services.metrics --verify-value UUID --verified-by REVIEWER_UUID --verification-notes "Reviewed evidence"`.

### Legacy Production Compose

For production deployments, use the production overlay to apply memory limits and keep all services internal to Docker networks:

```bash
# With built-in Caddy
docker compose -f docker-compose.yml -f docker-compose.prod.yml up -d

# With external Traefik; Metabase stays off unless its profile is enabled
docker compose -f docker-compose.yml -f docker-compose.prod.yml -f docker-compose.traefik.yml up -d

# Optional BI exception, only when separately justified and approved
docker compose --profile metabase -f docker-compose.yml -f docker-compose.prod.yml -f docker-compose.traefik.yml up -d

# With worker container for ingestion
docker compose -f docker-compose.yml -f docker-compose.prod.yml -f docker-compose.worker.yml --profile worker up -d
```

The production overlay does not expose Directus or optional Metabase directly to the host. Default Caddy routes do not include Metabase; use the Traefik overlay if the optional service is separately approved and enabled. For temporary direct access during troubleshooting, create a local override:

```bash
echo 'services:
  directus:
    ports: ["8055:8055"]
  metabase:
    ports: ["3001:3000"]' > docker-compose.debug.yml

docker compose -f docker-compose.yml -f docker-compose.prod.yml -f docker-compose.debug.yml up -d
```

### Environment Variables

| Variable | Description | Required |
|----------|-------------|----------|
| `KOKONUT_ENV` | Runtime mode: `development` (default) or `production` | No |
| `POSTGRES_PASSWORD` | PostgreSQL password | Yes |
| `DIRECTUS_SECRET` | JWT signing secret (32+ chars) | Yes |
| `ADMIN_EMAIL` | Directus admin email | Yes |
| `ADMIN_PASSWORD` | Directus admin password | Yes |
| `PUBLIC_URL` | Public URL for Directus | Yes |
| `CLICKHOUSE_PASSWORD` | ClickHouse password | Yes |
| `OpenWeatherMap_API_KEY` | OpenWeatherMap API key (free tier) | For weather |
| `ETH_RPC_URL` | Ethereum RPC endpoint | For RPC indexer |
| `OPTIMISM_RPC_URL` | Optimism RPC endpoint | For RPC indexer |
| `BASE_RPC_URL` | Base RPC endpoint | For RPC indexer |
| `ARBITRUM_RPC_URL` | Arbitrum RPC endpoint | For RPC indexer |
| `CELO_RPC_URL` | Celo RPC endpoint (default: `https://forno.celo.org`) | For EAS attestation |
| `ATTESTER_PRIVATE_KEY` | Private key for EAS attestation wallet | For EAS attestation |
| `EAS_RESOLVER_ADDRESS` | EAS resolver contract address (`0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad`) | For EAS attestation |
| `KOKONUT_METRICS_EXECUTION` | Set to `host` to force `scripts/compute-metrics.sh` to use the current Python environment | No |
| `BASEROW_API_URL` | Baserow API URL | For migration |
| `BASEROW_TOKEN` | Baserow API token | For migration |

### Python Dependencies

Ingestion scripts require Python 3.9+ with:

```bash
pip3 install requests web3 clickhouse-connect psycopg2-binary
```

### Foundry (Solidity Contracts)

```bash
# Install Foundry
curl -L https://foundry.paradigm.xyz | bash
foundryup

# Build contracts
cd contracts && forge build

# Run tests
cd contracts && forge test

# Deploy resolver to Celo mainnet (requires ATTESTER_PRIVATE_KEY in .env)
cd contracts && forge script script/DeployKokonutResolver.s.sol \
  --rpc-url https://forno.celo.org \
  --broadcast \
  --verify
```

The production Gnosis Mainnet deployment record, role matrix, verified contract
addresses, and transaction history are maintained in
[`gnosis-mainnet-deployment.md`](gnosis-mainnet-deployment.md). The Celo EAS
schema and resolver record are maintained in
[`attestation-guide.md`](attestation-guide.md).

For a deployed Gnosis contract, use the Etherscan-compatible verifier with the
API key supplied through the environment; never place the key in source or shell
history:

```bash
cd contracts
forge verify-contract CONTRACT_ADDRESS \
  src/Contract.sol:Contract \
  --chain 100 \
  --verifier etherscan \
  --etherscan-api-key "$ETHERSCAN_API_KEY" \
  --watch
```

**Celo EAS Contracts:**

| Contract | Address |
|----------|---------|
| EAS | `0x72E1d8ccf5299fb36fEfD8CC4394B8ef7e98Af92` |
| SchemaRegistry | `0x5ece93bE4BDCF293Ed61FA78698B594F2135AF34` |
| KokonutResolver | `0x6E1502c7a14b45aba5FC420dC92C1E3b38BD79Ad` |

### ClickHouse Configuration

ClickHouse listens inside the Docker network for service-to-service access. Query it with `docker compose exec clickhouse ...` or expose its ports only through an intentional local override.

## Database Management

### Migrations

```bash
python3 -m services.migration status
python3 -m services.migration dry-run
python3 -m services.migration migrate
```

Take and test a backup before `migrate`, review the plan, and run only one migration process. The runner uses `ON_ERROR_STOP`, a PostgreSQL advisory lock, deterministic schema-before-seed ordering, and checksums that reject modification of an applied migration. Accepted migration SQL and its ledger row commit in the same transaction; a statement failure rolls that migration back. Add a new migration instead of editing an applied file. If a client disconnects near completion, inspect migration status against the same explicitly selected target before retrying. See the [migration transaction and recovery rules](migrations.md#transaction-boundaries-and-failure). `status` and `plan` reconcile the tracking table, so they are not strictly read-only database operations. `scripts/seed.sh` is the legacy bootstrap: it uses the runner for PostgreSQL schemas and then applies the curated pilot/reference seed phase. Do not use it for a Kernel candidate; set `KOKONUT_RUN_CURATED_SEEDS=false` only when intentionally skipping that legacy data phase.

### Backup

```bash
./scripts/backup.sh
```

Backups are saved to `backups/` directory.

### Schema Snapshots

```bash
./scripts/schema-snapshot.sh
```

Snapshots are saved to `schemas/directus/snapshots/`.

### Direct Access

```bash
# PostgreSQL
docker compose exec database psql -U kokonut -d kokonut_intelligence

# ClickHouse
docker compose exec clickhouse clickhouse-client -u kokonut --password YOUR_PASSWORD
```

## Troubleshooting

### Directus won't start

- Check PostgreSQL is healthy: `docker compose ps`
- Check logs: `docker compose logs directus`
- Verify `.env` secrets are set

### Schema changes not appearing

- Restart Directus: `docker compose restart directus`
- Check schema files are in `schemas/postgres/`
- Run `./scripts/seed.sh` to reapply

### Metabase connection refused

- Wait 2-3 minutes for initial setup
- Check logs: `docker compose logs metabase`
- Verify PostgreSQL credentials in `.env`

# Production hosting (VPS + TLS)

Operator runbook for a single-VPS Compose install with HTTPS, off-box backups,
and basic monitoring. Builds on [`docker-compose.prod.yml`](../../docker-compose.prod.yml)
and [`./scripts/install.sh`](../../scripts/install.sh). Public marketing site
sources live in [`website/`](../../website/) (GitHub Pages workflow included).

## Provider choice

Pick any VPS that gives you:

- A public IPv4 (and ideally IPv6)
- Outbound HTTPS (for Let's Encrypt ACME and image pulls)
- Enough disk for Postgres + attachments + local `./backups/` before off-box copy

**Infomaniak** and common Ukrainian providers (for example Hosting Ukraine,
Parkovka, or local cloud VPS lines) all work. Prefer a region close to your
users; keep DNS and the VPS under accounts you control. This guide is
provider-agnostic.

For DDoS, put a CDN / scrubbing layer (Cloudflare, Infomaniak Protected, etc.)
in front of the VPS **after** TLS works on the origin. Origin should still
listen on 443 with a valid certificate (or lock down to the proxy's IP allowlist).

## 1. Install the prod stack

```bash
./scripts/install.sh prod --yes \
  --admin-email=admin@company.example \
  --admin-password='Str0ngPass' \
  --registration-mode=disabled
```

Confirm `./scripts/install.sh check` (or `curl -fsS http://127.0.0.1:8080/health`)
before exposing the host.

## 2. DNS

Create an **A** (and optional **AAAA**) record for your hostname pointing at the
VPS. Wait until it resolves from the public internet (`dig +short qa.example.com`).

## 3. Enable Caddy (Let's Encrypt)

Add to `.env.prod` (sync also appends missing keys from `.env.example`):

```bash
VULYK_CADDY=1
VULYK_DOMAIN=qa.example.com
VULYK_ACME_EMAIL=ops@company.example
VULYK_BASE_URL=https://qa.example.com
VULYK_ENV=production
# Keep app ports off the public interface; only Caddy publishes 80/443
WEB_PORT=127.0.0.1:8080
API_PORT=127.0.0.1:8081
```

Bring the stack up with the overlay (install.sh does this when `VULYK_CADDY=1`):

```bash
docker compose -f docker-compose.prod.yml -f docker-compose.caddy.yml \
  --env-file .env.prod up -d
# or: ./scripts/install.sh upgrade --yes   # after first enable, reuses detect_compose_files
```

Caddyfile: [`deploy/caddy/Caddyfile`](../../deploy/caddy/Caddyfile). Certificates
live in the `caddy_data` volume. Open **80/tcp** and **443/tcp** on the host
firewall; do **not** publish Postgres.

After ACME succeeds:

```bash
curl -fsS https://qa.example.com/health
```

SSO / OIDC redirect URIs must use the same `https://…` origin as `VULYK_BASE_URL`
(see [sso.md](sso.md)).

## 4. Off-box backups

Local verified bundles (DB + env):

```bash
./scripts/install.sh backup
# → ./backups/vulyk-…/
```

Copy **off the server** on a schedule (example cron, daily 02:15 UTC):

```cron
15 2 * * * cd /opt/vulyk && ./scripts/install.sh backup >/var/log/vulyk-backup.log 2>&1 \
  && rsync -a --delete ./backups/ backup-user@backup-host:/srv/vulyk-backups/
```

Also keep content backups (Admin → Backups) pointed at an external destination
when you need portable project ZIPs — see [backup.md](backup.md). Retention for
`./backups/` is `VULYK_BACKUP_RETENTION` (default 10).

## 5. Monitoring

Minimum external check (any uptime probe):

| Probe | Expect |
| --- | --- |
| `GET https://<host>/health` | HTTP 200 |
| `GET https://<host>/ready` | HTTP 200 when DB is reachable |

Optional host cron (email on failure):

```cron
*/5 * * * * curl -fsS https://qa.example.com/health >/dev/null || logger -t vulyk 'health check failed'
```

Disk: alert when free space drops below `VULYK_MIN_FREE_MB` (upgrade preflight
default 2048). Container logs: `docker compose … logs -f api web caddy`.

## 6. Upgrades

```bash
./scripts/install.sh upgrade --yes
# or pin a release: ./scripts/install.sh upgrade --yes --version X.Y.Z
```

When `VULYK_CADDY=1` is set in `.env.prod`, upgrade/backup/restore include
`docker-compose.caddy.yml` automatically so Caddy is not dropped on restart.
Details: [upgrade.md](upgrade.md).

## Helm

Kubernetes installs use Ingress + cert-manager (or your mesh) instead of this
Caddy overlay — see [admin-guide.md](../admin-guide.md) and
`deploy/helm/vulyk` (`ingress.tls`). The off-box backup and `/health` probe
sections above still apply.

## Public website

Static sources: [`website/`](../../website/). Point `vulyk.app` (or a Pages
custom domain) at that document root once DNS and TLS are ready. Keep the
**product** install on its own hostname (`qa.example.com`) behind Caddy as
above; the marketing site does not need the Compose stack.

## Out of scope for this guide

- Choosing / provisioning a specific commercial VPS account (operator accounts)
- CDN / DDoS product configuration beyond “put it in front”

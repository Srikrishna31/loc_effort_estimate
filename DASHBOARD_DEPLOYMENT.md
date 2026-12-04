# Dashboard: deployment guide

This is an **operational how-to**, not a design document — it covers
building, configuring, running, and exposing the `bb_loc_report
dashboard` server described in
[`DASHBOARD_DESIGN.md`](./DASHBOARD_DESIGN.md). Read that file first for
*why* the server is shaped the way it is (store/override split, SSO
hook, Postgres-migration path); this file only covers *how to run it*.
For the plain CLI (one-shot scan/report), see [`README.md`](./README.md)
— none of this applies to that path.

**Current scope:** phases 1–7 of `DASHBOARD_DESIGN.md` §10 are
implemented — single-process `axum` server, SQLite-backed, loopback by
default, no built-in auth. There is no bundled `Dockerfile`, systemd
unit, or reverse-proxy config in this repo today; this guide gives a
conservative example of each so a team can deploy it without reverse-
engineering the design doc first. Treat them as starting points, not as
files already present in the repo.

---

## 1. Build

The HTTP server is gated behind the `dashboard` Cargo feature. The plain
CLI uses Tokio and SQLx for the shared SQLite cache but does not include Axum.
Both builds need [Elm 0.19.1](./README.md#elm-frontend) to compile and embed
their HTML assets:

```bash
cargo build --release --features dashboard
# binary: target/release/bb_loc_report
```

`cargo build --release` (no `--features`) still produces a working
plain-CLI binary with no `dashboard` subcommand — build the two
separately if you ship both (e.g. a scan-only CI job and a dashboard
host don't need the same binary).

## 2. Required environment

| Variable | Required | Purpose |
|---|---|---|
| `BB_API_TOKEN` | **Yes** | Bitbucket Cloud API token (`pullrequest` scope; `account` scope too if `report_settings.yaml` lists non-UUID users). Checked at startup — the server refuses to start without it, not just lazily on first refresh. Never logged. |
| `DASHBOARD_API_TOKEN` | No | If set, `GET /api/prs`, `GET /api/report`, `GET /api/report/file-review`, and `GET /report/download` require `Authorization: Bearer <token>`. Unset (default) leaves those routes open. Does **not** gate the HTML shells, `PATCH`, or `POST /api/scan` — those assume the small-trusted-team model. For browser access, arrange for a trusted reverse proxy to supply the header. |

Same token scopes as the plain CLI — see `README.md`'s Authentication
section.

## 3. Config file

`--config` (default `report_settings.yaml`) is the **same** config file
the CLI uses — `workspace`, `repos`, `users`, etc. Only `workspace` is
actually read by the server (it scopes which rows `GET /api/prs`/`GET /`
serve); the rest (`repos`/`users`) is read when `POST /api/scan` re-runs
a scan. Keep one config per dashboard instance — see §4 below for why
that also means one DB file per instance.

## 4. Database

SQLite file, created and migrated automatically on first `serve` (no
separate migration step to run by hand):

```bash
BB_API_TOKEN=xxxx target/release/bb_loc_report dashboard \
  --config report_settings.yaml \
  --bind 127.0.0.1:8080 \
  --db dashboard.sqlite
```

- `--db` accepts a plain path (`dashboard.sqlite`, normalized internally
  to `sqlite://dashboard.sqlite?mode=rwc`) or a full `sqlx` URL
  (`sqlite://...`). A future Postgres move (`DASHBOARD_DESIGN.md` §9) is
  meant to be a connection-string change only — nothing else here
  changes for that.
- **One SQLite file per `report_settings.yaml`/workspace**, matching the
  existing one-CLI-cache-per-config precedent (§11 of the design doc). Do
  not point two different configs at the same DB file.
- **Back it up like any single-writer SQLite file**: stop the server (or
  at minimum avoid a backup mid-write), copy the `.sqlite` file, resume.
  There's no WAL-mode/online-backup tooling built in yet; for a small
  team's edit history this is normally adequate, but note it rather than
  assume it.
- The DB can also be seeded/refreshed **offline**, independent of the
  server, via the plain CLI's `--dashboard-db PATH` flag on a normal
  scan run (`bb_loc_report --dashboard-db dashboard.sqlite ...`) — useful
  for a cron-free "populate once, browse later" pattern, or for
  recovering a DB without going through the server's own `POST
  /api/scan`. This never touches `pr_overrides` (user edits always
  survive).

## 5. Network exposure

`--bind` defaults to `127.0.0.1:8080` (loopback-only) **on purpose** —
there is no authentication in front of the HTML pages or the mutating
routes (`PATCH`, `POST /api/scan`). Widening `--bind` to `0.0.0.0:...`
or a LAN interface without also putting a reverse proxy in front is a
real exposure, not just a style choice. Two supported ways to go beyond
a single local user:

### 5a. Small trusted team, no SSO yet

Run the server on a host reachable over an **internal/VPN-only**
network, `--bind 0.0.0.0:8080` (or the specific internal interface),
with host firewall rules restricting which networks can reach the port.
No app-side auth exists at this tier — this matches `DASHBOARD_DESIGN.md`
§1's "small team today" decision exactly, not a gap to fix.

### 5b. Reverse proxy + SSO (recommended once the team grows)

`DASHBOARD_DESIGN.md` §8 designed the override schema around trusting an
identity header (`X-Forwarded-User`) set by a reverse proxy, with **zero
app-side auth code** needed. `PATCH` reads that header for
`updated_by`, falling back to `"unknown"` if absent. Example `nginx` +
`oauth2-proxy` shape (adjust to your SSO provider):

```nginx
server {
    listen 443 ssl;
    server_name dashboard.internal.example.com;

    # TLS cert config omitted — terminate TLS here, not in the Rust server.

    location / {
        auth_request /oauth2/auth;
        error_page 401 = /oauth2/sign_in;

        auth_request_set $user $upstream_http_x_auth_request_user;
        proxy_set_header X-Forwarded-User $user;

        proxy_pass http://127.0.0.1:8080;
        proxy_set_header Host $host;
    }

    location /oauth2/ {
        proxy_pass http://127.0.0.1:4180;
    }
}
```

Keep `--bind 127.0.0.1:8080` on the Rust process itself in this setup —
only nginx is network-exposed; the dashboard binary stays loopback-only
and is reachable only through the proxy.

## 6. Running as a managed service

The binary has no daemonization/graceful-shutdown logic of its own —
`axum::serve` runs until the process is killed (SIGINT/SIGTERM). Use
your platform's process supervisor rather than `nohup`/`&`. Example
`systemd` unit (adjust paths/user):

```ini
# /etc/systemd/system/bb-loc-dashboard.service
[Unit]
Description=bb_loc_report dashboard
After=network.target

[Service]
Type=simple
User=bb-dashboard
WorkingDirectory=/opt/bb_loc_report
EnvironmentFile=/opt/bb_loc_report/dashboard.env   # BB_API_TOKEN=..., optionally DASHBOARD_API_TOKEN=...
ExecStart=/opt/bb_loc_report/bb_loc_report dashboard \
  --config /opt/bb_loc_report/report_settings.yaml \
  --bind 127.0.0.1:8080 \
  --db /opt/bb_loc_report/dashboard.sqlite
Restart=on-failure
RestartSec=5

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now bb-loc-dashboard
```

Put `EnvironmentFile` on `0600` permissions — it carries `BB_API_TOKEN`.

### Container alternative

No `Dockerfile` ships in this repo yet. Example for Linux x86-64, where
the toolchain script can install the pinned Elm compiler:

```dockerfile
FROM rust:1-slim AS build
WORKDIR /src
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
COPY . .
RUN bash scripts/install-elm-toolchain.sh
RUN cargo build --release --features dashboard

FROM debian:stable-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/bb_loc_report /usr/local/bin/bb_loc_report
WORKDIR /data
# report_settings.yaml and the SQLite file should live on a mounted volume
# at /data so the DB survives a container restart/replace.
ENTRYPOINT ["bb_loc_report", "dashboard", "--config", "/data/report_settings.yaml", "--bind", "0.0.0.0:8080", "--db", "/data/dashboard.sqlite"]
```

Mount `/data` as a persistent volume (the SQLite file must survive
container recreation) and pass `BB_API_TOKEN`/`DASHBOARD_API_TOKEN` via
`docker run -e` or an env file — never bake the token into the image.
Binding `0.0.0.0` inside the container is fine *only* if the container's
published port is itself restricted the same way as §5 (internal
network only, or fronted by the §5b reverse proxy) — the loopback
default is a property of the binary's own `--bind` flag, which a
container's bridge networking bypasses by construction.

## 7. Refresh workflow

The dashboard scans on startup and then every `--scan-interval-mins`
minutes (default `60`; set `0` for manual-only scans). The **Refresh**
button or `POST /api/scan` uses the same pipeline and database as the
scheduled scans. A scheduled tick skips an active scan; manual requests
return `409 Conflict` if one is already running. Both triggers verify
historical copies unless the server was started with `--no-copy-detect`.

`POST /api/rescan` (Phase 7's weights panel "Re-score this PR" button)
re-scores a single already-scanned PR under a reviewer's live-edited
`EffortWeights`, body `{"repo": "...", "pr_id": 123, "weights": {...}}`.
Unlike `POST /api/scan`, this is synchronous and scoped to one PR: it
reuses `raw_hunk_cache` when the PR's commit hashes haven't moved since
the last scan/rescan (no extra Bitbucket call), else fetches fresh diff
data and refreshes that cache, then persists the new score and returns
the updated PR row. Concurrent rescans of *different* PRs run
independently; a `404` means the PR was never scanned (run
`POST /api/scan` first). Not gated by `DASHBOARD_API_TOKEN`, same
posture as every route except `GET /api/prs`.

`POST /api/weights/save` ("Save as defaults" in the same weights panel)
writes a reviewer's adjusted `EffortWeights` back into the server's own
`--config` file, body `{"weights": {...}}`. It surgically patches just
the `effort_weights:` block (the rest of the YAML file is untouched) and
records an append-only audit row (who/when/what, trusting
`X-Forwarded-User` the same way `PATCH` does, `"unknown"` otherwise) —
there's no endpoint to read that audit trail back yet, query the DB's
`weights_audit` table directly if you need history. This changes the
report-default weights for every PR scanned or rescanned *from now on*;
it does **not** retroactively rescore any already-stored PR — pair it
with `POST /api/rescan` (or a full `POST /api/scan`) if you want
existing rows to reflect the new defaults immediately. Invalid weights
(same validation as `POST /api/rescan`) are rejected with `400` before
either the config file or the audit trail is touched.

## 8. Health/monitoring

There is no dedicated `/healthz`. For a liveness check, `GET /` (200
expected) or `GET /api/scan/status` (always 200 when the server is up,
regardless of whether a scan is running) both work. `GET /api/version`
returns `{"version": "<crate version>"}` — handy to confirm which build
is actually deployed after a rollout, without needing a shell on the
host. `GET /api/prs` is the Grafana/BI on-ramp (`DASHBOARD_DESIGN.md`
§9) — point a JSON API/Infinity datasource plugin at it directly; pass
`Authorization: Bearer $DASHBOARD_API_TOKEN` if that variable is set.
Neither `GET /api/version` nor `POST /api/rescan`/`POST /api/weights/save`
is token-gated — same posture as every route except `GET /api/prs` (§2).

## 9. Upgrading

Schema migrations (`migrations/0001_init.sql` today) run automatically
on every `serve` startup (`sqlx::migrate!`) — stop the old binary, drop
in the new one, start it, no manual migration step. Because migrations
are additive/backward-compatible by convention (`DASHBOARD_DESIGN.md`
§4), a newer binary against an older DB file is expected to just migrate
forward; downgrading the binary against an already-migrated DB is not
supported and isn't tested.

## 10. What's deliberately not covered here

Per `DASHBOARD_DESIGN.md` §0/§8: no in-app login, no multi-workspace
routing, no HA/multi-instance setup (a second instance against the same
SQLite file is explicitly called out as the trigger to revisit Postgres,
not something to attempt first), no automated backup tooling. Revisit
this guide once any of those phases land rather than assuming them now.

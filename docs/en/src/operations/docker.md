# Docker

Status: draft

The repository has a multi-stage `Dockerfile` and a `docker-compose.yml`. For the shortest path, see [Run with Docker](../getting-started/docker.md).

- **Build stage** (`rust:1-bookworm`): downloads Trunk, then builds the web UI and the release binary.
- **Runtime image** (`debian:bookworm-slim`): holds only `wpg`, `curl` for the health check, and the sample templates in `/usr/share/wpg/templates`.

## Build

```sh
docker build -t wpg .
docker build -t wpg --build-arg FEATURES=pcap .     # with the libpcap backend
```

The build needs internet access: crates.io, the Trunk release on GitHub, and the Tailwind CSS and wasm-bindgen tools that Trunk downloads.

Behind a TLS-intercepting proxy, pass the proxy's CA certificate (PEM) as a build secret and the proxy address as the standard build arguments. The certificate is trusted in the build stage only and does not end up in the runtime image:

```sh
docker build -t wpg --secret id=ca_certs,src=/path/to/proxy-ca.pem \
  --build-arg HTTPS_PROXY=http://proxy.example:3128 .
```

If Docker Hub rate-limits anonymous pulls, take the base images from another registry:

```sh
docker build -t wpg \
  --build-arg RUST_IMAGE=mirror.gcr.io/library/rust:1-bookworm \
  --build-arg RUNTIME_IMAGE=mirror.gcr.io/library/debian:bookworm-slim .
```

| Build argument | Default | Meaning |
|---|---|---|
| `FEATURES` | empty | Extra cargo features of `wpg-cli`, e.g. `pcap`. |
| `TRUNK_VERSION` | the version pinned in `scripts/versions.env` | Trunk version to download. |
| `RUST_IMAGE` | `rust:1-bookworm` | Base image of the build stage. |
| `RUNTIME_IMAGE` | `debian:bookworm-slim` | Base image of the runtime image. |

## Run

Sending on the host's interfaces needs the host network namespace and two capabilities. All other capabilities are dropped:

```sh
docker run -d --name wpg --network host \
  --cap-drop ALL --cap-add NET_RAW --cap-add NET_ADMIN \
  -e WPG_PASSWORD='change me' \
  -e WPG_TX__ALLOWED_IFACES='["eth1"]' \
  -v wpg-data:/var/lib/wpg \
  wpg
```

Or with Compose:

```sh
WPG_PASSWORD='change me' WPG_ALLOWED_IFACES='["eth1"]' docker compose up -d --build
docker compose ps          # shows "healthy" once /api/health answers
docker compose logs -f wpg
```

Compose reads these variables from the environment or a `.env` file:

| Variable | Default | Sets |
|---|---|---|
| `WPG_PASSWORD` | (required) | The admin password or its argon2 hash. Compose refuses to start without it. |
| `WPG_BIND` | `0.0.0.0:8080` | `WPG_SERVER__BIND`, the listen address on the host. |
| `WPG_ALLOWED_IFACES` | `[]` (all) | `WPG_TX__ALLOWED_IFACES`, e.g. `'["eth1"]'`. |
| `WPG_FEATURES` | empty | The `FEATURES` build argument. |

### Settings of the image

| Setting | Image default | Notes |
|---|---|---|
| `WPG_SERVER__BIND` | `0.0.0.0:8080` | With `--network host` this is the host's port. Use `127.0.0.1:8080` to keep it local. |
| `WPG_PASSWORD` | none | A plain password or an argon2id hash. Required for a non-loopback bind: the server refuses to start without a password. With Docker secrets, use `WPG_AUTH__PASSWORD_FILE=/run/secrets/...` instead. |
| `WPG_DATA_DIR` | `/var/lib/wpg` (volume) | Database, user templates, TLS certificate. |
| `WPG_TEMPLATES__LIBRARY_PATHS` | `["/usr/share/wpg/templates"]` | Mount your own library and add its path. |
| `WPG_TX__ALLOWED_IFACES` | all | Interfaces jobs may send on. |

For any other setting, use a `WPG_<SECTION>__<KEY>` variable, or mount a `wpg.toml` and set `WPG_CONFIG`. See the [configuration reference](../reference/config.md).

The process runs as root inside the container, but with only `CAP_NET_RAW` and `CAP_NET_ADMIN`. A non-root user would need file capabilities on the binary. Such a binary fails to execute when the container's capability set lacks one of those capabilities, so the image runs as root.

## Limits

- Use Linux hosts. Docker Desktop on macOS and Windows runs containers inside a VM: `--network host` there is the VM's network, so frames never reach your physical NIC.
- `wpg doctor` inside the container reports the container's view of capabilities and interfaces.
- The image is built without the `dpdk` feature, which would need the DPDK libraries in both stages. Hugepages and `vfio-pci` for DPDK are prepared on the host in any case.
- Without `--network host`, on the default bridge network with `-p 8080:8080`, the web UI works, but jobs can only send on the container's own `eth0`.

## Verification status

Checked in October 2026 (Docker 29.8, Linux 6.18 host, image without extra features):

- `docker build` completed (Trunk web UI and `cargo build --release --locked`); the runtime image is about 170 MB on disk (44 MB compressed).
- `docker run --network host --cap-drop ALL --cap-add NET_RAW --cap-add NET_ADMIN -e WPG_PASSWORD=...`: the health check turned `healthy`, `/api/health` and the web UI answered, and `wpg doctor` inside the container reported raw sockets with `CAP_NET_RAW` / `CAP_NET_ADMIN`.
- `wpg send` with the `afpacket` backend on `lo` inside the container sent 100 frames, and `wpg capture` in the same container received them.
- `--build-arg FEATURES=pcap`: the image ships `libpcap0.8`, `wpg doctor` finds it, and `wpg send --backend pcap` sent 50 frames on `lo`.
- `docker compose up -d --no-build`: the service turned `healthy`, login with `WPG_PASSWORD` succeeded (204) and a wrong password was refused (401). Without `WPG_PASSWORD`, compose refuses to start with the message from the compose file.

The development sandbox only allows HTTPS through its proxy, so `apt-get` there had to be pointed at `https://deb.debian.org` with a throw-away copy of the Dockerfile; the `Dockerfile` in the repository was otherwise used unchanged. Docker Desktop (macOS / Windows) was not checked.

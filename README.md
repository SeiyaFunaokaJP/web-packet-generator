# wpg — web-packet-generator

**English** | [日本語](README.ja.md)

[![CI](https://github.com/SeiyaFunaokaJP/web-packet-generator/actions/workflows/ci.yml/badge.svg)](https://github.com/SeiyaFunaokaJP/web-packet-generator/actions/workflows/ci.yml)
[![Security audit](https://github.com/SeiyaFunaokaJP/web-packet-generator/actions/workflows/audit.yml/badge.svg)](https://github.com/SeiyaFunaokaJP/web-packet-generator/actions/workflows/audit.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

wpg builds packets in a web GUI and sends them at high rates to test network devices and topologies. It is
written entirely in Rust: the packet engine, the server and the WASM frontend. The web UI is embedded in the `wpg`
binary, so a single executable is all you need.

![Building Ethernet / IPv4 / UDP in the packet builder, with a source-address range](docs/en/src/images/builder.gif)

- **Deep protocol support**: more than 180 protocols, including OSI-family protocols such as IS-IS and CLNP.
- **Fast transmission** through AF_PACKET, AF_XDP and DPDK.
- **A GUI and shareable templates**, so anyone can reproduce a test.

> **Status: pre-release (0.x).** Milestones M0 to M11 (engine, transmit and receive, server, GUI, templates,
> P0 to P2 protocols, deployment, documentation) are in place, and the v1.0 release gate (M12) is in progress.
> AF_XDP zero-copy and DPDK on physical NICs, and CML2, are not yet verified on real hardware. See
> [ROADMAP.md](ROADMAP.md) and [CHANGELOG.md](CHANGELOG.md).

Use wpg only on networks and devices you own or are authorised to test. See
[Legal notice and responsible use](#legal-notice-and-responsible-use).

## Quick start

Release binaries are not published yet, so you build wpg from source. You need [rustup](https://rustup.rs) and a
clone of this repository.

Linux / macOS:

```sh
./scripts/setup.sh                 # add --just to also install the just task runner
./scripts/build.sh --release       # or: just release
./target/release/wpg serve
```

Windows (PowerShell). Also install [Npcap](https://npcap.com/#download), which wpg needs to send:

```powershell
.\scripts\setup.ps1                # add -Just to also install the just task runner
.\scripts\build.ps1 -Release       # or: just release
.\target\release\wpg.exe serve
```

Open <http://127.0.0.1:8080>, set the administrator password, and build or send a packet.

From the command line, render a bundled template to a file, then send it on a lab interface. On Linux and macOS:

```sh
./target/release/wpg render templates/examples/arp-sweep.wpg.yaml -o arp.pcapng   # needs no privileges
./target/release/wpg ifaces                                                       # list the interfaces
./target/release/wpg send templates/examples/arp-sweep.wpg.yaml -i eth1 --rate 1000pps
```

Sending needs privileges. `wpg doctor` shows what is missing and how to fix it:

| OS | What sending needs |
|---|---|
| Linux | Run as root, or `sudo setcap cap_net_raw,cap_net_admin+eip ./target/release/wpg` |
| macOS | Run with `sudo`, or make `/dev/bpf*` accessible |
| Windows | Npcap. An Administrator terminal is needed only if Npcap was installed in administrator-only mode. |

Notes on the build:

- The setup script installs the pinned Rust toolchain with the WASM target and [trunk](https://trunkrs.dev), and on
  Windows the Npcap SDK. The script also lists the system packages you must install yourself.
- `./scripts/run.sh` (Windows: `.\scripts\run.ps1`) builds and starts the server in one step.
- Linux sends through AF_PACKET and needs no extra library. macOS and Windows send through libpcap / Npcap, and
  the build scripts add that backend automatically.
- For development with hot reload, use `just run` or `./scripts/run.sh --dev` (needs
  `cargo install cargo-watch --locked`).

Other ways to run wpg:

- **On a Linux lab host over SSH**: `scripts/deploy.sh`, or double-click `scripts\deploy.bat` on Windows. The script
  builds wpg on the host and installs a service. See [Deploying](docs/en/src/operations/deploy.md).
- **With Docker on a Linux host**: `WPG_PASSWORD='change me' docker compose up -d --build`. See
  [Run with Docker](docs/en/src/getting-started/docker.md).

[Choose how to install](docs/en/src/getting-started/overview.md) compares the methods and links to the step-by-step
guide for each OS.

## Key features

- More than 180 protocols: Ethernet, VLAN, IPv4/IPv6, TCP/UDP, routing (OSPF, BGP, IS-IS), OSI (CLNP, ES-IS),
  MPLS / SR / SRv6, tunnels, timing / OAM and application protocols
  ([protocol reference](docs/en/src/reference/protocols.md))
- Lengths, checksums and next-header fields computed automatically, with a manual override for deliberately
  malformed packets
- Field generators (range, list, random, counter, file, expr) that turn one template into a stream of many frames
- Instant preview in the browser: `wpg-core` is compiled to WASM and shared with the server
- YAML templates (`.wpg.yaml`) and bundles (`.wpgbundle`) for sharing, and pcap / pcapng import
- Rate control (pps, bps, % of line rate), bursts, multi-queue and multi-core sending, live statistics
- Receive counters with tcpdump-style filters, signature-based loss / order / latency checks, pcapng capture
- REST API with OpenAPI, password authentication (argon2id), optional TLS
- Declarative protocol definitions: one source drives build, parse, the GUI and the documentation
- UI and messages in Japanese, English, Chinese (Simplified / Traditional), Korean, German, French and Spanish.
  The manual is in Japanese and English.

Out of scope for v1: a capture and analysis tool (wpg does not replace Wireshark), stateful sessions such as full TCP
handshakes, and optimisation for attack tooling.

## Architecture

```
┌──────────────────────────────────────────────────────────────┐
│ Browser (WASM: Leptos)                                       │
│  packet builder GUI, template manager, jobs, stats, i18n     │
└───────────────▲──────────────────────────────▲───────────────┘
                │ REST (JSON)                  │ WebSocket (stats/logs)
┌───────────────┴──────────────────────────────┴───────────────┐
│ wpg-server (axum + tokio) - single binary, embedded assets   │
│  auth, template CRUD, job management, OpenAPI                │
├──────────────────────────────────────────────────────────────┤
│ wpg-core (pure Rust, WASM-capable)                           │
│  protocol definition engine, build/parse, generators         │
├──────────────────────────────────────────────────────────────┤
│ wpg-tx (TxBackend trait)                                     │
│  pcap/Npcap | AF_PACKET | AF_XDP | DPDK | pcap file output   │
└──────────────────────────────────────────────────────────────┘
```

Workspace crates: `wpg-core`, `wpg-protocols`, `wpg-tx`, `wpg-rx`, `wpg-template`, `wpg-i18n`,
`wpg-server`, `wpg-cli` (binary `wpg`), `wpg-web`.

## Transmission backends

| Backend | OS | Expected performance | Notes |
|---|---|---|---|
| `pcap` (libpcap / Npcap / BPF) | Windows / macOS / Linux | up to several hundred kpps | Portable fallback |
| `afpacket` (TPACKET_V3 + `sendmmsg`) | Linux | ~1-3 Mpps/core | Main path on CML2 Ubuntu (virtio); needs CAP_NET_RAW |
| `afxdp` | Linux 5.10+ (`--features afxdp`) | several Mpps/core | Driver support for zero-copy; zero-copy/copy auto (zero-copy not yet verified on real NICs) |
| `dpdk` | Linux | 10 Mpps+/core | `--features dpdk`, DPDK 24.11 LTS (23.11 also); verified on virtual devices only |
| `pcapfile` | all | n/a | Writes pcapng instead of sending (dry run, CI) |
| `null` | all | n/a | Benchmarks and tests |

Minimum supported OS: Windows 10 21H2, macOS 12, Ubuntu 20.04 (glibc 2.31). Windows sends through Npcap only,
which suits GUI use at low to medium rates.

## Documentation

The manual is published at <https://seiyafunaokajp.github.io/web-packet-generator/> in English and Japanese. It
covers installation, tutorials, the protocol, CLI, API and configuration references, operations and the developer
guide.

The sources are mdBook projects in [`docs/en`](docs/en/src/SUMMARY.md) and [`docs/ja`](docs/ja/src/SUMMARY.md).
Build them locally with `just docs` (needs `cargo install mdbook --locked`).

## Roadmap

Milestones M0 to M12 and their status are in [ROADMAP.md](ROADMAP.md). The detailed specification is in
[`docs/spec/`](docs/spec/README.md) and the design decisions in [`docs/adr/`](docs/adr/README.md) (both written in
Japanese). Changes are listed in [CHANGELOG.md](CHANGELOG.md).

## Legal notice and responsible use

wpg is a **network verification tool**. Use it **only on networks and devices you own or are explicitly
authorised to test**, such as isolated lab or test networks. Sending crafted or high-rate traffic to
production networks or third-party systems can disrupt services and may be illegal. It is not designed or
optimised for attacks. **You are solely responsible for how you use this software**; the authors and
contributors accept no liability for damage or misuse (see the disclaimer of warranty in the licences).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) ([日本語](CONTRIBUTING.ja.md)) and the
[Code of Conduct](CODE_OF_CONDUCT.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work
by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms
or conditions.

# Crate layout

The repository is a Cargo workspace. The crates are in `crates/`. Next to `crates/` are:

| Directory | Contents |
|---|---|
| [`locales/`](add-i18n.md) | User-facing strings |
| `templates/` | Sample templates |
| `tests/` | Golden pcap tests (the `wpg-golden-tests` crate) |
| `docs/` | Documentation |
| `e2e/` | End-to-end tests of the web UI |

## The crates

| Crate | Role | wasm32 |
|---|---|---|
| `wpg-core` | Protocol definition IR, packet build/parse, field generators and lint diagnostics (`diag::keys`). OS-independent | ✓ |
| `wpg-protocols` | Built-in protocol definitions (Ethernet through IS-IS / CLNP). A Rust macro compiles them to the `wpg-core` IR | ✓ |
| `wpg-i18n` | Fluent-based i18n (ja / en / zh-CN / zh-TW / ko / de / fr / es); embeds `locales/<lang>/main.ftl` with `include_str!` | ✓ |
| `wpg-template` | Template file format (`.wpg.yaml` / JSON), schema versioning and (de)serialisation | |
| `wpg-tx` | Transmit backends (`null`, `pcap`, AF_PACKET, AF_XDP, DPDK) behind the `TxBackend` trait | |
| `wpg-rx` | Receive backends (`null`, `pcapfile`, AF_PACKET, `pcap`), capture filters, counters and signature verification (loss, reordering, duplicates, latency) | |
| `wpg-sys` | OS facts: network interfaces, privileges, kernel, hugepages, Npcap / libpcap detection, the `doctor` checks | |
| `wpg-log` | Logging setup: a tracing subscriber (pretty / JSON), rolling log files and a broadcast sink for live streaming | |
| `wpg-snmp` | SNMP manager behind the SNMP tool: v1 / v2c / v3 client, trap receiver, MIB parser | |
| `wpg-dhcp` | DHCPv4 / DHCPv6 server and router advertisements for test networks | |
| `wpg-server` | axum HTTP / WebSocket server with the web UI embedded | |
| `wpg-cli` | The command line (`serve`, `send`, `render`, `import`, `template`, `doctor` and more). Builds the `wpg` binary | |
| `wpg-web` | Leptos (CSR) web UI, compiled to WASM with Trunk | ✓ |
| `dpdk-sys` | Raw FFI to DPDK (24.11 / 23.11 LTS), generated with bindgen. A C shim (`wpg_` prefix) wraps `rte_errno` and the inline fast path, such as `rte_eth_tx_burst` and `rte_pktmbuf_alloc`. The crate is empty unless the `link` feature is on; the `dpdk` feature of `wpg-tx` enables it. See ADR-0004 | |
| `wpg-testutil` | Test helpers: pcap / pcapng reader and writer, hex helpers, golden-file assertions (not published) | |

The `wpg-golden-tests` crate in `tests/` holds the golden pcap byte checks and the tshark cross-check (`cargo test -p wpg-golden-tests`).

## The wasm32 constraint

The web UI runs `wpg-core`, `wpg-protocols`, `wpg-i18n` and `wpg-web` in the browser, so these four crates must build for `wasm32-unknown-unknown`. Do not use file I/O, threads or OS-specific crates in them. CI and `just check-wasm` run this check:

```sh
cargo check -p wpg-core -p wpg-protocols -p wpg-i18n --target wasm32-unknown-unknown
```

The crates that touch the network or the OS, such as `wpg-tx`, `wpg-rx` and `wpg-sys`, are native-only. Put new build or parse logic in the OS-independent `wpg-core` when it fits there.

# Changelog

All notable changes to wpg are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/). Entries are written in English; the milestone numbers
(M0 to M13) refer to [ROADMAP.md](ROADMAP.md).

When you cut a release, move the entries under **Unreleased** into a new version section, add the upgrade
notes (template schema, database, configuration; see the "Upgrading" page of the manual) and follow the
release procedure in the developer guide.

## [Unreleased]

Everything below is the initial development towards 1.0. No version has been tagged yet.

### Added

#### Packet engine and protocols

- Protocol definition IR in `wpg-core`, written with Rust macros or YAML, driving build, parse, constraint
  checks, the GUI field editors and the generated documentation (M1).
- Automatic lengths, checksums and next-header fields with Auto / Manual per field, and deliberate
  malformed packets (wrong checksums and lengths, truncation, bad FCS) (M1).
- User-defined protocols (`protocols.d/`, spec §2.1 P3): YAML files with new protocol definitions and
  bindings under existing protocols (`bind: [{under: udp, value: 47000, protocol: ...}]`), loaded by
  `[protocols] dirs` in `wpg.toml`, the global `--protocols-dir` option or `WPG_PROTOCOLS_DIR`, served to the
  web UI by `GET /api/protocols/extensions`, with an example in `examples/protocols.d/`.
- IR building blocks for demultiplexing by peeked nibble, remaining length and source port, list counts,
  NUL-terminated strings, checksum exclusions, TLV fill and head octets, alignment padding, and lengths
  counted from fields or offsets (M6, M7).
- P0 protocols: Ethernet II, 802.3 with LLC / SNAP, 802.1Q, QinQ, ARP, IPv4 with options, IPv6 with
  extension headers, ICMPv4, ICMPv6 with NDP, TCP with options, UDP and payload layers (M1).
- P1 protocols: LLDP, CDP, STP / RSTP / MSTP, LACP, EAPOL, PPPoE, PPP; VXLAN, GRE, NVGRE, MPLS,
  MPLS-in-UDP, L2TP, GTP-U, Geneve, IP-in-IP; OSPFv2 / v3, BGP, RIP, RIPng, EIGRP; VRRP, HSRP, GLBP;
  IGMP, MLD, PIM; DHCPv4 / v6, DNS, NTP, SNMP, Syslog, RADIUS, TFTP (M6).
- P2 protocols: OSI encapsulation over LLC `0xfe` and PPP with the NSAP type; IS-IS (Hellos, LSP, CSNP,
  PSNP, main TLVs and sub-TLVs, Fletcher checksum, Hello padding); CLNP and ES-IS; SCTP with CRC32c;
  OSPF opaque LSAs and segment routing, BGP multiprotocol, VPN and EVPN NLRI; LDP, RSVP-TE, BFD and
  Micro-BFD; SRv6 SRH and SR-MPLS; PTP, ESMC, Ethernet CFM / Y.1731, ERPS R-APS and 802.3ah OAM;
  MACsec, GTPv2-C, Diameter, SIP and RTP / RTCP (M7).
- Golden byte tests and `tshark -V` cross-checks for the protocols, and `proptest` round trips (M1, M6, M7).
- Golden pcaps for every P0 / P1 protocol (built from the bundled samples), each cross-checked by tshark
  with decoded-field expectations; the tshark CI job is now required (M12).
- Field generators (range, list, random, random MAC, counter, file, expr) combined by zip, product or
  nested order, and a stream expander that pre-renders or builds on the fly (M1).

#### Transmit and receive

- `TxBackend` with the `null`, `pcapfile`, `pcap` (libpcap / Npcap / BPF), `afpacket` (TPACKET_V3 ring and
  `sendmmsg`), `afxdp` (copy / zero-copy, optional feature) and `dpdk` (DPDK 24.11 / 23.11 LTS through the
  `dpdk-sys` bindings, optional feature) backends (M2, M8).
- Rate control in pps, bps, line-rate percent and inter-frame gap, bursts, ramp-up, scheduled start,
  TSC clock, busy-poll waiting and accuracy reporting (M2, M8).
- Multi-queue, multi-core sending with `--workers`, core pinning and NUMA-aware placement (`--auto-pin`) (M8).
- `wpg bench`, the performance baseline in `docs/perf.md` and a nightly benchmark job with thresholds (M2, M8).
- Linux check on WSL2 (Ubuntu 24.04, kernel 6.18): the libpcap backend sends over a veth pair, and
  `afpacket` reaches 2-3 Mpps on one core with the TX ring (`docs/perf.md`) (M12).
- Receive counters with a tcpdump-style filter evaluated in user space, `wpg capture`, the first frames
  and pcapng output, and send-signature verification for loss, ordering, duplicates and latency (M9).

#### Server, CLI and GUI

- `wpg serve`: axum server with embedded assets, REST API with OpenAPI and Swagger UI, WebSocket
  statistics and logs, argon2id password authentication, sessions and rate limiting, localhost-only
  mode without a password, TLS with a generated self-signed certificate, `wpg.toml` with environment
  and CLI overrides, a job manager and transmit limits (allowed interfaces, maximum rate) (M3).
- CLI subcommands `serve`, `send`, `render`, `import`, `template`, `ifaces`, `doctor`, `bench`,
  `capture` and `config` (M3, M9, M10).
- Leptos web UI: packet builder with drag-and-drop layers, typed field editors, Auto / Manual toggles,
  linked hex and tree views with hex editing, in-browser WASM preview checked against the server,
  generator settings with count and duration estimates, jobs with live charts, template library,
  receive page, settings, undo / redo, keyboard operation and Japanese / English UI (M4, M9).
- Playwright end-to-end tests of the UI, including smoke tests of the SNMP, terminal and receive screens (M4, M9, M12).
- Field descriptions of the P0 protocols (Ethernet II, 802.3, LLC, SNAP, 802.1Q / 802.1ad, IPv4, IPv6 and
  its extension headers, ICMPv4 / ICMPv6, NDP, TCP, UDP, payload) in all eight languages; the packet
  builder shows every field's description under the field name, and the generated protocol
  reference lists them (M11).
- Packet builder is strict by default: computed fields (lengths, checksums, counts, padding) stay locked
  and out-of-spec findings are errors that block Save / New job; an "Allow irregular" switch unlocks
  them for malformed test traffic (and turns on by itself for templates that are already out of spec).
  Every field shows an input prefilled with its default, enums get a picker, the field editor takes the
  widest column, and an empty builder offers common stacks (Ethernet / IPv4 / UDP, ...).
- UI, CLI, API and error messages in Simplified Chinese, Traditional Chinese, Korean, German, French and
  Spanish besides Japanese and English, picked from the browser language, `Accept-Language` or `LANG`
  (Chinese by script and region), with a language menu in the header; the manual and the bundled
  template descriptions stay Japanese / English, falling back to English.

- SNMP manager tool (ADR-0010, new `wpg-snmp` crate, `/snmp` screen, `/api/snmp/*`, `[snmp]` in
  `wpg.toml`): Get / GetNext / GetBulk / Walk / Set, trap and inform send / receive, SNMP v1 / v2c and v3
  (USM auth MD5 / SHA-1 / SHA-2, privacy DES / AES), MIB upload with an SMIv1 / SMIv2 parser and a MIB
  tree browser, readable values (enum labels, DISPLAY-HINT, TimeTicks, units, tables keyed by INDEX,
  counter rates), and pcap / pcapng recording of the exchanged messages.
- Web terminal (ADR-0011, `/terminal` screen, `/api/terminal/*`, `[terminal]` in `wpg.toml`, off by
  default): SSH (password, private key, keyboard-interactive) and Telnet sessions in the browser with
  xterm.js, tabs, SSH jump hosts (ProxyJump, up to 4 hops, SSH or Telnet behind them), trust-on-first-use
  host keys, a target allowlist, session logs and audit events.
- DHCP server tool (ADR-0012, new `wpg-dhcp` crate, `/dhcp` screen, `/api/dhcp*`, `[dhcp]` in
  `wpg.toml`, Linux only): DHCPv4, DHCPv6 IA_NA / IA_PD and router advertisements on one test
  interface, leases, a live activity log, and static interface addresses added by netlink.
- SNMP MIB tree per module (its top nodes instead of 1.3.6.1), Get / GetNext / Walk straight from the
  node details, and a tree picker with check boxes for the OID field. Walk now covers every OID in the
  field (`/api/snmp/walk` takes `oids`), table view keeps the bindings outside the tables, and the
  results name the requested OIDs and explain noSuchObject after a Get and GetBulk running past the
  subtree.

#### Templates

- YAML / JSON template format (`schema: 1`) with a published JSON Schema, `wpg template lint`, variables
  overridable at run time, `.wpgbundle` export / import, multiple library paths with hot reload, and
  pcap / pcapng and hex-dump import (M5).
- Bundled library: samples for every protocol, scenarios (ARP sweeps, SYN flood, port scan, QinQ, NDP and
  RA, ping and TTL sweeps, QoS matrix, MTU probe, frame-size sweep, MAC flood, SR-MPLS sweep, DHCP
  DISCOVER load), interop checks against FRR and real routers, and malformed packets (M5 to M11).
- `wpg template migrate` and the schema migration mechanism (M10).

#### Deployment and operations

- `scripts/build.sh` / `build.ps1`, `scripts/deploy.sh` (copy, `setcap`, systemd, health check,
  rollback, `--dpdk` host preparation), release archives for Linux, macOS and Windows built by
  `scripts/release.sh` and the release workflow, Dockerfile and compose file, systemd, launchd and
  Windows service samples (M0, M10).
- `wpg doctor` environment checks (privileges, kernel features, Npcap, libpcap, hugepages) (M2). On
  Windows the privilege check follows Npcap's administrator-only setting: ok when unelevated with the
  default install, a failure in administrator-only mode (M10).
- The macOS and Windows release archives include the libpcap / Npcap backend, the only way to send on
  those systems. `wpg.exe` delay-loads `wpcap.dll` and finds it in `System32\Npcap` itself, so it starts
  without Npcap, works without the WinPcap-compatible mode, and reports a missing Npcap instead of
  crashing. `scripts/build.sh` adds the backend on macOS, `scripts/build.ps1` when the Npcap SDK is found,
  and `scripts/release.sh` fetches a pinned Npcap SDK for Windows targets (M10).
- Windows: `wpg doctor` fails the new `backend.pcap` check when `wpg.exe` was built without the Npcap
  backend, and the administrator-only hint also suggests reinstalling Npcap without that option;
  `scripts/build.ps1` also finds the Npcap SDK in `C:\npcap-sdk-<version>` or `NPCAP_SDK` (M10).
- `scripts/smoke-archive.sh` (`just smoke-archive`) and release-workflow jobs, also run on pull requests
  touching the packaging, that test each archive, the launchd daemon with pcap send / receive on macOS,
  the Windows scheduled task and the no-Npcap path, `build.ps1`, and the Docker compose setup (M10).
  A tag is published only once all of them pass, and the release builds pin their trunk version.
  `scripts/release.sh` and `scripts/build.sh` no longer hand trunk an empty `NO_COLOR` (trunk 0.21
  refused to build), and the Docker health check asks the address in `WPG_SERVER__BIND` rather than
  always `127.0.0.1` (M10).

- Interactive deploy wizard: `scripts/deploy.bat` / `deploy.ps1` for Windows and `scripts/deploy.sh` without
  arguments ask for the host, SSH user / password / port and the options, install an SSH key, and can
  build wpg on the target from source (`scripts/lib/remote-*.sh`); `setcap` now also grants
  `cap_net_bind_service` for the SNMP trap receiver.
- Unattended deploys: answer files (`--config`, the wizard's `deploy.conf` format with `[host ...]` sections)
  and `--targets` files for several hosts (optionally in parallel), `--yes` without prompts (secrets from an SSH
  key, `WPG_DEPLOY_*_PASSWORD`, password files or Windows DPAPI files), `--json` summaries, documented exit
  codes, `--skip-if-current` (a deploy stamp on the host) and `--check-config`; the wizard offers to save its
  answers as an answer file with the matching cron / `schtasks` line.
- Deploys can pin the DHCP server's interface and give it static addresses (`--dhcp-iface` /
  `--dhcp-iface-addr`, `-DhcpIface` / `-DhcpIfaceAddr`, `dhcp_iface` / `dhcp_iface_addr` in answer files,
  a wizard question that refuses the management interface): `WPG_DHCP__IFACE`, a netplan file and a
  `CAP_NET_BIND_SERVICE` drop-in. The uploaded binary is made executable before it is run (scp from
  Windows drops the execute bit).

#### Usability, build and extensibility (M13)

- Builder: "New job" saves unsaved edits first and asks for a name when needed; restored drafts are
  marked and can be discarded; palette load errors, empty searches and an "Add layer" button on narrow
  screens; a quieter toolbar with a More menu, "Packet 1 of N" and a parity badge only on a mismatch.
- Jobs: forms ask before discarding changes; finished jobs offer "Run again" and "Edit as new job" and link
  their templates; the job form preselects the interface, folds advanced settings and writes to a file with
  a checkbox.
- First run: a "Get started" card on the dashboard, empty states with next steps, template cards with
  visible Send / Open actions, dismissable error toasts mirrored in the logs panel, and visible errors when
  user-defined protocols fail to load.
- `scripts/setup.sh` / `setup.ps1` and `just setup`, with the trunk and Npcap SDK versions pinned in
  `scripts/versions.env`; Windows variants of the justfile recipes; `just check` and `just ci`; build
  scripts build only `wpg-cli` and run on three OSes in CI.
- The server rebuilds when the web UI is rebuilt; `wpg serve` and `wpg doctor` report a missing web UI,
  and doctor checks the pcap backend on macOS and skips the libpcap check when pcap is not built in.
- Global `--config` / `WPG_CONFIG` read by every command (`[protocols] dirs`, `[tx] default_backend` and
  `max_rate` in `send`); `--json` for `render` and `template lint / show / list`; `render -o -`; exit
  status 3 for template errors.
- `wpg protocols list / show / check` and `POST /api/protocols/reload` with a Reload button in Settings.
- API tokens for scripts (`Authorization: Bearer wpg_...`, stored as SHA-256 hashes, optional expiry,
  managed in Settings, by `/api/tokens` and by `wpg config token`) and `wpg remote` to list, start, stop
  and wait for jobs and to list and push templates on a running server.
- `--set LAYER.FIELD=VALUE`, `--gen LAYER.FIELD=GEN` and `--vars-file` on `send`, `render`, `bench` and
  `template show`.
- Typed template variables (`type`, `choices`, `min` / `max`, `required`) checked by lint, the CLI, the
  API and typed inputs in the job form.
- Traffic test page (`/test`, `g x`): transmit and receive ports, streams with shares, rate, duration and
  packet count on one screen; "Start test" creates a signed job and a verifying capture on the receive
  port and shows sent, received, lost, reordered and duplicate frames, latency and jitter per stream while
  the test runs. The setup and the last result are remembered in the browser.
- Jobs take `"continuous": true`: the streams repeat until the request's `count` or `duration`, or until
  the job is stopped, and the template's own `tx.count` / `tx.duration` are not used as limits.
- Interfaces are listed by their OS name on the dashboard and in the job, capture and test forms (adapter
  names instead of GUIDs on Windows); the sidebar is grouped into "Traffic" and "Tools".
- Configurable limits: `[tx] prerender_max_bytes`, `prerender_max_packets`, `ring_bytes` and `[server]
  preview_max`, `job_history`, `job_history_db`, with matching `send` / `bench` options.

#### Documentation

- Japanese and English manuals (mdBook): installation on three OSes, permissions and first login,
  seven tutorials (ARP sweep, VLAN SYN flood, IPv6 NDP, rate control, pcap replay, DHCP server load,
  IS-IS adjacency), operations (deployment, services, Docker, upgrades, DPDK / AF_XDP, CML2, interop,
  tuning, security, receive and verification), developer guide, FAQ and troubleshooting, legal notice,
  and screenshots (M11).
- English / 日本語 language switcher in the menu bar of every manual page (`docs/lang-switch.js`), a landing
  page that redirects by the last choice or the browser language, and publication of both books to GitHub
  Pages by the `Docs` workflow on every push to `main` that touches `docs/` (M11, M12).
- Protocol, CLI, API, configuration and template schema references generated from the code with
  `wpg docs gen` (M11).
- Architecture decision records `docs/adr/0001` to `0009` and the split specification in `docs/spec/` (M0).

### Security

- `packaging/windows/wpg-service.ps1` creates the configuration and data directories for `SYSTEM` and
  Administrators only: other users could otherwise read the password hash, the database and the TLS key
  under `C:\ProgramData` (M10).
- `cargo audit` and `cargo deny` run in CI; the deprecated `serde_yaml` was replaced with the maintained
  `serde_norway` fork (RUSTSEC-2024-0449) (M12).
- Dependency updates: `zip` 9 (RUSTSEC-2026-0367 / 0368 / 0369, also via `utoipa-swagger-ui` 10.0.2), `rustls` 0.23.46,
  `rustls-webpki` 0.103.16 and `webpki-roots` 1.0.11 (RUSTSEC-2026-0346 to 0349, 0381, 0382), `tokio` 1.54
  (RUSTSEC-2026-0386), plus `toml` 1, `rusqlite` 0.40, `sha2` 0.11, `tokio-tungstenite` 0.29 and `bindgen` 0.73.

- RUSTSEC-2023-0071 (`rsa`, Marvin attack; pulled in by `russh` for the web terminal) is ignored in
  `deny.toml` / `.cargo/audit.toml`: wpg only signs with and verifies RSA keys and never decrypts.
- Dependency updates: `quinn-proto` 0.11.19 (RUSTSEC-2026-0523, 0524), `quinn-udp` 0.5.16 (RUSTSEC-2026-0538),
  `rustix` 1.1.6 (RUSTSEC-2026-0486), `cookie` 0.18.3 (RUSTSEC-2026-0594) and `url` 2.5.9 (RUSTSEC-2026-0592).
- Dependency updates: `ecdsa` 0.17.1 and `p521` 0.14.1 (RUSTSEC-2026-0675, 0662; pulled in by `russh` for the
  web terminal), `russh` 0.66.2 (GHSA-x27v-4rm5-89m6), plus `rusqlite` 0.44 and `windows-sys` 0.101. `russh` no
  longer depends on the unmaintained `chrono`, so RUSTSEC-2026-0543 is not ignored any more.

### Known limitations

- AF_XDP zero-copy, DPDK on physical NICs and the virtio PMD, and the CML2 deployment are not yet
  verified on real hardware.
- Binaries are not signed or notarised on macOS and Windows.
- Sending through Npcap on Windows is not covered by CI (Npcap cannot be installed unattended on the
  runners); it is checked by hand on Windows 11.
- wpg is stateless: no TCP handshakes, DHCP leases, LSP flooding or other protocol state machines.

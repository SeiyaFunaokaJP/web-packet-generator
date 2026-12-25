# Introduction

wpg (web-packet-generator) builds packets in a web GUI and sends them at high rates to test network devices. It supports more than 180 protocols, including OSI-family protocols such as IS-IS and CLNP. One `wpg` binary runs on Linux, macOS and Windows and contains the server, the web UI and the command-line tool.

Only send on networks you own or are authorised to test. See the [legal notice](legal.md).

![Building Ethernet / IPv4 / UDP in the packet builder, with a source-address range](images/builder.gif)

## Start here

1. [Choose how to install](getting-started/overview.md): build from source, deploy to a Linux lab host over SSH, or run with Docker.
2. Follow the install page for that method. It takes you from the build to your first frames on the wire.
3. [First login](getting-started/first-login.md): set the password and learn the screens.
4. Work through the tutorials, starting with the [ARP sweep](tutorials/arp-sweep.md).

Sending is the only step that needs privileges. The web UI and rendering a template to a pcapng file work without them.

## Concepts

| Term | Meaning |
|---|---|
| Template | A `.wpg.yaml` file that describes a packet as a stack of layers (`ethernet2`, `ipv4`, `udp`, ...) with field values, variables and generators. Templates are what you save, share and send. See the [template schema](reference/template-schema.md). |
| Library | The template directories wpg loads, `./templates` by default. The bundled library has `examples`, `protocols`, `scenarios`, `malformed` and `interop`. |
| Generator | A field value that changes from frame to frame: a range, a list, random values, a counter, values from a file or an expression. One template can produce a stream of many frames. |
| Builder | The screen where you edit a template layer by layer and see the hex dump and field tree update. |
| Job | One run of a template on an interface, with a rate (pps, bps or % of line rate) and a count or duration. Jobs show live statistics. |
| Backend | How frames leave the machine. Linux has `afpacket`, `afxdp` and `dpdk`. Every OS has `pcap` (libpcap / Npcap / BPF). `pcapfile` writes a pcapng file instead of sending (a dry run), and `null` is for benchmarks. |
| `wpg doctor` | The self-check for privileges, interfaces, kernel features and libraries. It prints the fix for each failed check. |

The `wpg` binary is both the server (`wpg serve`) and a command-line tool (`wpg send`, `wpg render`, `wpg template lint`, ...). See the [CLI reference](reference/cli.md).

## How this manual is organised

| Part | Contents |
|---|---|
| Getting Started | Installation, permissions and the first login |
| Tutorials | Complete tasks: an ARP sweep, rate control, pcap replay, an IS-IS adjacency |
| Feature guides | The traffic test, receive and verification, the web terminal, the SNMP tool and the DHCP server |
| Reference | Generated pages for every protocol, the template schema, the API, the CLI and `wpg.toml` |
| Operations | Deployment, services, Docker, upgrades, fast backends, tuning, authentication and TLS |
| Developer Guide | The crate layout and how to add protocols and translations |
| Troubleshooting | The `wpg doctor` checks and common problems |

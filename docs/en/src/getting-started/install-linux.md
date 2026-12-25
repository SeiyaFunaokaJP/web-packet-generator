# Install on Linux

Supported: Ubuntu 20.04 or later (glibc 2.31) and comparable distributions. Release binaries are not published yet, so you build wpg from source. The result is a single `wpg` executable with the web UI embedded.

To install wpg as a service on a lab host instead, use [`scripts/deploy.sh`](../operations/deploy.md).

## 1. Install the prerequisites

```sh
# Rust toolchain installer (rustup.rs) and a C toolchain for linking
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
sudo apt install build-essential pkg-config git

git clone https://github.com/SeiyaFunaokaJP/web-packet-generator.git
cd web-packet-generator
./scripts/setup.sh          # add --just to also install the just task runner
```

`scripts/setup.sh` installs the pinned Rust toolchain with the WASM target and a prebuilt `trunk` (the web UI bundler). The versions are pinned in `rust-toolchain.toml` and `scripts/versions.env`.

Optional packages:

| Package | Needed for |
|---|---|
| `libpcap-dev` | The libpcap backend (`--features pcap`). Linux sends through AF_PACKET by default, which needs no library. |
| `tshark` | Inspecting the generated captures in the tutorials |

## 2. Build

```sh
./scripts/build.sh --release        # or: just release
```

The script builds the web UI with `trunk`, then the `wpg` binary with `cargo`. The last line printed is `==> done: target/release/wpg`.

Add `--features pcap`, `--features afxdp` or `--dpdk` for the optional backends. If `trunk` is missing, the script builds the binary without the web UI.

## 3. Check the build without privileges

Rendering to a file needs no privileges:

```sh
./target/release/wpg doctor
./target/release/wpg template lint templates/examples/*.wpg.yaml
./target/release/wpg render templates/examples/arp-sweep.wpg.yaml -o /tmp/arp.pcapng
```

`wpg doctor` reports what is missing for sending. A failing `caps.raw_socket` check is expected until the next step.

## 4. Allow sending

Run wpg as root, or grant the capabilities to the binary:

```sh
sudo setcap cap_net_raw,cap_net_admin+eip ./target/release/wpg
./target/release/wpg doctor
```

The capabilities are lost when the file is replaced, so run `setcap` again after every build. See [Permissions](permissions.md).

## 5. Start the server

```sh
./target/release/wpg serve
```

wpg listens on `127.0.0.1:8080` and loads the templates under `./templates`. Open <http://127.0.0.1:8080> and continue with [First login](first-login.md).

To reach the server from another machine, set a password and start with `--bind 0.0.0.0:8080`. You can also set `bind` in `wpg.toml`, which `wpg config init` creates. See [Configuration](../reference/config.md).

## 6. Send your first frames

```sh
./target/release/wpg ifaces
./target/release/wpg send templates/examples/arp-sweep.wpg.yaml -i eth1 --rate 1000pps
```

Replace `eth1` with a lab interface listed by `wpg ifaces`. Only send on networks you own or are authorised to test.

Continue with the [ARP sweep tutorial](../tutorials/arp-sweep.md).

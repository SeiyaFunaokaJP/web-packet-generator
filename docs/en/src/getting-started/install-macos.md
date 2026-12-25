# Install on macOS

Supported: macOS 12 or later. Release binaries are not published yet, so you build wpg from source. The result is a single `wpg` executable with the web UI embedded.

On macOS wpg sends through libpcap, which macOS includes. No extra library is needed.

## 1. Install the prerequisites

```sh
xcode-select --install                     # compiler and linker
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
brew install wireshark                     # optional: tshark, and ChmodBPF (step 4)

git clone https://github.com/SeiyaFunaokaJP/web-packet-generator.git
cd web-packet-generator
./scripts/setup.sh                         # add --just to also install the just task runner
```

`scripts/setup.sh` installs the pinned Rust toolchain with the WASM target and a prebuilt `trunk` (the web UI bundler). The versions are pinned in `rust-toolchain.toml` and `scripts/versions.env`.

## 2. Build

```sh
./scripts/build.sh --release        # or: just release
```

The last line printed is `==> done: target/release/wpg`.

On macOS the script always adds the libpcap backend (the `pcap` feature), because wpg cannot send without it. `--no-pcap` leaves the backend out.

## 3. Check the build without privileges

```sh
./target/release/wpg doctor
./target/release/wpg template lint templates/examples/*.wpg.yaml
./target/release/wpg render templates/examples/arp-sweep.wpg.yaml -o /tmp/arp.pcapng
```

## 4. Allow sending

wpg sends through `/dev/bpf*`. Choose one:

- Run wpg with `sudo`.
- Make the devices accessible. Wireshark's ChmodBPF helper does this for members of the `access_bpf` group.

`wpg doctor` prints the hint for your machine. See [Permissions](permissions.md).

## 5. Start the server

```sh
./target/release/wpg serve
```

wpg listens on `127.0.0.1:8080` and loads the templates under `./templates`. Open <http://127.0.0.1:8080> and continue with [First login](first-login.md).

## 6. Send your first frames

```sh
./target/release/wpg ifaces
sudo ./target/release/wpg send templates/examples/arp-sweep.wpg.yaml -i en0 --rate 1000pps
```

Replace `en0` with a lab interface listed by `wpg ifaces`. Only send on networks you own or are authorised to test.

Continue with the [ARP sweep tutorial](../tutorials/arp-sweep.md).

## Run a release archive past Gatekeeper

Release archives are not signed or notarised. The archives are `wpg-<version>-aarch64-apple-darwin.tar.gz` for Apple silicon and `wpg-<version>-x86_64-apple-darwin.tar.gz` for Intel, and both include the libpcap backend.

A file downloaded with a browser gets the `com.apple.quarantine` attribute. Gatekeeper then refuses to run the file and reports that Apple cannot check “wpg” for malicious software, or that the file is damaged. A build from source is not affected.

Verify the download, then remove the attribute from the extracted files:

```sh
shasum -a 256 -c wpg-0.2.0-aarch64-apple-darwin.tar.gz.sha256   # or compare with SHA256SUMS
tar -xzf wpg-0.2.0-aarch64-apple-darwin.tar.gz
xattr -dr com.apple.quarantine wpg-0.2.0-aarch64-apple-darwin
./wpg-0.2.0-aarch64-apple-darwin/wpg --version
```

Other ways:

- Download with `curl -LO` instead of a browser. `curl` does not set the quarantine attribute.
- Run wpg once, then choose **Open Anyway** in **System Settings → Privacy & Security**. macOS asks once more on the next start.

Control-click → Open in Finder does not work for command-line tools, and macOS 15 removed that shortcut.

Do not disable Gatekeeper globally (`spctl --master-disable`). Every new download is quarantined, so remove the attribute again after each upgrade.

To start wpg at boot, see [Running as a service](../operations/services.md).

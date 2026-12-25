# Release process

## Versioning

The workspace has one version: `[workspace.package] version` in `Cargo.toml`. Each crate uses `version.workspace = true`. Versions follow [Semantic Versioning](https://semver.org/). Breaking changes are possible until v1.0.

## Release gates

Before you tag, all of the following must pass: the usual pre-push checks, plus the protocol and security checks.

```sh
# Pre-push checks (just ci)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-fail-fast
cargo check -p wpg-core -p wpg-protocols -p wpg-i18n --target wasm32-unknown-unknown

# Protocols: golden pcaps and the tshark cross-check (just tshark)
cargo test -p wpg-golden-tests
WPG_TSHARK=1 cargo test -p wpg-golden-tests -- --ignored

# Security (just audit / just deny)
cargo audit
cargo deny check
```

The v1.0 release gate ([ROADMAP.md](https://github.com/SeiyaFunaokaJP/web-packet-generator/blob/main/ROADMAP.md), M12) additionally requires:

- The golden pcaps and tshark cross-checks of every P0 and P1 protocol pass.
- wpg builds, starts and sends with the pcap backend on all three operating systems.
- The end-to-end tests of the web UI pass (`just e2e`), and no language lacks a key (`cargo test -p wpg-i18n`).
- If the UI changed, the screenshots and the builder GIF in `docs/{ja,en}/src/images/` are regenerated with `just screenshots`. Review the images before you commit them.
- The documentation is complete in ja and en, and `docs/build.sh` passes.
- `CHANGELOG.md` is up to date.

## Steps

1. Pass every gate above.
2. In `CHANGELOG.md`, move the **Unreleased** entries into a section for the new version (`## [X.Y.Z] - YYYY-MM-DD`). Add anything missing since the last tag from the Conventional Commits. Call out upgrade notes: changes to the template schema, the database or the configuration (see [Upgrading](../operations/upgrade.md)).
3. Bump the workspace version in `Cargo.toml`, and the `version` of the internal `wpg-*` entries in `[workspace.dependencies]`. Run `cargo check` to update `Cargo.lock`.
4. Commit as `release: vX.Y.Z` and create an annotated tag `vX.Y.Z` (`git tag -a vX.Y.Z -m "wpg X.Y.Z"`).
5. Push the tag (`git push origin vX.Y.Z`). `.github/workflows/release.yml` builds the archives, writes `SHA256SUMS` and creates the GitHub Release with generated notes.
6. Edit the release notes on GitHub.

A tag with a hyphen (`v1.0.0-rc.1`) becomes a pre-release. `scripts/release.sh` fails when the tag does not match the workspace version.

### Test the pipeline without releasing

The workflow also builds and tests the archives without publishing anything, and keeps them as workflow artifacts, in two cases:

- You run the workflow manually (`workflow_dispatch`).
- A pull request touches the packaging: `scripts/release.sh`, `scripts/smoke-archive.sh`, `scripts/build.ps1`, `packaging/`, the Docker files, the workflow itself or the Npcap loading code.

## Binary distribution

`.github/workflows/release.yml` builds the releases in three stages:

1. Each target is built on its own runner by `scripts/release.sh` and checked by `scripts/smoke-archive.sh`.
2. Further jobs test the archives on their operating system (see [What CI checks](#what-ci-checks)).
3. Once every other job has passed, a final job publishes a GitHub Release with all archives and a `SHA256SUMS` file.

The workflow pins the trunk version, so re-running a tag builds the same web UI.

### Targets

| Archive | Runner | Features | Notes |
|---|---|---|---|
| `wpg-<ver>-x86_64-unknown-linux-gnu.tar.gz` | `ubuntu-22.04` | (none) | Built against glibc 2.35, so it runs on Ubuntu 22.04 / Debian 12 and newer. Sends with `afpacket`, so no libpcap is needed |
| `wpg-<ver>-aarch64-apple-darwin.tar.gz` | `macos-14` | `pcap` | Apple silicon. libpcap ships with macOS |
| `wpg-<ver>-x86_64-apple-darwin.tar.gz` | `macos-14` (cross) | `pcap` | Intel Macs |
| `wpg-<ver>-x86_64-pc-windows-msvc.zip` | `windows-latest` | `pcap` | Starts without Npcap; sending needs Npcap |

Each archive holds `wpg` or `wpg.exe` with the web UI embedded, `README.md`, `README.ja.md`, `CHANGELOG.md`, both licences, `templates/` and `packaging/` (systemd, launchd and Windows service samples).

- **`pcap` feature.** macOS and Windows can only send through libpcap or Npcap, so those binaries are built with `pcap`.
- **Npcap SDK.** For Windows, `release.sh` downloads the Npcap SDK to link `wpcap.lib`. The script pins the SDK version and SHA-256 and caches the download under `target/`. The SDK is not shipped.
- **Starting without Npcap.** `wpg.exe` delay-loads `wpcap.dll` (`crates/wpg-cli/build.rs`). On a machine without Npcap, `wpg.exe` still starts and `wpg doctor` still runs.
- **Signing.** The binaries are **not signed or notarised** (see [Signing](#signing)).

### What CI checks

| Job | Checks |
|---|---|
| `build (<target>)` | `scripts/smoke-archive.sh`: the `.sha256` file, the archive contents, `wpg --version`, `wpg doctor --json`, `wpg render`, and `wpg serve` answering `/api/health` with the embedded UI (contents only for the cross-built Intel macOS archive) |
| `macOS (launchd, pcap)` | Installs the Apple silicon archive and the launchd daemon as in [Running as a service](../operations/services.md), checks `/api/health`, removes it; then sends 16 frames with `--backend pcap` on a `feth` pair and receives them with `wpg capture --backend pcap` |
| `Windows (scheduled task, no Npcap)` | `wpg doctor` fails the `npcap` check, `wpg send --backend pcap` stops with the "Npcap is not installed" message instead of crashing, and `packaging\windows\wpg-service.ps1` installs, starts (checked through `/api/health`), stops and removes the task, with `C:\ProgramData\wpg` and `wpg.toml` not readable by `BUILTIN\Users` |
| `Windows (build.ps1)` | `scripts\build.ps1` with the Npcap SDK in `C:\Npcap-SDK` (so it adds `pcap`), then runs the result |
| `Docker (compose)` | `docker compose up --build --wait`, `/api/health` and `wpg doctor` in the container |

CI does not cover sending through Npcap. Only the OEM edition of Npcap installs silently, so the runners cannot install Npcap unattended. Before a release, test sending by hand on a Windows machine.

### Building an archive locally

```sh
scripts/release.sh                                    # host target, into dist/
scripts/release.sh --target x86_64-apple-darwin       # cross target (needs its linker / SDK)
scripts/release.sh --skip-frontend --features pcap    # reuse crates/wpg-web/dist
scripts/smoke-archive.sh dist/wpg-*.tar.gz            # or: just smoke-archive <archive>
scripts/release.sh --checksums dist                   # SHA256SUMS of everything in dist/
```

- `release.sh` needs `trunk` (`cargo install trunk --locked`) unless you pass `--skip-frontend`.
- `release.sh` refuses to package when `crates/wpg-web/dist/index.html` is missing, so no release ships without the web UI.
- On Windows, run `release.sh` from Git Bash. The script uses `7z` or `zip`.

### Why not cargo-dist

The roadmap planned cargo-dist. The pipeline uses a small script instead, for two reasons:

- Trunk must build the frontend before `cargo build`, because `rust-embed` embeds the UI in the binary.
- The archives carry templates and service files beside the binary.

cargo-dist can do both through custom build-setup steps and `include`. However, the workflow that cargo-dist generates has to be regenerated at every cargo-dist upgrade, while `release.sh` is the same script locally and in CI.

The pipeline produces no installers (shell, PowerShell, Homebrew or MSI). Revisit cargo-dist if installers are wanted.

### Signing

The binaries are not signed yet. Signing and notarisation need an Apple Developer ID and a code-signing certificate, and the project has neither. Until then:

- macOS users have to remove the quarantine attribute ([Install on macOS](../getting-started/install-macos.md)).
- Windows SmartScreen may warn about an unknown publisher ([Install on Windows](../getting-started/install-windows.md)).

# Contributing to wpg

**English** | [日本語](CONTRIBUTING.ja.md)

Read the [Code of Conduct](CODE_OF_CONDUCT.md) first. The roadmap is in [ROADMAP.md](ROADMAP.md) and the
specification in [`docs/spec/`](docs/spec/README.md) (Japanese).

## Set up a development environment

1. Install [rustup](https://rustup.rs).
2. Run `./scripts/setup.sh --just` (Windows: `.\scripts\setup.ps1 -Just`).
3. Run `just release && ./target/release/wpg serve`, then open <http://127.0.0.1:8080>.

The setup script installs the toolchain pinned in `rust-toolchain.toml`, the WASM target, trunk at the version
pinned in `scripts/versions.env`, `just` and, on Windows, the Npcap SDK. The script then lists the system packages
you have to install yourself.

Optional tools: `cargo install cargo-watch cargo-deny cargo-audit mdbook --locked` (for `just run`, `just deny`,
`just audit` and `just docs`).

## Common tasks

Use `just check` while you work and run `just ci` before you open a PR. `just --list` shows every recipe.

| Recipe | What it does |
|---|---|
| `just setup` | Install the build tools |
| `just build` / `just release` | Build the frontend (trunk), then the `wpg` binary (debug / optimised) |
| `just run` | Dev server with hot reload (`trunk serve` + `cargo watch`) |
| `just check` | Fast check while working: formatting, WASM build, clippy on the default members, core crate tests |
| `just ci` | Everything a PR must pass: `fmt-check`, `lint`, `check-wasm` and `test` |
| `just test` | `cargo test --workspace --no-fail-fast` |
| `just e2e` | Playwright tests of the web UI against a real `wpg serve` ([e2e/README.md](e2e/README.md)) |
| `just fmt` / `just fmt-check` | Format / check formatting |
| `just lint` | `cargo clippy --workspace --all-targets -- -D warnings` |
| `just check-wasm` | Check that `wpg-core`, `wpg-protocols` and `wpg-i18n` build for `wasm32-unknown-unknown` |
| `just golden-update` | Regenerate `tests/golden/*.hex` and `*.pcap` (review the diff before committing) |
| `just tshark` | Cross-check the golden pcaps with Wireshark (needs tshark) |
| `just audit` / `just deny` | `cargo audit` / `cargo deny check` |
| `just docs-gen` | Regenerate the reference chapters of the docs from the code |
| `just docs` | Build the mdBook docs |
| `just clean` | Remove build artefacts |

The recipes work on Linux, macOS and Windows. On Windows they run in PowerShell and call the `scripts\*.ps1`
counterparts. CI runs the same checks on all three, plus `cargo deny`, `cargo audit` and the setup and build
scripts.

## Commits and pull requests

- Use [Conventional Commits](https://www.conventionalcommits.org): `feat(core): ...`, `fix(tx): ...`,
  `docs: ...`, `ci: ...`, `chore: ...`. The scope is the crate name without the `wpg-` prefix.
- Keep each PR to one logical change. Reference the ROADMAP.md milestone or the issue.
- Add tests. Protocol work needs a golden pcap and, where possible, a `tshark -V` cross-check.
- Update the docs. Tick a ROADMAP.md item only when it is fully done.
- Do not force-push over review comments. Commits are squashed on merge.
- To change a decision recorded in `docs/adr/`, add a new ADR.

## Adding a protocol

Follow the developer guide, [Adding a protocol](docs/en/src/dev/add-protocol.md). A protocol needs at least:

- a definition in `wpg-protocols`
- Fluent strings for its name and field descriptions
- a sample template
- a golden pcap and tests

Then run `just docs-gen` and commit the regenerated reference pages (protocols, CLI, API, configuration, template
schema). A test fails while they are stale.

## Internationalisation (i18n)

- **Do not hard-code user-visible strings** in the server, the CLI or the web UI, error messages included.
  Use Fluent message keys.
- Every key must exist in **every** `locales/*/main.ftl` (ja / en / zh-CN / zh-TW / ko / de / fr / es).
  `cargo test -p wpg-i18n` finds missing keys, and CI fails on them.
- To add strings or a language, see the developer guide, [Adding i18n strings](docs/en/src/dev/add-i18n.md).

## Licensing and DCO

wpg is dual licensed under MIT OR Apache-2.0. Unless you explicitly state otherwise, any contribution
intentionally submitted for inclusion in this project, as defined in the Apache-2.0 license, is dual
licensed as above without additional terms or conditions.

By contributing you certify that you wrote the contribution or otherwise have the right to submit it under
these licences (the spirit of the [Developer Certificate of Origin](https://developercertificate.org/)).
Sign off your commits with `git commit -s` (`Signed-off-by: Your Name <you@example.com>`).

## Responsible use

wpg is for testing networks you own or are authorised to test. Contributions aimed at attack tooling are
not accepted.

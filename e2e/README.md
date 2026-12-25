# Web UI end-to-end tests

[Playwright](https://playwright.dev) tests that drive the web UI against a real
`wpg serve` (ROADMAP.md M4).

| Spec | Covers |
|---|---|
| `auth.spec.ts` | Login and logout |
| `builder.spec.ts` | Layer stack, hex / tree preview, browser-vs-server parity, generators, stream and send-time estimates, undo / redo, saving and loading templates |
| `jobs.spec.ts` | Creating a job on the `null` backend |
| `rx.spec.ts` | A signed dry-run job replayed by a `pcapfile` capture with verification: counters, the per-stream loss table, the first frames with one decoded, live filter validation |
| `layout.spec.ts` | Every page at phone width, focus in dialogs, keyboard use of the hex view |
| `test.spec.ts` | A traffic test on the `null` backend and its result |
| `i18n.spec.ts` | The language switch |
| `snmp.spec.ts`, `terminal.spec.ts` | Smoke tests of the SNMP tool and the web terminal |

## Running

```sh
just e2e
```

`just e2e` needs trunk and Node.js 20 or later. To run the steps by hand, from
the repository root:

```sh
(cd crates/wpg-web && trunk build --release)   # the UI; a debug build is ~100 MB of WASM and too slow
touch crates/wpg-server/src/lib.rs             # make rust-embed pick up a dist/ that did not exist before
cargo build -p wpg-cli
cd e2e
npm ci
npx playwright install chromium                # once
npx playwright test
```

`playwright.config.ts` starts `target/debug/wpg serve` on `127.0.0.1:18765`
with a fixed admin password, the repository's `templates/` as the library and
a fresh `e2e/.data/` data directory, and stops the server afterwards. Environment
variables:

| Variable | Default | Meaning |
|---|---|---|
| `WPG_BIN` | `../target/debug/wpg` | Server binary to start |
| `WPG_E2E_PORT` | `18765` | Port the server listens on |

The specs share one server and run one after another (`workers: 1`). Use
unique names (`helpers.unique`) for anything a spec creates. Prefer role and
accessible-name locators (`getByRole`) over CSS classes; if an element has no
accessible name, add one in the UI rather than reaching for a selector.

On failure, traces are kept under `test-results/`
(`npx playwright show-trace <trace.zip>`); CI uploads them with the HTML report.

## Documentation screenshots

`screenshots/capture.spec.ts` takes the screenshots and the builder GIF used in
the README and the user guide (`docs/{en,ja}/src/images/`), each screen in
English and Japanese from the same run. This spec has its own config, so
`npx playwright test` does not run it:

```sh
just screenshots
# or, with the UI and the server built as above:
cd e2e && npx playwright test -c screenshots.config.ts
```

`ffmpeg` assembles the GIF. Without `ffmpeg`, the run skips the GIF with a
message. Screenshots show details of the machine they were taken on (interfaces,
`wpg doctor` warnings), so take them on a Linux host and review the diff before
committing.

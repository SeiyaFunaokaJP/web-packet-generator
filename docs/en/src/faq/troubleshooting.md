# FAQ and troubleshooting

Run `wpg doctor` first. It checks privileges, interfaces, the kernel, hugepages and Npcap / libpcap, and prints the fix for each failed check.

```sh
wpg doctor            # one line per check
wpg doctor --json     # the same data for scripts
```

The exit status is non-zero when a check fails.

## The `wpg doctor` checks

Each check reports `ok`, `warn`, `fail` or `skip` (not applicable on this OS).

| Check id | When unmet | Meaning and fix |
|---|---|---|
| `caps.raw_socket` | fail | The process can open raw sockets. Linux needs `CAP_NET_RAW` or root. macOS needs access to `/dev/bpf*`. Windows needs an Administrator terminal only when Npcap is in administrator-only mode. See [Permissions](../getting-started/permissions.md). |
| `iface.any_up` | warn | A non-loopback interface is up with carrier. Check the cable or link. |
| `kernel.af_xdp` | warn | The kernel is 5.10 or later, which the AF_XDP backend needs. |
| `kernel.tpacket_v3` | warn | The kernel is 3.2 or later. On older kernels `afpacket` falls back to `sendmmsg`. |
| `hugepages` | warn | Hugepages are configured. Only the DPDK backend needs them. |
| `npcap` | fail or warn | Windows only. Npcap is installed and `wpcap.dll` is in `System32\Npcap` or `System32`. Install Npcap from <https://npcap.com/#download>. |
| `backend.pcap` | fail | Windows and macOS only. This `wpg` was built with the `pcap` backend, the only way to send on these systems. On Windows, run `.\scripts\setup.ps1` to get the Npcap SDK, then run `scripts\build.ps1` again. See [Install on Windows](../getting-started/install-windows.md). On macOS, run `scripts/build.sh` again. |
| `pcap_lib` | warn | libpcap is found. The `pcap` backend needs it. Skipped on Windows and when the backend is not built in. |
| `webui.embedded` | warn | The web UI is included in this binary. Otherwise `wpg serve` shows a placeholder page. Run `scripts/build.sh` (Windows: `scripts\build.ps1`) again. |

## Sending

### Sending is refused with "permission denied"

Sending raw frames needs privileges. Run `wpg doctor` and run the command shown on the `caps.raw_socket` line. On Linux the command looks like this:

```sh
sudo setcap cap_net_raw,cap_net_admin+eip /path/to/wpg
```

The capability is lost when the binary is replaced, so grant it again after every build or upgrade. See [Permissions](../getting-started/permissions.md).

### The rate falls short of the target

| Symptom | Cause and fix |
|---|---|
| `average` is below the target and `dropped` is large | The backend cannot keep up. Raise `--burst`, add `--qdisc-bypass` with `afpacket`, or add `--workers` (one worker per core). See [Performance tuning](../operations/tuning.md). |
| `--rate 50%` fails with `Cannot determine the link speed` | A percentage needs an interface with a known link speed, which `lo` does not have. Give an absolute rate such as `1Gbps`. |
| `unlimited` on the `null` backend reports a very high rate | That figure is how fast wpg builds frames. It is not a network rate. |

### Check a template without sending

| Command | Result |
|---|---|
| `wpg render FILE -o out.pcapng` | Writes the frames to a pcapng file |
| `wpg send FILE --backend pcapfile -i out.pcapng` | Runs the send path, with rate control, into a pcapng file |
| `wpg send FILE --backend null -i lo` | Builds and counts the frames, and discards them |

In the web UI, turn on **Write to a file instead of sending** in the new-job form.

## Templates

### Find template errors before sending

```sh
wpg template lint FILE
```

`lint` reports unknown fields, out-of-range values, bad generator syntax and length or checksum mismatches. Deliberately broken templates, such as those in `templates/malformed/`, only produce warnings (`diag-*`) and can still be sent.

### Is an imported template identical to the capture?

Yes. `wpg import` followed by `wpg render` reproduces the capture byte for byte. Only the timestamps differ, because wpg writes its own. To confirm:

```sh
diff <(tshark -r a.pcapng -x) <(tshark -r b.pcapng -x)
```

### Verify frames in Wireshark

Render the template and open the file in Wireshark, or run `tshark -r out.pcapng -V`. Checksums that wpg computed are shown as `[correct]`.

Developers can cross-check the golden pcaps against tshark with `WPG_TSHARK=1 cargo test -p wpg-golden-tests -- --ignored`.

## Language

### The text is in the wrong language

| Where | How the language is chosen |
|---|---|
| Web UI | The language menu in the header, or **Settings** |
| CLI | The `LC_ALL`, `LC_MESSAGES` and `LANG` environment variables, in that order |
| API | The `Accept-Language` header |

Strings without a translation appear in English. To add translations, see [Adding i18n strings](../dev/add-i18n.md).

## Report a problem

If your problem is not listed, open an issue and attach the output of `wpg doctor --json`.

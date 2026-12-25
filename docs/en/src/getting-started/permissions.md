# Permissions

Sending raw frames needs privileges, and each OS grants them differently. Run `wpg doctor` to see what is missing. It prints the fix for your machine.

Rendering templates to files and the web UI need no privileges.

## Linux

Run wpg as root, or grant the capabilities to the binary:

```sh
sudo setcap cap_net_raw,cap_net_admin+eip /path/to/wpg
```

`wpg doctor` prints this command with the real path of the binary. The `afpacket` backend needs `CAP_NET_RAW`.

- File capabilities are lost when the binary is replaced. Run `setcap` again after every build or upgrade.
- File capabilities are ignored on `nosuid` mounts.
- Under systemd, use `AmbientCapabilities=CAP_NET_RAW CAP_NET_ADMIN` in the unit instead.

Without the capability, sending stops with this error:

```text
AF_PACKET needs CAP_NET_RAW: run as root or grant it with `sudo setcap cap_net_raw,cap_net_admin+ep $(command -v wpg)`
```

See also [CML2 notes](../operations/cml2.md).

## macOS

wpg needs read and write access to `/dev/bpf*`. Choose one:

- Run wpg with `sudo`.
- Make the devices accessible, for example with Wireshark's ChmodBPF.

`wpg doctor` prints the hint `sudo /path/to/wpg …   (or make /dev/bpf* accessible, e.g. via Wireshark's ChmodBPF)`.

## Windows

wpg needs [Npcap](https://npcap.com/#download). Npcap works with or without its WinPcap API-compatible mode.

| Npcap installation | `caps.raw_socket` in `wpg doctor` | What to do |
|---|---|---|
| Default options | ok (`npcap_admin_only=no`) | Nothing. An ordinary terminal can send. |
| "Restrict Npcap driver's access to Administrators only" | fail | Run wpg from an Administrator terminal, or reinstall Npcap without that option. |
| The setting cannot be read | warn | Sending may still work. If it fails, use an Administrator terminal. |
| Not installed | The `npcap` check fails | Install Npcap. |

`wpg doctor` reads the setting from the `AdminOnly` value under `HKLM\SYSTEM\CurrentControlSet\Services\npcap\Parameters`.

## Check with `wpg doctor`

```sh
wpg doctor            # one line per check, with the fix for each failure
wpg doctor --json     # the same data for scripts
```

The exit status is non-zero when a check fails. The web UI shows the same result on the dashboard.

The checks that decide whether wpg can send:

| Check id | Fails when |
|---|---|
| `caps.raw_socket` | The process lacks the raw-socket privilege described on this page |
| `npcap` | Windows: Npcap is not installed |
| `backend.pcap` | Windows and macOS: this binary was built without the `pcap` backend, the only way to send on these systems |

Every check, with its fix, is listed in [FAQ and troubleshooting](../faq/troubleshooting.md).

## Limit what users can send

An administrator can cap the rate and restrict the interfaces with `[tx] max_rate` and `allowed_ifaces` in `wpg.toml`. See [Configuration](../reference/config.md).

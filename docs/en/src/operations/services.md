# Running as a service

Status: draft

Service definitions for systemd, launchd and Windows are in `packaging/`, both in the repository and in every release archive. Each one runs `wpg serve` with a fixed configuration file (`WPG_CONFIG`) and a fixed data directory (`WPG_DATA_DIR`).

On every platform, do these two things before the first start:

1. Create the configuration: `wpg config init --path <file>`.
2. Set a password: `wpg config set-password --config <file>`. A server that listens on a non-loopback address refuses to start without a password.

## Linux: systemd

[`scripts/deploy.sh --service`](deploy.md) installs `packaging/systemd/wpg.service` for you. To install the unit by hand:

```sh
sudo useradd --system --home-dir /var/lib/wpg --shell /usr/sbin/nologin wpg
sudo install -m 0755 wpg /usr/local/bin/wpg
sudo install -d -m 0750 -o root -g wpg /etc/wpg
sudo wpg config init --path /etc/wpg/wpg.toml          # then edit bind, allowed_ifaces, ...
sudo wpg config set-password --config /etc/wpg/wpg.toml
sudo chgrp wpg /etc/wpg/wpg.toml && sudo chmod 0640 /etc/wpg/wpg.toml
sudo install -m 0644 packaging/systemd/wpg.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now wpg
journalctl -u wpg -f
```

What the unit does:

- Runs as the unprivileged user `wpg`. Raw sockets come from `AmbientCapabilities=CAP_NET_RAW CAP_NET_ADMIN`, so the binary needs no `setcap` for the service. File capabilities are ignored under `NoNewPrivileges=yes` anyway.
- `StateDirectory=wpg` creates `/var/lib/wpg` owned by `wpg`. `ProtectSystem=strict` makes the rest of the file system read-only for the server.
- `EnvironmentFile=-/etc/wpg/wpg.env` holds per-host `WPG_*` overrides. deploy.sh writes this file.
- `LimitMEMLOCK=infinity` is for the AF_XDP backend: kernels before 5.11 charge UMEM to `RLIMIT_MEMLOCK`.
- `RestrictAddressFamilies` allows `AF_PACKET`, `AF_XDP` and `AF_NETLINK` besides IP and Unix sockets.
- `Restart=on-failure` restarts the server 2 seconds after a crash.

To change the listen address, set `bind` in `wpg.toml` or `WPG_SERVER__BIND=` in `wpg.env`, then run `sudo systemctl restart wpg`.

## macOS: launchd

`packaging/launchd/io.github.seiyafunaokajp.wpg.plist` is a system daemon that runs as root. Root is needed for `/dev/bpf*` unless ChmodBPF is set up; see [Permissions](../getting-started/permissions.md).

```sh
sudo install -m 0755 wpg /usr/local/bin/wpg
sudo mkdir -p /usr/local/etc/wpg /usr/local/var/wpg /usr/local/var/log
sudo /usr/local/bin/wpg config init --path /usr/local/etc/wpg/wpg.toml
sudo /usr/local/bin/wpg config set-password --config /usr/local/etc/wpg/wpg.toml
sudo install -m 0644 packaging/launchd/io.github.seiyafunaokajp.wpg.plist /Library/LaunchDaemons/
sudo launchctl bootstrap system /Library/LaunchDaemons/io.github.seiyafunaokajp.wpg.plist
tail -f /usr/local/var/log/wpg.log
```

- Stop and remove the daemon: `sudo launchctl bootout system/io.github.seiyafunaokajp.wpg`.
- `KeepAlive` restarts the server when it exits with an error.
- Remove the quarantine attribute from a downloaded binary first, or launchd cannot start the binary. See [Install on macOS](../getting-started/install-macos.md#release-binaries-gatekeeper-and-quarantine).

## Windows

Use the scheduled task or a service wrapper below. Do not register `wpg.exe` directly with `sc.exe create wpg binPath= "C:\...\wpg.exe serve"`: `wpg.exe` is a console program and does not speak the Service Control Manager protocol, so that service fails to start with error 1053.

Npcap must be installed in either case; `wpg doctor` checks for it.

### Scheduled task (built in)

`packaging/windows/wpg-service.ps1` registers a task that runs `wpg.exe serve` as `SYSTEM` at boot. If the server stops, the task restarts it after one minute. Run the script from an elevated PowerShell:

```powershell
.\packaging\windows\wpg-service.ps1 -Action Install -Exe "C:\Program Files\wpg\wpg.exe"
.\packaging\windows\wpg-service.ps1 -Action Status
.\packaging\windows\wpg-service.ps1 -Action Stop
.\packaging\windows\wpg-service.ps1 -Action Start
.\packaging\windows\wpg-service.ps1 -Action Uninstall
```

`-Action Install` does the following:

- Creates `C:\ProgramData\wpg\wpg.toml` with `wpg config init` when the file is missing. `-ConfigFile` and `-DataDir` change the locations.
- Keeps the data in `C:\ProgramData\wpg\data`.
- Restricts the directories it creates to `SYSTEM` and Administrators. By default every user may read new folders under `C:\ProgramData`, and these folders hold the password hash, the database and the TLS key. Existing directories keep their permissions.
- Warns when Npcap is missing.

Before binding to a non-loopback address, set the password from an elevated PowerShell:

```powershell
& "C:\Program Files\wpg\wpg.exe" config set-password --config C:\ProgramData\wpg\wpg.toml
```

### A real service through a wrapper

To manage wpg with `sc.exe` / `services.msc`, wrap it with [WinSW](https://github.com/winsw/winsw) or [NSSM](https://nssm.cc/). With NSSM:

```powershell
nssm install wpg "C:\Program Files\wpg\wpg.exe" serve
nssm set wpg AppEnvironmentExtra WPG_CONFIG=C:\ProgramData\wpg\wpg.toml WPG_DATA_DIR=C:\ProgramData\wpg\data
nssm set wpg AppDirectory C:\ProgramData\wpg\data
sc.exe start wpg
sc.exe query wpg
```

### Firewall

Allow `wpg.exe` through Windows Defender Firewall only if wpg listens on a non-loopback address, and then only on private networks.

## Verification status

- **systemd:** `scripts/deploy.sh` started the unit in an Ubuntu 24.04 container running systemd. The server ran as `wpg` with only `CAP_NET_RAW` and `CAP_NET_ADMIN` and answered `/api/health`. `systemd-analyze verify` accepts the unit.
- **launchd:** the release workflow installs the daemon from the Apple silicon archive on a macOS 14 runner as described above, checks `/api/health`, then stops and removes the daemon.
- **Windows scheduled task:** the release workflow does the same with the Windows archive on a Windows Server runner. It also checks that `BUILTIN\Users` cannot read the configuration directory.
- Both release jobs pass. See "What CI checks" in [Release process](../dev/release.md).
- **Not covered:** a reboot (the boot trigger and `RunAtLoad` themselves), the NSSM / WinSW wrappers, and sending through Npcap on Windows.

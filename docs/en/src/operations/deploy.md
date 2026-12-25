# Deploying (deploy.bat / deploy.ps1 / deploy.sh)

Status: draft

The deploy scripts install wpg on a Linux host over SSH and start it as a systemd service. Run them from Windows (`scripts\deploy.bat`, a wrapper around `scripts\deploy.ps1`) or from Linux / macOS (`scripts/deploy.sh`). Both run the same host-side scripts (`scripts/lib/*.sh`), so the result is the same.

## Quick start

| Task | Windows | Linux / macOS |
|---|---|---|
| Install with the wizard | Double-click `scripts\deploy.bat` | `scripts/deploy.sh` |
| Upgrade | Run the wizard again and press Enter at "Use the previous settings?" | Same |
| Roll back to the previous binary | `.\scripts\deploy.ps1 -HostName 192.0.2.10 -User ubuntu -Rollback` | `scripts/deploy.sh ubuntu@192.0.2.10 --rollback` |
| Deploy without questions | `.\scripts\deploy.ps1 -ConfigFile .\deploy.wpg.conf -Yes` | `scripts/deploy.sh --config deploy.wpg.conf --yes` |
| Check a setup without changing the host | add `-DryRun` | add `--dry-run` |

The wizard asks one question at a time, in English or Japanese depending on the system language. Press Enter to accept the default shown in `[ ]`. At the end, the wizard offers to save an answer file that repeats the deploy without questions. See [Unattended deploy](#unattended-deploy).

### Requirements

| Where | What |
|---|---|
| Host | Ubuntu 20.04 to 24.04 or Debian, an SSH user that may use `sudo`. The first target is an Ubuntu node on CML2. |
| Host, when it builds wpg | Internet access (apt, rustup, crates.io, GitHub), 2 GiB of memory or swap, about 5 GiB of free disk. |
| Windows | The OpenSSH client (`ssh`, `scp`, `ssh-keygen`) and `tar.exe`. Both ship with Windows 10 1809 and later and with Windows 11. Rust and Git are not needed. |
| Linux / macOS | `ssh` and `scp`. `sshpass` is optional: the script uses it for the SSH password when it is installed. |

If the OpenSSH client is missing on Windows, add it under Settings > Apps > Optional features.

## Deploy with the wizard (recommended)

### Windows

Open the `scripts` folder of the repository in Explorer and **double-click `deploy.bat`**. From PowerShell:

```powershell
.\scripts\deploy.bat           # or: powershell -ExecutionPolicy Bypass -File .\scripts\deploy.ps1
```

### Linux / macOS

```sh
scripts/deploy.sh              # no arguments = the wizard (or: just deploy-wizard)
```

### Example session

A first run on Windows PowerShell 5.1 with an English system. Input at `********` is not shown.

```text
wpg deploy wizard (Enter accepts the default in [ ]; Ctrl+C aborts)
Target host (IP address or name): 192.0.2.10
SSH port [22]:
SSH user [ubuntu]: cisco
SSH authentication:
  1) Password (used once to install a deploy key)
  2) An existing private key file
Choose a number [1]:

[1] Connecting to cisco@192.0.2.10
SSH password (cisco@192.0.2.10): ********
  Created the deploy key C:\Users\you\.ssh\wpg_deploy_ed25519
  Installing the public key into ~/.ssh/authorized_keys on the host (the password is used this once).
  Key login works; no password needed next time.
  OS: Ubuntu 24.04.1 LTS (x86_64)   sudo: password   wpg: -
How to get the wpg binary:
  1) Build from source on the host (recommended; needs internet there; 10-30 min the first time)
  2) Upload a Linux binary file you already have
  3) Download from a GitHub Release (no release yet)
Choose a number [1]:
Source code:
  1) Upload this checkout (C:\work\web-packet-generator)
  2) git clone from GitHub
Choose a number [1]:
Install as a systemd service (starts at boot)? [Y/n]:
Web UI listen address:port (0.0.0.0 = all) [0.0.0.0:8080]:
Interfaces jobs may send on (tx.allowed_ifaces):
  1) ens2         UP       192.0.2.10/24  <- management (this SSH session)
  2) ens3         UP
  3) ens4         UP
Numbers, comma separated (e.g. 2,3; all = no restriction) [2,3]:
Enable the web terminal? (newer wpg only) [y/N]:
Enable the SNMP trap receiver (UDP 162)? (newer wpg only) [y/N]: y
Interface the DHCP server answers on (empty / - = chosen on the screen; newer wpg only): ens4
Static addresses for ens4 (address/len, comma separated, e.g. 192.168.100.1/24,2001:db8:1::1/64; empty / - = none): 192.168.100.1/24
sudo password (Enter = same as the SSH password):
wpg admin password (Web UI login): ********
Repeat it: ********

Summary
  Host : cisco@192.0.2.10 (port 22)
  Binary : build on the host (this checkout: C:\work\web-packet-generator)
  Service : systemd (wpg.service)
  Listen : 0.0.0.0:8080
  TX interfaces : ens3,ens4
  Admin password : set
  Web terminal : off
  SNMP traps : on (UDP 162)
  DHCP server : ens4 192.168.100.1/24
Go ahead? [Y/n]:
Save these answers for next time? (no passwords) [Y/n]:
Saved the answers to C:\Users\you\AppData\Roaming\wpg\deploy.conf (no passwords).
log: C:\Users\you\AppData\Local\wpg\deploy-logs\deploy-20261027-101500.log

[2/6] Uploading to cisco@192.0.2.10:/tmp/wpg-deploy.Xa81Qe
[3/6] Installing the build dependencies (apt)
  -> apt-get install build-essential pkg-config libpcap-dev curl git ca-certificates tar
[4/6] Building on the host (10-30 minutes the first time)
  -> installing rustup (https://rustup.rs) into ~/.cargo
  -> installed trunk 0.22.1 (prebuilt)
  ...
  -> built wpg 0.1.0
[5/6] Installing (sudo)
  -> installed wpg 0.1.0 to /usr/local/bin/wpg
  -> setcap cap_net_raw,cap_net_admin,cap_net_bind_service+eip /usr/local/bin/wpg
  -> systemd unit wpg.service (re)started
[6/6] Health check (http://127.0.0.1:8080/api/health)
  {"status":"ok","version":"0.1.0",...}

Done. Open in a browser:
  http://192.0.2.10:8080/
```

The `deploy.sh` wizard asks the same questions, with two differences. The binary menu also offers "Build on this machine and upload", and the sudo password is asked right after connecting.

### The questions

| Question | Default | Notes |
|---|---|---|
| Target host | last value | IP address or name. |
| SSH port | 22 | |
| SSH user | ubuntu | A user that may use `sudo`. |
| Authentication | password | The password is used once to install a deploy key. An existing key file works too. Not asked when a key login already works. See [Security](#security). |
| sudo password | same as the SSH password | Not asked with `NOPASSWD` sudo or a root login. Asked up to 3 times when wrong. |
| Binary | build on the host | The default changes when the host cannot reach the internet. See [Choose how to get the binary](#choose-how-to-get-the-binary). |
| Install as a service | yes | systemd `wpg.service`. |
| Listen address | `0.0.0.0:8080` | With `127.0.0.1:8080` the UI is only reachable through an SSH tunnel. |
| TX interfaces | all but the management one | The host's `ip -br addr`, numbered. The interface that carries the SSH session is marked "management". `all` = no restriction. |
| Web terminal / SNMP traps | no | Only enabled when the installed wpg supports them. See [Web terminal and SNMP trap receiver](#web-terminal-and-snmp-trap-receiver). |
| DHCP server interface, static addresses | empty | Same as `--dhcp-iface` and `--dhcp-iface-addr`. |
| Admin password | (required) | Web UI login for the user `admin`, typed twice. When wpg is already installed, Enter keeps the current password. |

### Later runs

The wizard saves the answers, never the passwords:

- Windows: `%APPDATA%\wpg\deploy.conf`
- Linux / macOS: `~/.config/wpg/deploy.conf`

The next run starts with "Use the previous settings?". Press Enter to repeat the last deployment. Only the sudo and admin passwords are asked, because SSH now uses the deploy key.

When wpg is installed and a `wpg.prev` exists, a menu comes first:

```text
wpg is installed (wpg 0.1.0). What do you want to do?
  1) Install / upgrade
  2) Roll back (restore the previous binary wpg.prev)
  3) Quit
```

## Choose how to get the binary

| Method | When | Needs |
|---|---|---|
| Build from source on the host (default) | Almost always: the binary matches the host's glibc. | Internet access from the host (apt, rustup, crates.io, GitHub), 2 GiB of memory or swap, about 5 GiB of free disk. |
| Upload a Linux binary | You already built one on another Linux machine. | A `wpg` ELF file. `wpg.exe` from Windows does not work, and neither does a binary built against a newer glibc than the host's. |
| Download a GitHub Release | Once releases are published. | Internet access from your machine. **There are no releases yet**; the wizard says "no release yet". |
| Build on this machine (deploy.sh only) | Your machine runs Linux on the same CPU architecture as the host. | Rust and trunk. This is the original `deploy.sh` behaviour. |

A build on the host runs these steps:

1. As root, `apt-get` installs build-essential, pkg-config, libpcap-dev, curl, git and ca-certificates. On dnf-based distributions the script installs the equivalent packages, best effort.
2. As the SSH user, the script installs rustup (stable, minimal profile, `~/.cargo`), the `wasm32-unknown-unknown` target and a prebuilt trunk. If the prebuilt trunk cannot be downloaded, `cargo install trunk` builds it.
3. The source goes into `~/wpg-build/src`. By default the script uploads this checkout. With `source=git` the host clones a branch or tag from GitHub.
4. `scripts/build.sh --release` builds wpg. `~/wpg-build/target` is kept, so later builds are incremental. On hosts with little memory the script lowers the number of parallel jobs.

How the checkout is uploaded:

- With Git: `git archive`. The archive includes uncommitted changes to tracked files, but not untracked files.
- Without Git: `tar` (`tar.exe` on Windows), leaving out `target` and similar directories.

## What one run does

1. Connects over SSH, installs the deploy key if needed, and reads the host facts: OS, CPU, sudo, interfaces, installed wpg, internet access.
2. Uploads to a temporary directory on the host (`/tmp/wpg-deploy.*`), which is removed at the end.
3. When building on the host: installs the dependencies and builds.
4. Installs as root with `scripts/lib/deploy-remote.sh`:
   - Copies the binary to `/usr/local/bin/wpg` and keeps the previous one as `wpg.prev`.
   - Runs `setcap cap_net_raw,cap_net_admin,cap_net_bind_service+eip` on the binary. If `setcap` is missing and `apt-get` exists, `libcap2-bin` is installed first.
   - For the service: creates the `wpg` system user, `/etc/wpg/wpg.toml` (only if missing), `/etc/wpg/wpg.env` and `/etc/wpg/password`, then (re)starts `wpg.service`.
   - If ufw or firewalld is active and the port is closed, prints the command that opens the port. The scripts never change the firewall.
5. Prints `wpg doctor` from the host and waits up to 30 seconds for `GET /api/health`. If the server does not answer, the last journal lines are shown.
6. Prints the URL to open.

Steps are numbered (`[3/6]`) and coloured. All output also goes to a log file:

- Windows: `%LOCALAPPDATA%\wpg\deploy-logs\`
- `deploy.sh` (wizard and unattended runs): `~/.local/state/wpg/`

On a failure the scripts name the failing step, show the last lines of output and suggest a fix.

## Run from the command line

### deploy.sh

```sh
# Build here, upload, setcap only (run `wpg send` / `wpg serve` yourself on the host)
scripts/deploy.sh ubuntu@192.0.2.10

# Install as a service that listens on all addresses and may send only on ens3
scripts/deploy.sh ubuntu@192.0.2.10 --service --iface ens3 --password-file ./admin-password

# Build from source on the host and install (the SSH password is asked once, a key is installed)
scripts/deploy.sh ubuntu@192.0.2.10 --ask-password --sudo-password --build-on-host --service --iface ens3

# The same through the task runner
just deploy ubuntu@192.0.2.10

# Show what would run, without touching anything
scripts/deploy.sh ubuntu@192.0.2.10 --service --dry-run
```

Connection:

| Option | Meaning |
|---|---|
| (none), `--interactive` | Start the wizard. |
| `--port <n>` | SSH port. |
| `--identity <file>` | SSH private key to use. |
| `--ssh-opt <opt>` | Extra `-o` option for ssh and scp, repeatable. Example: `--ssh-opt IdentityFile=~/.ssh/lab`. |
| `--ask-password` | Ask for the SSH password once and install the deploy key `~/.ssh/wpg_deploy_ed25519` on the host. |
| `--sudo-password` | Ask for the sudo password up front and pass it to `sudo -S` on stdin. By default sudo asks on the SSH terminal. |

Binary:

| Option | Meaning |
|---|---|
| `--binary <file>` | Deploy this binary instead of `target/release/wpg`. |
| `--target <triple>` | Build for another target, e.g. `aarch64-unknown-linux-gnu`. Needs a cross linker. |
| `--build-on-host` | Build from source on the host. |
| `--source <local\|git>` | With `--build-on-host`: upload this checkout (`local`, the default) or clone on the host (`git`). |
| `--git-url <url>`, `--git-ref <ref>` | Repository and branch / tag for `--source git`. Default: GitHub, `main`. |
| `--release-tag <tag>` | Use the Linux binary of a GitHub Release. `latest` picks the newest. |
| `--prefix <dir>` | Install prefix on the host. Default `/usr/local`. |

Service and features:

| Option | Meaning |
|---|---|
| `--service` | Install or update `wpg.service` and restart it. |
| `--no-service` | Do not install the service. Overrides `service=1` in the `--config` file. |
| `--bind <addr:port>` | Listen address of the service. Default `0.0.0.0:8080`. |
| `--iface <name>` | Interface jobs may send on, repeatable. Written as `WPG_TX__ALLOWED_IFACES`. Leave the management interface out. |
| `--password-file <file>` | Admin password for the service: a local file whose first line is the password in plain text or its argon2id hash. |
| `--allow-insecure` | Start without a password on a non-loopback address. Adds a drop-in that runs `wpg serve --allow-insecure`. |
| `--terminal`, `--snmp-trap` | Enable the web terminal / the SNMP trap receiver. See [Web terminal and SNMP trap receiver](#web-terminal-and-snmp-trap-receiver). |
| `--dhcp-iface <name>` | Pin the interface the DHCP server answers on. Written as `WPG_DHCP__IFACE` in `/etc/wpg/wpg.env`; needs `--service`. See [DHCP server](dhcp.md). |
| `--dhcp-iface-addr <addr/len>` | Static addresses for `--dhcp-iface`, repeatable or comma separated, e.g. `192.168.100.1/24,2001:db8:1::1/64`. Written to `/etc/netplan/90-wpg-<iface>.yaml` and applied with `netplan apply`. Refused for an interface that carries the default route. |
| `--no-templates` | Do not copy the sample templates to `/usr/local/share/wpg/templates`. |
| `--no-healthcheck` | Skip the health check. |
| `--dpdk`, `--hugepages <n>` | Prepare the host for DPDK. See [`--dpdk`: host preparation only](#--dpdk-host-preparation-only). |

Run control:

| Option | Meaning |
|---|---|
| `--rollback` | Swap `/usr/local/bin/wpg` with `wpg.prev` and restart the service. Running it twice undoes the rollback. |
| `--dry-run` | Print the commands instead of running them. |
| `--profile <file>` | Wizard answers file. Default `~/.config/wpg/deploy.conf`. |
| `--lang <ja\|en>` | Message language. Default: from `LANG`. |
| `--log <file>` | Log file. |
| `--config`, `--yes`, `--json`, `--skip-if-current`, `--check-config`, `--targets`, `--section`, `--parallel`, `--set` | Unattended runs. See [Options for unattended runs](#options-for-unattended-runs). |

#### The admin password and the listen address

The password from `--password-file` lands on the host as `/etc/wpg/password` (mode `0640`, group `wpg`).

Without `--password-file`, the script refuses to start the server on a non-loopback address unless the host already has a password. A password counts as present when any of these exist:

- `/etc/wpg/password`
- `password_hash` or `password_file` in `/etc/wpg/wpg.toml`
- a user database

To deploy without a password, choose one of these:

- Listen on loopback and use an SSH tunnel: `--bind 127.0.0.1:8080`, then `ssh -L 8080:127.0.0.1:8080 ubuntu@192.0.2.10`.
- On an isolated lab network only: `--allow-insecure`.

### deploy.ps1

Everything the wizard asks can be passed as a parameter. With `-HostName` the wizard does not start and only missing passwords are asked. With `-Yes` nothing is asked, and a missing password fails at once.

```powershell
# Build on the host and install the service, without questions (sudo password from WPG_DEPLOY_SUDO_PASSWORD, ...)
.\scripts\deploy.ps1 -HostName 192.0.2.10 -User cisco -Iface ens3,ens4 -Yes

# Use a Linux binary you already have
.\scripts\deploy.ps1 -HostName 192.0.2.10 -User cisco -BinarySource file -Binary .\wpg

# Build the v0.2.0 tag from GitHub
.\scripts\deploy.ps1 -HostName 192.0.2.10 -Source git -GitRef v0.2.0

# Roll back
.\scripts\deploy.ps1 -HostName 192.0.2.10 -User cisco -Rollback
```

| Parameter | Meaning |
|---|---|
| `-HostName`, `-User`, `-Port`, `-Identity` | Host, SSH user (default `ubuntu`), SSH port, existing private key. |
| `-SshPassword`, `-SudoPassword`, `-AdminPassword` | `SecureString` values, e.g. `(Read-Host -AsSecureString)`. Asked when needed if omitted. |
| `-BinarySource build\|file\|release` | Build on the host (default), upload the file given with `-Binary`, or download the GitHub Release given with `-ReleaseTag`. |
| `-Source local\|git`, `-GitUrl`, `-GitRef` | Source to build. |
| `-Bind`, `-Iface` | Listen address, interfaces jobs may send on. |
| `-NoService` | Do not install the service. The service is installed by default. |
| `-Terminal`, `-SnmpTrap` | Web terminal / SNMP trap receiver. |
| `-DhcpIface`, `-DhcpIfaceAddr` | DHCP server interface and static addresses. Same as `--dhcp-iface` and `--dhcp-iface-addr`. |
| `-Rollback`, `-NoTemplates`, `-NoHealthcheck` | Same as in deploy.sh. |
| `-Prefix`, `-AllowInsecure` | Install prefix on the host, start without a password. Same as in deploy.sh. |
| `-ProfilePath`, `-Lang ja\|en`, `-LogFile` | Answers file, message language, log file. |
| `-Interactive` | Start the wizard with the other parameters as defaults. |
| `-Yes` | Never ask anything: no confirmation, no password prompt. |
| `-DryRun` | Connect and check only. Nothing is built or installed. |
| `-ConfigFile`, `-Json`, `-SkipIfCurrent`, `-CheckConfig`, `-Targets`, `-Section`, `-Parallel`, `-Set` | Unattended runs. See [Options for unattended runs](#options-for-unattended-runs). |

## Unattended deploy

To repeat a known setup without a single question, use **an answer file plus `--yes`**. Typical uses are scheduled upgrades, several hosts and CI.

### Let the wizard write the answer file

At the end of a successful wizard run the scripts ask:

```text
Save a file to run this deploy unattended (automatically) from now on? (no passwords) [Y/n]:
File [C:\Users\you\AppData\Roaming\wpg\deploy-192.0.2.10.conf]:
Save the sudo password encrypted? (Windows DPAPI: only this Windows user on this PC can decrypt it) [Y/n]:
Saved C:\Users\you\AppData\Roaming\wpg\deploy-192.0.2.10.conf (no plain-text passwords).
From now on this one line runs the same deploy without questions:
  powershell.exe -NoProfile -ExecutionPolicy Bypass -File "C:\work\web-packet-generator\scripts\deploy.ps1" -ConfigFile "C:\Users\you\AppData\Roaming\wpg\deploy-192.0.2.10.conf" -Yes -SkipIfCurrent
Scheduled run, e.g. Task Scheduler every Sunday at 3:17 (logs stay in %LOCALAPPDATA%\wpg\deploy-logs):
  schtasks /Create /TN "wpg deploy 192.0.2.10" /SC WEEKLY /D SUN /ST 03:17 /TR "..."
```

Copy the printed line as it is. `deploy.sh` prints `scripts/deploy.sh --config ~/.config/wpg/deploy-192.0.2.10.conf --yes --skip-if-current` and a cron line instead.

- SSH uses the deploy key the wizard installed, so no SSH password is needed.
- If sudo needs a password on Windows, answer yes to the DPAPI question above.
- If sudo needs a password on Linux / macOS, use an environment variable or a password file. See [Pass secrets without questions](#pass-secrets-without-questions).

### Write the answer file by hand

The answer file has the same format as the wizard's `deploy.conf`: `key=value` lines, and `#` starts a comment. Both scripts read the same file.

```ini
# deploy.wpg.conf
host=192.0.2.10
user=cisco
binary_source=build
source=git
git_ref=main
bind=0.0.0.0:8080
ifaces=ens3,ens4
service=1
sudo_password_file=/home/you/.config/wpg/sudo.pw
```

```sh
scripts/deploy.sh --config deploy.wpg.conf --yes                       # Linux / macOS
scripts/deploy.sh --config deploy.wpg.conf --check-config              # only show the settings (no connection)
```

```powershell
.\scripts\deploy.ps1 -ConfigFile .\deploy.wpg.conf -Yes                 # Windows
```

- Relative paths in the file (`binary_file`, `identity`, `*_password_file`, ...) are relative to the answer file.
- Command-line options win over the file. `--set key=value` / `-Set "key=value"` overrides any key.
- An unknown key is an error (exit code 1), so typos do not go unnoticed.
- Booleans are `1` / `0`. `yes` / `no` and `true` / `false` work too.

| Key | Default | Meaning |
|---|---|---|
| `host` | (required) | Target host. `user@host` works too. |
| `user` | `ubuntu` | SSH user. |
| `ssh_port` (`port`) | `22` | SSH port. |
| `identity` | (none) | SSH private key. Without it the scripts try the deploy key (`wpg_deploy_ed25519`), then ssh-agent and your default keys. |
| `binary_source` | `build` | `build` (on the host), `file` (upload `binary_file`) or `release` (GitHub Release). deploy.sh also accepts `local` (build on this machine). |
| `binary_file` | | Linux binary for `binary_source=file`. |
| `source` | `local` | Source for `build`: `local` (upload this checkout) or `git`. |
| `git_url`, `git_ref` | GitHub, `main` | Repository and branch / tag / commit for `source=git`. |
| `release_tag` | `latest` | Tag for `binary_source=release`. |
| `bind` | `0.0.0.0:8080` | Listen address. |
| `ifaces` | (all) | Interfaces jobs may send on, comma separated. |
| `service` | `1` | Install the systemd service. |
| `terminal`, `snmp_trap` | `0` | Web terminal / SNMP trap receiver. |
| `dhcp_iface`, `dhcp_iface_addr` | empty | DHCP server interface and static addresses, comma separated. |
| `templates`, `healthcheck` | `1` | Copy the sample templates / run the health check. |
| `allow_insecure` | `0` | Listen on a non-loopback address without a password. |
| `prefix` | `/usr/local` | Install prefix on the host. |
| `skip_if_current` | `0` | Same as `--skip-if-current`. |
| `dpdk`, `hugepages` | `0`, `1024` | DPDK host preparation (deploy.sh only). |
| `admin_password_file`, `ssh_password_file`, `sudo_password_file` | | A file you create with the password on its first line. `admin_password_file` may hold an argon2 hash instead. |
| `admin_password_dpapi`, `ssh_password_dpapi`, `sudo_password_dpapi` | | DPAPI-encrypted file written by the wizard. deploy.ps1 on Windows only. |
| `name` | section / host | Name in the result table and the JSON. |
| `parallel` | `1` | Several hosts: how many at a time. |
| `lang` | from the environment | `ja` / `en`. |

### Pass secrets without questions

| Source | SSH | sudo | Admin (web UI) |
|---|---|---|---|
| SSH key (recommended) | deploy key / `identity=` / ssh-agent | - | - |
| Environment | `WPG_DEPLOY_SSH_PASSWORD` | `WPG_DEPLOY_SUDO_PASSWORD` | `WPG_DEPLOY_ADMIN_PASSWORD` |
| File you create (`chmod 600`) | `ssh_password_file=` | `sudo_password_file=` | `admin_password_file=` |
| DPAPI file (Windows) | `ssh_password_dpapi=` | `sudo_password_dpapi=` | `admin_password_dpapi=` |

- The sources are searched top to bottom. In deploy.ps1 the `SecureString` parameters such as `-SshPassword` come first.
- **SSH password:** only used when no key works. The script then installs the deploy key, so the password is not needed next time.
- **sudo password:** not needed with `NOPASSWD` sudo or a root login. Without a sudo password the scripts try the SSH password.
- **Admin password:** only required for a first install that listens on a non-loopback address such as `0.0.0.0:8080`. On later runs, leave it out to keep the current password. If you set it, the password is rewritten on every run.
- **The scripts never write a password to a file in plain text.** A DPAPI file is the output of `ConvertFrom-SecureString` without a key. Only the Windows user who created the file can decrypt it, and only on that PC. Run the scheduled task as that user.
- A missing secret fails at once without asking. The message names the variable or key to set. The exit code is 2 for SSH or sudo and 1 for the admin password.
- Without `--yes` / `-Yes`, the scripts still ask nothing when the standard input is not a terminal (cron, a pipe, `-NonInteractive`). They tell you to add `--yes` and exit with code 1.

### Exit codes

| Code | Meaning |
|---|---|
| 0 | Success. Also when `--skip-if-current` found nothing to do, and for `--dry-run` and `--check-config`. |
| 1 | Usage error, bad answer file, missing setting or admin password, or a question was needed without `--yes`. |
| 2 | Connection, SSH authentication or sudo failed. Includes a missing SSH or sudo password. |
| 3 | Preparing the binary failed: local build, Release download, build dependencies or build on the host. |
| 4 | Upload or installation failed. |
| 5 | Health check failed. The installation itself is done. |
| 6 | Several hosts: at least one failed. Each host's code is in the table and the JSON. |
| 130 | Interrupted, e.g. Ctrl+C (deploy.sh). |

### `--json` / `-Json`: machine-readable result

Only the JSON result goes to the standard output. The log goes to the standard error and the log file. The shape is the same for one host and for several:

```json
{"tool":"wpg-deploy","format":1,"status":"ok","exit_code":0,"dry_run":false,"message":"",
 "hosts":[{"name":"lab1","host":"192.0.2.10","user":"cisco","port":22,"status":"ok","exit_code":0,
  "failed_step":"","message":"","version_before":"wpg 0.1.0","version_after":"wpg 0.1.0",
  "source_id":"git:24d946f6614eecbff02ca481df380aafeb63f368","url":"http://192.0.2.10:8080/",
  "dry_run":false,"log":"/home/you/.local/state/wpg/deploy-20261027-031700-192.0.2.10.log",
  "started_at":"2026-10-27T03:17:00Z","duration_s":41}]}
```

| Field | Values |
|---|---|
| `status` of a host | `ok`, `skipped` (already current, nothing done), `dry-run`, `checked`, `aborted`, `failed` |
| `failed_step` | `config`, `connect`, `sudo`, `binary`, `deps`, `build`, `upload`, `install`, `health` |
| `message` | What went wrong. |

### `--skip-if-current` / `-SkipIfCurrent`: skip a host that is already current

With `--skip-if-current` the scripts connect and compare the host with what you are about to deploy. If nothing changed, they stop without building or installing anything. The exit code is 0, the `status` is `skipped`, and the sudo password is not used.

The host counts as current when all of these match:

- **The source id:**
  - `source=git`: the commit the branch or tag points to, resolved with `git ls-remote`.
  - `source=local`: the commit of this checkout, plus a hash of uncommitted changes.
  - `binary_source=file`: the file's SHA-256.
  - `binary_source=release`: the URL of the release archive.
- **The settings:** `bind`, `ifaces`, `service`, `terminal`, `snmp_trap`, `dhcp_iface`, `dhcp_iface_addr`, `templates`, `allow_insecure`, `prefix`.
- **The installed binary** is the recorded one. After a rollback or a manual replacement the scripts deploy again.
- **The service:** with a service, `wpg.service` runs and answers the health check.

The comparison uses `/usr/local/share/wpg/deploy.stamp` on the host, because `wpg --version` carries no commit. Every deploy records the source id, the settings, the SHA-256 of the binary and the time in that file. The file contains no passwords.

When the source cannot be identified (no Git, or the ref does not resolve), the scripts warn and deploy as usual. Installing an identical binary again does not overwrite `wpg.prev`, so the previous version stays available for a rollback.

### `--dry-run` / `-DryRun` with `--yes`: check a setup

Together with `--yes` the scripts connect, read the host facts and check that every needed secret is there. The sudo password is really tried. The scripts then print the commands they would run. Nothing on the host changes, and the deploy key is not installed either. Use this to check a setup from CI.

To check only the answer file, without connecting, use `--check-config` / `-CheckConfig`.

### Several hosts

Each `[host <name>]` section in the answer file deploys to one host. Keys before the first section apply to all hosts, and a section's own values win. Without `host=`, the section name is the host name.

```ini
# lab.conf
user=cisco
binary_source=build
source=git
git_ref=v0.2.0
sudo_password_file=sudo.pw

[host r1]
host=192.0.2.11
ifaces=ens3

[host r2]
host=192.0.2.12
ifaces=ens3,ens4
bind=127.0.0.1:8080
```

The hosts can also come from a separate list with `--targets` / `-Targets`. Each line holds one host as `[user@]host[:port]`, followed by optional `key=value` pairs. Relative paths are relative to the list file.

```text
# hosts.txt
cisco@192.0.2.11 ifaces=ens3
cisco@192.0.2.12:2222 ifaces=ens3,ens4
```

```sh
scripts/deploy.sh --config lab.conf --yes --parallel 2
scripts/deploy.sh --config common.conf --targets hosts.txt --yes --json > result.json
```

```powershell
.\scripts\deploy.ps1 -ConfigFile .\lab.conf -Yes -Parallel 2
```

Each host runs in its own process. `--parallel` / `-Parallel` sets how many hosts run at a time (default 1). Per-host logs stay in `~/.local/state/wpg/deploy-<time>/`, or `%LOCALAPPDATA%\wpg\deploy-logs\deploy-<time>\` on Windows. At the end the scripts print a table, and the exit code is 6 if any host failed.

```text
Result
  NAME HOST                     STATUS    EXIT VERSION      DETAIL
  r1   cisco@192.0.2.11         ok        0    0.2.0        git:5d0c1e2...
  r2   cisco@192.0.2.12         skipped   0    0.2.0        git:5d0c1e2...
  r3   cisco@192.0.2.13         failed    2                 cannot connect to cisco@192.0.2.13 (port 22): ssh: connect to host ...
2 succeeded, 1 failed
```

### Scheduled runs

#### Windows (Task Scheduler)

Paste the `schtasks` line the wizard prints into a command prompt. By hand it looks like this:

```bat
schtasks /Create /TN "wpg deploy lab" /SC WEEKLY /D SUN /ST 03:17 ^
  /TR "powershell.exe -NoProfile -ExecutionPolicy Bypass -File C:\work\web-packet-generator\scripts\deploy.ps1 -ConfigFile C:\Users\you\AppData\Roaming\wpg\lab.conf -Yes -SkipIfCurrent"
```

- Add `/RU <user> /RP` to run the task while logged off.
- With a DPAPI file, run the task as the user who created the file.
- Task Scheduler's "Last Run Result" shows the exit code. The logs are in `%LOCALAPPDATA%\wpg\deploy-logs\`.

#### Linux / macOS (cron)

```sh
# crontab -e
17 3 * * 0 /home/you/web-packet-generator/scripts/deploy.sh --config /home/you/.config/wpg/lab.conf --yes --skip-if-current >/dev/null 2>&1
```

Environment variables are awkward in cron. When sudo needs a password, put `sudo_password_file=` into the answer file (a file you create, `chmod 600`), or give the deploy user `NOPASSWD` on the host.

#### Linux (systemd user timer)

```ini
# ~/.config/systemd/user/wpg-deploy.service
[Unit]
Description=wpg unattended deploy

[Service]
Type=oneshot
ExecStart=%h/web-packet-generator/scripts/deploy.sh --config %h/.config/wpg/lab.conf --yes --skip-if-current
```

```ini
# ~/.config/systemd/user/wpg-deploy.timer
[Timer]
OnCalendar=Sun 03:17
Persistent=true

[Install]
WantedBy=timers.target
```

```sh
systemctl --user daemon-reload && systemctl --user enable --now wpg-deploy.timer
journalctl --user -u wpg-deploy      # results
```

### From CI (GitHub Actions example)

Keep the SSH key and the sudo password in repository secrets. Put the host's public key into `known_hosts`, so the first connection does not accept an unknown host key.

```yaml
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: deploy to the lab
        env:
          WPG_DEPLOY_SUDO_PASSWORD: ${{ secrets.LAB_SUDO_PASSWORD }}
          WPG_DEPLOY_ADMIN_PASSWORD: ${{ secrets.LAB_ADMIN_PASSWORD }}
        run: |
          install -m 700 -d ~/.ssh
          printf '%s\n' "${{ secrets.LAB_SSH_KEY }}" > ~/.ssh/lab_ed25519 && chmod 600 ~/.ssh/lab_ed25519
          printf '%s\n' "${{ secrets.LAB_KNOWN_HOSTS }}" >> ~/.ssh/known_hosts
          scripts/deploy.sh --config deploy/lab.conf --yes --skip-if-current --json \
            --set identity=$HOME/.ssh/lab_ed25519 --set source=git --set git_ref=${{ github.sha }} > deploy-result.json
      - uses: actions/upload-artifact@v4
        if: always()
        with:
          name: deploy-result
          path: deploy-result.json
```

### Options for unattended runs

| deploy.sh | deploy.ps1 | Meaning |
|---|---|---|
| `--config <file>` | `-ConfigFile <file>` | Answer file. |
| `--yes` | `-Yes` | Never ask anything. |
| `--json` | `-Json` | JSON result on the standard output. |
| `--skip-if-current` | `-SkipIfCurrent` | Do nothing when the host is current. |
| `--dry-run` | `-DryRun` | Check and print the commands, change nothing. |
| `--check-config` | `-CheckConfig` | Check the answer file and print the settings, without connecting. |
| `--targets <file>` | `-Targets <file>` | File with the hosts. |
| `--section <name>` | `-Section <name>` | Only one section of the answer file. |
| `--parallel <n>` | `-Parallel <n>` | Hosts deployed at a time. |
| `--set <key=value>` | `-Set "key=value"` | Override an answer-file key, repeatable. |
| `--log <file>` | `-LogFile <file>` | Log file. Default: under `~/.local/state/wpg/` or `%LOCALAPPDATA%\wpg\deploy-logs\`. |

## Upgrade and roll back

To upgrade, run the same deployment again. In the wizard, press Enter at "Use the previous settings?". The new binary replaces the old one and the service restarts. Configuration and data stay. See [Upgrading](upgrade.md) for backups and migrations.

If the new version misbehaves, choose "Roll back" in the wizard's menu, or run:

```sh
scripts/deploy.sh ubuntu@192.0.2.10 --rollback
```

```powershell
.\scripts\deploy.ps1 -HostName 192.0.2.10 -User ubuntu -Rollback
```

A rollback swaps `wpg` and `wpg.prev`, so a second rollback undoes the first.

## Security

- **The SSH password is used once, to install a key.** The scripts create a deploy key without a passphrase and append its public key to `~/.ssh/authorized_keys` on the host. The key is `~/.ssh/wpg_deploy_ed25519`, or `%USERPROFILE%\.ssh\wpg_deploy_ed25519` on Windows.
- **How the SSH password reaches ssh.** `deploy.sh` uses `sshpass` when it is installed. Otherwise the scripts use a temporary `SSH_ASKPASS` helper, which needs OpenSSH 8.4 or later. The password travels in an environment variable, never in a file, and the helper is deleted right away. If neither works, ssh asks for the password once more.
- **To revoke the deploy key,** delete the `wpg-deploy@...` line from `~/.ssh/authorized_keys` on the host.
- **The sudo and admin passwords go through the standard input of ssh** (`sudo -S`, `cat > /tmp/wpg-deploy.*/password`). They never appear on a command line, in the process list or on the local disk. The saved answer file contains no passwords.
- **Host keys.** The key of a new host is accepted automatically (`StrictHostKeyChecking=accept-new`). A changed key is still refused. Outside a lab, connect once with `ssh` first and check the fingerprint.
- **Admin password on the host.** The password is stored as `/etc/wpg/password` (`0640 root:wpg`), and wpg hashes it at startup.
- **Unattended runs** read passwords from the environment, from files you create, or on Windows from DPAPI-encrypted files. See [Pass secrets without questions](#pass-secrets-without-questions).
- **Keep the management interface out of the TX interfaces.** Test traffic on the management interface can cut your SSH session. The wizard's default leaves it out.

## Web terminal and SNMP trap receiver

`--terminal` / `--snmp-trap` (`-Terminal` / `-SnmpTrap`, or the wizard's questions) write these lines into `/etc/wpg/wpg.toml`:

```toml
[terminal]
enabled = true
allowed_targets = []

[snmp]
trap_listen = "0.0.0.0:162"
```

- The lines are only written into a `wpg.toml` **created by this deployment**. An existing `wpg.toml` is never changed. The script prints the lines to add and `sudo systemctl restart wpg` instead.
- An older wpg refuses to start with keys it does not know. The lines are therefore only written when `wpg config validate` of the installed binary accepts them. Otherwise the script prints a warning and skips them.
- UDP port 162 is privileged. With `trap_listen` set, a drop-in gives the service `CAP_NET_BIND_SERVICE`: `/etc/systemd/system/wpg.service.d/bind-service.conf`. The same drop-in is added for `--dhcp-iface`.
- With ufw active, the script suggests `sudo ufw allow 162/udp`.

## What ends up on the host

| Path | What | Rewritten by a deploy |
|---|---|---|
| `/usr/local/bin/wpg`, `wpg.prev` | Current and previous binary | yes |
| `/usr/local/share/wpg/templates/` | Sample templates (template library) | yes |
| `/usr/local/share/wpg/deploy.stamp` | Record of the last deployed source and settings for `--skip-if-current`. No passwords. | yes |
| `/etc/systemd/system/wpg.service` | The unit from `packaging/systemd/wpg.service` | yes |
| `/etc/systemd/system/wpg.service.d/` | `allow-insecure.conf` (`--allow-insecure`), `bind-service.conf` (SNMP traps, DHCP interface) | yes |
| `/etc/wpg/wpg.env` | `WPG_SERVER__BIND`, `WPG_TX__ALLOWED_IFACES`, `WPG_TEMPLATES__LIBRARY_PATHS`, `WPG_AUTH__PASSWORD_FILE`, `WPG_DHCP__IFACE`, `WPG_LOG__ANSI` | yes |
| `/etc/wpg/wpg.toml` | Full configuration (`wpg config init`) | **no** (created once) |
| `/etc/wpg/password` | Admin password | only when given |
| `/var/lib/wpg/` | Data directory: database, user templates, TLS certificate | no |
| `~/wpg-build/`, `~/.cargo/`, `~/.rustup/` (SSH user) | Source, build cache and Rust toolchain when building on the host | when building |

Environment variables win over `wpg.toml`. Change the `wpg.env` keys through the deploy options, and everything else in `wpg.toml`. See [Running as a service](services.md) for the unit itself.

## `--dpdk`: host preparation only

> `--dpdk` only prepares the host. The `dpdk` backend also needs three things: a binary built with `--features dpdk`, the NIC bound to `vfio-pci`, and EAL arguments in `tx.dpdk_eal_args`. See [DPDK / AF_XDP setup](dpdk-afxdp.md#dpdk).

With `--dpdk` the script:

- reserves `--hugepages` 2 MiB hugepages now and at boot (`/etc/sysctl.d/80-wpg-hugepages.conf`). The default is 1024 pages, which is 2 GiB;
- mounts `hugetlbfs` on `/dev/hugepages` if nothing is mounted there;
- loads `vfio-pci` now and at boot (`/etc/modules-load.d/wpg-dpdk.conf`);
- warns when there are no IOMMU groups, which is typical for CML2 VMs without a virtual IOMMU.

To get a binary with the `dpdk` feature, build with `scripts/build.sh --dpdk`. Together with `--build-on-host`, the host builds with `--features dpdk`.

The script does not bind NICs to `vfio-pci`. Binding takes the interface away from the kernel and can cut your SSH session. Bind the NIC by hand with `dpdk-devbind.py`; see [DPDK / AF_XDP setup](dpdk-afxdp.md).

## Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `ssh / scp not found` (Windows) | The OpenSSH client is not installed. | Add the "OpenSSH Client" optional feature. From an elevated PowerShell: `Add-WindowsCapability -Online -Name OpenSSH.Client~~~~0.0.1.0`. |
| Cannot connect / timeout | Wrong address, port or user, or the host is unreachable. | Try `ssh -p 22 user@host` by hand. On CML2 the node needs the management link (External Connector). |
| `could not install the public key` | Wrong password, or the server has password authentication disabled (`PasswordAuthentication no`). | Choose an existing key file, or install a key on the host yourself. |
| `key login fails` | The server has public key authentication disabled, or `~/.ssh` is too permissive. | On the host: `chmod 700 ~/.ssh; chmod 600 ~/.ssh/authorized_keys`. |
| `sudo failed` | Wrong sudo password, or the user is not in the sudo group. | On the host: `sudo usermod -aG sudo <user>`. |
| Failure in the dependency step | The host cannot reach the internet, or automatic updates hold the apt lock. | Behind a proxy, configure it in `/etc/apt/apt.conf.d/` and `~/.bashrc`. Retry after a few minutes. |
| `killed` / `signal: 9` in the build step | Out of memory. | Add swap and run again: `sudo fallocate -l 4G /swapfile && sudo chmod 600 /swapfile && sudo mkswap /swapfile && sudo swapon /swapfile`. |
| The build keeps failing | A broken build directory. | Run `rm -rf ~/wpg-build` on the host and deploy again. |
| `the uploaded binary does not run on this host` | The binary does not match the host's glibc or CPU. | Build on the host instead. |
| Health check fails | The server did not start: the port is in use, or there is no admin password for a non-loopback address. | On the host: `sudo journalctl -u wpg -n 50`, and `sudo ss -ltnp` to find a port already in use. |
| The browser cannot connect | A firewall blocks the port, the CML2 external connection is missing, or wpg listens on `127.0.0.1`. | Open the port (`sudo ufw allow 8080/tcp`), check the CML2 connection, or use an SSH tunnel for `127.0.0.1`. |
| `does not support [terminal]` / `[snmp]` | The installed wpg predates the feature. | Deploy a newer source. |
| Garbled Japanese (Windows) | `deploy.ps1` was edited and saved in another encoding. | Save `deploy.ps1` as UTF-8 with BOM. |

## Verification status

**`deploy.ps1` / `deploy.bat` have not been run on Windows.** CI only parses them and checks the PowerShell 5.1 syntax, so the unattended parts are untested on Windows too. Nothing has been tested on CML2 nodes or real hardware yet.

`deploy.sh` was run against an Ubuntu 24.04 container with sshd and a minimal `systemctl` stand-in instead of systemd:

- The wizard: key installation with the password through both `sshpass` and `SSH_ASKPASS`, the sudo password, the interface selection, saving and reusing the answers, the rollback menu.
- Building on the host: this checkout uploaded, rustup and trunk installed, through to the health check.
- Writing `[terminal]` / `[snmp]` into a new `wpg.toml`, with a stub standing in for a binary that knows the keys, while leaving an existing `wpg.toml` alone.

Earlier checks in a container running systemd still stand: installation, refusal without a password, `--service` with the health check, `--rollback`, `--dpdk`.

The unattended mode was checked with `deploy.sh` against the same Ubuntu 24.04 container. Two sshds ran, each in its own mount namespace that separated `/usr/local`, `/etc/wpg` and `/var/lib/wpg`:

- A first install from an answer file with `--yes`. The deploy key was installed with the SSH password from the environment. The sudo and admin passwords came from the environment, and the sudo password also from a file.
- Failing at once without asking when a secret is missing: no key and no SSH password (2), sudo password missing or wrong (2), no admin password on a first install (1), no `--yes` with a non-terminal stdin (1).
- `--skip-if-current`: skipped when nothing changed, even without a sudo password; deployed again after a new binary, changed settings or a rollback.
- `--dry-run`, `--check-config`, and the `--json` output, validated with `python3 -m json.tool`.
- Several hosts: three sections with one unreachable gave per-host results in the table and the JSON and exit code 6. `--parallel 2` and `--targets` were checked too.
- Saving the unattended file at the end of the wizard, and a rerun with that file.

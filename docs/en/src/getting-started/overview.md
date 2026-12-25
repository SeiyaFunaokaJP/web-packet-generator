# Choose how to install

wpg is a single `wpg` executable with the web UI embedded. Release binaries are not published yet, so every method builds wpg from source. The methods differ in where wpg is built and how it runs.

## Pick a method

| You want to | Use | You need |
|---|---|---|
| Run wpg as a service on a Linux lab host (CML2, EVE-NG, a VM), at high rates | [Deploying with scripts/deploy.sh](../operations/deploy.md). A wizard builds wpg on the host over SSH and installs a systemd unit. Start the wizard from Windows (`scripts\deploy.bat`), Linux or macOS. | SSH access with sudo to the host |
| Run wpg on a Linux host without installing a Rust toolchain | [Run with Docker](docker.md) | Docker on a Linux host |
| Use wpg on your own PC, or develop it | Build from source on [Linux](install-linux.md), [macOS](install-macos.md) or [Windows](install-windows.md) | rustup, and Npcap on Windows. The setup script installs the rest. |

Before you choose:

- **High rates need Linux.** AF_PACKET, AF_XDP and DPDK are Linux only. Windows sends through Npcap and macOS through libpcap. Both suit GUI use at low to medium rates.
- **Use Docker on Linux hosts only.** Docker Desktop on macOS and Windows runs containers in a VM, so frames never reach your physical NIC.
- **You can start without privileges.** The web UI and rendering templates to pcapng files work everywhere. Only sending needs [permissions](permissions.md).

## What you need

- A machine to run wpg on: Linux (Ubuntu 20.04 or later, or a comparable distribution), macOS 12 or later, or Windows 10 21H2 or later.
- A network interface connected to the lab network you want to test. Only send on networks you own or are authorised to test.
- A browser. To use a browser on another machine, set a password and listen on a non-local address.

## After installing

The next steps are the same for every method:

1. Run `wpg doctor` and fix any sending problems it reports. See [Permissions](permissions.md).
2. Start the server with `wpg serve` and open <http://127.0.0.1:8080>. The deploy script and Docker start the server for you.
3. Set the password and learn the screens in [First login](first-login.md).
4. Send your first frames in the [ARP sweep tutorial](../tutorials/arp-sweep.md). The tutorial starts with a dry run that writes a pcapng file instead of sending.

If something does not work, see [FAQ and troubleshooting](../faq/troubleshooting.md).

# Install on Windows

Supported: Windows 10 21H2 or later. Release binaries are not published yet, so you build wpg from source. The commands on this page are for PowerShell.

Windows sends through Npcap, which suits GUI use at low to medium rates. Use Linux for high rates.

> **Installing wpg on a Linux lab host from Windows?** You do not need to build anything on Windows. Get the repository (`git clone`, or **Download ZIP** on GitHub), then double-click `scripts\deploy.bat`. A wizard builds wpg on the host over SSH and installs wpg as a service. You only need the OpenSSH client included in Windows 10 and 11. See [Deploying](../operations/deploy.md).

## 1. Install the prerequisites

1. Install [rustup](https://rustup.rs) with the default MSVC toolchain. If the Visual Studio Build Tools workload "Desktop development with C++" is missing, rustup asks you to install it.
2. Install [Npcap](https://npcap.com/#download) with the default options. wpg needs Npcap to send. The WinPcap API-compatible mode is not needed.
3. Get the repository and run the setup script:

   ```powershell
   git clone https://github.com/SeiyaFunaokaJP/web-packet-generator.git
   cd web-packet-generator
   .\scripts\setup.ps1              # add -Just to also install the just task runner
   ```

   If PowerShell refuses to run scripts, use `powershell -ExecutionPolicy Bypass -File .\scripts\setup.ps1`.
4. Optional: install Wireshark for `tshark`.

`setup.ps1` installs the pinned Rust toolchain with the WASM target, a prebuilt `trunk` (the web UI bundler) and the Npcap SDK, which it unpacks to `C:\Npcap-SDK`. The script then lists anything still missing, such as the C++ build tools or Npcap. The versions are pinned in `rust-toolchain.toml` and `scripts\versions.env`.

## 2. Build

```powershell
.\scripts\build.ps1 -Release       # or: just release
```

The script prints `==> Npcap SDK: LIBPCAP_LIBDIR=...` when it finds the SDK, and ends with `==> done: target\release\wpg.exe`.

| Command | Result |
|---|---|
| `.\scripts\build.ps1` | Debug build (`target\debug\wpg.exe`). Adds the Npcap backend when the SDK is found. |
| `.\scripts\build.ps1 -Release` | Optimised build (`target\release\wpg.exe`), with the same SDK detection |
| `.\scripts\build.ps1 -NoPcap` | Build without the Npcap backend. This build cannot send. |
| `.\scripts\build.ps1 -Features pcap` | Require the Npcap backend. The build stops with an error when the SDK is not found. |
| `Get-Help .\scripts\build.ps1 -Detailed` | Every parameter |

Two things to watch for:

- **No Npcap SDK.** The build succeeds with a warning, but the resulting `wpg.exe` cannot send. The Npcap backend (the `pcap` feature) is the only way to send on Windows, and linking it needs the SDK.
- **No trunk.** The build skips the web UI with a warning. The server then shows an old web UI, or none.

`build.ps1` looks for the SDK in these places:

| Location | Notes |
|---|---|
| `C:\Npcap-SDK` | Where `setup.ps1` unpacks the SDK |
| `C:\npcap-sdk-<version>` | The name of the SDK zip. The newest version wins. |
| The directory in the `NPCAP_SDK` environment variable | |
| The `LIBPCAP_LIBDIR` environment variable | Set it to the SDK's `Lib\x64` directory |

## 3. Check the build without privileges

```powershell
.\target\release\wpg.exe doctor
.\target\release\wpg.exe render templates\examples\arp-sweep.wpg.yaml -o $env:TEMP\arp.pcapng
```

## 4. Allow sending

Check these lines in the `wpg doctor` output:

| Check | If it fails |
|---|---|
| `npcap` | Npcap is not installed. Install it from <https://npcap.com/#download>. |
| `backend.pcap` | `build.ps1` did not find the Npcap SDK. Run `.\scripts\setup.ps1`, then build again. |
| `caps.raw_socket` | Npcap was installed with "Restrict Npcap driver's access to Administrators only". Open PowerShell as Administrator to send, or reinstall Npcap without that option. |

With Npcap's default options, a regular PowerShell window can send. See [Permissions](permissions.md).

## 5. Start the server

```powershell
.\scripts\run.ps1                  # or: .\target\release\wpg.exe serve
```

wpg listens on `127.0.0.1:8080` and loads the templates under `.\templates`. Open <http://127.0.0.1:8080> and continue with [First login](first-login.md).

Windows Firewall may ask whether to allow `wpg.exe`. Allow private networks only if wpg listens on a non-local address.

## 6. Send your first frames

```powershell
.\target\release\wpg.exe ifaces
.\target\release\wpg.exe send templates\examples\arp-sweep.wpg.yaml -i <interface> --rate 1000pps
```

Use the interface name that `wpg ifaces` prints, which is a bare `{GUID}`. The `\Device\NPF_{GUID}` form from `tshark -D` works too. Only send on networks you own or are authorised to test.

To try sending without touching a real network:

- Use a host-only virtual adapter, such as Hyper-V's `vEthernet (Default Switch)` or a VMware host-only adapter.
- Watch the adapter with `wpg capture -i <interface> --backend pcap --include-outgoing`, or with `tshark`.
- Do not use the Npcap loopback adapter (`\Device\NPF_Loopback`). It does not accept Ethernet frames, and sending fails with `PacketSendPacket failed ... (50)`.

Continue with the [ARP sweep tutorial](../tutorials/arp-sweep.md).

## Run a release archive

The release archive `wpg-<version>-x86_64-pc-windows-msvc.zip` contains `wpg.exe` with the web UI and the Npcap backend, the sample templates and `packaging\windows\wpg-service.ps1`. The archive is not code-signed.

Verify the download, then clear the "downloaded from the Internet" mark before extracting:

```powershell
(Get-FileHash .\wpg-0.2.0-x86_64-pc-windows-msvc.zip -Algorithm SHA256).Hash   # compare with SHA256SUMS
Unblock-File .\wpg-0.2.0-x86_64-pc-windows-msvc.zip
Expand-Archive .\wpg-0.2.0-x86_64-pc-windows-msvc.zip -DestinationPath "C:\Program Files\wpg"
```

If SmartScreen still shows "Windows protected your PC", choose **More info → Run anyway** once.

Npcap is not included, because the licence of the free edition does not allow redistribution. Install Npcap yourself, with or without its WinPcap API-compatible mode.

`wpg.exe` starts without Npcap and loads `wpcap.dll` only when the `pcap` backend is first used. Without Npcap:

- `wpg doctor` fails the `npcap` check and links to <https://npcap.com/#download>. The check warns instead when Npcap looks installed but `wpcap.dll` is in neither `System32\Npcap` nor `System32`.
- Sending stops with `Npcap is not installed; install it from https://npcap.com/#download and run wpg doctor`.
- `scripts\build.ps1` prints a warning before it builds.

To run wpg in the background at boot, see [Running as a service](../operations/services.md).

# Web terminal (SSH / Telnet)

Open SSH and Telnet sessions to the devices under test from the wpg UI. You can watch a device's counters and logs while you send packets, without a separate terminal program or jump host.

The wpg server opens the connections. The web terminal therefore also works in labs your PC cannot reach directly, such as CML2, EVE-NG or a closed hardware lab. The design is recorded in [ADR-0011](https://github.com/SeiyaFunaokaJP/web-packet-generator/blob/main/docs/adr/0011-web-terminal.md).

## Enable the web terminal

The web terminal is disabled by default. Add a `[terminal]` section to `wpg.toml` and restart the server.

```toml
[terminal]
enabled = true                                 # Web terminal (SSH / Telnet)
allowed_targets = ["10.0.0.0/8", "*.lab.example", "console-srv:2001"]
record_sessions = true                         # keep session logs under <data_dir>/terminal-logs
idle_timeout_secs = 1800                       # close idle sessions after this many seconds (0 = never)
max_sessions = 8                               # simultaneous sessions, all users
```

| Key | Default | Meaning |
|---|---|---|
| `enabled` | `false` | Enable the web terminal |
| `allowed_targets` | `[]` | Targets sessions may connect to. Empty allows any target |
| `record_sessions` | `true` | Allow session logs on the server |
| `idle_timeout_secs` | `1800` | Seconds without input or output before a session is closed. `0` never closes it |
| `max_sessions` | `8` | Simultaneous sessions, counted across all users |

Environment variables set the same keys, for example `WPG_TERMINAL__ENABLED=true` or `WPG_TERMINAL__ALLOWED_TARGETS='["10.0.0.0/8"]'`.

Run `wpg config validate` to check the file. The command warns when the terminal is enabled on a non-loopback address with an empty `allowed_targets`.

### allowed_targets syntax

| Entry | Meaning |
|---|---|
| `r1`, `r1.lab.example` | That host name (case-insensitive), any port |
| `r1:22` | That host name, port 22 only |
| `*.lab.example` | Every subdomain of `lab.example` |
| `192.0.2.10`, `192.0.2.10:2001` | That IP address (and port) |
| `[2001:db8::1]:830` | IPv6 address and port |
| `10.0.0.0/8`, `2001:db8::/32` | An address block (CIDR) |

Host name entries are compared with the name the user typed. Address and CIDR entries are compared with the addresses that name resolves to, and the session connects only to an address that matched. Changing DNS afterwards cannot bypass the list.

## Connect to a device

Open **Terminal** in the sidebar (shortcut `g c`).

1. In the **Connect** form, set **Protocol** (SSH or Telnet), **Host** and **Port**. An empty port means 22 for SSH and 23 for Telnet. SSH also needs **User name**.
2. For SSH, choose the **Authentication**:
   - **Password**: wpg logs in with the password you enter. Leave the field empty to answer the server's login prompts in a dialog instead. Many network devices ask with a single hidden "Password:" prompt; wpg answers that prompt with the password you entered.
   - **Private key**: paste or load an OpenSSH, PEM or PuTTY `.ppk` key. Keys with a passphrase are supported.
3. Press **Connect**. The session opens in a new tab.

Several tabs can be open at once. Sessions stay connected while you use other pages.

**Save profile** stores the protocol, host, port, user name, authentication method and log options in the browser. Passwords, keys and passphrases are never stored.

### Confirm the host key on the first SSH connection

For a host wpg has not seen before, a dialog shows the host key algorithm and its SHA-256 fingerprint (`SHA256:...`). Compare the fingerprint with the real one before you continue. To get the real one:

- On the host itself, run `ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub`.
- From a machine with a trusted path to the host, run `ssh-keyscan -p 22 host | ssh-keygen -lf -`.
- On a network device, convert the public key the device shows to OpenSSH format and pass it to `ssh-keygen -lf`. On Cisco IOS the command is `show crypto key mypubkey rsa`. Some devices print MD5 or hexadecimal fingerprints, so compare the same format.

Then choose:

| Button | Result |
|---|---|
| **Trust and save** | Stores the key in `<data_dir>/terminal/known_hosts` on the server and connects. Later connections do not ask again |
| **Connect once** | Connects without storing the key. Useful for lab devices that are rebuilt often |
| **Cancel** | Does not connect |

`known_hosts` uses the OpenSSH format, so you can also add lines from `ssh-keyscan` to the file in advance.

When a host presents a key that differs from the stored one, wpg refuses the connection and shows both keys. The cause may be a man-in-the-middle attack. If the change is expected, for example after a device was replaced or its keys were regenerated, remove the stored key under **Known hosts** at the bottom of the page. Then connect again and confirm the new key.

### Connect through jump hosts (ProxyJump)

Under **Jump hosts (ProxyJump)** in the connection form, press **Add jump host** and enter the SSH servers to go through, nearest first. Up to 4 jump hosts are allowed. One click then reaches the device behind them, like `ssh -J ops@bastion,ops@inner admin@r1` in OpenSSH.

```
browser ── wpg server ──SSH── jump 1 ──SSH── jump 2 ──SSH / Telnet── device
```

- **Forwarding**: the wpg server connects only to jump host 1. Each later hop is reached through a `direct-tcpip` channel on the previous jump host, as with OpenSSH's `-W` and `ProxyJump`. The jump hosts' `sshd` must therefore have `AllowTcpForwarding` enabled.
- **Host keys**: each hop's host key is confirmed on first contact, as for a direct connection. The dialog and the login prompts name the hop they belong to.
- **Login**: each hop has its own password or private key. With an empty password, wpg asks at that hop. A profile stores each jump host's host, port and user name, but no keys or passwords.
- **Final target**: the device can be SSH or Telnet, so a terminal server's Telnet ports behind a bastion work too.
- **Errors**: the message names the jump host where the failure happened, for example "(at jump host 10.0.0.1:22)".
- **Audit**: the audit log and `GET /api/terminal/status` record the jump hosts as `via`.

`allowed_targets` applies to every hop, jump hosts included:

- The wpg server resolves the first jump host and checks it like a direct target.
- The jump host resolves the later hops and the final target. A host name is therefore compared with name entries only (`r1.lab`, `*.lab.example`), and an IP address with address and CIDR entries only. A CIDR entry does not admit a target given by name.

### Telnet

The Telnet client only answers the server's option requests: ECHO, SGA, NAWS (window size), terminal type `XTERM-256COLOR` and BINARY. The client never starts a negotiation, so the raw TCP console ports of terminal servers, CML2 and EVE-NG receive no stray bytes. Enter is sent as CR NUL, as the NVT rules require.

### Copy, paste and find

| Action | How |
|---|---|
| Copy | Select text (copied automatically by default), `Ctrl+Shift+C`, `Ctrl+Insert` |
| Paste | Right or middle click, `Ctrl+Shift+V`, `Shift+Insert`, `Ctrl+V` |
| Find | The search box in the toolbar. Enter finds the next match, Shift+Enter the previous one |

- **Several lines**: before pasting more than one line, wpg shows the line count and a preview. You can switch the confirmation off.
- **Pause per line**: wpg waits the set number of milliseconds after each line. Use the pause when you paste a configuration into a console with a small input buffer.
- **Send file** sends a text file after the same confirmation.

Font size, scrollback lines, copy on select, right-click paste, the paste confirmation and the pause per line are under **Terminal settings**. The settings are stored in the browser.

Browsers allow clipboard access only on HTTPS or localhost. Over plain HTTP from another host, right-click paste cannot read the clipboard, so use `Ctrl+V` or `Shift+Insert`. Copying still works.

### Record session logs

With `record_sessions = true`, the **Record a session log on the server** option in the connection form is on by default. wpg then writes what the remote side sends to `<data_dir>/terminal-logs/`.

A log is named like `20261027-101500_ssh_r1.lab_22_ab12cd34.log`: UTC time, protocol, host, port and session id.

- Only the remote side's output is recorded, never your keystrokes. Input that is not echoed, such as a password, does not reach the log.
- **Plain text log (remove escape sequences)** is on by default. With the option off, `cat` replays the log with colours.
- **Start log** and **Stop log** in the toolbar control recording during a session. Starting again creates a new file.
- A file stops growing at 256 MiB. The session continues.
- The **Session logs** list downloads and deletes logs. A log that is still being written cannot be deleted.
- Logs are never deleted automatically, so manage retention yourself. Files are created with mode 0600.

**Save scrollback** saves the terminal's scrollback from the browser as a text file. The button works without server-side logs.

## Security

With the web terminal enabled, the wpg server becomes a jump host into the test network.

- **Restrict the targets**: list only the lab ranges in `allowed_targets`. With an empty list, everyone who can log in to wpg can reach any host the server can reach, including management networks and internal servers.
- **Use HTTPS**: passwords and private keys travel from the browser to the wpg server. Away from localhost, use `wpg serve --tls` or a certificate. See [Authentication and TLS](security.md).
- **No stored secrets**: wpg never writes passwords, keys or passphrases to disk. The server holds them in memory only while the connection is being set up. The browser tab keeps what you typed in memory for reconnecting, until you close the tab.
- **Audit trail**: session starts, ends and refusals are logged with the target `wpg::audit`. Each entry has the wpg user, client address, target, login name, end reason, bytes in and out, and the log file. Storing or removing a host key and deleting a log are logged as well. `RUST_LOG=wpg::audit=info` prints only audit events.
- **Access**: only logged-in users can open sessions, and users with the viewer role cannot. The WebSocket accepts same-origin connections only, which includes a reverse proxy configured in `server.base_url`.
- **Idle timeout and session limit**: `idle_timeout_secs` closes abandoned sessions, and `max_sessions` caps simultaneous sessions.
- **Legacy algorithms**: to reach old network equipment, wpg offers SHA-1 key exchange and CBC ciphers at the lowest priority. They are used only when the device offers nothing better.

## Reverse proxy

Behind a reverse proxy, forward the WebSocket upgrade of `/api/terminal/ws` as you do for `/api/ws`. Example for nginx:

```nginx
location /api/terminal/ws {
    proxy_pass http://127.0.0.1:8080;
    proxy_http_version 1.1;
    proxy_set_header Upgrade $http_upgrade;
    proxy_set_header Connection "upgrade";
    proxy_set_header Host $host;
    proxy_read_timeout 3600s;
}
```

Keep `proxy_read_timeout` above `idle_timeout_secs`.

## API

| Method | Path | Purpose |
|---|---|---|
| GET | `/api/terminal/status` | Configuration (enabled, allowlist) and running sessions |
| GET | `/api/terminal/ws` | Session WebSocket (`403 terminal_disabled` when disabled) |
| GET | `/api/terminal/logs` | Session logs |
| GET / DELETE | `/api/terminal/logs/{name}` | Download / delete a log |
| GET | `/api/terminal/known-hosts` | Stored host keys |
| DELETE | `/api/terminal/known-hosts/{host}/{port}` | Remove a host key |

On the WebSocket, send a `connect` message first:

```json
{"type":"connect","protocol":"ssh","host":"r1","username":"admin","password":"...","cols":120,"rows":40}
```

The server answers with JSON messages of type `state`, `host_key`, `auth_prompt`, `connected`, `record`, `error` and `closed`. Terminal output arrives as binary frames. Send keystrokes as binary frames or as `{"type":"input","data":"..."}`. See `TerminalClientMessage` and `TerminalServerMessage` in the [API reference](../reference/api.md).

## Troubleshooting

| Message or symptom | Cause and fix |
|---|---|
| "This host is not in the server's allowed targets" | Add the host to `allowed_targets` and restart the server |
| "the host key has changed" | The device's key changed. If the change is legitimate, remove the old key under **Known hosts** |
| "SSH error: No common ... algorithm" | The device shares no algorithm with wpg. Enable newer ones on the device, such as aes-ctr, ecdh or ed25519 |
| "Login failed" | Check the user name, password or key. Some devices disable public key authentication |
| "The connection failed" with "(at jump host ...)" | The jump host cannot reach the next hop, or its `sshd` has `AllowTcpForwarding no` |
| Right-click paste does nothing | You are using plain HTTP from another host. Use `Ctrl+V` or `Shift+Insert`, or switch to HTTPS |
| Garbled layout | Resizing the window notifies the device. On a Telnet device without NAWS, set the size on the device, for example with `terminal length 0` |

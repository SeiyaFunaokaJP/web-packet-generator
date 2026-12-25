# First login

Start the server and open the address it prints:

```sh
wpg serve                       # listens on 127.0.0.1:8080
```

## Set the administrator password

With no password configured, the first visit shows the **Set the administrator password** screen. Choose a password and click **Set password**.

![The login screen](../images/login.png)

You can also set the password before starting. When several sources are set, the first one in this table wins:

| Source | Notes |
|---|---|
| `wpg serve --password <password>` | Visible in the process list. Prefer one of the other sources. |
| `wpg serve --password-file <file>` | A file that holds the password |
| The `WPG_PASSWORD` environment variable | |
| `wpg config set-password` | Prompts for the password and stores its argon2id hash as `[auth] password_hash` in `wpg.toml` |

Until a password exists, wpg only listens on local addresses, and only a browser on the same machine can set the password.

### Access from another machine

1. Set a password with one of the sources above.
2. Start with `wpg serve --bind 0.0.0.0:8080`.
3. Add `--tls` to serve HTTPS, or put a reverse proxy with TLS in front. Without a certificate in `wpg.toml`, `--tls` generates a self-signed one.

See [Authentication and TLS](../operations/security.md).

## Learn the screens

After login you land on the **Dashboard**. It shows totals, running jobs, the `wpg doctor` summary and the interfaces.

![The dashboard: totals, running jobs, the self-check summary and the interfaces](../images/dashboard.png)

The sidebar opens the other screens:

| Screen | What you do there |
|---|---|
| **Traffic test** | Send streams between ports and see what was sent, received and lost. See [Traffic test](../operations/traffic-test.md). |
| **Builder** | Build or edit a packet layer by layer |
| **Jobs** | Send a template on an interface at a chosen rate |
| **Templates** | Browse, search and duplicate templates |
| **Receive** | Count, capture and verify received frames. See [Receive and verification](../operations/rx-verify.md). |
| **Terminal**, **SNMP**, **DHCP** | Tools for the device under test: the [web terminal](../operations/terminal.md), the [SNMP tool](../operations/snmp.md) and the [DHCP server](../operations/dhcp.md) |
| **Settings** | Language, theme, API tokens, user-defined protocols and version information |

The language menu and the theme toggle are also in the header of every screen. Press `?` for the keyboard shortcuts.

### Templates

The bundled library (`examples`, `protocols`, `scenarios`, `malformed`, `interop`) is listed here. Search by name, protocol or tag, such as `protocol:ipv4`, `layer:l3`, `scenario` or `malformed`. Library templates are read-only: click **Duplicate** to edit a copy.

![The template library, searched for UDP templates](../images/templates.png)

### Builder

Stack layers, edit fields, and watch the hex dump and the field tree update. An empty builder offers common stacks such as "Ethernet II / IPv4 / UDP" under **Start from a common stack**.

Every field starts with its default value. Type to set a manual value, and click ↺ to go back to the default. A field can also take a generator, such as a range of addresses.

![The builder: layer stack, field editor with a generator on the IPv4 source address, hex dump and field tree](../images/builder.png)

By default the builder only makes packets that follow the protocol definitions:

- Computed fields such as lengths and checksums are locked.
- Out-of-spec values are errors. They appear under the field and in the toolbar, and they block saving and creating a job.

To build malformed test traffic, turn on **Allow malformed packets** in the toolbar:

- Computed fields get an **Override** button.
- Out-of-spec values become warnings.

The browser remembers the switch. The switch also turns on automatically when you open a template that is already out of spec, such as the `malformed` ones.

### Jobs

Click **New job**, pick a template, an interface, a rate and a count, and start the job.

- **Write to a file instead of sending** makes a dry run that writes a pcapng file.
- Burst, workers and the verification signature are under **Advanced**.
- **Run again** restarts a finished job. **Edit as new job** copies its settings into the form.

![The new-job form: template, backend, dry-run file, rate, count and the verification signature](../images/job-new.png)

![A finished job: live statistics, per-stream and per-worker counters and pacing accuracy](../images/job-detail.png)

## Next steps

- If sending is refused, run `wpg doctor` and read [Permissions](permissions.md).
- Work through the [ARP sweep tutorial](../tutorials/arp-sweep.md).

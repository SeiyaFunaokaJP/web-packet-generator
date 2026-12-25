# User-defined protocols (protocols.d)

Add proprietary or in-house protocols as YAML files, without writing Rust. A user-defined protocol works like a built-in one: building with Auto lengths and checksums, parsing (`wpg import` and the packet tree on the Receive page), generators, and the Builder with its preview.

## Load the files

| Where | How |
|---|---|
| `wpg serve` | `[protocols] dirs = ["/etc/wpg/protocols.d"]` in `wpg.toml`, plus `--protocols-dir <DIR>`. Both are used |
| `send`, `render`, `import`, `template`, `bench`, `capture` | The same `[protocols] dirs` and `--protocols-dir <DIR>`. `wpg.toml` is the file in the working directory, or the one given with `--config` |
| `wpg protocols` | `--protocols-dir <DIR>` only |
| Web UI | After login, the web UI fetches the server's definitions from `GET /api/protocols/extensions` and adds them to the in-browser catalog. A page reload fetches them again |

- `--protocols-dir` is repeatable. The `WPG_PROTOCOLS_DIR` environment variable sets one directory.
- wpg loads the `*.yaml` / `*.yml` files directly in each directory, in file name order. Subdirectories are not read.
- On an invalid definition the command stops with exit status 2 and prints the file and the reason.
- `wpg config validate` checks `protocols.dirs` too.

```sh
wpg render examples/acme-telemetry.wpg.yaml -o acme.pcapng --protocols-dir examples/protocols.d
wpg import acme.pcapng -o acme.wpg.yaml --protocols-dir examples/protocols.d
```

### Reload a running server

`wpg serve` reads the directories at startup. After you add, change or remove files, reload them without a restart:

- Web UI: **Settings → User-defined protocols → Reload**.
- API: `POST /api/protocols/reload`. Like other changes, the request needs an admin session and `X-CSRF-Token`. The response lists the directories and the files now in use.

What a reload does:

- wpg reads the same directories again. A changed `[protocols] dirs` in `wpg.toml` needs a restart.
- Connected browsers get a `protocols_changed` event and fetch the definitions again.
- Running jobs keep the definitions they started with.
- If a file does not load, the response is `422 invalid_protocols` with `details.file` and `details.reason`, and the protocols in use stay unchanged.

Every distinct set of definitions stays in memory until the server exits, because running jobs may still use it. Reloading a set that was loaded before reuses it. The memory used is small, but restart the server now and then if you reload very often during development.

## Check and inspect: `wpg protocols`

| Command | What it does |
|---|---|
| `wpg protocols list [--json]` | Lists the protocols: id, name, layer and source (`built-in`, or the file of a user-defined one from `--protocols-dir`) |
| `wpg protocols show <id> [--json]` | Prints a definition as an extension file (YAML), a starting point for a new protocol; `--json` prints the definition IR |
| `wpg protocols check <file\|dir>...` | Checks extension files without loading them anywhere; exit status 1 on errors |

`check` reads each file, then merges the files with the built-in protocols and the other files of `--protocols-dir`, so files may refer to each other. Errors name the file and the place in it:

```text
my.yaml: protocols[0].fields[2]: missing field `bits` at line 12 column 9
acme.yaml: bind[0]: `udp.dst_port` value 4789 is already bound to `vxlan`
```

To start a new protocol from an existing one:

```sh
wpg protocols show udp > protocols.d/my-proto.yaml
# change `id` (and `name`), remove the `description_key` lines, edit the fields
wpg protocols check protocols.d/my-proto.yaml
```

## File format

A file has `protocols`, the new protocol definitions, and `bind`, entries added to the next-layer tables of existing protocols. Either may be omitted. The repository has a full example: [`examples/protocols.d/acme-telemetry.yaml`](https://github.com/SeiyaFunaokaJP/web-packet-generator/blob/main/examples/protocols.d/acme-telemetry.yaml).

```yaml
protocols:
  - id: acme_tlm            # unique id (the name used as `protocol:` in templates)
    name: ACME Telemetry    # display name
    layer: l7               # palette class: l2 / l3 / l4 / l7 / payload
    fields:                 # in wire order
      - name: version
        type: { kind: uint, bits: 4 }
        default: { uint: 1 }
      - name: msg_type
        type:
          kind: enum
          bits: 4
          variants:
            - { value: 1, name: report }
            - { value: 2, name: alarm }
        default: { uint: 1 }
      - name: length
        type: { kind: uint, bits: 16 }
        auto: { kind: length, of: total }   # octets of the header and what follows
      - name: readings
        type: { kind: bytes, len: { kind: to_end } }

bind:
  - under: udp          # lower protocol
    value: 47000        # value of its selector field (UDP: dst_port, and src_port when parsing)
    protocol: acme_tlm
```

### Protocol definitions

A definition has the same shape as the JSON returned by `GET /api/protocols/{id}`. `wpg protocols show <id>` prints an existing protocol in this format.

- Field types (`type.kind`): `uint` / `int` (`bits`), `enum` (`bits`, `variants`), `flags` (`bits`, `flags`), `bytes` (`len`), `mac`, `ipv4`, `ipv6`, `nsap`, `cstring`, `tlv`, `list`, `padding`, `raw`.
- Defaults (`default`) are single-key maps naming the value type: `{ uint: 1 }`, `{ bytes: [0, 1] }`.
- Auto computations (`auto`): lengths (`kind: length`, `of: header | payload | total`), checksums (`kind: checksum`, `algorithm: internet | internet_pseudo_header | fletcher | crc32 | crc32c`), next protocol (`kind: next_protocol`), and `count`, `size` and `counter`.
- Next-layer selection (`next`): to carry other protocols on top of this one, give `field` and a `table` (`value` → `protocol`).

wpg checks a definition on load in the same way as the built-ins: bit widths, octet alignment, Auto targets and so on. Unknown keys are errors.

### Bindings (`bind`)

| Key | Meaning |
|---|---|
| `under` | Lower protocol id (`udp`, `tcp`, `ethernet2`, `dot1q`, `ipv4` ...) |
| `value` / `max` | Selector field value (with `max`: the range `value..=max`) |
| `protocol` | Protocol selected by the value (built-in or from an extension) |
| `field` | Selector field name, only needed when the lower protocol has no next-layer table yet; otherwise it must match the existing selector |

To bind by EtherType, add one entry per lower layer you need, for example `ethernet2` and `dot1q` for frames with a VLAN tag.

## Limits

- You cannot reuse a built-in protocol id or change a built-in definition. Two files that define the same id are an error too.
- You cannot bind a value that the lower protocol already maps to another protocol, for example UDP 4789 (VXLAN).
- UDP / TCP ports are not Auto: set `dst_port` in templates. `bind` is used for parsing and for the suggestions in the Builder.
- Field descriptions (`description_key`) are for built-ins. Leave them out of user-defined protocols.
- The protocol reference (`wpg docs gen`) covers the built-in protocols only.

<!-- wpg-docs-gen:begin reference-links -->
## Generated reference

Field reference of the protocols on this page (generated from the definitions):

[`ethernet2`](../reference/protocols/ethernet2.md) · [`dot1q`](../reference/protocols/dot1q.md) · [`ipv4`](../reference/protocols/ipv4.md) · [`tcp`](../reference/protocols/tcp.md) · [`udp`](../reference/protocols/udp.md) · [`ipv6`](../reference/protocols/ipv6.md) · [`raw`](../reference/protocols/raw.md)
<!-- wpg-docs-gen:end reference-links -->

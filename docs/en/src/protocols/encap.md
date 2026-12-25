# Encapsulation and tunnels

Status: draft

wpg builds and decodes VXLAN, GRE, NVGRE, MPLS, MPLS-in-UDP, L2TPv2 and v3, GTP-U, Geneve and IP-in-IP. Samples are in `templates/protocols/encap/`. The definitions are in `crates/wpg-protocols/src/encap.rs`.

## Protocols and samples

| id | Protocol | Layer below | Layer above | Sample |
|---|---|---|---|---|
| `vxlan` | VXLAN | UDP 4789 | `ethernet2` | `vxlan.wpg.yaml` |
| `geneve` | Geneve | UDP 6081 | chosen by `protocol_type` | `geneve.wpg.yaml` |
| `gre` | GRE (4-octet base) | IPv4 protocol / IPv6 next header 47 | `protocol_type` (IPv4 / IPv6 / `0x6558` Ethernet / MPLS) | `gre-ipv4.wpg.yaml` |
| `nvgre` | NVGRE | build only (IP protocol 47 decodes as `gre`) | `ethernet2` | `nvgre.wpg.yaml` |
| `mpls` | one MPLS label | EtherType `0x8847` / `0x8848`, GRE, UDP 6635 (MPLS-in-UDP) | `s = 0`: another `mpls`; `s = 1`: IPv4 / IPv6 by first nibble | `mpls-ipv4.wpg.yaml`, `mpls-in-udp.wpg.yaml` |
| `l2tpv2` | L2TPv2 | UDP 1701 | body is opaque | `l2tpv2.wpg.yaml` |
| `l2tpv3` | L2TPv3 over IP | IPv4 protocol / IPv6 next header 115 | body is opaque | `l2tpv3.wpg.yaml` |
| `gtpu` | GTP-U (mandatory 8 octets) | UDP 2152 | IPv4 / IPv6 by first nibble | `gtpu-ipv4.wpg.yaml` |
| — | IP-in-IP / 6in4 | IPv4 protocol 4 → `ipv4`, 41 → `ipv6` | — | `ipip.wpg.yaml`, `6in4.wpg.yaml` |

IP-in-IP has no protocol of its own. Stack `ipv4` or `ipv6` on top of `ipv4`, and the outer `protocol` becomes 4 or 41 automatically.

To try a sample, render it to a capture file:

```sh
wpg render templates/protocols/encap/vxlan.wpg.yaml -o vxlan.pcapng
```

## Auto fields

- `gre.protocol_type`, `geneve.protocol_type`: from the next layer.
- `gtpu.length`: the length after the GTP-U header.
- `mpls.s` (bottom of stack): 0 when the next layer is `mpls`, 1 otherwise. Stack one `mpls` layer per label.
- The outer UDP destination port, EtherType and IP protocol follow from the layer stacked above them.

## Limits and approximations

- **GRE**: `gre` is the 4-octet base only, flags plus protocol type. The checksum, key and sequence number fields exist only when their flag bit is set, and the engine has no conditional fields. Setting a flag therefore does not add the field.
  - For NVGRE, the common keyed case, use `nvgre`. The Key bit of `nvgre` is on by default, and the key is split into `vsid` and `flow_id`.
  - `nvgre` is build-only. A received packet decodes as `gre`, and the 4 key octets are misread as the start of the inner frame.
  - For other options, put the values in a `raw` layer right after `gre` and set the flags by hand.
- **MPLS pseudowires**: below the bottom label, the payload is identified by its first nibble (4 → IPv4, 6 → IPv6). A control word or an Ethernet pseudowire has no reliable marker and decodes as `raw`. When building, stack `ethernet2` explicitly.
- **GTP-U**: the optional fields are not modelled. These are the sequence number, the N-PDU number and the extension headers, which are present according to the E, S and PN flags.
- **Geneve**: the options are an opaque `options` region sized by `opt_len`. An option header has 3 flag bits and a 5-bit length, which are narrower than an octet.
- **L2TPv2 / v3**: the body is opaque octets. The header fields depend heavily on the message kind (control or data) and on flag bits.

<!-- wpg-docs-gen:begin reference-links -->
## Generated reference

Field reference of the protocols on this page (generated from the definitions):

[`ethernet2`](../reference/protocols/ethernet2.md) · [`ipv4`](../reference/protocols/ipv4.md) · [`ipv6`](../reference/protocols/ipv6.md) · [`vxlan`](../reference/protocols/vxlan.md) · [`gre`](../reference/protocols/gre.md) · [`nvgre`](../reference/protocols/nvgre.md) · [`mpls`](../reference/protocols/mpls.md) · [`gtpu`](../reference/protocols/gtpu.md) · [`geneve`](../reference/protocols/geneve.md) · [`l2tpv2`](../reference/protocols/l2tpv2.md) · [`l2tpv3`](../reference/protocols/l2tpv3.md) · [`raw`](../reference/protocols/raw.md)
<!-- wpg-docs-gen:end reference-links -->

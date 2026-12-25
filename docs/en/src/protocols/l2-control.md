# L2 control protocols

Status: draft

wpg builds and decodes LLDP, CDP, STP, LACP and Marker, EAPOL, PPPoE and PPP (LCP, IPCP). Samples are in `templates/protocols/l2/`. The definitions are in `crates/wpg-protocols/src/l2control.rs`.

## Protocols and samples

| id | Protocol | Layer below | Sample |
|---|---|---|---|
| `lldp` | LLDP (IEEE 802.1AB) | `ethernet2` EtherType `0x88cc` | `lldp.wpg.yaml` |
| `cdp` | CDP | `dot3` → `llc` → `snap` (OUI `0x00000c`, PID `0x2000`) | `cdp.wpg.yaml` |
| `stp` | STP / RSTP / MSTP BPDU | `dot3` → `llc` (DSAP/SSAP `0x42`) | `stp.wpg.yaml` |
| `lacp` | LACPDU (Slow Protocols subtype 1) | `ethernet2` EtherType `0x8809` | `lacp.wpg.yaml` |
| `marker` | Marker / Marker Response (subtype 2) | `ethernet2` EtherType `0x8809` | `marker.wpg.yaml` |
| `eapol` | EAPOL (IEEE 802.1X) | `ethernet2` EtherType `0x888e` | `eapol.wpg.yaml` |
| `pppoe_discovery` | PPPoE Discovery (PADI to PADT) | `ethernet2` EtherType `0x8863` | `pppoe-discovery.wpg.yaml` |
| `pppoe_session` | PPPoE Session | `ethernet2` EtherType `0x8864` | `pppoe-ppp-lcp.wpg.yaml` |
| `ppp` / `ppp_lcp` / `ppp_ipcp` | PPP (LCP / IPCP) | `pppoe_session` | `pppoe-ppp-lcp.wpg.yaml`, `pppoe-ppp-ipcp.wpg.yaml` |

To try a sample, render it to a capture file:

```sh
wpg render templates/protocols/l2/lldp.wpg.yaml -o lldp.pcapng
```

## Auto fields

- `cdp.checksum`: the RFC 1071 Internet checksum.
- `eapol.length`, `pppoe_discovery.length`, `ppp_lcp.length` / `ppp_ipcp.length`: the length of what follows.
- `ppp.protocol`: from the next layer (LCP, IPCP, IPv4, IPv6, ...).
- The length octets of CDP / PPPoE / LCP / IPCP TLVs and options.

## Limits and approximations

- **LLDP TLV lengths are not Auto.** When you change a TLV value, change its `length` too. The trailing End TLV (type 0) is an explicit item as well. The reason: an LLDP TLV header is a 7-bit type plus a 9-bit length, and the engine's TLV type only handles whole-octet widths. `tlvs` is therefore a list of `{ type: uint(7), length: uint(9), value }` structs with a Manual `length`.
- **CDP checksum**: wpg computes the standard Internet checksum. Cisco's implementation sign-extends the trailing octet of an odd-length PDU, so **for odd-length PDUs the value differs from real devices.** Keep the TLVs at an even total length, or set the checksum by hand.
- **STP**: the IEEE 802.1D Configuration BPDU (35 octets) is typed exactly. The RSTP / MSTP extension is an opaque `trailer`: Version 1 Length, Version 3 Length and the MSTI configuration records.
  - For an RST BPDU, set `protocol_version` and `bpdu_type`, and put the Version 1 Length (`00`) in `trailer`.
  - For an MST BPDU, also give the rest of the MST part in `trailer` as hex.
- **STP identifiers and timers**: bridge and root identifiers are split into the 2-octet priority, which includes the system-id extension, and the 6-octet MAC. Timers are in units of 1/256 second, so a `max_age` of 20 s is `0x1400`.
- **EAPOL**: the body is an opaque `body`. For type 0, the body is the EAP packet.

<!-- wpg-docs-gen:begin reference-links -->
## Generated reference

Field reference of the protocols on this page (generated from the definitions):

[`ethernet2`](../reference/protocols/ethernet2.md) · [`dot3`](../reference/protocols/dot3.md) · [`llc`](../reference/protocols/llc.md) · [`snap`](../reference/protocols/snap.md) · [`lldp`](../reference/protocols/lldp.md) · [`cdp`](../reference/protocols/cdp.md) · [`stp`](../reference/protocols/stp.md) · [`lacp`](../reference/protocols/lacp.md) · [`marker`](../reference/protocols/marker.md) · [`eapol`](../reference/protocols/eapol.md) · [`pppoe_discovery`](../reference/protocols/pppoe_discovery.md) · [`pppoe_session`](../reference/protocols/pppoe_session.md) · [`ppp`](../reference/protocols/ppp.md) · [`ppp_lcp`](../reference/protocols/ppp_lcp.md) · [`ppp_ipcp`](../reference/protocols/ppp_ipcp.md)
<!-- wpg-docs-gen:end reference-links -->

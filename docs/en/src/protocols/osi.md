# OSI encapsulation (P2)

Status: draft

CLNP, ES-IS and IS-IS share one OSI network-layer encapsulation and the NSAP address type. Sample: `templates/protocols/l2/dot3-llc-osi.wpg.yaml`. Source: `crates/wpg-protocols/src/osi.rs`.

## Stack the layers

| Layer below | Selector | Layer above |
|---|---|---|
| `llc` | DSAP / SSAP `0xfe` | chosen by the PDU's leading NLPID octet |
| `ppp` | protocol `0x0023` (RFC 1377) | same |

Put `osi` or a dedicated PDU such as `clnp`, `esis_ish` or `isis_l1_lan_hello` on top of `llc` or `ppp`. wpg sets the LLC DSAP / SSAP to `0xfe` and the PPP `protocol` to `0x0023`.

In the 802.3 layer below `llc`, write `length: auto` as the samples do. The length is computed either way, but without that line `wpg template lint` warns that `length` will be Manual.

## How a capture is decoded

An OSI PDU has no "next protocol" number in front of it. The first octet of the PDU, the NLPID (ISO/IEC TR 9577), identifies the PDU, so `llc` and `ppp` read that octet to choose the next layer.

| NLPID | Decoded as |
|---|---|
| `0x81` | CLNP, see [CLNP / ES-IS](clnp.md) |
| `0x82` | ES-IS, see [CLNP / ES-IS](clnp.md) |
| `0x83` | IS-IS, see [IS-IS](isis.md) |
| Any other value, for example `0x00` (the inactive subset of ISO 8473) | The generic `osi` PDU: the NLPID followed by opaque octets |

A PDU that is too short for its dedicated definition also decodes as `osi`.

## Write NSAP addresses

- Write the address in hex, for example `49.0001.1921.6800.1001.00`. Dots and spaces are ignored, and a `0x` prefix is allowed.
- An `nsap` value is the address only, 1 to 20 octets. On the wire a 1-octet length precedes the address. wpg writes that length when building and reads it when parsing.
- The field editor in the web UI shows the address split into AFI, area, system ID (6 octets) and NSEL. Addresses shorter than 8 octets are not split.
- A `range` generator steps the system ID, for example `49.0001.1921.6800.1001.00-49.0001.1921.6800.1004.00`.

## Limits

- The NLPID of `osi` is not Auto. Set it yourself.
- A generic `osi` layer whose NLPID is `0x81`, `0x82` or `0x83` reads back as CLNP, ES-IS or IS-IS when it is long enough.

<!-- wpg-docs-gen:begin reference-links -->
## Generated reference

Field reference of the protocols on this page (generated from the definitions):

[`llc`](../reference/protocols/llc.md) · [`ppp`](../reference/protocols/ppp.md) · [`osi`](../reference/protocols/osi.md) · [`clnp`](../reference/protocols/clnp.md) · [`esis_ish`](../reference/protocols/esis_ish.md) · [`isis_l1_lan_hello`](../reference/protocols/isis_l1_lan_hello.md)
<!-- wpg-docs-gen:end reference-links -->

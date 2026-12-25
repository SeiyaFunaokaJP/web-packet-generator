# CLNP / ES-IS (P2)

Status: draft

Build CLNP (ISO 8473-1) and ES-IS (ISO 9542) PDUs. Both run directly over the [OSI encapsulation](osi.md). Samples: `templates/protocols/l3/clnp-*.wpg.yaml` and `templates/protocols/routing/esis-*.wpg.yaml`. Source: `crates/wpg-protocols/src/clnp.rs`.

## Pick a PDU and stack the layers

| id | PDU | Samples |
|---|---|---|
| `clnp` | CLNP, every PDU type: DT (`0x1c`), MD (`0x1d`), ER (`0x01`), ERQ / ERP (`0x1e` / `0x1f`) | `clnp-dt` (segmentation part), `clnp-er` (reason for discard), `clnp-erq` (priority, source routing) |
| `esis_esh` | ES-IS End System Hello (2) | `esis-esh` |
| `esis_ish` | ES-IS Intermediate System Hello (4) | `esis-ish` (ES configuration timer) |
| `esis_rd` | ES-IS Redirect (6) | `esis-rd` |
| `esis` | Any ES-IS PDU: fixed part + opaque octets | `esis-generic` |

```text
dot3 / llc / clnp / payload        # DT carrying a transport PDU
dot3 / llc / clnp / raw            # ER carrying the discarded header
dot3 / llc / esis_esh              # to 09:00:2b:00:00:05 (AllIntermediateSystems)
dot3 / llc / esis_ish              # to 09:00:2b:00:00:04 (AllEndSystems)
ppp / clnp / payload               # PPP protocol 0x0023
```

- wpg sets the LLC DSAP / SSAP (`0xfe`) and the PPP protocol (`0x0023`).
- The `clnp` layer is the header only. Put the data in the next layer, usually `payload` or `raw`: the transport PDU for DT, the header of the discarded PDU for ER, the echoed PDU for ERQ / ERP.

## How a capture is decoded

- NLPID `0x81` selects `clnp`.
- NLPID `0x82` selects the generic `esis`. Its `pdu_type` then selects `esis_esh`, `esis_ish` or `esis_rd`. An unknown type stays `esis`.
- A PDU shorter than the fixed part decodes as the generic `osi`. The fixed part is 11 octets for CLNP and 9 for ES-IS.

## Auto fields

| Field | Rule |
|---|---|
| `length_indicator` | Header length in octets (CLNP: up to the end of the options; ES-IS: the whole PDU) |
| `segment_length` (CLNP) | Length of the whole PDU (header + data) |
| `checksum` | ISO 8473 Fletcher checksum of the header (CLNP) or of the whole PDU (ES-IS). A Manual `0` means "checksum not used": wpg sends the `0` unchanged and reports that the value differs from Auto, because a computed checksum is never 0 |
| `sp` (CLNP) | 1 when the `segmentation` part has an element, else 0 |
| `number_of_source_addresses` (ESH) | Number of `source_addresses` |
| `bsnpa_length` (RD) | Size of `bsnpa` |

The CLNP segmentation part is a list with at most one element. wpg does not compute `total_length`, the length of the PDU before segmentation:

```yaml
- protocol: clnp
  fields:
    segmentation:
      - { data_unit_identifier: 1, segment_offset: 0, total_length: 69 }
```

## Options

Options follow the addresses and the segmentation part. Each option is `{code, length, value}`. The options end where `length_indicator` says the header ends, so everything after the header is the next layer, even though the addresses vary in size.

| Code | Name (`name`) | Value fields | In |
|---|---|---|---|
| `0xc5` | `security` | `value` (octets) | CLNP, ES-IS |
| `0xc3` | `qos_maintenance` | `value` (octets) | CLNP, ES-IS |
| `0xcd` | `priority` | `value` | CLNP, ES-IS |
| `0xc8` / `0xcb` | `source_routing` / `recording_of_route` | `route_type` (`partial` / `complete`), `next_address`, `addresses`: list of `{address}` | CLNP |
| `0xcc` | `padding` | `data` | CLNP |
| `0xc1` | `reason_for_discard` | `reason` (`destination_unknown`, `lifetime_expired_in_transit`, ...), `pointer` | CLNP (ER) |
| `0xe1` / `0xe2` | `address_mask` / `snpa_mask` | `mask` | ES-IS |
| `0xc6` | `es_configuration_timer` | `seconds` | ES-IS (ISH) |

Other options are kept as `{ type: N, data: "..." }`.

## Limits

- wpg does not compute the segmentation `total_length`. wpg also does not split a large PDU into several frames or reassemble one.
- Security and QoS maintenance values are octets. Their formats, such as globally unique or source address specific, are not split into fields.
- The subnetwork address of a Redirect (`bsnpa`) is octets. A MAC address is 6 octets: `"02 00 00 00 00 02"`.
- An empty `net` (`""`) makes the Redirect point to an end system.

<!-- wpg-docs-gen:begin reference-links -->
## Generated reference

Field reference of the protocols on this page (generated from the definitions):

[`osi`](../reference/protocols/osi.md) · [`clnp`](../reference/protocols/clnp.md) · [`esis`](../reference/protocols/esis.md) · [`esis_esh`](../reference/protocols/esis_esh.md) · [`esis_ish`](../reference/protocols/esis_ish.md) · [`esis_rd`](../reference/protocols/esis_rd.md) · [`payload`](../reference/protocols/payload.md) · [`raw`](../reference/protocols/raw.md)
<!-- wpg-docs-gen:end reference-links -->

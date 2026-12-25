# IS-IS (P2)

Status: draft

Build IS-IS PDUs (ISO/IEC 10589, RFC 1195 and the RFCs of the TLVs below). IS-IS runs directly over the [OSI encapsulation](osi.md). Samples: `templates/protocols/routing/isis-*.wpg.yaml`. Source: `crates/wpg-protocols/src/isis.rs`.

## Pick a PDU and stack the layers

| id | PDU (type) | Samples |
|---|---|---|
| `isis_l1_lan_hello` / `isis_l2_lan_hello` | LAN Hello L1 (15) / L2 (16) | `isis-l1-lan-hello` (padded), `isis-l2-lan-hello` |
| `isis_p2p_hello` | Point-to-point Hello (17) | `isis-p2p-hello` (three-way adjacency, padded) |
| `isis_l1_lsp` / `isis_l2_lsp` | LSP L1 (18) / L2 (20) | `isis-l1-lsp` (narrow metrics), `isis-l2-lsp` (wide metrics, TE, SR) |
| `isis_l1_csnp` / `isis_l2_csnp` | CSNP L1 (24) / L2 (25) | `isis-l1-csnp`, `isis-l2-csnp` |
| `isis_l1_psnp` / `isis_l2_psnp` | PSNP L1 (26) / L2 (27) | `isis-l1-psnp`, `isis-l2-psnp` |
| `isis` | Any PDU: common header + opaque octets | `isis-generic` |

Each PDU is a single layer: the 8-octet common header, the fixed fields of the PDU and the TLVs.

```text
dot3 / llc / isis_l1_lan_hello      # to 01:80:c2:00:00:14 (AllL1ISs); L2: ...:15
dot3 / llc / isis_p2p_hello         # to 09:00:2b:00:00:05 (AllISs) on Ethernet
ppp / isis_l2_lsp                   # PPP protocol 0x0023
```

wpg sets the LLC DSAP / SSAP (`0xfe`) and the PPP protocol (`0x0023`). When a capture is parsed, NLPID `0x83` selects the generic `isis`, and its `pdu_type` then selects the dedicated PDU. An unknown PDU type stays `isis`.

## Auto fields

| Field | Rule |
|---|---|
| `pdu_length` | Length of the whole PDU |
| LSP `checksum` | ISO 8473 Fletcher checksum from the LSP ID to the end of the PDU. The fields before the LSP ID (common header, PDU length, remaining lifetime) are excluded, so it stays correct for any lifetime |
| Hello padding | Set `pdu_length` of a Hello to a Manual value and wpg appends Padding TLVs (type 8, up to 255 octets each) until the PDU is exactly that long. For an Ethernet MTU of 1500, use `pdu_length: 1497`, which leaves room for the 3-octet LLC header. With `pdu_length` on Auto, no padding is added. wpg warns when the missing size cannot be filled with TLVs, which happens when one octet is missing |
| `sub_tlvs_length` (extended IS / IP / IPv6 reachability) | Size of the `sub_tlvs` that follow |
| `sub_tlvs_present` (S bit, TLV 135 / 236) | 1 when the entry has a `sub_tlv_block`, else 0 |

`header_length` is a constant per PDU type (27 / 20 / 33 / 17). The field has a default instead of an Auto rule, and wpg warns when you change the value.

## TLVs

| Code | Name (`name`) | Value fields |
|---|---|---|
| 1 | `area_addresses` | `addresses`: list of `{address}` (NSAP, e.g. `49.0001`) |
| 2 | `is_reachability` | `virtual_flag`, `neighbors`: `{default_metric, delay_metric, expense_metric, error_metric, neighbor_id}` |
| 6 | `is_neighbors` | `neighbors`: MAC list |
| 8 | `padding` | `data` |
| 9 | `lsp_entries` | `entries`: `{remaining_lifetime, lsp_id, sequence_number, checksum}` |
| 10 | `authentication` | `auth_type` (`cleartext` / `hmac_md5`), `value` |
| 22 | `extended_is_reachability` | `neighbors`: `{neighbor_id, metric, sub_tlvs_length, sub_tlvs}` |
| 128 / 130 | `ip_internal_reachability` / `ip_external_reachability` | `prefixes`: `{4 metrics, ip_address, subnet_mask}` |
| 129 | `protocols_supported` | `nlpids` (`ipv4`, `ipv6`, `clnp`) |
| 132 | `ip_interface_addresses` | `addresses` |
| 134 | `te_router_id` | `router_id` |
| 135 | `extended_ip_reachability` | `prefixes`: `{metric, up_down, sub_tlvs_present, prefix_length, prefix, sub_tlv_block}` |
| 137 | `dynamic_hostname` | `hostname` |
| 232 | `ipv6_interface_addresses` | `addresses` |
| 236 | `ipv6_reachability` | `prefixes`: `{metric, up_down, external, sub_tlvs_present, prefix_length, prefix, sub_tlv_block}` |
| 240 | `p2p_adjacency_state` | `adjacency_state`, `extended_local_circuit_id`, `neighbor_system_id`, `neighbor_extended_local_circuit_id` |
| 242 | `router_capability` | `router_id`, `flags` (S / D), `sub_tlvs` |

Sub-TLVs:

- Extended IS reachability (22): administrative group (3), link local / remote IDs (4), IPv4 interface / neighbor address (6 / 8), maximum / reservable / unreserved bandwidth (9 / 10 / 11), TE default metric (18), Adj-SID / LAN-Adj-SID (31 / 32).
- Extended IP / IPv6 reachability (135 / 236): 32 / 64-bit administrative tags (1 / 2), Prefix-SID (3), prefix attribute flags (4).
- Router capability (242): SR capabilities (2), SR algorithms (19).

`prefix` holds `ceil(prefix_length / 8)` octets, so write only the significant octets: `192.0.2.0/24` is `prefix_length: 24, prefix: "c00002"`. Write the optional sub-TLVs of a prefix as a one-element `sub_tlv_block` list:

```yaml
- extended_ip_reachability:
    prefixes:
      - metric: 0
        prefix_length: 32
        prefix: "c0000201"
        sub_tlv_block:
          - sub_tlvs:
              - { prefix_sid: { flags: 0x40, algorithm: 0, sid: "00000001" } }
```

Other TLVs are kept as `{ type: N, data: "..." }`.

## Limits

- System IDs are always 6 octets (`id_length` 0). Other ID lengths are not modelled.
- TE bandwidths are raw 32-bit IEEE floating-point values. SIDs, labels and SR capability ranges are octets: 3 octets for a label, 4 for an index.
- wpg does not compute the HMAC-MD5 authentication value or the cryptographic authentication of RFC 5310.
- TLV 240 is modelled in its 15-octet form. The shorter 1-octet and 5-octet forms read back as `data`.

<!-- wpg-docs-gen:begin reference-links -->
## Generated reference

Field reference of the protocols on this page (generated from the definitions):

[`ipv4`](../reference/protocols/ipv4.md) · [`ipv6`](../reference/protocols/ipv6.md) · [`clnp`](../reference/protocols/clnp.md) · [`isis`](../reference/protocols/isis.md) · [`isis_l1_lan_hello`](../reference/protocols/isis_l1_lan_hello.md) · [`isis_l2_lan_hello`](../reference/protocols/isis_l2_lan_hello.md) · [`isis_p2p_hello`](../reference/protocols/isis_p2p_hello.md) · [`isis_l1_lsp`](../reference/protocols/isis_l1_lsp.md) · [`isis_l2_lsp`](../reference/protocols/isis_l2_lsp.md) · [`isis_l1_csnp`](../reference/protocols/isis_l1_csnp.md) · [`isis_l2_csnp`](../reference/protocols/isis_l2_csnp.md) · [`isis_l1_psnp`](../reference/protocols/isis_l1_psnp.md) · [`isis_l2_psnp`](../reference/protocols/isis_l2_psnp.md)
<!-- wpg-docs-gen:end reference-links -->

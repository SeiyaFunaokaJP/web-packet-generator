# Routing protocols

Status: draft

wpg builds and decodes OSPFv2, OSPFv3, BGP-4, RIPv1 and v2, RIPng and EIGRP. Samples are in `templates/protocols/routing/`. The definitions are in `crates/wpg-protocols/src/routing.rs`.

OSPFv2 Opaque LSAs with Segment Routing and the BGP multiprotocol NLRI (IPv6, VPN, EVPN) are on the [OSPF Opaque / SR, BGP MP / VPN / EVPN](routing-ext.md) page.

## Protocols and samples

Sample names are given without the `.wpg.yaml` extension.

| id | Protocol | Layer below | Samples |
|---|---|---|---|
| `ospfv2` + body | OSPFv2 (RFC 2328) | IPv4 protocol 89 | `ospfv2-hello` / `-dbd` / `-lsr` / `-lsu-*` / `-lsack` (opaque LSAs: `ospfv2-lsu-te-lsa`, `-ri-sr`, `-ext-prefix-sr`, `-ext-link-sr`) |
| `ospfv3` + body | OSPFv3 (RFC 5340) | IPv6 next header 89 | `ospfv3-hello` / `-dbd` / `-lsr` / `-lsu-*` / `-lsack` |
| `bgp` + body | BGP-4 | TCP 179 (destination, else source) | `bgp-open` / `-update` / `-keepalive` / `-notification` / `-route-refresh`, `bgp-update-mp-ipv6` / `-vpnv4` / `-evpn` |
| `rip` | RIPv1 / v2 | UDP 520 | `ripv1-request`, `ripv2-response` |
| `ripng` | RIPng | UDP 521 | `ripng-response` |
| `eigrp` | EIGRP (basic TLVs) | IP protocol 88 (IPv4 / IPv6) | `eigrp-hello`, `eigrp-update` |

To try a sample, render it to a capture file:

```sh
wpg render templates/protocols/routing/ospfv2-hello.wpg.yaml -o ospf.pcapng
```

### Stacking the layers

OSPF and BGP are two layers, the common header and the body. An LSU adds an LSA header and an LSA body.

```text
ipv4 / ospfv2 / ospfv2_hello
ipv4 / ospfv2 / ospfv2_lsu / ospfv2_lsa / ospfv2_router_lsa
ipv4 / ospfv2 / ospfv2_lsu / ospfv2_opaque_lsa / ospfv2_ri_lsa   # LS type 9 / 10 / 11
ipv6 / ospfv3 / ospfv3_lsu / ospfv3_lsa / ospfv3_intra_area_prefix_lsa
ipv4 / tcp / bgp / bgp_update
ipv4 / tcp / bgp                 # a KEEPALIVE is the header alone (type 4 is the default)
```

## Auto fields

- OSPF header `type`, `packet_length` and `checksum`. The OSPFv3 checksum includes the IPv6 pseudo header and is exact.
- LSA header `ls_type`, `length` and `ls_checksum`. The Fletcher checksum excludes the LS age, so it is exact for any age.
- Router-LSA `num_links`.
- BGP header `length` and `type`.
- BGP OPEN `opt_params_length`.
- BGP UPDATE `withdrawn_routes_length` and `total_path_attribute_length`, and the Extended Length flag of path attributes longer than 255 octets.
- EIGRP `checksum`.

## Fields you set by hand

- `num_lsas` of `ospfv2_lsu` / `ospfv3_lsu`. The value is normally 1, because an LSU carries one typed LSA.
- `ls_checksum` of the LSA headers listed inside DBD / LSAck.

## Limits and approximations

- **OSPFv2 authentication**: the checksum leaves out the 64-bit authentication field, so it is exact for null and simple-password authentication. With cryptographic authentication (AuType 2), set the checksum to 0 by hand. In the builder, turn on “Allow malformed packets” to override the checksum. The cryptographic authentication trailer after the packet is not modelled.
- **One typed LSA per LSU**: no further LSA can follow a typed LSA body, because there is no repeated-layer construct.
- **LS types that share a body**: OSPFv2 types 3 / 4 and 5 / 7, and OSPFv3 `0x4005` / `0x2007`, have the same body layout, so Auto announces the first type of each pair. For the other type, set `ls_type` by hand. wpg then warns about a next-protocol mismatch, but the packet can be sent.
- **OSPF TOS entries and prefix lists**: OSPFv2 TOS entries and the OSPFv3 prefix lists are not typed. They stay opaque `prefixes` / `address_prefix` octets. The TOS entries are those of a router link with `num_tos` > 0 and the summary / external TOS metrics.
- **BGP routes (NLRI / withdrawn routes)**: lists of `{length, prefix}`. The length is in bits and the prefix has `ceil(length / 8)` octets. A hex string is still accepted as verbatim octets.
- **BGP path attributes**: a TLV with a 16-bit type (flags << 8 | type code). The length is 8 bits, or 16 bits with the Extended Length flag (`0x10`). The flag is set automatically above 255 octets and is kept when you give it in an explicit `type`. `AS_PATH` and `AGGREGATOR` use 4-octet AS numbers (RFC 6793). Extended optional parameters (RFC 9072) are not supported.
- **BGP decoding**: only the first BGP message in a segment is decoded.
- **EIGRP**: route TLVs end in a variable-length destination of `ceil(prefix_length / 8)` octets. The destination is kept as `destination` octets that run to the end of the TLV value, so a multi-destination TLV stays in that one field.

<!-- wpg-docs-gen:begin reference-links -->
## Generated reference

Field reference of the protocols on this page (generated from the definitions):

[`ospfv2`](../reference/protocols/ospfv2.md) · [`ospfv2_lsu`](../reference/protocols/ospfv2_lsu.md) · [`ospfv3`](../reference/protocols/ospfv3.md) · [`ospfv3_lsu`](../reference/protocols/ospfv3_lsu.md) · [`bgp`](../reference/protocols/bgp.md) · [`rip`](../reference/protocols/rip.md) · [`ripng`](../reference/protocols/ripng.md) · [`eigrp`](../reference/protocols/eigrp.md)
<!-- wpg-docs-gen:end reference-links -->

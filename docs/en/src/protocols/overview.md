# P1 protocol notes

Status: draft

These pages answer two questions for each protocol group: can wpg build the packet, and what do you need to know that the field tables do not tell you?

The field tables are in the generated [protocol reference](../reference/protocols.md), one page per protocol. Each page in this chapter ends with links to the reference pages of its protocols.

Each page covers:

- how to stack the protocol on the layer below, and how decoding finds it
- which fields wpg computes (Auto) and which you set by hand (Manual)
- where the result is an approximation, and what cannot be expressed
- the bundled sample templates in `templates/protocols/`

The builder's field editor and `GET /api/protocols` also show a description of each field. The primary source for the limits is the module documentation in `crates/wpg-protocols/src/`. Where this chapter disagrees with the code, the code is right.

| Page | Protocols |
|---|---|
| [L2 control protocols](l2-control.md) | LLDP / CDP / STP / LACP and Marker / EAPOL / PPPoE / PPP (LCP, IPCP) |
| [Encapsulation and tunnels](encap.md) | VXLAN / GRE / NVGRE / MPLS / MPLS-in-UDP / L2TPv2 and v3 / GTP-U / Geneve / IP-in-IP |
| [Routing protocols](routing.md) | OSPFv2 and v3 / BGP-4 / RIPv1 and v2 / RIPng / EIGRP |
| [Redundancy (FHRP)](fhrp.md) | VRRPv2 and v3 / HSRPv1 and v2 / GLBP |
| [Multicast control](multicast.md) | IGMPv1, v2, v3 / MLDv1 and v2 / PIM-SM v2 |
| [Application protocols](app.md) | DHCPv4 and v6 / DNS / NTP / SNMP / Syslog / RADIUS / TFTP |
| [OSI encapsulation (P2)](osi.md) | OSI PDUs over 802.2 LLC `0xfe` / PPP `0x0023`, the NSAP type |
| [CLNP / ES-IS (P2)](clnp.md) | CLNP DT / ER / echo with options and segmentation, ES-IS ESH / ISH / Redirect |
| [IS-IS (P2)](isis.md) | LAN / P2P Hellos, LSPs, CSNP / PSNP, main TLVs and sub-TLVs |
| [SCTP (P2)](sctp.md) | Common header with CRC32c, bundled chunks (DATA, INIT, SACK, HEARTBEAT, ABORT, ASCONF, RE-CONFIG, ...), parameters and error causes |
| [OSPF Opaque / SR, BGP MP / EVPN (P2)](routing-ext.md) | OSPFv2 TE / Router Information / Extended Prefix / Extended Link LSAs with SR SIDs, BGP NLRI for IPv6, VPN-IPv4 / VPN-IPv6 and EVPN |
| [LDP / RSVP-TE / BFD (P2)](mpls-bfd.md) | LDP PDUs, messages and TLVs (FEC, labels, Hello / session parameters), RSVP-TE Path / Resv and other messages with their objects (ERO / RRO, SESSION_ATTRIBUTE, IntServ), BFD control packets with authentication (Micro-BFD included) |
| [SRv6 SRH / SR-MPLS (P2)](srv6.md) | SRv6 Segment Routing Header (segment list, Pad / HMAC TLVs, upper-layer checksums toward the final destination, IPv4 / IPv6 / Ethernet encapsulation), SR-MPLS label stacks (reserved label names, SRGB + index, entropy labels) |
| [PTP / ESMC / CFM / R-APS / 802.3ah OAM (P2)](timing-oam.md) | PTP messages over Ethernet / UDP with their TLVs, SyncE ESMC, Ethernet CFM / Y.1731 (CCM, LB, LT, AIS / LCK, LM / DM / SLM, ...) with ERPS R-APS, 802.3ah OAMPDUs |
| [MACsec / GTPv2-C / Diameter / SIP / RTP (P2)](mobile-voip.md) | MACsec SecTAG (secure data / ICV opaque), GTPv2-C messages and IEs (grouped Bearer Context), Diameter messages and AVPs (vendor-specific, grouped), SIP start line / header lines / body, RTP header and compound RTCP (SR / RR / SDES / BYE / APP) |

## Try the samples

```console
$ wpg template lint templates/protocols/routing/*.wpg.yaml
$ wpg render templates/protocols/routing/ospfv2-hello.wpg.yaml -o /tmp/ospf.pcapng
$ tshark -r /tmp/ospf.pcapng -V
```

Every sample is linted and rendered by `crates/wpg-template/tests/samples.rs`. The P1 golden byte tests are in `crates/wpg-protocols/tests/p1_*.rs`. Run them with `WPG_TSHARK=1` to also check that tshark recognises each protocol and flags nothing as malformed.

## Common patterns

The pages use these terms:

- **Header + body split**: some protocols have a common header whose `type` selects the body layout. Examples are OSPF, BGP, IGMP, PIM and ICMPv6 for MLD. These protocols are stacked as two layers, the header and the body, for example `ospfv2` → `ospfv2_hello`. The header `type` is Auto from the next layer, so you usually only pick the body layer.
- **Re-parse**: one number or port can carry several layouts. Examples are VRRPv2 and v3, HSRPv1 and v2, DHCPv6 relay, SNMP Trap and the TFTP opcodes. Decoding starts with one definition and re-decodes as another, based on a version or type value. When building, pick the definition you want directly.
- **First-nibble demux**: the first 4 bits tell IPv4 (4) from IPv6 (6). wpg uses them for the payload under the bottom MPLS label, for GTP-U and for the packet inside PIM Register.
- **Source-port fallback**: UDP and TCP select the next protocol by the destination port and fall back to the source port. Replies therefore decode too, such as DNS responses or the passive side of BGP.
- **Opaque regions**: parts that cannot be typed are kept as octets. Give them as hex when building. Decoding shows them as octets too.

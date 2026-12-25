# Adding a protocol

A built-in protocol is one definition written with a Rust macro in `crates/wpg-protocols/src/`. The definition compiles to the shared IR, and the IR drives building, parsing, the editor in the web UI and the reference docs. You write no per-protocol code for any of them.

A new protocol needs a definition, Fluent strings, a sample template, a golden pcap and, where possible, a tshark cross-check. To add a protocol without rebuilding wpg, see [User-defined protocols](../protocols/user-defined.md).

## Steps

1. **Define it.** Add the protocol with the macro to the right module in `crates/wpg-protocols/src/` (for example `app.rs` for an application-layer protocol) and register it in the catalog. Give each field a Fluent key with `desc = "key"`. Before you approximate a field, check the [building blocks](#building-blocks) below.
2. **Add Fluent strings.** Add the protocol name and every field's `desc` key to every language's `locales/*/main.ftl` (see [Adding i18n strings](add-i18n.md)).
3. **Add a sample template.** Put one or more `.wpg.yaml` files under `templates/protocols/<group>/`, with ja / en `descriptions` and `protocol:` / `layer:` tags. The tests in `crates/wpg-template/tests/samples.rs` check that every protocol has a sample and that well-formed samples parse back to the same stack.
4. **Regenerate the golden files.** Run `just golden-update` to rebuild `tests/golden/*.hex` and `*.pcap`, then review the diff. Never edit these files by hand.
5. **Cross-check.** If tshark is installed, compare the output with Wireshark: `just tshark` (`WPG_TSHARK=1 cargo test -p wpg-golden-tests -- --ignored`).
6. **Update the notes.** If an approximation remains or the encapsulation is unusual, describe it in both languages under `docs/{ja,en}/src/protocols/`.
7. **Regenerate the reference.** Run `just docs-gen` and commit the result (see [Reference docs](#reference-docs)).
8. **Pass the pre-push checks.** `just ci` runs all four.

   ```sh
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace --no-fail-fast
   cargo check -p wpg-core -p wpg-protocols -p wpg-i18n --target wasm32-unknown-unknown
   ```

## Building blocks

An approximation is a field left as opaque octets or as a Manual value. Before you fall back to one, check whether a building block in this table covers the case.

| Need | Building block | Example |
|---|---|---|
| Element count field | `auto = count(list_field)` (also inside list elements and TLV values; `count(list_field, adjust = -1)` gives the index of the last element) | IGMPv3 `num_group_records`, VRRP `count_ip_addrs`, SRH `last_entry` |
| Checksum that skips a field | `auto = checksum(kind, coverage, exclude = [field])` | OSPFv2 `authentication`, LSA `ls_age` |
| Octet size of a later variable field | `auto = size(field)` (also inside list elements and TLV values) | IS-IS sub-TLV lengths |
| Prefix of `ceil(bits / 8)` octets | `bytes(from = len, adjust = 7, div = 8)` (`Length::FromField { div }`) | IS-IS extended IP / IPv6 reachability |
| List of N variable-size elements | `Length::Count { field }` | IS-IS optional sub-TLV block (S bit) |
| Region ending at a header length field, after variable-size fields | `Length::UntilOffset { field, unit, adjust }` (ends at `field * unit + adjust`) | CLNP / ES-IS options up to the length indicator, SRH TLVs (`hdr_ext_len * 8 + 8`), GTPv2-C IEs (length from octet 5: `adjust = 4`), RTCP (words minus one: `unit = 4, adjust = 4`) |
| Region up to a trailer of N octets | `Length::ToEndExcept { octets }` | MACsec secure data before the ICV |
| Text / list ended by a terminator | `Length::Until { terminator }` (`bytes`: up to the terminator, which is not in the value; `list`: until an element would start with it) | SIP CRLF lines and the empty line, RTCP SDES items ended by a null octet |
| TLV value octets between the type and the length | `TlvDef::head_octets` | SCTP chunk flags |
| TLV items padded to a multiple of N octets, padding outside the length | `TlvDef::align` (`unpadded_last`: the enclosing item pads the last one) | SCTP chunks, parameters and error causes |
| TLV items of one type whose layout depends on the value | `TlvVariant::when_value_starts` / `when_value_len` (variants sharing a type; one without a discriminator is the fallback) | BGP `MP_REACH_NLRI` per AFI / SAFI, OSPF SR SIDs of 3 or 4 octets, EVPN IPv4 / IPv6 IP Prefix routes |
| TLV items with the length before the type | `TlvDef::len_first` (not with `head_octets` / `long_length`) | RSVP objects (length, Class-Num, C-Type) |
| TLV value octets after the length that it does not count | `TlvDef::uncounted_octets` (only with a length without the header) | GTPv2-C IE spare / instance octet |
| TLV list closed by an End item, followed by padding | `Length::UntilTlv { type_value }` (`tlv` fields only) | CFM and 802.3ah OAM TLVs (End TLV 0) |
| A type flag that widens the TLV length | `TlvDef::long_length` (`TlvLongLength { flag, len_bits }`, set automatically when the value is too long) | BGP Extended Length path attributes |
| Pad to a requested PDU size with filler TLVs | `TlvDef::fill` (`TlvFill { variant, until }`) | IS-IS Hello Padding TLVs |
| NUL-terminated string | `cstring` type | TFTP `filename` / `mode` |
| OSI address with length indicator | `nsap` type (length octet is automatic) | CLNP / ES-IS / IS-IS NSAP / NET |
| Demux on the source port too | `Binding::alt_field` | UDP / TCP `src_port` |
| Demux on the first payload bits | `Binding::peek` (`Peek { on, bits, table }`; `skipping(n)` skips `n` bits before reading) | MPLS, GTP-U, OSI (NLPID), IPv6 routing type (`skip = 16`) |
| Routing header that changes the destination of upper-layer checksums | `ProtocolDef::final_destination` (`FinalDestination { list, when }`: element 0 of `list` becomes the pseudo-header destination while `when` is non-zero) | SRv6 SRH |
| Messages that differ only in length | `BindingEntry::with_min_len` | IGMPv3 / MLDv2 queries |
| Same number, different layout | `BindingEntry::reparsing` | VRRPv2/v3, HSRPv1/v2, TFTP |

The specification describes the order in which bindings are evaluated: see "次プロトコルの選択 (demux)" in `docs/spec/02-packet-builder.md` (Japanese).

## Reference docs

The [protocol reference](../reference/protocols.md) is generated from the definitions. Run the generator and commit the result:

```sh
just docs-gen        # cargo run -p wpg-cli -- docs gen
```

- The generator picks up new protocols, fields, bindings and sample templates automatically.
- Field descriptions come from the `desc = "..."` Fluent keys (ja / en).
- Hand-written notes go in `docs/{ja,en}/src/protocols/`. Write the protocol ids in backticks (`` `isis_l1_lsp` ``), and the generator links the note and the reference page to each other.
- The test `generated_docs_are_up_to_date` in `wpg-cli` fails while the committed pages are stale. `just docs-gen --check` reports stale files without writing them.

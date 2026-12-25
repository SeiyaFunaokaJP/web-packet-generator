# ルーティングプロトコル

Status: draft

wpg は OSPFv2、OSPFv3、BGP-4、RIPv1・v2、RIPng、EIGRP のビルドとデコードに対応しています。サンプルは `templates/protocols/routing/` に、定義は `crates/wpg-protocols/src/routing.rs` にあります。

OSPFv2 の Opaque LSA と Segment Routing、BGP のマルチプロトコル NLRI (IPv6、VPN、EVPN) は、[OSPF Opaque / SR、BGP MP / VPN / EVPN](routing-ext.md) のページで説明します。

## 対応プロトコルとサンプル

サンプル名は、拡張子 `.wpg.yaml` を省いて書いています。

| id | プロトコル | 下位レイヤ | サンプル |
|---|---|---|---|
| `ospfv2` + 本体 | OSPFv2 (RFC 2328) | IPv4 protocol 89 | `ospfv2-hello` / `-dbd` / `-lsr` / `-lsu-*` / `-lsack` (Opaque LSA: `ospfv2-lsu-te-lsa`、`-ri-sr`、`-ext-prefix-sr`、`-ext-link-sr`) |
| `ospfv3` + 本体 | OSPFv3 (RFC 5340) | IPv6 next header 89 | `ospfv3-hello` / `-dbd` / `-lsr` / `-lsu-*` / `-lsack` |
| `bgp` + 本体 | BGP-4 | TCP 179 (宛先、なければ送信元) | `bgp-open` / `-update` / `-keepalive` / `-notification` / `-route-refresh`、`bgp-update-mp-ipv6` / `-vpnv4` / `-evpn` |
| `rip` | RIPv1 / v2 | UDP 520 | `ripv1-request`、`ripv2-response` |
| `ripng` | RIPng | UDP 521 | `ripng-response` |
| `eigrp` | EIGRP (基本 TLV) | IP protocol 88 (IPv4 / IPv6) | `eigrp-hello`、`eigrp-update` |

サンプルを試すには、キャプチャファイルに書き出します。

```sh
wpg render templates/protocols/routing/ospfv2-hello.wpg.yaml -o ospf.pcapng
```

### レイヤの積み方

OSPF と BGP は、共通ヘッダと本体の 2 レイヤです。LSU では、さらに LSA ヘッダと LSA 本体を積みます。

```text
ipv4 / ospfv2 / ospfv2_hello
ipv4 / ospfv2 / ospfv2_lsu / ospfv2_lsa / ospfv2_router_lsa
ipv4 / ospfv2 / ospfv2_lsu / ospfv2_opaque_lsa / ospfv2_ri_lsa   # LS タイプ 9 / 10 / 11
ipv6 / ospfv3 / ospfv3_lsu / ospfv3_lsa / ospfv3_intra_area_prefix_lsa
ipv4 / tcp / bgp / bgp_update
ipv4 / tcp / bgp                 # KEEPALIVE はヘッダのみ (type 4 が既定)
```

## Auto になるフィールド

- OSPF ヘッダの `type`、`packet_length`、`checksum`。OSPFv3 のチェックサムは IPv6 疑似ヘッダを含めて計算するので正確です。
- LSA ヘッダの `ls_type`、`length`、`ls_checksum`。Fletcher チェックサムは LS age を除いて計算するので、どの age でも正確です。
- Router-LSA の `num_links`。
- BGP ヘッダの `length` と `type`。
- BGP OPEN の `opt_params_length`。
- BGP UPDATE の `withdrawn_routes_length` と `total_path_attribute_length`、255 オクテットを超えるパス属性の Extended Length フラグ。
- EIGRP の `checksum`。

## 手動で合わせるフィールド

- `ospfv2_lsu.num_lsas` と、`ospfv3_lsu` の `num_lsas`。1 つの LSU に入る型付き LSA は 1 つなので、通常は 1 です。
- DBD / LSAck の中に並ぶ LSA ヘッダの `ls_checksum`。

## 制約と近似

- **OSPFv2 の認証**: チェックサムは 64 ビットの認証フィールドを除いて計算するので、認証なしと平文パスワードでは正確です。暗号認証 (AuType 2) では、チェックサムを手動で 0 にしてください。ビルダーでは「不正なパケットを許可」をオンにすると、チェックサムを上書きできます。パケットの後ろに付く暗号認証のトレーラは表現されません。
- **1 つの LSU に型付き LSA は 1 つ**: 繰り返しレイヤの仕組みがないため、型付きの LSA 本体の後ろに別の LSA は続けられません。
- **本体を共有する LS タイプ**: OSPFv2 のタイプ 3 / 4 と 5 / 7、OSPFv3 の `0x4005` / `0x2007` は、本体の形が同じです。そのため、Auto では各組の前者のタイプになります。後者にするには、`ls_type` を手動で設定します。next-protocol 不一致の警告が出ますが、送出はできます。
- **OSPF の TOS エントリとプレフィックスリスト**: OSPFv2 の TOS エントリと OSPFv3 のプレフィックスリストは型付けされず、不透明な `prefixes` / `address_prefix` のオクテット列です。TOS エントリは、`num_tos` > 0 のルータリンクと、Summary / External の TOS メトリックが該当します。
- **BGP の経路 (NLRI / 取り下げ経路)**: `{length, prefix}` のリストです。長さはビット単位で、プレフィックスは `ceil(長さ / 8)` オクテットです。16 進文字列も、そのままのオクテット列として受け付けます。
- **BGP のパス属性**: 16 ビットの type (flags << 8 | type code) を持つ TLV です。長さは 8 ビットで、Extended Length フラグ (`0x10`) があれば 16 ビットです。このフラグは 255 オクテットを超えると自動で付き、`type` に明示した場合はそのまま保たれます。`AS_PATH` と `AGGREGATOR` は 4 オクテット AS 番号 (RFC 6793) です。拡張オプションパラメータ (RFC 9072) には対応していません。
- **BGP のデコード**: 1 つのセグメントでデコードするのは、先頭の BGP メッセージだけです。
- **EIGRP**: 経路 TLV の末尾は、`ceil(prefix_length / 8)` オクテットの可変長の宛先です。宛先は TLV 値の末尾までを `destination` のオクテット列として保持するので、複数の宛先を持つ TLV もこの 1 フィールドに入ります。

<!-- wpg-docs-gen:begin reference-links -->
## 自動生成リファレンス

このページのプロトコルのフィールドリファレンス (定義から自動生成):

[`ospfv2`](../reference/protocols/ospfv2.md) · [`ospfv3`](../reference/protocols/ospfv3.md) · [`ospfv3_lsu`](../reference/protocols/ospfv3_lsu.md) · [`bgp`](../reference/protocols/bgp.md) · [`rip`](../reference/protocols/rip.md) · [`ripng`](../reference/protocols/ripng.md) · [`eigrp`](../reference/protocols/eigrp.md)
<!-- wpg-docs-gen:end reference-links -->

# L2 制御プロトコル

Status: draft

wpg は LLDP、CDP、STP、LACP・Marker、EAPOL、PPPoE、PPP (LCP、IPCP) のビルドとデコードに対応しています。サンプルは `templates/protocols/l2/` に、定義は `crates/wpg-protocols/src/l2control.rs` にあります。

## 対応プロトコルとサンプル

| id | プロトコル | 下位レイヤ | サンプル |
|---|---|---|---|
| `lldp` | LLDP (IEEE 802.1AB) | `ethernet2` EtherType `0x88cc` | `lldp.wpg.yaml` |
| `cdp` | CDP | `dot3` → `llc` → `snap` (OUI `0x00000c`、PID `0x2000`) | `cdp.wpg.yaml` |
| `stp` | STP / RSTP / MSTP BPDU | `dot3` → `llc` (DSAP/SSAP `0x42`) | `stp.wpg.yaml` |
| `lacp` | LACPDU (Slow Protocols subtype 1) | `ethernet2` EtherType `0x8809` | `lacp.wpg.yaml` |
| `marker` | Marker / Marker Response (subtype 2) | `ethernet2` EtherType `0x8809` | `marker.wpg.yaml` |
| `eapol` | EAPOL (IEEE 802.1X) | `ethernet2` EtherType `0x888e` | `eapol.wpg.yaml` |
| `pppoe_discovery` | PPPoE Discovery (PADI 〜 PADT) | `ethernet2` EtherType `0x8863` | `pppoe-discovery.wpg.yaml` |
| `pppoe_session` | PPPoE Session | `ethernet2` EtherType `0x8864` | `pppoe-ppp-lcp.wpg.yaml` |
| `ppp` / `ppp_lcp` / `ppp_ipcp` | PPP (LCP / IPCP) | `pppoe_session` | `pppoe-ppp-lcp.wpg.yaml`、`pppoe-ppp-ipcp.wpg.yaml` |

サンプルを試すには、キャプチャファイルに書き出します。

```sh
wpg render templates/protocols/l2/lldp.wpg.yaml -o lldp.pcapng
```

## Auto になるフィールド

- `cdp.checksum`: RFC 1071 のインターネットチェックサム。
- `eapol.length`、`pppoe_discovery.length`、`ppp_lcp.length` / `ppp_ipcp.length`: 後続部分の長さ。
- `ppp.protocol`: 次のレイヤ (LCP、IPCP、IPv4、IPv6 など) から決まります。
- CDP / PPPoE / LCP / IPCP の TLV とオプションの長さ欄。

## 制約と近似

- **LLDP の TLV 長は Auto になりません。** TLV の値を変えたら、`length` も合わせてください。末尾の End TLV (type 0) も明示的に置きます。理由は、LLDP の TLV ヘッダが 7 ビットの type と 9 ビットの length で、エンジンの TLV 型がオクテット単位の幅しか扱えないためです。そのため `tlvs` は `{ type: uint(7), length: uint(9), value }` のリストで、`length` は Manual です。
- **CDP のチェックサム**: wpg は標準のインターネットチェックサムを計算します。Cisco の実装は、PDU 長が奇数のとき末尾のオクテットを符号拡張します。そのため、**奇数長の PDU では実機と値が一致しません。** TLV の合計を偶数長に揃えるか、チェックサムを手動で設定してください。
- **STP**: IEEE 802.1D の Configuration BPDU (35 オクテット) は正確に型付けされています。RSTP / MSTP の拡張部は不透明な `trailer` です。Version 1 Length、Version 3 Length、MSTI 構成レコードが該当します。
  - RST BPDU では、`protocol_version` と `bpdu_type` を設定し、`trailer` に Version 1 Length (`00`) を入れます。
  - MST BPDU では、残りの MST 部も `trailer` に Hex で指定します。
- **STP の ID とタイマ**: ブリッジ ID とルート ID は、2 オクテットの priority (system-id 拡張を含む) と 6 オクテットの MAC に分かれています。タイマは 1/256 秒単位なので、20 秒の `max_age` は `0x1400` です。
- **EAPOL**: 本体は不透明な `body` です。type 0 の場合、本体は EAP パケットです。

<!-- wpg-docs-gen:begin reference-links -->
## 自動生成リファレンス

このページのプロトコルのフィールドリファレンス (定義から自動生成):

[`ethernet2`](../reference/protocols/ethernet2.md) · [`dot3`](../reference/protocols/dot3.md) · [`llc`](../reference/protocols/llc.md) · [`snap`](../reference/protocols/snap.md) · [`lldp`](../reference/protocols/lldp.md) · [`cdp`](../reference/protocols/cdp.md) · [`stp`](../reference/protocols/stp.md) · [`lacp`](../reference/protocols/lacp.md) · [`marker`](../reference/protocols/marker.md) · [`eapol`](../reference/protocols/eapol.md) · [`pppoe_discovery`](../reference/protocols/pppoe_discovery.md) · [`pppoe_session`](../reference/protocols/pppoe_session.md) · [`ppp`](../reference/protocols/ppp.md) · [`ppp_lcp`](../reference/protocols/ppp_lcp.md) · [`ppp_ipcp`](../reference/protocols/ppp_ipcp.md)
<!-- wpg-docs-gen:end reference-links -->

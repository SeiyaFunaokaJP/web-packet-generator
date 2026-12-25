# OSI カプセル化 (P2)

Status: draft

CLNP、ES-IS、IS-IS は、同じ OSI ネットワーク層のカプセル化と NSAP アドレス型を使います。サンプル: `templates/protocols/l2/dot3-llc-osi.wpg.yaml`。ソース: `crates/wpg-protocols/src/osi.rs`。

## レイヤの積み方

| 下位レイヤ | 選択子 | 上位レイヤ |
|---|---|---|
| `llc` | DSAP / SSAP `0xfe` | PDU 先頭の NLPID オクテットで判別 |
| `ppp` | protocol `0x0023` (RFC 1377) | 同上 |

`llc` または `ppp` の上に、`osi` か専用 PDU (`clnp`、`esis_ish`、`isis_l1_lan_hello` など) を積みます。LLC の DSAP / SSAP は `0xfe`、PPP の `protocol` は `0x0023` に自動で設定されます。

`llc` の下の 802.3 レイヤには、サンプルと同じく `length: auto` を書いてください。書かなくても長さは自動計算されますが、`wpg template lint` が「`length` は手動になる」という警告を出します。

## キャプチャのデコード

OSI の PDU の前には、次のプロトコルを示す番号がありません。PDU の先頭オクテット NLPID (ISO/IEC TR 9577) が PDU の種類を表すので、`llc` と `ppp` はこのオクテットを見て次のレイヤを決めます。

| NLPID | デコード結果 |
|---|---|
| `0x81` | CLNP ([CLNP / ES-IS](clnp.md) を参照) |
| `0x82` | ES-IS ([CLNP / ES-IS](clnp.md) を参照) |
| `0x83` | IS-IS ([IS-IS](isis.md) を参照) |
| その他の値 (ISO 8473 の非活性サブセット `0x00` など) | 汎用 PDU の `osi` (NLPID と、残りの不透明なオクテット列) |

専用の定義に対して短すぎる PDU も `osi` としてデコードされます。

## NSAP アドレスの書き方

- `49.0001.1921.6800.1001.00` のように 16 進で書きます。`.` と空白は無視され、`0x` 接頭辞も使えます。
- `nsap` 型の値はアドレス本体 (1〜20 オクテット) だけです。ワイヤ上でアドレスの前に付く 1 オクテットの長さは、ビルド時に自動で書かれ、解析時に読み取られます。
- Web UI のフィールドエディタは、アドレスを AFI / エリア / System ID (6 オクテット) / NSEL に分けて表示します。8 オクテット未満のアドレスは分けません。
- `range` ジェネレータは System ID を増やします (例: `49.0001.1921.6800.1001.00-49.0001.1921.6800.1004.00`)。

## 制約

- `osi` の NLPID は自動ではありません。値を指定してください。
- NLPID が `0x81` / `0x82` / `0x83` の汎用 `osi` レイヤは、十分な長さがあれば CLNP / ES-IS / IS-IS として読み戻されます。

<!-- wpg-docs-gen:begin reference-links -->
## 自動生成リファレンス

このページのプロトコルのフィールドリファレンス (定義から自動生成):

[`llc`](../reference/protocols/llc.md) · [`ppp`](../reference/protocols/ppp.md) · [`osi`](../reference/protocols/osi.md) · [`clnp`](../reference/protocols/clnp.md) · [`esis_ish`](../reference/protocols/esis_ish.md) · [`isis_l1_lan_hello`](../reference/protocols/isis_l1_lan_hello.md)
<!-- wpg-docs-gen:end reference-links -->

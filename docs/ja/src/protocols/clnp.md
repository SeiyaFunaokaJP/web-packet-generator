# CLNP / ES-IS (P2)

Status: draft

CLNP (ISO 8473-1) と ES-IS (ISO 9542) の PDU を組み立てます。どちらも [OSI カプセル化](osi.md) の上に直接載ります。サンプル: `templates/protocols/l3/clnp-*.wpg.yaml` と `templates/protocols/routing/esis-*.wpg.yaml`。ソース: `crates/wpg-protocols/src/clnp.rs`。

## PDU の選択とレイヤの積み方

| id | PDU | サンプル |
|---|---|---|
| `clnp` | CLNP の全 PDU 種別: DT (`0x1c`)、MD (`0x1d`)、ER (`0x01`)、ERQ / ERP (`0x1e` / `0x1f`) | `clnp-dt` (セグメンテーション部)、`clnp-er` (破棄理由)、`clnp-erq` (優先度、ソースルーティング) |
| `esis_esh` | ES-IS エンドシステム Hello (2) | `esis-esh` |
| `esis_ish` | ES-IS 中間システム Hello (4) | `esis-ish` (ES 設定タイマ) |
| `esis_rd` | ES-IS リダイレクト (6) | `esis-rd` |
| `esis` | 任意の ES-IS PDU: 固定部 + 不透明なオクテット列 | `esis-generic` |

```text
dot3 / llc / clnp / payload        # トランスポート PDU を運ぶ DT
dot3 / llc / clnp / raw            # 破棄した PDU のヘッダを運ぶ ER
dot3 / llc / esis_esh              # 宛先 09:00:2b:00:00:05 (AllIntermediateSystems)
dot3 / llc / esis_ish              # 宛先 09:00:2b:00:00:04 (AllEndSystems)
ppp / clnp / payload               # PPP protocol 0x0023
```

- LLC の DSAP / SSAP (`0xfe`) と PPP の protocol (`0x0023`) は自動で設定されます。
- `clnp` レイヤはヘッダだけです。データは次のレイヤ (通常は `payload` か `raw`) に置きます。DT ではトランスポート PDU、ER では破棄した PDU のヘッダ、ERQ / ERP ではエコーする PDU です。

## キャプチャのデコード

- NLPID `0x81` では `clnp` が選ばれます。
- NLPID `0x82` では汎用の `esis` が選ばれ、`pdu_type` に応じて `esis_esh`、`esis_ish`、`esis_rd` として読み直されます。未知の種別は `esis` のままです。
- 固定部より短い PDU は汎用の `osi` としてデコードされます。固定部は CLNP が 11 オクテット、ES-IS が 9 オクテットです。

## 自動計算フィールド

| フィールド | 規則 |
|---|---|
| `length_indicator` | ヘッダ長 (オクテット)。CLNP はオプションの終わりまで、ES-IS は PDU 全体 |
| `segment_length` (CLNP) | PDU 全体 (ヘッダ + データ) の長さ |
| `checksum` | ヘッダ (CLNP) または PDU 全体 (ES-IS) の ISO 8473 Fletcher チェックサム。手動の `0` は「チェックサム不使用」を表します。`0` はそのまま送出され、自動計算値との不一致として報告されます (計算値が 0 になることはありません) |
| `sp` (CLNP) | `segmentation` に要素があれば 1、なければ 0 |
| `number_of_source_addresses` (ESH) | `source_addresses` の数 |
| `bsnpa_length` (RD) | `bsnpa` のサイズ |

CLNP のセグメンテーション部は、要素が最大 1 個のリストです。`total_length` (セグメント化前の PDU 長) は計算されません。

```yaml
- protocol: clnp
  fields:
    segmentation:
      - { data_unit_identifier: 1, segment_offset: 0, total_length: 69 }
```

## オプション

オプションはアドレスとセグメンテーション部の後ろに並び、それぞれ `{コード, 長さ, 値}` の形です。オプションは `length_indicator` が示すヘッダの終わりで終わるので、アドレスが可変長でも、ヘッダより後ろは次のレイヤになります。

| コード | 名前 (`name`) | 値のフィールド | 対象 |
|---|---|---|---|
| `0xc5` | `security` | `value` (オクテット列) | CLNP、ES-IS |
| `0xc3` | `qos_maintenance` | `value` (オクテット列) | CLNP、ES-IS |
| `0xcd` | `priority` | `value` | CLNP、ES-IS |
| `0xc8` / `0xcb` | `source_routing` / `recording_of_route` | `route_type` (`partial` / `complete`)、`next_address`、`addresses`: `{address}` のリスト | CLNP |
| `0xcc` | `padding` | `data` | CLNP |
| `0xc1` | `reason_for_discard` | `reason` (`destination_unknown`、`lifetime_expired_in_transit` など)、`pointer` | CLNP (ER) |
| `0xe1` / `0xe2` | `address_mask` / `snpa_mask` | `mask` | ES-IS |
| `0xc6` | `es_configuration_timer` | `seconds` | ES-IS (ISH) |

その他のオプションは `{ type: N, data: "..." }` として保持されます。

## 制約

- セグメンテーション部の `total_length` は計算しません。大きな PDU を複数フレームに分割する機能も、再構成する機能もありません。
- セキュリティと QoS 維持の値はオクテット列です。グローバル一意、送信元アドレス固有などの形式ごとには分解しません。
- リダイレクトのサブネットワークアドレス (`bsnpa`) はオクテット列です。MAC アドレスなら 6 オクテットで、`"02 00 00 00 00 02"` のように書きます。
- `net` を空 (`""`) にすると、エンドシステムへのリダイレクトになります。

<!-- wpg-docs-gen:begin reference-links -->
## 自動生成リファレンス

このページのプロトコルのフィールドリファレンス (定義から自動生成):

[`osi`](../reference/protocols/osi.md) · [`clnp`](../reference/protocols/clnp.md) · [`esis`](../reference/protocols/esis.md) · [`esis_esh`](../reference/protocols/esis_esh.md) · [`esis_ish`](../reference/protocols/esis_ish.md) · [`esis_rd`](../reference/protocols/esis_rd.md) · [`payload`](../reference/protocols/payload.md) · [`raw`](../reference/protocols/raw.md)
<!-- wpg-docs-gen:end reference-links -->

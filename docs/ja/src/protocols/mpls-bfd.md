# LDP / RSVP-TE / BFD (P2)

Status: draft

LDP (RFC 5036)、RSVP-TE (RFC 2205 / RFC 3209)、BFD (RFC 5880 / 5881 / 5883、Micro-BFD は RFC 7130) のパケットを組み立てます。サンプル: `templates/protocols/mpls/` と `templates/protocols/oam/`。ソース: `crates/wpg-protocols/src/{ldp,rsvp,bfd}.rs`。

## レイヤの積み方

```text
ethernet2 / ipv4 / udp / ldp       # UDP 646: Hello (基本ディスカバリは 224.0.0.2、拡張はユニキャスト)
ethernet2 / ipv4 / tcp / ldp       # TCP 646: セッション (Initialization 以降)
ethernet2 / ipv4 / rsvp            # IPv4 protocol 46 (自動)
ethernet2 / ipv6 / rsvp            # IPv6 next header 46 (自動)
ethernet2 / ipv4 / udp / bfd       # UDP 3784 (シングルホップ)、4784 (マルチホップ)、6784 (Micro-BFD)
```

- IPv6 上の LDP (RFC 7552) は `ipv6 / udp|tcp / ldp` で組めます。
- UDP / TCP の宛先ポートは自動では設定されません。646、3784 などを指定してください。キャプチャの解析では、送信元ポートでも判別されます。
- BFD のエコーポート 3785 はデコードしません。エコーパケットの中身は送信側にしか意味がないためです。

| サンプル | 内容 |
|---|---|
| `ldp-hello` | 224.0.0.2 へのリンク Hello (GTSM ビット、IPv4 トランスポートアドレス) |
| `ldp-targeted-hello` | 拡張ディスカバリの Targeted Hello (T / R ビット、構成シーケンス番号) |
| `ldp-initialization` | 1 PDU に Initialization (Common Session Parameters) と KeepAlive |
| `ldp-label-mapping` | Address と Label Mapping 2 つ (プレフィックス FEC、汎用ラベル。暗黙 NULL 3 を含む) |
| `ldp-label-withdraw` | ワイルドカード FEC の Label Withdraw と Notification (Shutdown) |
| `rsvp-te-path` | Router Alert 付き Path (厳密 / 緩い ERO、SESSION_ATTRIBUTE、SENDER_TSPEC、RRO) |
| `rsvp-te-resv` | SE スタイルの Resv (FLOWSPEC、FILTER_SPEC、LABEL、ラベル付き RRO) |
| `rsvp-path-err` | ERROR_SPEC (Routing Problem) 付き PathErr |
| `rsvp-path-tear` | PathTear |
| `rsvp-hello` | HELLO REQUEST 付き Hello |
| `bfd-single-hop` | 状態 Up、300 ms 間隔の制御パケット (10 個、4 pps) |
| `bfd-auth` | Meticulous Keyed SHA1 認証付きの Poll |
| `bfd-multihop-ipv6` | IPv6 上のマルチホップ (UDP 4784、状態 Init) |
| `micro-bfd` | LAG メンバーリンクの Micro-BFD (UDP 6784、宛先 MAC `01:00:5e:90:00:01`) |

## LDP: 1 レイヤ = 1 PDU

`ldp` レイヤは、PDU ヘッダ (`version`、`pdu_length`、`lsr_id`、`label_space`) と PDU 内の全メッセージ (`messages`) を持ちます。メッセージは PDU 長で終わるので、同じ TCP セグメントに続く 2 つ目の PDU は次のレイヤ (`raw`) になります。

メッセージと TLV は同じ形の項目で、16 ビットの型、値だけを数える 16 ビットの長さ、値から成ります。型の上位ビットは U ビットで、TLV では F ビットも含みます。どのメッセージも `message_id` で始まり、`tlvs` が続きます。

```yaml
- protocol: ldp
  fields:
    lsr_id: 192.0.2.1
    messages:
      - label_mapping:
          message_id: 11
          tlvs:
            - fec:
                elements: [{ prefix_length: 24, prefix: "c6 33 64" }]
            - generic_label: { label: 299776 }
      - label_withdraw:
          message_id: 12
          tlvs:
            - fec_wildcard
```

| 型 | メッセージ (`name`) | 型 | TLV (`name`) と値フィールド |
|---|---|---|---|
| 0x0001 | `notification` | 0x0100 | `fec` (`elements`: `{element_type (2), address_family, prefix_length, prefix}`)、`fec_wildcard` (要素型 1) |
| 0x0100 | `hello` | 0x0101 | `address_list` (IPv4) / `address_list_ipv6` (`address_family`、`addresses`) |
| 0x0200 | `initialization` | 0x0103 / 0x0104 | `hop_count`、`path_vector` (`lsr_ids`) |
| 0x0201 | `keepalive` | 0x0200 | `generic_label` (`label`: 20 ビット) |
| 0x0300 / 0x0301 | `address` / `address_withdraw` | 0x0300 | `status` (`e`、`f`、`status_code`、`message_id`、`message_type`) |
| 0x0400 | `label_mapping` | 0x0400 | `common_hello_parameters` (`hold_time`、`t`、`r`、`g` (GTSM、RFC 6720)) |
| 0x0401 | `label_request` | 0x0401 / 0x0403 | `ipv4_transport_address` / `ipv6_transport_address` |
| 0x0402 | `label_withdraw` | 0x0402 | `configuration_sequence_number` |
| 0x0403 | `label_release` | 0x0500 | `common_session_parameters` (`protocol_version`、`keepalive_time`、`a`、`d`、`pv_lim`、`max_pdu_length`、`receiver_lsr_id`、`receiver_label_space`) |
| 0x0404 | `label_abort_request` | 0x0600 | `label_request_message_id` |

FEC TLV は、値の先頭オクテット (要素型) で `fec_wildcard` か `fec` に分かれます。Address List は、先頭 2 オクテット (アドレスファミリ) で IPv4 か IPv6 に分かれます。ATM / Frame Relay のラベルやセッションパラメータ、ベンダー TLV など、その他の型は `{ type: N, data: "..." }` として保持されます。

## RSVP-TE: オブジェクトは「長さ → 型」

`rsvp` レイヤは、共通ヘッダ (`version`、`flags`、`msg_type`、`checksum`、`send_ttl`、`length`) とメッセージ内の全オブジェクト (`objects`) を持ちます。オブジェクトは、4 オクテットのヘッダを含む 16 ビットの長さで始まります。続く Class-Num と C-Type は、合わせて 1 つの 16 ビットの型 (`class_num << 8 | c_type`) として扱います。項目名はクラスと C-Type から付けています。

| 型 | 名前 (`name`) | 型 | 名前 (`name`) |
|---|---|---|---|
| 0x0101 / 0x0102 | `session_ipv4` / `session_ipv6` | 0x0b01 | `sender_template_ipv4` |
| 0x0107 / 0x0108 | `session_lsp_tunnel_ipv4` / `_ipv6` | 0x0b07 / 0x0b08 | `sender_template_lsp_tunnel_ipv4` / `_ipv6` |
| 0x0301 / 0x0302 | `rsvp_hop_ipv4` / `rsvp_hop_ipv6` | 0x0c02 | `sender_tspec` (IntServ) |
| 0x0501 | `time_values` | 0x0f01 | `resv_confirm_ipv4` |
| 0x0601 / 0x0602 | `error_spec_ipv4` / `error_spec_ipv6` | 0x1001 | `label` |
| 0x0701 | `scope_ipv4` | 0x1301 | `label_request` (`l3pid`) |
| 0x0801 | `style` (`sharing`、`sender_selection`。既定 SE) | 0x1401 / 0x1501 | `explicit_route` / `record_route` (`subobjects`) |
| 0x0902 | `flowspec` (IntServ、制御負荷) | 0x1601 / 0x1602 | `hello_request` / `hello_ack` |
| 0x0a01 | `filter_spec_ipv4` | 0x1701 / 0x1801 / 0x1802 | `message_id` / `message_id_ack` / `message_id_nack` (RFC 2961) |
| 0x0a07 / 0x0a08 | `filter_spec_lsp_tunnel_ipv4` / `_ipv6` | 0xcf07 / 0xcf01 | `session_attribute` / `session_attribute_ra` (リソースアフィニティ付き) |

- EXPLICIT_ROUTE のサブオブジェクト: `ipv4_prefix`、`ipv6_prefix`、`unnumbered_interface`、`as_number`。名前の末尾が `_loose` のものは L ビット付き (ルーズホップ) です。
- RECORD_ROUTE のサブオブジェクト: `ipv4_address`、`ipv6_address`、`label`、`unnumbered_interface`。それぞれ `flags` を持ちます。
- ADSPEC、POLICY_DATA、INTEGRITY などその他のオブジェクトは、値をオクテット列のまま保持します。
- SENDER_TSPEC / FLOWSPEC のトークンバケット (`token_bucket_rate`、`token_bucket_size`、`peak_data_rate`): IEEE 754 単精度浮動小数点数のビットパターンを 32 ビット整数で書きます。1,000,000 オクテット/秒は `0x49742400`、無限大は `0x7f800000` です。既定値は 125,000 オクテット/秒 (1 Mbit/s) です。
- Path、PathTear、ResvConf は通常、IP の Router Alert オプション付きで送ります。`ipv4` に `options: [router_alert: 0]` を書きます。

## BFD

`bfd` レイヤは、必須セクションと省略可能な認証セクション (`authentication`) を持ちます。フラグは `p`、`f`、`c`、`a`、`d`、`m` の 1 ビットフィールドです。

| 認証の型 | フィールド |
|---|---|
| `simple_password` | `key_id`、`password` |
| `keyed_md5` / `meticulous_keyed_md5` | `key_id`、`sequence_number`、`digest` (16 オクテット) |
| `keyed_sha1` / `meticulous_keyed_sha1` | `key_id`、`sequence_number`、`hash` (20 オクテット) |

```yaml
- protocol: bfd
  fields:
    state: up
    my_discriminator: 0x101
    your_discriminator: 0x201
    desired_min_tx_interval: 300000 # マイクロ秒
    required_min_rx_interval: 300000
    authentication:
      - simple_password: { key_id: 1, password: '"secret"' }
```

## 自動計算フィールド

| フィールド | 規則 |
|---|---|
| `ldp.pdu_length` | バージョンと PDU 長を除く PDU の長さ |
| LDP のメッセージ / TLV の長さ | 値の長さ (型と長さを除く) |
| `rsvp.checksum` | フィールドを 0 としたメッセージ全体のインターネットチェックサム |
| `rsvp.length`、オブジェクト / サブオブジェクトの長さ | ヘッダを含む長さ |
| SESSION_ATTRIBUTE の `name_length` と `padding` | 名前のオクテット数、4 オクテット境界までのゼロ詰め (長さに含む) |
| `bfd.length` | 認証セクションを含む制御パケットの長さ |
| `bfd.a` | 認証セクションがあれば 1 |

## 制約

- プロトコルの状態は持ちません。LDP のセッション確立、RSVP のリフレッシュ、BFD の状態遷移とタイマーは行いません。値は書いたとおりに送られます。変化させるにはジェネレータを使います。
- BFD の MD5 ダイジェストと SHA1 ハッシュ、RSVP の INTEGRITY オブジェクトは手動です。鍵からの計算はしません。
- `ldp` の 1 レイヤは 1 PDU です。同じセグメントに続く PDU は `raw` としてデコードされます。
- RSVP は GMPLS のオブジェクト (RFC 3473)、ADSPEC、POLICY_DATA を型付けしません。RSVP over UDP (RFC 2205 付録 C) は対象外です。
- IntServ のパラメータは、1 つ目 (トークンバケット) だけを型付けします。保証サービスの Rate や Slack Term など、以降のパラメータは `parameters` のオクテット列です。

<!-- wpg-docs-gen:begin reference-links -->
## 自動生成リファレンス

このページのプロトコルのフィールドリファレンス (定義から自動生成):

[`ipv4`](../reference/protocols/ipv4.md) · [`ldp`](../reference/protocols/ldp.md) · [`rsvp`](../reference/protocols/rsvp.md) · [`bfd`](../reference/protocols/bfd.md) · [`raw`](../reference/protocols/raw.md)
<!-- wpg-docs-gen:end reference-links -->

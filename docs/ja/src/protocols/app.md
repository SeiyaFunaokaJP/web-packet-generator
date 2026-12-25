# アプリケーションプロトコル

Status: draft

wpg は DHCPv4、DHCPv6、DNS、NTP、SNMP、Syslog、RADIUS、TFTP のビルドとデコードに対応しています。サンプルは `templates/protocols/app/` に、定義は `crates/wpg-protocols/src/app.rs` にあります。

## 対応プロトコルとサンプル

このページのプロトコルは、すべて UDP のポートで選ばれます。まず宛先ポートで、該当がなければ送信元ポートで選びます。そのため、DNS、SNMP、RADIUS の応答のように、既知のポートから一時ポートへ返る応答もデコードできます。

サンプル名は、拡張子 `.wpg.yaml` を省いて書いています。

| id | プロトコル | UDP ポート | サンプル |
|---|---|---|---|
| `dhcpv4` | DHCPv4 (リレーエージェント情報を含む) | 67 / 68 | `dhcpv4-discover`、`dhcpv4-relay` |
| `dhcpv6` / `dhcpv6_relay` | DHCPv6 / Relay-Forward・Relay-Reply | 546 / 547 | `dhcpv6-solicit`、`dhcpv6-relay-forward` |
| `dns` | DNS | 53 | `dns-query`、`dns-response` |
| `ntp` | NTP (RFC 5905 の時刻パケット) | 123 | `ntp-client` |
| `snmp` + `snmp_pdu` / `snmp_trap` | SNMP v1 / v2c | 161 / 162 | `snmp-get-request`、`snmp-trap-v1` |
| `syslog` | Syslog | 514 | `syslog` |
| `radius` | RADIUS | 1812 / 1813 | `radius-access-request` |
| `tftp` + `tftp_data` / `tftp_ack` / `tftp_error` / `tftp_oack` | TFTP | 69 | `tftp-rrq` / `-data` / `-ack` / `-error` / `-oack` |

サンプルを試すには、キャプチャファイルに書き出します。

```sh
wpg render templates/protocols/app/dns-query.wpg.yaml -o dns.pcapng
```

パケットを作るのではなく実機とやり取りする場合は、内蔵の [SNMP ツール](../operations/snmp.md) と [DHCP サーバー](../operations/dhcp.md) を使います。

## Auto になるフィールド

- `radius.length`。
- SNMP の `msg_length` / `pdu_length` (BER 短形式)。
- DHCPv4 / DHCPv6 のオプションと RADIUS の属性の長さ欄。

## 手動で合わせるフィールド

- **DNS** の `qdcount` / `ancount` / `nscount` / `arcount`。セクションは不透明なので、件数はセクションの内容に合わせて設定します。
- **SNMP** の `community_length`。コミュニティ文字列を変えたら、合わせて更新します。
- **RADIUS** の `authenticator` (Response Authenticator) と Message-Authenticator 属性。どちらも共有シークレットを使う MD5 / HMAC-MD5 で、wpg には鍵付きダイジェストの Auto ルールがありません。Access-Request の Request Authenticator は乱数なので、任意の 16 オクテットで構いません。

## 制約と近似

- **DNS**: 型付けされているのは 12 オクテットのヘッダだけです。質問、回答、権威、追加の各セクションは 1 つの不透明な `sections` 領域で、名前圧縮のポインタもオクテット列として書きます。既定値は `example.com` の A/IN の質問です。理由は、名前が長さ付きラベルの列と終端の 0 オクテットで表され、各セクションの大きさがヘッダの件数で決まるためです。エンジンのリスト型には、終端で止まる仕組みも、件数で長さを決める仕組みもありません。
- **SNMP**: BER でエンコードした ASN.1 を、エンコード済みの tag / length / value を並べた固定レイアウトとして表現しています。
  - 対応するのは BER の **短形式の長さ** だけで、内容が 128 オクテット未満の場合です。長形式 (`0x81 nn`、`0x82 nn nn`) は扱えません。
  - 構造化タグの入れ子は固定の深さです (varbind リスト → varbind → 値)。
  - PDU の種別は PDU の中でしか分かりません。そのため、`snmp` の次は既定で `snmp_pdu` になり、v1 Trap のタグ (`0xa4`) なら `snmp_trap` として読み直します。
- **DHCPv6**: Relay-Forward と Relay-Reply (msg-type 12 / 13) は、クライアントやサーバーのメッセージと固定部の形が違います。そのため、デコードは `dhcpv6` で始め、`dhcpv6_relay` として読み直します。Relay Message オプションの中のメッセージは、1 段だけ型付けされます。
- **TFTP**: RRQ / WRQ のファイル名、モード、オプションと、エラーメッセージは、NUL 終端の文字列として型付けされています。DATA、ACK、ERROR、OACK は、opcode に応じて `tftp_data` などの本体定義で読み直します。転送そのものは一時ポート (TID) 同士で行われるため、ポート 69 以外のパケットは UDP の後ろが `raw` としてデコードされます。
- **NTP**: 制御メッセージ (mode 6) とプライベートメッセージ (mode 7) はレイアウトが別なので、対象外です。拡張フィールドと MAC は不透明な `extensions` です。
- **Syslog**: 自由テキストで、1 つの不透明な `message` です。RFC 5424 か RFC 3164 の形式で、文字列をそのまま指定します。

<!-- wpg-docs-gen:begin reference-links -->
## 自動生成リファレンス

このページのプロトコルのフィールドリファレンス (定義から自動生成):

[`dhcpv4`](../reference/protocols/dhcpv4.md) · [`dhcpv6`](../reference/protocols/dhcpv6.md) · [`dhcpv6_relay`](../reference/protocols/dhcpv6_relay.md) · [`dns`](../reference/protocols/dns.md) · [`ntp`](../reference/protocols/ntp.md) · [`snmp`](../reference/protocols/snmp.md) · [`snmp_pdu`](../reference/protocols/snmp_pdu.md) · [`snmp_trap`](../reference/protocols/snmp_trap.md) · [`syslog`](../reference/protocols/syslog.md) · [`radius`](../reference/protocols/radius.md) · [`tftp`](../reference/protocols/tftp.md) · [`tftp_data`](../reference/protocols/tftp_data.md) · [`tftp_ack`](../reference/protocols/tftp_ack.md) · [`tftp_error`](../reference/protocols/tftp_error.md) · [`tftp_oack`](../reference/protocols/tftp_oack.md) · [`raw`](../reference/protocols/raw.md)
<!-- wpg-docs-gen:end reference-links -->

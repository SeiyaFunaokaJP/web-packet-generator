# マルチキャスト制御プロトコル

Status: draft

wpg は IGMPv1・v2・v3、MLDv1・v2、PIM-SM v2 のビルドとデコードに対応しています。サンプルは `templates/protocols/mcast/` に、定義は `crates/wpg-protocols/src/mcast.rs` にあります。

## 対応プロトコルとサンプル

| id | プロトコル | 下位レイヤ | サンプル |
|---|---|---|---|
| `igmp` + `igmpv2` | IGMPv1 / v2 (クエリ、レポート、Leave) | IPv4 protocol 2 | `igmpv2-query.wpg.yaml` |
| `igmp` + `igmpv3_query` | IGMPv3 クエリ | IPv4 protocol 2、type `0x11` で残り 8 オクテット以上 | `igmpv3-query.wpg.yaml` |
| `igmp` + `igmpv3_report` | IGMPv3 レポート | IPv4 protocol 2、type `0x22` | `igmpv3-report.wpg.yaml` |
| `icmpv6` + `mld` | MLDv1 (クエリ、レポート、Done) | ICMPv6 type 130 / 131 / 132 | `mldv1-query.wpg.yaml` |
| `icmpv6` + `mldv2_query` | MLDv2 クエリ | ICMPv6 type 130 で残り 24 オクテット以上 | `mldv2-query.wpg.yaml` |
| `icmpv6` + `mldv2_report` | MLDv2 レポート | ICMPv6 type 143 | `mldv2-report.wpg.yaml` |
| `pim` + `pim_hello` / `pim_join_prune` | PIM-SM v2 | IPv4 protocol 103 | `pim-hello.wpg.yaml`、`pim-join-prune.wpg.yaml` |
| `pim_register` | PIM Register (単独定義) | ビルド時に選択 (デコードは `pim`) | `pim-register.wpg.yaml` |

サンプルを試すには、キャプチャファイルに書き出します。

```sh
wpg render templates/protocols/mcast/igmpv3-report.wpg.yaml -o igmp.pcapng
```

### レイヤの積み方

IGMP と PIM は、ICMPv6 と同じく 2 レイヤです。`type` とチェックサムを持つ共通ヘッダと、本体に分かれます。ヘッダの `type` は本体から Auto で決まります。MLD の本体は `icmpv6` の上に積みます。

```text
ipv4 / igmp / igmpv3_report
ipv6 / ipv6_hopopts / icmpv6 / mldv2_report
ipv4 / pim / pim_join_prune
ipv4 / pim_register / ipv4 / udp / payload
```

IGMP と MLD には Router Alert オプションが必要です。サンプルでは、`ipv4` の `options` と `ipv6_hopopts` レイヤに入れてあります。

## Auto になるフィールド

- IGMP / PIM ヘッダの `type` と `checksum`。MLD のチェックサムは、`icmpv6` が IPv6 疑似ヘッダを含めて計算します。
- 件数。リストの要素を増減すると、自動で合います。
  - IGMPv3 / MLDv2 クエリの `num_sources`
  - レポートの `num_group_records` / `num_records` と、グループレコード内の `num_sources`
  - PIM Join/Prune の `num_groups` / `num_joined` / `num_pruned`
- `pim_register.checksum`: PIM ヘッダと Register フラグの 8 オクテットだけが対象です (RFC 7761)。

## 制約と近似

- **v2 と v3 のクエリ** は、長さでしか区別できません。残りが 8 オクテット以上 (IGMPv3) または 24 オクテット以上 (MLDv2) のクエリは、IGMPv3 / MLDv2 のクエリ本体としてデコードします。それより短いクエリは `igmpv2` / `mld` としてデコードします。
- **PIM Register**: `pim_register` は、PIM ヘッダを繰り返した単独の定義です。Register のチェックサムが、カプセル化したパケットを対象にしないためです。IP protocol 103 は `pim` としてデコードされるので、受信した Register の本体は `raw` になります。内側のパケットは、先頭ニブルで IPv4 か IPv6 かを判別します。
- **PIM over IPv6**: `pim` は IPv4 からだけ到達し、通常のインターネットチェックサムを使います。PIM over IPv6 のチェックサムには IPv6 疑似ヘッダが必要ですが、チェックサムの種類を下位レイヤで切り替えられないためです。
- **PIM のエンコード済みアドレス** は、IPv4 (アドレスファミリ 1) だけが型付けされています。

<!-- wpg-docs-gen:begin reference-links -->
## 自動生成リファレンス

このページのプロトコルのフィールドリファレンス (定義から自動生成):

[`ipv4`](../reference/protocols/ipv4.md) · [`ipv6_hopopts`](../reference/protocols/ipv6_hopopts.md) · [`icmpv6`](../reference/protocols/icmpv6.md) · [`igmp`](../reference/protocols/igmp.md) · [`igmpv2`](../reference/protocols/igmpv2.md) · [`igmpv3_query`](../reference/protocols/igmpv3_query.md) · [`igmpv3_report`](../reference/protocols/igmpv3_report.md) · [`mld`](../reference/protocols/mld.md) · [`mldv2_query`](../reference/protocols/mldv2_query.md) · [`mldv2_report`](../reference/protocols/mldv2_report.md) · [`pim`](../reference/protocols/pim.md) · [`pim_hello`](../reference/protocols/pim_hello.md) · [`pim_join_prune`](../reference/protocols/pim_join_prune.md) · [`pim_register`](../reference/protocols/pim_register.md) · [`raw`](../reference/protocols/raw.md)
<!-- wpg-docs-gen:end reference-links -->

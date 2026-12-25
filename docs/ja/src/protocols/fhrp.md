# 冗長化プロトコル (FHRP)

Status: draft

wpg は VRRPv2・v3、HSRPv1・v2、GLBP のビルドとデコードに対応しています。サンプルは `templates/protocols/fhrp/` に、定義は `crates/wpg-protocols/src/fhrp.rs` にあります。

## 対応プロトコルとサンプル

| id | プロトコル | 下位レイヤ | サンプル |
|---|---|---|---|
| `vrrpv3` | VRRPv3 (IPv4 アドレス) | IPv4 protocol 112 | `vrrpv3.wpg.yaml` |
| `vrrpv2` | VRRPv2 | IPv4 protocol 112 (`version` = 2 で読み直し) | `vrrpv2.wpg.yaml` |
| `vrrpv3_ipv6` | VRRPv3 (IPv6 アドレス) | IPv6 next header 112 | `vrrpv3-ipv6.wpg.yaml` |
| `hsrp` | HSRPv1 | UDP 1985 | `hsrpv1.wpg.yaml` |
| `hsrpv2` | HSRPv2 | UDP 1985 (先頭オクテット 1 で読み直し)、UDP 2029 (IPv6) | `hsrpv2.wpg.yaml` |
| `glbp` | GLBP (基本) | UDP 3222 | `glbp.wpg.yaml` |

サンプルを試すには、キャプチャファイルに書き出します。

```sh
wpg render templates/protocols/fhrp/vrrpv3.wpg.yaml -o vrrp.pcapng
```

## Auto になるフィールド

- VRRP の `checksum`: v2 はインターネットチェックサム、v3 は IP 疑似ヘッダを含めたチェックサム。
- VRRP のアドレス数: `count_ip_addrs` / `count_ipvx_addrs`。

## 制約と近似

- **VRRPv2 と v3** は同じ IP protocol 112 を使い、違いは版数のニブルだけです。デコードは `vrrpv3` で始め、`version` が 2 なら `vrrpv2` として読み直します。ビルド時は、目的の定義を選んでください。
- **VRRPv3 のアドレス種別**: 定義は `vrrpv3` (IPv4) と `vrrpv3_ipv6` (IPv6) の 2 つです。アドレス種別は外側の IP の版で決まりますが、下位レイヤからフィールドの大きさを決める仕組みがないためです。
- **HSRPv1 と v2** は同じ UDP 1985 を使います。先頭オクテットは、v1 では版数 (0)、v2 では最初の TLV の type (1 = Group State) です。そのため、デコードは `hsrp` で始め、先頭オクテットが 1 なら `hsrpv2` として読み直します。
- **HSRPv2 の仮想アドレス**: 16 オクテットのフィールドは不透明な `bytes(16)` です。`ip_version` に応じて、ゼロ詰めの IPv4 アドレスか IPv6 アドレスが入ります。
- **GLBP** は仕様が公開されていないため、型付けされているのは Hello TLV (IPv4 仮想アドレス) だけです。Request/Response と Authentication の TLV は、値のオクテット列をそのまま保持します。
- **認証**: 型付けされているのは平文の認証だけです。VRRPv2 の `auth_data` (8 オクテット)、HSRPv1 の `auth_data`、HSRPv2 の Text Authentication TLV が該当します。HSRP の 2 つは既定値が `cisco` です。HSRPv2 の MD5 認証 TLV は値のオクテット列のままで、ダイジェストは計算されません。

<!-- wpg-docs-gen:begin reference-links -->
## 自動生成リファレンス

このページのプロトコルのフィールドリファレンス (定義から自動生成):

[`vrrpv2`](../reference/protocols/vrrpv2.md) · [`vrrpv3`](../reference/protocols/vrrpv3.md) · [`vrrpv3_ipv6`](../reference/protocols/vrrpv3_ipv6.md) · [`hsrp`](../reference/protocols/hsrp.md) · [`hsrpv2`](../reference/protocols/hsrpv2.md) · [`glbp`](../reference/protocols/glbp.md)
<!-- wpg-docs-gen:end reference-links -->

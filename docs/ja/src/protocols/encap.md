# カプセル化・トンネル

Status: draft

wpg は VXLAN、GRE、NVGRE、MPLS、MPLS-in-UDP、L2TPv2・v3、GTP-U、Geneve、IP-in-IP のビルドとデコードに対応しています。サンプルは `templates/protocols/encap/` に、定義は `crates/wpg-protocols/src/encap.rs` にあります。

## 対応プロトコルとサンプル

| id | プロトコル | 下位レイヤ | 上位レイヤ | サンプル |
|---|---|---|---|---|
| `vxlan` | VXLAN | UDP 4789 | `ethernet2` | `vxlan.wpg.yaml` |
| `geneve` | Geneve | UDP 6081 | `protocol_type` で選択 | `geneve.wpg.yaml` |
| `gre` | GRE (基本 4 オクテット) | IPv4 protocol / IPv6 next header 47 | `protocol_type` (IPv4 / IPv6 / `0x6558` Ethernet / MPLS) | `gre-ipv4.wpg.yaml` |
| `nvgre` | NVGRE | ビルド専用 (IP protocol 47 のデコードは `gre`) | `ethernet2` | `nvgre.wpg.yaml` |
| `mpls` | MPLS ラベル 1 段 | EtherType `0x8847` / `0x8848`、GRE、UDP 6635 (MPLS-in-UDP) | `s = 0` なら次の `mpls`、`s = 1` なら先頭ニブルで IPv4 / IPv6 | `mpls-ipv4.wpg.yaml`、`mpls-in-udp.wpg.yaml` |
| `l2tpv2` | L2TPv2 | UDP 1701 | 本体は不透明 | `l2tpv2.wpg.yaml` |
| `l2tpv3` | L2TPv3 over IP | IPv4 protocol / IPv6 next header 115 | 本体は不透明 | `l2tpv3.wpg.yaml` |
| `gtpu` | GTP-U (必須 8 オクテット) | UDP 2152 | 先頭ニブルで IPv4 / IPv6 | `gtpu-ipv4.wpg.yaml` |
| — | IP-in-IP / 6in4 | IPv4 protocol 4 → `ipv4`、41 → `ipv6` | — | `ipip.wpg.yaml`、`6in4.wpg.yaml` |

IP-in-IP 専用のプロトコルはありません。`ipv4` の上に `ipv4` か `ipv6` を積むと、外側の `protocol` が自動で 4 か 41 になります。

サンプルを試すには、キャプチャファイルに書き出します。

```sh
wpg render templates/protocols/encap/vxlan.wpg.yaml -o vxlan.pcapng
```

## Auto になるフィールド

- `gre.protocol_type`、`geneve.protocol_type`: 次のレイヤから決まります。
- `gtpu.length`: GTP-U ヘッダより後ろの長さ。
- `mpls.s` (bottom-of-stack): 次のレイヤが `mpls` なら 0、それ以外なら 1。ラベル 1 つにつき `mpls` レイヤを 1 つ積みます。
- 外側の UDP 宛先ポート、EtherType、IP protocol は、上に積んだレイヤから決まります。

## 制約と近似

- **GRE**: `gre` は基本の 4 オクテット (フラグと protocol type) だけです。チェックサム、キー、シーケンス番号は対応するフラグが立ったときだけ存在しますが、エンジンには条件付きのフィールドがありません。そのため、フラグを立ててもフィールドは追加されません。
  - キー付き GRE の代表である NVGRE には、`nvgre` を使います。Key ビットが既定でオンで、`vsid` と `flow_id` を持ちます。
  - `nvgre` はビルド専用です。受信したパケットは `gre` としてデコードされ、キーの 4 オクテットは内側フレームの先頭として誤って読まれます。
  - それ以外のオプションは、`gre` の直後に `raw` レイヤで値を置き、フラグを手動で立てます。
- **MPLS 疑似ワイヤ**: 最下段ラベルの下のペイロードは、先頭ニブルで判別します (4 → IPv4、6 → IPv6)。コントロールワードや Ethernet 疑似ワイヤには確実な目印がないので、デコードでは `raw` になります。ビルド時は `ethernet2` を明示的に積んでください。
- **GTP-U**: 任意フィールドは表現されません。シーケンス番号、N-PDU 番号、拡張ヘッダが該当し、E / S / PN フラグに応じて存在するフィールドです。
- **Geneve**: オプションは、`opt_len` で大きさが決まる不透明な `options` 領域です。オプションのヘッダには 3 ビットのフラグと 5 ビットの長さがあり、どちらも 1 オクテットより狭いためです。
- **L2TPv2 / v3**: 本体は不透明なオクテット列です。ヘッダのフィールドが、メッセージの種別 (制御 / データ) とフラグによって大きく変わるためです。

<!-- wpg-docs-gen:begin reference-links -->
## 自動生成リファレンス

このページのプロトコルのフィールドリファレンス (定義から自動生成):

[`ethernet2`](../reference/protocols/ethernet2.md) · [`ipv4`](../reference/protocols/ipv4.md) · [`ipv6`](../reference/protocols/ipv6.md) · [`vxlan`](../reference/protocols/vxlan.md) · [`gre`](../reference/protocols/gre.md) · [`nvgre`](../reference/protocols/nvgre.md) · [`mpls`](../reference/protocols/mpls.md) · [`gtpu`](../reference/protocols/gtpu.md) · [`geneve`](../reference/protocols/geneve.md) · [`l2tpv2`](../reference/protocols/l2tpv2.md) · [`l2tpv3`](../reference/protocols/l2tpv3.md) · [`raw`](../reference/protocols/raw.md)
<!-- wpg-docs-gen:end reference-links -->

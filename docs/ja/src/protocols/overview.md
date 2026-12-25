# P1 プロトコル補足

Status: draft

この章では、プロトコル群ごとに「wpg でそのパケットを作れるか」と「フィールド一覧だけでは分からない注意点」をまとめます。

フィールド一覧は、自動生成の [プロトコルリファレンス](../reference/protocols.md) にプロトコルごとのページがあります。この章の各ページの末尾には、扱うプロトコルのリファレンスページへのリンクがあります。

各ページの内容:

- 下位レイヤへの積み方と、デコード時の判別方法
- wpg が計算するフィールド (Auto) と、手動で設定するフィールド (Manual)
- 実機と異なる近似と、表現できない部分
- 同梱のサンプルテンプレート (`templates/protocols/`)

フィールドごとの説明は、ビルダーのフィールド編集と `GET /api/protocols` でも確認できます。制約の一次情報は `crates/wpg-protocols/src/` の各モジュールのドキュメントです。この章と食い違う場合は、コードが正です。

| ページ | プロトコル |
|---|---|
| [L2 制御プロトコル](l2-control.md) | LLDP / CDP / STP / LACP・Marker / EAPOL / PPPoE / PPP (LCP, IPCP) |
| [カプセル化・トンネル](encap.md) | VXLAN / GRE / NVGRE / MPLS / MPLS-in-UDP / L2TPv2・v3 / GTP-U / Geneve / IP-in-IP |
| [ルーティングプロトコル](routing.md) | OSPFv2・v3 / BGP-4 / RIPv1・v2 / RIPng / EIGRP |
| [冗長化 (FHRP)](fhrp.md) | VRRPv2・v3 / HSRPv1・v2 / GLBP |
| [マルチキャスト制御](multicast.md) | IGMPv1・v2・v3 / MLDv1・v2 / PIM-SM v2 |
| [アプリケーションプロトコル](app.md) | DHCPv4・v6 / DNS / NTP / SNMP / Syslog / RADIUS / TFTP |
| [OSI カプセル化 (P2)](osi.md) | 802.2 LLC `0xfe` / PPP `0x0023` 上の OSI PDU、NSAP 型 |
| [CLNP / ES-IS (P2)](clnp.md) | オプション・セグメンテーション付きの CLNP DT / ER / エコー、ES-IS ESH / ISH / リダイレクト |
| [IS-IS (P2)](isis.md) | LAN / P2P Hello、LSP、CSNP / PSNP、主要 TLV とサブ TLV |
| [SCTP (P2)](sctp.md) | CRC32c 付き共通ヘッダ、バンドルされたチャンク (DATA、INIT、SACK、HEARTBEAT、ABORT、ASCONF、RE-CONFIG など)、パラメータとエラー原因 |
| [OSPF Opaque / SR、BGP MP / EVPN (P2)](routing-ext.md) | SR の SID 付き OSPFv2 TE / Router Information / Extended Prefix / Extended Link LSA、IPv6・VPN-IPv4 / VPN-IPv6・EVPN の BGP NLRI |
| [LDP / RSVP-TE / BFD (P2)](mpls-bfd.md) | LDP の PDU・メッセージ・TLV (FEC、ラベル、Hello / セッションパラメータ)、RSVP-TE の Path / Resv などとオブジェクト (ERO / RRO、SESSION_ATTRIBUTE、IntServ)、BFD 制御パケットと認証 (Micro-BFD 含む) |
| [SRv6 SRH / SR-MPLS (P2)](srv6.md) | SRv6 Segment Routing Header (セグメントリスト、Pad / HMAC TLV、最終宛先での上位層チェックサム、IPv4 / IPv6 / Ethernet のカプセル化)、SR-MPLS のラベルスタック (予約ラベル名、SRGB + インデックス、エントロピーラベル) |
| [PTP / ESMC / CFM / R-APS / 802.3ah OAM (P2)](timing-oam.md) | Ethernet / UDP 上の PTP メッセージと TLV、SyncE ESMC、Ethernet CFM / Y.1731 (CCM、LB、LT、AIS / LCK、LM / DM / SLM など) と ERPS R-APS、802.3ah OAMPDU |
| [MACsec / GTPv2-C / Diameter / SIP / RTP (P2)](mobile-voip.md) | MACsec の SecTAG (セキュアデータと ICV は不透明)、GTPv2-C のメッセージと IE (グループ化 IE の Bearer Context)、Diameter のメッセージと AVP (ベンダ固有、グループ化)、SIP の開始行・ヘッダ行・本文、RTP ヘッダと RTCP 複合パケット (SR / RR / SDES / BYE / APP) |

## サンプルを試す

```console
$ wpg template lint templates/protocols/routing/*.wpg.yaml
$ wpg render templates/protocols/routing/ospfv2-hello.wpg.yaml -o /tmp/ospf.pcapng
$ tshark -r /tmp/ospf.pcapng -V
```

すべてのサンプルは、`crates/wpg-template/tests/samples.rs` で lint と render を検査しています。P1 の golden バイトテストは `crates/wpg-protocols/tests/p1_*.rs` にあります。`WPG_TSHARK=1` を付けて実行すると、tshark が各プロトコルを認識し、malformed と判定しないことも確認します。

## 共通の考え方

各ページでは、次の用語を使います。

- **ヘッダ + 本体の分割**: 共通ヘッダの `type` で本体の形が決まるプロトコルがあります。OSPF、BGP、IGMP、PIM、MLD を運ぶ ICMPv6 などです。これらは、共通ヘッダと本体を別のレイヤとして積みます (例: `ospfv2` → `ospfv2_hello`)。ヘッダの `type` は次のレイヤから Auto で決まるので、通常は本体のレイヤを選ぶだけです。
- **再デコード (re-parse)**: 同じ番号やポートが、複数の形を運ぶことがあります。VRRPv2 と v3、HSRPv1 と v2、DHCPv6 リレー、SNMP Trap、TFTP の各 opcode などです。デコードは 1 つの定義で始め、版数や種別の値を見て別の定義で読み直します。ビルド時は、目的の定義を直接選んでください。
- **先頭ニブルによる判別**: 先頭 4 ビットで IPv4 (4) と IPv6 (6) を見分けます。MPLS の最下段ラベルの下のペイロード、GTP-U、PIM Register の内側のパケットで使います。
- **送信元ポートへのフォールバック**: UDP と TCP は、宛先ポートで次のプロトコルを選び、該当がなければ送信元ポートで選びます。そのため、DNS の応答や BGP の受動側のような応答方向もデコードできます。
- **不透明 (opaque) 領域**: 型付けできない部分は、オクテット列のまま保持します。ビルド時は Hex で指定します。デコード時もオクテット列として表示されます。

# 受信と検証

Status: draft

wpg は、送信したフレームを受信して検証できます。送信側が各フレームにシグネチャを書き込み、受信側が損失・順序逆転・重複・遅延をストリームごとに報告します。

キャプチャでできること:

- 受信カウンタ: フレーム数、バイト数、pps、bps。全体と、フィルタに一致したフレームの両方を数えます
- tcpdump 風のフィルタ
- 一致した先頭 N フレームの表示 (Hex とデコード結果)
- 一致したフレームの pcapng 保存
- シグネチャによるストリームごとの検証

CLI ([`wpg capture`](../reference/cli.md#wpg-capture))、Web UI の **受信** 画面、API ([`/api/captures`](../reference/api.md)) のいずれかで使います。送信から測定までを 1 画面で行うには、[トラフィックテスト](traffic-test.md) 画面を使います。

## 例

### 同一ホストの `lo` で試す (Linux)

```sh
# 端末 1: 受信 (1000 フレーム受けたら終了)
wpg capture -i lo -f "udp port 5001 and wpg" --count 1000 --verify -w rx.pcapng
# 端末 2: 送信
wpg send templates/examples/eth-ipv4-udp-range.wpg.yaml -i lo --backend afpacket \
  --count 1000 --rate 50kpps --signature --stream-id 9
```

受信側の出力例:

```text
#   0  12:54:03.823537753    106 B  ethernet2 / ipv4 / udp / raw  [wpg stream 9 seq 0]
...
matched    1000 pkts  106000 bytes
saved      1000 pkts to rx.pcapng
signed     1000 with a signature, 0 without
stream 9     received 1000  seq 0-999  lost 0 (0.000%)  reordered 0  duplicates 0
             latency min 96.4 µs  avg 190.5 µs  max 829.9 µs  jitter 5.6 µs
```

### 2 台のホストで試す

先に受信側で `wpg capture -i eth1 --verify -f "udp and wpg"` を起動し、送信側で `wpg send … --signature` を実行します。遅延を測る場合は、両ホストの時計を PTP などで同期してください。

### NIC なしで試す (全 OS)

```sh
wpg send templates/examples/eth-ipv4-udp-range.wpg.yaml --backend pcapfile -i tx.pcapng \
  --count 500 --signature
wpg capture --backend pcapfile -i tx.pcapng --verify
```

スイッチのミラーポートなど、別の場所で取ったキャプチャも同じ方法でオフライン検証できます。

## 受信バックエンド

| バックエンド | OS | 内容 |
|---|---|---|
| `afpacket` | Linux | `AF_PACKET` raw ソケット。`-i any` で全インタフェースから受信します。`CAP_NET_RAW` が必要です ([権限設定](../getting-started/permissions.md))。カーネルでのドロップ数は `dropped` に表示されます。 |
| `pcap` | 全 OS | libpcap / Npcap。`--features pcap` でビルドした場合だけ使えます。 |
| `pcapfile` | 全 OS | pcap / pcapng ファイルを記録時刻のまま再生します。インタフェースの代わりにファイルパスを指定します。再生は一瞬で終わるため、pps と bps は処理速度を示します。 |
| `null` | 全 OS | 何も受信しません。テスト用です。 |

`afpacket` は自ホストが送信したフレームを数えないので、`lo` で送受信したフレームは 1 回だけ数えられます。`--include-outgoing` を付けると数えます。Windows の `pcap` では、送信したフレームを除外できません。

## フィルタ

フィルタの文法は tcpdump / BPF の一部で、どのバックエンドでも同じ動作になります。空のフィルタは全フレームに一致します。キーワードは大文字小文字を区別しません。

| 書き方 | 意味 |
|---|---|
| `and` / `&&`、`or` / `\|\|`、`not` / `!`、`( )` | 論理演算 (優先順位は not > and > or) |
| `ether [src\|dst] host <MAC>`、`ether src <MAC>` | 送信元 / 宛先 MAC (`00:11:22:33:44:55`、`0011.2233.4455`) |
| `ether proto <番号\|ip\|ip6\|arp\|vlan\|mpls\|lldp\|pppoe>` | EtherType (VLAN タグの種別も含めて判定) |
| `broadcast`、`multicast` (`ether` を前に付けても可) | 宛先 MAC が全 1 / マルチキャスト |
| `vlan [<ID>]` | 802.1Q / 802.1ad タグがある (ID 指定時はいずれかのタグがその ID) |
| `mpls` | MPLS (0x8847 / 0x8848) |
| `ip`、`ip6`、`arp`、`rarp` | L3 の種別 |
| `tcp`、`udp`、`sctp`、`icmp`、`icmp6` | トランスポートの種別 |
| `ip proto <番号\|名前>`、`ip6 proto …`、`proto …` | IP プロトコル番号 (`ospf`、`gre`、`pim`、`vrrp` などの名前も可) |
| `[src\|dst] host <アドレス>`、`src <アドレス>` | IPv4 / IPv6 アドレス (ARP の送信元 / 対象アドレスも対象) |
| `[src\|dst] net <アドレス/長さ>`、`net <アドレス> mask <マスク>` | ネットワーク |
| `[tcp\|udp\|sctp] [src\|dst] port <番号>` | ポート |
| `[tcp\|udp\|sctp] [src\|dst] portrange <下限>-<上限>` | ポート範囲 |
| `less <n>`、`greater <n>`、`len <\|<=\|>\|>=\|==\|!= <n>` | フレーム長 (FCS なし) |
| `wpg` (`signature`) | wpg のシグネチャを含むフレーム |

例: `udp dst port 5001 and wpg`、`vlan 100 and not arp`、`ip6 and net 2001:db8::/32`。

tcpdump との違い:

- `vlan` の後ろでもオフセットはずれません。どのプリミティブも VLAN タグの内側を見ます。
- `host` と `net` は ARP のアドレスにも一致します。
- `ip[0] & 0xf` のようなバイトオフセット式は使えません。

文法エラーは位置付きで報告されます。`wpg capture` は終了コード 2 で終了し、API は 400 を返し、Web UI はフィルタ欄にエラーを表示します。

## シグネチャ

シグネチャは、`wpg send --signature`、API のジョブの `"signature": true`、**新しいジョブ** フォームの **詳細設定** にある **検証用シグネチャを付与** のいずれかで有効にします。有効にすると、各フレームの **末尾 24 オクテット** にシグネチャを上書きします。

| オフセット | 長さ | 内容 |
|---:|---:|---|
| 0 | 4 | magic `57 50 47 01` (`"WPG"` + 版 1) |
| 4 | 4 | ストリーム ID (ビッグエンディアン) |
| 8 | 8 | ストリーム内の連番 (0 から) |
| 16 | 8 | 送信時刻 (Unix エポックからのナノ秒) |

- **テンプレートのペイロードは 24 オクテット以上にしてください。** 上書きするのは、Ethernet、VLAN、IPv4、IPv6、UDP、TCP、ICMP / ICMPv6 のヘッダより後ろのペイロードか Ethernet パディングだけです。それより短いフレームはそのまま送り、`unsigned` に数えます。
- UDP、TCP、ICMP、ICMPv6 のチェックサムは正しいまま保たれます。OSPF や GRE など、それ以外のチェックサムは更新しません。
- ストリーム ID は `--stream-id` (既定 0) にストリーム番号を足した値です。複数ストリームのジョブでは、ストリームごとに別の ID になります。
- 連番はストリームごとに、全ワーカーを通して 0 から振ります。送信時刻はバッチごとに 1 回取得します。

途中で Ethernet パディングや FCS が付いても、シグネチャは見つかります。受信側は末尾 92 オクテット以内で magic を探すためです。

## 照合結果の読み方

`--verify` (API では `verify`、Web UI では **シグネチャを検証（損失・順序・遅延）**) を指定すると、一致したフレームのシグネチャをストリームごとに集計します。

| 項目 | 意味 |
|---|---|
| received | そのストリーム ID で受信したフレーム数 |
| seq first–last | 受信した連番の最小と最大 |
| lost | `(最大 − 最小 + 1) − 受信した連番の種類数` |
| reordered | より大きい連番のあとに届いたフレーム |
| duplicates | 直近 65536 連番以内で 2 回届いた連番。それより古い重複は reordered に数えます |
| latency min / avg / max | 受信時刻 − 送信時刻。カーネルのネットワークスタックとバッチ処理の時間を含みます |
| jitter | 連続するフレームの遅延の差の絶対値の平均 |

- **lost は推定値です。** キャプチャの開始前に送られたフレームと、まだ届いていないフレームは数えません。
- **遅延には共通の時計が必要です。** 同一ホストか、PTP / NTP で時計を同期したホストで測ってください。負の値は時計のずれを示します。

## Web UI

**受信** 画面で **新しいキャプチャ** に入力し、**キャプチャ開始** を押します。設定項目は `wpg capture` と同じです。バックエンド、インタフェース、**フィルタ** (入力中に検査)、**フレーム数で停止**、**時間で停止**、**保持するフレーム数**、**pcapng に保存（ファイル名）**、**シグネチャを検証（損失・順序・遅延）** を指定します。

実行中は、カウンタ、レート、ストリームごとの結果がリアルタイムに更新されます。保持したフレームを選ぶと、Hex とデコード結果が表示されます。終了後は **pcapng をダウンロード** で保存したファイルを取得できます。

![シグネチャ付きドライランを pcapfile で受信したところ: カウンタ、ストリーム別の照合結果、先頭フレームとそのデコード結果](../images/receive.png)

`pcapfile` バックエンドでは、**キャプチャファイル** と保存先を、サーバーのデータディレクトリの `captures/` にあるファイル名で指定します。ジョブのドライラン出力も同じ場所に書かれます。

## 制約

- 数十万 pps を超える受信は対象外です。フィルタをユーザー空間で評価し、`afpacket` は 1 フレームごとに `recvfrom` を呼ぶためです。高レートでは、受信カウンタを NIC やスイッチの統計と比べてください。
- 保存する pcapng のタイムスタンプはマイクロ秒単位です。
- リングバッファ、ファイル分割、カーネル BPF は対象外です。

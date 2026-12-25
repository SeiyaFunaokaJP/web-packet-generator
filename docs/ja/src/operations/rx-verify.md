# 受信と検証

Status: draft

wpg は、送出したフレームを受信して検証できます。送信側で各フレームにシグネチャを書き込み、受信側でキャプチャすると、損失・順序逆転・重複・遅延がストリームごとに分かります。

```sh
# 受信側: 一致したフレームを 1000 個受けたら終了
wpg capture -i eth1 -f "udp port 5001 and wpg" --count 1000 --verify -w rx.pcapng
# 送信側
wpg send templates/examples/eth-ipv4-udp-range.wpg.yaml -i eth0 --count 1000 --signature
```

キャプチャでできることは次のとおりです。

- 受信カウンタ: フレーム数、バイト数、pps、bps。全体と、フィルタに一致したフレームの両方を数えます
- tcpdump 風のフィルタ
- 一致した先頭 N フレームの表示 (Hex とデコード結果)
- 一致したフレームの pcapng 保存
- シグネチャによる、ストリームごとの損失・順序逆転・重複・遅延

| 操作方法 | 場所 |
|---|---|
| CLI | [`wpg capture`](../reference/cli.md#wpg-capture) |
| Web UI | **受信** 画面 ([Web UI](#web-ui) を参照) |
| API | [`/api/captures`](../reference/api.md) |

Web UI で送信から測定までを 1 画面で行うには、[トラフィックテスト](traffic-test.md) 画面を使います。

## 例

### 同一ホストの `lo` で試す (Linux)

```sh
# 端末 1: 受信 (1000 フレーム受けたら終了)
wpg capture -i lo -f "udp port 5001 and wpg" --count 1000 --verify -w rx.pcapng
# 端末 2: 送出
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

1. 受信側で `wpg capture -i eth1 --verify -f "udp and wpg"` を起動します。
2. 送信側で `wpg send … --signature` を実行します。

損失と順序の確認に、時計の同期は必要ありません。遅延を測る場合は、両ホストの時計を PTP などで同期してください。

### NIC なしで試す (全 OS)

```sh
wpg send templates/examples/eth-ipv4-udp-range.wpg.yaml --backend pcapfile -i tx.pcapng \
  --count 500 --signature
wpg capture --backend pcapfile -i tx.pcapng --verify
```

スイッチのミラーポートなど、別の場所で取ったキャプチャも、同じ方法でオフラインで検証できます。

## 受信バックエンド

バックエンドは `--backend` で選びます。

| バックエンド | OS | 内容 |
|---|---|---|
| `afpacket` | Linux | `AF_PACKET` raw ソケットで受信します。`-i any` で全インタフェースから受信します。`CAP_NET_RAW` が必要です ([権限設定](../getting-started/permissions.md) を参照)。 |
| `pcap` | 全 OS | libpcap / Npcap。`--features pcap` でビルドした場合だけ使えます。 |
| `pcapfile` | 全 OS | pcap / pcapng ファイルを、記録された時刻のまま、いま受信したものとして再生します。インタフェースの代わりにファイルパスを指定します。 |
| `null` | 全 OS | 何も受信しません。テスト用です。 |

カウンタに影響する点:

- **自ホストが送出したフレーム**: `afpacket` は既定で数えません。そのため、`lo` で送受信したフレームは 1 回だけ数えられます。`--include-outgoing` を付けると、送出したフレームも数えます。Windows の `pcap` では、送出したフレームを除外できません。
- **カーネルでのドロップ**: `afpacket` では `dropped` に表示されます。
- **`pcapfile` のレート**: 再生は一瞬で終わるため、pps と bps は元のレートではなく処理速度を示します。

## フィルタ

フィルタの文法は tcpdump / BPF の一部です。wpg はフィルタをユーザ空間で評価するので、どのバックエンドでも同じ動作になります。空のフィルタは全フレームに一致します。キーワードは大文字小文字を区別しません。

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
- 判定をユーザ空間で行うため、受信した全フレームがユーザ空間にコピーされます。

文法エラーは位置付きで報告されます。`wpg capture` は終了コード 2 で終了し、API は 400 を返し、Web UI はフィルタ欄の下にエラーを表示します。

## シグネチャ

シグネチャがあると、受信側はストリームのフレームを 1 つずつ識別できます。次のいずれかで有効にします。

| 操作方法 | 設定 |
|---|---|
| CLI | `wpg send --signature` |
| API | ジョブに `"signature": true` |
| Web UI | **新しいジョブ** フォームの **詳細設定** にある **検証用シグネチャを付与** |

wpg は、各フレームの **末尾 24 オクテット** にシグネチャを上書きします。

| オフセット | 長さ | 内容 |
|---:|---:|---|
| 0 | 4 | magic `57 50 47 01` (`"WPG"` + 版 1) |
| 4 | 4 | ストリーム ID (ビッグエンディアン) |
| 8 | 8 | ストリーム内の連番 (0 から) |
| 16 | 8 | 送出時刻 (Unix エポックからのナノ秒) |

- **テンプレートのペイロードは 24 オクテット以上にしてください。** 上書きするのはペイロードか Ethernet のパディングだけです。送信側は Ethernet、802.1Q、802.1ad、IPv4、IPv6 (拡張ヘッダを含む)、UDP、TCP、ICMP、ICMPv6 のヘッダを読み飛ばします。その後ろが 24 オクテット未満のフレームはそのまま送り、統計の `unsigned` (CLI では「未署名」) に数えます。
- **チェックサムは正しいままです。** UDP、TCP、ICMP、ICMPv6 のチェックサムは差分更新します (RFC 1624)。IPv4 の UDP チェックサムが 0 (未計算) の場合は 0 のままです。OSPF や GRE など、それ以外のチェックサムは更新しません。
- **ストリーム ID**: `--stream-id` (既定 0) にストリーム番号を足した値です。複数ストリームのジョブでは、ストリームごとに別の ID になります。
- **連番**: ストリームごとに、全ワーカーを通して 0 から振ります。
- **送出時刻**: バッチごとに 1 回取得します。

受信側は、フレームの末尾 92 オクテット以内で magic を探します。そのため、途中で Ethernet のパディングや FCS が付いても、シグネチャを見つけられます。

## 照合結果の読み方

`--verify` (API では `verify`、Web UI では **シグネチャを検証（損失・順序・遅延）**) を指定すると、フィルタに一致したフレームのシグネチャをストリームごとに集計します。

| 項目 | 意味 |
|---|---|
| received | そのストリーム ID で受信したフレーム数 |
| seq first–last | 受信した連番の最小と最大 |
| lost | `(最大 − 最小 + 1) − 受信した連番の種類数` |
| reordered | より大きい連番のあとに届いたフレーム |
| duplicates | 直近 65536 連番以内で 2 回届いた連番。それより古い重複は reordered に数えます |
| latency min / avg / max | 受信時刻 − 送出時刻 |
| jitter | 連続するフレームの遅延の差の絶対値の平均 |

- **lost は推定値です。** キャプチャの開始前に送られたフレームは、最小の連番より前なので数えません。集計時点でまだ届いていないフレームも数えません。
- **遅延には共通の時計が必要です。** 同一ホストか、PTP / NTP で時計を同期したホストで測ってください。負の値は、時計がずれていることを示します。
- 遅延には、カーネルのネットワークスタックとバッチ処理の時間も含まれます。

## Web UI

**受信** 画面で **新しいキャプチャ** に入力し、**キャプチャ開始** を押します。

| 項目 | 用途 |
|---|---|
| **バックエンド**、**インタフェース** | 受信する場所。`pcapfile` バックエンドでは **キャプチャファイル** に変わります |
| **フィルタ** | 入力中に検査されます |
| **パケット数**、**送出時間** | キャプチャを止める条件 |
| **保持するフレーム数** | 一致した先頭フレームのうち、表示用に保持する数 |
| **pcapng に保存（ファイル名）** | 一致したフレームをファイルにも書き出します |
| **シグネチャを検証（損失・順序・遅延）** | ストリームごとの検証を有効にします |

実行中は、カウンタ、レート、ストリームごとの検証結果がリアルタイムに更新されます。保持したフレームを選ぶと、Hex とデコード結果が表示されます。キャプチャの終了後、**pcapng をダウンロード** で保存したファイルを取得できます。

![シグネチャ付きドライランを pcapfile で受信したところ: カウンタ、ストリーム別の照合結果、先頭フレームとそのデコード結果](../images/receive.png)

**キャプチャファイル** と保存先は、サーバのデータディレクトリの `captures/` にあるファイル名で指定します。ジョブのドライラン出力も同じディレクトリに書かれます。

## 制約

- **レート**: 数十万 pps を超える受信は対象外です。フィルタをユーザ空間で評価し、`afpacket` は 1 フレームごとに `recvfrom` を呼ぶためです。高レートでは、受信カウンタを NIC やスイッチの統計と比べてください。
- **タイムスタンプ**: 保存する pcapng のタイムスタンプはマイクロ秒単位です。
- **キャプチャ機能**: リングバッファ、ファイル分割、カーネル BPF は対象外です。

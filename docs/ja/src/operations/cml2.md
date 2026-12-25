# CML2 での注意点

Status: draft

Cisco CML2 上の Ubuntu ノードで wpg を動かす手順と注意点をまとめます。ノードのインタフェースは virtio-net デバイスで、最初に使うバックエンドは `afpacket` です。

> **検証状況**: wpg 自身の挙動 (doctor のチェック、エラーメッセージ、オプション) は、コードと、コンテナ上で `wpg` を実行した結果に基づきます。**CML2 上での実測はまだ行っていません。** `docs/perf.md` の数値は `lo` と `null` バックエンドで測ったもので、afpacket の上限の目安にすぎません。ブリッジや MAC フィルタに関する CML2 固有の記述は、一般的な Linux/KVM の知識に基づきます。お使いの CML2 バージョンで確認してください。

## 前提条件

- virtio-net インタフェースが 1 つ以上接続された Ubuntu ノード。22.04 以降、カーネル 5.15 以降を使います。`wpg doctor` は、TPACKET_V3 にカーネル 3.2、AF_XDP に 5.10 を要求します。
- vCPU は 2 つ以上。送出はスレッド 1 本を使い切るので、OS 用に 1 コア空けます。
- `pcap` バックエンドを使う場合だけ、`--features pcap` でビルドした `wpg` と、ノードに `libpcap0.8` が必要です。`afpacket` にライブラリは要りません。

## ラボの組み方

最小の構成は、wpg を動かす Ubuntu ノード 1 台と試験対象の機器です。受信と照合も行うなら、反対側に Ubuntu ノードをもう 1 台置きます。[受信と検証](rx-verify.md) を参照してください。

```text
External Connector (NAT / ブリッジ) ── ens2 [Ubuntu: wpg] ens3 ── 試験対象 (IOSv、CSR1000v、XRv9k、FRR …) ── ens3 [Ubuntu: 受信側 (任意)]
```

1. **管理用のリンク**: Ubuntu ノードの最初のインタフェース (`ens2`) を External Connector につなぎます。このリンクはバイナリのデプロイ、ssh、Web UI にだけ使い、試験トラフィックは流しません。
2. **データ用のリンク**: 2 番目以降のインタフェース (`ens3`、`ens4` …) を試験対象につなぎます。リンクの両端のノードを起動するまで、インタフェースは carrier なしのままです。
3. **ノードのサイズ**: vCPU を 2 つ以上、メモリを 2 GiB 以上割り当てます。`--workers N` を使うなら vCPU は N + 1 以上にします。DPDK を使うなら hugepages の分のメモリを足します。既定の 1024 ページで 2 GiB です。
4. **初期設定**: Ubuntu ノードの Config (cloud-init の user-data) に ssh 公開鍵を登録します。必要なら `ethtool`、`tcpdump`、`libpcap0.8` も入れます。

   ```yaml
   #cloud-config
   ssh_authorized_keys:
     - ssh-ed25519 AAAA... you@workstation
   packages: [ethtool, tcpdump]
   ```

5. **デプロイ**: 手元のマシンから、管理用アドレスに対して `scripts/deploy.sh` を実行します。送出を許可するインタフェースは `--iface` でデータ用だけに絞ります。[デプロイ](deploy.md) を参照してください。

   ```sh
   scripts/deploy.sh ubuntu@192.0.2.10 --service --iface ens3 --password-file ./wpg-password
   ```

6. **Web UI**: パスワードを設定して `0.0.0.0:8080` で待ち受けます。または、サービスを `--bind 127.0.0.1:8080` でインストールし、ssh のポート転送 (`ssh -L 8080:127.0.0.1:8080 ubuntu@192.0.2.10`) で Web UI を開きます。[認証と TLS](security.md) を参照してください。

## 権限: setcap か root

AF_PACKET ソケットには `CAP_NET_RAW` が必要です。wpg を root で実行するか、バイナリに capability を一度付与します。

```sh
sudo setcap cap_net_raw,cap_net_admin+eip /usr/local/bin/wpg
```

`wpg doctor` は、このコマンドを実行中のバイナリの実パスで表示します。バックエンド自体が拒否されたときは、次のメッセージが出ます: ``AF_PACKET needs CAP_NET_RAW: run as root or grant it with `sudo setcap cap_net_raw,cap_net_admin+ep $(command -v wpg)` ``。

- ファイルを置き換えると capability は消えます。コピーするたびに `setcap` を実行し直してください。`scripts/deploy.sh` は自動で実行します。
- systemd のサービスでは、ファイルの capability の代わりに `AmbientCapabilities=CAP_NET_RAW CAP_NET_ADMIN` を使います。
- `nosuid` でマウントされたファイルシステムでは、ファイルの capability は無視されます。

## インタフェースの選び方

```console
$ wpg ifaces
NAME  IDX  MAC                IPV4       IPV6  MTU    STATE         SPEED  DRIVER
lo    1    -                  127.0.0.1  -     65536  up, loopback  -      -
ifb0  2    66:00:97:e0:50:14  -          -     1500   down          -      -
ifb1  3    62:7f:e1:7b:e9:80  -          -     1500   down          -      -
eth0  4    02:fc:00:00:00:01  192.0.2.2  -     1400   up            -      virtio_net
```

この一覧は開発用コンテナのもので、CML2 のものではありません。

- 状態が `up`、ドライバが `virtio_net` で、試験したいリンクにつながっているインタフェースを選びます。
- ssh セッションが通っている管理用インタフェースでは送出しないでください。
- CML2 の Ubuntu ノードでは、インタフェース名はふつう `ens2`、`ens3` … で、CML2 トポロジ上のインタフェースの順に並びます。CML2 の UI に表示される MAC アドレスと照合して確認してください。
- MTU を確認します。MTU で、送れるフレームの最大長が決まります。[MTU とジャンボフレーム](#mtu-とジャンボフレーム) を参照してください。
- インタフェースは carrier ありで `up` になっている必要があります。CML2 で未接続のインタフェースには carrier がありません。

## `wpg doctor` による確認手順

```console
$ wpg doctor
wpg doctor: environment check

✓ Raw sockets are available  [caps.raw_socket]
    euid/elevated=true CAP_NET_RAW=yes CAP_NET_ADMIN=yes bpf_writable=n/a
✓ At least one usable network interface is up  [iface.any_up]
    eth0
✓ Kernel supports AF_XDP (5.10 or newer)  [kernel.af_xdp]
    kernel 6.18.44-fc-v49 (need >= 5.10.0)
✓ Kernel supports TPACKET_V3  [kernel.tpacket_v3]
    kernel 6.18.44-fc-v49 (need >= 3.2.0)
! No hugepages configured (only needed for the DPDK backend)  [hugepages]
    0 x 2048 kB (0 free), 0 x 1048576 kB (0 free)
    → Reserve hugepages and bind the NIC to DPDK: echo 1024 | sudo tee /sys/kernel/mm/hugepages/hugepages-2048kB/nr_hugepages ; sudo dpdk-devbind.py --status (then: --bind=vfio-pci <PCI address>)
- Not applicable on this operating system  [npcap]
- Not applicable on this operating system  [backend.pcap]
✓ libpcap is available  [pcap_lib]
    /usr/lib/x86_64-linux-gnu/libpcap.so

5 ok, 1 warning(s), 0 failure(s)
```

メッセージは CLI の言語で表示されます。ここに載せたのは英語の出力です。

- afpacket で見るべきチェックは 3 つです: `caps.raw_socket` (権限がなければ fail)、`iface.any_up`、`kernel.tpacket_v3`。
- `hugepages` の警告は、DPDK を使わなければ問題ありません。
- `wpg doctor --json` は、同じ一覧をスクリプト向けに出力します。

続いて、影響のないものから順に 3 段階で試します。

```sh
wpg send tpl.wpg.yaml --backend pcapfile -i /tmp/out.pcapng   # ドライラン: pcapng に書くだけで送出しない
wpg send tpl.wpg.yaml -i eth0 --backend afpacket --rate 10kpps --count 1000
wpg bench --backend afpacket -i eth0 --duration 5             # 64 バイトのフレームをレート無制限で送出
```

最初は低い `--rate` から始めてください。`wpg bench` は、リンクが受け付ける限りの速さで CML2 のリンクに送出します。

## プロミスキャスモードと MAC 制限

**送出するノードにプロミスキャスモードは不要です。** wpg の afpacket ソケットは送出専用です。ソケットをプロトコル 0 で作るので、何も受信しません。制約があるのは経路側です。

- **CML2 ノード間のリンク**: CML2 ホストが実装する仮想リンクです。送信元 MAC がノードのインタフェースの MAC と違うフレームは、リンクがフィルタしたり、MAC を正しく学習しなかったりすることがあります。ARP スイープや、多数のクライアント MAC を使う DHCP 負荷のように、送信元 MAC を偽装するフレームが該当します。こうしたフレームが相手に届かないときは、インタフェース本来の MAC を送信元にして試してください。それで届くなら、CML2 のリンクが残りを落としている可能性が高いです。お使いの CML2 バージョンで確認してください。
- **External Connector**: CML2 ホストのネットワークや物理 NIC へのブリッジです。ホストのブリッジや上流のスイッチが、port security や MAC 学習数の制限を掛けていることがあります。多数の MAC を使う高レートのトラフィックは物理スイッチの CAM テーブルを溢れさせるので、隔離したセグメントでだけ送出してください。
- **受信側**: CML2 のルータや、`tcpdump` を動かす別の Ubuntu ノードでは、宛先 MAC が自分のものでないときだけプロミスキャスモードが必要です: `sudo ip link set ens3 promisc on`。
- wpg は、試験する権限のあるラボのネットワークでだけ使ってください。[法的注意](../legal.md) を参照してください。

## MTU とジャンボフレーム

送れるフレームは MTU + 14 バイトまでです。フレーム長は、FCS を除いた Ethernet ヘッダとペイロードの合計です。そのため、1514 バイトのフレームには MTU 1500 が必要です。

- 上の一覧の `eth0` は MTU が 1400 です。このインタフェースで 1514 バイトのフレームを送ると、カーネルが `EMSGSIZE` で拒否し、wpg は `dropped` に数えます。
- MTU は `wpg ifaces` で確認します。テンプレートのフレームを MTU + 14 以内にするか、両端の MTU を上げます: `sudo ip link set ens3 mtu 9000`。
- ジャンボフレームを通すには、経路上のすべての CML2 リンクと相手ノードも対応している必要があります。対応状況は CML2 のバージョンとノードの種類によります。
- afpacket のリングは、スロットの大きさをインタフェースの MTU (上限 9216) から決めます。スロットより大きいフレームは、別の通常のソケットから送出します。

## virtio 上で期待される afpacket 性能

CML2 上の afpacket の性能は未計測です。参考にできるのは `docs/perf.md` の `lo` のベースラインだけです。64 バイトのフレームを 1 スレッドで送って約 1.4–1.9 Mpps で、律速はループバックの受信経路です。

virtio-net では、ゲストからホストへの経路が律速になります。具体的には、virtio の TX キュー、CML2 ホストの vhost スレッド、仮想リンクです。レートは `lo` の値を下回り、ホストに強く依存すると見込まれます。

次のオプションを順に試し、結果を `docs/perf.md` のチェックリストで記録してください。

1. `--qdisc-bypass`
2. `--batch` を大きくする
3. `--pin-core`
4. `--no-tx-ring` (比較用)

## `--qdisc-bypass`

`--qdisc-bypass` は `PACKET_QDISC_BYPASS` を設定し、フレームが qdisc 層を通らないようにします。`lo` では 64 バイトのスループットが約 30% 上がりました。その代わり、次のようになります。

- そのインタフェースの tc シェーピング、優先制御、`netem` がトラフィックに効きません。
- qdisc の統計 (`tc -s qdisc`) にパケットが数えられません。
- デバイスのキューが満杯のとき、フレームは qdisc で待ちません。カーネルが `ENOBUFS` を返し、wpg は短時間リトライしたあと `dropped` に数えます。

`netem` で障害を模擬するときは、このオプションを付けないでください。

## 受信側の GRO / TSO / チェックサムオフロード

オフロードで変わるのは受信側での見え方で、wpg が送ったフレームは変わりません。

- **GRO と LRO**: 有効だと、Linux の受信側の `tcpdump` に、MTU より大きい結合済みの TCP フレームが表示されることがあります。正確にキャプチャするには無効にします: `sudo ethtool -K ens3 gro off lro off`。
- **送出側のチェックサムオフロード**は、wpg のフレームに影響しません。wpg はチェックサムを含むフレーム全体を自分で組み立てます。意図的に壊したチェックサムは、そのまま送出されます。
- **送出側のキャプチャに出る "incorrect checksum"**: virtio ゲストでは、カーネル自身のスタックが作ったパケットにだけ表示されます。wpg のフレームには表示されません。
- 現在の設定は `ethtool -k ens3` で確認できます。

## CML2 でのバックエンドの選び方

| バックエンド | CML2 (virtio-net) での使いどころ | 準備 |
|---|---|---|
| `afpacket` | **既定。まずこれを使います。** 追加の準備が要らず、管理用インタフェースと共存できます | `CAP_NET_RAW`。[権限](#権限-setcap-か-root) を参照 |
| `afxdp` | `afpacket` で頭打ちになったときに比べる価値があります。virtio-net の zero-copy には新しいカーネルが必要です。多くのノードでは copy モードになり、`afpacket` との差は小さくなります | `--features afxdp` でビルド、カーネル 5.10 以降、十分なキュー数 (`ethtool -L`)。[AF_XDP](dpdk-afxdp.md#af_xdp) を参照 |
| `dpdk` | virtio PMD でインタフェースをカーネルから外して使います。律速はホストの vhost 経路なので、効果はホスト次第です | `--features dpdk` でビルド、hugepages、vfio の no-IOMMU モードか `uio_pci_generic`。[CML2 と virtio](dpdk-afxdp.md#cml2-と-virtio) を参照 |
| `pcap` | 他の OS と同じ手順で試したいときだけ使います | `--features pcap` でビルド、`libpcap0.8` |

どのバックエンドでも、先に `--backend pcapfile` でフレームを確かめ、低い `--rate` から始めます。性能を比べるときは、同じリンクで各バックエンドの `wpg bench` を実行し、結果を `docs/perf.md` のチェックリストで記録してください。[性能チューニング](tuning.md) を参照してください。

## トラブルシューティング

| 症状 | 考えられる原因 | 対処 |
|---|---|---|
| `AF_PACKET needs CAP_NET_RAW ...`、EPERM、または `caps.raw_socket` が fail | 権限がない | root で実行するか、`sudo setcap cap_net_raw,cap_net_admin+eip $(command -v wpg)` を実行します。バイナリを入れ替えたら `setcap` を実行し直します。`nosuid` のマウント上ではファイルの capability が効きません |
| ENOBUFS、または `dropped` が 0 でない | 仮想リンクか vhost が送出レートより遅く、TX キューが満杯です。wpg は約 100 ms リトライしてからフレームを破棄します | `--rate` を下げる、`--batch` を小さくする、`--qdisc-bypass` を外す、相手とリンク速度を確認する、`--no-tx-ring` と比べる |
| 特定のサイズのフレームだけ `dropped` になる | フレームが MTU の許す長さを超えています (`EMSGSIZE`) | `wpg ifaces` で MTU を確認します。フレームを小さくするか、両端の MTU を上げます |
| ``interface `ens3` is not available`` / `ENODEV` | 名前が違う、またはインタフェース名が変わった | `wpg ifaces` を実行します。`eth0` 形式と `ens3` 形式の違いに注意してください |
| `iface.any_up` が "No non-loopback interface is up with carrier" と警告する | インタフェースが down、または CML2 のリンクが未接続か未起動 | `sudo ip link set ens3 up`。ノードを起動し、CML2 トポロジでリンクを確認します |
| 送出側ではパケット数が増えるのに、相手に届かない | リンクの取り違え、CML2 リンクの MAC フィルタ、VLAN の不一致、受信側がプロミスキャスモードでない | まず送出ノードのインタフェースで、次に相手でキャプチャします。本来の送信元 MAC で試します。受信側で `ip link set ... promisc on` を実行します |
| スループットが `lo` のベースラインよりはるかに低い | virtio/vhost の限界、または vCPU を他の処理と共有している | ノードに vCPU を 2 つ以上割り当て、`--pin-core` を使います。[性能チューニング](tuning.md) を参照してください |
| 指定したレートに届かない | レートが経路の持続できる上限を超えています。達成レートは `wpg send` の最終レポートに出ます | レートを下げます。[性能チューニング](tuning.md) を参照してください |

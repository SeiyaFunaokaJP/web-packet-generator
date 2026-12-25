# DPDK / AF_XDP のセットアップ

Status: draft

`afxdp` と `dpdk` は、`afpacket` では届かないレートのためのオプションの送信バックエンドです。どちらも、対応する cargo feature を付けてビルドしたときだけ使えます。

| バックエンド | ビルド | 確認済み | 未確認 |
|---|---|---|---|
| `afxdp` | `--features afxdp` | `lo` と `veth` での copy モード | 物理 NIC での zero-copy |
| `dpdk` | `--features dpdk` | DPDK の仮想デバイス (`net_null`、`net_ring`、`net_pcap`) | 物理 NIC、hugepages、CML2 の virtio PMD |

## AF_XDP

```sh
cargo build --release -p wpg-cli --features afxdp
sudo setcap cap_net_raw,cap_net_admin,cap_bpf,cap_ipc_lock+ep "$(command -v wpg)"

ethtool -l ens3                      # 現在のチャネル数と最大数
sudo ethtool -L ens3 combined 4      # ワーカーごとにキューを 1 つ
wpg bench --backend afxdp -i ens3 --workers 4 --auto-pin
```

`wpg bench` と `wpg send` の backend 行に、`AF_XDP zero-copy` か `AF_XDP copy mode` が表示されます。

### 要件

- **カーネル**: Linux 5.10 以降 (`wpg doctor` のチェック `kernel.af_xdp`)。`--busy-poll` には 5.11 が必要です。
- **権限**: copy モードには `CAP_NET_RAW` が必要です。zero-copy には、加えて `CAP_NET_ADMIN` と `CAP_BPF` が必要です。5.8 より前のカーネルでは、`CAP_BPF` の代わりに `CAP_SYS_ADMIN` が必要です。
- **ロックするメモリ**: 5.11 より前のカーネルでは、UMEM が `RLIMIT_MEMLOCK` に計上されます。上限が足りなければ `ulimit -l unlimited` を設定します。systemd のユニットでは `LimitMEMLOCK=infinity` です。
- **キュー**: 1 つのキューに bind できる AF_XDP ソケットは 1 つだけです。そのため、NIC にはワーカー数分のチャネルが必要です。キューが足りないと、wpg は `ethtool -L` の案内を表示して失敗します。
- **フレーム長**: 送れるフレームは UMEM のチャンク 1 つ分までです。チャンクは、MTU が 2030 以下なら 2048 バイト、それより大きければ 4096 バイトです。これを超えるフレームは `dropped` に数えます。

### copy か zero-copy か: `--xdp-mode`

| モード | 動作 |
|---|---|
| `auto` (既定) | まず zero-copy を試し、使えなければ copy モードに切り替えます |
| `copy` | 常に copy モード (`XDP_COPY`) を使います。`lo` や `veth` を含む、どのインタフェースでも動きます |
| `zerocopy` | zero-copy (`XDP_ZEROCOPY`) だけを使い、使えなければエラーになります |

zero-copy では、`auto` と `zerocopy` が小さな `XDP_PASS` プログラムをインタフェースにアタッチします。多くのドライバで、XDP プログラムのアタッチが必要なためです。プログラムは、バックエンドを閉じるときにデタッチされます。すでに XDP プログラムがアタッチされている場合は、そのプログラムをそのまま使います。`auto` が copy モードに切り替えたときは、backend 行に理由が表示されます。

> **注意**: ドライバによっては、XDP プログラムをアタッチまたはデタッチするときにキューを作り直し、リンクが一瞬落ちます。運用中のインタフェースでは `--xdp-mode copy` を使うか、事前に影響を確認してください。

### 主なオプション

| オプション | 意味 |
|---|---|
| `--backend afxdp` | AF_XDP で送信します |
| `--xdp-mode auto\|copy\|zerocopy` | bind モード (上記) |
| `--queue N` | 先頭のキュー番号。ワーカー `i` はキュー N + `i` を使います。既定は 0 です |
| `--workers N` | ワーカー数。使うキューの数でもあります |
| `--auto-pin`、`--pin-cores 2,3` | ワーカーをコアに固定します。[性能チューニング](tuning.md) を参照してください |
| `--ring-depth N` | TX リングのスロット数。2 のべき乗に丸め、UMEM に収まるように減らします |
| `--ring-bytes BYTES` | ワーカーごとの UMEM のサイズ。既定は 16 MiB (`tx.ring_bytes`) です |
| `--busy-poll` | 送信スレッドがドライバを busy-poll します。カーネル 5.11 が必要です。`wpg send` の待ち方も `busy-poll` になります |

### 対応 NIC (zero-copy)

copy モードは、どのネットワークデバイスでも動きます。zero-copy にはドライバの対応が必要です。下の表は、メインラインの Linux で AF_XDP zero-copy に対応している主なドライバと、対応が入ったおおよそのカーネルバージョンです。

**どのドライバも、wpg では実機で確認していません。** ディストリビューションのカーネルはバックポートによって対応状況が違うことがあります。必ず `wpg bench` の表示で、zero-copy になったことを確認してください。

| ドライバ | NIC | zero-copy 対応 (目安) | wpg での確認 |
|---|---|---|---|
| `i40e` | Intel X710 / XL710 / XXV710 | 4.20 | 未確認 |
| `ixgbe` | Intel 82599 / X520 / X540 / X550 | 4.20 | 未確認 |
| `mlx5_core` | NVIDIA (Mellanox) ConnectX-4 Lx 以降 | 5.3 | 未確認 |
| `ice` | Intel E810 | 5.5 | 未確認 |
| `stmmac` | Synopsys DWMAC (組み込み SoC) | 5.13 | 未確認 |
| `igc` | Intel I225 / I226 | 5.14 | 未確認 |
| `virtio_net` | KVM / CML2 の virtio-net | 最近の 6.x カーネル。それ以前は copy モード | 未確認 |
| `veth` | コンテナ / netns | なし。native XDP は動きますが、送信は copy モードです | **copy モードで確認済み** (4 キュー、2 ワーカー) |
| `lo` | ループバック | なし (copy モード) | **copy モードで確認済み** |

2026-10 に、Linux 6.18 のコンテナ (root) で次を確認しました: `lo` と `veth` での copy モードの送信、veth での `auto` から copy モードへの切り替え、veth の 2 キューに 2 ワーカー。性能の数値は `docs/perf.md` を参照してください。

## DPDK

```sh
# Debian 13 (DPDK 24.11) / Ubuntu 24.04 (DPDK 23.11)
sudo apt install dpdk-dev libclang-dev pkg-config
cargo build --release -p wpg-cli --features dpdk     # または scripts/build.sh --release --dpdk

# NIC なし: tcpdump で見られる TAP インタフェース (root が必要)
sudo wpg send t.wpg.yaml --backend dpdk -i net_tap0,iface=dtap0 --count 10 &
sudo tcpdump -ni dtap0

# vfio-pci にバインドした NIC を使う (「ホストの準備」を参照)
sudo wpg bench --backend dpdk -i 0000:00:04.0 --eal-args "-a 0000:00:04.0" --workers 2 --auto-pin
sudo wpg send t.wpg.yaml --backend dpdk -i 0000:00:04.0 --eal-args "-a 0000:00:04.0" --rate 1Mpps
```

`dpdk` バックエンドは、DPDK のポーリングモードドライバ (PMD) で送信します。DPDK が NIC をカーネルから切り離し、wpg 自身のスレッドがバッチごとのシステムコールなしで NIC を扱います。

2026-10 に、Ubuntu 24.04 と DPDK 23.11.4 のコンテナ (hugepages と NIC なし) で次を確認しました: `--no-huge` での EAL、仮想デバイス `net_null`、`net_ring`、`net_pcap`。**物理 NIC (`vfio-pci`)、hugepages、CML2 上の virtio PMD は未確認です。**

### ホストの準備

`scripts/deploy.sh <host> --dpdk [--hugepages N]` は、手順 1 と 2 を代わりに行います。hugepages を今すぐと起動時に確保し、`hugetlbfs` をマウントし、`vfio-pci` を読み込み、IOMMU の有無を確認します。NIC のバインドは行いません。[`--dpdk`: ホストの準備のみ](deploy.md#--dpdk-ホストの準備のみ) を参照してください。

1. **hugepages を確保します。** hugepages がないと、`wpg doctor` の `hugepages` チェックが警告を出します。4 ワーカーと既定の `--ring-depth 4096` では、ポート 1 つの mbuf プールが約 70 MiB を使います。これにドライバの確保分が加わります。

   ```sh
   echo 1024 | sudo tee /sys/kernel/mm/hugepages/hugepages-2048kB/nr_hugepages
   grep Huge /proc/meminfo
   ```

2. **IOMMU を有効にし、vfio を読み込みます。** 物理マシンでは、カーネルのコマンドラインに `intel_iommu=on iommu=pt` か `amd_iommu=on` を追加します。そのあと `sudo modprobe vfio-pci` を実行します。
3. **NIC をバインドします。** インタフェースはカーネルから消え、`wpg ifaces` にも出なくなります。ssh セッションが通っているインタフェースは、絶対にバインドしないでください。

   ```sh
   dpdk-devbind.py --status                      # PCI アドレスと現在のドライバ
   sudo ip link set ens4 down
   sudo dpdk-devbind.py --bind=vfio-pci 0000:00:04.0
   # カーネルに戻す: sudo dpdk-devbind.py --bind=virtio-pci 0000:00:04.0 (または ixgbe、i40e など)
   ```

   NVIDIA / Mellanox ConnectX (`mlx5`) は例外です。カーネルのドライバのまま、DPDK が `rdma-core` 経由で使います。バインドし直さないでください。
4. **root で実行します。** 一般ユーザーで vfio を使う方法は、ここでは扱いません。`/dev/vfio/*` の権限、`CAP_IPC_LOCK` か大きな `RLIMIT_MEMLOCK`、hugepage のマウントへのアクセスが必要です。

### ポートの指定 (`-i`)

`dpdk` のジョブでは、インタフェースに DPDK のポートを指定します。指定の方法は 3 つあります。

| 形式 | 例 | 補足 |
|---|---|---|
| ポート番号 | `0` | |
| デバイス名 | `0000:00:04.0` | バインドした NIC の PCI アドレス |
| 仮想デバイス | `net_tap0,iface=dtap0` | devargs を付けられます。wpg が初回の使用時にデバイスを追加します |

よく使う仮想デバイス:

- `net_tap0,iface=dtap0`: カーネルの TAP インタフェース。試験に便利です。
- `net_pcap0,tx_pcap=/tmp/out.pcap`: pcap ファイルに書き出します。
- `net_null0`: フレームを捨てます。ベンチマーク用です。

見つからない名前を指定すると、EAL が見つけたポートの一覧を表示して失敗します。

### EAL 引数

| コマンド | 引数の渡し方 |
|---|---|
| `wpg send`、`wpg bench` | `--eal-args`。1 つの文字列で渡し、wpg が空白で分割します |
| `wpg serve` | `wpg.toml` の `tx.dpdk_eal_args`、または `WPG_TX__DPDK_EAL_ARGS`。[設定リファレンス](../reference/config.md) を参照してください |

```toml
# wpg.toml
[tx]
default_backend = "dpdk"
allowed_ifaces = ["0000:00:04.0"]
dpdk_eal_args = ["-a", "0000:00:04.0", "-l", "1"]
```

よく使う引数:

| 引数 | 意味 |
|---|---|
| `-a 0000:00:04.0` | この PCI デバイスだけを probe します。複数指定できます。指定しないと、EAL は DPDK ドライバにバインドされた NIC をすべて使います |
| `-l 2` | メイン lcore。既定は wpg が使える先頭の CPU です。送信ワーカーは、通常どおり `--pin-cores` か `--auto-pin` で固定します |
| `--socket-mem 512`、`-m 512` | 最初に確保する hugepage メモリ (MiB) |
| `--vdev net_tap0,iface=dtap0` | 起動時に仮想デバイスを作ります。代わりに、インタフェースにデバイス名を指定することもできます |
| `--file-prefix wpg` | `--in-memory` の代わりに共有のランタイムファイルを使います。`dpdk-proc-info` やテレメトリソケットに必要です |
| `--log-level lib.eal:debug` | 失敗したときに EAL のログを増やします |
| `--no-huge -m 256` | hugepages なしで動かします。仮想デバイス専用で、物理 NIC には hugepages が必要です |

wpg は、上書きできる既定値を 2 つ追加します: `-l <wpg が使える先頭の CPU>` と `--in-memory`。`--no-huge` を指定したときは、`--in-memory` の代わりに `--no-shconf` を追加します。

EAL は、wpg のプロセスごとに 1 度だけ、最初の `dpdk` ジョブで起動します。プロセス内では再起動できません。EAL の起動に失敗したときや、引数を変えたいときは、`wpg serve` を再起動してください。`wpg send` と `wpg bench` は、毎回新しいプロセスで動きます。

### CML2 と virtio

CML2 の Ubuntu ノードでは、データ用インタフェースは virtio-net デバイスです。DPDK は virtio PMD (`net_virtio`) で扱います。virtio PMD は標準の DPDK パッケージに含まれています。

- **バインド**: ゲストにはふつう IOMMU がないので、`vfio-pci` はバインドを拒否します。`uio_pci_generic` を使うか、バインドの前に vfio の no-IOMMU モードを有効にします。

  ```sh
  echo 1 | sudo tee /sys/module/vfio/parameters/enable_unsafe_noiommu_mode
  ```

  "unsafe" と呼ばれるのは、DMA が隔離されないためです。検証用の VM なら問題ありません。
- **管理用インタフェース**: カーネルに残します (通常は `ens2`)。バインドするのはデータ用インタフェースだけにしてください。
- **キュー**: virtio PMD の TX キュー数は、ふつうノードの vCPU 数か virtio のキューペア数までです。それより大きい `--workers` を指定すると、キュー数を示すメッセージを表示して失敗します。
- **スループット**: 律速は DPDK ではなく、ホストの vhost 経路と仮想リンクです。DPDK に頼る前に、同じリンクで `afpacket` と比べてください。CML2 では差が小さいことがよくあります。
- **MAC アドレス**: 送信に NIC の MAC アドレスは関係ありません。wpg はテンプレートの送信元 MAC を送ります。送信だけなら、プロミスキャスモードも要りません。

### 制約

- 送信専用です。`wpg capture` は DPDK で受信できません。
- フレームは 2048 オクテットまでです。それより長いフレームは `dropped` に数えるので、ジャンボフレームは使えません。
- TX リングが満杯のときは最大 10 ms 再試行し、残りのフレームを `dropped` に数えます。
- 1 つのポートを同時に使えるジョブは 1 つです。ワーカーはポートを共有し、ワーカー `i` は TX キュー `--queue` + `i` で送ります。
- EAL 引数は、プロセスが終わるまで変えられません。
- DPDK は共有ライブラリ版だけに対応しています。PMD はプラグインとして読み込まれます。

物理 NIC での期待性能は、spec §2.2 (`docs/spec/03-tx-engine.md`) によると、AF_XDP が 1 コアあたり数 Mpps、DPDK が 1 コアあたり 10 Mpps 以上です。どちらも実機では未計測です。計測したら、`docs/perf.md` のチェックリストで記録してください。

### バインディングのビルド (`dpdk-sys`)

```sh
cargo test -p dpdk-sys --features link     # バインディング + net_ring ポートでの EAL スモークテスト
cargo build -p wpg-tx --features dpdk      # バインディングをリンクした wpg-tx
```

バインディングは `dpdk-sys` crate にあります (ADR-0004)。ビルドされるのは `dpdk` feature を付けたときだけなので、通常のビルドに DPDK は要りません。ビルド時に pkg-config で DPDK (`libdpdk`、23.11 以降) を探します。24.11 と 23.11 以外のバージョンでは、警告を出してビルドします。

meson と ninja でソースからビルドした DPDK を使うときは、pkg-config と共有ライブラリの場所を指定します。

```sh
export PKG_CONFIG_PATH=/opt/dpdk-24.11/lib/x86_64-linux-gnu/pkgconfig
export LD_LIBRARY_PATH=/opt/dpdk-24.11/lib/x86_64-linux-gnu
```

- DPDK 24.11 は、`/tmp` のように親ディレクトリが誰でも書き込める場所からは、PMD プラグインを読み込みません。DPDK は `/opt` か `/usr/local` にインストールしてください。
- スモークテストと、バックエンド自体のテスト (`cargo test -p wpg-tx --features dpdk --lib dpdk`) は仮想デバイスを使います。hugepages、NIC、root のどれも要りません。

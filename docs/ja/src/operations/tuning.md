# 性能チューニング

Status: draft

```sh
wpg bench --backend null                                        # 上限: フレーム生成だけを測る
wpg bench --backend afpacket -i ens3 --duration 10              # 実インタフェースでの基準値
wpg bench --backend afpacket -i ens3 --duration 10 --qdisc-bypass --batch 256 --auto-pin
```

まず `wpg bench` で計測し、`docs/perf.md` のベースラインと比べます。ベースラインは `lo`、`null`、WSL2 上の veth / dummy で測ったもので、実 NIC では測っていません。WSL2 では afpacket が 1 コアで 2–3 Mpps でした。

特記しない限り、このページのオプションは `wpg send` と `wpg bench` の両方で使えます。[CLI リファレンス](../reference/cli.md) を参照してください。

## 進め方

変えるのは 1 度に 1 つだけにします。毎回 `wpg bench` を 64 バイトのフレーム、`--duration 10` で実行して測ります。

1. **上限を知る**: `wpg bench --backend null` は、送出経路を除いたフレーム生成の速度を測ります。実インタフェースの値がこれに近ければ、wpg 側が律速です。
2. **afpacket の基本**: tc を使わないなら `--qdisc-bypass` を付けます。`--batch` を 64、128、256、512 で試します。`--no-tx-ring` とも比べます。
3. **コアを固定する**: 1 ワーカーなら `--pin-core`、複数なら `--auto-pin` を使います。スレッドは NIC と同じ NUMA ノードに置き、governor を `performance` にします。[IRQ アフィニティと CPU governor](#irq-アフィニティと-cpu-governor) を参照してください。
4. **ワーカーを増やす**: `--workers 2`、`4` とキュー数まで増やし、伸びが止まる点を探します。
5. **バックエンドを変える**: `afxdp` を `--xdp-mode` と `--busy-poll` で試し、次に `dpdk` を試します。[DPDK / AF_XDP のセットアップ](dpdk-afxdp.md) を参照してください。CML2 などの仮想 NIC では差が小さいことがよくあります。[CML2 でのバックエンドの選び方](cml2.md#cml2-でのバックエンドの選び方) も参照してください。
6. **レートの精度を詰める**: 目標レートで `wpg send` を実行し、最終レポートの達成率と遅れを見ます。そのうえで `--wait` と `--clock` を調整します。[レート精度](#レート精度-待ち方---wait-とクロック---clock) を参照してください。
7. **結果を記録する**: CPU、NIC とドライバ、カーネル、コマンド、`wpg bench --json` の出力を残します。`docs/perf.md` のチェックリストを使ってください。

## コアの固定: `--pin-core`

`--pin-core <CORE>` は、送出スレッドを 1 つの CPU コアに固定します (Linux)。スケジューラがスレッドを移動しなくなり、キャッシュが温まったままになります。

- NIC の割り込みを処理していないコアを選びます。
- できれば NIC と同じ NUMA ノードのコアにします。`lscpu` と `/sys/class/net/<if>/device/numa_node` で確認できます。
- そのコアに他の処理を載せません。`isolcpus` を使うか、他のプロセスを `taskset` で別のコアに寄せます。

## バッチサイズとリングの深さ

| オプション | 既定 | 効果 |
|---|---|---|
| `--batch <N>` | `wpg send` は 64、`wpg bench` は 256 | `send_batch` 1 回でバックエンドに渡すフレーム数。大きいほどシステムコールが減りますが、大きすぎるとレート制御の粒度が粗くなります。64、128、256、512 で試します。 |
| `--ring-depth <N>` | 4096 | TX リングのスロット数 (afpacket、afxdp)、またはキューあたりの TX ディスクリプタ数 (dpdk)。深いリングはバーストを吸収しますが、持続レートは上がりません。 |
| `--burst <N>` | | `wpg send` のみ。レート制御の 1 回の許可で連続して送るフレーム数。 |

afpacket のリングと afxdp の UMEM は、全体で `--ring-bytes` / `tx.ring_bytes` (既定 16 MiB) までです。そのため、スロットが 16 KiB の `lo` では実効の深さが 1024 になります。

## メモリの上限

既定値は多くのホストに合っています。引き上げるのは次の場合だけにしてください。どの上限も `wpg.toml` のキーで設定します。[設定リファレンス](../reference/config.md) を参照してください。`tx.*` の上限は、`wpg send` のコマンドラインでも上書きできます。

| キー (既定) | オプション | 上限の対象 | 変えるとき |
|---|---|---|---|
| `tx.prerender_max_bytes` (256 MiB)、`tx.prerender_max_packets` (1 億) | `--prerender-max-bytes`、`--prerender-max-packets` | `--plan auto` では、両方の上限に収まるストリームを送出前にすべて生成します。超えるストリームは送出しながら生成します。 | フィールドをその場で書き換えられないテンプレートは、事前生成のほうが高いレートが出ます。そうしたストリームが上限をわずかに超え、ホストのメモリに余裕があるときに引き上げます。複数のジョブを同時に動かす小さなホストでは引き下げます。 |
| `tx.ring_bytes` (16 MiB) | `--ring-bytes` | ワーカーごとの afpacket TX リング、または afxdp UMEM のメモリ。 | ジャンボフレームや長いバーストで 16 MiB より深いリングが要るときに、`--ring-depth` と合わせて引き上げます。このメモリはロックされるため、`ulimit -l` (systemd では `LimitMEMLOCK`) も引き上げてください。 |
| `server.preview_max` (256) | | 1 回のプレビューで生成できる最大パケット数。 | 1 回のリクエストでストリームの先まで見たいときに引き上げます。サーバはリクエストごとにその数のパケットを生成します。 |
| `server.job_history` (100)、`server.job_history_db` (1000) | | 「ジョブ」画面に表示する終了済みジョブの数と、データベースに残す数。 | 履歴を長く残したいときに引き上げます。 |

## TX リングか `sendmmsg` か: `--no-tx-ring`

afpacket は既定で TPACKET_V3 の TX リングを使います。フレームを共有スロットにコピーし、バッチごとに `send()` を 1 回呼んで送出を始めます。`--no-tx-ring` を付けると、代わりに `sendmmsg` を使います。リングを確保できないときも、wpg は自動で `sendmmsg` に切り替えます。

`lo` では両者の差は数 % です (release ビルドでリング 1.44 Mpps、`sendmmsg` 1.50 Mpps)。ドライバによって結果が変わるので、両方を測ってください。bench のヘッダに、どちらの経路を使っているかが表示されます。

## `--qdisc-bypass`

`--qdisc-bypass` は qdisc 層を通らず、`lo` では約 30% 速くなります。そのトラフィックには tc のシェーピングや netem が効かなくなります。[CML2 での注意点の `--qdisc-bypass`](cml2.md#--qdisc-bypass) を参照してください。

## レート精度: 待ち方 (`--wait`) とクロック (`--clock`)

`wpg send` はトークンバケットで送出間隔を制御します。レート制御の待ち方は `--wait` で選びます。

| `--wait` | 動作 | CPU の使用 |
|---|---|---|
| `hybrid` (既定) | 期限が遠い間はスリープし、最後の 50 マイクロ秒は busy-spin します | 待ち時間に比例して少し |
| `sleep` | スリープのみ | 最小 |
| `spin` | busy-spin のみ | 1 コアを使い切る |
| `busy-poll` | spin しながらバックエンドの後処理も行います。afxdp では completion リングを回収し、ドライバを起こします。`--busy-poll` を付けると、この待ち方が既定になります | 1 コアを使い切る |

wpg は次の 3 つで精度を上げています。

- **タイマスラックの短縮**: スリープを使う待ち方では、送出スレッドのタイマスラックを 50 マイクロ秒から 1 マイクロ秒に下げます (`PR_SET_TIMERSLACK`、Linux)。
- **寝過ごしの補正**: スリープから起きるのがどれだけ遅れたかの移動平均を取り、次のスリープをその分だけ短くします。残りの時間は spin で待ちます。
- **TSC クロック**: `--clock auto` (既定) では、TSC が invariant な x86_64 の CPU で `rdtsc` を直接読みます。invariant かどうかは、CPUID か、Linux の `constant_tsc` と `nonstop_tsc` フラグで判定します。1 回の読み取りが数ナノ秒で済むので、spin の 1 周が短くなり、遅れがおよそ半分になります。`--clock monotonic` を付けると monotonic クロックに戻ります。TSC を使えない環境では、自動で monotonic クロックになります。

`lo` のコンテナでの計測結果です。`docs/perf.md` の「レート制御の精度」から抜粋しました。

| 1 kpps での待ち方 | 平均の遅れ (改善前) | 平均の遅れ (改善後) |
|---|---|---|
| `hybrid` | 74.5 µs | 10–15 µs |
| `sleep` | 62–121 µs | 2–44 µs |

spin を使う待ち方では、遅れの中央値は約 0.1 µs、TSC を使うと 0.03–0.06 µs です。遅れの最大値は数ミリ秒になります。これは共有ホストが vCPU を取り上げるためで、待ち方を変えても消せません。精度が必要なら、`--pin-core` か `--auto-pin` を `isolcpus` と併用してください。

レート制御の挙動:

- **間隔が短いとき**: フレーム間隔が待ちの分解能より短いと、レート制御は複数のフレームをまとめて許可します (`--burst`)。平均レートは目標どおりになりますが、個々のフレーム間隔は揃いません。`--rate ifg=<時間>` を指定すると、バーストは 1 に固定されます。
- **レートが目標に届かないとき**: 経路側が限界です。送出が詰まったあとの追い付きバーストは 10 ms 分までなので、wpg がリンクへ一気に送り出すことはありません。
- **レポート**: `wpg send` の最終レポートに、達成率と遅れ (最大、平均) が出ます。`--json` には `p50_jitter`、`p99_jitter` と、TSC を使ったかを示す `tsc` も含まれます。

## マルチキュー・マルチコア送出: `--workers`

```sh
# 4 キューの NIC に 4 ワーカー。NIC と同じ NUMA ノードのコアに自動で固定
wpg bench --backend afxdp -i ens3 --workers 4 --auto-pin
wpg send tpl.wpg.yaml -i ens3 --backend afpacket --qdisc-bypass --workers 4 --pin-cores 2,3,4,5
```

`--workers N` は N 個の送出ワーカーを起動します。ワーカーはそれぞれ専用のスレッドとバックエンドのインスタンスを持ち、ストリームとレートの 1/N を受け持ちます。たとえば `--rate 1Mpps --workers 4` なら、1 ワーカーあたり 250 kpps です。カウンタは合算され、最終レポートにワーカーごとの内訳が出ます。`pcap` と `pcapfile` は 1 ワーカーのみです。

ワーカーとキューの対応は、バックエンドごとに異なります。

| バックエンド | ワーカーごとに持つもの | キューの割り当て |
|---|---|---|
| `afxdp` | ソケットと UMEM | ワーカー `i` は NIC のキュー `--queue` + `i` に bind します。キューは `ethtool -L <if> combined N` で用意します。[AF_XDP](dpdk-afxdp.md#af_xdp) を参照してください。 |
| `dpdk` | 共有ポートの TX キュー | ポートを `--queue` + N 本の TX キューで設定し、ワーカー `i` は TX キュー `--queue` + `i` で送ります。mbuf プールは NIC の NUMA ソケットに置きます。[DPDK](dpdk-afxdp.md#dpdk) を参照してください。 |
| `afpacket` | ソケットと TX リング | キューは直接選べません。カーネルが送出 CPU からキューを決めます。XPS (`/sys/class/net/<if>/queues/tx-<n>/xps_cpus`) を設定していれば、カーネルはその対応表に従います。XPS がなく `--qdisc-bypass` を付けた場合は、CPU 番号をキュー数で割った余りがキュー番号になります。ワーカーを別々のコアに固定すると、別々のキューに分散します。 |

## NUMA を考慮した配置: `--auto-pin`

- `--auto-pin` は、ワーカーを NIC の NUMA ノード (`/sys/class/net/<if>/device/numa_node`) のコアに順に固定します。
- 使うのは、プロセスに許可されたコア (`taskset`、cgroup の cpuset) だけです。コア 0 は割り込みや雑務が集まりやすいので、最後に回します。
- 仮想 NIC や 1 ノードのマシンのように NUMA 情報がない環境では、許可されたコアを順に使います。
- `--pin-cores` を指定すると、`--auto-pin` より優先されます。
- ワーカーはコアに固定されたあとでフレームバッファを確保します。そのため、Linux の first-touch によって、メモリはそのコアのノードに置かれます。
- afxdp の UMEM は NIC のノードに割り当てます (`mbind(MPOL_PREFERRED)`)。backend 行に `NUMA node N` と表示されます。
- TX 完了の割り込みも、同じノードのコアに寄せてください。[IRQ アフィニティと CPU governor](#irq-アフィニティと-cpu-governor) を参照してください。

## IRQ アフィニティと CPU governor

- **割り込み**: NIC の割り込みは `grep <if> /proc/interrupts` で探し、`echo <mask> | sudo tee /proc/irq/<n>/smp_affinity` で固定します。手動で固定するときは `irqbalance` を止めます。送出スレッドと TX 完了の割り込みは、同じ NUMA ノードに置きます。同じコアである必要はありません。
- **governor**: `performance` にします: `sudo cpupower frequency-set -g performance`。VM では governor をホストが制御するため、CML2 ホストの管理者に確認してください。
- **レイテンシのスパイク**: 深い C-state を無効にし、固定したコアの SMT 兄弟コアに負荷を載せないようにします。

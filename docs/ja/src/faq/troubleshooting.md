# FAQ / トラブルシュート

まず `wpg doctor` を実行してください。権限、インタフェース、カーネル、hugepages、Npcap / libpcap を確認し、fail のチェックごとに対処方法を表示します。

```sh
wpg doctor            # 1 チェック 1 行
wpg doctor --json     # スクリプト向けの同じ内容
```

fail のチェックがあると、終了ステータスは 0 以外になります。

## `wpg doctor` のチェック

各チェックの結果は `ok`、`warn`、`fail`、`skip` (この OS では対象外) のいずれかです。

| チェック id | 満たさない場合 | 意味と対処 |
|---|---|---|
| `caps.raw_socket` | fail | プロセスが raw ソケットを開けること。Linux では `CAP_NET_RAW` か root が必要です。macOS では `/dev/bpf*` へのアクセス権が必要です。Windows では、Npcap が管理者専用モードの場合だけ管理者のターミナルが必要です。[権限設定](../getting-started/permissions.md) を参照してください。 |
| `iface.any_up` | warn | loopback 以外のインタフェースが carrier 付きで up になっていること。ケーブルやリンクを確認してください。 |
| `kernel.af_xdp` | warn | カーネルが 5.10 以降であること。AF_XDP バックエンドに必要です。 |
| `kernel.tpacket_v3` | warn | カーネルが 3.2 以降であること。それより古いカーネルでは、`afpacket` は `sendmmsg` にフォールバックします。 |
| `hugepages` | warn | hugepages が設定されていること。DPDK バックエンドでだけ必要です。 |
| `npcap` | fail または warn | Windows のみ。Npcap がインストールされ、`wpcap.dll` が `System32\Npcap` か `System32` にあること。Npcap は <https://npcap.com/#download> からインストールしてください。 |
| `backend.pcap` | fail | Windows / macOS のみ。この `wpg` に `pcap` バックエンドが組み込まれていること。この 2 つの OS では、`pcap` バックエンドでしか送信できません。Windows では、`.\scripts\setup.ps1` で Npcap SDK を入れてから、`scripts\build.ps1` を実行し直します。[Windows へのインストール](../getting-started/install-windows.md) を参照してください。macOS では `scripts/build.sh` を実行し直します。 |
| `pcap_lib` | warn | libpcap が見つかること。`pcap` バックエンドに必要です。Windows と、バックエンドを組み込んでいない場合は skip になります。 |
| `webui.embedded` | warn | このバイナリに Web UI が組み込まれていること。組み込まれていない場合、`wpg serve` は仮のページを表示します。`scripts/build.sh` (Windows は `scripts\build.ps1`) を実行し直してください。 |

## 送信

### 送信が「permission denied」で拒否される

raw フレームの送信には権限が必要です。`wpg doctor` を実行し、`caps.raw_socket` の行に表示されたコマンドを実行してください。Linux では次のようなコマンドです。

```sh
sudo setcap cap_net_raw,cap_net_admin+eip /path/to/wpg
```

capability はバイナリを置き換えると失われるため、ビルドやアップグレードのたびに付与し直してください。[権限設定](../getting-started/permissions.md) を参照してください。

### 目標レートに届かない

| 症状 | 原因と対処 |
|---|---|
| `average` が目標を下回り、`dropped` が多い | バックエンドが追い付いていません。`--burst` を上げる、`afpacket` で `--qdisc-bypass` を付ける、`--workers` を増やす (1 ワーカー = 1 コア) のいずれかを試してください。[性能チューニング](../operations/tuning.md) を参照してください。 |
| `--rate 50%` が `Cannot determine the link speed` で失敗する | % 指定には、リンク速度の分かるインタフェースが必要です。`lo` にはリンク速度がありません。`1Gbps` などの絶対値を指定してください。 |
| `null` バックエンドの `unlimited` で非常に高いレートが出る | この値は wpg がフレームを作る速さです。ネットワークのレートではありません。 |

### 送信せずにテンプレートを確認する

| コマンド | 結果 |
|---|---|
| `wpg render FILE -o out.pcapng` | フレームを pcapng ファイルに書き出します。 |
| `wpg send FILE --backend pcapfile -i out.pcapng` | レート制御を含む送信処理を実行し、pcapng ファイルに書き出します。 |
| `wpg send FILE --backend null -i lo` | フレームを作って数え、破棄します。 |

Web UI では、新しいジョブのフォームで **送出せずファイルに書き出す** をオンにします。

## テンプレート

### 送信前にテンプレートのエラーを見つける

```sh
wpg template lint FILE
```

`lint` は、未知のフィールド、範囲外の値、ジェネレータの書式誤り、長さやチェックサムの不一致を報告します。`templates/malformed/` のように意図的に壊したテンプレートは警告 (`diag-*`) が出るだけで、送信はできます。

### インポートしたテンプレートは元のキャプチャと同じか

同じです。`wpg import` の後に `wpg render` を実行すると、キャプチャをバイト単位で再現します。タイムスタンプだけは、wpg が付け直すため異なります。次のコマンドで確認できます。

```sh
diff <(tshark -r a.pcapng -x) <(tshark -r b.pcapng -x)
```

### Wireshark でフレームを確認する

テンプレートを書き出して Wireshark で開くか、`tshark -r out.pcapng -V` を実行します。wpg が計算したチェックサムは `[correct]` と表示されます。

開発者は、`WPG_TSHARK=1 cargo test -p wpg-golden-tests -- --ignored` で golden pcap を tshark と突き合わせられます。

## 言語

### 表示言語が意図と違う

| 対象 | 言語の決まり方 |
|---|---|
| Web UI | ヘッダの言語メニュー、または **設定** |
| CLI | 環境変数 `LC_ALL`、`LC_MESSAGES`、`LANG` (この順に優先) |
| API | `Accept-Language` ヘッダ |

翻訳のない文字列は英語で表示されます。翻訳を追加する手順は [i18n 文字列の追加手順](../dev/add-i18n.md) を参照してください。

## 問題を報告する

ここにない問題は、`wpg doctor --json` の出力を添えて issue で報告してください。

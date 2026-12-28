# wpg — web-packet-generator

[English](README.md) | **日本語**

[![CI](https://github.com/SeiyaFunaokaJP/web-packet-generator/actions/workflows/ci.yml/badge.svg)](https://github.com/SeiyaFunaokaJP/web-packet-generator/actions/workflows/ci.yml)
[![Security audit](https://github.com/SeiyaFunaokaJP/web-packet-generator/actions/workflows/audit.yml/badge.svg)](https://github.com/SeiyaFunaokaJP/web-packet-generator/actions/workflows/audit.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#ライセンス)

wpg は、Web GUI でパケットを組み立て、高レートで送信してネットワーク機器や構成を検証するツールです。パケットエンジン、
サーバー、WASM フロントエンドまですべて Rust で実装しています。Web UI は `wpg` バイナリに組み込まれているため、
実行ファイル 1 つで動作します。

![パケットビルダーで Ethernet / IPv4 / UDP を組み、送信元アドレスに範囲を指定する様子](docs/ja/src/images/builder.gif)

- **幅広いプロトコル対応**: IS-IS や CLNP などの OSI 系を含む 180 以上のプロトコル。
- **高速な送信**: AF_PACKET、AF_XDP、DPDK に対応。
- **GUI と共有できるテンプレート**: 誰でも同じ検証を再現できます。

> **ステータス: リリース前 (0.x)。** マイルストーン M0〜M11 (エンジン、送信と受信、サーバー、GUI、テンプレート、
> P0〜P2 プロトコル、デプロイ、ドキュメント) は実装済みで、v1.0 のリリース判定 (M12) を進めています。
> 物理 NIC での AF_XDP zero-copy と DPDK、および CML2 は実機で未確認です。[ROADMAP.ja.md](ROADMAP.ja.md) と
> [CHANGELOG.md](CHANGELOG.md) を参照してください。

wpg は、自分が所有するか、試験を許可されたネットワークと機器でだけ使ってください。
このページの「法的注意・利用上の責任」を参照してください。

## クイックスタート

リリースバイナリはまだ公開していないため、ソースからビルドします。必要なのは [rustup](https://rustup.rs) と
このリポジトリのクローンです。

Linux / macOS:

```sh
./scripts/setup.sh                 # --just を付けるとタスクランナー just も入れる
./scripts/build.sh --release       # または: just release
./target/release/wpg serve
```

Windows (PowerShell)。送信に必要な [Npcap](https://npcap.com/#download) もインストールしてください。

```powershell
.\scripts\setup.ps1                # -Just を付けるとタスクランナー just も入れる
.\scripts\build.ps1 -Release       # または: just release
.\target\release\wpg.exe serve
```

<http://127.0.0.1:8080> を開いて管理パスワードを設定すると、パケットの作成と送信を始められます。

コマンドラインでは、同梱テンプレートをファイルに書き出してから、検証用インタフェースに送信します。Linux / macOS の例:

```sh
./target/release/wpg render templates/examples/arp-sweep.wpg.yaml -o arp.pcapng   # 権限は不要
./target/release/wpg ifaces                                                       # インタフェースの一覧
./target/release/wpg send templates/examples/arp-sweep.wpg.yaml -i eth1 --rate 1000pps
```

送信には権限が必要です。不足しているものと対処方法は `wpg doctor` で確認できます。

| OS | 送信に必要なもの |
|---|---|
| Linux | root で実行、または `sudo setcap cap_net_raw,cap_net_admin+eip ./target/release/wpg` |
| macOS | `sudo` で実行、または `/dev/bpf*` へのアクセス権 |
| Windows | Npcap。管理者のターミナルが必要なのは、Npcap を管理者専用モードで入れた場合だけです。 |

ビルドについての補足:

- セットアップスクリプトは、バージョンを固定した Rust ツールチェーンと WASM ターゲット、[trunk](https://trunkrs.dev)、
  Windows では Npcap SDK を入れます。自分で入れる必要のあるシステムパッケージも表示します。
- `./scripts/run.sh` (Windows: `.\scripts\run.ps1`) は、ビルドとサーバーの起動をまとめて実行します。
- Linux は AF_PACKET で送信するため、ライブラリの追加は不要です。macOS と Windows は libpcap / Npcap で送信し、
  ビルドスクリプトがこのバックエンドを自動で組み込みます。
- ホットリロード付きで開発するには、`just run` または `./scripts/run.sh --dev` を使います
  (`cargo install cargo-watch --locked` が必要)。

そのほかの動かし方:

- **SSH 経由で Linux の検証ホストに入れる**: `scripts/deploy.sh` を実行します。Windows では `scripts\deploy.bat` を
  ダブルクリックします。スクリプトがホスト上で wpg をビルドし、サービスとして登録します。
  [デプロイ](docs/ja/src/operations/deploy.md) を参照してください。
- **Linux ホストの Docker で動かす**: `WPG_PASSWORD='change me' docker compose up -d --build`。
  [Docker で動かす](docs/ja/src/getting-started/docker.md) を参照してください。

[インストール方法を選ぶ](docs/ja/src/getting-started/overview.md) で各方法を比較でき、OS ごとの詳しい手順にも進めます。

## 主な機能

- 180 以上のプロトコル: Ethernet、VLAN、IPv4/IPv6、TCP/UDP、ルーティング (OSPF、BGP、IS-IS)、OSI (CLNP、ES-IS)、
  MPLS / SR / SRv6、トンネル、タイミング / OAM、アプリケーション
  ([プロトコルリファレンス](docs/ja/src/reference/protocols.md))
- 長さ、チェックサム、次ヘッダの自動計算。手動で上書きして、意図的に不正なパケットも作れます
- フィールドジェネレータ (range / list / random / counter / file / expr)。1 つのテンプレートから大量のフレームを生成します
- ブラウザ上での即時プレビュー (`wpg-core` を WASM にコンパイルし、サーバーと共有)
- 共有用の YAML テンプレート (`.wpg.yaml`) とバンドル (`.wpgbundle`)、pcap / pcapng のインポート
- レート制御 (pps、bps、回線速度の %)、バースト、マルチキュー・マルチコア送信、リアルタイム統計
- tcpdump 形式のフィルタ付き受信カウンタ、シグネチャによるロス / 順序 / 遅延の検証、pcapng 保存
- OpenAPI 付き REST API、パスワード認証 (argon2id)、任意で TLS
- 宣言的なプロトコル定義。1 つの定義から、合成、解析、GUI、ドキュメントを生成します
- UI とメッセージは日本語、英語、中国語 (簡体字 / 繁体字)、韓国語、ドイツ語、フランス語、スペイン語に対応。
  マニュアルは日本語と英語です。

v1 で対象外とするもの: キャプチャと解析のツール (Wireshark の代替ではありません)、TCP ハンドシェイクの完走などの
ステートフルなセッション、攻撃ツール用途への最適化。

## アーキテクチャ

```
┌──────────────────────────────────────────────────────────────┐
│ Browser (WASM: Leptos)                                       │
│  パケットビルダー GUI、テンプレート管理、ジョブ、統計、i18n      │
└───────────────▲──────────────────────────────▲───────────────┘
                │ REST (JSON)                  │ WebSocket (統計/ログ)
┌───────────────┴──────────────────────────────┴───────────────┐
│ wpg-server (axum + tokio) … 単一バイナリ、静的資産埋め込み      │
│  認証、テンプレート CRUD、ジョブ管理、OpenAPI                  │
├──────────────────────────────────────────────────────────────┤
│ wpg-core (pure Rust, WASM でもビルド可)                        │
│  プロトコル定義エンジン、合成/解析、ジェネレータ                 │
├──────────────────────────────────────────────────────────────┤
│ wpg-tx (TxBackend trait)                                     │
│  pcap/Npcap | AF_PACKET | AF_XDP | DPDK | pcap ファイル出力    │
└──────────────────────────────────────────────────────────────┘
```

workspace の crate: `wpg-core`, `wpg-protocols`, `wpg-tx`, `wpg-rx`, `wpg-template`, `wpg-i18n`,
`wpg-server`, `wpg-cli`（バイナリ `wpg`）, `wpg-web`。

## 送信バックエンド

| バックエンド | OS | 期待性能 | 備考 |
|---|---|---|---|
| `pcap` (libpcap / Npcap / BPF) | Win / mac / Linux | 〜数十万 pps | 全 OS 共通のフォールバック |
| `afpacket` (TPACKET_V3 + `sendmmsg`) | Linux | 〜1–3 Mpps/core | CML2 上 Ubuntu (virtio) の主経路。CAP_NET_RAW 必要 |
| `afxdp` | Linux 5.10+ (`--features afxdp`) | 〜数 Mpps/core | zero-copy はドライバ対応要。zero-copy / copy 自動 (zero-copy は実機未確認) |
| `dpdk` | Linux | 10 Mpps+/core | `--features dpdk`、DPDK 24.11 LTS（23.11 も可）。確認済みは仮想デバイスのみ |
| `pcapfile` | 全 | — | 送信せず pcapng に書き出す (ドライラン、CI) |
| `null` | 全 | — | ベンチ・テスト用 |

最低対応 OS: Windows 10 21H2、macOS 12、Ubuntu 20.04 (glibc 2.31)。Windows は Npcap だけで送信するため、
GUI での低〜中レートの利用に向いています。

## ドキュメント

マニュアルは <https://seiyafunaokajp.github.io/web-packet-generator/> で、日本語と英語で公開しています。
インストール、チュートリアル、プロトコル / CLI / API / 設定のリファレンス、運用、開発者ガイドを収録しています。

ソースは [`docs/ja`](docs/ja/src/SUMMARY.md) と [`docs/en`](docs/en/src/SUMMARY.md) の mdBook です。ローカルでは
`just docs` でビルドします (`cargo install mdbook --locked` が必要)。

## ロードマップ

M0〜M12 のマイルストーンと進捗は [ROADMAP.ja.md](ROADMAP.ja.md) にあります。詳細仕様は [`docs/spec/`](docs/spec/README.md)、
設計上の決定事項は [`docs/adr/`](docs/adr/README.md) にあります。変更履歴は [CHANGELOG.md](CHANGELOG.md) にあります。

## 法的注意・利用上の責任

wpg は **ネットワーク検証ツール** です。**自身が所有する、または明示的にテストを許可されたネットワーク・機器
（隔離されたラボ・検証環境など）でのみ** 使用してください。本番ネットワークや第三者のシステムに対する
細工パケットや大量送信は、サービス障害を引き起こす可能性があり、違法となる場合があります。攻撃用途を想定した
設計・最適化はしていません。**本ソフトウェアの使用に関する責任はすべて利用者にあります。** 作者および
コントリビューターは、損害や誤用について一切責任を負いません（各ライセンスの無保証条項も参照）。

## コントリビュート

[CONTRIBUTING.ja.md](CONTRIBUTING.ja.md)（[English](CONTRIBUTING.md)）と
[行動規範](CODE_OF_CONDUCT.md) を参照してください。

## ライセンス

以下のいずれかを選択して利用できます。

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) または <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) または <http://opensource.org/licenses/MIT>)

### コントリビューション

明示的に別段の表明をしない限り、Apache-2.0 ライセンスで定義される、本プロジェクトへの取り込みを意図して
あなたが提出したコントリビューションは、追加の条件なしに上記のデュアルライセンスで提供されるものとします。

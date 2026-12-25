# crate 構成

リポジトリは Cargo workspace です。クレートは `crates/` にあります。`crates/` と同じ階層には次のディレクトリがあります。

| ディレクトリ | 内容 |
|---|---|
| [`locales/`](add-i18n.md) | ユーザーに見える文字列 |
| `templates/` | サンプルテンプレート |
| `tests/` | golden pcap のテスト (`wpg-golden-tests` クレート) |
| `docs/` | ドキュメント |
| `e2e/` | Web UI の E2E テスト |

## クレート一覧

| クレート | 役割 | wasm32 |
|---|---|---|
| `wpg-core` | プロトコル定義 IR、パケットの合成・解析、フィールドジェネレータ、lint 診断 (`diag::keys`)。OS 非依存 | ○ |
| `wpg-protocols` | 組み込みプロトコル定義 (Ethernet 〜 IS-IS / CLNP)。Rust マクロで `wpg-core` の IR にコンパイルする | ○ |
| `wpg-i18n` | Fluent ベースの i18n (ja / en / zh-CN / zh-TW / ko / de / fr / es)。`locales/<lang>/main.ftl` を `include_str!` で埋め込む | ○ |
| `wpg-template` | テンプレートファイル形式 (`.wpg.yaml` / JSON)、スキーマのバージョン管理と (デ)シリアライズ | |
| `wpg-tx` | 送信バックエンド (`null`、`pcap`、AF_PACKET、AF_XDP、DPDK)。どれも `TxBackend` トレイトを実装する | |
| `wpg-rx` | 受信バックエンド (`null`、`pcapfile`、AF_PACKET、`pcap`)、キャプチャフィルタ、カウンタ、シグネチャ検証 (損失・順序逆転・重複・遅延) | |
| `wpg-sys` | OS の情報: ネットワークインタフェース、権限、カーネル、hugepages、Npcap / libpcap 検出、`doctor` チェック | |
| `wpg-log` | ロギング設定: tracing サブスクライバ (pretty / JSON)、ローテーションログ、ライブ配信用のブロードキャストシンク | |
| `wpg-snmp` | SNMP ツールが使う SNMP マネージャ: v1 / v2c / v3 クライアント、トラップ受信、MIB パーサ | |
| `wpg-dhcp` | テストネットワーク向けの DHCPv4 / DHCPv6 サーバとルータ広告 | |
| `wpg-server` | Web UI を組み込んだ axum の HTTP / WebSocket サーバ | |
| `wpg-cli` | コマンドライン (`serve`、`send`、`render`、`import`、`template`、`doctor` など)。`wpg` バイナリをビルドする | |
| `wpg-web` | Leptos (CSR) の Web UI。Trunk で WASM にコンパイルする | ○ |
| `dpdk-sys` | DPDK (24.11 / 23.11 LTS) の生の FFI。bindgen で生成する。`rte_errno` と、`rte_eth_tx_burst` や `rte_pktmbuf_alloc` などのインライン関数は、C の shim (`wpg_` 接頭辞) で包む。`link` feature がないと空のクレートになる。`link` は `wpg-tx` の `dpdk` feature が有効にする。ADR-0004 を参照 | |
| `wpg-testutil` | テスト補助: pcap / pcapng の読み書き、16 進ヘルパー、golden ファイルの突合 (非公開) | |

`tests/` の `wpg-golden-tests` クレートには、golden pcap のバイト突合と tshark 突合があります (`cargo test -p wpg-golden-tests`)。

## wasm32 制約

Web UI は `wpg-core`・`wpg-protocols`・`wpg-i18n`・`wpg-web` をブラウザで動かします。そのため、この 4 クレートは `wasm32-unknown-unknown` でもビルドできなければなりません。ファイル I/O、スレッド、OS 依存のクレートは使わないでください。CI と `just check-wasm` が次のチェックを実行します。

```sh
cargo check -p wpg-core -p wpg-protocols -p wpg-i18n --target wasm32-unknown-unknown
```

`wpg-tx`、`wpg-rx`、`wpg-sys` など、ネットワークや OS に触れるクレートはネイティブ専用です。合成・解析のロジックは、置けるなら OS 非依存の `wpg-core` に置いてください。

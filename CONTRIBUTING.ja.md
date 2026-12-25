# wpg へのコントリビュート

[English](CONTRIBUTING.md) | **日本語**

最初に[行動規範](CODE_OF_CONDUCT.md)をお読みください。ロードマップは [ROADMAP.ja.md](ROADMAP.ja.md)、仕様は
[`docs/spec/`](docs/spec/README.md) にあります。

## 開発環境を用意する

1. [rustup](https://rustup.rs) をインストールします。
2. `./scripts/setup.sh --just` (Windows: `.\scripts\setup.ps1 -Just`) を実行します。
3. `just release && ./target/release/wpg serve` を実行し、<http://127.0.0.1:8080> を開きます。

セットアップスクリプトは、`rust-toolchain.toml` で固定したツールチェーン、WASM ターゲット、`scripts/versions.env` で
固定したバージョンの trunk、`just` を入れます。Windows では Npcap SDK も入れます。最後に、自分で入れる必要のある
システムパッケージを表示します。

任意のツール: `cargo install cargo-watch cargo-deny cargo-audit mdbook --locked` (`just run`、`just deny`、`just audit`、
`just docs` で使います)。

## よく使うレシピ

作業中は `just check`、PR を出す前は `just ci` を実行してください。全レシピは `just --list` で確認できます。

| レシピ | 内容 |
|---|---|
| `just setup` | ビルドツールを入れる |
| `just build` / `just release` | フロントエンド (trunk) と `wpg` バイナリをビルドする (デバッグ / 最適化) |
| `just run` | ホットリロード付きの開発サーバ (`trunk serve` + `cargo watch`) |
| `just check` | 作業中の高速チェック: フォーマット、WASM ビルド、default-members の clippy、コアクレートのテスト |
| `just ci` | PR に必要なチェック一式: `fmt-check`、`lint`、`check-wasm`、`test` |
| `just test` | `cargo test --workspace --no-fail-fast` |
| `just e2e` | 実際の `wpg serve` に対する Web UI の Playwright テスト ([e2e/README.md](e2e/README.md)) |
| `just fmt` / `just fmt-check` | フォーマットする / フォーマットを確認する |
| `just lint` | `cargo clippy --workspace --all-targets -- -D warnings` |
| `just check-wasm` | `wpg-core`、`wpg-protocols`、`wpg-i18n` が `wasm32-unknown-unknown` でビルドできることを確認する |
| `just golden-update` | `tests/golden/*.hex` と `*.pcap` を再生成する (コミット前に差分を確認) |
| `just tshark` | golden pcap を Wireshark と突合する (tshark が必要) |
| `just audit` / `just deny` | `cargo audit` / `cargo deny check` |
| `just docs-gen` | ドキュメントのリファレンスの章をコードから再生成する |
| `just docs` | mdBook のドキュメントをビルドする |
| `just clean` | ビルド成果物を削除する |

レシピは Linux / macOS / Windows で動きます。Windows では PowerShell で動き、`scripts\*.ps1` を呼びます。
CI は同じチェックを 3 つの OS で実行します。CI では `cargo deny`、`cargo audit`、セットアップ / ビルドスクリプトも確認します。

## コミットと PR

- [Conventional Commits](https://www.conventionalcommits.org) を使います: `feat(core): ...`、`fix(tx): ...`、
  `docs: ...`、`ci: ...`、`chore: ...`。scope は `wpg-` を除いたクレート名です。
- 1 つの PR は 1 つの論理的な変更にします。ROADMAP.ja.md のマイルストーンか issue を参照してください。
- テストを追加してください。プロトコルには golden pcap が必要です。可能なら `tshark -V` とも突合します。
- ドキュメントも更新してください。ROADMAP.ja.md のチェックは、項目が完全に終わったときだけ付けます。
- レビューコメントが付いたあとは force-push しないでください。コミットはマージ時に squash されます。
- `docs/adr/` の決定事項を変えるときは、新しい ADR を追加します。

## プロトコルの追加

開発者ガイドの[プロトコルの追加手順](docs/ja/src/dev/add-protocol.md)に従ってください。最低限、次が必要です。

- `wpg-protocols` の定義
- 名称とフィールド説明の Fluent 文字列
- サンプルテンプレート
- golden pcap とテスト

そのあと `just docs-gen` を実行し、再生成されたリファレンス (プロトコル、CLI、API、設定、テンプレートスキーマ) を
コミットします。リファレンスが古いままだとテストが失敗します。

## 国際化 (i18n)

- サーバ、CLI、Web UI に**ユーザー向けの文字列を直書きしないでください**。エラーメッセージも同じです。
  Fluent のキーを使います。
- すべてのキーを `locales/*/main.ftl` の**全言語** (ja / en / zh-CN / zh-TW / ko / de / fr / es) に入れてください。
  抜けは `cargo test -p wpg-i18n` が検出し、CI が失敗します。
- 文字列や言語を追加する手順は、開発者ガイドの [i18n 文字列の追加手順](docs/ja/src/dev/add-i18n.md)にあります。

## ライセンスと DCO

本プロジェクトは MIT OR Apache-2.0 のデュアルライセンスです。明示的な別段の表明がない限り、Apache-2.0 で
定義される、本プロジェクトへの取り込みを意図して提出されたコントリビューションは、追加条件なしに同じデュアル
ライセンスで提供されるものとします。

コントリビューションを提出すると、自分で作成したもの、またはこのライセンスで提出する権利を持つものであると
表明したことになります ([Developer Certificate of Origin](https://developercertificate.org/) の趣旨)。
コミットには `git commit -s` で sign-off を付けてください (`Signed-off-by: Your Name <you@example.com>`)。

## 責任ある利用

wpg は、自分が所有するネットワーク、または許可を得たネットワークを検証するためのツールです。攻撃ツール化を
目的とする変更は受け付けません。

# リリース手順

## バージョン

ワークスペースのバージョンは 1 つで、`Cargo.toml` の `[workspace.package] version` です。各クレートは `version.workspace = true` を使います。バージョンは[セマンティックバージョニング](https://semver.org/lang/ja/)に従います。v1.0 までは破壊的変更がありえます。

## リリース判定 (ゲート)

タグを打つ前に、次のすべてが通ることを確認します。普段のプッシュ前のチェックに、プロトコルとセキュリティのチェックが加わります。

```sh
# プッシュ前のチェック (just ci)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-fail-fast
cargo check -p wpg-core -p wpg-protocols -p wpg-i18n --target wasm32-unknown-unknown

# プロトコル: golden pcap と tshark 突合 (just tshark)
cargo test -p wpg-golden-tests
WPG_TSHARK=1 cargo test -p wpg-golden-tests -- --ignored

# セキュリティ (just audit / just deny)
cargo audit
cargo deny check
```

[ROADMAP.ja.md](https://github.com/SeiyaFunaokaJP/web-packet-generator/blob/main/ROADMAP.ja.md) の v1.0 リリース判定 (M12) では、これに加えて次を満たします。

- P0 と P1 の全プロトコルで、golden pcap と tshark 突合が通る。
- 3 つの OS すべてで、ビルド、起動、pcap バックエンドでの送信を確認している。
- Web UI の E2E テスト (`just e2e`) が通り、どの言語にもキーの抜けがない (`cargo test -p wpg-i18n`)。
- UI を変えたときは、`docs/{ja,en}/src/images/` のスクリーンショットとビルダーの GIF を `just screenshots` で再生成している。画像はコミット前に確認する。
- ドキュメントが ja と en でそろっていて、`docs/build.sh` が通る。
- `CHANGELOG.md` を更新している。

## 手順

1. 上のゲートをすべて通します。
2. `CHANGELOG.md` の **Unreleased** の項目を、新しいバージョンの節 (`## [X.Y.Z] - YYYY-MM-DD`) に移します。前回のタグ以降で抜けている変更は、Conventional Commits から補います。テンプレートスキーマ、データベース、設定の変更など、アップグレード時の注意も書きます ([アップグレード](../operations/upgrade.md))。
3. `Cargo.toml` のワークスペースバージョンと、`[workspace.dependencies]` にある内部の `wpg-*` の `version` を上げます。`cargo check` で `Cargo.lock` を更新します。
4. `release: vX.Y.Z` でコミットし、注釈付きタグ `vX.Y.Z` を打ちます (`git tag -a vX.Y.Z -m "wpg X.Y.Z"`)。
5. タグをプッシュします (`git push origin vX.Y.Z`)。`.github/workflows/release.yml` がアーカイブをビルドし、`SHA256SUMS` を書き、自動生成のノートを付けて GitHub Release を作成します。
6. GitHub でリリースノートを編集します。

ハイフンを含むタグ (`v1.0.0-rc.1`) はプレリリースになります。タグがワークスペースのバージョンと一致しないと、`scripts/release.sh` が失敗します。

### リリースせずにパイプラインを試す

次の 2 つの場合、ワークフローは何も公開せずにアーカイブをビルドしてテストし、ワークフローの artifact として残します。

- ワークフローを手動で実行したとき (`workflow_dispatch`)。
- PR がパッケージングに関わるファイルを変えたとき: `scripts/release.sh`、`scripts/smoke-archive.sh`、`scripts/build.ps1`、`packaging/`、Docker のファイル、ワークフロー自身、Npcap の読み込みコード。

## バイナリ配布

リリースは `.github/workflows/release.yml` が 3 段階でビルドします。

1. ターゲットごとのランナーで、`scripts/release.sh` がビルドし、`scripts/smoke-archive.sh` が確認します。
2. 別のジョブが、それぞれの OS でアーカイブを試します ([CI で確認していること](#ci-で確認していること))。
3. ほかのジョブがすべて通ると、最後のジョブが、全アーカイブと `SHA256SUMS` を付けた GitHub Release を公開します。

ワークフローは trunk のバージョンを固定しています。同じタグを再実行しても、同じ Web UI がビルドされます。

### ターゲット

| アーカイブ | ランナー | feature | 補足 |
|---|---|---|---|
| `wpg-<ver>-x86_64-unknown-linux-gnu.tar.gz` | `ubuntu-22.04` | (なし) | glibc 2.35 でリンクするので、Ubuntu 22.04 / Debian 12 以降で動きます。`afpacket` で送信するので libpcap は不要です |
| `wpg-<ver>-aarch64-apple-darwin.tar.gz` | `macos-14` | `pcap` | Apple シリコン。libpcap は macOS に標準で入っています |
| `wpg-<ver>-x86_64-apple-darwin.tar.gz` | `macos-14` (クロス) | `pcap` | Intel Mac |
| `wpg-<ver>-x86_64-pc-windows-msvc.zip` | `windows-latest` | `pcap` | Npcap が無くても起動します。送信には Npcap が必要です |

各アーカイブには、Web UI を組み込んだ `wpg` または `wpg.exe`、`README.md`、`README.ja.md`、`CHANGELOG.md`、2 つのライセンス、`templates/`、`packaging/` (systemd、launchd、Windows サービスのサンプル) が入ります。

- **`pcap` feature。** macOS と Windows は libpcap か Npcap でしか送信できないので、この 2 つのバイナリは `pcap` を付けてビルドします。
- **Npcap SDK。** Windows 向けでは、`release.sh` が `wpcap.lib` をリンクするために Npcap SDK をダウンロードします。SDK のバージョンと SHA-256 はスクリプトで固定し、ダウンロードしたファイルは `target/` にキャッシュします。SDK は同梱しません。
- **Npcap なしでの起動。** `wpg.exe` は `wpcap.dll` を遅延ロードします (`crates/wpg-cli/build.rs`)。Npcap のないマシンでも、`wpg.exe` は起動し、`wpg doctor` も実行できます。
- **署名。** バイナリには**署名も公証もしていません** ([署名](#署名))。

### CI で確認していること

| ジョブ | 確認内容 |
|---|---|
| `build (<target>)` | `scripts/smoke-archive.sh`: `.sha256` ファイル、アーカイブの中身、`wpg --version`、`wpg doctor --json`、`wpg render`、`wpg serve` が `/api/health` に応答し組み込みの UI を返すこと (クロスビルドの Intel macOS 版は中身のみ) |
| `macOS (launchd, pcap)` | Apple シリコン版のアーカイブと launchd デーモンを [サービスとして動かす](../operations/services.md) のとおりに入れて `/api/health` を確認し、削除する。続けて `feth` ペアの片側で `--backend pcap` により 16 フレーム送信し、もう片側で `wpg capture --backend pcap` により受信する |
| `Windows (scheduled task, no Npcap)` | `wpg doctor` が `npcap` チェックを失敗にすること、`wpg send --backend pcap` がクラッシュせずに「Npcap is not installed」で止まること、`packaging\windows\wpg-service.ps1` でタスクを登録・起動 (`/api/health` で確認)・停止・削除できること、`C:\ProgramData\wpg` と `wpg.toml` を `BUILTIN\Users` が読めないこと |
| `Windows (build.ps1)` | Npcap SDK を `C:\Npcap-SDK` に置いて (`pcap` が自動で付く) `scripts\build.ps1` を実行し、できたバイナリを動かす |
| `Docker (compose)` | `docker compose up --build --wait`、コンテナの `/api/health` と `wpg doctor` |

Npcap 経由の送信は CI では確認していません。サイレントインストールできるのは Npcap の OEM 版だけで、ランナーには無人でインストールできないためです。リリース前に、Windows の実機で送信を手動で確認してください。

### ローカルでアーカイブを作る

```sh
scripts/release.sh                                    # ホストのターゲット、dist/ に出力
scripts/release.sh --target x86_64-apple-darwin       # クロスターゲット (そのリンカ / SDK が必要)
scripts/release.sh --skip-frontend --features pcap    # crates/wpg-web/dist を再利用
scripts/smoke-archive.sh dist/wpg-*.tar.gz            # または: just smoke-archive <archive>
scripts/release.sh --checksums dist                   # dist/ のすべての SHA256SUMS
```

- `--skip-frontend` を付けない限り、`release.sh` には `trunk` が必要です (`cargo install trunk --locked`)。
- `crates/wpg-web/dist/index.html` がないと、`release.sh` はパッケージを作りません。Web UI のないリリースが出ることはありません。
- Windows では、`release.sh` を Git Bash から実行します。スクリプトは `7z` か `zip` を使います。

### cargo-dist を使わない理由

ロードマップでは cargo-dist を予定していました。代わりに小さなスクリプトを使っている理由は 2 つです。

- `rust-embed` が UI をバイナリに組み込むので、`cargo build` の前に Trunk でフロントエンドをビルドする必要がある。
- アーカイブには、バイナリと並べてテンプレートとサービスファイルを入れる。

cargo-dist でも、独自のビルド前ステップと `include` を使えば両方できます。ただし、cargo-dist が生成するワークフローは、cargo-dist を更新するたびに再生成が必要です。`release.sh` は、ローカルでも CI でも同じスクリプトです。

インストーラ (shell、PowerShell、Homebrew、MSI) は作っていません。必要になったら cargo-dist を再検討してください。

### 署名

バイナリにはまだ署名していません。署名と公証には Apple Developer ID とコード署名証明書が必要ですが、プロジェクトはどちらも持っていません。それまでは次のようになります。

- macOS の利用者は、quarantine 属性を外す必要があります ([macOS へのインストール](../getting-started/install-macos.md))。
- Windows では、SmartScreen が不明な発行元として警告することがあります ([Windows へのインストール](../getting-started/install-windows.md))。

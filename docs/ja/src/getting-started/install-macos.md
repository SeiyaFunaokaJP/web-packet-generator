# macOS へのインストール

対応環境: macOS 12 以降。リリースバイナリはまだ公開していないため、ソースからビルドします。ビルドすると、Web UI を組み込んだ単一の実行ファイル `wpg` ができます。

macOS では、wpg は OS 標準の libpcap を使って送信します。ライブラリの追加は不要です。

## 1. 前提ソフトウェアを入れる

```sh
xcode-select --install                     # コンパイラとリンカ
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
brew install wireshark                     # 任意: tshark と ChmodBPF (手順 4)

git clone https://github.com/SeiyaFunaokaJP/web-packet-generator.git
cd web-packet-generator
./scripts/setup.sh                         # --just を付けるとタスクランナー just も入れる
```

`scripts/setup.sh` は、バージョンを固定した Rust ツールチェーンと WASM ターゲット、ビルド済みの `trunk` (Web UI のバンドラ) を入れます。バージョンは `rust-toolchain.toml` と `scripts/versions.env` で固定しています。

## 2. ビルドする

```sh
./scripts/build.sh --release        # または: just release
```

最後に `==> done: target/release/wpg` と表示されます。

macOS では、スクリプトは libpcap バックエンド (`pcap` feature) を必ず組み込みます。このバックエンドがないと wpg は送信できません。`--no-pcap` を付けると、バックエンドを組み込みません。

## 3. 権限なしでビルド結果を確認する

```sh
./target/release/wpg doctor
./target/release/wpg template lint templates/examples/*.wpg.yaml
./target/release/wpg render templates/examples/arp-sweep.wpg.yaml -o /tmp/arp.pcapng
```

## 4. 送信を許可する

wpg は `/dev/bpf*` を通して送信します。次のどちらかを行います。

- `sudo` を付けて wpg を実行する。
- デバイスにアクセスできるようにする。Wireshark の ChmodBPF ヘルパーを入れると、`access_bpf` グループのメンバーがアクセスできるようになります。

お使いのマシンに合った対処方法は `wpg doctor` が表示します。[権限設定](permissions.md) を参照してください。

## 5. サーバーを起動する

```sh
./target/release/wpg serve
```

wpg は `127.0.0.1:8080` で待ち受け、`./templates` のテンプレートを読み込みます。<http://127.0.0.1:8080> を開き、[初回ログイン](first-login.md) に進んでください。

## 6. 最初のフレームを送る

```sh
./target/release/wpg ifaces
sudo ./target/release/wpg send templates/examples/arp-sweep.wpg.yaml -i en0 --rate 1000pps
```

`en0` は、`wpg ifaces` に表示された検証用インタフェースに置き換えてください。送信は、自分が所有するか、試験を許可されたネットワークでだけ行ってください。

続けて [ARP スイープのチュートリアル](../tutorials/arp-sweep.md) に進んでください。

## リリースアーカイブを Gatekeeper に許可させる

リリースアーカイブは署名も公証もしていません。Apple シリコン用は `wpg-<version>-aarch64-apple-darwin.tar.gz`、Intel 用は `wpg-<version>-x86_64-apple-darwin.tar.gz` で、どちらも libpcap バックエンドを含みます。

ブラウザでダウンロードしたファイルには `com.apple.quarantine` 属性が付きます。Gatekeeper はこのファイルの実行を拒否し、「Apple は悪質なソフトウェアかどうかを確認できないため、“wpg” を開けません」または「壊れているため開けません」と表示します。ソースからビルドした場合は影響を受けません。

ダウンロードしたファイルを検証してから、展開したファイルの属性を外します。

```sh
shasum -a 256 -c wpg-0.2.0-aarch64-apple-darwin.tar.gz.sha256   # または SHA256SUMS と比べる
tar -xzf wpg-0.2.0-aarch64-apple-darwin.tar.gz
xattr -dr com.apple.quarantine wpg-0.2.0-aarch64-apple-darwin
./wpg-0.2.0-aarch64-apple-darwin/wpg --version
```

別の方法:

- ブラウザではなく `curl -LO` でダウンロードする。`curl` は quarantine 属性を付けません。
- wpg を一度実行してから、**システム設定 → プライバシーとセキュリティ** で **このまま開く** を選ぶ。次の起動時にもう一度だけ確認されます。

Finder の「Control キーを押しながらクリック → 開く」は、コマンドラインツールには使えません。この操作は macOS 15 で廃止されました。

Gatekeeper 全体を無効にしないでください (`spctl --master-disable`)。ダウンロードするたびに属性が付くため、アップグレードのたびに属性を外してください。

起動時に wpg を動かす方法は [サービスとして動かす](../operations/services.md) を参照してください。

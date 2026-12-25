# Linux へのインストール

対応環境: Ubuntu 20.04 以降 (glibc 2.31) と同等のディストリビューション。リリースバイナリはまだ公開していないため、ソースからビルドします。ビルドすると、Web UI を組み込んだ単一の実行ファイル `wpg` ができます。

検証ホストにサービスとして入れる場合は、[`scripts/deploy.sh`](../operations/deploy.md) を使ってください。

## 1. 前提ソフトウェアを入れる

```sh
# Rust ツールチェーンのインストーラ (rustup.rs) と、リンク用の C ツールチェーン
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
sudo apt install build-essential pkg-config git

git clone https://github.com/SeiyaFunaokaJP/web-packet-generator.git
cd web-packet-generator
./scripts/setup.sh          # --just を付けるとタスクランナー just も入れる
```

`scripts/setup.sh` は、バージョンを固定した Rust ツールチェーンと WASM ターゲット、ビルド済みの `trunk` (Web UI のバンドラ) を入れます。バージョンは `rust-toolchain.toml` と `scripts/versions.env` で固定しています。

任意のパッケージ:

| パッケージ | 用途 |
|---|---|
| `libpcap-dev` | libpcap バックエンド (`--features pcap`)。Linux は既定で AF_PACKET を使って送信するため、ライブラリの追加は不要です。 |
| `tshark` | チュートリアルで生成したキャプチャの確認 |

## 2. ビルドする

```sh
./scripts/build.sh --release        # または: just release
```

スクリプトは `trunk` で Web UI をビルドし、続いて `cargo` で `wpg` バイナリをビルドします。最後に `==> done: target/release/wpg` と表示されます。

オプションのバックエンドを加えるには、`--features pcap`、`--features afxdp`、`--dpdk` を付けます。`trunk` がない場合、スクリプトは Web UI なしでバイナリをビルドします。

## 3. 権限なしでビルド結果を確認する

ファイルへの書き出しに特別な権限は不要です。

```sh
./target/release/wpg doctor
./target/release/wpg template lint templates/examples/*.wpg.yaml
./target/release/wpg render templates/examples/arp-sweep.wpg.yaml -o /tmp/arp.pcapng
```

`wpg doctor` は、送信に不足しているものを報告します。次の手順を終えるまでは、`caps.raw_socket` が fail でも問題ありません。

## 4. 送信を許可する

wpg を root で実行するか、バイナリに capability を付与します。

```sh
sudo setcap cap_net_raw,cap_net_admin+ep ./target/release/wpg
./target/release/wpg doctor
```

capability はファイルを置き換えると失われるため、ビルドのたびに `setcap` を実行し直してください。[権限設定](permissions.md) を参照してください。

## 5. サーバを起動する

```sh
./target/release/wpg serve
```

wpg は `127.0.0.1:8080` で待ち受け、`./templates` のテンプレートを読み込みます。<http://127.0.0.1:8080> を開き、[初回ログイン](first-login.md) に進んでください。

別のマシンからアクセスするには、パスワードを設定し、`--bind 0.0.0.0:8080` を付けて起動します。`wpg config init` で作成する `wpg.toml` の `bind` でも設定できます。[設定リファレンス](../reference/config.md) を参照してください。

## 6. 最初のフレームを送る

```sh
./target/release/wpg ifaces
./target/release/wpg send templates/examples/arp-sweep.wpg.yaml -i eth1 --rate 1000pps
```

`eth1` は、`wpg ifaces` に表示された検証用インタフェースに置き換えてください。送信は、自分が所有するか、試験を許可されたネットワークでだけ行ってください。

続けて [ARP スイープのチュートリアル](../tutorials/arp-sweep.md) に進んでください。

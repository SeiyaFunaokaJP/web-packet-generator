# インストール方法を選ぶ

wpg は、Web UI を組み込んだ単一の実行ファイル `wpg` です。リリースバイナリはまだ公開していないため、どの方法でもソースからビルドします。方法によって、ビルドする場所と動かし方が変わります。

## 方法を選ぶ

| やりたいこと | 方法 | 必要なもの |
|---|---|---|
| Linux の検証ホスト (CML2、EVE-NG、VM) でサービスとして動かし、高レートで送信する | [scripts/deploy.sh によるデプロイ](../operations/deploy.md)。ウィザードが SSH 経由でホスト上に wpg をビルドし、systemd ユニットを登録します。ウィザードは Windows (`scripts\deploy.bat`)、Linux、macOS から実行できます。 | ホストへの SSH 接続と sudo 権限 |
| Rust ツールチェーンを入れずに Linux ホストで動かす | [Docker で動かす](docker.md) | Linux ホストの Docker |
| 自分の PC で使う、または開発する | [Linux](install-linux.md)、[macOS](install-macos.md)、[Windows](install-windows.md) でソースからビルド | rustup。Windows では Npcap も必要です。残りはセットアップスクリプトが入れます。 |

選ぶ前に確認すること:

- **高レートの送信には Linux が必要です。** AF_PACKET、AF_XDP、DPDK は Linux 専用です。Windows は Npcap、macOS は libpcap で送信するため、GUI での低〜中レートの利用に向いています。
- **Docker は Linux ホストでだけ使ってください。** macOS / Windows の Docker Desktop はコンテナを VM の中で動かすため、フレームが物理 NIC に届きません。
- **権限がなくても始められます。** Web UI と、テンプレートの pcapng ファイルへの書き出しはどの環境でも使えます。[権限](permissions.md) が必要なのは送信だけです。

## 必要なもの

- wpg を動かすマシン: Linux (Ubuntu 20.04 以降、または同等のディストリビューション)、macOS 12 以降、Windows 10 21H2 以降のいずれか。
- 検証ネットワークにつながったネットワークインタフェース。送信は、自分が所有するか、試験を許可されたネットワークでだけ行ってください。
- ブラウザ。別のマシンのブラウザから使う場合は、パスワードを設定し、ローカル以外のアドレスで待ち受けます。

## インストールの後

どの方法でも、この後の手順は同じです。

1. `wpg doctor` を実行し、送信について報告された問題を解決します。[権限設定](permissions.md) を参照してください。
2. `wpg serve` でサーバーを起動し、<http://127.0.0.1:8080> を開きます。デプロイスクリプトと Docker では、サーバーは起動済みです。
3. [初回ログイン](first-login.md) でパスワードを設定し、各画面の役割を確認します。
4. [ARP スイープのチュートリアル](../tutorials/arp-sweep.md) で最初のフレームを送信します。チュートリアルは、送信せずに pcapng ファイルへ書き出すドライランから始まります。

うまくいかないときは [FAQ / トラブルシュート](../faq/troubleshooting.md) を参照してください。

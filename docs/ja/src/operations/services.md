# サービスとして動かす

Status: draft

systemd、launchd、Windows 用のサービス定義は、リポジトリと各リリースアーカイブの `packaging/` にあります。どれも、決まった場所の設定ファイル (`WPG_CONFIG`) とデータディレクトリ (`WPG_DATA_DIR`) を使って `wpg serve` を実行します。

最初に起動する前に、次を行います。

1. 設定ファイルを作る: `wpg config init --path <file>`
2. パスワードを設定する: `wpg config set-password --config <file>`。ループバック以外のアドレスで待ち受けるサーバーは、パスワードが無いと起動しません。

## Linux: systemd

[`scripts/deploy.sh --service`](deploy.md) を使うと、`packaging/systemd/wpg.service` が自動でインストールされます。unit を手動で入れる場合:

```sh
sudo useradd --system --home-dir /var/lib/wpg --shell /usr/sbin/nologin wpg
sudo install -m 0755 wpg /usr/local/bin/wpg
sudo install -d -m 0750 -o root -g wpg /etc/wpg
sudo wpg config init --path /etc/wpg/wpg.toml          # その後 bind や allowed_ifaces などを編集
sudo wpg config set-password --config /etc/wpg/wpg.toml
sudo chgrp wpg /etc/wpg/wpg.toml && sudo chmod 0640 /etc/wpg/wpg.toml
sudo install -m 0644 packaging/systemd/wpg.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now wpg
journalctl -u wpg -f
```

unit の動作:

- 特権の無いユーザー `wpg` で動きます。raw ソケットは `AmbientCapabilities=CAP_NET_RAW CAP_NET_ADMIN` で使えるようにしているので、サービスではバイナリへの `setcap` は不要です。
- `StateDirectory=wpg` が `wpg` 所有の `/var/lib/wpg` を作ります。`ProtectSystem=strict` により、それ以外のファイルシステムはサーバーから読み取り専用になります。
- `EnvironmentFile=-/etc/wpg/wpg.env` に、ホストごとの `WPG_*` の上書きを書けます。このファイルは deploy.sh が書きます。
- `LimitMEMLOCK=infinity` は AF_XDP バックエンド用です。
- `RestrictAddressFamilies` は IP と Unix ソケットに加えて `AF_PACKET`、`AF_XDP`、`AF_NETLINK` を許可します。

待ち受けアドレスを変えるには、`wpg.toml` の `bind` か `wpg.env` の `WPG_SERVER__BIND=` を設定し、`sudo systemctl restart wpg` を実行します。

## macOS: launchd

`packaging/launchd/io.github.seiyafunaokajp.wpg.plist` は root で動くシステムデーモンです。ChmodBPF を設定していない場合、`/dev/bpf*` を開くのに root が必要です。[権限設定](../getting-started/permissions.md) を参照してください。

```sh
sudo install -m 0755 wpg /usr/local/bin/wpg
sudo mkdir -p /usr/local/etc/wpg /usr/local/var/wpg /usr/local/var/log
sudo /usr/local/bin/wpg config init --path /usr/local/etc/wpg/wpg.toml
sudo /usr/local/bin/wpg config set-password --config /usr/local/etc/wpg/wpg.toml
sudo install -m 0644 packaging/launchd/io.github.seiyafunaokajp.wpg.plist /Library/LaunchDaemons/
sudo launchctl bootstrap system /Library/LaunchDaemons/io.github.seiyafunaokajp.wpg.plist
tail -f /usr/local/var/log/wpg.log
```

- デーモンの停止と削除: `sudo launchctl bootout system/io.github.seiyafunaokajp.wpg`
- `KeepAlive` により、サーバーがエラーで終了すると再起動します。
- ダウンロードしたバイナリは、先に quarantine 属性を外してください。外さないと launchd がバイナリを起動できません。[リリースアーカイブを Gatekeeper に許可させる](../getting-started/install-macos.md#リリースアーカイブを-gatekeeper-に許可させる) を参照してください。

## Windows

下のタスクスケジューラかサービスラッパーを使ってください。どちらも Npcap が必要です。`wpg doctor` で確認できます。`sc.exe create` で `wpg.exe` を登録しないでください。`wpg.exe` はコンソールプログラムなので、このサービスはエラー 1053 で起動に失敗します。

### タスクスケジューラ (標準機能)

`packaging/windows/wpg-service.ps1` は、起動時に `SYSTEM` として `wpg.exe serve` を実行するタスクを登録します。サーバーが停止すると、タスクが 1 分後に再起動します。スクリプトは、管理者として開いた PowerShell で実行します。

```powershell
.\packaging\windows\wpg-service.ps1 -Action Install -Exe "C:\Program Files\wpg\wpg.exe"
.\packaging\windows\wpg-service.ps1 -Action Status
.\packaging\windows\wpg-service.ps1 -Action Stop
.\packaging\windows\wpg-service.ps1 -Action Start
.\packaging\windows\wpg-service.ps1 -Action Uninstall
```

`-Action Install` は次を行います。

- `C:\ProgramData\wpg\wpg.toml` が無ければ作り、データを `C:\ProgramData\wpg\data` に置きます。
- スクリプトが作るディレクトリを、`SYSTEM` と Administrators だけが開けるようにします。パスワードのハッシュ、データベース、TLS 鍵が入るためです。既存のディレクトリの権限は変えません。
- Npcap が無ければ警告します。

ループバック以外のアドレスで待ち受ける前に、管理者として開いた PowerShell でパスワードを設定します。

```powershell
& "C:\Program Files\wpg\wpg.exe" config set-password --config C:\ProgramData\wpg\wpg.toml
```

### ラッパーで本物のサービスにする

`sc.exe` / `services.msc` で管理したい場合は、[WinSW](https://github.com/winsw/winsw) か [NSSM](https://nssm.cc/) でラップします。NSSM の例:

```powershell
nssm install wpg "C:\Program Files\wpg\wpg.exe" serve
nssm set wpg AppEnvironmentExtra WPG_CONFIG=C:\ProgramData\wpg\wpg.toml WPG_DATA_DIR=C:\ProgramData\wpg\data
nssm set wpg AppDirectory C:\ProgramData\wpg\data
sc.exe start wpg
sc.exe query wpg
```

### ファイアウォール

Windows Defender ファイアウォールで `wpg.exe` を許可するのは、wpg がループバック以外のアドレスで待ち受ける場合だけにしてください。その場合も、許可するのはプライベートネットワークだけにします。

## 確認状況

- **systemd:** systemd が動く Ubuntu 24.04 コンテナで、`scripts/deploy.sh` から unit を起動しました。サーバーは `CAP_NET_RAW` と `CAP_NET_ADMIN` だけを持つユーザー `wpg` で動き、`/api/health` に応答しました。`systemd-analyze verify` も通ります。
- **launchd と Windows のタスク:** リリースのワークフローが、それぞれのリリースアーカイブから上記の手順どおりに登録し、`/api/health` を確認してから削除します。Windows では、設定ディレクトリを `BUILTIN\Users` が読めないことも確認します。[リリース手順](../dev/release.md) の「CI で確認していること」を参照してください。
- **未確認:** OS の再起動 (起動時トリガーと `RunAtLoad` そのもの)、NSSM / WinSW によるラップ、Windows での Npcap 経由の送信。

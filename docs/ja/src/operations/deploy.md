# デプロイ (deploy.bat / deploy.ps1 / deploy.sh)

Status: draft

デプロイスクリプトは、SSH 経由で Linux ホストに wpg を入れ、systemd サービスとして起動します。Windows からは `scripts\deploy.bat` (中身は `scripts\deploy.ps1`)、Linux / macOS からは `scripts/deploy.sh` を使います。どちらもホスト側では同じスクリプト (`scripts/lib/*.sh`) を実行するため、結果は同じです。

## クイックスタート

| やりたいこと | Windows | Linux / macOS |
|---|---|---|
| ウィザードで入れる | `scripts\deploy.bat` をダブルクリック | `scripts/deploy.sh` |
| アップグレード | ウィザードをもう一度実行し、「前回の設定を使いますか?」で Enter | 同じ |
| 1 つ前のバイナリに戻す | `.\scripts\deploy.ps1 -HostName 192.0.2.10 -User ubuntu -Rollback` | `scripts/deploy.sh ubuntu@192.0.2.10 --rollback` |
| 質問なしで入れる | `.\scripts\deploy.ps1 -ConfigFile .\deploy.wpg.conf -Yes` | `scripts/deploy.sh --config deploy.wpg.conf --yes` |
| ホストを変更せずに設定を確かめる | `-DryRun` を付ける | `--dry-run` を付ける |

ウィザードは質問を 1 つずつ表示します。表示言語はシステムの言語に合わせて日本語か英語になります。Enter を押すと `[ ]` 内の既定値を選べます。最後に、同じデプロイを質問なしで繰り返すための回答ファイルを保存できます。[自動実行](#自動実行) を参照してください。

### 必要なもの

| 場所 | 必要なもの |
|---|---|
| ホスト | Ubuntu 20.04〜24.04 または Debian と、`sudo` を使える SSH ユーザ。第一の対象は CML2 上の Ubuntu ノードです。 |
| ホスト (ホスト上でビルドする場合) | インターネット接続 (apt、rustup、crates.io、GitHub)、2 GiB 以上のメモリまたはスワップ、約 5 GiB の空きディスク。 |
| Windows | OpenSSH クライアント (`ssh`、`scp`、`ssh-keygen`) と `tar.exe`。どちらも Windows 10 1809 以降と Windows 11 に標準で入っています。Rust と Git は不要です。 |
| Linux / macOS | `ssh` と `scp`。`sshpass` は任意です。入っていれば SSH パスワードの入力に使います。 |

Windows に OpenSSH クライアントが無い場合は、「設定 > アプリ > オプション機能」で追加します。

## ウィザードで入れる (おすすめ)

### Windows

エクスプローラでリポジトリの `scripts` フォルダを開き、**`deploy.bat` をダブルクリック**します。PowerShell から実行する場合:

```powershell
.\scripts\deploy.bat           # または: powershell -ExecutionPolicy Bypass -File .\scripts\deploy.ps1
```

### Linux / macOS

```sh
scripts/deploy.sh              # 引数なし = ウィザード (just deploy-wizard でも同じ)
```

### 画面の例

Windows の PowerShell 5.1 (日本語環境) での初回の実行例です。`********` の部分は入力が表示されません。

```text
wpg デプロイウィザード (Enter で [ ] 内の既定値を使います。Ctrl+C で中止)
接続先ホスト (IP アドレスまたはホスト名): 192.0.2.10
SSH ポート [22]:
SSH ユーザ名 [ubuntu]: cisco
SSH の認証方法:
  1) パスワード (初回だけ使い、デプロイ用の鍵を登録します)
  2) 既存の秘密鍵ファイル
番号を選んでください [1]:

[1] cisco@192.0.2.10 に接続
SSH パスワード (cisco@192.0.2.10): ********
  デプロイ用の鍵を作りました: C:\Users\you\.ssh\wpg_deploy_ed25519
  公開鍵をホストの ~/.ssh/authorized_keys に登録します (パスワードを使うのはこの 1 回だけです)。
  鍵でログインできるようになりました。次回からパスワードは不要です。
  OS: Ubuntu 24.04.1 LTS (x86_64)   sudo: password   wpg: -
wpg のバイナリの用意:
  1) ホスト上でソースからビルド (推奨。ホストにインターネット接続が必要。初回 10〜30 分)
  2) 手元の Linux 用バイナリファイルをアップロード
  3) GitHub Release からダウンロード (まだリリースがありません)
番号を選んでください [1]:
ソースコード:
  1) このパソコンのソース (C:\work\web-packet-generator) をアップロード
  2) GitHub から git clone
番号を選んでください [1]:
systemd サービスとしてインストールし、起動時に自動で開始しますか? [Y/n]:
Web UI の待ち受けアドレス:ポート (0.0.0.0 = すべて) [0.0.0.0:8080]:
送信を許可するインタフェース (tx.allowed_ifaces):
  1) ens2         UP       192.0.2.10/24  <- 管理用 (SSH 接続中)
  2) ens3         UP
  3) ens4         UP
番号をカンマ区切りで (例 2,3。all = すべて許可) [2,3]:
Web ターミナルを有効にしますか? (対応する wpg のみ) [y/N]:
SNMP トラップ受信 (UDP 162) を有効にしますか? (対応する wpg のみ) [y/N]: y
DHCP サーバーが応答するインタフェース (空 / - = 画面で選択。対応する wpg のみ): ens4
ens4 の固定 IP (address/len をカンマ区切り。例 192.168.100.1/24,2001:db8:1::1/64。空 / - = 設定しない): 192.168.100.1/24
sudo パスワード (Enter = SSH パスワードと同じ):
wpg の管理者パスワード (Web UI のログイン用): ********
もう一度入力してください: ********

確認
  接続先 : cisco@192.0.2.10 (port 22)
  バイナリ : ホスト上でビルド (このパソコンのソース: C:\work\web-packet-generator)
  サービス : systemd (wpg.service)
  待ち受け : 0.0.0.0:8080
  送信インタフェース : ens3,ens4
  管理者パスワード : 設定する
  Web ターミナル : 無効
  SNMP トラップ受信 : 有効 (UDP 162)
  DHCP サーバー : ens4 192.168.100.1/24
この内容で実行しますか? [Y/n]:
この設定を次回のために保存しますか? (パスワードは保存しません) [Y/n]:
設定を保存しました: C:\Users\you\AppData\Roaming\wpg\deploy.conf (パスワードは保存していません)
ログ: C:\Users\you\AppData\Local\wpg\deploy-logs\deploy-20261027-101500.log

[2/6] アップロード (cisco@192.0.2.10:/tmp/wpg-deploy.Xa81Qe)
[3/6] ビルドに必要なパッケージの導入 (apt)
  -> apt-get install build-essential pkg-config libpcap-dev curl git ca-certificates tar
[4/6] ホスト上でビルド (初回は 10〜30 分かかります)
  -> installing rustup (https://rustup.rs) into ~/.cargo
  -> installed trunk 0.22.1 (prebuilt)
  ...
  -> built wpg 0.1.0
[5/6] インストール (sudo)
  -> installed wpg 0.1.0 to /usr/local/bin/wpg
  -> setcap cap_net_raw,cap_net_admin,cap_net_bind_service+eip /usr/local/bin/wpg
  -> systemd unit wpg.service (re)started
[6/6] ヘルスチェック (http://127.0.0.1:8080/api/health)
  {"status":"ok","version":"0.1.0",...}

完了しました。ブラウザで開いてください:
  http://192.0.2.10:8080/
```

`deploy.sh` のウィザードも同じ質問をします。違いは 2 点です。バイナリの用意に「このマシンでビルドしてアップロード」が加わり、sudo パスワードは接続の直後に聞かれます。

### 聞かれる項目

| 項目 | 既定値 | 補足 |
|---|---|---|
| 接続先ホスト | 前回の値 | IP アドレスまたはホスト名。 |
| SSH ポート | 22 | |
| SSH ユーザ名 | ubuntu | `sudo` を使えるユーザ。 |
| 認証方法 | パスワード | パスワードは 1 回だけ使い、デプロイ用の鍵を登録します。既存の鍵ファイルも選べます。鍵でログインできるときは聞かれません。[セキュリティ](#セキュリティ) を参照。 |
| sudo パスワード | SSH パスワードと同じ | `NOPASSWD` の sudo や root ログインでは聞かれません。間違えると 3 回まで聞き直します。 |
| バイナリの用意 | ホスト上でビルド | ホストがインターネットに出られないときは既定値が変わります。[バイナリの用意方法を選ぶ](#バイナリの用意方法を選ぶ) を参照。 |
| サービスとして入れる | はい | systemd の `wpg.service`。 |
| 待ち受けアドレス | `0.0.0.0:8080` | `127.0.0.1:8080` にすると、SSH トンネル経由でしか Web UI を開けません。 |
| 送信インタフェース | 管理用以外のすべて | ホストの `ip -br addr` を番号付きで表示します。SSH 接続に使っているインタフェースには「管理用」と出ます。`all` で制限なし。 |
| Web ターミナル / SNMP トラップ受信 | いいえ | 入れた wpg が対応しているときだけ有効になります。[Web ターミナルと SNMP トラップ受信](#web-ターミナルと-snmp-トラップ受信) を参照。 |
| DHCP サーバーのインタフェース、固定 IP | 空 | `--dhcp-iface`、`--dhcp-iface-addr` と同じ。 |
| 管理者パスワード | (必須) | Web UI にユーザ `admin` でログインするためのパスワード。2 回入力します。wpg がインストール済みなら、Enter で現在のパスワードを残します。 |

### 2 回目以降

ウィザードは回答を保存します。パスワードは保存しません。

- Windows: `%APPDATA%\wpg\deploy.conf`
- Linux / macOS: `~/.config/wpg/deploy.conf`

次回は最初に「前回の設定を使いますか?」と聞かれます。Enter を押すと前回と同じ内容でデプロイします。SSH はデプロイ用の鍵でログインするので、聞かれるのは sudo パスワードと管理者パスワードだけです。

wpg がインストール済みで `wpg.prev` があると、最初にメニューが出ます。

```text
wpg はインストール済みです (wpg 0.1.0)。何をしますか?
  1) インストール / アップグレード
  2) ロールバック (1 つ前のバイナリ wpg.prev に戻す)
  3) 中止
```

## バイナリの用意方法を選ぶ

| 方法 | 向いている場合 | 必要なもの |
|---|---|---|
| ホスト上でソースからビルド (既定) | ほとんどの場合。ホストの glibc に合ったバイナリができます。 | ホストのインターネット接続 (apt、rustup、crates.io、GitHub)、2 GiB 以上のメモリまたはスワップ、約 5 GiB の空きディスク。 |
| 手元の Linux 用バイナリをアップロード | 別の Linux マシンでビルド済みのとき。 | `wpg` の ELF ファイル。Windows の `wpg.exe` は使えません。ホストより新しい glibc でビルドしたバイナリも動きません。 |
| GitHub Release からダウンロード | リリースが公開された後。 | 手元のマシンのインターネット接続。**リリースはまだありません**。ウィザードにも「まだリリースがありません」と出ます。 |
| このマシンでビルド (deploy.sh のみ) | 手元のマシンが、ホストと同じ CPU アーキテクチャの Linux のとき。 | Rust と trunk。従来の `deploy.sh` の動作です。 |

ホスト上のビルドは次の順に進みます。

1. root で、build-essential、pkg-config、libpcap-dev、curl、git、ca-certificates を `apt-get` で入れます。dnf 系のディストリビューションでは、相当するパッケージをできる範囲で入れます。
2. SSH ユーザで、rustup (stable、minimal プロファイル、`~/.cargo`)、`wasm32-unknown-unknown` ターゲット、ビルド済みの trunk を入れます。ビルド済みの trunk をダウンロードできなければ `cargo install trunk` でビルドします。
3. ソースを `~/wpg-build/src` に置きます。既定では手元のチェックアウトをアップロードします。`source=git` にすると、ホストが GitHub からブランチまたはタグを clone します。
4. `scripts/build.sh --release` でビルドします。`~/wpg-build/target` を残すので、2 回目以降は差分だけをビルドします。メモリが少ないホストでは並列数を自動で減らします。

チェックアウトのアップロード方法:

- Git がある場合: `git archive`。Git 管理下のファイルはコミットしていない変更も含みますが、管理外のファイルは含みません。
- Git が無い場合: `tar` (Windows では `tar.exe`)。`target` などのディレクトリは除きます。

## 1 回の実行で行うこと

1. SSH で接続し、必要ならデプロイ用の鍵を登録して、ホストの情報を読みます (OS、CPU、sudo、インタフェース、インストール済みの wpg、インターネット接続)。
2. ホストの一時ディレクトリ (`/tmp/wpg-deploy.*`) にアップロードします。このディレクトリは終了時に削除します。
3. ホスト上でビルドする場合は、依存パッケージを入れてビルドします。
4. `scripts/lib/deploy-remote.sh` を root で実行してインストールします。
   - バイナリを `/usr/local/bin/wpg` に置き、直前のバイナリを `wpg.prev` として残します。
   - バイナリに `setcap cap_net_raw,cap_net_admin,cap_net_bind_service+eip` を付けます。`setcap` が無く `apt-get` があれば、先に `libcap2-bin` を入れます。
   - サービスとして入れる場合は、システムユーザ `wpg`、`/etc/wpg/wpg.toml` (無い場合のみ)、`/etc/wpg/wpg.env`、`/etc/wpg/password` を作り、`wpg.service` を (再) 起動します。
   - ufw か firewalld が有効でポートが閉じていれば、ポートを開けるコマンドを表示します。スクリプトがファイアウォールを変更することはありません。
5. ホスト上の `wpg doctor` の結果を表示し、`GET /api/health` の応答を最大 30 秒待ちます。応答が無ければ journal の末尾を表示します。
6. ブラウザで開く URL を表示します。

各ステップは `[3/6]` のように番号付きで、色分けして表示されます。出力はすべてログファイルにも残ります。

- Windows: `%LOCALAPPDATA%\wpg\deploy-logs\`
- `deploy.sh` (ウィザードと自動実行): `~/.local/state/wpg/`

失敗したときは、失敗したステップ、直前の出力、対処のヒントを表示します。

## コマンドラインで使う

### deploy.sh

```sh
# 手元でビルド、アップロード、setcap のみ (ホスト上で `wpg send` / `wpg serve` を自分で実行する)
scripts/deploy.sh ubuntu@192.0.2.10

# 全アドレスで待ち受け、ens3 でだけ送信を許可するサービスとしてインストール
scripts/deploy.sh ubuntu@192.0.2.10 --service --iface ens3 --password-file ./admin-password

# ホスト上でソースからビルドしてインストール (SSH パスワードは 1 回だけ聞かれ、鍵が登録される)
scripts/deploy.sh ubuntu@192.0.2.10 --ask-password --sudo-password --build-on-host --service --iface ens3

# タスクランナー経由でも同じ
just deploy ubuntu@192.0.2.10

# 何も変更せず、実行されるコマンドだけを表示
scripts/deploy.sh ubuntu@192.0.2.10 --service --dry-run
```

接続:

| オプション | 意味 |
|---|---|
| (引数なし)、`--interactive` | ウィザードを起動します。 |
| `--port <n>` | SSH ポート。 |
| `--identity <file>` | 使う SSH 秘密鍵。 |
| `--ssh-opt <opt>` | ssh と scp に追加する `-o` オプション (複数指定可)。例: `--ssh-opt IdentityFile=~/.ssh/lab`。 |
| `--ask-password` | SSH パスワードを 1 回聞き、デプロイ用の鍵 `~/.ssh/wpg_deploy_ed25519` をホストに登録します。 |
| `--sudo-password` | sudo パスワードを先に聞き、標準入力で `sudo -S` に渡します。既定では sudo が SSH の端末で聞きます。 |

バイナリ:

| オプション | 意味 |
|---|---|
| `--binary <file>` | `target/release/wpg` の代わりにデプロイするバイナリ。 |
| `--target <triple>` | 別のターゲット向けにビルドします。例: `aarch64-unknown-linux-gnu`。クロスリンカが必要です。 |
| `--build-on-host` | ホスト上でソースからビルドします。 |
| `--source <local\|git>` | `--build-on-host` のソース。`local` (既定) は手元のチェックアウトをアップロードし、`git` はホスト上で clone します。 |
| `--git-url <url>`、`--git-ref <ref>` | `--source git` のリポジトリとブランチ / タグ。既定は GitHub の `main`。 |
| `--release-tag <tag>` | GitHub Release の Linux 用バイナリを使います。`latest` で最新を選びます。 |
| `--prefix <dir>` | ホスト側のインストール先。既定は `/usr/local`。 |

サービスと機能:

| オプション | 意味 |
|---|---|
| `--service` | `wpg.service` をインストールまたは更新して再起動します。 |
| `--no-service` | サービスを入れません。`--config` のファイルの `service=1` より優先されます。 |
| `--bind <addr:port>` | サービスの待ち受けアドレス。既定は `0.0.0.0:8080`。 |
| `--iface <name>` | ジョブが送信してよいインタフェース (複数指定可)。`WPG_TX__ALLOWED_IFACES` に書かれます。管理用インタフェースは含めないでください。 |
| `--password-file <file>` | サービスの管理者パスワード。1 行目に平文のパスワードか argon2id ハッシュを書いたローカルファイルを指定します。 |
| `--allow-insecure` | パスワード無しでループバック以外のアドレスで起動します。`wpg serve --allow-insecure` を実行する drop-in を追加します。 |
| `--terminal`、`--snmp-trap` | Web ターミナル / SNMP トラップ受信を有効にします。[Web ターミナルと SNMP トラップ受信](#web-ターミナルと-snmp-トラップ受信) を参照。 |
| `--dhcp-iface <名前>` | DHCP サーバーが応答するインタフェースを固定します。`/etc/wpg/wpg.env` の `WPG_DHCP__IFACE` に書かれます。`--service` が必要です。[DHCP サーバー](dhcp.md) を参照。 |
| `--dhcp-iface-addr <アドレス/長さ>` | `--dhcp-iface` の固定 IP (複数指定可、カンマ区切り可)。例: `192.168.100.1/24,2001:db8:1::1/64`。`/etc/netplan/90-wpg-<IF>.yaml` に書き、`netplan apply` で反映します。デフォルトルートのあるインタフェースには設定しません。 |
| `--no-templates` | サンプルテンプレートを `/usr/local/share/wpg/templates` にコピーしません。 |
| `--no-healthcheck` | ヘルスチェックを省略します。 |
| `--dpdk`、`--hugepages <n>` | DPDK 向けにホストを準備します。[`--dpdk`: ホストの準備のみ](#--dpdk-ホストの準備のみ) を参照。 |

実行の制御:

| オプション | 意味 |
|---|---|
| `--rollback` | `/usr/local/bin/wpg` と `wpg.prev` を入れ替えてサービスを再起動します。もう一度実行するとロールバック前に戻ります。 |
| `--dry-run` | コマンドを表示するだけで実行しません。 |
| `--profile <file>` | ウィザードの回答ファイル。既定は `~/.config/wpg/deploy.conf`。 |
| `--lang <ja\|en>` | 表示言語。既定は `LANG` に従います。 |
| `--log <file>` | ログファイル。 |
| `--config`、`--yes`、`--json`、`--skip-if-current`、`--check-config`、`--targets`、`--section`、`--parallel`、`--set` | 自動実行用。[自動実行のオプション一覧](#自動実行のオプション一覧) を参照。 |

#### 管理者パスワードと待ち受けアドレス

`--password-file` のパスワードは、ホストの `/etc/wpg/password` (モード `0640`、グループ `wpg`) に置かれます。

`--password-file` を指定しない場合、ホストにパスワードが無ければ、スクリプトはループバック以外のアドレスでサーバを起動しません。次のどれかがあれば、パスワードがあると判断します。

- `/etc/wpg/password`
- `/etc/wpg/wpg.toml` の `password_hash` または `password_file`
- ユーザデータベース

パスワード無しでデプロイするには、次のどちらかを選びます。

- ループバックで待ち受けて SSH トンネルを使う: `--bind 127.0.0.1:8080` を指定し、`ssh -L 8080:127.0.0.1:8080 ubuntu@192.0.2.10` で接続します。
- 隔離された検証ネットワークに限り、`--allow-insecure` を指定する。

### deploy.ps1

ウィザードの質問はすべてパラメータで渡せます。`-HostName` を付けるとウィザードは起動せず、足りないパスワードだけを聞きます。`-Yes` を付けると何も聞かず、パスワードが足りなければすぐに失敗します。

```powershell
# ホスト上でビルドしてサービスとして入れる (質問なし。sudo パスワードは環境変数 WPG_DEPLOY_SUDO_PASSWORD など)
.\scripts\deploy.ps1 -HostName 192.0.2.10 -User cisco -Iface ens3,ens4 -Yes

# 手元の Linux 用バイナリを使う
.\scripts\deploy.ps1 -HostName 192.0.2.10 -User cisco -BinarySource file -Binary .\wpg

# GitHub の v0.2.0 タグからビルド
.\scripts\deploy.ps1 -HostName 192.0.2.10 -Source git -GitRef v0.2.0

# ロールバック
.\scripts\deploy.ps1 -HostName 192.0.2.10 -User cisco -Rollback
```

| パラメータ | 意味 |
|---|---|
| `-HostName`、`-User`、`-Port`、`-Identity` | 接続先、SSH ユーザ (既定 `ubuntu`)、SSH ポート、既存の秘密鍵。 |
| `-SshPassword`、`-SudoPassword`、`-AdminPassword` | `SecureString` の値。例: `(Read-Host -AsSecureString)`。省略すると必要なときに聞きます。 |
| `-BinarySource build\|file\|release` | ホスト上でビルド (既定)、`-Binary` のファイルをアップロード、`-ReleaseTag` の GitHub Release をダウンロード。 |
| `-Source local\|git`、`-GitUrl`、`-GitRef` | ビルドするソース。 |
| `-Bind`、`-Iface` | 待ち受けアドレス、送信を許可するインタフェース。 |
| `-NoService` | サービスを入れません。既定ではサービスを入れます。 |
| `-Terminal`、`-SnmpTrap` | Web ターミナル / SNMP トラップ受信。 |
| `-DhcpIface`、`-DhcpIfaceAddr` | DHCP サーバーのインタフェースと固定 IP。`--dhcp-iface`、`--dhcp-iface-addr` と同じ。 |
| `-Rollback`、`-NoTemplates`、`-NoHealthcheck` | deploy.sh と同じ。 |
| `-Prefix`、`-AllowInsecure` | ホスト側のインストール先、パスワード無しでの起動。deploy.sh と同じ。 |
| `-ProfilePath`、`-Lang ja\|en`、`-LogFile` | 回答ファイル、表示言語、ログファイル。 |
| `-Interactive` | ほかのパラメータを既定値にしてウィザードを起動します。 |
| `-Yes` | 何も質問しません。確認もパスワードの入力もありません。 |
| `-DryRun` | 接続と確認だけを行います。ビルドもインストールもしません。 |
| `-ConfigFile`、`-Json`、`-SkipIfCurrent`、`-CheckConfig`、`-Targets`、`-Section`、`-Parallel`、`-Set` | 自動実行用。[自動実行のオプション一覧](#自動実行のオプション一覧) を参照。 |

## 自動実行

決まった構成を質問なしで繰り返し入れるには、**回答ファイルと `--yes`** を使います。定期アップグレード、複数台への展開、CI に向いています。

### ウィザードに回答ファイルを作らせる

デプロイが成功すると、ウィザードは最後に次のように聞きます。

```text
この設定で次回から自動実行するファイルを保存しますか? (パスワードは保存しません) [Y/n]:
保存先 [C:\Users\you\AppData\Roaming\wpg\deploy-192.0.2.10.conf]:
sudo パスワードを暗号化して保存しますか? (Windows の DPAPI。この Windows ユーザーがこの PC でだけ復号できます) [Y/n]:
保存しました: C:\Users\you\AppData\Roaming\wpg\deploy-192.0.2.10.conf (パスワードは平文では含みません)
次回からは、質問なしで次の 1 行で実行できます:
  powershell.exe -NoProfile -ExecutionPolicy Bypass -File "C:\work\web-packet-generator\scripts\deploy.ps1" -ConfigFile "C:\Users\you\AppData\Roaming\wpg\deploy-192.0.2.10.conf" -Yes -SkipIfCurrent
定期実行の例 (タスク スケジューラ、毎週日曜 3:17。ログは %LOCALAPPDATA%\wpg\deploy-logs に残ります):
  schtasks /Create /TN "wpg deploy 192.0.2.10" /SC WEEKLY /D SUN /ST 03:17 /TR "..."
```

表示された 1 行をそのままコピーして使います。`deploy.sh` では、代わりに `scripts/deploy.sh --config ~/.config/wpg/deploy-192.0.2.10.conf --yes --skip-if-current` と cron の行が表示されます。

- SSH はウィザードが登録したデプロイ用の鍵でログインするので、SSH パスワードは不要です。
- Windows で sudo にパスワードが必要なら、上の DPAPI の質問に「はい」と答えます。
- Linux / macOS で sudo にパスワードが必要なら、環境変数かパスワードファイルを使います。[質問なしでパスワードを渡す](#質問なしでパスワードを渡す) を参照。

### 回答ファイルを手で書く

回答ファイルは、ウィザードが保存する `deploy.conf` と同じ形式です。`キー=値` の行を並べ、`#` で始まる行はコメントになります。どちらのスクリプトも同じファイルを読めます。

```ini
# deploy.wpg.conf
host=192.0.2.10
user=cisco
binary_source=build
source=git
git_ref=main
bind=0.0.0.0:8080
ifaces=ens3,ens4
service=1
sudo_password_file=/home/you/.config/wpg/sudo.pw
```

```sh
scripts/deploy.sh --config deploy.wpg.conf --yes                       # Linux / macOS
scripts/deploy.sh --config deploy.wpg.conf --check-config              # 読み込んだ設定を表示するだけ (接続しない)
```

```powershell
.\scripts\deploy.ps1 -ConfigFile .\deploy.wpg.conf -Yes                 # Windows
```

- ファイル内の相対パス (`binary_file`、`identity`、`*_password_file` など) は、回答ファイルのあるフォルダが基準です。
- コマンドラインのオプションは回答ファイルより優先されます。`--set key=value` / `-Set "key=value"` で任意のキーを上書きできます。
- 知らないキーがあるとエラー (終了コード 1) になるので、書き間違いに気付けます。
- 真偽値は `1` / `0` です。`yes` / `no`、`true` / `false` も使えます。

| キー | 既定値 | 意味 |
|---|---|---|
| `host` | (必須) | 接続先。`user@host` の形でも書けます。 |
| `user` | `ubuntu` | SSH ユーザ。 |
| `ssh_port` (`port`) | `22` | SSH ポート。 |
| `identity` | (なし) | SSH 秘密鍵。省略すると、デプロイ用の鍵 (`wpg_deploy_ed25519`)、ssh-agent と既定の鍵の順に試します。 |
| `binary_source` | `build` | `build` (ホスト上でビルド)、`file` (`binary_file` をアップロード)、`release` (GitHub Release)。deploy.sh では `local` (このマシンでビルド) も使えます。 |
| `binary_file` | | `binary_source=file` のときの Linux 用バイナリ。 |
| `source` | `local` | `build` のときのソース。`local` (手元のチェックアウトをアップロード) か `git`。 |
| `git_url`、`git_ref` | GitHub、`main` | `source=git` のときのリポジトリと、ブランチ / タグ / コミット。 |
| `release_tag` | `latest` | `binary_source=release` のときのタグ。 |
| `bind` | `0.0.0.0:8080` | 待ち受けアドレス。 |
| `ifaces` | (すべて) | 送信を許可するインタフェース (カンマ区切り)。 |
| `service` | `1` | systemd サービスとして入れる。 |
| `terminal`、`snmp_trap` | `0` | Web ターミナル / SNMP トラップ受信。 |
| `dhcp_iface`、`dhcp_iface_addr` | 空 | DHCP サーバーのインタフェースと固定 IP (カンマ区切り)。 |
| `templates`、`healthcheck` | `1` | サンプルテンプレートのコピー / ヘルスチェック。 |
| `allow_insecure` | `0` | パスワード無しでループバック以外のアドレスで待ち受ける。 |
| `prefix` | `/usr/local` | ホスト側のインストール先。 |
| `skip_if_current` | `0` | `--skip-if-current` と同じ。 |
| `dpdk`、`hugepages` | `0`、`1024` | DPDK 向けのホストの準備 (deploy.sh のみ)。 |
| `admin_password_file`、`ssh_password_file`、`sudo_password_file` | | 1 行目にパスワードを書いた、自分で作るファイル。`admin_password_file` には argon2 ハッシュも書けます。 |
| `admin_password_dpapi`、`ssh_password_dpapi`、`sudo_password_dpapi` | | ウィザードが作る、DPAPI で暗号化したファイル。Windows の deploy.ps1 でだけ使えます。 |
| `name` | セクション名 / ホスト | 結果の表と JSON に出す名前。 |
| `parallel` | `1` | 複数台のとき、同時に入れる台数。 |
| `lang` | 環境から | `ja` / `en`。 |

### 質問なしでパスワードを渡す

| 方法 | SSH | sudo | 管理者 (Web UI) |
|---|---|---|---|
| SSH 鍵 (おすすめ) | デプロイ用の鍵 / `identity=` / ssh-agent | - | - |
| 環境変数 | `WPG_DEPLOY_SSH_PASSWORD` | `WPG_DEPLOY_SUDO_PASSWORD` | `WPG_DEPLOY_ADMIN_PASSWORD` |
| 自分で作るファイル (`chmod 600`) | `ssh_password_file=` | `sudo_password_file=` | `admin_password_file=` |
| DPAPI ファイル (Windows) | `ssh_password_dpapi=` | `sudo_password_dpapi=` | `admin_password_dpapi=` |

- 表の上から順に探します。deploy.ps1 では `-SshPassword` などの `SecureString` パラメータが最優先です。
- **SSH パスワード:** 鍵でログインできないときだけ使います。そのときにデプロイ用の鍵を登録するので、次回からは不要です。
- **sudo パスワード:** `NOPASSWD` の sudo や root ログインでは不要です。sudo パスワードが無ければ SSH パスワードを試します。
- **管理者パスワード:** 初回のインストールで、`0.0.0.0:8080` などループバック以外のアドレスで待ち受けるときだけ必須です。2 回目以降は、省略すると現在のパスワードを残します。指定すると毎回書き換えます。
- **スクリプトがパスワードを平文でファイルに書くことはありません。** DPAPI ファイルは、鍵を指定しない `ConvertFrom-SecureString` の出力です。復号できるのはファイルを作った Windows ユーザだけで、その PC に限られます。タスク スケジューラのタスクは同じユーザで実行してください。
- 必要なパスワードが見つからないと、質問せずにすぐ失敗します。メッセージに、設定する環境変数またはキーが出ます。終了コードは SSH と sudo が 2、管理者パスワードが 1 です。
- `--yes` / `-Yes` を付けなくても、標準入力が端末でないとき (cron、パイプ、`-NonInteractive`) は質問しません。`--yes` を付けるよう表示して、終了コード 1 で終わります。

### 終了コード

| コード | 意味 |
|---|---|
| 0 | 成功。`--skip-if-current` で何もしなかったとき、`--dry-run`、`--check-config` も 0 です。 |
| 1 | 使い方の誤り、回答ファイルの誤り、必要な設定や管理者パスワードが無い、`--yes` 無しで質問が必要になった。 |
| 2 | 接続、SSH 認証、sudo の失敗。SSH や sudo のパスワードが無い場合を含みます。 |
| 3 | バイナリの用意の失敗。手元でのビルド、Release のダウンロード、ホスト上の依存パッケージ導入とビルドが該当します。 |
| 4 | アップロードまたはインストールの失敗。 |
| 5 | ヘルスチェックの失敗。インストール自体は済んでいます。 |
| 6 | 複数台のうち 1 台以上が失敗。各ホストのコードは表と JSON にあります。 |
| 130 | Ctrl+C などによる中断 (deploy.sh)。 |

### `--json` / `-Json`: 結果を JSON で受け取る

標準出力には結果の JSON だけが出ます。ログは標準エラーとログファイルに出ます。1 台でも複数台でも同じ形です。

```json
{"tool":"wpg-deploy","format":1,"status":"ok","exit_code":0,"dry_run":false,"message":"",
 "hosts":[{"name":"lab1","host":"192.0.2.10","user":"cisco","port":22,"status":"ok","exit_code":0,
  "failed_step":"","message":"","version_before":"wpg 0.1.0","version_after":"wpg 0.1.0",
  "source_id":"git:24d946f6614eecbff02ca481df380aafeb63f368","url":"http://192.0.2.10:8080/",
  "dry_run":false,"log":"/home/you/.local/state/wpg/deploy-20261027-031700-192.0.2.10.log",
  "started_at":"2026-10-27T03:17:00Z","duration_s":41}]}
```

| フィールド | 値 |
|---|---|
| ホストの `status` | `ok`、`skipped` (最新だったので何もしなかった)、`dry-run`、`checked`、`aborted`、`failed` |
| `failed_step` | `config`、`connect`、`sudo`、`binary`、`deps`、`build`、`upload`、`install`、`health` |
| `message` | 失敗の内容。 |

### `--skip-if-current` / `-SkipIfCurrent`: 最新のホストには何もしない

`--skip-if-current` を付けると、スクリプトは接続して、ホストの状態とこれから入れる内容を比べます。変わっていなければ、ビルドもインストールもせずに終了します。終了コードは 0、`status` は `skipped` で、sudo パスワードも使いません。

次がすべて一致すると、ホストは最新と判断されます。

- **ソースの識別子:**
  - `source=git`: ブランチまたはタグが指すコミット。`git ls-remote` で調べます。
  - `source=local`: 手元のチェックアウトのコミットと、コミットしていない変更のハッシュ。
  - `binary_source=file`: ファイルの SHA-256。
  - `binary_source=release`: Release のアーカイブの URL。
- **設定:** `bind`、`ifaces`、`service`、`terminal`、`snmp_trap`、`dhcp_iface`、`dhcp_iface_addr`、`templates`、`allow_insecure`、`prefix`。
- **インストール済みのバイナリ**が記録と同じ。ロールバックや手動の置き換えがあれば、もう一度デプロイします。
- **サービス:** サービスとして入れる場合は、`wpg.service` が動いていてヘルスチェックに応答する。

`wpg --version` はコミットを含まないので、比較にはホストの `/usr/local/share/wpg/deploy.stamp` を使います。デプロイのたびに、ソースの識別子、設定、バイナリの SHA-256、日時をこのファイルに記録します。パスワードは記録しません。

ソースを特定できないとき (Git が無い、参照を解決できない) は、警告を出して通常どおりデプロイします。同じバイナリを入れ直しても `wpg.prev` は上書きしないので、1 つ前のバージョンにロールバックできます。

### `--dry-run` / `-DryRun` と `--yes`: 設定を確かめる

`--yes` と組み合わせると、スクリプトは接続してホストの情報を読み、必要なパスワードがそろっているかを調べます。sudo パスワードは実際に試します。その後、実行するはずのコマンドを表示します。ホストは変更せず、デプロイ用の鍵も登録しません。CI で設定を確かめるのに使えます。

接続せずに回答ファイルだけを確かめるには、`--check-config` / `-CheckConfig` を使います。

### 複数台に入れる

回答ファイルの `[host <名前>]` セクション 1 つが、1 台のホストに対応します。最初のセクションより前に書いたキーは全台に適用され、セクション内の値が優先されます。`host=` を省くと、セクション名がホスト名になります。

```ini
# lab.conf
user=cisco
binary_source=build
source=git
git_ref=v0.2.0
sudo_password_file=sudo.pw

[host r1]
host=192.0.2.11
ifaces=ens3

[host r2]
host=192.0.2.12
ifaces=ens3,ens4
bind=127.0.0.1:8080
```

`--targets` / `-Targets` を使うと、ホストの一覧を別のファイルに分けられます。1 行に 1 台を `[user@]host[:port]` の形で書き、後ろに `キー=値` を並べられます。相対パスは一覧ファイルのあるフォルダが基準です。

```text
# hosts.txt
cisco@192.0.2.11 ifaces=ens3
cisco@192.0.2.12:2222 ifaces=ens3,ens4
```

```sh
scripts/deploy.sh --config lab.conf --yes --parallel 2
scripts/deploy.sh --config common.conf --targets hosts.txt --yes --json > result.json
```

```powershell
.\scripts\deploy.ps1 -ConfigFile .\lab.conf -Yes -Parallel 2
```

各ホストは別のプロセスで実行されます。同時に実行する台数は `--parallel` / `-Parallel` で指定します (既定 1)。ホストごとのログは `~/.local/state/wpg/deploy-<時刻>/` に残ります。Windows では `%LOCALAPPDATA%\wpg\deploy-logs\deploy-<時刻>\` です。最後に表を表示し、1 台でも失敗すると終了コード 6 で終わります。

```text
結果
  NAME HOST                     STATUS    EXIT VERSION      DETAIL
  r1   cisco@192.0.2.11         ok        0    0.2.0        git:5d0c1e2...
  r2   cisco@192.0.2.12         skipped   0    0.2.0        git:5d0c1e2...
  r3   cisco@192.0.2.13         failed    2                 cannot connect to cisco@192.0.2.13 (port 22): ssh: connect to host ...
成功 2 台、失敗 1 台
```

### 定期実行

#### Windows (タスク スケジューラ)

ウィザードが表示する `schtasks` の行をコマンド プロンプトに貼り付けます。手で作る場合は次のとおりです。

```bat
schtasks /Create /TN "wpg deploy lab" /SC WEEKLY /D SUN /ST 03:17 ^
  /TR "powershell.exe -NoProfile -ExecutionPolicy Bypass -File C:\work\web-packet-generator\scripts\deploy.ps1 -ConfigFile C:\Users\you\AppData\Roaming\wpg\lab.conf -Yes -SkipIfCurrent"
```

- ログオフ中も実行するには `/RU <ユーザ名> /RP` を加えます。
- DPAPI ファイルを使う場合は、ファイルを作ったユーザでタスクを実行します。
- 終了コードはタスク スケジューラの「前回の実行結果」に出ます。ログは `%LOCALAPPDATA%\wpg\deploy-logs\` にあります。

#### Linux / macOS (cron)

```sh
# crontab -e
17 3 * * 0 /home/you/web-packet-generator/scripts/deploy.sh --config /home/you/.config/wpg/lab.conf --yes --skip-if-current >/dev/null 2>&1
```

cron では環境変数を使いにくくなります。sudo にパスワードが必要なら、自分で作って `chmod 600` したファイルを回答ファイルの `sudo_password_file=` に指定するか、ホスト側でデプロイ用のユーザに `NOPASSWD` を設定します。

#### Linux (systemd ユーザタイマー)

```ini
# ~/.config/systemd/user/wpg-deploy.service
[Unit]
Description=wpg unattended deploy

[Service]
Type=oneshot
ExecStart=%h/web-packet-generator/scripts/deploy.sh --config %h/.config/wpg/lab.conf --yes --skip-if-current
```

```ini
# ~/.config/systemd/user/wpg-deploy.timer
[Timer]
OnCalendar=Sun 03:17
Persistent=true

[Install]
WantedBy=timers.target
```

```sh
systemctl --user daemon-reload && systemctl --user enable --now wpg-deploy.timer
journalctl --user -u wpg-deploy      # 実行結果
```

### CI から (GitHub Actions の例)

SSH 鍵と sudo パスワードはリポジトリのシークレットに入れます。ホストの公開鍵を `known_hosts` に入れておくと、初回の接続で未知のホスト鍵を受け入れずに済みます。

```yaml
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: deploy to the lab
        env:
          WPG_DEPLOY_SUDO_PASSWORD: ${{ secrets.LAB_SUDO_PASSWORD }}
          WPG_DEPLOY_ADMIN_PASSWORD: ${{ secrets.LAB_ADMIN_PASSWORD }}
        run: |
          install -m 700 -d ~/.ssh
          printf '%s\n' "${{ secrets.LAB_SSH_KEY }}" > ~/.ssh/lab_ed25519 && chmod 600 ~/.ssh/lab_ed25519
          printf '%s\n' "${{ secrets.LAB_KNOWN_HOSTS }}" >> ~/.ssh/known_hosts
          scripts/deploy.sh --config deploy/lab.conf --yes --skip-if-current --json \
            --set identity=$HOME/.ssh/lab_ed25519 --set source=git --set git_ref=${{ github.sha }} > deploy-result.json
      - uses: actions/upload-artifact@v4
        if: always()
        with:
          name: deploy-result
          path: deploy-result.json
```

### 自動実行のオプション一覧

| deploy.sh | deploy.ps1 | 意味 |
|---|---|---|
| `--config <file>` | `-ConfigFile <file>` | 回答ファイル。 |
| `--yes` | `-Yes` | 何も質問しない。 |
| `--json` | `-Json` | 結果の JSON を標準出力に出す。 |
| `--skip-if-current` | `-SkipIfCurrent` | ホストが最新なら何もしない。 |
| `--dry-run` | `-DryRun` | 確認してコマンドを表示するだけで、何も変更しない。 |
| `--check-config` | `-CheckConfig` | 接続せずに、回答ファイルを確かめて設定を表示する。 |
| `--targets <file>` | `-Targets <file>` | ホストの一覧ファイル。 |
| `--section <name>` | `-Section <name>` | 回答ファイルの 1 つのセクションだけ。 |
| `--parallel <n>` | `-Parallel <n>` | 同時に入れる台数。 |
| `--set <key=value>` | `-Set "key=value"` | 回答ファイルのキーを上書きする (複数指定可)。 |
| `--log <file>` | `-LogFile <file>` | ログファイル。既定は `~/.local/state/wpg/` または `%LOCALAPPDATA%\wpg\deploy-logs\` の下。 |

## アップグレードとロールバック

アップグレードするには、同じデプロイをもう一度実行します。ウィザードでは「前回の設定を使いますか?」で Enter を押します。新しいバイナリが古いバイナリを置き換え、サービスが再起動します。設定とデータは残ります。バックアップと移行については [アップグレード](upgrade.md) を参照してください。

新しいバージョンに問題があれば、ウィザードのメニューで「ロールバック」を選ぶか、次を実行します。

```sh
scripts/deploy.sh ubuntu@192.0.2.10 --rollback
```

```powershell
.\scripts\deploy.ps1 -HostName 192.0.2.10 -User ubuntu -Rollback
```

ロールバックは `wpg` と `wpg.prev` を入れ替えるので、もう一度実行するとロールバック前に戻ります。

## セキュリティ

- **SSH パスワードは、鍵の登録に 1 回だけ使います。** スクリプトはパスフレーズ無しのデプロイ用の鍵を作り、公開鍵をホストの `~/.ssh/authorized_keys` に追記します。鍵は `~/.ssh/wpg_deploy_ed25519`、Windows では `%USERPROFILE%\.ssh\wpg_deploy_ed25519` です。
- **SSH パスワードの渡し方。** `deploy.sh` は、`sshpass` が入っていれば `sshpass` を使います。それ以外では一時的な `SSH_ASKPASS` ヘルパーを使います。このヘルパーには OpenSSH 8.4 以降が必要です。パスワードは環境変数で渡し、ファイルには書きません。ヘルパーはすぐに削除します。どちらも使えなければ、ssh 自身がもう一度パスワードを聞きます。
- **デプロイ用の鍵を無効にするには、** ホストの `~/.ssh/authorized_keys` から `wpg-deploy@...` の行を削除します。
- **sudo パスワードと管理者パスワードは、ssh の標準入力で渡します** (`sudo -S`、`cat > /tmp/wpg-deploy.*/password`)。コマンドライン、プロセス一覧、手元のディスクには現れません。保存した回答ファイルにもパスワードは入りません。
- **ホスト鍵。** 初めて接続するホストの鍵は自動で受け入れます (`StrictHostKeyChecking=accept-new`)。変わった鍵は拒否します。検証ネットワーク以外では、先に `ssh` で一度接続して指紋を確認してください。
- **ホスト上の管理者パスワード。** `/etc/wpg/password` (`0640 root:wpg`) に置かれ、wpg が起動時にハッシュ化します。
- **自動実行**では、パスワードを環境変数、自分で作るファイル、Windows では DPAPI で暗号化したファイルから読みます。[質問なしでパスワードを渡す](#質問なしでパスワードを渡す) を参照。
- **管理用インタフェースは送信インタフェースに含めないでください。** 管理用インタフェースに試験トラフィックが流れると、SSH 接続が切れることがあります。ウィザードの既定値は管理用インタフェースを除いています。

## Web ターミナルと SNMP トラップ受信

`--terminal` / `--snmp-trap` (`-Terminal` / `-SnmpTrap`、またはウィザードの質問) を指定すると、`/etc/wpg/wpg.toml` に次の行を書きます。

```toml
[terminal]
enabled = true
allowed_targets = []

[snmp]
trap_listen = "0.0.0.0:162"
```

- 書き込むのは、**このデプロイで新しく作った `wpg.toml` だけ**です。既存の `wpg.toml` は変更しません。代わりに、追記する行と `sudo systemctl restart wpg` を表示します。
- 古い wpg は、知らないキーがあると起動しません。そのため、入れたバイナリの `wpg config validate` がこの行を受け付けるときだけ書き込みます。受け付けなければ、警告を出して書き込みません。
- UDP 162 は特権ポートです。`trap_listen` があると、drop-in でサービスに `CAP_NET_BIND_SERVICE` を与えます (`/etc/systemd/system/wpg.service.d/bind-service.conf`)。`--dhcp-iface` を指定したときも同じ drop-in を追加します。
- ufw が有効なら、`sudo ufw allow 162/udp` を案内します。

## ホストに置かれるもの

| パス | 内容 | デプロイで書き換えるか |
|---|---|---|
| `/usr/local/bin/wpg`、`wpg.prev` | 現在のバイナリと 1 つ前のバイナリ | する |
| `/usr/local/share/wpg/templates/` | サンプルテンプレート (テンプレートライブラリ) | する |
| `/usr/local/share/wpg/deploy.stamp` | 最後にデプロイしたソースと設定の記録 (`--skip-if-current` 用)。パスワードは含みません。 | する |
| `/etc/systemd/system/wpg.service` | `packaging/systemd/wpg.service` の unit | する |
| `/etc/systemd/system/wpg.service.d/` | `allow-insecure.conf` (`--allow-insecure`)、`bind-service.conf` (SNMP トラップ受信、DHCP のインタフェース) | する |
| `/etc/wpg/wpg.env` | `WPG_SERVER__BIND`、`WPG_TX__ALLOWED_IFACES`、`WPG_TEMPLATES__LIBRARY_PATHS`、`WPG_AUTH__PASSWORD_FILE`、`WPG_DHCP__IFACE`、`WPG_LOG__ANSI` | する |
| `/etc/wpg/wpg.toml` | 設定ファイル全体 (`wpg config init`) | **しない** (初回のみ作成) |
| `/etc/wpg/password` | 管理者パスワード | 指定したときのみ |
| `/var/lib/wpg/` | データディレクトリ: データベース、ユーザテンプレート、TLS 証明書 | しない |
| `~/wpg-build/`、`~/.cargo/`、`~/.rustup/` (SSH ユーザ) | ホスト上でビルドしたときのソース、ビルドキャッシュ、Rust ツールチェーン | ビルド時のみ |

環境変数は `wpg.toml` より優先されます。`wpg.env` のキーはデプロイのオプションで変更し、それ以外は `wpg.toml` で設定してください。unit 自体については [サービスとして動かす](services.md) を参照してください。

## `--dpdk`: ホストの準備のみ

> `--dpdk` はホストを準備するだけです。`dpdk` バックエンドを使うには、ほかに 3 つ必要です。`--features dpdk` 付きでビルドしたバイナリ、`vfio-pci` にバインドした NIC、`tx.dpdk_eal_args` の EAL 引数です。[DPDK / AF_XDP のセットアップ](dpdk-afxdp.md#dpdk) を参照してください。

`--dpdk` を付けると、スクリプトは次を行います。

- 2 MiB の hugepage を `--hugepages` 枚確保し、起動時にも確保されるようにします (`/etc/sysctl.d/80-wpg-hugepages.conf`)。既定は 1024 枚で、2 GiB です。
- `/dev/hugepages` に何もマウントされていなければ、`hugetlbfs` をマウントします。
- `vfio-pci` を読み込み、起動時にも読み込まれるようにします (`/etc/modules-load.d/wpg-dpdk.conf`)。
- IOMMU グループが無ければ警告します。仮想 IOMMU の無い CML2 の VM でよく起きます。

`dpdk` feature 付きのバイナリは `scripts/build.sh --dpdk` でビルドします。`--build-on-host` と組み合わせると、ホスト上で `--features dpdk` 付きでビルドします。

スクリプトは NIC を `vfio-pci` にバインドしません。バインドするとインタフェースがカーネルから外れ、SSH 接続が切れることがあるためです。NIC は `dpdk-devbind.py` を使って手動でバインドしてください。[DPDK / AF_XDP のセットアップ](dpdk-afxdp.md) を参照してください。

## トラブルシューティング

| 症状 | 原因 | 対処 |
|---|---|---|
| `ssh / scp が見つかりません` (Windows) | OpenSSH クライアントが入っていません。 | オプション機能の「OpenSSH クライアント」を追加します。管理者として開いた PowerShell では `Add-WindowsCapability -Online -Name OpenSSH.Client~~~~0.0.1.0`。 |
| 接続できない / タイムアウト | アドレス、ポート、ユーザ名の誤り、またはホストに届いていません。 | 手動で `ssh -p 22 user@host` を試します。CML2 では、ノードに管理用リンク (External Connector) が必要です。 |
| `公開鍵を登録できませんでした` | パスワードの誤り、またはサーバでパスワード認証が無効です (`PasswordAuthentication no`)。 | 既存の鍵ファイルを選ぶか、ホスト側で鍵を登録します。 |
| `鍵でログインできません` | サーバで公開鍵認証が無効、または `~/.ssh` の権限が緩すぎます。 | ホストで `chmod 700 ~/.ssh; chmod 600 ~/.ssh/authorized_keys` を実行します。 |
| `sudo に失敗しました` | sudo パスワードの誤り、またはユーザが sudo グループに入っていません。 | ホストで `sudo usermod -aG sudo <user>` を実行します。 |
| ステップ「パッケージの導入」で失敗 | ホストがインターネットに出られない、または自動更新が apt をロックしています。 | プロキシがある場合は `/etc/apt/apt.conf.d/` と `~/.bashrc` に設定します。数分後に再実行します。 |
| ステップ「ビルド」で `killed` / `signal: 9` | メモリ不足です。 | スワップを追加して再実行します: `sudo fallocate -l 4G /swapfile && sudo chmod 600 /swapfile && sudo mkswap /swapfile && sudo swapon /swapfile`。 |
| ビルドが毎回失敗する | ビルド用のディレクトリが壊れています。 | ホストで `rm -rf ~/wpg-build` を実行してから、もう一度デプロイします。 |
| `the uploaded binary does not run on this host` | バイナリがホストの glibc または CPU に合っていません。 | ホスト上でのビルドを選びます。 |
| ヘルスチェックが失敗 | サーバが起動していません。ポートが使用中か、ループバック以外のアドレスなのに管理者パスワードがありません。 | ホストで `sudo journalctl -u wpg -n 50` を確認します。使用中のポートは `sudo ss -ltnp` で調べます。 |
| ブラウザから開けない | ファイアウォールがポートを塞いでいる、CML2 の外部接続が無い、または wpg が `127.0.0.1` で待ち受けています。 | ポートを開け (`sudo ufw allow 8080/tcp`)、CML2 の接続を確認します。`127.0.0.1` の場合は SSH トンネルを使います。 |
| `does not support [terminal]` / `[snmp]` | 入れた wpg が、その機能に対応していない古いバージョンです。 | 新しいソースでデプロイし直します。 |
| 日本語が文字化けする (Windows) | `deploy.ps1` を編集して、別の文字コードで保存しています。 | `deploy.ps1` を UTF-8 (BOM 付き) で保存します。 |

## 確認状況

**`deploy.ps1` / `deploy.bat` は Windows で実行していません。** CI ではパースと PowerShell 5.1 の構文チェックしかしていないので、自動実行の部分も Windows では未確認です。CML2 のノードと実機でも、まだ何も確認していません。

`deploy.sh` は、sshd と、systemd の代わりの簡易な `systemctl` を入れた Ubuntu 24.04 コンテナに対して実行しました。

- ウィザード: `sshpass` と `SSH_ASKPASS` の両方でのパスワードによる鍵の登録、sudo パスワード、インタフェースの選択、回答の保存と再利用、ロールバックのメニュー。
- ホスト上でのビルド: 手元のチェックアウトのアップロード、rustup と trunk の導入から、ヘルスチェックまで。
- 新しい `wpg.toml` への `[terminal]` / `[snmp]` の書き込み (キーに対応するバイナリの代わりにスタブを使用) と、既存の `wpg.toml` を変更しないこと。

systemd が動くコンテナでの以前の確認結果は、そのまま有効です: インストール、パスワード無しでの拒否、`--service` とヘルスチェック、`--rollback`、`--dpdk`。

自動実行は、同じ Ubuntu 24.04 コンテナに対して `deploy.sh` で確認しました。sshd を 2 つ動かし、それぞれ別のマウント名前空間で `/usr/local`、`/etc/wpg`、`/var/lib/wpg` を分けています。

- 回答ファイルと `--yes` による初回のインストール。デプロイ用の鍵は環境変数の SSH パスワードで登録しました。sudo パスワードと管理者パスワードは環境変数から渡し、sudo パスワードはファイルからも渡しました。
- パスワードが足りないときに、質問せずすぐ失敗すること: 鍵も SSH パスワードも無い (2)、sudo パスワードが無いか違う (2)、初回に管理者パスワードが無い (1)、端末でない標準入力で `--yes` が無い (1)。
- `--skip-if-current`: 変化が無ければ sudo パスワード無しでもスキップ。バイナリの更新、設定の変更、ロールバックの後は再デプロイ。
- `--dry-run`、`--check-config`、`--json` の出力 (`python3 -m json.tool` で検証)。
- 複数台: 3 セクションのうち 1 台に接続できない場合に、表と JSON にホストごとの結果が出て、終了コードが 6 になること。`--parallel 2` と `--targets` も確認しました。
- ウィザードの最後での自動実行用ファイルの保存と、そのファイルを使った再実行。

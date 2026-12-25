# Windows へのインストール

対応環境: Windows 10 21H2 以降。リリースバイナリはまだ公開していないため、ソースからビルドします。このページのコマンドは PowerShell 用です。

Windows は Npcap で送信するため、GUI での低〜中レートの利用に向いています。高レートで送信するときは Linux を使ってください。

> **Windows から Linux の検証ホストに wpg を入れる場合**、Windows 上でのビルドは不要です。リポジトリを取得し (`git clone`、または GitHub の **Download ZIP**)、`scripts\deploy.bat` をダブルクリックします。ウィザードが SSH 経由でホスト上に wpg をビルドし、サービスとして登録します。必要なのは Windows 10 / 11 標準の OpenSSH クライアントだけです。[デプロイ](../operations/deploy.md) を参照してください。

## 1. 前提ソフトウェアを入れる

1. [rustup](https://rustup.rs) を、既定の MSVC ツールチェーンでインストールします。Visual Studio Build Tools の「C++ によるデスクトップ開発」がない場合は、rustup がインストールを案内します。
2. [Npcap](https://npcap.com/#download) を既定のオプションでインストールします。Npcap は送信に必要です。WinPcap API 互換モードは不要です。
3. リポジトリを取得し、セットアップスクリプトを実行します。

   ```powershell
   git clone https://github.com/SeiyaFunaokaJP/web-packet-generator.git
   cd web-packet-generator
   .\scripts\setup.ps1              # -Just を付けるとタスクランナー just も入れる
   ```

   PowerShell がスクリプトの実行を拒否する場合は、`powershell -ExecutionPolicy Bypass -File .\scripts\setup.ps1` を使います。
4. 任意: `tshark` を使う場合は Wireshark をインストールします。

`setup.ps1` は、バージョンを固定した Rust ツールチェーンと WASM ターゲット、ビルド済みの `trunk` (Web UI のバンドラ)、Npcap SDK を入れます。Npcap SDK は `C:\Npcap-SDK` に展開されます。その後、C++ ビルドツールや Npcap など、まだ足りないものを表示します。バージョンは `rust-toolchain.toml` と `scripts\versions.env` で固定しています。

## 2. ビルドする

```powershell
.\scripts\build.ps1 -Release       # または: just release
```

SDK が見つかると `==> Npcap SDK: LIBPCAP_LIBDIR=...` と表示され、最後に `==> done: target\release\wpg.exe` と表示されます。

| コマンド | 結果 |
|---|---|
| `.\scripts\build.ps1` | デバッグビルド (`target\debug\wpg.exe`)。SDK が見つかれば Npcap バックエンドを組み込みます。 |
| `.\scripts\build.ps1 -Release` | 最適化ビルド (`target\release\wpg.exe`)。SDK の検出は同じです。 |
| `.\scripts\build.ps1 -NoPcap` | Npcap バックエンドなしでビルドします。このビルドは送信できません。 |
| `.\scripts\build.ps1 -Features pcap` | Npcap バックエンドを必須にします。SDK が見つからない場合、ビルドはエラーで止まります。 |
| `Get-Help .\scripts\build.ps1 -Detailed` | すべてのパラメータ |

注意点が 2 つあります。

- **Npcap SDK がない場合。** ビルドは警告付きで成功しますが、できた `wpg.exe` は送信できません。Windows で送信できるのは Npcap バックエンド (`pcap` feature) だけで、そのリンクに SDK が必要です。
- **trunk がない場合。** Web UI のビルドは警告付きで省略されます。サーバーは古い Web UI を表示するか、Web UI を表示しません。

`build.ps1` は、次の場所から SDK を探します。

| 場所 | 備考 |
|---|---|
| `C:\Npcap-SDK` | `setup.ps1` の展開先 |
| `C:\npcap-sdk-<バージョン>` | SDK の zip と同じ名前。複数ある場合は最新のバージョンを使います。 |
| 環境変数 `NPCAP_SDK` で指定したディレクトリ | |
| 環境変数 `LIBPCAP_LIBDIR` | SDK の `Lib\x64` ディレクトリを指定します。 |

## 3. 権限なしでビルド結果を確認する

```powershell
.\target\release\wpg.exe doctor
.\target\release\wpg.exe render templates\examples\arp-sweep.wpg.yaml -o $env:TEMP\arp.pcapng
```

## 4. 送信を許可する

`wpg doctor` の出力で、次の行を確認します。

| チェック | fail のとき |
|---|---|
| `npcap` | Npcap がインストールされていません。<https://npcap.com/#download> からインストールしてください。 |
| `backend.pcap` | `build.ps1` が Npcap SDK を見つけられませんでした。`.\scripts\setup.ps1` を実行してから、ビルドし直してください。 |
| `caps.raw_socket` | Npcap が「Restrict Npcap driver's access to Administrators only」付きでインストールされています。送信するときは PowerShell を管理者として開くか、このオプションを外して Npcap を入れ直してください。 |

Npcap を既定のオプションで入れていれば、通常の PowerShell から送信できます。[権限設定](permissions.md) を参照してください。

## 5. サーバーを起動する

```powershell
.\scripts\run.ps1                  # または: .\target\release\wpg.exe serve
```

wpg は `127.0.0.1:8080` で待ち受け、`.\templates` のテンプレートを読み込みます。<http://127.0.0.1:8080> を開き、[初回ログイン](first-login.md) に進んでください。

Windows ファイアウォールが `wpg.exe` の許可を求めることがあります。プライベートネットワークを許可するのは、wpg がローカル以外のアドレスで待ち受ける場合だけにしてください。

## 6. 最初のフレームを送る

```powershell
.\target\release\wpg.exe ifaces
.\target\release\wpg.exe send templates\examples\arp-sweep.wpg.yaml -i <インタフェース> --rate 1000pps
```

インタフェース名には、`wpg ifaces` が表示する `{GUID}` を使います。`tshark -D` が表示する `\Device\NPF_{GUID}` の形式も使えます。送信は、自分が所有するか、試験を許可されたネットワークでだけ行ってください。

実ネットワークに出さずに送信を試すには:

- Hyper-V の `vEthernet (Default Switch)` や VMware のホストオンリーアダプタなど、ホストオンリーの仮想アダプタを使います。
- `wpg capture -i <インタフェース> --backend pcap --include-outgoing` または `tshark` でアダプタを監視します。
- Npcap のループバックアダプタ (`\Device\NPF_Loopback`) は使わないでください。Ethernet フレームを受け付けないため、送信は `PacketSendPacket failed ... (50)` で失敗します。

続けて [ARP スイープのチュートリアル](../tutorials/arp-sweep.md) に進んでください。

## リリースアーカイブを使う

リリースアーカイブ `wpg-<version>-x86_64-pc-windows-msvc.zip` には、Web UI と Npcap バックエンドを組み込んだ `wpg.exe`、サンプルテンプレート、`packaging\windows\wpg-service.ps1` が入っています。アーカイブにコード署名はしていません。

ダウンロードしたファイルを検証し、展開する前に「インターネットからダウンロードした」印を外します。

```powershell
(Get-FileHash .\wpg-0.2.0-x86_64-pc-windows-msvc.zip -Algorithm SHA256).Hash   # SHA256SUMS と比べる
Unblock-File .\wpg-0.2.0-x86_64-pc-windows-msvc.zip
Expand-Archive .\wpg-0.2.0-x86_64-pc-windows-msvc.zip -DestinationPath "C:\Program Files\wpg"
```

それでも SmartScreen が「Windows によって PC が保護されました」と表示した場合は、一度だけ **詳細情報 → 実行** を選びます。

Npcap は同梱していません。無償版のライセンスでは再配布できないためです。Npcap は自分でインストールしてください。WinPcap API 互換モードの有無は問いません。

`wpg.exe` は Npcap がなくても起動し、`pcap` バックエンドを初めて使うときに `wpcap.dll` を読み込みます。Npcap がない場合の動作は次のとおりです。

- `wpg doctor` は `npcap` のチェックを fail にし、<https://npcap.com/#download> を案内します。Npcap がインストール済みに見えるのに `wpcap.dll` が `System32\Npcap` にも `System32` にもない場合は、warn になります。
- 送信は `Npcap is not installed; install it from https://npcap.com/#download and run wpg doctor` で止まります。
- `scripts\build.ps1` は、ビルドの前に警告を表示します。

起動時に wpg をバックグラウンドで動かす方法は [サービスとして動かす](../operations/services.md) を参照してください。

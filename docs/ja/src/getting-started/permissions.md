# 権限設定

raw フレームの送信には権限が必要で、権限の与え方は OS ごとに異なります。不足しているものは `wpg doctor` で確認できます。`wpg doctor` は、お使いのマシンに合った対処方法を表示します。

テンプレートのファイルへの書き出しと Web UI に、権限は不要です。

## Linux

wpg を root で実行するか、バイナリに capability を付与します。

```sh
sudo setcap cap_net_raw,cap_net_admin+eip /path/to/wpg
```

`wpg doctor` は、このコマンドをバイナリの実際のパスで表示します。`afpacket` バックエンドには `CAP_NET_RAW` が必要です。

- file capability はバイナリを置き換えると失われます。ビルドやアップグレードのたびに `setcap` を実行し直してください。
- `nosuid` でマウントされた場所では、file capability は無視されます。
- systemd では、代わりにユニットで `AmbientCapabilities=CAP_NET_RAW CAP_NET_ADMIN` を指定します。

capability がない場合、送信は次のエラーで止まります。

```text
AF_PACKET needs CAP_NET_RAW: run as root or grant it with `sudo setcap cap_net_raw,cap_net_admin+ep $(command -v wpg)`
```

[CML2 での注意点](../operations/cml2.md) も参照してください。

## macOS

wpg には `/dev/bpf*` の読み書き権限が必要です。次のどちらかを行います。

- `sudo` を付けて wpg を実行する。
- デバイスにアクセスできるようにする (Wireshark の ChmodBPF など)。

`wpg doctor` は、ヒントとして `sudo /path/to/wpg …   (or make /dev/bpf* accessible, e.g. via Wireshark's ChmodBPF)` を表示します。

## Windows

wpg には [Npcap](https://npcap.com/#download) が必要です。WinPcap API 互換モードの有無は問いません。

| Npcap のインストール | `wpg doctor` の `caps.raw_socket` | 対処 |
|---|---|---|
| 既定のオプション | ok (`npcap_admin_only=no`) | 不要です。通常のターミナルから送信できます。 |
| 「Restrict Npcap driver's access to Administrators only」付き | fail | 管理者のターミナルから wpg を実行するか、このオプションを外して Npcap を入れ直します。 |
| 設定を読み取れない | warn | そのまま送信できる場合があります。失敗したら管理者のターミナルを使います。 |
| 未インストール | `npcap` のチェックが fail | Npcap をインストールします。 |

`wpg doctor` は、この設定を `HKLM\SYSTEM\CurrentControlSet\Services\npcap\Parameters` の `AdminOnly` から読み取ります。

## `wpg doctor` で確認する

```sh
wpg doctor            # 1 チェック 1 行。fail には対処方法が付く
wpg doctor --json     # スクリプト向けの同じ内容
```

fail のチェックがあると、終了ステータスは 0 以外になります。Web UI では、ダッシュボードに同じ結果が表示されます。

送信できるかどうかを決めるチェックは次の 3 つです。

| チェック id | fail になる条件 |
|---|---|
| `caps.raw_socket` | このページで説明した raw ソケットの権限がプロセスにない |
| `npcap` | Windows: Npcap がインストールされていない |
| `backend.pcap` | Windows / macOS: バイナリが `pcap` バックエンドなしでビルドされている。この 2 つの OS では、`pcap` バックエンドでしか送信できません。 |

すべてのチェックと対処方法は [FAQ / トラブルシュート](../faq/troubleshooting.md) にあります。

## 送信できる範囲を制限する

管理者は、`wpg.toml` の `[tx] max_rate` と `allowed_ifaces` で、レートの上限と送信できるインタフェースを制限できます。[設定リファレンス](../reference/config.md) を参照してください。

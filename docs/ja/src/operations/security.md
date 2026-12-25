# 認証と TLS

```sh
wpg serve                                  # 127.0.0.1:8080 を開いてパスワードを設定
wpg config set-password                    # または先に wpg.toml へハッシュを保存
wpg serve --bind 0.0.0.0:8080 --tls        # パスワードがあれば任意のアドレスで待ち受け可能
```

## 管理パスワード

管理アカウントは `admin` の 1 つです。パスワードは、次のうち最初に設定されているものを使います。

| 優先順 | 設定元 | 補足 |
|---|---|---|
| 1 | `wpg serve --password <PASSWORD>` | プロセス一覧で他のユーザから見えます。試用時だけにしてください。 |
| 2 | `wpg serve --password-file <FILE>` | ファイルには平文のパスワードか argon2 ハッシュを書きます。 |
| 3 | 環境変数 `WPG_PASSWORD` | 平文のパスワードか argon2 ハッシュ。 |
| 4 | `wpg.toml` の `auth.password_hash` | `wpg config set-password` がパスワードを尋ねて、このキーに書き込みます。スクリプトでは `--stdin` を使います。 |
| 5 | `wpg.toml` の `auth.password_file` | ファイルには平文のパスワードか argon2 ハッシュを書きます。 |
| 6 | 初回のセットアップ画面 | 上のどれも設定されていないときに表示されます。 |

- セットアップ画面と `wpg config set-password` では、8 文字以上のパスワードが必要です。
- 平文のパスワードは起動時に argon2id でハッシュ化し、`<data_dir>/wpg.sqlite` に保存します。パラメータは OWASP の推奨値 (19 MiB、2 パス) です。
- 設定したパスワードを変えると、次回の起動時に既存のセッションはすべて無効になります。

### パスワードが無い間

パスワードを設定するまでは、次のように動作します。

- API は `401 setup_required` を返します。例外は `/api/health`、`/api/version`、`/api/auth/*`、`/api/openapi.json`、`/api/docs` です。
- `wpg serve` はループバック以外のアドレスで待ち受けず、終了コード 2 で終了します。
- セットアップ画面は、サーバ自身 (ループバック) からのリクエストしか受け付けません。

`--allow-insecure` を付けると、後ろの 2 つの制限が外れます。このとき wpg は警告をログに出し、サーバに到達できる人なら誰でもパスワードを設定できます。

## セッションと CSRF

- ログイン後は `wpg_session` Cookie でセッションを識別します。Cookie の値はランダムな 256 ビットのトークンで、`HttpOnly; SameSite=Strict` を付けて発行します。HTTPS では `Secure` も付けます。データベースにはトークンの SHA-256 だけを保存します。
- セッションの有効期間は `auth.session_ttl_secs` (既定 24 時間) で、リクエストのたびに延長されます。
- POST、PUT、DELETE のリクエストでは、セッションの CSRF トークンを `X-CSRF-Token` ヘッダで送ります。トークンは `GET /api/auth/status` と、スクリプトから読める `wpg_csrf` Cookie で受け取れます。
- ログインとセットアップに CSRF トークンは不要ですが、`Content-Type: application/json` のリクエストしか受け付けません。
- WebSocket (`/api/ws` と、Web ターミナルの `/api/terminal/ws`) の接続にもセッション Cookie が必要です。`Origin` が別のホストを指す接続は拒否します。Web ターミナルの安全策は [Web ターミナル](terminal.md#セキュリティ) を参照してください。

API: `GET /api/auth/status`、`POST /api/auth/setup {password, confirm}`、`POST /api/auth/login {password, username?}`、`POST /api/auth/logout`。詳しくは [API リファレンス](../reference/api.md) を参照してください。

## API トークン

スクリプト、CI ジョブ、[`wpg remote`](../reference/cli.md#wpg-remote) は、セッションの代わりに API トークンで認証します。

```sh
# サーバ上で実行 (稼働中でも可)。標準出力にはトークンだけを出力
wpg config token create ci --expires-days 90
# または Web UI の「設定」→「API トークン」

export WPG_SERVER=https://wpg.example.net:8080 WPG_TOKEN=wpg_...
wpg remote jobs start examples-arp-sweep --backend null --count 100 --wait
curl -H "Authorization: Bearer $WPG_TOKEN" "$WPG_SERVER/api/jobs"
```

`wpg remote` はサーバ証明書を検証します。自己署名証明書のサーバには `--insecure` を付けてください。

- **形式**: トークンは `wpg_` に 16 進 64 桁 (ランダムな 256 ビット) を続けたものです。トークンが表示されるのは作成時の 1 回だけです。
- **保存**: データベースには、トークンの SHA-256 と先頭 12 文字 (`wpg_` と 16 進 8 桁) だけを保存します。先頭 12 文字は一覧でトークンを見分けるためのものです。トークンは十分に長いランダム値なので、高速なハッシュで足ります。argon2 を使うと、API リクエストのたびに約 19 MiB と数十ミリ秒かかります。
- **権限**: `Authorization: Bearer <トークン>` を付けたリクエストは、トークンを作成したユーザとして、そのユーザの役割で動作します。細かいスコープはありません。CSRF トークンは不要で、Cookie も発行されません。
- **優先順位**: `Authorization` ヘッダがあるリクエストでは、セッション Cookie を無視します。
- **拒否**: 誤ったトークン、期限切れのトークン、失効したトークンには `401 unauthorized` を返します。失敗は、クライアントのアドレスごとの [ログインのレート制限](#ログインのレート制限) に数えます。
- **有効期限**: 1〜3650 日、または無期限です。パスワードを変えてもトークンは有効なままです。
- **失効**: Web UI、`wpg config token revoke <id>`、`DELETE /api/tokens/{id}` のいずれかで失効させます。失効させるとトークンは削除され、次のリクエストから拒否されます。
- **トークンの管理**: トークンではトークンを管理できません。Bearer のリクエストには `/api/tokens` が `403 forbidden` を返します。作成と失効は、セッション (Web UI) か、サーバ上の `wpg config token` で行います。admin はすべてのユーザのトークンを表示・失効できます。その他のユーザが扱えるのは自分のトークンだけです。
- **監査**: トークンの作成、失効、拒否は監査ログに記録します。最終使用日時の記録は、最大で 1 分に 1 回です。

API: `GET /api/tokens`、`POST /api/tokens {name, expires_in_days?}` (`{token, secret}` を返す)、`DELETE /api/tokens/{id}`。

## ログインのレート制限

ログインの失敗は、クライアントのアドレスごとに 1 分あたり 5 回まで許可します。それを超えたクライアントは 1 分間ロックアウトされます。ロックアウトが繰り返されるたびに時間は 2 倍になり、最大 15 分です。ロックアウト中のログインには `429 rate_limited` を返し、`details.retry_after_secs` と `Retry-After` ヘッダで待ち時間を示します。

すべてのログイン試行を `login_attempts` テーブルに記録し、30 日間保持します。リバースプロキシの後ろでは、全クライアントがプロキシのアドレスを共有します。

## 監査ログ

次のイベントを、ユーザ名とクライアントのアドレスを付けて `wpg::audit` ターゲットでログに記録します。

- ログイン、ログイン失敗、ログアウト、初回のセットアップ
- API トークンの作成、失効、拒否
- ジョブの操作 (作成、開始、一時停止、再開、停止、削除) とキャプチャの操作
- Web ターミナルのセッション

これらのイベントだけを出力するには `RUST_LOG=wpg::audit=info` を指定します。

## TLS

- **自己署名証明書**: `wpg serve --tls` または `server.self_signed_tls = true` を指定すると、自己署名の ECDSA 証明書を `<data_dir>/tls/` に生成し、次回以降の起動でも再利用します。証明書の有効期間は 800 日で、期限の約 1 か月前に作り直します。対象は `localhost`、`127.0.0.1`、`::1`、bind アドレス、ホスト名です。起動時に SHA-256 フィンガープリントを表示するので、ブラウザに表示される値と照合できます。
- **自前の証明書**: `wpg.toml` に `[server.tls] cert = "...", key = "..."` (PEM ファイル) を指定します。自己署名証明書より優先されます。
- TLS のポートでは平文の HTTP に応答せず、HTTPS へのリダイレクトもしません。

リバースプロキシ (nginx、Caddy) を使う場合は、wpg を `127.0.0.1` で待ち受けさせ、TLS はプロキシで終端します。`/api/ws` の WebSocket アップグレードも転送してください。プロキシが `Host` ヘッダを書き換える場合は、`server.base_url` に公開 URL を設定します。設定しないと、WebSocket の接続が `Origin` の検査で拒否されます。

## セキュリティヘッダ

すべての応答に次のヘッダを付けます。

| ヘッダ | 値 |
|---|---|
| `Content-Security-Policy` | `default-src 'self'`。スクリプトは、サーバから配信するもの、`'wasm-unsafe-eval'`、起動用インラインスクリプトのハッシュだけを許可。インラインスタイルを許可。`connect-src 'self' ws: wss:`。`frame-ancestors 'none'` |
| `X-Content-Type-Options` | `nosniff` |
| `X-Frame-Options` | `DENY` |
| `Referrer-Policy` | `no-referrer` |
| `Cross-Origin-Opener-Policy` | `same-origin` |
| `Permissions-Policy` | カメラ、マイク、位置情報、決済、USB を無効化 |

`/api/docs` の Swagger UI には、インラインスクリプトを許可する緩いポリシーを適用します。

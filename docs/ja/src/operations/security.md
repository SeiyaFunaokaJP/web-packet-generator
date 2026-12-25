# 認証と TLS

```sh
wpg serve                                  # 127.0.0.1:8080 を開いてパスワードを設定
wpg config set-password                    # または先に wpg.toml へハッシュを保存
wpg serve --bind 0.0.0.0:8080 --tls        # パスワードがあれば任意のアドレスで待ち受け可能
```

## 管理パスワード

管理アカウントは `admin` の 1 つです。パスワードは、次のうち最初に設定されているものを使います。

1. `wpg serve --password <PASSWORD>`。プロセス一覧で他のユーザーからパスワードが見えるので、試用時だけにしてください。
2. `wpg serve --password-file <FILE>`
3. 環境変数 `WPG_PASSWORD`
4. `wpg.toml` の `auth.password_hash`。`wpg config set-password` がパスワードを尋ねて、このキーに書き込みます。スクリプトでは `--stdin` を使います。
5. `wpg.toml` の `auth.password_file`
6. 初回のセットアップ画面

2、3、5 には、平文のパスワードか argon2 ハッシュを指定します。平文のパスワードは、起動時に argon2id でハッシュ化します。セットアップ画面と `wpg config set-password` では、8 文字以上が必要です。設定したパスワードを変えると、次回の起動時に既存のセッションはすべて無効になります。

### パスワードが無い間

パスワードを設定するまでは、次のように動作します。

- API は `401 setup_required` を返します。例外は `/api/health`、`/api/version`、`/api/auth/*`、`/api/openapi.json`、`/api/docs` です。
- `wpg serve` はループバック以外のアドレスで待ち受けず、終了コード 2 で終了します。
- セットアップ画面は、サーバー自身からのリクエストしか受け付けません。

`--allow-insecure` を付けると、後ろの 2 つの制限が外れます。このとき、サーバーに到達できる人なら誰でもパスワードを設定できます。

## セッションと CSRF

- セッションは `wpg_session` Cookie で識別します。Cookie には `HttpOnly; SameSite=Strict` を付け、HTTPS では `Secure` も付けます。
- セッションの有効期間は `auth.session_ttl_secs` (既定 24 時間) で、リクエストのたびに延長されます。
- POST、PUT、DELETE のリクエストでは、セッションの CSRF トークンを `X-CSRF-Token` ヘッダで送ります。トークンは `GET /api/auth/status` と、スクリプトから読める `wpg_csrf` Cookie で受け取れます。
- ログインとセットアップに CSRF トークンは不要ですが、`Content-Type: application/json` のリクエストしか受け付けません。
- WebSocket (`/api/ws` と、Web ターミナルの `/api/terminal/ws`) の接続にもセッション Cookie が必要です。`Origin` が別のホストを指す接続は拒否します。Web ターミナルの安全策は [Web ターミナル](terminal.md#セキュリティ) を参照してください。

API: `GET /api/auth/status`、`POST /api/auth/setup {password, confirm}`、`POST /api/auth/login {password, username?}`、`POST /api/auth/logout`。詳しくは [API リファレンス](../reference/api.md) を参照してください。

## API トークン

スクリプト、CI ジョブ、[`wpg remote`](../reference/cli.md#wpg-remote) は、セッションの代わりに API トークンで認証します。

```sh
# サーバー上で実行 (稼働中でも可)。標準出力にはトークンだけを出力
wpg config token create ci --expires-days 90
# または Web UI の「設定」→「API トークン」

export WPG_SERVER=https://wpg.example.net:8080 WPG_TOKEN=wpg_...
wpg remote jobs start examples-arp-sweep --backend null --count 100 --wait
curl -H "Authorization: Bearer $WPG_TOKEN" "$WPG_SERVER/api/jobs"
```

`wpg remote` はサーバー証明書を検証します。自己署名証明書のサーバーには `--insecure` を付けてください。

- トークンは `wpg_` に 16 進 64 桁を続けたものです。表示されるのは作成時の 1 回だけです。一覧には先頭 12 文字だけが出ます。
- `Authorization: Bearer <トークン>` を付けたリクエストは、トークンを作成したユーザーとして、そのユーザーの役割で動作します。細かいスコープはありません。CSRF トークンは不要で、セッション Cookie は無視されます。
- 誤ったトークン、期限切れのトークン、失効したトークンには `401 unauthorized` を返します。失敗は、クライアントのアドレスごとの [ログインのレート制限](#ログインのレート制限) に数えます。
- 有効期限は 1〜3650 日、または無期限です。パスワードを変えてもトークンは有効なままです。
- 失効は、Web UI、`wpg config token revoke <id>`、`DELETE /api/tokens/{id}` のいずれかで行います。失効したトークンは、次のリクエストから拒否されます。
- トークンではトークンを管理できません。Bearer のリクエストには `/api/tokens` が `403 forbidden` を返します。Web UI か、サーバー上の `wpg config token` を使ってください。admin はすべてのユーザーのトークンを表示・失効できます。その他のユーザーが扱えるのは自分のトークンだけです。

API: `GET /api/tokens`、`POST /api/tokens {name, expires_in_days?}` (`{token, secret}` を返す)、`DELETE /api/tokens/{id}`。

## ログインのレート制限

ログインの失敗は、クライアントのアドレスごとに 1 分あたり 5 回まで許可します。それを超えたクライアントは 1 分間ロックアウトされます。ロックアウトが繰り返されるたびに時間は 2 倍になり、最大 15 分です。ロックアウト中のログインには `429 rate_limited` を返し、`details.retry_after_secs` と `Retry-After` ヘッダで待ち時間を示します。

ログイン試行はすべて `login_attempts` テーブルに 30 日間残します。リバースプロキシの後ろでは、全クライアントがプロキシのアドレスを共有します。

## 監査ログ

次のイベントを、ユーザー名とクライアントのアドレスを付けて `wpg::audit` ターゲットでログに記録します。

- ログイン、ログイン失敗、ログアウト、初回のセットアップ
- API トークンの作成、失効、拒否
- ジョブの操作 (作成、開始、一時停止、再開、停止、削除) とキャプチャの操作
- Web ターミナルのセッション

これらのイベントだけを出力するには `RUST_LOG=wpg::audit=info` を指定します。

## TLS

- `wpg serve --tls` または `server.self_signed_tls = true` を指定すると、自己署名証明書を `<data_dir>/tls/` に生成し、次回以降の起動でも再利用します。証明書の有効期間は 800 日で、期限の約 1 か月前に作り直します。対象は `localhost`、`127.0.0.1`、`::1`、bind アドレス、ホスト名です。起動時に SHA-256 フィンガープリントを表示するので、ブラウザに表示される値と照合できます。
- 自前の証明書を使うには、`wpg.toml` に `[server.tls] cert = "...", key = "..."` (PEM ファイル) を指定します。自己署名証明書より優先されます。
- TLS のポートでは平文の HTTP に応答せず、HTTPS へのリダイレクトもしません。

リバースプロキシ (nginx、Caddy) を使う場合は、wpg を `127.0.0.1` で待ち受けさせ、TLS はプロキシで終端します。`/api/ws` の WebSocket アップグレードも転送してください。プロキシが `Host` ヘッダを書き換える場合は、`server.base_url` に公開 URL を設定します。設定しないと、WebSocket の接続が `Origin` の検査で拒否されます。

## セキュリティヘッダ

すべての応答に Content Security Policy を付けます。スクリプトはサーバーから配信するものだけを許可し、フレームへの埋め込みを禁止します (`frame-ancestors 'none'`)。あわせて `X-Content-Type-Options: nosniff`、`X-Frame-Options: DENY`、`Referrer-Policy: no-referrer`、`Cross-Origin-Opener-Policy: same-origin`、制限的な `Permissions-Policy` も付けます。`/api/docs` の Swagger UI には、インラインスクリプトを許可する緩いポリシーを適用します。

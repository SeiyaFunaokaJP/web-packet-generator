# Authentication and TLS

```sh
wpg serve                                  # 127.0.0.1:8080: open it and set the password
wpg config set-password                    # or: store a hash in wpg.toml first
wpg serve --bind 0.0.0.0:8080 --tls        # with a password, any address is allowed
```

## Admin password

wpg has one admin account, `admin`. The password comes from the first of these sources that is set:

1. `wpg serve --password <PASSWORD>`. Other users can see the password in the process list, so use this option only for quick tests.
2. `wpg serve --password-file <FILE>`.
3. The environment variable `WPG_PASSWORD`.
4. `auth.password_hash` in `wpg.toml`. `wpg config set-password` prompts for the password and writes this key. Use `--stdin` in scripts.
5. `auth.password_file` in `wpg.toml`.
6. The first-run setup screen.

Sources 2, 3 and 5 hold the plain-text password or an argon2 hash. wpg hashes plain-text passwords with argon2id at startup. The setup screen and `wpg config set-password` require at least 8 characters. If a configured password changes, the next start ends all existing sessions.

### Without a password

Until a password exists:

- Every API endpoint answers `401 setup_required`, except `/api/health`, `/api/version`, `/api/auth/*`, `/api/openapi.json` and `/api/docs`.
- `wpg serve` refuses to listen on a non-loopback address and exits with status 2.
- The setup screen accepts requests only from the machine itself.

`--allow-insecure` lifts the last two restrictions. Anyone who can reach the server can then set the password.

## Sessions and CSRF

- The `wpg_session` cookie identifies the session. The cookie is set with `HttpOnly; SameSite=Strict`, plus `Secure` over HTTPS.
- Sessions last `auth.session_ttl_secs` (default 24 h). Every request extends the session.
- POST, PUT and DELETE requests must send the session's CSRF token in `X-CSRF-Token`. The server returns the token in `GET /api/auth/status` and in the readable `wpg_csrf` cookie.
- Login and setup take no CSRF token, but they accept only `Content-Type: application/json`.
- WebSocket connections (`/api/ws`, and `/api/terminal/ws` of the web terminal) need the session cookie. The server rejects a connection whose `Origin` names another host. See [Web terminal](terminal.md#security) for the terminal's safeguards.

API: `GET /api/auth/status`, `POST /api/auth/setup {password, confirm}`, `POST /api/auth/login {password, username?}`, `POST /api/auth/logout`. See the [API reference](../reference/api.md).

## API tokens

Scripts, CI jobs and [`wpg remote`](../reference/cli.md#wpg-remote) authenticate with an API token instead of a session:

```sh
# on the server (also while it runs); prints only the token
wpg config token create ci --expires-days 90
# or on the web UI: Settings → API tokens

export WPG_SERVER=https://wpg.example.net:8080 WPG_TOKEN=wpg_...
wpg remote jobs start examples-arp-sweep --backend null --count 100 --wait
curl -H "Authorization: Bearer $WPG_TOKEN" "$WPG_SERVER/api/jobs"
```

`wpg remote` checks the server certificate. For a server with a self-signed certificate, pass `--insecure`.

- A token is `wpg_` followed by 64 hex digits. wpg shows the token once, when you create it. Lists show only the first 12 characters.
- A request with `Authorization: Bearer <token>` acts as the user who created the token, with that user's role. There are no finer scopes. The request needs no CSRF token, and wpg ignores its session cookie.
- A wrong, expired or revoked token gets `401 unauthorized`. Failures count against the [login rate limit](#login-rate-limit) of the client address.
- A token expires after 1 to 3650 days, or never. Tokens survive password changes.
- Revoke a token on the web UI, with `wpg config token revoke <id>` or with `DELETE /api/tokens/{id}`. The next request with that token fails.
- Tokens cannot manage tokens: `/api/tokens` answers `403 forbidden` to bearer requests. Use the web UI or `wpg config token` on the server. Admins see and revoke every user's tokens. Other users see only their own.

API: `GET /api/tokens`, `POST /api/tokens {name, expires_in_days?}` (returns `{token, secret}`), `DELETE /api/tokens/{id}`.

## Login rate limit

wpg allows 5 failed logins per minute per client address. After that, the client is locked out for 1 minute. The lock-out doubles each time it happens again, up to 15 minutes. While a client is locked out, logins answer `429 rate_limited` with `details.retry_after_secs` and a `Retry-After` header.

wpg keeps every attempt in the `login_attempts` table for 30 days. Behind a reverse proxy, all clients share the proxy's address.

## Audit log

wpg logs these events with the `wpg::audit` target, the user and the client address:

- logins, failed logins, logouts and the first-run setup;
- API token creation, revocation and rejection;
- every job action (create, start, pause, resume, stop, delete) and capture action;
- web terminal sessions.

To log only these events, set `RUST_LOG=wpg::audit=info`.

## TLS

- `wpg serve --tls`, or `server.self_signed_tls = true`, generates a self-signed certificate into `<data_dir>/tls/` and reuses it on later starts. The certificate is valid for 800 days, and wpg renews it about a month before it expires. It covers `localhost`, `127.0.0.1`, `::1`, the bind address and the host name. wpg prints the certificate's SHA-256 fingerprint at startup, so you can compare it with the one your browser shows.
- To use your own certificate, set `[server.tls] cert = "...", key = "..."` (PEM files) in `wpg.toml`. This takes precedence over the self-signed certificate.
- The server does not answer plain HTTP on a TLS port and does not redirect to HTTPS.

Behind a reverse proxy (nginx, Caddy), keep wpg on `127.0.0.1` and let the proxy handle TLS. Forward the WebSocket upgrade for `/api/ws`. If the proxy rewrites the `Host` header, set `server.base_url` to the public URL so that WebSocket connections pass the `Origin` check.

## Security headers

Every response carries a Content Security Policy that allows scripts only from the server and forbids framing (`frame-ancestors 'none'`). Responses also carry `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer`, `Cross-Origin-Opener-Policy: same-origin` and a restrictive `Permissions-Policy`. The Swagger UI under `/api/docs` gets a relaxed policy that allows its inline scripts.

# i18n 文字列の追加手順

サーバ、CLI、Web UI に、ユーザーに見える文字列を直書きしないでください。エラーメッセージも同じです。文字列はすべて `locales/<lang>/main.ftl` の Fluent キーにします。

`wpg-i18n` クレートが、これらのファイルを `include_str!` で埋め込みます。ファイル I/O を使わないので、ブラウザ向けにもビルドできます。

| 対象 | 言語 |
|---|---|
| UI、CLI、API のメッセージ | `ja`、`en`、`zh-CN`、`zh-TW`、`ko`、`de`、`fr`、`es` |
| このマニュアル、`wpg docs gen` が生成するリファレンス、同梱テンプレートの説明 (`meta.descriptions`) | `ja` と `en` のみ |

テンプレートに表示言語の説明がないときは、英語の説明が表示されます。

## キーを追加する

1. `locales/*/main.ftl` の**すべて** (8 言語) に、**同じキー**で 1 行ずつ足します。英語が基準で、フォールバック先でもあります。プレースホルダ (`{ $name }`) と、バッククォートで囲んだコードや ID は翻訳しません。

   ```ftl
   # locales/en/main.ftl
   send-done = Sent { $packets } packets in { $elapsed }

   # locales/ja/main.ftl
   send-done = { $packets } パケットを { $elapsed } で送信しました

   # locales/de/main.ftl (zh-CN / zh-TW / ko / fr / es も同様)
   send-done = { $packets } Pakete in { $elapsed } gesendet
   ```

2. コードから参照します。引数がなければ `t`、あれば `t_args` を使います。

   ```rust
   use wpg_i18n::{t, t_args, FluentArgs, Locale};

   let s = t(locale, "error-not-found");

   let mut args = FluentArgs::new();
   args.set("packets", 1022);
   args.set("elapsed", "0.5s");
   let s = t_args(locale, "send-done", &args);
   ```

キーがない言語では英語が使われ、英語にもなければキー名がそのまま表示されます。呼び出し側はプレースホルダを名前で設定するので、翻訳で `{ $name }` の名前を変えないでください。

## キーの集合を揃える

すべての言語の `.ftl` は、**同じキーの集合**を持たなければなりません。次のコマンドで確認します。

```sh
cargo test -p wpg-i18n
```

テストは次の場合に失敗します。

- ある言語にキーが欠けている。または、英語にないキーがある。
- プロトコルカタログが使うフィールド説明のキーがない。
- どのソースからも参照されないキーがある (`no_unused_keys`)。そのキーは削除してください。実行時に接頭辞 `docgen-` と `rtcp-` から組み立てるキーは対象外です。

このテストが、仕様 (`docs/spec/11-risks.md`) の「i18n 抜け漏れ 0 (lint)」にあたります。専用の `wpg` サブコマンドはありません。CI では `cargo test --workspace` の一部として実行されます。Web UI の E2E テスト (`just e2e`、[e2e/README.md](https://github.com/SeiyaFunaokaJP/web-packet-generator/blob/main/e2e/README.md)) は、ブラウザでの言語切り替えも確認します。

## プロトコル名・フィールド説明

プロトコル定義 (`wpg-protocols`) でフィールドに付ける `desc = "key"` は Fluent キーです。プロトコルを足したら、その `desc` キーをすべての言語の `.ftl` に追加します ([プロトコルの追加手順](add-protocol.md))。

```rust
// crates/wpg-protocols/src/app.rs
op: enum(8) { 1 => boot_request, 2 => boot_reply } = 1, desc = "dhcp-op";
```

```ftl
# locales/*/main.ftl
dhcp-op = ...
```

診断 (`diag-*`) と lint (`lint-*`) のメッセージも同じ仕組みです。`wpg-core` の `diag::keys` が引数を名前 (`{ $field }` など) で設定するので、引数名は変えないでください。

## 言語を追加する

1. `locales/<tag>/main.ftl` を作り、全キーを翻訳します (`<tag>` は BCP 47 の言語タグ。例: `pt-BR`)。
2. `wpg-i18n` の `Locale` にバリアントを追加し、`Locale::ALL`、`as_str()`、`source()`、`from_langid` で扱います。`from_langid` は `Accept-Language` や `LANG` から言語を判定します。詳細は `crates/wpg-i18n/src/lib.rs` の doc コメントにあります。
3. キー `ui-lang-<tag>` をすべての `.ftl` に足します。値は、その言語自身での言語名です (例: `ui-lang-pt-br = Português (Brasil)`)。`crates/wpg-web/src/i18n.rs` の `locale_label_key` にキーの対応を追加します。追加した言語は、ヘッダと設定画面の言語メニューに自動で並びます。
4. `cargo test -p wpg-i18n -p wpg-web` で、キーの抜けがないことを確認します。

## 言語の決まり方

| 場所 | 判定に使うもの |
|---|---|
| Web UI | 保存済みの設定。なければブラウザの `navigator.languages` |
| API | `Accept-Language` |
| CLI | `LC_ALL`、`LC_MESSAGES`、`LANG` の順 |

`zh-Hant`、`zh-TW`、`zh-HK`、`zh-MO` は中国語 (繁体字) になります。それ以外の `zh` は中国語 (簡体字) です。対応していない言語は英語になります。

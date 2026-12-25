//! Subcommand implementations. Each submodule exposes `run(args) -> ExitCode`.

use wpg_i18n::{negotiate, Locale};

pub(crate) mod bench;
pub(crate) mod capture;
pub(crate) mod config;
pub(crate) mod docs;
pub(crate) mod doctor;
pub(crate) mod ifaces;
pub(crate) mod import;
pub(crate) mod overrides;
pub(crate) mod protocols;
pub(crate) mod remote;
pub(crate) mod render;
pub(crate) mod send;
pub(crate) mod serve;
pub(crate) mod template;
pub(crate) mod token;

/// CLI locale from `LC_ALL` / `LC_MESSAGES` / `LANG` (POSIX precedence).
pub(crate) fn cli_locale() -> Locale {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|var| std::env::var(var).ok())
        .find(|v| !v.is_empty())
        .map(|v| negotiate(&v))
        .unwrap_or_default()
}

/// Terminal cell width: CJK / kana / hangul count as two columns.
pub(crate) fn display_width(s: &str) -> usize {
    s.chars()
        .map(|c| if u32::from(c) >= 0x2e80 { 2 } else { 1 })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use wpg_i18n::{t_args, FluentArgs};

    #[test]
    fn width_counts_cjk_double() {
        assert_eq!(display_width("abc"), 3);
        assert_eq!(display_width("状態"), 4);
        assert_eq!(display_width("상태"), 4);
    }

    /// The message with every argument replaced by `X`.
    fn rendered(locale: Locale, key: &str) -> String {
        let mut args = FluentArgs::new();
        for name in [
            "value",
            "backend",
            "detail",
            "workers",
            "secs",
            "pps",
            "bps",
            "l1",
            "target",
            "unit",
            "ratio",
            "max",
            "mean",
            "error",
            "packets",
            "bytes",
            "mpps",
            "mbps",
            "count",
            "path",
            "signed",
            "unsigned",
            "iface",
            "len",
            "batch",
            "mode",
            "url",
            "source",
            "state",
            "list",
            "fingerprint",
        ] {
            args.set(name, "X");
        }
        // Fluent wraps arguments in bidi isolation marks; they take no column.
        t_args(locale, key, &args)
            .chars()
            .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
            .collect()
    }

    /// Column at which the value starts: the label, then the padding.
    fn value_column(text: &str, label_end: usize) -> usize {
        let padding = text[label_end..].chars().take_while(|c| *c == ' ').count();
        display_width(&text[..label_end]) + padding
    }

    /// Every line of a block of `label  value` lines must start its value in the
    /// same column as the first line, in every language.
    fn assert_aligned(keys: &[&str]) {
        for locale in Locale::ALL {
            let first = rendered(locale, keys[0]);
            let label_end = first.find("  ").unwrap_or_else(|| first.find(' ').unwrap());
            let column = value_column(&first, label_end);
            for key in &keys[1..] {
                let text = rendered(locale, key);
                let mut seen = 0;
                let mut at_column = None;
                let mut before = None;
                for c in text.chars() {
                    if seen == column {
                        at_column = Some(c);
                        break;
                    }
                    before = Some(c);
                    seen += display_width(c.encode_utf8(&mut [0; 4]));
                }
                assert!(
                    before == Some(' ') && at_column.is_some_and(|c| c != ' '),
                    "{locale}: `{key}` does not start its value in column {column}: {text:?}"
                );
            }
        }
    }

    #[test]
    fn summary_labels_line_up() {
        assert_aligned(&[
            "summary-state",
            "summary-backend",
            "summary-workers",
            "summary-packets",
            "summary-bytes",
            "summary-dropped",
            "summary-unsigned",
            "summary-elapsed",
            "summary-average",
            "summary-accuracy",
            "summary-warning",
            "capture-summary-matched",
            "capture-summary-average",
            "capture-summary-saved",
            "capture-summary-signed",
            "bench-iface",
            "bench-frame",
            "bench-template",
            "bench-rate",
        ]);
    }

    #[test]
    fn serve_banner_labels_line_up() {
        assert_aligned(&[
            "serve-banner-listen",
            "serve-banner-webui-missing",
            "serve-banner-docs",
            "serve-banner-config",
            "serve-banner-data",
            "serve-banner-library",
            "serve-banner-user-dir",
            "serve-banner-templates",
            "serve-banner-backends",
            "serve-banner-tls",
            "serve-banner-tls-self-signed",
            "serve-banner-fingerprint",
            "serve-banner-auth",
        ]);
    }
}

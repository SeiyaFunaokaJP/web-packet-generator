//! `wpg` — Web Packet Generator command line (spec §2.7).
//!
//! Every subcommand lives in [`cmd`] (`serve`: the HTTP server, `config`:
//! `wpg.toml` tools, ...).

use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};

mod cmd;

#[derive(Debug, Parser)]
#[command(
    name = "wpg",
    version,
    about = "Web Packet Generator: build, send and capture packets from templates",
    propagate_version = true
)]
struct Cli {
    /// Directory of user-defined protocol files (`*.yaml`, repeatable; added to
    /// `[protocols] dirs` of the configuration).
    #[arg(
        long = "protocols-dir",
        value_name = "DIR",
        global = true,
        env = "WPG_PROTOCOLS_DIR"
    )]
    protocols_dirs: Vec<PathBuf>,
    /// Configuration file (default: `wpg.toml` in the working directory, if any).
    /// `wpg send` also takes its default backend and rate limit from `[tx]`.
    #[arg(long, global = true, env = "WPG_CONFIG", value_name = "FILE")]
    config: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Start the web UI / API server.
    Serve(ServeArgs),
    /// Send the packets of a template.
    Send(SendArgs),
    /// Write the packets of a template to a pcapng file without sending them.
    Render(RenderArgs),
    /// Convert a pcap/pcapng capture into a template.
    Import(ImportArgs),
    /// Template tools (lint, list, migrate, export, import).
    Template(TemplateArgs),
    /// List the network interfaces.
    Ifaces(IfacesArgs),
    /// Check that this machine can send: privileges, interfaces, kernel, Npcap.
    Doctor(DoctorArgs),
    /// Measure transmit performance.
    Bench(BenchArgs),
    /// Capture frames: counters, a frame list, a pcapng file, signature verification.
    Capture(cmd::capture::CaptureArgs),
    /// Configuration file tools (init, show, validate) and API tokens.
    Config(ConfigArgs),
    /// Drive a running server with an API token (jobs, templates).
    Remote(cmd::remote::RemoteArgs),
    /// Protocol tools (list, show, check user-defined protocol files).
    Protocols(cmd::protocols::ProtocolsArgs),
    /// Documentation tools for contributors (generate the reference pages).
    #[command(hide = true)]
    Docs(DocsArgs),
}

/// Arguments of `wpg docs`.
#[derive(Debug, Args)]
pub(crate) struct DocsArgs {
    #[command(subcommand)]
    pub(crate) action: DocsAction,
}

/// Actions of `wpg docs`.
#[derive(Debug, Subcommand)]
pub(crate) enum DocsAction {
    /// Regenerate the reference chapters of `docs/{ja,en}` (protocols, CLI, API,
    /// configuration, template schema) from the code.
    Gen {
        /// Repository root (the directory holding `docs/` and `templates/`).
        #[arg(long, default_value = ".", value_name = "DIR")]
        root: PathBuf,
        /// Only check: list stale files and exit with status 1 if there are any.
        #[arg(long)]
        check: bool,
    },
}

/// Arguments of `wpg serve`.
#[derive(Debug, Args)]
pub(crate) struct ServeArgs {
    /// Address to listen on (default from the config: 127.0.0.1:8080). Without a
    /// password only loopback addresses are accepted (see --allow-insecure).
    #[arg(long, env = "WPG_BIND")]
    pub(crate) bind: Option<SocketAddr>,
    /// Admin password (plain text or argon2 hash). Visible in the process list:
    /// prefer --password-file, `WPG_PASSWORD` or `wpg config set-password`.
    #[arg(long, value_name = "PASSWORD")]
    pub(crate) password: Option<String>,
    /// File holding the admin password (plain text or argon2 hash).
    #[arg(long, value_name = "FILE")]
    pub(crate) password_file: Option<PathBuf>,
    /// Serve HTTPS; without `[server.tls]` a self-signed certificate is generated
    /// into `<data_dir>/tls/`.
    #[arg(long)]
    pub(crate) tls: bool,
    /// Listen on a non-loopback address even though no password is configured
    /// (anyone reaching the server can then set it on the setup screen).
    #[arg(long)]
    pub(crate) allow_insecure: bool,
    /// Development mode: allow CORS from the Trunk dev server (:8081).
    #[arg(long)]
    pub(crate) dev: bool,
    /// Template library directory (repeatable; replaces `templates.library_paths`).
    #[arg(long = "library-path", value_name = "DIR")]
    pub(crate) library_paths: Vec<PathBuf>,
    /// Data directory (user templates, history).
    #[arg(long, value_name = "DIR")]
    pub(crate) data_dir: Option<PathBuf>,
}

/// Arguments of `wpg config`.
#[derive(Debug, Args)]
pub(crate) struct ConfigArgs {
    #[command(subcommand)]
    pub(crate) action: ConfigAction,
}

/// Actions of `wpg config`.
#[derive(Debug, Subcommand)]
pub(crate) enum ConfigAction {
    /// Write a fully commented example `wpg.toml`.
    Init {
        /// Output file.
        #[arg(long, default_value = "wpg.toml", value_name = "FILE")]
        path: PathBuf,
        /// Overwrite an existing file.
        #[arg(long)]
        force: bool,
    },
    /// Print the effective configuration (file + environment) as TOML, secrets
    /// redacted.
    Show {
        /// Configuration file (default: `wpg.toml` if present).
        #[arg(long, env = "WPG_CONFIG", value_name = "FILE")]
        config: Option<PathBuf>,
    },
    /// Check the configuration; exit status 1 on errors.
    Validate {
        /// Configuration file (default: `wpg.toml` if present).
        #[arg(long, env = "WPG_CONFIG", value_name = "FILE")]
        config: Option<PathBuf>,
    },
    /// Prompt for the admin password and store its argon2id hash as
    /// `auth.password_hash` (the file is created from the example if missing).
    SetPassword {
        /// Configuration file to update.
        #[arg(
            long,
            env = "WPG_CONFIG",
            default_value = "wpg.toml",
            value_name = "FILE"
        )]
        config: PathBuf,
        /// Read the password from the first line of standard input (no prompt).
        #[arg(long)]
        stdin: bool,
    },
    /// API tokens for scripts and `wpg remote` (create, list, revoke), stored in
    /// the server's database.
    Token(cmd::token::TokenArgs),
}

/// Arguments of `wpg send`.
#[derive(Debug, Args)]
pub(crate) struct SendArgs {
    /// Template file (`.wpg.yaml`).
    pub(crate) template: PathBuf,
    /// Interface to transmit on.
    #[arg(short, long)]
    pub(crate) iface: Option<String>,
    /// Transmit backend (null, pcapfile, pcap, afpacket, afxdp, dpdk).
    #[arg(long)]
    pub(crate) backend: Option<String>,
    /// Number of packets.
    #[arg(long)]
    pub(crate) count: Option<u64>,
    /// Duration limit, e.g. `10s`, `2m`.
    #[arg(long)]
    pub(crate) duration: Option<String>,
    /// Rate, e.g. `1Mpps`, `10Gbps`, `50%`, `ifg=10us`, `unlimited`.
    #[arg(long)]
    pub(crate) rate: Option<String>,
    /// Frames sent back to back per rate-control grant.
    #[arg(long)]
    pub(crate) burst: Option<u32>,
    /// How the rate control waits: hybrid (sleep, then spin), sleep, spin or
    /// busy-poll (spin and service the backend).
    #[arg(long, value_name = "MODE")]
    pub(crate) wait: Option<wpg_tx::rate::WaitMode>,
    /// Rate-control clock: auto (TSC when invariant), tsc or monotonic.
    #[arg(long, value_name = "CLOCK", default_value = "auto")]
    pub(crate) clock: wpg_tx::clock::ClockSource,
    /// Ramp the rate up linearly from 0 over this time, e.g. `5s`.
    #[arg(long, value_name = "DURATION")]
    pub(crate) ramp_up: Option<String>,
    /// Start at this time: RFC 3339 (`2026-09-29T12:00:00Z`) or a delay (`+10s`).
    #[arg(long, value_name = "TIME")]
    pub(crate) start_at: Option<String>,
    /// Expansion strategy: auto, prerender or onthefly.
    #[arg(long, default_value = "auto")]
    pub(crate) plan: String,
    /// `auto` pre-renders only streams up to this many bytes (default:
    /// `tx.prerender_max_bytes`, 256 MiB).
    #[arg(long, value_name = "BYTES")]
    pub(crate) prerender_max_bytes: Option<u64>,
    /// `auto` pre-renders only streams up to this many packets (default:
    /// `tx.prerender_max_packets`, 100M).
    #[arg(long, value_name = "N")]
    pub(crate) prerender_max_packets: Option<u64>,
    /// Print the final report as JSON on stdout.
    #[arg(long)]
    pub(crate) json: bool,
    #[command(flatten)]
    pub(crate) inputs: cmd::overrides::TemplateInputArgs,
    /// Stamp every frame with a receive-verification signature (magic, stream id,
    /// sequence number, TX time over the last 24 payload octets; see `wpg capture
    /// --verify`).
    #[arg(long)]
    pub(crate) signature: bool,
    /// Signature stream id (with `--signature`).
    #[arg(long, value_name = "ID", default_value_t = 0, requires = "signature")]
    pub(crate) stream_id: u32,
    #[command(flatten)]
    pub(crate) tuning: cmd::send::TxTuningArgs,
}

/// Arguments of `wpg render`.
#[derive(Debug, Args)]
pub(crate) struct RenderArgs {
    /// Template file.
    pub(crate) template: PathBuf,
    /// Output pcapng file (`-` writes it to standard output).
    #[arg(short, long)]
    pub(crate) output: PathBuf,
    /// Number of packets.
    #[arg(long)]
    pub(crate) count: Option<u64>,
    #[command(flatten)]
    pub(crate) inputs: cmd::overrides::TemplateInputArgs,
    /// Print the result (packets, bytes, path) as JSON on stdout.
    #[arg(long)]
    pub(crate) json: bool,
}

/// Arguments of `wpg import`.
#[derive(Debug, Args)]
pub(crate) struct ImportArgs {
    /// Input: a `.pcap` / `.pcapng` capture, a hex dump (`.hex`, see `--hex`) or `-`
    /// for standard input.
    pub(crate) input: PathBuf,
    /// Output template (`-` prints YAML on standard output).
    #[arg(short, long, required_unless_present = "per_packet")]
    pub(crate) output: Option<PathBuf>,
    /// Write one template per packet into this directory instead of one merged template.
    #[arg(long, value_name = "DIR", conflicts_with = "output")]
    pub(crate) per_packet: Option<PathBuf>,
    /// Protocol the frames start with.
    #[arg(long, default_value = "ethernet2", value_name = "PROTOCOL")]
    pub(crate) first_protocol: String,
    /// Read at most this many packets.
    #[arg(long, value_name = "N")]
    pub(crate) max_packets: Option<usize>,
    /// Do not infer generators (range / list / random) from the packets.
    #[arg(long)]
    pub(crate) no_detect_generators: bool,
    /// Treat the input as pasted hex (Wireshark hex stream, spaced bytes, hexdump).
    #[arg(long)]
    pub(crate) hex: bool,
}

/// Arguments of `wpg template`.
#[derive(Debug, Args)]
pub(crate) struct TemplateArgs {
    #[command(subcommand)]
    pub(crate) action: TemplateAction,
}

/// Actions of `wpg template`.
#[derive(Debug, Subcommand)]
pub(crate) enum TemplateAction {
    /// Check templates for errors and warnings (exit status 3 on errors).
    Lint {
        /// Template files.
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Print the issues as JSON on stdout.
        #[arg(long)]
        json: bool,
    },
    /// List the templates of a directory (default: `templates/`).
    List {
        /// Directory to scan recursively.
        dir: Option<PathBuf>,
        /// Print the list as JSON on stdout.
        #[arg(long)]
        json: bool,
    },
    /// Print the built packet (hex dump and layout tree) of a template.
    Show {
        /// Template file.
        file: PathBuf,
        #[command(flatten)]
        inputs: cmd::overrides::TemplateInputArgs,
        /// Print the packet (hex, layers, fields) as JSON on stdout.
        #[arg(long)]
        json: bool,
    },
    /// Print the JSON Schema of the template format.
    Schema,
    /// Pack templates (files or ids) into a `.wpgbundle` archive.
    Export {
        /// Template files, or ids (file stem / name slug) looked up in `--dir`.
        #[arg(required = true)]
        templates: Vec<String>,
        /// Output bundle.
        #[arg(short, long)]
        output: PathBuf,
        /// Attach a capture (pcap / pcapng) or other file, repeatable.
        #[arg(long, value_name = "FILE")]
        attach: Vec<PathBuf>,
        /// Template library used to resolve ids (default: `templates/`).
        #[arg(long, value_name = "DIR")]
        dir: Option<PathBuf>,
    },
    /// Upgrade templates to the current schema version.
    ///
    /// Directories are scanned recursively. The original of a rewritten file is kept
    /// as `<file>.bak`; the new file loses its comments. Files already at the current
    /// version are not touched.
    Migrate {
        /// Template files or directories.
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Only report outdated templates (exit status 1 if any needs migrating).
        #[arg(long)]
        check: bool,
        /// Do not keep a `.bak` copy of migrated files.
        #[arg(long)]
        no_backup: bool,
    },
    /// Extract the templates of a `.wpgbundle` archive into a directory.
    Import {
        /// The bundle.
        bundle: PathBuf,
        /// Output directory.
        #[arg(short, long)]
        output: PathBuf,
        /// Overwrite existing files.
        #[arg(long)]
        force: bool,
    },
}

/// Arguments of `wpg ifaces`.
#[derive(Debug, Args)]
pub(crate) struct IfacesArgs {
    /// Print the interfaces as JSON on stdout.
    #[arg(long)]
    pub(crate) json: bool,
}

/// Arguments of `wpg doctor`.
#[derive(Debug, Args)]
pub(crate) struct DoctorArgs {
    /// Print the checks as JSON on stdout.
    #[arg(long)]
    pub(crate) json: bool,
}

/// Arguments of `wpg bench`.
#[derive(Debug, Args)]
pub(crate) struct BenchArgs {
    /// Backend to benchmark.
    #[arg(long)]
    pub(crate) backend: Option<String>,
    /// Interface (for real backends).
    #[arg(short, long)]
    pub(crate) iface: Option<String>,
    /// Duration in seconds.
    #[arg(long, default_value_t = 5.0)]
    pub(crate) duration: f64,
    /// Frame size in bytes (without FCS).
    #[arg(long, default_value_t = 64)]
    pub(crate) frame_size: usize,
    /// Benchmark on-the-fly generation of this template instead of a fixed frame.
    #[arg(long, value_name = "FILE")]
    pub(crate) template: Option<PathBuf>,
    #[command(flatten)]
    pub(crate) inputs: cmd::overrides::TemplateInputArgs,
    /// Print the result as JSON on stdout.
    #[arg(long)]
    pub(crate) json: bool,
    #[command(flatten)]
    pub(crate) tuning: cmd::send::TxTuningArgs,
}

#[cfg(test)]
impl Command {
    fn name(&self) -> &'static str {
        match self {
            Command::Serve(_) => "serve",
            Command::Send(_) => "send",
            Command::Render(_) => "render",
            Command::Import(_) => "import",
            Command::Template(_) => "template",
            Command::Ifaces(_) => "ifaces",
            Command::Doctor(_) => "doctor",
            Command::Bench(_) => "bench",
            Command::Capture(_) => "capture",
            Command::Config(_) => "config",
            Command::Remote(_) => "remote",
            Command::Protocols(_) => "protocols",
            Command::Docs(_) => "docs",
        }
    }
}

/// Loads the configuration for commands other than `serve` / `config`: a
/// missing default `wpg.toml` gives the defaults, an explicit file must exist.
fn load_config(path: Option<&std::path::Path>) -> Result<wpg_server::Config, ExitCode> {
    wpg_server::Config::load(path, &wpg_server::Overrides::default()).map_err(|e| {
        let locale = cmd::cli_locale();
        eprintln!(
            "{}",
            cmd::send::tr(locale, "config-load-error", &[("error", e.to_string())])
        );
        ExitCode::from(2)
    })
}

fn main() -> ExitCode {
    let mut cli = Cli::parse();
    // `serve` and `config` read the configuration themselves; `doctor` / `ifaces`
    // do not need it and `docs` describes the built-ins only.
    let config = if matches!(
        cli.command,
        Command::Send(_)
            | Command::Render(_)
            | Command::Import(_)
            | Command::Template(_)
            | Command::Bench(_)
            | Command::Capture(_)
    ) {
        match load_config(cli.config.as_deref()) {
            Ok(c) => Some(c),
            Err(code) => return code,
        }
    } else {
        None
    };
    if let Command::Config(ConfigArgs {
        action: ConfigAction::Show { config } | ConfigAction::Validate { config },
    }) = &mut cli.command
    {
        if config.is_none() {
            config.clone_from(&cli.config);
        }
    }
    // `serve` merges the directories with its configuration; the reference
    // documentation always describes the built-in protocols only.
    if !matches!(cli.command, Command::Serve(_) | Command::Docs(_)) {
        let mut dirs = config
            .as_ref()
            .map(|c| c.protocols.dirs.clone())
            .unwrap_or_default();
        dirs.extend(cli.protocols_dirs.iter().cloned());
        if let Err(code) = cmd::protocols::install(&dirs, cmd::cli_locale()) {
            return code;
        }
    }
    match cli.command {
        Command::Serve(args) => cmd::serve::run(&args, cli.config.as_deref(), &cli.protocols_dirs),
        Command::Send(args) => cmd::send::run(args, &config.unwrap_or_default().tx),
        Command::Render(args) => cmd::render::run(&args),
        Command::Import(args) => cmd::import::run(&args),
        Command::Template(args) => cmd::template::run(args),
        Command::Ifaces(args) => cmd::ifaces::run(&args),
        Command::Doctor(args) => cmd::doctor::run(&args),
        Command::Bench(args) => cmd::bench::run(args, &config.unwrap_or_default().tx),
        Command::Capture(args) => cmd::capture::run(args),
        Command::Config(args) => cmd::config::run(args, cli.config.as_deref()),
        Command::Remote(args) => cmd::remote::run(&args),
        Command::Protocols(args) => cmd::protocols::run(&args),
        Command::Docs(args) => cmd::docs::run(&args),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn serve_default_bind() {
        let cli = Cli::try_parse_from(["wpg", "serve"]).unwrap();
        match cli.command {
            Command::Serve(a) => {
                assert_eq!(a.bind, None);
                assert!(!a.dev);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn config_is_global() {
        let cli = Cli::try_parse_from(["wpg", "--config", "a.toml", "serve"]).unwrap();
        assert_eq!(cli.config, Some(PathBuf::from("a.toml")));
        let cli = Cli::try_parse_from(["wpg", "serve", "--config", "b.toml"]).unwrap();
        assert_eq!(cli.config, Some(PathBuf::from("b.toml")));
        let cli = Cli::try_parse_from(["wpg", "config", "show", "--config", "c.toml"]).unwrap();
        match cli.command {
            Command::Config(ConfigArgs {
                action: ConfigAction::Show { config },
            }) => assert_eq!(config, Some(PathBuf::from("c.toml"))),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn all_subcommands_parse() {
        for argv in [
            &["wpg", "send", "t.wpg.yaml", "-i", "eth0", "--rate", "1Mpps"][..],
            &["wpg", "render", "t.wpg.yaml", "-o", "out.pcapng"],
            &["wpg", "import", "in.pcap", "-o", "t.wpg.yaml"],
            &["wpg", "template", "lint", "t.wpg.yaml", "--json"],
            &["wpg", "template", "show", "t.wpg.yaml", "--json"],
            &["wpg", "template", "list", "--json"],
            &[
                "wpg",
                "render",
                "t.wpg.yaml",
                "-o",
                "-",
                "--config",
                "w.toml",
            ],
            &["wpg", "send", "t.wpg.yaml", "--config", "w.toml"],
            &["wpg", "ifaces", "--json"],
            &["wpg", "doctor"],
            &[
                "wpg",
                "render",
                "t.wpg.yaml",
                "-o",
                "o.pcapng",
                "--protocols-dir",
                "p.d",
            ],
            &[
                "wpg",
                "capture",
                "-i",
                "lo",
                "-f",
                "udp port 53",
                "--count",
                "10",
                "--verify",
                "-w",
                "x.pcapng",
            ],
            &[
                "wpg",
                "send",
                "t.wpg.yaml",
                "--signature",
                "--stream-id",
                "3",
            ],
            &[
                "wpg",
                "serve",
                "--bind",
                "127.0.0.1:1",
                "--config",
                "x.toml",
                "--dev",
                "--library-path",
                "a",
                "--library-path",
                "b",
                "--data-dir",
                "d",
                "--password-file",
                "p.txt",
                "--tls",
                "--allow-insecure",
            ],
            &[
                "wpg",
                "config",
                "set-password",
                "--config",
                "w.toml",
                "--stdin",
            ],
            &["wpg", "config", "init", "--path", "w.toml", "--force"],
            &["wpg", "config", "show", "--config", "w.toml"],
            &["wpg", "config", "validate"],
            &[
                "wpg",
                "config",
                "token",
                "create",
                "ci",
                "--expires-days",
                "30",
                "--data-dir",
                "d",
            ],
            &["wpg", "config", "token", "list", "--json"],
            &["wpg", "config", "token", "revoke", "3"],
            &[
                "wpg",
                "remote",
                "--server",
                "https://h:8443",
                "--insecure",
                "jobs",
                "start",
                "t.wpg.yaml",
                "--var",
                "a=1",
                "--rate",
                "1kpps",
                "--count",
                "5",
                "-i",
                "eth0",
                "--json",
            ],
            &["wpg", "remote", "jobs", "wait", "abc", "--timeout", "5"],
            &["wpg", "remote", "templates", "push", "t.wpg.yaml"],
            &["wpg", "protocols", "list", "--json"],
            &["wpg", "protocols", "show", "udp", "--json"],
            &["wpg", "protocols", "check", "p.d", "x.yaml"],
            &["wpg", "docs", "gen", "--root", "..", "--check"],
            &["wpg", "bench", "--backend", "null"],
            &[
                "wpg",
                "bench",
                "--backend",
                "afpacket",
                "-i",
                "lo",
                "--batch",
                "128",
                "--no-tx-ring",
                "--qdisc-bypass",
                "--pin-core",
                "1",
            ],
            &[
                "wpg",
                "send",
                "t.wpg.yaml",
                "--backend",
                "null",
                "--burst",
                "8",
                "--plan",
                "onthefly",
                "--duration",
                "2s",
                "--json",
            ],
        ] {
            let cli = Cli::try_parse_from(argv).unwrap();
            assert_eq!(cli.command.name(), argv[1]);
        }
    }
}

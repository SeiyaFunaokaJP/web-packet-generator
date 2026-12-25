//! `/test`: traffic test. Pick a transmit and a receive port, list the streams,
//! press Start, and read sent / received / lost / latency per stream on one screen.
//!
//! Behind it are an ordinary job (frames stamped with a signature) and a capture
//! with verification on the receive port, so both also appear under Jobs and
//! Receive. The setup and the last run are remembered in `localStorage`;
//! `?template=<id>` starts from that template.

use std::time::Duration;

use leptos::prelude::*;
use leptos_router::hooks::use_query_map;
use serde::{Deserialize, Serialize};

use crate::api::{
    self, ApiError, CaptureSpec, CreateJob, Iface, JobAction, JobSpec, JobStatus, JobStream,
    RxStats, Stats, StreamVerify, TemplateQuery, VerifyReport,
};
use crate::components::{
    reason_key, use_toasts, Confirm, Empty, ErrorBox, Icon, IconName, Loading, PageHeader, Stat,
    StateBadge, ViewOnlyNote, BTN, BTN_DANGER, BTN_GHOST, BTN_PRIMARY, CARD, INPUT, INPUT_INVALID,
    LABEL, TD, TD_NUM, TH,
};
use crate::fmt;
use crate::i18n::{tr, use_i18n};
use crate::pages::job_form::{is_offline_backend, pick_iface, rate_hint};
use crate::pages::job_vars::{vars_ok, vars_to_send, VarFields, VarValues};
use crate::prefs;
use crate::validate;
use crate::ws::{use_live, Live};

const KEY_SETUP: &str = "wpg.test.setup";
const KEY_RUN: &str = "wpg.test.run";
/// Rate a new setup starts with: low enough to be safe on any link.
const DEFAULT_RATE: &str = "1000pps";
/// Duration a new setup starts with.
const DEFAULT_DURATION: &str = "10s";
/// How long the capture keeps running after the job ended, for frames in flight.
const DRAIN: Duration = Duration::from_millis(1000);

/// One stream of the saved setup.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct SetupStream {
    pub(crate) template: String,
    pub(crate) share: String,
}

/// The form values, as remembered between visits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Setup {
    pub(crate) tx: String,
    pub(crate) rx: String,
    pub(crate) streams: Vec<SetupStream>,
    pub(crate) rate: String,
    pub(crate) count: String,
    pub(crate) duration: String,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            tx: String::new(),
            rx: String::new(),
            streams: vec![SetupStream::default()],
            rate: DEFAULT_RATE.to_owned(),
            count: String::new(),
            duration: DEFAULT_DURATION.to_owned(),
        }
    }
}

impl Setup {
    /// Parses the stored JSON; anything unreadable gives the defaults.
    pub(crate) fn parse(json: Option<&str>) -> Self {
        let mut s: Setup = json
            .and_then(|j| serde_json::from_str(j).ok())
            .unwrap_or_default();
        if s.streams.is_empty() {
            s.streams.push(SetupStream::default());
        }
        s
    }
}

/// A started test: the job, the capture on the receive port (if any) and what
/// is needed to line their statistics up.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Run {
    pub(crate) job: String,
    pub(crate) capture: Option<String>,
    /// Signature stream id of the first stream.
    pub(crate) stream_base: u32,
    /// Stream names, in order.
    pub(crate) names: Vec<String>,
}

/// The current test (context): it outlives the page, so a capture is stopped
/// once its job ends even while another screen is open.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TestStore {
    pub(crate) run: RwSignal<Option<Run>>,
    /// Capture already asked to stop.
    stopping: StoredValue<Option<String>>,
}

impl TestStore {
    pub(crate) fn new() -> Self {
        let run = prefs::load(KEY_RUN)
            .and_then(|j| serde_json::from_str::<Run>(&j).ok())
            .filter(|r| !r.job.is_empty());
        Self {
            run: RwSignal::new(run),
            stopping: StoredValue::new(None),
        }
    }

    fn set(self, run: Option<Run>) {
        let json = run
            .as_ref()
            .and_then(|r| serde_json::to_string(r).ok())
            .unwrap_or_default();
        prefs::store(KEY_RUN, &json);
        self.run.set(run);
    }

    /// Stops `capture` after [`DRAIN`] (once per capture).
    fn stop_capture_soon(self, live: Live, capture: String) {
        if self.stopping.get_value().as_deref() == Some(capture.as_str()) {
            return;
        }
        self.stopping.set_value(Some(capture.clone()));
        set_timeout(
            move || {
                leptos::task::spawn_local(async move {
                    // Already stopped or deleted: nothing left to do.
                    let _ = api::stop_capture(&capture).await;
                    live.captures_rev.update(|r| *r += 1);
                });
            },
            DRAIN,
        );
    }

    /// Stops the capture of the current test when its job ends, on any screen.
    pub(crate) fn watch(self, live: Live) {
        Effect::new(move |_| {
            let Some(run) = self.run.get() else {
                return;
            };
            let Some(capture) = run.capture else {
                return;
            };
            let ended = live
                .job_states
                .with(|m| m.get(&run.job).is_some_and(JobStatus::is_terminal));
            if ended {
                self.stop_capture_soon(live, capture);
            }
        });
    }
}

/// Signature stream id of a new test's first stream: different from one test to
/// the next, so frames still in flight from the previous test are not counted.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // masked to 24 bits
pub(crate) fn stream_base(now_ms: f64) -> u32 {
    let secs = (now_ms / 1000.0).max(0.0) as u64;
    ((secs & 0x00ff_ffff) as u32) << 8
}

/// One line of the result table.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Row {
    pub(crate) name: String,
    pub(crate) sent: Option<u64>,
    /// What the receive port saw of this stream (`None`: nothing received, or
    /// no receive port).
    pub(crate) verify: Option<StreamVerify>,
    /// Lost frames (`None` without a receive port).
    pub(crate) lost: Option<u64>,
}

impl Row {
    pub(crate) fn received(&self) -> u64 {
        self.verify.as_ref().map_or(0, |v| v.received)
    }

    /// Lost / sent.
    #[allow(clippy::cast_precision_loss)] // display only
    pub(crate) fn loss_ratio(&self) -> Option<f64> {
        let lost = self.lost?;
        match self.sent {
            Some(sent) if sent > 0 => Some(lost as f64 / sent as f64),
            _ => Some(0.0),
        }
    }
}

/// The result table: one row per stream of `run`.
///
/// While the test runs, the loss is what the gaps in the sequence numbers show.
/// Once it is `settled` (job ended, capture stopped) it is sent minus received,
/// which also counts frames lost at the very end.
pub(crate) fn rows(
    run: &Run,
    tx: Option<&Stats>,
    rx: Option<&VerifyReport>,
    settled: bool,
) -> Vec<Row> {
    run.names
        .iter()
        .zip(0u32..)
        .map(|(name, i)| {
            let sent = tx.and_then(|t| match t.per_stream.get(i as usize) {
                Some(s) => Some(s.packets),
                None if run.names.len() == 1 => Some(t.packets),
                None => None,
            });
            let id = run.stream_base.wrapping_add(i);
            let verify = rx.and_then(|r| r.streams.iter().find(|s| s.stream_id == id).cloned());
            let lost = run.capture.as_ref().map(|_| {
                let received = verify.as_ref().map_or(0, |v| v.received);
                match sent {
                    Some(sent) if settled => sent.saturating_sub(received),
                    _ => verify.as_ref().map_or(0, |v| v.lost),
                }
            });
            Row {
                name: name.clone(),
                sent,
                verify,
                lost,
            }
        })
        .collect()
}

/// Average latency over all rows, weighted by received frames.
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)] // display only
pub(crate) fn mean_latency_ns(rows: &[Row]) -> Option<i64> {
    let (mut sum, mut n) = (0.0f64, 0u64);
    for v in rows.iter().filter_map(|r| r.verify.as_ref()) {
        sum += v.latency_avg_ns as f64 * v.received as f64;
        n += v.received;
    }
    (n > 0).then_some((sum / n as f64) as i64)
}

/// The newer of a fetched and a pushed state: a pushed state never takes a
/// finished job back to running.
fn newer(fetched: Option<JobStatus>, pushed: Option<JobStatus>) -> Option<JobStatus> {
    match (fetched, pushed) {
        (Some(f), Some(p)) if f.is_terminal() && !p.is_terminal() => Some(f),
        (f, p) => p.or(f),
    }
}

fn opt(s: &str) -> Option<String> {
    let t = s.trim();
    (!t.is_empty()).then(|| t.to_owned())
}

/// `<option>` text of an interface: its label and link state.
fn port_text(i18n: crate::i18n::I18n, x: &Iface) -> String {
    let state = i18n.t(x.state_key());
    match x.speed_mbps {
        #[allow(clippy::cast_precision_loss)] // display only
        Some(mbps) if x.up && x.running => format!(
            "{} ({state}, {})",
            x.label(),
            fmt::si(mbps as f64 * 1e6, "bps")
        ),
        _ => format!("{} ({state})", x.label()),
    }
}

#[derive(Debug, Clone, Copy)]
struct StreamRow {
    key: u32,
    template: RwSignal<String>,
    share: RwSignal<String>,
    var_defs: RwSignal<Vec<wpg_template::Variable>>,
    vars: RwSignal<VarValues>,
}

impl StreamRow {
    fn new(key: u32, s: &SetupStream) -> Self {
        let share = if s.share.trim().is_empty() {
            "1"
        } else {
            s.share.trim()
        };
        Self {
            key,
            template: RwSignal::new(s.template.clone()),
            share: RwSignal::new(share.to_owned()),
            var_defs: RwSignal::new(Vec::new()),
            vars: RwSignal::new(VarValues::new()),
        }
    }
}

#[component]
pub(crate) fn TestPage() -> impl IntoView {
    let i18n = use_i18n();
    let live = use_live();
    let toasts = use_toasts();
    let store = expect_context::<TestStore>();
    let query = use_query_map();

    let mut saved = Setup::parse(prefs::load(KEY_SETUP).as_deref());
    if let Some(id) = query
        .with_untracked(|q| q.get("template"))
        .filter(|s| !s.is_empty())
    {
        saved.streams = vec![SetupStream {
            template: id,
            share: "1".to_owned(),
        }];
    }

    let templates = LocalResource::new(move || {
        live.templates_rev.track();
        api::templates(TemplateQuery::default())
    });
    let backends = LocalResource::new(api::backends);
    let ifaces = LocalResource::new(|| api::ifaces(false));

    let tx = RwSignal::new(saved.tx);
    let rx = RwSignal::new(saved.rx);
    let next_key = StoredValue::new(u32::try_from(saved.streams.len()).unwrap_or(u32::MAX));
    let streams = RwSignal::new(
        saved
            .streams
            .iter()
            .zip(0u32..)
            .map(|(s, key)| StreamRow::new(key, s))
            .collect::<Vec<_>>(),
    );
    let rate = RwSignal::new(saved.rate);
    let count = RwSignal::new(saved.count);
    let duration = RwSignal::new(saved.duration);
    // Empty: the server's default backend.
    let backend = RwSignal::new(String::new());
    let submitted = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let confirming = RwSignal::new(false);
    let error = RwSignal::new(None::<ApiError>);

    // Remember the setup.
    Effect::new(move |_| {
        let setup = Setup {
            tx: tx.get(),
            rx: rx.get(),
            streams: streams.with(|s| {
                s.iter()
                    .map(|r| SetupStream {
                        template: r.template.get(),
                        share: r.share.get(),
                    })
                    .collect()
            }),
            rate: rate.get(),
            count: count.get(),
            duration: duration.get(),
        };
        if let Ok(json) = serde_json::to_string(&setup) {
            prefs::store(KEY_SETUP, &json);
        }
    });

    // Preselect the transmit port: the only allowed one, else the last used one.
    Effect::new(move |_| {
        if let Some(Ok(list)) = ifaces.get() {
            let allowed: Vec<String> = list
                .iter()
                .filter(|x| x.allowed)
                .map(|x| x.name.clone())
                .collect();
            if tx.with_untracked(String::is_empty) {
                if let Some(n) = pick_iface(&allowed, prefs::load_last_iface().as_deref()) {
                    tx.set(n);
                }
            }
            // A remembered port that is gone cannot be chosen any more.
            for port in [tx, rx] {
                if port.with_untracked(|p| !p.is_empty() && !allowed.contains(p)) {
                    port.set(String::new());
                }
            }
        }
    });

    let effective_backend = move || {
        let chosen = backend.get();
        if chosen.is_empty() {
            backends
                .get()
                .and_then(Result::ok)
                .map(|b| b.default)
                .unwrap_or_default()
        } else {
            chosen
        }
    };
    // Nothing leaves the host: there are no ports to choose.
    let offline = move || is_offline_backend(&effective_backend());
    // The server itself cannot send on an interface (not a choice made here).
    let cannot_send = move || {
        backend.with(String::is_empty)
            && backends
                .get()
                .and_then(Result::ok)
                .is_some_and(|b| is_offline_backend(&b.default))
    };

    // The current run and its two halves.
    let run = store.run;
    let job = LocalResource::new(move || {
        live.jobs_rev.track();
        let id = run.with(|r| r.as_ref().map(|r| r.job.clone()));
        async move {
            match id {
                Some(id) => Some(api::job(&id).await),
                None => None,
            }
        }
    });
    let capture = LocalResource::new(move || {
        live.captures_rev.track();
        let id = run.with(|r| r.as_ref().and_then(|r| r.capture.clone()));
        async move {
            match id {
                Some(id) => api::capture(&id).await.ok(),
                None => None,
            }
        }
    });
    // The job is gone (deleted, or the server restarted): forget the run.
    Effect::new(move |_| {
        if let Some(Some(Err(e))) = job.get() {
            if e.status() == Some(404) {
                store.set(None);
            }
        }
    });

    // Right after a new test starts, the resources still hold the previous
    // test's job and capture: only what belongs to the current run counts.
    let fetched_job = move || {
        let id = run.with(|r| r.as_ref().map(|r| r.job.clone()))?;
        job.get()
            .flatten()
            .and_then(Result::ok)
            .filter(|j| j.id == id)
    };
    let fetched_capture = move || {
        let id = run.with(|r| r.as_ref().and_then(|r| r.capture.clone()))?;
        capture.get().flatten().filter(|c| c.id == id)
    };
    let job_status = Signal::derive(move || {
        let id = run.with(|r| r.as_ref().map(|r| r.job.clone()))?;
        newer(
            fetched_job().map(|j| j.status),
            live.job_states.with(|m| m.get(&id).cloned()),
        )
    });
    let capture_status = Signal::derive(move || {
        let id = run.with(|r| r.as_ref().and_then(|r| r.capture.clone()))?;
        newer(
            fetched_capture().map(|c| c.status),
            live.capture_states.with(|m| m.get(&id).cloned()),
        )
    });
    let tx_stats = Signal::derive(move || -> Option<Stats> {
        let id = run.with(|r| r.as_ref().map(|r| r.job.clone()))?;
        let fetched = fetched_job();
        let pushed = live.job(&id).map(|l| l.latest);
        match fetched {
            Some(j) if j.status.is_terminal() => j.stats.or(pushed),
            Some(j) => pushed.or(j.stats),
            None => pushed,
        }
    });
    let rx_stats = Signal::derive(move || -> Option<RxStats> {
        let id = run.with(|r| r.as_ref().and_then(|r| r.capture.clone()))?;
        let fetched = fetched_capture();
        let pushed = live.capture(&id);
        match fetched {
            Some(c) if c.status.is_terminal() => c.stats.or(pushed),
            Some(c) => pushed.or(c.stats),
            None => pushed,
        }
    });
    let active = Signal::derive(move || job_status.get().is_some_and(|s| !s.is_terminal()));
    let settled = Signal::derive(move || {
        job_status.get().is_some_and(|s| s.is_terminal())
            && capture_status.get().is_none_or(|s| s.is_terminal())
    });
    // A job that ended while this screen was closed still has its capture running.
    Effect::new(move |_| {
        let ended = job_status.get().is_some_and(|s| s.is_terminal());
        let capturing = capture_status.get().is_some_and(|s| !s.is_terminal());
        if ended && capturing {
            if let Some(id) = run.with_untracked(|r| r.as_ref().and_then(|r| r.capture.clone())) {
                store.stop_capture_soon(live, id);
            }
        }
    });

    // Field checks: `Err(i18n key)`.
    let rate_check = move || rate_hint(i18n, &rate.get());
    let count_check = move || validate::optional(&count.get(), validate::parse_positive);
    let duration_check = move || validate::optional(&duration.get(), validate::parse_duration);
    let tx_check = move || {
        if !offline() && tx.with(|t| t.trim().is_empty()) {
            Err("ui-jobs-need-iface")
        } else {
            Ok(())
        }
    };
    let streams_check = move || {
        streams.with(|s| {
            if s.iter().any(|r| r.template.with(|t| t.trim().is_empty())) {
                Err("ui-jobs-need-template")
            } else if s
                .iter()
                .any(|r| validate::parse_positive(&r.share.get()).is_err())
            {
                Err("ui-jobs-bad-weight")
            } else if s
                .iter()
                .any(|r| !r.var_defs.with(|d| r.vars.with(|v| vars_ok(d, v))))
            {
                Err("ui-jobs-bad-vars")
            } else {
                Ok(())
            }
        })
    };
    let all_ok = move || {
        rate_check().is_ok()
            && count_check().is_ok()
            && duration_check().is_ok()
            && tx_check().is_ok()
            && streams_check().is_ok()
    };

    let launch = move || {
        let off = offline();
        let tx_port = if off { None } else { opt(&tx.get_untracked()) };
        let rx_port = if off { None } else { opt(&rx.get_untracked()) };
        let base = stream_base(crate::dom::now_ms());
        let names_by_id: Vec<(String, String)> = templates
            .get_untracked()
            .and_then(Result::ok)
            .map(|l| l.templates.into_iter().map(|t| (t.id, t.name)).collect())
            .unwrap_or_default();
        let rows = streams.get_untracked();
        let names: Vec<String> = rows
            .iter()
            .map(|r| {
                let id = r.template.get_untracked();
                names_by_id
                    .iter()
                    .find(|(i, _)| *i == id)
                    .map_or(id.clone(), |(_, n)| n.clone())
            })
            .collect();
        let job_streams: Vec<JobStream> = rows
            .iter()
            .map(|r| JobStream {
                template_id: opt(&r.template.get_untracked()),
                template: None,
                vars: vars_to_send(&r.vars.get_untracked()),
                weight: validate::parse_positive(&r.share.get_untracked())
                    .ok()
                    .and_then(|w| u32::try_from(w).ok())
                    .unwrap_or(1),
            })
            .collect();
        let body = CreateJob {
            spec: JobSpec {
                name: Some(names.join(" + ")),
                streams: job_streams,
                mix: "weighted".to_owned(),
                iface: tx_port.clone(),
                backend: opt(&backend.get_untracked()),
                rate: opt(&rate.get_untracked()),
                count: validate::parse_positive(&count.get_untracked()).ok(),
                duration: opt(&duration.get_untracked()),
                signature: rx_port.is_some(),
                stream_id: rx_port.is_some().then_some(base),
                // What this screen shows is all that limits the test.
                continuous: true,
                ..JobSpec::default()
            },
            start: true,
        };
        let capture_spec = rx_port.as_ref().map(|port| CaptureSpec {
            name: Some(names.join(" + ")),
            iface: Some(port.clone()),
            // Only this tool's frames: other traffic on the port is not counted.
            filter: Some("wpg".to_owned()),
            keep: 100,
            verify: true,
            // Test frames are rarely addressed to the receive port itself.
            promisc: true,
            // Frames are counted when they arrive, not when they leave: on a
            // loopback interface each one would otherwise count twice.
            include_outgoing: false,
            ..CaptureSpec::default()
        });
        let previous = run.get_untracked().and_then(|r| r.capture);

        busy.set(true);
        error.set(None);
        leptos::task::spawn_local(async move {
            // The last test's capture would only pile up in the Receive list.
            if let Some(old) = previous {
                if api::delete_capture(&old).await.is_ok() {
                    live.forget_capture(&old);
                }
            }
            let mut capture_id = None;
            let mut failed = None;
            if let Some(spec) = capture_spec {
                match api::create_capture(&spec).await {
                    Ok(c) => capture_id = Some(c.id),
                    Err(e) => failed = Some(e),
                }
            }
            if failed.is_none() {
                match api::create_job(&body).await {
                    Ok(j) => {
                        if let Some(port) = &body.spec.iface {
                            prefs::save_last_iface(port);
                        }
                        store.set(Some(Run {
                            job: j.id,
                            capture: capture_id.take(),
                            stream_base: base,
                            names,
                        }));
                    }
                    Err(e) => failed = Some(e),
                }
            }
            // No job: do not leave its capture behind.
            if let Some(orphan) = capture_id {
                let _ = api::delete_capture(&orphan).await;
            }
            error.set(failed);
            live.jobs_rev.update(|r| *r += 1);
            live.captures_rev.update(|r| *r += 1);
            busy.set(false);
            confirming.set(false);
        });
    };

    let start = move || {
        submitted.set(true);
        if !all_ok() || busy.get_untracked() {
            return;
        }
        if offline() {
            launch();
        } else {
            confirming.set(true);
        }
    };
    let stop = move |_| {
        let Some(id) = run.with_untracked(|r| r.as_ref().map(|r| r.job.clone())) else {
            return;
        };
        busy.set(true);
        leptos::task::spawn_local(async move {
            if let Err(e) = api::job_action(&id, JobAction::Stop).await {
                toasts.error(e.message(i18n));
            }
            live.jobs_rev.update(|r| *r += 1);
            busy.set(false);
        });
    };

    let field_error = move |r: Result<(), &'static str>| {
        r.err()
            .filter(|_| submitted.get())
            .map(|k| view! { <p class="mt-1 text-xs text-rose-600 dark:text-rose-400">{move || i18n.t(k)}</p> })
    };
    let input_class = move |ok: bool| {
        if ok || !submitted.get() {
            INPUT
        } else {
            INPUT_INVALID
        }
    };
    let add_stream = move |_| {
        let key = next_key.get_value();
        next_key.set_value(key + 1);
        streams.update(|s| s.push(StreamRow::new(key, &SetupStream::default())));
    };

    // A port picker; `none_key` adds a "no port" choice.
    let port_select = move |id: &'static str, port: RwSignal<String>, none_key: &'static str| {
        move || match ifaces.get() {
            None => view! { <Loading /> }.into_any(),
            Some(Err(e)) => view! { <ErrorBox error=e /> }.into_any(),
            Some(Ok(list)) => view! {
                <select
                    id=id
                    class=move || input_class(id != "test-tx" || tx_check().is_ok())
                    disabled=move || offline() || active.get()
                    on:change=move |ev| port.set(event_target_value(&ev))
                >
                    <option value="" selected=move || port.with(String::is_empty)>
                        {move || i18n.t(none_key)}
                    </option>
                    {list
                        .into_iter()
                        .filter(|x| x.allowed)
                        .map(|x| {
                            let name = x.name.clone();
                            let value = x.name.clone();
                            view! {
                                <option value=value selected=move || port.get() == name>
                                    {move || port_text(i18n, &x)}
                                </option>
                            }
                        })
                        .collect_view()}
                </select>
            }
            .into_any(),
        }
    };

    view! {
        <PageHeader title=tr("ui-nav-test")>
            <div class="max-md:hidden">
                {move || {
                    if active.get() {
                        view! {
                            <button type="button" class=BTN_DANGER disabled=move || busy.get() on:click=stop>
                                <Icon name=IconName::Stop class="h-4 w-4" />
                                {tr("ui-job-stop")}
                            </button>
                        }
                        .into_any()
                    } else {
                        view! {
                            <button type="button" class=BTN_PRIMARY disabled=move || busy.get() on:click=move |_| start()>
                                <Icon name=IconName::Play class="h-4 w-4" />
                                {tr("ui-test-start")}
                            </button>
                        }
                        .into_any()
                    }
                }}
            </div>
        </PageHeader>
        <ViewOnlyNote />
        <Show when=cannot_send>
            <p role="status" class="mb-4 flex flex-wrap items-center gap-x-3 gap-y-1 rounded-md border border-amber-300 bg-amber-50 px-3 py-2 text-sm text-amber-900 dark:border-amber-500/40 dark:bg-amber-500/10 dark:text-amber-200">
                <Icon name=IconName::Warning class="h-4 w-4" />
                <span>{tr("ui-test-cannot-send")}</span>
                <a href="/settings#doctor" class="font-medium underline hover:no-underline">{tr("ui-doctor-details")}</a>
            </p>
        </Show>

        <div class="grid gap-4 xl:grid-cols-[minmax(0,26rem)_minmax(0,1fr)]">
            <form
                class="space-y-4"
                novalidate
                on:submit=move |ev| {
                    ev.prevent_default();
                    if !active.get_untracked() {
                        start();
                    }
                }
            >
                // Lets Enter in a field start the test (the visible button is in the page header).
                <button type="submit" class="hidden" tabindex="-1" aria-hidden="true"></button>
                <fieldset class=CARD>
                    <legend class="float-left mb-3 text-sm font-semibold">{tr("ui-test-ports")}</legend>
                    <div class="clear-both grid gap-3 sm:grid-cols-2 xl:grid-cols-1">
                        <div>
                            <label for="test-tx" class=LABEL>{tr("ui-test-tx-port")}</label>
                            {port_select("test-tx", tx, "ui-jobs-choose-iface")}
                            {move || field_error(tx_check())}
                        </div>
                        <div>
                            <label for="test-rx" class=LABEL>{tr("ui-test-rx-port")}</label>
                            {port_select("test-rx", rx, "ui-test-rx-none")}
                        </div>
                    </div>
                </fieldset>

                <fieldset class=CARD disabled=move || active.get()>
                    <legend class="float-left mb-3 text-sm font-semibold">{tr("ui-jobs-streams")}</legend>
                    <div class="clear-both">
                    {move || match templates.get() {
                        None => view! { <Loading /> }.into_any(),
                        Some(Err(e)) => view! { <ErrorBox error=e /> }.into_any(),
                        Some(Ok(list)) => {
                            let list = StoredValue::new(list.templates);
                            view! {
                                <div class="space-y-2">
                                    <For
                                        each=move || streams.get()
                                        key=|r| r.key
                                        children=move |row: StreamRow| {
                                            let tid = format!("test-tpl-{}", row.key);
                                            let sid = format!("test-share-{}", row.key);
                                            let builder_href = move || {
                                                format!("/builder?template={}", api::enc(&row.template.get()))
                                            };
                                            view! {
                                                <div>
                                                    <div class="flex items-end gap-2">
                                                        <div class="min-w-0 flex-1">
                                                            <label for=tid.clone() class="sr-only">{tr("ui-jobs-template")}</label>
                                                            <select
                                                                id=tid
                                                                class=INPUT
                                                                on:change=move |ev| {
                                                                    row.vars.set(VarValues::new());
                                                                    row.template.set(event_target_value(&ev));
                                                                }
                                                            >
                                                                <option value="" selected=move || row.template.with(String::is_empty)>
                                                                    {tr("ui-jobs-choose-template")}
                                                                </option>
                                                                {list
                                                                    .get_value()
                                                                    .into_iter()
                                                                    .map(|t| {
                                                                        let id = t.id.clone();
                                                                        let id2 = t.id.clone();
                                                                        let label = if t.error.is_some() {
                                                                            format!("{} ⚠", t.name)
                                                                        } else {
                                                                            t.name.clone()
                                                                        };
                                                                        view! {
                                                                            <option
                                                                                value=id
                                                                                disabled=t.error.is_some()
                                                                                selected=move || row.template.get() == id2
                                                                            >
                                                                                {label}
                                                                            </option>
                                                                        }
                                                                    })
                                                                    .collect_view()}
                                                            </select>
                                                        </div>
                                                        <Show when=move || { streams.with(Vec::len) > 1 }>
                                                            <div class="w-16">
                                                                <label for=sid.clone() class=LABEL>{tr("ui-test-share")}</label>
                                                                <input
                                                                    id=sid.clone()
                                                                    class=INPUT
                                                                    inputmode="numeric"
                                                                    prop:value=move || row.share.get()
                                                                    on:input=move |ev| row.share.set(event_target_value(&ev))
                                                                />
                                                            </div>
                                                        </Show>
                                                        <Show when=move || row.template.with(|t| !t.is_empty())>
                                                            <a
                                                                class=BTN_GHOST
                                                                href=builder_href
                                                                aria-label=tr("ui-test-open-builder")
                                                                title=tr("ui-test-open-builder")
                                                            >
                                                                <Icon name=IconName::Edit class="h-4 w-4" />
                                                            </a>
                                                        </Show>
                                                        <Show when=move || { streams.with(Vec::len) > 1 }>
                                                            <button
                                                                type="button"
                                                                class=BTN_GHOST
                                                                aria-label=tr("ui-jobs-remove-stream")
                                                                title=tr("ui-jobs-remove-stream")
                                                                on:click=move |_| streams.update(|s| s.retain(|r| r.key != row.key))
                                                            >
                                                                <Icon name=IconName::Trash class="h-4 w-4" />
                                                            </button>
                                                        </Show>
                                                    </div>
                                                    <VarFields
                                                        id_prefix=format!("test-var-{}", row.key)
                                                        template=row.template
                                                        defs=row.var_defs
                                                        values=row.vars
                                                        submitted=submitted
                                                    />
                                                </div>
                                            }
                                        }
                                    />
                                </div>
                            }
                            .into_any()
                        }
                    }}
                    {move || field_error(streams_check())}
                    <div class="mt-3 flex flex-wrap items-center gap-2">
                        <button type="button" class=BTN on:click=add_stream>
                            <Icon name=IconName::Plus class="h-4 w-4" />
                            {tr("ui-jobs-add-stream")}
                        </button>
                        <a class=BTN href="/builder">
                            <Icon name=IconName::Builder class="h-4 w-4" />
                            {tr("ui-dash-build-packet")}
                        </a>
                    </div>
                    </div>
                </fieldset>

                <fieldset class=CARD disabled=move || active.get()>
                    <legend class="float-left mb-3 text-sm font-semibold">{tr("ui-jobs-how")}</legend>
                    <div class="clear-both grid gap-3 sm:grid-cols-2">
                        <div class="sm:col-span-2">
                            <label for="test-rate" class=LABEL>{tr("ui-jobs-rate")}</label>
                            <input
                                id="test-rate"
                                class=move || if rate_check().is_ok() { INPUT } else { INPUT_INVALID }
                                placeholder="1Mpps · 10Gbps · 50% · unlimited"
                                aria-describedby="test-rate-hint"
                                aria-invalid=move || rate_check().is_err().to_string()
                                prop:value=move || rate.get()
                                on:input=move |ev| rate.set(event_target_value(&ev))
                            />
                            <p
                                id="test-rate-hint"
                                class=move || if rate_check().is_ok() { "mt-1 text-xs text-slate-500" } else { "mt-1 text-xs text-rose-600 dark:text-rose-400" }
                                aria-live="polite"
                            >
                                {move || match rate_check() {
                                    Ok(s) => s,
                                    Err(k) => i18n.t(k),
                                }}
                            </p>
                        </div>
                        <div>
                            <label for="test-duration" class=LABEL>{tr("ui-jobs-duration")}</label>
                            <input
                                id="test-duration"
                                class=move || input_class(duration_check().is_ok())
                                placeholder="10s · 5m"
                                prop:value=move || duration.get()
                                on:input=move |ev| duration.set(event_target_value(&ev))
                            />
                            {move || field_error(duration_check())}
                        </div>
                        <div>
                            <label for="test-count" class=LABEL>{tr("ui-jobs-count")}</label>
                            <input
                                id="test-count"
                                class=move || input_class(count_check().is_ok())
                                inputmode="numeric"
                                placeholder=tr("ui-unlimited")
                                prop:value=move || count.get()
                                on:input=move |ev| count.set(event_target_value(&ev))
                            />
                            {move || field_error(count_check())}
                        </div>
                    </div>
                    <details class="mt-3">
                        <summary class="cursor-pointer text-xs font-medium text-slate-600 dark:text-slate-400">{tr("ui-jobs-advanced")}</summary>
                        <div class="mt-2">
                            <label for="test-backend" class=LABEL>{tr("ui-jobs-backend")}</label>
                            <select id="test-backend" class=INPUT on:change=move |ev| backend.set(event_target_value(&ev))>
                                <option value="" selected=move || backend.with(String::is_empty)>
                                    {move || {
                                        let name = backends.get().and_then(Result::ok).map(|b| b.default).unwrap_or_default();
                                        i18n.ta("ui-test-backend-auto", &[("backend", name)])
                                    }}
                                </option>
                                {move || {
                                    backends
                                        .get()
                                        .and_then(Result::ok)
                                        .map(|b| {
                                            b.backends
                                                .into_iter()
                                                // Writing a file is a job option (Jobs screen).
                                                .filter(|x| x.available && x.name != "pcapfile")
                                                .map(|x| {
                                                    let n = x.name.clone();
                                                    view! {
                                                        <option value=x.name.clone() selected=move || backend.get() == n>
                                                            {x.name.clone()}
                                                        </option>
                                                    }
                                                })
                                                .collect_view()
                                        })
                                }}
                            </select>
                        </div>
                    </details>
                </fieldset>
                {move || error.get().map(|e| view! { <ErrorBox error=e /> })}
            </form>

            <section aria-labelledby="test-results-h" class=CARD>
                <div class="mb-3 flex flex-wrap items-center gap-2">
                    <h2 id="test-results-h" class="text-sm font-semibold">{tr("ui-test-results")}</h2>
                    {move || job_status.get().map(|s| {
                        let detail = s.detail.clone().map(|d| reason_key(&d).map_or(d, |k| i18n.t(k)));
                        view! {
                            <StateBadge status=s />
                            <span class="text-xs text-slate-500">{detail}</span>
                        }
                    })}
                    {move || run.get().map(|r| view! {
                        <a class="ml-auto text-xs text-sky-700 underline dark:text-sky-400" href=format!("/jobs?job={}", api::enc(&r.job))>
                            {tr("ui-job-detail")}
                        </a>
                    })}
                </div>
                {move || match run.get() {
                    None => view! { <Empty text=tr("ui-test-empty") /> }.into_any(),
                    Some(r) => view! { <Results run=r tx=tx_stats rx=rx_stats settled=settled /> }.into_any(),
                }}
            </section>
        </div>

        <Show when=move || confirming.get()>
            <Confirm
                title=tr("ui-confirm-send-title")
                confirm_label=tr("ui-confirm-send")
                danger=true
                busy=busy
                on_confirm=move || launch()
                on_cancel=move || confirming.set(false)
            >
                <p>{tr("ui-confirm-send-body")}</p>
                <dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 rounded-md bg-slate-50 p-3 text-xs dark:bg-slate-800">
                    <dt class="text-slate-500">{tr("ui-test-tx-port")}</dt>
                    <dd class="font-semibold break-all">
                        {move || {
                            let name = tx.get();
                            ifaces
                                .get()
                                .and_then(Result::ok)
                                .and_then(|l| l.into_iter().find(|x| x.name == name))
                                .map_or(name, |x| x.label().to_owned())
                        }}
                    </dd>
                    <dt class="text-slate-500">{tr("ui-jobs-rate")}</dt>
                    <dd class="font-mono font-semibold">
                        {move || opt(&rate.get()).unwrap_or_else(|| i18n.t("ui-rate-default"))}
                    </dd>
                </dl>
            </Confirm>
        </Show>
    }
}

/// Counters and the per-stream table of a run.
#[component]
fn Results(
    run: Run,
    tx: Signal<Option<Stats>>,
    rx: Signal<Option<RxStats>>,
    settled: Signal<bool>,
) -> impl IntoView {
    let i18n = use_i18n();
    let measured = run.capture.is_some();
    let run = StoredValue::new(run);
    let table = Memo::new(move |_| {
        let t = tx.get();
        let r = rx.get().and_then(|s| s.verify);
        run.with_value(|run| rows(run, t.as_ref(), r.as_ref(), settled.get()))
    });
    let dash = || "–".to_owned();
    let int = move |n: u64| fmt::int(i18n.locale.get(), n);
    let sent = move || tx.get().map(|s| s.packets);
    let received = move || table.with(|t| t.iter().map(Row::received).sum::<u64>());
    let lost = move || table.with(|t| t.iter().filter_map(|r| r.lost).sum::<u64>());
    #[allow(clippy::cast_precision_loss)] // display only
    let loss_text = move || {
        if !measured {
            return dash();
        }
        let ratio = match sent() {
            Some(s) if s > 0 => lost() as f64 / s as f64,
            _ => 0.0,
        };
        format!("{} ({})", int(lost()), fmt::percent(ratio))
    };
    let unsigned = move || tx.get().map_or(0, |s| s.unsigned);
    // Red as soon as a frame is lost; green once the finished test lost none.
    let lost_class = move || {
        if measured && lost() > 0 {
            "truncate text-lg font-semibold tabular-nums text-rose-600 dark:text-rose-400"
        } else if measured && settled.get() && sent().is_some_and(|s| s > 0) {
            "truncate text-lg font-semibold tabular-nums text-emerald-600 dark:text-emerald-400"
        } else {
            "truncate text-lg font-semibold tabular-nums"
        }
    };

    view! {
        <dl class="grid grid-cols-2 gap-4 sm:grid-cols-3">
            <Stat label=tr("ui-test-sent") value=Signal::derive(move || sent().map_or_else(dash, int)) />
            <Stat label=tr("ui-rx-received") value=Signal::derive(move || if measured { int(received()) } else { dash() }) />
            <div class="min-w-0">
                <dt class="truncate text-xs text-slate-500 dark:text-slate-400">{tr("ui-rx-lost")}</dt>
                <dd id="test-lost" class=lost_class>{loss_text}</dd>
            </div>
            <Stat label=tr("ui-test-tx-rate") value=Signal::derive(move || tx.get().map_or_else(dash, |s| fmt::si(s.pps, "pps"))) />
            <Stat
                label=tr("ui-test-rx-rate")
                value=Signal::derive(move || rx.get().filter(|_| measured).map_or_else(dash, |s| fmt::si(s.matched_pps, "pps")))
            />
            <Stat
                label=tr("ui-test-latency")
                value=Signal::derive(move || table.with(|t| mean_latency_ns(t)).map_or_else(dash, fmt::nanos))
            />
        </dl>
        {(!measured).then(|| view! {
            <p class="mt-3 text-xs text-slate-500 dark:text-slate-400">{tr("ui-test-no-rx")}</p>
        })}
        <Show when=move || { measured && unsigned() > 0 }>
            <p role="status" class="mt-3 text-xs text-amber-700 dark:text-amber-300">
                {move || i18n.ta("ui-test-unsigned", &[("count", int(unsigned()))])}
            </p>
        </Show>
        <div class="mt-4 overflow-x-auto rounded-md border border-slate-200 dark:border-slate-800">
            <table class="min-w-full divide-y divide-slate-200 dark:divide-slate-800">
                <caption class="sr-only">{tr("ui-test-results")}</caption>
                <thead>
                    <tr>
                        <th scope="col" class=TH>{tr("ui-rx-stream")}</th>
                        <th scope="col" class=format!("{TH} text-right")>{tr("ui-test-sent")}</th>
                        <th scope="col" class=format!("{TH} text-right")>{tr("ui-rx-received")}</th>
                        <th scope="col" class=format!("{TH} text-right")>{tr("ui-rx-lost")}</th>
                        <th scope="col" class=format!("{TH} text-right")>{tr("ui-rx-out-of-order")}</th>
                        <th scope="col" class=format!("{TH} text-right")>{tr("ui-rx-duplicates")}</th>
                        <th scope="col" class=format!("{TH} text-right")>{tr("ui-rx-latency")}</th>
                        <th scope="col" class=format!("{TH} text-right")>{tr("ui-rx-jitter")}</th>
                    </tr>
                </thead>
                <tbody class="divide-y divide-slate-100 dark:divide-slate-800">
                    {move || {
                        let loc = i18n.locale.get();
                        table
                            .get()
                            .into_iter()
                            .map(|r| {
                                let n = |v: Option<u64>| v.map_or_else(dash, |n| fmt::int(loc, n));
                                let lost_cls = if r.lost.is_some_and(|l| l > 0) {
                                    format!("{TD_NUM} font-semibold whitespace-nowrap text-rose-600 dark:text-rose-400")
                                } else {
                                    format!("{TD_NUM} whitespace-nowrap")
                                };
                                let lost = match (r.lost, r.loss_ratio()) {
                                    (Some(l), Some(ratio)) => format!("{} ({})", fmt::int(loc, l), fmt::percent(ratio)),
                                    _ => dash(),
                                };
                                let v = r.verify.as_ref();
                                let warn_cls = |warn: bool| {
                                    if warn {
                                        format!("{TD_NUM} font-semibold text-amber-700 dark:text-amber-400")
                                    } else {
                                        TD_NUM.to_owned()
                                    }
                                };
                                let latency = v.map_or_else(dash, |v| {
                                    format!(
                                        "{} / {} / {}",
                                        fmt::nanos(v.latency_min_ns),
                                        fmt::nanos(v.latency_avg_ns),
                                        fmt::nanos(v.latency_max_ns)
                                    )
                                });
                                view! {
                                    <tr>
                                        <td class=TD>{r.name.clone()}</td>
                                        <td class=TD_NUM>{n(r.sent)}</td>
                                        <td class=TD_NUM>{n(measured.then(|| r.received()))}</td>
                                        <td class=lost_cls>{lost}</td>
                                        <td class=warn_cls(v.is_some_and(|v| v.out_of_order > 0))>{n(v.map(|v| v.out_of_order))}</td>
                                        <td class=warn_cls(v.is_some_and(|v| v.duplicates > 0))>{n(v.map(|v| v.duplicates))}</td>
                                        <td class=format!("{TD_NUM} whitespace-nowrap text-xs")>{latency}</td>
                                        <td class=format!("{TD_NUM} whitespace-nowrap text-xs")>{v.map_or_else(dash, |v| fmt::nanos(v.jitter_ns))}</td>
                                    </tr>
                                }
                            })
                            .collect_view()
                    }}
                </tbody>
            </table>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::StreamStats;

    fn run(capture: bool, names: &[&str]) -> Run {
        Run {
            job: "j1".to_owned(),
            capture: capture.then(|| "c1".to_owned()),
            stream_base: 0x100,
            names: names.iter().map(|s| (*s).to_owned()).collect(),
        }
    }

    fn tx(per_stream: &[u64]) -> Stats {
        Stats {
            packets: per_stream.iter().sum(),
            per_stream: per_stream
                .iter()
                .map(|p| StreamStats {
                    packets: *p,
                    ..StreamStats::default()
                })
                .collect(),
            ..Stats::default()
        }
    }

    fn seen(stream_id: u32, received: u64, lost: u64, latency_avg_ns: i64) -> StreamVerify {
        StreamVerify {
            stream_id,
            received,
            lost,
            latency_avg_ns,
            ..StreamVerify::default()
        }
    }

    #[test]
    fn setup_defaults_and_round_trip() {
        let d = Setup::parse(None);
        assert_eq!(d.rate, DEFAULT_RATE);
        assert_eq!(d.duration, DEFAULT_DURATION);
        assert_eq!(d.streams.len(), 1);
        assert_eq!(Setup::parse(Some("not json")), d);
        // A setup saved without streams still shows one row to fill in.
        assert_eq!(Setup::parse(Some(r#"{"streams":[]}"#)).streams.len(), 1);
        let s = Setup {
            tx: "eth0".to_owned(),
            rx: "eth1".to_owned(),
            rate: "50%".to_owned(),
            ..Setup::default()
        };
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(Setup::parse(Some(&json)), s);
    }

    #[test]
    fn stream_base_changes_and_leaves_room() {
        let a = stream_base(1_700_000_000_000.0);
        let b = stream_base(1_700_000_001_000.0);
        assert_ne!(a, b);
        assert_eq!(a & 0xff, 0, "room for 256 streams");
        assert_eq!(stream_base(-5.0), 0);
        assert_eq!(stream_base(f64::from(u32::MAX) * 1e6) & 0xff, 0);
    }

    #[test]
    fn rows_without_receive_port() {
        let r = rows(&run(false, &["a", "b"]), Some(&tx(&[10, 20])), None, true);
        assert_eq!(r.len(), 2);
        assert_eq!(r[1].sent, Some(20));
        assert_eq!(r[1].lost, None);
        assert_eq!(r[1].loss_ratio(), None);
        // Nothing sent yet.
        let r = rows(&run(false, &["a"]), None, None, false);
        assert_eq!(r[0].sent, None);
    }

    #[test]
    fn single_stream_falls_back_to_the_total() {
        let t = Stats {
            packets: 7,
            ..Stats::default()
        };
        assert_eq!(
            rows(&run(false, &["a"]), Some(&t), None, false)[0].sent,
            Some(7)
        );
        assert_eq!(
            rows(&run(false, &["a", "b"]), Some(&t), None, false)[0].sent,
            None
        );
    }

    #[test]
    fn loss_while_running_and_once_settled() {
        let report = VerifyReport {
            streams: vec![
                seen(0x101, 90, 3, 2000),
                seen(0x100, 100, 0, 1000),
                seen(7, 5, 5, 0),
            ],
            ..VerifyReport::default()
        };
        let t = tx(&[100, 100]);
        // Running: the gaps seen so far.
        let r = rows(&run(true, &["a", "b"]), Some(&t), Some(&report), false);
        assert_eq!((r[0].received(), r[0].lost), (100, Some(0)));
        assert_eq!((r[1].received(), r[1].lost), (90, Some(3)));
        // Settled: everything sent but not received, the tail included.
        let r = rows(&run(true, &["a", "b"]), Some(&t), Some(&report), true);
        assert_eq!(r[0].lost, Some(0));
        assert_eq!(r[1].lost, Some(10));
        assert_eq!(r[1].loss_ratio(), Some(0.1));
        assert_eq!(mean_latency_ns(&r), Some((100 * 1000 + 90 * 2000) / 190));
        // A stream the receive port never saw is lost entirely.
        let r = rows(
            &run(true, &["a", "b"]),
            Some(&t),
            Some(&VerifyReport::default()),
            true,
        );
        assert_eq!(r[0].lost, Some(100));
        assert_eq!(mean_latency_ns(&r), None);
        // More received than sent (duplicates) is not a negative loss.
        let dup = VerifyReport {
            streams: vec![seen(0x100, 120, 0, 0)],
            ..VerifyReport::default()
        };
        assert_eq!(
            rows(&run(true, &["a"]), Some(&tx(&[100])), Some(&dup), true)[0].lost,
            Some(0)
        );
    }

    #[test]
    fn pushed_state_does_not_revive_a_finished_job() {
        let s = |state: &str| {
            Some(JobStatus {
                state: state.to_owned(),
                detail: None,
            })
        };
        assert_eq!(newer(s("finished"), s("running")), s("finished"));
        assert_eq!(newer(s("running"), s("finished")), s("finished"));
        assert_eq!(newer(s("running"), None), s("running"));
        assert_eq!(newer(None, s("paused")), s("paused"));
        assert_eq!(newer(None, None), None);
    }
}

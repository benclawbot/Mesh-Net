//! Single-tenant discrete-event replay; not a benchmark or a permission to run.
use mesh_core::{Plan, Scenario, decide, sha};
use serde::{Deserialize, Serialize};
const EPS: f64 = 1e-7;
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Job {
    pub arrival_s: f64,
    pub rows: u32,
    pub objective_s: f64,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Outage {
    pub worker: usize,
    pub off_s: f64,
    pub on_s: f64,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Trace {
    pub schema: u8,
    pub scenario: Scenario,
    pub jobs: Vec<Job>,
    pub outages: Vec<Outage>,
}
impl Trace {
    pub fn validate(&self) -> Result<(), String> {
        self.scenario.validate()?;
        let n = (self.scenario.cpus + self.scenario.gpus) as usize;
        if self.schema != 1
            || n > 8
            || self.jobs.is_empty()
            || self.jobs.len() > 128
            || self.outages.len() > 256
        {
            return Err("TRACE_BOUNDS".into());
        }
        for j in &self.jobs {
            if j.rows == 0
                || j.rows > 10_000_000
                || !bound(j.arrival_s)
                || !bound(j.objective_s)
                || j.objective_s <= 0.
            {
                return Err("TRACE_JOB".into());
            }
        }
        for o in &self.outages {
            if o.worker >= n || !bound(o.off_s) || !bound(o.on_s) || o.on_s <= o.off_s {
                return Err("TRACE_OUTAGE".into());
            }
        }
        Ok(())
    }
}
fn bound(x: f64) -> bool {
    (0.0..=86_400_000.).contains(&x)
}
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Policy {
    Local,
    Single,
    Static,
    Adaptive,
}
#[derive(Serialize, Debug)]
pub struct Row {
    pub job: usize,
    pub status: &'static str,
    pub attempts: u8,
    pub finished_s: f64,
    pub elapsed_s: f64,
    pub on_time: bool,
    pub application_bytes: f64,
    pub worker_seconds: f64,
    pub placements: Vec<String>,
}
#[derive(Serialize, Debug)]
pub struct Report {
    pub policy: Policy,
    pub trace_sha256: String,
    pub rows: Vec<Row>,
    pub verified_on_time_rows: u64,
    pub goodput_rows_s: f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    New,
    Ready,
    Setup,
    Input,
    Compute,
    Output,
    VerifyQueue,
    Verify,
    Done,
    Failed,
}
struct State {
    st: Stage,
    rem: f64,
    plan: Option<Plan>,
    ids: Vec<usize>,
    attempts: u8,
    bytes: f64,
    held: f64,
    work: f64,
    ready: f64,
    end: f64,
    history: Vec<String>,
}
impl Default for State {
    fn default() -> Self {
        Self {
            st: Stage::New,
            rem: 0.,
            plan: None,
            ids: vec![],
            attempts: 0,
            bytes: 0.,
            held: 0.,
            work: 0.,
            ready: 0.,
            end: 0.,
            history: vec![],
        }
    }
}
pub fn replay(t: &Trace, policy: Policy) -> Result<Report, String> {
    t.validate()?;
    let n = (t.scenario.cpus + t.scenario.gpus) as usize;
    let cpu = t.scenario.cpus as usize;
    let mut warm: Vec<bool> = (0..n).map(|i| i < n - t.scenario.cold as usize).collect();
    let mut s: Vec<State> = t.jobs.iter().map(|_| State::default()).collect();
    let mut now = 0.;
    let mut iterations = 0;
    loop {
        iterations += 1;
        if iterations > 150000 {
            return Err("TRACE_EVENT_LIMIT".into());
        }
        let offline: Vec<bool> = (0..n)
            .map(|i| {
                t.outages
                    .iter()
                    .any(|o| o.worker == i && o.off_s <= now + EPS && now + EPS < o.on_s)
            })
            .collect();
        for (i, r) in s.iter_mut().enumerate() {
            if r.st == Stage::New && t.jobs[i].arrival_s <= now + EPS {
                r.st = Stage::Ready
            }
            if r.ids.iter().any(|&x| offline[x]) {
                r.ids.clear();
                r.held = 0.;
                r.plan = None;
                r.st = if r.attempts >= 3 {
                    Stage::Failed
                } else {
                    Stage::Ready
                };
                r.end = now;
            }
        }
        for r in &mut s {
            while r.rem <= EPS
                && matches!(
                    r.st,
                    Stage::Setup | Stage::Input | Stage::Compute | Stage::Output | Stage::Verify
                )
            {
                let p = r.plan.as_ref().unwrap();
                match r.st {
                    Stage::Setup => {
                        r.st = Stage::Input;
                        r.rem = p.transfer_bytes as f64 * 0.5
                            + p.cold_copies as f64 * t.scenario.model_mb * 5e5
                    }
                    Stage::Input => {
                        for &id in &r.ids {
                            warm[id] = true
                        }
                        r.st = Stage::Compute;
                        r.rem = p.compute_s
                    }
                    Stage::Compute => {
                        r.st = Stage::Output;
                        r.rem = (p.transfer_bytes as f64
                            - p.cold_copies as f64 * t.scenario.model_mb * 1e6)
                            .max(0.)
                            * 0.5
                    }
                    Stage::Output => {
                        r.ids.clear();
                        r.held = 0.;
                        r.st = Stage::VerifyQueue;
                        r.ready = now
                    }
                    Stage::Verify => {
                        r.st = Stage::Done;
                        r.end = now
                    }
                    _ => unreachable!(),
                }
            }
        }
        if !s.iter().any(|r| {
            r.st == Stage::Verify
                || (matches!(
                    r.st,
                    Stage::Setup | Stage::Input | Stage::Compute | Stage::Output
                ) && r.plan.as_ref().is_some_and(|p| p.local()))
        }) {
            if let Some(i) = (0..s.len())
                .filter(|i| s[*i].st == Stage::VerifyQueue)
                .min_by(|i, j| s[*i].ready.total_cmp(&s[*j].ready).then(i.cmp(j)))
            {
                s[i].st = Stage::Verify;
                s[i].rem = s[i].plan.as_ref().unwrap().audit_s;
                if s[i].rem <= EPS {
                    continue;
                }
            }
        }
        let mut changed = false;
        for i in 0..s.len() {
            if s[i].st != Stage::Ready {
                continue;
            }
            let free: Vec<usize> = (0..n)
                .filter(|&x| !offline[x] && !s.iter().any(|r| r.ids.contains(&x)))
                .collect();
            let home_busy = s.iter().any(|r| {
                r.st == Stage::Verify
                    || (matches!(
                        r.st,
                        Stage::Setup | Stage::Input | Stage::Compute | Stage::Output
                    ) && r.plan.as_ref().is_some_and(|p| p.local()))
            });
            let mut a = t.scenario.clone();
            a.rows = t.jobs[i].rows;
            a.cpus = free.iter().filter(|&&id| id < cpu).count() as u32;
            a.gpus = free.len() as u32 - a.cpus;
            a.cold = free.iter().filter(|&&id| !warm[id]).count() as u32;
            let d = decide(&a)?;
            let quota = t.scenario.remaining_mib as f64 * 1048576.
                - s.iter().map(|r| r.bytes + r.held).sum::<f64>();
            let allowed = |p: &Plan| {
                p.eligible && p.transfer_bytes as f64 <= quota.max(0.) && (!p.local() || !home_busy)
            };
            if a.sample_pct == 100. && !a.trusted {
                s[i].st = Stage::Failed;
                s[i].end = now;
                changed = true;
                continue;
            }
            let full = a.sample_pct == 100.;
            let opts: Vec<&Plan> = d
                .candidates
                .iter()
                .filter(|p| allowed(p) && (!full || p.path == "trusted-direct"))
                .collect();
            let pick = match policy {
                Policy::Local => opts.iter().find(|p| p.local()).copied(),
                Policy::Single => opts.iter().find(|p| p.slots() <= 1).copied(),
                Policy::Static => {
                    if full {
                        opts.iter().find(|p| p.local()).copied()
                    } else {
                        opts.iter().find(|p| p.slots() as usize == n).copied()
                    }
                }
                Policy::Adaptive => {
                    let home = opts.iter().find(|p| p.local()).copied();
                    let single = opts.iter().find(|p| p.slots() <= 1).copied();
                    let multi = opts.iter().find(|p| p.slots() > 1).copied();
                    let clears = |x: &Plan, y: &Plan| {
                        x.total_s < y.total_s && x.total_s <= y.total_s * (1. - a.margin_pct / 100.)
                    };
                    if let Some(m) = multi.filter(|m| single.is_none_or(|si| clears(m, si))) {
                        Some(m)
                    } else if let Some(si) = single.filter(|si| home.is_none_or(|h| clears(si, h)))
                    {
                        Some(si)
                    } else {
                        home
                    }
                }
            };
            if let Some(p) = pick {
                // Waiting is itself an alternative. Forecast from current progress only;
                // never consult scheduled withdrawals/returns or future arrivals.
                if matches!(policy, Policy::Adaptive)
                    && !full
                    && s.iter().any(|r| !r.ids.is_empty())
                {
                    let online: Vec<_> = (0..n).filter(|&id| !offline[id]).collect();
                    let active = s
                        .iter()
                        .filter(|r| matches!(r.st, Stage::Input | Stage::Output))
                        .count()
                        .max(1);
                    let link = a.mbps * 1e6 / (8. * active as f64);
                    let release_in = s
                        .iter()
                        .filter(|r| !r.ids.is_empty())
                        .map(|r| {
                            let old = r.plan.as_ref().unwrap();
                            let cold = old.cold_copies as f64 * a.model_mb * 1e6;
                            let outgoing = (old.transfer_bytes as f64 - cold).max(0.) * 0.5;
                            match r.st {
                                Stage::Setup => {
                                    r.rem + old.transfer_bytes as f64 / link + old.compute_s
                                }
                                Stage::Input => r.rem / link + old.compute_s + outgoing / link,
                                Stage::Compute => r.rem + outgoing / link,
                                Stage::Output => r.rem / link,
                                _ => 0.,
                            }
                        })
                        .fold(0.0_f64, f64::max);
                    let mut future = a.clone();
                    future.cpus = online.iter().filter(|&&id| id < cpu).count() as u32;
                    future.gpus = online.len() as u32 - future.cpus;
                    future.cold = online.iter().filter(|&&id| !warm[id]).count() as u32;
                    if let Some(wait) = decide(&future)?
                        .selected
                        .filter(|o| !o.local() && o.transfer_bytes as f64 <= quota.max(0.))
                    {
                        let after = release_in + wait.total_s;
                        if after < p.total_s && after <= p.total_s * (1. - a.margin_pct / 100.) {
                            continue;
                        }
                    }
                }
                let mut g: Vec<_> = free.iter().copied().filter(|&id| id >= cpu).collect();
                g.sort_by_key(|&id| (!warm[id], id));
                let ids: Vec<_> = free
                    .iter()
                    .copied()
                    .filter(|&id| id < cpu)
                    .take(p.cpus as usize)
                    .chain(g.into_iter().take(p.gpus as usize))
                    .collect();
                let r = &mut s[i];
                r.history
                    .push(format!("{}:{}cpu+{}gpu", p.path, p.cpus, p.gpus));
                r.ids = ids;
                r.attempts += 1;
                r.held = p.transfer_bytes as f64;
                r.rem = p.setup_queue_s;
                r.st = Stage::Setup;
                r.plan = Some(p.clone());
                changed = true;
            }
        }
        if changed {
            continue;
        }
        if s.iter()
            .all(|r| matches!(r.st, Stage::Done | Stage::Failed))
        {
            break;
        }
        let flows = s
            .iter()
            .filter(|r| matches!(r.st, Stage::Input | Stage::Output))
            .count();
        let rate = t.scenario.mbps * 1e6 / 8. / flows.max(1) as f64;
        let mut dt = f64::INFINITY;
        for (i, r) in s.iter().enumerate() {
            let v = match r.st {
                Stage::New => t.jobs[i].arrival_s - now,
                Stage::Input | Stage::Output => r.rem / rate,
                Stage::Setup | Stage::Compute | Stage::Verify => r.rem,
                _ => f64::INFINITY,
            };
            dt = dt.min(v)
        }
        for o in &t.outages {
            for z in [o.off_s, o.on_s] {
                if z > now + EPS {
                    dt = dt.min(z - now)
                }
            }
        }
        if dt.is_infinite() {
            for r in &mut s {
                if r.st == Stage::Ready {
                    r.st = Stage::Failed;
                    r.end = now
                }
            }
            continue;
        }
        if dt < 0. {
            return Err("NEGATIVE_EVENT_TIME".into());
        }
        for r in &mut s {
            match r.st {
                Stage::Input | Stage::Output => {
                    let b = (dt * rate).min(r.rem);
                    r.rem -= b;
                    r.bytes += b;
                    r.held = (r.held - b).max(0.)
                }
                Stage::Setup | Stage::Compute | Stage::Verify => {
                    r.rem -= dt;
                    if r.st == Stage::Compute {
                        r.work += dt * r.ids.len().max(1) as f64
                    }
                }
                _ => (),
            }
        }
        now += dt;
    }
    let mut good = 0;
    let first = t
        .jobs
        .iter()
        .map(|j| j.arrival_s)
        .min_by(f64::total_cmp)
        .unwrap();
    let rows = s
        .into_iter()
        .enumerate()
        .map(|(i, r)| {
            let elapsed = r.end - t.jobs[i].arrival_s;
            let ok = r.st == Stage::Done && elapsed <= t.jobs[i].objective_s;
            if ok {
                good += u64::from(t.jobs[i].rows)
            }
            Row {
                job: i,
                status: if r.st == Stage::Done {
                    "modeled-readable"
                } else {
                    "failed-or-held"
                },
                attempts: r.attempts,
                finished_s: r.end,
                elapsed_s: elapsed,
                on_time: ok,
                application_bytes: r.bytes,
                worker_seconds: r.work,
                placements: r.history,
            }
        })
        .collect();
    Ok(Report {
        policy,
        trace_sha256: sha(&serde_json::to_vec(t).map_err(|e| e.to_string())?),
        rows,
        verified_on_time_rows: good,
        goodput_rows_s: good as f64 / (now - first).max(EPS),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    fn case() -> Trace {
        Trace {
            schema: 1,
            scenario: Scenario::preset("lab3").unwrap(),
            jobs: vec![Job {
                arrival_s: 0.,
                rows: 100000,
                objective_s: 2000.,
            }],
            outages: vec![],
        }
    }
    #[test]
    fn stable_reconciles_with_formula() {
        let t = case();
        let d = decide(&t.scenario).unwrap().selected.unwrap();
        for p in [Policy::Static, Policy::Adaptive] {
            let r = replay(&t, p).unwrap();
            assert!((r.rows[0].elapsed_s - d.total_s).abs() < 1e-5);
            assert_eq!(r.rows[0].application_bytes.round() as u64, 200000000)
        }
    }
    #[test]
    fn losses_cost_resources() {
        let mut t = case();
        t.outages.push(Outage {
            worker: 1,
            off_s: 200.,
            on_s: 400.,
        });
        let r = replay(&t, Policy::Static).unwrap();
        assert_eq!(r.rows[0].attempts, 2);
        assert!(r.rows[0].application_bytes > 2e8);
        assert!(r.rows[0].worker_seconds > 1700.);
    }
    #[test]
    fn concurrent_transfers_share_one_link() {
        let mut t = case();
        t.jobs.push(t.jobs[0].clone());
        let r = replay(&t, Policy::Single).unwrap();
        assert!(r.rows.iter().all(|j| j.attempts == 1));
        assert!(r.rows.iter().any(|j| j.elapsed_s > 1380.));
        assert_eq!(
            r.rows
                .iter()
                .map(|j| j.application_bytes as u64)
                .sum::<u64>(),
            400000000
        );
    }
}

#[cfg(test)]
mod waiting_regression {
    use super::*;
    #[test]
    fn large_second_job_waits_instead_of_blocking_the_verifier() {
        let t = Trace {
            schema: 1,
            scenario: Scenario::preset("lab3").unwrap(),
            jobs: vec![
                Job {
                    arrival_s: 0.,
                    rows: 100000,
                    objective_s: 2000.,
                },
                Job {
                    arrival_s: 5.,
                    rows: 100000,
                    objective_s: 2000.,
                },
            ],
            outages: vec![],
        };
        let r = replay(&t, Policy::Adaptive).unwrap();
        assert!(
            r.rows
                .iter()
                .all(|j| j.on_time && j.placements[0].starts_with("pooled"))
        );
    }
}

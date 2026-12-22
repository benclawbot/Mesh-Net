//! Pure, offline contracts. Rates are scenario assumptions, never device observations.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
pub const FIXTURE_ROWS: u32 = 10003;
pub const FIXTURE_SUM: u64 = 297261257;
pub const FIXTURE_SHA: &str = "281d8274ca8edd959eb8070cf03159bc03d16b9349af8d485975d277d7f2178d";
pub fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
pub fn validate_fixture(raw: &[u8]) -> Result<(), String> {
    if raw.len() != FIXTURE_ROWS as usize * 8 {
        return Err("FIXTURE_LENGTH".into());
    }
    let mut sum = 0u64;
    for (n, p) in raw.chunks_exact(8).enumerate() {
        let i = u32::from_le_bytes(p[..4].try_into().unwrap());
        let v = u32::from_le_bytes(p[4..].try_into().unwrap());
        if i as usize != n || v as u64 != (17 * n as u64 + 3) % 65521 {
            return Err("FIXTURE_ROW".into());
        }
        sum += v as u64;
    }
    if sum != FIXTURE_SUM || sha(raw) != FIXTURE_SHA {
        return Err("FIXTURE_DIGEST".into());
    }
    Ok(())
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Scenario {
    pub rows: u32,
    pub trusted: bool,
    pub margin_pct: f64,
    pub remaining_mib: u32,
    pub cpus: u32,
    pub gpus: u32,
    pub cold: u32,
    pub mbps: f64,
    pub model_mb: f64,
    pub bytes_per_row: u32,
    pub extra_bytes_per_row: u32,
    pub cpu_rate: f64,
    pub gpu_rate: f64,
    pub reference_rate: f64,
    pub sample_pct: f64,
    pub cpu_w: f64,
    pub gpu_w: f64,
    pub client_w: f64,
    pub reference_w: f64,
    pub setup_s: f64,
    pub queue_s: f64,
    pub waste_pct: f64,
    pub electricity_chf_kwh: f64,
    pub cpu_chf_h: f64,
    pub gpu_chf_h: f64,
    pub egress_chf_gb: f64,
}
impl Default for Scenario {
    fn default() -> Self {
        Self {
            rows: 100000,
            trusted: true,
            margin_pct: 10.,
            remaining_mib: 2048,
            cpus: 0,
            gpus: 0,
            cold: 0,
            mbps: 10.,
            model_mb: 400.,
            bytes_per_row: 2000,
            extra_bytes_per_row: 0,
            cpu_rate: 20.,
            gpu_rate: 80.,
            reference_rate: 20.,
            sample_pct: 2.,
            cpu_w: 55.,
            gpu_w: 125.,
            client_w: 15.,
            reference_w: 55.,
            setup_s: 10.,
            queue_s: 0.,
            waste_pct: 0.,
            electricity_chf_kwh: 0.25,
            cpu_chf_h: 0.03,
            gpu_chf_h: 0.2,
            egress_chf_gb: 0.1,
        }
    }
}
impl Scenario {
    pub fn preset(name: &str) -> Result<Self, String> {
        let mut s = Self {
            remaining_mib: 2048,
            ..Self::default()
        };
        if name == "owner" {
            return Ok(s);
        }
        s.cpus = 1;
        s.gpus = 4;
        s.mbps = 80.;
        s.remaining_mib = 32768;
        match name {
            "lab3" => s.gpus = 2,
            "lab5" => (),
            "tiny" => s.rows = 100,
            "boundary" => {
                s.rows = 214;
                s.trusted = false
            }
            "full" => s.sample_pct = 100.,
            "mandatory" => {
                s.sample_pct = 100.;
                s.trusted = false
            }
            "cold" => {
                s.cold = 4;
                s.mbps = 10.
            }
            "small-graph" => {
                s.cold = 4;
                s.mbps = 10.;
                s.model_mb = 90.4
            }
            _ => return Err("UNKNOWN_PRESET".into()),
        }
        Ok(s)
    }
    pub fn validate(&self) -> Result<(), String> {
        if !(1..=10_000_000).contains(&self.rows)
            || self.gpus > 32
            || self.cpus > 32
            || self.cpus + self.gpus > 32
            || self.cold > self.gpus
            || self.bytes_per_row == 0
            || self.bytes_per_row > 1_000_000
            || self.extra_bytes_per_row > 1_000_000
        {
            return Err("SCENARIO_BOUNDS".into());
        }
        for x in [self.cpu_rate, self.gpu_rate, self.reference_rate, self.mbps] {
            if !x.is_finite() || !(0.0001..=1e9).contains(&x) {
                return Err("INVALID_RATE".into());
            }
        }
        for x in [
            self.model_mb,
            self.cpu_w,
            self.gpu_w,
            self.reference_w,
            self.client_w,
            self.setup_s,
            self.queue_s,
            self.electricity_chf_kwh,
            self.cpu_chf_h,
            self.gpu_chf_h,
            self.egress_chf_gb,
        ] {
            if !x.is_finite() || !(0.0..=1e9).contains(&x) {
                return Err("INVALID_QUANTITY".into());
            }
        }
        if !(0.0..=100.).contains(&self.margin_pct)
            || !(0.0..=100.).contains(&self.sample_pct)
            || !(0.0..=99.).contains(&self.waste_pct)
        {
            return Err("INVALID_PERCENT".into());
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Plan {
    pub path: String,
    pub cpus: u32,
    pub gpus: u32,
    pub eligible: bool,
    pub cold_copies: u32,
    pub transfer_bytes: u64,
    pub compute_s: f64,
    pub transfer_s: f64,
    pub audit_rows: u32,
    pub audit_s: f64,
    pub setup_queue_s: f64,
    pub total_s: f64,
    pub active_wh: f64,
    pub electricity_chf: f64,
    pub hypothetical_fee_chf: f64,
}
impl Plan {
    pub fn slots(&self) -> u32 {
        self.cpus + self.gpus
    }
    pub fn local(&self) -> bool {
        self.slots() == 0
    }
}
#[derive(Debug, Serialize)]
pub struct Decision {
    pub basis: &'static str,
    pub selected: Option<Plan>,
    pub reason: &'static str,
    pub candidates: Vec<Plan>,
}
fn build(s: &Scenario, c: u32, g: u32, trusted: bool) -> Plan {
    let local = c + g == 0;
    let cold = if local {
        0
    } else {
        g.saturating_sub(s.gpus - s.cold)
    };
    let rate = if trusted {
        s.reference_rate
    } else if local {
        s.cpu_rate
    } else {
        f64::from(c) * s.cpu_rate + f64::from(g) * s.gpu_rate
    };
    let compute_s = f64::from(s.rows) / rate / if local { 1. } else { 1. - s.waste_pct / 100. };
    let transfer_bytes = if local {
        0
    } else {
        u64::from(s.rows) * u64::from(s.bytes_per_row + s.extra_bytes_per_row)
            + (s.model_mb * 1e6 * f64::from(cold)).ceil() as u64
    };
    let transfer_s = transfer_bytes as f64 / (s.mbps * 1e6 / 8.);
    let audit_rows = if trusted {
        0
    } else {
        (f64::from(s.rows) * s.sample_pct / 100.).ceil() as u32
    };
    let audit_s = f64::from(audit_rows) / s.reference_rate;
    let setup_queue_s = if local { 0. } else { s.setup_s + s.queue_s };
    let total_s = compute_s + transfer_s + audit_s + setup_queue_s;
    let watts = if trusted {
        s.reference_w
    } else if local {
        s.cpu_w
    } else {
        f64::from(c) * s.cpu_w + f64::from(g) * s.gpu_w
    };
    let active_wh = (watts * compute_s
        + s.reference_w * audit_s
        + if local { 0. } else { s.client_w * total_s })
        / 3600.;
    Plan {
        path: if trusted {
            "trusted-direct"
        } else if local {
            "checked-local"
        } else if c + g == 1 {
            "single-peer"
        } else {
            "pooled"
        }
        .into(),
        cpus: c,
        gpus: g,
        eligible: local || transfer_bytes <= u64::from(s.remaining_mib) * 1048576,
        cold_copies: cold,
        transfer_bytes,
        compute_s,
        transfer_s,
        audit_rows,
        audit_s,
        setup_queue_s,
        total_s,
        active_wh,
        electricity_chf: active_wh * s.electricity_chf_kwh / 1000.,
        hypothetical_fee_chf: (f64::from(c) * s.cpu_chf_h + f64::from(g) * s.gpu_chf_h) * compute_s
            / 3600.
            + transfer_bytes as f64 / 1e9 * s.egress_chf_gb,
    }
}
pub fn decide(s: &Scenario) -> Result<Decision, String> {
    s.validate()?;
    let mut candidates = vec![build(s, 0, 0, false)];
    if s.trusted {
        candidates.push(build(s, 0, 0, true))
    }
    for g in 0..=s.gpus {
        for c in 0..=s.cpus {
            if c + g > 0 {
                candidates.push(build(s, c, g, false));
            }
        }
    }
    candidates.sort_by(|a, b| {
        a.total_s
            .total_cmp(&b.total_s)
            .then(a.active_wh.total_cmp(&b.active_wh))
            .then(a.transfer_bytes.cmp(&b.transfer_bytes))
            .then(a.slots().cmp(&b.slots()))
    });
    let any = |test: fn(&Plan) -> bool| candidates.iter().find(|x| x.eligible && test(x));
    let home = any(Plan::local).unwrap();
    let single = any(|p| p.slots() <= 1).unwrap();
    let split = any(|p| p.slots() > 1);
    let clears = |a: &Plan, b: &Plan| {
        a.total_s < b.total_s && a.total_s <= b.total_s * (1. - s.margin_pct / 100.)
    };
    let (selected, reason) = if s.sample_pct == 100. {
        if s.trusted {
            (
                any(|p| p.path == "trusted-direct"),
                "trusted_instead_of_replay",
            )
        } else {
            (None, "qualification_only")
        }
    } else {
        let best = if split.is_some_and(|p| clears(p, single)) {
            split.unwrap()
        } else if clears(single, home) {
            single
        } else {
            home
        };
        (
            Some(best),
            if !candidates.iter().any(|p| p.eligible && !p.local()) {
                "no_remote_path"
            } else if best != any(|_| true).unwrap() {
                "switching_margin"
            } else {
                "fastest"
            },
        )
    };
    Ok(Decision {
        basis: "modeled; not measurements or permission to run",
        selected: selected.cloned(),
        reason,
        candidates,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn anchor_times() {
        let out = decide(&Scenario::preset("lab5").unwrap()).unwrap();
        let b = out.selected.unwrap();
        assert_eq!(b.gpus, 4);
        assert_eq!(b.cpus, 1);
        assert!((b.total_s - 424.117647).abs() < 0.00001);
        assert!((b.active_wh - 48.63562).abs() < 0.02);
        assert!((b.hypothetical_fee_chf - 0.0878).abs() < 0.0001);
        assert_eq!(
            out.candidates
                .iter()
                .find(|p| p.cpus == 0 && p.gpus == 1)
                .unwrap()
                .total_s,
            1380.
        )
    }
    #[test]
    fn review_regressions() {
        for (n, path) in [
            ("tiny", "trusted-direct"),
            ("boundary", "checked-local"),
            ("full", "trusted-direct"),
            ("owner", "trusted-direct"),
        ] {
            assert_eq!(
                decide(&Scenario::preset(n).unwrap())
                    .unwrap()
                    .selected
                    .unwrap()
                    .path,
                path
            )
        }
        assert!(
            decide(&Scenario::preset("mandatory").unwrap())
                .unwrap()
                .selected
                .is_none()
        );
        let c = decide(&Scenario::preset("cold").unwrap())
            .unwrap()
            .selected
            .unwrap();
        assert_eq!((c.cpus, c.gpus, c.cold_copies), (1, 2, 2));
    }
    #[test]
    fn quota_and_margin() {
        let mut s = Scenario::preset("boundary").unwrap();
        s.margin_pct = 0.;
        assert_eq!(decide(&s).unwrap().selected.unwrap().slots(), 5);
        s.remaining_mib = 0;
        assert!(decide(&s).unwrap().selected.unwrap().local());
        s.waste_pct = 100.;
        assert!(decide(&s).is_err());
    }
}

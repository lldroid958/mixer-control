//! Scene model and first constraint checker.
//!
//! ASSUMPTION: latencies are in samples and supplied per node; real values
//! come from diy-aes67-mixer params once pinned (see spec.lock).

use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq)]
pub enum Source {
    Analog { input: u16 },
    Aes67 { stream: String },
    Lvds { node: u8, channel: u16 },
    HostReturn { id: u16 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    Fpga,
    Host,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertKind {
    Analog,
    Aes67,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ChainNode {
    Effect { kind: String, placement: Placement, latency_samples: u32 },
    Insert { kind: InsertKind, latency_samples: u32 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Send {
    pub bus: String,
    pub level_db: f32,
    pub pre_fader: bool,
    pub pan: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Channel {
    pub id: String,
    pub source: Source,
    pub chain: Vec<ChainNode>,
    pub fader_db: f32,
    pub sends: Vec<Send>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BusKind {
    Group,
    Aux,
    Main,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bus {
    pub id: String,
    pub kind: BusKind,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    pub channels: Vec<Channel>,
    pub busses: Vec<Bus>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Limits {
    /// Fixed cost of one FPGA->host or host->FPGA crossing.
    pub hop_latency_samples: u32,
    pub max_path_latency_samples: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Issue {
    DuplicateChannel(String),
    DuplicateBus(String),
    UnknownBus { channel: String, bus: String },
    LatencyExceeded { channel: String, samples: u32, max: u32 },
}

/// Total latency of a channel chain, counting FPGA<->host hops.
/// The path starts and ends on the FPGA.
pub fn chain_latency(ch: &Channel, limits: &Limits) -> u32 {
    let mut at = Placement::Fpga;
    let mut total = 0;
    for n in &ch.chain {
        match n {
            ChainNode::Effect { placement, latency_samples, .. } => {
                if *placement != at {
                    total += limits.hop_latency_samples;
                    at = *placement;
                }
                total += latency_samples;
            }
            ChainNode::Insert { latency_samples, .. } => total += latency_samples,
        }
    }
    if at == Placement::Host {
        total += limits.hop_latency_samples;
    }
    total
}

pub fn check(scene: &Scene, limits: &Limits) -> Vec<Issue> {
    let mut issues = vec![];
    let mut bus_ids = HashSet::new();
    for b in &scene.busses {
        if !bus_ids.insert(b.id.as_str()) {
            issues.push(Issue::DuplicateBus(b.id.clone()));
        }
    }
    let mut ch_ids = HashSet::new();
    for c in &scene.channels {
        if !ch_ids.insert(c.id.as_str()) {
            issues.push(Issue::DuplicateChannel(c.id.clone()));
        }
        for s in &c.sends {
            if !bus_ids.contains(s.bus.as_str()) {
                issues.push(Issue::UnknownBus { channel: c.id.clone(), bus: s.bus.clone() });
            }
        }
        let lat = chain_latency(c, limits);
        if lat > limits.max_path_latency_samples {
            issues.push(Issue::LatencyExceeded {
                channel: c.id.clone(),
                samples: lat,
                max: limits.max_path_latency_samples,
            });
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits() -> Limits {
        Limits { hop_latency_samples: 10, max_path_latency_samples: 50 }
    }

    fn eff(p: Placement, l: u32) -> ChainNode {
        ChainNode::Effect { kind: "x".into(), placement: p, latency_samples: l }
    }

    fn ch(chain: Vec<ChainNode>, bus: &str) -> Channel {
        Channel {
            id: "c1".into(),
            source: Source::Analog { input: 0 },
            chain,
            fader_db: 0.0,
            sends: vec![Send { bus: bus.into(), level_db: 0.0, pre_fader: false, pan: 0.0 }],
        }
    }

    fn scene(c: Channel) -> Scene {
        Scene { channels: vec![c], busses: vec![Bus { id: "main".into(), kind: BusKind::Main }] }
    }

    #[test]
    fn fpga_only_has_no_hops() {
        let c = ch(vec![eff(Placement::Fpga, 3), eff(Placement::Fpga, 4)], "main");
        assert_eq!(chain_latency(&c, &limits()), 7);
    }

    #[test]
    fn host_round_trip_costs_two_hops() {
        let c = ch(vec![eff(Placement::Fpga, 1), eff(Placement::Host, 5), eff(Placement::Fpga, 1)], "main");
        assert_eq!(chain_latency(&c, &limits()), 1 + 10 + 5 + 10 + 1);
    }

    #[test]
    fn chain_ending_on_host_still_returns() {
        let c = ch(vec![eff(Placement::Host, 5)], "main");
        assert_eq!(chain_latency(&c, &limits()), 10 + 5 + 10);
    }

    #[test]
    fn flags_unknown_bus_and_latency() {
        let c = ch(vec![eff(Placement::Host, 40)], "nope");
        let issues = check(&scene(c), &limits());
        assert!(issues.iter().any(|i| matches!(i, Issue::UnknownBus { .. })));
        assert!(issues.iter().any(|i| matches!(i, Issue::LatencyExceeded { .. })));
    }

    #[test]
    fn clean_scene_has_no_issues() {
        let c = ch(vec![eff(Placement::Fpga, 3)], "main");
        assert!(check(&scene(c), &limits()).is_empty());
    }
}

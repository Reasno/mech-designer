//! Pairwise balance probe for all weapons (slot 3) and techniques (slot 4).
//!
//! Each candidate is paired against every other candidate on three maps,
//! twelve seeds and both spawn sides. Each pair uses the same frame on both
//! sides, and in 2v2 both teams use the same wingman.
//! Win rates use all games, including draws in the denominator.
//!
//! Env knobs: SLOT=3|4, MODE=0(1v1)|1(2v2), SEEDS (default 12), SEED_START (default 1),
//! TARGET=<index> restricts the run to pairs involving one candidate.
//! MIXED_FRAMES=1 rotates through light, medium and heavy frames by seed.
use mech_designer::{
    parts::{DB, Design},
    sim::{Battle, Bot, MAX_TICKS, Outcome},
};
use serde_json::json;

// Each entry contains the candidate's base assembly and the mirrored wingman.
const FORMATIONS: [([u8; 5], [u8; 5]); 3] = [
    ([0, 3, 1, 0, 2], [0, 3, 1, 3, 4]),
    ([2, 2, 0, 0, 2], [2, 2, 0, 0, 2]),
    ([5, 4, 3, 0, 2], [5, 4, 3, 1, 3]),
];

struct Agg {
    games: u32,
    wins: u32,
    losses: u32,
    draws: u32,
    timeouts: u32,
    ticks: u64,
    dealt: f64,
    taken: f64,
    end_hp: f64,
    kills: u32,
    supports: u32,
}

impl Agg {
    fn new() -> Self {
        Self {
            games: 0,
            wins: 0,
            losses: 0,
            draws: 0,
            timeouts: 0,
            ticks: 0,
            dealt: 0.,
            taken: 0.,
            end_hp: 0.,
            kills: 0,
            supports: 0,
        }
    }
    fn record(
        &mut self,
        bot: &Bot,
        dealt: f32,
        taken: f32,
        team: usize,
        out: Option<Outcome>,
        tick: u32,
    ) {
        self.games += 1;
        match out {
            Some(Outcome::Winner(t)) if t == team => self.wins += 1,
            Some(Outcome::Winner(_)) => self.losses += 1,
            _ => self.draws += 1,
        }
        if tick == MAX_TICKS {
            self.timeouts += 1;
        }
        self.ticks += tick as u64;
        self.dealt += dealt as f64;
        self.taken += taken as f64;
        self.end_hp += (bot.hp.max(0) as f64) / bot.max as f64;
        self.kills += bot.kills as u32;
        self.supports += bot.supports as u32;
    }
    fn row(&self, id: &str, mode: &str) -> serde_json::Value {
        let g = self.games.max(1) as f64;
        json!({
            "id": id, "mode": mode, "games": self.games,
            "wld": [self.wins, self.losses, self.draws],
            "winRate": (self.wins as f64 / g * 10000.).round() / 100.,
            "timeouts": self.timeouts,
            "avgTicks": (self.ticks as f64 / g).round() as u32,
            "avgDealt": (self.dealt / g).round() as u32,
            "avgTaken": (self.taken / g).round() as u32,
            "avgEndHp": (self.end_hp / g * 100.).round() as u32,
            "kills": self.kills, "supports": self.supports,
        })
    }
}

fn damage(b: &Bot) -> f32 {
    b.contribution * b.max as f32 / b.d.cost() as f32
}

fn main() {
    let slot_env = std::env::var("SLOT").ok();
    let mode_env = std::env::var("MODE").ok();
    let target = std::env::var("TARGET")
        .ok()
        .map(|value| value.parse::<usize>().expect("TARGET must be a part index"));
    let seeds = std::env::var("SEEDS")
        .ok()
        .map(|value| value.parse::<u64>().expect("SEEDS must be an integer"))
        .unwrap_or(12);
    let seed_start = std::env::var("SEED_START")
        .ok()
        .map(|value| value.parse::<u64>().expect("SEED_START must be an integer"))
        .unwrap_or(1);
    assert!(seeds > 0, "SEEDS must be positive");
    assert!(seed_start > 0, "SEED_START must be positive");
    let seed_end = seed_start.checked_add(seeds).expect("seed range overflow");
    let formations = if std::env::var_os("MIXED_FRAMES").is_some() {
        &FORMATIONS[..]
    } else {
        &FORMATIONS[1..2]
    };
    for slot in [3usize, 4] {
        if slot_env.as_deref() == Some("3") && slot == 4 {
            continue;
        }
        if slot_env.as_deref() == Some("4") && slot == 3 {
            continue;
        }
        let count = DB.slots[slot].len();
        assert!(
            target.is_none_or(|index| index < count),
            "TARGET is outside slot {slot}"
        );
        let ids: Vec<_> = DB.slots[slot].iter().map(|part| part.id.as_str()).collect();
        for mode in [false, true] {
            if mode_env.as_deref() == Some("0") && mode {
                continue;
            }
            if mode_env.as_deref() == Some("1") && !mode {
                continue;
            }
            let mut aggs: Vec<Agg> = (0..count).map(|_| Agg::new()).collect();
            let mut pair_wins = vec![vec![0u32; count]; count];
            for i in 0..count {
                for j in (i + 1)..count {
                    if target.is_some_and(|index| index != i && index != j) {
                        continue;
                    }
                    for map in 0..3usize {
                        for seed in seed_start..seed_end {
                            let (frame, wing) =
                                formations[((seed - 1) % formations.len() as u64) as usize];
                            let design = |index| {
                                let mut parts = frame;
                                parts[slot] = index as u8;
                                Design {
                                    parts,
                                    ..Default::default()
                                }
                            };
                            for orient in 0..2u32 {
                                let (di, dj) = if orient == 0 {
                                    (design(i), design(j))
                                } else {
                                    (design(j), design(i))
                                };
                                let roster = if mode {
                                    let wing = Design {
                                        parts: wing,
                                        ..Default::default()
                                    };
                                    vec![di, wing.clone(), dj, wing.clone()]
                                } else {
                                    vec![di, dj]
                                };
                                let mut battle = Battle::new(map, roster, seed);
                                while battle.outcome.is_none() {
                                    battle.advance(None);
                                }
                                let (idx_i, idx_j, team_i) = if orient == 0 {
                                    (0, if mode { 2 } else { 1 }, 0)
                                } else {
                                    (if mode { 2 } else { 1 }, 0, 1)
                                };
                                let bot_i = &battle.bots[idx_i];
                                let bot_j = &battle.bots[idx_j];
                                let dmg_i = damage(bot_i);
                                let dmg_j = damage(bot_j);
                                aggs[i].record(
                                    bot_i,
                                    dmg_i,
                                    dmg_j,
                                    team_i,
                                    battle.outcome,
                                    battle.tick,
                                );
                                aggs[j].record(
                                    bot_j,
                                    dmg_j,
                                    dmg_i,
                                    1 - team_i,
                                    battle.outcome,
                                    battle.tick,
                                );
                                if battle.outcome == Some(Outcome::Winner(team_i)) {
                                    pair_wins[i][j] += 1;
                                } else if battle.outcome == Some(Outcome::Winner(1 - team_i)) {
                                    pair_wins[j][i] += 1;
                                }
                            }
                        }
                    }
                }
            }
            let rows: Vec<_> = (0..count)
                .map(|i| aggs[i].row(&ids[i], if mode { "2v2" } else { "1v1" }))
                .collect();
            println!(
                "{}",
                json!({
                    "slot": slot,
                    "formations": formations,
                    "mode": if mode {"2v2"} else {"1v1"},
                    "ids": ids,
                    "seedStart": seed_start,
                    "seeds": seeds,
                    "target": target,
                    "pairWins": pair_wins,
                    "rows": rows,
                })
            );
        }
    }
}

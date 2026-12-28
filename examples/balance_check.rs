//! Pairwise balance probe for the six arms (slot 3) and six techniques (slot 4).
//!
//! Each candidate is installed on the fixed frame [2,2,0,0,2] and paired
//! cyclically against every other candidate. Three maps, twelve seeds and
//! both spawn sides are simulated; in 2v2 both teams use the same wingman.
//! Win rates are aggregated over 360 games per candidate per mode.
//!
//! Env knobs: SLOT=3|4, MODE=0(1v1)|1(2v2), SEEDS (default 12),
//! TARGET=<index> restricts the run to pairs involving one candidate.
use mech_designer::{
    parts::Design,
    sim::{Battle, Bot, MAX_TICKS, Outcome},
};
use serde_json::json;

fn base() -> Design {
    Design {
        parts: [2, 2, 0, 0, 2],
        ..Default::default()
    }
}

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
            "winRate": (self.wins as f64 / g * 100.).round() as u32,
            "timeouts": self.timeouts,
            "avgTicks": (self.ticks as f64 / g).round() as u32,
            "avgDealt": (self.dealt / g).round() as u32,
            "avgTaken": (self.taken / g).round() as u32,
            "avgEndHp": (self.end_hp / g * 100.).round() as u32,
            "kills": self.kills, "supports": self.supports,
        })
    }
}

fn damage(b: &Bot, d: &Design) -> f32 {
    b.contribution * b.max as f32 / d.cost() as f32
}

fn main() {
    let slot_env = std::env::var("SLOT").ok();
    let mode_env = std::env::var("MODE").ok();
    let wing = base();
    for slot in [3usize, 4] {
        if slot_env.as_deref() == Some("3") && slot == 4 {
            continue;
        }
        if slot_env.as_deref() == Some("4") && slot == 3 {
            continue;
        }
        let designs: Vec<Design> = (0..6u8)
            .map(|k| {
                let mut d = base();
                d.parts[slot] = k;
                d
            })
            .collect();
        let ids: Vec<String> = designs.iter().map(|d| d.p(slot).id.to_string()).collect();
        for mode in [false, true] {
            if mode_env.as_deref() == Some("0") && mode {
                continue;
            }
            if mode_env.as_deref() == Some("1") && !mode {
                continue;
            }
            let mut aggs: Vec<Agg> = (0..6).map(|_| Agg::new()).collect();
            let mut pair_wins = [[0u32; 6]; 6];
            let target_env = std::env::var("TARGET").ok();
            let seeds = std::env::var("SEEDS")
                .ok()
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(12);
            for i in 0..6 {
                for j in (i + 1)..6 {
                    if let Some(t) = &target_env {
                        let t: usize = t.parse().unwrap();
                        if t != i && t != j {
                            continue;
                        }
                    }
                    for map in 0..3usize {
                        for seed in 0..seeds {
                            for orient in 0..2u32 {
                                let (di, dj) = if orient == 0 {
                                    (designs[i].clone(), designs[j].clone())
                                } else {
                                    (designs[j].clone(), designs[i].clone())
                                };
                                let roster = if mode {
                                    vec![di, wing.clone(), dj, wing.clone()]
                                } else {
                                    vec![di, dj]
                                };
                                let mut battle = Battle::new(map, roster, seed + 1);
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
                                let dmg_i = damage(bot_i, &designs[i]);
                                let dmg_j = damage(bot_j, &designs[j]);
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
                                } else if battle.outcome
                                    == Some(Outcome::Winner(1 - team_i))
                                {
                                    pair_wins[j][i] += 1;
                                }
                            }
                        }
                    }
                }
            }
            let rows: Vec<_> = (0..6)
                .map(|i| aggs[i].row(&ids[i], if mode { "2v2" } else { "1v1" }))
                .collect();
            println!(
                "{}",
                json!({
                    "slot": slot,
                    "mode": if mode {"2v2"} else {"1v1"},
                    "ids": ids,
                    "gamesPerCandidate": 3 * seeds * 2 * 5,
                    "pairWins": pair_wins,
                    "rows": rows,
                })
            );
        }
    }
}

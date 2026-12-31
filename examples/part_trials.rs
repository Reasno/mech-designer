//! Matched, side-swapped battles. Change a single candidate slot; in doubles
//! both teams use the same wingman. These are smoke trials, not win-rate estimates.
use mech_designer::{
    parts::{DB, Design},
    sim::{Battle, MAX_TICKS, Outcome},
};
use serde_json::json;
fn main() {
    let frame = Design {
        parts: [2, 2, 0, 0, 2],
        ..Default::default()
    };
    let opponents = [[0, 3, 1, 2, 1], [2, 2, 2, 3, 2], [5, 4, 3, 5, 4]];
    let mut rows = Vec::new();
    for slot in 0..5 {
        for k in 0..DB.slots[slot].len() as u8 {
            for duo in [false, true] {
                let mut d = frame.clone();
                d.parts[slot] = k;
                let (mut wins, mut losses, mut ties, mut timeout, mut contributing) =
                    (0, 0, 0, 0, 0);
                let mut shortest = u32::MAX;
                let mut longest = 0;
                for map in 0..3 {
                    for (seed, p) in opponents.into_iter().enumerate() {
                        for swap in [false, true] {
                            let rival = Design {
                                parts: p,
                                ..Default::default()
                            };
                            let (a, b) = if swap {
                                (rival, d.clone())
                            } else {
                                (d.clone(), rival)
                            };
                            let roster = if duo {
                                vec![a, frame.clone(), b, frame.clone()]
                            } else {
                                vec![a, b]
                            };
                            let team = usize::from(swap);
                            let mut battle = Battle::new(map, roster, seed as u64 + 1);
                            while battle.outcome.is_none() {
                                battle.advance(None);
                            }
                            let owner = &battle.bots[team * if duo { 2 } else { 1 }];
                            assert!(
                                owner.x.is_finite()
                                    && owner.z.is_finite()
                                    && owner.fuel.is_finite()
                            );
                            contributing += usize::from(owner.contribution > 0.);
                            match battle.outcome.unwrap() {
                                Outcome::Winner(t) if t == team => wins += 1,
                                Outcome::Winner(_) => losses += 1,
                                Outcome::Draw => ties += 1,
                            }
                            shortest = shortest.min(battle.tick);
                            longest = longest.max(battle.tick);
                            timeout += usize::from(battle.tick == MAX_TICKS);
                        }
                    }
                }
                rows.push(json!({"id":d.p(slot).id,"mode":if duo{"2v2"}else{"1v1"},"games":18,"wld":[wins,losses,ties],"timeouts":timeout,"withContribution":contributing,"minTicks":shortest,"maxTicks":longest}));
            }
        }
    }
    println!(
        "{}",
        json!({"games":rows.len()*18,"base":frame.parts,"maps":3,"opponents":opponents,"rows":rows})
    );
}

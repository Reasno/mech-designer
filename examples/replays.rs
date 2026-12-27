use mech_designer::{
    sim::{Battle, MAX_TICKS, Outcome},
};
use std::time::Instant;
#[path = "../tests/support/mod.rs"]
mod support;
fn main() {
    let samples: usize = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(3);
    let p = support::combat_builds();
    let mut rows = vec![];
    let now = Instant::now();
    for map in 0..3 {
        for duo in [false, true] {
            for a in 0..3 {
                for d in a + 1..3 {
                    let mut ww = [0usize; 3];
                    let mut duration = 0u64;
                    let mut timeouts = 0;
                    let mut cost = 0;
                    let mut effective = 0.;
                    for seed in 0..samples {
                        for swap in [false, true] {
                            let (l, r) = if swap { (d, a) } else { (a, d) };
                            let ro = if duo {
                                vec![p[l].clone(), p[1].clone(), p[r].clone(), p[1].clone()]
                            } else {
                                vec![p[l].clone(), p[r].clone()]
                            };
                            let mut b = Battle::new(map, ro, (seed + 1) as u64);
                            while b.outcome.is_none() {
                                b.advance(None)
                            }
                            let win = match b.outcome.unwrap() {
                                Outcome::Winner(t) => t ^ usize::from(swap),
                                _ => 2,
                            };
                            ww[win] += 1;
                            duration += b.tick as u64;
                            timeouts += usize::from(b.tick == MAX_TICKS);
                            cost += b.bots.iter().map(|u| u.spent).sum::<i32>();
                            effective += b.bots.iter().map(|x| x.contribution).sum::<f32>();
                        }
                    }
                    rows.push(serde_json::json!({"map":map,"mode":if duo{"2v2"}else{"1v1"},"a":p[a].name,"b":p[d].name,"wld":ww,"timeouts":timeouts,"seconds":duration as f64/(60*samples*2)as f64,"meanTeamLoss":cost as f64/(4*samples)as f64,"effective":effective/(samples*2)as f32}));
                }
            }
        }
    }
    println!(
        "{}",
        serde_json::json!({"pairs":samples,"games":36*samples,"wallSeconds":now.elapsed().as_secs_f64(),"rows":rows})
    );
}

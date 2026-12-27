//! Fixed-seed, side-swapped 1v1s. Count conversions, not repeated frames of one action.
use mech_designer::{
    parts::Design,
    sim::{Action, Battle, Outcome},
};
use serde_json::json;
fn main() {
    let mut rows = vec![];
    let shield = Design {
        parts: [4, 2, 0, 0, 4],
        ..Default::default()
    };
    for rival in [[0, 3, 1, 2, 1], [2, 2, 2, 3, 2], [5, 4, 3, 5, 4]] {
        let other = Design {
            parts: rival,
            ..Default::default()
        };
        let (mut w, mut l, mut draw, mut blocks, mut pushes, mut connects) = (0, 0, 0, 0, 0, 0);
        for map in 0..3 {
            for seed in 1..=12 {
                for i in 0..2 {
                    let j = 1 - i;
                    let mut roster = vec![other.clone(); 2];
                    roster[i] = shield.clone();
                    let mut b = Battle::new(map, roster, seed);
                    while b.outcome.is_none() {
                        let ready = b.bots[i].shield_counter_ready();
                        let act = b.bots[i].act;
                        b.advance(None);
                        blocks += (!ready && b.bots[i].shield_counter_ready()) as usize;
                        pushes += (act != Action::ShieldBash && b.bots[i].act == Action::ShieldBash)
                            as usize;
                        if b.bots[i].act == Action::ShieldBash
                            && b.bots[i].shield_age(b.tick) == mech_designer::sim::SHIELD_CONTACT
                            && b.fx.iter().any(|e| {
                                e.born == b.tick
                                    && e.pair == Some((i, j))
                                    && e.kind == mech_designer::sim::ImpactKind::Hit
                            })
                        {
                            connects += 1;
                        }
                    }
                    match b.outcome.unwrap() {
                        Outcome::Winner(t) if t == i => w += 1,
                        Outcome::Winner(_) => l += 1,
                        _ => draw += 1,
                    }
                }
            }
        }
        rows.push(json!({"opponent":rival,"wins":w,"losses":l,"draws":draw,
            "readyWindows":blocks,"shoves":pushes,"shoveContactTicksWithHit":connects}));
    }
    println!(
        "{}",
        json!({"games":216,"defender":shield.parts,"maps":3,"seeds":12,"swapped":true,"rows":rows})
    );
}

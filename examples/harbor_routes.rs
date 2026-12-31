//! Time to first regain sight of a stationary target behind the harbor boxes.
use mech_designer::{
    arena,
    parts::Design,
    sim::{Battle, Cmd},
};

fn main() {
    for start_z in [-3.0, 0.0, 3.0] {
        for goal_z in [-3.0, 3.0] {
            for side in [-1.0, 1.0] {
                let mut b = Battle::new(1, vec![Design::default(), Design::default()], 91);
                b.bots[0].x = 9.0 * side;
                b.bots[0].z = goal_z;
                b.bots[1].x = -9.0 * side;
                b.bots[1].z = start_z;
                assert!(!arena::clear(b.cover.layout(1), b.bots[1].pos(), b.bots[0].pos()));
                let sight = (1..=480).find(|_| {
                    b.advance(Some(Cmd::default()));
                    arena::clear(b.cover.layout(1), b.bots[1].pos(), b.bots[0].pos())
                });
                println!("{side} {start_z} {goal_z}: {}", sight.unwrap_or(0));
            }
        }
    }
}

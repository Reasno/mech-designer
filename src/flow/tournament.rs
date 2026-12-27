use crate::{parts::Design, sim::{Battle, Outcome}};

pub const ENTRANTS: usize = 8;

#[derive(Clone, Copy, Debug)]
pub struct Advancement {
    pub winner: usize,
    pub tiebreak: bool,
}

pub struct Tournament {
    pub entrants: [Design; ENTRANTS],
    pub results: [Option<Advancement>; ENTRANTS - 1],
    pub watch: bool,
}

impl Tournament {
    pub fn new(entrants: [Design; ENTRANTS], watch: bool) -> Self {
        Self { entrants, results: [None; ENTRANTS - 1], watch }
    }

    pub fn next(&self) -> Option<usize> {
        self.results.iter().position(Option::is_none)
    }

    pub fn pairing(&self, game: usize) -> Option<[usize; 2]> {
        match game {
            0..=3 => Some([game * 2, game * 2 + 1]),
            4..=6 => {
                let previous = (game - 4) * 2;
                Some([self.results[previous]?.winner, self.results[previous + 1]?.winner])
            }
            _ => None,
        }
    }

    pub fn round(game: usize) -> &'static str {
        match game {
            0..=3 => "八强赛",
            4..=5 => "半决赛",
            _ => "决赛",
        }
    }

    pub fn drives(&self, pair: [usize; 2]) -> bool {
        !self.watch && pair.contains(&0)
    }

    pub fn champion(&self) -> Option<usize> {
        self.results[6].map(|result| result.winner)
    }

    pub fn player_rank(&self) -> Option<char> {
        let champion = self.champion()?;
        if self.watch {
            return None;
        }
        Some(if champion == 0 {
            'S'
        } else if self.results[4].is_some_and(|r| r.winner == 0) {
            'A'
        } else if self.results[0].is_some_and(|r| r.winner == 0) {
            'B'
        } else {
            'C'
        })
    }

    pub fn record(&mut self, battle: &Battle, draw_lot: impl FnOnce() -> usize) {
        let game = self.next().expect("an unresolved tournament matchup");
        let pair = self.pairing(game).unwrap();
        let (side, tiebreak) = match battle.outcome.unwrap() {
            Outcome::Winner(side) => (side, false),
            Outcome::Draw => {
                // A tied match advances the side with more knockouts, then
                // the side with more remaining durability. Exact ties draw lots.
                let key = |side: usize| {
                    let bot = &battle.bots[side];
                    (bot.kills, bot.hp.max(0) as i64 * 1_000_000 / bot.max as i64)
                };
                let side = match key(0).cmp(&key(1)) {
                    std::cmp::Ordering::Greater => 0,
                    std::cmp::Ordering::Less => 1,
                    std::cmp::Ordering::Equal => draw_lot(),
                };
                (side, true)
            }
        };
        self.results[game] = Some(Advancement { winner: pair[side], tiebreak });
    }
}

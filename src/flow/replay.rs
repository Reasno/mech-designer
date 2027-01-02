use crate::sim::{Battle, Bot, Cast, Impact, Release, Shot, Supply, Trace};
use std::collections::VecDeque;

const HISTORY: usize = 29;
const SIDE_TICKS: f32 = 56.;
pub const REPLAY_TICKS: u32 = 120;

#[derive(Default)]
pub struct Replay {
    frames: VecDeque<ReplayFrame>,
}

#[derive(Default)]
pub struct ReplayFrame {
    pub cover: crate::arena::Cover,
    pub tick: u32,
    pub bots: Vec<Bot>,
    pub shots: Vec<Shot>,
    pub releases: Vec<Release>,
    pub traces: Vec<Trace>,
    pub fx: Vec<Impact>,
    pub casts: Vec<Cast>,
    pub supplies: Vec<Supply>,
}

impl ReplayFrame {
    pub fn position(&self, i: usize, fraction: f32) -> [f32; 3] {
        let bot = &self.bots[i];
        let p = [bot.x, bot.y, bot.z];
        std::array::from_fn(|k| bot.old[k] + (p[k] - bot.old[k]) * fraction)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Angle {
    Side,
    Close,
}

#[derive(Clone, Copy)]
pub struct Moment {
    pub angle: Angle,
    pub offset: f32,
}

impl Moment {
    pub fn at(t: f32) -> Self {
        if t < SIDE_TICKS {
            Self {
                angle: Angle::Side,
                offset: -27. + t * 32. / SIDE_TICKS,
            }
        } else {
            // Cut back to the approach from the other side, then let the
            // impact and mechanical collapse play at a slower rate.
            let t = t - SIDE_TICKS;
            let offset = if t < 27. {
                -9. + t / 3.
            } else {
                (t - 27.) * 0.38
            };
            Self {
                angle: Angle::Close,
                offset,
            }
        }
    }
}

impl Replay {
    pub(super) fn record(&mut self, b: &Battle) {
        let mut frame = if self.frames.back().is_some_and(|last| last.tick == b.tick) {
            self.frames.pop_back().unwrap()
        } else if self.frames.len() == HISTORY {
            self.frames.pop_front().unwrap()
        } else {
            ReplayFrame::default()
        };
        frame.tick = b.tick;
        frame.cover = b.cover;
        frame.bots.clone_from(&b.bots);
        frame.shots.clone_from(&b.shots);
        frame.releases.clone_from(&b.releases);
        frame.traces.clone_from(&b.traces);
        frame.fx.clone_from(&b.fx);
        frame.casts.clone_from(&b.casts);
        frame.supplies.clone_from(&b.supplies);
        self.frames.push_back(frame);
    }

    pub fn sample(&self, offset: f32) -> Option<(&ReplayFrame, f32)> {
        let mut n = self.frames.len().checked_sub(1)?;
        // Use the newer snapshot so Bot::old -> Bot::pos interpolation
        // follows the same motion as live gameplay.
        if offset < 0. {
            n = n.saturating_sub((-offset).floor() as usize);
        }
        let f = if offset >= 0. {
            1.
        } else {
            1. - (-offset).fract()
        };
        Some((&self.frames[n], f))
    }
}

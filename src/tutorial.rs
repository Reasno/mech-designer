use crate::{
    arena,
    sim::{Action, Battle, Cmd},
};

pub const MAP: usize = 0;
const BOOST_PRACTICE_TICKS: f32 = 12.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lesson {
    Move,
    Jump,
    Rise,
    Dash,
    Dive,
    Step,
    Boost,
    Main,
    Sub,
    Switch,
    Melee,
    Guard,
    Skill,
    Burst,
    Pause,
}

impl Lesson {
    pub const ALL: [Self; 15] = [
        Self::Move,
        Self::Jump,
        Self::Rise,
        Self::Dash,
        Self::Dive,
        Self::Step,
        Self::Boost,
        Self::Main,
        Self::Sub,
        Self::Switch,
        Self::Melee,
        Self::Guard,
        Self::Skill,
        Self::Burst,
        Self::Pause,
    ];
    pub fn number(self) -> usize {
        Self::ALL.iter().position(|&lesson| lesson == self).unwrap() + 1
    }
    pub fn prompt(self) -> (&'static str, &'static str) {
        match self {
            Self::Move => ("移动", "推左摇杆或按方向键，让机体走一段。"),
            Self::Jump => ("跳跃", "在地面点按 @b@，跳离地面。"),
            Self::Rise => ("喷射升空", "松开 @b@，再按住 @b@ 持续向上飞。"),
            Self::Dash => ("大跳近身", "快速点按两次 @b@，跳向锁定靶机。"),
            Self::Dive => ("空中俯冲", "按住 @b@ 升空，松开后在空中再点按 @b@。"),
            Self::Step => ("侧步", "落地后，按住方向，再点按 @l2@。"),
            Self::Boost => ("持续加速", "长按 @l2@ 加速，燃料会持续下降。"),
            Self::Main => ("主武装", "按 @a@，发射一次主武装。"),
            Self::Sub => ("副武装", "按 @r1@，等副武装出膛。"),
            Self::Switch => ("切换锁定", "按 @y@，将准星切到另一台靶机。"),
            Self::Melee => ("近战", "走近靶机，按住 @x@ 打出三段近战。"),
            Self::Guard => ("格挡", "按住 @l1@ 防御正面攻击。格挡耗燃料，松开才回充。"),
            Self::Skill => ("释放大招", "点按 @r2@，等大招释放。"),
            Self::Burst => ("觉醒", "按 @select@ 觉醒。轻型机提速，喷射更省燃料。"),
            Self::Pause => ("暂停和继续", "按 @start@ 暂停，再按 @start@ 继续。"),
        }
    }
    fn held(self, c: Cmd) -> bool {
        match self {
            Self::Jump | Self::Rise | Self::Dash | Self::Dive => c.rise || c.jump,
            Self::Boost => c.step || c.step_held,
            Self::Main => c.shoot,
            Self::Sub => c.sub,
            Self::Melee => c.melee,
            Self::Guard => c.guard,
            _ => false,
        }
    }
}

pub struct Tutorial {
    pub lesson: Lesson,
    released: bool,
    leap_tapped: bool,
    progress: f32,
    manual_pause: bool,
}

impl Default for Tutorial {
    fn default() -> Self {
        Self {
            lesson: Lesson::Move,
            released: true,
            leap_tapped: false,
            progress: 0.,
            manual_pause: false,
        }
    }
}

impl Tutorial {
    fn boost_ready_to_release(&self) -> bool {
        self.lesson == Lesson::Boost && self.progress >= BOOST_PRACTICE_TICKS
    }

    pub fn prompt(&self) -> (&'static str, &'static str) {
        let (title, prompt) = self.lesson.prompt();
        if self.boost_ready_to_release() {
            (title, "松开 @l2@，结束加速。")
        } else {
            (title, prompt)
        }
    }


    pub(crate) fn pause(&mut self) {
        self.manual_pause = self.lesson == Lesson::Pause;
    }

    pub(crate) fn resume(&mut self, start: bool) -> bool {
        std::mem::take(&mut self.manual_pause) && start
    }

    pub(crate) fn advance(&mut self, b: &mut Battle, input: Cmd) {
        let mut c = Cmd {
            x: input.x,
            z: input.z,
            ..Cmd::default()
        };
        self.released |= !self.lesson.held(input);
        if self.released {
            match self.lesson {
                Lesson::Jump => c.jump = input.jump,
                Lesson::Rise => {
                    c.jump = input.jump;
                    c.rise = input.rise;
                }
                Lesson::Dash => {
                    // Start a fresh double tap here, independent of the previous lesson.
                    c.jump = input.jump;
                    c.rise = input.rise;
                    c.leap = self.leap_tapped && input.leap;
                    self.leap_tapped |= input.jump;
                }
                Lesson::Dive => {
                    c.jump = input.jump;
                    c.rise = input.rise;
                    c.dive = input.dive;
                }
                Lesson::Step => c.step = input.step && c.x.hypot(c.z) > 0.05,
                Lesson::Boost => {
                    c.step = input.step;
                    c.step_held = input.step_held;
                }
                Lesson::Main => c.shoot = input.shoot,
                Lesson::Sub => c.sub = input.sub,
                Lesson::Switch => c.lock = input.lock,
                Lesson::Melee => c.melee = input.melee,
                Lesson::Guard => c.guard = input.guard,
                Lesson::Skill => { c.skill = input.skill; c.skill_held=input.skill_held; }
                Lesson::Burst => c.burst = input.burst,
                _ => {}
            }
        }
        let me = &b.bots[0];
        let (x, y, z, vy, fuel, target, aim) =
            (me.x, me.y, me.z, me.vy, me.fuel, me.target, me.aim_gen);
        let grounded = vy <= 0. && y <= arena::floor(b.cover.layout(b.map), x, z, y) + 0.025;
        b.advance(Some(c));
        let me = &b.bots[0];
        let moved = (me.x - x).hypot(me.z - z);
        let done = match self.lesson {
            Lesson::Move => {
                if c.x.hypot(c.z) > 0.05 {
                    self.progress += moved;
                }
                self.progress >= 0.65
            }
            Lesson::Jump => c.jump && grounded && me.y > y && me.vy > 0.,
            Lesson::Rise => {
                if c.rise && me.fuel < fuel && me.y > y {
                    self.progress += 1.;
                } else {
                    self.progress = 0.;
                }
                self.progress >= 27.
            }
            Lesson::Dash => me.act == Action::Leap,
            Lesson::Dive => me.diving(),
            Lesson::Step => me.aim_gen != aim && moved > 0.01,
            Lesson::Boost => {
                if self.progress >= BOOST_PRACTICE_TICKS {
                    !self.lesson.held(input) && me.act != Action::Step
                } else {
                    if c.step_held && me.act == Action::Step && me.aim_gen == aim && me.fuel < fuel {
                        self.progress += 1.;
                    } else {
                        self.progress = 0.;
                    }
                    false
                }
            }
            Lesson::Main | Lesson::Sub => b
                .releases
                .iter()
                .any(|e| e.owner == 0 && e.born == b.tick && e.alt == (self.lesson == Lesson::Sub)),
            Lesson::Switch => me.target != target,
            Lesson::Melee => me.act == Action::Melee && me.melee_step == 2 && me.confirmed,
            Lesson::Guard => {
                self.progress = if me.guard { self.progress + 1. } else { 0. };
                self.progress >= 15.
            }
            Lesson::Skill => b.casts.iter().any(|c| c.owner == 0 && c.complete()),
            Lesson::Burst => c.burst && me.burst > 0.,
            Lesson::Pause => false,
        };
        if done {
            self.lesson = Lesson::ALL[self.lesson.number()];
            self.released = !self.lesson.held(input);
            self.leap_tapped = false;
            self.progress = 0.;
            if self.lesson == Lesson::Burst {
                b.bots[0].meter = 100.;
            }
        }
    }
}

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
    pub const ALL: [Self; 14] = [
        Self::Move,
        Self::Jump,
        Self::Rise,
        Self::Dash,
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
            Self::Jump => ("跳跃", "在地面点按 B，跳离地面。"),
            Self::Rise => ("喷射升空", "松开 B，再按住 B 持续向上飞。"),
            Self::Dash => ("喷射冲刺", "快速点按两次 B，向前冲刺。"),
            Self::Step => ("侧步", "冲刺结束后，按住方向，再点按 L2。"),
            Self::Boost => ("持续加速", "长按 L2 加速，燃料会持续下降。"),
            Self::Main => ("主武装", "按 A，发射一次主武装。"),
            Self::Sub => ("副武装", "按 R1，等副武装出膛。"),
            Self::Switch => ("切换锁定", "按 Y，将准星切到另一台靶机。"),
            Self::Melee => ("近战", "走近靶机，按住 X 打出三段近战。"),
            Self::Guard => ("格挡", "按住 L1 防御正面攻击。格挡耗燃料，松开才回充。"),
            Self::Skill => ("释放大招", "点按 R2，等大招释放。"),
            Self::Burst => ("觉醒", "按 SELECT 觉醒。轻型机提速，喷射更省燃料。"),
            Self::Pause => ("暂停和继续", "按 START 暂停，再按 START 继续。"),
        }
    }
    pub fn keyboard(self) -> &'static str {
        match self {
            Self::Move => "WASD / 方向键",
            Self::Jump | Self::Rise | Self::Dash => "J",
            Self::Step => "Z + 方向",
            Self::Boost => "长按 Z",
            Self::Main => "空格",
            Self::Sub => "E",
            Self::Switch => "U",
            Self::Melee => "I",
            Self::Guard => "Q",
            Self::Skill => "C",
            Self::Burst => "O",
            Self::Pause => "P",
        }
    }
    fn held(self, c: Cmd) -> bool {
        match self {
            Self::Jump | Self::Rise | Self::Dash => c.rise || c.jump,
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
    dash_tapped: bool,
    progress: f32,
    manual_pause: bool,
}

impl Default for Tutorial {
    fn default() -> Self {
        Self {
            lesson: Lesson::Move,
            released: true,
            dash_tapped: false,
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
            (title, "松开 L2，结束加速。")
        } else {
            (title, prompt)
        }
    }

    pub fn keyboard(&self) -> &'static str {
        if self.boost_ready_to_release() {
            "松开 Z"
        } else {
            self.lesson.keyboard()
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
                    c.dash = self.dash_tapped && input.dash;
                    self.dash_tapped |= input.jump;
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
        let grounded = vy <= 0. && y <= arena::floor(b.map, x, z, y) + 0.025;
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
            Lesson::Dash => c.dash && me.act == Action::Dash && moved > 0.01,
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
            self.dash_tapped = false;
            self.progress = 0.;
            if self.lesson == Lesson::Burst {
                b.bots[0].meter = 100.;
            }
        }
    }
}

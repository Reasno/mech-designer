use crate::{
    garage::Garage,
    ime::{Ime, ImeAction},
    parts::{DB, Design, LIVERIES, Rng},
    sim::{Battle, Cmd, Impact, ImpactKind, Outcome, score},
    tutorial::{self, Tutorial},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Desk,
    Parts,
    Paint,
    Name,
    Library,
    Codex,
    Brief,
    Fight,
    Finish,
    Pause,
    TrainingComplete,
    Results,
    ConfirmRematch,
    Confirm,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchMode {
    Tutorial,
    Training,
    Duel,
    Duo,
    Spectate,
}
impl MatchMode {
    const ALL: [Self; 5] = [
        Self::Tutorial,
        Self::Training,
        Self::Duel,
        Self::Duo,
        Self::Spectate,
    ];
}
pub const NAME_LIMIT: usize = 12;
/// Y button fills the tag with two of these original auspicious characters.
pub const RANDOM_CHARS: &[char] = &[
    '纸', '燕', '铜', '尺', '方', '堡', '星', '轨', '青', '鸟', '月', '光', '雪', '松', '影', '翼',
    '海', '岚', '晨', '雨',
];
/// On-screen QWERTY keyboard: four ten-key rows and a five-key bottom row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KbKey {
    Char(&'static str),
    Mode,
    Space,
    Back,
    Random,
    Save,
}
pub const KB_COLS: usize = 10;
pub const KB_BOTTOM_START: usize = 40;
pub const KB_LEN: usize = 45;
pub const KB_ROWS: &[&[KbKey]] = &[
    &[
        KbKey::Char("1"), KbKey::Char("2"), KbKey::Char("3"), KbKey::Char("4"), KbKey::Char("5"),
        KbKey::Char("6"), KbKey::Char("7"), KbKey::Char("8"), KbKey::Char("9"), KbKey::Char("0"),
    ],
    &[
        KbKey::Char("q"), KbKey::Char("w"), KbKey::Char("e"), KbKey::Char("r"), KbKey::Char("t"),
        KbKey::Char("y"), KbKey::Char("u"), KbKey::Char("i"), KbKey::Char("o"), KbKey::Char("p"),
    ],
    &[
        KbKey::Char("a"), KbKey::Char("s"), KbKey::Char("d"), KbKey::Char("f"), KbKey::Char("g"),
        KbKey::Char("h"), KbKey::Char("j"), KbKey::Char("k"), KbKey::Char("l"), KbKey::Char("@"),
    ],
    &[
        KbKey::Char("z"), KbKey::Char("x"), KbKey::Char("c"), KbKey::Char("v"), KbKey::Char("b"),
        KbKey::Char("n"), KbKey::Char("m"), KbKey::Char("."), KbKey::Char("-"), KbKey::Char("_"),
    ],
];
pub const KB_BOTTOM: &[KbKey] = &[
    KbKey::Mode,
    KbKey::Space,
    KbKey::Back,
    KbKey::Random,
    KbKey::Save,
];
pub fn kb_key(index: usize) -> KbKey {
    if index < KB_BOTTOM_START {
        KB_ROWS[index / KB_COLS][index % KB_COLS]
    } else {
        KB_BOTTOM[index - KB_BOTTOM_START]
    }
}
fn move_kb(index: usize, dx: i32, dy: i32) -> usize {
    if dy == 0 {
        return (index as i32 + dx).rem_euclid(KB_LEN as i32) as usize;
    }
    let (row, col) = if index < KB_BOTTOM_START {
        (index / KB_COLS as usize, index % KB_COLS)
    } else {
        (4, index - KB_BOTTOM_START)
    };
    let target = row as i32 + dy;
    if target < 0 {
        return (row * KB_COLS + col) as usize;
    }
    if target == 4 {
        if col > 4 {
            return index; // the bottom row has only five keys
        }
        return KB_BOTTOM_START + col;
    }
    if target > 4 {
        return KB_BOTTOM_START + col.min(4);
    }
    let c = col.min(9);
    target as usize * KB_COLS + c
}
#[derive(Default, Clone, Copy)]
pub struct Key {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub a: bool,
    pub b: bool,
    pub x: bool,
    pub y: bool,
    pub l: bool,
    pub r: bool,
    pub l2: bool,
    pub r2: bool,
    pub start: bool,
    pub select: bool,
}
pub struct Game {
    pub page: Page,
    pub row: usize,
    pub slot: usize,
    pub candidate: usize,
    pub designer: Design,
    pub edit: Option<u32>,
    pub garage: Garage,
    pub rng: Rng,
    pub lineup: [Design; 4],
    pub choice: [usize; 4],
    pub mode: MatchMode,
    pub map: usize,
    pub battle: Option<Battle>,
    pub focus: usize,
    pub finish: Option<Finish>,
    pub tutorial: Option<Tutorial>,
    pub dirty: bool,
    pub message: String,
    pub typed: String,
    pub ime: Ime,
    pub kb: usize,
    pub code_list: Vec<usize>,
    pub cursor: usize,
    pub picked: usize,
    pub origin: Page,
    pub pending: u8,
    pub exit: bool,
    pub turn: f32,
    pub event: u8,
    pub view: f32,
    pub pitch: f32,
    camera_hold: f32,
    pub paint: usize,
    pub reward: Option<u8>,
}

pub const FINISH_TICKS: u32 = 126;
pub const IMPACT_SHOT_TICKS: u32 = 24;

pub struct Finish {
    pub ticks: u32,
    pub hero: usize,
    pub impact: Option<Impact>,
}

impl Finish {
    fn new(b: &Battle, focus: usize) -> Self {
        let winner = match b.outcome {
            Some(Outcome::Winner(team)) => Some(team),
            _ => None,
        };
        let impact = b.fx.iter().rev().find(|e| {
            e.kind == ImpactKind::Break && e.born == b.tick
                && e.pair.is_some_and(|(_, victim)| winner != Some(b.bots[victim].team))
        }).copied();
        let alive = |i: usize| b.bots[i].alive() && winner.is_none_or(|t| b.bots[i].team == t);
        let hero = impact.and_then(|e| e.pair).map(|(attacker, _)| attacker).filter(|&i| alive(i))
            .or_else(|| (0..b.bots.len()).filter(|&i| alive(i))
                .max_by(|&a, &c| b.bots[a].contribution.total_cmp(&b.bots[c].contribution)))
            .or_else(|| impact.and_then(|e| e.pair).map(|(_, victim)| victim))
            .unwrap_or(focus);
        Self { ticks: 0, hero, impact }
    }
}
impl Game {
    pub fn new(garage: Garage, seed: u64) -> Self {
        let p = &DB.presets;
        Self {
            page: Page::Desk,
            row: 0,
            slot: 0,
            candidate: 0,
            designer: p[0].clone(),
            edit: None,
            garage,
            rng: Rng(seed),
            lineup: [p[0].clone(), p[2].clone(), p[1].clone(), p[0].clone()],
            choice: [0, 3, 2, 1],
            mode: MatchMode::Duel,
            map: 0,
            battle: None,
            focus: 0,
            finish: None,
            tutorial: None,
            dirty: false,
            message: String::new(),
            typed: String::new(),
            ime: Ime::gizlet_zh(),
            kb: 0,
            code_list: vec![],
            cursor: 0,
            picked: 0,
            origin: Page::Desk,
            pending: 0,
            exit: false,
            turn: 0.,
            event: 0,
            view: 0.,
            pitch: 0.,
            camera_hold: 0.,
            paint: 0,
            reward: None,
        }
    }
    pub fn go(&mut self, p: Page) {
        if p != Page::Finish {
            self.finish = None;
        }
        self.page = p;
        self.row = 0;
        self.message.clear();
        self.event = 1
    }
    pub fn name(&mut self, from: Page) {
        self.typed = self.designer.name.clone();
        self.ime = Ime::gizlet_zh();
        self.kb = 0;
        self.origin = from;
        self.cursor = 0;
        self.go(Page::Name)
    }

    /// Activates one on-screen keyboard key on the Name page.
    fn press_kb(&mut self, key: KbKey) {
        match key {
            KbKey::Char(s) => {
                if let Some(c) = s.chars().next() {
                    self.ime.input(&mut self.typed, NAME_LIMIT, c);
                }
            }
            KbKey::Space => {
                self.ime.input(&mut self.typed, NAME_LIMIT, ' ');
            }
            KbKey::Back => {
                self.ime.backspace(&mut self.typed);
            }
            KbKey::Mode => {
                self.ime.control(ImeAction::CycleLanguage);
            }
            KbKey::Random => {
                self.ime.cancel();
                let mut name = String::new();
                for _ in 0..2 {
                    let i = (self.rng.next() as usize) % RANDOM_CHARS.len();
                    name.push(RANDOM_CHARS[i]);
                }
                self.typed = name;
            }
            KbKey::Save => self.save_name(),
        }
    }

    fn save_name(&mut self) {
        if self.typed.trim().is_empty() {
            self.message = "请先输入名字".into();
        } else {
            self.designer.name = self.typed.trim().into();
            self.ime.cancel();
            self.store(self.edit)
        }
    }
    fn store(&mut self, id: Option<u32>) {
        match self.garage.store(self.designer.clone(), id) {
            Ok(id) => {
                self.edit = Some(id);
                self.dirty = true;
                self.go(Page::Desk);
                self.message = "设计已保存".into()
            }
            Err(e) => {
                if self.garage.entries.len() >= 24 {
                    self.pending = 2;
                    self.go(Page::Library)
                }
                self.message = e.to_string()
            }
        }
    }
    pub fn book(&mut self) {
        self.code_list = self.garage.catalog();
        self.go(Page::Codex)
    }
    pub fn active_slots(&self) -> Vec<usize> {
        match self.mode {
            MatchMode::Tutorial => vec![],
            MatchMode::Training => vec![0, 2, 3],
            MatchMode::Duel => vec![0, 2],
            MatchMode::Duo | MatchMode::Spectate => vec![0, 1, 2, 3],
        }
    }
    /// Row zero leaves the results visible without an action selected.
    pub fn result_choice(&self) -> Option<usize> {
        self.row.checked_sub(1)
    }
    /// Spectator results only offer rematch, lineup and desk; piloted matches add hangar rows.
    pub fn result_count(&self) -> usize {
        if self.mode == MatchMode::Spectate {
            3
        } else {
            3 + self.active_slots().len()
        }
    }
    pub fn source_name(&self, i: usize) -> String {
        let n = self.choice[i];
        if n == 0 {
            "工作台".into()
        } else if n <= 3 {
            "样机".into()
        } else if n < 4 + self.garage.entries.len() {
            "机库".into()
        } else {
            "随机".into()
        }
    }
    fn pick(&mut self, i: usize, n: usize) {
        let end = 4 + self.garage.entries.len();
        self.choice[i] = n;
        self.lineup[i] = match n {
            0 => self.designer.clone(),
            1..=3 => DB.presets[n - 1].clone(),
            x if x < end => self.garage.entries[x - 4].design.clone(),
            _ => self.rng.random(),
        };
    }
    fn reset_camera(&mut self) {
        self.view = 0.;
        self.pitch = 0.;
        self.camera_hold = 0.;
    }
    pub fn update_camera(&mut self, (x, y): (f32, f32), dt: f32) {
        let active = |v: f32| if v.abs() > 0.08 { v } else { 0. };
        let (x, y) = (active(x), active(y));
        if x != 0. || y != 0. {
            self.view = (self.view - x * dt * 1.5).clamp(-1.2, 1.2);
            self.pitch = (self.pitch - y * dt).clamp(-0.65, 1.2);
            self.camera_hold = 0.25;
            return;
        }
        let recenter_time = (dt - self.camera_hold).max(0.);
        self.camera_hold = (self.camera_hold - dt).max(0.);
        if recenter_time > 0. && (self.view != 0. || self.pitch != 0.) {
            // The scene points at the current target when these offsets are zero.
            let decay = (-7.5 * recenter_time).exp();
            let recenter = |angle: f32| {
                let next = angle * decay;
                if next.abs() < 0.004 { 0. } else { next }
            };
            self.view = recenter(self.view);
            self.pitch = recenter(self.pitch);
        }
    }
    fn drill(&mut self){
        self.tutorial = None;
        let mut own=self.designer.clone();own.parts[self.slot]=self.candidate as u8;
        let mut b=Battle::new(self.map,vec![own,DB.presets[1].clone()],73);
        b.drill=true;
        for (i,bot) in b.bots.iter_mut().enumerate(){
            bot.x=0.;bot.z=if i==0{-2.0}else if self.slot==3{4.8}else if self.candidate==0{1.1}else{3.4};
            bot.old=[bot.x,bot.y,bot.z];
        }
        if self.slot==4 && self.candidate==5{b.bots[0].fuel=20.;}
        self.battle = Some(b);
        self.reset_camera();
        self.go(Page::Fight);
    }
    pub fn start(&mut self) {
        if self.mode == MatchMode::Tutorial {
            let roster = std::array::from_fn(|i| DB.presets[i].clone());
            self.battle = Some(Battle::training(tutorial::MAP, roster, 73));
            self.tutorial = Some(Tutorial::default());
            self.reward = None;
            self.reset_camera();
            self.go(Page::Fight);
            return;
        }
        if self.mode == MatchMode::Training {
            let slots = self.active_slots();
            let r: Vec<_> = slots.iter().map(|i| self.lineup[*i].clone()).collect();
            for d in &r {
                self.garage.discover(d)
            }
            self.dirty = true;
            let roster = [r[0].clone(), r[1].clone(), r[2].clone()];
            self.battle = Some(Battle::training(
                self.map,
                roster,
                self.rng.next() as u64,
            ));
            self.tutorial = None;
            self.reward = None;
            self.reset_camera();
            self.go(Page::Fight);
            return;
        }
        self.tutorial = None;
        let slots = self.active_slots();
        let r: Vec<_> = slots.iter().map(|i| self.lineup[*i].clone()).collect();
        for d in &r {
            self.garage.discover(d)
        }
        self.dirty = true;
        let mut battle = Battle::new(self.map, r, self.rng.next() as u64);
        battle.spectate = self.mode == MatchMode::Spectate;
        self.battle = Some(battle);
        self.focus = 0;
        self.reward = None;
        self.go(Page::Fight);
        self.reset_camera();
    }
    pub fn simulate(&mut self, c: Cmd) {
        if self.page == Page::Finish {
            let shot = self.finish.as_mut().expect("finish shot");
            shot.ticks += 1;
            if shot.ticks >= FINISH_TICKS {
                self.go(Page::Results);
            }
            return;
        }
        if self.page == Page::Fight {
            let b = self.battle.as_mut().unwrap();
            if let Some(tutorial) = &mut self.tutorial {
                tutorial.advance(b, c);
                self.event = self.event.max(b.cue);
                return;
            }
            b.advance(Some(c));
            if self.mode == MatchMode::Spectate {
                let f = self.focus.min(b.bots.len() - 1);
                if !b.bots[f].alive() {
                    if let Some(j) = b.bots.iter().position(|u| u.alive()) {
                        self.focus = j;
                    }
                }
            }
            self.event = self.event.max(b.cue);
            if let Some(outcome) = b.outcome {
                if b.drill {self.drill();return;}
                let m = &b.bots[0];
                let grade = score(
                    outcome,
                    0,
                    m.contribution,
                    m.supports,
                    m.spent,
                    b.bots.len() == 4,
                );
                // 涂装奖励只在 1v1 与 2v2 的 S 级结算发放。
                let ranked = matches!(self.mode, MatchMode::Duel | MatchMode::Duo);
                if ranked && grade.rank == 'S' {
                    self.reward = self.garage.grant_random(&mut self.rng);
                    self.dirty = true;
                } else {
                    self.reward = None;
                }
                if ranked || self.mode == MatchMode::Spectate {
                    self.finish = Some(Finish::new(b, self.focus));
                    let cue = self.event;
                    self.go(Page::Finish);
                    self.event = cue;
                } else {
                    self.go(Page::Results);
                }
            }
        }
    }
    /// Automation-only: jump straight to a spectator result without a reward.
    pub fn debug_spectate_results(&mut self) {
        self.mode = MatchMode::Spectate;
        self.start();
        if let Some(b) = self.battle.as_mut() {
            b.outcome = Some(Outcome::Winner(0));
            b.bots[0].kills = 2;
            b.bots[2].kills = 1;
        }
        self.reward = None;
        self.go(Page::Results);
    }
    /// Automation-only: jump straight to an S-rank result with a random livery reward.
    pub fn debug_s_results(&mut self) {
        self.mode = MatchMode::Duo;
        self.start();
        if let Some(b) = self.battle.as_mut() {
            b.outcome = Some(Outcome::Winner(0));
            let m = &mut b.bots[0];
            m.contribution = 750.;
            m.supports = 2;
            m.spent = 1500;
        }
        self.reward = self.garage.grant_random(&mut self.rng);
        self.dirty = true;
        self.go(Page::Results);
    }
    pub fn preview(&self) -> Design {
        match self.page {
            Page::Parts => {
                let mut d = self.designer.clone();
                d.parts[self.slot] = self.candidate as u8;
                d
            }
            Page::Paint => {
                let mut d = self.designer.clone();
                if self.garage.owns(self.paint as u8) {
                    d.livery = self.paint as u8;
                }
                d
            }
            Page::Library => self
                .garage
                .entries
                .get(self.row)
                .map(|e| e.design.clone())
                .unwrap_or_else(|| self.designer.clone()),
            Page::Codex => self
                .code_list
                .get(self.row)
                .map(|&n| Design::from_code(n))
                .unwrap_or_else(|| self.designer.clone()),
            _ => self.designer.clone(),
        }
    }
    pub fn input(&mut self, k: Key) {
        let v = i32::from(k.down) - i32::from(k.up);
        let h = i32::from(k.right) - i32::from(k.left);
        let mv = |x: usize, add: i32, n: usize| {
            if n == 0 {
                0
            } else {
                (x as i32 + add).rem_euclid(n as i32) as usize
            }
        };
        match self.page {
            Page::Desk => {
                self.row = mv(self.row, v, 10);
                if h > 0 && self.row < 6 {
                    self.row = 6 + self.row.min(3);
                } else if h < 0 && self.row >= 6 {
                    self.row -= 6;
                }
                if k.l || k.r {
                    self.turn += (i32::from(k.r) - i32::from(k.l)) as f32 * 0.35
                }
                if k.start {
                    if self.mode == MatchMode::Tutorial {
                        self.mode = MatchMode::Duel;
                    }
                    self.pick(0, 0);
                    self.start()
                } else if k.a {
                    match self.row {
                        0..=4 => {
                            self.slot = self.row;
                            self.candidate = self.designer.parts[self.slot] as usize;
                            self.go(Page::Parts)
                        }
                        5 => {
                            self.paint = self.designer.livery as usize;
                            self.go(Page::Paint)
                        }
                        6 => self.name(Page::Desk),
                        7 => {
                            self.pending = 0;
                            self.go(Page::Library)
                        }
                        8 => self.book(),
                        _ => {
                            self.pick(0, 0);
                            self.go(Page::Brief)
                        }
                    }
                } else if k.y {
                    self.designer = self.rng.random();
                    self.edit = None
                } else if k.select {
                    self.pick(0, 0);
                    self.go(Page::Brief)
                }
            }
            Page::Parts => {
                self.candidate = mv(self.candidate, v + h, 6);
                if self.slot != 4 {
                    self.turn += (i32::from(k.r) - i32::from(k.l)) as f32 * 0.35;
                }
                if k.y && matches!(self.slot,3|4) {self.drill()}
                else if k.a {
                    self.designer.parts[self.slot] = self.candidate as u8;
                    self.go(Page::Desk);
                    self.row = self.slot
                } else if k.b {
                    self.go(Page::Desk);
                    self.row = self.slot
                }
            }
            Page::Paint => {
                self.paint = mv(self.paint, v + h, LIVERIES.len());
                self.turn += (i32::from(k.r) - i32::from(k.l)) as f32 * 0.35;
                if v != 0 || h != 0 {
                    self.message.clear();
                }
                if k.a {
                    let id = self.paint as u8;
                    if self.garage.owns(id) {
                        self.designer.livery = id;
                        self.go(Page::Desk);
                        self.row = 5;
                    } else {
                        self.message = "未解锁：在对战中取得 S 级评价可随机获得涂装".into();
                    }
                } else if k.b {
                    self.go(Page::Desk);
                    self.row = 5;
                }
            }
            Page::Name => {
                self.kb = move_kb(self.kb, h, v);
                if k.select {
                    self.ime.control(ImeAction::CycleLanguage);
                }
                if self.ime.composing() {
                    if k.l2 {
                        self.ime.control(ImeAction::PreviousPage);
                    } else if k.r2 {
                        self.ime.control(ImeAction::NextPage);
                    } else if k.l {
                        self.ime.control(ImeAction::PreviousCandidate);
                    } else if k.r {
                        self.ime.control(ImeAction::NextCandidate);
                    }
                }
                if k.x {
                    self.ime.control(ImeAction::Cancel);
                } else if k.y {
                    self.press_kb(KbKey::Random);
                } else if k.a {
                    self.press_kb(kb_key(self.kb));
                } else if k.start {
                    self.save_name();
                } else if k.b {
                    self.ime.cancel();
                    self.go(Page::Desk)
                }
            }
            Page::Library => {
                let n = self.garage.entries.len();
                if k.l || k.r {
                    self.turn += (i32::from(k.r) - i32::from(k.l)) as f32 * 0.35;
                }
                self.row = mv(self.row, v, n);
                if k.b {
                    self.pending = 0;
                    self.go(Page::Desk)
                } else if n > 0 {
                    let e = self.garage.entries[self.row].clone();
                    if k.a {
                        if self.pending == 2 {
                            self.picked = self.row;
                            self.go(Page::Confirm)
                        } else {
                            self.edit = Some(e.id);
                            self.designer = e.design;
                            self.go(Page::Desk)
                        }
                    } else if k.x && self.pending == 0 {
                        self.picked = self.row;
                        self.pending = 1;
                        self.go(Page::Confirm)
                    } else if k.y && self.pending == 0 {
                        self.edit = None;
                        self.designer = e.design;
                        self.name(Page::Library)
                    }
                }
            }
            Page::Confirm => {
                if k.a {
                    if self.pending == 1 {
                        let e = self.garage.entries.remove(self.picked);
                        if self.edit == Some(e.id) {
                            self.edit = None
                        }
                        self.dirty = true;
                        self.go(Page::Library)
                    } else {
                        let id = self.garage.entries[self.picked].id;
                        self.store(Some(id))
                    }
                    self.pending = 0
                } else if k.b {
                    self.go(Page::Library)
                }
            }
            Page::Codex => {
                self.row = mv(self.row, v, self.code_list.len());
                if k.b {
                    self.go(Page::Desk)
                } else if k.a && !self.code_list.is_empty() {
                    self.designer = self.preview();
                    self.edit = None;
                    self.name(Page::Codex)
                } else if k.l || k.r {
                    self.turn += (i32::from(k.r) - i32::from(k.l)) as f32 * 0.35
                }
            }
            Page::Brief => {
                let slots = self.active_slots();
                let end = if self.mode == MatchMode::Tutorial {
                    1
                } else {
                    2 + slots.len()
                };
                self.row = mv(self.row, v, end + 1);
                if k.b {
                    self.go(Page::Desk)
                } else if k.start || (k.a && self.row == end) {
                    self.start()
                } else if h != 0 || k.a || k.y {
                    let step = if h == 0 { 1 } else { h };
                    if self.row == 0 {
                        self.mode = MatchMode::ALL[mv(self.mode as usize, step, MatchMode::ALL.len())]
                    } else if self.row == 1 {
                        self.map = mv(self.map, step, 3)
                    } else if self.row < end {
                        let i = slots[self.row - 2];
                        let max = 5 + self.garage.entries.len();
                        let next = if k.y {
                            max - 1
                        } else {
                            mv(self.choice[i], step, max)
                        };
                        self.pick(i, next)
                    }
                }
            }
            Page::Fight => {
                let cycle = i32::from(k.r || k.y) - i32::from(k.l);
                if self.mode == MatchMode::Spectate && cycle != 0 {
                    if let Some(b) = &self.battle {
                        let mut next = self.focus;
                        for _ in 0..b.bots.len() {
                            next = mv(next, cycle, b.bots.len());
                            if b.bots[next].alive() {
                                self.focus = next;
                                self.view = 0.;
                                self.pitch = 0.;
                                self.camera_hold = 0.;
                                break;
                            }
                        }
                    }
                }
                if k.start {
                    if self.battle.as_ref().is_some_and(|b| b.drill) {
                        self.battle = None;
                        self.go(Page::Parts)
                    } else {
                        if let Some(tutorial) = &mut self.tutorial {
                            tutorial.pause();
                        }
                        self.go(Page::Pause)
                    }
                }
            }
            Page::Finish => {}
            Page::Pause => {
                self.row = mv(self.row, v, 3);
                if k.b || k.start || (k.a && self.row == 0) {
                    let complete = self.tutorial.as_mut().is_some_and(|t| t.resume(k.start));
                    self.go(if complete {
                        Page::TrainingComplete
                    } else {
                        Page::Fight
                    })
                } else if k.a && self.row == 1 {
                    let next = if self.tutorial.take().is_some()
                        || self.mode == MatchMode::Spectate
                    {
                        Page::Brief
                    } else if self.battle.as_ref().is_some_and(|b| b.drill) {
                        Page::Parts
                    } else {
                        Page::Desk
                    };
                    self.go(next);
                    self.battle = None
                } else if k.a {
                    self.exit = true
                }
            }
            Page::TrainingComplete => {
                if k.y {
                    self.start()
                } else if k.a || k.b || k.start {
                    self.tutorial = None;
                    self.battle = None;
                    self.go(Page::Brief)
                }
            }
            Page::Results => {
                if v != 0 {
                    let n = self.result_count();
                    self.row = 1 + self.result_choice().map_or_else(
                        || if v > 0 { 0 } else { n - 1 },
                        |row| mv(row, v, n),
                    );
                } else if k.start {
                    match self.result_choice() {
                        Some(0) => self.go(Page::ConfirmRematch),
                        Some(1) => self.go(Page::Brief),
                        _ => self.go(Page::Desk),
                    }
                } else if k.a {
                    if let Some(row) = self.result_choice().filter(|&row| row >= 3) {
                        let i = self.active_slots()[row - 3];
                        self.designer = self.lineup[i].clone();
                        self.edit = None;
                        self.name(Page::Results)
                    }
                }
            }
            Page::ConfirmRematch => {
                if k.b {
                    self.go(Page::Results)
                } else if v != 0 {
                    self.row = mv(self.row, v, 2);
                } else if k.start {
                    if self.row == 1 {
                        self.start()
                    } else {
                        self.go(Page::Results)
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod name_tests {
    use super::*;
    use crate::ime::Mode;

    fn tap(g: &mut Game, kb: usize) {
        g.kb = kb;
        g.input(Key {
            a: true,
            ..Default::default()
        });
    }

    #[test]
    fn pinyin_name_commits_and_saves() {
        let mut g = Game::new(Default::default(), 1);
        g.name(Page::Desk);
        g.typed.clear();
        assert_eq!(g.ime.mode(), Mode::Latin);
        tap(&mut g, KB_BOTTOM_START); // Mode -> 拼音
        assert_eq!(g.ime.mode(), Mode::Pinyin);
        // n i h a o
        for idx in [35usize, 17, 25, 20, 18] {
            tap(&mut g, idx);
        }
        assert!(g.ime.composing());
        assert_eq!(g.ime.reading(), "nihao");
        tap(&mut g, KB_BOTTOM_START + 1); // 空格上屏
        assert!(!g.ime.composing());
        assert!(g.typed.contains("你好"));
        g.input(Key {
            start: true,
            ..Default::default()
        });
        assert_eq!(g.page, Page::Desk);
        assert_eq!(g.designer.name, g.typed.trim());
    }

    #[test]
    fn mode_order_is_tutorial_training_duel_duo_spectate() {
        assert_eq!(
            MatchMode::ALL,
            [
                MatchMode::Tutorial,
                MatchMode::Training,
                MatchMode::Duel,
                MatchMode::Duo,
                MatchMode::Spectate
            ]
        );
    }

    #[test]
    fn training_start_deploys_the_designer_and_two_stationary_targets() {
        let mut g = Game::new(Garage::default(), 1);
        g.mode = MatchMode::Training;
        g.start();
        assert_eq!(g.page, Page::Fight);
        let b = g.battle.as_ref().unwrap();
        assert_eq!(b.bots.len(), 3);
        assert!(b.training);
        assert!(g.tutorial.is_none());
        assert_eq!((b.bots[0].team, b.bots[1].team, b.bots[2].team), (0, 1, 1));
    }

    #[test]
    fn spectator_deploys_four_ai_and_ignores_player_input() {
        let mut g = Game::new(Garage::default(), 1);
        g.mode = MatchMode::Spectate;
        g.start();
        assert_eq!(g.page, Page::Fight);
        let b = g.battle.as_ref().unwrap();
        assert_eq!(b.bots.len(), 4);
        assert!(!b.training);
        assert_eq!(g.focus, 0);
        // Every slot, including the former player slot, is driven by AI.
        let start = (b.bots[0].x, b.bots[0].z);
        for _ in 0..120 {
            g.simulate(Cmd::default());
        }
        assert!(g.battle.as_ref().unwrap().outcome.is_none());
        let b = g.battle.as_ref().unwrap();
        assert!((b.bots[0].x - start.0).hypot(b.bots[0].z - start.1) > 1.);
        assert!(g.reward.is_none());
    }

    #[test]
    fn spectator_result_never_grants_livery_even_at_s_rank() {
        let mut g = Game::new(Garage::default(), 1);
        g.mode = MatchMode::Spectate;
        g.start();
        let b = g.battle.as_mut().unwrap();
        b.outcome = Some(Outcome::Winner(0));
        b.bots[0].contribution = 750.;
        b.bots[0].supports = 2;
        b.bots[0].spent = 1500;
        g.simulate(Cmd::default());
        assert_eq!(g.page, Page::Finish);
        for _ in 0..FINISH_TICKS {
            g.simulate(Cmd::default());
        }
        assert_eq!(g.page, Page::Results);
        assert!(g.reward.is_none());
        assert!(g.garage.unlocked.is_empty());
    }

    #[test]
    fn name_limit_backspace_and_cancel() {
        let mut g = Game::new(Default::default(), 1);
        g.name(Page::Desk);
        g.typed.clear();
        tap(&mut g, KB_BOTTOM_START); // 拼音
        for idx in [35usize, 17, 25, 20, 18] {
            tap(&mut g, idx); // nihao
        }
        tap(&mut g, KB_BOTTOM_START + 1); // 空格上屏
        assert_eq!(g.typed.chars().count(), 2);
        assert!(!g.ime.composing());
        // Backspace removes the last committed character once no reading is open.
        tap(&mut g, KB_BOTTOM_START + 2);
        assert_eq!(g.typed.chars().count(), 1);
        // X cancels an active composition without touching committed text.
        tap(&mut g, 35);
        let before = g.typed.clone();
        g.input(Key {
            x: true,
            ..Default::default()
        });
        assert!(!g.ime.composing());
        assert_eq!(g.typed, before);
        // Latin mode caps the name at NAME_LIMIT characters.
        tap(&mut g, KB_BOTTOM_START); // 切回 ABC
        assert_eq!(g.ime.mode(), Mode::Latin);
        for _ in 0..20 {
            tap(&mut g, 10); // q
        }
        assert_eq!(g.typed.chars().count(), NAME_LIMIT);
    }
}

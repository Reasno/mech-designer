use super::*;
use mech_designer::{flow::tournament::Tournament, sim::{Battle, Outcome}};

pub(crate) const LAST_STANDING_COLORS: [u32; 4] = [0x8de3cd, 0xffaa88, 0xd8b4fc, 0xf4d387];

impl Ui {
    pub(super) fn numbered_mech_label(&self, seed: usize, name: &str) -> String {
        let mut label = format!("{:02}  {}", seed + 1, name);
        let font = self.font_for(&format!("{label}…"), 0);
        let fits = |text: &str| {
            let c = CString::new(text).unwrap();
            let size = unsafe { r::MeasureTextEx(font, c.as_ptr(), font.baseSize as f32, 0.) };
            size.x <= 125. * self.s
        };
        if !fits(&label) {
            while label.pop().is_some() {
                let short = format!("{label}…");
                if fits(&short) {
                    return short;
                }
            }
        }
        label
    }

    pub(super) fn competition_setup(&self, g: &Game) {
        let tutorial = g.mode == MatchMode::Tutorial;
        let cup = g.mode == MatchMode::Tournament;
        let last_standing = g.mode == MatchMode::LastStanding;
        let map = if tutorial { tutorial::MAP } else { g.map };
        self.band("对战准备", "桌面竞技联赛");
        self.rect(0, 56, 640, 388, INK);
        self.blit(self.posters, [0., map as f32 * 110., 704., 110.], [0., 56., 640., 84.], 0xffffff);
        self.rect(20, 96, 228, 36, DEEP);
        self.rect(20, 96, 4, 36, 0xc59562);
        self.txt(32, 100, g.mode.title(), 3, INK);

        let driver = if g.watch { "旁观 · AI 驾驶" } else if cup || last_standing { "玩家驾驶 · 01 号" } else { "玩家驾驶" };
        for (i, (label, value)) in [("赛制", g.mode.title()), ("场地", arena::NAMES[map]), ("参与方式", driver)]
            .into_iter().take(g.lineup_row()).enumerate() {
            let x = 20 + i as i32 * 202;
            let selected = g.row == i;
            self.rect(x, 147, 196, 56, if selected { MINT } else { HAZE });
            if selected { self.rect(x, 147, 3, 56, 0xc59562); }
            self.txt(x + 11, 149, label, 0, if selected { 0xc3e3d7 } else { DIM });
            self.txt(x + 11, 174, value, 1, if selected { INK } else { PAPER });
        }
        let slots = g.active_slots();
        let first = g.lineup_row();
        for (n, i) in slots.iter().copied().enumerate() {
            let x = 20 + (n / 4) as i32 * 307;
            let y = 213 + (n % 4) as i32 * 47;
            let selected = g.row == n + first;
            let d = &g.lineup[i];
            let label = if cup || last_standing {
                if !g.watch && i == 0 { "01  玩家驾驶".into() } else { format!("{:02}", i + 1) }
            } else if g.watch && g.mode.configurable_driver() {
                ["青方甲", "青方乙", "赤方甲", "赤方乙"][i].into()
            } else {
                ["玩家驾驶", "僚机", "对手一", "对手二"][i].into()
            };
            if selected {
                self.rect(x, y, 293, 46, MINT);
                self.rect(x, y, 3, 46, 0xc59562);
            } else {
                self.rect(x, y + 45, 293, 1, RULE);
            }
            let role = if last_standing { format!("{}   {}", label, g.source_name(i)) }
                else { format!("{}   {}   {}", label, g.source_name(i), d.cost()) };
            self.txt(x + 10, y, &role, 0,
                if selected { 0xc3e3d7 } else { DIM });
            self.txt(x + 10, y + 21, &d.name, 1, if selected { INK } else { PAPER });
        }
        if !cup {
            let info: &[&str] = match g.mode {
                MatchMode::Tutorial => &["驾驶教学机", "按屏幕提示练习操作", "两台靶机静止，无限时"],
                MatchMode::Training => &["两台靶机不会还手", "不限时，无对战结算"],
                MatchMode::LastStanding => &[
                    "四台机甲，各自为战",
                    "击坠即淘汰，最后幸存者获胜",
                    "180 秒后全员耐久逐步下降",
                ],
                _ if g.watch => &["全部机体由 AI 驾驶", "L1 / R1 切换观战机体", "右摇杆转动镜头"],
                _ => &["每队战力 6,000", "每场限时 180 秒"],
            };
            for (n, line) in info.iter().enumerate() {
                self.txt(336, 222 + n as i32 * 35, line, 1, DIM);
            }
            if last_standing && !g.watch {
                self.txt(336, 327, "S 级：获胜且至少击坠一台", 1, BRASS);
            }
        }
        let action = match g.mode {
            MatchMode::Tutorial => "开始教学",
            MatchMode::Training => "开始训练",
            MatchMode::Tournament => "生成对阵 · 三轮单败",
            _ if g.watch => "开始观战",
            _ => "出击",
        };
        self.line(20, 403, 600, action, g.row == first + slots.len(), 33);
        self.foot(if tutorial { "上下左右 选择    A/右摇杆 切换    L1/R1 赛制    START 开始    B 返回" }
            else { "上下左右 选择    A/右摇杆 切换    L1/R1 赛制    Y 抽取    START 开始    B 返回" });
    }

    pub(super) fn last_standing_results(&self, g: &Game, b: &Battle) {
        let winner = match b.outcome.unwrap() {
            Outcome::Winner(id) => Some(id),
            Outcome::Draw => None,
        };
        self.band("大逃杀结算", if b.spectate { "旁观" } else { "玩家驾驶" });
        self.rect(0, 56, 258, 388, INK);
        self.rect(14, 70, 229, 115, DEEP);
        if let Some(id) = winner {
            let tint = LAST_STANDING_COLORS[id];
            self.txt(28, 81, &format!("{:02}  最后幸存", id + 1), 2, tint);
            self.txt(28, 122, &b.bots[id].d.name, 1, INK);
        } else {
            self.txt(28, 81, "无人幸存", 2, 0xffcb90);
            self.txt(28, 122, "同归于尽 · 平局", 1, INK);
        }
        if let Some(rank) = b.last_standing_rank() {
            self.rect(14, 197, 229, 112, HAZE);
            self.txt(26, 203, &format!("本场评级  {rank}"), 2, PAPER);
            if let Some(id) = g.reward {
                self.swatch(id as usize, 26, 244, 49, 49);
                self.txt(84, 243, "涂装已解锁", 0, BRASS);
                self.txt(84, 270, &LIVERIES[id as usize].name, 1, PAPER);
            } else if rank == 'S' {
                self.txt(26, 253, "全部涂装已收集", 0, DIM);
            } else {
                self.txt(26, 245, "S 级条件", 0, BRASS);
                self.txt(26, 272, "获胜且至少击坠一台", 0, DIM);
            }
        }
        self.rect(265, 221, 364, 218, INK);
        self.txt(278, 229, "参赛机甲", 2, PAPER);
        for (i, bot) in b.bots.iter().enumerate() {
            let y = 273 + i as i32 * 38;
            self.rect(277, y, 340, 32, if winner == Some(i) { DEEP } else { HAZE });
            self.rect(277, y, 3, 32, if winner == Some(i) { LAST_STANDING_COLORS[i] } else { RULE });
            self.txt(286, y + 4, &format!("{:02}  {}", i + 1, bot.d.name), 0,
                if winner == Some(i) { INK } else { PAPER });
            self.txt(511, y + 4, if bot.alive() { "获胜" } else { "淘汰" }, 0,
                if winner == Some(i) { LAST_STANDING_COLORS[i] } else { DIM });
            self.txt(555, y + 4, &format!("击坠 {}", bot.kills), 0,
                if winner == Some(i) { INK } else { DIM });
        }
        self.result_menu(g.row);
    }

    pub(super) fn result_menu(&self, row: usize) {
        for (i, name) in ["同阵容再战", "调整阵容", "返回工作台"].into_iter().enumerate() {
            self.line(10, 323 + i as i32 * 38, 237, name, row == i, 33);
        }
        self.foot("上下 选择   A 确认   B 返回工作台");
    }

    pub(super) fn competition_bracket(&self, g: &Game) {
        let cup = g.tournament.as_ref().unwrap();
        let game = cup.next();
        let pair = game.and_then(|n| cup.pairing(n));
        let drives = pair.is_some_and(|p| cup.drives(p));
        self.band("锦标赛对阵", if cup.watch { "全程旁观" } else { "玩家驾驶 · 01 号" });
        self.rect(0, 56, 640, 388, INK);
        let center = |col: usize, row: usize| 114 + ((2 * row + 1) * (1 << col) - 1) as i32 * 17;
        let node = |col: usize, row: usize| -> Option<usize> {
            if col == 0 { Some(row) }
            else { cup.results[[0, 0, 4, 6][col] + row].map(|result| result.winner) }
        };
        let x = |col: usize| 16 + col as i32 * 155;
        for col in 0..4 {
            self.txt(x(col), 68, ["八强赛", "半决赛", "决赛", "冠军"][col], 2, BRASS);
            for row in 0..(8 >> col) {
                let y = center(col, row);
                if col < 3 {
                    let mid = center(col + 1, row / 2);
                    self.rect(x(col) + 137, y, 9, 1, RULE);
                    self.rect(x(col) + 145, y.min(mid), 1, (mid - y).abs() + 1, RULE);
                    self.rect(x(col) + 145, mid, 10, 1, RULE);
                }
                let active_game = game.is_some_and(|n| n == [0, 4, 6, 7][col] + row / 2 && col < 3);
                let seed = node(col, row);
                let won = col == 3 && seed.is_some();
                self.rect(x(col), y - 13, 137, 27, if active_game || won { MINT } else { HAZE });
                if let Some(i) = seed {
                    let label = self.numbered_mech_label(i, &cup.entrants[i].name);
                    self.txt(x(col) + 6, y - 10, &label, 0,
                        if active_game || won { INK } else { PAPER });
                } else {
                    self.txt(x(col) + 7, y - 10, "待定", 0, DIM);
                }
            }
        }
        self.rect(16, 373, 608, 62, DEEP);
        if let (Some(n), Some(p)) = (game, pair) {
            let context = if drives { "玩家驾驶" } else { "AI 对战" };
            self.txt(28, 378, &format!("{}   {:02}/07   {}", Tournament::round(n), n + 1, context), 0, 0xc3e3d7);
            self.txt(28, 405, &format!("{}  VS  {}", cup.entrants[p[0]].name, cup.entrants[p[1]].name), 1, INK);
            let tie = cup.results.iter().flatten().last().is_some_and(|r| r.tiebreak);
            if tie { self.txt(485, 378, "上场平局判定", 0, 0xe4b47d); }
            else if drives { self.txt(465, 378, "夺冠可获 S 级", 0, 0xe4b47d); }
        } else if let Some(i) = cup.champion() {
            self.txt(28, 378, "锦标赛冠军", 0, 0xe4b47d);
            self.txt(28, 402, &format!("{:02}  {}", i + 1, cup.entrants[i].name), 2, INK);
            if let Some(rank) = cup.player_rank() {
                self.rect(334, 383, 1, 43, 0x547775);
                if let Some(id) = g.reward {
                    self.swatch(id as usize, 347, 382, 44, 44);
                    self.txt(401, 376, &format!("评级 {rank} · 涂装已解锁"), 0, 0xe4b47d);
                    self.txt(401, 403, &LIVERIES[id as usize].name, 1, INK);
                } else {
                    self.txt(347, 376, &format!("玩家评级  {rank}"), 0, 0xe4b47d);
                    self.txt(347, 403, match rank {
                        'S' => "全部涂装已收集",
                        'A' => "晋级决赛",
                        'B' => "晋级半决赛",
                        _ => "八强赛淘汰",
                    }, 1, INK);
                }
            }
        }
        self.foot(if game.is_none() { "A  返回对战准备" }
            else if drives { "A / START  驾驶出战      B  退出锦标赛" }
            else { "A / START  观战      X  快速结算      B  退出锦标赛" });
    }
}

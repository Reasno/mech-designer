use super::*;
use mech_designer::{flow::tournament::Tournament, sim::{Battle, Outcome}};

pub(crate) const LAST_STANDING_COLORS: [u32; 4] = [0x8de3cd, 0xffaa88, 0xd8b4fc, 0xf4d387];

impl Ui {
    pub(super) fn numbered_mech_label(&self, seed: usize, name: &str) -> String {
        self.fit_label(&format!("{:02}  {}", seed + 1, name), 125., 0)
    }

    fn fit_label(&self, text: &str, width: f32, k: usize) -> String {
        let mut label = text.to_owned();
        let font = self.font_for(&format!("{label}…"), k);
        let fits = |text: &str| {
            let c = CString::new(text).unwrap();
            let size = unsafe { r::MeasureTextEx(font, c.as_ptr(), font.baseSize as f32, 0.) };
            size.x <= width * self.s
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
        let slots = g.active_slots();
        let first = g.lineup_row();
        let end = first + slots.len();
        let map = if g.mode == MatchMode::Tutorial { tutorial::MAP } else { g.map };
        let watching = g.mode.configurable_driver() && g.watch;
        let numbered = matches!(g.mode, MatchMode::LastStanding | MatchMode::Tournament);
        let driver = if watching { "AI 观战" } else if numbered { "驾驶 01 号" } else { "玩家驾驶" };
        let action = match g.mode {
            MatchMode::Tutorial => "开始教学",
            MatchMode::Training => "开始训练",
            MatchMode::Tournament => "生成对阵",
            _ if watching => "开始观战",
            _ => "出击",
        };

        self.band("对战准备", "@l1@ / @r1@   切换赛制");
        self.rect(0, 56, 640, 388, INK);
        self.txt(18, 67, "出战配置", 2, PAPER);
        let top = (g.row + 1).saturating_sub(7).min(end.saturating_sub(7));
        if end > 7 {
            self.txt(270, 70, &format!("{:02}–{:02} / {:02}", top + 1, top + 7, end), 0, DIM);
        }
        for row in top..end.min(top + 7) {
            let y = 104 + (row - top) as i32 * 40;
            let selected = row == g.row;
            let (label, value) = match row {
                0 => ("赛制".into(), g.mode.title()),
                1 => ("场地".into(), arena::NAMES[map]),
                2 if first == 3 => ("驾驶".into(), driver),
                _ => {
                    let i = slots[row - first];
                    let role = if numbered { format!("{:02} 号", i + 1) }
                        else if watching { ["青方甲", "青方乙", "赤方甲", "赤方乙"][i].into() }
                        else { ["本机", "僚机", "对手一", "对手二"][i].into() };
                    (role, g.lineup[i].name.as_str())
                }
            };
            if selected {
                self.rect(14, y, 359, 38, MINT);
                self.rect(14, y, 4, 38, 0xc59562);
                self.txt(112, y + 5, "<", 2, INK);
                self.txt(351, y + 5, ">", 2, INK);
            } else { self.rect(20, y + 38, 348, 1, RULE); }
            self.txt(24, y + 7, &label, 0, if selected { INK } else { DIM });
            let short = self.fit_label(value, 213., 1);
            self.txt(132, y + 5, &short, 1, if selected { INK } else { PAPER });
        }

        self.rect(386, 68, 236, 316, HAZE);
        self.blit(self.posters, [155., map as f32 * 110., 394., 110.], [386., 68., 236., 66.], 0xffffff);
        self.rect(386, 134, 236, 36, DEEP);
        self.txt(398, 139, arena::NAMES[map], 1, INK);
        let slot = g.row.checked_sub(first).and_then(|n| slots.get(n)).copied();
        if let Some(i) = slot {
            self.txt(398, 184, "出战机体", 0, BRASS);
            for (n, line) in g.lineup[i].name.chars().collect::<Vec<_>>().chunks(9).enumerate() {
                self.txt(398, 216 + n as i32 * 28, &line.iter().collect::<String>(), 2, PAPER);
            }
            self.txt(398, 288, &format!("来源   {}", g.source_name(i)), 0, DIM);
            self.txt(398, 319, &format!("成本   {}", g.lineup[i].cost()), 0, DIM);
            self.txt(398, 352, "@y@   随机机体", 0, BRASS);
        } else {
            self.txt(398, 184, g.mode.title(), 2, PAPER);
            let rules: &[&str] = match g.mode {
                MatchMode::Tutorial => &["按提示练习驾驶", "两台静止靶机", "不限时"],
                MatchMode::Training => &["两台靶机不会还手", "不限时，无对战结算"],
                MatchMode::Tournament => &["八台机甲参赛", "三轮单败淘汰", "驾驶夺冠可获 S 级"],
                MatchMode::LastStanding => &["四机各自为战", "最后幸存者获胜", "180 秒后持续损失耐久", "S 级：获胜且有击坠"],
                _ if watching => &["全部机体由 AI 驾驶", "@l1@ / @r1@ 切换机体", "右摇杆转动镜头"],
                _ => &["每队战力 6,000", "每场限时 180 秒"],
            };
            for (n, line) in rules.iter().enumerate() {
                self.txt(398, 227 + n as i32 * 32, line, 0, DIM);
            }
        }
        let selected = g.row == end;
        self.rect(14, 396, 608, 39, if selected { MINT } else { DEEP });
        if selected { self.rect(14, 396, 4, 39, 0xc59562); }
        self.txt(27, 401, action, 2, INK);
        self.txt(478, 403, if selected { "@a@   确认开始" } else { "@start@   开始" }, 0, INK);
        self.foot(if selected { "@up@/@down@  选择       @a@  确认       @b@  返回" }
            else { "@up@/@down@  选择       @left@/@right@  调整       @b@  返回" });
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
        self.foot("@up@/@down@ 选择   @a@ 确认   @b@ 返回工作台");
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
        self.foot(if game.is_none() { "@a@  返回对战准备" }
            else if drives { "@a@ / @start@  驾驶出战      @b@  退出锦标赛" }
            else { "@a@ / @start@  观战      @x@  快速结算      @b@  退出锦标赛" });
    }
}

use super::*;
use mech_designer::sim::{Action, Battle, SUPPLY_FEEDBACK_TICKS, SUPPLY_INTERVAL, SupplyKind};
const JADE: u32 = 0x8de3cd;
const PEACH: u32 = 0xffaa88;
const COPPER: u32 = 0xe4b47d;
impl Ui {
    fn supply_hud(&self, b: &Battle, focus: usize) {
        if !b.has_supplies() { return; }
        let me = &b.bots[focus];
        let pickup = b.bots.iter().enumerate().filter_map(|(i, bot)| {
            bot.supply_pickup.filter(|p| b.tick - p.born < SUPPLY_FEEDBACK_TICKS).map(|p| (i, p))
        }).max_by_key(|(i, p)| (p.born, *i == focus));
        let (label, hue) = if let Some((i, event)) = pickup {
            let who = if i == focus { "" } else if b.bots[i].team == me.team { "友机 " } else { "敌机 " };
            let label = match event.kind {
                SupplyKind::Awakening => format!("{who}觉醒进度 +{}%", event.amount),
                SupplyKind::Repair => format!("{who}耐久修复 +{}", event.amount),
            };
            (label, event.kind.color())
        } else if !b.supplies.is_empty() {
            let falling = b.supplies.iter().filter(|s| !s.landed(b.tick)).count();
            if falling > 0 {
                (format!("空投下降中  {falling} 箱"), 0xf1c46b)
            } else {
                (format!("补给可拾取  {} 箱", b.supplies.len()), JADE)
            }
        } else {
            let next = ((SUPPLY_INTERVAL - b.tick % SUPPLY_INTERVAL) + 59) / 60;
            if next > 8 { return; }
            (format!("下次空投  {next:02}s"), PAPER)
        };
        self.rect(214, 436, 212, 24, DEEP);
        self.rect(214, 436, 3, 24, hue);
        self.centered(320, 437, &label, 0, hue);
    }

    pub(super) fn blit(&self, t: r::Texture2D, src: [f32; 4], dst: [f32; 4], tint: u32) {
        unsafe {
            r::DrawTexturePro(
                t,
                r::Rectangle {
                    x: src[0],
                    y: src[1],
                    width: src[2],
                    height: src[3],
                },
                r::Rectangle {
                    x: self.ox + dst[0] * self.s,
                    y: self.oy + dst[1] * self.s,
                    width: dst[2] * self.s,
                    height: dst[3] * self.s,
                },
                r::Vector2 { x: 0., y: 0. },
                0.,
                color(tint),
            )
        }
    }
    pub(super) fn mark(&self, k: usize, x: i32, y: i32, size: i32, tint: u32) {
        self.blit(
            self.marks,
            [(k * 128) as f32, 0., 128., 128.],
            [x as f32, y as f32, size as f32, size as f32],
            tint,
        )
    }
    fn ticks(&self, x: i32, y: i32, w: i32, h: i32, n: i32, f: f32, lit: u32, empty: u32) {
        let filled = (w as f32 * f.clamp(0., 1.)).round() as i32;
        for k in 0..n {
            let left = k * w / n;
            let width = ((k + 1) * w / n - left - 2).max(1);
            self.rect(x + left, y, width, h, empty);
            let used = (filled - left).clamp(0, width);
            if used > 0 {
                self.rect(x + left, y, used, h, lit);
            }
        }
    }
    fn last_standing_hud(&self, b: &mech_designer::sim::Battle, focus: usize) {
        for (i, bot) in b.bots.iter().enumerate() {
            let x = 6 + i as i32 * 159;
            let tint = if bot.alive() { LAST_STANDING_COLORS[i] } else { 0x9caaa3 };
            let status = if !bot.alive() { "淘汰" }
                else if i == focus { if b.watching() { "观战中" } else { "驾驶中" } }
                else if i == b.bots[focus].target { "锁定" }
                else { "存活" };
            self.rect(x, 6, 151, 64, if i == focus { 0x305959 } else { DEEP });
            self.rect(x, 6, 151, 2, tint);
            self.txt(x + 8, 12, &self.numbered_mech_label(i, &bot.d.name), 0, tint);
            self.txt(x + 8, 32, status, 0, INK);
            self.ticks(x + 8, 57, 135, 5, 10, bot.hp.max(0) as f32 / bot.max as f32, tint, 0x4a6058);
        }
        let survivors = b.bots.iter().filter(|bot| bot.alive()).count();
        let overtime = b.tick >= mech_designer::sim::LAST_STANDING_OVERTIME;
        self.rect(208, 74, 224, 25, DEEP);
        let title = if overtime { format!("耐久衰减   幸存 {survivors} / 4") }
            else { format!("幸存  {survivors} / 4") };
        self.centered(320, 76, &title, 0, if overtime { COPPER } else { INK });
    }
    pub(super) fn combat_hud(&self, g: &Game) {
        let b = g.battle.as_ref().unwrap();
        let spectator = b.watching();
        let focus = g.focus.min(b.bots.len() - 1);
        let me = &b.bots[focus];
        let lesson = g.tutorial.is_some();
        let practice = b.drill || lesson || b.is_training();
        for q in [
            [6., 6., 628., 52.],
            [7., 359., 251., 117.],
            [395., 376., 240., 100.],
        ] {
            if b.last_standing && q[0] == 6. {
                continue;
            }
            let dst = if q[0] == 7. {
                [7., 359., 178., 117.]
            } else {
                q
            };
            self.blit(self.instruments, q.map(|v| v * 2.), dst, 0xffffff);
        }
        if b.last_standing {
            self.last_standing_hud(b, focus);
        } else {
            let score = if practice {
                [me.hp.max(0), b.bots[me.target].hp.max(0)]
            } else {
                b.bank
            };
            self.txt(50, 17, if spectator { "青队" } else { "我方" }, 0, JADE);
            self.txt(104, 12, &score[0].to_string(), 4, INK);
            self.txt(452, 12, &score[1].to_string(), 4, INK);
            self.txt(
                553,
                17,
                if practice { "靶机" } else if spectator { "赤队" } else { "对手" },
                0,
                PEACH,
            );
            self.ticks(
                21,
                44,
                177,
                4,
                12,
                score[0] as f32 / if practice { me.max as f32 } else { 6000. },
                JADE,
                0x4a6058,
            );
            self.ticks(
                442,
                44,
                177,
                4,
                12,
                score[1] as f32 / if practice { b.bots[me.target].max as f32 } else { 6000. },
                PEACH,
                0x4a6058,
            );
            let sec = 180 - b.tick.min(10800) / 60;
            self.centered(
                320,
                12,
                &if lesson {
                    "教学".into()
                } else if b.drill {
                    "实战预览".into()
                } else if b.is_training() {
                    "训练".into()
                } else if spectator {
                    format!("观战 {:02}:{:02}", sec / 60, sec % 60)
                } else {
                    format!("{:02}:{:02}", sec / 60, sec % 60)
                },
                4,
                if !practice && sec <= 30 { BRASS } else { PAPER },
            );
            if let Some(game) = g.tournament.as_ref().and_then(|cup| cup.next()) {
                self.rect(250, 62, 140, 27, DEEP);
                self.centered(320, 65, mech_designer::flow::tournament::Tournament::round(game), 0, INK);
            }
            if b.drill {
                self.centered(320, 37, "@start@ 退出预览", 0, PAPER);
            } else if !lesson {
                for (x, bot) in [(6, me), (390, &b.bots[me.target])] {
                    self.rect(x, 62, 244, 27, DEEP);
                    self.centered(x + 122, 65, &bot.d.name, 0, if bot.team == 0 { JADE } else { PEACH });
                }
            }
        }
        let target = &b.bots[me.target];
        self.supply_hud(b, focus);
        let height_effect = ((mech_designer::sim::height_firepower(me.y - target.y) - 1.) * 100.).round() as i32;
        if let Some(label) = target.recovery_label() {
            self.rect(475, 91, 144, 22, DEEP);
            self.centered(547, 92, label, 0, PEACH);
        } else if height_effect != 0 && target.alive() && me.alive() {
            let label = if height_effect > 0 { "高位火力" } else { "仰射火力" };
            self.rect(475, 91, 144, 22, DEEP);
            self.centered(547, 92, &format!("{label} {height_effect:+}%"), 0, if height_effect > 0 { JADE } else { PEACH });
        }
        let hp = me.hp.max(0) as f32 / me.max as f32;
        self.txt(15, 375, "耐久", 0, INK);
        self.txt(61, 370, &format!("{} / {}", me.hp.max(0), me.max), 3, INK);
        self.ticks(
            21,
            398,
            150,
            5,
            10,
            hp,
            if hp <= 0.25 { PEACH } else { JADE },
            0x4c615b,
        );
        self.txt(15, 407, "喷射", 0, INK);
        self.ticks(
            51,
            415,
            38,
            7,
            5,
            me.fuel / me.d.p(2).n("tank"),
            JADE,
            0x53685f,
        );
        let burst_active = me.alive() && me.burst > 0.;
        let burst_col = crate::combat_fx::awakening::hue(me.d.burst_kind());
        self.txt(96, 407, "觉醒", 0, if burst_active { burst_col } else { INK });
        self.ticks(
            132,
            415,
            40,
            7,
            5,
            if burst_active {
                me.burst / mech_designer::sim::BURST_DURATION
            } else {
                me.meter / 100.
            },
            burst_col,
            0x53685f,
        );
        let left = (b.bank[0] - me.d.cost()).max(0);
        let control_root = me.root > 0.;
        let control_slow = !control_root && me.slow > 0.;
        let control_label = if control_root {
            format!("定身 {:.1}s", me.root)
        } else if control_slow {
            format!("减速 {:.1}s", me.slow)
        } else {
            String::new()
        };
        let status = if me.recovery.is_some() {
            "击飞保护".to_string()
        } else if let Some(label) = me.recovery_label() {
            label.to_string()
        } else if me.shield>0. {
            format!("护盾 {:.1}s",me.shield_t)
        } else if me.breach>0. {
            format!("破甲 {:.1}s",me.breach)
        } else if me.rally>0. {
            format!("增伤 {:.1}s",me.rally)
        } else if me.act == Action::GuardBreak && me.alive() {
            "防御崩溃".to_string()
        } else if me.shoulder_charging() || me.shoulder_striking() {
            "铁肩撞击".to_string()
        } else if me.grapple_owner().is_some() {
            "钩索牵引".to_string()
        } else if me.shield_counter_ready() {
            "盾反就绪".to_string()
        } else if control_root {
            control_label.clone()
        } else if control_slow {
            control_label.clone()
        } else if me.parry_window() {
            "弹反窗口".to_string()
        } else if me.act==Action::ShieldBash {
            "盾压反推".to_string()
        } else if me.counter > 0. && me.alive() {
            "反击就绪".to_string()
        } else if me.overdrive > 0. {
            format!("冷却 25%  {:.1}s", me.overdrive)
        } else if burst_active {
            format!("{}觉醒  {:.1}s", me.d.burst_kind().name(), me.burst)
        } else if !me.alive() {
            "机体复活中".to_string()
        } else if b.shield_drill {
            "@l1@ 挡住蓄发".to_string()
        } else if b.drill {
            String::new()
        } else if me.hot {
            "喷射过热".to_string()
        } else if me.meter >= 100. {
            format!("@select@  {}觉醒就绪", me.d.burst_kind().name())
        } else if spectator {
            "@l1@ / @r1@ 切换机体".to_string()
        } else if b.last_standing {
            "击坠即淘汰".to_string()
        } else if practice {
            "@start@ 暂停".to_string()
        } else if left == 0 {
            "下次击坠：败北".to_string()
        } else if left < me.d.cost() {
            "下次击坠：超支".to_string()
        } else {
            "下次满耐久复活".to_string()
        };
        if control_root || control_slow {
            let (total, remain, col) = if control_root {
                (me.root_total, me.root, 0xffc857)
            } else {
                (me.slow_total, me.slow, 0x62d8ff)
            };
            let frac = if total > 0. {
                (remain / total).clamp(0., 1.)
            } else {
                1.
            };
            self.rect(17, 424, 155, 7, 0x22332f);
            self.rect(17, 424, (155. * frac).round() as i32, 7, col);
        }
        self.txt(
            20,
            447,
            &status,
            0,
            if control_root {
                0xffc857
            } else if control_slow {
                0x62d8ff
            } else if (!b.last_standing && !practice && !spectator && left == 0) || me.hot {
                PEACH
            } else if me.counter > 0. {
                COPPER
            } else if burst_active {
                burst_col
            } else {
                0xc5d6c7
            },
        );
        self.rect(17, 434, 155, 2, 0x47615a);
        if b.bots.len() == 4 {
            if let Some((_, a)) = b
                .bots
                .iter()
                .enumerate()
                .find(|(j, u)| *j != focus && u.team == me.team)
            {
                self.rect(12, 333, 186, 27, DEEP);
                self.rect(
                    12,
                    333,
                    3,
                    27,
                    if me.team == 0 { JADE } else { PEACH },
                );
                self.txt(
                    21,
                    336,
                    &format!(
                        "{}  {} / {}",
                        if spectator { "同队" } else { "僚机" },
                        a.hp.max(0),
                        a.max
                    ),
                    0,
                    INK,
                );
            }
        }
        let k = me.d.parts[4] as usize;
        let arm = me.d.p(3);
        for (j, key, name) in [(0, "@a@", "cooldown"), (1, "@r1@", "sub_cd")] {
            let x = 432 + j as i32 * 99;
            self.rect(x, 349, 98, 25, DEEP);
            let key = self.hints.render(key);
            self.txt(x + 4, 350, &key, 0, INK);
            let bar_x = x + 4 + self.text_width(&key, 0) + 6;
            let bar_w = x + 94 - bar_x;
            self.ticks(
                bar_x,
                359,
                bar_w.max(12),
                6,
                6,
                1. - me.cd[j] / arm.n(name),
                if j == 0 { JADE } else { COPPER },
                0x465956,
            );
        }
        let spec = me.d.p(4);
        let cast = b.casts.iter().rev().find(|c| c.owner == focus);
        self.mark(
            k,
            414,
            400,
            44,
            if me.cd[3] > 0. && cast.is_none() {
                0xbba98c
            } else {
                0xfee2a8
            },
        );
        self.centered(436, 442, "@r2@", 2, INK);
        self.txt(477, 395, &spec.name, 3, PAPER);
        let status = if let Some(c) = cast {
            if c.interrupted {
                "打断".into()
            } else if c.kind==2 && c.charge_ticks>0 && c.beats==0 {
                format!("蓄力 {}%",100*c.charge_ticks/42)
            } else if c.channel && c.complete() {
                "耗油续射".into()
            } else if c.field().is_some() {
                format!("区域 {:.1}s",(c.final_age()+c.linger()-c.age(b.tick)) as f32/60.)
            } else if c.complete() {
                "释放".into()
            } else if c.beats > 0 {
                format!("连段  {}/{}", c.beats, mech_designer::sim::Cast::offsets(c.kind).len())
            } else {
                "起手".into()
            }
        } else if !me.alive() {
            "准备重新出击".into()
        } else if me.cd[3] > 0.01 {
            format!("冷却  {:.1}s", me.cd[3])
        } else if !me.can_cast() {
            "动作中".into()
        } else {
            match k {1=>"长按续射",2=>"长按蓄力",_=>"就绪"}.into()
        };
        self.txt(
            478,
            433,
            &status,
            0,
            if cast.is_some() { BRASS } else { MINT },
        );
        self.ticks(
            478,
            458,
            134,
            4,
            10,
            1. - me.cd[3] / spec.n("cooldown"),
            0x467e70,
            0xc8bea6,
        );
    }
}

use super::{Action, Battle, Cmd, DT, norm};
use crate::arena;

pub const SUPPLY_INTERVAL: u32 = 50 * 60;
pub const SUPPLY_FEEDBACK_TICKS: u32 = 126;
const DROP_HEIGHT: f32 = 7.8;
const CRATE_CENTER: f32 = 0.43;
const DESCENT: f32 = 1.7;
const CONTACT: f32 = 0.90;
const DROP_ZONES: [[f32; 2]; 12] = [
    [-9., -5.],
    [-9., 5.],
    [9., -5.],
    [9., 5.],
    [-5., -5.],
    [-5., 5.],
    [5., -5.],
    [5., 5.],
    [-4., -1.5],
    [-4., 1.5],
    [4., -1.5],
    [4., 1.5],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupplyKind {
    Awakening,
    Repair,
}

impl SupplyKind {
    pub fn color(self) -> u32 {
        match self {
            Self::Awakening => 0xf1c46b,
            Self::Repair => 0x73edb6,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Supply {
    pub kind: SupplyKind,
    pub at: [f32; 2],
    pub born: u32,
}

impl Supply {
    pub fn position(self, tick: u32, fraction: f32) -> [f32; 3] {
        let age = (tick.saturating_sub(self.born) as f32 + fraction).max(0.) * DT;
        [
            self.at[0],
            (DROP_HEIGHT - age * DESCENT).max(CRATE_CENTER),
            self.at[1],
        ]
    }

    pub fn landed(self, tick: u32) -> bool {
        self.position(tick, 0.)[1] <= CRATE_CENTER
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SupplyPickup {
    pub kind: SupplyKind,
    pub born: u32,
    pub amount: i32,
}

impl SupplyPickup {
    pub fn age(self, tick: u32, fraction: f32) -> f32 {
        (tick.saturating_sub(self.born) as f32 + fraction) * DT
    }
}

fn first_contact(a: [f32; 3], b: [f32; 3]) -> Option<f32> {
    let d: [f32; 3] = std::array::from_fn(|k| b[k] - a[k]);
    let dot = |p: [f32; 3], q: [f32; 3]| (0..3).map(|k| p[k] * q[k]).sum::<f32>();
    let c = dot(a, a) - CONTACT * CONTACT;
    if c <= 0. {
        return Some(0.);
    }
    let speed_sq = dot(d, d);
    let along = dot(a, d);
    let discriminant = along * along - speed_sq * c;
    if speed_sq <= f32::EPSILON || along >= 0. || discriminant < 0. {
        return None;
    }
    let hit = c / (-along + discriminant.sqrt());
    (hit <= 1.).then_some(hit)
}

impl Battle {
    pub fn has_supplies(&self) -> bool {
        !self.training && !self.drill
    }

    pub(super) fn drop_supply(&mut self) {
        let layout = self.cover.layout(self.map);
        let safe: Vec<_> = DROP_ZONES
            .into_iter()
            .filter(|&p| {
                arena::floor(layout, p[0], p[1], 20.) == 0. && arena::walk_clear(layout, p, p, 0.)
            })
            .collect();
        let free: Vec<_> = safe
            .iter()
            .copied()
            .filter(|p| {
                self.supplies
                    .iter()
                    .all(|s| (s.at[0] - p[0]).hypot(s.at[1] - p[1]) > 1.8)
            })
            .collect();
        let zones = if free.is_empty() { &safe } else { &free };
        let at = zones[self.supply_rng.next() as usize % zones.len()];
        let kind = if self.supply_rng.next() & 1 == 0 {
            SupplyKind::Awakening
        } else {
            SupplyKind::Repair
        };
        self.supplies.push(Supply {
            kind,
            at,
            born: self.tick,
        });
    }

    pub(super) fn collect_supplies(&mut self) {
        let layout = self.cover.layout(self.map);
        self.supplies.retain(|supply| {
            let start = supply.position(self.tick, -1.);
            let end = supply.position(self.tick, 0.);
            let winner = self
                .bots
                .iter()
                .enumerate()
                .filter_map(|(index, bot)| {
                    if !bot.alive() {
                        return None;
                    }
                    let body = bot.pos();
                    let previous = [bot.old[0], bot.old[1] + 0.62, bot.old[2]];
                    let collision = first_contact(
                        std::array::from_fn(|k| previous[k] - start[k]),
                        std::array::from_fn(|k| body[k] - end[k]),
                    )?;
                    let point = |a: [f32; 3], b: [f32; 3]| {
                        std::array::from_fn(|k| a[k] + (b[k] - a[k]) * collision)
                    };
                    let from = point(previous, body);
                    let to = point(start, end);
                    arena::clear(layout, from, to).then_some((collision, index))
                })
                .min_by(|(a, i), (b, j)| a.total_cmp(b).then(i.cmp(j)));
            let Some((_, index)) = winner else {
                return true;
            };
            let bot = &mut self.bots[index];
            let amount = match supply.kind {
                SupplyKind::Awakening => {
                    let before = bot.meter;
                    bot.meter = (bot.meter + 50.).min(100.);
                    (bot.meter - before).round() as i32
                }
                SupplyKind::Repair => {
                    let before = bot.hp;
                    bot.hp = (bot.hp + (bot.max + 2) / 5).min(bot.max);
                    bot.hp - before
                }
            };
            bot.supply_pickup = Some(SupplyPickup {
                kind: supply.kind,
                amount,
                born: self.tick,
            });
            false
        });
    }

    pub(super) fn supply_ai(&self, index: usize, combat: Cmd) -> Cmd {
        let bot = &self.bots[index];
        if self.supplies.is_empty() || !bot.alive() || combat.guard || combat.step || bot.root > 0.
        {
            return combat;
        }
        let urgency = |kind| match kind {
            SupplyKind::Repair => ((bot.max - bot.hp) as f32 / (bot.max as f32 * 0.35)).min(1.),
            SupplyKind::Awakening => ((100. - bot.meter) / 50.).min(1.),
        };
        let distance = |s: &Supply| (s.at[0] - bot.x).hypot(s.at[1] - bot.z);
        let Some(supply) = self
            .supplies
            .iter()
            .filter(|s| {
                let value = urgency(s.kind);
                value >= 0.35 && distance(s) < 6. + 9. * value
            })
            .min_by(|a, b| {
                (distance(a) / urgency(a.kind)).total_cmp(&(distance(b) / urgency(b.kind)))
            })
        else {
            return combat;
        };
        let target = &self.bots[bot.target];
        let toward = norm(target.x - bot.x, target.z - bot.z);
        let toward = if toward.0 == 0. && toward.1 == 0. {
            bot.yaw.sin_cos()
        } else {
            toward
        };
        let layout = self.cover.layout(self.map);
        let from = [bot.x, bot.z];
        let gap = distance(supply);
        let height = supply.position(self.tick, 0.)[1];
        let reach = height - bot.y;
        let destination = if arena::walk_clear(layout, from, supply.at, bot.y) {
            supply.at
        } else if let Some(p) = arena::flank_point(
            layout,
            from,
            bot.y,
            [supply.at[0], bot.y + 0.45, supply.at[1]],
            0.,
            0.,
        ) {
            p
        } else {
            return combat;
        };
        let dx = destination[0] - bot.x;
        let dz = destination[1] - bot.z;
        let scale = dx.hypot(dz).max(0.9);
        let x = (dz * toward.0 - dx * toward.1) / scale;
        let z = (dx * toward.0 + dz * toward.1) / scale;
        // Watch the last part of the drop from below; commit to lift only when
        // there is enough fuel to intercept it before it reaches the floor.
        let rise = gap < 1.25 && (0.85..3.6).contains(&reach) && bot.fuel > 25. && !bot.hot;
        let dash = gap > 5.
            && bot.act == Action::Idle
            && !bot.hot
            && bot.fuel > 55.
            && arena::walk_clear(layout, from, supply.at, bot.y);
        Cmd {
            x,
            z,
            rise,
            dash,
            shoot: combat.shoot && !rise && gap > 2.5,
            burst: combat.burst,
            ..Cmd::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts::Design;

    fn duel() -> Battle {
        Battle::new(0, vec![Design::target(); 2], 73)
    }

    fn at(kind: SupplyKind, born: u32) -> Supply {
        Supply {
            kind,
            at: [0., 0.],
            born,
        }
    }

    #[test]
    fn battle_modes_and_fifty_second_cadence() {
        for map in 0..3 {
            let design = Design::target();
            for mut b in [
                Battle::new(map, vec![design.clone(); 2], 73),
                Battle::new(map, vec![design.clone(); 4], 73),
                Battle::last_standing(map, std::array::from_fn(|_| design.clone()), 73),
                Battle::training(map, std::array::from_fn(|_| design.clone()), 73),
                Battle::technique_preview(design.clone()),
            ] {
                let enabled = b.has_supplies();
                for n in 1..=3 {
                    b.tick = n * SUPPLY_INTERVAL - 2;
                    b.advance(Some(Cmd::default()));
                    assert_eq!(b.supplies.len(), (n - 1) as usize * usize::from(enabled));
                    b.advance(Some(Cmd::default()));
                    assert_eq!(b.supplies.len(), n as usize * usize::from(enabled));
                    if enabled {
                        let latest = b.supplies.last().unwrap();
                        assert_eq!(latest.born, n * SUPPLY_INTERVAL);
                        assert!(
                            latest.position(b.tick, 0.)[1] > latest.position(b.tick + 60, 0.)[1]
                        );
                        assert!(arena::walk_clear(
                            b.cover.layout(b.map),
                            latest.at,
                            latest.at,
                            0.
                        ));
                    }
                }
            }
        }
    }

    #[test]
    fn both_rewards_and_multiple_landing_sites_are_reachable() {
        let mut kinds = [false; 2];
        let mut sites = Vec::new();
        for seed in 1..=32 {
            let mut b = Battle::new(1, vec![Design::target(); 2], seed);
            b.drop_supply();
            let s = b.supplies[0];
            kinds[usize::from(s.kind == SupplyKind::Repair)] = true;
            if !sites.contains(&s.at) {
                sites.push(s.at);
            }
        }
        assert_eq!(kinds, [true, true]);
        assert!(sites.len() > 2);
    }

    #[test]
    fn earliest_swept_contact_wins_ground_repair_and_rewards_only_once() {
        let mut b = duel();
        b.tick = SUPPLY_INTERVAL + 300;
        b.supplies.push(at(SupplyKind::Repair, SUPPLY_INTERVAL));
        for (bot, (old_x, new_x)) in b.bots.iter_mut().zip([(-3., 1.1), (1.4, -1.4)]) {
            bot.y = 0.;
            bot.z = 0.;
            bot.old = [old_x, 0., 0.];
            bot.x = new_x;
            bot.hp = bot.max / 2;
        }
        b.collect_supplies();
        b.collect_supplies();
        assert!(b.supplies.is_empty());
        assert_eq!(b.bots[0].hp, b.bots[0].max / 2);
        assert_eq!(b.bots[1].hp - b.bots[1].max / 2, (b.bots[1].max + 2) / 5);
    }

    #[test]
    fn air_pickup_banks_progress_without_extending_active_awakening() {
        let mut b = duel();
        b.tick = SUPPLY_INTERVAL + 120;
        let supply = at(SupplyKind::Awakening, SUPPLY_INTERVAL);
        assert!(!supply.landed(b.tick));
        let bot = &mut b.bots[0];
        bot.meter = 70.;
        bot.burst = 1.;
        bot.x = 0.;
        bot.z = 0.;
        bot.y = supply.position(b.tick, 0.)[1] - 0.62;
        bot.old = [bot.x, bot.y, bot.z];
        b.supplies.push(supply);
        b.collect_supplies();
        assert_eq!(b.bots[0].meter, 100.);
        assert_eq!(b.bots[0].supply_pickup.unwrap().amount, 30);
        b.advance(Some(Cmd {
            burst: true,
            ..Cmd::default()
        }));
        assert!(b.bots[0].burst < 1.);
        assert_eq!(b.bots[0].meter, 100.);
    }

    #[test]
    fn ai_crosses_the_arena_to_intercept_a_useful_crate() {
        let mut b = duel();
        let bot = &mut b.bots[1];
        bot.x = 2.6;
        bot.z = 0.;
        bot.old = [2.6, 0., 0.];
        bot.hp -= bot.max / 3;
        b.tick = SUPPLY_INTERVAL + 148;
        let supply = at(SupplyKind::Repair, SUPPLY_INTERVAL);
        b.supplies.push(supply);
        for _ in 0..126 {
            b.advance(Some(Cmd::default()));
            if b.supplies.is_empty() {
                break;
            }
        }
        let event = b.bots[1].supply_pickup.unwrap();
        assert_eq!(event.kind, SupplyKind::Repair);
        assert!(event.amount > 0);
        assert!(!supply.landed(event.born));
        assert!(
            b.bots[1].y > 0.25,
            "AI pickup at tick {}, altitude {}",
            b.tick,
            b.bots[1].y
        );
        assert!(b.bots[0].supply_pickup.is_none());
    }

    #[test]
    fn ai_ignores_unneeded_repair_and_respects_defensive_input() {
        let mut b = duel();
        b.supplies.push(at(SupplyKind::Repair, 0));
        assert_eq!(b.supply_ai(1, Cmd::default()).x, 0.);
        b.bots[1].hp /= 2;
        let guard = Cmd {
            guard: true,
            ..Cmd::default()
        };
        assert!(b.supply_ai(1, guard).guard);
    }

    #[test]
    fn ai_also_takes_landed_supplies_without_fuel() {
        let mut b = duel();
        b.tick = SUPPLY_INTERVAL + 265;
        b.bots[1].x = 0.;
        b.bots[1].z = 2.8;
        b.bots[1].fuel = 0.;
        b.supplies.push(at(SupplyKind::Awakening, SUPPLY_INTERVAL));
        for _ in 0..100 {
            b.advance(Some(Cmd::default()));
            if b.supplies.is_empty() {
                break;
            }
        }
        assert_eq!(b.bots[1].meter, 50.);
        assert_eq!(b.bots[1].y, 0.);
        assert!(b.supplies.is_empty());
    }
}

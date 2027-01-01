use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Recovery {
    Launched,
    Rising,
    Jumping,
}

// Use the same swept body movement for testing a heading and taking the jump.
fn flight(map: usize, p: &mut [f32; 3], vy: &mut f32, dir: [f32; 2], speed: f32) -> bool {
    (p[0], p[2]) = arena::move_axis(
        map,
        p[0],
        p[1],
        p[2],
        dir[0] * speed * DT,
        dir[1] * speed * DT,
    );
    *vy -= 13. * DT;
    let y = p[1] + *vy * DT;
    if *vy > 0. && arena::solid(map, p[0], y + 0.94, p[2], 0.15) {
        *vy = 0.;
    } else {
        let floor = arena::floor(map, p[0], p[2], p[1].max(y));
        p[1] = y.max(floor);
        if y <= floor && *vy <= 0. {
            *vy = 0.;
            return true;
        }
    }
    false
}
fn escape_heading(map: usize, start: [f32; 3], away: [f32; 2]) -> [f32; 2] {
    let mut best = (0., away);
    for angle in [0_f32, 45., -45., 90., -90., 135., -135., 180.] {
        let (s, c) = angle.to_radians().sin_cos();
        let dir = [away[0] * c - away[1] * s, away[0] * s + away[1] * c];
        let (mut p, mut vy) = (start, 5.8);
        for _ in 0..120 {
            if flight(map, &mut p, &mut vy, dir, 6.) {
                break;
            }
        }
        let distance = (p[0] - start[0]).hypot(p[2] - start[2]);
        if distance >= 4.4 {
            return dir;
        }
        if distance > best.0 {
            best = (distance, dir);
        }
    }
    best.1
}

#[test]
fn escape_uses_open_ground_when_backed_into_a_corner() {
    for map in 0..3 {
        let start = [13.5, 0., 10.5];
        let dir = escape_heading(map, start, [0., 1.]);
        let (mut p, mut vy) = (start, 5.8);
        for _ in 0..120 {
            let landed = flight(map, &mut p, &mut vy, dir, 6.);
            assert!(!arena::solid(map, p[0], p[1] + 0.20, p[2], 0.15));
            if landed {
                break;
            }
        }
        assert!((p[0] - start[0]).hypot(p[2] - start[2]) > 4.);
    }
}
impl Battle {
    pub(super) fn launch(&mut self, i: usize, j: usize) {
        if !self.bots[j].alive() || (self.training && j != 0) {
            return;
        }
        let source = self.bots[i].pos();
        let b = &mut self.bots[j];
        let mut away = norm(b.x - source[0], b.z - source[2]);
        if away.0.hypot(away.1) < 0.5 {
            away = (-b.yaw.sin(), -b.yaw.cos());
        }
        b.recovery = Some(Recovery::Launched);
        b.act = Action::Down;
        b.landing_overlap = 0.;
        b.takeoff_leap = false;
        b.equipment.diving = false;
        b.equipment.fast_landing = false;
        b.hold = 0.58;
        b.vy = 3.8;
        (b.dx, b.dz) = away;
        b.root = 0.;
        b.slow = 0.;
        b.combo = 0;
        b.chain = 0.;
        b.guard = false;
        b.reaction = None;
        b.confirmed = false;
        b.windup = None;
        b.aim_gen = b.aim_gen.wrapping_add(1);
        self.shots.retain(|s| s.owner != j || s.age > 0.);
    }
}
impl Bot {
    pub(super) fn recovering(&mut self, map: usize) -> bool {
        let Some(stage) = self.recovery else {
            return false;
        };
        self.protect = 0.18;
        let mut p = [self.x, self.y, self.z];
        let dir = [self.dx, self.dz];
        if stage == Recovery::Rising {
            self.hold -= DT;
            if self.hold <= 0. {
                [self.dx, self.dz] = escape_heading(map, p, dir);
                self.recovery = Some(Recovery::Jumping);
                self.vy = 5.8;
            }
        } else {
            let speed = if stage == Recovery::Launched { 3.4 } else { 6. };
            (self.vx, self.vz) = (dir[0] * speed, dir[1] * speed);
            if flight(map, &mut p, &mut self.vy, dir, speed) {
                self.vx = 0.;
                self.vz = 0.;
                if stage == Recovery::Launched {
                    self.recovery = Some(Recovery::Rising);
                    self.hold = 0.20;
                } else {
                    self.recovery = None;
                    self.act = Action::Idle;
                    self.hold = 0.;
                }
            }
            [self.x, self.y, self.z] = p;
        }
        true
    }
}

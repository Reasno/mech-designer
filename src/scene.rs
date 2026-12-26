use crate::model::{Models, color, v};
use mech_designer::{
    arena,
    flow::{Game, Page},
    sim::Action,
};
use raylib_sys as r;
fn cam(p: r::Vector3, t: r::Vector3, f: f32) -> r::Camera3D {
    r::Camera3D {
        position: p,
        target: t,
        up: v(0., 1., 0.),
        fovy: f,
        projection: r::CameraProjection::CAMERA_PERSPECTIVE as i32,
    }
}
fn point(cam: r::Camera3D, p: r::Vector3) -> (i32, i32) {
    let q = unsafe { r::GetWorldToScreen(p, cam) };
    (q.x as i32, q.y as i32)
}
pub fn draw(g: &Game, m: &mut Models, time: f32, alpha: f32, low: bool) {
    m.vertices = 0;
    m.draws = 0;
    let fight = matches!(g.page, Page::Fight | Page::Pause);
    unsafe { r::ClearBackground(color(if fight { 0x19353e } else { 0x335458 })) };
    if !fight {
        if !matches!(
            g.page,
            Page::Desk
                | Page::Parts
                | Page::Paint
                | Page::Results
                | Page::Library
                | Page::Codex
                | Page::Confirm
        ) {
            return;
        }
        let mut d = g.preview();
        if g.page == Page::Results {
            d = g.lineup[0].clone();
            if let Some(id) = g.reward {
                d.livery = id;
            }
        }
        let cam = if matches!(g.page, Page::Desk | Page::Paint | Page::Results) {
            cam(v(1.42, 1.10, 2.30), v(0., 0.34, 0.), 40.)
        } else {
            cam(v(1.42, 1.03, 2.30), v(0., 0.16, 0.), 44.)
        };
        m.battle_light(Some(cam.position));
        m.optics(false);
        unsafe {
            let w = r::GetScreenWidth() as f32;
            let h = r::GetScreenHeight() as f32;
            let s = (w / 960.).max(h / 720.);
            r::DrawTextureEx(
                m.backdrop,
                r::Vector2 {
                    x: (w - 960. * s) * 0.5,
                    y: (h - 720. * s) * 0.5,
                },
                0.,
                s,
                color(0xffffff),
            );
            r::BeginMode3D(cam);
            r::BeginShaderMode(m.scene_shader);
            r::DrawCylinder(
                v(0.55, -0.085, -0.34),
                0.64,
                0.71,
                0.08,
                32,
                color(0xbb8f65),
            );
            r::DrawCylinder(
                v(0.55, -0.050, -0.34),
                0.63,
                0.66,
                0.045,
                32,
                color(0x5c746d),
            )
        }
        unsafe {
            r::DrawCylinder(
                v(0.55, -0.006, -0.34),
                0.60,
                0.60,
                0.012,
                48,
                color(0x364f50),
            );
            for j in 0..48 {
                let a = j as f32 * std::f32::consts::TAU / 48.;
                let l = if j % 6 == 0 { 0.53 } else { 0.57 };
                r::DrawLine3D(
                    v(0.55 + l * a.cos(), 0.011, -0.34 + l * a.sin()),
                    v(0.55 + 0.60 * a.cos(), 0.011, -0.34 + 0.60 * a.sin()),
                    color(if j % 6 == 0 { 0xf4ca82 } else { 0xb4b8a1 }),
                );
            }
        }
        crate::duel_stage::contact(0.55, 0., -0.34, 0.);
        m.mech(&d, 0.55, 0.013, -0.34, g.turn + 0.42, [0.; 5], 0);
        unsafe {
            r::EndShaderMode();
            r::EndMode3D()
        }
        return;
    }
    let b = g.battle.as_ref().unwrap();
    let a = &b.bots[0];
    let target = &b.bots[a.target];
    let mix = |a: f32, b: f32| a + (b - a) * alpha;
    let ax = mix(a.old[0], a.x);
    let ay = mix(a.old[1], a.y);
    let az = mix(a.old[2], a.z);
    let tx = mix(target.old[0], target.x);
    let tz = mix(target.old[2], target.z);
    let gap = (tx - ax).hypot(tz - az);
    let close = (1. - (gap - 1.5) / 5.).clamp(0., 1.);
    let angle = (tx - ax).atan2(tz - az) + g.view;
    let (s, c) = angle.sin_cos();
    let along = 1.42 - close * 0.81;
    let lateral = 0.34 * (1. - close);
    let look = v(
        ax + s * along - c * lateral,
        ay + 0.91 + (target.y - ay).clamp(-1.8, 2.4) * 0.27,
        az + c * along + s * lateral,
    );
    let base = v(ax, ay + 0.82, az);
    let accent = b.casts.iter().find(|q| q.owner == 0).map_or(0., |q| {
        let t = (q.age(b.tick) as f32 + alpha) / (q.delay + q.linger()) as f32;
        (std::f32::consts::PI * t.clamp(0., 1.)).sin().powi(2)
    });
    let offset = -0.96 - accent * 0.20 - close * 1.38;
    let kick = b
        .releases
        .iter()
        .rev()
        .find(|e| e.owner == 0)
        .map_or(0., |e| {
            let t = ((b.tick - e.born) as f32 + alpha) / 14.;
            (1. - t).max(0.).powi(2) * if e.kind == 3 || e.alt { 0.11 } else { 0.045 }
        });
    let pull = 2.62 - close * 0.52 + kick;
    let desired = v(
        ax - s * pull + c * offset,
        ay + 1.75 + g.pitch + accent * 0.12 + close * 0.26,
        az - c * pull - s * offset,
    );
    let mut cp = desired;
    for n in 1..=16 {
        let f = n as f32 / 16.;
        let p = v(
            base.x + (desired.x - base.x) * f,
            base.y + (desired.y - base.y) * f,
            base.z + (desired.z - base.z) * f,
        );
        if arena::solid(b.map, p.x, p.y, p.z, 0.12) {
            let f = (n - 1).max(1) as f32 / 16.;
            cp = v(
                base.x + (desired.x - base.x) * f,
                base.y + (desired.y - base.y) * f + 0.18,
                base.z + (desired.z - base.z) * f,
            );
            break;
        }
    }
    let cam = cam(cp, look, 52.);
    crate::duel_stage::panorama(m.skies[b.map], cam, b.map);
    m.battle_light(Some(cp));
    unsafe {
        r::BeginMode3D(cam);
        r::BeginShaderMode(m.scene_shader);
        r::DrawPlane(
            v(0., -0.39, 0.),
            r::Vector2 { x: 56., y: 43. },
            color([0x314b49, 0x544a3f, 0x333747][b.map]),
        )
    };
    m.arena(b.map);
    m.scenery[b.map].draw();
    m.draws += 1;
    m.vertices += m.scenery[b.map].submitted_vertices();
    for (i, u) in b.bots.iter().enumerate() {
        if !u.alive() {
            continue;
        }
        let x = mix(u.old[0], u.x);
        let y = mix(u.old[1], u.y);
        let z = mix(u.old[2], u.z);
        let col = if u.team == 0 { 0x40cbbf } else { 0xfa795e };
        let dist = (x - cp.x).hypot(z - cp.z);
        let floor = arena::floor(b.map, x, z, y);
        crate::duel_stage::contact(x, floor, z, y - floor);
        unsafe {
            if u.team == 0 {
                r::DrawCircle3D(v(x, floor + 0.04, z), 0.43, v(1., 0., 0.), 90., color(col))
            } else {
                for k in 0..3 {
                    let a = k as f32 * 2.0944;
                    let e = a + 2.0944;
                    r::DrawLine3D(
                        v(x + a.sin() * 0.51, floor + 0.04, z + a.cos() * 0.51),
                        v(x + e.sin() * 0.51, floor + 0.04, z + e.cos() * 0.51),
                        color(col),
                    )
                }
            }
        }
        let lod = if low {
            0
        } else if dist > 14. {
            2
        } else if dist > 7. {
            1
        } else {
            0
        };
        let fly = u.y > floor + 0.12;
        let (clip, t) = match u.act {
            Action::Down => ("down", 1. - u.hold / 0.58),
            Action::Melee => ("melee", 1. - u.hold / 0.25),
            Action::Step | Action::Dash => ("dash", 1. - u.hold / 0.35),
            Action::Land => (
                "land",
                1. - u.hold / (u.d.p(1).n("landing") + if u.hot { 0.38 } else { 0. }),
            ),
            Action::Main | Action::Sub => (
                "fire",
                1. - u.hold / if u.act == Action::Main { 0.14 } else { 0.23 },
            ),
            Action::Skill => (
                if u.d.parts[4] == 0 { "melee" } else { "guard" },
                (1. - u.hold / (u.d.p(4).n("windup") + 0.15)).clamp(0., 1.),
            ),
            _ if u.protect > 0. => ("return", 1. - u.protect),
            _ if u.guard => ("guard", 1.),
            _ if fly => ("jump", ((5. - u.vy) / 11.).clamp(0., 1.)),
            _ if u.vx.hypot(u.vz) > 0.1 => ("walk", (u.phase / std::f32::consts::TAU).fract()),
            _ => ("idle", 0.),
        };
        m.optics(u.team != a.team);
        m.mech(&u.d, x, y, z, u.yaw, crate::pose::sample(clip, t), lod);
        if i == a.target {
            unsafe { r::DrawCircle3D(v(x, y + 1.20, z), 0.095, v(1., 0., 0.), 90., color(col)) }
        }
    }
    crate::combat_fx::draw(b, cam, alpha, m.ink_fx, m.glow);
    unsafe {
        r::EndShaderMode();
        r::EndMode3D()
    }
    if target.alive() {
        let w = unsafe { r::GetScreenWidth() };
        let h = unsafe { r::GetScreenHeight() };
        let (x, y) = point(cam, v(tx, mix(target.old[1], target.y) + 0.64, tz));
        let seen = arena::clear(b.map, a.pos(), target.pos());
        let inrange = (a.x - target.x).hypot(a.z - target.z) < a.d.p(3).n("range");
        let col = if !seen {
            0xa6b0aa
        } else if inrange {
            0xff7056
        } else {
            0x81dbbf
        };
        let locked = seen && inrange;
        let (_, head) = point(cam, v(tx, target.y + 1.18, tz));
        let scale = h as f32 / 480.;
        let radius = ((y - head).abs() as f32 * 0.94 + 8. * scale).clamp(14. * scale, 44. * scale);
        let (xx, yy) = (x.clamp(18, w - 19), y.clamp(68, h - 36));
        let pos = |a: f32, r: f32| r::Vector2 {
            x: xx as f32 + a.cos() * r,
            y: yy as f32 + a.sin() * r,
        };
        let stroke = |a, b, c, width| unsafe { r::DrawLineEx(a, b, width, color(c)) };
        let hit =
            b.fx.iter()
                .rev()
                .find(|e| e.pair == Some((0, a.target)) && b.tick - e.born < 12);
        for j in 0..4 {
            let mid = (j as f32 + 0.5) * std::f32::consts::FRAC_PI_2;
            let span = if locked { 0.93 } else { 0.48 };
            for k in 0..6 {
                let q = mid - span * 0.5 + span * k as f32 / 6.;
                let next = q + span / 6.;
                stroke(pos(q, radius), pos(next, radius), 0x343331, 4.0 * scale);
                stroke(pos(q, radius), pos(next, radius), col, 2.1 * scale);
            }
            let rr = radius + 3. * scale;
            if locked {
                stroke(
                    pos(mid, rr + 5. * scale),
                    pos(mid, radius - 2. * scale),
                    0x492f36,
                    4. * scale,
                );
                stroke(
                    pos(mid, rr + 4. * scale),
                    pos(mid, radius - 1. * scale),
                    0xffb58a,
                    2.1 * scale,
                );
            }
            if let Some(e) = hit {
                let t = (b.tick - e.born) as f32 / 12.;
                stroke(
                    pos(mid, rr + 4. * scale + t * 8. * scale),
                    pos(mid, rr + 12. * scale + t * 6. * scale),
                    0xffe4ad,
                    3. * scale,
                );
            }
        }
        let bw = (radius * 1.65) as i32;
        let top = yy - radius as i32 - 9;
        unsafe {
            r::DrawRectangle(xx - bw / 2 - 1, top - 1, bw + 2, 5, color(0x243032));
            r::DrawRectangle(xx - bw / 2, top, bw * target.hp / target.max, 3, color(col));
        }
        for u in &b.bots {
            if u.team == a.team
                || !u.alive()
                || !matches!(u.act, Action::Main | Action::Sub | Action::Melee)
            {
                continue;
            }
            let (px, py) = point(cam, v(u.x, u.y + 0.8, u.z));
            if px < 0 || px > w || py < 0 || py > h {
                let x = if px < w / 2 { 14 } else { w - 15 };
                unsafe { r::DrawCircle(x, h / 2, 8., color(0xff9479)) }
            }
        }
    }
    let _ = time;
}

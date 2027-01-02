use crate::model::{Models, color, v};
use crate::pose::Pose;
use mech_designer::{
    arena,
    flow::{Game, Page},
    sim::{Action, Battle, DT, ImpactKind},
};
use raylib_sys as r;
mod finish;
mod supply;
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

/// One local light per mech, sampled from the same flight and muzzle events
/// as the trails. An intervening wall also blocks the reflection.
fn projectile_light(
    map: usize, center: [f32; 3], shots: &[mech_designer::sim::Shot],
    releases: &[mech_designer::sim::Release], bots: &[mech_designer::sim::Bot],
    tick: u32, alpha: f32,
) -> [f32; 4] {
    let mut result = [0.; 4];
    let mut strongest = 0.;
    let mut consider = |p: [f32; 3], strength: f32, owner: usize| {
        let gap2: f32 = (0..3).map(|k| (p[k]-center[k]).powi(2)).sum();
        let fade = (1.-gap2/6.25).max(0.);
        let score = strength*fade/(1.+gap2);
        if score > strongest && arena::clear(map,center,p) {
            strongest = score;
            result = [p[0],p[1],p[2], if bots[owner].team == 0 { 1. } else { -1. } * strength * fade];
        }
    };
    for e in releases {
        let age = tick.saturating_sub(e.born) as f32+alpha;
        if age < 8. { consider(e.p, (1.-age/8.) * 1.15, e.owner); }
    }
    for s in shots.iter().filter(|s| s.wait <= 0.) {
        let (from,to) = (s.path.back(1),s.path.back(0));
        let p = std::array::from_fn(|i| from[i]+(to[i]-from[i])*alpha);
        consider(p, if s.alt { 0.96 } else { 0.72 }, s.owner);
    }
    result
}
fn technique_preview(b: &Battle, m: &mut Models) {
    let w = unsafe { r::GetScreenWidth() } as f32;
    let h = unsafe { r::GetScreenHeight() } as f32;
    let s = (w / 640.).min(h / 480.);
    let left = (w * 0.5 - 134. * s).round() as i32;
    let top = (h * 0.5 - 130. * s).round() as i32;
    let width = (268. * s).round() as i32;
    let height = (241. * s).round() as i32;
    let mut cam = cam(v(-7., 3.65, 3.25), v(0., 0.93, 0.), 7.0 * h / (480. * s));
    cam.projection = r::CameraProjection::CAMERA_ORTHOGRAPHIC as i32;
    m.battle_light(Some(cam.position));
    unsafe {
        r::DrawRectangle(left, top, width, height, color(0x142e34));
        r::BeginScissorMode(left, top, width, height);
        r::BeginMode3D(cam);
        r::BeginShaderMode(m.scene_shader);
        for i in -5..=5 {
            let p = i as f32 * 0.5;
            r::DrawLine3D(v(p, -0.02, -3.), v(p, -0.02, 3.), color(0x3b585a));
            r::DrawLine3D(v(-2.5, -0.02, p), v(2.5, -0.02, p), color(0x3b585a));
        }
    }
    for (i, u) in b.bots.iter().enumerate() {
        if !u.alive() {
            continue;
        }
        crate::duel_stage::contact(u.x, 0., u.z, u.y);
        let tint = if u.team == 0 { 0x63b7a9 } else { 0xc78f72 };
        unsafe {
            r::DrawCircle3D(v(u.x, 0.018, u.z), 0.51, v(1., 0., 0.), 90., color(tint));
        }
        let pose = if let Some(hit) = u.reaction {
            recoil_pose(u, hit, 0.)
        } else if u.act == Action::Skill && i == 0 {
            b.casts
                .first()
                .map_or_else(Pose::default, |c| crate::pose::technique(c, b.tick, 0.))
        } else {
            Pose::default()
        };
        m.optics(u.team != 0, [0.; 4], [0.; 4], Some(u));
        m.mech(
            &u.d,
            u.x,
            u.y + 0.013,
            u.z,
            u.yaw,
            pose,
            usize::from(i != 0),
        );
    }
    crate::combat_fx::draw(b, cam, 0., m.ink_fx, m.glow);
    unsafe {
        r::EndShaderMode();
        r::EndMode3D();
        r::EndScissorMode();
    }
}

fn battle_pose(u: &mech_designer::sim::Bot, i: usize, casts: &[mech_designer::sim::Cast],
               tick: u32, floor: f32, alpha: f32) -> Pose {
    let fly = u.y > floor + 0.12;
    let (clip, t) = match u.act {
        Action::Down => match u.recovery {
            Some(mech_designer::sim::Recovery::Jumping) => ("jump", ((5.8-u.vy)/11.6).clamp(0.,1.)),
            Some(mech_designer::sim::Recovery::Rising) => ("return", 1.-u.hold/0.20),
            Some(mech_designer::sim::Recovery::Launched) => ("down", ((3.8-u.vy)/7.6).clamp(0.,1.)),
            None => ("down", 1. - u.hold / 0.58),
        },
        Action::Melee => (
            ["melee", "melee_return", "melee_finish", "shoulder"][u.melee_step as usize],
            ((tick - u.melee_born) as f32 + alpha)
                / mech_designer::sim::MELEE[u.melee_step as usize].end as f32,
        ),
        Action::Dash if u.shoulder_charging() => ("shoulder_charge", 1. - u.hold / 0.40),
        Action::Step if u.shoulder_charging() => ("shoulder_charge", 0.5),
        Action::Leap => ("jump", ((7.2 - u.vy) / 16.).clamp(0., 1.)),
        Action::Dash if u.diving() => ("dash", 1. - u.hold / 0.40),
        Action::Step | Action::Dash => ("dash", 1. - u.hold / 0.35),
        Action::Takeoff => ("jump", 0.35 * (1. - u.hold / mech_designer::sim::TAKEOFF_TIME)),
        Action::Land => (
            "land",
            1. - u.hold / u.landing_duration().max(DT),
        ),
        Action::Main | Action::Sub => {
            ("fire", (1. - u.hold / u.shot_recovery(u.act == Action::Sub)).max(0.))
        }
        Action::Skill => ("idle", 0.),
        _ if u.protect > 0. => ("return", 1. - u.protect),
        _ if u.guard => ("guard", 1.),
        _ if fly => ("jump", ((5. - u.vy) / 11.).clamp(0., 1.)),
        _ if u.vx.hypot(u.vz) > 0.1 => ("walk", 0.),
        _ => ("idle", 0.),
    };
    let mut pose = crate::pose::battle(u, clip, t, alpha);
    if u.act == Action::ShieldBash {
        pose=crate::pose::shield_press(u.d.parts[1] as usize,u.shield_age(tick) as f32+alpha);
    }
    let last_cast = || casts.iter().rev().find(|c| c.owner == i && !c.interrupted);
    if u.act == Action::Skill {
        if let Some(cast) = last_cast() {
            pose = crate::pose::technique(cast, tick, alpha);
        }
    } else if u.act == Action::SkillRecover {
        if let Some(cast) = last_cast().filter(|c| c.age(tick) < c.final_age() + 8) {
            pose = crate::pose::technique(cast, tick, alpha);
        } else {
            let fraction = (u.hold / u.skill_recovery()).clamp(0., 1.);
            pose = crate::pose::recoil(u.d.parts[1] as usize,
                [0.10, -0.024, 0.12, 0.12, 0.].map(|v| v * fraction));
        }
    }
    if let Some(pickup) = u.supply_pickup.filter(|_| matches!(u.act, Action::Idle | Action::Land)) {
        let age = pickup.age(tick, alpha);
        if age < 0.48 {
            let pulse = (age / 0.48 * std::f32::consts::PI).sin();
            pose.pitch -= 0.10 * pulse;
            pose.shoulders.iter_mut().for_each(|angle| *angle -= 0.34 * pulse);
            pose.elbows.iter_mut().for_each(|angle| *angle += 0.54 * pulse);
        }
    }
    if let Some(hit) = u.reaction {
        pose = recoil_pose(u, hit, alpha);
    }
    pose
}

fn recoil_pose(
    u: &mech_designer::sim::Bot,
    hit: mech_designer::sim::HitReaction,
    alpha: f32,
) -> Pose {
    let facing = hit.direction[0] * u.yaw.sin() + hit.direction[1] * u.yaw.cos();
    let lean = if facing > 0.25 { 1. } else { -1. };
    let remaining = ((u.hold - alpha * DT) / hit.duration).clamp(0., 1.);
    let recoil = (0.50 + 0.50 * hit.strength) * remaining.sqrt();
    crate::pose::recoil(
        u.d.parts[1] as usize,
        [
            lean * 0.32 * recoil,
            -0.044 * recoil,
            0.23 * recoil,
            -0.11 * recoil,
            lean * 0.42 * recoil,
        ],
    )
}

pub fn draw(
    g: &Game,
    m: &mut Models,
    time: f32,
    alpha: f32,
    low: bool,
    bench_turn: f32,
    preview: Option<&Battle>,
) {
    m.vertices = 0;
    m.draws = 0;
    let fight = matches!(g.page, Page::Fight | Page::Finish | Page::Pause | Page::TrainingComplete);
    let results = g.page == Page::Results;
    let workbench = matches!(g.page, Page::Desk | Page::Parts);
    unsafe { r::ClearBackground(color(if fight { 0x19353e } else { 0x335458 })) };
    if !fight {
        if !results
            && !matches!(
                g.page,
                Page::Desk | Page::Parts | Page::Paint | Page::Library | Page::Confirm
            )
        {
            return;
        }
        let mut d = g.preview();
        if results {
            d = g.lineup[0].clone();
            if let Some(b) = &g.battle {
                if b.last_standing
                    && let Some(mech_designer::sim::Outcome::Winner(id)) = b.outcome
                {
                    d = b.bots[id].d.clone();
                }
            }
            if let Some(id) = g.reward {
                d.livery = id;
            }
        }
        let cam = if workbench {
            let lens = if g.page == Page::Parts {40.} else {36.};
            cam(v(1.08, 0.94, 2.26), v(0., 0.44, 0.), lens)
        } else if results || g.page == Page::Paint {
            cam(v(1.42, 1.10, 2.30), v(0., 0.34, 0.), 40.)
        } else {
            cam(v(1.42, 1.03, 2.30), v(0., 0.16, 0.), 44.)
        };
        let (sx, sz, stage_scale) = if workbench { (0., 0., 0.78) } else { (0.55, -0.34, 1.) };
        m.battle_light(Some(cam.position));
        m.optics(false, [0.; 4], [0.; 4], None);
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
                color(if workbench { 0x547575 } else { 0xffffff }),
            );
        }
        if let Some(b) = preview {
            technique_preview(b, m);
            return;
        }
        if g.page == Page::Paint && !g.garage.owns(g.paint as u8) {
            return;
        }
        unsafe {
            r::BeginMode3D(cam);
            r::BeginShaderMode(m.scene_shader);
            r::DrawCylinder(
                v(sx, -0.085, sz),
                0.64 * stage_scale,
                0.71 * stage_scale,
                0.08,
                32,
                color(if workbench { 0x997456 } else { 0xbb8f65 }),
            );
            r::DrawCylinder(
                v(sx, -0.050, sz),
                0.63 * stage_scale,
                0.66 * stage_scale,
                0.045,
                32,
                color(0x5c746d),
            )
        }
        unsafe {
            r::DrawCylinder(
                v(sx, -0.006, sz),
                0.60 * stage_scale,
                0.60 * stage_scale,
                0.012,
                48,
                color(0x364f50),
            );
            for j in 0..48 {
                let a = j as f32 * std::f32::consts::TAU / 48.;
                let l = if j % 6 == 0 { 0.53 } else { 0.57 };
                r::DrawLine3D(
                    v(sx + l * stage_scale * a.cos(), 0.011, sz + l * stage_scale * a.sin()),
                    v(sx + 0.60 * stage_scale * a.cos(), 0.011, sz + 0.60 * stage_scale * a.sin()),
                    color(if j % 6 == 0 { 0xf4ca82 } else { 0xb4b8a1 }),
                );
            }
        }
        crate::duel_stage::contact(sx, 0., sz, 0.);
        let yaw = if workbench { bench_turn - 0.12 } else { g.turn + 0.42 };
        m.mech(&d, sx, 0.013, sz, yaw, Pose::default(),
            if workbench || g.page==Page::Paint { crate::model::STUDIO } else { 0 });
        unsafe {
            r::EndShaderMode();
            r::EndMode3D()
        }
        return;
    }
    let b = g.battle.as_ref().unwrap();
    let replay = g.finish.as_ref().and_then(|shot| {
        let moment = shot.replay_at(alpha)?;
        let (frame, fraction) = shot.replay.sample(moment.offset)?;
        Some((moment, frame, fraction))
    });
    let focus = g.focus.min(b.bots.len() - 1);
    let a = &b.bots[focus];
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
    let accent = b.casts.iter().find(|q| q.owner == focus).map_or(0., |q| {
        let t = (q.age(b.tick) as f32 + alpha) / (q.delay + q.linger()) as f32;
        (std::f32::consts::PI * t.clamp(0., 1.)).sin().powi(2)
    });
    let offset = -0.96 - accent * 0.20 - close * 1.38;
    let kick = b
        .releases
        .iter()
        .rev()
        .find(|e| e.owner == focus)
        .map_or(0., |e| {
            let t = ((b.tick - e.born) as f32 + alpha) / 14.;
            (1. - t).max(0.).powi(2) * if e.kind == 3 || e.alt { 0.11 } else { 0.045 }
        });
    let impact_kick = b
        .fx
        .iter()
        .rev()
        .find_map(|e| {
            let (attacker, victim) = e.pair?;
            let age = (b.tick - e.born) as f32 + alpha;
            let weight = match e.kind {
                ImpactKind::Break if attacker == focus || victim == focus => 0.17,
                ImpactKind::Hit if victim == focus => 0.13,
                ImpactKind::Hit if attacker == focus => 0.06 + 0.04 * close,
                _ => return None,
            };
            (age < 8.).then(|| weight * (1. - age / 8.).powi(2))
        })
        .unwrap_or(0.);
    let pull = 2.62 - close * 0.52 + kick + impact_kick;
    let desired = v(
        ax - s * pull + c * offset,
        ay + 1.75 + g.pitch + accent * 0.12 + close * 0.26 + impact_kick * 0.48,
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
        if arena::solid(b.cover.layout(b.map), p.x, p.y, p.z, 0.12) {
            let f = (n - 1).max(1) as f32 / 16.;
            cp = v(
                base.x + (desired.x - base.x) * f,
                base.y + (desired.y - base.y) * f + 0.18,
                base.z + (desired.z - base.z) * f,
            );
            break;
        }
    }
    let cam = if let Some((moment, frame, fraction)) = replay {
        finish::replay_camera(frame.cover.layout(b.map), g.finish.as_ref().unwrap(), frame, fraction, moment)
    } else {
        g.finish.as_ref().map_or_else(|| cam(cp, look, 52.), |shot| finish::camera(b, shot))
    };
    let cp = cam.position;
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
    let (cover,tick,blend)=replay.map_or((b.cover,b.tick,alpha),|(_,f,t)|(f.cover,f.tick,t));
    m.draw_covers(b.map,cover,tick,blend);
    m.scenery[b.map].draw();
    m.draws += 1;
    m.vertices += m.scenery[b.map].submitted_vertices();
    if let Some((moment, frame, fraction)) = replay {
        let shot = g.finish.as_ref().unwrap();
        let (owner, victim) = shot.impact.unwrap().pair.unwrap();
        for (i, u) in frame.bots.iter().enumerate() {
            if !u.alive() && i != victim { continue; }
            let [x, y, z] = frame.position(i, fraction);
            let floor = arena::floor(frame.cover.layout(b.map), x, z, y);
            crate::duel_stage::contact(x, floor, z, y - floor);
            let pose = if i == victim && moment.offset >= 0. {
                finish::down(moment.offset)
            } else {
                battle_pose(u, i, &frame.casts, frame.tick, floor, fraction)
            };
            let flash = projectile_light(frame.cover.layout(b.map), [x,y+0.62,z], &frame.shots, &frame.releases,
                &frame.bots, frame.tick, fraction);
            m.optics(u.team != b.bots[owner].team, crate::combat_fx::awakening::armor(u, fraction), flash, Some(u));
            m.mech(&u.d, x, y, z, u.yaw, pose, usize::from(i != owner && i != victim));
        }
        let (fx_frame, fx_alpha) = if (-1. ..0.).contains(&moment.offset) {
            shot.replay.sample(-1.).unwrap()
        } else {
            (frame, fraction)
        };
        crate::combat_fx::replay(fx_frame, cam, fx_alpha + moment.offset.max(0.),
            moment.offset >= 0., m.ink_fx, m.glow);
    } else if let Some(shot) = &g.finish {
        let u = &b.bots[shot.hero];
        let y = finish::height(b, u, shot);
        let floor = arena::floor(b.cover.layout(b.map), u.x, u.z, y);
        crate::duel_stage::contact(u.x, floor, u.z, y - floor);
        let pose = finish::pose(b, u, shot);
        m.optics(u.team != a.team, [0.; 4], [0.; 4], Some(u));
        m.mech(&u.d, u.x, y, u.z, u.yaw, pose, 0);
    } else {
        for (i, u) in b.bots.iter().enumerate() {
            if !u.alive() {
                continue;
            }
            let x = mix(u.old[0], u.x);
            let y = mix(u.old[1], u.y);
            let z = mix(u.old[2], u.z);
            let col = if b.last_standing { crate::ui::LAST_STANDING_COLORS[i] }
                else if u.team == 0 { 0x40cbbf } else { 0xfa795e };
            let dist = (x - cp.x).hypot(z - cp.z);
            let floor = arena::floor(b.cover.layout(b.map), x, z, y);
            crate::duel_stage::contact(x, floor, z, y - floor);
            unsafe {
                if b.last_standing || u.team == 0 {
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
            let pose = battle_pose(u, i, &b.casts, b.tick, floor, alpha);
            let flash = projectile_light(b.cover.layout(b.map), [x,y+0.62,z], &b.shots, &b.releases,
                &b.bots, b.tick, alpha);
            m.optics(u.team != a.team, crate::combat_fx::awakening::armor(u, alpha), flash, Some(u));
            m.mech(&u.d, x, y, z, u.yaw, pose, lod);
            if i == a.target {
                unsafe { r::DrawCircle3D(v(x, y + 1.20, z), 0.095, v(1., 0., 0.), 90., color(col)) }
            }
        }
        crate::combat_fx::draw(b, cam, alpha, m.ink_fx, m.glow);
    }
    unsafe { r::EndShaderMode(); }
    if let Some((_, frame, fraction)) = replay {
        supply::draw(&frame.supplies, &frame.bots, frame.tick, fraction, cam, m.supply);
    } else if g.finish.is_none() {
        supply::draw(&b.supplies, &b.bots, b.tick, alpha, cam, m.supply);
    }
    unsafe { r::EndMode3D(); }
    if g.page == Page::Finish { return; }
    supply::markers(b, cam, alpha);
    if target.alive() {
        let w = unsafe { r::GetScreenWidth() };
        let h = unsafe { r::GetScreenHeight() };
        let (x, y) = point(cam, v(tx, mix(target.old[1], target.y) + 0.64, tz));
        let seen = arena::clear(b.cover.layout(b.map), a.pos(), target.pos());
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
                .find(|e| e.pair == Some((focus, a.target)) && b.tick - e.born < 12);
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
                    if e.kind == ImpactKind::Block {
                        0x9deef9
                    } else {
                        0xffe4ad
                    },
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

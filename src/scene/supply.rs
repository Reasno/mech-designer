use crate::model::{color, v};
use mech_designer::sim::{Battle, Bot, Supply, SupplyKind};
use raylib_sys as r;
use std::f32::consts::TAU;

fn tint(rgb: u32, opacity: f32) -> r::Color {
    let mut c = color(rgb);
    c.a = (255. * opacity.clamp(0., 1.)) as u8;
    c
}

unsafe fn parachute(x: f32, y: f32, z: f32, t: f32, hue: u32) {
    let sway = (t * 3.1).sin() * 0.20;
    let rim = |i: usize| {
        let a = i as f32 * TAU / 12.;
        v(
            x + sway + a.cos() * 1.02,
            y + 1.17 + a.sin() * sway * 0.26,
            z + a.sin() * 0.77,
        )
    };
    unsafe {
        r::rlDisableBackfaceCulling();
        for i in 0..12 {
            let p = rim(i);
            let q = rim(i + 1);
            let main = if i % 4 < 2 { hue } else { 0xfff3cf };
            r::DrawTriangle3D(v(x + sway, y + 1.79, z), p, q, color(main));
            r::DrawLine3D(p, q, color(0x6c6e59));
            if i % 2 == 0 {
                r::DrawLine3D(
                    p,
                    v(x + (p.x - x) * 0.27, y + 0.31, z + (p.z - z) * 0.27),
                    color(0xdde6d6),
                );
            }
        }
        r::rlDrawRenderBatchActive();
        r::rlEnableBackfaceCulling();
    }
}

pub(super) fn draw(
    supplies: &[Supply],
    bots: &[Bot],
    tick: u32,
    alpha: f32,
    cam: r::Camera3D,
    texture: r::Texture2D,
) {
    let t = (tick as f32 + alpha) / 60.;
    for &s in supplies {
        let [x, y, z] = s.position(tick, alpha - 1.);
        let hue = s.kind.color();
        unsafe {
            r::DrawCircle3D(
                v(x, 0.036, z),
                0.77 + 0.09 * (t * 4.).sin(),
                v(1., 0., 0.),
                90.,
                tint(hue, 0.75),
            );
            if !s.landed(tick) {
                parachute(x, y, z, t, hue);
            }
            r::DrawCubeV(v(x, y, z), v(0.78, 0.61, 0.72), color(0x283237));
            r::DrawCubeWiresV(v(x, y, z), v(0.79, 0.62, 0.73), color(hue));
            let dx = cam.position.x - x;
            let dy = cam.position.y - y;
            let dz = cam.position.z - z;
            let distance = dx.hypot(dy).hypot(dz).max(0.001);
            let badge = v(
                x + dx * 0.48 / distance,
                y + dy * 0.48 / distance,
                z + dz * 0.48 / distance,
            );
            r::DrawBillboardRec(
                cam,
                texture,
                r::Rectangle {
                    x: if s.kind == SupplyKind::Awakening {
                        0.
                    } else {
                        96.
                    },
                    y: 0.,
                    width: 96.,
                    height: 96.,
                },
                badge,
                r::Vector2 { x: 0.73, y: 0.73 },
                color(0xffffff),
            );
        }
    }
    for bot in bots.iter().filter(|b| b.alive()) {
        let Some(pickup) = bot.supply_pickup else {
            continue;
        };
        let age = pickup.age(tick, alpha);
        if age >= 0.95 {
            continue;
        }
        let f = age / 0.95;
        let [x, y, z] =
            std::array::from_fn(|k| bot.old[k] + ([bot.x, bot.y, bot.z][k] - bot.old[k]) * alpha);
        let hue = pickup.kind.color();
        unsafe {
            r::DrawCircle3D(
                v(x, y + 0.16 + f * 1.35, z),
                0.48 + f * 0.56,
                v(1., 0., 0.),
                90.,
                tint(hue, 1. - f),
            );
            for i in 0..6 {
                let a = i as f32 * TAU / 6. + f * 1.2;
                let p = v(x + a.cos() * 0.64, y + f * 1.6, z + a.sin() * 0.64);
                r::DrawLine3D(p, v(p.x, p.y + (1. - f) * 0.48, p.z), tint(hue, 1. - f));
            }
        }
    }
}

pub(super) fn markers(b: &Battle, cam: r::Camera3D, alpha: f32) {
    if b.supplies.is_empty() {
        return;
    }
    let width = unsafe { r::GetScreenWidth() };
    let height = unsafe { r::GetScreenHeight() };
    let scale = height as f32 / 480.;
    let project = |p: [f32; 3]| unsafe { r::GetWorldToScreen(v(p[0], p[1], p[2]), cam) };
    for &s in &b.supplies {
        let [x, y, z] = s.position(b.tick, alpha - 1.);
        let dx = x - cam.position.x;
        let dz = z - cam.position.z;
        let ahead = dx * (cam.target.x - cam.position.x) + dz * (cam.target.z - cam.position.z);
        let mut p = project([x, y + if s.landed(b.tick) { 0.68 } else { 2.03 }, z]);
        if ahead < 0. {
            p.x = if dx * (cam.target.z - cam.position.z) - dz * (cam.target.x - cam.position.x)
                > 0.
            {
                0.
            } else {
                width as f32
            };
            p.y = height as f32 * 0.5;
        }
        let x = p.x.clamp(16. * scale, width as f32 - 16. * scale);
        let y = p.y.clamp(105. * scale, height as f32 - 146. * scale);
        let pt = |dx: f32, dy: f32| r::Vector2 {
            x: x + dx * scale,
            y: y + dy * scale,
        };
        let hue = color(s.kind.color());
        let stroke = |a: (f32, f32), b: (f32, f32)| unsafe {
            r::DrawLineEx(pt(a.0, a.1), pt(b.0, b.1), 1.8 * scale, hue);
        };
        unsafe {
            r::DrawPoly(pt(0., 0.), 4, 10. * scale, 0., color(0x1f3031));
            r::DrawPolyLinesEx(pt(0., 0.), 4, 10. * scale, 0., 1.4 * scale, hue);
        }
        match s.kind {
            SupplyKind::Awakening => {
                stroke((1., -5.), (-2., 0.));
                stroke((-2., 0.), (2., 0.));
                stroke((2., 0.), (-1., 5.));
            }
            SupplyKind::Repair => {
                stroke((0., -4.), (0., 4.));
                stroke((-4., 0.), (4., 0.));
            }
        }
    }
}

use super::{Brush, P, TAU, add, polar};
use mech_designer::{
    parts::BurstKind,
    sim::{BURST_DURATION, Bot, DT},
};

pub(crate) fn hue(kind: BurstKind) -> u32 {
    match kind {
        BurstKind::Mobility => 0x62ffcb,
        BurstKind::Shooting => 0xffd06a,
        BurstKind::Raging => 0xff635f,
    }
}

const RELEASE: f32 = 0.42;
const WHITE: u32 = 0xfff9df;

struct Surge {
    age: f32,
    fade: f32,
    ignition: f32,
    color: u32,
}

fn surge(bot: &Bot, alpha: f32) -> Option<Surge> {
    if !bot.alive() || bot.burst <= 0. {
        return None;
    }
    let remaining = (bot.burst - alpha * DT).max(0.);
    let age = (BURST_DURATION - remaining).max(0.);
    Some(Surge {
        age,
        fade: (remaining / 0.3).min(1.),
        ignition: (1. - age / RELEASE).max(0.),
        color: hue(bot.burst_kind()),
    })
}

pub(crate) fn armor(bot: &Bot, alpha: f32) -> [f32; 4] {
    let Some(s) = surge(bot, alpha) else {
        return [0.; 4];
    };
    let flare = s.ignition.powi(3);
    let rgb = [16, 8, 0].map(|bit| {
        let channel = ((s.color >> bit) & 255) as f32 / 255.;
        channel + (1. - channel) * flare * 0.68
    });
    let hum = 0.43 + 0.045 * (s.age * TAU * 1.25).sin();
    [rgb[0], rgb[1], rgb[2], (hum + (1. - hum) * flare) * s.fade]
}

pub(super) fn geometry(pen: &mut Brush, bot: &Bot, alpha: f32) {
    let Some(s) = surge(bot, alpha) else { return };
    let [x, y, z] =
        std::array::from_fn(|i| bot.old[i] + ([bot.x, bot.y, bot.z][i] - bot.old[i]) * alpha);
    let p = [x, y, z];
    if s.ignition > 0. {
        // The release stays at the trigger point when the unit moves away.
        let origin = add(bot.burst_origin, [0., 0.055, 0.]);
        let t = 1. - s.ignition;
        let radial = 0.64 + 1.53 * (1. - s.ignition.powi(2));
        pen.arc(
            origin,
            radial,
            0.075 - 0.041 * t,
            0.,
            TAU,
            36,
            s.color,
            s.ignition * 0.93,
        );
        pen.arc(
            origin,
            radial * 0.79,
            0.025,
            0.,
            TAU,
            24,
            WHITE,
            s.ignition.powi(2) * 0.80,
        );
        for i in 0..14 {
            let a = i as f32 * TAU / 14.;
            let mult = 0.76 + ((i * 7 + 2) % 9) as f32 * 0.045;
            let head = polar(
                origin,
                0.43 + 1.53 * t * mult,
                a,
                0.34 + (i % 4) as f32 * 0.19 + 0.45 * t,
            );
            let tail = polar(
                origin,
                0.30 + 0.91 * t * mult,
                a,
                0.35 + (i % 4) as f32 * 0.12 + 0.23 * t,
            );
            pen.ribbon(
                tail,
                head,
                0.036 * s.ignition,
                0.003,
                if i % 3 == 0 { WHITE } else { s.color },
                s.ignition * 0.92,
            );
        }
    }

    // Sparse, persistent charge: short arcs and rising sparks keep the unit readable.
    let fast = bot.vx.hypot(bot.vz) > 5. || bot.vy > 1.5;
    let rot = s.age * 2.8 + bot.yaw;
    for i in 0..3 {
        let a = rot + i as f32 * TAU / 3.;
        pen.arc(
            add(p, [0., 0.083, 0.]),
            0.64,
            0.031,
            a,
            0.80,
            6,
            s.color,
            s.fade * 0.73,
        );
    }
    for i in 0..8 {
        let rise = (s.age * 1.47 + i as f32 * 0.371).fract();
        let a = rot * 0.55 + i as f32 * 2.40;
        let strength = 4. * rise * (1. - rise) * s.fade;
        let head = polar(p, 0.34 + 0.14 * rise, a, 0.11 + 1.10 * rise);
        let bend = polar(p, 0.42 + 0.14 * rise, a + 0.17, 0.04 + 1.09 * rise);
        let tail = add(
            bend,
            [
                -bot.vx * 0.026,
                if fast { -0.17 } else { -0.067 },
                -bot.vz * 0.026,
            ],
        );
        pen.ribbon(head, bend, 0.005, 0.017, WHITE, strength * 0.88);
        pen.ribbon(bend, tail, 0.019, 0.001, s.color, strength * 0.75);
    }
}

pub(super) fn flash(bot: &Bot, alpha: f32) -> Option<(P, f32, u32, f32)> {
    let s = surge(bot, alpha)?;
    (s.ignition > 0.).then(|| {
        (
            add(bot.burst_origin, [0., 0.61, 0.]),
            1.39 + (1. - s.ignition) * 0.80,
            s.color,
            s.ignition.powi(2) * 0.86,
        )
    })
}

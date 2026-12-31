use super::{arena, cam, v};
use crate::pose::{Pose, Victory};
use mech_designer::{
    flow::{
        Finish, VICTORY_TICKS,
        replay::{Angle, Moment, ReplayFrame},
    },
    sim::{Battle, Bot, Outcome},
};
use raylib_sys as r;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) fn replay_camera(
    map: usize,
    shot: &Finish,
    frame: &ReplayFrame,
    fraction: f32,
    moment: Moment,
) -> r::Camera3D {
    let hit = shot.impact.unwrap();
    let (owner, victim) = hit.pair.unwrap();
    let a = frame.position(owner, fraction);
    let b = frame.position(victim, fraction);
    let span = (b[0] - a[0]).hypot(b[2] - a[2]);
    let heading = if span > 0.2 {
        (b[0] - a[0]).atan2(b[2] - a[2])
    } else {
        hit.dir[0].atan2(hit.dir[2])
    };
    let side = moment.angle == Angle::Side;
    let weight = if side {
        (3.4 / span.max(0.1)).min(0.5)
    } else {
        (0.6 / span.max(0.1)).min(0.34)
    };
    let look = [
        b[0] + (a[0] - b[0]) * weight,
        b[1] + (a[1] - b[1]) * weight
            + if side {
                0.62
            } else {
                0.59 - fall_progress(moment.offset) * 0.28
            },
        b[2] + (a[2] - b[2]) * weight,
    ];
    let radius = if side {
        (2.50 + span.min(7.) * 0.56).min(6.5)
    } else {
        2.55
    };
    let lens = if side { 46. } else { 40. };
    let offsets = if side {
        [1.38, -1.38, 0.96, -0.96]
    } else {
        [-2.28, 2.28, -0.70, 0.70]
    };
    let target = v(look[0], look[1], look[2]);
    for rise in [if side { 1.18 } else { 0.46 }, 1.62, 2.50] {
        for angle in offsets {
            let (s, c) = (heading + angle).sin_cos();
            let eye = [look[0] + s * radius, look[1] + rise, look[2] + c * radius];
            if arena::clear(map, look, eye) {
                return cam(v(eye[0], eye[1], eye[2]), target, lens);
            }
        }
    }
    cam(v(look[0] + 0.4, look[1] + 3.1, look[2] - 0.7), target, 47.)
}

pub(super) fn camera(b: &Battle, shot: &Finish) -> r::Camera3D {
    let hero = &b.bots[shot.hero];
    let motion = ease(shot.pose_ticks() / VICTORY_TICKS as f32);
    let stance = pose(b, hero, shot);
    let eye = if hero.d.parts[1] == 4 { 0.48 } else { 0.55 };
    let look = [
        hero.x,
        height(b, hero, shot) + eye + stance.lift.max(0.) * 0.8,
        hero.z,
    ];
    let placement = |offset: f32, rise: f32, progress: f32| {
        let (s, c) = (hero.yaw + offset + 0.62 * progress).sin_cos();
        let radius = 2.93 - progress * 0.38;
        [
            look[0] + s * radius,
            look[1] + rise - 0.36 * progress,
            look[2] + c * radius,
        ]
    };
    let mut camera = None;
    for rise in [0.47, 0.90, 1.44] {
        for angle in [-0.96, 0.86, -1.75, 1.90, std::f32::consts::PI] {
            if [0., 0.25, 0.5, 0.75, 1.]
                .into_iter()
                .all(|t| arena::clear(b.cover.layout(b.map), look, placement(angle, rise, t)))
                && arena::clear(b.cover.layout(b.map), look, placement(angle, rise, motion))
            {
                camera = Some(placement(angle, rise, motion));
                break;
            }
        }
        if camera.is_some() {
            break;
        }
    }
    let [x, h, z] = camera.unwrap_or([look[0] - 0.20, look[1] + 2.2, look[2] - 0.25]);
    cam(v(x, h, z), v(look[0], look[1], look[2]), 39.)
}

pub(super) fn height(b: &Battle, bot: &Bot, shot: &Finish) -> f32 {
    let floor = arena::floor(b.cover.layout(b.map), bot.x, bot.z, bot.y);
    bot.y + (floor - bot.y) * ease(shot.pose_ticks() / 21.)
}

pub(super) fn fall_progress(offset: f32) -> f32 {
    ease(offset / 14.)
}

pub(super) fn down(offset: f32) -> Pose {
    let fall = 0.10 + 0.89 * fall_progress(offset);
    Pose {
        pitch: fall,
        fall,
        lift: -fall * 0.12,
        hips: [0.12, -0.17],
        knees: [0.17, 0.27],
        shoulders: [-0.50, 0.34],
        elbows: [-0.30, -0.36],
        ..Pose::default()
    }
}

pub(super) fn pose(b: &Battle, bot: &Bot, shot: &Finish) -> Pose {
    if !bot.alive() {
        return down(14.);
    }
    if b.outcome == Some(Outcome::Draw) {
        return Pose::default();
    }
    Victory::for_bot(bot).pose(bot.d.parts[1] as usize, shot.pose_ticks())
}

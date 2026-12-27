use super::{arena, cam, v};
use crate::pose::Pose;
use mech_designer::{
    flow::{FINISH_TICKS, Finish, IMPACT_SHOT_TICKS},
    sim::{Battle, Bot},
};
use raylib_sys as r;

pub(super) fn subject(shot: &Finish) -> (usize, bool) {
    if shot.ticks < IMPACT_SHOT_TICKS {
        if let Some((_, victim)) = shot.impact.and_then(|hit| hit.pair) {
            return (victim, true);
        }
    }
    (shot.hero, false)
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) fn camera(b: &Battle, shot: &Finish) -> r::Camera3D {
    let (id, impact) = subject(shot);
    let hero = &b.bots[id];
    let motion = if impact {
        ease(shot.ticks as f32 / IMPACT_SHOT_TICKS as f32)
    } else {
        ease(
            (shot.ticks.saturating_sub(IMPACT_SHOT_TICKS)) as f32
                / (FINISH_TICKS - IMPACT_SHOT_TICKS) as f32,
        )
    };
    let look = [
        hero.x,
        height(b, hero, shot, impact) + if impact { 0.59 } else { 0.51 },
        hero.z,
    ];
    let placement = |offset: f32, rise: f32, progress: f32| {
        let (s, c) = (hero.yaw + offset + 0.25 * progress).sin_cos();
        let radius = if impact {
            2.12 + progress * 0.12
        } else {
            2.37 - progress * 0.32
        };
        [look[0] + s * radius, look[1] + rise, look[2] + c * radius]
    };
    let mut camera = None;
    for rise in [0.47, 0.90, 1.44] {
        for angle in [-0.83, 0.86, -1.75, 1.90, 3.14] {
            if [0., 0.5, 1.]
                .into_iter()
                .all(|t| arena::clear(b.map, look, placement(angle, rise, t)))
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
    cam(
        v(x, h, z),
        v(look[0], look[1], look[2]),
        if impact { 42. } else { 39. },
    )
}

pub(super) fn height(b: &Battle, bot: &Bot, shot: &Finish, impact: bool) -> f32 {
    let floor = arena::floor(b.map, bot.x, bot.z, bot.y);
    let time = shot.ticks.saturating_sub(IMPACT_SHOT_TICKS) as f32;
    if impact {
        bot.y
    } else {
        bot.y + (floor - bot.y) * ease(time / 34.)
    }
}

pub(super) fn pose(bot: &Bot, shot: &Finish, impact: bool) -> Pose {
    if impact || !bot.alive() {
        let fall = 0.20 + 0.79 * ease(shot.ticks as f32 / 24.);
        return Pose {
            pitch: fall,
            fall,
            lift: -fall * 0.12,
            hips: [0.12, -0.17],
            knees: [0.17, 0.27],
            shoulders: [-0.50, 0.34],
            elbows: [-0.30, -0.36],
            ..Pose::default()
        };
    }
    let t = shot.ticks.saturating_sub(IMPACT_SHOT_TICKS) as f32;
    crate::pose::victory(bot, ease(t / 33.), ease((t - 20.) / 23.))
}

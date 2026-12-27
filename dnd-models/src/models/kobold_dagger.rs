//! Kobold (dagger) (#55), Small, 25 mm base: a kobold in a crouched lunge, left foot driven forward and the right leg
//! pushing off behind, body low and leaning in, a crude notched dagger thrust forward and up in the right hand and a
//! second held reversed, tip down, in the left. Ragged loincloth on a rope belt and a cross-body strap with a sheath
//! at the hip. Digitigrade legs with clawed toes and dewclaws, and a long tail stretched back for balance with its
//! tip on the base. Head, scales, claws and tail from the shared kobold kit (`kobold.py`). Earth base.
use crate::geom::{linspace, v, Pair, UP, V3};
use crate::kits::kobold::Stance;
use crate::kits::{biped, kobold};
use crate::sdf::Sphere;
use crate::{Built, Cfg, Result};

/// Radius of the dagger grips.
fn r_grip(cfg: &Cfg) -> f64 {
    cfg.r_haft(0.4)
}

/// Middle of each hand's grip above the base top, direction of its blade, back of the hand, elbow.
fn hands() -> Pair<(V3, V3, V3, V3)> {
    Pair([
        (v(-2.1, -4.3, 11.6), v(0.15, -1.0, 0.55).unit(), v(-1.0, 0.0, 0.3).unit(), v(-2.9, -1.7, 9.7)),
        (v(2.45, -2.9, 7.7), v(0.15, 0.25, -1.0).unit(), v(1.0, -0.3, 0.1).unit(), v(2.85, -0.7, 8.7)),
    ])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 55_u64;
    let hands = hands();
    let arms = hands.0.map(|(c, ax, out, elbow)| (elbow, c + out.perp(ax) * (r_grip(cfg) + 0.5) + (elbow - c).unit() * 0.75));
    let stance = Stance {
        pelvis: v(0.0, 0.45, 7.1),
        lean: 35.0,
        head: v(0.0, -4.65, 14.25),
        head_rot: v(0.0, 0.0, -10.0),
        legs: Pair([
            [v(-1.1, 0.5, 6.8), v(-1.55, 0.95, 4.2), v(-1.65, 3.6, 2.25), v(-1.75, 2.95, 0.45)],
            [v(1.1, 0.45, 6.8), v(1.65, -2.6, 4.6), v(1.6, -1.15, 2.05), v(1.7, -2.55, 0.45)],
        ]),
        feet: Pair([v(-0.3, -1.0, 0.0), v(0.1, -1.0, 0.0)]),
        arms: Pair(arms),
        tail: vec![v(0.0, 2.7, 5.7), v(0.1, 4.7, 3.7), v(-0.7, 6.4, 1.5), v(-1.8, 7.5, 0.5), v(-3.3, 7.7, 0.45)],
        top: 22.0,
    };
    kobold::build_figure(cfg, &stance, seed, |f, body| {
        kobold::loincloth(cfg, f, body.trunk(v(0.0, 0.0, 0.3))[2], seed, body.pelvis[1] + 0.1, 0.7);
        let tor = |x: f64, y: f64, z: f64| body.trunk(v(x, y, z));
        // cross-body strap from the right shoulder to the left hip, with a sheath
        let (a0, a1) = (tor(-1.4, -0.4, 3.9), tor(1.2, -0.6, 0.9));
        let (b0, b1) = (tor(-1.3, 0.8, 3.9), tor(1.1, 1.1, 0.9));
        let front = linspace(0.0, 1.0, 8).map(|t| (a0.lerp(a1, t) + v(0.0, 1.2, 0.0), v(0.0, -1.0, 0.2)));
        let rear = linspace(1.0, 0.0, 8).map(|t| (b0.lerp(b1, t) + v(0.0, -1.2, 0.0), v(0.0, 1.0, 0.2)));
        let points = biped::rays_points(f, &front.chain(rear).collect::<Vec<_>>(), 0.0, 4.0);
        biped::strap(cfg, f, &points, 0.6, 0.25, 0.08, false, 0, 0.28);
        // empty sheath at the left hip
        if let Some(sc) = f.surface_point(tor(0.6, 0.2, 0.4), v(1.0, -0.2, -0.1), 4.0) {
            let top = sc + v(0.35, 0.0, 0.2);
            let end = top + v(0.2, 0.6, -1.0).unit() * 2.4;
            biped::tube(f, &[top, end], &cfg.choose([0.42, 0.3], [0.62, 0.52]), 0.08, false);
            f.add(Sphere(end, cfg.pick(0.33, 0.55)), 0.05);
        }
        for sx in [-1.0, 1.0] {
            let (c, ax, out, _) = hands[sx];
            let c = body.up(c);
            let flat = if ax[2].abs() < 0.9 { ax.cross(UP) } else { v(1.0, 0.0, 0.0) };
            kobold::crude_dagger(cfg, f, c, ax, flat, if sx < 0.0 { 3.0 } else { 2.6 }, seed.wrapping_add_signed(sx as i64));
            kobold::wrap_grip(cfg, f, c, ax, out, r_grip(cfg), 0.9, sx);
        }
        for sx in [-1.0, 1.0] {
            kobold::wrist_wrap(cfg, f, body.arms[sx][1], body.arms[sx][2]);
        }
    })
}

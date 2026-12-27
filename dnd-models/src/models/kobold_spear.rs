//! Kobold (spear) (#54), Small, 25 mm base: a kobold on guard in a crouch, knees bent over its digitigrade feet and
//! torso pitched forward, counterbalanced by its tail lying along the base; head up on a short S-curved neck and
//! turned a little to its left. The right hand grips a forged spear planted upright beside it (leaf blade with a
//! midrib, socket, rawhide lashing, a crooked shaft with grain and knots, a bone fetish); the left claw is raised in
//! front of the chest, fingers splayed and hooked. A necklace of fangs, a ragged hide loincloth on a rope belt and a
//! hide wrap on the spear arm. Body, head, scales, claws and tail from the shared kobold kit (`kobold.py`). Earth
//! base.
use crate::geom::{v, Pair, V3};
use crate::kits::kobold;
use crate::kits::kobold::Stance;
use crate::{Built, Cfg, Result};

/// Butt of the spear (the sorcerer's staff stands in its place), above the base top.
pub const BUTT: V3 = v(-3.1, -2.3, 0.3);
/// Mouth of the spear head's socket.
const SOCKET: V3 = v(-2.8, -3.1, 19.0);

/// Middle of the right hand's grip.
pub fn grip() -> V3 {
    BUTT + (SOCKET - BUTT) * ((8.9 - BUTT[2]) / (SOCKET[2] - BUTT[2]))
}

/// Back of the right hand.
pub fn back() -> V3 {
    v(-1.0, 0.35, 0.0).unit()
}

pub fn stance(cfg: &Cfg) -> Stance {
    let g = grip();
    let elbow = v(-2.75, -0.6, 7.9);
    let wrist = g + back() * (cfg.r_haft(0.42) + 0.5) + (elbow - g).unit() * 0.75;
    Stance {
        pelvis: v(0.0, 0.3, 6.4),
        lean: 34.0,
        head: v(0.0, -4.25, 13.95),
        head_rot: v(4.0, 0.0, 12.0),
        legs: Pair([
            [v(-1.1, 0.45, 6.15), v(-1.7, -1.6, 3.95), v(-1.75, 1.3, 1.95), v(-1.85, 0.0, 0.45)],
            [v(1.1, 0.45, 6.15), v(1.7, -2.0, 4.1), v(1.65, 0.5, 1.85), v(1.75, -0.85, 0.45)],
        ]),
        feet: Pair([v(-0.25, -1.0, 0.0), v(0.2, -1.0, 0.0)]),
        arms: Pair([(elbow, wrist), (v(2.85, -1.0, 8.1), v(2.7, -3.1, 9.5))]),
        tail: [(0.1, 3.0, 4.6), (0.6, 4.6, 2.0), (1.5, 5.9, 0.95), (3.0, 6.8, 0.7), (4.7, 6.6, 0.55), (6.0, 5.5, 0.45)]
            .map(|(x, y, z)| v(x, y, z))
            .to_vec(),
        top: 24.5,
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 54;
    kobold::build_figure(cfg, &stance(cfg), seed, |f, body| {
        kobold::loincloth(cfg, f, body.trunk(v(0.0, 0.0, 0.3))[2], seed, body.pelvis[1] + 0.1, 0.7);
        let (n0, n1) = body.neck;
        kobold::tooth_necklace(cfg, f, n0 + (n1 - n0) * 0.12, n1 - n0, v(0.0, -1.0, -0.3), 5, seed);
        let (butt, socket) = (body.up(BUTT), body.up(SOCKET));
        kobold::forged_spear(cfg, f, butt, socket, seed);
        kobold::wrap_grip(cfg, f, body.up(grip()), (socket - butt).unit(), back(), cfg.r_haft(0.42), 0.85, -1.0);
        let [_, elbow, wrist] = body.arms[1.0];
        let fwd = (wrist - elbow).unit() + v(-0.1, 0.0, 0.15);
        kobold::alert_claw(cfg, f, wrist, fwd, v(0.3, -0.2, -1.0), cfg.pick(1.05, 1.25), 0.6, 1.3);
        // hide wrap on the spear arm
        kobold::wrist_wrap(cfg, f, body.arms[-1.0][1], body.arms[-1.0][2]);
    })
}

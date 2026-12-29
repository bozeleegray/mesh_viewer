//! Adult White Dragon (#1042), Huge, on the 50 mm base: `kits::great_dragon` with the white dragon's head. It stands on the ice with a
//! forefoot on a block in which a warrior is frozen; the sled of the expedition lies before it.
use crate::bases::Style;
use crate::geom::{rot, v, UP, V3};
use crate::kits::bones::{bone, plain_skull};
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_lairs::{cask, ice_spike, shield, snow};
use crate::kits::folk::{face, hoop, Mouth};
use crate::kits::great_dragon::{adult_pose, build as dragon, up, ADULT};
use crate::kits::place::{frame, Local};
use crate::sdf::{add, rod, Func, Op};
use crate::{Built, Cfg, Result};

/// Block of ice under the foot. Face, helmet and sword arm of the warrior stand out of its front.
fn frozen(cfg: &Cfg) -> Vec<Op> {
    let f = |p: V3| {
        let q = p - up(-5.4, -8.1, 0.0);
        let (x, y) = (q[0].abs(), q[1].abs());
        let side = y.max(0.5 * y + 0.866 * x) - (2.95 - 0.06 * q[2]);
        // broken edges and flaws
        let flaw = 0.1 * (1.7 * q[2] + 2.0 * q[0]).sin();
        (0.9 * side + flaw).max(q[2] - 5.6).max(0.7 * (side + q[2] - 5.6) + 0.25)
    };
    let mut o = vec![add(Func(f, up(-9.4, -11.4, -0.5), up(-1.4, -4.8, 5.7)), 0.0)];
    let l = Local::new(up(-5.5, -9.9, 2.0), rot(-6.0, 0.0, -6.0), 0.74);
    o.extend(face(cfg, &l, Mouth::Grit, (0.0, 0.1), (0.3, 0.45), 0.4));
    // helmet with a nose guard
    o.push(add(l.ell([0.0, 0.1, 1.05], [2.1, 2.3, 1.5]), 0.05));
    o.push(add(hoop(l.p(0.0, 0.1, 0.75), l.dir(0.0, 0.0, 1.0), 2.12 * l.s, 0.34), 0.05));
    o.push(add(l.cone([0.0, -2.3, 0.8], [0.0, -2.6, -0.5], 0.4, 0.4), 0.05));
    // fist and hilt on his left
    let h = Local::new(up(-2.9, -9.9, 2.2), rot(12.0, 24.0, 0.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [0.85, 0.8, 0.75]), 0.1));
    for z in [-0.42, 0.0, 0.42] {
        o.push(add(h.cone([-0.4, -0.7, z], [0.6, -0.6, z], 0.3, 0.3), 0.06));
    }
    o.push(add(h.cone([0.0, 0.0, -1.5], [0.0, 0.0, 1.3], 0.42, 0.42), 0.05));
    o.push(add(h.sphere([0.0, 0.0, -1.75], 0.6), 0.05));
    o.push(add(h.cone([-1.4, 0.0, 1.3], [1.4, 0.0, 1.3], 0.42, 0.42), 0.05));
    o
}

/// Sled with bent runners and a cask still tied to it.
fn sled(cfg: &Cfg) -> Vec<Op> {
    let l = Local::new(up(5.8, -14.0, 0.4), rot(0.0, 7.0, 16.0), 1.0);
    let r = cfg.r_haft(0.46);
    let mut o = Vec::new();
    for s in [-1.7, 1.7] {
        o.push(add(l.tube(&[[4.4, s, 0.2], [0.0, s, 0.2], [-3.6, s, 0.2], [-4.9, s, 1.1], [-4.7, s, 2.3], [-3.8, s, 2.6]], &[r]), 0.08));
        for x in [-2.6, 0.4, 3.4] {
            o.push(add(l.cone([x, s, 0.2], [x, s, 1.3], 0.42, 0.42), 0.08));
        }
    }
    o.push(add(l.cone([-3.8, -1.7, 2.6], [-3.8, 1.7, 2.6], r, r), 0.08));
    for (i, x) in [-2.8, -1.5, -0.2, 1.1, 2.4, 3.7].into_iter().enumerate() {
        if i != 4 {
            // one slat is missing
            o.push(add(l.cuboid([x, 0.0, 1.35], [0.5, 2.15, cfg.pick(0.32, 0.45)], 0.1), 0.04));
        }
    }
    o.extend(cask(l.p(-2.3, 0.0, 2.95), l.p(1.6, 0.0, 2.95), 1.2));
    for x in [-1.2, 0.5] {
        o.push(add(l.tube(&[[x, -1.9, 1.5], [x, -1.4, 3.6], [x, 0.0, 4.5], [x, 1.4, 3.6], [x, 1.9, 1.5]], &[r]), 0.06));
    }
    o
}

fn ice(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![snow(ADULT, 10434)];
    for (x, y, d, len, r) in [
        (-12.4, 8.8, v(-0.12, 0.1, 1.0), 11.0, 1.6),
        (-14.2, 7.0, v(-0.3, -0.05, 1.0), 7.6, 1.2),
        (-10.6, 10.6, v(0.12, 0.34, 1.0), 8.4, 1.3),
        (-13.6, 10.6, v(-0.3, 0.4, 1.0), 5.6, 1.0),
        (-11.2, 7.0, v(0.3, -0.3, 1.0), 5.0, 1.0),
        (-15.4, 1.4, v(-0.1, -0.2, 1.0), 6.0, 1.2),
        (-14.2, 0.0, v(0.35, -0.3, 1.0), 3.8, 0.9),
    ] {
        o.push(ice_spike(cfg, up(x, y, -0.3), d, len, r, 17.0 * x));
    }
    o.extend(shield(&Local::new(up(-12.6, -6.6, 1.3), frame(v(-0.6, -0.4, 0.7), UP), 1.0), 2.3));
    o.push(add(rod(up(-12.4, -11.0, 0.2), up(-8.6, -14.8, 1.4), cfg.r_haft(0.45)), 0.08)); // spear shaft
    for (x, y, s, t) in [(-5.4, -15.4, 0.6, -8.0), (11.8, -7.4, 0.58, 58.0)] {
        o.extend(plain_skull(cfg, up(x, y, 1.1), rot(-12.0, 9.0, t), s, None));
    }
    o.extend(bone(cfg, up(-3.4, -13.6, 0.9), up(-0.6, -15.2, 0.9), 0.45, 0.8));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = ice(cfg);
    scene.extend(frozen(cfg));
    scene.extend(sled(cfg));
    let mut pose = adult_pose();
    pose.head.1 = [18.0, 10.0];
    pose.head.2 = 32.0;
    dragon(cfg, Color::White, 10433, &pose, Style::Rocky, &scene, &[])
}

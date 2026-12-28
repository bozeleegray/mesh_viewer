//! Goblin: Small, with a wide head (a heavy brow, a wide jaw and muzzle with a broad nose and a wide mouth with two small
//! fangs, deep-set eyes) and big, long, notched ears out to the sides; long arms and big hands and feet.
use super::beasthead::fixed_skull;
use crate::Cfg;
use crate::geom::{M3, V3, linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::common;
use crate::kits::folk::Union;
use crate::kits::prims::Diff;
use crate::sdf::{Cone, Ellipsoid, Local, Op, Prim, Sphere, add, sub};

const BODY: Body = Body {
    scale: 0.72,
    head_scale: 1.4,
    torso_mul: 0.92,
    leg_mul: 0.9,
    arm_mul: 1.1,
    bulk: 0.92,
    hand_mul: 1.15,
    foot_mul: 1.15,
    ankle: 1.3,
    ..Body::HUMAN
};

pub const RACE: Race = race("goblin", BODY, || Box::new(Kit));

/// Center and radii of the cranium, wider than that of the goblin boss.
const CRANIUM: (V3, V3) = (v(0.0, 0.25, 0.3), v(2.2, 2.0, 1.85));

/// What goblins and boggarts share. The head keeps its size on both.
pub const fn race(key: &'static str, body: Body, kit: fn() -> Box<dyn RaceKit>) -> Race {
    Race {
        body,
        flags: &["muzzle"],
        headgear: &["skullcap", "hat", "cap", "circlet", "goggles", "none"],
        skull: fixed_skull(&body, CRANIUM, [0.0, 0.05, -0.15]),
        ..Race::new(key, kit)
    }
}

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, _cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        head_ops(cfg, hero, -1.0, 0.0)
    }
}

/// The head of `detailed/goblin.py` without what is too thin at this size: the needle teeth (two blunt lower fangs
/// instead), the hollow mouth (a grooved line) and the tapering tip of the nose. `torn` is the side whose ear is notched;
/// `droop` lowers the tip of the right ear.
pub fn head_ops(cfg: &Cfg, hero: &Hero, torn: f64, droop: f64) -> (Vec<Op>, Vec<Op>, Local) {
    let l = Local { c: hero.ph(v(0.0, 0.05, -0.15)), r: hero.rh, s: 1.0 };
    let p = |x: f64, y: f64, z: f64| l.p(v(x, y, z));
    let e = |q: V3, r: V3| l.ball(q, r);
    let mut body = vec![
        add(e(CRANIUM.0, CRANIUM.1), 0.0),
        add(e(v(0.0, -1.55, 0.5), v(1.7, 0.55, 0.45)), 0.3),   // heavy brow
        add(e(v(0.0, -1.1, -1.05), v(1.6, 1.1, 0.85)), 0.5),   // wide jaw and muzzle
        add(e(v(0.0, -1.55, -1.75), v(0.6, 0.5, 0.4)), 0.35),  // pointed chin
    ];
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 1.15, -1.25, -0.45), v(0.75, 0.7, 0.55)), 0.3)); // cheekbones
        body.push(add(e(v(sx * 1.3, -0.8, -1.1), v(0.5, 0.6, 0.45)), 0.3)); // hinge of the jaw
    }
    let mut det = vec![
        add(Cone(p(0.0, -1.95, 0.2), p(0.0, -2.85, -0.35), 0.45, 0.24), 0.2), // bridge of the hooked nose
        add(Sphere(p(0.0, -2.62, -0.72), 0.25), 0.12),
    ];
    for sx in [-1.0, 1.0] {
        det.push(add(Sphere(p(sx * 0.33, -2.25, -0.5), 0.27), 0.12)); // nostril wings
        det.push(sub(Sphere(p(sx * 0.33, -2.35, -0.72), 0.11), 0.05)); // nostrils
        det.push(sub(Sphere(p(sx * 0.78, -1.72, 0.05), 0.46), 0.1)); // eye sockets
        det.push(add(Sphere(p(sx * 0.78, -1.55, 0.02), 0.36), 0.03)); // big eyes
        if !cfg.fdm {
            det.push(sub(Sphere(p(sx * 0.72, -1.9, 0.0), 0.1), 0.03)); // pupils
            det.push(add(e(v(sx * 0.8, -1.66, 0.32), v(0.5, 0.24, 0.2)), 0.06)); // upper lids
            det.push(add(e(v(sx * 0.8, -1.64, -0.27), v(0.42, 0.2, 0.15)), 0.06)); // lower lids
            det.push(sub(Cone(p(sx * 0.55, -2.05, -0.55), p(sx * 1.3, -1.65, -0.82), 0.06, 0.06), 0.04)); // grin lines
        }
    }
    for sx in [-1.0, 1.0] {
        det.push(add(Sphere(p(sx * 1.3 * 1.02, -1.55, -0.72), 0.2), 0.1)); // corners of the mouth pulled up
    }
    if cfg.fdm {
        // the teeth are thick enough here to stay
        let r = |r: f64| cfg.r_feature(r);
        for (i, u) in linspace(-1.0, 1.0, 4).enumerate() {
            let (x, u2) = (u * 1.3 * 0.86, (u * 0.86).powi(2));
            let (y, z) = (-2.02 + 0.5 * u2, -1.05 + 0.35 * u2);
            let long = if i == 1 || i == 2 { 0.42 } else { 0.32 }; // the canines
            det.push(add(Cone(p(x, y + 0.08, z + 0.34), p(x, y - 0.02, z + 0.34 - long), r(0.17), r(0.12)), 0.03));
            det.push(add(Cone(p(x, y + 0.12, z - 0.34), p(x, y + 0.02, z - 0.04), r(0.16), r(0.12)), 0.03));
        }
    } else {
        for z in [0.85, 1.02] {
            det.push(sub(Cone(p(-0.7, -1.95, z), p(0.7, -1.95, z), 0.05, 0.05), 0.04)); // creases of the forehead
        }
    }
    det.push(add(Cone(p(0.0, -2.8, -0.35), p(0.0, -2.65, -0.8), 0.32, 0.3), 0.12)); // blunt tip of the nose
    det.push(sub(Cone(p(-0.95, -1.95, -0.95), p(0.95, -1.95, -0.95), 0.1, 0.1), 0.05)); // mouth
    for sx in [-1.0, 1.0] {
        det.push(add(Cone(p(sx * 0.62, -1.8, -1.35), p(sx * 0.68, -1.95, -0.85), 0.32, 0.3), 0.05)); // lower fang
    }
    for sx in [-1.0, 1.0] {
        det.extend(ear_ops(cfg, l, sx, if sx < 0.0 { droop } else { 0.0 }, sx == torn));
    }
    (body, det, l)
}

/// Large bat-like ear as a solid leaf: a flat lobe with a rolled rim, drawn out to a blunt, drooping point, its front only
/// shallowly dished. `notch` nicks the rim.
fn ear_ops(cfg: &Cfg, l: Local, sx: f64, droop: f64, notch: bool) -> Vec<Op> {
    let (root, tip) = (l.p(v(sx * 1.95, 0.2, 0.15)), l.p(v(sx * 5.75, 0.9, 1.7 - droop)));
    let ax = (tip - root).unit();
    let fwd = l.r * v(0.0, -1.0, 0.0);
    let n = (fwd - ax * fwd.dot(ax)).unit();
    let w = n.cross(ax);
    let w = if w.dot(l.r * v(0.0, 0.0, 1.0)) < 0.0 { -w } else { w };
    let m = M3([ax, w, n]);
    let c = root + ax * 1.45 + w * 0.1;
    let thick = 0.48;
    let mut leaf: Vec<Box<dyn Prim>> =
        vec![Box::new(Ellipsoid(c, v(1.8, 1.05, thick), m)), Box::new(Cone(c + ax * 0.7, tip, 0.8, 0.34))];
    let rim: Vec<V3> = common::arange(-150.0, 151.0, 15.0)
        .map(|a| a.to_radians())
        .map(|a| c + ax * 1.75 * a.cos() + w * a.sin() + n * 0.12)
        .collect();
    for q in rim.windows(2) {
        leaf.push(Box::new(Cone(q[0], q[1], cfg.r_feature(0.36), cfg.r_feature(0.36))));
    }
    let dish = Ellipsoid(c + n * (thick + 0.32) + ax * 0.25, v(1.3, 0.7, 0.5), m);
    let mut ops = vec![
        add(Ellipsoid(root - ax * 0.1, v(0.85, 0.75, 0.6), m), 0.3),
        add(Diff(Union(leaf, 0.12), dish, 0.15), 0.25),
    ];
    if notch {
        ops.push(sub(Ellipsoid(c + ax * 0.6 + w * 1.05, v(0.45, 0.45, 0.8), m), 0.1));
    }
    ops
}

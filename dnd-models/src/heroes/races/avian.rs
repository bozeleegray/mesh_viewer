//! Bird-folk (#1320): a bird's head with a choice of beaks and crests, folded feathered wings and taloned feet.
use crate::geom::{V3, basis, linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::fur::{self, FurRegion};
use crate::kits::prims::Blade;
use crate::kits::townsfolk::tube_ops;
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, Ring, add, sub};
use crate::{Cfg, Result};

/// What differs between the species, in units of the head.
#[derive(Clone, Copy)]
pub struct Bird {
    /// Length of the upper mandible, the droop of its tip, and its depth.
    pub beak: f64,
    pub hook: f64,
    pub depth: f64,
    /// An owl's facial disc with big eyes to the front, else eyes to the sides under brows.
    pub disc: bool,
    /// Length of the ear tufts and of the feathers of the crest.
    pub tufts: f64,
    pub crest: f64,
    /// Width of the skull.
    pub round: f64,
    /// Spread of the wings.
    pub wings: f64,
}

impl Bird {
    pub const PLAIN: Bird = Bird { beak: 1.6, hook: 0.5, depth: 0.75, disc: false, tufts: 0.0, crest: 0.0, round: 1.0, wings: 1.0 };
}

/// The values that all bird-folk share.
pub const fn race(key: &'static str, body: Body, kit: fn() -> Box<dyn RaceKit>) -> Race {
    Race {
        body,
        flags: &["muzzle", "wings", "no_cloak", "no_raven"],
        feet: "talon",
        headgear: &["circlet", "goggles", "none"],
        skull: (v(0.0, 0.4, 0.2), v(1.75, 1.95, 1.8)),
        ..Race::new(key, kit)
    }
}

pub struct Kit(pub Bird);

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, _cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        head_ops(cfg, hero, &self.0)
    }

    fn head_detail(&mut self, _cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, _cover: &str) -> Result<()> {
        let (hs, seed) = (hero.hs, hero.seed + 31);
        let cap = (p.p(v(0.0, 0.6, 0.5)), p.p(v(0.0, -1.0, -0.2)), 1.85 * hs);
        let locks = FurRegion::new(&[cap], hero.rh * v(0.0, 1.0, -0.3), 0.62, 1.5, 0.09, seed); // broad feather locks
        let rest = FurRegion::new(&[], v(0.0, 0.3, -1.0), 0.4, 2.4, 0.0, seed + 1);
        fur::fur_pass(f, &[locks], &rest, &[], 0.8);
        Ok(())
    }

    fn feet(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        f.apply_each(&foot_ops(cfg, hero, 1.05));
        Ok(())
    }

    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        f.apply_each(&wing_ops(cfg, hero, self.0.wings));
        Ok(())
    }
}

/// Body ops, detail ops and frame of a bird's head.
pub fn head_ops(cfg: &Cfg, hero: &Hero, bird: &Bird) -> (Vec<Op>, Vec<Op>, Local) {
    let (hs, rh) = (hero.hs, hero.rh);
    let &Bird { beak, hook, depth, .. } = bird;
    let l = Local { c: hero.ph(v(0.0, 0.2, -0.1)), r: rh, s: hs };
    let p = |x: f64, y: f64, z: f64| l.p(v(x, y, z));
    let e = |q: V3, r: V3| l.ball(q, r);
    let b1 = p(0.0, -1.8 - beak * 0.6, -0.15 * hook);
    let body = vec![
        add(e(v(0.0, 0.2, 0.3), v(1.75 * bird.round, 1.95, 1.8)), 0.0),
        add(e(v(0.0, -0.9, -0.2), v(1.35, 1.3, 1.3)), 0.6),
        add(Cone(p(0.0, -1.8, 0.0), b1, depth * 0.62 * hs, depth * 0.42 * hs), 0.25), // upper mandible
        add(Cone(b1, p(0.0, -1.8 - beak, -0.9 * hook), depth * 0.42 * hs, cfg.r_feature(0.15 * hs)), 0.12), // hooked tip
        add(
            Cone(p(0.0, -1.7, -0.45), p(0.0, -1.7 - beak * 0.75, -0.6 - 0.1 * hook), depth * 0.45 * hs, cfg.r_feature(0.16 * hs)),
            0.15,
        ), // lower mandible
    ];
    // gape line
    let mut det = vec![sub(Cone(p(0.0, -1.75, -0.32), p(0.0, -1.75 - beak * 0.72, -0.48), 0.06 * hs, 0.06 * hs), 0.02)];
    for sx in [-1.0, 1.0] {
        det.push(add(e(v(sx * 0.22, -1.85 - beak * 0.25, 0.15), v(0.12, 0.2, 0.1)), 0.04)); // nostril in the cere
        if bird.disc {
            det.push(add(e(v(sx * 0.75, -1.25, 0.35), v(0.85, 0.35, 0.95)), 0.3)); // facial disc
            det.push(sub(l.sphere(v(sx * 0.68, -1.75, 0.38), 0.45), 0.1));
            det.push(add(l.sphere(v(sx * 0.68, -1.5, 0.38), 0.4), 0.04)); // big eyes to the front
        } else {
            det.push(sub(l.sphere(v(sx * 1.05, -0.95, 0.45), 0.36), 0.1));
            det.push(add(l.sphere(v(sx * 1.0, -0.82, 0.43), 0.3), 0.04)); // eyes to the sides
            det.push(add(e(v(sx * 0.95, -1.0, 0.75), v(0.45, 0.4, 0.18)), 0.1)); // brow over the eye
        }
        if bird.tufts > 0.0 {
            let root = p(sx, -0.2, 1.6);
            let tip = root + rh * v(sx * 0.45, 0.25, 1.0) * bird.tufts * hs;
            det.push(add(Cone(root, tip, cfg.r_feature(0.32 * hs), cfg.r_feature(0.12)), 0.08));
        }
    }
    if bird.crest > 0.0 {
        for j in (0..4).map(f64::from) {
            let a = p(0.0, -0.6 + 0.7 * j, 1.75 - 0.15 * j);
            let tip = a + rh * v(0.0, 0.9, 0.55) * bird.crest * hs;
            det.push(add(Cone(a, tip, cfg.r_feature(0.24 * hs), cfg.r_feature(0.1)), 0.06));
        }
    }
    (body, det, l)
}

/// A pair of folded wings on the back: an arm rising from the shoulder blade to a wrist above and behind the shoulder,
/// coverts over it, and long primaries falling to the calf.
pub fn wing_ops(cfg: &Cfg, hero: &Hero, span: f64) -> Vec<Op> {
    let s = hero.s;
    let (up, back, side) = (hero.up_c, -hero.fwd_c, hero.side_c);
    let t = cfg.pick(0.85, 1.05); // primaries that print at their tips
    let z_end = (hero.h + 1.2).max(hero.j.knee[1.0][2] - 4.0 * s);
    let reach = hero.r_top - 1.0;
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let root = hero.pc(v(sx * 1.6, 2.2, 1.4));
        let wrist = root + (up * 2.4 + back * 1.8 + side * (sx * 1.7 * span)) * s;
        let mid = root.lerp(wrist, 0.5);
        ops.extend(tube_ops(&[root, mid + up * 0.4 * s, wrist], &[0.9 * s, 0.75 * s, 0.6 * s], 0.4));
        ops.push(add(Ellipsoid(mid + back * 0.3 * s, v(1.6, 0.8, 2.1) * s, basis(wrist - root, back)), 0.5)); // coverts
        for u in linspace(0.0, 1.0, 7) {
            let a = wrist + (root - wrist) * u * 0.75 + side * (sx * (0.3 - 0.4 * u) * s);
            let x = a[0] + side[0] * sx * 0.6 * span * s + back[0] * 0.6 * s;
            let y = a[1] + back[1] * (0.8 + 0.6 * u) * s + back[1] * 0.6 * s;
            let k = (reach / x.hypot(y)).min(1.0);
            let tip = v(x * k, y * k, z_end + 3.5 * u * s);
            let n = (tip - a).cross(up).unit();
            let n = if n.dot(side * sx) < 0.0 { -n } else { n };
            let w = (0.8 - 0.2 * u) * s;
            ops.push(add(Blade::new(&[a, a.lerp(tip, 0.55), tip], &[w * 0.7, w, (w * 0.35).max(0.3)], t, n), 0.08));
            if !cfg.fdm {
                // raised shaft (a groove would thin the vane)
                ops.push(add(Cone(a.lerp(tip, 0.1) + n * t * 0.45, a.lerp(tip, 0.85) + n * t * 0.45, 0.12, 0.08), 0.03));
            }
        }
    }
    ops
}

/// Bird feet standing on the base: a scaly shank, three long toes to the front and one to the back, each with a talon.
pub fn foot_ops(cfg: &Cfg, hero: &Hero, size: f64) -> Vec<Op> {
    let s = hero.s * size;
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let (an, toe) = (hero.j.ankle[sx], hero.j.toe[sx]);
        let fw = v(toe[0], toe[1], 0.0).unit();
        let side = fw.cross(v(0.0, 0.0, 1.0));
        let foot = v(an[0], an[1], hero.g + 0.45 * s);
        ops.push(add(Cone(an + v(0.0, 0.0, 0.6 * s), foot, 0.55 * s, 0.5 * s), 0.3));
        if !cfg.fdm {
            for z in linspace(0.2, 0.9, 4) {
                ops.push(add(Ring(foot.lerp(an, z), v(0.0, 0.0, 1.0), 0.52 * s, 0.07), 0.03)); // scutes
            }
        }
        for (angle, l) in [(-30.0_f64, 1.6), (0.0, 1.6), (30.0, 1.6), (180.0, 0.9)] {
            let a = angle.to_radians();
            let d = fw * a.cos() + side * a.sin();
            let end = foot + d * l * s - v(0.0, 0.0, 0.2 * s);
            ops.push(add(Cone(foot, end, cfg.r_feature(0.32 * s), cfg.r_feature(0.24 * s)), 0.15));
            // talon, with a blunt tip for printing
            ops.push(add(Cone(end, end + d * 0.5 * s - v(0.0, 0.0, 0.3 * s), cfg.r_feature(0.26), cfg.r_feature(0.2)), 0.04));
        }
    }
    ops
}

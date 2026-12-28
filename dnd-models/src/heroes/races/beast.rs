//! Shared builders for beast-like species (#1320): tails, scale skin, claws.
use crate::Cfg;
use crate::geom::{V3, linspace, v};
use crate::heroes::core::Hero;
use crate::kits::{human, townsfolk};
use crate::models::dragonborn_paladin;
use crate::sdf::{Cone, Field, Op, Sphere, add};

/// Short hooked claws at the fingertips of a gripping fist (frame of `fist_ops`).
pub fn claws(cfg: &Cfg, f: &mut Field, hero: &Hero, c: V3, axis: V3, back: V3, length: f64) {
    let s = hero.s * 1.05;
    let ax = axis.unit();
    let bk = (back - ax * back.dot(ax)).unit();
    let fw = ax.cross(bk);
    let c = c;
    for i in 0..4 {
        let z = (-0.68 + 0.45 * i as f64) * s;
        let tip = c + ax * z + fw * 0.55 * s - bk * 0.6 * s;
        let d = (-bk * 0.7 - fw * 0.5).unit();
        f.add(Cone(tip, tip + d * length * s, cfg.r_feature(0.22 * s), cfg.tip(0.07)), 0.04);
    }
}

/// Graded scales on bare skin inside the capsules (shingled on big_caps, granules on fine_caps).
pub fn scales(cfg: &Cfg, f: &mut Field, _hero: &Hero, big_caps: &[(V3, V3, f64)], fine_caps: &[(V3, V3, f64)], seed: u64) {
    dragonborn_paladin::scale_skin(cfg, f, big_caps, fine_caps, seed);
}

/// Bare reptilian feet: the bare-foot kit's foot with long clawed toes splayed forward.
pub fn clawed_feet(cfg: &Cfg, f: &mut Field, hero: &Hero, sf: f64, toes: usize) {
    let (jj, g) = (hero.j, hero.g);
    for sx in [-1.0, 1.0] {
        let an = jj.ankle[sx];
        let fw = v(jj.toe[sx][0], jj.toe[sx][1], 0.0).unit();
        let (b, _) = human::bare_foot_ops(cfg, an, fw, g + 0.05, hero.s * sf, 1.4);
        f.apply_each(&b);
        let side = fw.cross(v(0.0, 0.0, 1.0));
        let base = v(an[0], an[1], g + 0.35 * hero.s) + fw * 1.4 * hero.s * sf;
        for j in 0..toes {
            let x2 = (j as f64 - (toes as f64 - 1.0) / 2.0) * 0.55 * hero.s * sf;
            let t0 = base + side * x2;
            let t1 = t0 + (fw + side * x2 * 0.25).unit() * 1.3 * hero.s * sf;
            f.add(Cone(t0, t1, cfg.r_feature(0.32 * hero.s * sf), cfg.r_feature(0.24 * hero.s * sf)), 0.12);
            f.add(Cone(t1, t1 + (fw - v(0.0, 0.0, 0.6)).unit() * 0.45 * hero.s * sf, cfg.r_feature(0.2), cfg.tip(0.08)), 0.04);
        }
    }
}

/// Center line of a tail, `length` in units of the body: from the small of the back out behind and round to one side
/// (1 left, -1 right), its last third lying on the base and inside its rim.
pub fn tail_path(hero: &Hero, length: f64, side: f64, lift: f64) -> Vec<V3> {
    let (s, pel) = (hero.s, hero.j.pelvis);
    let root = hero.pp(v(0.0, 2.0, -0.2));
    let zb = hero.h + 0.5;
    let reach = hero.r_top - 1.4;
    linspace(0.0, 1.0, 9)
        .map(|u| {
            let p = if u == 0.0 {
                root
            } else {
                let a = (90.0 + side * 110.0 * u.powf(1.2)).to_radians(); // straight back, then round to the side
                let r = s + length * s * 0.55 * u;
                let z = zb + (root[2] - zb) * (1.0 - u * 1.5).max(0.0).powf(1.6 * lift);
                v(pel[0] + r * a.cos() * 0.9, pel[1] + s + r * a.sin(), z)
            };
            let k = (reach / p[0].hypot(p[1])).min(1.0);
            v(p[0] * k, p[1] * k, p[2])
        })
        .collect()
}

/// Radii of a tail of n points that tapers from r0 to r1.
pub fn tail_radii(cfg: &Cfg, n: usize, r0: f64, r1: f64) -> Vec<f64> {
    linspace(0.0, 1.0, n).map(|u| cfg.r_haft((r0 + (r1 - r0) * u.powf(0.9)).max(0.45))).collect()
}

/// Tail along the points, tapering from r0 to r1, with a round end.
pub fn tail_ops(cfg: &Cfg, pts: &[V3], r0: f64, r1: f64) -> Vec<Op> {
    let rs = tail_radii(cfg, pts.len(), r0, r1);
    let mut ops = townsfolk::tube_ops(pts, &rs, 0.12);
    ops.push(add(Sphere(pts[pts.len() - 1], rs[rs.len() - 1]), 0.08));
    ops
}

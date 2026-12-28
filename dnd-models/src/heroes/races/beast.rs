//! Shared builders for beast-like species (#1320): tails, scale skin, claws.
use crate::Cfg;
use crate::geom::V3;
use crate::geom::v;
use crate::heroes::core::Hero;
use crate::kits::human;
use crate::models::dragonborn_paladin;
use crate::sdf::Cone;
use crate::sdf::Field;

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

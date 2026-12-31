//! Geese: trunk and head for any stance, and a wing spread wide; the neck is the model's own. (Fence Segment, Fighting Pit, Perchta)
use crate::Cfg;
use crate::geom::{V3, rot, v};
use crate::kits::limbs::FlatCone;
use crate::kits::place::Local;
use crate::sdf::{Cone, Op, add};

/// Trunk, tail, legs and webbed feet of a goose in the frame k, which stands on the ground; it looks toward -Y.
pub fn trunk(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = body(k);
    for (s, y) in [(-1.0, 0.3), (1.0, -0.4)] {
        o.extend(leg(cfg, k, s, y));
    }
    o
}

/// Trunk and tail alone.
pub fn body(k: &Local) -> Vec<Op> {
    vec![
        add(k.ell_r([0.0, 0.0, 3.3], [1.8, 2.7, 1.65], rot(-10.0, 0.0, 0.0)), 0.0),
        add(k.ell([0.0, -1.5, 3.7], [1.4, 1.4, 1.45]), 0.4),
        add(k.ell_r([0.0, 2.7, 3.3], [1.05, 1.2, 0.6], rot(28.0, 0.0, 0.0)), 0.35),
    ]
}

/// One leg with its webbed foot. s: 1 for its left one, y: how far back it stands.
pub fn leg(cfg: &Cfg, k: &Local, s: f64, y: f64) -> Vec<Op> {
    let r = cfg.r_haft(0.48);
    let mut o = vec![add(k.cone([0.8 * s, y, 2.2], [0.9 * s, y, 0.1], r + 0.15, r), 0.15)];
    for dx in [-0.5, 0.0, 0.5] {
        o.push(add(k.cone([0.9 * s, y, 0.2], [0.9 * s + dx, y - 1.25, 0.15], 0.34, cfg.r_feature(0.32)), 0.15));
    }
    o
}

/// Head of a goose in the frame h: the bill points toward -Y and is open by `gape` degrees.
pub fn head(cfg: &Cfg, h: &Local, gape: f64) -> Vec<Op> {
    let mut o = vec![add(h.ell([0.0, 0.0, 0.0], [0.78, 1.0, 0.78]), 0.2)];
    for (turn, z, len) in [(-gape / 2.0, 0.08, 1.35), (gape / 2.0, -0.28, 1.15)] {
        let m = rot(turn, 0.0, 0.0);
        let root = v(0.0, -0.65, z);
        let tip = root + m * v(0.0, -len, -0.1);
        let thin = cfg.pick(0.32, 0.42);
        o.push(add(h.cone(root.0, tip.0, 0.45, thin), 0.08));
        o.push(add(h.ell_r((tip + v(0.0, 0.1, 0.0)).0, [0.48, 0.42, thin], m), 0.08));
    }
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.62 * s, -0.4, 0.25], cfg.pick(0.27, 0.36)), 0.02));
    }
    o
}

/// Wing of a goose in the frame k of its trunk, raised and spread to the side q (1: its left) with the feathers fanned
/// out: 7.4 wide and 12 high at scale 1, almost flat across the line of sight.
pub fn spread_wing(cfg: &Cfg, k: &Local, q: f64) -> Vec<Op> {
    let at = |p: V3| k.at(v(q * p[0], p[1], p[2]));
    let (root, elbow, wrist) = (v(1.1, -0.4, 4.2), v(3.6, 0.2, 6.8), v(5.0, 0.6, 9.0));
    let r = [0.8, 0.62, 0.5].map(|r| r * k.s);
    let mut o = vec![
        add(Cone(at(root), at(elbow), r[0], r[1]), 0.3),
        add(Cone(at(elbow), at(wrist), r[1], r[2]), 0.2),
    ];
    // tips from the lowest feather, next to the body, to the highest
    let tips = [
        [2.8, 0.8, 3.8], [3.9, 0.9, 4.3], [5.1, 1.0, 5.1], [6.3, 1.1, 6.2], [7.2, 1.2, 7.6], [7.4, 1.2, 9.2], [7.0, 1.1, 10.8], [6.0, 1.0, 12.0],
    ];
    let thick = cfg.pick(0.75, 1.0);
    let mut feather = |a: V3, b: V3, ra: f64, rb: f64| {
        let (a, b) = (at(a), at(b));
        let side = k.dir(0.0, 1.0, 0.0).cross((b - a).unit());
        o.push(add(FlatCone::new(a, b, ra * k.s, rb * k.s, thick, side), 0.05));
    };
    for (i, tip) in tips.into_iter().enumerate() {
        // each one a little behind the next
        let t = i as f64 / (tips.len() - 1) as f64;
        let base = if t < 0.5 { root.lerp(elbow, 0.3 + 1.4 * t) } else { elbow.lerp(wrist, 2.0 * t - 1.0) };
        let tip = V3(tip) + v(0.0, 0.16 * (i % 2) as f64, 0.0);
        feather(base, tip, 0.72, 0.58);
        // the short feathers that cover the roots of the long ones
        let lift = v(0.0, -0.3, 0.0);
        feather(base + lift, base.lerp(tip, 0.45) + lift, 0.66, 0.55);
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::M3;
    use crate::kits::village::{bounds, field, solid};

    /// Trunk, neck, head and both wings are one body of the expected size, at both print targets.
    #[test]
    fn goose_is_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let k = Local::new(v(0.0, 0.0, 0.0), M3::ID, 1.35);
            let mut ops = trunk(cfg, &k);
            ops.push(add(k.vine(&[[0.0, -1.7, 4.2], [0.0, -2.6, 5.8], [0.0, -2.6, 7.6], [0.0, -3.0, 9.2]], &[1.05, 0.8, 0.68, 0.66]), 0.3));
            ops.extend(head(cfg, &Local::new(k.p(0.0, -3.2, 9.4), M3::ID, k.s), 24.0));
            for q in [-1.0, 1.0] {
                ops.extend(spread_wing(cfg, &k, q));
            }
            let m = solid(field(cfg, &ops, cfg.pick(0.22, 0.3), 0.8));
            let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
            assert_eq!(bodies, 1, "fdm {fdm}: loose parts");
            let b = bounds(&m);
            assert!((b[3] - b[0] - 21.3).abs() < 1.2 && (b[5] - 16.8).abs() < 0.8, "fdm {fdm}: {b:?}");
        }
    }
}

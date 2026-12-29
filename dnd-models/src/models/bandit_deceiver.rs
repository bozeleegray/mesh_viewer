//! Bandit Deceiver (#1046), Medium, 25 mm base: a robber who works with flashes and phantoms. A burst of light at the tip of the wand
//! draws every eye, a smiling mask on a stick does the talking, and behind the back a ghostly hand makes off with your purse.
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::bandit::{dagger, hood_ops};
use crate::kits::courtly::Sheet;
use crate::kits::folk::{at, curve, face, grip, shoe, Gown, Local, Mouth, H};
use crate::kits::legends::floor;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, courses};
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const S: f64 = 0.95;
const WAND: V3 = at(-6.4, -3.0, 26.0);
const MASK: V3 = at(5.4, -6.0, 19.6);
const FEET: [V3; 2] = [at(-2.6, 2.6, 1.6), at(2.6, -3.6, 1.6)];

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 0.2, 14.4),
        pelvis_rot: v(2.0, 0.0, 14.0),
        chest_rot: v(6.0, -6.0, -6.0),
        head_rot: v(6.0, 6.0, 0.0),
        head_scale: 1.16,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(WAND, MASK),
        elbow_pole: Sides(v(-1.0, 0.2, -0.5), v(0.9, 0.4, -0.8)),
        toe: Sides(v(-0.7, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Short robe under the cape, sash, trousers, soft boots.
fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.2, 1.02);
    for s in [-1.0, 1.0] {
        o.extend(pose::arm(j, s, 1.15, false));
        o.extend(pose::leg(j, s, 1.05));
        o.extend(shoe(j.ankle[s], j.toe[s], S));
        let (a, k) = (j.ankle[s], j.knee[s]);
        o.push(add(Cone(a, a.lerp(k, 0.55), 0.95, 1.15), 0.2));
        o.push(add(Ring(a.lerp(k, 0.55), (k - a).unit(), 1.12, cfg.pick(0.34, 0.5)), 0.08));
        o.push(add(Cone(j.wrist[s], j.hand[s], 0.62, 0.62), 0.1));
        let (e, w) = (j.elbow[s], j.wrist[s]);
        o.push(add(Cone(e.lerp(w, 0.3), e.lerp(w, 0.98), 1.05, 0.85), 0.08)); // bracer
        for t in [0.32, 0.65, 0.96] {
            o.push(add(Ring(e.lerp(w, t), (w - e).unit(), 1.02 - 0.2 * t, cfg.pick(0.24, 0.36)), 0.05));
        }
    }
    let l = Local(j.pelvis, rot(0.0, 0.0, 14.0), S);
    let g = Gown {
        rows: vec![[-5.8, 4.3, 4.0, 0.0, -0.2], [-2.0, 3.7, 3.1, 0.0, 0.0], [1.6, 3.0, 2.2, 0.0, 0.0], [2.8, 2.9, 2.15, 0.0, 0.0]],
        folds: |a: f64, z: f64| 0.35 * ((1.6 - z) / 7.0).clamp(0.0, 1.0) * (6.0 * a).cos(),
        frame: l,
    };
    // sash with its two ends
    o.push(add(g.band(-180.0, 180.0, 1.9, 0.1, cfg.pick(0.55, 0.62)), 0.1));
    o.push(add(g.band(-180.0, 180.0, 1.1, 0.12, cfg.pick(0.5, 0.6)), 0.1));
    o.push(add(Ellipsoid(g.on(-38.0, 1.5, 0.4).0, V3::splat(0.85), M3::ID), 0.1));
    for (a, z) in [(-46.0, -4.6), (-32.0, -3.6)] {
        o.push(add(curve(&[g.on(-38.0, 1.2, 0.4).0, g.on(0.5 * (a - 38.0), -1.4, 0.35).0, g.on(a, z, 0.3).0], &[0.5, 0.6, cfg.pick(0.75, 0.8)]), 0.1));
    }
    let hem: Vec<V3> = (0..=40).map(|i| g.on(9.0 * f64::from(i), -5.4, 0.0).0).collect();
    o.push(add(curve(&hem, &[cfg.pick(0.42, 0.52)]), 0.08));
    o.push(add(g, 0.3));
    o
}

/// Cape that flies out behind, and the hood.
fn cape(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut pts = Vec::new();
    let top = j.chest + j.rc * v(0.0, 1.5, 2.3);
    for i in 0..=90 {
        let u = f64::from(i) / 45.0 - 1.0;
        for k in 0..=110 {
            let t = f64::from(k) / 110.0;
            let wide = 3.6 + 3.0 * t.powf(0.8);
            let fold = 0.6 * t * (5.5 * u + 1.2 * t).sin();
            let p = v(top[0] + wide * u - 0.8 * t, top[1] + 1.0 * (1.0 - u * u) + 4.6 * t * t.sqrt() - 1.6 * u * u * (1.0 - t) + fold, 0.0);
            let z = top[2] - 17.6 * t - 0.9 * u * u * (1.0 - t) + 1.3 * t * u;
            pts.push(p.with_z(z));
        }
    }
    let mut o = vec![add(Sheet::new(pts, cfg.pick(0.95, 1.2)), 0.3)];
    let (body, det) = hood_ops(cfg, j);
    o.extend(body);
    o.extend(det);
    o
}

/// Five daggers in a bandolier; the sixth one pins a coin of the last customer to the pavement.
fn daggers(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, S);
    let line = [[3.1, -1.1, 2.5], [1.6, -2.3, 1.2], [0.0, -2.6, -0.4], [-1.5, -2.35, -2.2], [-2.7, -1.5, -3.8]];
    let mut o = Vec::new();
    for w in [-0.45, 0.0, 0.45] {
        let q: Vec<[f64; 3]> = line.iter().map(|p| [p[0] + 0.65 * w, p[1], p[2] - 0.75 * w]).collect();
        o.push(add(c.tube(&q, &[cfg.pick(0.4, 0.5)]), 0.1));
    }
    for t in [0.65, 1.35, 2.0, 2.65, 3.3f64] {
        let (k, f) = (t as usize, t.fract());
        let p: [f64; 3] = std::array::from_fn(|i| line[k][i] + (line[k + 1][i] - line[k][i]) * f);
        let out = v(0.45 * p[0], -1.0, 0.0).unit();
        // hilt up, blade down in its sheath
        let m = basis(v(-0.45, 0.0, -1.0).perp(out), out);
        let q = c.p(p[0], p[1], p[2]) + c.r * (out * 0.55);
        let l = Local(q, c.r * m, 0.72);
        o.extend(dagger(cfg, &l, 0.0));
        o.push(add(l.cone([0.0, -0.1, 0.2], [0.0, -0.1, 2.4], 0.62, cfg.pick(0.4, 0.6)), 0.06));
    }
    let (p, d) = (at(-5.6, -7.2, 0.9), v(0.18, 0.12, 1.0).unit());
    let l = Local(p + d * 2.6, basis(-d, v(0.5, -1.0, 0.0)), 1.0);
    o.extend(dagger(cfg, &l, 3.4));
    o.push(add(sculpt::disc(p - UP * 0.4, p + UP * 0.2, 1.35, 1.35, 0.12), 0.03));
    if !cfg.fdm {
        o.push(sub(Ring(p + UP * 0.22, UP, 1.05, 0.1), 0.03));
    }
    o
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs * 0.97);
    let mut o = face(cfg, &l, Mouth::Grit, (0.12, 0.0), (0.4, 0.34), 0.3);
    // half mask with points at the temples
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 0.95, -1.78, 0.12], [0.98, 0.42, 0.62], rot(0.0, -s * 14.0, s * 24.0)), 0.1));
        o.push(sub(l.ell_r([s * 0.74, -2.25, 0.04], [0.42, 0.4, 0.25], rot(0.0, -s * 14.0, 0.0)), 0.05));
        o.push(add(l.sphere([s * 0.72, -1.72, 0.04], 0.36), 0.02));
        o.push(add(l.tube(&[[s * 0.15, -2.2, -1.02], [s * 0.7, -2.15, -1.0], [s * 1.2, -1.85, -0.6]], &[0.17, 0.17, cfg.pick(0.13, 0.28)]), 0.05)); // thin mustache
    }
    o.push(add(l.cone([0.0, -1.95, -2.0], [0.0, -2.2, -2.75], 0.36, cfg.pick(0.17, 0.32)), 0.1));
    o
}

/// Wand in the right hand with its burst of light.
fn flash(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let d = v(-0.06, -0.22, 1.0).unit();
    let r = cfg.r_haft(0.42);
    let tip = h + d * 5.4;
    let mut o = vec![add(Cone(h - d * 1.9, tip, 1.25 * r, r), 0.05), add(Sphere(h - d * 1.9, 0.72), 0.06)];
    o.extend(grip(cfg, h, -d, v(-1.0, 0.35, 0.0), 1.15 * r, 0.92, -1.0));
    o.push(add(Sphere(tip, 1.15), 0.1));
    let n = cfg.choose(20, 12);
    for i in 0..n {
        let z = 1.0 - 2.0 * (f64::from(i) + 0.5) / f64::from(n);
        let (s, c) = (2.39996 * f64::from(i)).sin_cos();
        let q = (1.0 - z * z).sqrt();
        let e = v(q * s, q * c, z);
        if e.dot(d) < -0.75 {
            continue;
        }
        let len = if i % 2 == 0 { 3.3 } else { 2.2 };
        o.push(add(Cone(tip + e * 0.6, tip + e * len, 0.55, cfg.pick(0.2, 0.46)), 0.12));
    }
    o
}

/// The mask on its stick: round cheeks, a broad smile, a tear that nobody notices.
fn mask(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[1.0];
    let d = v(0.05, -0.12, 1.0).unit();
    let r = cfg.r_haft(0.4);
    let mut o = vec![add(Cone(h - d * 2.4, h + d * 3.4, r, r), 0.05)];
    o.extend(grip(cfg, h, d, v(1.0, 0.25, 0.0), r, 0.92, 1.0));
    let l = Local(h + d * 5.0, rot(6.0, 0.0, 10.0), 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.0], [2.0, 0.85, 2.45]), 0.1));
    o.push(sub(l.ell([0.0, 0.95, 0.0], [1.75, 0.75, 2.15]), 0.1));
    o.push(add(l.cone([0.0, -0.75, 0.5], [0.0, -1.2, -0.25], 0.25, 0.36), 0.12));
    let w = cfg.pick(0.2, 0.28);
    o.push(sub(l.tube(&[[-1.15, -0.6, -0.55], [-0.65, -0.85, -1.2], [0.0, -0.9, -1.42], [0.65, -0.85, -1.2], [1.15, -0.6, -0.55]], &[0.5 * w, w, 1.3 * w, w, 0.5 * w]), 0.04));
    for s in [-1.0, 1.0] {
        o.push(sub(l.tube(&[[s * 0.35, -0.95, 0.55], [s * 0.8, -0.85, 0.85], [s * 1.25, -0.65, 0.55]], &[w, 1.3 * w, w]), 0.04)); // laughing eyes
        o.push(add(l.tube(&[[s * 0.3, -0.75, 1.25], [s * 0.85, -0.65, 1.6], [s * 1.35, -0.45, 1.25]], &[cfg.pick(0.2, 0.3)]), 0.06));
        o.push(add(l.sphere([s * 1.15, -0.4, -0.3], 0.55), 0.25));
    }
    o.push(add(l.sphere([1.0, -0.95, 0.05], cfg.pick(0.24, 0.34)), 0.03));
    o
}

/// A hand of smoke that rises from the pavement behind the cape and holds a full purse.
fn phantom(cfg: &Cfg) -> Vec<Op> {
    let (h, w) = (at(8.0, -0.6, 13.0), at(8.7, 1.6, 12.2));
    let mut o = vec![add(curve(&[at(5.4, 7.4, 0.2), at(8.4, 6.8, 3.4), at(6.8, 6.4, 7.0), at(9.2, 4.6, 10.2), w, h], &[1.9, 1.15, 0.85, 0.75, 0.7, 0.66]), 0.3)];
    // curls that come off the smoke
    for (a, b, c) in [(at(8.3, 6.8, 3.2), at(9.8, 5.0, 3.6), at(9.6, 4.0, 5.0)), (at(6.9, 6.4, 7.0), at(5.4, 7.0, 8.6), at(6.2, 7.2, 10.0)), (at(5.4, 7.4, 0.8), at(2.6, 9.4, 0.9), at(1.2, 9.2, 2.2))] {
        o.push(add(curve(&[a, b, c], &[0.7, 0.5, cfg.pick(0.3, 0.5)]), 0.25));
    }
    o.extend(grip(cfg, h, UP, v(1.0, 0.1, 0.0), 0.42, 0.95, 1.0));
    // the purse: gathered neck through the fist, a frill above, coins that push through the leather
    o.push(add(Cone(h + UP * 1.1, h - UP * 1.6, 0.5, 0.5), 0.05));
    o.push(add(Cone(h + UP * 1.0, h + UP * 2.0, 0.5, 0.95), 0.1));
    let c = h - UP * 3.0;
    o.push(add(Ellipsoid(c, v(1.65, 1.5, 1.7), M3::ID), 0.35));
    for (x, y, z) in [(0.9, -0.8, -0.4), (-0.8, -0.9, 0.2), (0.1, -1.1, -0.9), (-1.2, 0.3, -0.6), (1.1, 0.6, 0.0)] {
        o.push(add(Ellipsoid(c + v(x, y, z), V3::splat(0.62), M3::ID), 0.12));
    }
    o.push(add(Ring(h - UP * 1.45, UP, 0.55, cfg.pick(0.26, 0.4)), 0.05));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    // pavement
    let mut ops = vec![floor(DIAM, |x, y| 0.45 + courses(x + 0.15 * y, y - 0.15 * x, 2.6, 3.6))];
    ops.extend(clothes(cfg, &j));
    ops.extend(cape(cfg, &j));
    ops.extend(daggers(cfg, &j));
    ops.extend(head(cfg, &j));
    ops.extend(flash(cfg, &j));
    ops.extend(mask(cfg, &j));
    ops.extend(phantom(cfg));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], WAND), (j.hand[1.0], MASK), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }
}

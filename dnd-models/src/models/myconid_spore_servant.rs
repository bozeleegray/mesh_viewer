//! Myconid Spore Servant (#1068), Medium, 25 mm base: an explorer who died in the Underdark and was put back to work. He still holds up his
//! lantern, as he did in life. Toadstools glow in it now, and more of them have come up in every footprint behind him.
use crate::geom::{basis, linspace, rot, v, UP, V3};
use crate::kits::folk::{at, curve, face, grip, shoe, Gown, Local, Mouth, H};
use crate::kits::fungus::{bracket, cap, rough, toadstool};
use crate::kits::legends::{floor, hide, soil};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-2.4, -2.0, 1.6), at(2.3, 2.6, 1.6)];
const LAMP: V3 = at(-5.4, -6.0, 21.0);
const CLUB: V3 = at(6.6, -1.8, 12.2);

fn joints() -> Joints {
    Pose {
        pelvis: at(0.0, 0.5, 14.7),
        pelvis_rot: v(3.0, -3.0, 6.0),
        chest_rot: v(9.0, 7.0, 4.0),
        head_rot: v(4.0, 15.0, -10.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(LAMP, CLUB),
        elbow_pole: Sides(v(-1.0, 0.3, -0.7), v(1.0, 0.7, -0.2)),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o: Vec<Op> = pose::torso(j, 0.1, 0.95);
    let c = Local(j.chest, j.rc, 1.0);
    let p = Local(j.pelvis, j.rp, 1.0);
    for s in [-1.0, 1.0] {
        o.extend(pose::leg(j, s, 1.08));
        o.extend(shoe(j.ankle[s], j.toe[s], 1.08));
        // boot shaft with a sagging cuff
        let (a, k) = (j.ankle[s], j.knee[s]);
        o.push(add(Cone(a, a.lerp(k, 0.52), 1.05, 1.3), 0.12));
        o.push(add(Ring(a.lerp(k, 0.52), k - a, 1.25, cfg.pick(0.36, 0.46)), 0.08));
        o.push(add(Ring(a.lerp(k, 0.2), k - a, 1.05, 0.3), 0.15));
    }
    // jacket, torn at the hem
    let g = Gown {
        rows: vec![[-4.0, 3.9, 3.2, 0.0, 0.0], [-1.0, 3.5, 2.75, 0.0, 0.05], [1.6, 3.15, 2.4, 0.0, 0.0], [3.0, 3.0, 2.2, 0.0, 0.0]],
        folds: |a: f64, z: f64| 0.3 * ((2.0 - z) / 6.0).clamp(0.0, 1.0) * (7.0 * a + z).cos(),
        frame: p,
    };
    o.push(add(g.band(-180.0, 180.0, 1.3, 0.12, cfg.pick(0.5, 0.6)), 0.08));
    let (b, n) = g.on(4.0, 1.3, 0.3);
    o.push(add(Ring(b, n, 0.72, cfg.pick(0.28, 0.42)), 0.04));
    let tears: Vec<Op> = [-100.0, -38.0, 25.0, 78.0, 150.0, 205.0].iter().map(|&a| {
        let ((q, n), (t, _)) = (g.on(a, -4.4, 0.0), g.on(a, -2.0, 0.0));
        sub(Cone(q + n * 0.4, t + n * 0.2, 0.75, 0.2), 0.1)
    }).collect();
    o.push(add(g, 0.25));
    o.extend(tears);
    // rope across the breast, coiled under the left arm
    let line = [c.p(-2.9, 0.4, 3.2), c.p(-1.7, -1.9, 2.3), c.p(0.3, -2.6, 0.2), c.p(2.4, -2.1, -2.0), c.p(3.5, -0.2, -2.9), c.p(2.4, 2.0, -1.8), c.p(-0.4, 2.7, 0.9), c.p(-2.6, 1.9, 3.0)];
    for d in [0.0, 0.62] {
        let q: Vec<V3> = line.iter().map(|q| *q - UP * d).collect();
        o.push(add(curve(&q, &[cfg.pick(0.38, 0.48)]), 0.06));
    }
    // pack, burst open by what grows in it
    let k = Local(c.p(0.0, 3.2, 0.0), j.rc, 1.0);
    o.push(add(hide(k.cuboid([0.0, 0.0, 0.0], [2.4, 1.3, 2.6], 0.8), 1.4, 0.1, 1690), 0.25));
    o.push(sub(k.ell([0.3, 0.3, 2.7], [1.6, 0.8, 0.7]), 0.2));
    for s in [-1.0, 1.0] {
        o.push(add(c.tube(&[[s * 2.2, 2.4, 2.3], [s * 2.6, 0.8, 3.6], [s * 2.5, -1.3, 2.7], [s * 3.0, -1.4, 0.4]], &[cfg.pick(0.42, 0.52)]), 0.08));
    }
    o.extend(pose::arm(j, -1.0, 1.12, false));
    o.extend(pose::arm(j, 1.0, 1.12, true));
    o
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.neck - UP, j.on_head(v(0.0, 0.3, -0.8)), 1.15, 1.0), 0.3)];
    o.extend(face(cfg, &l, Mouth::Grit, (0.0, 0.0), (0.3, 0.3), 1.0));
    // the jaw hangs; mould on the cheek
    o.push(sub(l.ell([0.0, -2.0, -1.35], [0.6, 0.6, 0.36]), 0.1));
    o.push(add(Displace(l.ell([1.25, -0.9, -1.0], [0.85, 0.9, 0.9]), rough(1691, 0.1, 0.12), 0.2), 0.2));
    // the right eye is gone, a toadstool looks out
    let e = l.p(-0.72, -1.75, 0.05);
    o.push(sub(Sphere(e, 0.55), 0.1));
    toadstool(cfg, e, l.dir(-0.35, -1.0, 0.15), cfg.pick(0.85, 1.0), 1.6, 31, &mut o);
    // the great cap has pushed through the skull and sits on it like a hat
    let m = j.rh * rot(-14.0, 6.0, 0.0);
    let c = l.p(0.1, 0.5, 2.6);
    o.push(add(Displace(Cone(l.p(0.0, 0.3, 0.8), c + m * v(0.0, 0.0, 1.0), 2.05, 1.9), rough(1692, 0.08, 0.1), 0.2), 0.3));
    cap(cfg, Local(c, m, 1.0), 4.9, 3.4, 32, &mut o);
    // threads hang from under it
    for a in [55.0, 100.0, 150.0, 215.0, 290.0f64] {
        let (s, k) = a.to_radians().sin_cos();
        let q = [[1.9 * s, 0.4 - 1.9 * k, 1.6], [2.2 * s, 0.4 - 2.2 * k, -0.2], [1.9 * s, 0.5 - 1.9 * k, -1.9]];
        o.push(add(l.tube(&q, &[0.4, cfg.pick(0.3, 0.44), cfg.pick(0.26, 0.42)]), 0.15));
    }
    o
}

/// The lantern in the right hand: a cage of four posts, its glass gone, with toadstools where the candle was.
fn lantern(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let r = cfg.r_haft(0.36);
    let ax = v(1.0, -0.25, 0.0).unit();
    let mut o = grip(cfg, h, ax, v(0.0, 0.35, 1.0), r, 0.98, -1.0);
    o.push(add(Cone(j.wrist[-1.0], h + UP * (r + 0.3), 0.7, 0.68), 0.2));
    let roof = h - UP * 3.1;
    // bail: up one side, through the fist, down the other
    let bail = [roof + ax * 1.5 - UP * 0.4, roof + ax * 1.9 + UP * 1.6, h + ax * 1.3, h - ax * 1.3, roof - ax * 1.9 + UP * 1.6, roof - ax * 1.5 - UP * 0.4];
    o.push(add(curve(&bail, &[r]), 0.06));
    let l = Local(roof, basis(UP, v(0.25, 1.0, 0.0)), 1.0);
    o.push(add(l.disc([0.0, 0.0, -0.9], [0.0, 0.0, 0.8], 2.05, 0.6, 0.12), 0.06));
    o.push(add(l.sphere([0.0, 0.0, 0.8], 0.62), 0.08));
    let low = -5.6;
    o.push(add(l.disc([0.0, 0.0, low - 0.6], [0.0, 0.0, low], 2.05, 1.95, 0.15), 0.06));
    for i in 0..4 {
        let (s, c) = (45.0 + 90.0 * f64::from(i)).to_radians().sin_cos();
        o.push(add(l.cone([1.55 * c, 1.55 * s, low - 0.3], [1.55 * c, 1.55 * s, -0.6], r, r), 0.05));
    }
    // splinters of the glass still in the lower frame
    let k = cfg.pick(0.9, 1.15);
    let foot = l.p(0.0, 0.0, low - 0.1);
    o.push(add(Ellipsoid(foot + UP * 0.2, v(1.35, 1.35, 0.6), rot(0.0, 0.0, 0.0)), 0.2));
    toadstool(cfg, foot + v(0.1, 0.1, 0.4), UP, 1.15 * k, 1.9, 33, &mut o);
    toadstool(cfg, foot + v(-0.3, -0.6, 0.3), v(-0.75, -0.75, 0.25).unit(), 0.9 * k, 2.0, 34, &mut o);
    toadstool(cfg, foot + v(0.6, -0.4, 0.3), v(0.8, -0.6, 0.25).unit(), 0.8 * k, 1.6, 35, &mut o);
    o
}

/// The left hand has grown into a club; brackets and toadstools on the rest of him.
fn growth(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[1.0];
    let d = (h - j.elbow[1.0]).unit();
    let mut o = vec![
        add(Displace(Cone(j.elbow[1.0].lerp(h, 0.35), h, 0.95, 1.5), rough(1693, 0.14, 0.12), 0.3), 0.4),
        add(Displace(Ellipsoid(h + d * 1.3, v(2.15, 2.0, 2.4), basis(d, UP)), rough(1694, 0.25, 0.14), 0.4), 0.7),
        add(Displace(Sphere(h + d * 2.6 + v(0.5, -0.9, 0.3), 1.35), rough(1695, 0.15, 0.12), 0.3), 0.5),
        add(Displace(Sphere(h + d * 2.4 + v(-0.8, 0.8, 0.0), 1.2), rough(1696, 0.15, 0.12), 0.3), 0.5),
    ];
    bracket(cfg, h + d * 0.8 + v(1.7, 0.2, 0.3), v(1.0, 0.1, 0.0), 1.3, &mut o);
    bracket(cfg, h + d * 0.6 + v(0.2, -1.7, 0.9), v(0.1, -1.0, 0.0), 1.15, &mut o);
    // threads that wind up the forearm
    let axis = |t: f64| j.sh[1.0].lerp(j.elbow[1.0], t);
    let m = basis(j.elbow[1.0] - j.sh[1.0], UP);
    let wind: Vec<V3> = linspace(0.15, 1.0, 14).map(|t| { let (s, c) = (13.0 * t).sin_cos(); axis(t) + (m.0[0] * c + m.0[1] * s) * (1.28 - 0.2 * t) }).collect();
    o.push(add(curve(&wind, &[cfg.pick(0.28, 0.42)]), 0.12));

    let c = Local(j.chest, j.rc, 1.0);
    // on the left shoulder, out of the pack, on the thigh
    toadstool(cfg, j.sh[1.0] + UP * 1.1, v(0.35, 0.1, 1.0).unit(), 1.9, 2.6, 36, &mut o);
    toadstool(cfg, j.sh[1.0] + v(1.1, -0.4, 0.5), v(0.9, -0.4, 0.4).unit(), 1.2, 1.7, 37, &mut o);
    toadstool(cfg, c.p(0.9, 3.5, 1.9), v(0.35, 0.5, 0.8).unit(), 1.8, 2.6, 38, &mut o);
    toadstool(cfg, c.p(-1.0, 3.4, 1.9), v(-0.4, 0.6, 0.7).unit(), 1.4, 2.0, 39, &mut o);
    let t = j.hip[-1.0].lerp(j.knee[-1.0], 0.7);
    toadstool(cfg, t + v(-1.1, -0.4, 0.0), v(-0.9, -0.4, 0.2).unit(), 1.2, 1.5, 40, &mut o);
    for (z, r) in [(1.2, 1.7), (-0.9, 1.4)] {
        bracket(cfg, c.p(-3.1, 0.6, z), c.dir(-1.0, 0.2, 0.0), r, &mut o);
    }
    o
}

/// Cave floor; toadstools in the shape of the footprints behind him.
fn below(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, soil(cfg, 1697))];
    for (i, (x, y, r)) in [(-2.4, 6.6, 0.95), (-3.4, 7.6, 1.15), (-2.2, 8.6, 1.0), (-3.3, 9.4, 0.85), (-6.2, 5.4, 1.1), (-7.4, 6.4, 0.9)].into_iter().enumerate() {
        let k = cfg.pick(r, f64::max(r, 1.0));
        toadstool(cfg, at(x, y, 0.4), UP, k, 1.4 + 0.5 * (1.7 * i as f64).sin(), 41 + i as i64, &mut o);
    }
    toadstool(cfg, at(8.6, 3.8, 0.4), v(0.1, 0.1, 1.0).unit(), 1.9, 3.4, 50, &mut o);
    toadstool(cfg, at(7.2, 5.6, 0.4), v(-0.1, 0.2, 1.0).unit(), 1.3, 2.2, 51, &mut o);
    for (i, (x, y, r)) in [(5.8, -7.4, 1.4), (7.6, -6.0, 0.95), (-8.8, -2.2, 1.2)].into_iter().enumerate() {
        o.push(add(sculpt::Boulder::new(at(x, y, 0.5 * r), v(1.2 * r, r, 0.9 * r), rot(0.0, 6.0, 40.0 * i as f64), 1698 + i as u64, 14, 0.12), 0.1));
    }
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = below(cfg);
    o.extend(clothes(cfg, j));
    o.extend(head(cfg, j));
    o.extend(growth(cfg, j));
    o.extend(lantern(cfg, j));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg, &j))?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::gith;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], LAMP), (j.hand[1.0], CLUB), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}

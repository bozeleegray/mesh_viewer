//! Fiend Cultist (#1052), Medium, 25 mm base: the pact, clause by clause. The contract is as long as the cultist is tall; the imp who brought it
//! points out where to sign and would rather not talk about the small print. The pact axe burns already.
use crate::geom::{basis, linspace, rot, v, UP, V3};
use crate::kits::arms::axe_blade;
use crate::kits::city::brows;
use crate::kits::courtly::Sheet;
use crate::kits::cult::{breastplate, cape, hem, pauldron, robe, sigil};
use crate::kits::folk::{at, curve, face, grip, lock, shoe, tongue, Local, Mouth, H};
use crate::kits::legends::floor;
use crate::kits::parts::Slab;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, disc};
use crate::kits::undead::spline;
use crate::sdf::{add, rod, sub, Cone, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-2.5, 1.0, 2.0), at(2.6, 2.4, 2.0)];
const AXE: V3 = at(-6.0, -3.6, 16.6);
const DEED: V3 = at(5.6, -4.6, 21.0);

fn joints() -> Joints {
    Pose {
        pelvis: at(0.0, 1.6, 15.4),
        pelvis_rot: v(0.0, 0.0, 4.0),
        chest_rot: v(3.0, 0.0, 6.0),
        head_rot: v(14.0, 0.0, 22.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(AXE, DEED),
        elbow_pole: Sides(v(-1.0, 0.5, -0.6), v(1.0, 0.1, -0.8)),
        toe: Sides(v(-0.4, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.2, 1.05);
    let g = robe(j, H + 0.6, 4.0, [5.0, 4.4], 8.0);
    o.push(hem(cfg, &g));
    // broad belt with a horned face
    o.push(add(g.band(-180.0, 180.0, 1.9, 0.15, 0.62), 0.08));
    o.push(add(g.band(-180.0, 180.0, 1.1, 0.15, 0.62), 0.08));
    let (p, _) = g.on(0.0, 1.5, 0.5);
    let b = Local(p, j.rp, 1.0);
    o.push(add(b.ell([0.0, 0.0, 0.0], [0.95, 0.6, 1.1]), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(b.tube(&[[s * 0.6, -0.1, 0.7], [s * 1.3, -0.2, 1.0], [s * 1.35, -0.3, 1.8]], &[0.42, 0.36, cfg.pick(0.24, 0.46)]), 0.06));
        o.push(sub(b.ell([s * 0.4, -0.58, 0.2], [0.22, 0.25, 0.14]), 0.03));
    }
    // chains from the belt
    for (a, drop) in [(-38.0, 3.4), (40.0, 2.6)] {
        let q = [g.on(a - 16.0, 1.2, 0.5).0, g.on(a - 7.0, 1.2 - 0.85 * drop, 0.45).0, g.on(a + 7.0, 1.2 - 0.85 * drop, 0.45).0, g.on(a + 16.0, 1.2, 0.5).0];
        let q = spline(&q, 5);
        for (i, w) in q.windows(2).enumerate() {
            let m = basis(w[1] - w[0], if i % 2 == 0 { UP } else { v(0.3, -1.0, 0.2) });
            o.push(add(crate::sdf::Ellipsoid(w[0].lerp(w[1], 0.5), v(cfg.pick(0.34, 0.5), 0.42, 0.62), m), 0.08));
        }
    }
    o.push(add(g, 0.3));
    for s in [-1.0, 1.0] {
        o.push(add(Cone(j.knee[s], j.ankle[s], 1.05, 0.9), 0.2));
        o.extend(shoe(j.ankle[s], j.toe[s], 1.05));
        o.extend(pose::arm(j, s, 1.12, false));
        let (e, w) = (j.elbow[s], j.wrist[s]);
        o.push(add(Cone(e.lerp(w, 0.2), e.lerp(w, 0.95), 1.15, 0.92), 0.08));
        for t in [0.2, 0.95] {
            o.push(add(Ring(e.lerp(w, t), (w - e).unit(), 1.2 - 0.27 * t, cfg.pick(0.32, 0.46)), 0.05));
        }
        o.push(add(Cone(w, j.hand[s], 0.68, 0.64), 0.15));
    }
    let (plate, l) = breastplate(cfg, j);
    o.extend(plate);
    // flames beaten into the breastplate, rising from its edge
    for (x, h) in [(-2.0, 2.2), (-1.0, 3.4), (0.0, 4.6), (1.0, 3.4), (2.0, 2.2)] {
        let y = |x: f64| -3.05 + 0.16 * x * x;
        o.push(add(l.tube(&[[x, y(x) + 0.4, -3.2], [1.12 * x + 0.2, y(x) + 0.05, -3.2 + 0.5 * h], [x, y(x), -3.2 + h]], &[0.42, 0.42, cfg.pick(0.22, 0.42)]), 0.08));
    }
    for s in [-1.0, 1.0] {
        o.push(pauldron(cfg, j, s, 2.0, 3.0));
        // a spike on each shoulder
        let w = j.rc * v(0.62 * s, 0.0, 0.78);
        let q = j.sh[s] + w * 1.4;
        o.push(add(curve(&[q, q + w * 1.4, q + w * 2.2 + UP * 0.8], &[0.72, 0.5, cfg.pick(0.24, 0.5)]), 0.12));
    }
    o
}

/// Shaved head with horns on an iron ring, a braided beard. The brow is furrowed: this is the third page.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.neck - UP, j.on_head(v(0.0, 0.3, -0.8)), 1.3, 1.2), 0.3)];
    o.extend(face(cfg, &l, Mouth::Shut, (0.05, -0.12), (0.5, 0.42), 0.4));
    o.extend(brows(cfg, &l, [(0.42, 0.5), (0.5, 1.0)], 0.2));
    if !cfg.fdm {
        for z in [1.25, 1.6] {
            o.push(sub(l.tube(&[[-0.8, -1.72, z], [0.0, -1.98 + 0.25 * (z - 1.0), z - 0.1], [0.8, -1.72, z]], &[0.07]), 0.03));
        }
    }
    let ring: Vec<[f64; 3]> = (0..=24).map(|i| { let (s, c) = (15.0 * f64::from(i)).to_radians().sin_cos(); [1.86 * s, 0.12 - 1.9 * c, 1.0 - 0.15 * c] }).collect();
    o.push(add(l.tube(&ring, &[cfg.pick(0.4, 0.52)]), 0.05));
    for s in [-1.0, 1.0] {
        let horn = [[s * 1.55, -0.2, 1.1], [s * 2.6, -0.1, 1.7], [s * 3.4, -0.5, 2.8], [s * 3.2, -1.2, 4.0]];
        o.push(add(l.vine(&horn, &[0.8, 0.68, 0.48, cfg.pick(0.22, 0.45)]), 0.1));
        for t in [0.3, 0.65, 1.0, 1.4f64] {
            // rings of growth
            let (i, f) = (t as usize, t.fract());
            let p: [f64; 3] = std::array::from_fn(|k| horn[i][k] + (horn[i + 1][k] - horn[i][k]) * f);
            let d = l.dir(horn[i + 1][0] - horn[i][0], horn[i + 1][1] - horn[i][1], horn[i + 1][2] - horn[i][2]);
            o.push(add(Ring(l.p(p[0], p[1], p[2]), d, (0.72 - 0.16 * t) * j.hs, cfg.pick(0.17, 0.3)), 0.08));
        }
        o.extend(lock(cfg, &l, &[[s * 0.75, -1.35, -2.0], [s * 0.7, -2.0, -2.9], [s * 0.35, -2.1, -4.0]], [1.0, 0.0, 0.0], 0.4, 3, (0.42, 0.3), 0.12));
        o.push(add(l.tube(&[[s * 0.1, -2.3, -1.0], [s * 0.8, -2.15, -1.2], [s * 1.0, -1.8, -2.0]], &[0.26, 0.32, 0.36]), 0.08));
    }
    o.push(add(l.tube(&[[0.0, -1.6, -2.1], [0.0, -2.2, -3.1], [0.0, -2.15, -4.6]], &[0.6, 0.62, 0.42]), 0.12));
    o.push(add(Ring(l.p(0.0, -2.15, -4.0), l.dir(0.0, 0.0, 1.0), 0.6, cfg.pick(0.3, 0.42)), 0.05));
    o
}

/// The axe over the right shoulder, its blade on fire.
fn axe(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    // the haft lies on the pauldron
    let rest = j.sh[-1.0] + v(-1.3, 0.2, 2.3);
    let d = (rest - h).unit();
    let r = cfg.r_haft(0.52);
    let eye = h + d * 14.6;
    let mut o = vec![add(rod(h - d * 4.6, eye + d * 1.6, r), 0.06), add(Sphere(h - d * 4.8, 0.85), 0.06), add(Cone(eye + d * 1.4, eye + d * 3.4, 0.62, cfg.pick(0.22, 0.5)), 0.05)];
    o.extend(grip(cfg, h, d, v(-0.9, -0.3, 0.0), r, 0.98, 1.0));
    let e = v(-1.0, 0.15, 0.1).perp(d);
    let n = d.cross(e);
    let outline = [[-0.9, 0.0], [-1.3, 1.6], [-3.4, 3.9], [-1.4, 4.6], [0.8, 4.5], [2.7, 3.7], [1.2, 1.7], [0.9, 0.0]];
    o.push(add(axe_blade(eye, [d, e, n], &outline, (1.5, cfg.pick(0.8, 1.05), 2.6), cfg.pick(0.5, 0.95), 0.22, 5221), 0.06));
    o.push(add(Cone(eye - e * 0.3, eye - e * 2.6, 0.75, cfg.pick(0.24, 0.5)), 0.08));
    for k in [-1.2, 1.2] {
        o.push(add(Ring(eye + d * k, d, r + 0.12, cfg.pick(0.32, 0.46)), 0.05));
    }
    // flames rise from the blade and from its eye
    for (a, b, hh, r) in [(2.2, 3.4, 3.0, 0.55), (1.0, 2.6, 3.6, 0.66), (1.2, 1.0, 4.2, 0.7), (0.6, -0.8, 3.0, 0.58)] {
        o.push(tongue(cfg, eye + d * a + e * b, v(0.45, 0.25, 0.0), hh, r));
    }
    o
}

/// The contract: from the left hand down to the ground and on over it, with a roll at the end, a seal and writing.
fn deed(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[1.0];
    let side = v(0.94, 0.34, 0.0);
    let line = spline(&[h + v(-0.1, -0.35, 1.0), h + v(-0.1, -0.9, -3.0), at(5.2, -5.9, 11.0), at(4.8, -6.0, 5.6), at(4.3, -6.2, 1.9), at(3.6, -7.6, 0.95), at(2.7, -9.2, 0.95)], 22);
    let half = 2.0;
    let mut p = Vec::new();
    for q in &line {
        for u in linspace(-half, half, 26) {
            p.push(*q + side * u + v(0.34, -0.94, 0.0) * (0.12 * (u * u - 2.0) * f64::from(q[2] > H + 2.5)));
        }
    }
    let mut o = vec![add(Sheet::new(p, cfg.pick(0.72, 1.05)), 0.1)];
    let end = line[line.len() - 1];
    o.push(add(rod(end - side * (half + 0.25) + UP * 0.35, end + side * (half + 0.25) + UP * 0.35, 0.85), 0.08));
    o.push(add(rod(line[0] - side * (half + 0.3), line[0] + side * (half + 0.3), 0.62), 0.08));
    let front = v(0.34, -0.94, 0.0);
    let t = cfg.pick(0.36, 0.52);
    if !cfg.fdm {
        // lines of writing; toward the end they get closer and closer
        let (mut i, mut gap) = (12.0, 7.5);
        while (i as usize) < 86 {
            let q = line[i as usize] + front * (t + 0.02);
            let (a, b) = (-1.5, if (i as usize) % 3 == 0 { 0.9 } else { 1.5 });
            o.push(sub(rod(q + side * a, q + side * b, 0.11), 0.02));
            i += gap;
            gap = (gap * 0.88_f64).max(2.6);
        }
    }
    // the seal
    let q = line[96] + front * (t - 0.1) + side * 0.9;
    o.push(add(disc(q - front * 0.3, q + front * 0.4, 0.85, 0.75, 0.15), 0.05));
    o.extend(grip(cfg, h, side, v(0.5, 0.2, 0.8), 0.6, 0.94, -1.0));
    o
}

/// The imp, 7 units high with its horns: it stands with one arm out toward the contract and holds up a quill in the other.
fn imp(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-2.7, -8.0, 0.5), rot(0.0, 0.0, 42.0), 1.05);
    let w = cfg.pick(0.3, 0.48);
    let mut o = vec![
        add(l.ell([0.0, 0.1, 2.5], [1.05, 0.95, 1.35]), 0.1),
        add(l.ell([0.0, -0.15, 4.75], [1.2, 1.15, 1.05]), 0.2),
        add(l.ell([0.0, -1.0, 4.25], [0.75, 0.55, 0.45]), 0.15),
        add(l.cone([0.0, -1.0, 4.75], [0.0, -2.0, 4.4], 0.36, cfg.pick(0.2, 0.36)), 0.08),
        sub(l.tube(&[[-0.7, -1.15, 4.3], [0.0, -1.62, 3.98], [0.7, -1.15, 4.3]], &[cfg.pick(0.14, 0.2)]), 0.03),
        // tail with its barb
        add(l.tube(&[[0.0, 0.8, 1.9], [-0.6, 2.2, 1.2], [-1.6, 2.6, 2.2], [-1.8, 2.1, 3.6]], &[0.48, cfg.tip(0.4), w, w]), 0.12),
        add(l.cone([-1.8, 2.15, 3.4], [-1.75, 1.9, 4.6], 0.62, cfg.pick(0.2, 0.42)), 0.05),
        // the arm toward the contract, one finger out
        add(l.tube(&[[0.85, -0.2, 3.2], [2.0, -0.7, 3.0], [3.0, -1.0, 3.5]], &[0.45, cfg.tip(0.38), cfg.tip(0.36)]), 0.12),
        add(l.sphere([3.05, -1.0, 3.5], 0.46), 0.05),
        add(l.cone([3.1, -1.05, 3.6], [4.2, -1.3, 3.8], w, cfg.pick(0.24, 0.46)), 0.05),
        // the other one with the quill
        add(l.tube(&[[-0.85, -0.2, 3.2], [-1.9, -0.8, 3.0], [-2.1, -1.5, 4.0]], &[0.45, cfg.tip(0.38), cfg.tip(0.36)]), 0.12),
        add(l.sphere([-2.1, -1.5, 4.1], 0.48), 0.05),
        add(l.tube(&[[-1.95, -1.65, 3.0], [-2.1, -1.5, 4.1], [-2.35, -1.2, 5.6], [-2.8, -0.9, 7.2]], &[cfg.pick(0.24, 0.45), w, 0.62, cfg.pick(0.26, 0.45)]), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.6, 0.0, 1.7], [s * 0.95, -0.6, 1.0], [s * 0.75, 0.1, 0.3]], &[0.6, 0.45, cfg.tip(0.4)]), 0.12));
        o.push(add(l.ell([s * 0.78, -0.45, 0.15], [0.45, 0.8, 0.32]), 0.1));
        o.push(add(l.tube(&[[s * 0.6, -0.3, 5.5], [s * 0.95, -0.3, 6.2], [s * 0.8, -0.7, 6.9]], &[cfg.tip(0.36), w, cfg.pick(0.2, 0.44)]), 0.06));
        o.push(add(l.cone([s * 1.05, 0.0, 4.8], [s * 2.1, 0.5, 5.4], 0.48, cfg.pick(0.22, 0.44)), 0.08)); // ear
        o.push(add(l.sphere([s * 0.5, -1.02, 5.0], 0.34), 0.03));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.5 + 0.12, -1.36, 5.02], 0.13), 0.02));
        }
        // wings, half folded
        let (a, b, c, d) = (l.p(s * 0.4, 0.75, 3.5), l.p(s * 2.2, 2.0, 5.6), l.p(s * 3.3, 2.2, 3.2), l.p(s * 1.4, 1.6, 2.3));
        let t = cfg.pick(0.5, 0.9);
        o.push(add(Slab([a, b, c], t), 0.05));
        o.push(add(Slab([a, c, d], t), 0.05));
        for q in [b, c, d] {
            o.push(add(rod(a, q, w), 0.05));
        }
        o.push(add(rod(b, c, w), 0.05));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = vec![floor(DIAM, |_, _| 0.75)];
    // the circle the imp came out of
    ops.extend(sigil(cfg, at(0.0, 0.0, 0.8), 9.2, 5, 2));
    for i in 0..5 {
        // a burnt-down stump at each point, one of them still smoking
        let (s, c) = (std::f64::consts::TAU * (f64::from(i) + 0.5) / 5.0).sin_cos();
        let q = v(9.4 * s, -9.4 * c, H + 0.6);
        if i != 0 && i != 4 {
            ops.push(add(disc(q - UP * 0.4, q + UP * (0.9 + 0.3 * f64::from(i)), 0.85, 0.78, 0.15), 0.1));
            ops.push(add(crate::sdf::Ellipsoid(q, v(1.3, 1.2, 0.4), crate::geom::M3::ID), 0.12));
        }
    }
    ops.extend(clothes(cfg, &j));
    let top = j.chest[2] + 2.7;
    let rows = [[2.7, top], [3.8, top - 2.8], [4.4, top - 9.0], [5.2, top - 16.0], [6.2, H + 2.4], [7.0, H + 1.15], [7.9, H + 1.05]];
    ops.push(cape(cfg, v(0.0, 1.8, 0.0), &rows, [70.0, 60.0], 8.0));
    ops.extend(head(cfg, &j));
    ops.extend(axe(cfg, &j));
    ops.extend(deed(cfg, &j));
    ops.extend(imp(cfg));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], AXE), (j.hand[1.0], DEED), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }
}

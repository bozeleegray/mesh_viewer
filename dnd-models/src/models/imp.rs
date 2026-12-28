//! Imp, Tiny, 25 mm base: a sly little devil crouched on a stack of two old tomes, conjuring a flame.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::bones;
use crate::kits::claws::rot_axis;
use crate::kits::common::grain;
use crate::kits::limbs::FlatCone;
use crate::kits::monster::imp::{Cyl, bump, digit, limb, perp, rtube, wing};
use crate::kits::monster::kobold::catmull;
use crate::kits::monster::undead::{self, rf};
use crate::kits::parts::Slab;
use crate::kits::place::frame;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Op, Prim, Sphere, Tube, add, cuts, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// Unit vector from the middle of a-b toward the joint j: the outside of the bend at j.
fn bend_out(a: V3, j: V3, b: V3) -> V3 {
    (j - (a + b) * 0.5).unit()
}

/// Radius at a claw, horn or talon point: sharp on resin, the minimum feature in FDM mode.
fn tipr(cfg: &Cfg, resin: f64) -> f64 {
    cfg.pick(resin, 0.5)
}

/// p moved along the gradient onto the level `off` of the union of the parts, so that a cord there lies just under the skin.
fn onto(prims: &[Box<dyn Prim>], mut p: V3, off: f64) -> V3 {
    let d = |q: V3| prims.iter().map(|pr| pr.at(q)).fold(f64::MAX, f64::min);
    for _ in 0..8 {
        let g = V3([v(1e-3, 0.0, 0.0), v(0.0, 1e-3, 0.0), v(0.0, 0.0, 1e-3)].map(|e| (d(p + e) - d(p - e)) / 2e-3));
        p = p - g * ((d(p) - off) / g.dot(g).max(1e-9));
    }
    p
}

/// Closed book centred at c with half extents (x, y, z), turned by yaw (deg): two cover boards that
/// overhang a recessed page block on the three open edges, a rounded spine with raised bands along the
/// local +x (spine_side=1) or -x edge, a sunken panel on the top board. Page lines go into cut_ops, the metal of the clasp into `clasp`.
fn book(
    cfg: &Cfg,
    ops: &mut Vec<Op>,
    c: V3,
    half: V3,
    yaw: f64,
    spine_side: f64,
    cut_ops: &mut Vec<Op>,
    clasp: Option<&mut Vec<Op>>,
) {
    let rr = rot(0.0, 0.0, yaw);
    let V3([ex, ey, ez]) = half;
    let pp = |q: V3| c + rr * q;
    let s = spine_side;
    let cov = cfg.pick(0.62, 0.5); // board thickness
    let sq = cfg.pick(0.18, 0.0); // squares: how far the boards stand out past the page block
    for sz in [-1.0, 1.0] {
        // cover boards
        ops.push(add(Cuboid(pp(v(0.0, 0.0, sz * (ez - cov / 2.0))), v(ex, ey, cov / 2.0), (cov * 0.4).min(0.14), rr), 0.0));
    }
    // page block between the boards, set back by the squares, its fore-edge gently hollowed
    ops.push(add(Cuboid(pp(v(s * sq / 2.0, 0.0, 0.0)), v(ex - sq / 2.0 - 0.05, ey - sq, ez - cov + 0.05), 0.06, rr), 0.0));
    if sq > 0.0 {
        cut_ops.push(add(Ellipsoid(pp(v(-s * (ex + 2.4 - sq), 0.0, 0.0)), v(2.5, ey * 1.6, ez - cov - 0.02), rr), 0.0));
    }
    // rounded spine wrapping the back edges of the boards
    let xs = s * (ex - ez * 0.72);
    ops.push(add(Cyl::new(pp(v(xs, 0.0, 0.0)), rr.0[1], ez * 0.97, ey, 0.12), 0.06));
    let nb = if ey > 3.6 { 4 } else { 3 };
    for i in 0..nb {
        // raised bands (cords) across the spine
        let yy = -ey * 0.68 + i as f64 * (1.36 * ey) / (nb as f64 - 1.0);
        ops.push(add(Cyl::new(pp(v(xs, yy, 0.0)), rr.0[1], ez * 0.97 + cfg.pick(0.09, 0.14), 0.11, 0.06), 0.04));
    }
    if !cfg.fdm {
        // hinge grooves where the boards meet the spine
        for sz in [-1.0, 1.0] {
            cut_ops.push(add(
                Cone(pp(v(s * (ex - ez * 1.55), -ey - 0.2, sz * ez)), pp(v(s * (ex - ez * 1.55), ey + 0.2, sz * ez)), 0.09, 0.09),
                0.03,
            ));
        }
    }
    // page lines on the fore-edge, head and tail of the page block (resin only)
    if !cfg.fdm {
        let hz = ez - cov;
        let n = ((hz * 2.0 / 0.2) as usize).max(2);
        for i in 1..n {
            let z = -hz + i as f64 * 2.0 * hz / n as f64;
            let fe = -s * (ex - sq);
            cut_ops.push(add(
                Cone(pp(v(fe - s * 0.02, -ey + sq + 0.08, z)), pp(v(fe - s * 0.02, ey - sq - 0.08, z)), 0.045, 0.045),
                0.0,
            ));
            for sy in [-1.0, 1.0] {
                cut_ops.push(add(
                    Cone(
                        pp(v(-s * (ex - sq - 0.05), sy * (ey - sq + 0.02), z)),
                        pp(v(s * (ex - ez * 1.7), sy * (ey - sq + 0.02), z)),
                        0.045,
                        0.045,
                    ),
                    0.0,
                ));
            }
        }
    }
    // sunken panel with a raised border on the top board
    cut_ops.push(add(Cuboid(pp(v(s * 0.25, 0.0, ez + 0.02)), v(ex - 1.3, ey - 0.85, cfg.pick(0.1, 0.14)), 0.08, rr), 0.03));
    if let Some(ops) = clasp {
        // applied after the cuts
        let st = cfg.pick(0.26, 0.5);
        // metal corner pieces on the fore-edge corners of the top board
        for sy in [-1.0, 1.0] {
            let q = pp(v(-s * (ex - 0.45), sy * (ey - 0.45), ez + st * 0.3));
            ops.push(add(Cuboid(q, v(0.55, 0.55, st * 0.5), 0.1, rr * rot(0.0, 0.0, 45.0)), 0.04));
        }
        // strap round the fore-edge with a clasp plate and a stud on top
        ops.push(add(Cuboid(pp(v(-s * (ex - 1.2), 0.0, ez + st * 0.4)), v(1.3, 0.5, st * 0.5), 0.08, rr), 0.04));
        ops.push(add(Cuboid(pp(v(-s * (ex + 0.02), 0.0, 0.0)), v(cfg.pick(0.3, 0.5), 0.5, ez + st * 0.4), 0.08, rr), 0.04));
        ops.push(add(Cuboid(pp(v(-s * (ex - 0.55), 0.0, ez + st * 0.6)), v(0.5, 0.72, cfg.pick(0.17, 0.3)), 0.12, rr), 0.04));
        ops.push(add(Sphere(pp(v(-s * (ex - 0.55), 0.0, ez + st * 0.6 + 0.08)), 0.28), 0.05));
    }
}

/// Wiry hand: a narrow palm with knuckle heads, three knuckled fingers with hooked claws and a thumb;
/// palm facing palm_n, fingers toward fwd.
fn hand(cfg: &Cfg, ops: &mut Vec<Op>, wrist: V3, fwd: V3, palm_n: V3, s: f64, spread: f64, curl: f64) {
    let f = fwd.unit();
    let pn = perp(palm_n, f);
    let sd = pn.cross(f).unit();
    let mm = M3([sd, pn, f]);
    let pc = wrist + f * 0.5 * s;
    ops.push(add(Ellipsoid(pc, v(0.6, cfg.pick(0.3, 0.5), 0.62) * s, mm), 0.18));
    let r = cfg.pick(0.32, 0.5) * s;
    for a in [-1.0_f64, 0.0, 1.0] {
        let d = rot_axis(f, pn, a * spread);
        let knk = pc + f * 0.42 * s + sd * a * 0.4 * s;
        ops.push(add(Ellipsoid(knk - pn * 0.08 * s, v(0.24, 0.24, 0.24) * s, mm), 0.08)); // knuckle head
        let ln = (0.6 - 0.08 * a.abs()) * s;
        digit(cfg, ops, knk, d, -sd, &[ln, ln * 0.75, ln * 0.55], r, curl, (0.58 * s, 50.0), Some(-pn));
    }
    let tb = pc - sd * 0.5 * s - f * 0.1 * s + pn * 0.1 * s;
    let td = (f * 0.6 - sd * 0.6 + pn * 0.45).unit();
    digit(cfg, ops, tb, td, -sd, &[0.42 * s, 0.34 * s], r * 1.02, 18.0, (0.5 * s, 50.0), Some(perp(-pn - sd * 0.5, td)));
}

/// Digitigrade foot: a tendon-ridged metatarsus from the hock to the ball, a ball pad, three knuckled
/// toes lying forward with their claws hooked over the book, and a dewclaw.
fn foot(cfg: &Cfg, ops: &mut Vec<Op>, hock: V3, ball: V3, fwd: V3, tt: f64) {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let sd = v(-f[1], f[0], 0.0);
    let up = v(0.0, 0.0, 1.0);
    let ax = (ball - hock).unit();
    let top = perp(-f + up * 0.4, ax); // front of the metatarsus
    ops.push(add(
        limb(
            hock,
            ball,
            top,
            &[[0.0, 0.4, 0.38, -0.03], [0.4, 0.34, 0.3, 0.0], [0.85, 0.44, 0.3, 0.0], [1.0, 0.5, 0.32, 0.0]],
            cfg.pick(0.28, 0.5),
        ),
        0.18,
    ));
    ops.push(add(Ellipsoid(ball + v(0.0, 0.0, -0.02) - f * 0.05, v(0.6, 0.62, 0.36), M3([sd, f, up])), 0.18));
    let rr = cfg.pick(0.3, 0.5);
    let tr = cfg.pick(0.1, 0.42);
    for a in [-1.0_f64, 0.0, 1.0] {
        let d = (rot_axis(f, up, a * 24.0) + v(0.0, 0.0, 0.02)).unit();
        let mut st = ball + d * 0.3 + sd * a * 0.12;
        st[2] = st[2].max(tt + rr * 0.95);
        ops.push(add(Cone(hock + top * 0.28 + sd * a * 0.06, st + up * rr * 0.7, tr, tr), 0.1)); // extensor tendon
        let n0 = 0.55 - 0.08 * a.abs();
        digit(cfg, ops, st, d, up.cross(d), &[n0, n0 * 0.72], rr, 12.0, (0.55, 70.0), Some(up));
    }
    let dc = ball + (hock - ball) * 0.38 - top * 0.25;
    digit(cfg, ops, dc, (-f * 0.3 + v(0.0, 0.0, -1.0) + -top * 0.4).unit(), sd, &[0.28], rf(cfg, 0.27), 0.0, (0.38, 50.0), None);
}

/// Lick of fire at c: a lumpy core and three curling tongues rising to points.
fn flame_ops(cfg: &Cfg, c: V3, s: f64, _rng: &mut Rng, nz: &Arc<Noise3>) -> Vec<Op> {
    let mut ops = Vec::new();
    let core = Displace(Ellipsoid(c, v(0.75, 0.75, 0.95) * s, M3::ID), grain([(0.12, nz)]), 0.12);
    ops.push(add(core, 0.0));
    for (ang, hgt, lean) in [(0.0_f64, 2.3_f64, 0.25_f64), (130.0, 1.7, 0.55), (250.0, 1.5, 0.6)] {
        let a = ang.to_radians();
        let d = v(a.cos(), a.sin(), 0.0);
        let p0 = c + d * 0.3 * s + v(0.0, 0.0, 0.3 * s);
        let p1 = c + d * (0.25 + lean * 0.4) * s + v(0.0, 0.0, hgt * 0.55 * s);
        let p2 = c + d * lean * 0.5 * s - v(-d[1], d[0], 0.0) * 0.35 * s + v(0.0, 0.0, hgt * s);
        ops.extend(bones::bezier_tube(p0, p1, p2, 0.6 * s, rf(cfg, 0.16), 9, 0.15));
    }
    ops
}

/// Imp head at hc looking along hf: its body, eyes and ears, detail of the ears, horns and teeth, and the pupils. Fine cuts (eyes, mouth, nostrils) go to cut.
fn head_ops(cfg: &Cfg, hc: V3, hf: V3, hu: V3, cut: &mut Vec<Op>) -> ([Vec<Op>; 5], [V3; 2]) {
    let hs = hf.cross(hu).unit(); // toward the imp's left (+x when facing -Y)
    let hs = if hs[0] > 0.0 { hs } else { -hs };
    let pp = |q: V3| hc + hs * q[0] + hf * q[1] + hu * q[2];
    let mm = M3([hs, hf, hu]);
    let ee = |q: V3, r: V3, rr: Option<M3>| Ellipsoid(pp(q), r, rr.map_or(mm, |rr| mm * rr));
    let mut ops = Vec::new();
    ops.push(add(ee(v(0.0, -0.25, 0.35), v(1.45, 1.55, 1.42), None), 0.0)); // cranium
    ops.push(add(ee(v(0.0, 0.85, -0.3), v(0.95, 0.85, 0.85), None), 0.5)); // face
    ops.push(add(Cone(pp(v(0.0, 0.75, -0.75)), pp(v(0.0, 1.2, -1.65)), 0.68, cfg.pick(0.28, 0.48)), 0.45)); // pointed chin
    for sx in [-1.0, 1.0] {
        ops.push(add(ee(v(sx * 0.85, 0.85, -0.12), v(0.46, 0.42, 0.34), Some(rot(0.0, sx * -15.0, 0.0))), 0.3)); // cheekbones
        ops.push(add(ee(v(sx * 1.15, 0.15, 0.3), v(0.3, 0.5, 0.45), None), 0.4)); // temples
        ops.push(add(ee(v(sx * 0.48, 1.12, -1.05), v(0.42, 0.4, 0.28), None), 0.3)); // jaw corners
        // heavy brow ridge sloping down to the nose in a scowling V
        ops.push(add(Cone(pp(v(sx * 0.14, 1.4, 0.18)), pp(v(sx * 1.0, 1.0, 0.68)), cfg.pick(0.27, 0.42), 0.2), 0.2));
        ops.push(add(ee(v(sx * 0.6, 1.15, 0.5), v(0.5, 0.3, 0.28), Some(rot(0.0, sx * -25.0, 0.0))), 0.2));
    }
    // hooked nose with flared nostril wings
    ops.push(add(Cone(pp(v(0.0, 1.45, 0.15)), pp(v(0.0, 1.95, -0.3)), cfg.pick(0.25, 0.42), cfg.pick(0.22, 0.4)), 0.12));
    ops.push(add(Sphere(pp(v(0.0, 1.9, -0.36)), 0.24), 0.08));
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(pp(v(sx * 0.22, 1.72, -0.42)), cfg.pick(0.2, 0.3)), 0.08));
    }
    // eyes: sockets under the brow, bulging eyeballs
    for sx in [-1.0, 1.0] {
        cut.push(add(Ellipsoid(pp(v(sx * 0.5, 1.32, -0.02)), v(0.36, 0.26, 0.24), mm), 0.1));
    }
    let mut eye_ops = [-1.0, 1.0].into_iter().map(|sx| add(Sphere(pp(v(sx * 0.5, 1.14, -0.02)), 0.3), 0.05)).collect::<Vec<_>>();
    // big pointed leaf ears swept out and back: a rim, a hollowed bowl and an inner ridge
    let (mut ear_ops, mut ear_cut) = (Vec::new(), Vec::new());
    for sx in [-1.0, 1.0] {
        let b0 = pp(v(sx * 1.25, -0.15, 0.25));
        let tip = pp(v(sx * 3.35, -1.05, 1.1));
        let e = (tip - b0).unit();
        let opening = perp(hf * 0.85 + hu * 0.15 + hs * sx * 0.2, e);
        let side = opening.cross(e).unit();
        let ll = (tip - b0).len();
        let t = cfg.pick(0.72, 1.15);
        let mid = b0 + e * ll * 0.42;
        ear_ops.push(add(FlatCone::new(b0, mid, 0.62, 0.72, t, side).rounded(0.3 * t), 0.25));
        ear_ops.push(add(FlatCone::new(mid, tip, 0.72, tipr(cfg, 0.1), t, side).rounded(0.3 * t), 0.15));
        ear_ops.push(add(Ellipsoid(b0 + e * 0.15, v(0.5, 0.45, 0.55), frame(e, opening)), 0.25)); // root
        let o = opening * (t * 0.5 - 0.04);
        let rim = cfg.pick(0.17, 0.3);
        for sg in [-1.0, 1.0] {
            // thickened rim along both edges of the inner face, framing the bowl
            ear_cut.push(add(
                Tube::new(
                    &[
                        b0 + e * 0.25 + side * sg * 0.5 + o,
                        mid + side * sg * 0.6 + o,
                        b0 + e * ll * 0.8 + side * sg * 0.18 + o,
                        tip - e * 0.12 + o * 0.5,
                    ],
                    &[rim, rim, rim * 0.9, rf(cfg, 0.1)],
                    false,
                ),
                0.06,
            ));
        }
        if !cfg.fdm {
            // inner ridge (antihelix) curving up the bowl, and a shallow bowl beside it
            ear_cut.push(sub(
                FlatCone::new(b0 + e * ll * 0.15 + o * 1.5, b0 + e * ll * 0.7 + o * 1.5, 0.3, 0.2, 0.22, side).rounded(0.08),
                0.1,
            ));
            let inner = vec![b0 + e * ll * 0.18 - side * 0.05 + o, mid + side * 0.12 + o, b0 + e * ll * 0.62 - side * 0.05 + o];
            ear_cut.push(add(Tube::new(&inner, &[0.14, 0.15, 0.12], false), 0.06));
        }
    }
    // horns: curving back from the brow, tapering to points, growth rings fading toward the tip
    let mut horn_ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let p0 = pp(v(sx * 0.62, 0.5, 1.1));
        let p1 = pp(v(sx * 1.05, -0.4, 2.35));
        let p2 = pp(v(sx * 1.6, -1.9, 2.7));
        let ctrl =
            linspace(0.0, 1.0, 5).map(|u| p0 * (1.0 - u).powi(2) + p1 * (2.0 * (1.0 - u) * u) + p2 * (u * u)).collect::<Vec<_>>();
        let rb = cfg.pick(0.5, 0.56);
        let tr = tipr(cfg, 0.13);
        let nr = cfg.pick(9.0, 5.0);
        let amp = cfg.pick(0.075, 0.06);
        let hr = |u: f64| {
            let base = tr + (rb - tr) * (1.0 - u.powi(2)).powf(0.7);
            let ring = amp * (0.5 + 0.5 * (2.0 * PI * nr * u).cos()) * (1.0 - u / 0.8).max(0.0);
            if u < 0.97 { base * (1.0 + ring) } else { base }
        };
        let (tb, _) = rtube(&ctrl, hr, 24);
        horn_ops.push(add(tb, 0.12));
    }
    // mouth: a wide sly grin, opened a little, with upper and lower fangs
    let grin = linspace(-0.9, 0.9, 13)
        .map(|x| pp(v(x, 1.26 + 0.42 * (1.0 - (x / 0.9).powi(2)), -0.6 + 0.3 * (x / 0.9).powi(2))))
        .collect::<Vec<_>>();
    let gr = linspace(-0.9, 0.9, 13).map(|x| cfg.pick(0.13 + 0.05 * (1.0 - (x / 0.9).abs()), 0.2)).collect::<Vec<_>>();
    cut.push(add(Tube::new(&grin, &gr, false), 0.03));
    let mut teeth = Vec::new();
    for sx in [-1.0, 1.0] {
        teeth.push(add(Cone(pp(v(sx * 0.52, 1.5, -0.42)), pp(v(sx * 0.5, 1.56, -0.92)), rf(cfg, 0.17), tipr(cfg, 0.06)), 0.02));
        teeth.push(add(Cone(pp(v(sx * 0.3, 1.56, -0.88)), pp(v(sx * 0.3, 1.6, -0.52)), rf(cfg, 0.15), tipr(cfg, 0.1)), 0.02));
    }
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            cut.push(add(Sphere(pp(v(sx * 0.2, 1.98, -0.48)), 0.09), 0.03)); // nostrils
        }
        cut.push(add(Cone(pp(v(0.0, 1.5, 0.45)), pp(v(0.0, 1.58, 0.15)), 0.07, 0.07), 0.03)); // scowl furrow
    }
    eye_ops.extend(ear_ops);
    ([ops, eye_ops, ear_cut, horn_ops, teeth], [-1.0, 1.0].map(|sx| pp(v(sx * 0.5, 1.14, -0.02)) + hf * 0.29))
}

/// Barbed spade at the end of the tail: a flat arrowhead plate (rounded triangle slabs, so it has a
/// uniform thickness) with back-swept barbs, lying in the plane normal to nrm, and a central rib.
fn spade_ops(cfg: &Cfg, base: V3, d: V3, nrm: V3, s: f64) -> Vec<Op> {
    let a = d.unit();
    let b = nrm.cross(a).unit();
    let t = cfg.pick(0.62, 1.05);
    let out = [[2.1, 0.0], [1.35, 0.42], [0.75, 0.82], [0.25, 1.05], [-0.45, 1.0], [0.12, 0.55], [0.02, 0.28]];
    let pp = out
        .into_iter()
        .chain(out[1..].iter().rev().map(|&[x, y]| [x, -y]))
        .map(|[x, y]| base + a * x * s + b * y * s)
        .collect::<Vec<_>>();
    let cen = base + a * 0.75 * s;
    let mut ops = Vec::new();
    for (p, q) in pp.iter().copied().zip(pp.iter().copied().cycle().skip(1)) {
        ops.push(add(Slab([cen, p, q], t), 0.0));
    }
    let rib = vec![base - a * 0.25 * s, base + a * 0.9 * s, base + a * 1.9 * s];
    ops.push(add(Tube::new(&rib, &[cfg.pick(0.42, 0.62), cfg.pick(0.4, 0.6), tipr(cfg, 0.2)], false), 0.12));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 666;
    let mut rng = Rng::new(seed);
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.08);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 25.0), h);
    let n1 = Arc::new(Noise3::new(0.22, seed + 1));
    let n2 = Arc::new(Noise3::new(1.6, seed + 2));
    let n3 = Arc::new(Noise3::new(0.55, seed + 3));
    let nfl = Arc::new(Noise3::new(0.4, seed + 4));
    let skin = move |p: V3| {
        // fine leathery skin
        0.022 * n1.at(p) + 0.018 * n3.at(p)
    };
    // books
    let (mut ops, mut cut, mut late) = (Vec::new(), Vec::new(), Vec::new());
    book(cfg, &mut ops, v(0.3, 1.2, hh + 0.95), v(5.6, 4.1, 0.95), 9.0, 1.0, &mut cut, None);
    book(cfg, &mut ops, v(-0.2, 0.8, hh + 2.65), v(4.5, 3.3, 0.75), -13.0, -1.0, &mut cut, Some(&mut late));
    f.apply_ops(&ops);
    f.apply_ops(&cuts(cut));
    f.apply_ops(&late);
    let tt = hh + 3.4; // top of the upper book
    // torso
    let pelvis = v(0.0, 1.0, tt + 3.0);
    let belly = v(0.0, 0.0, tt + 4.5);
    let chest = v(0.0, -0.6, tt + 6.4);
    let neck = v(0.0, -1.4, tt + 8.0);
    let hc = v(0.0, -2.0, tt + 9.6);
    let mc = rot(-28.0, 0.0, 0.0);
    let mut ops = Vec::new();
    let mut body_prims: Vec<Box<dyn Prim>> =
        vec![Box::new(Ellipsoid(chest, v(1.62, 1.22, 1.6), mc)), Box::new(Cone(chest + v(0.0, -0.2, 1.0), neck, 0.72, 0.5))];
    for sx in [-1.0, 1.0] {
        body_prims.push(Box::new(Ellipsoid(chest + v(sx * 1.45, 0.05, 0.8), v(0.6, 0.62, 0.56), M3::ID)));
    }
    ops.push(add(Displace(Ellipsoid(pelvis, v(1.38, 1.2, 1.1), rot(-25.0, 0.0, 0.0)), skin.clone(), 0.05), 0.0));
    ops.push(add(Displace(Ellipsoid(belly + v(0.0, -0.15, -0.1), v(1.35, 1.35, 1.3), M3::ID), skin.clone(), 0.05), 0.65)); // pot belly
    ops.push(add(Displace(Ellipsoid(chest, v(1.62, 1.22, 1.6), mc), skin.clone(), 0.05), 0.6)); // rib cage
    for sx in [-1.0, 1.0] {
        // pectorals
        ops.push(add(Ellipsoid(chest + v(sx * 0.72, -0.85, 0.45), v(0.68, 0.36, 0.52), mc * rot(0.0, sx * 10.0, 0.0)), 0.3));
        ops.push(add(Ellipsoid(chest + v(sx * 1.45, 0.05, 0.8), v(0.6, 0.62, 0.56), M3::ID), 0.35)); // deltoids
        // shoulder blades
        ops.push(add(Ellipsoid(chest + v(sx * 0.78, 0.82, 0.55), v(0.78, 0.38, 0.92), mc * rot(0.0, sx * 12.0, 0.0)), 0.35));
        // iliac crests
        ops.push(add(Ellipsoid(pelvis + v(sx * 1.12, -0.45, 0.55), v(0.34, 0.5, 0.3), rot(-25.0, 0.0, sx * 20.0)), 0.25));
    }
    ops.push(add(Cone(chest + v(0.0, -0.2, 1.0), neck, 0.72, 0.5), 0.4));
    ops.push(add(Cone(neck, hc + v(0.0, 0.5, -0.9), 0.5, 0.58), 0.3));
    f.apply_ops(&ops);
    // skeletal landmarks under the skin: ribs, collarbones, neck tendons, vertebrae, abdominal groove
    let mut ops = Vec::new();
    let rr = cfg.pick(0.16, 0.28);
    for &zz in if cfg.fdm { &[][..] } else { &[0.25_f64, -0.2, -0.65] } {
        let s = (1.0 - (zz / 1.6).powi(2)).max(0.05).sqrt() * 0.985;
        for sx in [-1.0, 1.0] {
            let q = linspace(-30.0, 50.0, 6)
                .map(|ph| {
                    v(sx * 1.62 * s * ph.to_radians().cos(), -1.22 * s * ph.to_radians().sin(), zz - 0.55 * (ph + 30.0) / 80.0)
                })
                .collect::<Vec<_>>();
            let q = q
                .iter()
                .copied()
                .map(|p| p * 0.965 / ((p[0] / 1.62).powi(2) + (p[1] / 1.22).powi(2) + (p[2] / 1.6).powi(2)).sqrt())
                .collect::<Vec<_>>();
            ops.push(add(
                Tube::new(
                    &q.iter().copied().map(|p| chest + mc * p).collect::<Vec<_>>(),
                    &[rr * 0.7, rr, rr, rr, rr * 0.9, rr * 0.6],
                    false,
                ),
                0.12,
            ));
        }
    }
    let rc = cfg.pick(0.19, 0.45);
    let st0 = onto(&body_prims, chest + v(0.0, -0.9, 1.05), rc - 0.12);
    for sx in [-1.0, 1.0] {
        let cl = [
            vec![st0 + v(sx * 0.12, 0.0, 0.0)],
            [v(sx * 0.75, -0.8, 1.15), v(sx * 1.35, -0.3, 1.15)]
                .into_iter()
                .map(|q| onto(&body_prims, chest + q, rc - 0.12))
                .collect::<Vec<_>>(),
        ]
        .concat();
        ops.push(add(Tube::new(&cl, &vec![rc; 3], false), 0.12)); // collarbones
        let rt = cfg.pick(0.2, 0.45);
        let nt = [v(sx * 0.4, 0.0, 0.5), v(sx * 0.3, -0.3, 0.0)].map(|q| onto(&body_prims, neck + q, rt - 0.14));
        // neck tendons
        ops.push(add(
            Tube::new(
                &[hc + v(sx * 0.7, 0.55, -0.75), nt[0], nt[1], st0 + v(sx * 0.12, 0.0, 0.05)],
                &[rt, rt, rt * 0.95, rt * 0.9],
                false,
            ),
            0.15,
        ));
    }
    let back = catmull(
        &[
            neck + v(0.0, 0.36, 0.1),
            chest + v(0.0, 0.98, 0.55),
            belly + v(0.0, 1.1, 0.2),
            pelvis + v(0.0, 0.95, 0.25),
            pelvis + v(0.0, 1.0, -0.3),
        ],
        5,
    );
    ops.push(add(Tube::new(&back, &vec![cfg.pick(0.22, 0.34); back.len()], false), 0.25));
    for i in (1..back.len() - 1).step_by(2) {
        let dv = (back[i + 1] - back[i - 1]).unit();
        ops.push(add(Ellipsoid(back[i], v(cfg.pick(0.22, 0.34), cfg.pick(0.26, 0.36), 0.2), frame(dv, v(0.0, 1.0, 0.0))), 0.1));
    }
    f.apply_ops(&ops);
    if !cfg.fdm {
        let g = vec![belly + v(0.0, -1.42, 0.6), belly + v(0.0, -1.5, 0.0), belly + v(0.0, -1.25, -0.75)];
        f.apply_ops(&vec![sub(Tube::new(&g, &[0.06, 0.09, 0.05], false), 0.08)]);
    }
    // legs (crouched, digitigrade)
    let mut ops = Vec::new();
    let up = v(0.0, 0.0, 1.0);
    for sx in [-1.0, 1.0] {
        let hip = pelvis + v(sx * 1.05, -0.2, -0.2);
        let knee = v(sx * 2.3, -1.5, tt + 4.3);
        let hock = v(sx * 2.0, 1.2, tt + 1.25);
        let ball = v(sx * 2.25, -0.6, tt + 0.4);
        let ok = bend_out(hip, knee, hock); // front of the knee
        let oh = bend_out(knee, hock, ball); // point of the hock (heel)
        let (th, sh_d) = ((knee - hip).unit(), (hock - knee).unit());
        // thigh: a lean quadriceps belly high on the front, wasting toward the knee
        ops.push(add(
            Displace(
                limb(
                    hip,
                    knee,
                    ok,
                    &[
                        [0.0, 0.95, 0.92, -0.05],
                        [0.3, 0.84, 0.9, 0.1],
                        [0.68, 0.6, 0.62, 0.06],
                        [0.92, 0.46, 0.44, 0.0],
                        [1.0, 0.5, 0.46, -0.03],
                    ],
                    cfg.pick(0.28, 0.5),
                ),
                skin.clone(),
                0.05,
            ),
            0.4,
        ));
        // kneecap
        ops.push(add(Ellipsoid(knee + ok * 0.32 - th * 0.08, v(0.3, 0.2, 0.34), frame((th - sh_d).unit(), ok)), 0.12));
        // shin: a calf belly behind, wasting to a thin hock
        let fs = perp(ok, sh_d);
        ops.push(add(
            Displace(
                limb(
                    knee,
                    hock,
                    fs,
                    &[
                        [0.0, 0.5, 0.48, 0.0],
                        [0.2, 0.47, 0.6, -0.16],
                        [0.5, 0.38, 0.44, -0.08],
                        [0.85, 0.3, 0.3, 0.0],
                        [1.0, 0.34, 0.32, 0.0],
                    ],
                    cfg.pick(0.28, 0.5),
                ),
                skin.clone(),
                0.04,
            ),
            0.25,
        ));
        // shin crest
        ops.push(add(
            Cone(knee + sh_d * 0.6 + fs * 0.4, hock + fs * 0.2 - sh_d * 0.6, cfg.pick(0.15, 0.4), cfg.pick(0.13, 0.4)),
            0.12,
        ));
        let heel = hock + oh * 0.3;
        ops.push(add(Ellipsoid(heel, v(0.26, 0.26, 0.34), frame(oh, sh_d)), 0.12)); // heel point
        // Achilles tendon
        ops.push(add(Cone(knee + sh_d * 1.4 - fs * 0.42, heel - sh_d * 0.05, cfg.pick(0.15, 0.4), cfg.pick(0.14, 0.4)), 0.12));
        foot(cfg, &mut ops, hock, ball, v(sx * 0.15, -1.0, 0.0), tt);
    }
    f.apply_ops(&ops);
    // arms
    let mut ops = Vec::new();
    let s_r = chest + v(-1.5, 0.0, 0.75);
    let s_l = chest + v(1.5, 0.0, 0.75);
    let knee_r = v(-2.3, -1.5, tt + 4.3);
    let arms = [
        (-1.0, s_r, v(-3.1, 0.4, tt + 5.2), knee_r + v(0.3, -0.35, 0.75)),
        (1.0, s_l, v(3.6, -0.4, tt + 5.4), v(4.5, -2.9, tt + 7.3)),
    ];
    for (_, s0, e, w) in arms {
        let out = bend_out(s0, e, w); // point of the elbow
        let fd = (w - e).unit();
        ops.push(add(
            Displace(
                limb(
                    s0,
                    e,
                    -out,
                    &[
                        [0.0, 0.56, 0.56, 0.0],
                        [0.25, 0.48, 0.5, 0.03],
                        [0.55, 0.4, 0.46, 0.07],
                        [0.88, 0.32, 0.31, 0.0],
                        [1.0, 0.38, 0.32, -0.03],
                    ],
                    cfg.pick(0.28, 0.5),
                ),
                skin.clone(),
                0.04,
            ),
            0.25,
        ));
        ops.push(add(
            Displace(
                limb(
                    e,
                    w,
                    -out,
                    &[
                        [0.0, 0.38, 0.34, 0.0],
                        [0.22, 0.44, 0.4, 0.06],
                        [0.55, 0.33, 0.3, 0.02],
                        [0.88, 0.26, 0.24, 0.0],
                        [1.0, 0.3, 0.25, 0.0],
                    ],
                    cfg.pick(0.28, 0.5),
                ),
                skin.clone(),
                0.04,
            ),
            0.2,
        ));
        let oc = perp(out, fd);
        // olecranon
        ops.push(add(Ellipsoid(e + oc * 0.25, v(0.24, 0.22, 0.3), frame((fd + (s0 - e).unit()).unit(), oc)), 0.1));
        let spur = vec![e + oc * 0.3, e + oc * 0.62 - fd * 0.2 + up * 0.08, e + oc * 0.78 - fd * 0.55 + up * 0.2];
        // elbow spur
        ops.push(add(Tube::new(&spur, &[cfg.pick(0.32, 0.5), cfg.pick(0.27, 0.5), tipr(cfg, 0.16)], false), 0.06));
    }
    hand(cfg, &mut ops, arms[0].3, v(0.35, -0.6, -0.75), v(0.0, 0.3, -1.0), 0.95, 14.0, 28.0);
    hand(cfg, &mut ops, arms[1].3, v(0.1, -0.9, 0.25), v(0.0, 0.2, 1.0), 0.95, 20.0, 34.0);
    f.apply_ops(&ops);
    f.apply_ops(&flame_ops(cfg, arms[1].3 + v(-0.1, -0.75, 1.15), 1.0, &mut rng, &nfl));
    // head
    let hf = v(0.0, -1.0, 0.12).unit();
    let hu = (v(0.08, 0.15, 1.0) - hf * v(0.08, 0.15, 1.0).dot(hf)).unit();
    let mut hcut = Vec::new();
    let ([head, feat, ear_cut, horns, teeth], pupils) = head_ops(cfg, hc, hf, hu, &mut hcut);
    let skinned =
        head.into_iter().enumerate().map(|(i, o)| if i < 3 { add(Displace(o.prim, skin.clone(), 0.04), o.k) } else { o });
    f.apply_ops(&skinned.collect::<Vec<_>>());
    f.apply_ops(&cuts(hcut));
    f.apply_ops(&feat);
    f.apply_ops(&ear_cut);
    f.apply_ops(&horns);
    f.apply_ops(&teeth);
    if !cfg.fdm {
        f.apply_ops(&pupils.into_iter().map(|e| sub(Cone(e - hu * 0.16, e + hu * 0.16, 0.06, 0.06), 0.02)).collect::<Vec<_>>());
    }
    // wings
    for sx in [-1.0, 1.0] {
        let sh = chest + v(sx * 0.9, 1.05, 1.0);
        let (bones, mut mem) = wing(cfg, sx, sh, pelvis + v(sx * 1.1, 0.8, 0.3));
        mem.extend(bones);
        f.apply_ops(&mem);
    }
    // tail: down onto the book, arching up to a spade
    let root = pelvis + v(0.0, 1.1, -0.35);
    let tail_pts = vec![
        root,
        v(0.3, 3.0, tt + 0.95),
        v(1.0, 4.6, tt + 1.6),
        v(1.4, 6.6, tt + 4.2),
        v(1.2, 7.4, tt + 8.2),
        v(0.8, 6.0, tt + 12.2),
        v(0.6, 3.6, tt + 14.4),
        v(1.2, 1.9, tt + 14.1),
        v(2.3, 1.3, tt + 13.1),
    ];
    let r_end = cfg.pick(0.42, 0.5);
    let (tl, qq) = rtube(&tail_pts, |u: f64| r_end + (0.64 - r_end) * (1.0 - u).powf(1.4) + 0.08 * bump(u, 0.0, 0.08), 8);
    let mut ops = vec![add(Displace(tl, move |p: V3| 0.6 * skin(p), 0.03), 0.1)];
    let dend = (qq[qq.len() - 1] - qq[qq.len() - 4]).unit();
    ops.extend(spade_ops(cfg, qq[qq.len() - 1] - dend * 0.15, dend, perp(v(0.2, 1.0, 0.1), dend), 0.95));
    f.apply_ops(&ops);
    // base dressing: candle in a dish, skull, pebbles
    let mut ops = Vec::new();
    let cc = v(-7.2, -4.6, hh);
    ops.push(add(Cyl::new(cc + v(0.0, 0.0, 0.12), v(0.0, 0.0, 1.0), 1.6, 0.3, 0.12), 0.03)); // dish
    let rim = linspace(0.0, 2.0 * PI, 25).map(|a| cc + v(1.5 * a.cos(), 1.5 * a.sin(), 0.42)).collect::<Vec<_>>();
    ops.push(add(Tube::new(&rim, &vec![cfg.pick(0.2, 0.4); rim.len()], false), 0.04)); // dish lip
    let rd = v(1.85, 1.0, 0.0).unit();
    let ring = linspace(-PI * 0.95, PI * 0.55, 10)
        .map(|a| cc + rd * (1.55 + 0.45 + 0.45 * a.cos()) + v(0.0, 0.0, 0.62 + 0.45 * a.sin()))
        .collect::<Vec<_>>();
    ops.push(add(Tube::new(&ring, &vec![cfg.pick(0.24, 0.5); ring.len()], false), 0.04)); // finger ring
    // wax pool
    ops.push(add(Displace(Ellipsoid(cc + v(0.1, 0.05, 0.45), v(1.1, 1.0, 0.14), M3::ID), grain([(0.03, &n2)]), 0.03), 0.08));
    ops.push(add(Cyl::new(cc + v(0.0, 0.0, 1.9), v(0.0, 0.0, 1.0), 0.82, 1.45, 0.08), 0.06)); // candle
    ops.push(add(Ellipsoid(cc + v(0.1, -0.05, 3.32), v(0.86, 0.84, 0.16), M3::ID), 0.08)); // melted lip
    for (a, ll) in [(30.0_f64, 2.1_f64), (150.0, 1.1), (260.0, 2.5), (330.0, 0.8)] {
        // running drips
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let z0 = cc + v(0.0, 0.0, 3.32);
        let pts = vec![
            z0 + d * 0.72,
            z0 + d * 0.92 - v(0.0, 0.0, 0.25),
            z0 + d * 0.9 - v(0.0, 0.0, ll * 0.6),
            z0 + d * 0.92 - v(0.0, 0.0, ll),
        ];
        let rd = cfg.pick(0.3, 0.5);
        ops.push(add(Tube::new(&pts, &[rd * 0.95, rd, rd * 0.95, rd * 1.05], false), 0.06));
        ops.push(add(
            Ellipsoid(pts[pts.len() - 1] + d * 0.03 - v(0.0, 0.0, 0.05), v(rd * 1.1, rd * 1.1, rd * 1.25), M3::ID),
            0.05,
        ));
    }
    f.apply_ops(&ops);
    f.apply_ops(&vec![sub(Ellipsoid(cc + v(0.05, 0.0, 3.58), v(0.4, 0.38, 0.24), M3::ID), 0.12)]); // dished top
    let mut ops = Vec::new();
    let wk = vec![cc + v(0.0, 0.0, 3.25), cc + v(0.05, 0.0, 3.6), cc + v(0.18, -0.05, 3.9)];
    ops.push(add(Tube::new(&wk, &vec![rf(cfg, 0.13); 3], false), 0.04)); // bent wick
    ops.extend(flame_ops(cfg, cc + v(0.15, -0.05, 4.4), 0.52, &mut rng, &nfl));
    let (sk, _) = undead::skull_ops(cfg, v(6.4, -6.0, hh + 1.62), rot(14.0, 0.0, -35.0), 0.7, 6.0, false);
    ops.extend(sk);
    for (c, r) in [([-6.6, 4.6], 0.75), ([-5.4, 5.9], 0.5), ([7.4, 3.8], 0.7), ([3.8, -8.6], 0.55), ([-3.0, -8.4], 0.45)] {
        ops.push(add(
            Displace(
                Ellipsoid(v(c[0], c[1], hh + 0.15), v(r * 1.2, r, r * 0.7), rot(0.0, 0.0, rng.uniform(0.0, 180.0))),
                grain([(0.05, &n2)]),
                0.05,
            ),
            0.15,
        ));
    }
    f.apply_ops(&ops);
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let fig = f.to_solid()?;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let out = base.union(&fig);
    let fig_top = out.bounding_box().ok_or("empty figure")?.max()[2] - hh;
    figure(out, &[("fig_top", fig_top)])
}

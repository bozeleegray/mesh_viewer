//! Harpy, Medium, 25 mm base: a vulture-winged woman perched on a crag, head thrown back in her luring
//! song, wings half raised and mantled over her prey, talons hooked over the lip of the rock.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::fur::catmull;
use crate::kits::limbs::FlatCone;
use crate::kits::monster::num::{arange, arclen, FieldExt};
use crate::kits::monster::{human, kobold, undead};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Op, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 25.0;

fn grad(f: &Field, p: V3) -> V3 {
    f.grad(p, f.h).unit()
}

fn bump(u: f64, c: f64, w: f64) -> f64 {
    (-((u - c) / w).powi(2)).exp()
}

/// One Tube primitive along pts with radius rfun(u), u the normalised arc length.
fn seam(ops: &mut Vec<Op>, pts: &[V3], rfun: impl Fn(f64) -> f64, k: f64) {
    let l = arclen(pts);
    let u = l.iter().map(|&a| a / l[l.len() - 1]).collect::<Vec<_>>();
    ops.push(add(Tube::new(pts, &u.iter().copied().map(rfun).collect::<Vec<_>>(), false), k));
}

/// Flight feather: a flat vane from root along d (length L, max half width w) in the plane with
/// normal nrm, narrow at the quill, widest past the middle, tapering to a rounded point; a raised shaft
/// on the upper face (resin).
fn feather(cfg: &Cfg, ops: &mut Vec<Op>, root: V3, d: V3, l: f64, w: f64, nrm: V3, t: f64, k: f64) {
    let d = (d - nrm * d.dot(nrm)).unit();
    let side = nrm.cross(d);
    let (a, m, b) = (root, root + d * l * 0.6, root + d * l);
    ops.push(add(FlatCone::new(a, m, cfg.r_feature(0.45 * w), cfg.r_feature(w), t, side).rounded(0.3 * t), k));
    ops.push(add(FlatCone::new(m, b, cfg.r_feature(w), cfg.r_feature(0.3), t, side).rounded(0.3 * t), k * 0.7));
    if !cfg.fdm {
        ops.push(add(Cone(a + d * 0.3 * l + nrm * t * 0.45, b - d * 0.12 * l + nrm * t * 0.45, 0.09, 0.07), 0.02));
    }
}

/// Contour feather lying on the surface at p, its free end lifted along flow (shingled).
fn plate(
    cfg: &Cfg,
    ops: &mut Vec<Op>,
    p: V3,
    nrm: V3,
    flow: V3,
    length: f64,
    w_root: f64,
    w_tip: f64,
    t: f64,
    lift: f64,
    sink: f64,
    k: f64,
) {
    let flow = flow - nrm * flow.dot(nrm);
    if flow.len() < 0.001 {
        return;
    }
    let flow = flow.unit();
    let side = nrm.cross(flow);
    let a = p - flow * length * 0.3 - nrm * sink;
    let b = p + flow * length * 0.7 + nrm * lift;
    ops.push(add(FlatCone::new(a, b, cfg.r_feature(w_root), cfg.r_feature(w_tip), t, side).rounded(0.22 * t), k));
}

/// Raised, half-spread feathered wing from shoulder sh. Returns (bone, feather and covert ops) and the tip of the hand.
fn wing(cfg: &Cfg, sx: f64, sh: V3, t: f64) -> ([Vec<Op>; 3], V3) {
    let el = sh + v(sx * 2.3, 2.1, 1.0);
    let wr = el + v(sx * 2.5, -0.7, 2.6);
    let h = (wr - el).unit();
    let s = v(sx * 0.45, 1.0, -0.55);
    let s = (s - h * s.dot(h)).unit();
    let mut nrm = h.cross(s).unit();
    if nrm[1] > 0.0 {
        // upper face toward the front/out
        nrm = -nrm;
    }
    let hand_tip = wr + h * 1.5;
    let mut bones = Vec::new();
    let arm = kobold::catmull(&[sh, (sh + el) * 0.5 + v(0.0, 0.0, 0.35), el, (el + wr) * 0.5 + v(sx * 0.1, 0.0, 0.1), wr, hand_tip], 6);
    let arm_r = |u: f64| {
        let r = 1.05 - 0.5 * u;
        cfg.r_haft(0.45).max(r + 0.15 * bump(u, 0.18, 0.12) + 0.1 * bump(u, 0.42, 0.06) + 0.08 * bump(u, 0.75, 0.06))
    };
    seam(&mut bones, &arm, &arm_r, 0.35);
    // small clawed hand jutting forward from the leading edge at the wrist
    let fwd = (v(sx * 0.1, -1.0, -0.25) - h * v(sx * 0.1, -1.0, -0.25).dot(h)).unit();
    let palm = wr + fwd * 0.45 + h * 0.15;
    bones.push(add(Ellipsoid(palm, v(0.5, 0.55, 0.42), M3([fwd.cross(h), fwd, h])), 0.2));
    for j in [-1.0, 0.0, 1.0] {
        let dj = (fwd + h * 0.32 * j).unit();
        let p0 = palm + dj * 0.3;
        let p1 = p0 + dj * 0.75 - nrm * 0.05;
        let p2 = p1 + dj * 0.55 + v(0.0, 0.0, -0.35);
        let p3 = p2 + dj * 0.2 + v(0.0, 0.0, -0.5);
        let line = kobold::catmull(&[p0, p1, p2, p3], 4);
        seam(
            &mut bones,
            &line,
            &(|u: f64| {
                if u < 0.65 {
                    cfg.r_feature(0.42 - 0.06 * u)
                } else {
                    cfg.r_feature(0.38) + (cfg.r_feature(0.3) - cfg.r_feature(0.38)) * (u - 0.65) / 0.35
                }
            }),
            0.06,
        );
    }
    let mut feathers = Vec::new();
    // primaries: roots along the hand, fanning from along the hand toward the trailing edge
    let lp = vec![5.0, 6.0, 6.5, 6.4, 6.1, 5.6, 5.1, 4.7];
    for i in 0..8 {
        let a = (-14.0 + 15.5 * i as f64 + 2.5 * (i as f64 * 2.3).sin()).to_radians(); // fanned, slightly irregular
        let d = (h * a.cos() + s * a.sin() + nrm * (0.05 * (i as f64 - 3.5))).unit();
        let root = hand_tip - h * (0.2 * i as f64) + nrm * (0.13 * i as f64 - 0.5);
        feather(cfg, &mut feathers, root, d, lp[i] * (1.0 + 0.06 * (i as f64 * 1.7).sin()), 0.62 + 0.03 * i as f64, nrm, t, 0.03);
    }
    // secondaries along the forearm, tertials along the humerus
    for i in 0..8 {
        let u = (i as f64 + 0.5) / 8.0;
        let root = wr + (el - wr) * u + nrm * (0.55 + 0.06 * i as f64 - 1.0);
        let d = (s + h * (0.35 * (1.0 - u))).unit();
        feather(cfg, &mut feathers, root, d, 4.2 - 0.6 * u, 0.7, nrm, t, 0.03);
    }
    for i in 0..4 {
        let u = (i as f64 + 0.5) / 4.0;
        let root = el + (sh - el) * u * 0.85 + nrm * (0.0 + 0.05 * i as f64 - 0.4);
        let d = (s - h * 0.15 * u).unit();
        feather(cfg, &mut feathers, root, d, 3.6 - 0.6 * u, 0.72, nrm, t, 0.03);
    }
    // covert rows over the roots, both faces
    let mut coverts = Vec::new();
    for (row, (off, l, w)) in [(0.35, 2.1, 0.5), (0.1, 1.4, 0.42)].into_iter().enumerate() {
        for i in 0..12 {
            let u = (i as f64 + 0.5) / 12.0;
            let mut p = if u < 0.999 { wr + (el - wr) * u } else { el };
            if i >= 9 {
                p = el + (sh - el) * ((i as f64 - 8.5) / 4.0);
            }
            let d = (s + h * 0.3 * (1.0 - u)).unit();
            for face in [1.0, -1.0] {
                let q = p + d * off + nrm * face * (0.55 + 0.15 * row as f64);
                plate(cfg, &mut coverts, q, nrm * face, d, l, w * 0.7, w, t, 0.03, 0.25, 0.03);
            }
        }
        for i in 0..4 {
            // over the primary roots on the hand
            let q0 = hand_tip - h * (0.45 * i as f64 + 0.2);
            let d = (h * (1.0 - 0.25 * i as f64) + s * 0.25 * i as f64).unit();
            for face in [1.0, -1.0] {
                plate(
                    cfg,
                    &mut coverts,
                    q0 + nrm * face * (0.55 + 0.15 * row as f64),
                    nrm * face,
                    d,
                    l * 0.9,
                    w * 0.7,
                    w,
                    t,
                    0.03,
                    0.25,
                    0.03,
                );
            }
        }
    }
    ([bones, feathers, coverts], hand_tip)
}

/// Feathered thigh mass, bare scaly tarsus forward and down to three gripping front toes curling over
/// the front lip of the crag (top at t_top, front face at y = -2.75) and a hind toe. Returns hock and ankle.
fn leg(cfg: &Cfg, ops: &mut Vec<Op>, sx: f64, hip: V3, t_top: f64) -> (V3, V3) {
    let hock = v(sx * 2.15, 1.55, t_top + 1.6);
    let ankle = v(sx * 2.25, -0.65, t_top + 0.55);
    // thigh "trousers"
    let c = (hip + hock) * 0.5 + v(sx * 0.2, -0.4, 0.4);
    ops.push(add(Ellipsoid(c, v(1.6, 2.2, 1.55), rot(-10.0, 0.0, sx * 8.0)), 0.6));
    let (tp, _) = catmull(&[hip + (hock - hip) * 0.6, hock, hock + (ankle - hock) * 0.5, ankle], 5);
    let shank = |u: f64| cfg.r_haft(0.72 - 0.12 * u) + 0.1 * bump(u, 0.3, 0.1) + 0.08 * bump(u, 1.0, 0.08);
    seam(ops, &tp, shank, 0.2);
    let mut toes = Vec::new();
    for dx in [-0.62, 0.0, 0.62] {
        let x0 = ankle[0] + sx * dx * 0.3;
        let x1 = ankle[0] + dx * 1.15;
        toes.push(vec![
            ankle,
            v(x0 + (x1 - x0) * 0.5, -1.55, t_top + 0.42),
            v(x1, -2.45, t_top + 0.35),
            v(x1, -3.02, t_top - 0.1),
            v(x1, -3.15, t_top - 0.75),
            v(x1, -2.45, t_top - 1.45),
        ]);
    }
    toes.push(vec![ankle, ankle + v(sx * 0.1, 0.8, -0.3), ankle + v(sx * 0.15, 1.55, -0.45), ankle + v(sx * 0.15, 1.9, -0.95)]);
    for pts in &toes {
        let n = pts.len();
        let toe_r = |u: f64| {
            if u < 0.68 {
                let knuckles: f64 = (1..n - 2).map(|k| 0.05 * bump(u, k as f64 / (n - 1) as f64, 0.05)).sum();
                cfg.r_haft(0.5 - 0.1 * u) + knuckles
            } else {
                let r = cfg.r_haft(0.44);
                r + (cfg.tip(0.1) - r) * ((u - 0.68) / 0.32).powf(0.9)
            }
        };
        seam(ops, &catmull(pts, 5).0, toe_r, 0.07);
        for &p in &pts[1..n - 2] {
            ops.push(add(Ellipsoid(p - v(0.0, 0.0, 0.18), v(0.42, 0.42, 0.26), M3::ID), 0.1));
            // digital pad
        }
    }
    (hock, ankle)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 313;
    let mut rng = Rng::new(seed);
    let dd_ = DIAM;
    let (_, top, r_top) = base_dims(dd_);
    let h = cfg.vox(cfg.pick(0.09, 0.1));
    let mut f = Field::new(v(-r_top, -r_top, top - 0.7), v(r_top, r_top, top + 27.5), h);
    let (n1, n2) = (Arc::new(Noise3::new(0.9, seed + 1)), Arc::new(Noise3::new(1.6, seed + 2)));
    let fine = !cfg.fdm;
    let tt = cfg.pick(0.72, 1.05); // feather plate thickness
    let s = cfg.pick(1.0, 1.2); // contour feather size factor
    let t_top = top + 4.8; // top of the crag
    let value = n1.clone();
    let skin = move |p: V3| 0.015 * value.at(p);
    let lean = rot(16.0, 0.0, -6.0);
    let pc = v(0.0, 0.85, t_top + 3.6);
    let tor = |q: V3| pc + lean * q;
    let up_t = lean * v(0.0, 0.0, 1.0);
    // --------------------------------------------------------------- torso, neck, head
    let mut ops = Vec::new();
    ops.push(add(Ellipsoid(tor(v(0.0, 0.2, 0.0)), v(2.35, 2.15, 1.9), lean), 0.0)); // hips
    ops.push(add(Displace(Ellipsoid(tor(v(0.0, -0.05, 2.5)), v(1.7, 1.3, 1.85), lean), skin.clone(), 0.03), 1.0)); // waist
    ops.push(add(Displace(Ellipsoid(tor(v(0.0, 0.05, 4.85)), v(2.1, 1.45, 2.0), lean), skin.clone(), 0.03), 1.1)); // rib cage
    ops.push(add(Ellipsoid(tor(v(0.0, 0.45, 5.8)), v(2.1, 1.05, 1.6), lean), 0.8)); // upper back
    let sh = [-1.0, 1.0].map(|sx| tor(v(sx * 2.45, 0.35, 6.45)));
    for sx in [-1.0, 1.0] {
        ops.push(add(Displace(Sphere(sh[usize::from(sx > 0.0)], 0.95), skin.clone(), 0.03), 0.7)); // deltoid
        ops.push(add(Ellipsoid(tor(v(sx * 0.95, -1.15, 5.0)), v(0.95, 0.62, 0.8), lean), 0.5)); // bust (under feathers)
        ops.push(add(Ellipsoid(tor(v(sx * 1.25, 1.35, 5.9)), v(0.85, 0.3, 1.05), lean * rot(-8.0, 0.0, sx * 10.0)), 0.4)); // shoulder blades
        ops.push(add(Cone(tor(v(sx * 0.35, -1.0, 7.05)), tor(v(sx * 2.3, -0.2, 6.95)), 0.26, 0.26), 0.3));
        // collarbones
    }
    let h_r = rot(-16.0, 0.0, -14.0);
    let hc = tor(v(0.0, -0.55, 9.55)) + v(0.0, 0.0, 0.1);
    let neck0 = tor(v(0.0, 0.2, 6.6));
    let neck1 = hc + h_r * v(0.0, 0.3, -1.6) * 0.86;
    ops.push(add(Displace(Cone(neck0, neck1, 1.05, 0.82), skin, 0.03), 0.55));
    let (hb, hdet) = human::head_at(cfg, hc, h_r, 0.86, false, false, 0.88, false);
    let pt = |q: V3| hc + h_r * (q * 0.86);
    ops.extend(hb);
    let hips = [-1.0, 1.0].map(|sx| tor(v(sx * 1.55, 0.3, -0.4)));
    let legs = [-1.0, 1.0].map(|sx| leg(cfg, &mut ops, sx, hips[usize::from(sx > 0.0)], t_top));
    f.apply_ops(&ops);
    // face details, then the singing mouth opened through the lips
    f.apply_ops(&hdet);
    f.sub(Ellipsoid(pt(v(0.0, -2.3, -1.55)), v(0.36, 0.5, 0.3) * 0.86, h_r), 0.06);
    if fine {
        for sx in [-1.0, 1.0] {
            f.sub(Ellipsoid(pt(v(sx * 0.6, -2.0, 0.42)), v(0.32, 0.12, 0.06), h_r * rot(0.0, sx * 12.0, 0.0)), 0.05);
            // brow crease, raised in song
        }
    }
    // --------------------------------------------------------------- shingled contour feathers: breast, belly, hips, thighs
    let mut ops = Vec::new();
    let down_t = -up_t;
    let back = v(0.0, 1.0, 0.0);
    for (zi, zl) in arange(-1.6, 5.75, 0.7 * s).enumerate() {
        let o = tor(v(0.0, 0.15, zl));
        let nring = 24;
        for j in 0..nring {
            let a = 2.0 * PI * (j as f64 + 0.5 * (zi % 2) as f64) / nring as f64 + rng.uniform(-0.05, 0.05);
            let d = lean * v(a.sin(), -a.cos(), 0.0);
            if zl > 4.4 && lean.inv(d).dot(v(0.0, 1.0, 0.0)) > 0.2 {
                continue; // bare upper back between the wings
            }
            let pt = f.surface_point(o, d, 6.0);
            let Some(pt) = pt else {
                continue;
            };
            if pt[2] < t_top + 0.3 {
                continue;
            }
            let nrm = grad(&f, pt);
            let flow = (down_t * 0.9 + back * 0.25 + V3(std::array::from_fn(|_| rng.normal(0.0, 0.05)))).unit();
            let sc = rng.uniform(0.9, 1.1) * s;
            let l = if zl < 5.2 { 1.4 * sc } else { 1.15 * sc };
            plate(cfg, &mut ops, pt, nrm, flow, l, 0.34 * sc, 0.9 * sc, tt, 0.05, 0.28, 0.03);
        }
    }
    for sx in [-1.0, 1.0] {
        let (hock, _) = legs[usize::from(sx > 0.0)];
        let c = (hips[usize::from(sx > 0.0)] + hock) * 0.5 + v(sx * 0.2, -0.4, 0.4);
        for (zi, z) in arange(hock[2] + 0.4, hips[usize::from(sx > 0.0)][2] + 0.6, 0.75 * s).enumerate() {
            for j in 0..12 {
                let a = 2.0 * PI * (j as f64 + 0.5 * (zi % 2) as f64) / 12.0;
                let d = v(a.sin(), -a.cos(), 0.0);
                let pt = f.surface_point(v(c[0], c[1], z), d, 4.0);
                let Some(pt) = pt else {
                    continue;
                };
                if pt[2] < t_top + 0.35 {
                    continue;
                }
                plate(cfg, &mut ops, pt, grad(&f, pt), v(0.0, 0.2, -1.0), 1.35 * s, 0.32 * s, 0.82 * s, tt, 0.05, 0.28, 0.03);
            }
        }
    }
    f.apply_ops(&ops);
    // neckline: a row of slightly longer, pointed feathers across the breast, tips down
    let mut ops = Vec::new();
    for j in 0..15 {
        let a = (-95.0 + 190.0 * j as f64 / 14.0).to_radians();
        let d = lean * v(a.sin(), -a.cos(), 0.0);
        let Some(pt) = f.surface_point(tor(v(0.0, 0.1, 5.9)), d, 5.0) else {
            continue;
        };
        let nrm = grad(&f, pt);
        let fl = (down_t - nrm * down_t.dot(nrm)).unit();
        let side = nrm.cross(fl);
        let (a0, a1, a2) = (pt - nrm * 0.25, pt + fl * 0.9 * s + nrm * 0.08, pt + fl * 1.7 * s + nrm * 0.12);
        ops.push(add(FlatCone::new(a0, a1, cfg.r_feature(0.3 * s), cfg.r_feature(0.48 * s), tt, side).rounded(0.22 * tt), 0.03));
        ops.push(add(FlatCone::new(a1, a2, cfg.r_feature(0.48 * s), cfg.r_feature(0.3), tt, side).rounded(0.22 * tt), 0.02));
    }
    f.apply_ops(&ops);
    // --------------------------------------------------------------- tail fan over the back of the crag
    let mut ops = Vec::new();
    let root = tor(v(0.0, 1.9, -0.6));
    let tnrm = v(0.0, 0.35, 1.0).unit();
    for i in 0..7 {
        let a = (-36.0 + 12.0 * i as f64).to_radians();
        let d = v(a.sin(), a.cos(), -0.42).unit();
        let l = 5.4 - 0.25 * (i as f64 - 3.0).abs();
        feather(cfg, &mut ops, root + tnrm * (0.12 * (i as f64 - 3.0).abs() - 0.3) - d * 0.5, d, l, 0.68, tnrm, tt, 0.03);
    }
    for i in 0..5 {
        // upper tail coverts
        let a = (-28.0 + 14.0 * i as f64).to_radians();
        let d = v(a.sin(), a.cos(), -0.35).unit();
        plate(cfg, &mut ops, root + tnrm * 0.55 + d * 0.3, tnrm, d, 2.2 * s, 0.35 * s, 0.65 * s, tt, 0.06, 0.28, 0.03);
    }
    f.apply_ops(&ops);
    // --------------------------------------------------------------- wings
    let mut wing_tip_r: f64 = 0.0;
    for sx in [-1.0, 1.0] {
        let ([bones, feathers, coverts], tip) = wing(cfg, sx, sh[usize::from(sx > 0.0)], tt);
        f.apply_ops(&bones);
        f.apply_ops(&feathers);
        f.apply_ops(&coverts);
        wing_tip_r = wing_tip_r.max(tip[0].hypot(tip[1]));
    }
    // --------------------------------------------------------------- hair: a centre-parted mane swept back
    let mut ops = Vec::new();
    let (h_x, h_y, h_z) = (h_r.0[0], h_r.0[1], h_r.0[2]);
    ops.push(add(Ellipsoid(pt(v(0.0, 0.4, 0.5)), v(2.05, 2.3, 2.1) * 0.86, h_r), 0.3)); // hair mass on the skull
    f.apply_ops(&ops);
    let mut ops = Vec::new();
    let mut strands = 0.0;
    for i in 0..cfg.pick(40.0, 26.0) as usize {
        let side = if i % 2 != 0 { -1.0 } else { 1.0 };
        let az = (side * rng.uniform(12.0, 115.0)).to_radians(); // from the parting round to the nape
        let el = rng.uniform(5.0, 60.0).to_radians();
        let dl = v(az.sin() * el.cos(), az.cos() * el.cos() * 0.6 + 0.4, el.sin());
        let dl = dl.unit();
        let d = h_r * dl;
        let Some(q) = f.surface_point(hc, d, 5.0) else {
            continue;
        };
        let xs = side * rng.uniform(0.1, 1.5);
        let zt = rng.uniform(2.4, 4.2);
        let p1 = q + d * 0.2 + h_y * 0.6;
        let p2 = tor(v(xs * 0.6, 1.25, 7.6)) + h_x * side * 0.2;
        let p3 = tor(v(xs, 1.45, 5.6));
        let p4 = tor(v(xs * 1.1 + rng.uniform(-0.3, 0.3), 0.95, zt));
        let line = kobold::catmull(&[q - d * 0.2, p1, p2, p3, p4], 5);
        seam(
            &mut ops,
            &line,
            &(|u: f64| {
                if u < 0.85 {
                    cfg.r_feature(0.5 - 0.22 * u)
                } else {
                    cfg.r_feature(0.3).max(cfg.r_feature(0.5 - 0.22 * 0.85) * (1.0 - (u - 0.85) * 2.5) + 0.1)
                }
            }),
            0.18,
        );
        strands += 1.0;
    }
    // two locks falling forward over the collarbones
    for sx in [-1.0, 1.0] {
        let Some(q) = f.surface_point(hc, h_r * v(sx * 0.85, -0.25, 0.45).unit(), 5.0) else {
            continue;
        };
        let cb = tor(v(sx * 1.5, -0.95, 6.8));
        let line = kobold::catmull(
            &[
                q - h_r * v(0.0, 0.0, 0.2),
                q + h_x * sx * 0.5 - h_z * 1.2,
                cb + v(sx * 0.1, -0.35, 1.0),
                cb + v(0.0, -0.45, -0.6),
                cb + v(sx * 0.1, -0.3, -1.6),
            ],
            5,
        );
        seam(&mut ops, &line, &(|u: f64| cfg.r_feature(0.55 - 0.2 * u)), 0.12);
    }
    f.apply_ops(&ops);
    if fine {
        // strand grooves over the crown from the parting
        let mut ops = Vec::new();
        for sx in [-1.0, 1.0] {
            for k in 0..5 {
                let a0 = f.surface_point(hc, h_r * v(sx * 0.08, -0.55 + 0.1 * k as f64, 1.0).unit(), 5.0);
                let a1 = f.surface_point(hc, h_r * v(sx * 1.0, 0.1 + 0.15 * k as f64, 0.35).unit(), 5.0);
                if let (Some(a0), Some(a1)) = (a0, a1) {
                    let mid = f.surface_point(hc, ((a0 + a1) * 0.5 - hc).unit(), 5.0);
                    if let Some(mid) = mid {
                        ops.push(sub(Cone(a0, mid, 0.07, 0.07), 0.03));
                        ops.push(sub(Cone(mid, a1, 0.07, 0.07), 0.03));
                    }
                }
            }
        }
        f.apply_ops(&ops);
    }
    // --------------------------------------------------------------- tarsus scutes
    if fine {
        let mut ops = Vec::new();
        for sx in [-1.0, 1.0] {
            let (hock, ankle) = legs[usize::from(sx > 0.0)];
            let ax = (ankle - hock).unit();
            let fwd = (v(0.0, -1.0, 0.3) - ax * v(0.0, -1.0, 0.3).dot(ax)).unit();
            let sd = ax.cross(fwd);
            for t in linspace(0.2, 0.85, 6) {
                let o = hock + (ankle - hock) * t;
                let ring = linspace(-1.3, 1.3, 9)
                    .map(|a| f.surface_point(o, (fwd * a.cos() + sd * a.sin()).unit(), 2.0))
                    .flatten()
                    .collect::<Vec<_>>();
                for (p0, p1) in ring.windows(2).map(|w| (w[0], w[1])) {
                    ops.push(sub(Cone(p0, p1, 0.09, 0.09), 0.03));
                }
            }
        }
        f.apply_ops(&ops);
    }
    // --------------------------------------------------------------- clip, mesh the figure
    f.map(|p, d| d.max(top - 0.6 - p[2]));
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.25)));
    let fig = f.to_solid()?;
    // --------------------------------------------------------------- crag, skull, bones, moulted feathers, pebbles
    let mut g = Field::new(v(-r_top, -r_top, top - 0.7), v(r_top, r_top, t_top + 1.0), cfg.vox(0.1));
    let mut gops = Vec::new();
    let crag_r = rot(0.0, 2.0, -6.0);
    let value = n2.clone();
    let rock = move |p: V3| 0.3 * value.at(p) + 0.08 * n1.at(p);
    gops.push(add(Displace(Cuboid(v(0.1, 0.7, top + 2.0), v(4.1, 3.35, 2.8), 0.7, crag_r), rock.clone(), 0.35), 0.0));
    gops.push(add(Displace(Cuboid(v(-3.1, 2.9, top + 1.3), v(2.3, 2.0, 1.9), 0.5, rot(8.0, -12.0, 34.0)), rock.clone(), 0.3), 0.35));
    gops.push(add(Displace(Cuboid(v(3.5, 2.4, top + 0.9), v(1.7, 1.6, 1.4), 0.45, rot(-10.0, 14.0, -22.0)), rock.clone(), 0.3), 0.3));
    gops.push(add(Displace(Cuboid(v(1.8, -3.6, top + 0.5), v(1.2, 0.9, 0.8), 0.35, rot(6.0, 10.0, 50.0)), rock.clone(), 0.25), 0.25));
    for (c, e, rz) in [([-6.6, 1.0], v(1.0, 0.8, 0.6), 20.0), ([6.8, 4.4], v(0.9, 0.7, 0.55), -35.0), ([-1.6, 6.4], v(0.8, 0.7, 0.5), 60.0)]
    {
        gops.push(add(Displace(Cuboid(v(c[0], c[1], top + 0.2), e, 0.25, rot(rz * 0.3, -rz * 0.2, rz)), rock.clone(), 0.2), 0.15));
    }
    gops.push(sub(Cuboid(v(2.6, -2.2, t_top + 0.25), v(1.0, 1.4, 0.7), 0.2, rot(20.0, -25.0, 30.0)), 0.1)); // fractured corner
    if fine {
        let crack = [v(-1.0, -2.85, t_top - 0.4), v(-0.6, -2.95, top + 3.0), v(-1.2, -2.9, top + 1.6), v(-0.8, -2.8, top + 0.3)]
            .into_iter()
            .collect::<Vec<_>>();
        for (p0, p1) in crack.windows(2).map(|w| (w[0], w[1])) {
            gops.push(sub(Cone(p0, p1, 0.13, 0.13), 0.03));
        }
    }
    g.apply_ops(&gops);
    let mut gops = Vec::new();
    let sk_c = v(-5.2, -5.6, top + 2.05);
    let (sk, _) = undead::skull_ops(cfg, sk_c, rot(6.0, 0.0, -38.0), 0.95, 0.0, false);
    gops.extend(sk);
    // femur and a broken rib
    let (fa, fb) = (v(3.4, -6.6, top + 0.45), v(7.6, -3.6, top + 0.45));
    gops.push(add(Cone(fa, fb, 0.5, 0.45), 0.05));
    for (c, dd) in [(fa, (fa - fb).unit()), (fb, (fb - fa).unit())] {
        let side = dd.cross(v(0.0, 0.0, 1.0)).unit();
        gops.push(add(Sphere(c + side * 0.35, 0.55), 0.15));
        gops.push(add(Sphere(c - side * 0.35, 0.5), 0.15));
    }
    let rib = kobold::catmull(&[v(-7.8, 2.0, top + 0.3), v(-8.6, 0.2, top + 0.9), v(-7.9, -1.6, top + 0.4)], 5);
    seam(&mut gops, &rib, &(|_| cfg.r_haft(0.4)), 0.06);
    // two moulted feathers lying on the ground
    for (c, yaw, l) in [([5.6, 6.6], 30.0, 4.2), ([-1.5, -8.6], -70.0, 3.6)] {
        let d = v(f64::to_radians(yaw).cos(), f64::to_radians(yaw).sin(), 0.05);
        feather(cfg, &mut gops, v(c[0], c[1], top + 0.3) - d * l / 2.0, d, l, 0.62, v(0.0, 0.0, 1.0), cfg.pick(0.55, 1.0), 0.03);
    }
    for (x, y, r) in
        [(8.8, 2.8, 0.6), (-2.4, 9.4, 0.55), (6.8, -6.8, 0.5), (1.8, 9.0, 0.6), (-9.2, -3.6, 0.5), (-6.4, 6.6, 0.65), (9.0, -1.0, 0.45)]
    {
        let value = n2.clone();
        gops.push(add(
            Displace(
                Ellipsoid(v(x, y, top + 0.05), v(r * 1.2, r, r * 0.7), rot(0.0, 0.0, x * 17.0)),
                move |p: V3| 0.05 * value.at(p),
                0.05,
            ),
            0.15,
        ));
    }
    g.apply_ops(&gops);
    g.map(|p, d| d.max(top - 0.6 - p[2]));
    g.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.25)));
    let ground = g.to_solid()?;
    let base = textured_base(dd_, Style::Rocky, seed, cfg)?;
    let out = base.union(&ground).union(&fig);
    let top = out.bounding_box().map_or(0.0, |b| b.max()[2]) - top; // -> info
    let solid = out;
    Ok(Built { pieces: vec![("", solid)], info: vec![("strands", strands), ("wing_tip_r", wing_tip_r), ("top", top)] })
}

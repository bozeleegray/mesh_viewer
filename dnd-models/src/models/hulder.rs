//! Hulder, Medium, 25 mm base: the seductive forest spirit of Norse (Scandinavian) folklore, beautiful from the front like a young farm woman, but with a cow's tail and a back hollow like a rotten tree, disguised under long clothing. She stands at the edge of a mountain pasture with long loose hair, one hand raised to beckon, a wooden milk pail on her other arm, her tufted cow's tail peeking out under the hem of her skirt and her back, seen from behind, hollowed like an old trunk.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, basis, interp, linspace, v};
use crate::kits::garb::{Dress, apron_ops};
use crate::kits::pose;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::prims::{Inter, Plane};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const SC: f64 = 0.77;
const CROWN: f64 = 23.2;

fn stance(hh: f64) -> Pose {
    let g = hh - 0.1;
    let za = g + 1.35 * SC;
    let mut p = Pose {
        scale: SC,
        head_scale: 1.17,
        pelvis: v(0.0, -0.3, 0.0),
        span_mul: 0.88,
        arm_mul: 1.02,
        head_rot: v(5.0, 6.0, -12.0),
        ankle: Sides(v(-1.1, -0.5, za), v(1.1, -0.1, za)),
        hand: Sides(v(-4.7, -3.6, 0.0), v(4.9, -3.9, 0.0)),
        elbow_pole: Sides(v(-1.0, 0.2, -0.8), v(0.8, 0.8, -0.5)),
        ..Pose::default()
    };
    let jt = p.solve();
    p.pelvis = v(0.0, -0.3, hh + CROWN - (jt.crown[2] - jt.pelvis[2]));
    let jt = p.solve();
    p.hand = Sides(v(-4.6, -3.0, jt.head[2] - 1.6), v(4.9, -3.6, jt.pelvis[2] + 3.0));
    p
}

/// Slim hand: the right one raised, fingers curling back toward her; the left one relaxed over the pail.
fn hand_ops(cfg: &Cfg, jt: &Joints, sx: f64) -> Vec<Op> {
    let (wr, hd) = (jt.wrist[sx], jt.hand[sx]);
    let f;
    let pn;
    if sx == -1.0 {
        f = v(-0.05, -0.15, 1.0).unit();
        pn = v(0.25, 1.0, 0.1).unit();
    } else {
        f = (hd - jt.elbow[sx]).unit();
        pn = v(-0.3, 0.0, -1.0).unit();
    }
    let pn = (pn - f * pn.dot(f)).unit();
    let sd = pn.cross(f);
    let pc = wr + f * 0.65;
    let mut ops = vec![
        add(Ellipsoid(pc, v(0.62, cfg.r_feature(0.34), 0.72), M3([sd, pn, f])), 0.2),
        add(Cone(wr - f * 0.3, pc, 0.48, 0.45), 0.2),
    ];
    for i in 0..4 {
        let x = -0.48 + 0.32 * i as f64;
        let curl = if sx == -1.0 { 0.15 + 0.3 * i as f64 } else { 0.35 };
        let a = pc + sd * x + f * 0.5;
        let b = a + (f + pn * curl * 0.6).unit() * 0.75;
        let c = b + (f * (1.0 - curl).max(0.0) + pn * (0.3 + curl)).unit() * 0.65;
        ops.push(add(Cone(a, b, cfg.r_feature(0.21), cfg.r_feature(0.19)), 0.05));
        ops.push(add(Cone(b, c, cfg.r_feature(0.19), cfg.r_feature(0.17)), 0.04));
    }
    ops.push(add(Cone(pc - sd * 0.5, pc - sd * 0.95 + f * 0.55 + pn * 0.45, cfg.r_feature(0.25), cfg.r_feature(0.2)), 0.1));
    ops
}

/// Stave milk pail with its rim at c (axis vertical); the bail rises over the forearm at `top`.
fn pail(cfg: &Cfg, f: &mut Field, c: V3, top: V3) {
    let up = v(0.0, 0.0, 1.0);
    let (hgt, r0, r1) = (3.4, 1.35, 1.7);
    let bot = c - up * hgt;
    let body = move |p: V3| {
        let r = (p[0] - c[0]).hypot(p[1] - c[1]);
        let t = ((p[2] - bot[2]) / hgt).clamp(0.0, 1.0);
        let a = (p[1] - c[1]).atan2(p[0] - c[0]);
        let groove = 0.16 * (1.0 - (5.0 * a).sin().abs() / 0.35).clamp(0.0, 1.0);
        (r - (r0 + (r1 - r0) * t) + groove).max((bot[2] - p[2]).max(p[2] - c[2]))
    };
    f.add(Func(body, bot - v(2.0, 2.0, 0.2), c + v(2.0, 2.0, 0.2)), 0.05);
    let wall = cfg.pick(0.5, 1.05);
    f.sub(Cone(c - up * 1.1, c + up * 0.6, r1 - wall - 0.12, r1 - wall), 0.05); // open top with milk inside
    for z in [0.55, hgt - 0.8] {
        f.add(Ring(bot + up * z, up.unit(), r0 + (r1 - r0) * z / hgt + 0.02, cfg.r_feature(0.22)), 0.03);
    }
    f.add(Ring(c, up.unit(), r1 - 0.2, cfg.r_feature(0.28)), 0.03);
    let side = v(0.0, 1.0, 0.0); // ears front and back: the bail runs across the forearm
    let pts = vec![
        c - side * (r1 - 0.15) - up * 0.3,
        c - side * (r1 - 0.1) + up * 0.7,
        top - side * 0.65 + up * 0.15,
        top + up * 0.55,
        top + side * 0.65 + up * 0.15,
        c + side * (r1 - 0.1) + up * 0.7,
        c + side * (r1 - 0.15) - up * 0.3,
    ];
    f.add(Tube::new(&pts, &vec![cfg.r_feature(0.3); pts.len()], false), 0.08);
}

/// Outer back surface y at (x, z) for each z.
fn back_profile(f: &Field, x: f64, zs: &[f64], y0: f64) -> Vec<f64> {
    let hits = zs.iter().filter_map(|&z| Some((z, f.surface_point(v(x, y0, z), v(0.0, 1.0, 0.0), 9.0)?[1])));
    let (at, ys): (Vec<f64>, Vec<f64>) = hits.unzip();
    zs.iter().map(|&z| if at.is_empty() { y0 + 1.6 } else { interp(z, &at, &ys) }).collect()
}

/// A tree-like cavity in the back between heights z0 and z1: grooved rotten wood inside, ragged lip.
fn hollow_back(cfg: &Cfg, f: &mut Field, cx: f64, y0: f64, z0: f64, z1: f64, seed: u64) {
    let (zc, a, b) = (0.5 * (z0 + z1), 1.55, 0.5 * (z1 - z0));
    let zs = linspace(z0 - 0.8, z1 + 0.8, 40).collect::<Vec<_>>();
    let yb = back_profile(f, cx, &zs, y0);
    let nz = Noise3::new(0.7, seed + 3);
    let (pitch, land) = cfg.choose((0.95, 0.55), (1.7, 0.8)); // FDM: fewer, broader ribs
    let (near, far) = yb.iter().fold((f64::MAX, f64::MIN), |(a, b), &y| (a.min(y), b.max(y)));
    let cav = move |p: V3| {
        let wob = 0.18 * nz.at(v(p[0], p[1] * 0.3, p[2]));
        let q = (((p[0] - cx) / a).powi(2) + ((p[2] - zc) / b).powi(2)).sqrt();
        let depth = 1.2 * (1.0 - q.powi(4)).clamp(0.0, 1.0).powf(0.5);
        // vertical ribs of sound wood left standing
        let ridge = 0.42
            * (1.0 - (PI * (p[0] - cx) / pitch + 1.6 * nz.at(v(p[0] * 0.4, 0.0 * p[1], p[2] * 0.45))).sin().abs() / land)
                .clamp(0.0, 1.0);
        let floor = interp(p[2], &zs, &yb) - depth
            + (if depth > 0.3 { ridge } else { 0.0 })
            + 0.14 * nz.at(v(p[0] * 2.2, p[1] * 2.2, p[2] * 1.1));
        ((q - 1.0) * a + wob).max(floor - p[1])
    };
    let lo = v(cx - a - 0.6, near - 2.0, z0 - 0.6);
    let hi = v(cx + a + 0.6, far + 1.5, z1 + 0.6);
    f.sub(Func(cav, lo, hi), 0.05);
    let (mut pts, mut rad) = (Vec::new(), Vec::new());
    let mut rng = Rng::new(seed + 4);
    for t in linspace(0.0, 2.0 * PI, 29) {
        let (x, z) = (cx + (a + 0.2) * t.sin(), zc + (b + 0.15) * t.cos());
        let y = back_profile(f, x, &[z, z + 0.01], y0)[0];
        pts.push(v(x, y - 0.08, z));
        rad.push(cfg.r_feature(0.3) * rng.uniform(0.95, 1.3));
    }
    (pts[28], rad[28]) = (pts[0], rad[0]);
    for i in 0..28 {
        f.add(Cone(pts[i], pts[i + 1], rad[i], rad[i + 1]), 0.12);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2111;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let jt = stance(hh).solve();
    let (s, hs, rh) = (jt.s, jt.hs, jt.rh);
    let (pel, chest) = (jt.pelvis, jt.chest);
    let pc = |q: V3| chest + q * s;
    let up = v(0.0, 0.0, 1.0);
    let fwd = v(0.0, -1.0, 0.0);
    let mut ops = pose::torso(&jt, -0.4, 0.92);
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(pc(v(sx * 1.35, -1.5, 0.35)), v(1.3, 1.1, 1.15) * s, M3::ID), 0.5));
        ops.extend(pose::arm(&jt, sx, 0.85, true));
    }
    let (hb, hd) = pose::head(cfg, &jt, false, false, 0.8, false);
    let pp = |q: V3| jt.on_head(q);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 27.0), cfg.vox(cfg.pick(0.09, 0.1)));
    // soft jaw
    ops.extend(hb.into_iter().take(2));
    ops.push(add(Ellipsoid(pp(v(0.0, -1.65, -1.75)), v(0.55, 0.5, 0.48) * hs, rh), 0.4));
    f.apply_ops(&ops);
    f.apply_each(&hd);
    f.apply_each(&pose::gentle_face(&jt));
    // long full skirt to the ground, apron
    let waist = pel + up * 1.3 * s;
    let skirt = Dress {
        c: v(0.0, pel[1], 0.0),
        rx: 2.55 * s,
        ry: 2.1 * s,
        z_top: waist[2] + 0.3,
        z_bot: hh - 0.25,
        flare: 0.21,
        folds: (0.3, 13.0),
        hem_amp: 0.08,
        bead: 0.3,
        back_bulge: 0.7,
    };
    f.add(skirt.clone(), 0.35);
    f.apply_each(&[apron_ops(&skirt, 1.75, waist[2] - 0.1, hh + 3.6, pel[1] - 0.5, cfg.fdm_min(0.38, 0.55), 0.06)]);
    // laced bodice
    let bod = Ellipsoid(pc(v(0.0, -0.15, -1.4)), v(3.15, 2.3, 3.1) * s, M3::ID);
    f.add(Inter(Inter(bod, Plane(pc(v(0.0, 0.0, 0.45)), up.unit()), 0.1), Plane(waist - up * 0.4, (-up).unit()), 0.1), 0.15);
    let mut lace = Vec::new();
    for z in linspace(-3.0, 0.0, 4) {
        let [a, b] = [-1.0, 1.0].map(|sx| f.surface_point(pc(v(sx * 0.55, 0.0, z)), fwd, 6.0));
        if let (Some(a), Some(b)) = (a, b) {
            lace.push((a, b));
        }
    }
    for ((a0, a1), (b0, b1)) in lace.windows(2).map(|w| (w[0], w[1])) {
        f.add(Cone(a0, b1, cfg.r_feature(0.16), cfg.r_feature(0.16)), 0.03);
        f.add(Cone(a1, b0, cfg.r_feature(0.16), cfg.r_feature(0.16)), 0.03);
    }
    let ring = pose::surface_ring(&f, waist, up, fwd, 40, 0.03, 12.0, None);
    pose::add_strap(&mut f, &ring, waist, cfg.fdm_min(0.7, 1.15), cfg.fdm_min(0.45, 1.0), true, 0.1, 2.5);
    let nk = pose::surface_ring(&f, jt.neck - up * 0.85 * s, (up - fwd * 0.35).unit(), fwd, 30, 0.0, 6.0, None);
    for (aa, bb) in nk.iter().copied().zip(nk.iter().copied().cycle().skip(1)) {
        if (bb - aa).len() < 1.5 {
            f.add(Cone(aa, bb, cfg.r_feature(0.24), cfg.r_feature(0.24)), 0.08); // neckline of the blouse
        }
    }
    for sx in [-1.0, 1.0] {
        // short puffed sleeves
        let (sh, el) = (jt.sh[sx], jt.elbow[sx]);
        let au = (el - sh).unit();
        f.add(Ellipsoid(sh + au * 1.2 * s, v(1.6, 1.6, 2.0) * s, basis(au, up)), 0.3);
        f.add(Ring(sh + au * 2.9 * s, au.unit(), 0.95 * s, cfg.r_feature(0.28)), 0.08);
    }
    // the hollow back (between the shoulder blades and just below the waist)
    let y0 = pel[1];
    let z1 = chest[2] + 2.0;
    hollow_back(cfg, &mut f, 0.0, y0, z1 - 6.8, z1, seed);
    // long loose hair, parted at the nape round the hollow
    let cap = Ellipsoid(pp(v(0.0, 0.3, 0.45)), v(2.15, 2.4, 2.15) * hs, rh);
    f.add(Inter(cap, Plane(pp(v(0.0, -1.0, 1.05)), (rh * v(0.0, -1.0, 0.7)).unit()), 0.3), 0.25); // high hairline
    let nape = Ellipsoid(pp(v(0.0, 0.55, -0.45)), v(2.1, 2.2, 1.9) * hs, rh);
    f.add(Inter(nape, Plane(pp(v(0.0, -0.1, 0.0)), (rh * v(0.0, -1.0, 0.0)).unit()), 0.2), 0.3);
    f.sub(Cone(pp(v(0.0, -1.9, 2.3)), pp(v(0.0, 1.6, 2.6)), 0.14, 0.14), 0.04); // centre parting
    let lock = |f: &mut Field, pts: &[V3], rad: &[f64], out: V3, k: f64| {
        let (mut fine, mut fr) = (vec![pts[0]], vec![rad[0]]);
        for (i, (aa, bb)) in pts.windows(2).map(|w| (w[0], w[1])).enumerate() {
            let mid = (aa + bb) / 2.0 + v(if i % 2 == 0 { 0.18 } else { -0.18 }, 0.0, 0.0);
            fine.push(mid);
            fine.push(bb);
            fr.push((rad[i] + rad[i + 1]) / 2.0);
            fr.push(rad[i + 1]);
        }
        f.add(Tube::new(&fine, &fr, false), k);
        for i in 1..fine.len() - 1 {
            let (aa, bb, rr) = (fine[i], fine[i + 1], fr[i]);
            f.sub(Cone(aa + out * (rr + 0.06), bb + out * (rr + 0.04), 0.12, 0.1), 0.05);
        }
    };
    for sx in [-1.0, 1.0] {
        // a soft curtain of hair from the side of the head to the shoulder
        f.add(Cone(pp(v(sx * 1.6, 0.5, 0.2)), v(sx * 2.2, y0 + 0.6, chest[2] + 2.2), 0.9 * hs, 0.75), 0.5);
        for (j, (x, zend)) in [(2.3, -2.7), (2.95, -1.8), (3.35, -0.6)].into_iter().enumerate() {
            // back bunches
            let mut pts = vec![pp(v(sx * (0.9 + 0.35 * j as f64), 1.85 - 0.45 * j as f64, 0.5 - 0.25 * j as f64))];
            for (z, xx) in [(chest[2] + 2.0, x - 0.2), (chest[2] + 0.4, x + 0.1), (chest[2] + zend, x - 0.1)] {
                let y = back_profile(&f, sx * xx, &[z, z + 0.01], y0)[0];
                pts.push(v(sx * (xx + rng.uniform(-0.1, 0.1)), y + 0.05, z));
            }
            lock(&mut f, &pts, &[0.7, 0.68, 0.6, cfg.r_feature(0.3)], v(0.0, 1.0, 0.0), 0.45);
        }
        for j in 0..2 {
            // locks framing the face, falling over the shoulders to the front
            let sh = jt.sh[sx];
            let r0 = pp(v(sx * (1.6 + 0.25 * j as f64), -0.75 + 0.5 * j as f64, 0.55));
            let q1 = pp(v(sx * (1.95 + 0.3 * j as f64), -0.65 + 0.4 * j as f64, -1.2));
            let z = chest[2] + 0.6 - 0.9 * j as f64;
            let x = sx * (1.55 + 0.7 * j as f64);
            let y = f.surface_point(v(x, y0, z), fwd, 8.0).unwrap()[1];
            let q2 = v(sx * (1.95 + 0.45 * j as f64), y.min(sh[1] - 0.9) + 0.25, sh[2] + 0.4);
            let q3 = v(x, y - 0.05, z);
            lock(&mut f, &[r0, q1, q2, q3], &[0.45, 0.55, 0.5, cfg.r_feature(0.3)], v(0.0, -1.0, 0.0), 0.35);
        }
    }
    for sx in [-1.0, 1.0] {
        // strand grooves over the crown
        for a in [0.4_f64, 0.95, 1.5] {
            let pts = linspace(0.15, 1.0, 7)
                .map(|t| f.surface_point(jt.head, (rh * v(sx * (a * t).sin(), 0.9 * t - 0.45, 1.0 - 0.7 * t)).unit(), 5.0))
                .collect::<Vec<_>>();
            for (aa, bb) in pts.windows(2).map(|w| (w[0], w[1])) {
                if let (Some(aa), Some(bb)) = (aa, bb) {
                    if (bb - aa).len() < 1.4 {
                        f.sub(Cone(aa, bb, 0.07, 0.07), 0.04);
                    }
                }
            }
        }
    }
    // arms: beckoning hand and the pail
    for sx in [-1.0, 1.0] {
        f.apply_each(&hand_ops(cfg, &jt, sx));
    }
    let (el, wr) = (jt.elbow[1.0], jt.wrist[1.0]);
    let over = el + (wr - el) * 0.62;
    pail(cfg, &mut f, v(over[0] + 0.35, over[1], over[2] - 2.3), over + up * 0.3);
    // cow's tail: out from under the back hem, along the ground, up to a tufted brush
    let rt = cfg.r_haft(0.5);
    let back = pel[1] + 2.1 * s + 0.21 * (waist[2] - hh) + 0.6;
    let tail = [
        v(0.2, back - 2.0, hh + 2.6),
        v(0.6, back + 0.4, hh + 0.55),
        v(2.2, back + 2.0, hh + 0.4),
        v(4.6, back + 1.9, hh + 0.5),
        v(6.4, back + 0.4, hh + 1.2),
        v(7.1, back - 1.0, hh + 2.6),
    ];
    f.add(Tube::new(&tail, &[rt + 0.15, rt + 0.1, rt, rt, rt, rt], false), 0.2);
    let (e, ax) = (tail[tail.len() - 1], v(0.25, -0.65, 1.0).unit());
    let mm = basis(ax, v(1.0, 0.0, 0.0));
    f.add(Ellipsoid(e + ax * 1.3, v(0.95, 0.95, 1.7), mm), 0.3);
    for j in 0..7 {
        let a = 2.0 * PI * j as f64 / 7.0;
        let d = mm.0[0] * a.cos() + mm.0[1] * a.sin();
        f.add(
            Tube::new(
                &[e + ax * 0.2 + d * 0.35, e + ax * 1.3 + d * 0.9, e + ax * (2.9 + 0.4 * (j % 3) as f64) + d * 0.2],
                &[cfg.r_feature(0.34), cfg.r_feature(0.36), cfg.r_feature(0.2)],
                false,
            ),
            0.08,
        );
    }
    f.floor(hh - 0.6);
    let top = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 5.0);
    let head_top = top.map_or(jt.crown[2] - hh, |top| top[2] - hh);
    let m = f.to_solid()?;
    let m = largest(m);
    // pasture: a tree stump behind her, grass tufts, small flowers
    let n1 = Noise3::new(0.5, seed + 1);
    let st = v(-5.6, 5.8, hh - 0.3);
    let stump = move |p: V3| {
        let a = (p[1] - st[1]).atan2(p[0] - st[0]);
        let t = ((p[2] - hh) / 3.6).clamp(0.0, 1.0);
        let r = 2.2 - 0.45 * t
            + 0.6 * (1.0 - t).powi(3) * (5.0 * a).cos()
            + 0.16 * (7.0 * a + n1.at(v(p[0], p[1], p[2] * 0.3))).sin().abs();
        let topz = hh + 3.5 + 0.3 * n1.at(v(p[0] * 0.8, p[1] * 0.8, 0.0 * p[2]));
        ((p[0] - st[0]).hypot(p[1] - st[1]) - r).max((st[2] - p[2]).max(p[2] - topz)) * 0.8
    };
    let mut g = vec![
        add(Func(stump, st - v(3.2, 3.2, 0.1), st + v(3.2, 3.2, 5.0)), 0.0),
        sub(Ring(v(st[0], st[1], hh + 3.95), UP, 0.9, 0.3), 0.1),
    ];
    for [x, y] in [[-7.8, -3.2], [-5.0, -8.2], [6.4, -7.0], [8.6, -1.6], [-9.0, 1.4], [2.6, 9.6], [-1.4, 9.0], [8.2, 4.8]] {
        for j in 0..6 {
            let b = v(x + 0.45 * (j as f64 * 1.05).cos(), y + 0.45 * (j as f64 * 1.05).sin(), hh - 0.1);
            let tip = b + v(
                0.8 * (j as f64 * 1.05).cos() + rng.uniform(-0.2, 0.2),
                0.8 * (j as f64 * 1.05).sin(),
                rng.uniform(1.4, 2.5),
            );
            g.push(add(Cone(b, tip, cfg.r_feature(0.36), cfg.r_feature(0.18)), 0.1));
        }
    }
    for [x, y] in [[4.6, -8.8], [-8.2, -5.8], [-2.2, -9.4], [9.4, 1.6]] {
        let q = v(x, y, hh + 0.55);
        g.push(add(Cone(q - v(0.0, 0.0, 0.6), q, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05));
        for j in 0..5 {
            let a = 2.0 * PI * j as f64 / 5.0;
            g.push(add(Ellipsoid(q + v(0.55 * a.cos(), 0.55 * a.sin(), 0.1), v(0.42, 0.42, cfg.r_feature(0.25)), M3::ID), 0.05));
        }
        g.push(add(Sphere(q + v(0.0, 0.0, 0.3), 0.35), 0.05));
    }
    let mut ground = Field::from_ops(&g, cfg.vox(0.1), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.2);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m), &[("head_top", head_top)])
}

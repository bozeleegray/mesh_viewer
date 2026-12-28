//! Merchant (#38), Medium, 25 mm base: a prosperous halfling pedlar on the road, holding a fat coin purse
//! out in his right hand and a ledger clamped under his left arm, his left hand under its corner, a huge
//! overstuffed pack on his back.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::V3;
use crate::geom::basis;
use crate::geom::linspace;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::biped;
use crate::kits::common;
use crate::kits::garb;
use crate::kits::garb::Dress;
use crate::kits::garb::Gown;
use crate::kits::human;
use crate::kits::limbs::FlatCone;
use crate::kits::pose;
use crate::kits::pose::Joints;
use crate::kits::pose::Pose;
use crate::kits::pose::Sides;
use crate::kits::prims::Disc;
use crate::kits::townsfolk;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Op;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const CROWN: f64 = 20.0;
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
}

fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 0.62;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        head_scale: 1.0 / s * 1.0,
        pelvis: v(0.0, 0.0, 0.0),
        pelvis_rot: v(-4.0, 0.0, 4.0),
        chest_rot: v(-6.0, 0.0, -6.0),
        head_rot: v(-6.0, -6.0, -10.0),
        ankle: Sides(v(-1.35, 0.25, za), v(1.45, -0.6, za)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.45, -0.9, 0.0)),
        knee_pole: Sides(v(-0.25, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        hand: Sides(v(-2.1, -5.6, h + 11.6), v(2.0, -3.0, h + 7.5)),
        elbow_pole: Sides(v(-1.0, 0.3, -0.8), v(1.0, 0.2, -0.4)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.0, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Round, good-humoured face over the naturalistic head: plump cheeks and a soft double chin, a rounded
/// nose tip, raised brows, a closed smile (upturned mouth corners, dimples), pointed ear tips.
fn face_ops(cfg: &Cfg, j: &Joints, p: &dyn Fn(V3) -> V3) -> (Vec<Op>, Vec<Op>) {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    // rounded nose tip
    // soft double chin under the jaw
    let mut ops =
        vec![add(Sphere(p(v(0.0, -2.62, -0.74)), 0.31 * s), 0.12), add(e(v(0.0, -1.25, -2.05), v(1.2, 0.95, 0.55)), 0.45)];
    let mut det: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.push(add(e(v(sx * 1.02, -1.72, -1.0), v(0.55, 0.45, 0.5)), 0.4)); // plump cheeks
        det.push(add(e(v(sx * 0.68, -2.08, 0.62), v(0.5, 0.16, 0.12)), 0.08)); // raised brows
        det.push(sub(Sphere(p(v(sx * 0.6, -2.18, -1.36)), 0.07 * s), 0.04)); // upturned mouth corner
        det.push(sub(Sphere(p(v(sx * 0.86, -2.02, -1.38)), 0.1 * s), 0.05)); // dimple
        if !cfg.fdm {
            for a in [-25.0_f64, 15.0] {
                // laughter lines at the eye corners
                let d = v(sx * a.to_radians().cos(), 0.35, a.to_radians().sin());
                let p0 = v(sx * 1.02, -1.85, -0.05);
                det.push(sub(Cone(p(p0), p(p0 + d * 0.35), 0.04 * s, 0.04 * s), 0.02));
            }
        }
        // pointed ear tips rising from the top of the helix
        det.push(add(Cone(p(v(sx * 1.86, 0.32, 0.2)), p(v(sx * 2.1, 0.62, 0.85)), 0.3 * s, cfg.r_feature(0.2 * s)), 0.14));
    }
    (ops, det)
}

/// Soft leather travelling shoe (halfling-sized foot, scale fs): a low ankle shaft, a rounded toe, a sole
/// with a welt groove, a heel. Returns (body ops, detail ops).
fn shoe_ops(cfg: &Cfg, j: &Joints, sx: f64, g: f64, fs: f64) -> (Vec<Op>, Vec<Op>) {
    let an = j.ankle[sx];
    let f = j.toe[sx];
    let f = v(f[0], f[1], 0.0).unit();
    let m = basis(v(0.0, 0.0, 1.0), f); // columns: side, forward, up
    let foot_c = v(an[0], an[1], g) + f * 0.95 * fs;
    let body = vec![
        add(Cone(an - v(0.0, 0.0, 0.2 * fs), an + v(0.0, 0.0, 1.0 * fs), 0.82 * fs, 0.86 * fs), 0.25),
        add(Ellipsoid(foot_c + v(0.0, 0.0, 0.68 * fs), v(0.9, 1.95, 0.72) * fs, m), 0.45),
        add(Ellipsoid(foot_c + f * 1.3 * fs + v(0.0, 0.0, 0.45 * fs), v(0.86, 0.85, 0.5) * fs, m), 0.35),
        add(Ellipsoid(v(an[0], an[1], g + 0.65 * fs) - f * 0.3 * fs, v(0.82, 0.8, 0.7) * fs, m), 0.3),
        add(Ellipsoid(foot_c + v(0.0, 0.0, 0.17 * fs) + f * 0.15 * fs, v(0.95, 2.15, 0.26) * fs, m), 0.08),
    ];
    let mut det: Vec<Op> = Vec::new();
    if !cfg.fdm {
        let sole = foot_c + v(0.0, 0.0, 0.36 * fs);
        det.push(sub(Cone(sole + f * 2.0 * fs, sole - f * 1.4 * fs, 0.05, 0.05), 0.03)); // welt groove
    }
    (body, det)
}

/// Feathered cap slouched to his left: puffed crown, rolled band, a long feather swept back.
fn cap_ops(cfg: &Cfg, j: &Joints, p: &dyn Fn(V3) -> V3) -> Vec<Op> {
    let (s, r) = (j.hs, j.rh);
    let up = (r * v(0.35, 0.15, 1.0)).unit();
    let c = p(v(0.15, 0.2, 1.35));
    let mm = basis(up, r * v(0.0, -1.0, 0.0));
    let mut ops = vec![
        add(Ellipsoid(c + up * 0.55 * s + r * v(0.6, 0.2, 0.0) * s, v(2.45, 2.4, 1.15) * s, mm), 0.3),
        add(Ring(c, up.unit(), 2.05 * s, 0.38 * s), 0.2),
    ];
    for kk in 0..8 {
        // gathers in the crown
        let a = 2.0 * PI * kk as f64 / 8.0;
        let d = mm.0[0] * a.cos() + mm.0[1] * a.sin();
        ops.push(sub(Cone(c + up * 0.4 * s + d * 2.3 * s, c + up * 1.25 * s + d * 1.1 * s, 0.09 * s, 0.06 * s), 0.06));
    }
    // feather: from the band on his right side, sweeping up and back
    let q0 = c + r * v(-1.9, 0.4, 0.1) * s;
    let pts =
        linspace(0.0, 1.0, 9).map(|t| q0 + r * v(-0.6 * t, 5.0 * t, 2.6 * (t * 2.2).sin() - 0.5 * t) * s).collect::<Vec<_>>();
    let tv = cfg.pick(0.6, 1.2);
    for i in 0..pts.len() - 1 {
        let (t0, t1) = (i as f64 / 8.0, (i as f64 + 1.0) / 8.0);
        let (w0, w1) = (0.62 * (PI * (0.12 + t0).min(1.0)).sin() + 0.12, 0.62 * (PI * (0.12 + t1).min(1.0)).sin() + 0.12);
        let side = (pts[i + 1] - pts[i]).cross(r * v(1.0, 0.0, 0.0)).unit();
        ops.push(add(FlatCone::new(pts[i], pts[i + 1], w0 * s, w1 * s, tv, side).rounded(0.22), 0.08));
        ops.push(add(Cone(pts[i], pts[i + 1], cfg.r_feature(0.18 * s), cfg.r_feature(0.15 * s)), 0.04));
        if !cfg.fdm && (0 < i && i < 7) {
            for sg in [-1.0, 1.0] {
                let d = (pts[i + 1] - pts[i]).unit();
                let m = pts[i].lerp(pts[i + 1], 0.5);
                ops.push(sub(Cone(m + side * sg * 0.2 * s, m + side * sg * w0 * 1.05 * s + d * 0.4 * s, 0.06, 0.06), 0.03));
            }
        }
    }
    ops
}

/// Overstuffed pack: sack, rolled rug, pot, pan, lantern, ladle and map, shoulder straps.
fn pack(cfg: &Cfg, f: &mut Field, j: &Joints, seed: u64) -> Result<V3> {
    let (_s, rc) = (j.s, j.rc);
    let _rng = Rng::new(seed);
    let up = rc * v(0.0, 0.0, 1.0);
    let bk = rc * v(0.0, 1.0, 0.0);
    let sd = rc * v(1.0, 0.0, 0.0);
    let pk = |x: f64, y: f64, z: f64| j.chest + rc * v(x, y, z);
    let sc = pk(0.0, 4.3, 0.6); // pack centre (mm, not scaled)
    let mc = rc;
    // canvas pack: a boxy bag, rounded at the edges, the back face bellied out by its load
    f.add(Cuboid(sc, v(3.0, 1.85, 3.3), 1.1, mc), 0.3);
    f.add(Ellipsoid(sc + bk * 0.9 - up * 0.3, v(2.6, 1.4, 2.8), mc), 0.8);
    for (x, z, r) in [(-1.3, -1.6, 1.1), (1.2, -0.5, 1.15)] {
        // goods pressing out low on the back face
        f.add(Sphere(sc + sd * x + bk * 1.2 + up * z, r), 1.0);
    }
    if !cfg.fdm {
        // corner seams down the sides and a seam round the bottom
        for x in [-1.0, 1.0] {
            for y in [-1.0, 1.0] {
                let mut pts: Vec<V3> = Vec::new();
                for z in linspace(2.2, -2.6, 7) {
                    let q = f.surface_point(sc + up * z, (sd * x * 1.6 + bk * y).unit(), 5.0).ok_or("no surface here")?;
                    pts.push(q);
                }
                for (aa, bb) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
                    if (bb - aa).len() < 1.6 {
                        f.sub(Cone(aa, bb, 0.06, 0.06), 0.03);
                    }
                }
            }
        }
        // stitched patch low on the back
        let q = f.surface_point(sc - up * 2.1 + sd * 1.2, bk, 5.0).ok_or("no surface here")?;
        let nq = human::grad(f, q);
        let uu = up.cross(nq).unit();
        let mq = M3([uu, nq.cross(uu), nq]);
        f.add(Cuboid(q, v(0.75, 0.6, 0.1), 0.06, mq), 0.06);
        for t in linspace(-0.6, 0.6, 6) {
            for sv in [-1.0, 1.0] {
                f.sub(Sphere(q + nq * 0.1 + uu * t + nq.cross(uu) * sv * 0.5, 0.045), 0.0);
            }
        }
    }
    // top flap: a thick canvas lid over the top, falling down the back face with a hemmed edge
    let top = sc + up * 3.3;
    let ft = cfg.pick(0.62, 1.0);
    f.add(Cuboid(top - up * 0.15 + bk * 0.1, v(3.15, 2.0, ft), 0.25, mc), 0.25);
    let mut fp: Vec<V3> = Vec::new();
    for z in linspace(3.1, 0.6, 14) {
        let q = f.surface_point(sc + up * z + sd * 0.0, bk, 6.0).ok_or("no surface here")?;
        fp.push(q);
    }
    if !fp.is_empty() {
        pose::add_strap(f, &fp, sc - bk * 1.5, 5.6, ft, false, 0.2, 1.6); // flap down the back face
        let hem = fp[fp.len() - 1] + human::grad(f, fp[fp.len() - 1]) * 0.15;
        f.add(Cone(hem - sd * 2.75, hem + sd * 2.75, cfg.pick(0.3, 0.45), cfg.pick(0.3, 0.45)), 0.12); // rolled hem
    }
    // two straps from the base, up the back face, over the flap, with buckles at the hem
    for x in [-1.5, 1.5] {
        let mut sp: Vec<V3> = Vec::new();
        for z in linspace(3.35, -3.0, 12) {
            let qq = f
                .surface_point(sc + sd * x + up * z, (bk + up * 0.0_f64.max(z - 2.6) * 1.5).unit(), 6.0)
                .ok_or("no surface here")?;
            sp.push(qq);
        }
        pose::add_strap(f, &sp, sc + sd * x, cfg.fdm_min(0.6, 1.1), cfg.pick(0.45, 0.6), false, 0.08, 1.5);
        if sp.len() > 6 {
            let qb = sp[6];
            let nq = human::grad(f, qb);
            let uu = up.cross(nq).unit();
            let mq = M3([uu, nq.cross(uu), nq]);
            f.add(Cuboid(qb + nq * 0.2, v(0.5, 0.42, cfg.pick(0.32, 0.42)), 0.08, mq), 0.04); // buckle frame
            if !cfg.fdm {
                f.sub(Cuboid(qb + nq * 0.55, v(0.28, 0.2, 0.08), 0.03, mq), 0.01);
                f.add(Cuboid(qb + nq * 0.05 - up * 0.9, v(0.36, 0.25, 0.3), 0.08, mq), 0.03); // keeper
            }
        }
    }
    // bedroll on top: a blanket rolled tight and bound with two straps
    let rcrc = top + up * 1.15 + bk * 0.1;
    let (l, rr) = (5.6, 0.95);
    let (a, b) = (rcrc - sd * l / 2.0, rcrc + sd * l / 2.0);
    f.add(Cone(a, b, rr, rr), 0.15);
    for (e, sg) in [(a, -1.0), (b, 1.0)] {
        f.add(Sphere(e, rr * 0.92), 0.3); // slightly domed, soft ends
        if !cfg.fdm {
            // the spiral of the roll on each end
            let pts = linspace(0.0, 10.0, 24)
                .map(|t| e + sd * sg * 0.8 + (bk * t.cos() + up * t.sin()) * (0.12 + 0.075 * t))
                .collect::<Vec<_>>();
            biped::tube(f, &pts, &[0.06], 0.02, true);
        }
    }
    if !cfg.fdm {
        for x in linspace(-2.4, 2.4, 7) {
            // creases along the roll
            if (x.abs() - 1.5).abs() < 0.45 {
                continue;
            }
            let q0 = rcrc + sd * x;
            f.sub(Ring(q0, (sd + bk * 0.25).unit(), rr + 0.02, 0.05), 0.03);
        }
    }
    for x in [-1.5, 1.5] {
        // binding straps, flat leather bands with buckles at the front
        f.add(Cone(rcrc + sd * (x - 0.3), rcrc + sd * (x + 0.3), rr + cfg.pick(0.16, 0.3), rr + cfg.pick(0.16, 0.3)), 0.04);
        let qb = rcrc + sd * x - bk * (rr + 0.25);
        f.add(Cuboid(qb + bk * 0.1, v(0.38, cfg.pick(0.32, 0.42), 0.42), 0.08, mc), 0.03);
    }
    // cooking pot hanging on the right side, frying pan on the left
    let pc = sc - sd * 4.05 - up * 0.9 + bk * 0.3;
    f.add(Ellipsoid(pc, v(1.15, 1.15, 0.95), basis(sd, up)), 0.15);
    f.add(Cone(pc + up * 0.1, pc + up * 0.75, 1.2, 1.2), 0.12);
    f.add(Ring(pc + up * 0.8, up.unit(), 1.15, cfg.r_feature(0.17)), 0.04); // rim
    let hp = linspace(0.0, PI, 9).map(|t| pc + up * 0.8 + bk * 1.15 * t.cos() + up * 1.0 * t.sin()).collect::<Vec<_>>();
    biped::tube(f, &hp, &[cfg.r_feature(0.13)], 0.03, false); // bail handle
    biped::tube(f, &[hp[4], hp[4] + sd * 0.9 + up * 0.25], &[cfg.r_feature(0.15)], 0.04, false); // tied to the sack
    let pan_c = sc + sd * 3.75 - up * 1.2 + bk * 0.25;
    let pn = (sd * 1.0 + bk * 0.15).unit();
    f.add(Disc(pan_c, pn.unit(), 1.35, (cfg.pick(0.68, 1.05)) / 2.0, 0.15), 0.15);
    f.add(Ring(pan_c - pn * 0.35, pn.unit(), 1.28, cfg.r_feature(0.16)), 0.04); // rim toward the pack, its bottom facing out
    let ph = pan_c + up * 1.25;
    biped::tube(f, &[ph, ph + up * 2.3 - pn * 0.3], &[cfg.r_haft(0.32)], 0.08, false); // handle tucked behind the rug strap
    f.add(Ring(ph + up * 2.3 - pn * 0.3, pn.unit(), 0.32, cfg.r_feature(0.13)), 0.04);
    // lantern hanging from a hook at the bottom right of the sack
    let hook = sc - up * 3.1 - sd * 1.3 + bk * 0.6;
    biped::tube(f, &[hook + up * 0.3, hook - up * 0.3, hook - up * 0.55 + bk * 0.25], &[cfg.r_feature(0.15)], 0.04, false);
    let lc = hook - up * 2.2 + bk * 0.25;
    f.add(Ring(lc + up * 1.4, sd.unit(), 0.35, cfg.r_feature(0.13)), 0.04); // ring
    f.add(Cone(lc + up * 0.75, lc + up * 1.3, 0.75, 0.22), 0.06); // cap
    f.add(Disc(lc + up * 0.72, up.unit(), 0.72, (cfg.pick(0.6, 1.0)) / 2.0, 0.1), 0.04);
    f.add(Cone(lc - up * 0.75, lc + up * 0.72, 0.5, 0.5), 0.04); // glass
    // corner posts
    for a in [45.0_f64, 135.0, 225.0, 315.0].map(f64::to_radians) {
        let d = sd * a.cos() + bk * a.sin();
        f.add(Cone(lc - up * 0.8 + d * 0.62, lc + up * 0.72 + d * 0.62, cfg.r_feature(0.12), cfg.r_feature(0.12)), 0.03);
    }
    f.add(Disc(lc - up * 0.85, up.unit(), 0.75, (cfg.pick(0.6, 1.0)) / 2.0, 0.1), 0.04); // base
    // ladle and rolled map poking out of the top
    let top2 = top + up * 0.6;
    biped::tube(f, &[top2 - up * 1.0 - sd * 0.9, top2 + up * 2.0 - sd * 2.3 + bk * 0.5], &[cfg.r_haft(0.3)], 0.05, false);
    f.add(Ellipsoid(top2 + up * 2.35 - sd * 2.45 + bk * 0.55, v(0.55, 0.55, 0.42), rc), 0.08);
    let mp0 = top2 - up * 0.8 + sd * 0.9;
    let mp1 = top2 + up * 1.6 + sd * 2.3 + bk * 0.4;
    f.add(Cone(mp0, mp1, 0.48, 0.48), 0.06);
    f.add(Ring(mp0.lerp(mp1, 0.75), (mp1 - mp0).unit(), 0.5, cfg.r_feature(0.13)), 0.03);
    if !cfg.fdm {
        // the hollow of the roll: a dimple open at the rounded end
        f.sub(Cone(mp1 + (mp1 - mp0).unit() * 0.3, mp1 + (mp1 - mp0).unit() * 0.7, 0.12, 0.26), 0.03);
    }
    Ok(sc)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 38;
    let mut st = State::default();
    let dd = DIAM;
    let (_r_b, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.074);
    let (p, g) = pose(hh);
    let j = p.solve();
    let (s, hs) = (j.s, j.hs);
    let (rc, rp) = (j.rc, j.rp);
    let pel = j.pelvis;
    let mut rng = Rng::new(seed);
    let pcpc = |q: V3| j.chest + rc * (q * s);
    let pp = |q: V3| pel + rp * (q * s);
    let (mut ops, mut det) = (vec![], vec![]);
    ops.extend(pose::torso(&j, 1.4, 1.05));
    ops.push(add(Ellipsoid(pp(v(0.0, -1.6, 2.4)), v(3.1, 3.0, 2.8) * s, rp), 1.0 * s)); // round belly
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&j, sx, 1.2, false));
        ops.push(add(Ellipsoid(j.sh[sx] + rc * v(sx * 0.25, 0.0, -0.1), v(1.55, 1.45, 1.6) * s, rc), 0.4)); // puffed sleeve
        ops.extend(pose::leg(&j, sx, 1.12));
        let (b, d) = shoe_ops(cfg, &j, sx, g + 0.05, s * 1.4);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &j, false, false, 1.12, 0.25, true);
    let pp2 = |q: V3| j.on_head(q);
    let (fo, fd) = face_ops(cfg, &j, &pp2);
    // short, thick curly hair: tight clumps lifting off the scalp, curling at the temples and nape under the cap
    let hair = townsfolk::hair_clumps(
        cfg,
        &pp2,
        hs,
        &mut rng,
        cfg.choose(70, 50),
        v(0.3, 0.8, 2.3),
        false,
        (0.9, 1.4),
        0.34,
        0.22,
        (v(0.0, 0.2, 0.1), v(1.95, 2.25, 2.25)),
    );
    let cap = cap_ops(cfg, &j, &pp2);
    // doublet skirt of tabs below the waist
    let wz = pp(v(0.0, 0.0, 1.25))[2];
    let skirt = Gown::new(
        Dress {
            c: v(pel[0], pel[1] - 0.45, 0.0),
            rx: 3.35 * s,
            ry: 3.1 * s,
            z_top: wz + 0.6,
            z_bot: wz - 2.0,
            flare: 0.32,
            folds: (0.06, 10.0),
            hem_amp: 0.05,
            bead: cfg.pick(0.36, 0.55),
            back_bulge: 0.0,
        },
        0.0,
        seed,
        0.0,
        (0.0, 0.0),
    );
    // hands: right fist holding the purse out, left hand under the ledger
    let rh = j.hand[-1.0];
    let (fb_r, fd_r) = pose::fist(cfg, rh, v(0.15, -0.2, 1.0), v(-0.85, -0.3, 0.2), s * 1.25);
    let lh = j.hand[1.0];
    let (fb_l, fd_l) = pose::fist(cfg, lh, v(0.0, 1.0, 0.25), v(0.6, 0.0, -0.8), s * 1.25);
    let (los, his) = townsfolk::bounds(&[&ops, &det, &hb, &hd, &fo, &fd, &hair, &cap, &fb_r, &fb_l], &[&skirt]);
    let (mut lo, mut hi) = ((los) - V3::splat(1.0), (his) + V3::splat(1.0));
    lo[0] = lo[0].min(-r_top);
    lo[1] = lo[1].min(-r_top);
    hi[0] = hi[0].max(r_top);
    hi[1] = hi[1].max(r_top);
    lo[2] = lo[2].max(hh - 1.0);
    hi[2] = hi[2].max(j.chest[2] + 9.0);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.0);
    f.apply_each(&det);
    f.add(&skirt, 0.25);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    garb::cloth_noise(&mut f, seed, 0.03, 1.0, &{
        let mut all: Vec<(V3, f64)> = vec![(j.head, 2.9 * hs)];
        all.extend([-1.0, 1.0].into_iter().map(|sx| (j.ankle[sx], 2.0)).collect::<Vec<_>>());
        all
    });
    // tabs: cuts up into the doublet skirt
    if !cfg.fdm {
        for a in common::arange(-180.0, 180.0, 30.0).map(|t| (t + 15.0).to_radians()) {
            let d = v(a.sin(), -a.cos(), 0.0);
            let q0 = f.surface_point(v(pel[0], pel[1] - 0.45, skirt.z_bot + 0.1), d, 6.0).ok_or("no surface here")?;
            f.sub(Cuboid(q0 + up_c * 0.5, v(0.06, 0.35, 0.55), 0.03, basis(d, v(0.0, 0.0, 1.0))), 0.03);
        }
    }
    // breeches: knee cuffs with a cloth-covered button; woollen stockings tied with a garter below
    for sx in [-1.0, 1.0] {
        let (kn, an, hp) = (j.knee[sx], j.ankle[sx], j.hip[sx]);
        let ax = (an - kn).unit();
        let cuff = kn + ax * 0.7 * s;
        f.add(Ring(cuff, ax.unit(), 0.92 * s, cfg.r_feature(0.3 * s)), 0.1);
        let q = f.surface_point(cuff, rp * v(sx * 1.0, -0.2, 0.0), 3.0).ok_or("no surface here")?;
        let nq = human::grad(&f, q);
        f.add(Disc(q - nq * 0.02, nq.unit(), cfg.pick(0.22, 0.4), (cfg.pick(0.25, 0.45)) / 2.0, 0.08), 0.03);
        pose::sleeve_folds(&mut f, kn, hp, 1.3 * s, 2, s * 1.2, an - kn);
        // garter: a band round the stocking just below the cuff, tied on the outside with two short tails
        let gc = kn + ax * 1.35 * s;
        let ring = pose::surface_ring(&f, gc, ax, rp * v(sx * 1.0, 0.0, 0.0), 22, 0.0, 3.0, None);
        for (aa, bb) in ring.iter().copied().zip(ring.iter().copied().cycle().skip(1)) {
            if (bb - aa).len() < 1.0 {
                f.add(Cone(aa, bb, cfg.pick(0.22, 0.52), cfg.pick(0.22, 0.52)), 0.06);
            }
        }
        let q = f.surface_point(gc, rp * v(sx * 1.0, -0.35, 0.0).unit(), 3.0).ok_or("no surface here")?;
        let nq = human::grad(&f, q);
        f.add(Sphere(q + nq * 0.1, cfg.pick(0.26, 0.55)), 0.04); // knot
        for sg in (if !cfg.fdm { vec![-0.4, 0.4] } else { vec![] }).into_iter() {
            let e = q + nq * 0.05 + ax * 0.75 + rp * v(0.0, sg, 0.0);
            f.add(Cone(q + nq * 0.05, e, cfg.pick(0.31, 0.42), cfg.pick(0.31, 0.42)), 0.06);
        }
        if !cfg.fdm {
            // knitted ribs down the stocking
            let ref_ = rp * v(sx * 1.0, 0.0, 0.0);
            for a in common::arange(0.0, 360.0, 40.0).map(|t| t.to_radians()) {
                let d = (ref_ * a.cos() + ax.cross(ref_) * a.sin()).unit();
                let q0 = f.surface_point(kn + ax * 1.7 * s, d, 3.0).ok_or("no surface here")?;
                let q1 = f.surface_point(an - ax * 0.1, d, 3.0).ok_or("no surface here")?;
                f.sub(Cone(q0, q1, 0.045, 0.045), 0.02);
            }
        }
        if cfg.fdm {
            continue;
        }
        // shoe: a strap over the instep with a small buckle (resin only, below 1 mm)
        let fw = v(j.toe[sx][0], j.toe[sx][1], 0.0).unit();
        let lat = fw.cross(v(0.0, 0.0, 1.0));
        let o = v(an[0], an[1], g) + fw * 0.55 * s * 1.4;
        let mut pts: Vec<V3> = Vec::new();
        for t in linspace(-1.0, 1.0, 7) {
            let d = (v(0.0, 0.0, 1.0) * (t * 1.25).cos() + lat * (t * 1.25).sin()).unit();
            let qq = f.surface_point(o + v(0.0, 0.0, 0.4), d, 3.0);
            if let Some(qq) = qq {
                pts.push(qq);
            }
        }
        for (aa, bb) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            let l = (bb - aa).len();
            if 1e-06 < l && l < 1.2 {
                let m = (aa + bb) / 2.0;
                let nm = human::grad(&f, m);
                f.add(
                    Cuboid(
                        m + nm * 0.04,
                        v(cfg.fdm_min(0.3, 0.55), cfg.fdm_min(0.12, 0.3), l / 2.0 + 0.05),
                        0.05,
                        basis(bb - aa, nm),
                    ),
                    0.03,
                );
            }
        }
        if !pts.is_empty() {
            let qb = if pts.len() > 4 {
                pts[((pts.len() / 2) as f64 + (if sx > 0.0 { 1.0 } else { -1.0 })) as usize]
            } else {
                pts[pts.len() / 2]
            };
            let nb = human::grad(&f, qb);
            let uu = nb.cross(fw).unit();
            let mq = M3([uu, nb.cross(uu), nb]);
            f.add(Cuboid(qb + nb * 0.12, v(0.3, 0.26, cfg.fdm_min(0.1, 0.35)), 0.05, mq), 0.02);
            if !cfg.fdm {
                f.sub(Cuboid(qb + nb * 0.24, v(0.15, 0.12, 0.1), 0.02, mq), 0.01);
            }
        }
    }
    // doublet: buttons straining over the belly, pull creases between them, collar, belt
    let mut btn: Vec<V3> = Vec::new();
    for t in linspace(0.0, 1.0, 7) {
        let o = pcpc(v(0.0, -0.2, 1.6)).lerp(pp(v(0.0, -0.8, 1.9)), t);
        let q = f.surface_point(o, (fwd_c + rp * v(0.0, -1.0, 0.0)).unit(), 8.0).ok_or("no surface here")?;
        btn.push(q);
    }
    for q in btn.iter().copied() {
        let nq = human::grad(&f, q);
        f.add(Sphere(q - nq * 0.05, cfg.r_feature(0.3).max(0.36)), 0.05); // domed button
    }
    if !cfg.fdm {
        for (q0, q1) in btn[..btn.len() - 1].iter().copied().zip(btn[1..].iter().copied()) {
            let m = q0.lerp(q1, 0.5);
            let nq = human::grad(&f, m);
            let uu = nq.cross(q1 - q0).unit();
            for sg in [-1.0, 1.0] {
                // pull creases fanning out between the buttons
                for dz in [-0.18, 0.18] {
                    let a0 = m + uu * sg * 0.25 + (q1 - q0).unit() * dz;
                    let a1 = m + uu * sg * 1.2 + (q1 - q0).unit() * dz * 2.2;
                    f.sub(Cone(a0 + nq * 0.02, a1 + nq * 0.02, 0.06, 0.06), 0.03);
                }
            }
            f.sub(Cone(m + nq * 0.04 - (q1 - q0).unit() * 0.2, m + nq * 0.04 + (q1 - q0).unit() * 0.2, 0.08, 0.06), 0.03); // gap at the placket
        }
    }
    let collar = pose::surface_ring(&f, j.neck - up_c * 0.45 * s, up_c, fwd_c, 26, 0.0, 4.0, None);
    for (aa, bb) in collar.iter().copied().zip(collar.iter().copied().cycle().skip(1)) {
        if (bb - aa).len() < 1.3 {
            f.add(Cone(aa, bb + up_c * 0.15, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.12);
        }
    }
    let wc = v(pel[0], pel[1] - 0.2, wz + 0.45);
    let belt = pose::surface_ring(&f, wc, rp * v(0.0, 0.3, 1.0).unit(), v(0.0, -1.0, 0.0), 40, 0.08, 4.2, None);
    pose::add_strap(&mut f, &belt, wc, cfg.fdm_min(0.65, 1.2), cfg.fdm_min(0.3, 1.0), true, 0.08, 2.5);
    if !belt.is_empty() {
        let front = belt.iter().copied().min_by(|&a, &b| a[1].total_cmp(&b[1])).expect("a point");
        let nq = human::grad(&f, front);
        let uu = v(0.0, 0.0, 1.0).cross(nq).unit();
        let mb = M3([uu, nq.cross(uu), nq]);
        // resin buckle 0.7 mm thick: its upper half stands clear of the belly, and at 0.32 mm it was a thin plate (#382)
        f.add(Cuboid(front + nq * 0.2, v(0.5, 0.45, cfg.fdm_min(0.35, 0.5)), 0.1, mb), 0.04);
        // resin: recess 0.1 mm deep in the thicker buckle, leaving a 0.6 mm floor (#382)
        f.sub(Cuboid(front + nq * cfg.pick(0.63, 0.38), v(0.28, 0.24, 0.18), 0.04, mb), 0.02);
    }
    // slashed panes on the puffed sleeves
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            let c0 = j.sh[sx] + rc * v(sx * 0.25, 0.0, -0.1);
            for a in common::arange(0.0, 360.0, 45.0).map(|w| w.to_radians()) {
                let d = (rc * v(sx * 0.6 + 0.0, a.cos(), a.sin())).unit();
                let q = f.surface_point(c0, d, 3.0).ok_or("no surface here")?;
                let along = (up_c - d * up_c.dot(d)).unit(); // along the surface, so that no cut runs under it
                f.sub(Cone(q + along * 0.45, q - along * 0.45, 0.07, 0.07), 0.03);
            }
        }
    }
    // pack and its shoulder straps
    let _sc = pack(cfg, &mut f, &j, seed + 4)?;
    for sx in [-1.0, 1.0] {
        // front run: down the chest just inside the shoulder to the armpit, then round the side to the sack
        let mut pts: Vec<V3> = Vec::new();
        for z in linspace(3.3, -1.4, 9) {
            let x = sx * (2.0 + 0.35 * 0.0_f64.max(-z));
            let q = f
                .surface_point(pcpc(v(x, 0.6, z)), (fwd_c + up_c * 0.0_f64.max(z - 2.0) * 0.6).unit(), 6.0)
                .ok_or("no surface here")?;
            pts.push(q);
        }
        for t in linspace(0.2, 1.0, 5) {
            let d = (rc * v(sx * 1.0, -0.6 + 1.6 * t, 0.0)).unit();
            let q = f.surface_point(pcpc(v(sx * 1.2, 0.6, -1.6)), d, 6.0).ok_or("no surface here")?;
            pts.push(q);
        }
        for (aa, bb) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            let l = (bb - aa).len();
            if 1e-06 < l && l < 2.0 {
                let m = (aa + bb) / 2.0;
                let nrm = human::grad(&f, m);
                f.add(
                    Cuboid(
                        m + nrm * 0.05,
                        v(cfg.fdm_min(0.42, 0.55), cfg.fdm_min(0.24, 0.4), l / 2.0 + 0.06),
                        0.08,
                        basis(bb - aa, nrm),
                    ),
                    0.05,
                );
            }
        }
        if pts.len() > 5 {
            // buckle on the chest
            let q = pts[4];
            let nq = human::grad(&f, q);
            let uu = nq.cross(pts[5] - pts[3]).unit();
            let mq = M3([uu, nq.cross(uu), nq]);
            f.add(Cuboid(q + nq * 0.22, v(0.45, 0.38, cfg.fdm_min(0.13, 0.45)), 0.06, mq), 0.03);
            f.sub(Cuboid(q + nq * 0.35, v(0.24, 0.18, 0.15), 0.03, mq), 0.02);
        }
    }
    // head, hair, cap
    townsfolk::apply_padded(&mut f, &hb, 0.5);
    townsfolk::apply_padded(&mut f, &hd, 0.5);
    f.apply_each(&fo);
    f.apply_each(&fd);
    f.apply_each(&hair);
    f.apply_each(&cap);
    // ledger under the left arm, hand under its front corner
    let lb_c = pcpc(v(3.55, -0.4, -2.0));
    let lb_u = (rc * v(0.0, -1.0, -0.25)).unit(); // long edge (spine at the back, foredge forward)
    let lb_n = (rc * v(1.0, 0.0, 0.0)).unit();
    let lb_v = lb_n.cross(lb_u);
    let mb = M3([lb_u, lb_v, lb_n]);
    let (bw, bh, bt) = (2.0, 1.45, 0.75);
    f.add(Cuboid(lb_c, v(bw, bh, bt), 0.12, mb), 0.05); // boards
    if !cfg.fdm {
        for sn in [-1.0, 1.0] {
            // board edges: a groove where each board meets the page block
            f.sub(Cuboid(lb_c + lb_u * (bw + 0.02) + lb_n * sn * (bt - 0.28), v(0.08, bh - 0.1, 0.05), 0.02, mb), 0.02);
            for sv in [-1.0, 1.0] {
                f.sub(Cuboid(lb_c + lb_v * sv * (bh + 0.02) + lb_n * sn * (bt - 0.28), v(bw - 0.1, 0.08, 0.05), 0.02, mb), 0.02);
            }
        }
        for z in linspace(-bt + 0.48, bt - 0.48, 3) {
            f.sub(Cuboid(lb_c + lb_u * (bw + 0.02) + lb_n * z, v(0.06, bh - 0.3, 0.035), 0.01, mb), 0.01); // page lines
        }
    }
    biped::tube(
        &mut f,
        &[-1.0, 1.0].into_iter().map(|sg| lb_c - lb_u * bw + lb_n * sg * bt).collect::<Vec<_>>(),
        &[cfg.r_feature(0.3)],
        0.1,
        false,
    ); // rounded spine
    for su in [-1.0, 1.0] {
        // metal corner caps on the foredge corners
        for sv in [-1.0, 1.0] {
            for sn in [-1.0, 1.0] {
                if su < 0.0 {
                    continue;
                }
                f.add(
                    Sphere(lb_c + lb_u * (bw - 0.15) + lb_v * sv * (bh - 0.15) + lb_n * sn * (bt - 0.02), cfg.r_feature(0.22)),
                    0.03,
                );
            }
        }
    }
    let mut strap =
        linspace(-bw + 0.2, bw + 0.1, 5).map(|x| lb_c + lb_n * (bt + 0.05) + lb_v * 0.0 + lb_u * x).collect::<Vec<_>>();
    strap.push(lb_c + lb_u * (bw + 0.12) - lb_n * bt * 0.5);
    biped::tube(&mut f, &strap, &[cfg.r_feature(0.17)], 0.03, false);
    f.add(Cuboid(lb_c + lb_n * (bt + 0.12) + lb_u * (bw - 0.4), v(0.24, 0.24, 0.08), 0.04, mb), 0.02);
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    // purse in the right fist
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    let neck = rh - v(0.0, 0.0, 0.75);
    f.add(Cone(neck + v(0.0, 0.0, 0.45), neck - v(0.0, 0.0, 0.35), cfg.pick(0.55, 0.35), cfg.pick(0.55, 0.42)), 0.08);
    let pc = neck - v(0.0, 0.0, 1.45);
    f.add(Ellipsoid(pc, v(1.15, 1.05, 1.15), M3::ID), 0.25);
    f.add(Ring(neck, v(0.0, 0.0, 1.0).unit(), 0.45, cfg.r_feature(0.13)), 0.03); // drawstring
    for sg in [-1.0, 1.0] {
        // string tails
        f.add(
            Cone(
                neck + v(sg * 0.3, -0.3, 0.0),
                neck + v(sg * 0.55, -0.5, -0.95),
                cfg.r_feature(0.12).max(0.34),
                cfg.r_feature(0.12).max(0.34),
            ),
            0.06,
        );
    }
    if !cfg.fdm {
        for a in common::arange(0.0, 360.0, 45.0).map(|w| w.to_radians()) {
            let d = v(a.cos(), a.sin(), 0.0);
            f.sub(Cone(neck + d * 0.35 - v(0.0, 0.0, 0.1), pc + d * 0.95 + v(0.0, 0.0, 0.35), 0.06, 0.06), 0.03);
        }
        for (a, z) in [(0.4_f64, -0.2), (2.1, 0.15), (3.6, -0.35), (5.0, 0.1)] {
            // coin edges pressing through
            let d = v(a.cos(), a.sin(), 0.0);
            let q = f.surface_point(pc + v(0.0, 0.0, z), d, 3.0).ok_or("no surface here")?;
            f.add(Disc(q - d * 0.3, (d + v(0.0, 0.0, 0.6)).unit(), 0.5, 0.45 / 2.0, 0.12), 0.12);
        }
    }
    base_props(cfg, &mut f, hh, seed);
    f.map(|w, dist| dist.max(hh - 0.6 - w[2]));
    let m_body = f.to_solid()?;
    st.crown = j.crown[2] - hh;
    let base = textured_base(dd, Style::Cobblestone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", st.crown)])
}

/// A small slatted crate of wares behind him and three coins dropped on the cobbles under the purse.
fn base_props(cfg: &Cfg, f: &mut Field, h: f64, seed: u64) {
    let mut rng = Rng::new(seed + 9);
    let up = v(0.0, 0.0, 1.0);
    let a = 24.0_f64.to_radians();
    let m = M3([v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0), v(0.0, 0.0, 1.0)]);
    let c = v(-6.2, 4.6, h + 1.25);
    f.add(Cuboid(c, v(1.7, 1.4, 1.35), 0.1, m), 0.1); // crate
    let wt = cfg.pick(0.8, 1.05);
    if !cfg.fdm {
        // FDM: a closed crate with the wares on its lid
        f.sub(Cuboid(c + up * 0.55, v(1.7 - wt, 1.4 - wt, 1.2), 0.05, m), 0.03); // open top
    }
    for x in [-1.0, 0.0, 1.0] {
        // wares: rounded bundles and a bottle inside
        f.add(Sphere(c + m * v(x * 0.75, rng.uniform(-0.3, 0.3), 0.75), 0.62), 0.15);
    }
    f.add(Cone(c + m * v(0.4, 0.35, 0.6), c + m * v(0.65, 0.5, 2.0), 0.45, 0.4), 0.1);
    f.add(Cone(c + m * v(0.65, 0.5, 2.0), c + m * v(0.72, 0.55, 2.6), cfg.pick(0.2, 0.5), cfg.pick(0.18, 0.5)), 0.05);
    if !cfg.fdm {
        for i in [-1.0, 1.0] {
            // plank joints round the sides
            for sx in [-1.0, 1.0] {
                f.sub(Cuboid(c + m * v(sx * 1.72, 0.0, i * 0.45), v(0.06, 1.45, 0.05), 0.02, m), 0.02);
                f.sub(Cuboid(c + m * v(0.0, sx * 1.42, i * 0.45), v(1.75, 0.06, 0.05), 0.02, m), 0.02);
            }
        }
    }
    for sx in [-1.0, 1.0] {
        // corner battens
        for sy in [-1.0, 1.0] {
            f.add(Cuboid(c + m * v(sx * 1.55, sy * 1.25, 0.0), v(cfg.pick(0.28, 0.5), cfg.pick(0.28, 0.5), 1.35), 0.06, m), 0.03);
        }
    }
    for (x, y, t) in [(-3.1, -7.4, 0.0), (-2.1, -8.3, 0.25), (-4.0, -8.0, 0.1)] {
        // coins
        let n = v(rng.uniform(-0.2, 0.2), rng.uniform(-0.2, 0.2), 1.0).unit();
        f.add(Disc(v(x, y, h + 0.4 + t), n.unit(), 0.62, (cfg.pick(0.6, 0.9)) / 2.0, 0.12), 0.04);
    }
}

//! Mayor (#46), Medium, 25 mm base: a pompous village mayor standing chest-out and leaning back, his left fist
//! planted on his hip and a sealed proclamation scroll raised in his right hand.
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
use crate::kits::human;
use crate::kits::limbs::FlatCone;
use crate::kits::pose;
use crate::kits::pose::Joints;
use crate::kits::pose::Pose;
use crate::kits::pose::Sides;
use crate::kits::prims::Disc;
use crate::kits::prims::Skirt;
use crate::kits::townsfolk;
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
const CROWN: f64 = 31.1;
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
}

fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 1.12;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 0.6, 0.0),
        pelvis_rot: v(-6.0, 0.0, 6.0),
        chest_rot: v(-10.0, 0.0, -4.0),
        head_rot: v(-10.0, 0.0, -8.0),
        ankle: Sides(v(-1.9, -1.4, za), v(2.1, 0.6, za)),
        toe: Sides(v(-0.45, -0.95, 0.0), v(0.5, -0.9, 0.0)),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-4.6, -5.0, h + 21.0), v(5.0, 0.4, h + 15.6)),
        elbow_pole: Sides(v(-1.0, 0.2, -0.8), v(1.0, 0.6, 0.0)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.6, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Fleshy face, double chin, raised brows, moustache with curled tips. Returns ops.
fn face_ops(cfg: &Cfg, j: &Joints, p: &dyn Fn(V3) -> V3) -> Vec<Op> {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    // bulbous nose tip
    // double chin
    // jowls into the neck
    let mut ops = vec![
        add(Sphere(if !cfg.fdm { p(v(0.0, -2.58, -0.8)) } else { p(v(0.0, -2.62, -0.8)) }, cfg.pick(0.38, 0.48) * s), 0.2),
        add(e(v(0.0, -1.2, -2.35), v(1.35, 1.2, 0.75)), 0.55),
        add(e(v(0.0, -0.3, -2.4), v(1.6, 1.4, 0.9)), 0.6),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(p(v(sx * 1.05, -1.7, -0.95)), 0.55 * s), 0.45)); // full cheeks
        if !cfg.fdm {
            ops.push(sub(Cone(p(v(sx * 1.05, -1.85, -1.55)), p(v(sx * 1.35, -1.35, -2.1)), 0.06 * s, 0.06 * s), 0.04)); // jowl crease
        }
        ops.push(add(
            Cone(
                p(v(sx * 0.25, -2.12, 0.6)),
                p(v(sx * 1.15, -1.85, 0.78)),
                cfg.pick(cfg.r_feature(0.16 * s), 0.6),
                cfg.pick(cfg.r_feature(0.12 * s), 0.6),
            ),
            cfg.pick(0.08, 0.2),
        )); // raised brows
        // moustache: a thick sweep from under the nose, out and up into a spiral curl
        let mut pts = vec![
            p(v(sx * 0.05, -2.65, -1.2)),
            p(v(sx * 0.55, -2.55, -1.35)),
            p(v(sx * 1.05, -2.3, -1.3)),
            p(v(sx * 1.45, -2.05, -1.0)),
        ];
        let c0 = p(v(sx * 1.55, -2.0, -0.7));
        let u = rr * v(sx * 1.0, 0.0, 0.0);
        let w = rr * v(0.0, 0.0, 1.0);
        for a in linspace(-0.5 * PI, 1.2 * PI, 9) {
            let r = 0.32 * s * (1.0 - 0.35 * (a + 0.5 * PI) / (1.7 * PI));
            pts.push(c0 + (u * a.cos() + w * a.sin()) * r + rr * v(0.0, 0.08 * a, 0.0) * s);
        }
        let rr2 = {
            let mut all: Vec<f64> = vec![0.3 * s, 0.32 * s, 0.26 * s, 0.2 * s];
            all.extend(vec![cfg.pick(cfg.r_feature(0.16 * s), 0.6); 9]);
            all
        };
        ops.extend((0..pts.len() - 1).map(|i| add(Cone(pts[i], pts[i + 1], rr2[i], rr2[i + 1]), 0.06)));
        ops.push(add(e(v(sx * 1.85, -0.45, -0.25), v(0.32, 0.6, 0.85)), 0.25)); // sideburns
        ops.push(add(e(v(sx * 1.55, 1.0, -0.2), v(0.55, 1.0, 0.75)), 0.35)); // hair above the ears
    }
    let mut pts = linspace(-0.45, 0.45, 5).map(|x| p(v(x, -2.3 + 0.1 * x * x, -1.75 + 0.05 * x * x))).collect::<Vec<_>>();
    if !cfg.fdm {
        // FDM: the head's own mouth line is enough; a second cut leaves a thin lip
        ops.extend(
            pts[..pts.len() - 1]
                .iter()
                .copied()
                .zip(pts[1..].iter().copied())
                .map(|(a, b)| sub(Cone(a, b, 0.07 * s, 0.07 * s), 0.04)),
        ); // mouth under the moustache
    }
    if !cfg.fdm {
        // forehead lines under the raised brows (hidden by the cap above about z = 1.4)
        for z in [0.98, 1.16] {
            pts = linspace(-0.85, 0.85, 7).map(|x| p(v(x, -2.06 + 0.2 * x * x, z + 0.06 * (x * 2.2).cos()))).collect::<Vec<_>>();
            ops.extend(
                pts[..pts.len() - 1]
                    .iter()
                    .copied()
                    .zip(pts[1..].iter().copied())
                    .map(|(a, b)| sub(Cone(a, b, 0.045 * s, 0.045 * s), 0.025)),
            );
        }
    }
    ops
}

/// Soft cap tilted to his right with a rolled band, a brooch and a long plume. Returns ops.
fn cap_ops(cfg: &Cfg, j: &Joints, p: &dyn Fn(V3) -> V3, _seed: u64) -> Vec<Op> {
    let (s, r) = (j.hs, j.rh);
    let up = (r * v(-0.25, 0.08, 1.0)).unit();
    let c = p(v(0.0, 0.15, 1.15));
    let mm = basis(up, r * v(0.0, -1.0, 0.0));
    // puffed crown
    // rolled band
    let mut ops = vec![
        add(Ellipsoid(c + up * 0.8 * s - r * v(0.5, 0.0, 0.0) * s, v(2.75, 2.6, 1.35) * s, mm), 0.3),
        add(Ring(c, up.unit(), 2.15 * s, 0.48 * s), 0.25),
    ];
    // pleats round the puffed crown
    for k in 0..10 {
        let a = 2.0 * PI * k as f64 / 10.0;
        let d = mm.0[0] * a.cos() + mm.0[1] * a.sin();
        ops.push(sub(Cone(c + up * 0.55 * s + d * 2.55 * s, c + up * 1.6 * s + d * 1.4 * s, 0.11 * s, 0.07 * s), 0.08));
    }
    // brooch on the band at the left front
    let bp = c + r * v(0.75, -1.0, 0.1).unit() * 2.55 * s;
    ops.push(add(Disc(bp, (r * v(0.6, -1.0, 0.1).unit()).unit(), 0.55 * s, (cfg.pick(0.45, 0.7)) / 2.0, 0.12), 0.06));
    ops.push(add(Sphere(bp + r * v(0.6, -1.0, 0.1).unit() * 0.25, cfg.r_feature(0.3 * s)), 0.04));
    // plume: quill rising from the brooch, arching back and down, a vane on it
    let q0 = bp + up * 0.2;
    let mut pts: Vec<V3> = Vec::new();
    for t in linspace(0.0, 1.0, 10) {
        pts.push(q0 + up * (5.0 * (t * 1.9).sin()) + r * v(1.2 * t, 7.5 * t.powf(1.2), 0.0) - up * 2.2 * t.powf(2.5));
    }
    let tv = cfg.pick(0.62, 1.25);
    for i in 0..pts.len() - 1 {
        let (t0, t1) = (i as f64 / 9.0, (i as f64 + 1.0) / 9.0);
        let (w0, w1) = (0.9 * (PI * (0.15 + t0).min(1.0)).sin() + 0.2, 0.9 * (PI * (0.15 + t1).min(1.0)).sin() + 0.2);
        let side = (pts[i + 1] - pts[i]).cross(r * v(1.0, 0.0, 0.0)).unit();
        ops.push(add(FlatCone::new(pts[i], pts[i + 1], w0 * s * 1.15, w1 * s * 1.15, tv, side), 0.1));
        ops.push(add(Cone(pts[i], pts[i + 1], cfg.r_feature(0.22 * s), cfg.r_feature(0.19 * s)), 0.05)); // quill
        if !cfg.fdm && (0 < i && i < 8) {
            // barb grooves angled back from the quill
            for sg in [-1.0, 1.0] {
                let d = (pts[i + 1] - pts[i]).unit();
                let m = pts[i].lerp(pts[i + 1], 0.5);
                ops.push(sub(
                    Cone(m + side * sg * 0.25 * s, m + side * sg * w0 * 1.05 * s + d * 0.55 * s, 0.07 * s, 0.07 * s),
                    0.03,
                ));
            }
        }
    }
    ops
}

/// Chain of office over the shoulders and down the chest to a medallion.
fn chain(cfg: &Cfg, f: &mut Field, j: &Joints, _seed: u64) -> Result<()> {
    let (s, rc) = (j.s, j.rc);
    let fwd = rc * v(0.0, -1.0, 0.0);
    let up = rc * v(0.0, 0.0, 1.0);
    let mut pts: Vec<V3> = Vec::new();
    for a in linspace(-1.0, 1.0, 21) {
        // a U over the collar: high at the shoulders, lowest at the middle of the chest
        let x = 2.35 * (a * 1.35).sin();
        let z = 0.9 - 3.3 * (a * PI / 2.0).cos().powf(1.4);
        let o = j.chest + rc * (v(x, 0.6, z) * s);
        let q = f.surface_point(o, (fwd + rc * v(x * 0.12, 0.0, 0.35 - 0.2 * a.abs())).unit(), 8.0).ok_or("no surface here")?;
        pts.push(q + human::grad(f, q) * 0.15);
    }
    let mut seq: Vec<V3> = Vec::new();
    for (aa, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
        let d = (b - aa).len();
        for t in common::arange(0.0, d, 0.7) {
            seq.push(aa + (b - aa) * t / d);
        }
    }
    for i in 0..seq.len() - 1 {
        let (p0, p1) = (seq[i], seq[i + 1]);
        let ax = (p1 - p0).unit();
        let nrm = (p0 - (j.chest + rc * v(0.0, 1.5, 0.0) * s)).unit();
        let nrm = (nrm - ax * nrm.dot(ax)).unit();
        if i % 2 == 0 {
            // links alternately flat on the chest and on edge
            f.add(Ring(p0, nrm.unit(), 0.36, cfg.r_feature(0.15)), 0.04);
        } else {
            f.add(Ring(p0, ax.cross(nrm).unit(), 0.33, cfg.r_feature(0.15)), 0.04);
        }
    }
    // medallion at the bottom of the U
    let mid = pts[pts.len() / 2];
    let nrm = human::grad(f, mid);
    let mc = mid - up * 1.85 + nrm * 0.25;
    let q = f.surface_point(mc - nrm * 2.0, nrm, 5.0).ok_or("no surface here")?;
    let mc = q + nrm * 0.15;
    let t = cfg.pick(0.5, 1.15); // FDM: at least 1 mm thick (0.8 mm measured as a thin plate)
    f.add(Disc(mc, nrm.unit(), 1.55, t / 2.0, 0.18), 0.08);
    f.add(Ring(mc + nrm * t * 0.5, nrm.unit(), 1.38, cfg.r_feature(0.16)), 0.04); // rim
    let u = up.cross(nrm).unit();
    let vv = nrm.cross(u);
    if !cfg.fdm {
        for a in common::arange(0.0, 360.0, 30.0).map(|w| w.to_radians()) {
            f.add(Sphere(mc + nrm * t * 0.5 + (u * a.cos() + vv * a.sin()) * 1.38, 0.15), 0.03); // beads
        }
    }
    // tower emblem: a keep with three merlons and a door
    let e = mc + nrm * t * 0.5;
    f.add(Cuboid(e - vv * 0.1, v(0.4, 0.5, cfg.fdm_min(0.12, 0.45)), 0.05, M3([u, vv, nrm])), 0.03);
    for x in [-0.3, 0.0, 0.3] {
        f.add(Cuboid(e + vv * 0.5 + u * x, v(0.1, 0.13, cfg.fdm_min(0.12, 0.45)), 0.03, M3([u, vv, nrm])), 0.03);
    }
    f.sub(Cuboid(e - vv * 0.42 + nrm * 0.12, v(0.12, 0.2, 0.1), 0.05, M3([u, vv, nrm])), 0.02);
    f.add(Ring(mid, (pts[pts.len() / 2 + 1] - pts[pts.len() / 2 - 1]).unit().cross(nrm).unit(), 0.36, cfg.r_feature(0.14)), 0.04); // bail
    biped::tube(f, &[mid, mc + vv * 1.5], &[cfg.r_feature(0.16)], 0.04, false);
    Ok(())
}

/// Rolled proclamation: the roll along ax, the end edge of the sheet, a ribbon and a hanging seal.
fn scroll(cfg: &Cfg, f: &mut Field, c: V3, ax: V3, up_hint: V3, _seed: u64) {
    let ax = ax.unit();
    let u = ax.cross(up_hint).unit();
    let vv = ax.cross(u);
    let (l, r) = (5.0, 0.85);
    let (a, b) = (c - ax * l / 2.0, c + ax * l / 2.0);
    f.add(Cone(a, b, r, r), 0.0);
    for e in [a, b] {
        // spiral end: the rolled layers as a groove
        let sg = if e == b { 1.0 } else { -1.0 };
        let pts = linspace(0.0, 6.5, 14)
            .map(|t| e + ax * sg * 0.02 + (u * t.cos() + vv * t.sin()) * (0.12 + 0.07 * t))
            .collect::<Vec<_>>();
        if !cfg.fdm {
            biped::tube(f, &pts, &[0.05], 0.02, true);
        }
    }
    // the free edge of the sheet lying along the roll
    f.add(
        Cuboid(c + u * (r * 0.75) + vv * (r * 0.3), v(0.35, cfg.fdm_min(0.14, 0.5), l / 2.0 - 0.05), 0.08, M3([vv, u, ax])),
        0.06,
    );
    // ribbon tied round the middle, its ends hanging to the seal
    f.add(Ring(c + ax * 0.6, ax.unit(), r + 0.06, cfg.r_feature(0.14)), 0.04);
    let dn = v(0.0, 0.0, -1.0);
    let out = (dn - ax * dn.dot(ax)).unit();
    let side = ax.cross(out).unit();
    let t0 = c + ax * 0.6 + out * r;
    let tail = vec![t0, t0 + out * 0.2 + dn * 1.0 + side * 0.15, t0 + out * 0.25 + dn * 2.0 + side * 0.25];
    biped::tube(f, &tail, &[cfg.r_feature(0.2)], 0.05, false);
    f.add(Disc(tail[tail.len() - 1] + dn * 0.55, side.unit(), cfg.pick(0.62, 0.75), (cfg.pick(0.4, 1.1)) / 2.0, 0.15), 0.08); // wax seal
    if !cfg.fdm {
        f.add(Sphere(tail[tail.len() - 1] + dn * 0.55 + side * 0.22, 0.25), 0.03);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 46;
    let mut st = State::default();
    let dd = DIAM;
    let (_r_b, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.115);
    let (p, g) = pose(hh);
    let j = p.solve();
    let s = j.s;
    let (hs, rc, rp) = (j.hs, j.rc, j.rp);
    let pel = j.pelvis;
    let (mut ops, mut det) = (vec![], vec![]);
    ops.extend(pose::torso(&j, 1.25, 1.0));
    let pp = |q: V3| pel + rp * (q * s);
    ops.push(add(Ellipsoid(pp(v(0.0, -1.5, 2.2)), v(3.0, 2.9, 2.6) * s, rp), 0.9)); // the belly
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&j, sx, 1.25, false));
        ops.extend(bandit::leg_ops(&j, sx, 1.0));
        let (b, d) = pose::boot_ops(&j, sx, false, 0.18, g);
        ops.extend(b);
        det.extend(d);
    }
    // FDM: the simpler head; the naturalistic lids and ear folds fall below 1 mm
    let (hb, hd) = if cfg.fdm {
        pose::head(cfg, &j, true, true, 1.08, false)
    } else {
        bandit::head_ops(cfg, &j, false, true, 1.08, 1.0, true)
    };
    let pp2 = |q: V3| j.head + j.rh * (q * hs);
    let face = face_ops(cfg, &j, &pp2);
    let cap = cap_ops(cfg, &j, &pp2, seed);
    let zt = pel[2] + 1.9 * s;
    let coat = Skirt {
        c: v(pel[0], pel[1] + 0.1, 0.0),
        rx: 3.3 * s,
        ry: 2.7 * s,
        z_top: zt,
        z_bot: j.knee[1.0][2] - 1.0,
        t: cfg.pick(0.85, 1.5),
        flare: 0.2,
        open: (0.62, 0.8),
        folds: (0.22, 12.0),
        hem_amp: 0.15,
        vent: cfg.pick(0.12, 0.0),
        yaw: 0.0,
    };
    // hands: left fist on the hip, right hand raising the scroll
    let lh = j.hand[1.0];
    let (fb_l, fd_l) = pose::fist(cfg, lh, v(0.0, 0.0, 1.0), v(0.6, 0.8, 0.0), s);
    let rh = j.hand[-1.0];
    let s_ax = v(-0.45, -0.55, 0.75).unit();
    let (fb_r, fd_r) = pose::fist(cfg, rh, s_ax, v(-0.85, 0.3, 0.2), s);
    let props = base_props(cfg, hh, seed);
    let (los, his) = townsfolk::bounds(&[&ops, &det, &hb, &hd, &face, &cap, &fb_l, &fb_r, &props], &[&coat]);
    let (mut lo, mut hi) = ((los) - V3::splat(1.2), (his) + V3::splat(1.2));
    lo[0] = lo[0].min(-r_top);
    lo[1] = lo[1].min(-r_top);
    hi[0] = hi[0].max(r_top);
    hi[1] = hi[1].max(r_top);
    lo[2] = lo[2].max(hh - 1.0);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.5);
    f.apply_each(&det);
    garb::cloth_noise(&mut f, seed, 0.035, 1.3, &[(j.head, 3.0 * hs)]);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let up_c = rc * v(0.0, 0.0, 1.0);
    // waistcoat: buttons, scrollwork embroidery, pocket flaps
    for z in linspace(1.4, -4.6, 7) {
        let q = f.surface_point(j.chest + rc * (v(0.0, -0.2, z) * s), fwd_c, 8.0).ok_or("no surface here")?;
        let nq = human::grad(&f, q);
        f.add(Disc(q + nq * 0.08, nq.unit(), cfg.pick(0.32, 0.45), (cfg.pick(0.32, 1.0)) / 2.0, 0.1), cfg.pick(0.04, 0.12));
    }
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            for z in linspace(1.0, -4.2, 5) {
                // an S-curl of embroidery on each panel
                let mut pts: Vec<V3> = Vec::new();
                for t in linspace(0.0, 2.0 * PI, 10) {
                    let x = sx * (1.15 + 0.35 * t.sin());
                    let zz = z + 0.45 * t.cos() * (if t < PI { 1.0 } else { -1.0 }) - 0.12 * t;
                    let q = f.surface_point(j.chest + rc * (v(x, -0.2, zz) * s), fwd_c, 8.0).ok_or("no surface here")?;
                    pts.push(q - human::grad(&f, q) * 0.04);
                }
                if pts.len() > 3 {
                    biped::tube(&mut f, &pts, &[0.11], 0.04, false);
                }
            }
        }
    }
    for sx in [-1.0, 1.0] {
        // pocket flaps low on the belly
        let q = f.surface_point(pp(v(sx * 1.7, 0.0, 1.6)), rp * v(sx * 0.35, -1.0, 0.0).unit(), 8.0).ok_or("no surface here")?;
        let nq = human::grad(&f, q);
        let uu = v(0.0, 0.0, 1.0).cross(nq).unit();
        f.add(Cuboid(q + nq * 0.05, v(0.75, 0.3, cfg.fdm_min(0.18, 0.5)), 0.1, M3([uu, nq.cross(uu), nq])), 0.05);
    }
    // belt low under the belly, buckle, purse at the right hip
    let wc = pp(v(0.0, -0.2, 1.1));
    let belt = pose::surface_ring(&f, wc, rp * v(0.0, 0.25, 1.0).unit(), rp * v(0.0, -1.0, 0.0), 44, 0.1, 12.0, None);
    pose::add_strap(&mut f, &belt, wc, 0.8 * s, cfg.fdm_min(0.38 * s, 1.0), true, 0.1, 2.5);
    if !belt.is_empty() {
        let front = belt
            .iter()
            .copied()
            .min_by(|&a, &b| a.dot(rp * v(0.0, 1.0, 0.0)).total_cmp(&b.dot(rp * v(0.0, 1.0, 0.0))))
            .expect("a point");
        let nq = human::grad(&f, front);
        let uu = v(0.0, 0.0, 1.0).cross(nq).unit();
        let mb = M3([uu, nq.cross(uu), nq]);
        f.add(Cuboid(front + nq * 0.2, v(0.7, 0.6, cfg.fdm_min(0.2, 0.5)), 0.12, mb), 0.06);
        if !cfg.fdm {
            f.sub(Cuboid(front + nq * 0.42, v(0.42, 0.33, 0.2), 0.06, mb), 0.04);
        }
        let side = belt
            .iter()
            .copied()
            .max_by(|&a, &b| a.dot(rp * v(-1.0, -0.6, 0.0).unit()).total_cmp(&b.dot(rp * v(-1.0, -0.6, 0.0).unit())))
            .expect("a point");
        let nq = human::grad(&f, side);
        let pc = side + nq * 0.75 - v(0.0, 0.0, 1.3);
        f.add(Ellipsoid(pc, v(0.95, 0.75, 1.2), basis(v(0.0, 0.0, 1.0), nq)), 0.2); // purse
        f.add(Ring(pc + v(0.0, 0.0, 0.75), v(0.0, 0.0, 1.0).unit(), 0.55, cfg.r_feature(0.15)), 0.05); // drawstring
        biped::tube(&mut f, &[pc + v(0.0, 0.0, 0.8), side + nq * 0.2], &[cfg.r_feature(0.2)], 0.05, false);
        f.add(Sphere(pc + v(0.3, 0.0, 0.75) + nq * 0.5, cfg.r_feature(0.18)), 0.03);
        if !cfg.fdm {
            for a in linspace(-1.2, 1.2, 5) {
                // gathered folds below the string
                let d = (nq * a.cos() + v(0.0, 0.0, 1.0).cross(nq) * a.sin()).unit();
                f.sub(Cone(pc + v(0.0, 0.0, 0.6) + d * 0.7, pc - v(0.0, 0.0, 0.4) + d * 0.95, 0.07, 0.07), 0.03);
            }
        }
    }
    // coat
    f.add(&coat, 0.25);
    for sx in [-1.0, 1.0] {
        // coat sleeves widening to the cuff
        let (sh, el, wr) = (j.sh[sx], j.elbow[sx], j.wrist[sx]);
        f.add(Cone(sh + up_c * 0.3, el, 1.55 * s, 1.15 * s), 0.5);
        f.add(Cone(el, wr - (wr - el).unit() * 0.3, 1.15 * s, 1.3 * s), 0.3);
        pose::sleeve_folds(&mut f, el, sh, 1.2 * s, 2, s, wr - el);
    }
    // coat body above the skirt: a layer over the chest and back, open at the front
    f.add(Ellipsoid(j.chest + rc * (v(0.0, 1.0, 0.2) * s), v(3.1, 1.6, 2.9) * s, rc), 0.8);
    f.add(Ellipsoid(pel + rp * (v(0.0, 1.05, 2.4) * s), v(3.2, 1.9, 3.2) * s, rp), 0.9); // coat back over the waist
    // fur: collar round the shoulders, facings down the front edges, hem, cuffs
    let mut fur: Vec<(V3, V3, f64)> = Vec::new();
    // shawl collar: lying round the base of the neck over the shoulders, its ends running down into the facings
    let cc = j.neck - up_c * 0.95 * s + rc * v(0.0, 0.25, 0.0) * s;
    let mut collar_pts: Vec<V3> = Vec::new();
    for a in linspace(-2.45, 2.45, 19) {
        let ry = if a.cos() < 0.0 { 2.0 } else { 2.2 };
        let q = cc + rc * (v(2.55 * a.sin(), -ry * a.cos(), -0.9 * 0.0_f64.max(-a.cos()).powf(1.5)) * s);
        collar_pts.push(q);
    }
    for (aa, bb) in collar_pts[..collar_pts.len() - 1].iter().copied().zip(collar_pts[1..].iter().copied()) {
        f.add(Cone(aa, bb, 0.95 * s, 0.95 * s), 0.45);
    }
    for (aa, bb) in collar_pts[..collar_pts.len() - 1].iter().copied().zip(collar_pts[1..].iter().copied()) {
        fur.push((aa, bb, 1.35 * s));
    }
    for sx in [-1.0, 1.0] {
        // facings down the coat's front edges
        let mut th = sx * (coat.open.0 + 0.05);
        let mut pts: Vec<V3> = Vec::new();
        for z in linspace(zt + 2.0, j.knee[1.0][2] - 0.6, 10) {
            let frac = ((zt - z) / (zt - coat.z_bot).max(1e-06)).clamp(0.0, 1.0);
            th = sx * (coat.open.0 + (coat.open.1 - coat.open.0) * frac);
            let d = v(th.sin(), -th.cos(), 0.0);
            let q = f.surface_point(v(pel[0], pel[1] + 0.1, z), d, 9.0).ok_or("no surface here")?;
            pts.push(q);
        }
        for (aa, bb) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            f.add(Cone(aa, bb, 0.58 * s, 0.58 * s), 0.3);
        }
        if pts.len() > 1 {
            fur.push((pts[0], pts[pts.len() - 1], 1.3 * s));
        }
    }
    let mut hem: Vec<V3> = Vec::new();
    for a in common::arange(-180.0, 181.0, 12.0).map(|w| w.to_radians()) {
        if a.abs() < coat.open.1 - 0.05 {
            continue;
        }
        let d = v(a.sin(), -a.cos(), 0.0);
        let q = f.surface_point(v(pel[0], pel[1] + 0.1, coat.z_bot + 0.5), d, 9.0);
        if let Some(q) = q {
            hem.push(q);
        }
    }
    for q in hem.iter().copied() {
        f.add(Sphere(q - v(0.0, 0.0, 0.1), 0.6 * s), 0.4);
    }
    for (aa, bb) in hem[..hem.len() - 1].iter().copied().zip(hem[1..].iter().copied()) {
        if (bb - aa).len() < 3.0 {
            fur.push((aa, bb, 1.0 * s));
        }
    }
    // waist of the coat: blend the skirt's top edge into the body
    f.add(Ellipsoid(pel + rp * (v(0.0, 0.55, 2.0) * s), v(3.45, 2.85, 1.5) * s, rp), 0.7);
    for sx in [-1.0, 1.0] {
        let (el, wr) = (j.elbow[sx], j.wrist[sx]);
        let ax = (wr - el).unit();
        f.add(Cone(wr - ax * 1.4, wr - ax * 0.2, 1.5 * s, 1.55 * s), 0.3);
        if !cfg.fdm {
            f.sub(Cone(wr - ax * 0.25, wr + ax * 1.5, 0.95 * s, 1.0 * s), 0.15); // hollow cuff
        }
        f.add(Cone(wr - ax * 0.8, wr + ax * 0.5, 0.6 * s, 0.6 * s), 0.15); // wrist
        fur.push((wr - ax * 1.4, wr - ax * 0.2, 1.75 * s));
    }
    let quiet = vec![(j.head, j.head, 2.6 * hs)];
    townsfolk::fur_region_pass(&mut f, &fur, -up_c, seed + 7, 0.36, 2.6, cfg.pick(0.17, 0.22), 0.6, &quiet);
    // head and cap
    townsfolk::apply_padded(&mut f, &hb, 0.5);
    townsfolk::apply_padded(&mut f, &hd, 0.5);
    f.apply_each(&face);
    f.apply_each(&cap);
    chain(cfg, &mut f, &j, seed)?;
    // hands, scroll
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    scroll(cfg, &mut f, rh + s_ax * 0.1 + rc * v(0.15, -0.1, 0.0), s_ax, v(-1.0, -0.3, 0.0), seed);
    mayor_extras(cfg, &mut f, &j, &coat, seed)?;
    f.apply_each(&props);
    // shoe buckles
    for sx in [-1.0, 1.0] {
        let an = j.ankle[sx];
        let tdir = v(j.toe[sx][0], j.toe[sx][1], 0.0).unit();
        let q = f.surface_point(v(an[0], an[1], g + 0.9) + tdir * 1.4, v(0.0, 0.0, 1.0), 4.0).ok_or("no surface here")?;
        let m = M3([tdir.cross(v(0.0, 0.0, 1.0)), tdir, v(0.0, 0.0, 1.0)]);
        f.add(Cuboid(q, v(0.6, 0.45, cfg.fdm_min(0.16, 0.5)), 0.08, m), 0.04);
        f.sub(Cuboid(q + v(0.0, 0.0, 0.18), v(0.36, 0.22, 0.15), 0.05, m), 0.03);
    }
    f.map(|w, dist| dist.max(hh - 0.6 - w[2]));
    let m_body = f.to_solid()?;
    st.crown = j.crown[2] - hh;
    let base = textured_base(dd, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", st.crown)])
}

/// Surface point of the coat at angle `ang` (degrees, 0 = front, 90 = his left) and height z.
fn coat_point(f: &Field, j: &Joints, _coat: &Skirt, ang: f64, z: f64, t_max: f64) -> Result<(V3, V3)> {
    let pel = j.pelvis;
    let a = ang.to_radians();
    let d = v(a.sin(), -a.cos(), 0.0);
    Ok((f.surface_point(v(pel[0], pel[1] + 0.1, z), d, t_max).ok_or("no surface here")?, d))
}

fn button(cfg: &Cfg, f: &mut Field, q: V3, nq: V3, r: f64) {
    let r = cfg.pick(r, r.max(0.45));
    f.add(Disc(q + nq * 0.06, nq.unit(), r, (cfg.pick(0.3, 0.6)) / 2.0, 0.1), cfg.pick(0.04, 0.12));
}

fn mayor_extras(cfg: &Cfg, f: &mut Field, j: &Joints, coat: &Skirt, _seed: u64) -> Result<()> {
    let (s, rp) = (j.s, j.rp);
    let up = v(0.0, 0.0, 1.0);
    let pel = j.pelvis;
    // hose: garters tied below the knee, the bow and its tails on the outside of the leg
    for sx in [-1.0, 1.0] {
        let (kn, an) = (j.knee[sx], j.ankle[sx]);
        let ax = (kn - an).unit();
        let c0 = an + (kn - an) * 0.8;
        let ring = pose::surface_ring(f, c0, ax, v(0.0, -1.0, 0.0), 22, 0.0, 3.5, None);
        for (a, b) in ring.iter().copied().zip(ring.iter().copied().cycle().skip(1)) {
            if (b - a).len() < 1.2 {
                f.add(Cone(a, b, cfg.pick(0.2, 0.5), cfg.pick(0.2, 0.5)), 0.08);
            }
        }
        let q = f.surface_point(c0, rp * v(sx * 1.0, -0.25, 0.0), 3.5).ok_or("no surface here")?;
        let o = (rp * v(sx * 1.0, -0.25, 0.0)).unit();
        let tg = ax.cross(o).unit();
        f.add(Sphere(q + o * 0.12, 0.3), 0.05); // knot
        for sg in [-1.0, 1.0] {
            // two loops and two tails
            f.add(
                Ellipsoid(
                    q + o * 0.2 + tg * sg * 0.55 + ax * 0.12,
                    v(0.5, cfg.pick(0.26, 0.5), cfg.pick(0.16, 0.5)),
                    M3([tg, ax, o]),
                ),
                0.06,
            );
            f.add(Cone(q + o * 0.15, q + o * 0.2 - ax * 1.1 + tg * sg * 0.3, cfg.pick(0.17, 0.5), cfg.pick(0.12, 0.5)), 0.06);
        }
    }
    // flapped hip pockets on the coat skirt, three buttons on each flap
    let zf = pel[2] + 0.2 * s;
    for sx in [-1.0, 1.0] {
        let (q, _d) = coat_point(f, j, coat, sx * 72.0, zf, 9.0)?;
        let nq = human::grad(f, q);
        let tg = up.cross(nq).unit();
        let m = M3([tg, nq.cross(tg), nq]);
        f.add(Cuboid(q + nq * 0.12, v(1.3, 0.48, cfg.fdm_min(0.16, 0.5)), 0.14, m), 0.06);
        for x in [-0.75, 0.0, 0.75] {
            button(cfg, f, q + nq * 0.3 + tg * x - up * 0.15, nq, 0.22);
        }
        if !cfg.fdm {
            f.sub(Cone(q - tg * 1.2 + up * 0.55 + nq * 0.05, q + tg * 1.2 + up * 0.55 + nq * 0.05, 0.06, 0.06), 0.03); // pocket slit
        }
    }
    // back of the coat: a seam up the back, two waist buttons, a vent below them
    let zw = pel[2] + 1.7 * s;
    let mut seam: Vec<V3> = Vec::new();
    for z in linspace(j.chest[2] + 1.5 * s, zw, 9) {
        let q = f.surface_point(v(pel[0], pel[1] + 0.6, z), v(0.0, 1.0, 0.0), 8.0).ok_or("no surface here")?;
        seam.push(q - human::grad(f, q) * 0.03);
    }
    for (a, b) in seam[..seam.len() - 1].iter().copied().zip(seam[1..].iter().copied()) {
        if !cfg.fdm {
            // a broad, soft seam line (a fine one leaves thin lips)
            f.sub(Cone(a, b, 0.16, 0.16), 0.08);
        }
    }
    for sx in [-1.0, 1.0] {
        let q = f.surface_point(v(pel[0] + sx * 0.75, pel[1] + 0.6, zw - 0.2), v(0.0, 1.0, 0.0), 8.0).ok_or("no surface here")?;
        button(cfg, f, q, human::grad(f, q), 0.3);
    }
    let mut vent: Vec<V3> = Vec::new();
    for z in linspace(zw - 1.0, coat.z_bot + 0.2, 10) {
        let q = f.surface_point(v(pel[0], pel[1] + 0.6, z), v(0.0, 1.0, 0.0), 8.0);
        if let Some(q) = q {
            vent.push(q);
        }
    }
    for (a, b) in vent[..vent.len() - 1].iter().copied().zip(vent[1..].iter().copied()) {
        // overlapping vent: a groove with a lapped edge beside it
        if cfg.fdm {
            // FDM: the coat is too thin for the vent; the seam and buttons stay
            break;
        }
        f.sub(Cone(a, b, 0.16, 0.16), 0.08);
    }
    // cuff buttons: two on the outside of each sleeve above the fur (resin only, like the ring)
    for sx in (if !cfg.fdm { vec![-1.0, 1.0] } else { vec![] }).into_iter() {
        let (el, wr) = (j.elbow[sx], j.wrist[sx]);
        let ax = (wr - el).unit();
        for t in [1.75, 2.3] {
            let c0 = wr - ax * t;
            let o = (ax.cross(v(0.0, 0.0, 1.0)) * -sx + v(0.0, 0.0, 0.3)).unit();
            let q = f.surface_point(c0, o, 3.5).ok_or("no surface here")?;
            button(cfg, f, q, human::grad(f, q), 0.2);
        }
    }
    Ok(())
}

/// An inkwell with a quill standing in it and two coins on the flagstones.
fn base_props(cfg: &Cfg, h: f64, _seed: u64) -> Vec<Op> {
    let mut ops: Vec<Op> = Vec::new();
    let c = v(5.9, -5.9, h);
    ops.push(add(Cone(c, c + v(0.0, 0.0, 1.7), 1.4, 1.05), 0.3)); // squat glass well
    ops.push(add(Cone(c + v(0.0, 0.0, 1.6), c + v(0.0, 0.0, 2.05), 0.72, 0.68), 0.15)); // neck
    ops.push(add(Ring(c + v(0.0, 0.0, 2.05), v(0.0, 0.0, 1.0).unit(), 0.7, cfg.r_feature(0.22)), 0.06)); // lip
    ops.push(sub(Cone(c + v(0.0, 0.0, 1.5), c + v(0.0, 0.0, 2.5), 0.26, 0.26), 0.05)); // mouth
    let d = v(-0.35, 0.3, 1.0).unit();
    let q0 = c + v(0.0, 0.0, 1.3);
    ops.push(add(Cone(q0, q0 + d * 5.4, cfg.r_haft(0.17), cfg.r_haft(0.14)), 0.04)); // quill shaft
    let side = d.cross(v(1.0, 0.4, 0.0)).unit();
    let mut nrm = d.cross(side);
    let t = cfg.pick(0.5, 0.9);
    ops.push(add(FlatCone::new(q0 + d * 2.0, q0 + d * 5.4, 0.62, 0.2, t, side), 0.12)); // vane
    if !cfg.fdm {
        for i in 0..6 {
            // barbs: slanted grooves on both halves of the vane
            let a = q0 + d * (2.4 + 0.45 * i as f64);
            for sg in [-1.0, 1.0] {
                ops.push(sub(
                    Cone(a + side * sg * 0.1 + nrm * t * 0.5, a + side * sg * 0.55 + d * 0.3 + nrm * t * 0.5, 0.05, 0.05),
                    0.02,
                ));
            }
        }
    }
    for ((x, y), tilt) in [((7.8, -2.3), 0.0), ((7.0, -3.6), 0.18)] {
        let cc = v(x, y, h + 0.18);
        nrm = v(tilt, 0.0, 1.0).unit();
        ops.push(add(Disc(cc, nrm.unit(), 0.75, (cfg.pick(0.36, 0.6)) / 2.0, 0.1), 0.04));
        ops.push(sub(Sphere(cc + nrm * 0.45, 0.28), 0.04)); // stamped face
    }
    ops
}

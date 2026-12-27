//! Arcanaloth, Medium, 25 mm base: a jackal-headed fiend scholar who deals in secrets and binding contracts, looking up
//! from an open ledger with the quill already on the page and a knowing half-snarl.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::common::cubic_line;
use crate::kits::limbs::{self, FlatCone};
use crate::kits::pose::{Pose, Sides};
use crate::kits::prims::Blade;
use crate::kits::{claws, garb, pose, props};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

fn curve(p0: V3, p1: V3, p2: V3, n: usize) -> Vec<V3> {
    linspace(0.0, 1.0, n).map(|t| p0 * (1.0 - t).powi(2) + p1 * (2.0 * t * (1.0 - t)) + p2 * (t * t)).collect()
}

/// Inner robe and open over-robe as one solid of revolution with folds: the over-robe stands proud of the inner one
/// outside the front opening, which widens downward and is edged by a raised border; its hem is higher and bordered.
fn robe(c: [f64; 2], z_top: f64, hh: f64) -> impl Prim {
    let span = z_top - hh;
    let fn_ = move |p: V3| {
        let q = ((z_top - p[2]) / span).clamp(0.0, 1.05);
        let (x, y) = (p[0] - c[0], p[1] - c[1] - 0.9 * q.powi(2)); // the skirts trail backward
        let th = x.atan2(-y);
        let r = (x * x + y * y).sqrt();
        let r0 = 1.0 / ((th.sin() / 2.75).powi(2) + (th.cos() / 2.3).powi(2)).sqrt();
        let body = r0 + 2.5 * q.powf(1.15) + 0.7 * q.powi(6);
        let pleat = 0.16 * (13.0 * th).sin().abs().powf(0.6) * (q * 5.0).clamp(0.0, 1.0);
        let ri = body - 0.45 + pleat;
        let fold = ((4.5 * th + 0.5 + 0.5 * (3.0 * q).sin()).sin().abs() - 0.6) * 0.95 * (q * 1.6).clamp(0.0, 1.0).powf(1.2);
        let ro = body + 0.35 + fold;
        let half = 0.2 + 0.42 * q;
        let e = (th.abs() - half) * r.max(1.0); // arc distance outside the opening
        let ro = ro + 0.24 * ((0.85 - (e - 0.6).abs()) / 0.25).clamp(0.0, 1.0); // front border
        let zh = hh + 0.75 + 0.2 * (4.0 * th).sin();
        let ro = ro + 0.24 * ((0.75 - (p[2] - zh - 0.75).abs()) / 0.25).clamp(0.0, 1.0); // hem border
        let inner = (r - ri) * 0.88;
        let outer = smax(smax((r - ro) * 0.8, -e, 0.25), zh - p[2], 0.25);
        inner.min(outer).max((p[2] - z_top).max(hh - 0.5 - p[2]))
    };
    Func(fn_, v(c[0] - 8.0, c[1] - 8.0, hh - 0.5), v(c[0] + 8.0, c[1] + 9.5, z_top + 0.1))
}

/// Jackal head in its local frame (-y is the muzzle). Returns ops.
fn head_ops(cfg: &Cfg, pp: impl Fn(V3) -> V3, rh: M3, hs: f64, neck: V3) -> Vec<Op> {
    let ee = |q: V3, r: V3, rr: Option<M3>| Ellipsoid(pp(q), r * hs, rr.map_or(rh, |rr| rh * rr));
    let cc = |a: V3, b: V3, ra: f64, rb: f64| Cone(pp(a), pp(b), ra * hs, rb * hs);
    // muzzle bridge lower jaw, parted
    let mut ops = vec![
        add(ee(v(0.0, 0.5, 0.25), v(1.7, 2.1, 1.65), None), 0.0),
        add(cc(v(0.0, 0.8, -0.8), rh.inv(neck - pp(v(0.0, 0.0, 0.0))) / hs, 1.45, 1.7), 0.7),
        add(cc(v(0.0, -1.0, 0.0), v(0.0, -4.3, -0.42), 1.12, 0.62), 0.55),
        add(ee(v(0.0, -2.4, 0.42), v(0.42, 1.9, 0.34), Some(rot(8.0, 0.0, 0.0))), 0.35),
        add(cc(v(0.0, -0.6, -1.2), v(0.0, -3.6, -1.98), 0.98, 0.52), 0.35),
    ];
    for sx in [-1.0, 1.0] {
        // cheek flews
        ops.push(add(ee(v(sx * 1.15, -0.35, -0.55), v(0.62, 1.1, 0.8), None), 0.45));
        ops.push(add(ee(v(sx * 0.42, -4.0, -0.6), v(0.45, 0.9, 0.48), None), 0.2));
    }
    // gape tongue
    ops.push(sub(ee(v(0.0, -3.5, -1.27), v(1.5, 1.95, cfg.pick(0.3, 0.28)), Some(rot(13.0, 0.0, 0.0))), 0.1));
    ops.push(add(cc(v(0.0, -1.6, -1.42), v(0.0, -3.5, -1.62), 0.42, 0.3), 0.15));
    for sx in [-1.0, 1.0] {
        // teeth
        ops.push(add(
            Cone(pp(v(sx * 0.45, -4.1, -0.85)), pp(v(sx * 0.45, -4.1, -1.6)), cfg.r_feature(0.31), cfg.pick(0.22, 0.45)),
            0.04,
        ));
        ops.push(add(
            Cone(pp(v(sx * 0.36, -3.55, -1.8)), pp(v(sx * 0.45, -3.6, -1.15)), cfg.r_feature(0.3), cfg.pick(0.22, 0.45)),
            0.04,
        ));
        if !cfg.fdm {
            for y in [-3.3, -2.7, -2.1] {
                ops.push(add(Cone(pp(v(sx * 0.66, y, -0.75)), pp(v(sx * 0.66, y, -1.25)), 0.34, 0.3), 0.04));
            }
        }
    }
    ops.push(add(ee(v(0.0, -4.85, -0.1), v(0.52, 0.4, 0.4), None), 0.08)); // nose pad
    for sx in [-1.0, 1.0] {
        // eye brow lower lid
        ops.push(sub(Sphere(pp(v(sx * 0.3, -5.2, -0.12)), 0.13), 0.04));
        ops.push(sub(ee(v(sx * 0.98, -1.35, 0.42), v(0.5, 0.62, 0.42), None), 0.1));
        ops.push(add(Sphere(pp(v(sx * 0.86, -1.2, 0.4)), 0.46 * hs), 0.02));
        ops.push(sub(Sphere(pp(v(sx * 1.16, -1.62, 0.4)), 0.12), 0.03));
        ops.push(add(cc(v(sx * 0.42, -1.95, 0.55), v(sx * 1.42, -0.75, 1.05), 0.27, 0.3), 0.12));
        ops.push(add(cc(v(sx * 0.6, -1.85, 0.02), v(sx * 1.35, -0.85, 0.12), 0.2, 0.22), 0.1));
        let (b0, tip) = (pp(v(sx * 1.0, 0.75, 1.25)), pp(v(sx * 1.95, 1.25, 5.3))); // ear
        let opening = rh * v(sx * 0.45, -1.0, 0.15).unit();
        let side = opening.cross(tip - b0);
        let t = cfg.pick(0.85, 1.15);
        ops.push(add(FlatCone::new(b0, tip, 1.12 * hs, cfg.r_feature(0.24), t, side).rounded(0.3 * t), 0.3));
        let cut = opening * (t * 0.5 + 0.12);
        ops.push(sub(
            FlatCone::new(b0 + (tip - b0) * 0.12 + cut, b0 + (tip - b0) * 0.78 + cut, 0.72 * hs, 0.16, cfg.pick(0.7, 0.5), side),
            0.12,
        ));
        for a in [-0.25, 0.25] {
            // tufts in the ear
            let q = b0 + (tip - b0) * 0.12 + side.unit() * a + opening * 0.3;
            ops.push(add(Cone(q, q + (tip - b0) * 0.3, 0.3, cfg.pick(0.26, 0.45)), 0.08));
        }
    }
    let q = pp(v(2.35, 0.95, 3.1));
    ops.push(add(Ring(q, (rh * v(0.1, 1.0, 0.2)).unit(), cfg.pick(0.55, 0.6), cfg.pick(0.3, 0.5)), 0.03)); // earring
    // layered ruff: cheek tufts, then two rows round the neck
    for (row, (z, y0, n, ln, r)) in [(-0.6, 0.6, 9, 1.5, 0.55), (-1.7, 0.9, 12, 1.9, 0.6)].into_iter().enumerate() {
        for i in 0..n {
            let a = 2.0 * PI * (i as f64 + 0.5 * row as f64) / n as f64;
            let d = v(a.sin(), a.cos(), 0.0);
            if row == 0 && d[1] < -0.45 {
                continue; // leave the jaw clear
            }
            let b = v(0.0, y0, z) + d * (1.25 + 0.2 * row as f64);
            let tipq = b + d * (0.75 + 0.15 * (i % 2) as f64) + v(0.0, 0.1, -ln);
            ops.push(add(Cone(pp(b), pp(tipq), r * hs, cfg.pick(0.28, 0.5)), 0.14));
        }
    }
    for i in 0..7 {
        // nape crest
        let (y, z) = (0.4 + 0.33 * i as f64, 1.75 - 0.05 * i as f64 * i as f64);
        ops.push(add(
            Cone(pp(v(0.0, y, z)), pp(v(0.12 * (-1.0_f64).powf(i as f64), y + 0.95, z + 0.15)), 0.5 * hs, cfg.pick(0.31, 0.5)),
            0.15,
        ));
    }
    ops
}

/// Short shoulder cape: solid to the body, softly folded, open at the front, with a scalloped and corded hem.
fn mantle(o: V3, rc: M3) -> impl Prim {
    let fn_ = move |p: V3| {
        let d = v(p[0] - o[0], p[1] - o[1], p[2] - o[2]);
        let V3([x, y, z]) = rc.inv(d);
        let y = y - 0.25;
        let q = (1.25 - z).max(0.0); // depth below the neckline
        let th = x.atan2(-y);
        let r = (x * x + y * y).sqrt();
        let e = 1.0 - (-q / 0.75).exp();
        let (a, b) = (1.7 + 4.65 * (1.0 - (-q / 0.42).exp()), 1.7 + 1.25 * e + 0.16 * q);
        let r0 = 1.0 / ((th.sin() / a).powi(2) + (th.cos() / b).powi(2)).sqrt();
        let hump = 0.75 * (-((x.abs() - 3.7) / 1.5).powi(2) - (y / 1.9).powi(2)).exp(); // rides over the shoulder joints
        let r0 = r0 + 0.26 * ((6.0 * th).sin().abs() - 0.6) * (q / 2.5).clamp(0.0, 1.0);
        let bot = 4.4 + 0.5 * (6.0 * th).sin().abs();
        let hem = ((0.55 - (q - bot + 0.55).abs()) / 0.2).clamp(0.0, 1.0);
        let gap = (0.3 + 0.09 * q - th.abs()) * r;
        let edge = ((0.5 - (-gap - 0.4).abs()) / 0.2).clamp(0.0, 1.0);
        let side = (r - r0 - 0.22 * hem.max(edge)) * 0.6;
        smax(side.max((z - 0.75 - hump) * 0.85), (1.25 - z - bot).max(gap), 0.15)
    };
    Func(fn_, o - V3::splat(7.5), o + V3::splat(7.5))
}

/// Closed book lying flat: spine toward -x, page block inset between the boards, raised spine bands.
fn closed_book(cfg: &Cfg, bb: &Local, hx: f64, hy: f64, hz: f64) -> Vec<Op> {
    let th = cfg.pick(0.24, 0.34);
    let mut ops = vec![add(bb.cuboid(v(0.0, 0.0, 0.0), v(hx - 0.22, hy - 0.22, hz), 0.05, M3::ID), 0.0)];
    ops.extend(
        [-1.0, 1.0]
            .into_iter()
            .map(|s| add(bb.cuboid(v(0.0, 0.0, s * (hz - th)), v(hx, hy, th), 0.08, M3::ID), 0.02))
            .collect::<Vec<_>>(),
    );
    ops.push(add(bb.cuboid(v(-hx + 0.25, 0.0, 0.0), v(0.35, hy, hz), 0.2, M3::ID), 0.03));
    ops.extend(
        [-hy * 0.55, 0.0, hy * 0.55]
            .into_iter()
            .map(|y| add(bb.cuboid(v(-hx + 0.12, y, 0.0), v(0.36, 0.2, hz + 0.05), 0.12, M3::ID), 0.05))
            .collect::<Vec<_>>(),
    );
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1098;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let zz = |z: f64| hh + z;
    // the ledger and the quill fix the hands
    let bb = Local { c: v(2.3, -6.0, zz(17.1)), r: rot(24.0, 0.0, 12.0), s: 1.0 };
    let nib = bb.p(v(-1.5, 0.1, 1.45));
    let qd = v(-0.68, -0.02, 0.8).unit();
    let hr = nib + qd * 2.9;
    let hl = bb.p(v(0.5, 0.4, -1.0));
    let pose = Pose {
        scale: 0.95,
        pelvis: v(0.0, 0.9, zz(14.2)),
        pelvis_rot: v(0.0, 0.0, 0.0),
        chest_rot: v(7.0, 0.0, 3.0),
        head_rot: v(0.0, 5.0, 12.0),
        span_mul: 0.98,
        head_scale: 1.1,
        arm_mul: 1.0,
        ankle: Sides(v(-1.6, 0.4, zz(1.35)), v(1.6, 0.0, zz(1.35))),
        toe: Sides(v(-0.1, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        knee_pole: Sides(v(0.0, -1.0, 0.0), v(0.0, -1.0, 0.0)),
        hand: Sides(hr + v(-0.5, 0.5, 0.0), hl),
        elbow_pole: Sides(v(-1.0, 0.25, -0.7), v(1.0, 0.3, -0.7)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, rc) = (jt.s, jt.rc);
    let pel = jt.pelvis;
    let upc = rc * v(0.0, 0.0, 1.0);
    let waist = pel + v(0.0, -0.1, 1.6);
    let mut ops = [vec![add(robe([pel[0], pel[1] - 0.1], waist[2], hh), 0.0)], pose::torso(&jt, 0.0, 1.02)]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.2, false));
        ops.extend(garb::bell_sleeve(cfg, jt.elbow[sx], jt.wrist[sx], 2.7));
    }
    // sash with a knot and hanging ends
    for i in 0..3 {
        ops.push(add(
            Ring(
                waist + v(0.0, 0.0, -0.55 + 0.5 * i as f64),
                v(0.03 * i as f64, 0.04, 1.0).unit(),
                2.45 + (if i != 1 { 0.06 } else { 0.0 }),
                0.36,
            ),
            0.12,
        ));
    }
    let kn = waist + v(-1.0, -2.55, -0.1);
    ops.push(add(Ellipsoid(kn, v(0.7, 0.5, 0.65), M3::ID), 0.1));
    for [dx, l] in [[-0.55, 5.4], [0.35, 4.4]] {
        let q = curve(kn, kn + v(dx * 0.6, -0.75, -l * 0.5), kn + v(dx, -1.15, -l), 9);
        ops.push(add(Blade::new(&q, &linspace(0.45, 0.62, 9).collect::<Vec<_>>(), cfg.pick(0.8, 1.1), v(0.0, -1.0, 0.2)), 0.1));
        ops.extend(
            [-0.22, 0.22]
                .into_iter()
                .map(|x| sub(Cone(q[q.len() - 1] + v(x, -0.4, -0.7), q[q.len() - 1] + v(x, -0.4, 0.5), 0.09, 0.09), 0.03))
                .collect::<Vec<_>>(),
        );
    }
    // stole over the shoulders, amulet
    let mut f = Field::new(v(-9.5, -11.0, hh - 0.6), v(9.5, 9.0, hh + 35.0), cfg.vox(cfg.pick(0.105, 0.11)));
    f.apply_ops(&ops);
    let chest = jt.neck - upc * 3.3;
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 12) {
            let o = jt.neck - upc * (0.9 + 5.4 * t);
            if let Some(p) =
                f.surface_point(o + rc * v(0.0, 0.3, 0.0), rc * v(sx * (0.95 - 0.55 * t), -1.0, 0.35 * (1.0 - t)), 5.0)
            {
                pts.push(p);
            }
        }
        det.extend(limbs::chain(&cubic_line(&pts, 30), &[0.5; 30], 0.12)); // smooth line through the samples
    }
    let am = f.surface_point(chest, rc * v(0.0, -1.0, 0.0), 5.0).ok_or("no chest for the amulet")?;
    let ra = rc * rot(0.0, 45.0, 0.0); // a square plaque hung by its corner
    det.push(add(Cuboid(am, v(0.85, 0.5, 0.85), 0.08, ra), 0.04));
    det.push(sub(Cuboid(am + rc * v(0.0, -0.5, 0.0), v(0.58, 0.16, 0.58), 0.03, ra), 0.02));
    det.push(add(Cuboid(am + rc * v(0.0, -0.4, 0.0), v(0.3, 0.3, 0.3), 0.08, ra), 0.02));
    for sx in [-1.0, 1.0] {
        // its chain
        for vv in linspace(0.12, 1.0, 8) {
            let o = chest + upc * (0.9 + 2.2 * vv);
            if let Some(q) = f.surface_point(o + rc * v(0.0, 0.3, 0.0), rc * v(sx * 0.62 * vv, -1.0, 0.0), 5.0) {
                det.push(add(Sphere(q, 0.34), 0.05));
            }
        }
    }
    f.apply_ops(&det);
    // shoulder cape and a scroll case slung on the back of the sash
    let mut det = vec![add(mantle(jt.neck - upc * 0.3, rc), 0.12)];
    let (a, b) = (waist + v(-2.3, 2.75, 0.5), waist + v(2.3, 2.75, -0.9));
    let u = (b - a).unit();
    det.push(add(Cone(a, b, 0.82, 0.82), 0.1));
    det.extend(
        [0.0, 0.14, 0.86, 1.0]
            .into_iter()
            .map(|vv| add(Ring(a + (b - a) * vv, u.unit(), 0.8, cfg.pick(0.26, 0.36)), 0.04))
            .collect::<Vec<_>>(),
    );
    det.extend([0.36, 0.64].into_iter().map(|vv| add(Ring(a + (b - a) * vv, u.unit(), 0.85, 0.36), 0.06)).collect::<Vec<_>>());
    // head
    let (cc, rh, hs) = (jt.head, jt.rh, jt.hs);
    let pp = |q: V3| cc + rh * (q * hs);
    det.extend(head_ops(cfg, pp, rh, hs, jt.neck));
    let head_top = pp(v(0.0, 0.5, 1.9))[2] - hh;
    // hands
    let (fb, fd) = pose::fist(cfg, hr, qd, v(-0.75, 0.15, -0.6), s);
    det.push(add(Cone(jt.wrist[-1.0] - (jt.wrist[-1.0] - jt.elbow[-1.0]).unit() * 1.6, hr, 0.72, 0.72), 0.2));
    det.extend(fb);
    det.extend(fd);
    let bk = (v(-0.75, 0.15, -0.6) - qd * v(-0.75, 0.15, -0.6).dot(qd)).unit();
    let fg = qd.cross(bk);
    for i in 0..4 {
        // talons at the finger ends
        let o = hr + qd * (-0.68 + 0.45 * i as f64) * s + fg * 0.5 * s - bk * 0.62 * s;
        det.push(add(Cone(o, o - bk * 0.55 - fg * 0.6, cfg.r_feature(0.24), cfg.pick(0.14, 0.45)), 0.04));
    }
    let mut ho = Vec::new();
    let fw = (jt.hand[1.0] - jt.elbow[1.0]).unit();
    det.push(add(Cone(jt.wrist[1.0] - fw * 1.8, jt.wrist[1.0] + fw * 0.2, 0.72, 0.66), 0.15));
    claws::hand(
        cfg,
        &mut ho,
        jt.wrist[1.0],
        (fw * 0.6 + bb.r * v(-0.1, 0.5, 0.0)).unit(),
        bb.r.0[2],
        1.15,
        20.0,
        10.0,
        1.0,
        18.0,
    );
    det.extend(ho);
    f.apply_ops(&det);
    f.apply_ops(&props::open_book(cfg, &bb, 2.75, 2.15, 0.62));
    // ribbon bookmark hanging from the foot of the spine
    let q = curve(bb.p(v(0.1, -2.1, 0.1)), bb.p(v(0.1, -3.0, 0.0)), bb.p(v(0.1, -2.9, 0.0)) + v(0.3, 0.0, -2.0), 20);
    f.apply_ops(&limbs::chain_even(&q, cfg.r_feature(0.4), 0.05));
    // quill: nib on the page, a long curved plume above the hand
    let mut qops = vec![
        add(Cone(nib - qd * 0.1, nib + qd * 1.0, cfg.pick(0.3, 0.5), cfg.r_haft(0.42)), 0.04),
        add(Cone(nib + qd * 1.0, nib + qd * 5.0, cfg.r_haft(0.42), cfg.r_haft(0.42)), 0.04),
    ];
    let bend = v(0.0, -1.0, 0.0).cross(qd).unit();
    let rib = linspace(0.0, 1.0, 15).map(|a| nib + qd * (4.3 + 7.6 * a) - bend * 1.7 * a.powi(2)).collect::<Vec<_>>();
    let w = linspace(0.0, 1.0, 15).map(|t| 0.5 + (PI * (t * 0.86 + 0.06).clamp(0.0, 1.0)).sin().powf(0.7)).collect::<Vec<_>>();
    qops.push(add(Blade::new(&rib, &w, cfg.pick(0.8, 1.35), v(0.0, 1.0, 0.0)), 0.08));
    for y in [-1.0, 1.0] {
        let off = v(0.0, y * cfg.pick(0.32, 0.55), 0.0);
        // rachis
        qops.extend(limbs::chain(
            &rib[..13].iter().copied().map(|p| p + off).collect::<Vec<_>>(),
            &linspace(0.32, 0.22, 13).collect::<Vec<_>>(),
            0.06,
        ));
        for i in 2..13 {
            // barbs
            let d = (rib[i + 1] - rib[i]).unit();
            let sd = d.cross(v(0.0, 1.0, 0.0)).unit();
            for sg in [-1.0, 1.0] {
                let a = rib[i] + off * 1.35 + sd * sg * 0.42;
                qops.push(sub(Cone(a, a + (sd * sg * 0.9 + d * 0.85) * 1.1, 0.11, 0.11), 0.03));
            }
        }
    }
    f.apply_ops(&qops);
    // tail: a brush sweeping out from under the hem at the back right
    let tt = curve(v(-1.5, 5.0, zz(2.6)), v(-6.0, 11.8, zz(0.6)), v(-9.6, 2.2, zz(2.3)), 22);
    let rt = linspace(0.08, 0.97, 22).map(|t| 0.75 + 0.95 * (PI * t).sin().powf(0.9)).collect::<Vec<_>>();
    let mut g = limbs::chain(&tt, &rt, 0.1);
    for i in 3..21 {
        let d = (tt[(i + 1).min(21)] - tt[i - 1]).unit();
        let u = d.cross(v(0.0, 0.0, 1.0)).unit();
        let vv = u.cross(d);
        for j in 0..8 {
            let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / 8.0;
            let o = u * a.cos() + vv * a.sin();
            if o[2] < -0.6 {
                continue;
            }
            let p = tt[i] + o * rt[i] * 0.72;
            g.push(add(Cone(p, p + d * rng.uniform(1.3, 1.8) + o * 0.45, 0.45, cfg.pick(0.33, 0.5)), 0.12));
        }
    }
    g.push(add(
        Cone(
            tt[tt.len() - 1],
            tt[tt.len() - 1] + (tt[tt.len() - 1] - tt[tt.len() - 3]).unit() * 1.7 + v(0.0, 0.0, 0.5),
            0.8,
            cfg.pick(0.34, 0.5),
        ),
        0.15,
    ));
    // paws under the hem
    for sx in [-1.0, 1.0] {
        for a in [-26.0, 0.0, 26.0] {
            let d = rot(0.0, 0.0, a + sx * 6.0) * v(0.0, -1.0, 0.0);
            let o = v(sx * 1.7, -4.1, zz(0.6));
            g.push(add(Ellipsoid(o + d * 1.1, v(0.5, 0.8, 0.5), rot(0.0, 0.0, a + sx * 6.0)), 0.12));
            g.push(add(
                Cone(o + d * 1.7 + v(0.0, 0.0, 0.1), o + d * 2.4 - v(0.0, 0.0, 0.2), cfg.r_feature(0.27), cfg.pick(0.16, 0.45)),
                0.04,
            ));
        }
    }
    // book stack and candle
    let mut z = hh + 0.1;
    for ([x, y], a, V3([hx, hy, hz])) in
        [([-7.0, -5.0], 24.0, v(2.0, 2.6, 0.8)), ([-6.9, -4.9], 2.0, v(1.8, 2.3, 0.62)), ([-7.0, -5.0], 41.0, v(1.5, 2.0, 0.7))]
    {
        z += hz;
        g.extend(closed_book(cfg, &Local { c: v(x, y, z), r: rot(0.0, 0.0, a), s: 1.0 }, hx, hy, hz + 0.03));
        z += hz;
    }
    let c = v(-7.0, -5.0, z);
    g.push(add(Cone(c + v(0.0, 0.0, 0.3), c + v(0.0, 0.0, 2.2), 0.78, 0.68), 0.1));
    g.push(add(Ellipsoid(c + v(0.0, 0.0, 0.12), v(1.25, 1.1, 0.35), M3::ID), 0.25));
    g.push(add(Cone(c + v(0.0, 0.0, 2.7), c + v(0.05, 0.0, 3.3), cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5)), 0.04));
    g.push(add(Cone(c + v(0.05, 0.0, 3.6), c + v(0.2, 0.0, 4.7), cfg.pick(0.46, 0.58), cfg.pick(0.2, 0.5)), 0.12));
    for [a, l] in [[0.4_f64, 1.5_f64], [1.9, 1.0], [3.4, 1.8], [5.0, 1.2]] {
        // wax runs
        let o = v(a.cos(), a.sin(), 0.0) * 0.72;
        g.push(add(Cone(c + o + v(0.0, 0.0, 2.5), c + o * 1.1 + v(0.0, 0.0, 2.5 - l), 0.24, 0.3), 0.1));
    }
    // scrolls and the contract
    g.extend(props::scroll(cfg, v(6.2, 3.8, zz(0.85)), v(8.6, -0.6, zz(0.85)), 0.85));
    g.extend(props::scroll(cfg, v(8.7, 3.6, zz(0.75)), v(5.4, 6.6, zz(0.75)), 0.75));
    g.extend(props::scroll(cfg, v(7.4, 0.9, zz(2.0)), v(6.6, 4.6, zz(2.1)), 0.72));
    let kk = Local { c: v(5.2, -7.1, zz(0.3)), r: rot(0.0, 0.0, 32.0), s: 1.0 };
    g.push(add(kk.cuboid(v(0.0, 0.0, 0.0), v(1.85, 2.5, 0.42), 0.08, M3::ID), 0.0));
    g.push(add(kk.cone(v(-1.7, 2.45, 0.35), v(1.7, 2.45, 0.35), 0.62, 0.62), 0.1));
    g.push(add(kk.cone(v(-1.7, -2.45, 0.2), v(1.7, -2.45, 0.2), 0.62, 0.62), 0.1));
    for (i, y) in [1.35, 0.8, 0.25, -0.3].into_iter().enumerate() {
        g.push(sub(kk.cone(v(-1.4, y, 0.48), v(1.4 - (if i == 3 { 0.5 } else { 0.0 }), y, 0.48), 0.15, 0.15), 0.03));
    }
    g.push(add(kk.ell(v(0.8, -1.3, 0.45), v(0.65, 0.65, 0.3), M3::ID), 0.05));
    g.push(sub(kk.sphere(v(0.8, -1.3, 0.85), 0.22), 0.04));
    let mut ground = Field::from_ops(&g, cfg.vox(cfg.pick(0.115, 0.12)), 0.5);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.15);
    ground.fill_voids();
    f.fill_voids();
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&f.to_solid()?), &[("head_top", head_top)])
}

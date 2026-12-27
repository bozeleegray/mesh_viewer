//! Ultroloth, Medium, 25 mm base: a faceless yugoloth general hovering over the ground it has just bought.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::common::{cubic_line, polyfit, polyval};
use crate::kits::pose::{Pose, Sides};
use crate::kits::prims::{Blade, Diff, Plane};
use crate::kits::undead::spline;
use crate::kits::{claws, garb, pose};
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Angle from the front and distance to the axis at c, which trails backward with q.
fn polar(p: V3, c: [f64; 2], trail: f64, q: f64) -> (f64, f64) {
    let (x, y) = (p[0] - c[0], p[1] - c[1] - trail * q.powi(2));
    (x.atan2(-y), (x * x + y * y).sqrt())
}

fn ell(th: f64, a: f64, b: f64) -> f64 {
    1.0 / ((th.sin() / a).powi(2) + (th.cos() / b).powi(2)).sqrt()
}

/// Narrow pleated robe, its torn hem hanging clear of the ground; the underside is a cone, so it needs no flat bridge.
fn robe(cfg: &Cfg, c: [f64; 2], z_top: f64, z_hem: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let fn_ = move |p: V3| {
        let q = ((z_top - p[2]) / (z_top - z_hem)).clamp(0.0, 1.1);
        let (th, r) = polar(p, c, 0.5, q);
        let w = (q * 3.0).clamp(0.0, 1.0);
        let pleat = 0.3 * ((7.0 * th + 0.5 * (4.0 * q).sin()).sin().abs().powf(0.7) - 0.6) * w;
        let ro = ell(th, 2.55, 2.1) + 1.25 * q.powf(1.3) + pleat;
        let hem = z_hem + 0.7 * (5.0 * th + 0.6).sin() + 0.25 * (9.0 * th).sin();
        let under = hem + (1.1 * (ro - r - cfg.pick(0.9, 1.3))).clamp(0.0, 3.0); // blunt lip
        smax((r - ro) * 0.85, ((under - p[2]) * 0.65).max(p[2] - z_top), 0.15)
    };
    Func(fn_, v(c[0] - 5.5, c[1] - 5.5, z_hem - 1.5), v(c[0] + 5.5, c[1] + 6.0, z_top + 0.1))
}

/// Heavy cloak behind the arms, solid to the robe: it falls in deep folds and sweeps back to a train on the ground.
fn cloak(cfg: &Cfg, c: [f64; 2], z_top: f64, hh: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let fn_ = move |p: V3| {
        let q = ((z_top - p[2]) / (z_top - hh)).clamp(0.0, 1.02);
        let (th, r) = polar(p, c, 1.7, q);
        let cap = 1.0 - (-(z_top - p[2]).max(0.0) / 0.8).exp();
        let fold = 0.95 * ((4.5 * th + 0.35 * (5.0 * q).sin()).sin().abs().powf(0.8) - 0.55) * (q * 2.2).clamp(0.0, 1.0);
        let ro = ell(th, 2.0 + 2.5 * cap + 1.2 * q, 1.6 + 1.3 * cap + 1.7 * q.powf(1.4) + 0.9 * q.powi(6)) + fold;
        let side = th.abs();
        let gap = 1.72 - 0.55 * (1.0 - (1.0 - q.clamp(0.0, 1.0)).powi(2)) + 0.07 * (9.0 * q).sin();
        let edge = (gap - side) * r.max(1.0);
        let ro = ro + 0.3 * ((0.85 + edge) / 0.25).clamp(0.0, 1.0); // rolled border down the front edges
        let back = ((side - 1.3) / 1.2).clamp(0.0, 1.0);
        let hem = hh - 0.6
            + 4.2 * (1.0 - back).powf(1.4)
            + (0.6 * (7.0 * th).sin() + 0.25 * (11.0 * th + 1.0).sin()) * (1.0 - 0.6 * back);
        let under = hem + (1.0 * (ro - r - cfg.pick(1.0, 1.4))).clamp(0.0, 2.6) * (1.0 - 0.6 * back);
        smax(smax((r - ro) * 0.8, edge * 0.9, cfg.pick(0.6, 1.1)), ((under - p[2]) * 0.65).max(p[2] - z_top), 0.2)
    };
    Func(fn_, v(c[0] - 8.0, c[1] - 6.0, hh - 0.6), v(c[0] + 8.0, c[1] + 9.5, z_top + 0.1))
}

/// Standing collar: a flaring shell open at the front, its top edge rising to a point at each side and at the back.
fn collar(o: V3, rr: M3, t: f64) -> impl Prim {
    let fn_ = move |p: V3| {
        let d = v(p[0] - o[0], p[1] - o[1], p[2] - o[2]);
        let V3([x, y, z]) = rr.inv(d);
        let th = x.atan2(-y);
        let r = (x * x + y * y).sqrt();
        let u = (z / 5.0).clamp(-0.3, 1.2);
        let rs = ell(th, 2.15, 1.85) + 1.7 * u.max(0.0).powf(1.3);
        let top = 3.3 + 1.7 * (1.5 * (th.abs() - PI)).cos().abs().powf(1.5);
        let rib = 0.16 * ((0.3 - (4.5 * th).sin().abs()) / 0.2).clamp(0.0, 1.0);
        let sh = ((r - rs).abs() - t / 2.0 - rib) * 0.88;
        smax(smax(sh, (0.95 + 0.1 * z - th.abs()) * r.max(0.5), 0.25), ((z - top) * 0.8).max(-1.4 - z), 0.25)
    };
    Func(fn_, o - V3::splat(6.0), o + V3::splat(6.5))
}

/// Tall smooth skull narrowing to a small chin; -y is the face.
fn head_ops(cfg: &Cfg, pp: impl Fn(V3) -> V3, rh: M3, hs: f64) -> (Vec<Op>, Vec<Vec<V3>>) {
    let mut veins = Vec::new();
    let ee = |q: V3, r: V3, rr: Option<M3>| Ellipsoid(pp(q), r * hs, rr.map_or(rh, |rr| rh * rr));
    // skull drawn up and back long blank face chin
    let mut ops = vec![
        add(ee(v(0.0, 0.35, 1.0), v(1.9, 2.15, 2.3), None), 0.0),
        add(ee(v(0.0, 1.0, 1.9), v(1.55, 1.7, 1.9), Some(rot(-25.0, 0.0, 0.0))), 0.8),
        add(ee(v(0.0, -0.45, -0.7), v(1.2, 1.25, 1.7), None), 0.8),
        add(ee(v(0.0, -0.95, -1.75), v(0.6, 0.6, 0.6), None), 0.5),
    ];
    for s in [-1.0, 1.0] {
        // cheekbone
        ops.push(add(ee(v(s * 1.15, -0.75, -0.35), v(0.5, 0.7, 0.45), None), 0.5));
        ops.push(sub(ee(v(s * 1.2, -0.75, -1.35), v(0.35, 0.8, 0.7), Some(rot(0.0, s * 15.0, 0.0))), 0.4));
        let mm = rot(0.0, 0.0, s * 30.0) * rot(-6.0, s * 32.0, 0.0); // slanted, turned to the side
        let c = v(s * 0.98, -1.42, 0.5);
        // smooth, lidless opal
        ops.push(add(ee(c, v(0.95, 0.5, 1.5), Some(mm)), 0.2));
        ops.push(sub(ee(c + mm * v(0.0, -0.42, 0.0), v(0.8, 0.42, 1.32), Some(mm)), 0.05));
        ops.push(add(ee(c + mm * v(0.0, 0.03, 0.0), v(0.7, 0.62, 1.2), Some(mm)), 0.03));
        if !cfg.fdm {
            // veins over the temples
            for pts in [
                vec![v(1.5, -0.7, 1.7), v(1.75, 0.1, 2.2), v(1.45, 0.8, 3.0), v(0.9, 1.0, 3.6)],
                vec![v(1.75, 0.1, 2.2), v(1.95, 0.8, 1.9), v(1.7, 1.7, 2.1)],
            ] {
                let ln = spline(&pts.iter().copied().map(|V3([x, y, z])| pp(v(s * x, y, z))).collect::<Vec<_>>(), 6);
                veins.push(ln);
            }
        }
    }
    (ops, veins)
}

/// Centre line of the whip: out of the handle, up behind the head, round the left side and down to a coil in front.
fn lash(hh: f64, grip: V3, ax: V3) -> Vec<V3> {
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut pts = vec![
        grip + ax * 2.6,
        grip + ax * 5.0,
        vv(-9.3, 1.6, 30.0),
        vv(-6.6, 6.6, 31.6),
        vv(-1.0, 9.6, 28.4),
        vv(5.2, 9.0, 22.4),
        vv(9.6, 4.6, 16.2),
        vv(10.5, -1.2, 10.6),
        vv(8.0, -6.3, 6.2),
        vv(3.2, -9.0, 3.0),
        vv(-1.2, -9.2, 1.0),
    ];
    pts.extend(
        [-120.0_f64, -170.0, -230.0, -290.0, -345.0]
            .into_iter()
            .map(f64::to_radians)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|a| vv(-2.4 + 2.2 * a.cos(), -7.2 + 1.9 * a.sin(), 0.65))
            .collect::<Vec<_>>(),
    );
    spline(&pts, 10)
}

/// Dropped arms, coins and slag.
fn ground_ops(cfg: &Cfg, hh: f64, seed: u64) -> Vec<Op> {
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut g = Vec::new();
    // round shield, lying tilted on a rock at the right
    let ss = Local { c: vv(-7.7, 1.2, 1.7), r: rot(0.0, -30.0, 0.0) * rot(14.0, 0.0, 0.0), s: 1.0 };
    g.push(add(Ellipsoid(vv(-9.0, 1.4, 0.4), v(1.9, 2.4, 1.6), M3::ID), 0.0));
    g.push(add(
        Diff(
            ss.ell(v(0.0, 0.0, -1.2), v(3.6, 3.6, 2.0), M3::ID),
            Plane(ss.p(v(0.0, 0.0, -0.35)), (ss.r * v(0.0, 0.0, 1.0)).unit()),
            0.05,
        ),
        0.05,
    ));
    g.push(add(Ring(ss.p(v(0.0, 0.0, -0.1)), ss.r.0[2].unit(), 2.95, cfg.pick(0.36, 0.5)), 0.05));
    g.push(add(ss.sphere(v(0.0, 0.0, 0.55), 0.85), 0.1));
    for i in 0..8 {
        let a = PI * i as f64 / 4.0;
        g.push(add(ss.sphere(v(2.2 * a.cos(), 2.2 * a.sin(), 0.38), cfg.r_feature(0.3)), 0.04));
    }
    // sword, flat on the ground at the front left
    let (a, d) = (vv(9.4, -3.0, 0.65), v(-0.62, -0.78, 0.0).unit());
    let sd = v(-d[1], d[0], 0.0);
    let q = vv(3.6, -10.2, 0.62);
    g.push(add(
        Blade::new(&[a, a + (q - a) * 0.72, q], &[0.72, 0.62, cfg.pick(0.2, 0.5)], cfg.pick(0.75, 1.2), v(0.0, 0.0, 1.0)),
        0.0,
    ));
    g.push(add(Cone(a - sd * 1.6, a + sd * 1.6, cfg.pick(0.42, 0.52), cfg.pick(0.42, 0.52)), 0.05));
    g.push(add(Cone(a, a - d * 1.7, cfg.pick(0.4, 0.5), cfg.pick(0.4, 0.5)), 0.04));
    g.push(add(Sphere(a - d * 2.0, 0.62), 0.04));
    g.push(sub(Cone(a + d * 0.6 + v(0.0, 0.0, 0.5), a + d * 5.0 + v(0.0, 0.0, 0.5), 0.2, 0.2), 0.03));
    // helmet on its side at the left
    let h = Local { c: vv(8.0, 2.6, 1.55), r: rot(0.0, 0.0, 35.0) * rot(-62.0, 14.0, 0.0), s: 1.0 };
    let dome = Diff(
        h.ell(v(0.0, 0.0, 0.0), v(1.95, 2.15, 2.3), M3::ID),
        Plane(h.p(v(0.0, 0.0, -0.75)), (h.r * v(0.0, 0.0, 1.0)).unit()),
        0.05,
    );
    let hollow = || h.ell(v(0.0, 0.0, -0.6), v(1.2, 1.4, 1.3), M3::ID);
    g.push(add(Diff(dome, hollow(), 0.08), 0.0));
    g.push(add(Diff(Ring(h.p(v(0.0, 0.0, -0.65)), h.r.0[2].unit(), 1.95, cfg.pick(0.4, 0.52)), hollow(), 0.05), 0.05));
    g.push(add(
        Tube::new(
            &linspace(-1.35, 1.35, 12).map(|t| h.p(v(0.0, 2.1 * t.sin(), 0.1 + 2.25 * t.cos()))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.32, 0.45); 12],
            false,
        ),
        0.08,
    ));
    // purse and coins at the front right
    let p = vv(-7.8, -5.6, 0.9);
    g.push(add(Ellipsoid(p, v(1.7, 1.5, 1.15), M3::ID), 0.0));
    g.push(add(Cone(p + v(0.9, -0.6, 0.35), p + v(2.0, -1.3, 0.25), 0.55, 0.85), 0.25));
    g.push(sub(Cone(p + v(2.1, -1.35, 0.25), p + v(3.2, -2.0, 0.1), 0.22, 0.42), 0.06));
    g.push(add(Ring(p + v(1.25, -0.8, 0.33), v(1.0, -0.65, 0.0).unit(), 0.6, cfg.pick(0.25, 0.34)), 0.05));
    let mut rng = Rng::new(seed);
    for [x, y, z, t] in [
        [-5.2, -7.9, 0.5, 8.0],
        [-6.4, -8.4, 0.5, -10.0],
        [-4.9, -9.2, 0.45, 6.0],
        [-6.0, -7.4, 0.8, 24.0],
        [-7.9, -7.9, 0.45, 9.0],
        [-9.6, -4.0, 0.5, 14.0],
        [-2.5, -7.2, 0.75, 5.0],
    ] {
        let cc = Local { c: vv(x, y, z), r: rot(t, rng.uniform(-10.0, 10.0), 0.0), s: 1.0 };
        let (r, t) = (0.85, cfg.pick(0.3, 0.5));
        g.push(add(Func(move |p: V3| disc(p, &cc, r, t), cc.c - V3::splat(1.2), cc.c + V3::splat(1.2)), 0.03));
        if !cfg.fdm {
            g.push(sub(Ring(cc.p(v(0.0, 0.0, 0.32)), cc.r.0[2].unit(), 0.52, 0.09), 0.02));
        }
    }
    // slag spikes at the back and sides
    for [x, y, h1, r, lx, ly] in [
        [-6.2, 7.2, 4.2, 1.5, -0.6, 0.4],
        [-8.0, 5.4, 2.5, 1.3, -0.7, 0.1],
        [-4.2, 9.2, 2.2, 1.2, -0.2, 0.5],
        [6.6, 7.6, 3.4, 1.5, 0.5, 0.5],
        [8.4, 5.8, 1.9, 1.1, 0.4, 0.2],
    ] {
        g.push(add(spike(vv(x, y, -0.4), vv(x + lx, y + ly, h1), r, cfg.pick(0.35, 0.55), rng.uniform(0.0, 6.0)), 0.15));
    }
    g
}

fn disc(p: V3, cc: &Local, r: f64, t: f64) -> f64 {
    let d = p - cc.c;
    let V3([x, y, z]) = cc.r.inv(d);
    smax((x * x + y * y).sqrt() - r, z.abs() - t, 0.08)
}

/// Five-sided splinter of slag.
fn spike(a: V3, b: V3, ra: f64, rb: f64, ph: f64) -> impl Prim {
    let fn_ = move |p: V3| {
        let u = ((p[2] - a[2]) / (b[2] - a[2])).clamp(0.0, 1.0);
        let (x, y) = (p[0] - a[0] - (b[0] - a[0]) * u, p[1] - a[1] - (b[1] - a[1]) * u);
        let mut d = f64::MIN;
        for i in 0..5 {
            let t = ph + 2.0 * PI * i as f64 / 5.0 + 0.35 * (3.0 * i as f64).sin();
            let vv = x * t.cos() + y * t.sin();
            d = d.max(vv);
        }
        ((d - (ra + (rb - ra) * u)) * 0.85).max((p[2] - b[2]).max(a[2] - p[2]))
    };
    let e = ra * 1.6;
    Func(fn_, a.min(b) - v(e, e, 0.0), a.max(b) + v(e, e, 0.05))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1170;
    let diam = 25.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let (grip, ax) = (vv(-8.0, -3.4, 22.6), v(-0.12, 0.28, 0.95).unit());
    let palm = vv(6.3, -5.2, 23.6);
    let pose = Pose {
        scale: 0.95,
        pelvis: vv(0.0, 0.6, 16.6),
        pelvis_rot: v(0.0, 0.0, 0.0),
        chest_rot: v(3.0, 0.0, 6.0),
        head_rot: v(7.0, 0.0, -6.0),
        span_mul: 0.9,
        head_scale: 1.14,
        arm_mul: 1.1,
        torso_mul: 1.04,
        ankle: Sides(vv(-1.1, 0.4, 3.6), vv(1.1, 0.9, 4.4)),
        hand: Sides(grip + v(0.4, 0.5, -0.2), palm),
        elbow_pole: Sides(v(-0.6, 0.5, -0.9), v(0.8, 0.3, -0.9)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, rc, rh, hs) = (jt.s, jt.rc, jt.rh, jt.hs);
    let (pel, neck) = (jt.pelvis, jt.neck);
    let waist = pel + v(0.0, -0.05, 1.7);
    let mut f = Field::new(v(-r_b, -r_b, hh - 0.7), v(r_b, r_b, hh + 34.5), cfg.vox(0.118));
    // body, robe, cloak
    // no pectorals: a flat, gaunt chest
    let mut ops = [
        vec![add(robe(cfg, [pel[0], pel[1]], waist[2], hh + 4.6), 0.0)],
        pose::torso(&jt, 0.0, 0.86)
            .into_iter()
            .enumerate()
            .filter(|(i, _)| ![5, 8].contains(&i))
            .map(|(_, o)| o)
            .collect::<Vec<_>>(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    ops.push(add(cloak(cfg, [0.0, 0.75], neck[2] - 0.2, hh), 0.25));
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.98, false));
        ops.extend(garb::bell_sleeve(cfg, jt.elbow[sx], jt.wrist[sx], 3.3));
    }
    // feet hanging slack under the hem
    for (sx, y, z) in [(-1.0, 0.2, 3.7), (1.0, 0.8, 4.4)] {
        let a = vv(sx * 1.15, y, z);
        ops.push(add(Cone(a + v(0.0, 0.0, 3.2), a, 0.85, 0.68), 0.15));
        ops.push(add(Cone(a, a + v(sx * 0.1, -0.75, -1.1), 0.7, 0.62), 0.2));
        for u in [-0.42, 0.0, 0.42] {
            let b = a + v(sx * 0.1 + u, -0.95, -1.35);
            ops.push(add(Cone(b, b + v(u * 0.35, -0.35, -1.0), cfg.r_feature(0.33), cfg.r_feature(0.3)), 0.1));
        }
    }
    f.apply_ops(&ops);
    // belt, tabard with cut sigils
    let mut det = [[0.35, 0.36], [-0.3, 0.46]]
        .into_iter()
        .map(|[z, r]| add(Ring(waist + v(0.0, 0.0, z), UP, 2.3, r), 0.12))
        .collect::<Vec<_>>();
    let mut cl = Vec::new();
    for z in linspace(waist[2] - 0.5, hh + 6.2, 14) {
        if let Some(p) = f.surface_point(v(pel[0], pel[1], z), v(0.0, -1.0, 0.0), 8.0) {
            cl.push(p);
        }
    }
    let co_y: [f64; 3] = polyfit(cl.iter().map(|p| (p[2], p[1])));
    let (z1, z0, th) = (cl[0][2] + 0.3, cl[cl.len() - 1][2], cfg.pick(0.42, 0.57));
    let cl = cl.iter().copied().map(|p| v(pel[0], polyval(&co_y, p[2]), p[2])).collect::<Vec<_>>();
    let border = cfg.pick(0.22, 0.12);
    let tabard = move |p: V3| {
        // one panel with a raised border and a pointed foot
        let x = (p[0] - pel[0]).abs();
        let w = (0.95 + 0.4 * (z1 - p[2]) / (z1 - z0)).min((p[2] - (z0 - 1.5)) * 0.9);
        let lip = border * ((x - w + 0.42) / 0.12).clamp(0.0, 1.0);
        let y = p[1] - polyval(&co_y, p[2]);
        smax(smax((x - w) * 0.8, p[2] - z1, 0.1), (-y - th - lip).max(y - 0.7), 0.12)
    };
    let (y0, y1) =
        linspace(z0 - 1.5, z1, 20).map(|z| polyval(&co_y, z)).fold((f64::MAX, f64::MIN), |(a, b), y| (a.min(y), b.max(y)));
    det.push(add(Func(tabard, v(pel[0] - 1.6, y0 - 0.9, z0 - 1.5), v(pel[0] + 1.6, y1 + 0.8, z1)), 0.05));
    let g = cfg.pick(0.15, 0.2);
    for (i, kind) in [(2, 0), (5, 1), (8, 2), (11, 0)] {
        // sigils: eye, scales, spiral
        let c = cl[i] + v(0.0, -th, 0.0);
        let ll;
        if kind == 0 {
            ll = vec![vec![[-0.6, 0.0], [0.0, 0.42], [0.6, 0.0], [0.0, -0.42], [-0.6, 0.0]]];
        } else if kind == 1 {
            ll = vec![
                vec![[0.0, 0.7], [0.0, -0.7]],
                vec![[-0.6, 0.35], [0.6, 0.35]],
                vec![[-0.6, 0.35], [-0.6, -0.2]],
                vec![[0.6, 0.35], [0.6, -0.2]],
            ];
        } else {
            ll = vec![linspace(1.0, 7.2, 14).map(|a| [0.09 * a * a.cos(), 0.09 * a * a.sin()]).collect::<Vec<_>>()];
        }
        for ln in ll.iter() {
            det.push(sub(
                Tube::new(&ln.iter().map(|&[x, z]| c + v(x, 0.0, z)).collect::<Vec<_>>(), &vec![g; ln.len()], false),
                0.03,
            ));
        }
    }
    let b = waist + v(0.0, -2.5, 0.0); // buckle: a lidless eye
    det.push(add(Ellipsoid(b, v(1.0, 0.5, 0.75), M3::ID), 0.08));
    det.push(sub(Ellipsoid(b + v(0.0, -0.55, 0.0), v(0.65, 0.3, 0.42), M3::ID), 0.04));
    det.push(add(Sphere(b + v(0.0, -0.28, 0.0), 0.36), 0.02));
    // crossed lapels, collar and shoulder plates
    for sx in [1.0, -1.0] {
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 12) {
            let o = neck + rc * v(0.0, 0.3, -0.7 - 5.4 * t);
            if let Some(p) = f.surface_point(o, rc * v(sx * (0.75 - 0.95 * t), -1.0, 0.25 * (1.0 - t)), 5.0) {
                pts.push(p);
            }
        }
        det.push(add(Tube::new(&cubic_line(&pts, 24), &[0.46; 24], false), 0.1));
        let sh = jt.sh[sx];
        for (k, [dz, r]) in [[0.75, 1.75], [0.0, 1.95]].into_iter().enumerate() {
            // two lapped cloth-of-metal pauldrons
            let rr = rc * rot(0.0, sx * (18.0 + 16.0 * k as f64), 0.0);
            det.push(add(
                Diff(
                    Ellipsoid(sh + rr * v(sx * 0.15, 0.0, dz - 0.35), v(r, r * 1.05, 1.15), rr),
                    Plane(sh + rr * v(0.0, 0.0, dz - 0.45), (rr * v(0.0, 0.0, 1.0)).unit()),
                    0.1,
                ),
                0.06,
            ));
        }
    }
    det.push(add(collar(neck + rc * v(0.0, 0.15, -0.6), rc, cfg.pick(0.85, 1.15)), 0.2));
    det.push(add(Ring(neck + rc * v(0.0, 0.1, -0.1), (rc * v(0.0, -0.25, 1.0)).unit(), 1.45, 0.5), 0.2));
    f.apply_ops(&det);
    // head
    let cc = neck + rh * v(0.0, -0.6, 3.0);
    let pp = |q: V3| cc + rh * (q * hs);
    f.add(Cone(neck - v(0.0, 0.0, 0.8), pp(v(0.0, 0.2, -0.6)), 1.05, 0.9), 0.3);
    let (hd, veins) = head_ops(cfg, pp, rh, hs);
    f.apply_ops(&hd);
    for ln in veins {
        // laid on the measured skull
        let o = pp(v(0.0, 0.5, 1.0));
        let q = ln.iter().filter_map(|&p| f.surface_point(o, p - o, 4.0)).collect::<Vec<_>>();
        f.add(Tube::new(&q, &vec![0.2; q.len()], false), 0.12);
    }
    let head_top = pp(v(0.0, 1.0, 3.8))[2] - hh;
    // raised left hand
    let (wr, el) = (jt.wrist[1.0], jt.elbow[1.0]);
    let fw = (wr - el).unit();
    f.add(Cone(wr - fw * 2.0, wr + fw * 0.2, 0.75, 0.66), 0.15);
    let mut ho = Vec::new();
    claws::hand(cfg, &mut ho, wr, (fw * 0.35 + v(0.12, -0.1, 1.0)).unit(), v(0.1, -1.0, -0.12).unit(), 1.3, 17.0, 9.0, 0.7, 18.0);
    f.apply_ops(&ho);
    // whip hand, handle and lash
    let bk = v(-0.8, -0.5, 0.1);
    let (body, fd) = pose::fist(cfg, grip, ax, bk, s * 1.05);
    let wr = jt.wrist[-1.0];
    let mut whip = vec![add(Cone(wr - (wr - jt.elbow[-1.0]).unit() * 1.8, grip, 0.74, 0.74), 0.2)];
    whip.extend(body);
    whip.extend(fd);
    f.apply_ops(&whip);
    f.add(Cone(grip - ax * 1.9, grip + ax * 2.6, 0.5, 0.5), 0.05);
    f.add(Sphere(grip - ax * 2.1, 0.75), 0.05);
    for t in [1.45, 2.6] {
        f.add(Ring(grip + ax * t, ax.unit(), 0.5, cfg.pick(0.27, 0.36)), 0.05);
    }
    let ll = lash(hh, grip, ax);
    let swell = |t: f64| 0.8 - 0.18 * t + 0.13 * (46.0 * t + 2.5 * (9.0 * t).sin()).sin();
    let r = linspace(0.0, 1.0, ll.len()).map(swell).collect::<Vec<_>>(); // liquid metal: swells and necks
    for i in (0..ll.len() - 1).step_by(6) {
        // short runs keep each window small
        f.add(Tube::new(&ll[i..i + 7], &r[i..i + 7], true), if i == 0 { 0.12 } else { 0.0 });
    }
    f.add(Sphere(ll[ll.len() - 1], 0.85), 0.2);
    let mut rng = Rng::new(seed);
    for u in [0.27, 0.36, 0.46, 0.55, 0.63, 0.7] {
        // drops gathering under it
        let i = (u * (ll.len() as f64 - 1.0)) as usize;
        let b = ll[i] - v(0.0, 0.0, r[i] * 0.6 + rng.uniform(0.7, 1.3));
        f.add(Cone(ll[i], b, 0.5, 0.4), 0.3);
        f.add(Sphere(b, 0.55), 0.15);
    }
    f.add(Ellipsoid(vv(-2.4, -7.2, 0.1), v(3.4, 2.7, 0.55), M3::ID), 0.5); // pool of quicksilver
    // ground
    f.apply_ops(&ground_ops(cfg, hh, seed));
    if cfg.fdm {
        f.map(|_, d| d - 0.1);
    }
    f.floor(hh - 0.6);
    f.map(|p, d| if p[2] < hh + 0.4 { d.max(p[0].hypot(p[1]) - (r_top - 0.15)) } else { d });
    f.within(r_b - 0.05);
    f.fill_voids();
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(largest(base.union(&f.to_solid()?)), &[("head_top", head_top)])
}

//! Gremlin, Small, 25 mm base: the machine-wrecking imp of the aviators sits on the propeller of a crashed aeroplane
//! and saws through the blade between itself and the hub. It wears the pilot's flying helmet, goggles and scarf.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::limbs::{limb, limb_swell, FlatCone};
use crate::kits::membrane::Sheet;
use crate::kits::props::cyl;
use crate::kits::undead::{even, spline, taper};
use crate::noise::{Noise2, Noise3};
use crate::sdf::{add, rod, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const DIAM: f64 = 25.0;
const SEED: u64 = 1943;
/// Middle of the hub, over the base top; the crankshaft runs along y.
const HUB: V3 = v(-4.3, -3.4, 6.4);
/// Where the saw goes through the blade.
const CUT: f64 = -0.5;

/// Middle line and chord angle of the blade the gremlin sits on, at x.
fn blade_at(x: f64) -> (V3, f64) {
    let t = ((x - HUB[0]) / 15.0).clamp(0.0, 1.0);
    // it bends down where it is sawn
    let sag = -0.10 * (x - CUT).max(0.0);
    (v(x, HUB[1], HUB[2] + 0.55 * t * 2.0 + sag), (38.0 - 26.0 * smoothstep(0.1, 0.6, t)).to_radians())
}

/// Wooden propeller: the hub with its bolted plate, one whole blade, one snapped off short.
fn propeller(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let tip = 10.6;
    let thick = cfg.pick(0.68, 0.74);
    let blade = move |p: V3| {
        let (c, a) = blade_at(p[0]);
        let (y, z) = (p[1] - c[1], p[2] - h - c[2]);
        let (s, cs) = a.sin_cos();
        let (u, w) = (y * cs + z * s, z * cs - y * s); // along the chord, across it
        let t = (p[0] - HUB[0]) / (tip - HUB[0]);
        let wide = 1.05 + 0.75 * smoothstep(0.05, 0.5, t);
        let end = (p[0] - (tip - 1.6)).max(0.0) / 1.6;
        let half = wide * (1.0 - end * end).max(0.0).sqrt();
        let th = thick + 0.45 * smoothstep(0.35, 0.05, t) - 0.12 * (u / wide).powi(2);
        // laminations of the wood
        let grain = if cfg_fine(thick) { 0.05 * smoothstep(0.75, 1.0, (w * 7.5).cos()) } else { 0.0 };
        smax(smax(w.abs() - th, u.abs() - half, 0.35) + grain, (p[0] - tip).max(HUB[0] - p[0]), 0.1) * 0.85
    };
    let (lo, hi) = (v(HUB[0] - 0.3, HUB[1] - 2.2, h + HUB[2] - 3.0), v(tip + 0.3, HUB[1] + 2.2, h + HUB[2] + 3.2));
    o.push(add(Func(blade, lo, hi), 0.25));
    // metal sheathing over the outer end
    for x in [8.7, 9.6] {
        let (c, a) = blade_at(x);
        for s in [-1.0, 1.0] {
            for u in [-0.9, 0.0, 0.9] {
                let q = c + v(0.0, u * a.cos() - s * thick * a.sin(), u * a.sin() + s * thick * a.cos()) + UP * h;
                if !cfg.fdm {
                    o.push(add(Sphere(q, 0.2), 0.03));
                }
            }
        }
    }
    // the other blade: a stub that ends in splinters
    let b = |x: f64, y: f64, z: f64| v(HUB[0] - x, HUB[1] + y, h + HUB[2] + z);
    o.push(add(FlatCone::new(b(0.0, 0.0, 0.0), b(3.1, 0.0, -0.1), 1.05, 1.35, 1.9, v(0.0, 0.8, 0.6)).rounded(0.4), 0.25));
    for (i, (u, ln)) in [(-1.05, 1.9), (-0.4, 3.1), (0.25, 2.0), (0.9, 2.8)].into_iter().enumerate() {
        let w = if i % 2 == 0 { 0.2 } else { -0.2 };
        let q = b(2.6, 0.8 * u - 0.6 * w, 0.6 * u + 0.8 * w - 0.1);
        let e = q + v(-ln, 0.15 * u, 0.12 * u + 0.1);
        o.push(add(Cone(q, e, cfg.pick(0.62, 0.7), cfg.pick(0.31, 0.5)), 0.04));
    }
    // hub plate with bolts, the shaft nut
    let k = Local { c: b(0.0, 0.0, 0.0), r: basis(v(0.0, -1.0, 0.0), UP), s: 1.0 };
    o.push(add(cyl(&k, -1.3, 1.25, 1.75, 1.75, 0.2), 0.05));
    o.push(add(cyl(&k, 1.0, 1.6, 1.45, 1.35, 0.15), 0.03));
    for i in 0..6 {
        let a = TAU * f64::from(i) / 6.0 + 0.3;
        o.push(add(Sphere(k.p(v(1.12 * a.cos(), 1.12 * a.sin(), 1.6)), cfg.pick(0.27, 0.36)), 0.02));
    }
    o.push(add(cyl(&k, 1.4, 2.3, 0.62, 0.52, 0.12), 0.03));
}

/// Fine relief only on resin, whose blade is the thinner one.
fn cfg_fine(thick: f64) -> bool {
    thick < 0.7
}

/// Radial engine: seven finned cylinders round the crankcase, rocker boxes, push rods, exhaust ring, broken bearers.
fn engine(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let c = v(HUB[0], 1.6, h + HUB[2]);
    let k = Local { c, r: basis(v(0.0, -1.0, 0.0), UP), s: 1.0 };
    o.push(add(cyl(&k, -1.9, 1.8, 2.75, 2.6, 0.3), 0.0));
    o.push(add(cyl(&k, 1.6, 4.4, 2.2, 1.3, 0.3), 0.1));
    o.push(add(Ring(k.p(UP * 1.85), k.r.0[2], 2.45, cfg.pick(0.3, 0.5)), 0.05));
    let n = 7;
    for i in 0..n {
        let a = PI / 2.0 + TAU * f64::from(i) / f64::from(n) + 0.12;
        let d = k.r * v(a.cos(), a.sin(), 0.0);
        let side = d.cross(k.r.0[2]);
        let front = k.r.0[2];
        let m = Local { c, r: basis(d, front), s: 1.0 };
        o.push(add(cyl(&m, 2.0, 3.0, 1.35, 1.35, 0.1), 0.05));
        // barrel with cooling fins
        let pitch = cfg.pick(0.86, 1.3);
        let (deep, r) = (cfg.pick(0.34, 0.3), 1.42);
        let barrel = cyl(&m, 2.6, 5.7, r, r + 0.12, 0.12);
        let fins = move |p: V3| {
            let z = (p - c).dot(d);
            let ends = smoothstep(2.6, 3.0, z) * smoothstep(5.75, 5.45, z);
            deep * ends * (0.5 + 0.5 * (z * TAU / pitch).cos())
        };
        o.push(add(Displace(barrel, fins, 0.4), 0.03));
        // head: a dome with two rocker boxes, the plug between them
        o.push(add(cyl(&m, 5.5, 6.25, 1.42, 1.1, 0.25), 0.05));
        for s in [-1.0, 1.0] {
            let q = c + d * 6.2 + side * (0.72 * s) + front * 0.25;
            o.push(add(Cuboid(q, v(0.5, 0.95, 0.5), 0.18, m.r), 0.05));
            // push rod tubes down the front
            o.push(add(rod(c + d * 2.3 + side * (0.42 * s) + front * 1.75, q + front * 0.75, cfg.pick(0.31, 0.5)), 0.06));
        }
        // exhaust pipe to the collector behind
        let back = -front;
        let pipe = spline(&[c + d * 5.7 + back * 1.1, c + d * 5.6 + back * 2.0, c + d * 4.6 + back * 2.5], 5);
        o.push(add(even(&pipe, cfg.pick(0.5, 0.55)), 0.08));
    }
    o.push(add(Ring(c - k.r.0[2] * 2.5, k.r.0[2], 4.5, 0.62), 0.1));
    // back plate, magneto, bearers that broke off the fuselage
    o.push(add(cyl(&k, -2.7, -1.7, 2.2, 2.5, 0.25), 0.05));
    o.push(add(Cuboid(k.p(v(0.0, 0.5, -3.1)), v(1.0, 0.7, 0.8), 0.25, k.r), 0.08));
    o.push(add(cyl(&Local { c: k.p(v(0.0, -1.0, -2.6)), r: k.r, s: 1.0 }, -1.1, 0.2, 0.62, 0.62, 0.15), 0.06));
    for (x, z, ln) in [(-1.7, 1.7, 2.6), (1.7, 1.7, 1.7), (1.8, -1.6, 2.4), (-1.8, -1.6, 1.8)] {
        let q = k.p(v(x, z, -2.0));
        o.push(add(rod(q, q + v(-0.18 * x, ln, 0.18 * z), cfg.pick(0.42, 0.52)), 0.08));
    }
}

/// Fist closed round a rod through `c` along `axis`, the wrist on the side `back`; three clawed fingers and a thumb.
fn fist(o: &mut Vec<Op>, c: V3, axis: V3, back: V3, rod_r: f64, cfg: &Cfg) {
    let w = axis.unit();
    let b = back.perp(w);
    let s = w.cross(b);
    let rf = cfg.pick(0.37, 0.5);
    let r = rod_r + 0.8 * rf;
    let gap = cfg.pick(0.78, 0.92);
    o.push(add(Ellipsoid(c + b * (r + 0.1), v(0.6, 1.2, 0.95), M3([b, w, s])), 0.08));
    for i in [-1.0, 0.0, 1.0] {
        let q = c + w * (i * gap);
        let on = |t: f64, r: f64| q + (b * t.cos() + s * t.sin()) * r;
        let arc: Vec<V3> = linspace(0.5, 3.3, 6).map(|t| on(t, 1.1 * r)).collect();
        o.push(add(taper(&arc, rf * 1.1, rf * 0.9), 0.04));
        o.push(add(Sphere(on(0.85, r + 0.16), rf * 1.18), 0.05));
        if !cfg.fdm {
            o.push(add(Cone(on(3.3, 1.12 * r), on(4.0, 1.1 * r), rf * 0.85, 0.2), 0.03));
        }
    }
    let arc: Vec<V3> = linspace(0.2, -2.3, 6).map(|t| c + w * (1.1 * gap) + (b * t.cos() + s * t.sin()) * (r + 0.05)).collect();
    o.push(add(taper(&arc, rf * 1.25, rf), 0.06));
}

/// Long foot with three splayed, clawed toes. `sole`: the way down.
fn foot(o: &mut Vec<Op>, ankle: V3, fwd: V3, sole: V3, curl: f64, cfg: &Cfg) {
    let m = basis(fwd, -sole);
    let [x, up, f] = m.0;
    let ball = ankle + f * 1.25 - up * 0.45;
    o.push(add(Sphere(ankle - f * 0.35 - up * 0.35, 0.62), 0.2)); // heel
    o.push(add(Tube::new(&[ankle - up * 0.1, ball], &[0.62, 0.72], true), 0.2));
    let r = cfg.pick(0.38, 0.5);
    for i in [-1.0, 0.0, 1.0] {
        let a = ball + x * (0.5 * i);
        let d = (f + x * (0.42 * i)).unit();
        let b = a + d * 0.95 + up * 0.14;
        let e = b + (d - up * curl).unit() * 0.7;
        o.push(add(Tube::new(&[a, b, e], &[r * 1.2, r * 1.08, r], true), 0.08));
        o.push(add(Cone(e, e + (d - up * (curl + 0.5)).unit() * 0.6, r * 0.9, cfg.pick(0.18, 0.5)), 0.03));
    }
}

/// Size of the head.
const K: f64 = 1.3;

/// One bat ear: skin with a scalloped edge between four ribs, hollow to the front.
fn ear(o: &mut Vec<Op>, l: &Local, s: f64, droop: f64, cfg: &Cfg) {
    let out = if s > 0.0 { 0.76 } else { 1.0 };
    // the left one is swept back, to stay over the base
    let p = |x: f64, y: f64, z: f64| {
        let far = (x - 1.8).max(0.0);
        l.p(v(s * (x - far * (1.0 - out)), y + far * 2.6 * (1.0 - out), z + droop * far))
    };
    let root = [p(1.45, 0.25, 1.3), p(1.65, 0.3, 0.85), p(1.7, 0.3, 0.35), p(1.6, 0.25, -0.15)];
    let tips = [p(5.5, 1.0, 3.5), p(5.15, 0.75, 1.75), p(4.2, 0.55, 0.45), p(2.9, 0.4, -0.55)];
    let bow = [0.55, 0.35, 0.1, -0.15];
    let ribs: Vec<Vec<V3>> = (0..4).map(|i| spline(&[root[i], root[i].lerp(tips[i], 0.5) + l.r * v(0.0, 0.75, bow[i]), tips[i]], 7)).collect();
    for (i, w) in ribs.windows(2).enumerate() {
        o.push(add(Sheet::new(&w[0], &w[1], [0.17, 0.2, 0.2][i], l.r * v(0.0, 0.3, 0.0), cfg.pick(0.36, 0.54)), 0.08));
    }
    for (i, q) in ribs.iter().enumerate() {
        let r = if i == 0 { 0.56 } else { 0.42 };
        o.push(add(taper(q, cfg.pick(r, r.max(0.55)), cfg.pick(0.33, 0.52)), 0.1));
    }
    // the inner lobe in front of the opening
    o.push(add(limb(&[p(1.55, -0.2, 0.1), p(2.0, -0.35, 0.6), p(2.35, -0.2, 1.05)], &[0.5, 0.42, cfg.pick(0.3, 0.5)], 5), 0.12));
}

/// Head: flying helmet, goggles on the brow, wide eyes, hooked nose, a grin full of teeth. -y of the frame is the front.
fn head(late: &mut Vec<Op>, o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| l.p(v(x, y, z));
    let e = |x: f64, y: f64, z: f64, q: V3| l.ball(v(x, y, z), q);
    o.push(add(e(0.0, 0.35, 0.55, v(2.0, 2.05, 1.75)), 0.3)); // skull
    o.push(add(e(0.0, -0.95, -0.8, v(1.95, 1.3, 1.0)), 0.45)); // muzzle, as wide as the grin
    o.push(add(e(0.0, -1.0, -1.75, v(1.3, 1.05, 0.7)), 0.4)); // jaw
    o.push(add(e(0.0, -1.85, -2.3, v(0.5, 0.45, 0.42)), 0.3)); // pointed chin
    for s in [-1.0, 1.0] {
        o.push(add(e(s * 1.55, -0.95, -0.25, v(0.62, 0.7, 0.6)), 0.25)); // cheeks pushed up by the grin
    }
    // the grin: a crescent, cut deep, with two rows of teeth
    let on = |t: f64, z: f64, y: f64| p(1.85 * t, -2.28 + 1.0 * t * t + y, -1.4 + 0.95 * t * t + z);
    let line: Vec<V3> = linspace(-1.0, 1.0, 15).map(|t| on(t, 0.0, 0.0)).collect();
    let gape: Vec<f64> = linspace(-1.0, 1.0, 15).map(|t: f64| K * (0.13 + cfg.pick(0.45, 0.38) * (1.0 - t * t).sqrt())).collect();
    late.push(sub(Tube::new(&line, &gape, true), 0.05));
    if !cfg.fdm {
        for up in [-1.0, 1.0] {
            for i in 0..6 {
                let t = (f64::from(i) - 2.5) / 3.45 + if up < 0.0 { 0.04 } else { 0.0 };
                let gap = 0.48 * (1.0 - t * t).sqrt();
                let q = on(t, up * (gap + 0.1), 0.2);
                late.push(add(Cone(q, on(t, up * 0.03, 0.08), 0.36, 0.16), 0.02));
            }
        }
    } else {
        for t in [-0.5, 0.0, 0.5] {
            let q = on(t, 0.5, 0.25);
            late.push(add(Cone(q, on(t, -0.1, 0.2), 0.52, 0.5), 0.03));
        }
    }
    // lips and the creases from nose to cheek
    for s in [-1.0, 1.0] {
        let fold = spline(&[p(s * 0.6, -2.15, -0.3), p(s * 1.5, -1.75, -0.35), p(s * 2.12, -0.95, 0.1)], 6);
        late.push(add(taper(&fold, cfg.pick(0.24, 0.48), cfg.pick(0.2, 0.46)), cfg.pick(0.12, 0.2)));
    }
    // hooked nose with nostrils
    let nose = spline(&[p(0.0, -1.55, 0.6), p(0.0, -2.35, 0.3), p(0.0, -3.0, 0.0), p(0.0, -3.4, -0.5)], 6);
    late.push(add(taper(&nose, 0.5, cfg.pick(0.32, 0.5)), 0.18));
    for s in [-1.0, 1.0] {
        late.push(add(e(s * 0.42, -2.2, -0.12, v(0.33, 0.45, 0.3)), 0.12));
        // eyes: big and wild, one brow up
        let up = if s < 0.0 { 0.1 } else { 0.0 };
        let c = p(s * 0.92, -1.4, 0.72 + up);
        late.push(sub(Sphere(c + l.r * v(0.0, -0.25, 0.0), 1.0), 0.12));
        late.push(add(Sphere(c, 0.94), 0.02));
        late.push(sub(Sphere(c + l.r * v(-0.12, -1.0, -0.1), cfg.pick(0.3, 0.34)), 0.03));
        let lid = |z: f64, bend: f64, r: f64| even(&linspace(-1.15, 1.15, 9).map(|t: f64| c + l.r * (v(t.sin(), -t.cos(), z + bend * t * t).unit() * 0.98)).collect::<Vec<_>>(), r);
        late.push(add(lid(0.62 + up, -0.32, cfg.pick(0.21, 0.43)), cfg.pick(0.06, 0.15)));
        late.push(add(lid(-0.62, 0.3, cfg.pick(0.17, 0.4)), cfg.pick(0.08, 0.15)));
    }
    // flying helmet: a leather cap down to the nape, rolled edge, seam over the crown
    let lc = *l;
    let cap = Ellipsoid(p(0.0, 0.45, 0.65), v(2.22, 2.2, 1.9) * K, l.r);
    let edge = move |p: V3| {
        let q = lc.r.inv(p - lc.c) / lc.s;
        (1.3 - q[2] - 0.75 * (q[1] + 0.2).max(0.0)).max(-q[1] - 1.65)
    };
    let seam = cfg.pick(0.07, 0.0);
    let (lo, hi) = (p(0.0, 0.45, 0.65) - V3::splat(3.0), p(0.0, 0.45, 0.65) + V3::splat(3.0));
    let shell = move |p: V3| {
        use crate::sdf::Prim;
        let q = lc.r.inv(p - lc.c) / lc.s;
        let stitched = seam * smoothstep(0.12, 0.04, (q[0].abs() - 0.42).abs()) * smoothstep(-0.8, -0.4, q[1]);
        smax(cap.at(p) + stitched, edge(p), 0.12)
    };
    late.push(add(Func(shell, lo, hi), 0.12));
    // goggles pushed up on the cap, strap round the back
    let strap: Vec<V3> = linspace(0.0, TAU, 33).map(|t| p(2.24 * t.sin(), 0.42 - 2.2 * t.cos(), 1.35 + 0.55 * t.cos())).collect();
    late.push(add(even(&strap, cfg.pick(0.3, 0.42)), 0.04));
    let look = l.r * v(0.0, -1.0, 0.85).unit();
    for s in [-1.0, 1.0] {
        let k = Local { c: p(s * 0.95, -1.2, 2.3), r: basis((look + l.r * v(s * 0.22, 0.0, 0.0)).unit(), UP), s: 1.0 };
        late.push(add(cyl(&k, -0.6, 0.45, 1.08, 1.05, 0.15), 0.06));
        late.push(sub(cyl(&k, cfg.pick(0.18, 0.3), 1.2, cfg.pick(0.5, 0.55), cfg.pick(0.5, 0.55), 0.05), 0.1));
    }
    late.push(add(rod(p(-0.3, -1.6, 2.42), p(0.3, -1.6, 2.42), cfg.pick(0.32, 0.5)), 0.08));
    ear(late, l, -1.0, 0.0, cfg);
    ear(late, l, 1.0, -0.12, cfg);
}

/// The saw: `grip` is the middle of its handle, the blade runs along `d` with its teeth to `down`.
fn saw(o: &mut Vec<Op>, grip: V3, d: V3, down: V3, long: f64, cfg: &Cfg) {
    let m = basis(d, down); // columns: across the plate, to the teeth, along
    let [_, dn, f] = m.0;
    let half = cfg.pick(0.37, 0.54);
    let step = cfg.pick(0.72, 1.1);
    let heel = grip + f * 1.0 - dn * 0.35;
    let plate = move |p: V3| {
        let q = m.inv(p - heel);
        let (x, y, z) = (q[0].abs(), q[1], q[2]);
        let t = (z / long).clamp(0.0, 1.0);
        let teeth = 0.34 * ((z / step).fract().abs() - 0.5).abs() * 2.0;
        let depth = 1.5 - teeth;
        let back = -0.75 + 0.95 * t;
        smax(x - half, (y - depth).max(back - y).max(z - long).max(-z), 0.08) * 0.85
    };
    let e = V3::splat(2.0);
    o.push(add(Func(plate, heel.min(heel + f * long) - e, heel.max(heel + f * long) + e), 0.02));
    // wooden handle: a closed bow, thicker where the hand holds it
    let q = |y: f64, z: f64| grip + dn * y + f * z;
    let bow = [q(-1.35, 0.1), q(-1.45, 0.9), q(-0.7, 1.5), q(0.5, 1.5), q(1.3, 0.8), q(1.3, 0.05), q(0.0, -0.15), q(-1.35, 0.1)];
    o.push(add(even(&spline(&bow, 4), cfg.pick(0.45, 0.52)), 0.04));
    o.push(add(Cone(q(-1.5, 0.1), q(-1.75, -0.45), 0.45, cfg.pick(0.32, 0.5)), 0.05));
}

/// The gremlin on the blade. Returns its parts, the parts that go on last, and the middle of the head.
fn gremlin(cfg: &Cfg, h: f64, stand: V3) -> (Vec<Op>, Vec<Op>, V3) {
    let a = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let (mut o, mut late) = (Vec::new(), Vec::new());
    let nz = Arc::new(Noise3::new(0.75, SEED));
    let rough = cfg.pick(0.1, 0.06);
    let skin = |q: Ellipsoid, k: f64| {
        let nz = nz.clone();
        add(Displace(q, move |p| rough * nz.at(p), 0.12), k)
    };
    let lean = rot(8.0, -10.0, -8.0);
    let hip = a(6.1, -3.0, 8.35);
    let b = |x: f64, y: f64, z: f64| hip + lean * v(x, y, z);
    o.push(skin(Ellipsoid(b(0.0, 0.1, 0.0), v(1.95, 1.65, 1.35), lean), 0.1));
    o.push(skin(Ellipsoid(b(0.0, -0.45, 1.35), v(1.95, 1.85, 1.75), lean), 0.5)); // pot belly
    o.push(skin(Ellipsoid(b(0.0, 0.15, 3.0), v(1.75, 1.4, 1.5), lean), 0.6)); // narrow chest
    late.push(sub(Sphere(b(0.0, -2.35, 1.3), 0.26), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(b(s * 0.75, -1.0, 3.15), v(0.75, 0.42, 0.5), lean * rot(0.0, s * 12.0, 0.0)), 0.25));
        if !cfg.fdm {
            for (i, z) in [2.55, 2.05].into_iter().enumerate() {
                let w = 1.62 + 0.1 * i as f64;
                let rib: Vec<V3> = linspace(0.55, 1.5, 6).map(|t: f64| b(s * w * t.sin(), 0.1 - 1.45 * t.cos(), z - 0.25 * t.cos())).collect();
                o.push(add(even(&rib, 0.2), 0.12));
            }
        }
        // shoulder blades
        o.push(add(Ellipsoid(b(s * 0.95, 1.15, 3.3), v(0.55, 0.4, 0.85), lean * rot(0.0, s * -14.0, 0.0)), 0.25));
    }
    for i in 0..6 {
        let z = 0.6 + 0.62 * f64::from(i);
        o.push(add(Sphere(b(0.0, 1.62 - 0.05 * (z - 1.5).powi(2), z), cfg.pick(0.3, 0.36)), 0.12)); // backbone
    }
    // tool belt with a buckle, a pouch and a spanner stuck in it
    let loop_: Vec<V3> = linspace(0.0, TAU, 29).map(|t| b(2.1 * t.sin(), -0.1 - 1.92 * t.cos(), 0.42 - 0.12 * t.cos())).collect();
    late.push(add(even(&loop_, cfg.pick(0.34, 0.45)), 0.04));
    late.push(add(Cuboid(b(0.0, -2.12, 0.32), v(0.52, 0.3, 0.48), 0.12, lean), 0.03));
    late.push(add(Cuboid(b(2.15, 0.35, 0.05), v(0.5, 0.8, 0.8), 0.2, lean), 0.06));
    late.push(add(Cuboid(b(2.2, 0.35, 0.55), v(0.6, 0.9, 0.35), 0.2, lean), 0.04));

    // legs: over the front edge of the blade; the right one swings free, the left foot stands on the toolbox
    let knees = [a(4.3, -6.6, 8.1), a(8.0, -6.3, 8.0)];
    let ankles = [a(3.7, -7.5, 4.3), stand + UP * 0.85];
    for (i, s) in [-1.0, 1.0].into_iter().enumerate() {
        let (r, k, an) = (b(s * 1.0, -0.3, -0.1), knees[i], ankles[i]);
        o.push(add(limb(&[r, r.lerp(k, 0.5) + UP * 0.25, k], &[1.12, 0.98, 0.72], 6), 0.3));
        o.push(add(limb(&[k, k.lerp(an, 0.35) + v(0.0, 0.3, 0.0), an], &[0.74, 0.76, 0.52], 6), 0.12));
        o.push(add(Sphere(k + v(0.0, -0.2, 0.1), 0.8), 0.15)); // knobbly knee
        let (fwd, sole) = if i == 0 { (v(-0.35, -0.8, 0.35), v(-0.1, -0.35, -1.0)) } else { (v(0.12, -1.0, 0.0), -UP) };
        foot(&mut o, an, fwd.unit(), sole.unit(), if i == 0 { 0.35 } else { 0.25 }, cfg);
    }

    // right arm on the saw
    let cut = { let (c, _) = blade_at(CUT); c + UP * h };
    let d = v(-0.62, 0.62, -0.48).unit();
    let grip = cut + UP * 0.75 - d * 6.3;
    let down = (-UP).perp(d);
    // the kerf, a groove in the upper face: the blade itself stays whole and carries the figure
    late.push(sub(Cuboid(cut + UP * 1.3, v(cfg.pick(0.72, 0.85), 0.95, 2.6), 0.1, basis(d, down)), 0.05));
    saw(&mut late, grip, d, down, 8.6, cfg);
    let sh = b(-1.65, 0.0, 3.55);
    let back = v(0.55, -0.1, 0.55).unit();
    let hold = -(down.perp(d));
    let wr = grip + (back.perp(hold)) * 1.25;
    let el = sh.lerp(wr, 0.5) + v(-1.3, -0.2, 0.3);
    o.push(add(Sphere(sh, 0.92), 0.35));
    o.push(add(limb_swell(&[sh, sh.lerp(el, 0.5) + UP * 0.05, el], &[0.88, 0.76, 0.62], 6, &[(0.45, 0.12)]), 0.25));
    o.push(add(limb_swell(&[el, el.lerp(wr, 0.4), wr], &[0.64, 0.68, 0.48], 6, &[(0.3, 0.08)]), 0.1));
    fist(&mut late, grip, hold, wr - grip, 0.42, cfg);

    // left arm: holds on to the outer end of the blade
    let (c, _) = blade_at(9.35);
    let hand = c + UP * (h + 0.35) + v(0.0, 0.1, 0.0);
    let sh = b(1.65, 0.1, 3.5);
    let (el, wr) = (a(9.75, -1.6, 10.6), hand + v(0.15, 0.35, 1.15));
    o.push(add(Sphere(sh, 0.92), 0.35));
    o.push(add(limb_swell(&[sh, sh.lerp(el, 0.5) + UP * 0.1, el], &[0.88, 0.76, 0.62], 6, &[(0.45, 0.12)]), 0.25));
    o.push(add(limb_swell(&[el, el.lerp(wr, 0.4), wr], &[0.64, 0.68, 0.48], 6, &[(0.3, 0.08)]), 0.1));
    late.push(add(Ellipsoid(hand + UP * 0.5, v(0.95, 0.85, 0.5), M3::ID), 0.12));
    let r = cfg.pick(0.38, 0.5);
    for i in [-1.0, 0.0, 1.0] {
        let q = hand + v(0.62 * i, -0.4, 0.5);
        late.push(add(Tube::new(&[q, q + v(0.12 * i, -0.95, 0.05), q + v(0.18 * i, -1.5, -0.85), q + v(0.18 * i, -1.35, -1.65)], &[r * 1.15, r * 1.12, r, r * 0.85], true), 0.05));
    }

    // tail: down behind the blade, then a loop up in the air with a spade at the end
    let tail = spline(&[b(0.1, 1.2, -0.3), a(6.6, 0.4, 6.4), a(7.6, 2.8, 5.0), a(9.4, 3.9, 6.6), a(9.3, 3.6, 9.4), a(7.4, 3.3, 10.4), a(6.6, 3.2, 9.0)], 8);
    o.push(add(taper(&tail, 0.8, cfg.pick(0.45, 0.52)), 0.3));
    let n = tail.len();
    let (t1, td) = (tail[n - 1], (tail[n - 1] - tail[n - 3]).unit());
    let side = td.cross(v(0.0, 1.0, 0.0)).unit();
    o.push(add(FlatCone::new(t1 + td * 0.2, t1 + td * 1.9, 1.0, cfg.pick(0.28, 0.5), cfg.pick(0.8, 1.05), side).rounded(0.3), 0.08));

    // scarf: wound round the neck, both ends blown back
    let neck = b(0.0, -0.1, 4.35);
    o.push(add(Cone(b(0.0, 0.2, 3.6), b(0.0, -0.6, 5.4), 0.95, 0.85), 0.3));
    for (z, w, tilt) in [(-0.15, 1.45, 8.0), (0.42, 1.28, -7.0)] {
        let m = lean * rot(tilt, tilt, 0.0);
        let q: Vec<V3> = linspace(0.0, TAU, 25).map(|t| neck + m * v(w * t.sin(), -w * t.cos(), z + 0.1 * (3.0 * t).sin())).collect();
        late.push(add(even(&q, cfg.pick(0.44, 0.52)), 0.08));
    }
    late.push(add(Sphere(b(0.9, 1.15, 4.3), 0.7), 0.1));
    for (dx, dz, ln) in [(0.5, 0.35, 5.2), (1.9, -0.9, 4.2)] {
        let q = b(0.9, 1.3, 4.3);
        let at = |t: f64, w: f64| q + v(dx * t + 0.35 * w, ln * t, dz * t + 0.55 * (t * 5.5).sin() * t + w * 0.85);
        let edge = |w: f64| linspace(0.0, 1.0, 12).map(|t| at(t, w * (0.35 + 0.5 * t))).collect::<Vec<_>>();
        late.push(add(Sheet::new(&edge(-1.0), &edge(1.0), 0.0, v(0.3, 0.0, 0.0), cfg.pick(0.42, 0.54)), 0.08));
        if !cfg.fdm {
            for i in 0..4 {
                let w = (-1.0 + 2.0 * f64::from(i) / 3.0) * 0.8;
                let e = at(1.0, w);
                late.push(add(Cone(e, e + v(0.05, 0.75, -0.12), 0.38, 0.31), 0.05)); // fringe
            }
        }
    }

    let l = Local { c: b(-0.35, -1.0, 6.75), r: rot(0.0, 0.0, -12.0) * rot(-9.0, 0.0, 0.0) * rot(0.0, 9.0, 0.0), s: K };
    head(&mut late, &mut o, &l, cfg);
    (o, late, l.c)
}

/// Hexagonal nut lying on the ground.
fn nut(o: &mut Vec<Op>, c: V3, r: f64, t: f64, turn: f64, cfg: &Cfg) {
    let at = move |p: V3| {
        let q = p - c;
        let a = q[1].atan2(q[0]) - turn;
        let hex = q[0].hypot(q[1]) * ((a / (PI / 3.0)).fract().rem_euclid(1.0) * (PI / 3.0) - PI / 6.0).cos() - r;
        smax(hex, q[2].abs() - t, 0.08)
    };
    let e = V3::splat(1.3 * r + t);
    o.push(add(Func(at, c - e, c + e), 0.02));
    o.push(sub(rod(c, c + UP * 2.0, cfg.pick(0.34, 0.27) * r), 0.03));
}

/// Open-ended spanner lying along `d`.
fn spanner(o: &mut Vec<Op>, c: V3, d: V3, ln: f64, cfg: &Cfg) {
    let m = basis(UP, d);
    let half = cfg.pick(0.4, 0.55);
    o.push(add(Cuboid(c, v(0.45, ln, half), 0.15, m), 0.03));
    for s in [-1.0, 1.0] {
        let e = c + m.0[1] * (s * ln);
        o.push(add(cyl(&Local { c: e, r: m, s: 1.0 }, -half, half, cfg.pick(1.15, 1.4), cfg.pick(1.15, 1.4), 0.12), 0.05));
        o.push(sub(Cuboid(e + m.0[1] * (s * cfg.pick(1.0, 1.6)), v(cfg.pick(0.4, 0.34), 0.75, 1.5), 0.05, m * rot(0.0, 0.0, 12.0)), 0.03));
    }
}

/// The crash site: earth thrown up round the engine, toolbox, wheel, nuts and bolts, sawdust. Returns where the foot stands.
fn ground(o: &mut Vec<Op>, cfg: &Cfg, h: f64, r_top: f64) -> V3 {
    let a = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let (n1, n2) = (Noise2::new(2.2, SEED + 1), Noise2::new(0.8, SEED + 2));
    let level = move |x: f64, y: f64| {
        let r = ((x + 4.3) / 1.15).hypot((y - 1.4) / 0.85);
        let berm = 1.5 * (-((r - 4.6) / 1.5).powi(2)).exp() * (1.0 + 0.5 * n1.at(x, y)); // thrown up by the engine
        let heap = 0.75 * smoothstep(1.9, 0.2, (x - 0.3).hypot(y + 4.3)); // sawdust under the cut
        berm + heap + 0.16 * n2.at(x, y) + 0.12 * n1.at(y, x)
    };
    let soil = move |p: V3| {
        let r = p[0].hypot(p[1]);
        let edge = smoothstep(r_top - 0.3, r_top - 2.0, r);
        smax((p[2] - h - level(p[0], p[1]) * edge + 0.3 * (1.0 - edge)) * 0.7, r - r_top + 0.2, 0.2)
    };
    o.push(add(Func(soil, v(-r_top, -r_top, h - 0.6), v(r_top, r_top, h + 3.4)), 0.15));
    let nz = Arc::new(Noise3::new(0.9, SEED + 3));
    for (x, y, r) in [(-8.6, -3.6, 0.9), (-7.3, -5.2, 0.6), (-1.6, 7.0, 0.9), (-7.2, 7.0, 0.8), (1.6, 5.9, 0.6), (-2.0, -7.9, 0.55)] {
        let nz = nz.clone();
        o.push(add(Displace(Ellipsoid(a(x, y, 0.45), v(r, 0.85 * r, 0.75 * r), rot(0.0, 10.0, 50.0 * x)), move |p| 0.28 * nz.at(p), 0.3), 0.1));
    }
    // toolbox with its lid thrown back, under the left foot
    let m = rot(0.0, 0.0, 14.0);
    let c = a(7.45, -4.1, 1.45);
    let q = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    o.push(add(Cuboid(c, v(1.7, 2.2, 1.6), 0.2, m), 0.05));
    for z in [-0.9, 0.75] {
        for s in [-1.0, 1.0] {
            o.push(add(Cuboid(q(0.0, s * 1.4, z), v(1.82, 0.42, 0.42), 0.12, m), 0.04)); // straps
        }
    }
    o.push(add(Cuboid(q(0.0, 0.0, 1.55), v(cfg.pick(1.9, 1.72), cfg.pick(2.4, 2.22), cfg.pick(0.3, 0.48)), 0.15, m), 0.04));
    o.push(add(Ring(q(0.0, -2.35, 0.1), m * v(0.0, 1.0, 0.0), 0.7, cfg.pick(0.32, 0.5)), 0.05)); // handle
    // landing wheel, leaning on a clod behind
    let w = rot(0.0, 0.0, 22.0) * rot(58.0, 0.0, 0.0);
    let c = a(4.8, 7.9, 2.6);
    let k = Local { c, r: w, s: 1.0 };
    o.push(add(Ring(c, w.0[2], 2.35, 0.78), 0.05));
    o.push(add(Ring(c, w.0[2], 1.72, cfg.pick(0.3, 0.5)), 0.05));
    o.push(add(cyl(&k, -0.75, 0.75, 0.7, 0.6, 0.15), 0.05));
    for i in 0..cfg.choose(8, 5) {
        let t = TAU * f64::from(i) / f64::from(cfg.choose(8, 5));
        o.push(add(rod(k.p(v(0.5 * t.cos(), 0.5 * t.sin(), 0.0)), k.p(v(1.8 * t.cos(), 1.8 * t.sin(), 0.0)), cfg.pick(0.32, 0.5)), 0.05));
    }
    o.push(add(Ellipsoid(a(4.6, 8.0, 0.3), v(2.4, 1.6, 0.9), M3::ID), 0.3));
    // loot: a spanner, nuts, bolts
    spanner(o, a(-3.2, -8.7, 0.5), v(1.0, 0.22, 0.0), 2.2, cfg);
    for (x, y, t) in [(1.2, -9.3, 0.3), (-6.6, -7.4, 0.7), (3.0, -5.6, 0.1), (10.2, 1.2, 0.5), (2.6, 9.6, 0.2)] {
        nut(o, a(x, y, 0.45), cfg.pick(0.95, 1.25), cfg.pick(0.45, 0.55), t, cfg);
    }
    for (x, y, t) in [(3.6, -9.6, 0.7), (-9.6, 4.8, 1.3), (9.3, 3.7, 2.2)] {
        let d = v(f64::cos(t), f64::sin(t), 0.0);
        let c = a(x, y, 0.45);
        o.push(add(rod(c, c + d * 1.6, cfg.pick(0.35, 0.5)), 0.04));
        o.push(add(cyl(&Local { c, r: basis(d, UP), s: 1.0 }, -0.6, 0.05, 0.7, 0.7, 0.12), 0.02));
    }
    a(cfg.pick(7.4, 7.3), cfg.pick(-5.0, -4.85), 3.28)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut o = Vec::new();
    let stand = ground(&mut o, cfg, h, r_top);
    engine(&mut o, h, cfg);
    propeller(&mut o, h, cfg);
    let (body, late, head) = gremlin(cfg, h, stand);
    o.extend(body);
    o.extend(late);

    let mut f = Field::from_ops(&o, cfg.vox(0.117), 0.6);
    f.map(|p, d| {
        let low = if p[2] < h + 0.45 { p[0].hypot(p[1]) - (r_top - 0.2) } else { f64::NEG_INFINITY };
        d.max(h - 0.6 - p[2]).max(low)
    });
    f.fill_voids();
    let crown = f.surface_point(head, UP, 6.0).map_or(0.0, |p| p[2] - h);
    let solid = textured_base(DIAM, Style::Earth, SEED, cfg)?.union(&f.to_solid()?);
    let mut parts = solid.decompose();
    if parts.len() > 1 {
        parts.iter().for_each(|p| eprintln!("piece {:.2} mm3", p.volume()));
        parts.retain(|p| p.volume() > 1.0);
    }
    Ok(Built { pieces: vec![("", Manifold::batch_union(&parts))], info: vec![("height", crown)] })
}

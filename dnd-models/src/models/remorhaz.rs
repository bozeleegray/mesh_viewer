//! Remorhaz (#1155), Huge in the SRD, on the 50 mm Large base like the other Huge figures: the full-grown ice
//! burrower, coiled on melting ice and rearing over a frost giant's lost arms with its frill spread.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::arthro::{jointed, segment, spike, Skin, Station, Sweep};
use crate::kits::monster::num::{nearest, one_piece};
use crate::kits::monster::{undead, young_dragon};
use crate::kits::place::frame;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;

/// Displace the skin near sweep sw: overlapping back plates, belly folds and heat cracks.
fn relief(cfg: &Cfg, f: &mut Field, sw: &Sweep, joints: &[f64], seed: u64) {
    let fdm = cfg.fdm;
    let skin = sw.skin();
    let (n1, n2) = (Noise3::new(2.4, seed), Noise3::new(0.7, seed + 1));
    f.map(|p, d| {
        if d.abs() >= 1.6 {
            return d;
        }
        let Skin { s, a, r, .. } = skin(p);
        let j = segment(joints, s);
        let ln = joints[j + 1] - joints[j];
        let u = ((s - joints[j]) / ln).clamp(0.0, 1.0);
        let amp = (r / 5.0).clamp(0.4, 1.0);
        let v1 = n1.at(p);
        let back = 1.0 / (1.0 + ((a.abs() - 1.7) / 0.07).exp());
        let plate = (0.15 + 0.75 * (u / 0.8).clamp(0.0, 1.0).powf(1.2)) * ((1.0 - u) / 0.13).clamp(0.0, 1.0).powf(0.6);
        let belly = 0.42 * (2.0 * PI * u).sin().abs().powf(0.6) - 0.2;
        let mut disp = back * plate * (if fdm { 0.85 } else { 1.0 }) + (1.0 - back) * belly;
        disp += 0.1 * v1 + (if fdm { 0.03 } else { 0.06 }) * n2.at(p);
        if !fdm {
            // branching heat cracks across the plates, and a raised border before the lip
            let crack = (-((a * 5.5 + 2.6 * v1 + j as f64 * 1.3).sin() / 0.16).powi(2)).exp();
            disp -= 0.16 * back * crack * (u * 4.0).clamp(0.0, 1.0) * ((0.74 - u) / 0.08).clamp(0.0, 1.0);
            disp -= 0.14 * back * (-((u - 0.77) * ln / 0.16).powi(2)).exp();
        }
        d - amp * disp
    });
}

/// Flat swept-back blade rising from p along `up`, leaning along `back`: a curved triangle of length L (root
/// length w), thickest at the root and along its middle, with both edges bevelled.
fn blade(cfg: &Cfg, p0: V3, up: V3, back: V3, l: f64, w: f64, th: f64) -> impl Prim {
    let back = (back - up * back.dot(up)).unit();
    let up = up.unit();
    let side = up.cross(back);
    let (lo_t, lo_w) = (cfg.pick(0.42, 0.66), cfg.pick(0.6, 1.05)); // the tip leans, so its width is cut across
    let bevel = cfg.pick(0.6, 0.2);
    let func = move |p: V3| {
        let p = p - p0;
        let (x, y, z) = (p.dot(side), p.dot(back), p.dot(up));
        let t = (z / l).clamp(0.0, 1.0);
        let half = (0.5 * w * (1.0 - t).powf(0.8)).max(lo_w);
        let e = (y - 0.75 * l * t.powf(1.7)).abs() - half;
        let thick = (th * (1.0 - 0.6 * t)).max(lo_t);
        smax(smax(x.abs() - thick, (e + bevel * x.abs()) * 0.75, 0.25), (z - l).max(-1.5 - z), 0.2) * 0.9
    };
    Func(func, p0 - V3::splat(l + w), p0 + V3::splat(l + w))
}

/// The fan of skin and spines on both sides of the neck at C. a: facing, S: side, U: crown.
fn frill(cfg: &Cfg, ops: &mut Vec<Op>, cc: V3, a: V3, s: V3, u: V3) {
    let th = cfg.pick(0.48, 0.62);
    let ribs = [-34.0, -8.0, 18.0, 44.0, 70.0].iter().map(|&a| f64::to_radians(a)).collect::<Vec<_>>();
    let lens = vec![8.8, 11.2, 12.8, 12.6, 10.6];
    let back = |q: f64| 0.16 * q + 0.03 * q * q;
    for sg in [-1.0, 1.0] {
        let skin = {
            let lens = lens.clone();
            let ribs = ribs.clone();
            move |p: V3| {
                let (dx, dy, dz) = (p[0] - cc[0], p[1] - cc[1], p[2] - cc[2]);
                let t = dx * a[0] + dy * a[1] + dz * a[2];
                let x = sg * (dx * s[0] + dy * s[1] + dz * s[2]);
                let y = dx * u[0] + dy * u[1] + dz * u[2];
                let (q, ph) = ((x * x + y * y).sqrt(), y.atan2(x));
                let slope = (1.0 + (0.16 + 0.06 * q).powi(2)).sqrt();
                let pos = interp(ph, &ribs, &[0.0, 1.0, 2.0, 3.0, 4.0]);
                let sag = (PI * modulo(pos, 1.0)).sin(); // 0 on a rib, 1 between two
                let edge = interp(ph, &ribs, &lens) - 0.9 - 1.25 * sag; // scalloped rim
                let fold = 0.55 * sag * (q / 9.0).clamp(0.0, 1.0);
                let sheet = (t + back(q) + fold).abs() / slope - th;
                let ang = (ribs[0] - ph).max(ph - ribs[ribs.len() - 1]) * q.max(0.5);
                smax(smax(sheet, (q - edge) * 0.8, 0.25), ang, 0.25) * 0.9
            }
        };
        ops.push(add(Func(skin, cc - V3::splat(15.5), cc + V3::splat(15.5)), 0.5));
        for (ph, ln) in ribs.iter().copied().zip(lens.iter().copied()) {
            let e = s * sg * ph.cos() + u * ph.sin();
            let qs = linspace(2.0, ln + 0.9, 9).collect::<Vec<_>>();
            let pts = qs.iter().copied().map(|q| cc + (e * q) - a * back(q)).collect::<Vec<_>>();
            let rs = qs.iter().map(|&a| interp(a, &[2.0, ln + 0.9], &[1.15, cfg.pick(0.42, 0.6)])).collect::<Vec<_>>();
            for c in undead::tube_chunks(&pts, &rs, 8, true) {
                ops.push(add(c, 0.3));
            }
        }
    }
}

/// Skull, jaws, teeth, eyes, horns and mandibles. C: skull centre, a: facing, up: crown.
fn head(cfg: &Cfg, ops: &mut Vec<Op>, cc: V3, a: V3, up: V3) -> [V3; 2] {
    let u = (up - a * up.dot(a)).unit();
    let s = u.cross(-a);
    let rm = M3([s, a, u]);
    let q = |x: f64, y: f64, z: f64| cc + s * x + a * y + u * z;
    let fine = cfg.pick(0.32, 0.55);
    ops.push(add(Ellipsoid(q(0.0, 0.0, 0.6), v(5.3, 5.6, 4.6), rm), 0.9));
    ops.push(add(Ellipsoid(q(0.0, 4.6, 1.9), v(4.3, 5.4, 2.5), rm * rot(-6.0, 0.0, 0.0)), 1.0)); // upper jaw
    let j = rm * rot(-30.0, 0.0, 0.0); // dropped lower jaw
    let kk = |x: f64, y: f64, z: f64| q(0.0, 0.6, -2.4) + j * v(x, y, z);
    ops.push(add(Ellipsoid(kk(0.0, 4.0, -0.5), v(3.9, 5.6, 1.7), j), 0.8));
    // mouth: the wedge between the jaws, running back into a throat
    let m = rm * rot(-15.0, 0.0, 0.0);
    ops.push(sub(Ellipsoid(q(0.0, 6.6, -2.2), v(3.0, 6.6, 2.3), m), 0.4));
    ops.push(sub(Ellipsoid(q(0.0, 2.2, -1.2), v(2.0, 3.4, 1.6), m), 0.4));
    // tongue
    for c in undead::tube_chunks(
        &young_dragon::catmull(&[kk(0.0, 0.6, 0.6), kk(0.0, 3.6, 1.2), kk(0.2, 6.6, 1.3), kk(0.6, 8.6, 2.5)], 6),
        &linspace(1.35, cfg.pick(0.5, 0.65), 19).collect::<Vec<_>>(),
        10,
        true,
    ) {
        ops.push(add(c, 0.3));
    }
    // teeth: long at the front, shorter toward the gape
    for t in (if cfg.fdm {
        &[-90.0, -58.0, -30.0, 0.0, 30.0, 58.0, 90.0][..]
    } else {
        &[-96.0, -72.0, -50.0, -30.0, -10.0, 10.0, 30.0, 50.0, 72.0, 96.0]
    })
    .iter()
    .map(|&a| f64::to_radians(a))
    {
        let ln = 2.6 * (0.55 + 0.45 * t.cos());
        let b = q(3.45 * t.sin(), 4.9 + 4.2 * t.cos(), 0.75 - 0.45 * t.cos());
        for c in spike(b, -u + a * 0.15 * t.cos(), ln + 0.7, cfg.pick(0.6, 0.75), fine, -a * 0.15) {
            ops.push(add(c, 0.15));
        }
        let t2 = t * 0.93 + 0.12;
        let b = kk(3.15 * t2.sin(), 4.2 + 4.5 * t2.cos(), 0.2);
        for c in spike(b, j * v(0.0, 0.1, 1.0), ln * 0.85 + 0.6, cfg.pick(0.55, 0.72), fine, -a * 0.12) {
            ops.push(add(c, 0.15));
        }
    }
    // snout: nose boss and nostril slits
    ops.push(add(Ellipsoid(q(0.0, 8.6, 2.9), v(1.7, 1.3, 0.8), rm * rot(-20.0, 0.0, 0.0)), 0.9));
    for sg in [-1.0, 1.0] {
        ops.push(sub(Ellipsoid(q(sg * 1.75, 8.5, 3.55), v(0.3, 1.0, 0.45), rm * rot(0.0, 0.0, sg * 32.0)), 0.12));
        // brow: a ridge from the nose to a horn swept back over the frill
        ops.push(add(Cone(q(sg * 1.5, 6.2, 3.9), q(sg * 3.7, 1.8, 4.5), 0.8, 1.35), 0.5));
        let w = young_dragon::catmull(&[q(sg * 3.3, 1.2, 4.3), q(sg * 4.6, -2.2, 7.0), q(sg * 5.4, -6.2, 8.6), q(sg * 5.2, -10.0, 8.4)], 6);
        let r = linspace(1.4, cfg.pick(0.42, 0.6), w.len()).enumerate().map(|(i, r)| r + 0.1 * (i as f64 * 2.1).sin()).collect::<Vec<_>>();
        for c in undead::tube_chunks(&w, &r, 10, true) {
            ops.push(add(c, 0.35));
        }
        // two eyes a side, bulging out below the brow
        for ((x, y, z), re) in [((3.6, 3.2, 2.5), 1.25), ((4.6, 0.7, 1.8), 1.0)] {
            let (c, g) = (q(sg * x, y, z), (s * sg * 0.85 + a * 0.55).unit());
            ops.push(add(Sphere(c + u * 0.15 - g * 0.1, re * 1.3), 0.4)); // heavy lid, opened below and in front
            ops.push(sub(Ellipsoid(c + g * re * 0.85 - u * re * 0.62, v(re * 1.15, re * 1.15, re * 1.05), rm), 0.15));
            ops.push(add(Sphere(c, re), 0.0));
            ops.push(sub(Ellipsoid(c + g * re * 1.02 - u * re * 0.1, v(0.26, 0.26, re * 0.55), rm), 0.08));
            // slit pupil
        }
        // cheek and sickle mandible, toothed inside
        ops.push(add(Ellipsoid(q(sg * 4.2, 1.4, -1.6), v(1.9, 2.9, 2.2), rm), 0.7));
        let m_ =
            young_dragon::catmull(&[q(sg * 4.6, 2.0, -2.2), q(sg * 7.6, 5.0, -3.0), q(sg * 7.4, 9.2, -3.6), q(sg * 3.6, 12.6, -3.8)], 8);
        for c in undead::tube_chunks(
            &m_,
            &linspace(0.0, 1.0, m_.len()).map(|a| interp(a, &[0.0, 0.35, 1.0], &[1.7, 1.35, cfg.pick(0.4, 0.58)])).collect::<Vec<_>>(),
            8,
            true,
        ) {
            ops.push(add(c, 0.4));
        }
        for t in [0.45, 0.6, 0.75] {
            let p = m_[(t * (m_.len() as f64 - 1.0)) as usize];
            for c in spike(p, -s * sg - a * 0.2, 2.5 - 1.2 * t, 0.75, fine, V3::splat(0.0)) {
                ops.push(add(c, 0.2));
            }
        }
    }
    // crest knobs down the crown
    for (y, z) in [(1.6, 4.9), (-0.8, 5.1)] {
        for c in spike(q(0.0, y, z - 0.3), u - a * 0.7, 2.2, 0.9, fine, V3::splat(0.0)) {
            ops.push(add(c, 0.35));
        }
    }
    [s, u]
}

/// Keel blades and side spurs, one set per back plate.
fn armour(cfg: &Cfg, ops: &mut Vec<Op>, sw: &Sweep, joints: &[f64]) {
    for (n, (j0, j1)) in joints[1..joints.len() - 2].iter().zip(&joints[2..]).enumerate() {
        let s = j0 + 0.55 * (j1 - j0);
        if s < 7.0 || s > sw.length() - 1.5 {
            continue;
        }
        let Station { p, t, d, s: sd, r } = sw.at(s);
        if r < 3.4 && n % 2 != 0 {
            // toward the tail the plates are short: every other one is armed
            continue;
        }
        let k = r / 5.0;
        ops.push(add(blade(cfg, p + d * (r + 0.1), d + t * 0.25, t, 4.4 * k + 0.9, 3.4 * k + 0.6, 0.8), 0.35));
        for sg in [-1.0, 1.0] {
            let e = d * 1.3f64.cos() + sd * sg * 1.3f64.sin();
            for c in spike(p + e * (r - 0.2) + t * 0.5, e * 0.8 + t * 0.7, 2.6 * k + 1.0, 1.1 * k + 0.25, cfg.pick(0.35, 0.55), t * 0.25) {
                ops.push(add(c, 0.4));
            }
        }
    }
}

/// A jointed pair per segment: planted where the ice is in reach, raking forward on the reared part.
fn legs(cfg: &Cfg, ops: &mut Vec<Op>, sw: &Sweep, joints: &[f64], h: f64) {
    for j in 2..joints.len() - 2 {
        let s = 0.5 * (joints[j] + joints[j + 1]);
        if s > sw.length() - 1.5 || s < 9.5 {
            continue;
        }
        let Station { p, t, d, s: sd, r } = sw.at(s);
        let g = p[2] - h;
        let k = (r / 4.8).clamp(0.6, 1.0);
        for sg in [-1.0, 1.0] {
            let e = sd * sg;
            let root = p + e * r * 0.78 - d * r * 0.5;
            let out = v(e[0], e[1], 0.0).unit();
            let fw = v(-t[0], -t[1], 0.0);
            let up = |z: f64| v(0.0, 0.0, z);
            let pts = if g < 8.0 {
                let swing = fw * (j as f64 * 1.9 + 1.5 * sg).sin();
                let mut foot = v(p[0], p[1], 0.0) + out * (r + 3.2 * k) + swing;
                let q = foot[0].hypot(foot[1]);
                if q > 22.0 {
                    foot = foot * (22.0 / q);
                }
                foot = v(foot[0], foot[1], h + 0.4);
                let knee = root + out * 2.4 * k + up(1.2 * k) + swing * 0.4;
                [root, knee, (knee + foot) / 2.0 + out * 0.8 * k, foot]
            } else {
                let w = -t * 0.35 - d * 0.9;
                let x = root + (e - d * 0.35).unit() * 3.2;
                let y = x + (w + e * 0.3 + up(0.35)).unit() * 3.4;
                let z = y + (w - e * 0.35 - up(0.75)).unit() * 3.6;
                [root, x, y, z]
            };
            let tip = (pts[3] - pts[2]).unit();
            if g >= 8.0 {
                for c in spike(pts[3] - tip * 0.3, tip, 2.0, 0.55, cfg.pick(0.32, 0.5), -t * 0.1 - d * 0.1) {
                    ops.push(add(c, 0.12));
                }
            } else {
                for q in [-0.55, 0.0, 0.55] {
                    // three toes gripping the ice
                    let e2 = (out + fw * q * 1.3).unit();
                    ops.push(add(
                        Cone(pts[3] + v(0.0, 0.0, 0.45), pts[3] + e2 * 1.35 * k + v(0.0, 0.0, 0.3), 0.52, cfg.pick(0.36, 0.5)),
                        0.12,
                    ));
                }
            }
            jointed(
                cfg,
                ops,
                &pts,
                &[(1.35 * k, 1.4 * k, 1.1 * k, 0.5), (1.0 * k, 1.1 * k, 0.8 * k, 0.4), (0.8 * k, 0.72 * k, 0.45, 0.3)],
                0.4,
                0.08,
            );
        }
    }
}

/// Six-sided tapering ice spike.
fn ice_spike(cfg: &Cfg, ops: &mut Vec<Op>, c: V3, d: V3, ln: f64, r: f64) {
    let M3([u, vv, w]) = frame(d.unit(), UP);
    let thin = cfg.pick(0.35, 0.55);
    let func_ = move |p: V3| {
        let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let x = dx * u[0] + dy * u[1] + dz * u[2];
        let y = dx * vv[0] + dy * vv[1] + dz * vv[2];
        let z = dx * w[0] + dy * w[1] + dz * w[2];
        let m = [0.2f64, 1.25, 2.3].map(|t| (x * t.cos() + y * t.sin()).abs()).into_iter().fold(0.0, f64::max);
        let rad = (r * (1.0 - (z / ln).clamp(0.0, 1.0))).max(thin);
        (m - rad).max(z - ln).max(-1.0 - z) * 0.85
    };
    ops.push(add(Func(func_, c - V3::splat(ln) - V3::splat(r), c + V3::splat(ln) + V3::splat(r)), 0.12));
}

/// Meltwater round the coils, floes, spikes and the giant's shield and axe.
fn ice_field(cfg: &Cfg, ops: &mut Vec<Op>, sw: &Sweep, h: f64, rng: &mut Rng) {
    let nz = Arc::new(Noise3::new(2.0, 41));
    let low = sw.p.iter().filter(|q| q[2] < h + 7.5).step_by(2).map(|q| v(q[0], q[1], 0.0)).collect::<Vec<_>>();
    let off = Arc::new(move |x: f64, y: f64| nearest(&low, v(x, y, 0.0)).1);
    let (nz_, off_) = (nz.clone(), off.clone());
    let melt = move |p: V3| {
        let [xb, yb, _] = p.0;
        let q = off_(xb, yb) + 0.9 * nz_.at(v(xb, yb, 0.0));
        let top = 0.62 + 0.17 * (2.0 * PI * q / 1.7).cos() * ((9.5 - q) / 4.0).clamp(0.0, 1.0);
        let rim = (q - 8.4).max(xb.hypot(yb) - 22.6);
        smax(p[2] - (h + top), rim * 0.6, 0.35)
    };
    ops.push(add(Func(melt, v(-23.4, -23.4, h - 0.6), v(23.4, 23.4, h + 1.2)), 0.0));
    // tilted floes: broken plates of ice on the far right and behind
    for (x, y, ex, ey, yaw, tx, ty) in [
        (-15.5, 8.5, 4.6, 3.2, 25.0, 8.0, -20.0),
        (-12.0, 15.2, 4.0, 3.0, -30.0, 22.0, 6.0),
        (-18.6, 1.6, 2.6, 3.4, 10.0, -6.0, -26.0),
        (-6.6, 18.6, 3.4, 2.2, 12.0, 26.0, -4.0),
        (15.8, 16.0, 2.6, 2.0, 40.0, 16.0, 14.0),
        (-15.4, -11.8, 3.0, 2.2, 50.0, 10.0, -14.0),
    ] {
        let f = rot(0.0, 0.0, yaw) * rot(tx, ty, 0.0);
        let c = v(x, y, h + 1.1);
        ops.push(add(
            Displace(
                Cuboid(c, v(ex, ey, 0.95), 0.12, f),
                {
                    let nz = nz.clone();
                    move |p: V3| 0.16 * nz.at(v(1.7 * p[0], 1.7 * p[1], 1.7 * p[2]))
                },
                0.2,
            ),
            0.1,
        ));
        for g in [-0.35, 0.3] {
            // fracture lines
            ops.push(sub(Cone(c + f * v(ex * g, -ey, 0.95), c + f * v(ex * (g + 0.35), ey, 0.95), 0.2, 0.2), 0.08));
        }
    }
    for (x, y, d, ln, r) in [
        (-13.4, 11.4, v(-0.25, 0.1, 1.0), 10.5, 1.9),
        (-16.0, 12.0, v(-0.5, 0.2, 1.0), 7.0, 1.5),
        (-10.6, 12.8, v(0.1, 0.35, 1.0), 7.6, 1.5),
        (-15.4, 6.4, v(-0.45, -0.35, 1.0), 5.4, 1.3),
        (-12.6, 14.6, v(-0.1, 0.5, 1.0), 5.0, 1.2),
    ] {
        ice_spike(cfg, ops, v(x, y, h + 0.2), d, ln, r);
    }
    // round shield, tipped and half sunk in the melt
    let a = rot(0.0, 0.0, -20.0) * rot(24.0, -10.0, 0.0);
    let c = v(-7.6, -8.4, h + 1.7);
    let rs: f64 = 4.9;
    let shield = move |p: V3| {
        let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let x = dx * a.0[0][0] + dy * a.0[0][1] + dz * a.0[0][2];
        let y = dx * a.0[1][0] + dy * a.0[1][1] + dz * a.0[1][2];
        let z = dx * a.0[2][0] + dy * a.0[2][1] + dz * a.0[2][2];
        let q = (x * x + y * y).sqrt();
        let dome = 0.9 * (1.0 - (q / rs).powi(2));
        let plank = 0.16 * (-((modulo(x + 0.8, 1.6) - 0.8).abs() / 0.13).powi(2)).exp() * f64::from(q < rs - 0.9);
        smax((z - dome).abs() - 0.62 + plank, q - rs, 0.2) * 0.9
    };
    ops.push(add(Func(shield, c - V3::splat(6.0), c + V3::splat(6.0)), 0.1));
    let ring = linspace(0.0, 2.0 * PI, 41).map(|t| c + a * v((rs - 0.35) * t.cos(), (rs - 0.35) * t.sin(), 0.25)).collect::<Vec<_>>();
    for q in undead::tube_chunks(&ring, &[0.72; 41], 10, true) {
        ops.push(add(q, 0.1));
    }
    ops.push(add(Sphere(c + a * v(0.0, 0.0, 0.9), 1.45), 0.2));
    for t in (0..8).map(|a| a as f64 * PI / 4.0) {
        ops.push(add(Sphere(c + a * v((rs - 0.35) * (t as f64).cos(), (rs - 0.35) * (t as f64).sin(), 0.85), 0.42), 0.08));
    }
    ops.push(sub(Cone(c + a * v(2.2, 3.4, 1.4), c + a * v(5.0, 0.4, 0.8), 0.5, 0.5), 0.1)); // bite scar

    // great axe standing in the ice, its lower bit buried
    let d = v(-0.42, 0.1, 0.9).unit();
    let b = v(-14.2, -4.0, h + 0.2);
    let n = d.cross(v(0.15, 1.0, 0.0)).unit();
    let m = n.cross(d);
    let tip = b + d * 12.6;
    ops.push(add(Cone(b, tip, cfg.r_haft(0.62), cfg.r_haft(0.62)), 0.1));
    ops.push(add(Cone(b + d * 7.6, b + d * 11.8, 0.8, 0.8), 0.12)); // leather grip with a spiral lashing
    let q = linspace(0.0, 1.0, 61).collect::<Vec<_>>();
    let lash = q
        .iter()
        .copied()
        .map(|t| b + d * (7.8 + 3.8 * t) + (m * (10.0 * PI * t).cos() + n * (10.0 * PI * t).sin()) * 0.68)
        .collect::<Vec<_>>();
    for c2 in undead::tube_chunks(&lash, &[0.3; 61], 12, true) {
        ops.push(add(c2, 0.08));
    }
    ops.push(add(Ellipsoid(tip, v(1.0, 1.0, 0.7), M3([m, n, d])), 0.15));
    let hc = b + d * 2.7;
    let thin = cfg.pick(0.34, 0.55);
    let axe = move |p: V3| {
        let (dx, dy, dz) = (p[0] - hc[0], p[1] - hc[1], p[2] - hc[2]);
        let x = dx * m[0] + dy * m[1] + dz * m[2];
        let y = dx * n[0] + dy * n[1] + dz * n[2];
        let z = dx * d[0] + dy * d[1] + dz * d[2];
        let q = x.abs();
        let half = 1.05 + 0.1 * (q * q);
        let th = interp(q, &[0.0, 1.2, 4.6], &[1.05, 0.75, thin]);
        let edge = (x * x + 0.35 * z * z).sqrt() - 4.5;
        smax(smax(y.abs() - th, z.abs() - half, 0.15), edge, 0.15) * 0.8
    };
    ops.push(add(Func(axe, hc - V3::splat(6.0), hc + V3::splat(6.0)), 0.1));
    ops.push(add(
        Displace(
            Ellipsoid(b, v(3.4, 3.0, 1.6), M3::ID),
            {
                let nz = nz.clone();
                move |p: V3| 0.35 * nz.at(v(2.0 * p[0], 2.0 * p[1], 2.0 * p[2]))
            },
            0.4,
        ),
        0.3,
    ));
    for _ in 0..34 {
        // ice chips
        let (t, q) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(9.0, 21.8));
        let (x, y, g) = (q * t.cos(), q * t.sin(), rng.uniform(0.55, 1.1));
        if off(x, y) < 6.0 || (x + 7.6).hypot(y + 8.4) < 6.0 {
            continue;
        }
        ops.push(add(
            Cuboid(
                v(x, y, h + 0.5 * g),
                v(g, 0.8 * g, 0.7 * g),
                0.1,
                rot(rng.uniform(0.0, 90.0), rng.uniform(0.0, 90.0), rng.uniform(0.0, 90.0)),
            ),
            0.08,
        ));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1155;
    let dd = DIAM;
    let (_, top_, r_top) = base_dims(dd);
    let mut rng = Rng::new(seed);
    let h = cfg.vox(cfg.pick(0.165, 0.17));
    let vv = |x: f64, y: f64, z: f64| v(x, y, top_ + z);
    let aim = v(-0.16, -0.95, -0.24).unit();
    let hc = vv(-1.6, -5.4, 26.0);
    let sw = Sweep::new(
        &[
            hc - aim * 1.0,
            hc - aim * 5.0,
            vv(0.6, 4.6, 24.6),
            vv(1.6, 8.0, 18.8),
            vv(1.6, 8.8, 12.0),
            vv(3.6, 11.0, 6.6),
            vv(9.2, 11.8, 5.1),
            vv(14.0, 7.2, 4.8),
            vv(15.4, 0.4, 4.5),
            vv(13.2, -6.6, 4.0),
            vv(8.0, -12.0, 3.4),
            vv(1.4, -15.6, 2.7),
            vv(-4.6, -17.4, 2.1),
        ],
        &[4.3, 4.4, 4.8, 5.1, 5.1, 5.0, 4.8, 4.6, 4.3, 3.8, 3.2, 2.4, 1.5],
        &[
            vec![
                v(0.0, 0.0, 1.0),
                v(0.0, 0.2, 1.0),
                v(0.0, 0.8, 1.0),
                v(0.0, 1.0, 0.3),
                v(0.0, 1.0, 0.3),
                v(0.0, 0.8, 0.8),
                v(0.0, 0.1, 1.0),
            ],
            vec![v(0.0, 0.0, 1.0); 6],
        ]
        .concat(),
    );
    let mut f = Field::new(v(-r_top, -r_top, top_ - 0.8), v(r_top, r_top, top_ + 41.0), h);
    f.apply_ops(&undead::tube_chunks(&sw.p, &sw.r, 12, true).into_iter().map(|tb| add(tb, 0.2)).collect::<Vec<_>>());
    let joints = sw.rings(0.85);
    relief(cfg, &mut f, &sw, &joints, seed);
    let mut ops = Vec::new();
    armour(cfg, &mut ops, &sw, &joints);
    legs(cfg, &mut ops, &sw, &joints, top_);
    let Station { p: p0, t, d, s: sd, .. } = sw.at(sw.length()); // forked tail
    for sg in [-1.0, 1.0] {
        for c in spike(p0 + sd * sg * 0.5, t + sd * sg * 0.45 + d * 0.3, 4.4, 1.05, cfg.pick(0.38, 0.55), d * 0.25) {
            ops.push(add(c, 0.4));
        }
    }
    let [s, u] = head(cfg, &mut ops, hc, aim, sw.d[0]);
    frill(cfg, &mut ops, hc - aim * 4.6, aim, s, u);
    ice_field(cfg, &mut ops, &sw, top_, &mut rng);
    f.apply_ops(&ops);
    f.map(|p, d| d.max(top_ - 0.6 - p[2]));
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.2)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let top = f.surface_point(hc, v(0.0, 0.0, 1.0), 9.0);
    let head_top = top.map(|q| ("head_top", q[2] - top_));
    let m = f.to_solid()?;
    let base = textured_base(dd, Style::Rocky, seed, cfg)?;
    let solid = one_piece(base.union(&m))?;
    Ok(Built { pieces: vec![("", solid)], info: head_top.into_iter().collect() })
}

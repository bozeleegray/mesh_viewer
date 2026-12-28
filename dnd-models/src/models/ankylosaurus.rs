//! Ankylosaurus (#1091), Huge in the SRD, on the 50 mm Large base like the other Huge figures: a living fortress at the
//! end of its swing, the tail club buried in a dead tree that it has just snapped in two.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{frame, linspace, rot, v, M3, UP, V3};
use crate::kits::arthro::{Station, Sweep};
use crate::kits::common::{grain, tube_chunks};
use crate::kits::dino::{fern, lattice, leg, log, mud, scale, track};
use crate::kits::monster::num::{one_piece, FieldExt};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Op, Prim};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

/// Outward surface normal of the field at p, averaged over a distance e.
fn normal(f: &Field, p: V3, e: f64) -> V3 {
    f.grad(p, e).unit()
}

/// Keeled oval armour plate at p on a surface with normal n. w, ln: half width and half length along `back`;
/// keel: height of the ridge, whose peak lies toward the rear.
fn plate(p: V3, n: V3, back: V3, w: f64, ln: f64, keel: f64) -> impl Prim {
    let n = n.unit();
    let t = (back - n * back.dot(n)).unit();
    let s = t.cross(n);
    let p = p;
    let fn_ = move |at: V3| {
        let d = v(at[0] - p[0], at[1] - p[1], at[2] - p[2]);
        let [a, b, c] = [s, t, n].map(|k| d[0] * k[0] + d[1] * k[1] + d[2] * k[2]);
        let (a, b) = (a / w, b / ln);
        let q = (a * a + b * b).sqrt();
        let rise = (1.0 - (b - 0.35).abs() / (if b > 0.35 { 0.7 } else { 1.4 })).clamp(0.0, 1.0);
        let top = 0.42 * (1.15 - q * q).clamp(0.0, 1.0).sqrt() + keel * rise * (1.0 - a.abs() / 0.8).clamp(0.0, 1.0).powf(1.25);
        smax(smax((c - top) * 0.62, (q - 1.0) * w.min(ln) * 0.9, 0.25), -c - 1.0, 0.1)
    };
    let r = w.max(ln).max(keel + 0.6) + 0.5;
    Func(fn_, p - V3::splat(r), p + V3::splat(r))
}

/// Flat triangular spike from p along `out`, broad (2 w) along `back`, with a sharp fore and aft edge.
fn spike(cfg: &Cfg, p: V3, out: V3, back: V3, w: f64, ln: f64, thick: f64, tip: Option<f64>) -> impl Prim + 'static {
    let o = out.unit();
    let b = (back - o * back.dot(o)).unit();
    let u = o.cross(b);
    let p = p;
    let tip = tip.unwrap_or(cfg.pick(0.36, 0.55));
    let fn_ = move |at: V3| {
        let d = v(at[0] - p[0], at[1] - p[1], at[2] - p[2]);
        let [l, m, c] = [o, b, u].map(|k| d[0] * k[0] + d[1] * k[1] + d[2] * k[2]);
        let t = (l / ln).clamp(0.0, 1.0);
        let m = m - 0.55 * w * t.powf(1.4); // raked back
        let (hw, ht) = (w * (1.0 - t) + tip, thick * (1.0 - t) + tip);
        let q = ((m / hw).powi(2) + (c / ht).powi(2)).sqrt();
        let side = (q - 1.0) * hw.min(ht) * 0.9;
        smax(smax(side, l - ln, 0.3), -l - 1.2, 0.1)
    };
    let r = ln.max(w) + 1.6;
    Func(fn_, p - V3::splat(r), p + V3::splat(r))
}

/// Returns (skin parts, hard parts added after the skin texture).
fn head(cfg: &Cfg, ll: &Local) -> (Vec<Op>, Vec<Op>) {
    let (mut mm, mut hh) = (Vec::new(), Vec::new());
    let lo = cfg.pick(0.42, 0.56);
    mm.push(add(ll.ell(v(0.0, 0.5, 0.6), v(4.1, 2.5, 3.4), M3::ID), 1.2));
    mm.push(add(ll.ell(v(0.0, 0.5, 3.8), v(3.2, 2.1, 3.3), M3::ID), 1.0));
    mm.push(add(ll.ell(v(0.0, 0.0, 6.4), v(2.3, 1.75, 2.0), M3::ID), 0.9));
    mm.push(add(ll.ell(v(0.0, -1.9, 2.8), v(2.5, 1.25, 4.2), rot(6.0, 0.0, 0.0)), 0.6)); // lower jaw
    for sg in [-1.0, 1.0] {
        mm.push(add(ll.ell(v(sg * 2.7, -0.7, 1.6), v(1.4, 1.4, 2.2), M3::ID), 0.7)); // cheek
                                                                                     // horns at the back corners of the skull,
                                                                                     // and below them at the cheeks
        hh.push(add(ll.cone(v(sg * 2.9, 1.3, -0.3), v(sg * 5.7, 2.9, -2.5), 1.6, lo), 0.55));
        hh.push(add(ll.cone(v(sg * 3.0, -1.0, 1.0), v(sg * 5.1, -2.7, -0.3), 1.4, lo), 0.5));
        // mouth line, dropping at the corner
        hh.push(sub(ll.cone(v(sg * 2.75, -1.55, 2.8), v(sg * 2.35, -1.2, 5.4), 0.24, 0.27), 0.12));
        hh.push(sub(ll.cone(v(sg * 2.35, -1.2, 5.4), v(sg * 0.9, -1.35, 8.4), 0.27, 0.27), 0.12));
        hh.push(sub(ll.ell(v(sg * 1.75, 0.35, 7.2), v(0.5, 0.45, 0.62), M3::ID), 0.15)); // nostril
                                                                                         // eye under a bony hood
        let e = v(sg * 3.1, 0.5, 3.9);
        hh.push(sub(ll.ell(e + v(sg * 0.45, 0.0, 0.1), v(1.1, 0.95, 1.25), M3::ID), 0.2));
        hh.push(add(ll.sphere(e, 0.92), 0.04));
        hh.push(sub(ll.sphere(e + v(sg * 0.9, 0.0, 0.25), 0.3), 0.05));
        hh.push(add(ll.ell(e + v(sg * 0.1, 0.95, 0.0), v(1.15, 0.42, 1.5), rot(0.0, 0.0, -sg * 22.0)), 0.2));
        hh.push(add(ll.ell(e + v(sg * 0.0, -0.98, 0.0), v(0.85, 0.34, 1.2), M3::ID), 0.2));
    }
    // beak: a broad cropping edge above, overlapping the lower one
    hh.push(add(ll.ell(v(0.0, -0.55, 7.7), v(1.9, 1.15, 1.05), rot(24.0, 0.0, 0.0)), 0.4));
    hh.push(add(ll.ell(v(0.0, -2.0, 6.4), v(1.6, 0.75, 1.1), M3::ID), 0.35));
    (mm, hh)
}

/// Pebbled scales in three sizes, bony tiles on the skull and folds above the feet, set into the field surface.
fn skin(cfg: &Cfg, f: &mut Field, seed: u64, hh: f64, ll: &Local) {
    let mut rng = Rng::new(seed);
    let (a, a_skull, d_skull) = (cfg.pick(0.95, 1.4), 1.9, cfg.pick(0.34, 0.28));
    let (small, skull) = (lattice(f, a, 0.38, &mut rng), lattice(f, a_skull, 0.38, &mut rng));
    let nz = Noise3::new(3.0, seed + 3);
    f.ripple(0.9, |p| {
        let q = ll.r.inv(p - ll.c) / ll.s;
        let on = if q[0].abs() < 7.0 { ((q[2] + 2.4) / 0.8).clamp(0.0, 1.0) * ((q[1] + 0.6) / 0.6).clamp(0.0, 1.0) } else { 0.0 };
        let mut disp = (scale(&small, p, 0.18, 0.36 * a) - 0.09) * (1.0 - on)
            + (scale(&skull, p, d_skull, 0.2 * a_skull) - d_skull * 0.5) * on;
        disp *= 1.0 - 0.6 * (q[2] - 5.4).clamp(0.0, 1.0);
        let z = p[2] - hh;
        let ring = (z * 4.0 + 2.2 * nz.at(p)).sin().clamp(0.0, 1.0).powi(3);
        -(disp - 0.18 * ring * ((5.2 - z) / 1.2).clamp(0.0, 1.0) * ((z - 1.5) / 0.6).clamp(0.0, 1.0))
    });
}

/// Dead tree snapped off at height ht: furrowed bark, flaring roots, and long splinters standing round the break.
/// hit: direction in which the club drove through it.
fn stump(cfg: &Cfg, c: [f64; 2], hh: f64, r: f64, ht: f64, hit: V3, seed: u64) -> Vec<Op> {
    let nz = Noise3::new(1.8, seed);
    let mut rng = Rng::new(seed);
    let (b, t) = (v(c[0], c[1], hh - 0.5), v(c[0], c[1], hh + ht));
    let bark = move |p: V3| {
        let a = (p[1] - c[1]).atan2(p[0] - c[0]);
        0.3 * (5.0 * a + 1.5 * nz.at(v(0.5 * p[0], 0.5 * p[1], 0.5 * p[2]))).sin().abs().powf(0.6) - 0.1 + 0.12 * nz.at(p)
    };
    let mut ops = vec![add(Displace(Cone(b, t, r * 1.15, r), bark, 0.45), 0.2)];
    for j in 0..5 {
        // roots
        let a = 2.0 * PI * j as f64 / 5.0 + 0.4;
        let d = v(a.cos(), a.sin(), 0.0);
        ops.push(add(Cone(b + d * r * 0.6 + v(0.0, 0.0, 2.6), b + d * (r + 2.0) + v(0.0, 0.0, 0.5), 0.95, 0.6), 0.6));
    }
    ops.push(sub(Cuboid(t + v(0.0, 0.0, r), v(r * 2.0, r * 2.0, r), 0.1, M3::ID), 0.1));
    let hit = hit.unit();
    for j in 0..9 {
        // splinters: short where the club came in, long on the far side
        let a = 2.0 * PI * j as f64 / 9.0;
        let d = v(a.cos(), a.sin(), 0.0);
        let k = 2.2 + 1.7 * (1.0 + d.dot(hit)) * rng.uniform(0.3, 1.0);
        let o = t + d * r * 0.62 - v(0.0, 0.0, 0.3);
        let up = (v(0.0, 0.0, 1.0) + hit * 0.25 + d * rng.uniform(-0.15, 0.3)).unit();
        ops.push(add(spike(cfg, o, up, up.cross(d), rng.uniform(0.85, 1.15), k, 0.75, Some(cfg.pick(0.2, 0.42))), 0.12));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1092;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.8), v(r_top, r_top, hh + 21.0), cfg.vox(cfg.pick(0.15, 0.16)));
    let (mut ops, mut hard) = (Vec::new(), Vec::new());
    // trunk
    ops.push(add(Ellipsoid(vv(-1.0, 6.6, 9.9), v(8.3, 6.6, 5.5), M3::ID), 0.0));
    ops.push(add(Ellipsoid(vv(-1.2, 0.4, 9.2), v(8.9, 7.6, 5.6), M3::ID), 2.0));
    ops.push(add(Ellipsoid(vv(-1.0, -5.0, 8.6), v(7.0, 5.0, 4.8), M3::ID), 2.0));
    ops.push(add(Cone(vv(-0.9, -6.6, 9.0), vv(-0.3, -11.0, 9.0), 4.3, 3.2), 1.4));
    // tail: heavy root, stiff handle
    let tail = Sweep::new(
        &[
            vv(-0.8, 9.6, 10.2),
            vv(1.0, 14.0, 9.6),
            vv(5.6, 17.2, 8.4),
            vv(11.6, 16.6, 7.2),
            vv(16.2, 12.0, 6.6),
            vv(18.2, 6.0, 6.4),
            vv(18.4, 0.6, 6.4),
        ],
        &[5.4, 4.5, 3.4, 2.5, 1.9, 1.55, 1.5],
        &[UP; 7],
    );
    for q in tube_chunks(&tail.p, &tail.r, 12, true) {
        ops.push(add(q, 0.8));
    }
    // legs
    for (mm, hhh) in [
        leg(
            &[vv(4.0, -5.0, 7.6), vv(7.2, -3.4, 5.6), vv(6.9, -6.0, 2.6), vv(7.2, -6.8, 1.0)],
            &[2.8, 2.2, 1.75, 1.8],
            20.0,
            Ellipsoid(vv(4.4, -4.4, 7.8), v(2.8, 3.2, 3.4), M3::ID),
            &[-60.0, -20.0, 20.0, 60.0],
        ),
        leg(
            &[vv(-6.0, -5.4, 7.6), vv(-9.2, -5.0, 5.6), vv(-9.2, -8.2, 2.7), vv(-9.6, -9.2, 1.0)],
            &[2.8, 2.2, 1.75, 1.8],
            -22.0,
            Ellipsoid(vv(-6.4, -4.9, 7.8), v(2.8, 3.2, 3.4), M3::ID),
            &[-60.0, -20.0, 20.0, 60.0],
        ),
        leg(
            &[vv(4.2, 7.2, 8.6), vv(7.0, 4.6, 6.0), vv(6.8, 8.2, 3.0), vv(7.0, 7.4, 1.0)],
            &[3.6, 2.7, 1.9, 2.0],
            12.0,
            Ellipsoid(vv(4.2, 7.0, 8.2), v(3.0, 4.2, 4.4), M3::ID),
            &[-40.0, 0.0, 40.0],
        ),
        leg(
            &[vv(-6.0, 7.2, 8.6), vv(-8.8, 5.8, 6.0), vv(-8.9, 9.8, 3.0), vv(-9.2, 9.2, 1.0)],
            &[3.6, 2.7, 1.9, 2.0],
            -14.0,
            Ellipsoid(vv(-6.0, 7.0, 8.2), v(3.0, 4.2, 4.4), M3::ID),
            &[-40.0, 0.0, 40.0],
        ),
    ] {
        ops.extend(mm);
        hard.extend(hhh);
    }
    let (u, vvv, w) = frame(v(0.34, -1.0, -0.16).unit(), UP);
    let ll = Local { c: vv(-0.1, -12.2, 9.3), r: M3([u, vvv, w]), s: 1.0 };
    let (mm, hhh) = head(cfg, &ll);
    ops.extend(mm);
    f.apply_ops(&ops);
    // armour, placed on the smooth body before the skin is textured
    let back = v(0.0, 1.0, 0.0);
    let mut armour = Vec::new();
    let rows = vec![
        [-6.4, 7.0, 4.8, 8.6],
        [-3.2, 8.2, 5.2, 8.9],
        [0.0, 8.9, 5.6, 9.2],
        [3.2, 8.7, 5.6, 9.5],
        [6.4, 8.2, 5.5, 9.8],
        [9.4, 6.8, 5.0, 9.8],
    ];
    for (i, [y, rx, rz, zc]) in rows.iter().copied().enumerate() {
        let stag = if i % 2 == 1 { 0.0 } else { 0.5 };
        for sg in [-1.0, 1.0] {
            for (j, ph) in [13.0_f64, 36.0, 58.0].into_iter().enumerate() {
                let o = vv(-1.0, y + stag * (j as f64 - 1.0) * 0.6, zc);
                let d = v(sg * rx * ph.to_radians().sin(), 0.0, rz * ph.to_radians().cos());
                let Some(p) = f.surface_point(o, d, 14.0) else { continue };
                let s = [1.0, 1.12, 1.2][j] * (if [0, 5].contains(&i) { 0.88 } else { 1.0 });
                armour.push(add(plate(p, normal(&mut f, p, 0.7), back, 1.12 * s, 1.38 * s, [0.75, 0.95, 1.3][j]), 0.12));
            }
            let o = vv(-1.0, y, zc - 0.3); // flank spikes
            let d = v(sg, 0.0, 0.1);
            if let Some(p) = f.surface_point(o, d, 14.0) {
                let k = [3.0, 3.5, 3.6, 3.5, 3.2, 2.6][i];
                armour.push(add(spike(cfg, p, d + back * 0.22 + v(0.0, 0.0, 0.08), back, 1.45, k, 0.85, None), 0.3));
            }
        }
    }
    for (y, zc, r) in [(-10.0, 9.0, 1.15), (-7.9, 9.0, 1.3)] {
        // neck half-rings
        for ph in [-68.0_f64, -23.0, 23.0, 68.0] {
            let o = vv(-0.5, y, zc);
            if let Some(p) = f.surface_point(o, v(ph.to_radians().sin(), 0.25, ph.to_radians().cos()), 10.0) {
                armour.push(add(plate(p, normal(&mut f, p, 0.7), back, r * 1.05, r * 0.95, 1.2), 0.15));
            }
        }
    }
    for s in linspace(4.0, tail.length() * 0.68, 7) {
        // tail: spikes at the sides, plates on top
        let Station { p, t, d: _, s: _, r } = tail.at(s);
        let d = (v(0.0, 0.0, 1.0) - t * t[2]).unit();
        let sd = t.cross(d);
        let k = 0.55 + 0.12 * r;
        for sg in [-1.0, 1.0] {
            armour.push(add(
                spike(cfg, p + sd * sg * r * 0.85, sd * sg + t * 0.4 + d * 0.1, t, 1.25 * k + 0.2, 1.5 * k + 1.0, 0.75, None),
                0.25,
            ));
            if r > 2.6 {
                let nn = (d + sd * sg * 0.45).unit();
                armour.push(add(plate(p + nn * r, nn, t, k, 1.25 * k, 0.8), 0.12));
            }
        }
        if r <= 2.6 {
            armour.push(add(plate(p + d * r, d, t, k + 0.1, 1.3 * k, 0.7), 0.12));
        }
    }
    skin(cfg, &mut f, seed, hh, &ll);
    f.apply_ops(&armour);
    hard.extend(hhh);
    // club: tendons along the handle, two great lobes and a knob at the end
    for ph in [35.0_f64, 90.0, 145.0, 215.0, 325.0].into_iter().map(f64::to_radians) {
        let mut pts = Vec::new();
        for s in linspace(tail.length() * 0.7, tail.length() - 2.2, 9) {
            let Station { p, t, d: _, s: _, r } = tail.at(s);
            pts.push(p + (t.cross(v(0.0, 0.0, 1.0)) * ph.cos() + v(0.0, 0.0, 1.0) * ph.sin()) * r * 0.93);
        }
        for q in tube_chunks(&pts, &vec![cfg.pick(0.38, 0.5); pts.len()], 9, true) {
            hard.push(add(q, 0.12));
        }
    }
    let (c, t) = (tail.p[tail.p.len() - 1], (tail.p[tail.p.len() - 1] - tail.p[tail.p.len() - 4]).unit());
    let cc = Local { c: c + t * 2.2, r: M3([v(0.0, 0.0, 1.0).cross(t), t, v(0.0, 0.0, 1.0)]), s: 1.0 };
    let (grit, dent) = (Arc::new(Noise3::new(1.3, seed + 8)), Arc::new(Noise3::new(0.6, seed + 9)));
    let bone = grain([(0.22, &grit), (0.08, &dent)]);
    for sg in [-1.0, 1.0] {
        hard.push(add(
            Displace(cc.ell(v(sg * 1.9, 0.0, 0.0), v(2.6, 3.5, 2.45), rot(0.0, sg * 14.0, 0.0)), bone.clone(), 0.3),
            0.5,
        ));
    }
    hard.push(add(Displace(cc.ell(v(0.0, 2.7, 0.0), v(2.3, 1.9, 1.9), M3::ID), bone.clone(), 0.3), 0.7));
    // the tree
    let tc = [17.0, -8.6];
    hard.extend(stump(cfg, tc, hh, 2.35, 7.6, v(-0.35, -1.0, 0.0), seed));
    for _ in 0..9 {
        // chips thrown out of the break
        let (x, y) = (tc[0] + rng.normal(0.0, 1.0) * 3.4 - 3.6, tc[1] + rng.normal(0.0, 1.0) * 2.6 - 2.0);
        if x.hypot(y) < 21.5 {
            hard.push(add(
                Cuboid(
                    vv(x, y, 0.45),
                    v(rng.uniform(0.8, 1.4), 0.5, 0.42),
                    0.12,
                    rot(rng.uniform(-15.0, 15.0), rng.uniform(-18.0, 18.0), rng.uniform(0.0, 180.0)),
                ),
                0.08,
            ));
        }
    }
    hard.extend(log(vv(11.4, -15.8, 1.7), vv(-1.6, -20.0, 1.6), 1.95, seed));
    // ground
    for (ccc, n, ln) in [([-17.6, -3.2], 7, 4.4), ([-13.4, 13.6], 7, 4.2), ([11.6, 1.6], 6, 3.0), ([7.2, 11.6], 6, 2.6)] {
        hard.extend(fern(cfg, ccc, hh, n, ln, rng.uniform(0.0, 1.0), &mut rng));
    }
    hard.extend(mud([-16.0, -9.6], [-10.0, -15.4], 4.0, hh));
    hard.extend(track([-16.6, -9.8], -35.0, hh));
    hard.extend(track([-10.6, -15.8], -50.0, hh));
    for _ in 0..26 {
        let (tt, q) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(10.0, 21.5));
        let (x, y, g) = (q * tt.cos(), q * tt.sin(), rng.uniform(0.45, 1.0));
        if x < -5.0 && y < -5.0 {
            continue;
        }
        hard.push(add(Ellipsoid(v(x, y, hh + 0.25), v(g, 0.8 * g, 0.7 * g), rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.12));
    }
    f.apply_ops(&hard);
    f.floor(hh - 0.6);
    f.within(r_top - 0.2);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let man = f.to_solid()?;
    let p = f.surface_point(vv(-1.0 + 1.9, 6.4, 10.0), v(0.0, 0.0, 1.0), 10.0).ok_or("no skin where p belongs")?;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(one_piece(&base + &man)?, &[("top", p[2] - hh)])
}

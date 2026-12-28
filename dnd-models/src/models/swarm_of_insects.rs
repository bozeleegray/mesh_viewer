//! Swarm of Insects (#1095), Medium, 25 mm base: scarabs pouring out of a stone pharaoh. The head of a fallen colossus lies
//! tilted in the desert sand, and something has woken the nest inside it.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, interp, linspace, modulo, rot, v};
use crate::kits::monster::num::one_piece;
use crate::noise::{Noise2, Noise3};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Sphere, Tube, add, smax, smin, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const VOX: f64 = 0.125;
const NZ: [f64; 9] = [-3.0, 0.0, 3.0, 6.0, 9.0, 11.5, 13.5, 15.0, 16.0];
const NW: [f64; 9] = [9.0, 9.0, 8.9, 8.2, 7.0, 6.3, 5.7, 4.5, 2.0];
const ND: [f64; 9] = [4.6, 4.6, 4.7, 5.0, 5.3, 5.3, 4.7, 3.5, 1.5];
const NY: [f64; 9] = [2.2, 2.2, 2.0, 1.6, 1.2, 0.9, 0.8, 0.9, 1.0];
/// Head with its chin line at local z = 1; returns the local-to-world map.
fn pharaoh(cfg: &Cfg, o: &mut Vec<Op>, c: V3, rr: M3, seed: u64) -> impl Fn(V3) -> V3 {
    let pp = move |q: V3| c + rr * q;
    let n3 = Noise3::new(1.6, seed);
    let loc = move |p: V3| {
        let diam = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        rr.inv(diam)
    };
    let shape = move |at: V3| {
        let V3([x, y, z]) = loc(at);
        let q = z.clamp(NZ[0], NZ[NZ.len() - 1]);
        let [w, d, m] = [NW, ND, NY].map(|p| interp(q, &NZ, &p));
        let k = ((x / w).abs().powf(1.75) + ((y - m) / d).abs().powf(1.75)).powf(1.0 / 1.75);
        let b = (k - 1.0) * w.min(d);
        if z == q { b } else { b.max(0.0).hypot((z - q).abs()) }
    };
    let step = cfg.vox(VOX);
    let _cfg2 = *cfg;
    let cfg2 = *cfg;
    let nemes = move |at: V3| {
        let V3([x, y, z]) = loc(at);
        let b = shape(at);
        // true distance near the surface, so all grooves are equally deep
        let g = V3([M3::ID.0[0], M3::ID.0[1], M3::ID.0[2]].map(|e| (shape(at + e * step) - shape(at - e * step)) / (2.0 * step)))
            .len();
        let b = b / g.clamp(0.35, 3.0);
        let pitch = cfg2.pick(1.35, 1.8);
        let st = ((z + x.abs() * 0.42) * (2.0 * PI) / pitch).sin();
        let band = ((0.75 - (z - 11.3 + y * 0.05).abs()) / 0.15).clamp(0.0, 1.0);
        let b = b + ((st * 1.25).clamp(-1.0, 1.0) * cfg2.pick(0.15, 0.2)) * (1.0 - band) - band * 0.5;
        (b + (0.05 * n3.at(at))) * 0.8
    };
    let e = 13.5;
    o.push(add(Func(nemes, pp(v(0.0, 1.0, 6.5)) - V3::splat(e), pp(v(0.0, 1.0, 6.5)) + V3::splat(e)), 0.0));
    for sx in [-1.0, 1.0] {
        // lappets over the chest
        let cfg2 = *cfg;
        let lap = move |p: V3| {
            let V3([x, y, z]) = loc(p);
            let q = vec![(x - (5.0 + (3.0 - z) * 0.1) * sx).abs() - 1.55, (y + 2.6).abs() - 1.5, (z - 0.6).abs() - 4.6];
            let b = (q[0].max(0.0).hypot(q[1].max(0.0)).hypot(q[2].max(0.0))) + q[0].max(q[1]).max(q[2]).min(0.0) - 0.4;
            (b + ((z * (2.0 * PI) / cfg2.pick(1.2, 1.8)).sin() * 1.6).clamp(-1.0, 1.0) * 0.17) * 0.85
        };
        o.push(add(Func(lap, pp(v(sx * 5.0, -2.6, 0.6)) - V3::splat(6.5), pp(v(sx * 5.0, -2.6, 0.6)) + V3::splat(6.5)), 0.25));
    }
    // face
    o.push(add(Ellipsoid(pp(v(0.0, -1.6, 7.6)), v(4.55, 4.5, 5.6), rr), 0.15));
    o.push(add(Ellipsoid(pp(v(0.0, -2.6, 3.6)), v(3.2, 3.1, 2.9), rr), 1.4));
    for sx in [-1.0, 1.0] {
        o.push(add(Ellipsoid(pp(v(sx * 2.5, -4.3, 6.4)), v(1.5, 1.3, 1.5), rr), 1.0)); // cheek
        o.push(add(Ellipsoid(pp(v(sx * 4.9, -2.9, 8.0)), v(0.8, 1.15, 1.7), rr * rot(0.0, 0.0, sx * 35.0)), 0.2)); // ear
        o.push(sub(Ellipsoid(pp(v(sx * 5.25, -3.5, 8.2)), v(0.35, 0.45, 0.9), rr * rot(0.0, 0.0, sx * 35.0)), 0.1));
        o.push(sub(Ellipsoid(pp(v(sx * 2.0, -6.3, 8.9)), v(1.55, 0.95, 0.85), rr * rot(0.0, 0.0, sx * 22.0)), 0.35)); // orbit
    }
    o.push(add(Cone(pp(v(0.0, -5.6, 9.3)), pp(v(0.0, -6.45, 7.1)), 0.45, 0.72), 0.5)); // nose
    for sx in [-1.0, 1.0] {
        o.push(add(Sphere(pp(v(sx * 0.7, -6.0, 6.95)), 0.5), 0.3));
        // eyebrow
        o.push(add(
            Tube::new(
                &[pp(v(sx * 0.8, -5.95, 9.9)), pp(v(sx * 2.1, -5.55, 10.35)), pp(v(sx * 3.7, -4.35, 9.9))],
                &[0.36, 0.42, 0.34],
                false,
            ),
            0.12,
        ));
    }
    // left eye: ball, lids, line of kohl
    o.push(add(Ellipsoid(pp(v(1.95, -5.2, 8.75)), v(1.35, 0.85, 0.75), rr * rot(0.0, 0.0, 22.0)), 0.08));
    let lid = cfg.pick(0.3, 0.38);
    for zz in [0.72, -0.62] {
        o.push(add(
            Tube::new(
                &[pp(v(0.75, -5.75, 8.65)), pp(v(1.9, -5.8, 8.75 + zz)), pp(v(3.3, -4.95, 8.75)), pp(v(4.35, -3.7, 8.8))],
                &vec![lid; 4],
                false,
            ),
            0.08,
        ));
    }
    o.push(sub(Sphere(pp(v(1.95, -6.1, 8.75)), 0.3), 0.05));
    // right eye: empty socket
    o.push(sub(Cone(pp(v(-1.95, -6.8, 8.7)), pp(v(-1.75, -3.0, 8.6)), 1.35, 1.1), 0.25));
    // mouth
    let ring = linspace(0.0, 2.0 * PI, 25)
        .map(|a| pp(v(1.95 * a.cos(), -5.45 + 0.32 * a.cos().abs() * 2.0, 3.95 + 1.85 * a.sin())))
        .collect::<Vec<_>>();
    o.push(add(Tube::new(&ring, &vec![0.62; 25], false), 0.35));
    o.push(sub(Ellipsoid(pp(v(0.0, -5.0, 3.95)), v(1.75, 3.6, 1.65), rr), 0.2));
    // stump of the cobra
    o.push(add(
        Tube::new(&[pp(v(0.0, -5.0, 11.4)), pp(v(0.0, -6.2, 12.2)), pp(v(0.0, -5.9, 13.5))], &[0.75, 0.95, 0.8], false),
        0.25,
    ));
    o.push(sub(Cuboid(pp(v(0.2, -6.0, 14.4)), v(1.6, 1.6, 0.8), 0.0, rr * rot(12.0, 24.0, 0.0)), 0.08));
    // crack from the brow over the empty eye
    let pts = vec![
        pp(v(-3.3, -4.0, 13.6)),
        pp(v(-2.5, -5.4, 12.4)),
        pp(v(-3.0, -5.3, 11.2)),
        pp(v(-2.1, -5.9, 10.2)),
        pp(v(-2.4, -5.9, 9.2)),
    ];
    o.push(sub(Tube::new(&pts, &[0.32, 0.4, 0.36, 0.42, 0.4], false), 0.05));
    o.push(sub(
        Tube::new(
            &[pp(v(-2.6, -5.8, 7.8)), pp(v(-3.3, -5.2, 6.9)), pp(v(-2.8, -5.4, 5.9)), pp(v(-3.5, -4.6, 5.0))],
            &[0.4, 0.34, 0.32, 0.26],
            false,
        ),
        0.05,
    ));
    pp
}

/// First point going from p + d a to p + d b where the field turns solid, or None.
fn surface(f: &mut Field, p: V3, d: V3, a: f64, b: f64) -> Option<V3> {
    let at = |t: f64| p + d * t;
    let hit = linspace(a, b, 60).position(|t| f.sample(at(t)) < 0.0)?;
    (hit > 0).then(|| at(linspace(a, b, 60).nth(hit).unwrap_or(b)))
}

/// Smoothed outward direction of the surface at p.
fn normal(f: &mut Field, p: V3, e: f64) -> V3 {
    let mut g = V3::default();
    for i in 0..3 {
        let mut d = V3::default();
        d[i] = e;
        g[i] = f.sample(p + d).clamp(-2.0, 2.0) - f.sample(p - d).clamp(-2.0, 2.0);
    }
    g.unit()
}

/// One beetle, 10 s long, standing on point c of field f. wings: wing cases thrown open over spread wings.
fn scarab(cfg: &Cfg, f: &mut Field, c: V3, fwd: V3, up: V3, s: f64, wings: bool, phase: f64, legs: &[usize]) {
    let z = up.unit();
    let x = (fwd - z * fwd.dot(z)).unit();
    let rr = M3([x, z.cross(x), z]);
    let pp = |q: V3| c + rr * q * s;
    let mut o = Vec::new();
    let gr = cfg.pick(0.3, 0.0);
    let loc = move |p: V3| {
        let diam = v(p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        rr.inv(diam) / s
    };
    let ell = |x: f64, y: f64, z: f64, q: V3, r: V3| {
        let (a, b, e) = ((x - (q[0])) / r[0], (y - (q[1])) / r[1], (z - (q[2])) / r[2]);
        let k0 = (a * (a) + b * (b) + e * (e)).sqrt();
        k0 * (k0 - 1.0) / (((a / r[0]).powi(2) + (b / r[1]).powi(2) + (e / r[2]).powi(2)).sqrt() + (1e-06))
    };
    let cfg2 = *cfg;
    let body = move |p: V3| {
        let V3([x, y, z]) = loc(p);
        let mut case = ell(x, y, z, v(-1.6, 0.0, 1.3), v(3.5, 2.85, 2.35));
        if wings {
            // bare, ringed abdomen
            let _case = case + (x * (2.0 * PI) / 1.3).cos() * 0.18 + 0.25;
        } else {
            let seam = (-(y / cfg2.pick(0.26, 0.42)).powi(2)).exp() * 0.42;
            let lines = ((0.5 - (y.abs() * (2.0 * PI) / 0.95).cos() * 0.5) * (gr * 0.4)) * (((z - 0.9) / 0.6).clamp(0.0, 1.0));
            case = case + (seam + lines) * (((z - 0.8) / 0.5).clamp(0.0, 1.0));
        }
        let neck = ell(x, y, z, v(2.0, 0.0, 1.45), v(1.8, 2.7, 1.95));
        let joint = (-((x - 0.85 + (y * 0.09) * (y)) / 0.3).powi(2)).exp() * 0.35;
        let out = smin(case, neck, 0.15) + (if z > 0.6 { joint } else { 0.0 });
        let hd = ell(x, y, z, v(3.85, 0.0, 1.0), v(1.35, 1.6, 0.95));
        let th = y.atan2(x - 3.2);
        // rake along the front edge
        let hd = hd + ((x - 4.0) / 0.5).clamp(0.0, 1.0) * (0.2 * (th * cfg2.pick(9.0, 5.0)).cos());
        let out = smin(out, hd, 0.15);
        smax(out, -z - 0.7, 0.2) * s * 0.8
    };
    o.push(add(Func(body, c - V3::splat(6.2 * s), c + V3::splat(6.2 * s)), 0.08));
    for sd in [-1.0, 1.0] {
        o.push(add(Sphere(pp(v(3.6, sd * 1.35, 1.35)), 0.5 * s), 0.04));
    }
    let rl = cfg.pick(0.37, 0.54);
    let plan = vec![
        [v(2.4, 1.7, 1.2), v(3.6, 3.3, 1.6), v(5.2, 3.2, 0.0)],
        [v(0.4, 2.2, 1.0), v(0.5, 3.9, 1.6), v(-0.4, 4.9, 0.0)],
        [v(-1.4, 2.1, 0.9), v(-2.9, 3.6, 1.5), v(-4.7, 4.1, 0.0)],
    ];
    for sd in [-1.0, 1.0] {
        for i in legs.iter().copied() {
            let [a, mut b, mut e] = plan[i];
            // alternating tripod gait
            let swing =
                0.65 * (if modulo(i as f64 + (if sd > 0.0 { 1.0 } else { 0.0 }) + phase, 2.0) != 0.0 { 1.0 } else { -1.0 });
            b[0] += 0.5 * swing;
            e[0] += swing;
            let (a, b) = (pp(v(a[0], sd * a[1], a[2])), pp(v(b[0], sd * b[1], b[2])));
            let t = surface(f, pp(v(e[0], sd * e[1], 0.0)), z, 1.6 * s, -2.4 * s);
            let t = t.map_or(pp(v(e[0], sd * e[1], -0.5)), |t| t - z * 0.15);
            o.push(add(Cone(a, b, rl * 1.25, rl * 1.1), 0.08));
            o.push(add(Cone(b, t, rl * 1.12, rl), 0.05));
            if i == 0 {
                // digging spurs
                let m = (b + t) / 2.0;
                o.push(add(Cone(m, m + rr * v(0.5, sd * 0.95, 0.1) * s, rl, rl * 0.8), 0.05));
            }
        }
    }
    if wings {
        for sd in [-1.0, 1.0] {
            // wing case, lifted and turned out
            let qq = rr * rot(sd * 38.0, 34.0, sd * -28.0);
            let hinge = pp(v(0.5, sd * 1.2, 2.7));
            o.push(add(Ellipsoid(hinge + qq * v(-2.9, sd * 0.9, 0.2) * s, v(3.4, 1.7, cfg.pick(0.75, 0.95)) * s, qq), 0.1));
            // wing: a fan with veins
            let ww = rr * rot(sd * 24.0, 0.0, 0.0);
            let root = pp(v(-0.1, sd * 1.3, 2.2));
            let thh = cfg.pick(0.86, 1.25);
            let wing = move |p: V3| {
                let diam = v(p[0] - root[0], p[1] - root[1], p[2] - root[2]);
                let V3([a, b, e]) = ww.inv(diam);
                let b = b * sd;
                let ll = 8.6 * s / 0.62 * 0.72;
                let t = (b / ll).clamp(0.0, 1.0);
                let front = 0.9 + 1.4 * (PI * t * 0.8).sin();
                let back = -(0.9 + 3.6 * (PI * (t * 0.82 + 0.06).clamp(0.0, 1.0)).sin());
                let (wid, mid) = ((front - back) / 2.0, (front + back) / 2.0);
                let pl = ((a - mid) / wid).hypot(((b - 0.62 * ll) / (0.38 * ll)).clamp(0.0, 3.0)) - 1.0;
                let pl = (pl * wid.min(0.38 * ll)).max(-b - 0.4);
                let an = (a - 0.4).atan2(b + 1.2);
                let vein = 0.17 * (1.5 * (an * 13.0).cos()).clamp(-1.0, 1.0);
                let ed = (e - 0.045 * b.powi(2) * 0.4).abs() - thh / 2.0 - vein * 0.6;
                let (q1, q2) = (pl + 0.3, ed + 0.3);
                (q1.max(0.0).hypot(q2.max(0.0)) + q1.max(q2).min(0.0) - 0.3) * 0.75
            };
            o.push(add(Func(wing, root - V3::splat(10.5), root + V3::splat(10.5)), 0.2));
        }
    }
    f.apply_ops(&o);
}

fn skull(o: &mut Vec<Op>, c: V3, rr: M3, s: f64) {
    let pp = |q: V3| c + rr * q * s;
    o.push(add(Ellipsoid(pp(v(0.0, 0.5, 1.6)), v(1.75, 2.15, 1.75) * s, rr), 0.0));
    o.push(add(Cuboid(pp(v(0.0, -1.15, 0.5)), v(1.1, 0.85, 1.0) * s, 0.4 * s, rr), 0.4));
    for sx in [-1.0, 1.0] {
        o.push(add(Ellipsoid(pp(v(sx * 1.25, -0.9, 0.85)), v(0.5, 0.75, 0.4) * s, rr), 0.2));
        o.push(sub(Sphere(pp(v(sx * 0.75, -1.75, 1.35)), 0.56 * s), 0.08));
    }
    o.push(sub(Cone(pp(v(0.0, -2.2, 0.75)), pp(v(0.0, -1.5, 0.55)), 0.24 * s, 0.32 * s), 0.05));
    for i in -1..2 {
        o.push(sub(Cone(pp(v(i as f64 * 0.55, -2.4, -0.05)), pp(v(i as f64 * 0.55, -2.0, -0.6)), 0.12 * s, 0.12 * s), 0.03));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1095;
    let diam = 25.0;
    let (rr, hh, r_top) = base_dims(diam);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-rr - 0.3, -rr - 0.3, hh - 0.7), v(rr + 0.3, rr + 0.3, hh + 31.0), cfg.vox(VOX));
    // sand
    let n2 = Noise2::new(4.0, seed);
    let sand = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        let h = 1.0 + 0.3 * n2.at(x, y) + 2.6 * (-(((x + 2.0) / 7.5).powi(2) + ((y - 6.0) / 4.5).powi(2))).exp();
        let h = h + 1.2 * (-(((x - 0.5) / 4.0).powi(2) + ((y + 4.5) / 3.0).powi(2))).exp(); // spilled out of the mouth
        let h = h + 0.17 * (2.0 * PI * (y * 0.9 + 0.35 * x + 0.8 * n2.at(x * 0.6, y * 0.6)) / 1.7).sin();
        let h = h * ((r_top - r) / 1.8).clamp(0.0, 1.0).powf(0.6) + 0.25;
        ((p[2] - hh - h) * 0.75).max(r - r_top + 0.05)
    };
    let mut o = Vec::new();
    o.push(add(Func(sand, v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 5.5)), 0.0));
    let mm = rot(-7.0, 10.0, 10.0);
    let pp = pharaoh(cfg, &mut o, vv(-0.4, 1.7, 1.7), mm, seed);
    skull(&mut o, vv(7.0, -6.6, 1.1), rot(8.0, -10.0, 28.0), 0.95);
    f.apply_ops(&o);
    // scarabs
    let on = |f: &mut Field, origin: V3, d: V3, fwd: V3, s: f64, phase: f64| -> Result<()> {
        let p = f.surface_point(origin, d, 40.0).ok_or("no surface for a scarab")?;
        let up = normal(f, p, 0.9);
        scarab(cfg, f, p, fwd, up, s, false, phase, &[0, 1, 2]);
        Ok(())
    };
    let ll = |q: V3| mm * q;
    let head = |q: V3| pp(q);
    // out of the mouth and down the chin
    scarab(cfg, &mut f, head(v(0.0, -5.9, 3.0)), ll(v(0.1, -1.0, -0.35)), ll(v(0.0, -0.35, 1.0)), 0.5, false, 0.0, &[0]);
    on(&mut f, head(v(0.6, -2.6, 1.6)), ll(v(0.1, -1.0, -0.15)), ll(v(0.1, 0.0, -1.0)), 0.46, 1.0)?;
    // out of the eye socket
    scarab(cfg, &mut f, head(v(-1.9, -5.0, 7.95)), ll(v(-0.1, -1.0, 0.05)), ll(v(0.0, 0.05, 1.0)), 0.42, false, 0.0, &[]);
    // over the sand
    let ground = vec![
        (0.2, -9.3, v(-0.15, -1.0, 0.0), 0.52, 0.0),
        (-4.3, -8.0, v(-0.6, -0.8, 0.0), 0.52, 1.0),
        (3.3, -6.9, v(0.5, -0.8, 0.0), 0.46, 1.0),
        (-8.4, -4.4, v(-0.8, -0.6, 0.0), 0.5, 0.0),
        (9.0, -1.6, v(0.4, -0.9, 0.0), 0.48, 0.0),
        (8.6, 5.2, v(0.5, 0.85, 0.0), 0.5, 0.0),
        (-7.6, 6.4, v(-0.6, 0.8, 0.0), 0.52, 1.0),
        (0.6, 9.2, v(-0.9, 0.3, 0.0), 0.52, 0.0),
    ];
    for (x, y, d, s, ph) in ground.iter().copied() {
        on(&mut f, vv(x, y, -0.4), UP, d, s, ph)?;
    }
    on(&mut f, vv(7.0, -6.2, 1.5), UP, v(-0.3, 0.9, 0.0), 0.42, 1.0)?; // on the skull
    // over the headcloth, clear of the face
    on(&mut f, head(v(-5.8, 1.5, 3.6)), ll(v(-0.15, -1.0, 0.0)), ll(v(-0.1, 0.0, -1.0)), 0.5, 1.0)?;
    on(&mut f, head(v(5.4, 1.5, 5.6)), ll(v(0.25, -1.0, 0.0)), ll(v(-0.35, 0.0, 1.0)), 0.5, 0.0)?;
    on(&mut f, head(v(-3.8, 1.2, 8.0)), ll(v(-0.8, -0.5, 0.35)), ll(v(0.35, 0.1, 1.0)), 0.5, 1.0)?;
    on(&mut f, head(v(2.0, 2.0, 11.0)), ll(v(0.45, 1.0, 0.3)), ll(v(-0.2, 0.0, 1.0)), 0.5, 0.0)?;
    on(&mut f, head(v(-2.6, 2.0, 6.0)), ll(v(-0.15, 1.0, 0.0)), ll(v(-0.6, 0.0, 1.0)), 0.54, 1.0)?;
    on(&mut f, head(v(4.0, 2.0, 4.6)), ll(v(0.2, 1.0, 0.0)), ll(v(0.4, 0.0, -1.0)), 0.54, 0.0)?;
    // the one on the crown
    let p = f.surface_point(head(v(0.2, 0.0, 12.0)), ll(v(0.0, 0.0, 1.0)), 40.0).ok_or("no skin where p belongs")?;
    scarab(cfg, &mut f, p - UP * 0.25, v(-0.05, -1.0, 0.1), v(0.0, 0.1, 1.0), 0.66, true, 0.0, &[0, 1, 2]);
    if cfg.fdm {
        f.map(|_, d| d - 0.06); // everything grows a little
    }
    f.floor(hh - 0.6);
    f.map(|p, d| d.max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.05) - 0.85 * ((p[2] - hh - 0.4) / 1.5).clamp(0.0, 1.0)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    let top = f.d.iter().enumerate().filter(|(_, d)| **d < 0.0).map(|(i, _)| i % f.n[2]).max().unwrap_or(0);
    let fig_top = f.lo[2] + f.h * top as f64 - hh;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(one_piece(base.union(&f.to_solid()?))?, &[("fig_top", fig_top)])
}

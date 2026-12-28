//! Pazuzu, Medium, 25 mm base: the king of the wind demons of Mesopotamian myth (Assyria and Babylonia), who brings the
//! burning wind and the locusts, and whose image was hung up to drive off the demoness Lamashtu. He stands as the bronze
//! statuette in the Louvre does: right hand raised, left hand down, two pairs of wings spread, the scorpion's tail up.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::common::{arange, arclen, grain};
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::monster::num::interp3;
use crate::kits::monster::thunderbird;
use crate::kits::undead::spline;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cuboid, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const BRICK: f64 = 1.3;
const R_MAX: f64 = 12.15;
const WS: [f64; 4] = [0.0, 0.3, 0.66, 1.0];
/// A wing: its line, the direction and length of the flight feathers at `SPAN`, the radius of the arm at `WS`.
struct Wing {
    p: [V3; 4],
    v: [V3; 8],
    l: [f64; 8],
    r: [f64; 4],
}
const SPAN: [f64; 8] = [0.0, 0.15, 0.3, 0.5, 0.66, 0.78, 0.9, 1.0];
const UPPER: Wing = Wing {
    p: [v(1.9, 2.0, 21.6), v(5.2, 3.9, 23.6), v(6.7, 3.5, 28.0), v(8.0, 2.8, 31.0)],
    v: [
        v(0.45, 0.1, -0.9),
        v(0.55, 0.1, -0.85),
        v(0.72, 0.05, -0.7),
        v(0.93, 0.0, -0.38),
        v(1.0, 0.0, 0.12),
        v(0.88, 0.0, 0.45),
        v(0.66, 0.0, 0.75),
        v(0.3, 0.0, 0.95),
    ],
    l: [4.6, 5.2, 6.4, 6.6, 6.4, 6.6, 6.8, 6.6],
    r: [1.15, 0.95, 0.72, 0.5],
};
const LOWER: Wing = Wing {
    p: [v(1.5, 2.1, 17.6), v(4.7, 4.0, 18.2), v(7.6, 3.9, 16.0), v(9.4, 3.2, 13.2)],
    v: [
        v(0.02, 0.22, -1.0),
        v(0.02, 0.2, -1.0),
        v(0.04, 0.16, -1.0),
        v(0.1, 0.1, -1.0),
        v(0.16, 0.05, -1.0),
        v(0.2, 0.0, -1.0),
        v(0.28, 0.0, -0.95),
        v(0.42, 0.0, -0.9),
    ],
    l: [5.2, 6.0, 7.0, 7.8, 7.8, 7.4, 6.6, 5.4],
    r: [1.0, 0.85, 0.66, 0.48],
};

/// Sand in wind ripples, banked against the wall, and the courses of brick standing out of it.
fn ground(f: &mut Field, hh: f64, r_top: f64, seed: u64) {
    let mut rng = Rng::new(seed);
    let (n1, n2) = (Noise2::new(4.5, seed), Noise2::new(0.5, seed + 1));
    let sand = move |p: V3| {
        // ripples: long windward slope, short lee slope
        let s = (0.55 * p[0] + 0.95 * p[1] + 0.9 * n1.at(p[0], p[1])) / 1.45;
        let s = s - s.floor();
        let rip = if s < 0.68 { s / 0.68 } else { (1.0 - s) / 0.32 };
        let bank = 1.15 * (-((p[0] + 0.5).powi(2) / 38.0 + (p[1] - 3.5).powi(2) / 22.0)).exp();
        let h = 0.3 + 0.34 * rip * rip * (3.0 - 2.0 * rip) + bank + 0.14 * n1.at(p[0], p[1]) + 0.03 * n2.at(p[0], p[1]);
        let h = h * ((r_top + 0.1 - (p[0].powi(2) + p[1].powi(2)).sqrt()) / 1.6).clamp(0.0, 1.0).powf(0.7);
        ((p[2] - hh - h) * 0.75).max((p[0].powi(2) + p[1].powi(2)).sqrt() - r_top + 0.1)
    };
    f.add(Func(sand, v(-r_top, -r_top, hh - 1.0), v(r_top, r_top, hh + 3.0)), 0.0);
    let nz = Arc::new(Noise3::new(0.8, seed + 2));
    let aa = (-14.0_f64).to_radians();
    let (ux, uy) = (v(aa.cos(), aa.sin(), 0.0), v(-aa.sin(), aa.cos(), 0.0));
    // courses, bottom up: (row offset, [(position along the wall, across the wall)])
    let rows = [
        (
            0.0,
            vec![
                [-6.9, 0.0],
                [-3.7, 0.0],
                [-0.5, 0.0],
                [2.7, 0.0],
                [5.9, 0.0],
                [-5.3, 1.9],
                [-2.1, 1.9],
                [1.1, 1.9],
                [4.3, 1.9],
                [-3.8, -1.9],
                [-0.6, -1.9],
                [2.6, -1.9],
                [5.8, -1.9],
                [3.4, -3.7],
                [0.3, -3.7],
            ],
        ),
        (1.0, vec![[1.2, 0.0], [4.4, 0.0], [2.7, 1.9], [5.8, 1.9], [2.6, -1.9], [5.4, -1.9], [3.0, -3.6]]),
        (2.0, vec![[2.7, 0.1], [5.6, 0.2], [3.9, -1.75], [3.1, -3.3]]),
    ];
    for (lev, items) in &rows {
        for &[u, vv] in items {
            let c = ux * u + uy * (vv - 0.7) + v(rng.uniform(-0.1, 0.1), rng.uniform(-0.1, 0.1), hh + BRICK * (lev + 0.5) - 0.02);
            let [rx, ry] = [0; 2].map(|_| rng.uniform(-2.0, 2.0));
            let mm = rot(rx, ry, aa.to_degrees() + rng.uniform(-3.5, 3.5));
            let e = v(1.52, 0.88, BRICK / 2.0 + 0.03);
            if c[0].hypot(c[1]) > 9.3 {
                continue;
            }
            f.add(Displace(Cuboid(c, e, 0.2, mm), grain([(0.1, &nz)]), 0.1), 0.05);
        }
    }
    for [x, y, z, a, b] in [[-7.9, -4.6, 0.45, 40.0, 16.0], [8.6, -4.2, 0.4, -65.0, -14.0], [-1.6, 9.3, 0.6, 15.0, 20.0]] {
        // fallen bricks
        f.add(Displace(Cuboid(v(x, y, hh + z), v(1.45, 0.86, 0.62), 0.2, rot(b, 8.0, a)), grain([(0.1, &nz)]), 0.1), 0.08);
    }
}

/// A small clay amulet tablet, ruled and pressed with wedges. M: across, up, out.
fn tablet(cfg: &Cfg, f: &mut Field, c: V3, mm: M3) {
    let (hw, hh, ht) = (1.7, 2.2, cfg.pick(0.5, 0.6));
    let ww = |u: f64, vv: f64, w: f64| c + mm * v(u, vv, w);
    f.add(Cuboid(c, v(hw, hh, ht), 0.35, mm), 0.05);
    // its hanging lug
    f.add(limb(&[ww(-0.55, hh, 0.0), ww(0.0, hh + 0.5, 0.0), ww(0.55, hh, 0.0)], &[0.42, 0.45, 0.42], 4), 0.1);
    if cfg.fdm {
        for vv in [-1.2, -0.3, 0.6, 1.4] {
            f.sub(limb(&[ww(-hw + 0.4, vv, ht + 0.05), ww(hw - 0.4, vv, ht + 0.05)], &[0.18, 0.18], 2), 0.05);
        }
        return;
    }
    let mut rng = Rng::new(5);
    for vv in linspace(-1.65, 1.65, 5) {
        f.sub(limb(&[ww(-hw + 0.3, vv, ht + 0.03), ww(hw - 0.3, vv, ht + 0.03)], &[0.1, 0.1], 2), 0.03);
    }
    let lines: Vec<f64> = linspace(-1.65, 1.65, 5).collect();
    for vv in lines[..4].iter().map(|z| z + 0.41) {
        for u in arange(-1.15, 1.2, 0.55).collect::<Vec<_>>() {
            let a = rng.choice(&[-PI / 2.0, 0.0, -PI / 4.0]);
            let e = [0.2 * a.cos(), 0.2 * a.sin()];
            f.sub(limb(&[ww(u - e[0], vv - e[1], ht + 0.06), ww(u + e[0], vv + e[1], ht + 0.1)], &[0.2, 0.09], 2), 0.02);
        }
    }
}

/// A locust settled on whatever is at (x, y), heading az degrees from straight ahead.
fn locust(cfg: &Cfg, f: &mut Field, x: f64, y: f64, az: f64, s: f64) {
    let Some(tp) = f.surface_point(v(x, y, 2.4), v(0.0, 0.0, 1.0), 12.0) else { return };
    let mm = rot(0.0, 0.0, az);
    let ll = |a: f64, b: f64, c: f64| tp + mm * v(a, b, c) * s;
    let mut ops = vec![
        add(
            limb(
                &[ll(0.0, -1.25, 0.72), ll(0.0, -0.4, 0.75), ll(0.0, 0.9, 0.5), ll(0.0, 2.0, 0.38)],
                &[0.5 * s, 0.58 * s, 0.48 * s, 0.34 * s],
                4,
            ),
            0.05,
        ),
        add(Ellipsoid(ll(0.0, -1.5, 0.62), v(0.42, 0.36, 0.56) * s, mm), 0.06),
        add(Cuboid(ll(0.0, 0.1, 0.1), v(0.34, 1.0, 0.5) * s, 0.1, mm), 0.15),
    ];
    for o in [-1.0, 1.0] {
        // wing case leaping leg
        ops.push(add(Ellipsoid(ll(o * 0.2, 0.75, 0.8), v(0.26, 1.5, 0.34) * s, mm * rot(-6.0, 0.0, o * 3.0)), 0.04));
        ops.push(add(Sphere(ll(o * 0.36, -1.6, 0.8), 0.2 * s), 0.02));
        ops.push(add(limb(&[ll(o * 0.45, -0.1, 0.5), ll(o * 0.85, 1.2, 1.35)], &[0.34 * s, cfg.pick(0.32, 0.42)], 2), 0.05));
        ops.push(add(
            limb(&[ll(o * 0.85, 1.2, 1.35), ll(o * 0.8, 1.5, 0.0)], &[cfg.pick(0.33, 0.42), cfg.pick(0.32, 0.42)], 2),
            0.03,
        ));
        ops.push(add(limb(&[ll(o * 0.35, -0.8, 0.5), ll(o * 0.8, -1.1, 0.0)], &[0.32, 0.32], 2), 0.05));
    }
    f.apply_ops(&ops);
    if !cfg.fdm {
        f.sub(limb(&[ll(-0.6, -0.95, 0.8), ll(0.0, -0.85, 1.4), ll(0.6, -0.95, 0.8)], &vec![0.08; 3], 4), 0.03); // collar
    }
}

fn wing(cfg: &Cfg, f: &mut Field, sx: f64, hh: f64, w: &Wing, rng: &mut Rng) {
    let mm = v(sx, 1.0, 1.0);
    let line = spline(&w.p, 12);
    let ls = linspace(0.0, 1.0, line.len()).map(|t| interp(t, &[0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0], &WS)).collect::<Vec<_>>();
    let rad = |s: f64| interp(s, &WS, &w.r);
    let frame_at = |s: f64| {
        let p = interp3(s, &ls, &line);
        let nn = (v(0.1, -1.0, 0.0) * (1.0 - s) + v(-0.32, -0.95, 0.0) * s).unit(); // front face, cupped forward
        let d = interp3(s, &SPAN, &w.v);
        let d = (d - nn * d.dot(nn)).unit();
        let mut ll = interp(s, &SPAN, &w.l);
        while {
            let q = p + d * ll;
            q[0].hypot(q[1])
        } > R_MAX - 0.35
            && ll > 1.5
        {
            ll -= 0.1;
        }
        ((p + v(0.0, 0.0, hh)).zip(mm, |a, b| a * b), d.zip(mm, |a, b| a * b), nn.zip(mm, |a, b| a * b), ll)
    };
    let t = cfg.pick(0.36, 0.5);
    let fine = linspace(0.0, 1.0, 40).collect::<Vec<_>>();
    let mut ops = vec![add(
        Tube::new(
            &fine.iter().copied().map(|s| frame_at(s).0).collect::<Vec<_>>(),
            &fine.iter().copied().map(|s| rad(s)).collect::<Vec<_>>(),
            true,
        ),
        0.4,
    )];
    let ss = [linspace(0.06, 0.64, 9).collect::<Vec<_>>(), linspace(0.7, 1.0, 7).collect::<Vec<_>>()].concat();
    for (i, s) in ss.iter().copied().enumerate() {
        // secondaries, then slotted primaries
        let (p, d, nn, ll) = frame_at(s);
        let prim = i >= 9;
        let side = d.cross(nn) * sx;
        ops.push(add(
            thunderbird::feather(
                cfg,
                p,
                d,
                nn + side * 0.18,
                ll * (1.0 - rng.uniform(0.0, 0.04)),
                0.78,
                t,
                if prim { 0.45 } else { 0.25 },
                0.0,
                0.1,
                if prim { 3.2 } else { 5.0 },
            ),
            0.03,
        ));
    }
    for face in [1.0, -1.0] {
        // coverts, two rows on each face, then small ones laid round the leading edge
        for (frac, off, n, w) in [(0.55, 0.3, 14, 0.7), (0.32, 0.52, 16, 0.6)] {
            for j in 0..n {
                let s = 0.03 + 0.95 * (j as f64 + (if n == 16 { 0.5 } else { 0.0 })) / n as f64;
                let (p, d, nn, ll) = frame_at(s);
                let side = d.cross(nn) * sx;
                ops.push(add(
                    thunderbird::feather(
                        cfg,
                        p + nn * face * off - d * 0.1,
                        d - nn * face * 0.04,
                        nn * face + side * 0.14 * face,
                        ll * frac * rng.uniform(0.92, 1.05),
                        w,
                        cfg.pick(0.32, 0.36),
                        0.1,
                        0.0,
                        0.07,
                        4.0,
                    ),
                    0.04,
                ));
            }
        }
        for (u, n) in [(-0.4_f64, 11), (0.3, 12), (0.85, 11)] {
            for j in 0..n {
                let s = 0.03 + 0.95 * (j as f64 + (if n == 12 { 0.5 } else { 0.0 })) / n as f64;
                let (p, d, nn, _) = frame_at(s);
                let o = (nn * face * (1.0 - u * u).sqrt() - d * u).unit();
                ops.push(add(
                    thunderbird::feather(
                        cfg,
                        p + o * (rad(s) - 0.12),
                        d - o * d.dot(o) + o * 0.06,
                        o,
                        1.45,
                        0.58,
                        0.26,
                        -0.12,
                        0.0,
                        0.0,
                        2.6,
                    ),
                    0.05,
                ));
            }
        }
    }
    f.apply_ops(&ops);
}

/// An open clawed hand from the wrist w. fwd: along the fingers, nrm: out of the palm, side: +1 if the thumb lies along fwd x nrm.
fn hand(cfg: &Cfg, f: &mut Field, w: V3, fwd: V3, nrm: V3, side: f64, s: f64, curl: f64) {
    let fwd = fwd.unit();
    let nrm = (nrm - fwd * nrm.dot(fwd)).unit();
    let lat = fwd.cross(nrm) * side;
    let qq = |a: f64, b: f64, c: f64| w + (fwd * a + lat * b + nrm * c) * s;
    let r = cfg.pick(0.36, 0.46);
    let mut ops = vec![
        add(Ellipsoid(qq(1.0, 0.0, 0.0), v(1.15, 0.52, 1.25) * s, M3([lat, nrm, fwd])), 0.35),
        add(limb(&[qq(0.3, 0.5, 0.1), qq(0.95, 1.15, 0.25)], &[0.52 * s, 0.46 * s], 2), 0.25),
    ];
    for (i, [b, a0, ln, sp]) in
        [[0.86, 1.75, 1.0, 0.34], [0.3, 1.95, 1.12, 0.1], [-0.3, 1.9, 1.06, -0.14], [-0.84, 1.65, 0.9, -0.4]]
            .into_iter()
            .enumerate()
    {
        let k = curl * (0.8 + 0.25 * i as f64);
        let (p0, p1) = (qq(a0, b, 0.0), qq(a0 + 0.85 * ln, b + sp * 0.7, 0.02 - 0.12 * k));
        let (p2, p3) = (qq(a0 + 1.55 * ln, b + sp * 1.15, 0.5 * k), qq(a0 + 2.05 * ln, b + sp * 1.35, 1.25 * k));
        ops.push(add(limb(&[p0, p1, p2, p3], &[r * 1.12, r * 1.02, r * 0.95, r * 0.85], 4), 0.1));
        ops.push(add(Sphere(p1, r * 1.16), 0.08));
        ops.push(add(
            limb(
                &[p3, qq(a0 + 2.6 * ln, b + sp * 1.45, 1.75 * k), qq(a0 + 2.85 * ln, b + sp * 1.5, 2.6 * k)],
                &[r * 0.85, cfg.pick(0.31, 0.44), cfg.pick(0.25, 0.4)],
                4,
            ),
            0.03,
        ));
    }
    let t = vec![qq(0.95, 1.15, 0.25), qq(1.6, 1.75, 0.4), qq(2.15, 2.0, 0.6)];
    ops.push(add(limb(&t, &[r * 1.2, r * 1.05, r * 0.9], 4), 0.12));
    ops.push(add(
        limb(&[t[2], qq(2.6, 2.1, 0.95), qq(2.8, 2.1, 1.3)], &[r * 0.85, cfg.pick(0.31, 0.44), cfg.pick(0.25, 0.4)], 4),
        0.03,
    ));
    f.apply_ops(&ops);
}

/// An eagle's foot under the ankle an, the toes laid over whatever they stand on.
fn foot(cfg: &Cfg, f: &mut Field, hk: V3, an: V3, turn: f64) -> Result<()> {
    let g = f.surface_point(v(an[0], an[1] - 0.4, 2.4), v(0.0, 0.0, 1.0), an[2] - 2.0).ok_or("no skin where g belongs")?;
    let c = v(an[0], an[1] - 0.4, g[2] + 0.55);
    let mut ops = vec![add(limb(&[an, (an + c) / 2.0 + v(0.0, 0.1, 0.0), c], &[0.72, 0.7, 0.85], 4), 0.2)];
    if !cfg.fdm {
        // broad scutes down the shank
        let ax = (an - hk).unit();
        for q in linspace(0.05, 1.0, 6) {
            let m = hk + (an - hk) * q;
            ops.push(sub(
                limb(
                    &linspace(-1.5, 1.5, 7)
                        .map(|b| m + v(b.sin() * 0.78, -b.cos() * 0.78, 0.0) + ax * 0.2 * b.cos())
                        .collect::<Vec<_>>(),
                    &vec![0.1; 7],
                    2,
                ),
                0.06,
            ));
        }
    }
    for [a, ll] in [[-42.0, 2.1], [-4.0, 2.5], [34.0, 2.2], [178.0, 1.35]] {
        let b = (a + turn).to_radians();
        let d = v(b.sin(), -b.cos(), 0.0);
        let mut path = Vec::new();
        for q in [0.0, 0.5, 1.0] {
            let xy = c + d * ll * q;
            let tp = f.surface_point(v(xy[0], xy[1], 2.4), v(0.0, 0.0, 1.0), c[2] - 1.6);
            let z = tp.map_or(c[2] - 1.2, |tp| tp[2]);
            path.push(v(xy[0], xy[1], z.max(c[2] - 1.3) + [0.5, 0.52, 0.36][(q * 2.0) as usize]));
        }
        let e = path[path.len() - 1];
        ops.push(add(limb(&path, &[0.66, 0.56, 0.48], 4), 0.1));
        ops.push(add(Sphere(path[1], 0.64), 0.12));
        ops.push(add(Sphere(e, 0.55), 0.08));
        ops.push(add(
            limb(
                &[
                    e + v(0.0, 0.0, 0.05),
                    e + d * 0.65 + v(0.0, 0.0, 0.25),
                    e + d * 1.2 + v(0.0, 0.0, -0.12),
                    e + d * 1.35 + v(0.0, 0.0, -0.6),
                ],
                &[0.42, 0.38, cfg.pick(0.33, 0.45), cfg.pick(0.26, 0.42)],
                4,
            ),
            0.03,
        ));
        if !cfg.fdm {
            for q in linspace(0.2, 0.85, 4) {
                // scutes
                let mut m = path[0] + (path[2] - path[0]) * q;
                m[2] = interp(q, &[0.0, 0.5, 1.0], &path.iter().copied().map(|p| p[2]).collect::<Vec<_>>())
                    + interp(q, &[0.0, 0.5, 1.0], &[0.66, 0.6, 0.48]);
                let lt = v(d[1], -d[0], 0.0);
                ops.push(sub(
                    limb(
                        &[m + lt * 0.45 - v(0.0, 0.0, 0.18), m + v(0.0, 0.0, 0.03), m - lt * 0.45 - v(0.0, 0.0, 0.18)],
                        &vec![0.07; 3],
                        3,
                    ),
                    0.05,
                ));
            }
        }
    }
    f.apply_ops(&ops);
    Ok(())
}

fn tail(cfg: &Cfg, f: &mut Field, pp: impl Fn(f64, f64, f64) -> V3 + Copy) {
    let pts = spline(
        &[
            pp(0.0, 1.8, 14.6),
            pp(-0.2, 4.6, 12.6),
            pp(-0.7, 7.9, 13.2),
            pp(-1.1, 9.6, 16.4),
            pp(-1.1, 9.3, 20.2),
            pp(-0.6, 7.6, 23.2),
        ],
        10,
    );
    let s = arclen(&pts);
    let at = |q: f64| interp3(q * s[s.len() - 1], &s, &pts);
    f.add(limb(&[pp(0.0, 1.0, 15.2), at(0.0), at(0.1)], &[1.1, 1.05, 0.9], 4), 0.4);
    let n = 6;
    let (mut ops, mut cuts_) = (Vec::new(), Vec::new());
    for i in 0..n {
        // each segment narrow at its base, swelling to a flared rim
        let (a, b) = (at(0.06 + 0.94 * i as f64 / n as f64), at(0.06 + 0.94 * (i as f64 + 0.93) / n as f64));
        let r = 1.12 - 0.05 * i as f64;
        let m = at(0.06 + 0.94 * (i as f64 + 0.55) / n as f64);
        ops.push(add(limb(&[a, m, b], &[r * 0.66, r * 0.92, r * 0.98], 4), 0.06));
        let d = (b - a).unit();
        let lat = v(1.0, 0.0, 0.0) - d * d[0];
        let lat = lat.unit();
        let dor = d.cross(lat);
        let dor = if dor.dot(m - pp(0.0, 4.5, 19.0)) > 0.0 { dor } else { -dor };
        for [u, vv] in [[0.62, 0.78], [-0.62, 0.78], [1.0, 0.0], [-1.0, 0.0]] {
            // keels
            let o = (lat * u + dor * vv) * r * 0.86;
            ops.push(add(limb(&[a + o * 0.75, m + o, b + o * 1.06], &[0.16, 0.2, cfg.pick(0.24, 0.3)], 3), 0.08));
        }
        let groove = [a * 0.45 + b * 0.55 + dor * r * 1.08, b * 0.9 + a * 0.1 + dor * r * 1.08];
        cuts_.push(sub(limb(&groove, &[0.16, 0.16], 2), 0.12));
    }
    let (e, d) = (at(1.0), (at(1.0) - at(0.95)).unit());
    let vv = e + d * 1.25 + v(0.0, -0.15, 0.0);
    ops.push(add(Ellipsoid(vv, v(1.05, 1.1, 1.45), rot((-d[1]).atan2(d[2]).to_degrees(), 0.0, 0.0)), 0.15));
    ops.push(add(
        limb(
            &[
                vv + d * 0.7,
                vv + d * 1.7 + v(0.0, -0.3, -0.1),
                vv + d * 2.0 + v(0.0, -1.3, -0.9),
                vv + d * 1.6 + v(0.0, -1.9, -1.9),
            ],
            &[0.75, 0.5, cfg.pick(0.34, 0.48), cfg.pick(0.28, 0.42)],
            6,
        ),
        0.12,
    ));
    ops.extend(cuts_);
    f.apply_ops(&ops);
}

fn head(cfg: &Cfg, f: &mut Field, hc: V3, hm: M3, s: f64, rng: &mut Rng) {
    let ll = |x: f64, y: f64, z: f64| hc + hm * v(x, y, z) * s;
    let ee = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(ll(q[0], q[1], q[2]), rad * s, rr.map_or(hm, |rr| hm * rr));
    let tt = |pts: &[V3], rs: &[f64], n: usize| {
        limb(
            &pts.iter().copied().map(|q| ll(q[0], q[1], q[2])).collect::<Vec<_>>(),
            &rs.iter().copied().map(|r| r * s).collect::<Vec<_>>(),
            n,
        )
    };
    let piv = v(0.0, -0.1, -0.55);
    let rj = rot(27.0, 0.0, 0.0);
    let jt = |x: f64, y: f64, z: f64| piv + rj * (v(x, y, z) - piv);
    // tongue
    let mut ops = vec![
        add(ee(v(0.0, 0.25, 0.3), v(1.3, 1.35, 1.25), None), 0.4),
        add(ee(v(0.0, -0.65, 0.75), v(1.05, 0.6, 0.55), None), 0.4),
        add(ee(v(0.0, -1.35, -0.02), v(0.72, 1.05, 0.62), None), 0.35),
        sub(ee(v(0.0, -1.6, -0.98), v(0.72, 1.25, 0.42), Some(rot(12.0, 0.0, 0.0))), 0.12),
        add(ee(jt(0.0, -1.0, -0.98), v(0.8, 1.15, 0.34), Some(rj)), 0.3),
        add(ee(jt(0.0, -1.8, -0.95), v(0.52, 0.42, 0.4), Some(rj)), 0.2),
        sub(ee(jt(0.0, -1.2, -0.58), v(0.5, 1.0, 0.24), Some(rj)), 0.1),
        add(tt(&[jt(0.0, -0.3, -0.66), jt(0.0, -1.1, -0.62), jt(0.0, -1.7, -0.52)], &[0.34, 0.32, 0.24], 4), 0.05),
    ];
    for x in [-1.0, 1.0] {
        // cheek square flews
        ops.push(add(ee(v(x * 0.9, -0.55, -0.3), v(0.5, 0.75, 0.55), None), 0.4));
        ops.push(add(ee(v(x * 0.45, -1.95, -0.26), v(0.52, 0.55, 0.42), None), 0.15));
        ops.push(add(ee(v(x * 0.3, -2.4, 0.2), v(0.34, 0.24, 0.26), None), 0.1));
    }
    ops.push(add(ee(v(0.0, -2.45, 0.28), v(0.34, 0.26, 0.26), None), 0.1));
    ops.push(sub(tt(&[v(0.0, -2.66, 0.05), v(0.0, -2.55, -0.45)], &[0.06, 0.06], 2), 0.04));
    for x in [-1.0, 1.0] {
        // the bulging eye and its lids brow, flaring lips fangs
        ops.push(sub(ee(v(x * 0.34, -2.66, 0.16), v(0.15, 0.14, 0.11), None), 0.04));
        ops.push(sub(ee(v(x * 0.72, -1.2, 0.55), v(0.52, 0.42, 0.42), None), 0.12));
        ops.push(add(Sphere(ll(x * 0.7, -0.98, 0.52), 0.47 * s), 0.02));
        ops.push(add(
            tt(
                &[v(x * 0.22, -1.38, 0.5), v(x * 0.45, -1.42, 0.86), v(x * 0.95, -1.2, 0.86), v(x * 1.22, -0.8, 0.5)],
                &[0.12, 0.13, 0.13, 0.12],
                4,
            ),
            0.05,
        ));
        ops.push(add(
            tt(
                &[v(x * 0.22, -1.38, 0.46), v(x * 0.5, -1.42, 0.16), v(x * 0.95, -1.2, 0.14), v(x * 1.22, -0.8, 0.46)],
                &[0.12, 0.13, 0.13, 0.12],
                4,
            ),
            0.05,
        ));
        ops.push(add(
            tt(
                &[v(x * 0.14, -1.52, 0.72), v(x * 0.5, -1.36, 1.02), v(x * 1.0, -1.05, 1.2), v(x * 1.38, -0.6, 1.34)],
                &[0.17, 0.27, 0.27, cfg.pick(0.16, 0.26)],
                4,
            ),
            0.3,
        ));
        ops.push(add(
            tt(
                &[v(x * 0.62, -2.2, -0.42), v(x * 0.86, -1.6, -0.52), v(x * 0.96, -0.95, -0.6), v(x * 0.86, -0.7, -1.05)],
                &[0.15, 0.16, 0.16, 0.14],
                4,
            ),
            0.06,
        ));
        ops.push(add(
            tt(&[jt(x * 0.62, -0.8, -0.68), jt(x * 0.55, -1.45, -0.66), jt(x * 0.3, -1.98, -0.68)], &[0.15, 0.15, 0.14], 4),
            0.06,
        ));
        ops.push(add(
            tt(
                &[v(x * 0.42, -2.12, -0.5), v(x * 0.42, -2.2, -0.88), v(x * 0.38, -2.12, -1.14)],
                &[0.21, 0.2, cfg.pick(0.15, 0.24)],
                4,
            ),
            0.03,
        ));
        ops.push(add(
            tt(
                &[jt(x * 0.38, -1.86, -0.72), jt(x * 0.4, -1.95, -0.36), jt(x * 0.37, -1.9, -0.1)],
                &[0.21, 0.2, cfg.pick(0.15, 0.24)],
                4,
            ),
            0.03,
        ));
        if !cfg.fdm {
            for j in 0..3 {
                ops.push(add(
                    tt(&[v(x * 0.56, -1.8 + 0.3 * j as f64, -0.5), v(x * 0.56, -1.8 + 0.3 * j as f64, -0.8)], &[0.14, 0.09], 2),
                    0.02,
                ));
            }
        }
    }
    for j in 0..4 {
        ops.push(add(Sphere(ll((j as f64 - 1.5) * 0.16, -2.24, -0.6), 0.13 * s), 0.02));
    }
    f.apply_ops(&ops);
    let mut det = Vec::new();
    if !cfg.fdm {
        // folds of the snarl, laid on the surface: three round each cheek, three over the muzzle
        let mut fold = |o: V3, dirs: &[V3], r: f64| {
            let q = dirs.iter().copied().map(|d| f.surface_point(ll(o[0], o[1], o[2]), hm * d, 2.2 * s)).collect::<Vec<_>>();
            let q = q.into_iter().flatten().collect::<Vec<_>>();
            if q.len() > 2 {
                det.push(sub(limb(&q, &[[vec![r * 0.6], vec![r; q.len() - 2]].concat(), vec![r * 0.6]].concat(), 4), 0.1));
            }
        };
        for x in [-1.0, 1.0] {
            for j in 0..3 {
                fold(
                    v(0.0, -0.75 + 0.3 * j as f64, -0.1),
                    &[
                        v(x, -0.55 + 0.12 * j as f64, 0.12),
                        v(x, -0.42 + 0.12 * j as f64, -0.05),
                        v(x, -0.36 + 0.12 * j as f64, -0.25),
                        v(x, -0.36 + 0.12 * j as f64, -0.42),
                    ],
                    0.13,
                );
            }
        }
        for j in 0..3 {
            fold(
                v(0.0, -1.5 - 0.25 * j as f64, 0.0),
                &[v(-0.8, -0.1, 0.8), v(-0.4, -0.15, 1.0), v(0.0, -0.2, 1.0), v(0.4, -0.15, 1.0), v(0.8, -0.1, 0.8)],
                0.12,
            );
        }
    }
    for x in [-1.0, 1.0] {
        det.push(sub(Sphere(ll(x * 0.8, -1.44, 0.54), 0.14 * s), 0.02)); // pupil
        let (b0, tip) = (ll(x * 1.2, 0.1, 0.05), ll(x * 1.62, 0.45, 0.72)); // a man's ear, standing out
        let opn = hm * v(x * 0.55, -0.85, 0.0).unit();
        let t = cfg.pick(0.62, 1.05);
        det.push(add(FlatCone::new(b0, tip, 0.42 * s, 0.52 * s, t, opn.cross(tip - b0)).rounded(0.25), 0.15));
        det.push(sub(Ellipsoid(tip - (tip - b0) * 0.2 + opn * (t * 0.5 + 0.08), v(0.42, 0.42, 0.42), M3::ID), 0.08));
        det.push(add(Sphere(b0 + opn * 0.2, 0.36), 0.1));
        // gazelle horns: up, back and out, then forward at the tip, ringed with growth ridges
        let h = spline(
            &[
                ll(x * 0.52, -0.1, 1.25),
                ll(x * 0.72, 0.15, 2.4),
                ll(x * 1.05, 0.85, 3.7),
                ll(x * 1.1, 1.35, 4.9),
                ll(x * 0.9, 1.25, 5.8),
            ],
            8,
        );
        let rr = linspace(0.0, 1.0, h.len())
            .map(|t| interp(t, &[0.0, 0.7, 1.0], &[0.66, 0.46, cfg.pick(0.31, 0.45)]))
            .collect::<Vec<_>>();
        det.push(add(Tube::new(&h, &rr, true), 0.1));
        det.push(add(Sphere(h[0], 0.82), 0.25));
        for i in (3..25).step_by(if !cfg.fdm { 2 } else { 4 }) {
            det.push(add(Ring(h[i], (h[i + 1] - h[i - 1]).unit(), rr[i] - 0.02, cfg.pick(0.15, 0.22)), 0.06));
        }
    }
    let lock = |p: V3, d: V3, b: V3, ln: f64, r: f64| {
        limb(
            &[p - d * 0.4, p + d * ln * 0.35 + b * 0.1, p + d * ln * 0.72 + b * 0.5, p + d * ln + b],
            &[r, r * 1.05, r * 0.8, cfg.pick(0.32, 0.45)],
            4,
        )
    };
    for (row, (y, z, ln, n)) in [(-0.75, -1.1, 2.0, 5), (-1.25, -1.15, 2.3, 5), (-1.75, -1.15, 2.1, 4)].into_iter().enumerate() {
        // beard
        for j in 0..n {
            let q = (j as f64 - (n as f64 - 1.0) / 2.0) / ((n as f64 - 1.0) / 2.0);
            let p = {
                let q = jt(q * (0.78 - 0.14 * row as f64), y + 0.1 * q.abs(), z);
                ll(q[0], q[1], q[2])
            };
            det.push(add(
                lock(p, (hm * v(0.25 * q, -0.05 - 0.12 * row as f64, -1.0)).unit(), v(0.35, 0.1, 0.0), ln - 0.5 * q.abs(), 0.44),
                0.05,
            ));
        }
    }
    for (i, [z, ln]) in [[-0.75_f64, 2.0], [-0.1, 2.0], [0.6, 2.0], [1.15, 2.0]].into_iter().enumerate() {
        // hair swept back off the skull
        for j in 0..9 {
            let a = (-76.0 + 19.0 * j as f64 + (if i % 2 == 1 { 9.0 } else { 0.0 })).to_radians();
            let rho = (1.0 - ((z - 0.3) / 1.3).powi(2)).max(0.05).sqrt() * 1.3;
            let p = ll(rho * a.sin(), 0.25 + rho * a.cos(), z);
            if a > 1.45 {
                continue;
            }
            det.push(add(
                lock(p, (hm * v(0.45 * a.sin(), 0.5, -0.85)).unit(), v(0.25, 0.45, 0.1), ln * rng.uniform(0.85, 1.1), 0.44),
                0.06,
            ));
        }
    }
    f.apply_ops(&det);
}

fn body_ops(pp: impl Fn(f64, f64, f64) -> V3 + Copy) -> Vec<Op> {
    // rib cage
    let mut ops = vec![
        add(Ellipsoid(pp(0.0, 0.2, 20.6), v(2.9, 2.05, 3.0), rot(6.0, 0.0, 0.0)), 0.0),
        add(limb(&[pp(0.0, 0.5, 14.9), pp(0.0, 0.45, 16.6), pp(0.0, 0.2, 18.4)], &[1.95, 1.62, 1.8], 6), 0.8),
        add(Ellipsoid(pp(0.0, 0.7, 14.9), v(2.45, 1.75, 1.6), M3::ID), 0.7),
        add(limb(&[pp(0.0, 0.6, 22.6), pp(0.0, 0.1, 24.0), pp(0.0, -0.6, 25.4)], &[1.5, 1.25, 1.2], 6), 0.7),
    ];
    for x in [-1.0, 1.0] {
        // trapezius breast collarbone latissimus
        ops.push(add(limb(&[pp(x * 0.9, 1.0, 23.8), pp(x * 2.6, 0.8, 23.1), pp(x * 3.5, 0.3, 22.6)], &[0.8, 0.95, 1.1], 6), 0.6));
        ops.push(add(Ellipsoid(pp(x * 1.4, -1.45, 21.6), v(1.65, 0.6, 1.0), rot(14.0, 0.0, x * -14.0)), 0.6));
        ops.push(add(
            limb(&[pp(x * 0.35, -1.65, 22.9), pp(x * 1.8, -1.35, 23.15), pp(x * 3.2, -0.3, 23.3)], &[0.32, 0.32, 0.32], 6),
            0.2,
        ));
        ops.push(add(Ellipsoid(pp(x * 2.1, 1.5, 21.0), v(1.3, 0.8, 2.0), rot(0.0, x * 14.0, 0.0)), 0.5));
        ops.push(add(Ellipsoid(pp(x * 1.15, 2.05, 14.4), v(1.25, 1.1, 1.35), M3::ID), 0.4));
        for i in 0..3 {
            // belly
            ops.push(add(
                Ellipsoid(pp(x * 0.58, -1.42 + 0.12 * i as f64, 18.6 - 1.15 * i as f64), v(0.62, 0.3, 0.62), M3::ID),
                0.35,
            ));
        }
        for i in 0..4 {
            // ribs
            let z = 19.9 - 0.72 * i as f64;
            let k = [1.0, 0.97, 0.9, 0.8][i]; // the cage narrows to the waist: keep the ribs seated in it
            ops.push(add(
                limb(
                    &[
                        pp(x * (1.0 + 0.12 * i as f64) * k, (-1.62 + 0.1 * i as f64) * k, z - 0.15),
                        pp(x * 2.05 * k, -1.15 * k, z + 0.1),
                        pp(x * 2.6 * k, -0.1, z + 0.75),
                    ],
                    &[0.2, 0.3, 0.24],
                    6,
                ),
                0.45,
            ));
        }
    }
    ops
}

fn leg_ops([hp, kn, hk, an]: [V3; 4], sx: f64) -> Vec<Op> {
    let d = (kn - hp).unit();
    let fw = (v(0.0, -1.0, 0.0) + d * d[1]).unit();
    let c = (hk - kn).unit();
    let bk = (v(0.0, 1.0, 0.0) - c * c[1]).unit();
    let ot = v(sx * 1.0, 0.0, 0.0);
    vec![
        add(limb(&[hp, (hp + kn) / 2.0, kn], &[1.95, 1.65, 1.1], 6), 0.7),
        add(
            limb(
                &[hp + fw * 0.7 + ot * 0.4, (hp + kn) / 2.0 + fw * 0.75 + ot * 0.45, kn + fw * 0.2 - d * 0.7 + ot * 0.4],
                &[0.9, 1.0, 0.55],
                6,
            ),
            0.3,
        ),
        add(limb(&[(hp + kn) / 2.0 + fw * 0.5 - ot * 0.4, kn - d * 0.8 - ot * 0.55 + fw * 0.1], &[0.75, 0.6], 3), 0.25),
        add(Ellipsoid(kn + fw * 0.6, v(0.75, 0.6, 0.8), M3::ID), 0.25),
        add(limb(&[kn, (kn + hk) / 2.0, hk], &[1.05, 0.92, 0.68], 6), 0.35),
        add(limb(&[kn + c * 0.6 + bk * 0.4, kn + c * 1.8 + bk * 0.65, hk - c * 0.9 + bk * 0.15], &[0.7, 0.88, 0.4], 6), 0.3),
        add(Sphere(hk + bk * 0.12, 0.76), 0.15),
        add(limb(&[hk, an], &[0.68, 0.7], 2), 0.15),
    ]
}

fn arm_ops([sh, el, wr]: [V3; 3], sx: f64) -> Vec<Op> {
    let (u, vv) = ((el - sh).unit(), (wr - el).unit());
    let b = (vv - u * u.dot(vv)).unit(); // toward the inside of the elbow
    vec![
        add(Ellipsoid(sh + v(sx * 0.25, 0.0, -0.2), v(1.35, 1.3, 1.5), rot(0.0, sx * -15.0, 0.0)), 0.5),
        add(limb(&[sh, (sh + el) / 2.0, el], &[1.05, 0.9, 0.78], 6), 0.35),
        add(
            limb(
                &[sh + u * 1.0 + b * 0.35, (sh + el) / 2.0 + u * 0.3 + b * 0.55, el - u * 0.4 + b * 0.2],
                &[0.55, 0.78, 0.45],
                6,
            ),
            0.2,
        ),
        add(limb(&[sh + u * 0.8 - b * 0.4, (sh + el) / 2.0 - b * 0.42, el - b * 0.15], &[0.6, 0.66, 0.42], 6), 0.2),
        add(Sphere(el - b * 0.25 - vv * 0.15, 0.68), 0.15),
        add(limb(&[el, el + vv * 1.3, wr], &[0.8, 0.98, 0.58], 6), 0.25),
    ]
}

/// A rolled girdle low on the hips and a fringed cloth, blown to his left.
fn girdle(cfg: &Cfg, f: &mut Field, b: &Field, pp: impl Fn(f64, f64, f64) -> V3 + Copy) {
    let mut ring = Vec::new();
    for a in linspace(0.0, 2.0 * PI, 33) {
        let z = 16.2 + 0.4 * a.sin(); // lower in front
        let p = b.surface_point(pp(0.0, 0.5, z), v(a.cos(), a.sin(), 0.0), 3.1);
        ring.push(p.map_or(pp(2.3 * a.cos(), 0.5 + 1.8 * a.sin(), z), |p| p));
    }
    let o = pp(0.0, 0.5, 0.0);
    for q in &mut ring {
        *q = v(o[0] + (q[0] - o[0]) * 0.98, o[1] + (q[1] - o[1]) * 0.98, q[2]);
    }
    f.add(Tube::new(&ring, &vec![0.5; ring.len()], true), 0.06);
    if !cfg.fdm {
        for i in 0..32 {
            // its twist
            let (t, o) = (
                (ring[(i + 1) % 32] - ring[i]).unit(),
                (ring[i] - pp(0.0, 0.5, 15.7)).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit(),
            );
            f.sub(
                limb(
                    &[
                        ring[i] + o * 0.42 + v(0.0, 0.0, 0.42) - t * 0.2,
                        ring[i] + o * 0.6,
                        ring[i] + o * 0.42 - v(0.0, 0.0, 0.42) + t * 0.2,
                    ],
                    &vec![0.08; 3],
                    3,
                ),
                0.05,
            );
        }
    }
    let (y0, n) = (-1.75, 7);
    for j in 0..n {
        // the cloth: strips side by side, a hem, a fringe
        let u = (j as f64 - (n as f64 - 1.0) / 2.0) * 0.52;
        let sw = 0.3 * (j as f64 * 1.9).sin();
        let q = vec![
            pp(u, y0 + 0.3 + 0.05 * u * u, 15.7),
            pp(u * 1.05 + 0.15, y0 - 0.55 + sw * 0.3, 13.6),
            pp(u * 1.12 + 0.7, y0 - 0.65 + sw, 11.9),
            pp(u * 1.2 + 1.55, y0 - 1.2 + sw, 10.5),
        ];
        f.add(limb(&q, &[0.42, 0.45, 0.46, 0.46], 5), 0.12);
        f.add(Sphere(q[q.len() - 1], 0.54), 0.05);
        f.add(
            limb(
                &[q[q.len() - 1], q[q.len() - 1] + v(0.35, -0.1, -0.7), q[q.len() - 1] + v(0.85, -0.2, -1.3)],
                &[0.36, 0.38, cfg.pick(0.33, 0.42)],
                3,
            ),
            0.04,
        );
    }
    f.add(Sphere(pp(0.1, -1.75, 15.8), 0.7), 0.08); // knot
}

/// Where scales are wanted.
type Keep = Box<dyn Fn(V3) -> bool>;

/// Overlapping scales laid over the form b: segs = [(a, b, radius, flow, keep)].
fn scales(cfg: &Cfg, f: &mut Field, b: &Field, segs: &[(V3, V3, f64, V3, Keep)], rng: &mut Rng) {
    let (ll, w) = (cfg.pick(1.05, 1.4), cfg.pick(0.48, 0.66));
    for &(a0, a1, rad, flow, ref keep) in segs {
        let aa = (a1 - a0).unit();
        let u = aa.cross(if aa[2].abs() < 0.9 { v(0.31, 0.2, 0.93) } else { v(1.0, 0.0, 0.0) }).unit();
        let vv = aa.cross(u);
        let n = (((a1 - a0).len() / (ll * 0.62)) as usize).max(1);
        let m = ((2.0 * PI * rad / (w * 1.75)) as usize).max(6);
        for i in (0..=n).rev() {
            let o = a0 + (a1 - a0) * i as f64 / n as f64;
            for j in 0..m {
                let t = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / m as f64;
                let Some(p) = b.surface_point(o, u * t.cos() + vv * t.sin(), rad * 1.7) else { continue };
                if !keep(p) {
                    continue;
                }
                let g = thunderbird::grad(b, p, 0.35);
                let fl = flow - g * flow.dot(g);
                if fl.len() < 0.3 {
                    continue;
                }
                let d = (fl.unit() + g * 0.16).unit(); // a thick-lipped scale, its free edge standing off the hide
                let nn = (g - d * g.dot(d)).unit();
                f.add(
                    Ellipsoid(
                        p + d * ll * 0.1 - nn * 0.05,
                        v(w, ll * 0.56 * rng.uniform(0.94, 1.06), 0.2),
                        M3([d.cross(nn), d, nn]),
                    ),
                    0.03,
                );
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 9191;
    let (rr, hh, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let h = cfg.vox(cfg.pick(0.086, 0.1));
    let mut f = Field::new(v(-rr, -rr, hh - 0.6), v(rr, rr, hh + 39.0), h);
    ground(&mut f, hh, r_top, seed);
    let out = v(-0.35, -0.8, 0.55).unit();
    let up = (v(0.0, 0.0, 1.0) - out * out[2]).unit();
    let (a, acr) = (12.0_f64.to_radians(), up.cross(out));
    tablet(cfg, &mut f, pp(-4.6, -6.3, 1.75), M3([acr * a.cos() + up * a.sin(), up * a.cos() - acr * a.sin(), out]));
    // the body, also alone in b, on which scales and girdle are laid
    let mut b = Field::new(v(-9.5, -7.0, hh + 2.0), v(9.5, 5.0, hh + 27.0), cfg.vox(0.2));
    let legs = [
        (-1.0, [pp(-1.45, 0.7, 14.3), pp(-2.9, -0.9, 9.2), pp(-3.0, 1.9, 5.0), pp(-3.2, 0.6, 2.7)]),
        (1.0, [pp(1.45, 0.5, 14.3), pp(3.3, -3.5, 11.3), pp(3.6, -1.7, 7.4), pp(3.8, -2.9, 5.2)]),
    ];
    let arms = [
        (-1.0, [pp(-3.6, 0.2, 22.5), pp(-6.5, -1.9, 20.0), pp(-7.5, -4.2, 23.6)]),
        (1.0, [pp(3.6, 0.2, 22.5), pp(5.9, 0.0, 18.4), pp(6.9, -2.9, 16.0)]),
    ];
    let mut ops = body_ops(pp);
    for (sx, j) in legs {
        ops.extend(leg_ops(j, sx));
    }
    for (sx, j) in arms {
        ops.extend(arm_ops(j, sx));
    }
    b.apply_ops(&ops);
    f.apply_ops(&ops);
    for (sx, [_, _, hk, an]) in legs {
        foot(cfg, &mut f, hk, an, if sx < 0.0 { -6.0 } else { 10.0 })?;
    }
    for ww in [&LOWER, &UPPER] {
        for sx in [-1.0, 1.0] {
            wing(cfg, &mut f, sx, hh, ww, &mut rng);
        }
    }
    tail(cfg, &mut f, pp);
    let dn = v(0.0, 0.0, -1.0);
    let mut segs: Vec<(V3, V3, f64, V3, Keep)> = vec![(
        pp(0.0, 0.4, 16.2),
        pp(0.0, 0.3, 23.0),
        2.9,
        dn,
        Box::new(move |q: V3| q[1] > -0.1 || (q[1] > 0.55 * (2.6 - q[0].abs()) - 1.0 && q[0].abs() > 2.5)),
    )];
    for (sx, [hp, kn, hk, _]) in legs {
        let o = (kn - hp).unit();
        segs.push((hp - o * 0.4, kn - o * 0.6, 1.9, o, Box::new(move |q: V3| q[2] < hh + 15.2 && q[0] * sx > 0.2)));
        segs.push((kn + (hk - kn).unit() * 0.8, hk, 1.2, (hk - kn).unit(), Box::new(move |q: V3| q[2] > hk[2] + 0.5)));
    }
    for (sx, [sh, el, wr]) in arms {
        segs.push((
            sh - v(0.0, 0.0, 0.2),
            el - (el - sh).unit() * 0.4,
            1.35,
            (el - sh).unit(),
            Box::new(move |q: V3| q[0] * sx > 3.2 || q[1] > 0.4),
        ));
        segs.push((
            el + (wr - el).unit() * 0.5,
            wr - (wr - el).unit() * 0.3,
            0.95,
            (wr - el).unit(),
            Box::new(move |_: V3| true),
        ));
    }
    scales(cfg, &mut f, &b, &segs, &mut rng);
    girdle(cfg, &mut f, &b, pp);
    hand(cfg, &mut f, arms[0].1[2], v(-0.05, -0.2, 1.0), v(0.1, -1.0, -0.1), 1.0, 0.98, 0.35); // raised, palm out
    hand(cfg, &mut f, arms[1].1[2], v(0.15, -0.45, -1.0), v(-0.3, 0.9, -0.3), 1.0, 0.98, 0.45); // held down
    let (hc, s) = (pp(0.0, -1.0, 26.6), 1.5);
    let hm = rot(5.0, 0.0, -10.0);
    head(cfg, &mut f, hc, hm, s, &mut rng);
    for [x, y, az, q] in [[6.3, -7.0, 35.0, 1.05], [-7.6, 1.4, -120.0, 1.0], [5.9, 6.9, 160.0, 1.0]] {
        locust(cfg, &mut f, x, y, az, q);
    }
    if cfg.fdm {
        f.map(|_, d| d.clamp(-1.0, 1.0));
        f.blur(0.9); // round the knife edges a 0.4 mm nozzle cannot draw
        f.map(|_, d| d - 0.09);
    }
    f.floor(hh - 0.5);
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (if p[2] < hh + 2.5 { r_top - 0.1 } else { rr - 0.05 })));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    let head_top = hc[2] + 1.55 * s - hh;
    let mut res = bevel_base(25.0, cfg);
    for q in f.to_solid()?.simplify(0.01).decompose() {
        if q.bounding_box().is_some_and(|b| b.min()[2] < hh - 0.05) {
            res = res.union(&q);
        }
    }
    figure(res, &[("head_top", head_top)])
}

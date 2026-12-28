//! Vodyanoy, Medium, 25 mm base: the old man of the water from Slavic folklore, enthroned on a sunken log in his
//! mill-pond, one webbed palm pressing down the upturned pot in which he keeps a drowned soul.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::V3;
use crate::geom::basis;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::smoothstep;
use crate::geom::v;
use crate::kits::common;
use crate::kits::limbs;
use crate::kits::sea::Fall;
use crate::kits::sea::Web;
use crate::kits::sea::drape;
use crate::kits::sea::strand;
use crate::kits::sea::web;
use crate::noise::Noise2;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::add;
use crate::sdf::smax;
use crate::sdf::smin;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// pond level above the base top
const WATER: f64 = 1.0;
/// ends (above the base top), radius
const LOG: (V3, V3, f64) = (v(-9.5, 3.3, 1.7), v(9.3, 2.0, 2.1), 2.15);
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    head_top: f64,
}

/// The sizes of a webbed hand or foot, l long (`_web` with its defaults for the sheet and the bones).
fn paw(l: f64, spread: f64, heel: f64, curl: f64, sheet: f64, bone: f64, under: f64) -> Web {
    Web { length: l, fingers: 4, spread, heel, curl, sheet, under, bone }
}

/// Water, ripples and mud bank as one height field above the base top.
struct Land {
    rr: f64,
    n1: Noise2,
    n2: Noise2,
    n3: Noise2,
}

impl Land {
    fn new(r_top: f64, seed: u64) -> Land {
        Land { rr: r_top - 0.25, n1: Noise2::new(3.0, seed), n2: Noise2::new(0.9, seed + 1), n3: Noise2::new(2.0, seed + 2) }
    }
    fn top(&self, x: f64, y: f64) -> f64 {
        let r = (x * x + y * y).sqrt();
        let mut w = WATER + 0.04 * self.n3.at(x, 2.2 * y);
        for (cx, cy, a, k, m) in
            [(4.4, -5.6, 0.12, 1.15, 2.6), (-4.4, -5.6, 0.12, 1.15, 2.6), (0.2, -8.0, 0.1, 1.0, 2.2), (4.9, 5.4, 0.1, 0.9, 1.6)]
        {
            let s = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
            w = w + a * (2.0 * PI * s / k).cos() * (-s / m).exp();
        }
        let q = y - 6.6 + 0.02 * x * x + 0.9 * self.n1.at(x, y) + 0.12 * x; // the bank rises behind him, highest on his right
        let bank = smoothstep(-0.4, 1.6, q) * (0.75 + 0.22 * self.n1.at(x + 5.0, y) + 0.13 * self.n2.at(x, y));
        let e = smoothstep(self.rr + 0.1, self.rr - 1.5, r).powf(0.7);
        (w + bank + 0.3) * e - 0.3
    }
}

/// Sunken trunk: furrowed bark, sawn ends with growth rings.
fn log(cfg: &Cfg, h: f64, seed: u64) -> impl Prim + 'static {
    let (a, b, r0) = (LOG.0 + v(0.0, 0.0, h), LOG.1 + v(0.0, 0.0, h), LOG.2);
    let (m, l) = (basis(b - a, v(0.0, 0.0, 1.0)), (b - a).len());
    let n3 = Noise3::new(1.0, seed);
    let fnfn = {
        let cfg = *cfg;
        move |p: V3| {
            let d = vec![p[0] - a[0], p[1] - a[1], p[2] - a[2]];
            let [u, vv, w]: [f64; 3] = std::array::from_fn(|i| m.0[i][0] * d[0] + m.0[i][1] * d[1] + m.0[i][2] * d[2]);
            let (r, t) = ((u * u + vv * vv).sqrt(), vv.atan2(u));
            let wob = n3.at(v(1.3 * u, 1.3 * vv, 0.45 * w));
            let furrow = (5.0 * t + 1.3 * wob + 0.25 * (1.1 * w).sin()).sin().abs();
            let plate = (1.5 * w + 1.6 * (4.0 * t).sin() + 1.2 * wob).sin().abs();
            let bark = cfg.pick(0.28, 0.22) * smoothstep(0.75, 0.0, furrow) + 0.13 * smoothstep(0.45, 0.0, plate);
            let knot = 0.45 * (-(((w - 13.9) / 0.9).powi(2) + ((t - 0.6) / 0.35).powi(2))).exp();
            let ring = 0.08 * (2.0 * PI * r / 0.52 + 0.6 * wob).cos() * smoothstep(r0 - 0.2, r0 - 0.5, r);
            let crack = 0.25 * smoothstep(0.3, 0.0, (r * (t - 0.9).sin()).abs()) * smoothstep(-0.1, 0.3, r * (t - 0.9).cos());
            let end = (-w).max(w - l) + ring + crack - 0.08 * smoothstep(r0 - 0.5, r0 - 0.2, r);
            smax(r - r0 - 0.12 * wob + bark - knot, end, 0.35) * 0.75
        }
    };
    let e = r0 + 0.8;
    Func(fnfn, a.min(b) - V3::splat(e), a.max(b) + V3::splat(e))
}

/// An upturned glazed pot: c the centre of its mouth, M[:, 2] toward its foot.
fn pot(c: V3, m: M3, s: f64, r: f64, h: f64) -> impl Prim + 'static {
    let wall = 0.25 * s;
    let fnfn = move |p: V3| {
        let d = vec![(p[0] - c[0]) / s, (p[1] - c[1]) / s, (p[2] - c[2]) / s];
        let [u, vv, w]: [f64; 3] = std::array::from_fn(|i| m.0[i][0] * d[0] + m.0[i][1] * d[1] + m.0[i][2] * d[2]);
        let (q, t) = ((u * u + vv * vv).sqrt(), vv.atan2(u));
        let prof = r * (0.9 + 0.14 * (PI * (w / h).clamp(0.0, 1.0).powf(0.8)).sin() - 0.4 * smoothstep(0.55 * h, h, w));
        let prof = prof + 0.2 * (-((w - 0.18) / 0.2).powi(2)).exp() - 0.1 * (-((w - 0.62) / 0.14).powi(2)).exp(); // lip and neck
        let prof = prof
            + 0.09 * (4.0 * t).cos().abs() * (-((w - 1.35) / 0.28).powi(2)).exp()
            + 0.07 * (-((w - 1.85) / 0.1).powi(2)).exp();
        let foot = 0.16 * (-((q - 0.72 * r * 0.72) / 0.16).powi(2)).exp();
        smax(q - prof, (w - h - foot).max(-w - wall), 0.18) * 0.8 * s
    };
    let e = (h + r) * s;
    Func(fnfn, c - V3::splat(e), c + V3::splat(e))
}

/// Part of a wrecked undershot mill-wheel standing in the mud: the rim, spokes and paddle boards.
fn wheel(cfg: &Cfg, h: f64) -> Vec<Op> {
    let (c, nr) = (v(4.3, 8.1, h + 1.5), v(0.46, 0.88, 0.05).unit());
    let m = basis(nr, v(0.0, 0.0, 1.0));
    let (r0, t) = (4.1, cfg.pick(0.4, 0.56));
    let mut ops: Vec<Op> = Vec::new();
    let rim = move |p: V3| {
        let d = vec![p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        let [u, vv, w]: [f64; 3] = std::array::from_fn(|i| m.0[i][0] * d[0] + m.0[i][1] * d[1] + m.0[i][2] * d[2]);
        let (r, a) = ((u * u + vv * vv).sqrt(), vv.atan2(u));
        let a = if a < -1.5 { a + 2.0 * PI } else { a };
        let grain = 0.04 * (2.0 * PI * r / 0.42 + 0.6 * (5.0 * a).sin()).sin();
        let side = w.abs() - 1.12;
        let groove = 0.22 * smoothstep(0.42, 0.18, w.abs()); // two felloes bolted face to face
        let ring = ((r - r0).abs() - 0.58).max(side);
        let brk = (a - 2.2 + 0.05 * (4.0 * r + 1.5 * w).sin()) * r * 0.8; // snapped short of the far end
        let joint = 0.12 * smoothstep(0.09, 0.0, (modulo(a / 0.785, 1.0) - 0.5).abs() * 0.785 * r);
        smax(ring + joint + grain + groove, if a > 0.0 { brk } else { -1.0 }, 0.25) * 0.8
    };
    ops.push(add(Func(rim, c - V3::splat(5.2), c + V3::splat(5.2)), 0.0));
    for a in [0.42_f64, 1.18, 1.92] {
        let d = m.0[0] * a.cos() + m.0[1] * a.sin();
        ops.push(add(
            Cuboid(c + d * 2.1, v(1.0, cfg.pick(0.4, 0.56), 2.05), 0.08, basis(d, m.0[0] * -a.sin() + m.0[1] * a.cos())),
            0.04,
        ));
        ops.push(add(Cuboid(c + d * (r0 + 0.35), v(1.3, t, 0.95), 0.08, basis(d, m.0[0] * -a.sin() + m.0[1] * a.cos())), 0.04));
        for s in [-1.0, 1.0] {
            ops.push(add(Sphere(c + d * r0 + nr * s * 1.08, 0.24), 0.04));
        }
    }
    ops.push(add(Cone(c - nr * 1.25, c + nr * 1.25, 1.05, 1.05), 0.05));
    ops.push(sub(Cone(c + nr * 1.2, c + nr * 2.6, 0.42, 0.42), 0.05));
    ops
}

/// Broad flat head, barbels and dorsal fin breaking the surface.
fn catfish(cfg: &Cfg, g: &mut Field, h: f64) {
    let p = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let f = |q: V3| p(q[0], q[1], q[2]);
    g.add(
        limbs::limb(&[p(-0.5, -4.4, 0.2), p(-0.3, -5.8, 0.95), p(0.1, -7.4, 1.1), p(0.3, -8.6, 1.1)], &[0.8, 1.15, 1.3, 1.1], 4),
        0.1,
    );
    g.add(Ellipsoid(p(0.3, -8.7, 1.25), v(1.6, 1.5, 0.78), rot(9.0, 0.0, 5.0)), 0.4);
    g.sub(
        Tube::new(
            &[
                f(v(-1.3, -8.9, 1.12)),
                f(v(-0.75, -9.85, 1.12)),
                f(v(0.45, -10.35, 1.18)),
                f(v(1.4, -9.75, 1.12)),
                f(v(1.8, -8.75, 1.12)),
            ],
            &vec![0.15; 5],
            false,
        ),
        0.12,
    );
    for sx in [-1.0, 1.0] {
        g.add(Sphere(p(0.32 + sx * 0.95, -9.05, 1.86), 0.3), 0.08);
        g.sub(Sphere(p(0.32 + sx * 1.05, -9.2, 2.1), 0.1), 0.04);
        g.add(
            limbs::limb(
                &[
                    p(0.3 + sx * 1.1, -9.6, 1.45),
                    p(0.3 + sx * 1.9, -9.6, 1.65),
                    p(0.3 + sx * 2.7, -9.0, 1.35),
                    p(0.3 + sx * 3.0, -8.3, 1.1),
                ],
                &[0.3, cfg.r_feature(0.3), cfg.r_feature(0.3), cfg.r_feature(0.3)],
                4,
            ),
            0.1,
        );
        g.add(Ellipsoid(p(sx * 1.55 - 0.1, -6.9, 1.1), v(0.95, 0.5, 0.3), rot(0.0, sx * 12.0, sx * 30.0)), 0.12);
    }
    for i in 0..4 {
        // dorsal fin
        g.add(
            limbs::limb(
                &[p(-0.28, -5.5 - 0.36 * i as f64, 1.7), p(-0.3, -5.1 - 0.36 * i as f64, 2.9 - 0.12 * (i as f64 - 2.0).powi(2))],
                &[0.34, cfg.r_feature(0.3)],
                2,
            ),
            0.16,
        );
    }
}

fn scene(cfg: &Cfg, g: &mut Field, hh: f64, r_top: f64, seed: u64) {
    let mut rng = Rng::new(seed);
    let land = std::sync::Arc::new(Land::new(r_top, seed));
    let ground = land.clone();
    g.add(
        Func(move |p: V3| (p[2] - hh - ground.top(p[0], p[1])) * 0.85, v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 3.5)),
        0.0,
    );
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + land.top(x, y) + z);
    g.add(log(cfg, hh, seed + 3), 0.15);
    g.add(limbs::limb(&[v(8.0, 0.9, hh + 2.6), v(8.5, -0.5, hh + 3.3), v(8.7, -1.3, hh + 4.4)], &[0.75, 0.6, 0.45], 4), 0.3); // branch stub
    g.apply_each(&wheel(cfg, hh));
    catfish(cfg, g, hh);
    for (x, y, s) in [
        (-9.0, 5.8, 0.8),
        (-1.2, 10.0, 0.9),
        (0.2, 10.4, 0.6),
        (9.6, 4.6, 0.7),
        (-9.8, -2.4, 0.75),
        (-10.2, -1.2, 0.5),
        (10.1, -1.7, 0.6),
    ] {
        let (rx, ry) = (rng.uniform(-15.0, 15.0), rng.uniform(-15.0, 15.0));
        let turn = rot(rx, ry, rng.uniform(0.0, 180.0));
        g.add(Ellipsoid(pp(x, y, 0.05), v(1.0, 0.8, 0.6) * s, turn), 0.15);
    }
    // reedmace on the bank
    for (x, y, top, lean) in [(-6.0, 8.2, 11.0, -0.5), (-7.4, 7.1, 8.8, -1.0), (-4.6, 9.2, 8.2, 0.4)] {
        let c = pp(x, y, -0.2);
        let tip = c + v(lean, 0.3, top);
        let mid = (c + tip) / 2.0 + v(0.25 * lean, 0.0, 0.0);
        g.add(limbs::limb(&[c, mid, tip], &[cfg.r_haft(0.48), cfg.r_haft(0.46), cfg.pick(0.36, 0.52)], 5), 0.1);
        let (a, e) = (mid + (tip - mid) * 0.3, mid + (tip - mid) * 0.78);
        g.add(limbs::limb(&[a, a + (e - a) * 0.12, a + (e - a) * 0.88, e], &[0.42, 0.72, 0.7, 0.4], 3), 0.05);
        for j in 0..5 {
            let q = 2.0 * PI * j as f64 / 5.0 + x;
            let mut d = v(q.cos(), q.sin(), 0.0) * (if j % 2 != 0 { 1.0 } else { 0.7 });
            if (c + d * 2.6)[0].hypot((c + d * 2.6)[1]) > r_top - 0.8 || (c + d * 2.6)[1] < 6.6 {
                d = d * 0.35;
            }
            let h = top * rng.uniform(0.45, 0.75);
            let s = d.cross(v(0.0, 0.0, 1.0)).unit() * 0.26;
            for o in [-1.0, 1.0] {
                // a strap leaf: two strands side by side
                g.add(
                    limbs::limb(
                        &[c + d * 0.4 + s * o, c + d * 0.9 + s * o * 1.1 + v(0.0, 0.0, h * 0.55), c + d * 2.3 + v(0.0, 0.0, h)],
                        &[cfg.pick(0.38, 0.55), cfg.pick(0.37, 0.53), cfg.pick(0.34, 0.5)],
                        5,
                    ),
                    0.12,
                );
            }
        }
    }
    // lily pads
    for (x, y, r, a) in [(-7.7, -4.2, 1.6, 0.7), (7.8, -3.9, 1.6, 2.6), (6.9, -1.5, 0.95, 4.2), (-6.6, -1.6, 0.95, 3.6)] {
        let z = hh + WATER;
        let pad = move |p: V3| {
            let (q, t) = (((p[0] - x).powi(2) + (p[1] - y).powi(2)).sqrt(), (p[1] - y).atan2(p[0] - x) - a);
            let t = modulo(t + PI, 2.0 * PI) - PI;
            let vein = 0.12 * (-(q * (4.0 * t).sin() / 4.0 / 0.13).powi(2)).exp() * smoothstep(0.9 * r, 0.6 * r, q);
            let rim = 0.15 * smoothstep(0.65 * r, r, q);
            let notch = 0.32 * q + 0.04 - q * t.clamp(-1.5, 1.5).sin().abs();
            smax(if t.abs() < 1.5 { (q - r).max(notch) } else { q - r }, p[2] - z - 0.34 - vein - rim, 0.1).max(z - 0.6 - p[2])
                * 0.7
        };
        g.add(Func(pad, v(x - r - 0.2, y - r - 0.2, z - 0.7), v(x + r + 0.2, y + r + 0.2, z + 0.9)), 0.0);
    }
    lily(cfg, g, v(-7.6, -4.3, hh + WATER + 0.4), M3::ID, 1.0);
    // two more soul pots on the mud
    g.add(pot(pp(-2.4, 8.6, 0.0), rot(8.0, -6.0, 20.0), 0.68, 1.62, 2.7), 0.05);
    g.add(pot(pp(-9.0, -0.3, -0.1), rot(-14.0, 10.0, 0.0), 0.6, 1.62, 2.7), 0.05);
    // frog on the log
    let (c, m, s) = (v(7.3, 2.2, hh + 4.65), rot(0.0, 0.0, 18.0), cfg.pick(1.0, 1.15));
    let l = |x: f64, y: f64, z: f64| c + m * v(x, y, z) * s;
    g.add(Ellipsoid(l(0.0, 0.25, 0.1), v(0.75, 1.15, 0.62) * s, m * rot(-28.0, 0.0, 0.0)), 0.1);
    g.add(Ellipsoid(l(0.0, -0.75, 0.52), v(0.74, 0.7, 0.4) * s, m * rot(-10.0, 0.0, 0.0)), 0.2);
    for sx in [-1.0, 1.0] {
        g.add(Sphere(l(sx * 0.44, -0.62, 0.9), 0.3 * s), 0.05);
        g.add(
            limbs::limb(
                &[l(sx * 0.5, 0.95, -0.2), l(sx * 1.15, 0.1, 0.05), l(sx * 0.98, 1.0, -0.5), l(sx * 1.35, 0.5, -0.65)],
                &[0.54, 0.5, 0.42, 0.4],
                3,
            ),
            0.05,
        );
        g.add(
            limbs::limb(&[l(sx * 0.55, -0.4, 0.1), l(sx * 0.85, -0.55, -0.55), l(sx * 0.95, -0.9, -0.62)], &[0.42, 0.4, 0.4], 2),
            0.06,
        );
    }
}

/// A water-lily: two whorls of pointed petals round a boss.
fn lily(cfg: &Cfg, f: &mut Field, c: V3, m: M3, s: f64) {
    let tip = cfg.pick(0.36, 0.52);
    for (ring, (n, el, ln)) in [(6, 0.32_f64, 1.65), (4, 0.95, 1.3)].into_iter().enumerate() {
        for j in 0..n {
            let q = 2.0 * PI * (j as f64 + 0.5 * ring as f64) / n as f64;
            let d = m * v(q.cos() * el.cos(), q.sin() * el.cos(), el.sin());
            let b = basis(d, m.0[2]);
            f.add(Ellipsoid(c + d * ln * 0.56 * s, v(0.52 * s, tip, ln * 0.6 * s), b), 0.03);
        }
    }
    f.add(Sphere(c + m.0[2] * 0.45 * s, 0.36 * s), 0.05);
}

/// Frog face. Local frame: -y forward, z up. Returns the local-to-world map.
fn head(cfg: &Cfg, f: &mut Field, c: V3, m: M3, s: f64, rng: &mut Rng) -> Result<impl Fn(f64, f64, f64) -> V3 + use<>> {
    let pp = move |x: f64, y: f64, z: f64| c + m * v(x, y, z) * s;
    let e = |q: V3, r: V3, rr: Option<M3>| {
        Ellipsoid(
            pp(q[0], q[1], q[2]),
            r * s,
            match rr {
                Some(rr) => m * rr,
                None => m,
            },
        )
    };
    let mut ops = vec![
        add(e(v(0.0, 0.1, 0.25), v(2.55, 2.3, 1.55), None), 0.6),
        add(e(v(0.0, -1.15, -0.1), v(2.2, 1.75, 1.0), Some(rot(6.0, 0.0, 0.0))), 0.7),
        add(e(v(0.0, -0.75, -1.05), v(2.45, 1.75, 0.85), Some(rot(-6.0, 0.0, 0.0))), 0.45),
        add(e(v(0.0, -0.35, -1.95), v(1.9, 1.5, 1.0), None), 0.7),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(e(v(sx * 2.0, -0.1, -0.95), v(0.85, 1.2, 0.95), Some(rot(0.0, sx * 10.0, 0.0))), 0.5));
        ops.push(add(e(v(sx * 1.35, -0.85, 1.2), v(0.95, 0.95, 0.85), None), 0.4));
    }
    f.apply_ops(&ops);
    // mouth, following the face from corner to corner, drooping at the ends
    let mut line: Vec<V3> = Vec::new();
    for a in linspace(-1.12, 1.12, 21) {
        let z = -0.42 - 0.42 * (a / 1.12).abs().powf(2.2);
        if let Some(p) = f.surface_point(pp(0.0, -0.1, z), m * v(a.sin(), -a.cos(), 0.0), 3.6 * s) {
            line.push(p);
        }
    }
    let up = m.0[2] * s;
    let n = line.len();
    let prof = linspace(0.35, PI - 0.35, n).map(|t| t.sin()).collect::<Vec<_>>();
    f.add(
        Tube::new(
            &line.iter().copied().map(|p| p + up * 0.24).collect::<Vec<_>>(),
            &prof.iter().copied().map(|t| 0.2 * s * t + 0.05).collect::<Vec<_>>(),
            false,
        ),
        0.22,
    );
    f.add(
        Tube::new(
            &line.iter().copied().map(|p| p - up * 0.27).collect::<Vec<_>>(),
            &prof.iter().copied().map(|t| 0.27 * s * t + 0.05).collect::<Vec<_>>(),
            false,
        ),
        0.22,
    );
    f.sub(Tube::new(&line.iter().copied().map(|p| p + (p - c).unit() * 0.1).collect::<Vec<_>>(), &vec![0.15 * s; n], false), 0.2);
    for sx in [-1.0, 1.0] {
        let q = line[if sx > 0.0 { n - 1 } else { 0 }];
        f.sub(
            Tube::new(
                &[q, q + m * v(sx * 0.05, 0.1, -0.55) * s, q + m * v(-sx * 0.12, -0.1, -0.95) * s],
                &[0.15 * s, 0.13 * s, 0.06 * s],
                false,
            ),
            0.15,
        ); // crease
        for i in 0..2 {
            // bags under the eye
            let pts = linspace(-0.7, 1.0, 8)
                .filter_map(|t| {
                    f.surface_point(
                        pp(sx * 1.2, -0.7, 0.3),
                        m * v(sx * (0.75 * t.sin() + 0.25), -t.cos(), 0.12 - 0.26 * i as f64 - 0.12 * (2.0 * t).cos()),
                        2.6 * s,
                    )
                })
                .collect::<Vec<_>>();
            if pts.len() > 3 {
                f.sub(Tube::new(&pts, &vec![0.1 * s; pts.len()], false), 0.18);
            }
        }
        // nostril: raised rim and slit
        let q = f.surface_point(pp(sx * 0.42, -1.2, 0.35), m * v(sx * 0.08, -1.0, 0.18), 3.0 * s).ok_or("no surface here")?;
        f.add(Sphere(q, 0.27 * s), 0.2);
        f.sub(
            limbs::limb(
                &[q + m * v(sx * 0.2, -0.22, 0.17) * s, q + m * v(-sx * 0.04, -0.27, -0.03) * s],
                &[0.12 * s, 0.1 * s],
                2,
            ),
            0.05,
        );
        // eye: ball, slit pupil, heavy upper lid, lower lid
        let (eo, r) = (pp(sx * 1.4, -1.25, 1.35), 0.74 * s);
        let ax = (m * v(sx * 0.42, -1.0, 0.12)).unit();
        f.sub(Sphere(eo + ax * 0.45 * r, 0.92 * r), 0.12);
        f.add(Sphere(eo, r), 0.0);
        let bb = basis(ax, m.0[2]);
        let pl = (m.0[2] * 1.0 - ax * 0.12 + m.0[0] * sx * 0.2).unit(); // plane of the drooping lid
        let lid = move |w: V3| {
            let d = vec![w[0] - eo[0], w[1] - eo[1], w[2] - eo[2]];
            let q = (d[0].powi(2) + d[1].powi(2) + d[2].powi(2)).sqrt();
            let [hgt, dep] = [pl, ax].map(|vv| (0..3).map(|i| vv[i] * d[i]).sum::<f64>());
            let fold = 0.07 * (-((hgt - 0.62 * r) / 0.1).powi(2)).exp();
            smax(smax(q - r - 0.24 + fold, 0.24 * r - hgt, 0.12), -dep - 0.6 * r, 0.1)
        };
        f.add(Func(lid, eo - V3::splat(r) - V3::splat(0.4), eo + V3::splat(r) + V3::splat(0.4)), 0.05);
        let low = linspace(PI + 0.15, 2.0 * PI - 0.15, 10)
            .map(|t| eo + (ax * 0.42 + (bb.0[0] * t.cos() + bb.0[1] * t.sin()) * 0.9).unit() * (r + 0.03))
            .collect::<Vec<_>>();
        f.add(Tube::new(&low, &vec![0.17 * s; 10], false), 0.08);
        f.sub(Ellipsoid(eo + ax * r - bb.0[1] * 0.1 * r, v(0.4 * s, 0.16 * s, 0.3 * s), bb), 0.03); // slit pupil
    }
    // warts: clusters on the brow, cheeks and jowls
    let mut done = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            list.push(
                f.surface_point(pp(sx * 0.42, -1.2, 0.35), m * v(sx * 0.08, -1.0, 0.18), 3.0 * s).ok_or("no surface here")?,
            );
        }
        list
    }; // keep off the nostrils
    let n0 = done.len();
    for _ in 0..260 {
        let d = (rng.normal3(0.0, 1.0) + v(0.0, -0.5, 0.25)).unit();
        if done.len() > 34 + n0 {
            break;
        }
        if d[1] < -0.55 && (-0.62 < d[2] && d[2] < 0.1) || d[1] > 0.45 || d[2] < -0.75 {
            continue;
        }
        let p = f.surface_point(pp(0.0, -0.3, 0.0), m * d, 4.0 * s);
        let Some(p) = p else {
            continue;
        };
        if [-1.0, 1.0].into_iter().map(|sx| (p - pp(sx * 1.4, -1.35, 1.3)).len()).fold(f64::INFINITY, f64::min) < 1.2 * s
            || done.iter().copied().enumerate().any(|(i, q)| (p - q).len() < (if i < n0 { 0.75 } else { 0.6 }))
        {
            continue;
        }
        done.push(p);
        f.add(Sphere(p - m * d * 0.06, rng.uniform(0.16, 0.36)), 0.09);
    }
    // pipe: long clay stem from the left corner, bowl with a rim
    let a = pp(1.15, -2.25, -0.55);
    let stst = vec![a, pp(1.6, -3.1, -0.72), pp(2.0, -3.75, -1.2), pp(2.3, -4.2, -1.55)];
    f.add(
        limbs::limb(
            &stst,
            &{
                let mut all: Vec<f64> = vec![cfg.pick(0.36, 0.56); 3];
                all.extend(vec![cfg.pick(0.44, 0.6)]);
                all
            },
            5,
        ),
        0.05,
    );
    let (b, u) = (stst[stst.len() - 1], (m * v(0.12, -0.25, 1.0)).unit());
    f.add(limbs::limb(&[b - u * 0.15, b + u * 0.5, b + u * 1.35, b + u * 1.6], &[0.55, 0.82, 0.9, 0.95], 3), 0.08);
    f.sub(Cone(b + u * 2.15, b + u * 3.6, 0.34, 0.5), 0.05);
    Ok(pp)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1702;
    let mut st = State::default();
    let dd = DIAM;
    let (_, h, r_top) = base_dims(dd);
    let mut rng = Rng::new(seed);
    let pp = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let box_ = (v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 20.5), cfg.vox(0.085));
    // torso
    let mut f = Field::new(box_.0, box_.1, box_.2);
    let mut torso = vec![
        add(Ellipsoid(pp(0.0, 2.7, 5.9), v(3.9, 3.0, 2.3), M3::ID), 0.0),
        add(Ellipsoid(pp(0.0, 0.9, 7.5), v(4.1, 3.7, 3.2), rot(12.0, 0.0, 0.0)), 0.9),
        add(Ellipsoid(pp(0.0, 2.0, 11.0), v(3.7, 2.7, 3.2), rot(14.0, 0.0, 0.0)), 1.4),
        add(Ellipsoid(pp(0.0, 1.7, 13.0), v(2.9, 2.2, 2.0), M3::ID), 1.2),
    ];
    for sx in [-1.0, 1.0] {
        torso.push(add(Ellipsoid(pp(sx * 1.65, -0.35, 10.3), v(1.6, 1.3, 1.35), rot(-10.0, 0.0, sx * 12.0)), 0.5));
        torso.push(add(Ellipsoid(pp(sx * 3.4, 1.9, 12.2), v(1.8, 1.8, 1.7), M3::ID), 0.9));
    }
    f.apply_ops(&torso);
    f.sub(
        Tube::new(
            &{
                let mut list = Vec::new();
                for a in linspace(-1.1, 1.1, 15) {
                    list.push(f.surface_point(pp(0.0, 1.2, 9.3), v(a.sin(), -a.cos(), -0.05), 6.0).ok_or("no surface here")?);
                }
                list
            },
            &linspace(0.2, 2.94, 15).map(|t| 0.22 * t.sin()).collect::<Vec<_>>(),
            false,
        ),
        0.4,
    ); // fold under the breasts
    let p = f.surface_point(pp(0.9, 0.5, 7.2), v(0.12, -1.0, -0.1), 6.0).ok_or("no surface here")?;
    f.sub(Sphere(p, 0.34), 0.25); // navel
    // coat: a shell over the torso, with a skirt and sleeves
    let (n1, n2) = (Noise3::new(1.7, seed + 5), Noise3::new(0.8, seed + 6));
    let sho = Pair([
        vec![pp(-3.7, 1.9, 12.2), pp(-7.0, 3.9, 10.6), pp(-7.3, 3.2, 8.5), pp(-7.25, 2.75, 7.9)],
        vec![pp(3.7, 1.9, 12.2), pp(6.5, 1.6, 9.3), pp(5.6, -0.9, 8.75), pp(5.1, -2.1, 8.55)],
    ]);
    let mut cf = Field::new(box_.0, box_.1, box_.2);
    let shell = cfg.pick(0.5, 0.6) as f32;
    cf.d = f.d.iter().map(|&d| d - shell).collect();
    let sc = pp(0.0, 2.3, 0.0);
    let skirt = move |w: V3| {
        let z = w[2] - h;
        let (x, y) = (w[0] - sc[0], w[1] - sc[1]);
        let t = x.atan2(y); // 0 at the back
        let q = ((8.2 - z) / 6.5).clamp(0.0, 1.2);
        let rr2 = 1.0 / ((t.sin() / (4.2 + 1.25 * q)).powi(2) + (t.cos() / (3.6 + 1.1 * q)).powi(2)).sqrt();
        let rr2 = rr2 + (0.12 + 0.36 * q) * (8.0 * t + 0.9 * (2.0 * t).sin() + 0.5 * q).sin() + 0.12 * q * (17.0 * t + 1.0).sin();
        let hem = 0.85 + 0.4 * (5.3 * t + 0.7).sin().abs() + 0.25 * (9.1 * t).sin().abs();
        smax(smax((x * x + y * y).sqrt() - rr2, z - 8.6, 0.8), (hem - z).max(-y - 0.6), 0.12) * 0.75
    };
    cf.add(Func(skirt, pp(-6.6, 1.5, 0.9), pp(6.6, 8.6, 8.8)), 0.9);
    for sx in [-1.0, 1.0] {
        cf.add(limbs::limb(&sho[sx][..3], &[2.15, 1.75, 1.7], 6), 0.8);
    }
    cf.map(|q, d| {
        let folds = 0.3 * n1.at(v(q[0] + 0.35 * q[2], q[1], 0.5 * q[2])).abs() + 0.07 * n2.at(v(q[0], q[1], 0.6 * q[2]));
        let near = d.abs() < 1.0;
        if near { d + 1.25 * folds - 0.12 } else { d }
    });
    for sx in [-1.0, 1.0] {
        // drawn folds at the inside of the elbow and across the shoulder
        let [a, b, w] = [sho[sx][0], sho[sx][1], sho[sx][2]];
        for i in 0..4 {
            let ax = ((b - a) * (1.0 - i as f64 / 3.0) + (w - b) * (i as f64 / 3.0)).unit();
            let o = b
                + (a - b) * (0.45 - 0.17 * i as f64) * (if i < 3 { 1.0 } else { 0.0 })
                + (w - b) * (if i == 3 { 0.35 } else { 0.0 });
            let bb = basis(ax, v(0.0, 0.0, 1.0));
            let pts = linspace(0.6 * i as f64, 0.6 * i as f64 + 3.4, 12)
                .map(|t| cf.surface_point(o + ax * 0.35 * (2.0 * t).sin(), bb.0[0] * t.cos() + bb.0[1] * t.sin(), 2.8))
                .collect::<Vec<_>>();
            let pts = pts.iter().copied().flatten().collect::<Vec<_>>();
            if pts.len() > 5 {
                cf.sub(Tube::new(&pts, &linspace(0.2, 2.94, pts.len()).map(|t| 0.2 * t.sin()).collect::<Vec<_>>(), false), 0.35);
            }
        }
    }
    for sx in [-1.0, 1.0] {
        // the cloth hangs in folds from the shoulders down the front and back
        for (x0, x1, z1, fy) in
            [(2.5, 2.75, 6.6, -1.0), (3.0, 3.5, 7.4, -1.0), (3.6, 3.9, 9.0, -1.0), (0.7, 0.9, 5.2, 1.0), (2.0, 2.7, 4.6, 1.0)]
        {
            let pts = linspace(0.0, 1.0, 14)
                .filter_map(|q| {
                    cf.surface_point(
                        pp(sx * (x0 + (x1 - x0) * q + 0.15 * (5.0 * q).sin()), 1.9, 12.9 + (z1 - 12.9) * q),
                        v(0.0, fy, 0.0),
                        5.0,
                    )
                })
                .collect::<Vec<_>>();
            if pts.len() > 5 {
                cf.sub(Tube::new(&pts, &linspace(0.25, 2.8, pts.len()).map(|t| 0.3 * t.sin()).collect::<Vec<_>>(), false), 0.45);
            }
        }
    }
    // opening over the belly
    cf.map(|q, d| {
        let z = q[2] - h;
        let half = 0.9 + 1.95 * smoothstep(12.8, 8.4, z) + 0.12 * (1.9 * z).sin();
        let opening = smax((q[0].abs() - half) * 0.85, q[1] - 1.9, 0.3);
        smax(d, -opening, 0.18)
    });
    // rolled edge down both sides of the opening, buttons, a patch
    for sx in [-1.0, 1.0] {
        let mut edge: Vec<V3> = Vec::new();
        for zz in linspace(5.9, 13.2, 26) {
            let hw = 0.9 + 1.95 * smoothstep(12.8, 8.4, zz) + 0.12 * (1.9 * zz).sin();
            let q = cf.surface_point(pp(sx * (hw + 0.28), 1.9, zz), v(0.0, -1.0, 0.0), 6.0);
            if let Some(q) = q.filter(|&q| edge.last().is_none_or(|&last| (q - last).len() < 1.1)) {
                edge.push(q);
            }
        }
        cf.add(Tube::new(&edge, &vec![0.36; edge.len()], false), 0.12);
        if sx > 0.0 {
            for q in edge.iter().copied().take(24).skip(5).step_by(5) {
                // wooden toggles on cord loops
                let Some(b) = cf.surface_point(q + v(0.75, 1.4, 0.0), v(0.1, -1.0, 0.0), 4.0) else {
                    continue;
                };
                cf.add(limbs::limb(&[b + v(-1.3, 0.0, 0.0), b + v(0.0, -0.12, 0.1)], &[0.3, 0.3], 2), 0.08);
                cf.add(
                    limbs::limb(
                        &[b + v(-0.12, -0.2, -0.62), b + v(0.0, -0.28, 0.0), b + v(0.12, -0.2, 0.62)],
                        &[0.3, 0.36, 0.3],
                        3,
                    ),
                    0.03,
                );
            }
        }
    }
    // legs, over the torso field
    let mut legs: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        let (hip, kn, an) = (pp(sx * 1.9, 1.6, 5.3), pp(sx * 4.7, -3.5, 6.3), pp(sx * 4.2, -5.0, 1.7));
        legs.push(add(limbs::limb(&[hip, (hip + kn) / 2.0 + v(sx * 0.3, 0.0, 0.35), kn], &[2.0, 2.05, 1.5], 5), 0.7));
        legs.push(add(limbs::limb(&[kn + v(0.0, 0.1, -0.2), pp(sx * 4.75, -3.9, 4.6), an], &[1.25, 1.15, 0.72], 5), 0.4));
        legs.push(add(Ellipsoid(pp(sx * 4.75, -3.1, 4.3), v(0.95, 0.95, 1.6), rot(12.0, 0.0, 0.0)), 0.5)); // calf
    }
    f.apply_ops(&legs);
    for sx in [-1.0, 1.0] {
        let (hip, kn) = (pp(sx * 1.9, 1.6, 5.3), pp(sx * 4.7, -3.5, 6.3));
        let bb = basis(pp(sx * 4.75, -3.9, 4.6) - kn, v(0.0, 1.0, 0.0));
        let c = kn + bb.0[2] * 0.95;
        f.add(
            Tube::new(
                &linspace(0.0, 2.0 * PI, 25)
                    .map(|t| c + (bb.0[0] * t.cos() + bb.0[1] * t.sin()) * 1.42 + bb.0[2] * 0.1 * (3.0 * t).sin())
                    .collect::<Vec<_>>(),
                &vec![0.42; 25],
                false,
            ),
            0.12,
        ); // rolled trouser
        for i in 0..4 {
            // creases of the trouser
            let o = hip + (kn - hip) * (0.45 + 0.17 * i as f64);
            let cc = basis(kn - hip, v(0.0, 0.0, 1.0));
            let pts = linspace(0.1 + 0.3 * i as f64, 2.7 + 0.2 * i as f64, 11)
                .map(|t| {
                    f.surface_point(
                        o + (kn - hip).unit() * 0.4 * (2.0 * t + i as f64).sin(),
                        cc.0[0] * t.cos() + cc.0[1] * t.sin(),
                        2.8,
                    )
                })
                .collect::<Vec<_>>();
            let pts = pts.iter().copied().flatten().collect::<Vec<_>>();
            if pts.len() > 5 {
                f.sub(Tube::new(&pts, &linspace(0.2, 2.94, pts.len()).map(|t| 0.17 * t.sin()).collect::<Vec<_>>(), false), 0.3);
            }
        }
        let ang = -PI / 2.0 + sx * 0.38;
        let u = v(ang.cos(), ang.sin(), -0.1);
        let mm = M3([
            u.unit(),
            v(0.0, 0.0, 1.0).cross(u.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit()),
            u.cross(v(0.0, 0.0, 1.0).cross(u)).unit(),
        ]);
        f.add(web(cfg, pp(sx * 4.2, -5.1, 1.25), mm, paw(3.9, 0.62, 0.6, 0.0, 0.3, 0.42, 1.0)), 0.3);
        for j in 0..6 {
            // warts on the shins
            let q = f.surface_point(
                pp(sx * 4.6, -4.2, 2.6 + 0.4 * j as f64),
                v((2.4 * j as f64).sin(), -(2.4 * j as f64).cos() - 0.4, 0.0),
                2.0,
            );
            if let Some(q) = q {
                f.add(Sphere(q, 0.2 + 0.03 * (j % 3) as f64), 0.1);
            }
        }
    }
    let kc = pp(-4.7, -3.5, 6.3);
    let bb = basis(v(-0.35, -0.8, 0.75).unit(), v(0.0, 0.5, 1.0));
    for i in -3..4 {
        // a square patch sewn on the right knee: raised cloth and stitches round it
        for j in -3_i32..4 {
            let Some(q) = f.surface_point(kc, bb.0[2] + bb.0[0] * (0.22 * i as f64) + bb.0[1] * (0.22 * j as f64), 3.0) else {
                continue;
            };
            f.add(Sphere(q - (q - kc).unit() * 0.16, 0.3), 0.12);
            if i32::abs(i).max(j.abs()) == 3 && (i + j) % 2 == 0 && !cfg.fdm {
                let e = bb.0[0] * i as f64 + bb.0[1] * j as f64;
                f.add(limbs::limb(&[q, q + e.unit() * 0.3], &[0.24, 0.22], 2), 0.04);
            }
        }
    }
    // rope belt under the belly, knotted, with hanging ends
    let rope = linspace(-0.75, 0.75, 27)
        .map(|a| f.surface_point(pp(0.0, 1.8, 6.1), v(a.sin(), -a.cos(), -0.22), 7.0))
        .collect::<Vec<_>>();
    let rope = rope.iter().copied().flatten().collect::<Vec<_>>();
    f.add(Tube::new(&rope, &vec![0.36; rope.len()], false), 0.06);
    // join, then hands and forearms
    f.d.iter_mut().zip(&cf.d).for_each(|(a, &b)| *a = smin(f64::from(*a), f64::from(b), 0.06) as f32);
    for sx in [-1.0, 1.0] {
        let [w0, w1] = [sho[sx][2], sho[sx][3]];
        let d = (w1 - w0).unit();
        // turned cuff
        let cuff = basis(d, v(0.0, 0.0, 1.0));
        f.add(
            Tube::new(
                &linspace(0.0, 2.0 * PI, 21).map(|t| w0 + (cuff.0[0] * t.cos() + cuff.0[1] * t.sin()) * 1.62).collect::<Vec<_>>(),
                &[0.42; 21],
                false,
            ),
            0.12,
        );
        f.sub(Ellipsoid(w0 + d * 0.75, v(1.12, 1.12, 0.7), basis(d, v(0.0, 0.0, 1.0))), 0.25);
        f.add(limbs::limb(&[w0 - d * 1.2, w0 + d * 0.3, w1 + d * 0.5], &[0.95, 0.85, 0.75], 3), 0.1);
    }
    f.add(pot(pp(-7.3, 1.9, 3.75), rot(0.0, 0.0, 10.0), 1.0, 1.62, 2.7), 0.05);
    let mh = M3([v(0.05, -1.0, -0.06).unit(), v(1.0, 0.05, 0.0), v(0.0, -0.06, 1.0).unit()]);
    f.add(web(cfg, pp(-7.25, 3.2, 7.0), mh, paw(3.5, 0.6, 0.75, 0.075, 0.36, 0.46, 0.6)), 0.15);
    f.add(limbs::limb(&[pp(-6.4, 2.9, 7.1), pp(-5.75, 2.2, 6.8), pp(-5.55, 1.5, 6.2)], &[0.58, 0.5, 0.45], 4), 0.12); // thumb
    let mk = M3([v(-0.1, -1.0, -0.18).unit(), v(1.0, -0.1, 0.0).unit(), v(0.0, -0.18, 1.0).unit()]);
    f.add(web(cfg, pp(4.95, -2.2, 8.15), mk, paw(3.6, 0.6, 0.65, 0.13, 0.36, 0.46, 0.6)), 0.12);
    f.add(limbs::limb(&[pp(4.3, -2.4, 8.1), pp(3.5, -3.0, 7.7), pp(3.15, -3.6, 7.0)], &[0.58, 0.5, 0.45], 4), 0.12);
    for (c, bb) in [(pp(-7.25, 3.0, 7.35), mh), (pp(4.95, -2.4, 8.35), mk)] {
        // back of the hand, into the wrist
        f.add(Ellipsoid(c + bb.0[0] * 0.7, v(1.5, 1.1, 0.72), bb), 0.4);
    }
    // collar standing round the neck
    f.add(
        Tube::new(
            &linspace(-2.2, 2.2, 21).map(|t| pp(2.75 * t.sin(), 1.5 + 2.3 * t.cos(), 13.5 + 0.35 * t.cos())).collect::<Vec<_>>(),
            &vec![0.55; 21],
            false,
        ),
        0.2,
    );
    // water running down the left skirt and dripping off its hem
    for t in [0.75_f64, 1.05, 1.35] {
        let d = v(t.sin(), t.cos(), 0.0);
        let run = [4.6, 3.6, 2.6].map(|zz| f.surface_point(sc + v(0.0, 0.0, zz), d, 7.5));
        if let [Some(a), Some(b), Some(q)] = run {
            let joints = [a, b, q, v(q[0], q[1], h + 1.7) + d * 0.1, v(q[0], q[1], h + 1.0) + d * 0.1];
            f.add(limbs::limb(&joints, &[0.2, 0.3, 0.36, 0.46, 0.6], 3), 0.15);
        }
    }
    // the pond
    let mut g = Field::new(box_.0, box_.1, box_.2);
    scene(cfg, &mut g, h, r_top, seed);
    f.d.iter_mut().zip(&g.d).for_each(|(a, &b)| *a = smin(f64::from(*a), f64::from(b), 0.08) as f32);
    // head
    let (s, hc, hm) = (1.2, pp(0.0, -0.9, 15.6), rot(4.0, 0.0, -9.0));
    f.add(limbs::limb(&[pp(0.0, 1.2, 12.8), pp(0.0, 0.2, 14.6)], &[2.1, 2.0], 3), 0.7);
    let l = head(cfg, &mut f, hc, hm, s, &mut rng)?;
    st.head_top = l(0.0, -0.85, 2.15)[2] - h;
    // weed: hair, beard, moustache, brows. Lower rows first, so the upper ones overlap them
    let tip = cfg.pick(0.33, 0.52);
    let fat = cfg.pick(1.0, 1.25);
    let mut base_f = f.like();
    base_f.d = f.d.clone();
    let lock = |f: &mut Field, rng: &mut Rng, p: V3, d: V3, ln: f64, r: f64, lift: f64, sag: f64, wave: f64| {
        let pts = drape(&base_f, p, d, ln, lift, Fall { sag, steps: 9, wave, phase: rng.uniform(0.0, 6.3) });
        f.add(strand(&pts, r * fat, tip), 0.07);
        pts
    };
    for (row, (el, n, ln)) in [(-0.05_f64, 12, 8.6), (0.42, 11, 7.6), (0.85, 9, 5.6), (1.2, 6, 3.8)].into_iter().enumerate() {
        for j in 0..n {
            let a = (-1.4 + 2.8 * (j as f64 + 0.25 + 0.5 * (row % 2) as f64) / n as f64) * (if row < 3 { 1.0 } else { 0.75 });
            let d = v(a.sin() * el.cos(), a.cos() * el.cos(), el.sin());
            let Some(p) = base_f.surface_point(l(0.0, 0.1, 0.1), hm * d, 4.5) else {
                continue;
            };
            let q = {
                let a4 = ln * rng.uniform(0.75, 1.12);
                let a5 = rng.uniform(0.42, 0.6);
                lock(
                    &mut f,
                    &mut rng,
                    p - hm * d * 0.15,
                    hm * v(a.sin() * 0.8, a.cos() * 0.8 + 0.25, -0.25 + 0.3 * row as f64),
                    a4,
                    a5,
                    0.26 + 0.1 * row as f64,
                    0.6,
                    0.25,
                )
            };
            if j % 3 == row % 3 {
                f.add(Sphere(q[5], 0.5), 0.08);
            }
        }
    }
    for (row, (z0, y0, n, wdt, ln)) in
        [(-2.15, -1.35, 7, 1.5, 7.8), (-1.75, -2.0, 7, 1.75, 6.4), (-1.35, -2.35, 6, 1.6, 4.4)].into_iter().enumerate()
    {
        for j in 0..n {
            let x = wdt * (2.0 * (j as f64 + 0.5) / n as f64 - 1.0);
            let o = l(x, y0 + 0.28 * x * x, z0 + 0.12 * x * x);
            let ll = ln * (1.0 - 0.22 * (x / wdt).abs().powi(2)) * rng.uniform(0.85, 1.1);
            let q = {
                let a5 = rng.uniform(0.42, 0.58);
                lock(&mut f, &mut rng, o, hm * v(0.16 * x, -0.55, -0.8), ll, a5, 0.3 + 0.22 * row as f64, 0.3, 0.22)
            };
            if (j + row) % 3 == 0 {
                f.add(Sphere(q[6], 0.48), 0.08);
            }
        }
    }
    for sx in [-1.0, 1.0] {
        for (i, (x, y, ln)) in [(2.2, -0.75, 5.4), (1.95, -1.45, 6.2)].into_iter().enumerate() {
            // whiskers from the mouth corners, under the lip
            lock(
                &mut f,
                &mut rng,
                l(sx * x, y, -1.25),
                hm * v(sx * 0.35, -0.35, -0.8),
                ln,
                0.46,
                0.3 + 0.12 * i as f64,
                0.45,
                0.2,
            );
        }
        for i in 0..4 {
            // brows: tufts swept out over the lids
            let o = l(sx * (0.72 + 0.4 * i as f64), -1.45 + 0.2 * i as f64, 2.2 - 0.05 * i as f64 * i as f64);
            let e = 1.0 - 0.12 * i as f64;
            f.add(
                limbs::limb(
                    &[
                        o - hm.0[2] * 0.15,
                        o + hm * v(sx * 0.4, -0.3, 0.3) * e,
                        o + hm * v(sx * 1.0, -0.3, 0.38) * e,
                        o + hm * v(sx * 1.65, -0.05, -0.05) * e,
                    ],
                    &[0.36_f64.max(tip), 0.37_f64.max(tip), 0.35_f64.max(tip), tip],
                    4,
                ),
                0.04,
            );
        }
    }
    let p = f.surface_point(l(0.2, 0.2, 0.2), hm * v(-1.0, 0.1, 0.55).unit(), 5.0).ok_or("no surface here")?;
    lily(cfg, &mut f, p + hm * v(-0.05, 0.0, 0.05), basis(hm * v(-0.85, -0.45, 0.55), v(0.0, 0.0, 1.0)), 1.05);
    f.map(|pt, dist| {
        let lim = (h - 0.5 - pt[2]).max((pt[0].powi(2) + pt[1].powi(2)).sqrt() - (r_top - 0.25));
        dist.max(lim)
    });
    let grow = cfg.pick(0.055, 0.125) as f32;
    f.d.iter_mut().for_each(|d| *d -= grow);
    f.map(|pt, dist| {
        let lim = (h - 0.5 - pt[2]).max((pt[0].powi(2) + pt[1].powi(2)).sqrt() - (r_top - 0.25));
        dist.max(lim)
    });
    // fill air pockets sealed between overlapping locks
    f.fill_voids();
    let base = textured_base(dd, Style::Earth, seed, cfg)?;
    let m = common::largest(base.union(&f.to_solid()?));
    figure(if !cfg.draft { m.simplify(0.004) } else { m }, &[("head_top", st.head_top)])
}

//! Chupacabra, Medium, 25 mm base: the "goat-sucker" of Latin American cryptid lore, caught at its kill in a goat pen.
//! It crouches over a drained nanny goat, one hand pinning her neck, and throws up its head and its quills at the lantern.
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
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::smoothstep;
use crate::geom::v;
use crate::kits::common;
use crate::kits::limbs;
use crate::kits::undead::spline;
use crate::noise::Noise2;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::add;
use crate::sdf::smax;
use crate::sdf::smin;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    head_top: f64,
}

/// Trodden dirt as a height above the base top; three-toed tracks lead in from the front right.
fn ground(r_top: f64, seed: u64) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let (n1, n2, n3) = (Noise2::new(3.4, seed), Noise2::new(0.9, seed + 1), Noise2::new(0.35, seed + 2));
    let r = r_top - 0.25;
    let tracks = [(9.0, -3.3, 205.0), (7.4, -7.6, 215.0)];
    move |x: f64, y: f64| {
        let mut z = 0.72 + 0.2 * n1.at(x, y) + 0.1 * n2.at(x, y) + 0.035 * n3.at(x, y);
        for (cx, cy, a) in tracks {
            let mut w: f64 = 9.0;
            for da in [-38.0, 0.0, 38.0] {
                let t: f64 = f64::to_radians(a + da);
                let u = (x - cx) * t.cos() + (y - cy) * t.sin();
                let vv = -(x - cx) * t.sin() + (y - cy) * t.cos();
                w = w.min(vv.hypot(u - u.clamp(0.0, 1.7)) + 0.07 * u.clamp(0.0, 2.0));
            }
            z = z - 0.34 * smoothstep(0.42, 0.15, w) + 0.06 * (-((w - 0.58) / 0.16).powi(2)).exp();
        }
        let e = smoothstep(r + 0.1, r - 1.2, (x * x + y * y).sqrt()).powf(0.7);
        (z + 0.3) * e - 0.3
    }
}

/// Pebbled hide: raised grains with furrows between, laid on the surface of the whole field.
fn pebble(f: &mut Field, seed: u64, amp: f64, cell: f64, within: Option<(V3, f64)>) {
    let (n1, n2) = (Noise3::new(cell, seed), Noise3::new(2.4 * cell, seed + 1));
    f.map(|p, d| {
        let near = d.abs() < 0.5 && within.is_none_or(|(o, r)| (p - o).dot(p - o) < r * r);
        if near { d - amp * (n1.at(p).abs().powf(0.7) * 1.5 - 0.6 + 0.5 * n2.at(p)) } else { d }
    });
}

/// Hooked claw from p along d, curling toward dn.
fn claw(cfg: &Cfg, f: &mut Field, p: V3, d: V3, dn: V3, ln: f64) {
    let r = cfg.pick(0.36, 0.52);
    f.add(
        limbs::limb(
            &[p - d * 0.3, p + d * 0.4 * ln + dn * 0.02, p + d * 0.8 * ln + dn * 0.22 * ln, p + d * ln + dn * 0.55 * ln],
            &[r, r, cfg.pick(0.31, 0.5), cfg.pick(0.25, 0.46)],
            4,
        ),
        0.04,
    );
}

/// Long three-fingered hand. c: middle of the palm; M columns: fingers, side, back of the hand. The fingers start at
/// the end of the palm, fan by `fan` degrees and bend toward the palm by the joint angles `curl`.
fn hand(cfg: &Cfg, f: &mut Field, c: V3, m: M3, l: f64, fan: f64, curl: [f64; 3], claw_len: f64, thumb: f64) {
    let [fw, sd, bk] = m.0;
    f.add(Ellipsoid(c, v(1.15, 1.0, 0.52), m), 0.3);
    let r = cfg.pick(0.37, 0.5);
    for t in [-1.0_f64, 0.0, 1.0] {
        let a = (fan * t).to_radians();
        let d = fw * a.cos() + sd * a.sin();
        let mut p = vec![c - fw * 0.5 + sd * 0.3 * t + bk * 0.2, c + fw * 0.75 + sd * 0.62 * t + bk * 0.12];
        let ln = l * (if t == 0.0 { 1.0 } else { 0.87 });
        let mut ang: f64 = 0.0;
        for (q, da) in [0.42, 0.33, 0.25].into_iter().zip(curl) {
            ang += f64::to_radians(da);
            p.push(p[p.len() - 1] + (d * ang.cos() - bk * ang.sin()) * ln * q);
        }
        f.add(limbs::limb(&p, &[0.36, r * 1.12, r * 1.02, r * 1.0, r * 0.92], 5), 0.12);
        for q in p[1..4].iter().copied() {
            f.add(Sphere(q + bk * 0.06, r * 1.17), 0.12); // knuckles
        }
        let e = (p[p.len() - 1] - p[p.len() - 2]).unit();
        claw(cfg, f, p[p.len() - 1], e, (-bk * ang.cos() - d * ang.sin()).unit(), claw_len);
    }
    let s = sd * thumb;
    let p = vec![c - fw * 0.5 + s * 0.5, c + fw * 0.05 + s * 1.25 - bk * 0.25, c + fw * 0.85 + s * 1.75 - bk * 0.75];
    f.add(limbs::limb(&p, &[0.5, r * 1.15, r], 5), 0.15);
    claw(cfg, f, p[p.len() - 1], (p[p.len() - 1] - p[p.len() - 2]).unit(), (-bk - s * 0.4).unit(), claw_len * 0.85);
}

fn leg(cfg: &Cfg, f: &mut Field, sx: f64, p: &dyn Fn(f64, f64, f64) -> V3, top: &dyn Fn(f64, f64) -> f64) {
    let (hip, kn, hk) = (p(sx * 1.5, 4.0, 5.4), p(sx * 4.5, -0.5, 7.5), p(sx * 4.5, 3.9, 3.2));
    let mut m = p(sx * 4.6, 0.4, 0.0);
    m[2] = top(m[0], m[1]) + 0.62;
    f.apply_ops(&[
        add(limbs::limb(&[hip, (hip + kn) / 2.0 + v(sx * 0.35, 0.3, 0.5), kn], &[1.75, 1.7, 0.86], 6), 0.7),
        add(
            limbs::limb(
                &[hip + v(sx * 0.5, 0.6, 0.6), (hip + kn) / 2.0 + v(sx * 0.9, 0.2, 0.3), kn + v(0.0, 0.3, 0.0)],
                &[0.8, 0.95, 0.4],
                6,
            ),
            0.4,
        ),
        add(Ellipsoid(kn + v(0.0, -0.15, 0.1), v(0.78, 0.85, 0.85), M3::ID), 0.25),
        add(limbs::limb(&[kn, kn + (hk - kn) * 0.4 + v(sx * 0.05, 0.1, -0.35), hk], &[0.8, 0.98, 0.5], 6), 0.25),
        add(limbs::limb(&[kn + (hk - kn) * 0.3 + v(0.0, 0.0, -0.5), hk + v(0.0, 0.15, 0.1)], &[0.5, 0.42], 3), 0.3),
        add(Sphere(hk + v(0.0, 0.2, 0.05), 0.6), 0.2),
        add(limbs::limb(&[hk, (hk + m) / 2.0 + v(0.0, 0.2, 0.05), m], &[0.55, 0.55, 0.66], 5), 0.2),
    ]);
    let r = cfg.pick(0.42, 0.52);
    for t in [-30.0_f64, 0.0, 30.0] {
        let a = (-90.0 + sx * 10.0 + t).to_radians();
        let d = v(a.cos(), a.sin(), 0.0);
        let ln = if t == 0.0 { 1.0 } else { 0.86 };
        let mut q = vec![m, m + d * 0.95 * ln + v(0.0, 0.0, 0.22), m + d * 1.9 * ln];
        q[2][2] = top(q[2][0], q[2][1]) + 0.36;
        f.add(limbs::limb(&q, &[0.55, r * 1.15, r], 5), 0.12);
        f.add(Sphere(q[1] + v(0.0, 0.0, 0.05), r * 1.2), 0.12);
        claw(cfg, f, q[2] + v(0.0, 0.0, 0.06), d, v(0.0, 0.0, -1.0), 1.0);
    }
    let d = v(0.0, 1.0, 0.0); // dewclaw
    claw(cfg, f, m + d * 0.35 + v(0.0, 0.0, 0.1), d, v(0.0, 0.0, -1.0), 0.7);
}

/// Local frame: -y forward, z up. Returns the local-to-world map.
fn head(cfg: &Cfg, f: &mut Field, c: V3, m: M3, s: f64) -> impl Fn(f64, f64, f64) -> V3 + use<> {
    let p = move |x: f64, y: f64, z: f64| c + m * v(x, y, z) * s;
    let e = |q: V3, r: V3, rr: Option<M3>| {
        Ellipsoid(
            p(q[0], q[1], q[2]),
            r * s,
            match rr {
                Some(rr) => m * rr,
                None => m,
            },
        )
    };
    let d = |x: f64, y: f64, z: f64| (m * v(x, y, z)).unit();
    let mut ops = vec![
        add(e(v(0.0, 0.75, 0.55), v(1.5, 2.15, 1.35), Some(rot(-14.0, 0.0, 0.0))), 0.5),
        add(e(v(0.0, -0.6, 0.15), v(1.45, 1.35, 1.1), None), 0.4),
        add(e(v(0.0, -1.75, -0.28), v(0.92, 1.35, 0.62), Some(rot(10.0, 0.0, 0.0))), 0.45),
        add(e(v(0.0, -1.25, -1.6), v(0.8, 1.55, 0.42), Some(rot(24.0, 0.0, 0.0))), 0.2),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(
            limbs::limb(&[p(sx * 1.35, 0.1, -0.1), p(sx * 1.2, -0.3, -0.75), p(sx * 0.72, -0.9, -1.35)], &[0.45, 0.5, 0.36], 4),
            0.25,
        ));
        ops.push(add(
            limbs::limb(&[p(sx * 0.2, -1.75, 0.45), p(sx * 0.95, -1.35, 1.05), p(sx * 1.6, -0.2, 1.35)], &[0.3, 0.38, 0.3], 5),
            0.25,
        ));
    }
    f.apply_ops(&ops);
    let o = p(0.0, 0.3, 0.7);
    pebble(f, 77, 0.03, 0.27, Some((o, 2.5 * s)));
    f.sub(e(v(0.0, -2.05, -1.02), v(0.74, 1.5, 0.36), Some(rot(15.0, 0.0, 0.0))), 0.12); // gape
    for sx in [-1.0, 1.0] {
        // eye: a great slanting almond with a rim
        let eo = p(sx * 0.95, -1.08, 0.38);
        let b = basis(d(sx * 0.75, -1.0, 0.12), d(sx * 0.55, 0.12, 1.0));
        let (sock, ball) = (v(0.55, 0.95, 0.5) * s, v(0.47, 0.84, 0.55) * s);
        f.sub(Ellipsoid(eo + b.0[2] * 0.42 * s, sock, b), 0.1);
        f.add(Ellipsoid(eo + b.0[2] * 0.12 * s, ball, b), 0.0);
        let mut rim: Vec<V3> = Vec::new();
        for t in linspace(0.0, 2.0 * PI, 19) {
            let o = eo + b.0[0] * 0.6 * s * t.cos() + b.0[1] * 1.0 * s * t.sin();
            let q = f.surface_point(o - b.0[2] * 0.3, b.0[2], 2.0);
            rim.push(q.unwrap_or(o));
        }
        f.add(Tube::new(&rim, &vec![cfg.pick(0.15, 0.2); rim.len()], false), 0.12);
        f.sub(limbs::limb(&[p(sx * 0.2, -3.05, -0.05), p(sx * 0.36, -2.7, 0.25)], &[0.13, 0.12], 3), 0.05); // slit nostril
        f.sub(Ellipsoid(p(sx * 1.5, 0.75, 0.05), v(0.3, 0.32, 0.45) * s, m), 0.12); // earhole
        for i in 0..3 {
            // wrinkles of the snarl
            f.sub(
                Tube::new(
                    &[p(sx * 0.12, -2.2 + 0.36 * i as f64, 0.42), p(sx * 0.6, -2.35 + 0.36 * i as f64, 0.05)],
                    &[0.09, 0.07],
                    false,
                ),
                0.08,
            );
        }
    }
    // teeth: two rows round the jaws, long fangs in front
    let (r0, r1) = (cfg.pick(0.23, 0.4), cfg.pick(0.16, 0.36));
    let n = cfg.choose(4, 2);
    for sx in [-1.0, 1.0] {
        for i in 0..n {
            let q = i as f64 / (n as f64 - 1.0).max(1.0);
            let up = p(sx * (0.42 + 0.3 * q), -2.62 + 1.2 * q, -0.68);
            let ln = (if i == 0 { 1.05 } else { 0.5 }) * s;
            f.add(
                limbs::limb(
                    &[up + d(0.0, 0.0, 1.0) * 0.15, up - d(0.0, 0.0, 1.0) * ln * 0.55, up - d(0.0, -0.2, 1.0) * ln],
                    &[r0 * (if i == 0 { 1.35 } else { 1.0 }), r0, r1],
                    3,
                ),
                0.04,
            );
            let lo = p(sx * (0.32 + 0.28 * q), -2.45 + 1.1 * q, -1.78 + 0.35 * q);
            f.add(limbs::limb(&[lo - d(0.0, 0.0, 1.0) * 0.1, lo + d(0.0, 0.05, 1.0) * 0.52 * s], &[r0, r1], 2), 0.04);
        }
    }
    // tongue: hollow-pointed, out over the lower jaw
    f.add(
        limbs::limb(
            &[p(0.0, -0.8, -1.05), p(0.0, -2.1, -1.35), p(0.05, -3.0, -1.75), p(0.22, -3.35, -2.5), p(0.3, -3.2, -3.15)],
            &[0.4, 0.38, 0.36, cfg.pick(0.31, 0.48), cfg.pick(0.27, 0.46)],
            5,
        ),
        0.06,
    );
    p
}

/// Three ranks of quills along the back line [(point, outward), ...], ordered from the crown to the tail root.
fn quills(cfg: &Cfg, f: &mut Field, line: &[(V3, V3)], rng: &mut Rng) {
    let n = line.len();
    let tip = cfg.pick(0.27, 0.47);
    for (row, off) in [(0.0, 0.0), (-1.0, 0.5), (1.0, 0.5)] {
        for i in 0..n {
            let q = (i as f64 + off).min(n as f64 - 1.0);
            let j = (q as usize).min(n - 2);
            let p = line[j].0 + (line[j + 1].0 - line[j].0) * (q - j as f64);
            let o = (line[j].1 + (line[j + 1].1 - line[j].1) * (q - j as f64)).unit();
            let t = (line[j + 1].0 - line[j].0).unit(); // toward the tail
            let u = q / (n as f64 - 1.0);
            let ln = (2.5 + 2.6 * (-((u - 0.36) / 0.24).powi(2)).exp() - 1.1 * u)
                * (if row != 0.0 { 0.8 } else { 1.0 })
                * rng.uniform(0.9, 1.1);
            let d = (o + t * 0.45 + v(row * 0.62, 0.0, 0.0) + rng.normal3(0.0, 1.0) * 0.05).unit();
            let s = f.surface_point(p, d, 3.2);
            let Some(s) = s else {
                continue;
            };
            let r = (if row == 0.0 { 0.47 } else { 0.42 }) * cfg.pick(1.0, 1.25);
            f.add(Sphere(s, r * 1.4), 0.2);
            f.add(
                limbs::limb(&[s - d * 0.4, s + d * ln * 0.45, s + d * ln * 0.95 + t * 0.16 * ln], &[r, r * 0.88, tip], 5),
                0.08,
            );
        }
    }
}

fn creature(
    cfg: &Cfg,
    f: &mut Field,
    pp: &dyn Fn(f64, f64, f64) -> V3,
    top: &dyn Fn(f64, f64) -> f64,
    rng: &mut Rng,
    seed: u64,
) -> f64 {
    // torso
    f.apply_ops(&[
        add(
            limbs::limb(
                &[pp(0.0, 4.9, 4.9), pp(0.0, 4.2, 7.0), pp(0.0, 2.4, 9.0), pp(0.0, -0.2, 10.0), pp(0.0, -1.9, 10.9)],
                &[1.75, 1.5, 2.1, 2.2, 1.45],
                8,
            ),
            0.0,
        ),
        add(Ellipsoid(pp(0.0, 0.6, 9.0), v(2.45, 2.5, 2.2), rot(25.0, 0.0, 0.0)), 0.5),
        add(Ellipsoid(pp(0.0, 2.0, 6.3), v(2.15, 2.1, 1.95), M3::ID), 0.35),
        add(limbs::limb(&[pp(0.0, -1.2, 10.6), pp(0.0, -2.5, 11.9), pp(0.1, -3.2, 13.0)], &[1.5, 1.05, 1.15], 5), 0.5),
    ]);
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(pp(sx * 1.45, 4.6, 6.7), v(0.5, 0.75, 0.95), rot(30.0, 0.0, 0.0)), 0.3); // hip bone
    }
    // ribs, laid on the surface of the chest
    let mut ribs: Vec<Tube> = Vec::new();
    for i in 0..6 {
        let o = pp(0.0, 2.7 - 0.72 * i as f64, 8.75 + 0.32 * i as f64);
        let ax = v(0.0, -1.0, 0.42).unit();
        for sx in [-1.0, 1.0] {
            let mut pts: Vec<V3> = Vec::new();
            for a in linspace(35.0, 150.0, 10) {
                let t = a.to_radians();
                let d = v(sx * t.sin(), 0.0, 0.0) + ax.cross(v(-1.0, 0.0, 0.0)) * t.cos() + ax * 0.35 * (a - 35.0) / 115.0;
                if let Some(q) = f.surface_point(o, d, 4.0) {
                    pts.push(q);
                }
            }
            ribs.push(Tube::new(
                &pts,
                &linspace(0.0, 1.0, pts.len()).map(|w| interp(w, &[0.0, 0.5, 1.0], &[0.27, 0.38, 0.22])).collect::<Vec<_>>(),
                false,
            ));
        }
    }
    for r in ribs {
        f.add(r, 0.18);
    }
    // legs, arms
    for sx in [-1.0, 1.0] {
        leg(cfg, f, sx, pp, top);
    }
    let arms = [
        (pp(-2.3, -0.7, 10.4), pp(-5.6, -0.6, 8.4), pp(-4.1, -3.4, 5.6)),
        (pp(2.3, -0.7, 10.4), pp(5.6, 0.4, 9.0), pp(7.2, -1.7, 11.3)),
    ];
    for (sx, (a, b, c)) in [-1.0, 1.0].into_iter().zip(arms) {
        let m = (a + b) / 2.0;
        let e = (b - (a + c) / 2.0).unit();
        f.apply_ops(&[
            add(Ellipsoid(a, v(1.15, 1.1, 1.15), M3::ID), 0.5),
            add(limbs::limb(&[a + v(-sx * 1.2, 0.9, 0.5), a + v(0.0, 0.3, 0.4)], &[0.7, 0.8], 3), 0.5),
            add(limbs::limb(&[a, m, b], &[0.95, 0.72, 0.52], 6), 0.3),
            add(limbs::limb(&[a + (b - a) * 0.3 - e * 0.25, a + (b - a) * 0.6 - e * 0.28, b], &[0.55, 0.55, 0.3], 4), 0.25),
            add(Sphere(b + e * 0.18, 0.56), 0.18),
            add(limbs::limb(&[b, b + (c - b) * 0.32 + e * 0.1, c], &[0.55, 0.76, 0.42], 6), 0.2),
        ]);
    }
    // tail: lashing round over the dirt on its left
    let tl = vec![
        pp(0.0, 5.0, 5.4),
        pp(0.2, 6.6, 3.9),
        pp(1.6, 7.4, 1.9),
        pp(4.2, 6.7, 1.1),
        pp(6.6, 3.9, 0.9),
        pp(7.7, 0.9, 1.0),
        pp(8.9, -1.2, 1.7),
    ];
    f.add(limbs::limb(&tl, &[1.15, 0.85, 0.7, 0.62, 0.54, 0.48, cfg.pick(0.3, 0.5)], 7), 0.5);
    pebble(f, seed + 11, cfg.pick(0.05, 0.04), 0.27, None);
    // scutes in rows beside the backbone, and down the tail
    let line = vec![
        pp(0.0, -3.3, 12.6),
        pp(0.0, -2.4, 11.6),
        pp(0.0, -1.0, 10.6),
        pp(0.0, 0.6, 9.7),
        pp(0.0, 2.2, 8.8),
        pp(0.0, 3.4, 7.7),
        pp(0.0, 4.2, 6.6),
        pp(0.0, 4.7, 5.4),
    ];
    let outw = vec![
        v(0.0, 0.75, 0.75),
        v(0.0, 0.6, 0.85),
        v(0.0, 0.4, 0.95),
        v(0.0, 0.45, 0.95),
        v(0.0, 0.6, 0.8),
        v(0.0, 0.85, 0.55),
        v(0.0, 0.97, 0.3),
        v(0.0, 1.0, 0.1),
    ];
    for i in 1..line.len() {
        for sx in [-1.0, 1.0] {
            for (j, t) in [0.95, 1.5].into_iter().enumerate() {
                for u in [0.0, 0.5] {
                    let k = i.min(line.len() - 2);
                    let p = line[k] + (line[k + 1] - line[k]) * u;
                    if let Some(q) = f.surface_point(p, outw[i] + v(sx * t, 0.0, 0.0), 3.5) {
                        f.add(Sphere(q, 0.27 - 0.04 * j as f64), 0.1);
                    }
                }
            }
        }
    }
    // head
    let mm = rot(8.0, -5.0, 14.0);
    let s: f64 = 1.2;
    let hc = pp(0.15, -4.0, 13.7);
    let l = head(cfg, f, hc, mm, s);
    // quills
    let crown = [(-0.55, -0.1, 1.0), (0.6, 0.35, 1.0), (1.7, 0.9, 0.7)]
        .into_iter()
        .map(|(y, a, b)| (l(0.0, y, 0.9), mm * v(0.0, a, b)))
        .collect::<Vec<_>>();
    let back = line[1..].iter().copied().zip(outw[1..].iter().copied()).collect::<Vec<_>>();
    let mut dense: Vec<(V3, V3)> = Vec::new();
    for (a, b) in back[..back.len() - 1].iter().copied().zip(back[1..].iter().copied()) {
        dense.push(a);
        dense.push(((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0));
    }
    quills(
        cfg,
        f,
        &{
            let mut all: Vec<(V3, V3)> = crown;
            all.extend(dense);
            all.extend(back[back.len() - 1..].to_vec());
            all
        },
        rng,
    );
    // hands: one closed over the goat's neck, one raised
    let c = pp(-3.6, -4.5, 4.55);
    let (fw, bk) = (v(-0.12, -1.0, -0.12).unit(), v(0.0, -0.1, 1.0));
    f.add(limbs::limb(&[arms[0].2, c + v(0.0, 0.35, 0.1)], &[0.45, 0.6], 4), 0.2);
    let bb = basis(bk, fw);
    hand(cfg, f, c, M3([bb.0[1], -bb.0[0], bb.0[2]]), 2.7, 26.0, [18.0, 38.0, 30.0], 1.3, 1.0);
    let w = arms[1].2;
    let (fw, bk) = (v(0.25, -0.12, 1.0).unit(), v(0.25, 1.0, 0.25).unit());
    let c = w + fw * 1.0;
    let bb = basis(bk, fw);
    f.add(limbs::limb(&[w, c], &[0.45, 0.6], 4), 0.2);
    hand(cfg, f, c, M3([bb.0[1], bb.0[0], bb.0[2]]), 3.2, 27.0, [8.0, 24.0, 26.0], 1.5, 1.0);
    l(0.0, 0.6, 1.95)[2]
}

/// A drained nanny goat on her right side: head to -x, legs toward the viewer.
fn goat(cfg: &Cfg, g: &mut Field, pp: &dyn Fn(f64, f64, f64) -> V3, seed: u64) {
    let p0 = pp;
    let pp = |x: f64, y: f64, z: f64| p0(x + 0.9, y + 0.1, z);
    let mut f = Field::new(p0(-11.4, -11.4, -0.6), p0(8.4, -1.4, 7.0), g.h);
    f.apply_ops(&[
        add(limbs::limb(&[pp(-2.9, -5.5, 2.1), pp(-0.2, -5.5, 2.15), pp(2.6, -5.2, 2.1)], &[1.95, 2.1, 1.85], 6), 0.0),
        add(Ellipsoid(pp(-0.1, -6.3, 1.7), v(2.6, 1.7, 1.6), M3::ID), 0.4),
        add(Ellipsoid(pp(3.4, -5.3, 2.1), v(1.55, 1.75, 1.75), M3::ID), 0.4),
        add(Ellipsoid(pp(2.9, -7.0, 1.7), v(0.85, 0.75, 0.9), M3::ID), 0.25),
        add(limbs::limb(&[pp(-3.6, -5.2, 2.2), pp(-5.2, -5.0, 2.3), pp(-6.7, -4.9, 1.9)], &[1.65, 1.2, 1.0], 6), 0.4),
    ]); // udder
    // legs: near pair over far pair
    let lr = vec![0.95, 0.6, 0.45, 0.47, 0.42];
    for (pts, q) in [
        (vec![v(-3.3, -6.4, 2.9), v(-3.4, -8.0, 2.5), v(-3.9, -9.2, 2.1), v(-3.2, -10.1, 1.35), v(-2.9, -10.6, 1.0)], lr.clone()),
        (vec![v(-3.0, -6.4, 1.2), v(-2.2, -7.9, 0.95), v(-1.6, -9.0, 0.95), v(-1.2, -10.0, 0.95), v(-0.9, -10.6, 0.95)], lr),
        (
            vec![v(3.6, -6.0, 2.8), v(3.3, -7.6, 2.3), v(4.8, -8.4, 1.8), v(4.5, -9.4, 1.3), v(4.4, -10.0, 1.1)],
            vec![1.35, 0.85, 0.5, 0.45, 0.42],
        ),
        (
            vec![v(3.4, -6.0, 1.3), v(1.9, -7.8, 1.0), v(2.6, -9.0, 0.95), v(2.2, -9.9, 0.95), v(2.0, -10.5, 0.95)],
            vec![1.3, 0.8, 0.5, 0.45, 0.42],
        ),
    ] {
        let p = pts.iter().copied().map(|a| pp(a[0], a[1], a[2])).collect::<Vec<_>>();
        f.add(limbs::limb(&p, &q, 5), 0.3);
        f.add(Sphere(p[2], 0.55), 0.15);
        let d = (p[p.len() - 1] - p[p.len() - 2]).unit();
        f.add(limbs::limb(&[p[p.len() - 1] - d * 0.15, p[p.len() - 1] + d * 0.45], &[0.5, 0.56], 2), 0.05); // hoof
        f.sub(
            limbs::limb(
                &[p[p.len() - 1] + d * 1.05 - v(0.0, 0.0, 0.4), p[p.len() - 1] + d * 1.05 + v(0.0, 0.0, 0.6)],
                &[0.16, 0.16],
                2,
            ),
            0.04,
        );
    }
    f.add(limbs::limb(&[pp(4.7, -4.6, 2.5), pp(5.7, -4.3, 2.2), pp(6.2, -4.5, 1.3)], &[0.55, 0.5, 0.32], 4), 0.2); // scut
    for i in 0..5 {
        // ribs under the drained hide
        let x = -2.2 + 0.85 * i as f64;
        let pts = linspace(-0.5, 1.3, 8)
            .filter_map(|t: f64| f.surface_point(pp(x, -5.6, 2.0), v(0.1 * t, -t.sin(), t.cos()), 3.5))
            .collect::<Vec<_>>();
        f.add(Tube::new(&pts, &vec![0.2; pts.len()], false), 0.22);
    }
    // head, wrenched back
    let (mf, cu) = (v(-0.42, -0.9, -0.03).unit(), v(-0.88, 0.42, 0.2));
    let bb = basis(-mf, cu); // columns: side, crown, back of the head
    let c = pp(-7.6, -5.3, 1.95);
    let qq =
        |fwd: f64, up: f64, sd: f64| c + mf * fwd + bb.0[1] * up + bb.0[0] * sd * (if bb.0[0][2] > 0.0 { 1.0 } else { -1.0 });
    f.apply_ops(&[
        add(Ellipsoid(qq(0.1, 0.25, 0.0), v(0.98, 1.05, 1.3), bb), 0.35),
        add(limbs::limb(&[qq(0.6, 0.0, 0.0), qq(2.2, -0.35, 0.0)], &[0.85, 0.6], 4), 0.3),
        add(limbs::limb(&[qq(0.2, -0.6, 0.0), qq(1.9, -0.85, 0.0)], &[0.55, 0.42], 4), 0.2),
    ]);
    // hide: short hair combed along the body
    let n1 = Noise3::new(0.3, seed + 21);
    f.map(|w, dist| {
        let near = dist.abs() < 0.4;
        if near { dist - cfg.pick(0.11, 0.07) * n1.at(v(0.24 * w[0] + 0.1 * w[2], w[1] + 0.1 * w[0], w[2])) } else { dist }
    });
    f.sub(limbs::limb(&[qq(2.9, -0.5, 0.0), qq(2.1, -0.68, 0.45), qq(1.3, -0.72, 0.75)], &[0.12, 0.13, 0.09], 4), 0.04); // mouth
    f.sub(Ellipsoid(qq(2.65, 0.0, 0.42), v(0.14, 0.12, 0.24), bb), 0.04);
    let e = qq(0.75, 0.4, 0.82);
    f.sub(Sphere(e, 0.42), 0.08);
    f.add(Sphere(e - v(0.0, 0.0, 0.12), 0.36), 0.02);
    f.sub(limbs::limb(&[e - mf * 0.2 + v(0.0, 0.0, 0.27), e + mf * 0.2 + v(0.0, 0.0, 0.27)], &[0.08, 0.08], 2), 0.02); // slot pupil
    f.add(
        limbs::limb(&[qq(-0.15, 0.5, 0.85), qq(-0.8, 0.35, 1.45), qq(-1.6, -0.1, 1.45)], &[0.36, 0.48, cfg.pick(0.3, 0.48)], 5),
        0.1,
    ); // ear
    for (sd, tw) in [(0.42, 0.55), (-0.42, -0.1)] {
        // horns
        let p =
            vec![qq(0.15, 0.95, sd), qq(0.1, 1.9, sd + 0.3 * tw), qq(-0.55, 2.75, sd + 0.8 * tw), qq(-1.6, 3.1, sd + 1.3 * tw)];
        let r = vec![0.52, 0.48, 0.4, cfg.pick(0.29, 0.46)];
        f.add(limbs::limb(&p, &r, 6), 0.08);
        // the segments of the horn's limb
        let q = spline(&p, 6);
        let rs = linspace(0.0, 1.0, q.len())
            .map(|u| interp(u, &linspace(0.0, 1.0, r.len()).collect::<Vec<_>>(), &r))
            .collect::<Vec<_>>();
        for i in (2..q.len() - 4).step_by(2) {
            // growth rings
            f.add(Ring(q[i], (q[i + 1] - q[i]).unit(), rs[i], 0.09), 0.05);
        }
    }
    for i in 0..3 {
        // beard
        f.add(
            limbs::limb(
                &[
                    qq(1.75 - 0.25 * i as f64, -1.0, 0.1 * i as f64),
                    qq(1.9 - 0.3 * i as f64, -1.4, 0.05),
                    qq(2.0 - 0.4 * i as f64, -1.85, -0.25),
                ],
                &[0.36, 0.34, cfg.pick(0.27, 0.46)],
                4,
            ),
            0.1,
        );
    }
    // collar and bell, thrown forward on the dirt; punctures
    let a = v(-1.0, 0.05, -0.12).unit();
    let cc = pp(-4.05, -5.15, 2.25);
    let mut pts: Vec<V3> = Vec::new();
    let b2 = basis(a, v(0.0, 0.0, 1.0));
    for t in linspace(0.0, 2.0 * PI, 28) {
        if let Some(q) = f.surface_point(cc, b2.0[0] * t.cos() + b2.0[1] * t.sin(), 2.6) {
            pts.push(q);
        }
    }
    f.add(Tube::new(&pts, &vec![cfg.pick(0.3, 0.42); pts.len()], false), 0.04);
    let b = pp(-5.0, -7.6, 1.35);
    let ax = v(-0.35, -1.0, -0.2).unit();
    f.add(limbs::limb(&[pp(-4.3, -6.5, 1.9), b - ax * 0.6], &[0.36, 0.36], 3), 0.06);
    f.add(limbs::limb(&[b - ax * 0.55, b + ax * 0.2, b + ax * 0.8], &[0.5, 0.68, 0.9], 4), 0.05);
    f.sub(Sphere(b + ax * 1.75, 0.72), 0.05);
    for (x, d) in [(-6.8, v(0.0, -0.5, 0.87)), (-6.7, v(0.0, -1.0, 0.0))] {
        // the two fang marks, side by side
        if let Some(q) = f.surface_point(pp(x, -5.0, 2.0), d, 2.4) {
            f.add(Sphere(q, 0.38), 0.12);
            f.sub(Sphere(q + d.unit() * 0.36, 0.23), 0.05);
        }
    }
    paste(g, &f, 0.12);
}

/// `part`, shifted to the nodes of g at or before its corner, joined to g with blend k.
fn paste(g: &mut Field, part: &Field, k: f64) {
    let (lo, h, n) = (g.lo, g.h, part.n);
    let first: [i64; 3] = std::array::from_fn(|i| ((part.lo[i] + 1e-6 - lo[i]) / h).floor().clamp(0.0, g.n[i] as f64) as i64);
    g.map(|p, d| {
        let at: [i64; 3] = std::array::from_fn(|i| ((p[i] - lo[i]) / h).round() as i64 - first[i]);
        if (0..3).all(|i| at[i] >= 0 && at[i] < n[i] as i64) {
            let [x, y, z] = at.map(|i| i as usize);
            smin(d, f64::from(part.d[(x * n[1] + y) * n[2] + z]), k)
        } else {
            d
        }
    });
}

/// A split rail or post from a to b: half width w, half thickness t, long grain, splintered at b if snap > 0.
fn split(cfg: &Cfg, a: V3, b: V3, w: f64, t: f64, seed: u64, snap: f64, up: V3) -> impl Prim + 'static {
    let ln = (b - a).len();
    let bb = basis(b - a, up);
    let (n1, n2) = (Noise3::new(0.42, seed), Noise3::new(1.3, seed + 1));
    let drop = snap * cfg.pick(0.75, 0.4);
    let rail = move |p: V3| {
        let V3([x, y, z]) = bb.inv(p - a);
        let g = n1.at(v(x, y, 0.1 * z));
        let side =
            smax(x.abs() - t - 0.1 * n2.at(v(x, y, 0.3 * z)), y.abs() - w - 0.1 * n2.at(v(y, x, 0.3 * z + 9.0)), 0.22) + 0.13 * g;
        let end = (-z).max(z - ln + drop * (0.5 + 1.1 * n1.at(v(1.4 * x + 7.0, 1.4 * y, 0.0 * z))));
        smax(side, end, 0.1) * 0.75
    };
    let e = bb.extent(v(t, w, ln / 2.0)) + V3::splat(0.3);
    Func(rail, (a + b) / 2.0 - e, (a + b) / 2.0 + e)
}

fn pen(cfg: &Cfg, g: &mut Field, p: &dyn Fn(f64, f64, f64) -> V3, seed: u64) {
    g.add(split(cfg, p(-6.9, 6.7, -0.3), p(-7.2, 6.8, 7.8), 0.8, 0.75, seed, 0.0, v(0.5, 1.0, 0.0)), 0.12);
    g.add(split(cfg, p(4.4, 9.3, -0.3), p(4.0, 9.6, 7.0), 0.75, 0.7, seed + 3, 0.0, v(-0.3, 1.0, 0.0)), 0.12);
    g.add(split(cfg, p(-9.0, 5.6, 5.7), p(5.6, 10.1, 5.9), 0.62, 0.52, seed + 6, 0.0, v(0.0, 0.0, 1.0)), 0.05);
    g.add(split(cfg, p(-8.7, 6.0, 2.9), p(-3.6, 7.9, 2.5), 0.62, 0.52, seed + 9, 0.9, v(0.0, 0.0, 1.0)), 0.05); // broken lower rail
    g.add(split(cfg, p(4.9, 9.6, 2.7), p(0.4, 9.2, 0.7), 0.6, 0.52, seed + 12, 0.9, v(0.0, 0.0, 1.0)), 0.08);
    // prickly pear
    let pad = |g: &mut Field, c: V3, r: f64, yaw: f64, lean: f64, fruit: usize| {
        let m = rot(lean, 0.0, 0.0);
        let m = rot(0.0, 0.0, yaw) * m;
        let th = cfg.pick(0.48, 0.6);
        g.add(Ellipsoid(c, v(r * 0.82, th, r), m), 0.12);
        for i in -3..4 {
            for j in -3_i32..4 {
                let (u, vv) = ((i as f64 + 0.5 * j.rem_euclid(2) as f64) * 0.62, j as f64 * 0.55);
                if (u / (0.82 * r)).powi(2) + (vv / r).powi(2) > 0.75 {
                    continue;
                }
                let w = th * (1.0 - (u / (0.82 * r)).powi(2) - (vv / r).powi(2)).sqrt();
                for sy in [-1.0, 1.0] {
                    g.add(Sphere(c + m * v(u, sy * w, vv), 0.17), 0.06);
                }
            }
        }
        for i in 0..fruit {
            let t: f64 = (i as f64 - (fruit as f64 - 1.0) / 2.0) * 0.62;
            let q = c + m * v(0.8 * r * t.sin(), 0.0, r * t.cos());
            let d = m * v(t.sin(), 0.0, t.cos());
            g.add(limbs::limb(&[q - d * 0.1, q + d * 0.55], &[0.36, 0.42], 2), 0.06);
        }
    };
    pad(g, p(8.4, 5.4, 1.9), 1.75, 35.0, 4.0, 0);
    pad(g, p(7.6, 5.0, 4.7), 1.5, 50.0, -6.0, 3);
    pad(g, p(9.1, 5.7, 4.2), 1.15, 5.0, 8.0, 2);
    let mut rng = Rng::new(seed);
    for (x, y, s) in [(-9.6, 2.2, 0.9), (-8.8, 3.4, 0.55), (9.9, 2.6, 0.7), (-2.4, 9.9, 0.6), (-8.6, -1.2, 0.6), (9.9, -0.6, 0.5)]
    {
        let (rx, ry) = (rng.uniform(-15.0, 15.0), rng.uniform(-15.0, 15.0));
        let turn = rot(rx, ry, rng.uniform(0.0, 180.0));
        g.add(Ellipsoid(p(x, y, 0.55), v(1.1, 0.85, 0.65) * s, turn), 0.12);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1995;
    let mut st = State::default();
    let d = DIAM;
    let (_, h, r_top) = base_dims(d);
    let mut rng = Rng::new(seed);
    let p = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let box_ = (v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 20.5), cfg.vox(0.07));
    let land = std::sync::Arc::new(ground(r_top, seed));
    let top = |x: f64, y: f64| h + land(x, y);
    let mut f = Field::new(box_.0, box_.1, box_.2);
    st.head_top = creature(cfg, &mut f, &p, &top, &mut rng, seed) - h;
    let mut g = Field::new(box_.0, box_.1, box_.2);
    let dirt = land.clone();
    g.add(Func(move |q: V3| (q[2] - h - dirt(q[0], q[1])) * 0.85, v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 1.6)), 0.0);
    pen(cfg, &mut g, &p, seed);
    goat(cfg, &mut g, &p, seed);
    f.d.iter_mut().zip(&g.d).for_each(|(a, &b)| *a = smin(f64::from(*a), f64::from(b), 0.06) as f32);
    f.map(|q, dist| {
        let lim = (h - 0.5 - q[2]).max((q[0].powi(2) + q[1].powi(2)).sqrt() - (r_top - 0.25));
        dist.max(lim)
    });
    let grow = cfg.pick(0.04, 0.12) as f32;
    f.d.iter_mut().for_each(|d| *d -= grow);
    f.map(|q, dist| {
        let lim = (h - 0.5 - q[2]).max((q[0].powi(2) + q[1].powi(2)).sqrt() - (r_top - 0.25));
        dist.max(lim)
    });
    f.fill_voids();
    let base = textured_base(d, Style::Earth, seed, cfg)?;
    let m = common::largest(base.union(&f.to_solid()?));
    figure(if !cfg.draft { m.simplify(0.005) } else { m }, &[("head_top", st.head_top)])
}

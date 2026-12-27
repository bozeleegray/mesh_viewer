//! Umber Hulk, Large, 50 mm base: a burrowing horror of the Underdark, part ape and part beetle, with four eyes whose
//! gaze scrambles the mind.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::monster::num::largest;
use crate::kits::place::Local;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;

fn taper(r0: f64, r1: f64, n: usize, p: f64) -> Vec<f64> {
    linspace(0.0, 1.0, n).map(|a| a.powf(p)).map(|a| (r1 - r0) * a).map(|a| r0 + a).collect::<Vec<_>>()
}

/// Rises 0 to 1 over each unit of t and falls back over the last eighth: one overlapping plate.
fn step(t: f64) -> f64 {
    let q = t - t.floor();
    if q < 0.87 {
        q / 0.87
    } else {
        (1.0 - q) / 0.13
    }
}

/// Ellipsoid in overlapping plates along its local -Z; `bow` curves the plate edges across local X.
fn plates(c: V3, radii: V3, r: M3, pitch: f64, lift: f64, bow: f64, phase: f64) -> impl Prim {
    let relief = move |p: V3| {
        let q = r.inv(p - c);
        -lift * step((-q[2] - bow * q[0] * q[0]) / pitch + phase)
    };
    Displace(Ellipsoid(c, radii, r), relief, lift)
}

/// Limb segment in n overlapping rings, each flaring toward b.
fn sleeve(a: V3, b: V3, ra: f64, rb: f64, n: f64, lift: f64) -> Box<dyn Prim> {
    let (a, b) = (a, b);
    let vv = (b - a) / (b - a).dot(b - a) * n;
    Box::new(Displace(
        Cone(a, b, ra, rb),
        move |p: V3| -lift * step((p[0] - a[0]) * vv[0] + (p[1] - a[1]) * vv[1] + (p[2] - a[2]) * vv[2]),
        lift,
    ))
}

/// Digging claw: a thick tapered blade curving toward `bend`, with a ridge along the outer curve.
fn claw(cfg: &Cfg, f: &mut Field, base: V3, d: V3, bend: V3, ln: f64, r: f64, k: f64) {
    let d = d.unit();
    let b = bend;
    let b = (b - d * b.dot(d)).unit();
    let q = spline(
        &[
            base - d * r * 0.5,
            base + d * ln * 0.35 - b * ln * 0.03,
            base + d * ln * 0.7 + b * ln * 0.08,
            base + d * ln * 0.97 + b * ln * 0.34,
        ],
        6,
    );
    let rs = taper(r, cfg.tip(0.34), q.len(), 1.7);
    f.add(Tube::new(&q, &rs, false), k);
    f.add(
        Tube::new(
            &q[2..q.len() - 4].iter().copied().zip(rs[2..rs.len() - 4].iter().copied()).map(|(p, w)| p - b * w * 0.8).collect::<Vec<_>>(),
            &(&rs[2..rs.len() - 4]).iter().map(|&a| a * 0.42).collect::<Vec<_>>(),
            false,
        ),
        0.15,
    );
}

/// Heavy digging hand: a plated back, three knuckled fingers ending in claws and a thumb claw.
/// d is the pointing direction, palm the way the palm faces, side the way the thumb lies.
fn paw(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, palm: V3, s: f64, side: V3) {
    let d = d.unit();
    let pm = palm;
    let pm = (pm - d * pm.dot(d)).unit();
    let sd = d.cross(pm);
    let sd = sd * (if sd.dot(side) > 0.0 { 1.0 } else { -1.0 });
    let r = M3([d.cross(pm), d, pm]);
    let c = wr + d * 2.2 * s;
    f.add(Ellipsoid(c, v(3.3, 3.1, 2.1) * s, r), 0.7);
    f.add(Ellipsoid(c - pm * 0.95 * s, v(2.8, 2.6, 1.6) * s, r), 0.12); // plate on the back
    for a in [-1.0, 0.0, 1.0] {
        let dd = (d + sd * a * 0.36).unit();
        let k0 = c + sd * a * 2.0 * s + d * (1.7 - 0.35 * a.abs()) * s;
        let k1 = k0 + dd * 2.5 * s + pm * 0.2 * s;
        f.add(Cone(k0, k1, 1.35 * s, 1.2 * s), 0.25);
        f.add(Sphere(k0 - pm * 0.55 * s, 1.15 * s), 0.12);
        f.add(Sphere(k1 - pm * 0.2 * s, 1.35 * s), 0.12);
        claw(cfg, f, k1 + dd * 0.4 * s, dd + pm * 0.35, pm, (6.6 - 0.7 * a.abs()) * s, 1.12 * s, 0.15);
    }
    let t0 = c + sd * 2.5 * s - d * 0.8 * s;
    let td = (sd * 0.9 + d * 0.5 + pm * 0.5).unit();
    f.add(Cone(t0, t0 + td * 2.2 * s, 1.3 * s, 1.15 * s), 0.35);
    claw(cfg, f, t0 + td * 2.4 * s, td, d + pm * 0.6, 4.6 * s, 1.0 * s, 0.15);
}

/// Short blunt spur on the surface met from o along d.
fn spur(cfg: &Cfg, f: &mut Field, o: V3, d: V3, r: f64, ln: f64, k: f64) {
    let d = d.unit();
    let s = f.surface_point(o, d, 14.0);
    if let Some(s) = s {
        f.add(Cone(s - d * r * 0.7, s + d * ln, r, cfg.tip(0.4)), k);
    }
}

fn foot(cfg: &Cfg, f: &mut Field, ankle: V3, ball: V3, fwd: &[f64; 2]) {
    let fd = v(fwd[0], fwd[1], 0.0).unit();
    let (sd, up) = (v(-fd[1], fd[0], 0.0), v(0.0, 0.0, 1.0));
    f.add(Cone(ankle, ball + up * 0.6, 2.9, 2.5), 0.6);
    f.add(Ellipsoid(ball, v(3.8, 3.4, 2.0), M3([sd, fd, up])), 0.6);
    f.add(Ellipsoid(ball + up * 0.9 - fd * 0.4, v(3.1, 2.8, 1.6), M3([sd, fd, up])), 0.12);
    for a in [-1.0, 0.0, 1.0] {
        let d = (fd + sd * a * 0.5).unit();
        let k = ball + sd * a * 2.1 + d * 3.0 - up * 0.1;
        f.add(Cone(ball + sd * a * 1.8, k, 1.55, 1.4), 0.25);
        f.add(Sphere(k + up * 0.25, 1.45), 0.12);
        let q = spline(&[k + up * 0.1, k + d * 1.8 + up * 0.35, k + d * 3.0 - up * 0.3, k + d * 3.6 - up * 1.1], 5);
        f.add(Tube::new(&q, &taper(1.15, cfg.tip(0.34), q.len(), 1.6), false), 0.1);
    }
}

/// Compound eye: a ball with rings of small domes on the side facing n.
fn facets(f: &mut Field, c: V3, n: V3, r: f64, rings: &[[f64; 2]; 3]) {
    let n = n.unit();
    let u = n.cross(v(0.0, 0.0, 1.0)).unit();
    let vv = u.cross(n);
    f.add(Sphere(c, r), 0.05);
    for [th, m] in rings {
        for j in 0..*m as usize {
            let a = 2.0 * PI * (j as f64 + 0.5 * f64::from(*m > 6.0)) / m;
            f.add(Sphere(c + (n * th.cos() + (u * a.cos() + vv * a.sin()) * th.sin()) * r * 0.86, r * 0.255), 0.04);
        }
    }
    f.add(Ring(c + n * r * 0.22, n.unit(), r * 1.06, r * 0.26), 0.2);
}

fn head(cfg: &Cfg, f: &mut Field, k: &Local, mh: M3) {
    f.add(k.ell([0.0, 0.8, 0.0], [6.0, 5.2, 3.9]), 1.0);
    f.add(k.ell([0.0, -2.6, -0.2], [4.9, 3.4, 3.0]), 0.8);
    f.add(k.ell([0.0, -1.2, -3.6], [4.2, 3.9, 1.9]), 0.7); // lower jaw
    for (y, z, w, t) in [(-2.2, 2.75, 2.7, 8.0), (0.6, 3.3, 4.3, 14.0), (3.4, 3.6, 5.4, 20.0)] {
        // brow and crown plates, each over the next
        f.add(k.ell_r([0.0, y, z], [w, 2.7, 0.95], rot(t, 0.0, 0.0)), 0.15);
    }
    // maw
    f.sub(k.ell([0.0, -4.6, -2.25], [3.3, 3.2, 1.35]), 0.25);
    let n = if cfg.fdm { 5 } else { 9 };
    for (row, z0, dz, w) in [(0, -1.2, -1.0, 2.75), (1, -3.5, 1.0, 2.55)] {
        for j in 0..n - row {
            let a = (j as f64 - (n as f64 - row as f64 - 1.0) / 2.0) / ((n as f64 - 1.0) / 2.0) * 1.05;
            let b = v(w * a.sin(), -2.1 - (if row == 0 { 3.0 } else { 2.3 }) * a.cos(), z0);
            let ln = if (j + row) % 2 != 0 { 1.0 } else { 1.35 };
            f.add(k.cone((b - v(0.0, 0.0, dz * 0.3)).0, (b + v(0.0, -0.15, dz * ln)).0, cfg.pick(0.5, 0.62), cfg.tip(0.27)), 0.08);
        }
    }
    // eyes: big faceted pair outside, small lidded pair inside
    let rings = [[0.0, 1.0], [0.5, 6.0], [0.98, 12.0]];
    for sx in [-1.0, 1.0] {
        facets(f, k.p(sx * 4.7, -3.7, 1.5), mh * v(sx * 0.6, -1.0, 0.3), 2.05, &rings);
        let (e, en) = (k.p(sx * 1.4, -5.55, 0.75), (mh * v(sx * 0.15, -1.0, 0.12)).unit());
        f.add(Sphere(e, 1.05), 0.05);
        f.add(Ring(e + en * 0.3, en.unit(), 1.08, 0.32), 0.12);
        f.sub(Sphere(e + en * 1.12, 0.42), 0.05);
        f.add(k.cone([sx * 0.3, -5.7, 1.75], [sx * 2.5, -5.2, 2.75], 0.6, 0.5), 0.2); // scowling brow

        // mandible: out from the cheek, sweeping forward and in
        let m =
            [v(sx * 3.6, -1.6, -2.3), v(sx * 6.4, -4.0, -2.7), v(sx * 7.6, -8.2, -2.9), v(sx * 6.3, -11.6, -2.7), v(sx * 3.6, -13.4, -2.2)]
                .into_iter()
                .map(|p| k.at(p))
                .collect::<Vec<_>>();
        let q = spline(&m, 7);
        let rs = taper(1.75, cfg.tip(0.36), q.len(), 1.5);
        f.add(k.ell([sx * 4.4, -1.8, -2.2], [2.1, 2.3, 1.9]), 0.4);
        f.add(Tube::new(&q, &rs, false), 0.25);
        f.add(
            Tube::new(
                &q[4..q.len() - 6]
                    .iter()
                    .copied()
                    .zip(rs[4..rs.len() - 6].iter().copied())
                    .map(|(p, w)| p + mh * v(sx * 0.2, 0.0, 1.0) * w * 0.75)
                    .collect::<Vec<_>>(),
                &(&rs[4..rs.len() - 6]).iter().map(|&a| a * 0.5).collect::<Vec<_>>(),
                false,
            ),
            0.2,
        );
        for (i, ln) in [(12, 1.5), (16, 1.7), (20, 1.4)] {
            // teeth along the inner edge
            let t = (q[i + 1] - q[i - 1]).unit();
            let inn = (t.cross(mh * v(0.0, 0.0, 1.0)) * -sx).unit();
            let inn = if inn.dot(k.p(0.0, -7.0, -2.5) - q[i]) > 0.0 { inn } else { -inn };
            f.add(Cone(q[i] + inn * rs[i] * 0.3, q[i] + inn * (rs[i] + ln) + t * 0.4, 0.75, cfg.tip(0.32)), 0.15);
        }
        let q = spline(
            &[v(sx * 1.6, -3.6, -4.1), v(sx * 2.0, -5.4, -5.2), v(sx * 1.7, -6.0, -7.2), v(sx * 2.1, -5.6, -8.6)]
                .into_iter()
                .map(|p| k.at(p))
                .collect::<Vec<_>>(),
            5,
        ); // feelers
        f.add(Tube::new(&q, &taper(0.85, cfg.pick(0.42, 0.56), q.len(), 1.0), false), 0.2);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1171;
    let dd = DIAM;
    let (r_b, h, r_top) = base_dims(dd);
    let mut f = Field::new(v(-r_b - 1.5, -r_b - 1.5, h - 0.7), v(r_b + 0.5, r_b + 0.5, h + 48.0), cfg.vox(0.17));
    let pt = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let (coarse, grit) = (Arc::new(Noise3::new(3.2, seed)), Arc::new(Noise3::new(1.0, seed + 1)));
    let stone = |p: V3| 0.5 * coarse.at(p) + 0.16 * grit.at(p);
    // ---- trunk
    let (pel, chest) = (pt(0.0, 5.5, 13.5), pt(0.0, 2.2, 23.5));
    let mc = rot(24.0, 0.0, 0.0);
    let cc = Local::new(chest, mc, 1.0);
    f.add(Ellipsoid(pel, v(7.4, 6.0, 5.4), rot(12.0, 0.0, 0.0)), 0.0);
    f.add(plates(cc.p(0.0, -1.6, -3.6), v(7.4, 6.0, 9.6), mc, 2.4, 0.6, -0.02, 0.0), 0.6); // banded belly
    f.add(cc.ell([0.0, 0.4, 3.2], [10.2, 6.6, 6.0]), 1.2);
    for sx in [-1.0, 1.0] {
        // chest plates
        f.add(cc.ell_r([sx * 3.7, -4.3, 2.6], [4.2, 2.6, 3.5], rot(0.0, sx * 12.0, sx * 16.0)), 0.2);
    }
    f.add(plates(cc.p(0.0, 3.0, -0.8), v(10.6, 6.9, 11.8), mc, 4.0, 1.1, 0.03, 0.35), 0.2); // shell
    f.add(plates(pel + v(0.0, 0.8, 0.4), v(7.7, 6.6, 6.0), rot(6.0, 0.0, 0.0), 3.0, 0.8, 0.03, 0.5), 0.3); // rump plates

    // ---- legs, left foot forward
    for (hip, knee, ankle, ball, fwd, sx) in [
        (pt(-4.8, 6.0, 12.6), pt(-9.8, 3.2, 9.6), pt(-9.6, 8.0, 3.8), pt(-10.2, 5.4, 1.6), [-0.4, -1.0], -1.0),
        (pt(4.8, 4.6, 12.6), pt(9.4, -2.8, 10.6), pt(8.8, -0.2, 4.0), pt(9.2, -3.4, 1.6), [0.25, -1.0], 1.0),
    ] {
        f.add(Cone(hip, knee, 5.0, 3.5), 1.0);
        f.add(sleeve(hip * 0.6 + knee * 0.4 + v(sx * 0.8, -0.3, 0.6), knee + v(sx * 0.2, 0.0, 0.2), 4.3, 3.3, 2.0, 0.7), 0.25);
        f.add(sleeve(knee, ankle, 3.2, 2.7, 3.0, 0.6), 0.3);
        let out = (knee - (hip + ankle) / 2.0).unit();
        f.add(Ellipsoid(knee + out * 0.9, v(2.7, 2.7, 2.9), M3::ID), 0.2);
        spur(cfg, &mut f, knee, out + v(0.0, 0.0, 0.4), 1.2, 1.9, 0.3);
        foot(cfg, &mut f, ankle, ball, &fwd);
    }
    // ---- arms
    let arms = [
        [cc.p(-9.4, -0.4, 5.2), pt(-16.8, -0.8, 26.6), pt(-16.0, -7.2, 34.0), v(0.1, -0.35, 1.0), v(0.35, -1.0, -0.35), v(1.0, 0.0, 0.0)],
        [cc.p(9.4, -0.4, 5.2), pt(16.8, 0.6, 21.0), pt(15.6, -9.2, 14.6), v(-0.3, -0.75, -0.55), v(-0.45, 0.35, -0.7), v(-1.0, 0.0, 0.3)],
    ];
    for (sx, [sh, el, wr, d, palm, side]) in [-1.0, 1.0].into_iter().zip(arms) {
        f.add(Ellipsoid(sh, v(4.9, 4.6, 4.7), M3::ID), 1.0);
        f.add(plates(sh + v(sx * 0.9, 0.3, 0.9), v(5.0, 5.0, 4.6), rot(0.0, -sx * 40.0, 0.0), 2.6, 0.75, 0.0, 0.2), 0.15);
        f.add(sleeve(sh, el, 3.6, 3.0, 3.0, 0.55), 0.35);
        f.add(Sphere(el, 3.2), 0.25);
        let mid = el * 0.6 + wr * 0.4;
        f.add(Cone(el, mid, 3.0, 3.7), 0.4);
        f.add(sleeve(mid, wr, 3.6, 2.7, 3.0, 0.65), 0.3);
        let out = (el - (sh + wr) / 2.0).unit();
        spur(cfg, &mut f, el, out, 1.5, 2.4, 0.3);
        spur(cfg, &mut f, mid, out, 1.15, 2.0, 0.3);
        paw(cfg, &mut f, wr, d, palm, 1.0, side);
    }
    // ---- head
    let hc = pt(0.4, -8.6, 30.6);
    let mh = rot(-7.0, 0.0, 10.0);
    let k = Local::new(hc, mh, 1.0);
    f.add(Cone(cc.p(0.0, -0.6, 4.6), k.p(0.0, 2.4, -0.4), 5.6, 4.6), 1.0);
    head(cfg, &mut f, &k, mh);
    // ---- chitin: shallow swells, grain and pits
    let (n1, n2) = (Arc::new(Noise3::new(1.5, seed + 3)), Arc::new(Noise3::new(0.55, seed + 4)));
    f.map(|p, d| {
        let band = d.abs() < 0.5;
        let xb = p[0];
        let yb = p[1];
        let zb = p[2];
        if band {
            d + (0.09 * n1.at(v(xb, yb, zb)) + 0.045 * n2.at(v(xb, yb, zb)) + 0.25 * (n1.at(v(yb + 9.0, zb, xb)) - 0.4).clamp(0.0, 0.4))
        } else {
            d
        }
    });
    // ---- blunt knobs along the shell's plates
    for (z, ln) in [(6.6, 1.5), (3.0, 2.0), (-1.0, 2.0), (-5.0, 1.6), (-8.6, 1.1)] {
        for x in [-0.75, 0.0, 0.75] {
            spur(cfg, &mut f, cc.p(0.0, 2.0, z), mc * v(x, 1.0, 0.1), 1.15 - 0.25 * x.abs(), ln * (1.0 - 0.35 * x.abs()), 0.3);
        }
    }
    // ---- burst rock, piled behind and round the feet
    let mut rng = Rng::new(seed);
    let mut rocks = vec![
        [-13.5, 14.0, 4.2, 3.4],
        [-7.5, 18.0, 3.6, 2.6],
        [0.0, 18.6, 4.4, 3.6],
        [7.6, 17.0, 3.8, 3.0],
        [14.0, 12.4, 4.0, 3.2],
        [18.6, 6.4, 2.6, 1.6],
        [-18.6, 7.6, 2.8, 1.8],
        [-10.6, 16.6, 2.6, 6.2],
        [3.6, 17.4, 2.8, 6.4],
        [11.2, 14.8, 2.3, 5.8],
    ];
    rocks.push([-19.6, -4.6, 1.8, 0.7]);
    rocks.push([-16.8, -9.0, 1.3, 0.4]);
    rocks.push([19.6, -5.2, 1.9, 0.8]);
    rocks.push([17.4, -9.6, 1.2, 0.4]);
    rocks.push([0.4, 1.0, 1.7, 0.4]);
    rocks.push([-2.6, -5.6, 1.1, 0.3]);
    rocks.push([6.8, -19.2, 1.3, 0.3]);
    rocks.push([-20.6, 1.8, 1.2, 0.4]);
    for [x, y, r, z] in rocks.iter().copied() {
        let e = v(r, r * 0.8, r * 0.75).zip(V3(std::array::from_fn(|_| rng.uniform(0.85, 1.1))), |a, b| a * b);
        f.add(
            Displace(
                Cuboid(pt(x, y, z - 0.4), e, 0.35, rot(rng.uniform(-28.0, 28.0), rng.uniform(-28.0, 28.0), rng.uniform(0.0, 180.0))),
                stone,
                0.7,
            ),
            0.25,
        );
    }
    for (x, y, tilt, az, ln, r) in
        [(-15.8, 10.4, 25.0, 200.0, 6.6, 1.3), (-17.4, 11.8, 42.0, 170.0, 5.0, 1.0), (-14.2, 9.2, 48.0, 260.0, 4.4, 0.95)]
    {
        // crystals
        let (a, t) = (f64::to_radians(az), f64::to_radians(tilt));
        let w = v(t.sin() * a.cos(), t.sin() * a.sin(), t.cos());
        let u = w.cross(v(0.3, 1.0, 0.0)).unit();
        let (vv, c0) = (w.cross(u), pt(x, y, 2.2));
        let crystal = |p: V3| {
            let q =
                [u, vv, w].into_iter().map(|e| (p[0] - c0[0]) * e[0] + (p[1] - c0[1]) * e[1] + (p[2] - c0[2]) * e[2]).collect::<Vec<_>>();
            let hx = (0..6).map(|i| f64::from(i) * PI / 3.0).map(|b| q[0] * b.cos() + q[1] * b.sin()).fold(f64::MIN, f64::max);
            (hx - r).max((hx + 0.62 * (q[2] - ln)) * 0.85).max(-q[2] - 1.5)
        };
        f.add(Func(crystal, c0 - V3::splat(ln) - V3::splat(r) - V3::splat(1.0), c0 + V3::splat(ln) + V3::splat(r) + V3::splat(1.0)), 0.05);
    }
    // ---- what the miners dropped
    let (a, b) = (pt(-12.6, -12.0, 0.8), pt(-5.0, -17.4, 0.8)); // pickaxe, snapped haft
    f.add(Cone(a, b, 0.75, 0.75), 0.05);
    let ax = (b - a).unit();
    let sd = v(0.0, 0.0, 1.0).cross(ax);
    f.add(Cuboid(b, v(1.15, 1.25, 0.95), 0.15, M3([ax, sd, v(0.0, 0.0, 1.0)])), 0.05);
    for sg in [-1.0, 1.0] {
        let q = spline(&[b, b + sd * sg * 2.6 - ax * 0.15, b + sd * sg * 4.9 - ax * 1.0], 5);
        f.add(Tube::new(&q, &taper(0.95, cfg.tip(0.42), q.len(), 1.6), false), 0.08);
    }
    for t in [-0.45, 0.4] {
        // splinters
        f.add(Cone(a, a - ax * 1.3 + sd * t, cfg.pick(0.4, 0.5), cfg.tip(0.25)), 0.1);
    }
    f.add(Cone(a - ax * 2.2 - sd * 2.4, a - ax * 4.6 - sd * 0.6, 0.72, 0.72), 0.05);
    let l = Local::new(pt(10.6, -15.0, 0.2), rot(-10.0, 8.0, 25.0), 1.0); // helmet
    f.add(l.ell([0.0, 0.0, 0.2], [3.7, 4.2, cfg.pick(0.62, 0.95)]), 0.05);
    f.add(l.ell([0.0, 0.0, 0.6], [2.7, 3.1, 2.5]), 0.2);
    f.add(
        Tube::new(
            &linspace(0.25, 2.9, 14).map(|s| l.p(0.0, 3.1 * s.cos(), 0.7 + 2.5 * s.sin())).collect::<Vec<_>>(),
            &vec![0.42; 14],
            false,
        ),
        0.12,
    );
    f.add(l.cone([0.0, -2.3, 1.7], [0.0, -3.5, 1.9], 0.95, 1.0), 0.1); // lamp on the front
    f.sub(l.ell([0.0, -4.4, 2.0], [0.6, 0.5, 0.6]), 0.05);
    let g = Local::new(pt(2.8, -20.0, 1.55), rot(0.0, 90.0, 24.0), 1.0); // lantern on its side
    for (z, r) in [(-2.0, 1.55), (1.5, 1.5)] {
        f.add(g.cone([0.0, 0.0, z], [0.0, 0.0, z + 0.35], r - 0.35, r - 0.35), 0.02);
        f.add(Ring(g.p(0.0, 0.0, z + 0.15), g.r.0[2].unit(), r - 0.3, 0.42), 0.05);
    }
    f.add(g.cone([0.0, 0.0, -1.8], [0.0, 0.0, 1.6], cfg.pick(1.05, 1.3), cfg.pick(1.05, 1.3)), 0.05);
    for j in 0..if cfg.fdm { 0 } else { 6 } {
        let s = j as f64 * PI / 3.0;
        f.add(
            g.cone([1.2 * s.cos(), 1.2 * s.sin(), -1.9], [1.2 * s.cos(), 1.2 * s.sin(), 1.6], cfg.pick(0.24, 0.42), cfg.pick(0.24, 0.42)),
            0.05,
        );
    }
    f.add(g.cone([0.0, 0.0, 1.6], [0.0, 0.0, 3.0], 1.1, 0.6), 0.1);
    // ---- trim to the base
    f.map(|p, d| {
        let zf = p[2];
        d.max(h - 0.6 - zf)
    });
    f.map(|p, d| {
        let zf = p[2];
        let rad = (p[0] * p[0] + p[1] * p[1]).sqrt();
        if zf < h + 0.4 {
            d.max(rad - (r_top - 0.2))
        } else {
            d
        }
    });
    f.map(|p, d| {
        let zf = p[2];
        let rad = (p[0] * p[0] + p[1] * p[1]).sqrt();
        if zf < h + 14.0 {
            d.max(rad - (r_b - 0.05))
        } else {
            d
        }
    });
    let head_top = k.p(0.0, 1.0, 4.4)[2] - h; // -> info
    let base = textured_base(dd, Style::Rocky, seed, cfg)?;
    let parts = base.union(&f.to_solid()?);
    let solid = largest(parts);
    Ok(Built { pieces: vec![("", solid)], info: vec![("head_top", head_top)] })
}

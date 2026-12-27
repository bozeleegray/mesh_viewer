//! Hook Horror, Large, 50 mm base: a beetle-shelled, vulture-headed climber of the Underdark whose arms end in great
//! hooks instead of hands.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::common::largest;
use crate::kits::parts::trim;
use crate::kits::place::Local;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
const SEED: u64 = 1139;

fn taper(r0: f64, r1: f64, n: usize, p: f64) -> Vec<f64> {
    linspace(0.0, 1.0, n).map(|t| r0 + (r1 - r0) * t.powf(p)).collect::<Vec<_>>()
}

/// 0 to 1 over each unit of t, with a short return so that a plate edge is a step and not a cliff.
fn saw(t: f64) -> f64 {
    let q = t - t.floor();
    if q < 0.86 { q / 0.86 } else { (1.0 - q) / 0.14 }
}

/// Ellipsoid of overlapping plates: the surface climbs by `lift` toward local -Z over each `pitch`, then steps back in. `bow` curves the plate edges downward away from the local YZ plane.
fn lames(c: V3, radii: V3, r: M3, pitch: f64, lift: f64, bow: f64, phase: f64) -> impl Prim {
    let (c, r) = (c, r);
    let fn_ = move |p: V3| {
        let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let x = r.0[0][0] * dx + r.0[0][1] * dy + r.0[0][2] * dz;
        let z = r.0[2][0] * dx + r.0[2][1] * dy + r.0[2][2] * dz;
        -lift * saw((-z - bow * x * x) / pitch + phase)
    };
    Displace(Ellipsoid(c, radii, r), fn_, lift)
}

/// Limb segment a-b: a round cone in n overlapping rings, each flaring toward b.
fn plated(a: V3, b: V3, ra: f64, rb: f64, n: f64, lift: f64) -> impl Prim {
    let (a, b) = (a, b);
    let (ax, l) = ((b - a).unit(), (b - a).len());
    let fn_ = move |p: V3| -lift * saw(((p[0] - a[0]) * ax[0] + (p[1] - a[1]) * ax[1] + (p[2] - a[2]) * ax[2]) / l * n);
    Displace(Cone(a, b, ra, rb), fn_, lift)
}

/// Curved spine standing on the surface met from o along d.
fn spike(cfg: &Cfg, f: &mut Field, o: V3, d: V3, r: f64, ln: f64, bend: V3, k: f64, t_max: f64) {
    let d = d.unit();
    let Some(s) = f.surface_point(o, d, t_max) else {
        return;
    };
    let q = spline(&[s - d * r * 0.8, s + d * ln * 0.35, s + d * ln * 0.7 + bend * ln * 0.12, s + d * ln + bend * ln * 0.35], 5);
    f.add(Tube::new(&q, &taper(r, cfg.tip(0.28), q.len(), 1.3), false), k);
}

/// Sickle in place of a hand: leaves the wrist along d and sweeps round toward curl.
fn hook(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, curl: V3, ln: f64, r: f64) -> V3 {
    let d = d.unit();
    let c = (curl - d * curl.dot(d)).unit();
    let ang = linspace(0.0, 150.0f64.to_radians(), 9).collect::<Vec<f64>>();
    let rr = ln / 150.0f64.to_radians();
    let q = ang.iter().map(|&a| wr + d * 0.8 + d * rr * 1.15 * a.sin() + c * rr * (1.0 - a.cos())).collect::<Vec<_>>();
    let qq = spline(&q, 5);
    let rs = taper(r, cfg.tip(0.32), qq.len(), 1.25);
    f.add(Cone(wr - d * 1.0, wr + d * 0.8, r * 1.25, r * 1.4), 0.5);
    let sd = d.cross(c);
    for j in 0..8 {
        // knuckled socket the hook grows from
        let a = 2.0 * PI * j as f64 / 8.0;
        f.add(Sphere(wr + d * 0.9 + (c * a.cos() + sd * a.sin()) * r * 1.15, r * 0.42), 0.18);
    }
    f.add(Tube::new(&qq, &rs, false), 0.12);
    let mut keel = Vec::new(); // raised keel on the outer curve
    for (i, p) in (qq[4..qq.len() - 8]).iter().copied().enumerate() {
        let o = (p - (wr + d * 0.8 + c * rr)).unit();
        keel.push(p + o * rs[i + 4] * 0.86);
    }
    f.add(Tube::new(&keel, &taper(0.45, 0.28, keel.len(), 1.6), false), 0.2);
    if !cfg.fdm {
        for i in (5..21).step_by(3) {
            let t = (qq[i + 1] - qq[i - 1]).unit();
            f.sub(Ring(qq[i], t.unit(), rs[i] + 0.06, 0.15), 0.08);
        }
    }
    qq[qq.len() - 1]
}

/// Plated shank foot with three long clawed toes and a back spur.
fn foot(cfg: &Cfg, f: &mut Field, hock: V3, ball: V3, fwd: (f64, f64)) {
    let fd = v(fwd.0, fwd.1, 0.0).unit();
    let sd = v(-fd[1], fd[0], 0.0);
    let up_ = v(0.0, 0.0, 1.0);
    f.add(plated(hock, ball + up_ * 0.4, 1.55, 1.75, 3.0, 0.35), 0.4);
    f.add(Ellipsoid(ball, v(2.6, 2.2, 1.5), M3([sd, fd, up_])), 0.6);
    for a in [-1.0, 0.0, 1.0] {
        let d = (fd + sd * a * 0.55).unit();
        let p = ball + sd * a * 1.35;
        let (k1, k2) = (p + d * 2.5 + up_ * 0.75, p + d * 4.5 - up_ * 0.05);
        f.add(Cone(p + up_ * 0.2, k1, 1.2, 1.1), 0.25);
        f.add(Ellipsoid(k1 + up_ * 0.25, v(1.2, 1.3, 1.05), M3([up_.cross(d) * -1.0, d, up_])), 0.12);
        f.add(Cone(k1, k2, 1.05, 0.95), 0.15);
        let q = spline(&[k2 - d * 0.2 + up_ * 0.2, k2 + d * 1.1 + up_ * 0.35, k2 + d * 2.1 - up_ * 0.1, k2 + d * 2.8 - up_ * 0.9], 5);
        f.add(Tube::new(&q, &taper(0.88, cfg.tip(0.28), q.len(), 1.6), false), 0.08);
    }
    let q = spline(&[ball - fd * 1.2, ball - fd * 2.7 + up_ * 0.5, ball - fd * 3.8 - up_ * 0.5], 5);
    f.add(Tube::new(&q, &taper(1.0, cfg.tip(0.32), q.len(), 1.6), false), 0.3);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let d = DIAM;
    let (r_b, h, _) = base_dims(d);
    let mut f = Field::new(v(-r_b - 0.5, -r_b - 0.5, h - 0.7), v(r_b + 0.5, r_b + 0.5, h + 50.0), cfg.vox(0.15));
    let p = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let (rough, grit) = (Noise3::new(3.0, SEED), Noise3::new(1.0, SEED + 1));
    let stone = |p: V3| 0.5 * rough.at(p) + 0.16 * grit.at(p);
    // trunk: pelvis, segmented belly, carapace
    let (pel, chest) = (p(0.0, 5.0, 17.5), p(0.0, 0.8, 26.5));
    let mc = rot(30.0, 0.0, 0.0);
    let c = Local::new(chest, mc, 1.0);
    f.add(Ellipsoid(pel, v(5.6, 4.6, 4.4), rot(20.0, 0.0, 0.0)), 0.0);
    f.add(lames(c.p(0.0, -0.6, -2.6), v(5.7, 4.9, 8.6), mc, 2.1, 0.55, -0.02, 0.0), 0.5);
    f.add(c.ell([0.0, 0.2, 3.6], [7.4, 4.9, 4.0]), 1.2);
    f.add(lames(c.p(0.0, 2.3, -1.2), v(7.9, 5.2, 10.2), mc, 3.5, 1.0, 0.035, 0.3), 0.2);
    f.add(lames(pel + v(0.0, 0.5, 0.2), v(6.0, 5.3, 5.0), rot(12.0, 0.0, 0.0), 2.7, 0.7, 0.03, 0.5), 0.3); // rump plates, over the shell's end
    // legs, right foot forward
    for (hip, knee, hock, ball, fwd, sx) in [
        (p(-4.0, 4.4, 17.0), p(-8.4, -4.0, 14.6), p(-7.9, 1.8, 6.8), p(-8.4, -3.2, 1.5), (-0.2, -1.0), -1.0),
        (p(4.0, 5.4, 17.0), p(9.0, 1.2, 13.2), p(8.5, 10.2, 7.4), p(9.0, 6.6, 1.5), (0.35, -1.0), 1.0),
    ] {
        f.add(Cone(hip, knee, 3.9, 2.5), 0.9);
        let (a, b) = (hip * 0.72 + knee * 0.28, hip * 0.12 + knee * 0.88);
        f.add(plated(a + v(sx * 0.7, 0.0, 0.5), b + v(sx * 0.2, 0.0, 0.2), 3.6, 2.5, 3.0, 0.55), 0.25);
        f.add(plated(knee, hock, 2.3, 1.5, 4.0, 0.45), 0.3);
        f.add(Ellipsoid(knee + (knee - (hip + hock) / 2.0).unit() * 0.6, v(2.35, 2.35, 2.6), M3::ID), 0.25);
        f.add(Sphere(hock, 1.85), 0.3);
        spike(cfg, &mut f, knee, (knee - (hip + hock) / 2.0).unit() + v(0.0, 0.0, 0.35), 1.0, 2.6, v(0.0, 0.0, 0.0), 0.3, 14.0);
        spike(cfg, &mut f, hock, v(0.0, 1.0, 0.3), 0.85, 2.2, v(0.0, 0.0, 1.0), 0.3, 14.0);
        foot(cfg, &mut f, hock, ball, fwd);
    }
    // stalagmite under the left hook
    let st = p(15.4, -10.4, 0.0);
    for (a, b, ra, rb) in
        [(st + v(0.0, 0.0, -1.0), st + v(-0.3, 0.2, 4.5), 4.4, 3.2), (st + v(-0.3, 0.2, 4.0), st + v(0.1, 0.0, 8.4), 3.3, 2.2)]
    {
        f.add(Displace(Cone(a, b, ra, rb), stone, 0.7), 0.6);
    }
    // arms: shoulder, elbow, wrist, then the hook
    for (sx, sh, el, wr, dd, curl, ln) in [
        (-1.0, c.p(-7.0, -0.6, 4.2), p(-16.0, 1.6, 34.0), p(-17.0, -6.8, 39.5), v(0.12, -0.55, 1.0), v(0.25, -1.0, -0.4), 17.0),
        (1.0, c.p(7.0, -0.6, 4.2), p(16.6, 1.2, 25.6), p(16.4, -5.6, 17.6), v(0.05, -1.0, 0.25), v(-0.12, 0.1, -1.0), 14.0),
    ] {
        f.add(Ellipsoid(sh, v(3.5, 3.3, 3.3), M3::ID), 0.8);
        f.add(lames(sh + v(sx * 0.7, 0.2, 0.7), v(3.6, 3.6, 3.3), rot(0.0, -sx * 35.0, 0.0), 2.0, 0.55, 0.0, 0.0), 0.15);
        f.add(plated(sh, el, 2.3, 1.75, 4.0, 0.45), 0.3);
        f.add(Sphere(el, 2.15), 0.25);
        f.add(plated(el, wr, 1.9, 1.75, 5.0, 0.45), 0.25);
        let out = (el - (sh + wr) / 2.0).unit();
        spike(cfg, &mut f, el, out, 1.05, 3.4, v(0.0, 0.0, 0.6), 0.3, 14.0);
        for t in [0.35, 0.68] {
            spike(cfg, &mut f, el * (1.0 - t) + wr * t, out, 0.75, 1.8, v(0.0, 0.0, 0.4), 0.3, 14.0);
        }
        hook(cfg, &mut f, wr, dd, curl, ln, 1.65);
    }
    // neck and head, turned a little to its right
    let hc = p(-0.6, -11.2, 36.2);
    let mh = rot(6.0, 0.0, -14.0);
    let k = Local::new(hc, mh, 1.0);
    let nk = spline(&[c.p(0.0, 0.6, 5.0), p(0.0, -5.4, 34.6), k.p(0.0, 2.2, -0.2)], 6);
    f.add(Tube::new(&nk, &linspace(3.9, 2.7, nk.len()).collect::<Vec<_>>(), false), 0.8);
    for i in (1..(nk.len() - 1)).step_by(2) {
        f.add(Ring(nk[i], (nk[i + 1] - nk[i - 1]).unit(), 3.75 - 0.1 * i as f64, 0.55), 0.3);
    }
    f.add(k.ell([0.0, 0.6, 0.2], [3.5, 4.4, 3.2]), 0.5);
    f.add(k.ell([0.0, -2.6, -0.4], [2.6, 3.0, 2.3]), 0.6);
    f.add(k.ell([0.0, -0.4, -2.5], [2.6, 3.4, 1.3]), 0.5);
    // beak: hooked upper, gaping lower, tongue
    let q = [v(0.0, -3.6, 0.5), v(0.0, -6.2, 0.65), v(0.0, -8.6, -0.3), v(0.0, -9.9, -2.3), v(0.0, -9.7, -4.5)]
        .into_iter()
        .map(|pp| k.p(pp[0], pp[1], pp[2]))
        .collect::<Vec<_>>();
    let qq = spline(&q, 6);
    f.add(Tube::new(&qq, &taper(2.15, cfg.tip(0.32), qq.len(), 1.15), false), 0.35);
    f.add(
        Tube::new(
            &(qq[..14])
                .iter()
                .copied()
                .enumerate()
                .map(|(i, pp)| pp + mh * v(0.0, -0.25, 1.75 * (1.0 - i as f64 / 16.0)))
                .collect::<Vec<_>>(),
            &taper(0.55, 0.4, 14, 1.6),
            false,
        ),
        0.35,
    );
    f.sub(k.ell_r([0.0, -6.0, -2.35], [3.4, 3.7, 1.35], rot(13.0, 0.0, 0.0)), 0.2);
    let q = [v(0.0, -1.2, -2.7), v(0.0, -3.8, -4.1), v(0.0, -6.0, -5.0), v(0.0, -7.7, -5.1)]
        .into_iter()
        .map(|pp| k.p(pp[0], pp[1], pp[2]))
        .collect::<Vec<_>>();
    let qq = spline(&q, 6);
    f.add(Tube::new(&qq, &taper(1.75, cfg.tip(0.4), qq.len(), 1.3), false), 0.35);
    let q = spline(
        &[v(0.0, -1.6, -2.5), v(0.0, -4.0, -3.0), v(0.0, -5.6, -3.2), v(0.2, -6.9, -2.6)]
            .into_iter()
            .map(|pp| k.p(pp[0], pp[1], pp[2]))
            .collect::<Vec<_>>(),
        5,
    );
    f.add(Tube::new(&q, &taper(0.85, cfg.pick(0.4, 0.55), q.len(), 1.6), false), 0.12);
    for sx in [-1.0, 1.0] {
        f.sub(k.ell([sx * 1.55, -5.1, 1.2], [0.5, 0.75, 0.38]), 0.1); // nostril
        let ec = k.p(sx * 2.75, -1.6, 0.9);
        f.add(Sphere(ec, 1.5), 0.05);
        let en = (mh * v(sx, -0.55, 0.15)).unit();
        let u = en.cross(v(0.0, 0.0, 1.0)).unit();
        let vv = u.cross(en);
        for (ring, m, _) in [(0.0f64, 1, 0.0), (0.42, 6, 0.0), (0.82, 11, 0.0)] {
            // facets
            for j in 0..m {
                let a = 2.0 * PI * j as f64 / m as f64;
                let w = en * ring.cos() + (u * a.cos() + vv * a.sin()) * ring.sin();
                f.add(Sphere(ec + w * 1.32, 0.36), 0.04);
            }
        }
        f.add(Ring(ec + en * 0.45, en.unit(), 1.55, 0.42), 0.2);
        let br = spline(
            &[v(sx * 1.3, -4.2, 2.0), v(sx * 2.9, -2.4, 2.75), v(sx * 3.2, 0.4, 3.0), v(sx * 3.7, 3.4, 4.2), v(sx * 4.1, 6.4, 6.2)]
                .into_iter()
                .map(|pp| k.p(pp[0], pp[1], pp[2]))
                .collect::<Vec<_>>(),
            6,
        );
        f.add(
            Tube::new(
                &br,
                &linspace(0.0, 1.0, br.len())
                    .map(|t| interp(t, &[0.0, 0.35, 0.65, 1.0], &[0.6, 0.95, 1.1, cfg.tip(0.35)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.3,
        );
        let ck = spline(
            &[v(sx * 2.3, -2.2, -1.9), v(sx * 3.2, 0.4, -1.5), v(sx * 3.9, 3.0, -1.3), v(sx * 4.7, 5.0, -1.0)]
                .into_iter()
                .map(|pp| k.p(pp[0], pp[1], pp[2]))
                .collect::<Vec<_>>(),
            5,
        );
        f.add(Tube::new(&ck, &taper(0.9, cfg.tip(0.35), ck.len(), 1.6), false), 0.3);
    }
    let q = spline(
        &[v(0.0, -2.8, 2.3), v(0.0, 0.4, 3.7), v(0.0, 4.0, 5.2), v(0.0, 7.6, 7.6)]
            .into_iter()
            .map(|pp| k.p(pp[0], pp[1], pp[2]))
            .collect::<Vec<_>>(),
        6,
    );
    f.add(
        Tube::new(
            &q,
            &linspace(0.0, 1.0, q.len()).map(|t| interp(t, &[0.0, 0.4, 1.0], &[0.6, 1.25, cfg.tip(0.35)])).collect::<Vec<_>>(),
            false,
        ),
        0.4,
    );
    // shell texture: chitin pits and grain
    let (n1, n2) = (Noise3::new(1.4, SEED + 3), Noise3::new(0.55, SEED + 4));
    f.map(|p, d| {
        if d.abs() >= 0.5 {
            return d;
        }
        d + 0.09 * n1.at(p) + 0.05 * n2.at(p) + 0.22 * (n1.at(v(p[1] + 9.0, p[2], p[0])) - 0.42).clamp(0.0, 0.4)
    });
    // spines: midline and plate edges
    for (z, ln) in [(6.0, 3.8), (2.8, 4.6), (-0.6, 4.4), (-4.0, 3.7), (-7.2, 2.8)] {
        spike(cfg, &mut f, c.p(0.0, 2.0, z), mc * v(0.0, 1.0, 0.35), 1.15, ln, v(0.0, 0.2, -0.8), 0.3, 14.0);
        for sx in [-1.0, 1.0] {
            spike(cfg, &mut f, c.p(0.0, 2.0, z - 0.6), mc * v(sx * 1.0, 0.85, 0.1), 0.8, ln * 0.5, v(0.0, 0.2, -0.6), 0.3, 14.0);
        }
    }
    // cave floor
    let tip = p(15.4, -10.4, 5.4);
    for (dz, a) in [(-1.5, 0.2), (0.4, 0.5), (2.0, 0.1)] {
        // gouges raked across the stalagmite
        f.sub(Cone(tip + v(-4.2, -2.6, dz + a), tip + v(2.2, -3.0, dz - 1.4), 0.42, 0.42), 0.15);
    }
    for (x, y, r, ht) in [
        (-15.5, 12.5, 2.7, 9.5),
        (-18.6, 8.8, 1.7, 5.2),
        (-11.8, 16.2, 1.8, 5.8),
        (17.8, 9.8, 1.9, 5.6),
        (19.4, -4.2, 1.5, 3.8),
        (3.0, 19.4, 1.8, 4.2),
    ] {
        f.add(Displace(Cone(p(x, y, -0.6), p(x * 0.985, y * 0.985, ht), r, 0.62), |p: V3| 0.55 * stone(p), 0.4), 0.4);
    }
    for (x, y, r) in [
        (-17.5, -9.0, 1.9),
        (-19.3, -5.6, 1.2),
        (-14.0, -12.4, 1.1),
        (10.0, -17.5, 1.5),
        (7.2, -19.0, 0.9),
        (12.5, 15.4, 1.7),
        (1.5, 1.5, 1.2),
        (-3.4, 13.8, 1.3),
        (20.4, 2.6, 1.2),
    ] {
        f.add(Displace(Ellipsoid(p(x, y, 0.1), v(r * 1.2, r, r * 0.8), rot(8.0, 11.0, 53.0 * x)), stone, 0.7), 0.25);
    }
    for (x, y, ht, r) in [(13.6, 11.8, 4.0, 2.0), (16.2, 13.4, 2.7, 1.5), (11.0, 13.2, 2.2, 1.3)] {
        // cave mushrooms
        let t = p(x + 0.3, y, ht);
        f.add(Tube::new(&spline(&[p(x, y, -0.4), p(x - 0.2, y, ht * 0.5), t], 5), &taper(r * 0.42, r * 0.34, 11, 1.6), false), 0.3);
        f.add(Func(|p: V3| Ellipsoid(t, v(r, r, r * 0.75), M3::ID).at(p).max(t[2] - p[2] - 0.25), t - V3::splat(r), t + V3::splat(r)), 0.2);
        for j in 0..5 {
            let a = j as f64 * 2.4;
            f.add(Sphere(t + v(r * 0.6 * a.cos(), r * 0.6 * a.sin(), r * 0.56), 0.3), 0.08);
        }
    }
    let s = Local::new(p(-3.6, -17.2, 1.25), rot(-16.0, 10.0, 12.0), 1.0); // gnawed skull
    f.add(s.ell([0.0, 0.4, 0.3], [1.9, 2.2, 1.9]), 0.2);
    f.add(s.ell([0.0, -1.2, -1.1], [1.25, 1.1, 1.0]), 0.35);
    for sx in [-1.0, 1.0] {
        f.sub(s.ell([sx * 0.78, -1.75, 0.05], [0.52, 0.7, 0.5]), 0.1);
    }
    f.sub(s.ell([0.0, -2.2, -0.85], [0.25, 0.5, 0.35]), 0.06);
    for (a, b) in [(p(1.0, -16.0, 0.75), p(5.4, -13.8, 0.75)), (p(-9.8, -16.4, 0.7), p(-7.2, -13.2, 0.7))] {
        // long bones
        f.add(Cone(a, b, 0.55, 0.55), 0.15);
        let ss = (b - a).cross(v(0.0, 0.0, 1.0)).unit();
        for e in [a, b] {
            for g in [-1.0, 1.0] {
                f.add(Sphere(e + ss * g * 0.5, 0.68), 0.15);
            }
        }
    }
    // trim to the base
    trim(&mut f, DIAM);
    let head_top = k.p(0.0, 0.6, 3.6)[2] - h;
    let base = textured_base(d, Style::Rocky, SEED, cfg)?;
    Ok(Built { info: vec![("head_top", head_top)], ..largest(base.union(&f.to_solid()?)).into() })
}

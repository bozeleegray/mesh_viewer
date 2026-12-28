//! Beholder Zombie, Large, 50 mm base: an eye tyrant that died and was not allowed to stay down. It drags itself through
//! a graveyard a hand's breadth off the ground, listing to one side, belly split, its guts trailing over the graves.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, linspace, rot, v};
use crate::kits::common::{arclen, grain};
use crate::kits::monster::beholder::{Look, RADII, chitin_body, dir, eye, stalk, surf};
use crate::kits::prims::Stone;
use crate::kits::undead::spline;
use crate::kits::{bones, monster};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Prim, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// A tube through pts; bulge > 0 swells it into the segments of a gut.
fn rope(pts: &[V3], r0: f64, r1: f64, bulge: f64, pitch: f64, n: usize) -> impl Prim {
    let qq = spline(pts, n);
    let s = arclen(&qq);
    let rs = s
        .iter()
        .copied()
        .map(|x| (r0 + (r1 - r0) * x / s[s.len() - 1]) * (1.0 + bulge * (PI * x / pitch).sin().abs() - 0.5 * bulge))
        .collect::<Vec<_>>();
    Tube::new(&qq, &rs, false)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1105;
    let diam = 50.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.15, 0.155));
    let mut rng = Rng::new(seed);
    let rf = |r: f64| r.max(cfg.pick(0.32, 0.55));
    let cc = v(0.4, 1.6, hh + 14.6);
    let rb = rot(5.0, 11.0, -8.0); // pitched forward, listing to its left
    let pp = |q: V3| cc + rb * q;
    let vv = |q: V3| rb * q;
    let mut f = Field::new(v(-r_b, -r_b, hh - 0.8), v(r_b, r_b, hh + 42.0), h);
    let (eye_d, mouth_d) = (dir(0.0, 23.0_f64.to_radians()), dir(0.0, (-25.0_f64).to_radians()));
    let (flank, crown) =
        (dir(78.0_f64.to_radians(), 4.0_f64.to_radians()), dir((-125.0_f64).to_radians(), 56.0_f64.to_radians()));
    // body
    f.add(
        chitin_body(
            cc,
            rb,
            88,
            seed,
            &[
                (eye_d, 30.0_f64.to_radians(), 38.0_f64.to_radians()),
                (mouth_d, 40.0_f64.to_radians(), 50.0_f64.to_radians()),
                (flank, 27.0_f64.to_radians(), 36.0_f64.to_radians()),
                (crown, 24.0_f64.to_radians(), 32.0_f64.to_radians()),
            ],
        ),
        0.0,
    );
    let (nz, nf) = (Arc::new(Noise3::new(2.0, seed + 1)), Arc::new(Noise3::new(0.8, seed + 2)));
    let rag = grain([(0.75, &nz), (0.3, &nf)]);
    let wound = |f: &mut Field, rng: &mut Rng, u: V3, a: f64, b: f64, depth: f64| {
        let (p, n) = surf(u);
        let t = UP.cross(n).unit();
        let mm = M3([t, n.cross(t), n]);
        f.sub(Displace(Ellipsoid(pp(p + n * 0.4), v(a, b, depth), rb * mm), rag.clone(), 0.9), 0.25);
        for i in 0..15 {
            // torn plates curling off the rim
            let w = 2.0 * PI * i as f64 / 15.0 + rng.uniform(-0.12, 0.12);
            let o = mm.0[0] * w.cos() * a + mm.0[1] * w.sin() * b;
            let (q, m) = surf(p + o * 1.04);
            let od = (o - m * o.dot(m)).unit();
            let s = rng.uniform(0.8, 1.35);
            f.add(
                Ellipsoid(
                    pp(q + m * 0.15),
                    v(s, 0.85, cfg.pick(0.42, 0.6)),
                    rb * M3([(od + m * 0.0).cross(m), (od - m * 0.55).unit(), (m + od * 0.55).unit()]),
                ),
                0.2,
            );
        }
        (p, n, mm)
    };
    // the flank torn to the ribs
    let (p, _n, mm) = wound(&mut f, &mut rng, flank, 5.1, 4.7, 2.7);
    for i in 0..5 {
        // curved ribs crossing the hole, one snapped
        let x = -3.6 + 1.8 * i as f64;
        let mut qq = Vec::new();
        for y in linspace(-5.4, 5.4, 13) {
            let (q, m) = surf(p + mm.0[0] * (x + 0.05 * y * (i as f64 - 2.0)) + mm.0[1] * y);
            qq.push(pp(q - m * 0.75));
        }
        if i == 3 {
            // snapped, both ends jagged
            f.add(Tube::new(&qq[..6], &[vec![0.66; 5], vec![rf(0.35)]].concat(), false), 0.15);
            f.add(Tube::new(&qq[8..], &[vec![rf(0.35)], vec![0.66; 4]].concat(), false), 0.15);
        } else {
            f.add(Tube::new(&qq, &vec![0.68; 13], false), 0.15);
        }
    }
    for i in 0..6 {
        // sinew between them
        let (x, y) = (-2.8 + 1.1 * i as f64, rng.uniform(-2.6, 2.6));
        let (a, m) = surf(p + mm.0[0] * x + mm.0[1] * y);
        let (b, m2) = surf(p + mm.0[0] * (x + 1.7) + mm.0[1] * (y + rng.uniform(-1.4, 1.4)));
        f.add(Cone(pp(a - m * 1.0), pp(b - m2 * 1.0), rf(0.33), rf(0.33)), 0.25);
    }
    // the crown broken open over the brain
    let (p, n, mm) = wound(&mut f, &mut rng, crown, 4.3, 3.9, 2.0);
    f.add(Ellipsoid(pp(p - n * 1.3), v(3.5, 3.1, 1.9), rb * mm), 0.1);
    for s in [-1.0, 1.0] {
        // two lobes of folds, winding back and forth
        for j in 0..4 {
            let mut qq = Vec::new();
            let y = -2.3 + 1.45 * j as f64;
            for x in linspace(0.3, 3.0 - 0.18 * (j as f64 - 1.5).powi(2), 8) {
                let yy = y + 0.42 * (3.6 * x + j as f64 + s).sin();
                let zz = 1.75 * (1.0 - (x / 3.7).powi(2) - (yy / 3.3).powi(2)).max(0.05).sqrt();
                qq.push(pp(p - n * 1.25 + mm.0[0] * x * s + mm.0[1] * yy + n * zz));
            }
            f.add(rope(&qq, 0.58, 0.58, 0.0, 1.6, 3), 0.06);
        }
    }
    // the clouded eye under a drooping lid
    let (ss, ne) = surf(eye_d);
    let (ec, ree) = (ss - ne * 2.0, 4.6);
    f.sub(Sphere(pp(ec + ne * 0.9), ree * 1.16), 0.6);
    let upl = (UP - ne * ne[2]).unit();
    let sdl = upl.cross(ne);
    let lidu = (upl + sdl * 0.16).unit(); // the lids sit crooked
    let gz = (ne - upl * 0.3 - sdl * 0.22).unit();
    let look = Look { axis: vv(ne), up: vv(lidu), lids: (0.3, 0.66), rim: Some(0.6), gaze: Some(vv(gz)), pupil: false };
    eye(cfg, &mut f, pp(ec), ree, &mut rng, look);
    let gu = sdl.cross(gz).unit();
    // the cataract
    f.add(Ellipsoid(pp(ec + gz * ree * 0.97), v(ree * 0.48, ree * 0.48, 0.5), rb * M3([gu.cross(gz), gu, gz])), 0.05);
    let ls = lidu.cross(ne);
    for (y0, y1, r) in [(0.52, 0.3, 0.2), (0.7, 0.52, 0.22), (0.86, 0.72, 0.18), (-0.82, -0.72, 0.18)] {
        // creases of the sagging lids
        let mut ww = Vec::new();
        for x in linspace(-0.88, 0.88, 13) {
            let y = (y0 + (y1 - y0) * x * x) * (1.0 - x * x).sqrt();
            ww.push(pp(ec + (ls * x + lidu * y + ne * (1.0 - x * x - y * y).max(0.0).sqrt()) * (ree + 0.68)));
        }
        for (a, b) in ww.windows(2).map(|w| (w[0], w[1])) {
            f.sub(Cone(a, b, r, r), 0.18);
        }
    }
    for j in 0..7 {
        // swollen veins creeping over the white
        let a = 0.5 + 0.9 * j as f64;
        let o = sdl * a.cos() + gu * a.sin();
        let ww = linspace(0.56, 1.05, 6)
            .map(|t| {
                pp(ec + (gz * t.cos() + (o + gz.cross(o) * 0.25 * (9.0 * t + j as f64).sin()) * t.sin()).unit() * (ree * 0.985))
            })
            .collect::<Vec<_>>();
        f.add(rope(&ww, rf(0.2), rf(0.3), 0.0, 1.6, 2), 0.1);
    }
    let brow = linspace(-1.0, 1.0, 9).map(|s| {
        let (p, n) = surf((ne + sdl * 1.0 * s + upl * (0.86 - 0.42 * s * s - 0.12 * s)).unit());
        pp(p + n * 0.3)
    });
    let brow = brow.collect::<Vec<_>>();
    f.add(rope(&brow, 1.0, 1.0, 0.0, 1.6, 3), 0.6);
    for [a, ln] in [[-0.5, 3.4], [-0.12, 5.0], [0.32, 4.0]] {
        // pus running from the lower lid
        let q = ec + (sdl * a - upl * 0.66 * (1.0 - a * a) + ne * 0.72) * (ree * 1.05);
        let mut tt = vec![q];
        for t in [0.35, 0.7, 1.0] {
            let (b, m) = surf(q - upl * ln * t);
            tt.push(b + m * 0.3);
        }
        f.add(rope(&tt.iter().copied().map(|x| pp(x)).collect::<Vec<_>>(), rf(0.36), rf(0.42), 0.0, 1.6, 4), 0.12);
        f.add(Sphere(pp(tt[tt.len() - 1]), rf(0.6)), 0.15);
    }
    // the maw: hanging open, dropped on its left where the hinge has gone
    let aa = 62.0_f64.to_radians();
    let lip = |a: f64, sgn: f64| {
        let x = a / aa;
        let w = (1.0 - (x * x).min(1.0)).powf(0.5);
        (-14.0_f64).to_radians() - 5.0_f64.to_radians() * x
            + (if sgn > 0.0 { 5.5_f64.to_radians() * w } else { -(23.0 + 7.0 * x).to_radians() * w })
    };
    for a in linspace(-aa, aa, 31) {
        let (eu, el) = (lip(a, 1.0), lip(a, -1.0));
        let (p, n) = surf(dir(a, (eu + el) / 2.0));
        let tg = (dir(a + 0.01, (eu + el) / 2.0) - dir(a, (eu + el) / 2.0)).unit();
        let dp = 2.6 + 3.4 * (1.0 - (a / aa).powi(2));
        f.sub(
            Ellipsoid(
                pp(p - n * (dp * 0.5 - 0.6)),
                v(0.95, ((eu - el) * 5.3).max(0.4), dp * 0.5 + 0.7),
                rb * M3([tg, n.cross(tg), n]),
            ),
            0.25,
        );
    }
    for sgn in [1.0, -1.0] {
        let mut ll = Vec::new();
        for a in linspace(-aa * 1.03, aa * 1.03, 21) {
            let (p, n) = surf(dir(a, lip((-aa).max(aa.min(a)), sgn)));
            ll.push(pp(p + n * (0.12 + 0.18 * (9.0 * a + sgn).sin())));
        }
        f.add(rope(&ll, 0.66, 0.66, 0.2, 2.7, 2), 0.35);
        for mut a in linspace(-aa * 0.84, aa * 0.84, 15) {
            // gapped, broken teeth
            if rng.unit() < 0.2 {
                continue;
            }
            a += rng.uniform(-0.03, 0.03);
            let e = lip(a, sgn) - sgn * 1.5_f64.to_radians();
            let (p, n) = surf(dir(a, e));
            let vt = (dir(a, e - sgn * 0.05) - dir(a, e)).unit();
            let side = vt.cross(n).unit() * rng.uniform(-0.3, 0.3);
            let kind = rng.unit();
            let ln = if kind < 0.35 { rng.uniform(2.4, 3.3) } else { rng.uniform(1.0, 1.9) };
            let r = if kind < 0.35 { 0.62 } else { 0.55 };
            let q = p - n * 0.45;
            f.add(Cone(pp(q), pp(q + (vt + side) * ln * 0.55 + n * 0.25), r, r * 0.75), 0.1);
            f.add(
                Cone(
                    pp(q + (vt + side) * ln * 0.55 + n * 0.25),
                    pp(q + (vt + side) * ln),
                    r * 0.75,
                    cfg.choose(if kind < 0.7 { 0.2 } else { 0.42 }, rf(0.22)),
                ),
                0.03,
            );
        }
    }
    for (i, mut a) in [0.62, 0.72, 0.82, 0.92].into_iter().enumerate() {
        // sinew across the torn cheek
        a *= aa;
        let (p, n) = surf(dir(a, lip(a, 1.0)));
        let (q, _) = surf(dir(a - 0.05 * (i % 2) as f64, lip(a, -1.0)));
        f.add(rope(&[pp(p), pp((p + q) / 2.0 - n * 0.35), pp(q)], rf(0.4), rf(0.36), 0.0, 1.6, 4), 0.25);
    }
    // tongue: out over the lip and down to the ground
    let (p, n) = surf(dir(-0.18, lip(-0.18, -1.0)));
    let (r0, _) = surf(dir(-0.05, (-22.0_f64).to_radians()));
    let tipx = pp(p + n * 1.6);
    let tt = vec![
        pp(r0 * 0.6),
        pp(p + n * 0.1 + UP * 0.9),
        tipx + v(0.0, -0.6, -1.0),
        v(tipx[0] - 0.8, tipx[1] - 1.1, hh + 1.5),
        v(tipx[0] - 2.6, tipx[1] - 3.4, hh + 0.6),
    ];
    f.add(rope(&tt, 1.5, 0.85, 0.0, 1.6, 8), 0.2);
    let qq = spline(&tt, 8);
    for i in 10..qq.len() - 4 {
        // midline groove
        let d = (qq[i + 1] - qq[i]).unit();
        let o = (v(0.0, -1.0, 0.25) - d * v(0.0, -1.0, 0.25).dot(d)).unit();
        f.sub(Cone(qq[i] + o * 1.45, qq[i + 1] + o * 1.4, 0.35, 0.35), 0.12);
    }
    // eyestalks: (root az, el, length, out az, el), then the state
    for [az, el, ll, oa, oe] in [
        [-32.0_f64, 56.0, 13.0, -42.0, 38.0],
        [30.0, 62.0, 14.0, 26.0, 48.0],
        [165.0, 60.0, 13.0, 175.0, 45.0],
        [78.0, 58.0, 12.0, 92.0, 30.0],
    ] {
        // alive
        let (p, n) = surf(dir(az.to_radians(), el.to_radians()));
        let (tip, tan) = stalk(cfg, &mut f, pp(p), vv(n), vv(dir(oa.to_radians(), oe.to_radians())), ll, &mut rng, (1.35, 0.8));
        let re = rng.uniform(1.5, 1.75);
        let c = tip + tan * re * 0.7;
        f.add(Cone(tip - tan * 0.7, c, 0.85, re * 0.8), 0.35);
        let lk = (tan * 0.5 + v(0.15 * tip[0].signum(), -1.0, -0.25) * (if az < 120.0 { 0.9 } else { -0.5 })).unit();
        eye(cfg, &mut f, c, re, &mut rng, Look { axis: lk, up: UP, lids: (0.5, 0.5), rim: None, gaze: None, pupil: true });
    }
    for (az, el, ln) in [(-84.0_f64, 34.0_f64, 10.5), (118.0, 24.0, 9.5), (-150.0, 22.0, 10.0)] {
        // dead: hanging down the side
        let (p, n) = surf(dir(az.to_radians(), el.to_radians()));
        let mut m = n;
        let mut tt = vec![pp(p - n * 0.8), pp(p + n * 1.7)];
        for t in [0.25_f64, 0.5, 0.75, 1.0] {
            let (q, out) = surf(dir(az.to_radians() + 0.12 * (5.0 * t).sin(), (el - 62.0 * t * ln / 10.0).to_radians()));
            m = out;
            tt.push(pp(q + m * (1.35 - 0.35 * t)));
        }
        f.add(rope(&tt, 1.25, 0.8, 0.16, 0.9, 9), 0.25);
        let c = tt[tt.len() - 1] - UP * 0.9 + vv(m) * 0.15;
        f.add(Sphere(c, 1.5), 0.3);
        let axis = (vv(m) - UP * 0.5).unit();
        eye(cfg, &mut f, c, 1.45, &mut rng, Look { axis, up: UP, lids: (0.2, 0.25), rim: None, gaze: None, pupil: false });
    }
    for (az, el, ll) in [(-62.0_f64, 78.0_f64, 3.4), (128.0, 70.0, 2.8), (52.0, 34.0, 2.6)] {
        // stumps: a ragged collar round a splinter of bone
        let (p, n) = surf(dir(az.to_radians(), el.to_radians()));
        f.add(rope(&[pp(p - n), pp(p + n * ll * 0.5), pp(p + n * ll + vv(v(0.3, 0.2, 0.0)))], 1.45, 1.05, 0.12, 0.9, 7), 0.5);
        let (u, vvv, w) = frame(vv(n), UP);
        let e = pp(p + n * ll);
        f.sub(Sphere(e + w * 0.75, 0.85), 0.1);
        for i in 0..5 {
            let o = u * (1.257 * i as f64).cos() + vvv * (1.257 * i as f64).sin();
            f.add(
                Cone(e + o * 0.8 - w * 0.4, e + o * (1.1 + 0.2 * (i % 2) as f64) + w * rng.uniform(0.3, 0.9), 0.45, rf(0.28)),
                0.12,
            );
        }
        f.add(Cone(e - w, e + w * 1.3, 0.5, rf(0.3)), 0.08);
    }
    // rot: holes eaten into the plates, blisters
    for _ in 0..34 {
        let u = rng.normal3(0.0, 1.0).unit();
        if [eye_d, mouth_d, flank, crown].iter().any(|d| u.dot(*d).clamp(-1.0, 1.0).acos() < 33.0_f64.to_radians()) {
            continue;
        }
        let (p, n) = surf(u);
        let r = rng.uniform(0.45, 1.0);
        if rng.unit() < 0.65 {
            f.sub(Displace(Sphere(pp(p + n * r * 0.35), r), rag.clone(), 0.5), 0.12);
        } else {
            f.add(Sphere(pp(p - n * r * 0.2), r * 0.8), 0.2);
        }
    }
    let head_top = pp(v(0.0, 0.0, RADII[2]))[2] - hh;
    // the split belly and the gut heaped over a fallen gravestone
    let sl = v(1.5, 4.5, hh + 0.9);
    f.add(Cuboid(sl, v(3.6, 5.4, 0.85), 0.35, rot(5.0, -4.0, 24.0)), 0.1);
    let bb = pp(v(0.0, 0.5, -RADII[2]));
    for i in 0..9 {
        // torn edge of the belly
        let w = 2.0 * PI * i as f64 / 9.0;
        let (p, n) = surf(v(0.33 * w.cos(), 0.05 + 0.42 * w.sin(), -1.0));
        f.add(Cone(pp(p), pp(p + n * rng.uniform(1.0, 2.0)), 0.95, rf(0.4)), 0.4);
    }
    let g = hh + 1.0;
    let guts = [
        vec![
            bb + v(0.0, 0.0, 2.5),
            bb + v(1.0, -0.8, -1.0),
            v(3.6, -0.6, g + 1.6),
            v(5.4, 2.2, g + 0.8),
            v(3.0, 5.6, g + 1.8),
            v(-0.8, 5.8, g + 1.9),
            v(-3.6, 3.4, g + 0.6),
            v(-3.2, 0.0, g + 0.4),
            v(0.2, -1.6, g + 0.5),
            v(3.4, -3.4, g + 0.2),
            v(7.4, -2.6, g - 0.1),
            v(10.6, -5.2, g - 0.2),
            v(9.0, -8.6, g - 0.2),
            v(5.4, -9.4, g - 0.3),
        ],
        vec![
            bb + v(-0.8, 1.2, 2.0),
            bb + v(-0.9, 1.6, -1.4),
            v(-1.8, 4.2, g + 2.6),
            v(1.4, 4.4, g + 2.4),
            v(2.6, 1.4, g + 2.2),
            v(0.0, 0.6, g + 1.8),
            v(-1.8, 2.4, g + 1.2),
            v(-4.8, 6.0, g - 0.1),
            v(-6.6, 9.8, g - 0.2),
            v(-3.2, 12.4, g - 0.2),
            v(0.4, 13.8, g - 0.2),
        ],
        vec![bb + v(0.6, 1.8, 2.0), bb + v(0.9, 1.9, -1.6), v(1.6, 3.0, g + 1.4), v(1.2, 3.0, g)],
    ];
    for (i, gg) in guts.iter().enumerate() {
        f.add(rope(&gg, if i < 2 { 1.25 } else { 1.9 }, if i < 2 { 1.0 } else { 2.2 }, 0.22, 1.9, 7), 0.12);
    }
    for [x, y] in [[-1.4, -4.6], [2.6, -6.2]] {
        // slime dripped under the jaw
        f.add(Displace(Ellipsoid(v(x - 2.0, y - 6.0, hh + 0.15), v(2.6, 1.8, 0.5), M3::ID), grain([(0.2, &nf)]), 0.2), 0.4);
    }
    // graveyard
    for [x, y, a, tl, w, t] in [[-14.5, 9.0, 28.0, -10.0, 3.1, 7.6], [13.6, 12.0, -34.0, 9.0, 2.7, 6.4]] {
        let rr = rot(tl, 6.0, a);
        let o = v(x, y, hh - 0.3);
        let ll = |q: V3| o + rr * q;
        f.add(Cuboid(ll(v(0.0, 0.0, t / 2.0)), v(w, 0.8, t / 2.0 + 0.3), 0.2, rr), 0.05);
        f.add(Ellipsoid(ll(v(0.0, 0.0, t)), v(w, 0.8, w * 0.75), rr), 0.05);
        f.add(Cuboid(ll(v(0.0, 0.0, 0.4)), v(w + 0.7, 1.4, 0.7), 0.25, rr), 0.1);
        for [s, e] in [[v(0.0, -0.95, t * 0.55), v(0.0, -0.95, t + 1.0)], [v(-1.1, -0.95, t * 0.9), v(1.1, -0.95, t * 0.9)]] {
            // a cut cross
            f.sub(Cone(ll(s), ll(e), 0.42, 0.42), 0.05);
        }
        for z in [0.24, 0.38] {
            f.sub(Cone(ll(v(-w * 0.6, -0.95, t * z)), ll(v(w * 0.6, -0.95, t * z)), 0.3, 0.3), 0.05);
        }
        f.sub(Stone::new(ll(v(w, 0.0, t + 1.2)), v(1.7, 2.0, 1.6), rr, seed + 9, 22, 0.35), 0.05); // chipped corner
        f.add(Displace(Ellipsoid(v(x, y, hh), v(w + 2.0, 2.6, 0.7), rot(0.0, 0.0, a)), rag.clone(), 0.4), 0.4);
    }
    let c = v(-14.5, -7.5, hh); // a grave opening: a mound and a clawing hand of bone
    f.add(Displace(Ellipsoid(c, v(4.6, 3.6, 1.2), rot(0.0, 0.0, 30.0)), rag.clone(), 0.6), 0.4);
    let ww = c + v(0.3, -0.2, 4.4);
    f.add(Cone(c + v(-0.5, 0.4, 0.0), ww + v(-0.35, 0.0, 0.0), 0.62, 0.55), 0.2);
    f.add(Cone(c + v(0.6, 0.6, 0.0), ww + v(0.35, 0.0, 0.0), 0.58, 0.52), 0.2);
    f.add(Ellipsoid(ww + v(0.0, 0.0, 0.5), v(1.05, 0.65, 0.85), M3::ID), 0.25);
    for i in 0..5 {
        let a = (i as f64 - 2.0) * 0.36 + (if i == 4 { 0.35 } else { 0.0 });
        let d = v(a.sin(), -0.15, a.cos());
        let k0 = ww + v(0.0, 0.0, 0.7) + d * 1.5;
        let k1 = k0 + (d + v(0.0, -0.6, 0.0)).unit() * (if i < 4 { 1.25 } else { 0.9 });
        let k2 = k1 + (d * 0.2 + v(0.0, -1.0, -0.45)).unit() * 1.05;
        for (aaa, bbb, r) in [(ww + v(0.0, 0.0, 0.6), k0, 0.42), (k0, k1, 0.42), (k1, k2, 0.38)] {
            f.add(Cone(aaa, bbb, rf(r), rf(r * 0.85)), 0.06);
        }
        f.add(Sphere(k0, 0.55), 0.06);
        f.add(Sphere(k1, rf(0.48)), 0.06);
    }
    let (s2, _) = monster::undead::skull_ops(cfg, v(14.8, -11.0, hh + 1.9), rot(-10.0, 14.0, 35.0), 1.0, 6.0, true);
    f.apply_ops(&s2);
    let mut bones = [
        bones::bone(cfg, v(8.0, -15.5, hh + 0.7), v(2.8, -18.6, hh + 0.7), 0.5, 0.9),
        bones::bone(cfg, v(18.6, -2.6, hh + 0.7), v(17.0, 3.4, hh + 0.7), 0.5, 0.9),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    bones.extend(bones::bone(cfg, v(-7.0, 17.0, hh + 0.7), v(-2.0, 19.6, hh + 0.7), 0.5, 0.85));
    f.apply_ops(&bones);
    for i in 0..20 {
        // clods and stones
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(12.5, 21.5));
        let s = rng.uniform(0.6, 1.3);
        f.add(
            Stone::new(
                v(r * a.cos(), r * a.sin(), hh + 0.25 * s),
                v(s, 0.8 * s, 0.7 * s),
                rot(0.0, 0.0, 57.0 * i as f64),
                seed + 20 + i as u64,
                12,
                0.15,
            ),
            0.12,
        );
    }
    for [x, y, ll, r] in
        [[-18.6, 1.0, 2.6, 1.3], [-17.0, 2.4, 1.8, 1.0], [-19.0, 3.2, 1.5, 0.9], [8.0, 18.0, 2.4, 1.2], [9.6, 17.2, 1.6, 0.9]]
    {
        // grave fungus
        f.add(Cone(v(x, y, hh - 0.2), v(x + 0.2, y, hh + ll), cfg.pick(0.48, 0.6), cfg.pick(0.48, 0.6)), 0.2);
        f.add(Ellipsoid(v(x + 0.2, y, hh + ll), v(r, r, 0.6 * r), M3::ID), 0.1);
    }
    f.map(|p, d| {
        d.max(if p[2] < hh + 2.0 {
            (hh - 0.6 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.2))
        } else {
            (p[0].powi(2) + p[1].powi(2)).sqrt() - (r_b - 0.1)
        })
    });
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    f.fill_voids();
    figure(base.union(&f.to_solid()?), &[("head_top", head_top)])
}

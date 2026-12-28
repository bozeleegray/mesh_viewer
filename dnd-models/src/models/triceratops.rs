//! Triceratops (#1091), Huge in the SRD, on the 50 mm Large base like the other Huge figures: a mother standing over
//! her nest, head lowered so that horns and frill face the predator whose tracks lead away through the mud in front of her.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{frame, linspace, rot, v, M3, UP, V3};
use crate::kits::arthro::{Station, Sweep};
use crate::kits::common::tube_chunks;
use crate::kits::dino::{fern, lattice, leg, log, mud, scale, track};
use crate::kits::monster::kobold::catmull;
use crate::kits::monster::num::one_piece;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Field, Func, Local, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const FRILL_TILT: f64 = 44.0_f64.to_radians();
/// Saddle-shaped shield behind the skull. L: head frame (x side, y up, z forward).
fn frill(cfg: &Cfg, ll: &Local) -> (Vec<Op>, Vec<Op>, impl Fn(f64, f64) -> V3) {
    let ll = *ll;
    let (s, c) = (FRILL_TILT.sin(), FRILL_TILT.cos());
    let oo = v(0.0, 0.9, 1.0);
    let th = cfg.pick(0.55, 0.68);
    let edge = move |ph: f64| {
        // outline: broad, a little wider than long
        9.6 + 0.9 * (2.0 * ph).cos() + 0.25 * ph.sin()
    };
    let sag = move |x: f64, l: f64| {
        // the sides fall back and the rim turns up
        -0.03 * x * x + 0.022 * l.max(0.0).powi(2)
    };
    let fn_ = move |p: V3| {
        let [x, y, z] = (ll.r.inv(p - ll.c) / ll.s).0;
        let (y, z) = (y - oo[1], z - oo[2]);
        let (l, n) = (y * s - z * c, y * c + z * s);
        let (q, ph) = ((x * x + l * l).sqrt(), l.atan2(x));
        let e = edge(ph);
        let u = (q / e).clamp(0.0, 1.2);
        let rim = 0.28 * (-((u - 0.93) / 0.07).powi(2)).exp();
        let groove = 0.24
            * (ph * 15.0 + 0.9 * (q * 0.9).sin()).cos().clamp(0.0, 1.0).powi(3)
            * ((u - 0.42) / 0.2).clamp(0.0, 1.0)
            * ((0.86 - u) / 0.08).clamp(0.0, 1.0);
        let slope = (1.0 + (0.06 * x).powi(2) + (0.044 * l.max(0.0)).powi(2)).sqrt();
        let sheet = (n - sag(x, l)).abs() / slope - (th + rim - groove + 0.5 * (1.0 - u * 1.6).clamp(0.0, 1.0));
        let low = (-0.32 * x.abs() - 1.0 - l) * 0.9; // lower corners
        smax(smax(sheet, (q - e) * 0.9, 0.35), low, 0.5) * 0.9 * ll.s
    };
    let ops = vec![add(Func(fn_, ll.c - V3::splat(13.5 * ll.s), ll.c + V3::splat(13.5 * ll.s)), 0.7)];
    let at = move |ph: f64, k: f64| {
        let q = edge(ph) * k;
        let (x, l) = (q * ph.cos(), q * ph.sin());
        let n = sag(x, l);
        ll.p(oo + v(x, l * s + n * c, -l * c + n * s))
    };
    let mut studs = Vec::new();
    for ph in linspace(-14.0, 194.0, 17).map(f64::to_radians) {
        // studs round the rim
        let (a, b) = (at(ph, 0.93), at(ph, 1.065));
        studs.push(add(Cone(a, b, 1.05 * ll.s, cfg.pick(0.5, 0.58)), 0.35));
    }
    (ops, studs, at)
}

/// Returns (skin parts, hard parts added after the skin texture).
fn head(cfg: &Cfg, ll: &Local) -> (Vec<Op>, Vec<Op>, impl Fn(f64, f64) -> V3) {
    let (mut mm, mut hh) = (Vec::new(), Vec::new());
    mm.push(add(ll.ell(v(0.0, 0.3, 1.2), v(3.3, 3.1, 3.4), M3::ID), 1.2));
    mm.push(add(ll.ell(v(0.0, 0.35, 4.6), v(2.45, 2.5, 4.0), M3::ID), 1.0));
    mm.push(add(ll.ell(v(0.0, 0.1, 8.0), v(1.75, 2.0, 2.7), M3::ID), 0.9));
    let jt = rot(9.0, 0.0, 0.0); // lower jaw, slightly dropped
    mm.push(add(ll.ell(v(0.0, -2.5, 3.9), v(2.0, 1.35, 4.6), jt), 0.7));
    let (fr, studs, at) = frill(cfg, ll);
    mm.extend(fr);
    for sg in [-1.0, 1.0] {
        mm.push(add(ll.ell(v(sg * 2.0, -1.5, 2.9), v(1.35, 1.7, 2.6), M3::ID), 0.8)); // cheek
        mm.push(add(ll.ell(v(sg * 2.0, 1.7, 4.0), v(1.15, 1.0, 1.7), M3::ID), 0.7)); // brow
        mm.push(add(ll.cone(v(sg * 2.7, -1.5, 1.9), v(sg * 4.3, -3.0, 1.0), 1.15, cfg.pick(0.45, 0.58)), 0.6));
        // cheek spike
    }
    hh.extend(studs);
    // mouth: a narrow wedge that opens toward the beak
    for sg in [-1.0, 1.0] {
        hh.push(sub(ll.cone(v(sg * 2.0, -1.5, 5.2), v(sg * 1.35, -1.75, 10.4), 0.22, 0.42), 0.12));
    }
    hh.push(sub(ll.ell(v(0.0, -1.9, 10.3), v(2.4, 0.42, 2.4), rot(6.0, 0.0, 0.0)), 0.15));
    // beak: hooked above, scooped below
    let bb = catmull(&[v(0.0, 0.5, 8.6), v(0.0, 0.35, 10.4), v(0.0, -0.7, 11.6), v(0.0, -1.75, 11.9)], 6);
    for q in tube_chunks(
        &bb.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(),
        &linspace(1.62, cfg.pick(0.42, 0.55), bb.len()).map(|tt| tt * ll.s).collect::<Vec<_>>(),
        12,
        true,
    ) {
        hh.push(add(q, 0.45));
    }
    let bb = catmull(&[v(0.0, -2.75, 6.6), v(0.0, -3.05, 8.8), v(0.0, -2.6, 10.4)], 6);
    for q in tube_chunks(
        &bb.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(),
        &linspace(1.25, cfg.pick(0.5, 0.6), bb.len()).map(|tt| tt * ll.s).collect::<Vec<_>>(),
        12,
        true,
    ) {
        hh.push(add(q, 0.4));
    }
    for sg in [-1.0, 1.0] {
        hh.push(sub(ll.ell(v(sg * 1.75, 0.45, 8.7), v(0.55, 0.62, 0.95), rot(-20.0, 0.0, 0.0)), 0.2)); // nostril
                                                                                                       // eye under the horn, with
                                                                                                       // a lid above and below
        let e = v(sg * 2.85, 0.5, 5.2);
        hh.push(add(ll.sphere(e, 0.98), 0.35));
        hh.push(sub(ll.ell(e + v(sg * 0.75, -0.05, 0.1), v(0.66, 0.62, 0.8), M3::ID), 0.1));
        hh.push(add(ll.sphere(e + v(sg * 0.36, -0.03, 0.05), 0.76), 0.0));
        hh.push(sub(ll.sphere(e + v(sg * 1.16, -0.02, 0.15), 0.27), 0.06));
        // brow horn, ringed at the root and grooved along its length
        let ww = catmull(
            &[v(sg * 1.9, 2.0, 3.7), v(sg * 2.5, 4.3, 4.6), v(sg * 3.3, 6.2, 6.7), v(sg * 3.5, 7.7, 9.2), v(sg * 3.0, 9.8, 11.2)],
            7,
        );
        let t = linspace(0.0, 1.0, ww.len()).collect::<Vec<_>>();
        let r = t
            .iter()
            .copied()
            .map(|tt| 1.6 * (1.0 - tt).powf(0.8) + cfg.pick(0.36, 0.52) + (if tt < 0.4 { 0.07 * (tt * 60.0).sin() } else { 0.0 }))
            .collect::<Vec<_>>();
        for q in tube_chunks(
            &ww.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(),
            &r.iter().copied().map(|q| q * ll.s).collect::<Vec<_>>(),
            10,
            true,
        ) {
            hh.push(add(q, 0.35));
        }
    }
    let ww = catmull(&[v(0.0, 1.5, 7.7), v(0.0, 3.0, 8.2), v(0.0, 4.3, 9.3)], 6);
    for q in tube_chunks(
        &ww.iter().copied().map(|p| ll.p(p)).collect::<Vec<_>>(),
        &linspace(1.3, cfg.pick(0.38, 0.54), ww.len()).map(|tt| tt * ll.s).collect::<Vec<_>>(),
        12,
        true,
    ) {
        hh.push(add(q, 0.5));
    }
    (mm, hh, at)
}

/// Scale mosaic, larger feature scales and folds, displaced into the field near its surface.
fn skin(cfg: &Cfg, f: &mut Field, seed: u64, hh: f64, ll: &Local) {
    let mut rng = Rng::new(seed);
    let a = cfg.pick(0.92, 1.4);
    let (small, big) = (lattice(f, a, 0.38, &mut rng), lattice(f, 4.6, 0.45, &mut rng));
    let nz = Noise3::new(3.0, seed + 3);
    f.ripple(0.9, |p| {
        let mut disp = scale(&small, p, 0.17, 0.34 * a) - 0.09;
        let [(_, b)] = big.nearest::<1>(p);
        disp += 0.26 * (1.0 - (b / 1.15).powi(2)).clamp(0.0, 1.0).powf(0.7); // raised feature scales
        let n = nz.at(p);
        let (y, z) = (p[1], p[2] - hh);
        let mut fold = 0.0;
        for (y0, lean, dep) in
            [(-9.0, 0.15, 0.3), (-7.4, 0.1, 0.26), (0.4, -0.3, 0.24), (2.0, -0.32, 0.18), (13.4, 0.1, 0.2), (15.2, 0.1, 0.18)]
        {
            let u: f64 = y - (y0 + lean * (z - 11.0) + 0.9 * n);
            fold += dep * (0.6 * (-((u + 0.75) / 0.5).powi(2)).exp() - (-(u / 0.28).powi(2)).exp());
        }
        if y > -10.5 {
            disp += fold * ((z - 5.5) / 2.0).clamp(0.0, 1.0);
        }
        let ring = (z * 4.2 + 2.2 * n).sin().clamp(0.0, 1.0).powi(3); // creases above the feet
        disp -= 0.16 * ring * ((6.0 - z) / 1.5).clamp(0.0, 1.0) * ((z - 1.6) / 0.6).clamp(0.0, 1.0);
        let q = ll.r.inv(p - ll.c) / ll.s; // quieter on the head and the frill
        let face = ((q[2] + 0.5) / 2.0).clamp(0.0, 1.0);
        let on_frill = (q[2] + 0.9 * (q[1] - 1.0)).abs() < 5.0 && q[2] > -7.5 && y < -5.0 && z > 6.5;
        let shield = if on_frill { (q[0].hypot(q[1]) - 4.0).clamp(0.0, 1.0) } else { 0.0 };
        -disp * (1.0 - 0.62 * face.max(shield))
    });
}

/// Mud-rimmed bowl with eggs and a hatchling looking out of its shell.
fn nest(cfg: &Cfg, c: [f64; 2], hh: f64, rng: &mut Rng) -> Vec<Op> {
    let c = v(c[0], c[1], hh);
    let nz = Noise3::new(1.5, 7);
    let r0 = 4.5;
    let bowl = move |p: V3| {
        let q = ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt();
        let top = 0.5 + 1.75 * (-((q - r0) / 1.15).powi(2)).exp() + 0.28 * nz.at(p);
        smax((p[2] - hh - top) * 0.6, q - 6.6, 0.4)
    };
    let mut ops = vec![add(Func(bowl, c - v(6.8, 6.8, 0.8), c + v(6.8, 6.8, 3.2)), 0.2)];
    for i in 0..16 {
        // twigs and stems trodden into the rim
        let t = i as f64 * 2.0 * PI / 16.0 + rng.uniform(-0.15, 0.15);
        let (o, tg) = (v(t.cos(), t.sin(), 0.0), v(-t.sin(), t.cos(), 0.0));
        let m = c + o * (r0 + rng.uniform(-0.3, 0.6)) + v(0.0, 0.0, 2.1);
        let vv = tg * rng.uniform(1.0, 1.7) + o * rng.uniform(-0.4, 0.4);
        ops.push(add(Cone(m - vv, m + vv - v(0.0, 0.0, 0.35), cfg.pick(0.34, 0.5), cfg.pick(0.34, 0.5)), 0.12));
    }
    for [x, y, yaw, tilt] in [[-1.9, 0.9, 20.0, 25.0], [0.3, 2.2, 80.0, 20.0], [2.2, 0.6, -40.0, 25.0], [-1.4, -1.8, 130.0, 22.0]]
    {
        ops.push(add(Ellipsoid(c + v(x, y, 1.35), v(1.05, 1.05, 1.5), rot(90.0 - tilt, 0.0, yaw)), 0.08));
    }
    // hatchling: broken shell, head and small frill
    let e = c + v(1.2, -1.5, 1.5);
    ops.push(add(Ellipsoid(e, v(1.3, 1.3, 1.45), M3::ID), 0.08));
    ops.push(sub(Ellipsoid(e + v(0.0, 0.0, 1.5), v(1.05, 1.05, 0.75), M3::ID), 0.05));
    for t in (0..6).map(|i| f64::from(i) * PI / 3.0) {
        let p = e + v(1.0 * t.cos(), 1.0 * t.sin(), 0.75);
        ops.push(add(Cone(p - v(0.0, 0.0, 0.3), p + v(0.1 * t.cos(), 0.1 * t.sin(), 0.4), 0.42, cfg.pick(0.3, 0.45)), 0.05));
    }
    let h = e + v(0.0, 0.0, 1.6);
    let d = v(-0.75, 0.5, 0.05).unit();
    let s = d.cross(v(0.0, 0.0, 1.0));
    ops.push(add(Cone(e, h, 0.95, 0.85), 0.1));
    ops.push(add(Sphere(h, 1.0), 0.2));
    ops.push(add(Cone(h + d * 0.3, h + d * 1.9 - v(0.0, 0.0, 0.4), 0.8, cfg.pick(0.34, 0.5)), 0.15));
    ops.push(add(Ellipsoid(h - d * 0.55 + v(0.0, 0.0, 0.6), v(1.5, 1.25, 0.5), M3([s, (-d).cross(s), -d])), 0.15));
    for sg in [-1.0, 1.0] {
        ops.push(sub(Sphere(h + d * 0.6 + s * sg * 0.8 + v(0.0, 0.0, 0.2), 0.26), 0.03));
        ops.push(add(
            Cone(
                h + d * 0.5 + s * sg * 0.4 + v(0.0, 0.0, 0.7),
                h + d * 0.9 + s * sg * 0.5 + v(0.0, 0.0, 1.25),
                0.42,
                cfg.pick(0.3, 0.45),
            ),
            0.1,
        ));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1091;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let h = cfg.vox(cfg.pick(0.155, 0.165));
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.8), v(r_top, r_top, hh + 28.0), h);
    let (mut ops, mut hard) = (Vec::new(), Vec::new());
    ops.push(add(Ellipsoid(vv(0.6, 7.2, 13.0), v(6.4, 7.6, 7.0), M3::ID), 0.0)); // hips
    ops.push(add(Ellipsoid(vv(0.2, 0.2, 11.6), v(7.4, 8.2, 7.0), M3::ID), 2.0)); // ribs and belly
    ops.push(add(Ellipsoid(vv(0.0, -5.2, 11.4), v(5.9, 5.4, 6.2), M3::ID), 2.0)); // shoulders
    ops.push(add(Cone(vv(0.0, -6.0, 12.2), vv(-0.6, -9.2, 12.6), 5.0, 3.6), 1.6)); // neck
    let tail = Sweep::new(
        &[
            vv(0.6, 9.0, 13.4),
            vv(1.6, 14.0, 12.4),
            vv(5.4, 17.8, 9.8),
            vv(11.0, 17.6, 7.4),
            vv(15.8, 13.6, 5.8),
            vv(18.4, 8.2, 5.2),
            vv(18.8, 3.2, 5.6),
        ],
        &[5.6, 4.7, 3.6, 2.6, 1.9, 1.25, 0.6],
        &[UP; 7],
    );
    for q in tube_chunks(&tail.p, &tail.r, 12, true) {
        ops.push(add(q, 0.8));
    }
    let log_top = 3.5;
    for (mm, hhh) in [
        leg(
            &[vv(4.6, -5.6, 9.6), vv(6.9, -3.6, 6.9), vv(6.7, -6.2, 3.2), vv(6.8, -7.0, 1.0)],
            &[3.0, 2.35, 1.75, 1.85],
            14.0,
            Ellipsoid(vv(4.7, -4.9, 9.6), v(2.7, 3.4, 4.4), rot(-15.0, 0.0, 0.0)),
            &[-62.0, -22.0, 18.0, 58.0],
        ),
        leg(
            &[vv(-4.6, -6.0, 9.8), vv(-7.0, -5.2, 7.8), vv(-7.0, -9.4, 6.4), vv(-7.2, -11.2, log_top + 0.8)],
            &[3.0, 2.35, 1.75, 1.8],
            -14.0,
            Ellipsoid(vv(-4.7, -5.2, 9.8), v(2.7, 3.4, 4.2), rot(-25.0, 0.0, 0.0)),
            &[-58.0, -18.0, 22.0, 62.0],
        ),
        leg(
            &[vv(4.6, 7.6, 11.8), vv(6.2, 5.0, 7.6), vv(6.1, 8.4, 3.7), vv(6.2, 7.6, 1.0)],
            &[4.0, 2.9, 1.95, 2.1],
            8.0,
            Ellipsoid(vv(4.7, 7.4, 10.8), v(3.0, 4.6, 5.4), rot(-14.0, 0.0, 0.0)),
            &[-54.0, -18.0, 18.0, 54.0],
        ),
        leg(
            &[vv(-3.6, 7.0, 11.8), vv(-5.2, 3.2, 7.6), vv(-5.1, 5.6, 3.7), vv(-5.1, 4.4, 1.0)],
            &[4.0, 2.9, 1.95, 2.1],
            -8.0,
            Ellipsoid(vv(-3.8, 6.4, 10.8), v(3.0, 4.6, 5.4), rot(-22.0, 0.0, 0.0)),
            &[-54.0, -18.0, 18.0, 54.0],
        ),
    ] {
        ops.extend(mm);
        hard.extend(hhh);
    }
    let fwd = v(-0.16, -1.0, -0.4).unit();
    let (u, vvv, w) = frame(fwd, UP);
    let ll = Local { c: vv(-0.7, -9.3, 12.5), r: M3([u, vvv, w]), s: 0.98 };
    let (mm, hhh, at) = head(cfg, &ll);
    ops.extend(mm);
    hard.extend(hhh);
    f.apply_ops(&ops);
    skin(cfg, &mut f, seed, hh, &ll);
    for s in linspace(-6.5, 8.0, 9) {
        // knobs down the back, then down the tail
        if let Some(p) = f.surface_point(vv(0.3, s, 13.0), v(0.0, 0.0, 1.0), 12.0) {
            hard.push(add(Ellipsoid(p, v(0.62, 0.85, 0.6), M3::ID), 0.3));
        }
    }
    for s in linspace(4.5, tail.length() - 5.0, 9) {
        let Station { p, d, r, .. } = tail.at(s);
        let k = 0.45 + 0.05 * r;
        hard.push(add(Sphere(p + d * r, k + 0.1), 0.3));
    }
    let (a, b) = (vv(-15.6, -12.9, 1.8), vv(-2.2, -10.9, 1.7));
    hard.extend(log(a, b, 1.95, seed));
    hard.extend(nest(cfg, [-13.0, 11.0], hh, &mut rng));
    for (c, n, ln) in [([15.6, -6.4], 7, 5.0), ([-18.6, -2.6], 7, 4.6), ([13.2, 7.0], 6, 3.6), ([1.6, 20.0], 6, 3.6)] {
        hard.extend(fern(cfg, c, hh, n, ln, rng.uniform(0.0, 1.0), &mut rng));
    }
    hard.extend(mud([2.6, -18.4], [12.6, -15.4], 4.6, hh));
    hard.extend(track([3.4, -17.8], 20.0, hh));
    hard.extend(track([11.6, -16.2], 40.0, hh));
    for _ in 0..22 {
        // stones
        let (t, q) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(10.0, 21.5));
        let (x, y, g) = (q * t.cos(), q * t.sin(), rng.uniform(0.45, 0.95));
        if (x + 13.0).hypot(y - 11.0) < 7.5 || (y < -12.0 && x > -2.0) {
            continue;
        }
        hard.push(add(Ellipsoid(v(x, y, hh + 0.25), v(g, 0.8 * g, 0.7 * g), rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.12));
    }
    f.apply_ops(&hard);
    f.floor(hh - 0.6);
    f.within(r_top - 0.2);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let head_top = at(PI / 2.0, 1.1)[2] + 0.4 - hh;
    let man = f.to_solid()?;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(one_piece(&base + &man)?, &[("head_top", head_top)])
}

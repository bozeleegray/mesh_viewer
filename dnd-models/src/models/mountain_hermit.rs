//! Mountain Hermit (#1781), Medium NPC, 25 mm base: a hermit who has meditated so long that the snow has settled on him.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{interp, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::common::{arange, grain};
use crate::kits::loft;
use crate::kits::monster::loft::{row, Loft};
use crate::kits::monster::num::arclen;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{smax, Cone, Displace, Ellipsoid, Field, Func, Local, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const SIGNS: [&[[[f64; 2]; 2]]; 8] = [
    &[[[-0.3, 0.32], [0.3, 0.32]], [[-0.3, -0.05], [0.3, -0.05]], [[0.0, -0.05], [0.0, -0.35]]],
    &[[[-0.3, -0.3], [0.0, 0.32]], [[0.0, 0.32], [0.3, -0.3]]],
    &[[[-0.3, 0.3], [-0.3, -0.3]], [[-0.3, -0.3], [0.3, -0.3]], [[0.3, -0.3], [0.3, 0.3]], [[0.0, 0.3], [0.0, 0.05]]],
    &[[[-0.3, 0.0], [0.3, 0.0]], [[0.0, 0.35], [0.0, -0.35]]],
    &[[[-0.3, 0.3], [0.3, 0.3]], [[0.3, 0.3], [-0.3, -0.3]], [[-0.3, -0.3], [0.3, -0.3]]],
    &[[[-0.3, 0.1], [0.0, -0.3]], [[0.0, -0.3], [0.3, 0.1]], [[0.0, 0.35], [0.0, 0.1]]],
    &[[[-0.3, 0.32], [0.3, 0.32]], [[-0.3, 0.0], [0.3, 0.0]], [[-0.3, -0.32], [0.3, -0.32]]],
    &[[[0.0, 0.35], [-0.3, 0.0]], [[-0.3, 0.0], [0.0, -0.35]], [[0.0, -0.35], [0.3, 0.0]], [[0.3, 0.0], [0.0, 0.35]]],
];
const O: V3 = v(0.0, 0.9, 2.6);
const BZ: [f64; 7] = [-0.2, 3.0, 6.0, 8.2, 9.5, 10.4, 11.2];
const BR: [f64; 7] = [6.0, 5.8, 5.4, 5.1, 4.5, 3.2, 2.0];
const CY: f64 = 1.5;
/// Point over the seat: the top of the step under him.
fn on_seat(x: f64, y: f64, z: f64) -> V3 {
    O + v(x, y, z)
}

fn blanket_r(a: f64, z: f64) -> f64 {
    let fold = (9.0 * a + 1.2 * (2.0 * a).sin()).cos() * ((9.5 - z) / 7.0).clamp(0.0, 1.0);
    interp(z, &BZ, &BR) + 0.34 * fold
}

/// Point on the blanket; deg from straight behind him, positive toward his left.
fn on_blanket(deg: f64, z: f64, out: f64) -> V3 {
    let a = (90.0 - deg).to_radians();
    let r = blanket_r(a, z) + out;
    on_seat(r * a.cos(), CY + 0.86 * r * a.sin(), z)
}

fn blanket(f: &mut Field) {
    let half = move |z: f64| {
        // half angle of the opening in front
        interp(z, &[0.0, 4.0, 7.5, 9.5, 10.6], &[1.72, 1.62, 1.2, 0.85, 0.5])
    };
    let shell = move |p: V3| {
        let (xx, yy, zz) = (p[0] - O[0], p[1] - O[1], p[2] - O[2]);
        let y = (yy - CY) / 0.86;
        let (q, a) = (xx.hypot(y), y.atan2(xx));
        let r = blanket_r(a, zz);
        let d = smax((q - r) * 0.8, (r - 2.4 - q) * 0.8, 0.5);
        let da = (modulo(a + PI / 2.0 + PI, 2.0 * PI) - PI).abs();
        let d = smax(d, (half(zz) - da) * q.max(0.5) * 0.9, 0.6);
        smax(smax(d, -0.3 - zz, 0.2), (zz - 10.9) * 0.8, 0.4)
    };
    f.add(Func(shell, on_seat(-7.0, -5.0, -0.5), on_seat(7.0, 8.0, 11.4)), 0.2);
}

/// Long flat lock of hair through pts, w its half width, drawn out to a point.
fn strand(cfg: &Cfg, f: &mut Field, pts: &[V3], w: f64, side: V3, k: f64, t: f64) {
    let (t, tip) = (cfg.pick(t, t.max(0.52)), cfg.pick(0.28, 0.5));
    let n = pts.len();
    let rows = pts
        .iter()
        .copied()
        .zip(linspace(0.0, 1.0, n))
        .zip(linspace(0.0, 1.0, n).map(|t| interp(t, &[0.0, 0.25, 0.7, 1.0], &[0.8, 1.0, 0.85, 0.3])))
        .map(|((p, u), h)| [p[0], p[1], p[2], tip.max(t * (1.0 - 0.3 * u)), tip.max(w * h), tip.max(w * h)])
        .collect::<Vec<_>>();
    f.add(Loft::new(&rows, Some(side), 5 * n).blade(cfg.pick(0.2, 0.0)), k);
}

/// Four fingers and a thumb round the palm centre c. curls: bend at each finger joint in degrees.
fn hand(f: &mut Field, wr: V3, c: V3, fwd: V3, palm: V3, s: f64, curls: &[f64], spread: f64, thumb: f64, tcurl: &[f64]) {
    let fwd = fwd.unit();
    let pn = (palm - fwd * palm.dot(fwd)).unit();
    let sd = pn.cross(fwd);
    f.add(Cone(wr, c, 1.15 * s, 1.3 * s), 0.4);
    f.add(Ellipsoid(c, v(1.95, 0.95, 1.7) * s, M3([sd, pn, fwd])), 0.35);
    let mut digit = |mut p: V3, d: V3, seg: &[f64], r: f64, cu: &[f64]| {
        let mut a = 0.0;
        for (i, (ll, b)) in seg.iter().copied().zip(cu.iter().copied()).enumerate() {
            a += b.to_radians();
            let q = p + (d * a.cos() + pn * a.sin()) * ll * s;
            f.add(Cone(p, q, r * s, r * s * 0.94), if i == 0 { 0.2 } else { 0.06 });
            p = q;
        }
    };
    for i in 0..4 {
        let u = i as f64 - 1.5;
        let ll = if [1, 2].contains(&i) { &[1.35, 1.2, 1.0] } else { &[1.15, 1.0, 0.85] };
        digit(c + sd * u * 0.98 * s + fwd * 1.1 * s, (fwd + sd * spread * u).unit(), ll, 0.66, curls);
    }
    digit(c + sd * thumb * 1.4 * s - fwd * 0.4 * s, (fwd * 0.7 + sd * thumb).unit(), &[1.4, 1.2], 0.7, tcurl);
}

/// Gaunt old face with closed eyes.
fn head(f: &mut Field, kk: &Local) {
    let c = |pts: &[V3], r: V3| loft::cord(&pts.iter().copied().map(|p| kk.p(p)).collect::<Vec<_>>(), &(r * kk.s).0);
    f.add(kk.ell(v(0.0, 0.25, 0.55), v(1.95, 2.25, 2.3), M3::ID), 0.4);
    f.add(kk.ell(v(0.0, -0.7, -1.35), v(1.3, 1.3, 1.45), M3::ID), 0.45);
    for x in [-1.0, 1.0] {
        f.add(kk.ell(v(x * 1.3, -1.3, -0.2), v(0.6, 0.6, 0.38), M3::ID), 0.2); // cheekbones over hollows
        f.sub(kk.ell(v(x * 1.55, -1.35, -1.15), v(0.5, 0.6, 0.6), M3::ID), 0.3);
        f.sub(kk.ell(v(x * 0.86, -2.1, 0.42), v(0.62, 0.45, 0.45), M3::ID), 0.15);
        f.add(kk.sphere(v(x * 0.84, -1.62, 0.4), 0.55), 0.03);
        // shut lids
        f.sub(c(&[v(x * 0.38, -2.1, 0.3), v(x * 0.84, -2.22, 0.12), v(x * 1.3, -1.95, 0.27)], v(0.1, 0.16, 0.1)), 0.05);
        f.add(c(&[v(x * 0.25, -2.25, 0.85), v(x * 0.9, -2.3, 1.12), v(x * 1.75, -1.75, 0.72)], v(0.3, 0.4, 0.28)), 0.08);
        f.add(kk.ell(v(x * 1.98, 0.25, 0.0), v(0.35, 0.55, 0.9), M3::ID), 0.1);
    }
    f.add(kk.cone(v(0.0, -2.0, 0.7), v(0.0, -2.8, -0.4), 0.28, 0.42), 0.12);
    f.add(kk.ell(v(0.0, -2.4, -0.5), v(0.62, 0.42, 0.28), M3::ID), 0.1);
}

/// A fluffed-up snow finch sitting in the snow.
fn finch(cfg: &Cfg, f: &mut Field, p: V3, yaw: f64) {
    let bb = Local { c: p, r: rot(0.0, 0.0, yaw), s: 1.12 };
    f.add(bb.ell(v(0.0, 0.0, 0.75), v(1.05, 1.35, 1.05), rot(-14.0, 0.0, 0.0)), 0.1);
    f.add(bb.sphere(v(0.0, -0.85, 1.85), 0.82), 0.2);
    f.add(bb.cone(v(0.0, -1.5, 1.85), v(0.0, -2.05, 1.72), 0.36, cfg.pick(0.26, 0.42)), 0.04);
    for x in [-1.0, 1.0] {
        f.sub(bb.sphere(v(x * 0.66, -1.32, 2.05), 0.16), 0.03);
        f.add(bb.sphere(v(x * 0.6, -1.26, 2.05), cfg.pick(0.17, 0.05)), 0.0);
        f.add(bb.ell(v(x * 0.88, 0.35, 0.95), v(0.35, 1.2, 0.68), rot(-20.0, 0.0, -x * 8.0)), 0.03); // folded wing
        for z in [0.68, 0.98] {
            f.sub(Cone(bb.p(v(x * 1.28, 0.2, z)), bb.p(v(x * 1.12, 1.4, z + 0.25)), 0.1, 0.1), 0.05);
        }
    }
    f.add(bb.cuboid(v(0.0, 1.85, 1.1), v(0.48, 1.0, cfg.pick(0.28, 0.45)), 0.2, rot(18.0, 0.0, 0.0)), 0.1);
}

fn cairn(f: &mut Field, x: f64, y: f64, sizes: &[f64], rng: &mut Rng) -> f64 {
    let mut z = 0.15;
    for (_, r) in sizes.iter().copied().enumerate() {
        let h = r * rng.uniform(0.4, 0.5);
        let c = v(x + rng.uniform(-0.18, 0.18), y + rng.uniform(-0.18, 0.18), z + h);
        let rr = rot(rng.uniform(-5.0, 5.0), rng.uniform(-5.0, 5.0), rng.uniform(0.0, 180.0));
        f.add(Ellipsoid(c, v(r, r * 0.86, h * 1.1), rr), 0.04);
        z += 1.72 * h;
    }
    let r = sizes[sizes.len() - 1];
    f.add(Ellipsoid(v(x, y, z + 0.1), v(r * 1.05, r, 0.55), M3::ID), 0.2);
    z
}

/// Lumpy caps of snow: (centre, radii).
fn snow(f: &mut Field, n3: &Arc<Noise3>, items: &[[V3; 2]]) {
    for &[c, r] in items.iter() {
        f.add(Displace(Ellipsoid(c, r, M3::ID), grain([(0.13, n3)]), 0.14), 0.35);
    }
}

fn ground(f: &mut Field, r_top: f64, seed: u64) {
    let (n1, n2) = (Noise2::new(3.8, seed), Noise2::new(1.2, seed + 1));
    let fn_ = move |p: V3| {
        let h = 0.55 + 0.3 * n1.at(p[0], p[1]) + 0.07 * n2.at(p[0], p[1]);
        let e = (p[0].abs() - 7.2).max((p[1] - 0.9).abs() - 6.2); // drifted up against the step
        let h = h + 0.8 * (-e.max(0.0) / 0.9).exp() * (0.7 + 0.5 * n1.at(p[1], p[0]));
        (p[2] - (h * ((r_top - 0.2 - p[0].hypot(p[1])) / 1.1).clamp(0.0, 1.0) - 0.12)) * 0.75
    };
    f.add(Func(fn_, v(-r_top, -r_top, -0.6), v(r_top, r_top, 2.4)), 0.0);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1781;
    let mut rng = Rng::new(seed);
    let (r_b, hh, r_top) = base_dims(25.0);
    let mut f = Field::new(v(-r_b, -r_b, -0.6), v(r_b, r_b, 24.5), cfg.vox(0.09));
    let (n3, nr) = (Arc::new(Noise3::new(1.3, seed)), Arc::new(Noise3::new(2.2, seed + 1)));
    // body
    f.add(Ellipsoid(on_seat(0.0, 1.4, 1.6), v(3.0, 2.4, 1.9), M3::ID), 0.2);
    f.add(
        Loft::new(
            &[
                row(on_seat(0.0, 1.4, 1.2), 2.8, 2.2, 2.0),
                row(on_seat(0.0, 1.4, 3.6), 2.2, 1.45, 1.8),
                row(on_seat(0.0, 1.1, 6.2), 2.95, 2.0, 2.1),
                row(on_seat(0.0, 0.9, 8.4), 3.3, 1.9, 2.1),
                row(on_seat(0.0, 0.8, 9.7), 2.7, 1.4, 1.7),
                row(on_seat(0.0, 0.6, 10.6), 1.4, 1.2, 1.3),
            ],
            Some(v(0.0, -1.0, 0.0)),
            22,
        ),
        0.3,
    );
    let sf = |x: f64, z: f64| f.surface_point(on_seat(0.35 * x, 1.2, z), v(0.65 * x, -1.9, 0.0).unit(), 6.0);
    let mut lines = Vec::new();
    for z in [8.2, 7.2, 6.2, 5.2] {
        for s in [-1.0, 1.0] {
            lines.push([0.5, 1.4, 2.3, 3.1].into_iter().map(|x| sf(s * x, z - 0.12 * x * x)).collect::<Vec<_>>());
        }
    }
    for ps in lines {
        if let Some(ps) = ps.into_iter().collect::<Option<Vec<V3>>>() {
            f.add(loft::cord(&ps, &[0.26, 0.32, 0.32, 0.26]), 0.15);
        }
    }
    for s in [-1.0, 1.0] {
        // collarbones
        f.add(
            loft::cord(
                &[on_seat(s * 0.4, -0.7, 9.5), on_seat(s * 1.6, -0.6, 9.75), on_seat(s * 3.0, 0.2, 9.8)],
                &[0.36, 0.34, 0.4],
            ),
            0.15,
        );
    }
    f.add(Cone(on_seat(0.0, 0.6, 10.0), on_seat(0.0, -0.1, 12.4), 1.2, 1.15), 0.3);
    // crossed legs: the left shin lies over the right
    for (s, an, toe) in
        [(-1.0, on_seat(2.5, -3.9, 1.0), v(1.0, -0.35, -0.1)), (1.0, on_seat(-2.2, -3.1, 2.25), v(-1.0, -0.4, -0.15))]
    {
        let (hip, kn) = (on_seat(s * 1.7, 1.2, 1.7), on_seat(s * 6.1, -1.7, 1.65));
        f.add(Cone(hip, kn, 1.75, 1.15), 0.4);
        f.add(Sphere(kn, 1.32), 0.25);
        f.add(Ellipsoid(kn + v(s * 0.5, -0.5, 0.45), v(0.75, 0.75, 0.75), M3::ID), 0.2); // bony kneecap
        f.add(Cone(kn, an, 1.12, 0.78), 0.2);
        // shin bone
        f.add(
            loft::cord(
                &[kn + v(0.0, -0.75, 0.45), (kn + an) / 2.0 + v(0.0, -0.6, 0.62), an + v(0.0, -0.35, 0.4)],
                &[0.4, 0.42, 0.36],
            ),
            0.2,
        );
        let (t, q) = (toe.unit(), an + toe.unit() * 1.1);
        let ff =
            Local { c: q, r: M3([t.cross(v(0.0, 0.0, 1.0)).unit(), -t, t.cross(v(0.0, 0.0, 1.0)).unit().cross(-t)]), s: 1.0 };
        f.add(ff.ell(v(0.0, 0.0, 0.0), v(0.85, 1.8, 0.7), M3::ID), 0.25);
        for i in 0..5 {
            let x = (i as f64 - 2.0) * 0.42;
            f.add(ff.cone(v(x, -1.35, 0.0), v(x * 1.08, -2.15 + 0.12 * i as f64, 0.03), 0.34, 0.33), 0.06);
        }
    }
    // loincloth
    f.add(Ellipsoid(on_seat(0.0, -0.3, 1.5), v(2.3, 2.2, 1.5), M3::ID), 0.2);
    for x in [-1.1, -0.35, 0.4, 1.15] {
        f.sub(
            loft::cord(&[on_seat(x * 0.8, -1.5, 2.6), on_seat(x, -2.3, 1.6), on_seat(x * 1.2, -2.5, 0.7)], &[0.1, 0.18, 0.12]),
            0.15,
        );
    }
    blanket(&mut f);
    // arms, thin, with the backs of the hands on the knees
    for s in [-1.0, 1.0] {
        let (sh, el, wr) = (on_seat(s * 3.3, 0.6, 9.0), on_seat(s * 5.5, 0.9, 4.9), on_seat(s * 5.7, -2.3, 4.1));
        f.add(Sphere(sh, 1.35), 0.4);
        f.add(Cone(sh, el, 1.15, 0.9), 0.3);
        f.add(Sphere(el, 1.05), 0.2);
        f.add(Cone(el, (el + wr) / 2.0, 0.95, 0.95), 0.15);
        f.add(Cone((el + wr) / 2.0, wr, 0.95, 0.68), 0.15);
        f.add(Sphere(wr + v(s * 0.45, 0.3, 0.2), 0.42), 0.2);
        let c = on_seat(s * 5.95, -4.0, 3.85);
        hand(&mut f, wr, c, v(s * 0.12, -1.0, 0.03), v(0.0, 0.05, 1.0), 0.7, &[12.0, 28.0, 25.0], 0.06, s, &[28.0, 25.0]);
        f.add(Cone(c - v(0.0, 0.0, 0.5), on_seat(s * 6.1, -2.3, 2.3), 0.85, 0.9), 0.25);
        // rests on the knee
    }
    // head, hair, beard
    let kk = Local { c: on_seat(0.0, -0.5, 13.6), r: rot(7.0, 0.0, 0.0), s: 1.02 };
    head(&mut f, &kk);
    f.add(kk.ell(v(0.0, 0.45, 0.95), v(2.2, 2.35, 2.2), M3::ID), 0.1);
    f.sub(kk.ell(v(0.0, -2.95, 0.7), v(1.55, 1.5, 1.15), M3::ID), 0.2); // the forehead stays clear
    head(&mut f, &kk);
    for (row, [w, zend]) in [[0.95, 2.2], [0.85, 4.6]].into_iter().enumerate() {
        let n = [13, 12][row];
        for (_, deg) in
            (if row == 0 { linspace(-104.0, 104.0, n).collect::<Vec<_>>() } else { linspace(-95.0, 95.0, n).collect::<Vec<_>>() })
                .iter()
                .copied()
                .enumerate()
        {
            let (j, ze) =
                (rng.uniforms(-4.0, 4.0, 5), zend + rng.uniform(-0.7, 0.9) + (if deg.abs() > 80.0 { 2.6 } else { 0.0 }));
            let a = deg.to_radians();
            let mut pts = vec![
                kk.p(v(1.75 * a.sin(), 0.45 + 1.9 * a.cos(), 2.0 - 0.3 * row as f64)),
                kk.p(v(2.3 * a.sin(), 0.45 + 2.45 * a.cos(), 0.6)),
                kk.p(v(2.35 * a.sin(), 0.5 + 2.6 * a.cos(), -1.6)),
            ];
            for (q, z) in j.iter().copied().zip(linspace(10.0, ze, 5)) {
                pts.push(on_blanket(deg * 0.93 + q * (10.5 - z) / 8.0, z, 0.12 + 0.12 * row as f64));
            }
            strand(cfg, &mut f, &pts, w, v(a.cos(), -a.sin(), 0.0).unit(), 0.09, 0.42);
        }
    }
    for (row, n) in [8, 7, 5].into_iter().enumerate() {
        // beard to the lap, spread over the shins
        for u in linspace(-1.0, 1.0, n) {
            let j = rng.uniforms(-0.2, 0.2, 4);
            let top = kk.p(v(
                1.55 * u,
                -1.0 - 0.95 * (1.0 - u * u) - 0.1 * row as f64,
                -1.35 - 0.35 * row as f64 * (1.0 - u * u) + 0.5 * u * u,
            ));
            let y = 0.35 * (1.0 - u * u) + 0.24 * row as f64;
            let mut pts = vec![
                top,
                on_seat(1.8 * u, -1.9 - y, 9.9),
                on_seat(1.95 * u + j[0], -2.0 - y, 7.8),
                on_seat(2.0 * u + j[1], -2.35 - y, 5.8),
                on_seat(2.1 * u + j[2], -3.2 - y, 4.3 - 0.1 * row as f64),
            ];
            if row < 2 {
                pts.push(on_seat(2.5 * u + j[3], -4.7 - y - 0.4 * rng.unit(), 3.1 - 0.5 * u * u));
            }
            strand(cfg, &mut f, &pts, 0.62, v(1.0, 0.0, 0.0), 0.09, 0.42);
        }
    }
    f.add(Ellipsoid(on_seat(0.0, -1.5, 7.2), v(1.9, 1.4, 3.6), M3::ID), 0.1); // core of the beard
    f.add(Ellipsoid(on_seat(0.0, -2.9, 3.7), v(1.9, 1.6, 1.2), M3::ID), 0.2);
    for x in [-1.0, 1.0] {
        // moustache
        strand(
            cfg,
            &mut f,
            &[v(x * 0.15, -2.4, -0.85), v(x * 0.9, -2.35, -1.2), v(x * 1.5, -2.15, -2.2), v(x * 1.6, -2.2, -3.4)]
                .into_iter()
                .map(|p| kk.p(p))
                .collect::<Vec<_>>(),
            0.42,
            kk.r * v(0.5 * x, 0.0, 0.85),
            0.08,
            0.42,
        );
    }
    // snow on him, and the finch
    let (top, top_z) = (kk.p(v(0.0, 0.3, 3.1)), kk.p(v(0.0, 0.3, 3.2))[2]);
    snow(
        &mut f,
        &n3,
        &[
            [kk.p(v(0.0, 0.4, 2.7)), v(2.45, 2.5, 1.0)],
            [kk.p(v(-0.5, 0.7, 3.5)), v(1.8, 1.8, 0.95)],
            [kk.p(v(1.5, 0.0, 2.55)), v(1.2, 1.4, 0.75)],
            [kk.p(v(-1.6, -0.4, 2.45)), v(1.0, 1.3, 0.75)],
        ],
    );
    for s in [-1.0, 1.0] {
        snow(
            &mut f,
            &n3,
            &[
                [on_seat(s * 3.7, 1.0, 10.25), v(1.55, 1.9, 0.95)],
                [on_seat(s * 3.0, 1.9, 10.55), v(1.3, 1.5, 0.9)],
                [on_seat(s * 5.6, -0.6, 2.9), v(1.3, 1.1, 0.65)],
                [on_seat(s * 5.75, -0.8, 5.35), v(0.85, 1.35, 0.5)],
            ],
        );
    }
    snow(&mut f, &n3, &[[on_seat(5.95, -4.1, 4.75), v(0.95, 1.05, 0.65)]]);
    finch(cfg, &mut f, top + v(0.0, -0.1, 1.15), 32.0);
    // the step: a worn slab on a rubble footing
    let mut g = f.like();
    ground(&mut g, r_top, seed);
    let sss = Local { c: v(0.0, 0.9, 1.7), r: M3::ID, s: 1.0 };
    let worn = |p: V3| 0.1 * nr.at(p) + 0.22 * (-(p[0] / 3.2).powi(2) - ((p[1] + 5.3) / 1.6).powi(2)).exp();
    g.add(Displace(sss.cuboid(v(0.0, 0.0, 0.0), v(7.5, 6.5, 0.95), 0.3, M3::ID), worn, 0.35), 0.05);
    g.add(Displace(sss.cuboid(v(0.0, 0.0, -1.1), v(7.0, 6.0, 0.9), 0.2, M3::ID), worn, 0.35), 0.03);
    for x in [-3.9, 0.4, 3.3] {
        g.sub(Cone(v(x, -5.4, 0.2), v(x, -5.4, 0.75), 0.2, 0.2), 0.05);
    }
    g.sub(
        loft::cord(&[v(4.0, -5.9, 2.8), v(4.4, -4.6, 2.75), v(5.6, -3.7, 2.72), v(7.8, -3.2, 2.7)], &[0.24, 0.2, 0.18, 0.2]),
        0.08,
    );
    snow(
        &mut g,
        &n3,
        &[
            [-6.0, 5.6, 2.6, 2.0, 2.2, 0.8],
            [5.9, 5.8, 2.6, 2.1, 1.9, 0.75],
            [0.0, 7.0, 2.6, 4.2, 1.0, 0.6],
            [-6.9, 1.5, 2.6, 0.9, 2.6, 0.55],
            [6.9, 2.0, 2.6, 0.9, 2.6, 0.55],
            [-6.6, -4.9, 2.55, 1.2, 0.9, 0.4],
        ]
        .into_iter()
        .map(|[x, y, z, a, b, c]| [v(x, y, z), v(a, b, c)])
        .collect::<Vec<_>>(),
    );
    // cairns, prayer slab, bowl
    cairn(&mut g, -9.1, 0.3, &[1.75, 1.5, 1.3, 1.05, 0.8], &mut rng);
    cairn(&mut g, 8.9, 4.4, &[1.6, 1.3, 1.0], &mut rng);
    let tt = Local { c: v(-3.4, -7.4, 1.5), r: rot(0.0, 0.0, 14.0) * rot(-28.0, 0.0, 0.0), s: 1.0 };
    g.add(Displace(tt.cuboid(v(0.0, 0.0, 0.0), v(2.6, 0.6, 1.55), 0.4, M3::ID), grain([(0.12, &nr)]), 0.13), 0.1);
    let (w, mut n) = (cfg.pick(0.17, 0.24), 0); // carved signs in two rows
    for z in [0.55, -0.5] {
        for x in [-1.7, -0.6, 0.5, 1.6] {
            let q = v(x, -0.66, z);
            let ss = SIGNS[n];
            n += 1;
            for [a, b] in ss.iter() {
                g.sub(Cone(tt.p(q + v(a[0], 0.0, a[1])), tt.p(q + v(b[0], 0.0, b[1])), w, w), 0.03);
            }
        }
    }
    snow(&mut g, &n3, &[[tt.p(v(0.4, 0.2, 1.6)), v(1.9, 0.75, 0.45)]]);
    let b = v(3.7, -8.1, 0.55);
    g.add(Ellipsoid(b + v(0.0, 0.0, 1.15), v(1.9, 1.9, 1.35), M3::ID), 0.1);
    g.sub(Ellipsoid(b + v(0.0, 0.0, 3.2), v(2.6, 2.6, 1.6), M3::ID), 0.1);
    g.add(Ring(b + v(0.0, 0.0, 1.6), UP, 1.72, cfg.pick(0.32, 0.5)), 0.08);
    snow(&mut g, &n3, &[[b + v(0.0, 0.0, 1.65), v(1.5, 1.5, 0.85)]]);
    // prayer beads slipped off the right knee onto the step and over its edge
    let ps = vec![
        v(-5.9, -3.3, 6.25),
        v(-7.1, -3.4, 5.6),
        v(-7.35, -3.6, 4.0),
        v(-7.0, -4.2, 3.0),
        v(-6.0, -4.9, 2.95),
        v(-5.0, -5.2, 2.95),
        v(-4.2, -4.7, 2.95),
    ];
    let path = Loft::new(&ps.iter().copied().map(|p| row(p, 1.0, 1.0, 1.0)).collect::<Vec<_>>(), None, 60);
    let c = path.c;
    g.add(Tube::new(&c, &vec![cfg.pick(0.34, 0.5); c.len()], false), 0.03);
    let ll = arclen(&c);
    for t in arange(0.2, ll[ll.len() - 1], cfg.pick(1.05, 1.3)) {
        g.add(
            Sphere(V3([0, 1, 2].map(|i| interp(t, &ll, &c.iter().map(|p| p[i]).collect::<Vec<_>>()))), cfg.pick(0.55, 0.66)),
            0.02,
        );
    }
    g.add(Cone(c[c.len() - 1], c[c.len() - 1] + v(0.9, 0.5, 0.05), 0.5, 0.62), 0.05); // tassel
    f.merge(&g);
    // keep to the base
    f.map(|_, d| d - cfg.pick(0.02, 0.08));
    f.floor(-0.55);
    f.map(|p, d| {
        d.max(if p[2] < 0.4 {
            (p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.15)
        } else {
            (p[0].powi(2) + p[1].powi(2)).sqrt() - (r_b - 0.15)
        })
    });
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    let m = bevel_base(25.0, cfg).union(&f.to_solid()?.translate(0.0, 0.0, hh));
    figure(largest(m).simplify(cfg.vox(0.004)), &[("top", top_z)])
}

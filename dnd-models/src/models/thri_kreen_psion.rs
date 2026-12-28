//! Thri-kreen Psion (#1082), Medium, 25 mm base: a four-armed mantis-folk mystic of the deep desert, holding a storm of
//! thought in a crystal.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
use crate::bases::bevel_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::basis;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::arthro;
use crate::kits::arthro::Shell;
use crate::kits::common;
use crate::kits::courtly::Sheet;
use crate::kits::monster::undead::skull_ops;
use crate::kits::monster::undead::strap_ops;
use crate::kits::parts::HardUnion;
use crate::kits::undead::spline;
use crate::noise::Noise2;
use crate::sdf::Cone;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// top of the sandstone ledge above the base
const LEDGE: f64 = 2.6;

/// Six-sided crystal along ax through c: half length hl of the prism, radius r, tip pyramids of length tip.
fn crystal(c: V3, ax: V3, r: f64, hl: f64, tip: f64, spin: f64) -> impl Prim + 'static {
    let m = basis(ax, v(0.3, -1.0, 0.1));
    let t = [tip, tip];
    let e = m.extent(v(r * 1.2, r * 1.2, hl + tip));
    let d = move |p: V3| {
        let V3([x, y, z]) = m.inv(p - c);
        let side = (0..6)
            .map(|i| {
                let a = spin + i as f64 * PI / 3.0;
                x * a.cos() + y * a.sin()
            })
            .fold(f64::NEG_INFINITY, f64::max);
        let mut out = side - r;
        for (sg, t) in [(-1.0, t[0]), (1.0, t[1])] {
            let n = r.hypot(t);
            out = out.max((side * t + (sg * z - hl) * r - r * t) / n);
        }
        out
    };
    Func(d, c - e, c + e)
}

/// Body of n overlapping rings along a spline: each ring flares to its rear edge and steps in under the next.
fn plates(pts: &[V3], radii: &[f64], n: usize, lip: f64) -> Tube {
    let per = 9;
    let q = spline(pts, 40);
    let u: Vec<f64> = linspace(0.0, 1.0, q.len()).collect();
    let cols: [Vec<f64>; 3] = std::array::from_fn(|i| q.iter().map(|p| p[i]).collect());
    let ts: Vec<f64> = linspace(0.0, 1.0, n * per + 1).collect();
    let p: Vec<V3> = ts.iter().map(|&t| V3(std::array::from_fn(|i| interp(t, &u, &cols[i])))).collect();
    let knots: Vec<f64> = linspace(0.0, 1.0, radii.len()).collect();
    let rs: Vec<f64> = ts
        .iter()
        .enumerate()
        .map(|(i, &t)| {
            let saw = (i % per) as f64 / (per as f64 - 1.0);
            interp(t, &knots, radii) * (1.0 - lip + lip * saw.powf(0.7))
        })
        .collect();
    Tube::new(&p, &rs, false)
}

/// Chitin limb: one podomere per segment, a joint ball narrower than the rims between them.
fn limb(cfg: &Cfg, f: &mut Field, pts: &[V3], prof: &[[f64; 4]], up: V3, k0: f64) {
    let shell = Shell { flat: 0.9, keels: cfg.choose(4, 0), amp: 0.1, ..Shell::default() };
    let segment = |i: usize| arthro::plated(cfg, pts[i], pts[i + 1], prof[i], up, 0.8, 1.1, shell);
    f.add(segment(0), k0);
    f.add(Sphere(pts[0], prof[0][0] * 1.02), k0);
    let mut rest: Vec<Box<dyn Prim>> = Vec::new();
    for i in 1..pts.len() - 1 {
        rest.push(Box::new(segment(i)));
    }
    for i in 1..pts.len() - 1 {
        rest.push(Box::new(Sphere(pts[i], (0.88 * prof[i - 1][2].min(prof[i][0])).max(0.5))));
    }
    f.add(HardUnion(rest), 0.06);
}

/// Antenna of short segments (flagellomeres): each a little barrel waisted at both ends, one hard union.
fn bead_chain(cfg: &Cfg, pts: &[V3], radii: &[f64]) -> HardUnion {
    let mut segs: Vec<Box<dyn Prim>> = Vec::new();
    for i in 0..pts.len() - 1 {
        let r = cfg.r_haft(radii[i]);
        let prof = [r * 0.92, r * 1.05, r, 0.55];
        segs.push(Box::new(arthro::plated(cfg, pts[i], pts[i + 1], prof, UP, 0.8, 1.04, Shell::default())));
    }
    for i in 1..pts.len() - 1 {
        segs.push(Box::new(Sphere(pts[i], cfg.r_haft(0.8 * radii[i - 1].min(radii[i])).max(cfg.pick(0.0, 0.55)))));
    }
    HardUnion(segs)
}

#[allow(clippy::too_many_arguments)]
fn spines(cfg: &Cfg, f: &mut Field, a: V3, b: V3, out: V3, r: f64, ts: &[f64], ln: f64) {
    let ax = (b - a).unit();
    for &t in ts {
        let p = a + (b - a) * t + out * r * 0.7;
        f.add(Cone(p, p + (out + ax * 0.55).unit() * (ln + 0.3 * r), cfg.pick(0.46, 0.66), cfg.pick(0.24, 0.56)), 0.06);
    }
}

/// Three long two-jointed fingers and a thumb; w the wrist, fw toward the fingers, pn out of the palm.
#[allow(clippy::too_many_arguments)]
fn open_hand(cfg: &Cfg, f: &mut Field, w: V3, fw: V3, pn: V3, curl: f64, s: f64, spread: f64) {
    let fw = fw.unit();
    let pn = (pn - fw * pn.dot(fw)).unit();
    let sd = fw.cross(pn);
    let c = w + fw * 0.85 * s;
    f.add(Ellipsoid(c, v(0.95, 0.62, 1.15) * s, basis(fw, pn)), 0.2);
    let mut dirs: Vec<(f64, V3)> = [-1.0, 0.0, 1.0].into_iter().map(|j| (j * 0.6, fw * 1.0 + sd * j * spread)).collect();
    dirs.push((-0.75, -sd * 1.0 + fw * 0.35));
    for (i, &(o, d)) in dirs.iter().enumerate() {
        let d = d.unit();
        let a = c + sd * o * s + fw * if i < 3 { 0.75 } else { 0.0 } * s;
        let ln = if i < 3 { 1.25 } else { 0.95 } * s;
        let b = a + (d + pn * curl * 0.5).unit() * ln;
        let e = b + (d + pn * curl * 2.2).unit() * ln;
        f.add(Tube::new(&[a, b], &[0.48 * s, cfg.pick(0.42, 0.52)], false), 0.1);
        f.add(
            Tube::new(&[b, b + (e - b) * 0.35, e], &[cfg.pick(0.46, 0.54), cfg.pick(0.4, 0.58), cfg.pick(0.24, 0.56)], false),
            0.03,
        );
    }
}

/// Hand closed on a shaft of radius r through c along ax; w is the wrist.
fn grip_hand(cfg: &Cfg, f: &mut Field, c: V3, ax: V3, w: V3, r: f64) {
    let ax = ax.unit();
    let o = w - c;
    let o = (o - ax * o.dot(ax)).unit();
    let t = ax.cross(o);
    f.add(Tube::new(&[w, c + o * (r + 0.55)], &[0.72, 0.85], false), 0.2);
    f.add(Ellipsoid(c + o * (r + 0.4), v(0.75, 0.6, 1.35), basis(ax, o)), 0.15);
    let rr = r + cfg.pick(0.36, 0.42);
    let radii = if !cfg.fdm { [0.44, 0.44, 0.52, 0.44, 0.46, 0.26] } else { [0.55; 6] };
    for j in [-1.0, 0.0, 1.0] {
        let q: Vec<V3> = linspace(20.0, 235.0, 14)
            .map(|a: f64| {
                let a = a.to_radians();
                c + ax * (j * 0.9 - 0.35 * (a - 0.3) / 4.0) + (o * a.cos() + t * a.sin()) * rr
            })
            .collect();
        let rs: Vec<f64> = linspace(0.0, 1.0, 14).map(|a| interp(a, &[0.0, 0.25, 0.4, 0.5, 0.62, 1.0], &radii)).collect();
        f.add(Tube::new(&q, &rs, false), 0.03);
    }
    let q: Vec<V3> = linspace(10.0, 130.0, 8)
        .map(|a: f64| {
            let a = a.to_radians();
            c + ax * 1.5 + (o * a.cos() - t * a.sin()) * (rr + 0.1) + ax * 0.2
        })
        .collect();
    f.add(Tube::new(&q, &linspace(0.52, cfg.pick(0.36, 0.56), 8).collect::<Vec<_>>(), false), 0.04);
}

/// Mantis head, its local frame at C facing -y.
fn head(cfg: &Cfg, f: &mut Field, cc: V3, rh: M3) {
    let p = |x: f64, y: f64, z: f64| cc + rh * v(x, y, z);
    f.add(Ellipsoid(p(0.0, 0.1, 0.75), v(2.0, 1.5, 1.35), rh), 0.3);
    f.add(Cone(p(0.0, -0.25, 0.5), p(0.0, -1.15, -2.3), 1.6, 0.8), 0.35);
    f.add(Ellipsoid(p(0.0, -1.2, -0.7), v(0.8, 0.75, 1.15), rh * rot(-18.0, 0.0, 0.0)), 0.12); // frons shield
    f.add(Ellipsoid(p(0.0, -1.6, -2.15), v(0.72, 0.5, 0.42), rh), 0.06); // labrum
    for sx in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &[p(sx * 0.35, -1.3, 0.6), p(sx * 1.05, -1.25, -0.4), p(sx * 0.95, -1.45, -1.5)],
                &[cfg.pick(0.34, 0.56), cfg.pick(0.3, 0.56), cfg.pick(0.26, 0.56)],
                false,
            ),
            0.1,
        ); // facial ridge
        let (c, re) = (p(sx * 2.05, -0.35, 1.0), rh * rot(12.0, sx * 24.0, 0.0));
        let rad = v(1.28, 1.42, 1.85);
        f.add(Ellipsoid(c - re * v(sx * 0.6, -0.25, 0.0), rad.zip(v(0.85, 0.97, 0.97), |a, b| a * b), re), 0.25); // orbit rim
        let n = 150;
        let tree: Vec<V3> = (0..n)
            .map(|i| {
                let i = i as f64 + 0.5;
                let (z, a) = (1.0 - 2.0 * i / n as f64, i * PI * (3.0 - 5.0_f64.sqrt()));
                v((1.0 - z * z).sqrt() * a.cos(), (1.0 - z * z).sqrt() * a.sin(), z)
            })
            .collect();
        let ell = Ellipsoid(c, rad, re);
        let (lo, hi) = ell.bbox();
        let fdm = cfg.fdm;
        let eye = move |x: V3| {
            let d = ell.at(x);
            if fdm {
                return d;
            }
            let q = re.inv(x - c).zip(rad, |a, b| a / b);
            let q = q / (q.len() + 1e-9);
            let dd = common::nearest(&tree, q).1;
            d + 0.13 * (dd / 0.17).clamp(0.0, 1.3).powi(2)
        };
        f.add(Func(eye, lo, hi), 0.03);
        // mandible, open, with a tooth; palp beside it
        let q = spline(
            &[p(sx * 0.75, -1.05, -2.0), p(sx * 1.15, -1.75, -2.5), p(sx * 1.1, -2.35, -3.0), p(sx * 0.55, -2.8, -3.25)],
            5,
        );
        f.add(Tube::new(&q, &linspace(0.72, cfg.pick(0.28, 0.56), q.len()).collect::<Vec<_>>(), false), 0.1);
        let q = spline(&[p(sx * 0.6, -0.5, -2.2), p(sx * 0.8, -0.75, -3.0), p(sx * 0.75, -1.3, -3.6)], 3);
        f.add(Tube::new(&q, &linspace(0.45, cfg.pick(0.32, 0.56), q.len()).collect::<Vec<_>>(), false), 0.1);
        // antenna
        let q = spline(
            &[
                p(sx * 0.62, -1.0, 1.6),
                p(sx * 1.1, -1.5, 3.2),
                p(sx * 1.9, -0.4, 4.9),
                p(sx * 2.7, 2.0, 5.5),
                p(sx * 3.3, 4.6, 4.7),
            ],
            4,
        );
        f.add(Sphere(q[0], 0.62), 0.1);
        f.add(Sphere(q[q.len() - 1], cfg.pick(0.46, 0.53)), 0.0);
        f.add(bead_chain(cfg, &q, &linspace(0.5, cfg.pick(0.45, 0.52), q.len() - 1).collect::<Vec<_>>()), 0.05);
        f.add(Sphere(p(sx * 0.42, -0.85, 1.95), cfg.pick(0.3, 0.45)), 0.03); // ocelli
    }
    f.add(Ring(p(0.0, -1.42, 0.95), (rh * v(0.0, -1.0, 0.35).unit()).unit(), 0.72, cfg.pick(0.24, 0.32)), 0.04);
    f.add(crystal(p(0.0, -1.6, 0.95), rh * v(0.0, 0.35, 1.0).unit(), 0.52, 0.25, 0.65, 0.0), 0.0);
}

/// Double-bladed polearm; the lower blade is driven into the sand.
fn gythka(cfg: &Cfg, f: &mut Field, foot: V3, top: V3) {
    let ax = (top - foot).unit();
    let l = (top - foot).len();
    let r = cfg.pick(0.52, 0.62);
    f.add(Cone(foot, top, r, r), 0.0);
    for z in common::arange(4.0, l - 3.5, 0.75) {
        if !cfg.fdm && (z < 11.0 || z > 23.0) {
            f.add(Ring(foot + ax * z, (ax + v(0.25, 0.0, 0.0)).unit(), r, 0.14), 0.04); // cord wrap
        }
    }
    let m = basis(ax, v(0.0, -1.0, 0.0)); // columns: across the blade, blade normal, axis
    for (sg, at, ln) in [(1.0, l - 1.6, 6.6), (-1.0, 3.2, 5.0)] {
        let c = foot + ax * at;
        let cfg_ = *cfg;
        let blade = move |p: V3| {
            let V3([x, y, z]) = m.inv(p - c);
            let z = z * sg;
            let t = (z / ln).clamp(0.0, 1.0);
            let cx = 1.35 * t * t - 0.25 * (PI * t).sin(); // swept to one side
            let w = 1.4 * 1.0_f64.min(0.62 + 1.3 * t) * ((1.0 - t) / 0.55).clamp(0.0, 1.0).sqrt() + 0.05;
            let u = (x - cx).abs() - w;
            let w = w.max(0.5);
            let th = cfg_.pick(0.46, 0.7) * (1.15 - cfg_.pick(0.62, 0.4) * (x - cx).abs() / w).clamp(0.3, 1.0);
            (u * 0.8).max((y.abs() - th) * 0.9).max((-z).max(z - ln))
        };
        let e = 3.2 + ln;
        let lo = c - v(3.2, 3.2, 0.0) - UP * if sg > 0.0 { 0.3 } else { e - 3.0 };
        let hi = c + v(3.2, 3.2, 0.0) + UP * if sg > 0.0 { e - 2.0 } else { 0.3 };
        f.add(Func(blade, lo, hi), 0.06);
        for o in [-0.1, 0.65] {
            f.add(Ring(c + ax * sg * -o, ax, r + 0.05, cfg.pick(0.34, 0.4)), 0.05);
        }
    }
    f.add(Sphere(foot + ax * (l - 1.7), 0.85), 0.1);
    let c = foot + ax * (l - 2.6); // tassels and shards tied below the upper blade
    for (a, ln) in [(0.3_f64, 3.0), (2.4, 2.4)] {
        let o = v(a.cos(), a.sin(), 0.0);
        let q = [c + o * 0.5, c + o * 0.95 - UP * ln * 0.45, c + o * 0.8 - UP * ln];
        f.add(Tube::new(&q, &if !cfg.fdm { [0.36, 0.42, 0.55] } else { [0.5, 0.52, 0.6] }, false), 0.08);
        f.add(crystal(q[2] - UP * 0.35, UP, 0.52, 0.3, 0.7, 0.0), 0.0);
    }
}

/// Psionic force over the palm: a crystal carried by two counter-wound ribbons with shards on them.
fn helix(cfg: &Cfg, f: &mut Field, c: V3, h: f64) {
    f.add(crystal(c + UP * 3.7, v(0.12, 0.05, 1.0), 1.12, 1.2, 1.9, 0.3), 0.0);
    f.add(Tube::new(&[c - UP * 0.3, c + UP * 1.4], &[0.72, 0.62], false), 0.2);
    for j in 0..2 {
        let t: Vec<f64> = linspace(0.0, 1.0, 34).collect();
        let q: Vec<V3> = t
            .iter()
            .map(|&s| {
                let x = j as f64 * PI + 2.0 * PI * 0.95 * s;
                let r = 0.5 + 1.85 * (PI * s).sin().max(0.0).powf(0.75);
                c + v(r * x.cos(), r * x.sin(), h * s)
            })
            .collect();
        let rs: Vec<f64> = t.iter().map(|&w| interp(w, &[0.0, 0.5, 1.0], &[0.55, 0.52, cfg.pick(0.42, 0.52)])).collect();
        f.add(Tube::new(&q, &rs, false), 0.12);
        for i in [12, 22] {
            let o = (q[i] - c).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
            f.add(crystal(q[i] + o * 0.3, (o * 0.4 + UP).unit(), 0.62, 0.3, 0.95, 0.0), 0.0);
            let r = cfg.pick(0.42, 0.55);
            f.add(Cone(q[i], v(c[0], c[1], q[i][2]) + o * 0.5, r, r), 0.1); // bridge to the crystal
        }
    }
}

/// Wind ripples running across the base, fading out near the ledge.
fn sand(cfg: &Cfg, h: f64, rw: f64, seed: u64) -> impl Prim + 'static {
    let (n1, n2) = (Noise2::new(6.0, seed), Noise2::new(0.7, seed + 1));
    let cfg = *cfg;
    let f = move |p: V3| {
        let w = n1.at(p[0], p[1]);
        let ph = (p[1] * 0.92 + p[0] * 0.38 + 1.5 * w) / 1.75;
        let t = ph - ph.floor();
        let rip = if t < 0.68 { t / 0.68 } else { (1.0 - t) / 0.32 };
        let top = h + 0.1 + 0.42 * rip * rip * (3.0 - 2.0 * rip) + 0.22 * w + cfg.pick(0.03, 0.0) * n2.at(p[0], p[1]);
        ((p[2] - top) * 0.75).max((p[0] * p[0] + p[1] * p[1]).sqrt() - rw)
    };
    Func(f, v(-rw, -rw, h - 0.7), v(rw, rw, h + 1.2))
}

/// Layered sandstone: strata set back unevenly, a few joints down the face.
fn ledge(h: f64, c: V3, seed: u64) -> impl Prim + 'static {
    let n1 = Noise2::new(1.9, seed + 7);
    let f = move |p: V3| {
        let (x, y) = (p[0] - c[0], p[1] - c[1]);
        let a = y.atan2(x);
        let z = p[2] - h;
        let lay = (z.clamp(0.0, LEDGE - 0.01) / 0.65).floor();
        let r = ((x / 1.0).powi(2) + (y / 1.18).powi(2)).sqrt();
        let rr = 3.75 - 0.26 * lay + 0.2 * (lay * 2.4).sin() + 0.3 * (3.0 * a + lay * 0.7).sin() + 0.22 * (5.0 * a + 1.3).sin();
        let fr = z / 0.65 - (z / 0.65).floor();
        let rr = rr - 0.16 * (1.0 - fr.min(1.0 - fr) / 0.2).clamp(0.0, 1.0);
        ((r - rr) * 0.7).max(z - LEDGE - 0.1 * n1.at(p[0], p[1]))
    };
    Func(f, v(c[0] - 4.8, c[1] - 5.4, h - 0.7), v(c[0] + 4.8, c[1] + 5.4, h + LEDGE + 0.3))
}

#[allow(clippy::too_many_arguments)]
fn leg(cfg: &Cfg, f: &mut Field, sx: f64, hip: V3, knee: V3, hock: V3, foot: V3, g: f64) {
    let prof = [[1.45, 1.6, 1.0, 0.35], [1.0, 1.08, 0.78, 0.35], [0.76, 0.74, 0.7, 0.4]];
    limb(cfg, f, &[hip, knee, hock, foot], &prof, v(sx, -0.4, 0.2), 0.5);
    f.add(Ellipsoid(knee + v(0.0, -0.35, 0.25), v(0.85, 0.75, 1.05), M3::ID), 0.08); // knee cap
    f.add(Cone(knee + v(0.0, -0.5, 0.6), knee + v(sx * 0.2, -1.2, 1.75), 0.6, cfg.pick(0.28, 0.56)), 0.08);
    f.add(Cone(hock + v(0.0, 0.2, 0.0), hock + v(sx * 0.1, 1.5, 0.75), 0.6, cfg.pick(0.28, 0.56)), 0.1); // hock spur
    spines(cfg, f, knee, hock, v(sx * 0.5, 1.0, 0.2).unit(), 0.95, cfg.choose(&[0.35, 0.6][..], &[0.45][..]), 0.7);
    let fd = ((foot - hock).zip(v(0.3, 1.0, 0.0), |a, b| a * b) + v(sx * 0.25, -0.6, 0.0)).unit();
    let sd = fd.cross(UP);
    f.add(Ellipsoid(foot + fd * 0.1, v(0.95, 1.0, 0.7), basis(UP, fd)), 0.25);
    for (a, ln) in [(-0.62_f64, 2.3), (0.0, 2.7), (0.62, 2.3), (PI, 1.5)] {
        // three toes forward, one back
        let d = fd * a.cos() + sd * a.sin();
        let p = v(foot[0], foot[1], g + 0.55);
        f.add(
            Tube::new(
                &[p, p + d * ln * 0.5 + UP * 0.3, p + d * ln * 0.78 - UP * 0.05, p + d * ln - UP * 0.4],
                &[0.62, cfg.pick(0.58, 0.64), cfg.pick(0.5, 0.62), cfg.pick(0.26, 0.56)],
                false,
            ),
            0.12,
        );
    }
}

/// Front panel of heavy cloth hanging from the sash, swung to one side, with a border and a fringe.
fn loincloth(cfg: &Cfg, f: &mut Field, wc: V3) -> Result<()> {
    let (nu, nv) = (60, 120);
    let s: Vec<Vec<V3>> = linspace(-1.0, 1.0, nu)
        .map(|u| {
            linspace(0.0, 1.0, nv)
                .map(|vv: f64| {
                    let w = 1.55 + 0.75 * vv;
                    let x = u * w - 1.0 * vv.powf(1.6);
                    let z = wc[2] + 0.1 - 7.6 * vv - 0.25 * (3.0 * u).cos() * vv;
                    let y = wc[1] - 2.35 - 0.9 * (PI * vv.clamp(0.0, 1.0) * 0.6).sin()
                        + 0.35 * u * u
                        + 0.42 * vv * (5.2 * u + 1.5 * vv).sin();
                    v(wc[0] + x, y, z)
                })
                .collect()
        })
        .collect();
    f.add(Sheet::new(s.concat(), cfg.pick(0.8, 1.25)), 0.15);
    let n = v(0.0, -1.0, 0.1).unit();
    let edges = [s[2][6..].to_vec(), s[nu - 3][6..].to_vec(), s[2..nu - 2].iter().map(|row| row[nv - 14]).collect()];
    for e in edges {
        let q: Vec<V3> = e.iter().step_by(5).map(|&p| p + n * 0.3).collect();
        f.add(Tube::new(&q, &vec![cfg.pick(0.24, 0.4); q.len()], false), 0.05);
    }
    for i in linspace(3.0, nu as f64 - 4.0, cfg.choose(8, 5)) {
        let p = s[i as usize][nv - 1];
        f.add(
            Tube::new(
                &[p, p - UP * 0.7, p - UP * 1.35 + v(-0.2, 0.0, 0.0)],
                &[cfg.pick(0.42, 0.6), cfg.pick(0.42, 0.6), cfg.pick(0.32, 0.56)],
                false,
            ),
            0.05,
        );
    }
    let c = s[nu / 2][74]; // sewn sign: an eye, laid on the folds
    let on = |f: &Field, dx: f64, dz: f64| f.surface_point(v(c[0] + dx, c[1] + 0.8, c[2] + dz), v(0.0, -1.0, 0.0), 2.6);
    let ring: Vec<V3> = linspace(0.0, 2.0 * PI, 25).filter_map(|a| on(f, 1.05 * a.cos(), 0.75 * a.sin())).collect();
    if ring.len() == 25 {
        f.add(Tube::new(&ring, &[cfg.pick(0.24, 0.36); 25], false), 0.04);
    }
    let p = on(f, 0.0, 0.0).ok_or("no surface here")?;
    f.add(Sphere(p, cfg.pick(0.38, 0.46)), 0.04);
    Ok(())
}

/// Loose turns of cloth round the neck and the tail blown back over the right shoulder.
fn scarf(cfg: &Cfg, f: &mut Field, nb: V3, ax: V3) {
    let m = basis(ax, v(0.0, -1.0, 0.0));
    for (i, (z, rx, ry, tilt)) in
        [(-0.55, 2.55, 2.15, 0.35), (0.15, 2.2, 1.95, -0.25), (0.8, 1.8, 1.65, 0.2)].into_iter().enumerate()
    {
        let q: Vec<V3> = linspace(0.0, 2.0 * PI, 41)
            .map(|a: f64| nb + m * v(rx * a.cos(), ry * a.sin() + 0.15, z + tilt * (a + i as f64).sin() - 0.35 * a.sin()))
            .collect();
        let r: Vec<f64> = linspace(0.0, 2.0 * PI, 41).map(|a| 0.68 + 0.09 * (4.0 * a + 2.0 * i as f64).sin()).collect();
        f.add(Tube::new(&q, &r, false), 0.03);
    }
    let (nu, nv) = (40, 130);
    let mid = spline(
        &[
            nb + v(-1.6, 1.5, 0.1),
            nb + v(-2.6, 3.6, 0.5),
            nb + v(-3.6, 6.0, -0.7),
            nb + v(-4.0, 8.3, -0.3),
            nb + v(-5.4, 10.0, -1.5),
        ],
        40,
    );
    let mid: Vec<V3> = linspace(0.0, mid.len() as f64 - 1.0, nv).map(|i| mid[i as usize]).collect();
    let vs: Vec<f64> = linspace(0.0, 1.0, nv).collect();
    let n = v(0.25, 0.15, 1.0).unit();
    let s: Vec<Vec<V3>> = linspace(-1.0, 1.0, nu)
        .map(|u| {
            vs.iter()
                .zip(&mid)
                .map(|(&vv, &md)| {
                    let wd = 0.75 + 0.85 * (vv * 2.5).clamp(0.0, 1.0);
                    md + n * (u * wd) + v(1.0, 0.3, 0.0) * (0.38 * (4.5 * u + 7.0 * vv).sin() * (3.0 * vv).clamp(0.0, 1.0))
                })
                .collect()
        })
        .collect();
    f.add(Sheet::new(s.concat(), cfg.pick(0.8, 1.25)), 0.2);
    for i in linspace(3.0, nu as f64 - 4.0, cfg.choose(5, 3)) {
        let row = &s[i as usize];
        let d = (row[nv - 1] - row[nv - 12]).unit();
        f.add(
            Tube::new(&[row[nv - 1], row[nv - 1] + d * 1.3 - UP * 0.3], &[cfg.pick(0.42, 0.6), cfg.pick(0.32, 0.56)], false),
            0.05,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1082;
    let (rr, h, r_top) = base_dims(DIAM);
    let fdm = cfg.fdm;
    let aa = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut f = Field::new(v(-rr - 0.6, -rr - 0.6, h - 0.7), v(rr + 0.6, rr + 0.6, h + 39.0), cfg.vox(cfg.pick(0.118, 0.123)));

    // legs, abdomen, waist, thorax
    let pel = aa(0.0, 1.2, 13.4);
    leg(cfg, &mut f, -1.0, aa(-1.7, 1.2, 13.0), aa(-3.9, -1.4, 9.4), aa(-4.1, 3.0, 5.2), aa(-4.5, 0.6, 0.75), h + 0.35);
    leg(cfg, &mut f, 1.0, aa(1.7, 0.9, 13.0), aa(3.7, -3.0, 11.0), aa(3.6, -0.2, 6.6), aa(3.9, -2.9, LEDGE + 0.6), h + LEDGE);
    f.add(
        plates(
            &[aa(0.0, 1.0, 14.0), aa(0.0, 3.4, 13.4), aa(0.0, 6.0, 11.6), aa(0.0, 7.9, 8.6), aa(0.1, 8.5, 5.9)],
            &[1.5, 2.45, 2.75, 2.35, 1.6, 0.75],
            7,
            0.16,
        ),
        0.25,
    );
    let ab = spline(&[aa(0.0, 3.4, 13.4), aa(0.0, 6.0, 11.6), aa(0.0, 7.9, 8.6)], 12);
    for i in (3..ab.len() - 2).step_by(4) {
        // studs down the back of the abdomen, spiracles along its sides
        let d = (ab[i + 1] - ab[i - 1]).unit();
        let across = v(1.0, 0.0, 0.0).cross(d);
        let dors = (across * if across[2] > 0.0 { 1.0 } else { -1.0 }).unit();
        let p = f.surface_point(ab[i], dors, 4.0).ok_or("no surface here")?;
        f.add(Cone(p - dors * 0.2, p + dors * 0.55 + d * 0.35, cfg.pick(0.55, 0.75), cfg.pick(0.28, 0.6)), 0.12);
        for &sx in cfg.choose(&[-1.0, 1.0][..], &[][..]) {
            let o = (v(sx, 0.0, 0.0) - dors * 0.1).unit();
            let p = f.surface_point(ab[i], o, 4.0).ok_or("no surface here")?;
            f.add(Ring(p, o, 0.36, cfg.pick(0.2, 0.3)), 0.05);
        }
    }
    for sx in [-1.0, 1.0] {
        // cerci
        f.add(
            Tube::new(
                &[aa(sx * 0.35, 8.4, 6.0), aa(sx * 0.75, 8.9, 4.9), aa(sx * 1.0, 8.9, 3.9)],
                &[cfg.pick(0.52, 0.7), cfg.pick(0.48, 0.66), cfg.pick(0.3, 0.6)],
                false,
            ),
            0.1,
        );
    }
    f.add(Ellipsoid(pel, v(2.25, 1.75, 1.55), M3::ID), 0.5);
    f.add(plates(&[aa(0.0, 0.9, 13.8), aa(0.0, 0.35, 16.0), aa(0.0, -0.1, 18.0)], &[1.55, 1.6, 2.2], 3, 0.1), 0.2);
    f.add(Ellipsoid(aa(0.0, -0.1, 18.3), v(2.75, 1.95, 1.75), M3::ID), 0.25); // lower thorax: carries the second arms
    f.add(Ellipsoid(aa(0.0, 0.0, 21.0), v(3.3, 2.2, 2.0), rot(6.0, 0.0, 0.0)), 0.12); // upper thorax
    for sx in [-1.0, 1.0] {
        // breastplates, wing-case stubs on the back
        f.add(Ellipsoid(aa(sx * 1.3, -1.35, 20.7), v(1.35, 0.95, 1.6), rot(8.0, 0.0, sx * 18.0)), 0.05);
        f.add(Ellipsoid(aa(sx * 1.05, -1.25, 18.0), v(1.1, 0.85, 1.1), rot(4.0, 0.0, sx * 15.0)), 0.05);
        let q = v(sx * 1.35, 2.15, 0.0);
        f.add(Ellipsoid(aa(q[0], q[1], 18.6), v(1.25, cfg.pick(0.62, 0.85), 3.7), rot(16.0, sx * -9.0, sx * -14.0)), 0.06);
        if !fdm {
            // veins of the wing cases
            for (x0, x1) in [(0.75, 0.9), (1.35, 1.6), (1.95, 2.1)] {
                let q: Vec<V3> = linspace(0.0, 1.0, 12)
                    .filter_map(|t| f.surface_point(aa(sx * (x0 + (x1 - x0) * t), 1.0, 21.0 - 5.0 * t), v(0.0, 1.0, 0.0), 4.0))
                    .collect();
                f.sub(Tube::new(&q, &vec![0.13; q.len()], false), 0.06);
            }
        }
        f.add(Ellipsoid(aa(sx * 3.35, -0.1, 21.9), v(1.45, 1.6, 1.15), rot(0.0, sx * 26.0, 0.0)), 0.07); // pauldron plate
    }
    let (nb, cc) = (aa(0.0, -0.4, 22.8), aa(0.1, -1.7, 27.6));
    f.add(plates(&[nb, aa(0.0, -0.55, 24.6), cc + v(0.0, 0.7, -0.3)], &[1.35, 1.1, 1.05], 4, 0.14), 0.2);

    // sash, loincloth, harness strap
    let wc = aa(0.0, 1.0, 14.2);
    for (z, r) in [(0.35, 0.5), (-0.4, 0.55)] {
        let mut q: Vec<V3> = Vec::new();
        for a in linspace(0.0, 2.0 * PI, 41) {
            let o = v(a.sin(), -a.cos(), 0.0);
            let p = f.surface_point(wc + UP * z, o, 2.6);
            let reach = match p {
                Some(p) => (p - wc - UP * z).len(),
                None => 2.3,
            };
            q.push(wc + UP * z + o * reach.clamp(1.6, 2.5));
        }
        f.add(Tube::new(&q, &[cfg.pick(r, r + 0.08); 41], false), 0.08);
    }
    loincloth(cfg, &mut f, wc)?;
    let c = wc + v(0.0, -2.35, 0.0);
    f.add(Ellipsoid(c, v(1.0, 0.62, 0.95), M3::ID), 0.06);
    f.add(crystal(c + v(0.0, -0.45, 0.0), UP, 0.55, 0.15, 0.6, 0.0), 0.0);
    let mut pts: Vec<V3> = Vec::new();
    for t in linspace(0.0, 1.0, 12) {
        let o = aa(2.4 - 4.5 * t, 0.2, 22.3 - 7.0 * t);
        if let Some(p) = f.surface_point(o.zip(v(0.8, 1.0, 1.0), |a, b| a * b), v(0.0, -1.0, 0.0), 5.0) {
            pts.push(p + v(0.0, -0.05, 0.0));
        }
    }
    f.apply_ops(&strap_ops(&pts, aa(0.0, 2.0, 18.5), 1.15, cfg.pick(0.7, 1.1), 0.06, 4));
    for i in [3, 5, 7] {
        f.add(crystal(pts[i] + v(0.0, -0.5, 0.0), v(0.35, 0.0, 1.0), 0.5, 0.35, 0.55, 0.0), 0.03);
    }

    // arms
    let su = Pair([-1.0, 1.0].map(|s: f64| aa(s * 3.5, 0.0, 21.3)));
    let sl = Pair([-1.0, 1.0].map(|s: f64| aa(s * 2.7, -0.4, 17.9)));
    let pr_u = [[1.05, 1.12, 0.78, 0.35], [0.8, 1.02, 0.66, 0.35]];
    let pr_l = [[0.9, 0.92, 0.66, 0.35], [0.68, 0.82, 0.58, 0.35]];
    let (e, w) = (aa(-7.0, 0.4, 20.6), aa(-7.9, -2.5, 24.6)); // upper right, raised
    limb(cfg, &mut f, &[su[-1.0], e, w], &pr_u, v(-0.3, 1.0, 0.3), 0.3);
    let ts = cfg.choose(&[0.2, 0.42, 0.64][..], &[0.25, 0.6][..]);
    spines(cfg, &mut f, e, w, v(-0.7, -0.6, -0.5).unit(), 0.95, ts, 1.0);
    open_hand(cfg, &mut f, w, v(0.05, -0.4, 1.0), v(0.35, -0.6, 0.7), 0.35, 1.0, 0.75);
    helix(cfg, &mut f, w + v(0.1, -0.9, 2.2), 6.9);
    let e = aa(7.1, 0.7, 18.7); // upper left, on the gythka
    let (foot, top) = (aa(8.0, -5.3, 0.3), aa(8.6, -4.6, 31.0));
    let g = foot + (top - foot) * (20.6 / 31.0);
    let o = (e - g).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let w = g + o * 1.7 - UP * 0.3;
    limb(cfg, &mut f, &[su[1.0], e, w], &pr_u, v(0.3, 1.0, 0.3), 0.3);
    spines(cfg, &mut f, e, w, v(0.7, -0.1, -0.8).unit(), 0.95, ts, 1.0);
    gythka(cfg, &mut f, foot, top);
    grip_hand(cfg, &mut f, g, top - foot, w, cfg.pick(0.52, 0.62));
    let fc = aa(0.0, -6.0, 18.3); // lower pair and the focus crystal
    for sx in [-1.0, 1.0] {
        let (e, w) = (aa(sx * 5.4, -2.2, 14.9), aa(sx * 2.55, -5.2, 16.4));
        limb(cfg, &mut f, &[sl[sx], e, w], &pr_l, v(sx, 0.3, 0.2), 0.3);
        spines(cfg, &mut f, e, w, v(sx * 0.4, 0.2, -1.0).unit(), 0.75, cfg.choose(&[0.3, 0.6][..], &[0.45][..]), 0.6);
        open_hand(cfg, &mut f, w, v(-sx * 0.55, -0.35, 0.8), v(-sx, -0.15, -0.1), 0.3, 0.92, 0.45);
    }
    f.add(crystal(fc, v(0.08, 0.0, 1.0), 1.35, 1.1, 1.7, 0.2), 0.0);

    // scarf, head
    scarf(cfg, &mut f, nb + v(0.0, 0.0, 0.35), v(0.0, -0.12, 1.0).unit());
    let rh = rot(4.0, 0.0, -14.0);
    head(cfg, &mut f, cc, rh);
    let crown = (cc + rh * v(0.0, 0.1, 2.1))[2] - h;

    // ground
    f.add(sand(cfg, h, r_top - 0.05, seed), 0.0);
    f.add(ledge(h, v(3.9, -3.7, 0.0), seed), 0.15);
    for ((x, y), tl, r, ln) in [
        ((-6.6, 6.0), (-0.25, 0.2), 1.15, 3.4),
        ((-4.7, 7.6), (0.2, 0.3), 0.85, 2.3),
        ((-8.2, 4.1), (-0.35, -0.2), 0.8, 1.9),
        ((-7.9, 7.0), (-0.5, 0.45), 0.7, 1.5),
        ((-5.2, 5.1), (0.35, -0.3), 0.7, 1.3),
        ((7.6, 5.2), (0.2, 0.2), 0.8, 1.7),
        ((6.4, 6.5), (-0.3, 0.3), 0.65, 1.0),
    ] {
        f.add(crystal(aa(x, y, ln * 0.45), v(tl.0, tl.1, 1.0), r, ln * 0.6, r * 1.6, x), 0.05);
    }
    let sk = skull_ops(cfg, aa(-4.6, -7.0, 1.5), rot(-14.0, 16.0, -28.0), 0.92, 4.0, !fdm).0;
    f.apply_ops(&sk);
    f.add(Ellipsoid(aa(-4.4, -6.1, 0.0), v(3.0, 2.6, 1.0), M3::ID), 0.4); // sand drifted round it

    // clip and join
    f.floor(h - 0.6);
    f.map(|p, d| {
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let d = d.max(r - (r_top - 0.05) - 0.8 * ((p[2] - h - 1.0) / 3.0).clamp(0.0, 1.0));
        if d as f32 == 0.0 { 1e-4 } else { d }
    });
    f.fill_voids();
    figure(bevel_base(DIAM, cfg).union(&common::largest(f.to_solid()?)), &[("crown", crown)])
}

//! Sphinx of Wonder (#1079), Tiny celestial on a 25 mm base: a kitten-sized sphinx that has found something that turns.
//!
//! She sits on a stack of a wizard's books, head cocked, and sets one paw on the rings of an armillary sphere to see what the
//! sky will do. Large ears, eyes wide open, a striped royal headcloth, a beaded collar with a drop, a circlet with a star,
//! wings half raised in excitement; the tail hangs down behind the books and curls up into a tuft. She has forgotten all about
//! her riddle: in front, a mouse has sat down at the scroll and is writing the answer with a goose quill.
//! She faces -Y; x > 0 is her left side.
use crate::bases::{Style, base_dims, heightfield};
use crate::geom::{M3, UP, V3, frame, linspace, modulo, rot, v};
use crate::kits::fur::{FurRegion, patch};
use crate::kits::limbs::FlatCone;
use crate::kits::place::{Disc, Union, finish};
use crate::kits::undead::{even, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, Tube, rod, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Height of the base top.
const H: f64 = 3.2;
/// Top of the stack of books above the base top.
const Z0: f64 = 6.35;
/// Middle and radius of the armillary sphere.
const GLOBE: V3 = V3([-6.3, -5.7, H + 10.4]);
const GR: f64 = 2.75;

/// Point with z counted from the base top.
fn on(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Point with z counted from the top of the books.
fn seat(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + (Z0 + z))
}

fn both(a: impl Prim + 'static, b: impl Prim + 'static, k: f64) -> Union {
    Union(vec![Box::new(a), Box::new(b)], k)
}

/// Closed book lying flat, its spine toward -x of its own frame: boards, page block, raised bands. size: width, depth, height.
fn book(cfg: &Cfg, f: &mut Field, c: V3, yaw: f64, [w, d, t]: [f64; 3]) {
    let l = Local { c, r: rot(0.0, 0.0, yaw), s: 1.0 };
    let bt = cfg.pick(0.38, 0.5);
    let e = V3::splat((w + d) / 2.0);
    let pages = |p: V3| {
        let [x, y, z] = l.r.inv(p - c).0;
        let leaves = if cfg.fdm { 0.0 } else { 0.05 * (z * 11.5 + 0.7 * (x * 0.9 + y * 0.7).sin()).sin() };
        let block = ((x + 0.1).abs() - w / 2.0 + 0.55).max(y.abs() - d / 2.0 + 0.5);
        smax(block, z.abs() - t / 2.0 + 0.2, 0.1) + leaves
    };
    f.add(Func(pages, c - e, c + e), 0.0);
    for s in [-1.0, 1.0] {
        f.add(l.cuboid(v(0.0, 0.0, s * (t / 2.0 - bt)), v(w / 2.0, d / 2.0, bt), 0.14, M3::ID), 0.04);
    }
    for (x, y) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        // corner pieces
        let q = v(x * (w / 2.0 - 0.65), y * (d / 2.0 - 0.65), t / 2.0 - bt + 0.12);
        f.add(l.cuboid(q, v(0.75, 0.75, bt + 0.02), 0.12, M3::ID), 0.04);
    }
    let spine = |p: V3| {
        let [x, y, z] = l.r.inv(p - c).0;
        let rib = (modulo(y / d * 4.0 + 0.5, 1.0) - 0.5).abs() * d / 4.0 / 0.32;
        let band = cfg.pick(0.2, 0.16) * (1.0 - rib).clamp(0.0, 1.0);
        let q = ((x + w / 2.0 - 0.35) / 0.95).hypot(z / (t / 2.0)) - 1.0;
        smax(q * 0.7 - band, (y.abs() - d / 2.0).max(x + w / 2.0 - 0.6), 0.1)
    };
    let e = e + V3::splat(1.0);
    f.add(Func(spine, c - e, c + e), 0.05);
    // clasp on the fore edge
    f.add(l.cuboid(v(w / 2.0 - 0.05, d * 0.18, 0.0), v(0.42, 0.62, t / 2.0 - 0.05), 0.15, M3::ID), 0.04);
}

/// Armillary sphere: a turned stand, a meridian, horizon, equator and tilted ecliptic round a small world.
fn armillary(cfg: &Cfg, f: &mut Field) {
    let (c, r) = (GLOBE, cfg.pick(0.42, 0.56));
    let b = on(c[0], c[1], 0.0);
    for [z0, z1, ra, rb] in [
        [-0.3, 0.95, 2.3, 2.1],
        [0.95, 1.5, 1.7, 1.3],
        [1.5, 2.6, 0.85, 0.62],
        [3.0, 3.7, 0.95, 0.95],
        [3.7, 6.6, 0.6, 0.6],
        [5.6, 6.3, 0.9, 1.0],
    ] {
        f.add(Disc::new(b + UP * z0, b + UP * z1, ra, rb), 0.06);
    }
    f.add(Sphere(b + UP * 2.8, 0.95), 0.08);
    let pole = v(0.42, 0.12, 1.0).unit();
    f.add(rod(b + UP * 6.4, c - UP * GR, 0.62), 0.1);
    let u = pole.cross(v(0.3, 1.0, 0.0)).unit();
    let ecliptic = (pole + u * 0.55).unit();
    if cfg.fdm {
        for (n, q) in [(u, r * 1.1), (pole.cross(u), r), (pole, r)] {
            f.add(Ring(c, n, GR, q), 0.05);
        }
        f.add(Ring(c, ecliptic, GR * 0.97, r), 0.05);
    } else {
        f.add(hoop(c, u, GR + 0.1, 0.38, 0.42), 0.05); // meridian
        f.add(hoop(c, pole.cross(u), GR, 0.37, 0.38), 0.05);
        f.add(hoop(c, pole, GR, 0.38, 0.42), 0.05); // equator
        f.add(hoop(c, ecliptic, GR + 0.08, 0.38, 0.62), 0.05);
        // signs of the zodiac: studs round the ecliptic; degree marks on the equator
        let (e1, e2, _) = frame(ecliptic, UP);
        for a in (0..12).map(|i| TAU * i as f64 / 12.0) {
            f.add(Sphere(c + (e1 * a.cos() + e2 * a.sin()) * (GR + 0.4), 0.27), 0.03);
        }
        let (e1, e2, _) = frame(pole, UP);
        for a in (0..24).map(|i| TAU * i as f64 / 24.0) {
            let o = c + (e1 * a.cos() + e2 * a.sin()) * (GR + 0.42);
            f.sub(rod(o - pole * 0.5, o + pole * 0.5, 0.1), 0.03);
        }
    }
    f.add(rod(c - pole * GR, c + pole * GR, r), 0.05);
    // the world, with its lands standing out of the sea
    let lands = Noise3::new(1.0, 12);
    f.add(Displace(Sphere(c, 1.25), move |p: V3| if lands.at((p - c) * 0.9) > 0.05 { -0.13 } else { 0.0 }, 0.13), 0.08);
    for s in [-1.0, 1.0] {
        f.add(Sphere(c + pole * s * (GR + 0.15), r * 1.5), 0.06);
    }
}

/// Flat hoop of radius r round the axis n: half thickness t, half width w.
fn hoop(c: V3, n: V3, r: f64, t: f64, w: f64) -> impl Prim {
    let e = V3::splat(r + t + w);
    let round = 0.1;
    let d = move |p: V3| {
        let q = p - c;
        let h = q.dot(n);
        let (x, y) = (((q - n * h).len() - r).abs() - t + round, h.abs() - w + round);
        x.max(0.0).hypot(y.max(0.0)) + x.max(y).min(0.0) - round
    };
    Func(d, c - e, c + e)
}

/// Feather from the root b along the unit direction d: a blade with a rounded end, a raised shaft and slanting barbs on
/// both faces. n: normal of the blade, w: half width, th: half thickness, sag: how far it bows along n.
#[allow(clippy::too_many_arguments)]
fn feather(cfg: &Cfg, b: V3, d: V3, len: f64, w: f64, n: V3, th: f64, sag: f64) -> impl Prim + use<> {
    let m = M3([n.cross(d), d, n]);
    let e = V3::splat(w + th + sag);
    let (lo, hi) = (b.min(b + d * len) - e, b.max(b + d * len) + e);
    let barbs = cfg.pick(0.07, 0.0);
    let shaft = cfg.pick(0.16, 0.1);
    let at = move |p: V3| {
        let [x, y, z] = m.inv(p - b).0;
        let u = (y / len).clamp(0.0, 1.0);
        let z = z - sag * 4.0 * u * (1.0 - u);
        let half = w * (0.6 + 0.4 * (u / 0.3).min(1.0));
        let tip = 1.5 * w; // length of the rounded end
        let edge = ((x / half).hypot((y - len + tip).max(0.0) / tip) - 1.0) * half;
        let relief = shaft * (1.0 - x.abs() / 0.24).max(0.0) + barbs * (TAU * (y - 0.9 * x.abs()) / 0.6).sin() * (x.abs() / 0.3).min(1.0) * (-edge / 0.3).clamp(0.0, 1.0);
        smax(edge.max(-y), z.abs() - th - relief, 0.12) * 0.9
    };
    Func(at, lo, hi)
}

/// The riddle: a scroll half unrolled on the floor, with a line of glyphs.
fn scroll(cfg: &Cfg, f: &mut Field) {
    let l = Local { c: on(4.6, -7.6, 0.6), r: rot(0.0, 0.0, 24.0), s: 1.0 };
    let t = cfg.pick(0.38, 0.56);
    let sheet = |p: V3| {
        let [x, y, z] = l.r.inv(p - l.c).0;
        let m = 0.12 + 0.1 * (x * 1.3 + 0.5).sin() + 0.05 * x * 0.2;
        let edge = y.abs() - 1.75 + 0.1 * (4.0 * x).sin() * (1.7 * x).sin();
        let d = smax(((z - m).abs() - t) * 0.9, edge.max(x.abs() - 3.2), 0.1);
        let eye = |p: f64| (p.hypot(y * 1.7) - 0.5).abs().min(p.hypot(y) - 0.05);
        let crook = |p: f64| (p + 0.25).abs().max((y + 0.2).abs() - 0.7).min((p.hypot(y - 0.5) - 0.27).abs());
        let star = |p: f64| p.abs().min(y.abs()).min((p - y).abs() * 0.7) + (p.hypot(y) - 0.6).clamp(0.0, 9.0);
        let wave = |p: f64| (p - 0.25 * (y * 6.0).sin()).abs() + (y.abs() - 0.75).clamp(0.0, 9.0);
        let floor = m + t - 0.16 - z;
        [eye(x + 1.7), crook(x + 0.6), star(x - 0.5), wave(x - 1.6)]
            .into_iter()
            .fold(d, |d, g| d.max(-(g - cfg.pick(0.1, 0.15)).max(floor)))
    };
    f.add(Func(sheet, l.c - V3::splat(4.2), l.c + V3::splat(4.2)), 0.0);
    for (x, r) in [(-3.1, 0.72), (3.0, 0.95)] {
        let (a, b) = (l.p(v(x, -1.85, r - 0.35)), l.p(v(x, 1.85, r - 0.35)));
        f.add(Disc { a, b, ra: r, rb: r, ease: 0.12 }, 0.06);
        for s in [-1.0, 1.0] {
            let knob = cfg.pick(0.4, 0.55);
            f.add(l.cone(v(x, s * 1.8, r - 0.35), v(x, s * 2.35, r - 0.35), knob, knob), 0.05);
        }
    }
}

/// Candle in a dish with a handle, wax running down it.
fn candle(cfg: &Cfg, f: &mut Field) {
    let c = on(8.2, 0.4, 0.0);
    f.add(Disc::new(c - UP * 0.3, c + UP * 0.95, 1.75, 1.55), 0.05);
    f.add(Ring(c + UP * 0.95, UP, 1.45, cfg.pick(0.32, 0.45)), 0.05);
    f.add(Ring(c + v(1.75, 0.4, 0.95), v(0.2, 1.0, 0.0).unit(), 0.6, cfg.pick(0.34, 0.5)), 0.05);
    f.add(Disc { a: c + UP * 0.8, b: c + UP * 4.7, ra: 0.98, rb: 0.9, ease: 0.3 }, 0.08);
    let mut rng = Rng::new(3);
    let n = cfg.choose(7, 4);
    for i in 0..n {
        // runs of wax
        let a = TAU * (i as f64 + rng.uniform(-0.2, 0.2)) / n as f64;
        let o = v(a.cos(), a.sin(), 0.0) * 0.88;
        let z = rng.uniform(1.2, 3.4);
        f.add(Cone(c + o + UP * 4.5, c + o * 1.05 + UP * z, cfg.pick(0.25, 0.42), cfg.pick(0.36, 0.5)), 0.1);
    }
    let flame = [c + UP * 4.5, c + UP * 5.3, c + UP * 6.1 + v(0.05, 0.0, 0.0), c + UP * 7.1 + v(0.25, 0.0, 0.0)];
    f.add(Tube::new(&flame, &[0.45, 0.72, 0.55, cfg.pick(0.2, 0.46)], false), 0.08);
}

/// A mouse that has sat down behind the scroll to answer the riddle, with a goose quill as long as itself, and its inkwell.
fn mouse(cfg: &Cfg, f: &mut Field) {
    let l = Local { c: on(3.2, -5.0, 0.15), r: rot(0.0, 0.0, 14.0), s: 1.0 };
    f.add(l.ball(v(0.0, 0.1, 1.1), v(1.08, 1.05, 1.3)), 0.05);
    let h = Local { c: l.p(v(0.0, -0.4, 2.75)), r: l.r * rot(-8.0, -9.0, 0.0), s: 1.0 };
    f.add(h.ball(v(0.0, 0.0, 0.0), v(0.82, 0.88, 0.76)), 0.2);
    f.add(h.cone(v(0.0, -0.5, -0.1), v(0.0, -1.3, -0.2), 0.5, 0.26), 0.2);
    f.add(h.sphere(v(0.0, -1.5, -0.14), cfg.pick(0.2, 0.28)), 0.04);
    for sx in [-1.0, 1.0] {
        let ear = h.p(v(sx * 0.82, 0.15, 0.78));
        let face = (h.r * v(sx * 0.3, -1.0, 0.1)).unit();
        f.add(Disc { a: ear - face * cfg.pick(0.4, 0.6), b: ear + face * 0.27, ra: 0.72, rb: 0.72, ease: 0.15 }, 0.06);
        f.sub(Sphere(ear + face * 0.66, 0.56), 0.05);
        f.sub(h.sphere(v(sx * 0.42, -0.86, 0.14), 0.27), 0.03);
        f.add(h.sphere(v(sx * 0.4, -0.68, 0.14), 0.24), 0.02);
        f.add(l.ball(v(sx * 0.95, -0.35, 0.55), v(0.5, 0.85, 0.6)), 0.12); // haunch
        f.add(l.ball(v(sx * 0.95, -1.15, 0.25), v(0.34, 0.65, 0.28)), 0.06); // foot
    }
    // quill, held in the left paw; the right one lies on the belly
    let (nib, d) = (l.p(v(0.75, -2.35, 0.55)), v(0.4, 0.42, 1.0).unit());
    let hand = nib + d * 1.55;
    f.add(l.ball(v(0.0, -0.95, 1.2), v(0.34, 0.3, 0.3)), 0.06);
    f.add(Tube::new(&[l.p(v(-0.8, -0.2, 1.8)), l.p(v(-0.85, -0.85, 1.35)), l.p(v(-0.1, -1.05, 1.2))], &[0.42, 0.36, 0.34].map(|r| cfg.pick(r, 0.5)), false), 0.1);
    f.add(Tube::new(&[l.p(v(0.75, -0.2, 1.85)), l.p(v(1.2, -0.95, 1.4)), hand], &[0.42, 0.38, 0.4].map(|r| cfg.pick(r, 0.5)), false), 0.1);
    f.add(Cone(nib - UP * 0.15, nib + d * 5.6, cfg.pick(0.28, 0.45), cfg.pick(0.26, 0.45)), 0.05);
    let n = (v(0.25, -1.0, 0.3) - d * v(0.25, -1.0, 0.3).dot(d)).unit();
    f.add(feather(cfg, nib + d * 2.3, d, 4.3, cfg.pick(0.85, 1.05), n, cfg.pick(0.38, 0.55), -0.2), 0.05);
    let tail = [[0.0, 1.0, 0.4], [1.3, 1.1, 0.3], [2.3, 0.3, 0.3], [3.3, 0.5, 0.35], [3.7, 1.3, 0.4]];
    f.add(taper(&spline(&tail.map(|q| l.p(V3(q))), 6), 0.4, cfg.pick(0.27, 0.45)), 0.08);
    let ink = on(-0.6, -6.4, 0.0);
    f.add(Disc { a: ink - UP * 0.3, b: ink + UP * 1.15, ra: 1.1, rb: 0.85, ease: 0.2 }, 0.05);
    f.add(Ring(ink + UP * 1.3, UP, 0.6, cfg.pick(0.36, 0.45)), 0.08);
    if !cfg.fdm {
        f.sub(rod(ink + UP * 0.9, ink + UP * 2.0, 0.32), 0.03);
    }
}

/// Ribbon that marks a page of the middle book and hangs over the lower one.
fn bookmark(cfg: &Cfg, f: &mut Field) {
    let l = Local { c: on(0.0, 0.9, 3.55), r: rot(0.0, 0.0, -13.0), s: 1.0 };
    let t = cfg.pick(0.38, 0.55);
    f.add(l.cuboid(v(-0.9, -3.75, 0.1), v(0.6, 0.65, t), 0.1, M3::ID), 0.05);
    let hang = |p: V3| {
        let [x, y, z] = l.inv(p).0;
        let (x, y) = (x + 0.9 + 0.12 * (z * 1.8).sin(), y + 4.3 - 0.1 * (z * 2.2).cos());
        let notch = -2.9 + 0.7 * (1.0 - x.abs() / 0.6) - z;
        smax((x.abs() - 0.6).max(notch * 0.7).max(z - 0.4), y.abs() - t, 0.12)
    };
    let c = l.p(v(-0.9, -4.3, -1.2));
    f.add(Func(hang, c - V3::splat(2.2), c + V3::splat(2.2)), 0.05);
}

/// Flagstones.
fn floor(f: &mut Field, r_top: f64) {
    let stones = heightfield(Style::Flagstone, 24);
    let top = move |p: V3| {
        let r = p[0].hypot(p[1]);
        let t = stones(p[0], p[1]) * ((r_top - 0.2 - r) / 0.9).clamp(0.0, 1.0);
        (0.7 * (p[2] - H - t)).max(r - r_top - 1.0)
    };
    f.add(Func(top, on(-r_top - 1.0, -r_top - 1.0, -0.7), on(r_top + 1.0, r_top + 1.0, 1.2)), 0.0);
}

/// Round kitten paw with four toes.
fn paw(cfg: &Cfg, f: &mut Field, c: V3, fwd: V3, up: V3, s: f64) {
    let fw = fwd.unit();
    let up = (up - fw * up.dot(fw)).unit();
    let l = Local { c, r: M3([fw.cross(up), fw, up]), s };
    f.add(l.ball(v(0.0, 0.1, 0.0), v(0.88, 1.05, 0.68)), 0.2);
    for x in [-0.62_f64, -0.22, 0.22, 0.62] {
        f.add(l.ball(v(x, 0.85 - 0.25 * x.abs(), -0.08), v(0.31, 0.5, 0.44)), 0.06);
    }
    if !cfg.fdm {
        for x in [-0.42, 0.0, 0.42] {
            f.sub(l.cone(v(x, 1.45, -0.2), v(x, 0.75, 0.42), 0.07, 0.07), 0.05);
        }
    }
}

/// Where the curious paw rests on the rings.
fn touch() -> V3 {
    GLOBE + v(0.62, 0.3, 0.72).unit() * (GR + 0.95)
}

/// Trunk, legs, tail with its tuft, and the ruff on the chest.
fn body(cfg: &Cfg, f: &mut Field) {
    let trunk: Vec<Box<dyn Prim>> = vec![
        Box::new(Ellipsoid(seat(0.0, 2.1, 2.25), v(2.55, 2.6, 2.4), M3::ID)),
        Box::new(Ellipsoid(seat(0.0, 0.6, 4.4), v(2.0, 2.0, 2.5), rot(24.0, 0.0, 0.0))),
        Box::new(Ellipsoid(seat(0.0, -0.55, 5.9), v(2.0, 1.85, 2.2), M3::ID)),
        Box::new(Cone(seat(0.0, -0.5, 7.0), seat(-0.1, -1.2, 8.9), 1.55, 1.4)),
    ];
    f.add(Union(trunk, 0.9), 0.05);
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(seat(sx * 2.15, 1.2, 1.9), v(1.15, 2.2, 1.85), rot(-14.0, 0.0, 0.0)), 0.35); // thigh
        f.add(Ellipsoid(seat(sx * 2.35, -0.4, 0.55), v(0.8, 1.7, 0.62), M3::ID), 0.3);
        paw(cfg, f, seat(sx * 2.45, -1.7, 0.58), v(sx * 0.15, -1.0, 0.0), UP, 0.95);
    }
    let kn = seat(1.35, -1.6, 3.0);
    f.add(both(Cone(seat(1.25, -1.0, 5.2), kn, 1.15, 0.85), Cone(kn, seat(1.05, -2.2, 0.9), 0.85, 0.72), 0.3), 0.4);
    paw(cfg, f, seat(1.05, -2.55, 0.6), v(-0.05, -1.0, 0.0), UP, 1.0);
    // the curious paw
    let el = seat(-2.7, -2.2, 4.75);
    let fore = Cone(el, touch() + v(0.35, 0.4, 0.1), 0.95, 0.8);
    f.add(both(Cone(seat(-1.3, -0.9, 5.3), el, 1.3, 0.95), fore, 0.7), 0.6);
    // tail down behind the books and up into a tuft
    let tail = [
        seat(0.0, 4.0, 1.2),
        seat(0.4, 5.7, 0.7),
        on(1.3, 6.6, 4.4),
        on(3.2, 7.4, 2.2),
        on(5.9, 7.2, 1.9),
        on(7.7, 5.9, 3.6),
        on(7.9, 5.0, 6.0),
    ];
    f.add(taper(&spline(&tail, 8), 0.82, 0.58), 0.3);
    let tip = tail[6];
    f.add(Ellipsoid(tip + UP * 0.7, v(0.8, 0.8, 1.3), M3::ID), 0.35);
    let furred = [(seat(0.0, 2.4, 2.0), seat(0.0, -0.5, 7.5), 3.6), (tip, tip + UP * 1.6, 1.6)];
    let coat = FurRegion::new(&furred, v(0.05, 0.35, -1.0), 0.5, 3.5, cfg.pick(0.15, 0.1), 33);
    patch(f, &coat, &[(seat(0.0, -3.0, 0.4), seat(0.0, -2.0, 0.4), 3.0)], 0.6);
    // tuft: locks twisting together into one curved point, like a flame, with shorter ones round its root
    let n = cfg.choose(7, 4);
    for i in 0..n {
        let q = [[0.0, 0.45, 0.0], [0.3, 0.95, 1.0], [0.65, 0.65, 2.3], [1.0, 0.1, 3.9]].map(|[t, rad, h]| {
            let a = TAU * i as f64 / n as f64 + 1.1 * t;
            tip + v(a.cos() * rad - 0.9 * t * t, a.sin() * rad, h)
        });
        f.add(taper(&spline(&q, 5), 0.52, cfg.pick(0.3, 0.5)), 0.05);
    }
    for i in 0..cfg.choose(6, 0) {
        let a = TAU * (i as f64 + 0.5) / 6.0;
        let q = [[0.0, 0.5, -0.4], [0.3, 1.0, 0.5], [0.65, 1.12, 1.4], [1.0, 0.8, 2.3]].map(|[t, rad, h]| {
            let a = a + 1.1 * t;
            tip + v(a.cos() * rad - 0.3 * t * t, a.sin() * rad, h)
        });
        f.add(taper(&spline(&q, 5), 0.42, 0.27), 0.04);
    }
    // chest ruff: locks falling from the collar
    let mut rng = Rng::new(7);
    for (h, l, m) in [(5.9, 1.9, cfg.choose(7, 4)), (6.7, 1.7, cfg.choose(6, 3))] {
        for i in 0..m {
            let a = (i as f64 / (m - 1) as f64 - 0.5) * 1.9;
            let d = v(a.sin(), -a.cos(), 0.0);
            if let Some(q) = f.surface_point(seat(0.0, -0.5, h), d, 4.0) {
                let q = q - d * 0.25;
                let lock = [q, q + d * 0.4 - UP * l * 0.5, q + d * 0.12 - UP * l * rng.uniform(0.9, 1.1)];
                f.add(taper(&spline(&lock, 4), 0.58, cfg.pick(0.22, 0.5)), 0.12);
            }
        }
    }
}

/// Folds of striped cloth: grooves across the coordinate s.
fn stripes(cfg: &Cfg, s: f64, pitch: f64) -> f64 {
    let g = (modulo(s / pitch, 1.0) - 0.5).abs() * 2.0;
    cfg.pick(0.12, 0.1) * ((g - 0.6) / 0.4).max(0.0)
}

/// Where the headcloth hangs down beside the face, in the frame of the head.
const FOLD: f64 = 0.45;

/// Royal headcloth: a striped cap over the crown and the back of the head, its sides spreading behind the cheeks.
fn headcloth(cfg: &Cfg, f: &mut Field, l: Local) {
    let pitch = cfg.pick(0.5, 0.8);
    let cap = |p: V3| {
        let [x, y, z] = l.inv(p).0;
        let (qx, qy, qz) = (x / 2.06, (y - 0.12) / 1.98, (z - 0.12) / 1.8);
        let round = (qx.hypot(qy).hypot(qz) - 1.0) * 1.9;
        let over = 1.9 * (y - 0.12).atan2(z - 0.12); // along the head from the brow over the crown to the nape
        let hem = (1.22 - z).min(-0.05 - y).max(-1.6 - z);
        (smax(round, hem, 0.12) + stripes(cfg, over, pitch)) * l.s
    };
    f.add(Func(cap, l.c - V3::splat(3.4), l.c + V3::splat(3.4)), 0.05);
    let side = |p: V3| {
        let [x, y, z] = l.inv(p).0;
        let x = x.abs();
        let spread = 2.15 + 0.42 * (0.8 - z) - 0.5 * (z - 0.2).max(0.0).powi(2);
        let edge = (x - spread).max(0.7 - x).max(z - 1.4).max(cfg.pick(-1.95, -1.6) - 0.12 * x - z);
        let slab = (y - FOLD - 0.1 * (x - 1.5)).abs() - cfg.pick(0.41, 0.58);
        (smax(edge, slab, 0.2) + stripes(cfg, z + 0.3 * x, pitch)) * l.s * 0.9
    };
    f.add(Func(side, l.c - V3::splat(5.0), l.c + V3::splat(5.0)), 0.12);
}

/// The ends of the headcloth: a lappet down each side of the chest and the wrapped queue between the wings.
fn lappets(cfg: &Cfg, f: &mut Field, l: Local) {
    for sx in [-1.0, 1.0] {
        let a = l.p(v(sx * 1.75, FOLD - 0.35, -1.75));
        let b = seat(sx * 1.55, -2.35, 5.0);
        let (along, out) = ((b - a).unit(), v(sx * 0.45, -1.0, 0.25));
        let out = (out - along * out.dot(along)).unit();
        let m = M3([out.cross(along), along, out]);
        let len = (b - a).len();
        let cloth = |p: V3| {
            let [x, y, z] = m.inv(p - a).0;
            let bow = 0.35 * (PI * (y / len).clamp(0.0, 1.0)).sin();
            let edge = (x.abs() - 0.78 - 0.12 * y / len).max(-0.5 - y).max(y - len);
            (smax(edge, (z - bow).abs() - cfg.pick(0.46, 0.62), 0.15) + stripes(cfg, y, cfg.pick(0.72, 1.0)) * 0.8) * 0.9
        };
        f.add(Func(cloth, a.min(b) - V3::splat(1.6), a.max(b) + V3::splat(1.6)), 0.06);
    }
    let mut line = vec![l.p(v(0.0, 1.55, -1.0))];
    line.extend([7.1, 6.1, 5.1, 4.2].iter().filter_map(|&h| f.surface_point(seat(0.0, 0.3, h), v(0.0, 1.0, 0.0), 4.0)));
    let line = spline(&line, 12);
    let n = line.len() - 1;
    let radius = |i: usize| {
        let t = i as f64 / n as f64;
        let wrap = 0.09 * (TAU * t * 9.0).sin();
        if t > 0.86 { 0.62 } else { 0.72 - 0.2 * t + cfg.pick(wrap, 0.0) }
    };
    f.add(Tube::new(&line, &(0..=n).map(radius).collect::<Vec<_>>(), false), 0.06);
}

/// Head with its circlet. Returns the height of the ear tips above the base top.
fn head(cfg: &Cfg, f: &mut Field, l: Local) -> Result<f64> {
    let skull = l.ball(v(0.0, 0.05, 0.1), v(1.85, 1.75, 1.6));
    f.add(both(skull, l.ball(v(0.0, -0.55, -0.45), v(1.5, 1.35, 1.05)), 0.5), 0.3);
    headcloth(cfg, f, l);
    for sx in [-1.0, 1.0] {
        // cheek ruffs
        for (y, h, ln) in [(-0.55, -0.35, 1.25), (-0.15, -0.8, 1.3), (-0.6, -1.0, 1.0)].into_iter().take(cfg.choose(3, 2)) {
            let (a, b) = (l.p(v(sx * 1.2, y, h)), l.p(v(sx * (1.25 + ln), y + 0.45, h - 0.55)));
            f.add(taper(&spline(&[a, (a + b) / 2.0 + UP * 0.1, b], 4), 0.75, cfg.pick(0.22, 0.5)), 0.15);
        }
    }
    f.add(l.ball(v(0.0, -1.35, -0.62), v(0.72, 0.72, 0.5)), 0.3); // muzzle
    for sx in [-1.0, 1.0] {
        f.add(l.ball(v(sx * 0.34, -1.8, -0.68), v(0.4, 0.36, 0.33)), 0.1);
        // eye: a large almond ball with a slit
        let tilt = rot(0.0, sx * 14.0, 0.0);
        f.sub(l.ell(v(sx * 0.82, -1.72, 0.2), v(0.62, 0.4, 0.58), tilt), 0.1);
        f.add(l.ell(v(sx * 0.8, -1.3, 0.2), v(0.58, 0.38, 0.55), tilt), 0.03);
        if let Some(p) = f.surface_point(l.p(v(sx * 0.8, -0.9, 0.2)), l.r * v(sx * 0.18, -1.0, 0.0), 2.5) {
            if cfg.fdm {
                let w = l.r.0[2] * 0.28;
                f.sub(rod(p - w, p + w, 0.2), 0.03);
            } else {
                // pupils wide open, with a glint
                f.sub(Ellipsoid(p, v(0.42, 0.3, 0.54), l.r), 0.02);
                f.add(Sphere(p + l.r * v(0.16, 0.14, 0.22), 0.2), 0.02);
            }
        }
        if !cfg.fdm {
            let brow = linspace(10.0, 170.0, 9).map(|a| {
                let (s, c) = a.to_radians().sin_cos();
                let y = -1.5 + 0.22 * c.abs() * if c < 0.0 { 1.0 } else { -0.6 };
                l.p(v(sx * (0.8 - 0.66 * c), y, 0.22 + 0.6 * s - 0.12 * c))
            });
            f.add(even(&brow.collect::<Vec<_>>(), 0.17), 0.06);
        }
        // ear: a broad flat blade, hollowed in front
        let (b, t) = (l.p(v(sx * 1.05, 0.05, 1.05)), l.p(v(sx * 2.05, 0.1, 3.45)));
        let e = t - b;
        let n = (l.r * v(sx * 0.35, -1.0, 0.1)).unit();
        let side = n.cross(e.unit());
        f.add(FlatCone::new(b, t, 1.2, cfg.pick(0.3, 0.6), cfg.pick(0.85, 1.25), side).rounded(0.3), 0.2);
        let c = b + e * 0.12 + n * 0.62;
        let fold = Cone(c + side * 0.28, b + e * 0.5 + n * 0.6 + side * 0.12, 0.42, 0.25);
        f.sub(both(Cone(c, b + e * 0.72 + n * 0.55, 0.62, 0.22), fold, 0.2), 0.08);
        if !cfg.fdm {
            for i in [0.0, 1.0] {
                let a = b + n * 0.2 - side * sx * (0.35 - 0.3 * i);
                f.add(Cone(a, b + e * 0.42 + n * 0.32 - side * sx * (0.2 - 0.25 * i), 0.26, 0.14), 0.05);
            }
        }
    }
    f.add(l.ball(v(0.0, -2.05, -0.38), v(0.3, 0.22, 0.2)), 0.05); // nose
    f.add(l.cone(v(0.0, -1.45, 0.25), v(0.0, -1.9, -0.25), 0.36, 0.28), 0.2);
    if !cfg.fdm {
        let mouth = [[-0.5, -2.05, -0.88], [-0.22, -2.2, -0.96], [0.0, -2.2, -0.78], [0.22, -2.2, -0.96], [0.5, -2.05, -0.88]];
        f.sub(even(&mouth.map(|q| l.p(V3(q))), 0.09), 0.04);
        f.sub(l.cone(v(0.0, -2.25, -0.55), v(0.0, -2.22, -0.8), 0.07, 0.07), 0.03);
    }
    f.add(l.ball(v(0.0, -1.62, -1.16), v(0.44, 0.38, 0.26)), 0.12); // chin
    if !cfg.fdm {
        f.sub(l.ball(v(0.0, -2.02, -0.98), v(0.24, 0.32, 0.15)), 0.04); // mouth open in wonder
    }
    // circlet with a star over the brow
    let (o, mid) = (l.p(v(0.0, 0.2, 0.5)), l.p(v(0.0, 0.0, 0.6)));
    let band = linspace(-1.3, 1.3, 15)
        .filter_map(|a| f.surface_point(o, l.r * v(a.sin(), -a.cos(), 0.55 + 0.1 * a.cos()), 3.2))
        .filter(|p| (*p - mid).len() < 2.7)
        .collect::<Vec<_>>();
    f.add(even(&band, cfg.pick(0.3, 0.45)), 0.05);
    let d = (l.r * v(0.0, -1.0, 0.68)).unit();
    let p = f.surface_point(o, d, 3.5).ok_or("no brow under the star")?;
    let (u, w, out) = frame(d, l.r.0[2]);
    f.add(Sphere(p, 0.55), 0.05);
    let c = p + out * 0.05;
    if cfg.fdm {
        f.add(Sphere(c, 0.8), 0.05); // a plain round gem: rays would print as a cross
    } else {
        for i in 0..8 {
            let a = TAU * i as f64 / 8.0 + FRAC_PI_2;
            let r = if i % 2 == 0 { 1.15 } else { 0.8 };
            f.add(Cone(c, c + (u * a.cos() + w * a.sin()) * r, 0.44, 0.28), 0.04);
        }
    }
    Ok(l.p(v(2.05, 0.1, 3.7))[2] - H)
}

/// Broad collar: rows of beads round the neck and a drop on the chest.
fn collar(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let c = seat(-0.05, -0.85, 7.45);
    let n = v(0.0, -0.38, 1.0).unit();
    let (u, w, _) = frame(n, UP);
    for (j, (dz, r)) in [(0.45, 0.4), (-0.2, 0.42), (-0.9, 0.46_f64)].into_iter().enumerate() {
        let o = c + n * dz;
        let mut row = (0..40)
            .map(|i| {
                let a = TAU * i as f64 / 40.0;
                let d = u * a.cos() + w * a.sin();
                f.surface_point(o, d, 3.4).unwrap_or(o + d * 1.9)
            })
            .collect::<Vec<_>>();
        row.push(row[0]);
        f.add(even(&row, cfg.pick(r * 0.8, 0.5)), 0.06);
        if !cfg.fdm {
            for p in row.iter().copied().skip(j % 2).step_by(2) {
                f.add(Sphere(p + (p - c).unit() * 0.12, r * 0.95), 0.03);
            }
        }
    }
    let p = f.surface_point(c - n * 1.5, v(0.0, -1.0, 0.0), 4.0).ok_or("no chest under the drop")?;
    f.add(both(Sphere(p - UP * 0.35, 0.72), Cone(p - UP * 0.2, p + UP * 0.8, 0.6, 0.35), 0.15), 0.05);
    f.add(Ring(p - UP * 0.35 + v(0.0, -0.25, 0.0), v(0.0, 1.0, 0.0), 0.72, cfg.pick(0.25, 0.32)), 0.04);
    Ok(())
}

/// Half-raised wing: long primaries fanned from the wrist, secondaries along the forearm, two rows of coverts.
fn wing(cfg: &Cfg, f: &mut Field, sx: f64) {
    let [sh, el, wr, tip] =
        [[1.3, 0.7, 6.4], [3.3, 2.6, 7.6], [4.6, 3.1, 10.6], [5.6, 3.6, 12.6]].map(|[x, y, z]| seat(x * sx, y, z));
    let n = (tip - sh).cross(v(sx, 0.35, -0.4)).unit(); // of the wing's plane; made to face forward
    let n = if n[1] < 0.0 { n } else { -n };
    let bones: Vec<Box<dyn Prim>> =
        vec![Box::new(Cone(sh, el, 1.25, 0.9)), Box::new(Cone(el, wr, 0.9, 0.75)), Box::new(Cone(wr, tip, 0.75, 0.55))];
    f.add(Union(bones, 0.4), 0.4);
    let th = cfg.pick(0.36, 0.5);
    let arm = |t: f64| if t < 0.55 { el + (wr - el) * (t / 0.55) } else { wr + (tip - wr) * ((t - 0.55) / 0.45) };
    let fan = |deg: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        v(sx * c * 0.93, 0.32 * c + 0.1, s).unit()
    };
    // each feather tilts a little, so that its edge lies over the next one
    let shingle = |d: V3| (n + n.cross(d) * (0.2 * sx)).unit();
    let m = cfg.choose(12, 8);
    for i in 0..m {
        // flight feathers: the innermost point down and out, the outermost up
        let t = i as f64 / (m - 1) as f64;
        let d = fan(-58.0 + 128.0 * t.powf(0.9));
        let ln = 4.0 + 3.3 * (PI * (0.1 + 0.58 * t)).sin();
        let b = arm(t) - d * 0.3 + n * (if i % 2 == 1 { 0.09 } else { -0.09 }) * cfg.pick(1.6, 1.0);
        f.add(feather(cfg, b, d, ln, cfg.pick(0.98, 1.25), shingle(d), th, 0.25), 0.03);
    }
    for (row, ln, m, o) in [(0.0, 2.9, cfg.choose(10, 6), 0.45), (1.0, 1.75, cfg.choose(9, 5), 0.72)] {
        // coverts, on both faces
        for i in 0..m {
            let t: f64 = (i as f64 + 0.4 * row) / (m as f64 - 0.4);
            let d = fan(-55.0 + 122.0 * t.powf(0.9));
            let b = arm(t.min(1.0)) - d * 0.25;
            for g in [1.0, -1.0] {
                let (p0, p1) = (b + n * g * o, b + d * ln + n * g * (o - 0.22));
                let lie = (p1 - p0).unit();
                let up = shingle(lie);
                let up = (up - lie * up.dot(lie)).unit();
                f.add(feather(cfg, p0, lie, ln, cfg.pick(0.74, 0.95), up, cfg.pick(0.35, 0.52), 0.0), 0.04);
            }
        }
    }
    // feathers of the shoulder, from the back to the elbow
    for i in 0..cfg.choose(4, 2) {
        let t = (i as f64 + 0.5) / cfg.choose(4, 2) as f64;
        let d = fan(-66.0 + 8.0 * t);
        let b = sh + (el - sh) * t + UP * 0.3;
        for g in [1.0, -1.0] {
            f.add(feather(cfg, b + n * g * (0.95 - 0.2 * t), d, 2.7, cfg.pick(0.72, 0.95), n, cfg.pick(0.34, 0.45), 0.0), 0.06);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let diam = 25.0;
    let (r, _, r_top) = base_dims(diam);
    let mut f = Field::new(on(-r, -r, -0.7), on(r, r, 27.0), cfg.vox(cfg.pick(0.115, 0.125)));
    floor(&mut f, r_top);
    book(cfg, &mut f, on(0.3, 1.0, 1.35), 7.0, [10.2, 8.6, 2.5]);
    book(cfg, &mut f, on(0.0, 0.9, 3.55), -13.0, [9.2, 7.9, 2.1]);
    book(cfg, &mut f, on(0.1, 0.7, 5.45), 4.0, [8.2, 7.6, 1.9]);
    bookmark(cfg, &mut f);
    armillary(cfg, &mut f);
    scroll(cfg, &mut f);
    mouse(cfg, &mut f);
    candle(cfg, &mut f);
    body(cfg, &mut f);
    for sx in [-1.0, 1.0] {
        wing(cfg, &mut f, sx);
    }
    let l = Local { c: seat(-0.25, -1.9, 10.0), r: rot(4.0, 11.0, -20.0), s: 1.32 };
    let crown = head(cfg, &mut f, l)?;
    collar(cfg, &mut f)?;
    lappets(cfg, &mut f, l);
    paw(cfg, &mut f, touch(), v(-0.75, -0.6, -0.1), (touch() - GLOBE).unit(), 1.08);
    let grow = cfg.pick(0.0, 0.03);
    f.map(|_, d| d - grow);
    figure(finish(cfg, f, diam)?, &[("crown", crown)])
}

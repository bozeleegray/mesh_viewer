//! Island Fortress (#1540), what the garrison lives and works with, besides `kits::isle` and `kits::isle_yard`: round-headed
//! windows with their dressing, buttresses, flags; winch, bolts with their rack, bucket, trestles, tableware, fire, spits, signal
//! flag. (Rust only)
//!
//! Parts of a wall are in the frame of a face: x along it, its outer surface at y = 0, the outside toward -Y.
use crate::geom::{linspace, v, V3};
use crate::kits::coast::egg;
use crate::kits::mountain::flag_joints;
use crate::kits::underdark::lathe;
use crate::kits::village::{at, bx, chain, cyl, cyl_x, diff, hull, prism, rod, sphere, torus, union};
use crate::kits::village_arch::arch_shape;
use crate::rng::Rng;
use crate::{Cfg, Manifold};

/// Cutters for the joints between flags at the height z, 0.6 mm inside the rectangle [x0, x1, y0, y1] and clear of `keep`.
pub fn flagstones(cfg: &Cfg, [x0, x1, y0, y1]: [f64; 4], z: f64, rng: &mut Rng, keep: &[Manifold]) -> Manifold {
    let joints = union(&flag_joints(cfg, x0, x1, y0, y1, z, rng, 5.5, keep));
    &joints ^ &bx(x0 + 0.6, x1 - 0.6, y0 + 0.6, y1 - 0.6, z - 2.0, z + 2.0)
}

/// Round-headed opening, w wide and h high from z0, through a wall `thick`: its dressing, 0.7 mm proud, and the cutter.
pub fn window(cfg: &Cfg, x: f64, z0: f64, w: f64, h: f64, thick: f64) -> [Manifold; 2] {
    let ring = arch_shape(cfg, "round", x, z0, w, h, -0.7, 0.6, 1.3, None);
    let sill = prism(&[[-1.1, z0 - 1.5], [0.6, z0 - 1.5], [0.6, z0], [-1.1, z0]], x - 0.5 * w - 1.7, x + 0.5 * w + 1.7);
    [&ring + &sill, arch_shape(cfg, "round", x, z0, w, h, -3.0, thick + 1.0, 0.0, None)]
}

/// Buttress about x, w wide, `p` proud, whose sloped head ends at the height `top`.
pub fn buttress(x: f64, w: f64, p: f64, z0: f64, top: f64) -> Manifold {
    prism(&[[-p, z0], [0.3, z0], [0.3, top], [0.0, top], [-p, top - 1.4 * p]], x - 0.5 * w, x + 0.5 * w)
}

/// Winch: its axle along X through the origin, `reach` long to either side, rope on a drum `l` long to either side, a crank at +X
/// that reaches 2.2 mm further.
pub fn winch(cfg: &Cfg, l: f64, reach: f64) -> Manifold {
    let s = cfg.seg(28);
    let t = cfg.pick(0.45, 0.6);
    let mut out = vec![cyl_x(0.0, 0.0, 1.2, -l, l, s), cyl_x(0.0, 0.0, 0.8, -reach, reach, s)];
    out.extend([-l, l].map(|x| cyl_x(0.0, 0.0, 2.0, x - 0.5, x + 0.5, s)));
    let n = ((2.0 * l - 1.4) / (1.7 * t)).floor().max(1.0) as usize;
    let turn = torus(1.3, t, cfg.seg(12), s).rotate(0.0, 90.0, 0.0);
    out.extend(linspace(0.7 - l + 0.5 * t, l - 0.7 - 0.5 * t, n).map(|x| turn.translate(x, 0.0, 0.0)));
    let x = reach - 0.4;
    out.push(chain(&[v(x, 0.0, 0.0), v(x, -1.8, 2.2), v(reach + 1.5, -1.8, 2.2)], &[0.7], s));
    union(&out)
}

/// Bolt of the ballista, `l` long, standing on its butt at the origin.
pub fn bolt(cfg: &Cfg, l: f64) -> Manifold {
    let t = cfg.pick(0.4, 0.6);
    union(&[
        cyl(0.0, 0.0, 0.0, cfg.pick(0.65, 0.75), l - 1.5, cfg.seg(20)),
        hull(&[bx(-1.1, 1.1, -0.55, 0.55, l - 3.0, l - 2.7), bx(-0.35, 0.35, -0.35, 0.35, l - 0.1, l)]),
        bx(-1.4, 1.4, -t, t, 0.6, 2.8),
        bx(-t, t, -1.4, 1.4, 0.6, 2.8),
    ])
}

/// Rack with n bolts on the inside of a wall whose face is y = 0, the room toward -Y; its foot at z = 0. 2.6 mm to a bolt, 3.2 mm
/// deep, 14.2 mm high.
pub fn bolt_rack(cfg: &Cfg, n: usize) -> Manifold {
    let half = 1.3 * n as f64 + 0.6;
    let mut out = vec![bx(-half, half, -3.2, 0.3, -0.2, 1.2), bx(-half, half, -2.7, 0.3, 8.0, 9.3)];
    out.extend([-half, half - 1.0].map(|x| bx(x, x + 1.0, -2.7, 0.3, 0.0, 10.4)));
    out.extend((0..n).map(|i| bolt(cfg, 13.2 - 0.8 * (i % 3) as f64).translate(2.6 * (i as f64 - 0.5 * (n - 1) as f64), -1.7, 1.0)));
    union(&out)
}

/// Bucket standing on the origin: 2.4 mm in radius, 4.2 mm high, its bail upright to 6.7 mm.
pub fn bucket(cfg: &Cfg) -> Manifold {
    let w = cfg.pick(0.7, 1.0);
    let r = cfg.pick(0.45, 0.6);
    let bail: Vec<V3> = linspace(0.0, 180.0, 9).map(|a: f64| v(2.1 * a.to_radians().cos(), 0.0, 3.7 + 2.5 * a.to_radians().sin())).collect();
    union(&[
        lathe(cfg, &[[0.0, 0.0], [1.7, 0.0], [2.3, 4.2], [2.3 - w, 4.2], [1.85 - w, 1.0], [0.0, 1.0]], 0.0, 0.0, 0.0, 36),
        lathe(cfg, &[[1.2, 0.7], [2.05, 0.7], [2.15, 1.5], [1.2, 1.5]], 0.0, 0.0, 0.0, 36),
        lathe(cfg, &[[2.3 - w, 3.0], [2.4, 3.0], [2.5, 3.8], [2.35 - w, 3.8]], 0.0, 0.0, 0.0, 36),
        chain(&bail, &[r], cfg.seg(12)),
    ])
}

/// Table or bench on trestles over [x0, x1, y0, y1], from the floor at z to z + h, its boards along the longer side.
pub fn trestle(cfg: &Cfg, [x0, x1, y0, y1]: [f64; 4], z: f64, h: f64) -> Manifold {
    let (l, d) = (x1 - x0, y1 - y0);
    if d > l {
        return trestle(cfg, [y0, y1, -x1, -x0], z, h).rotate(0.0, 0.0, 90.0);
    }
    let ym = 0.5 * (y0 + y1);
    let (top, g) = (z + h, cfg.pick(0.15, 0.25));
    let mut boards = bx(x0, x1, y0, y1, top - 1.4, top);
    let n = (d / 2.4).round() as usize;
    if n > 1 {
        let gaps: Vec<Manifold> = (1..n).map(|i| y0 + d * i as f64 / n as f64).map(|y| bx(x0 - 1.0, x1 + 1.0, y - g, y + g, top - 0.4, top + 1.0)).collect();
        boards = diff(&boards, &gaps);
    }
    let legs = if l > 24.0 { 3 } else { 2 };
    let mut out = vec![boards];
    for x in linspace(x0 + 2.2, x1 - 2.2, legs) {
        // the trestle is a board with a waist and a broad foot
        let w = [0.45 * d, 0.28 * d];
        for (a, b, za, zb) in [(w[0], w[1], z - 0.2, z + 0.45 * h), (w[1], w[0], z + 0.45 * h, top - 1.0)] {
            out.push(hull(&[bx(x - 0.7, x + 0.7, ym - a, ym + a, za, za + 0.4), bx(x - 0.7, x + 0.7, ym - b, ym + b, zb, zb + 0.4)]));
        }
    }
    union(&out)
}

/// Mug at p, its handle toward the angle a.
pub fn mug(cfg: &Cfg, p: V3, a: f64) -> Manifold {
    let s = cfg.seg(24);
    let mut out = vec![cyl(0.0, 0.0, -0.2, 0.95, 2.2, s), torus(cfg.pick(0.65, 0.7), cfg.pick(0.35, 0.5), 10, s).rotate(90.0, 0.0, 0.0).translate(cfg.pick(1.1, 1.05), 0.0, 1.0)];
    if !cfg.fdm {
        out[0] = &out[0] - &cyl(0.0, 0.0, 1.5, 0.55, 1.0, s);
        out.push(cyl(0.0, 0.0, 0.4, 1.05, 0.4, s));
    }
    at(&union(&out).rotate(0.0, 0.0, a), p)
}

/// Plate at p with a fish on it, whose head looks toward the angle a.
pub fn fish_plate(cfg: &Cfg, p: V3, a: f64) -> Manifold {
    let s = cfg.seg(28);
    let t = cfg.pick(0.35, 0.5);
    let fish = union(&[
        egg(cfg, v(0.2, 0.0, 0.7), v(1.35, 0.65, 0.55)),
        hull(&[egg(cfg, v(-0.9, 0.0, 0.7), v(0.35, t, t)), egg(cfg, v(-1.7, 0.6, 0.7), v(t, t, t)), egg(cfg, v(-1.7, -0.6, 0.7), v(t, t, t))]),
    ]);
    // a solid disc on FDM, because the rim of the plate is thinner than half a millimeter
    let plate = cfg.choose(vec![[2.2, 0.5], [2.0, 0.7], [1.5, 0.45], [0.0, 0.45]], vec![[2.1, 0.4], [2.1, 0.7], [0.0, 0.7]]);
    let plate = [vec![[0.0, -0.2], [1.5, -0.2]], plate].concat();
    at(&union(&[lathe(cfg, &plate, 0.0, 0.0, 0.0, s), fish]).rotate(0.0, 0.0, a), p)
}

/// Fire on the ground at the origin: split logs and tongues of flame, 3 mm to either side in X, up to `h` high.
pub fn fire(cfg: &Cfg, h: f64, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(16);
    let tip = cfg.pick(0.35, 0.5);
    let mut out = vec![
        rod(v(-2.8, -0.7, 0.6), v(2.6, 0.5, 0.7), 0.9, s),
        rod(v(-2.4, 0.9, 0.6), v(2.7, -0.6, 0.9), 0.85, s),
        rod(v(-0.5, -1.4, 1.0), v(0.4, 1.4, 1.2), 0.8, s),
    ];
    for x in [-1.9, -0.9, 0.1, 1.1, 2.0f64] {
        let top = h * (1.0 - 0.13 * x * x) * rng.uniform(0.85, 1.0);
        let (y, lean) = (rng.uniform(-0.5, 0.5), rng.uniform(-0.5, 0.5));
        out.push(chain(&[v(x, y, 1.0), v(x + lean, y, 0.35 * top), v(x - 0.3 * lean, y, 0.7 * top), v(x + 0.7 * lean, y, top)], &[1.0, 0.95, 0.6, tip], s));
    }
    union(&out)
}

/// Flag that hangs under a yard along X at z = 0, from x0 to x1, its lower edge rising outward at 45 degrees from the mast at x = 0:
/// so it prints without supports and carries the yard. Folds of 0.6 mm to either side.
pub fn flag(cfg: &Cfg, x0: f64, x1: f64, drop: f64) -> Manifold {
    let t = cfg.pick(0.45, 0.6);
    let n = 12;
    let slat = |x: f64| {
        let y = 0.6 * (1.1 * x).sin();
        bx(x - 0.05, x + 0.05, y - t, y + t, (x.abs() - drop).min(-1.0), 0.0)
    };
    let xs: Vec<f64> = linspace(x0, x1, n + 1).collect();
    union(&xs.windows(2).map(|w| hull(&[slat(w[0]), slat(w[1])])).collect::<Vec<_>>())
}

/// Roasting spit through (0, 0, z) along X, w long, on it a joint of meat (0), two birds (1) or a row of fish (2).
pub fn spit(cfg: &Cfg, w: f64, z: f64, load: usize) -> Manifold {
    let s = cfg.seg(20);
    let e = |x: f64, y: f64, dz: f64, r: [f64; 3]| egg(cfg, v(x, y, z + dz), V3(r));
    let t = cfg.pick(0.45, 0.5);
    let mut out = vec![cyl_x(0.0, z, cfg.pick(0.5, 0.65), -0.5 * w, 0.5 * w, s)];
    match load {
        0 => out.extend([
            hull(&[e(-1.0, 0.0, 0.0, [1.9, 1.9, 1.9]), e(1.4, 0.0, 0.0, [1.3, 1.3, 1.3])]),
            rod(v(1.6, 0.0, z), v(3.4, -0.5, z + 0.5), 0.6, s),
            at(&sphere(0.85, s), v(3.5, -0.5, z + 0.7)),
        ]),
        1 => out.extend([-1.9, 1.9].into_iter().flat_map(|x| {
            [
                e(x, 0.0, 0.0, [1.5, 1.35, 1.35]),
                rod(v(x - 0.4, -0.8, z + 0.4), v(x - 1.0, -2.0, z + 0.9), 0.55, s),
                rod(v(x + 0.4, -0.8, z + 0.4), v(x + 1.0, -2.0, z + 0.9), 0.55, s),
            ]
        })),
        _ => out.extend([-2.6, 0.0, 2.6].into_iter().flat_map(|x| {
            [
                e(x, 0.0, 0.3, [0.75, 1.0, 2.0]),
                hull(&[e(x, 0.0, -1.2, [t, t, t]), e(x, -0.8, -2.5, [t, 0.4, 0.4]), e(x, 0.8, -2.5, [t, 0.4, 0.4])]),
            ]
        })),
    }
    union(&out)
}

/// For the test of a building: each piece is one body, and no piece cuts into another.
#[cfg(test)]
pub fn check_pieces(built: crate::Built) {
    for (name, m) in &built.pieces {
        let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
        assert_eq!(bodies, 1, "{name}: loose parts");
    }
    let pieces: Vec<_> = built.pieces.iter().map(|(name, m)| (*name, m)).collect();
    let shared = crate::check::overlaps(&pieces);
    assert!(shared.is_empty(), "{shared:?}");
}

/// For the test of a room: things may stand on each other, but none is stuck in another.
#[cfg(test)]
pub fn assert_apart(things: &[Manifold]) {
    for (i, a) in things.iter().enumerate() {
        for (j, b) in things[..i].iter().enumerate() {
            let m = a ^ b;
            let q = crate::kits::village::bounds(&m);
            assert!(m.is_empty() || (0..3).any(|k| q[k + 3] - q[k] < 0.35), "{j} and {i} share {q:.2?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::isle_yard::ashlar_box;
    use crate::kits::village::bounds;

    fn bodies(m: &Manifold) -> usize {
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// Every part is one body and stays within the room its description gives.
    #[test]
    fn parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1552);
            let o = V3::splat(0.0);
            for (name, m, hi) in [
                ("winch", winch(cfg, 2.0, 4.0), [6.3, 2.01, 3.0]),
                ("bolt", bolt(cfg, 12.0), [1.5, 1.5, 12.01]),
                ("rack", bolt_rack(cfg, 5), [7.2, 0.31, 14.21]),
                ("bucket", bucket(cfg), [2.71, 2.6, 6.9]),
                ("table", trestle(cfg, [-15.0, 15.0, -3.5, 3.5], 0.0, 11.0), [15.01, 3.51, 11.01]),
                ("bench", trestle(cfg, [-1.4, 1.4, -8.0, 8.0], 0.0, 6.0), [1.41, 8.01, 6.01]),
                ("mug", mug(cfg, o, 0.0), [2.3, 1.1, 2.3]),
                ("plate", fish_plate(cfg, o, 0.0), [2.3, 2.3, 1.4]),
                ("fire", fire(cfg, 6.0, rng), [3.8, 2.4, 6.6]),
                ("flag", flag(cfg, 0.0, 11.0, 12.0), [11.1, 1.3, 0.01]),
                ("joint", spit(cfg, 11.0, 0.0, 0), [5.6, 2.0, 2.1]),
                ("birds", spit(cfg, 11.0, 0.0, 1), [5.6, 1.5, 1.7]),
                ("fish", spit(cfg, 11.0, 0.0, 2), [5.6, 1.5, 2.5]),
            ] {
                assert_eq!(bodies(&m), 1, "{name}, fdm {fdm}");
                let b = bounds(&m);
                assert!(b[3] < hi[0] && b[4] < hi[1] && b[5] < hi[2], "{name}, fdm {fdm}: {b:.2?}");
            }
        }
    }

    /// A wall with its joints, a dressed window and a buttress is one body with a hole through it.
    #[test]
    fn dressed_wall() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(3);
            let [frame, cut] = window(cfg, 4.0, 15.0, 5.0, 13.0, 2.4);
            let walls = &(&bx(-20.0, 20.0, 0.0, 30.0, 0.0, 35.0) - &bx(-17.6, 17.6, 2.4, 27.6, 3.0, 40.0)) - &ashlar_box(cfg, [-20.0, 20.0, 0.0, 30.0], false, 8, rng);
            let m = diff(&union(&[walls, frame, buttress(-8.0, 3.0, 1.7, 0.0, 31.0)]), &[cut, flagstones(cfg, [-17.6, 17.6, 2.4, 27.6], 3.0, rng, &[])]);
            assert_eq!(bodies(&m), 1);
            assert!((&m ^ &bx(3.9, 4.1, -5.0, 5.0, 20.0, 20.2)).is_empty());
        }
    }
}

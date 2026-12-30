//! Clockwork Artificer Town (#1603): cobbled street with rails, brick joints, gears that mesh, riveted plates, portholes, pipes,
//! valves, gauges, clock dials, boilers, wind-up chicks, a hen and a weathercock. (Rust only)
//!
//! Parts of a wall are face-local, as in `kits::infernal::outer`: x along the face, the wall face at y = 0, -Y out of the wall.
//! They reach `SINK` into the wall, which closes the brick joints behind them.
use crate::geom::{v, V3};
use crate::kits::folk::Local;
use crate::kits::underdark::{ball, lathe, rock};
use crate::kits::village::{arange, bevel_plate, bx, chain, cyl, cyl_y, cylinder, diff, hull, rod, section, sphere, torus, union, G};
use crate::rng::Rng;
use crate::sdf::{add, sub, RoundCone};
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// Top of the street.
pub const GROUND: f64 = 2.0;
/// How far parts of a wall reach into it; more than the depth of the brick joints.
pub const SINK: f64 = 0.5;

/// Polygon (x, z) as a plate that stands between y0 and y1.
pub fn upright(poly: &[[f64; 2]], y0: f64, y1: f64) -> Manifold {
    Manifold::extrude(&section(poly), y1 - y0).rotate(90.0, 0.0, 0.0).translate(0.0, y1, 0.0)
}

/// Street of nx x ny squares, paved with setts in rows along X. `rails`: the y of each rail; they run from edge to edge, with a
/// groove for the wheel flanges on the side of the next rail. No joint is cut in the boxes `keep` [(x0, x1, y0, y1)].
pub fn street(cfg: &Cfg, nx: f64, ny: f64, rails: &[f64], keep: &[[f64; 4]], rng: &mut Rng) -> Manifold {
    let [hx, hy] = [nx, ny].map(|n| n * G / 2.0 - 0.2);
    let (l, w, g, d) = (cfg.pick(3.4, 4.6), cfg.pick(2.5, 3.4), cfg.pick(0.2, 0.28), 0.35);
    let (ex, ey) = (hx - 0.9, hy - 0.9);
    let mut cuts = Vec::new();
    for (i, y) in arange(-ey, ey, w).into_iter().enumerate() {
        let y1 = (y + w).min(ey);
        if i > 0 {
            cuts.push(bx(-ex, ex, y - g, y + g, GROUND - d, GROUND + 1.0));
        }
        let first = -ex + l * if i % 2 == 0 { 0.5 } else { 1.0 };
        let xs: Vec<f64> = arange(first, ex - 0.8, l).into_iter().map(|x| x + rng.uniform(-0.25, 0.25)).collect();
        cuts.extend(xs.iter().map(|x| bx(x - g, x + g, y, y1, GROUND - d, GROUND + 1.0)));
        // some setts have sunk
        for p in xs.windows(2) {
            if rng.uniform(0.0, 1.0) < 0.16 {
                cuts.push(bx(p[0], p[1], y, y1, GROUND - 0.18, GROUND + 1.0));
            }
        }
    }
    let mut clear: Vec<Manifold> = keep.iter().map(|k| bx(k[0], k[1], k[2], k[3], 0.0, 9.0)).collect();
    clear.extend(rails.iter().map(|y| bx(-hx, hx, y - 1.9, y + 1.9, 0.0, 9.0)));
    let plate = &bevel_plate(-hx, hx, -hy, hy, GROUND, 0.6) - &diff(&union(&cuts), &clear);
    let mid = rails.iter().sum::<f64>() / rails.len().max(1) as f64;
    let mut iron = Vec::new();
    let mut flange = Vec::new();
    for &y in rails {
        iron.push(bx(-hx, hx, y - 0.6, y + 0.6, GROUND - 0.6, GROUND + 0.6));
        let s = if y < mid { 1.0 } else { -1.0 };
        let (a, b) = (y + 0.6 * s, y + 1.5 * s);
        flange.push(bx(-hx - 1.0, hx + 1.0, a.min(b), a.max(b), GROUND - 0.5, GROUND + 1.0));
    }
    union(&[vec![diff(&plate, &flange)], iron].concat())
}

/// Cutter for the joints of a brick face l long between two heights, in running bond, 0.35 deep; a course is `course` high.
/// The bed joints depend only on the height, so that they meet at the corners.
pub fn brick_joints(cfg: &Cfg, l: f64, z0: f64, z1: f64) -> Manifold {
    let (len, course, g) = (cfg.pick(4.8, 6.4), cfg.pick(2.2, 3.0), cfg.pick(0.17, 0.25));
    let e = l / 2.0;
    let mut cuts = Vec::new();
    let mut i = (z0 / course).floor();
    while i * course < z1 {
        let [a, b] = [i, i + 1.0].map(|k| (k * course).clamp(z0, z1));
        if a > z0 {
            cuts.push(bx(-e - 1.0, e + 1.0, -1.0, 0.35, a - g, a + g));
        }
        let shift = if i.rem_euclid(2.0) < 0.5 { 0.0 } else { len / 2.0 };
        let n = (e / len).ceil();
        cuts.extend(arange(-n * len + shift, e - 0.7, len).into_iter().filter(|x| *x > -e + 0.7).map(|x| bx(x - g, x + g, -1.0, 0.35, a, b)));
        i += 1.0;
    }
    union(&cuts)
}

/// Spur gear on a wall: its middle (x, z), its number of teeth, the direction of one tooth (degrees from +X toward +Z). The
/// pitch radius is half the number of teeth, so that all gears of the town mesh.
#[derive(Clone, Copy)]
pub struct Gear {
    pub c: [f64; 2],
    pub n: usize,
    pub a: f64,
}

impl Gear {
    pub fn r(&self) -> f64 {
        self.n as f64 / 2.0
    }

    /// Radius over the tips of the teeth.
    pub fn tip(&self) -> f64 {
        self.r() + 0.8
    }

    /// The next gear of a train, n teeth, in the direction `ang` from this one: its teeth stand in the gaps of this one.
    /// `gap`: room between the two pitch circles (0.4; 0.6 if the two belong to pieces that are taken apart).
    pub fn next(&self, ang: f64, n: usize, gap: f64) -> Gear {
        let d = self.r() + n as f64 / 2.0 + gap;
        let t = ang.to_radians();
        // the tooth at `a` lies this far beyond the line of centers, along the pitch circle; the other gear turns against it
        let s = (self.a - ang).to_radians() * self.r();
        let a = t + PI - s / (n as f64 / 2.0) - PI / n as f64;
        Gear { c: [self.c[0] + d * t.cos(), self.c[1] + d * t.sin()], n, a: a.to_degrees().rem_euclid(360.0) }
    }

    fn outline(&self) -> Vec<[f64; 2]> {
        let r = self.r();
        let mut p = Vec::new();
        for k in 0..self.n {
            let mid = self.a.to_radians() + 2.0 * PI * k as f64 / self.n as f64;
            for (q, half) in [(r - 1.0, -0.85), (r, -0.71), (r + 0.8, -0.5), (r + 0.8, 0.5), (r, 0.71), (r - 1.0, 0.85)] {
                let t = mid + half / q;
                p.push([self.c[0] + q * t.cos(), self.c[1] + q * t.sin()]);
            }
        }
        p
    }

    /// The gear, t thick in front of the wall: a hub with its axle, and from 10 teeth on a sunken web with spokes.
    pub fn solid(&self, cfg: &Cfg, t: f64) -> Manifold {
        let ([x, z], r) = (self.c, self.r());
        let mut m = upright(&self.outline(), -t, SINK);
        if self.n >= 10 {
            let (ri, ro, w) = (1.7, r - 2.1, cfg.pick(0.6, 0.7));
            let web = &cyl_y(x, z, ro, -t - 1.0, -t + 0.7, cfg.seg(64)) - &cyl_y(x, z, ri, -t - 2.0, 1.0, cfg.seg(32));
            let spokes = if self.n >= 14 { 6 } else { 4 };
            let arms: Vec<Manifold> = (0..spokes)
                .map(|k| {
                    bx(0.0, r - 1.6, -t - 2.0, 1.0, -w, w).rotate(0.0, -self.a - 360.0 * k as f64 / spokes as f64, 0.0).translate(x, 0.0, z)
                })
                .collect();
            m = &m - &diff(&web, &arms);
        }
        union(&[m, cyl_y(x, z, 1.35, -t - 0.5, 0.0, cfg.seg(32)), rivet(cfg, x, -t - 0.4, z, 0.7)])
    }
}

/// Round head of a rivet on a face at y.
pub fn rivet(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    ball(cfg, x, y, z, r, [1.0, 0.8, 1.0], 16)
}

/// Riveted plate on a wall.
pub fn plate(cfg: &Cfg, x0: f64, x1: f64, z0: f64, z1: f64) -> Manifold {
    let (p, r, e) = (0.5, cfg.pick(0.42, 0.55), 0.85);
    let mut out = vec![bx(x0, x1, -p, SINK, z0, z1)];
    let along = |a: f64, b: f64| {
        let n = ((b - a - 2.0 * e) / cfg.pick(2.8, 3.8)).round().max(1.0) as usize;
        (0..=n).map(move |i| a + e + (b - a - 2.0 * e) * i as f64 / n as f64).collect::<Vec<f64>>()
    };
    let (xs, zs) = (along(x0, x1), along(z0, z1));
    if z1 - z0 < 2.6 {
        out.extend(xs.iter().map(|x| rivet(cfg, *x, -p, (z0 + z1) / 2.0, r)));
    } else if x1 - x0 < 2.6 {
        out.extend(zs.iter().map(|z| rivet(cfg, (x0 + x1) / 2.0, -p, *z, r)));
    } else {
        for (i, x) in xs.iter().enumerate() {
            for (j, z) in zs.iter().enumerate() {
                if i == 0 || i == xs.len() - 1 || j == 0 || j == zs.len() - 1 {
                    out.push(rivet(cfg, *x, -p, *z, r));
                }
            }
        }
    }
    union(&out)
}

/// Round window of radius r in a wall t thick: [riveted frame, cutter, cross of the glazing bars].
pub fn porthole(cfg: &Cfg, x: f64, z: f64, r: f64, t: f64) -> [Manifold; 3] {
    let seg = cfg.seg(64);
    let mut frame = vec![cyl_y(x, z, r + 1.5, -0.8, SINK, seg)];
    frame.extend((0..8).map(|k| (PI * (k as f64 + 0.5) / 4.0).sin_cos()).map(|(s, c)| {
        rivet(cfg, x + (r + 0.75) * c, -0.8, z + (r + 0.75) * s, cfg.pick(0.4, 0.5))
    }));
    let b = cfg.pick(0.45, 0.6);
    let bars = union(&[bx(x - b, x + b, 0.7, 0.7 + 2.0 * b, z - r - 0.4, z + r + 0.4), bx(x - r - 0.4, x + r + 0.4, 0.7, 0.7 + 2.0 * b, z - b, z + b)]);
    [union(&frame), cyl_y(x, z, r, -3.0, t + 3.0, seg), bars]
}

/// Pipe through the points with round elbows. `flanges`: (which stretch, where on it from 0 to 1).
pub fn pipe(cfg: &Cfg, pts: &[V3], r: f64, flanges: &[(usize, f64)]) -> Manifold {
    let mut out = vec![chain(pts, &[r], cfg.seg(24))];
    for &(i, t) in flanges {
        let (a, b) = (pts[i], pts[i + 1]);
        let (p, d) = (a.lerp(b, t), (b - a).unit() * 0.5);
        out.push(rod(p - d, p + d, r + 0.6, cfg.seg(32)));
    }
    union(&out)
}

/// Hand wheel of a valve, r wide, in front of the point p, with its stem back to p; face-local.
pub fn valve(cfg: &Cfg, p: V3, r: f64, reach: f64) -> Manifold {
    let c = cfg.pick(0.45, 0.55);
    let y = p[1] - reach;
    let wheel = torus(r, c, 12, cfg.seg(32)).rotate(90.0, 0.0, 0.0);
    let spokes = [bx(-r, r, -c * 0.8, c * 0.8, -c, c), bx(-c, c, -c * 0.8, c * 0.8, -r, r)];
    let wheel = union(&[vec![wheel], spokes.to_vec()].concat()).rotate(0.0, 20.0, 0.0).translate(p[0], y, p[2]);
    union(&[wheel, cyl_y(p[0], p[2], cfg.pick(0.7, 0.8), y - 0.7, p[1], cfg.seg(20))])
}

/// Pressure gauge of radius r whose back stands at y: rim, ticks on three quarters of the dial, a needle at `ang` (degrees
/// from +X toward +Z).
pub fn gauge(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, ang: f64) -> Manifold {
    let seg = cfg.seg(40);
    let rim = cfg.pick(0.5, 0.7);
    let case = &cyl_y(x, z, r, y - 1.4, y + SINK, seg) - &cyl_y(x, z, r - rim, y - 3.0, y - 1.0, seg);
    let w = cfg.pick(0.3, 0.5);
    let hand = |a: f64, r0: f64, r1: f64, w: f64| bx(r0, r1, y - 1.35, y - 0.9, -w, w).rotate(0.0, -a, 0.0).translate(x, 0.0, z);
    let mut out = vec![case, hand(ang, -0.2 * r, r - rim - 0.3, w), cyl_y(x, z, 0.65, y - 1.5, y - 0.9, 16)];
    if !cfg.fdm {
        out.extend((0..7).map(|k| hand(-45.0 + 45.0 * k as f64, r - rim - 0.55, r - 0.2, 0.3)));
    }
    union(&out)
}

/// Clock dial of radius r on a wall: riveted rim, twelve marks, two hands (degrees from +X toward +Z), the axle.
pub fn dial(cfg: &Cfg, x: f64, z: f64, r: f64, hands: [f64; 2]) -> Manifold {
    let seg = cfg.seg(96);
    let face = &cyl_y(x, z, r, -1.4, SINK, seg) - &cyl_y(x, z, r - 1.1, -3.0, -0.7, seg);
    let bar = |a: f64, r0: f64, r1: f64, w: f64, y: f64| bx(r0, r1, y, -0.6, -w, w).rotate(0.0, -a, 0.0).translate(x, 0.0, z);
    let w = cfg.pick(0.32, 0.5);
    let mut out = vec![face, bar(hands[0], -0.8, 0.5 * r, 1.4 * w, -1.5), bar(hands[1], -1.1, 0.72 * r, w, -1.5), cyl_y(x, z, 0.9, -1.8, -0.5, 24)];
    out.extend((0..12).map(|k| bar(30.0 * k as f64, r - if k % 3 == 0 { 2.4 } else { 1.9 }, r - 0.9, if k % 3 == 0 { 1.3 * w } else { w }, -1.1)));
    out.extend((0..12).map(|k| (PI * (k as f64 + 0.5) / 6.0).sin_cos()).map(|(s, c)| {
        rivet(cfg, x + (r - 0.55) * c, -1.4, z + (r - 0.55) * s, cfg.pick(0.36, 0.5))
    }));
    union(&out)
}

/// Boiler that stands on z, h to the foot of its dome, with rivet bands and a fire door toward `ang` (degrees from -Y toward
/// +X). Its foot reaches 0.5 into the ground.
pub fn boiler(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, ang: f64) -> Manifold {
    let mut p = vec![[0.0, -0.5], [r + 0.5, -0.5], [r + 0.5, 0.9], [r, 1.4], [r, h]];
    p.extend((1..=10).map(|k| 0.5 * PI * k as f64 / 10.0).map(|t| [r * t.cos(), h + 0.6 * r * t.sin()]));
    let mut out = vec![lathe(cfg, &p, 0.0, 0.0, 0.0, 64)];
    let n = (2.0 * PI * r / cfg.pick(2.2, 3.0)).round() as usize;
    for zb in [0.52 * h, h - 0.6] {
        out.push(lathe(cfg, &[[0.0, zb - 1.2], [r - 0.1, zb - 1.2], [r + 0.45, zb - 0.6], [r + 0.45, zb + 0.6], [0.0, zb + 0.6]], 0.0, 0.0, 0.0, 64));
        out.extend((0..n).map(|k| rivet(cfg, 0.0, -r - 0.45, zb, cfg.pick(0.38, 0.5)).rotate(0.0, 0.0, 360.0 * k as f64 / n as f64)));
    }
    // fire door: a frame, and slots that open upward like a gable
    let (w, z0, z1) = (0.62 * r, 2.2, 0.52 * h - 2.6);
    let frame = hull(&[bx(-w, w, -r - 0.4, 0.0, z0, z1), bx(-w, w, -0.7 * r, 0.0, z0 - 0.9, z1)]);
    let slot = |x: f64| hull(&[bx(x - 0.4, x + 0.4, -r - 2.0, -r + 0.5, z0 + 0.9, z1 - 1.3), bx(x - 0.05, x + 0.05, -r - 2.0, -r + 0.5, z0 + 0.9, z1 - 0.8)]);
    let m = diff(&union(&[out, vec![frame]].concat()), &[slot(-0.42 * w), slot(0.42 * w)]);
    m.rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Key of a clockwork toy: its stem runs from p along +Y, the bow is a flat figure of eight.
pub fn wind_key(cfg: &Cfg, p: V3) -> Manifold {
    let (r, t) = (1.05, cfg.pick(0.45, 0.55));
    let mut bow = vec![rod(v(0.0, -0.3, 0.0), v(0.0, 1.5, 0.0), cfg.pick(0.5, 0.6), 16)];
    bow.extend([-0.95, 0.95].map(|x| cyl_y(x, 0.0, r, 1.5 - t, 1.5 + t, cfg.seg(24))));
    let m = union(&bow);
    let m = if cfg.fdm { m } else { diff(&m, &[-1.05, 1.05].map(|x| cyl_y(x, 0.0, 0.42, 0.0, 3.0, 16))) };
    m.translate(p[0], p[1], p[2])
}

/// Clockwork chick that waddles toward -Y, 6.4 tall, standing on the origin; the key is in its back. `done` false: still in the
/// works, an open shell with the gear and the spring post in it.
pub fn chick(cfg: &Cfg, done: bool) -> Manifold {
    let r = 2.0;
    let mut feet = vec![ball(cfg, 0.0, 0.0, 2.5, r, [1.0; 3], 40), cyl(0.0, 0.0, 0.3, 1.0, 1.2, cfg.seg(24))];
    feet.extend([-0.85, 0.85].map(|x| cyl(x, -0.35, -0.3, 1.05, 0.95, cfg.seg(24))));
    let body = union(&feet);
    if !done {
        let open = bx(-3.0, 3.0, -3.0, 3.0, 2.8, 6.0);
        let works = Gear { c: [0.0, 0.0], n: 8, a: 0.0 }.solid(cfg, 1.0).rotate(-90.0, 0.0, 0.0).scale(0.4, 0.4, 0.7);
        let bowl = &(&body - &open) - &cyl(0.0, 0.0, 2.3, r - cfg.pick(0.65, 0.8), 2.0, cfg.seg(32));
        return union(&[bowl, works.translate(0.0, 0.0, 2.45), cyl(0.0, 0.0, 2.0, cfg.pick(0.45, 0.55), 2.7, 16)]);
    }
    let mut out = vec![
        body,
        torus(r, cfg.pick(0.3, 0.4), 12, cfg.seg(40)).translate(0.0, 0.0, 2.5),
        ball(cfg, 0.0, -0.75, 4.9, 1.45, [1.0; 3], 32),
        // beak
        cylinder(1.3, 0.7, cfg.pick(0.25, 0.4), 16).rotate(90.0, 0.0, 0.0).translate(0.0, -1.9, 4.75),
        ball(cfg, 0.0, -0.6, 6.3, cfg.pick(0.45, 0.55), [1.0; 3], 16),
        wind_key(cfg, v(0.0, r - 0.2, 2.9)),
    ];
    for s in [-1.0, 1.0] {
        out.push(sphere(cfg.pick(0.36, 0.5), 16).translate(0.72 * s, -1.85, 5.3));
        // wing: a riveted leaf of tin
        out.push(ball(cfg, 1.75 * s, 0.2, 2.9, 1.15, [0.45, 1.2, 0.8], 24));
    }
    union(&out)
}

/// Hen on the origin, her breast toward -Y and her head raised, about 7 long.
pub fn hen(cfg: &Cfg, l: &Local) -> Manifold {
    let cone = |a: [f64; 3], b: [f64; 3], ra: f64, rb: f64| RoundCone(l.p(a[0], a[1], a[2]), l.p(b[0], b[1], b[2]), ra * l.s, rb * l.s);
    let thin = cfg.pick(0.35, 0.5);
    let mut o = vec![
        add(l.ell([0.0, 0.3, 1.8], [2.0, 2.7, 1.8]), 0.0),
        add(l.sphere([0.0, -1.5, 2.2], 1.5), 0.6),
        add(cone([0.0, -1.7, 2.6], [0.0, -2.1, 4.6], 1.2, 0.75), 0.5),
        add(l.sphere([0.0, -2.2, 5.0], 0.95), 0.2),
        // tail, a fan of three
        add(cone([0.0, 2.0, 2.4], [0.0, 3.7, 4.6], 1.1, 0.6), 0.4),
        add(cone([0.35, 2.0, 2.2], [0.75, 3.9, 3.8], 0.9, 0.55), 0.2),
        add(cone([-0.35, 2.0, 2.2], [-0.75, 3.9, 3.8], 0.9, 0.55), 0.2),
        // beak, wattle, comb
        add(cone([0.0, -2.9, 5.0], [0.0, -3.7, 4.85], 0.45, thin * 0.8), 0.1),
        add(cone([0.0, -2.85, 4.5], [0.0, -2.8, 4.1], thin, thin), 0.1),
        add(l.sphere([0.0, -2.75, 5.95], 1.1 * thin), 0.1),
        add(l.sphere([0.0, -2.15, 6.15], 1.3 * thin), 0.1),
        add(l.sphere([0.0, -1.55, 5.95], 1.1 * thin), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([1.75 * s, 0.5, 2.1], [0.65, 1.9, 1.15]), 0.1));
        if !cfg.fdm {
            // two rows of feathers on the wing, and the eye
            o.push(sub(cone([2.4 * s, -0.2, 2.2], [2.3 * s, 1.9, 2.5], 0.16, 0.16), 0.05));
            o.push(sub(cone([2.35 * s, 0.1, 1.6], [2.2 * s, 2.0, 1.9], 0.16, 0.16), 0.05));
        }
        o.push(add(l.sphere([0.72 * s, -2.75, 5.2], cfg.pick(0.27, 0.36)), 0.02));
    }
    rock(cfg, &o, 0.16)
}

/// Brass weathercock on its arrow, looking toward +X; the arrow lies on the origin and reaches from x = -7 to 7.4. The flank is
/// a gear.
pub fn weathercock(cfg: &Cfg) -> Manifold {
    let t = cfg.pick(0.65, 0.75);
    let cock = [
        [-0.9, -0.2],
        [0.9, -0.2],
        [1.0, 1.9],
        [2.6, 2.8],
        [3.6, 4.3],
        [3.6, 6.9],
        [5.1, 7.2],
        [5.1, 7.9],
        [4.1, 8.5],
        [3.6, 9.2],
        [2.5, 9.5],
        [1.6, 9.0],
        [1.2, 7.0],
        [0.4, 5.7],
        [-1.4, 5.4],
        [-2.4, 6.5],
        [-2.9, 8.5],
        [-4.2, 9.5],
        [-5.8, 8.7],
        [-6.3, 6.9],
        [-6.0, 4.8],
        [-4.8, 4.8],
        [-4.2, 4.0],
        [-3.0, 2.6],
        [-1.0, 1.9],
    ];
    let mut out = vec![upright(&cock, -t, t)];
    // comb and wattle
    out.extend([[1.8, 9.5, 0.75], [2.8, 9.9, 0.8], [3.7, 9.4, 0.7], [3.9, 6.5, 0.7]].map(|[x, z, r]| cyl_y(x, z, r, -t, t, cfg.seg(20))));
    let gear = Gear { c: [0.0, 0.0], n: 8, a: 22.5 }.solid(cfg, 1.0).scale(0.42, 0.7, 0.42);
    out.push(gear.translate(0.9, -t, 4.1));
    out.push(gear.rotate(0.0, 0.0, 180.0).translate(0.9, t, 4.1));
    out.extend([-t, t].map(|y| rivet(cfg, 3.4, y, 8.0, cfg.pick(0.42, 0.5))));
    // arrow
    let r = cfg.pick(0.7, 0.8);
    out.push(rod(v(-6.4, 0.0, 0.0), v(5.6, 0.0, 0.0), r, 20));
    out.push(cylinder(2.4, 1.5, cfg.pick(0.3, 0.5), 24).rotate(0.0, 90.0, 0.0).translate(5.0, 0.0, 0.0));
    out.push(upright(&[[-7.0, -1.5], [-4.6, -1.5], [-3.8, 0.0], [-4.6, 1.5], [-7.0, 1.5], [-6.2, 0.0]], -t, t));
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::rot;
    use crate::kits::village::bounds;

    /// Each part is one closed body within the expected box, at both print targets.
    #[test]
    fn parts_are_one_body() {
        let mut wrong = Vec::new();
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1603);
            let wall = bx(-10.0, 10.0, 0.0, 2.4, 0.0, 24.0);
            let brick = &wall - &brick_joints(cfg, 20.0, 0.0, 24.0);
            assert!(brick.volume() < wall.volume() - 30.0 && brick.volume() > 0.85 * wall.volume());
            let [frame, cut, bars] = porthole(cfg, 0.0, 12.0, 4.0, 2.4);
            let window = &diff(&union(&[brick.clone(), frame]), &[cut]) + &bars;
            let pts = [v(0.0, 0.0, 0.0), v(0.0, 0.0, 9.0), v(6.0, 0.0, 9.0)];
            let parts = [
                ("street", street(cfg, 2.0, 2.0, &[-23.0, -17.4], &[[-19.0, 19.0, -11.0, 21.0]], rng), [-25.2, -25.2, 0.0], [25.2, 25.2, 2.6]),
                ("brick", brick, [-10.0, 0.0, 0.0], [10.0, 2.4, 24.0]),
                ("porthole", window, [-10.0, -1.3, 0.0], [10.0, 2.4, 24.0]),
                ("gear", Gear { c: [1.0, 2.0], n: 14, a: 10.0 }.solid(cfg, 1.8), [-6.8, -2.9, -5.8], [8.8, 0.5, 9.8]),
                ("plate", plate(cfg, 0.0, 9.0, 0.0, 6.0), [0.0, -1.0, 0.0], [9.0, 0.5, 6.0]),
                ("pipe", pipe(cfg, &pts, 1.0, &[(0, 0.4), (1, 0.6)]), [-1.6, -1.6, -1.0], [7.0, 1.6, 10.6]),
                ("valve", valve(cfg, v(0.0, 0.0, 0.0), 2.0, 1.6), [-2.6, -2.4, -2.6], [2.6, 0.0, 2.6]),
                ("gauge", gauge(cfg, 0.0, 0.0, 0.0, 2.4, 60.0), [-2.4, -1.6, -2.4], [2.4, 0.5, 2.4]),
                ("dial", dial(cfg, 0.0, 0.0, 6.5, [150.0, 60.0]), [-6.5, -1.9, -6.5], [6.5, 0.5, 6.5]),
                ("boiler", boiler(cfg, 0.0, 0.0, 0.0, 3.8, 22.0, 0.0), [-4.7, -4.7, -0.5], [4.7, 4.7, 24.4]),
                ("chick", chick(cfg, true), [-2.4, -3.3, -0.3], [2.4, 4.0, 6.9]),
                ("half chick", chick(cfg, false), [-2.1, -2.1, -0.3], [2.1, 2.1, 4.8]),
                ("hen", hen(cfg, &Local(v(0.0, 0.0, 0.0), rot(0.0, 0.0, 0.0), 1.0)), [-2.6, -4.3, -0.3], [2.6, 4.7, 7.0]),
                ("weathercock", weathercock(cfg), [-7.1, -2.2, -1.6], [7.5, 2.2, 10.8]),
            ];
            for (name, m, low, high) in parts {
                m.status().unwrap();
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                let b = bounds(&m);
                if bodies != 1 || !(0..3).all(|i| b[i] > low[i] - 0.02 && b[i + 3] < high[i] + 0.02) {
                    wrong.push(format!("{name}, fdm {fdm}: {bodies} bodies, {b:.2?}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The teeth of a train stand in each other's gaps without touching, and a gear on a roof lifts off the one below it.
    #[test]
    fn gears_mesh() {
        let cfg = &Cfg { draft: true, ..Cfg::default() };
        for (ang, n1, n2, a) in [(75.0, 8, 14, 11.0), (20.0, 14, 10, 40.0), (78.0, 10, 8, 3.0), (155.0, 8, 8, 100.0)] {
            for gap in [0.4, 0.6] {
                let one = Gear { c: [2.0, 3.0], n: n1, a };
                let two = one.next(ang, n2, gap);
                let (p, q) = (one.solid(cfg, 1.8), two.solid(cfg, 1.8));
                assert!((&p ^ &q).volume() < 1e-6, "{ang}, {gap}: teeth touch");
                // they do reach into each other: turned by half a tooth, they collide
                let turned = Gear { a: two.a + 180.0 / n2 as f64, ..two }.solid(cfg, 1.8);
                assert!((&p ^ &turned).volume() > 0.5, "{ang}, {gap}: no mesh");
            }
        }
        let one = Gear { c: [0.0, 0.0], n: 8, a: 11.0 };
        let (p, q) = (one.solid(cfg, 1.8), one.next(75.0, 14, 0.6).solid(cfg, 1.8));
        let worst = (0..=20).map(|k| (&p ^ &q.translate(0.0, 0.0, 0.1 * k as f64)).volume()).fold(0.0, f64::max);
        assert!(worst < 0.05, "the upper gear catches: {worst} mm3");
    }
}

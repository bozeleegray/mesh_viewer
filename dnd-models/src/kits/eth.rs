//! Ethereal Mist Village (#1496): the parts of `village/eth_kit.py`, and of the kits below it, that Rust models use so
//! far. Solids are built at the front (-Y) and turned into place; angles are in degrees.
use crate::kits::underdark::Area;
use crate::geom::{linspace, rot, v, M3, V3};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Func, Local, Op};
use crate::{Cfg, Manifold, Result};
use manifold_csg::CrossSection;

/// Top of the ground plate.
pub const PH: f64 = 2.0;
/// Edge of a grid square.
const G: f64 = 25.4;

// ------------------------------------------------------------------ solids
pub fn union(parts: Vec<Manifold>) -> Manifold {
    Manifold::batch_union(&parts)
}

pub fn cuboid(x: [f64; 2], y: [f64; 2], z: [f64; 2]) -> Manifold {
    Manifold::cube(x[1] - x[0], y[1] - y[0], z[1] - z[0], false).translate(x[0], y[0], z[0])
}

/// Cylinder or cone frustum on the Z axis from z0, h high.
pub fn cyl(z0: f64, h: f64, r0: f64, r1: f64, seg: usize) -> Manifold {
    Manifold::cylinder(h, r0, r1, seg as i32, false).translate(0.0, 0.0, z0)
}

pub fn ball(cfg: &Cfg, c: V3, r: f64, seg: usize) -> Manifold {
    Manifold::sphere(r, cfg.seg(seg) as i32).translate(c[0], c[1], c[2])
}

pub fn hull(pts: &[V3]) -> Manifold {
    Manifold::hull_pts(&pts.iter().map(|p| p.0).collect::<Vec<_>>())
}

/// Counterclockwise outline.
pub fn shape(outline: &[[f64; 2]]) -> CrossSection {
    CrossSection::from_polygons(&[outline.to_vec()])
}

/// Outline (radius, z) turned about the Z axis.
pub fn lathe(cfg: &Cfg, outline: &[[f64; 2]], seg: usize) -> Manifold {
    Manifold::revolve(&shape(outline), cfg.seg(seg) as i32, 360.0)
}

pub fn extrude(cs: &CrossSection, z0: f64, z1: f64) -> Manifold {
    Manifold::extrude(cs, z1 - z0).translate(0.0, 0.0, z0)
}

/// Section (x, z) as relief on a wall at the front, from y0 to y1.
pub fn upright(cs: &CrossSection, y0: f64, y1: f64) -> Manifold {
    Manifold::extrude(cs, y1 - y0).rotate(90.0, 0.0, 0.0).translate(0.0, y1, 0.0)
}

/// Carry a solid built at the front round the Z axis.
pub fn turn(m: &Manifold, ang: f64) -> Manifold {
    m.rotate(0.0, 0.0, ang)
}

/// Point at distance r from (x, y); 0 = front.
pub fn polar(x: f64, y: f64, r: f64, ang: f64) -> (f64, f64) {
    let (s, c) = ang.to_radians().sin_cos();
    (x + r * s, y - r * c)
}

/// Ring block round (x, y) from angle a0 to a1 (degrees from the front, counterclockwise seen from above), its sides moved
/// in by g.
pub fn sector(x: f64, y: f64, r0: f64, r1: f64, a0: f64, a1: f64, z0: f64, z1: f64, g: f64) -> Manifold {
    let n = 6;
    let mut p = Vec::new();
    for (r, aa) in [(r1, linspace(a0, a1, n).collect::<Vec<_>>()), (r0, linspace(a1, a0, n).collect::<Vec<_>>())] {
        let e = (g / r).to_degrees();
        p.extend(aa.into_iter().map(|a| polar(x, y, r, a.max(a0 + e).min(a1 - e))).map(|(px, py)| [px, py]));
    }
    extrude(&shape(&p), z0, z1)
}

/// Six-sided crystal: root, radius, height, tilt toward `ang`, twist about its axis.
pub fn crystal(cfg: &Cfg, c: V3, r: f64, h: f64, tilt: f64, ang: f64, twist: f64) -> Manifold {
    let r = r.max(cfg.pick(0.5, 0.65));
    union(vec![cyl(-1.2, 1.2 + h * 0.7, r * 0.82, r, 6), cyl(h * 0.7 - 0.01, h * 0.3, r, r * 0.12, 6)])
        .rotate(0.0, 0.0, twist)
        .rotate(tilt, 0.0, 0.0)
        .rotate(0.0, 0.0, ang)
        .translate(c[0], c[1], c[2])
}

// ------------------------------------------------------------------ curves
fn catmull(a: V3, b: V3, c: V3, d: V3, t: f64) -> V3 {
    (b * 2.0 + (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (t * t) + (b * 3.0 - a - c * 3.0 + d) * (t * t * t)) * 0.5
}

/// Catmull-Rom curve through pts, k points a span.
pub fn smooth(pts: &[V3], k: usize) -> Vec<V3> {
    let n = pts.len();
    let mut q = vec![pts[0] * 2.0 - pts[1]];
    q.extend_from_slice(pts);
    q.push(pts[n - 1] * 2.0 - pts[n - 2]);
    let mut out = vec![pts[0]];
    for w in q.windows(4) {
        out.extend((1..=k).map(|j| catmull(w[0], w[1], w[2], w[3], j as f64 / k as f64)));
    }
    out
}

/// Ribbon of mist through pts, never thinner than the print target allows.
pub fn wisp(cfg: &Cfg, pts: &[V3], r0: f64, r1: f64, seg: usize) -> Manifold {
    let (r0, r1) = (r0.max(cfg.pick(0.6, 0.72)), r1.max(cfg.pick(0.45, 0.6)));
    let c = smooth(pts, if cfg.draft { 3 } else { 5 });
    let b: Vec<Manifold> = c.iter().zip(linspace(r0, r1, c.len())).map(|(&p, r)| ball(cfg, p, r, seg)).collect();
    union(b.windows(2).map(Manifold::batch_hull).collect())
}

/// Points of a scroll that starts at p, rises and rolls over in the vertical plane toward `ang` (0 = +x), s high.
fn curl_points(p: V3, s: f64, ang: f64) -> Vec<V3> {
    let d = v(ang.to_radians().cos(), ang.to_radians().sin(), 0.0);
    linspace(0.0, 1.0, 11)
        .map(|t| {
            let q = s * 0.5 * (1.0 - 0.72 * t);
            let a = (-90.0 + 360.0 * 1.35 * t).to_radians();
            p + d * (q * a.cos() + s * 0.10 * t) + v(0.0, 0.0, s * 0.5 + q * a.sin())
        })
        .collect()
}

/// Standing scroll of mist, s high, rooted at p.
pub fn curl(cfg: &Cfg, p: V3, s: f64, ang: f64, r: f64) -> Manifold {
    let c = curl_points(p, s, ang);
    union(vec![wisp(cfg, &c, r, r * 0.62, 14), ball(cfg, c[10], (r * 0.95).max(cfg.pick(0.7, 0.8)), 14), ball(cfg, c[0], r * 1.25, 14)])
}

/// Block of masonry about s across that tumbles away. It stands on a corner, so it prints without supports.
pub fn shard(p: V3, s: f64, rng: &mut Rng) -> Manifold {
    let [a, b, c] = [(0.85, 1.1), (0.6, 0.8), (0.6, 0.8)].map(|(lo, hi)| s * rng.uniform(lo, hi));
    let [rx, ry, rz] = [(-5.0, 5.0), (-4.0, 6.0), (0.0, 360.0)].map(|(lo, hi)| rng.uniform(lo, hi));
    Manifold::cube(a, b, c, true)
        .rotate(45.0 + rx, 0.0, 0.0)
        .rotate(0.0, 35.3 + ry, 0.0)
        .rotate(0.0, 0.0, rz)
        .translate(p[0], p[1], p[2])
}

/// Ribbon of mist that carries blocks of masonry away from a broken edge and rolls up in a scroll.
pub struct Drift {
    /// Number of blocks, set on alternate sides, and the size of the first and the last.
    pub n: usize,
    pub size: [f64; 2],
    /// Radius of the ribbon.
    pub r: f64,
    /// Height (0: no scroll) and direction of the scroll.
    pub end: f64,
    pub ang: f64,
}

pub fn drift(cfg: &Cfg, pts: &[V3], rng: &mut Rng, o: Drift) -> Manifold {
    let p = smooth(pts, 5);
    let mut cum = vec![0.0];
    for w in p.windows(2) {
        cum.push(cum[cum.len() - 1] + (w[1] - w[0]).len());
    }
    let total = cum[cum.len() - 1];
    let at = |t: f64| {
        let q = t.clamp(0.0, 1.0) * total;
        let i = cum.partition_point(|&c| c <= q).clamp(1, p.len() - 1);
        p[i - 1] + (p[i] - p[i - 1]) * ((q - cum[i - 1]) / (cum[i] - cum[i - 1]))
    };
    let mut path = pts.to_vec();
    let mut out = Vec::new();
    if o.end > 0.0 {
        path.extend_from_slice(&curl_points(p[p.len() - 1], o.end, o.ang)[1..]);
        out.push(ball(cfg, path[path.len() - 1], 0.8, 14));
    }
    out.push(wisp(cfg, &path, o.r, o.r * 0.72, 14));
    for k in 0..o.n {
        let t = (k as f64 + 0.65) / (o.n as f64 + 0.2);
        let s = o.size[0] + (o.size[1] - o.size[0]) * k as f64 / (o.n.max(2) - 1) as f64;
        let d = at(t + 0.05) - at(t - 0.05);
        let side = v(d[1], -d[0], 0.0) / d[0].hypot(d[1]).max(1e-6) * if k % 2 == 1 { 1.0 } else { -1.0 };
        out.push(shard(at(t) + side * (s * 0.26), s, rng));
    }
    union(out)
}

// ------------------------------------------------------------------ star motifs
/// Star with n points, every second one 0.76 as long; q: depth of the notches.
pub fn star(cfg: &Cfg, r: f64, n: usize, q: f64) -> CrossSection {
    star_points(cfg, r, n, q, 0.76)
}

/// The same star with every second point `short` as long.
pub fn star_points(cfg: &Cfg, r: f64, n: usize, q: f64, short: f64) -> CrossSection {
    // FDM: broader arms; small stars keep four points
    let (n, q) = if cfg.fdm { (if r < 1.9 { 4 } else { n }, q.max(0.5)) } else { (n, q) };
    let w = r * cfg.pick(0.16, 0.3) * (2.0 / r).min(1.0); // blunt tips
    let mut p = Vec::new();
    for k in 0..n {
        let l = if k % 2 == 0 { r } else { r * short };
        let a = (360.0 * k as f64 / n as f64 + 90.0).to_radians();
        let (s, c) = a.sin_cos();
        let (sb, cb) = (a + std::f64::consts::PI / n as f64).sin_cos();
        p.extend([[l * c + w * s, l * s - w * c], [l * c - w * s, l * s + w * c], [r * q * cb, r * q * sb]]);
    }
    shape(&p)
}

/// Invented mark k (0-2) of radius r as relief on a wall at the front: a star inside a broken ring; a scroll of mist
/// with three sparks; a tall lozenge between two ripples.
pub fn mark(cfg: &Cfg, k: usize, r: f64, y0: f64, y1: f64) -> Manifold {
    let w = (0.2 * r).max(cfg.pick(0.7, 1.15));
    let y0 = y0.max(y1 - cfg.pick(9.0, 0.85)); // lower relief on FDM, where its edges are blunt
    let dot = |[x, z]: [f64; 2], q: f64| Manifold::cylinder(y1 - y0, q, q, 12, false).rotate(-90.0, 0.0, 0.0).translate(x, y0, z);
    let line = |p: Vec<[f64; 2]>| {
        let d: Vec<Manifold> = p.into_iter().map(|c| dot(c, w / 2.0)).collect();
        d.windows(2).map(Manifold::batch_hull).collect::<Vec<_>>()
    };
    let arc = |q: f64, a: f64| [q * a.cos(), q * a.sin()];
    match k % 3 {
        0 => {
            let mut m = line(linspace(-65.0, 245.0, 26).map(|a| arc(r, a.to_radians())).collect());
            m.push(upright(&star(cfg, r * 0.62, 8, 0.40), y0, y1));
            union(m)
        }
        1 => {
            let p = linspace(0.0, 1.0, 26).map(|t| arc(r * (0.92 - 0.62 * t), std::f64::consts::PI * (3.0 * t - 0.5)));
            let mut m = line(p.map(|[x, z]| [x, z + 0.05 * r]).collect());
            m.extend([[-0.8, -0.85], [0.72, -0.85], [1.12, -0.35]].map(|[x, z]| dot([r * x, r * z], w * 0.62)));
            union(m)
        }
        _ => {
            let mut m = line(vec![[0.0, r], [0.36 * r, 0.0], [0.0, -r], [-0.36 * r, 0.0], [0.0, r]]);
            for s in [-1.0, 1.0] {
                for q in [0.72, 1.12] {
                    m.extend(line(linspace(-38.0, 38.0, 7).map(|a| arc(r * q, a.to_radians())).map(|[x, z]| [s * x, z]).collect()));
                }
            }
            union(m)
        }
    }
}

// ------------------------------------------------------------------ mist
/// Heap of rounded billows on the plate, about r across the middle and h high; n: billows round the largest one.
pub fn bank(x: f64, y: f64, r: f64, h: f64, rng: &mut Rng, n: usize) -> Vec<Op> {
    let e = |x, y, q, h| add(Ellipsoid(v(x, y, PH), v(q, q, h), M3::ID), 0.45);
    let mut ops = vec![e(x, y, r * 0.62, h)];
    let a0 = rng.uniform(0.0, 360.0);
    for i in 0..n {
        let (q, s) = (r * rng.uniform(0.45, 0.72), rng.uniform(0.32, 0.5));
        let (px, py) = polar(x, y, q, a0 + 360.0 * i as f64 / n as f64 + rng.uniform(-14.0, 14.0));
        ops.push(e(px, py, r * s, h * rng.uniform(0.45, 0.8)));
    }
    ops
}

/// Ground plate of nx x ny squares covered in low mist. flat: areas kept level at PH. eddies: spiral swirls (x, y, r, hand).
/// ops: parts blended into the mist, clipped to the plate. h: edge of the sampling grid.
pub fn mist_plate(
    cfg: &Cfg,
    nx: usize,
    ny: usize,
    seed: u64,
    flat: &[Area],
    eddies: &[[f64; 4]],
    ops: Vec<Op>,
    h: f64,
) -> Result<Manifold> {
    let [hx, hy] = [nx, ny].map(|n| n as f64 * G / 2.0 - 0.2);
    let [n1, n2, w1, w2] = [(6.5, 0), (2.9, 1), (9.0, 2), (9.0, 3)].map(|(c, i)| Noise2::new(c, seed + i));
    let (flat, eddies) = (flat.to_vec(), eddies.to_vec());
    let pitch = cfg.pick(2.5, 3.2);
    let mist = move |p: V3| {
        let [x, y, z] = p.0;
        // warped and stretched: streaks along x, with sharp creases and round tops
        let (qx, qy) = (x + 3.2 * w1.at(x, y), y * 1.7 + 3.2 * w2.at(x, y));
        let mut b = 1.25 * (0.9 * n1.at(qx, qy).abs().powf(0.8) + 0.35 * n2.at(qx, qy).abs().powf(0.8));
        for [ex, ey, er, hand] in eddies.iter().copied() {
            let (dx, dy) = (x - ex, y - ey);
            let rho = dx.hypot(dy);
            let s = 0.5 + 0.5 * (dy.atan2(dx) * hand + 2.0 * std::f64::consts::PI * rho / pitch).cos();
            let w = ((er - rho) / 1.6).clamp(0.0, 1.0);
            b = b * (1.0 - w) + (0.15 + 1.05 * s.sqrt() * (1.15 - 0.5 * rho / er)) * w;
        }
        let m: f64 = flat.iter().map(|f| (f.dist(x, y) / 1.5).clamp(0.0, 1.0)).product();
        let e = (hx - x.abs()).min(hy - y.abs());
        ((z - PH - b * m) * 0.7).max((z - (PH - 0.7) - e) * 0.7).max(-e)
    };
    let mut all = vec![add(Func(mist, v(-hx, -hy, -1.0), v(hx, hy, PH + 2.4)), 0.0)];
    all.extend(ops);
    let m = Field::from_ops(&all, cfg.vox(h), 0.8).to_solid()?;
    Ok(&m ^ &cuboid([-hx, hx], [-hy, hy], [0.0, 400.0]))
}

/// Twisting column of mist from z0 to z1: narrowest (r0) at `waist` of its height, a spread foot, and above it a
/// 45-degree flare that carries a floor. sx, sy stretch the plan of the waist, not the flare. clip: rectangle the
/// flare stays inside.
pub fn mist_column(
    x: f64,
    y: f64,
    z0: f64,
    z1: f64,
    r0: f64,
    seed: u64,
    sx: f64,
    sy: f64,
    waist: f64,
    flutes: f64,
    twist: f64,
    amp: f64,
    clip: [f64; 4],
) -> Op {
    let zw = z0 + waist * (z1 - z0);
    let n1 = Noise3::new(4.5, seed);
    let fn_ = move |V3([gx, gy, gz]): V3| {
        let (dx, dy) = (gx - x, gy - y);
        let a = dy.atan2(dx);
        let (c, s) = (a.cos(), a.sin());
        // ellipse radius along a
        let plan = r0 / ((c / sx).powi(2) + (s / sy).powi(2)).sqrt();
        let rise = (gz - zw).max(0.0);
        let foot = (zw - gz).max(0.0);
        let r = plan + rise + 0.35 * foot.powf(1.6);
        let fl = ((flutes * a / 2.0 + twist.to_radians() * (gz - z0) * flutes / 2.0).cos().powi(2) + 0.02).sqrt();
        let r = r - amp * (1.0 - fl) + 0.5 * n1.at(v(gx, gy, gz));
        let d = (((dx * dx + dy * dy).sqrt() - r) * 0.6).max(z0 - gz).max(gz - z1);
        let e = (clip[0] - gx).max(gx - clip[1]).max((clip[2] - gy).max(gy - clip[3]));
        d.max((e + 0.8 * (1.0 - fl)).min((gz - zw + 1.0) * 0.7))
    };
    let r_ = r0 * sx.max(sy) + (z1 - z0) + 1.5;
    add(Func(fn_, v(x - r_, y - r_, z0), v(x + r_, y + r_, z1)), 0.6)
}

// ------------------------------------------------------------------ spirits
/// Hooded spirit as SDF ops. c: middle of the head; yaw, pitch turn it; wail: how far the mouth is open; arms: list of
/// (elbow, hand) points; root: where its shroud leaves the column of mist.
pub fn spirit(cfg: &Cfg, c: V3, yaw: f64, pitch: f64, s: f64, wail: f64, arms: &[(f64, V3, V3, V3)], root: V3) -> Vec<Op> {
    let l = Local { c, r: rot(0.0, 0.0, yaw) * rot(pitch, 0.0, 0.0), s };
    let neck = l.p(v(0.0, 0.7, -2.6));
    let sh = l.p(v(0.0, 0.9, -4.6));
    let mut ops = vec![
        add(Cone(root, sh, 3.3 * s, 2.5 * s), 1.6),
        add(Ellipsoid(sh, v(3.5, 2.0, 1.7) * s, l.r), 1.0),
        add(Cone(sh, neck, 1.7 * s, 1.3 * s), 0.8),
        add(l.ball(v(0.0, 0.35, 0.35), v(2.35, 2.6, 2.75)), 0.7),
        add(l.ball(v(0.0, -0.7, -1.5 - 0.3 * wail), v(1.6, 1.6, 1.7 + 0.35 * wail)), 0.7),
        // wisp trailing off the crown
        add(l.cone(v(0.0, 1.6, 1.4), v(0.0, 4.4, 2.7), 1.6, 0.6), 1.0),
    ];
    for x in [-1.0, 1.0] {
        ops.extend([
            add(l.ball(v(x * 1.15, -1.75, -0.55), v(0.75, 0.6, 0.55)), 0.4),
            add(l.cone(v(x * 0.35, -2.2, 0.95), v(x * 1.6, -1.7, 0.75 - 0.35 * wail), 0.36, 0.3), 0.3),
            sub(l.ell(v(x * 0.95, -2.35, 0.2), v(0.66, 0.85, 0.62 + 0.12 * wail), rot(0.0, x * 14.0, 0.0)), 0.25),
        ]);
    }
    ops.extend([
        add(l.cone(v(0.0, -2.2, 0.35), v(0.0, -2.65, -0.65), 0.3, 0.42), 0.2),
        sub(l.ball(v(0.0, -2.35, -1.95 - 0.25 * wail), v(0.5 + 0.22 * wail, 0.95, 0.35 + 0.6 * wail)), 0.2),
    ]);
    // folds of the shroud
    for k in 0..cfg.choose(5, 0) {
        let (sa, ca) = (-0.9 + 0.45 * k as f64).sin_cos();
        let (a, b) = (sh + l.r * v(2.3 * sa, -2.3 * ca, -0.5) * s, root + l.r * v(3.4 * sa, -3.4 * ca, 0.0) * s);
        ops.push(sub(Cone(a, b, 0.28 * s, 0.4 * s), 0.35));
    }
    for &(sx, elbow, hand, palm) in arms {
        let shoulder = sh + l.r * v(sx * 2.6, 0.0, 0.2) * s;
        let d = (hand - elbow) / (hand - elbow).len();
        ops.extend([
            add(Cone(shoulder, elbow, 1.35 * s, 1.05 * s), 0.6),
            add(Cone(elbow, hand, 1.05 * s, cfg.pick(0.72, 0.8)), 0.3),
            // torn sleeve
            add(Cone(elbow - v(0.0, 0.0, 0.3), elbow - v(0.0, 0.0, 2.6), 0.9 * s, cfg.pick(0.4, 0.55)), 0.7),
        ]);
        // direction of the fingers
        let f = palm / palm.len();
        let side = f.cross(if f.dot(d).abs() < 0.9 { d } else { v(0.0, 0.0, 1.0) });
        let side = side / side.len();
        ops.push(add(Ellipsoid(hand + f * 0.5, v(1.0, 1.0, 0.75), M3::ID), 0.3));
        let n = cfg.choose(4, 3);
        for i in 0..n {
            let o = (i as f64 - (n - 1) as f64 / 2.0) * cfg.pick(0.62, 1.0);
            let (a, b) = (hand + f * 0.6 + side * o, hand + f * 2.0 + side * (o * 1.45));
            let e = b + (f * 0.55 - v(0.0, 0.0, if f[2] < 0.5 { 0.75 } else { -0.2 })) * 1.3;
            let rf = cfg.pick(0.4, 0.6);
            ops.extend([add(Cone(a, b, rf * 1.1, rf), 0.12), add(Cone(b, e, rf, rf * 0.9), 0.08)]);
        }
        // thumb
        let k = sx.signum();
        ops.push(add(Cone(hand + side * (0.8 * k), hand + f * 1.3 + side * (1.9 * k), 0.45, cfg.pick(0.4, 0.55)), 0.2));
    }
    ops
}

//! Carpet Seller (#1747), Medium NPC, 25 mm base: a bazaar carpet seller flinging a rug open in mid-air.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::base_dims;
use crate::figure;
use crate::geom::M3;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::frame;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::folk;
use crate::kits::human;
use crate::kits::human::Swept;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose::Joints;
use crate::kits::sculpt;
use crate::kits::undead;
use crate::sdf::Cone;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Local;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use std::f64::consts::PI;
use std::sync::LazyLock;

const DIAM: f64 = 25.0;
const FLOOR: f64 = 0.45;
/// his right and left fist on the hem
const A: V3 = v(-1.9, -3.2, 18.4);
/// his right and left fist on the hem
const B: V3 = v(7.6, -1.0, 23.599999999999998);
/// nominal size of the pattern, mm
const RW: f64 = 11.0;
/// nominal size of the pattern, mm
const RL: f64 = 20.0;
const HEAD_C: V3 = v(-1.3, 2.7, 27.599999999999998);
const HEAD_R: M3 = M3([
    v(0.9774671453588046, 0.17235383048284025, -0.12186934340514748),
    v(-0.18159720312690164, 0.9809325971618859, -0.06923651956680049),
    v(0.10761243218418687, 0.0898075550448262, 0.9901283591011188),
]);
const HS: f64 = 0.98;
static SHIRT: LazyLock<Swept> = LazyLock::new(|| {
    Swept::new(
        &vec![
            [8.0, 3.3, 2.7, -0.3, 3.0],
            [10.0, 3.0, 2.4, -0.4, 3.0],
            [12.6, 2.5, 2.05, -0.55, 3.1],
            [15.5, 2.6, 2.05, -0.8, 3.4],
            [18.4, 2.95, 2.0, -1.0, 3.7],
            [20.2, 2.6, 1.65, -1.1, 3.7],
            [21.4, 1.5, 1.3, -1.15, 3.5],
            [22.6, 1.0, 1.0, -1.2, 3.2],
        ],
        Box::new(|t: f64| 8.0 + 0.25 * (5.0 * t).sin()),
        Box::new(move |th: f64, z: f64| ((12.5 - z) / 4.0).clamp(0.0, 1.0) * 0.28 * (10.0 * th + 0.6 * (2.0 * th).sin()).cos()),
        None,
        0.8,
        0.0,
        0.9,
    )
});
static VEST: LazyLock<Swept> = LazyLock::new(|| {
    Swept::new(
        &vec![
            [10.2, 3.55, 2.95, -0.4, 3.0],
            [12.6, 3.05, 2.6, -0.55, 3.1],
            [15.5, 3.1, 2.5, -0.8, 3.4],
            [18.4, 3.35, 2.4, -1.0, 3.7],
            [20.3, 2.9, 2.0, -1.1, 3.7],
            [21.5, 1.75, 1.5, -1.15, 3.5],
        ],
        Box::new(|t: f64| 10.4 + 0.12 * (4.0 * t).sin()),
        Box::new(move |th: f64, z: f64| ((15.0 - z) / 5.0).clamp(0.0, 1.0) * 0.16 * (6.0 * th + 0.5).cos()),
        Some(Box::new(move |z: f64| 0.52 + 0.012 * (z - 10.0))),
        1.6,
        0.0,
        0.9,
    )
});
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    crown: f64,
}

/// Surface of the rug: u from his right to his left, v from the held hem down to the fringe.
fn rug_point(u: f64, vv: f64) -> V3 {
    let e = B - A;
    let top = A - e * 0.08 + e * 1.13 * u - UP * 1.3 * (PI * ((u - 0.07) / 0.86).clamp(0.0, 1.0)).sin(); // sags between the fists
    let (c0, c1) = (folk::at(-3.4, -8.3, FLOOR + 0.35), folk::at(8.2, -6.0, FLOOR + 0.35));
    let bot = c0 + (c1 - c0) * u;
    let s = vv.powf(1.15);
    let p = top * (1.0 - s) + bot * s;
    let out = v(0.12, -1.0, 0.35).unit();
    let p = p + out * (2.7 * (PI * vv.powf(0.8)).sin() * (0.55 + 0.45 * (PI * u).sin())); // belly of the throw
    let w = (2.0 * PI * (1.45 * u + 0.35 * vv) + 0.6).sin();
    p + out * (1.5 * w * vv * (1.3 - vv)) + UP * (0.5 * (vv - 0.86).clamp(0.0, 1.0) / 0.14 * (0.5 + 0.5 * w))
}

/// Relief (0-1) of the rug pattern at x across (from the middle) and y down (from the middle), mm.
fn motif(cfg: &Cfg, x: f64, y: f64) -> bool {
    let (ax, ay) = (x.abs(), y.abs());
    let e = (RW / 2.0 - ax).min(RL / 2.0 - ay); // distance from the edge
    let lw = cfg.pick(0.32, 0.55);
    let mut m = e < lw * 1.6 || (e - cfg.pick(2.05, 2.5)).abs() < lw / 2.0;
    let st = |a: f64| if cfg.fdm { a } else { (a / 0.36).round_ties_even() * 0.36 }; // stepped edges, as woven
    if !cfg.fdm {
        // border: a row of lozenges between two lines
        let t = if RW / 2.0 - ax < RL / 2.0 - ay { y } else { x };
        m |= (modulo(t / 1.25, 1.0) - 0.5).abs() * 1.25 + (e - 1.25).abs() < 0.42;
    }
    let field = e > cfg.pick(2.35, 2.9);
    let d = st(ax) + 0.62 * st(ay); // three stepped medallions down the middle
    let mut big = (d - 2.75).abs() < lw * 0.6;
    big |= d < 0.95;
    if !cfg.fdm {
        big |= (d - 1.75).abs() < 0.2;
    }
    for s in [-1.0, 1.0] {
        let q = st(ax) + 0.75 * st((y - s * 6.05).abs());
        big |= (q - 1.35).abs() < lw * 0.55 || q < 0.45;
        if !cfg.fdm {
            // corner flowers
            let r = (ax - 2.35).hypot(y - s * 3.95);
            big |= r < 0.3 || (r - 0.66).abs() < 0.13;
        }
    }
    m || (big && field)
}

/// Points of the rug on a grid of 0.05 mm, with the normals toward the customer and the relief of the pattern.
struct Rug {
    p: Vec<V3>,
    n: Vec<V3>,
    rel: Vec<bool>,
    /// for every cell of CELL mm: a point near its center
    seed: Vec<u32>,
    dims: [usize; 3],
    lo: V3,
    hi: V3,
    cfg: Cfg,
}

const RUG_N: usize = 260;
const RUG_M: usize = 460;
const CELL: f64 = 0.4;

impl Rug {
    fn new(cfg: &Cfg) -> Rug {
        let (n, m) = (RUG_N, RUG_M);
        let uv = |i: usize| ((i / m) as f64 / (n - 1) as f64, (i % m) as f64 / (m - 1) as f64);
        let p: Vec<V3> = (0..n * m).map(|i| rug_point(uv(i).0, uv(i).1)).collect();
        let normal = |i: usize| {
            let (a, b) = (i / m, i % m);
            let du = p[(a + 1).min(n - 1) * m + b] - p[a.saturating_sub(1) * m + b];
            let dv = p[a * m + (b + 1).min(m - 1)] - p[a * m + b.saturating_sub(1)];
            du.cross(dv).unit()
        };
        let flip = if normal(n / 2 * m + m / 2)[1] > 0.0 { -1.0 } else { 1.0 };
        let normals = (0..n * m).map(|i| normal(i) * flip).collect();
        let rel = (0..n * m).map(|i| motif(cfg, (uv(i).0 - 0.5) * RW, (uv(i).1 - 0.5) * RL)).collect();
        let lo = p.iter().copied().fold(p[0], V3::min) - V3::splat(0.9);
        let hi = p.iter().copied().fold(p[0], V3::max) + V3::splat(0.9);
        let dims = ((hi - lo) / CELL).0.map(|a| a as usize + 1);
        let mut best = vec![(f64::INFINITY, u32::MAX); dims[0] * dims[1] * dims[2]];
        for (i, &q) in p.iter().enumerate().filter(|(i, _)| i / m % 4 == 0 && i % m % 4 == 0) {
            let c = ((q - lo) / CELL).0.map(|a| a as isize);
            let span = |k: usize| (c[k] - 4).max(0) as usize..((c[k] + 5) as usize).min(dims[k]);
            for x in span(0) {
                for y in span(1) {
                    for z in span(2) {
                        let mid = lo + v(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5) * CELL;
                        let (d, cell) = ((mid - q).len(), &mut best[(x * dims[1] + y) * dims[2] + z]);
                        if d < cell.0 {
                            *cell = (d, i as u32);
                        }
                    }
                }
            }
        }
        Rug { p, n: normals, rel, seed: best.into_iter().map(|c| c.1).collect(), dims, lo, hi, cfg: *cfg }
    }

    /// The point of the grid nearest to q, by descent from the seed of the cell.
    fn nearest(&self, q: V3) -> Option<(usize, f64)> {
        let c = ((q - self.lo) / CELL).0.map(|a| a.max(0.0) as usize);
        let c: [usize; 3] = std::array::from_fn(|k| c[k].min(self.dims[k] - 1));
        let mut i = self.seed[(c[0] * self.dims[1] + c[1]) * self.dims[2] + c[2]] as usize;
        if i == u32::MAX as usize {
            return None;
        }
        let mut d = (self.p[i] - q).len();
        for step in [8, 4, 2, 1] {
            loop {
                let (a, b) = (i / RUG_M, i % RUG_M);
                let before = i;
                for (x, y) in [(0, 1), (2, 1), (1, 0), (1, 2), (0, 0), (0, 2), (2, 0), (2, 2)] {
                    let (x, y) = (a + x * step, b + y * step);
                    if x < step || y < step || x - step >= RUG_N || y - step >= RUG_M {
                        continue;
                    }
                    let j = (x - step) * RUG_M + y - step;
                    let e = (self.p[j] - q).len();
                    if e < d {
                        (i, d) = (j, e);
                    }
                }
                if i == before {
                    break;
                }
            }
        }
        (d <= 1.6).then_some((i, d))
    }
}

impl Prim for Rug {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let Some((i, r)) = self.nearest(p) else { return 1.2 };
        let side = (p - self.p[i]).dot(self.n[i]);
        let rel = if self.rel[i] { (side / 0.25).clamp(-1.0, 1.0).abs() } else { 0.0 };
        r - self.cfg.pick(0.44, 0.6) - self.cfg.pick(0.17, 0.2) * rel // woven through: relief on both faces
    }
}

fn rug(cfg: &Cfg, f: &mut Field) {
    f.add(Rug::new(cfg), 0.0);
    let r = cfg.pick(0.36, 0.5);
    let e = linspace(0.0, 1.0, 24).map(|u| rug_point(u, 0.0)).collect::<Vec<_>>(); // bound hem
    f.add(Tube::new(&e, &vec![cfg.pick(0.52, 0.66); 24], false), 0.08);
    let n = cfg.choose(17, 10);
    for i in 0..n {
        // fringe on the paving
        let u = (i as f64 + 0.5) / n as f64;
        let p = rug_point(u, 1.0);
        let d = v(-0.18, -1.0, 0.0);
        let q = p + d * (1.9 + 0.3 * (1.9 * i as f64).sin()) + v(0.25 * (2.7 * i as f64).sin(), 0.0, 0.0);
        f.add(
            Tube::new(
                &[
                    p,
                    ((p + q) / 2.0).zip(v(1.0, 1.0, 0.0), |a, b| a * b) + v(0.0, 0.0, 3.2 + FLOOR + 0.2),
                    q.zip(v(1.0, 1.0, 0.0), |a, b| a * b) + v(0.0, 0.0, 3.2 + FLOOR + 0.1),
                ],
                &[r, r, r * 0.95],
                false,
            ),
            0.05,
        );
    }
}

fn legs(cfg: &Cfg, f: &mut Field) {
    for (sx, hip, ankle, fwd) in [
        (1.0, folk::at(1.1, 3.3, 9.6), folk::at(3.3, 5.0, FLOOR + 1.35), v(0.55, -1.0, 0.0)),
        (-1.0, folk::at(-1.7, 3.0, 9.6), folk::at(-4.0, 0.9, FLOOR + 1.35), v(-0.35, -1.0, 0.0)),
    ] {
        let (k, an) = place::two_bone(hip, ankle, 4.35, 4.4, v(0.35 * sx, -1.0, 0.1));
        let s = (an - k).unit();
        let c = an + UP * 1.5;
        // baggy trousers gathered above the ankle
        f.add(
            Union(
                vec![
                    Box::new(Cone(hip, k, 1.95, 1.65)),
                    Box::new(Cone(k, c, 1.65, 1.3)),
                    Box::new(Ellipsoid(c + UP * 0.7, v(1.6, 1.6, 1.1), M3::ID)),
                ],
                0.6,
            ),
            0.5,
        );
        for (t, r) in [(0.15, 0.24), (0.42, 0.26), (0.68, 0.24)] {
            f.sub(Ring(k + (c - k) * t, (-s + v(0.35 * sx, 0.3, 0.0)).unit(), 1.98 - 0.25 * t, r), 0.3);
        }
        f.add(Ring(c - UP * 0.35, UP, 0.85, 0.42), 0.1);
        f.add(Cone(c, an, 0.8, 0.72), 0.1);
        let d = fwd.unit();
        let g = 3.2 + FLOOR;
        let (heel, toe) = (
            an.zip(v(1.0, 1.0, 0.0), |a, b| a * b) + v(0.0, 0.0, g + 0.62) - d * 0.55,
            an.zip(v(1.0, 1.0, 0.0), |a, b| a * b) + v(0.0, 0.0, g + 0.55) + d * 2.0,
        );
        f.add(
            Union(
                vec![
                    Box::new(Sphere(heel, 0.9)),
                    Box::new(Cone(heel, toe, 0.88, 0.95)),
                    Box::new(Cone(toe, toe + d * 0.7, 0.85, 0.65)),
                ],
                0.3,
            ),
            0.1,
        );
        let p =
            undead::spline(&[toe + d * 0.6, toe + d * 1.5 + UP * 0.15, toe + d * 1.95 + UP * 0.9, toe + d * 1.45 + UP * 1.35], 5); // curled toe
        f.add(Tube::new(&p, &linspace(0.62, cfg.pick(0.36, 0.56), p.len()).collect::<Vec<_>>(), false), 0.1);
        f.add(Sphere(p[p.len() - 1], cfg.pick(0.42, 0.55)), 0.04);
    }
}

fn fists(cfg: &Cfg, f: &mut Field) {
    let e = (B - A).unit();
    let out = v(-0.1, 0.75, 0.9).unit();
    let out = (out - e * out.dot(e)).unit();
    for (sx, s, g, pole) in
        [(-1.0, folk::at(-3.7, 3.4, 20.0), A, v(-1.0, 0.1, -0.9)), (1.0, folk::at(1.7, 3.3, 20.0), B, v(0.9, 0.5, -0.8))]
    {
        let w = g + out * 1.35;
        let (ee, w) = place::two_bone(s, w, 4.7, 4.5, pole);
        let d = (w - ee).unit();
        f.add(
            Union(
                vec![Box::new(Sphere(s, 1.5)), Box::new(Cone(s, ee, 1.4, 1.1)), Box::new(Cone(ee, ee + d * 2.6, 1.1, 1.3))],
                0.4,
            ),
            0.5,
        ); // full sleeve
        let c = ee + d * 2.9;
        f.add(Ring(c, d.unit(), 0.95, cfg.pick(0.42, 0.5)), 0.12); // cuff
        f.add(Cone(ee, w, 0.8, 0.6), 0.12);
        f.add(Cone(w, g + out * 0.9, 0.6, 0.6), 0.15);
        for t in [0.4, 0.75] {
            f.sub(Ring(s + (ee - s) * t, ((ee - s).unit() + d * 0.4).unit(), 1.38, 0.15), 0.2);
        }
        for t in [0.35, 0.8] {
            f.sub(Ring(ee + d * 2.6 * t, (d + v(0.2, 0.2, 0.2)).unit(), 1.3, 0.15), 0.2);
        }
        f.apply_ops(&human::grip_ops(cfg, g, e, out, 0.6, 1.0, -sx, 245.0, true));
    }
}

fn clothes(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let fd = cfg.fdm;
    f.add(&*VEST, 0.05);
    // braid along the edges of the vest, embroidery beside it
    for s in [-1.0, 1.0] {
        let mut l: Vec<V3> = Vec::new();
        for z in linspace(11.0, 20.6, 15) {
            let a = (0.52 + 0.012 * (z - 10.0)).to_degrees() * 0.93;
            l.push(VEST.touch(f, s * a, z, 6.5)?.0);
        }
        f.add(Tube::new(&l, &vec![cfg.pick(0.28, 0.42); l.len()], false), 0.05);
        if !fd {
            for (i, z) in linspace(11.8, 19.4, 7).enumerate() {
                let (q, n) = VEST.touch(f, s * (44.0 + 3.0 * (i % 2) as f64), z, 6.5)?;
                let (u, w, _) = frame(n, UP);
                for k in 0..4 {
                    let a = k as f64 * PI / 2.0 + 0.6;
                    f.add(Sphere(q + (u * a.cos() + w * a.sin()) * 0.3, 0.2), 0.03);
                }
            }
        }
    }
    if !fd {
        // sun and scrolls on the back
        let (q, n) = VEST.touch(f, 180.0, 17.0, 6.5)?;
        let (u, w, _) = frame(n, UP);
        f.add(Ring(q, n.unit(), 0.75, 0.2), 0.04);
        for k in 0..8 {
            let a = k as f64 * PI / 4.0;
            let o = u * a.cos() + w * a.sin();
            let foot = |r: f64| f.surface_point(q - n * 1.2 + o * r, n, 3.0);
            if let (Some(p0), Some(p1)) = (foot(1.15), foot(1.75)) {
                f.add(Cone(p0, p1, 0.21, 0.17), 0.04);
            }
        }
        for s in [-1.0, 1.0] {
            let tt = linspace(0.0, 1.0, 9)
                .map(|t| Ok(VEST.touch(f, 180.0 + s * (16.0 + 13.0 * (3.4 * t).sin()), 11.3 + 3.0 * t, 6.5)?.0))
                .collect::<Result<Vec<_>>>()?;
            f.add(Tube::new(&tt, &vec![0.19; 9], false), 0.04);
        }
        let rr = linspace(34.0, 326.0, 40).map(|a| Ok(VEST.touch(f, a, 11.0, 6.5)?.0)).collect::<Result<Vec<_>>>()?;
        f.add(Tube::new(&rr, &vec![0.24; 40], false), 0.04);
    }
    // shirt: standing collar, placket and buttons
    let c = linspace(-150.0, 150.0, 25).map(|a| Ok(SHIRT.touch(f, a, 21.6, 3.5)?.0)).collect::<Result<Vec<_>>>()?;
    f.add(Tube::new(&c, &vec![cfg.pick(0.34, 0.5); 25], false), 0.08);
    for z in [20.2, 18.7, 17.2, 15.7] {
        f.add(Sphere(SHIRT.touch(f, -1.0, z, 6.5)?.0, cfg.pick(0.36, 0.5)), 0.03);
    }
    if !fd {
        f.sub(
            Tube::new(
                &linspace(14.6, 21.0, 9).map(|z| Ok(SHIRT.touch(f, 9.0, z, 6.5)?.0)).collect::<Result<Vec<_>>>()?,
                &vec![0.11; 9],
                false,
            ),
            0.05,
        );
    }
    // sash: three rolls of cloth and a hanging end on his right
    for (z, r) in [(13.4, 0.5), (12.8, 0.55), (12.2, 0.5)] {
        let pp = linspace(0.0, 360.0, 41)
            .map(|a| Ok(SHIRT.touch(f, a, z + 0.15 * (3.0 * a).to_radians().sin(), 4.4)?.0))
            .collect::<Result<Vec<_>>>()?;
        f.add(Tube::new(&pp, &vec![r; 41], false), 0.1);
    }
    let (q, n) = SHIRT.touch(f, -24.0, 12.8, 5.0)?;
    f.add(Ellipsoid(q + n * 0.1, v(0.8, 0.7, 0.75), M3::ID), 0.12);
    for (dx, l) in [(-0.35, 4.0), (0.45, 3.2)] {
        let pp = undead::spline(&[q, q + n * 0.45 + v(dx, 0.0, -1.4), q + n * 0.35 + v(dx * 1.6, 0.0, -l)], 5);
        for o in [-0.28, 0.28] {
            f.add(
                Tube::new(
                    &pp.iter().copied().map(|p| p + v(o, 0.0, 0.0)).collect::<Vec<_>>(),
                    &linspace(0.42, cfg.pick(0.46, 0.52), pp.len()).collect::<Vec<_>>(),
                    false,
                ),
                0.1,
            );
        }
    }
    // yardstick through the sash at the back
    let (a, b) = (folk::at(-4.6, 6.6, 8.2), folk::at(0.9, 6.0, 21.2));
    let m = place::frame(b - a, v(0.0, 1.0, 0.0));
    let y = Local { c: (a + b) / 2.0, r: m, s: 1.0 };
    let hl = (b - a).len() / 2.0;
    f.add(y.cuboid(v(0.0, 0.0, 0.0), v(cfg.pick(0.6, 0.7), cfg.pick(0.36, 0.52), hl), 0.08, M3::ID), 0.03);
    if !fd {
        for i in 0..13 {
            let z = -hl + 0.9 + i as f64 * (2.0 * hl - 1.8) / 12.0;
            for s in [-1.0, 1.0] {
                f.sub(y.cone(v(-0.62, s * 0.4, z), v(if i % 3 == 0 { 0.62 } else { 0.0 }, s * 0.4, z), 0.09, 0.09), 0.02);
            }
        }
    }
    f.add(Cone(folk::at(-1.0, 4.6, 14.6), (a + b) / 2.0, 0.9, 0.5), 0.2);
    Ok(())
}

fn head(cfg: &Cfg, st: &mut State, f: &mut Field) {
    let l = Local { c: HEAD_C, r: HEAD_R, s: HS };
    f.add(Cone(folk::at(-1.2, 3.4, 21.2), l.p(v(0.0, 0.35, -1.2)), 1.05, 0.95), 0.3);
    let (body, det) =
        bandit::head_ops(cfg, &Joints { hs: HS, head: HEAD_C, rh: HEAD_R, ..Joints::default() }, false, false, 1.05, 0.4, true);
    f.apply_ops(&body);
    f.apply_ops(&det);
    f.add(l.cone(v(0.0, -2.2, 0.1), v(0.0, -2.75, -0.7), 0.27, 0.38), 0.1);
    // open sales grin with a row of teeth
    f.sub(l.ball(v(0.0, -2.35, -1.5), v(0.62, 0.42, 0.27)), 0.06);
    if !cfg.fdm {
        f.add(l.ball(v(0.0, -2.0, -1.4), v(0.52, 0.2, 0.14)), 0.02);
    }
    for s in [-1.0, 1.0] {
        f.add(l.sphere(v(s * 1.05, -1.75, -0.85), 0.42), 0.2); // cheeks pushed up
        f.add(
            Tube::new(
                &[l.p(v(s * 0.25, -2.35, 0.55)), l.p(v(s * 0.8, -2.2, 0.82)), l.p(v(s * 1.35, -1.75, 0.55))],
                &vec![cfg.pick(0.27, 0.5); 3],
                false,
            ),
            0.08,
        );
        // waxed moustache: thick at the nose, tips turned up
        let pp = undead::spline(
            &[
                l.p(v(s * 0.05, -2.6, -1.1)),
                l.p(v(s * 0.75, -2.55, -1.3)),
                l.p(v(s * 1.55, -2.35, -1.15)),
                l.p(v(s * 2.15, -2.15, -0.6)),
                l.p(v(s * 2.05, -2.15, -0.05)),
            ],
            5,
        );
        f.add(
            Tube::new(
                &pp,
                &linspace(0.0, 1.0, pp.len())
                    .map(|t| interp(t, &[0.0, 0.3, 1.0], &[cfg.pick(0.36, 0.5), cfg.pick(0.43, 0.56), cfg.pick(0.33, 0.54)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.06,
        );
    }
    f.add(l.ball(v(0.0, -2.05, -2.25), v(cfg.pick(0.42, 0.55), 0.45, 0.6)), 0.12); // small pointed beard
    f.add(l.ball(v(0.0, 1.2, -0.7), v(1.6, 1.2, 1.4)), 0.3);
    // turban: wound cloth over a cap, a jewel in front
    f.add(l.ball(v(0.0, 0.35, 1.7), v(2.1, 2.4, 1.75)), 0.1);
    for (_i, (z, r, t, tw)) in
        [(1.0, 2.05, 0.72, 10.0), (1.65, 2.15, 0.78, -12.0), (2.35, 1.95, 0.75, 9.0), (3.0, 1.4, 0.7, -8.0)]
            .into_iter()
            .enumerate()
    {
        let n = l.r * (rot(tw * 0.7, tw, 0.0) * v(0.0, 0.12, 1.0)).unit();
        let (u, w, _) = frame(n, UP);
        let c = l.p(v(0.0, 0.3, z));
        let aa = linspace(0.0, 2.0 * PI, 37).collect::<Vec<_>>();
        f.add(
            Tube::new(
                &aa.iter()
                    .copied()
                    .map(|a| c + (u * a.cos() + w * a.sin()) * r * HS * (1.0 + 0.06 * (w[1] * a.sin()).abs()))
                    .collect::<Vec<_>>(),
                &vec![t; 37],
                false,
            ),
            0.06,
        );
        if !cfg.fdm {
            f.sub(Ring(c + n * 0.12, n.unit(), r + t + 0.02, 0.1), 0.08);
        }
    }
    f.add(l.sphere(v(0.0, 0.3, 3.7), 0.75), 0.15);
    f.add(l.ball(v(0.0, -2.65, 1.75), v(0.5, 0.35, 0.62)), 0.04);
    f.add(
        Tube::new(
            &[l.p(v(0.0, -2.6, 2.2)), l.p(v(0.1, -2.75, 3.4)), l.p(v(0.3, -2.3, 4.7))],
            &[cfg.pick(0.38, 0.58), cfg.pick(0.5, 0.64), cfg.pick(0.34, 0.56)],
            false,
        ),
        0.06,
    ); // plume
    let pp = undead::spline(&[l.p(v(0.7, 2.6, 1.2)), l.p(v(1.0, 3.2, -0.6)), l.p(v(0.8, 2.9, -2.4)), l.p(v(1.1, 3.4, -4.0))], 5); // loose end down the back
    for o in [-0.35, 0.35] {
        f.add(
            Tube::new(
                &pp.iter().copied().map(|p| p + l.r * v(o, 0.0, 0.0)).collect::<Vec<_>>(),
                &linspace(0.55, 0.45, pp.len()).collect::<Vec<_>>(),
                false,
            ),
            0.12,
        );
    }
    st.crown = l.p(v(0.0, 0.3, 4.45))[2] - 3.2;
}

/// Rolled carpet from a to b: spiral on both ends, two cords, a lengthwise lip, bands of pattern.
fn roll(cfg: &Cfg, f: &mut Field, a: V3, b: V3, r: f64) {
    f.add(sculpt::disc(a, b, r, r, 0.2), 0.05);
    let d = (b - a).unit();
    let (u, w, _) = frame(d, UP);
    for (e, _s) in [(a, -1.0), (b, 1.0)] {
        if !cfg.fdm {
            let tt = linspace(0.5, 4.6 * PI, 50).collect::<Vec<_>>();
            f.sub(
                Tube::new(
                    &tt.iter()
                        .copied()
                        .map(|t| e + (u * t.cos() + w * t.sin()) * (r - 0.25) * t / tt[tt.len() - 1])
                        .collect::<Vec<_>>(),
                    &vec![0.12; 50],
                    false,
                ),
                0.03,
            );
        }
    }
    f.add(Cone(a + d * 0.3 + u * (r - 0.05), b - d * 0.3 + u * (r - 0.05), cfg.pick(0.3, 0.42), cfg.pick(0.3, 0.42)), 0.06);
    let l = (b - a).len();
    for t in [0.22, 0.78] {
        f.add(Ring(a + d * l * t, d.unit(), r, cfg.pick(0.28, 0.4)), 0.04);
    }
    if !cfg.fdm {
        let n = 9;
        for t in [0.42, 0.58] {
            for i in 0..n {
                let q = 2.0 * PI * i as f64 / n as f64;
                let p = a + d * l * t + (u * q.cos() + w * q.sin()) * r;
                f.add(Ellipsoid(p, v(0.24, 0.42, 0.42), place::frame(d, u * q.cos() + w * q.sin())), 0.03);
            }
        }
    }
}

fn bazaar(cfg: &Cfg, f: &mut Field, r_top: f64) {
    let fnfn = move |p: V3| {
        let (x, y) = (p[0] * 0.94 + p[1] * 0.34, p[1] * 0.94 - p[0] * 0.34);
        let row = (y / 3.6).floor();
        let x = x + 1.9 * modulo(row, 2.0);
        let col = (x / 4.4).floor();
        let e = (2.2 - (modulo(x / 4.4, 1.0) - 0.5).abs() * 4.4).min(1.8 - (modulo(y / 3.6, 1.0) - 0.5).abs() * 3.6);
        let top = FLOOR + 0.07 * (12.9 * col + 78.2 * row).sin() + 0.03 * (1.9 * x + row).sin() * (2.3 * y + col).sin();
        let top = top - 0.34 * (1.0 - e / 0.3).clamp(0.0, 1.0);
        let r = p[0].hypot(p[1]);
        let top = top - 0.4 * ((r - r_top + 0.9) / 0.8).clamp(0.0, 1.0);
        (0.7 * (p[2] - 3.2 - top)).max(r - r_top - 1.0)
    };
    f.add(Func(fnfn, folk::at(-r_top - 1.0, -r_top - 1.0, -0.7), folk::at(r_top + 1.0, r_top + 1.0, 1.0)), 0.0);
    roll(cfg, f, folk::at(-7.2, 7.0, FLOOR + 1.1), folk::at(1.9, 9.9, FLOOR + 1.2), 1.5);
    roll(cfg, f, folk::at(7.9, 6.6, FLOOR - 0.1), folk::at(7.2, 6.9, 13.2), 1.75);
    roll(cfg, f, folk::at(9.6, 3.1, FLOOR - 0.1), folk::at(8.7, 4.6, 10.4), 1.4);
    // tray with a teapot and a glass
    let c = folk::at(-7.9, -5.0, FLOOR);
    f.add(sculpt::disc(c - UP * 0.2, c + UP * 0.75, 2.6, 2.9, 0.1), 0.03);
    f.add(Ring(c + UP * 0.72, UP, 2.68, cfg.pick(0.38, 0.54)), 0.08);
    let t = c + v(-0.75, 0.75, 0.7);
    f.add(
        Union(
            vec![
                Box::new(Ellipsoid(t + UP * 1.15, v(1.25, 1.25, 1.2), M3::ID)),
                Box::new(Cone(t + UP * 2.0, t + UP * 2.8, 0.75, 0.5)),
            ],
            0.3,
        ),
        0.05,
    );
    f.add(Sphere(t + UP * 3.35, cfg.pick(0.36, 0.5)), 0.08);
    let s = v(0.8, -0.6, 0.0).unit();
    f.add(
        Tube::new(
            &undead::spline(&[t + s * 0.9 + UP * 0.8, t + s * 1.7 + UP * 1.2, t + s * 1.9 + UP * 2.2, t + s * 2.4 + UP * 2.6], 4),
            &linspace(cfg.pick(0.48, 0.6), cfg.pick(0.35, 0.55), 13).collect::<Vec<_>>(),
            false,
        ),
        0.1,
    );
    f.add(
        Tube::new(
            &undead::spline(&[t - s * 0.8 + UP * 2.0, t - s * 1.7 + UP * 1.9, t - s * 1.7 + UP * 0.9, t - s * 1.0 + UP * 0.6], 4),
            &vec![cfg.pick(0.36, 0.55); 13],
            false,
        ),
        0.08,
    );
    let g = c + v(1.05, -1.35, 0.7);
    for (z0, z1, r0, r1) in [(0.0, 0.5, 0.72, 0.62), (0.5, 1.0, 0.62, 0.52), (1.0, 1.9, 0.52, 0.76)] {
        // waisted glass
        f.add(sculpt::disc(g + UP * z0, g + UP * z1, r0 + cfg.pick(0.0, 0.16), r1 + cfg.pick(0.0, 0.16), 0.1), 0.05);
    }
    f.sub(Ellipsoid(g + UP * 1.95, v(0.48, 0.48, 0.28), M3::ID), 0.05);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut st = State::default();
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(folk::at(-r, -r, -0.7), folk::at(r, r, 31.5), cfg.vox(0.128));
    bazaar(cfg, &mut f, r_top);
    legs(cfg, &mut f);
    f.add(&*SHIRT, 0.1);
    clothes(cfg, &mut f)?;
    head(cfg, &mut st, &mut f);
    fists(cfg, &mut f);
    rug(cfg, &mut f);
    f.map(|_p, d| d - cfg.pick(0.025, 0.04)); // a hair fuller, for the wall-thickness limit
    figure(place::finish(cfg, f, DIAM)?, &[("crown", st.crown)])
}

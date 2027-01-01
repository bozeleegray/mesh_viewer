//! Shapes with a natural outline: splines, noise, uneven edges, and the squares they cover, as in `dnd-maps/src/maplib/organic.py`.
//! Points are on the grid, in squares, y to the south.
//!
//! Which squares are trail, water or bank is read from the smooth shapes, before any noise, by the middle of each square
//! (`cells_in`). It does not change when the noise of the picture does.
//!
//! Not here, because `flat` has them: `fix`, `polygons`, `union` and `line`.
use super::flat::{Cap, Inside, Join, Line, Region};
use super::grid::{Cells, Point, COLS, ROWS};
use super::random::Random;
use manifold_csg::CrossSection;
use std::f64::consts::TAU;

// ---------------------------------------------------------------- splines

/// Uniform Catmull-Rom spline through the points, `per_seg` points to each stretch.
pub fn catmull_rom(pts: &[Point], closed: bool, per_seg: usize) -> Vec<Point> {
    let n = pts.len();
    if n < 2 {
        return pts.to_vec();
    }
    // the neighbor beyond an open end is the mirror image of the one before it
    let beyond = |end: Point, before: Point| [0, 1].map(|j| 2.0 * end[j] - before[j]);
    let at = |i: isize| match usize::try_from(i) {
        _ if closed => pts[i.rem_euclid(n as isize) as usize],
        Err(_) => beyond(pts[0], pts[1]),
        Ok(i) if i >= n => beyond(pts[n - 1], pts[n - 2]),
        Ok(i) => pts[i],
    };
    let mut out = Vec::new();
    for i in 0..(if closed { n } else { n - 1 }) as isize {
        let [p0, p1, p2, p3] = [-1, 0, 1, 2].map(|k| at(i + k));
        out.extend((0..per_seg).map(|k| {
            let t = k as f64 / per_seg as f64;
            [0, 1].map(|j| {
                0.5 * (2.0 * p1[j]
                    + (p2[j] - p0[j]) * t
                    + (2.0 * p0[j] - 5.0 * p1[j] + 4.0 * p2[j] - p3[j]) * t * t
                    + (3.0 * p1[j] - p0[j] - 3.0 * p2[j] + p3[j]) * t * t * t)
            })
        }));
    }
    if !closed {
        out.push(pts[n - 1]);
    }
    out
}

/// The spline along the middle of a path.
pub fn curve_spine(pts: &[Point]) -> Vec<Point> {
    catmull_rom(pts, false, 12)
}

/// How far along the line each point is; for a closed one also the way back to the start.
fn lengths(pts: &[Point], closed: bool) -> Vec<f64> {
    let mut s = vec![0.0];
    let ends = pts.iter().skip(1).chain(pts.first().filter(|_| closed));
    for (a, b) in pts.iter().zip(ends) {
        s.push(s[s.len() - 1] + (b[0] - a[0]).hypot(b[1] - a[1]));
    }
    s
}

/// The direction across the line at each point.
pub fn normals(pts: &[Point], closed: bool) -> Vec<Point> {
    let n = pts.len();
    (0..n)
        .map(|i| {
            let (a, b) = if closed { (pts[(i + n - 1) % n], pts[(i + 1) % n]) } else { (pts[i.saturating_sub(1)], pts[(i + 1).min(n - 1)]) };
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy);
            let l = if l > 0.0 { l } else { 1.0 };
            [-dy / l, dx / l]
        })
        .collect()
}

// ---------------------------------------------------------------- noise

/// Smooth noise along a line, from -1 to 1: a sum of sines.
pub struct Noise1 {
    /// Share, frequency, phase.
    terms: Vec<[f64; 3]>,
}

impl Noise1 {
    /// With a `period`, the noise meets itself after that length.
    pub fn new(rng: &mut Random, wavelength: f64, octaves: i32, period: Option<f64>) -> Noise1 {
        let all = 2.0 - 0.5f64.powi(octaves - 1);
        let term = |o| {
            let waves = 2f64.powi(o) / wavelength;
            let waves = period.filter(|p| *p > 0.0).map_or(waves, |p| (p * waves).round_ties_even().max(1.0) / p);
            [0.5f64.powi(o) / all, TAU * waves, rng.uniform(0.0, TAU)]
        };
        Noise1 { terms: (0..octaves).map(term).collect() }
    }

    pub fn at(&self, s: f64) -> f64 {
        self.terms.iter().map(|[a, f, phase]| a * (f * s + phase).sin()).sum()
    }
}

/// Smooth noise over the map, from 0 to 1: random values on a lattice, blended in between.
pub struct Noise2 {
    layers: Vec<Lattice>,
}

struct Lattice {
    scale: f64,
    share: f64,
    rows: Vec<Vec<f64>>,
}

impl Noise2 {
    /// `scale`: distance of the lattice points in squares, halved with each octave.
    pub fn new(rng: &mut Random, scale: f64, octaves: i32) -> Noise2 {
        let all = 2.0 - 0.5f64.powi(octaves - 1);
        let layer = |o| {
            let scale = scale / 2f64.powi(o);
            let [nx, ny] = [COLS, ROWS].map(|n| (f64::from(n) / scale) as usize + 3);
            let rows = (0..ny).map(|_| (0..nx).map(|_| rng.unit()).collect()).collect();
            Lattice { scale, share: 0.5f64.powi(o) / all, rows }
        };
        Noise2 { layers: (0..octaves).map(layer).collect() }
    }

    pub fn at(&self, p: Point) -> f64 {
        self.layers.iter().map(|l| l.share * l.at(p)).sum()
    }
}

impl Lattice {
    fn at(&self, [x, y]: Point) -> f64 {
        // the lattice starts one step outside the map; farther out, its edge goes on
        let place = |x: f64, n: usize| {
            let f = x / self.scale + 1.0;
            let t = f - f.floor();
            ((f.floor().max(0.0) as usize).min(n - 2), t * t * (3.0 - 2.0 * t))
        };
        let ((i, tx), (j, ty)) = (place(x, self.rows[0].len()), place(y, self.rows.len()));
        let row = |r: &[f64]| r[i] * (1.0 - tx) + r[i + 1] * tx;
        row(&self.rows[j]) * (1.0 - ty) + row(&self.rows[j + 1]) * ty
    }
}

// ---------------------------------------------------------------- outlines

/// More points on the line, about `step` apart.
pub fn densify(pts: &[Point], step: f64, closed: bool) -> Vec<Point> {
    let mut out = Vec::new();
    for (a, b) in pts.iter().zip(pts.iter().skip(1).chain(pts.first().filter(|_| closed))) {
        let d = [b[0] - a[0], b[1] - a[1]];
        let n = ((d[0].hypot(d[1]) / step) as usize).max(1);
        out.extend((0..n).map(|k| k as f64 / n as f64).map(|t| [a[0] + d[0] * t, a[1] + d[1] * t]));
    }
    if !closed {
        out.extend(pts.last());
    }
    out
}

/// Every point moved across the line by smooth noise of up to `amp`.
pub fn displace(pts: &[Point], rng: &mut Random, amp: f64, wavelength: f64, closed: bool) -> Vec<Point> {
    if amp <= 0.0 || pts.len() < 3 {
        return pts.to_vec();
    }
    let s = lengths(pts, closed);
    let noise = Noise1::new(rng, wavelength, 3, s.last().copied().filter(|_| closed));
    let moved = |((p, n), s): ((&Point, Point), &f64)| {
        let d = amp * noise.at(*s);
        [p[0] + n[0] * d, p[1] + n[1] * d]
    };
    pts.iter().zip(normals(pts, closed)).zip(&s).map(moved).collect()
}

/// Corners cut off, `times` over, which makes them round.
pub fn chaikin(pts: &[Point], times: usize, closed: bool) -> Vec<Point> {
    let mut pts = pts.to_vec();
    for _ in 0..times {
        let mix = |p: Point, q: Point, t: f64| [0, 1].map(|j| (1.0 - t) * p[j] + t * q[j]);
        let next = pts.iter().skip(1).chain(pts.first().filter(|_| closed));
        let cut = pts.iter().zip(next).flat_map(|(&p, &q)| [mix(p, q, 0.25), mix(p, q, 0.75)]);
        pts = if closed { cut.collect() } else { pts.first().copied().into_iter().chain(cut).chain(pts.last().copied()).collect() };
    }
    pts
}

/// A loop along the edges of squares made natural.
pub fn organic_ring(pts: &[Point], rng: &mut Random, amp: f64, wavelength: f64) -> Vec<Point> {
    let pts = chaikin(&densify(pts, 0.25, true), 2, true);
    chaikin(&displace(&pts, rng, amp, wavelength, true), 1, true)
}

// ---------------------------------------------------------------- shapes

/// How uneven the two edges of a path are.
#[derive(Clone, Copy, Debug)]
pub struct Uneven {
    /// The width varies by this share of it.
    pub width: f64,
    /// Each edge wanders by up to this many squares.
    pub edge: f64,
    pub wavelength: f64,
}

/// A path of `width` squares along the spline through the points.
pub fn curve_polygon(pts: &[Point], width: f64, uneven: Option<(&mut Random, Uneven)>) -> CrossSection {
    let spine = curve_spine(pts);
    let uneven = uneven.filter(|(_, u)| u.width != 0.0 || u.edge != 0.0).map(|(rng, u)| {
        let mut noise = |wavelength, octaves| Noise1::new(rng, wavelength, octaves, None);
        (u, noise(u.wavelength * 2.0, 2), [noise(u.wavelength, 3), noise(u.wavelength, 3)])
    });
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for ((p, n), s) in spine.iter().zip(normals(&spine, false)).zip(lengths(&spine, false)) {
        let [l, r] = uneven.as_ref().map_or([width / 2.0; 2], |(u, wide, edges)| {
            [0, 1].map(|i| width / 2.0 * (1.0 + u.width * wide.at(s)) + u.edge * edges[i].at(s))
        });
        left.push([p[0] + n[0] * l, p[1] + n[1] * l]);
        right.push([p[0] - n[0] * r, p[1] - n[1] * r]);
    }
    left.extend(right.iter().rev());
    CrossSection::polygon(&left)
}

/// The area inside a closed spline; `uneven`: generator, height and length of the waves of its edge.
pub fn poly_outline(pts: &[Point], uneven: Option<(&mut Random, f64, f64)>) -> CrossSection {
    let pts = catmull_rom(pts, true, 10);
    CrossSection::polygon(&match uneven {
        Some((rng, amp, wavelength)) => displace(&pts, rng, amp, wavelength, true),
        None => pts,
    })
}

/// `n` points round a center at about the distances `rx`, `ry`, each off by up to the share `irregular`.
pub fn blob_points([x, y]: Point, [rx, ry]: [f64; 2], rng: &mut Random, n: usize, irregular: f64) -> Vec<Point> {
    (0..n)
        .map(|i| {
            let (sin, cos) = (TAU * i as f64 / n as f64).sin_cos();
            let mut off = || 1.0 + rng.uniform(-irregular, irregular);
            [x + rx * off() * cos, y + ry * off() * sin]
        })
        .collect()
}

/// Band of `width` squares along straight stretches, with sharp corners and square ends.
pub fn wall_band(pts: &[Point], width: f64) -> CrossSection {
    Line(pts.to_vec()).band(width / 2.0, Cap::Flat, Join::Miter)
}

/// Points on a circle from a0 to a1 degrees, clockwise on the map from east, about `step` degrees apart.
pub fn arc_points([x, y]: Point, r: f64, a0: f64, a1: f64, step: f64) -> Vec<Point> {
    let n = (((a1 - a0).abs() / step) as usize + 1).max(2);
    let angle = |k: usize| (a0 + (a1 - a0) * k as f64 / (n - 1) as f64).to_radians().sin_cos();
    (0..n).map(angle).map(|(sin, cos)| [x + r * cos, y + r * sin]).collect()
}

/// Part of a ring between two radii; the whole disc if the inner one is 0, whatever the angles.
pub fn arc_band(center: Point, [r0, r1]: [f64; 2], a0: f64, a1: f64) -> CrossSection {
    if r0 <= 0.0 {
        return CrossSection::disc(center, r1, 32);
    }
    let mut pts = arc_points(center, r1, a0, a1, 5.0);
    pts.extend(arc_points(center, r0, a1, a0, 5.0));
    CrossSection::polygon(&pts)
}

/// The squares of the map whose middle lies in the area.
pub fn cells_in(area: &CrossSection) -> Cells {
    if area.is_empty() {
        return Cells::new();
    }
    let (b, inside) = (area.bounds(), Inside::new(area));
    let span = |j: usize, n: i32| (b.min()[j] as i32 - 1).max(0)..(b.max()[j] as i32 + 2).min(n);
    span(0, COLS).flat_map(|c| span(1, ROWS).map(move |r| (c, r))).filter(|&(c, r)| inside.has([f64::from(c) + 0.5, f64::from(r) + 0.5])).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64, by: f64) {
        assert!((a - b).abs() < by, "{a} {b}");
    }
    fn near_point(a: Point, b: Point) {
        near(a[0], b[0], 1e-9);
        near(a[1], b[1], 1e-9);
    }
    const PATH: [Point; 4] = [[2.0, 4.0], [8.0, 2.0], [14.0, 6.0], [20.0, 3.0]];

    /// What `organic.py` gives with `random.Random(seed)`.
    #[test]
    fn same_noise_as_python() {
        let n = Noise1::new(&mut Random::new(1), 2.0, 3, Some(7.3));
        for (x, y) in [(0.0, 0.05097408962115795), (1.7, 0.4126622952507075), (5.0, -0.5951652205901586)] {
            near(n.at(x), y, 1e-12);
        }
        near(n.at(7.3), n.at(0.0), 1e-12);
        let n = Noise2::new(&mut Random::new(2), 4.5, 2);
        let places = [([0.0, 0.0], 0.5139653687027049), ([12.3, 7.9], 0.6001959808796783), ([45.9, 33.9], 0.5747561870272607), ([-9.0, 40.0], 0.23040794408521403)];
        for (p, y) in places {
            near(n.at(p), y, 1e-12);
        }
    }

    /// The areas and squares that Shapely gives.
    #[test]
    fn same_shapes_as_python() {
        near_point(curve_spine(&PATH)[5], [4.5, 2.862847222222222]);
        assert_eq!(chaikin(&[[0.0, 0.0], [4.0, 0.0], [4.0, 4.0]], 1, false), [[0.0, 0.0], [1.0, 0.0], [3.0, 0.0], [4.0, 1.0], [4.0, 3.0], [4.0, 4.0]]);
        let uneven = Uneven { width: 0.2, edge: 0.15, wavelength: 3.0 };
        near(curve_polygon(&PATH, 2.0, Some((&mut Random::new(1), uneven))).area(), 41.52181659385317, 1e-3);
        let blob = blob_points([8.0, 14.0], [5.0, 4.0], &mut Random::new(2), 9, 0.25);
        near(poly_outline(&blob, Some((&mut Random::new(3), 0.2, 2.5))).area(), 68.84940925817071, 1e-3);
        near(wall_band(&[[18.0, 10.0], [26.0, 10.0], [26.0, 16.0], [20.0, 20.0]], 1.45).area(), 30.75609869884557, 1e-6);
        let ring = organic_ring(&[[28.0, 14.0], [34.0, 14.0], [34.0, 18.0], [28.0, 18.0]], &mut Random::new(8), 0.15, 2.5);
        near_point(ring[5], [28.265625, 14.11880260455841]);
        near(CrossSection::polygon(&ring).area(), 24.01142681940063, 1e-3);
        near(arc_band([0.0, 0.0], [0.0, 2.0], 0.0, 90.0).area(), TAU * 2.0, 0.02);
        let cells = cells_in(&curve_polygon(&PATH, 2.0, None));
        assert_eq!((cells.len(), cells.iter().map(|(c, r)| c * r).sum::<i32>()), (40, 1605));
        assert_eq!(cells_in(&poly_outline(&blob, None)).len(), 71);
        assert!(cells_in(&CrossSection::empty()).is_empty());
    }
}

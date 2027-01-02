//! Checks before printing (`detailkit/validate.py`, `validate.py` for the baseline figures, and those of
//! `build_village.py`): one closed body, walls thick enough, inside its footprint, a sensible number of triangles.
//!
//! The random points are those of the Python programs, so that both judge a model alike.
use crate::geom::{V3, v};
use crate::kits::village::{bounds, bx, clean, union};
use crate::mesh::{fill_voids, voids};
use crate::rng::Rng;
use crate::{Cfg, Manifold, Result};
use rayon::prelude::*;
use std::collections::HashMap;

/// Samples of a model whose share of thin walls is near the limit: with fewer, the answer would depend on where they land.
const REFINED_SAMPLES: usize = 30_000;
/// "Near the limit": between these multiples of it.
const NEAR_LIMIT: [f64; 2] = [0.3, 2.0];
/// Largest STL file (MB).
const MAX_MB: f64 = 50.0;

/// Smallest and largest number of triangles by size class.
pub fn triangle_limits(class: &str) -> Result<[usize; 2]> {
    Ok(match class {
        "S" | "M" => [150_000, 500_000],
        "L" => [300_000, 900_000],
        "building" => [2_000, 900_000],
        "prop" => [200, 500_000],
        _ => return Err(format!("unknown size \"{class}\"").into()),
    })
}

#[derive(Clone, Copy, Debug)]
pub enum Footprint {
    /// Largest distance from the origin.
    Radius(f64),
    /// Half the width and depth.
    Box(f64, f64),
}

/// What the checks found.
#[derive(Debug)]
pub struct Report {
    /// Names of the checks that did not pass.
    pub failed: Vec<&'static str>,
    pub triangles: usize,
    /// Share of the surface where the wall is thinner than the print target allows.
    pub thin: f64,
    /// Wall thickness that 99 % of the samples exceed (mm).
    pub wall: f64,
    pub size: [f64; 3],
}

impl Report {
    pub fn fail_unless(&mut self, ok: bool, check: &'static str) {
        if !ok {
            self.failed.push(check);
        }
    }
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let [x, y, z] = self.size;
        match &self.failed[..] {
            [] => write!(f, "PASS")?,
            failed => write!(f, "FAIL ({})", failed.join(", "))?,
        }
        write!(f, "; {} triangles, {x:.1} x {y:.1} x {z:.1} mm, ", self.triangles)?;
        write!(f, "{:.2} % of the surface too thin, walls {:.2} mm", 100.0 * self.thin, self.wall)
    }
}

/// The triangles of a solid with their areas and outward normals (zero for one without area).
struct Surface {
    tris: Vec<[V3; 3]>,
    area: Vec<f64>,
    normal: Vec<V3>,
}

impl Surface {
    fn of(m: &Manifold) -> Surface {
        let (props, n, tris) = m.to_mesh_f32();
        let p = |i: u32| V3([0, 1, 2].map(|k| f64::from(props[i as usize * n + k])));
        let tris: Vec<[V3; 3]> = tris.chunks_exact(3).map(|t| [p(t[0]), p(t[1]), p(t[2])]).collect();
        let cross: Vec<V3> = tris.iter().map(|[a, b, c]| (*b - *a).cross(*c - *a)).collect();
        let area = cross.iter().map(|c| c.len() / 2.0).collect();
        let normal = cross.iter().map(|c| if c.len() > 0.0 { *c * (1.0 / c.len()) } else { V3::splat(0.0) }).collect();
        Surface { tris, area, normal }
    }

    /// n random points on the triangles `on`, with the triangle of each: `trimesh.sample.sample_surface`, seed 0.
    fn sample(&self, on: &[usize], n: usize) -> Vec<(V3, usize)> {
        let mut sum = 0.0;
        let upto: Vec<f64> = on.iter().map(|&t| { sum += self.area[t]; sum }).collect();
        let mut rng = Rng::new(0);
        let picks: Vec<f64> = (0..n).map(|_| rng.unit() * sum).collect();
        let points = picks.into_iter().map(|x| {
            let t = on[upto.partition_point(|u| *u < x).min(on.len() - 1)];
            let (mut a, mut b) = (rng.unit(), rng.unit());
            if a + b > 1.0 {
                (a, b) = (1.0 - a, 1.0 - b);
            }
            let [o, p, q] = self.tris[t];
            (o + (p - o) * a + (q - o) * b, t)
        });
        points.collect()
    }

    /// Up to n random points above `skip_below`. Only triangles that reach above it are sampled, and more often than
    /// asked for, so that the number of points does not depend on the area below.
    fn points(&self, n: usize, skip_below: Option<f64>) -> Vec<(V3, usize)> {
        let Some(z) = skip_below else {
            return self.sample(&(0..self.tris.len()).collect::<Vec<_>>(), n);
        };
        let on: Vec<usize> = (0..self.tris.len()).filter(|&t| self.tris[t].iter().any(|p| p[2] >= z)).collect();
        if on.is_empty() {
            return Vec::new();
        }
        self.sample(&on, 2 * n).into_iter().filter(|(p, _)| p[2] >= z).take(n).collect()
    }
}

/// Wall thickness at random points: the median length of seven inward rays, one along the normal and six on a cone round
/// it. It ignores rays that only graze a groove, while a thin plate or rod gives short rays in every direction.
fn wall_thickness(m: &Manifold, s: &Surface, n: usize, skip_below: Option<f64>) -> Vec<f64> {
    const REACH: f64 = 20.0;
    let (sin, cos) = 25f64.to_radians().sin_cos();
    let at = |&(p, t): &(V3, usize)| {
        let d = s.normal[t] * -1.0;
        let a = d.cross(if d[0].abs() < 0.9 { v(1.0, 0.0, 0.0) } else { v(0.0, 1.0, 0.0) });
        let a = a * (1.0 / a.len().max(1e-300));
        let b = d.cross(a);
        let o = p + d * 1e-3;
        let mut rays: [f64; 7] = std::array::from_fn(|i| {
            let ray = if i == 0 {
                d
            } else {
                let (st, ct) = ((i - 1) as f64 * std::f64::consts::PI / 3.0).sin_cos();
                d * cos + (a * ct + b * st) * sin
            };
            let end = o + ray * REACH;
            m.ray_cast(o.0, end.0).first().map_or(REACH * ray.len(), |h| (V3(h.position) - o).len())
        });
        rays.sort_by(f64::total_cmp);
        rays[3]
    };
    s.points(n, skip_below).par_iter().map(at).collect()
}

/// Share of the surface of a single part that is thinner than the print target allows, by the same rule as `validate`, for the tests
/// of parts that are built alone.
#[cfg(test)]
pub fn thin_share(cfg: &Cfg, m: &Manifold) -> f64 {
    share_below(&wall_thickness(m, &Surface::of(m), 3000, None), 0.9 * cfg.min_feature())
}

fn share_below(x: &[f64], limit: f64) -> f64 {
    if x.is_empty() { 1.0 } else { x.iter().filter(|x| **x < limit).count() as f64 / x.len() as f64 }
}

/// `np.percentile(x, 1)`.
fn first_percentile(x: &[f64]) -> f64 {
    let mut x = x.to_vec();
    x.sort_by(f64::total_cmp);
    let Some(last) = x.len().checked_sub(1) else { return 0.0 };
    let at = last as f64 / 100.0;
    let i = at as usize;
    x[i] + (x[(i + 1).min(last)] - x[i]) * (at - i as f64)
}

/// Edges of the mesh with another number of faces than `wanted` accepts, once equal corners are merged as every program
/// that reads the STL does.
fn odd_edges(m: &Manifold, wanted: impl Fn(u32) -> bool) -> Vec<[[f32; 3]; 2]> {
    let (props, n, tris) = m.to_mesh_f32();
    let mut index: HashMap<[u32; 3], u32> = HashMap::new();
    let mut corners: Vec<[f32; 3]> = Vec::new();
    let ids: Vec<u32> = props
        .chunks_exact(n)
        .map(|p| {
            let p = [p[0] + 0.0, p[1] + 0.0, p[2] + 0.0]; // -0 is 0
            *index.entry(p.map(f32::to_bits)).or_insert_with(|| {
                corners.push(p);
                corners.len() as u32 - 1
            })
        })
        .collect();
    let mut edges: Vec<[u32; 2]> = Vec::with_capacity(tris.len());
    for t in tris.chunks_exact(3) {
        let t = [0, 1, 2].map(|k| ids[t[k] as usize]);
        edges.extend([[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]].map(|[a, b]| [a.min(b), a.max(b)]));
    }
    edges.par_sort_unstable();
    let odd = edges.chunk_by(|a, b| a == b).filter(|c| !wanted(c.len() as u32));
    odd.map(|c| c[0].map(|i| corners[i as usize])).collect()
}

/// Edges that more than two faces share: there two parts, or two hollows, meet exactly along a line.
pub fn shared_edges(m: &Manifold) -> Vec<[[f32; 3]; 2]> {
    odd_edges(m, |n| n <= 2)
}

/// The number of edges that are not between two faces.
pub fn pinched(m: &Manifold) -> usize {
    odd_edges(m, |n| n == 2).len()
}

/// `skip_below`: height up to which the walls are not measured, because the text in the underside is relief on a solid
/// base. `plain`: the same model before its key was cut; the walls are then measured on it, so that the key does not move
/// the random points. A draft may have twice as many thin points: its coarser facets put more of them on edges.
pub fn validate(cfg: &Cfg, m: &Manifold, class: &str, footprint: Footprint, skip_below: Option<f64>, plain: Option<&Manifold>) -> Result<Report> {
    let limits = triangle_limits(class)?;
    let s = Surface::of(m);
    let tolerance = if cfg.draft { 0.02 } else { 0.01 };
    let limit = 0.9 * cfg.min_feature();
    let measured = |m: &Manifold, s: &Surface, n: usize, skip: Option<f64>, share: f64| {
        let walls = wall_thickness(m, s, n, skip);
        let thin = if walls.is_empty() { 1.0 } else { share * share_below(&walls, limit) };
        if (NEAR_LIMIT[0] * tolerance..=NEAR_LIMIT[1] * tolerance).contains(&thin) {
            let walls = wall_thickness(m, s, REFINED_SAMPLES, skip);
            return (share * share_below(&walls, limit), walls);
        }
        (thin, walls)
    };
    let (thin, walls) = match (plain, skip_below) {
        (Some(p), _) => measured(p, &Surface::of(p), 1500, None, 1.0),
        (None, None) => measured(m, &s, 1500, None, 1.0),
        (None, Some(z)) => {
            // The share is that of the whole surface, the underside counted as if it had no text.
            let (mut above, mut below) = (0.0, 0.0);
            for ((t, a), n) in s.tris.iter().zip(&s.area).zip(&s.normal) {
                if (t[0][2] + t[1][2] + t[2][2]) / 3.0 >= z {
                    above += a;
                } else {
                    below += a * (-n[2]).max(0.0);
                }
            }
            measured(m, &s, 3000, Some(z), above / (above + below))
        }
    };
    let b = bounds(m);
    let triangles = m.num_tri();
    let mut r = Report { failed: Vec::new(), triangles, thin, wall: first_percentile(&walls), size: [b[3] - b[0], b[4] - b[1], b[5] - b[2]] };
    r.fail_unless(m.status().is_ok(), "status");
    r.fail_unless(m.decompose().len() == 1, "single_body");
    r.fail_unless(thin <= tolerance, "thickness");
    r.fail_unless(cfg.draft || (limits[0]..=limits[1]).contains(&triangles), "tri_range");
    r.fail_unless(megabytes(triangles) <= MAX_MB, "stl_size");
    r.fail_unless(inside(&s, footprint), "footprint");
    Ok(r)
}

fn megabytes(triangles: usize) -> f64 {
    (84 + 50 * triangles) as f64 / 1e6
}

fn inside(s: &Surface, footprint: Footprint) -> bool {
    s.tris.iter().flatten().all(|p| match footprint {
        Footprint::Radius(r) => p[0].hypot(p[1]) <= r + 0.05,
        Footprint::Box(x, y) => p[0].abs() <= x + 0.05 && p[1].abs() <= y + 0.05,
    })
}

/// The check of the baseline figures: one ray at each point, to the opposite wall, and up to 3 % of thin points.
pub fn validate_baseline(cfg: &Cfg, m: &Manifold, diam: f64, class: &str) -> Result<Report> {
    const REACH: f64 = 10.0;
    let limits = triangle_limits(class)?;
    let s = Surface::of(m);
    let b = bounds(m);
    let at = |&(p, t): &(V3, usize)| {
        let n = s.normal[t];
        let hits = m.ray_cast((p - n * 1e-4).0, (p - n * REACH).0);
        let wall = |h: &manifold_csg::RayHit| {
            let d = (V3(h.position) - p).len();
            (d > 1e-3 && V3(h.normal).dot(n) < -0.5).then_some(d)
        };
        (p[2], hits.iter().find_map(wall).unwrap_or(REACH))
    };
    let walls: Vec<(f64, f64)> = s.points(3000, None).par_iter().map(at).collect();
    let figure: Vec<f64> = walls.iter().filter(|w| w.0 > b[2] + 0.6).map(|w| w.1).collect();
    let thin = share_below(&figure, 0.999 * cfg.min_feature());
    let triangles = m.num_tri();
    let wall = first_percentile(&walls.iter().map(|w| w.1).collect::<Vec<_>>());
    let mut r = Report { failed: Vec::new(), triangles, thin, wall, size: [b[3] - b[0], b[4] - b[1], b[5] - b[2]] };
    r.fail_unless(m.status().is_ok(), "status");
    r.fail_unless(m.decompose().len() == 1, "single_body");
    r.fail_unless(pinched(m) == 0 && m.volume() > 0.0, "watertight");
    r.fail_unless(thin <= 0.03, "thickness");
    r.fail_unless(cfg.draft || (limits[0]..=limits[1]).contains(&triangles), "tri_range");
    r.fail_unless(megabytes(triangles) <= MAX_MB, "stl_size");
    r.fail_unless(inside(&s, Footprint::Radius(diam / 2.0)), "footprint");
    Ok(r)
}

/// `m` without slivers and sealed cavities.
pub fn solid(m: &Manifold) -> Result<Manifold> {
    let m = clean(m, 0.5);
    if voids(&m).is_empty() { Ok(m) } else { fill_voids(&m) }
}

/// The parts of a piece that only touch along a line overlapped by a small bead along each contact: a slicer could
/// print it as a gap or as a false layer. A piece in several bodies is returned as it is: a bead must not hide a loose
/// part from the check for a single body.
pub fn weld(m: &Manifold) -> Manifold {
    let mut m = m.clone();
    if m.decompose().len() > 1 {
        return m;
    }
    let b = bounds(&m);
    for k in 0..4 {
        let edges = shared_edges(&m);
        if edges.is_empty() {
            break;
        }
        // turned at odd angles, and a little larger each round, so that no bead brings a new exact contact
        let k = f64::from(k);
        let ball = Manifold::sphere(0.15 * (1.0 + 0.13 * k), 8).rotate(17.0 + 9.0 * k, 31.0, 47.0);
        let at = |p: [f32; 3]| ball.translate(p[0].into(), p[1].into(), p[2].into());
        let beads: Vec<Manifold> = edges.iter().map(|e| Manifold::batch_hull(&e.map(at))).collect();
        m = &m + &(&union(&beads) ^ &bx(b[0], b[3], b[1], b[4], b[2], b[5]));
    }
    m
}

/// Whether m stands on its underside and not on a few nubs below it: the area in contact is at least half of the
/// cross-section 0.6 mm higher up.
pub fn flat_underside(m: &Manifold) -> bool {
    let z = bounds(m)[2];
    let area = |z: f64| m.slice_to_cross_section(z).area();
    area(z + 0.01) >= 0.5 * area(z + 0.6)
}

/// The pairs of pieces that cut into each other as built, with the volume (mm3): they cannot be put together.
pub fn overlaps<'a>(pieces: &[(&'a str, &Manifold)]) -> Vec<(&'a str, &'a str, f64)> {
    /// More than this fails; faces that only touch give rounding slivers.
    const VOLUME: f64 = 0.05;
    /// A shared part thinner than this along an axis is two faces in contact.
    const FILM: f64 = 0.05;
    let mut out = Vec::new();
    for (i, (a, p)) in pieces.iter().enumerate() {
        for (b, q) in &pieces[i + 1..] {
            let common = *p ^ *q;
            if common.volume() <= VOLUME {
                continue;
            }
            let thick = |m: &Manifold| {
                let b = bounds(m);
                (0..3).all(|k| b[k + 3] - b[k] >= FILM)
            };
            let volume: f64 = common.decompose().iter().filter(|m| thick(m)).map(Manifold::volume).sum();
            if volume > VOLUME {
                out.push((*a, *b, volume));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bases::bevel_base;
    use crate::kits::village::{at, cylinder};

    /// A base with a thin rod and a solid cone on it.
    fn figure() -> Manifold {
        let rod = at(&cylinder(15.0, 0.24, 0.24, 24), v(0.0, 0.0, 3.0));
        &(&bevel_base(25.0, &Cfg::default()) + &rod) + &at(&cylinder(8.0, 4.0, 1.0, 64), v(3.0, 2.0, 3.0))
    }

    /// Reference values: `validate` of `detailkit/validate.py` and of `validate.py` with the same solid.
    #[test]
    fn walls_are_measured_as_in_python() {
        let (cfg, m) = (Cfg::default(), figure());
        assert_eq!(m.num_tri(), 1888);
        let r = validate(&cfg, &m, "M", Footprint::Radius(12.5), None, None).unwrap();
        assert!((r.thin - 0.0160).abs() < 0.0008 && (r.wall - 0.47).abs() < 0.011, "{r}");
        assert_eq!(r.failed, ["thickness", "tri_range"]);
        let r = validate(&cfg, &m, "M", Footprint::Radius(12.5), Some(0.5), None).unwrap();
        assert!((r.thin - 0.0162).abs() < 0.0008 && (r.wall - 0.46).abs() < 0.011, "{r}");
        let r = validate_baseline(&cfg, &m, 25.0, "M").unwrap();
        assert!((r.thin - 0.02043).abs() < 0.002 && (r.wall - 0.4759).abs() < 0.01, "{r}");
        assert_eq!(r.failed, ["tri_range"]);
    }

    #[test]
    fn what_cannot_be_printed_is_found() {
        let cfg = Cfg { draft: true, ..Cfg::default() };
        let block = bx(0.0, 10.0, 0.0, 10.0, 0.0, 5.0);
        let check = |m: &Manifold, f: Footprint| validate(&cfg, m, "building", f, None, None).unwrap().failed;
        assert!(check(&block, Footprint::Box(10.0, 10.0)).is_empty());
        assert_eq!(check(&block, Footprint::Box(9.0, 10.0)), ["footprint"]);
        assert_eq!(check(&block, Footprint::Radius(12.0)), ["footprint"]);
        assert_eq!(check(&(&block + &bx(12.0, 15.0, 0.0, 9.0, 0.0, 5.0)), Footprint::Box(20.0, 20.0)), ["single_body"]);
        assert_eq!(check(&bx(0.0, 10.0, 0.0, 10.0, 0.0, 0.3), Footprint::Box(10.0, 10.0)), ["thickness"]);
        assert!(validate(&cfg, &block, "XL", Footprint::Box(9.0, 9.0), None, None).is_err());

        assert!(flat_underside(&block));
        assert!(!flat_underside(&(&block + &bx(1.0, 2.0, 1.0, 2.0, -0.3, 1.0))));

        let hollow = &block - &bx(2.0, 4.0, 2.0, 4.0, 2.0, 4.0);
        assert!((voids(&hollow)[0] - 8.0).abs() < 1e-6);
        let full = solid(&hollow).unwrap();
        assert!(voids(&full).is_empty() && (full.volume() - 500.0).abs() < 1e-6);
    }

    #[test]
    fn parts_that_touch_along_a_line_are_welded() {
        let two = |x: f64| &(&bx(0.0, 9.0, 0.0, 9.0, 0.0, 2.0) + &bx(1.0, 4.0, 1.0, 4.0, 1.0, 8.0)) + &bx(4.0 + x, 7.0, 4.0, 7.0, 1.0, 8.0);
        assert!(shared_edges(&two(0.5)).is_empty());
        let m = two(0.0);
        assert!(!shared_edges(&m).is_empty());
        let welded = weld(&m);
        assert!(shared_edges(&welded).is_empty() && pinched(&welded) == 0);
        assert!(welded.volume() > m.volume() && welded.volume() < m.volume() + 1.0);
        assert_eq!(bounds(&welded), bounds(&m));
    }

    #[test]
    fn pieces_that_collide_are_found() {
        let (a, b, c) = (bx(0.0, 5.0, 0.0, 5.0, 0.0, 5.0), bx(5.0, 9.0, 0.0, 5.0, 0.0, 5.0), bx(4.0, 6.0, 1.0, 2.0, 1.0, 2.0));
        let hits = overlaps(&[("walls", &a), ("shed", &b), ("beam", &c)]);
        let pairs: Vec<_> = hits.iter().map(|h| (h.0, h.1)).collect();
        assert_eq!(pairs, [("walls", "beam"), ("shed", "beam")]);
        assert!((hits[0].2 - 1.0).abs() < 1e-6);
    }
}

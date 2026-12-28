//! Building helpers, from `village/vkit.py` and the kits round it: basic solids, polygons and fits. A part is a
//! solid; `union` joins a list of them (`U` in Python).
use crate::geom::{v, M3, V3};
use crate::rng::Rng;
use crate::sdf::{Field, Op};
use crate::{Cfg, Manifold};
use manifold_csg::CrossSection;

/// Grid square.
pub const G: f64 = 25.4;
/// Wall thickness.
pub const T: f64 = 2.4;
/// Floor slab thickness.
pub const FLOOR: f64 = 2.0;
/// Fit clearance per side for lips.
pub const CLEAR: f64 = 0.3;
/// Room under a removable roof for wall dressing standing this far proud of the shell.
pub const DRESS: f64 = 1.0;
/// Axes that take a profile (a, b) extruded over e to x = e, y = a, z = b.
pub const CYC: M3 = M3([v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)]);

/// Union of the parts that are not empty (`U`).
pub fn union(parts: &[Manifold]) -> Manifold {
    let parts: Vec<Manifold> = parts.iter().filter(|p| !p.is_empty()).cloned().collect();
    match parts.len() {
        0 => Manifold::empty(),
        1 => parts[0].clone(),
        _ => Manifold::batch_union(&parts),
    }
}

/// `m` without the parts (`D`).
pub fn diff(m: &Manifold, parts: &[Manifold]) -> Manifold {
    let cut = union(parts);
    if cut.is_empty() {
        m.clone()
    } else {
        m - &cut
    }
}

pub fn hull(parts: &[Manifold]) -> Manifold {
    Manifold::batch_hull(parts)
}

pub fn hull_points(pts: &[V3]) -> Manifold {
    Manifold::hull_pts(&pts.iter().map(|p| p.0).collect::<Vec<_>>())
}

/// Upright cylinder or cone standing on the origin (`Manifold.cylinder`).
pub fn cylinder(h: f64, r: f64, r2: f64, seg: usize) -> Manifold {
    Manifold::cylinder(h, r, r2, seg as i32, false)
}

/// Cylinder with its axis along +Y.
pub fn cyl_y(cx: f64, cz: f64, r: f64, y0: f64, y1: f64, seg: usize) -> Manifold {
    cylinder(y1 - y0, r, r, seg).rotate(-90.0, 0.0, 0.0).translate(cx, y0, cz)
}

/// Cross-section inside one polygon that runs counterclockwise.
pub fn section(poly: &[[f64; 2]]) -> CrossSection {
    CrossSection::from_polygons(&[poly.to_vec()])
}

pub fn revolve(x: &CrossSection, seg: usize) -> Manifold {
    Manifold::revolve(x, seg as i32, 360.0)
}

/// The solid swept by turning a cross-section through `deg` degrees.
pub fn revolve_part(x: &CrossSection, seg: usize, deg: f64) -> Manifold {
    Manifold::revolve(x, seg as i32, deg)
}

/// Field round the added parts, with all parts applied, at the voxel size h.
pub fn field(cfg: &Cfg, ops: &[Op], h: f64, pad: f64) -> Field {
    Field::from_ops(ops, cfg.vox(h), pad)
}

/// The solid of a field.
pub fn solid(f: Field) -> Manifold {
    f.to_solid().expect("the surface of the field is closed")
}

pub fn add2(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

pub fn sub2(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

pub fn scale2(a: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] * k, a[1] * k]
}

pub fn len2(a: [f64; 2]) -> f64 {
    a[0].hypot(a[1])
}

/// The polygon counterclockwise.
pub fn ccw(poly: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let n = poly.len();
    let area: f64 = (0..n).map(|i| (poly[i], poly[(i + 1) % n])).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum();
    if area > 0.0 {
        poly.to_vec()
    } else {
        poly.iter().rev().copied().collect()
    }
}

/// `m` with its axes turned to the columns of `a` and its origin moved to `o`.
pub fn place(m: &Manifold, a: M3, o: V3) -> Manifold {
    let c = [a.0[0], a.0[1], a.0[2], o];
    m.transform(&std::array::from_fn(|i| c[i / 3][i % 3]))
}

/// Profile (y, z) extruded along x from e0 to e1.
pub fn prism(poly: &[[f64; 2]], e0: f64, e1: f64) -> Manifold {
    prism_on(poly, e0, e1, CYC, V3::splat(0.0))
}

/// Polygon (a, b) extruded over e from e0 to e1; (a, b, e) goes to `o` + `m` * (a, b, e).
pub fn prism_on(poly: &[[f64; 2]], e0: f64, e1: f64, m: M3, o: V3) -> Manifold {
    place(&Manifold::extrude(&section(&ccw(poly)), e1 - e0).translate(0.0, 0.0, e0), m, o)
}

/// From the frame of a face (x along the face, y into the wall, z up) to a w x d building.
pub fn on_face(m: &Manifold, face: &str, w: f64, d: f64) -> Manifold {
    match face {
        "front" => m.translate(0.0, -d / 2.0, 0.0),
        "back" => m.rotate(0.0, 0.0, 180.0).translate(0.0, d / 2.0, 0.0),
        "left" => m.rotate(0.0, 0.0, -90.0).translate(-w / 2.0, 0.0, 0.0),
        "right" => m.rotate(0.0, 0.0, 90.0).translate(w / 2.0, 0.0, 0.0),
        _ => panic!("no face {face}"),
    }
}

/// Closed solid from its triangles.
pub fn from_triangles(verts: &[V3], tris: &[[usize; 3]]) -> Manifold {
    let verts: Vec<f32> = verts.iter().flat_map(|p| p.0.map(|a| a as f32)).collect();
    let tris: Vec<u32> = tris.iter().flatten().map(|&i| i as u32).collect();
    Manifold::from_mesh_f32(&verts, 3, &tris).unwrap_or_else(|e| panic!("triangles do not close a solid: {e}"))
}

/// Solid between the height field f(x, y) over a grid and the level `low`.
pub fn relief_slab(xs: &[f64], ys: &[f64], low: f64, f: impl Fn(f64, f64) -> f64) -> Manifold {
    let (nx, ny) = (xs.len(), ys.len());
    let mut verts: Vec<V3> = xs.iter().flat_map(|&x| ys.iter().map(move |&y| (x, y))).map(|(x, y)| v(x, y, f(x, y))).collect();
    verts.extend_from_within(..);
    verts[nx * ny..].iter_mut().for_each(|p| p[2] = low);
    let (n, at) = (nx * ny, |i: usize, j: usize| i * ny + j);
    let mut tris = Vec::new();
    for i in 0..nx - 1 {
        for j in 0..ny - 1 {
            let [a, b, c, d] = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            tris.extend([[a, b, c], [a, c, d], [a + n, c + n, b + n], [a + n, d + n, c + n]]);
        }
    }
    let mut rim: Vec<usize> = (0..nx).map(|i| at(i, 0)).collect();
    rim.extend((1..ny).map(|j| at(nx - 1, j)));
    rim.extend((0..nx - 1).rev().map(|i| at(i, ny - 1)));
    rim.extend((1..ny - 1).rev().map(|j| at(0, j)));
    for (i, &a) in rim.iter().enumerate() {
        let b = rim[(i + 1) % rim.len()];
        tris.extend([[a, a + n, b], [b, a + n, b + n]]);
    }
    from_triangles(&verts, &tris)
}

/// The openings (or other things) listed for a face.
pub fn face_ops<'a, T>(faces: &'a [(&str, Vec<T>)], face: &str) -> &'a [T] {
    faces.iter().find(|f| f.0 == face).map_or(&[], |f| &f.1)
}

/// [x0, y0, z0, x1, y1, z1] of the box around `m`.
pub fn bounds(m: &Manifold) -> [f64; 6] {
    let (a, b) = m.bounding_box().map_or(([0.0; 3], [0.0; 3]), |b| (b.min(), b.max()));
    [a[0], a[1], a[2], b[0], b[1], b[2]]
}

/// `m` without the slivers that coplanar booleans can leave behind.
pub fn clean(m: &Manifold, min_vol: f64) -> Manifold {
    let parts = m.decompose();
    if parts.len() <= 1 {
        return m.clone();
    }
    let keep: Vec<Manifold> = parts.into_iter().filter(|p| p.volume().abs() > min_vol).collect();
    if keep.is_empty() {
        m.clone()
    } else {
        union(&keep)
    }
}

/// a, a + step, ... below b (`np.arange`).
pub fn arange(a: f64, b: f64, step: f64) -> Vec<f64> {
    let n = ((b - a) / step).ceil().max(0.0) as usize;
    let d = (a + step) - a;
    (0..n).map(|i| a + i as f64 * d).collect()
}

/// n values from a towards b, b not included.
pub fn linspace_open(a: f64, b: f64, n: usize) -> impl Iterator<Item = f64> + Clone {
    (0..n).map(move |i| a + (b - a) / n as f64 * i as f64)
}

pub fn minmax(a: f64, b: f64) -> [f64; 2] {
    [a.min(b), a.max(b)]
}

/// x, or another number if it is 0.
pub fn nonzero(x: f64, or: f64) -> f64 {
    if x != 0.0 {
        x
    } else {
        or
    }
}

/// -1, 0 or 1 (`np.sign`).
pub fn sign(x: f64) -> f64 {
    if x == 0.0 {
        0.0
    } else {
        x.signum()
    }
}

/// An opening of a wall face: center u along the face, sill z0, clear width and height.
#[derive(Clone, Copy, Debug)]
pub struct Opening {
    pub kind: &'static str,
    pub u: f64,
    pub z0: f64,
    pub w: f64,
    pub h: f64,
    pub shutters: bool,
    /// Side on which the door leaf stands open: "left", "right" or "both"; "" for none.
    pub leaf: &'static str,
    /// A band of chevrons on the lintel (mountain houses).
    pub carve: bool,
}

impl Default for Opening {
    fn default() -> Self {
        Opening { kind: "window", u: 0.0, z0: 0.0, w: 0.0, h: 0.0, shutters: true, leaf: "", carve: false }
    }
}

/// Room between two prints of a building that cut into each other when they are put together (`vkit_fit.py`): the piece
/// `yields` loses what it shares with `to`, 0.2 mm beside it and the way out. Pieces are listed from the bottom up and
/// lift off upward. An overlap over `limit` mm3 is a mistake in the design and is left for the validation to report.
pub fn make_room(pieces: &mut [(&'static str, Manifold)], yields: &str, to: &str, limit: f64, reach: f64) {
    let find = |n: &str| pieces.iter().position(|p| p.0 == n).unwrap_or_else(|| panic!("no piece {n}"));
    let (a, b) = (find(yields), find(to));
    pieces[a].1 = trimmed(&pieces[a].1, &pieces[b].1, a < b, limit, reach);
}

/// `m` without the room that `other` needs to leave upward (`up`) or downward, by `reach` at most.
pub fn trimmed(m: &Manifold, other: &Manifold, up: bool, limit: f64, reach: f64) -> Manifold {
    const GAP: f64 = 0.2; // clearance beside a trimmed place
    const EPS: f64 = 0.01; // overcut in height, so that no skin is left on the face that carries
    const SKIN: f64 = 0.02; // parts thinner than this are two faces in contact
    let both = m ^ other;
    if both.is_empty() || both.volume() > limit {
        return m.clone();
    }
    let way = Manifold::cube(2.0 * GAP, 2.0 * GAP, reach, false).translate(-GAP, -GAP, if up { -EPS } else { EPS - reach });
    let thick = |c: &Manifold| {
        let b = bounds(c);
        (0..3).all(|i| b[i + 3] - b[i] >= SKIN)
    };
    let cuts: Vec<Manifold> = both.decompose().iter().filter(|c| thick(c)).map(|c| c.minkowski_sum(&way)).collect();
    if cuts.is_empty() {
        m.clone()
    } else {
        clean(&(m - &union(&cuts)), 0.5)
    }
}

/// Box from its bounds (`box`).
pub fn bx(x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64) -> Manifold {
    Manifold::cube(x1 - x0, y1 - y0, z1 - z0, false).translate(x0, y0, z0)
}

pub fn at(m: &Manifold, p: V3) -> Manifold {
    m.translate(p[0], p[1], p[2])
}

pub fn sphere(r: f64, seg: usize) -> Manifold {
    Manifold::sphere(r, seg as i32)
}

/// Upright cylinder or cone from radius r to r2.
pub fn cone(x: f64, y: f64, z: f64, r: f64, r2: f64, h: f64, seg: usize) -> Manifold {
    Manifold::cylinder(h, r, r2, seg as i32, false).translate(x, y, z)
}

pub fn cyl(x: f64, y: f64, z: f64, r: f64, h: f64, seg: usize) -> Manifold {
    cone(x, y, z, r, r, h, seg)
}

/// Cylinder with its axis along +X.
pub fn cyl_x(cy: f64, cz: f64, r: f64, x0: f64, x1: f64, seg: usize) -> Manifold {
    Manifold::cylinder(x1 - x0, r, r, seg as i32, false).rotate(0.0, 90.0, 0.0).translate(x0, cy, cz)
}

pub fn rod(a: V3, b: V3, r: f64, seg: usize) -> Manifold {
    let l = (b - a).len();
    let d = (b - a) / l;
    let th = d[2].clamp(-1.0, 1.0).acos().to_degrees();
    let ph = d[1].atan2(d[0]).to_degrees();
    at(&Manifold::cylinder(l, r, r, seg as i32, false).rotate(0.0, th, ph), a)
}

/// Torus: a circle of radius cr, `sides` round, turned `seg` round the Z axis at radius r.
pub fn torus(r: f64, cr: f64, sides: usize, seg: usize) -> Manifold {
    Manifold::revolve(&CrossSection::circle(cr, sides as i32).translate(r, 0.0), seg as i32, 360.0)
}

/// Flat plate with a 45-degree top bevel.
pub fn bevel_plate(x0: f64, x1: f64, y0: f64, y1: f64, h: f64, bev: f64) -> Manifold {
    let lo = bx(x0, x1, y0, y1, 0.0, h - bev);
    let top = bx(x0 + bev, x1 - bev, y0 + bev, y1 - bev, h - 0.01, h);
    Manifold::batch_hull(&[lo, top])
}

/// Flat raised band from p0 to p1: half-width hw across, half-height hh along `normal` (`flat_rod`).
pub fn flat_rod(cfg: &Cfg, p0: V3, p1: V3, hw: f64, hh: f64, normal: V3) -> Manifold {
    let d = (p1 - p0).unit();
    let n = (normal - d * normal.dot(d)).unit();
    let s = d.cross(n);
    let m = [s[0], s[1], s[2], d[0], d[1], d[2], n[0], n[1], n[2], 0.0, 0.0, 0.0];
    let e = sphere(1.0, cfg.seg(16)).scale(hw, hw, hh).transform(&m);
    Manifold::batch_hull(&[at(&e, p0), at(&e, p1)])
}

#[derive(Clone, Copy)]
pub enum Axis {
    X,
    Y,
}

/// Torus of radius r and tube radius cr centered on the origin, its axis along X or Y (`_ring`).
pub fn ring(r: f64, cr: f64, axis: Axis) -> Manifold {
    let m = torus(r, cr, 8, 20);
    match axis {
        Axis::X => m.rotate(0.0, 90.0, 0.0),
        Axis::Y => m.rotate(90.0, 0.0, 0.0),
    }
}

/// Rope through the points: rods joined by spheres (`_rope`).
pub fn rope(pts: &[V3], rr: f64) -> Manifold {
    let mut parts: Vec<Manifold> =
        pts.windows(2).filter(|w| (w[1] - w[0]).len() > 0.05).map(|w| rod(w[0], w[1], rr, 8)).collect();
    parts.extend(pts.iter().take(pts.len().saturating_sub(1)).skip(1).map(|&p| at(&sphere(rr, 8), p)));
    union(&parts)
}

/// Rope lashing: two wraps (one thick one on FDM) round a vertical post of radius r at height z (`_lashing`).
pub fn lashing(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let lr = cfg.pick(0.35, 0.55);
    let turns = if cfg.fdm { 1 } else { 2 };
    let ring = torus(r + lr * 0.4, lr, 8, 20);
    let wraps: Vec<Manifold> =
        (0..turns).map(|k| ring.translate(x, y, z + (k as f64 - (turns - 1) as f64 / 2.0) * lr * 1.8)).collect();
    union(&wraps)
}

/// Revolved jar or jug (solid), with a handle toward +X (`jar`).
pub fn jar(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, handle: bool) -> Manifold {
    let rn = (0.5 * r).max(cfg.pick(0.6, 0.8));
    let fl = cfg.pick(0.4, 0.35);
    let rrim = rn + fl;
    let ft = cfg.pick(0.35, 0.9);
    let r = r.max(rrim + 0.3);
    let prof = vec![
        [0.0, -0.3],
        [0.75 * r, -0.3],
        [0.75 * r, 0.0],
        [r, 0.38 * h],
        [0.8 * r, 0.62 * h],
        [rn, 0.8 * h],
        [rn, h - ft - fl],
        [rrim, h - ft],
        [rrim, h],
        [0.0, h],
    ];
    let body = Manifold::revolve(&CrossSection::from_polygons(&[prof]), cfg.seg(32) as i32, 360.0).translate(x, y, z);
    let mut parts = vec![body];
    if handle {
        let hr = cfg.r_haft(0.45);
        let pts = [
            (rn - 0.2, 0.78 * h),
            (1.0 * r + hr, 0.76 * h),
            (1.1 * r + hr, 0.55 * h),
            (0.85 * r + hr * 0.5, 0.4 * h),
            (0.7 * r, 0.4 * h),
        ];
        parts.extend(pts.windows(2).map(|w| rod(v(x + w[0].0, y, z + w[0].1), v(x + w[1].0, y, z + w[1].1), hr, cfg.seg(12))));
        parts.extend(pts[1..pts.len() - 1].iter().map(|a| sphere(hr, cfg.seg(12)).translate(x + a.0, y, z + a.1)));
    }
    union(&parts)
}

/// The part of m within half-sizes hx x hy (`_clip`).
pub fn clip(m: &Manifold, hx: f64, hy: f64) -> Manifold {
    m.intersection(&bx(-hx, hx, -hy, hy, -1.0, 300.0))
}

/// Heights of a gable roof: the top and the underside of its ridge.
#[derive(Clone, Copy, Debug)]
pub struct GableInfo {
    pub ridge_top: f64,
    pub ridge_under: f64,
}

/// Rods through the points with a ball at each: one radius per point, or the last one for the rest.
pub fn chain(pts: &[V3], rs: &[f64], seg: usize) -> Manifold {
    let ball = |i: usize| at(&sphere(rs[i.min(rs.len() - 1)], seg), pts[i]);
    union(&(1..pts.len()).map(|i| hull(&[ball(i - 1), ball(i)])).collect::<Vec<_>>())
}

/// `k` different numbers below `n` in random order, as numpy's `Generator.choice(n, k, replace=False)` draws them.
pub fn pick_distinct(rng: &mut Rng, n: usize, k: usize) -> Vec<usize> {
    let k = k.min(n);
    let mut picks: Vec<usize> = Vec::with_capacity(k);
    for j in n - k..n {
        let i = rng.integers(0, j as i64 + 1) as usize;
        picks.push(if picks.contains(&i) { j } else { i });
    }
    for i in (1..k).rev() {
        picks.swap(i, rng.integers(0, i as i64 + 1) as usize);
    }
    picks
}

/// The list of a face, for adding to it.
pub fn face_mut<'a, T>(faces: &'a mut [(&'static str, Vec<T>)], face: &str) -> &'a mut Vec<T> {
    faces.iter_mut().find(|f| f.0 == face).map(|f| &mut f.1).unwrap_or_else(|| panic!("no list for the face {face}"))
}

/// [x0, y0, x1, y1] of the box around an outline.
pub fn section_bounds(x: &CrossSection) -> [f64; 4] {
    let r = x.bounds();
    let (a, b) = (r.min(), r.max());
    [a[0], a[1], b[0], b[1]]
}

/// Mean of the corners of a polygon.
pub fn mean2(poly: &[[f64; 2]]) -> [f64; 2] {
    scale2(poly.iter().fold([0.0; 2], |a, &b| add2(a, b)), 1.0 / poly.len() as f64)
}

/// Voronoi cells of `pts`, counterclockwise, in the order of the points; a cell that runs to infinity is empty.
pub fn voronoi(pts: &[[f64; 2]]) -> Vec<Vec<[f64; 2]>> {
    const FAR: f64 = 1e5;
    let mut order: Vec<usize> = (0..pts.len()).collect();
    pts.iter()
        .map(|&p| {
            order.sort_by(|&a, &b| len2(sub2(pts[a], p)).total_cmp(&len2(sub2(pts[b], p))));
            let mut cell = vec![[-FAR, -FAR], [FAR, -FAR], [FAR, FAR], [-FAR, FAR]];
            for &k in &order[1..] {
                let (d, mid) = (sub2(pts[k], p), scale2(add2(pts[k], p), 0.5));
                // the points beyond twice the reach of the cell cannot cut it
                if len2(d) > 2.0 * cell.iter().map(|&q| len2(sub2(q, p))).fold(0.0, f64::max) {
                    break;
                }
                let side: Vec<f64> = cell.iter().map(|q| (q[0] - mid[0]) * d[0] + (q[1] - mid[1]) * d[1]).collect();
                let mut cut = Vec::with_capacity(cell.len() + 1);
                for i in 0..cell.len() {
                    let j = (i + 1) % cell.len();
                    if side[i] <= 0.0 {
                        cut.push(cell[i]);
                    }
                    if (side[i] < 0.0 && side[j] > 0.0) || (side[i] > 0.0 && side[j] < 0.0) {
                        cut.push(add2(cell[i], scale2(sub2(cell[j], cell[i]), side[i] / (side[i] - side[j]))));
                    }
                }
                cell = cut;
            }
            // four seeds on one circle leave a corner twice
            let n = cell.len();
            let apart = |i: usize| len2(sub2(cell[i], cell[(i + 1) % n])) > 1e-7;
            let cell: Vec<[f64; 2]> = (0..n).filter(|&i| apart(i)).map(|i| cell[i]).collect();
            if cell.iter().any(|q| q[0].abs().max(q[1].abs()) > 0.99 * FAR) {
                return Vec::new();
            }
            cell
        })
        .collect()
}

/// Solid of the radius function `f(degrees, z)` from `z0` to `z1` round the axis, `nt` steps round and `nz` levels.
pub fn warped_column(f: impl Fn(f64, f64) -> f64, z0: f64, z1: f64, nz: usize, nt: usize) -> Manifold {
    let mut verts = Vec::with_capacity(nz * nt + 2);
    for k in 0..nz {
        let z = z0 + (z1 - z0) * k as f64 / (nz - 1) as f64;
        for i in 0..nt {
            let a = 360.0 * i as f64 / nt as f64;
            let (r, t) = (f(a, z).max(0.3), a.to_radians());
            verts.push(v(r * t.cos(), r * t.sin(), z));
        }
    }
    let (low, high, top) = (nz * nt, nz * nt + 1, (nz - 1) * nt);
    verts.extend([v(0.0, 0.0, z0), v(0.0, 0.0, z1)]);
    let mut tris = Vec::new();
    for i in 0..nt {
        let j = (i + 1) % nt;
        for k in (0..top).step_by(nt) {
            tris.extend([[k + i, k + j, k + nt + j], [k + i, k + nt + j, k + nt + i]]);
        }
        tris.extend([[low, j, i], [high, top + i, top + j]]);
    }
    from_triangles(&verts, &tris)
}

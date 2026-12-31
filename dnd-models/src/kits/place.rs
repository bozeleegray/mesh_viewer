//! Placing and joining parts: a local frame for primitives (`Local`), `frame`, two-bone limbs, flat-ended discs, parts
//! blended into one, and the finish of a figure that is a single field over its base.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, V3, v};
use crate::sdf::{smax, smin, Cone, Cuboid, Ellipsoid, Field, Prim, Sphere, Tube};
use crate::{Cfg, Manifold, Result};

/// Right-handed columns (u, v, w) with w along `dir` (`frame` of `sdf.py`).
pub fn frame(dir: V3, up: V3) -> M3 {
    let w = dir.unit();
    let up = if up.dot(w).abs() <= 0.95 {
        up
    } else if w[0].abs() < 0.9 {
        v(1.0, 0.0, 0.0)
    } else {
        v(0.0, 1.0, 0.0)
    };
    let u = up.cross(w).unit();
    M3([u, w.cross(u), w])
}

/// Axes of a paw or head: -y along `toes`, z toward `back` (its upper side).
pub fn facing(toes: V3, back: V3) -> M3 {
    let y = -toes.unit();
    let z = back.perp(y);
    M3([y.cross(z), y, z])
}

/// Places primitives given in a local frame: world = c + r * (s * local).
#[derive(Clone, Copy)]
pub struct Local {
    pub c: V3,
    pub r: M3,
    pub s: f64,
}

impl Local {
    pub fn new(c: V3, r: M3, s: f64) -> Local {
        Local { c, r, s }
    }
    pub fn p(&self, x: f64, y: f64, z: f64) -> V3 {
        self.c + self.r * v(x, y, z) * self.s
    }
    pub fn at(&self, q: V3) -> V3 {
        self.p(q[0], q[1], q[2])
    }
    pub fn sphere(&self, q: [f64; 3], r: f64) -> Sphere {
        Sphere(self.p(q[0], q[1], q[2]), r * self.s)
    }
    pub fn ell(&self, q: [f64; 3], radii: [f64; 3]) -> Ellipsoid {
        self.ell_r(q, radii, M3::ID)
    }
    /// Ellipsoid turned by `r` within the frame.
    pub fn ell_r(&self, q: [f64; 3], radii: [f64; 3], r: M3) -> Ellipsoid {
        Ellipsoid(self.p(q[0], q[1], q[2]), V3(radii) * self.s, self.r * r)
    }
    pub fn cone(&self, a: [f64; 3], b: [f64; 3], ra: f64, rb: f64) -> Cone {
        Cone(self.p(a[0], a[1], a[2]), self.p(b[0], b[1], b[2]), ra * self.s, rb * self.s)
    }
    pub fn cuboid(&self, q: [f64; 3], e: [f64; 3], round: f64) -> Cuboid {
        self.cuboid_r(q, e, round, M3::ID)
    }
    /// Cuboid turned by `r` within the frame.
    pub fn cuboid_r(&self, q: [f64; 3], e: [f64; 3], round: f64, r: M3) -> Cuboid {
        Cuboid(self.p(q[0], q[1], q[2]), V3(e) * self.s, round * self.s, self.r * r)
    }
    pub fn disc(&self, a: [f64; 3], b: [f64; 3], ra: f64, rb: f64, ease: f64) -> Disc {
        let s = self.s;
        Disc { a: self.p(a[0], a[1], a[2]), b: self.p(b[0], b[1], b[2]), ra: ra * s, rb: rb * s, ease: ease * s }
    }
    /// Smooth tube (`sculpt::vine`).
    pub fn vine(&self, pts: &[[f64; 3]], radii: &[f64]) -> Tube {
        let p: Vec<V3> = pts.iter().map(|q| self.p(q[0], q[1], q[2])).collect();
        let r: Vec<f64> = radii.iter().map(|r| r * self.s).collect();
        crate::kits::sculpt::vine(&p, &r)
    }
    /// Smooth tube through local points (`folk::curve`); radii in mm, not scaled.
    pub fn tube(&self, pts: &[[f64; 3]], radii: &[f64]) -> Tube {
        crate::kits::folk::curve(&pts.iter().map(|q| self.p(q[0], q[1], q[2])).collect::<Vec<_>>(), radii)
    }
    /// World direction (length 1) of a local one.
    pub fn dir(&self, x: f64, y: f64, z: f64) -> V3 {
        (self.r * v(x, y, z)).unit()
    }
    /// Local coordinates of a point.
    pub fn local(&self, p: V3) -> V3 {
        self.r.inv(p - self.c) / self.s
    }
}

/// (middle joint, end) of a two-bone limb from `root` toward `target`, bent toward `pole` (`two_bone` of `human.py`).
pub fn two_bone(root: V3, target: V3, l1: f64, l2: f64, pole: V3) -> (V3, V3) {
    let d = target - root;
    let dir = d.unit();
    let l = d.len().min(0.999 * (l1 + l2));
    let a = (l1 * l1 - l2 * l2 + l * l) / (2.0 * l);
    let side = (pole - dir * pole.dot(dir)).unit();
    (root + dir * a + side * (l1 * l1 - a * a).max(0.0).sqrt(), root + dir * l)
}

/// Flat-ended round section from a to b with radii ra, rb and eased edges (`Disc` of `lighthouse_keeper.py`).
pub struct Disc {
    pub a: V3,
    pub b: V3,
    pub ra: f64,
    pub rb: f64,
    pub ease: f64,
}

impl Disc {
    pub fn new(a: V3, b: V3, ra: f64, rb: f64) -> Disc {
        Disc { a, b, ra, rb, ease: 0.1 }
    }
}

impl Prim for Disc {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.ra.max(self.rb));
        (self.a.min(self.b) - r, self.a.max(self.b) + r)
    }
    fn at(&self, p: V3) -> f64 {
        let (d, q) = (self.b - self.a, p - self.a);
        let l = d.len();
        let t = q.dot(d) / l;
        let r = (q.dot(q) - t * t).max(0.0).sqrt();
        let k = (self.rb - self.ra) / l;
        let side = (r - self.ra - k * t.clamp(0.0, l)) / (1.0 + k * k).sqrt();
        smax(side, (-t).max(t - l), self.ease)
    }
}

/// Box round the parts of a union, `margin` wider on every side.
pub fn union_box(parts: &[Box<dyn Prim>], margin: f64) -> (V3, V3) {
    let (lo, hi) = parts.iter().map(|p| p.bbox()).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).expect("no parts");
    (lo - V3::splat(margin), hi + V3::splat(margin))
}

/// Distance to the parts blended with radius k.
pub fn union_at(parts: &[Box<dyn Prim>], k: f64, p: V3) -> f64 {
    parts.iter().map(|q| q.at(p)).reduce(|a, b| smin(a, b, k)).expect("no parts")
}

/// Parts blended into one primitive with radius k (`Union` of `human.py`). `folk::Union` has a closer box: the box sets the
/// grid of a field made from the parts, so a figure keeps the one it was made with.
pub struct Union(pub Vec<Box<dyn Prim>>, pub f64);

impl Prim for Union {
    fn bbox(&self) -> (V3, V3) {
        union_box(&self.0, 1.5 * self.1)
    }
    fn at(&self, p: V3) -> f64 {
        union_at(&self.0, self.1, p)
    }
}

/// Trim the field to the base, fill its voids, mesh it and set it on a beveled base (`finish` of `octopus.py`). A value
/// that is exactly zero can leave an edge that is not manifold; the surface is then moved by 0.4 micron and meshed again.
pub fn finish(cfg: &Cfg, mut f: Field, diam: f64) -> Result<Manifold> {
    let (r, h, r_top) = base_dims(diam);
    f.map(|p, d| {
        let rim = p[0].hypot(p[1]) - if p[2] < h + 1.0 { r_top - 0.1 } else { r - 0.1 };
        d.max(h - 0.6 - p[2]).max(rim)
    });
    f.fill_voids();
    let mut solid = f.to_solid();
    for _ in 0..5 {
        if solid.is_ok() {
            break;
        }
        f.map(|_, d| d + 4e-4);
        solid = f.to_solid();
    }
    let all = Manifold::batch_union(&[bevel_base(diam, cfg), solid?]);
    let parts = all.decompose();
    Ok(parts.into_iter().max_by(|a, b| a.volume().total_cmp(&b.volume())).unwrap_or(all))
}

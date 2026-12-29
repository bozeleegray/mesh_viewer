//! Creatures of a swarm on uneven ground: each stands or climbs where a ray meets the surface of its scene, and its hands
//! and feet are looked up on that surface, so that they touch it wherever the creature is.
use crate::geom::{M3, UP, V3, v};
use crate::sdf::{Field, Local};
use crate::{Result, sdf};

/// A creature's place: its frame (origin on the surface, -y ahead, z away from the surface) and the scene it stands on.
pub struct Perch<'a> {
    scene: &'a Field,
    pub l: Local,
}

impl<'a> Perch<'a> {
    /// Where the ray from a point inside the scene leaves it. `upright` turns the creature from the surface normal (0) to
    /// the vertical (1); `heading` must not run along that axis. `s` is its size.
    pub fn new(scene: &'a Field, from: V3, dir: V3, heading: V3, upright: f64, s: f64) -> Result<Perch<'a>> {
        let at =
            scene.surface_point(from, dir, 60.0).ok_or_else(|| format!("no surface on the way from {from:?} along {dir:?}"))?;
        let z = scene.normal(at).lerp(UP, upright).unit();
        let y = -heading.perp(z);
        Ok(Perch { scene, l: Local { c: at, r: M3([y.cross(z), y, z]), s } })
    }

    /// The surface over or under the local point (x, y), at most `reach` away from the creature's own floor; None where it
    /// falls off more steeply than that.
    pub fn floor(&self, x: f64, y: f64, reach: f64) -> Option<V3> {
        let from = self.l.p(v(x, y, -reach));
        self.scene.surface_point(from, self.l.r.0[2], 2.0 * reach * self.l.s)
    }

    /// `floor` for a foot or a hand of radius r (world mm), sunk a third into it; without a floor, the local point itself.
    pub fn touch(&self, x: f64, y: f64, r: f64) -> V3 {
        self.floor(x, y, 2.6).map_or(self.l.p(v(x, y, 0.0)), |p| p + self.l.r.0[2] * (0.67 * r))
    }
}

/// Three hooked fingers from the wrist along d, spread in the plane across `up`; the points bend down, away from `up`.
pub fn claws(f: &mut Field, wrist: V3, d: V3, up: V3, len: f64, r: f64, tip: f64) {
    let d = d.unit();
    let up = up.perp(d);
    let side = d.cross(up);
    for a in [-0.55_f64, 0.0, 0.55] {
        let e = d * a.cos() + side * a.sin();
        let q = [wrist, wrist + e * (0.55 * len) + up * (0.12 * len), wrist + e * len - up * (0.18 * len)];
        f.add(sdf::Tube::new(&q, &[r, r * 0.9, tip], true), 0.12);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sdf::Sphere;

    /// On the side of a ball: the creature's floor is the ball, its z axis points away from it, ahead is up.
    #[test]
    fn climbs_a_ball() {
        let mut f = Field::new(V3::splat(-12.0), V3::splat(12.0), 0.25);
        f.add(Sphere(V3::default(), 10.0), 0.0);
        let p = Perch::new(&f, V3::default(), v(1.0, 0.0, 0.0), UP, 0.0, 1.0).unwrap();
        assert!((p.l.c - v(10.0, 0.0, 0.0)).len() < 0.05);
        assert!((p.l.r * v(0.0, 0.0, 1.0) - v(1.0, 0.0, 0.0)).len() < 0.05);
        assert!((p.l.r * v(0.0, -1.0, 0.0) - UP).len() < 0.05);
        let foot = p.floor(2.0, -2.0, 2.6).unwrap();
        assert!((foot.len() - 10.0).abs() < 0.05 && foot[2] > 1.9);
        assert!((p.touch(2.0, -2.0, 0.6).len() - 10.4).abs() < 0.05);
        assert!(p.floor(9.0, 0.0, 2.6).is_none(), "the ball has fallen away there");
    }
}

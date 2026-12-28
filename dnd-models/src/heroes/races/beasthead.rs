//! Races whose head comes from an animal kit at a scale (#1320).
use crate::geom::{V3, rot, v};
use crate::heroes::core::{Body, Hero};
use crate::sdf::Local;

/// The place of an animal's head: its scale, its offset in units of the hero's head, and its pitch in degrees.
#[derive(Clone, Copy)]
pub struct Place {
    pub scale: f64,
    pub offset: [f64; 3],
    pub pitch: f64,
}

impl Place {
    /// The frame that the ops of the animal's head are given in.
    pub fn frame(&self, hero: &Hero) -> Local {
        let [x, y, z] = self.offset;
        Local { c: hero.ph(v(x, y, z)), r: hero.rh * rot(self.pitch, 0.0, 0.0), s: self.scale * hero.hs / 1.19 }
    }

    /// `Race::skull` from the center and radii of the animal's cranium in its own units.
    pub const fn skull(&self, c: [f64; 3], r: [f64; 3]) -> (V3, V3) {
        let (k, o) = (self.scale / 1.19, self.offset);
        (v(o[0] + c[0] * k, o[1] + c[1] * k, o[2] + c[2] * k), v(r[0] * k, r[1] * k, r[2] * k))
    }
}

/// `Race::skull` for a head that keeps its size on every body: its cranium (center, radii), and the offset of the head in
/// units of the hero's head.
pub const fn fixed_skull(body: &Body, cranium: (V3, V3), offset: [f64; 3]) -> (V3, V3) {
    let hs = body.scale * body.head_scale;
    let (V3(c), V3(r), o) = (cranium.0, cranium.1, offset);
    (v(c[0] / hs + o[0], c[1] / hs + o[1], c[2] / hs + o[2]), v(r[0] / hs, r[1] / hs, r[2] / hs))
}

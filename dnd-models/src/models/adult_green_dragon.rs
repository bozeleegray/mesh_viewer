//! Adult Green Dragon (#1039), Huge, on the 50 mm base: `kits::great_dragon` with the head of the Young Green Dragon. It stands in a
//! forest with a forefoot on a fallen trunk; the quiver before it no longer has an owner.
use crate::bases::{base_dims, Style};
use crate::geom::{rot, v, V3};
use crate::kits::bones::plain_skull;
use crate::kits::common::{leaf, mushroom_sized};
use crate::kits::deer::grass;
use crate::kits::dino::{fern, log};
use crate::kits::dragon_heads::Color;
use crate::kits::forest_folk::ivy;
use crate::kits::fungus::bracket;
use crate::kits::garb::quiver_ops;
use crate::kits::great_dragon::{adult_pose, build as dragon, up};
use crate::rng::Rng;
use crate::sdf::Op;
use crate::{Built, Cfg, Result};

/// Ends and radius of the trunk; the right forefoot rests on its middle.
const TRUNK: ([f64; 3], [f64; 3], f64) = ([-15.0, -8.3, 2.85], [1.0, -10.0, 2.85], 2.9);

/// Point on the bark at x, `turn` degrees forward from the top of the trunk, and the way out of it.
fn on_trunk(x: f64, turn: f64, out: f64) -> (V3, V3) {
    let (a, b, r) = TRUNK;
    let t = (x - a[0]) / (b[0] - a[0]);
    let (s, c) = turn.to_radians().sin_cos();
    let n = v(0.0, -s, c);
    let axis = up(x, a[1] + (b[1] - a[1]) * t, a[2]);
    (axis + n * (r * (1.0 - 0.12 * t) - 0.1 + out), n)
}

fn trunk(cfg: &Cfg) -> Vec<Op> {
    let (a, b, r) = TRUNK;
    let mut o = log(up(a[0], a[1], a[2]), up(b[0], b[1], b[2]), r, 10391);
    for (x, turn, r) in [(-12.6, 84.0, 1.2), (-10.6, 100.0, 1.0), (-9.4, 72.0, 0.95), (-1.6, 82.0, 1.15), (0.0, 98.0, 0.9)] {
        bracket(cfg, on_trunk(x, turn, 0.0).0, v(0.1, -1.0, 0.0), r, &mut o);
    }
    let line = [(-14.6, 62.0), (-13.0, 24.0), (-11.2, 40.0), (-9.6, 8.0), (-8.2, 26.0)].map(|(x, turn)| on_trunk(x, turn, 0.12).0);
    o.extend(ivy(cfg, &line, |p| p - up(p[0], -8.8, 2.85), 0.85));
    o
}

/// The forest floor: ferns, mushrooms, grass and leaves, a quiver and a skull.
fn floor(cfg: &Cfg) -> Vec<Op> {
    let mut rng = Rng::new(10392);
    let h = base_dims(50.0).1;
    let mut o = Vec::new();
    for (x, y, n, len, yaw) in [(-11.8, 9.0, 7, 5.0, 0.3), (-15.0, 2.6, 6, 3.6, 1.0), (9.2, -13.4, 6, 2.9, 0.6)] {
        o.extend(fern(cfg, [x, y], h, n, len, yaw, &mut rng));
    }
    for (x, y, s, cap, stem) in [(-6.8, 12.8, 1.7, 0.95, 1.5), (-5.0, 14.2, 1.3, 0.9, 1.2), (-7.4, 14.8, 1.1, 0.9, 1.1), (-13.6, -3.2, 1.6, 0.9, 1.4), (-15.2, -3.8, 1.1, 0.95, 1.0)] {
        o.extend(mushroom_sized(cfg, up(x, y, -0.2), v(0.06 * (x + 9.0), -0.05, 1.0), s, cap, stem));
    }
    for (x, y) in [(-16.0, -1.4), (-16.2, 6.4), (3.8, -12.2), (12.0, -10.0), (-13.4, -13.0)] {
        o.extend(grass(cfg, up(x, y, -0.2), &mut rng));
    }
    o.extend(quiver_ops(cfg, up(4.6, -15.4, 0.85), up(-0.4, -16.0, 1.05), 1.05, 4, 1.0, 10393));
    o.extend(plain_skull(cfg, up(-9.8, -14.4, 0.95), rot(-10.0, 8.0, -12.0), 0.62, None));
    for (x, y, deg) in [(-4.4, -13.6, 20.0f64), (-6.6, -15.8, 130.0), (6.6, -11.4, 250.0), (-12.6, 5.0, 80.0), (-9.4, 6.2, 310.0), (2.4, -17.6, 190.0), (-9.6, 15.0, 45.0)] {
        let (s, c) = deg.to_radians().sin_cos();
        o.extend(leaf(cfg, up(x, y, 0.2), v(0.12 * c, -0.14, 1.0), v(c, s, 0.05), 1.15));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut pose = adult_pose();
    pose.head.1 = [20.0, 10.0];
    let mut scene = trunk(cfg);
    scene.extend(floor(cfg));
    dragon(cfg, Color::Green, 10390, &pose, Style::Earth, &scene, &[])
}

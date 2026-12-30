//! Thorn Wall (#1599), the corner, 1x1: joints at +X and +Y, summer on the outer sides -Y and -X. A trunk of wound briars stands
//! in the corner, and three hoops spring from it. Piece: wall.
use crate::geom::{v, V3};
use crate::kits::arctic_village::snow_cap;
use crate::kits::fey::{rose, GROUND};
use crate::kits::fey_thorn::{briar_leaves, hip, hoop_points, rime, thorn_hoop, thorn_post, thorn_socket, two_seasons, wound, POST, POST_L};
use crate::kits::underdark::filled;
use crate::kits::village::{bx, clean, diff, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Result};

/// Half the plate.
const E: f64 = 12.5;
/// Axis of the trunk: its foot, its bend, its crown.
const TRUNK: [[f64; 3]; 4] = [[-3.4, -3.4, 0.6], [-3.0, -3.4, 10.0], [-4.4, -3.4, 20.0], [-2.6, -3.4, 30.0]];

/// Hoops: x and y of either foot, height.
const HOOPS: [[f64; 5]; 5] = [
    [-9.4, -2.6, 1.0, -9.2, 17.0],
    [-9.0, 6.6, -4.0, -4.0, 22.0],
    [-4.4, -4.0, 7.6, -8.8, 22.6],
    [-3.0, 1.4, 5.4, 1.4, 30.0],
    [1.4, 6.0, 0.4, -4.0, 27.0],
];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1600);
    let ends = [[E, 0.0, 0.0], [0.0, E, 90.0]];
    let keep = [[0.0, 0.0, 8.0], [8.0, 0.0, 6.4], [0.0, 8.0, 6.4], [9.4, 9.4, 3.4]];
    let mut parts = vec![two_seasons(cfg, 1.0, 1.0, &keep, &[[8.6, 8.6, 4.4, 4.2], [6.6, 6.6, 3.0, 2.4]], 2, &mut rng)];
    parts.extend(ends.map(|e| thorn_post(cfg, e, &mut rng)));
    parts.push(wound(cfg, &TRUNK.map(V3), &[4.0, 3.2, 2.6, 1.8], 4, 1.3, 1.4, &mut rng, 5));
    for (k, [x0, y0, x1, y1, h]) in HOOPS.into_iter().enumerate() {
        let (a, b) = (v(x0, y0, GROUND - 0.4), v(x1, y1, GROUND - 0.4));
        parts.push(thorn_hoop(cfg, a, b, h, 0.0, if k % 2 == 0 { 1.5 } else { 1.3 }, &mut rng, 4));
        let line = hoop_points(a, b, h, 0.0);
        if k < 3 {
            let out = [v(-1.0, -1.0, 0.3), v(-1.0, -0.2, 0.3), v(-0.2, -1.0, 0.3)][k];
            parts.push(briar_leaves(cfg, &line, out, 3.4, 1, &mut rng));
            parts.push(rose(cfg, line[4] + out.unit() * 1.0, out, 2.6));
            parts.push(rose(cfg, line[if k == 1 { 6 } else { 2 }] + out.unit() * 1.0, out, 2.2));
        } else {
            let back = v(1.0, 1.0, 0.0);
            parts.extend([2, 3, 5, 6].map(|i| rime(cfg, line[i] + back * 0.5, back, 3.0)));
            parts.push(snow_cap(cfg, line[4][0], line[4][1], line[4][2] + 0.4, 2.6, 2.2, 1.4));
        }
    }
    let top = V3(TRUNK[3]);
    parts.extend([rose(cfg, top + v(0.0, 0.0, 1.6), v(-0.5, -0.5, 1.0), 3.4), hip(cfg, top + v(-2.4, 1.6, -3.0), 1.3)]);
    parts.extend([(6.0, 5.2, 9.0), (5.2, 7.0, 17.0), (8.0, 5.0, 19.0)].map(|(x, y, z)| rime(cfg, v(x, y, z), v(1.0, 1.0, 0.0), 3.2)));
    // over the posts the joints stay free
    let free = [bx(E - POST_L + 1.8, 20.0, -E, E, POST, 60.0), bx(-E, E, E - POST_L + 1.8, 20.0, POST, 60.0)];
    let wall = diff(&(&union(&parts) ^ &bx(-E, E, -E, E, 0.0, 60.0)), &[free.to_vec(), ends.map(|e| thorn_socket(cfg, e)).to_vec()].concat());
    filled(vec![("wall", clean(&wall, 15.0))])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::fey_thorn::JOINT;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(build);
    }

    /// The hoops stand on the plate with their thorns, the space over both sockets is free, and the clip lies in it.
    #[test]
    fn the_corner_fits() {
        assert!(HOOPS.iter().all(|h| h[..4].iter().all(|q| q.abs() + 1.5 < E)));
        assert!(E - POST_L + 1.8 < E - JOINT[3] - JOINT[2] - 0.4);
    }
}

//! Thorn Wall (#1599), the corner, 1x1: joints at +X and +Y, summer on the outer sides -Y and -X. A trunk of wound briars stands
//! in the corner, and three hoops spring from it. Piece: wall.
use crate::geom::{rot, v, V3};
use crate::kits::fey::{rose, GROUND};
use crate::kits::fey_thorn::{briar_leaves, hip, hoop_points, rime_behind, snow_on, thorn_hoop, thorn_post, thorn_socket, two_seasons, wound, POST, POST_L};
use crate::kits::underdark::filled;
use crate::kits::village::{bx, clean, diff, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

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
    let posts = ends.map(|e| thorn_post(cfg, e, &mut rng));
    let [canes, summer] = briars(cfg, &mut rng);
    parts.extend(winter(cfg, &posts, &canes));
    parts.extend([posts.to_vec(), canes, summer].concat());
    // over the posts the joints stay free
    let free = [bx(E - POST_L + 1.8, 20.0, -E, E, POST, 60.0), bx(-E, E, E - POST_L + 1.8, 20.0, POST, 60.0)];
    let wall = diff(&(&union(&parts) ^ &bx(-E, E, -E, E, 0.0, 60.0)), &[free.to_vec(), ends.map(|e| thorn_socket(cfg, e)).to_vec()].concat());
    filled(vec![("wall", clean(&wall, 15.0))])
}

/// The trunk and the hoops in their order, and on them the roses, leaves and the hip of the summer side.
fn briars(cfg: &Cfg, rng: &mut Rng) -> [Vec<Manifold>; 2] {
    let mut wood = vec![wound(cfg, &TRUNK.map(V3), &[4.0, 3.2, 2.6, 1.8], 4, 1.3, 1.4, rng, 5)];
    let mut summer = Vec::new();
    for (k, hoop) in HOOPS.into_iter().enumerate() {
        let (a, b) = feet(hoop);
        wood.push(thorn_hoop(cfg, a, b, hoop[4], 0.0, if k % 2 == 0 { 1.5 } else { 1.3 }, rng, 4));
        if k < 3 {
            let line = hoop_points(a, b, hoop[4], 0.0);
            let out = [v(-1.0, -1.0, 0.3), v(-1.0, -0.2, 0.3), v(-0.2, -1.0, 0.3)][k];
            summer.push(briar_leaves(cfg, &line, out, 3.4, 1, rng));
            summer.push(rose(cfg, line[4] + out.unit() * 1.0, out, 2.6));
            summer.push(rose(cfg, line[if k == 1 { 6 } else { 2 }] + out.unit() * 1.0, out, 2.2));
        }
    }
    let top = V3(TRUNK[3]);
    summer.extend([rose(cfg, top + v(0.0, 0.0, 1.6), v(-0.5, -0.5, 1.0), 3.4), hip(cfg, top + v(-2.4, 1.6, -3.0), 1.3)]);
    [wood, summer]
}

fn feet([x0, y0, x1, y1, _]: [f64; 5]) -> (V3, V3) {
    (v(x0, y0, GROUND - 0.4), v(x1, y1, GROUND - 0.4))
}

/// Rime and snow on the two hoops and the posts of the inner side, which looks along (1, 1).
fn winter(cfg: &Cfg, posts: &[Manifold], canes: &[Manifold]) -> Vec<Manifold> {
    // turned so that the inner side looks along +Y
    let wood = (&union(posts) + &union(canes)).rotate(0.0, 0.0, 45.0);
    let inner = |p: V3, l: f64| rime_behind(cfg, &wood, rot(0.0, 0.0, 45.0) * p, l).rotate(0.0, 0.0, -45.0);
    let mut out = Vec::new();
    for k in [3, 4] {
        let (a, b) = feet(HOOPS[k]);
        let line = hoop_points(a, b, HOOPS[k][4], 0.0);
        out.extend([2, 3, 5, 6].map(|i| inner(line[i], 3.0)));
        out.push(snow_on(cfg, &canes[k + 1], line[4], [2.6, 2.2, 1.4]));
    }
    out.extend([(6.0, 5.2, 9.0), (5.2, 7.0, 17.0), (8.0, 5.0, 19.0)].map(|(x, y, z)| inner(v(x, y, z), 3.2)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::fey_thorn::{hidden_or_loose, JOINT};
    use crate::kits::village::bounds;

    /// Rime and snow are neither buried in the briars nor beside them, and stay on the plate.
    #[test]
    fn the_winter_shows() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1600);
            let posts = [[E, 0.0, 0.0], [0.0, E, 90.0]].map(|e| thorn_post(cfg, e, rng));
            let [canes, _] = briars(cfg, rng);
            let under = &union(&posts) + &union(&canes);
            let snow = winter(cfg, &posts, &canes);
            assert_eq!(hidden_or_loose(&under, &snow), [""; 0], "fdm {fdm}");
            // no more than the tip of a needle is cut off at the edge
            assert!(snow.iter().all(|m| bounds(m)[3].max(bounds(m)[4]) < E + 0.5));
        }
    }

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

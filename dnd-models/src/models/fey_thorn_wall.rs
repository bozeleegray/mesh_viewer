//! Thorn Wall (#1599), 2x1, the straight module: briars woven between two posts. Roses on the summer side (-Y), rime and snow on
//! the winter side. In the middle hangs a knight who tried to cut his way through. Pieces: wall, clip (for the joint to the next
//! module; the corner is `fey_thorn_wall_corner`, the gate `fey_thorn_gate`).
use crate::geom::{v, V3};
use crate::kits::fey::{bramble, rose, GROUND};
use crate::kits::fey_thorn::{at, briar_leaves, hip, hoop_points, knight, rime_behind, snow_on, thorn_clip, thorn_hoop, thorn_post, thorn_socket, two_seasons, POST, POST_L};
use crate::kits::underdark::{filled, rock};
use crate::kits::village::{bx, clean, diff, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half the plate.
const HALF: [f64; 2] = [25.2, 12.5];
/// Middle of the knight and the plane of the canes behind him.
const KNIGHT: [f64; 2] = [0.6, -1.6];
const BACK: f64 = 2.6;

/// Hoops of the wall: x of the feet, y of the feet, height, sway of the crown.
const HOOPS: [[f64; 5]; 8] = [
    [-15.0, -2.0, BACK, 27.0, 0.6],
    [2.0, 15.0, BACK, 27.6, 0.4],
    [-9.0, 9.6, BACK + 0.9, 30.6, -0.6],
    [-12.4, 5.0, BACK + 2.0, 23.0, -1.0],
    [-4.0, 12.6, BACK + 2.0, 21.6, -1.0],
    [-15.6, -7.4, -2.6, 23.6, 1.4],
    [7.6, 15.6, -2.6, 22.6, 1.4],
    [-7.0, 7.0, BACK + 1.6, 15.6, 0.0],
];

/// Canes from post to post across the knight: x, y, z.
const ACROSS: [[[f64; 3]; 5]; 3] = [
    [[-17.0, -3.0, 5.0], [-8.0, -4.2, 8.6], [0.4, -4.4, 9.8], [8.0, -4.6, 13.6], [17.0, -2.8, 18.6]],
    [[-17.0, -2.8, 20.0], [-8.6, -4.0, 16.8], [0.0, -4.7, 15.8], [8.0, -4.2, 11.0], [17.0, -3.0, 6.0]],
    [[-17.0, 2.4, 10.0], [-8.0, 3.4, 16.0], [0.0, 2.6, 19.6], [8.0, 3.2, 17.0], [17.0, 2.4, 12.0]],
];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1599);
    let [hx, hy] = HALF;
    let ends = [[hx, 0.0, 0.0], [-hx, 0.0, 180.0]];
    let mut keep: Vec<[f64; 3]> = (-3..=3).map(|k| [6.6 * f64::from(k), 0.0, 6.4]).collect();
    keep.extend([[-20.0, 9.0, 3.6], [-10.0, 9.0, 3.6], [0.0, 9.0, 3.6], [10.0, 9.0, 3.6], [20.0, 9.0, 3.6]]);
    let drifts = [[-18.0, 9.0, 7.0, 3.2], [-6.0, 9.4, 8.0, 2.9], [7.0, 8.8, 7.6, 3.4], [18.4, 9.4, 6.4, 2.9]];
    let mut parts = vec![two_seasons(cfg, 2.0, 1.0, &keep, &drifts, 4, &mut rng)];
    let posts = ends.map(|e| thorn_post(cfg, e, &mut rng));
    parts.push(rock(cfg, &knight(cfg, &at(v(KNIGHT[0], KNIGHT[1], GROUND - 0.2), 0.0, 1.0)), 0.13));
    let canes = briars(cfg, &mut rng);
    parts.extend(summer(cfg, &mut rng));
    parts.extend(winter(cfg, &posts, &canes));
    parts.extend(posts);
    parts.extend(canes);
    // over the posts the joints stay free
    let free = ends.map(|[x, ..]| bx(x - POST_L - 0.8, x + POST_L + 0.8, -hy, hy, POST, 60.0));
    let wall = diff(&(&union(&parts) ^ &bx(-hx, hx, -hy, hy, 0.0, 60.0)), &[free.to_vec(), ends.map(|e| thorn_socket(cfg, e)).to_vec()].concat());
    filled(vec![("wall", clean(&wall, 15.0)), ("clip", thorn_clip(cfg, -hx + POST_L / 2.0))])
}

fn feet([x0, x1, y, ..]: [f64; 5]) -> [V3; 2] {
    [v(x0, y, GROUND - 0.4), v(x1, y, GROUND - 0.4)]
}

/// The hoops and the canes across them.
fn briars(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out: Vec<Manifold> = HOOPS
        .iter()
        .enumerate()
        .map(|(k, &h)| {
            let [a, b] = feet(h);
            thorn_hoop(cfg, a, b, h[3], h[4], [1.7, 1.5, 1.3][k % 3], rng, 4)
        })
        .collect();
    out.extend(ACROSS.iter().map(|p| bramble(cfg, &p.map(V3), 1.3, rng, 4)));
    // two canes that cross behind him and carry his back
    for s in [-1.0, 1.0] {
        let p = [[-13.0, 3.4, 1.6], [-7.0, 2.4, 9.0], [0.0, 1.6, 16.4], [6.0, 2.4, 22.6], [9.6, 3.2, 27.6]].map(|[x, y, z]| v(s * x, y, z));
        out.push(bramble(cfg, &p, 1.4, rng, 4));
    }
    out
}

/// Roses, leaves and hips on the front.
fn summer(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let front = v(0.0, -1.0, 0.25);
    let mut out: Vec<Manifold> = [[-13.4, -4.4, 24.4, 2.7], [-9.6, -4.6, 16.0, 2.2], [-12.4, -4.6, 7.6, 2.5], [12.4, -4.4, 23.4, 2.5], [9.4, -5.4, 11.6, 2.3], [14.4, -4.4, 15.6, 2.6], [-20.4, -5.4, 12.0, 2.5], [20.6, -5.4, 19.4, 2.6], [19.0, -5.6, 6.0, 2.2]]
        .into_iter()
        .map(|[x, y, z, r]| rose(cfg, v(x, y, z), front, r))
        .collect();
    for h in [HOOPS[5], HOOPS[6]] {
        let [a, b] = feet(h);
        out.push(briar_leaves(cfg, &hoop_points(a, b, h[3], h[4]), front, 3.6, 1, rng));
    }
    for p in &ACROSS[..2] {
        let line: Vec<V3> = p.windows(2).flat_map(|w| [V3(w[0]), V3(w[0]).lerp(V3(w[1]), 0.5)]).collect();
        out.push(briar_leaves(cfg, &line, front, 3.0, 2, rng));
    }
    out.extend([[-4.6, 1.2, 28.8], [5.0, 1.6, 29.0]].map(|[x, y, z]| hip(cfg, v(x, y, z), 1.3)));
    out
}

/// Rime on the canes of the back, snow on their crowns.
fn winter(cfg: &Cfg, posts: &[Manifold], canes: &[Manifold]) -> Vec<Manifold> {
    let wood = &union(posts) + &union(canes);
    let mut out = Vec::new();
    for i in [0, 1, 2, 3, 4, 7] {
        let h = HOOPS[i];
        let [a, b] = feet(h);
        let p = hoop_points(a, b, h[3], h[4]);
        out.extend([1, 2, 3, 5, 6, 7].map(|k| rime_behind(cfg, &wood, p[k], if k % 2 == 0 { 3.4 } else { 2.8 })));
        // the lowest one is sheltered by the canes over it
        if i != 7 {
            out.push(snow_on(cfg, &canes[i], p[4], [3.4, 1.7, 1.5]));
        }
    }
    for (x, z) in [(-20.4, 8.0), (-18.6, 17.0), (20.0, 12.0), (18.8, 20.0), (22.0, 5.0)] {
        out.push(rime_behind(cfg, &wood, v(x, 5.0, z), 3.4));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::fey_thorn::hidden_or_loose;
    use crate::kits::village::bounds;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(build);
    }

    /// Rime and snow are neither buried in the briars nor beside them, and stay on the plate.
    #[test]
    fn the_winter_shows() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1599);
            let posts = [[HALF[0], 0.0, 0.0], [-HALF[0], 0.0, 180.0]].map(|e| thorn_post(cfg, e, rng));
            let canes = briars(cfg, rng);
            let under = &union(&posts) + &union(&canes);
            let snow = winter(cfg, &posts, &canes);
            assert_eq!(hidden_or_loose(&under, &snow), [""; 0], "fdm {fdm}");
            assert!(snow.iter().all(|m| bounds(m)[4] < HALF[1]));
        }
    }

    /// Canes, roses and the knight stay on the plate; the canes across him touch his breastplate and end in the posts.
    #[test]
    fn the_thicket_fits() {
        assert!(HOOPS.iter().all(|h| h[0] > -HALF[0] + 3.4 && h[1] < HALF[0] - 3.4 && h[2] + h[4].abs() + 3.6 < HALF[1]));
        for p in ACROSS {
            assert!(p[0][0] < -(HALF[0] - POST_L) - 1.4 && p[4][0] > HALF[0] - POST_L + 1.4);
        }
        let chest = KNIGHT[1] - 0.2 - 2.5;
        assert!(ACROSS[1][2][1] + 1.3 > chest && ACROSS[2][2][1] - 1.3 < KNIGHT[1] + 2.3 + 1.0);
    }
}

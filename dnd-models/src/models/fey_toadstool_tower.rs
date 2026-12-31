//! Toadstool Watchtower (#1600), 1x1: a tall toadstool that leans under its cap. Steps wind up the stem to a small door below the
//! lookout, where a figure on a 25 mm base has room between four thin stalks. They carry the lift-off cap. At the foot a saddled
//! snail is tied to a post. Pieces: tower, cap.
use crate::geom::{v, M3, UP, V3};
use crate::kits::cavern::path;
use crate::kits::fey::*;
use crate::kits::folk::Local;
use crate::kits::forest::small_toadstool;
use crate::kits::jungle::leaf;
use crate::kits::reef_growth::{facing, squarish};
use crate::kits::underdark::{ball, filled, polar, profile, rock, stool, turn, up};
use crate::kits::village::{bx, chain, cone, cyl, diff, hull, place, prism_on, sphere, torus, union, warped_column};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half the plate.
const H: f64 = 12.5;
/// Axis of the stem; it stands to the right and behind the middle, so that the snail has room.
const AXIS: [f64; 2] = [1.9, 2.6];
/// Floor of the guard room, its radius, and the height at which it closes at 45 degrees.
const FZ: f64 = 2.6;
const ROOM: [f64; 2] = [5.4, 27.0];
const DOOR: [f64; 2] = [8.4, 30.5];
/// The stem widens from here to the ledge, whose top is the lookout.
const FLARE: f64 = 33.6;
const LEDGE: f64 = 46.0;
/// Underside of the cap: 33 mm of headroom.
const ZC: f64 = LEDGE + 33.0;
/// The stalks stand on the diagonals, outside a base of 25 mm: place in x and y, and how deep they reach into the cap.
const POST: f64 = 9.65;
const PIN: f64 = 1.9;
/// How square the ledge is (`squarish`).
const SQUARE: f64 = 6.0;
/// The cap: half its width and how square it is, by the height over its underside.
const CAP: [[f64; 3]; 10] = [
    [0.0, 12.3, 8.0],
    [0.8, 12.5, 8.0],
    [3.4, 12.5, 7.0],
    [6.2, 11.9, 5.0],
    [8.8, 10.8, 3.8],
    [11.0, 9.2, 3.0],
    [13.0, 7.1, 2.5],
    [14.6, 4.6, 2.2],
    [15.4, 2.6, 2.0],
    [15.8, 0.9, 2.0],
];

fn post_r(cfg: &Cfg) -> f64 {
    cfg.pick(1.0, 1.1)
}

fn stem_wall() -> Round {
    Round { x: AXIS[0], y: AXIS[1], prof: vec![[GROUND - 0.3, 9.0], [4.5, 8.2], [10.0, 7.8], [22.0, 7.6], [FLARE, 7.8]] }
}

/// Radius of the cap at an angle (0 = front) and a height over its underside.
fn cap_r(ang: f64, z: f64) -> f64 {
    let col = |i: usize| profile(&CAP.map(|q| [q[0], q[i]]), z);
    squarish([col(1); 2], col(2), ang)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1600);
    let tower = tower(cfg, &mut rng);
    filled(vec![("tower", tower), ("cap", cap(cfg, &mut rng))])
}

fn tower(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let wall = stem_wall();
    let [x, y] = AXIS;
    let [w, h] = DOOR;
    let mut shell = vec![
        wall.solid(cfg, 0.0, GROUND - 0.3, FLARE + 0.6),
        lookout(cfg),
        steps(cfg, &wall),
        wall.bead(cfg, FLARE - 0.2, 0.7),
        &round_arch(cfg, w + 3.0, h + 1.5, FZ, -24.0, y - 2.0).translate(x, 0.0, 0.0) ^ &wall.solid(cfg, 0.9, FZ - 0.3, FLARE + 1.3),
    ];
    let [r, zr] = ROOM;
    let mut cuts = vec![
        round_arch(cfg, w, h, FZ, -24.0, y - 3.0).translate(x, 0.0, 0.0),
        cyl(x, y, FZ, r, zr - FZ, cfg.seg(64)),
        cone(x, y, zr - 0.01, r, 0.05, r - 0.05, cfg.seg(64)),
    ];
    let mut bars = Vec::new();
    for [ang, z, r] in [[140.0, 22.0, 2.0], [205.0, 28.4, 1.9]] {
        let [frame, pane, bar] = wall.window(cfg, ang, z, r);
        shell.push(frame);
        cuts.push(pane);
        bars.push(bar);
    }
    // the door at the head of the steps
    let [ring, recess] = wall.sprite_door(cfg, 279.0, 30.2, 2.3);
    cuts.push(recess);
    let shell = &diff(&union(&shell), &cuts) + &ring;

    let mut out = vec![shell, stool(cfg, x + 1.6, y + 2.4, FZ, 4.4, 1.7)];
    out.extend(bars);
    out.push(wall.creeper(cfg, &[[86.0, 13.0], [97.0, 18.0], [88.0, 24.0], [99.0, 30.0]], rng, 3, 2.4));
    out.push(wall.creeper(cfg, &[[-70.0, 6.0], [-62.0, 11.0], [-72.0, 16.0], [-64.0, 21.0]], rng, 3, 2.2));
    out.extend([[97.0, 18.0, 1.6], [98.0, 29.0, 1.9], [-64.0, 20.5, 1.7]].map(|[a, z, r]| wall.daisy(cfg, a, z, r, 6)));
    out.extend(foot(cfg, rng));
    &union(&out) ^ &bx(-H, H, -H, H, 0.0, 120.0)
}

/// The ledge on gills that rise at 45 degrees from the stem, with planks, a hatch, and the stalks for the cap.
fn lookout(cfg: &Cfg) -> Manifold {
    let edge = |a: f64, g: f64| polar(0.0, 0.0, squarish([H; 2], SQUARE, a) - g, a);
    let [x, y] = AXIS;
    let outline: Vec<[f64; 2]> = (0..96).map(|i| edge(3.75 * f64::from(i), 0.0)).collect();
    let plate = prism_on(&outline, LEDGE - 1.0, LEDGE, M3::ID, V3::splat(0.0));
    let mut m = vec![hull(&[cyl(x, y, FLARE, 7.7, 0.1, cfg.seg(72)), plate])];
    let r = cfg.pick(0.5, 0.65);
    let n = cfg.choose(28, 20);
    for k in 0..n {
        let a = 360.0 * k as f64 / n as f64;
        m.push(chain(&[up(polar(x, y, 7.6, a), FLARE + 0.3), up(edge(a, r), LEDGE - 1.0 - r)], &[r], 10));
    }
    let g = 0.5 * cfg.pick(0.35, 0.5);
    let (z0, z1) = (LEDGE - 0.35, LEDGE + 1.0);
    let mut cuts: Vec<Manifold> = (-3..=3).map(|k| 3.6 * f64::from(k)).map(|q| bx(q - g, q + g, -13.0, 13.0, z0, z1)).collect();
    cuts.push(&cyl(0.0, 4.6, z0, 3.6 + g, z1 - z0, cfg.seg(40)) - &cyl(0.0, 4.6, z0 - 1.0, 3.6 - g, 4.0, cfg.seg(40)));
    let floor = diff(&union(&m), &cuts);
    let post = |[sx, sy]: [f64; 2]| cyl(sx * POST, sy * POST, LEDGE - 0.6, post_r(cfg), ZC + PIN - LEDGE + 0.6, cfg.seg(24));
    union(&[vec![floor], [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(post).to_vec()].concat())
}

/// Steps in relief that wind up the stem from the right of the door, and the landing before the small door.
fn steps(cfg: &Cfg, wall: &Round) -> Manifold {
    let step = |a: f64, z: f64, w: f64, out: f64| {
        let r = wall.r(z);
        let tread = bx(-w, w, -r - out, 1.0 - r, z - 0.8, z);
        // the underside rises at 45 degrees
        turn(&hull(&[tread, bx(-w, w, -r - 0.1, 1.0 - r, z - 0.9 - out, z)]), wall.x, wall.y, a)
    };
    let mut m: Vec<Manifold> = (0..16).map(f64::from).map(|k| step(64.0 + 13.0 * k, 3.6 + 1.5 * k, 1.35, 2.1)).collect();
    m.push(step(277.0, 27.6, 2.6, 2.3));
    // a toadstool marks the foot of the steps
    let [x, y] = polar(wall.x, wall.y, 9.6, 52.0);
    m.push(small_toadstool(cfg, x, y, GROUND, 2.6, 1.3));
    union(&m)
}

/// The snail at its post, stepping stones, a flower and toadstools in the corners.
fn foot(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let l = Local(v(-8.6, -4.2, GROUND - 0.1), M3::ID, 1.85);
    let post = [-4.3, -10.6];
    let t = cfg.pick(0.4, 0.55);
    let tie = up(post, 7.0);
    let halter = l.p(0.0, -2.35, 1.1);
    vec![
        meadow(cfg, 1.0, 1.0, rng, &[[AXIS[0], AXIS[1], 10.4], [-8.6, -4.2, 5.6], [-4.3, -10.6, 1.6], [2.2, -9.6, 3.0], [10.0, -10.0, 2.0], [-10.2, 10.2, 2.4]], &[], 2),
        rock(cfg, &snail_mount(cfg, &l), 0.14),
        branch(cfg, &[up(post, GROUND - 0.3), v(post[0] + 0.3, post[1], 6.0), up(post, 9.4)], [1.15, 0.95], 0, 0.0, rng),
        torus(1.05, t, 10, cfg.seg(24)).translate(tie[0], tie[1], tie[2]),
        chain(&[halter + v(0.6 * l.s, 0.0, 0.0), halter.lerp(tie, 0.6) - UP * 1.1, tie - v(0.9, 0.0, 0.0)], &[t], cfg.seg(10)),
        path(&[[1.7, -8.2], [2.9, -11.0]], rng, GROUND, [1.4, 1.7]),
        flower(cfg, 10.0, -10.0, GROUND, 15.0, 2.4, [-0.2, 0.2], rng),
        small_toadstool(cfg, -10.2, 10.2, GROUND, 5.0, 2.1),
        small_toadstool(cfg, -11.0, 6.8, GROUND, 2.4, 1.2),
        small_toadstool(cfg, 11.1, 10.9, GROUND, 2.2, 1.2),
    ]
}

/// The cap: a square cushion on four stalks, hollow at 45 degrees with gills in the hollow, spots and a leaf for a flag on top.
fn cap(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let top = CAP[CAP.len() - 1][0];
    let (nz, nt) = if cfg.draft { (20, 112) } else { (64, 336) };
    let body = warped_column(|a, z| cap_r(a + 90.0, z), 0.0, top, nz, nt);
    let gills = |a: f64, z: f64| {
        let r = MOUTH - z;
        r + 0.035 * r * (28.0 * a).to_radians().cos()
    };
    let mut cuts = vec![warped_column(gills, -0.01, MOUTH - 0.4, nz / 2, nt)];
    let r = post_r(cfg) + 0.3;
    for [sx, sy] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
        cuts.push(cyl(sx * POST, sy * POST, -1.0, r, PIN + 1.1, cfg.seg(24)));
    }
    let p = |a: f64, z: f64| up(polar(0.0, 0.0, cap_r(a, z), a), z);
    let mut m = vec![body];
    for (k, z) in [6.4, 10.4, 5.4, 12.4, 6.8, 9.6, 5.8, 11.6, 7.4, 13.8].into_iter().enumerate() {
        let a = 137.5 * k as f64 + 20.0;
        let n = (p(a + 1.0, z) - p(a - 1.0, z)).cross(p(a, z + 0.3) - p(a, z - 0.3));
        let q = rng.uniform(1.3, 2.1);
        m.push(place(&sphere(q, cfg.seg(24)).scale(1.0, 1.0, 0.42), facing(n), p(a, z)));
    }
    // the flag
    m.push(chain(&[v(0.0, 0.0, top - 1.0), v(0.2, 0.0, top + 4.0), v(0.0, 0.0, top + 8.6)], &[1.0, 0.75], cfg.seg(16)));
    m.push(leaf(cfg, v(1.7, 0.0, top + 6.4), v(0.0, -1.0, 0.0), v(1.0, 0.0, -0.15), 5.6, 3.6));
    m.push(ball(cfg, 0.0, 0.0, top + 8.9, 1.05, [1.0; 3], 16));
    (&diff(&union(&m), &cuts) ^ &bx(-H, H, -H, H, 0.0, 40.0)).translate(0.0, 0.0, ZC)
}

/// Radius of the hollow of the cap at its mouth.
const MOUTH: f64 = 10.4;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::T;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(build);
    }

    /// A 25 mm base stands between the stalks, stalks and sockets have wall round them, the stem keeps its thickness, the ledge
    /// rises at 45 degrees or steeper, and the hollow of the cap leaves a roof.
    #[test]
    fn the_lookout_fits() {
        let diagonal = POST * 2f64.sqrt();
        for fdm in [false, true] {
            let r = post_r(&Cfg { fdm, ..Cfg::default() });
            assert!(diagonal - r >= 12.5, "{fdm}: {}", diagonal - r);
            assert!(diagonal + r <= squarish([H; 2], SQUARE, 45.0));
            assert!((0..20).map(|i| 0.1 * f64::from(i)).all(|z| cap_r(45.0, z) - (diagonal + r + 0.3) >= 0.9));
            assert!(diagonal - r - 0.3 - 1.035 * MOUTH >= 0.9);
        }
        let wall = stem_wall();
        assert!((0..32).map(|i| FZ + f64::from(i)).all(|z| wall.r(z) - ROOM[0] >= 0.9 * T));
        assert!(FZ + DOOR[1] <= FLARE && DOOR[1] >= 30.0);
        for i in 0..72 {
            let a = 5.0 * f64::from(i);
            let [x, y] = polar(0.0, 0.0, squarish([H; 2], SQUARE, a), a);
            assert!((x - AXIS[0]).hypot(y - AXIS[1]) - 7.7 <= LEDGE - 1.0 - FLARE + 0.1, "{a}");
        }
        for i in 0..100 {
            let z = 0.1 * f64::from(i);
            assert!((0..72).all(|k| cap_r(5.0 * f64::from(k), z) - 1.035 * (MOUTH - z) >= 1.5), "{z}");
        }
    }
}

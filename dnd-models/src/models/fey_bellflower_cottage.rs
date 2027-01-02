//! Bellflower Cottage (#1583), 2x2: a round cottage whose roof is a hanging bellflower. Sepals grow up its wall, a stalk in the
//! garden bends over the path and carries the lantern. Inside a leaf bed, a cabinet and a nutshell cradle, in which a bumblebee
//! sleeps. Pieces: cottage, bell.
use crate::geom::{rot, v, V3};
use crate::kits::cavern::{paving, path};
use crate::kits::fey::*;
use crate::kits::folk::Local;
use crate::kits::forest::{lantern, small_toadstool};
use crate::kits::jungle::leaf;
use crate::kits::underdark::{ball, cabinet, filled, polar, profile, rock};
use crate::kits::village::{bx, chain, cyl, cyl_x, diff, hull, sphere, union, warped_column, T};
use crate::kits::village_dome::seat_plug;
use crate::kits::village_organic::leaf as stalk_leaf;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Axis of the cottage: it stands behind the middle, for the garden in front.
const CY: f64 = 3.0;
/// Floor of the room, on a ring of petals.
const FZ: f64 = 3.4;
/// Top of the wall, on which the bell lies.
const ZT: f64 = 37.0;
/// Clear width and height of the door.
const DOOR: [f64; 2] = [12.0, 30.5];
/// Half the width of a plate.
const LIM: f64 = 25.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1583);
    let wall = Round { x: 0.0, y: CY, prof: vec![[FZ - 0.3, 16.4], [6.0, 16.9], [14.0, 17.3], [24.0, 17.3], [34.0, 17.0], [ZT, 17.0]] };
    // the room is fluted like the inside of a flower, up to a plain mouth
    let mut inner: Vec<[f64; 2]> = wall.prof.iter().filter(|q| q[0] < 34.0).map(|q| [q[0], q[1] - T]).collect();
    inner.extend([[33.5, 17.0 - T], [ZT + 1.0, 17.0 - T]]);
    let flute = |a: f64, z: f64| profile(&inner, z) + 0.3 * ((33.0 - z) / 3.0).clamp(0.0, 1.0) * (14.0 * a).to_radians().cos();
    let (nz, nt) = if cfg.draft { (24, 84) } else { (72, 336) };
    let room = warped_column(flute, FZ, ZT + 1.0, nz, nt).translate(0.0, CY, 0.0);

    let mut shell = vec![
        wall.solid(cfg, 0.0, FZ - 0.3, ZT),
        petals(cfg, &[[GROUND - 0.3, 18.2, 0.2], [FZ, 19.6, 0.6]], 12, 0.5).translate(0.0, CY, 0.0),
        wall.door_frame(cfg, DOOR, FZ, ZT - 0.8),
        wall.bead(cfg, ZT - 0.8, 0.6),
        growth(cfg, &wall, &mut rng),
    ];
    let (mut panes, mut bars) = (Vec::new(), Vec::new());
    for [ang, z, r] in [[-58.0, 23.0, 3.8], [64.0, 26.0, 2.6], [128.0, 24.0, 3.2], [-132.0, 22.0, 3.0]] {
        let [frame, pane, bar] = wall.window(cfg, ang, z, r);
        shell.push(frame);
        panes.push(pane);
        bars.push(bar);
    }
    let shell = diff(&union(&shell), &[vec![room, wall.door_cut(cfg, DOOR, FZ), paving(cfg, 0.0, CY, 12.6, FZ, &mut rng)], panes].concat());

    // furniture stands against the wall and never comes through it
    let fit = &union(&furniture(cfg)) ^ &wall.solid(cfg, -0.9, FZ - 0.3, ZT - 4.0);
    let ground = meadow(
        cfg,
        2.0,
        2.0,
        &mut rng,
        &[[0.0, CY, 20.4], [0.0, -21.0, 4.4], [20.6, -20.6, 2.8], [-20.4, -19.4, 2.8], [-21.6, 21.6, 2.6], [21.0, 21.4, 3.2]],
        &[[-10.6, -21.0, 2.5]],
        6,
    );
    let house = union(&[vec![shell, fit, ground], bars, garden(cfg, &mut rng)].concat());
    let house = &house ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 70.0);
    filled(vec![("cottage", house), ("bell", bell(cfg))])
}

/// Sepals round the foot of the wall, creepers on either side of the door and behind the house, daisies on them.
fn growth(cfg: &Cfg, wall: &Round, rng: &mut Rng) -> Manifold {
    let mut out: Vec<Manifold> = (0..10)
        .map(|k| {
            let (p, n) = wall.on(36.0 + 32.0 * k as f64, 8.6);
            leaf(cfg, p, n, v(0.0, 0.0, 1.0), 11.0, 7.0)
        })
        .collect();
    for s in [-1.0, 1.0] {
        let line = [[30.0, 9.0], [27.0, 16.0], [32.0, 22.0], [27.5, 28.0], [31.0, 33.5]].map(|[a, z]| [s * a, z]);
        out.push(wall.creeper(cfg, &line, rng, 3, 2.6));
        out.extend([[28.0, 15.0, 1.9], [31.5, 23.0, 2.3], [30.0, 32.5, 1.9]].map(|[a, z, r]| wall.daisy(cfg, s * a, z, r, 7)));
    }
    out.push(wall.creeper(cfg, &[[172.0, 9.0], [180.0, 15.0], [174.0, 21.0], [184.0, 27.0], [194.0, 32.5]], rng, 3, 3.0));
    out.push(wall.creeper(cfg, &[[180.0, 15.0], [192.0, 17.0], [202.0, 15.0]], rng, 3, 2.6));
    out.push(wall.creeper(cfg, &[[92.0, 10.0], [98.0, 17.0], [91.0, 24.0], [97.0, 32.0]], rng, 3, 2.7));
    out.push(wall.creeper(cfg, &[[-92.0, 10.0], [-98.0, 17.0], [-90.0, 24.0], [-96.0, 32.0]], rng, 3, 2.7));
    out.extend([[178.0, 24.5, 4.2], [194.0, 32.0, 2.2], [201.0, 15.0, 2.4], [96.0, 31.5, 2.3], [97.0, 17.5, 1.9], [-95.0, 31.5, 2.3], [-96.0, 17.5, 1.9]].map(|[a, z, r]| wall.daisy(cfg, a, z, r, 8)));
    union(&out)
}

fn furniture(cfg: &Cfg) -> Vec<Manifold> {
    let cx = 9.2;
    let bee = Local(v(cx, CY - 1.0, FZ + 2.7), rot(0.0, 0.0, 20.0), 1.0);
    vec![
        leaf_bed(cfg).translate(0.6, CY + 9.0, FZ),
        cabinet(cfg, 0.0, CY, -92.0, 14.9, FZ, 9.0, 15.0, 5.0, 2, 2),
        cradle(cfg).translate(cx, CY - 1.0, FZ),
        rock(cfg, &bumblebee(cfg, &bee), 0.14),
        open_door(cfg),
    ]
}

/// Bed in a rolled leaf, 13 long, its head toward +X: a filling of moss, a puffball for a pillow, a smaller leaf for a blanket.
fn leaf_bed(cfg: &Cfg) -> Manifold {
    let plate = |a: f64, b: f64, z0: f64, h: f64| cyl(0.0, 0.0, 0.0, 1.0, h, cfg.seg(40)).scale(a, b, 1.0).translate(0.0, 0.0, z0);
    // the rim of the leaf is 0.8 mm wide, on FDM 1.1 mm
    let [a, b] = cfg.choose([5.7, 3.0], [5.45, 2.7]);
    let tray = &hull(&[plate(5.2, 2.5, -0.3, 0.1), plate(6.6, 3.8, 2.6, 0.9)]) - &hull(&[plate(a - 0.5, b - 0.4, 2.2, 0.1), plate(a, b, 3.4, 0.4)]);
    let blob = |a: [f64; 3], c: [f64; 3]| sphere(1.0, cfg.seg(28)).scale(a[0], a[1], a[2]).translate(c[0], c[1], c[2]);
    let r = cfg.pick(0.5, 0.6);
    union(&[
        tray,
        blob([5.8, 3.1, 1.2], [0.0, 0.0, 2.6]),
        blob([1.4, 2.1, 1.0], [3.9, 0.0, 3.9]),
        blob([4.0, 3.5, 1.3], [-1.6, 0.0, 3.2]),
        chain(&[v(-5.2, 0.0, 3.4), v(-1.6, 0.0, 4.4), v(1.8, 0.0, 3.9)], &[r], cfg.seg(12)),
        // the stalk of the leaf curls up at the foot
        chain(&[v(-5.9, 0.0, 2.4), v(-7.3, 0.0, 3.6), v(-7.4, 0.0, 5.2), v(-6.3, 0.0, 5.8)], &[1.0, 0.8, 0.7, 0.6], cfg.seg(14)),
    ])
}

/// Half a nutshell on two rockers, 7 long along Y, with bedding.
fn cradle(cfg: &Cfg) -> Manifold {
    let egg = |a: f64, b: f64, c: f64| sphere(1.0, cfg.seg(32)).scale(b, a, c).translate(0.0, 0.0, 3.6);
    let wall = cfg.pick(0.8, 1.1);
    let shell = diff(&(&egg(3.5, 2.6, 2.6) ^ &bx(-5.0, 5.0, -5.0, 5.0, 0.0, 3.9)), &[egg(3.5 - wall, 2.6 - wall, cfg.pick(1.9, 1.5))]);
    let rocker = |x: f64| &cyl_x(0.0, 4.6, 4.8, x - 0.6, x + 0.6, cfg.seg(64)) ^ &bx(-5.0, 5.0, -5.0, 5.0, 0.0, 2.2);
    let bedding = &egg(2.9, 2.0, 2.0) ^ &bx(-5.0, 5.0, -5.0, 5.0, 1.6, 3.0);
    union(&[shell, bedding, rocker(-1.3), rocker(1.3), cyl(0.0, 0.0, -0.3, 1.2, 1.8, 20)])
}

/// The door stands open into the room, on the left of someone who enters, a bellflower cut through it.
fn open_door(cfg: &Cfg) -> Manifold {
    let slot = hull(&[bx(-0.4, 0.4, -1.0, 4.0, 24.6, 24.7), bx(-1.5, 1.5, -1.0, 4.0, 20.6, 20.7), bx(-1.1, 1.1, -1.0, 4.0, 22.4, 22.5)]);
    let leaf = door_leaf(cfg, DOOR, &[slot]);
    leaf.translate(5.3, 0.0, 0.0).rotate(0.0, 0.0, 84.0).translate(-4.9, CY - 14.4, FZ - 0.2)
}

/// The stalk with its lantern beside the path, stepping stones, flowers and toadstools in the corners.
fn garden(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let pts = [[20.6, -20.6, 1.7], [21.8, -21.2, 13.0], [20.9, -20.8, 24.0], [17.0, -19.8, 30.0], [12.8, -18.9, 29.4], [11.6, -18.6, 26.8]].map(V3);
    vec![
        branch(cfg, &pts, [1.7, 0.9], 0, 0.0, rng),
        ball(cfg, 20.6, -20.6, GROUND, 2.7, [1.0, 1.0, 0.55], 24),
        stalk_leaf(cfg, v(21.4, -21.0, 8.0), 150.0, 42.0, 3.0),
        stalk_leaf(cfg, v(21.6, -21.0, 14.0), 100.0, 42.0, 2.6),
        lantern(cfg, 11.6, -18.6, 26.9, 1.8, 3.6, 1.2),
        path(&[[0.3, -19.6], [-0.9, -22.7]], rng, GROUND, [1.7, 2.0]),
        flower(cfg, -20.4, -19.4, GROUND, 19.0, 4.4, [-0.2, -0.6], rng),
        flower(cfg, -21.6, 21.6, GROUND, 25.0, 3.5, [0.2, -0.2], rng),
        small_toadstool(cfg, 21.0, 21.4, GROUND, 8.0, 3.5),
        small_toadstool(cfg, 23.2, 17.8, GROUND, 3.2, 1.7),
        small_toadstool(cfg, 17.4, 23.2, GROUND, 2.4, 1.5),
    ]
}

/// Outline of the bell above the wall, as for `petals`.
const BELL: [[f64; 3]; 10] = [
    [0.0, 17.0, 0.0],
    [1.5, 18.1, 0.3],
    [5.0, 20.2, 1.3],
    [6.0, 20.0, 1.3],
    [8.5, 18.2, 0.9],
    [13.0, 16.2, 0.6],
    [20.0, 14.6, 0.5],
    [25.0, 12.0, 0.4],
    [28.0, 8.8, 0.2],
    [30.0, 4.6, 0.0],
];
/// Sepals of the bell: radius and height of the middle, how steeply they fall (degrees), length.
const SEPAL: [f64; 4] = [11.3, 25.6, 52.0, 10.5];

/// The roof: a bellflower, mouth down, with a calyx and a curled stalk.
fn bell(cfg: &Cfg) -> Manifold {
    let [plug, hollow] = seat_plug(cfg, 0.0, CY, ZT, 17.0 - T, 3.0);
    let mut out = vec![plug, petals(cfg, &BELL, 5, 0.9).translate(0.0, CY, ZT - 0.01)];
    // sepals lie on the shoulder of the bell, foot and tip sunk in it
    let [r, z, fall, l] = SEPAL;
    let (down, out_) = fall.to_radians().sin_cos();
    for k in 0..5 {
        let a = 36.0 + 72.0 * k as f64;
        let [x, y] = polar(0.0, CY, r, a);
        let (s, c) = a.to_radians().sin_cos();
        out.push(leaf(cfg, v(x, y, ZT + z), v(down * s, -down * c, out_), v(out_ * s, -out_ * c, -down), l, 4.6));
    }
    let stalk = [[0.0, 0.0, 29.0], [0.0, 0.8, 33.0], [0.0, -1.4, 37.4], [0.0, -5.6, 39.0], [0.0, -9.0, 36.6], [0.0, -8.4, 33.4]];
    let stalk = stalk.map(|[x, y, z]| v(x, CY + y, ZT + z));
    out.push(branch(cfg, &stalk, [2.2, 1.0], 0, 0.0, &mut Rng::new(1)));
    out.push(ball(cfg, 0.0, CY - 8.3, ZT + 32.6, 1.7, [0.9, 0.9, 1.25], 20));
    out.push(stalk_leaf(cfg, v(0.0, CY - 1.0, ZT + 36.6), 20.0, 40.0, 2.8));
    &diff(&union(&out), &[hollow]) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 90.0)
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }

    /// The underside of a sepal, 0.9 mm below its middle plane, lies in the bell from its foot to its tip: no tip is free.
    #[test]
    fn the_sepals_have_no_free_tips() {
        use super::*;
        let [r, z, fall, l] = SEPAL;
        let (down, out) = fall.to_radians().sin_cos();
        // a sepal lies a quarter of the way across a petal: see `petals` with u = 0.25 and lap = 0.9
        let outline = BELL.map(|q| [q[0], q[1] - 0.225 + 0.707 * q[2]]);
        for t in [-0.342, -0.1, 0.2, 0.4, 0.558] {
            let (qr, qz) = (r + out * t * l - 0.9 * down, z - down * t * l - 0.9 * out);
            assert!(qr < profile(&outline, qz) - 0.2, "{t}: {qr} at {qz}");
        }
    }

    /// FDM: hardly any of the surface is thinner than 1 mm. What is left are the edges of grooves, feet and dents.
    #[test]
    fn small_parts_are_not_too_thin_for_fdm() {
        use super::*;
        let cfg = &Cfg { fdm: true, ..Cfg::default() };
        let check = |name: &str, m: &Manifold, most: f64| {
            let thin = crate::check::thin_share(cfg, m);
            println!("{name}: {thin:.4}");
            assert!(thin < most, "{name}: {thin}");
        };
        check("bed", &leaf_bed(cfg), 0.01);
        check("cradle", &cradle(cfg), 0.08);
    }
}

//! Drifting Isle (#1516), 2x2. One piece. A crag of rock with a level top hangs on a flared column of mist; a bent tree and a
//! wayside shrine stand in the two rear corners, outside the 50 mm circle of a Large base.
use crate::geom::{V3, v};
use crate::kits::eth::{Drift, bank, curl, drift, mist_column, mist_plate, star, upright};
use crate::kits::eth_house::{star_disc, star_finial};
use crate::kits::underdark::{Area, PH, ball, crystal, filled, frustum, inset, lathe, turn};
use crate::kits::village::{bx, chain, cone, cyl, diff, union};
use crate::kits::village_walls::pointed_shape;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Func, Op, add};
use crate::{Built, Cfg, Manifold, Result};

/// Half size of the plate, less a hair.
const L: f64 = 25.3;
/// Top of the isle, and the circle on it that stays free.
const ZT: f64 = 37.5;
const FREE: f64 = 25.1;
/// Middle of the shrine and foot of the tree.
const SHRINE: [f64; 2] = [-20.7, 20.7];
const TREE: [f64; 2] = [20.0, 20.0];

/// The crag: a square with round corners on top, below it a cone steeper than 45 degrees with buttresses and clefts that run
/// down to the column. The relief depends on the direction and hardly on the height, so that it does not flatten the slope.
fn crag(seed: u64) -> Op {
    let (n1, n2, n3) = (Noise3::new(3.4, seed), Noise3::new(1.5, seed + 1), Noise2::new(3.6, seed + 2));
    let f = move |p: V3| {
        let [x, y, z] = p.0;
        let r = x.hypot(y).max(1e-6);
        let q = v(9.0 * x / r, 9.0 * y / r, z * 0.16);
        let rough = 1.7 * n1.at(q) + 0.55 * n2.at(q);
        let under = (-2.6 + 1.16 * (r + rough) - z) * 0.65;
        // beds of rock round the rim
        let rim = (x.powi(8) + y.powi(8)).powf(0.125) - 25.0 + 0.35 * n1.at(v(x, y, 2.0 * z)).abs();
        // turf
        let top = z - ZT - 0.3 * n3.at(x, y);
        under.max(rim).max(top * 0.8)
    };
    add(Func(f, v(-L, -L, 0.0), v(L, L, ZT + 0.6)), 0.7)
}

/// Tuft of grass.
fn tuft(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let (r, n) = (cfg.pick(0.55, 0.75), cfg.choose(6, 4));
    let blades = (0..n).map(|k| {
        let h = rng.uniform(1.8, 3.2);
        let lean = rng.uniform(8.0, 24.0);
        cone(0.0, 0.0, -0.7, r, r * 0.62, h + 0.7, 8).rotate(lean, 0.0, 0.0).rotate(0.0, 0.0, 360.0 * k as f64 / n as f64 + rng.uniform(-20.0, 20.0))
    });
    union(&blades.collect::<Vec<_>>()).translate(x, y, ZT)
}

/// Crown of leaves on a cone that flares at 45 degrees.
fn leaves(cfg: &Cfg, c: V3, r: f64, rng: &mut Rng) -> Manifold {
    let mut m = vec![lathe(cfg, &[[0.0, -r], [0.7, -r], [r, -0.3], [r * 0.96, 0.4], [r * 0.6, r * 0.5], [0.0, r * 0.6]], c[0], c[1], c[2], 24)];
    let a0 = rng.uniform(0.0, 360.0);
    for k in 0..6 {
        let a = (a0 + 60.0 * k as f64).to_radians();
        let q = r * rng.uniform(0.42, 0.52);
        m.push(ball(cfg, c[0] + (r - q) * a.cos(), c[1] + (r - q) * a.sin(), c[2] + rng.uniform(0.1, 0.5), q, [1.0, 1.0, 0.85], 16));
    }
    m.push(ball(cfg, c[0], c[1], c[2] + r * 0.4, r * 0.55, [1.0, 1.0, 0.8], 16));
    union(&m)
}

/// Tree bent by a wind that is not of this plane: it leans along the rear edge, high over the isle.
fn tree(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x, y] = TREE;
    let least = cfg.pick(0.65, 0.85);
    let up = |x: f64, y: f64, z: f64| v(x, y, ZT + z);
    let trunk = [
        up(x, y, -1.5),
        up(x + 0.3, y + 0.5, 4.0),
        up(x + 0.7, y + 1.2, 9.0),
        up(x - 0.4, y + 1.7, 14.0),
        up(x - 4.0, y + 1.6, 18.6),
        up(x - 9.0, y + 0.8, 22.4),
        up(x - 14.4, y - 0.4, 25.6),
        up(x - 18.6, y - 1.2, 28.6),
    ];
    let mut m = vec![chain(&trunk, &[2.3, 2.0, 1.9, 1.8, 1.65, 1.4, 1.15, 0.9], 14)];
    // roots that hold on to the corner
    for (dx, dy) in [(3.2, -1.6), (3.4, 1.4), (1.4, 3.4), (-1.6, 3.2)] {
        m.push(chain(&[up(x, y, 2.0), up(x + dx * 0.6, y + dy * 0.6, 0.6), up(x + dx, y + dy, -1.2)], &[1.3, 0.9, least], 12));
    }
    // limbs with their crowns
    for (from, by, r) in [
        (trunk[3], v(1.0, 0.4, 8.6), 3.0),
        (trunk[4], v(-0.6, -2.6, 8.6), 3.9),
        (trunk[5], v(1.0, -0.2, 9.6), 3.9),
        (trunk[6], v(-1.4, -3.4, 7.4), 3.9),
        (trunk[7], v(-3.0, 0.8, 5.6), 3.7),
    ] {
        let tip = from + by;
        m.push(chain(&[from, from + by * 0.5 + v(0.3, -0.3, -0.4), tip], &[1.1, 0.95, least], 12));
        m.push(leaves(cfg, tip + v(0.0, 0.0, 1.2), r, rng));
    }
    union(&m)
}

/// Wayside shrine: a pillar with a pointed niche that holds a crystal, stars on its sides, a pyramid roof with a star.
fn shrine(cfg: &Cfg) -> Manifold {
    let [x, y] = SHRINE;
    let r = [-2.6, 2.6, -2.6, 2.6];
    let body = union(&[
        bx(-2.6, 2.6, -2.6, 2.6, -1.4, 1.6),
        frustum(&r, 1.59, &inset(r, 0.4), 2.0),
        bx(-2.2, 2.2, -2.2, 2.2, 1.9, 11.0),
        // eaves at 45 degrees
        frustum(&inset(r, 0.4), 10.3, &inset(r, -0.3), 11.0),
        bx(-2.9, 2.9, -2.9, 2.9, 10.99, 11.6),
        frustum(&inset(r, -0.3), 11.59, &inset(r, 2.0), 16.2),
    ]);
    let niche = pointed_shape(cfg, 0.0, 3.0, cfg.pick(2.7, 2.3), 6.4, -5.0, 0.7, 0.0, None);
    let mut m = vec![diff(&body, &[niche]), crystal(cfg, 0.0, -0.8, 3.0, cfg.pick(0.65, 0.8), 4.4, 0.0, 0.0, 15.0)];
    for a in [90.0, 180.0, 270.0] {
        m.push(turn(&upright(&star(cfg, 1.45, 8, 0.4), -2.2 - 0.5, -1.8).translate(0.0, 0.0, 6.6), 0.0, 0.0, a));
    }
    m.push(star_finial(cfg, 0.0, 0.0, 16.0, 1.9, 1.0));
    union(&m).translate(x, y, ZT)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const SEED: u64 = 1516;
    let mut rng = Rng::new(SEED);
    let mut ops = Vec::new();
    for (x, y, r, h) in [
        (-20.6, -8.0, 4.2, 4.4),
        (20.8, -20.0, 4.4, 4.6),
        (21.4, 7.0, 3.6, 3.8),
        (-19.8, 20.6, 4.6, 5.0),
        (4.0, -21.4, 3.8, 3.4),
        (3.0, 21.6, 3.8, 3.6),
    ] {
        ops.extend(bank(x, y, r, h, &mut rng, 6));
    }
    // the mist laps round the foot of the rock
    ops.push(mist_column(0.0, 0.0, 1.0, 15.0, 7.4, SEED, 1.0, 1.0, 0.34, 9.0, 5.0, 0.9, [-24.0, 24.0, -24.0, 24.0]));
    ops.push(crag(SEED + 10));
    let eddies = [[-12.4, -19.6, 4.2, 1.0], [14.6, 17.8, 4.0, -1.0], [17.8, -8.0, 3.4, 1.0]];
    let ground = mist_plate(cfg, 2, 2, SEED, &[] as &[Area], &eddies, ops, 0.32)?;
    // the front left corner of the isle goes in steps; all of them lie outside the free circle
    let corner = [
        bx(-30.0, -18.2, -30.0, -18.2, ZT - 1.7, ZT + 9.0),
        bx(-30.0, -21.2, -30.0, -18.2, ZT - 3.4, ZT + 9.0),
        bx(-30.0, -20.2, -30.0, -21.4, ZT - 5.2, ZT + 9.0),
    ];
    let mut parts = vec![diff(&ground, &corner), shrine(cfg), tree(cfg, &mut rng)];
    // a star set in the turf, level enough for a base
    parts.push(star_disc(cfg, 0.0, 0.0, ZT + 0.2, 6.4, 0.3, true, 0.0));
    for (x, y) in [(21.8, -21.4), (18.6, -22.8), (23.4, -17.0), (-23.2, 16.2), (-15.8, 23.0), (14.6, 23.2), (23.4, 15.0), (-23.4, -13.4), (-13.4, -23.2)] {
        parts.push(tuft(cfg, x, y, &mut rng));
    }
    // long crystals under the overhang
    for (x, y, h, tilt, ang) in [
        (-22.0, -1.6, 11.0, 4.0, 90.0),
        (-19.6, 1.2, 7.4, 8.0, 60.0),
        (21.6, 0.4, 10.0, 4.0, -80.0),
        (22.6, -3.0, 6.4, 9.0, -110.0),
        (-9.6, 21.8, 9.0, 4.0, 180.0),
        (-6.6, 22.8, 6.0, 8.0, 160.0),
    ] {
        parts.push(crystal(cfg, x, y, PH + 0.3, 1.25, h, tilt, ang, 12.0));
    }
    // ribbons of mist from the ground into the rock; one passes the broken corner
    parts.extend([
        drift(
            cfg,
            &[v(-19.0, -18.6, PH + 0.6), v(-22.6, -21.6, 11.0), v(-22.4, -22.8, 21.0), v(-18.4, -18.6, 32.0)],
            &mut rng,
            Drift { n: 4, size: [3.4, 4.6], r: 1.1, end: 0.0, ang: 0.0 },
        ),
        drift(
            cfg,
            &[v(-18.6, -18.6, ZT - 3.6), v(-22.6, -20.8, ZT + 1.6), v(-22.0, -22.4, ZT + 7.0)],
            &mut rng,
            Drift { n: 2, size: [3.4, 2.4], r: 1.0, end: 4.6, ang: 0.0 },
        ),
        drift(
            cfg,
            &[v(19.0, -16.0, PH + 0.6), v(23.0, -13.6, 10.0), v(21.6, -9.4, 18.0), v(18.4, -8.6, 25.0)],
            &mut rng,
            Drift { n: 3, size: [4.2, 3.0], r: 1.05, end: 0.0, ang: 0.0 },
        ),
        curl(cfg, v(-21.0, -5.0, PH + 1.4), 6.8, 80.0, 0.95),
        curl(cfg, v(8.6, -22.4, PH + 0.8), 6.2, 0.0, 0.95),
        curl(cfg, v(21.8, 11.4, PH + 0.8), 6.4, 90.0, 0.95),
    ]);
    // nothing but the star and the turf stands in the way of a base
    let free = cyl(0.0, 0.0, ZT + 0.6, FREE, 8.0, cfg.seg(128));
    let isle = &diff(&union(&parts), &[free]) ^ &bx(-L, L, -L, L, 0.0, 120.0);
    filled(vec![("isle", isle)])
}

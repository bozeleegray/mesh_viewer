//! Haunted Gothic Town (#141), batch 5: Mad Scholar's Laboratory (#153), 3x2. One high stone hall: a tilting slab with a
//! strapped-down body, a switchboard of levers, a dynamo, three specimen tanks, shelves of body parts, a table of
//! instruments. The roof carries a lightning coil whose cable runs over the slates to a conductor on the wall.
//!
//! Units mm, Z up, front = -Y. Prints: base, roof.
use crate::geom::{V3, v};
use crate::kits::capital::{bookcase, shelf, stool, table};
use crate::kits::eth_house::buttress;
use crate::kits::gothic::{
    Coffin, Roof, Wear, ZF, ZG, boarded, coffin, dead_ivy, doorway, fence, shut_shutters, stone_skin, storey, wet_plate, window,
};
use crate::kits::gothic_trades::{Specimen, cable, inner, lightning_coil, operating_slab, remains, specimen, switchboard, tank};
use crate::kits::infernal::cog;
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::ruin_props::{barrel, plan, wooden_crate};
use crate::kits::underdark::filled;
use crate::kits::village::{G, bx, chain, cyl, cyl_x, cyl_y, diff, hull, prism, rod, torus, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Walls [x0, x1, y0, y1], wall head.
const R: [f64; 4] = [-35.0, 35.0, -16.5, 21.5];
const ZH: f64 = 42.0;
/// Pitch and sag of the roof, middle of its ridge in y, place of the coil on it in x.
const PITCH: f64 = 54.0;
const SAG: f64 = 1.8;
const YR: f64 = (R[2] + R[3]) / 2.0;
const XCOIL: f64 = 6.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(153);
    let rng = &mut rng;
    let mut base = vec![hall(cfg, rng), yard(cfg, rng), machines(cfg)];
    base.extend(furniture(cfg, rng));
    let roof = roof(cfg, rng);
    filled(vec![("base", union(&base)), ("roof", roof)])
}

fn hall(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let front = [doorway(-20.0, ZF, 11.0, 30.0), window(0.0, 13.0, 7.0, 21.0), window(20.0, 13.0, 7.0, 21.0)];
    let left = window(11.5, 14.0, 5.6, 16.0);
    let right = window(-12.4, 14.0, 5.0, 15.0);
    // seen from behind, u runs toward -x
    let back = [window(-20.4, 21.0, 5.6, 14.0), window(27.0, 14.0, 5.6, 16.0)];
    let ops = [("front", front.to_vec()), ("left", vec![left]), ("right", vec![right]), ("back", back.to_vec())];
    let crack = |u: f64, z: f64| Wear::Crack(vec![[u, z], [u + 1.6, z - 5.0], [u - 0.6, z - 10.0], [u + 1.0, z - 16.0]]);
    let wear = [
        ("front", vec![crack(-29.0, 41.0)]),
        ("left", vec![crack(-4.0, 40.0)]),
        ("right", vec![crack(12.0, 41.0)]),
        ("back", vec![crack(3.0, 41.0), crack(-29.0, 40.0)]),
    ];
    let shell = storey(cfg, R, [1.4, ZH, ZF], &ops, &wear, "stone", &stone_skin(cfg, 1.5, ZH), rng);
    let on = |m: Manifold, face: &str| face_xf(&m, face, R[0], R[1], R[2], R[3]);
    let support = buttress(cfg, 32.0, 3.4, 3.0, false).translate(0.0, 0.0, 1.7);
    let mut parts = vec![
        diff(&shell, &flag_joints(cfg, -32.6, 32.6, -14.1, 19.1, ZF, rng, 6.2, &[])),
        bx(-27.4, -12.6, -20.0, -16.3, 1.2, ZG + 0.5),
        on(shut_shutters(cfg, &left), "left"),
        on(boarded(cfg, &back[1], 3, rng), "back"),
        on(dead_ivy(cfg, &[[-9.0, 2.0], [-7.4, 9.0], [-9.4, 16.0], [-7.8, 24.0], [-9.2, 32.0]], rng), "left"),
        on(dead_ivy(cfg, &[[17.0, 2.0], [18.4, 10.0], [16.8, 18.0], [18.6, 26.0]], rng), "back"),
    ];
    parts.extend([-10.0, 10.0].map(|u| on(support.translate(u, 0.0, 0.0), "front")));
    parts.extend([-31.0, -10.0, 10.0].map(|u| on(support.translate(u, 0.0, 0.0), "back")));
    // the conductor: from the eave to an earth plate in front on the right
    let mut line = vec![bx(-0.6, 0.6, -1.3, 0.3, 2.0, ZH - 1.0), bx(-2.0, 2.0, -1.5, 0.3, 1.2, 4.0)];
    line.extend([8.0, 17.0, 26.0, 35.0].map(|z| bx(-1.3, 1.3, -1.7, 0.3, z, z + 1.1)));
    parts.push(on(union(&line).translate(28.4, 0.0, 0.0), "front"));
    union(&parts)
}

fn yard(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (hx, hy) = (1.5 * G, G);
    let t = cfg.pick(0.65, 0.8);
    // tonight's delivery: a coffin dug up, a hand over its rim, the spade against the wall
    let blade = hull(&[bx(-1.3, 1.3, -0.5, 0.5, 0.0, 2.6), bx(-0.5, 0.5, -0.5, 0.5, -0.9, -0.8)]);
    let spade = union(&[blade, cyl(0.0, 0.0, 2.0, t, 14.0, 12), cyl_x(0.0, 16.2, t, -1.5, 1.5, 12)]);
    union(&[
        wet_plate(cfg, hx, hy, rng, &[R], &[[-32.0, -20.6, 3.0], [4.6, -21.4, 2.6], [-6.0, -22.4, 1.8]], 18),
        coffin(cfg, 20.0, 7.0, 4.6, Coffin::Open).rotate(0.0, 0.0, -90.0).translate(13.4, -21.4, ZG - 0.2),
        chain(&[v(22.0, -21.4, ZG + 0.6), v(26.0, -21.4, ZG + 0.9), v(30.0, -21.4, ZG + 1.2)], &[1.6, 1.9, 1.2], 16),
        specimen(cfg, Specimen::Hand).rotate(0.0, 0.0, 90.0).translate(25.0, -22.4, ZG + 1.6),
        spade.rotate(-14.0, 0.0, 0.0).translate(6.4, -20.6, ZG + 0.6),
        fence(cfg, -37.4, -28.6, ZG, 9.0).translate(0.0, -24.2, 0.0),
        wooden_crate(cfg, -6.4, -20.6, ZG - 0.2, 12.0, 4.4),
        barrel(cfg, -1.4, -21.0, ZG - 0.2, 2.4, 6.4, false),
    ])
}

/// Slab, switchboard, dynamo and tanks, with the cables between them.
fn machines(cfg: &Cfg) -> Manifold {
    let (yb, z) = (R[3] - 2.4, ZF);
    let (big, small) = ([-20.0, z + 7.2], [-10.4, z + 7.2]);
    let gear = |r: f64, n: i64, [x, zc]: [f64; 2]| cog(cfg, r, -0.9, 0.9, n, 0.3, 5).translate(x, 14.6, zc);
    let bearing = |x: f64, y: f64, zc: f64| {
        prism(&[[y - 1.6, z - 0.3], [y + 1.6, z - 0.3], [y + 0.9, zc + 1.0], [y - 0.9, zc + 1.0]], x - 1.1, x + 1.1)
    };
    let mut parts = vec![
        operating_slab(cfg).translate(0.0, 0.6, z),
        inner(&switchboard(cfg, 13.6).translate(0.0, 0.0, z), "back", R),
        // dynamo: driving wheel with its crank, pinion, armature between two pole shoes
        bx(-27.0, -7.6, 11.0, yb + 0.1, z - 0.3, z + 0.9),
        gear(5.6, 16, big),
        gear(2.7, 8, small),
        cyl_y(big[0], big[1], 0.8, 11.4, yb + 0.2, 14),
        cyl_y(small[0], small[1], 0.8, 11.4, yb + 0.2, 14),
        bearing(big[0], 12.0, big[1]),
        bearing(small[0], 12.0, small[1]),
        cyl_y(small[0], small[1], 2.3, 16.2, yb + 0.1, 28),
        bx(small[0] - 3.4, small[0] + 3.4, 16.0, yb + 0.1, z, small[1] - 1.4),
        // crank
        bx(big[0] - 0.8, big[0] + 0.8, 10.4, 11.6, big[1] - 0.8, big[1] + 3.8),
        cyl_y(big[0], big[1] + 3.2, 0.8, 8.2, 11.0, 14),
    ];
    for k in 0..3 {
        parts.push(torus(2.4, cfg.pick(0.45, 0.6), 8, 28).rotate(90.0, 0.0, 0.0).translate(small[0], 16.8 + 0.9 * k as f64, small[1]));
    }
    let kinds = [Specimen::Brain, Specimen::Unborn, Specimen::Leg];
    parts.extend([12.0, 20.4, 28.6].iter().zip(kinds).map(|(&x, k)| tank(cfg, k).translate(x, 14.8, z)));
    let line = |pts: &[V3]| cable(cfg, pts);
    let low = z + 0.35;
    parts.extend([
        line(&[v(small[0], 17.6, small[1] + 2.0), v(-8.4, 18.0, z + 12.4), v(-6.4, 18.4, z + 14.0)]),
        line(&[v(-3.0, 17.8, low), v(-3.4, 13.0, low), v(-1.6, 9.0, low), v(-1.6, 5.0, low)]),
        line(&[v(3.0, 17.8, low), v(3.8, 12.0, low), v(1.8, 8.6, low), v(1.6, 5.0, low)]),
        // over the lids of the tanks
        line(&[v(6.4, 18.4, z + 15.0), v(9.0, 17.0, z + 14.0), v(12.0, 14.8, z + 15.0), v(16.2, 14.8, z + 13.6), v(20.4, 14.8, z + 15.0)]),
        line(&[v(20.4, 14.8, z + 15.0), v(24.5, 14.8, z + 13.6), v(28.6, 14.8, z + 15.0)]),
        // up to the coil
        rod(v(0.0, yb, z + 18.0), v(0.0, yb, ZH - 5.0), cfg.pick(0.6, 0.75), 12),
    ]);
    union(&parts)
}

fn furniture(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let z = ZF;
    // body parts on the right wall
    let [low, high] = [z + 9.4, z + 19.0];
    let shelves = union(&[
        shelf(-4.0, 10.0, 0.0, low, 3.6, 1.0),
        shelf(-4.0, 10.0, 0.0, high, 3.6, 1.0),
        remains(cfg, -1.6, 4.6, -1.9, low + 1.0, 1),
        remains(cfg, -1.6, 4.6, -1.9, high + 1.0, 0),
    ]);
    vec![
        inner(&shelves, "right", R),
        inner(&bookcase(cfg, -4.0, 9.6, 0.0, z, 20.0, 1.0, 3.2, 5, rng), "left", R),
        instruments(cfg).translate(18.4, -2.0, z),
        stool(cfg, 10.6, -4.6, z, 4.6),
        // desk below the left window, with an open book
        table(cfg, -27.4, -9.0, z, 9.0, 6.0, 6.6),
        bx(-29.6, -25.2, -10.6, -7.6, z + 6.4, z + 7.2),
        bx(-27.7, -27.1, -10.6, -7.6, z + 6.4, z + 7.7),
        // a bucket under the slab for what runs off
        barrel(cfg, -7.4, -5.6, z - 0.2, 1.7, 3.0, false),
    ]
}

/// Table with a saw, two knives, a syringe, a coil of gut and a basin.
fn instruments(cfg: &Cfg) -> Manifold {
    let (h, t) = (6.8, cfg.pick(0.6, 0.9));
    let top = h - 0.1;
    let flat = |poly: &[[f64; 2]]| plan(poly, top, top + t);
    let saw = union(&[
        flat(&[[-6.0, -0.9], [-1.0, -1.3], [-1.0, 0.9], [-6.0, 0.2]]),
        &bx(-1.2, 1.6, -1.4, 1.2, top, top + t + 0.3) - &bx(-0.3, 0.8, -0.6, 0.4, top + 0.2, top + 3.0),
    ]);
    let knife = |x: f64| {
        union(&[flat(&[[x - 0.55, -2.8], [x + 0.55, -2.8], [x + 0.55, -0.6], [x, 0.6], [x - 0.55, -0.4]]), bx(x - 0.6, x + 0.6, -3.0, -1.6, top, top + t + 0.3)])
    };
    let syringe = union(&[
        rod(v(-5.4, 2.2, top + 0.6), v(-2.0, 2.2, top + 0.6), 0.8, 14),
        rod(v(-2.2, 2.2, top + 0.5), v(0.6, 2.2, top + 0.4), cfg.pick(0.4, 0.55), 10),
        rod(v(-7.0, 2.2, top + 0.6), v(-5.4, 2.2, top + 0.6), cfg.pick(0.4, 0.55), 10),
        cyl_x(2.2, top + 0.7, 0.9, -7.2, -6.6, 14),
    ]);
    let basin = &cyl(5.0, 1.6, top, 1.9, 1.7, 28) - &cyl(5.0, 1.6, top + 0.8, 1.35, 3.0, 28);
    union(&[
        table(cfg, 0.0, 0.0, 0.0, 15.0, 7.6, h),
        saw.translate(0.0, -1.6, 0.0),
        knife(3.4),
        knife(5.4),
        syringe,
        basin,
        torus(1.0, cfg.pick(0.45, 0.55), 8, 20).translate(2.2, 2.2, top + 0.4),
    ])
}

/// Height of the slates at the distance d from the ridge, near the middle of the roof.
fn slates(d: f64) -> f64 {
    let (tan, cos) = (PITCH.to_radians().tan(), PITCH.to_radians().cos());
    let half = (R[3] - R[2]) / 2.0;
    let c = ZH + (half - d) * tan + 2.4 / cos;
    c - SAG * ((c - ZH) / (half * tan)).clamp(0.0, 1.0)
}

/// Roof with its ridge along x, chimney, a saddle with the lightning coil, its cable.
fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    // modeled with the ridge along y and turned: local (a, b) is (y, -x)
    let m = Roof {
        r: [R[2], R[3], -R[1], -R[0]],
        z: ZH,
        pitch: PITCH,
        sag: SAG,
        over: [1.8, 1.2],
        gable: "stone",
        window: Some(window(0.0, ZH + 4.4, 5.6, 12.0)),
        stack: Some([7.6, 23.0, 5.6]),
        lost: &[
            [-1.0, 16.0, 4.0, 5.2],
            [-1.0, 4.0, 2.0, 4.4],
            [-1.0, -22.0, 5.0, 5.0],
            [-1.0, 27.0, 6.0, 4.4],
            [1.0, 6.0, 3.0, 5.0],
            [1.0, -16.0, 5.0, 4.4],
            [1.0, -26.0, 2.0, 4.0],
        ],
    }
    .build(cfg, rng)
    .rotate(0.0, 0.0, 90.0);
    let half = (R[3] - R[2]) / 2.0;
    let ridge = ZH + half * PITCH.to_radians().tan() - SAG * (1.0 - (XCOIL / R[1]).powi(2));
    let room = prism(&[[R[2], ZH], [R[3], ZH], [YR, ridge]], -40.0, 40.0);
    let top = slates(0.0) + 3.0;
    let saddle = union(&[
        bx(XCOIL - 4.8, XCOIL + 4.8, YR - 4.8, YR + 4.8, slates(4.8) - 2.0, top),
        // joists that show under the platform
        bx(XCOIL - 5.6, XCOIL - 3.6, YR - 5.4, YR + 5.4, slates(5.4) - 2.0, top - 1.0),
        bx(XCOIL + 3.6, XCOIL + 5.6, YR - 5.4, YR + 5.4, slates(5.4) - 2.0, top - 1.0),
    ]);
    // the cable crosses the slates to the right eave
    let on = |x: f64, d: f64| v(x, YR - d, slates(d) + 1.2);
    let mut run = vec![v(XCOIL + 2.6, YR - 2.0, top + 0.6), v(XCOIL + 4.4, YR - 5.6, top - 1.0)];
    run.extend([on(13.0, 8.0), on(19.0, 11.0), on(24.0, 15.0), on(28.0, 19.0)]);
    union(&[m, &saddle - &room, lightning_coil(cfg).translate(XCOIL, YR, top), cable(cfg, &run)])
}

//! Astral Dock (#1514), 3x2. Pieces: pier, skiff. A stone deck on crystal stalks, 27 mm clear above the ground, with a stair up
//! along its rear edge and posts with star lanterns. A skiff with a crescent prow floats beside it on a cradle of mist and
//! lifts out of it.
use crate::geom::{V3, linspace, v};
use crate::kits::eth::{Drift, bank, curl, drift, mist_column, mist_plate, star, upright, wisp};
use crate::kits::eth_house::{ashlar, courses, fade, lantern, lantern_body, star_disc, star_finial, steps};
use crate::kits::infernal::outer;
use crate::kits::underdark::{Area, PH, ball, chest, crystal, filled, frustum, inset, lathe};
use crate::kits::village::{at, bx, cone, cyl, cyl_y, diff, hull, hull_points, rod, torus, union};
use crate::kits::village_walls::{floor_flags, pointed_shape};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half sizes of the plate, less a hair.
const HX: f64 = 37.9;
const HY: f64 = 25.2;
/// Underside and top of the deck.
const ZU: f64 = 29.5;
const ZD: f64 = 33.0;
/// The deck: a long part and, behind on the right, the landing of the stair.
const DECK: [f64; 4] = [-36.0, 36.6, -10.6, 15.4];
const LANDING: [f64; 4] = [1.0, 36.6, 14.0, 24.6];
/// The stair: x of its foot and head, its sides.
const STAIR: [f64; 4] = [-37.2, 2.4, 14.4, 24.8];
const STEPS: i64 = 13;
/// Skiff: middle, level of its keel, half its length.
const BOAT: [f64; 2] = [3.0, -18.2];
const ZK: f64 = 27.4;
const HL: f64 = 14.5;

/// Crystal stalk with a capital that flares at 45 degrees to the underside of the deck, lesser crystals round its foot.
fn stalk(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let (r0, r1, cap) = (1.9, 2.4, 6.6);
    let zc = ZU + 0.1 - (cap - r1);
    let mut m = vec![
        cone(0.0, 0.0, 1.0, r0, r1, zc - 1.0 + 0.01, 6),
        cone(0.0, 0.0, zc, r1, cap, cap - r1, 6),
        // collar under the capital
        cone(0.0, 0.0, zc - 2.6, r1 - 0.1, r1 + 0.8, 0.9, 6),
        cone(0.0, 0.0, zc - 1.71, r1 + 0.8, r1 - 0.1, 0.9, 6),
    ];
    let a0 = rng.uniform(0.0, 360.0);
    for k in 0..4 {
        let a = a0 + 90.0 * k as f64 + rng.uniform(-16.0, 16.0);
        let (s, c) = a.to_radians().sin_cos();
        m.push(crystal(cfg, 2.1 * s, -2.1 * c, PH + 0.2, 1.05, rng.uniform(4.0, 10.0), rng.uniform(7.0, 13.0), a, 20.0));
    }
    union(&m).rotate(0.0, 0.0, 15.0).translate(x, y, 0.0)
}

/// The deck with its capitals; the front left corner breaks off in steps.
fn deck(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let slab = |r: [f64; 4]| {
        union(&[
            frustum(&inset(r, 1.1), ZU, &inset(r, 0.3), ZU + 0.8),
            bx(r[0] + 0.3, r[1] - 0.3, r[2] + 0.3, r[3] - 0.3, ZU + 0.79, ZD),
        ])
    };
    let mut m = vec![slab(DECK), slab(LANDING)];
    // edge stones
    let edge = |f: &'static str, r: [f64; 4], l: f64, rng: &mut Rng| {
        outer(&ashlar(cfg, l, ZU + 0.8, ZD, rng, [2.7, 2.7], [4.6, 7.6], false, [0.15, 0.4]), f, inset(r, 0.3))
    };
    m.push(edge("front", DECK, DECK[1] - DECK[0] - 0.6, rng));
    m.push(edge("left", DECK, DECK[3] - DECK[2] - 0.6, rng));
    m.push(edge("right", [DECK[0], DECK[1], DECK[2], LANDING[3]], LANDING[3] - DECK[2] - 0.6, rng));
    m.push(edge("back", LANDING, LANDING[1] - LANDING[0] - 0.6, rng));
    for [x, y] in [[-23.0, -3.6], [-6.4, -3.6], [11.4, -3.6], [29.4, -3.6], [-29.0, 8.6], [-12.4, 8.6], [6.6, 10.0], [18.0, 17.0], [30.0, 16.0]] {
        m.push(stalk(cfg, x, y, rng));
    }
    // stars under the lip of the front
    for x in [-14.6, 2.4, 20.4] {
        m.push(outer(&upright(&star(cfg, 1.25, 8, 0.4), -0.75, 0.2).translate(x, 0.0, ZU + 2.05), "front", inset(DECK, 0.3)));
    }
    let paving = |r: [f64; 4], rng: &mut Rng| {
        floor_flags(r[1] - r[0], r[3] - r[2], ZD, rng, 0.6, 5.2).translate((r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0, 0.0)
    };
    let cuts = [paving(DECK, rng), paving([LANDING[0], LANDING[1], DECK[3], LANDING[3]], rng)];
    fade(
        &diff(&union(&m), &cuts),
        [DECK[0], DECK[2]],
        [ZU - 5.0, ZD],
        &|_| 6.4,
        rng,
        [4.0, 4.0, 2.8],
        0.0,
        2.0,
        [1.0, 1.0],
        3.1,
    )
}

/// The stair, solid to the ground but for two pointed arches, with a ribbon of mist on stone posts as its handrail.
fn stair(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [x0, x1, y0, y1] = STAIR;
    // the flight is built rising toward +y
    let flight = steps(cfg, -y1, -y0, x0, x1, PH, ZD, STEPS).rotate(0.0, 0.0, -90.0);
    let arches = [(-5.4, 8.6, 20.0), (-17.0, 6.6, 10.6)];
    let mut cuts: Vec<Manifold> = arches.map(|(u, w, h)| pointed_shape(cfg, u, PH - 0.4, w, h, y0 - 2.0, y1 + 2.0, 0.0, None)).to_vec();
    // joints on the rear side, below the treads
    let (run, rise) = ((x1 - x0) / STEPS as f64, (ZD - PH) / STEPS as f64);
    let joints = outer(&courses(cfg, x1 - x0, PH + 1.0, ZD - 2.0, rng, 0.4, [3.4, 4.2], [4.6, 7.6]), "back", [x0, x1, y0, y1 - 0.3]);
    let below = hull_points(
        &[y0 - 5.0, y1 + 5.0]
            .into_iter()
            .flat_map(|y| [v(x0 + 2.0 * run, y, PH), v(x1 + 1.0, y, PH), v(x1 + 1.0, y, ZD - rise - 1.6), v(x1, y, ZD - rise - 1.6)])
            .collect::<Vec<_>>(),
    );
    let ring = |g0: f64, g1: f64, y: [f64; 2]| {
        union(&arches.map(|(u, w, h)| {
            &pointed_shape(cfg, u, PH - 0.4, w, h, y[0], y[1], g1, None)
                - &pointed_shape(cfg, u, PH - 5.0, w, h + 4.6, y[0] - 1.0, y[1] + 1.0, g0, None)
        }))
    };
    cuts.push(&(&joints ^ &below) - &ring(-9.0, 1.5, [y0 - 4.0, y1 + 4.0]));
    let mut m = vec![diff(&flight, &cuts), ring(-0.02, 1.2, [y1 - 1.0, y1 + 0.2])];
    let (rp, y, hand) = (cfg.pick(0.75, 0.9), y1 - 1.3, 8.6);
    let mut line = Vec::new();
    for k in 0..STEPS {
        let (x, z) = (x0 + run * (k as f64 + 0.55), PH + rise * (k + 1) as f64);
        if k % 3 == 0 {
            m.push(cyl(x, y, z - 0.6, rp, hand + 0.6, 16));
            line.push(v(x, y, z + hand));
        } else {
            // the ribbon sways between the posts
            line.push(v(x, y + if k % 3 == 1 { 0.35 } else { -0.35 }, z + hand + if k % 3 == 1 { -0.5 } else { 0.3 }));
        }
    }
    m.push(wisp(cfg, &line, 0.95, 0.85, 14));
    for p in [line[0], line[line.len() - 1]] {
        m.push(star_finial(cfg, p[0], p[1], p[2] + 0.4, 1.9, 0.9));
    }
    union(&m)
}

/// Pierced parapet along the edge of the deck above the stair.
fn parapet(cfg: &Cfg) -> Manifold {
    let (x0, x1, y0, y1) = (-34.8, -3.4, 13.3, 14.9);
    let n = 7;
    let pitch = (x1 - x0) / n as f64;
    let holes: Vec<Manifold> =
        (0..n).map(|k| pointed_shape(cfg, x0 + pitch * (k as f64 + 0.5), ZD + 1.0, 2.9, 4.2, y0 - 2.0, y1 + 2.0, 0.0, None)).collect();
    let mut m = vec![diff(&bx(x0, x1, y0, y1, ZD - 0.4, ZD + 6.6), &holes)];
    for x in [x0, (x0 + x1) / 2.0, x1] {
        // piers over the solid parts
        let x = x0 + pitch * ((x - x0) / pitch).round();
        m.push(bx(x - 1.2, x + 1.2, y0 - 0.4, y1 + 0.3, ZD - 0.4, ZD + 7.6));
        m.push(star_finial(cfg, x, (y0 + y1) / 2.0, ZD + 7.4, 1.8, 0.8));
    }
    union(&m)
}

/// Mooring post with three turns of rope and a star lantern on a bracket that points along `ang` (0: the front).
fn post(cfg: &Cfg, x: f64, y: f64, ang: f64, roped: bool) -> Manifold {
    let h = 18.6;
    let mut m = vec![
        lathe(
            cfg,
            &[[0.0, -0.4], [2.2, -0.4], [2.2, 0.9], [1.35, 1.8], [1.25, h - 1.6], [1.8, h - 1.0], [1.8, h - 0.2], [0.0, h - 0.2]],
            x,
            y,
            ZD,
            24,
        ),
        lantern(cfg, 0.0, -1.0, 0.0, 3.6, 0.0, 1.0).rotate(0.0, 0.0, ang).translate(x, y, ZD + h - 3.4),
        star_finial(cfg, x, y, ZD + h - 0.3, 2.1, 0.8),
    ];
    if roped {
        let r = cfg.pick(0.5, 0.6);
        for k in 0..3 {
            m.push(torus(1.35, r, 10, cfg.seg(32)).rotate(4.0 * (k as f64 - 1.0), 0.0, 0.0).translate(x, y, ZD + 4.2 + 1.7 * r * k as f64));
        }
    }
    union(&m)
}

/// Coil of rope lying on the deck.
fn coil(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let r = cfg.pick(0.55, 0.7);
    let turn = |q: f64, z: f64| torus(q, r, 10, cfg.seg(40)).translate(x, y, ZD + z);
    union(&[turn(2.6, r * 0.6), turn(1.6, r * 0.6), turn(2.3, r * 2.1), cyl(x, y, ZD - 0.3, 1.8, 0.3 + r * 0.8, cfg.seg(32))])
}

/// Hull of the skiff between its cross-sections, `out` wider and `deep` deeper than drawn; `top`: level of a flat top in place of the
/// sheer; `end`: how far along the half length it goes. The keel lies on z = 0.
fn hull_shape(out: f64, deep: f64, top: Option<f64>, end: f64) -> Manifold {
    let n = 12;
    let at_x: Vec<Vec<V3>> = linspace(-end, end, n + 1)
        .map(|s| {
            let q = s.abs();
            let x = HL * s + out * s.signum() * if q > 0.98 { 1.0 } else { 0.0 };
            let beam = (0.7 + 4.5 * (1.0 - q.powf(2.2))).max(0.7) + out;
            let keel = 5.6 * q.powf(2.8) - deep;
            let t = top.unwrap_or(5.8 + 3.4 * q.powf(2.6));
            let mid = keel + 0.4 * (5.8 + 3.4 * q.powf(2.6) - keel);
            [-1.0, 1.0]
                .into_iter()
                .flat_map(|k| [v(x, k * beam, t), v(x, k * beam * 0.93, mid), v(x, k * (beam * 0.34).max(0.4), keel)])
                .collect()
        })
        .collect();
    union(&at_x.windows(2).map(|w| hull_points(&w.concat())).collect::<Vec<_>>())
}

/// The skiff, keel on z = 0, its prow toward +x: strakes, two thwarts, a chest, a sail of mist on a short mast, a crescent for
/// a prow and a lantern over the stern.
fn skiff(cfg: &Cfg) -> Manifold {
    let wt = cfg.pick(1.25, 1.5);
    let body = hull_shape(0.0, 0.0, None, 1.0);
    let room = hull_shape(-wt, -wt, Some(20.0), 0.86);
    let mut m = vec![diff(&body, &[room])];
    // gunwale strake
    let lip = cfg.pick(0.45, 0.55);
    let band = &hull_shape(lip, lip, None, 1.0) - &hull_shape(lip, lip, None, 1.0).translate(0.0, 0.0, -cfg.pick(1.0, 1.2));
    m.push(diff(&band, &[hull_shape(-wt, -wt, Some(20.0), 0.86)]));
    // a second, lower one
    if !cfg.fdm {
        let e = hull_shape(0.3, 0.3, None, 1.0);
        let low = &e.translate(0.0, 0.0, -2.3) - &e.translate(0.0, 0.0, -3.1);
        m.push(&(&low ^ &hull_shape(0.3, 0.3, None, 0.9)) - &hull_shape(-0.4, -0.4, Some(20.0), 0.9));
    }
    let within = hull_shape(-0.3, -0.3, Some(20.0), 0.95);
    // thwarts, and the step of the mast
    for x in [-5.2, 2.6] {
        m.push(&bx(x - 1.2, x + 1.2, -9.0, 9.0, 3.5, 3.5 + cfg.pick(1.0, 1.2)) ^ &within);
    }
    m.push(&bx(1.2, 4.0, -1.4, 1.4, 0.6, 3.8) ^ &within);
    m.push(chest(cfg, -1.4, 0.0, wt, 90.0, 4.0, 2.8, 1.7));
    // crescent: its lower horn grows out of the stem, the upper one looks back
    let moon = |r: f64, x: f64, z: f64| {
        let y = cfg.pick(0.8, 0.9);
        let s = cfg.seg(56);
        let full = cyl_y(0.0, 0.0, r, -y, y, s);
        let bite = cyl_y(-r * 0.42, 0.0, r * 0.72, -9.0, 9.0, s);
        // blunt horns
        let trim = bx(-r * 1.2, -r * 0.42, -9.0, 9.0, -r * 1.2, r * 1.2);
        diff(&full, &[bite, trim]).translate(x, 0.0, z)
    };
    m.push(moon(4.8, HL + 0.4, 12.6));
    // knee between the stem and the moon
    m.push(hull_points(
        &[-0.8, 0.8]
            .into_iter()
            .flat_map(|y| [v(HL - 3.4, y, 6.4), v(HL - 3.4, y, 8.2), v(HL + 0.4, y, 6.6), v(HL + 0.4, y, 9.2), v(HL + 2.6, y, 9.2)])
            .collect::<Vec<_>>(),
    ));
    // stern: a scroll that carries the lantern
    let r = cfg.pick(0.75, 0.9);
    m.push(wisp(cfg, &[v(-HL + 1.2, 0.0, 7.0), v(-HL - 0.4, 0.0, 11.0), v(-HL + 0.6, 0.0, 15.6), v(-HL + 3.4, 0.0, 17.4), v(-HL + 5.0, 0.0, 16.8)], r * 1.3, r, 14));
    m.push(lantern_body(cfg, 0.9).translate(-HL + 5.0, 0.0, 16.9));
    // mast, boom and yard
    let (xm, zt) = (2.6, 34.0);
    m.push(cone(xm, 0.0, 1.0, 1.1, 0.75, zt - 1.0, 18));
    m.push(star_finial(cfg, xm, 0.0, zt - 0.2, 1.9, 0.6));
    let edge = |q: f64| [xm - 6.6 + 3.4 * q, xm + 6.4 - 4.0 * q * q];
    let (z0, z1) = (13.0, 31.0);
    // sail: a sheet between leech and luff that swells to one side
    let (nu, nq) = if cfg.draft { (4, 4) } else { (8, 8) };
    let t = cfg.pick(0.5, 0.62);
    let point = |i: usize, k: usize| {
        let (u, q) = (i as f64 / nu as f64, k as f64 / nq as f64);
        let [a, b] = edge(q);
        let swell = 2.3 * (std::f64::consts::PI * u).sin() * (std::f64::consts::PI * (0.12 + 0.8 * q)).sin();
        v(a + (b - a) * u, 0.5 + swell, z0 + (z1 - z0) * q)
    };
    for k in 0..nq {
        for i in 0..nu {
            let c = [point(i, k), point(i + 1, k), point(i, k + 1), point(i + 1, k + 1)];
            m.push(hull(&c.map(|p| ball(cfg, p[0], p[1], p[2], t, [1.0, 1.0, 1.0], 10))));
        }
    }
    let spar = cfg.pick(0.7, 0.85);
    for (z, [a, b]) in [(z0, edge(0.0)), (z1, edge(1.0))] {
        m.push(rod(v(a - 0.8, 0.5, z), v(b + 0.8, 0.5, z), spar, 14));
    }
    // braces from the mast to the boom, so that it does not start in the air
    for s in [-1.0, 1.0] {
        m.push(rod(v(xm, 0.0, z0 - 4.6), v(xm + 4.4 * s, 0.5, z0), cfg.pick(0.55, 0.7), 12));
    }
    // star on the sail, on the side it swells to
    let c = point(nu / 2, nq / 2);
    m.push(upright(&star(cfg, 3.2, 8, 0.4), -0.5, 0.6).rotate(0.0, 0.0, 180.0).translate(c[0], c[1] + t, c[2]));
    // the keel ends flat, so that the skiff stands
    &union(&m) ^ &bx(-60.0, 60.0, -20.0, 20.0, 0.0, 90.0)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const SEED: u64 = 1514;
    let mut rng = Rng::new(SEED);
    let mut ops = Vec::new();
    for (x, y, r, h) in [
        (-33.0, -20.0, 4.6, 4.8),
        (-16.0, -21.0, 4.0, 3.6),
        (24.0, -21.0, 4.6, 4.4),
        (34.0, -9.0, 3.6, 3.8),
        (3.0, -18.2, 6.4, 4.8),
        (20.0, 5.0, 4.4, 3.4),
        (-20.0, 3.0, 4.6, 3.4),
        (34.0, 21.6, 3.6, 4.0),
        (12.0, 22.0, 3.8, 3.2),
    ] {
        ops.extend(bank(x, y, r, h, &mut rng, 6));
    }
    // cradle of mist under the skiff
    let [bx_, by] = BOAT;
    ops.push(mist_column(bx_, by, 1.0, ZK + 3.4, 3.1, SEED, 1.5, 1.0, 0.72, 7.0, 8.0, 0.8, [bx_ - 9.0, bx_ + 9.0, -24.6, -12.0]));
    let eddies = [[-25.6, -13.6, 4.4, 1.0], [15.0, -20.0, 4.6, -1.0], [-2.0, 4.6, 4.6, 1.0], [27.0, 7.0, 4.0, -1.0]];
    let foot = Area::Rect([-40.0, STAIR[1], STAIR[2] - 0.6, 30.0]);
    let plate = mist_plate(cfg, 3, 2, SEED, &[foot], &eddies, ops, 0.32)?;
    let mut parts = vec![plate, deck(cfg, &mut rng), stair(cfg, &mut rng), parapet(cfg)];
    parts.extend([
        post(cfg, -15.6, -8.2, -90.0, true),
        post(cfg, 24.0, -8.2, 90.0, true),
        post(cfg, 33.8, 21.8, -90.0, false),
        coil(cfg, 29.8, -6.4),
        star_disc(cfg, 6.4, 2.6, ZD, 5.6, 0.35, true, 0.0),
        // cargo at the rear edge, off the landing
        chest(cfg, 32.6, 13.4, ZD, -90.0, 6.4, 4.4, 3.2),
        chest(cfg, 32.8, 6.4, ZD, -80.0, 5.0, 3.6, 2.6),
        // the lost corner on its way out, and a ribbon that comes up to it
        drift(
            cfg,
            &[v(-26.4, -2.6, ZD - 1.6), v(-31.4, -7.0, ZD + 1.6), v(-34.0, -12.6, ZD + 6.0), v(-31.6, -17.6, ZD + 11.0)],
            &mut rng,
            Drift { n: 4, size: [4.4, 2.6], r: 1.1, end: 5.4, ang: 0.0 },
        ),
        drift(
            cfg,
            &[v(-33.0, -18.0, PH + 1.0), v(-34.6, -14.0, 12.0), v(-32.4, -8.6, 22.0), v(-27.4, -4.0, ZU + 1.4)],
            &mut rng,
            Drift { n: 3, size: [4.4, 3.2], r: 1.15, end: 0.0, ang: 0.0 },
        ),
        curl(cfg, v(-35.0, -8.6, PH + 0.8), 6.4, 80.0, 0.95),
        curl(cfg, v(30.6, -20.0, PH + 0.8), 7.2, 170.0, 1.0),
        curl(cfg, v(12.6, -13.0, PH + 0.6), 5.6, 0.0, 0.9),
    ]);
    let lim = bx(-HX, HX, -HY, HY, 0.0, 120.0);
    let place = |m: &Manifold| at(m, v(bx_, by, ZK));
    // the bed of the skiff: the keel rests on it, the sides are free, open upward
    let bed = place(&hull_shape(cfg.pick(0.85, 1.0), 0.02, Some(40.0), 1.0));
    let pier = &diff(&union(&parts), &[bed]) ^ &lim;
    filled(vec![("pier", pier), ("skiff", place(&skiff(cfg)))])
}

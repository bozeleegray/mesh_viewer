//! Teapot House (#1584), 2x2. Pieces: pot, lid.
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::cavern::paving;
use crate::kits::eth::curl;
use crate::kits::fey::{biscuit, daisy, flower, meadow, teacup, teapot, Round, GROUND};
use crate::kits::folk::Local;
use crate::kits::forest::small_toadstool;
use crate::kits::forest_folk::dormouse;
use crate::kits::underdark::{ball, bed, cabinet, filled, lathe, polar, rock, stool, turn};
use crate::kits::village::{bx, chain, cyl, cyl_y, cylinder, diff, hull, place, rod, sphere, torus, union, T};
use crate::kits::village_dome::seat_plug;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Axis of the pot: it stands behind the middle, so that the tea table fits in front of it.
const CY: f64 = 4.0;
/// Top of the saucer, which is the floor of the house and its doorstep.
const FZ: f64 = 3.6;
/// Rim of the pot, on which the lid lies, and the radius of its mouth.
const ZT: f64 = 47.0;
const MOUTH: f64 = 13.0;
/// Clear width and height of the door.
const DOOR: [f64; 2] = [12.0, 30.5];
/// Half the width of a plate.
const LIM: f64 = 25.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1584);
    let pot = Round {
        x: 0.0,
        y: CY,
        prof: vec![
            [FZ - 0.3, 15.2],
            [5.0, 15.5],
            [9.0, 17.3],
            [13.0, 18.3],
            [17.0, 18.7],
            [21.0, 18.6],
            [26.0, 17.9],
            [32.0, 17.0],
            [38.0, 16.0],
            [42.0, 15.4],
            [43.8, 15.4],
            [45.0, 16.0],
            [ZT, 16.0],
        ],
    };
    // the room follows the pot, up to a mouth with straight sides
    let mut inner: Vec<[f64; 2]> = pot.prof.iter().filter(|q| q[0] < 42.0).map(|q| [q[0], q[1] - T]).collect();
    inner.extend([[42.0, MOUTH], [ZT + 1.0, MOUTH]]);
    let room = Round { x: 0.0, y: CY, prof: inner }.solid(cfg, 0.0, FZ, ZT + 1.0);

    let shell = union(&[
        pot.solid(cfg, 0.0, FZ - 0.3, ZT),
        saucer(cfg),
        pot.bead(cfg, 40.0, 0.75),
        pot.bead(cfg, 7.0, 0.75),
        door_frame(cfg, &pot),
        spout(cfg, [4.6, 3.9, 3.2, 2.7, 2.6, 2.8]),
        handle(cfg),
    ]);
    let (mut frames, mut panes, mut bars) = (Vec::new(), Vec::new(), Vec::new());
    for [ang, z, r] in [[-54.0, 23.0, 3.6], [140.0, 27.0, 3.0], [-140.0, 21.0, 3.4]] {
        let [frame, pane, bar] = window(cfg, &pot, ang, z, r);
        frames.push(frame);
        panes.push(pane);
        bars.push(bar);
    }
    // the crack runs from the rim to the belly, with two short side branches
    let line = [[40.0, 45.0], [49.0, 40.5], [42.0, 35.5], [55.0, 29.5], [46.0, 24.0], [59.0, 18.0], [53.0, 11.5]];
    let cracks = [
        pot.crack(cfg, &line, 2.0),
        pot.crack(cfg, &[[42.0, 35.5], [36.0, 32.5], [38.0, 29.5]], 1.4),
        pot.crack(cfg, &[[46.0, 24.0], [38.0, 21.0], [35.0, 17.0]], 1.4),
    ];
    let shell = diff(
        &union(&[vec![shell], frames].concat()),
        &[vec![room, door_cut(cfg, &pot), flue(cfg), paving(cfg, 0.0, CY, 12.8, FZ, &mut rng)], panes, cracks.to_vec()].concat(),
    );

    // furniture stands against the wall and never comes through it
    let fit = &union(&furniture(cfg)) ^ &pot.solid(cfg, -0.9, FZ - 0.3, ZT - 4.0);
    let garden = garden(cfg, &mut rng);
    let ground = meadow(
        cfg,
        2.0,
        2.0,
        &mut rng,
        &[[0.0, CY, 20.9], [0.4, -20.8, 4.0], [15.0, -17.4, 5.0], [8.4, -21.6, 2.6], [22.0, -11.4, 2.6], [-20.0, -19.4, 2.8], [-21.4, 21.4, 2.8], [20.8, 21.2, 3.2]],
        &[[-11.6, -20.6, 2.9]],
        5,
    );
    let plants = vines(cfg, &pot, &line, &mut rng);
    // steam of the kettle: the spout is the chimney
    let smoke = union(&[
        ball(cfg, 22.1, CY, 46.8, 2.1, [1.0, 1.0, 0.8], 20),
        curl(cfg, v(22.2, CY, 47.0), 8.0, 90.0, 1.2),
    ]);
    let house = union(&[vec![shell, fit, ground, plants, smoke], bars, garden].concat());
    let house = &house ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 70.0);
    filled(vec![("pot", house), ("lid", lid(cfg))])
}

/// Saucer under the pot, on the ground plate, with a bead round its edge.
fn saucer(cfg: &Cfg) -> Manifold {
    let r = 20.6;
    let dish = lathe(cfg, &[[0.0, GROUND - 0.3], [r - 1.9, GROUND - 0.3], [r, FZ], [0.0, FZ]], 0.0, CY, 0.0, 128);
    let (g, d) = (cfg.pick(0.5, 0.8), 0.4);
    let ring = &cyl(0.0, CY, FZ - d, r - 1.4, 2.0, cfg.seg(96)) - &cyl(0.0, CY, FZ - 1.0, r - 1.4 - g, 3.0, cfg.seg(96));
    &dish - &ring
}

/// Outline of the round-headed door, w wide and h high from the floor, as a solid between y0 and y1.
fn arch(cfg: &Cfg, w: f64, h: f64, z0: f64, y0: f64, y1: f64) -> Manifold {
    let r = w / 2.0;
    union(&[bx(-r, r, y0, y1, z0, z0 + h - r), cyl_y(0.0, z0 + h - r, r, y0, y1, cfg.seg(48))])
}

/// Raised frame of the door on the wall of the pot.
fn door_frame(cfg: &Cfg, pot: &Round) -> Manifold {
    &arch(cfg, DOOR[0] + 4.0, DOOR[1] + 2.0, FZ, CY - 24.0, CY - 4.0) ^ &pot.solid(cfg, 0.9, FZ - 0.3, ZT - 6.0)
}

/// Cutter for the door. It widens outward, so that its jambs meet the round wall squarely.
fn door_cut(cfg: &Cfg, pot: &Round) -> Manifold {
    let r = pot.r(33.0);
    let [near, far] = [6.0, 24.0].map(|d| arch(cfg, DOOR[0] * d / r, DOOR[1], FZ, CY - d, CY - d + 0.01));
    hull(&[near, far])
}

/// The door stands open into the room, on the left of someone who enters: planks, a heart cut through them, a round knob.
fn door_leaf(cfg: &Cfg) -> Manifold {
    let (w, h, t) = (10.6, DOOR[1] - 0.8, cfg.pick(1.6, 1.8));
    let leaf = arch(cfg, w, h, 0.0, 0.0, t);
    let g = cfg.pick(0.15, 0.25);
    let mut cuts: Vec<Manifold> = [-0.25, 0.0, 0.25]
        .iter()
        .flat_map(|q| [[-1.0, 0.3], [t - 0.3, t + 1.0]].map(|[a, b]| bx(q * w - g, q * w + g, a, b, 0.6, 18.4)))
        .collect();
    let (z, q) = (22.4, 1.15);
    cuts.push(hull(&[cyl_y(-q, z, q, -1.0, t + 1.0, 20), cyl_y(0.0, z - 2.4, 0.2, -1.0, t + 1.0, 12)]));
    cuts.push(hull(&[cyl_y(q, z, q, -1.0, t + 1.0, 20), cyl_y(0.0, z - 2.4, 0.2, -1.0, t + 1.0, 12)]));
    let knobs = [-0.4, t + 0.4].map(|y| sphere(0.95, cfg.seg(16)).translate(0.36 * w, y, 12.6));
    let hinges = [5.0, 17.0].map(|z| bx(-w / 2.0, w * 0.1, -0.35, t + 0.35, z - 0.6, z + 0.6));
    let m = union(&[vec![diff(&leaf, &cuts)], knobs.to_vec(), hinges.to_vec()].concat());
    // from the frame of the leaf (hinge at -X) into the doorway; 0.2 mm in the floor
    m.translate(w / 2.0, 0.0, 0.0).rotate(0.0, 0.0, 84.0).translate(-4.9, CY - 14.8, FZ - 0.2)
}

/// Round window at an angle: [frame, cutter, cross of the glazing bars]. The cut widens outward like that of the door.
fn window(cfg: &Cfg, pot: &Round, ang: f64, z: f64, r: f64) -> [Manifold; 3] {
    let wall = pot.r(z);
    let ray = |r: f64| turn(&cylinder(24.0, 0.05, r * 24.0 / wall, cfg.seg(40)).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, z), 0.0, CY, ang);
    let frame = &ray(r + 1.3) ^ &(&pot.solid(cfg, 0.8, z - 8.0, z + 8.0) - &pot.solid(cfg, -1.5, z - 9.0, z + 9.0));
    let b = cfg.pick(0.5, 0.65);
    let cross = union(&[bx(-b, b, -24.0, 0.0, z - r - 0.6, z + r + 0.6), bx(-r - 0.6, r + 0.6, -24.0, 0.0, z - b, z + b)]);
    let bars = &turn(&cross, 0.0, CY, ang) ^ &(&pot.solid(cfg, -0.6, z - 8.0, z + 8.0) - &pot.solid(cfg, -1.9, z - 9.0, z + 9.0));
    // no bar beyond the frame
    [frame, ray(r), &bars ^ &ray(r + 0.7)]
}

/// Middle line of the spout, from the belly up to its mouth.
fn spout_line() -> [V3; 6] {
    [[14.5, 14.0], [19.1, 19.0], [21.0, 27.0], [20.8, 35.0], [21.6, 41.0], [22.2, 45.0]].map(|[x, z]| v(x, CY, z))
}

/// The spout with a lip round its mouth and two rings.
fn spout(cfg: &Cfg, rs: [f64; 6]) -> Manifold {
    let p = spout_line();
    let lip = torus(2.2, 0.7, 12, cfg.seg(40)).translate(p[5][0], CY, p[5][2] + 1.2);
    // a cut foot: nothing of it hangs below the belly
    &union(&[chain(&p, &rs, cfg.seg(32)), lip]) ^ &bx(0.0, LIM, -LIM, LIM, 8.0, p[5][2] + 1.9)
}

/// Bore of the spout, from the room to its mouth.
fn flue(cfg: &Cfg) -> Manifold {
    let mut p = spout_line().to_vec();
    p.push(v(22.3, CY, 50.0));
    chain(&p, &[2.4, 2.1, 1.7, 1.4, 1.3, 1.4, 1.5], cfg.seg(20))
}

/// The handle, an ear with a leaf-shaped thumb rest.
fn handle(cfg: &Cfg) -> Manifold {
    let p = [[-14.6, 38.6], [-19.6, 40.6], [-22.7, 38.2], [-23.3, 32.0], [-22.4, 25.0], [-20.0, 18.0], [-16.4, 12.5]].map(|[x, z]| v(x, CY, z));
    let ear = chain(&p, &[2.0, 1.8, 1.7, 1.7, 1.8, 2.0, 2.4], cfg.seg(24));
    union(&[ear, ball(cfg, -20.4, CY, 42.0, 1.7, [1.3, 0.9, 0.8], 20)])
}

/// Vines that lace the crack like a boot, with a daisy at the knots, and the flowers painted on the pot.
fn vines(cfg: &Cfg, pot: &Round, crack: &[[f64; 2]], rng: &mut Rng) -> Manifold {
    let mut lace = Vec::new();
    for w in crack.windows(2) {
        for t in [0.25, 0.75] {
            let side = if lace.len() % 2 == 0 { -5.5 } else { 5.5 };
            lace.push([w[0][0] + (w[1][0] - w[0][0]) * t + side, w[0][1] + (w[1][1] - w[0][1]) * t]);
        }
    }
    // it comes out of the garden
    lace.extend([[63.0, 8.0], [60.0, 4.6]]);
    let knots = [lace[1], lace[4], lace[7], lace[10]];
    let mut out = vec![pot.creeper(cfg, &lace, rng, 4, 2.5)];
    out.extend(knots.iter().map(|k| pot.daisy(cfg, k[0], k[1], 1.7, 6)));
    // rear: a large daisy between two small ones on a curling stalk
    out.push(pot.creeper(cfg, &[[194.0, 8.0], [185.0, 13.0], [192.0, 19.0], [184.0, 25.0], [172.0, 31.0], [166.0, 36.0]], rng, 3, 3.0));
    out.push(pot.creeper(cfg, &[[185.0, 13.0], [176.0, 15.0], [168.0, 13.0]], rng, 3, 2.6));
    out.extend([[180.0, 28.0, 4.4], [167.0, 13.5, 2.5], [166.0, 36.0, 2.3], [195.0, 35.0, 2.3], [196.0, 20.0, 2.5]].map(|[a, z, r]| pot.daisy(cfg, a, z, r, 9)));
    // on either side of the handle and behind the spout
    for (a, s) in [(-112.0, 1.0), (117.0, -1.0)] {
        out.push(pot.creeper(cfg, &[[a, 9.0], [a + 6.0 * s, 15.0], [a - 2.0 * s, 22.0], [a + 3.0 * s, 31.0], [a, 36.0]], rng, 3, 2.7));
        out.extend([[a + 6.0 * s, 15.5, 2.3], [a, 35.5, 2.6]].map(|[a, z, r]| pot.daisy(cfg, a, z, r, 8)));
    }
    union(&out)
}

/// Open door, stove with its pipe in the spout, bed under a shelf of cups, dresser, stool.
fn furniture(cfg: &Cfg) -> Vec<Manifold> {
    let mut out = vec![
        bed(cfg, 0.6, CY + 8.6, FZ, 6.6, 13.0, 90.0),
        cabinet(cfg, 0.0, CY, -96.0, 15.4, FZ, 9.0, 15.0, 5.0, 2, 2),
        stool(cfg, 3.4, CY - 4.6, FZ, 5.0, 2.0),
        teacup(cfg, 3.4, CY - 4.6, FZ + 5.0, 1.0, 30.0),
        door_leaf(cfg),
    ];
    // stove: a potbelly with a fire door toward the room and a small teapot on top
    let x = 10.0;
    let belly = lathe(
        cfg,
        &[[0.0, -0.3], [2.6, -0.3], [2.4, 0.8], [3.3, 2.4], [3.5, 4.4], [3.0, 6.6], [3.4, 7.2], [3.4, 8.0], [0.0, 8.0]],
        x,
        CY,
        FZ,
        40,
    );
    let mouth = hull(&[
        bx(x - 5.0, x - 2.6, CY - 1.2, CY + 1.2, FZ + 2.2, FZ + 3.8),
        bx(x - 5.0, x - 2.6, CY - 0.2, CY + 0.2, FZ + 4.9, FZ + 5.0),
    ]);
    out.push(diff(&belly, &[mouth]));
    out.push(teapot(cfg, x - 0.9, CY, FZ + 7.9, 1.6, -110.0));
    let r = cfg.pick(1.1, 1.2);
    out.push(chain(&[v(x + 2.2, CY, FZ + 7.0), v(x + 2.6, CY, FZ + 9.6), v(x + 5.6, CY, FZ + 12.0)], &[r], cfg.seg(20)));
    // collar where the pipe meets the spout
    out.push(ball(cfg, 16.2, CY, FZ + 12.2, 2.9, [1.0; 3], 24));
    // shelf over the bed: a ledge that rises from the wall at 45 degrees
    let (z, half) = (24.0, 24.0);
    let ledge = lathe(cfg, &[[11.6, z - 0.9], [17.0, z - 6.3], [17.0, z], [11.6, z]], 0.0, CY, 0.0, 96);
    let far = 40.0 * f64::to_radians(half).tan();
    let wedge = hull(&[bx(-0.01, 0.01, CY, CY + 0.01, z - 9.0, z + 1.0), bx(-far, far, CY + 40.0, CY + 40.01, z - 9.0, z + 1.0)]);
    out.push(&ledge ^ &wedge);
    for (a, turn) in [(163.0, 40.0), (174.5, 100.0), (186.0, 150.0)] {
        let [x, y] = polar(0.0, CY, 13.4, a);
        out.push(teacup(cfg, x, y, z, 0.9, turn));
    }
    let [x, y] = polar(0.0, CY, 13.6, 197.5);
    out.push(teapot(cfg, x, y, z - 0.05, 1.1, -60.0));
    out
}

/// Tea table laid for a dormouse that sleeps in its cup, toadstools to sit on, a biscuit for a stepping stone, tall flowers.
fn garden(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let (x, y, h, r) = (15.0, -17.4, 6.6, 3.9);
    let top = GROUND + h;
    let mut out = vec![
        lathe(cfg, &[[0.0, -0.3], [2.4, -0.3], [1.3, 1.2], [1.2, h - r + 0.2], [r, h - 1.0], [r, h], [0.0, h]], x, y, GROUND, 40),
        teapot(cfg, x + 1.7, y + 1.7, top - 0.05, 1.7, 150.0),
    ];
    // the edge of the table is a ring of petals
    let petal = |k: usize| {
        let [px, py] = polar(x, y, r - 0.2, 36.0 * k as f64);
        lathe(cfg, &[[0.0, h - 2.2], [1.25, h - 0.95], [1.25, h - 0.1], [0.0, h - 0.1]], px, py, GROUND, 20)
    };
    out.extend((0..10).map(petal));
    // the largest cup, and who sleeps in it
    let (cx, cy, cr) = (x - 1.3, y - 1.5, 1.9);
    out.push(teacup(cfg, cx, cy, top - 0.05, cr, 200.0));
    let sleeper = Local(v(cx, cy, top + 1.35 * cr - 0.75), rot(0.0, 0.0, 15.0), 1.05);
    out.push(rock(cfg, &dormouse(cfg, &sleeper), 0.16));
    // slice of cake
    out.push(hull(&[bx(x + 2.0, x + 3.6, y - 2.4, y - 2.3, top - 0.1, top + 1.3), bx(x + 2.7, x + 2.9, y - 0.6, y - 0.5, top - 0.1, top + 1.3)]));
    out.push(sphere(0.6, cfg.seg(16)).translate(x + 2.8, y - 1.8, top + 1.5));
    // seats
    out.push(small_toadstool(cfg, 8.4, -21.6, GROUND, 2.6, 2.3));
    out.push(small_toadstool(cfg, 22.0, -11.4, GROUND, 2.2, 2.4));
    // the doorstep
    out.push(biscuit(cfg, 0.4, -20.8, GROUND, 3.3, 0.9));
    // flowers and toadstools in the corners
    out.push(flower(cfg, -20.0, -19.4, GROUND, 21.0, 4.6, [-0.2, -0.6], rng));
    out.push(flower(cfg, -21.4, 21.4, GROUND, 27.0, 3.7, [0.2, -0.2], rng));
    out.push(small_toadstool(cfg, 20.8, 21.2, GROUND, 9.0, 3.6));
    out.push(small_toadstool(cfg, 23.0, 17.8, GROUND, 3.4, 1.8));
    out.push(small_toadstool(cfg, 17.4, 23.2, GROUND, 2.4, 1.5));
    out
}

/// The lid: plug, dome with painted daisies and a bead, and a bud in a wreath of leaves for a knob.
fn lid(cfg: &Cfg) -> Manifold {
    let [plug, hollow] = seat_plug(cfg, 0.0, CY, ZT, MOUTH, 3.0);
    let (r, z, h) = (17.0, ZT + 1.8, 8.4);
    let arc = |t: f64| [r * t.cos(), z + h * t.sin()];
    let mut p = vec![[0.0, ZT - 0.01], [16.0, ZT - 0.01], [r, ZT + 1.0]];
    p.extend(linspace(0.0, 1.38, 22).map(arc));
    let neck = 2.1;
    p.extend([[neck, z + h + 0.3], [neck, z + h + 1.4], [0.0, z + h + 1.4]]);
    let mut out = vec![plug, lathe(cfg, &p, 0.0, CY, 0.0, 128)];
    // point and normal of the dome at a height angle t (radians) and an angle round the axis
    let on = |t: f64, ang: f64| {
        let [q, z] = arc(t);
        let [x, y] = polar(0.0, CY, q, ang);
        let a = ang.to_radians();
        (v(x, y, z), v(a.sin() * t.cos() / r, -a.cos() * t.cos() / r, t.sin() / h).unit())
    };
    let [q, zb] = arc(1.05);
    out.push(torus(q, 0.65, 12, cfg.seg(80)).translate(0.0, CY, zb));
    for k in 0..7 {
        let a = 360.0 * k as f64 / 7.0;
        let (p, n) = on(0.5, a);
        out.push(daisy(cfg, p, n, 2.7, 8, 1.0 / r));
        let (p, n) = on(0.42, a + 180.0 / 7.0);
        out.push(daisy(cfg, p, n, 1.4, 6, 1.0 / r));
    }
    // the bud: its petals lean on it from below
    let zk = z + h + 3.2;
    out.push(ball(cfg, 0.0, CY, zk, 2.7, [1.0, 1.0, 1.15], 32));
    out.push(rod(v(0.0, CY, zk), v(0.0, CY, zk + 3.6), cfg.pick(0.7, 0.8), 12));
    let petal = sphere(1.0, cfg.seg(20)).scale(2.6, 1.5, 0.6);
    let sepal = sphere(1.0, cfg.seg(20)).scale(2.3, 1.2, 0.6);
    for k in 0..5 {
        let (s, c) = (2.0 * PI * k as f64 / 5.0).sin_cos();
        let (side, lean) = (v(-s, c, 0.0), 72f64.to_radians());
        let d = v(c * lean.cos(), s * lean.cos(), lean.sin());
        out.push(place(&petal, M3([d, side, d.cross(side)]), v(2.3 * c, CY + 2.3 * s, zk + 0.5)));
        // leaves lie on the dome
        let ang = 72.0 * k as f64 + 36.0;
        let (p, n) = on(1.22, ang);
        let a = ang.to_radians();
        let side = v(a.cos(), a.sin(), 0.0);
        out.push(place(&sepal, M3([side.cross(n), side, n]), p));
    }
    &diff(&union(&out), &[hollow]) ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 90.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each piece is one body, and the lid does not cut into the pot.
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        for fdm in [false, true] {
            let built = build(&Cfg { draft: true, fdm, ..Cfg::default() }).unwrap();
            for (name, m) in &built.pieces {
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                assert_eq!(bodies, 1, "{name}, fdm {fdm}: loose parts");
            }
            let pieces: Vec<_> = built.pieces.iter().map(|(name, m)| (*name, m)).collect();
            let shared = crate::check::overlaps(&pieces);
            assert!(shared.is_empty(), "fdm {fdm}: {shared:?}");
        }
    }
}

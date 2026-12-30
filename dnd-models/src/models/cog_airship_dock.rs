//! Airship Dock (#1619), 3x3. Pieces: base, deck, airship.
//!
//! The deck lies on piers and girders, high enough for goods below it and with room for a 50 mm base between its rails. Beside it
//! stands the mooring mast; the airship sits on the cone of its head, the gondola level with the deck.
use crate::geom::v;
use crate::kits::cog::{brick_joints, gauge, plate, rivet, street, upright, valve, Gear, GROUND, SINK};
use crate::kits::cog_house::{boards, flight, lamp, outline, rack, railing, studs, vent, Head, FACES, GEAR};
use crate::kits::cog_works::{crate_box, lattice};
use crate::kits::infernal::outer;
use crate::kits::underdark::{ball, filled, frustum, inset, lathe};
use crate::kits::village::{arange, bx, chain, cyl, cyl_x, cyl_y, cylinder, diff, hull, rod, union, CLEAR};
use crate::kits::village_base::barrel;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// The deck (x0, x1, y0, y1), its underside and its top.
const D: [f64; 4] = [-37.4, 16.6, -16.6, 37.4];
const Z0: f64 = 29.4;
const Z1: f64 = 32.0;
/// How far the rail stands inside of the edge, and the radius of its posts at the foot.
const RAIL: [f64; 2] = [1.2, 0.7];
/// Lines of the piers in x and in y; the outer ones are of brick, half their width.
const PX: [f64; 3] = [-33.0, -10.4, 12.2];
const PY: [f64; 3] = [-12.2, 10.4, 33.0];
const PIER: f64 = 3.4;
/// Locating pins on the four corner piers: radius, height.
const PIN: [f64; 2] = [1.8, 1.4];
/// Stairs along the front: foot and head in x, their edges in y.
const STAIR: [f64; 4] = [12.4, -17.0, -24.6, -17.2];
/// Lift frame (x0, x1, y0, y1) and its height.
const LIFT: [f64; 4] = [-37.2, -26.4, -28.6, -17.2];
const LIFT_H: f64 = 68.0;
/// Mooring mast: its middle, the level its head carries the ship at, the cone on it (radius at foot and top, height).
const MAST: [f64; 2] = [25.2, 2.0];
const HEAD: f64 = 29.6;
const CONE: [f64; 3] = [3.6, 2.4, 4.0];
/// Airship: half the width and length of the gondola, its floor; axis height, radius and half the length of the envelope.
const GONDOLA: [f64; 3] = [7.4, 13.0, HEAD + 5.6];
const ENV: [f64; 3] = [65.0, 11.6, 35.4];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1619);
    filled(vec![("base", base(cfg, &mut rng)), ("deck", deck(cfg)), ("airship", airship(cfg).translate(MAST[0], MAST[1], 0.0))])
}

/// Girder between two piers, along X or along Y.
fn girder(cfg: &Cfg, along_x: bool, a: f64, b: f64, at: f64) -> Manifold {
    let m = lattice(cfg, a, b, Z0 - 5.6, Z0, -0.9, 0.9);
    if along_x { m.translate(0.0, at, 0.0) } else { m.rotate(0.0, 0.0, 90.0).translate(at, 0.0, 0.0) }
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut keep = Vec::new();
    let mut out = Vec::new();
    for (i, x) in PX.into_iter().enumerate() {
        for (k, y) in PY.into_iter().enumerate() {
            if i != 1 && k != 1 {
                // brick pier with an iron foot and head
                let r = [x - PIER, x + PIER, y - PIER, y + PIER];
                let joints: Vec<Manifold> = FACES.iter().map(|f| outer(&brick_joints(cfg, 2.0 * PIER, 5.0, Z0 - 6.0), f, r)).collect();
                out.push(diff(&bx(r[0], r[1], r[2], r[3], GROUND - 0.5, Z0), &joints));
                for f in FACES {
                    out.push(outer(&plate(cfg, -PIER - 0.5, PIER + 0.5, GROUND - 0.5, 5.0), f, r));
                    out.push(outer(&plate(cfg, -PIER - 0.4, PIER + 0.4, Z0 - 6.0, Z0 - 0.6), f, r));
                }
                out.push(cyl(x, y, Z0 - 0.5, PIN[0], PIN[1] + 0.5, cfg.seg(32)));
                keep.push([r[0] - 0.6, r[1] + 0.6, r[2] - 0.6, r[3] + 0.6]);
            } else {
                // cast column that spreads at 45 degrees below the girders
                let q = [[0.0, GROUND - 0.5], [2.6, GROUND - 0.5], [2.6, GROUND + 0.8], [1.7, GROUND + 1.9], [1.4, 9.0], [1.4, Z0 - 8.6], [2.0, Z0 - 8.0], [1.4, Z0 - 7.4], [1.4, Z0 - 5.8], [3.4, Z0 - 3.8], [3.4, Z0], [0.0, Z0]];
                out.push(lathe(cfg, &q, x, y, 0.0, 32));
            }
        }
    }
    for y in PY {
        out.extend([girder(cfg, true, PX[0], PX[1], y), girder(cfg, true, PX[1], PX[2], y)]);
    }
    for x in PX {
        out.extend([girder(cfg, false, PY[0], PY[1], x), girder(cfg, false, PY[1], PY[2], x)]);
    }

    // stairs to a landing on its own pier, level with the deck
    let [x0, x1, y0, y1] = STAIR;
    let rise = Z1 - GROUND;
    out.push(flight(x0 - x1, rise, 11, -y1, -y0).rotate(0.0, 0.0, 180.0).translate(x0, 0.0, GROUND));
    let slope = rise / (x0 - x1);
    let up: Vec<[f64; 3]> = (0..5).map(|k| x0 - 1.2 - 6.4 * k as f64).map(|x| [x, y0 + 0.9, GROUND + (x0 - x) * slope + 0.8]).collect();
    out.push(railing(cfg, &up, 8.0));
    let land = [LIFT[1] + 0.8, x1 + 0.2];
    out.push(bx(land[0], land[1], y0, y1, Z0, Z1));
    let p = [land[0] + 0.7, land[1] - 0.9, y0 + 0.9, y1 - 0.9];
    let joints: Vec<Manifold> = [("front", p[1] - p[0]), ("back", p[1] - p[0])].map(|(f, l)| outer(&brick_joints(cfg, l, GROUND + 1.0, Z0), f, p)).to_vec();
    out.push(diff(&bx(p[0], p[1], p[2], p[3], GROUND - 0.5, Z0 + 0.5), &joints));
    out.push(outer(&gauge(cfg, 0.0, 0.0, 20.0, 2.2, 60.0), "front", p));
    out.push(railing(cfg, &[[land[1] - 1.0, y0 + 0.9, Z1], [land[0] + 1.0, y0 + 0.9, Z1]], 8.0));

    out.push(lift(cfg));
    out.push(mast(cfg));
    out.push(booth(cfg));

    // goods below the deck, lamp, vents
    out.push(crate_box(cfg, [-20.0, 0.0, GROUND], [9.0, 8.0, 7.0], 10.0));
    out.push(crate_box(cfg, [-20.4, 0.4, GROUND + 7.0], [6.4, 5.6, 5.0], -12.0));
    out.push(crate_box(cfg, [-24.0, 22.0, GROUND], [10.0, 7.0, 6.0], 90.0));
    out.extend([[0.0, 22.0], [0.8, 28.4], [-5.6, 25.4]].map(|[x, y]| barrel(cfg, x, y, GROUND - 0.3, 2.9, 7.0)));
    out.push(Gear { c: [0.0, 0.0], n: 14, a: 0.0 }.solid(cfg, 2.0).rotate(-90.0, 0.0, 0.0).translate(2.0, 0.0, GROUND + 0.3));
    out.push(lamp(cfg, 32.6, -14.0, 27.0));
    out.push(lamp(cfg, 32.6, 33.6, 27.0));
    out.push(vent(cfg, 2.0, -32.0, 8.0));
    out.push(vent(cfg, -14.0, -32.4, 0.0));
    keep.extend([[p[0] - 0.4, p[1] + 0.4, p[2] - 0.4, p[3] + 0.4], [21.4, 36.0, -37.4, -24.0]]);
    out.push(street(cfg, 3.0, 3.0, &[], &keep, rng));
    &union(&out) ^ &bx(-37.9, 37.9, -37.9, 37.9, 0.0, 130.0)
}

/// Cargo lift: four posts with racks, the headframe with its wheel, the stage on the ground with a load on it.
fn lift(cfg: &Cfg) -> Manifold {
    let l = LIFT;
    let q = 0.9;
    let (xm, ym) = ((l[0] + l[1]) / 2.0, (l[2] + l[3]) / 2.0);
    let mut out = Vec::new();
    for x in [l[0] + q, l[1] - q] {
        for y in [l[2] + q, l[3] - q] {
            out.push(bx(x - q, x + q, y - q, y + q, GROUND - 0.5, LIFT_H));
        }
        // side frames: ties and crossed braces
        out.push(lattice(cfg, l[2], l[3], LIFT_H - 8.0, LIFT_H, -0.8, 0.8).rotate(0.0, 0.0, 90.0).translate(x, 0.0, 0.0));
        for z in [12.0, 22.0] {
            out.push(crate::kits::cog_works::strut([l[2] + q, z - 4.6], [l[3] - q, z + 5.2], 0.65, -0.65, 0.65).rotate(0.0, 0.0, 90.0).translate(x, 0.0, 0.0));
        }
    }
    // racks on the front of the outer posts
    out.extend([l[0] + q, l[1] - q].map(|x| rack(0.0, 5.0, LIFT_H - 1.0).scale(0.75, 1.0, 1.0).translate(x, l[2], 0.0)));
    let zt = LIFT_H;
    out.push(frustum(&l, zt - 0.01, &inset(l, 4.0), zt + 4.0));
    out.push(bx(l[0], l[1], l[2], l[3], zt - 1.6, zt));
    out.push(Gear { c: [xm, zt - 4.4], n: 8, a: 0.0 }.solid(cfg, 1.4).translate(0.0, l[2] + 0.4, 0.0));
    out.push(bx(l[0], l[1], l[2] + 0.2, l[2] + 1.6, zt - 5.2, zt - 3.6));
    // stage with a grate, a crate and a sack on it, its pinions on the racks
    let s = [l[0] + 0.4, l[1] - 0.4, l[2] + 0.4, l[3] - 0.4];
    let slots: Vec<Manifold> = arange(s[0] + 2.4, s[1] - 1.6, 1.8).into_iter().map(|x| bx(x - 0.3, x + 0.3, s[2] + 2.0, s[3] - 2.0, GROUND + 1.2, 9.0)).collect();
    out.push(diff(&bx(s[0], s[1], s[2], s[3], GROUND - 0.4, GROUND + 1.8), &slots));
    out.push(crate_box(cfg, [xm - 0.4, ym + 0.6, GROUND + 1.8], [6.2, 5.6, 4.8], 6.0));
    out.push(ball(cfg, xm + 0.6, ym - 0.2, GROUND + 7.4, 2.2, [1.2, 0.9, 0.7], 24));
    out.push(ball(cfg, xm + 2.6, ym - 0.2, GROUND + 8.0, 0.9, [1.0; 3], 16));
    // the counterweight hangs high at the rear
    out.push(union(&[bx(xm - 2.6, xm + 2.6, l[3] - 1.7, l[3] - 0.1, zt - 20.0, zt - 11.0), bx(xm - 0.8, xm + 0.8, l[3] - 1.5, l[3] - 0.3, zt - 11.5, zt - 1.0)]));
    union(&out)
}

/// Mooring mast: four leaning legs with braces, a head that spreads at 45 degrees, the cone for the keel.
fn mast(cfg: &Cfg) -> Manifold {
    let (a, b) = (7.0, 3.0);
    let top = HEAD - 5.0;
    let at = |s: [f64; 2], z: f64| {
        let r = a + (b - a) * (z - GROUND) / (top - GROUND);
        v(s[0] * r, s[1] * r, z)
    };
    let c = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let q = cfg.pick(0.8, 0.9);
    let mid = GROUND + 0.56 * (top - GROUND);
    let mut out = Vec::new();
    for k in 0..4 {
        let (p, n) = (c[k], c[(k + 1) % 4]);
        out.push(rod(at(p, GROUND - 0.4), at(p, top + 0.8), 1.3, 20));
        out.push(lathe(cfg, &[[0.0, -0.5], [2.4, -0.5], [2.4, 0.7], [1.3, 1.8], [0.0, 1.8]], at(p, GROUND)[0], at(p, GROUND)[1], GROUND, 28));
        for (lo, hi) in [(GROUND + 1.2, mid), (mid, top)] {
            out.extend([rod(at(p, lo), at(n, hi), q, 16), rod(at(n, lo), at(p, hi), q, 16)]);
            let x = (at(p, lo) + at(n, hi)) * 0.5;
            out.push(ball(cfg, x[0], x[1], x[2], 1.4, [1.0; 3], 20));
        }
    }
    let head = [[0.0, top - 0.4], [4.6, top - 0.4], [4.6, top + 1.0], [6.4, top + 2.8], [6.4, HEAD], [CONE[0], HEAD], [CONE[1], HEAD + CONE[2]], [0.0, HEAD + CONE[2]]];
    out.push(lathe(cfg, &head, 0.0, 0.0, 0.0, 64));
    out.extend((0..12).map(|k| rivet(cfg, 0.0, -6.4, HEAD - 1.0, 0.5).rotate(0.0, 0.0, 30.0 * k as f64)));
    // hand wheel of the catch
    out.push(valve(cfg, v(0.0, -4.4, top + 0.3), 2.2, 2.6));
    union(&out).translate(MAST[0], MAST[1], 0.0)
}

/// Ticket booth: a brick hut with a hatch, behind it a clockwork clerk; a hipped copper hat.
fn booth(cfg: &Cfg) -> Manifold {
    let r = [22.6, 34.6, -35.4, -25.6];
    let (z0, z1) = (GROUND - 0.5, 27.0);
    let (w, d) = (r[1] - r[0], r[3] - r[2]);
    let mut m = vec![bx(r[0], r[1], r[2], r[3], z0, z1)];
    let mut cuts = Vec::new();
    for (k, f) in FACES.into_iter().enumerate() {
        let l = if k < 2 { w } else { d };
        cuts.push(outer(&brick_joints(cfg, l, 6.0, z1 - 1.4), f, r));
        m.push(outer(&plate(cfg, -l / 2.0 - 0.5, l / 2.0 + 0.5, z0, 5.6), f, r));
        m.push(outer(&bx(-l / 2.0 - 0.6, l / 2.0 + 0.6, -0.6, SINK, z1 - 1.8, z1), f, r));
    }
    let hatch = [0.0, 13.0, 7.0, 9.0];
    let door = [0.0, GROUND + 0.2, 6.4, 19.0];
    let shell = diff(&union(&m), &cuts);
    let dress = [
        outer(&union(&[outline(cfg, hatch, Head::Round, 1.2, -0.9, SINK), studs(cfg, hatch, Head::Round, 0.6, 14.5), hull(&[bx(-5.0, 5.0, -2.2, SINK, 12.0, 13.0), bx(-5.0, 5.0, -0.1, SINK, 9.8, 9.9)])]), "front", r),
        outer(&union(&[outline(cfg, door, Head::Cut, 1.0, -0.8, SINK), studs(cfg, door, Head::Cut, 0.5, 6.0)]), "back", r),
        outer(&Gear { c: [0.0, 15.0], n: 7, a: 0.0 }.solid(cfg, 1.4), "right", r),
        outer(&gauge(cfg, 0.0, 0.0, 15.0, 2.4, 60.0), "left", r),
    ];
    let holes = [outer(&outline(cfg, hatch, Head::Round, 0.0, -4.0, 4.4), "front", r), outer(&outline(cfg, door, Head::Cut, 0.0, -4.0, -0.2), "back", r)];
    let (xm, ym) = ((r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0);
    // clerk: shoulders, head and cap
    let clerk = union(&[
        lathe(cfg, &[[0.0, 0.0], [3.0, 0.0], [2.8, 2.6], [1.2, 3.6], [1.2, 4.0], [1.8, 4.6], [1.8, 6.4], [2.1, 6.6], [1.7, 7.8], [0.0, 7.8]], xm, r[2] + 3.4, 12.8, 32),
        ball(cfg, xm - 0.7, r[2] + 1.8, 18.4, 0.5, [1.0; 3], 12),
        ball(cfg, xm + 0.7, r[2] + 1.8, 18.4, 0.5, [1.0; 3], 12),
    ]);
    let e = inset(r, -1.7);
    let hat = union(&[
        frustum(&r, z1, &e, z1 + 1.7),
        frustum(&e, z1 + 1.69, &[xm - 1.4, xm + 1.4, ym - 1.0, ym + 1.0], z1 + 11.0),
        ball(cfg, xm, ym, z1 + 11.8, 1.5, [1.0; 3], 24),
    ]);
    // sign: a small airship
    let sign = union(&[ball(cfg, 0.0, -0.4, 24.0, 1.7, [2.0, 0.5, 0.85], 28), upright(&[[2.4, 23.2], [4.2, 22.4], [4.2, 25.6], [2.4, 24.8]], -1.0, SINK)]);
    union(&[diff(&(&shell + &union(&dress)), &holes), clerk, hat, outer(&sign.translate(0.0, 0.0, 1.4), "front", r)])
}

/// The deck: planks in an iron frame with a rail, open at the landing, the lift and the gondola; flat below, with holes for the
/// pins.
fn deck(cfg: &Cfg) -> Manifold {
    let d = D;
    let mut m = vec![&bx(d[0], d[1], d[2], d[3], Z0, Z1) - &boards(cfg, inset(d, 1.4), Z1, [0.3, 0.72, 0.5])];
    let rr = cfg.pick(0.42, 0.55);
    for f in FACES {
        m.extend(arange(-24.0, 25.0, 6.0).into_iter().map(|x| outer(&rivet(cfg, x, 0.0, Z0 + 1.3, rr), f, d)));
    }
    let e = inset(d, RAIL[0]);
    let run = |a: [f64; 2], b: [f64; 2]| {
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let n = (l / 8.0).ceil() as usize;
        let p: Vec<[f64; 3]> = (0..=n).map(|k| k as f64 / n as f64).map(|t| [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), Z1]).collect();
        railing(cfg, &p, 8.6)
    };
    // front: from the landing to the right; the lift and the landing stay open
    m.push(run([STAIR[1] + 1.4, e[2]], [e[1], e[2]]));
    m.push(run([e[1], e[2]], [e[1], MAST[1] - 9.0]));
    m.push(run([e[1], MAST[1] + 9.0], [e[1], e[3]]));
    m.push(run([e[1], e[3]], [e[0], e[3]]));
    m.push(run([e[0], e[3]], [e[0], e[2]]));
    // brass bell to call the ship, on the corner post
    m.push(cyl(e[1], e[2], Z1 - 0.5, 1.1, 14.0, 20));
    m.push(lathe(cfg, &[[0.0, 0.0], [2.2, 0.0], [1.9, 0.8], [1.3, 2.8], [0.0, 3.4]], e[1], e[2], Z1 + 12.4, 28));
    let holes: Vec<Manifold> = [PX[0], PX[2]].iter().flat_map(|x| [PY[0], PY[2]].map(|y| cyl(*x, y, Z0 - 1.0, PIN[0] + CLEAR, PIN[1] + 1.2, cfg.seg(32)))).collect();
    diff(&union(&m), &holes)
}

/// Half section of the envelope: radius at the part t of its length, from -1 (bow) to 1 (stern).
fn hull_radius(t: f64) -> f64 {
    let k = if t < 0.0 { 2.2 } else { 1.7 };
    ENV[1] * (1.0 - t.abs().powf(k)).max(0.0).powf(0.62)
}

/// The airship over the mast, its middle at x = y = 0, its bow toward -Y.
fn airship(cfg: &Cfg) -> Manifold {
    let [gw, gl, gf] = GONDOLA;
    let [az, _, al] = ENV;
    let z0 = HEAD;
    // gondola: a boat with a flat keel, planked, open on the inside
    let ring = |w: f64, l: f64, z: f64, h: f64| hull(&[bx(-w, w, -l + 4.6, l - 1.0, z, z + h), bx(-0.4 * w, 0.4 * w, -l, l, z, z + h)]);
    let rim = z0 + 11.4;
    let outer_hull = hull(&[ring(gw - 1.8, gl - 1.4, z0, 0.1), ring(gw, gl, z0 + 3.0, 0.1), ring(gw, gl, rim - 0.1, 0.1)]);
    let well = ring(gw - 1.4, gl - 1.6, gf, 20.0);
    let mut out = vec![outer_hull];
    out.extend([z0 + 4.4, rim - 1.6].map(|z| ring(gw + 0.5, gl + 0.5, z, 1.4)));
    for s in [-1.0, 1.0] {
        out.extend([-6.0, -1.0, 4.0, 9.0].map(|y| cyl_x(y, z0 + 7.8, 1.5, (s * (gw - 1.0)).min(s * (gw + 0.6)), (s * (gw - 1.0)).max(s * (gw + 0.6)), cfg.seg(28))));
    }
    // gangway toward the deck
    let gate = bx(-gw - 3.0, -gw + 3.0, -3.0, 3.0, gf, rim + 5.0);
    let socket = lathe(cfg, &[[0.0, z0 - 1.0], [CONE[0] + CLEAR, z0 - 1.0], [CONE[0] + CLEAR, z0], [CONE[1] + CLEAR, z0 + CONE[2]], [CONE[1] + CLEAR, z0 + CONE[2] + 0.4], [0.0, z0 + CONE[2] + 0.4]], 0.0, 0.0, 0.0, 64);
    let boat = diff(&union(&out), &[well, gate, socket]);
    let mut out = vec![boat];
    // benches, helm, the steam engine at the stern with its two screws
    out.push(bx(gw - 3.6, gw - 1.0, -6.4, 4.0, gf - 0.3, gf + 4.0));
    out.push(cyl(0.0, -8.6, gf - 0.3, 0.9, 6.4, 20));
    out.push(valve(cfg, v(0.0, -8.6, gf + 6.6), 2.6, 1.0));
    out.push(cyl_x(6.4, gf + 3.2, 3.0, -4.6, 4.6, cfg.seg(40)));
    out.push(bx(-3.4, 3.4, 4.2, 8.6, gf - 0.3, gf + 2.0));
    out.push(gauge(cfg, 0.0, 3.7, gf + 3.4, 1.7, 60.0));
    out.push(chain(&[v(3.0, 6.4, gf + 5.6), v(3.0, 6.4, gf + 9.0)], &[1.0], 20));
    for s in [-1.0, 1.0] {
        let c = v(4.0 * s, gl + 0.2, z0 + 7.6);
        out.push(rod(v(c[0], gl - 2.0, c[2]), v(c[0], gl + 2.2, c[2]), 1.0, 20));
        let blade = |a: f64| hull(&[cyl_y(0.0, 0.0, 0.8, -0.5, 0.5, 16), cyl_y(3.0 * a.cos(), 3.0 * a.sin(), 1.0, -0.4, 0.4, 16)]);
        out.push(union(&(0..3).map(|k| blade(2.0 * PI * k as f64 / 3.0 + 0.5 + s)).collect::<Vec<_>>()).translate(c[0], gl + 2.0, c[2]));
        out.push(ball(cfg, c[0], gl + 2.4, c[2], 1.1, [1.0; 3], 20));
    }
    // struts to the envelope, crossed stays
    let foot = |s: f64, y: f64| v(s * (gw - 0.7), y, rim - 0.6);
    let head = |s: f64, y: f64| {
        let r = hull_radius(y / al);
        v(s * 0.55 * r, y, az - 0.8 * r)
    };
    let q = cfg.pick(0.95, 1.05);
    for s in [-1.0, 1.0] {
        for y in [-7.6, 0.0, 8.6] {
            if s < 0.0 && y == 0.0 {
                continue;
            }
            out.push(rod(foot(s, y), head(s, y), q, 20));
            out.push(ball(cfg, foot(s, y)[0], y, rim, 1.4, [1.0; 3], 20));
        }
        out.push(rod(foot(s, -7.6), head(s, -16.0), 0.8 * q, 16));
        out.push(rod(foot(s, 8.6), head(s, 17.0), 0.8 * q, 16));
    }
    // envelope: gores between seams, three hoops, a brass nose, fins with a rudder
    let line = |g: f64| {
        let mut p: Vec<[f64; 2]> = (0..=36).map(|k| -1.0 + k as f64 / 18.0).map(|t| [hull_radius(t) + if t.abs() < 1.0 { g } else { 0.0 }, al * t]).collect();
        p.insert(0, [0.0, -al]);
        p.push([0.0, al]);
        p.dedup_by(|a, b| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() < 1e-9);
        // the axis Z of the lathe becomes +Y
        lathe(cfg, &p, 0.0, 0.0, 0.0, 96).rotate(-90.0, 0.0, 0.0)
    };
    let (body, skin) = (line(0.0), line(0.45));
    let w = cfg.pick(0.5, 0.6);
    let mut seams: Vec<Manifold> = (0..12).map(|k| bx(-w, w, -40.0, 40.0, 0.0, 20.0).rotate(0.0, 30.0 * k as f64 + 15.0, 0.0)).collect();
    seams.extend([-0.62, 0.0, 0.6].map(|t| bx(-20.0, 20.0, al * t - 0.9, al * t + 0.9, -20.0, 20.0)));
    let mut ship = vec![body, &skin ^ &union(&seams)];
    ship.push(cylinder(3.4, 1.0, 3.6, cfg.seg(32)).rotate(-90.0, 0.0, 0.0).translate(0.0, -al - 0.3, 0.0));
    let t = cfg.pick(0.6, 0.7);
    let fin = upright(&[[18.0, 4.0], [33.8, 0.0], [34.6, 11.6], [30.0, 12.0]], -t, t).rotate(0.0, 0.0, 90.0);
    ship.extend([0.0, 90.0, 180.0, 270.0].map(|a| fin.rotate(0.0, a, 0.0)));
    ship.extend([0.0, 90.0, 180.0, 270.0].map(|a| ball(cfg, 0.0, 30.2, 11.4, 1.1, [1.0; 3], 16).rotate(0.0, a, 0.0)));
    // pressure gauge and a riveted patch on the flank toward the deck
    ship.push(&(&line(0.8) ^ &bx(-20.0, -5.0, -9.0, -2.0, -3.0, 4.0)) - &bx(-20.0, 20.0, -6.0, -5.0, -1.0, 2.0));
    ship.push(outer(&gauge(cfg, 0.0, 0.0, 0.0, 2.4, 50.0), "left", [-ENV[1] + 0.1, 9.0, 0.0, 12.0]));
    out.push(union(&ship).translate(0.0, 0.0, az));
    out.push(Gear { c: [0.0, 0.0], n: 8, a: 0.0 }.solid(cfg, GEAR).scale(0.6, 0.8, 0.6).translate(0.0, -gl + 0.1, z0 + 7.0));
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// The deck is 25 mm or more above the ground and takes a 50 mm base between its rails.
    #[test]
    fn deck_takes_a_large_base() {
        assert!(Z1 - GROUND >= 25.0);
        for (a, b) in [(D[0], D[1]), (D[2], D[3])] {
            assert!(b - a - 2.0 * (RAIL[0] + RAIL[1]) >= 50.0);
        }
        assert!(PIN[1] + 0.2 < Z1 - Z0 - 0.8, "the holes break through the planks");
    }

    /// The ship clears the deck, stays over the plate and is balanced over the mast.
    #[test]
    fn airship_has_room() {
        assert!(MAST[0] - GONDOLA[0] - 0.5 > D[1] + 0.3, "the gondola scrapes the deck");
        assert!(MAST[0] + 12.5 < 38.1 && MAST[1] - ENV[2] - 0.4 > -38.1 && MAST[1] + ENV[2] < 38.1);
        assert!((GONDOLA[2] - Z1).abs() < 4.0, "too high a step from the deck");
        assert!(ENV[0] - ENV[1] - 0.8 > Z1 + 8.6 + 1.1, "the envelope sits on the rail");
        assert!(HEAD + CONE[2] + 0.4 < GONDOLA[2] - 0.8, "the socket breaks through the floor");
    }

    /// Stairs, lift and mast stand clear of the deck; the stairs are steep enough to print.
    #[test]
    fn base_clears_the_deck() {
        assert!(STAIR[3] < D[2] - 0.3 && LIFT[3] < D[2] - 0.3);
        assert!(Z1 - GROUND > STAIR[0] - STAIR[1]);
        assert!(MAST[0] - 7.0 - 2.4 > PX[2] + PIER && MAST[0] - 6.4 > D[1] + 0.3);
    }
}

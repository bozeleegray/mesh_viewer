//! Haunted Gothic Town (#141), batch 2: Ruined Castle Tower (#146), 2x2. Round tower of three storeys. Ground floor with a
//! prison cell behind bars; alchemist's room with a breach in its wall; a top floor open to the sky, its wall broken down to
//! the floor on one side and the floor broken off there too, with bats asleep under the edge. The fallen piece of wall leans
//! at the foot of the tower. Solid winding stairs join the floors.
//!
//! Units mm, Z up, front = -Y. Angles in degrees from +X. Prints: ground, first, top.
use crate::geom::v;
use crate::kits::capital::{chest, houses_jar, shelf, stool, table};
use crate::kits::gothic::{ZF, ZG, bat, candelabrum, cobweb, doorway, window, wet_plate};
use crate::kits::mountain::flag_joints;
use crate::kits::ruin::{beam, course, crack, creeper, mound, round_wall, rubble, sector};
use crate::kits::ruin_props::{plan, skull};
use crate::kits::underdark::{filled, shackles, up};
use crate::kits::village::{G, Opening, T, arange, bx, cone, cyl, diff, hull, rod, sphere, union};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Outer and inner radius of the wall.
const RO: f64 = 20.6;
const RI: f64 = RO - T;
/// Floor joints; each storey has 36 mm of whole courses.
const Z1: f64 = ZG + 36.0;
const Z2: f64 = Z1 + 36.0;
const STOREY: f64 = 36.0;
/// Floor slab.
const SLAB: f64 = 2.0;
/// Inner radius of the stairs.
const RS: f64 = 12.0;
/// Angles of the two flights, foot and head.
const FLIGHT1: [f64; 2] = [-50.0, 75.0];
const FLIGHT2: [f64; 2] = [95.0, 220.0];
/// Side on which the upper wall and the edge of the top floor have fallen.
const BREACH: [f64; 2] = [-76.0, -8.0];
/// Depth of the lips under the floors; the bats are no longer than this.
const LIP: f64 = 4.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(146);
    let rng = &mut rng;
    filled(vec![("ground", ground(cfg, rng)), ("first", first(cfg, rng)), ("top", top(cfg, rng))])
}

/// The point at the radius r and the angle a.
fn polar(r: f64, a: f64) -> [f64; 2] {
    let (s, c) = a.to_radians().sin_cos();
    [r * c, r * s]
}

/// From the frame of the front face onto the wall at the angle a.
fn on(m: &Manifold, a: f64) -> Manifold {
    m.translate(0.0, -RO, 0.0).rotate(0.0, 0.0, a + 90.0)
}

/// Pointed opening in the round wall at the angle a: cutter, solid kept free of blocks, dressing.
fn opening(cfg: &Cfg, o: &Opening, a: f64) -> [Manifold; 3] {
    let shape = |y0: f64, y1: f64, z0: f64, grow: f64| pointed_shape(cfg, 0.0, z0, o.w, o.h + o.z0 - z0, y0, y1, grow, None);
    let hole = shape(-9.0, 12.0, o.z0 - 1.0, 0.0);
    let mut dress = vec![&shape(-0.6, 1.9, o.z0, 1.8) - &hole];
    if o.kind == "pointed" {
        let g = cfg.pick(0.5, 0.6);
        dress.push(bx(-g, g, 0.8, 0.8 + 2.0 * g, o.z0 - 0.2, o.z0 + o.h));
        dress.push(bx(-o.w / 2.0 - 2.4, o.w / 2.0 + 2.4, -1.0, 1.9, o.z0 - 1.2, o.z0));
    }
    [shape(-4.0, 6.5, o.z0, 0.0), shape(-4.0, 1.9, o.z0 - 1.2, 1.9), union(&dress)].map(|m| on(&m, a))
}

/// Wall of a storey from z0 with its openings (each with its angle); prof: broken top [angle, z].
fn wall(cfg: &Cfg, z0: f64, prof: &[[f64; 2]], ops: &[(Opening, f64)], cracks: &[(f64, Vec<[f64; 2]>)], rng: &mut Rng) -> Manifold {
    let n = (STOREY / course(cfg)).round() as i64;
    let (mut cuts, mut clear, mut dress) = (Vec::new(), Vec::new(), Vec::new());
    for (o, a) in ops {
        let [cut, free, ring] = opening(cfg, o, *a);
        cuts.push(cut);
        clear.push(free);
        dress.push(ring);
    }
    let m = round_wall(cfg, RO, z0, n, rng, prof, -180.0, 180.0, T, None, &clear, &cuts);
    let lines: Vec<Manifold> = cracks.iter().map(|(a, pts)| on(&crack(cfg, pts, 0.0, 0.8), *a)).collect();
    union(&[vec![diff(&m, &lines)], dress].concat())
}

/// Solid stair along the wall from the floor at z0 to the one at z1; the last rise leads onto the upper floor.
fn flight(cfg: &Cfg, [a0, a1]: [f64; 2], z0: f64, z1: f64) -> Manifold {
    let n = 12;
    let (da, dz) = ((a1 - a0) / n as f64, (z1 - z0) / (n + 1) as f64);
    let steps = (0..n).map(|k| {
        let (a, z) = (a0 + k as f64 * da, z0 + (k + 1) as f64 * dz);
        // each step runs a little into the next one, which is higher
        sector(cfg, RS, RI + 0.3, a, a + da + if k + 1 < n { 0.4 } else { 0.0 }, z0 - 0.3, z)
    });
    let m = union(&steps.collect::<Vec<_>>());
    // joints of the masonry in the well side
    let g = cfg.pick(0.16, 0.28);
    let joints: Vec<Manifold> = arange(z0 + 3.4, z1 - 3.0, cfg.pick(3.4, 4.6))
        .into_iter()
        .map(|z| &cyl(0.0, 0.0, z - g, RS + 0.35, 2.0 * g, cfg.seg(96)) - &cyl(0.0, 0.0, z - 1.0, RS - 2.0, 2.0, 48))
        .collect();
    diff(&m, &joints)
}

/// Way of a flight through the floor above it: the part over its upper steps.
fn hatch(cfg: &Cfg, [_, a1]: [f64; 2], z: f64) -> Manifold {
    sector(cfg, RS - 0.4, RI, a1 - 70.0, a1 + 1.0, z - 1.0, z + SLAB + 1.0)
}

/// Floor slab on the wall at z with its lip, boarded, open over the flight below.
fn floor(cfg: &Cfg, z: f64, below: [f64; 2]) -> Manifold {
    let s = cfg.seg(128);
    // the stones inside the wall stand 0.2 mm proud
    let r = RI - 0.5;
    let lip = &cyl(0.0, 0.0, z - LIP, r, LIP + 0.5, s) - &cyl(0.0, 0.0, z - LIP - 1.0, r - 1.6, LIP + 3.0, s);
    let lip = &lip - &sector(cfg, RS, RO, below[1] - 72.0, below[1] + 3.0, z - LIP - 1.0, z + 1.0);
    let g = cfg.pick(0.17, 0.28);
    let mut cuts: Vec<Manifold> = arange(-RI + 2.8, RI - 1.0, cfg.pick(2.8, 3.6))
        .into_iter()
        .map(|x| {
            let y = (RI * RI - x * x).sqrt() - 0.4;
            bx(x - g, x + g, -y, y, z + SLAB - 0.35, z + SLAB + 1.0)
        })
        .collect();
    cuts.push(hatch(cfg, below, z));
    diff(&union(&[cyl(0.0, 0.0, z, RO, SLAB, s), lip]), &cuts)
}

fn ivy(cfg: &Cfg, a: f64, path: &[[f64; 2]], rng: &mut Rng) -> Manifold {
    creeper(cfg, path, rng, Some(RO), Some(cfg.pick(0.9, 1.4)), 5.0).rotate(0.0, 0.0, a + 90.0)
}

fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let dry = [[-18.0, 18.0, -10.0, 10.0], [-10.0, 10.0, -18.0, 18.0], [-14.6, 14.6, -14.6, 14.6]];
    let door = doorway(0.0, ZF, 10.0, 30.0);
    let slot = window(0.0, 21.0, 3.4, 9.0);
    let ops = [(door, -90.0), (slot, 165.0), (slot, 118.0)];
    let cracks = [
        (-52.0, vec![[0.0, 38.5], [1.6, 33.0], [-0.8, 28.0], [1.2, 22.0], [-0.4, 17.0]]),
        (40.0, vec![[0.0, 32.0], [-1.6, 26.0], [0.8, 20.0], [-0.6, 14.0]]),
        (-160.0, vec![[0.0, 38.5], [1.2, 32.0], [-1.0, 26.0]]),
    ];
    let shell = wall(cfg, ZG, &[], &ops, &cracks, rng);
    let paving = flag_joints(cfg, -RI, RI, -RI, RI, ZF, rng, 5.4, &[]);
    let paving = diff(&cyl(0.0, 0.0, 1.2, RI + 0.2, ZF - 1.2, cfg.seg(96)), &paving);
    // battered foot, open at the door
    let foot = &cone(0.0, 0.0, 1.4, RO + 1.5, RO, 6.0, cfg.seg(128)) - &cyl(0.0, 0.0, 0.0, RI + 1.0, 20.0, 64);
    let foot = &foot - &bx(-5.0, 5.0, -30.0, 0.0, ZF, 40.0);
    let mut parts = vec![
        wet_plate(cfg, G, G, rng, &dry, &[[-21.6, -20.6, 2.2], [21.6, 21.4, 2.0]], 12),
        shell,
        paving,
        foot,
        bx(-6.6, 6.6, -24.2, -19.4, 1.2, ZG + 0.5),
        flight(cfg, FLIGHT1, ZF, Z1 + SLAB),
        ivy(cfg, -135.0, &[[0.0, 2.0], [1.4, 9.0], [-0.8, 16.0], [1.6, 23.0], [0.2, 30.0], [1.6, 36.0]], rng),
        ivy(cfg, 75.0, &[[0.0, 2.0], [-1.4, 9.0], [0.8, 16.0], [-1.0, 24.0]], rng),
        ivy(cfg, 20.0, &[[0.0, 2.0], [1.6, 8.0], [0.0, 14.0]], rng),
    ];
    parts.extend(cell(cfg));
    // what has fallen from the top: a heap in the front right corner, a piece of the wall leaning on it
    let heap = mound(18.4, -18.4, 8.4, 8.4, 3.2);
    parts.push(rubble(cfg, &heap, [13.6, 24.7, -24.7, -13.6], rng, 22, [1.7, 3.2], ZG - 0.2, &[], 0.5, &[]));
    let n = cfg.choose(4, 3);
    let piece = round_wall(cfg, RO, 0.0, n, rng, &[[-11.0, 9.0], [-3.0, 14.0], [4.0, 14.4], [11.0, 7.0]], -11.0, 11.0, T, None, &[], &[]);
    parts.push(piece.translate(-RO, 0.0, 0.0).rotate(0.0, -34.0, 0.0).translate(30.0, 0.0, 1.8).rotate(0.0, 0.0, -45.0));
    // nothing of it reaches past the plate
    &union(&parts) ^ &bx(-G, G, -G, G, -1.0, 60.0)
}

/// Prison cell on the left: a grille with a gate across the room, shackles, a straw bed and what is left of a prisoner.
fn cell(cfg: &Cfg) -> Vec<Manifold> {
    let (a0, a1) = (97.0, 233.0);
    let ([xa, ya], [xb, yb]) = (polar(RI + 0.2, a0), polar(RI + 0.2, a1));
    let l = f64::hypot(xb - xa, yb - ya);
    let turn = (yb - ya).atan2(xb - xa).to_degrees();
    let (r, h) = (cfg.pick(0.6, 0.75), 25.0);
    // grille along x from 0 to l
    let mut grille = vec![bx(0.0, l, -1.1, 1.1, ZF + h - 0.6, ZF + h + 1.8), bx(0.0, l, -1.0, 1.0, ZF - 0.3, ZF + 0.8)];
    let n = (l / cfg.pick(2.5, 3.2)).round();
    let (g0, g1) = (l * 0.4, l * 0.4 + 9.0);
    for k in 1..n as usize {
        let x = l * k as f64 / n;
        if (x - g0).abs() > 1.6 && (x - g1).abs() > 1.6 {
            grille.push(cyl(x, 0.0, ZF, r, h, 14));
        }
    }
    let t = cfg.pick(0.5, 0.65);
    grille.extend([6.0, 16.0].map(|z| bx(0.0, l, -t, t, ZF + z, ZF + z + 1.2)));
    // posts of the gate, its hinges, a lock plate
    grille.extend([g0, g1].map(|x| bx(x - 0.8, x + 0.8, -0.8, 0.8, ZF - 0.2, ZF + h)));
    grille.extend([6.0, 16.0].map(|z| cyl(g0, 0.0, ZF + z - 0.6, 1.15, 2.4, 16)));
    grille.push(bx(g1 - 2.4, g1 + 0.8, -1.2, 1.2, ZF + 10.0, ZF + 13.4));
    let grille = union(&grille).rotate(0.0, 0.0, turn).translate(xa, ya, 0.0);
    let inside = cyl(0.0, 0.0, 0.0, RI + 0.4, 60.0, cfg.seg(96));
    let [sx, sy] = polar(RI + 0.1, 188.0);
    let [hx, hy] = polar(14.6, 146.0);
    let straw = sphere(1.0, 20).scale(3.0, 5.0, 1.5).rotate(0.0, 0.0, -34.0).translate(hx, hy, ZF);
    let [kx, ky] = polar(15.2, 190.0);
    let bone = |a: [f64; 2], b: [f64; 2]| {
        let (p, q) = (v(a[0], a[1], ZF + 0.35), v(b[0], b[1], ZF + 0.35));
        let k = cfg.pick(0.45, 0.6);
        union(&[rod(p, q, k, 10), sphere(k * 1.6, 10).translate(p[0], p[1], p[2]), sphere(k * 1.6, 10).translate(q[0], q[1], q[2])])
    };
    vec![
        &grille ^ &inside,
        // the plate faces the middle of the room
        shackles(cfg, sx, sy, ZF + 15.0, 6.4, 188.0 - 90.0),
        &straw ^ &inside,
        skull(kx, ky, ZF, 1.0, 100.0),
        bone([kx + 1.8, ky - 2.6], [kx + 0.4, ky + 3.2]),
        bone([kx + 2.6, ky + 1.0], [kx + 1.0, ky - 3.4]),
        // slop bucket
        &cone(-12.5, -8.1, ZF - 0.2, 1.5, 1.9, 3.4, 24) - &cone(-12.5, -8.1, ZF + 1.4, 1.0, 1.3, 3.0, 24),
    ]
}

fn first(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zf = Z1 + SLAB;
    let head = Z1 + STOREY;
    let prof = [
        [-180.0, head],
        [-86.0, head],
        [-76.0, head - 7.0],
        [-66.0, head - 15.0],
        [-42.0, head - 20.0],
        [-22.0, head - 17.0],
        [-10.0, head - 8.0],
        [-2.0, head],
        [180.0, head],
    ];
    let ops = [(window(0.0, zf + 7.0, 5.0, 14.0), -101.0), (window(0.0, zf + 19.0, 4.4, 10.0), 122.0), (window(0.0, zf + 7.0, 4.4, 13.0), 84.0)];
    let cracks = [
        (-44.0, vec![[0.0, Z1 + 17.0], [-1.6, Z1 + 11.0], [0.6, Z1 + 5.0], [0.0, Z1 - 0.5]]),
        (12.0, vec![[0.0, Z1 + 32.0], [1.8, Z1 + 25.0], [-0.4, Z1 + 18.0], [1.0, Z1 + 11.0]]),
        (170.0, vec![[0.0, Z1 + 24.0], [-1.6, Z1 + 16.0], [0.4, Z1 + 9.0]]),
    ];
    let mut parts = vec![
        floor(cfg, Z1, FLIGHT1),
        wall(cfg, Z1, &prof, &ops, &cracks, rng),
        flight(cfg, FLIGHT2, zf, Z2 + SLAB),
        ivy(cfg, -140.0, &[[0.0, Z1 + 2.0], [1.4, Z1 + 9.0], [-0.6, Z1 + 16.0], [1.2, Z1 + 23.0]], rng),
        ivy(cfg, 58.0, &[[0.0, Z1 + 12.0], [-1.2, Z1 + 5.0], [0.0, Z1 + 0.6]], rng),
    ];
    parts.extend(laboratory(cfg, zf));
    union(&parts)
}

/// Alchemist's bench under the breach, still, shelf of jars, furnace.
fn laboratory(cfg: &Cfg, zf: f64) -> Vec<Manifold> {
    // frame of a place at the wall: +y points at the wall
    let at = |m: Manifold, a: f64, r: f64| m.translate(0.0, r, 0.0).rotate(0.0, 0.0, a - 90.0);
    let h = 6.6;
    let r = cfg.pick(0.5, 0.65);
    // still: a round flask over a burner, its beak into a second flask
    let still = [
        cyl(-2.8, 0.0, zf + h - 0.2, 1.3, 1.4, 20),
        sphere(1.7, 24).translate(-2.8, 0.0, zf + h + 2.4),
        cone(-2.8, 0.0, zf + h + 3.6, 0.9, 0.6, 2.0, 16),
        sphere(0.75, 14).translate(-2.8, 0.0, zf + h + 5.8),
        rod(v(-2.8, 0.0, zf + h + 5.8), v(0.4, 0.0, zf + h + 2.6), r, 12),
        cone(0.6, 0.0, zf + h - 0.2, 1.4, 0.7, 2.8, 20),
    ];
    let bench = union(&[
        table(cfg, 0.0, 0.0, zf, 11.0, 5.4, h),
        union(&still),
        // open book, small jar
        bx(2.2, 4.8, -1.8, 0.4, zf + h - 0.2, zf + h + 0.8),
        bx(3.2, 3.8, -1.8, 0.4, zf + h - 0.2, zf + h + 1.2),
        houses_jar(cfg, 3.8, 1.6, zf + h - 0.1, 0.8, 1.8),
        // sack and jar under it
        sphere(1.0, 20).scale(1.7, 1.5, 2.2).translate(-2.6, 0.6, zf + 1.4),
        houses_jar(cfg, 1.6, 0.4, zf - 0.2, 1.3, 3.2),
    ]);
    let (zs, yw) = (zf + 13.0, RI);
    // the ends of the shelf run into the round wall
    let mut rack = vec![shelf(-3.4, 3.4, yw - 0.3, zs, 3.0, 1.0)];
    rack.extend([(-2.2, 2.6), (0.1, 3.6), (2.3, 2.2)].map(|(x, h)| houses_jar(cfg, x, yw - 2.0, zs + 0.9, 0.95, h)));
    // furnace with a fire door and a flask on top
    let furnace = union(&[
        cone(0.0, 0.0, zf - 0.3, 2.9, 2.2, 8.3, 32),
        cyl(0.0, 0.0, zf + 7.6, 2.5, 0.9, 32),
        sphere(1.3, 20).translate(0.0, 0.0, zf + 9.4),
        cyl(0.0, 0.0, zf + 10.2, cfg.pick(0.5, 0.65), 1.6, 14),
    ]);
    let mouth = hull(&[bx(-0.9, 0.9, -4.0, -1.6, zf + 1.0, zf + 2.2), bx(-0.2, 0.2, -4.0, -1.6, zf + 3.2, zf + 3.4)]);
    let web = |a: f64, r: f64, z: f64| up(polar(r, a), z);
    vec![
        at(bench, -48.0, 11.4),
        at(union(&rack), -126.0, 0.0),
        at(&furnace - &mouth, -12.0, 14.4),
        stool(cfg, 3.0, -2.6, zf, 4.2),
        cobweb(cfg, web(-80.0, 16.0, zf + 9.0), &[web(-70.0, RI + 0.2, zf + 12.0), web(-76.0, RI + 0.2, zf + 6.0), web(-86.0, RI + 0.2, zf + 5.0)]),
    ]
}

fn top(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zf = Z2 + SLAB;
    let prof = [
        [-180.0, 108.0],
        [-150.0, 110.0],
        [-128.0, 99.0],
        [-104.0, 87.0],
        [-88.0, 79.0],
        [-80.0, Z2],
        [-4.0, Z2],
        [8.0, 79.0],
        [34.0, 84.0],
        [60.0, 93.0],
        [84.0, 101.0],
        [110.0, 108.0],
        [140.0, 110.0],
        [180.0, 108.0],
    ];
    let ops = [(window(0.0, zf + 9.0, 5.0, 13.0), 124.0), (window(0.0, zf + 9.0, 5.0, 13.0), -152.0)];
    let cracks = [
        (75.0, vec![[0.0, 95.0], [1.4, 90.0], [-0.8, 84.0], [0.8, 78.0]]),
        (178.0, vec![[0.0, 107.0], [-1.6, 100.0], [0.6, 93.0], [-0.6, 86.0]]),
    ];
    // edge of the floor in the breach
    let edge = [(15.6, BREACH[0]), (12.6, -68.0), (14.6, -58.0), (11.6, -47.0), (13.8, -37.0), (11.8, -26.0), (14.8, -16.0), (17.0, BREACH[1])];
    let mut gone: Vec<[f64; 2]> = edge.iter().rev().map(|&(r, a)| polar(r, a)).collect();
    gone.extend([BREACH[0], -60.0, -40.0, -20.0, BREACH[1]].map(|a| polar(30.0, a)));
    let mut parts = vec![
        diff(&floor(cfg, Z2, FLIGHT2), &[plan(&gone, Z2 - LIP - 2.0, zf + 1.0)]),
        wall(cfg, Z2, &prof, &ops, &cracks, rng),
    ];
    // three joists reach out past the broken boards
    for (off, reach) in [(-6.0, 15.8), (0.2, 17.2), (6.2, 16.2)] {
        let p = |t: f64| {
            let (s, c) = (-42.0_f64).to_radians().sin_cos();
            v(t * c - off * s, t * s + off * c, Z2 - 1.0)
        };
        parts.push(beam(cfg, p(-7.0), p(reach), 2.0, rng, [false, true], false, Some(2.4), 0.0));
    }
    // bats under the edge, between the joists
    for (r, a, turn) in [(10.9, -61.0, 20.0), (7.4, -67.0, -30.0), (10.4, -24.0, 60.0), (6.6, -14.0, 10.0)] {
        let [x, y] = polar(r, a);
        parts.push(bat(cfg, cfg.pick(0.95, 1.0)).rotate(0.0, 0.0, turn).translate(x, y, Z2 + 0.1));
    }
    // blocks that lie where they fell, a chest nobody has found, a beam of the lost roof leaning on the wall
    let heap = mound(4.0, 12.4, 5.4, 4.4, 2.6);
    let heap = rubble(cfg, &heap, [-2.0, 10.0, 8.0, 16.0], rng, 12, [1.5, 2.8], zf - 0.2, &[], 0.4, &[]);
    parts.push(&heap ^ &cyl(0.0, 0.0, 0.0, RI + 0.3, 200.0, 64));
    parts.push(chest(cfg, -2.6, 2.6, -1.9, 1.9, zf, 3.4).rotate(0.0, 0.0, 34.0).translate(-3.6, -12.4, 0.0));
    parts.push(candelabrum(cfg, 5.0).rotate(0.0, 0.0, 70.0).translate(3.2, -6.4, zf));
    parts.push(beam(cfg, v(7.0, 2.0, zf + 0.8), up(polar(RI + 0.4, 106.0), zf + 21.0), 2.2, rng, [true, false], true, None, 12.0));
    union(&parts)
}

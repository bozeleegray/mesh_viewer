//! Lightning Tower (#1614), 2x2. Pieces: base, mast.
//!
//! The mast on the roof catches the lightning on its stacked copper rings; a bus bar leads it into the jars in the base.
//!
//! Detail pass (#2864): somebody has left the door open. A ewe has climbed the keeper's glass-footed stool and licks at the bolt
//! in one of the jars. Her wool stands on end and two lambs stick to her; the third, on the doorstep, is just being pulled in. On
//! the lowest ring of the mast three crows sit in a row, and the one below the bolt looks like a thistle.
use crate::geom::{rot, v, M3, V3};
use crate::kits::cog::{gauge, plate, street, Gear, GROUND};
use crate::kits::cog_house::{lamp, leaf, riser, vent, Head, Mansard, Storey, GEAR};
use crate::kits::cog_works::warning;
use crate::kits::infernal::{inner, iron_chain};
use crate::kits::place::Local;
use crate::kits::sheep;
use crate::kits::underdark::{ball, filled, lathe, stool};
use crate::kits::village::{bx, chain, cyl_x, field, rod, solid, torus, union};
use crate::kits::village_props::crow;
use crate::rng::Rng;
use crate::sdf::{add, sub, Ellipsoid, Op};
use crate::{Built, Cfg, Manifold, Result};

/// Outer faces of the walls (x0, x1, y0, y1), floor and wall head.
const R: [f64; 4] = [-20.4, 20.4, -12.6, 20.6];
const F: f64 = 3.4;
const W: f64 = 38.4;
/// Middle of the mast.
const C: [f64; 2] = [0.0, 4.0];
/// The storage jars: their x, their y, their radius.
const JARS: [f64; 5] = [-14.0, -7.0, 0.0, 7.0, 14.0];
const JY: f64 = 13.6;
const JR: f64 = 2.8;
/// Foot of the jars, on their stand.
const JZ: f64 = F + 2.6;
/// The keeper's stool: its place, its height, the radius of its seat.
const STOOL: [f64; 2] = [-7.3, 2.2];
const SEAT_H: f64 = 5.6;
const SEAT_R: f64 = 2.3;
/// Top of the doorstep.
const STEP_TOP: f64 = F - 0.4;
/// Rings of the mast: how many, height of the first above the roof, their distance.
const RINGS: usize = 6;
const FIRST: f64 = 9.0;
const STEP: f64 = 8.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1614);
    filled(vec![("base", base(cfg, &mut rng)), ("mast", mast(cfg))])
}

/// Radius of the ring k and of the mast at it.
fn ring(k: usize) -> [f64; 2] {
    [10.6 - 1.2 * k as f64, 4.4 - 0.4 * k as f64]
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut s = Storey::new(R, [GROUND - 0.5, F, W]);
    let inn = s.inn();
    let [front, back, left, right] = &mut s.faces;
    // the jars show through the wide window
    front.door(cfg, [-10.4, F, 12.0, 30.2], Head::Cut).window(cfg, [7.4, 10.0, 15.0, 17.6], Head::Flat, false);
    front.add([warning(cfg, 7.4, 29.6, 3.4, 0)]);
    back.add([plate(cfg, -8.0, 8.0, 10.0, 24.0), warning(cfg, 0.0, 11.4, 6.2, 0)]);
    back.porthole(cfg, -13.0, 27.0, 3.6).porthole(cfg, 13.0, 27.0, 3.6);
    back.add([riser(cfg, -10.4, 7.6, 20.0), riser(cfg, 10.4, 7.6, 20.0), gauge(cfg, 0.0, -0.4, 28.4, 2.6, 130.0)]);
    left.porthole(cfg, -7.4, 21.0, 4.2);
    left.add([warning(cfg, 5.0, 12.0, 6.4, 1), riser(cfg, 13.0, 7.6, 34.0), plate(cfg, -11.8, -3.0, 7.4, 13.4), Gear { c: [5.0, 29.8], n: 8, a: 0.0 }.solid(cfg, GEAR)]);
    // right: the spring that turns the switch drum, and the earth line
    let big = Gear { c: [-5.0, 24.0], n: 16, a: 0.0 };
    right.add([big.solid(cfg, GEAR), big.next(-60.0, 8, 0.4).solid(cfg, GEAR), warning(cfg, 8.2, 24.0, 4.4, 2), riser(cfg, 11.6, 7.6, 22.0)]);

    let fit = &union(&switch_room(cfg, inn)) ^ &s.space();
    let keep = [[R[0] - 0.8, R[1] + 0.8, R[2] - 0.8, R[3] + 0.8]];
    let mut out = vec![s.solid(cfg), fit, street(cfg, 2.0, 2.0, &[], &keep, rng)];
    out.push(bx(-18.0, -2.8, R[2] - 4.0, R[2] + 0.5, GROUND - 0.5, STEP_TOP));
    out.push(sculpted(cfg, &drawn_lamb(cfg)));
    // sign on its post in the street, posts with a chain round the live corner
    out.push(sign_post(cfg).translate(20.4, -20.6, GROUND));
    let posts = [[1.4, -21.0], [7.6, -21.0], [13.8, -21.0]];
    for [x, y] in posts {
        out.push(lathe(cfg, &[[0.0, -0.4], [1.5, -0.4], [1.5, 0.6], [0.9, 1.3], [0.9, 6.6], [0.0, 6.6]], x, y, GROUND, 24));
        out.push(ball(cfg, x, y, GROUND + 7.2, 1.3, [1.0; 3], 20));
    }
    for p in posts.windows(2) {
        out.push(iron_chain(cfg, v(p[0][0], p[0][1], GROUND + 6.0), v(p[1][0], p[1][1], GROUND + 6.0), 1.4, None));
    }
    out.push(lamp(cfg, -21.0, -20.8, 26.0));
    out.push(vent(cfg, -10.4, -21.6, 0.0));
    &union(&out) ^ &bx(-25.2, 25.2, -25.2, 25.2, 0.0, 99.0)
}

/// Post with a large warning sign, on the origin, 17 high.
fn sign_post(cfg: &Cfg) -> Manifold {
    let board = warning(cfg, 0.0, 9.0, 4.2, 0);
    union(&[board, bx(-0.9, 0.9, 0.0, 1.6, -0.4, 15.0), bx(-2.6, 2.6, 0.0, 1.2, 9.4, 11.0), lathe(cfg, &[[0.0, -0.4], [2.2, -0.4], [2.2, 0.7], [1.2, 1.7], [0.0, 1.7]], 0.0, 0.8, 0.0, 28)])
}

/// Storage jar with its foil, neck and terminal.
fn storage_jar(cfg: &Cfg, x: f64) -> Manifold {
    let r = JR;
    let prof = [[0.0, -0.4], [r + 0.3, -0.4], [r + 0.3, 5.6], [r, 5.9], [r, 12.6], [r - 0.7, 13.8], [r + 0.2, 14.7], [r + 0.2, 15.6], [1.3, 17.0], [1.3, 21.6], [0.0, 21.6]];
    lathe(cfg, &prof, x, JY, JZ, 40)
}

// ---------------------------------------------------------------- the sheep and the crows

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(field(cfg, ops, 0.11, 0.6))
}

/// Ellipsoid in the frame k.
fn part(k: &Local, c: [f64; 3], e: [f64; 3]) -> Ellipsoid {
    Ellipsoid(k.at(V3(c)), V3(e) * k.s, k.r)
}

/// The ewe, all four hooves on the seat of the stool, her face to the jars: the tongue reaches the glass where the bolt is.
fn ewe(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(STOOL[0], STOOL[1], F + SEAT_H), rot(0.0, 0.0, 180.0), 1.0);
    let (long, gap) = (1.35, cfg.pick(1.5, 2.1));
    let mut o = Vec::new();
    sheep::charged(cfg, &mut o, part(&k, [0.0, 0.6, 7.2], [3.0, 4.4, 2.9]), long, gap, 0.0);
    sheep::charged(cfg, &mut o, part(&k, [0.0, -2.7, 8.5], [2.0, 1.8, 2.1]), long, gap, 0.4);
    let ahead = k.dir(0.0, -1.0, 0.0);
    for s in [-1.0, 1.0] {
        for (hip, knee, hoof) in [([1.6, -2.0, 5.4], [1.5, -2.2, 2.9], [1.0, -0.95, 0.55]), ([1.6, 2.6, 5.4], [1.5, 2.7, 2.9], [1.0, 0.85, 0.55])] {
            o.extend(sheep::leg(cfg, [hip, knee, hoof].map(|q| k.p(q[0] * s, q[1], q[2])), 0.95, ahead));
        }
    }
    o.push(add(k.cone([0.0, -2.8, 8.6], [0.0, -4.2, 9.3], 1.7, 1.3), 0.3));
    let h = Local::new(k.p(0.0, -4.5, 9.5), k.r, 1.45);
    o.extend(sheep::head(cfg, &h, false));
    // out of the mouth, down and up again along the glass
    let t = cfg.r_haft(0.5);
    o.push(add(k.tube(&[[0.0, -6.2, 8.35], [0.0, -7.5, 8.0], [-0.2, -8.35, 7.9], [-0.3, -8.6, 8.6], [-0.3, -8.6, 9.3]], &[t, t, t, t, t]), 0.08));
    o
}

/// Leg of a lamb that touches nothing: from the hip over the knee to the hoof.
fn kick(cfg: &Cfg, k: &Local, hip: [f64; 3], knee: [f64; 3], hoof: [f64; 3]) -> Vec<Op> {
    let r = cfg.r_haft(0.45) / k.s;
    vec![add(k.vine(&[hip, knee, hoof], &[r + 0.15, r, r]), 0.12), add(k.sphere(hoof, r + 0.14), 0.05)]
}

/// Frame of a lamb whose back is against the ewe: its middle, where its back points, where its nose points.
fn stuck(c: V3, back: V3, nose: V3) -> Local {
    Local::new(c, M3([(-nose).cross(back), -nose, back]), 1.0)
}

/// The two lambs on the ewe. One hangs on her rump and looks out at the door, one lies along her side toward the window.
fn stuck_lambs() -> [Local; 2] {
    let [x, y] = STOOL;
    let z = F + SEAT_H;
    let (up, back) = (v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0));
    [
        stuck(v(x, y - 0.6 - 4.4 - 1.2, z + 7.6), back, up),
        stuck(v(x + 3.0 + 1.2, y - 0.6, z + 7.5), v(-1.0, 0.0, 0.0), -back),
    ]
}

/// A lamb whose wool stands on end, all four legs stretched away from its back.
fn lamb(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = Vec::new();
    sheep::charged(cfg, &mut o, part(k, [0.0, 0.0, 0.0], [1.35, 1.9, 1.3]), 0.85, cfg.pick(1.25, 1.75), 0.0);
    for s in [-1.0, 1.0] {
        o.extend(kick(cfg, k, [0.7 * s, -1.0, -0.8], [1.1 * s, -1.5, -2.0], [1.45 * s, -1.8, -3.1]));
        o.extend(kick(cfg, k, [0.7 * s, 1.0, -0.8], [1.1 * s, 1.6, -1.9], [1.5 * s, 2.1, -3.0]));
    }
    o.push(add(k.cone([0.0, -1.4, 0.2], [0.0, -2.4, 0.4], 0.9, 0.75), 0.2));
    o.push(add(k.cone([0.0, 1.6, 0.2], [0.0, 2.8, -0.3], 0.6, 0.5), 0.15));
    let h = Local::new(k.p(0.0, -2.7, 0.4), k.r * rot(50.0, 0.0, 0.0), 0.95);
    o.extend(sheep::head(cfg, &h, false));
    o
}

/// The third lamb: its hind feet are still on the doorstep, the rest is on its way to the ewe. Only the front half is charged.
fn drawn_lamb(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-9.4, -15.0, STEP_TOP), rot(0.0, 0.0, 180.0), 1.0);
    let mut o = Vec::new();
    sheep::fleece(&mut o, part(&k, [0.0, 0.1, 2.9], [1.35, 1.5, 1.35]), cfg.pick(0.6, 0.75), 0.0);
    sheep::charged(cfg, &mut o, part(&k, [0.0, -1.5, 3.8], [1.25, 1.4, 1.25]), 0.85, cfg.pick(1.25, 1.75), 0.3);
    let ahead = k.dir(0.0, -1.0, 0.0);
    for s in [-1.0, 1.0] {
        o.extend(sheep::leg(cfg, [[0.75, 0.3, 2.1], [0.85, 0.9, 1.3], [0.85, 0.5, 0.45]].map(|q| k.p(q[0] * s, q[1], q[2])), 0.6, ahead));
        o.extend(kick(cfg, &k, [0.7 * s, -2.0, 3.2], [0.9 * s, -3.2, 2.7], [0.95 * s, -4.5, 3.1]));
    }
    o.push(add(k.cone([0.0, 1.3, 3.0], [0.0, 2.2, 2.4], 0.6, 0.5), 0.15));
    o.push(add(k.cone([0.0, -2.2, 4.2], [0.0, -3.2, 4.8], 0.9, 0.75), 0.2));
    let h = Local::new(k.p(0.0, -3.5, 5.0), k.r, 0.95);
    o.extend(sheep::head(cfg, &h, false));
    o
}

/// The direction in which the lowest bolt strikes, and of the two crows that it has missed.
const STRUCK: f64 = -70.0;
const SPARED: [f64; 2] = [-101.0, -131.0];

/// Point on top of the lowest ring, in the frame of the mast.
fn perch(a: f64) -> V3 {
    let (s, c) = a.to_radians().sin_cos();
    let r = ring(0)[0];
    v(r * c, r * s, FIRST)
}

/// The crow below the bolt: every feather stands on end, eyes and beak are wide open. It looks outward.
fn charged_crow(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(perch(STRUCK), rot(0.0, 0.0, STRUCK + 90.0), 1.0);
    let mut o = Vec::new();
    let gap = cfg.pick(1.2, 1.7);
    sheep::charged(cfg, &mut o, part(&k, [0.0, 0.0, 2.3], [1.2, 1.2, 1.3]), 0.85, gap, 0.0);
    sheep::charged(cfg, &mut o, part(&k, [0.0, -0.5, 4.0], [0.8, 0.8, 0.8]), 0.6, cfg.pick(1.0, 1.5), 0.15);
    // feet, hidden under the feathers, and the tail
    o.push(add(k.cone([0.0, 0.0, 0.7], [0.0, 0.0, 2.0], 0.7, 0.8), 0.1));
    o.push(add(k.cone([0.0, 0.9, 1.9], [0.0, 2.7, 2.2], 0.6, cfg.r_feature(0.4)), 0.1));
    let b = cfg.r_feature(0.3);
    for (z, dz) in [(4.05, 0.35), (3.65, -0.45)] {
        o.push(add(k.cone([0.0, -1.0, z], [0.0, -2.5, z + dz], 0.45, b), 0.04));
    }
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere([0.55 * s, -1.15, 4.5], cfg.pick(0.42, 0.5)), 0.02));
        if !cfg.fdm {
            o.push(sub(k.sphere([0.62 * s, -1.6, 4.55], 0.14), 0.02));
        }
    }
    o
}

/// The other two, turned toward it.
fn spared_crows(cfg: &Cfg) -> [Manifold; 2] {
    SPARED.map(|a| {
        let p = perch(a);
        crow(cfg, p[0], p[1], p[2] + 0.9, a + 50.0)
    })
}

fn switch_room(cfg: &Cfg, inn: [f64; 4]) -> Vec<Manifold> {
    let z = F;
    // the jars on their stand, each with a copper foil, a cap and a ball under the bus bar; sparks inside
    let mut out = vec![bx(-18.0, 18.0, JY - 3.6, inn[3] + 0.4, z - 0.4, z + 2.6), bx(-18.0, 18.0, JY - 3.9, JY - 3.0, z + 1.6, z + 3.2)];
    let zj = JZ;
    let zb = zj + 21.6;
    for (k, x) in JARS.into_iter().enumerate() {
        out.push(storage_jar(cfg, x));
        out.push(ball(cfg, x, JY, zb - 1.6, 1.9, [1.0; 3], 24));
        // the captured bolt
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        let y = JY - JR + 0.1;
        out.push(chain(&[v(x + 0.9 * s, y, zj + 12.0), v(x - 0.8 * s, y - 0.1, zj + 10.2), v(x + 0.6 * s, y - 0.1, zj + 9.2), v(x - 0.5 * s, y, zj + 6.6)], &[cfg.pick(0.38, 0.55)], 12));
    }
    out.push(cyl_x(JY, zb, 1.2, inn[0] - 0.8, inn[1] + 0.8, cfg.seg(24)));
    // to the mast: an insulator below the ceiling
    out.push(lathe(cfg, &[[0.0, -0.6], [1.4, -0.6], [1.4, 1.0], [2.8, 2.4], [2.8, 3.0], [1.6, 3.4], [1.6, 4.4], [2.6, 5.4], [2.6, 9.0], [0.0, 9.0]], 0.0, JY, zb, 32));
    // switchboard on the left wall: three knife switches, a gauge
    let mut board = vec![plate(cfg, -7.4, 3.4, z + 8.0, z + 24.0)];
    for (k, u) in [-5.4, -2.0, 1.4].into_iter().enumerate() {
        let up = [38.0_f64, 38.0, -30.0][k].to_radians();
        let (a, b) = (z + 12.6, z + 18.0);
        board.extend([bx(u - 0.9, u + 0.9, -1.5, 0.0, a - 0.9, a + 0.9), bx(u - 0.9, u + 0.9, -1.5, 0.0, b - 0.8, b + 0.8)]);
        let tip = v(u, -1.0 - 5.4 * up.cos() * 0.7, a + 5.4 * up.sin());
        board.push(chain(&[v(u, -1.0, a), tip], &[cfg.pick(0.65, 0.75)], 12));
        board.push(ball(cfg, tip[0], tip[1], tip[2], 1.05, [1.0; 3], 16));
    }
    board.push(gauge(cfg, -2.0, -0.4, z + 21.8, 1.9, 40.0));
    out.push(inner(&union(&board), "left", inn));
    // the glass-footed stool of the keeper, the leaf of the door, a rack of spare rods
    out.push(stool(cfg, STOOL[0], STOOL[1], z, SEAT_H, SEAT_R));
    out.push(sculpted(cfg, &ewe(cfg)));
    out.extend(stuck_lambs().iter().map(|k| sculpted(cfg, &lamb(cfg, k))));
    out.push(inner(&leaf(cfg, 11.0, 29.0, Head::Cut).translate(8.4, 0.0, z - 0.2), "right", inn));
    for (k, x) in [4.0, 6.8, 9.6].into_iter().enumerate() {
        out.push(rod(v(x, inn[2] + 3.2, z - 0.2), v(x, inn[2] + 0.2, z + 5.6 + 0.8 * k as f64), 0.9, 16));
        out.push(ball(cfg, x, inn[2] + 0.4, z + 5.6 + 0.8 * k as f64, 1.4, [1.0; 3], 20));
    }
    out
}

/// Roof and mast: insulator, six rings on a shaft that tapers, the great ball with its points, three bolts that hold on to it.
fn mast(cfg: &Cfg) -> Manifold {
    let m = Mansard::new(R, W, 10.0, 9.6);
    let zt = m.top();
    let seg = 64;
    let top = FIRST + STEP * (RINGS - 1) as f64;
    let mut out = vec![lathe(cfg, &[[0.0, -2.0], [9.4, -2.0], [9.4, 0.8], [7.6, 2.6], [5.4, 2.6], [ring(0)[1], 4.0], [ring(RINGS - 1)[1], top], [1.9, top + 3.0], [1.9, top + 10.0], [0.0, top + 10.0]], 0.0, 0.0, 0.0, 64)];
    for k in 0..RINGS {
        let [r, q] = ring(k);
        let z = FIRST + STEP * k as f64;
        // the cup below the ring rises at 45 degrees
        out.push(lathe(cfg, &[[0.0, z - r + q - 0.4], [q - 0.2, z - r + q - 0.4], [r, z - 0.6], [r, z + 0.4], [q + 1.4, z + 0.9], [q - 0.2, z + 2.2], [0.0, z + 2.2]], 0.0, 0.0, 0.0, seg));
        out.push(torus(r, cfg.pick(1.0, 1.1), 16, cfg.seg(80)).translate(0.0, 0.0, z));
    }
    let zb = top + 13.4;
    out.push(ball(cfg, 0.0, 0.0, zb, 5.2, [1.0; 3], 64));
    out.push(torus(5.2, cfg.pick(0.5, 0.65), 12, cfg.seg(64)).translate(0.0, 0.0, zb));
    out.push(lathe(cfg, &[[0.0, 4.6], [2.0, 4.6], [1.2, 6.2], [cfg.pick(0.35, 0.55), 12.6], [0.0, 12.6]], 0.0, 0.0, zb, 32));
    out.extend([45.0, 165.0, 285.0].map(|a| chain(&[v(3.4, 0.0, zb + 3.0), v(6.6, 0.0, zb + 6.4)], &[0.9, cfg.pick(0.4, 0.55)], 16).rotate(0.0, 0.0, a)));
    // bolts: each starts in the ball and strikes a ring, with a side branch in the air
    for (k, (a, side)) in [(STRUCK, 1.0), (55.0, -1.0), (178.0, 1.0)].into_iter().enumerate() {
        let hit = 1 + k;
        let z = FIRST + STEP * hit as f64;
        let r = ring(hit)[0];
        let d = (zb - z) / 5.0;
        let p = [
            v(4.6, 0.0, zb - 1.0),
            v(10.6, 1.6 * side, zb - 0.9 * d),
            v(8.4, -1.4 * side, zb - 1.8 * d),
            v(14.0, 1.8 * side, zb - 3.0 * d),
            v(11.4, -0.8 * side, zb - 3.9 * d),
            v(r, 0.0, z),
        ];
        let q = cfg.pick(0.85, 1.0);
        let thin = cfg.pick(0.5, 0.65);
        let bolt = union(&[chain(&p, &[q + 0.3, q, q, q, q, q + 0.2], 12), chain(&[p[3], v(17.4, 4.6 * side, zb - 3.4 * d), v(16.6, 6.6 * side, zb - 4.3 * d)], &[q, 0.8 * q, thin], 12)]);
        out.push(bolt.rotate(0.0, 0.0, a));
    }
    out.push(sculpted(cfg, &charged_crow(cfg)));
    out.extend(spared_crows(cfg));
    let rod_up = union(&out).translate(C[0], C[1], zt);
    // copper stays from the insulator to the corners of the roof
    let mut more = vec![rod_up];
    for (x, y) in [(-11.0, -4.6), (11.0, -4.6), (-11.0, 12.6), (11.0, 12.6)] {
        more.push(lathe(cfg, &[[0.0, -1.0], [1.7, -1.0], [1.7, 0.6], [1.1, 1.2], [1.1, 3.0], [0.0, 3.0]], x, y, zt, 24));
        more.push(ball(cfg, x, y, zt + 3.4, 1.4, [1.0; 3], 20));
    }
    m.solid(cfg, &more)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::cog_house::SEAT;
    use crate::kits::village::bounds;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// The rings stand clear above each other, the bolts stay on the plate.
    #[test]
    fn rings_are_stacked() {
        for k in 1..RINGS {
            let [r, q] = ring(k);
            assert!(STEP - (r - q) - 0.4 > 0.9, "the cup of ring {k} reaches the one below");
        }
        let far = 17.4_f64.hypot(4.6) + 1.0;
        assert!([C[0] + far, -C[0] + far, C[1] + far, far - C[1]].iter().all(|d| *d < 25.2), "a bolt leaves the plate");
    }

    /// The row of jars stands free, and what leads to the mast ends below the roof.
    #[test]
    fn jars_have_room() {
        assert!(JARS.windows(2).all(|p| p[1] - p[0] > 2.0 * (JR + 0.3) + 0.6));
        assert!(JARS[4] + JR + 0.3 < R[1] - 2.4 && JY + JR + 0.3 < R[3] - 2.4);
        assert!(F + 2.6 + 21.6 + 3.4 < W - SEAT - 0.4);
    }

    fn cfgs() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { draft: true, fdm, ..Cfg::default() })
    }

    fn hit(a: &Manifold, b: &Manifold) -> f64 {
        (a ^ b).volume()
    }

    /// One body, without a sealed hollow (which would be a body with a negative volume).
    fn whole(m: &Manifold) -> bool {
        let parts = m.decompose();
        parts.iter().filter(|b| b.volume() > 0.01).count() == 1 && parts.iter().all(|b| b.volume() > -1e-3)
    }

    /// The ewe stands on the stool and reaches the jar with nothing but her tongue. The two lambs hold on to her alone.
    #[test]
    fn the_sheep_stick_together() {
        for cfg in &cfgs() {
            let fdm = cfg.fdm;
            let ewe = sculpted(cfg, &ewe(cfg));
            let b = bounds(&ewe);
            assert!(whole(&ewe), "{b:.2?}, fdm {fdm}");
            let seat = stool(cfg, STOOL[0], STOOL[1], F, SEAT_H, SEAT_R);
            let jars = union(&JARS.map(|x| storage_jar(cfg, x)));
            for s in [[-1.0, -1.0], [-1.0, 1.0], [1.0, -1.0], [1.0, 1.0]] {
                let (x, y) = (STOOL[0] + 1.5 * s[0], STOOL[1] + 1.5 * s[1]);
                let quarter = &seat ^ &bx(x - 1.5, x + 1.5, y - 1.5, y + 1.5, F, 20.0);
                assert!(hit(&ewe, &quarter) > 0.03, "hoof {s:?}: {:.3}, fdm {fdm}", hit(&ewe, &quarter));
            }
            let lick = bounds(&(&ewe ^ &jars));
            assert!(hit(&ewe, &jars) > 0.03 && hit(&ewe, &jars) < 1.5, "{:.3}, fdm {fdm}", hit(&ewe, &jars));
            assert!(lick[0] > JARS[1] - 1.0 && lick[3] < JARS[1] + 1.0 && lick[2] > JZ + 6.6, "{lick:.2?}, fdm {fdm}");
            // the handles of the switches end at x = -12.9
            assert!(b[0] > -12.5, "{b:.2?}, fdm {fdm}");
            let lambs = stuck_lambs().map(|k| sculpted(cfg, &lamb(cfg, &k)));
            for (i, m) in lambs.iter().enumerate() {
                let b = bounds(m);
                assert!(whole(m), "lamb {i} {b:.2?}, fdm {fdm}");
                assert!(hit(m, &ewe) > 0.3 && hit(m, &ewe) < 0.25 * m.volume(), "lamb {i}: {:.2} of {:.2}, fdm {fdm}", hit(m, &ewe), m.volume());
                assert!(hit(m, &seat) == 0.0 && hit(m, &jars) == 0.0, "lamb {i}, fdm {fdm}");
                assert!(b[1] > R[2] + 3.4 && b[2] > F + 2.0 && b[5] < W - SEAT - 2.0, "lamb {i} {b:.2?}, fdm {fdm}");
            }
            assert!(hit(&lambs[0], &lambs[1]) == 0.0, "fdm {fdm}");
            assert!(whole(&union(&[ewe, seat, jars, lambs[0].clone(), lambs[1].clone(), bx(-18.0, 18.0, -10.0, 18.0, F - 1.0, F + 0.1), bx(-18.0, 18.0, JY - 3.6, 18.0, F - 0.4, JZ)])), "fdm {fdm}");
        }
    }

    /// The third lamb stands on the step with its hind feet only and passes between the jambs of the door.
    #[test]
    fn the_third_lamb_is_pulled_in() {
        for cfg in &cfgs() {
            let fdm = cfg.fdm;
            let m = sculpted(cfg, &drawn_lamb(cfg));
            let b = bounds(&m);
            assert!(whole(&m), "{b:.2?}, fdm {fdm}");
            let step = bx(-18.0, -2.8, R[2] - 4.0, R[2] + 0.5, GROUND - 0.5, STEP_TOP);
            let floor = bx(R[0], R[1], R[2], R[3], 0.0, F);
            assert!(hit(&m, &step) > 0.05, "{:.3}, fdm {fdm}", hit(&m, &step));
            assert!(hit(&m, &floor) < hit(&m, &step) && b[2] > GROUND, "{b:.2?}, fdm {fdm}");
            assert!(b[0] > -16.0 && b[3] < -4.8 && b[1] > -19.0, "{b:.2?}, fdm {fdm}");
            for k in stuck_lambs() {
                assert!(hit(&m, &sculpted(cfg, &lamb(cfg, &k))) == 0.0, "fdm {fdm}");
            }
        }
    }

    /// The crows sit on the lowest ring, clear of each other, of the ring above and of the edge of the plate.
    #[test]
    fn the_crows_sit_on_the_ring() {
        for cfg in &cfgs() {
            let fdm = cfg.fdm;
            let [r, _] = ring(0);
            let rail = torus(r, cfg.pick(1.0, 1.1), 16, cfg.seg(80)).translate(0.0, 0.0, FIRST);
            let [a, b] = spared_crows(cfg);
            let crows = [sculpted(cfg, &charged_crow(cfg)), a, b];
            for (i, m) in crows.iter().enumerate() {
                let q = bounds(m);
                assert!(whole(m), "crow {i} {q:.2?}, fdm {fdm}");
                assert!(hit(m, &rail) > 0.03, "crow {i}: {:.3}, fdm {fdm}", hit(m, &rail));
                // the bolt ends in the ring above
                assert!(q[5] < FIRST + STEP - 1.5, "crow {i} {q:.2?}, fdm {fdm}");
                assert!(C[1] + q[1] > -25.0 && C[0] + q[3] < 25.0, "crow {i} {q:.2?}, fdm {fdm}");
            }
            assert!(hit(&crows[0], &crows[1]) == 0.0 && hit(&crows[1], &crows[2]) == 0.0, "fdm {fdm}");
        }
    }
}

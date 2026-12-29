//! Fallen City and Sewers (#211), batch 6: Undercity Black Market (#228), 3x2. A disused sewer hall in which thieves hold
//! their market. The open left side has the cross-section and the clip sockets of the sewer tiles; the channel is dammed
//! off, dry and bridged with planks. Pieces: `base` with two stalls, the fence's counter, a door of brickwork that stands
//! ajar in the back wall, two hammocks, lanterns and a ladder in the corner shaft; `street`, the paved corner of the street
//! above with the manhole, which lies on two walls and a pier and lifts off.
//!
//! Units mm, Z up, front = -Y. Wall parts are face-local: along x, y from the outer face inward.
use crate::geom::{linspace, v};
use crate::kits::infernal::bottle;
use crate::kits::ruin::{creeper, flags, gap, sector, tuft};
use crate::kits::ruin_props::{barrel, jar, skull, wooden_crate};
use crate::kits::sewer::{
    BED, HW, KERB, PIER, SEAT, WALK, WATER, bond, brick_wall, bricks, foot, joint, rat, relieving, rib, rungs, side, slime,
    sockets,
};
use crate::kits::steppe_camp::sack;
use crate::kits::underdark::filled;
use crate::kits::village::{G, T, arange, bx, cone, cyl, cyl_x, cyl_y, diff, hull, relief_slab, rod, sphere, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Half sides of the hall and height of its whole walls.
const C: f64 = 1.5 * G;
const H: f64 = G;
const ZW: f64 = 48.0;
/// Head of the dry channel.
const XH: f64 = -15.0;
/// Hidden door, face-local in the back wall: middle, half width and top.
const DU: f64 = -10.0;
const DW: f64 = 7.0;
const DZ: f64 = 40.0;
/// Corner of the ladder shaft, and the middle of its manhole.
const SX: f64 = 19.1;
const SY: f64 = 6.4;
const MAN: [f64; 2] = [29.85, 17.15];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(228);
    let base = base(cfg, &mut rng);
    filled(vec![("base", base), ("street", street(cfg, &mut rng))])
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let ends = [v(-C, 0.0, 180.0)];
    let feet = [
        foot(0.0, C, 2.0 * H, &[]),
        foot(90.0, H, 2.0 * C, &[[DU - DW - 2.0, DU + DW + 2.0]]),
        foot(270.0, H, 2.0 * C, &[]),
    ];
    let mut parts = vec![diff(&ground(cfg, rng), &feet)];
    parts.extend(walls(cfg, rng));
    parts.extend([
        stall(cfg, true).translate(-26.6, 17.6, WALK - 0.05),
        stall(cfg, false).rotate(0.0, 0.0, 180.0).translate(-26.0, -16.6, WALK - 0.05),
        counter(cfg).rotate(0.0, 0.0, 180.0).translate(11.6, -12.4, WALK - 0.05),
    ]);
    parts.extend(wares(cfg, rng));
    let m = union(&parts);
    // the scrape of the hidden door in the floor
    let scrape = sector(cfg, 12.6, 12.6 + cfg.pick(0.5, 0.7), 6.0, 54.0, WALK - 0.38, WALK + 0.04).translate(DU - DW, T, 0.0);
    diff(&m, &[sockets(cfg, &ends), side(&scrape, 90.0, H)])
}

/// Flagged floor with the dammed-off channel of the sewer.
fn ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let g = gap(cfg);
    let [_, bl] = bond(cfg);
    let chan = |w: f64, z0: f64| bx(-C - 1.0, XH + w - HW, -w, w, z0, z0 + 20.0);
    let lim = bx(-C, C, -H, H, 0.0, WALK);
    let pave = &flags(cfg, -C, C, -H, H, WALK - 1.4, WALK, rng, 6.6, 0.12, cfg.pick(0.25, 0.0), None) - &chan(HW + KERB, 0.0);
    let us = arange(-C + bl / 2.0, XH, bl);
    let mut kj: Vec<Manifold> =
        us.iter().map(|u| bx(u - g / 2.0, u + g / 2.0, -HW - KERB, HW + KERB, WALK - 0.4, 20.0)).collect();
    kj.push(bx(XH, XH + KERB, -g / 2.0, g / 2.0, WALK - 0.4, 20.0));
    let kerb = diff(&(&chan(HW + KERB - g, WALK - 1.4) ^ &lim), &kj);
    let m = &union(&[bx(-C, C, -H, H, 0.0, WALK - 0.4), pave, kerb]) - &chan(HW, BED);
    // brick joints on the sides of the channel
    let mut js: Vec<Manifold> = us.iter().map(|u| bx(u - g / 2.0, u + g / 2.0, -H, H, BED, WALK - 1.0)).collect();
    if !cfg.fdm {
        js.push(bx(-C, C, -H, H, 5.6 - g / 2.0, 5.6 + g / 2.0));
    }
    js.extend([-3.2, 3.2].map(|y| bx(XH - 1.0, XH + 1.0, y - g / 2.0, y + g / 2.0, BED, WALK - 1.0)));
    let m = diff(&m, &[&union(&js) ^ &chan(HW + 0.35, BED + 1.2)]);
    // dried mud behind the dam, water before it
    let xs: Vec<f64> = linspace(-C, XH + 1.0, if cfg.draft { 24 } else { 50 }).collect();
    let ys: Vec<f64> = linspace(-HW - 1.0, HW + 1.0, if cfg.draft { 14 } else { 28 }).collect();
    let mud = relief_slab(&xs, &ys, BED - 0.6, |x, y| {
        BED + 0.7 + 0.35 * (x * 0.9 + (y * 0.7).sin()).sin() * (y * 1.1).cos() + 0.05 * (y * y - 9.0).max(0.0)
    });
    let water = bx(-C, -34.6, -HW - 0.3, HW + 0.3, BED - 0.6, WATER);
    let mut out = vec![m, &union(&[mud, water]) ^ &chan(HW + 0.3, BED - 0.7)];
    // the dam: three boards behind two stakes, with mud thrown against it
    let e = cfg.pick(0.3, 0.45);
    for k in 0..3 {
        let z = BED - 0.3 + 2.1 * k as f64;
        out.push(bx(-35.4, -34.0 + 0.2 * (k % 2) as f64, -HW - 0.3, HW + 0.3, z, z + 2.1 - e));
    }
    out.push(bx(-35.1, -34.4, -HW - 0.3, HW + 0.3, BED - 0.3, BED + 5.6));
    out.extend([-3.0, 3.4].map(|y| cyl(-33.4, y, BED - 0.4, 0.8, 7.4, 12)));
    out.push(sphere(1.0, 20).scale(2.6, 5.6, 2.0).translate(-32.8, 0.0, BED));
    // planks across the channel, nailed to two battens
    for (k, x) in [-26.8, -24.0, -21.2].into_iter().enumerate() {
        let a = [1.6, -1.0, 2.0][k];
        let plank = bx(-1.25, 1.25, -HW - 4.0, HW + 4.4, -0.06, 1.0);
        out.push(plank.rotate(0.0, 0.0, a).translate(x, 0.0, WALK));
    }
    out.extend([-4.0, 4.0].map(|y| bx(-28.4, -19.6, y - 0.8, y + 0.8, WALK - 0.9, WALK + 0.1)));
    union(&out)
}

/// Rows of bricks that belong to the hidden door, face-local: toothed edges and a corbelled head.
fn door_zone(cfg: &Cfg, grow: f64) -> Manifold {
    let [c, _] = bond(cfg);
    let tooth = cfg.pick(1.6, 1.3);
    let (first, last) = ((WALK / c).round() as i64, (DZ / c).round() as i64);
    let rows = (first..last).map(|k| {
        let head = (k - (last - 3)).max(0) as f64;
        let w = DW + if k % 2 != 0 { tooth } else { 0.0 } - 2.4 * head + grow;
        let low = if k == first { 0.0 } else { grow };
        bx(DU - w, DU + w, -1.0, T + 1.0, k as f64 * c - low, (k + 1) as f64 * c + grow + 0.01)
    });
    union(&rows.collect::<Vec<_>>())
}

/// Back wall with the hidden door, right wall with the hammocks, broken front wall, pier of the shaft.
fn walls(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    // u = -x
    let back = brick_wall(cfg, 2.0 * C, Some(&[[-C, 60.0], [8.0, 60.0], [18.0, 46.0], [28.0, 43.0], [C, 37.0]]), rng, T, Some(ZW), 0.04);
    let back = relieving(cfg, &back, 25.4, 19.0, 35.0, 2.2);
    let back = relieving(cfg, &back, -28.0, 13.0, 40.0, 2.2);
    let leaf = &back ^ &door_zone(cfg, 0.0);
    let back = diff(&back, &[door_zone(cfg, cfg.pick(0.3, 0.4))]);
    // the leaf turns in on a pivot at its shaft side; planks hold the bricks on the hidden face
    let ledges = [13.0, 24.0, 31.5].map(|z| bx(DU - DW + 0.6, DU + DW - 0.6, -0.7, joint() + 0.3, z, z + 2.0));
    let sill = bx(DU - DW, DU + DW - 0.3, 0.3, T - 0.3, WALK - 0.6, WALK + 1.4);
    let pivot = cyl(DU - DW, T, WALK - 0.6, 1.0, DZ - WALK - 1.0, cfg.seg(20));
    let hinge = [-(DU - DW), -T];
    let leaf = union(&[vec![leaf, sill], ledges.to_vec()].concat())
        .translate(hinge[0], hinge[1], 0.0)
        .rotate(0.0, 0.0, 54.0)
        .translate(-hinge[0], -hinge[1], 0.0);
    let back = union(&[
        back,
        leaf,
        pivot,
        rib(cfg, 15.6, H, 26.0, 30.0, 4.4, Some(20.0)),
        lantern(cfg, 0.6, 30.0),
        lantern(cfg, 9.4, 33.0),
        slime(35.6, 34.0, 7.0, 1.6),
        slime(-22.6, 30.0, 6.0, 1.5),
        creeper(cfg, &[[8.0, 1.0], [6.6, 9.0], [8.8, 18.0], [7.0, 27.0], [8.4, 37.0]], rng, None, None, 1.7),
    ]);
    // u = y
    let right = brick_wall(cfg, 2.0 * H, Some(&[[-H, 26.0], [-23.0, 34.0], [-20.6, 60.0], [H, 60.0]]), rng, T, Some(ZW), 0.04);
    let right = relieving(cfg, &right, -5.0, 22.0, 38.0, 2.2);
    let right = union(&[
        right,
        hammock(cfg, -18.6, 4.6, 22.6, true),
        hammock(cfg, -18.6, 4.6, 36.0, false),
        rungs(cfg, MAN[1], WALK + 3.2, 44.0, 6.0),
        creeper(cfg, &[[14.0, 1.0], [15.6, 9.0], [13.6, 18.0], [15.0, 28.0]], rng, None, None, 1.7),
    ]);
    // u = x
    let front = brick_wall(
        cfg,
        2.0 * C,
        Some(&[[-C, 17.0], [-30.0, 14.0], [-14.0, 11.0], [8.0, 10.6], [20.0, 14.0], [30.0, 20.0], [C, 26.0]]),
        rng,
        T,
        Some(ZW),
        0.06,
    );
    let vine = creeper(cfg, &[[22.0, 1.0], [23.6, 7.0], [21.8, 12.0]], rng, None, None, 1.7);
    let pier = brick_wall(cfg, PIER, None, rng, PIER, Some(ZW), 0.0).translate(SX + PIER / 2.0, SY, 0.0);
    vec![side(&back, 90.0, H), side(&right, 0.0, C), side(&union(&[front, vine]), 270.0, H), pier]
}

/// Lantern on an iron bracket in the inner face of a wall (face-local); z: height of the arm.
fn lantern(cfg: &Cfg, u: f64, z: f64) -> Manifold {
    let (r, s) = (cfg.pick(0.5, 0.65), cfg.seg(16));
    let y = T + 3.4;
    let mut out = vec![
        rod(v(u, T - 0.6, z), v(u, y + 0.6, z), r, 12),
        rod(v(u, T - 0.6, z - 3.2), v(u, y - 0.6, z), r, 12),
        bx(u - 0.9, u + 0.9, T - 0.5, T + 0.5, z - 4.4, z + 1.0),
        sphere(r * 1.3, 12).translate(u, y + 0.6, z),
    ];
    out.push(lamp(cfg, s).translate(u, y, z));
    union(&out)
}

/// Lantern body that hangs from a rod through the origin, about 6 high.
fn lamp(cfg: &Cfg, s: usize) -> Manifold {
    let mut out = vec![
        cone(0.0, 0.0, -2.2, 1.9, 0.5, 2.3, s),
        cyl(0.0, 0.0, -5.0, 1.15, 3.0, s),
        cyl(0.0, 0.0, -5.8, 1.75, 1.0, s),
        cone(0.0, 0.0, -6.5, 1.0, 1.75, 0.75, s),
    ];
    let b = cfg.pick(0.35, 0.5);
    out.extend([45.0, 135.0, 225.0, 315.0].map(|a: f64| {
        let (x, y) = (1.3 * a.to_radians().cos(), 1.3 * a.to_radians().sin());
        cyl(x, y, -5.2, b, 3.4, 8)
    }));
    union(&out)
}

/// Hammock on two wall hooks (face-local on the inner face) that lies against the wall, with a sleeper or a blanket in it.
fn hammock(cfg: &Cfg, u0: f64, u1: f64, z: f64, sleeper: bool) -> Manifold {
    let (um, half, wide) = ((u0 + u1) / 2.0, (u1 - u0) / 2.0 - 3.2, 5.8);
    let t = cfg.pick(1.0, 1.3);
    // height of the cloth: it sags along its length and cups across
    let f = |u: f64, y: f64| {
        let (a, b) = ((u - um) / half, (y - T - wide / 2.0) / (wide / 2.0));
        z - 5.4 + 2.6 * a * a + 1.5 * b * b * (1.0 - 0.6 * a * a)
    };
    let grid = |e: f64| {
        let us: Vec<f64> = linspace(um - half - e, um + half + e, 34).collect();
        let ys: Vec<f64> = linspace(T - 0.3 - e, T + wide + e, 14).collect();
        (us, ys)
    };
    let ((us, ys), (vs, ws)) = (grid(0.0), grid(0.4));
    let cloth = &relief_slab(&us, &ys, z - 14.0, f) - &relief_slab(&vs, &ws, z - 15.0, |u, y| f(u, y) - t);
    let mut out = vec![cloth];
    let r = cfg.pick(0.42, 0.6);
    for (uh, q) in [(u0, -1.0), (u1, 1.0)] {
        let hook = v(uh, T + 1.6, z + 0.6);
        out.push(rod(v(uh, T - 0.8, z + 0.6), v(uh, T + 1.9, z + 0.6), cfg.pick(0.55, 0.7), 12));
        out.push(sphere(cfg.pick(0.8, 0.95), 12).translate(uh, T + 1.7, z + 0.6));
        for y in [T + 0.5, T + wide * 0.5, T + wide - 0.6] {
            let u = um + q * (half - 0.5);
            out.push(rod(v(u, y, f(u, y) - t / 2.0), hook, r, 10));
        }
    }
    let y = T + wide / 2.0;
    let ball = |u: f64, up: f64, a: [f64; 3]| sphere(1.0, 18).scale(a[0], a[1], a[2]).translate(u, y, f(u, y) + up);
    if sleeper {
        // blanket over legs, hip and shoulders; the head on a rolled coat, a hat over the face
        out.push(hull(&[ball(um + 5.4, 0.6, [1.2, 1.3, 1.4]), ball(um + 1.0, 0.6, [1.6, 1.9, 1.6])]));
        out.push(hull(&[ball(um + 1.0, 0.6, [1.6, 1.9, 1.6]), ball(um - 3.4, 0.8, [1.4, 2.3, 1.5])]));
        out.push(ball(um - 6.2, 1.3, [1.35, 1.3, 1.45]));
        let hat = union(&[cyl(0.0, 0.0, 0.0, 2.0, 0.7, 20), cyl(0.0, 0.0, 0.5, 1.2, 1.3, 20)]);
        out.push(hat.rotate(0.0, 16.0, 0.0).translate(um - 6.0, y, f(um - 6.0, y) + 2.3));
        // an arm hangs over the edge
        let p = v(um - 2.6, T + wide - 0.8, f(um - 2.6, T + wide - 0.8) + 0.8);
        let q = v(um - 2.2, T + wide + 0.5, p[2] - 3.0);
        out.extend([rod(p, q, 0.65, 12), sphere(0.75, 12).translate(p[0], p[1], p[2]), sphere(0.8, 12).translate(q[0], q[1], q[2])]);
    } else {
        out.push(hull(&[ball(um - 4.6, 0.5, [1.3, 2.0, 1.1]), ball(um - 1.6, 0.5, [1.3, 2.0, 1.1])]));
        out.push(ball(um + 4.4, 0.7, [1.7, 1.6, 1.3]));
    }
    union(&out)
}

/// Market stall, front = -Y, its middle on the origin: a boarded table under a sloping awning on four poles.
fn stall(cfg: &Cfg, potions: bool) -> Manifold {
    let g = cfg.pick(0.35, 0.5);
    let top = 10.2;
    let boards = diff(
        &bx(-6.0, 6.0, -3.0, -1.8, 0.0, 9.2),
        &[-3.6, -1.2, 1.2, 3.6].map(|x| bx(x - g / 2.0, x + g / 2.0, -4.0, -2.65, -1.0, 8.0)),
    );
    let table = diff(
        &bx(-6.5, 6.5, -3.6, 2.2, 9.0, top),
        &[-1.7, 0.2].map(|y| bx(-9.0, 9.0, y - g / 2.0, y + g / 2.0, top - 0.35, top + 1.0)),
    );
    let mut out = vec![boards, table, bx(-6.0, -4.8, -3.0, 1.8, 0.0, 9.2), bx(4.8, 6.0, -3.0, 1.8, 0.0, 9.2)];
    out.push(bx(-6.0, 6.0, -3.35, -2.7, 7.3, 8.7));
    // awning: rises to the back at 42 degrees
    let (y0, y1, w) = (-5.8, 4.2, 8.0);
    let t = cfg.pick(1.0, 1.3);
    let line = |y: f64| 20.4 + 0.9 * (y - y0);
    let wave = |x: f64, y: f64| line(y) + 0.35 * (x * 0.55 + 0.8).sin() * ((y - y0) / (y1 - y0) * std::f64::consts::PI).sin();
    let band = cfg.pick(2.0, 2.7);
    let stripe = move |x: f64| if ((x + 40.0) / band).floor() as i64 % 2 == 0 { 0.3 } else { 0.0 };
    let grid = |e: f64| {
        let xs: Vec<f64> = linspace(-w - e, w + e, 66).collect();
        let ys: Vec<f64> = linspace(y0 - e, y1 + e, 16).collect();
        (xs, ys)
    };
    let ((xs, ys), (us, vs)) = (grid(0.0), grid(0.4));
    out.push(&relief_slab(&xs, &ys, 12.0, |x, y| wave(x, y) + t + stripe(x)) - &relief_slab(&us, &vs, 11.0, wave));
    let low = line(y0);
    let valance = bx(-w, w, y0, y0 + t, low - 2.6, low + 0.8);
    let scallops = arange(-w, w + 0.1, 3.2).into_iter().map(|x| cyl_y(x, low - 2.7, 1.1, y0 - 1.0, y0 + t + 1.0, 20)).collect::<Vec<_>>();
    out.push(diff(&valance, &scallops));
    let r = cfg.pick(0.8, 0.95);
    for x in [-6.9, 6.9] {
        for y in [y0 + 1.5, y1 - 1.0] {
            out.push(cyl(x, y, 0.0, r, line(y) + 0.5, 14));
        }
        // rail that ties table and poles
        out.push(bx(x - 0.6, x + 0.6, y0 + 1.5, y1 - 1.0, 7.8, 9.3));
        out.push(bx(x.min(x.signum() * 5.8), x.max(x.signum() * 5.8), -2.4, -1.0, 7.8, 9.3));
    }
    let yb = y1 - 1.0;
    out.push(cyl_x(yb, 16.0, 0.7, -6.9, 6.9, 14));
    out.extend(if potions { potion_wares(cfg, top, yb) } else { weapon_wares(cfg, top, yb) });
    union(&out)
}

/// Bottles, a skull and a jar on the table; herbs and a lantern on the rod behind.
fn potion_wares(cfg: &Cfg, z: f64, yb: f64) -> Vec<Manifold> {
    let mut out = vec![
        bottle(cfg, -5.0, -1.8, z, 1.15, 3.6, 0.0),
        bottle(cfg, -2.4, -2.2, z, 0.9, 4.4, 1.0),
        bottle(cfg, -3.7, 0.6, z, 1.1, 3.4, 2.0),
        bottle(cfg, 0.2, -1.4, z, 1.2, 4.0, 0.0),
        skull(2.8, -1.6, z - 0.1, 1.0, 12.0),
        bottle(cfg, 5.2, -1.6, z, 0.9, 4.2, 1.0),
        bottle(cfg, 4.4, 0.9, z, 1.1, 3.2, 2.0),
        lamp(cfg, cfg.seg(16)).translate(0.4, yb, 16.0),
    ];
    for x in [-4.6, 4.4] {
        out.push(hull(&[sphere(0.6, 12).translate(x, yb, 15.8), sphere(1.2, 12).scale(1.0, 0.8, 1.0).translate(x, yb, 12.6)]));
        out.push(cyl(x, yb, 14.4, 0.95, cfg.pick(0.6, 0.9), 12));
    }
    out
}

/// Knives and a helmet on the table, a shield and two swords on the rod behind.
fn weapon_wares(cfg: &Cfg, z: f64, yb: f64) -> Vec<Manifold> {
    let s = cfg.seg(28);
    let (bw, bt) = (cfg.pick(0.5, 0.75), cfg.pick(0.35, 0.55));
    // blade up from the guard at the origin
    let blade = |l: f64, k: f64| {
        union(&[
            hull(&[bx(-bw * k, bw * k, -bt, bt, 0.0, l - 1.4), bx(-0.25, 0.25, -bt, bt, l - 0.3, l)]),
            bx(-1.4 * k, 1.4 * k, -0.5, 0.5, -0.4, 0.5),
            cyl(0.0, 0.0, -2.2, 0.5, 2.0, 12),
            sphere(0.75, 12).translate(0.0, 0.0, -2.4),
        ])
    };
    let mut out: Vec<Manifold> = [(-5.0, 6.0), (-2.6, -5.0), (-0.2, 3.0)]
        .map(|(x, a)| blade(3.6, 1.0).rotate(90.0, 0.0, a).translate(x, 0.6, z + 0.3))
        .to_vec();
    out.push(union(&[
        &sphere(1.7, s).scale(1.0, 1.1, 1.15).translate(3.8, -0.8, z + 0.5) ^ &bx(0.0, 9.0, -9.0, 9.0, z - 0.1, 30.0),
        cyl(3.8, -0.8, z - 0.1, 2.0, 0.9, s),
        bx(3.4, 4.2, -2.9, -2.1, z, z + 1.8),
    ]));
    let shield = union(&[cyl_y(0.0, 16.0, 2.9, yb - 1.2, yb, s), sphere(1.0, 14).translate(0.0, yb - 1.2, 16.0)]);
    out.push(shield);
    for x in [-4.6, 4.6] {
        out.push(blade(9.0, 1.2).rotate(180.0, 0.0, 0.0).translate(x, yb - 0.6, 16.2));
    }
    out
}

/// The fence's counter, front = -Y: panelled, with a return on one side; scales, coins, a candle and a strongbox.
fn counter(cfg: &Cfg) -> Manifold {
    let z = 11.4;
    let e = cfg.pick(0.35, 0.5);
    let mut body = bx(-7.4, 7.4, -1.9, 1.7, 0.0, z - 1.0);
    let panels = [-4.9, 0.0, 4.9].map(|x| bx(x - 1.8, x + 1.8, -3.0, -1.9 + e, 1.6, z - 2.6));
    body = diff(&body, &panels);
    let mut out = vec![
        body,
        bx(-7.4, -4.0, 1.0, 7.8, 0.0, z - 1.0),
        bx(-7.7, 7.7, -2.2, 1.8, 0.0, 0.9),
        bx(-8.0, 8.0, -2.6, 2.2, z - 1.1, z),
        bx(-8.0, -3.6, 1.0, 8.3, z - 1.1, z),
    ];
    let s = cfg.seg(20);
    out.extend([-4.9, 0.0, 4.9].map(|x| sphere(1.0, 14).scale(0.8, 0.5, 0.8).translate(x, -1.7, 5.4)));
    // scales
    let r = cfg.pick(0.42, 0.6);
    let x = 1.0;
    out.extend([
        cone(x, 0.0, z - 0.05, 1.3, 0.6, 0.9, s),
        rod(v(x, 0.0, z), v(x, 0.0, z + 5.0), r + 0.1, 12),
        rod(v(x - 2.4, 0.0, z + 4.2), v(x + 2.4, 0.0, z + 4.9), r, 12),
        sphere(0.7, 12).translate(x, 0.0, z + 5.0),
    ]);
    for (q, top, pan) in [(-2.4, 4.2, 0.9), (2.4, 4.9, 1.7)] {
        let p = v(x + q, 0.0, z + top);
        out.extend([-0.8, 0.8].map(|d| rod(p, v(x + q + d, 0.0, z + pan + 0.3), r, 10)));
        out.push(cone(x + q, 0.0, z + pan - 0.3, 0.7, 1.35, 0.8, s));
        // both pans rest on what lies under them
        out.push(cyl(x + q, 0.0, z - 0.05, 0.75, pan, s));
    }
    // coins in stacks, a cut stone, a candle in a dish
    for (cx, cy, n) in [(5.4, -1.0, 3), (6.6, 0.6, 2), (4.9, 1.0, 1)] {
        for k in 0..n {
            let h = cfg.pick(0.5, 0.8);
            out.push(cyl(cx + 0.12 * (k % 2) as f64, cy, z - 0.05 + h * k as f64, 0.85 - 0.08 * (k % 2) as f64, h + 0.02, 14));
        }
    }
    out.push(hull(&[cyl(-2.8, -1.0, z - 0.1, 0.4, 0.1, 6), cyl(-2.8, -1.0, z + 0.8, 1.0, 0.3, 6), cyl(-2.8, -1.0, z + 1.4, 0.6, 0.1, 6)]));
    out.extend([
        cyl(-6.0, -1.0, z - 0.05, 1.3, 0.7, s),
        cyl(-6.0, -1.0, z, 0.65, 2.6, 14),
        hull(&[sphere(0.5, 10).translate(-6.0, -1.0, z + 2.8), sphere(0.22, 8).translate(-6.0, -1.0, z + 3.9)]),
    ]);
    // strongbox on the return
    let (bx0, by) = (-5.8, 5.0);
    let b = cfg.pick(0.3, 0.45);
    out.push(bx(bx0 - 1.7, bx0 + 1.7, by - 2.4, by + 2.4, z - 0.05, z + 2.8));
    out.extend([-1.5, 1.5].map(|y| bx(bx0 - 1.7 - b, bx0 + 1.7 + b, by + y - 0.45, by + y + 0.45, z - 0.05, z + 2.8 + b)));
    out.push(bx(bx0 + 1.6, bx0 + 1.7 + b + 0.2, by - 0.6, by + 0.6, z + 1.2, z + 2.4));
    union(&out)
}

/// Goods on the floor, loose bricks, rats and weeds.
fn wares(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = vec![
        // behind the counter: a stool and what came in last night
        cyl(12.6, -17.6, SEAT, 1.7, 5.0, cfg.seg(20)),
        cyl(12.6, -17.6, SEAT + 4.6, 2.1, 1.0, cfg.seg(20)),
        wooden_crate(cfg, 4.4, -19.8, SEAT, 6.0, 4.6),
        wooden_crate(cfg, 4.8, -19.6, SEAT + 4.5, -14.0, 3.4),
        sack(cfg, 8.4, -20.8, SEAT, 160.0, 1.0),
        // by the stalls
        barrel(cfg, -15.2, -19.4, SEAT, 2.5, 6.2, false),
        barrel(cfg, -12.0, -15.4, SEAT, 2.3, 5.6, false),
        wooden_crate(cfg, -11.8, 19.4, SEAT, 10.0, 4.4),
        jar(cfg, -7.4, 20.4, SEAT, 1.6, 4.6, 0.0, rng),
        sack(cfg, -11.4, 14.6, SEAT, 40.0, 1.0),
        // under the hammocks
        wooden_crate(cfg, 32.6, -16.6, SEAT, 0.0, 4.6),
        sack(cfg, 32.4, -10.4, SEAT, 100.0, 1.0),
        bricks(cfg, &[[-4.0, -20.6], [27.0, -20.2], [24.6, 2.0], [-14.0, 10.6], [-0.6, 12.4]], rng, WALK),
        rat(cfg, 28.0, -4.0, WALK, 150.0, 1.0),
        rat(cfg, -6.0, -18.0, WALK, 20.0, 1.0),
        tuft(cfg, 33.6, -21.0, WALK, rng, 2.8, None),
        tuft(cfg, -1.4, 21.0, WALK, rng, 2.6, None),
    ];
    // boots by the crate
    for x in [29.0, 30.6] {
        out.push(union(&[
            cyl(x, 1.6, SEAT, 0.7, 2.6, 14),
            sphere(1.0, 14).scale(0.7, 1.2, 0.6).translate(x, 0.8, SEAT + 0.6),
        ]));
    }
    out
}

/// The corner of the street above: paving with the manhole, its lid pushed aside, on a lip that fits the shaft.
fn street(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zt = ZW - gap(cfg) / 2.0;
    let top = zt + 2.6;
    let s = cfg.seg(64);
    let [x, y] = MAN;
    let r = cfg.pick(4.4, 4.1);
    let slab = flags(cfg, SX, C, SY, H, zt, top, rng, 5.0, 0.12, 0.3, None);
    let lip = bx(SX + PIER + 0.42, C - T - 0.6, SY + PIER + 0.42, H - T - 0.6, zt - 2.2, zt + 0.4);
    let collar = cyl(x, y, top - 0.6, r + 1.3, 1.1, s);
    let mut parts = vec![diff(&union(&[slab, lip, collar]), &[cyl(x, y, zt - 5.0, r, 20.0, s)])];
    // the lid: an iron disc with a rim and studs
    let lr = r + 0.5;
    let mut lid = vec![
        cyl(0.0, 0.0, -0.1, lr, 1.2, s),
        diff(&cyl(0.0, 0.0, 1.0, lr, 0.5, s), &[cyl(0.0, 0.0, 0.0, lr - cfg.pick(0.7, 1.0), 5.0, s)]),
    ];
    let p = cfg.pick(0.5, 0.65);
    lid.extend((0..6).map(|k| f64::from(k) * std::f64::consts::PI / 3.0).map(|a| cyl(2.4 * a.cos(), 2.4 * a.sin(), 1.0, p, 0.45, 12)));
    lid.push(cyl(0.0, 0.0, 1.0, p * 1.4, 0.45, 12));
    parts.push(union(&lid).translate(SX + 5.4, SY + 5.4, top));
    // what hides the hole from the street
    parts.extend([
        wooden_crate(cfg, SX + 3.4, H - 3.4, top, 8.0, 4.6),
        barrel(cfg, C - 3.0, SY + 3.2, top, 2.3, 5.8, false),
        sack(cfg, C - 3.4, H - 2.6, top, 170.0, 0.85),
        tuft(cfg, SX + 9.6, H - 1.8, top, rng, 2.6, None),
        tuft(cfg, SX + 1.6, SY + 12.6, top, rng, 2.4, None),
    ]);
    &union(&parts) ^ &bx(SX, C, SY, H, 0.0, 90.0)
}

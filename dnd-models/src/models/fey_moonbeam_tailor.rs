//! Moonbeam Tailor (#1594), 2x2: a tailor who sews with moonlight and spider thread. The shop is a cocoon, wound with silk and tied to
//! stakes; a silk awning hangs before the door on two needles. Spiders work on its walls. Inside are a mirror, a dress form, the
//! cutting table and spools. Moonlight falls through the crescent in the lift-off tip. Pieces: shop, tip.
use crate::geom::{linspace, v, UP, V3};
use crate::kits::cavern::{paving, path};
use crate::kits::eth::smooth;
use crate::kits::fey::{door_leaf, meadow, Round, GROUND};
use crate::kits::fey_trade::{cushion, dress_form, mirror, on_surface, silk_spider, spool};
use crate::kits::underdark::{ball, cabinet, crescent, filled, lathe, polar, rock};
use crate::kits::village::{bx, chain, cone, cyl, diff, hull, relief_slab, revolve, section, union, T};
use crate::kits::village_dome::seat_plug;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Axis of the cocoon: it stands behind the middle, for the awning in front.
const CY: f64 = 4.4;
/// Floor and top of the wall, on which the tip lies.
const FZ: f64 = 3.2;
const ZT: f64 = 37.0;
/// Clear width and height of the door.
const DOOR: [f64; 2] = [12.0, 30.5];
/// Half the width of a plate.
const LIM: f64 = 25.2;
/// Depth of the seat of the tip, and radius of the wall there.
const SEAT: f64 = 3.0;
const MOUTH: f64 = 16.6;
/// Awning: half its width, y of its front edge, height there and at the wall.
const AWNING: [f64; 4] = [10.2, -23.6, 30.2, 36.0];
/// Middle of the crescent window above the seat, its radius.
const MOON: [f64; 2] = [8.6, 4.4];
/// The hollow of the tip closes at 45 degrees at this height above the seat.
const HOLLOW: f64 = 16.0;

fn cocoon() -> Round {
    Round { x: 0.0, y: CY, prof: vec![[FZ - 0.4, 15.0], [7.0, 16.4], [14.0, 17.6], [22.0, 18.0], [29.0, 17.6], [34.0, 16.9], [ZT, MOUTH]] }
}

/// The tip, from the seat up.
fn crown() -> Round {
    let p = [[0.0, MOUTH], [3.0, 16.4], [7.0, 15.2], [12.0, 12.6], [17.0, 8.8], [21.0, 5.6], [25.0, 3.4], [30.0, 2.2]];
    Round { x: 0.0, y: CY, prof: p.map(|[z, r]| [ZT + z, r]).to_vec() }
}

/// Threads of silk of radius r wound round a wall from z0 to z1, `n` each way, `turns` times round.
fn silk(cfg: &Cfg, wall: &Round, [z0, z1]: [f64; 2], n: usize, turns: f64, r: f64) -> Vec<Manifold> {
    let steps = if cfg.draft { 40 } else { 96 };
    let mut out = Vec::new();
    for way in [-1.0, 1.0] {
        for k in 0..n {
            let a0 = 360.0 * (k as f64 + if way > 0.0 { 0.5 } else { 0.0 }) / n as f64;
            let line: Vec<V3> = linspace(0.0, 1.0, steps + 1)
                .map(|t| {
                    let (p, n) = wall.on(a0 + way * 360.0 * turns * t, z0 + (z1 - z0) * t);
                    // the thread lies a third of its thickness deep
                    p + n * (0.3 * r)
                })
                .collect();
            out.push(chain(&line, &[r], cfg.seg(10)));
        }
    }
    out
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1594);
    let wall = cocoon();
    let inner: Vec<[f64; 2]> = wall.prof.iter().map(|q| [q[0], q[1] - T]).collect();
    let room = {
        let mut p = vec![[0.0, FZ], [inner[0][1], FZ]];
        p.extend_from_slice(&inner[1..]);
        p.extend([[MOUTH - T, ZT + 1.0], [0.0, ZT + 1.0]]);
        revolve(&section(&p), cfg.seg(96)).translate(0.0, CY, 0.0)
    };
    // a plain bore for the plug
    let bore = cyl(0.0, CY, ZT - SEAT - 0.4, MOUTH - T, 9.0, cfg.seg(96));
    let mut shell = vec![wall.solid(cfg, 0.0, FZ - 0.4, ZT), cone(0.0, CY, GROUND - 0.3, 18.6, 15.8, 3.0, cfg.seg(64)), wall.door_frame(cfg, DOOR, FZ, ZT - 0.6)];
    shell.extend(silk(cfg, &wall, [FZ, ZT - 0.9], 7, 0.9, cfg.pick(0.65, 0.8)));
    shell.push(wall.bead(cfg, ZT - 0.9, 0.8));
    let mut panes = vec![wall.door_cut(cfg, DOOR, FZ), room, bore, paving(cfg, 0.0, CY, 11.0, FZ, &mut rng)];
    let mut bars = Vec::new();
    for [ang, z, r] in [[-66.0, 22.0, 3.2], [60.0, 25.0, 2.6], [116.0, 26.0, 2.6], [-152.0, 24.0, 2.6]] {
        let [frame, pane, bar] = wall.window(cfg, ang, z, r);
        shell.push(frame);
        panes.push(pane);
        bars.push(bar);
    }
    // the cut of the door widens outward: the awning before it is added afterward
    let hood = diff(&awning(cfg), &panes[1..3]);
    let shell = &diff(&union(&shell), &panes) + &hood;
    let fit = &union(&furniture(cfg)) ^ &wall.solid(cfg, -0.9, FZ - 0.3, ZT - SEAT - 0.8);
    let mut keep = vec![[0.0, CY, 19.6], [0.0, -20.6, 5.0], [-17.8, -19.0, 4.6], [17.6, -18.6, 3.6], [22.0, -10.6, 2.8]];
    keep.extend(stakes().iter().map(|&[x, y, _]| [x, y, 1.8]));
    let ground = meadow(cfg, 2.0, 2.0, &mut rng, &keep, &[], 5);
    let shop = union(&[vec![shell, fit, ground], bars, spiders(cfg, &wall), yard(cfg, &wall, &mut rng)].concat());
    let shop = &shop ^ &bx(-LIM, LIM, -LIM, LIM, 0.0, 70.0);
    // nothing comes over the seat but the edge of the awning, which stays in front of the wall
    let shop = diff(&shop, &[cyl(0.0, CY, ZT, MOUTH + 3.0, 20.0, cfg.seg(96))]);
    filled(vec![("shop", shop), ("tip", tip(cfg))])
}

/// Height of the awning: it falls from the wall to its front edge and sags between its three folds.
fn cloth(x: f64, y: f64) -> f64 {
    let [w, y0, z0, z1] = AWNING;
    let t = (y - y0) / (CY - MOUTH - y0);
    let fold = (PI * x / w).cos().abs();
    z0 + (z1 - z0) * t - 1.3 * (1.0 - fold) * (1.0 - 0.6 * t.clamp(0.0, 1.0))
}

/// Awning of silk with a scalloped hem, tied with thread to two giant needles.
fn awning(cfg: &Cfg) -> Manifold {
    let [w, y0, z0, _] = AWNING;
    let t = cfg.pick(1.2, 1.5);
    let step = cfg.vox(0.35);
    let axis = |a: f64, b: f64| linspace(a, b, ((b - a) / step).ceil() as usize + 1).collect::<Vec<f64>>();
    let (xs, ys) = (axis(-w, w), axis(y0, CY - 13.0));
    let sheet = &relief_slab(&xs, &ys, 10.0, cloth) - &relief_slab(&axis(-w - 1.0, w + 1.0), &axis(y0 - 1.0, CY - 12.0), 9.0, |x, y| cloth(x, y) - t);
    let mut m = vec![sheet];
    for s in [-1.0, 1.0] {
        // a needle: its point in the ground, a thread through its eye
        let (x, y) = (s * (w - 0.9), y0 + 1.5);
        let r = cfg.pick(0.9, 1.0);
        let eye = diff(&hull(&[cyl(x, y, 32.0, r, 0.1, 16), ball(cfg, x, y, 35.0, 1.5, [0.7, 1.0, 1.6], 20), cyl(x, y, 38.4, 0.7, 0.1, 16)]), &[bx(x - 5.0, x + 5.0, y - cfg.pick(0.5, 0.45), y + cfg.pick(0.5, 0.45), 33.8, 36.6)]);
        m.push(chain(&[v(x, y, GROUND - 0.3), v(x, y, 10.0), v(x, y, 32.4)], &[0.8, r, r], cfg.seg(16)));
        m.push(eye);
        let q = cfg.pick(0.5, 0.6);
        m.push(chain(&smooth(&[v(x, y, z0 + 0.4), v(x - 0.9 * s, y + 0.6, 32.0), v(x, y, 33.9)], 4), &[q], 10));
        m.push(ball(cfg, x, y, GROUND, 1.8, [1.0, 1.0, 0.5], 16));
    }
    union(&m)
}

/// Stakes of the anchoring threads: x, y and the angle at which their thread leaves the cocoon.
fn stakes() -> [[f64; 3]; 5] {
    [[-22.6, 22.4, -135.0], [22.6, 22.4, 135.0], [23.2, 2.0, 84.0], [-23.2, 0.6, -92.0], [0.0, 23.9, 180.0]]
}

/// Spiders on the wall, one with the thread it draws.
fn spiders(cfg: &Cfg, wall: &Round) -> Vec<Manifold> {
    let mut out = Vec::new();
    for ([ang, z], s, tilt) in [([-34.0, 27.0], 0.95, 0.4), ([36.0, 13.6], 0.85, -0.5), ([100.0, 14.0], 1.1, 0.3), ([-112.0, 23.0], 1.15, -0.4), ([160.0, 23.0], 1.3, 0.5)] {
        let (p, n) = wall.on(ang, z);
        let a = f64::to_radians(ang);
        let side = v(a.cos(), a.sin(), 0.0);
        out.push(rock(cfg, &silk_spider(cfg, &on_surface(p + n * 0.1, n, UP + side * tilt, s)), 0.13));
    }
    out
}

/// Anchoring threads, the wares before the door, spools for seats, stepping stones.
fn yard(cfg: &Cfg, wall: &Round, rng: &mut Rng) -> Vec<Manifold> {
    let r = cfg.pick(0.6, 0.75);
    let mut m: Vec<Manifold> = Vec::new();
    for [x, y, ang] in stakes() {
        let foot = v(x, y, GROUND + 1.6);
        for z in [21.0, 26.0] {
            let (p, n) = wall.on(ang, z);
            m.push(chain(&[p - n * 0.6, foot], &[r], cfg.seg(10)));
            m.push(ball(cfg, p[0], p[1], p[2], 1.3, [1.0; 3], 14));
        }
        m.push(cone(x, y, GROUND - 0.3, 1.1, 0.8, 3.0, cfg.seg(16)));
        m.push(ball(cfg, x, y, GROUND + 2.7, 1.0, [1.0, 1.0, 0.8], 14));
    }
    m.push(dress_form(cfg, -18.0, -19.0, GROUND, 18.0, true));
    m.push(dress_form(cfg, 17.8, -18.8, GROUND, 17.0, false));
    m.push(spool(cfg, 21.8, -11.0, GROUND, 2.1, 5.2, false));
    m.push(spool(cfg, 22.4, -23.0 + 2.0, GROUND - 0.1, 1.5, 3.8, false));
    m.push(path(&[[0.2, -17.8], [-0.8, -22.4]], rng, GROUND, [1.9, 2.2]));
    m
}

/// Everything in the room; it stands against the wall and never comes through it.
fn furniture(cfg: &Cfg) -> Vec<Manifold> {
    let at = |r: f64, ang: f64| polar(0.0, CY, r, ang);
    let [mx, my] = at(10.6, 150.0);
    let [tx, ty] = at(9.4, 62.0);
    let [fx, fy] = at(9.6, -140.0);
    let mut m = vec![
        // the mirror looks to the middle of the room
        mirror(cfg).rotate(0.0, 0.0, 150.0 - 180.0).translate(mx, my, FZ),
        dress_form(cfg, fx, fy, FZ, 17.0, true),
        cabinet(cfg, 0.0, CY, -84.0, 15.2, FZ, 8.6, 14.0, 4.6, 2, 2),
    ];
    // cutting table on a spool, with cloth over its edge, shears of thorn, a pin cushion
    m.push(spool(cfg, tx, ty, FZ, 2.7, 7.4, false));
    m.push(cyl(tx, ty, FZ + 7.2, 4.4, 1.2, cfg.seg(48)));
    m.push(cone(tx, ty, FZ + 5.8, 2.6, 4.2, 1.6, cfg.seg(48)));
    let z = FZ + 8.4;
    m.push(cushion(cfg, tx + 1.4, ty + 2.0, z, 1.3));
    m.push(spool(cfg, tx - 2.4, ty + 1.0, z, 0.9, 2.4, false));
    let t = cfg.pick(0.5, 0.65);
    m.push(hull(&[bx(tx - 2.4, tx + 1.4, ty - 2.4, ty - 1.0, z - 0.1, z + t), bx(tx - 2.0, tx + 1.0, ty - 4.0, ty - 3.4, z - 0.1, z + t)]));
    m.push(hull(&[bx(tx - 2.0, tx + 1.0, ty - 4.9, ty - 3.6, z - 0.4, z + t), bx(tx - 1.8, tx + 0.8, ty - 4.9, ty - 4.0, z - 3.6, z - 3.5), bx(tx - 1.4, tx + 0.4, ty - 4.1, ty - 3.8, z - 4.4, z - 4.3)]));
    // more spools beside the bed of cloth
    let [sx, sy] = at(10.4, 104.0);
    m.push(spool(cfg, sx, sy, FZ, 1.7, 4.4, false));
    m.push(spool(cfg, sx, sy, FZ + 4.3, 1.3, 3.2, false));
    // the door stands open into the room, on the left of someone who enters, a crescent cut through it
    let moon = crescent(cfg, 2.0, -1.0, 4.0, 30.0).translate(0.0, 0.0, 22.6);
    m.push(door_leaf(cfg, DOOR, &[moon]).translate(5.3, 0.0, 0.0).rotate(0.0, 0.0, 84.0).translate(-6.4, CY - 14.2, FZ - 0.2));
    m
}

/// The tip of the cocoon with the crescent window, twisted to a thread that carries a small moon.
fn tip(cfg: &Cfg) -> Manifold {
    let wall = crown();
    let [plug, bore] = seat_plug(cfg, 0.0, CY, ZT + 0.01, MOUTH - T, SEAT);
    let mut m = vec![plug, wall.solid(cfg, 0.0, ZT + 0.01, ZT + 30.0)];
    // no thread hangs below the seat
    let threads = union(&silk(cfg, &wall, [ZT + 1.2, ZT + 28.0], 7, 0.8, cfg.pick(0.65, 0.8)));
    m.push(threads);
    let z = ZT + 30.0;
    m.push(chain(&smooth(&[v(0.0, CY, z - 2.0), v(0.4, CY, z + 1.6), v(-0.3, CY, z + 4.0)], 4), &[2.0, 1.4], cfg.seg(20)));
    m.push(crescent(cfg, 3.6, -0.9, 0.9, 90.0).translate(-0.3, CY, z + 7.0));
    // rim of the window
    let [zm, r] = MOON;
    let window = |g: f64, y0: f64, y1: f64| crescent(cfg, r + g, y0, y1, 35.0).translate(0.0, CY, ZT + zm);
    m.push(&window(1.1, -24.0, -2.0) ^ &(&wall.solid(cfg, 0.8, ZT + 2.0, ZT + 20.0) - &wall.solid(cfg, -1.5, ZT + 1.0, ZT + 21.0)));
    // two spiders spin on
    for (ang, dz, s) in [(-52.0, 5.6, 1.0), (118.0, 9.0, 1.15)] {
        let (p, n) = wall.on(ang, ZT + dz);
        m.push(rock(cfg, &silk_spider(cfg, &on_surface(p + n * 0.1, n, UP, s)), 0.13));
    }
    let r0 = MOUTH - T - 2.0;
    let hollow = lathe(cfg, &[[0.0, ZT - SEAT - 0.1], [r0 - 0.4, ZT - SEAT - 0.1], [r0 - 0.4, ZT + HOLLOW - r0], [0.0, ZT + HOLLOW - 0.4]], 0.0, CY, 0.0, 96);
    diff(&union(&m), &[bore, hollow, window(0.0, -24.0, 0.0)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(build);
    }

    /// The door fits under the seat, a figure passes under the awning, the shell of the tip keeps its thickness, and the crescent
    /// opens into the hollow.
    #[test]
    fn the_shop_fits() {
        assert!(DOOR[1] >= 30.0 && FZ + DOOR[1] <= ZT - SEAT - 0.2);
        for x in linspace(-6.0, 6.0, 25) {
            assert!(cloth(x, AWNING[1]) - 1.5 - GROUND >= 25.0, "{x}");
        }
        assert!(CY + 18.0 + 0.9 < LIM && AWNING[1] > -LIM && AWNING[3] < ZT);
        let wall = crown();
        for z in linspace(0.0, HOLLOW, 40) {
            let hollow = (MOUTH - T - 2.4).min(HOLLOW - z);
            assert!(wall.r(ZT + z) - hollow >= T - 1e-9, "{z}");
        }
        assert!(HOLLOW - MOON[0] - MOON[1] > 1.0);
    }
}

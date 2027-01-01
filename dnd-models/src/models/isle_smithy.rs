//! Fortress Smithy (#1558), 2x2. Pieces: smithy, roof.
//!
//! Anchors, chain and bolt heads for the fortress. The forge with its hood and bellows stands at the back; the flue goes on in the
//! slate roof, which lifts off with the chimney. The smith is an octopus: it holds the anchor with one arm and strikes with three.
//! One fluke is done, the other end still glows. The chain that is ready hangs along the right wall.
use crate::geom::{linspace, v, V3};
use crate::kits::capital::xz_prism;
use crate::kits::coast::gull;
use crate::kits::isle::*;
use crate::kits::isle_life::{bolt_rack, bucket, flagstones, trestle};
use crate::kits::isle_yard::*;
use crate::kits::mountain::{barrel, foot_bellows, slate_roof};
use crate::kits::river::sculpted;
use crate::kits::underdark::{ball, filled, frustum};
use crate::kits::village::{at, bevel_plate, bx, chain, cyl, diff, hull, rod, sphere, torus, union};
use crate::kits::village_props::anvil;
use crate::rng::Rng;
use crate::sdf::{add, sub, Op};
use crate::{Built, Cfg, Manifold, Result};

const R: f64 = crate::kits::village::G - EDGE;
/// Half the size of the walls, their thickness (that of the roof's lip), and the height at which the roof lies.
const HX: f64 = 23.0;
const HY: f64 = 22.6;
const T: f64 = 2.4;
const HW: f64 = 36.0;
const HOUSE: [f64; 4] = [-HX, HX, -HY, HY];
/// Inner faces.
const IX: f64 = HX - T;
const IY: f64 = HY - T;
const ROOM: [f64; 4] = [-IX, IX, -IY, IY];
/// Middle of the door, its clear width and height.
const DOOR: [f64; 3] = [-6.0, 15.0, 31.0];
/// Barred window in the left wall and in the back wall: width, height, sill.
const WINDOW: [f64; 3] = [7.0, 9.0, 20.0];
/// Forge: x0, x1 and front of the hood; front and height of the hearth; foot of the hood.
const FORGE: [f64; 3] = [-18.0, -5.0, 9.6];
const HEARTH: [f64; 2] = [5.4, 11.5];
const HOOD: f64 = 25.0;
/// Flue in the roof: x0, x1, y0, y1. Like the lip of the roof it reaches 3 mm down into the walls, where the hood ends.
const FLUE: [f64; 4] = [-16.0, -7.6, 11.4, 19.9];
const HOOD_TOP: f64 = HW - 3.1;
/// The anchor on the anvil: its crown and the height of its middle.
const ANCHOR: V3 = v(3.4, -3.4, YARD + 11.0);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1558);
    filled(vec![("smithy", smithy(cfg, &mut rng)), ("roof", roof(cfg))])
}

fn outside(m: &Manifold, face: usize, u: f64) -> Manifold {
    on_wall(m, HOUSE, false, face, u)
}

fn smithy(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let walls = &(&bx(-HX, HX, -HY, HY, 0.0, HW) - &bx(-IX, IX, -IY, IY, YARD, HW + 1.0)) - &ashlar_box(cfg, HOUSE, false, 8, rng);
    let [dx, dw, dh] = DOOR;
    let [w, h, sill] = WINDOW;
    let [frame, hole, bars] = barred_window(cfg, w, h, T, sill);
    // the left wall, before the forge, and the back wall beside it
    let windows = [(3, 7.0), (2, -9.0)];
    let mut shell = vec![walls, bevel_plate(-R, R, -R, R, YARD, 0.6), outside(&door_frame(dw, dh).translate(0.0, 0.0, YARD), 0, dx)];
    shell.extend(windows.map(|(f, u)| outside(&frame, f, u)));
    let mut cuts = vec![
        xz_prism(&opening(dw, dh), -HY - 6.0, -IY + 1.0).translate(dx, 0.0, YARD),
        flagstones(cfg, ROOM, YARD, rng, &[]),
        flagstones(cfg, [-R, R, -R, -HY], YARD, rng, &[]),
    ];
    cuts.extend(windows.map(|(f, u)| outside(&hole, f, u)));
    let mut out = vec![diff(&union(&shell), &cuts)];
    out.extend(windows.map(|(f, u)| outside(&bars, f, u)));
    out.extend(forge(cfg, rng));
    out.extend(work(cfg));
    out.extend(chains(cfg));
    out.extend(trade(cfg));
    out.push(sculpted(cfg, &smith(cfg)));
    &union(&out) ^ &bx(-R, R, -R, R, 0.0, 60.0)
}

/// Hearth, hood on two cheeks, fire, and the bellows on their bench.
fn forge(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let [x0, x1, y0] = FORGE;
    let [front, z] = HEARTH;
    let back = IY + 0.3;
    let mid = 0.5 * (x0 + x1);
    let flue = FLUE;
    // the hood draws in toward the flue, whose stones go on in the roof
    let hood = frustum(&[x0, x1, y0, back], HOOD - 0.01, &[flue[0], flue[1], flue[2], back], HOOD_TOP);
    let mass = union(&[
        bx(x0, x1, y0, back, YARD - 0.2, HOOD),
        hood,
        // slab of the hearth, its edge rising at 45 degrees
        bx(x0, x1, front, back, YARD - 0.2, z - 2.0),
        frustum(&[x0, x1, front, back], z - 2.01, &[x0 - 0.8, x1 + 0.8, front - 0.8, back], z - 1.2),
        bx(x0 - 0.8, x1 + 0.8, front - 0.8, back, z - 1.21, z),
        // band round the foot of the hood
        frustum(&[x0, x1, y0, back], HOOD - 2.4, &[x0 - 0.8, x1 + 0.8, y0 - 0.8, back], HOOD - 1.6),
        bx(x0 - 0.8, x1 + 0.8, y0 - 0.8, back, HOOD - 1.61, HOOD - 0.4),
    ]);
    // joints of the stones
    let (g, dep) = (cfg.pick(0.35, 0.6), cfg.pick(0.35, 0.4));
    let mut cuts = vec![xz_prism(&opening(9.4, 10.0), front - 2.0, back - 2.6).translate(mid, 0.0, z)];
    for (i, h) in [YARD + 3.2, YARD + 6.4].into_iter().enumerate() {
        cuts.push(bx(x0 - 1.0, x1 + 1.0, front - 1.0, front + dep, h - 0.5 * g, h + 0.5 * g));
        if !cfg.fdm {
            cuts.extend((0..4).map(|k| x0 + 1.4 + 3.2 * f64::from(k) + 1.6 * i as f64).map(|x| bx(x, x + g, front - 1.0, front + dep, h - 3.2, h)));
        }
    }
    let mut out = vec![diff(&mass, &cuts)];
    // coals, tongues of fire, and a bar in them
    let bed = [mid, 13.4];
    for i in 0..cfg.choose(26, 12) {
        let (s, c) = (2.39996 * i as f64).sin_cos();
        let q = 3.6 * ((i as f64 + 0.5) / cfg.choose(26, 12) as f64).sqrt();
        out.push(ball(cfg, bed[0] + 1.1 * q * c, bed[1] + 0.95 * q * s, z + 0.5 - 0.08 * q, rng.uniform(0.75, 1.05), [1.0; 3], 10));
    }
    let tip = cfg.pick(0.4, 0.55);
    for (x, y, h) in [(-2.0, 0.6, 4.4), (-0.6, -0.4, 6.4), (0.9, 0.5, 5.4), (2.2, -0.2, 3.6)] {
        let p = |dx: f64, t: f64| v(bed[0] + x + dx, bed[1] + y, z + h * t);
        out.push(chain(&[p(0.0, 0.0), p(0.4, 0.35), p(-0.3, 0.7), p(0.2, 1.0)], &[1.1, 1.0, 0.65, tip], cfg.seg(16)));
    }
    out.push(rod(v(bed[0] + 1.6, bed[1] - 1.0, z + 0.9), v(bed[0] + 3.0, front - 2.2, z + 0.8), cfg.r_haft(0.55), 16));
    // bellows, their nozzle in the cheek of the forge a little over the fire
    let yc = 14.2;
    out.push(foot_bellows(cfg, -10.6, 0.0, 0.0, z - 1.6).rotate(0.0, 0.0, 180.0).translate(x1 + 1.6, yc, 0.0));
    out.push(bx(x1 + 2.4, x1 + 11.6, yc - 2.2, yc + 2.2, YARD - 0.2, z - 1.5));
    out.push(bx(x1 + 1.8, x1 + 12.4, yc - 3.0, yc + 3.0, YARD - 0.2, YARD + 1.0));
    out
}

/// The anvil on its block with the anchor, whose shank lies on a rest; the tub for quenching.
fn work(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(28);
    let a = ANCHOR;
    let r = 0.95;
    let k = 1.35;
    let p = |x: f64, y: f64| a + v(x, y, 0.0);
    let end = p(13.4, 0.0);
    let block = a[2] - r - 3.5 * k + 0.15 - YARD;
    let mut out = vec![
        cyl(a[0] + 0.4, a[1], YARD - 0.2, 3.7, block + 0.3, s),
        torus(3.6, cfg.pick(0.5, 0.65), 12, s).translate(a[0] + 0.4, a[1], YARD + block - 1.2),
        // without the hammer that lies on it in the kit: the anchor lies there
        (&anvil(cfg, 0.0, 0.0, 0.0) ^ &bx(-9.0, 9.0, -9.0, 9.0, 0.0, 3.5)).scale(k, k, k).translate(a[0] + 0.4, a[1], YARD + block),
        // rest under the ring end
        hull(&[bx(end[0] - 2.9, end[0] - 1.5, a[1] - 2.6, a[1] + 2.6, YARD - 0.2, YARD + 0.8), bx(end[0] - 2.7, end[0] - 1.7, a[1] - 1.0, a[1] + 1.0, a[2] - r, a[2] - r + 0.4)]),
        // shank, stock and ring
        rod(a, end, r, s),
        rod(p(11.0, -4.0), p(11.0, 4.0), 0.8, s),
        at(&torus(1.6, cfg.pick(0.5, 0.65), 12, s), p(14.8, 0.0)),
    ];
    out.extend([-4.0, 4.0].map(|y| at(&sphere(1.05, s), p(11.0, y))));
    // the arm that is done, with its fluke, and the stump of the other
    out.push(chain(&[p(0.0, 0.0), p(-0.3, -2.4), p(1.4, -4.8), p(3.6, -6.2)], &[1.1, 1.0, 0.9, 0.7], s));
    out.push(hull(&[at(&sphere(0.5, 14), p(4.9, -6.8)), at(&sphere(0.55, 14), p(1.4, -6.6)), at(&sphere(0.55, 14), p(2.9, -3.8))]));
    out.push(chain(&[p(0.0, 0.0), p(-0.3, 1.8), p(0.1, 2.9)], &[1.1, 1.0, 1.15], s));
    // tub, with a pair of tongs over its rim
    let (tx, ty) = (-15.6, -7.0);
    out.push(barrel(cfg, tx, ty, YARD - 0.1, 3.2, 7.2));
    let grip = cfg.r_haft(0.45);
    for q in [-0.7, 0.7] {
        out.push(chain(&[v(tx - 1.2, ty + q, YARD + 6.6), v(tx + 1.8, ty - 0.4 * q, YARD + 8.0), v(tx + 4.2, ty - 1.6 * q, YARD + 7.2)], &[grip], 12));
    }
    out.push(at(&bucket(cfg), v(-12.6, 1.4, YARD - 0.1)));
    out
}

/// Finished chain along the right wall, in bights from peg to peg; the rest of it lies in a heap.
fn chains(cfg: &Cfg) -> Vec<Manifold> {
    let x = IX - 0.75;
    let top = YARD + 27.0;
    let mut out = Vec::new();
    let pegs = [-16.0, -5.4, 5.2, 15.8];
    for (i, w) in pegs.windows(2).enumerate() {
        let sag = [8.0, 6.0, 9.0][i];
        let line: Vec<V3> = linspace(0.0, 1.0, 13).map(|t| v(x, w[0] + (w[1] - w[0]) * t, top - 4.0 * sag * t * (1.0 - t))).collect();
        out.push(iron_chain(cfg, &line, v(-1.0, 0.0, 0.0)));
    }
    let last = pegs[3];
    out.push(iron_chain(cfg, &[v(x, last, top), v(x, last, YARD + 1.4)], v(-1.0, 0.0, 0.0)));
    for y in pegs {
        out.push(on_wall(&peg(cfg, 0.0, 0.0, 0.9, 2.4), ROOM, true, 3, -y).translate(0.0, 0.0, top + 0.3));
    }
    // the heap
    let r = cfg.pick(0.7, 0.85);
    out.extend([(3.0, 0.4), (2.3, 1.5), (1.5, 2.6)].map(|(q, h)| torus(q, r, 12, cfg.seg(40)).translate(IX - 3.6, last - 0.4, YARD + h)));
    out.push(cyl(IX - 3.6, last - 0.4, YARD - 0.1, 2.6, 2.0, cfg.seg(32)));
    out
}

/// Bolts for the ballista in their rack, a bench with bolt heads, a second anchor on the outer wall, the leaf of the door.
fn trade(cfg: &Cfg) -> Vec<Manifold> {
    let [dx, dw, dh] = DOOR;
    let z = YARD + 9.0;
    let y = -IY;
    let mut out = vec![
        on_wall(&bolt_rack(cfg, 4).translate(0.0, 0.0, YARD), ROOM, true, 3, -5.2),
        trestle(cfg, [5.0, 17.0, y, y + 5.4], YARD, 9.0),
        outside(&iron_door(cfg, dw, dh, -1.0).translate(dx + dw + 1.4, 0.0, YARD), 0, 0.0),
    ];
    // two rows of heads, points up, and a hammer
    for i in 0..5 {
        for j in 0..2 {
            let (a, b) = (6.4 + 2.0 * f64::from(i), y + 1.5 + 2.2 * f64::from(j));
            out.push(hull(&[bx(a - 0.75, a + 0.75, b - 0.6, b + 0.6, z - 0.1, z + 0.6), bx(a - 0.3, a + 0.3, b - 0.3, b + 0.3, z + 2.3, z + 2.4)]));
        }
    }
    out.push(rod(v(16.2, y + 0.9, z + 0.4), v(16.2, y + 4.2, z + 0.4), cfg.r_haft(0.5), 14));
    out.push(bx(15.0, 17.2, y + 3.4, y + 4.8, z - 0.1, z + 1.3));
    // anchors as a sign on the right wall, and beside the door
    out.push(outside(&anchor_sign(cfg, 19.0).translate(0.0, 0.0, 10.0), 1, 0.0));
    out.push(outside(&anchor_sign(cfg, 8.6).translate(0.0, 0.0, 17.0), 0, -18.6));
    // mooring rings, tried out on the back wall
    out.extend([1.0, 12.0].map(|u| outside(&mooring_ring(cfg, v(0.0, 0.0, 15.0), v(0.0, -1.0, 0.0)), 2, u)));
    out
}

/// Anchor h high that hangs flat on a wall, its crown at the origin.
fn anchor_sign(cfg: &Cfg, h: f64) -> Manifold {
    let s = cfg.seg(20);
    let r = (0.05 * h).max(cfg.pick(0.5, 0.65));
    let p = |x: f64, z: f64| v(x * h, -0.4 * r, z * h);
    let mut out = vec![
        rod(p(0.0, 0.0), p(0.0, 0.84), r, s),
        rod(p(-0.24, 0.72), p(0.24, 0.72), 0.85 * r, s),
        torus(0.075 * h, 0.75 * r, 12, s).rotate(90.0, 0.0, 0.0).translate(0.0, -0.4 * r, 0.9 * h),
    ];
    for q in [-1.0, 1.0] {
        out.push(chain(&[p(0.0, 0.0), p(0.17 * q, 0.05), p(0.31 * q, 0.19), p(0.36 * q, 0.3)], &[1.15 * r, r, 0.9 * r, 0.7 * r], s));
        out.push(hull(&[p(0.38 * q, 0.38), p(0.25 * q, 0.25), p(0.42 * q, 0.2)].map(|c| at(&sphere(0.6 * r, 12), c))));
    }
    union(&out)
}

/// The smith behind the anvil, 15 mm high: an octopus on four arms that works with the other four.
fn smith(cfg: &Cfg) -> Vec<Op> {
    let k = ground(v(ANCHOR[0] + 0.8, ANCHOR[1] + 7.6, YARD - 0.1), 0.0);
    let tip = cfg.pick(0.5, 0.6);
    let mut o = vec![
        add(k.ell([0.0, 1.3, 12.0], [2.7, 3.0, 3.2]), 0.0),
        add(k.ell([0.0, -0.3, 8.8], [2.2, 2.0, 1.9]), 0.6),
        add(k.ell([0.0, 0.0, 6.7], [2.2, 2.0, 1.5]), 0.4),
        // the moustache of its trade
        add(k.vine(&[[0.0, -2.35, 8.3], [1.2, -2.5, 7.8], [2.5, -2.1, 8.5]], &[0.5, 0.5, tip - 0.1]), 0.05),
        add(k.vine(&[[0.0, -2.35, 8.3], [-1.2, -2.5, 7.8], [-2.5, -2.1, 8.5]], &[0.5, 0.5, tip - 0.1]), 0.05),
    ];
    let mut arm = |pts: &[[f64; 3]]| {
        let n = pts.len() - 1;
        let r: Vec<f64> = (0..=n).map(|i| 1.05 + (tip + 0.1 - 1.05) * i as f64 / n as f64).collect();
        o.push(add(k.vine(pts, &r), 0.25));
    };
    for s in [-1.0, 1.0] {
        arm(&[[1.2 * s, -0.8, 6.6], [2.6 * s, -1.4, 4.4], [2.7 * s, -1.6, 1.6], [3.8 * s, -1.5, 0.7], [4.8 * s, -1.0, 0.7]]);
        arm(&[[1.0 * s, 1.2, 6.6], [2.2 * s, 2.2, 4.2], [2.4 * s, 2.6, 1.6], [3.6 * s, 3.4, 0.7], [4.6 * s, 3.0, 0.7]]);
    }
    // three arms with hammers, the fourth on the shank of the anchor
    arm(&[[1.5, -0.6, 7.6], [4.2, -0.8, 8.0], [5.8, -1.0, 10.4], [5.2, -1.4, 13.2]]);
    arm(&[[-1.5, -0.4, 7.8], [-4.4, -0.4, 9.0], [-6.2, -0.8, 11.8], [-5.0, -1.4, 14.4]]);
    arm(&[[-1.2, -1.2, 7.2], [-3.0, -2.8, 8.0], [-3.4, -4.0, 10.6], [-2.4, -4.8, 13.0]]);
    arm(&[[1.2, -1.2, 7.2], [2.8, -3.0, 7.8], [3.6, -5.2, 9.4], [3.9, -7.4, 11.9]]);
    let haft = cfg.pick(0.5, 0.6);
    for (c, d) in [([5.2, -1.4, 13.2], [-0.9, -0.3, 0.9]), ([-5.0, -1.4, 14.4], [0.7, -0.5, 1.0]), ([-2.4, -4.8, 13.0], [0.9, -0.5, 0.5])] {
        let l = v(d[0], d[1], d[2]).unit();
        let q = |t: f64| [c[0] + l[0] * t, c[1] + l[1] * t, c[2] + l[2] * t];
        o.push(add(k.cone(q(-1.0), q(3.2), haft, haft), 0.05));
        // the head lies across the haft
        let side = l.cross(v(1.0, 0.0, 0.0)).unit() * 1.3;
        let e = q(3.2);
        o.push(add(k.cone([e[0] - side[0], e[1] - side[1], e[2] - side[2]], [e[0] + side[0], e[1] + side[1], e[2] + side[2]], 0.9, 0.9), 0.05));
    }
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere([1.15 * s, -1.75, 9.7], 0.85), 0.1));
        if !cfg.fdm {
            // the pupils are level slits, turned to the work
            o.push(sub(k.cone([0.85 * s, -2.55, 9.55], [1.4 * s, -2.55, 9.55], 0.17, 0.17), 0.03));
        }
    }
    o
}

/// The slate roof with the chimney, whose foot is on the level of the lip: so it prints standing on both.
fn roof(cfg: &Cfg) -> Manifold {
    let ridge = HW + HY + T * 2f64.sqrt();
    let slates = slate_roof(cfg, 2.0 * HX, 2.0 * HY, HW, 1558, 45.0, Some(FLUE), 1.8, 1.2, None, true, "slate");
    &slates + &at(&gull(cfg).rotate(0.0, 0.0, 180.0), v(-2.0, 0.0, ridge + 1.2))
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}

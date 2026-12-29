//! Silk Merchant (#1817), Medium NPC, 25 mm base: she holds the bolt high and lets the silk run down over the edge of the shop
//! floor like water. The lucky cat beckons to the customers; the real one beside it wants the silk.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::city::front_opening;
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::kimono::{arm, blossom, collar, obi, pin, sandal, updo};
use crate::kits::rustic::Hold;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// Top of the shop floor over the base top; it ends at y = EDGE.
const FLOOR: f64 = 1.5;
const EDGE: f64 = -6.6;
const SIDES: [f64; 2] = [-1.0, 1.0];

/// Scale of her frames: she stands about 20 mm tall.
const TALL: f64 = 0.92;
fn stand() -> Local {
    Local(at(-3.2, 2.8, FLOOR), rot(0.0, 0.0, 14.0), TALL)
}
/// The whole robe leans away from the bolt a little.
fn trunk() -> Local {
    let b = stand();
    Local(b.c, b.r * rot(-2.0, -3.0, 0.0), TALL)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.5, 19.0), stand().r * rot(-3.0, 5.0, -12.0), 0.94)
}
/// Her left fist on the core of the bolt, and the way the core points.
fn core() -> (V3, V3) {
    let b = stand();
    (b.p(5.0, -3.4, 19.4), b.dir(1.0, -0.2, 0.0))
}
/// Middle of the bolt, half its length and its radius.
fn bolt() -> (V3, f64, f64) {
    let (c, ax) = core();
    (c + ax * 3.6, 2.3, 1.35)
}

// ---------------------------------------------------------------- shop

fn floor(cfg: &Cfg) -> Vec<Op> {
    let grain = Noise2::new(1.0, 1817);
    let (deep, fine) = (cfg.pick(0.28, 0.38), cfg.pick(0.06, 0.0));
    let r = base_dims(DIAM).2;
    let mut o = vec![ground(r, FLOOR + 0.3, move |x, y| {
        if y < EDGE {
            return 0.12 + 1.5 * fine * grain.at(x, y);
        }
        let row = (x / 2.6).floor();
        let w = x - 2.6 * row;
        let end = (y + 5.3 * row).rem_euclid(13.0);
        let gap = w.min(2.6 - w).min(end.min(13.0 - end));
        FLOOR + 0.04 * (2.1 * row).sin() + fine * grain.at(3.0 * x, 0.35 * y) - deep * (1.0 - gap / 0.2).clamp(0.0, 1.0)
    })];
    // the beam at the edge, on two stones
    let half = (r * r - EDGE * EDGE).sqrt() - 0.9;
    o.push(add(Cuboid(at(0.0, EDGE + 0.1, FLOOR - 0.45), v(half, 0.62, 0.6), 0.14, M3::ID), 0.04));
    for x in [-5.2, 5.6] {
        o.push(add(boulder(at(x, EDGE - 0.2, 0.25), v(1.5, 1.1, 0.7), rot(0.0, 0.0, 9.0 * x), 1817), 0.06));
    }
    o
}

/// Three bolts on top of each other behind the silk, each with its label.
fn stock(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let r = 1.3;
    for (x, y, z, turn, half) in [(4.9, 8.3, r - 0.1, 24.0, 2.9), (6.0, 5.9, r - 0.1, 20.0, 3.0), (5.3, 7.1, 3.3 * r - 0.2, 26.0, 2.7)] {
        let l = Local(at(x, y, FLOOR + z), rot(0.0, 0.0, -turn), 1.0);
        o.extend(roll(cfg, l, half, r));
        o.push(add(hoop(l.p(0.6, 0.0, 0.0), l.dir(1.0, 0.0, 0.0), r, cfg.pick(0.26, 0.4)), 0.05));
    }
    o
}

/// Rolled cloth along x of l: the turns show at the ends, the loose edge lies along the top.
fn roll(cfg: &Cfg, l: Local, half: f64, r: f64) -> Vec<Op> {
    let deep = cfg.pick(0.18, 0.0);
    let body = move |p: V3| {
        let q = l.local(p);
        let (d, a) = (q[1].hypot(q[2]), q[1].atan2(q[2]));
        let turn = (d / 0.44 - a / TAU).rem_euclid(1.0) - 0.5;
        smax(d - r, q[0].abs() - half + deep * (1.0 - turn.abs() / 0.25).max(0.0), 0.12) * 0.85
    };
    let e = l.r.extent(v(half + 0.3, r + 0.3, r + 0.3));
    vec![
        add(Func(body, l.c - e, l.c + e), 0.04),
        add(l.tube(&[[0.15 - half, 0.5 * r, 0.84 * r], [half - 0.15, 0.5 * r, 0.84 * r]], &[cfg.pick(0.27, 0.4)]), 0.08),
    ]
}

/// The bolt in the air and the silk that runs from it to the floor and over the edge, which carries bolt and arm in print.
fn silk(cfg: &Cfg) -> Vec<Op> {
    let (c, half, r) = bolt();
    let (fist, ax) = core();
    let f = v(ax[1], -ax[0], 0.0); // away from the bolt, toward the customer
    let mut o = roll(cfg, Local(c, M3([ax, f * -1.0, UP]), 1.0), half, r);
    let h = cfg.r_haft(0.5);
    o.push(add(Cone(fist - ax * 1.6, c + ax * (half + 0.9), h, h), 0.03));
    o.push(add(Sphere(fist - ax * 1.6, h + 0.15), 0.04));
    o.push(add(Sphere(c + ax * (half + 0.9), h + 0.15), 0.04));
    // (away from the bolt, height above the floor)
    let top = c[2] - H - FLOOR;
    let path = [(0.3, top + r - 0.15), (r, top + 0.2), (1.45, top - 3.0), (0.9, top - 7.0), (1.5, top - 11.0), (2.0, 4.0), (2.9, 1.3), (4.3, 0.5)];
    // on to the edge of the floor and down in front of it
    let y = c[1] + f[1] * 4.3 - EDGE;
    let d1 = 4.3 + y / -f[1];
    let over = [(d1 - 0.9, 0.55), (d1 + 0.75, 0.25), (d1 + 1.15, 0.45 - FLOOR), (d1 + 1.8, 0.55 - FLOOR)];
    let n = cfg.choose(9, 7);
    for i in 0..n {
        let u = 2.0 * i as f64 / (n - 1) as f64 - 1.0;
        let line: Vec<V3> = path.iter().chain(&over).enumerate().map(|(j, &(d, z))| {
            let j = j as f64;
            // narrow where it falls, wide where it lies; folds that wander down
            let w = (half - 0.25) * interp(j, &[(0.0, 1.0), (1.0, 1.0), (4.0, 0.72), (6.0, 0.95), (8.0, 1.08), (11.0, 1.0)]);
            let fold = 0.34 * (4.6 * u + 0.8 * j).sin() * (j / 2.0).min(1.0);
            let flat = (j / 6.0 - 0.6).clamp(0.0, 0.8);
            c.with_z(H + FLOOR + z + fold * flat) + f * (d + fold * (1.0 - flat)) + ax * (u * w + 0.25 * (0.9 * j).sin())
        }).collect();
        let edge = i == 0 || i == n - 1;
        o.push(add(curve(&line, &[if edge { cfg.pick(0.4, 0.5) } else { cfg.pick(0.38, 0.46) }]), if i == 0 { 0.05 } else { 0.22 }));
    }
    o
}

// ---------------------------------------------------------------- cats

/// Cat sitting up on z = 0 of l, 3.9 units high, facing -y, its left paw raised beside the ear (`lucky`) or stretched forward.
fn cat(cfg: &Cfg, l: &Local, lucky: bool) -> Vec<Op> {
    let mut o = vec![
        add(union![0.5; l.ell([0.0, 0.35, 0.9], [1.15, 1.2, 1.0]), l.ell([0.0, 0.0, 1.8], [0.88, 0.85, 0.95])], 0.05),
        add(l.ell([0.0, -0.2, 3.05], [1.12, 0.95, 0.9]), 0.12),
        add(l.ell([0.0, -1.0, 2.82], [0.46, 0.34, 0.3]), 0.1),
        add(l.cone([-0.5, -0.65, 1.5], [-0.5, -0.95, 0.25], 0.42, 0.42), 0.08), // the paw it stands on
    ];
    for s in SIDES {
        o.push(add(l.cone([s * 0.68, -0.1, 3.55], [s * 0.88, -0.05, 4.2], 0.44, cfg.pick(0.27, 0.42)), 0.08));
        o.push(add(l.ell([s * 0.85, -0.45, 0.35], [0.5, 0.95, 0.42]), 0.08));
        if !cfg.fdm {
            let bend = if lucky { 0.12 } else { -0.05 };
            o.push(sub(l.tube(&[[s * 0.26, -1.1, 3.1], [s * 0.48, -1.04, 3.1 + bend], [s * 0.7, -0.92, 3.1]], &[0.09]), 0.03));
        }
    }
    if lucky {
        o.push(add(l.tube(&[[0.8, -0.2, 2.0], [1.5, -0.4, 2.7], [1.5, -0.5, 3.75]], &[0.46, 0.44, 0.44]), 0.08));
        o.push(add(l.ell([1.48, -0.66, 4.0], [0.5, 0.5, 0.46]), 0.08));
        // collar with a bell, and the coin
        o.push(add(hoop(l.p(0.0, -0.05, 2.3), l.dir(0.0, -0.15, 1.0), 0.86 * l.s, cfg.pick(0.26, 0.38)), 0.04));
        o.push(add(l.sphere([0.0, -0.98, 2.15], cfg.pick(0.32, 0.44)), 0.04));
        o.push(add(l.ell_r([0.15, -0.98, 1.2], [0.62, cfg.pick(0.3, 0.42), 0.85], rot(-8.0, 0.0, 0.0)), 0.04));
        if !cfg.fdm {
            o.push(sub(l.cone([0.15, -1.33, 0.95], [0.15, -1.25, 1.5], 0.09, 0.09), 0.03));
        }
    } else {
        o.push(add(l.tube(&[[0.7, -0.4, 1.9], [0.75, -1.2, 2.2], [0.6, -2.2, 2.25]], &[0.44, 0.4, 0.42]), 0.08));
        // tail in the air
        o.push(add(l.tube(&[[0.0, 1.3, 0.5], [-0.3, 2.2, 0.6], [-0.7, 2.6, 1.6], [-0.4, 2.5, 2.7]], &[0.42, 0.42, cfg.pick(0.4, 0.5), cfg.pick(0.32, 0.5)]), 0.1));
    }
    o
}

fn cats(cfg: &Cfg) -> Vec<Op> {
    // the statue on its cushion
    let c = at(-7.0, -3.9, FLOOR);
    let l = Local(c + UP * 0.6, rot(0.0, 0.0, -14.0), 1.0);
    let mut o = vec![add(Cuboid(c + UP * 0.2, v(1.75, 1.7, 0.5), 0.35, l.r), 0.04)];
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        o.push(add(Sphere(l.p(1.6 * x, 1.55 * y, -0.4), cfg.pick(0.42, 0.52)), 0.06)); // tassels
    }
    o.extend(cat(cfg, &l, true));
    // the kitten, turned to the silk
    let s = Local(at(1.7, -2.5, FLOOR - 0.05), rot(0.0, 0.0, 82.0), 0.8);
    o.extend(cat(cfg, &s, false));
    o
}

// ---------------------------------------------------------------- the merchant

const STOUT: [[f64; 5]; 10] = [[-0.1, 3.2, 2.8, 0.0, 0.1], [2.0, 3.0, 2.65, 0.0, 0.1], [5.5, 3.1, 2.8, 0.0, 0.0], [8.5, 3.25, 3.0, 0.0, -0.05], [10.5, 3.1, 2.9, 0.0, -0.15], [12.5, 3.05, 2.65, 0.0, -0.15], [14.4, 3.0, 2.2, 0.0, 0.0], [15.8, 2.4, 1.7, 0.0, 0.15], [16.6, 1.4, 1.2, 0.0, 0.2], [17.1, 1.1, 1.0, 0.0, 0.2]];

fn robes(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (stand(), trunk(), head_frame());
    let folds = |a: f64, z: f64| 0.1 * ((9.0 - z) / 5.0).clamp(0.0, 1.0) * (6.0 * a + 0.4 * z).cos() + 0.04 * (5.0 * a + z).cos() * ((z - 13.0) / 1.5).clamp(0.0, 1.0);
    let g = || Gown { rows: STOUT.to_vec(), folds, frame: t };
    // coat worn open over the robe
    let coat = Gown {
        rows: STOUT.iter().skip(1).take(7).map(|r| [r[0] + 0.9, r[1] + 0.5, r[2] + 0.5, r[3], r[4]]).collect(),
        folds,
        frame: t,
    };
    let open = |z: f64| interp(z, &[(2.0, 50.0), (8.0, 44.0), (12.0, 40.0), (16.0, 46.0)]);
    let r = cfg.pick(0.38, 0.5);
    let zs = [3.2, 5.0, 7.0, 9.0, 11.0, 13.0, 14.8, 15.9];
    let mut trim: Vec<Op> = SIDES.map(|s| add(curve(&coat.line(&zs.map(|z| (s * (open(z) + 1.0), z)), 0.0), &[r]), 0.06)).into();
    trim.push(add(coat.band(open(3.2), 360.0 - open(3.2), 3.2, 0.0, cfg.pick(0.34, 0.48)), 0.06));
    // house crest in the middle of the back, blossoms round the hem
    let (p, n) = coat.on(180.0, 13.2, 0.02);
    trim.push(add(hoop(p, n, 1.05, cfg.pick(0.25, 0.36)), 0.05));
    trim.push(add(Ellipsoid(p, v(0.55, cfg.pick(0.26, 0.38), 0.55), basis(UP, n)), 0.05));
    for deg in cfg.choose(vec![78.0, 122.0, 166.0, 210.0, 254.0, 290.0], vec![90.0, 150.0, 210.0, 270.0]) {
        trim.extend(blossom(cfg, &coat, deg, 5.0 + 0.7 * f64::sin(deg), 1.1));
    }
    let mut o = vec![add(coat, 0.05), front_opening(t, 1.6, 17.6, open), add(g(), 0.03)];
    o.push(add(Cone(t.p(0.0, 0.1, 16.2), l.p(0.0, 0.4, -1.2), 1.1, 1.05), 0.25));
    o.push(sub(t.ell([0.0, -1.5, 16.8], [0.65, 0.65, 1.0]), 0.12));
    let wrap = curve(&g().line(&[(-10.0, 8.6), (-18.0, 5.5), (-18.0, 2.8), (-12.0, 0.7)], 0.05), &[cfg.pick(0.32, 0.46)]);
    o.push(add(wrap, 0.08));
    o.push(add(g().band(-180.0, 180.0, 0.7, 0.0, cfg.pick(0.36, 0.48)), 0.08));
    o.extend(collar(cfg, &g(), 16.75, 3.6));
    // the sash shows between the edges of the coat only
    o.extend(obi(cfg, g(), 9.6, 12.4, 0.3));
    o.extend(trim);
    for (s, turn) in [(-1.0, 8.0), (1.0, -8.0)] {
        o.extend(sandal(cfg, &Local(b.p(s * 1.2, -2.0, -0.05), b.r * rot(0.0, 0.0, turn), 1.15), true));
    }

    // left arm, high; the sleeve has slid back
    let (c, ax) = core();
    let hold = Hold { c, axis: ax, rh: cfg.r_haft(0.5), out: b.dir(-0.3, -0.1, -1.0), thumb: 1.0 };
    o.extend(arm(cfg, t.p(2.7, 0.1, 15.0), hold, b.dir(1.0, 0.2, -1.0), 0.3, 0.98, 1.0, 3.7).0);
    // right arm: the abacus on show, the price is worked out already
    let (a, rail) = abacus_frame();
    let c = a.p(0.0, 0.0, -rail);
    let hold = Hold { c, axis: a.dir(1.0, 0.0, 0.0), rh: cfg.pick(0.42, 0.52), out: b.dir(-0.5, -0.2, -1.0), thumb: 1.0 };
    o.extend(arm(cfg, t.p(-2.7, 0.1, 15.0), hold, b.dir(-1.0, 0.5, -0.3), 0.6, 0.98, 1.0, 3.2).0);
    o
}

/// The abacus, tilted toward the customer, and the distance of its rails from the middle.
fn abacus_frame() -> (Local, f64) {
    let b = stand();
    let rail = 1.55;
    let m = b.r * rot(-14.0, 0.0, -10.0);
    (Local(b.p(-2.5, -4.9, 11.0) + m * v(0.0, 0.0, rail), m, 1.0), rail)
}

fn abacus(cfg: &Cfg) -> Vec<Op> {
    let (a, h) = abacus_frame();
    let w = 2.5;
    let r = cfg.pick(0.36, 0.5);
    let mut o = Vec::new();
    for s in SIDES {
        o.push(add(a.cuboid([0.0, 0.0, s * h], [w + 0.3, r, r], 0.1), 0.03));
        o.push(add(a.cuboid([s * w, 0.0, 0.0], [r, r, h + 0.3], 0.1), 0.03));
    }
    o.push(add(a.cone([-w, 0.0, 0.55], [w, 0.0, 0.55], cfg.pick(0.3, 0.42), cfg.pick(0.3, 0.42)), 0.03));
    // a thin back keeps rods and beads together
    o.push(add(a.cuboid([0.0, 0.22, 0.0], [w, cfg.pick(0.3, 0.4), h], 0.05), 0.02));
    let n = cfg.choose(5, 3);
    for (i, x) in linspace(-1.75, 1.75, n).enumerate() {
        let b = cfg.pick(0.36, 0.52);
        let up = [1, 0, 2, 1, 0][i];
        for (k, z) in cfg.choose(vec![-1.05, -0.5, 0.05], vec![-0.8, 0.0]).into_iter().enumerate() {
            let lift = if k < up { 0.0 } else { 0.12 };
            o.push(add(Ellipsoid(a.p(x, -0.12, z + lift), v(b, 0.45, 0.72 * b), a.r), 0.03));
        }
        o.push(add(Ellipsoid(a.p(x, -0.12, if i % 2 == 0 { 1.02 } else { 0.92 }), v(b, 0.45, 0.72 * b), a.r), 0.03));
    }
    o
}

/// Ledger of folded paper, hung from the sash at her left on a cord.
fn ledger(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let l = Local(t.p(1.75, -3.0, 7.6), t.r * rot(4.0, 0.0, 26.0), 1.0);
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 0.0], [1.0, 0.5, 1.5], 0.1), 0.03),
        add(l.tube(&[[0.0, 0.0, 1.4], [0.0, 0.05, 2.3], [-0.1, 0.25, 3.0]], &[cfg.pick(0.32, 0.45)]), 0.06),
        add(l.cuboid([0.0, -0.45, 0.25], [0.42, cfg.pick(0.2, 0.3), 0.85], 0.06), 0.03),
    ];
    if !cfg.fdm {
        for y in [-0.2, 0.05, 0.3] {
            o.push(sub(l.tube(&[[-0.9, y, -1.52], [0.9, y, -1.52]], &[0.07]), 0.02));
            o.push(sub(l.tube(&[[1.02, y, -1.4], [1.02, y, 1.4]], &[0.07]), 0.02));
        }
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = woman(cfg, &l, &Woman {
        look: (0.1, 0.04),
        brows: [0.12, 0.26],
        nose: (0.42, 0.29),
        broad: 1.12,
        mouth: [[-0.55, -1.98, -1.3], [-0.15, -2.1, -1.37], [0.25, -2.1, -1.33], [0.62, -1.94, -1.1]],
    });
    o.push(add(l.ell([0.0, -0.75, -2.0], [1.25, 1.0, 0.6]), 0.4)); // second chin
    o.extend(updo(cfg, &l));
    // broad pins of tortoiseshell in a fan
    for (x, z) in [(-1.0, 1.35), (1.0, 1.35), (-0.62, 1.75), (0.62, 1.75)] {
        let end = [2.35 * x, 1.75 + 0.1 * z, 1.6 + z];
        o.push(add(l.cone([0.5 * x, 1.85, 2.0], end, cfg.pick(0.31, 0.44), cfg.pick(0.36, 0.5)), 0.04));
        o.push(add(l.ell(end, [0.5, cfg.pick(0.32, 0.46), 0.5]), 0.05));
    }
    o.extend(pin(cfg, &l, [-1.3, 0.75, 2.45], [1.3, 0.75, 2.45], 0.4));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = floor(cfg);
    ops.extend(stock(cfg));
    ops.extend(cats(cfg));
    ops.extend(silk(cfg));
    ops.extend(robes(cfg));
    ops.extend(ledger(cfg));
    ops.extend(abacus(cfg));
    ops.extend(head(cfg));
    let crown = head_frame().p(0.0, 0.35, 2.57)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}

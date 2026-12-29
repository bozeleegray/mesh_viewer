//! Vizier (#1752), Medium NPC, 25 mm base: he plays chess in a whisper. Behind his raised hand he tells his move to a cobra that
//! has risen from its basket to listen, and the end of its long tail makes the move: the queen goes forward, the other king lies on
//! the board. The scroll in his other hand he keeps behind his back.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::city;
use crate::kits::folk::*;
use crate::kits::place::facing;
use crate::kits::serpent::Serpent;
use crate::sdf::{add, smax, smin, sub, Cone, Ellipsoid, Func, Op, Prim, Sphere};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// Middle of the snake basket on the floor, and the height of its rim.
const BASKET: V3 = v(-6.5, -4.2, H);
const RIM: f64 = 4.6;
/// Top of the chessboard above the floor, half its width, and squares to a side.
const BOARD: f64 = 4.0;
const HALF: f64 = 2.4;
/// Shoulders, in the frame of the body.
const SHOULDER: [f64; 3] = [2.8, -1.2, 13.9];

/// His feet; he faces the basket.
fn stand() -> Local {
    Local(at(0.8, 2.8, 0.0), rot(0.0, 0.0, -14.0), 1.0)
}

/// The head: stooped, turned a little farther toward the snake.
fn skull() -> Local {
    let b = stand();
    Local(b.p(0.0, -3.6, 18.3), b.r * rot(6.0, -5.0, -12.0), 1.0)
}

/// The table: one corner toward him, a plain side toward the tail.
fn table() -> Local {
    Local(at(5.2, -5.5, 0.0), rot(0.0, 0.0, 43.0), 1.0)
}

/// The robe from hem to neck: narrow in front, a train behind.
fn robe(cfg: &Cfg) -> Gown<impl Fn(f64, f64) -> f64 + Send + Sync + 'static> {
    let deep = cfg.pick(0.3, 0.22);
    Gown {
        rows: vec![
            [-0.3, 4.4, 5.6, 0.0, 1.7],
            [1.0, 4.0, 4.7, 0.0, 1.15],
            [3.0, 3.55, 3.7, 0.0, 0.6],
            [6.0, 3.0, 2.9, 0.0, 0.15],
            [9.0, 2.5, 2.1, 0.0, -0.25],
            [11.5, 2.75, 2.25, 0.0, -0.8],
            [13.4, 2.9, 2.0, 0.0, -1.4],
            [14.8, 2.3, 1.75, 0.0, -1.9],
            [15.8, 1.3, 1.3, 0.0, -2.2],
        ],
        // folds fall from the sash and fade in front, where the borders of the robe meet
        folds: move |a: f64, z: f64| {
            let side = smoothstep(0.25, 0.7, a.abs());
            deep * smoothstep(8.6, 2.0, z) * side * (9.0 * a + 0.7 * (2.0 * a).sin()).cos()
        },
        frame: stand(),
    }
}

/// Robe with its borders, embroidered hem and sash; slippers with curled toes.
fn clothes(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let mut o = Vec::new();
    for (s, y, turn) in [(1.0, -2.9, 0.25), (-1.0, -3.4, -0.2)] {
        let (a, f) = (b.p(s * 1.45, y, 1.05), b.dir(turn, -1.0, 0.0));
        o.extend(shoe(a, f, 0.95));
        let toe = a + f * 2.45 - UP * 0.5;
        o.push(add(curve(&[toe - f * 0.4, toe + f * 0.55 + UP * 0.15, toe + f * 0.75 + UP * 0.85, toe + f * 0.25 + UP * 1.2], &[0.62, 0.5, cfg.pick(0.36, 0.5)]), 0.12));
    }
    o.push(add(robe(cfg), 0.15));
    let g = robe(cfg);
    let trim = cfg.pick(0.3, 0.45);
    // borders of the open front, from the neck to the hem
    for s in [-1.0, 1.0] {
        o.push(add(curve(&g.line(&[(s * 24.0, 14.7), (s * 13.0, 12.2), (s * 9.0, 9.8)], 0.05), &[trim]), 0.08));
        o.push(add(curve(&g.line(&[(s * 9.0, 8.2), (s * 10.0, 5.5), (s * 12.0, 2.8), (s * 13.0, 0.5)], 0.05), &[trim]), 0.08));
    }
    if !cfg.fdm {
        // clasps between them
        for z in [2.0, 3.6, 5.2, 6.8] {
            o.push(add(curve(&g.line(&[(-9.0, z), (0.0, z), (9.0, z)], 0.02), &[0.2]), 0.04));
            o.push(add(Sphere(g.on(0.0, z, 0.1).0, 0.36), 0.03));
        }
    }
    // hem: a band, over it a row of lozenges
    o.push(add(g.band(-180.0, 180.0, 0.7, 0.03, cfg.pick(0.32, 0.45)), 0.08));
    if !cfg.fdm {
        for a in linspace(22.0, 338.0, 27) {
            let (p, n) = g.on(a, 1.75, 0.0);
            o.push(add(Ellipsoid(p, v(0.36, 0.26, 0.5), basis(UP, n)), 0.03));
        }
        o.push(add(g.band(18.0, 342.0, 2.6, 0.0, 0.2), 0.06));
    }
    // sash: three turns, a knot at his left hip, both ends hanging
    let r = cfg.pick(0.46, 0.56);
    for (z, out) in [(8.45, 0.12), (9.05, 0.2), (9.65, 0.12)] {
        o.push(add(g.band(-180.0, 180.0, z, out, r), 0.05));
    }
    let (k, n) = g.on(38.0, 9.0, 0.6);
    o.push(add(Ellipsoid(k, v(0.8, 0.6, 0.75), basis(UP, n)), 0.08));
    for (a, z) in [(32.0, 4.3), (47.0, 5.2)] {
        let end = g.on(a, z, 0.25).0;
        o.push(add(curve(&[k, g.on(a, 0.5 * (z + 9.0), 0.3).0, end], &[0.45, 0.5, 0.6]), 0.08));
        o.push(add(hoop(end + UP * 0.15, UP, 0.42, cfg.pick(0.27, 0.42)), 0.04));
        o.push(add(Cone(end, g.on(a, z - 0.9, 0.2).0, 0.45, 0.58), 0.05));
    }
    // standing collar
    let c = b.p(0.0, -2.15, 15.4);
    for (z, r) in [(0.0, 1.45), (0.45, 1.4)] {
        o.push(add(hoop(c + UP * z, b.dir(0.0, -0.3, 1.0), r, cfg.pick(0.36, 0.46)), 0.08));
    }
    o
}

/// Palm of the raised left hand, the way its fingers point, and the side of the palm, toward the mouth.
fn whisper() -> (V3, V3, V3) {
    let l = skull();
    let f = l.dir(-0.05, -0.3, 0.95);
    (l.p(1.75, -2.65, -2.25), f, l.dir(-1.0, 0.1, 0.0).perp(f))
}

/// The left hand beside his mouth, fingers together and a little bent, a signet on one of them.
fn left_arm(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let (p, f, n) = whisper();
    let t = n.cross(f); // toward the thumb
    let [x, y, z] = SHOULDER;
    let mut o = wide_sleeve(cfg, b.p(x, y, z), p - f * 1.5 - n * 0.15, b.dir(0.9, 0.1, -1.0), 0.55, p - f * 0.3, 1.7, 0.55).0;
    o.push(add(Ellipsoid(p, v(0.98, 0.45, 1.0), M3([t, n, f])), 0.15));
    let r = cfg.pick(0.32, 0.48);
    let count = cfg.choose(4, 3);
    for i in 0..count {
        let u = f64::from(i) / f64::from(count - 1); // 0 the index finger
        let side = t * (0.72 - 1.44 * u);
        let long = 1.0 - 0.45 * (u - 0.4).powi(2) - 0.12 * u;
        let q = |a: f64, bend: f64| p + side * (1.0 - 0.08 * a) + f * (a * long) + n * bend;
        o.push(add(curve(&[q(0.55, 0.0), q(1.35, 0.06), q(2.15, 0.42)], &[r * 1.08, r, r * 0.93]), 0.05));
        if i == 2 && !cfg.fdm {
            // signet
            let c = q(1.05, 0.02);
            o.push(add(hoop(c, f, 0.33, 0.17), 0.03));
            o.push(add(Disc(c - n * 0.2, c - n * 0.58, 0.36, 0.06), 0.03));
        }
    }
    // the thumb rests on the jaw
    o.push(add(curve(&[p + t * 0.55 - f * 0.45, p + t * 1.1 + f * 0.1 + n * 0.15, p + t * 1.45 + f * 0.6 + n * 0.5], &[r * 1.3, r * 1.12, r]), 0.08));
    o
}

/// The right hand behind his back, and in it the scroll with its seal.
fn right_arm(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let [x, y, z] = SHOULDER;
    let c = b.p(-0.4, 3.35, 9.7);
    let axis = b.dir(-0.3, 0.12, -0.95); // down, so that the fingers close away from the wrist
    let out = b.dir(0.0, -1.0, 0.0).perp(axis);
    let u = out.cross(axis);
    let rh = 0.72;
    let mut o = wide_sleeve(cfg, b.p(-x, y, z), c + out * 0.7 - u * 1.65, b.dir(-1.0, 0.4, -0.3), 0.55, c + out * 1.05 - u * 0.4, 1.65, 0.55).0;
    o.extend(grip(cfg, c, axis, out, rh, 0.95, -1.0));
    o.push(add(Disc(c - axis * 2.6, c + axis * 2.6, rh, 0.08), 0.03));
    for s in [-1.0, 1.0] {
        // ends of the roller
        o.push(add(Cone(c + axis * (s * 2.4), c + axis * (s * 3.05), cfg.pick(0.32, 0.5), cfg.pick(0.32, 0.5)), 0.03));
        o.push(add(Sphere(c + axis * (s * 3.15), cfg.pick(0.46, 0.58)), 0.05));
        o.push(add(hoop(c + axis * (s * 2.45), axis, rh - 0.03, cfg.pick(0.17, 0.24)), 0.03));
    }
    if !cfg.fdm {
        // edge of the rolled sheet
        let e = (u * 0.3 - out).unit() * (rh + 0.02);
        o.push(sub(Cone(c - axis * 2.3 + e, c + axis * 2.3 + e, 0.09, 0.09), 0.03));
    }
    // ribbon with the seal
    let k = c + axis * 1.75;
    o.push(add(hoop(k, axis, rh + 0.04, cfg.pick(0.2, 0.3)), 0.03));
    o.push(add(Disc(k - out * (rh - 0.2), k - out * (rh + 0.42), 0.6, 0.1), 0.04));
    if !cfg.fdm {
        o.push(sub(hoop(k - out * (rh + 0.42), out, 0.34, 0.08), 0.03));
    }
    o
}

/// Staff leaning on his left shoulder: a cut stone held by four claws.
fn staff(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let (foot, top) = (b.p(6.0, 0.8, 0.1), b.p(3.7, -1.3, 20.8));
    let d = (top - foot).unit();
    let m = basis(d, b.dir(0.0, -1.0, 0.0));
    let r = cfg.r_haft(0.5);
    let mut o = vec![
        add(Cone(foot, top, r, r), 0.08),
        add(Disc(foot - d * 0.1, foot + d * 1.2, r + 0.2, 0.1), 0.05),
        add(Cone(top - d * 0.9, top + d * 0.1, r, 0.85), 0.1),
    ];
    for t in [1.2, 4.6, 5.3] {
        o.push(add(hoop(top - d * t, d, r + 0.02, cfg.pick(0.27, 0.34)), 0.05));
    }
    // the stone: eight sides, a point at each end
    let c = top + d * 1.55;
    let gem = move |p: V3| {
        let q = m.inv(p - c);
        let (x, y) = (q[0].abs(), q[1].abs());
        let round = x.max(y).max((x + y) * 0.5f64.sqrt());
        smax((round + 0.62 * q[2].abs() - 1.12) * 0.82, round - 0.95, 0.06)
    };
    o.push(add(Func(gem, c - V3::splat(2.0), c + V3::splat(2.0)), 0.03));
    let w = cfg.pick(0.32, 0.5);
    for a in round(cfg.choose(4, 3), 0.4) {
        let e = m.0[0] * a.cos() + m.0[1] * a.sin();
        o.push(add(curve(&[top - d * 0.1 + e * 0.5, top + d * 0.55 + e * 1.05, top + d * 1.35 + e * 1.12, top + d * 2.0 + e * 0.82], &[w * 1.15, w * 1.05, w, w * 0.92]), 0.05));
    }
    o
}

/// Lean face, lips pushed forward to whisper, eyes on the snake; long narrow beard, tall turban with a jewel.
fn head(cfg: &Cfg) -> Vec<Op> {
    let (b, l) = (stand(), skull());
    let mut o = vec![add(Cone(b.p(0.0, -1.9, 14.4), l.p(0.0, 0.3, -1.0), 1.15, 1.05), 0.25)];
    o.extend(face(cfg, &l, Mouth::Purse, (-0.18, -0.08), (0.85, 0.34), 0.9));
    o.extend(city::brows(cfg, &l, [(0.5, 0.82), (0.42, 0.56)], 0.2));
    // the beard: from the chin down to the breast, ending in a point
    let tip = l.local(robe(cfg).on(-8.0, 10.7, 0.35).0).0;
    let chin = [0.0, -1.75, -2.15];
    let mid = [0.45 * tip[0], 0.6 * chin[1] + 0.4 * tip[1] - 0.45, 0.55 * chin[2] + 0.45 * tip[2]];
    o.push(add(l.ell([0.0, -1.6, -2.1], [0.72, 0.6, 0.6]), 0.2));
    o.push(add(l.tube(&[chin, mid, tip], &[0.72, 0.62, cfg.pick(0.36, 0.52)]), 0.1));
    o.extend(lock(cfg, &l, &[[0.0, -2.1, -2.0], [mid[0], mid[1] - 0.5, mid[2]], [tip[0], tip[1] - 0.05, tip[2]]], [1.0, 0.0, 0.0], 0.62, 5, (0.32, 0.28), 0.06));
    for s in [-1.0, 1.0] {
        // mustache, and a thin line of beard along the jaw
        o.push(add(l.tube(&[[s * 0.12, -2.32, -0.95], [s * 0.68, -2.1, -1.08], [s * 1.05, -1.75, -1.6], [s * 0.98, -1.85, -2.35]], &[cfg.pick(0.24, 0.32), cfg.pick(0.27, 0.36), cfg.pick(0.26, 0.4)]), 0.06));
        o.push(add(l.tube(&[[s * 1.78, -0.6, 0.3], [s * 1.6, -0.75, -0.9], [s * 1.1, -1.25, -1.85], [s * 0.4, -1.75, -2.25]], &[cfg.pick(0.28, 0.4)]), 0.1));
    }

    // turban: cloth wound crosswise round a tall ribbed cap
    o.push(add(l.ell([0.0, 0.35, 1.75], [2.1, 2.35, 1.6]), 0.08));
    let ribs = cfg.pick(0.09, 0.06);
    let cap = l.disc([0.0, 0.5, 2.4], [0.0, 0.75, 5.6], 1.6, 0.85, 0.5);
    let (lo, hi) = cap.bbox();
    let felt = move |p: V3| {
        let q = l.local(p);
        cap.at(p) * 0.9 + ribs * (10.0 * q[0].atan2(0.6 - q[1])).cos()
    };
    o.push(add(Func(felt, lo, hi), 0.06));
    o.push(add(l.sphere([0.0, 0.8, 5.75], 0.62), 0.08));
    for (z, rx, ry, tx, ty) in [
        (1.35, 2.0, 2.25, -6.0, 5.0),
        (1.75, 2.2, 2.4, 8.0, -13.0),
        (1.9, 2.15, 2.35, 5.0, 14.0),
        (2.6, 1.95, 2.1, -3.0, -10.0),
        (3.1, 1.7, 1.8, 6.0, 9.0),
        (3.65, 1.4, 1.5, 0.0, -5.0),
    ] {
        let t = Local(l.p(0.0, 0.4, z), l.r * rot(tx, ty, 0.0), 1.0);
        let loop_of = |out: f64, up: f64| linspace(0.0, TAU, 37).map(|a| t.p((rx + out) * a.sin(), -(ry + out) * a.cos(), up)).collect::<Vec<_>>();
        let w = cfg.pick(0.58, 0.64);
        o.push(add(crate::sdf::Tube::new(&loop_of(0.0, 0.0), &[w; 37], true), 0.05));
        if !cfg.fdm {
            o.push(sub(crate::sdf::Tube::new(&loop_of(0.98 * w, 0.12), &[0.1; 37], true), 0.05)); // fold in the cloth
        }
    }
    // jewel with a plume that lies against the cap
    o.push(add(l.ell([0.0, -2.65, 1.95], [0.72, 0.5, 0.85]), 0.04));
    if !cfg.fdm {
        o.push(add(hoop(l.p(0.0, -2.9, 1.95), l.dir(0.0, -1.0, 0.1), 0.62, 0.17), 0.03));
    }
    o.push(add(l.tube(&[[0.0, -2.5, 2.6], [0.05, -2.0, 3.8], [0.15, -0.75, 5.0], [0.3, -0.5, 6.0]], &[0.4, 0.58, 0.55, cfg.pick(0.34, 0.5)]), 0.08));
    // loose end over his right shoulder
    let sh = b.p(-1.5, 0.25, 14.6);
    let mut end = vec![l.p(-1.0, 2.55, 1.4), l.p(-1.4, 2.75, -0.6), sh + b.dir(0.0, 0.3, 1.0) * 0.8];
    end.extend([robe(cfg).on(207.0, 13.0, 0.35).0, robe(cfg).on(205.0, 11.4, 0.3).0]);
    for s in [-0.42, 0.42] {
        let side = b.dir(1.0, 0.0, 0.0) * s;
        o.push(add(curve(&end.iter().map(|p| *p + side).collect::<Vec<_>>(), &[0.55, 0.55, 0.62]), 0.14));
    }
    o
}

/// Round wicker basket, open, with a plaited rim.
fn basket(cfg: &Cfg) -> Vec<Op> {
    const ROWS: [(f64, f64); 4] = [(-0.3, 2.2), (1.6, 2.75), (3.2, 2.7), (RIM, 2.3)];
    let (n, amp) = cfg.choose((11.0, 0.17), (8.0, 0.2));
    let high = cfg.pick(0.62, 0.95);
    let weave = move |p: V3| {
        let q = p - BASKET;
        let (r, a, z) = (q[0].hypot(q[1]), q[0].atan2(-q[1]), q[2]);
        // each strand passes in front of the stakes that the next one passes behind
        let row = (z / high).floor();
        let over = (n * a + PI * row).sin() * (PI * z / high).sin().abs();
        let wall = (r - interp(z, &ROWS) - amp * over) * 0.8;
        let inside = (r - interp(z, &ROWS) + 0.75).max(2.2 - z) * 0.9;
        smax(smax(wall, (z - RIM).max(-0.4 - z), 0.1), -inside, 0.1)
    };
    let e = v(3.2, 3.2, 0.0);
    let mut o = vec![add(Func(weave, BASKET - e - UP * 0.5, BASKET + e + UP * (RIM + 0.2)), 0.0)];
    let r = cfg.pick(0.34, 0.48);
    for ph in [0.0, PI] {
        let rim: Vec<V3> = linspace(0.0, TAU, 97)
            .map(|a| {
                let (s, c) = (12.0 * a + ph).sin_cos();
                BASKET + v(a.sin(), -a.cos(), 0.0) * (2.05 + 0.22 * c) + UP * (RIM - 0.05 + 0.22 * s)
            })
            .collect();
        o.push(add(crate::sdf::Tube::new(&rim, &[r; 97], true), 0.04));
    }
    o
}

/// The cobra: coiled in the basket, risen with its hood spread, its head tilted up to his mouth.
fn cobra(cfg: &Cfg) -> Vec<Op> {
    let c = BASKET;
    let front = v(0.55, -0.83, 0.0).unit(); // where the hood faces
    let line = [
        v(1.25, 0.2, 2.6), v(0.6, 1.2, 3.2), v(-0.7, 0.9, 4.1), v(-1.05, 0.1, 5.6), v(-0.6, -0.2, 7.6), v(0.15, -0.1, 9.5), v(0.8, 0.05, 11.5),
        v(1.3, 0.25, 13.3), v(1.75, 0.35, 14.2),
    ]
    .map(|p| c + p);
    let pts = spline(&line, 6);
    let r: Vec<f64> = linspace(0.0, 1.0, pts.len()).map(|t| interp(t, &[(0.0, 1.0), (0.45, 1.0), (0.75, 0.85), (1.0, 0.68)])).collect();
    let mut o = vec![
        // coils that fill the basket
        add(hoop(c + UP * 2.7, v(0.05, 0.1, 1.0), 1.15, 0.85), 0.05),
        add(Serpent::new(cfg, pts, r, 0.0, move |_| -front), 0.06),
    ];
    // hood: a plate behind the neck, hollow in front, with the ribs showing
    let (lo, hi) = (c + v(0.2, -0.1, 9.6), c + v(1.15, 0.2, 13.1));
    let m = basis(hi - lo, front);
    let mid = mix(lo, hi, 0.45);
    let (ribs, half) = (cfg.pick(0.07, 0.0), cfg.pick(0.38, 0.52));
    let plate = move |p: V3| {
        let q = m.inv(p - mid);
        let wide = 2.05 * (1.0 - (q[2] / 2.75).powi(2)).max(0.0).powf(0.6) + 0.05;
        let curl = 0.13 * q[0] * q[0]; // the edges bend forward
        let relief = ribs * (TAU * (q[2] - 0.25 * q[0].abs()) / 0.62).cos();
        let face = (q[1] - curl).abs() - half - relief;
        smax(face * 0.85, smax((q[0].abs() - wide) * 0.6, q[2].abs() - 2.75, 0.2), 0.3)
    };
    let e = V3::splat(3.4);
    o.push(add(Func(plate, mid - e, mid + e), 0.25));
    if !cfg.fdm {
        // the mark on the back of the hood: two rings joined by a bow
        let back = |x: f64, z: f64| mid + m * v(x, 0.13 * x * x - 0.4, z);
        for s in [-1.0, 1.0] {
            o.push(add(hoop(back(s * 0.85, 0.5), m * v(-s * 0.22, 1.0, 0.0), 0.4, 0.17), 0.03));
        }
        o.push(add(curve(&[back(-0.85, 0.1), back(-0.45, -0.7), back(0.45, -0.7), back(0.85, 0.1)], &[0.17]), 0.03));
    }
    // head
    let to = v(0.8, 0.12, 0.42);
    let l = Local(c + v(1.95, 0.4, 14.45), facing(to, UP), 1.0);
    o.push(add(union![0.35; l.ell([0.0, 0.0, 0.0], [0.92, 1.05, 0.68]), l.ell([0.0, -1.0, -0.08], [0.62, 0.8, 0.5])], 0.2));
    o.push(sub(l.tube(&[[-0.95, -0.2, -0.22], [-0.6, -1.25, -0.2], [0.0, -1.85, -0.16], [0.6, -1.25, -0.2], [0.95, -0.2, -0.22]], &[cfg.pick(0.1, 0.15)]), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.62, -0.62, 0.3], cfg.pick(0.27, 0.36)), 0.03));
        o.push(add(l.tube(&[[s * 0.4, -1.2, 0.36], [s * 0.72, -0.5, 0.56], [s * 0.6, 0.35, 0.5]], &[cfg.pick(0.18, 0.28)]), 0.08));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.28, -1.72, 0.12], 0.1), 0.03)); // nostrils
        }
    }
    o
}

/// Its tail: over the rim, across the floor, up the side of the table and round the queen.
fn tail(cfg: &Cfg) -> Vec<Op> {
    let (c, t) = (BASKET, table());
    let mut line = vec![c + v(0.3, -0.9, 3.2), c + v(0.95, -1.7, RIM + 0.55), c + v(1.6, -2.65, RIM - 0.5), c + v(1.75, -2.85, 2.0)];
    line.extend([at(-3.2, -8.3, 0.65), at(-1.2, -8.9, 0.55), at(0.9, -8.6, 0.6)]);
    line.extend([[-3.1, -0.5, 0.95], [-3.15, -0.3, 2.6], [-2.85, -0.2, BOARD + 0.35], [-2.0, 0.1, BOARD + 0.45]].map(|q| t.p(q[0], q[1], q[2])));
    // three quarters of a turn round the queen
    let q = QUEEN;
    line.extend([205.0, 270.0, 335.0, 400.0, 455.0].map(|a: f64| {
        let (s, k) = a.to_radians().sin_cos();
        t.p(q.0 + 0.82 * k, q.1 + 0.82 * s, BOARD + 0.4)
    }));
    let pts = spline(&line, 6);
    let r = linspace(0.0, 1.0, pts.len()).map(|x| interp(x, &[(0.0, 0.8), (0.4, 0.62), (0.75, cfg.pick(0.44, 0.52)), (1.0, cfg.pick(0.32, 0.5))])).collect();
    vec![add(Serpent::new(cfg, pts, r, 0.0, |_| UP), 0.06)]
}

/// Square of the queen, in the frame of the table.
const QUEEN: (f64, f64) = (-0.9, 0.3);

/// Chessman of height h on the board: `top` 0 a pawn, 1 a rook, 2 a queen.
fn man(cfg: &Cfg, l: &Local, (x, y): (f64, f64), h: f64, top: u8) -> Vec<Op> {
    let w = cfg.pick(0.27, 0.45);
    let p = |z: f64| l.p(x, y, BOARD + z);
    let mut o = vec![
        add(Disc(p(-0.15), p(0.35), cfg.pick(0.48, 0.6), 0.1), 0.03),
        add(Cone(p(0.2), p(h - 0.35), cfg.pick(0.4, 0.52), w), 0.06),
    ];
    match top {
        0 => o.push(add(Sphere(p(h - 0.2), cfg.pick(0.38, 0.5)), 0.04)),
        1 => {
            o.push(add(Disc(p(h - 0.6), p(h), cfg.pick(0.42, 0.55), 0.06), 0.04));
            o.push(sub(Sphere(p(h + 0.08), 0.22), 0.03));
        }
        _ => {
            o.push(add(hoop(p(h - 0.75), UP, w, cfg.pick(0.2, 0.28)), 0.04));
            o.push(add(Cone(p(h - 0.6), p(h - 0.1), w, cfg.pick(0.44, 0.58)), 0.05));
            o.push(add(Sphere(p(h + 0.08), cfg.pick(0.3, 0.42)), 0.04));
        }
    }
    o
}

/// Low inlaid table with the chessboard: the queen in the coil of the tail, the king overturned in front of her.
fn chess(cfg: &Cfg) -> Vec<Op> {
    let l = table();
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 0.2], [2.45, 2.45, 0.5], 0.12), 0.05),
        add(l.cuboid([0.0, 0.0, 1.6], [2.2, 2.2, 1.6], 0.1), 0.05),
        add(l.cuboid([0.0, 0.0, 3.15], [2.65, 2.65, 0.32], 0.12), 0.05),
    ];
    for m in 0..4 {
        // two pointed niches in every side
        let side = Local(l.c, l.r * rot(0.0, 0.0, 90.0 * f64::from(m)), 1.0);
        for x in [-1.02, 1.02] {
            let arch = move |p: V3| {
                let q = side.local(p);
                let half = 0.68 * (1.0 - ((q[2] - 1.5) / 1.0).max(0.0).powi(2));
                smax(smax(((q[0] - x).abs() - half) * 0.7, (0.75 - q[2]).max(q[2] - 2.5), 0.05), (q[1] + 2.2).abs() - 0.42, 0.05)
            };
            let (c, e) = (side.p(x, -2.2, 1.6), V3::splat(1.2));
            o.push(sub(Func(arch, c - e, c + e), 0.04));
        }
    }
    let squares = cfg.choose(8.0, 4.0);
    let raise = cfg.pick(0.13, 0.2);
    let board = move |p: V3| {
        let q = l.local(p);
        let cell = 2.0 * HALF / squares;
        let (i, j) = (((q[0] + HALF) / cell).floor(), ((q[1] + HALF) / cell).floor());
        let dark = (i + j).rem_euclid(2.0) > 0.5;
        let edge = q[0].abs().max(q[1].abs());
        let top = if edge > HALF || !dark { BOARD } else { BOARD - raise };
        smax(edge - HALF - 0.12, (q[2] - top).max(3.2 - q[2]), 0.06)
    };
    let (c, e) = (l.p(0.0, 0.0, BOARD - 0.4), v(4.0, 4.0, 1.0));
    o.push(add(Func(board, c - e, c + e), 0.02));
    o.extend(man(cfg, &l, QUEEN, 2.7, 2));
    for (q, h, top) in cfg.choose(
        vec![((2.1, 2.1), 1.75, 1), ((1.5, -2.1), 1.75, 1), ((1.5, 0.9), 1.35, 0), ((0.3, -1.5), 1.35, 0), ((-1.5, -2.1), 1.35, 0), ((-0.9, 2.1), 1.35, 0)],
        vec![((1.8, 1.8), 1.9, 1), ((0.6, -1.8), 1.6, 0)],
    ) {
        o.extend(man(cfg, &l, q, h, top));
    }
    // the king on his side, pointing to the corner of the board
    let w = cfg.pick(0.32, 0.46);
    let k = |t: f64| l.p(0.7 + 0.6 * t, -0.2 - 0.55 * t, BOARD + 0.38);
    let d = (k(1.0) - k(0.0)).unit();
    o.push(add(Disc(k(0.0) - d * 0.1, k(0.0) + d * 0.35, cfg.pick(0.5, 0.62), 0.08), 0.03));
    o.push(add(Cone(k(0.1), k(2.0), cfg.pick(0.42, 0.5), w), 0.05));
    o.push(add(Cone(k(1.7), k(2.1), w, cfg.pick(0.46, 0.56)), 0.05));
    if !cfg.fdm {
        let across = d.cross(UP).unit();
        o.push(add(Cone(k(2.1), k(2.1) + d * 0.72, 0.27, 0.27), 0.03));
        o.push(add(Cone(k(2.1) + d * 0.4 - across * 0.4, k(2.1) + d * 0.4 + across * 0.4, 0.25, 0.25), 0.03));
    }
    o
}

/// Palace floor: polished tiles, in each a star of eight points.
fn floor(cfg: &Cfg) -> Op {
    let joint = cfg.pick(0.2, 0.32);
    ground(base_dims(DIAM).2, 0.9, move |x, y| {
        const TILE: f64 = 5.6;
        let (u, w) = ((x + y) * 0.5f64.sqrt(), (x - y) * 0.5f64.sqrt());
        let cell = |a: f64| a - TILE * (a / TILE).round();
        let (u, w) = (cell(u).abs(), cell(w).abs());
        let gap = 0.5 * TILE - u.max(w);
        // two squares, one turned by 45 degrees
        let star = smin(u.max(w) - 1.55, (u + w) * 0.5f64.sqrt() - 1.55, 0.02);
        let line = 0.2 * smoothstep(joint + 0.12, joint, star.abs());
        0.42 + 0.12 * smoothstep(0.05, -0.1, star) - line - 0.25 * smoothstep(joint + 0.1, 0.5 * joint, gap)
    })
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor(cfg)];
    ops.extend(clothes(cfg));
    ops.extend(right_arm(cfg));
    ops.extend(left_arm(cfg));
    ops.extend(staff(cfg));
    ops.extend(head(cfg));
    ops.extend(basket(cfg));
    ops.extend(cobra(cfg));
    ops.extend(chess(cfg));
    ops.extend(tail(cfg));
    let f = field(cfg, &ops, 0.112);
    let mut built: Built = finish(cfg, f, DIAM)?.into();
    built.info.push(("height", skull().p(0.0, 0.8, 6.37)[2] - H));
    Ok(built)
}

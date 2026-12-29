//! Dyer (#1749), human, Medium NPC, 25 mm base: thigh-deep in the vat she treads the cloth and hauls it out hand over hand. In
//! the smaller pit the workshop cat has just found out that dye is wet.
use crate::bases::Stones;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::desert_folk::{sash, Headcloth};
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::rustic::{arm, Hold};
use crate::kits::temple_folk::{bare_leg, paved, PAVE};
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;

/// A round pit with a raised rim: middle, outer radius, width of the rim, its height and the level of the dye.
struct Pit {
    x: f64,
    y: f64,
    r: f64,
    rim: f64,
    top: f64,
    dye: f64,
}
const VAT: Pit = Pit { x: 0.8, y: 1.8, r: 5.4, rim: 1.1, top: 4.9, dye: 4.1 };
const SMALL: Pit = Pit { x: -5.5, y: -5.6, r: 3.3, rim: 0.95, top: 3.3, dye: 2.5 };

// ---------------------------------------------------------------- frames

/// As she stands: -Y ahead of her, x > 0 her left. z counts from her soles, which the dye hides: they lie lower than the ground.
fn stand() -> Local {
    Local(at(2.5, 2.7, PAVE - 1.6), rot(0.0, 0.0, -12.0), 1.0)
}
/// Trunk, leaning back against the weight, turned toward the cloth.
fn trunk() -> Local {
    let b = stand();
    Local(b.p(0.0, 0.2, 8.6), b.r * rot(-3.0, 5.0, -12.0), 1.0)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.45, 10.75), stand().r * rot(6.0, 6.0, -8.0), 0.95)
}
fn shoulder(s: f64) -> V3 {
    trunk().p(2.15 * s, 0.1, 6.6)
}

/// Where her hands hold the cloth, the right one above.
fn holds() -> [V3; 2] {
    [at(-2.4, -1.2, 16.6), at(-1.2, -1.5, 11.8)]
}

type Cloth = Gown<fn(f64, f64) -> f64>;

/// The wet cloth: gathered in both hands, spreading in heavy folds down into the vat.
fn wet_cloth() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        // no folds where the hands are
        let near = |c: f64| 1.0 - (-(z - c) * (z - c) / 1.6).exp();
        0.17 * near(11.8) * near(16.6) * (6.0 * a + 0.35 * z).cos() * (1.2 - 0.03 * z)
    }
    let [a, b] = holds().map(|p| p - UP * H);
    let g = GRIP;
    let rows = vec![
        [VAT.dye - 0.6, 2.1, 1.5, -0.7, -0.1],
        [6.6, 1.75, 1.25, -0.8, -0.6],
        [9.4, 1.1, 0.95, -1.05, -1.2],
        [b[2], g, g, b[0], b[1]],
        [14.2, 0.98, 0.85, -1.8, -1.45],
        [a[2], g, g, a[0], a[1]],
        [17.8, 0.9, 0.85, a[0] - 0.1, a[1]],
        [18.5, 0.7, 0.65, a[0] - 0.2, a[1]],
    ];
    Gown { rows, folds, frame: Local(at(0.0, 0.0, 0.0), M3::ID, 1.0) }
}
const GRIP: f64 = 0.62;

// ---------------------------------------------------------------- base

/// The pit with its coping of set stones and rings on the dye round the points `stir`.
fn pit(cfg: &Cfg, p: &Pit, stir: &[V3], seed: u64) -> Vec<Op> {
    let c = at(p.x, p.y, 0.0);
    let (r, top, rim) = (p.r, p.top, p.rim);
    let wall = Stones::new(2.1, seed, 0.45, 0.22);
    let n = (TAU * r / 2.6).round();
    let joint = cfg.pick(0.16, 0.13);
    let body = move |q: V3| {
        let d = q - c;
        let (l, a) = (d[0].hypot(d[1]), d[1].atan2(d[0]));
        // the coping overhangs a little; radial joints cut it into blocks
        let cope = d[2] > top - 1.0;
        let gap = (0.5 * n * a).sin().abs() * 2.0 * l / n;
        let side = if cope { l - r + joint * (1.0 - gap / 0.22).max(0.0) } else { l - r + 0.35 - wall.at(a * r, d[2]) };
        let roof = d[2] - top + if cope { joint * (1.0 - gap / 0.22).max(0.0) } else { 0.0 };
        smax(side, roof, 0.35) * 0.75
    };
    let e = v(r + 0.3, r + 0.3, 0.0);
    let mut o = vec![
        add(Func(body, c - e - UP * 0.4, c + e + UP * (top + 0.1)), 0.05),
        sub(Disc(c + UP * p.dye, c + UP * (top + 3.0), r - rim, 0.12), 0.1),
    ];
    // rings on the dye: shallow furrows that end at the wall
    let dye = c + UP * p.dye;
    for s in stir {
        for k in 0..cfg.choose(3, 2) {
            let k = f64::from(k);
            let ring = 1.35 + 0.85 * k;
            let m = v(s[0], s[1], dye[2]);
            let arcs: Vec<V3> = linspace(0.0, TAU, 49).map(|a| m + v(a.cos(), a.sin(), 0.0) * ring).collect();
            let inside = |q: &V3| (*q - dye).len() < r - rim - 0.35;
            for w in arcs.windows(2).filter(|w| inside(&w[0]) && inside(&w[1])) {
                o.push(sub(Cone(w[0], w[1], 0.2, 0.2), 0.08));
            }
        }
    }
    o
}

/// Yarn hung up to dry: a loop of many threads over the line at p, tied in the middle.
fn hank(cfg: &Cfg, p: V3, along: V3, len: f64, w: f64) -> Vec<Op> {
    let l = Local(p, M3([along, UP.cross(along).unit(), UP]), 1.0);
    let th = cfg.pick(0.62, 0.72);
    let mut o = vec![
        add(union![0.4; l.cone([0.0, 0.0, -0.1], [0.0, 0.0, -0.5 * len], 0.72, 0.6), l.ell([0.0, 0.0, -0.78 * len], [w, th, 0.3 * len])], 0.08),
        add(l.ell([0.0, 0.0, 0.1], [0.8 * w, th + 0.12, 0.62]), 0.08),
        add(hoop(p - UP * (0.42 * len), UP, 0.66, cfg.pick(0.28, 0.4)), 0.05),
    ];
    for s in [-1.0, 1.0] {
        for x in cfg.choose(vec![-0.55, -0.18, 0.18, 0.55], vec![-0.3, 0.3]) {
            let y = s * th;
            let thread = [[0.8 * x, 0.95 * y, -0.52 * len], [1.15 * w * x, y, -0.78 * len], [0.7 * w * x, 0.7 * y, -1.02 * len]];
            o.push(sub(l.tube(&thread, &[cfg.pick(0.1, 0.16)]), 0.05));
        }
    }
    // a drop at the lower end
    o.push(add(Cone(p - UP * (1.0 * len), p - UP * (1.06 * len + 0.35), 0.5, cfg.pick(0.3, 0.42)), 0.1));
    o
}

/// Two posts, the line between them with four hanks, and the stirring pole that leans on it.
fn drying_line(cfg: &Cfg) -> Vec<Op> {
    let (a, b) = (at(-7.6, 6.7, 0.0), at(8.5, 5.9, 0.0));
    let top = 17.4;
    let mut o = Vec::new();
    for (i, p) in [a, b].into_iter().enumerate() {
        o.push(add(Cone(p, p + UP * (top + 0.7), 0.85, 0.66), 0.12));
        o.push(add(Disc(p, p + UP * 1.1, 1.25, 0.25), 0.12)); // packed foot
        let x = if i == 0 { 1.0 } else { -1.0 };
        // stub of a branch that holds the line
        o.push(add(Cone(p + UP * (top - 0.7), p + v(-0.9 * x, 0.0, top + 0.5), 0.55, 0.48), 0.12));
        o.push(add(hoop(p + UP * (top - 0.1), UP, 0.72, cfg.pick(0.32, 0.44)), 0.05));
    }
    let on = |t: f64| mix(a, b, t) + UP * (top - 3.2 * t * (1.0 - t));
    let line: Vec<V3> = linspace(0.0, 1.0, 13).map(on).collect();
    o.push(add(curve(&line, &[cfg.pick(0.44, 0.55)]), 0.06));
    let along = (b - a).unit();
    for (t, len, w) in [(0.13, 5.6, 1.0), (0.3, 4.6, 0.95), (0.74, 5.8, 1.05), (0.9, 4.4, 0.9)] {
        o.extend(hank(cfg, on(t), along, len, w));
    }
    // the pole: its blade in the vat, its upper end over the line
    let r = cfg.pick(0.5, 0.58);
    let q = on(0.4) - v(0.0, 0.75, 0.0);
    let foot = at(-1.6, 4.2, VAT.dye - 0.8);
    let d = (q - foot).unit();
    o.push(add(Cone(foot, q + d * 2.6, r, r), 0.08));
    o.push(add(Sphere(q + d * 2.7, r + 0.14), 0.08));
    o.push(add(Ellipsoid(foot + d * 1.0, v(0.95, 0.45, 1.7), basis(d, v(-0.3, -1.0, 0.0))), 0.1));
    o.push(add(Sphere(q + v(0.0, 0.35, 0.0), 0.5), 0.1)); // tied to the line
    o
}

/// Her sandals, set side by side, two bowls of pigment and the folded cloths that wait.
fn floor(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let l = Local(at(1.0, -7.6, PAVE), rot(0.0, 0.0, 14.0), 1.0);
    for s in [-1.0, 1.0] {
        let k = Local(l.p(0.95 * s, 0.25 * s, 0.0), l.r * rot(0.0, 0.0, 7.0 * s), 1.0);
        o.push(add(k.ell([0.0, -0.75, 0.15], [0.76, 1.1, 0.42]), 0.05));
        o.push(add(k.ell([0.0, 0.75, 0.15], [0.62, 0.95, 0.42]), 0.12));
        let r = cfg.pick(0.27, 0.42);
        o.push(add(k.tube(&[[-0.72, -0.35, 0.3], [-0.4, -0.7, 0.85], [0.4, -0.7, 0.85], [0.72, -0.35, 0.3]], &[r]), 0.05));
        if !cfg.fdm {
            o.push(add(k.tube(&[[0.0, -1.35, 0.45], [0.0, -0.7, 0.95]], &[0.26]), 0.05));
        }
    }
    for (i, (x, y, r)) in [(8.6, -1.6, 1.45), (6.6, -4.0, 1.25)].into_iter().enumerate() {
        let k = Local(at(x, y, PAVE - 0.1), M3::ID, 1.0);
        o.push(add(k.disc([0.0, 0.0, 0.0], [0.0, 0.0, 1.5], 0.62 * r, r, 0.12), 0.08));
        o.push(add(hoop(k.p(0.0, 0.0, 1.45), UP, r - 0.12, cfg.pick(0.28, 0.4)), 0.05));
        o.push(sub(k.disc([0.0, 0.0, 1.1], [0.0, 0.0, 2.4], r - 0.42, r - 0.3, 0.08), 0.05));
        // powder in one, lumps in the other
        if i == 0 {
            o.push(add(k.cone([0.0, 0.0, 0.7], [0.1, 0.0, 1.95], 0.9, 0.35), 0.05));
        } else {
            for (x, y, r) in [(-0.35, -0.2, 0.52), (0.38, 0.05, 0.48), (-0.05, 0.42, 0.45)] {
                o.push(add(boulder(k.p(x, y, 1.35), V3::splat(r), M3::ID, 1749 + (100.0 * r) as u64), 0.03));
            }
        }
    }
    let k = Local(at(5.0, -7.6, PAVE), rot(0.0, 0.0, 31.0), 1.0);
    for (i, (w, turn)) in [(1.85, 0.0), (1.75, 5.0), (1.8, -4.0)].into_iter().enumerate() {
        let z = 0.45 + 0.95 * i as f64;
        let m = Local(k.p(0.0, 0.0, z), k.r * rot(0.0, 0.0, turn), 1.0);
        o.push(add(m.cuboid([0.0, 0.0, 0.0], [w, 1.25, 0.52], 0.4), 0.02));
        if !cfg.fdm {
            // the layers of the fold, on the front and at the sides
            for dz in [-0.14, 0.17] {
                o.push(sub(m.tube(&[[-w, 0.8, dz], [-w - 0.02, -0.9, dz], [-w + 0.4, -1.27, dz], [w - 0.4, -1.27, dz], [w + 0.02, -0.9, dz], [w, 0.8, dz]], &[0.09]), 0.04));
            }
        }
    }
    o
}

/// The cat, forepaws and chin over the rim of the small pit, soaked and not amused.
fn cat(cfg: &Cfg) -> Vec<Op> {
    let turn = rot(0.0, 0.0, 16.0);
    let c = at(SMALL.x, SMALL.y, SMALL.top);
    let l = Local(c + turn * v(0.0, -1.35, 1.55), turn * rot(-4.0, 6.0, 0.0), 1.12);
    let b = Local(c, turn, 1.0);
    let mut o = vec![
        // the back, going down into the dye
        add(b.tube(&[[0.0, -1.0, 1.0], [0.0, -0.1, 0.5], [0.0, 0.9, -0.6], [0.0, 1.2, -1.4]], &[0.8, 0.95, 1.05, 1.0]), 0.2),
        add(l.ell([0.0, 0.0, 0.0], [1.12, 1.0, 0.95]), 0.2),
        add(l.ell([0.0, -0.82, -0.34], [0.6, 0.46, 0.4]), 0.14),
        add(l.sphere([0.0, -1.24, -0.16], cfg.pick(0.17, 0.27)), 0.05),
        // tail straight up out of the dye, thin with wet
        add(b.tube(&[[0.5, 1.9, -1.0], [0.75, 2.0, 0.6], [0.95, 1.9, 2.2], [0.5, 1.75, 3.1]], &[0.5, 0.46, 0.44, cfg.pick(0.4, 0.5)]), 0.12),
    ];
    for s in [-1.0, 1.0] {
        // ears laid flat to the sides
        o.push(add(l.cone([s * 0.72, 0.15, 0.55], [s * 1.5, 0.35, 0.72], 0.48, cfg.pick(0.26, 0.46)), 0.1));
        o.push(add(l.cone([s * 0.7, -0.2, -0.35], [s * 1.35, 0.0, -0.75], 0.4, cfg.pick(0.24, 0.42)), 0.12)); // wet ruff
        if !cfg.fdm {
            // wide eyes under level lids
            o.push(add(l.sphere([s * 0.46, -0.78, 0.16], 0.3), 0.03));
            o.push(sub(l.sphere([s * 0.45, -1.09, 0.15], 0.13), 0.02));
            o.push(add(l.cone([s * 0.16, -1.0, 0.36], [s * 0.78, -0.78, 0.46], 0.13, 0.12), 0.03));
            o.push(sub(l.tube(&[[0.0, -1.3, -0.4], [s * 0.2, -1.24, -0.52], [s * 0.42, -1.08, -0.6]], &[0.07]), 0.03));
        }
        // forelegs over the rim, claws out
        let x = 1.05 * s;
        o.push(add(b.tube(&[[0.7 * s, -0.7, 0.7], [x, -1.9, 0.62], [x, -3.05, 0.4], [x + 0.1 * s, -3.55, -0.3]], &[0.6, 0.52, 0.52, 0.5]), 0.12));
        for k in [-0.28, 0.0, 0.28] {
            let r = cfg.pick(0.24, 0.32);
            o.push(add(b.cone([x + 0.1 * s + k, -3.65, -0.35], [x + 0.1 * s + 1.15 * k, -3.72, -0.85], r, r), 0.05));
        }
        // drops that run down the wall
        o.push(add(b.tube(&[[x, -3.5, -0.9], [x + 0.1 * s, -3.4, -1.7], [x + 0.05 * s, -3.4, -2.2]], &[cfg.pick(0.28, 0.42), cfg.pick(0.28, 0.42), 0.44]), 0.08));
    }
    o
}

// ---------------------------------------------------------------- the woman

/// Her tunic: knotted up over the thighs.
fn tunic() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.17 * ((1.6 - z) / 2.5).clamp(0.0, 1.0) * (7.0 * a + 0.9).cos() + 0.05 * ((z - 2.0) / 2.0).clamp(0.0, 1.0) * (5.0 * a + z).cos()
    }
    let rows = vec![
        [-1.9, 2.75, 2.45, 0.0, -0.15],
        [-0.2, 2.6, 2.25, 0.0, -0.05],
        [2.6, 2.05, 1.7, 0.0, 0.0],
        [4.8, 2.3, 1.85, 0.0, -0.1],
        [6.4, 2.4, 1.55, 0.0, 0.1],
        [7.6, 1.7, 1.2, 0.0, 0.2],
        [8.4, 1.05, 1.0, 0.0, 0.1],
    ];
    Gown { rows, folds, frame: trunk() }
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l, g) = (stand(), trunk(), head_frame(), tunic());
    let back = b.dir(0.0, 1.0, 0.0);
    let mut o = Vec::new();
    // the right leg bears her, the left knee comes up out of the dye
    o.extend(bare_leg([b.p(-1.15, 0.1, 8.0), b.p(-1.4, -0.4, 4.6), b.p(-1.4, 0.2, 1.8)], back, 1.0));
    o.extend(bare_leg([b.p(1.15, 0.0, 8.0), b.p(1.7, -3.5, 7.7), b.p(1.5, -2.4, 3.9)], back, 1.0));
    o.push(add(Cone(b.p(1.15, 0.0, 8.0), b.p(1.5, -2.0, 8.0), 2.0, 1.75), 0.3)); // cloth over the raised thigh
    // edge of the tunic, drawn together in a knot at her left hip
    o.push(add(g.band(0.0, 360.0, -1.65, 0.0, cfg.pick(0.34, 0.46)), 0.1));
    let (k, n) = g.on(62.0, -0.9, 0.45);
    o.push(add(Ellipsoid(k, v(0.85, 0.7, 0.75), basis(UP, n)), 0.15));
    for (a, z) in [(44.0, -3.4), (70.0, -3.7)] {
        o.push(add(curve(&[k, mix(k, g.on(a, -1.9, 0.5).0, 0.6), g.on(a, -1.9, 0.45).0 + UP * (z + 1.9)], &[0.5, 0.6, cfg.pick(0.5, 0.56)]), 0.1));
    }
    for (a, z) in [(20.0, 0.3), (40.0, 0.7), (88.0, 0.6), (108.0, 0.2)] {
        // creases that run to the knot
        o.push(sub(curve(&[k + n * 0.1, g.on(0.5 * (a + 62.0), 0.5 * (z - 0.9), 0.05).0, g.on(a, z, 0.05).0], &[0.2, 0.17, 0.1]), 0.12));
    }
    o.extend(sash(cfg, &g, 1.6, 2.6, -150.0, 2.6));
    o.push(add(Cone(t.p(0.0, 0.15, 7.5), l.p(0.0, 0.4, -1.2), 1.02, 0.95), 0.25));
    for x in [-1.0, 1.0] {
        o.push(add(t.ell([0.85 * x, -1.2, 5.1], [1.05, 0.95, 1.05]), 0.5));
    }
    // neckline
    let neck: Vec<(f64, f64)> = linspace(-120.0, 120.0, 13).map(|a: f64| (a, 7.75 - 0.75 * a.to_radians().cos().max(0.0))).collect();
    o.push(add(curve(&g.line(&neck, 0.05), &[cfg.pick(0.28, 0.42)]), 0.06));
    o.push(add(g, 0.2));
    o
}

/// Both hands on the cloth; the forearms are stained up to a tide line.
fn hauling(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let g = wet_cloth();
    let mut o = Vec::new();
    // water that runs off its lower part
    for (a, z0, z1) in [(-60.0, 9.0, 6.6), (-18.0, 8.4, 5.4), (30.0, 9.6, 6.9), (75.0, 8.0, 5.6)] {
        o.push(add(curve(&g.line(&[(a, z0), (a + 3.0, 0.5 * (z0 + z1)), (a, z1)], 0.12), &[0.2, cfg.pick(0.28, 0.4), 0.42]), 0.12));
    }
    o.push(add(g, 0.12));
    // the end that has come over the upper hand hangs down on the outside
    let [h, low] = holds();
    let end = [h + UP * 1.5, h + v(-0.9, -0.1, 1.7), h + v(-2.0, -0.2, 0.7), h + v(-2.3, -0.2, -1.4), h + v(-2.2, -0.3, -3.6)];
    o.push(add(curve(&end, &[0.75, 0.8, 0.85, 1.0, 1.15]), 0.2));
    for y in [-0.75, 0.75] {
        let q = end.map(|p| p + v(-0.35, 0.9 * y, 0.0));
        o.push(sub(curve(&q[2..], &[0.12, 0.26, 0.34]), 0.15));
    }
    o.push(add(Cone(end[4] - UP * 0.6, end[4] - UP * 1.9, 0.62, cfg.pick(0.32, 0.45)), 0.2));
    let axis = (h - low).unit();
    for (s, c, pole) in [(-1.0, h, b.dir(-0.8, 0.7, -0.4)), (1.0, low, b.dir(0.8, -0.1, -1.0))] {
        let sh = shoulder(s);
        let hold = Hold { c, axis, rh: GRIP, out: sh - c, thumb: 1.0 };
        let (p, e, w) = arm(cfg, sh, hold, pole, 1.02, 1.05);
        o.extend(p);
        // tide line of the dye below the elbow, with runs back toward it
        let d = (w - e).unit();
        let m = basis(d, UP);
        let q = mix(e, w, 0.3);
        o.push(add(hoop(q, d, 0.86, cfg.pick(0.24, 0.36)), 0.1));
        for a in round(cfg.choose(5, 3), 0.4) {
            let out = m.0[0] * a.sin() + m.0[1] * a.cos();
            let r = cfg.pick(0.24, 0.36);
            o.push(add(Cone(q + out * 0.84, q + out * 0.88 - d * 0.75, r, r), 0.08));
        }
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let who = Woman {
        look: (-0.08, -0.06),
        brows: [0.1, 0.06],
        nose: (0.55, 0.31),
        broad: 1.05,
        // lips pressed together with the effort, one corner up
        mouth: [[-0.62, -1.96, -1.14], [-0.22, -2.12, -1.33], [0.22, -2.12, -1.35], [0.58, -1.97, -1.33]],
    };
    let mut o = woman(cfg, &l, &who);
    let h = Headcloth::woman(l);
    o.extend(h.ops(cfg));
    // ends of the cloth at the nape
    let k = h.rim(180.0, 0.4);
    for x in [-0.75, 0.6] {
        o.push(add(curve(&[k, k + l.r * v(0.6 * x, 0.55, -0.7), k + l.r * v(x, 0.35, -2.2)], &[0.46, 0.56, cfg.pick(0.5, 0.56)]), 0.08));
    }
    // hoops in the ears
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.95, -0.15, -0.55], [0.34, 0.45, 0.62]), 0.1));
        o.push(add(hoop(l.p(s * 2.05, -0.2, -1.5), l.dir(0.25 * s, 1.0, 0.0), 0.62, cfg.pick(0.3, 0.38)), 0.06));
    }
    // a thumbprint of dye on the cheek
    if !cfg.fdm {
        o.push(add(l.ell([1.12, -1.85, -0.85], [0.26, 0.16, 0.36]), 0.04));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let b = stand();
    let mut ops = vec![paved(cfg, DIAM, 3.8, 1749)];
    let c = at(SMALL.x, SMALL.y, 0.0);
    ops.extend(pit(cfg, &VAT, &[b.p(-1.4, 0.0, 0.0), b.p(1.5, -2.6, 0.0), at(-0.7, -0.1, 0.0)], 1750));
    ops.extend(pit(cfg, &SMALL, &[c + v(0.0, 0.7, 0.0)], 1751));
    ops.extend(drying_line(cfg));
    ops.extend(floor(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(hauling(cfg));
    ops.extend(cat(cfg));
    // splashes over the coping
    for (i, a) in linspace(-1.9, -0.7, 4).enumerate() {
        let r = VAT.r - 0.55 + 0.25 * (i % 2) as f64;
        let q = at(VAT.x + r * a.cos(), VAT.y + r * a.sin(), VAT.top);
        ops.push(add(Ellipsoid(q, v(0.6, 0.45, cfg.pick(0.24, 0.32)), rot(0.0, 0.0, 40.0 * i as f64)), 0.12));
    }
    let l = head_frame();
    let crown = l.p(0.0, 0.5, 2.65)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}

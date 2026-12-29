//! Nomad Chieftain (#1754), human, Medium NPC, 25 mm base: she pours tea from as high as her arm goes, looks the guest in the eye
//! instead of at the glass, and spills nothing: peace, if you like. The sword lies within reach of her other hand. A desert
//! mouse has accepted already and sits on the tray with the sugar.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::desert_folk::{bracelets, Headcloth};
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::kits::forest_folk::*;
use crate::kits::rustic::Hold;
use crate::noise::Noise2;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Height of the rug over the base top.
const RUG: f64 = 0.95;
/// The rug: half its width and length, and its turn.
const HALF: (f64, f64) = (7.6, 8.4);
const TURN: f64 = 8.0;
/// Middle of her pelvis.
const SEAT: V3 = v(-0.3, 3.3, H + RUG + 3.0);
/// The glass that is being filled.
const GLASS: V3 = v(-4.0, -6.0, H + RUG + 0.55);
/// Height of the spout over the base top.
const SPOUT: f64 = 13.9;

fn body() -> Body {
    Body::sitting(SEAT, rot(0.0, 0.0, 4.0), rot(5.0, 3.0, -6.0), rot(3.0, -4.0, 6.0), 0.93)
}
/// The pot: -y toward its spout, tipped so that the spout is the lowest point of its mouth.
fn pot() -> Local {
    let m = rot(0.0, 0.0, 20.0) * rot(34.0, 0.0, 0.0);
    // the tip of the spout is straight over the glass
    Local(v(GLASS[0], GLASS[1], H + SPOUT) - m * SPOUT_TIP, m, 1.0)
}
const SPOUT_TIP: V3 = v(0.0, -3.3, 0.95);
/// Middle of the handle.
const HANDLE: [f64; 3] = [0.0, 2.65, 0.35];

/// Sand, and the rug on it with its border, lozenges and fringe.
fn floor(cfg: &Cfg) -> Vec<Op> {
    let (big, bend) = (Noise2::new(3.6, 1754), Noise2::new(2.2, 1755));
    let (s, c) = TURN.to_radians().sin_cos();
    let w = cfg.pick(0.15, 0.24);
    let (a, b) = HALF;
    let relief = move |x: f64, y: f64| {
        let (u, t) = (x * c + y * s, y * c - x * s);
        let bump = 0.12 * big.at(x, y);
        let d = (u.abs() - a).max(t.abs() - b);
        let ripple = ((u + 0.5 * bend.at(x, y)) / 1.3).rem_euclid(1.0);
        let sand = 0.42 + bump + 0.1 * if ripple < 0.7 { 2.0 * ripple / 0.7 - 1.0 } else { 1.0 - 2.0 * (ripple - 0.7) / 0.3 };
        if d > 0.12 {
            return sand;
        }
        // pattern: two lines of border, triangles between them, lozenges in the field
        let line = (d + 0.55).abs().min((d + 1.9).abs());
        let tri = {
            let along = if u.abs() - a > t.abs() - b { t } else { u };
            let k = (along / 1.35).rem_euclid(1.0);
            ((d + 0.75).abs() - 1.0 * (1.0 - (2.0 * k - 1.0).abs())).abs()
        };
        let mut g = line;
        if d > -1.9 {
            g = g.min(if d < -0.55 { tri + 0.03 } else { 9.0 });
        } else {
            let q = |p: f64, n: f64| ((p / n).rem_euclid(1.0) - 0.5).abs() * n;
            let e = (q(u, 3.6) + q(t, 3.6)).abs();
            g = g.min((e - 1.8).abs() / 1.414).min((e - 0.85).abs() / 1.414);
        }
        let edge = (-(d - 0.12) / 0.2).clamp(0.0, 1.0);
        sand + (RUG + bump - 0.15 * (1.0 - (g / w).powi(2)).max(0.0) - sand) * edge
    };
    let mut o = vec![ground(base_dims(DIAM).2, 1.5, relief)];
    let l = Local(at(0.0, 0.0, 0.0), rot(0.0, 0.0, TURN), 1.0);
    for x in linspace(-a + 0.4, a - 0.4, cfg.choose(17, 11)) {
        for e in [-1.0, 1.0] {
            let k = 0.35 * (x * 3.1).sin();
            if x.hypot(b + 1.4) > 10.7 {
                continue;
            }
            o.push(add(curve(&[l.p(x, e * (b - 0.2), RUG - 0.2), l.p(x + 0.5 * k, e * (b + 0.6), 0.75), l.p(x + k, e * (b + 1.4), 0.5)], &[cfg.pick(0.32, 0.45)]), 0.06));
        }
    }
    o
}

/// Cushion, plump, with corded edges and tassels at the corners.
fn cushion(cfg: &Cfg, l: &Local, e: [f64; 3]) -> Vec<Op> {
    let mut o = vec![add(union![0.8; l.ell([0.0, 0.0, 0.0], [1.12 * e[0], 1.12 * e[1], e[2]]), l.cuboid([0.0, 0.0, 0.0], [e[0], e[1], 0.42 * e[2]], 0.3 * e[2])], 0.05)];
    let p = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for i in 0..4 {
        let (a, b) = (p[i], p[(i + 1) % 4]);
        let q = |t: (f64, f64), k: f64| l.p(t.0 * e[0] * k, t.1 * e[1] * k, 0.0);
        o.push(add(curve(&[q(a, 1.0), q((0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1)), 1.06), q(b, 1.0)], &[cfg.pick(0.32, 0.45)]), 0.08));
        o.push(add(Sphere(q(a, 1.03), cfg.pick(0.46, 0.55)), 0.06));
        o.push(add(Cone(q(a, 1.05), q(a, 1.05) + v(0.0, 0.0, -0.95) + l.dir(0.4 * a.0, 0.4 * a.1, 0.0), 0.36, 0.5), 0.06));
    }
    o
}

/// Tray with three glasses, sugar, and the mouse; the jet of tea stands in one glass.
fn tray(cfg: &Cfg) -> Vec<Op> {
    let c = at(-2.6, -6.9, RUG - 0.05);
    let l = Local(c, M3::ID, 1.0);
    let mut o = vec![add(l.disc([0.0, 0.0, -0.2], [0.0, 0.0, 0.45], 2.75, 2.75, 0.12), 0.05), add(hoop(l.p(0.0, 0.0, 0.5), UP, 2.7, cfg.pick(0.32, 0.44)), 0.05)];
    let glass: &'static [(f64, f64)] = if cfg.fdm { &[(0.0, 0.72), (0.5, 0.62), (1.0, 0.72), (2.0, 0.85)] } else { &[(0.0, 0.66), (0.25, 0.64), (0.6, 0.52), (1.0, 0.62), (2.0, 0.8)] };
    for q in [GLASS, l.p(1.0, -1.5, 0.45), l.p(-0.8, -1.5, 0.45)] {
        let k = Local(q - UP * 0.12, M3::ID, 1.0);
        o.push(add(turned(k, glass), 0.04));
        o.push(add(hoop(k.p(0.0, 0.0, 1.95), UP, cfg.pick(0.68, 0.72), cfg.pick(0.24, 0.34)), 0.04));
        o.push(sub(k.disc([0.0, 0.0, 1.6], [0.0, 0.0, 2.6], 0.46, 0.46, 0.06), 0.03));
    }
    // the tea: a jet as thick as the printer needs, a crown of drops where it lands
    let r = cfg.pick(0.36, 0.5);
    let top = v(GLASS[0], GLASS[1], H + SPOUT);
    o.push(add(Cone(GLASS + UP * 0.9, top, r + 0.04, r), 0.08));
    for a in round(cfg.choose(5, 3), 0.4) {
        let e = v(a.cos(), a.sin(), 0.0);
        o.push(add(Cone(GLASS + UP * 1.7 + e * 0.25, GLASS + UP * 2.25 + e * 0.5, cfg.pick(0.27, 0.42), cfg.pick(0.24, 0.4)), 0.06));
    }
    // sugar
    for (x, y, z, turn) in [(1.4, 1.5, 0.75, 10.0), (0.45, 1.6, 0.75, 40.0)] {
        o.push(add(Cuboid(l.p(x, y, z), v(0.45, 0.45, 0.42), 0.08, rot(0.0, 0.0, turn)), 0.04));
    }
    o.extend(mouse(cfg, &Local(l.p(1.95, 0.15, 0.48), rot(0.0, 0.0, 42.0), 0.95), &[[0.0, 0.7, 0.35], [0.7, 1.4, 0.1], [1.7, 1.3, -0.35], [2.2, 0.4, -0.3]]));
    o
}

/// The pot: ribbed belly, long curved spout, lid held by a chain, foot ring.
fn teapot(cfg: &Cfg) -> Vec<Op> {
    let l = pot();
    let mut o = vec![add(turned(l, &[(-1.95, 0.95), (-1.6, 0.85), (-1.1, 1.3), (-0.2, 1.72), (0.6, 1.5), (1.2, 0.95), (1.6, 0.8), (1.9, 1.0), (2.15, 0.95), (2.7, 0.45), (3.2, 0.3)]), 0.06)];
    o.push(add(l.sphere([0.0, 0.0, 3.35], 0.46), 0.06));
    o.push(add(hoop(l.p(0.0, 0.0, 1.9), l.dir(0.0, 0.0, 1.0), 0.95, cfg.pick(0.27, 0.4)), 0.05));
    for a in round(cfg.choose(12, 8), 0.0) {
        let q = |r: f64, z: f64| [r * a.cos(), r * a.sin(), z];
        o.push(sub(l.tube(&[q(1.42, -1.0), q(1.8, -0.2), q(1.58, 0.6)], &[cfg.pick(0.12, 0.18)]), 0.06));
    }
    let tip = [SPOUT_TIP[0], SPOUT_TIP[1], SPOUT_TIP[2]];
    o.push(add(l.tube(&[[0.0, -1.1, -0.7], [0.0, -2.1, -0.55], [0.0, -2.5, 0.4], [0.0, -2.8, 1.1], tip], &[0.72, 0.6, 0.46, 0.42, cfg.pick(0.4, 0.5)]), 0.1));
    // handle
    let h = HANDLE;
    o.push(add(l.tube(&[[0.0, 0.8, 1.6], [0.0, 1.9, 2.0], [0.0, h[1], 1.4], h, [0.0, 2.4, -0.6], [0.0, 1.5, -0.7]], &[cfg.pick(0.42, 0.52)]), 0.08));
    o
}

fn mantle() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.2 * ((14.5 - z) / 6.0).clamp(0.0, 1.0) * (6.0 * a).cos()
    }
    let rows = vec![[6.9, 3.9, 3.2, 0.0, 0.8], [10.0, 3.2, 2.6, 0.0, 0.6], [13.2, 2.95, 2.25, 0.0, 0.45], [15.3, 2.75, 1.85, 0.0, 0.3], [16.4, 1.9, 1.5, 0.0, 0.3], [17.1, 1.5, 1.4, 0.0, 0.2]];
    Gown { rows, folds, frame: body().trunk }
}

/// Crossed legs in wide trousers under the skirts of the robe, one slipper showing.
fn legs(cfg: &Cfg) -> Vec<Op> {
    let b = body().stand;
    let z = 9.3 - 3.0; // the rug, in her frame
    let mut o = vec![add(b.ell([0.0, 0.2, 9.1], [2.7, 2.3, 1.9]), 0.2)];
    for s in [-1.0, 1.0] {
        let knee = [s * 4.55, -2.3, z + 1.65];
        o.push(add(union![0.7; b.cone([s * 1.2, 0.1, 9.0], knee, 1.85, 1.45), b.cone(knee, [s * -0.9, -4.2 - 0.35 * s, z + 1.25 + 0.4 * s], 1.4, 1.05)], 0.45));
        // folds from the knee
        for (dy, dz) in [(0.0, 1.45), (-1.0, 1.0)] {
            o.push(sub(b.tube(&[[s * 4.3, -2.0 + dy, z + 1.7 + dz], [s * 2.8, -1.8 + 1.3 * dy, z + 2.0 + dz], [s * 1.3, -1.4 + 1.6 * dy, z + 2.1 + dz]], &[0.12, cfg.pick(0.22, 0.28), 0.12]), 0.2));
        }
    }
    // slippers with turned-up toes: the left foot lies on the right shin
    for (x, y, h, s) in [(-2.3, -4.75, 1.95, -1.0), (2.2, -4.0, 0.7, 1.0)] {
        let q = |a: f64, c: f64, d: f64| [x + s * a, y - c, z + h + d];
        o.push(add(b.tube(&[q(-0.8, 0.0, 0.0), q(0.6, 0.15, -0.05), q(1.6, 0.35, -0.1), q(2.2, 0.45, 0.45)], &[0.78, 0.8, 0.55, cfg.pick(0.3, 0.45)]), 0.1));
        o.push(add(b.tube(&[q(-0.35, -0.7, 0.35), q(-0.25, 0.1, 0.78), q(-0.15, 0.8, 0.3)], &[cfg.pick(0.27, 0.42)]), 0.06));
    }
    // edge of the robe over the lap
    let hem = [[-4.9, -1.2, z + 2.2], [-3.2, -2.9, z + 2.95], [0.0, -2.6, z + 2.7], [3.2, -2.9, z + 2.95], [4.9, -1.2, z + 2.2]];
    o.push(add(b.tube(&hem, &[cfg.pick(0.38, 0.5)]), 0.15));
    o.push(add(b.ell([0.0, -1.6, z + 1.5], [3.2, 2.4, 1.3]), 0.6));
    o
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let g = b.jerkin(0.87, 0.08);
    let mut late = Vec::new();
    for z in cfg.choose(vec![9.4, 10.0, 10.6], vec![9.5, 10.4]) {
        late.push(add(g.band(-180.0, 180.0, z, 0.1, cfg.pick(0.34, 0.46)), 0.06));
    }
    // silver: a row of coins, a large cross-shaped pendant with drops
    for a in linspace(-58.0, 58.0, cfg.choose(9, 6)) {
        let z = 15.6 - 1.1 * a.to_radians().cos();
        let (p, n) = g.on(a, z, 0.12);
        let r = cfg.pick(0.42, 0.55);
        late.push(add(Ellipsoid(p, v(r, r, 0.3), basis(n, UP)), 0.04));
    }
    let (p, n) = g.on(0.0, 12.9, 0.22);
    let m = basis(n, UP);
    for k in [0.0, 90.0] {
        late.push(add(Cuboid(p, v(0.85, 0.32, 0.34), 0.08, m * rot(0.0, 0.0, 45.0 + k)), 0.04));
    }
    late.push(add(Sphere(p + n * 0.2, 0.42), 0.04));
    late.push(add(hoop(p + UP * 0.95, n, 0.36, cfg.pick(0.24, 0.36)), 0.05));
    for x in [-0.55, 0.0, 0.55] {
        late.push(add(Cone(p + m * v(x, -0.5, 0.0), p + m * v(1.15 * x, -1.45 + 0.4 * x.abs(), 0.0), cfg.pick(0.24, 0.38), cfg.pick(0.3, 0.44)), 0.04));
    }
    late.push(add(curve(&[g.on(-44.0, 16.3, 0.1).0, g.on(-16.0, 14.8, 0.15).0, p + UP * 1.2], &[cfg.pick(0.24, 0.4)]), 0.05));
    late.push(add(curve(&[g.on(44.0, 16.3, 0.1).0, g.on(16.0, 14.8, 0.15).0, p + UP * 1.2], &[cfg.pick(0.24, 0.4)]), 0.05));
    let mut o = vec![add(g, 0.2), b.neck(0.86)];
    o.extend(cloak(cfg, mantle, &[(6.9, 84.0), (11.0, 76.0), (14.0, 58.0), (16.0, 42.0), (17.1, 28.0)]));
    let h = mantle();
    for z in cfg.choose(vec![7.5, 8.3], vec![7.8]) {
        o.push(add(h.band(90.0, 270.0, z, 0.0, cfg.pick(0.29, 0.44)), 0.05));
    }
    o.extend(late);
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let l = b.head;
    let who = Woman { look: (0.0, 0.0), brows: [0.06, 0.24], nose: (0.58, 0.26), broad: 0.98, mouth: [[-0.5, -1.98, -1.36], [-0.2, -2.12, -1.35], [0.2, -2.12, -1.33], [0.55, -1.95, -1.15]] };
    let mut o = woman(cfg, &l, &who);
    let h = Headcloth::woman(l);
    o.extend(h.ops(cfg));
    // the cloth wound twice more round the head
    for (k, lift) in [(0.0, 0.0), (1.0, 0.75)] {
        let turn: Vec<[f64; 3]> = linspace(0.0, 360.0, 25)
            .map(|a| {
                let (s, c) = a.to_radians().sin_cos();
                [(2.22 - 0.2 * k) * s, 0.55 - (2.3 - 0.2 * k) * c, 1.3 + lift + 0.45 * c + 0.18 * (a.to_radians() + 2.0 * k).sin()]
            })
            .collect();
        o.push(add(l.tube(&turn, &[cfg.pick(0.52, 0.6)]), 0.1));
    }
    // veil, drawn down under the chin and thrown over the left shoulder
    let g = mantle();
    for (dz, dy) in [(0.0, 0.0), (-0.75, 0.25)] {
        let p = [l.p(-2.15, 0.3, -0.2 + dz), l.p(-1.75, -1.1, -1.9 + dz), l.p(0.0, -1.95 + dy, -2.75 + dz), l.p(1.75, -1.1, -1.95 + dz), l.p(2.2, 0.4, -0.7 + dz), l.p(1.6, 2.0, -0.9 + dz)];
        o.push(add(curve(&p, &[0.42, 0.62, 0.72, 0.62, 0.5, 0.42]), 0.15));
    }
    let p = [l.p(1.6, 1.9, -1.2), g.on(128.0, 16.3, 0.5).0, g.on(140.0, 13.8, 0.4).0, g.on(136.0, 10.8, 0.4).0];
    for (i, q) in p.windows(2).enumerate() {
        o.push(add(Cone(q[0], q[1], [0.6, 0.85, 0.8][i], [0.85, 0.8, 0.72][i]), 0.15));
    }
    // silver at the brow and the ears
    for x in [-0.75, 0.0, 0.75] {
        let q = h.rim(22.0 * x, 0.35);
        o.push(add(Cone(q, q + l.dir(0.0, -0.05, -0.62), cfg.pick(0.27, 0.42), cfg.pick(0.32, 0.45)), 0.05));
    }
    for s in [-1.0, 1.0] {
        o.push(add(hoop(l.p(s * 1.92, -0.6, -1.25), l.dir(1.0, 0.0, 0.0), 0.58, cfg.pick(0.27, 0.4)), 0.08));
    }
    o
}

/// The sword in its sheath, on the rug at her left.
fn sword(cfg: &Cfg) -> Vec<Op> {
    let p = [at(6.9, 5.4, RUG + 0.45), at(7.5, 2.2, RUG + 0.45), at(7.3, -1.6, RUG + 0.45), at(6.0, -5.0, RUG + 0.45)];
    let line = spline(&p, 6);
    let mut o = Vec::new();
    let w = cfg.pick(0.72, 0.8);
    for q in line.windows(2) {
        let d = q[1] - q[0];
        o.push(add(Ellipsoid(mix(q[0], q[1], 0.5), v(w, 0.52, 0.95 * d.len()), basis(d, UP)), 0.12));
    }
    let d = (line[0] - line[1]).unit();
    let a = p[0];
    o.push(add(rod(a, a + d * 2.8, cfg.r_haft(0.46)), 0.05));
    o.push(add(rod(a + d.cross(UP) * 1.25, a - d.cross(UP) * 1.25, cfg.pick(0.38, 0.46)), 0.06));
    o.push(add(Sphere(a + d * 3.0, 0.66), 0.08));
    for i in 0..3 {
        o.push(add(hoop(a + d * (0.8 + 0.65 * i as f64), d, 0.4, cfg.pick(0.2, 0.3)), 0.04));
    }
    for i in [2, 7, line.len() - 2] {
        let d = (line[i + 1] - line[i]).unit();
        o.push(add(Ellipsoid(line[i], v(w + 0.16, 0.66, 0.42), basis(d, UP)), 0.05)); // mounts
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let robe: Sleeve = |c, j| wide_sleeve_on(c, j, 0.42, j[2] + (j[2] - j[1]).unit() * 0.3, 1.75, c.pick(0.55, 0.75));
    let l = pot();
    let c = l.p(HANDLE[0], HANDLE[1], HANDLE[2] + 0.35);
    let sh = b.shoulder(-1.0);
    let hold = Hold { c, axis: l.dir(0.0, -0.15, 1.0), rh: cfg.pick(0.42, 0.52), out: (sh - c).unit() * 0.6 + l.dir(0.0, 1.0, 0.0), thumb: 1.0 };
    let (mut o, e, w) = holding(cfg, sh, hold, v(-1.0, 0.3, -0.4), robe);
    o.extend(bracelets(cfg, e, w, 0.86, cfg.choose(3, 2), 0.72));
    // left hand open over her knee: please
    let c = b.trunk.p(5.0, -3.9, 11.4);
    let (p, e, w) = open_arm(cfg, 1.0, b.shoulder(1.0), c, b.trunk.dir(0.1, -1.0, 0.1), b.trunk.dir(-0.2, 0.1, 1.0), b.trunk.dir(1.0, 0.3, -0.6), [(6.0, 1.05), (9.0, 1.1), (12.0, 1.05), (16.0, 1.0)], 0.0, robe);
    o.extend(p);
    o.extend(bracelets(cfg, e, w, 0.86, cfg.choose(3, 2), 0.72));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = floor(cfg);
    ops.extend(cushion(cfg, &Local(SEAT - UP * 2.35, rot(0.0, 0.0, 4.0), 1.0), [3.3, 2.7, 1.1]));
    ops.extend(cushion(cfg, &Local(at(-6.0, 4.6, RUG + 1.6), rot(26.0, 24.0, 30.0), 1.0), [2.0, 2.0, 0.95]));
    ops.extend(legs(cfg));
    ops.extend(clothes(cfg));
    ops.extend(head(cfg));
    ops.extend(sword(cfg));
    ops.extend(tray(cfg));
    ops.extend(teapot(cfg));
    ops.extend(arms(cfg));
    let crown = body().head.p(0.0, 0.5, 2.75)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}

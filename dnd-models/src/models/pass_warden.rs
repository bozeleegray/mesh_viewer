//! Pass Warden (#1778), goliath, Medium NPC, 25 mm base: nobody passes without papers, and the notice says so. A kid of the mountain
//! goats is just eating the part with the seal.
use crate::bases::{base_dims, Stones};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::{boot_leg, fur, hand, woman, Eyes};
use crate::kits::drow_folk::mail;
use crate::kits::folk::*;
use crate::kits::marsh_folk::rod_arm;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
const STONE: f64 = 0.7;
/// Threshold behind her: its front edge and height, and the line of the portcullis in it.
const SILL: (f64, f64) = (4.6, 1.5);
const GRATE: f64 = 7.4;

// ---------------------------------------------------------------- frames

/// Trunk from the pelvis up, larger than a human's; shoulders at (3, 0.1, 6.9).
fn trunk() -> Local {
    Local(at(-0.4, 1.0, STONE + 9.7), rot(1.0, 0.0, 6.0), 1.12)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.35, 11.0), rot(0.0, 0.0, 14.0) * rot(9.0, 0.0, 0.0), 1.05)
}
/// The halberd: butt and tip of the shaft.
fn pole() -> (V3, V3) {
    (at(-6.6, -2.7, STONE - 0.1), at(-6.3, -2.2, 25.0))
}
/// The open hand.
fn palm() -> V3 {
    at(2.3, -7.4, 14.8)
}
/// The post with the notice, seen from the front.
fn board() -> Local {
    Local(at(7.6, -3.2, STONE), rot(0.0, 0.0, 10.0), 1.0)
}

// ---------------------------------------------------------------- gate

/// Slabs before the threshold, the threshold with its groove, snow blown against both.
fn gate_floor(cfg: &Cfg) -> Op {
    let (slab, sill) = (Stones::new(3.6, 1778, 0.45, STONE), Stones::new(4.6, 1779, 0.4, SILL.1));
    let (soft, crust) = (Noise2::new(3.0, 1780), Noise2::new(0.8, 1781));
    let fine = cfg.pick(0.05, 0.0);
    ground(base_dims(DIAM).2, 3.4, move |x, y| {
        let stone = if y > SILL.0 { sill.at(x, y) } else { slab.at(x, y) };
        let g = |a: f64, b: f64, h: f64, r: f64| h * (-((x - a) / r).powi(2) - ((y - b) / (0.75 * r)).powi(2)).exp();
        // drifts: at the foot of the grate, at the step, at the post
        let snow = 0.62 + 0.42 * soft.at(x, y) + g(-6.0, 7.0, 2.0, 3.0) + g(5.5, 8.0, 1.5, 2.6) + g(8.2, -1.0, 1.1, 2.2) + g(-8.6, 1.8, 0.9, 2.4) + g(-4.4, -9.6, 0.5, 3.0) - g(0.4, -0.6, 0.9, 4.0) - g(0.5, 6.0, 0.8, 2.0);
        stone.max(snow + fine * crust.at(x, y))
    })
}

/// Lower end of the portcullis: flat bars riveted crosswise, let down into the sill. Icicles on the lower crossbar.
fn portcullis(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let r = cfg.pick(0.5, 0.58);
    let half = cfg.pick(0.62, 0.7);
    let xs = [-7.2, -4.3, -1.4, 1.5, 4.4, 7.3];
    for (i, x) in xs.into_iter().enumerate() {
        // the bars end unevenly: that is where the figure ends, not the gate
        let top = 9.6 + 1.1 * (2.3 * i as f64).sin();
        o.push(add(Cuboid(at(x, GRATE, 0.5 * top), v(half, cfg.fdm_min(0.42, 0.5), 0.5 * top), 0.12, M3::ID), 0.05));
        for z in [3.9, 7.4] {
            o.push(add(Ellipsoid(at(x, GRATE - 0.75, z), v(r, 0.5, r), M3::ID), 0.05));
        }
    }
    for z in [3.9, 7.4] {
        o.push(add(Cuboid(at(0.05, GRATE - 0.45, z), v(8.0, cfg.fdm_min(0.36, 0.5), half), 0.12, M3::ID), 0.05));
        // snow on the crossbar
        for (x, w) in [(-5.7, 1.3), (0.1, 1.2), (3.0, 1.1), (5.9, 1.2)] {
            o.push(add(Ellipsoid(at(x, GRATE - 0.35, z + half), v(w, 0.55, 0.42), M3::ID), 0.1));
        }
    }
    for (x, len) in cfg.choose(vec![(-6.2, 1.5), (-5.6, 0.9), (-3.0, 1.2), (3.0, 1.7), (3.6, 1.0), (5.9, 1.3)], vec![(-5.8, 1.2), (3.1, 1.3)]) {
        o.push(add(Cone(at(x, GRATE - 0.45, 7.4 - half + 0.1), at(x, GRATE - 0.45, 7.4 - half - len), cfg.r_feature(0.4), cfg.pick(0.24, 0.5)), 0.1));
    }
    o
}

/// Post with a small roof; the notice on it, bitten off at one corner.
fn notice(cfg: &Cfg) -> Vec<Op> {
    let l = board();
    let mut o = vec![
        add(l.cuboid([0.0, 0.0, 5.6], [0.62, 0.55, 6.2], 0.12), 0.05),
        add(l.cuboid([0.0, -0.6, 8.6], [2.15, 0.3, 2.5], 0.08), 0.05),
        // snow on the board
        add(l.ell([0.0, -0.45, 11.3], [2.3, 0.95, 0.6]), 0.1),
        add(l.ell([0.1, 0.0, 11.9], [0.95, 0.9, 0.55]), 0.1),
    ];
    let t = cfg.pick(0.17, 0.26);
    let bites = [[-1.75, 6.75, 0.85], [-0.85, 6.45, 0.6], [-1.8, 7.75, 0.45]];
    let page = move |p: V3| {
        let q = l.local(p);
        // the lower edge curls away from the board
        let y = q[1] + 1.02 + 0.09 * (8.4 - q[2]).max(0.0).powi(2);
        let flat = smax((q[0].abs() - 1.7).max((q[2] - 8.7).abs() - 2.05), y.abs() - t, 0.06);
        bites.iter().fold(flat, |d, b| d.max(b[2] - (q[0] - b[0]).hypot(q[2] - b[1]))) * 0.85
    };
    let c = l.p(0.0, -1.2, 8.7);
    let e = l.r.extent(v(1.9, 1.0, 2.2));
    o.push(add(Func(page, c - e, c + e), 0.03));
    for x in SIDES {
        o.push(add(l.sphere([1.35 * x, -1.15, 10.4], cfg.pick(0.34, 0.44)), 0.04)); // nails
    }
    if !cfg.fdm {
        for (z, a, b) in [(9.9, -0.9, 0.9), (9.3, -1.3, 1.3), (8.85, -1.3, 1.2), (8.4, -1.3, 1.3), (7.95, -1.0, 0.3)] {
            o.push(sub(l.cone([a, -1.22 - 0.05 * f64::max(8.4 - z, 0.0), z], [b, -1.22 - 0.05 * f64::max(8.4 - z, 0.0), z], if z > 9.5 { 0.2 } else { 0.13 }, if z > 9.5 { 0.2 } else { 0.13 }), 0.03));
        }
    }
    // the stamp
    o.push(add(l.disc([0.95, -1.7, 7.5], [0.95, -1.1, 7.5], 0.62, 0.62, 0.1), 0.05));
    o.push(sub(l.sphere([0.95, -2.0, 7.5], 0.45), 0.04));
    o
}

/// The kid, on its hind legs against the post, a strip of paper in its mouth.
fn kid(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.pick(0.36, 0.5);
    let (rump, chest) = (at(4.5, -7.6, 3.4), at(5.4, -6.4, 5.7));
    let up = (chest - rump).unit();
    let mut o = vec![add(union![0.5; Sphere(rump, 1.15), Ellipsoid(mix(rump, chest, 0.5), v(1.15, 1.1, 1.75), basis(up, UP)), Sphere(chest, 1.05)], 0.05)];
    // hind legs on the ground, fore legs on the board
    for s in SIDES {
        let side = v(0.75, -0.6, 0.0) * s;
        let h = rump + side * 0.75;
        let k = h + v(0.35, 0.45, -1.1);
        let q = h + v(-0.55, -0.5, -1.75);
        let f = v(h[0] - 0.2, h[1] - 0.15, H + STONE - 0.1);
        o.push(add(union![0.25; Cone(h, k, 0.85, 0.5), Cone(k, q, 0.48, r), Cone(q, f, r, r + 0.03)], 0.15));
        o.push(add(Cone(f, f + UP * 0.45, r + 0.16, r + 0.08), 0.05));
        let c = chest + side * 0.6;
        let e = board().p(-0.9 + 0.75 * s, -1.05, 5.75 + 0.35 * s);
        let m = mix(c, e, 0.5) + v(-0.1, -0.35, 0.3);
        o.push(add(union![0.2; Cone(c, m, 0.6, r), Cone(m, e, r, r + 0.05)], 0.15));
    }
    // neck and head, turned up to the sheet
    let hd = board().p(-1.75, -2.35, 7.25);
    o.push(add(Cone(chest, hd - UP * 0.2, 0.9, 0.62), 0.3));
    let f = v(0.62, 0.55, 0.12).unit();
    let l = Local(hd, basis(UP + v(-0.1, -0.1, 0.0), f * -1.0), 1.0);
    o.push(add(union![0.4; l.ell([0.0, 0.0, 0.1], [0.68, 0.85, 0.72]), l.cone([0.0, -0.5, -0.05], [0.0, -1.25, -0.2], 0.52, 0.4)], 0.12));
    for s in SIDES {
        o.push(add(l.tube(&[[0.3 * s, 0.1, 0.6], [0.36 * s, 0.35, 1.25], [0.45 * s, 0.8, 1.6]], &[cfg.pick(0.27, 0.42), cfg.pick(0.26, 0.42), cfg.pick(0.22, 0.42)]), 0.06)); // horns
        o.push(add(l.ell_r([1.0 * s, 0.35, 0.15], [0.62, cfg.pick(0.26, 0.4), 0.34], rot(0.0, 20.0 * s, 15.0 * s)), 0.08));
        o.push(add(l.sphere([0.55 * s, -0.35, 0.3], 0.2), 0.02));
    }
    o.push(add(l.tube(&[[0.0, -1.0, -0.4], [0.0, -1.0, -1.1]], &[cfg.pick(0.3, 0.44), cfg.pick(0.24, 0.42)]), 0.08)); // beard
    // the strip of paper hangs out on both sides
    let t = cfg.pick(0.17, 0.28);
    o.push(add(l.ell_r([-0.1, -1.35, -0.25], [1.05, 0.42, t], rot(0.0, 14.0, 10.0)), 0.04));
    // tail, straight up
    o.push(add(Cone(rump - up * 0.8, rump - up * 1.3 + v(-0.5, -0.3, 0.9), 0.42, cfg.pick(0.28, 0.44)), 0.12));
    o
}

// ---------------------------------------------------------------- the warden

type Cloth = Gown<fn(f64, f64) -> f64>;

fn hauberk() -> Cloth {
    let rows = vec![[-3.2, 3.35, 3.0, 0.0, 0.1], [-1.2, 3.05, 2.65, 0.0, 0.1], [1.0, 2.65, 2.2, 0.0, 0.0], [3.0, 2.7, 2.1, 0.0, 0.0], [5.2, 3.0, 2.3, 0.0, 0.0], [6.7, 2.8, 1.95, 0.0, 0.05], [7.8, 1.9, 1.55, 0.0, 0.1], [8.7, 1.35, 1.3, 0.0, 0.05]];
    Gown { rows, folds: mail, frame: trunk() }
}

/// Mantle of a bear: shaggy, deep over the back, short in front.
fn mantle(cfg: &Cfg) -> Vec<Op> {
    fn shag(a: f64, z: f64) -> f64 {
        0.16 * (15.0 * a + 1.3 * (3.0 * z).sin()).cos() * (0.6 + 0.4 * (4.5 * z + 2.0 * (5.0 * a).cos()).sin())
    }
    let g = move || Gown {
        rows: vec![[1.4, 4.5, 3.7, 0.0, 0.7], [3.8, 4.4, 3.4, 0.0, 0.5], [5.9, 4.15, 2.9, 0.0, 0.3], [7.3, 3.35, 2.45, 0.0, 0.2], [8.4, 2.2, 1.95, 0.0, 0.15], [9.2, 1.7, 1.65, 0.0, 0.1]],
        folds: shag as fn(f64, f64) -> f64,
        frame: trunk(),
    };
    // lower edge: at breast height in front, low behind
    let low = |a: f64| 3.55 + 2.0 * a.to_radians().cos();
    let part = shell(g(), cfg.pick(0.75, 0.9), move |q| {
        let a = q[0].atan2(-q[1]).to_degrees();
        (low(a) - q[2]).clamp(-2.0, 2.0) * 0.8
    });
    let mut o = vec![add(part, 0.1)];
    let c = g();
    let (p, x): (Vec<V3>, Vec<V3>) = linspace(0.0, 360.0, 41).map(|a| c.on(a, low(a) + 0.2, -0.3)).unzip();
    o.extend(fur(cfg, &p, &x, 0.6, 1.25, UP * -1.0, 1778));
    let (p, x): (Vec<V3>, Vec<V3>) = linspace(25.0, 335.0, 27).map(|a| c.on(a, 8.7, -0.1)).unzip();
    o.extend(fur(cfg, &p, &x, 0.7, 0.9, UP * -0.3, 1779));
    // two paws knotted on the breast
    for s in SIDES {
        o.push(add(curve(&[c.on(30.0 * s, 8.2, 0.1).0, c.on(14.0 * s, 7.0, 0.35).0, c.on(5.0 * s, 5.9, 0.55).0], &[0.6, 0.55, 0.62]), 0.12));
        for k in cfg.choose(vec![-0.32, 0.0, 0.32], vec![0.0]) {
            let q = c.on(5.0 * s, 5.8, 0.6).0 + v(k, -0.15, -0.2);
            o.push(add(Cone(q, q - UP * 0.75, cfg.pick(0.25, 0.42), cfg.pick(0.2, 0.42)), 0.05));
        }
    }
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (t, l, g) = (trunk(), head_frame(), hauberk());
    let mut o = Vec::new();
    o.extend(boot_leg(cfg, t.p(-1.4, 0.0, -0.7), at(-2.6, 0.2, STONE + 1.24), v(-0.35, -1.0, 0.0), v(-0.3, -1.0, 0.0), 31));
    o.extend(boot_leg(cfg, t.p(1.4, 0.0, -0.7), at(2.3, -0.9, STONE + 1.24), v(0.3, -1.0, 0.0), v(0.3, -1.0, 0.0), 32));
    for s in SIDES {
        o.push(add(t.ell([1.1 * s, -1.45, 5.0], [1.2, 1.0, 1.1]), 0.5));
    }
    let r = cfg.pick(0.36, 0.48);
    let hem = g.band(0.0, 360.0, -3.0, 0.0, r);
    let belt = g.band(0.0, 360.0, 0.9, 0.25, cfg.pick(0.55, 0.62));
    let (b, n) = g.on(2.0, 0.9, 0.75);
    // strap of the pouch
    let strap = curve(&g.line(&[(-58.0, 6.0), (-25.0, 4.6), (12.0, 3.0), (60.0, 1.4)], 0.3), &[r]);
    o.push(add(g, 0.3));
    o.push(add(hem, 0.06));
    o.push(add(belt, 0.08));
    o.push(add(strap, 0.06));
    o.push(add(hoop(b, n, 0.72, cfg.pick(0.3, 0.42)), 0.05));
    o.push(add(Cone(t.p(0.0, 0.1, 7.6), l.p(0.0, 0.45, -1.2), 1.35, 1.25), 0.35));
    // tabard end under the belt: a gate tower in relief
    let g = hauberk();
    let flap = [(0.9, 0.3), (-0.8, 0.45), (-2.4, 0.5), (-3.9, 0.7)].map(|(z, k)| g.on(4.0, f64::max(z, -3.1), k).0 - UP * (1.12 * f64::max(-3.1 - z, 0.0)));
    o.extend(crate::kits::temple_folk::strip(&flap, t.dir(1.0, 0.1, 0.0), 1.35, cfg.pick(0.24, 0.34)));
    o
}

/// Pouch for the seals at the left hip, the horn on its cord at the right one.
fn gear(cfg: &Cfg) -> Vec<Op> {
    let g = hauberk();
    let r = cfg.pick(0.3, 0.42);
    let mut o = Vec::new();
    let (p, n) = g.on(66.0, -0.5, 0.75);
    let l = Local(p, basis(UP, n * -1.0), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.0], [1.25, 0.72, 1.15], 0.35), 0.06));
    o.push(add(l.ell([0.0, -0.45, 0.55], [1.32, 0.55, 0.75]), 0.06));
    o.push(add(l.disc([0.0, -1.25, 0.2], [0.0, -0.8, 0.2], 0.5, 0.5, 0.08), 0.04)); // seal as a clasp
    for x in SIDES {
        o.push(add(l.cone([0.75 * x, 0.1, 0.9], [0.75 * x, 0.1, 1.9], r, r), 0.06));
    }
    // horn, bound with metal at mouth and tip
    let (q, m) = g.on(-62.0, -0.3, 0.95);
    let side = m.cross(UP).unit();
    let line = [q + side * 1.9 + UP * 0.9 + m * 0.1, q + side * 1.1 - UP * 0.3 + m * 0.3, q - UP * 0.75 + m * 0.35, q - side * 1.2 - UP * 0.35 + m * 0.25, q - side * 1.9 + UP * 0.6];
    o.push(add(curve(&line, &[0.95, 0.82, 0.68, 0.5, 0.38]), 0.08));
    let d = (line[0] - line[1]).unit();
    o.push(add(hoop(line[0] + d * 0.45, d, 0.88, cfg.pick(0.28, 0.38)), 0.05));
    o.push(sub(Sphere(line[0] + d * 1.05, 0.72), 0.05));
    o.push(add(hoop(line[2], side, 0.68, r), 0.05));
    let a = g.on(-50.0, 0.9, 0.5).0;
    let b = g.on(-78.0, 0.9, 0.5).0;
    o.push(add(Cone(line[1], a, r, r), 0.06));
    o.push(add(Cone(line[3], b, r, r), 0.06));
    o
}

/// Halberd: axe blade to the front, hook behind, a long point; frost on its shaft.
fn halberd(cfg: &Cfg) -> Vec<Op> {
    let (a, b) = pole();
    let d = (b - a).unit();
    let r = cfg.r_haft(0.52);
    let mut o = vec![add(Cone(a, b, r + 0.05, r), 0.05), add(Cone(a, a + d * 1.3, r + 0.22, r + 0.12), 0.05)];
    let f = v(-0.55, -0.84, 0.0).perp(d).unit();
    let l = Local(b - d * 1.6, M3([f, d.cross(f), d]), 1.0);
    let th = cfg.pick(0.26, 0.36);
    // blade: thick at the socket, its edge a bow; the cut-outs above and below leave a neck
    let blade = move |p: V3| {
        let q = l.local(p);
        let (x, y, z) = (q[0], q[1].abs(), q[2]);
        let edge = (x + 2.6).hypot(z) - 6.0;
        let neck = [(1.35, 2.75, 1.75), (1.35, -2.75, 1.75)].iter().fold(-9.0f64, |m, c| m.max(c.2 - (x - c.0).hypot(z - c.1)));
        let wedge = y - (th + 0.3 * ((3.4 - x) / 3.4).clamp(0.0, 1.0)) * ((3.55 - x + 0.25 * z.abs() * 0.4) / 0.6).clamp(0.55, 1.0);
        smax(smax(smax(edge, neck, 0.05), -x, 0.05).max(z.abs() - 2.75), wedge, 0.06) * 0.8
    };
    let e = l.r.extent(v(2.1, 0.8, 3.1));
    let c = l.p(1.7, 0.0, 0.0);
    o.push(add(Func(blade, c - e, c + e), 0.05));
    o.push(add(l.disc([0.0, 0.0, -1.7], [0.0, 0.0, 1.8], r + 0.28, r + 0.28, 0.08), 0.06));
    for z in [-1.6, 1.6] {
        o.push(add(hoop(l.p(0.0, 0.0, z), d, r + 0.3, cfg.pick(0.26, 0.36)), 0.05));
    }
    // hook
    let t = cfg.pick(0.34, 0.46);
    o.push(add(l.tube(&[[-0.3, 0.0, 0.3], [-1.4, 0.0, 0.35], [-2.2, 0.0, -0.1], [-2.65, 0.0, -0.95]], &[0.62, 0.5, t, cfg.pick(0.24, 0.44)]), 0.06));
    // point, square in section
    let s = l.p(0.0, 0.0, 1.7);
    o.push(add(Cone(s, s + d * 1.6, r + 0.12, 0.62), 0.06));
    o.push(add(Cone(s + d * 1.5, s + d * 5.2, 0.66, cfg.pick(0.2, 0.42)), 0.05));
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let (a, b) = pole();
    let mut o = Vec::new();
    let c = mix(a, b, 0.60);
    let r = cfg.r_haft(0.52);
    let (p, e, w) = rod_arm(cfg, -1.0, t.p(-3.0, 0.1, 6.7), c, a - b, r, v(-0.8, 0.8, -0.8), (4.6, 4.4));
    o.extend(p);
    // left arm stretched out, the palm open and up
    let sh = t.p(3.0, 0.1, 6.7);
    let c = palm();
    let f = v(-0.05, -1.0, 0.12).unit();
    let (e2, w2) = two_bone(sh, c - f * 1.1, 4.6, 4.4, v(0.7, 0.2, -1.0));
    o.extend(sleeved(cfg, sh, e2, w2, 1.14));
    o.push(add(Cone(w2, c, 0.74, 0.66), 0.2));
    o.extend(hand(cfg, c, f, v(0.12, 0.1, 1.0), 1.25, true, [(9.0, 1.0), (4.0, 1.05), (7.0, 1.0), (14.0, 0.95)], 0.0));
    // bracers of hide with a roll of fur
    for (i, (e, w)) in [(e, w), (e2, w2)].into_iter().enumerate() {
        let d = (w - e).unit();
        o.push(add(Cone(mix(e, w, 0.34), mix(e, w, 0.86), 1.16, 0.88), 0.06));
        for k in cfg.choose(vec![0.5, 0.64, 0.78], vec![0.6, 0.8]) {
            o.push(add(hoop(mix(e, w, k), d, 1.32 - 0.5 * k, cfg.pick(0.25, 0.36)), 0.05));
        }
        let (q, x) = crate::kits::arctic::circle(mix(e, w, 0.32), basis(d, v(0.1, 0.3, 1.0)), 1.15, 1.15);
        o.extend(fur(cfg, &q, &x, 0.5, 0.7, d * -0.5, 1784 + i as u64));
    }
    o
}

/// Bald but for a braid from the crown; heavy brows, scars of frost and of a claw, marks of stone color on the skull.
fn head(cfg: &Cfg) -> Vec<Op> {
    let (l, t) = (head_frame(), trunk());
    let mouth = [[-0.6, -1.84, -1.38], [-0.2, -2.04, -1.33], [0.2, -2.04, -1.33], [0.6, -1.84, -1.38]];
    let mut o = woman(cfg, &l, Eyes::Open(0.0, -0.05), [(0.02, 0.1), (0.02, 0.1)], &mouth);
    o.push(add(l.tube(&[[-1.4, -1.55, 0.6], [-0.6, -2.0, 0.55], [0.0, -2.0, 0.5], [0.6, -2.0, 0.55], [1.4, -1.55, 0.6]], &[0.3, 0.36, 0.3, 0.36, 0.3]), 0.2));
    o.push(add(l.ell([0.0, -1.1, -1.7], [1.25, 0.95, 0.72]), 0.35)); // broad jaw
    let cut = cfg.pick(0.13, 0.18);
    // scars: three across the left cheek, a split brow, cracks of frost on nose and cheekbone
    for k in cfg.choose(vec![0.0, 0.42, 0.84], vec![0.0, 0.6]) {
        o.push(sub(l.tube(&[[1.55 - 0.1 * k, -1.35, 0.15 - k], [1.05, -1.72, -0.45 - k], [0.62, -1.95, -0.85 - 0.9 * k]], &[cut]), 0.05));
    }
    o.push(sub(l.tube(&[[-0.75, -2.3, 1.25], [-0.62, -2.3, 0.35]], &[cut + 0.03]), 0.05));
    if !cfg.fdm {
        o.push(sub(l.tube(&[[-1.5, -1.45, -0.35], [-1.15, -1.7, -0.55], [-1.2, -1.65, -0.95]], &[0.11]), 0.05));
        for s in SIDES {
            // painted line over the skull
            o.push(sub(l.tube(&[[0.75 * s, -1.65, 1.4], [0.95 * s, -0.6, 2.15], [0.95 * s, 0.7, 2.15], [0.7 * s, 1.9, 1.4]], &[0.13]), 0.06));
        }
    }
    for s in SIDES {
        let h = if s > 0.0 { 0.55 } else { 0.8 }; // the frost has taken the tip of the left ear
        o.push(add(l.ell_r([1.85 * s, 0.2, -0.3 + 0.4 * (h - 0.55)], [cfg.pick(0.32, 0.45), 0.5, h], rot(-12.0, 0.0, 18.0 * s)), 0.12));
        o.push(add(hoop(l.p(2.0 * s, 0.2, -1.15), l.dir(0.2, 1.0, 0.0), 0.42, cfg.pick(0.26, 0.4)), 0.05));
    }
    // braid: a knot on the crown, down over the right shoulder in front
    o.push(add(l.ell([0.0, 0.95, 2.15], [0.95, 1.05, 0.7]), 0.15));
    o.push(add(hoop(l.p(0.0, 1.35, 2.5), l.dir(0.0, 1.0, 0.8), 0.72, cfg.pick(0.36, 0.46)), 0.05));
    let line = [l.p(0.0, 1.3, 2.45), l.p(-0.6, 2.5, 2.0), l.p(-1.7, 2.6, 0.2), t.p(-2.5, 1.2, 9.2), t.p(-2.9, -1.4, 8.1), t.p(-2.4, -3.1, 6.2), t.p(-2.3, -3.6, 4.4)];
    o.push(add(curve(&line[..6], &[0.55]), 0.06));
    o.extend(plait(cfg, &line, v(-0.3, -0.8, 0.4), 0.84));
    // ring at its end
    o.push(add(hoop(line[5], line[6] - line[5], 0.72, cfg.pick(0.32, 0.42)), 0.05));
    o
}

/// Her own footprints before the post: she has been here since morning.
fn tracks() -> Vec<Op> {
    [(-1.6, -8.4, 20.0), (0.6, -9.6, 12.0)].into_iter().map(|(x, y, a)| {
        let m = rot(0.0, 0.0, a);
        sub(union![0.3; Ellipsoid(at(x, y, STONE + 0.45), v(0.75, 1.1, 0.42), m), Ellipsoid(at(x, y, STONE + 0.45) + m * v(0.0, 1.3, 0.0), v(0.6, 0.7, 0.42), m)], 0.12)
    }).collect()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![gate_floor(cfg)];
    ops.extend(tracks());
    ops.extend(portcullis(cfg));
    ops.extend(notice(cfg));
    ops.extend(kid(cfg));
    ops.extend(body(cfg));
    ops.extend(gear(cfg));
    ops.extend(mantle(cfg));
    ops.extend(head(cfg));
    ops.extend(halberd(cfg));
    ops.extend(arms(cfg));
    let crown = head_frame().p(0.0, 0.9, 2.85)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}

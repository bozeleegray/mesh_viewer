//! `cart` (1x1): the butcher's hand cart, taken over by the pigs. The sow sits in it in the butcher's straw hat, her feet
//! up on the front board, eats the apple meant for her own roast and holds a carrot on a stick before the piglet that
//! pulls. A second piglet carries off the cleaver, a third one is getting out of its sack. The butcher has left a clog.
use crate::geom::{M3, V3, rot, v};
use crate::kits::place::{Local, frame};
use crate::kits::sculpt::vine;
use crate::kits::village::{arange, at, bx, cyl_x, cyl_y, diff, hull, rod, solid, sphere, union};
use crate::kits::village_base::{PH, S, plate};
use crate::noise::Noise3;
use crate::sdf::{Cone, Cuboid, Displace, Field, Op, Ring, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// Radius of the wheels, height of the axle (the wheels stand 0.2 mm deep in the road) and its place along Y.
const R: f64 = 4.8;
const ZC: f64 = PH + R - 0.2;
const AXLE: f64 = 2.0;
/// Middle of the wheels, half width of the body, its front and its back.
const TRACK: f64 = 5.4;
const HW: f64 = 4.6;
const FRONT: f64 = -6.5;
const BACK: f64 = 8.0;
/// Top of the floor of the cart, and of its boards.
const BED: f64 = ZC + 1.4;
const RIM: f64 = ZC + 5.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut parts = vec![road(cfg), body(cfg), shafts(cfg), wheel(cfg, -TRACK), wheel(cfg, TRACK)];
    parts.extend(apples(cfg));
    parts.extend([sow(cfg), puller(cfg), robber(cfg), sacked(cfg), clog(cfg)].iter().map(|ops| actor(cfg, ops)));
    Ok(Built { pieces: vec![("prop", union(&parts))], info: Vec::new() })
}

fn actor(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.5))
}

// ---------------------------------------------------------------- road and cart

/// The plate with the ruts of the wheels, the furrow of the leg that nobody has folded up, and the tracks of the piglets.
fn road(cfg: &Cfg) -> Manifold {
    let rut = |x: f64, y0: f64, hw: f64| bx(x - hw, x + hw, y0, S, PH - 0.35, PH + 1.0);
    let mut cuts = vec![rut(-TRACK, 3.8, 0.7), rut(TRACK, 3.8, 0.7), rut(0.0, 7.9, 0.5)];
    if !cfg.fdm {
        for (x, y) in [(-10.0, 0.6), (-8.6, 1.9), (-9.9, 3.4), (8.6, -6.9), (9.9, -8.3), (8.7, -9.8)] {
            cuts.extend([-0.32, 0.32].map(|d| bx(x + d - 0.18, x + d + 0.18, y - 0.45, y + 0.45, PH - 0.3, PH + 1.0)));
        }
    }
    diff(&plate(S, S), &cuts)
}

/// Rim of felloes, hub and eight spokes.
fn wheel(cfg: &Cfg, x: f64) -> Manifold {
    let seg = cfg.seg(64);
    let w = 0.6;
    let rim = &cyl_x(AXLE, ZC, R, x - w, x + w, seg) - &cyl_x(AXLE, ZC, R - 1.0, x - 2.0, x + 2.0, seg);
    let mut cuts = Vec::new();
    if !cfg.fdm {
        // joints between the felloes, on the outer face
        let out = x.signum();
        let (a, b) = (x + out * (w - 0.2), x + out * (w + 1.0));
        for i in 0..4 {
            let bar = bx(a.min(b), a.max(b), -0.13, 0.13, R - 1.2, R + 1.0);
            cuts.push(bar.rotate(45.0 + 90.0 * f64::from(i), 0.0, 0.0).translate(0.0, AXLE, ZC));
        }
    }
    let mut parts = vec![diff(&rim, &cuts), cyl_x(AXLE, ZC, 1.2, x - 1.1, x + 1.1, cfg.seg(40))];
    parts.push(cyl_x(AXLE, ZC, 0.65, x - 1.5, x + 1.5, cfg.seg(24)));
    parts.extend(arange(22.5, 360.0, 45.0).into_iter().map(|a| {
        let (s, c) = a.to_radians().sin_cos();
        rod(v(x, AXLE, ZC), v(x, AXLE + (R - 0.6) * c, ZC + (R - 0.6) * s), cfg.r_haft(0.45), cfg.seg(20))
    }));
    union(&parts)
}

/// Bed, boards, stakes, axle, leg, and on the tailboard the butcher's sign: a pig with the cuts marked on it.
fn body(cfg: &Cfg) -> Manifold {
    let wall = cfg.pick(1.0, 1.3);
    let block = bx(-HW, HW, FRONT, BACK, ZC + 0.4, RIM);
    let inside = bx(-HW + wall, HW - wall, FRONT + wall, BACK - wall, BED, RIM + 1.0);
    let mut parts = vec![&block - &inside];
    for y in [FRONT + 0.5, 1.0, BACK - 0.5] {
        parts.extend([-HW, HW].map(|x| bx(x - 0.5, x + 0.5, y - 0.5, y + 0.5, ZC + 0.4, RIM + 0.6)));
    }
    let deep = 0.25;
    let joints = [2.6, 3.8].map(|h| {
        let ring = bx(-6.0, 6.0, FRONT - 1.0, BACK + 1.0, ZC + h - 0.15, ZC + h + 0.15);
        &ring - &bx(-HW + deep, HW - deep, FRONT + deep, BACK - deep, ZC, RIM + 1.0)
    });
    let axle = cyl_x(AXLE, ZC, 0.7, -TRACK, TRACK, cfg.seg(32));
    let leg = bx(-0.6, 0.6, 6.6, 7.8, PH - 0.4, ZC + 0.5);
    union(&[diff(&union(&parts), &joints), axle, leg, sign(cfg)])
}

fn sign(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(40);
    let (y0, y1) = (BACK - 0.2, BACK + cfg.pick(0.4, 0.5));
    let z = ZC + 3.2;
    let oval = |x: f64, z: f64, rx: f64, rz: f64| cyl_y(0.0, 0.0, 1.0, y0, y1, seg).scale(rx, 1.0, rz).translate(x, 0.0, z);
    let mut pig = vec![oval(-0.4, z, 2.6, 1.25), oval(2.3, z + 0.3, 1.0, 0.95), bx(2.8, 3.8, y0, y1, z - 0.4, z + 0.5)];
    pig.push(hull(&[bx(1.5, 2.4, y0, y1, z + 0.9, z + 1.0), bx(1.5, 1.9, y0, y1, z + 1.5, z + 1.6)])); // ear
    pig.extend([-2.2, -1.2, 0.5, 1.5].map(|x| bx(x - 0.4, x + 0.4, y0, y1, z - 2.0, z - 0.4)));
    let cuts = if cfg.fdm {
        vec![]
    } else {
        [-1.3, 0.0, 1.3].map(|x| bx(x - 0.13, x + 0.13, y1 - 0.2, y1 + 1.0, z - 1.5, z + 1.5)).to_vec()
    };
    diff(&union(&pig), &cuts)
}

/// The two shafts, held level, and the bar between them.
fn shafts(cfg: &Cfg) -> Manifold {
    let r = cfg.r_haft(0.55);
    let seg = cfg.seg(24);
    let mut parts = vec![rod(v(-3.6, -10.1, PH + 4.2), v(3.6, -10.1, PH + 4.2), r, seg)];
    for s in [-1.0, 1.0] {
        let (a, b) = (v(3.8 * s, FRONT + 0.4, ZC + 0.9), v(3.5 * s, -11.0, PH + 3.9));
        parts.extend([rod(a, b, r, seg), at(&sphere(r + 0.12, seg), b)]);
    }
    union(&parts)
}

/// The load: apples round the sow's legs. Two more have rolled off the cart.
fn apples(cfg: &Cfg) -> Vec<Manifold> {
    let ball = sphere(0.95, cfg.seg(32));
    let low = BED + 0.75;
    [
        v(0.0, -4.5, low),
        v(0.1, -2.5, low),
        v(-1.8, -3.6, low),
        v(1.8, -3.4, low),
        v(-2.7, -4.7, low),
        v(2.7, -4.7, low),
        v(0.0, -3.5, low + 1.3),
        v(6.6, -9.6, PH + 0.7),
        v(-6.2, -10.2, PH + 0.7),
    ]
    .map(|p| at(&ball, p))
    .to_vec()
}

// ---------------------------------------------------------------- pigs

/// How the ears stand.
#[derive(Clone, Copy, PartialEq)]
enum Ears {
    /// Hanging out to the sides, below a hat.
    Lop,
    Up,
}

/// Head of a pig in the frame h: the skull has a radius of 1, the snout points toward -Y.
fn head(cfg: &Cfg, h: &Local, ears: Ears) -> Vec<Op> {
    let mm = |r: f64| r / h.s; // a length that does not grow with the head
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.0, 1.0, 0.95]), 0.4),
        add(h.cone([0.0, -0.6, -0.15], [0.0, -1.15, -0.22], 0.58, 0.45), 0.2),
        add(h.disc([0.0, -1.3, -0.24], [0.0, -1.62, -0.28], 0.5, 0.48, 0.06), 0.06),
    ];
    let thin = mm(cfg.pick(0.42, 0.55));
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([0.5 * s, -0.25, -0.35], [0.55, 0.6, 0.5]), 0.15));
        o.push(add(h.sphere([0.52 * s, -0.78, 0.28], mm(cfg.pick(0.27, 0.36)).max(0.17)), 0.03));
        let (root, dir, face) = match ears {
            Ears::Lop => (v(0.8 * s, -0.1, 0.35), v(0.83 * s, -0.44, -0.34), v(0.0, 0.0, 1.0)),
            Ears::Up => (v(0.55 * s, 0.0, 0.7), v(0.6 * s, -0.2, 0.78), v(0.0, -1.0, 0.0)),
        };
        let m = frame(dir, face);
        let c = root + dir.unit() * 0.5;
        o.push(add(h.ell_r(c.0, [0.46, thin, 0.78], m), 0.08));
    }
    if !cfg.fdm || h.s > 2.0 {
        // nostrils
        o.extend([-0.22, 0.22].map(|x| sub(h.ell([x, -1.66, -0.27], [0.12, 0.14, 0.2]), 0.02)));
    }
    if h.s > 2.0 {
        // a contented mouth
        let line = [[-0.66, -0.86, -0.32], [-0.33, -1.1, -0.56], [0.0, -1.22, -0.65], [0.33, -1.1, -0.56], [0.66, -0.86, -0.32]];
        o.push(sub(h.vine(&line, &[mm(cfg.pick(0.17, 0.25)); 5]), 0.02));
    }
    o
}

/// Hoof with its cleft: from p along `dir`, `up` lies in the plane of the cleft.
fn trotter(p: V3, dir: V3, up: V3, r: f64) -> Vec<Op> {
    let d = dir.unit();
    vec![
        add(Cone(p, p + d * 0.7, r * 1.08, r * 0.92), 0.05),
        sub(Cuboid(p + d * (0.7 + r), V3([0.17, 1.6 * r, 0.5]), 0.03, frame(d, up)), 0.03),
    ]
}

/// Curly tail that starts at q.
fn curl(cfg: &Cfg, k: &Local, q: [f64; 3]) -> Vec<Op> {
    let r = cfg.r_feature(0.33);
    let pts = [
        q,
        [q[0] + 0.1, q[1] + 0.7, q[2] + 0.2],
        [q[0] + 0.6, q[1] + 0.8, q[2] + 0.75],
        [q[0] + 0.2, q[1] + 0.75, q[2] + 1.25],
        [q[0] - 0.45, q[1] + 0.65, q[2] + 0.95],
    ];
    vec![add(k.vine(&pts, &[r / k.s; 5]), 0.08)]
}

/// The sow in the cart. She fills it from board to board.
fn sow(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(0.0, 2.6, BED - 0.2), M3::ID, 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 3.2], [3.75, 3.0, 3.5]), 0.0),
        add(k.ell([0.0, -0.2, 6.3], [2.7, 2.3, 2.4]), 0.8),
        add(k.ell([0.0, -0.4, 8.2], [2.1, 1.9, 1.5]), 0.4),
    ];
    // two rows of teats
    let r = cfg.pick(0.4, 0.5);
    for s in [-1.3, 1.3] {
        o.extend([[s, -2.75, 4.0], [s, -2.3, 5.2]].map(|q| add(k.sphere(q, r), 0.05)));
    }
    let h = Local::new(k.p(0.0, -0.9, 9.9), rot(5.0, 0.0, -12.0), 2.1);
    o.extend(head(cfg, &h, Ears::Lop));

    // straw hat with a band, over one eye
    let c = Local::new(h.p(0.05, 0.08, 0.8), h.r * rot(-8.0, 9.0, 0.0), h.s);
    let half = cfg.pick(0.4, 0.5) / c.s;
    o.push(add(c.disc([0.0, 0.0, -half], [0.0, 0.0, half], 1.55, 1.55, 0.05), 0.0));
    o.push(add(c.disc([0.0, 0.0, 0.0], [0.0, 0.0, 0.95], 0.98, 0.95, 0.06), 0.05));
    o.push(add(c.disc([0.0, 0.0, half], [0.0, 0.0, half + 0.36], 1.1, 1.1, 0.04), 0.0));

    // hind legs, up on the front board
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([2.0 * s, -1.9, 2.0], [1.5, 2.0, 1.6]), 0.4));
        o.push(add(k.cone([2.1 * s, -2.8, 2.6], [2.2 * s, -4.8, 3.6], 1.25, 0.95), 0.25));
        o.push(add(k.cone([2.2 * s, -4.8, 3.6], [2.1 * s, -7.6, 4.2], 0.95, 0.68), 0.15));
        o.extend(trotter(k.p(2.1 * s, -7.7, 4.25), v(0.05 * s, -1.0, 0.25), v(0.0, 0.0, 1.0), 0.72));
    }

    // left arm: elbow on the side board, the stick in the trotter
    o.push(add(k.cone([1.9, -0.3, 6.9], [4.0, -0.7, 4.7], 1.05, 0.85), 0.35));
    o.push(add(k.cone([4.0, -0.7, 4.7], [3.45, -2.4, 5.45], 0.85, 0.68), 0.12));
    o.extend(trotter(k.p(3.45, -2.5, 5.5), v(-0.25, -1.0, 0.35), v(0.0, 0.0, 1.0), 0.72));
    let (butt, tip) = (v(3.65, 1.6, 12.4), v(1.7, -10.9, 16.0));
    let stick = cfg.r_haft(0.48);
    o.push(add(Cone(butt, tip, stick, cfg.r_haft(0.45)), 0.05));

    // the carrot on its string: the point touches the nose of the piglet
    let top = v(1.7, -10.9, 9.5);
    let string = cfg.r_haft(0.45);
    o.push(add(Cone(tip, top, string, string), 0.05));
    o.push(add(Cone(top, v(1.0, -10.95, 6.9), 0.66, 0.36), 0.05));
    let leaf = cfg.r_feature(0.33);
    for d in [v(0.75, 0.1, 1.1), v(-0.7, 0.2, 1.1), v(0.0, 0.8, 1.0)] {
        o.push(add(Cone(top, top + d, leaf, leaf), 0.05));
    }

    // right arm: the apple, bitten into
    o.push(add(k.cone([-1.9, -0.4, 6.9], [-3.5, -2.1, 5.9], 1.05, 0.82), 0.35));
    o.push(add(k.cone([-3.5, -2.1, 5.9], [-2.1, -3.7, 6.9], 0.82, 0.66), 0.12));
    o.extend(trotter(k.p(-2.1, -3.7, 6.9), v(0.15, -0.35, 0.9), v(0.0, 1.0, 0.0), 0.7));
    o.push(add(k.ell([-1.9, -4.3, 8.3], [1.05, 1.05, 0.95]), 0.03));
    o.push(sub(k.sphere([-2.75, -5.05, 8.05], 0.55), 0.03));
    o.push(add(k.cone([-2.1, -4.5, 9.0], [-2.4, -4.8, 9.75], cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.03));

    // rope round the neck with the price
    o.push(add(Ring(k.p(0.0, -0.35, 7.9), v(0.0, -0.2, 1.0).unit(), 2.05, 0.4), 0.03));
    let m = rot(8.0, 0.0, 10.0);
    o.push(add(k.cuboid_r([0.9, -2.5, 6.6], [0.8, 0.42, 1.0], 0.1, m), 0.0));
    if !cfg.fdm {
        let face = Local::new(k.p(0.9, -2.5, 6.6), m, 1.0);
        o.extend([0.35, -0.2].map(|z| sub(face.cuboid([0.0, -0.45, z], [0.5, 0.2, 0.12], 0.03), 0.0)));
    }
    o
}

/// The piglet between the shafts, on its hind legs, both forelegs over the bar, its eyes on the carrot.
fn puller(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(0.0, -8.1, PH), M3::ID, 1.0);
    let lean = rot(12.0, 0.0, 0.0);
    let mut o = vec![
        add(k.ell_r([0.0, 0.0, 3.2], [1.4, 1.3, 1.75], lean), 0.0),
        add(k.ell_r([0.0, -0.4, 4.4], [1.2, 1.1, 1.25], lean), 0.3),
    ];
    for (s, y) in [(-1.0, 0.8), (1.0, -0.8)] {
        o.push(add(k.cone([0.7 * s, 0.1, 2.4], [0.85 * s, y, 0.4], 0.75, 0.52), 0.2));
        o.push(add(k.cone([0.95 * s, -0.6, 4.9], [1.45 * s, -1.95, 4.8], 0.6, 0.52), 0.15));
    }
    let h = Local::new(k.p(0.0, -0.85, 6.1), rot(4.0, 0.0, 12.0), 1.3);
    o.extend(head(cfg, &h, Ears::Up));
    o.extend(curl(cfg, &k, [0.0, 0.9, 2.6]));
    o
}

/// The piglet beside the cart, trotting off with the cleaver in its mouth.
fn robber(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-9.3, -3.4, PH), rot(0.0, 0.0, 5.0), 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.3, 2.3], [1.4, 2.0, 1.4]), 0.0),
        add(k.ell([0.0, -1.0, 2.5], [1.25, 1.3, 1.3]), 0.3),
    ];
    for (s, front, hind) in [(-1.0, -1.9, 1.1), (1.0, -0.8, 2.0)] {
        o.push(add(k.cone([0.7 * s, -1.2, 1.7], [0.8 * s, front, 0.4], 0.65, 0.5), 0.15));
        o.push(add(k.cone([0.7 * s, 1.3, 1.8], [0.8 * s, hind, 0.4], 0.75, 0.5), 0.15));
    }
    let h = Local::new(k.p(0.0, -2.3, 3.6), k.r * rot(3.0, 0.0, 0.0), 1.25);
    o.extend(head(cfg, &h, Ears::Up));
    o.extend(curl(cfg, &k, [0.0, 2.1, 2.9]));
    // handle across the mouth, blade toward the cart
    let r = cfg.r_haft(0.5) / h.s;
    let t = cfg.pick(0.42, 0.55) / h.s;
    o.push(add(h.cone([-1.35, -1.15, -0.8], [1.0, -1.15, -0.8], r, r), 0.03));
    o.push(add(h.cuboid([1.85, -1.15, -1.1], [1.05, t, 0.8], 0.05), 0.0));
    if !cfg.fdm {
        o.push(sub(h.disc([2.55, -2.0, -0.65], [2.55, 0.0, -0.65], 0.2, 0.2, 0.02), 0.02));
    }
    o
}

/// The third piglet, half out of its sack; the cord that tied it lies in front.
fn sacked(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(9.2, 3.6, PH), rot(0.0, 0.0, 4.0), 1.0);
    let n = std::sync::Arc::new(Noise3::new(0.8, 41));
    let creases = move |p: V3| 0.22 * n.at(p);
    let mut o = vec![
        add(Displace(k.ell([0.0, 1.9, 1.4], [1.95, 2.9, 1.65]), creases.clone(), 0.3), 0.0),
        add(Displace(k.disc([0.0, 0.3, 1.5], [0.0, -1.2, 1.6], 1.4, 1.8, 0.3), creases, 0.3), 0.4),
        // the bottom corners of the sack
        add(k.cone([0.9, 3.9, 1.0], [1.4, 4.7, 0.8], 0.7, 0.5), 0.3),
        add(k.cone([-0.9, 3.9, 1.0], [-1.4, 4.7, 0.8], 0.7, 0.5), 0.3),
        add(k.ell([0.0, -1.6, 1.95], [1.2, 1.6, 1.2]), 0.0),
    ];
    for (s, y) in [(-1.0, -3.6), (1.0, -3.0)] {
        o.push(add(k.cone([0.75 * s, -2.0, 1.6], [0.95 * s, y, 0.4], 0.62, 0.5), 0.15));
    }
    let h = Local::new(k.p(0.0, -2.8, 3.1), k.r * rot(-4.0, 0.0, -14.0), 1.25);
    o.extend(head(cfg, &h, Ears::Up));
    let r = cfg.r_feature(0.38);
    let z = PH + 0.12;
    o.push(add(vine(&[v(7.2, -3.6, z), v(7.9, -4.6, z), v(9.4, -4.4, z), v(10.4, -5.2, z), v(9.7, -5.9, z)], &[r; 5]), 0.0));
    o
}

/// The clog the butcher has lost.
fn clog(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-9.1, 7.6, PH), rot(0.0, 0.0, -28.0), 1.0);
    vec![
        add(k.ell([0.0, -0.9, 0.75], [1.15, 1.7, 1.05]), 0.0),
        add(k.cone([0.0, -2.0, 0.8], [0.0, -2.7, 1.35], 0.6, cfg.r_feature(0.4)), 0.3), // turned-up toe
        add(k.ell([0.0, 1.0, 0.8], [1.05, 1.3, 1.15]), 0.4),
        sub(k.ell([0.0, 0.95, 1.95], [0.6, 0.9, 1.2]), 0.05),
    ]
}

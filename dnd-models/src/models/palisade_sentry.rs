//! Palisade Sentry (#1804), half-orc, Medium NPC, 25 mm base: he hits his neck, eyes shut. The mosquito sits on his helmet by then,
//! and in the pool before the stakes something has opened its eyes.
use crate::geom::{basis, linspace, rot, v, UP, V3};
use crate::kits::arctic::hand;
use crate::kits::city::{brows, leg};
use crate::kits::faces::pointed_ears;
use crate::kits::folk::*;
use crate::kits::marsh_folk::{mire, rod_arm, MUD, POOL};
use crate::kits::person::skull;
use crate::noise::Noise3;
use crate::sdf::{add, smax, sub, Cone, Displace, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Middle of the crocodile's head in the pool.
const LURK: (f64, f64) = (-2.6, -8.0);

// ---------------------------------------------------------------- frames

/// Trunk from the pelvis up; shoulders at (3.1, 0.1, 6.8).
fn trunk() -> Local {
    Local(at(-0.6, 1.9, MUD + 9.5), rot(0.0, 0.0, 8.0) * rot(5.0, 4.0, 0.0), 1.06)
}
/// Head pulled in and bent to the side that is bitten.
fn head_frame() -> Local {
    Local(trunk().p(0.25, -0.9, 10.5), rot(0.0, 0.0, 16.0) * rot(10.0, 14.0, 0.0), 1.04)
}
fn spear() -> (V3, V3) {
    (at(-6.7, -1.4, 0.2), at(-6.0, -0.4, 24.0))
}
/// The stakes: foot, height, lean.
const STAKES: [[f64; 5]; 4] = [[9.3, 1.6, 12.0, 0.03, -0.05], [7.7, 4.6, 13.6, -0.03, 0.04], [5.4, 7.3, 12.4, 0.04, 0.03], [2.6, 9.2, 13.2, -0.03, 0.02]];
fn stake(i: usize, z: f64) -> V3 {
    let s = STAKES[i];
    at(s[0] + s[3] * z, s[1] + s[4] * z, z)
}

// ---------------------------------------------------------------- palisade

fn palisade(cfg: &Cfg) -> Vec<Op> {
    let amp = cfg.pick(0.12, 0.08);
    let mut o = Vec::new();
    for (i, s) in STAKES.into_iter().enumerate() {
        let bark = Noise3::new(1.1, 1804 + i as u64);
        let (a, b, c) = (stake(i, -0.4), stake(i, s[2] - 3.0), stake(i, s[2]));
        let grain = move |p: V3| amp * (9.0 * (p[1] - a[1]).atan2(p[0] - a[0]) + 1.6 * bark.at(p)).sin() + 0.1 * bark.at(p);
        o.push(add(Displace(Cone(a, b, 1.45, 1.28), grain, 0.25), 0.15));
        // cut to a point with four blows of the axe
        o.push(add(Cone(b - UP * 0.1, c, 1.27, cfg.pick(0.24, 0.44)), 0.05));
        for k in cfg.choose(vec![0.4, 1.9, 3.4, 4.9], vec![]) {
            let d = v(f64::cos(k), f64::sin(k), 0.45).unit();
            o.push(sub(Disc(mix(b, c, 0.32) + d * 0.72, mix(b, c, 0.32) + d * 2.0, 1.6, 0.05), 0.04));
        }
    }
    // rails behind, lashed with rope
    let r = cfg.pick(0.34, 0.46);
    for z in [3.6, 8.2] {
        for i in 0..3 {
            o.push(add(Cone(stake(i, z), stake(i + 1, z + 0.2), 0.62, 0.58), 0.1));
        }
        for i in 0..4 {
            for h in cfg.choose(vec![-0.55, 0.0, 0.55], vec![-0.4, 0.4]) {
                o.push(add(hoop(stake(i, z + h), v(0.06 * h, 0.1, 1.0), 1.4, r), 0.06));
            }
        }
    }
    // short stakes that point outward, at his left
    for (x, y) in [(9.6, -2.6), (8.0, -6.2)] {
        let a = at(x - 1.0, y + 0.8, 0.0);
        let d = v(0.42, -0.5, 1.0).unit();
        o.push(add(Cone(a, a + d * 3.6, 0.85, 0.75), 0.15));
        o.push(add(Cone(a + d * 3.5, a + d * 5.6, 0.75, cfg.pick(0.22, 0.44)), 0.05));
    }
    o
}

/// Wicker shield against the stakes: withies woven round ribs, a rim, a boss of wood.
fn shield(cfg: &Cfg) -> Vec<Op> {
    let n = v(0.25, -0.86, 0.4).unit();
    let l = Local(at(6.8, 0.5, MUD + 3.35), basis(n, UP), 1.0);
    let (big, th) = (3.15, cfg.pick(0.34, 0.45));
    let rows = cfg.pick(0.62, 0.95);
    let weave = move |p: V3| {
        let q = l.local(p);
        let row = (q[1] / rows).floor();
        let t = (q[1] / rows - row - 0.5) * 2.0;
        let over = 0.17 * (std::f64::consts::PI * (q[0] / 0.95 + row)).cos() + 0.14 * (1.0 - t * t).max(0.0).sqrt();
        let rho = q[0].hypot(q[1]);
        let z = q[2] + 0.055 * rho * rho - 0.25;
        smax(rho - big, z.abs() - th - over, 0.1) * 0.75
    };
    let e = l.r.extent(v(3.3, 3.3, 1.2));
    let mut o = vec![add(Func(weave, l.c - e, l.c + e), 0.05)];
    let rim: Vec<[f64; 3]> = linspace(0.0, 360.0, 33).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [3.12 * s, 3.12 * c, -0.28] }).collect();
    o.push(add(l.tube(&rim, &[cfg.pick(0.46, 0.55)]), 0.05));
    for a in linspace(0.0, 337.5, cfg.choose(16, 8)) {
        // the withy that binds the rim
        let (s, c) = a.to_radians().sin_cos();
        o.push(add(hoop(l.p(3.12 * s, 3.12 * c, -0.28), l.dir(c, -s, 0.25), cfg.pick(0.46, 0.55), cfg.pick(0.23, 0.32)), 0.05));
    }
    o.push(add(l.ell([0.0, 0.0, 0.3], [1.05, 1.05, 0.95]), 0.08));
    o.push(add(l.sphere([0.0, 0.0, 1.2], cfg.pick(0.36, 0.46)), 0.06));
    o
}

/// Warning post: a skull on a stake, a cord with feathers, a board without words: nobody who comes here reads.
fn warning(cfg: &Cfg) -> Vec<Op> {
    let (a, b) = (at(4.4, -7.6, 0.0), at(4.1, -7.2, 5.6));
    let mut o = vec![add(Cone(a, b, 0.72, 0.6), 0.12)];
    let m = rot(0.0, 0.0, 6.0) * rot(6.0, -8.0, 0.0);
    o.extend(skull(cfg, b + UP * 1.0, m, 0.8, false));
    let r = cfg.pick(0.32, 0.44);
    // cross stick with teeth and a feather
    let (p, q) = (at(2.4, -7.7, 3.6), at(6.1, -7.6, 4.0));
    o.push(add(Cone(p, q, r + 0.06, r + 0.02), 0.06));
    o.push(add(hoop(mix(a, b, 0.67), v(0.3, 0.2, 1.0), 0.72, r), 0.06));
    for (k, len) in cfg.choose(vec![(0.05, 1.5), (0.22, 1.0), (0.8, 1.1), (0.96, 1.6)], vec![(0.06, 1.3), (0.94, 1.5)]) {
        let c = mix(p, q, k);
        o.push(add(Cone(c, c - UP * 0.5, r - 0.06, r - 0.04), 0.05));
        o.push(add(Cone(c - UP * 0.5, c - UP * len + v(0.1, -0.1, 0.0), cfg.pick(0.38, 0.48), cfg.pick(0.22, 0.42)), 0.05));
    }
    o
}

/// Crocodile: eyes, brow and nostrils over the water, a few scutes of the back.
fn lurker(cfg: &Cfg) -> Vec<Op> {
    // its nose toward him
    let l = Local(at(LURK.0, LURK.1, POOL - 0.1), rot(0.0, 0.0, 128.0), 1.0);
    let mut o = vec![add(union![0.4; l.ell([0.0, 0.9, 0.05], [1.35, 1.5, 0.55]), l.ell([0.0, -1.1, 0.0], [0.8, 1.7, 0.42]), l.ell([0.0, -2.35, 0.08], [0.72, 0.6, 0.45])], 0.1)];
    for s in SIDES {
        o.push(add(l.ell([0.72 * s, 0.35, 0.6], [0.5, 0.62, 0.55]), 0.1));
        o.push(add(l.sphere([0.3 * s, -2.45, 0.42], cfg.pick(0.32, 0.4)), 0.08));
        if !cfg.fdm {
            o.push(sub(l.sphere([0.32 * s, -2.55, 0.75], 0.15), 0.04));
            // slit of the pupil
            o.push(sub(l.cone([1.12 * s, 0.12, 0.45], [1.12 * s, 0.12, 0.85], 0.1, 0.1), 0.03));
        }
    }
    for (y, h) in [(1.7, 0.62), (2.5, 0.55), (3.3, 0.42)] {
        for x in SIDES {
            o.push(add(l.cone([0.42 * x, y, 0.0], [0.42 * x, y + 0.2, h + 0.2], 0.42, cfg.pick(0.22, 0.42)), 0.12));
        }
    }
    o
}

// ---------------------------------------------------------------- the sentry

type Cloth = Gown<fn(f64, f64) -> f64>;

/// Coat stuffed with reeds: upright rolls, tied down by cords.
fn padding() -> Cloth {
    fn reeds(a: f64, z: f64) -> f64 {
        let tie = [-2.2f64, 0.0, 2.6, 5.0].iter().fold(9.0f64, |m, t| m.min((z - t).abs()));
        0.24 * (9.0 * a).cos().abs().sqrt() - 0.3 * (1.0 - tie / 0.55).max(0.0)
    }
    let rows = vec![[-3.6, 3.7, 3.3, 0.0, 0.1], [-1.6, 3.5, 3.1, 0.0, 0.05], [0.6, 3.2, 2.8, 0.0, 0.0], [3.0, 3.25, 2.75, 0.0, 0.0], [5.2, 3.4, 2.65, 0.0, 0.0], [6.7, 2.9, 2.1, 0.0, 0.05], [7.7, 1.9, 1.7, 0.0, 0.05]];
    Gown { rows, folds: reeds, frame: trunk() }
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (t, l, g) = (trunk(), head_frame(), padding());
    let mut o = Vec::new();
    for (s, x, y, k) in [(-1.0, -2.9, 0.9, -0.4), (1.0, 2.4, 0.4, 0.45)] {
        o.extend(leg(cfg, t.p(1.3 * s, 0.0, -0.6), at(x, y, MUD + 1.05), v(k, -1.0, 0.0), v(k, -1.0, 0.0), (4.4, 4.3), 1.08, true).0);
        // mud that he has stood in for hours
        o.push(add(Ellipsoid(at(x + 0.5 * k, y - 0.6, MUD), v(1.7, 2.3, 0.5), rot(0.0, 0.0, 25.0 * k)), 0.3));
    }
    let r = cfg.pick(0.3, 0.42);
    let ties: Vec<Op> = [-2.2, 2.6, 5.0].iter().map(|&z| add(g.band(0.0, 360.0, z, 0.12, r), 0.06)).collect();
    let belt = g.band(0.0, 360.0, 0.0, 0.3, cfg.pick(0.52, 0.6));
    let (b, n) = g.on(4.0, 0.0, 0.75);
    // reeds that stick out below the hem
    let mut straw = Vec::new();
    for a in linspace(0.0, 345.0, cfg.choose(24, 10)) {
        let (p, out) = g.on(a, -3.4, -0.35);
        let k = 0.75 + 0.3 * (0.23 * a).sin();
        straw.push(add(Cone(p, p - UP * k + out * 0.28, cfg.pick(0.34, 0.5), cfg.pick(0.27, 0.45)), 0.06));
    }
    o.push(add(g, 0.25));
    o.extend(ties);
    o.extend(straw);
    o.push(add(belt, 0.08));
    o.push(add(hoop(b, n, 0.7, cfg.pick(0.3, 0.42)), 0.05));
    o.push(add(Cone(t.p(0.0, 0.1, 6.8), l.p(0.0, 0.4, -1.1), 1.75, 1.55), 0.45));
    // horn at the right hip, on a strap over the left shoulder
    let g = padding();
    o.push(add(curve(&g.line(&[(66.0, 6.9), (38.0, 5.6), (8.0, 3.9), (-28.0, 2.0), (-52.0, 0.5)], 0.25), &[r + 0.04]), 0.07));
    let (q, m) = g.on(-58.0, -0.7, 0.95);
    let side = m.cross(UP).unit();
    let line = [q + side * 1.9 + UP * 1.0, q + side * 1.1 - UP * 0.2 + m * 0.2, q - UP * 0.65 + m * 0.25, q - side * 1.2 - UP * 0.3 + m * 0.15, q - side * 1.9 + UP * 0.55];
    o.push(add(curve(&line, &[0.95, 0.82, 0.66, 0.5, 0.38]), 0.12));
    let d = (line[0] - line[1]).unit();
    o.push(add(hoop(line[0] + d * 0.45, d, 0.88, cfg.pick(0.26, 0.36)), 0.05));
    o.push(sub(Sphere(line[0] + d * 1.05, 0.72), 0.05));
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let (a, b) = spear();
    let r = cfg.r_haft(0.5);
    let d = (b - a).unit();
    let mut o = vec![add(Cone(a, b, r + 0.04, r), 0.05)];
    // head of the spear: a leaf of flint, bound on with sinew
    let m = basis(d, v(1.0, 0.3, 0.0));
    let k = Local(b, m, 1.0);
    o.push(add(union![0.15; k.ell([0.0, 0.0, 1.5], [cfg.pick(0.4, 0.5), 1.05, 1.9]), k.cone([0.0, 0.0, 2.0], [0.0, 0.0, 4.2], 0.55, cfg.pick(0.2, 0.42))], 0.05));
    for z in cfg.choose(vec![-0.9, -0.4, 0.1], vec![-0.7, 0.0]) {
        o.push(add(hoop(k.p(0.0, 0.0, z), d, r + 0.1, cfg.pick(0.28, 0.4)), 0.05));
    }
    let (p, e, w) = rod_arm(cfg, -1.0, t.p(-3.0, 0.1, 6.6), mix(a, b, 0.54), a - b, r, v(-0.9, 0.7, -0.8), (4.4, 4.2));
    o.extend(p);
    // left hand flat on the neck, the elbow high
    let l = head_frame();
    let c = mix(t.p(0.0, 0.1, 6.8), l.p(0.0, 0.4, -1.1), 0.62) + t.dir(0.86, -0.42, 0.25) * 2.0;
    let f = t.dir(-0.35, 0.9, 0.3).unit();
    let sh = t.p(3.0, 0.1, 6.6);
    let (e2, w2) = two_bone(sh, c - f * 1.1 + t.dir(0.3, -0.1, 0.1), 4.4, 4.2, t.dir(1.0, -0.6, 0.35));
    o.extend(sleeved(cfg, sh, e2, w2, 1.1));
    o.push(add(Cone(w2, c, 0.72, 0.64), 0.2));
    o.extend(hand(cfg, c, f, t.dir(-0.9, -0.3, -0.1), 1.2, true, [(10.0, 1.0), (10.0, 1.05), (12.0, 1.0), (14.0, 0.95)], 0.0));
    // wrappings of the forearms
    for (e, w) in [(e, w), (e2, w2)] {
        for k in cfg.choose(vec![0.42, 0.54, 0.66, 0.78], vec![0.48, 0.72]) {
            o.push(add(hoop(mix(e, w, k), (w - e).unit() + v(0.1, 0.1, 0.0), 1.08 - 0.42 * k, cfg.pick(0.3, 0.4)), 0.08));
        }
    }
    o
}

/// Low forehead, jaw with two tusks, eyes screwed up; a pot of a helmet that was made for somebody else.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Grit, (0.0, -9.0), (0.42, 0.58), 0.0);
    o.push(add(l.ell([0.0, -0.95, -1.55], [1.72, 1.35, 0.95]), 0.3)); // jaw
    o.push(sub(l.ell([0.0, -2.35, -1.25], [0.72, 0.4, 0.2]), 0.05));
    o.push(add(l.tube(&[[-1.5, -1.5, 0.75], [-0.6, -2.0, 0.55], [0.6, -2.0, 0.55], [1.5, -1.5, 0.75]], &[0.42]), 0.2));
    o.extend(brows(cfg, &l, [(0.42, 0.95), (0.42, 0.95)], 0.27));
    for s in SIDES {
        // lids pressed together, with folds at the corners
        o.push(add(l.ell([0.74 * s, -1.85, 0.05], [0.55, 0.36, 0.4]), 0.1));
        o.push(sub(l.tube(&[[0.3 * s, -2.12, -0.05], [0.74 * s, -2.22, 0.06], [1.2 * s, -1.98, -0.05]], &[cfg.pick(0.1, 0.15)]), 0.04));
        // tusks
        o.push(add(l.tube(&[[0.62 * s, -2.05, -1.6], [0.72 * s, -2.35, -1.15], [0.78 * s, -2.3, -0.62]], &[cfg.pick(0.32, 0.44), cfg.pick(0.29, 0.44), cfg.pick(0.2, 0.42)]), 0.05));
        // sideburn
        o.extend(lock(cfg, &l, &[[1.75 * s, -0.4, 0.6], [1.82 * s, -0.7, -0.5], [1.7 * s, -0.95, -1.5]], [0.0, 1.0, 0.0], 0.42, 3, (0.27, 0.22), 0.08));
    }
    o.extend(pointed_ears(cfg, &l, [1.0, 0.7, 0.5]));
    // hair that wells out from under the helmet
    o.push(add(l.ell([0.0, 0.5, 0.7], [1.95, 2.0, 1.85]), 0.1));
    for a in linspace(75.0, 285.0, cfg.choose(12, 6)) {
        let (s, c) = a.to_radians().sin_cos();
        let q = |k: f64, z: f64| [k * s, 0.4 - k * c, z];
        o.push(add(l.tube(&[q(1.5, 2.0), q(2.1, 1.1), q(2.2, 0.0), q(2.35, -1.0 + 0.3 * (0.07 * a).sin())], &[cfg.pick(0.4, 0.55), cfg.pick(0.4, 0.55), cfg.pick(0.36, 0.52), cfg.pick(0.26, 0.46)]), 0.12));
    }
    // helmet
    let m = Local(l.p(-0.15, 0.1, 2.35), l.r * rot(-4.0, -9.0, 0.0), 1.04);
    o.push(add(m.ell([0.0, 0.0, 0.0], [1.45, 1.5, 1.35]), 0.05));
    o.push(add(m.disc([0.0, 0.0, -0.55], [0.0, 0.0, -0.05], 1.75, 1.6, 0.12), 0.05));
    for a in cfg.choose(vec![0.0, 90.0], vec![0.0]) {
        // two bands crossing at the top, rivets
        let line: Vec<[f64; 3]> = linspace(-88.0, 88.0, 11).map(|b: f64| { let (s, c) = b.to_radians().sin_cos(); let (u, w) = f64::to_radians(a).sin_cos(); [1.5 * s * w, 1.54 * s * u, 1.4 * c] }).collect();
        o.push(add(m.tube(&line, &[cfg.pick(0.27, 0.38)]), 0.05));
    }
    for a in linspace(-150.0, 180.0, cfg.choose(12, 6)) {
        let (s, c) = a.to_radians().sin_cos();
        o.push(add(m.sphere([1.66 * s, -1.66 * c, -0.3], cfg.pick(0.26, 0.4)), 0.04));
    }
    // strap: too short, it cuts in under the lip
    for s in SIDES {
        o.push(add(curve(&[m.p(1.6 * s, -0.2, -0.35), l.p(1.98 * s, -0.55, 0.6), l.p(1.85 * s, -0.95, -1.0), l.p(1.1 * s, -1.75, -2.1), l.p(0.0, -2.1, -2.35)], &[cfg.pick(0.28, 0.4)]), 0.05));
    }
    o.extend(mosquito(cfg, &m));
    o
}

/// Mosquito on the top of the helmet, legs apart, wings folded: as large as his ear.
fn mosquito(cfg: &Cfg, m: &Local) -> Vec<Op> {
    let l = Local(m.p(0.0, 0.0, 1.35), rot(0.0, 0.0, -35.0), 1.0);
    let t = cfg.pick(0.25, 0.42);
    let mut o = vec![
        add(l.ell([0.0, -0.35, 1.25], [0.5, 0.65, 0.55]), 0.1),
        add(l.sphere([0.0, -1.15, 1.2], cfg.pick(0.4, 0.5)), 0.08),
        // body, round with blood
        add(l.ell_r([0.0, 1.05, 1.05], [0.56, 1.25, 0.58], rot(-12.0, 0.0, 0.0)), 0.1),
        // sting, down to the iron: it tries that as well
        add(l.tube(&[[0.0, -1.35, 1.1], [0.0, -1.75, 0.5], [0.0, -1.75, -0.35]], &[t]), 0.05),
    ];
    for s in SIDES {
        o.push(add(l.ell_r([0.55 * s, 1.15, 1.75], [0.62, 1.75, cfg.pick(0.25, 0.4)], rot(-10.0, 24.0 * s, 14.0 * s)), 0.08));
        for (y, dx, dy) in cfg.choose(vec![(-0.6, 1.2, -1.1), (-0.3, 1.35, 0.1), (0.0, 1.2, 1.2)], vec![(-0.5, 1.15, -0.9), (0.0, 1.15, 1.0)]) {
            let z = -0.35 - 0.12 * (dx * dx + dy * dy);
            o.push(add(l.tube(&[[0.3 * s, y, 1.1], [0.95 * s, 0.5 * (y + dy), 1.5], [dx * s, dy, z]], &[t]), 0.05));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const POOLS: &[[f64; 4]] = &[[LURK.0, LURK.1, 4.6, 2.9], [-8.6, 2.8, 1.8, 2.4]];
    const RINGS: &[(f64, f64)] = &[LURK];
    let mut ops = vec![mire(cfg, DIAM, 1804, POOLS, RINGS)];
    ops.extend(lurker(cfg));
    ops.extend(palisade(cfg));
    ops.extend(shield(cfg));
    ops.extend(warning(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    let crown = head_frame().p(0.0, 0.1, 3.75)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}

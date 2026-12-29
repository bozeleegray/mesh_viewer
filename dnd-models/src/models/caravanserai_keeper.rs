//! Caravanserai Keeper (#1753), dwarf, Medium NPC, 25 mm base: the bar is down behind her, her arms are folded over the guest
//! book, and nobody comes in before the fee is agreed. One guest has not paid: a desert fox in the saddlebag at her feet.
use crate::bases::{base_dims, Stones};
use crate::geom::{linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::arctic::hand;
use crate::kits::desert_folk::{bracelets, sash, Headcloth};
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::*;
use crate::noise::Noise2;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Height of the street and of the threshold, and where its front edge runs.
const STREET: f64 = 0.45;
const SILL: f64 = 1.35;
const EDGE: f64 = -3.9;
/// The gate: x and y of the jambs (half their width in `JAMB`), and the bar before them.
const JAMB_X: f64 = 6.9;
const JAMB_Y: f64 = 6.0;
const JAMB: f64 = 1.35;
const BAR_Y: f64 = 3.95;
const BAR_Z: f64 = 9.6;

// ---------------------------------------------------------------- frames

fn trunk() -> Local {
    Local(at(0.0, 0.3, SILL + 6.9), rot(-2.0, 0.0, 0.0), 1.0)
}
/// Chin up, turned to whoever has just named his price.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.45, 10.1), rot(0.0, 0.0, 14.0) * rot(-5.0, 4.0, 0.0), 1.05)
}
/// Shoulder, elbow and wrist: the left forearm lies over the right one.
fn arm_line(s: f64) -> [V3; 3] {
    let t = trunk();
    if s < 0.0 {
        [t.p(-3.2, 0.1, 6.2), t.p(-4.7, -2.4, 2.75), t.p(-1.1, -4.85, 3.35)]
    } else {
        [t.p(3.2, 0.1, 6.2), t.p(4.7, -2.4, 3.55), t.p(1.2, -5.05, 4.75)]
    }
}
/// The guest book against her chest: x across it, y up along the spine, z away from her.
fn book_frame() -> Local {
    let t = trunk();
    Local(t.p(0.0, -3.4, 4.7), t.r * rot(0.0, 5.0, 0.0) * M3([v(1.0, 0.0, 0.0), UP, v(0.0, -1.0, 0.0)]), 1.0)
}

// ---------------------------------------------------------------- base

/// Paving of the street, and the worn step of the gate above it.
fn stones(cfg: &Cfg) -> Op {
    let (street, sill, worn) = (Stones::new(3.2, 1753, 0.5, STREET), Stones::new(4.6, 1754, 0.45, 0.3), Noise2::new(0.9, 1755));
    let fine = cfg.pick(0.05, 0.0);
    ground(base_dims(DIAM).2, 2.0, move |x, y| {
        // trodden hollow in the middle of the step
        let hollow = 0.3 * (-(x * x) / 9.0 - (y - EDGE).powi(2) / 5.0).exp();
        let k = smoothstep(EDGE - 0.12, EDGE + 0.12, y);
        street.at(x, y) * (1.0 - k) + (SILL - 0.3 + sill.at(x, y) - hollow) * k + fine * worn.at(x, y)
    })
}

/// Two jambs of sun-dried brick under patchy plaster, the bar in its iron brackets, the lamp on the lower jamb.
fn gate(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (s, top) in [(-1.0, 17.0), (1.0, 11.6)] {
        let l = Local(at(JAMB_X * s, JAMB_Y, SILL - 0.4), M3::ID, 1.0);
        o.push(add(l.cuboid([0.0, 0.0, 0.5 * top], [JAMB, JAMB, 0.5 * top], 0.22), 0.05));
        o.push(add(l.cuboid([0.0, 0.0, 0.7], [JAMB + 0.22, JAMB + 0.22, 0.8], 0.2), 0.06)); // plinth
        o.push(add(l.cuboid([0.0, 0.0, top - 0.35], [JAMB + 0.25, JAMB + 0.25, 0.4], 0.15), 0.05)); // cap
        // where the plaster has come off, the courses show
        let g = cfg.pick(0.12, 0.17);
        let y = -JAMB - 0.02;
        for (i, z) in [2.6, 3.7, 4.8, 5.9].into_iter().enumerate() {
            let (a, b) = (-1.0 + 0.25 * (i % 2) as f64, 0.95 - 0.3 * (i % 3) as f64);
            o.push(sub(l.cone([a, y, z], [b, y, z], g, g), 0.03));
            let x = if i % 2 == 0 { -0.1 } else { 0.35 };
            if i < 3 {
                o.push(sub(l.cone([x, y, z], [x, y, z + 1.1], g, g), 0.03));
            }
        }
        // bracket: a hook of flat iron on a plate, open at the top
        let k = Local(at(JAMB_X * s, 0.0, BAR_Z), M3::ID, 1.0);
        let (yb, t) = (BAR_Y, cfg.pick(0.32, 0.45));
        o.push(add(k.cuboid([0.0, JAMB_Y - JAMB, 0.0], [0.62, 0.4, 1.6], 0.1), 0.04));
        o.push(add(k.cuboid([0.0, 0.5 * (yb - 1.0 + JAMB_Y - JAMB), -1.1], [0.55, 0.5 * (JAMB_Y - JAMB - yb + 1.0) + 0.1, t], 0.1), 0.05));
        o.push(add(k.cuboid([0.0, yb - 1.0, -0.2], [0.55, t, 1.15], 0.1), 0.05));
        // brace down to the wall, so that the hook does not end in the air
        o.push(add(k.cone([0.0, yb - 0.7, -1.2], [0.0, JAMB_Y - JAMB + 0.1, -3.0], t + 0.1, t + 0.1), 0.08));
    }
    // the bar, squared with the adze
    let b = Local(at(0.0, BAR_Y, BAR_Z), M3::ID, 1.0);
    o.push(add(b.cuboid([0.0, 0.0, 0.0], [8.9, 0.68, 0.82], 0.16), 0.03));
    for s in [-1.0, 1.0] {
        for x in [5.4, 8.35] {
            o.push(add(b.cuboid([s * x, 0.0, 0.0], [0.34, 0.68 + cfg.pick(0.2, 0.26), 0.82 + cfg.pick(0.2, 0.26)], 0.12), 0.03)); // iron bands
        }
        if !cfg.fdm {
            for (z, x0) in [(0.35, 2.9), (-0.25, 3.3)] {
                o.push(sub(b.tube(&[[s * x0, -0.7, z], [s * 4.0, -0.7, z - 0.1], [s * 4.9, -0.7, z + 0.05]], &[0.08]), 0.03));
            }
        }
    }
    o.extend(lamp(cfg, &Local(at(JAMB_X, JAMB_Y, SILL - 0.4 + 11.65), rot(0.0, 0.0, -28.0), 1.0)));
    o
}

/// Oil lamp with a long spout, a handle and a flame.
fn lamp(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.disc([0.0, 0.0, -0.2], [0.0, 0.0, 0.5], 0.95, 0.6, 0.12), 0.08),
        add(l.ell([0.0, 0.0, 1.15], [1.35, 1.3, 0.85]), 0.12),
        add(l.tube(&[[0.0, -0.9, 1.0], [0.0, -1.7, 1.25], [0.0, -2.3, 1.75]], &[0.62, 0.5, 0.52]), 0.12),
        add(l.disc([0.0, 0.0, 1.8], [0.0, 0.0, 2.1], 0.72, 0.6, 0.1), 0.06),
        add(l.sphere([0.0, 0.0, 2.35], cfg.pick(0.36, 0.44)), 0.06),
        add(hoop(l.p(0.0, 1.55, 1.3), l.dir(1.0, 0.0, 0.0), 0.72, cfg.pick(0.32, 0.45)), 0.08),
    ];
    let a = l.p(0.0, -2.4, 1.9);
    o.push(add(Ellipsoid(a + UP * 0.45, v(0.46, 0.46, 0.72), M3::ID), 0.08));
    o.push(tongue(cfg, a + UP * 0.6, l.dir(0.3, 1.0, 0.0) * 0.35, 1.7, 0.36));
    o
}

/// One saddlebag in the frame l (on its bottom, the flap toward -y): half width w, height h.
fn saddlebag(cfg: &Cfg, l: &Local, w: f64, h: f64, open: bool) -> Vec<Op> {
    let mut o = vec![add(union![0.7; l.cuboid([0.0, 0.0, 0.45 * h], [w, 1.15, 0.45 * h], 0.6), l.ell([0.0, -0.35, 0.36 * h], [0.95 * w, 1.3, 0.38 * h])], 0.08)];
    let r = cfg.pick(0.3, 0.42);
    if open {
        // the mouth gapes: a hollow with a thick rim, the flap thrown back
        o.push(sub(l.ell([0.0, 0.0, h], [w - 0.5, 0.75, 1.1]), 0.1));
        let rim: Vec<[f64; 3]> = linspace(0.0, 360.0, 21).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [(w - 0.2) * s, -1.0 * c, 0.93 * h + 0.15 * c * c] }).collect();
        o.push(add(l.tube(&rim, &[r + 0.05]), 0.08));
        o.push(add(l.cuboid_r([0.0, 1.35, 0.72 * h], [0.85 * w, cfg.pick(0.32, 0.42), 0.32 * h], 0.2, rot(-12.0, 0.0, 0.0)), 0.12));
    } else {
        // flap with a bound edge, a strap and a buckle
        o.push(add(l.cuboid_r([0.0, -1.3, 0.62 * h], [0.88 * w, cfg.pick(0.34, 0.44), 0.3 * h], 0.2, rot(8.0, 0.0, 0.0)), 0.08));
        let edge = [[-0.88 * w, -1.45, 0.75 * h], [-0.8 * w, -1.62, 0.36 * h], [0.0, -1.68, 0.3 * h], [0.8 * w, -1.62, 0.36 * h], [0.88 * w, -1.45, 0.75 * h]];
        o.push(add(l.tube(&edge, &[r]), 0.06));
        o.push(add(l.tube(&[[0.0, -1.35, 0.9 * h], [0.0, -1.72, 0.5 * h], [0.0, -1.62, 0.14 * h]], &[cfg.pick(0.34, 0.46)]), 0.05));
        o.push(add(hoop(l.p(0.0, -1.85, 0.34 * h), l.dir(0.0, 1.0, 0.1), 0.48, cfg.pick(0.24, 0.36)), 0.05));
    }
    // tassels at the lower corners
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 0.9 * w, -1.1, 0.42 * h], [s * 0.98 * w, -1.5, 0.12], cfg.pick(0.34, 0.45), cfg.pick(0.5, 0.55)), 0.06));
    }
    o
}

/// The pile, with the stowaway: a sand fox, all ears.
fn baggage(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(4.9, -6.9, STREET - 0.15), rot(0.0, 0.0, 30.0), 1.0);
    let back = Local(at(8.6, -3.0, STREET - 0.15), rot(0.0, 0.0, 66.0), 1.0);
    let mut o = saddlebag(cfg, &back, 1.8, 3.4, false);
    o.extend(saddlebag(cfg, &l, 2.15, 3.5, true));
    // the band that joins them, and a rolled rug on it
    let (a, b) = (l.p(1.6, 0.9, 2.6), back.p(-1.2, 0.4, 3.1));
    for u in [-0.45, 0.45] {
        let d = v(-0.5, 0.9, 0.0) * u;
        o.push(add(curve(&[a + d, mix(a, b, 0.5) + d - UP * 0.4, b + d], &[cfg.pick(0.5, 0.56)]), 0.1));
    }
    let (p, q) = (back.p(-1.9, 0.3, 4.0), back.p(1.9, 0.3, 4.0));
    o.push(add(Disc(p, q, 0.95, 0.15), 0.08));
    let d = (q - p).unit();
    for e in [mix(p, q, 0.2), mix(p, q, 0.8)] {
        o.push(add(hoop(e, d, 0.92, cfg.pick(0.27, 0.4)), 0.05));
    }
    for (e, n) in [(p, -d), (q, d)] {
        o.push(sub(hoop(e, n, 0.5, cfg.pick(0.13, 0.18)), 0.04)); // the turns of the roll
    }

    // fox: shoulders in the bag, chin and one paw on the rim
    let f = Local(l.p(-0.1, -0.75, 4.75), l.r * rot(4.0, -7.0, -16.0), 1.05);
    o.push(add(union![0.4; l.ell([0.0, 0.1, 3.0], [1.25, 0.8, 1.2]), Cone(l.p(0.0, 0.0, 3.4), f.p(0.0, 0.3, -0.2), 0.85, 0.72)], 0.1));
    o.push(add(f.ell([0.0, 0.0, 0.0], [1.05, 0.95, 0.88]), 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(f.cone([s * 0.62, -0.1, -0.2], [s * 1.25, 0.2, -0.45], 0.5, cfg.pick(0.26, 0.42)), 0.12)); // cheek
        // ears as long as the head
        let n = rot(0.0, s * 24.0, 0.0);
        o.push(add(f.ell_r([s * 1.12, 0.2, 1.35], [0.62, cfg.pick(0.34, 0.46), 1.35], n), 0.12));
        o.push(sub(f.ell_r([s * 1.12, -0.17, 1.35], [0.36, 0.26, 0.95], n), 0.06));
        if !cfg.fdm {
            o.push(add(f.sphere([s * 0.46, -0.76, 0.12], 0.26), 0.03));
            o.push(sub(f.sphere([s * 0.45, -1.03, 0.12], 0.11), 0.02));
        }
    }
    o.push(add(f.cone([0.0, -0.6, -0.2], [0.0, -1.55, -0.42], 0.5, cfg.pick(0.28, 0.4)), 0.12));
    o.push(add(f.sphere([0.0, -1.68, -0.3], cfg.pick(0.24, 0.36)), 0.05));
    let t = cfg.pick(0.38, 0.46);
    o.push(add(l.tube(&[[0.95, -0.4, 3.2], [1.05, -1.0, 3.75], [1.1, -1.45, 3.1]], &[0.5, t + 0.06, t]), 0.08));
    o
}

/// A bowl on the step for the fee, one coin in it; the second lies beside it.
fn fee(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-5.4, -6.4, STREET - 0.1), M3::ID, 1.0);
    let mut o = vec![
        // a block of stone as a table
        add(l.cuboid_r([0.0, 0.0, 1.2], [1.9, 1.5, 1.3], 0.3, rot(0.0, 0.0, -24.0)), 0.06),
        add(l.disc([0.0, 0.0, 2.4], [0.0, 0.0, 3.8], 0.85, 1.55, 0.12), 0.06),
        add(hoop(l.p(0.0, 0.0, 3.75), UP, 1.4, cfg.pick(0.3, 0.42)), 0.05),
        sub(l.ell([0.0, 0.0, 4.0], [1.15, 1.15, 0.7]), 0.06),
    ];
    let coin = |c: V3, n: V3| {
        let (n, h) = (n.unit(), cfg.pick(0.24, 0.32));
        let mut o = vec![add(Disc(c - n * h, c + n * h, 0.62, 0.07), 0.03)];
        if !cfg.fdm {
            o.push(add(hoop(c + n * h, n, 0.48, 0.13), 0.03));
        }
        o
    };
    o.extend(coin(l.p(0.1, -0.1, 3.5), v(0.25, -0.35, 1.0)));
    o.extend(coin(l.p(2.6, -1.9, 0.75), v(0.1, -0.1, 1.0)));
    o
}

// ---------------------------------------------------------------- the keeper

type Cloth = Gown<fn(f64, f64) -> f64>;

fn robe() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.24 * (7.0 * a + 0.6 * (2.0 * a).sin()).cos() * ((1.0 - z) / 6.0).clamp(0.0, 1.0)
    }
    let rows = vec![
        [-6.2, 4.15, 3.75, 0.0, 0.1],
        [-3.0, 3.8, 3.35, 0.0, 0.1],
        [0.2, 3.45, 3.0, 0.0, 0.0],
        [2.4, 3.3, 2.75, 0.0, 0.0],
        [4.8, 3.4, 2.7, 0.0, 0.0],
        [6.6, 2.95, 2.2, 0.0, 0.1],
        [7.9, 1.7, 1.5, 0.0, 0.1],
    ];
    Gown { rows, folds, frame: trunk() }
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (t, l, g) = (trunk(), head_frame(), robe());
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        o.extend(shoe(at(1.9 * s, -1.6, SILL + 0.95), v(0.35 * s, -1.0, 0.0), 1.05));
        o.push(add(Cone(at(1.9 * s, -1.2, SILL + 1.1), at(1.7 * s, 0.2, SILL + 4.5), 1.1, 1.4), 0.2));
    }
    o.push(add(Cone(t.p(0.0, 0.2, 7.0), l.p(0.0, 0.4, -1.2), 1.6, 1.45), 0.4));
    for s in [-1.0, 1.0] {
        o.push(add(t.ell([1.25 * s, -1.75, 4.6], [1.4, 1.15, 1.25]), 0.6));
    }
    // braid along the hem and down the closing edge
    let edge = cfg.pick(0.32, 0.46);
    o.push(add(g.band(0.0, 360.0, -5.85, 0.0, edge), 0.08));
    if !cfg.fdm {
        for i in 0..36 {
            let (a, n) = g.on(10.0 * i as f64, -5.05, 0.0);
            o.push(add(Sphere(a + n * 0.02, 0.24), 0.05));
        }
    }
    for a in [-7.0, 7.0] {
        o.push(add(curve(&g.line(&[(a, -5.8), (a, -3.0), (0.9 * a, -0.2)], 0.0), &[edge]), 0.08));
    }
    o.extend(sash(cfg, &g, 0.0, 2.0, 34.0, 4.6));
    o.push(add(g, 0.2));
    // collar
    let ring: Vec<[f64; 3]> = linspace(20.0, 340.0, 15).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [1.85 * s, 0.1 - 1.7 * c, 7.45 + 0.25 * (1.0 - c)] }).collect();
    o.push(add(t.tube(&ring, &[cfg.pick(0.46, 0.55)]), 0.1));
    o
}

fn folded_arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    // the book first: the arms lie on it
    let b = book_frame();
    let mut o = book(cfg, &b, [1.95, 2.75, 0.72]);
    // corner fittings and a ribbon that marks the page
    for (x, y) in [(1.6, 2.4), (1.6, -2.4), (-1.6, 2.4), (-1.6, -2.4)] {
        o.push(add(b.cuboid([x, y, 0.62], [0.42, 0.42, 0.26], 0.12), 0.04));
    }
    o.push(add(b.tube(&[[0.5, 2.6, 0.0], [0.55, 3.1, 0.3], [0.65, 2.9, 0.95], [0.6, 2.0, 0.98]], &[cfg.pick(0.27, 0.42)]), 0.05));
    for s in [-1.0, 1.0] {
        let [sh, e, w] = arm_line(s);
        let d = (w - e).unit();
        o.extend(sleeved(cfg, sh, e, w, 1.14));
        o.extend(bracelets(cfg, e, w, 0.92, 3, 0.86));
        let c = w + d * 1.25;
        o.push(add(Cone(w, c - d * 0.2, 0.7, 0.62), 0.2));
        // fingers bent round the other arm; the palm lies toward her
        let palm = t.dir(-0.15 * s, 1.0, if s > 0.0 { -0.35 } else { 0.1 });
        o.extend(hand(cfg, c, d, palm, 1.12, s > 0.0, [(12.0, 1.0), (15.0, 1.05), (18.0, 1.0), (22.0, 0.95)], if s > 0.0 { 0.0 } else { 0.4 }));
    }
    o.extend(keys(cfg));
    o
}

/// The ring of keys over her right forearm at the elbow.
fn keys(cfg: &Cfg) -> Vec<Op> {
    let [_, e, w] = arm_line(-1.0);
    let d = (w - e).unit();
    let r = cfg.pick(0.34, 0.46);
    let big = 1.75;
    // it rests on the upper side of the arm
    let c = mix(e, w, 0.26) + UP * (1.0 + r - 0.15 - big);
    let mut o = vec![add(hoop(c, d, big, r), 0.05)];
    let across = d.cross(UP).unit();
    let (n, step) = cfg.choose((3, 0.95), (2, 1.3));
    for i in 0..n {
        let u = step * (i as f64 - 0.5 * f64::from(n - 1));
        let top = c + across * u - UP * (big * big - u * u).sqrt();
        let len = [2.6, 3.2, 2.3][i as usize];
        // bow, shank and bit
        let eye = top - UP * 0.55;
        let end = eye - UP * len + across * (0.12 * u);
        o.push(add(hoop(eye, d, 0.5, cfg.pick(0.31, 0.42)), 0.05));
        o.push(add(Cone(eye - UP * 0.4, end, r, r), 0.06));
        for k in cfg.choose(vec![0.1, 0.75], vec![0.3]) {
            o.push(add(Cone(end + UP * k, end + UP * k + d * 0.85, r - 0.04, r - 0.04), 0.04));
        }
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let t = trunk();
    let who = Woman {
        look: (0.04, -0.1),
        brows: [0.26, 0.0],
        nose: (0.64, 0.4),
        broad: 1.17,
        // closed, one corner drawn in: not enough
        mouth: [[-0.66, -1.85, -1.36], [-0.25, -2.1, -1.34], [0.25, -2.1, -1.36], [0.64, -1.84, -1.5]],
    };
    let mut o = woman(cfg, &l, &who);
    let h = Headcloth::woman(l);
    o.extend(h.ops(cfg));
    // coins along the edge, on a cord
    for a in linspace(-60.0, 60.0, cfg.choose(9, 5)) {
        let p = h.rim(a, 0.2);
        let n = l.dir(a.to_radians().sin(), -a.to_radians().cos(), 0.1);
        let c = p - UP * 0.3;
        o.push(add(Disc(c - n * 0.3, c + n * cfg.pick(0.2, 0.28), cfg.pick(0.38, 0.5), 0.06), 0.04));
    }
    // the cloth falls over the nape and the back
    let nape = h.rim(180.0, 0.0);
    let veil = union![0.9; Cone(h.on(180.0, 0.0, -0.9), t.p(0.0, 1.0, 7.3), 1.35, 1.7), t.ell([0.0, 1.95, 5.0], [2.3, 0.75, 2.6])];
    o.push(add(veil, 0.15));
    for x in [-1.4, -0.5, 0.5, 1.4] {
        o.push(sub(curve(&[nape + l.r * v(0.35 * x, 0.35, -0.9), t.p(0.8 * x, 2.65, 6.4), t.p(1.15 * x, 2.75, 4.6), t.p(1.3 * x, 2.6, 2.9)], &[0.12, 0.22, 0.24, 0.16]), 0.14));
    }
    // earrings and two braids that end on the book
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 1.98, -0.05, -0.45], [cfg.pick(0.32, 0.46), 0.5, 0.7], rot(-12.0, 0.0, s * 18.0)), 0.1));
        o.push(add(l.sphere([s * 2.1, -0.2, -1.3], 0.4), 0.08));
        let line = [l.p(s * 1.5, 0.3, -1.1), l.p(s * 1.75, -0.35, -2.0), t.p(s * 1.95, -2.1, 7.0), t.p(s * 2.3, -3.0, 5.6), t.p(s * 2.45, -3.25, 4.5)];
        o.push(add(curve(&line[..4], &[0.55]), 0.06));
        o.extend(plait(cfg, &line, v(0.2 * s, -1.0, 0.1), 0.82));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![stones(cfg)];
    ops.extend(gate(cfg));
    ops.extend(baggage(cfg));
    ops.extend(fee(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(folded_arms(cfg));
    let crown = head_frame().p(0.0, 0.5, 2.7)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}

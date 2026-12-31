//! Bogeyman (#2758), Large, 50 mm base. Every night it hid under the child's bed; tonight the child was there first.
//! The child lies under the bed, a finger to its lips, and holds up a stuffed glove with claws on a stick, just next to the monster's
//! toes. The bogeyman sits on the bed, knees drawn up and the blanket round its shoulders, squeezes the teddy bear and stares at the claw.
//! The bed sags under it. A lost sock hangs on one of its horns, and a dust bunny looks out from under the bed.
//! The long side of the bed faces the viewer, the headboard is at +x; the glove rises at -x.
use crate::bases::base_dims;
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::folk::{self, shoe, Mouth};
use crate::kits::folklore::bare_foot;
use crate::kits::legends::{eye, floor, fur, hide};
use crate::kits::place::{facing, Local};
use crate::kits::sculpt::{bump, finish};
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Func, Op, Prim, Ring};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 50.0;
const SEED: u64 = 2758;
/// The bogeyman sits here on the bed (x).
const SEAT: f64 = 2.0;
/// Bed: middle of its depth and half of it, half its length, top of the mattress where it does not sag.
const BED_Y: f64 = 4.7;
const BED: [f64; 2] = [16.0, 8.8];
const MATTRESS: f64 = 14.0;
/// Middle of the monster's head, and where its face points.
const HEAD: V3 = v(SEAT, 1.2, 33.6);
const FORWARD: V3 = v(-0.26, -0.93, -0.22);
/// The child's head, and the stick from the floor to the glove.
const CHILD: V3 = v(-3.4, -9.4, 6.7);
const STICK: [V3; 2] = [v(-10.4, -10.4, 0.4), v(-9.0, -7.7, 18.8)];

/// Origin on the top of the base.
fn frame() -> Local {
    Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0)
}

fn monster_head(at: &Local) -> Local {
    Local::new(at.at(HEAD), facing(FORWARD, UP), 1.0)
}

fn child_head(at: &Local) -> Local {
    Local::new(at.at(CHILD), facing(v(-0.05, -1.0, 0.06), UP), 0.95)
}

/// The glove on the stick: -y is where it grabs, z runs up through the fingers.
fn glove_frame(at: &Local) -> Local {
    Local::new(at.at(STICK[1]), facing(v(0.8, -0.6, 0.0), UP), 0.95)
}

/// How far the bed sags at x.
fn sag(x: f64) -> f64 {
    1.2 * bump(x - SEAT, 19.0)
}

/// Part of the bed that sags with it.
fn sagging(at: &Local, c: [f64; 3], half: [f64; 3], round: f64) -> impl Prim {
    let b = Cuboid(at.at(V3(c)), V3(half), round, M3::ID);
    let (lo, hi) = b.bbox();
    let x0 = at.c[0];
    Func(move |p: V3| 0.95 * b.at(p + UP * sag(p[0] - x0)), lo - UP * 1.3, hi)
}

/// Floorboards with nails, and a round rug in front of the bed.
fn boards(cfg: &Cfg) -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let grain = Noise3::new(1.1, SEED);
    let (gap, deep) = (cfg.pick(0.22, 0.32), cfg.pick(0.35, 0.4));
    move |x, y| {
        let row = (y / 4.6).floor();
        let across = y - 4.6 * (row + 0.5);
        let along = (x + 7.3 * row).rem_euclid(21.0) - 10.5;
        let wood = 0.5 + 0.07 * grain.at(v(0.22 * x, y, row)) - deep * bump(2.3 - across.abs(), 2.0 * gap).max(bump(along, 2.0 * gap));
        // the rug, braided in rings
        let r = ((x - 3.0) / 1.35).hypot(y + 13.6);
        let rug = 0.8 + 0.1 * (4.2 * r).cos();
        if r < 7.0 { rug } else { wood }
    }
}

fn bed(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let [l, d] = BED;
    // mattress, slats, rails
    o.push(add(sagging(at, [0.0, BED_Y, MATTRESS - 2.0], [l, d, 2.0], 0.8), 0.1));
    o.push(add(sagging(at, [0.0, BED_Y, MATTRESS - 4.2], [l, d - 0.4, 0.6], 0.1), 0.05));
    for y in [BED_Y - d - 0.3, BED_Y + d + 0.2] {
        o.push(add(sagging(at, [0.0, y, MATTRESS - 3.8], [l + 0.4, 0.6, 1.2], 0.2), 0.05));
    }
    // seam of the mattress
    o.push(sub(Func({
        let c = at.at(v(0.0, BED_Y - d, MATTRESS - 1.7));
        move |p: V3| (p[1] - c[1]).hypot(p[2] + sag(p[0] - c[0]) - c[2]) - 0.18
    }, at.p(-15.5, BED_Y - d - 0.3, MATTRESS - 3.3), at.p(15.5, BED_Y - d + 0.3, MATTRESS - 1.4)), 0.05));
    // head and foot, with a moon cut out of the headboard
    let half = cfg.pick(0.65, 0.8);
    for (x, top) in [(l + 0.7, 22.5), (-l - 0.7, 17.0)] {
        o.push(add(at.cuboid([x, BED_Y, 0.5 * (top + 7.0)], [half, d, 0.5 * (top - 7.0)], 0.2), 0.05));
        o.push(add(at.disc([x - half, BED_Y, top - 1.8], [x + half, BED_Y, top - 1.8], 5.6, 5.6, 0.2), 0.05));
        for y in [BED_Y - d + 0.1, BED_Y + d - 0.1] {
            o.push(add(at.disc([x, y, 0.0], [x, y, top + 1.0], 1.1, 1.0, 0.1), 0.05));
            for z in [1.6, 7.4, top - 0.6] {
                o.push(add(Ring(at.p(x, y, z), UP, 1.0, 0.36), 0.08));
            }
            o.push(add(at.sphere([x, y, top + 2.0], 1.5), 0.1));
        }
    }
    let x = l + 0.7;
    o.push(sub(at.disc([x - 2.0, BED_Y, 22.0], [x + 2.0, BED_Y, 22.0], 2.7, 2.7, 0.05), 0.05));
    o.push(add(at.disc([x - half, BED_Y + 1.7, 22.7], [x + half, BED_Y + 1.7, 22.7], 2.3, 2.3, 0.1), 0.05));
    // pillow, stood on its end
    let puff = Noise3::new(2.4, SEED + 1);
    let pillow = at.cuboid_r([13.4, 5.5, MATTRESS + 3.4], [1.5, 5.4, 3.9], 1.4, rot(0.0, 14.0, 0.0));
    o.push(add(Displace(pillow, move |q: V3| 0.22 * puff.at(q), 0.22), 0.15));

    // the end of the quilt, which hangs over the edge, with a patch
    let wave = |amp: f64| move |q: V3| amp * (1.7 * q[0]).sin();
    let t = cfg.pick(0.5, 0.6);
    o.push(add(Displace(at.cuboid([12.0, 0.3, MATTRESS + 0.1], [3.3, 5.4, t], 0.3), wave(0.18), 0.18), 0.2));
    o.push(add(Displace(at.cuboid([12.0, BED_Y - d - 1.1, MATTRESS - 4.0], [3.3, t, 4.4], 0.3), wave(0.22), 0.22), 0.3));
    o.push(add(at.cuboid_r([11.7, BED_Y - d - 1.6, MATTRESS - 4.2], [1.4, 0.45, 1.4], 0.15, rot(0.0, 12.0, 0.0)), 0.05));
    let g = cfg.pick(0.14, 0.2);
    for z in [MATTRESS - 7.4, MATTRESS - 1.2] {
        o.push(sub(at.cone([8.7, BED_Y - d - 1.72, z], [15.3, BED_Y - d - 1.72, z], g, g), 0.05));
    }
}

/// The quilt round its shoulders: one mass behind the body, open in front.
fn quilt(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let c = at.p(SEAT, 5.6, 0.0);
    let line = cfg.pick(0.16, 0.24);
    let relief = move |q: V3| {
        let a = (q[0] - c[0]).atan2(q[1] - c[1]);
        // stitched squares, and folds that grow toward the hem
        let sewn = bump((5.0 * a / std::f64::consts::PI).fract().abs() - 0.5, 0.07).max(bump(((q[2] - c[2]) / 3.4).fract() - 0.5, 0.1));
        0.32 * (11.0 * a).sin() * (1.0 - bump(q[2] - c[2] - 30.0, 16.0)) + line * (1.0 - 2.0 * sewn) * 0.5
    };
    o.push(add(Displace(at.ell([SEAT, 5.4, 21.8], [9.8, 7.4, 10.2]), relief, 0.45), 0.0));
    o.push(add(Displace(at.ell([SEAT, 5.6, 14.4], [11.4, 7.6, 3.2]), relief, 0.45), 1.6));
    o.push(sub(at.cuboid([SEAT, -8.6, 24.0], [15.0, 9.8, 18.0], 0.3), 0.5));
}

/// Joints of a leg and an arm: hip, knee, ankle; shoulder, elbow, wrist. side: +1 is its left, at +x.
fn leg(side: f64) -> [V3; 3] {
    let lift = if side < 0.0 { 0.55 } else { 0.0 };
    [v(SEAT + 3.6 * side, 3.4, 16.4), v(SEAT + 6.4 * side, -2.2, 22.0), v(SEAT + 4.7 * side, -1.9, 14.75 + lift)]
}
fn arm(side: f64) -> [V3; 3] {
    [v(SEAT + 6.6 * side, 3.0, 27.0), v(SEAT + 9.0 * side, -1.9, 23.9), v(SEAT + 4.5 * side, -6.0, 23.9)]
}

fn body(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let mut b = vec![
        add(at.ell([SEAT, 4.2, 21.6], [7.8, 6.3, 9.2]), 0.0),
        add(at.ell([SEAT, 1.4, 19.6], [5.6, 5.0, 6.0]), 1.5),
    ];
    let mut limbs = vec![(at.p(SEAT, 3.0, 30.0), at.p(SEAT, 3.4, 15.0))];
    for s in [-1.0, 1.0] {
        let ([h, k, a], [sh, e, w]) = (leg(s).map(|q| at.at(q)), arm(s).map(|q| at.at(q)));
        b.push(add(Cone(h, k, 3.2, 2.5), 0.8));
        b.push(add(Cone(k, a, 2.4, 1.6), 0.6));
        b.push(add(Cone(sh, e, 2.4, 1.8), 0.7));
        b.push(add(Cone(e, w, 1.8, 1.35), 0.5));
        limbs.extend([(h, k), (k, a), (sh, e), (e, w)]);
    }
    // not on its back, under the quilt, nor where the bear is
    let c = *at;
    let keep = move |p: V3| {
        let q = c.local(p);
        q[1] < 1.6 && q[2] > MATTRESS + 0.6 && (q - v(SEAT, -6.0, 23.5)).len() > 3.4
    };
    let tufts = fur(cfg, &b, &limbs, 2.0, (0.52, 1.9), SEED + 10, keep);
    o.extend(b);
    o.extend(tufts);

    for s in [-1.0, 1.0] {
        let a = at.at(leg(s)[2]);
        // the right foot shrinks back from the claw
        let (fwd, up) = if s < 0.0 { (v(0.06, -1.0, 0.42), v(0.0, 0.42, 1.0)) } else { (v(0.2, -1.0, 0.0), UP) };
        bare_foot(cfg, o, a, fwd, up, s, 1.8, 0.45);
        hand(o, at, cfg, s);
    }
}

/// Paw laid across the bear, claws inward.
fn hand(o: &mut Vec<Op>, at: &Local, cfg: &Cfg, s: f64) {
    let w = arm(s)[2];
    let q = |x: f64, y: f64, z: f64| [SEAT + s * x, y, z];
    o.push(add(at.ell(q(4.0, -6.7, w[2] - 0.2), [1.5, 1.25, 1.6]), 0.4));
    let rows: &[f64] = cfg.choose(&[1.1, 0.0, -1.1], &[0.8, -0.8]);
    for dz in rows {
        // the left paw holds it a little higher
        let z = 23.5 + dz + 0.35 * s;
        let r = cfg.pick(0.55, 0.62);
        o.push(add(at.vine(&[q(3.9, -6.9, z), q(2.6, -8.0, z), q(1.45, -8.05, z - 0.1)], &[0.75, r, r]), 0.1));
        o.push(add(at.cone(q(1.5, -8.1, z - 0.1), q(0.45, -8.25, z - 0.3), 0.42, cfg.tip(0.2)), 0.04));
    }
}

/// The child's teddy bear, squeezed until its eyes pop.
fn teddy(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = Local::new(at.p(SEAT, -6.3, 23.0), facing(v(-0.08, -1.0, 0.1), UP), 1.0);
    o.push(add(l.ell([0.0, 0.3, -0.8], [2.0, 1.9, 2.6]), 0.1));
    o.push(add(l.ell([0.0, 2.6, 0.0], [1.8, 3.3, 2.0]), 0.2)); // against its chest
    o.push(add(l.cone([0.0, 0.1, 0.6], [0.0, -0.8, 2.6], 1.25, 1.1), 0.15));
    o.push(add(l.ell([0.0, -1.0, 2.9], [1.75, 1.5, 1.55]), 0.15));
    o.push(add(l.ell([0.0, -2.3, 2.5], [0.75, 0.6, 0.6]), 0.1));
    o.push(add(l.sphere([0.0, -2.85, 2.75], cfg.pick(0.3, 0.4)), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([1.45 * s, -0.9, 4.1], 0.75), 0.1));
        o.push(sub(l.sphere([1.5 * s, -1.6, 4.15], 0.36), 0.08));
        o.push(add(l.sphere([0.72 * s, -2.3, 3.3], cfg.pick(0.38, 0.45)), 0.03));
        o.push(add(l.cone([1.0 * s, -0.8, -2.6], [1.5 * s, -2.0, -4.0], 0.9, 0.85), 0.15));
        o.push(add(l.ell([1.6 * s, -2.5, -4.2], [0.85, 0.6, 1.0]), 0.1));
    }
}

fn head(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = monster_head(at);
    o.push(add(hide(l.ell([0.0; 3], [6.4, 5.8, 6.0]), 1.4, 0.16, SEED + 20), 0.6));
    // a wide jaw that trembles
    o.push(add(l.ell([0.0, -3.0, -2.7], [4.7, 3.6, 2.9]), 0.7));
    let line: Vec<[f64; 3]> = [(-3.5, -3.7), (-2.6, -2.8), (-1.75, -3.4), (-0.9, -2.7), (0.0, -3.4), (0.9, -2.7), (1.75, -3.4), (2.6, -2.8), (3.5, -3.7)]
        .map(|(x, z): (f64, f64)| [x, -3.0 - 3.6 * (1.0 - (x / 4.7).powi(2) - ((z + 2.7) / 2.9).powi(2)).sqrt(), z])
        .to_vec();
    o.push(sub(l.vine(&line, &[cfg.pick(0.26, 0.34)]), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([1.9 * s, -6.1, -3.7], [2.1 * s, -6.7, -1.5], 0.55, cfg.tip(0.22)), 0.05));
    }
    o.push(add(l.ell([0.0, -6.5, -0.6], [1.45, 1.15, 1.05]), 0.12));

    // eyes like saucers, turned to the claw
    let to = l.r.inv(glove_frame(at).p(0.0, 0.0, 4.0) - l.c).unit();
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere([2.35 * s, -5.0, 1.5], 2.35), 0.3));
        o.extend(eye(cfg, &l, [2.3 * s, -4.4, 1.5], 2.05, [to[0], to[1] - 0.35, to[2] + 0.1], [0.3, 0.3]));
        // brows, the inner ends up
        o.push(add(l.vine(&[[4.6 * s, -2.5, 3.5], [3.0 * s, -3.4, 4.5], [1.3 * s, -3.7, 5.3]], &[0.5, 0.75, 0.55]), 0.15));
        // ears that hang
        o.push(add(l.vine(&[[5.3 * s, 0.6, 1.4], [7.9 * s, 0.4, 0.8], [9.7 * s, 0.0, -1.6]], &[1.6, 1.35, cfg.pick(0.4, 0.55)]), 0.3));
        o.push(sub(l.vine(&[[6.6 * s, -0.7, 1.0], [8.0 * s, -0.8, 0.6], [9.0 * s, -0.7, -0.5]], &[0.55, 0.6, 0.3]), 0.15));
        // horns with rings
        let ringed = |q: V3| 0.1 * (5.5 * q[2]).sin();
        o.push(add(Displace(l.vine(&[[3.4 * s, 0.6, 4.0], [5.6 * s, 0.5, 6.3], [6.3 * s, 0.2, 8.6], [5.2 * s, -0.1, 10.6]], &[1.6, 1.25, 0.95, cfg.pick(0.35, 0.5)]), ringed, 0.1), 0.25));
    }
    // shaggy round the face and on the crown
    let n = cfg.choose(17, 11);
    for i in 0..n {
        let a = (-205.0 + 230.0 * f64::from(i) / f64::from(n - 1)).to_radians();
        let (s, k) = a.sin_cos();
        let up = if s > 0.0 { 0.0 } else { 0.8 };
        let out = 1.7 + 0.5 * f64::from(i % 3);
        o.push(add(l.vine(&[[5.4 * k, -0.6, 5.0 * s], [6.4 * k, -0.9, 6.0 * s - 0.2], [(6.2 + out) * k, -0.7, (5.6 + out) * s - up]], &[1.0, 0.8, cfg.pick(0.3, 0.5)]), 0.15));
    }
    for (x, y, h) in [(-1.6, -0.4, 7.8), (-0.4, 0.2, 9.0), (0.9, -0.2, 8.4), (1.9, 0.6, 7.4), (0.2, 1.6, 8.2)] {
        o.push(add(l.vine(&[[0.7 * x, y, 5.0], [x, y, 6.6], [1.7 * x + 0.5, y - 0.4, h]], &[1.0, 0.8, cfg.pick(0.3, 0.5)]), 0.15));
    }

    // the lost sock on its left horn
    let ribs = |q: V3| 0.12 * (4.4 * (q[0] * 0.5 + q[2])).sin();
    o.push(add(Displace(l.vine(&[[6.3, 0.2, 8.2], [5.5, -0.1, 10.6], [6.0, -0.4, 12.6], [8.4, -0.6, 12.9]], &[1.3, 1.2, 1.25, 1.05]), ribs, 0.12), 0.08));
    o.push(add(Ring(l.p(6.3, 0.2, 8.4), l.dir(-0.25, -0.1, 1.0), 1.15, cfg.pick(0.4, 0.5)), 0.06));
}

/// Glove stuffed with straw, stitched and buttoned.
fn glove(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let [a, b] = STICK.map(|q| at.at(q));
    o.push(add(Cone(a, b, cfg.r_haft(0.62), cfg.r_haft(0.62)), 0.1));
    let g = glove_frame(at);
    o.push(add(g.ell([0.0, 0.0, 1.8], [2.0, 1.15, 2.1]), 0.1));
    o.push(add(g.disc([0.0, 0.0, -1.4], [0.0, 0.0, 0.6], 1.7, 1.25, 0.2), 0.15));
    for z in [-1.0, -0.2] {
        o.push(add(Ring(g.p(0.0, 0.0, z), g.dir(0.0, 0.0, 1.0), 1.5, cfg.pick(0.32, 0.5)), 0.06));
    }
    // straw out of the cuff
    for (x, y) in [(-1.2, 0.3), (-0.4, -1.0), (0.5, 0.9), (1.1, -0.5)] {
        o.push(add(g.cone([0.6 * x, 0.6 * y, -1.0], [1.4 * x, 1.4 * y, -3.2], cfg.pick(0.32, 0.5), cfg.pick(0.3, 0.5)), 0.05));
    }
    let xs: &[f64] = cfg.choose(&[-1.55, -0.5, 0.55, 1.6], &[-1.6, 0.0, 1.6]);
    for &x in xs {
        let long = if x.abs() < 1.0 { 0.5 } else { 0.0 };
        o.push(add(g.vine(&[[0.8 * x, 0.0, 2.8], [1.15 * x, -0.2, 5.0 + long], [1.25 * x, -1.5, 5.9 + long], [1.25 * x, -2.3, 5.2 + long]], &[0.72, 0.68, 0.62, 0.55]), 0.12));
        o.push(add(g.cone([1.25 * x, -2.2, 5.3 + long], [1.25 * x, -3.0, 3.6 + long], 0.48, cfg.tip(0.2)), 0.04));
    }
    o.push(add(g.vine(&[[-1.4, -0.3, 0.9], [-2.9, -0.9, 1.8], [-3.1, -1.7, 2.9]], &[0.75, 0.65, 0.5]), 0.12));
    // a crooked seam up the palm
    let r = cfg.pick(0.12, 0.18);
    o.push(sub(g.vine(&[[-0.7, -1.0, 0.7], [-0.2, -1.2, 1.8], [-0.6, -1.0, 3.0]], &[r]), 0.04));
    for z in [1.1, 1.8, 2.5] {
        o.push(sub(g.cone([-1.0, -1.1, z], [0.2, -1.2, z + 0.15], r, r), 0.04));
    }
}

/// Lips of the child, and the tip of the finger on them.
fn hush(at: &Local) -> [V3; 2] {
    let h = child_head(at);
    [h.p(0.25, -3.0, -3.4), h.p(0.05, -3.05, -0.75)]
}

fn child(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    // pajamas with stripes, on its belly under the bed
    let x = CHILD[0];
    let stripes = |q: V3| 0.1 * (3.6 * q[1]).sin();
    let trunk = at.vine(&[[x + 0.2, -7.0, 4.0], [x + 0.2, -4.6, 3.1], [x, -1.6, 2.4], [x, 0.4, 2.2]], &[1.75, 2.0, 1.9, 1.85]);
    o.push(add(Displace(trunk, stripes, 0.1), 0.2));
    o.push(add(at.cone([x, -7.6, 4.3], [x, -9.0, 5.6], 1.0, 0.95), 0.2));
    o.push(add(Ring(at.p(x, -7.9, 4.6), v(0.0, -0.75, 0.66), 1.15, 0.42), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(Displace(at.vine(&[[x + 0.9 * s, 0.4, 2.0], [x + 1.6 * s, 4.0, 1.6], [x + 1.9 * s, 7.4, 1.5]], &[1.4, 1.15, 0.95]), stripes, 0.1), 0.2));
        o.extend(shoe(at.p(x + 1.9 * s, 7.9, 1.9), v(0.3 * s, 1.0, 0.0), 0.75));
    }
    // left arm: elbow on the floor, a finger to the lips
    let [root, tip] = hush(at);
    let (elbow, sh) = (at.p(x + 4.4, -9.4, 1.7), at.p(x + 1.7, -6.6, 4.0));
    o.push(add(Displace(Cone(sh, elbow, 1.15, 1.0), stripes, 0.1), 0.2));
    let wrist = root + v(0.6, 0.3, -0.5);
    o.push(add(Cone(elbow, elbow.lerp(wrist, 0.65), 1.0, 0.95), 0.15));
    o.push(add(Cone(elbow, wrist, 0.6, 0.6), 0.1));
    o.push(add(crate::sdf::Sphere(root, 0.95), 0.12));
    let r = cfg.pick(0.38, 0.5);
    o.push(add(Cone(root, tip, r + 0.05, r), 0.08));
    for z in [-0.35, 0.3] {
        o.push(add(Cone(root + v(-0.75, -0.5, z), root + v(0.5, -0.8, z), 0.36, 0.38), 0.05));
    }
    // right arm: the fist round the stick
    let [a, b] = STICK.map(|q| at.at(q));
    let grip = a.lerp(b, 0.27);
    let (elbow, sh) = (at.p(x - 4.2, -8.0, 1.7), at.p(x - 1.4, -6.4, 4.0));
    o.push(add(Displace(Cone(sh, elbow, 1.15, 1.0), stripes, 0.1), 0.2));
    o.push(add(Cone(elbow, elbow.lerp(grip, 0.7), 1.0, 0.95), 0.15));
    o.push(add(Cone(elbow, grip, 0.6, 0.65), 0.1));
    let up = (b - a).unit();
    for t in cfg.choose(vec![-0.85, -0.28, 0.28, 0.85], vec![-0.6, 0.6]) {
        o.push(add(Ring(grip + up * t, up, 0.72, cfg.pick(0.36, 0.5)), 0.05));
    }

    // face, tousled hair, nightcap
    let h = child_head(at);
    o.extend(folk::face(cfg, &h, Mouth::Purse, (0.0, 0.03), (0.05, 0.36), 0.0));
    for s in [-1.0, 1.0] {
        o.extend(eye(cfg, &h, [0.82 * s, -1.62, 0.2], 0.62, [0.0, -1.0, 0.05], [0.42, 0.45]));
        o.push(add(h.vine(&[[0.4 * s, -1.95, 1.0], [0.9 * s, -1.85, 1.3], [1.4 * s, -1.4, 1.1]], &[cfg.pick(0.22, 0.36)]), 0.05));
    }
    for (x, z) in [(-1.6, 1.1), (-0.9, 1.6), (0.0, 1.8), (0.9, 1.6), (1.6, 1.1)] {
        o.push(add(h.ell([x, -1.2 - 0.35 * (1.6 - f64::abs(x)), z], [0.55, 0.6, 0.6]), 0.1));
    }
    let k = Local::new(h.p(0.0, 0.25, 1.1), h.r * rot(8.0, -6.0, 0.0), h.s);
    o.push(add(Ring(k.p(0.0, 0.0, 0.55), k.dir(0.0, 0.0, 1.0), 1.85 * k.s, 0.55), 0.08));
    o.push(add(k.vine(&[[0.0, 0.1, 0.4], [0.3, 0.2, 1.7], [2.3, 0.2, 2.5], [3.9, -0.1, 0.9]], &[1.8, 1.5, 0.85, 0.55]), 0.1));
    o.push(add(hide(k.sphere([4.1, -0.2, 0.4], 0.85), 0.5, 0.12, SEED + 40), 0.08));
}

/// What lies about: toy blocks, a ball, a candle, and a dust bunny.
fn litter(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let line = cfg.pick(0.16, 0.24);
    for (c, turn, s) in [([11.4, -13.6, 2.2], 18.0, 1.6), ([15.0, -11.6, 1.9], -24.0, 1.6), ([13.0, -12.7, 5.15], 38.0, 1.5)] {
        let l = Local::new(at.at(V3(c)), rot(0.0, 0.0, turn), s);
        o.push(add(l.cuboid([0.0; 3], [1.0, 1.0, 1.0], 0.12), 0.03));
        // framed faces; the letter on the front is B, O or O
        let f = -1.03;
        for (a, b) in [([-0.72, f, -0.72], [0.72, f, -0.72]), ([-0.72, f, 0.72], [0.72, f, 0.72]), ([-0.72, f, -0.72], [-0.72, f, 0.72]), ([0.72, f, -0.72], [0.72, f, 0.72])] {
            o.push(sub(l.cone(a, b, line / s, line / s), 0.02));
        }
        let front = l.dir(0.0, -1.0, 0.0);
        if turn > 30.0 {
            o.push(add(l.cone([-0.25, f, -0.42], [-0.25, f, 0.42], line / s, line / s), 0.02));
            for z in [-0.22, 0.22] {
                o.push(add(Ring(l.p(0.0, f, z), front, 0.24 * s, line), 0.02));
            }
        } else {
            o.push(add(Ring(l.p(0.0, f, 0.0), front, 0.36 * s, line), 0.02));
        }
    }
    // ball with a band
    o.push(add(at.sphere([-14.4, -13.6, 2.45], 2.4), 0.05));
    let n = v(0.4, -0.35, 0.85).unit();
    for d in [-0.5, 0.5] {
        o.push(sub(Ring(at.p(-14.4, -13.6, 2.45) + n * d, n, 2.35, line), 0.03));
    }
    // candle in its holder
    let c = Local::new(at.p(4.2, -16.6, 0.7), M3::ID, 1.0);
    o.push(add(c.disc([0.0, 0.0, -0.2], [0.0, 0.0, 0.45], 1.9, 2.2, 0.15), 0.05));
    o.push(add(Ring(c.p(2.7, -0.3, 0.4), v(0.0, 1.0, 0.0), 0.75, cfg.r_haft(0.4)), 0.08));
    o.push(add(c.disc([0.0, 0.0, 0.3], [0.0, 0.0, 3.4], 1.0, 0.9, 0.15), 0.08));
    for (x, y, z) in [(0.8, -0.5, 2.2), (-0.7, -0.7, 1.7), (-0.4, 0.85, 2.4)] {
        o.push(add(c.cone([x, y, 3.2], [x, y, z], 0.35, 0.42), 0.08));
    }
    o.push(add(c.vine(&[[0.0, 0.0, 3.2], [0.0, 0.0, 4.3], [0.2, 0.0, 5.9]], &[0.5, 0.75, cfg.pick(0.3, 0.5)]), 0.05));
    // dust bunny
    let b = Local::new(at.p(4.6, -6.4, 1.9), facing(v(0.1, -1.0, 0.0), UP), 1.0);
    o.push(add(hide(b.sphere([0.0; 3], 1.7), 0.55, 0.28, SEED + 50), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(b.vine(&[[0.6 * s, 0.3, 1.3], [0.9 * s, 0.4, 2.6], [1.3 * s, 0.2, 3.5]], &[0.55, 0.55, 0.45]), 0.1));
        o.push(add(b.sphere([0.62 * s, -1.5, 0.35], cfg.pick(0.36, 0.45)), 0.03));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let at = frame();
    // the quilt first: what opens it in front must not cut the rest
    let mut o = Vec::new();
    quilt(&mut o, &at, cfg);
    o.push(floor(DIAM, boards(cfg)));
    bed(&mut o, &at, cfg);
    body(&mut o, &at, cfg);
    head(&mut o, &at, cfg);
    teddy(&mut o, &at, cfg);
    child(&mut o, &at, cfg);
    glove(&mut o, &at, cfg);
    litter(&mut o, &at, cfg);
    o
}

/// Highest point of the sock over the top of the base.
const TOP: f64 = 47.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.12, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::linspace;

    fn both() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { fdm, ..Cfg::default() })
    }

    /// The parts with their boxes: far from a box, the distance to the box will do.
    struct Shape(Vec<(Op, V3, V3)>);

    impl Shape {
        fn new(o: Vec<Op>) -> Shape {
            Shape(o.into_iter().map(|a| { let (lo, hi) = a.prim.bbox(); (a, lo, hi) }).collect())
        }
        /// Added and cut in order, without the blends.
        fn at(&self, p: V3) -> f64 {
            self.0.iter().fold(1e3, |d: f64, (a, lo, hi)| {
                let far = (*lo - p).max(p - *hi).max(V3::splat(0.0)).len();
                let near = if far > 1.5 { far } else { a.prim.at(p) };
                if a.cut { d.max(-near) } else { d.min(near) }
            })
        }
    }

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    #[test]
    fn faces_are_not_covered() {
        // seen from the front and a little above
        let view = v(0.0, -0.96, 0.28).unit();
        let at = frame();
        let (m, c, g) = (monster_head(&at), child_head(&at), glove_frame(&at));
        let mut points = vec![("nose", m.p(0.0, -8.0, -0.6)), ("finger", hush(&at)[1] + v(0.0, -0.75, 0.0)), ("palm", g.p(-0.6, -1.6, 2.0))];
        for s in [-1.0, 1.0] {
            points.push(("monster's eye", m.p(2.3 * s, -6.75, 1.6)));
            points.push(("child's eye", c.p(0.82 * s, -2.5, 0.3)));
            points.push(("bear's eye", at.p(SEAT + 0.75 * s - 0.2, -9.2, 26.3)));
        }
        for cfg in both() {
            let o = Shape::new(parts(&cfg));
            for (name, q) in &points {
                for t in linspace(0.0, 24.0, 160) {
                    let d = o.at(*q + view * t);
                    assert!(d > 0.0, "fdm {}: {name} is covered {t:.1} mm before it ({d:.2})", cfg.fdm);
                }
            }
        }
    }

    #[test]
    fn the_claw_does_not_quite_touch() {
        let at = frame();
        for cfg in both() {
            let (mut g, mut m, mut b, mut c, mut l) = (vec![], vec![], vec![], vec![], vec![]);
            glove(&mut g, &at, &cfg);
            body(&mut m, &at, &cfg);
            head(&mut m, &at, &cfg);
            teddy(&mut m, &at, &cfg);
            bed(&mut b, &at, &cfg);
            child(&mut c, &at, &cfg);
            litter(&mut l, &at, &cfg);
            let [g, m, b, c, l] = [g, m, b, c, l].map(Shape::new);
            let mut least = [(f64::INFINITY, V3::splat(0.0)); 6];
            for x in linspace(-13.0, 8.0, 36) {
                for y in linspace(-19.0, 5.0, 41) {
                    for z in linspace(1.2, 30.0, 49) {
                        let p = at.p(x, y, z);
                        let [g, m, b, c, l] = [&g, &m, &b, &c, &l].map(|o| o.at(p).max(0.0));
                        for (w, d) in least.iter_mut().zip([g + m, g + b, c + b, c + m, l + b, l + c]) {
                            if d < w.0 {
                                *w = (d, at.local(p));
                            }
                        }
                    }
                }
            }
            assert!(least.iter().all(|w| w.0 > 0.45), "fdm {}: {least:.1?}", cfg.fdm);
            assert!(least[0].0 < 3.0, "the claw is too far away: {:.1?}", least[0]);
        }
    }

    #[test]
    fn the_sock_is_the_top_and_all_stays_on_the_base() {
        let at = frame();
        let o = Shape::new(parts(&Cfg::default()));
        let mut top: f64 = 0.0;
        for x in linspace(4.0, 15.0, 45) {
            for y in linspace(-8.0, 3.0, 45) {
                for z in linspace(46.0, 48.5, 51) {
                    if z > top && o.at(at.p(x, y, z)) < 0.0 {
                        top = z;
                    }
                }
            }
        }
        assert!((top - TOP).abs() < 0.15, "{top:.2}");
        for cfg in both() {
            let o = Shape::new(parts(&cfg));
            for a in linspace(0.0, 360.0, 241) {
                let (s, k) = a.to_radians().sin_cos();
                for z in linspace(1.3, 52.0, 150) {
                    assert!(o.at(at.p(24.6 * k, 24.6 * s, z)) > 0.0, "fdm {}: over the rim at {a}, {z:.1}", cfg.fdm);
                }
            }
        }
    }
}

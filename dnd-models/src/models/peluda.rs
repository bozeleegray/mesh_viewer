//! Peluda (#2707), Large, 50 mm base: the Velue, "the shaggy one", of La Ferté-Bernard, a beast the size of an ox that was refused
//! a place on the ark and survived the Flood: a serpent's head and tail, the feet of a tortoise, a green coat full of quills.
//! It lives by the river, and the washerwomen have found a use for the quills. A halfling on an upturned tub hangs a shirt between
//! two of them; the beast wears a clothes peg on its snout because of the socks, and one of these on the tip of its tail, which is
//! its only weak spot.
//! The beast stands along x with its head at -x, turned to the viewer; the washing hangs on both flanks.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::kerchief_head;
use crate::kits::legends::{beads, blades};
use crate::kits::mounts::duck;
use crate::kits::place::{facing, two_bone, Local};
use crate::kits::prims::Plate;
use crate::kits::sculpt::{boulder, finish, ground, step, vine, Union};
use crate::kits::true_dragon::claw;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 50.0;
const SEED: u64 = 2707;
/// The trunk: middle and radii.
const TRUNK: [V3; 2] = [v(3.0, 2.5, 9.5), v(11.5, 8.5, 7.5)];
const HEAD: V3 = v(-14.5, -5.5, 20.2);
const FORWARD: V3 = v(0.15, -0.95, -0.28);
const NECK: [V3; 5] = [v(-4.0, 2.4, 10.5), v(-9.6, 2.2, 12.4), v(-13.6, 1.4, 15.4), v(-15.0, -1.2, 18.6), v(-14.6, -4.0, 20.2)];
const NECK_R: [f64; 5] = [4.4, 3.5, 2.8, 2.4, 2.1];
const TAIL: [V3; 6] = [v(11.5, 3.0, 8.5), v(17.0, 4.0, 6.4), v(20.4, 3.0, 7.2), v(21.0, 1.2, 10.4), v(19.6, 0.0, 13.6), v(18.0, -0.4, 16.2)];
/// The two quills that hold the line on the viewer's side, from the root to the tip. Those of the far side are their mirror images.
const POSTS: [[V3; 2]; 2] = [[v(-3.6, -1.6, 12.6), v(-5.6, -5.4, 20.2)], [v(10.2, -1.2, 12.4), v(11.6, -5.2, 20.0)]];
/// Middle of the shirt, and the slope on which it hangs: its hem lies on the flank.
const SHIRT: V3 = v(2.4, -6.1, 15.0);
const HANG: V3 = v(0.0, 0.155, 0.988);
/// The quill with the nightcap, from the root to the tip.
const CROWN: [V3; 2] = [v(4.0, 2.5, 15.5), v(5.2, 2.5, 23.4)];
/// The upturned tub, how high it is, and where the washerwoman turns.
const TUB: V3 = v(8.6, -10.0, 0.3);
const TUB_H: f64 = 4.6;
const TOWARD: V3 = v(-0.6, 0.8, 0.0);
/// What her right and her left hand hold: the line and the shirt's shoulder. Upper arm and forearm are `ARM` long each.
const HANDS: [V3; 2] = [v(8.0, -5.9, 18.5), v(5.5, -6.1, 17.7)];
const ARM: f64 = 3.5;
/// Top of the nightcap over the base top.
const TOP: f64 = 26.2;

fn part(p: impl Prim + 'static) -> Box<dyn Prim> {
    Box::new(p)
}

/// The point on the far side of the trunk.
fn mirror(q: V3) -> V3 {
    v(q[0], 2.0 * TRUNK[0][1] - q[1], q[2])
}

/// Point of the trunk and the way out of it there. along: from -1 at the breast to 1 at the rump; round: degrees from the top, positive
/// toward the viewer.
fn hull(along: f64, round: f64) -> (V3, V3) {
    let (s, c) = round.to_radians().sin_cos();
    let w = (1.0 - along * along).sqrt();
    let unit = v(along, -w * s, w * c);
    let [mid, r] = TRUNK;
    (mid + unit.zip(r, |a, b| a * b), unit.zip(r, |a, b| a / b).unit())
}

/// Trunk, neck, tail and the feet of a tortoise.
fn body(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let [mid, r] = TRUNK;
    o.push(add(at.ell(mid.0, r.0), 0.4));
    o.push(add(beads(cfg, SEED, vine(&NECK.map(|q| at.at(q)), &NECK_R)), 1.2));
    o.push(add(beads(cfg, SEED + 1, vine(&TAIL.map(|q| at.at(q)), &[3.4, 2.3, 1.6, 1.3, 1.05, 0.9])), 1.0));
    for x in [-5.0, 10.4] {
        for s in [-1.0, 1.0] {
            let y = mid[1] + 6.0 * s;
            o.push(add(at.cone([x, mid[1] + 4.6 * s, 7.0], [x, y, 1.8], 3.0, 2.2), 0.8));
            o.push(add(at.ell([x - 0.5, y, 1.2], [2.7, 2.3, 1.2]), 0.4));
            // wrinkles over the foot
            for z in cfg.choose(vec![2.6, 3.7], vec![3.1]) {
                o.push(sub(Ring(at.p(x, y - 0.2 * s, z), UP, 2.5, cfg.pick(0.2, 0.28)), 0.12));
            }
            for a in linspace(-52.0, 52.0, 4) {
                let d = rot(0.0, 0.0, a) * v(-1.0, 0.0, 0.0);
                o.extend(claw(cfg, at.p(x - 0.5, y, 0.95) + v(2.2 * d[0], 1.9 * d[1], 0.0), d, -UP, 1.5, 0.62));
            }
        }
    }
}

/// The shaggy coat: wavy locks in rows, from the back down to a fringe under the belly, and a ruff round the root of the neck.
fn coat(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 2);
    let tip = cfg.pick(0.34, 0.52);
    let mut lock = |q: V3, out: V3, down: V3, len: f64, r: f64| {
        let side = out.cross(down).unit();
        let sway = g.uniform(-0.5, 0.5);
        let len = len * g.uniform(0.85, 1.15);
        let bend = q + down * (0.5 * len) + out * 0.55 + side * (0.6 * sway);
        let end = q + down * len + out * 0.35 - side * (0.9 * sway);
        let line = [q - out * 0.5, bend, end.with_z(end[2].max(0.9))].map(|p| at.at(p));
        o.push(add(vine(&line, &[r, 0.95 * r, tip]), 0.16));
    };
    let columns = cfg.choose(11, 8);
    for (row, deg) in [26.0, 48.0, 68.0, 86.0, 102.0].into_iter().enumerate() {
        for s in [-1.0, 1.0] {
            for i in 0..columns {
                let along = -0.86 + 1.72 * (i as f64 + 0.5 * (row % 2) as f64) / (columns as f64 - 0.5);
                let (q, out) = hull(along, s * deg);
                let down = (-UP + v(0.25, 0.0, 0.0)).perp(out).unit();
                lock(q, out, down, 3.4 + 0.25 * row as f64, cfg.pick(0.72, 0.9));
            }
        }
    }
    // the ruff lies round the neck and points back over the breast
    let (a, b) = (NECK[1], NECK[2]);
    let m = basis(b - a, UP);
    for i in 0..cfg.choose(12, 9) {
        let (s, c) = (std::f64::consts::TAU * i as f64 / cfg.choose(12.0, 9.0)).sin_cos();
        let out = m.0[0] * s + m.0[1] * c;
        let down = (-m.0[2] + out * 0.3 - UP * 0.35).unit();
        lock(a + (b - a) * 0.3 + out * 2.9, out, down, 3.6, cfg.pick(0.75, 0.9));
    }
}

/// A quill from its root to its tip, with a ridge where it leaves the coat.
fn quill(o: &mut Vec<Op>, a: V3, b: V3, tip: f64, cfg: &Cfg) {
    let r = cfg.pick(0.66, 0.74);
    o.push(add(Cone(a, a.lerp(b, 0.45), 1.15 * r, r), 0.15));
    o.push(add(Cone(a.lerp(b, 0.45), b, r, tip), 0.05));
}

/// The quills on the back; none where the nightcap hangs, and the steeper ones hold the lines.
fn quills(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 3);
    let sharp = cfg.pick(0.24, 0.5);
    for (row, along) in linspace(-0.72, 0.84, 8).enumerate() {
        for deg in if row % 2 == 0 { vec![-32.0, -11.0, 11.0, 32.0] } else { vec![-22.0, 0.0, 22.0] } {
            let (q, out) = hull(along + g.uniform(-0.02, 0.02), deg + g.uniform(-3.0, 3.0));
            let d = (out + v(0.35, 0.0, 0.25)).unit();
            let tip = q + d * g.uniform(4.6, 6.0);
            let near = |p: V3| (p - CROWN[1]).len() < 3.6 || (p - CROWN[0].lerp(CROWN[1], 0.6)).len() < 1.6;
            if near(tip) || near(q.lerp(tip, 0.7)) {
                continue;
            }
            quill(o, at.at(q - out * 1.2), at.at(tip), sharp, cfg);
        }
    }
    let blunt = cfg.pick(0.42, 0.55);
    for [a, b] in POSTS {
        quill(o, at.at(a), at.at(b), blunt, cfg);
        quill(o, at.at(mirror(a)), at.at(mirror(b)), blunt, cfg);
    }
    quill(o, at.at(CROWN[0]), at.at(CROWN[1]), blunt, cfg);
}

/// The serpent's head: cheeks blown up, since the snout is pegged shut, and eyes that squint at the peg.
fn head(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    // x to its left, y up, z forward
    let l = Local::new(at.at(HEAD), basis(FORWARD, UP), 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.0], [2.8, 2.2, 2.9]), 0.6));
    o.push(add(l.cone([0.0, -0.2, 1.0], [0.0, -0.35, 4.6], 1.9, 1.15), 0.6));
    o.push(add(l.ell([0.0, -0.3, 5.0], [1.3, 1.05, 1.15]), 0.3));
    let line = cfg.pick(0.2, 0.28);
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([1.9 * s, -0.8, 0.6], [1.6, 1.45, 1.9]), 0.35));
        o.push(sub(l.vine(&[[0.35 * s, -0.75, 6.1], [1.2 * s, -0.8, 5.0], [1.75 * s, -0.9, 3.2], [2.5 * s, -1.5, 2.4]], &[line]), 0.04));
        let eye = v(1.45 * s, 1.15, 1.9);
        o.push(add(l.sphere(eye.0, 1.1), 0.08));
        let look = v(-0.42 * s, 0.05, 0.9).unit();
        o.push(sub(l.sphere((eye + look * 1.12).0, cfg.pick(0.36, 0.44)), 0.03));
        // worried brow, high in the middle
        o.push(add(l.vine(&[[0.55 * s, 2.5, 1.9], [1.5 * s, 2.35, 1.9], [2.4 * s, 1.75, 1.5]], &[0.42, 0.5, 0.4]), 0.08));
    }
    // it has to breathe through the mouth, so the tongue hangs out
    let t = cfg.pick(0.46, 0.58);
    o.push(add(l.vine(&[[0.6, -0.9, 4.6], [0.9, -1.5, 6.1], [1.0, -2.8, 6.5]], &[t]), 0.1));
    for x in [0.35, 1.75] {
        o.push(add(l.cone([1.0, -2.7, 6.5], [x, -4.0, 6.3], t, cfg.pick(0.36, 0.5)), 0.08));
    }
    // the peg: a split stick with a knob
    let r = cfg.pick(0.46, 0.55);
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([0.35 * s, 2.4, 5.1], [1.3 * s, -0.7, 5.0], r, r), 0.04));
    }
    o.push(add(l.cone([0.0, 1.9, 5.1], [0.0, 2.9, 5.1], 0.62, 0.62), 0.05));
    o.push(add(l.sphere([0.0, 3.3, 5.1], 0.82), 0.05));
}

/// A piece of cloth with this outline (x across, y up) in the middle plane of l, z out of it, with soft folds from top to bottom.
fn cloth(l: &Local, outline: &[(f64, f64)], cfg: &Cfg) -> impl Prim {
    let plate = Plate::new(l.c, l.dir(1.0, 0.0, 0.0), l.dir(0.0, 1.0, 0.0), outline, cfg.pick(0.85, 1.15));
    let f = *l;
    let (lo, hi) = plate.bbox();
    let wave = move |p: V3| {
        let q = f.local(p);
        // deeper toward the hem; the folds move the cloth and leave its thickness as it is
        0.8 * plate.at(p + f.dir(0.0, 0.0, 1.0) * (step(4.5, -2.0, q[1]) * 0.32 * (1.9 * q[0] + 0.25 * q[1]).sin()))
    };
    Func(wave, lo - V3::splat(0.4), hi + V3::splat(0.4))
}

/// A wooden peg astride a line at q, for cloth whose face looks along out.
fn peg(o: &mut Vec<Op>, q: V3, out: V3, cfg: &Cfg) {
    let r = cfg.pick(0.4, 0.52);
    o.push(add(Cone(q + UP * 0.9 + out * 0.35, q - UP * 1.0 + out * 0.5, r, r), 0.05));
    o.push(add(Sphere(q + UP * 1.1 + out * 0.3, 1.35 * r), 0.05));
}

/// Two lines with the washing: a shirt and a striped stocking before the viewer, patched drawers on the far side.
fn washing(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let cord = cfg.r_haft(0.45);
    let [a, b] = POSTS.map(|q| q[1] - UP * 0.5);
    let dip = v(2.4, -5.45, 18.6);
    for far in [false, true] {
        let place = |q: V3| at.at(if far { mirror(q) } else { q });
        o.push(add(vine(&[place(a), place(dip), place(b)], &[cord]), 0.05));
        for q in [a, b] {
            o.push(add(Sphere(place(q), 1.9 * cord), 0.05));
        }
    }
    let fine = cfg.pick(0.36, 0.5);

    let up = HANG.unit();
    let l = Local::new(at.at(SHIRT), M3([v(1.0, 0.0, 0.0), up, v(1.0, 0.0, 0.0).cross(up)]), 1.0);
    let half = [(2.5, -4.1), (2.2, 0.4), (3.2, -1.9), (4.7, -1.2), (3.1, 3.2), (1.1, 4.2)];
    let mut outline = half.to_vec();
    outline.push((0.0, 3.1));
    outline.extend(half.iter().rev().map(|&(x, y)| (-x, y)));
    o.push(add(cloth(&l, &outline, cfg), 0.08));
    let z = 0.42;
    for y in [1.9, 0.4, -1.1] {
        o.push(add(l.sphere([0.0, y, z], cfg.pick(0.38, 0.5)), 0.03));
    }
    // a heart sewn on
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([1.35 + 0.35 * s, -2.0, z], [1.35, -2.75, z], fine, fine), 0.06));
    }
    // rolled collar
    o.push(add(l.vine(&[[-1.1, 4.1, z], [0.0, 3.0, 1.3 * z], [1.1, 4.1, z]], &[fine]), 0.08));
    for x in [-2.2, 2.2] {
        peg(o, l.p(x, 3.6, 0.0), v(0.0, -1.0, 0.0), cfg);
    }

    // the stocking, toe down
    let leg = [[-3.7, -5.6, 19.4], [-3.8, -5.9, 16.4], [-3.6, -6.1, 13.9], [-4.5, -6.5, 12.7], [-5.7, -6.8, 12.4]];
    o.push(add(at.vine(&leg, &[1.05, 0.95, 0.9, 0.95, 0.8]), 0.08));
    for t in cfg.choose(vec![0.12, 0.34, 0.56, 0.78], vec![0.2, 0.6]) {
        let q = V3(leg[0]).lerp(V3(leg[1]), t);
        o.push(sub(Ring(at.at(q), (V3(leg[0]) - V3(leg[1])).unit(), 1.1, cfg.pick(0.2, 0.28)), 0.05));
    }
    peg(o, at.p(-3.7, -5.6, 19.4), v(0.0, -1.0, 0.0), cfg);

    // the drawers
    let up = mirror(HANG) - mirror(V3::default());
    let l = Local::new(at.at(mirror(SHIRT)), M3([v(-1.0, 0.0, 0.0), up.unit(), v(-1.0, 0.0, 0.0).cross(up.unit())]), 1.0);
    let half = [(0.4, -0.2), (1.0, -3.9), (3.7, -3.9), (3.3, 0.2), (2.6, 4.0)];
    let mut outline = half.to_vec();
    outline.extend(half.iter().rev().map(|&(x, y)| (-x, y)));
    o.push(add(cloth(&l, &outline, cfg), 0.08));
    for s in [-1.0, 1.0] {
        // frilled cuffs with a ribbon
        o.push(add(l.cone([1.0 * s, -3.3, 0.0], [3.6 * s, -3.3, 0.0], 0.75, 0.75), 0.08));
        o.push(add(l.sphere([2.3 * s, -3.3, 0.7], cfg.pick(0.45, 0.55)), 0.05));
        peg(o, l.p(2.0 * s, 3.6, 0.0), v(0.0, 1.0, 0.0), cfg);
    }
    o.push(add(l.cone([-2.6, 3.7, 0.0], [2.6, 3.7, 0.0], 0.7, 0.7), 0.08));
    o.push(add(l.cuboid([1.7, 0.6, 0.35], [0.85, 0.8, 0.35], 0.1), 0.04));
}

/// A nightcap on the highest quill, a sock on the tip of the tail.
fn trophies(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    o.push(add(nightcap(at), 0.1));
    o.push(add(Ring(at.at(CROWN[1] - UP * 1.8), UP, 1.55, cfg.pick(0.45, 0.55)), 0.06));
    o.push(add(at.sphere((CROWN[1] + v(3.1, -1.1, -0.8)).0, 0.95), 0.05));

    let (a, b) = (TAIL[4], TAIL[5]);
    let d = (b - a).unit();
    o.push(add(at.vine(&[a.lerp(b, 0.25).0, b.0, (b + d * 0.8 + v(-0.6, -0.5, 0.2)).0, (b + d * 0.9 + v(-2.0, -1.5, 0.0)).0], &[1.45, 1.35, 1.4, 1.05]), 0.08));
    o.push(add(Ring(at.at(a.lerp(b, 0.25)), d, 1.35, cfg.pick(0.42, 0.52)), 0.06));
    // darned at the heel
    o.push(add(at.sphere((b + d * 1.5 + v(0.3, 0.1, 0.0)).0, 0.8), 0.15));
}

/// Her frame: under her feet, -y where she turns.
fn on_tub(at: &Local) -> Local {
    Local::new(at.at(TUB) + UP * TUB_H, facing(TOWARD, UP), 1.0)
}

fn shoulder(l: &Local, s: f64) -> V3 {
    l.p(1.7 * s, -0.1, 8.3)
}

/// The nightcap's line, over the tip of its quill and down to the bobble.
fn nightcap(at: &Local) -> Tube {
    let t = at.at(CROWN[1]);
    let cap = [t - UP * 1.6, t + v(0.1, 0.0, 0.4), t + v(1.0, -0.2, 1.7), t + v(2.4, -0.7, 1.3), t + v(3.1, -1.1, -0.2)];
    vine(&cap, &[1.7, 1.45, 1.05, 0.75, 0.6])
}

/// Upturned washtub, and the halfling on it. at: the middle of the base top.
fn washerwoman(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let t = Local::new(at.at(TUB), M3::ID, 1.0);
    o.push(add(t.disc([0.0, 0.0, -0.4], [0.0, 0.0, TUB_H], 3.4, 2.9, 0.2), 0.05));
    let staves = cfg.choose(16, 11);
    for i in 0..staves {
        let (s, c) = (std::f64::consts::TAU * i as f64 / staves as f64).sin_cos();
        o.push(sub(t.cone([3.42 * c, 3.42 * s, 0.4], [2.92 * c, 2.92 * s, TUB_H + 0.2], cfg.pick(0.18, 0.26), cfg.pick(0.18, 0.26)), 0.04));
    }
    for (z, r) in [(1.0, 3.29), (3.5, 3.02)] {
        o.push(add(Ring(t.p(0.0, 0.0, z), UP, r, cfg.pick(0.34, 0.5)), 0.05));
    }

    let l = on_tub(at);
    let (pleats, deep) = (cfg.choose(13.0, 9.0), cfg.pick(0.2, 0.16));
    let k = l;
    let folds = move |p: V3| {
        let q = k.local(p);
        deep * (pleats * q[0].atan2(-q[1])).sin() * step(5.0, 1.5, q[2])
    };
    let skirt = vec![part(l.disc([0.0, 0.1, 0.5], [0.0, 0.0, 5.6], 2.75, 1.7, 0.4)), part(l.ell([0.0, 0.35, 4.6], [2.2, 2.0, 1.7]))];
    o.push(add(Displace(Union(skirt, 0.6), folds, deep), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([0.95 * s, -1.9, 0.35], [0.8, 1.3, 0.6]), 0.08));
    }
    o.push(add(l.cone([0.0, 0.0, 5.4], [0.0, -0.1, 7.9], 1.8, 1.75), 0.3));
    o.push(add(l.ell([0.0, -0.8, 7.5], [1.75, 1.35, 1.2]), 0.4));
    // apron strings with a bow behind, which is the side one sees
    o.push(add(Ring(l.p(0.0, 0.0, 5.7), UP, 1.72, cfg.pick(0.36, 0.5)), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([0.8 * s, 2.15, 5.8], [0.9, 0.48, 0.55], rot(0.0, 18.0 * s, 0.0)), 0.06));
        o.push(add(l.vine(&[[0.1 * s, 2.0, 5.6], [0.5 * s, 2.45, 4.4], [0.7 * s, 2.7, 3.0]], &[cfg.pick(0.36, 0.5)]), 0.08));
    }
    o.push(add(l.sphere([0.0, 2.1, 5.7], 0.55), 0.05));
    // sleeves rolled up over the elbow, bare forearms
    for (s, hand) in [(-1.0, HANDS[0]), (1.0, HANDS[1])] {
        let shoulder = shoulder(&l, s);
        let (elbow, wrist) = two_bone(shoulder, at.at(hand), ARM, ARM, l.dir(0.8 * s, 0.0, -1.0));
        o.push(add(Tube::new(&[shoulder, elbow], &[1.15, 0.95], true), 0.25));
        o.push(add(Ring(elbow, (wrist - shoulder).unit(), 0.75, 0.42), 0.08));
        o.push(add(Cone(elbow, wrist, 0.75, 0.55), 0.12));
        o.push(add(Sphere(wrist, 0.82), 0.12));
    }
    // she looks over her shoulder at the beast's face
    o.push(add(l.cone([0.0, 0.0, 8.3], [0.0, 0.0, 10.4], 0.95, 0.85), 0.25));
    let f = Local::new(l.p(0.0, -0.1, 11.7), facing(v(-0.93, -0.36, 0.06), UP), 0.98);
    let smile = [[-0.55, -1.95, -1.2], [-0.2, -2.1, -1.38], [0.25, -2.1, -1.38], [0.65, -1.92, -1.1]];
    o.extend(kerchief_head(cfg, &f, (0.02, 0.12), [(0.6, 0.18), (0.6, 0.18)], &smile));
}

/// A basket heaped with washing. l: on the ground.
fn basket(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    o.push(add(l.disc([0.0, 0.0, -0.3], [0.0, 0.0, 2.9], 2.1, 2.6, 0.15), 0.05));
    // wickerwork: rods round the basket, crossed by stakes
    let w = cfg.pick(0.34, 0.5);
    for z in cfg.choose(vec![0.5, 1.15, 1.8, 2.45], vec![0.8, 2.0]) {
        o.push(add(Ring(l.p(0.0, 0.0, z), UP, 2.1 + 0.5 * z / 2.9, w), 0.04));
    }
    for i in 0..cfg.choose(12, 8) {
        let (s, c) = (std::f64::consts::TAU * i as f64 / cfg.choose(12.0, 8.0)).sin_cos();
        o.push(add(l.cone([2.35 * c, 2.35 * s, 0.1], [2.8 * c, 2.8 * s, 2.9], w, w), 0.04));
    }
    o.push(add(Ring(l.p(0.0, 0.0, 3.0), UP, 2.6, 0.5), 0.05));
    for (x, y, z, r) in [(-0.9, 0.5, 3.3, 1.5), (0.9, 0.7, 3.4, 1.4), (0.1, -0.8, 3.5, 1.5), (0.1, 0.3, 4.2, 1.3)] {
        o.push(add(l.ell_r([x, y, z], [r, 0.8 * r, 0.65 * r], rot(20.0 * x, -15.0 * y, 40.0 * x)), 0.12));
    }
    // a sleeve that hangs over the rim
    o.push(add(l.vine(&[[0.2, -1.0, 3.9], [0.5, -2.6, 3.7], [0.7, -3.3, 2.4], [0.9, -3.4, 1.0]], &[0.9, 0.8, 0.75, 0.9]), 0.1));
}

/// Where the river begins: positive on the bank, negative over the water.
fn bank(x: f64, y: f64) -> f64 {
    y + 15.2 - 1.1 * (0.33 * x + 0.6).sin()
}

/// Grass, and the ripples of the Huisne in front.
fn floor(x: f64, y: f64) -> f64 {
    let grass = 0.62 + 0.13 * (0.6 * x + (0.5 * y).sin()).sin() + 0.09 * (0.8 * y - 0.4 * x).sin();
    let water = 0.16 + 0.1 * (2.1 * bank(x, y) + 0.5 * (0.5 * x).sin()).sin();
    water + (grass - water) * step(-0.5, 0.5, bank(x, y))
}

/// The bank: washing stone with paddle and soap, suds, a duck, grass and pebbles.
fn riverside(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 4);
    let s = Local::new(at.p(-7.5, -13.2, 0.0), rot(0.0, 0.0, 14.0), 1.0);
    o.push(add(s.cuboid_r([0.0, 0.0, 0.9], [4.2, 2.3, 1.0], 0.35, rot(5.0, 0.0, 0.0)), 0.1));
    // the paddle, and a wet cloth under it
    o.push(add(s.ell([-0.7, 0.1, 1.95], [2.6, 1.6, 0.5]), 0.12));
    let p = Local::new(s.p(0.0, 0.0, 2.5), s.r * rot(0.0, 0.0, 24.0), 1.0);
    o.push(add(p.cuboid([-0.9, 0.0, 0.0], [1.7, 1.05, 0.42], 0.15), 0.05));
    o.push(add(p.cone([0.6, 0.0, 0.0], [3.6, 0.0, -0.1], 0.5, 0.55), 0.06));
    o.push(add(s.cuboid([3.0, -1.2, 2.1], [0.85, 0.6, 0.45], 0.2), 0.05));
    for (x, y, r) in [(-3.4, -16.4, 1.0), (-2.2, -17.0, 0.75), (-4.7, -17.3, 0.8), (-3.2, -17.9, 0.7), (-1.2, -16.2, 0.6), (-5.9, -16.8, 0.65)] {
        o.push(add(at.sphere([x, y, 0.15 + 0.25 * r], r), 0.06));
    }
    // the duck swims, so its feet are under water
    o.extend(duck(cfg, &Local::new(at.p(3.6, -18.4, -0.35), facing(v(-0.9, 0.3, 0.0), UP), 1.0), 0.5));
    for (x, y, r) in [(-19.4, 3.0, 1.5), (-14.6, 11.0, 1.9), (-12.4, 13.2, 1.2), (14.0, 15.4, 1.7), (-17.6, -8.6, 1.3), (15.4, -14.8, 1.2)] {
        o.push(add(boulder(at.p(x, y, 0.4), v(r, 0.85 * r, 0.75 * r), &mut g, 16), 0.1));
    }
    let tufts = [(-20.4, -3.0, 3.4), (-9.6, 15.0, 3.8), (2.0, 17.4, 4.0), (18.4, 11.4, 3.4), (-16.8, 8.0, 3.2), (-13.6, -13.8, 3.0), (1.2, -11.6, 2.4), (20.6, -4.2, 2.6)];
    for (i, (x, y, z)) in tufts.into_iter().enumerate() {
        o.extend(blades(cfg, at.p(x, y, 0.3), z, 7, SEED + 10 + i as u64));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let (_, h, r_top) = base_dims(DIAM);
    let at = Local::new(UP * h, M3::ID, 1.0);
    let mut o = vec![ground(h, r_top, 1.1, floor)];
    body(&mut o, &at, cfg);
    coat(&mut o, &at, cfg);
    quills(&mut o, &at, cfg);
    head(&mut o, &at, cfg);
    washing(&mut o, &at, cfg);
    trophies(&mut o, &at, cfg);
    washerwoman(&mut o, &at, cfg);
    basket(&mut o, &Local::new(at.p(17.0, -9.6, 0.4), M3::ID, 1.0), cfg);
    riverside(&mut o, &at, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.12, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    #[test]
    fn hands_reach_the_washing() {
        let at = Local::new(V3::default(), M3::ID, 1.0);
        let l = on_tub(&at);
        for (s, hand) in [(-1.0, HANDS[0]), (1.0, HANDS[1])] {
            let far = (shoulder(&l, s) - hand).len();
            assert!(far < 1.99 * ARM, "side {s}: {far:.2}");
        }
        let mut o = Vec::new();
        washing(&mut o, &at, &Cfg::default());
        for hand in HANDS {
            let gap = o.iter().filter(|q| !q.cut).map(|q| q.prim.at(hand)).fold(f64::INFINITY, f64::min);
            assert!(gap < 0.6, "nothing in the hand at {hand:?}: {gap:.2}");
        }
    }

    #[test]
    fn nightcap_is_the_top() {
        let cap = nightcap(&Local::new(V3::default(), M3::ID, 1.0));
        let inside = |z: f64| linspace(3.0, 9.0, 121).any(|x| linspace(0.0, 4.0, 81).any(|y| cap.at(v(x, y, z)) < 0.0));
        let top = linspace(27.0, 24.0, 301).find(|&z| inside(z)).expect("no nightcap");
        assert!((top - TOP).abs() < 0.06, "{top:.2}");
    }
}

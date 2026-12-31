//! Dokkaebi (#2769), Medium, 25 mm base: the goblin of Korean folklore, which grows out of a worn-out broom or other old household
//! things, loves wrestling, rice wine and buckwheat jelly, and owns a club that brings whatever it calls for. The club makes nothing: it
//! fetches what belongs to somebody else.
//! This one has called for one more bowl of jelly. The jelly came, and with it the dog that was guarding it, stake and all, which has
//! its teeth in the baggy trousers. The dokkaebi has eyes only for the bowl. Its topknot is still the end of the broom.
//! It stands on the right half of the scene (x < 0) and faces -y; the dog pulls toward +x.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::grip;
use crate::kits::legends::{eye, floor, fur, hide, soil};
use crate::kits::place::{facing, two_bone, Local};
use crate::kits::prims::{Inter, Plane};
use crate::kits::sculpt::{boulder, finish, lerp};
use crate::kits::sled_dog::{dog_head, dog_leg};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Op, Prim, Ring};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SEED: u64 = 2769;
/// Middle line of the dokkaebi.
const X: f64 = -3.6;
const HEAD: V3 = v(X, -1.8, 18.0);
const FORWARD: V3 = v(0.36, -0.93, 0.0);
/// Right and left shoulder, and the length of upper arm and forearm.
const SHOULDERS: [V3; 2] = [v(X - 2.9, 0.1, 14.0), v(X + 2.9, 0.1, 14.0)];
const ARM: [f64; 2] = [3.8, 3.6];
/// The fist on the club, the far end of the club, and where the back of the hand looks.
const FIST: V3 = v(-7.6, -4.0, 12.0);
const CLUB: V3 = v(-8.6, 4.0, 20.2);
const BACK: V3 = v(-0.72, -0.62, 0.31);
/// Foot of the bowl on the left hand.
const BOWL: V3 = v(4.0, -2.6, 17.9);
/// Middle of the dog on the ground.
const DOG: V3 = v(6.9, -2.0, 0.15);
/// Tips of the inner straws over the middle of the head, and the top of the figure.
const STRAW: f64 = 8.4;
const TOP: f64 = 26.6;

fn head_frame(at: &Local) -> Local {
    Local::new(at.at(HEAD), facing(FORWARD, UP), 1.0)
}

/// The dog's frame: it faces -x, its left side is toward the viewer.
fn dog_frame(at: &Local) -> Local {
    Local::new(at.at(DOG), facing(v(-1.0, 0.0, 0.0), UP), 1.0)
}

/// Where each arm ends: behind the fist, under the bowl.
fn wrists() -> [V3; 2] {
    [FIST + BACK * 1.1, BOWL + v(-0.7, 0.3, -1.8)]
}

/// Gathered cloth round the line a, b: a cone with `n` folds along it.
fn cloth(cfg: &Cfg, a: V3, b: V3, r: [f64; 2], n: f64) -> impl Prim {
    let m = crate::geom::basis(b - a, v(0.0, 1.0, 0.1));
    let deep = cfg.pick(0.13, 0.16);
    let fold = move |p: V3| {
        let q = m.inv(p - a);
        deep * (n * q[1].atan2(q[0]) + 0.5 * (0.9 * q[2]).sin()).sin() * (q[0].hypot(q[1]) / 0.6).min(1.0)
    };
    Displace(Cone(a, b, r[0], r[1]), fold, deep)
}

/// Bowl on the foot at the origin of l, r wide at the rim. Its hollow cuts what was there before.
fn bowl(o: &mut Vec<Op>, l: &Local, r: f64, h: f64) {
    o.push(add(l.disc([0.0, 0.0, -0.35], [0.0, 0.0, 0.3], 0.46 * r, 0.42 * r, 0.1), 0.05));
    o.push(add(l.disc([0.0; 3], [0.0, 0.0, h], 0.52 * r, r, 0.12), 0.06));
    o.push(sub(l.disc([0.0, 0.0, 0.55], [0.0, 0.0, h + 0.7], 0.42 * r, r - 0.05, 0.1), 0.06));
}

/// Sleeveless coat, open in front, and the bare chest and belly in it.
fn trunk(o: &mut Vec<Op>, at: &Local) {
    let (low, high, r) = (8.6, 13.4, [3.8, 3.05]);
    let coat = Inter(at.cone([X, 0.1, low], [X, 0.1, high], r[0], r[1]), Plane(at.p(X, 0.0, 7.5), -UP), 0.15);
    o.push(add(coat, 0.0));
    let edge = |z: f64| lerp(2.45, 1.0, (z - 7.5) / 7.0);
    o.push(sub(at.cone([X, -3.9, 7.2], [X, -3.4, 15.0], 2.6, 1.0), 0.05));
    o.push(add(at.ell([X, -0.6, 9.4], [3.35, 3.05, 3.0]), 0.06));
    o.push(add(at.ell([X, 0.0, 12.9], [2.85, 2.35, 2.6]), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(at.ell([X + 1.1 * s, -1.75, 12.7], [1.15, 0.7, 0.8]), 0.3));
        // band along the edge of the coat
        let line: Vec<[f64; 3]> = linspace(7.8, 14.4, 6)
            .map(|z| {
                let wide = lerp(r[0], r[1], ((z - low) / (high - low)).clamp(0.0, 1.0));
                [X + edge(z) * s, 0.2 - (wide * wide - edge(z).powi(2)).sqrt(), z]
            })
            .collect();
        o.push(add(at.vine(&line, &[0.46]), 0.06));
    }
    o.push(sub(at.ell([X + 0.1, -3.65, 9.0], [0.3, 0.4, 0.38]), 0.12)); // navel
    o.push(add(at.cone([X, 0.0, 14.0], [X, -1.2, 16.4], 2.0, 1.9), 0.5));
}

/// Baggy trousers, tied at the ankles, a sash with two hanging ends, straw shoes with turned-up toes.
fn legs(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    o.push(add(at.ell([X, 0.0, 6.7], [3.5, 2.9, 1.6]), 0.2));
    for s in [-1.0, 1.0] {
        let (hip, knee, cuff) = (at.p(X + 1.6 * s, 0.1, 6.3), at.p(X + 2.6 * s, -0.4, 4.2), at.p(X + 2.7 * s, -0.1, 2.6));
        o.push(add(cloth(cfg, hip, knee, [2.1, 2.05], 7.0), 0.4));
        o.push(add(cloth(cfg, knee, cuff, [2.0, 1.35], 8.0), 0.3));
        o.push(add(Ring(at.p(X + 2.7 * s, -0.1, 1.75), UP, 0.95, cfg.pick(0.36, 0.45)), 0.05));
        o.push(add(at.cone([X + 2.7 * s, -0.1, 2.4], [X + 2.75 * s, -0.4, 0.9], 1.0, 0.9), 0.1));
        let f = Local::new(at.p(X + 2.8 * s, -0.4, 0.35), rot(0.0, 0.0, 14.0 * s), 1.0);
        o.push(add(f.ell([0.0, -0.7, 0.45], [1.2, 2.1, 0.8]), 0.15));
        o.push(add(f.vine(&[[0.0, -2.0, 0.4], [0.0, -2.8, 0.7], [0.0, -3.0, 1.5]], &[0.75, 0.6, cfg.pick(0.4, 0.5)]), 0.2));
        let w = cfg.pick(0.13, 0.2);
        for y in cfg.choose(vec![-1.9, -1.4, -0.9], vec![-1.7, -1.0]) {
            o.push(sub(f.vine(&[[-1.1, y, 0.6], [0.0, y - 0.25, 1.22], [1.1, y, 0.6]], &[w]), 0.04)); // plaited straw
        }
    }
    o.push(add(at.ell([X, 0.0, 7.25], [3.75, 3.35, 0.6]), 0.08));
    let knot = [X + 1.0, -3.3, 7.1];
    o.push(add(at.sphere(knot, 0.72), 0.08));
    let r = cfg.pick(0.42, 0.52);
    for (x, z) in [(0.35, 4.3), (1.6, 4.9)] {
        o.push(add(at.vine(&[knot, [X + 0.5 * (1.0 + x), -3.4, 6.0], [X + x, -2.7, z]], &[0.5, r, 1.2 * r]), 0.08));
    }
}

/// The arms with short sleeves and hairy forearms, both hands, and the club over the shoulder.
fn arms(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let wrists = wrists();
    let (mut skin, mut lines) = (Vec::new(), Vec::new());
    for (i, pole) in [v(-0.5, 0.2, -0.9), v(0.5, 0.3, -1.0)].into_iter().enumerate() {
        let a = at.at(SHOULDERS[i]);
        let (e, w) = two_bone(a, at.at(wrists[i]), ARM[0], ARM[1], pole);
        o.push(add(cloth(cfg, a, a.lerp(e, 0.62), [1.7, 1.75], 6.0), 0.35));
        skin.push(add(Cone(a, e, 1.35, 1.2), 0.1));
        skin.push(add(Cone(e, w, 1.25, 0.95), 0.2));
        lines.push((e, e.lerp(w, 0.85)));
    }
    let coat = fur(cfg, &skin, &lines, 0.95, (0.3, 1.1), SEED + 1, |_| true);
    o.extend(skin);
    o.extend(coat);

    // club: a knotty branch, thick at the far end
    let (fist, end) = (at.at(FIST), at.at(CLUB));
    let d = (end - fist).unit();
    let r = cfg.r_haft(0.65);
    let along = |t: f64| fist.lerp(end, t);
    let butt = fist - d * 1.9;
    let wood = crate::kits::sculpt::vine(&[butt, fist, along(0.35), along(0.7), end], &[r, r, 0.95, 1.6, 1.85]);
    o.push(add(hide(wood, 0.9, cfg.pick(0.1, 0.05), SEED + 2), 0.08));
    o.push(add(crate::sdf::Sphere(butt, 1.3 * r), 0.1));
    let M3([side, other, _]) = crate::geom::basis(d, UP);
    for (i, t) in [0.58, 0.72, 0.84, 0.95, 0.66, 0.79, 0.9, 1.02].into_iter().enumerate() {
        let (s, c) = (2.4 * i as f64).sin_cos();
        let out = side * c + other * s;
        let wide = lerp(1.35, 1.85, (t - 0.55) / 0.45);
        o.push(add(Cone(along(t) + out * (0.6 * wide), along(t) + out * (wide + 0.3), 0.8, cfg.pick(0.42, 0.5)), 0.15));
    }
    o.extend(grip(cfg, fist, d, BACK, r, 1.3, 1.0));

    // the left hand carries the bowl on its spread fingers
    let l = Local::new(at.at(BOWL), M3::ID, 1.0);
    o.push(add(l.ell([-0.2, 0.1, -0.95], [1.35, 1.35, 0.7]), 0.25));
    let r = cfg.pick(0.44, 0.52);
    for deg in cfg.choose(vec![-150.0, -100.0, -62.0, -24.0, 14.0], vec![-150.0, -90.0, -40.0, 10.0]) {
        let (s, c) = f64::to_radians(deg).sin_cos();
        o.push(add(l.vine(&[[0.8 * c, 0.8 * s, -0.9], [1.6 * c, 1.6 * s, -0.55], [2.0 * c, 2.0 * s, 0.45]], &[0.55, r, r]), 0.1));
    }
}

/// Buckwheat jelly: a block with slices cut from it, chopped leek on top.
fn jelly(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = Local::new(at.at(BOWL), rot(0.0, 0.0, 12.0), 1.0);
    bowl(o, &l, 2.5, 1.9);
    o.push(add(l.cuboid([0.1, 0.4, 1.7], [1.25, 0.95, 1.4], 0.2), 0.05));
    let w = cfg.pick(0.13, 0.2);
    for x in [-0.35, 0.55] {
        o.push(sub(l.vine(&[[x, -0.6, 1.6], [x, -0.6, 3.12], [x, 1.4, 3.12]], &[w]), 0.04));
    }
    for (x, turn) in [(-0.75, -14.0), (0.75, 10.0)] {
        o.push(add(l.cuboid_r([x, -1.05, 1.45], [0.62, 0.32, 0.95], 0.15, rot(24.0, turn, 0.0)), 0.04));
    }
    for (x, y) in cfg.choose(vec![(-0.6, 0.6), (0.1, 0.1), (0.9, 0.7), (0.2, 0.95)], vec![(-0.5, 0.5), (0.7, 0.4)]) {
        o.push(add(l.sphere([x, y, 3.15], cfg.pick(0.27, 0.42)), 0.03));
    }
}

/// Face like the demon on a roof tile: bulging eyes on the bowl, broad nose, wide grin, brows and beard of straw. The topknot is the
/// end of the broom, bound with a cord.
fn head(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = head_frame(at);
    let end = cfg.pick(0.22, 0.42);
    o.push(add(l.ell([0.0, 0.1, 0.2], [3.0, 2.7, 2.9]), 0.5));
    o.push(add(l.ell([0.0, -0.7, -1.6], [2.5, 2.1, 1.7]), 0.5));
    o.push(add(l.ell([0.0, -1.5, 1.9], [2.4, 1.0, 0.85]), 0.3)); // ridge that carries the brows
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([1.8 * s, -1.7, -0.35], [0.9, 0.8, 0.75]), 0.25));
        o.extend(eye(cfg, &l, [1.2 * s, -2.0, 1.15], 0.98, [0.62, -0.76, 0.18], [0.4, 0.45]));
        // ears
        o.push(add(l.cone([2.6 * s, 0.4, 0.1], [4.0 * s, 0.6, 1.3], 0.95, cfg.pick(0.4, 0.5)), 0.2));
        o.push(sub(l.cone([2.95 * s, -0.5, 0.25], [3.7 * s, 0.05, 1.0], 0.45, 0.25), 0.1));
        // brows that curl up at their ends
        let b = cfg.pick(0.45, 0.52);
        o.push(add(l.vine(&[[0.35 * s, -2.5, 1.95], [1.3 * s, -2.3, 2.5], [2.4 * s, -1.5, 2.3], [2.95 * s, -1.4, 3.0]], &[b, 1.3 * b, 1.1 * b, end]), 0.12));
        // nostrils
        o.push(add(l.sphere([0.72 * s, -2.95, -0.15], 0.5), 0.15));
    }
    o.push(add(l.ell([0.0, -2.95, 0.1], [0.75, 0.85, 0.65]), 0.2));
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere([0.5 * s, -3.4, -0.45], cfg.pick(0.2, 0.26)), 0.06));
    }

    // the grin, a gap in its upper row, one tooth that stands up from below
    let grin = [[-2.0, -2.0, -0.95], [-1.05, -2.7, -1.6], [0.1, -2.9, -1.8], [1.2, -2.65, -1.55], [2.0, -2.0, -0.85]];
    o.push(sub(l.vine(&grin, &[0.3, 0.55, 0.62, 0.55, 0.3]), 0.06));
    let tooth = cfg.pick(0.3, 0.42);
    for (x, y, z) in cfg.choose(vec![(-1.25, -2.2, -1.0), (-0.6, -2.45, -1.15), (0.7, -2.4, -1.12), (1.3, -2.15, -0.95)], vec![(-1.05, -2.3, -1.05), (1.0, -2.3, -1.05)]) {
        o.push(add(l.cone([x, y + 0.1, z + 0.2], [x, y - 0.12, z - 0.45], tooth, 0.9 * tooth), 0.03));
    }
    o.push(add(l.cone([-0.55, -2.35, -2.35], [-0.6, -3.0, -1.3], 0.42, cfg.pick(0.24, 0.42)), 0.05));
    // the tongue is on its way to the bowl
    let t = cfg.pick(0.48, 0.55);
    o.push(add(l.vine(&[[0.6, -2.0, -1.8], [1.3, -3.1, -1.75], [2.1, -3.2, -1.3], [2.5, -2.95, -0.5]], &[t, 1.15 * t, 1.1 * t, t]), 0.06));

    let mut g = Rng::new(SEED + 3);
    let n = cfg.choose(11, 7);
    for i in 0..n {
        let a = lerp(-82.0, 82.0, i as f64 / (n - 1) as f64) + g.uniform(-3.0, 3.0);
        let (s, c) = a.to_radians().sin_cos();
        let long = g.uniform(1.2, 1.8) + 0.6 * c;
        let line = [[2.0 * s, -0.5 - 1.5 * c, -2.4], [2.5 * s, -0.8 - 1.9 * c, -3.0], [2.8 * s, -0.9 - 1.9 * c, -2.9 - long]];
        o.push(add(l.vine(&line, &[0.6, 0.52, end]), 0.12));
    }

    // hair drawn up into the binding
    let n = cfg.choose(15, 10);
    for a in (0..n).map(|i| TAU * (i as f64 + 0.5) / n as f64) {
        let (s, c) = a.sin_cos(); // c = 1 in front
        let low = 28.0 + 20.0 * c;
        let q = |el: f64, out: f64| {
            let (se, ce) = el.to_radians().sin_cos();
            [(3.0 + out) * ce * s, 0.1 - (2.7 + out) * ce * c, 0.2 + (2.9 + out) * se]
        };
        o.push(add(l.vine(&[q(low, -0.1), q(0.5 * (low + 80.0), 0.12), [0.55 * s, 0.4 - 0.55 * c, 3.7]], &[0.4, 0.58, 0.5]), 0.1));
    }
    let up = l.dir(0.0, 0.0, 1.0);
    o.push(add(l.disc([0.0, 0.4, 2.6], [0.0, 0.4, 4.9], 1.05, 0.95, 0.15), 0.15));
    for z in [3.5, 4.2] {
        o.push(add(Ring(l.p(0.0, 0.4, z), up, 1.0, cfg.pick(0.36, 0.45)), 0.04));
    }
    o.push(add(l.disc([0.0, 0.4, 4.5], [0.0, 0.4, 6.9], 0.85, 1.7, 0.2), 0.1));
    let r = cfg.pick(0.36, 0.5);
    for (n, wide, z) in [(cfg.choose(5, 4), 0.95, STRAW), (cfg.choose(12, 8), 2.3, 7.6)] {
        for i in 0..n {
            let (s, c) = (TAU * (i as f64 + 0.3) / n as f64).sin_cos();
            let wide = wide * g.uniform(0.88, 1.08);
            o.push(add(l.cone([0.6 * s, 0.4 + 0.6 * c, 4.6], [wide * s, 0.4 + wide * c, z], r, end), 0.06));
        }
    }
}

/// The dog: forelegs braced, hindquarters down, tail curled over its back, the pulled-out stake on its rope.
fn dog(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = dog_frame(at);
    let body = vec![
        add(l.ell([0.0, -1.2, 4.2], [1.4, 1.7, 1.55]), 0.0),
        add(l.cone([0.0, -0.8, 4.1], [0.0, 1.9, 3.3], 1.3, 1.15), 0.4),
        add(l.ell([0.0, 2.0, 3.1], [1.4, 1.4, 1.4]), 0.4),
        add(l.cone([0.0, -1.7, 4.7], [0.0, -3.0, 5.9], 1.2, 1.0), 0.5),
    ];
    let coat = fur(cfg, &body, &[(l.p(0.0, -2.0, 4.3), l.p(0.0, 3.0, 3.0))], 0.9, (0.3, 1.0), SEED + 4, |_| true);
    o.extend(body);
    o.extend(coat);
    let r = cfg.pick(1.0, 1.12);
    for s in [-1.0, 1.0] {
        let fore = [[0.85 * s, -1.5, 3.9], [1.0 * s, -1.9, 2.5], [1.0 * s, -2.9, 1.1], [1.0 * s, -3.4, 0.55]];
        o.extend(dog_leg(cfg, &l, fore, [0.85, 0.62, 0.5, 0.46].map(|q| q * r)));
        let hind = [[0.8 * s, 2.0, 2.9], [1.25 * s, 1.0, 1.9], [1.25 * s, 2.4, 1.2], [1.25 * s, 1.8, 0.5]];
        o.extend(dog_leg(cfg, &l, hind, [1.1, 0.8, 0.5, 0.46].map(|q| q * r)));
    }
    let tail = [[0.0, 2.8, 3.8], [0.0, 3.9, 4.8], [0.1, 3.9, 6.1], [0.2, 2.9, 6.8], [0.25, 2.1, 6.2]];
    o.push(add(l.vine(&tail, &[0.6, 0.75, 0.8, 0.72, 0.5]), 0.2));

    let h = Local::new(l.p(0.0, -3.2, 6.1), l.r * facing(v(0.0, -1.0, -0.06), UP), 1.05);
    o.extend(dog_head(cfg, &h, false));
    for s in [-1.0, 1.0] {
        // brows drawn down, lips drawn up
        o.push(add(h.cone([0.2 * s, -1.1, 0.42], [0.85 * s, -0.75, 0.85], cfg.pick(0.24, 0.4), cfg.pick(0.24, 0.4)), 0.06));
        o.push(add(h.cone([0.3 * s, -1.75, -0.4], [0.42 * s, -1.85, -0.95], cfg.pick(0.22, 0.4), cfg.pick(0.12, 0.4)), 0.04));
    }

    // collar, rope, and the stake it was tied to
    let along = (l.p(0.0, -3.0, 5.9) - l.p(0.0, -1.7, 4.7)).unit();
    o.push(add(Ring(l.p(0.0, -2.2, 5.15), along, 1.2, cfg.pick(0.34, 0.45)), 0.05));
    let r = cfg.r_haft(0.45);
    let rope = [[1.1, -2.1, 4.7], [1.9, -1.4, 2.7], [2.4, -0.2, 0.75], [2.3, 1.6, 0.55], [3.3, 2.0, 0.6], [4.0, 0.9, 0.85]];
    o.push(add(l.vine(&rope, &[r]), 0.08));
    let (a, b) = (l.p(3.7, -1.6, 0.85), l.p(4.35, 2.0, 0.85));
    o.push(add(Cone(a, b, 0.72, 0.68), 0.05));
    let d = (b - a).unit();
    o.push(add(Cone(a, a - d * 1.4, 0.7, cfg.pick(0.25, 0.42)), 0.04));
    for t in [0.66, 0.84] {
        o.push(add(Ring(a.lerp(b, t), d, 0.72, cfg.pick(0.32, 0.42)), 0.04));
    }
}

/// Seat of the trousers between the leg and the dog's teeth.
fn tug(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let r = cfg.pick(0.42, 0.52);
    let line = [[-0.5, -0.9, 4.6], [0.5, -1.5, 5.0], [1.3, -1.95, 5.3], [2.1, -2.0, 5.45]];
    o.push(add(at.vine(&line, &[1.5, 0.85, r, r]), 0.45));
    let w = cfg.pick(0.14, 0.2);
    for (y, z) in [(-0.35, 0.55), (-0.75, -0.15)] {
        let fold = [[-2.0, -2.35 + y, 4.6 + z], [-0.7, -1.95 + y, 4.75 + z], [0.4, -1.7 + 0.8 * y, 5.0 + 0.8 * z]];
        o.push(sub(at.vine(&fold, &[0.6 * w, w, 0.8 * w]), 0.08));
    }
}

/// What the club fetched before: a jar with a lid, empty bowls.
fn loot(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let j = Local::new(at.p(4.0, 6.3, 0.0), M3::ID, 1.0);
    o.push(add(j.disc([0.0, 0.0, -0.3], [0.0, 0.0, 3.5], 1.7, 2.9, 0.3), 0.1));
    o.push(add(j.disc([0.0, 0.0, 3.4], [0.0, 0.0, 6.0], 2.9, 2.0, 0.3), 0.15));
    o.push(add(j.disc([0.0, 0.0, 5.9], [0.0, 0.0, 6.6], 2.25, 2.25, 0.15), 0.06));
    o.push(add(j.disc([0.0, 0.0, 6.5], [0.0, 0.0, 7.4], 2.55, 2.0, 0.2), 0.05));
    o.push(add(j.sphere([0.0, 0.0, 7.6], 0.65), 0.1));
    // a wave drawn into the glaze with a finger
    let wave: Vec<[f64; 3]> = linspace(0.0, 1.0, cfg.choose(33, 21))
        .map(|t| {
            let ((s, c), z) = ((TAU * t).sin_cos(), 4.5 + 0.45 * (7.0 * TAU * t).sin());
            let r = 2.9 - 0.9 * (z - 3.4) / 2.6;
            [r * s, r * c, z]
        })
        .collect();
    o.push(sub(j.vine(&wave, &[cfg.pick(0.17, 0.24)]), 0.06));

    for i in 0..3 {
        let q = Local::new(at.p(-3.2 + 0.12 * f64::from(i % 2), -8.3, 0.75 + 0.7 * f64::from(i)), rot(3.0 * f64::from(i % 2), 0.0, 0.0), 1.0);
        bowl(o, &q, 1.75, 1.15);
    }
    let tipped = Local::new(at.p(1.3, -7.2, 1.5), facing(v(0.0, 0.0, -1.0), v(0.25, -0.86, 0.42)), 1.0);
    bowl(o, &tipped, 1.7, 1.2);
    let mut rng = Rng::new(SEED + 5);
    for (x, y, s) in [(-9.0, 3.8, 1.3), (-7.6, 5.8, 0.9), (-2.2, 8.6, 1.2), (-9.2, -4.6, 0.9), (9.6, 2.6, 0.9)] {
        o.push(add(boulder(at.p(x, y, 0.5), v(1.0, 0.85, 0.75) * s, &mut rng, 14), 0.08));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let at = Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0);
    let mut o = vec![floor(DIAM, soil(cfg, SEED))];
    loot(&mut o, &at, cfg);
    trunk(&mut o, &at);
    legs(&mut o, &at, cfg);
    tug(&mut o, &at, cfg);
    head(&mut o, &at, cfg);
    // the hollow of the bowl comes before the fingers round it
    jelly(&mut o, &at, cfg);
    arms(&mut o, &at, cfg);
    dog(&mut o, &at, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.1, cfg.pick(0.02, 0.06), &parts(cfg))?, &[("top", TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place() -> Local {
        Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0)
    }

    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    #[test]
    fn arms_reach_the_club_and_the_bowl() {
        for (a, w) in SHOULDERS.into_iter().zip(wrists()) {
            let far = (a - w).len();
            assert!(far < 0.95 * (ARM[0] + ARM[1]), "{far:.2}");
        }
    }

    #[test]
    fn the_dog_has_hold_of_the_trousers() {
        let (at, cfg) = (place(), Cfg::default());
        let (mut cloth, mut beast) = (Vec::new(), Vec::new());
        tug(&mut cloth, &at, &cfg);
        dog(&mut beast, &at, &cfg);
        let bite = at.p(2.0, -2.0, 5.6);
        let inside = |o: &[Op]| o.iter().filter(|a| !a.cut).map(|a| a.prim.at(bite)).fold(f64::INFINITY, f64::min);
        assert!(inside(&cloth) < -0.1 && inside(&beast) < -0.1, "{:.2} {:.2}", inside(&cloth), inside(&beast));
    }

    #[test]
    fn what_tells_the_story_is_in_view() {
        // seen from the front and a little above: both eyes, the jelly, the topknot, the dog's eye, its collar, the stake
        let (at, cfg) = (place(), Cfg::default());
        let o = parts(&cfg);
        let (l, d) = (head_frame(&at), dog_frame(&at));
        let view = v(0.0, -0.94, 0.34).unit();
        let points = [l.p(-1.2, -3.1, 1.15), l.p(1.2, -3.1, 1.15), at.at(BOWL + v(0.0, -1.6, 2.6)), l.p(0.0, -1.3, 6.0), d.p(1.0, -4.2, 6.4), d.p(1.7, -2.2, 5.3), d.p(4.9, 0.0, 1.4)];
        for (i, q) in points.into_iter().enumerate() {
            for t in linspace(0.5, 14.0, 80) {
                let p = q + view * t;
                let near = o.iter().filter(|a| !a.cut).map(|a| a.prim.at(p)).fold(f64::INFINITY, f64::min);
                assert!(near > 0.0, "point {i} is covered {t:.1} mm before it");
            }
        }
    }

    #[test]
    fn a_straw_is_the_top() {
        let h = base_dims(DIAM).1;
        let top = parts(&Cfg::default()).iter().filter(|q| !q.cut).map(|q| q.prim.bbox().1[2]).fold(0.0, f64::max) - h;
        // the box of a cone takes the radius of its thick end
        assert!((HEAD[2] + STRAW + 0.22 - TOP).abs() < 0.05 && top > TOP && top < TOP + 0.2, "{top:.2}");
    }
}

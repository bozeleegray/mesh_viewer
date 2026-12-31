//! Snow Golem (#2754), Large, 50 mm base. Children build snowmen, so this one builds men: it has packed an adventurer in snow up to
//! the neck, put a bucket on their head, stuck their sword in for an arm, and is pressing the carrot onto their nose. A twig thumb
//! is up and one eye shut, as a painter checks the proportions.
//! The carrot was its own: a robin has moved into the hole in its face. Its buttons are the shields of earlier visitors, an arrow
//! sits in its hat, and a finished work, a halfling with a pine cone for a nose, stands next to it.
//! The golem stands behind the middle, the adventurer in front on its right (x < 0), the halfling in front on its left.
use crate::bases::base_dims;
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::folk::{self, shoe, Mouth};
use crate::kits::legends::{eye, floor, hide};
use crate::kits::place::{facing, Local};
use crate::kits::prims::Strap;
use crate::kits::sculpt::{boulder, bump, finish, vine};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Displace, Op, Ring};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 50.0;
const SEED: u64 = 2754;
/// The three balls of the golem: middle and radii.
const LOW: (V3, V3) = (v(5.0, 6.5, 8.0), v(10.5, 10.0, 9.0));
const MID: (V3, V3) = (v(4.0, 4.5, 20.5), v(8.2, 7.6, 7.0));
const HEAD: V3 = v(2.2, 2.0, 31.2);
const HEAD_R: f64 = 5.7;
const FORWARD: V3 = v(-0.4, -0.88, -0.2);
/// Middle of the golem's left hand, and the tip of its thumb.
const THUMB: [V3; 2] = [v(14.5, -12.5, 25.5), v(14.0, -12.8, 30.2)];
/// Wrist of its right hand, and where on the carrot (0 at the nose) this one holds.
const WRIST: V3 = v(-6.6, -13.6, 21.4);
const HOLD: f64 = 4.3;
const CARROT: f64 = 7.2;
/// Top of the hat, in the frame of the head.
const HAT: [f64; 2] = [3.9, 10.6];

/// Someone packed in snow: where they stand, where they look, and their size.
struct Man {
    at: [f64; 2],
    fwd: V3,
    s: f64,
}
const ADVENTURER: Man = Man { at: [-12.5, -9.0], fwd: v(0.4, -0.92, 0.0), s: 1.0 };
const HALFLING: Man = Man { at: [12.4, -13.6], fwd: v(-0.12, -1.0, 0.0), s: 0.72 };

impl Man {
    fn body(&self, at: &Local) -> Local {
        Local::new(at.p(self.at[0], self.at[1], 0.0), facing(self.fwd, UP), self.s)
    }
    fn head(&self, at: &Local) -> Local {
        let b = self.body(at);
        Local::new(b.p(0.0, 0.0, 19.4), b.r, 1.15 * self.s)
    }
}

/// Origin on the top of the base.
fn frame() -> Local {
    Local::new(UP * base_dims(DIAM).1, M3::ID, 1.0)
}

fn golem_head(at: &Local) -> Local {
    Local::new(at.at(HEAD), facing(FORWARD, UP), 1.0)
}

/// Point on an ellipsoid and its normal: degrees from the front (positive toward +x) and up.
fn on((c, r): (V3, V3), side: f64, up: f64) -> (V3, V3) {
    let ((s, k), (n, m)) = (side.to_radians().sin_cos(), up.to_radians().sin_cos());
    let u = v(s * m, -k * m, n);
    (c + u.zip(r, |a, b| a * b), u.zip(r, |a, b| a / b).unit())
}

/// The same on the golem's head, in its frame.
fn on_head(side: f64, up: f64, out: f64) -> [f64; 3] {
    let (p, n) = on((V3::splat(0.0), V3::splat(HEAD_R)), side, up);
    (p + n * out).0
}

/// Snow with the track of the ball that was rolled up to the adventurer.
fn snow() -> impl Fn(f64, f64) -> f64 + Send + Sync + 'static {
    let (big, small) = (Noise3::new(3.0, SEED), Noise3::new(0.9, SEED + 1));
    move |x, y| {
        // an arc round this point
        let d = (x + 14.0).hypot(y + 32.0) - 22.0;
        let q = v(x, y, 0.0);
        let track = 0.5 * bump(d, 2.8) - 0.22 * bump(d.abs() - 3.3, 1.0);
        (0.72 + 0.16 * big.at(q) + 0.06 * small.at(q) - track).clamp(0.1, 1.05)
    }
}

/// Round shield that sits in the snow as a button.
fn shield(o: &mut Vec<Op>, at: &Local, cfg: &Cfg, (p, n): (V3, V3), r: f64) {
    let l = Local::new(at.at(p), basis(n, UP), 1.0);
    o.push(add(l.disc([0.0, 0.0, -1.3], [0.0, 0.0, 0.45], r, r, 0.12), 0.05));
    let groove = cfg.pick(0.13, 0.22);
    for x in [-0.6, -0.2, 0.2, 0.6] {
        let half = r * (1.0 - x * x as f64).sqrt();
        o.push(sub(l.cone([x * r, -half, 0.5], [x * r, half, 0.5], groove, groove), 0.03));
    }
    o.push(add(Ring(l.p(0.0, 0.0, 0.4), l.dir(0.0, 0.0, 1.0), r - 0.25, cfg.pick(0.38, 0.5)), 0.05));
    o.push(add(l.ell([0.0, 0.0, 0.4], [0.3 * r, 0.3 * r, 0.24 * r]), 0.08));
    for i in 0..8 {
        let (s, k) = (f64::from(i) * 45.0 + 22.0).to_radians().sin_cos();
        o.push(add(l.sphere([(r - 0.25) * k, (r - 0.25) * s, 0.72], cfg.pick(0.22, 0.32)), 0.04));
    }
    // the cut that ended the fight
    o.push(sub(l.cone([0.95 * r, 0.75 * r, 0.75], [0.35 * r, 0.3 * r, 0.65], cfg.pick(0.24, 0.32), 0.12), 0.03));
}

/// Shaft from a to b, with feathers at b.
fn arrow(o: &mut Vec<Op>, cfg: &Cfg, a: V3, b: V3) {
    let l = Local::new(b, basis(b - a, UP), 1.0);
    o.push(add(l.cone([0.0, 0.0, -(b - a).len()], [0.0; 3], cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.08));
    for turn in [0.0, 120.0, 240.0] {
        let m = rot(0.0, 0.0, turn);
        let c = m * v(0.0, 0.65, -1.3);
        o.push(add(l.cuboid_r(c.0, [cfg.pick(0.3, 0.5), 0.65, 1.2], 0.12, m), 0.05));
    }
}

/// Body with its scarf, buttons and branches for arms.
fn golem(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    for (i, ((c, r), k)) in [(LOW, 0.3), (MID, 0.7)].into_iter().enumerate() {
        o.push(add(hide(at.ell(c.0, r.0), 1.7, 0.24, SEED + 10 + i as u64), k));
    }
    // snow heaped round the foot
    for (x, y, r) in [(-3.6, 1.0, 2.6), (13.4, 1.4, 2.8), (4.0, -2.4, 2.6), (14.0, 11.0, 2.8), (-3.0, 12.5, 2.8)] {
        o.push(add(hide(at.ell([x, y, 0.2], [r, r, 1.5]), 1.2, 0.18, SEED + 12), 0.6));
    }
    shield(o, at, cfg, on(LOW, -4.0, 4.0), 3.7);
    shield(o, at, cfg, on(MID, -4.0, -12.0), 2.2);

    // the arrow in its back
    let (p, n) = on(MID, 150.0, 12.0);
    arrow(o, cfg, at.at(p - n * 1.5), at.at(p + n * 5.0));

    // scarf: a knitted roll, and an end that hangs over the chest
    let knit = cfg.pick(0.13, 0.17);
    let c = at.p(3.1, 3.2, 26.6);
    let tilt = v(-0.1, -0.16, 1.0).unit();
    let m = basis(tilt, v(0.0, 1.0, 0.0));
    let ribs = move |q: V3| {
        let k = m.inv(q - c);
        let turn = k[1].atan2(k[0]);
        knit * (30.0 * turn + 3.0 * k[2]).sin()
    };
    o.push(add(Displace(Ring(c, tilt, 4.6, 1.4), ribs, knit), 0.05));
    let line: Vec<V3> = [58.0, 40.0, 20.0, 0.0, -18.0].iter().map(|up| on(MID, 38.0 + 0.1 * up, *up)).map(|(p, n)| at.at(p + n * 0.4)).collect();
    let across = v(38f64.to_radians().cos(), 38f64.to_radians().sin(), 0.0);
    let end = Strap::new(&line, &[across; 5], &[1.6; 2], &[cfg.pick(0.6, 0.7); 2], 0.0);
    o.push(add(Displace(end, move |q: V3| knit * (4.4 * q[2]).sin(), knit), 0.05));
    let (low, n) = (line[4], on(MID, 36.0, -18.0).1);
    for x in [-1.1, 0.0, 1.1] {
        let a = low + across * x + n * 0.1;
        o.push(add(crate::sdf::Cone(a + UP * 0.4, a - UP * 1.6 - n * 0.6, cfg.r_haft(0.42), cfg.r_haft(0.42)), 0.05));
    }

    arms(o, at, cfg);
}

/// Tip and direction of the carrot at the adventurer's nose.
fn carrot_line(at: &Local) -> (V3, V3) {
    let h = ADVENTURER.head(at);
    (h.p(0.0, -2.1, -0.4), h.dir(0.0, -1.0, 0.0))
}

fn bark(p: crate::sdf::Tube, seed: u64) -> impl crate::sdf::Prim {
    let n = Noise3::new(0.7, seed);
    Displace(p, move |q: V3| 0.12 * n.at(v(q[0], q[1], 0.6 * q[2])), 0.12)
}

/// Lines of the twig fingers of the right hand round the carrot.
fn fingers(at: &Local) -> Vec<Vec<V3>> {
    let (root, d) = carrot_line(at);
    let (side, w) = (UP.cross(d).unit(), at.at(WRIST)); // `side` points to the golem
    let c = root + d * HOLD;
    let q = |along: f64, s: f64, up: f64| c + d * along + side * s + UP * up;
    let mut p: Vec<Vec<V3>> = [-0.75, 0.75].iter().map(|&k| vec![w, q(k, 0.5, 1.25), q(k, -0.85, 0.75), q(k, -1.05, -0.3), q(k, -0.4, -1.0)]).collect();
    p.push(vec![w, q(0.0, 1.5, 0.6), q(0.0, 1.05, -0.4), q(0.0, 0.5, -1.0)]);
    p
}

/// The right arm presses the carrot home, the left one holds up its thumb.
fn arms(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let twig = cfg.r_haft(0.5);
    let right = [v(-1.5, 1.0, 21.8), v(-3.6, -4.6, 22.2), v(-2.6, -9.4, 23.4), WRIST].map(|q| at.at(q));
    o.push(add(bark(vine(&right, &[1.6, 1.35, 1.25, 0.95]), SEED + 20), 0.15));
    for f in fingers(at) {
        o.push(add(vine(&f, &[0.75, twig, twig]), 0.1));
    }
    let left = [v(10.4, 3.0, 22.0), v(15.4, -0.8, 21.4), v(17.6, -6.0, 21.6), THUMB[0]].map(|q| at.at(q));
    o.push(add(bark(vine(&left, &[1.6, 1.4, 1.25, 1.0]), SEED + 21), 0.15));
    // side twigs
    for (a, b, c) in [(left[2], v(2.2, 1.0, 1.2), v(2.9, 0.6, 3.4)), (right[2], v(1.4, -0.8, 1.2), v(1.6, -1.6, 2.8))] {
        o.push(add(vine(&[a, a + b, a + c], &[0.75, twig, twig]), 0.15));
    }
    // fist with the thumb up
    let h = Local::new(at.at(THUMB[0]), M3::ID, 1.0);
    o.push(add(hide(h.ell([0.0; 3], [1.25, 1.25, 1.5]), 0.7, 0.12, SEED + 22), 0.2));
    let rows: &[f64] = cfg.choose(&[-1.15, 0.0, 1.15], &[-0.9, 0.7]);
    for &z in rows {
        let p = [[1.0, 0.7, z], [1.45, -0.5, z], [0.5, -1.55, z], [-0.9, -1.35, z], [-1.35, -0.2, z - 0.1]];
        o.push(add(h.vine(&p, &[twig]), 0.06));
    }
    let (a, b) = (at.at(THUMB[0]), at.at(THUMB[1]));
    let knee = a.lerp(b, 0.55) + v(0.35, 0.0, 0.0);
    o.push(add(vine(&[a, knee, b - UP * twig], &[0.95, 0.7, twig]), 0.15));
    o.push(add(crate::sdf::Sphere(knee, 0.85), 0.15));
    // icicles under the raised arm
    for (q, l) in [(left[1], 3.0), (left[1].lerp(left[2], 0.5), 4.4), (left[2], 2.6)] {
        o.push(add(crate::sdf::Cone(q - UP * 0.6, q - UP * (0.9 + l), 0.8, cfg.pick(0.3, 0.5)), 0.2));
    }
}

/// Face of coal, one eye shut, the robin where the carrot was, and the hat.
fn head(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let l = golem_head(at);
    o.push(add(hide(l.sphere([0.0; 3], HEAD_R), 1.5, 0.18, SEED + 30), 0.3));
    o.push(sub(l.ell([0.0, -5.9, -0.1], [2.15, 1.9, 2.15]), 0.25));

    let mut rng = Rng::new(SEED + 31);
    let mut coal = |o: &mut Vec<Op>, q: [f64; 3], r: f64| o.push(add(boulder(l.at(V3(q)), V3::splat(r), &mut rng, 14), 0.02));
    coal(o, on_head(33.0, 20.0, 0.1), 1.25);
    for (side, up) in [(-46.0, -12.0), (-33.0, -25.0), (-17.0, -33.0), (0.0, -36.0), (17.0, -33.0), (33.0, -25.0), (46.0, -12.0)] {
        coal(o, on_head(side, up, 0.05), 0.68);
    }
    // the shut eye: snow squeezed round a crease; brows of twigs
    o.push(add(l.ell(on_head(-33.0, 17.0, -0.5), [1.7, 1.2, 1.2]), 0.4));
    let crease = [on_head(-48.0, 14.0, 0.45), on_head(-40.0, 19.0, 0.6), on_head(-30.0, 19.0, 0.65), on_head(-21.0, 14.0, 0.45)];
    o.push(sub(l.vine(&crease, &[cfg.pick(0.24, 0.34)]), 0.05));
    let brow = cfg.r_haft(0.46);
    o.push(add(l.vine(&[on_head(-49.0, 27.0, 0.3), on_head(-34.0, 29.0, 0.5), on_head(-19.0, 24.0, 0.3)], &[brow]), 0.05));
    o.push(add(l.vine(&[on_head(19.0, 33.0, 0.2), on_head(33.0, 40.0, 0.3), on_head(49.0, 34.0, 0.2)], &[brow]), 0.05));

    robin(o, &l, cfg);

    // hat, a little to one side, with the arrow through it
    let h = Local::new(l.p(0.0, 0.3, 0.0), l.r * rot(5.0, 6.0, 0.0), 1.0);
    let [z, top] = HAT;
    o.push(add(h.disc([0.0, 0.0, z - 0.5], [0.0, 0.0, z + 0.5], 5.8, 5.8, 0.3), 0.1));
    o.push(add(h.disc([0.0, 0.0, z], [0.0, 0.0, top], 3.8, 4.2, 0.35), 0.2));
    o.push(sub(h.ell([-0.6, -0.8, top + 0.5], [2.7, 2.4, 1.0]), 0.25));
    o.push(add(Ring(h.p(0.0, 0.0, z + 1.0), h.dir(0.0, 0.0, 1.0), 3.75, 0.5), 0.06));
    // patch with stitches
    o.push(add(h.cuboid_r([1.4, -3.6, 7.8], [1.25, 0.55, 1.2], 0.15, rot(0.0, 0.0, 20.0)), 0.04));
    arrow(o, cfg, h.p(-8.0, 0.6, 7.0), h.p(8.6, -0.4, 8.6));
    let p = Local::new(h.p(-8.0, 0.6, 7.0), basis(h.p(-8.0, 0.6, 7.0) - h.p(8.6, -0.4, 8.6), UP), 1.0);
    o.push(add(p.cone([0.0, 0.0, -0.4], [0.0, 0.0, 1.5], 0.95, cfg.pick(0.3, 0.5)), 0.04));
    // snow on the brim
    for (a, r) in [(20.0f64, 1.5), (75.0, 1.8), (120.0, 1.5), (165.0, 1.7), (205.0, 1.3)] {
        let (s, k) = a.to_radians().sin_cos();
        o.push(add(h.ell([4.5 * k, 4.5 * s, z + 0.5], [r, r, 0.75]), 0.3));
    }
}

/// The robin in the hole: head, breast and beak look out.
fn robin(o: &mut Vec<Op>, l: &Local, cfg: &Cfg) {
    o.push(add(l.ell([0.0, -4.6, -0.6], [1.35, 1.9, 1.25]), 0.12));
    o.push(add(l.sphere([0.0, -6.2, 0.35], 1.2), 0.15));
    o.push(add(l.cone([0.0, -7.1, 0.3], [0.0, -8.5, 0.15], 0.5, cfg.pick(0.25, 0.5)), 0.05));
    // edge of the red breast
    o.push(sub(l.vine(&[[-0.95, -6.85, 0.95], [-1.15, -6.6, 0.0], [-1.1, -6.1, -0.9]], &[cfg.pick(0.1, 0.16)]), 0.04));
    o.push(sub(l.vine(&[[0.95, -6.85, 0.95], [1.15, -6.6, 0.0], [1.1, -6.1, -0.9]], &[cfg.pick(0.1, 0.16)]), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([0.66 * s, -7.0, 0.8], cfg.pick(0.24, 0.32)), 0.03));
    }
}

/// Two balls of snow with buttons of coal, a head and the toes of two boots.
fn packed(o: &mut Vec<Op>, at: &Local, m: &Man, seed: u64) {
    let b = m.body(at);
    let s = m.s;
    o.push(add(hide(b.ell([0.0, 0.0, 5.2], [6.0, 5.9, 5.6]), 1.4, 0.2 * s, seed), 0.3));
    o.push(add(hide(b.ell([0.0, 0.0, 13.0], [4.6, 4.4, 4.6]), 1.2, 0.17 * s, seed + 1), 0.4));
    o.push(add(hide(Ring(b.p(0.0, 0.0, 17.1), UP, 1.9 * s, 0.95 * s), 0.8, 0.12 * s, seed + 2), 0.3));
    for x in [-1.0, 1.0] {
        o.extend(shoe(b.p(2.1 * x, -4.9, 1.35), b.dir(0.25 * x, -1.0, 0.0), s));
    }
    let mut rng = Rng::new(seed + 3);
    for up in [22.0, -4.0, -30.0] {
        let (p, _) = on((v(0.0, 0.0, 13.0), v(4.6, 4.4, 4.6)), 0.0, up);
        o.push(add(boulder(b.at(p), V3::splat(0.62 * s.max(0.85)), &mut rng, 14), 0.02));
    }
}

/// Mitten pulled over the end of an arm at p, which points along d; its thumb toward `thumb`.
fn mitten(o: &mut Vec<Op>, p: V3, d: V3, thumb: V3, s: f64) {
    let l = Local::new(p, basis(d, thumb), s);
    o.push(add(l.disc([0.0, 0.0, -0.5], [0.0, 0.0, 0.5], 1.0, 1.05, 0.25), 0.05));
    o.push(add(l.ell([0.0, 0.0, 1.7], [0.7, 1.05, 1.5]), 0.12));
    o.push(add(l.cone([0.0, 0.6, 1.0], [0.0, 1.55, 2.0], 0.55, 0.5), 0.12));
}

fn adventurer(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    packed(o, at, &ADVENTURER, SEED + 40);
    let (b, h) = (ADVENTURER.body(at), ADVENTURER.head(at));
    o.extend(folk::face(cfg, &h, Mouth::Grit, (0.0, 0.1), (0.3, 0.45), 0.0));
    // wide eyes that squint at the carrot
    for s in [-1.0, 1.0] {
        o.extend(eye(cfg, &h, [0.86 * s, -1.75, 0.38], 0.6, [-0.55 * s, -1.0, -0.25], [0.36, 0.42]));
    }
    // curls under the bucket
    for (x, y) in [(-1.9, 0.3), (-1.6, 1.3), (-0.6, 1.9), (0.6, 1.9), (1.6, 1.3), (1.9, 0.3)] {
        o.push(add(h.ell([x, y, 0.2], [0.6, 0.6, 1.1]), 0.1));
    }

    // bucket, bottom up
    let k = Local::new(h.p(0.0, 0.25, 1.15), h.r * rot(-5.0, 7.0, 0.0), h.s);
    o.push(add(k.disc([0.0, 0.0, 0.0], [0.0, 0.0, 3.7], 2.35, 1.75, 0.12), 0.05));
    for (z, r) in [(0.15, 2.35), (2.6, 1.93)] {
        o.push(add(Ring(k.p(0.0, 0.0, z), k.dir(0.0, 0.0, 1.0), r * k.s, cfg.pick(0.32, 0.5)), 0.05));
    }
    o.push(sub(k.disc([0.0, 0.0, 3.45], [0.0, 0.0, 4.2], 1.4, 1.4, 0.1), 0.05));
    for i in 0..cfg.choose(12, 8) {
        let (s, c) = (f64::from(i) * 360.0 / f64::from(cfg.choose(12, 8)) + 10.0).to_radians().sin_cos();
        let g = cfg.pick(0.1, 0.14);
        o.push(sub(k.cone([2.3 * c, 2.3 * s, 0.5], [1.8 * c, 1.8 * s, 3.5], g, g), 0.03));
    }

    // carrot
    let (root, d) = carrot_line(at);
    let c = Local::new(root, basis(d, UP), 1.0);
    o.push(add(c.vine(&[[0.0, 0.0, -0.5], [0.0, 0.0, 2.4], [0.05, 0.05, 4.8], [0.1, -0.1, CARROT]], &[0.85, 0.95, 0.75, cfg.pick(0.32, 0.5)]), 0.03));
    for (z, a) in [(0.9, 20.0f64), (1.9, 140.0), (2.7, 60.0), (5.9, 100.0)] {
        let (s, k) = a.to_radians().sin_cos();
        let r = 0.95 - 0.07 * z;
        o.push(sub(c.cone([r * k - 0.45 * s, r * s + 0.45 * k, z], [r * k + 0.45 * s, r * s - 0.45 * k, z], 0.13, 0.13), 0.03));
    }

    // right arm: the sword, its blade in the snow and a mitten on the pommel
    let (a, e) = (v(-3.0, 0.0, 13.8), v(-5.0, -0.2, 18.0));
    let sword = Local::new(b.at(a), basis(b.r * (e - a), b.dir(0.0, -1.0, 0.0)), 1.0);
    let long = (e - a).len();
    // x across the blade, y through it
    o.push(add(sword.cuboid([0.0, 0.0, 0.5 * long], [0.95, cfg.pick(0.4, 0.5), 0.5 * long], 0.15), 0.05));
    o.push(add(sword.cone([-1.9, 0.0, long], [1.9, 0.0, long], 0.5, 0.5), 0.08));
    o.push(add(sword.cone([0.0, 0.0, long], [0.0, 0.0, long + 2.4], 0.52, 0.52), 0.05));
    mitten(o, sword.p(0.0, 0.0, long + 1.7), sword.dir(0.0, 0.0, 1.0), sword.dir(1.0, 0.0, 0.0), 0.95);

    // left arm: a twig, its mitten hangs on it
    let twig = cfg.r_haft(0.5);
    o.push(add(b.vine(&[[3.4, 0.0, 14.0], [6.0, -0.4, 15.2], [7.4, -0.6, 17.4]], &[0.75, twig, twig]), 0.12));
    o.push(add(b.vine(&[[5.6, -0.4, 15.0], [7.4, -1.0, 15.6], [8.8, -1.4, 15.8]], &[twig]), 0.1));
    mitten(o, b.p(7.2, -0.6, 17.0), b.dir(0.3, -0.05, 1.0), b.dir(-1.0, 0.0, 0.2), 0.9);
}

/// The finished work. It has given up.
fn halfling(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    packed(o, at, &HALFLING, SEED + 50);
    let (b, h) = (HALFLING.body(at), HALFLING.head(at));
    let h = Local::new(h.c, h.r, 1.15 * h.s);
    o.extend(folk::face(cfg, &h, Mouth::Shut, (0.0, 0.2), (0.3, 0.5), 0.0));
    for s in [-1.0, 1.0] {
        o.extend(eye(cfg, &h, [0.84 * s, -1.75, 0.35], 0.58, [0.1, -1.0, 0.75], [0.4, 0.4]));
        // whiskers
        for (y, z) in [(-0.9, -1.1), (-0.3, -0.6)] {
            o.push(add(h.ell([1.65 * s, y, z], [0.5, 0.6, 0.75]), 0.1));
        }
    }
    for (x, y) in [(-1.8, 0.8), (-0.8, 1.8), (0.8, 1.8), (1.8, 0.8)] {
        o.push(add(h.ell([x, y, 0.3], [0.75, 0.75, 1.1]), 0.1));
    }
    // pine cone
    let c = h.p(0.0, -3.0, -0.45);
    let m = basis(h.dir(0.0, -1.0, 0.05), UP);
    let deep = cfg.pick(0.14, 0.18);
    let scales = move |q: V3| {
        let k = m.inv(q - c);
        let turn = k[1].atan2(k[0]);
        deep * (3.0 * turn + 4.2 * k[2]).sin() * (3.0 * turn - 4.2 * k[2]).sin()
    };
    o.push(add(Displace(crate::sdf::Ellipsoid(c, v(0.95, 0.95, 1.45), m), scales, deep), 0.04));
    // cooking pot with its two ears
    let k = Local::new(h.p(0.0, 0.2, 1.1), h.r * rot(-4.0, -9.0, 0.0), h.s);
    o.push(add(k.disc([0.0, 0.0, 0.0], [0.0, 0.0, 1.2], 2.3, 2.3, 0.15), 0.05));
    o.push(add(k.ell([0.0, 0.0, 1.1], [2.3, 2.3, 1.7]), 0.05));
    o.push(add(Ring(k.p(0.0, 0.0, 0.2), k.dir(0.0, 0.0, 1.0), 2.35 * k.s, cfg.pick(0.32, 0.5)), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(k.vine(&[[2.1 * s, -0.8, 1.0], [3.3 * s, -0.6, 1.1], [3.3 * s, 0.6, 1.1], [2.1 * s, 0.8, 1.0]], &[cfg.r_haft(0.45) / k.s]), 0.05));
    }
    // arms of twigs, which hang
    let twig = cfg.r_haft(0.45) / b.s;
    for s in [-1.0, 1.0] {
        o.push(add(b.vine(&[[3.4 * s, -0.4, 14.2], [5.8 * s, -1.4, 13.2], [6.9 * s, -2.4, 10.8]], &[1.2 * twig, twig, twig]), 0.1));
        o.push(add(b.vine(&[[6.3 * s, -1.8, 12.2], [7.8 * s, -2.6, 11.7]], &[twig]), 0.08));
        o.push(add(b.vine(&[[6.3 * s, -1.8, 12.2], [5.9 * s, -3.2, 10.7]], &[twig]), 0.08));
    }
}

/// What the next man will need: coal and a carrot.
fn supplies(o: &mut Vec<Op>, at: &Local, cfg: &Cfg) {
    let mut rng = Rng::new(SEED + 60);
    for (x, y, z, r) in [(1.6, -9.0, 1.0, 1.3), (4.0, -8.6, 1.0, 1.4), (2.9, -10.6, 0.9, 1.2), (5.2, -10.4, 0.8, 1.0), (2.9, -9.3, 2.3, 1.2), (0.4, -10.8, 0.7, 0.8)] {
        o.push(add(boulder(at.p(x, y, z), v(r, r, 0.95 * r), &mut rng, 16), 0.05));
    }
    o.push(add(at.vine(&[[4.4, -13.4, 1.1], [2.2, -13.9, 1.1], [-0.6, -13.7, 0.9]], &[0.9, 0.8, cfg.pick(0.35, 0.5)]), 0.06));
    for (y, z) in [(-12.4, 1.9), (-13.3, 2.4), (-14.1, 1.6)] {
        o.push(add(at.vine(&[[4.1, -13.4, 1.1], [5.1, 0.5 * (y - 13.4), 0.5 * (z + 1.3)], [6.1, y, z]], &[cfg.r_haft(0.45)]), 0.08));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let at = frame();
    let mut o = vec![floor(DIAM, snow())];
    golem(&mut o, &at, cfg);
    head(&mut o, &at, cfg);
    supplies(&mut o, &at, cfg);
    adventurer(&mut o, &at, cfg);
    halfling(&mut o, &at, cfg);
    o
}

/// Highest point of the hat's rim over the top of the base.
const TOP: f64 = 42.5;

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
        let view = v(0.0, -0.94, 0.34).unit();
        let at = frame();
        let g = golem_head(&at);
        let (a, h) = (ADVENTURER.head(&at), HALFLING.head(&at));
        let mut points = vec![
            ("open eye", g.at(V3(on_head(33.0, 20.0, 1.5)))),
            ("shut eye", g.at(V3(on_head(-33.0, 17.0, 1.2)))),
            ("beak", g.p(0.0, -9.1, 0.15)),
            ("thumb", at.at(THUMB[1]) + v(0.0, -0.8, -0.6)),
            ("shield", at.p(4.3, -5.6, 8.6)),
        ];
        for s in [-1.0, 1.0] {
            points.push(("adventurer's eye", a.p(0.86 * s, -2.5, 0.4)));
            points.push(("halfling's eye", h.p(0.97 * s, -2.85, 0.6)));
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
    fn the_fingers_hold_the_carrot() {
        let at = frame();
        let (root, d) = carrot_line(&at);
        for f in fingers(&at) {
            let near = f[1..].iter().map(|&q| (q - root).perp(d).len()).fold(f64::INFINITY, f64::min);
            assert!((0.8..1.35).contains(&near), "{near:.2}");
        }
    }

    #[test]
    fn golem_and_men_keep_apart() {
        // only the hand touches the adventurer
        let at = frame();
        for cfg in both() {
            let (mut g, mut a, mut h, mut s) = (vec![], vec![], vec![], vec![]);
            golem(&mut g, &at, &cfg);
            head(&mut g, &at, &cfg);
            adventurer(&mut a, &at, &cfg);
            halfling(&mut h, &at, &cfg);
            supplies(&mut s, &at, &cfg);
            let [g, a, h, s] = [g, a, h, s].map(Shape::new);
            let hand = at.at(WRIST);
            let mut least = [f64::INFINITY; 5];
            for x in linspace(-23.0, 23.0, 62) {
                for y in linspace(-23.0, 5.0, 38) {
                    for z in linspace(1.5, 32.0, 42) {
                        let p = at.p(x, y, z);
                        let [g, a, h, s] = [&g, &a, &h, &s].map(|o| o.at(p).max(0.0));
                        let free = (p - hand).len() > 6.0;
                        for (l, d) in least.iter_mut().zip([if free { g + a } else { 9.0 }, g + h, a + h, s + a, s + h]) {
                            *l = l.min(d);
                        }
                    }
                }
            }
            assert!(least.iter().all(|&d| d > 0.6), "fdm {}: {least:.2?}", cfg.fdm);
        }
    }

    #[test]
    fn the_hat_is_the_top_and_all_stays_on_the_base() {
        let o = Shape::new(parts(&Cfg::default()));
        let at = frame();
        let mut top: f64 = 0.0;
        for x in linspace(-6.0, 8.0, 57) {
            for y in linspace(-7.0, 8.0, 61) {
                for z in linspace(39.0, 46.0, 141) {
                    if z > top && o.at(at.p(x, y, z)) < 0.0 {
                        top = z;
                    }
                }
            }
        }
        assert!((top - TOP).abs() < 0.1, "{top:.2}");
        for cfg in both() {
            let o = Shape::new(parts(&cfg));
            for a in linspace(0.0, 360.0, 241) {
                let (s, k) = a.to_radians().sin_cos();
                for z in linspace(1.3, 46.0, 150) {
                    assert!(o.at(at.p(24.6 * k, 24.6 * s, z)) > 0.0, "fdm {}: over the rim at {a}, {z:.1}", cfg.fdm);
                }
            }
        }
    }
}

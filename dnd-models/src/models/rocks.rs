//! `rocks` (1x1): a gnome prospector has driven his pick into the wrong boulder. It is alive and has woken up: cheek on its
//! fist, it looks up at the pick in its forehead. The gnome pulls at the haft with one boot against the stone and has not
//! noticed that he stands in an open hand. A marmot on top covers its eyes. Behind it the flag of his claim, in front his
//! lantern and his sack, in which two samples are awake as well.
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::common::mushroom;
use crate::kits::place::{Local, facing, frame, two_bone};
use crate::kits::prims::{Blade, Inter, Plane};
use crate::kits::sculpt::vine;
use crate::kits::village::{bx, relief_slab, solid, union};
use crate::kits::village_base::{PH, S, plate};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Manifold, Result};

const UP: V3 = v(0.0, 0.0, 1.0);
/// Where the gnome stands, and the way he looks: degrees from -Y toward +X.
const GNOME: V3 = v(7.2, -1.8, 0.0);
const GNOME_TURN: f64 = -70.0;
/// The hand he stands in: middle and half size.
const PALM: V3 = v(6.7, -1.7, 2.7);
const PALM_E: V3 = v(3.0, 2.7, 1.2);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let b = boulder();
    let mut parts = vec![plate(S, S), ground()];
    for ops in [living_rock(cfg, &b), loose_rocks(cfg), gnome(cfg, &b), marmot(cfg, &b), flag(cfg, &b), sack(cfg), lantern(cfg)] {
        let part = solid(Field::from_ops(&ops, cfg.vox(0.1), 0.6));
        parts.push(&part ^ &bx(-11.6, 11.6, -11.6, 11.6, PH - 0.4, 40.0));
    }
    Ok(Built { pieces: vec![("prop", union(&parts))], info: Vec::new() })
}

// ---------------------------------------------------------------- stone

/// Ellipsoid with flat faces struck off: (unit normal in its own frame, distance of the face from the middle).
#[derive(Clone)]
struct Chipped {
    body: Ellipsoid,
    faces: Vec<(V3, f64)>,
    ease: f64,
}

impl Chipped {
    /// Each face is given by its direction and by how much of the ellipsoid is left there (1 = nothing struck off).
    fn new(body: Ellipsoid, faces: impl IntoIterator<Item = (V3, f64)>, ease: f64) -> Chipped {
        let far = |n: V3| n.zip(body.1, |a, r| a * r).len();
        Chipped { faces: faces.into_iter().map(|(n, k)| (n.unit(), k * far(n.unit()))).collect(), body, ease }
    }
}

impl Prim for Chipped {
    fn bbox(&self) -> (V3, V3) {
        self.body.bbox()
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.body.2.inv(p - self.body.0);
        self.faces.iter().fold(self.body.at(p), |d, (n, k)| smax(d, q.dot(*n) - k, self.ease))
    }
}

/// Rock with twelve faces at random and a rough skin.
fn rock(c: V3, radii: V3, m: M3, seed: u64) -> impl Prim + 'static {
    let mut rng = Rng::new(seed);
    let faces: Vec<_> = (0..12).map(|_| (rng.normal3(0.0, 1.0), rng.uniform(0.78, 0.92))).collect();
    let n = Noise3::new(0.8, seed);
    Displace(Chipped::new(Ellipsoid(c, radii, m), faces, 0.15), move |p: V3| 0.1 * n.at(p), 0.15)
}

/// Long rock from a to b: one bone of a stone limb.
fn bone(a: V3, b: V3, r: f64, seed: u64) -> impl Prim + 'static {
    rock((a + b) * 0.5, v(r, r, 0.5 * (b - a).len() + 0.7 * r), frame(b - a, UP), seed)
}

/// The large boulder without its face. Its faces are set by hand, because everything else is placed on them.
fn boulder() -> Chipped {
    let faces = [
        (v(0.05, -1.0, 0.12), 0.89), // the face
        (v(0.0, -0.7, 0.75), 0.92),  // forehead
        (v(-0.75, -0.6, 0.2), 0.9),
        (v(0.8, -0.5, 0.1), 0.92),
        (v(1.0, 0.25, 0.15), 0.9),
        (v(0.65, 0.1, 0.8), 0.9), // where the pick has struck
        (v(-0.7, 0.0, 0.75), 0.9),
        (v(0.1, 0.1, 1.0), 0.92),
        (v(-1.0, 0.3, 0.0), 0.92),
        (v(0.0, 1.0, 0.2), 0.9),
        (v(0.4, 0.7, 0.7), 0.9),
        (v(-0.5, 0.7, 0.6), 0.9),
    ];
    Chipped::new(Ellipsoid(v(-2.8, 3.0, 6.2), v(7.4, 6.2, 7.6), M3::ID), faces, 0.3)
}

/// First point of the stone on the way from `from` along `dir`.
fn land(b: &Chipped, from: V3, dir: V3) -> V3 {
    let d = dir.unit();
    let t = (0..1500).map(|i| 0.01 * f64::from(i)).find(|&t| b.at(from + d * t) <= 0.0);
    from + d * t.expect("the ray misses the boulder")
}

/// The pick: the point where it enters the stone, the way its spike points, the way its haft runs.
fn strike(b: &Chipped) -> [V3; 3] {
    let spike = v(-0.6, 0.25, -0.75).unit();
    let haft = v(0.78, -0.1, -0.62).perp(spike).unit();
    [land(b, v(2.2, -0.8, 10.6) - spike * 6.0, spike), spike, haft]
}

/// The boulder with its face, the fist under its cheek and the open hand.
fn living_rock(cfg: &Cfg, b: &Chipped) -> Vec<Op> {
    let (coarse, fine) = (Noise3::new(2.2, 11), Noise3::new(0.7, 12));
    let mut o = vec![add(Displace(b.clone(), move |p: V3| 0.14 * coarse.at(p) + 0.08 * fine.at(p), 0.25), 0.0)];

    // moss on the crown, with a ragged edge above the brows
    let (skin, edge, tuft) = (b.clone(), Noise3::new(1.9, 13), Noise3::new(0.55, 14));
    let (lo, hi) = b.bbox();
    let moss = move |p: V3| smax(skin.at(p) - 0.35 - 0.15 * tuft.at(p), 11.5 - p[2] + 1.3 * edge.at(p), 0.2);
    o.push(add(Func(moss, lo.with_z(9.0), hi + V3::splat(0.6)), 0.0));

    // cracks that run out from the pick
    let [hit, _, haft] = strike(b);
    if !cfg.fdm {
        let inward = (b.body.0 - hit).unit();
        let (along, side) = (haft.perp(inward).unit(), inward.cross(haft).unit());
        for (x, y) in [(1.0, 0.35), (0.35, 1.0), (-0.8, 0.75), (-0.2, -1.0)] {
            let at = |r: f64, bend: f64| {
                let off = along * (r * x - bend * y) + side * (r * y + bend * x);
                land(b, hit + off - inward * 4.0, inward)
            };
            o.push(sub(vine(&[at(0.3, 0.0), at(1.1, 0.25), at(1.9, -0.2), at(2.7, 0.1)], &[0.3, 0.24, 0.2, 0.12]), 0.03));
        }
    }

    // the face looks a little toward the gnome
    let f = Local::new(v(-2.2, -2.4, 7.4), rot(0.0, 0.0, 12.0), 1.0);
    let on = |x: f64, z: f64| land(b, f.p(x, -5.0, z), f.dir(0.0, 1.0, 0.0));
    let part = |x: f64, z: f64| Local::new(on(x, z), f.r, 1.0);
    // lower lip and the cheek that the fist pushes up
    o.push(add(rock(on(0.1, -3.7), v(2.3, 1.0, 0.75), f.r, 21), 0.25));
    o.push(add(part(-3.1, -1.1).ell([0.0, 0.2, 0.0], [1.4, 1.0, 1.1]), 0.6));
    // the mouth, a crack with its corners down
    let mouth = [on(-2.5, -3.0), on(-1.1, -2.6), on(0.6, -2.5), on(2.4, -3.3)];
    o.push(sub(vine(&mouth, &[0.28, 0.45, 0.45, 0.28]), 0.08));
    // (side, height of the eye, height of the lid's edge above its middle): the one below the pick is open wider
    for (s, z, lid) in [(-1.0, 0.75, 0.12), (1.0, 0.95, 0.5)] {
        let e = part(2.15 * s, z);
        o.push(sub(e.ell([0.0, -0.1, 0.0], [1.5, 0.95, 1.25]), 0.15));
        let ball = [0.0, 0.35, 0.0];
        o.push(add(e.sphere(ball, 1.1), 0.05));
        // the pupil, up against the lid and toward the pick
        let look = v(0.3, -0.95, lid - 0.35).unit() * 1.1;
        o.push(sub(e.sphere([look[0], 0.35 + look[1], look[2]], cfg.pick(0.42, 0.5)), 0.03));
        let rim = Plane(e.p(0.0, 0.0, lid), e.dir(-0.12 * s, 0.0, -1.0));
        o.push(add(Inter(e.sphere(ball, 1.38), rim, 0.06), 0.0));
        // bag under the eye
        let bag = [[-1.15, -0.05, -0.75], [-0.4, -0.35, -1.2], [0.5, -0.35, -1.2], [1.2, -0.05, -0.75]];
        o.push(add(e.vine(&bag, &[0.3, 0.42, 0.42, 0.3]), 0.12));
        // brow: a slab of rock, raised below the pick
        let tilt = if s > 0.0 { -16.0 } else { 5.0 };
        o.push(add(rock(e.p(0.05 * s, -0.25, 1.45 + 0.35 * s.max(0.0)), v(2.0, 1.25, 0.75), f.r * rot(0.0, tilt, 0.0), 24), 0.1));
    }
    o.push(add(rock(on(0.0, -0.75) + f.dir(0.0, -1.0, 0.0) * 0.45, v(1.15, 1.35, 1.35), f.r, 26), 0.2));

    // the arm it leans on: elbow on the ground, fist under the cheek
    let cheek = land(b, v(-9.5, -7.5, 5.6), v(0.55, 0.85, 0.05));
    let fist = cheek + v(-0.55, -0.85, 0.0) * 1.0;
    let elbow = v(-9.2, -7.0, 2.6);
    o.push(add(bone(v(-8.4, 1.0, 5.0), elbow, 1.6, 31), 0.1));
    o.push(add(bone(elbow, fist - UP * 1.0, 1.4, 32), 0.1));
    o.push(add(rock(fist, v(1.8, 1.5, 1.6), rot(0.0, 0.0, -25.0), 33), 0.1));
    let k = Local::new(fist, rot(0.0, 0.0, -25.0), 1.0);
    for (i, x) in [-1.15, 0.0, 1.15].into_iter().enumerate() {
        o.push(add(bone(k.p(x, -1.05, 0.95), k.p(x, -1.45, -0.6), 0.72, 34 + i as u64), 0.04));
    }

    // the open hand: arm, palm, three fingers that begin to close, the thumb behind
    o.push(add(bone(v(1.8, 2.4, 4.4), v(5.0, -0.6, 2.7), 1.8, 41), 0.15));
    let n = Noise3::new(0.9, 42);
    o.push(add(Displace(Cuboid(PALM, PALM_E, 0.7, rot(0.0, 0.0, -4.0)), move |p: V3| 0.12 * n.at(p), 0.15), 0.2));
    for (i, (y, top)) in [(-3.6, 5.3), (-1.7, 5.6), (0.2, 5.4)].into_iter().enumerate() {
        let (a, m) = (v(9.4, y, 2.5), v(10.5, y, 3.3));
        o.push(add(bone(a, m, 0.95, 43 + 2 * i as u64), 0.06));
        o.push(add(bone(m, v(10.65, y, top), 0.85, 44 + 2 * i as u64), 0.04));
    }
    o.push(add(bone(v(6.0, 0.4, 2.9), v(6.6, 2.2, 3.9), 0.95, 51), 0.06));
    o.push(add(bone(v(6.6, 2.2, 3.9), v(6.9, 2.4, 5.7), 0.85, 52), 0.04));
    o
}

/// Uneven ground on the plate.
fn ground() -> Manifold {
    let n = Noise2::new(2.4, 16);
    let xs: Vec<f64> = linspace(-11.1, 11.1, 60).collect();
    relief_slab(&xs, &xs, PH - 0.5, |x, y| PH + 0.1 + (0.2 * n.at(x, y)).clamp(-0.2, 0.2))
}

/// Rocks that are only rocks, chips from the pick, grass and mushrooms.
fn loose_rocks(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        add(rock(v(7.0, 7.6, 2.6), v(3.6, 2.9, 3.4), rot(0.0, 12.0, 25.0), 61), 0.0),
        add(rock(v(3.4, 9.3, 1.9), v(1.9, 1.6, 1.6), rot(0.0, 0.0, -20.0), 62), 0.05),
        add(rock(v(-4.2, -8.9, 1.7), v(2.0, 1.5, 1.4), rot(0.0, -8.0, 15.0), 63), 0.0),
    ];
    let chips = [(-1.6, -7.2, 0.7), (-0.9, -9.8, 0.6), (5.6, -6.6, 0.75), (5.5, -9.6, 0.65), (-6.9, -10.3, 0.75), (10.2, -5.9, 0.65)];
    for (i, (x, y, r)) in chips.into_iter().enumerate() {
        o.push(add(rock(v(x, y, PH + 0.3), v(1.25 * r, r, 0.95 * r), rot(0.0, 0.0, 47.0 * i as f64), 70 + i as u64), 0.0));
    }
    let mut rng = Rng::new(17);
    for (x, y) in [(-10.3, 4.6), (-7.8, 9.8), (10.2, 3.9), (-2.5, -10.3), (10.4, 10.4)] {
        for i in 0..cfg.choose(6, 4) {
            let (s, c) = (f64::from(i) * 65.0 + rng.uniform(-15.0, 15.0)).to_radians().sin_cos();
            let foot = v(x + 0.35 * c, y + 0.35 * s, PH - 0.1);
            let top = foot + v(0.75 * c, 0.75 * s, rng.uniform(1.5, 2.4));
            o.push(add(Cone(foot, top, cfg.pick(0.42, 0.55), cfg.r_feature(0.3)), 0.05));
        }
    }
    for (x, y, s) in [(-9.9, 7.3, 1.3), (-8.9, 8.4, 0.95)] {
        o.extend(mushroom(cfg, v(x, y, PH - 0.1), v(-0.15, 0.05, 1.0), s));
    }
    o
}

// ---------------------------------------------------------------- the prospector

/// Three fingers (two on FDM) round a haft at `c`, with the back of the hand on the side of `wrist`.
fn grip(cfg: &Cfg, c: V3, along: V3, wrist: V3) -> Vec<Op> {
    let back = (wrist - c).perp(along).unit();
    let mut o = vec![add(Ellipsoid(c + back * 0.3, v(0.55, 0.62, 0.8), frame(along, back)), 0.08)];
    let (n, step, r) = cfg.choose((3, 0.5, 0.27), (2, 0.8, 0.5));
    for i in 0..n {
        let at = c + along * (step * (f64::from(i) - 0.5 * f64::from(n - 1)));
        o.push(add(Ring(at, along, 0.55, r), 0.03));
    }
    o
}

/// The gnome, leaning back on the haft of his pick, one boot against the boulder.
fn gnome(cfg: &Cfg, b: &Chipped) -> Vec<Op> {
    let k = Local::new(GNOME, rot(0.0, 0.0, GNOME_TURN), 1.0);
    let folds = {
        let n = std::sync::Arc::new(Noise3::new(1.3, 18));
        let amp = cfg.pick(0.18, 0.08);
        move |p: V3| amp * n.at(v(1.3 * p[0], 1.3 * p[1], 0.5 * p[2]))
    };
    // pick: head with two spikes, bent a little toward the haft; the haft ends in front of his belly
    let [hit, spike, haft] = strike(b);
    let eye = hit - spike * 2.4 - haft * 0.5;
    let shaft = |t: f64| eye + haft * t;
    let head = [hit + spike * 0.9 + haft * 0.15, eye + spike * 1.3 - haft * 0.05, eye, eye - spike * 1.3 - haft * 0.05];
    let head = [head[0], head[1], head[2], head[3], eye - spike * 2.9 + haft * 0.6];
    let mut o = vec![
        add(vine(&head, &[0.45, 0.6, 0.68, 0.58, cfg.r_feature(0.32)]), 0.0),
        add(Cone(shaft(-0.9), shaft(3.7), cfg.r_haft(0.47), cfg.r_haft(0.47)), 0.03),
        add(Cuboid(eye, v(0.72, 0.72, 0.62), 0.15, frame(haft, spike)), 0.05),
        add(Sphere(shaft(3.8), 0.62), 0.05),
    ];

    // seat, belly, chest, and the skirt of the tunic
    o.push(add(k.ell([0.0, 0.1, 7.3], [1.5, 1.35, 1.2]), 0.0));
    o.push(add(Displace(k.ell([0.0, 0.1, 9.0], [1.75, 1.65, 1.7]), folds.clone(), 0.2), 0.2));
    o.push(add(Displace(k.ell([0.0, 0.7, 10.7], [1.65, 1.35, 1.35]), folds.clone(), 0.2), 0.4));
    o.push(add(Displace(k.disc([0.0, 0.1, 8.3], [0.0, 0.1, 6.7], 1.65, 1.95, 0.25), folds.clone(), 0.2), 0.1));
    o.push(add(Ring(k.p(0.0, 0.1, 8.35), UP, 1.68, 0.36), 0.04));
    o.push(add(k.cuboid([0.0, -1.85, 8.35], [0.55, 0.3, 0.5], 0.1), 0.03));

    // the leg he stands on
    o.push(add(k.cone([0.75, 0.0, 7.0], [0.9, -0.15, 5.7], 0.9, 0.75), 0.15));
    o.push(add(k.cone([0.9, -0.15, 5.7], [0.9, 0.25, 4.5], 0.75, 0.68), 0.1));
    o.push(add(Ring(k.p(0.9, 0.1, 5.2), UP, 0.66, 0.32), 0.05));
    o.push(add(k.ell([0.9, -0.45, 4.3], [0.78, 1.4, 0.62]), 0.15));
    o.push(add(k.cuboid([0.9, -0.4, 3.85], [0.76, 1.35, 0.25], 0.2), 0.04));
    // the other boot flat against the stone, toes up
    let sole = land(b, v(7.0, -0.4, 6.7), v(-1.0, 0.1, 0.0));
    let boot = Local::new(sole, facing(UP, v(1.0, -0.15, 0.1)), 1.0);
    let ankle = boot.p(0.0, 0.45, 1.05);
    let hip = k.p(-0.8, 0.0, 7.3);
    let (knee, ankle) = two_bone(hip, ankle, 1.95, 1.95, v(-0.3, 0.0, 1.0));
    o.push(add(Cone(hip, knee, 0.92, 0.78), 0.12));
    o.push(add(Cone(knee, ankle, 0.78, 0.66), 0.1));
    o.push(add(Ring(knee.lerp(ankle, 0.6), (ankle - knee).unit(), 0.66, 0.32), 0.05));
    o.push(add(boot.ell([0.0, -0.3, 0.6], [0.78, 1.4, 0.65]), 0.15));
    o.push(add(boot.cuboid([0.0, -0.25, 0.12], [0.76, 1.35, 0.27], 0.2), 0.04));

    // arms stretched to the haft, sleeves rolled up
    for (s, t) in [(1.0, 2.9), (-1.0, 1.35)] {
        let shoulder = k.p(1.45 * s, 0.75, 11.2);
        let (elbow, wrist) = two_bone(shoulder, shaft(t), 2.15, 2.15, v(0.0, -0.5 * s, -1.0));
        o.push(add(Displace(Cone(shoulder, elbow, 0.92, 0.75), folds.clone(), 0.2), 0.15));
        let bare = elbow.lerp(wrist, 0.25);
        o.push(add(Ring(bare, (wrist - elbow).unit(), 0.52, 0.32), 0.05));
        o.push(add(Cone(elbow, wrist, 0.6, 0.48), 0.05));
        o.extend(grip(cfg, shaft(t), haft, elbow));
    }
    o.extend(gnome_head(cfg, &Local::new(k.p(0.0, 1.0, 13.2), rot(-10.0, 0.0, -58.0), 1.0)));
    o
}

/// Eyes squeezed shut, teeth clenched, a big nose, a beard, and a cap whose end nods over.
fn gnome_head(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let mut o = vec![
        add(h.cone([0.0, 0.1, -0.6], [0.0, 0.1, -1.7], 0.85, 0.95), 0.1),
        add(h.ell([0.0, 0.0, 0.0], [1.45, 1.4, 1.4]), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.78 * s, -0.98, -0.35], 0.62), 0.12));
        o.push(add(h.cone([1.25 * s, 0.1, 0.0], [2.35 * s, 0.45, 0.5], 0.55, cfg.r_feature(0.32)), 0.08));
        if !cfg.fdm {
            // the lids meet in a sharp angle
            let fold = [0.42 * s, -1.42, 0.17];
            for z in [0.4, -0.02] {
                o.push(sub(h.cone(fold, [1.02 * s, -1.12, z], 0.15, 0.12), 0.02));
            }
        }
    }
    // beard with locks, blown up under the clenched teeth
    o.push(add(h.cone([0.0, -0.75, -1.25], [0.0, -1.25, -2.3], 1.05, 0.7), 0.15));
    let lock = cfg.pick(0.4, 0.52);
    for x in [-1.0, -0.5, 0.0, 0.5, 1.0_f64] {
        let line = [[1.05 * x, -1.15 + 0.35 * x * x, -1.0], [0.95 * x, -1.6 + 0.35 * x * x, -1.9], [0.6 * x, -1.55, -2.9 + 0.5 * x * x]];
        o.push(add(h.vine(&line, &[lock, 1.2 * lock, cfg.r_feature(0.3)]), 0.08));
    }
    o.push(add(h.cuboid([0.0, -1.42, -0.98], [0.55, 0.3, 0.25], 0.08), 0.03));
    if !cfg.fdm {
        o.extend([-0.27, 0.0, 0.27].map(|x| sub(h.cone([x, -1.76, -1.3], [x, -1.76, -0.7], 0.09, 0.09), 0.01)));
    }
    let hair = cfg.r_feature(0.38);
    for s in [-1.0, 1.0] {
        o.push(add(h.vine(&[[0.1 * s, -1.6, -0.55], [0.75 * s, -1.6, -0.65], [1.4 * s, -1.2, -0.45]], &[hair, 0.42, hair]), 0.05));
        o.push(add(h.vine(&[[0.25 * s, -1.5, 0.5], [0.75 * s, -1.4, 0.68], [1.25 * s, -0.95, 0.6]], &[hair, 0.4, hair]), 0.05));
    }
    o.push(add(h.ell([0.0, -1.85, -0.08], [0.58, 0.72, 0.55]), 0.06));
    // cap
    let cap = [[0.0, 0.05, 0.9], [0.0, 0.2, 2.3], [0.0, 0.45, 3.4], [0.0, 0.85, 3.95], [0.0, 1.25, 3.5]];
    o.push(add(h.vine(&cap, &[1.45, 1.05, 0.68, 0.52, 0.5]), 0.05));
    o.push(add(Ring(h.p(0.0, 0.0, 0.95), h.dir(0.0, 0.0, 1.0), 1.4, 0.42), 0.05));
    o
}

// ---------------------------------------------------------------- the witness

/// The marmot on top of the boulder, upright, both paws over its eyes.
fn marmot(cfg: &Cfg, b: &Chipped) -> Vec<Op> {
    let k = Local::new(land(b, v(-5.4, 2.4, 18.0), -UP) - UP * 0.1, rot(0.0, 0.0, 22.0), 1.0);
    let n = Noise3::new(0.5, 19);
    let amp = cfg.pick(0.12, 0.05);
    let fur = move |p: V3| amp * n.at(v(1.5 * p[0], 1.5 * p[1], 0.5 * p[2]));
    let mut o = vec![
        add(Displace(k.ell([0.0, 0.2, 1.7], [1.4, 1.3, 2.0]), fur, 0.15), 0.0),
        add(k.ell([0.0, -0.05, 3.1], [1.05, 0.95, 1.1]), 0.3),
        add(k.ell([0.0, -0.25, 4.3], [1.08, 1.1, 0.95]), 0.15),
        add(k.ell([0.0, -1.15, 3.95], [0.62, 0.65, 0.48]), 0.12),
        add(k.sphere([0.0, -1.75, 4.12], cfg.pick(0.32, 0.5)), 0.03),
        add(k.vine(&[[0.0, 1.0, 0.5], [0.3, 2.1, 0.0], [0.7, 3.0, -0.6]], &[0.6, 0.75, 0.45]), 0.12),
    ];
    if !cfg.fdm {
        o.push(add(k.cuboid([0.0, -1.5, 3.38], [0.3, 0.3, 0.32], 0.06), 0.03)); // front teeth
    }
    let arm = cfg.r_haft(0.45);
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere([0.85 * s, 0.1, 5.05], cfg.pick(0.38, 0.5)), 0.05));
        o.push(add(k.ell([1.0 * s, -0.15, 0.95], [0.65, 1.05, 0.95]), 0.15));
        o.push(add(k.ell([0.85 * s, -1.1, 0.25], [0.45, 0.85, 0.45]), 0.06));
        let (elbow, paw) = ([1.6 * s, -1.05, 3.1], [0.62 * s, -1.2, 4.6]);
        o.push(add(k.cone([0.95 * s, -0.2, 2.9], elbow, 0.55, arm), 0.1));
        o.push(add(k.cone(elbow, paw, arm, arm), 0.05));
        o.push(add(k.ell(paw, [0.58, 0.42, 0.5]), 0.05));
    }
    o
}

// ---------------------------------------------------------------- the claim

/// The flag that he planted on the back of the boulder before he began.
fn flag(cfg: &Cfg, b: &Chipped) -> Vec<Op> {
    let foot = land(b, v(-0.8, 5.6, 18.0), -UP);
    let top = foot + v(-0.4, 0.0, 7.2);
    let r = cfg.r_haft(0.45);
    let q = |x: f64, z: f64| top + v(x, 0.0, z);
    let mut o = vec![
        add(Cone(foot - UP * 0.8, top, r, r), 0.0),
        add(Sphere(top, 0.62), 0.04),
        // cairn round its foot
        add(rock(foot + v(0.9, -0.3, 0.1), v(0.95, 0.8, 0.7), M3::ID, 81), 0.03),
        add(rock(foot + v(-0.7, -0.6, 0.2), v(0.8, 0.8, 0.7), M3::ID, 82), 0.03),
        add(rock(foot + v(-0.2, 0.9, 0.0), v(0.9, 0.8, 0.7), M3::ID, 83), 0.03),
    ];
    // pennant in two waves
    let t = cfg.pick(0.65, 1.0);
    o.push(add(Blade::new(&[q(0.1, -1.6), q(1.6, -1.65)], &[1.25, 1.05], t, v(0.25, 1.0, 0.0)), 0.05));
    o.push(add(Blade::new(&[q(1.6, -1.65) + v(0.0, -0.35, 0.0), q(3.9, -1.9)], &[1.05, 0.45], t, v(-0.25, 1.0, 0.0)), 0.1));
    o
}

/// The sack with his samples. Two of them look out.
fn sack(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(2.3, -8.3, PH), rot(0.0, 0.0, 8.0), 1.0);
    let n = Noise3::new(1.1, 20);
    let mut o = vec![
        add(Displace(k.ell([0.0, 0.0, 1.4], [2.15, 1.9, 1.75]), move |p: V3| 0.18 * n.at(p), 0.2), 0.0),
        add(k.disc([0.0, 0.0, 2.2], [0.0, 0.0, 3.3], 1.75, 1.6, 0.2), 0.3),
        add(Ring(k.p(0.0, 0.0, 3.3), UP, 1.45, 0.45), 0.06),
        sub(k.disc([0.0, 0.0, 2.9], [0.0, 0.0, 4.5], 1.1, 1.1, 0.1), 0.05),
        // the cord hangs down in front
        add(k.vine(&[[-1.3, -1.0, 2.9], [-1.5, -1.45, 2.1], [-1.2, -1.85, 1.2]], &[cfg.r_feature(0.33); 3]), 0.05),
    ];
    for (i, (x, z, r)) in [(-0.68, 3.75, 1.0), (0.72, 3.45, 0.9)].into_iter().enumerate() {
        let e = Local::new(k.p(x, -0.1, z), k.r * rot(-12.0, 0.0, 14.0), 1.0);
        o.push(add(rock(e.c, V3::splat(1.0) * r * 1.12, e.r, 90 + i as u64), 0.03));
        for s in [-1.0, 1.0] {
            let eye = [0.4 * s, -0.82 * r, 0.3];
            o.push(add(e.sphere(eye, cfg.pick(0.36, 0.42)), 0.02));
            if !cfg.fdm {
                o.push(sub(e.sphere([eye[0] + 0.06, eye[1] - 0.36, eye[2] + 0.1], 0.17), 0.02));
            }
        }
    }
    o
}

/// The miner's lantern.
fn lantern(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(8.6, -8.6, PH - 0.1), rot(0.0, 0.0, 20.0), 1.0);
    let mut o = vec![
        add(k.disc([0.0, 0.0, 0.0], [0.0, 0.0, 0.8], 1.45, 1.3, 0.12), 0.0),
        add(k.disc([0.0, 0.0, 0.6], [0.0, 0.0, 3.1], 0.92, 0.92, 0.05), 0.03),
        add(k.disc([0.0, 0.0, 2.8], [0.0, 0.0, 3.3], 1.35, 1.35, 0.1), 0.03),
        add(k.disc([0.0, 0.0, 3.2], [0.0, 0.0, 4.2], 1.2, 0.5, 0.1), 0.05),
        add(Ring(k.p(0.0, 0.0, 4.9), k.dir(0.0, 1.0, 0.0), 0.72, cfg.pick(0.32, 0.5)), 0.05),
    ];
    let bar = cfg.r_feature(0.32);
    for i in 0..4 {
        let (s, c) = (45.0 + 90.0 * f64::from(i)).to_radians().sin_cos();
        o.push(add(k.cone([c, s, 0.6], [c, s, 3.0], bar, bar), 0.03));
    }
    o
}

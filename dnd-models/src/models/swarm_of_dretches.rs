//! Swarm of Dretches, Large, 50 mm base: ten small demons swarm over the fallen head of an angel's statue.
use crate::bases::{Style, base_dims};
use crate::geom::{UP, V3, linspace, rot, v};
use crate::kits::bones;
use crate::kits::common::on_base;
use crate::kits::limbs::{limb, limb_in};
use crate::kits::mob::{Perch, claws};
use crate::kits::place::two_bone;
use crate::kits::sculpt::{boulder, ground};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Displace, Field, Local, Ring, Sphere, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// What a hand does: rest on the ground at the local (x, y), or reach for a local point.
#[derive(Clone, Copy)]
enum Hand {
    Down(f64, f64),
    Up(V3),
}
use Hand::{Down, Up};

struct Pose {
    /// Right hand (x < 0), left hand.
    hands: [Hand; 2],
    /// Pitch (up is positive), roll and turn of the head, in degrees.
    head: [f64; 3],
    /// How far the jaw hangs open, 0 to 1.
    gape: f64,
    /// Right horn, left horn: length, 0 for a stump.
    horns: [f64; 2],
}

/// One dretch: a pot belly on bandy legs, a hump, long arms, a wide mouth in a head without a neck. About 10 mm at size 1.
fn dretch(cfg: &Cfg, f: &mut Field, at: &Perch, pose: &Pose, rng: &mut Rng) -> V3 {
    let l = at.l;
    let up = l.r.0[2];
    let fat = rng.uniform(0.94, 1.08);
    // body
    f.add(l.ball(v(0.0, 1.1, 2.7), v(2.1, 1.8, 1.8)), 0.0);
    f.add(l.ball(v(0.0, -0.2, 3.6), v(2.45, 2.3, 2.35) * fat), 0.7);
    f.add(l.ball(v(0.0, 0.5, 5.8), v(2.1, 1.6, 1.8)), 0.8);
    f.add(l.ball(v(0.0, 1.3, 6.5), v(1.7, 1.35, 1.4)), 0.6);
    let roll: Vec<V3> =
        linspace(-1.15, 1.15, 7).map(|t| v(2.35 * t.sin(), -2.25 * t.cos() + 0.15, 4.75 + 0.35 * t * t) * fat).collect();
    f.add(limb_in(&l, &roll, &[0.2, 0.34, 0.2], 3, 0.0), 0.3); // roll of skin over the belly
    f.sub(l.sphere(v(0.0, -2.5 * fat, 3.4), 0.3), 0.15); // navel
    for z in [2.6, 3.8, 5.0, 6.2, 7.2] {
        // knobs of the spine
        if let Some(p) = f.surface_point(l.p(v(0.0, 0.8, z)), l.r * v(0.0, 1.0, 0.25), 4.0 * l.s) {
            f.add(Sphere(p, 0.4 * l.s), 0.2);
        }
    }
    let r_claw = cfg.r_feature(0.33);
    for (i, sx) in [-1.0, 1.0].into_iter().enumerate() {
        // bandy leg on a splayed foot
        let hip = l.p(v(sx * 1.4, 0.9, 2.6));
        let foot = at.touch(sx * 2.7, -0.2, 0.75 * l.s);
        let reach = 1.15 * (foot - hip).len();
        let (knee, ankle) =
            two_bone(hip, foot, 0.53 * reach.max(3.6 * l.s), 0.53 * reach.max(3.6 * l.s), l.r * v(sx * 0.8, -1.0, 0.5));
        f.add(limb(&[hip, hip.lerp(knee, 0.5), knee], &[1.25 * l.s, 1.0 * l.s, 0.72 * l.s], 4), 0.45);
        f.add(Sphere(knee, 0.8 * l.s), 0.15);
        f.add(limb(&[knee, knee.lerp(ankle, 0.4), ankle], &[0.68 * l.s, 0.72 * l.s, 0.55 * l.s], 4), 0.2);
        f.add(Sphere(ankle, 0.75 * l.s), 0.2);
        claws(f, ankle, l.r * v(sx * 0.4, -1.0, 0.0), up, 1.9 * l.s, 0.52 * l.s, r_claw);
        // long arm
        let sh = l.p(v(sx * 1.9, 0.4, 6.4));
        let (hand, pole) = match pose.hands[i] {
            Down(x, y) => (at.touch(x, y, 0.55 * l.s), v(sx * 1.0, 0.5, 0.5)),
            Up(q) => (l.p(q), v(sx * 1.0, 0.7, -0.6)),
        };
        let reach = (1.12 * (hand - sh).len()).max(5.4 * l.s);
        let (el, wr) = two_bone(sh, hand, 0.52 * reach, 0.52 * reach, l.r * pole);
        f.add(Sphere(sh, 0.95 * l.s), 0.5);
        f.add(limb(&[sh, sh.lerp(el, 0.5), el], &[0.85 * l.s, 0.68 * l.s, 0.55 * l.s], 4), 0.35);
        f.add(Sphere(el, 0.63 * l.s), 0.12);
        f.add(limb(&[el, el.lerp(wr, 0.4), wr], &[0.55 * l.s, 0.68 * l.s, 0.46 * l.s], 4), 0.15);
        f.add(Sphere(wr, 0.62 * l.s), 0.15);
        let (d, back) = match pose.hands[i] {
            Down(..) => (l.r * v(0.0, -1.0, 0.0), up),
            Up(_) => ((wr - el).unit() + up * 0.35, l.r * v(0.0, 1.0, 0.3)),
        };
        claws(f, wr, d, back, 1.8 * l.s, 0.46 * l.s, r_claw);
    }
    // head: a wide jaw, thrust forward out of the hump
    let [pitch, tilt, turn] = pose.head;
    let h = Local { c: l.p(v(0.0, -1.0, 7.6)), r: l.r * rot(0.0, 0.0, turn) * rot(-pitch, tilt, 0.0), s: l.s * 1.08 };
    let drop = 0.95 * pose.gape;
    f.add(h.ball(v(0.0, 0.1, 0.5), v(1.6, 1.6, 1.3)), 0.5);
    f.add(h.ball(v(0.0, -1.0, 0.0), v(1.45, 0.95, 0.65)), 0.3);
    let jaw = [
        v(-1.45, 0.1, -0.4),
        v(-1.2, -1.0, -0.75 - drop),
        v(0.0, -1.65, -0.95 - drop),
        v(1.2, -1.0, -0.75 - drop),
        v(1.45, 0.1, -0.4),
    ];
    f.add(limb_in(&h, &jaw, &[0.55, 0.5, 0.55, 0.5, 0.55], 4, 0.0), 0.25);
    f.add(h.ball(v(0.0, -0.3, -0.75 - 0.7 * drop), v(1.15, 1.2, 0.6)), 0.3); // floor of the mouth
    f.sub(h.ball(v(0.0, -1.45, -0.42 - 0.45 * drop), v(1.05, 1.15, 0.22 + 0.5 * drop)), 0.12);
    for (x, ln, low) in [(-0.85, 0.75, true), (0.85, 0.75, true), (-0.45, 0.5, false), (0.4, 0.6, false)] {
        // fangs: two from below outside the lip, two from above
        let (z, dz) = if low { (-0.8 - drop, ln) } else { (-0.12, -ln) };
        let y = -1.62 + 0.45 * x * x;
        f.add(h.cone(v(x, y, z), v(x, y - 0.08, z + dz), cfg.r_feature(0.3 * h.s) / h.s, cfg.tip(0.16) / h.s), 0.04);
    }
    f.add(h.ball(v(0.0, -1.8, 0.42), v(0.62, 0.42, 0.42)), 0.15); // snout
    for sx in [-1.0, 1.0] {
        f.sub(h.sphere(v(sx * 0.27, -2.2, 0.38), 0.17), 0.05);
        f.sub(h.sphere(v(sx * 0.75, -1.5, 0.98), 0.45), 0.12);
        f.add(h.sphere(v(sx * 0.75, -1.27, 0.95), 0.42), 0.03); // eye
        f.add(h.cone(v(sx * 0.25, -1.62, 1.22), v(sx * 1.3, -1.05, 1.55), 0.27, 0.27), 0.15); // brow
        // ragged ear: a thick leaf, its front hollowed
        let e = Local { c: h.p(v(sx * 1.45, 0.25, 0.65)), r: h.r * rot(0.0, sx * 62.0, 0.0) * rot(0.0, 0.0, sx * 20.0), s: h.s };
        let t = cfg.pick(0.34, 0.58) / h.s;
        f.add(e.ball(v(0.0, 0.0, 0.8), v(0.75, t, 1.35)), 0.15);
        f.add(e.cone(v(0.0, 0.0, 1.0), v(-sx * 0.15, 0.0, 2.4), t, t.min(0.5)), 0.12);
        f.sub(e.ball(v(0.0, -t - 0.1, 0.85), v(0.42, 0.25, 0.8)), 0.08);
        // horn or stump
        let ln = pose.horns[usize::from(sx > 0.0)];
        let root = v(sx * 0.8, -0.35, 1.45);
        f.add(h.sphere(root, 0.48), 0.15);
        let tip = if ln > 0.0 { cfg.tip(0.2) / h.s } else { 0.4 };
        let ln = ln.max(0.45);
        f.add(
            limb_in(
                &h,
                &[root, root + v(sx * 0.3, 0.05, 0.55 * ln), root + v(sx * 0.35, 0.4 * ln, ln)],
                &[0.42, 0.36, tip],
                4,
                0.0,
            ),
            0.05,
        );
    }
    h.p(v(0.0, 0.2, 1.75))
}

/// The statue's head in its own frame: 1 is the half width of the face.
fn angel(cfg: &Cfg, f: &mut Field, h: &Local, seed: u64) {
    let n = Noise3::new(2.2, seed);
    f.add(Displace(h.ball(v(0.0, 0.25, 0.25), v(1.0, 1.1, 1.15)), move |p: V3| 0.12 * n.at(p), 0.15), 0.0);
    f.add(h.ball(v(0.0, -0.2, -0.45), v(0.78, 0.85, 0.85)), 1.5); // jaw
    f.add(h.ball(v(0.0, -0.95, -0.98), v(0.3, 0.2, 0.2)), 1.0); // chin
    f.add(h.cone(v(0.0, -0.98, 0.32), v(0.0, -1.24, -0.18), 0.085, 0.14), 0.5); // nose
    f.add(h.ball(v(0.0, -0.99, -0.5), v(0.28, 0.13, 0.065)), 0.25); // lips
    f.add(h.ball(v(0.0, -0.98, -0.63), v(0.22, 0.13, 0.07)), 0.2);
    for sx in [-1.0, 1.0] {
        f.sub(h.ball(v(sx * 0.4, -1.02, 0.18), v(0.25, 0.17, 0.15)), 0.5);
        f.add(h.ball(v(sx * 0.4, -0.82, 0.17), v(0.2, 0.13, 0.13)), 0.1); // closed eye
        f.sub(h.cone(v(sx * 0.24, -0.96, 0.12), v(sx * 0.56, -0.9, 0.12), 0.02, 0.02), 0.05); // between the lids
        f.add(h.cone(v(sx * 0.16, -0.99, 0.36), v(sx * 0.68, -0.8, 0.42), 0.06, 0.05), 0.4); // brow
        // hair: waves from the parting down past the cheek
        for k in 0..5 {
            let k = f64::from(k);
            let q = [
                v(sx * 0.04, -0.72 + 0.34 * k, 1.28 - 0.02 * k * k),
                v(sx * 0.62, -0.72 + 0.36 * k, 1.05 - 0.03 * k),
                v(sx * 0.95, -0.55 + 0.36 * k, 0.45),
                v(sx * (1.0 + 0.05 * (k % 2.0)), -0.42 + 0.35 * k, -0.2),
                v(sx * 0.9, -0.32 + 0.34 * k, -0.85),
            ];
            f.add(limb_in(h, &q, &[0.1, 0.17, 0.2, 0.19, 0.13], 5, 0.0), 0.35);
        }
    }
    // a crack from the brow over the cheek, and a chip out of the crown
    let crack: Vec<V3> = [(-0.2, 0.95), (-0.42, 0.62), (-0.3, 0.42), (-0.62, 0.0), (-0.5, -0.25), (-0.72, -0.6)]
        .into_iter()
        .filter_map(|(x, z)| f.surface_point(h.p(v(x * 0.5, 0.0, z * 0.7)), h.r * v(x * 0.6, -1.0, z * 0.25), 14.0))
        .collect();
    if crack.len() > 1 {
        f.sub(limb(&crack, &[0.2, cfg.pick(0.3, 0.4), 0.18], 3), 0.08);
    }
    f.sub(h.ball(v(0.72, 0.1, 1.3), v(0.4, 0.55, 0.3)), 0.2);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1165;
    let diam = 50.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let zz = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-r_b, -r_b, hh - 0.8), v(r_b, r_b, hh + 36.0), cfg.vox(0.16));
    // scene: a rise of cinders, the angel's head sunk to the lips in it and leaning back, a broken halo behind it
    let (n1, n2) = (Noise3::new(3.4, seed), Noise3::new(1.1, seed + 1));
    let top = move |x: f64, y: f64| {
        let q = v(x, y, 0.0);
        2.6 * (-(x / 13.0).powi(2) - ((y - 3.0) / 12.0).powi(2)).exp() + 0.45 * n1.at(q) + 0.16 * n2.at(q) + 0.25
    };
    f.apply_op(&ground(hh, r_top, 7.0, top));
    let head = Local { c: zz(0.0, 4.5, 7.6), r: rot(-14.0, 7.0, 8.0), s: 8.2 };
    angel(cfg, &mut f, &head, seed + 2);
    let halo = Local { c: head.p(v(0.0, 0.95, 0.75)), r: head.r, s: 1.0 };
    let arc: Vec<V3> = linspace(-0.42 * PI, 0.62 * PI, 21).map(|a| halo.p(v(10.4 * a.sin(), 0.0, 10.4 * a.cos()))).collect();
    f.add(limb(&arc, &[1.0, 1.0], 1), 0.3); // broken off at both ends
    for i in 0..7 {
        // rays from inside the head to the ring
        let a = -0.36 * PI + 0.15 * PI * f64::from(i);
        let d = v(a.sin(), 0.0, a.cos());
        f.add(limb(&[halo.p(d * 2.0), halo.p(d * 10.4)], &[0.95, 0.75], 2), 0.25);
    }
    for (x, y, z, r) in
        [(-17.5, 9.0, 0.6, 2.6), (16.5, 9.5, 0.6, 3.1), (-19.0, -4.5, 0.4, 1.7), (3.0, 20.0, 0.3, 1.9), (17.5, -10.5, 0.3, 1.5)]
    {
        f.add(boulder(zz(x, y, z), v(r, r * 0.85, r * 0.8), &mut rng, 13), 0.15);
    }
    // the broken end of the halo, stuck in the ground
    f.add(Ring(zz(-11.5, 13.5, -2.5), v(0.55, 0.83, 0.0).unit(), 5.5, 1.0), 0.25);
    let scene = f.clone();
    // the swarm: from, direction, heading, upright, size
    let c = head.c;
    let on = |x: f64, y: f64| (zz(x, y, -0.2), UP);
    let ahead = |deg: f64| v(deg.to_radians().sin(), -deg.to_radians().cos(), 0.0);
    let howl = [Up(v(-4.4, -1.2, 10.2)), Up(v(4.2, -0.6, 10.8))];
    let list: [((V3, V3), V3, f64, f64, Pose); 10] = [
        // on the crown, howling with both arms up
        (
            (c, v(0.05, 0.02, 1.0)),
            ahead(-6.0),
            0.9,
            1.12,
            Pose { hands: howl, head: [24.0, 6.0, 8.0], gape: 1.0, horns: [1.3, 0.0] },
        ),
        // up the right cheek and up the hair of the left side
        (
            (c, v(-0.95, -0.62, 0.35)),
            UP,
            0.0,
            0.88,
            Pose { hands: [Down(-2.4, -4.2), Down(2.2, -3.4)], head: [28.0, 0.0, 25.0], gape: 0.5, horns: [0.0, 0.9] },
        ),
        (
            (c, v(1.0, -0.2, 0.4)),
            v(-0.2, 0.0, 1.0),
            0.0,
            0.9,
            Pose { hands: [Down(-2.2, -3.4), Down(2.5, -4.3)], head: [30.0, 0.0, -30.0], gape: 0.7, horns: [1.0, 1.0] },
        ),
        // the front rank
        (
            on(-3.2, -13.6),
            ahead(-8.0),
            0.8,
            1.12,
            Pose { hands: [Down(-2.9, -3.6), Up(v(4.0, -4.4, 7.0))], head: [6.0, -8.0, 6.0], gape: 1.0, horns: [1.2, 0.8] },
        ),
        (
            on(7.6, -12.4),
            ahead(26.0),
            0.8,
            1.02,
            Pose { hands: [Up(v(-3.6, -4.2, 8.6)), Down(2.8, -3.5)], head: [10.0, 12.0, -14.0], gape: 0.8, horns: [0.0, 1.1] },
        ),
        (
            on(-13.2, -9.2),
            ahead(-52.0),
            0.8,
            1.0,
            Pose { hands: [Down(-2.6, -3.7), Down(2.6, -3.9)], head: [-2.0, 0.0, 20.0], gape: 0.3, horns: [0.9, 0.9] },
        ),
        // the flanks
        (
            on(16.8, -4.0),
            ahead(76.0),
            0.8,
            1.05,
            Pose {
                hands: [Up(v(-4.6, -2.0, 7.4)), Up(v(4.0, -3.6, 5.4))],
                head: [4.0, -14.0, -28.0],
                gape: 0.9,
                horns: [1.1, 0.0],
            },
        ),
        (
            on(-16.4, 2.4),
            ahead(-96.0),
            0.8,
            0.96,
            Pose { hands: [Down(-2.4, -3.8), Up(v(3.8, -3.4, 8.2))], head: [12.0, 0.0, 26.0], gape: 0.7, horns: [0.7, 1.0] },
        ),
        // round the back
        (
            on(8.0, 16.4),
            ahead(152.0),
            0.8,
            1.0,
            Pose { hands: [Down(-2.6, -2.6), Down(2.7, -2.5)], head: [2.0, 8.0, 10.0], gape: 0.6, horns: [1.0, 0.8] },
        ),
        (
            on(-4.6, 17.6),
            ahead(196.0),
            0.8,
            1.04,
            Pose { hands: [Up(v(-3.6, -2.0, 8.8)), Down(2.6, -2.6)], head: [14.0, -6.0, 0.0], gape: 1.0, horns: [0.8, 0.0] },
        ),
    ];
    let mut crown = 0.0_f64;
    for ((from, dir), heading, upright, s, pose) in &list {
        let mut at = Perch::new(&scene, *from, *dir, *heading, *upright, *s)?;
        if *upright == 0.0 {
            at.l.c = at.l.p(v(0.0, 0.0, -1.0)); // climbers press themselves against the stone
        }
        crown = crown.max(dretch(cfg, &mut f, &at, pose, &mut rng)[2] - hh);
    }
    // warty hide: only the creatures are rough, the stone stays as it is
    let (w1, w2) = (Noise3::new(1.0, seed + 5), Noise3::new(0.5, seed + 6));
    let (a1, a2) = (cfg.pick(0.09, 0.06), cfg.pick(0.05, 0.0));
    f.ripple(0.5, |p| if scene.sample(p) > 0.35 { -a1 * w1.at(p).max(-0.3) - a2 * w2.at(p) } else { 0.0 });
    // litter
    let bits = [
        bones::plain_skull(cfg, zz(1.8, -20.2, 1.5), rot(-8.0, 0.0, -14.0), 0.72, None),
        bones::bone(cfg, zz(12.6, -17.2, 0.7), zz(15.8, -14.0, 0.8), 0.5, 0.8),
        bones::bone(cfg, zz(-8.4, -19.4, 0.6), zz(-12.0, -17.6, 0.7), 0.5, 0.8),
        vec![add(Sphere(zz(18.4, 4.6, 0.4), 0.9), 0.2)],
    ];
    bits.iter().for_each(|ops| f.apply_each(ops));
    f.fill_voids();
    figure(on_base(cfg, f, diam, Style::Rocky, seed)?, &[("crown", crown)])
}

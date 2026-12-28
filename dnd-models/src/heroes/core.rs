//! What the parts of a hero share: the race and the class, the figure's measures and joints, and the solver that puts
//! a class's stance on the proportions of a race (`dnd-minis/src/heroes/core.py`).
//!
//! Stances are written once per class, free of proportions (units of the body scale), so a gesture is the same on every
//! race; the height of the pelvis follows from the feet, the crouch and the race's legs.
use super::races::taur;
use super::{Class, Race};
use crate::Cfg;
use crate::bases::base_dims;
use crate::geom::{M3, Pair, V3, rot, v};
use crate::kits::pose::{Joints, Pose, Sides};
use crate::sdf::Op;

/// Proportions of a race.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    /// Overall size (1.0: a human about 31.5 mm to the crown).
    pub scale: f64,
    /// Size of the head relative to the body.
    pub head_scale: f64,
    pub torso_mul: f64,
    pub leg_mul: f64,
    pub arm_mul: f64,
    pub span_mul: f64,
    /// Thickness of the limbs and the torso.
    pub bulk: f64,
    pub chest_mul: f64,
    pub belly: f64,
    /// Height of the ankle above the sole.
    pub ankle: f64,
    pub foot_mul: f64,
    pub hand_mul: f64,
    /// Base diameter (mm).
    pub diam: f64,
}

impl Body {
    pub const HUMAN: Body = Body {
        scale: 1.0,
        head_scale: 1.14,
        torso_mul: 1.0,
        leg_mul: 1.0,
        arm_mul: 1.0,
        span_mul: 1.0,
        bulk: 1.0,
        chest_mul: 1.0,
        belly: 0.0,
        ankle: 1.35,
        foot_mul: 1.0,
        hand_mul: 1.0,
        diam: 25.0,
    };
}

/// A class's stance in units of the body scale; the first value of a pair is the figure's right side.
#[derive(Clone, Copy, Debug)]
pub struct Stance {
    pub pelvis_rot: V3,
    pub chest_rot: V3,
    pub head_rot: V3,
    pub pelvis_xy: (f64, f64),
    /// The ankles on the base; x also grows with the race's span.
    pub feet: Pair<(f64, f64)>,
    /// Distance from hip to ankle as a fraction of the leg.
    pub crouch: f64,
    /// Relative to the shoulder in the frame of the chest; a straight arm is 10.8 long.
    pub hands: Sides,
    pub toe: Sides,
    pub knee_pole: Sides,
    pub elbow_pole: Sides,
}

impl Stance {
    pub const PLAIN: Stance = Stance {
        pelvis_rot: v(0.0, 0.0, 0.0),
        chest_rot: v(0.0, 0.0, 0.0),
        head_rot: v(0.0, 0.0, 0.0),
        pelvis_xy: (0.0, 0.0),
        feet: Pair([(-2.0, 0.0), (2.0, 0.0)]),
        crouch: 0.97,
        hands: Sides(v(0.0, 0.0, -10.0), v(0.0, 0.0, -10.0)),
        toe: Sides(v(-0.25, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        knee_pole: Sides(v(-0.15, -1.0, 0.0), v(0.15, -1.0, 0.0)),
        elbow_pole: Sides(v(-0.4, 0.6, -0.6), v(0.4, 0.6, -0.6)),
    };
}

pub struct Hero {
    pub race: &'static Race,
    pub class: &'static Class,
    pub seed: u64,
    pub body: Body,
    /// The base: diameter, height, radius at the top.
    pub d: f64,
    pub h: f64,
    pub r_top: f64,
    /// Underside of the soles, sunk a little into the base.
    pub g: f64,
    pub pose: Pose,
    pub j: Joints,
    /// The body scale, the scale of the head, and the frames of the pelvis, the chest and the head.
    pub s: f64,
    pub hs: f64,
    pub rp: M3,
    pub rc: M3,
    pub rh: M3,
    /// Up, forward and to the figure's left on the chest; forward on the pelvis.
    pub up_c: V3,
    pub fwd_c: V3,
    pub side_c: V3,
    pub fwd_p: V3,
    pub girth: f64,
    /// The kind of headgear.
    pub cover: &'static str,
    /// Points that the field must reach, such as the tips of weapons.
    pub extents: Vec<V3>,
}

impl Hero {
    pub fn new(race: &'static Race, class: &'static Class, seed: u64) -> Hero {
        let body = race.body;
        let (_, h, r_top) = base_dims(body.diam);
        // The humanoid half of a taur stands at the withers of its animal body, with its feet together.
        let (g, stance) = match race.taur {
            Some(sh) => (taur::ground(h, sh, body.scale), taur::stance(class.stance, sh, body.scale)),
            None => (h - 0.15, class.stance),
        };
        let pose = solve(&body, &stance, g, r_top);
        let j = pose.solve();
        let cover = class.headgear.iter().copied().find(|k| race.headgear.contains(k)).unwrap_or("none");
        Hero {
            race,
            class,
            seed,
            body,
            d: body.diam,
            h,
            r_top,
            g,
            j,
            s: j.s,
            hs: j.hs,
            rp: j.rp,
            rc: j.rc,
            rh: j.rh,
            up_c: j.rc * v(0.0, 0.0, 1.0),
            fwd_c: j.rc * v(0.0, -1.0, 0.0),
            side_c: j.rc * v(1.0, 0.0, 0.0),
            fwd_p: j.rp * v(0.0, -1.0, 0.0),
            girth: body.bulk * body.span_mul,
            pose,
            cover,
            extents: Vec::new(),
        }
    }

    /// Moves the hands. The trunk and the legs stay, so the frames do too.
    pub fn move_hands(&mut self, hands: Sides) {
        self.pose.hand = hands;
        self.j = self.pose.solve();
    }

    /// A point on the chest, on the pelvis and on the head, in units of the body or the head.
    pub fn pc(&self, q: V3) -> V3 {
        self.j.chest + self.rc * (q * self.s)
    }
    pub fn pp(&self, q: V3) -> V3 {
        self.j.pelvis + self.rp * (q * self.s)
    }
    pub fn ph(&self, q: V3) -> V3 {
        self.j.head + self.rh * (q * self.hs)
    }

    /// Whether the race or the class has a trait, such as "tail" or "no_cloak".
    pub fn has(&self, flag: &str) -> bool {
        self.race.flags.contains(&flag) || self.class.flags.contains(&flag)
    }

    /// Hand round a haft of radius rh. Returns (body ops, detail ops).
    pub fn fist(&self, cfg: &Cfg, c: V3, axis: V3, back: V3, rh: f64) -> (Vec<Op>, Vec<Op>) {
        let [body, detail] = crate::kits::monster::human::fist_ops(cfg, c, axis, back, self.s * 1.05 * self.body.hand_mul, rh);
        (body, detail)
    }
}

/// The pose of a body that stands on the height g. The hands, and what they hold, stay over the base.
fn solve(b: &Body, w: &Stance, g: f64, r_top: f64) -> Pose {
    let s = b.scale;
    let rp = rot(w.pelvis_rot[0], w.pelvis_rot[1], w.pelvis_rot[2]);
    let (px, py) = (w.pelvis_xy.0 * s, w.pelvis_xy.1 * s);
    let za = g + b.ankle * s;
    let foot = |sx: f64| v(w.feet[sx].0 * s * b.span_mul, w.feet[sx].1 * s, za);
    let leg = (7.3 + 7.1) * s * b.leg_mul * w.crouch;
    let hip_height = |sx: f64| {
        let off = rp * (v(sx * 1.85 * b.span_mul, 0.0, -0.55) * s);
        let a = foot(sx);
        let d = (a[0] - px - off[0]).hypot(a[1] - py - off[1]);
        za + (leg * leg - d * d).max((0.4 * leg).powi(2)).sqrt() - off[2]
    };
    let mut pose = Pose {
        scale: s,
        pelvis: v(px, py, hip_height(-1.0).min(hip_height(1.0))),
        pelvis_rot: w.pelvis_rot,
        chest_rot: w.chest_rot,
        head_rot: w.head_rot,
        head_scale: b.head_scale,
        torso_mul: b.torso_mul,
        leg_mul: b.leg_mul,
        arm_mul: b.arm_mul,
        span_mul: b.span_mul,
        ankle: Sides(foot(-1.0), foot(1.0)),
        hand: Sides::default(),
        knee_pole: w.knee_pole,
        elbow_pole: w.elbow_pole,
        toe: w.toe,
    };
    let j = pose.solve();
    let reach = r_top - 2.6 * s;
    let hand = |sx: f64| {
        let q = j.sh[sx] + j.rc * (w.hands[sx] * s * b.arm_mul);
        let k = (reach / q[0].hypot(q[1])).min(1.0);
        v(q[0] * k, q[1] * k, q[2])
    };
    pose.hand = Sides(hand(-1.0), hand(1.0));
    pose
}

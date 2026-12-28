//! People of the baseline figures (`dnd-minis/src/humanoid.py`): posed skeleton, body, head, hands and clothes as `Node`s.
//! Feet at z = 0, front toward -Y, the right hand at -X. The pose is set in the measures of a human; race factors
//! (w, w, h) then move the joints, and the parts are built round them.
use super::baseline::SIDES;
use super::node::*;
use crate::geom::{UP, V3, linspace, rot, v};
use crate::rng::Rng;
use crate::{Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Angles of an arm in degrees: flexion, abduction, elbow, twist.
pub type Pose = [f64; 4];

#[derive(Clone, Copy, PartialEq)]
pub enum Dress {
    Rags,
    Gi,
    Loincloth,
}

pub struct Person {
    /// Factors on breadth, height and head.
    pub build: [f64; 3],
    pub orc: bool,
    pub wild_hair: bool,
    pub belly: bool,
    /// Uneven dead skin.
    pub rotten: bool,
    pub dress: Dress,
    pub stance: f64,
    /// Right and left arm.
    pub arms: [Pose; 2],
    /// Hands hang open instead of being fists.
    pub open_hands: bool,
    /// A great club in the right hand, along this direction.
    pub club: Option<V3>,
    pub head_forward: f64,
    pub head_tilt: f64,
}

/// Radius of a thin part: at least 0.5 mm on FDM, else at least m.
pub fn least(cfg: &Cfg, r: f64, m: f64) -> f64 {
    r.max(cfg.pick(m, 0.5))
}

fn bump(t: f64, at: f64, width: f64) -> f64 {
    (-((t - at) / width).powi(2)).exp()
}

fn slab(z0: f64, z1: f64) -> Node {
    block(v(0.0, 0.0, (z0 + z1) / 2.0), v(40.0, 40.0, (z1 - z0) / 2.0), 0.0)
}

struct Arm {
    side: f64,
    shoulder: V3,
    elbow: V3,
    wrist: V3,
    hand: V3,
    /// Directions of the forearm and of the thumb or the held thing.
    fore: V3,
    grip: V3,
}

struct Rig<'a> {
    who: &'a Person,
    g: f64,
    h: f64,
    pelvis: V3,
    waist: V3,
    chest: V3,
    neck: [V3; 2],
}

/// Knee of a leg from a to c that bends toward -Y.
fn knee(a: V3, c: V3, l1: f64, l2: f64) -> V3 {
    let d = c - a;
    let l = d.len().min(l1 + l2 - 1e-3);
    let x = (l1 * l1 - l2 * l2 + l * l) / (2.0 * l);
    a + d.unit() * x + v(0.0, -1.0, 0.05).perp(d.unit()) * (l1 * l1 - x * x).max(0.0).sqrt()
}

impl Rig<'_> {
    fn w(&self, p: V3) -> V3 {
        p.zip(v(self.g, self.g, self.h), |a, b| a * b)
    }
    fn at(&self, x: f64, y: f64, z: f64) -> V3 {
        self.w(v(x, y, z))
    }
    fn ell(&self, c: V3, r: V3) -> Node {
        ellipsoid(self.w(c), self.w(r))
    }

    fn arm(&self, s: f64) -> Arm {
        let [flex, abd, elbow, twist] = self.who.arms[usize::from(s > 0.0)];
        let up = turn(v(1.0, 0.0, 0.0), -flex) * turn(v(0.0, 1.0, 0.0), -s * abd);
        let u = up * -UP;
        let hinge = u.cross(turn(u, -s * twist) * (up * v(0.0, -1.0, 0.0))).unit();
        let f = turn(hinge, elbow) * u;
        let a = v(s * 3.85, 0.3, 21.2 + 0.22 * s);
        let e = a + u * 5.3;
        let [shoulder, el, wrist] = [a, e, e + f * 4.7].map(|p| self.w(p));
        let fore = (wrist - el).unit();
        let thumb = turn(hinge, 90.0) * f;
        // things are held a little more upright than the thumb
        let mut grip = (self.w(thumb).unit() + v(0.0, 0.0, 0.6)).unit();
        if let (true, Some(d)) = (s < 0.0, self.who.club) {
            grip = d.unit();
        }
        Arm { side: s, shoulder, elbow: el, wrist, hand: wrist + fore * (0.85 * self.g), fore, grip }
    }

    fn torso(&self) -> Node {
        let g = self.g;
        let mut p = vec![
            self.ell(self.pelvis + v(0.0, 0.05, 0.0), v(2.95, 2.0, 1.9)),
            self.ell(self.waist, v(2.7, 1.85, 2.0)),
            self.ell(self.chest, v(3.45, 2.2, 2.6)),
            self.ell(self.chest + v(0.0, 0.9, 1.9), v(3.0, 1.35, 1.25)), // upper back
        ];
        p.extend(SIDES.map(|s| self.ell(self.chest + v(s * 1.45, -1.55, 0.7), v(1.55, 0.8, 1.15))));
        p.extend(SIDES.map(|s| self.ell(self.pelvis + v(s * 1.2, 1.25, -0.5), v(1.45, 1.15, 1.5))));
        p.push(capsule(self.w(self.neck[0]), self.w(self.neck[1]), 1.25 * g, 1.05 * g));
        if self.who.belly {
            p.push(self.ell(self.waist + v(0.0, -0.9, 0.3), v(3.3, 2.8, 3.0)));
        }
        join(p, 1.1 * g)
    }

    fn arm_flesh(&self, a: &Arm) -> Node {
        let g = self.g;
        let mid = |a: V3, b: V3| (a + b) / 2.0;
        let upper =
            tube_by(&[a.shoulder, mid(a.shoulder, a.elbow), a.elbow], 5, |t| g * (1.38 - 0.55 * t + 0.25 * bump(t, 0.62, 0.16)));
        let fore = tube_by(&[a.elbow, mid(a.elbow, a.wrist), a.wrist], 5, |t| g * (0.92 + 0.22 * bump(t, 0.3, 0.2) - 0.25 * t));
        let along = a.elbow - a.shoulder;
        let c = a.shoulder + along * 0.18 + v(a.side * 0.35 * g, 0.0, 0.2);
        join(vec![upper, fore, ellipsoid_on(c, v(1.25, 1.35, 1.6) * g, axes(along))], 0.45 * g)
    }

    /// Leg and bare foot.
    fn leg(&self, s: f64) -> [Node; 2] {
        let g = self.g;
        let free = f64::from(u8::from(s > 0.0)); // the right leg carries the weight
        let hip = v(s * 1.6 - 0.35, 0.05, 12.4 - 0.3 * s);
        let ankle = v(s * (1.75 * self.who.stance + 0.35 * free), -0.5 * free, 1.45);
        let [hip, kn, ank] = [hip, knee(hip, ankle, 6.0, 5.4), ankle].map(|p| self.w(p));
        let thigh = tube_by(&[hip, (hip + kn) / 2.0, kn], 5, |t| g * (1.75 - 0.6 * t));
        let shin = tube_by(&[kn, (kn + ank) / 2.0, ank], 5, |t| g * (1.08 + 0.18 * bump(t, 0.3, 0.18) - 0.33 * t));
        let calf = ellipsoid_on(kn.lerp(ank, 0.32) + v(0.0, 0.45 * g, 0.0), v(0.85, 0.85, 1.9) * g, axes(kn - ank));
        let cap = sphere(kn - v(0.0, 0.6 * g, 0.0), 0.62 * g);

        let a = v(ank[0], ank[1], ankle[2] * self.h.min(1.0));
        let toe = v(a[0] + s * 0.25 * g, a[1] - 2.3 * g, 0.55 * g);
        let heel = v(a[0], a[1] + 0.7 * g, 0.5 * g);
        let sole = capsule(heel + v(0.0, 0.0, 0.15), toe + v(0.0, 0.25, 0.05), 0.75 * g, 0.62 * g);
        let mut foot = vec![join(vec![sole, capsule(a, heel + v(0.0, -0.2, 0.3), 0.85 * g, 0.7 * g)], 0.3)];
        for (i, x) in [-0.48, -0.16, 0.16, 0.48].into_iter().enumerate() {
            let r = (0.3 - 0.03 * (i as f64 - 1.0).abs()) * g;
            foot.push(sphere(toe + v(x * g * 1.3, -0.15, -0.05), r));
        }
        [join(vec![thigh, shin, calf, cap], 0.4 * g), join(foot, 0.2 * g)]
    }

    /// Clothes round the torso, and the belt.
    fn clothes(&self, core: &Node) -> Vec<Node> {
        let (g, h) = (self.g, self.h);
        let z = |p: V3| p[2] * h;
        let (z_waist, z_neck, z_hip) = (z(self.waist), z(self.neck[0]), z(self.pelvis));
        let o = v(0.0, 0.1 * g, 0.0);
        let mut out = Vec::new();
        if self.who.dress == Dress::Loincloth {
            for y in [-1.0, 1.0] {
                let flap = block(self.at(0.0, y * 2.05, 10.2), v(1.6 * g, 0.22, 2.4 * h), 0.1);
                out.push(flap.relief(0.2, folds(V3::default(), UP, 5.0, 0.2, -12.6 * h, 5.0 * h)));
            }
        } else {
            let rags = self.who.dress == Dress::Rags;
            let layer = core.clone().grown(0.25).and(slab(z_hip - 0.4, z_neck + 0.05));
            let bottom = if rags { 8.0 } else { 9.0 } * h;
            let mut skirt = frustum(v(0.0, 0.05, bottom), v(0.0, 0.05, z_hip + 0.4), 3.5 * g, 3.05 * g);
            if rags {
                // everything above the torn line is cut away, as in the original
                let far = V3::splat(1e3);
                let above = Node::new(-far, far, move |p| bottom + 0.6 - p[2] - 1.2 * (value_noise(p * 0.9, 4) - 0.5));
                skirt = skirt.minus(vec![above], 0.0);
            }
            out.push(layer.relief(0.12, folds(o, UP, 12.0, 0.08, -z_neck, z_neck - z_waist)));
            out.push(skirt.relief(0.3, folds(o, UP, 10.0, 0.28, -z_waist, z_waist - bottom)));
        }
        let gi = self.who.dress == Dress::Gi;
        if gi {
            let lapel = [self.at(-2.4, -2.0, 21.0), self.at(0.0, -2.35, 17.2), self.at(1.3, -2.3, 14.6)];
            out.push(tube_by(&lapel, 5, |_| 0.38 * g));
        }
        let zb = z_hip + 0.15;
        out.push(core.clone().grown(0.5).and(slab(zb - 0.5, zb + 0.5)));
        let y = -2.25 * g - 0.25;
        let hole = block(v(0.0, y - 0.4, zb), v(0.38, 0.4, 0.28), 0.0);
        let buckle = block(v(0.0, y - 0.12, zb), v(0.6, 0.18, 0.5), 0.1).minus(vec![hole], 0.0);
        out.push(join(vec![buckle, block(v(0.05, y - 0.1, zb), v(0.08, 0.15, 0.3), 0.0)], 0.0));
        if gi {
            for s in SIDES {
                let end = [v(0.0, y, zb), v(s * 0.6, y - 0.3, zb - 1.2), v(s * 0.8, y - 0.2, zb - 2.6)];
                out.push(tube_by(&end, 4, |_| 0.3));
            }
        }
        out
    }
}

/// Hand in its own axes: a grip runs along z through the origin with radius `grip`, y goes from the wrist to the
/// knuckles, x to the back of the hand. Without a grip the hand is open.
fn hand(cfg: &Cfg, grip: Option<f64>, k: f64) -> Node {
    let rf = least(cfg, 0.3 * k, 0.3);
    let rows = [0.47, 0.16, -0.16, -0.47];
    let palm = v(0.33, 0.72, 0.66) * k;
    let mut p = Vec::new();
    if let Some(rh) = grip {
        let px = rh + 0.36 * k;
        p.push(block(v(px, -0.45 * k, 0.0), palm, 0.25 * k));
        let rho = rh + rf;
        let round = |r: f64, a: f64, z: f64| v(r * a.cos(), r * a.sin(), z);
        for (z, len) in rows.map(|z| z * k).into_iter().zip([1.9, 2.1, 1.95, 1.55]) {
            let a0 = (0.25 * k).atan2(px);
            let sweep = (len * k / rho).min(4.4);
            let mut pts = vec![v(px + 0.05 * k, 0.35 * k, z)];
            pts.extend(linspace(0.15, 1.0, 5).map(|t| round(rho, a0 + sweep * t, z)));
            p.push(tube(&pts, &[1.08, 1.0, 0.95, 0.9, 0.85, 0.8].map(|r| r * rf), 3));
            p.push(sphere(pts[0], rf * 1.12)); // knuckle
        }
        // the thumb lies over the index finger
        let (rt, a1) = (rho + rf * 0.9, 0.2_f64.atan2(1.0));
        let thumb = [v(px - 0.05 * k, -0.65 * k, 0.62 * k), round(rt, a1, 0.78 * k), round(rt, a1 + 1.3, 0.62 * k)];
        p.push(tube(&thumb, &[1.25, 1.05, 0.9].map(|r| r * rf), 4));
    } else {
        p.push(block(v(0.0, 0.2 * k, 0.0), palm, 0.25 * k));
        for (i, (z, len)) in rows.into_iter().zip([1.8, 2.0, 1.9, 1.5]).enumerate() {
            let fan = (i as f64 - 1.5) * 0.08;
            let base = v(0.0, 0.9, z) * k;
            let d = v(-0.25, fan.cos(), fan.sin()) * (len * k);
            let pts = [base, base + d * 0.5 + v(-0.15 * k, 0.0, 0.0), base + d + v(-0.45 * k, 0.0, 0.0)];
            p.push(tube(&pts, &[rf, rf * 0.9, rf * 0.75], 3));
        }
        let b = v(0.1, -0.2, 0.65) * k;
        let thumb = [b, b + v(-0.2, 0.6, 0.6) * k, b + v(-0.4, 1.0, 0.9) * k];
        p.push(tube(&thumb, &[1.2, 1.0, 0.85].map(|r| r * rf), 3));
    }
    join(p, 0.12 * k)
}

/// The hand of an arm, round what it holds.
fn hand_of(cfg: &Cfg, a: &Arm, grip: Option<f64>, k: f64) -> Node {
    let y = a.fore.perp(a.grip);
    let m = crate::geom::M3([y.cross(a.grip) * -a.side, y, a.grip]);
    hand(cfg, grip, k).placed(m, a.hand)
}

/// Club with knots and grain, held at the origin, upright.
fn great_club() -> Node {
    let (l, r) = (15.0, 2.5);
    let mut p = vec![capsule(v(0.0, 0.0, -2.0), v(0.0, 0.0, l), 1.0, r)];
    for (a, f) in [(0.3_f64, 0.8), (2.4, 0.62), (4.4, 0.9), (1.4, 0.95)] {
        p.push(sphere(v(r * 0.8 * a.cos(), r * 0.8 * a.sin(), l * f), r * 0.35));
    }
    let grain = wood(V3::default(), v(0.0, 0.0, l), 0.06);
    join(p, 0.5).relief(0.2, move |p| grain(p) + 0.15 * fractal(p * 0.8, 3, 0))
}

fn eye(c: V3, r: f64) -> Node {
    let lid = |t: f64, z: f64, n: f64| sphere(c, r + t).and(plane(c + v(0.0, 0.0, z), v(0.0, 0.0, n)));
    let pupil = sphere(c - v(0.0, r * 1.02, 0.0), r * 0.28);
    join(vec![sphere(c, r), lid(0.12, r * 0.35, -1.0), lid(0.12 * 0.7, -r * 0.55, 1.0)], 0.0).minus(vec![pupil], 0.0)
}

/// Face and skull; an orc has a heavier jaw, a broad nose and tusks.
fn face(orc: bool) -> Node {
    let o = |human: f64, orc_: f64| if orc { orc_ } else { human };
    let mut p = vec![
        ellipsoid(v(0.0, 0.25, 0.3), v(2.75, 2.9, 3.0)),
        ellipsoid(v(0.0, -0.85 - o(0.0, 0.25), -1.35), v(o(2.15, 2.55), 2.0, 1.65)),
        sphere(v(0.0, -2.35 - o(0.0, 0.25), -2.2), o(0.7, 0.85)), // chin
        tube_by(&[v(-1.5, -2.35, 0.82), v(0.0, -2.75, 0.95), v(1.5, -2.35, 0.82)], 4, |_| o(0.3, 0.48)),
    ];
    let cheeks = SIDES.map(|s| ellipsoid(v(s * 1.4, -2.0, -0.15), v(0.75, 0.62, 0.55)));
    p.splice(2..2, cheeks);
    let sockets = SIDES.map(|s| ellipsoid(v(s * 0.95, -2.75, 0.22), v(0.6, 0.55, 0.42)));
    let head = join(p, 0.7).minus(sockets.into(), 0.25);
    let nose = if orc {
        let mut n = vec![capsule(v(0.0, -2.8, 0.4), v(0.0, -3.25, -0.6), 0.32, 0.5)];
        n.extend(SIDES.map(|s| sphere(v(s * 0.45, -3.05, -0.75), 0.36)));
        join(n, 0.2)
    } else {
        let mut n = vec![capsule(v(0.0, -2.75, 0.45), v(0.0, -3.25, -0.62), 0.25, 0.36), sphere(v(0.0, -3.3, -0.72), 0.38)];
        n.extend(SIDES.map(|s| sphere(v(s * 0.33, -3.02, -0.85), 0.27)));
        join(n, 0.18)
    };
    let back = o(0.0, 0.2);
    let lips = [
        ellipsoid(v(0.0, -2.9 - back, -1.55), v(0.72, 0.3, 0.17)),
        ellipsoid(v(0.0, -2.85 - back, -1.86), v(0.72 * 0.85, 0.3, 0.2)),
    ];
    let mut cuts = vec![ellipsoid(v(0.0, -3.1 - back, -1.7), v(0.8, 0.3, 0.055))];
    cuts.extend(SIDES.map(|s| sphere(v(s * 0.22 * o(1.0, 1.4), -3.25, -1.06), 0.12)));
    let [upper, lower] = lips;
    let head = join(vec![head, nose, upper, lower], 0.2).minus(cuts, 0.04);
    let [a, b] = SIDES.map(|s| eye(v(s * 0.95, -2.42, 0.2), 0.42));
    let head = join(vec![head, a, b], 0.0);
    if !orc {
        return head;
    }
    let tusk = |s: f64| [v(s * 0.75, -2.85, -2.0), v(s * 0.85, -3.15, -1.3), v(s * 0.95, -3.05, -0.7)];
    let [a, b] = SIDES.map(|s| tube(&tusk(s), &[0.32, 0.25, 0.1], 3));
    join(vec![head, a, b], 0.08)
}

/// Hair that stands off in all directions.
fn wild_hair(cfg: &Cfg) -> Vec<Node> {
    let mut rng = Rng::new(29);
    let mut out = vec![ellipsoid(v(0.0, 0.35, 0.45), v(3.0, 3.12, 3.1)).and(plane(v(0.0, -2.0, 1.25), v(0.0, -0.45, -1.0)))];
    let c = v(0.0, 0.25, 0.3);
    let tip = if cfg.fdm { 0.5 } else { 0.33 };
    for i in 0..14 {
        let th = -PI + (i as f64 + 0.5) * 2.0 * PI / 14.0;
        for ph in (0..4).map(|j| 0.35 + j as f64 * 0.3) {
            if th.cos() > 0.55 && ph < 0.9 {
                continue; // the face stays free
            }
            let q = v(2.9 * ph.cos() * th.sin(), -3.05 * ph.cos() * th.cos(), 3.15 * ph.sin());
            let d = (q.unit() + v(0.0, 0.8, 0.7) + rng.normal3(0.0, 0.25)).unit() * 2.6;
            let b = q + c;
            out.push(tube_by(&[b, b + d * 0.5 + v(0.0, 0.0, 0.2), b + d], 4, |t| 0.7 * (1.0 - t).powf(0.8) + tip * t));
        }
    }
    out
}

fn head(cfg: &Cfg, who: &Person) -> Node {
    let mut p = vec![face(who.orc)];
    for s in SIDES {
        let hollow = ellipsoid(v(s * 2.95, 0.25, -0.1), v(0.18, 0.4, 0.6));
        p.push(ellipsoid(v(s * 2.72, 0.35, -0.15), v(0.42, 0.62, 0.88)).minus(vec![hollow], 0.1)); // ear
    }
    if who.wild_hair {
        p.extend(wild_hair(cfg));
    }
    join(p, 0.05)
}

/// The whole person in one solid.
pub fn person(cfg: &Cfg, who: &Person, large: bool) -> Result<Manifold> {
    let [g, h, big] = who.build;
    let rig = Rig {
        who,
        g,
        h: h * 1.06,
        pelvis: v(-0.35, 0.0, 12.9),
        waist: v(-0.35 * 0.6, 0.05, 15.6),
        chest: v(-0.35 * 0.2, 0.15, 19.4),
        neck: [v(0.0, 0.35, 22.3), v(0.0, 0.25, 24.1)],
    };
    let core = rig.torso();
    let arms = SIDES.map(|s| rig.arm(s));
    let mut flesh = vec![core.clone()];
    flesh.extend(arms.iter().map(|a| rig.arm_flesh(a)));
    flesh.extend(SIDES.into_iter().flat_map(|s| rig.leg(s)));
    let mut body = join(flesh, 0.55 * g);
    if who.rotten {
        body = body.relief(0.3, |p| 0.18 * fractal(p * 0.9, 3, 13) - 0.06);
    }
    let mut p = vec![body];
    p.extend(rig.clothes(&core));
    for a in &arms {
        if who.dress != Dress::Loincloth {
            let end = a.elbow.lerp(a.wrist, 0.1);
            p.push(capsule(a.shoulder, end, 1.5 * g, 1.15 * g));
            p.push(torus(end, 1.12 * g, 0.26, a.fore));
        }
        if a.side < 0.0 && who.club.is_some() {
            let k = (g * h).sqrt().clamp(0.9, 1.35);
            p.push(great_club().scaled(k).placed(axes_to(a.grip, a.fore), a.hand));
            p.push(hand_of(cfg, a, Some(k), g));
        } else {
            p.push(hand_of(cfg, a, (!who.open_hands).then_some(0.12), g));
        }
    }
    let big = big * 1.12;
    let place = rig.w(rig.neck[1]) + v(0.0, -who.head_forward, 1.7 * big);
    p.push(head(cfg, who).scaled(big).placed(rot(who.head_tilt, 0.0, 0.0), place));
    join(p, 0.04).solid(cfg, voxel(cfg, large))
}

/// Voxel edge of the baseline figures.
pub fn voxel(cfg: &Cfg, large: bool) -> f64 {
    match (cfg.draft, large) {
        (true, false) => 0.22,
        (true, true) => 0.3,
        (false, false) => 0.085,
        (false, true) => 0.14,
    }
}

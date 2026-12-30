//! What the named gnolls (#1058; no Python original) have in common: a hyena-headed body in any pose, its loincloth and belt, and
//! chains of vertebrae.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{at, curve, spline, Local};
use crate::kits::fur::first_hit;
use crate::kits::garb::Drape;
use crate::kits::gnoll::{hyena_ear_ops, lean_arm_ops, teeth};
use crate::kits::legends;
use crate::kits::monster::canine;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Op, Sphere};
use crate::Cfg;

/// Size of the head.
pub const HEAD: f64 = 1.02;
/// Mass of jaw and muzzle; `teeth` fits this one.
const JAW: f64 = 1.2;

/// A gnoll: its joints (the ankles are the hocks), the balls of its feet, and the frame of its head.
pub struct Gnoll {
    pub j: Joints,
    pub ball: Sides,
    pub head: Local,
    /// How far the jaw is open, in degrees.
    pub jaw: f64,
}

/// Proportions of a gnoll; the caller sets the pose.
pub fn build_of(scale: f64) -> Pose {
    Pose { scale, torso_mul: 1.1, leg_mul: 0.82, arm_mul: 1.1, span_mul: 0.97, ..Pose::default() }
}

impl Gnoll {
    /// look: turn of the head, not relative to the body. The hocks of the pose belong about 2.6 mm behind the balls and 3.5 mm above.
    pub fn new(pose: &Pose, ball: Sides, look: M3, jaw: f64) -> Gnoll {
        let j = pose.solve();
        let head = Local(j.neck + j.rc * (v(0.0, -2.4, 1.9) * j.s), look, HEAD);
        Gnoll { j, ball, head, jaw }
    }

    /// Point of the lower jaw, in the frame of the head with the mouth shut.
    pub fn on_jaw(&self, q: V3) -> V3 {
        let hinge = v(0.0, -1.0, -0.9);
        self.head.at(hinge + rot(self.jaw, 0.0, 0.0) * (q - hinge))
    }

    /// Body, head and fur, without hands. tail: its points from the rump; seed: of the fur; crest: length of the bristles on the neck; more
    /// skin that the fur grows on.
    pub fn flesh(&self, cfg: &Cfg, tail: &[V3], crest: f64, more: Vec<Op>, seed: u64) -> Vec<Op> {
        let (j, l) = (&self.j, &self.head);
        let c = Local(j.chest, j.rc, j.s);
        let mut skin = pose::torso(j, -0.3, 1.02);
        skin.push(add(c.ell([0.0, 1.3, 2.3], [3.1, 2.1, 1.9]), 1.0)); // withers
        skin.push(add(Cone(c.p(0.0, 0.3, 2.4), l.p(0.0, 0.7, -0.4), 2.3, 1.75), 0.9));
        for s in [-1.0, 1.0] {
            skin.extend(lean_arm_ops(&[j.sh[s], j.elbow[s], j.wrist[s]], 0.8 * j.s));
            skin.extend(pose::leg(j, s, 0.98));
            let (hock, ball) = (j.ankle[s], self.ball[s]);
            let back = (hock - ball).with_z(0.0).unit();
            skin.push(add(Sphere(hock + back * 0.3, 0.85), 0.35)); // heel
            skin.push(add(Cone(hock, ball - back * 0.1, 0.88, 0.8), 0.35));
            skin.push(add(Ellipsoid(ball, v(1.05, 1.05, 0.65), M3::ID), 0.3));
        }
        skin.push(add(curve(tail, &[0.85, 1.0, 1.25, 1.1, cfg.pick(0.5, 0.6)]), 0.4));
        skin.extend(more);
        let (mut skull, det, info) = canine::head_ops(cfg, l.c, l.r, l.s, 1.04, self.jaw, JAW);
        // it is the first part of its own list and takes no blend there; here it grows out of the neck
        skull[0].k = 0.8;
        skin.extend(skull);
        for s in [-1.0, 1.0] {
            skin.push(add(l.ell_r([s * 1.3, -0.3, -0.6], [0.55, 1.1, 0.85], rot(30.0, 0.0, 0.0)), 0.5)); // jaw muscle
        }
        let f = Field::from_ops(&skin, cfg.vox(0.2), 0.8);

        let mut limbs = vec![(c.p(0.0, 0.4, 2.0), l.p(0.0, 0.6, -0.3)), (j.pelvis, c.p(0.0, 0.2, 1.6)), (tail[0], tail[tail.len() - 1])];
        for s in [-1.0, 1.0] {
            limbs.extend([(j.sh[s], j.elbow[s]), (j.elbow[s], j.wrist[s]), (j.hip[s], j.knee[s]), (j.knee[s], j.ankle[s])]);
        }
        let coat = legends::fur(cfg, &skin, &limbs, 1.05, (0.3, 1.25), seed, |p| {
            let q = l.local(p);
            let face = q[1] < -0.2 && q[2] > -3.2 && q[0].abs() < 2.6;
            !face && [-1.0, 1.0].iter().all(|&s| (p - j.hand[s]).len() > 1.8 && (p - self.ball[s]).len() > 1.7)
        });
        let mut o = skin;
        o.extend(coat);
        // the spots of a hyena, as shallow dishes that a brush finds
        let mut spot = |from: V3, out: V3| {
            if let Some(p) = first_hit(&f, from, out, 5.0) {
                o.push(sub(Sphere(p + out.unit() * 0.72, 0.95), 0.12));
            }
        };
        if !cfg.fdm {
            for s in [-1.0, 1.0] {
                for (y, z) in [(0.9, 0.9), (0.7, -1.3), (0.9, -3.4), (0.15, -2.4)] {
                    spot(c.p(0.5 * s, 0.5, z), c.dir(s, y, 0.1));
                }
                for (t, y) in [(0.25, 0.5), (0.45, -0.25), (0.65, 0.6)] {
                    spot(j.hip[s].lerp(j.knee[s], t), v(s, y, 0.1));
                    spot(j.sh[s].lerp(j.elbow[s], t), v(0.5 * s, y, 0.6));
                }
            }
        }
        o.extend(det);
        o.extend(teeth(cfg, l.c, l.r, l.s, self.jaw));
        for &[from, d] in &info.eyes {
            let Some(p) = first_hit(&f, from, d, 6.0) else { continue };
            let n = d.unit();
            o.push(sub(Ellipsoid(p + n * 0.08, v(0.5, 0.32, 0.4), basis(n, UP)), 0.1));
            o.push(add(Sphere(p - n * 0.28, 0.33), 0.03));
        }
        for s in [-1.0, 1.0] {
            let hint = l.r * v(0.85 * s, -1.0, 0.1);
            o.extend(hyena_ear_ops(cfg, l.p(1.2 * s, 0.5, 1.05), l.p(1.95 * s, 0.95, 3.35), hint, l.s));
            let (b, k) = (self.ball[s], self.j.ankle[s]);
            legends::toes(cfg, &mut o, b - UP * 0.1, (b - k).with_z(0.0), &[-30.0, -10.0, 10.0, 30.0], 1.55, 0.48, 0.9);
        }
        // bristling mane from the crown to the small of the back
        let line = spline(&[l.p(0.0, 0.5, 0.2), l.p(0.0, 0.9, -0.6), c.p(0.0, 0.5, 2.2), c.p(0.0, 0.5, -0.5), c.p(0.0, 0.4, -3.0)], 5);
        let n = line.len() - 1;
        for i in 0..=n {
            let t = i as f64 / n as f64;
            let along = (line[(i + 1).min(n)] - line[i.saturating_sub(1)]).unit();
            let up = v(0.0, 0.8, 0.6).perp(along);
            let side = along.cross(up);
            let len = crest * (0.55 + 0.9 * (std::f64::consts::PI * (t + 0.12).min(1.0)).sin());
            let row: &[f64] = if i % 2 == 0 { &[-0.35, 0.35] } else { &[-0.6, 0.0, 0.6] };
            for &x in row {
                let out = (up + side * x).unit();
                let Some(p) = first_hit(&f, line[i], out, 6.0) else { continue };
                let tip = p + out * (0.75 * len) + along * (0.75 * len);
                o.push(add(curve(&[p - out * 0.35, p + out * (0.6 * len) + along * (0.15 * len), tip], &[0.52, 0.45, cfg.pick(0.27, 0.5)]), 0.12));
            }
        }
        o
    }

    /// Loincloth before and behind, on a belt of cord. hem: height of its lower edge, before and behind.
    pub fn loincloth(&self, cfg: &Cfg, hem: [f64; 2], seed: u64) -> Vec<Op> {
        let j = &self.j;
        let l = Local(j.pelvis, j.rp, j.s);
        let mut o = Vec::new();
        for (y0, y1, z1, k) in [(-1.9, -3.6, hem[0], 0), (2.3, 3.6, hem[1], 1)] {
            let c = l.p(0.0, y0, 0.4);
            let cloth = Drape::new(c[0], (1.9, 2.5), (c[1], c[1] + y1 - y0), (c[2], at(0.0, 0.0, z1)[2]), cfg.pick(0.8, 1.2), seed + k, (1.9, 0.32, 0.5));
            o.push(add(cloth, 0.15));
        }
        for z in [0.35, 0.95] {
            let belt: Vec<[f64; 3]> = linspace(0.0, 360.0, 31).map(|a| { let (s, c) = a.to_radians().sin_cos(); [3.05 * s, 0.05 - 2.25 * c, z] }).collect();
            o.push(add(l.tube(&belt, &[cfg.pick(0.38, 0.5)]), 0.1));
        }
        o
    }
}

/// Backbone along a line: vertebrae with a spine that points away from `inside`, on a core. r: their radius at the start and at the end.
pub fn backbone(cfg: &Cfg, line: &[V3], r: [f64; 2], inside: V3) -> Vec<Op> {
    let p = spline(line, 10);
    let n = p.len();
    let mut o = vec![add(curve(line, &[cfg.pick(0.62 * r[0], 0.55), cfg.pick((0.62 * r[1]).max(0.34), 0.5)]), 0.05)];
    let mut run = 0.0;
    for i in 1..n - 1 {
        run += (p[i] - p[i - 1]).len();
        let k = r[0] + (r[1] - r[0]) * i as f64 / n as f64;
        if run < 1.75 * k {
            continue;
        }
        run = 0.0;
        let d = (p[i + 1] - p[i - 1]).unit();
        let m = basis(d, p[i] - inside);
        o.push(add(Ellipsoid(p[i], v(k, k, 0.62 * k), m), 0.06));
        let (across, out) = (m.0[0], m.0[1]);
        let t = cfg.pick(0.27, 0.48);
        o.push(add(Cone(p[i] + out * (0.5 * k), p[i] + out * (1.75 * k) + d * (0.5 * k), 0.42 * k.max(0.7), t), 0.08));
        if !cfg.fdm {
            for s in [-1.0, 1.0] {
                o.push(add(Cone(p[i], p[i] + across * (1.45 * s * k) + d * (0.2 * k), 0.36 * k.max(0.7), t), 0.06));
            }
        }
    }
    o
}

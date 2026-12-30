//! Parts of the lean clawed humanoids (gnoll, wererat, werewolf): ropy arms, a raised claw and a gripping one; the ears and teeth of a hyena.
use crate::geom::{basis, frame, linspace, rot, v, M3, V3};
use crate::kits::bandit;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Op, Prim, Sphere};
use crate::Cfg;

/// Long, lean, ropy arm (the bugbear's muscle layout, scaled by s).
pub fn lean_arm_ops(joints: &[V3; 3], s: f64) -> Vec<Op> {
    let [ss, e, w] = *joints;
    let (ua, fa) = (e - ss, w - e);
    let fl_u = fa.perp(ua.unit());
    let fl_f = (-ua).perp(fa.unit());
    let out_f = fa.cross(fl_f).unit();
    vec![
        add(Cone(ss, e, 1.65 * s, 1.3 * s), 0.6),
        add(Sphere(e, 1.3 * s), 0.4),
        add(Cone(e, w, 1.45 * s, 0.88 * s), 0.5),
        add(bandit::seg_ell(ss, e, 0.1, v(1.9, 1.9, 2.1) * s, v(0.0, 0.0, 0.0), v(0.0, -1.0, 0.0)), 0.8), // deltoid cap
        add(bandit::seg_ell(ss, e, 0.55, v(1.2, 1.2, 2.0) * s, fl_u * 0.55 * s, v(0.0, -1.0, 0.0)), 0.5), // biceps
        add(bandit::seg_ell(ss, e, 0.45, v(1.3, 1.3, 2.4) * s, -fl_u * 0.5 * s, v(0.0, -1.0, 0.0)), 0.5), // triceps
        add(Sphere(e - fl_u * 0.9 * s, 0.7 * s), 0.35),                                                   // point of the elbow
        add(bandit::seg_ell(e, w, 0.27, v(1.5, 1.4, 2.0) * s, (out_f * 0.4 + fl_f * 0.3) * s, v(0.0, -1.0, 0.0)), 0.5), // forearm
        add(bandit::seg_ell(e, w, 0.35, v(1.25, 1.2, 1.8) * s, (-out_f * 0.35 + fl_f * 0.1) * s, v(0.0, -1.0, 0.0)), 0.4), // flexors
        add(bandit::seg_ell(e, w, 0.93, v(1.05, 0.8, 0.9) * s, v(0.0, 0.0, 0.0), fl_f), 0.35),            // flattened wrist
    ]
}

/// Raised, threatening clawed hand: palm at c, fingers toward fwd and spread, each finger in three
/// knuckled segments hooking toward the palm side `palm`, a hooked claw at every tip; the thumb swung
/// out to the side. flen scales the finger segment lengths. Returns (body ops, claw ops).
pub fn raised_claw_hand(cfg: &Cfg, c: V3, fwd: V3, palm: V3, s: f64, spread: f64, flen: f64) -> (Vec<Op>, Vec<Op>) {
    let fw = fwd.unit();
    let pn = palm.perp(fw);
    let sd = pn.cross(fw);
    let m = M3([sd, pn, fw]);
    let pp = |q: V3| c + m * q * s;
    let mut body = vec![add(Ellipsoid(pp(v(0.0, 0.0, 0.0)), v(1.0, 0.55, 1.05) * s, m), 0.25 * s)];
    let mut claws = Vec::new();
    for k in 0..4 {
        let x = -0.72 + 0.48 * (k as f64);
        let a = ((-1.5 + k as f64) * 10.0 * spread).to_radians();
        let d = v(a.sin(), 0.0, a.cos());
        let curl = [0.12 + 0.05 * (k as f64 - 1.5).abs(), 0.32, 0.42]; // radians at each joint, toward the palm
        let p = v(x * 0.85, 0.05, 0.8);
        let mut pts = vec![p];
        for (seg, ln) in [(0.95 - 0.1 * (k as f64 - 1.5).abs()) * flen, 0.68 * flen, 0.5 * flen].into_iter().enumerate() {
            let ang: f64 = curl[..seg + 1].iter().sum();
            let dd = d * ang.cos() + v(0.0, ang.sin(), 0.0); // local +Y is the palm side
            pts.push(pts[seg] + dd * ln);
        }
        let fr = cfg.pick(1.0, 1.15);
        let r = [0.4, 0.37, 0.34, 0.32].map(|r| cfg.r_feature(r * s) * fr);
        body.push(add(Sphere(pp(pts[0]) - pn * 0.08 * s, r[0] * 1.1), 0.14 * s)); // knuckle
        for i in 0..3 {
            body.push(add(Cone(pp(pts[i]), pp(pts[i + 1]), r[i], r[i + 1] * 0.92), 0.1 * s));
            // joint: a slight dorsal bump, not a bead
            if i > 0 {
                body.push(add(Sphere(pp(pts[i]) - pn * 0.06 * s, r[i]), 0.08 * s));
            }
        }
        let tg = (pp(pts[3]) - pp(pts[2])).unit();
        let c1 = pp(pts[3]) + tg * 0.3 * s;
        let hook = (tg + pn * 0.9).unit();
        claws.push(add(Cone(pp(pts[3]) - tg * 0.05, c1, cfg.r_feature(0.33 * s), cfg.r_feature(0.31 * s)), 0.04));
        claws.push(add(Cone(c1, c1 + hook * 0.32 * s, cfg.r_feature(0.31 * s), cfg.r_feature(0.27)), 0.04));
    }
    let th0 = v(-0.95, 0.2, -0.1); // thumb, swung out and forward
    let th1 = th0 + v(-0.55, 0.45, 0.75);
    let th2 = th1 + v(-0.05, 0.45, 0.45);
    body.push(add(Cone(pp(th0), pp(th1), cfg.r_feature(0.42 * s), cfg.r_feature(0.36 * s)), 0.12 * s));
    body.push(add(Sphere(pp(th1), cfg.r_feature(0.38 * s)), 0.06 * s));
    body.push(add(Cone(pp(th1), pp(th2), cfg.r_feature(0.36 * s), cfg.r_feature(0.3 * s)), 0.08 * s));
    let tg = (pp(th2) - pp(th1)).unit();
    claws.push(add(Cone(pp(th2), pp(th2) + (tg + pn * 0.7).unit() * 0.45 * s, cfg.r_feature(0.3 * s), cfg.tip(0.17)), 0.04));
    // tendons on the back of the hand
    for x in [-0.55, 0.0, 0.55] {
        body.push(add(rod(pp(v(x * 0.8, -0.42, -0.5)), pp(v(x, -0.4, 0.6)), cfg.r_feature(0.16 * s)), 0.15 * s));
    }
    (body, claws)
}

/// Clawed hand closed round a haft of radius rh at c (back of the hand toward `out`): a flat
/// back of the hand with a knuckle ridge, four tapered three-segment fingers (index thickest, little
/// finger smallest and shortest) curled round the haft, a two-segment thumb locked over the index
/// finger at the `thumb_end` (+1 / -1 along axis) end, and a short hooked claw at every tip.
/// Returns (ops, claw ops).
pub fn grip_hand(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, thumb_end: f64) -> (Vec<Op>, Vec<Op>) {
    let (u, vv, w) = frame(axis, out);
    let m = M3([u, vv, w]);
    let rf0 = cfg.pick(0.42, 0.52);
    let mut ops = vec![
        add(Ellipsoid(c + vv * (rh + 0.7) + u * 0.1 + w * thumb_end * 0.2, v(1.1, 0.6, 1.5), m), 0.35), // back of the hand
        add(Ellipsoid(c + vv * (rh + 0.25) + u * (rh + 0.3) - w * thumb_end * 0.5, v(0.6, 0.6, 1.1), m), 0.35), // heel of the palm
    ];
    let mut claws = Vec::new();
    let tz = thumb_end;
    // fingers slant across the haft
    let ring = |z: f64, a: f64, r: f64| c + w * (z - tz * 0.16 * a) + (vv * a.cos() + u * a.sin()) * r;
    for (zf, sc, a_end) in [(1.28, 1.0, 228.0), (0.42, 0.98, 232.0), (-0.42, 0.93, 228.0), (-1.2, 0.82, 218.0)] {
        let z = tz * zf;
        let rf = rf0 * sc;
        let rr = rh + rf * 0.92;
        let [a0, j1, j2, ae] = [-30.0, 62.0, 142.0, a_end].map(f64::to_radians);
        ops.push(add(Sphere(ring(z, a0, rr + 0.18), rf * 1.08), 0.2)); // knuckle
        let segs = [(a0, j1, rf, rf * 0.96), (j1, j2, rf * 0.96, rf * 0.9), (j2, ae, rf * 0.9, rf * 0.84)];
        for (p, q, r0, r1) in segs {
            ops.push(add(Cone(ring(z, p, rr), ring(z, q, rr), r0, r1), 0.1));
        }
        // joint: a slight bump on the outside of the bend
        for (q, r) in [(j1, rf * 0.96), (j2, rf * 0.9)] {
            ops.push(add(Sphere(ring(z, q, rr + 0.06), r), 0.1));
        }
        let tp = ring(z, ae, rr);
        let tg = vv * -ae.sin() + u * ae.cos();
        let inward = -(vv * ae.cos() + u * ae.sin());
        let p1 = tp + tg * 0.4 * sc + inward * 0.05;
        claws.push(add(Cone(tp - tg * 0.1, p1, cfg.r_feature(0.29 * sc), cfg.r_feature(0.24)), 0.05));
        claws.push(add(Cone(p1, p1 + (tg * 0.3 + inward * 0.3) * sc, cfg.r_feature(0.24), cfg.tip(0.14)), 0.04));
    }
    // knuckle ridge
    ops.push(add(Ellipsoid(ring(0.0, f64::to_radians(-25.0), rh + rf0 + 0.2), v(0.45, 0.4, 1.9), m), 0.2));
    // thumb: wraps the other way round the haft, over the index finger's middle joint
    let tring = |z: f64, a: f64, r: f64| c + w * z + (vv * a.cos() + u * a.sin()) * r;
    let t0 = tring(tz * 1.45, f64::to_radians(-50.0), rh + 0.7);
    let t1 = tring(tz * 1.4, f64::to_radians(-100.0), rh + 0.55);
    let t2 = tring(tz * 0.75, f64::to_radians(-140.0), rh + 0.6);
    ops.push(add(Cone(t0, t1, 0.5, 0.43), 0.15));
    ops.push(add(Sphere(t1 + (t1 - c) * 0.03, 0.43), 0.08));
    ops.push(add(Cone(t1, t2, 0.43, 0.36), 0.1));
    ops.push(add(Ellipsoid(tring(tz * 1.1, f64::to_radians(-40.0), rh + 0.5), v(0.55, 0.5, 0.8), m), 0.3)); // thenar pad
    let tgt = (t2 - t1).unit();
    claws.push(add(Cone(t2, t2 + tgt * 0.4 - (t2 - c - w * (t2 - c).dot(w)).unit() * 0.15, cfg.r_feature(0.27), cfg.tip(0.12)), 0.05));
    (ops, claws)
}

/// Large, rounded, upright hyena ear from its root b0 toward tip, the bowl opening toward n_hint:
/// a thin cupped blade with a round top (broadest above the middle), a rolled rim, a thickened base
/// folding into the skull, an inner ridge (antihelix) and a tragus at the root of the bowl. Added
/// after the fur pass so the rim stays crisp.
pub fn hyena_ear_ops(cfg: &Cfg, b0: V3, tip: V3, n_hint: V3, s: f64) -> Vec<Op> {
    let e = (tip - b0).unit();
    let ll = (tip - b0).len();
    let n = n_hint.perp(e);
    let sd = n.cross(e);
    let mm = M3([sd, n, e]);
    let t = cfg.pick(0.68, 1.15);
    let c = b0 + e * 0.52 * ll;
    let (wo, ho) = (0.44 * ll * s, 0.52 * ll);
    let dp = 0.3 * wo;
    let cup = EarCup { c, m: mm, wo, ho, dp, t };
    // base
    let mut ops = vec![
        add(Ellipsoid(b0 + e * 0.08 * ll - n * (dp + 0.1), v(0.62 * s, 0.38 * s, 0.3 * ll), mm), 0.3),
        add(cup.clone(), 0.25),
    ];
    let loc = |x: f64, z: f64, off: f64| c + mm * v(x, cup.mid(x, z) + off, z);
    if !cfg.fdm {
        // hair lines fanning up the back of the ear from its root
        for a in [-48.0_f64, -24.0, 0.0, 24.0, 48.0].into_iter().map(f64::to_radians).collect::<Vec<_>>() {
            let (q0, q1) = ([-0.15 * a.sin() * wo, -0.55 * ho], [0.78 * a.sin() * wo, -0.55 * ho + 1.3 * ho * a.cos() * 0.95]);
            let pts = linspace(0.0, 1.0, 5)
                .map(|k| loc(q0[0] + (q1[0] - q0[0]) * k, q0[1] + (q1[1] - q0[1]) * k, -t / 2.0))
                .collect::<Vec<_>>();
            for (p0, p1) in pts.windows(2).map(|w| (w[0], w[1])) {
                ops.push(sub(Cone(p0, p1, 0.07, 0.07), 0.03));
            }
        }
    }
    // inner ridge
    ops.push(add(
        Ellipsoid(b0 + e * 0.38 * ll - n * dp * 0.55 - sd * 0.12 * ll, v(0.24, 0.22, 0.3 * ll) * s, basis(e + sd * 0.25, n)),
        0.1,
    ));
    ops.push(add(Sphere(b0 + e * 0.2 * ll - n * dp * 0.4 + sd * 0.25 * ll, 0.3 * s), 0.1)); // tragus
    ops
}

/// Thin cupped ear blade of thickness t in an elliptical outline (half width wo, half height ho): a flat middle whose side
/// edges curl forward. Concave toward the frame's second column; c: center of the outline; m: columns (across, bowl opening, up
/// the ear); dp: depth of the bowl.
#[derive(Clone)]
struct EarCup {
    c: V3,
    m: M3,
    wo: f64,
    ho: f64,
    dp: f64,
    t: f64,
}

impl EarCup {
    /// Local y of the middle of the blade.
    fn mid(&self, x: f64, z: f64) -> f64 {
        -self.dp * (1.0 - (x / self.wo).powi(4)) * (1.0 - 0.3 * (z / self.ho).powi(2))
    }
}

impl Prim for EarCup {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.wo.max(self.ho) + self.t + self.dp);
        (self.c - r, self.c + r)
    }
    fn at(&self, p: V3) -> f64 {
        let V3([x, y, z]) = self.m.inv(p - self.c);
        let (u, w) = (x / self.wo, z / self.ho);
        let (cu, cw) = (1.0 - u.powi(4), 1.0 - 0.3 * w * w);
        let (gx, gz) = (4.0 * self.dp * u.powi(3) * cw / self.wo, 0.6 * self.dp * cu * w / self.ho);
        let face = (y - self.mid(x, z)).abs() / (1.0 + gx * gx + gz * gz).sqrt();
        let rim = (u.hypot(w) - 1.0) * self.wo.min(self.ho) + self.t / 2.0;
        face.max(0.0).hypot(rim.max(0.0)) + face.max(rim).min(0.0) - self.t / 2.0
    }
}

/// Robust, blunt bone-crusher teeth over the slender ones of `canine::head_ops` (same roots, for a muzzle mass factor of 1.2), and a
/// thick tongue. hc, h_r, s, jo: center, turn, scale and open jaw of that head.
pub fn teeth(cfg: &Cfg, hc: V3, h_r: M3, s: f64, jo: f64) -> Vec<Op> {
    let hp = |q: V3| hc + h_r * q * s;
    let mut ops = Vec::new();
    let jp = |q: V3| hp(v(0.0, -1.0, -0.9) + rot(jo, 0.0, 0.0) * (q - v(0.0, -1.0, -0.9)));
    let mh = 1.2;
    for sx in [-1.0, 1.0] {
        ops.push(add(
            Cone(hp(v(sx * 0.56 * mh, -4.15, -0.9)), hp(v(sx * 0.5 * mh, -4.28, -1.7)), cfg.r_feature(0.42), cfg.r_feature(0.3)),
            0.05,
        ));
        ops.push(add(
            Cone(jp(v(sx * 0.44 * mh, -4.0, -1.05)), jp(v(sx * 0.42 * mh, -3.85, -0.4)), cfg.r_feature(0.41), cfg.r_feature(0.3)),
            0.05,
        ));
        for k in 0..3 {
            let yk = -3.55 + 0.45 * k as f64;
            ops.push(add(
                Cone(
                    hp(v(sx * 0.72 * mh, yk, -0.92)),
                    hp(v(sx * 0.72 * mh, yk + 0.05, -1.3)),
                    cfg.r_feature(0.4),
                    cfg.r_feature(0.36),
                ),
                0.05,
            ));
            ops.push(add(
                Cone(
                    jp(v(sx * 0.58 * mh, yk + 0.1, -1.05)),
                    jp(v(sx * 0.58 * mh, yk + 0.1, -0.72)),
                    cfg.r_feature(0.4),
                    cfg.r_feature(0.36),
                ),
                0.05,
            ));
        }
    }
    for k in 0..6 {
        // incisors
        let x = (-0.45 + 0.18 * k as f64) * mh;
        ops.push(add(Sphere(hp(v(x, -4.82 + 0.06 * (k as f64 - 2.5).abs(), -0.98)), cfg.r_feature(0.36)), 0.05));
        ops.push(add(Sphere(jp(v(x * 0.85, -4.55 + 0.05 * (k as f64 - 2.5).abs(), -0.98)), cfg.r_feature(0.35)), 0.05));
    }
    // tongue, low in the jaw
    ops.push(add(Ellipsoid(jp(v(0.0, -2.9, -1.38)), v(0.44 * mh, 1.3, 0.24) * s, h_r * rot(jo, 0.0, 0.0)), 0.12));
    ops.push(sub(Cone(jp(v(0.0, -3.9, -1.08)), jp(v(0.0, -2.4, -1.05)), 0.1, 0.1), 0.05)); // its median groove
    ops
}

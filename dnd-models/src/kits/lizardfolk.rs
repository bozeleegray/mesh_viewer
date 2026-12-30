//! Lizardfolk of the Lizardfolk, Geomancer and Sovereign (#1064): body, limbs, tail, regional scales, crest, clawed grip, loincloth and
//! necklace, in any stance.
use crate::Cfg;
use crate::geom::{M3, Pair, UP, V3, basis, frame, interp, rot, smoothstep, v};
use crate::kits::common::{arange, arclen, nearest};
use crate::kits::kobold::capsule_w;
use crate::kits::lizard::{self, Granules, Scute};
use crate::kits::undead::spline;
use crate::kits::{biped, ghoul};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Sphere, add};
use std::f64::consts::PI;

/// Ends and radius.
type Cap = (V3, V3, f64);

fn perp(vv: V3, e: V3) -> V3 {
    let vv = vv;
    (vv - e * vv.dot(e)).unit()
}

/// Rodrigues rotation of v about the unit axis ax by deg.
fn rot_axis(vv: V3, ax: V3, deg: f64) -> V3 {
    let t = deg.to_radians();
    let vv = vv;
    vv * t.cos() + ax.cross(vv) * t.sin() + ax * ax.dot(vv) * (1.0 - t.cos())
}

/// Look of the scutes of `grid`: `grooves`: widths (fractions of the cell) of the transverse and the longitudinal grooves;
/// `u_depth`: depth of the longitudinal grooves relative to the transverse ones (the corners round off in proportion);
/// `shingle` raises each scute toward its hind edge so it overlaps the next row; `keel` adds a median ridge rising toward the
/// hind edge; every scute differs a little in height (`vary`); `oval`: how far the tiles turn into domed osteoderms.
#[derive(Clone, Copy)]
struct Grid {
    amp: f64,
    grooves: (f64, f64),
    u_depth: f64,
    shingle: f64,
    keel: f64,
    vary: f64,
    salt: f64,
    oval: f64,
}

/// Height of scutes in rows (increasing tailward) and aligned columns, both in cell units.
fn grid(row: f64, col: f64, g: Grid) -> f64 {
    let (iv, iu) = (row.floor(), col.floor());
    let (cv, cu) = (2.0 * (row - iv) - 1.0, 2.0 * (col - iu) - 1.0); // -1..1 across the cell
    let hs = (iv * 12.9898 + iu * 78.233 + g.salt * 3.7).sin() * 43758.5453;
    let hs = hs - hs.floor();
    let sv = smoothstep(1.0, 1.0 - 2.0 * g.grooves.0, cv.abs());
    let su = smoothstep(1.0, 1.0 - 2.0 * g.grooves.1, cu.abs());
    let corner = smoothstep(1.0, 0.82, (cu.powi(4) + cv.powi(4)).powf(0.25));
    let mut plate = sv * (1.0 - g.u_depth * (1.0 - su)) * (1.0 - g.u_depth * (1.0 - corner));
    if g.oval != 0.0 {
        // oval, domed scutes (osteoderms) instead of flat tiles
        let e = (cu * cu + cv * cv * 0.8).sqrt();
        plate = plate * (1.0 - g.oval) + g.oval * (1.0 - e.powf(2.5)).clamp(0.0, 1.0).powf(0.6);
    }
    let var = 1.0 + g.vary * (hs - 0.5) * 2.0;
    let keel = g.keel * (-(cu / 0.34).powi(2)).exp() * (0.3 + 0.35 * (cv + 1.0)) * var;
    plate * (g.amp * var + g.shingle * 0.5 * (cv + 1.0) + keel) - 0.55 * g.amp
}

/// Body axis from the back of the head down the neck and torso to the tail tip, with a frame at every sample (tangent
/// toward the tail, dorsal, lateral), the arc length s, the body radius r and a row coordinate (arc length over the local
/// scute pitch), so scales can be laid in rows and columns that follow the body curve.
struct Spine {
    p: Vec<V3>,
    axes: Vec<M3>,
    s: Vec<f64>,
    r: Vec<f64>,
    pitch: Vec<f64>,
    row: Vec<f64>,
    s_root: f64,
    s_neck: f64,
}

/// Arc length, angle from the dorsal line, distance from the axis, row and body radius of a point.
struct OnSpine {
    s: f64,
    th: f64,
    r: f64,
    row: f64,
    body: f64,
}

impl Spine {
    fn new(ctrl: &[V3], n_tail: usize, r: impl Fn(f64, f64) -> f64, back: V3, pitch: impl Fn(f64, f64, f64) -> f64) -> Spine {
        let mut p = spline(ctrl, 14);
        p.dedup_by(|b, a| (*b - *a).len() <= 1e-6);
        let s = arclen(&p);
        let last = p.len() - 1;
        let s_root = s[nearest(&p, ctrl[ctrl.len() - n_tail]).0];
        // dorsal: the torso's back on the neck and trunk, turning to straight up along the tail
        let axes = (0..=last).map(|i| {
            let t = (p[(i + 1).min(last)] - p[i.saturating_sub(1)]).unit();
            let w = smoothstep(s_root - 1.0, s_root + 2.5, s[i]);
            let hint = back * (1.0 - w) + UP * w;
            let d = (hint - t * hint.dot(t)).unit();
            M3([t, d, t.cross(d)])
        });
        let axes = axes.collect();
        let r: Vec<f64> = s.iter().map(|&s| r(s, s_root)).collect();
        let pitch: Vec<f64> = s.iter().zip(&r).map(|(&s, &r)| pitch(s, s_root, r)).collect();
        let mut row = vec![0.0];
        for i in 1..=last {
            row.push(row[i - 1] + (s[i] - s[i - 1]) / (0.5 * (pitch[i] + pitch[i - 1])));
        }
        Spine { p, axes, s, r, pitch, row, s_root, s_neck: 0.0 }
    }
    fn s_of(&self, p: V3) -> f64 {
        self.s[nearest(&self.p, p).0]
    }
    /// First sample at or after the arc length s.
    fn sample(&self, s: f64) -> usize {
        self.s.partition_point(|&q| q < s)
    }
    fn at(&self, p: V3) -> OnSpine {
        let i = nearest(&self.p, p).0;
        let V3([a, up, side]) = self.axes[i].inv(p - self.p[i]);
        let row = self.row[i] + a / self.pitch[i];
        OnSpine { s: self.s[i] + a, th: side.atan2(up), r: up.hypot(side), row, body: self.r[i] }
    }
}

/// Regional scalation. On the trunk, in the spine's row / column frame: big keeled osteoderms in
/// paired rows down the neck and back (smaller on the neck), continuing as ringed whorls of
/// rectangular scales round the tail, keeled on top; broad transverse belly scutes in rows following
/// the body curve on the belly and chest, smaller ones on the throat; small granules on the flanks
/// with scattered enlarged keeled tubercles. Limbs: granules with a few tubercles. Head, hands, feet
/// and the tail tip: fine granules.
fn scale_pass(cfg: &Cfg, f: &mut Field, sp: &Spine, limbs: &[Cap], head: &[Cap], fine_caps: &[Cap], seed: u64) {
    let (sp_g, sp_f, sp_t) = (cfg.pick(0.5, 0.85), cfg.pick(0.42, 0.8), cfg.pick(1.25, 1.6));
    let granules = Granules::new(f, sp_g, 0.38, 0.62, 0.5, seed + 1);
    let small = Granules::new(f, sp_f, 0.38, 0.62, 0.5, seed + 2);
    let tubercles = Granules::new(f, sp_t, 0.3, 0.42, 0.7, seed + 3);
    let grid_of =
        |amp, grooves, u_depth, shingle, keel, vary, salt, oval| Grid { amp, grooves, u_depth, shingle, keel, vary, salt, oval };
    let amp = cfg.pick(0.1, 0.15);
    let back = grid_of(amp, (0.16, 0.16), 1.0, 0.03, cfg.pick(0.13, 0.16), 0.35, 1.0, 0.85);
    let tail = grid_of(amp, (0.15, 0.13), 0.8, 0.035, cfg.pick(0.1, 0.13), 0.25, 2.0, 0.0);
    let belly = grid_of(amp, (0.13, 0.1), 0.5, cfg.pick(0.06, 0.07), 0.0, 0.15, 3.0, 0.0);
    let throat = grid_of(cfg.pick(0.08, 0.13), (0.16, 0.16), 1.0, 0.0, 0.0, 0.3, 4.0, 0.5);
    f.ripple(0.45, |x| {
        let c = sp.at(x);
        let wf = capsule_w(x, fine_caps);
        let w_tr = (1.0 - capsule_w(x, limbs)) * (1.0 - capsule_w(x, head));
        // granules and tubercles (everywhere; the trunk patterns blend over them)
        let gran = 0.075 * granules.at(x, 0.25).0 - 0.04;
        let fine = 0.055 * small.at(x, 0.25).0 - 0.03;
        let (dome, off) = tubercles.dome(x);
        // a third of the sites carry one
        let pick = (x - off).dot(v(12.9898, 78.233, 37.719)).sin() * 43758.5453;
        let tub = if pick - pick.floor() < 0.32 { dome * 0.11 * (1.0 + 0.4 * (-(off[2] / 0.12).powi(2)).exp()) } else { 0.0 };
        let h_gran = gran * (1.0 - wf) + fine * wf + tub * (1.0 - wf) * (0.55 + 0.45 * w_tr);
        if w_tr <= 0.0 {
            return -h_gran;
        }
        // trunk regions; arcs from the dorsal and the ventral midline
        let (a_d, a_v) = (c.th * c.r, c.th.signum() * (PI - c.th.abs()) * c.r);
        let on_neck = 1.0 - smoothstep(sp.s_neck - 0.6, sp.s_neck + 0.6, c.s);
        let on_tail = smoothstep(sp.s_root - 0.4, sp.s_root + 0.9, c.s);
        // dorsal osteoderms: rows along the axis, columns paired either side of the midline, fewer on the neck
        let h_back = grid(c.row, a_d / ((0.42 * c.r).clamp(0.62, 1.05) * cfg.pick(1.0, 1.25)), back);
        let hb = 1.05 + 1.35 * (1.0 - on_neck);
        let w_back = smoothstep(hb + 0.7, hb - 0.1, a_d.abs()) * (1.0 - on_tail);
        // tail whorls: rings of rectangular scales all round, keeled on top, fading into granules at the tip
        let keel = tail.keel * smoothstep(1.6, 0.6, c.th.abs());
        let h_tail = grid(c.row, c.th / (2.0 * PI) * cfg.pick(14.0, 10.0), Grid { keel, ..tail });
        let w_tail = on_tail * smoothstep(cfg.pick(0.75, 1.05), cfg.pick(1.05, 1.4), c.body);
        // belly and throat scutes: broad, transverse, shingled rows with faint longitudinal divisions
        let neck = on_neck > 0.5;
        let (pv, pu) = if neck { (cfg.pick(0.44, 0.8), cfg.pick(0.5, 0.9)) } else { (cfg.pick(0.8, 1.05), cfg.pick(1.0, 1.25)) };
        let (row, col) = (c.s / pv, a_v / pu);
        let h_belly = grid(row, col, throat) * on_neck + grid(row, col, belly) * (1.0 - on_neck);
        let half = if neck { 1.25 } else { 1.9 };
        let w_belly = smoothstep(half + 0.5, half - 0.2, a_v.abs()) * (1.0 - on_tail) * smoothstep(-0.2, 0.6, c.s);
        let w_back = w_back.min(1.0 - w_belly);
        let h_trunk = h_back * w_back + h_belly * w_belly + h_gran * (1.0 - w_back - w_belly);
        let h_trunk = h_tail * w_tail + h_trunk * (1.0 - w_tail);
        -(h_trunk * w_tr + h_gran * (1.0 - w_tr))
    });
}

fn seg(cfg: &Cfg, a: V3, b: V3, front: V3, prof: &[[f64; 4]], k: f64) -> Op {
    add(ghoul::seg(cfg, a, b, front, prof, None), k)
}

/// Muscular reptile leg as swept elliptical sections: a heavy thigh, the knee, a calf bulging
/// behind the shin, a slim ankle.
pub fn leg_ops(cfg: &Cfg, [hip, knee, ank]: [V3; 3], sx: f64) -> Vec<Op> {
    let fr = v(0.15 * sx, -1.0, 0.0);
    let mut ops = vec![
        seg(
            cfg,
            hip,
            knee,
            fr,
            &[
                [0.0, 2.0, 2.05, 0.1],
                [0.22, 2.15, 2.25, 0.15],
                [0.55, 1.85, 1.95, 0.1],
                [0.85, 1.35, 1.35, 0.05],
                [1.0, 1.15, 1.18, 0.05],
            ],
            0.75,
        ),
        seg(
            cfg,
            knee,
            ank,
            -fr * 0.2 + v(0.0, -1.0, 0.0),
            &[
                [0.0, 1.12, 1.15, 0.0],
                [0.18, 1.2, 1.35, -0.25],
                [0.45, 1.05, 1.15, -0.2],
                [0.8, 0.78, 0.8, -0.03],
                [1.0, 0.75, 0.78, 0.0],
            ],
            0.35,
        ),
    ];
    // knee: a blunt cap in front; the outer thigh muscle bulging over it
    let mut kf = (knee - hip).cross(fr).cross(knee - hip).unit();
    if kf.dot(fr) < 0.0 {
        kf = -kf;
    }
    ops.push(add(Ellipsoid(knee + kf * 0.55, v(0.75, 0.55, 0.8), basis(ank - hip, kf)), 0.35));
    ops.push(add(
        Ellipsoid((hip + (knee - hip) * 0.55) + v(sx * 0.7, 0.2, 0.0), v(0.9, 1.3, 2.0), basis(knee - hip, v(sx, 0.0, 0.0))),
        0.6,
    ));
    ops
}

/// Arm as swept elliptical sections: a deltoid-capped upper arm, a forearm swelling below the elbow
/// and slimming to the wrist.
pub fn arm_ops(cfg: &Cfg, [sh, el, wr]: [V3; 3], front: V3) -> Vec<Op> {
    let mut ops = vec![
        seg(
            cfg,
            sh,
            el,
            front,
            &[[0.0, 1.45, 1.4, 0.0], [0.25, 1.35, 1.38, 0.08], [0.6, 1.1, 1.2, 0.1], [1.0, 0.85, 0.85, 0.0]],
            0.6,
        ),
        seg(
            cfg,
            el,
            wr,
            front,
            &[[0.0, 0.88, 0.88, 0.0], [0.25, 1.02, 0.98, 0.05], [0.6, 0.82, 0.76, 0.02], [1.0, 0.62, 0.52, 0.0]],
            0.35,
        ),
    ];
    ops.push(add(Ellipsoid(el - bend(sh, el, wr) * -0.25, v(0.6, 0.6, 0.7), basis(wr - sh, front)), 0.35)); // elbow
    ops
}

fn bend(a: V3, j: V3, b: V3) -> V3 {
    (j - (a + b) * 0.5).unit()
}

/// Knuckled toe or finger lying along d: tapering phalanges as swept sections, a transverse scute
/// across the top of each, and a curved, tapering talon. Returns (body ops, post ops).
fn toe_ops(cfg: &Cfg, base: V3, d: V3, up: V3, lens: &[f64], r: f64, talon: f64) -> [Vec<Op>; 2] {
    let mut p = base;
    let d = d.unit();
    let side = d.cross(up).unit();
    let (mut body, mut post) = (Vec::new(), Vec::new());
    let tilts = [0.18, -0.05, -0.16];
    for (i, ll) in lens.iter().copied().enumerate() {
        let dd = (d + up * tilts[i.min(2)]).unit();
        let q = p + dd * ll;
        let rr = r * (1.0 - 0.13 * i as f64);
        body.push(seg(
            cfg,
            p,
            q,
            up,
            &[[0.0, rr * 1.12, rr * 1.02, 0.03], [0.5, rr * 0.9, rr * 0.82, 0.0], [1.0, rr * 1.0, rr * 0.92, 0.02]],
            0.08,
        ));
        let uu = perp(up, dd);
        post.push(add(
            Ellipsoid(
                p + (q - p) * 0.55 + uu * rr * 0.7,
                v(rr * 0.98, cfg.pick(0.16, 0.3), ll * 0.4),
                M3([uu.cross(dd), uu, dd]),
            ),
            0.06,
        ));
        p = q;
    }
    // talon: a keratin hook curving down, flattened a little, tapering to a point
    let mut dt = (d + up * -0.1).unit();
    let mut pts = vec![p];
    for i in 0..4 {
        dt = rot_axis(dt, side, -(14.0 + 6.0 * i as f64)).unit();
        pts.push(pts[pts.len() - 1] + dt * talon / 4.0);
    }
    let r0 = cfg.r_feature(r * 0.78);
    for i in 0..4 {
        let ra = r0 + (cfg.tip(0.07) - r0) * (i as f64 / 4.0).powf(1.6);
        let rb = r0 + (cfg.tip(0.07) - r0) * ((i as f64 + 1.0) / 4.0).powf(1.6);
        post.push(add(Cone(pts[i], pts[i + 1], ra, rb), if i == 0 { 0.05 } else { 0.0 }));
    }
    [body, post]
}

/// Plantigrade reptile foot: heel pad, long sole, four splayed knuckled toes with scutes over every
/// joint and curved talons, transverse scutes over the instep, a dewclaw. Returns (body, post ops).
pub fn foot_ops(cfg: &Cfg, ankle: V3, fwd: V3, ground: f64, s: f64) -> [Vec<Op>; 2] {
    let fw = v(fwd[0], fwd[1], 0.0).unit();
    let sd = fw.cross(v(0.0, 0.0, 1.0));
    let up = v(0.0, 0.0, 1.0);
    let a = ankle;
    let g = ground;
    let mm = basis(up, fw);
    let mut body = vec![
        add(Ellipsoid(v(a[0], a[1], g + 0.72) - fw * 0.1, v(1.15, 1.7, 0.78) * s, mm), 0.6),
        add(Ellipsoid(v(a[0], a[1], g + 0.55) + fw * 1.5 * s, v(1.3, 1.25, 0.55) * s, mm), 0.45),
    ];
    let mut post = Vec::new();
    let ball = v(a[0], a[1], g) + fw * 2.0 * s;
    let r = cfg.pick(0.4, 0.5) * s;
    for x in [-0.75_f64, -0.25, 0.25, 0.75] {
        let dv = (fw + sd * x * 0.5).unit();
        let ln = (1.0 - 0.18 * x.abs() - (if x < -0.5 { 0.08 } else { 0.0 })) * s;
        let st = ball + sd * x * 0.62 * s + up * (r * 0.95) - dv * 0.3;
        let [b, p] = toe_ops(cfg, st, dv, up, &[ln * 0.75, ln * 0.6, ln * 0.45], r, 0.85 * s);
        body.extend(b);
        post.extend(p);
    }
    // transverse scutes over the instep: broad plates in a row from the toes back toward the ankle
    for j in 0..4 {
        let t = 1.6 - 0.45 * j as f64;
        let c0 = v(a[0], a[1], g) + fw * t * s;
        let q = c0 + up * (1.02 + 0.4 * (1.6 - t) / 1.6);
        post.push(add(
            Cuboid(
                q,
                v((0.8 - 0.04 * j as f64) * s, 0.26, cfg.pick(0.12, 0.22)),
                cfg.pick(0.1, 0.2),
                basis((up * 0.9 + fw * 0.45).unit(), fw),
            ),
            0.08,
        ));
    }
    let dw = v(a[0], a[1], g + 0.95) - sd * 0.95 * s + fw * 0.35;
    post.push(add(Cone(dw, dw - sd * 0.45 + fw * 0.2 + v(0.0, 0.0, -0.35), cfg.r_feature(0.25), cfg.tip(0.08)), 0.05));
    [body, post]
}

/// Scaly clawed hand closed round a haft of radius rh at c, the back of the hand toward `out`: a
/// flat back with tendon ridges, four knuckled fingers (tapering swept phalanges, index thickest,
/// little finger shortest) curled round the haft and slanting across it, a transverse scute over every
/// phalanx, a curved talon hooking into the wood at each tip, and a two-jointed thumb locked over the
/// index finger. turn: -1 lets the fingers go round the other way. Returns (body ops, post ops).
pub fn club_grip(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, turn: f64) -> [Vec<Op>; 2] {
    let c = c;
    let (u, vv, w) = frame(axis, out);
    let u = u * turn;
    let rf0 = cfg.pick(0.36, 0.5);
    let mm = M3([u, vv, w]);
    let ring = |z: f64, a: f64, r: f64| c + w * z + (vv * a.cos() + u * a.sin()) * r;
    let radial = |a: f64| vv * a.cos() + u * a.sin();
    // back of the hand heel of the palm
    let mut body = vec![
        add(Ellipsoid(c + vv * (rh + 0.5) + w * 0.15, v(0.78, 0.36, 1.25), mm), 0.22),
        add(Ellipsoid(c + vv * (rh + 0.2) + u * (rh + 0.2) - w * 0.45, v(0.42, 0.42, 0.9), mm), 0.22),
    ];
    for zt in [-0.75, -0.25, 0.25, 0.75] {
        // metacarpal tendons fanning over the back of the hand to the knuckles
        body.push(add(
            Cone(
                c + vv * (rh + 0.72) + w * (0.25 * zt - 0.6) - u * 0.25,
                c + vv * (rh + 0.62) + w * (zt * 1.05 + 0.25) - u * 0.55,
                cfg.pick(0.14, 0.4),
                cfg.pick(0.14, 0.4),
            ),
            0.12,
        ));
    }
    let mut post = Vec::new();
    for (zf, sc, a_end) in [(1.15, 1.0, 230.0), (0.38, 0.98, 236.0), (-0.38, 0.94, 232.0), (-1.1, 0.84, 222.0)] {
        let rf = rf0 * sc;
        let rr = rh + rf * 0.95;
        let js = [-35.0_f64, 55.0, 140.0, a_end].into_iter().map(|x| x.to_radians()).collect::<Vec<_>>();
        let sl = |a: f64| zf - 0.12 * (a - js[0]); // fingers slant a little across the haft
        let pts = js
            .iter()
            .copied()
            .enumerate()
            .map(|(i, a)| ring(sl(a), a, rr + (if i == 0 { 0.12 } else { 0.0 })))
            .collect::<Vec<_>>();
        for i in 0..3 {
            let r0 = rf * (1.0 - 0.1 * i as f64);
            let am = 0.5 * (js[i] + js[i + 1]);
            body.push(seg(
                cfg,
                pts[i],
                pts[i + 1],
                radial(am),
                &[[0.0, r0 * 1.12, r0 * 1.05, 0.03], [0.5, r0 * 0.9, r0 * 0.82, 0.0], [1.0, r0 * 1.0, r0 * 0.94, 0.03]],
                0.08,
            ));
            let ax_p = (pts[i + 1] - pts[i]).unit();
            let dv = perp(radial(am), ax_p);
            post.push(add(
                Ellipsoid(
                    pts[i] + (pts[i + 1] - pts[i]) * 0.5 + dv * r0 * 0.72,
                    v(r0 * 0.95, cfg.pick(0.14, 0.28), (pts[i + 1] - pts[i]).len() * 0.36),
                    M3([dv.cross(ax_p), dv, ax_p]),
                ),
                0.05,
            ));
        }
        // knuckle: a low boss over the first joint, not a ball
        body.push(add(Ellipsoid(pts[0] + radial(js[0]) * rf * 0.35, v(rf * 1.0, rf * 0.75, rf * 1.0), mm), 0.12));
        // talon: hooks on round the haft and digs in
        let tp = pts[pts.len() - 1];
        let tg = (vv * -js[js.len() - 1].sin() + u * js[js.len() - 1].cos() - w * 0.12).unit();
        let inward = -radial(js[js.len() - 1]);
        let mut q = vec![tp];
        let mut dt = tg;
        for _ in 0..3 {
            dt = (dt + inward * 0.35).unit();
            q.push(q[q.len() - 1] + dt * 0.28 * sc);
        }
        let rt0 = cfg.r_feature(rf * 0.75);
        for i in 0..3 {
            let ra = rt0 + (cfg.tip(0.07) - rt0) * (i as f64 / 3.0).powf(1.5);
            let rb = rt0 + (cfg.tip(0.07) - rt0) * ((i as f64 + 1.0) / 3.0).powf(1.5);
            post.push(add(Cone(q[i], q[i + 1], ra, rb), if i == 0 { 0.04 } else { 0.0 }));
        }
    }
    // thumb: wraps the other way round the haft, over the index finger
    let t0 = ring(1.4, (-60.0_f64).to_radians(), rh + 0.5);
    let t1 = ring(1.35, (-112.0_f64).to_radians(), rh + 0.36);
    let t2 = ring(0.98, (-155.0_f64).to_radians(), rh + 0.36);
    let rt = cfg.pick(0.34, 0.5);
    body.push(seg(
        cfg,
        t0,
        t1,
        radial((-85.0_f64).to_radians()),
        &[[0.0, rt * 1.2, rt * 1.1, 0.0], [1.0, rt, rt * 0.92, 0.0]],
        0.15,
    ));
    body.push(seg(
        cfg,
        t1,
        t2,
        radial((-140.0_f64).to_radians()),
        &[[0.0, rt, rt * 0.92, 0.0], [1.0, rt * 0.88, rt * 0.8, 0.0]],
        0.08,
    ));
    body.push(add(Ellipsoid(ring(1.1, (-30.0_f64).to_radians(), rh + 0.38), v(0.4, 0.36, 0.62), mm), 0.22)); // thenar pad
    let tgt = (t2 - t1).unit();
    post.push(add(
        Cone(t2, t2 + tgt * 0.35 - radial((-165.0_f64).to_radians()) * 0.12, cfg.r_feature(rt * 0.75), cfg.tip(0.08)),
        0.04,
    ));
    [body, post]
}

/// How a lizardfolk stands, in the coordinates of the figure.
pub struct Stance {
    /// Middle of the pelvis and the turn of the trunk.
    pub pelvis: (V3, M3),
    /// Middle of the head and its turn.
    pub head: (V3, M3),
    /// Knee, ankle.
    pub legs: Pair<[V3; 2]>,
    /// Where the feet point.
    pub toes: Pair<V3>,
    /// Height of the ground under the feet.
    pub ground: f64,
    /// The tail after its root, to the tip.
    pub tail: Vec<V3>,
    /// Elbow, wrist.
    pub arms: Pair<[V3; 2]>,
}

/// A lizardfolk in its parts: `ops` get scales, `post` goes on after them.
pub struct Figure {
    pub ops: Vec<Op>,
    pub post: Vec<Op>,
    /// Shoulder, elbow, wrist.
    pub arms: Pair<[V3; 3]>,
    /// Both ends of the neck.
    pub neck: [V3; 2],
    pelvis: (V3, M3),
    head: (V3, M3),
    head_cap: Cap,
    legs: Pair<[V3; 3]>,
    toes: Pair<V3>,
    tail_ctrl: Vec<V3>,
    tail: Vec<V3>,
    tail_r: Vec<f64>,
}

impl Stance {
    /// Body without the hands.
    pub fn figure(self, cfg: &Cfg) -> Figure {
        let Stance { pelvis: (pc, lean), head: (hc, h_r), legs, toes: fwd, ground: g, tail, arms } = self;
        let tor = |q: V3| pc + lean * q;
        // torso: broad, deep chest
        // pelvis belly chest upper back
        let mut ops = vec![add(Ellipsoid(tor(v(0.0, 0.0, 0.0)), v(2.9, 2.3, 2.2), lean), 0.0)];
        ops.push(add(Ellipsoid(tor(v(0.0, -0.35, 3.0)), v(2.75, 2.25, 2.4), lean), 1.3));
        ops.push(add(Ellipsoid(tor(v(0.0, -0.3, 6.5)), v(3.55, 2.6, 2.8), lean), 1.4));
        ops.push(add(Ellipsoid(tor(v(0.0, 0.9, 7.3)), v(3.3, 2.0, 2.4), lean), 1.2));
        let sh = Pair([-1.0, 1.0].map(|sx: f64| tor(v(sx * 3.9, 0.1, 8.0))));
        for sx in [-1.0, 1.0] {
            ops.push(add(Sphere(sh[sx], 1.55), 1.0)); // shoulders
            // pectorals
            ops.push(add(Ellipsoid(tor(v(sx * 1.7, -2.1, 7.0)), v(1.65, 0.8, 1.35), lean * rot(10.0, 0.0, sx * 14.0)), 0.8));
        }
        let neck0 = tor(v(0.0, -0.2, 9.0));
        let neck1 = hc + h_r * v(0.0, 1.4, -0.6);
        ops.push(add(Cone(neck0, neck1, 1.95, 1.55), 0.9));
        let (hb, head_cap) = lizard::head_ops(hc, h_r);
        ops.extend(hb);
        // legs: plantigrade
        let legs = Pair([-1.0, 1.0].map(|sx: f64| [tor(v(sx * 2.15, 0.1, -0.4)), legs[sx][0], legs[sx][1]]));
        let mut post = Vec::new();
        for sx in [1.0, -1.0] {
            let jt = legs[sx];
            ops.extend(leg_ops(cfg, jt, sx));
            let [b, c] = foot_ops(cfg, jt[2], fwd[sx], g, 1.0);
            ops.extend(b);
            post.extend(c);
        }
        // tail: thick at the root
        let tail_ctrl = [&[tor(v(0.0, 1.9, -0.6))], &tail[..]].concat();
        let tail_pts = spline(&tail_ctrl, 6);
        let n = tail_pts.len();
        let tr =
            (0..n).map(|i| (2.1 * (1.0 - i as f64 / (n as f64 - 1.0)).powf(0.85)).max(cfg.r_haft(0.0) + 0.1)).collect::<Vec<_>>();
        for i in 0..n - 1 {
            ops.push(add(Cone(tail_pts[i], tail_pts[i + 1], tr[i], tr[i + 1]), if i < 4 { 0.6 } else { 0.15 }));
        }
        let arms = Pair([-1.0, 1.0].map(|sx: f64| [sh[sx], arms[sx][0], arms[sx][1]]));
        for sx in [-1.0, 1.0] {
            ops.extend(arm_ops(cfg, arms[sx], v(0.0, -1.0, 0.3)));
        }
        Figure { ops, post, arms, neck: [neck0, neck1], pelvis: (pc, lean), head: (hc, h_r), head_cap, legs, toes: fwd, tail_ctrl, tail: tail_pts, tail_r: tr }
    }
}

impl Figure {
    /// Point of the trunk, from the pelvis.
    pub fn tor(&self, q: V3) -> V3 {
        self.pelvis.0 + self.pelvis.1 * q
    }

    /// The body as a field, with scales, the features of the head, `post` and the crest.
    pub fn skin(&self, cfg: &Cfg, h: f64, seed: u64) -> Field {
        let tor = |q: V3| self.tor(q);
        let Figure { ops, post, arms, neck: [neck0, neck1], pelvis: (_, lean), head: (hc, h_r), head_cap, legs, toes: fwd, tail_ctrl, tail: tail_pts, tail_r: tr } = self;
        let (neck0, neck1, lean, hc, h_r, head_cap, n) = (*neck0, *neck1, *lean, *hc, *h_r, *head_cap, tail_pts.len());
        let mut f = Field::from_ops(ops, h, 2.5);
        // regional scales, laid out in the frame of the body axis
        let l_tail = arclen(tail_pts);
        let r_fn = |s: f64, s_root: f64| {
            if s < s_root {
                return 2.6;
            }
            interp(s - s_root, &l_tail, tr)
        };
        let spine_ctrl =
            vec![neck1, neck0 + (neck1 - neck0) * 0.5, neck0, tor(v(0.0, 0.3, 6.5)), tor(v(0.0, 0.15, 3.2)), tor(v(0.0, 0.6, 0.4))];
        let s_neck_est = arclen(&spine_ctrl[..3])[2] + 0.6;
        let pitch_fn = |s: f64, s_root: f64, rr: f64| {
            if s < s_root {
                return 0.72 + (1.0 - 0.72) * smoothstep(-0.5, 1.0, s - s_neck_est);
            }
            (0.5 * rr).clamp(0.42, 1.0) * cfg.pick(1.0, 1.25)
        };
        let mut sp = Spine::new(&[&spine_ctrl[..], &tail_ctrl].concat(), tail_ctrl.len(), r_fn, lean * v(0.0, 1.0, 0.0), pitch_fn);
        sp.s_neck = sp.s_of(neck0 + (tor(v(0.0, 0.3, 6.5)) - neck0) * 0.4);
        let sole = |sx: f64| v(fwd[sx][0], fwd[sx][1], 0.0).unit();
        let (mut limb_caps, mut fine) = (Vec::new(), vec![head_cap, (tail_pts[(n as f64 * 0.8) as usize], tail_pts[n - 1], 1.2)]);
        for sx in [-1.0, 1.0] {
            let ([hip, knee, ank], [shd, el, wr]) = (legs[sx], arms[sx]);
            limb_caps.extend([(hip + v(sx * 0.6, 0.0, -0.6), knee, 2.0), (knee, ank, 1.6)]);
            limb_caps.push((ank, ank + sole(sx) * 3.5 - UP * 1.2, 1.6));
            limb_caps.extend([(shd + (el - shd).unit() * 0.8, el, 1.5), (el, wr, 1.2)]);
            fine.push((ank + UP, ank + sole(sx) * 4.0 - UP * 1.5, 1.5));
            fine.push((el + (wr - el) * 0.75, wr + (wr - el).unit() * 2.0, 1.0));
        }
        scale_pass(cfg, &mut f, &sp, &limb_caps, &[head_cap], &fine, seed);
        lizard::head_details(cfg, &mut f, hc, h_r);
        f.apply_each(post);
        // crest: keeled scutes standing out of the dorsal midline, tallest and backswept on the nape and
        // neck, low down the back, then a double row along the tail that merges into one on the last third
        let mut rng = Rng::new(seed + 11);
        let t_bl = cfg.pick(0.82, 1.08);
        let mut crest = Vec::new(); // placed first, added after: a scute leaning back over the next station would catch its ray
        let mut sig_s = 0.5;
        loop {
            // neck and back: one per osteoderm row, on the midline
            let s = interp(sig_s, &sp.row, &sp.s);
            if s > sp.s_root - 0.3 {
                break;
            }
            let i = sp.sample(s);
            let (p, M3([tg, outw, lat])) = (sp.p[i], sp.axes[i]);
            let u = s / sp.s_root;
            if let Some(q) = f.surface_point(p, outw, 5.0) {
                if s > 0.25 {
                    let hh = interp(u, &[0.0, 0.12, 0.3, 0.5, 1.0], &[0.95, 1.3, 1.05, 0.8, 0.7]) * (1.0 + rng.uniform(-0.1, 0.1));
                    crest.push((q, outw, tg, hh, sp.pitch[i], lat, 0.45 + 0.35 * u));
                }
            }
            sig_s += 1.0;
        }
        let n_col = cfg.choose(14, 10);
        let s_end = sp.s[sp.s.len() - 1];
        loop {
            // tail: paired, on the two dorsal-most columns, merging into one row
            let s = interp(sig_s, &sp.row, &sp.s);
            if s > s_end - 1.5 {
                break;
            }
            let i = sp.sample(s);
            let (p, M3([tg, diamm, ll])) = (sp.p[i], sp.axes[i]);
            let u = (s - sp.s_root) / (s_end - sp.s_root);
            if sp.r[i] < cfg.pick(0.7, 0.85) {
                break;
            }
            let hh = interp(u, &[0.0, 0.15, 0.5, 1.0], &[0.9, 1.2, 0.85, 0.55]) * (1.0 + rng.uniform(-0.08, 0.08));
            let sides = if u > 0.45 { vec![0.0] } else { vec![-1.0, 1.0] };
            for sg in sides.iter().copied() {
                let ang = sg * PI / n_col as f64;
                let d = (diamm * ang.cos() + ll * ang.sin()).unit();
                let Some(q) = f.surface_point(p, d, 5.0) else { continue };
                let outw = (diamm + d * 0.6).unit();
                crest.push((
                    q,
                    outw,
                    tg,
                    hh * (if sg != 0.0 { 0.85 } else { 1.0 }),
                    sp.pitch[i],
                    tg.cross(outw).unit(),
                    0.6 + 0.3 * u,
                ));
            }
            sig_s += 1.0;
        }
        for (q, outw, tg, hh, step, lat, lean_b) in crest {
            let tip = q + (outw + tg * lean_b).unit() * hh + lat * rng.uniform(-0.06, 0.06);
            let r0 = step * 0.5 + 0.28 * hh;
            let t0 = cfg.pick(0.95, 1.2) + 0.06 * hh.min(1.6);
            let side = tg + lat * rng.uniform(-0.1, 0.1);
            f.add(Scute::new(q - outw * 0.45 - tg * step * 0.1, tip, (r0, cfg.pick(0.36, 0.5)), (t0, t_bl), t_bl, side, 0.1), 0.18);
            if !cfg.fdm && hh > 0.9 {
                // growth striations down each face of the taller scutes
                for sg in [-1.0, 1.0] {
                    for o in [-0.22, 0.2] {
                        let a0 = q + outw * 0.15 + tg * (o * step) + lat * sg * (t0 * 0.42);
                        f.sub(Cone(a0, a0 + (tip - a0) * 0.7 + lat * sg * -0.12, 0.06, 0.06), 0.02);
                    }
                }
            }
        }
        // nuchal shield: two pairs of big keeled osteoderms on the back of the neck
        for sg in [-1.0, 1.0] {
            for (j, sv) in [0.45, 0.85].into_iter().enumerate() {
                let s = sp.s_neck * sv + 0.2;
                let i = sp.sample(s);
                let (p, M3([tg, diamm, ll])) = (sp.p[i], sp.axes[i]);
                let d = (diamm + ll * sg * 0.55).unit();
                let Some(q) = f.surface_point(p, d, 5.0) else { continue };
                let mo = M3([tg.cross(d).unit(), d, tg]);
                let sz = 0.6 - 0.1 * j as f64;
                f.add(Ellipsoid(q - d * 0.12, v(sz, 0.3, sz * 1.1), mo), 0.12);
                f.add(Ellipsoid(q + d * 0.08 + tg * 0.1, v(cfg.pick(0.2, 0.32), 0.22, sz * 0.85), mo), 0.1); // keel
            }
        }
        f
    }

    /// Hide loincloth on a rope belt.
    pub fn loincloth(&self, cfg: &Cfg, f: &mut Field, seed: u64) {
        let tor = |q: V3| self.tor(q);
        let belt_c = tor(v(0.0, 0.0, 1.1));
        let belt = biped::rays_points(
            f,
            &arange(0.0, 360.0, 12.0).map(f64::to_radians).map(|a| (belt_c, v(a.cos(), a.sin(), 0.0))).collect::<Vec<_>>(),
            -0.05,
            7.0,
        );
        let th = cfg.pick(0.9, 1.3);
        // front flap: a hide sheet falling from under the belt in soft folds to a ragged, tongued hem
        let ftop = f.surface_point(belt_c + v(0.0, 0.0, -0.4), v(0.0, -1.0, 0.0), 7.0);
        let mut hide = Vec::new();
        if let Some(ftop) = ftop {
            hide.push(ghoul::flap(
                ftop + v(0.0, -0.05, 0.0),
                v(1.0, 0.0, 0.0),
                v(0.0, -1.0, 0.0),
                (4.9, 1.55, 2.05),
                th,
                (cfg.pick(0.32, 0.25), 2.2),
                seed + 7,
                ghoul::Hang { cup: 0.07, lean: 0.12, jag: cfg.pick(0.45, 0.3) },
            ));
        }
        // rear flap over the right buttock, beside the tail root
        if let Some(rtop) = f.surface_point(belt_c + v(-1.5, 0.0, -0.4), v(-0.45, 1.0, 0.0).unit(), 7.0) {
            hide.push(ghoul::flap(
                rtop,
                v(1.0, 0.45, 0.0).unit(),
                v(-0.45, 1.0, 0.0).unit(),
                (3.9, 1.0, 1.3),
                th,
                (cfg.pick(0.28, 0.22), 1.6),
                seed + 9,
                ghoul::Hang { cup: 0.12, lean: 0.18, jag: cfg.pick(0.4, 0.3) },
            ));
        }
        for hd in hide {
            f.add(hd, 0.12);
        }
        if !cfg.fdm {
            // stitched hide: a row of thong stitches down the front flap's left edge
            for j in 0..5 {
                if let Some(q) =
                    ftop.and_then(|top| f.surface_point(top + v(1.25, -1.5, -0.6 - 0.75 * j as f64), v(0.0, -1.0, 0.0), 3.0))
                {
                    f.add(Ellipsoid(q, v(0.14, 0.12, 0.3), basis(v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0))), 0.03);
                }
            }
        }
        let loop_ = [belt.iter().copied().map(|(p, _)| p).collect::<Vec<_>>(), vec![belt[0].0]].concat();
        f.apply_each(&biped::rope_ops(&loop_, cfg.pick(0.42, 0.6), 3.2));
        if let Some(kn) = f.surface_point(belt_c, v(-0.6, -1.0, 0.0).unit(), 40.0) {
            f.add(Sphere(kn + v(-0.6, -1.0, 0.0).unit() * 0.3, 0.75), 0.15);
            for dx in [-0.35, 0.35] {
                f.apply_each(&biped::rope_ops(&[kn + v(dx, -0.3, -0.3), kn + v(dx * 1.5, -0.65, -2.8)], cfg.r_feature(0.36), 3.2));
            }
        }
    }

    /// Necklace of teeth and beads.
    pub fn necklace(&self, cfg: &Cfg, f: &mut Field) {
        let [neck0, neck1] = self.neck;
        let neck_c = neck0 + (neck1 - neck0) * 0.15;
        let nl = biped::rays_points(
            f,
            &arange(195.0, 346.0, 10.0)
                .map(f64::to_radians)
                .map(|a| (neck_c, v(a.cos() * 1.0, -0.2 + a.sin() * 0.95, -0.5 + 0.2 * a.sin()).unit()))
                .collect::<Vec<_>>(),
            0.1,
            6.0,
        );
        if nl.len() > 2 {
            f.apply_each(&biped::rope_ops(&nl.iter().copied().map(|(p, _)| p).collect::<Vec<_>>(), cfg.pick(0.32, 0.55), 3.0));
            let mid = nl.len() / 2;
            for (i, (p, nv)) in nl[1..nl.len() - 1].iter().copied().enumerate() {
                let down = (v(0.0, 0.0, -1.0) + nv * 0.6).unit();
                if (i as i64 - mid as i64).rem_euclid(3) > 0 {
                    // beads, two between each tooth
                    f.add(Sphere(p + nv * 0.12 + down * 0.15, cfg.r_feature(0.34)), 0.04);
                    continue;
                }
                let ln = 0.9 + 0.25 * (i * 7 % 3) as f64 / 2.0 + (if i == mid { 0.4 } else { 0.0 });
                let m1 = p + down * ln * 0.55 + nv * 0.12;
                let t1 = m1 + (down + nv * 0.7).unit() * ln * 0.5;
                f.add(Cone(p + down * 0.1, m1, cfg.r_feature(0.42), cfg.r_feature(0.33)), 0.04);
                f.add(Cone(m1, t1, cfg.r_feature(0.33), cfg.tip(0.18)), 0.02);
            }
        }
    }
}

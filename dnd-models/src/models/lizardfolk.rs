//! Lizardfolk, Medium, 25 mm base: a scaled reptilian warrior striding out of the reeds, a stone-headed
//! wooden war club cocked back over its right shoulder and a turtle-shell shield braced on its left forearm.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::UP;
use crate::geom::{M3, Pair, V3, basis, frame, interp, linspace, modulo, rot, smoothstep, v};
use crate::kits::common::arange;
use crate::kits::common::{arclen, nearest};
use crate::kits::kobold::capsule_w;
use crate::kits::limbs::FlatCone;
use crate::kits::lizard::{self, Granules, Scute};
use crate::kits::monster::kobold::catmull;
use crate::kits::prims::{Diff, Inter, Plane};
use crate::kits::{biped, claws, ghoul};
use crate::rng::Rng;
use crate::sdf::Prim;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Sphere, add};
use std::f64::consts::PI;

/// Ends and radius.
type Cap = (V3, V3, f64);

use crate::{Built, Cfg, Result, figure};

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
        let mut p = catmull(ctrl, 14);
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
fn leg_ops(cfg: &Cfg, [hip, knee, ank]: [V3; 3], sx: f64) -> Vec<Op> {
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
fn arm_ops(cfg: &Cfg, [sh, el, wr]: [V3; 3], front: V3) -> Vec<Op> {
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
fn foot_ops(cfg: &Cfg, ankle: V3, fwd: V3, ground: f64, s: f64) -> [Vec<Op>; 2] {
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
/// index finger. Returns (body ops, post ops).
fn club_grip(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64) -> [Vec<Op>; 2] {
    let c = c;
    let (u, vv, w) = frame(axis, out);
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

/// Wooden war club from the pommel B along ax: a slightly crooked, swelling root-wood haft with
/// wavy grain, knots and knot holes, a rope-bound grip and a flared knob pommel; a knapped stone
/// lashed into the split crown with crossing cords and a binding, and croc teeth set in pitch in two
/// rows down the flanks of the head. Returns the grip centre and the tip.
fn toothed_club(cfg: &Cfg, f: &mut Field, bb: V3, ax: V3, side: V3, length: f64, seed: u64) -> (V3, V3) {
    let ax = ax.unit();
    let sd = (side - ax * side.dot(ax)).unit();
    let nn = ax.cross(sd);
    let mut rng = Rng::new(seed + 7);
    let rh = cfg.r_haft(0.62);
    let ts = linspace(0.0, 1.0, 12).collect::<Vec<_>>();
    let bend = |t: f64| sd * 0.28 * (PI * t * 1.2).sin() + nn * 0.18 * (2.3 * PI * t).sin();
    let ctr = |t: f64| bb + ax * length * t + bend(t);
    let prof =
        vec![1.0, 1.0, 1.0, 1.0, 1.08, 1.25, 1.5, 1.78, 2.0, 2.15, 2.15, 1.85].into_iter().map(|q| q * rh).collect::<Vec<_>>();
    let rad = |t: f64| interp(t, &ts, &prof);
    f.add(Ellipsoid(bb - ax * 0.05, v(rh * 1.3, rh * 1.3, rh * 0.8), basis(ax, sd)), 0.15); // flared knob pommel
    f.add(Ellipsoid(bb + ax * 0.5, v(rh * 1.25, rh * 1.25, 0.4), basis(ax, sd)), 0.15); // pommel collar
    biped::tube(f, &ts.iter().copied().map(|t| ctr(t)).collect::<Vec<_>>(), &prof, 0.25, false);
    let tt = ctr(1.0);
    f.add(Ellipsoid(tt - ax * 0.25, v(rh * 1.85, rh * 1.85, rh * 1.1), basis(ax, sd)), 0.4); // split crown seat
    // burls and knots, one with a knot hole
    let knots = [(0.42_f64, 3.6_f64, 0.38_f64), (0.62, 1.4, 0.45), (0.74, 4.0, 0.4), (0.55, 5.4, 0.32)];
    for (j, (t, a, s)) in knots.iter().copied().enumerate() {
        let d = sd * a.cos() + nn * a.sin();
        let Some(q) = f.surface_point(ctr(t), d, 4.0) else { continue };
        f.add(Ellipsoid(q - d * 0.15, v(rad(t) * s * 1.1, rad(t) * s * 1.6, rad(t) * s * 0.9), basis(d, ax)), 0.2);
        if [1, 3].contains(&j) && !cfg.fdm {
            f.sub(Sphere(q + d * (rad(t) * s * 0.75), 0.26), 0.08); // knot hole
        }
    }
    // wood grain: shallow wavy grooves running along the haft and swirling round the knots
    let n_g = cfg.choose(16, 9);
    let rg = cfg.pick(0.065, 0.11);
    for g in 0..n_g {
        let a0 = 2.0 * PI * g as f64 / n_g as f64 + rng.uniform(-0.1, 0.1);
        let mut pts = Vec::new();
        for t in linspace(0.33, 0.97, 22) {
            let mut a = a0 + 0.12 * (t * 9.0 + g as f64 * 1.7).sin();
            for (kt, ka, _) in knots.iter().copied() {
                // deflect around the knots
                let da = modulo(a - ka + PI, 2.0 * PI) - PI;
                let w = (-((t - kt) / 0.06).powi(2)).exp() * (-(da / 0.5).powi(2)).exp();
                a += 0.45 * w * (if da >= 0.0 { 1.0 } else { -1.0 });
            }
            if let Some(q) = f.surface_point(ctr(t), sd * a.cos() + nn * a.sin(), 4.0) {
                pts.push(q);
            }
        }
        for (p0, p1) in pts.windows(2).map(|w| (w[0], w[1])) {
            f.sub(Cone(p0, p1, rg, rg), 0.03);
        }
    }
    // rope-bound grip
    let grip = bb + ax * 2.3;
    f.apply_each(&biped::rope_ops(&[bb + ax * 0.8, bb + ax * 3.9], cfg.pick(0.33, 0.62), 2.6));
    // a river stone wedged into the split crown and lashed down with crossing cords
    let st_c = tt + ax * (rh * 1.35);
    let ms = basis(ax, sd) * rot(0.0, 0.0, 25.0);
    let mut stone: Box<dyn Prim> = Box::new(Ellipsoid(st_c, v(rh * 2.8, rh * 2.2, rh * 1.75), ms));
    for (da, dt, cut) in [
        (0.3_f64, 0.9_f64, 0.8_f64),
        (2.4, 0.5, 0.78),
        (4.3, 0.8, 0.8),
        (1.4, -0.3, 0.84),
        (3.4, -0.2, 0.82),
        (5.3, 0.3, 0.8),
        (0.9, 3.0, 0.72),
        (3.9, 2.0, 0.75),
    ] {
        // knapped facets
        let d = (sd * da.cos() + nn * da.sin() + ax * dt).unit();
        let e = ms.inv(d);
        // ellipsoid extent along d
        let reach = 1.0 / e.zip(v(2.8, 2.2, 1.75) * rh, |a, b| a / b).len();
        stone = Box::new(Inter(stone, Plane(st_c + d * reach * cut, d), 0.04));
    }
    f.add(stone, 0.1);
    for a0 in [0.0_f64, PI / 2.0] {
        // two cords over the top, crossing on the crown
        let d0 = sd * a0.cos() + nn * a0.sin();
        let mut arc = Vec::new();
        for t in linspace(-1.0, 1.0, 11) {
            let ang = t * PI * 0.62;
            if let Some(q) = f.surface_point(st_c - ax * 0.2, (d0 * ang.sin() + ax * ang.cos()).unit(), 4.5) {
                let q = q - (q - st_c).unit() * 0.05;
                if arc.is_empty() || (q - arc[arc.len() - 1]).len() > 0.05 {
                    arc.push(q);
                }
            }
        }
        if arc.len() > 3 {
            f.apply_each(&biped::rope_ops(&arc, cfg.pick(0.3, 0.5), 2.4));
        }
    }
    // binding round the head below the stone, holding the cords
    for t0 in [0.9, 0.95] {
        let ring = biped::rays_points(
            f,
            &linspace(0.0, 2.0 * PI, 18 + 1).take(18).map(|a| (ctr(t0), sd * a.cos() + nn * a.sin())).collect::<Vec<_>>(),
            0.0,
            4.0,
        );
        let ring = ring.iter().copied().map(|(p, _)| p).collect::<Vec<_>>();
        if ring.len() > 8 {
            f.apply_each(&biped::rope_ops(&[&ring[..], &ring[..1]].concat(), cfg.pick(0.3, 0.5), 2.0));
        }
    }
    // croc teeth set edge-out in two rows down the flanks of the head, in pitch, raking toward the tip
    let n_t = cfg.choose(5, 4);
    for side in [1.0, -1.0] {
        for j in 0..n_t {
            let t = 0.6 + 0.26 * j as f64 / (n_t as f64 - 1.0);
            let a = (if side > 0.0 { 0.0 } else { PI }) + 0.35 * (j as f64 * 1.9).sin();
            let d = sd * a.cos() + nn * a.sin();
            let Some(q) = f.surface_point(ctr(t), d, 4.0) else { continue };
            let ln = (0.95 + 0.25 * modulo(j as f64 * 3.0 + if side > 0.0 { 1.0 } else { 0.0 }, 3.0) / 2.0) * cfg.pick(1.0, 1.15);
            f.add(Ellipsoid(q, v(0.42, 0.3, 0.16), basis(d, ax)), 0.12); // pitch
            let mid = q + (d + ax * 0.15).unit() * ln * 0.55;
            let tip = mid + (d + ax * 0.6).unit() * ln * 0.5;
            f.add(Cone(q - d * 0.3, mid, cfg.r_feature(0.33), cfg.r_feature(0.22)), 0.05);
            f.add(Cone(mid, tip, cfg.r_feature(0.22), cfg.tip(0.08)), 0.02);
        }
    }
    (grip, tt)
}

/// Domed turtle-shell shield centred at c, facing nrm: shell of ~1 mm, scute grooves with growth
/// rings, marginal scutes round the rim, a lashing cord along the rim and a hanging charm.
fn turtle_shield(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3, up: V3, [a, b]: [f64; 2], dome: f64) -> V3 {
    let nrm = nrm.unit();
    let upv = (up - nrm * up.dot(nrm)).unit();
    let sdv = upv.cross(nrm);
    let mm = M3([sdv, upv, nrm]); // local x: side, y: up, z: out
    let ll = |q: V3| c + mm * q;
    let th = cfg.pick(1.15, 1.3);
    let outer = Ellipsoid(ll(v(0.0, 0.0, 0.0)), v(a, b, dome), mm);
    let inner = Ellipsoid(ll(v(0.0, 0.0, -th)), v(a - th * 0.7, b - th * 0.7, dome), mm);
    let shell = Inter(Diff(outer, inner, 0.1), Plane(ll(v(0.0, 0.0, -0.35)), (-nrm).unit()), 0.15);
    f.add(shell, 0.1);
    // thick rim
    f.add(
        Inter(
            Ellipsoid(ll(v(0.0, 0.0, -0.2)), v(a + 0.25, b + 0.25, 0.75), mm),
            Plane(ll(v(0.0, 0.0, -0.55)), (-nrm).unit()),
            0.1,
        ),
        0.15,
    );
    // scute pattern: projected onto the dome along -nrm
    let on_dome = |f: &Field, x: f64, y: f64, lift: f64| {
        let p = f.surface_point(ll(v(x, y, -0.2)), nrm, dome + 1.5);
        p.map(|p| p + nrm * lift)
    };
    let gr = cfg.pick(0.12, 0.17);
    let ys = [-b * 0.62, -b * 0.22, b * 0.22, b * 0.62];
    let edges = [-0.9, -0.62, -0.22, 0.22, 0.62, 0.9].map(|y| b * y);
    let mut lines = Vec::new();
    // vertebral scutes: a central column of hexagons
    let hw = a * 0.28;
    for (y0, y1) in edges.windows(2).map(|w| (w[0], w[1])) {
        lines.push(vec![[-hw, y0 + 0.2], [-hw * 1.15, (y0 + y1) / 2.0], [-hw, y1 - 0.2]]);
        lines.push(vec![[hw, y0 + 0.2], [hw * 1.15, (y0 + y1) / 2.0], [hw, y1 - 0.2]]);
    }
    for y in ys.iter().copied() {
        lines.push(vec![[-hw, y - 0.2], [0.0, y + 0.25], [hw, y - 0.2]]);
    }
    // costal scutes: from the vertebral column out to the margin
    for sx in [-1.0, 1.0] {
        for y in [-b * 0.45, 0.0, b * 0.45] {
            lines.push(vec![[sx * hw * 1.1, y], [sx * a * 0.55, y + 0.15], [sx * a * 0.78, y + 0.1]]);
        }
    }
    // margin: an inner oval and radial ticks to the rim (marginal scutes)
    let oval = linspace(0.0, 2.0 * PI, 29).map(|t| [a * 0.8 * t.cos(), b * 0.84 * t.sin()]).collect::<Vec<_>>();
    lines.push(oval);
    for t in linspace(0.0, 2.0 * PI, 17).take(16) {
        lines.push(vec![[a * 0.8 * t.cos(), b * 0.84 * t.sin()], [a * 0.98 * t.cos(), b * 0.98 * t.sin()]]);
    }
    for ln in lines.iter() {
        let mut pp = Vec::new();
        for &[x, y] in ln {
            let p = on_dome(f, x, y, 0.0);
            if let Some(p) = p {
                pp.push(p);
            }
        }
        for (p0, p1) in pp.windows(2).map(|w| (w[0], w[1])) {
            f.sub(Cone(p0, p1, gr, gr), 0.04);
        }
    }
    if !cfg.fdm {
        // growth rings inside the vertebral and costal scutes
        let mut cen = edges.windows(2).map(|w| (w[0], w[1])).map(|(y0, y1)| [0.0, (y0 + y1) / 2.0]).collect::<Vec<_>>();
        cen.extend(
            [-1.0, 1.0]
                .into_iter()
                .flat_map(|sx| [-b * 0.22, b * 0.22].into_iter().map(move |y| [sx * a * 0.5, y]))
                .collect::<Vec<_>>(),
        );
        for [cx, cy] in cen {
            for rr in [0.45, 0.8] {
                let ring = linspace(0.0, 2.0 * PI, 13)
                    .map(|t| on_dome(f, cx + rr * 0.9 * t.cos(), cy + rr * 0.75 * t.sin(), 0.0))
                    .collect::<Vec<_>>();
                let ring = ring.into_iter().flatten().collect::<Vec<_>>();
                for (p0, p1) in ring.windows(2).map(|w| (w[0], w[1])) {
                    f.sub(Cone(p0, p1, 0.06, 0.06), 0.02);
                }
            }
        }
    }
    // lashing cord round the rim: short stitches over the edge
    for t in linspace(0.0, 2.0 * PI, 23).take(22) {
        let p0 = ll(v((a + 0.05) * t.cos(), (b + 0.05) * t.sin(), -0.15));
        let p1 = on_dome(f, (a - 0.45) * t.cos(), (b - 0.45) * t.sin(), -0.05);
        if let Some(p1) = p1 {
            f.add(Cone(p0, p1, cfg.r_feature(0.2), cfg.r_feature(0.2)), 0.06);
        }
    }
    // charm: cord from the lower rim, a bead and a feather
    let a0 = ll(v(a * 0.35, -b * 0.95, 0.3));
    let a1 = a0 - upv * 1.6 + nrm * 0.25;
    biped::tube_even(f, &[a0, a1], cfg.r_feature(0.18), 0.03, false);
    f.add(Sphere(a1, cfg.r_feature(0.38)), 0.04);
    let (q0, q1) = (a1 - upv * 0.2, a1 - upv * 2.4 + sdv * 0.35 + nrm * 0.25);
    f.add(FlatCone::new(q0, q1, 0.45, cfg.r_feature(0.2), cfg.pick(0.85, 1.05), sdv).rounded(0.15), 0.05);
    biped::tube_even(f, &[q0, q1 + upv * 0.2], cfg.r_feature(0.15), 0.03, false); // quill
    ll(v(0.0, 0.0, -th))
}

/// Strap leaf along pts: flat blade tapering from half width w0 to w1, broad side facing `face`.
fn blade_ops(pts: &[V3], w0: f64, w1: f64, t: f64, face: V3, k: f64) -> Vec<Op> {
    let pp = catmull(pts, 4);
    let n = pp.len();
    let ws = (0..n).map(|i| w0 + (w1 - w0) * (i as f64 / (n as f64 - 1.0)).powf(1.3)).collect::<Vec<_>>();
    let mut ops = Vec::new();
    for i in 0..n - 1 {
        let tg = pp[i + 1] - pp[i];
        let mut side = tg.cross(face);
        if side.len() < 1e-06 {
            side = tg.cross(v(1.0, 0.0, 0.0));
        }
        ops.push(add(FlatCone::new(pp[i], pp[i + 1], ws[i], ws[i + 1], t, side).rounded((t * 0.3).min(0.15)), k));
    }
    ops
}

/// Reed bed: tapering, gently bowed stems, some topped by cattail heads with a spike, others
/// ending in fine points; strap leaves sheathing the stems and arching out, one bent over.
fn reed_clump_ops(cfg: &Cfg, c: [f64; 2], hh: f64, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed + 5);
    let c = v(c[0], c[1], hh);
    let mut ops = vec![add(Ellipsoid(c + v(0.0, 0.0, -0.35), v(2.6, 2.1, 0.75), rot(0.0, 0.0, 30.0)), 0.3)]; // mud hummock
    let t_leaf = cfg.pick(0.72, 1.1);
    let stems = vec![
        ([0.5, 1.0], 9.4, true),
        ([-0.6, -0.1], 8.0, true),
        ([1.2, -0.7], 6.6, false),
        ([-1.3, 1.3], 7.3, false),
        ([0.1, -1.4], 5.4, true),
        ([-1.7, -0.9], 4.8, false),
    ];
    for (j, ([dx, dy], ln, cattail)) in stems.iter().copied().enumerate() {
        let b0 = c + v(dx, dy, -0.3);
        let lean_r = v(dx * 0.07 + rng.uniform(-0.08, 0.08), dy * 0.05 + rng.uniform(-0.05, 0.1), 1.0).unit();
        let bow = (lean_r.cross(v(0.0, 0.0, 1.0)) + v(0.0, 0.0, 0.001)).unit() * rng.uniform(-0.5, 0.5);
        let pts = [0.0, 0.35, 0.7, 1.0].into_iter().map(|t| b0 + lean_r * ln * t + bow * (t * t)).collect::<Vec<_>>();
        let pp = catmull(&pts, 4);
        let m = pp.len();
        let r_tip = cfg.r_feature(0.3);
        let rs =
            (0..m).map(|i| cfg.r_feature(0.58) + (r_tip - cfg.r_feature(0.58)) * i as f64 / (m as f64 - 1.0)).collect::<Vec<_>>();
        for i in 0..m - 1 {
            ops.push(add(Cone(pp[i], pp[i + 1], rs[i], rs[i + 1]), 0.05));
        }
        let ax = (pp[pp.len() - 1] - pp[pp.len() - 2]).unit();
        if cattail {
            // brown velvet head just below the tip, a bare spike above
            let h0 = pp[pp.len() - 1] - ax * (1.3 + 0.2 * (j % 2) as f64);
            let hl = 2.0 + 0.4 * rng.unit();
            ops.push(add(Cone(h0 - ax * hl, h0 - ax * 0.25, cfg.r_feature(0.72), cfg.r_feature(0.7)), 0.1));
            ops.push(add(Cone(h0 - ax * 0.3, h0, cfg.r_feature(0.6), cfg.r_feature(0.3)), 0.08)); // rounded shoulder
            ops.push(add(Cone(h0, h0 + ax * 1.3, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05));
        }
        // sheathing leaves from the stem foot
        for kk in 0..(if j < 4 { 2 } else { 1 }) {
            let a = if kk > 0 { rng.uniform(0.0, 2.0 * PI) } else { dy.atan2(dx) + 0.6 };
            let mut o = v(a.cos(), a.sin(), 0.0);
            let rad = v(c[0], c[1], 0.0) / c[0].hypot(c[1]);
            if o.dot(rad) > 0.0 {
                // keep the leaves over the base: swing outward ones round
                o = (o - rad * (o.dot(rad) + 0.2)).unit();
            }
            let ll = rng.uniform(5.5, 8.0);
            let droop = kk == 1 && [0, 3].contains(&j);
            let zz = v(0.0, 0.0, 1.0);
            let mut lp = vec![
                b0,
                b0 + zz * ll * 0.35 + o * 0.15,
                b0 + zz * ll * 0.68 + o * ll * 0.2,
                b0 + zz * ll * (if droop { 0.62 } else { 0.9 }) + o * ll * (if droop { 0.5 } else { 0.38 }),
            ];
            if droop {
                // bent over, tip hanging
                lp.push(lp[lp.len() - 1] + o * ll * 0.15 - zz * ll * 0.22);
            }
            for q in lp.iter_mut() {
                // stay over the base
                let rq = q[0].hypot(q[1]);
                if rq > 10.6 {
                    (q[0], q[1]) = (q[0] * 10.6 / rq, q[1] * 10.6 / rq);
                }
            }
            ops.extend(blade_ops(&lp, cfg.r_feature(0.75), cfg.r_feature(0.3), t_leaf, o, 0.06));
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 313;
    let diam = 25.0;
    let (_, hhh, _) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.11, 0.115)); // FDM: coarser scales need no finer grid
    let z_at = |x: f64, y: f64, z: f64| v(x, y, hhh + z);
    let g = hhh + 0.05;
    let mut ops = Vec::new();
    let lean = rot(14.0, 0.0, 0.0);
    let pc = z_at(0.0, 0.9, 13.8);
    let tor = |q: V3| pc + lean * q;
    // torso: broad, deep chest, leaning forward a little
    // pelvis belly chest upper back
    ops.push(add(Ellipsoid(tor(v(0.0, 0.0, 0.0)), v(2.9, 2.3, 2.2), lean), 0.0));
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
    let hc = z_at(0.2, -3.4, 27.4);
    let h_r = rot(-6.0, 0.0, 8.0);
    let neck1 = hc + h_r * v(0.0, 1.4, -0.6);
    ops.push(add(Cone(neck0, neck1, 1.95, 1.55), 0.9));
    let (hb, head_cap) = lizard::head_ops(hc, h_r);
    ops.extend(hb);
    // legs: plantigrade, left foot leading
    let legs = Pair([
        [tor(v(-2.15, 0.1, -0.4)), z_at(-2.9, 0.6, 7.6), z_at(-3.1, 2.4, 2.0)],
        [tor(v(2.15, 0.1, -0.4)), z_at(2.9, -2.4, 7.8), z_at(3.0, -1.4, 2.0)],
    ]);
    let fwd = Pair([v(-0.18, -1.0, 0.0), v(0.12, -1.0, 0.0)]);
    let mut post = Vec::new();
    for sx in [1.0, -1.0] {
        let jt = legs[sx];
        ops.extend(leg_ops(cfg, jt, sx));
        let [b, c] = foot_ops(cfg, jt[2], fwd[sx], g, 1.0);
        ops.extend(b);
        post.extend(c);
    }
    // tail: thick at the root, sweeping back and curling round to its left on the base
    let tail_ctrl = vec![
        tor(v(0.0, 1.9, -0.6)),
        z_at(0.3, 5.2, 9.6),
        z_at(1.4, 7.6, 4.6),
        z_at(3.4, 8.6, 1.45),
        z_at(6.2, 7.6, 1.0),
        z_at(8.3, 5.0, 0.95),
        z_at(8.9, 2.2, 0.9),
    ];
    let tail_pts = catmull(&tail_ctrl, 6);
    let n = tail_pts.len();
    let tr =
        (0..n).map(|i| (2.1 * (1.0 - i as f64 / (n as f64 - 1.0)).powf(0.85)).max(cfg.r_haft(0.0) + 0.1)).collect::<Vec<_>>();
    for i in 0..n - 1 {
        ops.push(add(Cone(tail_pts[i], tail_pts[i + 1], tr[i], tr[i + 1]), if i < 4 { 0.6 } else { 0.15 }));
    }
    // arms: right hand cocks the club back over the shoulder, left forearm braced behind the shield
    let arms = Pair([
        [sh[-1.0], z_at(-6.8, 0.2, 16.4), z_at(-6.4, -2.6, 19.4)],
        [sh[1.0], z_at(6.6, -1.2, 16.6), z_at(4.2, -4.1, 16.0)],
    ]);
    for sx in [-1.0, 1.0] {
        ops.extend(arm_ops(cfg, arms[sx], v(0.0, -1.0, 0.3)));
    }
    // club grip: the hand's body goes in before the skin pass so it is scaled too
    let (el_r, wr_r) = (arms[-1.0][1], arms[-1.0][2]);
    let ax_c = v(0.18, 0.62, 0.77).unit();
    let o_r = (v(-1.0, -0.3, 0.2) - ax_c * v(-1.0, -0.3, 0.2).dot(ax_c)).unit();
    let rh = cfg.r_haft(0.62);
    let grip_c = wr_r + (wr_r - el_r).unit() * 0.9 - o_r * (rh + 0.55);
    let [hops, hpost] = club_grip(cfg, grip_c, ax_c, o_r, rh);
    ops.extend(hops);
    post.extend(hpost);
    let mut f = Field::from_ops(&ops, h, 2.5);
    // regional scales, laid out in the frame of the body axis
    let l_tail = arclen(&tail_pts);
    let r_fn = |s: f64, s_root: f64| {
        if s < s_root {
            return 2.6;
        }
        interp(s - s_root, &l_tail, &tr)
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
    f.apply_each(&post);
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
    // hands and the club
    let bb = grip_c - ax_c * 2.3;
    let (_, _tip) = toothed_club(cfg, &mut f, bb, ax_c, v(1.0, -0.2, 0.1), 12.0, seed);
    // hide wrap on the club forearm
    let (e0, e1) = (arms[-1.0][1], arms[-1.0][2]);
    let axw = (e1 - e0).unit();
    let uu = axw.cross(v(0.2, 0.3, 1.0)).unit();
    let vv = axw.cross(uu);
    for t in [0.55, 0.78] {
        let c0 = e0 + (e1 - e0) * t;
        let rg = biped::rays_points(
            &f,
            &arange(0.0, 360.0, 30.0).map(f64::to_radians).map(|a| (c0, uu * a.cos() + vv * a.sin())).collect::<Vec<_>>(),
            0.0,
            3.0,
        );
        if rg.len() > 6 {
            biped::strap(cfg, &mut f, &rg, 0.9, 0.35, 0.08, true, 0, 0.28);
        }
    }
    // shield on the left forearm; the clawed hand closes on the strap behind it
    let (el, wr) = (arms[1.0][1], arms[1.0][2]);
    let fa = (wr - el).unit();
    let mut hl = Vec::new();
    claws::hand(cfg, &mut hl, wr, fa, v(0.0, 1.0, 0.0), 1.25, 10.0, 38.0, 0.9, 30.0);
    f.apply_each(&hl);
    let sh_c = (el + (wr - el) * 0.55) + v(0.3, -2.4, 0.9);
    let back = turtle_shield(cfg, &mut f, sh_c, v(0.32, -1.0, 0.08), v(0.05, 0.1, 1.0), [4.3, 5.2], 1.9);
    // strap to the forearm
    biped::tube_even(&mut f, &[(el + (wr - el) * 0.3) - v(0.0, 0.5, 0.0), back + v(0.0, 0.2, 0.0)], 0.6, 0.25, false);
    // hide loincloth on a rope belt, necklace of teeth and beads
    let belt_c = tor(v(0.0, 0.0, 1.1));
    let belt = biped::rays_points(
        &f,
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
    let neck_c = neck0 + (neck1 - neck0) * 0.15;
    let nl = biped::rays_points(
        &f,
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
    f.floor(hhh - 0.6);
    let top = f.surface_point(hc + h_r * v(0.0, 0.5, 0.25), v(0.0, 0.0, 1.0), 40.0).ok_or("no skin where top belongs")?;
    let head_top = top[2] - hhh;
    let m_body = f.to_solid()?;
    // ground: a clump of reeds and cattails, a fish skeleton, pebbles
    let mut gops = reed_clump_ops(cfg, [-7.3, 5.6], hhh, seed);
    let _rng = Rng::new(seed);
    // fish skeleton: skull, spine, ribs, tail fin
    let (f0, f1) = (v(2.4, -8.6, hhh + 0.35), v(7.6, -6.2, hhh + 0.35));
    let fd = (f1 - f0).unit();
    let fs = v(0.0, 0.0, 1.0).cross(fd);
    // skull
    gops.push(add(Ellipsoid(f0 - fd * 0.4 + v(0.0, 0.0, 0.15), v(1.1, 0.75, 0.55), basis(fd, v(0.0, 0.0, 1.0))), 0.15));
    gops.push(add(Cone(f0, f1, cfg.r_feature(0.33), cfg.r_feature(0.33)), 0.1));
    for t in linspace(0.15, 0.7, 5) {
        let p = f0 + (f1 - f0) * t;
        for sg in [-1.0, 1.0] {
            gops.push(add(
                Cone(p, p + fs * sg * (1.2 - 0.6 * t) - fd * 0.35 + v(0.0, 0.0, -0.1), cfg.r_feature(0.3), cfg.r_feature(0.3)),
                0.05,
            ));
        }
    }
    for sg in [-1.0, 1.0] {
        gops.push(add(
            FlatCone::new(f1, f1 + fd * 1.3 + fs * sg * 0.75, 0.4, 0.35, cfg.pick(0.72, 1.0), v(0.0, 0.0, 1.0)).rounded(0.15),
            0.1,
        ));
    }
    for (x, y, r) in [(-9.0, -5.2, 0.9), (-8.0, -7.0, 0.6), (9.4, -3.4, 0.7), (1.0, 9.8, 0.75), (-3.8, -9.6, 0.6)] {
        gops.push(add(Ellipsoid(v(x, y, hhh - 0.1), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    gf.floor(hhh - 0.6);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&gf.to_solid()?).union(&m_body), &[("head_top", head_top)])
}

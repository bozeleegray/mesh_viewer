//! Parts of `detailed/lizardfolk.py` that other figures use: scales laid along the body, limbs, feet and crest scutes.
use crate::geom::{basis, interp, smoothstep, v, M3, V3};
use crate::kits::ghoul::{bend_out, seg};
use crate::kits::monster::kobold::catmull;
use crate::kits::monster::num::{arclen, gradient, Cells};
use crate::rng::Rng;
use crate::sdf::{add, Cone, Cuboid, Ellipsoid, Field, Op, Prim};
use crate::Cfg;
use std::f64::consts::PI;

const UP: V3 = v(0.0, 0.0, 1.0);

/// Body axis from the back of the head to the tip of the tail, densely sampled.
pub struct Spine {
    pub p: Vec<V3>,
    /// Arc length.
    pub s: Vec<f64>,
    /// Toward the tail, toward the back and sideways.
    pub t: Vec<V3>,
    pub d: Vec<V3>,
    pub l: Vec<V3>,
    /// Radius of the body, pitch of the scutes and row number of the scutes.
    pub r: Vec<f64>,
    pub pitch: Vec<f64>,
    pub row: Vec<f64>,
    /// Arc length where the neck ends and where the tail starts.
    pub neck: f64,
    pub root: f64,
}

impl Spine {
    /// `trunk` and `tail`: points of the axis; radius(s, root) and pitch(s, root, radius); back: where the trunk's back faces;
    /// neck: a point at the end of the neck.
    pub fn new(
        trunk: &[V3],
        tail: &[V3],
        radius: impl Fn(f64, f64) -> f64,
        back: V3,
        pitch: impl Fn(f64, f64, f64) -> f64,
        neck: V3,
    ) -> Spine {
        let mut p = catmull(&[trunk, tail].concat(), 14);
        p.dedup_by(|b, a| (*b - *a).len() <= 1e-6);
        let s = arclen(&p);
        let t: Vec<V3> = gradient(&p).into_iter().map(V3::unit).collect();
        let near = |q: V3| (0..p.len()).min_by(|&i, &j| (p[i] - q).len().total_cmp(&(p[j] - q).len())).map_or(0.0, |i| s[i]);
        let (neck, root) = (near(neck), near(tail[0]));
        // the back turns to straight up along the tail
        let d: Vec<V3> = (0..p.len())
            .map(|i| {
                let w = smoothstep(root - 1.0, root + 2.5, s[i]);
                (back * (1.0 - w) + UP * w).perp(t[i])
            })
            .collect();
        let l = t.iter().zip(&d).map(|(t, d)| t.cross(*d)).collect();
        let r: Vec<f64> = s.iter().map(|&s| radius(s, root)).collect();
        let pitch: Vec<f64> = s.iter().zip(&r).map(|(&s, &r)| pitch(s, root, r)).collect();
        let mut row = vec![0.0];
        for i in 1..p.len() {
            row.push(row[i - 1] + (s[i] - s[i - 1]) / (0.5 * (pitch[i] + pitch[i - 1])));
        }
        Spine { p, s, t, d, l, r, pitch, row, neck, root }
    }
}

/// Jittered grid of sites over a box, each with a random value from 0 to 1.
struct Sites {
    at: Vec<V3>,
    value: Vec<f64>,
    near: Cells,
}

impl Sites {
    fn new((lo, hi): (V3, V3), pitch: f64, jitter: f64, seed: u64) -> Sites {
        let n: [usize; 3] = std::array::from_fn(|k| ((hi[k] - lo[k] + 2.0 * pitch) / pitch).ceil() as usize);
        let mut rng = Rng::new(seed);
        let mut at = Vec::new();
        for i in 0..n[0] {
            for j in 0..n[1] {
                for k in 0..n[2] {
                    let g = lo - V3::splat(pitch) + v(i as f64, j as f64, k as f64) * pitch;
                    at.push(g + V3(std::array::from_fn(|_| rng.uniform(-jitter, jitter))) * pitch);
                }
            }
        }
        let value = at.iter().map(|_| rng.uniform(0.0, 1.0)).collect();
        let near = Cells::new(&at, pitch);
        Sites { at, value, near }
    }
    /// How much farther the second nearest site is, the offset from the nearest one, and that one's value.
    fn at(&self, p: V3) -> (f64, V3, f64) {
        let [(i, a), (_, b)] = self.near.nearest::<2>(p);
        (b - a, p - self.at[i], self.value[i])
    }
}

/// Scutes in rows and columns. Fields as in `_grid`.
#[derive(Default)]
struct Scutes {
    amp: f64,
    /// Widths of the grooves across and along the body, in parts of a scute, and the depth of the ones along it.
    gap: (f64, f64),
    along: f64,
    /// Rise of each scute toward its hind edge, and of its middle ridge.
    shingle: f64,
    keel: f64,
    vary: f64,
    oval: f64,
    salt: f64,
}

impl Scutes {
    fn height(&self, row: f64, col: f64) -> f64 {
        let (iv, iu) = (row.floor(), col.floor());
        let (cv, cu) = (2.0 * (row - iv) - 1.0, 2.0 * (col - iu) - 1.0);
        let hs = (iv * 12.9898 + iu * 78.233 + self.salt * 3.7).sin() * 43758.5453;
        let hs = hs - hs.floor();
        let sv = smoothstep(1.0, 1.0 - 2.0 * self.gap.0, cv.abs());
        let su = smoothstep(1.0, 1.0 - 2.0 * self.gap.1, cu.abs());
        let corner = smoothstep(1.0, 0.82, (cu.powi(4) + cv.powi(4)).powf(0.25));
        let mut plate = sv * (1.0 - self.along * (1.0 - su)) * (1.0 - self.along * (1.0 - corner));
        if self.oval > 0.0 {
            // oval, domed scutes instead of flat tiles
            let e = (cu * cu + cv * cv * 0.8).sqrt();
            plate = plate * (1.0 - self.oval) + self.oval * (1.0 - e.powf(2.5)).clamp(0.0, 1.0).powf(0.6);
        }
        let var = 1.0 + self.vary * (hs - 0.5) * 2.0;
        self.amp * plate * var
            + self.shingle * 0.5 * (cv + 1.0) * plate
            + self.keel * (-(cu / 0.34).powi(2)).exp() * (0.3 + 0.35 * (cv + 1.0)) * plate * var
            - 0.55 * self.amp
    }
}

/// 1 inside the capsules (a, b, r), fading out at 1.25 r (`capsule_w` of `kobold.py`).
fn capsules(p: V3, caps: &[(V3, V3, f64)]) -> f64 {
    caps.iter().fold(0.0, |w, &(a, b, r)| {
        let ba = b - a;
        let t = ((p - a).dot(ba) / (ba.dot(ba) + 1e-12)).clamp(0.0, 1.0);
        w.max(smoothstep(r * 1.25, r * 0.8, (p - (a + ba * t)).len()))
    })
}

/// Capsules (a, b, radius) that hold the limbs, the head, and what has fine scales only.
pub struct Regions {
    pub limbs: Vec<(V3, V3, f64)>,
    pub head: Vec<(V3, V3, f64)>,
    pub fine: Vec<(V3, V3, f64)>,
}

/// Keeled osteoderms down the neck and back, rings of scales round the tail, broad scutes across the belly and throat, and
/// granules with a few keeled tubercles elsewhere.
pub fn scale_pass(cfg: &Cfg, f: &mut Field, sp: &Spine, parts: &Regions, seed: u64) {
    let hide = |d: f64| (d as f32).abs() < 0.45_f32;
    let (mut lo, mut hi) = (V3::splat(f64::INFINITY), V3::splat(f64::NEG_INFINITY));
    let [_, ny, nz] = f.n;
    for (i, d) in f.d.iter().enumerate() {
        if hide(f64::from(*d)) {
            let q = f.lo + v((i / (ny * nz)) as f64, (i / nz % ny) as f64, (i % nz) as f64) * f.h;
            (lo, hi) = (lo.min(q), hi.max(q));
        }
    }
    let axis = Cells::new(&sp.p, 1.0);
    let (g, g_fine) = cfg.choose((0.5, 0.42), (0.85, 0.8));
    let g_tub = cfg.pick(1.25, 1.6);
    let coarse = Sites::new((lo, hi), g, 0.38, seed + 1);
    let small = Sites::new((lo, hi), g_fine, 0.38, seed + 2);
    let tubercles = Sites::new((lo, hi), g_tub, 0.3, seed + 3);
    let granule = |sites: &Sites, p: V3, pitch: f64| {
        let (gap, rel, _) = sites.at(p);
        (1.0 - (rel.len() / (0.62 * pitch)).powi(2)).clamp(0.0, 1.0).sqrt() * smoothstep(0.0, 0.25 * pitch, gap)
    };
    let amp = cfg.pick(0.1, 0.15);
    let back = Scutes {
        amp,
        gap: (0.16, 0.16),
        along: 1.0,
        shingle: 0.03,
        keel: cfg.pick(0.13, 0.16),
        vary: 0.35,
        oval: 0.85,
        salt: 1.0,
    };
    let tail = Scutes { amp, gap: (0.15, 0.13), along: 0.8, shingle: 0.035, vary: 0.25, salt: 2.0, ..Scutes::default() };
    let belly =
        Scutes { amp, gap: (0.13, 0.1), along: 0.5, shingle: cfg.pick(0.06, 0.07), vary: 0.15, salt: 3.0, ..Scutes::default() };
    let throat =
        Scutes { amp: cfg.pick(0.08, 0.13), gap: (0.16, 0.16), along: 1.0, vary: 0.3, oval: 0.5, salt: 4.0, ..Scutes::default() };
    let n_col = cfg.pick(14.0, 10.0);
    f.map(|x, dist| {
        if !hide(dist) {
            return dist;
        }
        let [(i, _)] = axis.nearest::<1>(x);
        let rel = x - sp.p[i];
        let a = rel.dot(sp.t[i]);
        let s = sp.s[i] + a;
        let (xd, xl) = (rel.dot(sp.d[i]), rel.dot(sp.l[i]));
        let (th, r) = (xl.atan2(xd), xd.hypot(xl));
        let row = sp.row[i] + a / sp.pitch[i];
        let w_fine = capsules(x, &parts.fine);
        let w_trunk = (1.0 - capsules(x, &parts.limbs)) * (1.0 - capsules(x, &parts.head));
        // granules and tubercles
        let gran = 0.075 * granule(&coarse, x, g) - 0.04;
        let fine = 0.055 * granule(&small, x, g_fine) - 0.03;
        let (_, rel, value) = tubercles.at(x);
        let rr = rel.len() / (0.42 * g_tub);
        let tub = if value < 0.32 {
            (1.0 - rr * rr).clamp(0.0, 1.0).powf(0.7) * 0.11 * (1.0 + 0.4 * (-(rel[2] / 0.12).powi(2)).exp())
        } else {
            0.0
        };
        let h_gran = gran * (1.0 - w_fine) + fine * w_fine + tub * (1.0 - w_fine) * (0.55 + 0.45 * w_trunk);
        // distances round the body from the middle of the back and of the belly
        let from_back = th * r;
        let sign = if th == 0.0 { 0.0 } else { th.signum() };
        let from_belly = sign * (PI - th.abs()) * r;
        let on_neck = 1.0 - smoothstep(sp.neck - 0.6, sp.neck + 0.6, s);
        let on_tail = smoothstep(sp.root - 0.4, sp.root + 0.9, s);
        let pa = (0.42 * r).clamp(0.62, 1.05) * cfg.pick(1.0, 1.25);
        let h_back = back.height(row, from_back / pa);
        let hb = 1.05 + 1.35 * (1.0 - on_neck); // half width of the osteoderms: narrow on the neck
        let w_back = smoothstep(hb + 0.7, hb - 0.1, from_back.abs()) * (1.0 - on_tail);
        // rings round the tail, keeled on top, fading into granules at the tip
        let keel = cfg.pick(0.1, 0.13) * smoothstep(1.6, 0.6, th.abs());
        let h_tail = Scutes { keel, ..tail }.height(row, th / (2.0 * PI) * n_col);
        let w_tail = on_tail * smoothstep(cfg.pick(0.75, 1.05), cfg.pick(1.05, 1.4), sp.r[i]);
        // belly and throat
        let up_front = on_neck > 0.5;
        let pv = if up_front { cfg.pick(0.44, 0.8) } else { cfg.pick(0.8, 1.05) };
        let pu = if up_front { cfg.pick(0.5, 0.9) } else { cfg.pick(1.0, 1.25) };
        let h_belly = throat.height(s / pv, from_belly / pu) * on_neck + belly.height(s / pv, from_belly / pu) * (1.0 - on_neck);
        let half = if up_front { 1.25 } else { 1.9 };
        let w_belly = smoothstep(half + 0.5, half - 0.2, from_belly.abs()) * (1.0 - on_tail) * smoothstep(-0.2, 0.6, s);
        let w_back = w_back.min(1.0 - w_belly);
        let h_trunk = h_back * w_back + h_belly * w_belly + h_gran * (1.0 - w_back - w_belly);
        let h_trunk = h_tail * w_tail + h_trunk * (1.0 - w_tail);
        dist - (h_trunk * w_trunk + h_gran * (1.0 - w_trunk))
    });
}

/// Muscular leg [hip, knee, ankle] on side sx.
pub fn leg(cfg: &Cfg, [hip, knee, ank]: [V3; 3], sx: f64) -> Vec<Op> {
    let fr = v(0.15 * sx, -1.0, 0.0);
    let thigh = [
        [0.0, 2.0, 2.05, 0.1],
        [0.22, 2.15, 2.25, 0.15],
        [0.55, 1.85, 1.95, 0.1],
        [0.85, 1.35, 1.35, 0.05],
        [1.0, 1.15, 1.18, 0.05],
    ];
    let shin = [
        [0.0, 1.12, 1.15, 0.0],
        [0.18, 1.2, 1.35, -0.25],
        [0.45, 1.05, 1.15, -0.2],
        [0.8, 0.78, 0.8, -0.03],
        [1.0, 0.75, 0.78, 0.0],
    ];
    let along = knee - hip;
    let kf = along.cross(fr).cross(along).unit();
    let kf = if kf.dot(fr) < 0.0 { -kf } else { kf };
    vec![
        add(seg(cfg, hip, knee, fr, &thigh, None), 0.75),
        add(seg(cfg, knee, ank, v(0.0, -1.0, 0.0) - fr * 0.2, &shin, None), 0.35),
        add(Ellipsoid(knee + kf * 0.55, v(0.75, 0.55, 0.8), basis(ank - hip, kf)), 0.35), // kneecap
        add(Ellipsoid(hip + along * 0.55 + v(sx * 0.7, 0.2, 0.0), v(0.9, 1.3, 2.0), basis(along, v(sx, 0.0, 0.0))), 0.6),
    ]
}

/// Arm [shoulder, elbow, wrist].
pub fn arm(cfg: &Cfg, [sh, el, wr]: [V3; 3], front: V3) -> Vec<Op> {
    let upper = [[0.0, 1.45, 1.4, 0.0], [0.25, 1.35, 1.38, 0.08], [0.6, 1.1, 1.2, 0.1], [1.0, 0.85, 0.85, 0.0]];
    let lower = [[0.0, 0.88, 0.88, 0.0], [0.25, 1.02, 0.98, 0.05], [0.6, 0.82, 0.76, 0.02], [1.0, 0.62, 0.52, 0.0]];
    vec![
        add(seg(cfg, sh, el, front, &upper, None), 0.6),
        add(seg(cfg, el, wr, front, &lower, None), 0.35),
        add(Ellipsoid(el + bend_out(sh, el, wr) * 0.25, v(0.6, 0.6, 0.7), basis(wr - sh, front)), 0.35), // elbow
    ]
}

/// Knuckled toe along d with a scute over each joint and a curved talon: its flesh, and what goes on after the skin.
#[allow(clippy::too_many_arguments)]
fn toe(cfg: &Cfg, base: V3, d: V3, up: V3, lens: [f64; 3], r: f64, talon: f64, body: &mut Vec<Op>, post: &mut Vec<Op>) {
    let (mut p, d) = (base, d.unit());
    let side = d.cross(up).unit();
    for (i, l) in lens.into_iter().enumerate() {
        let dd = (d + up * [0.18, -0.05, -0.16][i]).unit();
        let q = p + dd * l;
        let rr = r * (1.0 - 0.13 * i as f64);
        let prof = [[0.0, rr * 1.12, rr * 1.02, 0.03], [0.5, rr * 0.9, rr * 0.82, 0.0], [1.0, rr, rr * 0.92, 0.02]];
        body.push(add(seg(cfg, p, q, up, &prof, None), 0.08));
        let uu = up.perp(dd);
        let size = v(rr * 0.98, cfg.pick(0.16, 0.3), l * 0.4);
        post.push(add(Ellipsoid(p + (q - p) * 0.55 + uu * rr * 0.7, size, M3([uu.cross(dd), uu, dd])), 0.06));
        p = q;
    }
    let mut dt = (d - up * 0.1).unit();
    let (r0, tip) = (cfg.r_feature(r * 0.78), cfg.tip(0.07));
    let at = |i: usize| r0 + (tip - r0) * (i as f64 / 4.0).powf(1.6);
    for i in 0..4 {
        let t = -(14.0 + 6.0 * i as f64).to_radians();
        dt = (dt * t.cos() + side.cross(dt) * t.sin() + side * side.dot(dt) * (1.0 - t.cos())).unit();
        let q = p + dt * talon / 4.0;
        post.push(add(Cone(p, q, at(i), at(i + 1)), if i == 0 { 0.05 } else { 0.0 }));
        p = q;
    }
}

/// Flat foot under the ankle `a` with four splayed toes on the ground at height g: its flesh, and the scutes and claws that go
/// on after the skin.
pub fn foot(cfg: &Cfg, a: V3, fwd: V3, g: f64, s: f64) -> (Vec<Op>, Vec<Op>) {
    let fw = v(fwd[0], fwd[1], 0.0).unit();
    let sd = fw.cross(UP);
    let m = basis(UP, fw);
    let at = |z: f64| v(a[0], a[1], g + z);
    let mut body = vec![
        add(Ellipsoid(at(0.72) - fw * 0.1, v(1.15, 1.7, 0.78) * s, m), 0.6),
        add(Ellipsoid(at(0.55) + fw * 1.5 * s, v(1.3, 1.25, 0.55) * s, m), 0.45),
    ];
    let mut post = Vec::new();
    let ball = at(0.0) + fw * 2.0 * s;
    let r = cfg.pick(0.4, 0.5) * s;
    for x in [-0.75_f64, -0.25, 0.25, 0.75] {
        let dv = (fw + sd * x * 0.5).unit();
        let ln = (1.0 - 0.18 * x.abs() - if x < -0.5 { 0.08 } else { 0.0 }) * s;
        let st = ball + sd * x * 0.62 * s + UP * (r * 0.95) - dv * 0.3;
        toe(cfg, st, dv, UP, [ln * 0.75, ln * 0.6, ln * 0.45], r, 0.85 * s, &mut body, &mut post);
    }
    // plates across the instep, from the toes back toward the ankle
    for j in 0..4 {
        let t = 1.6 - 0.45 * j as f64;
        let q = at(0.0) + fw * t * s + UP * (1.02 + 0.4 * (1.6 - t) / 1.6);
        let size = v((0.8 - 0.04 * j as f64) * s, 0.26, cfg.pick(0.12, 0.22));
        post.push(add(Cuboid(q, size, cfg.pick(0.1, 0.2), basis(UP * 0.9 + fw * 0.45, fw)), 0.08));
    }
    let dw = at(0.95) - sd * 0.95 * s + fw * 0.35;
    post.push(add(Cone(dw, dw - sd * 0.45 + fw * 0.2 - UP * 0.35, cfg.r_feature(0.25), cfg.tip(0.08)), 0.05));
    (body, post)
}

/// Keeled scute of a crest: a flat blade from `base` to `tip`, `r` its half widths there, t = (thickness of the midline at the
/// root, the same at the tip, thickness of the edges), in the plane of `side`, its edges rounded by `round`.
pub struct Scute {
    base: V3,
    tip: V3,
    r: (f64, f64),
    t: (f64, f64, f64),
    round: f64,
    m: M3,
}

impl Scute {
    pub fn new(base: V3, tip: V3, r: (f64, f64), t: (f64, f64, f64), side: V3, round: f64) -> Scute {
        Scute { base, tip, r, t, round, m: basis(tip - base, side) }
    }
}

impl Prim for Scute {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.r.0.max(self.t.0));
        (self.base.min(self.tip) - r, self.base.max(self.tip) + r)
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.m.inv(p - self.base);
        let l = (self.tip - self.base).len();
        let h = (q[2] / l).clamp(0.0, 1.0);
        let w = self.r.0 + (self.r.1 - self.r.0) * h;
        let wide = q[1].hypot(q[2] - h * l) - w + self.round;
        let mid = interp(h, &[0.0, 1.0], &[self.t.0, self.t.1]);
        let e = (q[1].abs() / w.max(1e-6)).clamp(0.0, 1.0);
        let half = 0.5 * (mid + (self.t.2 - mid) * e * e).max(self.t.2);
        let thick = (q[0].abs() - half) * 0.85 + self.round;
        wide.max(0.0).hypot(thick.max(0.0)) + wide.max(thick).min(0.0) - self.round
    }
}

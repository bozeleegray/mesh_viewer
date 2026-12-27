//! Parts of the Ghoul (`ghoul.py`) that other undead share: limb segments, foot, head, ragged cloth, headstone. Its hands are in
//! `kits::claws`.
use crate::Cfg;
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::claws::{digit, hand, rot_axis};
use crate::kits::prims::MuscleSeg;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Func, Op, Prim, add, sub};
use std::f64::consts::TAU;

/// Tapered tube along a dense point list.
pub fn chain(ops: &mut Vec<Op>, pts: &[V3], r0: f64, r1: f64, k: f64) {
    let n = (pts.len() - 1) as f64;
    let r = |i: usize| r0 + (r1 - r0) * i as f64 / n;
    ops.extend(pts.windows(2).enumerate().map(|(i, w)| add(Cone(w[0], w[1], r(i), r(i + 1)), k)));
}

/// Columns (x, y, z) with z along `z` and y as close as possible to `y_hint`.
pub fn frame(z: V3, y_hint: V3) -> M3 {
    let z = z.unit();
    let y = y_hint.perp(z);
    M3([y.cross(z), y, z])
}

/// Limb segment from a to b whose section follows the rows (t, half width, half depth, offset toward the front).
pub fn seg(cfg: &Cfg, a: V3, b: V3, front: V3, prof: &[[f64; 4]], r_min: Option<f64>) -> MuscleSeg {
    MuscleSeg::new(a, b, front, prof, r_min.unwrap_or(cfg.pick(0.29, 0.5)))
}

/// Unit vector from the middle of a-b toward the joint j: the outside of the bend at j.
pub fn bend_out(a: V3, j: V3, b: V3) -> V3 {
    (j - (a + b) * 0.5).unit()
}

/// Long bony foot on its toes: heel bone behind the raised ankle, malleoli (the higher one on the side `inner`), a tendon-ridged
/// instep from the ankle to the ball, and four knuckled clawed toes lying forward on the ground at `top_z`, tips dug in.
pub fn foot(cfg: &Cfg, ops: &mut Vec<Op>, ankle: V3, ball: V3, fwd: V3, top_z: f64, inner: f64) {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let sd = v(-f[1], f[0], 0.0);
    let ax = (ball - ankle).unit();
    let top = if ax[2] < -0.8 { (-f + UP * 0.6).perp(ax) } else { UP.perp(ax) };
    let len = (ball - ankle).len();
    let prof = [[0.0, 0.42, 0.4, -0.05], [0.3, 0.46, 0.34, 0.0], [0.75, 0.55, 0.3, 0.0], [1.0, 0.62, 0.3, 0.0]];
    ops.push(add(seg(cfg, ankle, ball, top, &prof, None), 0.22));
    // heel bone (calcaneus) behind and below the ankle, Achilles tendon inserts on it
    let heel = ankle - top * 0.2 - ax * 0.05 + (ankle - ball) / len.max(1e-6) * 0.25;
    ops.push(add(Ellipsoid(heel, v(0.34, 0.3, 0.5), frame((ankle - ball + top * 0.5).unit(), sd)), 0.2));
    for sx in [-1.0, 1.0] {
        let c = ankle + sd * sx * 0.38 + ax * (if sx == inner { 0.05 } else { -0.08 });
        ops.push(add(Ellipsoid(c, v(cfg.r_feature(0.18), 0.22, 0.26), frame(ax, sd)), 0.1));
    }
    let tr = cfg.pick(0.09, 0.42);
    let rr = cfg.pick(0.3, 0.5);
    for a in [-1.5_f64, -0.5, 0.5, 1.5] {
        let d = (rot_axis(f, UP, a * 12.0) + v(0.0, 0.0, 0.05)).unit();
        let mut st = ball + sd * a * 0.36 + d * 0.15;
        st[2] = st[2].max(top_z + rr * 0.95);
        // extensor tendon over the instep to each toe
        ops.push(add(Cone(ankle + top * 0.32 + sd * a * 0.08, st + UP * rr * 0.75, tr, tr), 0.12));
        let n0 = 0.62 - 0.08 * a.abs();
        digit(cfg, ops, st, d, UP.cross(d), &[n0, n0 * 0.72], rr * 1.02, 26.0, 0.7, 45.0, UP);
    }
}

/// Ghoul head at `hc` looking along `hf` with up `hu`: (adds, cuts, details).
pub fn head(cfg: &Cfg, hc: V3, hf: V3, hu: V3, skin: impl Fn(V3) -> f64 + Send + Sync + 'static) -> (Vec<Op>, Vec<Op>, Vec<Op>) {
    let hs = hf.cross(hu).unit();
    let hs = if hs[0] > 0.0 { hs } else { -hs };
    let m = M3([hs, hf, hu]);
    let pp = |x: f64, y: f64, z: f64| hc + hs * x + hf * y + hu * z;
    let ell = |c: V3, x: f64, y: f64, z: f64| Ellipsoid(c, v(x, y, z), m);
    let (rf, fp) = (|r: f64| cfg.r_feature(r), |a: f64, b: f64| cfg.pick(a, b));
    let mut on = vec![
        add(Displace(ell(pp(0.0, -0.5, 0.48), 1.32, 1.85, 1.42), skin, 0.06), 0.0), // long cranium
        add(ell(pp(0.0, 0.72, -0.35), 1.0, 0.85, 0.92), 0.45),                      // face
    ];
    for sx in [-1.0, 1.0] {
        // brow ridge in two arcs, inner ends lower: a scowl
        on.push(add(Ellipsoid(pp(sx * 0.5, 1.22, 0.4), v(0.56, 0.3, 0.2), m * rot(0.0, sx * 14.0, 0.0)), 0.22));
    }
    on.push(add(ell(pp(0.0, 1.32, 0.28), 0.26, 0.24, 0.2), 0.15)); // glabella
    on.push(add(ell(pp(0.0, 1.0, -0.92), 0.62, 0.44, 0.34), 0.3)); // maxilla
    on.push(add(ell(pp(0.0, 0.1, -1.6), 0.8, 0.8, 0.85), 0.4)); // throat
    for sx in [-1.0, 1.0] {
        on.push(add(ell(pp(sx * 0.86, 1.05, -0.3), 0.36, 0.3, 0.22), 0.18)); // cheekbones
        on.push(add(Cone(pp(sx * 0.98, 0.9, -0.33), pp(sx * 1.22, -0.05, -0.28), rf(0.2), rf(0.17)), 0.15)); // zygomatic arch
        // mandible: ramus from the hinge down to the angle, body forward to the chin
        let (hinge, angle) = (pp(sx * 0.98, -0.1, -0.62), pp(sx * 0.88, 0.2, -2.2));
        let size = v(fp(0.3, 0.5), 0.45, 0.5 * (angle - hinge).len() + 0.2);
        on.push(add(Ellipsoid((hinge + angle) * 0.5 + hf * 0.12, size, frame((angle - hinge).unit(), hf)), 0.18)); // ramus plate
        on.push(add(Cone(angle, pp(sx * 0.3, 1.05, -2.75), fp(0.3, 0.5), fp(0.28, 0.5)), 0.15));
    }
    on.push(add(ell(pp(0.0, 0.5, -2.45), 0.6, 0.62, 0.24), 0.2)); // jaw floor
    on.push(add(ell(pp(0.0, 1.1, -2.8), 0.3, 0.22, 0.22), 0.2)); // pointed chin
    on.push(add(ell(pp(0.0, 0.6, -2.85), 0.22, 0.24, 0.2), 0.15)); // Adam's apple below the jaw
    let mut cut = Vec::new();
    // pointed ears laid back close to the skull
    for sx in [-1.0, 1.0] {
        let b0 = pp(sx * 1.25, -0.25, 0.0);
        let tip = pp(sx * 2.25, -1.75, 0.85);
        let e = (tip - b0).unit();
        let nrm = (hf * 0.8 + hs * sx * 0.5).perp(e);
        let me = M3([nrm.cross(e).unit(), nrm, e]);
        let ll = (tip - b0).len();
        let t = fp(0.34, 0.55);
        on.push(add(Ellipsoid(b0 + e * ll * 0.3, v(0.55, t, ll * 0.36), me), 0.22));
        for (fr, wd) in [(0.55, 0.42), (0.72, 0.3), (0.86, 0.2), (0.96, 0.12)] {
            // leaf blade narrowing to a point
            let size = v(f64::max(wd, fp(0.0, 0.5)), fp(t * (1.0 - 0.2 * fr), t), ll * 0.16);
            on.push(add(Ellipsoid(b0 + e * ll * fr, size, me), 0.12));
        }
        on.push(add(Ellipsoid(b0 + e * ll * 0.08 + nrm * 0.05, v(0.2, 0.22, 0.3), me), 0.1)); // earlobe root
        cut.push(sub(Ellipsoid(b0 + e * ll * 0.38 + nrm * (t * 0.5 + fp(0.22, 0.4)), v(0.3, 0.24, ll * 0.26), me), 0.08));
    }
    // cuts: temple hollows, sunken cheeks, deep almond eye sockets, open mouth, nasal cavity, brow furrows
    for sx in [-1.0, 1.0] {
        cut.push(sub(ell(pp(sx * 1.4, 0.5, 0.1), 0.28, 0.55, 0.42), 0.3));
        cut.push(sub(ell(pp(sx * fp(1.16, 1.3), 0.8, -1.05), 0.34, 0.52, 0.42), 0.3));
        let c = pp(sx * 0.47, fp(1.45, 1.55), 0.0);
        cut.push(sub(Ellipsoid(c, v(0.42, 0.52, 0.25), m * rot(0.0, -sx * 14.0, 0.0)), 0.16));
    }
    cut.push(sub(ell(pp(0.0, 1.22, -1.82), 0.54, 0.95, 0.52), 0.1)); // mouth
    cut.push(sub(ell(pp(0.0, 1.64, -0.55), 0.24, 0.36, 0.26), 0.06)); // nasal cavity
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            cut.push(sub(Cone(pp(sx * 0.11, 1.8, -0.62), pp(sx * 0.2, 1.68, -0.4), 0.075, 0.075), 0.02)); // slit nostrils
        }
        for z in [0.98, 1.22] {
            // forehead furrows
            let pts: Vec<V3> = linspace(-0.7, 0.7, 7).map(|x| pp(x, 0.92 + 0.18 * (1.0 - x * x), z)).collect();
            cut.extend(pts.windows(2).map(|w| sub(Cone(w[0] + hf * 0.32, w[1] + hf * 0.32, 0.065, 0.065), 0.03)));
        }
    }
    // details after the cuts: small eyes sunk deep in the sockets, rotted nasal bridge, teeth, tongue
    let mut det: Vec<Op> = [-1.0, 1.0].map(|sx| add(ell(pp(sx * 0.47, 1.0, -0.02), 0.17, 0.14, 0.12), 0.05)).into();
    det.push(add(ell(pp(0.0, 1.47, -0.1), 0.15, 0.13, 0.3), 0.12)); // nasal bridge stub
    let (root, tip) = (fp(0.2, 0.5), fp(0.08, 0.48));
    for (i, a) in [-66.0_f64, -36.0, -12.0, 12.0, 36.0, 66.0].into_iter().enumerate() {
        // upper needle teeth, longest at the canines, pointing down
        let a = a.to_radians();
        let ln = if i == 1 || i == 4 { 0.42 } else { 0.32 };
        let b = pp(0.5 * a.sin(), 0.86 + 0.56 * a.cos(), -1.16);
        det.push(add(Cone(b, b - hu * ln + hf * 0.03, root, tip), 0.02));
    }
    for a in [-55.0_f64, -20.0, 20.0, 55.0] {
        // lower teeth on the mandible, pointing up
        let a = a.to_radians();
        let b = pp(0.44 * a.sin(), 0.88 + 0.54 * a.cos(), -2.38);
        det.push(add(Cone(b, b + hu * 0.34 + hf * 0.02, root, tip), 0.02));
    }
    det.push(add(ell(pp(0.03, 0.85, -2.25), 0.36, 0.6, 0.15), 0.1)); // tongue in the jaw
    (on, cut, det)
}

/// Shape of a hanging cloth (`flap`): it cups round the body by `cup` u^2 and leans outward by `lean` per mm of depth; the
/// hem is ragged by `jag`.
#[derive(Clone, Copy)]
pub struct Hang {
    pub cup: f64,
    pub lean: f64,
    pub jag: f64,
}

impl Default for Hang {
    fn default() -> Hang {
        Hang { cup: 0.0, lean: 0.0, jag: 0.3 }
    }
}

/// Hanging cloth sheet, `size` = (length, half width at the top, half width at the hem), thickness t: its top centre at `top`, s
/// the lateral axis, falling straight down with n its outward normal. `folds` = (depth, number) of pipe folds that deepen
/// toward the hem.
#[allow(clippy::too_many_arguments)]
pub fn flap(top: V3, s: V3, n: V3, size: (f64, f64, f64), t: f64, folds: (f64, f64), seed: u64, hang: Hang) -> impl Prim + 'static {
    let ((len, w0, w1), (amp, nf), Hang { cup, lean, jag }) = (size, folds, hang);
    let dn = -UP;
    let s = s.perp(dn);
    let n = n.perp(dn).perp(s);
    let mut rng = Rng::new(seed);
    let fr = [1.0, 1.9, 3.1].map(|q| (q, rng.uniform(0.0, 6.28)));
    let wl = 2.0 * w1 / nf;
    let hj = [(2.2, 3.4), (4.2, 5.6)].map(|(a, b)| (rng.uniform(a, b), rng.uniform(0.0, 6.28)));
    let ext = V3::splat(w1.max(len) + amp + 1.0);
    let f = move |p: V3| {
        let p = p - top;
        let (u, v, w) = (p.dot(s), p.dot(dn), p.dot(n));
        let vv = (v / len).clamp(0.0, 1.0);
        let ph = TAU * u / wl;
        let fold = 0.7 * (ph + fr[0].1).sin() + 0.3 * (fr[1].0 * ph + fr[1].1).sin();
        let dfold = (0.7 * (ph + fr[0].1).cos() + 0.3 * fr[1].0 * (fr[1].0 * ph + fr[1].1).cos()) * TAU / wl;
        let hw = w0 + (w1 - w0) * vv;
        let a = amp * (0.2 + 0.8 * vv) * (1.0 - (u.abs() / hw).powi(4)).clamp(0.0, 1.0); // folds flatten out at the cut sides
        let surf = lean * v.max(0.0) - cup * u * u + a * fold;
        let slope = (1.0 + (a * dfold - 2.0 * cup * u).powi(2)).sqrt();
        let dslab = (w - surf).abs() / slope - t * 0.5;
        let du = u.abs() - hw;
        let hem = len + jag * (0.55 * (hj[0].0 * u + hj[0].1).sin() + 0.45 * (hj[1].0 * u + hj[1].1).sin().abs() - 0.5)
            - 0.25 * jag * (u / w1).powi(2);
        // rounded rim: the cut sides and hem meet the cloth faces in a rolled edge, not a knife edge
        let rr = t * 0.45;
        let (q1, q2) = (dslab + rr, du.max((-v).max(v - hem)) + rr);
        q1.max(0.0).hypot(q2.max(0.0)) + q1.max(q2).min(0.0) - rr
    };
    Func(f, top - ext, top + ext)
}

/// Round-topped slab: width 2w, thickness 2t, straight sides up to `hgt`, then a semicircular top.
pub fn headstone(c: V3, r: M3, w: f64, t: f64, hgt: f64) -> impl Prim + 'static {
    let ext = V3::splat(w + hgt + t + 2.0);
    let f = move |p: V3| {
        let l = r.inv(p - c);
        let side = if l[2] > hgt { l[0].hypot(l[2] - hgt) - w } else { l[0].abs() - w };
        side.max(-l[2] - 1.5).max(l[1].abs() - t)
    };
    Func(f, c - ext, c + ext)
}

/// A part reflected in the plane x = 0.
struct Mirror(Box<dyn Prim>);

impl Prim for Mirror {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.0.bbox();
        (v(-hi[0], lo[1], lo[2]), v(-lo[0], hi[1], hi[2]))
    }
    fn at(&self, p: V3) -> f64 {
        self.0.at(v(-p[0], p[1], p[2]))
    }
}

/// Blunt the needle tips of the talons: no cone end thinner than `r_min`.
pub fn sturdy(ops: &mut [Op], r_min: f64) {
    ops.iter_mut().for_each(|o| o.prim.thicken(r_min));
}

/// `claws::hand` is a right hand: a left one, built at the mirrored place and reflected.
#[allow(clippy::too_many_arguments)]
pub fn left_hand(cfg: &Cfg, ops: &mut Vec<Op>, wrist: V3, fwd: V3, palm_n: V3, s: f64, spread: f64, curl: f64, talon: f64, thumb_curl: f64) {
    let m = |p: V3| v(-p[0], p[1], p[2]);
    let mut o = Vec::new();
    hand(cfg, &mut o, m(wrist), m(fwd), m(palm_n), s, spread, curl, talon, thumb_curl);
    sturdy(&mut o, cfg.pick(0.26, 0.5));
    ops.extend(o.into_iter().map(|o| Op { prim: Box::new(Mirror(o.prim)), ..o }));
}

/// Wasted arm from the shoulder `s0` over the elbow e to the wrist w (`_arm` of `ghast_gravecaller.py`).
#[allow(clippy::too_many_arguments)]
pub fn arm(cfg: &Cfg, ops: &mut Vec<Op>, s0: V3, e: V3, w: V3, skin: impl Fn(V3) -> f64 + Send + Sync + Clone + 'static, lat_ref: V3, s: f64) {
    let (ad, fd) = ((e - s0).unit(), (w - e).unit());
    let out = bend_out(s0, e, w);
    let sc = |rows: [[f64; 4]; 5]| rows.map(|[t, a, b, o]| [t, a * s, b * s, o * s]);
    let upper = [[0.0, 0.62, 0.62, 0.0], [0.2, 0.56, 0.56, 0.0], [0.48, 0.45, 0.48, 0.04], [0.82, 0.36, 0.38, 0.0], [1.0, 0.45, 0.36, -0.04]];
    ops.push(add(Displace(seg(cfg, s0, e, -out, &sc(upper), None), skin.clone(), 0.05), 0.25));
    let lat = lat_ref.perp(ad);
    ops.push(add(Ellipsoid(s0 + ad * 0.55 * s + lat * 0.2 * s, v(0.55, 0.45, 0.95) * s, frame(ad, lat)), 0.3));
    let lower = [[0.0, 0.45, 0.42, 0.0], [0.2, 0.54, 0.47, 0.06], [0.5, 0.42, 0.38, 0.02], [0.85, 0.34, 0.31, 0.0], [1.0, 0.36, 0.31, 0.0]];
    ops.push(add(Displace(seg(cfg, e, w, -out, &sc(lower), None), skin, 0.05), 0.2));
    let oc = out.perp(fd);
    ops.push(add(Ellipsoid(e + oc * 0.3 * s, v(0.24, 0.22, 0.36) * s, frame((fd - ad).unit(), oc)), 0.1));
    let (a, b) = (e + oc * 0.3 * s + fd * 0.4, w + oc * 0.22 * s - fd * 0.25);
    ops.push(add(Cone(a, b, cfg.pick(0.14, 0.42), cfg.pick(0.13, 0.4)), 0.12));
}

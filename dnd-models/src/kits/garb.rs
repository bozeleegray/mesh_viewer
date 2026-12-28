//! Dresses, aprons, hanging cloth and hunting gear. From `detailed/folk.py` and `detailed/arcanaloth.py` (sleeve).
use crate::Cfg;
use crate::geom::{M3, UP, V3, basis, linspace, modulo, v};
use crate::kits::folk::Union;
use crate::kits::limbs::{FlatCone, chain};
use crate::kits::prims::{Diff, Plane, Slab};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, add, rod, sub};
use std::f64::consts::PI;

/// Hanging panel of cloth or hide centered on x0, folded along Y in vertical folds that deepen and widen toward a ragged
/// hem. half, y, z: half width, middle and height at the top and at the hem; `folds`: spacing, depth, phase.
pub struct Drape {
    pub x0: f64,
    pub half: (f64, f64),
    pub y: (f64, f64),
    pub z: (f64, f64),
    pub t: f64,
    pub folds: (f64, f64, f64),
    /// Depth and frequency of the ragged hem.
    pub rag: (f64, f64),
    noise: [Noise2; 2],
}

impl Drape {
    pub fn new(x0: f64, half: (f64, f64), y: (f64, f64), z: (f64, f64), t: f64, seed: u64, folds: (f64, f64, f64)) -> Drape {
        Drape { x0, half, y, z, t, folds, rag: (0.8, 1.25), noise: [seed, seed + 5].map(|s| Noise2::new(1.0, s)) }
    }
    /// Middle of the cloth at (x, z), and how far down that is (0 at the top, 1 at the hem).
    fn middle(&self, x: f64, z: f64) -> (f64, f64) {
        let s = ((self.z.0 - z) / (self.z.0 - self.z.1)).clamp(0.0, 1.25);
        let (spacing, depth, phase) = self.folds;
        let wob = &self.noise[1];
        let ph = 2.0 * PI * x / (spacing * (0.75 + 0.45 * s)) + phase + wob.at(x / 1.2, z / 4.0);
        let amp = depth * (s + 0.04).sqrt() * (0.75 + 0.45 * wob.at(x / 0.9 + 7.0, z / 2.5 + 3.0));
        (self.y.0 + (self.y.1 - self.y.0) * s + amp * ph.sin(), s)
    }
}

impl Prim for Drape {
    fn bbox(&self) -> (V3, V3) {
        let m = self.folds.1 + self.t + 0.6;
        let lo = v(self.x0 - self.half.1 - 1.0, self.y.0.min(self.y.1) - m, self.z.1 - 1.6);
        (lo, v(self.x0 + self.half.1 + 1.0, self.y.0.max(self.y.1) + m, self.z.0 + 0.6))
    }
    fn at(&self, p: V3) -> f64 {
        let (x, z) = (p[0] - self.x0, p[2]);
        let (y, s) = self.middle(x, z);
        let e = 0.03;
        let gx = (self.middle(x + e, z).0 - self.middle(x - e, z).0) / (2.0 * e);
        let gz = (self.middle(x, z + e).0 - self.middle(x, z - e).0) / (2.0 * e);
        let across = (p[1] - y).abs() / (1.0 + gx * gx + gz * gz).sqrt() - self.t / 2.0;
        let side = x.abs() - (self.half.0 + (self.half.1 - self.half.0) * s);
        let hem = self.z.1 + self.rag.0 * self.noise[0].at(x * self.rag.1, 3.0);
        let q = v(across, side, (hem - z).max(z - self.z.0)) + V3::splat(0.3 * self.t);
        q.max(V3::splat(0.0)).len() + q[0].max(q[1]).max(q[2]).min(0.0) - 0.3 * self.t
    }
}

/// Solid closed skirt round the vertical axis through c: radii rx, ry at z_top, growing by `flare` per mm downward;
/// tubular folds (depth, count) that deepen toward the hem; hem at z_bot, waving by `hem_amp`, with a rolled bead.
#[derive(Clone)]
pub struct Dress {
    pub c: V3,
    pub rx: f64,
    pub ry: f64,
    pub z_top: f64,
    pub z_bot: f64,
    pub flare: f64,
    pub folds: (f64, f64),
    pub hem_amp: f64,
    pub bead: f64,
    pub back_bulge: f64,
}

impl Dress {
    /// Radius at the angle th (0 = front) and depth below the waist.
    pub fn rc(&self, th: f64, depth: f64) -> f64 {
        let ramp = (depth / (self.z_top - self.z_bot).max(1e-6)).clamp(0.0, 1.0);
        let r0 = 1.0 / (th.sin() / self.rx).hypot(th.cos() / self.ry);
        let ripple = ((0.5 * self.folds.1 * th + 0.35).sin().abs() - 0.64) * ramp.powf(0.7);
        let back = self.back_bulge * (-th.cos()).clamp(0.0, 1.0).powi(2) * ramp;
        r0 + self.flare * depth + 2.0 * self.folds.0 * ripple + back
    }
}

impl Dress {
    /// Distance, with the skirt turned by `yaw` radians, its hem raised by `torn(angle)` and hollowed (depth from the
    /// outside, height above the hem).
    fn sdf(&self, p: V3, yaw: f64, torn: impl Fn(f64) -> f64, hollow: (f64, f64)) -> f64 {
        let (x, y, z) = (p[0] - self.c[0], p[1] - self.c[1], p[2]);
        let th = x.atan2(-y) - yaw;
        let rc = self.rc(th, (self.z_top - z).max(0.0));
        let r = x.hypot(y);
        // np.round: halves go to the even number
        let hem = self.z_bot + self.hem_amp * ((self.folds.1 / 2.0).round_ties_even() * th + 1.3).sin() + torn(th);
        let d = ((r - rc) * 0.85).max(hem - z).max(z - self.z_top);
        let bead = (r - rc + 0.15 * self.bead).hypot(z - hem - self.bead) - self.bead;
        let d = d.min(bead.max(z - self.z_top));
        if hollow.0 > 0.0 { d.max(-(r - (rc - hollow.0)).max(z - (hem + hollow.1))) } else { d }
    }
}

impl Prim for Dress {
    fn bbox(&self) -> (V3, V3) {
        let r = self.rx.max(self.ry) + self.flare * (self.z_top - self.z_bot) + self.folds.0 + self.bead + self.back_bulge + 0.5;
        let c = self.c;
        (v(c[0] - r, c[1] - r, self.z_bot - self.hem_amp - self.bead - 0.2), v(c[0] + r, c[1] + r, self.z_top + 0.2))
    }
    fn at(&self, p: V3) -> f64 {
        self.sdf(p, 0.0, |_| 0.0, (0.0, 0.0))
    }
}

/// A skirt round a vertical axis.
pub trait Skirt: Prim {
    /// A point of the axis.
    fn middle(&self) -> V3;
}

impl Skirt for Dress {
    fn middle(&self) -> V3 {
        self.c
    }
}

impl Skirt for Gown {
    fn middle(&self) -> V3 {
        self.dress.c
    }
}

/// A `Dress` with a ragged hem, turned by `yaw` degrees or hollow under the hem.
#[derive(Clone)]
pub struct Gown {
    pub dress: Dress,
    ragged: f64,
    noise: Noise3,
    yaw: f64,
    hollow: (f64, f64),
}

/// The dress has the measures of the gown.
impl std::ops::Deref for Gown {
    type Target = Dress;
    fn deref(&self) -> &Dress {
        &self.dress
    }
}

impl Gown {
    pub fn new(dress: Dress, ragged: f64, seed: u64, yaw: f64, hollow: (f64, f64)) -> Gown {
        Gown { dress, ragged, noise: Noise3::new(0.9, seed), yaw: yaw.to_radians(), hollow }
    }
}

impl Prim for Gown {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.dress.bbox();
        (lo - v(0.0, 0.0, self.ragged), hi)
    }
    fn at(&self, p: V3) -> f64 {
        let torn =
            |th: f64| if self.ragged > 0.0 { self.ragged * self.noise.at(v(th.cos() * 3.0, th.sin() * 3.0, 0.0)) } else { 0.0 };
        self.dress.sdf(p, self.yaw, torn, self.hollow)
    }
}

/// Soft undulation of cloth in a band round the surface, fading out near the (point, radius) pairs of `clear`.
pub fn cloth_noise(f: &mut Field, seed: u64, amp: f64, cell: f64, clear: &[(V3, f64)]) {
    let n = Noise3::new(cell, seed);
    let w = |p: V3| clear.iter().map(|&(c, r)| (((p - c).len() - r) / 0.8).clamp(0.0, 1.0)).product::<f64>();
    f.ripple(0.5, |p| amp * w(p) * n.at(p));
}

/// Flat strip of cloth, w wide and t thick, laid over surface points no farther apart than 2.5 mm, its width turned across
/// the path (`strip_along` of `tailor.py`).
pub fn strip_along(f: &mut Field, pts: &[V3], w: f64, t: f64, k: f64) {
    for q in pts.windows(2) {
        let (a, l) = (q[0], (q[1] - q[0]).len());
        if l > 2.5 {
            continue;
        }
        // pieces of 0.45 mm at most, whose boxes overlap into one smooth strip
        let n = (l / 0.45).ceil().max(1.0);
        let step = (q[1] - a) / n;
        for i in 0..n as usize {
            let m = a + step * (i as f64 + 0.5);
            let normal = f.normal(m);
            f.add(
                Cuboid(
                    m + normal * (0.5 * t),
                    v(0.5 * w, 0.5 * t, 0.5 * l / n + 0.08),
                    (0.45 * t).min(0.12),
                    basis(step, normal),
                ),
                k,
            );
        }
    }
}

/// Raised apron panel on the front of a Dress: the dress grown by t, kept inside |x - cx| < x_half,
/// in front of the plane y = front_y and between z_bot and z_top (rounded corners).
pub fn apron_ops(dress: &(impl Skirt + Clone + 'static), x_half: f64, z_top: f64, z_bot: f64, front_y: f64, t: f64, k: f64) -> Op {
    let cx = dress.middle()[0];
    let (lo, hi) = dress.bbox();
    let dress = dress.clone();
    let panel = move |p: V3| {
        let (x, y, z) = (p[0], p[1], p[2]);
        let d = dress.at(p) - t;
        let bx = ((x - cx).abs() - x_half).max(y - front_y).max((z - z_top).max(z_bot - z));
        d.max(bx)
    };
    add(Func(panel, lo, hi), k)
}

/// Arrow: shaft, a knapped (crude) or forged head, and two or three ragged vanes.
pub fn arrow_ops(cfg: &Cfg, nock: V3, d: V3, length: f64, s: f64, crude: bool, seed: u64, head: bool, fletch: bool) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let d = d.unit();
    let r = cfg.r_haft(0.45 * s);
    let tipb = nock + d * length;
    let up = if d[2].abs() < 0.9 { UP } else { v(1.0, 0.0, 0.0) };
    let side = d.cross(up).unit();
    let th = cfg.pick(0.7, 1.05);
    let mut ops = vec![add(rod(nock, tipb, r), 0.04), add(Sphere(nock - d * 0.05, r * 1.12), 0.04)];
    if head {
        let w = 0.55 * s * (if crude { rng.uniform(0.85, 1.15) } else { 1.0 });
        ops.push(add(FlatCone::new(tipb - d * 0.15, tipb + d * 1.3 * s, w, cfg.tip(0.12), th, side).rounded(0.2), 0.06));
        // binding wraps behind the head
        if crude {
            ops.push(add(rod(tipb - d * 0.5 * s, tipb, r * 1.25), 0.04));
        }
    }
    if fletch {
        let uu = side.cross(d).unit();
        for k in 0..3 {
            let a = ((90 + 120 * k) as f64).to_radians() + (if crude { rng.uniform(-0.2, 0.2) } else { 0.0 });
            let rad = uu * a.cos() + side * a.sin();
            let p0 = nock + d * 0.45 * s + rad * r * 0.7;
            let p1 = nock + d * 1.9 * s + rad * r * 0.7;
            let p2 = nock + d * 0.6 * s + rad * (r + 0.75 * s * (if crude { rng.uniform(0.8, 1.1) } else { 1.0 }));
            ops.push(add(Slab([p0, p1, p2], th), 0.04));
        }
    }
    ops
}

/// Strung shortbow (self bow with recurved tips): grip centre, limb axis `up`, `back` points from
/// the belly toward the string. draw: string pulled back this far at its middle (0 = braced).
/// Returns (ops, (top tip, bottom tip, string middle)).
pub fn bow_ops(
    cfg: &Cfg,
    grip: V3,
    up: V3,
    back: V3,
    length: f64,
    s: f64,
    draw: f64,
    string_to: Option<V3>,
) -> (Vec<Op>, (V3, V3, V3)) {
    let (g, u) = (grip, up.unit());
    let bk = (back - u * back.dot(u)).unit();
    let half = length / 2.0;
    // grip
    let mut ops = vec![add(Cone(g - u * 1.3 * s, g + u * 1.3 * s, 0.62 * s, 0.62 * s), 0.1)];
    // leather grip wrap
    for i in 0..5 {
        let z = (-1.0 + 0.5 * (i as f64)) * s;
        ops.push(add(Ring(g + u * z, u.unit(), 0.58 * s, cfg.r_feature(0.12 * s)), 0.04));
    }
    let mut tips = Vec::new();
    for sg in [1.0, -1.0] {
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 9) {
            let z = sg * (1.1 * s + (half - 1.1 * s) * t);
            // belly bends away from the string, tips recurve toward it
            let off = -1.2 * s * (PI * 0.85 * t).sin() * (1.0 - t) - 1.0 * s * t.powi(2)
                + 1.6 * s * (t - 0.82).max(0.0).powf(1.2) * 3.0;
            pts.push(g + u * z + bk * off);
        }
        let rr = linspace(0.0, 1.0, 9).map(|t| cfg.r_haft(0.62 * s * (1.0 - 0.4 * t))).collect::<Vec<_>>();
        ops.extend(chain(&pts, &rr, 0.1));
        ops.push(add(Sphere(pts[pts.len() - 1], cfg.r_feature(0.38 * s)), 0.06)); // horn nock
        tips.push(pts[pts.len() - 1]);
    }
    let mid = string_to.unwrap_or(g + bk * (0.2 * s + draw));
    let rs = cfg.pick(0.34, 0.54);
    for tp in tips.iter().copied() {
        ops.push(add(rod(tp, mid, rs), 0.04));
    }
    (ops, (tips[0], tips[1], mid))
}

/// Leather quiver from `bottom` to `top` (open mouth) with arrows standing in it (nocks and vanes
/// showing), stitched seam, rim and bottom bands. Returns ops.
pub fn quiver_ops(cfg: &Cfg, bottom: V3, top: V3, r: f64, n_arrows: usize, s: f64, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let (b, t) = (bottom, top);
    let qa = (t - b).unit();
    let qu = qa.cross(v(0.2, 0.3, 1.0)).unit();
    let qv = qa.cross(qu);
    let mut ops = vec![
        add(Cone(b, t, r * 0.85, r), 0.0),
        add(Sphere(b, r * 0.85), 0.1),
        add(rod(t - qa * 0.35, t + qa * 0.05, r + 0.18), 0.08), // rim band
        add(rod(b + qa * 0.5, b + qa * 0.85, r * 0.85 + 0.15), 0.08), // bottom band
        sub(rod(t - qa * 1.2, t + qa * 0.5, r - 0.42), 0.05),   // open mouth
    ];
    // stitched seam down the back
    for i in 0..8 {
        let p = b + (t - b) * (0.15 + 0.1 * (i as f64)) + qv * (r * (0.86 + 0.14 * (0.15 + 0.1 * (i as f64))));
        ops.push(sub(Sphere(p, 0.1 * s), 0.03));
    }
    for k in 0..n_arrows {
        let ang = 2.0 * PI * (k as f64) / (n_arrows as f64) + rng.uniform(-0.3, 0.3);
        let off = (qu * ang.cos() + qv * ang.sin()) * (r - 0.62) * rng.uniform(0.5, 1.0);
        let d = (qa + off * 0.12 + rng.normal3(0.0, 1.0) * 0.05).unit();
        let end = t - qa * 0.8 + off + d * rng.uniform(2.6, 3.6) * s;
        ops.push(add(rod(t - qa * 1.0 + off, end, cfg.r_haft(0.45 * s)), 0.05));
        ops.extend(arrow_ops(cfg, end, -d, 0.01, s, true, seed + k as u64, false, true));
    }
    ops
}

/// Dead rabbit hanging by its hind feet from `tie`, body along `down`, belly toward `face`:
/// hind legs, haunches, body, forelegs dangling, head with eye, nose and ears hanging, scut tail.
pub fn rabbit_ops(cfg: &Cfg, tie: V3, down: V3, face: V3, s: f64) -> Vec<Op> {
    let (t, d) = (tie, down.unit());
    let fc = (face - d * face.dot(d)).unit();
    let sd = d.cross(fc);
    let mut ops = Vec::new();
    // hind legs from the tie down to the haunches
    for sg in [-1.0, 1.0] {
        let foot = t + sd * sg * 0.25 * s;
        let hock = t + d * 1.0 * s + sd * sg * 0.45 * s + fc * 0.15 * s;
        ops.push(add(Cone(foot - d * 0.25 * s, hock, cfg.r_feature(0.3 * s), cfg.r_feature(0.38 * s)), 0.08));
        ops.push(add(Ellipsoid(hock + d * 0.7 * s - fc * 0.1 * s, v(0.55, 0.7, 0.85) * s, basis(d, fc)), 0.2));
        // haunch
    }
    let body_c = t + d * 2.8 * s;
    ops.push(add(Ellipsoid(body_c, v(0.95, 0.85, 1.7) * s, M3([basis(d, fc).0[1], basis(d, fc).0[0], basis(d, fc).0[2]])), 0.3));
    ops.push(add(Ellipsoid(t + d * 1.4 * s - fc * 0.55 * s, v(0.45, 0.4, 0.45) * s, M3::ID), 0.15)); // scut tail
    let chest = t + d * 4.1 * s;
    ops.push(add(Ellipsoid(chest, v(0.75, 0.7, 0.75) * s, M3::ID), 0.25));
    // forelegs dangling past the head
    for sg in [-1.0, 1.0] {
        let a = chest + fc * 0.45 * s + sd * sg * 0.35 * s;
        ops.push(add(
            Cone(a, a + d * 1.6 * s + fc * 0.25 * s + sd * sg * 0.1 * s, cfg.r_feature(0.34 * s), cfg.r_feature(0.32 * s)),
            0.1,
        ));
    }
    let head = t + d * 5.15 * s + fc * 0.15 * s;
    ops.push(add(Ellipsoid(head, v(0.62, 0.68, 0.82) * s, basis(d, fc)), 0.25));
    ops.push(add(Sphere(head + d * 0.75 * s + fc * 0.25 * s, 0.33 * s), 0.15)); // muzzle
    for sg in [-1.0, 1.0] {
        ops.push(sub(Sphere(head + sd * sg * 0.55 * s + fc * 0.1 * s + d * 0.05 * s, 0.13 * s), 0.04)); // closed eye
        let ep = head - d * 0.3 * s - fc * 0.35 * s + sd * sg * 0.25 * s;
        // ears hanging down the back
        ops.push(add(
            FlatCone::new(
                ep,
                ep + d * 2.2 * s - fc * 0.35 * s + sd * sg * 0.12 * s,
                cfg.pick(0.36 * s, 0.55),
                cfg.pick(0.24 * s, 0.46),
                cfg.pick(0.8, 1.05),
                sd,
            )
            .rounded(0.25),
            0.12,
        ));
    }
    ops
}

/// Rings of mail on the surface where `part` holds: rows along `axis` through c, every other one shifted by half a ring;
/// rings are measured along the arc round the axis, with the seam away from `front` (`mail_texture` of `tailor.py`).
#[allow(clippy::too_many_arguments)]
pub fn mail(f: &mut Field, part: impl Fn(V3) -> bool + Sync, c: V3, axis: V3, front: V3, pitch: f64, amp: f64) {
    let ax = axis.unit();
    let u = (front - ax * front.dot(ax)).unit();
    let w = ax.cross(u);
    let row = 0.82 * pitch;
    f.ripple(0.3, |p| {
        if !part(p) {
            return 0.0;
        }
        let q = p - c;
        let (x, y, z) = (q.dot(u), q.dot(w), q.dot(ax) / row);
        let arc = y.atan2(x) * x.hypot(y).max(0.5);
        let du = modulo(arc / pitch + 0.5 * modulo(z.floor(), 2.0), 1.0) - 0.5;
        let dv = modulo(z, 1.0) - 0.5;
        let g = ((du * pitch).hypot(dv * row) - 0.3 * pitch) / (0.13 * pitch);
        amp * (0.5 - (-g * g).exp())
    });
}

/// Bell sleeve: a fan of cones from the elbow to an open, bordered mouth hanging `drop` below the wrist. Cut as one
/// part (Diff), so the hollow does not bite into the robe behind it.
pub fn bell_sleeve(cfg: &Cfg, elbow: V3, wrist: V3, drop: f64) -> Vec<Op> {
    let ax = (wrist - elbow).unit();
    let dn = (v(0.0, 0.0, -1.0) + ax * ax[2]).unit();
    let sd = ax.cross(dn);
    let ts = linspace(0.0, 1.0, 6).collect::<Vec<_>>();
    let mouth = ts.iter().copied().map(|t| wrist - ax * (0.7 + 0.5 * t) + dn * drop * t).collect::<Vec<_>>();
    let r = ts.iter().copied().map(|t| 1.35 - 0.35 * t).collect::<Vec<_>>();
    let wall = cfg.pick(0.78, 1.1);
    let solid = mouth
        .iter()
        .copied()
        .zip(r.iter().copied())
        .map(|(m, q)| Box::new(Cone(elbow, m + ax * 0.4, 1.25, q)) as Box<dyn Prim>)
        .collect::<Vec<_>>();
    let mut cuts: Vec<Box<dyn Prim>> = vec![Box::new(Plane(mouth[0] + ax * 0.35, (-ax).unit()))];
    // hollow: a fan, so its wall is smooth
    let (a, b) = (mouth[0] - ax * 1.0, mouth[5] - ax * 0.6 - dn * 0.35);
    for vv in linspace(0.0, 1.0, 16) {
        let (m, q) = (a + (b - a) * vv, r[0] + (r[5] - r[0]) * vv - wall);
        cuts.push(Box::new(Cone(m, m + ax * 3.5, q, q)));
    }
    for [t, z] in [[0.25, 0.1], [0.45, 0.45], [0.6, 0.8]] {
        // drape creases fanning from the elbow
        for s in [-1.0, 1.0] {
            let a = elbow + (mouth[2] - elbow) * t * 0.5 + sd * s * 1.38;
            let b = mouth[0] + (mouth[5] - mouth[0]) * z - ax * 0.7 + sd * s * 1.38;
            cuts.push(Box::new(Cone(a, b, 0.12, 0.3)));
        }
    }
    let edge = |sg: f64| mouth.iter().zip(&r).map(move |(&m, &q)| m + sd * q * sg).collect::<Vec<_>>();
    let (first, last) = (mouth[0] - dn * r[0], mouth[5] + dn * r[5]);
    let ring = [vec![first], edge(1.0), vec![last], edge(-1.0).into_iter().rev().collect(), vec![first]].concat();
    let mut ops = vec![add(Diff(Union(solid, 0.3), Union(cuts, 0.0), 0.12), 0.2)];
    let w = cfg.pick(0.42, 0.56);
    ops.extend(ring.windows(2).map(|q| add(Cone(q[0] + ax * 0.1, q[1] + ax * 0.1, w, w), 0.08)));
    ops
}

/// Standing collar: frustum shell round `axis` from base, radius r0 -> r1 over h, wall th, with a
/// front sector of 2 * cut_deg cut away (toward fwd).
pub fn collar_shell(base: V3, axis: V3, fwd: V3, h: f64, r0: f64, r1: f64, th: f64, cut_deg: f64) -> (impl Prim, V3, V3) {
    let (base, axis) = (base, axis.unit());
    let fw = (fwd - axis * fwd.dot(axis)).unit();
    let sd = axis.cross(fw);
    let cc = cut_deg.to_radians().cos();
    let fn_ = move |p: V3| {
        let (dx, dy, dz) = (p[0] - base[0], p[1] - base[1], p[2] - base[2]);
        let t = dx * axis[0] + dy * axis[1] + dz * axis[2];
        let pu = dx * fw[0] + dy * fw[1] + dz * fw[2];
        let pv = dx * sd[0] + dy * sd[1] + dz * sd[2];
        let r = (pu * pu + pv * pv).sqrt();
        let rc = r0 + (r1 - r0) * (t / h).clamp(0.0, 1.0);
        let d = (r - rc).abs() - th / 2.0;
        let d = d.max((-t).max(t - h));
        let cosang = pu / r.max(1e-06);
        d.max((cosang - cc) * 1.5)
    };
    let e = r1 + h + 1.0;
    (Func(fn_, base - V3::splat(e), base + V3::splat(e)), fw, sd)
}

/// Shape of a head of tousled hair: number of clumps, the whorl they flow from, their length, root radius and lift.
pub struct Hair {
    pub n: usize,
    pub whorl: V3,
    pub length: (f64, f64),
    pub r0: f64,
    pub lift: f64,
    pub fringe: bool,
}

/// Tousled hair on a head (`at` maps its own frame to the world, s = its scale): a cap, and tapered clumps rooted on the
/// skull that flow away from the whorl and lift at the tip.
pub fn hair_clumps(cfg: &Cfg, at: impl Fn(V3) -> V3, s: f64, rng: &mut Rng, h: &Hair) -> Vec<Op> {
    let (cc, cr) = (v(0.0, 0.2, 0.1), v(1.95, 2.25, 2.25));
    let mut ops = vec![add(Ellipsoid(at(cc + v(0.0, 0.18, 0.18)), cr * 1.04 * s, M3::ID), 0.25 * s)];
    let (mut k, mut tries) = (0, 0);
    while k < h.n && tries < 20 * h.n {
        tries += 1;
        let u = rng.normal3(0.0, 1.0).unit();
        let face = u[1] < -0.45 && u[2] < 0.55 && !h.fringe || u[1] < -0.55 && u[2] < 0.35;
        if u[2] < -0.15 || face || u[0].abs() > 0.82 && u[2] < 0.2 {
            continue; // below the hairline, over the face or on an ear
        }
        let root = cc + u.zip(cr, |a, b| a * b);
        let nrm = u.zip(cr, |a, b| a / b).unit();
        let d = root - h.whorl;
        let d = d - nrm * d.dot(nrm);
        let d = if d.len() < 1e-3 { v(0.0, 1.0, 0.0) } else { d };
        let d = d.unit() + v(0.0, 0.0, -0.2) + rng.normal3(0.0, 0.3);
        let mut d = (d - nrm * d.dot(nrm)).unit();
        let mut ll = rng.uniform(h.length.0, h.length.1);
        if u[1] < -0.3 && u[2] < 0.75 && !h.fringe {
            continue;
        }
        if u[1] < -0.3 && u[2] > 0.2 {
            // fringe: shorter, swept to one side
            ll *= 0.75;
            d = (d + v(0.5, -0.2, -0.3)).unit();
        }
        let ts = [0.0, 0.25, 0.5, 0.75, 1.0];
        let pts = ts.map(|t| {
            // on the scalp, lifting toward the tip
            let q = root + d * ll * t - cc;
            at(cc + q / q.zip(cr, |a, b| a / b).len().max(1e-6) * (1.02 + h.lift * t * t))
        });
        ops.extend(chain(&pts, &ts.map(|t| cfg.r_feature(h.r0 * s * (1.0 - 0.55 * t))), cfg.pick(0.12 * s, 0.3)));
        k += 1;
    }
    ops
}

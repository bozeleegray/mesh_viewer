//! Cultist (#59), Medium, 25 mm base: a robed, hooded cultist standing with a slight stoop, head bowed
//! under a deep cloth hood, a forged ritual sickle raised in the right hand and an open book of rites held
//! out on the left palm.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::basis;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::biped;
use crate::kits::common;
use crate::kits::garb;
use crate::kits::human;
use crate::kits::parts;
use crate::kits::place;
use crate::kits::place::Union;
use crate::kits::pose;
use crate::kits::pose::Joints;
use crate::kits::pose::Pose;
use crate::kits::pose::Sides;
use crate::kits::prims::Blade;
use crate::kits::prims::Diff;
use crate::kits::prims::Disc;
use crate::kits::townsfolk;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// skull crown above the base top; the hood rises about 1 mm higher
const CROWN: f64 = 29.6;
/// face opening of the hood (head-local)
const HOOD_OC: V3 = v(0.0, -3.0, -0.6);
/// face opening of the hood (head-local)
const HOOD_ORAD: V3 = v(1.5, 1.75, 1.95);
/// deep robe folds (angle from the front toward +X, amplitude, half width; negative: a valley)
const ROBE_DEEP: [[f64; 3]; 13] = [
    [-0.62, 0.85, 0.2],
    [-0.95, -0.75, 0.13],
    [0.62, 0.8, 0.22],
    [1.0, -0.7, 0.12],
    [1.35, 0.55, 0.12],
    [1.55, -0.8, 0.11],
    [1.9, 0.95, 0.22],
    [2.35, -0.75, 0.15],
    [-1.35, -0.8, 0.11],
    [-1.75, 0.9, 0.24],
    [-2.3, -0.75, 0.14],
    [2.95, 0.7, 0.25],
    [-2.85, -0.55, 0.12],
];
const HARMONICS: [f64; 7] = [4.0, 6.0, 7.0, 9.0, 11.0, 13.0, 17.0];
/// Rope belt ring, knot, knot normal and hanging ends.
type Belt = (Vec<V3>, V3, V3, Vec<Vec<V3>>);

/// Solid hanging robe skirt round the vertical axis through c, from z_top down to a hem at z_bot.
/// Elliptical section (rx, ry) widening by `flare` per mm of depth plus a `bell` toward the hem; long
/// vertical folds (a seeded sum of integer harmonics, drifting slightly with depth) whose depth grows
/// toward the hem; the hem follows the folds (`hem_amp`), carries a rolled edge (`bead`) and lifts at
/// the front (`lift`, half width `lift_w` radians) where it breaks over the feet. `deep`: a few
/// individual folds (angle, amplitude, half width in radians; negative amplitude for a valley) laid over
/// the harmonics, so some folds are deep and others shallow; `bunch`: cloth gathered just under the
/// belt, a short band of fine radial puckers bulging out.
struct Robe {
    c: V3,
    rx: f64,
    ry: f64,
    zt: f64,
    zb: f64,
    flare: f64,
    bell: f64,
    amp: f64,
    hem_amp: f64,
    bead: f64,
    lift: f64,
    lift_w: f64,
    h: Vec<[f64; 3]>,
    norm: f64,
    deep: &'static [[f64; 3]],
    bunch: f64,
    bp: f64,
}

impl Robe {
    fn new(
        c: V3,
        (rx, ry): (f64, f64),
        (zt, zb): (f64, f64),
        flare: f64,
        bell: f64,
        amp: f64,
        hem_amp: f64,
        bead: f64,
        (lift, lift_w): (f64, f64),
        seed: u64,
        deep: &'static [[f64; 3]],
        bunch: f64,
    ) -> Robe {
        let mut rng = Rng::new(seed);
        let h: Vec<[f64; 3]> =
            HARMONICS.iter().map(|&n| [n, rng.uniform(0.0, 2.0 * PI), rng.uniform(0.5, 1.0) / (1.0 + 0.06 * n)]).collect();
        let norm = h.iter().map(|&[_, _, a]| a).sum::<f64>() * 0.55;
        let bp = rng.uniform(0.0, 2.0 * PI);
        Robe { c, rx, ry, zt, zb, flare, bell, amp, hem_amp, bead, lift, lift_w, h, norm, deep, bunch, bp }
    }
    fn ripple(&self, th: f64, u: f64) -> f64 {
        let ph = th + 0.06 * u * (3.0 * th + 1.0).sin();
        let s = self.h.iter().map(|&[n, p, a]| a * (n * ph + p).sin()).sum::<f64>() / self.norm;
        (1.3 * s).tanh() / 1.3_f64.tanh() // rounded ridges, narrower valleys
    }
}

impl Prim for Robe {
    fn bbox(&self) -> (V3, V3) {
        let l = self.zt - self.zb;
        let mut r = self.rx.max(self.ry) + self.flare * l + self.bell + self.amp + self.bead + self.bunch + 0.6;
        r += self.deep.iter().map(|d| d[1]).fold(0.0, f64::max);
        (v(self.c[0] - r, self.c[1] - r, self.zb - self.hem_amp - 0.5), v(self.c[0] + r, self.c[1] + r, self.zt + 0.1))
    }
    fn at(&self, p: V3) -> f64 {
        let (x, y) = (p[0] - self.c[0], p[1] - self.c[1]);
        let th = x.atan2(-y); // 0 at the front (-Y), positive toward +X
        let th = modulo(th + PI, 2.0 * PI) - PI;
        let l = self.zt - self.zb;
        let depth = (self.zt - p[2]).max(0.0);
        let u = (depth / l).clamp(0.0, 1.0);
        let grow = self.flare * depth + self.bell * u.powi(3);
        let r0 = 1.0 / ((th.sin() / (self.rx + grow)).powi(2) + (th.cos() / (self.ry + grow)).powi(2)).sqrt();
        let rip = self.ripple(th, u);
        let mut rc = r0 + self.amp * (0.12 + 0.88 * u.powf(1.4)) * rip;
        for &[t0, a, w] in self.deep {
            // individual deep folds, growing toward the hem
            let dth = modulo(th - t0 + PI, 2.0 * PI) - PI;
            rc = rc + a * (0.08 + 0.92 * u.powf(1.1)) * (-(dth / w).powi(2)).exp();
        }
        if self.bunch > 0.0 {
            // gathered under the belt
            rc = rc + self.bunch * (-((depth - 0.75) / 0.6).powi(2)).exp() * (0.45 + 0.55 * (15.0 * th + self.bp).sin());
        }
        let zh = self.zb + self.hem_amp * rip + self.lift * (-(th / self.lift_w).powi(2)).exp();
        if self.bead > 0.0 {
            // rolled hem: a soft bead just above the hem line, a shallow groove above it
            rc = rc + self.bead * (-((p[2] - zh - 1.1 * self.bead) / (1.5 * self.bead)).powi(2)).exp();
            rc = rc - 0.35 * self.bead * (-((p[2] - zh - 3.6 * self.bead) / self.bead).powi(2)).exp();
        }
        let r = (x * x + y * y).sqrt();
        let d_r = (r - rc) * 0.6; // the folds steepen the field: keep it a lower bound
        let d_z = (p[2] - self.zt).max(zh - p[2]);
        d_r.max(d_z)
    }
}

/// Naturalistic gaunt head (bandit kit) for inside the hood: hollow cheeks and temples, sunken
/// eyes, a sharper chin. Returns (body ops, detail ops).
fn gaunt_face_ops(cfg: &Cfg, j: &Joints) -> (Vec<Op>, Vec<Op>) {
    let (hb, hd) = bandit::head_ops(cfg, j, false, false, 0.9, 1.0, false);
    let p = |q: V3| j.on_head(q);
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    let mut det: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        det.push(sub(e(v(sx * 1.18, -1.72, -1.05), v(0.42, 0.5, 0.5)), 0.35)); // hollow cheek under the cheekbone
        det.push(sub(Sphere(p(v(sx * 0.62, -2.28, 0.05)), 0.26 * s), 0.12)); // sunken eye
        det.push(sub(Cone(p(v(sx * 0.12, -2.38, 0.36)), p(v(sx * 0.6, -2.22, 0.5)), 0.06 * s, 0.06 * s), 0.04)); // frown line
    }
    det.push(sub(Cone(p(v(0.0, -2.4, 0.3)), p(v(0.0, -2.35, 0.62)), 0.06 * s, 0.06 * s), 0.04)); // vertical frown crease
    let mut all = hd;
    all.extend(det);
    (hb, all)
}

/// Deep cloth hood (after the bandit hood): two panels sewn along a centre-back seam, loose over the
/// skull and sagging behind it into a soft peak; a deep front brim that shadows the face; a rolled hem
/// round the opening; a cowl falling onto the shoulders. Returns (ops, detail ops).
fn hood_ops(cfg: &Cfg, j: &Joints) -> (Vec<Op>, Vec<Op>) {
    let (s, rr) = (j.hs, j.rh);
    let p = |q: V3| j.head + rr * (q * s);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    let up_w = v(0.0, 0.0, 1.0);
    let (rc, sc) = (j.rc, j.s);
    let fw = rr * v(0.0, -1.0, 0.0);
    let fw = (fw - up_w * fw.dot(up_w)).unit();
    let hc = j.head;
    let peak_tip = hc - fw * 4.1 * s - up_w * 0.35 * s; // slack cloth gathers into a peak that sags behind the head
    // loose over the skull
    // deep brim
    // fuller round the jaw over the face
    // sagging peak
    // sides fall to the shoulders
    // cowl on the shoulders
    let outer = Union(
        vec![
            Box::new(e(v(0.0, 0.45, 0.05), v(2.5, 2.75, 2.3))),
            Box::new(e(v(0.0, -1.25, -0.35), v(2.4, 1.95, 2.35))),
            Box::new(e(v(0.0, 0.1, -1.35), v(2.75, 2.6, 1.7))),
            Box::new(Cone(hc - fw * 1.1 * s + up_w * 1.05 * s, peak_tip, 1.4 * s, 0.5 * s)),
            Box::new(Cone(hc - fw * 0.55 * s + up_w * 0.2 * s, j.neck - fw * 0.35 * s - up_w * 1.2 * sc, 2.5 * s, 2.7 * sc)),
            Box::new(Ellipsoid(j.neck + rc * (v(0.0, 0.3, 0.1) * sc), v(3.55, 2.95, 1.35) * sc, rc)),
        ],
        0.8 * s,
    );
    let (oc, orad) = (HOOD_OC, HOOD_ORAD);
    let opening = Union(
        vec![Box::new(e(oc, orad)), Box::new(Cone(p(v(0.0, -3.1, -1.7)), p(v(0.0, -3.6, -4.2)), 1.25 * s, 1.6 * s))],
        0.4 * s,
    ); // open at the throat
    let ops = vec![add(Diff(outer, opening, 0.18 * s), 0.3)];
    let mut det: Vec<Op> = Vec::new();
    // centre-back seam over the crown to the peak
    let seam = {
        let mut all: Vec<V3> =
            linspace(0.2, 0.75, 5).map(|t| p(v(0.0, 0.45 + 2.73 * t.sin(), 0.05 + 2.28 * t.cos()))).collect::<Vec<_>>();
        all.extend(vec![hc - fw * 1.7 * s + up_w * 1.3 * s, peak_tip + up_w * 0.25 * s]);
        all
    };
    for (a, b) in seam[..seam.len() - 1].iter().copied().zip(seam[1..].iter().copied()) {
        det.push(add(Cone(a, b, cfg.r_feature(0.13 * s), cfg.r_feature(0.13 * s)), 0.06 * s));
    }
    // folds sagging from the peak and down the sides of the hood
    let side = fw.cross(up_w);
    for sx in [-1.0, 1.0] {
        det.push(sub(
            Cone(
                hc - fw * 0.8 * s + up_w * 1.6 * s + side * sx * 1.0 * s,
                peak_tip + side * sx * 0.35 * s - up_w * 0.1 * s,
                0.11 * s,
                0.05 * s,
            ),
            0.07 * s,
        ));
        det.push(sub(
            Cone(
                hc - fw * 1.2 * s + side * sx * 2.05 * s,
                j.neck - fw * 1.0 * s + side * sx * 2.7 * sc - up_w * 0.8 * sc,
                0.13 * s,
                0.08 * s,
            ),
            0.09 * s,
        ));
        det.push(sub(
            Cone(
                hc + fw * 0.6 * s + side * sx * 2.2 * s + up_w * 0.3 * s,
                hc - fw * 0.6 * s + side * sx * 2.45 * s - up_w * 1.6 * s,
                0.12 * s,
                0.07 * s,
            ),
            0.08 * s,
        ));
    }
    (ops, det)
}

/// Soft cloth folds laid on the surface: radiating back from the hood opening over the crown and
/// sides, hanging round the cowl, running down the loose upper sleeves, down the back from the shoulder
/// blades and down the front of the bodice, converging on the belt.
fn cloth_folds(cfg: &Cfg, f: &mut Field, j: &Joints) {
    let (s, hs, r, rc, rp) = (j.s, j.hs, j.rh, j.rc, j.rp);
    let gw = cfg.pick(1.0, 1.35); // groove width factor (FDM: wider, shallower-reading grooves)
    let p = |q: V3| j.head + r * (q * hs);
    for (a, y1, w) in [(-68.0_f64, 0.6, 1.0), (-30.0, -0.2, 0.7), (24.0, 0.3, 0.8), (63.0, 0.9, 1.0)] {
        let ar = a.to_radians();
        let d = r * v(ar.sin(), 0.0, ar.cos());
        let ys = linspace(-2.3, y1, 7).collect::<Vec<_>>();
        let rays: Vec<(V3, V3)> = ys.iter().map(|&y| (p(v(0.0, y, -0.4)), d)).collect();
        human::fold_path(f, &rays, 0.1 * gw * w, 0.3 * gw * w, 0.2, true, 0.0, 6.0, 1.6);
    }
    let up_c = rc * v(0.0, 0.0, 1.0);
    let c0 = j.neck + rc * (v(0.0, 0.3, 0.1) * s);
    for a in [-110.0_f64, -80.0, -50.0, -22.0, 8.0, 36.0, 64.0, 95.0, 125.0, 160.0, -150.0] {
        let ar = a.to_radians();
        let d = rc * v(ar.sin(), -ar.cos(), 0.0);
        let zs = linspace(0.7, -1.3, 5).collect::<Vec<_>>();
        let rays: Vec<(V3, V3)> = zs.iter().map(|&z| (c0 + up_c * z * s, (d - up_c * 0.35).unit())).collect();
        human::fold_path(f, &rays, 0.12 * gw, 0.36 * gw, 0.2, true, 0.0, 7.0, 1.6);
    }
    sleeve_folds_cloth(cfg, f, j, gw);
    let wc = j.pelvis + rp * v(0.0, 0.0, 1.75) * s;
    for (sy, xs) in [
        (1.0, ((-2.4, -1.3), (-1.1, -0.5), (0.1, 0.1), (1.2, 0.55), (2.4, 1.35))),
        (-1.0, ((-2.1, -1.1), (-0.9, -0.4), (0.25, 0.2), (1.3, 0.6), (2.3, 1.2))),
    ] {
        for (x0, x1) in [xs.0, xs.1, xs.2, xs.3, xs.4] {
            // back (sy = 1) and front folds converging on the belt
            let ts = linspace(0.0, 1.0, 7).collect::<Vec<_>>();
            let from = j.chest + rc * (v(x0, 0.0, if sy > 0.0 { 1.1 } else { 0.6 }) * s);
            let to = wc + rp * (v(x1, 0.0, 0.35) * s);
            let d = rc * v(0.15 * x0, sy, 0.0).unit();
            let rays: Vec<(V3, V3)> = ts.iter().map(|&t| (from.lerp(to, t), d)).collect();
            human::fold_path(f, &rays, 0.16 * gw, 0.4 * gw, 0.25, true, 0.0, 7.0, 1.6);
        }
    }
}

fn perp(d: V3, axis: V3) -> V3 {
    let a = axis.unit();
    (d - a * d.dot(a)).unit()
}

/// Rolled hem round the face opening, found on the field: for each angle round the opening axis,
/// scan from the front of the brim backward and take the first slice that holds hood material.
fn hood_hem(cfg: &Cfg, f: &mut Field, j: &Joints) {
    let (s, r) = (j.hs, j.rh);
    let p = |q: V3| j.head + r * (q * s);
    let ys = common::arange(HOOD_OC[1] - HOOD_ORAD[1], HOOD_OC[1] + 0.6, 0.05).collect::<Vec<_>>();
    let ts = common::arange(0.6, 2.8, 0.05).collect::<Vec<_>>();
    let mut rim: Vec<V3> = Vec::new();
    for a in common::arange(-110.0, 111.0, 10.0).map(|t| t.to_radians()) {
        let d = v(a.sin(), 0.0, a.cos());
        let found = ys.iter().find_map(|&y| {
            let q = |t: f64| v(0.0, y, HOOD_OC[2]) + d * t;
            let t = ts.iter().copied().find(|&t| f.sample(p(q(t))) < 0.0)?;
            Some(p(q(t + 0.08) + v(0.0, 0.12, 0.0)))
        });
        if let Some(found) = found {
            rim.push(found);
        }
    }
    let rr = cfg.pick(0.3, 0.6);
    for (a, b) in rim.windows(2).map(|w| (w[0], w[1])) {
        if (b - a).len() < 1.5 * s {
            f.add(Cone(a, b, rr, rr), 0.12 * s);
        }
    }
}

/// Loose cloth sleeve over a slim arm: the arm itself is a plain tapering limb (the cloth, not the
/// muscle, gives the shape); a soft cap where the sleeve is set into the shoulder, an upper sleeve that
/// widens a little toward the elbow with its underside sagging under its own weight, a bell forearm
/// sagging below the forearm and a cuff. Returns (body ops, cuff = (centre, axis, sag)).
fn sleeve_ops(j: &Joints, sx: f64) -> (Vec<Op>, (V3, V3, V3)) {
    let s = j.s;
    let (ss, e, ww) = (j.sh[sx], j.elbow[sx], j.wrist[sx]);
    let ax = (e - ss).unit();
    let d = (ww - e).unit();
    let down = v(0.0, 0.0, -1.0);
    let sag = (down - d * down.dot(d)).unit();
    let rc = j.rc;
    // slim upper arm
    // forearm
    // sleeve cap over the shoulder
    // cloth sloping off the shoulder
    // upper sleeve, widening toward the elbow
    // cloth turning round the elbow
    let mut ops = vec![
        add(Cone(ss, e, 0.9 * s, 0.7 * s), 0.4),
        add(Sphere(e, 0.7 * s), 0.3),
        add(Cone(e, ww, 0.68 * s, 0.5 * s), 0.3),
        add(Ellipsoid(ss + rc * v(sx * 0.1, 0.0, 0.15) * s, v(1.0, 1.0, 0.95) * s, rc), 0.6),
        add(Cone(j.neck + rc * (v(sx * 1.3, 0.25, -0.5) * s), ss + rc * (v(sx * 0.35, 0.1, -0.35) * s), 1.1 * s, 1.2 * s), 0.9),
        add(Cone(ss + ax * 0.5 * s, e - ax * 0.35 * s, 1.0 * s, 1.08 * s), 0.55),
        add(Cone(e - ax * 0.4 * s, e + d * 0.4 * s, 0.98 * s, 0.98 * s), 0.45),
    ];
    let dn = down - ax * down.dot(ax);
    let w = dn.len();
    if w > 0.2 {
        // the underside of the upper sleeve sags (when the upper arm is not hanging straight down)
        let su = dn / w;
        ops.push(add(Ellipsoid(ss.lerp(e, 0.62) + su * 0.45 * w * s, v(0.9, 0.75, 1.7) * s, basis(ax, su)), 0.6));
    }
    let mouth = ww + d * 0.15 * s;
    // bell forearm
    // hanging bag of cloth
    ops.push(add(Cone(e + d * 0.35 * s, mouth, 1.0 * s, 1.62 * s), 0.5));
    ops.push(add(Ellipsoid(e.lerp(mouth, 0.62) + sag * 0.75 * s, v(1.15, 0.95, 1.9) * s, basis(d, sag)), 0.6));
    (ops, (mouth, d, sag))
}

/// Upper-sleeve drape: a set-in shoulder seam, diagonal folds running from the shoulder seam round
/// into the crook of the elbow (alternating troughs and softer ridges), and compression folds in the
/// crook.
fn sleeve_folds_cloth(cfg: &Cfg, f: &mut Field, j: &Joints, gw: f64) {
    let s = j.s;
    for sx in [-1.0, 1.0] {
        let (ss, e, ww) = (j.sh[sx], j.elbow[sx], j.wrist[sx]);
        let ax = (e - ss).unit();
        let fl = perp(ww - e, ax); // the crook of the elbow faces the forearm
        let u = perp(v(0.0, 0.0, 1.0) + v(sx * 0.6, 0.0, 0.0), ax); // top / outer side at the shoulder
        let vv = ax.cross(u);
        let phi_f = fl.dot(vv).atan2(fl.dot(u));
        let ring_dir = |ph: f64| u * ph.cos() + vv * ph.sin();
        // shoulder seam: an engraved line round the top of the sleeve cap
        let mut seam: Vec<V3> = Vec::new();
        for ph in common::arange(-115.0, 116.0, 10.0).map(|t| t.to_radians()) {
            if let Some(q) = f.surface_point(ss + ax * 0.45 * s, ring_dir(ph), 4.0) {
                seam.push(q);
            }
        }
        let rs = cfg.pick(0.075, 0.12);
        let segs = seam
            .windows(2)
            .filter(|w| (w[1] - w[0]).len() < 0.8 * s)
            .map(|w| Box::new(Cone(w[0], w[1], rs, rs)) as Box<dyn Prim>)
            .collect::<Vec<_>>();
        if !segs.is_empty() {
            f.sub(Union(segs, 0.0), 0.03);
        }
        // diagonal folds from the seam into the crook
        for (a0, a1, wf) in [
            (-150.0, -45.0, 1.0),
            (-105.0, -25.0, 1.0),
            (-60.0, -8.0, 1.0),
            (60.0, 10.0, 1.0),
            (105.0, 28.0, 1.0),
            (150.0, 50.0, 1.0),
            (176.0, 140.0, 1.3),
            (-164.0, -128.0, 1.3),
            (200.0, 205.0, 1.1),
        ] {
            let ts = linspace(0.16, 0.9, 7).collect::<Vec<_>>();
            let phs = ts.iter().copied().map(|t| phi_f + (a0 + (a1 - a0) * t.powf(0.8)).to_radians()).collect::<Vec<_>>();
            let rays: Vec<(V3, V3)> = ts.iter().zip(&phs).map(|(&t, &ph)| (ss.lerp(e, t), ring_dir(ph))).collect();
            human::fold_path(f, &rays, 0.1 * gw * wf, 0.3 * gw * wf, 0.18, true, 0.0, 6.0, 1.6);
        }
        for (a0, a1) in [(-128.0, -36.0), (-82.0, -16.0), (82.0, 19.0), (128.0, 39.0)] {
            // soft ridges between the troughs
            let ts = linspace(0.2, 0.86, 6).collect::<Vec<_>>();
            let phs = ts.iter().copied().map(|t| phi_f + (a0 + (a1 - a0) * t.powf(0.8)).to_radians()).collect::<Vec<_>>();
            let rays: Vec<(V3, V3)> = ts.iter().zip(&phs).map(|(&t, &ph)| (ss.lerp(e, t), ring_dir(ph))).collect();
            human::fold_path(f, &rays, 0.14 * gw, 0.26 * gw, 0.2, false, -0.95 * 0.26 * gw, 6.0, 1.6);
        }
        // compression folds in the crook: short crescents across the flexion side
        for (t, w) in [(0.78, 55.0), (0.9, 45.0)] {
            let phs = linspace(-w, w, 6).map(|a| a.to_radians() + phi_f).collect::<Vec<_>>();
            let rays: Vec<(V3, V3)> = phs
                .iter()
                .enumerate()
                .map(|(i, &ph)| (ss.lerp(e, t) + ax * 0.12 * s * (2.0 * i as f64).sin(), ring_dir(ph)))
                .collect();
            human::fold_path(f, &rays, 0.12 * gw, 0.12 * gw, 0.15, true, 0.0, 6.0, 1.6);
        }
    }
}

/// Hollow the cuff (a short mouth with a rolled edge) and lay folds along the sagging forearm.
fn cuff_detail(cfg: &Cfg, f: &mut Field, cuff: (V3, V3, V3), s: f64) {
    let (mouth, d, sag) = cuff;
    let ri = cfg.pick(0.98, 0.82) * s;
    f.sub(Cone(mouth - d * 0.75 * s, mouth + d * 0.6 * s, ri * 0.8, ri * 1.08), 0.15);
    let u = d.cross(sag);
    let mut edge: Vec<V3> = Vec::new();
    for a in common::arange(0.0, 360.0, 24.0).map(|t| t.to_radians()) {
        let dirv = u * a.cos() + sag * a.sin();
        if let Some(q) = f.surface_point(mouth - d * 0.05 * s, dirv, 3.5) {
            edge.push(q - d * 0.02);
        }
    }
    for (a, b) in edge.iter().copied().zip(edge.iter().copied().cycle().skip(1)) {
        if (b - a).len() < 1.2 * s {
            f.add(Cone(a, b, cfg.pick(0.22, 0.42) * s, cfg.pick(0.22, 0.42) * s), 0.1);
        }
    }
    for a in [-60.0, -20.0, 25.0, 70.0, 115.0_f64] {
        // folds along the sleeve, deeper on the hanging side
        let ar = a.to_radians();
        let dirv = sag * ar.cos() + u * ar.sin();
        let p0 = f.surface_point(mouth - d * 2.6 * s, dirv, 4.0);
        let p1 = f.surface_point(mouth - d * 0.6 * s, dirv, 4.0);
        if let (Some(p0), Some(p1)) = (p0, p1) {
            f.sub(Cone(p0, p1 + dirv * 0.05, 0.07 * s, cfg.pick(0.13, 0.2) * s), 0.12 * s);
        }
    }
}

/// Hand cradling a book from below: the palm against the back board, four slightly spread fingers
/// (three thicker ones on FDM) running along f_dir under it with their tips curling up toward the board.
fn cradle_hand_ops(cfg: &Cfg, c: V3, f_dir: V3, palm: V3, s: f64) -> Vec<Op> {
    let fw = f_dir.unit();
    let pn = (palm - fw * palm.dot(fw)).unit();
    let sd = pn.cross(fw);
    let mut ops = vec![add(Ellipsoid(c, v(0.85, 0.36, 0.9) * s, M3([sd, pn, fw])), 0.18 * s)];
    let nf = cfg.choose(4, 3);
    let rf = cfg.pick(0.31, 0.5) * s;
    for i in 0..nf {
        let x = (-0.55 + 1.1 * i as f64 / (nf as f64 - 1.0)) * s;
        let ln = (1.0 - 0.12 * (i as f64 - (nf as f64 - 1.0) / 2.0).abs()) * s;
        let a = c + sd * x + fw * 0.75 * s;
        let dv = (fw + sd * x * 0.12).unit();
        let b = a + dv * 0.75 * ln;
        let e = b + (dv + pn * 0.7).unit() * 0.55 * ln;
        ops.push(add(Sphere(a, rf * 1.12), 0.06 * s));
        ops.push(add(Cone(a, b, rf, rf), 0.05 * s));
        ops.push(add(Sphere(b, rf * 1.05), 0.04 * s));
        ops.push(add(Cone(b, e, rf, rf * 0.95), 0.05 * s));
    }
    ops
}

/// Forged ritual sickle gripped at c: a turned wooden haft along ax with a pommel ring and an iron
/// ferrule; the crescent blade rises from the ferrule and curls over toward `side`, with its spine
/// outside and the cutting edge inside; the blade lies in the plane of ax and side. Returns ops.
fn sickle_ops(cfg: &Cfg, c: V3, ax: V3, side: V3, s: f64) -> Vec<Op> {
    let ax = ax.unit();
    let side = (side - ax * side.dot(ax)).unit();
    let nrm = ax.cross(side);
    let rh = cfg.r_haft(0.48);
    // haft
    // pommel
    // pommel ring
    // iron ferrule
    // ferrule collar
    let mut ops = vec![
        add(Cone(c - ax * 2.3 * s, c + ax * 1.5 * s, rh * 1.12, rh * 0.98), 0.0),
        add(Sphere(c - ax * 2.45 * s, rh * 1.35), 0.12),
        add(Cone(c - ax * 2.15 * s, c - ax * 1.95 * s, rh * 1.3, rh * 1.3), 0.05),
        add(Cone(c + ax * 1.35 * s, c + ax * 2.0 * s, rh * 1.25, rh * 1.15), 0.06),
        add(Cone(c + ax * 1.33 * s, c + ax * 1.45 * s, rh * 1.42, rh * 1.42), 0.04),
    ];
    if !cfg.fdm {
        // wood grain on the haft
        let u = ax.cross(nrm);
        for a in [20.0, 100.0, 170.0, 250.0, 320.0_f64].map(f64::to_radians) {
            let o = (u * a.cos() + nrm * a.sin()) * (rh * 1.02);
            ops.push(sub(Cone(c - ax * 1.85 * s + o, c + ax * 1.2 * s + o, 0.05, 0.05), 0.04));
        }
    }
    let t = cfg.pick(0.72, 1.1);
    let root = c + ax * 1.85 * s;
    let rb = 2.35 * s;
    let cc = root + side * rb * 0.92 + ax * 0.55 * s; // centre of the crescent
    let phis = linspace(196.0, -18.0, 16).map(|w| w.to_radians()).collect::<Vec<_>>(); // from the root, up over the top, curling down
    let (mut pts, mut hw) = (vec![], vec![]);
    let wmin = cfg.pick(0.0, 0.55);
    for (i, ph) in phis.iter().copied().enumerate() {
        let frac = i as f64 / (phis.len() as f64 - 1.0);
        let w = (1.2 * s * (1.0 - frac).powf(0.8) + 0.12).max(wmin);
        let r = rb * (1.0 - 0.06 * frac) - w; // spine on the outside of the arc
        pts.push(cc + (side * ph.cos() + ax * ph.sin()) * r);
        hw.push(w);
    }
    ops.push(add(Blade::new(&pts, &hw, t, nrm), 0.06));
    // thickened spine along the back edge and a fuller groove inside it (resin)
    let spine = phis[..phis.len() - 3]
        .iter()
        .copied()
        .enumerate()
        .map(|(i, ph)| cc + (side * ph.cos() + ax * ph.sin()) * (rb * (1.0 - 0.06 * i as f64 / 15.0) - 0.3 * s))
        .collect::<Vec<_>>();
    for (i, (a, b)) in spine[..spine.len() - 1].iter().copied().zip(spine[1..].iter().copied()).enumerate() {
        ops.push(add(
            Cone(
                a,
                b,
                (t * 0.56 * (1.0 - 0.25 * i as f64 / spine.len() as f64)).max(cfg.min_feature() / 2.0),
                (t * 0.56 * (1.0 - 0.25 * i as f64 / spine.len() as f64)).max(cfg.min_feature() / 2.0),
            ),
            0.08,
        ));
    }
    if !cfg.fdm {
        for sg in [-1.0, 1.0] {
            let fu = (1..9)
                .map(|i| {
                    let ph = phis[i];
                    cc + (side * ph.cos() + ax * ph.sin()) * (rb * (1.0 - 0.06 * i as f64 / 15.0) - 0.42 * s) + nrm * sg * t * 0.5
                })
                .collect::<Vec<_>>();
            for (a, b) in fu[..fu.len() - 1].iter().copied().zip(fu[1..].iter().copied()) {
                ops.push(sub(Cone(a, b, 0.07, 0.07), 0.04));
            }
        }
    }
    ops
}

/// Open book centred at bc with its pages facing n; the pages fan along a_dir (across the spread),
/// the spine runs along b = n x a. Returns (ops, detail ops, frame).
fn book_ops(cfg: &Cfg, bc: V3, n: V3, a_dir: V3, s: f64) -> (Vec<Op>, Vec<Op>, (Local, V3, V3, V3)) {
    let n = n.unit();
    let a = (a_dir - n * a_dir.dot(n)).unit();
    let b = n.cross(a);
    let m = M3([a, b, n]);
    let frame = Local { c: bc, r: m, s };
    let p = |q: V3| frame.p(q);
    let ct = cfg.pick(0.3, 0.32); // board half thickness
    let (mut ops, mut det) = (vec![], vec![]);
    let hb: f64 = 1.6; // half height of the boards along the spine
    for sa in [-1.0, 1.0] {
        let rh = m * rot(0.0, -sa * 9.0, 0.0); // each half tilted up about the gutter: a shallow V
        let hq = |q: V3| bc + rh * (q * s);
        ops.push(add(Cuboid(hq(v(sa * 1.22, 0.0, -0.08)), v(1.25, hb, ct) * s, 0.1 * s, rh), 0.04)); // board
        ops.push(add(Cuboid(hq(v(sa * 1.17, 0.0, 0.32)), v(1.15, hb - 0.12, 0.28) * s, 0.08 * s, rh), 0.04)); // page block
        ops.push(add(Ellipsoid(hq(v(sa * 0.8, 0.0, 0.42)), v(0.85, hb - 0.16, 0.3) * s, rh), 0.15)); // pages swelling toward the gutter
        if !cfg.fdm {
            // page lines on the fore-edge and the head and tail
            for dz in [0.3, 0.42, 0.52] {
                let fe = hq(v(sa * 2.33, 0.0, dz));
                det.push(sub(Cone(fe - rh.0[1] * (hb - 0.3) * s, fe + rh.0[1] * (hb - 0.3) * s, 0.04, 0.04), 0.02));
                for sb in [-1.0, 1.0] {
                    let he = hq(v(sa * 1.25, sb * (hb - 0.11), dz));
                    det.push(sub(Cone(he - rh.0[0] * 0.85 * s, he + rh.0[0] * 0.85 * s, 0.04, 0.04), 0.02));
                }
            }
        }
    }
    ops.push(add(Cone(p(v(0.0, -hb, -0.22)), p(v(0.0, hb, -0.22)), 0.34 * s, 0.34 * s), 0.1)); // rounded spine
    det.push(sub(Cone(p(v(0.0, -hb, 0.72)), p(v(0.0, hb, 0.72)), 0.12 * s, 0.12 * s), 0.12)); // gutter
    // text lines on the right-hand page (as the reader sees it: +a), resin only
    if !cfg.fdm {
        for i in 0..7 {
            let yb = 1.1 - 0.34 * i as f64;
            let (p0, p1) = (p(v(0.55, yb, 0.62)), p(v(1.85, yb, 0.66)));
            det.push(sub(Cone(p0, p1, 0.045, 0.045), 0.02));
        }
    }
    // ribbon bookmark hanging from the tail of the gutter
    let rib = vec![p(v(0.0, -hb + 0.1, 0.5)), p(v(0.1, -hb - 0.45, 0.0)), p(v(0.2, -hb - 1.2, -0.35))];
    for (p0, p1) in rib[..rib.len() - 1].iter().copied().zip(rib[1..].iter().copied()) {
        det.push(add(Cone(p0, p1, cfg.pick(0.33, 0.5), cfg.pick(0.33, 0.5)), 0.08));
    }
    (ops, det, (frame, a, b, n))
}

/// Ring, inverted triangle and eye inked (engraved) into the left-hand page.
fn page_sigil(f: &mut Field, page: &Local, n: V3) {
    let c = (-1.12, 0.1);
    let proj = |f: &Field, x: f64, y: f64| {
        let q = page.p(v(c.0 + x, c.1 + y, 0.4));
        f.surface_point(q - n * 1.0, n, 2.0).map_or(q, |p| p + n * 0.03)
    };
    let ring: Vec<V3> = linspace(0.0, 360.0, 17).map(f64::to_radians).map(|a| proj(f, 0.62 * a.cos(), 0.62 * a.sin())).collect();
    let tri = [-90.0, 30.0, 150.0, 270.0_f64].map(f64::to_radians).map(|a| proj(f, 0.55 * a.cos(), 0.55 * a.sin()));
    let mut pts: Vec<V3> = tri.windows(2).flat_map(|w| linspace(0.0, 1.0, 4).take(3).map(|t| w[0].lerp(w[1], t))).collect();
    pts.push(tri[3]);
    biped::tube(f, &ring, &[0.08], 0.02, true); // inked into the page: engraved, finer than an embossed line could be
    biped::tube(f, &pts, &[0.08], 0.02, true);
    let eye = proj(f, 0.0, 0.05);
    f.sub(Sphere(eye, 0.12), 0.02);
}

fn candle(cfg: &Cfg, f: &mut Field, x: f64, y: f64, z0: f64, hgt: f64, seed: u64) {
    let mut rng = Rng::new(seed);
    let r: f64 = 0.85;
    f.add(Cone(v(x, y, z0 - 0.6), v(x, y, z0 + hgt), r, r * 0.95), 0.05);
    f.add(Ellipsoid(v(x, y, z0 + 0.25), v(1.35, 1.35, 0.4), M3::ID), 0.3); // wax pooled at the foot
    for a in rng.uniforms(0.0, 2.0 * PI, 4).into_iter() {
        // drips
        let d = v(a.cos(), a.sin(), 0.0);
        let l = rng.uniform(0.6, 1.5);
        f.add(Cone(v(x, y, z0 + hgt - 0.2) + d * r * 0.7, v(x, y, z0 + hgt - 0.2 - l) + d * r * 0.7, 0.4, 0.46), 0.15);
    }
    f.sub(Ellipsoid(v(x, y, z0 + hgt + 0.12), v(0.38, 0.38, 0.2), M3::ID), 0.12); // melted cup
    f.add(Cone(v(x, y, z0 + hgt - 0.2), v(x + 0.1, y, z0 + hgt + 0.7), cfg.r_feature(0.3), cfg.r_feature(0.25)), 0.05); // wick
}

/// Standing with a slight stoop, head bowed; right hand raises the sickle, left holds the book.
fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 1.0;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 0.4, 0.0),
        pelvis_rot: v(2.0, 0.0, 0.0),
        chest_rot: v(11.0, 0.0, -6.0),
        head_rot: v(7.0, 0.0, 9.0),
        ankle: Sides(v(-1.6, -2.9, za), v(1.65, -3.3, za)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-4.4, -3.9, h + 22.6), v(2.0, -4.6, h + 16.9)),
        elbow_pole: Sides(v(-0.45, 0.25, -1.0), v(0.7, 0.6, -0.6)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.4, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Rope belt ring, knot and hanging ends laid on the robe (sampled before the sleeves are added, so
/// the belt does not wrap round a forearm). Returns (ring, knot, knot normal, ends) or None.
fn belt_paths(f: &Field, j: &Joints) -> Option<Belt> {
    let (s, rp) = (j.s, j.rp);
    let up_p = rp * v(0.0, 0.0, 1.0);
    let wc = j.pelvis + up_p * 1.75 * s;
    let ring = pose::surface_ring(f, wc, up_p, rp * v(0.0, -1.0, 0.0), 34, 0.28, 9.0, None);
    let ka = (-62.0_f64).to_radians();
    let kp = f.surface_point(wc, rp * v(ka.cos(), ka.sin(), 0.0), 9.0)?;
    if ring.len() < 8 {
        return None;
    }
    let nk = human::grad(f, kp);
    let knot = kp + nk * 0.4;
    let mut ends: Vec<Vec<V3>> = Vec::new();
    for (i, a) in [-50.0, -76.0_f64].into_iter().enumerate() {
        let mut pts = vec![knot];
        for dz in common::arange(0.8, 6.6 - 0.9 * i as f64, 0.8) {
            let ar = a.to_radians();
            if let Some(q) = f.surface_point(wc - v(0.0, 0.0, dz), v(ar.cos(), ar.sin(), 0.0), 10.0) {
                pts.push(q + human::grad(f, q) * (0.45 + 0.05 * i as f64));
            }
        }
        ends.push(pts);
    }
    Some((ring, knot, nk, ends))
}

/// An amulet on a cord with the cult sigil; the rope belt (paths from belt_paths) knotted at the left
/// hip with two hanging, frayed ends.
fn robe_details(cfg: &Cfg, f: &mut Field, jj: &Joints, belt: Option<Belt>) {
    let (s, rc) = (jj.s, jj.rc);
    let (fwd_c, up_c) = (rc * v(0.0, -1.0, 0.0), rc * v(0.0, 0.0, 1.0));
    // amulet: a cord round the neck under the cowl to a disc with the cult sigil
    if let Some(ac) = f.surface_point(jj.chest + up_c * 1.0 * s, fwd_c, 8.0) {
        let nn = human::grad(f, ac);
        let th = cfg.pick(0.22, 0.45);
        let disc = ac + nn * 0.1;
        f.add(Disc(disc + nn * (th - 0.2) / 2.0, nn.unit(), 0.85 * s, (th + 0.2) / 2.0, 0.12), 0.04);
        let u = v(0.0, 0.0, 1.0).cross(nn).unit();
        let vv = nn.cross(u);
        let top = disc + nn * th;
        let ring = linspace(0.0, 360.0, 19)
            .map(f64::to_radians)
            .map(|a| top + (u * a.cos() + vv * a.sin()) * (0.6 * s))
            .collect::<Vec<_>>();
        biped::tube(f, &ring, &[0.08], 0.02, true); // engraved sigil: ring, inverted triangle, eye
        let tri = [-90.0, 30.0, 150.0, 270.0_f64].map(f64::to_radians).map(|a| top + (u * a.cos() + vv * a.sin()) * (0.5 * s));
        biped::tube(f, &tri, &[0.08], 0.02, true);
        f.sub(Sphere(top, 0.12), 0.02);
        f.add(Cone(disc + vv * 0.82 * s, disc + vv * 1.05 * s, cfg.r_feature(0.18), cfg.r_feature(0.18)), 0.05); // bail
        for sx in [-1.0, 1.0] {
            // the cord rises from the bail and disappears under the cowl
            if let Some(q) = f.surface_point(jj.chest + up_c * 2.3 * s + rc * v(sx * 0.55, 0.0, 0.0) * s, fwd_c, 6.0) {
                biped::tube(f, &[disc + vv * 1.0 * s, q - human::grad(f, q) * 0.1], &[cfg.r_feature(0.12)], 0.06, false);
            }
        }
    }
    // rope belt
    let Some((mut ring, knot, nk, ends)) = belt else { return };
    ring.push(ring[0]);
    f.apply_each(&parts::rope(&ring, cfg.pick(0.42, 0.62)));
    f.add(Sphere(knot, 0.72 * s), 0.15);
    f.add(Ellipsoid(knot + v(0.0, 0.0, -0.5), v(0.62, 0.55, 0.78) * s, basis(v(0.0, 0.0, 1.0), nk)), 0.15);
    for pts in ends.iter() {
        f.apply_each(&rope_twisted(pts, cfg.pick(0.42, 0.58), 2.6));
        let e = pts[pts.len() - 1];
        f.add(Cone(e + v(0.0, 0.0, 0.3), e - v(0.0, 0.0, 0.2), cfg.pick(0.42, 0.62), cfg.pick(0.42, 0.62)), 0.08); // whipping
        for j in 0..4 {
            // frayed tassel
            let aa = j as f64 * PI / 2.0 + 0.4;
            f.add(Cone(e, e + v(0.25 * aa.cos(), 0.25 * aa.sin(), -0.85), cfg.pick(0.31, 0.5), cfg.pick(0.31, 0.5)), 0.08);
        }
    }
}

/// `parts::rope` with a pitch of `twist` strand diameters.
fn rope_twisted(pts: &[V3], r: f64, twist: f64) -> Vec<Op> {
    let l = common::arclen(pts);
    let total = l[l.len() - 1];
    let n = ((total / (r * 0.55)) as usize).max(4);
    let mut ops = Vec::new();
    for i in 0..=n {
        let t = total * i as f64 / n as f64;
        let j = (l.partition_point(|x| *x <= t) - 1).min(pts.len() - 2);
        let d = pts[j + 1] - pts[j];
        let q = pts[j] + d * ((t - l[j]) / d.len().max(1e-9));
        let m = place::frame(d, UP);
        let a = 2.0 * PI * t / (twist * 2.0 * r);
        for s in [0.0, PI] {
            ops.push(add(Sphere(q + m * v((a + s).cos(), (a + s).sin(), 0.0) * (0.62 * r), r * 0.78), 0.05));
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 59;
    let dd = DIAM;
    let (_, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.095);
    let (p, g) = pose(hh);
    let j = p.solve();
    let s = j.s;
    let (mut ops, mut det) = (vec![], vec![]);
    // the torso without the balls at the shoulders
    let deltoids = [-1.0, 1.0].map(|sx| Sphere(j.sh[sx], 1.42 * s).bbox());
    ops.extend(pose::torso(&j, 0.0, 1.0).into_iter().filter(|o| !deltoids.contains(&o.prim.bbox())));
    ops.extend(bandit::torso_extra_ops(&j));
    ops.extend(bandit::garment_ops(&j, 1.04));
    let (mut cuffs, mut sleeves, mut feet) = (Vec::new(), Vec::new(), Vec::new());
    for sx in [-1.0, 1.0] {
        let (so, cuff) = sleeve_ops(&j, sx);
        cuffs.push((sx, cuff));
        sleeves.extend(so);
        let (b, d) = bandit::boot_ops(cfg, &j, sx, g, 0.2, false, 0.3);
        // no shaft: only the foot, which shows under the hem (added after the robe, keeping its shape)
        feet.extend(b.into_iter().skip(1));
        det.extend(d);
    }
    let (hb, hd) = gaunt_face_ops(cfg, &j);
    ops.extend(hb);
    det.extend(hd);
    let (hood, hood_det) = hood_ops(cfg, &j);
    let pel = j.pelvis;
    let (zt, zb) = (pel[2] + 2.1 * s, g - 0.35);
    let rc = v(pel[0], pel[1] + 0.3, 0.0);
    // heavy wool hangs nearly straight from the hips (little flare, a slight bell where it breaks on the
    // floor) in deep, rounded folds; the hem breaks on the flagstones and pools a little behind
    let (flare, bell) = (0.07, 1.25);
    let robe = Robe::new(
        rc,
        (3.15 * s, 2.4 * s),
        (zt, zb),
        flare,
        bell,
        0.8,
        0.28,
        cfg.pick(0.17, 0.26),
        (1.45, 0.72),
        seed,
        &ROBE_DEEP,
        cfg.pick(0.32, 0.36),
    );
    let l = zt - zb;
    let ins = cfg.pick(0.85, 0.5); // under-robe inset: the lifted front hem is a lip at least this thick
    let under_r = (3.15 * s + flare * l + bell - ins, 2.4 * s + flare * l + bell - ins);
    let under = Robe::new(rc, under_r, (g + 2.2, zb), 0.0, 0.0, 0.2, 0.0, 0.0, (0.0, 0.5), seed + 3, &[], 0.0);
    // cloth pooling on the floor round the back and sides: a low skirt of folds spreading from the hem
    let pool_r = (3.15 * s + flare * l + bell + 0.15, 2.4 * s + flare * l + bell + 0.35);
    let pool_c = v(rc[0], rc[1] + 0.35, 0.0);
    let pool = Robe::new(pool_c, pool_r, (g + 0.75, zb), 0.55, 0.0, 0.35, 0.0, 0.0, (1.3, 0.95), seed + 5, &ROBE_DEEP, 0.0);
    // right hand and sickle
    let rh_c = j.hand[-1.0];
    let r_ax = v(-0.12, -0.22, 1.0).unit();
    let grip_r = human::grip_ops(cfg, rh_c, r_ax, v(-0.55, -0.8, 0.1), cfg.r_haft(0.48), 1.25 * s, 1.0, 245.0, true);
    let sick = sickle_ops(cfg, rh_c, r_ax, v(-1.0, -0.25, 0.0), s);
    // left hand under the open book
    let lh = j.hand[1.0];
    let nb = v(-0.3, -0.72, 0.62).unit();
    let (bops, bdet, (page, ba, bb, bn)) =
        book_ops(cfg, lh + nb * 0.62 * s + nb.cross(v(1.0, 0.12, 0.2).unit()).unit() * 1.15 * s, nb, v(1.0, 0.12, 0.2), s);
    let hand_l = cradle_hand_ops(cfg, lh, bb, bn, s); // palm up against the back boards, fingers toward the head of the book
    let thumb = [lh + ba * 0.55 * s - bb * 0.1 * s, page.p(v(0.75, -1.75, 0.2)), page.p(v(0.6, -1.25, 0.72))];
    let (los, his) =
        townsfolk::bounds(&[&ops, &sleeves, &feet, &det, &hood, &grip_r, &sick, &bops, &bdet, &hand_l], &[&robe, &under, &pool]);
    let (mut lo, mut hi) = ((los) - V3::splat(1.2), (his) + V3::splat(1.2));
    lo[0] = lo[0].min(-r_top);
    lo[1] = lo[1].min(-r_top);
    hi[0] = hi[0].max(r_top);
    hi[1] = hi[1].max(r_top);
    lo[2] = lo[2].max(hh - 1.0);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.5);
    f.add(&robe, 0.9);
    f.add(&under, 0.3);
    f.add(&pool, 0.35);
    for o in &mut feet {
        o.k = o.k.min(0.25);
    }
    f.apply_each(&feet);
    let belt = belt_paths(&f, &j);
    townsfolk::apply_padded(&mut f, &sleeves, 2.5);
    // cloth: a soft low-frequency undulation in a band round the surface (not on the face)
    garb::cloth_noise(&mut f, seed, 0.05, 1.6, &[(j.head, 2.9 * j.hs)]);
    f.apply_each(&det);
    f.apply_each(&hood);
    f.apply_each(&hood_det);
    hood_hem(cfg, &mut f, &j);
    cloth_folds(cfg, &mut f, &j);
    for (sx, cuff) in cuffs {
        cuff_detail(cfg, &mut f, cuff, s);
        f.add(Cone(j.wrist[sx] - (j.wrist[sx] - j.elbow[sx]) * 0.3, j.hand[sx], 0.5 * s, 0.52 * s), 0.2); // wrist from the cuff
    }
    robe_details(cfg, &mut f, &j, belt);
    f.apply_each(&grip_r);
    f.apply_each(&sick);
    f.apply_each(&bops);
    f.apply_each(&hand_l);
    biped::tube(&mut f, &thumb, &[0.3 * s, 0.27 * s, cfg.r_feature(0.24 * s)], 0.1, false);
    f.apply_each(&bdet);
    page_sigil(&mut f, &page, bn);
    // candle stubs on the floor
    candle(cfg, &mut f, -6.8, 7.2, hh, 2.4, seed + 7);
    candle(cfg, &mut f, 7.4, 5.6, hh, 1.6, seed + 8);
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let base = textured_base(dd, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", j.crown[2] - hh)])
}

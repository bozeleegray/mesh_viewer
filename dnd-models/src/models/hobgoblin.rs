//! Hobgoblin, Medium, 25 mm base: a disciplined legion soldier holding the line, a curved tower shield
//! braced forward on the left arm and a longsword levelled past its right edge, point up and out, ready to
//! thrust over the shield wall.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::V3;
use crate::geom::basis;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::arms;
use crate::kits::bandit;
use crate::kits::biped;
use crate::kits::common;
use crate::kits::human;
use crate::kits::orc;
use crate::kits::outfit;
use crate::kits::outfit::ShellCap;
use crate::kits::pose;
use crate::kits::pose::Joints;
use crate::kits::pose::Pose;
use crate::kits::pose::Sides;
use crate::kits::prims::Disc;
use crate::kits::prims::Inter;
use crate::kits::prims::Plane;
use crate::kits::prims::Plate;
use crate::kits::townsfolk;
use crate::noise::Noise3;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::collections::HashMap;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const CROWN: f64 = 30.5;
/// grip -> point
const SWORD_DIR: V3 = v(-0.12, -0.72, 0.62);
const BLADE: f64 = 8.8;
const GRIP: f64 = 2.0;
const SHIELD_N: V3 = v(0.28, -1.0, 0.06);
/// tasset ring: the front slot holds the sigil flap, the other eight are lamellar lames
const N_SLOTS: f64 = 9.0;

fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 1.05;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 0.6, 0.0),
        pelvis_rot: v(0.0, 4.0, -8.0),
        chest_rot: v(4.0, -6.0, -6.0),
        head_rot: v(-3.0, 2.0, 12.0),
        head_scale: 1.12,
        span_mul: 1.04,
        ankle: Sides(v(-2.5, 3.0, za), v(2.4, -2.5, za)),
        toe: Sides(v(-0.55, -0.85, 0.0), v(0.25, -1.0, 0.0)),
        knee_pole: Sides(v(-0.45, -0.9, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-4.3, -1.6, h + 12.8), v(2.2, -4.6, h + 16.0)),
        elbow_pole: Sides(v(-1.0, 0.7, -0.4), v(1.0, 0.2, -0.7)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.6, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Shell sector round the axis a -> b: radius ra at a to rb at b, thickness t, spanning +-hw
/// (radians) round the direction ref; rounded edges. One tasset lame, a greave or a cheek plate.
#[derive(Clone, Copy)]
struct SectorShell {
    a: V3,
    ll: f64,
    w: V3,
    u: V3,
    v: V3,
    ra: f64,
    rb: f64,
    t: f64,
    hw: f64,
    rr: f64,
    lo: V3,
    hi: V3,
}

impl SectorShell {
    #[allow(clippy::too_many_arguments)]
    fn new(a: V3, b: V3, ra: f64, rb: f64, t: f64, ref_: V3, hw: f64, rr: f64) -> SectorShell {
        let ll = (b - a).len();
        let w = (b - a).unit();
        let u = ref_.perp(w);
        let e = ra.max(rb) + t + 0.6;
        SectorShell { a, ll, w, u, v: w.cross(u), ra, rb, t, hw, rr, lo: a.min(b) - V3::splat(e), hi: a.max(b) + V3::splat(e) }
    }
    /// Point on the outer face at arc length x from the centre line, distance z down from a.
    fn f_w(&self, x: f64, z: f64, lift: f64) -> V3 {
        let rs = self.ra + (self.rb - self.ra) * z / self.ll;
        let th = x / rs;
        self.a + self.w * z + (self.u * th.cos() + self.v * th.sin()) * (rs + self.t / 2.0 + lift)
    }
}

impl Prim for SectorShell {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let q = p - self.a;
        let (sa, x, y) = (q.dot(self.w), q.dot(self.u), q.dot(self.v));
        let r = (x * x + y * y).sqrt() + 1e-9;
        let th = y.atan2(x);
        let sl = (self.rb - self.ra) / self.ll.max(1e-6);
        let rs = self.ra + sl * sa;
        let d_sh = ((r - rs).abs() - self.t / 2.0) / (1.0 + sl * sl).sqrt();
        let d_ang = (th.abs() - self.hw) * r;
        let d_len = (-sa).max(sa - self.ll);
        let rr = self.rr;
        let (q0, q1) = (d_ang + rr, d_len + rr);
        let d_e = (q0.max(0.0).powi(2) + q1.max(0.0).powi(2)).sqrt() + q0.max(q1).min(0.0) - rr;
        let r2 = 0.4 * self.t;
        let (q0, q1) = (d_sh + r2, d_e + r2);
        (q0.max(0.0).powi(2) + q1.max(0.0).powi(2)).sqrt() + q0.max(q1).min(0.0) - r2
    }
}

/// Cloth sheet of thickness t: the plane through c spanned by u, v displaced along its normal by
/// wfun(x, y), cut to the polygon poly (in u/v coordinates).
struct Cloth {
    c: V3,
    u: V3,
    v: V3,
    n: V3,
    prism: Plate,
    t: f64,
    wf: fn(f64, f64) -> f64,
    lo: V3,
    hi: V3,
}

impl Cloth {
    fn new(c: V3, u: V3, vv: V3, poly: &[(f64, f64)], t: f64, wf: fn(f64, f64) -> f64, amp: f64) -> Cloth {
        let (u, vv) = (u.unit(), vv.unit());
        let prism = Plate::new(c, u, vv, poly, 40.0).rounded(0.12);
        let inf = V3::splat(f64::INFINITY);
        let (lo, hi) = poly.iter().map(|&(a, b)| c + u * a + vv * b).fold((inf, -inf), |m, q| (m.0.min(q), m.1.max(q)));
        let e = V3::splat(amp + t + 0.5);
        Cloth { c, u, v: vv, n: u.cross(vv), prism, t, wf, lo: lo - e, hi: hi + e }
    }
    fn f_w(&self, x: f64, y: f64, lift: f64) -> V3 {
        self.c + self.u * x + self.v * y + self.n * ((self.wf)(x, y) + self.t / 2.0 + lift)
    }
}

impl Prim for Cloth {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let q = p - self.c;
        let (x, y, z) = (q.dot(self.u), q.dot(self.v), q.dot(self.n));
        let e = 0.05;
        let w = (self.wf)(x, y);
        let gx = ((self.wf)(x + e, y) - (self.wf)(x - e, y)) / (2.0 * e);
        let gy = ((self.wf)(x, y + e) - (self.wf)(x, y - e)) / (2.0 * e);
        let d_s = (z - w).abs() / (1.0 + gx * gx + gy * gy).sqrt() - self.t / 2.0;
        let d_p = self.prism.at(p);
        let r2 = 0.4 * self.t;
        let (q0, q1) = (d_s + r2, d_p + r2);
        (q0.max(0.0).powi(2) + q1.max(0.0).powi(2)).sqrt() + q0.max(q1).min(0.0) - r2
    }
}

/// Hobgoblin head in the head frame. Returns (body ops, detail ops, ear ops, P).
pub fn head_ops(cfg: &Cfg, j: &Joints) -> (Vec<Op>, Vec<Op>, Vec<Op>) {
    let (s, rr, c) = (j.hs, j.rh, j.head);
    let p = |q: V3| c + rr * (q * s);
    let e = |q: V3, r: V3, rr2: Option<M3>| {
        Ellipsoid(
            p(q),
            r * s,
            match rr2 {
                Some(rr2) => rr * rr2,
                None => rr,
            },
        )
    };
    // cranium
    // broad midface
    // heavy brow ridge
    // square chin
    let mut body = vec![
        add(e(v(0.0, 0.25, 0.15), v(1.95, 2.2, 2.15), None), 0.0),
        add(e(v(0.0, -0.95, -0.7), v(1.55, 1.4, 1.45), None), 0.6),
        add(e(v(0.0, -1.98, 0.46), v(1.5, 0.46, 0.36), None), 0.3),
        add(e(v(0.0, -1.8, -1.95), v(0.85, 0.52, 0.55), None), 0.35),
    ];
    for sx in [-1.0, 1.0] {
        body.push(add(Cone(p(v(sx * 1.4, 0.1, -0.85)), p(v(sx * 1.32, -0.6, -1.85)), 0.55 * s, 0.52 * s), 0.35)); // ramus
        body.push(add(Cone(p(v(sx * 1.32, -0.6, -1.85)), p(v(sx * 0.62, -1.7, -2.12)), 0.52 * s, 0.42 * s), 0.3)); // jaw line
        body.push(add(e(v(sx * 1.08, -1.58, -0.4), v(0.62, 0.56, 0.4), Some(rot(0.0, 0.0, -sx * 22.0))), 0.25)); // high cheekbone
        body.push(add(e(v(sx * 0.74, -1.98, 0.6), v(0.6, 0.4, 0.34), None), 0.22)); // brow bosses
    }
    let mut det = vec![sub(Sphere(p(v(0.0, -2.34, 0.4)), 0.22 * s), 0.12)]; // glabella notch
    for sx in [-1.0, 1.0] {
        det.push(sub(e(v(sx * 1.66, -0.7, 0.72), v(0.32, 0.8, 0.6), None), 0.3)); // temple
        det.push(sub(e(v(sx * 1.05, -1.72, -1.12), v(0.42, 0.3, 0.42), None), 0.25)); // hollow under the cheekbone
        det.push(sub(e(v(sx * 0.66, -2.16, 0.02), v(0.46, 0.36, 0.32), None), 0.12)); // deep eye socket
        det.push(add(Sphere(p(v(sx * 0.66, -1.86, -0.02)), 0.3 * s), 0.03)); // eyeball
        // heavy upper lid, angled down toward the nose: a glare
        det.push(add(e(v(sx * 0.66, -2.02, 0.24), v(0.44, 0.22, cfg.pick(0.12, 0.2)), Some(rot(10.0, sx * 14.0, 0.0))), 0.06));
        if !cfg.fdm {
            det.push(add(e(v(sx * 0.66, -2.0, -0.22), v(0.36, 0.15, 0.09), None), 0.07)); // lower lid
            det.push(sub(Cone(p(v(sx * 0.14, -2.4, 0.88)), p(v(sx * 0.3, -2.36, 0.48)), 0.06 * s, 0.06 * s), 0.03)); // frown furrows
            det.push(sub(Cone(p(v(sx * 1.0, -1.86, -0.12)), p(v(sx * 1.32, -1.6, -0.28)), 0.05 * s, 0.05 * s), 0.03)); // crow's foot
        }
        det.push(sub(Cone(p(v(sx * 0.6, -2.36, -0.78)), p(v(sx * 0.98, -2.08, -1.55)), 0.08 * s, 0.08 * s), 0.05)); // nasolabial fold
    }
    // broad flat nose: a low bridge, a wide squashed tip, flared nostril wings
    det.push(add(Cone(p(v(0.0, -2.18, 0.18)), p(v(0.0, -2.48, -0.6)), 0.24 * s, 0.38 * s), 0.12));
    det.push(add(e(v(0.0, -2.5, -0.7), v(0.5, 0.3, 0.28), None), 0.1));
    for sx in [-1.0, 1.0] {
        det.push(add(e(v(sx * 0.46, -2.3, -0.8), v(0.3, 0.26, 0.22), None), 0.08)); // nostril wing
        det.push(sub(Sphere(p(v(sx * 0.25, -2.56, -0.9)), 0.11 * s), 0.03)); // nostril
    }
    det.push(sub(Cone(p(v(0.0, -2.42, -1.02)), p(v(0.0, -2.36, -1.22)), 0.07 * s, 0.07 * s), 0.04)); // philtrum
    let lt = cfg.pick(1.0, 1.6);
    det.push(add(e(v(0.0, -2.12, -1.3), v(0.7, 0.28, 0.18 * lt), None), 0.12 * lt)); // upper lip
    det.push(add(e(v(0.0, -2.04, -1.6), v(0.58, 0.3, 0.2 * lt), None), 0.12 * lt)); // lower lip
    let mouth = linspace(-0.78, 0.78, 9).map(|x| p(v(x, -2.36 + 0.09 * x * x, -1.45 - 0.12 * x * x))).collect::<Vec<_>>(); // corners turned down
    det.extend(
        mouth[..mouth.len() - 1]
            .iter()
            .copied()
            .zip(mouth[1..].iter().copied())
            .map(|(a, b)| sub(Cone(a, b, 0.035 * s, 0.035 * s), 0.05)),
    );
    det.push(sub(e(v(0.0, -2.1, -1.86), v(0.38, 0.12, 0.08), None), 0.06)); // mentolabial groove
    for sx in [-1.0, 1.0] {
        // tusk-like lower canines rising over the upper lip, curving a little outward
        let b0 = p(v(sx * 0.5, -2.2, -1.62));
        let t0 = p(v(sx * 0.6, -2.42, -1.12));
        det.push(add(Cone(b0, t0, cfg.r_feature(0.26 * s), cfg.pick(0.16, 0.5) * s), 0.03));
    }
    let mut ears: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        let (eo, _) = orc::ear_ops(cfg, p(v(sx * 1.88, 0.5, -0.2)), p(v(sx * 3.15, 1.65, 0.5)), rr * v(sx * 0.4, -1.0, 0.2), 0);
        ears.extend(eo);
    }
    (body, det, ears)
}

/// Flat elliptical brim slab in the frame (c, R): semi-axes a (side), b (front-back), thickness t.
struct Brim {
    c: V3,
    rr: M3,
    a: f64,
    b: f64,
    t: f64,
    lo: V3,
    hi: V3,
}

impl Brim {
    fn new(c: V3, rr: M3, a: f64, b: f64, t: f64) -> Brim {
        let e = a.max(b) + t + 0.5;
        Brim { c, rr, a, b, t, lo: c - V3::splat(e), hi: c + V3::splat(e) }
    }
}

impl Prim for Brim {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let l = self.rr.inv(p - self.c);
        let (lx, ly, lz) = (l[0], l[1], l[2]);
        let k = ((lx / self.a).powi(2) + (ly / self.b).powi(2)).sqrt() + 1e-09;
        let d2 = (k - 1.0) * self.a.min(self.b);
        let dzdz = lz.abs() - self.t / 2.0;
        let rr = 0.45 * self.t;
        let (q0, q1) = (d2 + rr, dzdz + rr);
        (q0.max(0.0).powi(2) + q1.max(0.0).powi(2)).sqrt() + q0.max(q1).min(0.0) - rr
    }
}

/// Bowl helm: all-round brim, swept crest plate, a ring of rivets, curved cheek plates, three-lame
/// neck guard. Returns ops.
pub fn helm_ops(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (s, rr, c) = (j.hs, j.rh, j.head);
    let p = |q: V3| c + rr * (q * s);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    let up = rr * v(0.0, 0.0, 1.0);
    let fwd = rr * v(0.0, -1.0, 0.0);
    let back = -fwd;
    let mut ops: Vec<Op> = Vec::new();
    let bowl = e(v(0.0, 0.2, 0.5), v(2.42, 2.62, 2.4));
    ops.push(add(Inter(bowl, Plane(p(v(0.0, 0.0, 0.62)), (-(up + fwd * 0.12).unit()).unit()), 0.08 * s), 0.08));
    // brim: a narrow slab all round the rim, jutting furthest over the brow and tipped down a little there
    let rb = rr * rot(-9.0, 0.0, 0.0);
    let bt = cfg.pick(0.75, 1.0);
    let (ba, bb, bc) = (2.75 * s, 3.15 * s, p(v(0.0, -0.3, 0.68)));
    ops.push(add(Brim::new(bc, rb, ba, bb, bt), 0.1));
    let rim = linspace(-PI, PI, 37).map(|a| bc + rb * v(ba * a.sin(), -bb * a.cos(), 0.0) * 0.985).collect::<Vec<_>>();
    ops.extend(
        rim[..rim.len() - 1]
            .iter()
            .copied()
            .zip(rim[1..].iter().copied())
            .map(|(a, b)| add(Cone(a, b, cfg.r_feature(0.36 * s), cfg.r_feature(0.36 * s)), 0.05)),
    ); // rolled edge
    // a ring of rivets round the bowl just above the brim
    let band = linspace(-PI, PI, 33).map(|a| p(v(2.47 * a.sin(), 0.2 - 2.67 * a.cos(), 0.95))).collect::<Vec<_>>();
    for i in (2..32).step_by(4) {
        let q = band[i];
        ops.push(add(Sphere(q + (q - p(v(0.0, 0.2, 0.95))).unit() * 0.26 * s, cfg.r_feature(0.19 * s)), 0.04));
    }
    // crest: a plate in the sagittal plane, sweeping up from the brow and back over the crown
    let cpts = vec![
        (-2.45, 1.7),
        (-2.2, 2.4),
        (-1.45, 3.15),
        (-0.2, 3.6),
        (1.3, 3.75),
        (2.8, 4.05),
        (2.5, 3.45),
        (1.6, 2.9),
        (0.3, 2.2),
        (-0.6, 1.5),
        (-1.6, 1.3),
    ];
    let ct = cfg.pick(0.8, 1.25);
    let te = cfg.pick(0.65, 1.15);
    ops.push(add(Plate::new(c, back * s, up * s, &cpts, ct).beveled(te, 0.25, &vec![true; cpts.len()]).rounded(0.08), 0.15));
    ops.push(add(
        Plate::new(c, back * s, up * s, &[(-2.3, 1.7), (2.2, 2.4), (2.2, 2.0), (-2.0, 1.3)], ct + 0.5).rounded(0.1),
        0.2,
    ));
    // cheek plates: curved shells following the cheek and jaw, hinged under the brim, cut back clear of the eyes
    let cg = cfg.pick(0.55, 1.0);
    let sc = p(v(0.0, -0.15, -0.35));
    let rsh = 2.28 * s;
    let poly =
        vec![(-0.2, 0.75), (1.95, 0.75), (1.9, -0.2), (1.62, -1.15), (1.05, -2.15), (0.3, -2.35), (-0.25, -1.7), (-0.3, -0.4)];
    for sx in [-1.0, 1.0] {
        let shell = Func(
            move |w: V3| {
                (((w[0] - sc[0]).powi(2) + (w[1] - sc[1]).powi(2) + (w[2] - sc[2]).powi(2)).sqrt() - rsh).abs() - cg / 2.0
            },
            sc - V3::splat(rsh) - V3::splat(1.0),
            sc + V3::splat(rsh) + V3::splat(1.0),
        );
        let prism = Plate::new(
            p(v(sx * 2.0, 0.0, 0.0)),
            fwd,
            up,
            &poly.iter().copied().map(|(a, b)| (a * s, b * s)).collect::<Vec<_>>(),
            5.0,
        )
        .rounded(0.2);
        ops.push(add(Inter(shell, prism, 0.12), 0.1));
        let on = |fy: f64, z: f64, lift: f64| {
            let q = p(v(sx * 2.0, -fy, z));
            sc + (q - sc).unit() * (rsh + cg / 2.0 + lift)
        };
        ops.push(add(Cone(on(1.65, 0.62, 0.05), on(0.1, 0.62, 0.05), cfg.r_feature(0.3 * s), cfg.r_feature(0.3 * s)), 0.05)); // hinge under the brim
    }
    // neck guard: three flared lames behind, each a spherical cap under the one above
    for i in 0..3 {
        let aa = (back * 1.0 - up * (0.65 + 0.28 * i as f64)).unit();
        ops.push(add(
            ShellCap(
                p(v(0.0, 0.1, 0.6 - 0.35 * i as f64)),
                (2.6 + 0.22 * i as f64) * s,
                cfg.pick(0.6, 1.0),
                aa,
                42.0 - 2.0 * i as f64,
            ),
            0.06,
        ));
    }
    ops
}

/// Lamellar relief on the surface voxels where where(P): rows of small tall plates (height ph,
/// width about pw, refitted to each row's girth) round `axis` through c, staggered half a plate row to
/// row and separated by grooves of width gw. Each row's lower edge stands proud over the top of the
/// row below (the overlap); a raised lace (half-width lw) runs along the row at 0.62 of its height,
/// through every plate. fade(P) scales the relief (to keep free edges full thickness). group(P) splits
/// separate pieces (the tasset lames) so each row is fitted to its own piece; ring=True closes the
/// plates seamlessly round the full circumference.
#[allow(clippy::too_many_arguments)]
fn lamellar(
    f: &mut Field,
    where_: &(dyn Fn(V3) -> bool + Sync),
    c: V3,
    axis: V3,
    ref_: V3,
    ph: f64,
    pw: f64,
    gw: f64,
    amp: f64,
    lw: f64,
    band: f64,
    group: Option<&(dyn Fn(V3) -> f64 + Sync)>,
    gang: Option<&(dyn Fn(i64) -> f64 + Sync)>,
    ring: bool,
    lace: bool,
    fade: Option<&(dyn Fn(V3) -> f64 + Sync)>,
) {
    let pk = f.near_surface(band).into_iter().filter(|&q| where_(q)).collect::<Vec<_>>();
    if pk.is_empty() {
        return;
    }
    let ax = axis.unit();
    let rf = (ref_ - ax * ref_.dot(ax)).unit();
    let rs = ax.cross(rf);
    // height, angle, radius, row and piece of a point
    let place = |p: V3| {
        let q = p - c;
        let hgt = q.dot(ax);
        let (x, y) = (q.dot(rf), q.dot(rs));
        let row = (hgt / ph).floor() as i64;
        let gid = group.map_or(0, |g| g(p) as i64);
        (hgt, y.atan2(x), x.hypot(y), row, gid)
    };
    let mut sums: HashMap<(i64, i64), (f64, f64)> = HashMap::new();
    for &p in &pk {
        let (_, _, r, row, gid) = place(p);
        let e = sums.entry((row, gid)).or_default();
        (e.0, e.1) = (e.0 + r, e.1 + 1.0);
    }
    f.ripple(band, |p| {
        if !where_(p) {
            return 0.0;
        }
        let (hgt, mut ang, _, row, gid) = place(p);
        let fh = hgt / ph - row as f64;
        if let Some(gang) = gang {
            // angle measured from each piece's centre line, so its plates sit symmetric on it
            ang = modulo(ang - gang(gid) + PI, 2.0 * PI) - PI;
        }
        let (sum, count) = sums[&(row, gid)];
        let rv = sum / count;
        let (col, pwe) = if ring {
            let n = (2.0 * PI * rv / pw).round_ties_even().max(6.0);
            (ang / (2.0 * PI) * n, 2.0 * PI * rv / n)
        } else {
            (ang * rv / pw, pw)
        };
        let col = col + 0.5 * row.rem_euclid(2) as f64;
        let fw = col - col.floor();
        let dh = fh.min(1.0 - fh) * ph;
        let dv = fw.min(1.0 - fw) * pwe;
        let gh = (1.0 - dh / gw).clamp(0.0, 1.0);
        let gv = (1.0 - dv / (0.8 * gw)).clamp(0.0, 1.0);
        let mut disp = amp * gh.max(0.8 * gv) - amp * 0.6 * (1.0 - fh);
        if lace {
            let lz: f64 = 0.62;
            // a lace running along the row through every plate
            let cord = (1.0 - ((fh - lz).abs() * ph / lw).powi(2)).clamp(0.0, 1.0).sqrt();
            disp = disp * (1.0 - cord) - amp * 0.75 * cord;
        }
        if let Some(fade) = fade {
            disp *= fade(p);
        }
        disp
    });
}

/// Legion sigil on a surface given by W(u, v, lift): a raised ring with fang-shaped rays.
fn sigil(
    cfg: &Cfg,
    f: &mut Field,
    w: &dyn Fn(f64, f64, f64) -> V3,
    r_ring: f64,
    rays: usize,
    lift: f64,
    r_line: f64,
    ray_len: f64,
) {
    let ring = linspace(0.0, 2.0 * PI, 25).map(|a| w(r_ring * a.cos(), r_ring * a.sin(), lift)).collect::<Vec<_>>();
    for (a, b) in ring[..ring.len() - 1].iter().copied().zip(ring[1..].iter().copied()) {
        f.add(Cone(a, b, cfg.r_feature(r_line), cfg.r_feature(r_line)), 0.06);
    }
    for i in 0..rays {
        let a = 2.0 * PI * (i as f64 + 0.5) / rays as f64;
        let p0 = w((r_ring + 0.1) * a.cos(), (r_ring + 0.1) * a.sin(), lift);
        let p1 = w((r_ring + ray_len) * (a + 0.12).cos(), (r_ring + ray_len) * (a + 0.12).sin(), lift - 0.05);
        f.add(Cone(p0, p1, cfg.r_feature(r_line * 1.25), cfg.r_feature(r_line * 0.7)), 0.05);
    }
}

/// Outermost radius from the vertical axis through c at height z along d where the hard union of
/// prims is inside (0 if never).
fn ray_radius(prims: &[&dyn Prim], c: V3, z: f64, d: V3, t_max: f64, step: f64) -> f64 {
    let inside = |t: &f64| {
        let p = v(c[0], c[1], z) + d * *t;
        prims.iter().fold(1e9_f64, |m, q| m.min(q.at(p))) < 0.0
    };
    common::arange(0.0, t_max, step).filter(inside).last().unwrap_or(0.0)
}

/// One tasset lame in two straight runs: an upper sector shell from the waist out over the hip
/// (top radius r0 to r1 at z_mid) and a lower one hanging on to the hem (r1 to r2).
#[derive(Clone, Copy)]
struct Lame {
    u: SectorShell,
    lw: SectorShell,
    ll: f64,
    hw: f64,
    r0: f64,
    r1: f64,
    r2: f64,
    lo: V3,
    hi: V3,
}

impl Lame {
    #[allow(clippy::too_many_arguments)]
    fn new(c: V3, ref_: V3, z_top: f64, z_mid: f64, z_bot: f64, r0: f64, r1: f64, r2: f64, t: f64, hw: f64) -> Lame {
        let u = SectorShell::new(v(c[0], c[1], z_top), v(c[0], c[1], z_mid), r0, r1, t, ref_, hw, 0.2);
        let lw = SectorShell::new(v(c[0], c[1], z_mid + 0.02), v(c[0], c[1], z_bot), r1, r2, t, ref_, hw, 0.2);
        Lame { u, lw, ll: z_top - z_bot, hw, r0, r1, r2, lo: u.lo.min(lw.lo), hi: u.hi.max(lw.hi) }
    }
    /// Point on the outer face at arc length x, distance z down from the top.
    fn f_w(&self, x: f64, z: f64, lift: f64) -> V3 {
        if z < self.u.ll { self.u.f_w(x, z, lift) } else { self.lw.f_w(x, z - self.u.ll, lift) }
    }
    /// True for points of P (n x 3) on the outer side of the lame's mid surface.
    fn outward(&self, p: V3) -> bool {
        [self.u, self.lw].iter().any(|sh| {
            let q = p - sh.a;
            let sa = q.dot(sh.w);
            let r = q.dot(sh.u).hypot(q.dot(sh.v));
            sa >= -0.3 && sa <= sh.ll + 0.3 && r >= sh.ra + (sh.rb - sh.ra) * sa / sh.ll
        })
    }
}

impl Prim for Lame {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        self.u.at(p).min(self.lw.at(p))
    }
}

/// Fit the tasset ring: per slot a Lame hanging from the waist at z_top whose two runs clear the
/// cuirass, hips and thighs (obstacle prims) all the way down. Returns (lames, flap, c).
fn tasset_lames(j: &Joints, obstacles: &[&dyn Prim], z_top: f64, z_mid: f64, z_bot: f64, t: f64) -> (Vec<Lame>, Lame, V3) {
    let pel = j.pelvis;
    let c = v(pel[0], pel[1] + 0.1, 0.0);
    let dth = 2.0 * PI / N_SLOTS;
    let gap: f64 = 0.085;
    let mut out: Vec<Lame> = Vec::new();
    let mut front = None;
    let zu = linspace(z_top, z_mid, 6).collect::<Vec<_>>();
    let zl = linspace(z_mid, z_bot, 8).collect::<Vec<_>>();
    for k in 0..N_SLOTS as usize {
        let th = k as f64 * dth;
        let hw = dth / 2.0 - gap / 2.0;
        let req = |z: f64, extra: f64| {
            let mut rr: f64 = 0.0;
            for a in [th - hw * 0.85, th, th + hw * 0.85] {
                rr = rr.max(ray_radius(obstacles, c, z, v(a.sin(), -a.cos(), 0.0), 8.0, 0.05));
            }
            rr + t / 2.0 + extra
        };
        let r0 = req(z_top, -0.05); // sits on the cuirass at the waist, under the belt
        let ru =
            zu.iter().copied().enumerate().map(|(i, z)| (i as f64 / (zu.len() as f64 - 1.0), req(z, 0.15))).collect::<Vec<_>>();
        let r1 = [r0 + 0.3]
            .into_iter()
            .chain(ru[1..].iter().copied().filter(|&(fr, _)| fr >= 0.35).map(|(fr, q)| r0 + (q - r0) / fr))
            .fold(f64::NEG_INFINITY, f64::max);
        let rl = zl
            .iter()
            .copied()
            .enumerate()
            .map(|(i, z)| (i as f64 / (zl.len() as f64 - 1.0), req(z, 0.18 + 0.25 * i as f64 / (zl.len() as f64 - 1.0))))
            .collect::<Vec<_>>();
        let r1 = r1.max(rl[0].1);
        let r2 = [r1 + 0.45]
            .into_iter()
            .chain(rl[1..].iter().copied().filter(|&(fr, _)| fr >= 0.2).map(|(fr, q)| r1 + (q - r1) / fr))
            .fold(f64::NEG_INFINITY, f64::max);
        let ref_ = v(th.sin(), -th.cos(), 0.0);
        if k == 0 {
            // the flap: a little further out, in front of its neighbours' edges, hanging lowest
            front = Some((ref_, r0, r1, r2, hw * 0.85));
        } else {
            out.push(Lame::new(c, ref_, z_top, z_mid, z_bot, r0, r1, r2, t, hw));
        }
    }
    let (ref_, r0, r1, r2, hw) = front.expect("the front slot");
    let (n1, n2) = (out[0], out[out.len() - 1]);
    let r1 = r1.max(n1.r1.min(n2.r1)) + 0.3;
    let r2 = r2.max(n1.r2.min(n2.r2) + 0.3).max(r1 + 0.35);
    let flap = Lame::new(c, ref_, z_top, z_mid, z_bot - 0.3, r0 + 0.15, r1, r2, t, hw);
    (out, flap, c)
}

/// Curved rectangular shield: a cylinder-segment plate (axis along `up`, centre of curvature behind
/// the face at distance Rc), arc half-width hw, half-height hh, thickness t, rounded corners.
struct CurvedShield {
    n: V3,
    b: V3,
    a: V3,
    rc: f64,
    hw: f64,
    hh: f64,
    t: f64,
    rr: f64,
    ax: V3,
    lo: V3,
    hi: V3,
}

impl CurvedShield {
    #[allow(clippy::too_many_arguments)]
    fn new(c: V3, nrm: V3, up: V3, rc: f64, hw: f64, hh: f64, t: f64, rr: f64) -> CurvedShield {
        let n_ = nrm.unit();
        let b_ = (up - n_ * up.dot(n_)).unit();
        let a_ = b_.cross(n_);
        let e = hw.max(hh) + t + 1.0;
        CurvedShield { n: n_, b: b_, a: a_, rc, hw, hh, t, rr, ax: c - n_ * rc, lo: c - V3::splat(e), hi: c + V3::splat(e) }
    }
    /// Point on the front face: arc length u, height v, lift above the face.
    fn f_w(&self, u: f64, vv: f64, lift: f64) -> V3 {
        let r = self.rc + self.t / 2.0 + lift;
        let th = u / self.rc;
        self.ax + self.a * th.sin() * r + self.n * th.cos() * r + self.b * vv
    }
}

impl Prim for CurvedShield {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let (dx, dy, dz) = (p[0] - self.ax[0], p[1] - self.ax[1], p[2] - self.ax[2]);
        let x = dx * self.a[0] + dy * self.a[1] + dz * self.a[2];
        let y = dx * self.b[0] + dy * self.b[1] + dz * self.b[2];
        let z = dx * self.n[0] + dy * self.n[1] + dz * self.n[2];
        let r = (x * x + z * z).sqrt();
        let th = x.atan2(z);
        let rr = self.rr;
        let q0 = th.abs() * self.rc - self.hw + rr;
        let q1 = y.abs() - self.hh + rr;
        let q2 = (r - self.rc).abs() - self.t / 2.0;
        let qa = (q0.max(0.0).powi(2) + q1.max(0.0).powi(2)).sqrt() + q0.max(q1).min(0.0) - rr;
        qa.max(q2)
    }
}

/// Tower shield with a wrapping rim, bands, boss and sigil. Returns the shield.
fn shield(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3) {
    let t = cfg.pick(0.85, 1.2);
    let sh = CurvedShield::new(c, nrm, v(0.0, 0.0, 1.0), 7.0, 3.7, 5.3, t, 0.25);
    f.add(&sh, 0.0);
    let w = |u: f64, vv: f64, lift: f64| sh.f_w(u, vv, lift);
    // iron rim wrapping the edge: a tube centred in the thickness, proud of both faces
    let (hw, hh) = (sh.hw - 0.12, sh.hh - 0.12);
    let rim = {
        let mut all: Vec<V3> = linspace(-hw, hw, 14).map(|u| w(u, hh, -t / 2.0)).collect::<Vec<_>>();
        all.extend(linspace(hh, -hh, 18).map(|vv| w(hw, vv, -t / 2.0)).collect::<Vec<_>>()[1..].to_vec());
        all.extend(linspace(hw, -hw, 14).map(|u| w(u, -hh, -t / 2.0)).collect::<Vec<_>>()[1..].to_vec());
        all.extend(linspace(-hh, hh, 18).map(|vv| w(-hw, vv, -t / 2.0)).collect::<Vec<_>>()[1..].to_vec());
        all
    };
    biped::tube(f, &rim, &[(t * 0.5 + 0.22).max(cfg.r_feature(0.45))], 0.05, false);
    // two riveted iron bands across the face
    for vv in [3.0, -3.2] {
        let band = linspace(-hw, hw, 15).map(|u| w(u, vv, 0.02)).collect::<Vec<_>>();
        for (a, b) in band[..band.len() - 1].iter().copied().zip(band[1..].iter().copied()) {
            f.add(
                Cuboid(
                    a.lerp(b, 0.5),
                    v(0.5 * (b - a).len() + 0.05, 0.42, cfg.pick(0.18, 0.35)),
                    0.08,
                    M3([(b - a).unit(), sh.b, (b - a).unit().cross(sh.b)]),
                ),
                0.04,
            );
        }
        for u in linspace(-hw + 0.6, hw - 0.6, 5) {
            f.add(Sphere(w(u, vv, 0.18), cfg.r_feature(0.2)), 0.03);
        }
    }
    if !cfg.fdm {
        // plank seams between the bands
        for u in linspace(-2.6, 2.6, 5) {
            f.sub(Cone(w(u, 2.4, 0.03), w(u, -2.6, 0.03), 0.06, 0.06), 0.03);
        }
    }
    // boss: riveted flange, a raised dome and a knob
    f.add(Disc(w(0.0, 0.0, 0.05), sh.n.unit(), 1.75, (cfg.pick(0.32, 0.6)) / 2.0, 0.12), 0.04);
    for a in [45.0_f64, 135.0, 225.0, 315.0].map(f64::to_radians) {
        f.add(Sphere(w(1.38 * a.cos(), 1.38 * a.sin(), 0.24), cfg.r_feature(0.2)), 0.03);
    }
    f.add(Inter(Sphere(w(0.0, 0.0, -0.75), 1.6), Plane(w(0.0, 0.0, 0.12), (-sh.n).unit()), 0.05), 0.1);
    f.add(Sphere(w(0.0, 0.0, 0.95), cfg.r_feature(0.38)), 0.15);
    // sigil round the boss
    sigil(cfg, f, &w, 2.1, 8, 0.02, 0.24, 0.85);
    if cfg.fdm {
        // FDM: the notch leaves a lip under 1.0 mm
        return;
    }
    // a hacked notch in the upper rim
    let p0 = w(1.6, sh.hh + 0.1, 0.0);
    f.sub(Cuboid(p0, v(0.3, 0.5, t + 0.6), 0.05, M3([sh.a, sh.b, sh.n])), 0.03);
}

/// War standard planted behind the soldier: pole with ferrule, rings and grip wrap, crossbar,
/// finial, a banner in folds with the sigil, tassels.
fn standard(cfg: &Cfg, f: &mut Field, t: f64) -> f64 {
    let rp = cfg.r_haft(0.55);
    let foot = v(6.6, 4.4, t - 0.2);
    let topc = foot + v(-0.35, 0.2, 23.0);
    let ax = (topc - foot).unit();
    f.add(Cone(foot, topc, rp * 1.08, rp * 0.95), 0.1);
    f.add(Ellipsoid(foot + v(0.0, 0.0, 0.2), v(1.2, 1.1, 0.45), M3::ID), 0.3); // earth heaped round the foot
    f.add(Cone(foot + ax * 0.3, foot + ax * 1.4, rp * 1.35, rp * 1.18), 0.05); // iron ferrule
    for z in [1.45, 9.0, 12.2, 19.0] {
        // binding rings
        f.add(Ring(foot + ax * z, ax.unit(), rp * 1.05, cfg.r_feature(0.2)), 0.03);
    }
    if !cfg.fdm {
        // leather wrap of the hand grip: a raised spiral
        let mut pts: Vec<V3> = Vec::new();
        let u0 = ax.cross(v(1.0, 0.0, 0.0)).unit();
        let v0 = ax.cross(u0);
        for tt in linspace(0.0, 1.0, 60) {
            let a = tt * 2.0 * PI * 6.0;
            pts.push(foot + ax * (9.2 + 2.8 * tt) + (u0 * a.cos() + v0 * a.sin()) * (rp * 1.0));
        }
        for (a, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            f.add(Cone(a, b, 0.13, 0.13), 0.04);
        }
    }
    // spear-head finial and socket
    f.add(Cone(topc - ax * 0.2, topc + ax * 0.8, rp * 1.25, rp * 1.1), 0.05);
    f.add(Ring(topc + ax * 0.05, ax.unit(), rp * 1.22, cfg.r_feature(0.2)), 0.03);
    let blade_c = topc + ax * 0.8;
    let blade = [(0.0, -0.55), (1.0, -0.75), (2.6, 0.0), (1.0, 0.75), (0.0, 0.55)];
    f.add(
        Plate::new(blade_c, ax, ax.cross(v(0.0, 1.0, 0.0)).unit(), &blade, cfg.pick(0.7, 1.3)).beveled(
            cfg.pick(0.6, 1.15),
            0.3,
            &[true; 5],
        ),
        0.05,
    );
    // crossbar below the finial, the banner hanging from it toward the figure's left
    let cb = topc - ax * 1.2;
    let cside = v(-0.45, 0.9, 0.0).unit();
    let (a0, a1) = (cb - cside * 0.6, cb + cside * 5.4);
    f.add(Cone(a0, a1, cfg.r_feature(0.42), cfg.r_feature(0.42)), 0.08);
    for e in [a0, a1] {
        f.add(Sphere(e, cfg.r_feature(0.55)), 0.05);
        f.add(Cone(e, e + (e - cb).unit() * 0.45, cfg.r_feature(0.5), cfg.r_feature(0.32)), 0.04); // capped ends
    }
    // banner: a cloth sheet under the crossbar in vertical folds deepening toward the swallowtail hem,
    // bellied back by the wind
    let bt = cfg.pick(0.85, 1.6);
    let bc = cb + cside * 2.4 - v(0.0, 0.0, 0.3);
    let (u, vv) = (cside, v(0.0, 0.0, 1.0));
    let poly = vec![
        (-2.2, 0.0),
        (2.6, 0.0),
        (2.6, -7.5),
        (2.1, -7.8),
        (1.3, -6.6),
        (0.5, -8.1),
        (-0.15, -8.1),
        (-1.0, -6.6),
        (-1.75, -7.8),
        (-2.2, -7.5),
    ]; // swallowtail hem with blunted tips
    fn wfun(x: f64, y: f64) -> f64 {
        let dep = (-y / 8.0).clamp(0.0, 1.0);
        (0.1 + 0.3 * dep) * (2.0 * PI * x / 2.6 + 0.5 + 0.9 * dep).sin() + 0.5 * dep.powi(2)
    }
    let cloth = Cloth::new(bc, u, vv, &poly, bt, wfun, 1.2);
    f.add(&cloth, 0.05);
    f.add(Cone(bc + u * -2.2 - vv * 0.15, bc + u * 2.6 - vv * 0.15, cfg.r_feature(0.42), cfg.r_feature(0.42)), 0.06); // hem sleeve round the bar
    for x in [-1.4, 0.2, 1.8] {
        // loops over the crossbar
        f.add(Ring(bc + u * x + vv * 0.2, u.unit(), 0.45, cfg.r_feature(0.22)), 0.05);
    }
    sigil(cfg, f, &|x: f64, y: f64, lift: f64| cloth.f_w(x, y - 2.6, lift), 0.9, 8, -0.02, cfg.pick(0.22, 0.5), 0.6);
    if !cfg.fdm {
        // a band along the hem
        let hem = linspace(-2.0, 2.4, 11).map(|x| cloth.f_w(x, -6.0, -0.03)).collect::<Vec<_>>();
        for (a, b) in hem[..hem.len() - 1].iter().copied().zip(hem[1..].iter().copied()) {
            f.add(Cone(a, b, cfg.r_feature(0.2), cfg.r_feature(0.2)), 0.04);
        }
    }
    // tassel cords hanging from both crossbar ends
    for (e, dx) in [(a1, 0.15), (a0, -0.1)] {
        let c0 = e - v(0.0, 0.0, 0.4);
        let c1 = c0 + v(dx, 0.05, -2.2);
        f.add(Cone(c0, c1, cfg.r_feature(0.28), cfg.r_feature(0.28)), 0.05);
        f.add(Sphere(c1, cfg.r_feature(0.42)), 0.04); // knot
        f.add(Cone(c1, c1 + v(0.0, 0.0, -1.1), cfg.r_feature(0.32), cfg.r_feature(0.55)), 0.05);
    }
    blade_c[2] + 2.6 - t
}

fn base_dressing(cfg: &Cfg, f: &mut Field, t: f64) {
    for (x, y, r) in [(-6.8, -5.4, 0.9), (-7.6, -3.9, 0.55), (6.9, -5.6, 0.7), (-3.5, 8.2, 0.8), (8.9, -1.6, 0.5)] {
        f.add(Ellipsoid(v(x, y, t + 0.1), v(r * 1.2, r, r * 0.65), M3::ID), 0.2);
    }
    // a spent arrow lying on the ground, snapped
    let a = v(-2.0, -8.6, t + 0.35);
    let d = v(1.0, 0.25, 0.0).unit();
    f.add(Cone(a, a + d * 5.0, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.08);
    let side = v(0.0, 0.0, 1.0).cross(d);
    for sg in [-1.0, 1.0] {
        // fletching vanes
        f.add(
            Cuboid(
                a + d * 4.3 + side * sg * 0.45 + v(0.0, 0.0, 0.15),
                v(0.8, 0.35, cfg.pick(0.3, 0.5)),
                0.1,
                M3([d, side, v(0.0, 0.0, 1.0)]),
            ),
            0.05,
        );
    }
    f.add(Cone(a + d * 5.0, a + d * 5.6 + side * 0.15, cfg.r_haft(0.45), cfg.r_feature(0.3)), 0.05); // splintered end
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 711;
    let dd = DIAM;
    let (_, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.12);
    let (p, g) = pose(hh);
    let jj = p.solve();
    let s = jj.s;
    let (rc, rp) = (jj.rc, jj.rp);
    let pel = jj.pelvis;
    let pc = |q: V3| jj.chest + rc * (q * s);
    let pp = |q: V3| pel + rp * (q * s);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let tor = pose::torso(&jj, 0.0, 1.12);
    let mut ops: Vec<Op> = tor;
    ops.extend(bandit::torso_extra_ops(&jj));
    let (mut det, mut legs): (Vec<Op>, Vec<Op>) = (Vec::new(), Vec::new());
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::arm_ops(&jj, sx, 1.06, false));
        legs.extend(bandit::leg_ops(&jj, sx, 1.05));
        ops.extend(bandit::leg_ops(&jj, sx, 1.05));
        let (b, d) = bandit::boot_ops(cfg, &jj, sx, g, 0.42, false, 0.5);
        ops.extend(b);
        det.extend(d.into_iter().filter(|q| !(cfg.fdm && q.cut))); // FDM: no welt groove over the sole
    }
    let (hb, hd, ears) = head_ops(cfg, &jj);
    let helm = helm_ops(cfg, &jj);
    let (rh, lh) = (jj.hand[-1.0], jj.hand[1.0]);
    let u = SWORD_DIR.unit();
    let fb_r = human::grip_ops(cfg, rh, u, v(-1.0, 0.15, 0.3), cfg.r_haft(0.45), s * 1.05, 1.0, 245.0, true);
    let sh_n = SHIELD_N.unit();
    let (fb_l, fd_l) = pose::fist(cfg, lh, v(0.05, 0.1, 1.0), sh_n.cross(v(0.0, 0.0, 1.0)).unit() * -1.0, s * 1.05);
    let tip = rh + u * (0.9 + GRIP / 2.0 + BLADE);
    // tasset lames fitted round the hips and thighs, hung from the waist under the belt
    let lt = cfg.pick(1.0, 1.3);
    let z_top = pel[2] + 2.15 * s;
    let z_mid = pel[2] + 0.15 * s;
    let z_bot = jj.knee[1.0][2] + 0.9;
    let cuir_low = Ellipsoid(pp(v(0.0, -0.25, 2.4)), v(3.2, 2.5, 2.0) * s, rp);
    let mut obst: Vec<&dyn Prim> = ops[..2].iter().map(|o| &o.prim as &dyn Prim).collect();
    obst.push(&cuir_low);
    obst.extend(legs.iter().map(|o| &o.prim as &dyn Prim));
    let (lames, flap, tc) = tasset_lames(&jj, &obst, z_top, z_mid, z_bot, lt);
    let mut lame_parts: Vec<&dyn Prim> = lames.iter().map(|q| q as &dyn Prim).collect();
    lame_parts.push(&flap);
    let (los, his) = townsfolk::bounds(&[&ops, &det, &hb, &hd, &ears, &helm, &fb_r, &fb_l], &lame_parts);
    let mut lo = (los - V3::splat(1.4)).min(tip - V3::splat(2.0));
    let mut hi = (his + V3::splat(1.4)).max(tip + V3::splat(2.0));
    lo[0] = lo[0].min(-r_top);
    lo[1] = lo[1].min(-r_top);
    hi[0] = hi[0].max(r_top);
    hi[1] = hi[1].max(r_top);
    lo[2] = lo[2].max(hh - 1.0);
    hi[2] = hi[2].max(hh + 27.0);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.5);
    f.apply_each(&det);
    // cloth wraps round the calves (under the greaves, visible behind them)
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            let (kn, an) = (jj.knee[sx], jj.ankle[sx]);
            let axs = (an - kn).unit();
            let m = basis(axs, v(0.0, 0.0, 1.0));
            for j in 0..5 {
                let mut pts: Vec<V3> = Vec::new();
                for tt in linspace(0.0, 1.0, 13) {
                    let a = tt * 2.0 * PI;
                    let c0 = kn.lerp(an, 0.2 + 0.075 * j as f64 + 0.06 * tt);
                    if let Some(q) = f.surface_point(c0, m.0[0] * a.cos() + m.0[1] * a.sin(), 3.0) {
                        pts.push(q);
                    }
                }
                for (aa, bb) in pts.windows(2).map(|w| (w[0], w[1])) {
                    if (bb - aa).len() < 1.2 {
                        f.add(Cone(aa, bb, 0.13, 0.13), 0.06);
                    }
                }
            }
        }
    }
    // lamellar cuirass: a shell over chest, belly and back flaring over the hips, then plates
    f.add(Ellipsoid(pc(v(0.0, -0.1, -0.2)), v(3.65, 2.7, 3.25) * s, rc), 0.5);
    f.add(&cuir_low, 0.6);
    f.add(Ellipsoid(pc(v(0.0, 0.5, 0.2)), v(3.45, 2.3, 3.05) * s, rc), 0.5);
    let arms = [-1.0, 1.0].into_iter().map(|sx| (jj.sh[sx], jj.elbow[sx])).collect::<Vec<_>>();
    let (z_lo, z_hi) = (z_top - 0.4, jj.neck[2] - 0.9 * s);
    let cuirass_zone = |x: V3| {
        let mut ok = x[2] > z_lo && x[2] < z_hi;
        ok &= (x[0] - pel[0]).hypot(x[1] - pel[1]) < 5.6 * s;
        for (a, e) in arms.iter().copied() {
            let ab = e - a;
            let tt = ((x - a).dot(ab) / ab.dot(ab)).clamp(-0.2, 1.0);
            ok &= (x - a - ab * tt).len() > 1.75 * s;
        }
        ok
    };
    let (ph, pw, gw) = (cfg.pick(1.12, 1.45), cfg.pick(0.62, 1.0), cfg.pick(0.12, 0.24));
    let (amp, lw) = (cfg.pick(0.12, 0.17), cfg.pick(0.12, 0.22));
    lamellar(&mut f, &cuirass_zone, pel, up_c, fwd_c, ph, pw, gw, amp, lw, 0.3, None, None, true, true, None);
    // tasset lames and the front flap
    for lm in &lames {
        f.add(lm, 0.15);
    }
    let dth = 2.0 * PI / N_SLOTS;
    // the outer faces of the lames only: the inner faces stay plain and full thickness
    let lame_zone = |x: V3| {
        let mut d: f64 = 1e9;
        let mut out = false;
        for lm in &lames {
            d = d.min(lm.at(x));
            out |= lm.outward(x);
        }
        d < 0.22 && out && x[2] < z_top - 0.45
    };
    let lame_group = |x: V3| {
        let th = (x[0] - tc[0]).atan2(-(x[1] - tc[1]));
        modulo((th / dth).round_ties_even(), N_SLOTS)
    };
    let hw_l = lames[0].hw;
    // plain, full-thickness hems and side edges
    let lame_fade = |x: V3| {
        let th = (x[0] - tc[0]).atan2(-(x[1] - tc[1]));
        let rel = modulo(th - lame_group(x) * dth + PI, 2.0 * PI) - PI;
        let r = (x[0] - tc[0]).hypot(x[1] - tc[1]);
        let edge = (hw_l - rel.abs()) * r;
        ((x[2] - z_bot) / 0.35).clamp(0.0, 1.0) * ((edge - 0.08) / 0.25).clamp(0.0, 1.0)
    };
    lamellar(
        &mut f,
        &lame_zone,
        v(tc[0], tc[1], z_bot - 1.3 * gw),
        v(0.0, 0.0, 1.0),
        v(0.0, -1.0, 0.0),
        ph,
        pw,
        gw,
        amp,
        lw,
        0.3,
        Some(&lame_group),
        Some(&|gi: i64| gi as f64 * dth),
        false,
        true,
        Some(&lame_fade),
    );
    f.add(&flap, 0.15);
    let fz = flap.ll;
    let lw_ = flap.lw;
    let hem = SectorShell::new(
        lw_.a + lw_.w * (lw_.ll - 0.35),
        lw_.a + lw_.w * lw_.ll,
        lw_.ra + (lw_.rb - lw_.ra) * (lw_.ll - 0.35) / lw_.ll,
        lw_.rb,
        lt + 0.3,
        lw_.u,
        lw_.hw + 0.02,
        0.12,
    );
    f.add(hem, 0.05); // weighted hem
    for x in [-0.95, 0.95] {
        // raised binding down both edges of the flap
        let pts = linspace(0.7, fz - 0.4, 8).map(|z| flap.f_w(x * flap.r0 * flap.hw, z, -0.05)).collect::<Vec<_>>();
        biped::tube(&mut f, &pts, &[cfg.r_feature(0.24)], 0.06, false);
    }
    sigil(cfg, &mut f, &|x: f64, y: f64, lift: f64| flap.f_w(x, fz * 0.58 - y, lift), 0.6, 8, -0.03, cfg.pick(0.18, 0.5), 0.42);
    // belt and buckle at the waist, over the tops of the lames
    let wc = v(pel[0], pel[1], pel[2] + 2.22 * s);
    let belt = pose::surface_ring(&f, wc, rp * v(0.0, 0.1, 1.0), rp * v(0.0, -1.0, 0.0), 48, 0.0, 7.0, None);
    pose::add_strap(&mut f, &belt, wc, cfg.fdm_min(0.85 * s, 1.3), cfg.fdm_min(0.6, 1.0), true, 0.16, 2.5);
    if !belt.is_empty() {
        let front = belt
            .iter()
            .copied()
            .min_by(|&a, &b| a.dot(rp * v(0.0, 1.0, 0.0)).total_cmp(&b.dot(rp * v(0.0, 1.0, 0.0))))
            .expect("a point");
        let nq = human::grad(&f, front);
        let uu = v(0.0, 0.0, 1.0).cross(nq).unit();
        let mb = M3([uu, nq.cross(uu), nq]);
        f.add(Cuboid(front + nq * 0.22, v(0.65, 0.6, cfg.fdm_min(0.2, 0.5)), 0.1, mb), 0.05);
        f.sub(Cuboid(front + nq * 0.45, v(0.38, 0.32, 0.2), 0.05, mb), 0.03);
        let rside = belt
            .iter()
            .copied()
            .max_by(|&a, &b| a.dot((rp * v(-1.0, 0.6, 0.0)).unit()).total_cmp(&b.dot((rp * v(-1.0, 0.6, 0.0)).unit())))
            .expect("a point"); // pouch on the right hip
        let nq = human::grad(&f, rside);
        let uu = v(0.0, 0.0, 1.0).cross(nq).unit();
        let mp = M3([uu, nq.cross(uu), nq]);
        let pc = rside + nq * 0.6 - v(0.0, 0.0, 0.8);
        f.add(Cuboid(pc, v(0.8, 0.9, 0.48), 0.32, mp), 0.12);
        f.add(Cuboid(pc + nq * 0.4 + v(0.0, 0.0, 0.42), v(0.84, 0.5, cfg.fdm_min(0.14, 0.5)), 0.16, mp), 0.05);
    }
    // pauldrons, laced vambraces, greaves
    for sx in [-1.0, 1.0] {
        let sh = jj.sh[sx];
        let out = (rc * v(sx * 1.0, 0.05, 0.6)).unit();
        outfit::pauldron(cfg, &mut f, sh + out * 0.55, out, up_c, 1.8 * s, 2);
        let (el, wr) = (jj.elbow[sx], jj.wrist[sx]);
        let axf = (wr - el).unit();
        let lf = (wr - el).len();
        let (v0, v1) = (el + axf * 0.38 * lf, wr + axf * 0.12);
        f.add(Cone(v0, v1, 0.98 * s, 0.76 * s), 0.12);
        for (t, rr) in [(0.0, 0.99), (1.0, 0.77)] {
            f.add(Ring(v0.lerp(v1, t), axf.unit(), (rr + 0.03) * s, cfg.r_feature(0.2)), 0.04); // rolled edges
        }
        if !cfg.fdm {
            // criss-cross lacing up the inside of the vambrace
            let inner = v(-sx * 0.6, 0.2, 0.8).perp(axf);
            let sd = axf.cross(inner);
            for i in 0..4 {
                let a = v0.lerp(v1, 0.12 + 0.2 * i as f64);
                let b = v0.lerp(v1, 0.22 + 0.2 * i as f64);
                let rrrr = (0.98 - 0.22 * (0.17 + 0.2 * i as f64)) * s + 0.04;
                for sg in [-1.0, 1.0] {
                    let p0 = a + (inner * 0.32_f64.cos() + sd * sg * 0.32_f64.sin()) * rrrr;
                    let p1 = b + (inner * 0.32_f64.cos() - sd * sg * 0.32_f64.sin()) * rrrr;
                    f.add(Cone(p0, p1, 0.11, 0.11), 0.03);
                }
            }
        }
        let (kn, an) = (jj.knee[sx], jj.ankle[sx]);
        let axs = (an - kn).unit();
        let ls = (an - kn).len();
        let kfw = v(jj.toe[sx][0], jj.toe[sx][1], 0.0).perp(axs);
        let gt = cfg.pick(0.6, 1.05);
        let (g0, g1) = (kn + axs * 0.55 * s, kn + axs * 0.5 * ls);
        let greave = SectorShell::new(g0, g1, 1.12 * s, 0.95 * s, gt, kfw, 1.85, 0.2);
        f.add(Cone(g0, g1, (1.12 * s - gt / 2.0) * 0.98, (0.95 * s - gt / 2.0) * 0.98), 0.2); // padding under the plate
        f.add(&greave, 0.12);
        let ridge = linspace(0.3, greave.ll - 0.2, 6).map(|z| greave.f_w(0.0, z, -0.05)).collect::<Vec<_>>();
        biped::tube(&mut f, &ridge, &[cfg.r_feature(0.22)], 0.12, false); // centre ridge
        // rolled top and bottom edges
        for z in [0.12, greave.ll - 0.1] {
            let pts = linspace(-1.7, 1.7, 9).map(|x| greave.f_w(x * (1.1 * s), z, -gt * 0.5)).collect::<Vec<_>>();
            biped::tube(&mut f, &pts, &[cfg.r_feature(0.2)], 0.05, false);
        }
        f.add(
            Ellipsoid(kn + kfw * 0.75 * s, v(1.05, 0.55, 1.0) * s, M3([0, 2, 1].map(|i| basis(kfw, v(0.0, 0.0, 1.0)).0[i]))),
            0.15,
        ); // knee cop
        f.add(Sphere(kn + kfw * 1.25 * s, cfg.r_feature(0.3)), 0.08); // boss on the cop
        for t in [0.3, 0.72] {
            // straps round the back of the calf
            let c0 = g0.lerp(g1, t);
            let ring = pose::surface_ring(&f, c0, axs, -kfw, 11, 0.0, 3.5, Some((-1.35, 1.35)));
            pose::add_strap(&mut f, &ring, c0, cfg.fdm_min(0.42, 1.1), cfg.fdm_min(0.22, 0.8), false, 0.06, 1.5);
        }
    }
    // head, ears, helm
    townsfolk::apply_padded(&mut f, &hb, 0.5);
    townsfolk::apply_padded(&mut f, &hd, 0.5);
    f.apply_each(&ears);
    f.apply_each(&helm);
    // shield on the left forearm, the hand on its grip behind
    let (el, wr) = (jj.elbow[1.0], jj.wrist[1.0]);
    let fa = el.lerp(wr, 0.6);
    let sc_c = fa + sh_n * (1.1 * s + cfg.pick(0.85, 1.2) / 2.0 + 0.3) + v(0.0, 0.0, -0.6);
    shield(cfg, &mut f, sc_c, sh_n);
    let axf = (wr - el).unit();
    for t in [0.3, 0.85] {
        f.add(Ring(el.lerp(wr, t), axf.unit(), 1.08 * s, cfg.r_feature(0.3)), 0.06); // enarmes
    }
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    // sword, levelled past the shield's right edge, in a knuckled grip
    arms::longsword(cfg, &mut f, tip, -u, v(1.0, 0.0, 0.15), BLADE, GRIP, None, None);
    let sword_tip = tip[2] - hh;
    f.apply_each(&fb_r);
    // skin texture on the face
    let hc = jj.head;
    let na = Noise3::new(0.7, seed + 3);
    f.ripple(0.35, |p| if (p - hc).len() < 2.9 * jj.hs { 0.035 * na.at(p) } else { 0.0 });
    let standard_top = standard(cfg, &mut f, hh);
    base_dressing(cfg, &mut f, hh);
    f.map(|w, dist| dist.max(hh - 0.6 - w[2]));
    f.map(|w, dist| dist.max((w[0].powi(2) + w[1].powi(2)).sqrt() - (r_top - 0.25)));
    let m_body = f.to_solid()?;
    let crown = jj.crown[2] - hh;
    let base = textured_base(dd, Style::Rocky, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", crown), ("standard_top", standard_top), ("sword_tip", sword_tip)])
}

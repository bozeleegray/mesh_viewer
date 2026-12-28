//! Goblin Boss (#53), Small, 25 mm base: a scarred, older goblin chieftain standing in a commanding but
//! natural contrapposto: weight on the right leg (its hip higher, the pelvis shifted over that foot), the left
//! leg relaxed and set forward, both knees flexed by IK; the chest counter-tilted and turned back against the
//! hips, head up and turned toward the shield side; a forged scimitar raised high in the right hand to rally
//! the warband, and a wooden round shield carried forward on the left forearm.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::Pair;
use crate::geom::UP;
use crate::geom::V3;
use crate::geom::basis;
use crate::geom::frame;
use crate::geom::linspace;
use crate::geom::rot;
use crate::geom::v;
use crate::kits::biped;
use crate::kits::common;
use crate::kits::monster::bugbear;
use crate::kits::monster::goblin_boss;
use crate::kits::outfit;
use crate::kits::outfit::Layer;
use crate::kits::outfit::ShellCap;
use crate::kits::place;
use crate::kits::pose;
use crate::kits::skirmisher;
use crate::kits::snake::ProfileLimb;
use crate::kits::townsfolk;
use crate::noise::Noise2;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Local;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// Hanging hide cape: the bugbear's drape with narrower ragged tongues, its edges wrapping forward round the shoulder
/// blades, most at the top and less toward the hem, by `wrap` mm. The side edges are cut square to the hide, not to X,
/// so a fold or the wrap meeting an edge never leaves a knife-edge wedge.
struct Cape {
    x0: f64,
    half: (f64, f64),
    y: (f64, f64),
    z: (f64, f64),
    t: f64,
    lam: f64,
    fold: f64,
    phase: f64,
    rag_amp: f64,
    wrap: f64,
    rag: Noise2,
    wob: Noise2,
}

impl Cape {
    /// Middle of the hide at (x, z), and how far down that is (0 at the top, 1 at the hem).
    fn middle(&self, x: f64, z: f64) -> (f64, f64) {
        let s = ((self.z.0 - z) / (self.z.0 - self.z.1)).clamp(0.0, 1.25);
        let lam = self.lam * (0.75 + 0.45 * s);
        let ph = 2.0 * PI * x / lam + self.phase + self.wob.at(x / 1.2, z / 4.0);
        let amp = self.fold * (s + 0.04).sqrt() * (0.75 + 0.45 * self.wob.at(x / 0.9 + 7.0, z / 2.5 + 3.0));
        let ys = self.y.0 + (self.y.1 - self.y.0) * s + amp * ph.sin();
        let sc = s.clamp(0.0, 1.0);
        let hw = self.half.0 + (self.half.1 - self.half.0) * sc;
        (ys - self.wrap * (x / hw).clamp(-1.2, 1.2).powi(2) * (1.0 - 0.55 * sc), s)
    }
}

impl Prim for Cape {
    fn bbox(&self) -> (V3, V3) {
        let m = self.fold + self.t + 0.6;
        let lo = v(self.x0 - self.half.1 - 1.0, self.y.0.min(self.y.1) - m - self.wrap, self.z.1 - 1.6);
        (lo, v(self.x0 + self.half.1 + 1.0, self.y.0.max(self.y.1) + m, self.z.0 + 0.6))
    }
    fn at(&self, p: V3) -> f64 {
        let (x, z) = (p[0] - self.x0, p[2]);
        let (ys, s) = self.middle(x, z);
        let e = 0.03;
        let gx = (self.middle(x + e, z).0 - self.middle(x - e, z).0) / (2.0 * e);
        let gz = (self.middle(x, z + e).0 - self.middle(x, z - e).0) / (2.0 * e);
        let g2 = 1.0 + gx * gx + gz * gz;
        let dp = (p[1] - ys).abs() / g2.sqrt() - self.t / 2.0;
        let xm = x + (p[1] - ys) * gx / g2; // foot of the point on the mid-surface: the side edges stay square to the hide
        let dx = (xm.abs() - (self.half.0 + (self.half.1 - self.half.0) * s)) * (1.0 + gx * gx).sqrt();
        let hem = self.z.1 + self.rag_amp * self.rag.at(x / 1.1, 3.0);
        let dz = (hem - z).max(z - self.z.0);
        let rr = 0.3 * self.t;
        let q = v(dp, dx, dz) + V3::splat(rr);
        q.max(V3::splat(0.0)).len() + q[0].max(q[1]).max(q[2]).min(0.0) - rr
    }
}

/// Skirt of a mail shirt hanging under its own weight: an elliptic tube from z_top down to the hem whose
/// centre and radii run from (ct, rt) to (cb, rb), with soft vertical folds deepening toward the hem
/// (`folds` round, amplitude amp) and a hem that dips front and back.
struct MailSkirt {
    ct: (f64, f64),
    cb: (f64, f64),
    rt: (f64, f64),
    rb: (f64, f64),
    zt: f64,
    zb: f64,
    nf: f64,
    amp: f64,
    ph: f64,
    lo: V3,
    hi: V3,
}

impl MailSkirt {
    #[allow(clippy::too_many_arguments)]
    fn new(
        ct: (f64, f64),
        cb: (f64, f64),
        rt: (f64, f64),
        rb: (f64, f64),
        zt: f64,
        zb: f64,
        nf: f64,
        amp: f64,
        seed: u64,
    ) -> MailSkirt {
        let ph = Rng::new(seed).uniform(0.0, 6.28);
        let m = rt.0.max(rt.1).max(rb.0.max(rb.1)) + amp + 0.6;
        let lo = v(ct.0.min(cb.0) - m, ct.1.min(cb.1) - m, zb - 1.0);
        let hi = v(ct.0.max(cb.0) + m, ct.1.max(cb.1) + m, zt + 0.6);
        MailSkirt { ct, cb, rt, rb, zt, zb, nf, amp, ph, lo, hi }
    }
    fn hem(&self, th: f64) -> f64 {
        self.zb - 0.3 * th.cos().powi(2) + 0.1 * (11.0 * th + self.ph).sin() // dips front and back
    }
    fn frame_at(&self, z: f64) -> (f64, f64, f64, f64, f64) {
        let s = ((self.zt - z) / (self.zt - self.zb)).clamp(0.0, 1.0);
        let cx = self.ct.0 + (self.cb.0 - self.ct.0) * s;
        let cy = self.ct.1 + (self.cb.1 - self.ct.1) * s;
        let rx = self.rt.0 + (self.rb.0 - self.rt.0) * s;
        let ry = self.rt.1 + (self.rb.1 - self.rt.1) * s;
        (s, cx, cy, rx, ry)
    }
}

impl Prim for MailSkirt {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let (s, cx, cy, rx, ry) = self.frame_at(p[2]);
        let (dx, dy) = (p[0] - cx, p[1] - cy);
        let th = dx.atan2(-dy);
        let rho = ((dx / rx).powi(2) + (dy / ry).powi(2)).sqrt();
        let fold = self.amp * s.powf(1.3) * (self.nf * th + 1.2 * (3.0 * th + self.ph).sin()).sin();
        let dr = (rho - 1.0) * rx.min(ry) - fold;
        let dz = (p[2] - self.zt).max(self.hem(th) - p[2]);
        (dr * 0.8).max(dz)
    }
}

/// Trunk: pelvis and belly in the pelvis frame Lp, ribcage and upper back in the chest frame Lc.
/// Returns (ops, clothing shells [(centre, radii, R, k)], muscle shells for the mail).
fn torso_parts(lp: Local, lc: Local) -> (Vec<Op>, Vec<(V3, V3, M3, f64)>, Vec<(V3, V3, M3, f64)>) {
    // pelvis
    // a small paunch
    // broad ribcage
    // upper back
    let parts = vec![
        (lp, v(0.0, 0.15, 0.0), v(1.9, 1.4, 1.2), 0.0),
        (lp, v(0.0, -0.3, 1.3), v(1.75, 1.45, 1.15), 0.8),
        (lc, v(0.0, -0.05, 1.6), v(2.15, 1.55, 1.65), 0.8),
        (lc, v(0.0, 0.5, 2.45), v(2.1, 1.2, 1.1), 0.7),
    ];
    let shells = parts.iter().copied().map(|(l, q, r, k)| (l.p(q), r, l.r, k)).collect::<Vec<_>>();
    let mut ops = shells.iter().copied().map(|(c, r, rr, k)| add(Ellipsoid(c, r, rr), k)).collect::<Vec<_>>();
    let mut mus: Vec<(Local, V3, V3, Option<M3>, f64)> = Vec::new();
    for sx in [-1.0, 1.0] {
        // pectorals
        // scapulae
        // latissimus
        // obliques over the hips
        mus.push((lc, v(sx * 0.95, -1.15, 2.35), v(0.95, 0.42, 0.68), None, 0.35));
        mus.push((lc, v(sx * 1.15, 1.35, 2.05), v(0.85, 0.35, 1.1), Some(rot(0.0, sx * 10.0, sx * 12.0)), 0.3));
        mus.push((lc, v(sx * 1.75, 0.45, 1.1), v(0.55, 1.0, 1.15), None, 0.45));
        mus.push((lp, v(sx * 1.6, -0.2, 1.2), v(0.5, 0.95, 0.85), None, 0.5));
    }
    for (l, q, r, rl, k) in mus.iter().copied() {
        ops.push(add(l.ell(q, r, rl.unwrap_or(M3::ID)), k));
    }
    let muscle_shells = mus
        .iter()
        .copied()
        .map(|(l, q, r, rl, k)| {
            (
                l.p(q),
                r,
                match rl {
                    Some(rl) => l.r * rl,
                    None => l.r,
                },
                k,
            )
        })
        .collect::<Vec<_>>();
    for sx in [-1.0, 1.0] {
        // trapezius sloping from the neck to the shoulders
        ops.push(add(lc.cone(v(sx * 0.3, 0.45, 3.2), v(sx * 2.15, 0.3, 2.75), 0.62, 0.42), 0.45));
    }
    (ops, shells, muscle_shells)
}

/// Goblin (scimitar) arm with more bulk: fuller biceps and triceps, a thicker deltoid and corded
/// forearm muscles.
fn arm_ops(cfg: &Cfg, s: V3, e: V3, w: V3) -> Vec<Op> {
    let (ua, fa) = (e - s, w - e);
    let fl_u = fa.perp(ua.unit());
    let fl_f = (-ua).perp(fa.unit());
    let out_f = fa.cross(fl_f).unit();
    let sign = if s[0] > 0.0 {
        1.0
    } else if s[0] < 0.0 {
        -1.0
    } else {
        0.0
    };
    let side = v(sign, 0.0, 0.25).perp(ua.unit());
    let mut ops = skirmisher::arm_ops(cfg, s, e, w);
    ops.extend([
        add(bugbear::seg_ell(s, e, 0.18, v(0.52, 0.5, 0.8), side * 0.18, fl_u), 0.2), // deltoid bulk
        add(bugbear::seg_ell(s, e, 0.55, v(0.38, 0.38, 0.78), fl_u * 0.27, fl_u), 0.15), // biceps belly
        add(bugbear::seg_ell(s, e, 0.42, v(0.4, 0.38, 0.85), -fl_u * 0.25, fl_u), 0.15), // triceps
        add(bugbear::seg_ell(e, w, 0.25, v(0.42, 0.38, 0.7), out_f * 0.22 + fl_f * 0.08, fl_f), 0.15), // brachioradialis
        add(bugbear::seg_ell(e, w, 0.33, v(0.38, 0.36, 0.72), -out_f * 0.18 + fl_f * 0.12, fl_f), 0.15), // flexors
    ]);
    ops
}

/// Goblin (scimitar) leg with heavier quadriceps and calf.
fn leg_ops(cfg: &Cfg, hp: V3, k: V3, a: V3, side: f64) -> Vec<Op> {
    let (mut ops, sf) = skirmisher::leg_ops(cfg, hp, k, a, side);
    let tf = (k - (hp + a) / 2.0).perp((a - hp).unit()).perp((k - hp).unit());
    // heavier shin, a swept section
    let shin = [(0.0, 0.52, 0.5, 0.0), (0.3, 0.46, 0.5, -0.06), (0.7, 0.36, 0.36, 0.0), (1.0, 0.3, 0.3, 0.0)];
    ops.extend([
        add(bugbear::seg_ell(hp, k, 0.55, v(0.72, 0.6, 1.3), tf * 0.32, tf), 0.3), // quadriceps
        add(bugbear::seg_ell(k, a, 0.3, v(0.62, 0.58, 1.1), -sf * 0.35, sf), 0.25), // calf
        add(ProfileLimb::new(cfg, k, k.lerp(a, 0.85), sf, &shin), 0.2),
        add(bugbear::seg_ell(hp, k, 0.82, v(0.6, 0.55, 0.7), (k - hp).cross(tf).unit() * side * 0.15, tf), 0.2), // above the knee
    ]);
    ops
}

/// Forged horned helm on the goblin (scimitar) cranium: an iron cap with a rolled rim and a riveted
/// brow band, four riveted frame bands rising to an apex knob, dents, and two ridged horns curving out and
/// up from riveted iron collars. Returns (add ops, dent / groove ops).
fn helm_ops(cfg: &Cfg, c: V3, rr: M3) -> (Vec<Op>, Vec<Op>) {
    let cc = c;
    let p = |q: V3| cc + rr * q;
    let ss = p(v(0.0, 0.45, 0.3)); // the middle of the cranium
    let aa = rr * v(0.0, 0.3, 1.0).unit();
    let t = cfg.pick(0.6, 1.0);
    let rrrr = 2.08 + t / 2.0;
    let ro = rrrr + t / 2.0; // outer surface
    let u = aa.cross(rr * v(1.0, 0.0, 0.0)).unit();
    let w = u.cross(aa);
    let al = 76.0_f64.to_radians();
    let sph = |th: f64, az: f64, r: f64| ss + (aa * th.cos() + (w * az.cos() + u * az.sin()) * th.sin()) * r;
    let mut ops = vec![add(ShellCap(ss, rrrr, t, aa, 76.0), 0.08)];
    let azs = common::arange(0.0, 361.0, 10.0).map(|q| q.to_radians()).collect::<Vec<_>>();
    // Rims and bands are each one Tube (the hard union of their segments): blending every short segment on
    // its own left a bead at each joint, so the iron read as strings of pearls.
    let tb = |pts: &[V3], r: f64| add(Tube::new(pts, &vec![r; pts.len()], false), 0.06);
    ops.push(tb(&azs.iter().copied().map(|a| sph(al, a, ro)).collect::<Vec<_>>(), cfg.r_feature(0.27))); // rolled rim
    let bw = al - 0.17;
    ops.push(tb(&azs.iter().copied().map(|a| sph(bw, a, ro - 0.1)).collect::<Vec<_>>(), cfg.r_feature(0.24))); // brow band, a flat strap more than a roll
    for a in common::arange(0.0, 360.0, cfg.choose(45, 60) as f64).map(|q| q.to_radians()) {
        ops.push(add(Sphere(sph(bw, a, ro + 0.02), cfg.r_feature(0.13)), 0.04)); // low band rivets
    }
    for a0 in [45.0_f64, 135.0, 225.0, 315.0].map(f64::to_radians) {
        // frame bands from the brow band to the apex
        let ths = linspace(0.08, bw - 0.05, 7).collect::<Vec<_>>();
        ops.push(tb(&ths.iter().copied().map(|th| sph(th, a0, ro - 0.1)).collect::<Vec<_>>(), cfg.r_feature(0.2)));
        ops.push(add(Sphere(sph(ths[3], a0, ro + 0.0), cfg.r_feature(0.12)), 0.04)); // one low rivet per band
    }
    // neck guard: two riveted lames flaring down over the back of the skull, the lower edge rolled
    let ab = rr * v(0.0, 1.0, -0.25).unit();
    ops.push(add(ShellCap(ss, rrrr + 0.08, t, ab, 50.0), 0.08));
    let ub = ab.cross(rr * v(1.0, 0.0, 0.0)).unit();
    let wb = ub.cross(ab);
    let nb = |th: f64, az: f64, r: f64| ss + (ab * th.cos() + (wb * az.cos() + ub * az.sin()) * th.sin()) * r;
    let lb = 50.0_f64.to_radians();
    let azb = common::arange(5.0, 176.0, 10.0).map(|q| q.to_radians()).collect::<Vec<_>>(); // az 0: the left side, 90: down
    ops.push(tb(&azb.iter().copied().map(|a| nb(lb, a, ro + 0.06)).collect::<Vec<_>>(), cfg.r_feature(0.25)));
    let azm = common::arange(-15.0, 196.0, 10.0).map(|q| q.to_radians()).collect::<Vec<_>>(); // the overlap of a second, lower lame
    ops.push(tb(&azm.iter().copied().map(|a| nb(0.5, a, ro + 0.02)).collect::<Vec<_>>(), cfg.r_feature(0.2)));
    for a in [30.0_f64, 150.0].map(f64::to_radians) {
        ops.push(add(Sphere(nb(0.5, a, ro + 0.12), cfg.r_feature(0.12)), 0.04));
    }
    for a in [-115.0_f64, -65.0].map(f64::to_radians) {
        ops.push(add(Sphere(nb(0.62, a, ro + 0.08), cfg.r_feature(0.13)), 0.04)); // rivets holding it to the cap
    }
    ops.push(add(Sphere(sph(0.0, 0.0, ro - 0.02), 0.34), 0.15)); // low apex boss where the bands meet
    let mut cuts: Vec<Op> = Vec::new();
    for (th, az, r) in [(0.55, 2.6, 0.55), (0.95, 4.1, 0.45), (0.4, 5.6, 0.4)] {
        // dents beaten into the iron
        cuts.push(sub(Sphere(sph(th, az, ro + r - 0.1), r), 0.15));
    }
    // horns: tapering, curving out and then up and forward, with growth ridges, set in riveted collars
    for sx in [-1.0, 1.0] {
        let (p0, p1, p2) = (p(v(sx * 1.75, 0.55, 1.3)), p(v(sx * 3.55, 0.65, 1.45)), p(v(sx * 3.85, -0.45, 3.45)));
        let ts = linspace(0.0, 1.0, 15).collect::<Vec<_>>();
        let pts =
            ts.iter().copied().map(|s| p0 * (1.0 - s).powi(2) + p1 * (2.0 * (1.0 - s) * s) + p2 * (s * s)).collect::<Vec<_>>();
        let rs = ts.iter().copied().map(|s| 0.7 + (cfg.r_feature(0.2) - 0.7) * s.powf(0.9)).collect::<Vec<_>>();
        ops.extend((0..ts.len() - 1).map(|i| add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), 0.05)));
        let tg = |s: f64| ((p1 - p0) * (2.0 * (1.0 - s)) + (p2 - p1) * (2.0 * s)).unit();
        let bez = |s: f64| p0 * (1.0 - s).powi(2) + p1 * (2.0 * (1.0 - s) * s) + p2 * (s * s);
        let rad = |s: f64| 0.7 + (cfg.r_feature(0.2) - 0.7) * s.powf(0.9);
        let sc: f64 = 0.17; // collar round the horn root, riveted
        let (cu, cv, _) = frame(tg(sc), UP);
        let ring = common::arange(0.0, 361.0, 20.0)
            .map(|q| q.to_radians())
            .map(|a| bez(sc) + (cu * a.cos() + cv * a.sin()) * (rad(sc) + 0.02))
            .collect::<Vec<_>>();
        ops.push(tb(&ring, cfg.r_feature(0.2)));
        for a in [60.0_f64, 240.0].map(f64::to_radians) {
            ops.push(add(Sphere(bez(sc) + (cu * a.cos() + cv * a.sin()) * (rad(sc) + 0.16), cfg.r_feature(0.13)), 0.04));
        }
        if !cfg.fdm {
            // growth ridges: shallow grooves ringing the horn
            for s in linspace(0.3, 0.75, 5) {
                let (cu, cv, _) = frame(tg(s), UP);
                let ring = common::arange(0.0, 361.0, 30.0)
                    .map(|q| q.to_radians())
                    .map(|a| bez(s) + (cu * a.cos() + cv * a.sin()) * (rad(s) + 0.07))
                    .collect::<Vec<_>>();
                cuts.extend(
                    ring[..ring.len() - 1]
                        .iter()
                        .copied()
                        .zip(ring[1..].iter().copied())
                        .map(|(a, b)| sub(Cone(a, b, 0.07, 0.07), 0.03)),
                );
            }
        }
    }
    (ops, cuts)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 53;
    let dd = DIAM;
    let (_, hh, r_top) = base_dims(dd);
    let h = cfg.vox(cfg.pick(0.074, 0.08));
    let zz = |z: f64| hh + z;
    let g = hh + 0.05;
    // contrapposto: pelvis over the right (standing) foot, left hip dropped and turned forward;
    // chest counter-tilted, turned back and thrust out
    let pel = v(-0.35, 0.45, zz(8.15));
    let rp = rot(4.0, 8.0, -10.0);
    let lp = Local { c: pel, r: rp, s: 1.0 };
    let rc = rot(-6.0, -8.0, 7.0);
    let lc = Local { c: lp.p(v(0.0, -0.05, 1.35)) + v(0.3, 0.0, 0.0), r: rc, s: 1.0 };
    let (mut ops, shells, mshells) = torso_parts(lp, lc);
    let sh = Pair([-1.0, 1.0].map(|sx: f64| lc.p(v(sx * 2.4, 0.2, 2.55))));
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(sh[sx], 0.72), 0.35));
    }
    // neck and head: chin up, turned a little toward the shield side
    let neck0 = lc.p(v(0.0, 0.25, 2.9));
    let head_c = lc.p(v(0.0, -0.6, 5.75));
    let head_r = rot(-7.0, -3.0, 12.0);
    let pp = |q: V3| head_c + head_r * q;
    ops.push(add(Cone(neck0, pp(v(0.0, 0.35, -1.0)), 0.98, 0.74), 0.45));
    for sx in [-1.0, 1.0] {
        // sternocleidomastoids
        ops.push(add(
            Cone(pp(v(sx * 1.05, 0.55, -1.05)), lc.p(v(sx * 0.32, -1.2, 2.85)), cfg.pick(0.36, 0.5), cfg.pick(0.32, 0.5)),
            0.25,
        ));
    }
    ops.push(add(Sphere(pp(v(0.0, -0.9, -1.75)).lerp(lc.p(v(0.0, -1.0, 3.0)), 0.45), 0.3), 0.2)); // Adam's apple
    let (hb, hd, ears) = skirmisher::head_ops(cfg, head_c, head_r);
    ops.extend(hb);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r, head_r);
    for sx in [-1.0, 1.0] {
        // aged: sagging jowls under the jaw angles
        ops.push(add(ee(v(sx * 1.0, -1.15, -1.45), v(0.5, 0.55, 0.42)), 0.35));
    }
    // legs: weight on the right, the left leg relaxed and set forward; knees flexed by IK
    let hips = Pair([-1.0, 1.0].map(|sx: f64| lp.p(v(sx * 1.2, 0.15, -0.45))));
    let ankles = Pair([v(-1.85, 0.85, zz(1.1)), v(2.2, -1.95, zz(1.1))]);
    let poles = Pair([v(-0.2, -1.0, 0.1), v(0.3, -1.0, 0.15)]);
    let mut legs = Pair([[V3::splat(0.0); 3]; 2]);
    let mut feet = Vec::new();
    for sx in [-1.0, 1.0] {
        let (kk, aa) = place::two_bone(hips[sx], ankles[sx], 3.8, 3.7, poles[sx]);
        legs[sx] = [hips[sx], kk, aa];
        ops.extend(leg_ops(cfg, hips[sx], kk, aa, sx));
        let toes = if sx > 0.0 { v(0.25, -1.0, 0.0) } else { v(-0.35, -1.0, 0.0) };
        let (fo, fd) = skirmisher::foot_ops(cfg, aa, toes, g, sx, 0.0, 1.0, kk - aa);
        ops.extend(fo);
        feet.extend(fd);
    }
    // arms: scimitar raised high in the right hand, shield carried forward on the left forearm
    let rh = cfg.r_haft(0.42);
    let r_hand = v(-4.55, -1.3, zz(16.6));
    let s_axis = v(-0.18, -0.3, 1.0).unit();
    let r_out = v(-1.0, 0.25, 0.1).perp(s_axis);
    let (r_el, _) = place::two_bone(sh[-1.0], r_hand + r_out * (rh + 0.7) - s_axis * 0.2, 2.95, 2.75, v(-0.8, 0.45, -0.4));
    let l_wr = v(3.05, -3.0, zz(9.75));
    let (l_el, _) = place::two_bone(sh[1.0], l_wr, 2.95, 2.8, v(0.6, 0.6, -0.8));
    let arms = Pair([[sh[-1.0], r_el, r_hand + r_out * (rh + 0.55) - s_axis * 0.15], [sh[1.0], l_el, l_wr]]);
    for sx in [-1.0, 1.0] {
        let j = arms[sx];
        ops.extend(arm_ops(cfg, j[0], j[1], j[2]));
    }
    let (helm, helm_cuts) = helm_ops(cfg, head_c, head_r);
    // field (the raised scimitar and the shield are added later: make room for them)
    let (los, his) = townsfolk::bounds(&[&ops, &ears, &helm], &[]);
    let (lo, hi) = (los - V3::splat(1.5), his + V3::splat(1.5));
    let tipp = r_hand + s_axis * 9.5;
    let mut lo = lo.min(tipp - V3::splat(3.0));
    let mut hi = hi.max(tipp + V3::splat(3.0));
    lo[0] = lo[0].min(-r_top);
    lo[1] = lo[1].min(-r_top);
    hi[0] = hi[0].max(r_top);
    hi[1] = hi[1].max(r_top);
    lo[2] = lo[2].max(hh - 1.0);
    let mut f = Field::new(lo, hi, h);
    f.apply_ops(&ops);
    f.apply_ops(&hd);
    outfit::goblin_skin(cfg, &mut f, seed, &[], (head_c, head_r));
    // before the ears, so no wart or crease lands on an ear
    skirmisher::head_wrinkles(cfg, &mut f, head_c, head_r);
    f.apply_ops(&ears);
    f.apply_ops(&feet);
    // puckered scar from under the left eye down the cheek
    let srays = [(0.55, -1.0, -0.3), (0.68, -0.92, -0.48), (0.82, -0.8, -0.66), (0.95, -0.66, -0.85)]
        .into_iter()
        .map(|q| (head_c, head_r * v(q.0, q.1, q.2).unit()))
        .collect::<Vec<_>>();
    let spts = biped::rays_points(&f, &srays, 0.0, 5.0);
    if spts.len() > 2 {
        biped::tube(&mut f, &spts.iter().copied().map(|(p, nn)| p - nn * 0.06).collect::<Vec<_>>(), &[0.13], 0.05, false);
        if !cfg.fdm {
            biped::tube(&mut f, &spts.iter().copied().map(|(p, nn)| p + nn * 0.08).collect::<Vec<_>>(), &[0.06], 0.02, true);
        }
    }
    // forearm tendons and a vein; healed scars on the sword forearm and upper arm
    for [_, ee2, w] in arms.0 {
        let (u, vv, _) = frame(w - ee2, UP);
        for ang in [20.0_f64, 75.0, 200.0, 250.0] {
            let aa2 = ang.to_radians();
            let d = u * aa2.cos() + vv * aa2.sin();
            let pts = biped::rays_points(
                &f,
                &[0.4, 0.6, 0.8, 0.97].into_iter().map(|t| (ee2.lerp(w, t), d)).collect::<Vec<_>>(),
                0.0,
                2.0,
            )
            .into_iter()
            .map(|(p, nn)| p - nn * 0.05)
            .collect::<Vec<_>>();
            if pts.len() > 2 {
                biped::tube(&mut f, &pts, &vec![0.08, 0.1, 0.1, 0.09][..pts.len()], 0.06, false);
            }
        }
        if !cfg.fdm {
            let aa2 = 140.0_f64.to_radians();
            let rays = linspace(0.1, 0.85, 6)
                .map(|t| (ee2.lerp(w, t), u * (aa2 + 0.5 * (7.0 * t).sin()).cos() + vv * (aa2 + 0.5 * (7.0 * t).sin()).sin()))
                .collect::<Vec<_>>();
            let pts = biped::rays_points(&f, &rays, 0.0, 2.0).into_iter().map(|(p, nn)| p - nn * 0.04).collect::<Vec<_>>();
            if pts.len() > 2 {
                biped::tube(&mut f, &pts, &[0.09], 0.06, false); // raised vein
            }
        }
    }
    let [s0, ee2, w] = arms[-1.0];
    let (u, vv, _) = frame(w - ee2, UP);
    let welt = |a: f64| (u * a.cos() + vv * a.sin()).unit();
    let rays = linspace(0.12, 0.42, 5).map(|t| (ee2.lerp(w, t), welt(1.3 + 1.6 * t))).collect::<Vec<_>>();
    outfit::scar(cfg, &mut f, &rays, 0.1, true);
    let (u, vv, _) = frame(ee2 - s0, UP);
    let welt = |a: f64| (u * a.cos() + vv * a.sin()).unit();
    let rays = linspace(0.62, 0.88, 4).map(|t| (s0.lerp(ee2, t), welt(2.2 + 1.4 * t))).collect::<Vec<_>>();
    outfit::scar(cfg, &mut f, &rays, 0.1, true);
    // mail shirt: a second layer over the trunk and upper arms, cinched at the belt, the skirt hanging
    let gr = cfg.pick(0.32, 0.4);
    let mut sops = shells.iter().copied().map(|(c, r, rr, k)| add(Ellipsoid(c, r + V3::splat(gr), rr), k)).collect::<Vec<_>>();
    sops.extend(mshells.iter().copied().map(|(c, r, rr, k)| add(Ellipsoid(c, r + V3::splat(gr), rr), k)));
    for sx in [-1.0, 1.0] {
        sops.push(add(lc.cone(v(sx * 0.3, 0.45, 3.2), v(sx * 2.15, 0.3, 2.75), 0.62 + gr, 0.42 + gr), 0.45));
    }
    let zt = pel[2] + 1.2;
    let skirt = MailSkirt::new(
        (pel[0] + 0.05, pel[1] - 0.2),
        (pel[0] + 0.55, pel[1] - 0.55),
        (2.25, 1.85),
        (3.05, 2.5),
        zt,
        zz(5.4),
        7.0,
        0.32,
        seed + 3,
    );
    let (_, cx, cy, _, _) = skirt.frame_at(zz(5.4));
    let hems = common::arange(0.0, 360.0, 8.0).map(|t| t.to_radians()).map(|a| (a, skirt.hem(a) + 0.32)).collect::<Vec<_>>();
    sops.push(add(skirt, 0.5));
    for sx in [-1.0, 1.0] {
        let j = arms[sx];
        sops.push(add(Sphere(sh[sx], 0.72 + gr + 0.12), 0.45));
        sops.push(add(Cone(j[0], j[0].lerp(j[1], 0.5), 0.72 + gr, 0.62 + gr), 0.3)); // short sleeves
    }
    let shirt_cut = |p: V3, mut d: f64| {
        for sx in [-1.0, 1.0] {
            // sleeve ends square to the upper arm
            let j = arms[sx];
            let ax = (j[1] - j[0]).unit();
            let e = j[0].lerp(j[1], 0.5);
            if (p - e).len() < 2.0 {
                d = d.max((p - e).dot(ax));
            }
        }
        d
    };
    let shirt = Layer::over(&mut f, &sops, shirt_cut);
    outfit::round_mail(&mut f, |old, p| shirt.on(old, p), cfg.pick(0.5, 0.75), cfg.pick(0.075, 0.1));
    // riveted rings edging the hem (following its dips) and the sleeves
    let rays = hems.iter().map(|&(a, z)| (v(cx, cy, z), v(a.sin(), -a.cos(), 0.0))).collect::<Vec<_>>();
    let hem = biped::rays_points(&f, &rays, 0.0, 5.0);
    let mut run: Vec<(V3, V3)> = Vec::new();
    for p_n in hem.iter().copied().map(Some).chain([None]) {
        // strap each unbroken run (the slits break the ring)
        if let Some(p_n) = p_n.filter(|p| run.is_empty() || (p.0 - run[run.len() - 1].0).len() < 0.9) {
            run.push(p_n);
            continue;
        }
        if run.len() > 1 {
            biped::strap(cfg, &mut f, &run, 0.62, 0.24, 0.08, false, 0, 0.28);
        }
        run = match p_n {
            Some(p_n) => vec![p_n],
            None => vec![],
        };
    }
    for sx in [-1.0, 1.0] {
        let j = arms[sx];
        let e = j[0].lerp(j[1], 0.47);
        let (cu, cv, _) = frame(j[1] - j[0], UP);
        let rg = biped::rays_points(
            &f,
            &common::arange(0.0, 360.0, 30.0)
                .map(|t| t.to_radians())
                .map(|a| (e, cu * a.cos() + cv * a.sin()))
                .collect::<Vec<_>>(),
            0.0,
            2.5,
        );
        if rg.len() > 3 {
            biped::strap(cfg, &mut f, &rg, 0.5, 0.22, 0.08, true, 0, 0.28);
        }
    }
    // belt cinching the mail, buckle and pouch
    let bc = lp.p(v(0.0, -0.1, 1.05));
    let belt = biped::rays_points(
        &f,
        &common::arange(0.0, 360.0, 12.0)
            .map(|t| t.to_radians())
            .map(|a| (bc, rp * v(a.cos(), a.sin(), 0.0)))
            .collect::<Vec<_>>(),
        0.0,
        5.0,
    );
    biped::strap(
        cfg,
        &mut f,
        &belt.iter().copied().map(|(p, nn)| (p - nn * 0.12, nn)).collect::<Vec<_>>(),
        0.8,
        0.3,
        0.08,
        true,
        0,
        0.28,
    );
    let nb = rp * v(0.0, -1.0, 0.0);
    if let Some(bk) = f.surface_point(bc, nb, 5.0) {
        let bm = basis(nb, rp * v(0.0, 0.0, 1.0));
        f.add(Cuboid(bk + nb * 0.05, v(0.48, 0.45, 0.3), 0.1, bm), 0.04); // buckle frame
        f.sub(Cuboid(bk + nb * 0.48, v(0.26, 0.24, 0.15), 0.05, bm), 0.02);
        f.add(
            Cone(
                bk + nb * 0.25 + rp * v(0.0, 0.0, 0.3),
                bk + nb * 0.25 - rp * v(0.0, 0.0, 0.3),
                cfg.r_feature(0.09),
                cfg.r_feature(0.09),
            ),
            0.03,
        ); // tongue
    }
    let dirv = rp * v((-35.0_f64).to_radians().cos(), (-35.0_f64).to_radians().sin(), 0.0);
    if let Some(p) = f.surface_point(bc, dirv, 5.0) {
        // pouch on the left hip
        let dn = v(0.0, 0.0, -1.0);
        let mp = basis(dirv, dn);
        let c0 = p + dirv * 0.22 + dn * 0.5;
        f.add(Cuboid(c0, v(0.55, 0.6, 0.38), 0.25, mp), 0.15);
        f.add(Cuboid(c0 - dn * 0.28 + dirv * 0.2, v(0.58, 0.36, cfg.pick(0.24, 0.3)), 0.12, mp), 0.1); // flap
        f.add(Sphere(c0 + dirv * 0.46 - dn * 0.05, cfg.r_feature(0.13)), 0.03); // toggle
    }
    // trophy necklace: a cord with teeth round the neck, hanging lower at the front
    let mut cord: Vec<(V3, V3, f64)> = Vec::new();
    let nc = lc.p(v(0.0, 0.05, 2.85));
    for a in common::arange(-90.0, 271.0, 15.0).map(|t| t.to_radians()) {
        let dirv = rc * v(a.cos(), a.sin(), 0.0);
        let sag = 0.85 * 0.0_f64.max(-a.sin());
        if let Some(p) = f.surface_point(nc - v(0.0, 0.0, sag), dirv, 4.0) {
            cord.push((p + dirv * 0.05, dirv, a));
        }
    }
    biped::tube(
        &mut f,
        &{
            let mut all: Vec<V3> = cord.iter().copied().map(|(q, _, _)| q).collect::<Vec<_>>();
            all.extend(vec![cord[0].0]);
            all
        },
        &[cfg.r_feature(0.17)],
        0.05,
        false,
    );
    for (q, dirv, a) in cord.iter().copied() {
        if (-165.0 < a.to_degrees() && a.to_degrees() < -15.0) && (a.to_degrees().round_ties_even() as i64).rem_euclid(30) == 15 {
            let l = 0.55 + 0.15 * (3.0 * a).sin();
            let tipv = (dirv * 0.35 + v(0.0, 0.0, -1.0)).unit();
            f.add(Cone(q + dirv * 0.08, q + dirv * 0.28 + tipv * l, cfg.r_feature(0.33), cfg.r_feature(0.2)), 0.04); // teeth
        }
    }
    // hide cape from the shoulders, wrapping round the shoulder blades and falling in drape folds
    let th = cfg.pick(0.9, 1.15);
    let pb = f.surface_point(lc.p(v(0.0, 0.3, 2.3)), v(0.0, 1.0, 0.0), 5.0);
    let ph = f.surface_point(v(pel[0], pel[1], zz(7.2)), v(0.0, 1.0, 0.0), 6.0);
    let (z_top, z_hem) = (zz(12.75), zz(3.6));
    let y_top = pb.map_or(pel[1] + 2.0, |p| p[1]) - 0.1;
    let s_h = (z_top - zz(7.2)) / (z_top - z_hem);
    let yh = ph.map_or(pel[1] + 2.2, |p| p[1]) + 0.95;
    let y_bot = (y_top + 0.9).max(y_top + (yh - y_top) / s_h);
    let cx0 = (sh[-1.0][0] + sh[1.0][0]) / 2.0;
    let cape = Cape {
        x0: cx0,
        half: (2.35, 3.45),
        y: (y_top, y_bot),
        z: (z_top, z_hem),
        t: th,
        lam: cfg.pick(1.95, 2.3),
        fold: cfg.pick(0.6, 0.45),
        phase: 0.6,
        rag_amp: cfg.pick(0.45, 0.3),
        wrap: 0.55,
        rag: Noise2::new(1.0, seed + 41),
        wob: Noise2::new(1.0, seed + 41 + 5),
    };
    let hide = Layer::over(&mut f, &[add(cape, 0.0)], |_, d| d);
    outfit::texture(&mut f, |old, p| hide.on(old, p), 0.035, 0.7, seed + 7, v(1.0, 1.5, 0.5), 0.25);
    if !cfg.fdm {
        // stitched seam between the two hides
        let sp = biped::rays_points(
            &f,
            &linspace(11.6, 4.6, 13).map(|z| (v(cx0 + 0.8, y_top - 1.0, zz(z)), v(0.0, 1.0, 0.0))).collect::<Vec<_>>(),
            0.0,
            7.0,
        );
        let sp = sp.iter().copied().filter(|&q| q.0[1] > y_top - 0.3).collect::<Vec<_>>();
        for ((q, _), (q2, _)) in sp[..sp.len() - 1].iter().copied().zip(sp[1..].iter().copied()) {
            f.sub(Cone(q, q2, 0.07, 0.07), 0.03);
        }
        for ((q, _), (q2, _)) in sp[..sp.len() - 1].iter().copied().zip(sp[1..].iter().copied()) {
            // slanted thong stitches across it, not paired pits
            let m = (q + q2) / 2.0;
            let x = v(0.28, 0.0, 0.0) + (q2 - q) * 0.25;
            f.sub(Cone(m - x, m + x, 0.05, 0.05), 0.015);
        }
    }
    // shaggy fur collar over the cape's top edge, round the back and sides of the neck
    for a in linspace(-205.0, 25.0, 17).map(|t| t.to_radians()) {
        let q = v(2.2 * a.cos(), 0.3 - 1.3 * a.sin(), 2.95);
        if q[1] < -0.55 {
            continue;
        }
        let lump = 0.58 + 0.12 * (5.0 * a).sin();
        f.add(Ellipsoid(lc.p(q), v(lump, lump, lump * 0.85), rc), 0.25);
    }
    let nf = Noise3::new(0.4, seed + 5);
    f.ripple(0.3, |p| {
        let ql = rc.inv(p - lc.c);
        let ring = ((ql[0] / 2.2).hypot((ql[1] - 0.3) / 1.3) - 1.0) / 0.38;
        let collar = (-(ring.powi(2) + ((ql[2] - 2.95) / 0.8).powi(2))).exp() * if ql[1] > -0.7 { 1.0 } else { 0.0 };
        let fur = nf.at(p.zip(v(0.7, 0.7, 1.6), |a, b| a * b)).abs();
        collar * (0.08 * fur - 0.03)
    });
    // cloth wraps spiralling round the shins
    for sx in [-1.0, 1.0] {
        let [_, kk, aa] = legs[sx];
        let tail = (sx > 0.0).then_some(v(sx * 0.2, -0.25, -0.4));
        skirmisher::wrap_spiral(cfg, &mut f, aa.lerp(kk, 0.0), aa.lerp(kk, 0.42), 2.6, 0.42, tail);
    }
    // helm
    f.apply_ops(&helm);
    f.apply_ops(&helm_cuts);
    // scimitar raised in the right hand
    f.apply_ops(&skirmisher::grip_hand_ops(cfg, r_hand, s_axis, r_out, rh, 1.0, 250.0));
    let edge = v(0.15, -1.0, -0.2).perp(s_axis);
    skirmisher::scimitar(cfg, &mut f, r_hand, s_axis, edge);
    // shield on the left forearm, the fist on its grip; the shield in its own field (wood grain)
    let (el, wr) = (arms[1.0][1], arms[1.0][2]);
    let fa = (wr - el).unit();
    let (fb, fd) = pose::fist(cfg, wr + fa * 0.45, v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0), 0.72);
    f.apply_ops(&{
        let mut all: Vec<Op> = fb;
        all.extend(fd);
        all
    });
    let nrm = v(0.45, -0.88, 0.1).unit();
    let sc = el.lerp(wr, 0.55) + nrm * 1.15;
    for tt in [0.3, 0.8] {
        // arm straps to the shield's back
        let a = el.lerp(wr, tt);
        f.add(Cone(a, a + nrm * 0.75, 0.4, 0.4), 0.1);
    }
    let (boards, mm, _) = goblin_boss::shield_ops(cfg, sc, nrm, v(0.15, 0.0, 1.0), 2.9);
    let mut gf = f.like(); // same grid as f
    gf.d.fill(1000.0);
    gf.apply_ops(&boards);
    let ng = Noise3::new(1.0, seed + 3);
    gf.ripple(0.25, |p| {
        if cfg.fdm {
            return 0.0;
        }
        let q = mm.inv(p - sc);
        let rad = q[0].hypot(q[1]);
        let face = if q[2] > 0.0 { 1.0 } else { 0.0 };
        let wgt = ((rad - 1.6) / 0.3).clamp(0.0, 1.0) * ((2.9 - 0.45 - rad) / 0.3).clamp(0.0, 1.0) * face;
        let grain = ng.at(v(q[0] * 5.0, q[1] * 0.45, q[2] * 2.0)) + 0.5 * ng.at(v(q[0] * 11.0 + 7.0, q[1] * 0.9, q[2] * 3.0));
        0.04 * wgt * grain
    });
    f.merge(&gf);
    f.map(|pt, dist| dist.max(hh - 0.6 - pt[2]));
    let m_body = f.to_solid()?;
    let head_top = skirmisher::head_top(head_c, head_r) - hh;
    let base = textured_base(dd, Style::Rocky, seed, cfg)?;
    figure(base.union(&m_body), &[("head_top", head_top)])
}

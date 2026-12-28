//! Farmer (#39), Medium, 25 mm base: a farmer at rest after the day's work, leaning on a pitchfork planted
//! in front of his right foot, both hands stacked on the haft, weight on his right leg and the left knee
//! bent, a stalk of straw in the corner of his mouth.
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
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::biped;
use crate::kits::common;
use crate::kits::garb;
use crate::kits::human;
use crate::kits::pose;
use crate::kits::pose::Joints;
use crate::kits::pose::Pose;
use crate::kits::pose::Sides;
use crate::kits::prims::Disc;
use crate::kits::townsfolk;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const CROWN: f64 = 30.6;
const B_FORK: (f64, f64) = (-5.9, -4.3);
const AX_FORK: V3 = v(0.03, 0.05, 1.0);
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    fork_top: f64,
    crown: f64,
}

fn fork_point(h: f64, z: f64) -> V3 {
    let ax = AX_FORK.unit();
    let b = v(B_FORK.0, B_FORK.1, h - 0.2);
    b + ax * (z - b[2]) / ax[2]
}

fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 1.03;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 0.6, 0.0),
        pelvis_rot: v(0.0, -4.0, -12.0),
        chest_rot: v(6.0, 3.0, -14.0),
        head_rot: v(4.0, -6.0, 6.0),
        ankle: Sides(v(-1.55, 0.9, za), v(2.1, -0.7, za + 0.15)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.6, -0.8, 0.0)),
        knee_pole: Sides(v(-0.15, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(fork_point(h, h + 18.2) + v(-0.45, 0.3, 0.0), fork_point(h, h + 20.6) + v(0.45, 0.35, 0.0)),
        elbow_pole: Sides(v(-1.0, 0.4, -0.8), v(0.6, 0.3, -1.0)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.6, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Stitched patch on the surface hit by the ray: a plate sunk deep enough that its corners stay on a
/// curved trouser leg (no overhanging flaps), raised by its thickness, with a row of stitch holes.
fn patch(cfg: &Cfg, f: &mut Field, origin: V3, direction: V3, w: f64, hgt: f64, seed: u64, up: V3) -> Result<()> {
    let p = f.surface_point(origin, direction, 8.0).ok_or("no surface here")?;
    let n = human::grad(f, p);
    let u = up.cross(n).unit();
    let vv = n.cross(u);
    let mut rng = Rng::new(seed);
    let rot_ = rng.uniform(-0.3, 0.3);
    let (u, vv) = (u * rot_.cos() + vv * rot_.sin(), u * -rot_.sin() + vv * rot_.cos());
    let th = cfg.fdm_min(0.22, 0.45);
    f.add(Cuboid(p - n * 1.1, v(w / 2.0, hgt / 2.0, 1.1 + th), 0.2, M3([u, vv, n])), 0.12);
    if cfg.fdm {
        return Ok(());
    }
    for a in common::arange(0.0, 360.0, 30.0).map(|t| t.to_radians()) {
        let q = p + u * (w / 2.0 - 0.28) * a.cos() * 1.08 + vv * (hgt / 2.0 - 0.28) * a.sin() * 1.08;
        let q = f.surface_point(q - n * 0.8, n, 2.0).ok_or("no surface here")?;
        f.sub(Sphere(q, 0.09), 0.02);
    }
    Ok(())
}

/// Sun-creased face: furrowed brow, crow's feet, a big nose, sideburns, a straw stalk in the mouth.
fn face_ops(cfg: &Cfg, j: &Joints, p: &dyn Fn(V3) -> V3) -> (Vec<Op>, Vec<Op>) {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    // weathered, fleshy nose tip
    // heavy brow
    let mut ops =
        vec![add(Sphere(p(v(0.0, -2.62, -0.78)), 0.32 * s), 0.15), add(e(v(0.0, -1.98, 0.52), v(1.15, 0.36, 0.26)), 0.25)];
    let mut det: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.push(add(e(v(sx * 1.85, -0.3, -0.45), v(0.32, 0.6, 0.9)), 0.25)); // sideburns
        ops.push(add(Sphere(p(v(sx * 1.0, -1.75, -0.95)), 0.45 * s), 0.4)); // cheeks
        for a in [-28.0_f64, 0.0, 28.0] {
            // crow's feet
            let d = v(sx * a.to_radians().cos(), 0.3, a.to_radians().sin());
            let p0 = v(sx * 1.0, -2.0, -0.05);
            det.push(sub(Cone(p(p0), p(p0 + d * 0.5), 0.05 * s, 0.05 * s), 0.03));
        }
        det.push(sub(Cone(p(v(sx * 0.55, -2.38, -0.85)), p(v(sx * 0.95, -2.2, -1.55)), 0.06 * s, 0.06 * s), 0.04)); // nasolabial folds
    }
    for z in [0.78, 0.98] {
        // furrows across the forehead
        let pts = linspace(-0.8, 0.8, 6).map(|x| p(v(x, -2.02 + 0.12 * x * x, z))).collect::<Vec<_>>();
        det.extend(
            pts[..pts.len() - 1]
                .iter()
                .copied()
                .zip(pts[1..].iter().copied())
                .map(|(a, b)| sub(Cone(a, b, 0.05 * s, 0.05 * s), 0.03)),
        );
    }
    // straw stalk held in the left corner of the mouth, angled down and out to the side
    let m0 = p(v(0.42, -2.2, -1.47));
    let m1 = p(v(1.45, -3.15, -2.05));
    det.push(add(Cone(m0, m1, cfg.r_haft(0.1 * s), cfg.r_haft(0.08 * s)), 0.02));
    if !cfg.fdm {
        // stubble: shallow stipple over the jaw and upper lip (below 1 mm, resin only)
        let mut rng = Rng::new(39);
        for _ in 0..55 {
            let x = rng.uniform(-1.3, 1.3);
            let z = rng.uniform(-2.15, -0.9);
            if x.abs() < 0.6 && z > -1.25 {
                continue; // leave the nose clear
            }
            if x.abs() < 0.55 && (-1.65 < z && z < -1.25) {
                continue; // and the lips
            }
            det.push(sub(Sphere(p(v(x, -2.2 + 0.32 * x * x + 0.1 * (z + 1.5).powi(2), z)), 0.05 * s), 0.0));
        }
    }
    (ops, det)
}

/// Wide straw brim round the hat axis (frame R, centre c): a sheet of thickness t from radius rc to an
/// uneven outer radius R0(theta) (frayed), drooping by drop(theta) at the rim (more at the front and
/// the figure's left), a slight upturn near the crown.
struct StrawBrim {
    c: V3,
    rr: M3,
    rc: f64,
    r0: f64,
    t: f64,
    drop: f64,
    k: Vec<f64>,
    ph: Vec<f64>,
    am: Vec<f64>,
    lo: V3,
    hi: V3,
}

impl StrawBrim {
    fn new(c: V3, r: M3, rc: f64, r0: f64, t: f64, drop: f64, seed: u64) -> StrawBrim {
        let c_ = c;
        let rr_ = r;
        let rc_ = rc;
        let r0_ = r0;
        let t_ = t;
        let drop_ = drop;
        let mut rng = Rng::new(seed);
        let k_ = (0..6).map(|_| rng.integers(3, 10) as f64).collect::<Vec<_>>();
        let ph_ = rng.uniforms(0.0, 2.0 * PI, 6);
        let am_ = rng.uniforms(0.008, 0.02, 6);
        let e = r0_ * 1.3 + t_ + drop_ + 0.6;
        StrawBrim {
            c: c_,
            rr: rr_,
            rc: rc_,
            r0: r0_,
            t: t_,
            drop: drop_,
            k: k_,
            ph: ph_,
            am: am_,
            lo: c_ - V3::splat(e),
            hi: c_ + V3::splat(e),
        }
    }
    fn edge(&self, th: f64) -> f64 {
        let w = self
            .am
            .iter()
            .copied()
            .zip(self.k.iter().copied())
            .zip(self.ph.iter().copied())
            .map(|((a, b), c)| (a, b, c))
            .map(|(a, k, p)| a * (k * th + p).sin())
            .sum::<f64>();
        self.r0 * (1.0 + w)
    }
    fn droop(&self, th: f64) -> f64 {
        self.drop * (0.6 + 0.4 * (th - 2.6).cos() + 0.12 * (2.0 * th).sin())
    }
    fn zsurf(&self, r: f64, th: f64) -> f64 {
        let u = ((r - self.rc) / (self.r0 - self.rc)).clamp(0.0, 1.3);
        0.18 * self.t * (PI * (u * 2.5).clamp(0.0, 1.0)).sin() - self.droop(th) * u.powi(2)
    }
}

impl Prim for StrawBrim {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let (dx, dy, dz) = (p[0] - self.c[0], p[1] - self.c[1], p[2] - self.c[2]);
        let rr = self.rr;
        let lx = rr.0[0][0] * dx + rr.0[0][1] * dy + rr.0[0][2] * dz;
        let ly = rr.0[1][0] * dx + rr.0[1][1] * dy + rr.0[1][2] * dz;
        let lz = rr.0[2][0] * dx + rr.0[2][1] * dy + rr.0[2][2] * dz;
        let r = (lx * lx + ly * ly).sqrt();
        let th = lx.atan2(-ly);
        let z0 = self.zsurf(r, th);
        let g = 2.0 * self.droop(th) * r / (self.r0 - self.rc).powi(2);
        let d_sheet = (lz - z0).abs() / (1.0 + g * g).sqrt() - 0.5 * self.t;
        let d_r = (r - self.edge(th)).max(self.rc - 0.3 - r);
        let rr2 = 0.35 * self.t;
        let (q0, q1) = (d_sheet + rr2, d_r + rr2);
        (q0.max(0.0).powi(2) + q1.max(0.0).powi(2)).sqrt() + q0.max(q1).min(0.0) - rr2
    }
}

/// Straw hat: crown, drooping frayed brim, braid rows, cord band, loose straws.
fn hat(cfg: &Cfg, f: &mut Field, jj: &Joints, p: &dyn Fn(V3) -> V3, seed: u64) -> Result<()> {
    let (s, r) = (jj.hs, jj.rh);
    let mut rng = Rng::new(seed);
    let up = r * v(0.0, 0.0, 1.0);
    let c = p(v(0.0, 0.25, 0.95));
    let tb = cfg.pick(0.74, 1.3);
    let rc = 2.15 * s;
    let brim = StrawBrim::new(c, r, rc, 3.85 * s, tb, 0.75 * s, seed);
    f.add(&brim, 0.15);
    // crown: a rounded, slightly pinched dome
    f.add(Ellipsoid(c + up * 1.05 * s, v(2.2, 2.35, 1.55) * s, r), 0.35);
    f.add(Ellipsoid(c + up * 0.35 * s, v(2.25, 2.4, 0.9) * s, r), 0.3);
    f.sub(Ellipsoid(c + up * 2.7 * s - r * v(0.0, 0.6, 0.0) * s, v(1.4, 0.5, 0.7) * s, r), 0.35); // front pinch
    let (u, vv) = (r.0[0], r.0[1]);
    // braid rows: concentric grooves round the crown and across the brim, sampled on the actual surface
    if !cfg.fdm {
        for zz in common::arange(0.85, 2.4, 0.38) {
            let mut pts: Vec<V3> = Vec::new();
            for a in linspace(0.0, 2.0 * PI, 40) {
                let d = u * a.sin() - vv * a.cos();
                let q = f.surface_point(c + up * zz * s, d, 4.0 * s).ok_or("no surface here")?;
                pts.push(q);
            }
            for (aa, b) in pts.iter().copied().zip(pts.iter().copied().cycle().skip(1)) {
                if (b - aa).len() < 1.2 {
                    f.sub(Cone(aa, b, 0.065, 0.065), 0.03);
                }
            }
        }
        for rr in common::arange(rc + 0.45, 4.0 * s, 0.42) {
            let mut pts: Vec<Option<V3>> = Vec::new();
            for a in (0..64).map(|i| (2.0 * PI) * i as f64 / 64.0) {
                if rr > brim.edge(a) - 0.35 {
                    pts.push(None);
                    continue;
                }
                let d = u * a.sin() - vv * a.cos();
                let q = f.surface_point(c + d * rr + up * brim.zsurf(rr, a), up, 1.0).ok_or("no surface here")?;
                pts.push(Some(q + up * 0.02));
            }
            for (aa, b) in pts.iter().copied().zip(
                pts.iter().copied().cycle().skip(1),
            ) {
                if let (Some(aa), Some(b)) = (aa, b) {
                    f.sub(Cone(aa, b, 0.06, 0.06), 0.03);
                }
            }
        }
    }
    // twisted cord band round the base of the crown
    for j in 0..2 {
        let mut pts: Vec<V3> = Vec::new();
        for a in linspace(0.0, 2.0 * PI, 49) {
            let d = u * a.sin() - vv * a.cos();
            let ph = 9.0 * a + j as f64 * PI;
            pts.push(c + up * (0.45 + 0.12 * ph.sin()) * s + d * (2.27 * s + 0.08 * ph.cos()));
        }
        biped::tube(f, &pts, &[cfg.r_feature(0.2)], 0.04, false);
    }
    // fraying: notches cut into the rim, loose straws sticking out
    for a in rng.uniforms(0.0, 2.0 * PI, if cfg.fdm { 0 } else { 7 }).into_iter() {
        let d = u * a.sin() - vv * a.cos();
        let e = brim.edge(a);
        let q = c + d * e + up * brim.zsurf(e, a);
        f.sub(Cone(q - d * 0.3, q + d * 0.6, 0.22, 0.32), 0.05);
    }
    for a in rng.uniforms(0.0, 2.0 * PI, if cfg.fdm { 0 } else { 6 }).into_iter() {
        let d = u * a.sin() - vv * a.cos();
        let tg = u * a.cos() + vv * a.sin();
        let e = brim.edge(a) - 0.35;
        let q = c + d * e + up * brim.zsurf(e, a);
        let l = rng.uniform(0.15, 0.45);
        // follow the brim's slope out of the edge
        let slope = -2.0 * brim.droop(a) * e / (brim.r0 - brim.rc).powi(2);
        let tip = q + (d + up * (slope * 0.3).max(-0.35) + tg * rng.uniform(-0.6, 0.6)).unit() * (0.35 + l);
        f.add(Cone(q, tip, cfg.r_feature(0.16), cfg.r_feature(0.13)), 0.04);
    }
    Ok(())
}

/// Wooden pitchfork standing on its butt at B: haft along ax, a crosspiece and three tines in the
/// plane of ax and `side`, twine binding. Returns the crosspiece centre.
fn pitchfork(cfg: &Cfg, f: &mut Field, b: V3, ax: V3, side: V3, length: f64, rs: f64, seed: u64) -> V3 {
    let ax = ax.unit();
    let sd = (side - ax * side.dot(ax)).unit();
    let nn = ax.cross(sd);
    let mut rng = Rng::new(seed);
    let tt = b + ax * length;
    biped::tube(f, &linspace(0.0, length, 9).map(|t| b + ax * t).collect::<Vec<_>>(), &[rs], 0.0, false);
    f.add(Sphere(b + ax * 0.2, rs * 1.02), 0.1);
    if !cfg.fdm {
        // grain: shallow grooves along the haft
        for (_i, a) in (0..5).map(|i| (2.0 * PI) * i as f64 / 5.0).enumerate() {
            let d = sd * a.cos() + nn * a.sin();
            let z0 = rng.uniform(0.8, 4.0);
            let z1 = (length - 1.0).min(z0 + rng.uniform(6.0, 14.0));
            f.sub(Cone(b + ax * z0 + d * rs, b + ax * z1 + d * rs, 0.05, 0.05), 0.03);
        }
    }
    // crosspiece: a squared block across the haft top, slightly curved up at the ends
    let cp = tt + ax * 0.35;
    let m = M3([sd, nn, ax]);
    f.add(Cuboid(cp, v(1.75, cfg.pick(0.42, 0.55), 0.48), 0.25, m), 0.18);
    f.add(Cone(tt - ax * 1.6, cp, rs * 1.05, rs * 1.35), 0.15); // swelling of the haft into the head
    // tines: from the crosspiece, slightly spreading and curving forward
    let (rt0, rt1) = (cfg.pick(0.4, 0.55), cfg.pick(0.34, 0.5));
    for x in [-1.35, 0.0, 1.35] {
        let b0 = cp + sd * x + ax * 0.2;
        let mut pts: Vec<V3> = Vec::new();
        for t in linspace(0.0, 1.0, 6) {
            pts.push(b0 + ax * 5.2 * t + sd * x * 0.12 * t + nn * -0.55 * t * t);
        }
        biped::tube(f, &pts, &linspace(0.0, 1.0, 6).map(|t| rt0 + (rt1 - rt0) * t).collect::<Vec<_>>(), 0.06, false);
        f.add(Sphere(pts[pts.len() - 1], rt1), 0.04);
    }
    // twine binding: wrapped turns round the haft below the head, crossed diagonals over the joint
    for i in 0..4 {
        f.add(Ring(tt - ax * (0.4 + 0.3 * i as f64), ax.unit(), rs * 1.12, cfg.r_feature(0.17)), 0.06);
    }
    for sg in [-1.0, 1.0] {
        for sn in [-1.0, 1.0] {
            let a0 = cp + sd * sg * 1.0 + nn * sn * 0.48;
            let b0 = tt - ax * 1.1 + nn * sn * rs * 1.05 - sd * sg * rs * 0.5;
            f.add(Cone(a0, b0, cfg.r_feature(0.13).max(0.34), cfg.r_feature(0.13).max(0.34)), 0.06);
        }
    }
    cp
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 39;
    let mut st = State::default();
    let dd = DIAM;
    let (_r_b, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.11);
    let (p, g) = pose(hh);
    let jj = p.solve();
    let s = jj.s;
    let (hs, rc, rp) = (jj.hs, jj.rc, jj.rp);
    let pel = jj.pelvis;
    let mut rng = Rng::new(seed);
    let pc = |q: V3| jj.chest + rc * (q * s);
    let pp = |q: V3| pel + rp * (q * s);
    let (mut ops, mut det) = (vec![], vec![]);
    ops.extend(pose::torso(&jj, 0.35, 1.03));
    ops.push(add(Ellipsoid(pc(v(0.0, 0.15, -0.9)), v(3.35, 2.4, 2.6) * s, rc), 1.0)); // loose shirt
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jj, sx, 1.0, true));
        ops.extend(pose::leg(&jj, sx, 1.25));
        let (b, d) = pose::boot_ops(&jj, sx, false, 0.28, g);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jj, false, true, 1.05, 0.7, true);
    let pp2 = |q: V3| jj.on_head(q);
    let (fo, fd) = face_ops(cfg, &jj, &pp2);
    let hair = townsfolk::hair_clumps(
        cfg,
        &pp2,
        hs,
        &mut rng,
        55,
        v(0.2, 0.6, 2.3),
        false,
        (1.4, 2.2),
        0.36,
        0.12,
        (v(0.0, 0.2, 0.1), v(1.95, 2.25, 2.25)),
    );
    // hands stacked on the haft
    let ax_f = AX_FORK.unit();
    let bb = fork_point(hh, hh - 0.2);
    let rs = cfg.r_haft(0.52);
    let (lh, rh) = (jj.hand[1.0], jj.hand[-1.0]);
    let hp_l = fork_point(hh, lh[2]);
    let hp_r = fork_point(hh, rh[2]);
    let (fb_l, fd_l) = pose::fist(cfg, hp_l, ax_f, v(0.55, -0.85, 0.0), s);
    let (fb_r, fd_r) = pose::fist(cfg, hp_r, ax_f, v(-0.55, -0.85, 0.0), s);
    let t_est = fork_point(hh, hh + 24.5);
    let (los, his) = townsfolk::bounds(&[&ops, &det, &hb, &hd, &fo, &fd, &hair, &fb_l, &fb_r], &[]);
    let (mut lo, mut hi) = ((los) - V3::splat(1.2), (his) + V3::splat(1.2));
    lo[0] = lo[0].min(-r_top);
    lo[1] = lo[1].min(-r_top);
    hi[0] = hi[0].max(r_top);
    hi[1] = hi[1].max(r_top);
    lo[2] = lo[2].max(hh - 1.0);
    hi[2] = hi[2].max(t_est[2] + 7.5).max(jj.crown[2] + 4.0);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.5);
    f.apply_each(&det);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let up_p = rp * v(0.0, 0.0, 1.0);
    // trousers: waistband, folds at the knees and ankles, crumpled over the boots
    let wz = pp(v(0.0, 0.0, 1.75));
    let wb = pose::surface_ring(&f, wz, up_p, rp * v(0.0, -1.0, 0.0), 44, 0.05, 12.0, None);
    for (aa, bb2) in wb.iter().copied().zip(wb.iter().copied().cycle().skip(1)) {
        if (bb2 - aa).len() < 2.0 {
            f.add(Cone(aa, bb2, cfg.r_feature(0.36), cfg.r_feature(0.36)), 0.15);
        }
    }
    if !cfg.fdm {
        // shirt tucked in: puckered folds just above the waistband
        for a in common::arange(-170.0, 180.0, 24.0).map(|t| t.to_radians()) {
            let d = rp * v(a.sin(), -a.cos(), 0.0);
            let q0 = f.surface_point(pp(v(0.0, 0.0, 2.15)), d, 7.0).ok_or("no surface here")?;
            let q1 = f.surface_point(pp(v(0.0, 0.0, 3.4)), d, 7.0).ok_or("no surface here")?;
            f.sub(Cone(q0 + d * 0.05, q1 + d * 0.02, 0.09, 0.05), 0.05);
        }
    }
    for sx in [-1.0, 1.0] {
        let (kn, an, hp) = (jj.knee[sx], jj.ankle[sx], jj.hip[sx]);
        pose::sleeve_folds(&mut f, kn, an, 1.15 * s, 3, s, hp - kn);
        pose::sleeve_folds(&mut f, kn, hp, 1.3 * s, 2, s, an - kn);
        f.add(Ring(an.lerp(kn, 0.32), (kn - an).unit(), 1.08 * s, cfg.r_feature(0.4)), 0.3); // bunched over the boot top
    }
    garb::cloth_noise(&mut f, seed, 0.035, 1.3, &[(jj.head, 3.2 * hs), (hp_l, 1.3), (hp_r, 1.3)]);
    // patches: left knee, right thigh
    patch(cfg, &mut f, jj.knee[1.0].lerp(jj.hip[1.0], 0.05), v(0.2, -1.0, 0.15).unit(), 1.7, 1.6, seed + 1, v(0.0, 0.0, 1.0))?;
    patch(cfg, &mut f, jj.hip[-1.0].lerp(jj.knee[-1.0], 0.45), v(-0.6, -0.8, 0.0).unit(), 1.5, 1.8, seed + 2, v(0.0, 0.0, 1.0))?;
    // rag in the back pocket
    let mut q = f.surface_point(pp(v(1.3, 0.0, 0.6)), rp * v(0.2, 1.0, 0.0).unit(), 6.0).ok_or("no surface here")?;
    let mut nq = human::grad(&f, q);
    let uu = up_p.cross(nq).unit();
    let mq = M3([uu, nq.cross(uu), nq]);
    f.add(Cuboid(q + nq * 0.02, v(0.85, 0.85, cfg.fdm_min(0.15, 0.5)), 0.1, mq), 0.04); // pocket
    f.add(Ellipsoid(q + nq * 0.35 + up_p * 0.9, v(0.55, 0.45, 0.6), mq), 0.12);
    for (j, dx) in [-0.35, 0.05, 0.4].into_iter().enumerate() {
        let a0 = q + nq * 0.3 + up_p * 0.6 + uu * dx;
        f.add(
            Cone(a0, a0 - up_p * (1.6 + 0.3 * j as f64) + nq * 0.35 + uu * dx * 0.3, cfg.r_feature(0.32), cfg.r_feature(0.28)),
            0.1,
        );
    }
    // shirt: rolled sleeves above the elbow, open neck with lacing
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jj.sh[sx], jj.elbow[sx], jj.wrist[sx]);
        let ax_u = (el - sh).unit();
        f.add(Cone(sh + up_c * 0.2, el - ax_u * 0.8, 1.3 * s, 1.12 * s), 0.45); // loose upper sleeve
        let roll = el - ax_u * 0.85;
        f.add(Ring(roll, ax_u.unit(), 1.08 * s, cfg.r_feature(0.42 * s)), 0.18);
        f.add(Ring(roll - ax_u * 0.55, ax_u.unit(), 1.12 * s, cfg.r_feature(0.36 * s)), 0.15);
        if !cfg.fdm {
            f.sub(Ring(roll - ax_u * 0.28, ax_u.unit(), 1.25 * s + 0.1, 0.07), 0.03);
        }
        pose::sleeve_folds(&mut f, sh, el, 1.25 * s, 2, s, up_c);
        // bare forearm: a tendon ridge and the wrist bone
        let axf = (wr - el).unit();
        f.add(Ellipsoid(el.lerp(wr, 0.35), v(0.82, 0.82, 1.6) * s, basis(axf, v(0.0, 0.0, 1.0))), 0.35);
        f.add(Sphere(wr + axf.cross(v(0.0, 0.0, 1.0)) * 0.0 + axf.cross(up_c).unit() * sx * 0.45 * s, 0.22 * s), 0.12);
    }
    let collar = pose::surface_ring(&f, jj.neck - up_c * 0.55 * s, up_c, fwd_c, 30, 0.0, 4.0, None);
    for (aa, bb2) in collar.iter().copied().zip(collar.iter().copied().cycle().skip(1))
    {
        if (bb2 - aa).len() < 1.4 {
            f.add(Cone(aa, bb2, cfg.r_feature(0.26), cfg.r_feature(0.26)), 0.12);
        }
    }
    if !collar.is_empty() {
        let front = collar.iter().copied().max_by(|&a, &b| a.dot(fwd_c).total_cmp(&b.dot(fwd_c))).expect("a point");
        f.sub(Cone(front + fwd_c * 0.15, front + fwd_c * 0.15 - up_c * 2.4, 0.3, 0.12), 0.12); // the neck slit
        for z in [0.55, 1.15, 1.75] {
            for sx in [-1.0, 1.0] {
                let q0 = front - up_c * z + rc * v(sx * 0.4, 0.0, 0.0);
                let q1 = front - up_c * (z + 0.5) + rc * v(-sx * 0.4, 0.0, 0.0);
                f.add(Cone(q0 + fwd_c * 0.05, q1 + fwd_c * 0.05, cfg.r_feature(0.1), cfg.r_feature(0.1)), 0.03);
            }
        }
        f.add(
            Cone(
                front - up_c * 2.2 + fwd_c * 0.1,
                front - up_c * 3.4 + fwd_c * 0.35 + rc * v(0.3, 0.0, 0.0),
                cfg.r_feature(0.12),
                cfg.r_feature(0.12),
            ),
            0.03,
        );
    }
    // suspenders: button tabs at the front waistband, over the shoulders, an X on the back
    let (tw, tt) = (cfg.fdm_min(0.62 * s, 1.1), cfg.fdm_min(0.26, 0.6));
    for sx in [-1.0, 1.0] {
        let mut pts: Vec<V3> = Vec::new();
        for t in linspace(0.0, 1.0, 16) {
            // front: from the waistband up to the top of the shoulder
            let x = sx * (1.45 + 0.4 * t);
            let z = 1.95 + t * 8.3;
            let o = if z < 3.0 { pel + rp * (v(x, 0.2, z) * s) } else { jj.chest + rc * (v(x, 0.2, z - 5.7) * s) };
            q = f.surface_point(o, (fwd_c * 1.0 + up_c * 0.25 * t.powi(3)).unit(), 6.0).ok_or("no surface here")?;
            pts.push(q);
        }
        let top = jj.chest + rc * (v(sx * 1.95, 0.2, 2.95) * s);
        q = f.surface_point(top - up_c * 1.0, up_c, 4.0).ok_or("no surface here")?;
        pts.push(q);
        for t in linspace(0.0, 1.0, 16) {
            // back: crossing to the other side
            let x = sx * (1.95 - 3.4 * t);
            let z = 2.7 - t * 6.6;
            let o = if z > -2.6 { jj.chest + rc * (v(x, 0.2, z) * s) } else { pel + rp * (v(x, 0.0, z + 5.7) * s) };
            q = f.surface_point(o, (-fwd_c + up_c * 0.25 * (1.0 - t).powi(3)).unit(), 6.0).ok_or("no surface here")?;
            pts.push(q);
        }
        for (aa, bb2) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            let l = (bb2 - aa).len();
            if l < 1e-06 || l > 2.5 {
                continue;
            }
            let m = (aa + bb2) / 2.0;
            let nrm = human::grad(&f, m);
            f.add(
                Cuboid(m + nrm * tt * 0.35, v(tw / 2.0, tt / 2.0, l / 2.0 + 0.08), 0.1_f64.min(0.45 * tt), basis(bb2 - aa, nrm)),
                0.06,
            );
        }
        if !pts.is_empty() {
            // button tab and button at the front end
            let q0 = pts[0];
            nq = human::grad(&f, q0);
            f.add(Disc(q0 + nq * (tt * 0.6 + 0.1), nq.unit(), cfg.r_feature(0.38), (cfg.pick(0.45, 1.05)) / 2.0, 0.1), 0.06);
            if !cfg.fdm {
                for dx in [-0.1, 0.1] {
                    f.sub(Sphere(q0 + nq * (tt * 0.6 + 0.35) + rc * v(dx, 0.0, 0.0), 0.07), 0.02);
                }
            }
        }
    }
    // head, face, hair, hat
    townsfolk::apply_padded(&mut f, &hb, 0.5);
    townsfolk::apply_padded(&mut f, &hd, 0.5);
    f.apply_each(&fo);
    f.apply_each(&hair);
    f.apply_each(&fd);
    hat(cfg, &mut f, &jj, &pp2, seed + 3)?;
    farmer_extras(cfg, &mut f, &jj, &pp2, seed)?;
    // pitchfork and hands
    let side = ax_f.cross(v(0.35, -1.0, 0.0)).unit();
    st.fork_top = pitchfork(cfg, &mut f, bb, ax_f, side, (t_est - bb).dot(ax_f), rs, seed)[2] - hh;
    base_props(cfg, &mut f, hh, seed);
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    // base dressing: wisps of straw
    for (x, y, a) in [(4.5, -7.6, 0.3), (-7.5, 3.5, 2.2), (-6.8, 4.6, 0.9), (2.0, 8.6, -0.6)] {
        for j in 0..3 {
            let d = v((a + 0.5 * j as f64).cos(), (a + 0.5 * j as f64).sin(), 0.05);
            let c0 = v(x, y, hh + 0.0);
            f.add(Cone(c0, c0 + d * (1.6 + 0.3 * j as f64), cfg.r_feature(0.16), cfg.r_feature(0.14)), 0.05);
        }
    }
    f.map(|w, dist| dist.max(hh - 0.6 - w[2]));
    let m_body = f.to_solid()?;
    st.crown = jj.crown[2] - hh;
    let base = textured_base(dd, Style::Earth, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", st.crown), ("fork_top", st.fork_top)])
}

/// Neckerchief, twig in the hat band, shirt placket, trouser pockets and seams, boot laces.
fn farmer_extras(cfg: &Cfg, f: &mut Field, j: &Joints, p: &dyn Fn(V3) -> V3, _seed: u64) -> Result<()> {
    let (s, hs, rc, rp) = (j.s, j.hs, j.rc, j.rp);
    let up = v(0.0, 0.0, 1.0);
    let up_c = rc * up;
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let pel = j.pelvis;
    // neckerchief: a rolled cloth round the neck, a knot at the throat and two short tails
    let nc = j.neck - up_c * 0.15 * s;
    let ring = pose::surface_ring(f, nc, up_c, fwd_c, 28, 0.0, 4.0, None);
    for (aa, bb) in ring.iter().copied().zip(ring.iter().copied().cycle().skip(1)) {
        if (bb - aa).len() < 1.3 {
            f.add(Cone(aa, bb, cfg.pick(0.36, 0.55), cfg.pick(0.36, 0.55)), 0.15);
        }
    }
    if !ring.is_empty() {
        let front = ring.iter().copied().max_by(|&a, &b| a.dot(fwd_c).total_cmp(&b.dot(fwd_c))).expect("a point");
        let kn = front + fwd_c * 0.3 + rc * v(0.35, 0.0, 0.0);
        f.add(Ellipsoid(kn, v(0.5, 0.42, 0.45), rc), 0.1);
        for (sg, l) in [(-1.0, 1.7), (1.0, 1.35)] {
            let d = (-up_c * 1.0 + rc * v(sg * 0.45, 0.0, 0.0) + fwd_c * 0.15).unit();
            let e = kn + d * l;
            let m = basis(d, fwd_c);
            f.add(
                Cuboid(
                    kn.lerp(e, 0.5) + fwd_c * 0.05,
                    v(cfg.pick(0.42, 0.55), cfg.fdm_min(0.2, 0.55) / 2.0 * 2.0, l / 2.0),
                    0.12,
                    m,
                ),
                0.08,
            );
            f.add(Sphere(e, cfg.pick(0.3, 0.5)), 0.08); // frayed, gathered tip
        }
    }
    // a forked twig pinned through the hat band on his left
    let r = j.rh;
    let c = p(v(0.0, 0.25, 0.95));
    let hu = r * up;
    let d0 = (r * v(1.0, 0.35, 0.0)).unit();
    let q0 = c + hu * 0.45 * hs + d0 * 2.35 * hs;
    let tip = q0 + (hu * 0.7 + d0 * 0.3 + r * v(0.0, 1.0, 0.0)).unit() * 1.7; // leaning back along the crown
    let rt = cfg.pick(0.3, 0.5);
    f.add(Cone(q0 - hu * 0.2, tip, rt * 1.1, rt), 0.04);
    let fk = q0.lerp(tip, 0.55);
    f.add(Cone(fk, fk + (hu + r * v(0.0, 0.9, 0.0)).unit() * 1.0, rt, rt * 0.9), 0.04);
    for (t, sg) in [(0.85, 1.0), (0.7, -1.0)] {
        // two small leaves near the tip
        let a = q0.lerp(tip, t);
        f.add(
            Ellipsoid(
                a + r * v(sg * 0.3, 0.0, 0.1),
                v(0.45, cfg.pick(0.3, 0.5), 0.3),
                M3([0, 1, 2].map(|i| basis(r * v(sg * 1.0, 0.0, 0.4), hu).0[[2, 0, 1][i]])),
            ),
            0.04,
        );
    }
    if cfg.fdm {
        return Ok(());
    }
    // shirt placket: three small buttons below the laced neck slit
    for (_i, z) in [-0.55, -1.35, -2.15].into_iter().enumerate() {
        let q = f.surface_point(j.chest + rc * (v(0.05, 0.0, z) * s), fwd_c, 6.0).ok_or("no surface here")?;
        let nq = human::grad(f, q);
        f.add(Disc(q + nq * 0.05, nq.unit(), 0.24, 0.24 / 2.0, 0.08), 0.04);
        f.sub(Sphere(q + nq * 0.2, 0.07), 0.02);
    }
    // trousers: slanted front pocket openings, a seam down the outside of each leg
    let _up_p = rp * up;
    for sx in [-1.0, 1.0] {
        let a = f
            .surface_point(pel + rp * (v(sx * 1.3, 0.0, 1.4) * s), rp * v(sx * 0.3, -1.0, 0.0).unit(), 6.0)
            .ok_or("no surface here")?;
        let b = f
            .surface_point(pel + rp * (v(sx * 2.15, 0.0, 0.1) * s), rp * v(sx * 0.9, -0.6, 0.0).unit(), 6.0)
            .ok_or("no surface here")?;
        f.sub(Cone(a, b, 0.07, 0.07), 0.03);
        let (hp, kn, an) = (j.hip[sx], j.knee[sx], j.ankle[sx]);
        let mut pts: Vec<V3> = Vec::new();
        for t in linspace(0.05, 1.75, 16) {
            let o = if t <= 1.0 { hp.lerp(kn, t) } else { kn.lerp(an, (t - 1.0) * 0.85) };
            let seg = if t <= 1.0 { (kn - hp).unit() } else { (an - kn).unit() };
            let out = seg.cross((rp * v(sx * 1.0, 0.0, 0.0)).cross(seg)).unit();
            let q = f.surface_point(o, out, 4.0).ok_or("no surface here")?;
            pts.push(q);
        }
        for (aa, bb) in pts.iter().copied().zip(pts[1..].iter().copied()) {
            if (bb - aa).len() < 1.5 {
                f.sub(Cone(aa, bb, 0.06, 0.06), 0.03);
            }
        }
    }
    // boot laces: crossed rows up the instep and a tied bow at the top
    for sx in [-1.0, 1.0] {
        let an = j.ankle[sx];
        let fw = j.toe[sx].unit();
        let fw = (fw - up * fw.dot(up)).unit();
        let lat = up.cross(fw);
        let mut pts: Vec<[Option<V3>; 2]> = Vec::new();
        for z in linspace(-0.9, 0.55, 5) {
            pts.push([-1.0, 1.0].map(|sg| f.surface_point(an + up * z + lat * sg * 0.32 - fw * 0.3, fw, 3.5)));
        }
        for w in pts.windows(2) {
            for sg in [0, 1] {
                if let (Some(a), Some(b)) = (w[0][sg], w[1][1 - sg]) {
                    f.add(Cone(a - fw * 0.05, b - fw * 0.05, 0.17, 0.17), 0.03);
                }
            }
        }
        if let [Some(a), Some(b)] = pts[pts.len() - 1] {
            let kq = a.lerp(b, 0.5) + fw * 0.12;
            f.add(Sphere(kq, 0.3), 0.04);
            for sg in [-1.0, 1.0] {
                // bow loops lying flat on the boot
                f.add(Ellipsoid(kq + lat * sg * 0.42 - fw * 0.05, v(0.4, 0.32, 0.32), M3([lat, up, fw])), 0.05);
            }
        }
    }
    Ok(())
}

/// Upright truncated cone from c (radius r0) up to c + h (radius r1), flat ends, edges rounded by rr.
struct Frustum {
    c: V3,
    h: f64,
    r0: f64,
    r1: f64,
    rr: f64,
    lo: V3,
    hi: V3,
}

impl Frustum {
    fn new(c: V3, h: f64, r0: f64, r1: f64, rr: f64) -> Frustum {
        let c_ = c;
        let h_ = h;
        let r0_ = r0;
        let r1_ = r1;
        let rr_ = rr;
        let e = r0.max(r1) + 0.5;
        Frustum { c: c_, h: h_, r0: r0_, r1: r1_, rr: rr_, lo: c_ - v(e, e, 0.5), hi: c_ + v(e, e, h + 0.5) }
    }
}

impl Prim for Frustum {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let dz = p[2] - self.c[2];
        let r = ((p[0] - self.c[0]).powi(2) + (p[1] - self.c[1]).powi(2)).sqrt();
        let sl = (self.r1 - self.r0) / self.h;
        let q0 = (r - (self.r0 + sl * dz.clamp(0.0, self.h))) / (1.0 + sl * sl).sqrt() + self.rr;
        let q1 = (dz - self.h / 2.0).abs() - self.h / 2.0 + self.rr;
        (q0.max(0.0).powi(2) + q1.max(0.0).powi(2)).sqrt() + q0.max(q1).min(0.0) - self.rr
    }
}

/// A wooden bucket (staves, two hoops, a rope handle) and two turnips with leaf tufts.
fn base_props(cfg: &Cfg, f: &mut Field, h: f64, _seed: u64) {
    let up = v(0.0, 0.0, 1.0);
    let c = v(5.6, 5.2, h - 0.1);
    f.add(Frustum::new(c, 3.1, 1.6, 1.95, 0.15), 0.15); // tapered bucket body
    let wt = cfg.pick(0.75, 1.05);
    f.sub(Frustum::new(c + up * 0.7, 3.0, 1.6 - wt + 0.03, 1.95 - wt + 0.11, 0.1), 0.06); // hollow, flat floor
    f.add(Ring(c + up * 3.1, up.unit(), 1.8, cfg.pick(0.34, 0.5)), 0.05); // rim
    for z in [0.6, 2.4] {
        // iron hoops
        let r = 1.6 + 0.35 * z / 3.1;
        f.add(Ring(c + up * z, up.unit(), r + 0.05, cfg.pick(0.17, 0.45)), 0.04);
    }
    if !cfg.fdm {
        for a in common::arange(0.0, 360.0, 30.0).map(|t| t.to_radians()) {
            // stave joints
            let d = v(a.cos(), a.sin(), 0.0);
            f.sub(Cone(c + up * 0.15 + d * 1.62, c + up * 3.0 + d * 1.96, 0.05, 0.05), 0.02);
        }
    }
    // rope handle, lying over to one side
    let (e0, e1) = (c + up * 2.9 + v(1.85, 0.3, 0.0), c + up * 2.9 + v(-1.85, -0.3, 0.0));
    let arc = linspace(0.0, 1.0, 11).map(|t| e0.lerp(e1, t) + v(0.3, -2.0, 0.6) * (PI * t).sin()).collect::<Vec<_>>();
    biped::tube(f, &arc, &[cfg.pick(0.34, 0.55)], 0.04, false);
    for e in [e0, e1] {
        f.add(Sphere(e, cfg.pick(0.42, 0.6)), 0.04);
    }
    // two turnips: a squat root with a tapering tail and a tuft of leaves
    for ((x, y), a) in [((-6.6, -4.4), 0.4_f64), ((-4.7, -6.5), 2.3)] {
        let q = v(x, y, h + 0.75);
        let d = v(a.cos(), a.sin(), 0.0);
        f.add(Ellipsoid(q, v(1.1, 1.1, 0.95), basis(d, up)), 0.15);
        f.add(Cone(q - d * 0.7, q - d * 1.8 - up * 0.45, 0.38, cfg.pick(0.3, 0.5)), 0.15); // tail
        for (_j, b) in [-0.55, 0.0, 0.55].into_iter().enumerate() {
            let ld = (d * 1.0 + up.cross(d) * b + up * 0.5).unit();
            let r0 = q + d * 0.75;
            f.add(Cone(r0, r0 + ld * 1.9, cfg.pick(0.3, 0.5), cfg.pick(0.4, 0.55)), 0.08); // leaf
        }
    }
}

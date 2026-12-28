//! Halfling Rogue (#24), Small, 25 mm base: a halfling thief creeping forward in a deep crouch, hips pitched
//! forward, back hunched, head lifted to watch the way ahead, left foot placed in front of the right, a
//! dagger held reversed (blade back along the forearm) in each hand.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, V3, basis, linspace, modulo, v};
use crate::kits::common::arange;
use crate::kits::monster::arms::Plate;
use crate::kits::monster::human::dagger_ops;
use crate::kits::outfit::Tufts;
use crate::kits::place::Union;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::prims::{Blade, Diff, Disc, Inter, Plane, Skirt};
use crate::kits::{bandit, garb, human, outfit, pose};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::Prim;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere, add, bounds, ops_bounds, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

const CROWN: f64 = 20.0;
const PELVIS_XY: [f64; 2] = [0.0, 0.5];
const DAG_X: f64 = 0.5;
fn pose(hh: f64) -> (Pose, f64) {
    let s = 0.8;
    let g = hh - 0.15;
    let mut p = Pose {
        scale: s,
        head_scale: 1.32,
        torso_mul: 0.95,
        leg_mul: 0.92,
        arm_mul: 0.95,
        span_mul: 0.95,
        pelvis: v(PELVIS_XY[0], PELVIS_XY[1], 0.0),
        pelvis_rot: v(18.0, 0.0, -10.0),
        chest_rot: v(16.0, 0.0, 8.0),
        head_rot: v(-26.0, 0.0, -6.0),
        ankle: Sides(v(-2.2, 2.8, g + 1.1), v(2.0, -3.0, g + 1.0)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.15, -1.0, 0.0)),
        knee_pole: Sides(v(-0.2, -1.0, 0.3), v(0.2, -1.0, 0.3)),
        hand: Sides(v(-3.6, -2.4, hh + 8.0), v(3.2, -3.6, hh + 9.5)),
        elbow_pole: Sides(v(-1.0, 0.6, -0.2), v(1.0, 0.6, -0.2)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(PELVIS_XY[0], PELVIS_XY[1], hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Halfling features on the naturalistic head of the bandit kit (realism pass): soft round cheeks, a
/// short nose with a rounded tip, a sly half-smile rising on one side, leaf-pointed ear tips.
pub fn face_ops(cfg: &Cfg, jt: &Joints, pp: impl Fn(V3) -> V3, ears: bool) -> Vec<Op> {
    let (s, rr) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * s, rr);
    let mut ops = vec![add(Sphere(pp(v(0.0, -2.6, -0.74)), 0.31 * s), 0.12)]; // rounded nose tip
    for sx in [-1.0, 1.0] {
        ops.push(add(ee(v(sx * 0.98, -1.68, -0.82), v(0.55, 0.45, 0.45)), 0.35)); // round cheeks
        if ears {
            // ear tip
            ops.push(add(Cone(pp(v(sx * 1.84, 0.3, 0.2)), pp(v(sx * 2.22, 0.62, 0.95)), 0.24 * s, cfg.r_feature(0.11)), 0.1));
        }
    }
    if !cfg.fdm {
        // the left mouth corner lifts into a crease: the half-smile
        ops.push(sub(Cone(pp(v(0.5, -2.26, -1.44)), pp(v(0.72, -2.08, -1.28)), 0.055 * s, 0.055 * s), 0.03));
        ops.push(sub(Cone(pp(v(0.8, -2.05, -1.05)), pp(v(0.86, -1.95, -1.4)), 0.05 * s, 0.05 * s), 0.03)); // dimple
    }
    ops
}

/// Pulled-up hood with a wide opening at the hairline, side openings for the ears, a drooping point.
/// Returns (ops, plane).
fn hood_parts(cfg: &Cfg, jt: &Joints, pp: impl Fn(V3) -> V3) -> (Vec<Op>, (V3, V3)) {
    let (s, rr) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * s, rr);
    // falls onto the neck and shoulders point down the back
    let shell = Union(
        vec![
            Box::new(ee(v(0.0, 0.3, 0.25), v(2.9, 3.0, 2.85) * cfg.pick(1.0, 1.03))),
            Box::new(ee(v(0.0, 0.7, -2.5), v(3.3, 2.7, 1.7))),
            Box::new(Cone(pp(v(0.0, 1.9, 0.9)), pp(v(0.0, 3.7, -1.9)), 1.25 * s, cfg.r_feature(0.4 * s))),
        ],
        0.85 * s,
    );
    let o_cut = pp(v(0.0, -1.2, 0.0));
    let n_cut = (rr * v(0.0, 1.0, 0.2)).unit(); // kept side: behind the plane (the front edge sits at the hairline)
    let cavity = Union(
        vec![
            Box::new(ee(v(0.0, 0.2, 0.1), v(2.2, 2.5, 2.2) * cfg.pick(1.0, 0.82))),
            Box::new(ee(v(0.0, -0.8, -0.5), v(1.95, 1.9, 2.4))),
        ],
        0.4 * s,
    );
    let hood = Diff(Diff(shell, Plane(o_cut, n_cut.unit()), 0.12 * s), cavity, 0.22 * s);
    // side openings: the ear tips poke through
    let ear = |sx: f64| ee(v(sx * 2.45, 0.4, 0.15), v(0.95, 0.8, 1.05));
    let hood = Diff(Diff(hood, ear(-1.0), 0.12 * s), ear(1.0), 0.12 * s);
    (vec![add(hood, 0.25)], (o_cut, n_cut))
}

/// Rolled hem round the opening (see hooded_stranger.hood_hem).
pub fn hood_hem(cfg: &Cfg, f: &mut Field, jt: &Joints, plane: (V3, V3)) {
    let (s, rr) = (jt.hs, jt.rh);
    let (o, n) = plane;
    let u = rr * v(1.0, 0.0, 0.0);
    let vv = n.cross(u).unit();
    let c = o + n * 0.06 + vv * (0.45 * s);
    let mut ring = Vec::new();
    for a in linspace(0.0, 360.0, 49).take(48).map(f64::to_radians).collect::<Vec<_>>() {
        let d = u * a.sin() + vv * a.cos();
        // the first stretch of cloth along the ray
        let mut ts = arange(0.3, 4.2 * s, f.h * 0.5).into_iter().skip_while(|&t| f.sample(c + d * t) >= 0.0);
        let Some(t_in) = ts.next() else { continue };
        let t_out = ts.take_while(|&t| f.sample(c + d * t) < 0.0).last().unwrap_or(t_in);
        let t_out = t_out.min(t_in + 1.6);
        ring.push((c + d * (t_in + t_out) / 2.0 - n * 0.04, cfg.pick(0.34, 0.62).max((t_out - t_in) / 2.0 + 0.1)));
    }
    for ((a, ra), (b, rb)) in ring.iter().copied().zip([&ring[1..], &ring[..1]].concat().iter().copied()) {
        if (b - a).len() < 2.5 {
            f.add(Cone(a, b, ra, rb), 0.15);
        }
    }
}

/// Short shoulder cape under the hood, closed behind and over the shoulders, open at the throat.
pub fn cape_ops(jt: &Joints) -> Vec<Op> {
    let (s, rc) = (jt.s, jt.rc);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let ee = |q: V3, r: V3| Ellipsoid(pc(q), r * s, rc);
    let up = rc * v(0.0, 0.0, 1.0);
    let fwd = rc * v(0.0, -1.0, 0.0);
    let outer = Union(
        vec![
            Box::new(ee(v(0.0, 0.9, 1.5), v(4.3, 2.8, 2.0))),
            Box::new(ee(v(0.0, 1.3, 0.3), v(3.9, 2.6, 2.2))),
            Box::new(ee(v(0.0, 1.9, 1.0), v(3.7, 2.9, 1.9))),
        ],
        0.8 * s,
    );
    let m = Inter(outer, Plane(pc(v(0.0, 0.0, -0.2)), (-(up + fwd * 0.3).unit()).unit()), 0.15 * s);
    let vv = Cone(pc(v(0.0, -3.0, -0.6)), pc(v(0.0, -2.0, 2.4)), 0.6 * s, 1.25 * s);
    vec![add(Diff(m, vv, 0.25 * s), 0.35)]
}

/// Cloak hanging behind the figure, described in horizontal slices round an axis that leans from the shoulders
/// (`top`, at its z) to behind the heels (`hem`): in each slice the cloth's mid-line is an elliptical arc round the back,
/// open at the front, whose radii grow from the shoulder yoke to the hem. Folds start as shallow ripples under the yoke
/// and deepen and widen toward the hem, irregular in phase and depth; the hem rises toward the front edges.
#[derive(Clone)]
pub struct CloakShell {
    top: V3,
    hem: V3,
    r_top: [f64; 2],
    r_hem: [f64; 2],
    t: f64,
    /// Half angles of the cloth at the top and at the hem.
    arc: [f64; 2],
    folds: f64,
    fold: f64,
    rise: f64,
    wob: Arc<Noise2>,
    rag: Arc<Noise2>,
}

impl CloakShell {
    /// `top` and `hem`: the axis; r_top, r_hem: half width and half depth there.
    #[allow(clippy::too_many_arguments)]
    pub fn new(top: V3, hem: V3, r_top: [f64; 2], r_hem: [f64; 2], t: f64, seed: u64, folds: f64, fold: f64) -> CloakShell {
        CloakShell {
            top,
            hem,
            r_top,
            r_hem,
            t,
            arc: [125.0, 110.0].map(f64::to_radians),
            folds,
            fold,
            rise: 2.3,
            wob: Arc::new(Noise2::new(1.0, seed)),
            rag: Arc::new(Noise2::new(1.0, seed + 3)),
        }
    }
    /// Height as a fraction of the way down, and the axis there.
    fn axis(&self, z: f64) -> (f64, V3) {
        let s = ((self.top[2] - z) / (self.top[2] - self.hem[2])).clamp(0.0, 1.1);
        (s, self.top + (self.hem - self.top) * s.powf(0.85))
    }
    /// Radius of the mid-line at the angle th from straight behind.
    fn mid(&self, th: f64, z: f64) -> f64 {
        let s = self.axis(z).0;
        let e = s.powf(0.7); // the cloth leaves the back quickly under the yoke
        let [rx, ry] = [0, 1].map(|i| self.r_top[i] + (self.r_hem[i] - self.r_top[i]) * e);
        let r = rx * ry / (ry * th.sin()).hypot(rx * th.cos());
        let phase = self.folds * th * (0.85 + 0.2 * s) + 1.3 * self.wob.at(th * 1.4, z / 5.0);
        let amp = self.fold * (0.12 + 0.88 * s.powf(1.2)) * (0.7 + 0.5 * self.wob.at(th * 2.0 + 5.0, z / 3.0 + 2.0));
        r + amp * phase.sin()
    }
    fn hem_z(&self, th: f64) -> f64 {
        self.hem[2] + self.rise * (th / self.arc[1]).powi(2) + 0.25 * self.rag.at(th * 3.0, 1.0)
    }
    pub fn hem_points(&self, n: usize) -> Vec<V3> {
        let at = |th: f64| {
            let z = self.hem_z(th) + 0.3;
            let (c, r) = (self.axis(z).1, self.mid(th, z));
            v(c[0] + r * th.sin(), c[1] + r * th.cos(), z)
        };
        linspace(0.06 - self.arc[1], self.arc[1] - 0.06, n).map(at).collect()
    }
}

impl Prim for CloakShell {
    fn bbox(&self) -> (V3, V3) {
        let m = self.r_hem[0].max(self.r_hem[1]) + self.fold + 2.0;
        let (lo, hi) = (self.top.min(self.hem), self.top.max(self.hem));
        (v(lo[0] - m, lo[1] - m, self.hem[2] - 0.6), v(hi[0] + m, hi[1] + m, self.top[2] + 0.8))
    }
    fn at(&self, p: V3) -> f64 {
        let (s, c) = self.axis(p[2]);
        let (dx, dy) = (p[0] - c[0], p[1] - c[1]);
        let (rho, th) = (dx.hypot(dy) + 1e-6, dx.atan2(dy));
        let g_th = (self.mid(th + 0.02, p[2]) - self.mid(th - 0.02, p[2])) / 0.04 / rho;
        let g_z = (self.mid(th, p[2] + 0.05) - self.mid(th, p[2] - 0.05)) / 0.1;
        // distance to the mid-line over its gradient, which is capped: near the axis 1/rho blows up
        let sheet = (rho - self.mid(th, p[2])).abs() / (1.0 + (g_th * g_th + g_z * g_z).min(3.0)).sqrt() - self.t / 2.0;
        let sides = (th.abs() - (self.arc[0] + (self.arc[1] - self.arc[0]) * s.min(1.0))) * rho;
        let ends = (self.hem_z(th) - p[2]).max(p[2] - self.top[2]);
        let r = 0.35 * self.t;
        let q = v(sheet + r, sides + r, ends + r);
        q.max(V3::default()).len() + q[0].max(q[1]).max(q[2]).min(0.0) - r
    }
}

/// Row of short groove dashes along a dense list of surface points (spacing ~0.125 mm).
fn dashes(f: &mut Field, pts: &[V3], on: f64, gap: f64, r: f64) {
    if pts.len() < 2 {
        return;
    }
    let mut seg = vec![0.0];
    for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
        seg.push(seg[seg.len() - 1] + (b - a).len());
    }
    let seg = seg;
    let mut run = Vec::new();
    for (i, q) in pts.iter().copied().enumerate() {
        let phase = modulo(seg[i], on + gap);
        if phase < on {
            run.push(q);
        } else {
            if run.len() > 1 {
                outfit::groove_line(f, &run, r, 0.03, 0.03, 1.6);
            }
            run = Vec::new();
        }
    }
    if run.len() > 1 {
        outfit::groove_line(f, &run, r, 0.03, 0.03, 1.6);
    }
}

/// Surface points from origin/direction pairs (None dropped).
fn ray_line(f: &mut Field, origins: &[V3], dirs: &[V3], t_max: f64) -> Vec<V3> {
    outfit::surface_path(f, &origins.iter().copied().zip(dirs.iter().copied()).collect::<Vec<_>>(), t_max, 0.0)
}

/// Jerkin closure ridge, the stitching beside it and along the shoulder and side seams.
pub fn stitch_lines(cfg: &Cfg, f: &mut Field, jt: &Joints) {
    let s = jt.s;
    let (rc, rp) = (jt.rc, jt.rp);
    let (pel, chest, neck) = (jt.pelvis, jt.chest, jt.neck);
    let (up_c, fwd_c, x_c) = (rc * v(0.0, 0.0, 1.0), rc * v(0.0, -1.0, 0.0), rc * v(1.0, 0.0, 0.0));
    let (x_p, fwd_p) = (rp * v(1.0, 0.0, 0.0), rp * v(0.0, -1.0, 0.0));
    let wc = pel + rp * (v(0.0, 0.0, 1.55) * s);
    let low = wc - rp * v(0.0, 0.0, 0.5) * s;
    let top = neck - up_c * 0.7 * s;
    let step = 0.125;
    let n = ((top - low).len() / step) as usize;
    let spine = |t: f64| {
        // pelvis-to-neck centre line, bent at the chest
        if t < 0.5 { low + (chest - low) * (t * 2.0) } else { chest + (top - chest) * (t * 2.0 - 1.0) }
    };
    let ts = linspace(0.0, 1.0, n.max(8)).collect::<Vec<_>>();
    let orig = ts.iter().copied().map(|t| spine(t)).collect::<Vec<_>>();
    let fw = ts.iter().copied().map(|t| (fwd_p + (fwd_c - fwd_p) * t).unit()).collect::<Vec<_>>();
    let xs = ts.iter().copied().map(|t| (x_p + (x_c - x_p) * t).unit()).collect::<Vec<_>>();
    let mid = ray_line(f, &orig, &fw, 5.0);
    outfit::ridge_line(f, &mid, cfg.r_feature(0.11), 0.05, 0.8);
    if cfg.fdm {
        return;
    }
    for off in [-0.35, 0.35] {
        let pts =
            ray_line(f, &orig.iter().copied().zip(xs.iter().copied()).map(|(o, x)| o + x * off).collect::<Vec<_>>(), &fw, 5.0);
        dashes(f, &pts, 0.25, 0.25, 0.05);
    }
    for sx in [-1.0, 1.0] {
        // side seams: from under the arm to the belt
        let m = ts.iter().copied().enumerate().filter(|&(_i, t)| t < 0.46).map(|(i, _)| i).collect::<Vec<_>>();
        let pts = ray_line(
            f,
            &m.iter().copied().map(|i| orig[i]).collect::<Vec<_>>(),
            &m.iter().copied().map(|i| (xs[i] * sx + fw[i] * 0.1).unit()).collect::<Vec<_>>(),
            6.0,
        );
        dashes(f, &pts, 0.25, 0.25, 0.05);
        let sh_o = arange(1.4, 3.3, 0.125 / s)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|x| chest + x_c * sx * x * s + rc * v(0.0, 0.2, 1.2) * s)
            .collect::<Vec<_>>();
        let pts = ray_line(f, &sh_o, &vec![(up_c * 1.0 + fwd_c * 0.1).unit(); sh_o.len()], 4.0);
        dashes(f, &pts, 0.25, 0.25, 0.05);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 24;

    let diam = 25.0;
    let (_, hhh, r_top) = base_dims(diam);
    let h = cfg.vox(0.125);
    let (p, g) = pose(hhh);
    let jt = p.solve();
    let (s, hs) = (jt.s, jt.hs);
    let (rh, rc, rp) = (jt.rh, jt.rc, jt.rp);
    let (pel, chest, neck) = (jt.pelvis, jt.chest, jt.neck);
    let mut rng = Rng::new(seed);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let up_p = rp * v(0.0, 0.0, 1.0);
    let pc = |q: V3| chest + rc * (q * s);
    let pp = |q: V3| pel + rp * (q * s);
    let sf = s * 1.25; // halfling feet are big
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(pose::torso(&jt, 0.35, 1.0));
    ops.extend(bandit::torso_extra_ops(&jt));
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::arm_ops(&jt, sx, 1.1, false));
        ops.extend(bandit::leg_ops(&jt, sx, 1.06)); // quadriceps, kneecap, calf; trousered to mid-shin
        let (b, d) = human::bare_foot_ops(cfg, jt.ankle[sx], jt.toe[sx], g + 0.05, sf, 1.0);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, false, 0.95, 0.0, true);
    let ppp = |q: V3| jt.on_head(q);
    let face = face_ops(cfg, &jt, ppp, true);
    let (hood, plane) = hood_parts(cfg, &jt, ppp);
    let cape = cape_ops(&jt);
    // hair at the brow
    let locks = Tufts { n: 420, length: (0.6, 1.0), r: 0.3, lift: 0.2, ..Tufts::default() }.locks(cfg, ppp, hs, &mut rng);
    let chh = jt.head;
    let (mut hair, mut curls) = (Vec::new(), Vec::new());
    hair.push(add(Ellipsoid(ppp(v(0.0, -0.6, 0.75)), v(1.75, 1.6, 0.95) * hs, rh), 0.3)); // hair under the hood's edge
    for (lock, _) in &locks {
        // tight ringlets at the brow and temples, half sunk into the hair
        let ql = rh.inv(lock[0] - chh) / hs;
        if ql[1] < -1.0 && (0.35 < ql[2] && ql[2] < 1.25) {
            let tip = ppp(ql + v(0.0, -0.15, 0.05));
            let ax = (rh * v(rng.uniform(-0.6, 0.6), -1.0, rng.uniform(-0.6, 0.6))).unit();
            curls.push(add(Ring(tip, ax.unit(), 0.17 * hs, cfg.pick(0.12, 0.3)), 0.04));
        }
    }
    // jerkin skirt and cloak
    let wc = pel + rp * (v(0.0, 0.0, 1.55) * s);
    let z_mid = [-1.0, 1.0].map(|sx| 0.25 * (jt.hip[sx][2] + jt.knee[sx][2])).iter().sum();
    let skirt = Skirt {
        flare: 0.22,
        open: (0.1, 0.3),
        folds: (0.12, 9.0),
        hem_amp: 0.12,
        vent: 0.25,
        yaw: -10.0,
        ..Skirt::new(v(pel[0], pel[1] - 0.3, 0.0), 3.7 * s, 2.8 * s, wc[2] + 0.6, z_mid, cfg.pick(0.7, 1.1))
    };
    // hands and daggers (reverse grip: blade back along the forearm)
    let (mut fists, mut daggers, mut hands) = (Vec::new(), Vec::new(), Pair([(V3::default(), V3::default()); 2]));
    for sx in [-1.0, 1.0] {
        let hdd = jt.hand[sx];
        let ax = v(sx * DAG_X, 0.35, -1.0).unit();
        fists.extend(human::grip_ops(cfg, hdd, -ax, v(sx * 1.0, 0.0, 0.0), cfg.r_haft(0.45), s * 1.05, 1.0, 245.0, true));
        let mut dg = dagger_ops(cfg, hdd, ax, v(0.0, -1.0, 0.0), 3.4, s, true);
        // a broader, thicker blade than the kit's
        let g0 = hdd + ax * s;
        let pts = [0.1, 3.4 * 0.35 * s, 3.4 * 0.75 * s, 3.4 * s].map(|t| g0 + ax * t);
        let w = cfg.pick(0.5, 0.55);
        dg[1] = add(Blade::new(&pts, &[w, w, cfg.pick(0.42, 0.55), 0.0], cfg.pick(0.8, 1.15), v(0.0, -1.0, 0.0).perp(ax)), 0.05);
        daggers.extend(dg);
        hands[sx] = (hdd, ax);
    }
    let (mut lo, hi) = {
        let (lo, hi) = bounds([
            ops_bounds(&ops),
            ops_bounds(&det),
            ops_bounds(&hb),
            ops_bounds(&hd),
            ops_bounds(&face),
            ops_bounds(&hood),
            ops_bounds(&cape),
            ops_bounds(&hair),
            ops_bounds(&curls),
            ops_bounds(&fists),
            ops_bounds(&daggers),
            skirt.bbox(),
        ]);
        {
            let (lo, hi) = (lo - V3::splat(1.4), hi + V3::splat(1.4));
            (lo.min(v(-r_top, -r_top, f64::MAX)), hi.max(v(r_top, r_top, f64::MIN)))
        }
    };
    lo[2] = lo[2].max(hhh - 1.0);
    let mut f = Field::new(lo, hi, h);
    f.apply_each(&ops);
    f.apply_each(&det);
    // jerkin skirt, then the jerkin shell over the torso
    f.add(&skirt, 0.25);
    // FDM: the shell ends under the belt; lapping 1.2 mm over the skirt, its free lower edge was a jagged ledge (#382)
    let b_pt = wc - up_p * cfg.pick(1.2, 0.3);
    let arms = [-1.0, 1.0].into_iter().map(|sx| (jt.sh[sx], jt.elbow[sx])).collect::<Vec<_>>();
    let region = |p: V3| {
        let q = p - neck;
        let along = q.dot(up_c);
        let d_top = along + 0.25 * s;
        let d_bot = -(p - b_pt).dot(up_p);
        let d_neck = 1.25 * s - (q - up_c * along).len();
        d_top.max(d_bot).max(d_neck)
    };
    let taper = |p: V3| {
        let mut w = 1.0_f64;
        for (c, e) in arms.iter().copied() {
            let ab = e - c;
            let tt = ((p - c).dot(ab) / ab.dot(ab)).clamp(-0.3, 1.0);
            let dd = (p - c - ab * tt).len();
            w = w.min(((dd - 1.6 * s) / 0.7).clamp(0.0, 1.0));
        }
        w
    };
    let slo = pel.min(neck) - V3::splat(7.0);
    let shi = pel.max(neck) + V3::splat(7.0);
    outfit::feathered_panel(&mut f, |p: V3| cfg.pick(0.55, 0.7) * taper(p), region, slo, shi, 0.06);
    garb::cloth_noise(&mut f, seed, 0.03, 1.1, &[(jt.head, 3.4 * hs), (jt.hand[-1.0], 2.0), (jt.hand[1.0], 2.0)]);
    // jerkin as its own layer: stand collar and a bead along the hem of the skirt
    let collar = pose::surface_ring(&f, neck - up_c * 0.25 * s, up_c, fwd_c, 32, 0.0, 4.0, None);
    pose::add_ring(&mut f, &collar, 0.35, true, 0.12);
    let mut hemb = Vec::new();
    for aa in arange(-180.0, 180.0, 6.0).collect::<Vec<_>>().into_iter().map(f64::to_radians).collect::<Vec<_>>() {
        let ddd = v(aa.sin(), -aa.cos(), 0.0);
        let qqq = f.surface_point(v(skirt.c[0], skirt.c[1], skirt.z_bot + 0.35), ddd, 6.0);
        hemb.push(qqq);
    }
    for (aa, bb) in hemb.iter().copied().zip([&hemb[1..], &hemb[..1]].concat().iter().copied()) {
        if let (Some(aa), Some(bb)) = (aa, bb) {
            if (bb - aa).len() < 1.0 {
                f.add(Cone(aa, bb, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.1);
            }
        }
    }
    // sleeves: folds, laced bracers
    for sx in [-1.0, 1.0] {
        let (el, wr, sh) = (jt.elbow[sx], jt.wrist[sx], jt.sh[sx]);
        pose::sleeve_folds(&mut f, el, sh, 1.05 * s, 3, s, wr - el);
        let axw = (wr - el).unit();
        f.add(Ring(wr - axw * 0.05, axw.unit(), 0.66 * s + 0.05, cfg.r_feature(0.2)), 0.06); // shirt cuff
        let (a, b) = (el + (wr - el) * 0.45, el + (wr - el) * 0.9);
        f.add(Cone(a, b, 0.98 * s, 0.85 * s), 0.06);
        let ax = (b - a).unit();
        for t in [0.0, 1.0] {
            f.add(Ring(a + (b - a) * t, ax.unit(), (0.98 - 0.13 * t) * s - 0.03, cfg.r_feature(0.12)), 0.04);
        }
        let mm = basis(ax, v(sx * 0.7, 0.0, 1.0).unit()); // columns: width, thickness (outward), length
        let (wd, out) = (mm.0[0], mm.0[1]);
        if !cfg.fdm {
            for sg in [-1.0, 1.0] {
                let mut pts = Vec::new();
                for t in linspace(0.12, 0.88, 9) {
                    let c0 = a + (b - a) * t + wd * sg * (-0.4 + 0.8 * (t - 0.12) / 0.76) * s;
                    if let Some(q) = f.surface_point(c0, out, 2.0) {
                        pts.push(q);
                    }
                }
                outfit::groove_line(&mut f, &pts, 0.05, 0.03, 0.03, 1.0);
            }
        }
    }
    // trouser cuffs: rolled at mid-shin
    for sx in [-1.0, 1.0] {
        let (kn, an) = (jt.knee[sx], jt.ankle[sx]);
        let mid = kn + (an - kn) * 0.55;
        let ax = (kn - an).unit();
        f.add(Ring(mid, ax.unit(), 0.98 * s * 1.0, cfg.r_feature(0.25)), 0.1);
    }
    // bandolier (front only): left shoulder to right hip, ending under the belt, four throwing knives
    let aaa = pc(v(2.3, 0.0, 1.9));
    let bbb = pp(v(-2.7, 0.0, 0.2));
    let c00 = (aaa + bbb) * 0.5;
    let dv = (bbb - aaa).unit();
    let fwq = (fwd_c - dv * fwd_c.dot(dv)).unit();
    let mut path = Vec::new();
    for phi in linspace(PI * 0.9, 0.0, 36) {
        // from the shoulder, over the chest, to the hip
        let r = outfit::surface_path(&f, &[(c00, dv * phi.cos() + fwq * phi.sin())], 10.0, 0.0);
        path.extend(r.first());
    }
    let sw = cfg.fdm_min(0.4, 0.8);
    if path.len() > 8 {
        outfit::band_panel(&mut f, &path, 0.8, sw, 0.08, true);
        let n_p = path.len();
        let picks =
            linspace(0.2 * n_p as f64, 0.8 * n_p as f64 - 1.0, 4).map(|x| x.round_ties_even() as usize).collect::<Vec<_>>();
        let tp = cfg.pick(0.5, 1.0);
        let hh: V3 = cfg.choose(v(0.18, 0.5, 0.15), v(0.5, 0.5, 0.28)); // FDM handle 1.0 mm wide (was 0.6, #382)
        for i in picks.iter().copied() {
            let q = path[i];
            let t0 = path[(i + 1).min(n_p - 1)] - path[i.saturating_sub(1)];
            let nrm = f.normal(q);
            let ttt = t0.perp(nrm);
            let u = ttt.cross(nrm);
            let mk = M3([u, ttt, nrm]);
            let base_c = q + nrm * (sw + 0.02);
            let ch = base_c - ttt * 0.5 + nrm * hh[2] * 0.8;
            f.add(Cuboid(ch, hh, 0.08, mk), 0.03); // flat handle
            if !cfg.fdm {
                // FDM: no loop band; 0.34 mm across, it measured as a thin wall (#382)
                f.add(Cuboid(ch, v(hh[0] + 0.22, 0.17, hh[2] + 0.12), 0.08, mk), 0.03); // thin loop band across it
            }
            let wb = cfg.pick(0.5, 0.95);
            let leaf = vec![
                [0.0, 0.0],
                [0.5 * wb * 0.9, 0.25],
                [0.5 * wb, 0.7],
                [0.5 * wb * 0.55, 1.1],
                [0.0, 1.4],
                [-0.5 * wb * 0.55, 1.1],
                [-0.5 * wb, 0.7],
                [-0.5 * wb * 0.9, 0.25],
            ];
            // leaf blade lying flat
            f.add(Plate::new(base_c + nrm * tp * 0.45, u, ttt, &leaf, tp, None, 0.0, None, 0.05), 0.03);
        }
    }
    // belt, buckle, three pouches
    let belt = pose::surface_ring(&f, wc, rp * v(0.0, 0.12, 1.0), rp * v(0.0, -1.0, 0.0), 44, 0.1, 7.0, None);
    pose::add_strap(&mut f, &belt, wc, cfg.fdm_min(0.7, 1.2), cfg.fdm_min(0.6, 1.0), true, 0.1, 2.5);
    if let Some(front) = belt.iter().copied().min_by(|a, b| a[1].total_cmp(&b[1])) {
        let nq = f.normal(front);
        let uu = v(0.0, 0.0, 1.0).cross(nq).unit();
        let mb = M3([uu, nq.cross(uu), nq]);
        f.add(Cuboid(front + nq * 0.22, v(0.55, 0.5, cfg.fdm_min(0.2, 0.5)), 0.12, mb), 0.05);
        if !cfg.fdm {
            f.sub(Cuboid(front + nq * 0.44, v(0.32, 0.28, 0.2), 0.06, mb), 0.03);
        }
        // buckle tongue
        f.add(Cone(front + nq * 0.4 - uu * 0.3, front + nq * 0.4 + uu * 0.2, cfg.r_feature(0.1), cfg.r_feature(0.1)), 0.03);
    }
    for ang in [62.0_f64, -62.0, -150.0] {
        // left hip, right hip, back right
        let a = ang.to_radians();
        let d = rp * v(a.sin(), -a.cos(), 0.0);
        let Some(q) = f.surface_point(wc - up_p * 0.9, d, 8.0) else { continue };
        let mm = basis(d, up_p); // columns: side, up, out
        let c = q + d * cfg.pick(0.4, 0.5) - up_p * 0.1;
        let pz = cfg.pick(0.45, 0.62);
        f.add(Cuboid(c, v(cfg.pick(0.65, 0.78), cfg.pick(0.75, 0.9), pz), cfg.pick(0.3, 0.25), mm), 0.12); // pouch body
        f.add(Cuboid(c + mm.0[1] * 0.55 + d * 0.1, v(cfg.pick(0.7, 0.83), cfg.pick(0.4, 0.55), pz), 0.2, mm), 0.05); // flap
        f.add(Sphere(c + mm.0[1] * 0.18 + d * (pz + 0.05), cfg.r_feature(0.18)), 0.03); // button
    }
    // cape, then the stitching (the hood and head come after)
    f.apply_each(&cape);
    stitch_lines(cfg, &mut f, &jt);
    let q = f.surface_point(neck - up_c * 0.3 * s + fwd_c * 0.0, fwd_c + up_c * 0.2, 5.0);
    if let Some(q) = q {
        let nq = f.normal(q);
        f.add(Disc(q + nq * 0.15, nq, 0.62, cfg.pick(0.2, 0.4), 0.12), 0.05); // round clasp
        f.add(Sphere(q + nq * 0.4, cfg.r_feature(0.26)), 0.05);
        let mut cord = Vec::new();
        for x in linspace(-3.0, 3.0, 13) {
            let c0 = pc(v(x, 0.0, 2.2 - 0.12 * x.abs()));
            if let Some(qq) = f.surface_point(c0, fwd_c + up_c * 0.4, 5.0) {
                cord.push(qq + f.normal(qq) * 0.05);
            }
        }
        for (aa, bb) in cord.windows(2).map(|w| (w[0], w[1])) {
            if (bb - aa).len() < 1.2 {
                f.add(Cone(aa, bb, cfg.r_feature(0.16), cfg.r_feature(0.16)), 0.05);
            }
        }
    }
    // cloak: one draped shell from the shoulder yoke, trailing behind to a rolled hem
    let top_c = pc(v(0.0, 0.6, 2.4));
    // the yoke ring sits inside the back under the shoulder cape, so the cloth leaves the body smoothly
    let cloak = CloakShell::new(
        v(top_c[0], top_c[1] - 0.3, top_c[2] + 0.6),
        v(pel[0], pel[1] + 2.2, g + 0.6),
        [3.3 * s, 1.3 * s],
        [5.2, 4.8],
        cfg.pick(0.8, 1.2),
        seed + 31,
        8.0,
        0.8,
    );
    f.add(cloak.clone(), 0.3);
    let hem = cloak.hem_points(44).into_iter().filter(|&q| q[0].hypot(q[1]) < 11.8).map(|q| q).collect::<Vec<_>>();
    for (aa, bb) in hem.windows(2).map(|w| (w[0], w[1])) {
        if (bb - aa).len() < 1.5 {
            f.add(Cone(aa, bb, cfg.pick(0.42, 0.62), cfg.pick(0.42, 0.62)), 0.2); // rolled hem
        }
    }
    // bare hairy feet: 16 flattened tufts per foot in three staggered rows, pointing forward-down
    // FDM: tufts at least 1.1 mm across (two 0.4 mm lines) so they print instead of being dropped
    let tuft = cfg.choose(v(0.12, 0.08, 0.35), v(0.55, 0.55, 0.9));
    for sx in [-1.0, 1.0] {
        let an = jt.ankle[sx];
        let fw = v(jt.toe[sx][0], jt.toe[sx][1], 0.0).unit();
        let sd = fw.cross(v(0.0, 0.0, 1.0));
        let mut spots = Vec::new();
        for (row, (n_r, lat)) in [(6, -0.3), (5, 0.0), (5, 0.3)].into_iter().enumerate() {
            for j in 0..n_r {
                let dd = -0.2 + 2.7 * (j as f64 + (if row == 1 { 0.5 } else { 0.0 }) + 0.25) / n_r as f64;
                spots.push([dd, lat + rng.uniform(-0.05, 0.05)]);
            }
        }
        for [dd, lat] in spots.iter().copied() {
            let o = v(an[0], an[1], g + 0.3) + fw * dd * sf + sd * lat * sf;
            let Some(q) = f.surface_point(o, v(0.0, 0.0, 1.0), 3.0) else { continue };
            let nq = f.normal(q);
            let zd = (nq * 0.3 + fw * 0.8 + v(0.0, 0.0, -0.3)).unit();
            let zd = (zd - nq * zd.dot(nq) * 0.0).unit();
            let xd = nq.cross(zd).unit();
            let yd = zd.cross(xd);
            f.add(Ellipsoid(q + zd * 0.2 - nq * 0.03, tuft, M3([xd, yd, zd])), 0.04);
        }
    }
    // hood, head, face, hair, hands, daggers
    f.apply_each(&hood);
    hood_hem(cfg, &mut f, &jt, plane);
    f.apply_each(&hb);
    f.apply_each(&hd);
    f.apply_each(&face);
    f.apply_each(&hair);
    f.apply_each(&curls);
    f.apply_each(&fists);
    for sx in [-1.0, 1.0] {
        let (hdd, ax) = hands[sx];
        pose::grip_wrap(&mut f, hdd, ax, 1.7 * s, cfg.r_haft(0.45), 4.0, s);
    }
    f.apply_each(&daggers);
    f.floor(hhh - 0.6);
    let m_body = f.to_solid()?;

    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", jt.crown[2] - hhh)])
}

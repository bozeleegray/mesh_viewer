//! Kobolds: the figure from a stance, its scaly skin, head and horns, and their gear.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{basis, frame, interp, linspace, modulo, rot, smoothstep, v, Pair, M3, UP, V3};
use crate::kits::fur::Cap;
use crate::kits::limbs::FlatCone;
use crate::kits::prims::{spline_rows, Blade, MuscleSeg};
use crate::kits::undead::spline;
use crate::kits::{biped, membrane};
use crate::rng::Rng;
use crate::sdf::{add, ops_bounds, rod, Cone, Ellipsoid, Field, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use rayon::prelude::*;
use std::f64::consts::PI;

/// Braincase (center in the head, radii): its top is the figure's height.
const CRANIUM: (V3, V3) = (v(0.0, 0.45, 0.3), v(1.2, 1.3, 1.1));
/// The finished figure is scaled by this about the center of the base top.
pub const SCALE: f64 = 1.12;
/// The trunk is this much longer than the plain one.
const TRUNK: f64 = 1.17;

/// How a kobold stands. Heights are above the base top; Pairs are right, left.
pub struct Stance {
    pub pelvis: V3,
    /// Forward lean of the trunk, degrees.
    pub lean: f64,
    pub head: V3,
    /// Pitch, roll and yaw of the head, degrees.
    pub head_rot: V3,
    /// Hip, knee, hock, ball of the foot.
    pub legs: Pair<[V3; 4]>,
    /// Direction of the toes.
    pub feet: Pair<V3>,
    /// Elbow, wrist.
    pub arms: Pair<(V3, V3)>,
    /// Points of the tail behind its root.
    pub tail: Vec<V3>,
    /// Room kept above the figure for what it holds up.
    pub top: f64,
}

/// The body that weapons and clothing are put on.
pub struct Body {
    /// Height of the base top.
    pub top: f64,
    pub pelvis: V3,
    pub lean: M3,
    pub sh: Pair<V3>,
    /// Shoulder, elbow, wrist.
    pub arms: Pair<[V3; 3]>,
    /// Bottom and top of the neck.
    pub neck: (V3, V3),
}

impl Body {
    /// Point given above the base top.
    pub fn up(&self, q: V3) -> V3 {
        q + UP * self.top
    }
    /// Point given on the trunk, from the pelvis.
    pub fn trunk(&self, q: V3) -> V3 {
        self.pelvis + self.lean * v(q[0], q[1], q[2] * TRUNK)
    }
}

/// Kobold skull masses (local -Y forward).
fn skull_ops(cfg: &Cfg, c: V3, r: M3) -> Vec<Op> {
    let p = |q: V3| c + r * q;
    let e = |q: V3, rad: V3, rr: M3| Ellipsoid(p(q), rad, r * rr);
    let mut body = vec![
        add(e(CRANIUM.0, CRANIUM.1, M3::ID), 0.0),                                  // domed braincase
        add(e(v(0.0, -0.45, 0.72), v(0.95, 1.3, 0.45), M3::ID), 0.4),               // flat skull table between the brows
        add(e(v(0.0, -2.0, 0.02), v(0.74, 1.75, 0.55), rot(-5.0, 0.0, 0.0)), 0.55), // snout / upper jaw
        add(e(v(0.0, -3.35, -0.12), v(0.5, 0.46, 0.42), M3::ID), 0.3),              // blunt rostrum
        add(e(v(0.0, -1.7, -0.62), v(0.6, 1.75, 0.3), M3::ID), 0.15),               // narrower lower jaw under the lip
        add(e(v(0.0, -3.1, -0.56), v(0.36, 0.36, 0.24), M3::ID), 0.15),             // chin
        add(e(v(0.0, -0.15, -1.12), v(cfg.pick(0.42, 0.55), 1.05, 0.55), rot(-18.0, 0.0, 0.0)), 0.35), // dewlap
    ];
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 0.75, 0.25, -0.3), v(0.5, 0.85, 0.66), M3::ID), 0.35)); // jaw muscles
        body.push(add(e(v(sx * 0.8, 0.8, -0.55), v(0.34, 0.55, 0.44), M3::ID), 0.25));
        // angular bone at the hinge
    }
    body
}

/// Head features traced onto the finished skin: lip line curling up at the hinge, labial scales,
/// teeth, nostrils on bosses, snout ridge, brow ridge and spurs, lidded slit-pupil eye, eardrum,
/// jaw-frill spurs.
fn skull_details(cfg: &Cfg, f: &mut Field, c: V3, r: M3) {
    let p = |q: V3| c + r * q;
    let (up, fw) = (r * UP, r * v(0.0, -1.0, 0.0));
    for sx in [-1.0, 1.0] {
        let sd = r * v(sx * 1.0, 0.0, 0.0);
        // lip line: the upper jaw overhangs the lower; the gape curls up behind the eye
        let mut lip = Vec::new();
        for y in linspace(-3.55, 0.6, 15) {
            let z = -0.42 + 0.3 * ((y + 0.5) / 1.1).max(0.0).powf(1.5);
            if let Some(q) = f.surface_point(p(v(0.0, y, z)), sd, 2.5) {
                lip.push((y, q));
            }
        }
        for w in lip.windows(2) {
            let (a, b) = (w[0].1, w[1].1);
            f.sub(rod(a + sd * 0.04, b + sd * 0.04, cfg.pick(0.08, 0.12)), 0.03);
        }
        if lip.len() < 4 {
            continue;
        }
        let ys: Vec<f64> = lip.iter().map(|l| l.0).collect();
        let axis = [0, 1, 2].map(|k| lip.iter().map(|l| l.1[k]).collect::<Vec<f64>>());
        let at = |y: f64| V3([0, 1, 2].map(|k| interp(y, &ys, &axis[k])));
        if cfg.fdm {
            // one fang either side, at the printable minimum
            let q = at(-2.9);
            f.add(Cone(q + up * 0.15 - sd * 0.2, q - up * 0.4 + sd * 0.05, cfg.r_feature(0.12), cfg.tip(0.1)), 0.05);
        } else {
            // labial scales: short grooves above the lip
            for i in 0..8 {
                let q = at(-3.2 + 0.38 * i as f64);
                f.sub(rod(q + up * 0.1, q + up * 0.36 - sd * 0.04, 0.045), 0.015);
            }
            let mut rng = Rng::new(31_u64.wrapping_add_signed(sx as i64));
            let shift = rng.uniforms(-0.09, 0.09, 8);
            // small, irregular upper teeth hanging over the lower jaw
            for (j, (y, dy)) in linspace(-3.3, -0.85, 8).zip(shift).enumerate() {
                if [3, 6].contains(&j) && rng.unit() < 0.6 {
                    continue; // a gap where a tooth is lost
                }
                let q = at(y + dy);
                let ln = (if j == 1 { 0.36 } else { 0.2 }) + rng.uniform(-0.04, 0.08);
                let lean = fw * rng.uniform(-0.06, 0.1);
                let r = if j == 1 { 0.12 } else { 0.1 };
                f.add(Cone(q + up * 0.08 - sd * 0.06, q - up * ln + sd * 0.1 - lean, r, cfg.tip(0.04)), 0.025);
            }
            // lower teeth interlocking up outside the lip
            for y in [-3.05, -2.45, -1.8, -1.25] {
                let q = at(y + rng.uniform(-0.08, 0.08));
                let tip = q + up * (0.12 + rng.uniform(0.0, 0.08)) + sd * 0.1;
                f.add(Cone(q - up * 0.14 - sd * 0.02, tip, 0.09, cfg.tip(0.04)), 0.02);
            }
        }
        // nostrils on raised bosses at the top of the rostrum
        if let Some(q) = f.surface_point(p(v(sx * 0.26, -3.3, -0.1)), (up - fw * 0.3).unit(), 2.0) {
            f.add(Ellipsoid(q - up * 0.04, v(0.22, 0.28, 0.15), r), 0.1);
            f.sub(Sphere(q + up * 0.1 + fw * 0.05 + sd * 0.04, cfg.pick(0.1, 0.18)), 0.04);
        }
        // eye under a heavy brow ridge
        let ne = (r * v(sx * 1.0, -0.4, 0.35)).unit();
        if let Some(q) = f.surface_point(p(v(sx * 0.25, -0.75, 0.35)), ne, 2.5) {
            // heavy brow ridge
            f.add(Ellipsoid(q + up * 0.32 - ne * 0.02 - fw * 0.05, v(0.34, 0.24, 0.78), basis(fw - up * 0.15, up)), 0.12);
            // cheek spines: a short row of small spikes along the jaw below the eye
            if !cfg.fdm {
                for (j, (yy, zz)) in [(-0.55, -0.32), (-0.05, -0.38), (0.4, -0.45)].into_iter().enumerate() {
                    if let Some(cq) = f.surface_point(p(v(sx * 0.3, yy, zz)), r * v(sx * 1.0, 0.25, -0.1), 2.5) {
                        let tipq = cq + r * v(sx * 0.18, 0.32 + 0.05 * (j as f64), -0.05);
                        f.add(Cone(cq - sd * 0.1, tipq, 0.12 + 0.015 * (j as f64), cfg.tip(0.04)), 0.04);
                    }
                }
            }
            f.sub(Sphere(q + ne * 0.08, 0.36), 0.06); // socket
            let ec = q - ne * 0.14;
            f.add(Sphere(ec, cfg.pick(0.31, 0.38)), 0.02); // eyeball
            if !cfg.fdm {
                let m = basis(fw, up);
                f.add(Ellipsoid(ec + up * 0.22 + ne * 0.1, v(0.2, 0.15, 0.36), m), 0.06); // upper lid
                f.add(Ellipsoid(ec - up * 0.23 + ne * 0.08, v(0.17, 0.13, 0.31), m), 0.06); // lower lid
                f.sub(rod(ec + ne * 0.31 + up * 0.17, ec + ne * 0.31 - up * 0.17, 0.04), 0.015);
                // slit pupil
            }
        }
        // eardrum: a rimmed hollow behind the eye above the hinge
        let nt = (r * v(sx * 1.0, 0.2, 0.1)).unit();
        if let Some(q) = f.surface_point(p(v(sx * 0.3, 0.95, 0.05)), nt, 2.5) {
            let mt = basis(nt, up);
            f.add(Ellipsoid(q - nt * 0.08, v(0.42, 0.38, 0.16), mt), 0.08);
            f.sub(Ellipsoid(q + nt * 0.16, v(0.28, 0.25, 0.2), mt), 0.04);
        }
        // jaw frill: spurs fanning back from the hinge and cheek
        for (q0, q1, r0) in [
            (v(0.78, 0.7, -0.75), v(1.05, 1.45, -1.15), 0.3),
            (v(0.85, 0.9, -0.35), v(1.2, 1.7, -0.5), 0.32),
            (v(0.8, 1.0, 0.05), v(1.1, 1.6, 0.25), 0.26),
        ] {
            let (a_, b_) = (p(v(sx * q0[0], q0[1], q0[2])), p(v(sx * q1[0], q1[1], q1[2])));
            f.add(FlatCone::new(a_, b_, r0, cfg.pick(0.26, 0.35), cfg.pick(0.85, 1.25), up).rounded(0.15), 0.12);
        }
    }
    // a low median ridge down the snout
    if let (Some(a), Some(b)) = (f.surface_point(p(v(0.0, -0.9, 0.2)), up, 2.0), f.surface_point(p(v(0.0, -3.0, 0.0)), up, 2.0)) {
        f.add(Cone(a - up * 0.1, b - up * 0.1, cfg.r_feature(0.22), cfg.r_feature(0.16)), 0.18);
    }
}

/// Centre lines and radii of the two horns, swept back from the skull table and hooking down.
fn horn_paths(cfg: &Cfg, c: V3, r: M3) -> Vec<(Vec<V3>, Vec<f64>)> {
    let p = |q: V3| c + r * q;
    let mut out = Vec::new();
    for sx in [-1.0, 1.0] {
        let pts = spline(
            &[
                p(v(sx * 0.55, -0.1, 0.8)),
                p(v(sx * 0.82, 0.85, 1.45)),
                p(v(sx * 1.1, 2.05, 1.72)),
                p(v(sx * 1.38, 3.1, 1.5)),
                p(v(sx * 1.6, 3.85, 0.95)),
                p(v(sx * 1.72, 4.15, 0.45)),
            ],
            6,
        );
        // tapering to a point
        let rs = linspace(0.0, 1.0, pts.len()).map(|u| (0.47 * (1.0 - u).powf(0.85) + 0.05).max(cfg.pick(0.2, 0.5))).collect();
        out.push((pts, rs));
    }
    out
}

/// Horns tapering to a point, ridged with growth rings: sharp raised bands crowded and deep at the
/// root, spreading and fading toward the smooth tip, each ring tilted a little off square; a low keel
/// runs along the outside of the curve.
fn horn_ops(cfg: &Cfg, c: V3, r: M3) -> Vec<Op> {
    let mut ops = Vec::new();
    let up = r * UP;
    for (hi_, (pts, rs)) in horn_paths(cfg, c, r).into_iter().enumerate() {
        let n = pts.len();
        for i in 0..n - 1 {
            ops.push(add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), if i > 0 { 0.05 } else { 0.25 }));
        }
        let mut rng = Rng::new(7 + hi_ as u64);
        let rings: Vec<f64> = if cfg.fdm { vec![0.1, 0.24, 0.4] } else { (0..13).map(|k| 0.04 + 0.62 * (k as f64 / 12.0).powf(1.35)).collect() };
        for t in rings {
            let i = (t * (n - 1) as f64) as usize;
            let sg = (pts[i + 1] - pts[i]).unit();
            let tg = (sg + rng.normal3(0.0, 1.0).perp(sg) * 0.14).unit(); // ring planes a little off square
            let w = cfg.pick(0.045, 0.12);
            let hgt = cfg.pick(0.075 * (1.0 - 0.55 * t), 0.08);
            ops.push(add(rod(pts[i] - tg * w, pts[i] + tg * w, rs[i] + hgt), if !cfg.fdm { 0.025 } else { 0.04 }));
        }
        // keel on the outer (upper) face of the curve
        if !cfg.fdm {
            for i in 1..(n as f64 * 0.7) as usize {
                let o0 = up.perp((pts[i] - pts[i - 1]).unit());
                let o1 = up.perp((pts[i + 1] - pts[i]).unit());
                ops.push(add(rod(pts[i] + o0 * rs[i] * 0.82, pts[i + 1] + o1 * rs[i + 1] * 0.82, 0.25 * rs[i]), 0.04));
            }
        }
    }
    ops
}

/// How much of a region a point is in: 1 inside the capsules, 0 a quarter of their radius outside.
pub fn capsule_w(p: V3, caps: &[Cap]) -> f64 {
    let one = |&(a, b, r): &Cap| {
        let ba = b - a;
        let t = ((p - a).dot(ba) / (ba.dot(ba) + 1e-12)).clamp(0.0, 1.0);
        smoothstep(r * 1.25, r * 0.8, (p - (a + ba * t)).len())
    };
    caps.iter().map(one).fold(0.0, f64::max)
}

/// Cells round the points of a jittered grid (`_vor`).
pub struct Cells {
    lo: V3,
    n: [usize; 3],
    size: f64,
    sites: Vec<V3>,
}

impl Cells {
    /// Grid over the box lo..hi of the points that will be looked up.
    pub fn new((lo, hi): (V3, V3), size: f64, jitter: f64, seed: u64) -> Cells {
        let (lo, hi) = (lo - V3::splat(size), hi + V3::splat(size));
        let n: [usize; 3] = [0, 1, 2].map(|k| ((hi[k] - lo[k]) / size).ceil().max(0.0) as usize);
        let mut rng = Rng::new(seed);
        let mut sites = Vec::with_capacity(n.iter().product());
        for x in 0..n[0] {
            for y in 0..n[1] {
                for z in 0..n[2] {
                    let move_ = V3([0; 3].map(|_| rng.uniform(-jitter, jitter)));
                    sites.push(lo + (v(x as f64, y as f64, z as f64) + move_) * size);
                }
            }
        }
        Cells { lo, n, size, sites }
    }
    /// How much farther the second-nearest site is than the nearest, and the offset from the nearest.
    pub fn at(&self, p: V3) -> (f64, V3) {
        // the two nearest sites are at most two cells away along each axis
        let c = [0, 1, 2].map(|k| ((p[k] - self.lo[k]) / self.size).round() as usize);
        let span = |k: usize| c[k].saturating_sub(2)..(c[k] + 3).min(self.n[k]);
        let (mut near, mut next, mut off) = (f64::INFINITY, f64::INFINITY, V3::splat(0.0));
        for x in span(0) {
            for y in span(1) {
                for z in span(2) {
                    let q = p - self.sites[(x * self.n[1] + y) * self.n[2] + z];
                    let d = q.dot(q);
                    if d < near {
                        (next, near, off) = (near, d, q);
                    } else if d < next {
                        next = d;
                    }
                }
            }
        }
        (next.sqrt() - near.sqrt(), off)
    }
}

/// Where a point is along a `BodyLine`: length along it, angle round it, distance from it, nearest sample.
struct Along {
    s: f64,
    angle: f64,
    r: f64,
    i: usize,
}

/// Dense center line through the body with a moving frame, for rows of scales that follow it. Rows of control points:
/// x, y, z, then values interpolated along the line (row pitch, half angle of the patch, ...).
struct BodyLine<const N: usize> {
    rows: Vec<[f64; N]>,
    /// Tangent, side and outward direction of each sample; outward keeps to the side of `hint`.
    axes: Vec<M3>,
    s: Vec<f64>,
    /// Rows of scales up to each sample.
    phase: Vec<f64>,
}

impl<const N: usize> BodyLine<N> {
    fn new(control: &[[f64; N]], hint: V3) -> BodyLine<N> {
        let fine = spline_rows(control, 10);
        let point = |r: &[f64; N]| v(r[0], r[1], r[2]);
        let mut cum = vec![0.0];
        for w in fine.windows(2) {
            cum.push(cum[cum.len() - 1] + (point(&w[1]) - point(&w[0])).len());
        }
        let step = 0.05;
        let s: Vec<f64> = (0..(cum[cum.len() - 1] / step).ceil() as usize).map(|i| i as f64 * step).collect();
        let column: Vec<Vec<f64>> = (0..N).map(|k| fine.iter().map(|r| r[k]).collect()).collect();
        let rows: Vec<[f64; N]> = s.iter().map(|&s| std::array::from_fn(|k| interp(s, &cum, &column[k]))).collect();
        let last = rows.len() - 1;
        let mut out = hint.unit();
        let axes = (0..=last).map(|i| {
            let t = (point(&rows[(i + 1).min(last)]) - point(&rows[i.saturating_sub(1)])).unit();
            let side = t.cross(UP);
            let side = if side.len() < 0.4 { v(1.0, 0.0, 0.0) - t * t[0] } else { side }.unit();
            let o = side.cross(t);
            let flip = if o.dot(out) < 0.0 { -1.0 } else { 1.0 };
            out = o * flip;
            M3([t, side * flip, out])
        });
        let axes = axes.collect();
        let mut phase = vec![0.0];
        for i in 1..=last {
            phase.push(phase[i - 1] + (s[i] - s[i - 1]) / rows[i].get(3).unwrap_or(&1.0));
        }
        BodyLine { rows, axes, s, phase }
    }
    fn length(&self) -> f64 {
        self.s[self.s.len() - 1]
    }
    fn point(&self, i: usize) -> V3 {
        v(self.rows[i][0], self.rows[i][1], self.rows[i][2])
    }
    fn nearest(&self, p: V3) -> usize {
        let mut best = (f64::INFINITY, 0);
        for i in 0..self.rows.len() {
            let q = p - self.point(i);
            let d = q.dot(q);
            if d < best.0 {
                best = (d, i);
            }
        }
        best.1
    }
    fn along(&self, p: V3) -> Along {
        let i = self.nearest(p);
        let q = self.axes[i].inv(p - self.point(i));
        Along { s: self.s[i] + q[0], angle: q[1].atan2(q[2]), r: q[1].hypot(q[2]), i }
    }
    /// Rows of scales up to s; the rows are as high as the pitch there.
    fn rows_to(&self, s: f64) -> f64 {
        interp(s, &self.s, &self.phase) + if s < 0.0 { s / self.rows[0][3] } else { 0.0 }
    }
}

/// Look of the scales of a row pattern: column width in row pitches, height, whether the free edge is at the low end,
/// keel height, how fast the columns narrow away from the midline.
struct Scales {
    width: f64,
    amp: f64,
    free_low: bool,
    keel: f64,
    narrow: f64,
}

impl Scales {
    /// Overlapping scales in staggered rows: phase (one row per unit), arc length from the midline, row pitch. They are
    /// the cells of a staggered lattice, raised toward the free edge, domed across, with a groove round each. Returns
    /// how far the surface moves in.
    fn at(&self, cfg: &Cfg, phase: f64, arc: f64, pitch: f64) -> f64 {
        let wc = self.width * pitch;
        let across = (arc + self.narrow * arc.powi(3)) / wc;
        let (mut near, mut next, mut bx, mut by) = (9.0, 9.0, 0.0, 0.0);
        for dr in [-1.0, 0.0, 1.0] {
            let row = phase.floor() + dr;
            let off = 0.5 * modulo(row, 2.0);
            let col = (across - off).round_ties_even();
            let dy = (phase - (row + 0.5)) * pitch;
            for dc in [-1.0, 0.0, 1.0] {
                let dx = (across - off - (col + dc)) * wc;
                let d = dy.hypot(dx * 0.8);
                if d < near {
                    (next, near, bx, by) = (near, d, dx, dy);
                } else if d < next {
                    next = d;
                }
            }
        }
        let edge = 1.0 - smoothstep(0.0, cfg.pick(0.1, 0.22), next - near);
        let ry = (by / pitch).clamp(-0.6, 0.6) * if self.free_low { 1.0 } else { -1.0 }; // -0.5 at the free edge
        let dome = (1.0 - (bx / (0.62 * wc)).powi(2)).clamp(0.0, 1.0);
        let keel = self.keel * (-(bx / cfg.pick(0.06, 0.12)).powi(2)).exp() * (0.6 - ry);
        let h = self.amp * (0.3 + 0.7 * (0.5 - ry)) * (0.6 + 0.4 * dome) + keel;
        -(h * (1.0 - edge) - 0.5 * self.amp)
    }
}

/// Small overlapping scales, each a cell: how far they move the surface in.
struct Imbricate {
    cells: Cells,
    amp: f64,
    tilt: f64,
}

impl Imbricate {
    fn at(&self, p: V3) -> f64 {
        let (gap, off) = self.cells.at(p);
        let sp = self.cells.size;
        let edge = 1.0 - smoothstep(0.0, 0.2 * sp, gap);
        let dome = (1.0 - (off.len() / (0.62 * sp)).powi(2)).clamp(0.0, 1.0);
        let flow = v(0.0, 0.4, -1.0).unit();
        -self.amp * (0.4 + 0.6 * dome) * (1.0 - edge) + self.amp * 0.25 * edge - self.tilt * off.dot(flow) / sp
    }
}

/// Where the kinds of scales of the skin go.
struct Regions<'a> {
    /// Broad belly scutes in rows; values: pitch, half angle, start and end along the line.
    vent: BodyLine<7>,
    /// Keeled scales in rows down the back and tail; values: pitch, half angle.
    dors: &'a BodyLine<5>,
    /// Fine granules on head, hands and feet.
    fine: Vec<Cap>,
    /// Small scales on the limbs, but not on the trunk.
    limb: Vec<Cap>,
    trunk: Cap,
    /// Flat plates on the snout and brow.
    snout: Cap,
}

/// Scales graded by region, with medium ones wherever no other kind is. `body` and `head`: origin and axes of the trunk
/// and of the head.
fn kobold_skin(cfg: &Cfg, f: &mut Field, g: &Regions, body: (V3, M3), head: (V3, M3), seed: u64) {
    let band = 0.36;
    let to_body = |p: V3| body.1.inv(p - body.0);
    let to_head = |p: V3| head.1.inv(p - head.0);
    let fine = |p: V3| capsule_w(p, &g.fine);
    let limb = |p: V3| capsule_w(p, &g.limb) * (1.0 - capsule_w(p, &[g.trunk]));
    let plate = |p: V3| {
        let q = to_head(p);
        capsule_w(p, &[g.snout]) * smoothstep(-0.1, 0.3, q[2] + 0.08 * q[1]) * smoothstep(1.0, 0.5, q[1])
    };
    // boxes round the points where each kind is looked up, which place its cells
    let boxes = f.near_surface(band).into_par_iter().map(|p| {
        let (wf, wp, wl, q) = (fine(p), plate(p), limb(p), to_body(p));
        let one = |used: bool, q: V3| if used { (q, q) } else { (V3::splat(f64::INFINITY), V3::splat(f64::NEG_INFINITY)) };
        [one(wf < 0.99 && wl < 0.99, q), one(wl > 0.01, q), one(wf > 0.01, q), one(wp > 0.01, to_head(p))]
    });
    let none = || [(V3::splat(f64::INFINITY), V3::splat(f64::NEG_INFINITY)); 4];
    let [medium, small, grain, plates] = boxes.reduce(none, |a, b| std::array::from_fn(|i| (a[i].0.min(b[i].0), a[i].1.max(b[i].1))));
    let [sg, sl, sm, sp] = cfg.choose([0.28, 0.36, 0.44, 0.62], [0.62, 0.7, 0.78, 0.9]);
    let medium = Imbricate { cells: Cells::new(medium, sm, 0.4, seed + 1), amp: 0.05, tilt: 0.045 };
    let small = Imbricate { cells: Cells::new(small, sl, 0.45, seed + 5), amp: 0.035, tilt: 0.03 };
    let grain = Imbricate { cells: Cells::new(grain, sg, 0.45, seed + 2), amp: 0.03, tilt: 0.012 };
    let plates = Cells::new(plates, sp, 0.3, seed + 4);
    let belly = Scales { width: 1.75, amp: cfg.pick(0.08, 0.09), free_low: true, keel: 0.0, narrow: 0.16 };
    let back = Scales { width: 1.0, amp: cfg.pick(0.06, 0.08), free_low: false, keel: cfg.pick(0.04, 0.0), narrow: 0.05 };
    f.ripple(band, |p| {
        let (wf, wp, wl, q) = (fine(p), plate(p), limb(p), to_body(p));
        let a = g.vent.along(p);
        let [.., pitch, half, start, end] = g.vent.rows[a.i];
        let ends = smoothstep(start - 0.3, start + 0.2, a.s) * smoothstep(end + 0.25, end - 0.35, a.s);
        let wv = smoothstep(half + 0.22, half - 0.12, a.angle.abs()) * ends * smoothstep(2.1, 1.7, a.r) * (1.0 - wl);
        let b = g.dors.along(p);
        let [.., pitch_d, half_d] = g.dors.rows[b.i];
        let near = smoothstep(half_d + 0.25, half_d - 0.15, b.angle.abs()) * smoothstep(2.0, 1.6, b.r);
        let wd = near * (1.0 - wl) * (1.0 - wv.max(wp)) * smoothstep(0.1, 0.5, b.s);
        let wv = wv * (1.0 - wp);
        let small_w = wl.min(1.0 - wf);
        let mut d = 0.0;
        if wf > 0.01 {
            d += grain.at(q) * wf;
        }
        if wl > 0.01 {
            d += small.at(q) * small_w;
        }
        if wf < 0.99 && wl < 0.99 {
            d += medium.at(q) * (1.0 - wf - small_w).clamp(0.0, 1.0);
        }
        if wv > 0.01 {
            d += (belly.at(cfg, g.vent.rows_to(a.s), a.angle * a.r.max(0.3), pitch) - d) * wv;
        }
        if wd > 0.01 {
            d += (back.at(cfg, g.dors.rows_to(b.s), b.angle * b.r.max(0.3), pitch_d) - d) * wd;
        }
        if wp > 0.01 {
            let edge = 1.0 - smoothstep(0.0, 0.16 * sp, plates.at(to_head(p)).0);
            d += (-0.05 * (1.0 - edge) + 0.06 * edge - d) * wp;
        }
        d
    });
}

/// Small recurved spines along the dorsal midline from s0 to s1 on the BodyLine `dors`: tallest over
/// the shoulders, shrinking down the back and along the tail, each laterally flattened, standing out
/// along the surface normal and raked back. FDM: low rounded keels. Each spine's foot is found on a copy of
/// the bare body: on `f` it can land on the spine before it, and the row then climbs off the tail (#1310).
fn dorsal_spines(cfg: &Cfg, f: &mut Field, dors: &BodyLine<5>, s0: f64, s1: f64, seed: u64) {
    let body = Field { d: f.d.clone(), ..*f };
    let mut rng = Rng::new(seed + 11);
    let mut s = s0;
    let mut j = 0;
    while s < s1 {
        let u = (s - s0) / (s1 - s0);
        let hh = interp(u, &[0.0, 0.12, 0.3, 0.5, 0.75, 1.0], &[0.3, 0.5, 0.5, 0.38, 0.26, 0.18]) * (1.0 + 0.12 * (j as f64 * 2.3).sin());
        let i = dors.s.partition_point(|x| *x < s).min(dors.s.len() - 1);
        let (p, M3([tg, _, ow])) = (dors.point(i), dors.axes[i]);
        if let Some(q) = body.surface_point(p, ow, 3.5) {
            let nq = body.normal(q);
            let ow = (nq - tg * nq.dot(tg)).unit();
            if cfg.fdm {
                f.add(Ellipsoid(q - ow * 0.08, v(0.48, 0.34 + 0.4 * hh, 0.58), M3([ow.cross(tg), ow, tg])), 0.15);
            } else {
                let rake = 0.9 + 0.25 * rng.uniform(-1.0, 1.0);
                let ln = hh + 0.22;
                let mid = q + ow * ln * 0.55 + tg * ln * 0.2;
                let tip = mid + (ow * 0.8 + tg * rake).unit() * ln * 0.5;
                let base = 0.34 + 0.14 * hh;
                let ms = M3([ow.cross(tg), ow, tg]);
                // a laterally flattened root keel (thin across the back, long along it), then a tapering spine
                f.add(Ellipsoid(q + ow * 0.05, v(base * 1.05, ln * 0.3, base * 1.8), ms), 0.12);
                f.add(Cone(q - ow * 0.15, mid, base, base * 0.7), 0.08); // recurved: up off the back, then raked aft
                f.add(Cone(mid, tip, base * 0.7, cfg.tip(0.17)), 0.04);
            }
        }
        j += 1;
        s += 0.5 + 0.6 * hh;
    }
}

/// Unit vector from the middle of a-b toward the joint j (the outside of the bend at j).
fn bend_out(a: V3, j: V3, b: V3, fallback: V3) -> V3 {
    let vv = j - (a + b) * 0.5;
    if vv.len() > 0.05 {
        vv.unit()
    } else {
        fallback.unit()
    }
}

/// Crouched digitigrade leg of swept muscle sections: a heavy thigh (quadriceps forward, a lateral
/// vastus bulge, hamstrings behind) to a forward knee with a kneecap, a shin with the calf belly high
/// behind it thinning to a tendon that runs down to the heel of the hock, a slim metatarsus, and a foot
/// of three knuckled, padded, clawed toes and a dewclaw. Returns (body, claws).
fn leg_ops(cfg: &Cfg, [hip, knee, hock, ball]: [V3; 4], fwd: V3, ground: f64) -> (Vec<Op>, Vec<Op>) {
    let fk = bend_out(hip, knee, hock, v(0.0, -1.0, 0.0)); // front of the knee
    let bh = bend_out(knee, hock, ball, v(0.0, 1.0, 0.0)); // back of the heel
    let fw = v(fwd[0], fwd[1], 0.0).unit();
    let sx = if hip[0] >= 0.0 { 1.0 } else { -1.0 };
    let rm = cfg.pick(0.3, 0.42);
    let (th, sh) = (knee - hip, hock - knee);
    let mut ops = vec![
        add(
            MuscleSeg::new(
                hip,
                knee,
                fk,
                &[[0.0, 0.92, 0.95, 0.0], [0.28, 0.97, 1.08, 0.1], [0.6, 0.8, 0.88, 0.12], [0.88, 0.56, 0.58, 0.04], [1.0, 0.5, 0.5, 0.0]],
                rm,
            ),
            0.3,
        ),
        add(
            MuscleSeg::new(
                knee,
                hock,
                fk,
                &[[0.0, 0.5, 0.5, 0.0], [0.2, 0.52, 0.64, -0.17], [0.46, 0.4, 0.48, -0.13], [0.76, 0.27, 0.32, -0.03], [1.0, 0.3, 0.34, 0.0]],
                rm,
            ),
            0.22,
        ),
        add(
            MuscleSeg::new(hock, ball, fw, &[[0.0, 0.33, 0.36, 0.0], [0.35, 0.27, 0.3, 0.0], [0.8, 0.26, 0.28, 0.0], [1.0, 0.33, 0.3, 0.0]], rm),
            0.18,
        ),
    ];
    let lat = v(sx, 0.0, 0.0).perp(th.unit());
    // vastus
    ops.push(add(Ellipsoid(hip.lerp(knee, 0.55) + lat * 0.42 + fk * 0.15, v(0.4, 0.5, 0.95), basis(th, lat)), 0.25));
    ops.push(add(Ellipsoid(hip.lerp(knee, 0.38) - fk * 0.4, v(0.62, 0.5, 1.0), basis(th, -fk)), 0.3)); // hamstrings
    ops.push(add(Ellipsoid(knee + fk.perp(th.unit()) * 0.36, v(0.36, 0.25, 0.32), basis(th, fk)), 0.12)); // kneecap
                                                                                                          // behind the shin
    let cb = (-fk).perp(sh.unit());
    // heel tendon
    ops.push(add(Cone(knee.lerp(hock, 0.42) + cb * 0.34, hock + bh * 0.3 + v(0.0, 0.0, 0.04), cfg.pick(0.2, 0.36), cfg.pick(0.16, 0.32)), 0.12));
    ops.push(add(Sphere(hock + bh * 0.14, 0.36), 0.12)); // heel of the hock
    let sd = fw.cross(UP);
    let mut claws = Vec::new();
    let b0 = v(ball[0], ball[1], ground + 0.4);
    ops.push(add(Ellipsoid(b0 + fw * 0.1, v(0.6, 0.6, 0.38), basis(UP, fw)), 0.2)); // ball of the foot
    for x in [-0.6, 0.0, 0.6_f64] {
        let dv = (fw + sd * x * 0.55).unit();
        let ln = 1.35 - 0.3 * x.abs() / 0.6;
        let k1 = b0 + sd * x * 0.35 + dv * ln * 0.5 + v(0.0, 0.0, 0.06);
        let tip = b0 + sd * x * 0.35 + dv * ln + v(0.0, 0.0, -0.1);
        let r = cfg.r_feature(0.29);
        ops.push(add(Cone(b0 + sd * x * 0.25, k1, 0.34, r), 0.12));
        ops.push(add(Sphere(k1, r * 1.12), 0.06)); // toe knuckle
        ops.push(add(Cone(k1, tip, r, r * 0.9), 0.06));
        // toe pad
        ops.push(add(Ellipsoid(k1.lerp(tip, 0.5) + v(0.0, 0.0, -0.18), v(0.23, 0.3, 0.15), basis(UP, dv)), 0.05));
        claws.push(add(Cone(tip + dv * 0.02 + v(0.0, 0.0, 0.12), tip + dv * 0.5 + v(0.0, 0.0, -0.24), cfg.r_feature(0.21), cfg.tip(0.05)), 0.04));
    }
    let dw = hock + (ball - hock) * 0.72 - fw * 0.3; // dewclaw on the back of the metatarsus
    claws.push(add(Cone(dw + fw * 0.1, dw - fw * 0.5 + v(0.0, 0.0, -0.25), cfg.r_feature(0.24), cfg.tip(0.06)), 0.1));
    (ops, claws)
}

/// Wiry arm of swept muscle sections: a deltoid cap, biceps forward and triceps behind the upper arm,
/// a point of elbow, and a forearm thick with flexors below the elbow tapering to a slim wrist.
fn arm_ops(cfg: &Cfg, [sh, el, wr]: [V3; 3]) -> Vec<Op> {
    let eo = bend_out(sh, el, wr, v(0.0, 1.0, 0.0)); // back of the elbow
    let fr = -eo;
    let rm = cfg.pick(0.3, 0.42);
    let (ua, fa) = (el - sh, wr - el);
    vec![
        add(
            MuscleSeg::new(
                sh,
                el,
                fr,
                &[[0.0, 0.56, 0.58, 0.0], [0.2, 0.58, 0.58, 0.0], [0.5, 0.42, 0.5, 0.08], [0.82, 0.32, 0.36, 0.0], [1.0, 0.33, 0.33, -0.04]],
                rm,
            ),
            0.25,
        ),
        add(
            MuscleSeg::new(
                el,
                wr,
                fr,
                &[[0.0, 0.34, 0.34, -0.03], [0.2, 0.44, 0.38, 0.03], [0.55, 0.31, 0.28, 0.0], [0.88, 0.23, 0.22, 0.0], [1.0, 0.25, 0.23, 0.0]],
                rm,
            ),
            0.2,
        ),
        add(Ellipsoid(sh + ua.unit() * 0.28, v(0.64, 0.58, 0.72), basis(ua, v(0.0, -1.0, 0.0))), 0.25), // deltoid
        add(Ellipsoid(sh.lerp(el, 0.5) + eo.perp(ua.unit()) * 0.2, v(0.34, 0.28, 0.66), basis(ua, eo)), 0.2), // triceps
        add(Sphere(el + eo * 0.1, 0.27), 0.12),                                                         // point of the elbow
        add(Ellipsoid(el.lerp(wr, 0.25) + fr.perp(fa.unit()) * 0.08, v(0.3, 0.26, 0.6), basis(fa, fr)), 0.18), // flexors
    ]
}

/// Three-fingered clawed hand closed round a haft of radius rh at c, back of the hand toward `out`:
/// each finger runs from a knuckle over three phalanges right round the haft and ends in a hooked claw
/// pressed along the far side; the thumb wraps the other way over the index finger with its own claw.
/// `hand` (+1 / -1) mirrors the wrap.
pub fn wrap_grip(cfg: &Cfg, f: &mut Field, c: V3, axis: V3, out: V3, rh: f64, s: f64, hand: f64) {
    let (u, vv, w) = frame(axis, out);
    let u = u * hand;
    let rf = |r: f64| cfg.pick(r.max(0.3), r.max(0.5));
    let rfin = rf(0.22 * s);
    let rr = rh + rfin * 0.8;
    let p = |a: f64, z: f64, rad: f64| c + w * z + (u * a.cos() + vv * a.sin()) * rad;
    // back of the hand
    f.add(Ellipsoid(c + vv * (rh + 0.4 * s) - u * 0.1 * s, v(0.66, 0.42, 0.95) * s, M3([u, vv, w])), 0.2 * s);
    for kf in 0..3 {
        let z = (0.6 - 0.6 * (kf as f64)) * s;
        let sc = 1.0 - 0.07 * (kf as f64);
        let kn = p(f64::to_radians(72.0), z, rr + 0.14 * s);
        f.add(Sphere(kn, rf(0.25 * s)), 0.08); // knuckle
        let angs = [72.0, 12.0, -52.0 * sc, -112.0 * sc].map(f64::to_radians);
        let rads = [rf(0.24 * s), rf(0.22 * s), rf(0.2 * s), rf(0.18 * s)];
        let mut prev = kn;
        for (j, a) in angs[1..].iter().copied().enumerate() {
            let q = p(a, z - 0.05 * s * ((j + 1) as f64), rr);
            f.add(Cone(prev, q, rads[j], rads[j + 1]), 0.05);
            f.add(Sphere(q, rads[j + 1] * 1.07), 0.03);
            prev = q;
        }
        let a = angs[3];
        let tg = u * a.sin() - vv * a.cos(); // onward round the haft
        let rad_ = u * a.cos() + vv * a.sin();
        f.add(Cone(prev, prev + tg * 0.5 * s - rad_ * 0.1 * s, cfg.r_feature(0.17 * s), cfg.tip(0.05)), 0.03);
        // claw
    }
    let th = [(160.0, 0.45, 0.12), (205.0, 0.8, 0.02), (250.0, 0.95, 0.0)].map(|(a, z, dz): (f64, f64, f64)| p(a.to_radians(), z * s, rr + dz));
    f.add(Cone(th[0], th[1], rf(0.26 * s), rf(0.22 * s)), 0.08); // thumb
    f.add(Sphere(th[1], rf(0.22 * s)), 0.03);
    f.add(Cone(th[1], th[2], rf(0.22 * s), rf(0.19 * s)), 0.04);
    let a = f64::to_radians(250.0);
    let tg = u * -a.sin() + vv * a.cos();
    f.add(Cone(th[2], th[2] + tg * 0.42 * s + w * 0.05, cfg.r_feature(0.16 * s), cfg.tip(0.05)), 0.03);
}

/// Raised, alert hand at the wrist wr: a palm, three splayed fingers of three knuckled phalanges
/// curling toward the palm, an opposed thumb, and a hooked claw on each.
pub fn alert_claw(cfg: &Cfg, f: &mut Field, wr: V3, fwd: V3, palm: V3, s: f64, curl: f64, spread: f64) {
    let fw = fwd.unit();
    let pn = (palm - fw * palm.dot(fw)).unit();
    let sd = pn.cross(fw);
    let c = wr + fw * 0.45 * s;
    f.add(Ellipsoid(c, v(0.62, 0.32, 0.55) * s, M3([sd, pn, fw])), 0.18); // palm
    let rf = |r: f64| cfg.pick(cfg.r_feature(r), r.max(0.68));
    for x in [-0.42, 0.0, 0.42_f64] {
        let mut d = (fw + sd * x * 0.75 * spread).unit();
        let mut p = c + sd * x * s + fw * 0.4 * s;
        f.add(Sphere(p - pn * 0.08 * s, rf(0.23 * s)), 0.08); // knuckle
        let lens = v(0.55, 0.42, 0.32) * s * (1.0 - 0.12 * x.abs());
        let rads = [rf(0.21 * s), rf(0.19 * s), rf(0.17 * s), rf(0.15 * s)];
        for k_ in 0..3 {
            let ang = curl * (0.55 + 0.35 * (k_ as f64));
            d = (d * ang.cos() + pn * ang.sin()).unit();
            let q = p + d * lens[k_];
            f.add(Cone(p, q, rads[k_], rads[k_ + 1]), 0.05);
            if k_ < 2 {
                f.add(Sphere(q, rads[k_ + 1] * 1.08), 0.03);
            }
            p = q;
        }
        let cd = (d + pn * 0.6).unit();
        f.add(Cone(p - d * 0.05, p + cd * 0.42 * s, rf(0.15), cfg.tip(0.05)), 0.03);
        // claw
    }
    let t0 = c - sd * 0.5 * s - fw * 0.15 * s;
    let t1 = t0 - sd * 0.3 * s + fw * 0.45 * s + pn * 0.3 * s;
    let t2 = t1 + fw * 0.3 * s + pn * 0.25 * s + sd * 0.1 * s;
    f.add(Cone(t0, t1, rf(0.24 * s), rf(0.2 * s)), 0.08); // thumb
    f.add(Cone(t1, t2, rf(0.2 * s), rf(0.17 * s)), 0.04);
    f.add(Cone(t2, t2 + (t2 - t1 + pn * 0.5).unit() * 0.35 * s, rf(0.14), cfg.tip(0.05)), 0.03);
}

/// Rope belt and a ragged front flap (the tail fills the space behind).
/// drop scales the length of the front flap.
pub fn loincloth(cfg: &Cfg, f: &mut Field, z_belt: f64, seed: u64, cy: f64, drop: f64) {
    let mut belt = Vec::new();
    for a in linspace(0.0, 360.0, 25).map(f64::to_radians) {
        let d = v(a.cos(), a.sin(), 0.0);
        let hit = f.surface_point(v(0.0, cy, z_belt), d, 4.0);
        // not out along the tail
        if let Some(p) = hit.filter(|p| p[0].hypot(p[1] - cy) < 2.0) {
            belt.push(p - d * 0.02);
        }
    }
    // a twisted rope's strands would fall under the FDM minimum: a plain cord instead
    if cfg.fdm {
        biped::tube(f, &belt, &vec![0.55; belt.len()], 0.06, false);
    } else {
        f.apply_each(&biped::rope_ops(&belt, 0.36, 3.0));
    }
    let th = cfg.pick(0.72, 1.05);
    let yf = cy - 1.3 - 0.35;
    let edge = |x: [f64; 3], drop1: f64| [v(x[0], yf, z_belt), v(x[1], yf - 0.25, z_belt - 1.6 * drop), v(x[2], yf - 0.2, z_belt - drop1 * drop)];
    let (a, b) = (edge([-0.95, -0.9, -0.8], 3.0), edge([0.95, 0.95, 0.85], 2.7));
    f.apply_each(&membrane::membrane_ops(membrane::polyline(&a), membrane::polyline(&b), th, (10, 6), 0.12, 0.25, v(0.0, -1.0, 0.0), 0.04));
    // tears in the hem
    for x in Rng::new(seed).uniforms(-0.6, 0.6, 2) {
        f.sub(Ellipsoid(a[2].lerp(b[2], 0.5) + v(x, 0.0, -0.1), v(0.18, 0.8, 0.45), M3::ID), 0.05);
    }
}

/// Thin cord round the base of a neck (centre c, neck axis `axis`, `fwd` the throat side), sagging
/// over the throat, strung with hooked teeth or claws and a small bead at the front.
pub fn tooth_necklace(cfg: &Cfg, f: &mut Field, c: V3, axis: V3, fwd: V3, n_teeth: usize, seed: u64) {
    let ax = axis.unit();
    let fw = (fwd - ax * fwd.dot(ax)).unit();
    let sd = ax.cross(fw);
    let mut rays = Vec::new();
    for a in linspace(0.0, 340.0, 18).map(f64::to_radians) {
        let dv = fw * a.cos() + sd * a.sin();
        rays.push((c - ax * 0.45 * a.cos().max(0.0).powi(2), dv));
    }
    let pts = biped::rays_points(f, &rays, 0.06, 4.0);
    if pts.len() < 6 {
        return;
    }
    let cord: Vec<V3> = pts.iter().chain(&pts[..1]).map(|p| p.0).collect();
    biped::tube(f, &cord, &vec![cfg.r_feature(0.14); cord.len()], 0.04, false);
    let mut front = pts;
    front.sort_by(|a, b| (b.0 - c).dot(fw).total_cmp(&(a.0 - c).dot(fw)));
    front.truncate(n_teeth);
    front.sort_by(|a, b| (a.0 - c).dot(sd).total_cmp(&(b.0 - c).dot(sd)));
    let mut rng = Rng::new(seed + 3);
    for (j, (mut p, nv)) in front.into_iter().enumerate() {
        if j == n_teeth / 2 {
            f.add(Ellipsoid(p + nv * 0.2, v(0.3, 0.3, 0.26), basis(nv, UP)), 0.05); // bead
            p = p + v(0.0, 0.0, -0.35);
        }
        let down = (v(0.0, 0.0, -1.0) + nv * 0.35).unit();
        let ln = 0.62 + 0.18 * ((j % 2) as f64) + 0.1 * rng.unit();
        let tip = p + down * ln + nv * 0.25;
        // fang: a real taper from a thick root to a point, hooked a little outward at the tip (a near-constant
        // radius read as a fringe of sausages round the throat)
        let (r0, r1) = (cfg.pick(0.38, 0.55), cfg.pick(0.28, 0.45));
        let mid = p + nv * 0.12 + (tip - p - nv * 0.12) * 0.55;
        f.add(Cone(p + nv * 0.12, mid, r0, (r0 + r1) * 0.55), 0.05);
        f.add(Cone(mid, tip + nv * 0.12, (r0 + r1) * 0.55, r1), 0.03);
    }
}

/// Spear from the butt B to the mouth of the socket at T (the head continues along B->T): a crooked,
/// hand-hafted shaft with wavy grain grooves, knots and a scuffed butt; a forged iron head with a
/// leaf blade, a raised midrib, edge nicks and forge pits; a conical socket with a rolled mouth, a
/// nail and a split seam; rawhide lashing below the socket and a bone fetish on a cord.
pub fn forged_spear(cfg: &Cfg, f: &mut Field, b: V3, tt: V3, seed: u64) {
    let blade = 4.3;
    let d = (tt - b).unit();
    let ls = (tt - b).len();
    let s1 = (if d[2].abs() < 0.95 { d.cross(UP) } else { d.cross(v(1.0, 0.0, 0.0)) }).unit();
    let s2 = d.cross(s1);
    let rh = cfg.r_haft(0.42);
    let mut rng = Rng::new(seed);
    // crooked shaft: two gentle bends and a kink where a branch was trimmed, ends on the B-T line
    let bend = |t: f64| s1 * (0.16 * (PI * t).sin() + 0.07 * (3.1 * PI * t).sin()) + s2 * 0.1 * (2.0 * PI * t).sin();
    let ctr = |t: f64| b + d * ls * t + bend(t);
    let rad = |t: f64| rh * (1.08 - 0.12 * t);
    let ts: Vec<f64> = linspace(0.0, 1.0, 15).collect();
    let (shaft, radii): (Vec<V3>, Vec<f64>) = ts.iter().map(|&t| (ctr(t), rad(t))).unzip();
    biped::tube(f, &shaft, &radii, 0.05, false);
    f.add(Sphere(ctr(0.0) + d * 0.1, rh * 1.05), 0.05); // rounded, scuffed butt
    let knots = [(0.16, 0.6_f64), (0.37, 2.7), (0.6, 4.4), (0.71, 1.3)];
    // knots where twigs were trimmed off
    for (t, a) in knots {
        let o = s1 * a.cos() + s2 * a.sin();
        f.add(Ellipsoid(ctr(t) + o * rad(t) * 0.7, v(0.2, 0.2, 0.36), basis(d, o)), 0.08);
        if !cfg.fdm {
            f.sub(Sphere(ctr(t) + o * (rad(t) + 0.2), 0.12), 0.03);
        }
    }
    // wood grain: shallow wavy grooves along the shaft, swirling round the knots
    if !cfg.fdm {
        let n_g = 7;
        for g in 0..n_g {
            let a0 = 2.0 * PI * (g as f64) / n_g as f64 + rng.uniform(-0.15, 0.15);
            let mut pts = Vec::new();
            for t in linspace(0.03, 0.83, 26) {
                let mut a = a0 + 0.18 * (t * 11.0 + g as f64 * 1.9).sin();
                for (kt, ka) in knots {
                    let da = modulo(a - ka + PI, 2.0 * PI) - PI;
                    a += 0.5 * (-((t - kt) / 0.03).powi(2)).exp() * (-(da / 0.6).powi(2)).exp() * (if da >= 0.0 { 1.0 } else { -1.0 });
                }
                pts.push(ctr(t) + (s1 * a.cos() + s2 * a.sin()) * (rad(t) + 0.025));
            }
            for (p0, p1) in pts.windows(2).map(|w| (w[0], w[1])) {
                f.sub(rod(p0, p1, 0.045), 0.015);
            }
        }
    }
    // socket: a cone over the shaft end, a rolled mouth, a nail through it, a seam up one side
    let tc = ctr(1.0);
    let so = tc - d * 1.3;
    f.add(Cone(so, tc + d * 0.6, rh + 0.14, rh * 0.72), 0.05);
    f.add(rod(so - d * 0.06, so + d * 0.1, rh + 0.22), 0.03); // rolled mouth
    f.add(Sphere(so + d * 0.55 + s1 * (rh + 0.12), cfg.pick(0.17, 0.3)), 0.03); // nail head
    f.add(Sphere(so + d * 0.55 - s1 * (rh + 0.08), cfg.pick(0.13, 0.26)), 0.03); // clenched point
    if !cfg.fdm {
        f.sub(rod(so + d * 0.15 + s2 * (rh + 0.12), tc + d * 0.3 + s2 * (rh * 0.75 + 0.02), 0.04), 0.01);
        // seam
    }
    // leaf blade with a raised midrib
    let nn = (s2 + s1 * 0.9).unit(); // blade faces turned 45 degrees off the figure, so it reads from front and side
    let sw = nn.cross(d);
    let t_b = cfg.pick(0.72, 1.1);
    let h0 = tc + d * 0.35;
    // leaf outline resampled finely: with 8 samples the round ends of the Blade segments scalloped the edge
    let us: Vec<f64> = linspace(0.0, 1.0, 25).collect();
    let marks: Vec<f64> = linspace(0.0, 1.0, 8).collect();
    let hw: Vec<f64> = us.iter().map(|&u| interp(u, &marks, &[0.36, 0.72, 0.95, 0.92, 0.76, 0.52, 0.26, 0.0])).collect();
    let line: Vec<V3> = us.iter().map(|u| h0 + d * blade * *u).collect();
    let wide: Vec<f64> = hw.iter().map(|w| w.max(cfg.pick(0.0, 0.55))).collect();
    f.add(Blade::rounded(&line, &wide, t_b, nn, cfg.pick(0.2, 0.3)), 0.05);
    f.add(Cone(h0, h0 + d * blade * 0.88, cfg.pick(0.3, 0.6), cfg.pick(0.12, 0.5)), 0.05); // midrib
    if !cfg.fdm {
        // hammer-scale: two shallow, broad flats beaten into each face (pits read as holes)
        for _ in 0..2 {
            for sg in [-1.0, 1.0] {
                let u = rng.uniform(0.2, 0.6);
                let x = rng.uniform(-0.3, 0.3) * (1.0 - u * 0.6);
                f.sub(Ellipsoid(h0 + d * blade * u + sw * x + nn * sg * (t_b * 0.5 + 0.5), v(0.45, 0.35, 0.53), M3([sw, d, nn])), 0.04);
            }
        }
        // edge nicks: notches through the edge
        for (u, sg) in [(0.32, 1.0), (0.55, -1.0)] {
            let w_ = interp(u, &us, &hw);
            f.sub(Ellipsoid(h0 + d * blade * u + sw * sg * (w_ + 0.02), v(0.14, 0.18, 1.0), M3([sw, d, nn])), 0.02);
        }
    }
    // rawhide lashing: a tight helical wrap below the socket, its loose end hanging with a fetish
    let (l0, l1) = (so - d * 1.5, so - d * 0.05);
    let rl = cfg.pick(0.17, 0.5);
    let turns = cfg.pick(4.5, 2.5);
    let mut hel = Vec::new();
    for t in linspace(0.0, 1.0, (turns * 12.0) as usize + 1) {
        let a = 2.0 * PI * turns * t;
        hel.push(l0.lerp(l1, t) + (s1 * a.cos() + s2 * a.sin()) * (rad(0.9) + rl * 0.35));
    }
    biped::tube(f, &hel, &vec![rl; hel.len()], 0.04, false);
    let a0 = hel[0] + s2 * 0.05;
    let a1 = a0 + v(0.0, 0.0, -0.8) + s2 * 0.3;
    biped::tube(f, &[a0, a1], &[cfg.r_feature(0.13); 2], 0.03, false);
    let b1 = a1 + v(0.0, 0.0, -0.7) + s2 * 0.08;
    f.add(rod(a1, b1, cfg.r_feature(0.2)), 0.04); // a small bone
    for q in [a1, b1] {
        f.add(Sphere(q, cfg.r_feature(0.26)), 0.04);
    }
}

/// Crude dagger with its grip centre at c and its blade along +axis: a rough leaf blade with notches
/// in the edge, a bar guard and a cord-wrapped grip with a knob pommel.
pub fn crude_dagger(cfg: &Cfg, f: &mut Field, c: V3, axis: V3, flat: V3, blade: f64, seed: u64) {
    let ax = axis.unit();
    let nn = (flat - ax * flat.dot(ax)).unit();
    let wd = nn.cross(ax);
    let rh = cfg.r_haft(0.4);
    let g0 = c + ax * 0.85;
    f.add(rod(c - ax * 0.85, g0, rh), 0.0);
    for i in 0..5 {
        let p = c - ax * 0.7 + ax * 0.3 * (i as f64);
        f.add(rod(p, p + ax * 0.15, rh + 0.09), 0.03);
    }
    f.add(Sphere(c - ax * 1.05, 0.42), 0.06);
    f.add(rod(g0 - wd * 0.75, g0 + wd * 0.75, cfg.r_feature(0.28)), 0.05); // bar guard
    let t = cfg.pick(0.62, 1.15);
    let ts: Vec<f64> = linspace(0.0, 1.0, 6).collect();
    let pts: Vec<V3> = ts.iter().map(|&u| g0 + ax * (0.1 + blade * u) + wd * 0.12 * (PI * u).sin()).collect();
    let mut hw: Vec<f64> = ts.iter().map(|&u| (0.4 - 0.05 * u + 0.08 * (PI * u).sin()).max(cfg.pick(0.0, 0.55))).collect();
    hw[5] = 0.0;
    f.add(Blade::new(&pts, &hw, t, nn), 0.04);
    let mut rng = Rng::new(seed);
    // notches in the edge
    for u in rng.uniforms(0.25, 0.75, 2) {
        let sg = rng.choice(&[-1.0, 1.0]);
        f.sub(Sphere(g0 + ax * (0.1 + blade * u) + wd * sg * 0.55, 0.2), 0.03);
    }
    f.add(Cone(g0 + ax * 0.2, g0 + ax * blade * 0.7, 0.38 * t + 0.05, 0.3 * t), 0.03);
    // thick spine
}

/// Strip of hide wound round the forearm.
pub fn wrist_wrap(cfg: &Cfg, f: &mut Field, elbow: V3, wrist: V3) {
    let ax = (wrist - elbow).unit();
    let u = ax.cross(v(0.2, 0.3, 1.0)).unit();
    let w = ax.cross(u);
    let c = elbow.lerp(wrist, 0.55);
    let rays: Vec<(V3, V3)> = (0..12).map(|i| f64::to_radians(30.0 * i as f64)).map(|a| (c, u * a.cos() + w * a.sin())).collect();
    let points = biped::rays_points(f, &rays, 0.0, 1.2);
    biped::strap(cfg, f, &points, 0.5, 0.22, 0.08, true, 0, 0.28);
}

/// What a kobold stands on.
pub struct Footing {
    /// Height of the soles over the base top, for one on a rock that `gear` builds.
    pub height: f64,
    pub base: Style,
    /// Voxel size.
    pub vox: f64,
}

/// A kobold on its base: body, skin and head; `gear` adds weapons and clothing.
pub fn build_figure(cfg: &Cfg, stance: &Stance, seed: u64, gear: impl Fn(&mut Field, &Body)) -> Result<Built> {
    build_on(cfg, stance, &Footing { height: 0.0, base: Style::Earth, vox: 0.07 }, seed, gear)
}

/// `build_figure` on something else than level ground.
pub fn build_on(cfg: &Cfg, stance: &Stance, on: &Footing, seed: u64, gear: impl Fn(&mut Field, &Body)) -> Result<Built> {
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(on.vox);
    let g = hh + 0.05 + on.height;
    let up = |q: V3| q + UP * hh;
    let mut ops = Vec::new();
    let lean = rot(stance.lean, 0.0, 0.0);
    let pc = up(stance.pelvis);
    let tor = |q: V3| pc + lean * v(q[0], q[1], q[2] * TRUNK);
    // torso: pelvis, a pinched waist, a narrow, deep ribcage with a keeled sternum, a hunched upper back
    ops.extend([
        add(Ellipsoid(tor(v(0.0, 0.3, 0.0)), v(1.38, 1.2, 1.15), lean), 0.0),   // pelvis
        add(Ellipsoid(tor(v(0.0, 0.0, 1.5)), v(1.05, 1.0, 1.15), lean), 0.6),   // waist
        add(Ellipsoid(tor(v(0.0, -0.2, 3.15)), v(1.38, 1.42, 1.6), lean), 0.6), // ribcage
        add(Ellipsoid(tor(v(0.0, -1.05, 3.05)), v(0.75, 0.55, 1.25), lean), 0.45), // sternum keel
        add(Ellipsoid(tor(v(0.0, 0.55, 3.85)), v(1.35, 0.95, 1.05), lean), 0.5), // upper back
    ]);
    for sx in [-1.0, 1.0] {
        // pectorals
        ops.push(add(Ellipsoid(tor(v(sx * 0.75, -1.0, 3.8)), v(0.78, 0.42, 0.62), lean * rot(8.0, 0.0, sx * 12.0)), 0.3));
        ops.push(add(Ellipsoid(tor(v(sx * 0.8, 1.05, 3.75)), v(0.62, 0.32, 0.8), lean), 0.3)); // shoulder blades
                                                                                               // oblique
        ops.push(add(Ellipsoid(tor(v(sx * 1.05, 0.1, 0.95)), v(0.36, 0.62, 0.75), lean), 0.4));
        // ribs under the skin of the flank
        for (zz, yy) in [(2.25, -0.25), (2.85, -0.4), (3.45, -0.5)] {
            ops.push(add(Ellipsoid(tor(v(sx * 1.18, yy, zz)), v(0.22, 0.95, 0.2), lean * rot(-28.0, 0.0, 0.0)), 0.22));
        }
    }
    // neck: short, thick and S-curved: up and back off the shoulders, then forward into the skull
    let head_c = up(stance.head);
    let head_r = rot(stance.head_rot[0], stance.head_rot[1], stance.head_rot[2]);
    let neck0 = tor(v(0.0, -0.1, 4.35));
    let neck1 = head_c + head_r * v(0.0, 0.75, -0.6);
    let (nup, nbk) = (lean * UP, lean * v(0.0, 1.0, 0.0));
    let span = (neck1 - neck0).len();
    let neck_pts = spline(&[neck0, neck0 + nup * span * 0.4 + nbk * span * 0.18, neck1 - head_r * v(0.0, -0.55, 0.45) * span * 0.35, neck1], 4);
    let last = neck_pts.len() - 1;
    let nr = |i: usize| 1.1 - 0.28 * (i as f64 / last as f64);
    for i in 0..last {
        ops.push(add(Cone(neck_pts[i], neck_pts[i + 1], nr(i), nr(i + 1)), 0.45));
    }
    // neck muscles from behind the jaw to the collarbone
    for sx in [-1.0, 1.0] {
        ops.push(add(Cone(neck1 + head_r * v(sx * 0.5, 0.1, -0.3), tor(v(sx * 0.5, -0.95, 4.2)), 0.34, 0.4), 0.4));
    }
    // nape muscle
    ops.push(add(Ellipsoid(neck0.lerp(neck1, 0.45) + nbk * 0.5, v(0.75, 0.65, 1.3), basis(neck1 - neck0, nbk)), 0.45));
    let sh = Pair([-1.0, 1.0].map(|sx| tor(v(sx * 1.65, 0.0, 3.95))));
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(sh[sx], 0.58), 0.4));
    }
    ops.extend(skull_ops(cfg, head_c, head_r));
    let mut claws = Vec::new();
    let legs = Pair([-1.0, 1.0].map(|sx| stance.legs[sx].map(up)));
    for sx in [-1.0, 1.0] {
        let (lo, cl) = leg_ops(cfg, legs[sx], stance.feet[sx], g);
        ops.extend(lo);
        claws.extend(cl);
    }
    let arms = Pair([-1.0, 1.0].map(|sx| [sh[sx], up(stance.arms[sx].0), up(stance.arms[sx].1)]));
    for sx in [-1.0, 1.0] {
        ops.extend(arm_ops(cfg, arms[sx]));
    }
    // tail: thick and muscular at the root, tapering steadily to a point, lying along the base
    let mut tail = vec![tor(v(0.0, 1.05, -0.25))];
    tail.extend(stance.tail.iter().map(|q| up(*q)));
    let tail = spline(&tail, 6);
    let n = tail.len();
    let r_tip = cfg.pick(0.34, 0.5);
    let tr = |i: usize| r_tip + (1.25 - r_tip) * (1.0 - i as f64 / (n - 1) as f64).powf(1.15);
    for i in 0..n - 1 {
        ops.push(add(Cone(tail[i], tail[i + 1], tr(i), tr(i + 1)), if i < 4 { 0.45 } else { 0.1 }));
    }
    let hops = horn_ops(cfg, head_c, head_r);
    let ((lo, hi), (hlo, hhi)) = (ops_bounds(&ops), ops_bounds(&hops));
    let (lo, hi) = (lo.min(hlo) - V3::splat(1.5), hi.max(hhi) + V3::splat(1.5));
    let (lo, hi) = (lo.min(v(-r_top, -r_top, lo[2])), hi.max(v(r_top, r_top, hh + stance.top)));
    let floor = if on.height > 0.0 { lo[2].min(hh - 1.0) } else { lo[2] };
    let mut f = Field::new(v(lo[0], lo[1], floor), hi, h);
    f.apply_ops(&ops);
    // graded scales
    let mut fine = vec![(head_c + head_r * v(0.0, 0.6, 0.2), head_c + head_r * v(0.0, -3.3, -0.2), 1.35)];
    fine.extend([-1.0, 1.0].map(|sx| (legs[sx][2] + v(0.0, 0.0, 0.2), legs[sx][3] + v(0.0, -1.2, -0.2), 0.7)));
    fine.extend([-1.0, 1.0].map(|sx| (arms[sx][1].lerp(arms[sx][2], 0.7), arms[sx][2] + (arms[sx][2] - arms[sx][1]).unit() * 1.4, 0.7)));
    fine.push((tail[(n as f64 * 0.8) as usize], tail[n - 1], 0.6));
    let mut limb: Vec<Cap> = [-1.0, 1.0].map(|sx| (legs[sx][0] + v(sx * 0.35, 0.0, 0.0), legs[sx][3], 1.0)).to_vec();
    limb.extend([-1.0, 1.0].map(|sx| (sh[sx].lerp(arms[sx][1], 0.25), arms[sx][2], 0.62)));
    let pv = cfg.choose([0.66, 0.6, 0.44, 0.32, 0.26], [0.85, 0.8, 0.72, 0.66, 0.62]);
    let v_ctrl = [
        tor(v(0.0, 0.15, -0.5)),
        tor(v(0.0, -0.05, 1.5)),
        tor(v(0.0, -0.25, 3.2)),
        neck0,
        neck0.lerp(neck1, 0.55),
        neck1 + head_r * v(0.0, -0.6, -0.35),
        head_c + head_r * v(0.0, -1.6, -0.55),
    ];
    let v_pitch = [pv[0], pv[0], pv[1], pv[2], pv[3], pv[4], pv[4]];
    let v_ang = [1.0, 1.05, 1.0, 0.95, 0.9, 0.95, 0.85];
    let line = |rows: Vec<[f64; 7]>| BodyLine::new(&rows, lean * v(0.0, -1.0, 0.0));
    let row = |i: usize, end: f64| {
        let q = v_ctrl[i];
        [q[0], q[1], q[2], v_pitch[i], v_ang[i], 0.3, end]
    };
    // scutes begin above the crotch and grade into granules under the jaw
    let end = line((0..7).map(|i| row(i, 0.0)).collect()).length() - 0.5;
    let vent = line((0..7).map(|i| row(i, end)).collect());
    let pd = cfg.choose([0.4, 0.5, 0.56, 0.5, 0.38, 0.28], [0.72, 0.78, 0.82, 0.8, 0.72, 0.68]);
    let i_t = [0.0, 0.35, 0.7].map(|t| (n as f64 * t) as usize);
    let mut d_ctrl = vec![
        head_c + head_r * v(0.0, 0.75, 0.35),
        neck1 + head_r * v(0.0, 0.1, 0.1),
        neck0.lerp(neck1, 0.5),
        tor(v(0.0, 0.35, 4.1)),
        tor(v(0.0, 0.45, 2.4)),
        tor(v(0.0, 0.45, 0.6)),
    ];
    d_ctrl.extend([i_t[0], i_t[1], i_t[2], n - 1].map(|i| tail[i]));
    let d_pitch = [pd[0], pd[0], pd[0], pd[1], pd[2], pd[2], pd[3], pd[3], pd[4], pd[5]];
    let d_ang = [0.7, 0.75, 0.85, 0.9, 0.85, 0.85, 1.1, 1.3, 1.35, 1.4];
    let rows: Vec<[f64; 5]> = (0..10).map(|i| [d_ctrl[i][0], d_ctrl[i][1], d_ctrl[i][2], d_pitch[i], d_ang[i]]).collect();
    let dors = BodyLine::new(&rows, head_r * v(0.0, 0.3, 1.0));
    let trunk = (tor(v(0.0, 0.0, -0.3)), tor(v(0.0, -0.2, 4.0)), 1.25);
    let snout = (head_c + head_r * v(0.0, 0.3, 0.75), head_c + head_r * v(0.0, -3.35, 0.05), 0.85);
    kobold_skin(cfg, &mut f, &Regions { vent, dors: &dors, fine, limb, trunk, snout }, (pc, lean), (head_c, head_r), seed);
    skull_details(cfg, &mut f, head_c, head_r);
    f.apply_ops(&hops);
    f.apply_each(&claws);
    // crest: small recurved spines from the nape down the spine and most of the tail, shrinking aft
    let nape = dors.s[dors.nearest(neck1)];
    dorsal_spines(cfg, &mut f, &dors, nape - 0.2, dors.length() * 0.82, seed);
    gear(&mut f, &Body { top: hh, pelvis: pc, lean, sh, arms, neck: (neck0, neck1) });
    f.floor(hh - 0.6);
    let body = f.to_solid()?.translate(0.0, 0.0, -hh).scale(SCALE, SCALE, SCALE).translate(0.0, 0.0, hh);
    let ext = v(head_r.0[0][2], head_r.0[1][2], head_r.0[2][2]).zip(CRANIUM.1, |a, r| a * r).len();
    let head_top = ((head_c + head_r * CRANIUM.0)[2] + ext - hh) * SCALE;
    figure(on_base(cfg, diam, on.base, seed, &[body])?, &[("head_top", head_top)])
}

//! What is laid on the skin of a finished body: cloth panels, seams, welts, veins, relief on one layer of clothing, forged
//! axes and shields (`tailor.py`, `goblin.py`, `orc_warrior.py`; tufts of hair of `folk.py`).
use crate::Cfg;
use crate::geom::{M3, UP, V3, basis, frame, linspace, modulo, v};
use crate::kits::place::Union;
use crate::kits::prims::Disc;
use crate::kits::{biped, garb, limbs};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Prim, Sphere, Tube, add, smin};

/// Grow the surface by t inside `region` (a distance, negative inside), which lies in the box lo..hi.
pub fn shell_panel(f: &mut Field, t: f64, region: impl Fn(V3) -> f64 + Sync, lo: V3, hi: V3, k: f64) {
    feathered_panel(f, |_| t, region, lo, hi, k);
}

/// `shell_panel` with a thickness that depends on the place: a feathered edge instead of a step.
pub fn feathered_panel(f: &mut Field, t: impl Fn(V3) -> f64 + Sync, region: impl Fn(V3) -> f64 + Sync, lo: V3, hi: V3, k: f64) {
    let m = V3::splat(1.5 * k + 2.0 * f.h);
    f.map_box(lo - m, hi + m, |p, d| smin(d, (d - t(p)).max(region(p)), k));
}

/// The skin where rays (origin, direction) from inside meet it, pushed out by `out`.
pub fn surface_path(f: &Field, rays: &[(V3, V3)], reach: f64, out: f64) -> Vec<V3> {
    let hits = rays.iter().filter_map(|&(o, d)| f.surface_point(o, d.unit(), reach));
    hits.map(|q| if out == 0.0 { q } else { q + f.normal(q) * out }).collect()
}

/// A band of cloth, w wide and t thick, that follows the skin along `pts`; its ends are cut square.
pub fn band_panel(f: &mut Field, pts: &[V3], w: f64, t: f64, k: f64, square_ends: bool) {
    let n = pts.len();
    let ends = [(pts[0], (pts[0] - pts[1]).unit()), (pts[n - 1], (pts[n - 1] - pts[n - 2]).unit())];
    let region = |p: V3| {
        let near = pts.windows(2).map(|s| {
            let ab = s[1] - s[0];
            let at = ((p - s[0]).dot(ab) / ab.dot(ab).max(1e-9)).clamp(0.0, 1.0);
            (p - s[0] - ab * at).len()
        });
        let d = near.fold(1e3, f64::min) - 0.5 * w;
        if square_ends { ends.iter().fold(d, |d, &(q, dir)| d.max((p - q).dot(dir))) } else { d }
    };
    let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(lo, hi), &p| (lo.min(p), hi.max(p)));
    let m = V3::splat(w + t + 0.5);
    shell_panel(f, t, region, lo - m, hi + m, k);
}

/// A line engraved through points on the skin, its axis `sink` below it.
pub fn groove_line(f: &mut Field, pts: &[V3], r: f64, k: f64, sink: f64, max_gap: f64) {
    let q: Vec<_> = pts.iter().map(|&p| p - f.normal(p) * sink).collect();
    for s in q.windows(2).filter(|s| (s[1] - s[0]).len() < max_gap) {
        f.sub(Cone(s[0], s[1], r, r), k);
    }
}

/// A raised bead through points on the skin.
pub fn ridge_line(f: &mut Field, pts: &[V3], r: f64, k: f64, max_gap: f64) {
    for s in pts.windows(2).filter(|s| (s[1] - s[0]).len() < max_gap) {
        f.add(Cone(s[0], s[1], r, r), k);
    }
}

/// n unit directions square to `axis`, turned from a0 to a1 (0 is `front`).
pub fn ring_dirs(axis: V3, front: V3, a0: f64, a1: f64, n: usize) -> Vec<V3> {
    let u = front.perp(axis.unit());
    let w = axis.unit().cross(u);
    linspace(a0, a1, n).map(|a| u * a.cos() + w * a.sin()).collect()
}

/// Streaks along the segment a-b on the skin within r of it, from t.0 to t.1 of its length.
pub fn streaks(f: &mut Field, a: V3, b: V3, r: f64, amp: f64, seed: u64, (cell, stretch): (f64, f64), t: (f64, f64)) {
    let len = (b - a).len();
    let ax = (b - a) / len;
    let u = ax.cross(v(0.3, 0.5, 0.8)).unit();
    let w = ax.cross(u);
    let n = Noise3::new(cell, seed);
    f.ripple(0.3, |p| {
        let q = p - a;
        let along = q.dot(ax);
        let at = along / len;
        if at < t.0 || at > t.1 || (q - ax * along).len() >= r {
            return 0.0;
        }
        amp * n.at(v(along * stretch, q.dot(u), q.dot(w))) * ((at - t.0).min(t.1 - at) / 0.08).clamp(0.0, 1.0)
    });
}

/// A layer of clothing made on the body's grid, to tell later which part of the skin is its own.
pub struct Layer(Field);

impl Layer {
    /// Build a layer from `ops`, trim it with `cut` and join it with the body.
    pub fn over(f: &mut Field, ops: &[Op], cut: impl Fn(V3, f64) -> f64 + Sync) -> Layer {
        let mut g = f.like();
        g.apply_ops(ops);
        g.map(cut);
        f.merge(&g);
        Layer(g)
    }
    /// Whether the surface of f at p is that of the layer.
    pub fn on(&self, f: &Field, p: V3) -> bool {
        let at = |k: usize| ((p[k] - f.lo[k]) / f.h).round_ties_even().clamp(0.0, f.n[k] as f64 - 1.0) as usize;
        let i = (at(0) * f.n[1] + at(1)) * f.n[2] + at(2);
        self.0.d[i] <= f.d[i] + 1e-4
    }
}

/// Noise on the surface where `part` holds: amplitude, cell, seed, how much finer it is along x, y and z.
pub fn texture(f: &mut Field, part: impl Fn(&Field, V3) -> bool + Sync, amp: f64, cell: f64, seed: u64, fine: V3, band: f64) {
    let n = Noise3::new(cell, seed);
    let old = f.clone();
    f.ripple(band, |p| if part(&old, p) { amp * n.at(p.zip(fine, |a, b| a * b)) } else { 0.0 });
}

/// Knobbly skin: low lumps, and warts on the face (`warts` in the frame of the head).
pub fn goblin_skin(cfg: &Cfg, f: &mut Field, seed: u64, warts: &[V3], (hc, hr): (V3, M3)) {
    let (big, small) = (Noise3::new(0.9, seed), Noise3::new(0.3, seed + 1));
    f.ripple(0.4, |p| 0.045 * big.at(p) + 0.015 * small.at(p));
    for &q in warts {
        if let Some(p) = f.surface_point(hc, hr * q, 4.0) {
            f.add(Sphere(p + (hc - p).unit() * 0.17, cfg.r_feature(0.1)), 0.06); // half sunk
        }
    }
}

/// Rings of mail round the vertical axis, in staggered rows (`mail_pass` of `goblin_boss.py`).
pub fn round_mail(f: &mut Field, part: impl Fn(&Field, V3) -> bool + Sync, pitch: f64, amp: f64) {
    let old = f.clone();
    f.ripple(0.35, |p| {
        if !part(&old, p) {
            return 0.0;
        }
        let u = p[0].atan2(-p[1]) * 2.6;
        let row = (p[2] / (pitch * 0.62)).round_ties_even();
        let odd = 0.5 * modulo(row, 2.0);
        let du = u - ((u / pitch - odd).round_ties_even() + odd) * pitch;
        let r = du.hypot((p[2] - row * pitch * 0.62) * 1.25);
        amp * (0.35 - (1.0 - (r - pitch * 0.34).abs() / (pitch * 0.17)).clamp(0.0, 1.0))
    });
}

/// Cloth wound round limbs: from, to, the places along them, width.
pub fn wraps(cfg: &Cfg, f: &mut Field, segs: &[(V3, V3, &[f64], f64)]) {
    for &(e0, e1, ts, w) in segs {
        let ax = (e1 - e0).unit();
        let u = ax.cross(v(0.2, 0.3, 1.0)).unit();
        let n = ax.cross(u);
        for &t in ts {
            let c = e0 + (e1 - e0) * t;
            let turn = (0..12).map(|i| (30.0 * i as f64).to_radians());
            let rays: Vec<_> = turn.map(|a| (c, u * a.cos() + n * a.sin() + ax * 0.12 * a.cos())).collect();
            let ring = biped::rays_points(f, &rays, 0.0, 2.0);
            biped::strap(cfg, f, &ring, w, 0.2, 0.08, true, 0, 0.28);
        }
    }
}

/// A raised vein on the skin along o + t length d, pressed out on the side `wig[0]` (radians), swaying by `wig[1]`.
#[allow(clippy::too_many_arguments)]
pub fn vein(cfg: &Cfg, f: &mut Field, o: V3, d: V3, length: f64, wig: [f64; 2], seed: u64, r: f64) {
    let d = d.unit();
    let (u, w, _) = frame(d, UP);
    let ph = Rng::new(seed).uniform(0.0, 6.28);
    let ray = |t: f64| {
        let a = wig[0] + wig[1] * (ph + t * 4.0).sin();
        (o + d * length * t, u * a.cos() + w * a.sin())
    };
    let pts: Vec<_> =
        biped::rays_points(f, &linspace(0.0, 1.0, 7).map(ray).collect::<Vec<_>>(), -0.04, 4.0).iter().map(|q| q.0).collect();
    if pts.len() >= 3 {
        biped::tube_even(f, &pts, cfg.r_feature(r), 0.08, false);
    }
}

/// A healed scar where the rays meet the skin: a raised welt split by a cut and, on resin, crossed by stitches.
pub fn scar(cfg: &Cfg, f: &mut Field, rays: &[(V3, V3)], r: f64, stitches: bool) {
    let mut pts: Vec<(V3, V3)> = Vec::new();
    for q in biped::rays_points(f, rays, 0.0, 6.0) {
        if pts.last().is_none_or(|l| (q.0 - l.0).len() < 2.2) {
            pts.push(q); // not the hits that jump to another surface
        }
    }
    if pts.len() < 2 {
        return;
    }
    let rw = cfg.pick(0.4, 0.6);
    biped::tube_even(f, &pts.iter().map(|&(p, n)| p - n * (rw - 0.16)).collect::<Vec<_>>(), rw, 0.12, false);
    if cfg.fdm {
        return;
    }
    biped::tube_even(f, &pts.iter().map(|&(p, n)| p + n * 0.1).collect::<Vec<_>>(), r, 0.05, true);
    for s in pts.windows(2).filter(|_| stitches) {
        let ((p, n), (q, _)) = (s[0], s[1]);
        let m = (p + q) / 2.0 + n * 0.1;
        let x = n.cross(q - p).unit() * 0.32;
        f.sub(Cone(m - x, m + x, 0.06, 0.06), 0.02);
    }
}

/// A fold on the skin: a groove (`cut`) or a ridge through the points that rays from inside meet, r.0 to r.1 thick.
#[allow(clippy::too_many_arguments)]
pub fn fold_path(f: &mut Field, rays: &[(V3, V3)], r: (f64, f64), k: f64, cut: bool, out: f64, reach: f64, gap: f64) -> Vec<V3> {
    let pts: Vec<_> = rays.iter().filter_map(|&(c, d)| f.surface_point(c, d, reach)).collect();
    let mut cones: Vec<Box<dyn Prim>> = Vec::new();
    let at = |i: usize| r.0 + (r.1 - r.0) * i as f64 / (pts.len() as f64 - 1.0).max(1.0);
    for (i, s) in pts.windows(2).enumerate().filter(|(_, s)| (s[1] - s[0]).len() < gap) {
        // the axis lies above the skin, so the groove is wide and shallow
        let up = |p: V3, r: f64| p + f.normal(p) * (out + 0.6 * r);
        cones.push(Box::new(Cone(up(s[0], at(i)), up(s[1], at(i + 1)), at(i), at(i + 1))));
    }
    if !cones.is_empty() {
        let part = Union(cones, 0.0); // one part: no beads where the segments meet
        if cut { f.sub(part, k) } else { f.add(part, k) }
    }
    pts
}

/// Distance to a closed polygon, negative inside.
pub fn polygon(x: f64, y: f64, pts: &[[f64; 2]]) -> f64 {
    let (mut d2, mut inside) = (f64::INFINITY, false);
    for (i, a) in pts.iter().enumerate() {
        let b = pts[(i + 1) % pts.len()];
        let (ex, ey, wx, wy) = (b[0] - a[0], b[1] - a[1], x - a[0], y - a[1]);
        let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
        d2 = d2.min((wx - ex * t).powi(2) + (wy - ey * t).powi(2));
        let side = [y >= a[1], y < b[1], ex * wy > ey * wx];
        inside ^= side == [true; 3] || side == [false; 3];
    }
    if inside { -d2.sqrt() } else { d2.sqrt() }
}

/// A forged axe blade: its outline in (along the haft, out along the blade) from the eye, the thickness at the eye and at
/// `body.2` out from it, a ground bevel to the edge (`edge`: thickness, slope), and hammer marks.
pub struct AxeBlade {
    c: V3,
    m: M3,
    outline: Vec<[f64; 2]>,
    body: (f64, f64, f64),
    edge: (f64, f64),
    hammer: Noise2,
}

impl AxeBlade {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        c: V3,
        haft: V3,
        out: V3,
        face: V3,
        outline: &[[f64; 2]],
        body: (f64, f64, f64),
        edge: (f64, f64),
        seed: u64,
    ) -> AxeBlade {
        AxeBlade {
            c,
            m: M3([haft.unit(), out.unit(), face.unit()]),
            outline: outline.to_vec(),
            body,
            edge,
            hammer: Noise2::new(0.45, seed),
        }
    }
}

impl Prim for AxeBlade {
    fn bbox(&self) -> (V3, V3) {
        let (mut lo, mut hi) = (V3::splat(f64::MAX), V3::splat(f64::MIN));
        let side = |k: usize| {
            let x = self.outline.iter().map(|q| q[k]);
            [x.clone().fold(f64::MAX, f64::min) - 0.3, x.fold(f64::MIN, f64::max) + 0.3]
        };
        for a in side(0) {
            for b in side(1) {
                for t in [-self.body.0, self.body.0] {
                    let q = self.c + self.m * v(a, b, t);
                    (lo, hi) = (lo.min(q), hi.max(q));
                }
            }
        }
        (lo, hi)
    }
    fn at(&self, p: V3) -> f64 {
        let V3([a, b, n]) = self.m.inv(p - self.c);
        let d = polygon(a, b, &self.outline);
        let (eye, body, out) = self.body;
        let thick = eye + (body - eye) * (b / out).clamp(0.0, 1.0) + 0.05 * self.hammer.at(a, b);
        let half = (self.edge.0 / 2.0 + self.edge.1 * (-d).max(0.0)).min(thick / 2.0);
        d.max((n.abs() - half) * 0.85)
    }
}

/// One curved lame of armor: a spherical shell round c (radius, thickness), limited to a cone round `axis` (half angle in
/// degrees).
pub struct ShellCap(pub V3, pub f64, pub f64, pub V3, pub f64);

impl Prim for ShellCap {
    fn bbox(&self) -> (V3, V3) {
        let e = V3::splat(self.1 + self.2);
        (self.0 - e, self.0 + e)
    }
    fn at(&self, p: V3) -> f64 {
        let q = p - self.0;
        let l = q.len() + 1e-9;
        let (sin, cos) = self.4.to_radians().sin_cos();
        let shell = (l - self.1).abs() - self.2 / 2.0;
        let cap = l * (cos - q.dot(self.3.unit()) / l) / sin;
        -smin(-cap, -shell, 0.12)
    }
}

/// A cloth hanging at the side of a figure (side 1: its left): x of the cloth runs from front to back from y0, y outward.
pub struct SideDrape(pub f64, pub f64, pub garb::Drape);

impl Prim for SideDrape {
    fn bbox(&self) -> (V3, V3) {
        let SideDrape(s, y0, cloth) = self;
        let (lo, hi) = cloth.bbox();
        let (a, b) = (v(s * lo[1], y0 - s * lo[0], lo[2]), v(s * hi[1], y0 - s * hi[0], hi[2]));
        (a.min(b), a.max(b))
    }
    fn at(&self, p: V3) -> f64 {
        self.2.at(v(self.0 * (self.1 - p[1]), self.0 * p[0], p[2]))
    }
}

/// Riveted pauldron: a domed cap over the shoulder and `lames` plates below it.
pub fn pauldron(cfg: &Cfg, f: &mut Field, shoulder: V3, out: V3, up: V3, r: f64, lames: usize) {
    let a = out.unit();
    let t = cfg.pick(0.6, 1.0);
    let s = shoulder - a * 0.55;
    f.add(ShellCap(s, r, t, a, 50.0), 0.08);
    let w = a.cross(up).unit();
    let u = w.cross(a);
    let al = 50.0_f64.to_radians();
    let on = |r: f64, al: f64, deg: f64| {
        let t = deg.to_radians();
        s + (a * al.cos() + (w * t.cos() + u * t.sin()) * al.sin()) * r
    };
    let rim: Vec<_> = (0..25).map(|i| on(r + 0.05, al, 15.0 * i as f64)).collect();
    f.add(Tube::new(&rim, &[cfg.r_feature(0.24); 25], false), 0.04); // rolled edge
    for i in 0..6 {
        f.add(Sphere(on(r + t * 0.05, al - 0.2, 60.0 * i as f64), cfg.r_feature(0.15)), 0.03); // rivets
    }
    let down = -u.unit();
    for j in (0..lames).map(|j| j as f64) {
        let c = s + down * (0.95 + 0.75 * j) + a * (0.1 - 0.05 * j);
        f.add(ShellCap(c, r * (0.95 - 0.08 * j), t, (a + down * (0.55 + 0.2 * j)).unit(), 40.0), 0.06);
    }
    f.sub(Sphere(s + a * (r + t * 0.3) + u * 0.6 + w * 0.5, 0.25), 0.1); // dent
}

/// Round shield of four planks, radius r and thickness t, with a dented boss, a bent iron rim, nails and a broken arrow; on
/// resin a bite out of its edge, a split and, with `chips`, a chipped rim. Returns its frame: right, up, normal.
#[allow(clippy::too_many_arguments)]
pub fn battered_shield(cfg: &Cfg, f: &mut Field, c: V3, normal: V3, up: V3, seed: u64, r: f64, t: f64, chips: bool) -> M3 {
    let n = normal.unit();
    let m = basis(n, up);
    let (a, b) = (m.0[0], m.0[1]);
    f.add(Disc(c, n, r, t / 2.0, 0.2), 0.0);
    let front = c + n * t / 2.0;
    let on = |x: f64, y: f64, z: f64| front + a * x + b * y + n * z;
    let turn = |deg: f64| a * deg.to_radians().cos() + b * deg.to_radians().sin();
    let mut rng = Rng::new(seed);
    let seams = [-1.45, -0.05, 1.35];
    for x in seams {
        f.sub(Cone(on(x, -r, 0.0), on(x + 0.05, r, 0.0), 0.09, 0.09), 0.03);
    }
    if !cfg.fdm {
        for x in (0..15).map(|i| -2.5 + 0.36 * i as f64) {
            if seams.iter().all(|s| (x - s).abs() >= 0.15) {
                let (y0, y1, wob) = (rng.uniform(-2.6, -0.5), rng.uniform(0.5, 2.6), rng.uniform(-0.06, 0.06));
                f.sub(Cone(on(x, y0, 0.02), on(x + wob, y1, 0.02), 0.035, 0.035), 0.02);
            }
        }
    }
    // rim strap with a gap at the lower right
    let ring: Vec<_> = (0..32)
        .map(|i| {
            let deg = 10.0 * i as f64 - 20.0;
            front + turn(deg) * (r - 0.12 + 0.06 * (3.0 * deg.to_radians()).sin()) - n * t * 0.35
        })
        .collect();
    f.add(Tube::new(&ring, &[cfg.r_feature(0.4); 32], false), 0.05);
    for i in 0..5 {
        f.add(Sphere(front + turn(10.0 + 58.0 * i as f64) * (r - 0.5) - n * 0.12, cfg.r_feature(0.15)), 0.03);
    }
    for (x, y) in [(-1.9, -1.3), (1.85, -1.3), (-1.9, 1.3), (1.85, 1.3)] {
        if x * x + y * y < (r - 0.6).powi(2) {
            f.add(Sphere(on(x, y, -0.15), cfg.r_feature(0.14)), 0.03);
        }
    }
    f.add(Sphere(front - n * 0.35, 1.05), 0.15);
    f.add(Disc(front + n * 0.02, n, 1.25, 0.15, 0.1), 0.08);
    f.sub(Sphere(on(0.35, 0.3, 1.0), 0.32), 0.1); // dent in the boss
    let hole = on(1.25, 1.05, -0.2);
    let shaft = (n + a * 0.35 + b * 0.25).unit();
    let arrow = Cone(hole, hole + shaft * 2.3, cfg.r_haft(0.45), cfg.r_haft(0.45));
    if cfg.fdm {
        f.add(arrow, 0.04); // the bite, split and chips would leave thin lips
        return m;
    }
    let bite = front + turn(215.0) * (r + 0.25);
    f.sub(Ellipsoid(bite, v(0.85, 0.6, 2.0), basis(n, (bite - front).unit())), 0.08);
    let crack = [on(-1.75, -1.35, 0.1), on(-1.35, -1.0, 0.1), on(-1.2, -0.55, 0.1), on(-0.95, -0.3, 0.1)];
    for s in crack.windows(2) {
        f.sub(Cone(s[0], s[1], 0.1, 0.07), 0.02);
    }
    for deg in [75.0, 120.0, 340.0].into_iter().filter(|_| chips) {
        f.sub(Sphere(front + turn(deg) * r - n * t / 2.0, 0.38), 0.05);
    }
    f.add(arrow, 0.04);
    f.add(Cone(hole + shaft * 2.3, hole + shaft * 2.55 + a * 0.15, cfg.r_haft(0.45), cfg.r_feature(0.3)), 0.04);
    f.add(Sphere(hole + n * 0.25, 0.4), 0.1); // splintered wood round the hole
    m
}

/// Tousled hair in the frame of a head: how many tufts, the whorl they part from, fringe, their length and thickness, how far
/// their tips lift, the cranium (center, radii).
pub struct Tufts {
    pub n: usize,
    pub whorl: V3,
    pub fringe: bool,
    pub length: (f64, f64),
    pub r: f64,
    pub lift: f64,
    pub cranium: (V3, V3),
}

impl Default for Tufts {
    fn default() -> Tufts {
        let cranium = (v(0.0, 0.2, 0.1), v(1.95, 2.25, 2.25));
        Tufts { n: 46, whorl: v(0.35, 0.7, 2.2), fringe: true, length: (1.3, 2.1), r: 0.36, lift: 0.25, cranium }
    }
}

impl Tufts {
    /// The parts, a cap first; `at` takes the frame of the head to the world, s is the head's scale.
    pub fn ops(&self, cfg: &Cfg, at: impl Fn(V3) -> V3, s: f64, rng: &mut Rng) -> Vec<Op> {
        let (cc, cr) = self.cranium;
        let mut ops = vec![add(Ellipsoid(at(cc + v(0.0, 0.18, 0.18)), cr * 1.04 * s, M3::ID), 0.25 * s)];
        for (pts, rs) in self.locks(cfg, at, s, rng) {
            ops.extend(limbs::chain(&pts, &rs, cfg.pick(0.12 * s, 0.3)));
        }
        ops
    }
    /// The locks alone, each from root to tip: points and radii.
    pub fn locks(&self, cfg: &Cfg, at: impl Fn(V3) -> V3, s: f64, rng: &mut Rng) -> Vec<(Vec<V3>, Vec<f64>)> {
        let (cc, cr) = self.cranium;
        let over = |a: V3, b: V3| a.zip(b, |x, y| x / y);
        let mut locks = Vec::new();
        let (mut k, mut tries) = (0, 0);
        while k < self.n && tries < 20 * self.n {
            tries += 1;
            let u = rng.normal3(0.0, 1.0).unit();
            let face = u[1] < -0.55 && u[2] < 0.35 || !self.fringe && u[1] < -0.45 && u[2] < 0.55;
            if u[2] < -0.15 || face || u[0].abs() > 0.82 && u[2] < 0.2 {
                continue;
            }
            let root = cc + u.zip(cr, |a, b| a * b);
            let n = over(u, cr).unit();
            let flat = |d: V3| d - n * d.dot(n);
            let away = flat(root - self.whorl);
            let away = if away.len() < 1e-3 { v(0.0, 1.0, 0.0) } else { away };
            let mut d = flat(away.unit() + v(0.0, 0.0, -0.2) + rng.normal3(0.0, 0.3)).unit();
            let mut len = rng.uniform(self.length.0, self.length.1);
            if u[1] < -0.3 && u[2] < 0.75 && !self.fringe {
                continue;
            }
            if u[1] < -0.3 && u[2] > 0.2 {
                len *= 0.75; // fringe: shorter, swept to one side
                d = (d + v(0.5, -0.2, -0.3)).unit();
            }
            // along the scalp, lifting toward the tip
            let pts: Vec<_> = linspace(0.0, 1.0, 5)
                .map(|t| {
                    let q = d * len * t + root - cc;
                    at(cc + q / over(q, cr).len().max(1e-6) * (1.02 + self.lift * t * t))
                })
                .collect();
            let rs: Vec<_> = linspace(0.0, 1.0, 5).map(|t| cfg.r_feature(self.r * s * (1.0 - 0.55 * t))).collect();
            locks.push((pts, rs));
            k += 1;
        }
        locks
    }
}

/// A big clawed hand round a bar of radius rh: the back of the hand toward `out`, the fingers closed to a1 degrees, the thumb
/// at the end `thumb` (1 or -1) of the axis. Returns the hand and its claws.
pub fn clawed_grip(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, a1: f64, thumb: f64) -> (Vec<Op>, Vec<Op>) {
    let (u, n, w) = frame(axis, out);
    let rf = cfg.pick(0.42, 0.52);
    let sp = 0.86;
    let palm = M3([u, n, w]);
    let mut ops = vec![add(Ellipsoid(c + n * (rh + 0.75), v(1.15, 0.8, 1.75), palm), 0.35)];
    let mut claws = Vec::new();
    let rr = rh + rf * 0.95;
    let ring = |z: f64, deg: f64, r: f64| c + w * z + (n * deg.to_radians().cos() + u * deg.to_radians().sin()) * r;
    for z in (0..4).map(|i| (i as f64 - 1.5) * sp) {
        ops.push(add(Sphere(ring(z, -35.0, rr + 0.22), rf * 1.18), 0.15)); // knuckle
        for (p, q) in [(-35.0, 60.0), (60.0, 145.0), (145.0, a1)] {
            ops.push(add(Cone(ring(z, p, rr), ring(z, q, rr), rf, rf), 0.1));
        }
        for q in [60.0, 145.0] {
            ops.push(add(Sphere(ring(z, q, rr + 0.05), rf * 1.08), 0.08));
        }
        let (sin, cos) = a1.to_radians().sin_cos();
        let (tip, tg, inward) = (ring(z, a1, rr), u * cos - n * sin, -(n * cos + u * sin));
        let p1 = tip + tg * 0.55 + inward * 0.05;
        claws.push(add(Cone(tip - tg * 0.1, p1, cfg.r_feature(0.3), cfg.r_feature(0.22)), 0.05));
        claws.push(add(Cone(p1, p1 + tg * 0.35 + inward * 0.35, cfg.r_feature(0.22), cfg.tip(0.14)), 0.04));
    }
    let zt = thumb * (1.5 * sp + 0.2);
    let t0 = c + (n + u) * (rh + 0.5) + w * (zt - thumb * 0.4);
    let t1 = c + n * 0.1 - u * (rh + 0.55) + w * (zt + thumb * 0.15);
    ops.push(add(Cone(t0, t1, 0.5, 0.42), 0.2)); // thumb over the index finger
    ops.push(add(Ellipsoid(c + (n + u) * (rh + 0.4) + w * (zt - thumb * 0.9), v(0.75, 0.6, 0.9), palm), 0.3));
    claws.push(add(Cone(t1, t1 + (t1 - t0).unit() * 0.55 - n * 0.3, cfg.r_feature(0.28), cfg.tip(0.1)), 0.05));
    (ops, claws)
}

/// A flat strip along points on the skin (`strip_along` of `tailor.py` with its offset): width, thickness, lift off the skin.
pub fn strip_lifted(f: &mut Field, pts: &[V3], w: f64, t: f64, k: f64, lift: f64) {
    for s in pts.windows(2).filter(|s| (s[1] - s[0]).len() <= 2.5) {
        let n = ((s[1] - s[0]).len() / 0.45).ceil().max(1.0) as usize;
        for i in 0..n {
            let at = |i: usize| s[0].lerp(s[1], i as f64 / n as f64);
            let (a, b) = (at(i), at(i + 1));
            if (b - a).len() < 1e-6 {
                continue;
            }
            let m = (a + b) * 0.5;
            let up = f.normal(m);
            let half = v(0.5 * w, 0.5 * t, 0.5 * (b - a).len() + 0.08);
            f.add(Cuboid(m + up * lift, half, 0.12f64.min(0.45 * t), basis(b - a, up)), k);
        }
    }
}

//! Kraken, Large, 50 mm base: the giant sea monster of Norse (Scandinavian) folklore, told of off the coasts of
//! Norway and Greenland, whose surfaced back looks like a cluster of skerries covered with swaying, seaweed-like
//! growths and whose shining arms rise as high as a ship's mast to drag ships down. Here a vast octopus-like kraken
//! surfaces, its weed-hung back breaking the water like rocks, two arms rearing high and crushing the hull of a
//! small longship between them while the other arms thrash the sea.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, modulo, rot, v, M3, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::num::{arange, arclen};
use crate::kits::monster::{faerie_dragon, giant_octopus};
use crate::kits::sea::sea;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const CRACK: f64 = -2.17;
const HALF: f64 = 10.0;
const ZV: V3 = v(0.0, 0.0, 1.0);

fn gunwale(x: f64) -> f64 {
    0.6 + 1.7 * (x.abs() / HALF).clamp(0.0, 1.0).powi(4)
}

fn keel(x: f64) -> f64 {
    -3.4 + 3.4 * (x.abs() / HALF).clamp(0.0, 1.0).powf(2.6)
}

fn beam(x: f64) -> f64 {
    2.9 * (1.0 - (x / HALF).powi(2)).clamp(0.04, 1.0).powf(0.6)
}

/// Each half droops as a straight piece (about 10 degrees) toward the break.
fn sag(x: f64) -> f64 {
    let run = if x > CRACK { HALF - CRACK } else { HALF + CRACK };
    1.6 * (1.0 - (x - CRACK).abs() / run).clamp(0.0, 1.0)
}

struct Ship {
    c: V3,
    r: M3,
}

impl Ship {
    pub fn new(c: V3, r: M3) -> Ship {
        Ship { c, r }
    }
    /// Ship-local point (on the unbroken hull) to world, with the broken middle sagging.
    pub fn w(&self, x: f64, y: f64, z: f64) -> V3 {
        self.c + self.r * v(x, y, z - sag(x))
    }
    pub fn at(&self, q: V3) -> V3 {
        self.w(q[0], q[1], q[2])
    }
    pub fn func(&self, func_: impl Fn(f64, f64, f64) -> f64 + Send + Sync + 'static, r: f64) -> impl Prim {
        let (c, rm) = (self.c, self.r);
        let world = move |p: V3| {
            let [x, y, z] = rm.inv(p - c).0;
            func_(x, y, z + sag(x))
        };
        Func(world, c - V3::splat(r), c + V3::splat(r))
    }
}

/// The broken hull: hollow, with strake seams.
fn hull_fn(cfg: &Cfg, x: f64, y: f64, z: f64) -> f64 {
    let (g, b) = (gunwale(x), beam(x));
    let dep = g - keel(x);
    let e = ((y / b).hypot((z - g).min(0.0) / dep) - 1.0) * b.min(dep);
    let hold = (y.abs() - (b - 0.85)).max(g - 0.55 - z).max(x.abs() - (HALF - 1.6));
    let mut d = e.max(z - g).max(x.abs() - HALF).max(-hold);
    for q in [0.27f64, 0.52, 0.76] {
        let groove = (y.abs() - b * (1.0 - q * q).sqrt()).hypot(z - (g - q * dep)) - cfg.pick(0.2, 0.26);
        d = d.max(-groove);
    }
    d
}

fn ship_parts(cfg: &Cfg, f: &mut Field, s: &Ship) {
    let hull = {
        let cfg = *cfg;
        move |x: f64, y: f64, z: f64| hull_fn(&cfg, x, y, z)
    };
    f.add(s.func(hull, 11.0), 0.0);
    // curved keel and gunwale rails
    let xs = linspace(-HALF + 0.3, HALF - 0.3, 31).collect::<Vec<_>>();
    type Line = fn(f64) -> f64;
    let rails: [(Line, Line, f64); 3] = [(|_| 0.0, keel, 0.45), (beam, gunwale, 0.34), (|x| -beam(x), gunwale, 0.34)];
    for (y_of, z_of, rad) in rails {
        let pts = xs.iter().copied().map(|x| s.w(x, y_of(x) * 0.95, z_of(x))).collect::<Vec<_>>();
        f.add(Tube::new(&pts, &vec![cfg.r_feature(rad); pts.len()], true), 0.1);
    }
    // tall stem and stern posts, the prow (+x) ending in a curled dragon-head knob
    let g = gunwale(HALF);
    let mut prow = vec![v(HALF - 1.5, 0.0, g - 1.4), v(HALF - 0.1, 0.0, g + 0.3), v(HALF + 0.5, 0.0, g + 2.0)];
    let cc = [HALF - 0.55, g + 2.3];
    for th in linspace(0.3, 3.9, 9) {
        let rr = 1.15 * (1.0 - th / 14.0);
        prow.push(v(cc[0] + rr * th.cos(), 0.0, cc[1] + rr * th.sin()));
    }
    let stern =
        vec![v(-HALF + 1.5, 0.0, g - 1.4), v(-HALF + 0.1, 0.0, g + 0.3), v(-HALF - 0.5, 0.0, g + 2.0), v(-HALF - 0.1, 0.0, g + 3.4)];
    for path in [&prow, &stern] {
        let pts = giant_octopus::catmull(&path.iter().map(|&q| s.at(q)).collect::<Vec<_>>(), 6);
        f.add(Tube::new(&pts, &linspace(cfg.r_feature(0.75), cfg.r_feature(0.45), pts.len()).collect::<Vec<_>>(), true), 0.2);
    }
    f.add(Sphere(s.at(prow[prow.len() - 1]), 0.65), 0.15);
    // seven round shields a side, hung over the outside of the gunwale
    for x in arange(-3.0, 4.0, 1.0).map(|a| 1.45 * a) {
        for sd in [-1.0, 1.0] {
            let c = s.w(x, sd * (beam(x) + 0.28), gunwale(x) - 0.3);
            let n = s.r * v(0.0, sd, 0.0);
            f.add(faerie_dragon::FlatEllipse::new(c, s.r.0[0], s.r.0[2], n, 0.7, 0.7, cfg.pick(0.32, 0.5)), 0.03);
            f.add(Sphere(c + n * 0.3, cfg.pick(0.3, 0.42)), 0.03);
        }
    }
    // one straight mast, a yard across it and the furled sail bundled along the yard
    f.add(Cone(s.w(0.5, 0.0, -1.2), s.w(0.5, 0.0, 8.3), cfg.r_haft(0.55), cfg.r_haft(0.5)), 0.2);
    let ya = v(22.0f64.to_radians().cos(), -22.0f64.to_radians().sin(), 0.0);
    let yc = v(0.5, -0.3, 7.0);
    f.add(Cone(s.at(yc - ya * 4.6), s.at(yc + ya * 4.6), cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.15);
    for t in linspace(-3.6, 3.6, 10) {
        f.add(Ellipsoid(s.at(yc + ya * t + v(0.0, 0.0, -0.85 - 0.2 * (t * 5.2).cos())), v(0.62, 0.9, 1.15), s.r), 0.15);
    }
}

/// Jagged break across the hull, with splintered planks left in it.
fn crack_ship(cfg: &Cfg, f: &mut Field, s: &Ship) {
    let wedge = |x: f64, y: f64, z: f64| {
        let zig = 0.55 * (2.0 * (modulo(z * 0.75 + y * 0.35, 1.0) - 0.5).abs() - 0.5) + 0.25 * (2.9 * y + 1.0).sin();
        let half = 0.48 + 0.16 * (-z).clamp(0.0, 2.5);
        ((x - CRACK - zig * 1.3).abs() - half).max((z - 3.0).max(-3.6 - z))
    };
    f.sub(s.func(wedge, 11.0), 0.04);
    for (y, z, side, ln) in
        [(-1.7, -0.3, -1.0, 1.2), (1.5, 0.2, 1.0, 1.0), (-0.9, -1.7, 1.0, 0.9), (0.6, -1.9, -1.0, 1.1), (-2.0, 0.6, 1.0, 0.9)]
    {
        let a = s.w(CRACK + side * 1.3, y, z);
        let b = s.w(CRACK + side * (1.3 - ln), y * 1.12, z + 0.25 * side);
        f.add(Cone(a, b, cfg.r_feature(0.36), cfg.r_feature(0.15)), 0.05);
    }
}

/// Spiral from p heading d (horizontal), rising and rolling over.
fn curl_tip(p: V3, d: [f64; 2], rad: f64, turns: usize) -> Vec<V3> {
    let d = v(d[0], d[1], 0.0).unit();
    let cc = p + ZV * rad;
    let mut out = Vec::new();
    for k in 1..turns {
        let th = -PI / 2.0 + 0.95 * k as f64;
        let r = rad * (1.0 - k as f64 / 10.0);
        out.push(cc + d * r * th.cos() + ZV * r * th.sin());
    }
    out
}

/// One tapering arm from the sea up to the ship, coiled 1.25 turns round the hull (from under the keel near
/// the end, inward), leaving over the deck side to end in a curled tip.
fn raised_arm(sx: f64, s: &Ship, h: f64, w: f64) -> (Vec<V3>, usize, usize) {
    let mut ctrl = vec![
        v(sx * 7.0, 1.0, w - 3.0),
        v(sx * 13.5, -1.0, w + 0.5),
        v(sx * 15.5, -3.0, h + 8.0),
        v(sx * 12.5, -3.2, h + (if sx > 0.0 { 15.5 } else { 10.5 })),
    ];
    let n_lead = ctrl.len();
    for k in 0..15 {
        // 1.2 turns: in from behind, under the keel, up across the front, over the deck to the back
        let u = k as f64 / 14.0;
        let th = (-200.0 + 430.0 * u).to_radians();
        let x = sx * (8.6 - 3.4 * u);
        let (g, kl) = (gunwale(x), keel(x));
        let q = v(x, -th.cos() * (beam(x) + 0.75), (g + kl) / 2.0 + th.sin() * ((g - kl) / 2.0 + 0.75));
        ctrl.push(s.at(q));
    }
    let n_hel = ctrl.len();
    let end = ctrl[ctrl.len() - 1];
    let top = v(sx * 13.5, -5.4, h + (if sx > 0.0 { 30.4 } else { 26.5 }));
    ctrl.push(v(sx * (if sx > 0.0 { 9.5 } else { 10.0 }), end[1] + 1.0, end[2] + 2.6));
    ctrl.push(top);
    let d = v(sx, 0.0, 0.0);
    for (k, (dx, dz)) in [(1.7, 0.5), (3.0, -0.5), (3.0, -1.9), (2.0, -2.5), (1.3, -1.8), (1.8, -1.3)].into_iter().enumerate() {
        ctrl.push(top + d * dx + ZV * dz + v(0.0, -0.2 * k as f64, 0.0));
    }
    let per = 9;
    (giant_octopus::catmull(&ctrl, per), (n_lead - 1) * per, (n_hel - 1) * per)
}

fn arch_arm(path: &[V3], tip_dir: [f64; 2], rad: f64, w: f64) -> Vec<V3> {
    let mut ctrl = path.iter().copied().map(|q| q + ZV * w).collect::<Vec<_>>();
    let end = ctrl[ctrl.len() - 1];
    ctrl.extend(curl_tip(end, tip_dir, rad, 8));
    giant_octopus::catmull(&ctrl, 9)
}

fn radii(pts: &[V3], r0: f64, r1: f64) -> (Vec<f64>, Vec<f64>) {
    let s = arclen(pts);
    let u = s.iter().map(|&a| a / s[s.len() - 1]).collect::<Vec<_>>();
    (u.iter().map(|&a| 1.0 - a).map(|a| a.powf(0.9)).map(|a| (r0 - r1) * a).map(|a| r1 + a).collect(), s)
}

fn add_arm(f: &mut Field, pts: &[V3], r: &[f64]) {
    for i in 0..pts.len() - 1 {
        f.add(Cone(pts[i], pts[i + 1], r[i], r[i + 1]), 0.25);
    }
}

/// Two staggered rows of cups along the underside of an arm.
fn suckers(cfg: &Cfg, f: &mut Field, pts: &[V3], r: &[f64], s: &[f64], w: f64, inward_of: impl Fn(usize) -> Option<V3>) {
    let pitch = cfg.pick(1.15, 1.8);
    let (n, mut last, mut row) = (pts.len(), 0.0, 0);
    for i in 2..n - 3 {
        if s[i] - last < 0.75f64.max(pitch * r[i] / 1.6) {
            continue;
        }
        last = s[i];
        row += 1;
        if pts[i][2] < w + 0.8 {
            continue;
        }
        let Some(vv) = inward_of(i) else {
            continue;
        };
        let tg = (pts[i + 1] - pts[i - 1]).unit();
        let vv = vv - tg * vv.dot(tg);
        if vv.len() < 0.2 {
            continue;
        }
        let vv = vv.unit();
        let side = tg.cross(vv);
        let off = if row % 2 != 0 { -0.38 } else { 0.38 };
        let cr = cfg.pick(0.36, 0.55).max(0.4 * r[i]);
        let c = pts[i] + (vv + side * off).unit() * r[i] * 0.93;
        let nn = (vv + side * off).unit();
        f.add(Sphere(c, cr), 0.1);
        f.sub(Sphere(c + nn * cr * 0.8, cr * cfg.pick(0.62, 0.45)), 0.04);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2089;
    let dd = DIAM;
    let (_, h, r_top) = base_dims(dd);
    let mut rng = Rng::new(seed);
    let w = h + 1.4;
    let mut f = Field::new(v(-r_top, -r_top, h - 0.8), v(r_top, r_top, h + 33.0), cfg.vox(cfg.pick(0.128, 0.135)));
    // ---- mantle (the skerry back), head and eye turrets
    let mc = v(0.0, 7.5, w + 0.5);
    let (nr1, nr2) = (Arc::new(Noise3::new(2.4, seed)), Arc::new(Noise3::new(1.0, seed + 1)));
    let rock = move |p: V3| (0.75 * nr1.at(p) + 0.25 * nr2.at(p)) * ((p[2] - w - 3.0) / 3.0).clamp(0.15, 1.0);
    f.add(Displace(Ellipsoid(mc, v(8.2, 8.4, 8.6), rot(-12.0, 0.0, 0.0)), rock.clone(), 1.0), 0.0);
    for (x, y, z, a, b, c, yaw) in [
        (-3.6, 6.0, 7.4, 2.6, 2.2, 2.2, 20.0),
        (3.2, 9.4, 7.8, 2.3, 2.6, 2.4, -30.0),
        (0.6, 4.4, 8.6, 1.9, 1.7, 1.7, 45.0),
        (-4.4, 11.4, 4.8, 2.4, 2.0, 2.0, 60.0),
        (6.0, 5.2, 4.6, 2.0, 2.3, 2.0, 10.0),
    ] {
        f.add(Displace(Ellipsoid(v(x, y, w + z), v(a, b, c), rot(8.0, -6.0, yaw)), rock.clone(), 1.0), 0.5);
        // skerries
    }
    f.add(Ellipsoid(v(0.0, 0.6, w + 1.2), v(6.6, 5.2, 4.6), M3::ID), 2.0); // head
    let mut eyes = Vec::new();
    for sx in [-1.0, 1.0] {
        let ec = v(sx * 3.9, -2.9, w + 3.1);
        f.add(Ellipsoid(ec, v(2.3, 2.1, 2.3), M3::ID), 0.8);
        eyes.push(ec);
    }
    // ---- seaweed fronds draped from the lumps down to the water
    let t_weed = cfg.pick(0.65, 1.05);
    let core = v(0.0, 7.0, w + 1.0);
    let mut weeds = Vec::new();
    for (j, az) in [12.0, 48.0, 82.0, 112.0, 142.0, 172.0, 205.0, 232.0, 308.0, 338.0, 68.0, 258.0].into_iter().enumerate() {
        let a = (az + rng.uniform(-6.0, 6.0)).to_radians();
        let ph0 = if j < 10 { rng.uniform(0.85, 1.25) } else { 1.45 };
        let phase = rng.uniform(0.0, 6.3);
        let mut line = Vec::new();
        for u in linspace(0.0, 1.0, 22) {
            let ph = ph0 * (1.0 - u) + 0.02 * u;
            let aa = a + 0.13 * (u * 11.0 + phase).sin();
            let dv = v(aa.cos() * ph.cos(), aa.sin() * ph.cos(), ph.sin());
            let p0 = f.surface_point(core, dv, 16.0);
            if let Some(p0) = p0 {
                line.push((p0 + dv * 0.2, dv));
            }
        }
        weeds.push(line);
    }
    for line in &weeds {
        for (i, ((p0, n), (q, _))) in line.windows(2).map(|w| (w[0], w[1])).enumerate() {
            if (q - p0).len() > 3.5 {
                continue;
            }
            let side = (q - p0).cross(n).unit();
            f.add(FlatCone::new(p0, q, 0.46, 0.46, t_weed, side).rounded(0.3 * t_weed), 0.08);
            if i % 4 == 2 {
                // leaf bladder off the strand
                let sg = if i % 8 == 2 { 1.0 } else { -1.0 };
                let tip = p0 + side * sg * 1.2 + (q - p0).unit() * 0.9 + n * 0.1;
                f.add(FlatCone::new(p0, tip, 0.35, cfg.r_feature(0.25), t_weed, (tip - p0).cross(n).unit()).rounded(0.3 * t_weed), 0.08);
            }
        }
    }
    // ---- eyes: a bulging eyeball under a heavy lid, with a horizontal slit pupil
    for (sx, ec) in [-1.0, 1.0].into_iter().zip(eyes.iter().copied()) {
        let o = v(sx * 0.45, -0.88, 0.1).unit();
        let uo = ZV.cross(o).unit();
        let vo = o.cross(uo);
        let re = M3([uo, o, vo]);
        let Some(p0) = f.surface_point(ec, o, 5.0) else {
            continue;
        };
        let c = p0 - o * 0.45;
        f.add(Sphere(c, 1.75), 0.15);
        let tilt = (16.0 * sx).to_radians(); // lid slants down toward the middle
        let lv = (vo * tilt.cos() - uo * tilt.sin() - o * 0.55).unit(); // lid drawn back off the front
        let lid = move |p: V3| {
            let (px, py, pz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
            let r = (px * px + py * py + pz * pz).sqrt();
            (r - 2.15).max(0.6 - (px * lv[0] + py * lv[1] + pz * lv[2]))
        };
        f.add(Func(lid, c - V3::splat(2.4), c + V3::splat(2.4)), 0.15);
        f.sub(Cuboid(c + o * 1.75 - vo * 0.15, v(1.15, 0.6, cfg.pick(0.34, 0.45)), 0.12, re), 0.08);
    }
    // ---- the longship and the two arms that crush it
    let ss = Ship::new(v(0.0, -8.0, h + 20.0), rot(5.0, -26.0, 13.0));
    ship_parts(cfg, &mut f, &ss);
    crack_ship(cfg, &mut f, &ss);
    let mut tubes = Vec::new();
    for sx in [-1.0, 1.0] {
        let (pts, i0, i1) = raised_arm(sx, &ss, h, w);
        let s = arclen(&pts);
        let r = s
            .iter()
            .map(|&a| interp(a, &[0.0, s[i0] * 0.6, s[i0], s[i1], s[s.len() - 1]], &[2.4, 1.85, 1.3, 1.0, cfg.r_haft(0.5)]))
            .collect::<Vec<_>>();
        add_arm(&mut f, &pts, &r);
        let inward = |i: usize| {
            if (i0 - 4..=i1 + 4).contains(&i) {
                return None; // wound against the hull
            }
            Some(v(-sx * 0.6, -0.8, 0.0))
        };
        suckers(cfg, &mut f, &pts, &r, &s, w, inward);
        tubes.push((pts, r));
    }
    // ---- the thrashing arms
    let specs = vec![
        (
            [v(6.0, 1.0, -3.0), v(10.5, 0.0, 4.0), v(14.5, -1.0, 6.4), v(18.0, -3.0, 1.0), v(18.4, -6.5, -2.4), v(16.4, -10.5, 0.2)],
            [-1.0, -0.5],
            1.7,
            1.9,
        ),
        (
            [v(-6.0, 3.0, -3.0), v(-10.5, 4.0, 4.5), v(-15.0, 4.0, 7.2), v(-19.2, 2.0, 1.0), v(-19.0, -3.0, -2.4), v(-16.0, -7.5, 0.5)],
            [0.6, -1.0],
            1.8,
            1.9,
        ),
        (
            [v(5.0, 9.0, -3.0), v(10.0, 11.5, 3.6), v(13.0, 13.5, 4.6), v(13.0, 17.0, -1.5), v(9.0, 19.0, -2.4), v(5.0, 19.0, 0.2)],
            [-1.0, 0.0],
            1.5,
            1.7,
        ),
        (
            [v(-5.0, 10.0, -3.0), v(-9.0, 13.5, 4.0), v(-9.5, 17.0, 3.6), v(-5.0, 19.4, -2.4), v(0.0, 20.0, -2.0), v(1.6, 18.5, -1.6)],
            [-0.2, -1.0],
            0.1,
            1.6,
        ),
        (
            [v(-3.0, -1.0, -3.0), v(-7.0, -8.0, 1.6), v(-8.0, -12.5, 2.8), v(-5.0, -16.5, -1.5), v(0.0, -17.8, -2.2), v(4.6, -16.8, 0.0)],
            [1.0, 0.25],
            1.5,
            1.7,
        ),
    ];
    for (k, (path, td, crad, r0)) in specs.into_iter().enumerate() {
        let pts = if k == 3 {
            // the back arm only arches
            giant_octopus::catmull(&path[..5].iter().copied().map(|q| q + ZV * w).collect::<Vec<_>>(), 9)
        } else {
            arch_arm(&path, td, crad, w)
        };
        let (r, s) = radii(&pts, r0, cfg.r_haft(0.5));
        add_arm(&mut f, &pts, &r);
        let inward = |i: usize| {
            let acc = pts[i + 1] - pts[i] * 2.0 + pts[i - 1];
            if acc.len() < 1e-05 {
                return None;
            }
            Some(acc.unit() + v(0.0, -0.5, 0.0))
        };
        suckers(cfg, &mut f, &pts, &r, &s, w, inward);
        tubes.push((pts, r));
    }
    f.map(|p, d| d.max(h - 0.6 - p[2]));
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.3)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let mut m = f.to_solid()?;
    let parts = m.decompose();
    if parts.len() > 1 {
        // drop stray specks left by the sucker hollows and the break
        let big = parts.iter().filter(|&p0| p0.volume() > 0.5).collect::<Vec<_>>();
        m = big[0].clone();
        for p0 in &big[1..] {
            m = m.union(p0);
        }
    }
    let head_top = m.bounding_box().map_or(0.0, |b| b.max()[2]) - h; // -> info

    // ---- the sea, with foam rings and splashes
    let coils: Vec<(&[V3], &[f64])> = tubes.iter().map(|(p, r)| (&p[..], &r[..])).collect();
    let mut sea = sea(cfg, h, r_top, w, seed, &mut rng, &coils, 18);
    let nf = Arc::new(Noise3::new(0.5, seed + 4));
    let splash = move |p: V3| 0.15 * nf.at(p);
    for (pts, r) in &tubes {
        for i in 1..pts.len() {
            let (a, b) = (pts[i - 1], pts[i]);
            if (a[2] - w) * (b[2] - w) >= 0.0 || r[i] < 0.9 {
                continue;
            }
            let q = a + (b - a) * (w - a[2]) / (b[2] - a[2]);
            let th0 = rng.uniform(0.0, 2.0 * PI);
            for th in (0..5).map(|i| th0 + i as f64 * 1.26) {
                let d = v(th.cos(), th.sin(), 0.0);
                let c = q + d * (r[i] + 0.8);
                if c[0].hypot(c[1]) > r_top - 2.0 {
                    continue;
                }
                let tip = c + d * 0.7 + ZV * rng.uniform(0.6, 1.3);
                sea.add(Displace(Cone(c - ZV * 0.3, tip, 0.75, cfg.r_feature(0.32)), splash.clone(), 0.15), 0.3);
                sea.add(Sphere(tip, cfg.r_feature(0.42)), 0.2);
            }
        }
    }
    let base = textured_base(dd, Style::Rocky, seed, cfg)?;
    let solid = base.union(&sea.to_solid()?).union(&m);
    Ok(Built { pieces: vec![("", solid)], info: vec![("head_top", head_top)] })
}

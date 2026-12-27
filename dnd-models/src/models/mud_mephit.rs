//! Mud Mephit, Small, 25 mm base: a fat, dripping imp of mud squats on the great helm of a knight who has sunk to the
//! chest in a bog. It smears the eye slit shut with one hand and holds the next handful up in the other. The knight has
//! it by the shin with one gauntlet; the other still lies on the mud with the sword.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, linspace, rot, smoothstep, v, M3, UP, V3};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::membrane::Sheet;
use crate::kits::undead::{even, spline, taper};
use crate::noise::{Noise2, Noise3};
use crate::sdf::{add, smax, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const DIAM: f64 = 25.0;
const SEED: u64 = 1982;
/// Level of the mud over the base top.
const MUD: f64 = 0.75;

/// Mud running down: overlapping layers, each thickest at its ragged lower lip.
#[derive(Clone)]
struct Runs {
    warp: Arc<Noise3>,
    lump: Arc<Noise3>,
    step: f64,
    amp: f64,
}

impl Runs {
    fn new(seed: u64, step: f64, amp: f64) -> Runs {
        Runs { warp: Arc::new(Noise3::new(1.0, seed)), lump: Arc::new(Noise3::new(0.8, seed + 1)), step, amp }
    }
    fn at(&self, p: V3) -> f64 {
        // the warp hardly changes with the height, so the lips hang down in tongues
        let u = (p[2] + 1.5 * self.warp.at(v(p[0], p[1], p[2] * 0.3))) / self.step;
        let w = u - u.floor();
        self.amp * (0.45 - (1.0 - w).powf(1.4) * smoothstep(0.0, 0.3, w) * 1.3) + 0.05 * self.lump.at(p)
    }
    fn on(&self, prim: impl Prim + 'static, k: f64) -> Op {
        self.on_by(prim, k, 1.0)
    }
    /// The same with weaker or stronger layers.
    fn on_by(&self, prim: impl Prim + 'static, k: f64, by: f64) -> Op {
        let s = self.clone();
        add(Displace(prim, move |p| by * s.at(p), self.amp * by + 0.06), k)
    }
}

/// A gob hanging from `top`: a neck that thins and ends in a drop.
fn drip(o: &mut Vec<Op>, top: V3, ln: f64, r: f64, cfg: &Cfg) {
    let r = r.max(cfg.pick(0.36, 0.52));
    let neck = (0.72 * r).max(cfg.pick(0.31, 0.5));
    let z = |t: f64| top - UP * (ln * t);
    o.push(add(Tube::new(&[z(-0.15), z(0.3), z(0.65), z(1.0)], &[1.35 * r, neck, neck, r], true), 0.18));
}

/// Gauntlet or fist closed round a rod through `c` along `axis`; the wrist is on the side `back`.
fn grip(o: &mut Vec<Op>, c: V3, axis: V3, back: V3, rod: f64, cfg: &Cfg) {
    let w = axis.unit();
    let b = back.perp(w);
    let s = w.cross(b);
    let rf = cfg.pick(0.42, 0.52);
    let r = rod + 0.75 * rf;
    let (n, gap) = if cfg.fdm { (3, 0.86) } else { (4, 0.68) };
    o.push(add(Ellipsoid(c + b * (r + 0.15), v(0.72, 1.3, 1.15), M3([b, w, s])), 0.05));
    for i in 0..n {
        let q = c + w * ((i as f64 - (n - 1) as f64 / 2.0) * gap);
        let arc: Vec<V3> = linspace(0.7, 3.2, 4).map(|t| q + (b * t.cos() + s * t.sin()) * (1.13 * r)).collect();
        o.push(add(taper(&arc, rf * 1.05, rf * 0.9), 0.03));
        o.push(add(Sphere(q + (b * 0.8f64.cos() + s * 0.8f64.sin()) * (r + 0.16), rf * 1.1), 0.03)); // knuckle plate
    }
    let arc: Vec<V3> = linspace(0.35, -2.2, 6).map(|t| c + w * (0.75 * gap) + (b * t.cos() + s * t.sin()) * (r + 0.05)).collect();
    o.push(add(even(&arc, rf * 1.1), 0.05));
}

/// Hand or foot of the mephit: a fat palm and digits with round, swollen ends. `bend`: how far they curl to the palm.
#[allow(clippy::too_many_arguments)]
fn paw(o: &mut Vec<Op>, c: V3, fwd: V3, palm: V3, s: f64, bend: f64, spread: f64, thumb: f64, cfg: &Cfg) {
    let m = basis(fwd, palm);
    let [x, n, f] = m.0;
    o.push(add(Ellipsoid(c, v(1.0, 0.55, 1.05) * s, m), 0.25));
    let r = cfg.pick(0.38, 0.5) * s.max(0.95);
    for i in [-1.0, 0.0, 1.0] {
        let a = c + x * (0.62 * i * s) + f * (0.55 * s);
        let d = (f + x * (spread * i)).unit();
        let b = a + (d - n * 0.12) * (0.85 * s);
        let e = b + (d + n * bend).unit() * (0.75 * s);
        let t = e + (d + n * (2.2 * bend)).unit() * (0.45 * s);
        o.push(add(Tube::new(&[a, b, e, t], &[r * 1.15, r, r * 0.95, r * 1.22], true), 0.08));
    }
    if thumb != 0.0 {
        let a = c + x * (0.7 * thumb * s) - f * (0.2 * s);
        let b = a + (x * thumb + f * 0.5 + n * 0.3).unit() * (0.85 * s);
        o.push(add(Tube::new(&[a, b, b + (f + x * (0.3 * thumb) + n * (0.8 * bend + 0.2)).unit() * (0.6 * s)], &[r * 1.2, r, r * 1.2], true), 0.1));
    }
}

/// The great helm's own frame: z up along its axis, -y to the front.
#[derive(Clone, Copy)]
struct Helm {
    c: V3,
    r: M3,
}

/// Half widths of the helm across and front to back, half its height.
const HELM: V3 = v(2.6, 2.9, 2.65);

impl Helm {
    fn p(&self, x: f64, y: f64, z: f64) -> V3 {
        self.c + self.r * v(x, y, z)
    }
    /// How far a point is outside the wall, in the helm's frame. The front runs out to a keel.
    fn wall(q: V3) -> f64 {
        let t = ((q[2] + HELM[2]) / (2.0 * HELM[2])).clamp(0.0, 1.0);
        let k = 1.02 - 0.09 * t * t;
        let y = if q[1] < 0.0 { q[1] * 0.97 } else { q[1] * 1.04 };
        let e = v(q[0] / (HELM[0] * k), y / (HELM[1] * k), 0.0);
        let round = (e.len() - 1.0) * HELM[0] * k;
        let keel = (q[0].abs() * 0.80 - q[1] * 0.60) - 0.672 * HELM[1] * k;
        smax(round, keel, 0.25)
    }
    /// Point on the wall at the angle t from the front (positive to the knight's left), at height z.
    fn on(&self, t: f64, z: f64, out: f64) -> V3 {
        let (mut a, mut b) = (0.5, 6.0);
        let q = |r: f64| v(r * t.sin(), -r * t.cos(), z);
        for _ in 0..30 {
            let m = (a + b) / 2.0;
            if Helm::wall(q(m)) < 0.0 { a = m } else { b = m }
        }
        self.c + self.r * q(a + out)
    }

    fn ops(self, o: &mut Vec<Op>, cfg: &Cfg) {
        let at = move |p: V3| {
            let q = self.r.inv(p - self.c);
            let w = Helm::wall(q);
            let x = q[0].abs();
            // riveted bands: rim above and below, the brow round the slit, the cross piece down the front
            let front = smoothstep(0.6, -0.2, q[1]);
            let band = |d: f64| smoothstep(0.08, -0.08, d);
            let up = band((q[2] - 2.35).abs() - 0.42).max(band((q[2] + 2.4).abs() - 0.32));
            let brow = band((q[2] - 0.75).abs() - 0.72) * front;
            let cross = band(x - 0.5) * front;
            let w = w - 0.2 * up.max(brow).max(cross);
            smax(w, q[2].abs() - HELM[2], 0.18)
        };
        let e = V3::splat(4.4);
        o.push(add(Func(at, self.c - e, self.c + e), 0.08));
        // eye slit on both sides of the keel, breaths under it
        for s in [-1.0, 1.0] {
            let pts: Vec<V3> = linspace(0.24, 1.0, 6).map(|t| self.on(s * t, 0.75, 0.1)).collect();
            o.push(sub(even(&pts, cfg.pick(0.34, 0.36)), 0.03));
            for row in 0..cfg.choose(3, 2) {
                for col in 0..cfg.choose(3, 2) {
                    let t = 0.42 + cfg.pick(0.23, 0.34) * f64::from(col) + 0.1 * f64::from(row % 2);
                    o.push(sub(Sphere(self.on(s * t, -0.55 - cfg.pick(0.56, 0.75) * f64::from(row), 0.1), cfg.pick(0.2, 0.26)), 0.02));
                }
            }
        }
        if !cfg.fdm {
            for i in 0..16 {
                let t = TAU * f64::from(i) / 16.0 + 0.19;
                o.push(add(Sphere(self.on(t, -2.38, 0.17), 0.2), 0.02));
            }
            for z in [-1.75, -1.05, -0.35] {
                for x in [-0.12, 0.12] {
                    o.push(add(Sphere(self.on(x, z, 0.16), 0.15), 0.02));
                }
            }
        }
    }
}

/// The knight from the breastplate up, both arms, the sword on the mud.
fn knight(o: &mut Vec<Op>, h: f64, helm: &Helm, shin: (V3, V3), cfg: &Cfg) {
    let a = |x: f64, y: f64, z: f64| v(x, y, h + z);
    // breastplate with a keel, gorget of mail
    o.push(add(Ellipsoid(a(0.0, 0.9, 1.0), v(3.9, 2.9, 2.9), M3::ID), 0.0));
    o.push(add(taper(&[a(0.0, -2.1, 0.2), a(0.0, -1.7, 2.2), a(0.0, -0.9, 3.2)], 0.42, 0.35), 0.35));
    let lo = helm.p(0.0, 0.0, -HELM[2]);
    let mail = Ellipsoid(lo - UP * 0.35, v(3.1, 2.7, 1.25), M3::ID);
    let c = lo;
    let weave = cfg.pick(0.1, 0.0);
    let links = move |p: V3| {
        let t = (p[0] - c[0]).atan2(p[1] - c[1]);
        let row = p[2] / 0.45;
        let odd = if row.floor() as i64 % 2 == 0 { 0.0 } else { PI };
        -weave * (row * TAU).sin().abs() * (0.6 + 0.4 * (t * 26.0 + odd).cos())
    };
    o.push(add(Displace(mail, links, 0.1), 0.12));
    // pauldrons: three lames, each under the one above
    for s in [-1.0, 1.0] {
        let m = rot(0.0, s * 24.0, 0.0);
        let c = a(s * 3.9, 0.6, 3.25);
        for (k, r) in [(0.0, 2.5), (1.0, 2.35), (2.0, 2.2)] {
            let q = c + m * v(s * 0.55 * k, 0.0, -0.75 * k);
            o.push(add(Ellipsoid(q, v(1.75, r, 1.55), m), 0.03));
            let edge: Vec<V3> = linspace(-1.9, 1.9, 13).map(|t| q + m * v(s * 1.68 * t.cos().max(-0.2), 0.99 * r * t.sin(), -0.3 - 0.25 * t.cos())).collect();
            o.push(add(even(&edge, cfg.pick(0.22, 0.3)), 0.05));
        }
    }
    let mut plate = |sh: V3, el: V3, wr: V3| {
        o.push(add(limb(&[sh, (sh + el) / 2.0, el], &[1.3, 1.2, 1.0], 6), 0.1));
        o.push(add(limb(&[el, el.lerp(wr, 0.35), wr], &[0.95, 1.12, 0.78], 6), 0.05));
        let d = (wr - el).unit();
        // elbow cop: a boss, a rim across the joint
        let across = ((el - sh).unit() + d).unit();
        o.push(add(Sphere(el, 1.22), 0.05));
        o.push(add(Ring(el, across, 1.2, 0.26), 0.05));
        o.push(add(Ring(el + across * 0.75, across, 1.0, 0.24), 0.05));
        o.push(add(Ring(el - across * 0.75, across, 1.0, 0.24), 0.05));
        o.push(add(Ring(el.lerp(wr, 0.3), d, 1.02, 0.24), 0.04));
        // flared cuff
        o.push(add(Tube::new(&[wr - d * 1.5, wr - d * 0.1], &[1.25, 0.82], true), 0.03));
        o.push(add(Ring(wr - d * 1.75, d, 1.08, 0.27), 0.04));
    };
    let (shin_c, shin_d) = shin;
    let hold = v(-0.75, -0.75, -0.25).perp(shin_d);
    let wr = shin_c + hold * 2.1 - UP * 0.35;
    plate(a(-4.6, 0.4, 2.6), a(-8.0, -3.1, 2.7), wr);
    let hilt = a(6.3, -7.1, 1.75);
    let blade = v(-1.0, -0.1, -0.09).unit();
    let wr2 = hilt + v(0.7, 1.75, 0.15);
    plate(a(4.6, 0.4, 2.4), a(7.8, -2.2, 1.6), wr2);
    grip(o, shin_c, shin_d, hold, 0.8, cfg);
    grip(o, hilt, blade, wr2 - hilt, 0.3, cfg);
    // sword: pommel, grip, cross guard, blade with a fuller
    o.push(add(Cone(hilt - blade * 1.9, hilt + blade * 1.7, 0.42, 0.42), 0.02));
    o.push(add(Sphere(hilt - blade * 2.1, 0.8), 0.03));
    let side = UP.cross(blade).unit();
    let flat = blade.cross(side);
    let g = hilt + blade * 1.75;
    o.push(add(Tube::new(&[g - side * 1.9 + blade * 0.35, g, g + side * 1.9 + blade * 0.35], &[0.5, 0.42, 0.5], true), 0.03));
    let long = 9.6;
    let point = cfg.pick(2.75, 4.2); // the point is blunt on FDM
    let (thick, ground, groove) = (cfg.pick(0.56, 0.72), cfg.pick(0.26, 0.18), cfg.pick(0.17, 0.12));
    let shape = move |p: V3| {
        let d = p - g;
        let (x, y, z) = (d.dot(blade), d.dot(side).abs(), d.dot(flat));
        let w = 0.95 * (1.0 - ((x - long + 2.6) / point).clamp(0.0, 1.0));
        let bevel = (z.abs() - thick) * 0.94 + ground * y;
        let fuller = groove * smoothstep(0.32, 0.12, y) * smoothstep(long - 2.4, long - 3.4, x);
        smax(bevel + fuller, (y - w).max(x - long).max(-x), 0.08)
    };
    let e = V3::splat(1.2);
    o.push(add(Func(shape, g.min(g + blade * long) - e, g.max(g + blade * long) + e), 0.02));
}

/// The knight's shield, stuck in the mud on a slant: a boss-less heater with a rim, a bend and rivets.
fn shield(o: &mut Vec<Op>, c: V3, r: M3, cfg: &Cfg) {
    let (half, relief, round) = (cfg.pick(0.47, 0.74), cfg.pick(0.2, 0.13), cfg.pick(0.12, 0.4));
    let at = move |p: V3| {
        let q = r.inv(p - c);
        // outline: straight above, two arcs that meet in the point below
        let x = q[0].abs();
        let arcs = if q[2] > 0.6 { x - 3.0 } else { (x + 3.6).hypot(q[2] - 0.6) - 6.6 };
        let edge = arcs.max(q[2] - 3.2);
        let bow = q[1] - 0.09 * q[0] * q[0];
        let rim = smoothstep(-0.75, -0.55, edge);
        let bend = smoothstep(0.75, 0.6, (q[0] * 0.8 + (q[2] - 0.3) * 0.6).abs());
        smax(bow.abs() * 0.88 - half - relief * rim.max(bend), edge, round)
    };
    let e = V3::splat(6.0);
    o.push(add(Func(at, c - e, c + e), 0.04));
    if !cfg.fdm {
        for (x, z) in [(-2.65, 2.85), (0.0, 2.87), (2.65, 2.85), (-2.65, 0.9), (2.65, 0.9)] {
            for s in [-1.0, 1.0] {
                o.push(add(Sphere(c + r * v(x, 0.09 * x * x + s * 0.6, z), 0.22), 0.02));
            }
        }
    }
}

/// Size of the head.
const K: f64 = 1.2;

/// The mephit's head: a toad's grin from ear to ear, tongue out, eyes half shut on top. -y of `r` is the front.
fn head(o: &mut Vec<Op>, late: &mut Vec<Op>, c: V3, r: M3, mud: &Runs, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| c + r * v(x, y, z) * K;
    let e = |x: f64, y: f64, z: f64, q: V3| Ellipsoid(p(x, y, z), q * K, r);
    o.push(mud.on_by(e(0.0, 0.25, 0.35, v(2.35, 2.0, 1.6)), 0.5, 0.8));
    o.push(add(e(0.0, -0.75, -0.05, v(2.2, 1.5, 0.95)), 0.5)); // upper lip and snout
    o.push(add(e(0.0, -0.6, -1.25, v(2.3, 1.78, 0.9)), 0.35)); // jaw
    o.push(mud.on(e(0.0, 0.1, -1.75, v(1.9, 1.5, 0.95)), 0.5)); // throat, a bag of mud
    for s in [-1.0, 1.0] {
        o.push(add(e(s * 1.95, -0.75, -0.45, v(0.62, 0.75, 0.8)), 0.3)); // cheeks pushed up by the grin
    }
    // mouth: a wide smile, open in the middle
    let smile: Vec<V3> = linspace(-1.0, 1.0, 13).map(|t| t * cfg.pick(1.0, 0.9)).map(|t| p(2.05 * t, -2.35 + 1.25 * t * t, -0.88 + 0.62 * t * t)).collect();
    let gape: Vec<f64> = linspace(-1.0, 1.0, 13).map(|t: f64| K * (0.12 + cfg.pick(0.42, 0.34) * (1.0 - t * t))).collect();
    late.push(sub(Tube::new(&smile, &gape, true), 0.06));
    late.push(sub(e(0.0, -1.35, -0.82, v(1.5, 1.2, cfg.pick(0.48, 0.42))), 0.08));
    // blunt teeth, no two alike
    for (x, up, ln) in [(-1.25, 1.0, 0.36), (-0.55, 1.0, 0.45), (0.95, 1.0, 0.42), (-0.95, -1.0, 0.3), (1.35, -1.0, 0.32)] {
        if cfg.fdm && f64::abs(x) > 1.0 {
            continue; // too close to the corner of the mouth
        }
        let t = x / 2.05;
        let q = p(x, -1.98 + 1.25 * t * t, -0.88 + 0.62 * t * t + up * 0.55);
        late.push(add(Cone(q, q - r * UP * (up * ln * K), cfg.pick(0.38, 0.46), cfg.pick(0.32, 0.46)), 0.05));
    }
    let tongue = spline(&[p(0.15, -1.1, -1.05), p(0.2, -2.1, -0.98), p(0.35, -2.65, -1.35), p(0.45, -2.6, -2.1), p(0.5, -2.45, -2.75)], 6);
    let n = tongue.len();
    let rs: Vec<f64> = linspace(0.0, 1.0, n).map(|t| cfg.pick(0.52, 0.68) + 0.2 * (PI * t).sin()).collect();
    late.push(add(Tube::new(&tongue, &rs, true), 0.05));
    if !cfg.fdm {
        late.push(sub(even(&tongue[8..n - 3].iter().map(|q| *q + r * v(0.0, -0.66, 0.12)).collect::<Vec<_>>(), 0.1), 0.05));
    }
    // flat nose
    late.push(add(e(0.0, -2.05, 0.2, v(0.68, 0.45, 0.4)), 0.2));
    for s in [-1.0, 1.0] {
        late.push(sub(Ellipsoid(p(s * 0.32, -2.5, 0.2), v(0.2, 0.35, 0.24), r * rot(0.0, s * 25.0, 0.0)), 0.04));
        // eyes: bulging, half under a heavy lid, looking down at its work
        let c = p(s * 1.18, -1.2, 1.35);
        late.push(add(Sphere(c, 0.95 * K), 0.15));
        late.push(sub(Sphere(c + r * v(s * 0.05, -0.92, -0.28) * K, 0.62 * K), 0.05));
        late.push(add(Sphere(c + r * v(0.0, -0.2, -0.1) * K, 0.78 * K), 0.02));
        late.push(sub(Sphere(c + r * v(-s * 0.05 + 0.1, -1.0, -0.36) * K, cfg.pick(0.26, 0.3)), 0.03));
        let lid: Vec<V3> = linspace(-1.25, 1.25, 9).map(|t| c + r * (v(t.sin(), -t.cos(), 0.12 - 0.08 * s * t) * (0.86 * K))).collect();
        late.push(add(even(&lid, cfg.pick(0.24, 0.32)), 0.08));
        let bag: Vec<V3> = linspace(-0.9, 0.9, 7).map(|t| c + r * (v(t.sin(), -t.cos(), -0.85 + 0.25 * t * t) * (0.84 * K))).collect();
        late.push(add(even(&bag, cfg.pick(0.17, 0.34)), 0.15));
        // ears: long, limp, with a drop at the tip
        let (e0, e1, e2) = (p(s * 1.9, 0.5, 0.7), p(s * 3.3, 0.75, 1.15), p(s * 4.5, 0.7, 0.05));
        late.push(add(FlatCone::new(e0, e1, 0.85, 1.12, cfg.pick(0.75, 1.05), UP).rounded(0.3), 0.25));
        late.push(add(FlatCone::new(e1, e2, 1.12, cfg.pick(0.35, 0.5), cfg.pick(0.72, 1.05), UP).rounded(0.3), 0.12));
        late.push(sub(Ellipsoid(e1.lerp(e2, 0.1) + r * v(0.0, -0.45, 0.0), v(1.25, cfg.pick(0.26, 0.1), 0.62), r * rot(0.0, s * 18.0, 0.0)), 0.1));
        drip(late, e2, 0.8, 0.38, cfg);
        // stubby horns
        let horn = spline(&[p(s * 0.75, 0.35, 1.7), p(s * 1.15, 0.65, 2.75), p(s * 0.95, 1.25, 3.55)], 6);
        late.push(add(taper(&horn, 0.68, cfg.pick(0.3, 0.5)), 0.15));
    }
    // a slump of mud over the scalp, running down between the eyes and behind
    late.push(mud.on(e(0.0, 0.7, 1.55, v(1.45, 1.35, 0.75)), 0.35));
    late.push(add(limb(&[p(0.05, -0.3, 2.05), p(0.0, -1.35, 1.75), p(-0.1, -1.85, 1.0)], &[0.65, 0.52, 0.46], 6), 0.2));
    late.push(add(Sphere(p(-0.1, -1.95, 0.95), 0.55), 0.1));
}

/// One wing: a strong upper bone, fingers that sag, skin between them with a ragged edge, mud dripping off it.
#[allow(clippy::too_many_arguments)]
fn wing(o: &mut Vec<Op>, mud: &Runs, root: V3, wrist: V3, tips: [V3; 3], foot: V3, cfg: &Cfg) {
    let (rb, rt) = (cfg.pick(0.62, 0.7), cfg.pick(0.38, 0.52));
    let elbow = root.lerp(wrist, 0.5) + v(0.0, 0.5, -0.7);
    let back = v(0.0, 0.7, 0.0);
    let line = |tip: V3, sag: f64| spline(&[wrist, wrist.lerp(tip, 0.5) + UP * sag + back * 0.6, tip], 8);
    let lines = [line(tips[0], 0.9), line(tips[1], 0.3), line(tips[2], 0.0)];
    let inner = spline(&[wrist, elbow.lerp(root, 0.4) - UP * 0.5, foot], 8);
    for (i, w) in [&lines[0], &lines[1], &lines[2], &inner].windows(2).enumerate() {
        let scallop = [0.26, 0.24, 0.2][i];
        o.push(mud.on_by(Sheet::new(w[0], w[1], scallop, v(0.0, 0.9, -0.2), cfg.pick(0.41, 0.56)), 0.1, 0.5));
    }
    let arm = spline(&[root, elbow, wrist], 8);
    o.push(mud.on_by(taper(&arm, 1.05, rb * 1.1), 0.3, 0.6));
    o.push(add(Sphere(wrist, rb * 1.35), 0.15));
    o.push(add(Cone(wrist, wrist + v(0.15 * wrist[0].signum(), -0.4, 1.3), 0.5, cfg.pick(0.3, 0.5)), 0.12)); // thumb claw
    for l in &lines {
        o.push(add(taper(l, rb, rt), 0.12));
        o.push(add(Sphere(l[8], rb * 0.98), 0.12)); // knuckle
    }
    o.push(add(taper(&inner[10..], 0.4, 0.55), 0.15));
    for (i, t) in tips.iter().enumerate() {
        drip(o, *t, 1.1 + 0.5 * ((i as f64 * 1.7).sin()), 0.42, cfg);
    }
    // gobs along the arm bone and out of the skin
    for (l, i, ln) in [(&lines[0], 5, 1.5), (&lines[1], 11, 1.2)] {
        drip(o, l[i] - UP * 0.2, ln, 0.4, cfg);
    }
}

/// The mephit on the helm. `seat` is the middle of the helm's top.
fn mephit(cfg: &Cfg, seat: V3, helm: &Helm, feet: [(V3, V3); 2], h: f64) -> (Vec<Op>, Vec<Op>, V3) {
    let mud = Runs::new(SEED + 10, 1.75, cfg.pick(0.26, 0.19));
    let a = |x: f64, y: f64, z: f64| seat + v(x, y, z);
    let (mut o, mut late) = (Vec::new(), Vec::new());
    o.push(mud.on(Ellipsoid(a(0.0, 0.55, 1.1), v(3.3, 2.9, 1.8), M3::ID), 0.1)); // rump spread over the helm
    o.push(mud.on(Ellipsoid(a(0.0, -0.75, 2.45), v(3.45, 3.0, 2.5), M3::ID), 0.6)); // paunch
    o.push(mud.on(Ellipsoid(a(0.0, 0.5, 4.7), v(2.5, 2.05, 1.9), M3::ID), 0.8)); // chest
    late.push(sub(Sphere(a(0.0, -3.85, 2.1), 0.36), 0.15)); // navel
    for s in [-1.0, 1.0] {
        o.push(mud.on(Ellipsoid(a(s * 1.15, -1.25, 4.5), v(1.2, 0.85, 0.8), rot(0.0, s * 14.0, 0.0)), 0.3)); // slack breast
    }
    // legs: knees up beside the paunch, feet flat on the pauldrons
    for (s, (ankle, fwd)) in [-1.0, 1.0].into_iter().zip(feet) {
        let (hip, knee) = (a(s * 2.1, 0.6, 1.3), a(s * 4.7, -1.5, 1.9));
        o.push(mud.on_by(limb(&[hip, hip.lerp(knee, 0.55) + UP * 0.2, knee], &[1.75, 1.5, 1.05], 6), 0.4, 0.8));
        o.push(mud.on_by(limb(&[knee, knee.lerp(ankle, 0.4) + v(s * 0.15, 0.35, 0.0), ankle], &[1.05, 1.1, 0.75], 6), 0.2, 0.6));
        o.push(mud.on(Ellipsoid(knee + v(s * 0.1, -0.1, 0.1), v(1.1, 1.05, 1.25), M3::ID), 0.3));
        paw(&mut o, ankle + fwd * 0.55 - UP * 0.15, fwd, -UP, 1.2, 0.45, 0.5, 0.0, cfg);
        drip(&mut o, knee + v(s * 0.5, -0.1, -0.4), 1.5, 0.42, cfg);
    }
    // left arm: down in front, the hand spread over the eye slit
    let palm = helm.on(0.6, 1.75, 0.5);
    let out = (palm - helm.p(0.0, 0.0, 1.75)).unit();
    let (sh, el) = (a(2.3, 0.2, 5.3), a(4.7, -3.4, 4.1));
    let wr = palm + out * 0.65 + v(0.4, -0.1, 1.1);
    o.push(mud.on_by(limb(&[sh, sh.lerp(el, 0.5) + UP * 0.2, el], &[1.3, 1.15, 0.98], 6), 0.4, 0.8));
    o.push(mud.on_by(limb(&[el, el.lerp(wr, 0.45) + v(0.15, -0.15, 0.0), wr], &[0.98, 1.0, 0.66], 6), 0.15, 0.6));
    paw(&mut o, palm, v(-0.12, 0.0, -1.0), -out, 1.25, 0.1, 0.5, -1.0, cfg);
    drip(&mut o, el - UP * 0.3, 1.3, 0.45, cfg);
    // what it has smeared on: over the slit, running down the face of the helm
    for (t, z0, z1, r) in [(0.22, 0.6, -0.9, 0.46), (0.55, 0.2, -2.2, 0.52), (0.85, 0.7, -0.9, 0.46), (1.15, 1.3, -1.6, 0.5)] {
        let pts: Vec<V3> = linspace(z0, z1, 6).map(|z| helm.on(t + 0.04 * (3.0 * z).sin(), z, 0.05)).collect();
        o.push(add(taper(&pts, r * 1.15, r * 0.8), 0.25));
        o.push(add(Sphere(pts[5], r * 1.02), 0.1));
    }
    // right arm: up, with a heap of mud in the palm
    let (sh, el, wr) = (a(-2.3, 0.4, 5.4), a(-5.0, 0.2, 5.9), a(-5.3, -1.0, 8.9));
    o.push(mud.on_by(limb(&[sh, sh.lerp(el, 0.5) - UP * 0.2, el], &[1.3, 1.15, 1.0], 6), 0.4, 0.8));
    o.push(mud.on_by(limb(&[el, el.lerp(wr, 0.45) + v(-0.2, 0.1, 0.0), wr], &[1.0, 1.02, 0.68], 6), 0.15, 0.6));
    let hand = wr + v(0.0, -0.35, 0.75);
    paw(&mut o, hand, v(0.05, -1.0, 0.35), v(0.0, 0.3, 1.0), 1.25, 0.75, 0.6, 1.0, cfg);
    let heap = Runs::new(SEED + 21, 2.0, 0.2);
    let g = hand + v(0.0, -0.35, 1.35);
    o.push(heap.on(Ellipsoid(g, v(1.8, 1.75, 1.3), M3::ID), 0.12));
    o.push(heap.on(Ellipsoid(g + v(0.15, 0.1, 0.95), v(1.0, 0.95, 0.8), M3::ID), 0.3));
    o.push(add(limb(&[g + v(0.1, 0.1, 1.4), g + v(0.2, 0.0, 2.1), g + v(-0.25, -0.1, 2.5)], &[0.6, 0.42, cfg.pick(0.32, 0.5)], 5), 0.2));
    for (x, y, ln) in [(-1.25, -0.3, 1.9), (1.2, -0.5, 1.4), (0.1, 1.2, 1.1)] {
        drip(&mut o, g + v(x, y, -0.5), ln, 0.45, cfg);
    }
    drip(&mut o, el - UP * 0.4, 1.7, 0.45, cfg);
    // tail: over the back of the helm and down the knight's back into the mud
    let tail = spline(&[a(0.2, 2.4, 0.9), helm.on(3.0, 1.6, 0.75), helm.on(2.7, -0.8, 0.7), helm.on(2.45, -2.9, 1.2), v(2.9, 4.6, h + 1.3), v(4.7, 5.0, h + 0.95)], 7);
    o.push(add(taper(&tail, 1.05, cfg.pick(0.5, 0.55)), 0.35));
    // runs of mud off the rump, down the helm
    for (i, (t, z)) in [(-1.35, -0.4), (-2.1, 0.3), (-2.75, -1.4), (1.7, -0.2), (2.15, 1.0)].into_iter().enumerate() {
        let pts: Vec<V3> = linspace(2.8, z, 6).map(|z| helm.on(t + 0.05 * (2.0 * z + i as f64).sin(), z, 0.05)).collect();
        o.push(add(taper(&pts, 0.62, 0.42), 0.25));
        o.push(add(Sphere(pts[5], 0.56), 0.1));
    }
    let r = rot(0.0, 0.0, 10.0) * rot(14.0, 0.0, 0.0) * rot(0.0, -7.0, 0.0);
    let hc = a(0.15, -0.95, 7.9);
    head(&mut o, &mut late, hc, r, &mud, cfg);
    // wings: the right one lifted with the arm, the left one hanging
    let w = |s: f64, x: f64, y: f64, z: f64| a(s * x, y, z);
    wing(&mut o, &mud, w(-1.0, 1.0, 1.8, 5.2), w(-1.0, 5.4, 4.0, 9.2), [w(-1.0, 10.4, 3.6, 10.6), w(-1.0, 10.3, 4.4, 5.6), w(-1.0, 7.2, 5.2, 2.6)], w(-1.0, 1.0, 2.6, 2.2), cfg);
    wing(&mut o, &mud, w(1.0, 1.0, 1.8, 5.2), w(1.0, 5.9, 4.0, 8.0), [w(1.0, 10.7, 3.2, 7.4), w(1.0, 9.8, 4.2, 2.9), w(1.0, 6.4, 5.0, 0.8)], w(1.0, 1.0, 2.6, 2.2), cfg);
    (o, late, hc)
}

/// A toad on its stone, looking up at the mephit. `s`: half its length.
fn toad(o: &mut Vec<Op>, c: V3, r: M3, s: f64, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| c + r * v(x, y, z) * s;
    let e = |x: f64, y: f64, z: f64, q: V3, t: M3| Ellipsoid(p(x, y, z), q * s, r * t);
    o.push(add(e(0.0, 0.15, 0.55, v(0.72, 0.95, 0.55), rot(-24.0, 0.0, 0.0)), 0.05));
    o.push(add(e(0.0, -0.65, 0.95, v(0.6, 0.55, 0.36), rot(-14.0, 0.0, 0.0)), 0.15));
    o.push(sub(even(&linspace(-1.0, 1.0, 7).map(|t| p(0.62 * t, -1.18 + 0.5 * t * t, 0.92)).collect::<Vec<_>>(), cfg.pick(0.09, 0.12)), 0.03));
    for x in [-1.0, 1.0] {
        o.push(add(Sphere(p(x * 0.38, -0.6, 1.24), 0.24 * s), 0.05));
        o.push(add(e(x * 0.72, 0.55, 0.32, v(0.3, 0.62, 0.34), rot(0.0, 0.0, x * 25.0)), 0.08));
        o.push(add(Tube::new(&[p(x * 0.55, -0.35, 0.5), p(x * 0.78, -0.5, 0.2), p(x * 0.72, -0.85, 0.02)], &[0.24 * s, cfg.pick(0.3, 0.55), cfg.pick(0.3, 0.55)], true), 0.08));
        o.push(add(Tube::new(&[p(x * 0.8, 0.8, 0.1), p(x * 1.0, 0.2, 0.02)], &[cfg.pick(0.33, 0.55); 2], true), 0.06));
    }
    if !cfg.fdm {
        for (x, y, z) in [(-0.3, 0.25, 1.08), (0.25, 0.05, 1.14), (0.05, 0.6, 0.9), (-0.45, 0.65, 0.75), (0.45, 0.5, 0.85)] {
            o.push(add(Sphere(p(x, y, z), 0.13 * s), 0.05));
        }
    }
}

/// The bog: mud in slow rings round the knight, a bank at the back with a toad, reeds, bubbles whole and burst.
fn bog(cfg: &Cfg, h: f64, r_top: f64) -> Vec<Op> {
    let a = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let (warp, fine) = (Noise2::new(3.2, SEED + 1), Noise2::new(1.1, SEED + 2));
    let level = move |x: f64, y: f64| {
        let r = (x / 1.35).hypot(y - 0.8) + 0.55 * warp.at(x, y);
        let near = smoothstep(9.5, 3.0, r);
        // folds with a sharp trough and a fat crest, as thick mud lies when something sinks in it
        let ring = (r * PI / 1.25).sin().abs().sqrt() - 0.62;
        let swell = 0.55 * smoothstep(5.0, 3.0, r);
        let bank = 0.9 * smoothstep(8.2, 10.6, y + 0.12 * x + 0.8 * warp.at(y, x));
        MUD + 0.36 * ring * (0.35 + 0.65 * near) + swell + bank + 0.05 * fine.at(x, y)
    };
    let mud = move |p: V3| {
        let r = p[0].hypot(p[1]);
        // the edge slumps over the rim of the base top
        let edge = smoothstep(r_top - 0.25, r_top - 2.0, r);
        smax((p[2] - h - level(p[0], p[1]) * edge + 0.25 * (1.0 - edge)) * 0.72, r - r_top + 0.15, 0.2)
    };
    let e = v(r_top, r_top, 0.0);
    let mut o = vec![add(Func(mud, -e + UP * (h - 0.6), e + UP * (h + 2.6)), 0.25)];
    // bubbles, and rings where one has burst
    for (x, y, r) in [(-2.4, -6.4, 0.85), (-3.7, -5.9, 0.55), (1.2, -4.4, 0.6), (9.2, 0.2, 0.7), (-9.3, 1.2, 0.8), (-8.8, 2.6, 0.5), (1.2, 8.6, 0.65), (0.8, -9.0, 0.55)] {
        o.push(add(Sphere(a(x, y, MUD + 0.15), r), 0.08));
    }
    for (x, y, r) in [(2.6, -5.6, 0.85), (-6.4, -7.0, 0.8), (-0.4, 7.6, 0.8)] {
        o.push(add(Ring(a(x, y, MUD + 0.3), UP, r, cfg.pick(0.32, 0.55)), 0.12));
        o.push(sub(Sphere(a(x, y, MUD + 0.75), 0.62 * r), 0.12));
    }
    // bank: stones, the toad
    let nz = Arc::new(Noise3::new(1.2, SEED + 5));
    for (x, y, z, r) in [(8.6, 4.4, 0.8, 1.75), (9.6, 2.2, 0.5, 0.9), (6.7, 6.6, 1.0, 1.0), (-9.4, 5.6, 0.7, 0.9), (0.9, 10.3, 1.0, 0.9), (-2.4, 10.2, 1.0, 0.7), (-10.1, -3.2, 0.4, 0.8)] {
        let nz = nz.clone();
        o.push(add(Displace(Ellipsoid(a(x, y, z), v(r, 0.85 * r, 0.7 * r), rot(8.0, 0.0, 47.0 * x)), move |p: V3| 0.3 * nz.at(p), 0.3), 0.12));
    }
    toad(&mut o, a(8.5, 4.2, 1.85), rot(0.0, 0.0, -50.0), cfg.pick(1.5, 1.7), cfg);
    // reed mace: stems, brown heads, long bent leaves
    for (x, y, top, lx, ly) in [(4.6, 9.2, 10.6, 0.7, 0.5), (3.2, 9.7, 8.0, -0.6, 0.4), (5.9, 8.6, 7.2, 1.3, 0.2)] {
        let (q, t) = (a(x, y, 0.6), a(x + lx, y + ly, top));
        let m = q.lerp(t, 0.55) - v(lx, ly, 0.0) * 0.25;
        let l = spline(&[q, m, t], 8);
        let n = l.len();
        let r = cfg.pick(0.46, 0.55);
        o.push(add(even(&l, r), 0.12));
        o.push(add(Cone(l[n - 7], l[n - 2], 0.85, 0.8), 0.04));
        o.push(add(Cone(l[n - 1], l[n - 1] + (l[n - 1] - l[n - 2]).unit() * 0.7, r, cfg.pick(0.32, 0.5)), 0.05));
    }
    for (x, y, dx, dy, z, over) in [(3.9, 9.3, -2.6, 0.2, 5.2, 0.6), (5.2, 9.1, 2.4, -0.5, 5.6, 1.2), (4.2, 9.8, -0.4, 0.5, 6.6, 0.2), (6.3, 8.2, 2.0, -1.2, 3.6, 0.9)] {
        let l = spline(&[a(x, y, 0.5), a(x + 0.3 * dx, y + 0.3 * dy, 0.65 * z), a(x + 0.72 * dx, y + 0.72 * dy, z), a(x + dx, y + dy, z - over)], 5);
        let side = v(-dy, dx, 0.0).unit();
        for (i, w) in l.windows(2).enumerate() {
            let wide = |i: usize| cfg.pick(0.72, 0.8) * (1.0 - (i as f64 / (l.len() - 1) as f64).powi(3)) + cfg.pick(0.36, 0.5) * (i as f64 / (l.len() - 1) as f64).powi(3);
            o.push(add(FlatCone::new(w[0], w[1], wide(i), wide(i + 1), cfg.pick(0.66, 1.02), side).rounded(0.25), 0.03));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let a = |x: f64, y: f64, z: f64| v(x, y, h + z);
    // the helm is pushed forward and to one side under the weight
    let helm = Helm { c: a(0.0, 0.3, 6.5), r: rot(0.0, 0.0, -6.0) * rot(6.0, 0.0, 0.0) * rot(0.0, 4.0, 0.0) };
    let seat = helm.p(0.0, 0.0, HELM[2]);
    let feet = [(a(-4.0, -0.5, 5.5), v(-0.25, -1.0, -0.22).unit()), (a(4.0, -0.5, 5.5), v(0.3, -1.0, -0.22).unit())];
    let (body, late, head) = mephit(cfg, seat, &helm, feet, h);
    let (knee, ankle) = (seat + v(-4.7, -1.5, 1.9), feet[0].0);
    let shin = (knee.lerp(ankle, 0.58) + v(-0.1, 0.2, 0.0), (knee - ankle).unit());

    let mut o = bog(cfg, h, r_top);
    let mut armor = Vec::new();
    helm.ops(&mut armor, cfg);
    knight(&mut armor, h, &helm, shin, cfg);
    shield(&mut armor, a(-5.6, 7.3, 3.0), rot(0.0, 0.0, 205.0) * rot(-16.0, 0.0, 0.0) * rot(0.0, 20.0, 0.0), cfg);
    o.extend(armor);
    o.extend(body);
    o.extend(late);

    let mut f = Field::from_ops(&o, cfg.vox(0.117), 0.6);
    f.map(|p, d| {
        let low = if p[2] < h + 0.45 { p[0].hypot(p[1]) - (r_top - 0.2) } else { f64::NEG_INFINITY };
        d.max(h - 0.6 - p[2]).max(low)
    });
    f.fill_voids();
    let crown = f.surface_point(head, UP, 6.0).map_or(0.0, |p| p[2] - h);
    let solid = textured_base(DIAM, Style::Earth, SEED, cfg)?.union(&f.to_solid()?);
    let mut parts = solid.decompose();
    if parts.len() > 1 {
        parts.retain(|p| p.volume() > 1.0);
    }
    Ok(Built { pieces: vec![("", Manifold::batch_union(&parts))], info: vec![("height", crown)] })
}

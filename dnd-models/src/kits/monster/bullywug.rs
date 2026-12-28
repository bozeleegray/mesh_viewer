//! Frog folk: the limbs, head and warty skin of the Bullywug (`bullywug.py`), and the reed bed they stand in
//! (`lizardfolk.py`).
use crate::Cfg;
use crate::geom::{M3, V3, basis, linspace, rot, smoothstep, v};
use crate::kits::common::arange;
use crate::kits::limbs::FlatCone;
use crate::kits::monster::kobold::catmull;
use crate::kits::monster::num::Cells;
use crate::kits::parts::{Panel, membrane, polyline};
use crate::kits::{biped, ghoul};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Op, Sphere, add};
use rayon::prelude::*;
use std::f64::consts::PI;

/// Frog leg as swept elliptical sections: a heavy thigh splayed out and forward to the knee, bellying a
/// third of the way down; the shank folding back to the ankle with a calf belly behind the shin; a low
/// kneecap. Consecutive sections close in ellipsoidal caps, so the joints need no balls.
pub fn leg_ops(cfg: &Cfg, hip: V3, knee: V3, ankle: V3, disp: impl Fn(V3) -> f64 + Clone + Send + Sync + 'static, amp: f64) -> Vec<Op> {
    let th = knee - hip;
    let sh = ankle - knee;
    let mut ops = vec![add(Displace(ghoul::seg(cfg, hip, knee, v(0.0, -0.3, 1.0), &[[0.0, 1.55, 1.6, 0.0], [0.35, 1.65, 1.8, 0.15], [0.7, 1.22, 1.28, 0.06], [1.0, 0.9, 0.92, 0.0]], None), disp.clone(), amp), 0.6), add(Displace(ghoul::seg(cfg, knee, ankle, v(0.0, -1.0, -0.6), &[[0.0, 0.92, 0.95, 0.0], [0.3, 0.98, 1.12, -0.2], [0.7, 0.72, 0.76, -0.06], [1.0, 0.6, 0.6, 0.0]], None), disp.clone(), amp), 0.4)];
    let mut kf = th.cross(sh).cross(th).unit(); // kneecap faces away from the fold
    if kf.dot(sh - th) > 0.0 {
        kf = -kf;
    }
    ops.push(add(Ellipsoid(knee + kf * 0.45, v(0.7, 0.55, 0.75), basis(th, kf)), 0.35));
    // outer thigh muscle: a long low mass along the outside of the thigh
    let out = v((hip[0] + 1e-09).signum(), 0.0, 0.3).unit();
    ops.push(add(Displace(Ellipsoid(hip + (knee - hip) * 0.42 + out * 0.55, v(1.0, 0.9, 1.7), basis(th, out)), disp.clone(), amp), 0.6));
    ops
}

/// Long webbed frog foot from the ankle: a tarsus down to the heel, a sole, an inner metatarsal
/// tubercle, four splayed, tapering two-jointed toes with flattened adhesive disc pads, and scalloped
/// webbing between them lying on the ground.
pub fn webbed_foot(cfg: &Cfg, ops: &mut Vec<Op>, ankle: V3, fwd: V3, g: f64, s: f64) {
    let fw = v(fwd[0], fwd[1], 0.0).unit();
    let sd = fw.cross(v(0.0, 0.0, 1.0));
    let up = v(0.0, 0.0, 1.0);
    let a = ankle;
    let inner = v(1.0, 0.0, 0.0) * -a[0].signum();
    let heel = v(a[0], a[1], g + 0.55) - fw * 0.2;
    let ball = v(a[0], a[1], g + 0.45) + fw * 1.7 * s;
    ops.push(add(ghoul::seg(cfg, a, heel, fw, &[[0.0, 0.62, 0.62, 0.0], [1.0, 0.55, 0.5, 0.0]], None), 0.3));
    ops.push(add(Ellipsoid(heel + (ball - heel) * 0.5, v(0.92, 1.45, 0.45) * s, basis(up, fw)), 0.35)); // sole
    let tub = heel + (ball - heel) * 0.55 + inner * 0.75 * s + v(0.0, 0.0, -0.05);
    ops.push(add(Ellipsoid(tub, v(0.42, 0.62, 0.32), basis(up, fw)), 0.15)); // inner metatarsal tubercle
    let mut toes = Vec::new();
    let r = cfg.pick(0.34, 0.5) * s;
    let pr = cfg.pick(0.44, 0.58) * s;
    for [ang, mut ln] in [[-44.0_f64, 2.2_f64], [-15.0, 2.9], [13.0, 3.2], [39.0, 2.5]] {
        let t = ang.to_radians();
        let dv = (fw * t.cos() + sd * t.sin()).unit();
        ln *= s;
        let p0 = ball + dv * 0.3;
        let k1 = p0 + dv * ln * 0.55 + up * 0.1;
        let tip = p0 + dv * ln - up * 0.12;
        ops.push(add(ghoul::seg(cfg, p0, k1, up, &[[0.0, r * 1.3, r * 1.05, 0.0], [0.5, r * 1.02, r * 0.88, 0.0], [1.0, r * 1.0, r * 0.9, 0.02]], None), 0.12));
        ops.push(add(ghoul::seg(cfg, k1, tip, up, &[[0.0, r * 0.98, r * 0.88, 0.0], [1.0, r * 0.8, r * 0.72, 0.0]], None), 0.06));
        ops.push(add(Ellipsoid(tip + dv * 0.15 - up * 0.04, v(pr, pr * 1.08, pr * 0.55), basis(up, dv)), 0.07)); // disc pad
        toes.push([p0, k1, tip]);
    }
    let t_web = cfg.pick(0.6, 1.0);
    for (aa, bb) in toes.windows(2).map(|w| (w[0], w[1])) {
        let edge = |q: [V3; 3]| polyline(&q.map(|q| q - up * 0.1));
        ops.extend(membrane(edge(aa), edge(bb), Panel { t: t_web, nu: 8, nv: 4, scallop: cfg.pick(0.4, 0.32), hint: up, ..Panel::default() }));
    }
}

/// Lean arm as swept elliptical sections: a deltoid-capped upper arm, a forearm swelling below the
/// elbow and slimming to the wrist.
pub fn arm_ops(cfg: &Cfg, sh: V3, el: V3, wr: V3, disp: impl Fn(V3) -> f64 + Clone + Send + Sync + 'static, amp: f64) -> Vec<Op> {
    let fr = v(0.0, -1.0, 0.2);
    let mut ops = vec![add(Displace(ghoul::seg(cfg, sh, el, fr, &[[0.0, 1.0, 1.0, 0.0], [0.3, 0.92, 0.96, 0.06], [1.0, 0.64, 0.66, 0.0]], None), disp.clone(), amp), 0.45), add(Displace(ghoul::seg(cfg, el, wr, fr, &[[0.0, 0.66, 0.68, 0.0], [0.3, 0.76, 0.72, 0.04], [1.0, 0.5, 0.45, 0.0]], None), disp.clone(), amp), 0.3)];
    // deltoid
    ops.push(add(Ellipsoid(sh + (el - sh).unit() * 0.35, v(1.05, 0.95, 1.05), basis(el - sh, v(0.0, -1.0, 0.0))), 0.4));
    ops
}

/// Wide flat frog head on the shoulders: cranium, broad snout, a lower jaw set back under the lip, an
/// inflated vocal sac, eye turrets.
pub fn head_ops(hc: V3, disp: impl Fn(V3) -> f64 + Clone + Send + Sync + 'static, amp: f64) -> Vec<Op> {
    let pp = |q: V3| hc + q;
    // cranium snout lower jaw, set back under the upper lip vocal sac
    let mut ops = vec![add(Displace(Ellipsoid(pp(v(0.0, 0.6, 0.35)), v(3.15, 2.8, 1.85), M3::ID), disp.clone(), amp), 1.1), add(Displace(Ellipsoid(pp(v(0.0, -1.75, 0.05)), v(2.75, 1.95, 1.4), rot(-6.0, 0.0, 0.0)), disp.clone(), amp), 0.7), add(Ellipsoid(pp(v(0.0, -0.85, -0.95)), v(2.85, 2.4, 1.0), M3::ID), 0.5), add(Ellipsoid(pp(v(0.0, -1.4, -2.0)), v(2.0, 1.6, 1.25), rot(-12.0, 0.0, 0.0)), 0.35)];
    for sx in [-1.0, 1.0] {
        ops.push(add(Displace(Sphere(pp(v(sx * 1.75, -0.95, 1.7)), 1.28), disp.clone(), amp), 0.55)); // eye turret
        ops.push(add(Ellipsoid(pp(v(sx * 2.6, 0.55, -0.45)), v(0.75, 1.1, 0.8), M3::ID), 0.5)); // jaw hinge / cheek
    }
    ops
}

/// Toad mouth (a fine lip line under an overhanging upper lip, curving down at the corners to fleshy
/// mouth corners), eyes with lids and horizontal pupils, nostrils on raised rims, rimmed tympana under
/// supratympanic folds. Returns the eye centres, lip line points and tympanum centres.
pub fn head_details(cfg: &Cfg, f: &mut Field, hc: V3) -> [Vec<V3>; 3] {
    let pp = |q: V3| hc + q;
    let up = v(0.0, 0.0, 1.0);
    // the gape: nearly straight across the snout, curving down behind the eyes to the corners
    let mut lip = Vec::new();
    for a in linspace(186.0, 354.0, 33).map(f64::to_radians) {
        let s = a.cos().abs(); // 0 at the front, 1 at the sides
        let z = -0.32 - 0.12 * s * s - 0.62 * smoothstep(0.72, 1.0, s);
        let d = v(a.cos(), a.sin(), 0.0);
        if let Some(q) = f.surface_point(pp(v(0.0, -0.4, z)), d, 5.0) {
            lip.push((q, d));
        }
    }
    let pts = lip.iter().copied().map(|(q, _)| q).collect::<Vec<_>>();
    let rg = cfg.pick(0.13, 0.3);
    // upper lip: a soft rolled overhang just above the line, all along it
    // (FDM: a broad low roll set well back, so the lip above the wider groove stays a solid lip)
    let V3([ru, lo, bk]) = cfg.choose(v(0.26, 0.2, 0.12), v(0.55, 0.45, 0.45));
    for ((aa, da), (b, db)) in lip.windows(2).map(|w| (w[0], w[1])) {
        if (b - aa).len() < 1.2 {
            f.add(Cone(aa + up * lo - da * bk, b + up * lo - db * bk, ru, ru), cfg.pick(0.18, 0.3));
        }
    }
    let go = cfg.pick(0.0, 0.18); // FDM: the wide groove rides higher out of the skin, a shallow lip line
    for ((aa, da), (b, db)) in lip.windows(2).map(|w| (w[0], w[1])) {
        if (b - aa).len() < 1.2 {
            f.sub(Cone(aa + da * go - up * 0.02, b + db * go - up * 0.02, rg, rg), cfg.pick(0.04, 0.1));
        }
    }
    for (q, d) in [lip[0], lip[lip.len() - 1]] {
        // fleshy mouth corners, the line tucking into a crease
        f.add(Ellipsoid(q + v(0.0, 0.25, -0.22) - d * 0.12, v(0.42, 0.62, 0.42), rot(-25.0, 0.0, 0.0)), 0.22);
        f.sub(Sphere(q + v(0.0, -0.05, 0.0), rg * 1.3), 0.05);
    }
    let mut eyes = Vec::new();
    let mut tymps = Vec::new();
    for sx in [-1.0, 1.0] {
        // eye: a ball bulging out of the turret, heavy upper lid, thin lower lid, horizontal pupil
        let ne = v(sx * 0.55, -0.6, 0.6).unit();
        let tc = pp(v(sx * 1.75, -0.95, 1.7));
        let ec = tc + ne * 0.55;
        f.sub(Sphere(ec + ne * 0.3, 0.98), 0.1);
        f.add(Sphere(ec, 0.95), 0.03);
        let mm = basis(ne, up); // columns: across, up, out
        f.add(Ellipsoid(ec + mm * v(0.0, 0.5, 0.2), v(0.95, 0.45, 0.62), mm), 0.12); // upper lid
        if !cfg.fdm {
            f.add(Ellipsoid(ec + mm * v(0.0, -0.55, 0.25), v(0.8, 0.22, 0.45), mm), 0.08); // lower lid
            let pc = ec + ne * 0.93;
            f.sub(Cone(pc - mm.0[0] * 0.35, pc + mm.0[0] * 0.35, 0.07, 0.07), 0.02); // horizontal pupil
        }
        eyes.push(ec);
        // nostrils on raised rims at the snout tip
        let q = f.surface_point(pp(v(sx * 0.45, -2.4, 0.3)), v(sx * 0.2, -0.7, 0.7).unit(), 4.0);
        if let Some(q) = q {
            f.add(Sphere(q - v(0.0, 0.0, 0.08), cfg.pick(0.3, 0.45)), 0.1);
            f.sub(Sphere(q + v(0.0, -0.05, 0.18), cfg.pick(0.14, 0.25)), 0.04);
        }
        // tympanum disc behind the eye
        let nt = v(sx * 1.0, 0.25, 0.1).unit();
        if let Some(q) = f.surface_point(pp(v(sx * 0.5, 0.35, 0.2)), nt, 5.0) {
            tymps.push(q);
            let mt = basis(nt, up);
            f.add(Ellipsoid(q - nt * 0.12, v(0.85, 0.85, 0.28), mt), 0.12); // tympanic ring
            f.sub(Ellipsoid(q + nt * 0.24, v(0.62, 0.62, 0.3), mt), 0.05); // drum
            if !cfg.fdm {
                f.add(Sphere(q - nt * 0.02, 0.16), 0.04); // papilla
            }
            // supratympanic fold: from behind the eye over the drum and down toward the shoulder
            let fold = vec![pp(v(sx * 2.0, 0.0, 1.45)), q + up * 1.0 + nt * 0.05, q + up * 0.55 + v(0.0, 1.0, 0.0), q + v(0.0, 1.6, -0.9)];
            let mut fp = Vec::new();
            for p in catmull(&fold, 3) {
                if let Some(ss) = f.surface_point(p - nt * 1.2, nt + up * 0.3, 3.0) {
                    fp.push(ss);
                }
            }
            let rf = cfg.pick(0.26, 0.5);
            biped::tube(f, &fp, &(0..fp.len()).map(|i| if !cfg.fdm { rf * (0.7 + 0.3 * (PI * i as f64 / (fp.len() as f64 - 1.0).max(1.0)).sin()) } else { rf }).collect::<Vec<_>>(), 0.15, false);
        }
    }
    [eyes, pts, tymps]
}

/// Toad skin displaced into the surface: low flattened warts of mixed sizes sunk into the skin (each
/// with a faint moat), smaller warts and fine granules between them and a low lumpy swell, all laid by a
/// domain-warped jittered Voronoi so nothing repeats. Warts are densest on the back, head and outer
/// limbs, thin down the flanks, stop at the feet, and leave the belly, throat and vocal sac with fine
/// granules only; the eyes stay smooth, the lips, tympana and parotoids wart-free.
pub fn toad_skin(cfg: &Cfg, f: &mut Field, hh: f64, hc: V3, [eyes, lip, tymps]: &[Vec<V3>; 3], glands: &[(V3, V3, M3)], seed: u64, gear: &[V3]) {
    let band = 0.45;
    // region weights from the normals of a blurred copy of the field: the raw gradient flips across the
    // medial axis of every crease, which would tear the relief there
    let mut soft = f.like();
    soft.d = f.d.par_iter().map(|d| d.clamp(-2.0, 2.0)).collect();
    soft.blur(0.45 / f.h);
    let [_, ny, nz] = f.n;
    let pts = f.near_surface(band);
    let normal = |i: usize| {
        let at = [i / (ny * nz), i / nz % ny, i % nz];
        let step = |k: usize, far: bool| {
            let mut q = at;
            q[k] = if far { (q[k] + 2).min(f.n[k] - 1) } else { q[k].saturating_sub(2) };
            f64::from(soft.d[(q[0] * ny + q[1]) * nz + q[2]])
        };
        let g = v(step(0, true) - step(0, false), step(1, true) - step(1, false), step(2, true) - step(2, false));
        g / (g.len() + 1e-9)
    };
    let near = |line: Vec<V3>| (!line.is_empty()).then(|| Cells::new(&line, 0.5));
    let lip = near(if lip.is_empty() { Vec::new() } else { catmull(lip, 4) });
    // under the belt and baldric
    let gear = near(gear.windows(2).filter(|w| (w[1] - w[0]).len() < 3.0).flat_map(|w| linspace(0.0, 1.0, 6).map(|t| w[0] + (w[1] - w[0]) * t)).collect());
    let ss = smoothstep;
    let least = |q: &[V3], p: V3| q.iter().map(|&e| (p - e).len()).fold(f64::INFINITY, f64::min);
    // how much of the belly, how many warts, how much relief of any kind and of warts there is at p
    let regions = |p: V3, n: V3| {
        let V3([x, _, z]) = p;
        let belly = ss(-0.1, -0.55, n[1]) * ss(hh + 6.2, hh + 7.4, z) * ss(hc[2] - 0.2, hc[2] - 1.0, z) * ss(3.7, 2.5, x.abs());
        let dorsal = n[1].max(n[2]).max(0.85 * n[0].abs()).clamp(0.0, 1.0);
        let dens = (0.3 + 0.7 * dorsal) * (1.0 - belly) * ss(hh + 1.3, hh + 2.4, z);
        let eye = least(eyes, p);
        let (mut calm, mut keep) = (ss(1.0, 1.25, eye), ss(1.35, 1.8, eye));
        if !tymps.is_empty() {
            let d = least(tymps, p);
            keep *= ss(0.85, 1.25, d);
            calm *= ss(0.6, 0.8, d);
        }
        if let Some(lip) = &lip {
            let [(_, d)] = lip.nearest_within(p, 0.7);
            keep *= ss(0.3, 0.65, d);
            calm *= ss(0.12, 0.3, d);
        }
        if let Some(gear) = &gear {
            let [(_, d)] = gear.nearest_within(p, 1.4);
            keep *= ss(0.75, 1.3, d);
        }
        for &(c, axes, m) in glands {
            // parotoids: pores, not warts
            keep *= ss(0.85, 1.2, m.inv(p - c).zip(axes, |a, b| a / b).len());
        }
        [belly, dens, calm, keep]
    };
    // domain warp so the cells are irregular, not a lattice of round bumps
    let warp = [41, 42, 43].map(|s| Noise3::new(0.9, seed + s));
    let warped = |p: V3, sp: f64| p + V3(std::array::from_fn(|k| warp[k].at(p))) * 0.35 * sp;
    let warts = |sp: f64, frac: f64, r: [f64; 2], a: [f64; 2], salt: u64, moat: f64| {
        let sites = Sites::new(pts.par_iter().map(|&p| warped(p, sp)), sp, 0.42, salt);
        // the highest of the nearest sites' flat-topped, steep-sided, oval domes, so the relief is continuous where
        // cells meet; a site is a wart where its random value is under frac * density (soft edge)
        move |p: V3, dens: f64| {
            let heights = sites.at(warped(p, sp)).map(|(rel, hv)| {
                let (h2, h3) = ((hv * 7.31).fract(), (hv * 13.17).fract());
                let ang = h3 * PI;
                let along = rel.dot(v(ang.cos(), ang.sin(), (ang * 1.7).cos()).unit()); // stretched along a direction of its own
                let across2 = (rel.dot(rel) - along * along).max(0.0);
                let q = ((along / (1.0 + 0.45 * h3)).powi(2) + across2).sqrt() / ((r[0] + (r[1] - r[0]) * h2) * sp);
                let top = (1.0 - q * q).clamp(0.0, 1.0).powf(0.6);
                let a = a[0] + (a[1] - a[0]) * h2;
                ss(frac * dens + 0.04, frac * dens - 0.04, hv) * (a * top - moat * a * (-((q - 1.05) / 0.18).powi(2)).exp())
            });
            heights.iter().copied().fold(f64::MIN, f64::max) + heights.iter().copied().fold(0.0, f64::min)
        }
    };
    let swell = Noise3::new(1.6, seed + 44);
    let lumps = |p: V3, belly: f64| 0.06 * swell.at(p) * (0.4 + 0.6 * (1.0 - belly));
    let relief: Box<dyn Fn(V3, V3) -> f64 + Sync> = if cfg.fdm {
        let large = warts(1.8, 0.85, [0.32, 0.44], [0.15, 0.27], seed + 45, 0.1);
        Box::new(move |p, n| {
            let [belly, dens, calm, keep] = regions(p, n);
            calm * (keep * large(p, dens) + lumps(p, belly))
        })
    } else {
        let large = warts(1.15, 0.9, [0.28, 0.46], [0.1, 0.24], seed + 45, 0.1);
        let small = warts(0.6, 0.8, [0.3, 0.42], [0.05, 0.09], seed + 46, 0.06);
        let grains = Sites::new(pts.par_iter().copied(), 0.3, 0.4, seed + 47);
        Box::new(move |p, n| {
            let [belly, dens, calm, keep] = regions(p, n);
            let least = grains.at(p)[0].0.len() / (0.48 * 0.3);
            let gran = 0.035 * (1.0 - least * least).clamp(0.0, 1.0).sqrt() - 0.012;
            calm * (keep * large(p, dens).max(small(p, dens)) + gran * (0.7 + 0.3 * belly) + lumps(p, belly))
        })
    };
    let node = |i: usize| f.lo + V3([i / (ny * nz), i / nz % ny, i % nz].map(|k| f.h * k as f64));
    let d = f.d.par_iter().enumerate();
    let d = d.map(|(i, &d)| if f64::from(d.abs()) < band { (f64::from(d) - relief(node(i), normal(i))) as f32 } else { d }).collect();
    drop(relief);
    f.d = d;
}

/// Places scattered over a grid of `sp`, each moved by up to `jit` of it at random, with a random value for each.
struct Sites {
    cells: Cells,
    pts: Vec<V3>,
    value: Vec<f64>,
}

impl Sites {
    /// The grid covers all of `over`.
    fn new(over: impl ParallelIterator<Item = V3>, sp: f64, jit: f64, seed: u64) -> Sites {
        let none = (V3::splat(f64::INFINITY), V3::splat(f64::NEG_INFINITY));
        let (lo, hi) = over.map(|p| (p, p)).reduce(|| none, |a, b| (a.0.min(b.0), a.1.max(b.1)));
        let along = |k: usize| arange(lo[k] - sp, hi[k] + sp, sp).collect::<Vec<_>>();
        let (xs, ys, zs) = (along(0), along(1), along(2));
        let mut rng = Rng::new(seed);
        let mut pts = Vec::with_capacity(xs.len() * ys.len() * zs.len());
        for &x in &xs {
            for &y in &ys {
                for &z in &zs {
                    let off = [0; 3].map(|_| rng.uniform(-jit, jit) * sp);
                    pts.push(v(x, y, z) + V3(off));
                }
            }
        }
        let value = rng.uniforms(0.0, 1.0, pts.len());
        Sites { cells: Cells::new(&pts, sp), pts, value }
    }
    /// The six nearest to p, the nearest first: the way from each to p, and its value.
    fn at(&self, p: V3) -> [(V3, f64); 6] {
        self.cells.nearest::<6>(p).map(|(i, _)| (p - self.pts[i], self.value[i]))
    }
}

/// Strap leaf along pts: flat blade tapering from half width w0 to w1, broad side facing `face`.
fn blade_ops(pts: &[V3], w0: f64, w1: f64, t: f64, face: V3, k: f64) -> Vec<Op> {
    let pp = catmull(pts, 4);
    let n = pp.len();
    let ws = (0..n).map(|i| w0 + (w1 - w0) * (i as f64 / (n as f64 - 1.0)).powf(1.3)).collect::<Vec<_>>();
    let mut ops = Vec::new();
    for i in 0..n - 1 {
        let tg = pp[i + 1] - pp[i];
        let mut side = tg.cross(face);
        if side.len() < 1e-06 {
            side = tg.cross(v(1.0, 0.0, 0.0));
        }
        ops.push(add(FlatCone::new(pp[i], pp[i + 1], ws[i], ws[i + 1], t, side).rounded((t * 0.3).min(0.15)), k));
    }
    ops
}

/// Reed bed: tapering, gently bowed stems, some topped by cattail heads with a spike, others
/// ending in fine points; strap leaves sheathing the stems and arching out, one bent over.
pub fn reed_clump_ops(cfg: &Cfg, c: [f64; 2], hh: f64, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed + 5);
    let c = v(c[0], c[1], hh);
    let mut ops = vec![add(Ellipsoid(c + v(0.0, 0.0, -0.35), v(2.6, 2.1, 0.75), rot(0.0, 0.0, 30.0)), 0.3)]; // mud hummock
    let t_leaf = cfg.pick(0.72, 1.1);
    let stems = [([0.5, 1.0], 9.4, true), ([-0.6, -0.1], 8.0, true), ([1.2, -0.7], 6.6, false), ([-1.3, 1.3], 7.3, false), ([0.1, -1.4], 5.4, true), ([-1.7, -0.9], 4.8, false)];
    for (j, ([dx, dy], ln, cattail)) in stems.into_iter().enumerate() {
        let b0 = c + v(dx, dy, -0.3);
        let lean_r = v(dx * 0.07 + rng.uniform(-0.08, 0.08), dy * 0.05 + rng.uniform(-0.05, 0.1), 1.0).unit();
        let bow = (lean_r.cross(v(0.0, 0.0, 1.0)) + v(0.0, 0.0, 0.001)).unit() * rng.uniform(-0.5, 0.5);
        let pts = [0.0, 0.35, 0.7, 1.0].into_iter().map(|t| b0 + lean_r * ln * t + bow * (t * t)).collect::<Vec<_>>();
        let pp = catmull(&pts, 4);
        let m = pp.len();
        let r_tip = cfg.r_feature(0.3);
        let rs = (0..m)
            .map(|i| cfg.r_feature(0.58) + (r_tip - cfg.r_feature(0.58)) * i as f64 / (m as f64 - 1.0))
            .collect::<Vec<_>>();
        for i in 0..m - 1 {
            ops.push(add(Cone(pp[i], pp[i + 1], rs[i], rs[i + 1]), 0.05));
        }
        let ax = (pp[pp.len() - 1] - pp[pp.len() - 2]).unit();
        if cattail {
            // brown velvet head just below the tip, a bare spike above
            let h0 = pp[pp.len() - 1] - ax * (1.3 + 0.2 * (j % 2) as f64);
            let hl = 2.0 + 0.4 * rng.unit();
            ops.push(add(Cone(h0 - ax * hl, h0 - ax * 0.25, cfg.r_feature(0.72), cfg.r_feature(0.7)), 0.1));
            ops.push(add(Cone(h0 - ax * 0.3, h0, cfg.r_feature(0.6), cfg.r_feature(0.3)), 0.08)); // rounded shoulder
            ops.push(add(Cone(h0, h0 + ax * 1.3, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05));
        }
        // sheathing leaves from the stem foot
        for kk in 0..(if j < 4 { 2 } else { 1 }) {
            let a = if kk > 0 { rng.uniform(0.0, 2.0 * PI) } else { dy.atan2(dx) + 0.6 };
            let mut o = v(a.cos(), a.sin(), 0.0);
            let rad = v(c[0], c[1], 0.0) / c[0].hypot(c[1]);
            if o.dot(rad) > 0.0 {
                // keep the leaves over the base: swing outward ones round
                o = (o - rad * (o.dot(rad) + 0.2)).unit();
            }
            let ll = rng.uniform(5.5, 8.0);
            let droop = kk == 1 && [0, 3].contains(&j);
            let zz = v(0.0, 0.0, 1.0);
            let mut lp = vec![b0, b0 + zz * ll * 0.35 + o * 0.15, b0 + zz * ll * 0.68 + o * ll * 0.2, b0 + zz * ll * (if droop { 0.62 } else { 0.9 }) + o * ll * (if droop { 0.5 } else { 0.38 })];
            if droop {
                // bent over, tip hanging
                lp.push(lp[lp.len() - 1] + o * ll * 0.15 - zz * ll * 0.22);
            }
            for q in &mut lp {
                // stay over the base
                let rq = q[0].hypot(q[1]);
                if rq > 10.6 {
                    *q = v(q[0] * (10.6 / rq), q[1] * (10.6 / rq), q[2]);
                }
            }
            ops.extend(blade_ops(&lp, cfg.r_feature(0.75), cfg.r_feature(0.3), t_leaf, o, 0.06));
        }
    }
    ops
}

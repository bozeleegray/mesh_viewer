//! Blacksmith (#36), Medium, 25 mm base: a dwarven smith at his anvil, a heavy hammer raised in his right
//! hand, his left hand holding a pair of tongs whose jaws grip the tang of a blade lying on the anvil face.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, basis, linspace, v};
use crate::kits::common::{arange, arclen};
use crate::kits::place::two_bone;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::prims::Frustum;
use crate::kits::{bandit, biped, garb, outfit, pose};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Ring, Sphere, add, bounds, ops_bounds};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const CROWN: f64 = 23.0;
const ANVIL: [f64; 2] = [2.3, -6.9];
const ANVIL_TOP: f64 = 4.1;
const LEG: [f64; 2] = [5.4, 5.1];
fn pose(hh: f64) -> (Pose, f64) {
    let s = 0.95;
    let g = hh - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        head_scale: 1.06,
        pelvis: v(0.0, 0.6, 0.0),
        pelvis_rot: v(0.0, 0.0, 4.0),
        chest_rot: v(6.0, 0.0, 8.0),
        head_rot: v(-2.0, 0.0, 6.0),
        ankle: Sides(v(-3.2, 1.3, za), v(3.4, -0.5, za)),
        toe: Sides(v(-0.45, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        knee_pole: Sides(v(-0.5, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        hand: Sides(v(-4.5, -1.6, hh + 18.4), v(3.3, -3.7, hh + 10.8)),
        elbow_pole: Sides(v(-1.0, 0.2, -1.0), v(1.0, 0.3, -0.6)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.6, hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// solve_pose with short dwarven legs: knees and ankles re-solved with shorter bones.
fn dwarf_pose(p: &Pose) -> Joints {
    let mut jt = p.solve();
    let s = jt.s;
    let [left, right] = [-1.0, 1.0].map(|sx| {
        let pole = p.knee_pole[sx];
        two_bone(jt.hip[sx], p.ankle[sx], LEG[0] * s, LEG[1] * s, pole)
    });
    (jt.knee, jt.ankle) = (Sides(left.0, right.0), Sides(left.1, right.1));
    jt
}

/// Anvil on the base: feet, waist, body, flat face with a hardy hole, a tapered horn toward +x.
fn anvil(cfg: &Cfg, f: &mut Field, hh: f64, _seed: u64) -> f64 {
    let [cx, cy] = ANVIL;
    let zt = hh + ANVIL_TOP;
    f.add(Cuboid(v(cx, cy, hh + 0.45), v(2.3, 1.55, 0.45), 0.2, M3::ID), 0.1); // foot plate
    for sx in [-1.0, 1.0] {
        // four splayed feet
        for sy in [-1.0, 1.0] {
            f.add(Cuboid(v(cx + sx * 1.8, cy + sy * 1.05, hh + 0.55), v(0.75, 0.55, 0.55), 0.2, M3::ID), 0.25);
        }
    }
    f.add(Cuboid(v(cx, cy, hh + 1.8), v(1.2, 0.95, 1.1), 0.25, M3::ID), 0.5); // waist
    f.add(Cuboid(v(cx - 0.2, cy, zt - 0.85), v(2.4, 1.15, 0.85), 0.18, M3::ID), 0.45); // body and face
    f.add(Cuboid(v(cx - 2.6, cy, zt - 0.55), v(0.55, 1.0, 0.55), 0.18, M3::ID), 0.2); // heel
    let horn = vec![v(cx + 2.1, cy, zt - 0.8), v(cx + 3.4, cy, zt - 0.75), v(cx + 4.6, cy, zt - 0.95)];
    biped::tube(f, &horn, &[0.95, 0.6, cfg.r_feature(0.3)], 0.25, false);
    f.add(Cuboid(v(cx + 2.3, cy, zt - 0.55), v(0.3, 1.0, 0.55), 0.12, M3::ID), 0.25); // step under the horn root
    if !cfg.fdm {
        f.sub(Cuboid(v(cx - 2.3, cy - 0.2, zt), v(0.22, 0.22, 0.6), 0.03, M3::ID), 0.02); // hardy hole
        f.sub(Cone(v(cx - 1.6, cy + 0.3, zt), v(cx - 1.6, cy + 0.3, zt - 0.8), 0.14, 0.14), 0.02); // pritchel hole
    }
    f.sub(Cuboid(v(cx - 0.2, cy, zt + 0.5), v(2.6, 1.4, 0.5), 0.0, M3::ID), 0.0); // dead-flat face
    zt
}

/// Sword blank lying on the anvil face: tang toward +x, a tapering blade with a fuller toward -x.
fn blade(cfg: &Cfg, f: &mut Field, zt: f64) -> (V3, V3) {
    let [cx, cy] = ANVIL;
    let t = cfg.pick(0.5, 1.05);
    let z = zt + t / 2.0;
    let tang0 = v(cx + 2.0, cy - 0.15, z);
    let root = v(cx + 0.9, cy - 0.15, z);
    let tip = v(cx - 4.4, cy - 0.35, z);
    f.add(Cone(tang0, root, cfg.r_feature(0.32), cfg.r_feature(0.45)), 0.05); // tang
    let n = 7;
    for i in 0..n {
        let a = root + (tip - root) * (i as f64 / n as f64);
        let b = root + (tip - root) * ((i as f64 + 1.0) / n as f64);
        let w0 = if i < n - 1 { 0.75 * (1.0 - 0.35 * i as f64 / n as f64) } else { 0.6 };
        let w1 = if i < n - 2 { 0.75 * (1.0 - 0.35 * (i as f64 + 1.0) / n as f64) } else { 0.05 };
        let ll = (b - a).len();
        let mm = basis(v(0.0, 0.0, 1.0), b - a);
        f.add(Cuboid(a + (b - a) * 0.5, v(w0.max(w1).max(0.3), ll / 2.0 + 0.05, t / 2.0), 0.12, mm), 0.04);
    }
    if !cfg.fdm {
        // fuller
        f.sub(
            Cone(root + v(-0.3, 0.0, t / 2.0 + 0.03), root + (tip - root) * 0.7 + v(0.0, 0.0, t / 2.0 + 0.03), 0.12, 0.12),
            0.04,
        );
    }
    for sg in [-1.0, 1.0] {
        // shoulders of the blade at the tang root
        f.add(Sphere(root + v(0.0, sg * 0.55, 0.0), cfg.r_feature(0.3)), 0.08);
    }
    (tang0, root)
}

/// Smith's tongs: two reins from the hand to a hinge rivet, short jaws gripping the tang.
fn tongs(cfg: &Cfg, f: &mut Field, hand: V3, jaw: V3, r: f64) {
    let d = (jaw - hand).unit();
    let sd = d.cross(v(0.0, 0.0, 1.0)).unit();
    let up = sd.cross(d);
    let hinge = jaw - d * 1.6;
    for sg in [-1.0, 1.0] {
        let pts = vec![hand - d * 1.2 + up * sg * 0.35, hand + (hinge - hand) * 0.5 + up * sg * 0.3, hinge + up * sg * 0.18];
        biped::tube_even(f, &pts, r, 0.05, false);
        biped::tube_even(
            f,
            &[hinge + up * sg * 0.18, jaw - d * 0.5 + up * sg * 0.55, jaw + d * 0.25 + up * sg * 0.45],
            r * 0.95,
            0.05,
            false,
        );
    }
    f.add(Ellipsoid(hinge, v(0.6, 0.6, 0.45), basis(sd, d)), 0.1); // boss
    f.add(Cone(hinge - sd * 0.45, hinge + sd * 0.45, cfg.r_feature(0.35), cfg.r_feature(0.35)), 0.05); // rivet
    for sg in [-1.0, 1.0] {
        f.add(Sphere(hand - d * 1.2 + up * sg * 0.35, r * 1.05), 0.05);
    }
}

/// Smith's hammer: a haft along ax through the fist, a wrapped grip, a head with a square face toward `fwd` and a cross
/// peen behind.
fn hammer(cfg: &Cfg, f: &mut Field, hand: V3, ax: V3, fwd: V3, rh: f64) {
    let ax = ax.unit();
    let fw = fwd.perp(ax);
    let sd = ax.cross(fw);
    let (b, top) = (hand - ax * 1.6, hand + ax * 5.4);
    biped::tube(f, &[b, hand, top], &[rh * 1.1, rh, rh * 0.95], 0.05, false);
    f.add(Sphere(b, rh * 1.2), 0.08);
    let hc = top - ax * 0.2;
    let m = M3([sd, fw, ax]);
    f.add(Cuboid(hc + fw * 0.35, v(0.85, 1.65, 0.8), 0.15, m), 0.06); // head block
    f.add(Cuboid(hc + fw * 2.05, v(0.95, 0.12, 0.92), 0.12, m), 0.1); // striking face
    f.add(Cuboid(hc - fw * 1.7, v(0.95, 0.4, 0.28), 0.12, m), 0.25); // cross peen
    f.add(Cuboid(hc, v(0.95, 0.45, 0.95), 0.15, m), 0.15); // eye boss
    f.add(Cone(hc + ax * 0.8, hc + ax * 1.1, rh * 0.9, rh * 0.6), 0.05); // wedge
    if !cfg.fdm {
        for i in 0..5 {
            // grip wrap grooves
            let q = b + ax * (0.5 + 0.35 * i as f64);
            f.sub(Ring(q, (ax + fw * 0.25).unit(), rh + 0.03, 0.07), 0.02);
        }
    }
}

/// Burn marks on the apron: pits ringed by scorched blisters.
fn burn_marks(f: &mut Field, marks: Vec<(V3, V3)>, seed: u64) {
    let mut rng = Rng::new(seed);
    for (q, n) in marks {
        let r = rng.uniform(0.25, 0.45);
        f.sub(Sphere(q + n * 0.12, r), 0.06);
        for a in [(); 3].map(|_| rng.uniform(0.0, 2.0 * PI)) {
            let u = n.cross(v(a.cos(), a.sin(), 0.3)).unit();
            f.add(Sphere(q + u * (r + 0.2) - n * 0.05, rng.uniform(0.12, 0.2)), 0.05);
        }
    }
}

/// Dwarven features on the naturalistic head, combed-back hair, nape knot and the twisted headband.
fn face_and_hair(cfg: &Cfg, f: &mut Field, jt: &Joints, seed: u64) {
    let pp = |q: V3| jt.on_head(q);
    let (hs, rh) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rh);
    f.add(Cone(pp(v(0.0, -2.2, 0.15)), pp(v(0.0, -2.62, -0.7)), 0.24 * hs, 0.33 * hs), 0.12); // broad nose bridge
    f.add(Sphere(pp(v(0.0, -2.66, -0.8)), 0.36 * hs), 0.12); // fleshy tip
    f.add(ee(v(0.0, -1.98, 0.47), v(1.32, 0.36, 0.28)), 0.22); // heavy brow
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 0.36, -2.42, -0.9), v(0.26, 0.25, 0.2)), 0.08); // nostril wings
        f.add(ee(v(sx * 1.05, -1.72, -0.62), v(0.45, 0.38, 0.34)), 0.3); // cheeks
        for j in 0..6 {
            // brows: fine strands knitted down toward the nose
            let x0 = 0.18 + 0.17 * j as f64;
            let b0 = pp(v(sx * x0, -2.23 + 0.04 * j as f64, 0.4 + 0.035 * j as f64));
            let b1 = pp(v(sx * (x0 + 0.38), -2.2 + 0.07 * j as f64, 0.55 + 0.07 * j as f64));
            f.add(Cone(b0, b1, cfg.r_feature(0.12 * hs), cfg.r_feature(0.08 * hs)), 0.04);
        }
    }
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            // frown lines between the brows
            f.sub(Cone(pp(v(sx * 0.14, -2.42, 0.38)), pp(v(sx * 0.06, -2.42, 0.78)), 0.05 * hs, 0.05 * hs), 0.03);
        }
        for z in [0.92, 1.12] {
            // furrows across the forehead
            let pts = linspace(-0.75, 0.75, 6).map(|x| pp(v(x, -2.0 + 0.14 * x * x, z))).collect::<Vec<_>>();
            for (aa, b) in pts.windows(2).map(|w| (w[0], w[1])) {
                f.sub(Cone(aa, b, 0.045 * hs, 0.045 * hs), 0.03);
            }
        }
    }
    // hair combed straight back from a high hairline, gathered into a short knot at the nape
    f.add(ee(v(0.0, 0.5, 0.5), v(1.95, 2.25, 2.02)), 0.3);
    f.add(ee(v(0.0, 1.25, -1.15), v(1.65, 1.15, 1.55)), 0.45); // gathered at the nape
    f.add(ee(v(0.0, 2.1, -1.1), v(0.6, 0.5, 0.58)), 0.2); // knot
    if !cfg.fdm {
        // strand grooves combed from the hairline over the crown to the knot
        let mut rng = Rng::new(seed + 2);
        let c0 = pp(v(0.0, 0.4, 0.3));
        for mut x0 in linspace(-1.55, 1.55, 12) {
            x0 += rng.uniform(-0.05, 0.05);
            let path = vec![
                v(x0, -1.9, 1.0),
                v(x0 * 1.05, -1.0, 2.1),
                v(x0 * 1.0, 0.4, 2.55),
                v(x0 * 0.85, 1.6, 1.8),
                v(x0 * 0.55, 2.25, 0.4),
                v(x0 * 0.25, 2.2, -0.75),
            ];
            let mut pts = Vec::new();
            for (aa, b) in path.windows(2).map(|w| (w[0], w[1])) {
                for t in [0.0, 0.5] {
                    let d = pp(aa + (b - aa) * t) - c0;
                    if let Some(q) = f.surface_point(c0, d.unit(), 6.0) {
                        pts.push(q);
                    }
                }
            }
            for (aa, b) in pts.windows(2).map(|w| (w[0], w[1])) {
                if (b - aa).len() < 1.4 {
                    f.sub(Cone(aa, b, 0.065, 0.065), 0.03);
                }
            }
        }
    }
    for j in 0..2 {
        // twisted headband
        let mut pts = Vec::new();
        for a in linspace(0.0, 2.0 * PI, 41) {
            let ph = 7.0 * a + j as f64 * PI;
            let loc = v(a.sin() * 2.2, 0.25 - a.cos() * 2.42, 0.62 + 0.35 * a.cos() + 0.12 * ph.sin());
            pts.push(pp(loc) + rh * v(a.sin(), -a.cos(), 0.0) * 0.1 * ph.cos());
        }
        biped::tube_even(f, &pts, cfg.r_feature(0.24), 0.05, false);
    }
}

/// Three-strand plait along a polyline: strands weave side to side and over/under each other.
pub fn plait(cfg: &Cfg, f: &mut Field, pts: &[V3], r: f64, fwd: V3) {
    let ll = arclen(pts);
    let total = ll[ll.len() - 1];
    let n = ((total / 0.18) as usize).max(8);
    let period = cfg.pick(2.4, 3.8);
    let rs = cfg.pick(0.34, 0.5);
    for k in 0..3 {
        let strand = linspace(0.0, total, n).map(|u| {
            let i = (ll.partition_point(|&l| l <= u) - 1).min(pts.len() - 2);
            let step = pts[i + 1] - pts[i];
            let c = pts[i] + step * ((u - ll[i]) / step.len().max(1e-6));
            let side = step.cross(fwd).unit();
            let out = side.cross(step.unit());
            let th = 2.0 * PI * u / period + 2.0 * PI * k as f64 / 3.0;
            c + side * th.sin() * r * cfg.pick(0.55, 0.62) * (1.0 - 0.25 * u / total) + out * (2.0 * th).sin() * r * 0.22
        });
        biped::tube(f, &strand.collect::<Vec<_>>(), &linspace(1.0, 0.85, n).map(|t| rs * t).collect::<Vec<_>>(), 0.06, false);
    }
}

/// Beard mass over the cheeks and jaw with strand grooves, a drooping moustache and two plaits.
fn beard(cfg: &Cfg, f: &mut Field, jt: &Joints, tuck: f64, seed: u64) {
    let pp = |q: V3| jt.on_head(q);
    let (hs, rh, rc, s) = (jt.hs, jt.rh, jt.rc, jt.s);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rh);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    f.add(ee(v(0.0, -1.55, -1.95), v(1.7, 0.95, 1.05)), 0.4);
    f.add(ee(v(0.0, -1.78, -2.85), v(1.45, 0.85, 1.15)), 0.45); // flowing down under the chin
    f.add(ee(v(0.0, -1.75, -3.7), v(1.05, 0.65, 0.8)), 0.4);
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 1.3, -1.05, -1.35), v(0.55, 0.8, 1.05)), 0.35); // over the cheeks, joining the sideburns
        f.add(ee(v(sx * 1.62, -0.2, -0.6), v(0.35, 0.55, 0.85)), 0.3); // sideburn
    }
    // moustache: drooping over the mouth into the beard
    for sx in [-1.0, 1.0] {
        let (a0, a1, a2) = (pp(v(sx * 0.08, -2.62, -1.2)), pp(v(sx * 0.75, -2.48, -1.45)), pp(v(sx * 1.0, -2.3, -2.15)));
        f.add(Cone(a0, a1, 0.3 * hs, 0.26 * hs), 0.1);
        f.add(Cone(a1, a2, 0.26 * hs, cfg.r_feature(0.15 * hs)), 0.08);
        if !cfg.fdm {
            for off in [-0.08, 0.1] {
                f.sub(
                    Cone(
                        a0 + (a1 - a0) * 0.2 + rh * v(0.0, -0.22, off) * hs,
                        a2 + rh * v(0.0, -0.15, off) * hs,
                        0.045 * hs,
                        0.045 * hs,
                    ),
                    0.02,
                );
            }
        }
    }
    if !cfg.fdm {
        f.sub(Cone(pp(v(0.0, -2.88, -1.05)), pp(v(0.0, -2.86, -1.35)), 0.05 * hs, 0.05 * hs), 0.02); // parting under the nose
        // strand grooves combed down the beard
        let mut rng = Rng::new(seed + 11);
        for x in linspace(-1.75, 1.75, 17) {
            let mut pts = Vec::new();
            let z0 = if x.abs() < 0.65 { -1.55 } else { -0.9 - 0.35 * (1.75 - x.abs()) };
            for z in linspace(z0, -4.2, 9) {
                let xx = x * (1.0 - 0.35 * (z0 - z) / 3.0) + rng.uniform(-0.04, 0.04);
                let o = pp(v(xx, -0.6, z));
                if let Some(q) = f.surface_point(o, rh * v(xx * 0.35, -1.0, 0.0).unit(), 5.0) {
                    pts.push(q);
                }
            }
            for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
                if (b - a).len() < 0.9 {
                    f.sub(Cone(a, b, 0.06, 0.06), 0.03);
                }
            }
        }
        let cc = jt.head;
        let hair = |_: &Field, p: V3| {
            let V3([x, y, z]) = rh.inv(p - cc) / hs;
            y < -0.3 && z < -1.7 && z > -4.4 && x.abs() < 1.75 + 0.2 * (z + 1.7)
        };
        outfit::texture(f, hair, 0.05, 0.12, seed + 6, v(1.4, 1.4, 0.4), 0.25);
    }
    // two plaits from the beard's point down the chest, ending under the bib
    let rb = cfg.pick(0.7, 0.8);
    let fwd_h = fwd_c.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    for sx in [-1.0, 1.0] {
        let start = pp(v(sx * 0.55, -1.9, -3.4));
        let mut pts = vec![start];
        for t in linspace(0.25, 1.0, 4) {
            let z = start[2] + (tuck - start[2]) * t;
            let o = v(jt.chest[0] + sx * 0.75 * s, jt.chest[1], z);
            if let Some(q) = f.surface_point(o, fwd_h, 8.0) {
                pts.push(q + fwd_h * (rb * 0.6));
            }
        }
        plait(cfg, f, &pts, rb, fwd_h);
        for z_band in [0.12, 0.62] {
            // braid bands
            let q = pts[0] + (pts[pts.len() - 1] - pts[0]) * z_band;
            f.add(Ring(q, (pts[pts.len() - 1] - pts[0]).unit(), rb * 0.62, cfg.pick(0.2, 0.45)), 0.04);
        }
    }
}

/// Short-sleeved linen shirt: sleeves ending in rolled cuffs, a collar band, seams and back folds.
fn shirt(cfg: &Cfg, f: &mut Field, jt: &Joints, _seed: u64) {
    let (s, rcc) = (jt.s, jt.rc);
    let up_c = rcc * v(0.0, 0.0, 1.0);
    let fwd_c = rcc * v(0.0, -1.0, 0.0);
    let rc = cfg.pick(0.32, 0.5);
    for sx in [-1.0, 1.0] {
        let (sh, el) = (jt.sh[sx], jt.elbow[sx]);
        let au = (el - sh).unit();
        let cuff = sh + (el - sh) * 0.58;
        let ring = pose::surface_ring(f, cuff, au, up_c, 24, 0.0, 4.0, None);
        if ring.len() < 12 {
            continue;
        }
        let r = ring.iter().map(|&q| (q - cuff - au * (q - cuff).dot(au)).len()).sum::<f64>() / ring.len() as f64;
        f.add(Cone(sh - au * 0.2 * s, cuff, r + 0.35, r + 0.22), 0.35); // loose sleeve over the upper arm
        f.add(Ring(cuff, au.unit(), r + 0.3, rc), 0.08); // rolled cuff
        f.add(Ring(cuff - au * 0.45, au.unit(), r + 0.32, rc * 0.85), 0.08);
        if !cfg.fdm {
            pose::sleeve_folds(f, cuff - au * 0.6, sh, r + 0.3, 2, s * 0.8, -fwd_c);
        }
    }
    // collar band round the neck
    let nc = jt.neck - up_c * 0.35 * s;
    let ring = pose::surface_ring(f, nc, up_c, fwd_c, 28, 0.0, 4.0, None);
    for (a, b) in ring.iter().copied().zip(ring.iter().copied().cycle().skip(1)) {
        if (b - a).len() < 1.3 {
            f.add(Cone(a, b, cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5)), 0.15);
        }
    }
    if !cfg.fdm {
        bandit::garment_details(cfg, f, jt, true, 0);
    }
}

/// A quench bucket with water behind him and two horseshoes on the cobbles.
fn base_props(cfg: &Cfg, f: &mut Field, hh: f64, _seed: u64) {
    let up = v(0.0, 0.0, 1.0);
    let c = v(-6.4, 4.4, hh - 0.1);
    f.add(Frustum { c: c, h: 3.0, r: (1.65, 2.0), round: 0.15 }, 0.15);
    let wt = cfg.pick(0.75, 1.05);
    f.sub(Frustum { c: c + up * 2.2, h: 3.0, r: (1.95 - wt, 2.0 - wt + 0.08), round: 0.1 }, 0.06); // water level below the rim
    f.add(Ring(c + up * 3.0, up.unit(), 1.86, cfg.pick(0.32, 0.5)), 0.05); // rim
    for &z in cfg.choose(&[0.55, 2.3][..], &[1.4]) {
        // iron hoops
        f.add(Ring(c + up * z, up.unit(), 1.65 + 0.35 * z / 3.0 + 0.05, cfg.pick(0.17, 0.45)), 0.04);
    }
    if !cfg.fdm {
        for a in arange(0.0, 360.0, 30.0).map(f64::to_radians).collect::<Vec<_>>() {
            // stave joints
            let d = v(a.cos(), a.sin(), 0.0);
            f.sub(Cone(c + up * 0.15 + d * 1.67, c + up * 2.9 + d * 2.0, 0.05, 0.05), 0.02);
        }
        f.sub(Ring(c + up * 2.2 + v(0.4, -0.3, 0.0), up.unit(), 0.55, 0.04), 0.02); // ripple
    }
    // two horseshoes lying on the cobbles
    let rt = cfg.pick(0.42, 0.55);
    for (x, y, a) in [(5.6_f64, 5.4_f64, 0.6_f64), (7.0, 3.6, 2.6)] {
        let c0 = v(x, y, hh + 0.2 + rt * 0.6);
        let d = v(a.cos(), a.sin(), 0.0);
        let e = up.cross(d);
        let hp = |t: f64| c0 + d * 1.35 * t.cos() + e * 1.2 * t.sin() - d * 0.25 * (t.abs() - 1.6).max(0.0);
        let pts = linspace(-2.45, 2.45, 17).map(|t| hp(t)).collect::<Vec<_>>();
        biped::tube_even(f, &pts, rt * 1.0, 0.05, false);
        for sg in [-1.0, 1.0] {
            // heels
            f.add(Sphere(pts[if sg < 0.0 { 0 } else { pts.len() - 1 }], rt * 1.12), 0.05);
        }
        if !cfg.fdm {
            for t in [-1.6, -0.8, 0.8, 1.6] {
                // nail holes
                f.sub(Sphere(hp(t) + up * rt * 0.95, 0.12), 0.0);
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 36;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.09, 0.1));
    let (p, g) = pose(hh);
    let jt = dwarf_pose(&p);
    let s = jt.s;
    let (hs, _, rc, rp) = (jt.hs, jt.rh, jt.rc, jt.rp);
    let pel = jt.pelvis;
    let pc = |q: V3| jt.chest + rc * (q * s);
    let pp = |q: V3| pel + rp * (q * s);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let mut ops = pose::torso(&jt, 0.7, 1.25);
    ops.push(add(Ellipsoid(pc(v(0.0, 0.3, 1.6)), v(4.5, 2.4, 1.7) * s, rc), 0.9)); // broad shoulders
    ops.extend(bandit::garment_ops(&jt, 1.18)); // linen shirt laid over the chest and back
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.3, true));
        ops.extend(pose::leg(&jt, sx, 1.45));
        let (b, d) = pose::boot_ops(&jt, sx, true, 0.4, g);
        ops.extend(b);
        ops.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, false, 1.12, 0.8, true);
    // hands
    let (lh, rh) = (jt.hand[1.0], jt.hand[-1.0]);
    let zt = hh + ANVIL_TOP;
    let jaw = v(ANVIL[0] + 2.0 + 0.35, ANVIL[1] - 0.15, zt + 0.3);
    let d_t = (jaw - lh).unit();
    let (fb_l, fd_l) = pose::fist(cfg, lh, d_t.cross(v(0.0, 0.0, 1.0)).unit() * -1.0, v(0.4, 0.3, 1.0), s * 1.12);
    let ax_h = v(-0.2, 0.42, 1.0).unit();
    let rhm = cfg.r_haft(0.5);
    let (fb_r, fd_r) = pose::fist(cfg, rh, ax_h, v(-0.9, 0.2, 0.2), s * 1.12);
    let (mut lo, mut hi) = {
        let (lo, hi) = bounds([ops_bounds(&ops), ops_bounds(&hb), ops_bounds(&hd), ops_bounds(&fb_l), ops_bounds(&fb_r)]);
        {
            let (lo, hi) = (lo - V3::splat(1.2), hi + V3::splat(1.2));
            (lo.min(v(-r_top, -r_top, f64::MAX)), hi.max(v(r_top, r_top, f64::MIN)))
        }
    };
    lo[2] = lo[2].max(hh - 1.0);
    hi[2] = hi[2].max(rh[2] + 7.5).max(jt.crown[2] + 2.0);
    let mut f = Field::new(lo, hi, h);
    f.apply_each(&ops);
    // trouser waistband (a rolled band above the hips) and a belt with a buckle at the back
    let up_p = rp * v(0.0, 0.0, 1.0);
    let wb = pose::surface_ring(&f, pp(v(0.0, 0.0, 1.6)), up_p, rp * v(0.0, -1.0, 0.0), 44, 0.05, 12.0, None);
    for (a, bb) in wb.iter().copied().zip(wb.iter().copied().cycle().skip(1)) {
        if (bb - a).len() < 2.0 {
            f.add(Cone(a, bb, cfg.r_feature(0.38), cfg.r_feature(0.38)), 0.15);
        }
    }
    if !cfg.fdm {
        // trouser seams down the outside of each leg
        for sx in [-1.0, 1.0] {
            let mut pts = Vec::new();
            for tt in linspace(0.05, 0.9, 8) {
                let c = if tt < 0.5 {
                    jt.hip[sx] + (jt.knee[sx] - jt.hip[sx]) * (tt * 2.0)
                } else {
                    jt.knee[sx] + (jt.ankle[sx] - jt.knee[sx]) * ((tt - 0.5) * 2.0)
                };
                if let Some(q) = f.surface_point(c, rp * v(sx * 1.0, 0.0, 0.0), 5.0) {
                    pts.push(q);
                }
            }
            for (a, bb) in pts.windows(2).map(|w| (w[0], w[1])) {
                f.sub(Cone(a, bb, 0.07, 0.07), 0.03);
            }
        }
    }
    // muscles on the bare arms, bracers
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        let (au, af) = ((el - sh).unit(), (wr - el).unit());
        f.add(Ellipsoid(sh + au * 0.6 * s - up_c * 0.2, v(1.55, 1.5, 1.7) * s, basis(au, v(0.0, 0.0, 1.0))), 0.4); // deltoid
        let bend = (if af.cross(au).len() > 0.001 { au.cross(af.cross(au)) } else { fwd_c }).unit();
        f.add(Ellipsoid(sh + (el - sh) * 0.55 + bend * 0.45 * s, v(1.0, 1.0, 1.75) * s, basis(au, bend)), 0.35); // biceps
        f.add(Ellipsoid(sh + (el - sh) * 0.5 - bend * 0.45 * s, v(0.95, 0.95, 1.9) * s, basis(au, bend)), 0.35); // triceps
        f.add(Ellipsoid(el + (wr - el) * 0.3, v(1.05, 1.0, 1.7) * s, basis(af, v(0.0, 0.0, 1.0))), 0.35); // forearm
        f.add(Cone(wr - af * 1.4 * s, wr + af * 0.1, 1.0 * s, 0.95 * s), 0.1); // leather bracer
        if !cfg.fdm {
            for tt in [0.25, 0.75] {
                f.sub(Ring(wr - af * 1.4 * s * tt, af.unit(), 1.0 * s + 0.02, 0.06), 0.02);
            }
            {
                // veins on the forearm
                let v0 = el + (wr - el) * 0.15 + bend * 0.7 * s;
                f.add(Cone(v0, wr - af * 1.5 * s + bend * 0.75 * s, cfg.r_feature(0.12), cfg.r_feature(0.1)), 0.08);
            }
        }
    }
    shirt(cfg, &mut f, &jt, seed);
    // apron: a leather sheet over the chest and down to below the knees
    // the apron hangs straight from the chest: build it as the hull of a sheet in front of the body
    let ap_top = jt.chest + rc * (v(0.0, -2.9, 0.2) * s);
    let ap_bot_z = jt.knee[1.0][2] - 1.4 * s;
    let ap_y_bot = jt.knee[1.0][1].min(jt.knee[-1.0][1]) - 1.35 * s;
    let ta = cfg.pick(0.78, 1.1);
    let apron = move |p: V3| {
        let (z0, z1) = (ap_bot_z, ap_top[2]);
        let t = ((p[2] - z0) / (z1 - z0)).clamp(0.0, 1.0);
        let ymid = ap_y_bot + (ap_top[1] - ap_y_bot) * t;
        // front of the belly bulge: push out near the waist
        let belly = 0.9 * s * (-((p[2] - (pel[2] + 2.4 * s)) / (2.6 * s)).powi(2)).exp();
        let lx = p[0] - (pel[0] + 0.2);
        let yf = ymid - belly + 0.06 * lx * lx;
        let hw = 2.1 * s + (3.4 * s - 2.1 * s) * ((pel[2] + 5.0 * s - p[2]) / (1.6 * s)).clamp(0.0, 1.0);
        let dy = (p[1] - (yf + ta / 2.0)).abs() - ta / 2.0;
        let dx = lx.abs() - hw;
        let dz = (p[2] - z1).max(z0 - p[2]);
        let q = v(dx, dy, dz) + V3::splat(0.15);
        q.max(V3::splat(0.0)).len() + q[0].max(q[1]).max(q[2]).min(0.0) - 0.15
    };
    let lo_a = v(pel[0] - 4.5 * s, ap_y_bot - 3.0, ap_bot_z - 0.3);
    let hi_a = v(pel[0] + 4.5 * s, ap_top[1] + 1.5, ap_top[2] + 0.3);
    f.add(Func(apron, lo_a, hi_a), 0.25);
    // fill between the apron and the body at the chest so the bib lies on it
    // stitched border, pocket, burn marks
    let apron_front = |f: &Field, xl: f64, z: f64| {
        let o = v(pel[0] + 0.2 + xl, pel[1] + 1.0, z);
        f.surface_point(o, v(0.0, -1.0, 0.0), 12.0)
    };
    if !cfg.fdm {
        for z in linspace(ap_bot_z + 0.5, ap_top[2] - 0.4, 22) {
            let hw = 2.1 * s + 1.3 * s * ((pel[2] + 5.0 * s - z) / (1.6 * s)).clamp(0.0, 1.0);
            for sx in [-1.0, 1.0] {
                if let Some(q) = apron_front(&f, sx * (hw - 0.4), z) {
                    f.sub(Sphere(q, 0.08), 0.02);
                }
            }
        }
        for xl in linspace(-3.0 * s, 3.0 * s, 12) {
            if let Some(q) = apron_front(&f, xl, ap_bot_z + 0.45) {
                f.sub(Sphere(q, 0.08), 0.02);
            }
        }
    }
    // pocket on the right thigh side of the apron
    if let Some(pq) = apron_front(&f, -1.4 * s, pel[2] - 0.4 * s) {
        f.add(Cuboid(pq + v(0.0, -0.12, 0.0), v(1.05, cfg.fdm_min(0.18, 0.5), 0.95), 0.12, M3::ID), 0.04);
        f.add(Cuboid(pq + v(0.0, -0.25, 0.8), v(1.1, cfg.fdm_min(0.15, 0.5), 0.18), 0.08, M3::ID), 0.03); // pocket hem
        // file poking out
        f.add(Cone(pq + v(-0.3, -0.35, 0.7), pq + v(-0.45, -0.45, 2.0), cfg.r_feature(0.2), cfg.r_feature(0.2)), 0.04);
    }
    let mut marks = Vec::new();
    for [xl, z] in [
        [0.9, pel[2] + 2.0 * s],
        [-0.6, pel[2] + 4.6 * s],
        [1.6, pel[2] - 3.5 * s],
        [-1.9, pel[2] - 5.6 * s],
        [0.3, pel[2] - 1.6 * s],
        [-0.2, jt.chest[2] + 0.6 * s],
        [1.2, pel[2] - 7.0 * s],
    ] {
        if let Some(q) = apron_front(&f, xl, z) {
            marks.push((q, f.normal(q)));
        }
    }
    burn_marks(&mut f, marks, seed);
    // neck strap and waist ties
    for sx in [-1.0, 1.0] {
        let a0 = ap_top + rc * v(sx * 1.9 * s, 0.2, -0.1);
        let mut pts = vec![a0];
        for tt in linspace(0.2, 1.0, 5) {
            let o = a0 + (jt.neck + rc * v(sx * 0.9 * s, 0.6 * s, 0.2) - a0) * tt;
            pts.push(o);
        }
        biped::tube_even(&mut f, &pts, cfg.r_feature(0.32), 0.08, false);
        if let Some(rq) = f.surface_point(a0 + fwd_c * 1.5 - up_c * 0.35, -fwd_c, 4.0) {
            // rivet fixing the strap to the bib
            f.add(Sphere(rq, cfg.pick(0.26, 0.5)), 0.03);
        }
    }
    let waist = pp(v(0.0, 0.0, 2.2));
    let ring = pose::surface_ring(&f, waist, rp * v(0.0, 0.0, 1.0), rp * v(0.0, 1.0, 0.0), 40, 0.0, 12.0, Some((-1.75, 1.75)));
    if !ring.is_empty() {
        pose::add_strap(&mut f, &ring, waist, 0.8 * s, cfg.fdm_min(0.3, 0.8), false, 0.1, 2.0);
        if let Some(bq) = f.surface_point(waist, rp * v(0.0, 1.0, 0.0), 8.0) {
            // bow knot on the back
            f.add(Ellipsoid(bq, v(0.5, 0.45, 0.45), M3::ID), 0.1);
            for sx in [-1.0, 1.0] {
                f.add(Ellipsoid(bq + v(sx * 0.8, 0.15, 0.1), v(0.7, 0.3, 0.4), basis(v(0.0, 1.0, 0.0), v(sx, 0.0, 0.4))), 0.1);
                f.add(Cone(bq, bq + v(sx * 0.5, 0.25, -1.9), cfg.r_feature(0.25), cfg.r_feature(0.25)), 0.06);
            }
        }
    }
    // trousers: folds at the knees, bunched over the boots
    for sx in [-1.0, 1.0] {
        let (kn, an, hp) = (jt.knee[sx], jt.ankle[sx], jt.hip[sx]);
        if !cfg.fdm {
            pose::sleeve_folds(&mut f, kn, an, 1.25 * s * 1.2, 2, s, hp - kn);
            pose::sleeve_folds(&mut f, kn, hp, 1.4 * s * 1.2, 2, s, an - kn);
        }
    }
    garb::cloth_noise(&mut f, seed, 0.03, 1.2, &[(jt.head, 3.2 * hs), (lh, 1.4), (rh, 1.4)]);
    // head: naturalistic dwarven face, hair combed back under a twisted headband
    f.apply_each(&hb);
    f.apply_each(&hd);
    face_and_hair(cfg, &mut f, &jt, seed);
    // beard: one flowing mass over the jaw, then two plaits down the chest, tucked behind the bib
    let tuck = ap_top[2] - 0.3;
    beard(cfg, &mut f, &jt, tuck, seed);
    // re-lay the bib over the braid ends so they tuck under it
    f.add(Func(apron, v(lo_a[0], lo_a[1], tuck - 1.2), hi_a), 0.12);
    // props
    let zt = anvil(cfg, &mut f, hh, seed);
    let (tang0, _) = blade(cfg, &mut f, zt);
    tongs(cfg, &mut f, lh, tang0 + v(0.15, 0.0, 0.1), cfg.r_haft(0.45));
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    hammer(cfg, &mut f, rh, ax_h, v(-0.2, -1.0, 0.25), rhm);
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    for (x, y, r) in [(-7.6, -2.6, 0.45), (7.4, 2.2, 0.5)] {
        // scraps and clinker
        f.add(Ellipsoid(v(x, y, hh + 0.1), v(r * 1.4, r, r * 0.6), M3::ID), 0.15);
    }
    base_props(cfg, &mut f, hh, seed);
    f.add(Cuboid(v(-5.0, -7.5, hh + 0.25), v(1.1, 0.25, 0.25), 0.1, M3::ID), 0.1); // a bar of stock on the floor
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let base = textured_base(diam, Style::Cobblestone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", jt.crown[2] - hh)])
}

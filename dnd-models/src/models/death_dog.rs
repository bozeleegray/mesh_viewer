//! Death Dog, Medium, 25 mm base: a gaunt, mangy two-headed hound braced on all four legs over a scatter
//! of gnawed bones, hackles up, one head raised and barking, the other low and growling.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, rot, v, M3, V3};
use crate::kits::monster::num::{arange, sign, FieldExt};
use crate::kits::monster::pelt::{fur_pass, Pelt};
use crate::kits::monster::{bugbear, canine, parts, wolf};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Op, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const HS: f64 = 0.86;

fn skeleton(h: f64) -> SkeletonInfo {
    let g = h + 0.15;
    let mut s = SkeletonInfo { g, ..Default::default() };
    // left head high, turned out, barking; right head low, turned out, growling
    s.heads = vec![
        Head { c: v(2.7, -5.8, g + 16.1), r: rot(-16.0, 0.0, 36.0), jaw: 34.0 },
        Head { c: v(-2.6, -6.3, g + 13.0), r: rot(10.0, 0.0, -34.0), jaw: 20.0 },
    ];
    // braced: fore legs splayed slightly, hind legs set back
    s.legs[0] = [v(-1.6, -4.0, g + 11.0), v(-1.75, -2.7, g + 7.9), v(-2.05, -3.6, g + 2.3), v(-2.1, -4.15, g + 0.85)];
    s.legs[1] = [v(1.6, -4.0, g + 11.0), v(1.75, -2.7, g + 7.9), v(2.05, -3.4, g + 2.3), v(2.1, -3.95, g + 0.85)];
    s.legs[2] = [v(1.5, 5.9, g + 11.5), v(1.75, 4.2, g + 7.4), v(1.8, 7.4, g + 3.7), v(1.8, 7.0, g + 0.85)];
    s.legs[3] = [v(-1.5, 5.9, g + 11.5), v(-1.75, 4.0, g + 7.4), v(-1.8, 7.6, g + 3.7), v(-1.8, 7.2, g + 0.85)];
    s
}

/// Long bone lying on the ground: a shaft with two knobbed ends.
fn bone(cfg: &Cfg, ops: &mut Vec<Op>, a: V3, b: V3, r: f64) {
    let (a, b) = (a, b);
    let d = (b - a).unit();
    let sd = d.cross(v(0.0, 0.0, 1.0)).unit();
    ops.push(add(Cone(a, b, cfg.r_feature(r), cfg.r_feature(r * 0.85)), 0.05));
    for p in [a, b] {
        for sg in [-1.0, 1.0] {
            ops.push(add(Sphere(p + sd * sg * r * 0.7, cfg.r_feature(r * 1.15)), 0.06));
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 3907;
    let dd = DIAM;
    let (_, top, r_top) = base_dims(dd);
    let h = cfg.vox(0.095);
    let s = skeleton(top);
    let g = s.g;
    let mut rng = Rng::new(seed);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // ---- starved trunk: keel chest, hard tuck-up, thin loin, sloping croup
    ops.push(add(Ellipsoid(v(0.0, -1.5, g + 11.4), v(2.0, 3.7, 3.05), rot(-6.0, 0.0, 0.0)), 0.0));
    ops.push(add(Ellipsoid(v(0.0, -3.2, g + 9.9), v(1.4, 2.0, 1.95), M3::ID), 0.9));
    ops.push(add(Ellipsoid(v(0.0, -4.2, g + 11.0), v(1.35, 1.2, 1.5), M3::ID), 0.7));
    ops.push(add(Ellipsoid(v(0.0, -2.3, g + 13.9), v(1.35, 2.2, 0.95), M3::ID), 0.8));
    ops.push(add(Ellipsoid(v(0.0, 1.6, g + 11.8), v(1.7, 1.8, 1.85), rot(20.0, 0.0, 0.0)), 0.8));
    ops.push(add(Ellipsoid(v(0.0, 3.4, g + 13.05), v(1.3, 2.5, 1.25), M3::ID), 0.8)); // thin loin
    ops.push(add(Ellipsoid(v(0.0, 5.9, g + 12.7), v(1.75, 2.2, 1.9), rot(-14.0, 0.0, 0.0)), 0.8));
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 1.35, -2.7, g + 12.2), v(0.85, 1.9, 2.6), rot(-25.0, 0.0, 0.0)), 0.7));
        ops.push(add(Ellipsoid(v(sx * 1.35, 5.5, g + 10.5), v(0.95, 2.2, 2.4), rot(24.0, 0.0, 0.0)), 0.8));
        ops.push(add(Sphere(v(sx * 1.35, 4.6, g + 13.4), 0.45), 0.5)); // hip bone (tuber coxae)
        ops.push(add(Sphere(v(sx * 0.75, 7.4, g + 13.15), 0.45), 0.3)); // pin bone
    }
    for y in arange(-0.6, 5.2, 0.85) {
        // spine knobs along the topline
        let zt = interp(y, &[-0.6, 2.0, 3.4, 5.2], &[g + 14.35, g + 14.15, g + 14.3, g + 14.55]);
        ops.push(add(Sphere(v(0.0, y, zt), 0.42), 0.25));
    }
    // ---- neck: one broad root, forking into two necks
    let (root0, fork) = (v(0.0, -3.2, g + 12.8), v(0.0, -4.6, g + 14.0));
    ops.push(add(Cone(root0, fork, 1.95, 1.75), 0.8));
    ops.push(add(Ellipsoid(v(0.0, -4.3, g + 11.6), v(1.45, 1.2, 1.45), M3::ID), 0.7)); // chest bib
    let heads = s.heads.clone();
    let mut napes = Vec::new();
    for hd in &heads {
        let nape = hd.c + hd.r * v(0.0, 1.3, -0.35) * HS;
        napes.push(nape);
        let mid = wolf::lerp(fork, nape, 0.5) + v(0.0, 0.25, 0.35);
        ops.extend(parts::bezier_tube_ops(fork, mid, nape, 1.45, 1.2, 7, 0.5));
    }
    // ---- legs and paws (all four planted)
    for key in [0, 1] {
        ops.extend(wolf::foreleg_ops(cfg, &s.legs[key]));
    }
    for key in [2, 3] {
        ops.extend(wolf::hindleg_ops(cfg, &s.legs[key]));
    }
    // hindquarters: lean hamstring mass behind each thigh and the quadriceps in front, so the hind leg
    // grows out of the haunch instead of standing under it like a post
    for key in [2, 3] {
        let (hp, st) = (s.legs[key][0], s.legs[key][1]);
        let sx = 1.0f64.copysign(hp[0]);
        ops.push(add(Ellipsoid(wolf::lerp(hp, st, 0.42) + v(sx * 0.15, 0.75, -0.1), v(0.85, 0.8, 1.9), rot(-30.0, 0.0, 0.0)), 0.55));
        ops.push(add(Ellipsoid(wolf::lerp(hp, st, 0.55) + v(sx * 0.1, -0.55, 0.1), v(0.75, 0.6, 1.4), rot(22.0, 0.0, 0.0)), 0.5));
    }
    // forequarters: shoulder blade and triceps tying each foreleg into the chest wall
    for key in [0, 1] {
        let (sh, el) = (s.legs[key][0], s.legs[key][1]);
        let sx = 1.0f64.copysign(sh[0]);
        ops.push(add(Ellipsoid(wolf::lerp(sh, el, 0.3) + v(sx * 0.25, 0.35, 0.0), v(0.7, 1.05, 1.6), rot(-12.0, 0.0, 0.0)), 0.55));
    }
    for (key, front, side) in [(0, true, -1.0), (1, true, 1.0), (2, false, 1.0), (3, false, -1.0)] {
        let foot = s.legs[key][3];
        let c = v(foot[0], foot[1] - 0.2, g - 0.1);
        let toe = v(0.12 * sign(foot[0]), -1.0, 0.0).unit();
        let [b, d] = wolf::paw_ops(cfg, c, toe, v(0.0, 0.0, 1.0), 1.0, front, side, false);
        ops.extend(b);
        det.extend(d);
    }
    // ---- rat tail: thin, hanging low, hooking out at the tip
    let tail = vec![v(0.0, 8.0, g + 13.0), v(0.2, 9.4, g + 11.0), v(0.5, 10.0, g + 7.6), v(1.5, 9.6, g + 4.6)];
    ops.extend(parts::bezier_tube_ops(tail[0], v(0.1, 9.0, g + 12.4), tail[1], 0.72, 0.52, 6, 0.25));
    ops.extend(parts::bezier_tube_ops(tail[1], v(0.35, 10.0, g + 9.4), tail[2], 0.52, cfg.r_haft(0.4), 6, 0.15));
    ops.extend(parts::bezier_tube_ops(tail[2], v(0.7, 10.3, g + 5.6), tail[3], cfg.r_haft(0.4), cfg.r_haft(0.3), 6, 0.1));
    // ---- heads
    let mut infos = Vec::new();
    for hd in &heads {
        let (hb, hdet, info) = wolf::head_ops(cfg, hd.c, hd.r, HS, 0.9, 0.92, hd.jaw, 0.16);
        ops.extend(hb);
        det.extend(hdet);
        infos.push(info);
    }
    let mut f = Field::from_ops(&ops, h, 1.4);
    // ---- fur: short and bristly, hackles raised along the neck and spine
    let lf = s.legs.iter().map(|j| (wolf::lerp(j[1], j[2], 0.5), j[3], 1.0)).collect::<Vec<_>>();
    let mut regions = Vec::new();
    for (hd, info) in heads.iter().zip(&infos) {
        let (hc, h_r) = (hd.c, hd.r);
        regions.push(Pelt::sharp_locks(&[(info.muzzle0, info.muzzle1, 1.0)], h_r * v(0.0, 1.0, 0.3), 0.18, 0.3, 0.025, seed));
        regions.push(Pelt::sharp_locks(
            &[(hc, info.skull, 1.5), (info.brow, info.muzzle0, 0.9)],
            h_r * v(0.0, 1.0, 0.2),
            0.22,
            0.4,
            0.05,
            seed + 1,
        ));
    }
    let neck_caps = [napes.iter().copied().map(|n_| (fork, n_, 1.6)).collect::<Vec<_>>(), vec![(root0, fork, 2.2)]].concat();
    regions.push(Pelt::sharp_locks(&neck_caps, v(0.0, 0.8, -0.6), 0.32, 0.7, 0.12, seed + 2)); // neck: short, back and down
    regions.push(Pelt::sharp_locks(
        &[(v(0.0, -3.0, g + 14.6), v(0.0, 6.0, g + 14.4), 0.75)],
        v(0.0, 0.3, 0.95),
        0.26,
        0.9,
        cfg.pick(0.2, 0.1),
        seed + 3,
    )); // hackles: up
    regions.push(Pelt::sharp_locks(&lf, v(0.0, 0.15, -1.0), 0.2, 0.34, 0.03, seed + 4)); // lower legs: close
    regions.push(Pelt::sharp_locks(&[(tail[0], wolf::lerp(tail[0], tail[1], 0.45), 0.9)], v(0.05, 0.35, -0.94), 0.16, 0.3, 0.02, seed + 5)); // tail root: a last scrap of fur
    let body_fur = Pelt::sharp_locks(&[], v(0.0, 0.95, -0.3), 0.3, 0.6, 0.075, seed + 6);
    let mut quiet = Vec::new();
    for info in &infos {
        quiet.push((info.muzzle1, info.nose, 0.65));
        quiet.push((info.jaw0, info.jaw1, 0.65));
    }
    let mange = vec![
        (v(-1.9, 0.2, g + 11.6), v(-1.9, 1.0, g + 10.9), 0.55),
        (v(1.7, -2.2, g + 12.9), v(1.8, -1.6, g + 12.2), 0.4),
        (v(1.85, 5.9, g + 11.6), v(1.85, 6.4, g + 11.0), 0.45),
    ]; // right flank; left shoulder; left haunch
    let tail_bare = vec![(wolf::lerp(tail[0], tail[1], 0.55), tail[1], 0.8), (tail[1], tail[2], 0.8), (tail[2], tail[3], 0.7)];
    fur_pass(&mut f, &regions, &body_fur, &[[quiet.clone(), mange.clone()].concat(), tail_bare.clone()].concat(), 0.8);
    // ---- ribs: grooves between them down both flanks (after the fur, so they read through it)
    let gr = cfg.pick(0.17, 0.3);
    for sx in [-1.0, 1.0] {
        for k in 0..6 {
            let y = -2.9 + 0.78 * k as f64;
            let o = v(0.0, y + 0.3, g + 11.6);
            canine::surface_groove(
                &mut f,
                o,
                v(sx * 0.55, -0.12, 0.85),
                v(sx * 0.9, 0.22 + 0.04 * k as f64, -0.45),
                gr,
                cfg.pick(0.12, 0.22),
                10,
                cfg.pick(0.02, -0.12),
            );
        }
    }
    // mange: raw skin with small pocks
    for (a, b, r) in mange.iter().copied() {
        for _ in 0..4 {
            let c = wolf::lerp(a, b, rng.uniform(0.0, 1.0)) + V3(std::array::from_fn(|_| rng.normal(0.0, r * 0.4)));
            let d = (c - v(0.0, c[1], g + 11.8)).unit();
            let pt = bugbear::first_hit(&mut f, c - d * 1.5, d, 3.0);
            if let Some(pt) = pt {
                f.sub(Sphere(pt + d * 0.08, cfg.pick(0.16, 0.26)), 0.05);
            }
        }
    }
    // bare rat tail: fine annular rings of scaly skin (resin only)
    if !cfg.fdm {
        let mut tpts = Vec::new();
        for (a, m_, b) in [(tail[1], v(0.35, 10.0, g + 9.4), tail[2]), (tail[2], v(0.7, 10.3, g + 5.6), tail[3])] {
            for t in linspace(0.0, 1.0, 12).take(11) {
                tpts.push(a * (1.0 - t).powi(2) + m_ * (2.0 * (1.0 - t) * t) + b * (t * t));
            }
        }
        for (p0, p1) in tpts.windows(2).map(|w| (w[0], w[1])) {
            let ax_ = (p1 - p0).unit();
            let u_ = ax_.cross(v(1.0, 0.0, 0.0)).unit();
            let v_ = ax_.cross(u_);
            let mut ring = Vec::new();
            for q in linspace(0.0, 2.0 * PI, 13) {
                let dv = u_ * q.cos() + v_ * q.sin();
                let hit = bugbear::first_hit(&mut f, p0, dv, 1.5);
                if let Some(hit) = hit {
                    ring.push(hit);
                }
            }
            for (a, b) in ring.windows(2).map(|w| (w[0], w[1])) {
                f.sub(Cone(a, b, 0.05, 0.05), 0.02);
            }
        }
    }
    // three healed claw scars on the left flank
    for k in 0..3 {
        let o = v(0.0, 0.6 + 0.55 * k as f64, g + 11.8 + 0.2 * k as f64);
        canine::surface_groove(&mut f, o, v(1.0, -0.6, 0.75), v(1.0, 0.55, -0.2), cfg.pick(0.12, 0.22), 0.06, 9, 0.0);
    }
    f.apply_each(&det);
    for info in &infos {
        canine::surface_details(&mut f, info);
    }
    // ---- iron collar round the neck root, with studs
    let ax = (fork - root0).unit();
    let cc = wolf::lerp(root0, fork, 0.45);
    let u = ax.cross(v(1.0, 0.0, 0.0)).unit();
    let vv = ax.cross(u);
    let mut ring = Vec::new();
    for q in linspace(0.0, 2.0 * PI, 29) {
        let dvec = u * q.cos() + vv * q.sin();
        let pt = bugbear::first_hit(&mut f, cc, dvec, 4.5);
        ring.push(pt.map_or(cc + dvec * 2.0, |pt| pt) - dvec * 0.08);
    }
    let rb = cfg.pick(0.34, 0.55);
    let mut cops = Vec::new();
    for (a, b) in ring.windows(2).map(|w| (w[0], w[1])) {
        cops.push(add(Cone(a, b, rb, rb), 0.1));
    }
    for (p0, p1) in ring.windows(2).map(|w| (w[0], w[1])) {
        // second, offset band for a flat strap
        cops.push(add(Cone(p0 + ax * 0.45, p1 + ax * 0.45, rb, rb), 0.15));
    }
    for j in [2, 8, 14, 20, 26] {
        let pt = ring[j] + ax * 0.22;
        let out = (pt - (cc + ax * (pt - cc).dot(ax))).unit();
        cops.push(add(Cone(pt, pt + out * 0.65, cfg.r_feature(0.32), cfg.r_feature(0.12)), 0.06));
    }
    f.apply_each(&cops);
    // ---- ears last; the right head's right ear torn to a notch
    for (i, hd) in heads.iter().enumerate() {
        f.apply_each(&wolf::ear_ops(cfg, hd.c, hd.r, HS));
        if i == 1 {
            let pt = |q: V3| hd.c + hd.r * q * HS;
            f.sub(Sphere(pt(v(-1.62, 1.15, 2.05)), 0.42 * HS), 0.05);
            f.sub(Sphere(pt(v(-1.35, 1.45, 2.55)), 0.22 * HS), 0.04);
        }
    }
    // keep everything above the ground plane and inside the base
    f.map(|p, d| d.max(top - 0.6 - p[2]));
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.25)));
    let tops = heads.iter().map(|hd| f.surface_point(hd.c, v(0.0, 0.0, 1.0), 40.0)).collect::<Vec<_>>();
    let tops = tops.iter().copied().flatten().map(|t| t[2] - top).collect::<Vec<_>>();
    let head_top = tops.into_iter().reduce(f64::max); // -> info
    let m_body = f.to_solid()?;
    // ---- ground: gnawed bones, pebbles and dry grass
    let mut gops = Vec::new();
    bone(cfg, &mut gops, v(-3.6, -8.6, top + 0.3), v(1.2, -10.2, top + 0.3), 0.34); // femur between the fore paws
    bone(cfg, &mut gops, v(4.2, -7.0, top + 0.25), v(6.8, -4.6, top + 0.25), 0.26); // split shin bone
    gops.push(sub(Cone(v(6.3, -5.0, top + 0.6), v(7.3, -4.1, top + 0.6), 0.22, 0.22), 0.04)); // split end
    let rib = linspace(0.2, 1.9, 7).map(|t| v(-7.8 + 2.2 * t.sin(), -3.0 + 2.6 * t.cos() - 2.6, top + 0.25)).collect::<Vec<_>>();
    for (a, b) in rib.windows(2).map(|w| (w[0], w[1])) {
        gops.push(add(Cone(a, b, cfg.r_feature(0.24), cfg.r_feature(0.24)), 0.05));
    }
    for (c, r) in [([-6.4, 6.8], 0.55), ([8.1, 1.6], 0.45), ([-9.2, -2.0], 0.4), ([5.0, 8.6], 0.5), ([-0.6, -11.2], 0.42)] {
        gops.push(add(Ellipsoid(v(c[0], c[1], top + 0.1), v(r * 1.2, r, r * 0.7), rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.12));
    }
    for (cx, cy) in [(-8.0, 3.6), (7.6, -1.8), (3.2, 9.4)] {
        for _ in 0..8 {
            let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 0.8));
            let p0 = v(cx + r * a.cos(), cy + r * a.sin(), top - 0.2);
            let lean = rng.uniform(25.0, 55.0);
            let ln = rng.uniform(1.0, 1.8);
            let d = v(a.cos() * lean.to_radians().sin(), a.sin() * lean.to_radians().sin(), lean.to_radians().cos());
            let mid = p0 + v(0.0, 0.0, ln * 0.5) + d * ln * 0.2;
            gops.extend(parts::bezier_tube_ops(p0, mid, p0 + d * ln, cfg.r_feature(0.3), cfg.r_feature(0.2), 4, 0.05));
        }
    }
    let ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    let base = textured_base(dd, Style::Earth, seed, cfg)?;
    let solid = base.union(&ground.to_solid()?).union(&m_body);
    Ok(Built { pieces: vec![("", solid)], info: head_top.map(|t| ("head_top", t)).into_iter().collect() })
}

/// Joints of the legs (right and left fore, left and right hind) and the placement of the heads.
#[derive(Default)]
struct SkeletonInfo {
    g: f64,
    heads: Vec<Head>,
    legs: [[V3; 4]; 4],
}

#[derive(Clone)]
struct Head {
    c: V3,
    r: M3,
    jaw: f64,
}

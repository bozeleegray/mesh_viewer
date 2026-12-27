//! Tarrasque (#1168), Gargantuan in the SRD, on the 50 mm Large base like the other giants of this set: the beast
//! wading through a walled town. The town is modelled far below the 28 mm figure scale, so the monster reads at its
//! true size beside houses that reach only to its shins.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::arthro::{Station, Sweep};
use crate::kits::monster::num::{arange, one_piece, Cells};
use crate::kits::monster::{undead, young_dragon};
use crate::kits::place::{frame, Local};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const SH_C: V3 = v(0.0, 4.4, 19.9);
const SH_R: V3 = v(9.6, 12.4, 8.8);
const TOWER: [f64; 2] = [14.2, -13.2];
const TOWER_H: f64 = 11.4;
const TOWER_R: f64 = 2.5;

/// Axes of the shell: across, along the spine, outward.
fn shell_axes() -> M3 {
    let n = v(0.0, 0.7, 0.71).unit();
    M3([v(1.0, 0.0, 0.0), v(0.0, -n[2], n[1]), n])
}

/// Scute centers (x, s) in the shell frame: staggered rows along the spine; row 0 is the midline.
fn scutes() -> Vec<V3> {
    let mut out = Vec::new();
    for (row, (x, n)) in [(0.0, 6), (3.6, 5), (7.0, 4)].into_iter().enumerate() {
        for sg in (if row == 0 { &[1.0][..] } else { &[-1.0, 1.0][..] }).iter().copied() {
            for i in 0..n {
                out.push(v(sg * x, (i as f64 - (n as f64 - 1.0) / 2.0) * 3.7, row as f64));
            }
        }
    }
    out
}

/// Point and outward normal on the dome above (x, s).
fn shell_point(x: f64, s: f64, h: f64) -> [V3; 2] {
    let M3([ex, sh_s, sh_n]) = shell_axes();
    let q = (1.0 - (x / SH_R[0]).powi(2) - (s / SH_R[1]).powi(2)).max(0.02);
    let n = SH_R[2] * q.sqrt();
    let p = SH_C + v(0.0, 0.0, h) + ex * x + sh_s * s + sh_n * n;
    let d = (ex * x / SH_R[0].powi(2) + sh_s * s / SH_R[1].powi(2) + sh_n * n / SH_R[2].powi(2)).unit();
    [p, d]
}

fn carapace(cfg: &Cfg, h: f64, seed: u64) -> Vec<Op> {
    let cc = SH_C + v(0.0, 0.0, h);
    let ax = shell_axes();
    let M3([_, sh_s, sh_n]) = ax;
    let e = Ellipsoid(cc, SH_R, ax);
    let pt = scutes().iter().copied().map(|V3([x, s, _])| v(x, s, 0.0)).collect::<Vec<_>>();
    let tree = Cells::new(&pt, 3.7);
    let nz = Noise3::new(1.7, seed);
    let rings = cfg.pick(7.5, 5.0);
    let func_ = move |p: V3| {
        let (x, y, z) = (p[0] - cc[0], p[1] - cc[1], p[2] - cc[2]);
        let s = y * sh_s[1] + z * sh_s[2];
        let n = y * sh_n[1] + z * sh_n[2];
        let d = Prim::at(&e, p);
        let w = 0.35 * nz.at(p);
        let [(_, c), (_, d2)] = tree.nearest(v(x + w, s + w, 0.0));
        let gap = d2 - c;
        let edge = (gap / 0.9).clamp(0.0, 1.0);
        let lift = 0.62 * edge * (2.0 - edge) + 0.5 * (1.0 - c / 2.0).clamp(0.0, 1.0); // plates rise to a boss
        let ring = 0.09 * (c * rings).sin() * edge; // growth rings
        let rim = 0.55 * (-((n - 0.9) / 0.75).powi(2)).exp(); // thick rolled edge
        let q = ((n - 1.4) / 1.0).clamp(0.0, 1.0);
        smax((d - (lift + ring) * q - rim + 0.25) * 0.85, 0.2 - n, 0.5)
    };
    let mut ops = vec![add(Func(func_, cc - V3::splat(14.0), cc + V3::splat(14.0)), 0.35)];
    let tip = cfg.pick(0.36, 0.54);
    for V3([x, s, row]) in scutes().iter().copied() {
        let [p0, d] = shell_point(x, s, h);
        let l = [4.7, 3.9, 2.8][row as usize] * (1.0 - 0.35 * (s.abs() / 10.0).powi(2));
        let r = [1.35, 1.2, 1.0][row as usize];
        ops.extend(horn(p0 - d * 0.5, d, l + 0.6, r, tip, -sh_s * 0.35));
    }
    for sg in [-1.0, 1.0] {
        // spines round the rim
        for t in arange(-64.0, 75.0, 17.0).map(|a| a.to_radians()) {
            let o = v(sg * t.cos() * SH_R[0], 0.0, 0.0) + sh_s * t.sin() * SH_R[1];
            let p0 = cc + o * 1.0 + sh_n * 0.9;
            ops.extend(horn(p0 - o.unit() * 0.6, (o.unit() + sh_n * 0.15 - sh_s * 0.2).unit(), 2.9, 0.95, tip, -sh_s * 0.3));
        }
    }
    ops
}

/// Tapered, slightly curved spike as one blended tube.
fn horn(p: V3, d: V3, l: f64, r0: f64, r1: f64, bend: V3) -> Vec<Op> {
    let t = linspace(0.0, 1.0, 7).collect::<Vec<_>>();
    let w = t.iter().map(|&u| p + d * l * u + bend * l * u * u).collect::<Vec<_>>();
    let r = t.iter().map(|&u| r0 * (1.0 - u).powf(0.85) + r1).collect::<Vec<_>>();
    undead::tube_chunks(&w, &r, 8, true).into_iter().map(|q| add(q, 0.3)).collect()
}

/// (skin parts, hard parts added after the skin texture); L: x side, y up, z forward.
fn head(cfg: &Cfg, l: &Local) -> [Vec<Op>; 2] {
    let (mut mm, mut h) = (Vec::new(), Vec::new());
    let jr = rot(41.0, 0.0, 0.0);
    let hinge = v(0.0, -1.5, 0.2);
    let j = |x: f64, y: f64, z: f64| {
        let q = v(x, y, z);
        hinge + jr * q
    };
    mm.push(add(l.ell([0.0, 0.5, 0.2], [3.3, 2.7, 3.4]), 1.2));
    mm.push(add(l.ell([0.0, 0.35, 4.0], [2.5, 1.75, 3.8]), 0.9));
    mm.push(add(l.ell([0.0, 0.15, 6.9], [2.15, 1.5, 1.9]), 0.7));
    mm.push(add(l.ell_r(j(0.0, -0.75, 3.2).0, [2.35, 1.1, 4.4], jr), 0.6)); // lower jaw
    mm.push(add(l.ell_r(j(0.0, -0.6, 6.2).0, [1.75, 1.05, 1.6], jr), 0.6));
    for sg in [-1.0, 1.0] {
        mm.push(add(l.ell_r([sg * 2.2, -1.4, 0.4], [1.4, 2.1, 2.0], rot(18.0, 0.0, 0.0)), 0.9)); // jaw muscle
        mm.push(add(l.cone([sg * 1.1, 1.75, 5.6], [sg * 2.1, 2.1, 2.0], 0.55, 0.9), 0.6)); // brow running down to the snout
        mm.push(add(l.ell([sg * 1.1, 1.2, 7.6], [0.75, 0.65, 0.8]), 0.4)); // nostril mound
    }
    // mouth: hollow between the jaws
    h.push(sub(l.ell_r([0.0, -1.55, 5.0], [1.75, 0.75, 4.4], rot(4.0, 0.0, 0.0)), 0.2));
    h.push(sub(l.ell_r(j(0.0, 0.55, 4.6).0, [1.7, 0.95, 3.9], jr), 0.2));
    let tt = young_dragon::catmull(&[l.at(j(0.0, 0.0, 1.8)), l.at(j(0.0, 0.35, 4.0)), l.at(j(0.0, 0.55, 5.6)), l.at(j(0.0, 1.2, 6.8))], 5);
    for q in undead::tube_chunks(&tt, &linspace(0.95, 0.55, tt.len()).map(|a| a * l.s).collect::<Vec<_>>(), 20, true) {
        h.push(add(q, 0.25));
    }
    let tip = cfg.pick(0.32, 0.5) / l.s;
    let root = cfg.pick(0.58, 0.66);
    let n = if cfg.fdm { 5 } else { 6 };
    for sg in [-1.0, 1.0] {
        // teeth, following the U of each jaw; the second from the front is a tusk
        for i in 0..n {
            let u = i as f64 / (n as f64 - 1.0);
            let (x, z) = (sg * (0.55 + 1.35 * (u * PI / 2.0).sin().powf(0.8)), 8.1 - 5.4 * u.powf(1.25));
            let ln = [0.9, 1.75, 1.0, 1.2, 0.85, 0.6][i];
            h.push(add(l.cone([x, -0.55, z], [x * 1.04, -1.05 - ln, z - 0.15], root, tip), 0.12));
            let (x, z) = (sg * (0.42 + 1.4 * (u * PI / 2.0).sin().powf(0.8)), 7.2 - 5.0 * u.powf(1.25));
            let ln = [0.7, 1.55, 0.8, 1.0, 0.7, 0.5][i];
            h.push(add(l.cone(j(x, -0.15, z).0, j(x * 1.05, 0.45 + ln, z - 0.2).0, root, tip), 0.12));
        }
        h.push(sub(l.ell([sg * 1.25, 1.35, 8.35], [0.42, 0.36, 0.5]), 0.12));
        let e = v(sg * 2.2, 0.85, 3.8); // eye under the brow
        h.push(sub(l.ell((e + v(sg * 0.55, 0.0, 0.1)).0, [0.75, 0.6, 0.95]), 0.15));
        h.push(add(l.sphere((e + v(sg * 0.1, 0.0, 0.05)).0, 0.68), 0.0));
        h.push(add(l.cone((e + v(sg * 0.05, 0.6, 1.6)).0, (e + v(sg * 0.6, 1.0, -1.1)).0, 0.42, 0.75), 0.55));
        let w = young_dragon::catmull(
            &[v(sg * 2.0, 2.0, -0.8), v(sg * 4.4, 3.5, -1.5), v(sg * 6.3, 4.4, 0.4), v(sg * 6.3, 5.0, 3.8), v(sg * 5.0, 6.2, 6.6)]
                .into_iter()
                .map(|q| l.at(q))
                .collect::<Vec<_>>(),
            8,
        );
        let r = linspace(0.0, 1.0, w.len())
            .map(|t| 1.55 * (1.0 - t).powf(0.75) + cfg.pick(0.36, 0.5) + if t < 0.6 { 0.1 * (t * 62.0).sin() } else { 0.0 })
            .map(|r| r * l.s)
            .collect::<Vec<_>>();
        for q in undead::tube_chunks(&w, &r, 40, true) {
            h.push(add(q, 0.4));
        }
        for (y, z, ln) in [(0.0, -1.6, 2.8), (-1.6, -1.3, 2.5), (-3.0, -0.6, 1.9)] {
            // cheek spines, swept back
            h.extend(horn(l.p(sg * 2.6, y, z), (l.r * v(sg * 1.0, 0.1 * y, -0.75)).unit(), ln * l.s, 0.7, tip * l.s, v(0.0, 0.0, 0.1)));
        }
    }
    for (z, ln) in [(6.2, 0.9), (4.4, 1.2), (2.4, 1.5), (0.3, 1.9)] {
        // crest along the snout
        h.extend(horn(
            l.p(0.0, 1.6 + (if z < 3.0 { 0.4 } else { 0.0 }), z),
            (l.r * v(0.0, 1.0, -0.45)).unit(),
            (ln + 0.5) * l.s,
            0.7,
            tip * l.s,
            v(0.0, 0.0, 0.0),
        ));
    }
    // chin spikes
    for sg in [-1.0, 1.0] {
        h.extend(horn(
            l.at(j(sg * 0.9, -1.2, 6.4)),
            (l.r * jr * v(sg * 0.3, -1.0, -0.2)).unit(),
            1.7 * l.s,
            0.6,
            tip * l.s,
            v(0.0, 0.0, 0.0),
        ));
    }
    [mm, h]
}

/// Limb through joints J; bulk: (centre, radii, direction) muscle masses.
fn limb(j: &[V3], r: &[f64], bulk: &[(V3, V3, V3)]) -> Vec<Op> {
    let mut m = bulk.iter().map(|&(c, rad, d)| add(Ellipsoid(c, rad, frame(d, UP)), 1.2)).collect::<Vec<_>>();
    m.push(add(young_dragon::limb_tube(j, r, 7, &[]), 0.8));
    m
}

fn digit(cfg: &Cfg, pts: &[V3], r: &[f64], claw: f64, down: V3) -> (Vec<Op>, Vec<Op>) {
    let r = r.iter().copied().map(|q| q + cfg.pick(0.0, 0.06)).collect::<Vec<_>>();
    (
        vec![add(young_dragon::limb_tube(pts, &r, 5, &[]), 0.35)],
        young_dragon::claw_ops(cfg, pts[pts.len() - 1], (pts[pts.len() - 1] - pts[pts.len() - 2]).unit(), down, claw, 0.62),
    )
}

/// Three broad toes with claws and a heel spur; g: height of the ground under it.
fn foot(cfg: &Cfg, ball: V3, yaw: f64, g: f64) -> (Vec<Op>, Vec<Op>) {
    let (mut m, mut h) = (vec![add(Ellipsoid(ball + v(0.0, 0.3, 0.1), v(2.7, 2.6, 1.7), rot(0.0, 0.0, yaw)), 0.9)], Vec::new());
    for t in [-36.0, 0.0, 36.0] {
        let a = (t + yaw).to_radians();
        let d = v(a.sin(), -a.cos(), 0.0);
        let (mut p0, p1, mut p2) = (ball + d * 1.0, ball + d * 2.9 + v(0.0, 0.0, 0.35), ball + d * 4.2);
        (p0[2], p2[2]) = (g + 1.3, g + 0.95);
        let (a_, b_) = digit(cfg, &[p0, p1, p2], &[1.25, 1.15, 0.95], 2.3, v(0.0, 0.0, -0.8));
        m.extend(a_);
        h.extend(b_);
    }
    (m, h)
}

/// Belly plates across the underside of the trunk, throat and tail; a scale mosaic everywhere else.
fn skin(cfg: &Cfg, f: &mut Field, seed: u64, sw: &Sweep, quiet: &[(V3, f64)]) {
    let mut rng = Rng::new(seed);
    let (lo, hi) = (f.lo, f.lo + V3(f.n.map(|n| f.h * n as f64)));
    // points on a grid of pitch a, each moved by up to jit pitches
    let mut lattice = |a: f64, jit: f64| {
        let g = [0, 1, 2].map(|k| arange(lo[k] - a, hi[k] + a, a).collect::<Vec<_>>());
        let mut pts = Vec::new();
        for &x in &g[0] {
            for &y in &g[1] {
                for &z in &g[2] {
                    pts.push(v(x, y, z) + V3(std::array::from_fn(|_| rng.uniform(-jit, jit))) * a);
                }
            }
        }
        Cells::new(&pts, a)
    };
    let a = cfg.pick(1.15, 1.6);
    let (small, large) = (lattice(a, 0.38), lattice(4.4, 0.45));
    let fine = linspace(0.0, sw.length(), (sw.length() / 0.12) as usize).collect::<Vec<_>>();
    let at = fine.iter().map(|&s| sw.at(s)).collect::<Vec<_>>();
    let line = Cells::new(&at.iter().map(|q| q.p).collect::<Vec<_>>(), 1.0);
    f.map(|p, d| {
        if d.abs() >= 0.9 {
            return d;
        }
        let [(_, d1), (_, d2)] = small.nearest(p);
        let gap = ((d2 - d1) / (0.34 * a)).clamp(0.0, 1.0);
        let mut scale = 0.22 * (gap * (2.0 - gap)) - 0.11;
        let [(_, b)] = large.nearest(p);
        scale += 0.32 * (1.0 - (b / 1.25).powi(2)).clamp(0.0, 1.0).powf(0.7);
        let [(i, dist)] = line.nearest(p);
        let Station { p: c, d: dorsal, s: side, r: rr, .. } = at[i];
        let ang = (p - c).dot(side).atan2((p - c).dot(dorsal)).abs();
        let belly = ((ang - 2.28) / 0.12).clamp(0.0, 1.0)
            * ((1.45 * rr + 0.6 - dist) / 0.5).clamp(0.0, 1.0)
            * ((fine[i] - 9.0) / 3.0).clamp(0.0, 1.0);
        let pitch = 1.95;
        let u = modulo(fine[i] / pitch, 1.0);
        let plate = 0.42 * (u / 0.8).clamp(0.0, 1.0).powf(0.6) * ((1.0 - u) / 0.16).clamp(0.0, 1.0).powf(0.6) - 0.2;
        let lip = -0.22 * (-((ang - 2.31) / 0.07).powi(2)).exp();
        let mut disp = scale * (1.0 - belly) + (plate + lip) * belly;
        for (c, r) in quiet.iter().copied() {
            // calmer hide on the face
            disp *= 1.0 - 0.55 * ((r - (p - c).len()) / 1.5).clamp(0.0, 1.0);
        }
        d - disp
    });
}

/// Gabled house (footprint w x l, eaves at h) with a tiled roof, door, windows and chimney.
fn house(cfg: &Cfg, c: &[f64; 2], yaw: f64, w: f64, l: f64, h: f64, top_: f64, tilt: &[f64; 2], chimney: bool) -> Vec<Op> {
    let r = rot(tilt[0], tilt[1], yaw);
    let ll = Local::new(v(c[0], c[1], top_ - 0.3), r, 1.0);
    let slope = 50.0f64.to_radians();
    let ov = 0.45;
    let rise = (w / 2.0 + ov) * slope.tan();
    let eaves = cfg.pick(1.1, 1.35);
    let roof = {
        let ll = ll.clone();
        move |p: V3| {
            let d = v(p[0] - ll.c[0], p[1] - ll.c[1], p[2] - ll.c[2]);
            let x = (0..3).map(|k| r.0[0][k] * d[k]).sum::<f64>();
            let y = (0..3).map(|k| r.0[1][k] * d[k]).sum::<f64>();
            let z = (0..3).map(|k| r.0[2][k] * d[k]).sum::<f64>();
            let under = h - eaves - z;
            let s = x.abs() * slope.sin() + (z - h - rise + 0.35) * slope.cos();
            let course = modulo(x.abs() / 0.85, 1.0);
            let s = s - 0.16 * course;
            s.max(under).max((y.abs() - l / 2.0 - ov).max(x.abs() - w / 2.0 - ov))
        }
    };
    let ext = w.max(l) * 0.8 + 1.2;
    let top = h + rise + 1.0;
    let mut ops = vec![
        add(ll.cuboid([0.0, 0.0, h / 2.0], [w / 2.0, l / 2.0, h / 2.0 + 0.2], 0.1), 0.05),
        add(Func(roof, ll.c - v(ext, ext, 1.0), ll.c + v(ext, ext, top + 0.8)), 0.0),
        add(ll.cone([0.0, -l / 2.0 - ov, h + rise - 0.6], [0.0, l / 2.0 + ov, h + rise - 0.6], 0.42, 0.42), 0.05),
    ];
    for sg in [-1.0, 1.0] {
        ops.push(sub(ll.cuboid([0.0, sg * (l / 2.0 + ov + 0.1), h + 0.9], [0.42, 0.45, 0.5], 0.05), 0.0)); // gable window
        for y in [-l / 4.0, l / 4.0] {
            ops.push(sub(ll.cuboid([sg * (w / 2.0 + 0.05), y, h * 0.36], [0.32, 0.42, 0.45], 0.05), 0.0));
        }
    }
    ops.push(sub(ll.cuboid([0.1, -l / 2.0 - 0.05, 0.9], [0.5, 0.35, 1.0], 0.05), 0.0));
    if chimney {
        let q = v(w * 0.24, l * 0.22, 0.0);
        ops.push(add(ll.cuboid((q + v(0.0, 0.0, h + rise * 0.55 + 0.6)).0, [0.62, 0.62, rise * 0.5 + 0.7], 0.08), 0.0));
        ops.push(add(ll.cuboid((q + v(0.0, 0.0, h + rise * 1.05 + 1.0)).0, [0.78, 0.78, 0.25], 0.05), 0.0));
    }
    ops
}

/// Block joints cut into distance d; u: length along the wall, z: height.
fn masonry(d: f64, u: f64, z: f64, row: f64, ln: f64, dep: f64) -> f64 {
    let j = (z / row).floor();
    let a = (modulo(z / row, 1.0) - 0.5).abs() * row;
    let b = (modulo((u + 0.5 * ln * modulo(j, 2.0)) / ln, 1.0) - 0.5).abs() * ln;
    let e = (row / 2.0 - a).min(ln / 2.0 - b);
    d + dep * (1.0 - e / 0.14).clamp(0.0, 1.0)
}

/// Curved, battlemented wall; spans: (start, end) in degrees, ending in ragged breaks.
fn town_wall(top_: f64, r: f64, h: f64, spans: [(f64, f64, bool, bool); 3], seed: u64) -> Vec<Op> {
    let th = 0.95;
    let nz = Arc::new(Noise3::new(1.2, seed));
    let func_ = {
        let nz = nz.clone();
        move |p: V3| {
            let (q, t) = (p[0].hypot(p[1]), p[1].atan2(p[0]).to_degrees());
            let (z, u) = (p[2] - top_, t.to_radians() * r);
            let n = nz.at(p);
            let i = (u / 2.6).floor();
            let tm = ((i + 0.275) * 2.6 / r).to_degrees(); // middle of the merlon in this bay
            let merlon = modulo(u / 2.6, 1.0) < 0.55;
            let k = PI / 180.0 * r;
            let mut gap = 99.0;
            let mut keep = false;
            let mut cap: f64 = 0.0;
            for (a, b, ra, rb) in spans {
                let e = (a - t).max(t - b) * k;
                gap = f64::min(gap, e);
                // whole merlons only, and none on the broken steps
                keep |= (tm - a) * k > (if ra { 5.2 } else { 0.8 }) && (b - tm) * k > (if rb { 5.2 } else { 0.8 });
                for (lim, brk) in [(t - a, ra), (b - t, rb)] {
                    // stepped collapse toward a broken end
                    if brk {
                        let step = ((lim * k).clamp(0.0, 99.0) / 1.1).floor();
                        cap = cap.max(if e < 0.5 { (3.15 - step * 0.8).clamp(0.0, 9.0) } else { 0.0 });
                    }
                }
            }
            let top = (if merlon && keep { h } else { h - 1.15 - cap }) + 0.08 * n;
            let d = ((q - r).abs() - th - 0.35 * (1.0 - z / 1.2).clamp(0.0, 1.0)).max(gap);
            let d = masonry(d, u, z, 1.0, 1.9, 0.13);
            d.max(z - top) * 0.9
        }
    };
    vec![add(Func(func_, v(-r - 2.0, -r - 2.0, top_ - 0.5), v(r + 2.0, 2.0, top_ + h + 0.4)), 0.0)]
}

/// Round wall tower with arrow slits and a corbelled, battlemented top, cracked by the hand on it.
fn tower(c: &[f64; 2], r: f64, h: f64, top: f64) -> Vec<Op> {
    let cc = v(c[0], c[1], top);
    let func_ = move |p: V3| {
        let (x, y, z) = (p[0] - cc[0], p[1] - cc[1], p[2] - cc[2]);
        let (q, t) = (x.hypot(y), y.atan2(x));
        let rad = r + 0.5 * (1.0 - z / 1.6).clamp(0.0, 1.0) + 0.6 * ((z - h + 2.6) / 0.7).clamp(0.0, 1.0);
        let d = masonry(q - rad, t * r, z, 1.0, 1.9, 0.13);
        let cren = if modulo(t / (2.0 * PI) * 8.0, 1.0) < 0.56 { h } else { h - 1.2 };
        let d = d.max(z - cren);
        let well = (q - (r - 0.75)).max(h - 1.9 - z);
        d.max(-well) * 0.9
    };
    let mut ops = vec![add(Func(func_, cc - v(r + 1.6, r + 1.6, 0.5), cc + v(r + 1.6, r + 1.6, h + 0.4)), 0.0)];
    for (t, z) in [(-100.0, 4.2), (-20.0, 6.0), (-160.0, 7.0), (80.0, 5.0)] {
        let t = f64::to_radians(t);
        let d = v(t.cos(), t.sin(), 0.0);
        ops.push(sub(Cuboid(cc + d * r + v(0.0, 0.0, z), v(0.4, 0.27, 0.85), 0.05, rot(0.0, 0.0, t.to_degrees())), 0.0));
    }
    ops
}

/// Heap of blocks, planks and tiles.
fn rubble(c: &[f64; 2], rad: f64, h: f64, top: f64, n: usize, rng: &mut Rng) -> Vec<Op> {
    let c = v(c[0], c[1], top);
    let nz = Noise3::new(0.9, n as u64);
    let mut ops = vec![add(Displace(Ellipsoid(c, v(rad, rad * 0.85, h), M3::ID), move |p: V3| 0.3 * nz.at(p), 0.35), 0.2)];
    for i in 0..n {
        let (t, q) = (rng.uniform(0.0, 2.0 * PI), rad * rng.uniform(0.15, 1.05));
        let p0 = c + v(q * t.cos(), 0.85 * q * t.sin(), h * (1.0 - (q / rad).powi(2)).max(0.0).sqrt() * 0.9 + 0.15);
        let r = rot(rng.uniform(-40.0, 40.0), rng.uniform(-40.0, 40.0), rng.uniform(0.0, 180.0));
        if i % 4 == 0 {
            // beam
            ops.push(add(Cuboid(p0, v(rng.uniform(1.2, 1.9), 0.38, 0.38), 0.06, r), 0.05));
        } else {
            ops.push(add(Cuboid(p0, V3(std::array::from_fn(|_| rng.uniform(0.45, 0.85))), 0.1, r), 0.05));
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 697;
    let dd = DIAM;
    let (_, top, r_top) = base_dims(dd);
    let mut rng = Rng::new(seed);
    let h = cfg.vox(cfg.pick(0.172, 0.178));
    let vv = |x: f64, y: f64, z: f64| v(x, y, top + z);
    let mut f = Field::new(v(-r_top, -r_top, top - 0.8), v(r_top, r_top, top + 40.0), h);
    // spine from the tail tip to the skull
    let sw = Sweep::new(
        &[
            vv(-17.6, -4.2, 4.6),
            vv(-19.4, 1.4, 3.0),
            vv(-18.4, 8.0, 2.6),
            vv(-13.6, 14.2, 3.2),
            vv(-6.6, 16.0, 5.4),
            vv(-1.4, 11.8, 9.2),
            vv(0.0, 6.2, 13.4),
            vv(0.0, 1.6, 18.0),
            vv(0.0, -3.4, 22.2),
            vv(0.0, -8.0, 24.8),
            vv(0.0, -11.0, 26.0),
        ],
        &[0.75, 1.25, 1.9, 2.7, 3.7, 5.0, 6.6, 7.0, 6.0, 4.1, 3.3],
        &[
            vec![v(0.0, 0.0, 1.0); 5],
            vec![v(0.0, 0.5, 0.9), v(0.0, 0.8, 0.7), v(0.0, 0.8, 0.7), v(0.0, 0.6, 0.8), v(0.0, 0.3, 0.95), v(0.0, 0.2, 1.0)],
        ]
        .concat(),
    );
    let (mut ops, mut hard) = (Vec::new(), Vec::new());
    for q in undead::tube_chunks(&sw.p, &sw.r, 12, true) {
        ops.push(add(q, 0.8));
    }
    ops.push(add(Ellipsoid(vv(0.0, -2.6, 19.4), v(7.0, 4.9, 5.2), rot(20.0, 0.0, 0.0)), 1.6)); // chest
    ops.push(add(Ellipsoid(vv(0.0, 1.0, 13.6), v(6.3, 6.2, 5.4), M3::ID), 1.6)); // belly
    for sg in [-1.0, 1.0] {
        // neck cords and shoulders
        ops.push(add(Cone(vv(sg * 4.6, -3.6, 22.4), vv(sg * 1.9, -9.6, 25.4), 2.4, 1.7), 1.2));
        ops.push(add(Ellipsoid(vv(sg * 6.6, -3.6, 20.4), v(3.2, 3.4, 3.8), M3::ID), 1.3));
    }
    let gg = 2.7; // the right foot stands on a crushed house
    for (j, r, bulk, yaw, g) in [
        (
            [vv(4.4, 5.6, 12.6), vv(7.4, 1.8, 8.8), vv(7.0, 6.0, 4.4), vv(7.2, 4.0, 1.7)],
            [4.2, 3.0, 2.0, 2.1],
            [(vv(5.6, 4.0, 11.0), v(3.4, 4.2, 5.2), v(0.45, -0.6, -0.65)), (vv(7.2, 4.6, 6.6), v(1.9, 2.3, 3.0), v(0.0, 0.6, -0.7))],
            14.0,
            0.0,
        ),
        (
            [vv(-4.4, 4.0, 12.8), vv(-7.6, -3.2, 10.6), vv(-7.2, -2.4, 6.0), vv(-7.4, -5.6, gg + 1.7)],
            [4.2, 3.0, 2.0, 2.1],
            [(vv(-5.6, 0.8, 11.8), v(3.4, 4.0, 5.4), v(-0.45, -0.9, -0.3)), (vv(-7.4, -2.2, 8.2), v(1.9, 2.4, 3.0), v(0.0, 0.3, -0.9))],
            -12.0,
            gg,
        ),
    ] {
        ops.extend(limb(&j, &r, &bulk));
        let (a, b) = foot(cfg, j[j.len() - 1], yaw, top + g);
        ops.extend(a);
        hard.extend(b);
        hard.extend(horn(j[1] + v(0.0, -1.8, 0.4), v(0.0, -0.9, 0.45).unit(), 2.6, 1.0, cfg.pick(0.36, 0.54), v(0.0, 0.0, 0.2)));
        // knee spike
    }
    // left arm: hand closed over the tower's battlements
    let tt = vv(TOWER[0], TOWER[1], TOWER_H);
    let pal = tt + v(-0.6, 1.6, 1.5);
    ops.extend(limb(
        &[vv(7.0, -3.6, 20.2), vv(12.4, -3.2, 16.6), vv(13.6, -9.0, 14.6), pal],
        &[2.9, 2.1, 1.55, 1.6],
        &[(vv(9.6, -3.4, 18.8), v(2.2, 2.5, 3.4), v(0.8, 0.0, -0.5)), (vv(13.0, -5.8, 16.0), v(1.9, 2.0, 2.9), v(0.2, -0.9, -0.3))],
    ));
    ops.push(add(Ellipsoid(pal, v(2.4, 2.1, 1.35), rot(12.0, 0.0, 0.0)), 0.7));
    for ang in [-150.0, -105.0, -58.0, -12.0] {
        let a = f64::to_radians(ang);
        let o = v(a.cos(), a.sin(), 0.0);
        let mut k = pal * 0.55 + tt * 0.45;
        k.0[2] = tt[2];
        let (x, y) = digit(
            cfg,
            &[pal + o * 0.9, k + o * 2.6 + v(0.0, 0.0, 1.5), tt + o * 3.9 + v(0.0, 0.0, -0.5), tt + o * 3.85 + v(0.0, 0.0, -1.9)],
            &[1.0, 0.98, 0.88, 0.8],
            2.3,
            -o * 0.8,
        );
        ops.extend(x);
        hard.extend(y);
    }
    // right arm: raised, claws spread
    let pal = vv(-13.2, -10.8, 20.4);
    ops.extend(limb(
        &[vv(-7.0, -3.6, 20.2), vv(-12.8, -3.8, 17.4), vv(-13.4, -8.6, 19.6), pal],
        &[2.9, 2.1, 1.55, 1.6],
        &[(vv(-9.8, -3.6, 19.0), v(2.2, 2.5, 3.4), v(-0.8, 0.0, -0.4)), (vv(-13.2, -6.2, 18.4), v(1.9, 2.0, 2.9), v(-0.2, -0.9, 0.35))],
    ));
    ops.push(add(Ellipsoid(pal, v(2.2, 1.7, 1.5), M3::ID), 0.7));
    for (ang, up) in [(-42.0, 0.9), (-10.0, 1.7), (24.0, 1.5)] {
        let a = f64::to_radians(ang);
        let d = v(a.sin(), -a.cos(), 0.0);
        let (x, y) = digit(
            cfg,
            &[pal + d * 0.9, pal + d * 2.8 + v(0.0, 0.0, up), pal + d * 4.3 + v(0.0, 0.0, up - 0.5)],
            &[1.0, 0.95, 0.8],
            2.7,
            v(0.0, 0.3, -1.0),
        );
        ops.extend(x);
        hard.extend(y);
    }
    let (x, y) = digit(
        cfg,
        &[pal + v(0.8, 0.0, -0.6), pal + v(2.3, -1.2, -1.3), pal + v(2.8, -2.7, -1.8)],
        &[0.95, 0.88, 0.76],
        2.2,
        v(0.0, 0.2, -1.0),
    );
    ops.extend(x);
    hard.extend(y);
    for (sg, e) in [(1.0, vv(12.4, -2.6, 16.6)), (-1.0, vv(-12.8, -3.2, 17.4))] {
        // elbow spikes
        hard.extend(horn(e, v(sg * 0.5, 0.9, -0.1).unit(), 3.9, 1.15, cfg.pick(0.36, 0.54), v(0.0, 0.0, 0.25)));
    }
    let rm = rot(0.0, 0.0, 14.0); // head turned a little to its right
    let l = Local::new(vv(0.0, -11.6, 26.4), frame(rm.inv(v(0.0, -1.0, -0.06).unit()), UP), 1.12);
    let [a, b] = head(cfg, &l);
    ops.extend(a);
    f.apply_ops(&ops);
    skin(cfg, &mut f, seed, &sw, &[(l.p(0.0, 0.0, 3.0), 7.0)]);
    hard.extend(b);
    hard.extend(carapace(cfg, top, seed));
    let tip = cfg.pick(0.36, 0.54);
    for s in linspace(1.6, sw.length() * 0.5, 13) {
        // tail spikes, in pairs
        let Station { p: p0, t, d, s: sd, r } = sw.at(s);
        for sg in [-1.0, 1.0] {
            let o = (d + sd * sg * 0.55).unit();
            hard.extend(horn(p0 + o * (r - 0.35), (o - (t * 0.45)).unit(), 1.3 + 0.42 * r, 0.42 + 0.14 * r, tip, v(0.0, 0.0, 0.0)));
        }
    }
    let Station { p: p0, t, s: sd, .. } = sw.at(0.0);
    for o in [-t, (-t + sd * 0.9).unit(), (-t - sd * 0.9).unit()] {
        // end of the tail
        hard.extend(horn(p0, o.unit(), 3.0, 0.75, tip, v(0.0, 0.0, 0.1)));
    }
    f.apply_ops(&hard);
    let mut town =
        town_wall(top, 21.4, 5.2, [(-172.0, -112.0, false, true), (-76.0, -48.0, true, false), (-38.0, -14.0, false, true)], seed);
    town.extend(tower(&TOWER, TOWER_R, TOWER_H, top));
    town.extend(rubble(&[-7.6, -6.6], 5.0, gg + 0.2, top, 34, &mut rng)); // crushed under the right foot
    town.extend(rubble(&[-1.6, -19.4], 4.0, 1.3, top, 20, &mut rng)); // the breach
    town.extend(rubble(&[9.6, 18.6], 2.8, 1.1, top, 12, &mut rng));
    town.extend(house(cfg, &[2.4, -13.6], 12.0, 3.9, 4.8, 3.0, top, &[0.0, 9.0], true));
    town.extend(house(cfg, &[-14.6, -11.8], -38.0, 3.9, 5.0, 3.0, top, &[0.0, 0.0], true));
    town.extend(house(cfg, &[17.4, -3.8], 80.0, 3.9, 4.9, 3.2, top, &[0.0, 0.0], true));
    town.extend(house(cfg, &[18.6, 3.6], 96.0, 3.9, 4.8, 2.8, top, &[0.0, 0.0], true));
    town.extend(house(cfg, &[15.4, 10.6], 128.0, 3.9, 5.2, 3.2, top, &[-7.0, 0.0], true));
    town.extend(house(cfg, &[-12.4, 6.0], 20.0, 3.7, 4.4, 2.6, top, &[0.0, 0.0], true));
    town.extend(house(cfg, &[2.8, 20.4], 88.0, 3.6, 4.6, 2.6, top, &[0.0, 0.0], false));
    for _ in 0..30 {
        // fallen stones in the streets
        let (t, q) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(6.0, 22.0));
        let g = rng.uniform(0.4, 0.75);
        town.push(add(
            Cuboid(
                v(q * t.cos(), q * t.sin(), top + 0.3),
                v(g, 0.8 * g, 0.7 * g),
                0.1,
                rot(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), rng.uniform(0.0, 180.0)),
            ),
            0.08,
        ));
    }
    let mut g = Field::new(v(-r_top, -r_top, top - 0.8), v(r_top, r_top, top + 14.0), h);
    g.apply_ops(&town);
    // the town reaches only part of the way up
    let nz = g.n[2];
    for (a, b) in f.d.chunks_exact_mut(f.n[2]).zip(g.d.chunks_exact(nz)) {
        a.iter_mut().zip(b).for_each(|(a, b)| *a = a.min(*b));
    }
    f.map(|p, d| d.max(top - 0.6 - p[2]));
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.1)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let head_top = l.p(0.0, 3.2, 0.3)[2] - top;
    let base = textured_base(dd, Style::Cobblestone, seed, cfg)?;
    let solid = one_piece(base.union(&f.to_solid()?))?;
    Ok(Built { pieces: vec![("", solid)], info: vec![("head_top", head_top)] })
}

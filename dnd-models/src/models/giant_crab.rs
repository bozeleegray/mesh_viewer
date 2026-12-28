//! Giant Crab, Medium, 25 mm base: a shore crab straddling a tide pool, its crusher claw raised and open and the
//! cutter claw reaching low across the front.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::common::{arange, grain};
use crate::kits::monster::num::Cells;
use crate::kits::monster::undead::rf;
use crate::kits::parts::HardUnion;
use crate::kits::prims::MuscleSeg;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use Detail::{Granule, Part};
use std::f64::consts::PI;
use std::sync::Arc;

/// Relief laid on the finished surface: a part, or a granule of radius r where the ray from a point first meets the skin.
enum Detail {
    Part(Op),
    Granule { from: V3, dir: V3, r: f64, k: f64 },
}

/// Podomere: a limb with the least thickness the imp's limbs have.
fn limb(cfg: &Cfg, a: V3, b: V3, front: V3, profile: &[[f64; 4]]) -> MuscleSeg {
    MuscleSeg::new(a, b, front, profile, cfg.pick(0.28, 0.5))
}

/// Outline of the shell: angle from the front in degrees, radius. It carries the frontal lobes and the side teeth.
const OUTLINE: [(f64, f64); 21] = [
    (0.0, 4.0),
    (7.0, 4.4),
    (13.0, 4.0),
    (19.0, 4.6),
    (24.0, 4.05),
    (30.0, 4.2),
    (36.0, 5.0),
    (39.0, 4.35),
    (47.0, 5.5),
    (50.0, 4.7),
    (58.0, 6.0),
    (61.0, 5.1),
    (69.0, 6.5),
    (72.0, 5.5),
    (81.0, 7.2),
    (86.0, 5.95),
    (100.0, 5.7),
    (120.0, 5.1),
    (140.0, 4.55),
    (160.0, 4.2),
    (180.0, 4.1),
];
/// Raised regions of the shell: x, y, half width, half length, height.
const REGIONS: [[f64; 5]; 7] = [
    [0.0, -1.5, 2.3, 2.0, 0.55],
    [0.0, 1.55, 1.45, 1.45, 0.55],
    [0.0, 3.3, 1.9, 0.8, 0.35],
    [2.5, -2.9, 1.3, 1.0, 0.36],
    [3.9, -1.25, 1.7, 1.2, 0.42],
    [3.3, 1.0, 2.35, 1.75, 0.55],
    [2.7, 2.9, 1.6, 1.0, 0.4],
];

/// Carapace: a lens whose top is raised into the regions of a real crab shell, which meet in grooves. Local x is lateral,
/// y runs back.
fn shell(cfg: &Cfg, c: V3, m: M3, seed: u64, s: f64) -> impl Prim {
    let nz = Noise3::new(0.95, seed);
    let (angles, radii) = (OUTLINE.map(|(a, _)| a.to_radians()), OUTLINE.map(|(_, r)| r));
    let rim = move |x: f64, y: f64| interp(x.abs().atan2(-y), &angles, &radii);
    let mut rng = Rng::new(seed);
    // granules: densest towards the front margin, one size falling to the back
    let mut grains: Vec<[f64; 3]> = Vec::new();
    for _ in 0..6000 {
        if grains.len() == cfg.choose(230, 60) {
            break;
        }
        let (x, y) = (rng.uniform(-6.0, 6.0), rng.uniform(-4.4, 3.4));
        let q = cfg.pick(0.17, 0.42) * (1.15 - 0.07 * (y + 4.0));
        if x.hypot(y) / rim(x, y) > 0.8 || rng.uniform(0.0, 1.0) > 0.2 + 0.8 * ((3.4 - y) / 7.8).powf(1.5) {
            continue;
        }
        if grains.iter().all(|g| (x - g[0]).powi(2) + (y - g[1]).powi(2) > (1.25 * (q + g[2])).powi(2)) {
            grains.push([x, y, q]);
        }
    }
    let near = Cells::new(&grains.iter().map(|g| v(g[0], g[1], 0.0)).collect::<Vec<_>>(), 0.5);
    let height = cfg.pick(0.8, 0.45);
    let relief = move |x: f64, y: f64| {
        let h = REGIONS.iter().fold(0.0_f64, |h, &[rx, ry, a, b, top]| {
            let q = ((x.abs() - rx) / a).powi(2) + ((y - ry) / b).powi(2);
            h.max(top * (1.0 - q * q).max(0.0).powf(0.6))
        });
        let (i, d) = near.nearest::<1>(v(x, y, 0.0))[0];
        let q = grains[i][2];
        h + height * q * (1.0 - (d / q).powi(2)).max(0.0).sqrt()
    };
    let e = V3::splat(7.8 * s);
    let lens = move |p: V3| {
        let at = m.inv((p - c) / s);
        let [x, y, z] = at.0;
        let (r, r_rim) = (x.hypot(y), rim(x, y));
        let q = (r / r_rim).powi(2);
        let hz: f64 = if z > 0.0 { 2.15 } else { 1.5 };
        let k0 = (q.powf(1.9) + (z / hz).powi(2)).sqrt() + 1e-9;
        let k1 = ((r / r_rim.powi(2)).powi(2) + (z / hz.powi(2)).powi(2)).sqrt() + 1e-9;
        let mut d = k0 * (k0 - 1.0) / k1;
        if d.abs() < 1.2 && z > 0.0 {
            d -= relief(x, y) * ((1.0 - q.sqrt()) / 0.12).clamp(0.0, 1.0) + 0.05 * nz.at(at);
        }
        0.62 * d * s
    };
    Func(lens, c - e, c + e)
}

/// Volcano-shaped barnacle with an opening at the top.
fn barnacle(cfg: &Cfg, ops: &mut Vec<Op>, p: V3, nrm: V3, r: f64) {
    let nrm = nrm.unit();
    let h = r * 0.55;
    ops.push(add(Cone(p - nrm * 0.2, p + nrm * h, r * 1.15, r * 0.72), 0.15));
    if !cfg.fdm {
        ops.push(sub(Ellipsoid(p + nrm * (h + r * 0.75), v(r * 0.42, r * 0.42, r * 0.42), M3::ID), 0.08));
    }
}

/// Seamless tube through pts, its radius interpolated along rs.
fn rtube(pts: &[V3], rs: &[f64], n: f64) -> impl Prim {
    let qq = spline(&pts.iter().copied().map(|p| p).collect::<Vec<_>>(), n as usize);
    Tube::new(
        &qq,
        &linspace(0.0, 1.0, qq.len())
            .map(|t| interp(t, &linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>(), &rs))
            .collect::<Vec<_>>(),
        true,
    )
}

/// Claw finger: one curved section, deep at the root, drawn to a hooked point, curling toward up.
/// Returns it and [point on the cutting edge, along, inward].
fn hook(cfg: &Cfg, root: V3, d: V3, up: V3, length: f64, r0: f64, curl: f64, _keel: f64) -> (HardUnion, Vec<[V3; 3]>) {
    let tip = cfg.pick(0.29, 0.55);
    let ts = linspace(0.0, 1.0, 10).collect::<Vec<_>>();
    let rs = ts.iter().copied().map(|tt| tip + (r0 - tip) * (1.0 - tt.powf(1.5)).powf(0.8)).collect::<Vec<_>>();
    let off = ts.iter().copied().map(|tt| curl * length * tt.powf(2.3) - 0.1 * length * (PI * tt).sin()).collect::<Vec<_>>();
    let mut prof = ts
        .iter()
        .copied()
        .zip(rs.iter().copied())
        .zip(off.iter().copied())
        .map(|((t, r), o)| [t, (r * 0.74).max(tip), r, o])
        .collect::<Vec<_>>();
    let pp = ts.iter().copied().zip(off.iter().copied()).map(|(t, o)| root + d * length * t + up * o).collect::<Vec<_>>();
    let mut edge = Vec::new();
    for i in 1..8 {
        let al = (pp[i + 1] - pp[i - 1]).unit();
        let inw = (up - al * up.dot(al)).unit();
        edge.push([pp[i] + inw * rs[i] * 0.86, al, inw]);
    }
    *prof.last_mut().unwrap() = [1.0, tip * 0.6, tip * 0.6, off[off.len() - 1]];
    let point = rtube(&pp[5..], &[rs[5] * 0.7, rs[7] * 0.85, tip * 1.05, tip * 0.8], 3.0); // keeps the bent tip full
    (HardUnion(vec![Box::new(MuscleSeg::new(root, root + d * length, up, &prof, tip * 0.6)), Box::new(point)]), edge)
}

/// Cheliped hand: a swollen palm (rounded outside, flat inside) with a keeled upper margin and rows of
/// granules; an immovable finger below and a hinged finger above with peg teeth that shrink to the tip.
fn claw(
    cfg: &Cfg,
    ops: &mut Vec<Op>,
    det: &mut Vec<Detail>,
    wrist: V3,
    d: V3,
    up: V3,
    size: f64,
    finger_len: f64,
    open_deg: f64,
    seed: u64,
) -> V3 {
    let d = d.unit();
    let up = (up - d * up.dot(d)).unit();
    let s = d.cross(up);
    let ll = 2.5 * size;
    let prof = vec![
        [0.0, 0.62 * size, 0.7 * size, 0.0],
        [0.3, 0.92 * size, 1.15 * size, 0.02],
        [0.68, 1.0 * size, 1.36 * size, 0.0],
        [1.0, 0.7 * size, 1.12 * size, -0.05 * size],
    ];
    ops.push(add(limb(cfg, wrist, wrist + d * ll, up, &prof), 0.12));
    // collar at the wrist
    ops.push(add(
        limb(
            cfg,
            wrist - d * 0.45 * size,
            wrist + d * 0.3 * size,
            up,
            &[[0.0, 0.5 * size, 0.55 * size, 0.0], [0.5, 0.62 * size, 0.7 * size, 0.0], [1.0, 0.5 * size, 0.55 * size, 0.0]],
        ),
        0.1,
    ));
    let end = wrist + d * ll;
    let a = open_deg.to_radians();
    let fd = (d * 0.12_f64.cos() - up * 0.12_f64.sin()).unit();
    let fn_ = (up - fd * up.dot(fd)).unit();
    let dd = d * a.cos() + up * a.sin();
    let dn = d * a.sin() - up * a.cos();
    let (fix, e1) =
        hook(cfg, end - up * 0.52 * size - d * 0.75 * size, fd, fn_, finger_len + 0.75 * size, 0.72 * size, 0.16, 0.16);
    let (mov, e2) = hook(cfg, end + up * 0.62 * size - d * 0.45 * size, dd, dn, finger_len + 0.45 * size, 0.62 * size, 0.2, 0.16);
    ops.push(add(fix, 0.25));
    ops.push(add(mov, 0.06));
    for sg in [-1.0, 1.0] {
        // hinge pins either side of the moving finger
        ops.push(add(
            Ellipsoid(end + up * 0.62 * size - d * 0.4 * size + s * sg * 0.42 * size, v(0.3, 0.3, 0.3) * size, M3::ID),
            0.06,
        ));
    }
    let rt = cfg.pick(0.2, 0.42);
    for e in [e1, e2] {
        for (i, [p, al, inw]) in e.iter().copied().enumerate() {
            if cfg.fdm && i % 2 == 1 {
                continue;
            }
            let q = rt.max(0.34 * size * (1.0 - 0.11 * i as f64)) * (if i != 2 { 1.0 } else { 1.25 });
            det.push(Part(add(Ellipsoid(p, v(q * 0.85, q * 1.05, q * 0.95), M3([inw.cross(al), inw, al])), 0.05)));
        }
    }
    // granules in rows along the outer face and the upper keel
    let mut rng = Rng::new(seed);
    let q = cfg.pick(0.2, 0.45);
    for [e, sg] in [[0.95, 1.0], [0.95, -1.0], [0.4, 1.0], [0.4, -1.0], [-0.1, 1.0], [-0.1, -1.0]] {
        for t in arange(0.12, 0.95, cfg.pick(0.13, 0.3)).collect::<Vec<_>>() {
            let vv = (up * e + s * sg * (if e > 0.9 { 0.22 } else { 0.95 })).unit();
            det.push(Granule {
                from: wrist + d * ll * (t + rng.uniform(-0.03, 0.03)),
                dir: vv,
                r: q * (if e > 0.9 { 1.35 } else { 1.0 }),
                k: 0.05,
            });
        }
    }
    end
}

/// Walking leg: long flat merus with a spined upper edge, short carpus, grooved propodus, curved dactyl.
fn leg(cfg: &Cfg, ops: &mut Vec<Op>, det: &mut Vec<Detail>, root: V3, knee: V3, tip: V3, r0: f64, _seed: u64) -> V3 {
    let [root, knee, tip] = [root, knee, tip].map(|p| p);
    let out = (tip - root).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let zz = v(0.0, 0.0, 1.0);
    let carp = knee + out * 1.15 * r0 * 1.2 + zz * (-0.55 * r0);
    let ank = carp + (tip - carp) * 0.55 + out * 0.5 * r0 + zz * 0.35;
    let fl = cfg.pick(0.62, 0.9);
    let mid = ank + (tip - ank) * 0.5 + out * 0.22;
    let up = |a: V3, b: V3| {
        let e = (b - a).unit();
        let vv = zz * 0.8 + out * 0.6;
        (vv - e * vv.dot(e)).unit()
    };
    let seg = |ops: &mut Vec<Op>, a: V3, b: V3, ra: f64, rm: f64, rb: f64, tm: f64, k: f64| {
        ops.push(add(
            MuscleSeg::new(
                a,
                b,
                up(a, b),
                &[
                    [0.0, ra * fl, ra, 0.0],
                    [0.1, ra * 1.12 * fl, ra * 1.12, 0.0],
                    [tm, rm * fl, rm, 0.0],
                    [0.88, rb * fl, rb, 0.0],
                    [1.0, rb * 1.1 * fl, rb * 1.1, 0.0],
                ],
                cfg.pick(0.3, 0.5),
            ),
            k,
        ));
    };
    seg(ops, root, knee, 0.72 * r0, 1.05 * r0, 0.72 * r0, 0.42, 0.15);
    seg(ops, knee, carp, 0.62 * r0, 0.78 * r0, 0.7 * r0, 0.6, 0.05);
    seg(ops, carp, ank, 0.58 * r0, 0.72 * r0, 0.5 * r0, 0.4, 0.05);
    let rt = cfg.pick(0.3, 0.5);
    ops.push(add(rtube(&[ank, mid, tip], &[(0.5 * r0).max(rt), (0.42 * r0).max(rt), rt], 6.0), 0.05));
    let u = up(root, knee);
    for t in [0.3, 0.48, 0.66, 0.84] {
        // spines along the upper edge of the merus
        if cfg.fdm && [0.3, 0.66].contains(&t) {
            continue;
        }
        let p = root + (knee - root) * t + u * r0 * 0.82;
        det.push(Part(add(rtube(&[p, p + u * 0.62 + out * 0.42], &[rf(cfg, 0.42), cfg.pick(0.24, 0.5)], 2.0), 0.12)));
    }
    let n = (ank - carp).unit().cross(up(carp, ank));
    for sg in [-1.0, 1.0] {
        // lengthwise groove on both faces of the propodus and the merus
        for (a, b, r) in [(carp, ank, 0.62 * r0), (root, knee, 0.95 * r0)] {
            let o = n * sg * r * fl * 1.12;
            det.push(Part(sub(Cone(a + (b - a) * 0.25 + o, a + (b - a) * 0.8 + o, 0.14, 0.14), 0.08)));
        }
    }
    carp
}

/// Wet sand with wind-rippled ridges, a tide pool cut into it, and a beach that thins out at the rim.
fn shore(hh: f64, r_top: f64, seed: u64) -> impl Prim {
    let (nz, fine) = (Noise3::new(3.4, seed + 5), Arc::new(Noise3::new(0.55, seed + 6)));
    let fn_ = move |p: V3| {
        let n = nz.at(v(p[0], p[1], p[2] * 0.0));
        let h = 0.55 + 0.25 * n;
        let ph = 2.5 * (0.3 * p[0] + 0.95 * p[1] + 1.9 * n);
        let rip = 0.5 + 0.5 * (ph + 0.45 * ph.sin()).sin();
        let pool = (((p[0] - 5.4) / 3.4).powi(2) + ((p[1] + 6.2) / 2.5).powi(2)).sqrt() + 0.18 * n;
        let w = ((pool - 1.0) / 0.25).clamp(0.0, 1.0);
        let rim = 0.22 * (-((pool - 1.18) / 0.16).powi(2)).exp();
        let ring = 0.05 * (9.0 * pool).sin() * (1.0 - w); // rings on the water
        let h = (h + 0.2 * rip * (0.75 + 1.2 * n).clamp(0.0, 1.0) + rim + 0.03 * fine.at(v(p[0], p[1], p[2] * 0.0))) * w
            + (0.34 + ring) * (1.0 - w);
        let h = h * ((r_top - 0.25 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 1.1).clamp(0.0, 1.0).powf(0.6);
        (p[2] - hh - h) * 0.75
    };
    Func(fn_, v(-r_top, -r_top, hh - 0.5), v(r_top, r_top, hh + 1.6))
}

/// Five tapering arms with a beaded midline, draped over whatever lies under them.
fn starfish(cfg: &Cfg, ops: &mut Vec<Op>, det: &mut Vec<Detail>, c: V3, rr: M3, seed: u64) {
    let mut rng = Rng::new(seed);
    for i in 0..5 {
        let a = (72.0 * i as f64 + rng.uniform(-9.0, 9.0)).to_radians();
        let b = a + rng.uniform(-0.35, 0.35);
        let p1 = c + rr * v(a.cos() * 1.0, a.sin() * 1.0, 0.0);
        let p2 = p1 + rr * v(b.cos() * 1.05, b.sin() * 1.05, -0.2);
        ops.push(add(rtube(&[c, p1, p2], &[0.62, 0.5, cfg.pick(0.34, 0.55)], 6.0), 0.18));
        for t in arange(0.15, 1.0, cfg.pick(0.2, 0.45)).collect::<Vec<_>>() {
            let q = c + (p1 - c) * (2.0 * t).min(1.0) + (p2 - p1) * (2.0 * t - 1.0).max(0.0);
            det.push(Granule { from: q, dir: rr.0[2], r: cfg.pick(0.16, 0.42), k: 0.04 });
        }
    }
}

/// Wavy strap of kelp lying on the sand, with a midrib.
fn kelp(cfg: &Cfg, ops: &mut Vec<Op>, pts: &[V3], w: f64, seed: f64) {
    let qq = spline(&pts.iter().copied().map(|p| p).collect::<Vec<_>>(), 7);
    let zz = v(0.0, 0.0, 1.0);
    let mut slabs: Vec<Box<dyn Prim>> = Vec::new();
    for i in 0..qq.len() - 1 {
        let e = (qq[i + 1] - qq[i]).unit();
        let sd = e.cross(zz).unit();
        let t = i as f64 / (qq.len() as f64 - 1.0);
        let ww = w * (PI * (0.12 + 0.95 * t).min(1.0)).sin().powf(0.6) + 0.22;
        let roll = 0.35 * (i as f64 * 1.15 + seed).sin();
        let sd2 = sd * roll.cos() + zz * roll.sin();
        slabs.push(Box::new(Ellipsoid(
            (qq[i] + qq[i + 1]) / 2.0,
            v(ww, cfg.pick(0.44, 0.62), (qq[i + 1] - qq[i]).len() * 0.95 + 0.2),
            M3([sd2, e.cross(sd2), e]),
        )));
    }
    ops.push(add(HardUnion(slabs), 0.08));
    ops.push(add(rtube(&qq.iter().map(|&q| q + zz * 0.25).collect::<Vec<_>>(), &[0.24, 0.3, 0.24], 1.0), 0.1));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 23;
    let diam = 25.0;
    let (rrr, hh, r_top) = base_dims(diam);
    let mut f = Field::new(v(-rrr - 0.6, -rrr - 0.6, hh - 0.7), v(rrr + 0.6, rrr + 0.6, hh + 15.5), cfg.vox(0.094));
    let (mut det, mut ops) = (Vec::new(), Vec::new());
    let zz = v(0.0, 0.0, 1.0);
    let cc = v(0.0, 1.7, hh + 4.5); // carapace centre
    let mm = rot(9.0, 4.0, 0.0); // rears: the front is lifted, the right side a little higher
    let ww = |x: f64, y: f64, z: f64| cc + mm * v(x, y, z);
    // shell and underside
    let s = 0.98;
    ops.push(add(shell(cfg, cc, mm, seed + 1, s), 0.0));
    ops.push(add(Ellipsoid(ww(0.0, 0.1, -1.5), v(4.3, 3.4, 1.35), mm), 0.35)); // sternum
    ops.push(add(Ellipsoid(ww(0.0, 2.6, -1.7), v(1.6, 1.5, 1.05), mm), 0.3)); // folded abdomen
    for sx in [-1.0, 1.0] {
        // third maxillipeds: two broad plates closed like doors under the front
        ops.push(add(Ellipsoid(ww(sx * 0.68, -3.45, -0.95), v(0.62, 0.42, 1.05), mm * rot(-16.0, 0.0, 0.0)), 0.1));
        ops.push(add(Ellipsoid(ww(sx * 0.62, -3.75, -0.2), v(0.42, 0.36, 0.42), mm), 0.08));
        // pterygostome
        ops.push(add(Ellipsoid(ww(sx * 2.4, -2.9, -0.8), v(1.5, 0.75, 0.9), mm * rot(0.0, 0.0, sx * 28.0)), 0.35));
    }
    f.apply_ops(&ops);
    // eyes on stalks standing out of notched orbits, antennae
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let o = ww(sx * 1.75, -3.95, 0.35);
        ops.push(sub(Ellipsoid(o + v(0.0, -0.1, 0.3), v(0.72, 0.8, 0.6), mm), 0.12));
        let e = ww(sx * 2.0, -4.35, 1.65);
        ops.push(add(rtube(&[ww(sx * 1.6, -3.4, 0.1), ww(sx * 1.85, -4.1, 0.75), e], &[0.46, 0.38, 0.44], 6.0), 0.08));
        ops.push(add(Ellipsoid(e + zz * 0.15, v(0.68, 0.62, 0.78), mm * rot(0.0, sx * 14.0, 0.0)), 0.04));
        let rr = cfg.pick(0.35, 0.56);
        ops.push(add(
            rtube(
                &[ww(sx * 0.55, -3.9, 0.05), ww(sx * 0.75, -4.7, 0.5), ww(sx * 1.15, -5.2, 1.3), ww(sx * 1.0, -5.3, 2.0)],
                &[rr * 1.15, rr, rr, rr],
                6.0,
            ),
            0.06,
        ));
    }
    f.apply_ops(&ops);
    // walking legs: knees above the shell, tips planted round the rim
    let mut ops = Vec::new();
    // angle, knee r, knee z, tip r
    let knn = [[-24.0_f64, 7.7, 6.9, 10.8], [3.0, 8.1, 7.6, 11.0], [29.0, 7.7, 7.3, 11.0], [58.0, 6.9, 6.3, 10.8]];
    let rock = v(-5.0, 7.2, hh + 0.9);
    for sx in [-1.0, 1.0] {
        for (i, [ang, kr, kz, tr]) in knn.into_iter().enumerate() {
            let a = ang.to_radians();
            let dv = v(sx * a.cos(), a.sin(), 0.0);
            let root = ww(sx * (3.7 - 0.25 * (i as f64 - 1.0).abs()), -1.3 + 1.35 * i as f64, -1.35);
            let kn = v(dv[0] * kr, 1.2 + dv[1] * kr * 0.9, hh + kz - (if sx > 0.0 { 0.35 } else { 0.0 }));
            let mut tp = v(dv[0] * tr, 0.7 + dv[1] * tr * 0.93, hh + 0.45);
            let fit = (10.7 / tp[0].hypot(tp[1])).min(1.0);
            (tp[0], tp[1]) = (tp[0] * fit, tp[1] * fit);
            if sx < 0.0 && i == 3 {
                tp = rock + v(-0.3, 0.6, 1.5);
            }
            leg(cfg, &mut ops, &mut det, root, kn, tp, 1.0 - 0.05 * i as f64, (seed + i as u64) as u64);
        }
    }
    // claws: the crusher raised and open, the cutter low and forward
    let (sh, el, wr) = (ww(-3.5, -2.6, -0.8), v(-6.9, -4.1, hh + 5.6), v(-6.7, -5.4, hh + 7.4));
    ops.push(add(limb(cfg, sh, el, zz, &[[0.0, 0.8, 0.95, 0.0], [0.5, 0.95, 1.2, 0.0], [1.0, 0.75, 0.85, 0.0]]), 0.25));
    ops.push(add(
        limb(cfg, el, wr, v(-1.0, 0.0, 0.3), &[[0.0, 0.75, 0.8, 0.0], [0.55, 1.05, 1.15, 0.1], [1.0, 0.75, 0.8, 0.0]]),
        0.08,
    ));
    for q in [v(-0.95, 0.1, 0.15), v(-0.8, -0.55, 0.55)] {
        let p = (el + wr) / 2.0 + q * 0.9;
        det.push(Part(add(Cone(p, p + q.unit() * 0.75, 0.45, cfg.pick(0.3, 0.52)), 0.08)));
    }
    claw(cfg, &mut ops, &mut det, wr, v(0.52, -0.18, 0.84), v(0.6, -0.55, -0.3), 1.55, 3.7, 38.0, seed as u64);
    let (sh, el, wr) = (ww(3.5, -2.6, -0.9), v(6.8, -4.1, hh + 3.9), v(6.0, -6.2, hh + 3.6));
    ops.push(add(limb(cfg, sh, el, zz, &[[0.0, 0.75, 0.85, 0.0], [0.5, 0.85, 1.05, 0.0], [1.0, 0.7, 0.75, 0.0]]), 0.25));
    ops.push(add(
        limb(cfg, el, wr, v(1.0, 0.0, 0.5), &[[0.0, 0.68, 0.7, 0.0], [0.55, 0.95, 1.0, 0.1], [1.0, 0.68, 0.7, 0.0]]),
        0.08,
    ));
    let p = (el + wr) / 2.0 + v(0.75, -0.1, 0.35);
    det.push(Part(add(Cone(p, p + v(0.6, -0.2, 0.35), 0.42, cfg.pick(0.3, 0.52)), 0.08)));
    claw(cfg, &mut ops, &mut det, wr, v(-0.93, -0.32, -0.2), v(-0.15, -0.1, 1.0), 1.25, 3.2, 26.0, (seed + 1) as u64);
    f.apply_ops(&ops);
    // shore: sand and tide pool, barnacled rock, starfish, kelp
    let mut ops = Vec::new();
    ops.push(add(shore(hh, r_top, seed as u64), 0.12));
    let (rough, fine) = (Arc::new(Noise3::new(1.5, (seed + 1) as u64)), Arc::new(Noise3::new(0.5, (seed + 2) as u64)));
    let face = grain([(0.42, &rough), (0.07, &fine)]);
    ops.push(add(Displace(Cuboid(rock, v(2.1, 1.5, 1.6), 0.5, rot(10.0, -14.0, 32.0)), face.clone(), 0.55), 0.12));
    ops.push(add(
        Displace(Cuboid(rock + v(3.3, 1.2, -0.4), v(1.2, 0.9, 0.9), 0.35, rot(-8.0, 12.0, -20.0)), face.clone(), 0.55),
        0.12,
    ));
    starfish(cfg, &mut ops, &mut det, v(1.0, -8.9, hh + 1.1), rot(0.0, 0.0, 25.0), seed as u64);
    kelp(
        cfg,
        &mut ops,
        &[v(9.4, 3.4, hh + 0.8), v(7.6, 5.6, hh + 1.1), v(5.2, 6.6, hh + 0.95), v(3.0, 8.6, hh + 1.0), v(0.4, 9.6, hh + 0.8)],
        0.85,
        1.0,
    );
    kelp(cfg, &mut ops, &[v(9.2, 3.0, hh + 0.8), v(8.0, 4.1, hh + 1.3), v(6.4, 7.9, hh + 0.9)], 0.65, 2.0);
    for (x, y, q) in [(9.6, -2.2, 0.55), (-9.9, -2.4, 0.6), (-3.2, -9.6, 0.5), (-4.3, -8.9, 0.35), (8.9, -0.9, 0.4)] {
        ops.push(add(Ellipsoid(v(x, y, hh + 0.6), v(q * 1.25, q, q * 0.75), rot(0.0, 0.0, x * 23.0)), 0.06));
    }
    f.apply_ops(&ops);
    // fine relief laid on the finished surface
    let mut ops = Vec::new();
    for d in det {
        match d {
            Granule { from, dir, r, k } => {
                if let Some(hit) = f.surface_point(from, dir, 3.0) {
                    ops.push(add(Ellipsoid(hit - dir.unit() * r * 0.35, V3::splat(r), M3::ID), k));
                }
            }
            Part(op) => ops.push(op),
        }
    }
    let mut rng = Rng::new((seed + 9) as u64);
    for (x, y, q) in [(2.9_f64, 2.3_f64, 0.62_f64), (3.7, 1.5, 0.45), (2.1, 3.0, 0.42)] {
        // barnacles on the shell
        if let Some(hit) = f.surface_point(ww(x, y, 0.0), mm.0[2], 4.0) {
            barnacle(cfg, &mut ops, hit, mm.0[2], cfg.pick(q, q.max(0.65)));
        }
    }
    for _ in 0..12 {
        let vv = v(rng.uniform(-0.8, 1.0), rng.uniform(-1.0, 0.4), rng.uniform(0.2, 1.2)).unit();
        if let Some(hit) = f.surface_point(rock, vv, 4.0) {
            if hit[2] < hh + 4.0 {
                barnacle(cfg, &mut ops, hit, vv, if !cfg.fdm { rng.uniform(0.42, 0.68) } else { 0.7 });
            }
        }
    }

    f.apply_ops(&ops);
    f.map(|_, d| d - cfg.pick(0.035, 0.1)); // grow thin edges over the minimum feature
    f.floor(hh - 0.5);
    // the shore stops inside the rim; only the figure may overhang it
    f.map(|p, d| if p[2] < hh + 1.2 { d.max(p[0].hypot(p[1]) - (r_top - 0.2)) } else { d });
    let fig = f.to_solid()?;
    let base = textured_base(diam, Style::Rocky, seed as u64, cfg)?;
    let out = base.union(&fig);
    let top = out.bounding_box().map_or(0.0, |b| b.max()[2]);
    figure(out, &[("fig_top", top - hh)])
}

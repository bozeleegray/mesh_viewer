//! Boar (#69), Medium, 25 mm base: charging, head lowered behind its tusks, right fore hoof striking
//! forward, left fore folded under, right hind driving back. Packed-earth base with clods thrown up
//! behind the driving hind hoof.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, basis, interp, linspace, rot, v};
use crate::kits::boar::{ear_ops, eye_details, head_ops, hoof_ops};
use crate::kits::fur::{LockFur, first_hit, fur_pass};
use crate::kits::limbs::FlatCone;
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// The leg as one seamless tapering tube through the joints (a single primitive, so no bead at each
/// joint and no joint balls: the bony knobs are placed explicitly), the cannon and pastern waisted
/// between their joints; plus muscle bellies [(centre, radii, R)].
fn ungulate_leg_ops(cfg: &Cfg, jt: &[V3], r: &[f64], k: f64, muscles: &[(V3, V3, M3)]) -> Vec<Op> {
    let (mut qq, mut rs) = (vec![jt[0]], vec![r[0]]);
    for i in 0..jt.len() - 1 {
        let (a, b) = (jt[i], jt[i + 1]);
        if i >= 2 {
            // cannon, pastern: slim between the carpus / hock, fetlock and coronet
            qq.push((a + b) / 2.0);
            rs.push(cfg.r_haft(0.5 * (r[i] + r[i + 1]) * (if i == 2 { 0.86 } else { 0.93 })));
        }
        qq.push(b);
        rs.push(r[i + 1]);
    }
    let mut ops = vec![add(Tube::new(&qq, &rs, false), k)];
    for (c, rad, rr) in muscles.iter().copied() {
        ops.push(add(Ellipsoid(c, rad, rr), 0.5));
    }
    ops
}

/// Slight bony swelling at joint b between segments a-b and b-c, flattened across the leg, pushed
/// `back` toward the outside of the bend (point of the hock, back of the fetlock).
fn joint_knob(a: V3, b: V3, c: V3, rad: V3, k: f64, back: f64) -> Op {
    let ax = ((c - b).unit() - (a - b).unit()).unit(); // bisector-ish: along the leg through the joint
    let out = if ((a - b).unit() + (c - b).unit()).len() > 0.001 {
        -((a - b).unit() + (c - b).unit()).unit()
    } else {
        v(0.0, 1.0, 0.0)
    };
    let mm = basis(ax, out); // columns: across, toward the outside of the bend, along the leg
    add(Ellipsoid(b + out * back, rad, mm), k)
}

/// The dorsal crest from the nape to the loin (spine: [(y, z_inside, L)]): finds the skin along the
/// spine line, then raises the bristle crest (Crest) on it, longest over the withers.
fn crest_ops(cfg: &Cfg, f: &Field, spine: &[V3], x_in: impl Fn(f64) -> f64, seed: u64) -> impl Prim + 'static {
    let [yk, zk, lk] = [0, 1, 2].map(|i| spine.iter().map(|q| q[i]).collect::<Vec<_>>());
    let ys = linspace(yk[0], yk[yk.len() - 1], 24).collect::<Vec<_>>();
    let (mut zs, mut keep) = (Vec::new(), Vec::new());
    for y in ys.iter().copied() {
        let p = first_hit(f, v(x_in(y), y, interp(y, &yk, &zk)), UP, 8.0);
        if let Some(p) = p {
            zs.push(p[2]);
            keep.push(y);
        }
    }
    let ys = keep;
    let (first, last) = (ys[0], ys[ys.len() - 1]);
    let ends = |y: f64| ((y - first) / 1.3).clamp(0.0, 1.0).powf(0.7) * ((last - y) / 1.6).clamp(0.0, 1.0).powf(0.7);
    let ls: Vec<f64> = ys.iter().map(|&y| 0.7 * interp(y, &yk, &lk) * ends(y)).collect();
    let xc = ys.iter().copied().map(|y| x_in(y)).collect::<Vec<_>>();
    let (hw0, hw1) = (cfg.pick(1.15, 1.2), cfg.pick(0.58, 0.62));
    let (pitch, amp) = (cfg.pick(1.0, 1.15), cfg.pick(0.42, 0.45));
    let (lean, groove) = (38_f64.to_radians().tan(), cfg.pick(0.045, 0.0));
    let phase = seed as f64;
    let hash = move |i: f64| {
        let h = (i * 12.9898 + phase * 78.233).sin() * 43758.5453;
        h - h.floor()
    };
    let max = |a: &[f64]| a.iter().copied().fold(f64::MIN, f64::max);
    let min = |a: &[f64]| a.iter().copied().fold(f64::MAX, f64::min);
    let top = max(&zs.iter().zip(&ls).map(|(z, l)| z + l).collect::<Vec<_>>()) + 0.3;
    let lo = v(min(&xc) - hw0 - 1.0, first - 0.3, min(&zs) - 0.9);
    let hi = v(max(&xc) + hw0 + 1.0, last + top * lean + 0.3, top);
    let d = move |p: V3| {
        let zb0 = interp(p[1], &ys, &zs) - 0.6;
        let yp = p[1] - (p[2] - zb0).max(0.0) * lean; // sheared back along the spine with height
        let zb = interp(yp, &ys, &zs) - 0.6;
        let height = if yp < first || yp > last { 0.6 } else { interp(yp, &ys, &ls) + 0.6 };
        let q = yp / pitch + 0.35 * (yp * 1.7 + phase).sin(); // irregular spacing of the points
        let i = q.floor();
        let tri = 1.0 - (2.0 * (q - i) - 1.0).abs(); // 1 at a point, 0 between points
        let top = zb + height * (0.7 + 0.32 * hash(i)) - amp * (0.8 + 0.4 * hash(i + 0.5)) * (1.0 - tri).powi(2);
        let h = ((p[2] - zb) / height.max(0.1)).clamp(0.0, 1.0);
        // the crest narrows as it shortens toward its ends, so it runs out into the coat
        let hw = (hw0 + (hw1 - hw0) * h) * ((height - 0.6) / 0.9).clamp(0.35, 1.0);
        // each point leans a little to one side or the other, so the crest splays like a brush
        let lat = (hash(i + 0.25) - 0.5) * 1.4;
        let xl = (p[0] - interp(yp, &ys, &xc) - lat * (p[2] - zb) * h).abs();
        // each point is peaked across the crest: a roof, not a flat-topped slab
        let d = smax(smax(xl - hw, (p[2] - top + 1.1 * xl) / 1.9, 0.1), zb - p[2], 0.1);
        let d = smax(d, (first - yp).max(yp - last), 0.35); // nothing beyond the ends
        // raked grooves scored into the faces, between the bristle bundles
        let ph = yp / 0.24 + 0.6 * (p[2] * 3.1 + i).sin() + 0.5 * (yp * 2.3 + p[0] * 4.0).sin();
        d + groove * (0.5 + 0.5 * (2.0 * PI * ph).cos()) * (h * 3.0).clamp(0.0, 1.0)
    };
    Func(d, lo, hi)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 41;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.09);
    let g = hh + 0.15;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    let gb = g - 0.5; // body level
    // torso: a wedge, deep and massive in front, narrow across the top, falling to a slim rump

    ops.push(add(Ellipsoid(v(0.0, -1.3, gb + 9.4), v(3.25, 3.7, 4.75), M3::ID), 0.0)); // forequarters, deep chest
    ops.push(add(Ellipsoid(v(0.0, -1.1, gb + 12.8), v(1.9, 3.3, 2.0), M3::ID), 1.1)); // shoulder hump, narrow ridge
    ops.push(add(Ellipsoid(v(0.0, 2.5, gb + 9.5), v(2.95, 3.4, 3.85), M3::ID), 1.2)); // barrel
    ops.push(add(Ellipsoid(v(0.0, 5.9, gb + 9.6), v(2.45, 2.5, 3.05), M3::ID), 1.0)); // rump: slimmer, lower
    ops.push(add(Ellipsoid(v(0.0, -4.0, gb + 10.4), v(2.75, 2.4, 3.2), M3::ID), 1.0)); // thick, short neck
    ops.push(add(Ellipsoid(v(0.0, -3.6, gb + 7.2), v(2.0, 1.9, 2.0), M3::ID), 1.0)); // brisket under the neck
    ops.push(add(Ellipsoid(v(0.0, -1.6, gb + 13.9), v(0.85, 5.0, 0.85), rot(-6.0, 0.0, 0.0)), 0.9)); // bristle ridge along the spine
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 2.35, -1.7, gb + 8.2), v(1.35, 2.3, 3.2), rot(-15.0, 0.0, 0.0)), 0.8)); // shoulders
        ops.push(add(Ellipsoid(v(sx * 1.95, 5.8, gb + 8.2), v(1.3, 2.3, 2.8), rot(20.0, 0.0, 0.0)), 0.8)); // hams
    }
    // head, lowered for the charge and turned a little to its right
    let head_c = v(-0.2, -5.7, gb + 12.2);
    let head_r = rot(22.0, 0.0, -8.0);
    let (hb, hd, info) = head_ops(cfg, head_c, head_r, 1.0, 1.0);
    ops.extend(hb);
    det.extend(hd);
    // legs: shoulder/hip, elbow/stifle, carpus/hock, fetlock, coronet
    // left fore (folded: carpus forward, cannon back under), left hind, right fore, right hind
    let legs = [
        (
            vec![
                v(2.15, -1.7, gb + 8.4),
                v(2.3, -2.6, gb + 5.6),
                v(2.25, -4.3, gb + 3.9),
                v(2.2, -3.45, g + 2.75),
                v(2.17, -2.95, g + 2.25),
            ],
            vec![1.9, 1.25, 0.66, 0.54, 0.5],
        ),
        (
            vec![
                v(1.95, 6.1, gb + 9.0),
                v(2.1, 4.4, gb + 6.1),
                v(2.05, 6.6, gb + 3.4),
                v(2.0, 6.05, g + 1.2),
                v(2.0, 5.65, g + 0.55),
            ],
            vec![2.0, 1.4, 0.7, 0.56, 0.52],
        ),
        (
            vec![
                v(-2.15, -1.9, gb + 8.4),
                v(-2.25, -3.0, gb + 5.5),
                v(-2.15, -4.7, gb + 2.9),
                v(-2.05, -5.9, g + 1.15),
                v(-2.0, -6.45, g + 0.55),
            ],
            vec![1.9, 1.3, 0.68, 0.56, 0.52],
        ),
        (
            vec![
                v(-1.95, 6.1, gb + 9.0),
                v(-2.1, 4.9, gb + 6.0),
                v(-2.05, 7.9, gb + 3.6),
                v(-2.0, 9.35, g + 1.25),
                v(-2.0, 9.15, g + 0.55),
            ],
            vec![2.0, 1.4, 0.7, 0.56, 0.52],
        ),
    ];
    // forearm thigh gaskin
    let mus = [
        vec![(v(2.3, -2.2, gb + 6.7), v(1.1, 1.2, 1.6), rot(-15.0, 0.0, 0.0))],
        vec![
            (v(2.15, 4.9, gb + 7.5), v(1.05, 1.45, 1.7), rot(-25.0, 0.0, 0.0)),
            (v(2.1, 5.1, gb + 5.2), v(0.75, 0.95, 1.1), rot(35.0, 0.0, 0.0)),
        ],
        vec![(v(-2.25, -2.5, gb + 6.6), v(1.1, 1.2, 1.6), rot(-25.0, 0.0, 0.0))],
        vec![
            (v(-2.15, 5.4, gb + 7.4), v(1.05, 1.45, 1.7), rot(-30.0, 0.0, 0.0)),
            (v(-2.1, 5.7, gb + 5.2), v(0.75, 0.95, 1.1), rot(30.0, 0.0, 0.0)),
        ],
    ];
    for leg in [2, 0, 3, 1] {
        let (jt, r) = &legs[leg];
        ops.extend(ungulate_leg_ops(cfg, jt, r, 0.3, &mus[leg]));
        // carpus / hock: a flat bony joint just wider than the cannon; fetlock: a small knob
        ops.push(joint_knob(jt[1], jt[2], jt[3], v(0.66, 0.6, 0.62), 0.2, 0.08));
        ops.push(joint_knob(jt[2], jt[3], jt[4], v(0.52, 0.5, 0.5), 0.15, 0.04));
        if leg % 2 == 1 {
            // Achilles tendon from the gaskin to the point of the hock
            let (st, hk) = (jt[1], jt[2]);
            let back = v(0.0, 1.0, 0.0).perp(hk - st); // behind the shank
            ops.push(add(Cone(st.lerp(hk, 0.35) + back * 0.75, hk + back * 0.45, 0.55, 0.34), 0.35));
        }
    }
    let hooves = [
        [v(2.15, -2.65, g + 1.75), v(0.0, 0.55, -0.83), v(0.0, 0.83, 0.55)], // folded: toe down, sole back
        [v(2.0, 5.35, g - 0.12), v(0.0, -1.0, 0.0), UP],
        [v(-2.0, -6.75, g - 0.12), v(0.0, -1.0, 0.0), UP],
        [v(-2.0, 8.85, g - 0.12), v(0.0, -1.0, 0.0), UP],
    ];
    for leg in [2, 3, 1, 0] {
        let [c, fdir, u] = hooves[leg];
        let (b, d) = hoof_ops(cfg, c, fdir, u, if leg == 0 { 1.05 } else { 1.15 });
        ops.extend(b);
        det.extend(d);
    }
    // tail: thin and naked-looking, set high, hanging in a slight S as one seamless tapering tube,
    // ending in a tassel of long bristle strands fanned round its tip
    let qq = spline(&[v(0.0, 7.9, gb + 10.95), v(0.2, 8.75, gb + 10.75), v(0.45, 9.0, gb + 9.95), v(0.52, 8.98, gb + 9.0)], 5);
    let m = qq.len() - 1;
    det.push(add(
        Tube::new(
            &qq,
            &(0..m + 1).map(|i| 0.62 + (cfg.r_haft(0.45) - 0.62) * (i as f64 / m as f64).powf(0.6)).collect::<Vec<_>>(),
            false,
        ),
        0.2,
    ));
    let tq = v(0.52, 8.98, gb + 9.2);
    let tt = cfg.pick(0.62, 1.05);
    let tdir = v(0.05, 0.1, -1.0).unit();
    let tside = v(0.8, 0.6, 0.0).perp(tdir);
    let tn = tdir.cross(tside);
    let w_t = cfg.pick(0.5, 0.6);
    let tend = tq + tdir * 2.0;
    det.push(add(FlatCone::new(tq - tdir * 0.4, tq + tdir * 0.7, 0.42, w_t, tt, tside).rounded(0.3 * tt), 0.12)); // tassel
    det.push(add(FlatCone::new(tq + tdir * 0.7, tend, w_t, cfg.r_feature(0.1), tt, tside).rounded(0.3 * tt), 0.06));
    if !cfg.fdm {
        // shallow grooves on both faces part the tassel into strands
        for o in [-0.2, 0.2] {
            for sg in [-1.0, 1.0] {
                det.push(sub(
                    Cone(
                        tq + tdir * 0.3 + tside * o * 0.7 + tn * sg * (tt / 2.0 + 0.03),
                        tq + tdir * 1.7 + tside * o * 0.5 + tn * sg * (tt / 2.0 + 0.02),
                        0.09,
                        0.09,
                    ),
                    0.03,
                ));
            }
        }
    }
    // field with headroom for the mane
    let boxes = ops.iter().chain(&det).filter(|o| !o.cut).map(|o| o.prim.bbox());
    let (lo, hi) = boxes.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap();
    let (lo, hi) = (lo - V3::splat(1.0), hi + v(1.0, 1.0, 3.6));
    let mut f = Field::new(lo, hi, h);
    f.apply_ops(&ops); // windows sized to the largest later blend radius (#99)
    // coarse directional fur: short on the face, coarse on the body, close on the lower legs

    let loo = legs.iter().map(|(jt, _)| (jt[2], jt[4], 0.85)).collect::<Vec<_>>();
    let up = legs.iter().map(|(jt, _)| (jt[0], jt[2], 1.5)).collect::<Vec<_>>();
    // snout, brow, jowls, spine, neck and chest, upper legs, lower legs (short and close), rump
    let strands = |a: V3, b: V3, r: f64, flow: V3, width: f64, length: f64, amp: f64, s: u64| {
        LockFur::plain(&[(a, b, r)], flow, width, length, amp, s).strands(cfg, s, 0.8, 0.26)
    };
    let mut regions = vec![
        LockFur::plain(&[(info.muzzle.0, info.muzzle.1, 1.2)], head_r * v(0.0, 1.0, 0.25), 0.22, 0.4, 0.05, seed),
        LockFur::plain(
            &[(info.brow, info.skull, 1.9), (info.muzzle.0, info.brow, 1.4)],
            head_r * v(0.0, 1.0, 0.3),
            0.3,
            0.6,
            0.09,
            seed + 1,
        ),
        LockFur::plain(
            &[(head_c + v(0.0, 0.3, -0.6), head_c + v(0.0, 1.8, -1.2), 2.2)],
            head_r * v(0.0, 1.0, -0.5),
            0.38,
            1.0,
            0.14,
            seed + 2,
        ),
        strands(v(0.0, -4.0, gb + 13.2), v(0.0, 3.5, gb + 13.6), 1.6, v(0.0, 1.0, 0.35), 0.4, 1.4, 0.2, seed + 3),
        LockFur::plain(&[(v(0.0, -3.8, gb + 8.4), v(0.0, -2.8, gb + 6.0), 2.4)], v(0.0, 0.25, -1.0), 0.42, 1.4, 0.16, seed + 4),
        LockFur::plain(&up, v(0.0, 0.15, -1.0), 0.36, 0.9, 0.13, seed + 5),
        LockFur::plain(&loo, v(0.0, 0.05, -1.0), 0.26, 0.45, 0.05, seed + 6),
        strands(v(0.0, 5.5, gb + 10.0), v(0.0, 7.5, gb + 9.5), 2.6, v(0.0, 0.2, -1.0), 0.42, 1.4, 0.16, seed + 7),
    ];
    // flanks: coarse bristle in pieces along the back, each lying along the body's own line and drooping
    // over the sides (one world-fixed flow drew its tiers as long parallel bands round the barrel)
    let sp = [
        v(0.0, -4.4, gb + 10.4),
        v(0.0, -2.2, gb + 11.2),
        v(0.0, 0.4, gb + 10.6),
        v(0.0, 3.0, gb + 10.1),
        v(0.0, 5.4, gb + 9.8),
        v(0.0, 7.4, gb + 9.4),
    ];
    for (i, (a, b)) in sp.windows(2).map(|w| (w[0], w[1])).enumerate() {
        let flow = ((b - a).unit() + v(0.0, 0.0, -0.75)).unit();
        regions.push(strands(a, b, 3.3, flow, 0.4 + 0.04 * (i % 2) as f64, 1.25, 0.15, seed + 20 + i as u64));
    }
    let body_fur = LockFur::plain(&[], v(0.0, 0.8, -0.6), 0.42, 1.25, 0.14, seed + 8).strands(cfg, seed + 8, 0.8, 0.26);
    let mut quiet = vec![(info.muzzle.1, info.muzzle.1 + head_r * v(0.0, 0.6, 0.0), 1.0), (info.jaw.0, info.jaw.1, 0.6)];
    quiet.extend(legs.iter().map(|(jt, _)| (jt[3], jt[4], 0.6)));
    fur_pass(&mut f, &regions, &body_fur, &quiet, 0.8);
    f.apply_each(&det);
    f.apply_each(&ear_ops(cfg, head_c, head_r, 1.0));
    eye_details(&mut f, &info);
    // mane: from the nape back to the loin; longest over the withers
    // longest over the withers, thinning out over the loin
    let spine = vec![
        v(-4.4, gb + 10.5, 1.2),
        v(-3.2, gb + 11.0, 1.75),
        v(-1.2, gb + 12.0, 2.05),
        v(0.6, gb + 11.6, 1.7),
        v(2.2, gb + 11.2, 1.25),
        v(3.2, gb + 11.0, 1.0),
    ];
    let crest = crest_ops(cfg, &f, &spine, |y| if y < -3.5 { -0.15 } else { 0.0 }, seed);
    f.add(crest, 0.25);
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let top = f.surface_point(head_c, UP, 40.0).ok_or("no skin where top belongs")?;
    let head_top = top[2] - hh;
    // ground: clods of earth thrown up behind the driving hind hoof
    let mut rng = Rng::new(seed + 7);
    let mut gops = Vec::new();
    for _ in 0..9 {
        let (a, r) = (rng.uniform(-0.9, 0.9), rng.uniform(0.9, 2.6));
        let (cx, cy) = (-2.0 + r * a.sin(), 9.6 + r * a.cos() * 0.6);
        if cx.hypot(cy) > r_top - 1.0 {
            continue;
        }
        let rad = v(rng.uniform(0.45, 0.8), rng.uniform(0.45, 0.8), rng.uniform(0.3, 0.5));
        gops.push(add(Ellipsoid(v(cx, cy, hh + 0.05), rad, rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.15));
    }
    // fallen acorns (what it was rooting for): nut with a pointed tip in a scaly cup
    // (lying on their sides, half sunk in the earth)
    for (ax, ay, rz) in [(5.6, -6.4, 30.0), (6.5, -4.6, 115.0), (-6.6, 2.4, 200.0)] {
        let ra = rot(88.0, 0.0, rz);
        let c0 = v(ax, ay, hh + 0.35);
        gops.push(add(Ellipsoid(c0 + ra * v(0.0, 0.0, 0.3), v(0.55, 0.55, 0.85), ra), 0.1)); // nut
        gops.push(add(Ellipsoid(c0 + ra * v(0.0, 0.0, -0.3), v(0.66, 0.66, 0.45), ra), 0.12)); // cup
        gops.push(sub(Sphere(c0 + ra * v(0.0, 0.0, -1.25), 0.55), 0.1)); // cup hollow at the stalk scar
    }
    let clods = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&clods.to_solid()?).union(&m_body), &[("head_top", head_top)])
}

//! Winged Kobold, Small, 25 mm base (#1172): a kobold with a pair of bat-like wings, about to leap off a crag with a
//! rock to drop. It crouches on the lip, wings thrown up for the first beat, looking down at its target, a
//! stone balanced on its raised right claw and a crude dagger in the left.
use crate::bases::Style;
use crate::geom::{basis, linspace, rot, v, Pair, UP, V3};
use crate::kits::biped;
use crate::kits::kobold::{self, Footing, Stance};
use crate::kits::parts::polyline;
use crate::kits::prims::Stone;
use crate::kits::sculpt::disc;
use crate::kits::undead::relief;
use crate::kits::wing::{across, bend_out, bump, claw, frame, spline_tube, Segment, Skin};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cuboid, Displace, Ellipsoid, Local, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::sync::Arc;

const SEED: u64 = 1172;
/// Height of the crag's top.
const CRAG: f64 = 4.5;
/// Middle of the dagger's grip over the base top.
const DAGGER: V3 = v(3.0, -4.1, 10.1 + CRAG);

/// One wing from the shoulder blade at root, its skin running down to flank and hip. Returns (bones, skin, cuts).
fn wing(cfg: &Cfg, sx: f64, root: V3, flank: V3, hip: V3) -> [Vec<Op>; 3] {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let z = |x: f64, y: f64, z: f64| root + v(sx * x, y, z);
    let (el, wr) = (z(2.5, 1.9, 2.1), z(4.1, 1.5, 5.4));
    // tips of the four fingers, and how they bend
    let fingers = [
        (z(5.4, -0.2, 9.3), v(sx * 0.15, 0.35, 0.2)),
        (z(8.0, 1.3, 7.9), v(sx * 0.2, 0.45, 0.3)),
        (z(8.6, 2.9, 4.0), v(sx * 0.2, 0.45, 0.2)),
        (z(6.7, 4.0, -0.2), v(sx * 0.25, 0.35, 0.0)),
    ];
    let hint = v(0.0, 1.0, 0.1);
    // muscled upper arm, slim forearm, elbow and wrist
    let arm = [[0.0, 0.82, 0.78, 0.0], [0.3, 0.64, 0.68, 0.06], [0.75, 0.42, 0.46, 0.02], [1.0, 0.46, 0.44, -0.02]];
    let lead = v(0.0, -1.0, 0.3).unit();
    let r = |u: f64| fp(0.48, 0.62) * (1.0 - 0.22 * u) + 0.1 * bump(u, 0.0, 0.18);
    let out = bend_out(root, el, wr);
    let mut bones = vec![
        add(Segment::new(root, el, v(0.0, -0.3, 1.0), &arm, fp(0.4, 0.6)), 0.35),
        add(spline_tube(&[el, (el + wr) / 2.0 + lead * 0.25, wr], r, 6).0, 0.12),
        add(Ellipsoid(el + out * 0.2, v(0.42, 0.42, 0.46), frame(wr - root, out)), 0.12),
        add(Sphere(wr, 0.55), 0.1),
    ];
    // hooked thumb
    let th = wr + v(sx * 0.1, -0.6, 0.55);
    let rt = fp(0.36, 0.52);
    bones.push(add(Tube::new(&[wr, th], &[rt * 1.15, rt], false), 0.06));
    let along = (th - wr).unit();
    let mut claws = vec![claw(cfg, th, along, along.cross(v(0.0, -0.4, -1.0)).unit(), rt * 0.95, 1.0, 75.0)];
    // knuckled fingers that end in talons
    let mut digits = Vec::new();
    let (r0, r1) = (fp(0.47, 0.64), fp(0.36, 0.56));
    for (i, (tip, bend)) in fingers.into_iter().enumerate() {
        let ctrl = [wr, wr + (tip - wr) * 0.42 + bend * 0.95, wr + (tip - wr) * 0.74 + bend * 0.6, tip];
        let r0 = r0 - 0.025 * i as f64;
        let radius = |u: f64| (r0 + (r1 - r0) * u) * (1.0 + 0.17 * bump(u, 0.43, 0.045) + 0.14 * bump(u, 0.75, 0.04));
        let (tube, q) = spline_tube(&ctrl, radius, 5);
        bones.push(add(tube, 0.05));
        let last = q.len() - 1;
        let end = (q[last] - q[last - 2]).unit();
        let hook = across(v(0.0, 1.0, -0.4), end);
        claws.push(claw(cfg, q[last], end, end.cross(hook).unit(), r1 * 0.95, 0.65, 55.0));
        digits.push(polyline(&q));
    }
    bones.extend(claws);

    let t = fp(0.7, 1.08);
    let bent = polyline(&[root, el + (wr - el) * 0.2, wr]);
    let fore = Skin { a: polyline(&[root, wr]), b: bent, t, n: (6, 2), scallop: 0.0, sag: 0.2, hint, closed: true };
    let mut skin = fore.ops(0.04);
    let mut cuts = Vec::new();
    let mut rng = Rng::new(SEED.wrapping_add_signed(sx as i64));
    for (i, d) in digits.windows(2).enumerate() {
        let scallop = 0.2 + 0.05 * i as f64;
        let p = Skin { a: d[0].clone(), b: d[1].clone(), t, n: (11, 5), scallop, sag: 0.42, hint, closed: false };
        skin.extend(p.ops(0.04));
        skin.push(p.hem(cfg));
        if cfg.fdm {
            continue;
        }
        for (w, side) in [(0.35, 1.0), (0.68, -1.0)] {
            skin.push(p.ridge(|x| (0.1 + 0.62 * x, w + 0.05 * x), side, 0.12, 0.19));
        }
        if i == if sx > 0.0 { 1 } else { 2 } {
            // an old rent, healed round the edge
            let q = p.point(0.62, 0.5);
            let m = basis(p.normal(0.62, 0.5), d[0](0.6) - d[0](0.3)) * rot(0.0, 0.0, rng.uniform(-20.0, 20.0));
            skin.push(add(Ellipsoid(q, v(0.72, 1.15, t * 0.72), m), 0.08));
            cuts.push(sub(Ellipsoid(q, v(0.36, 0.78, 3.0), m), 0.06));
        }
    }
    let mut arm = vec![root, el, wr];
    arm.extend(linspace(0.1, 1.0, 6).map(|u| digits[3](u)));
    let flank = polyline(&[root, flank, hip]);
    let rear = Skin { a: polyline(&arm), b: flank, t, n: (14, 6), scallop: 0.2, sag: 0.5, hint, closed: false };
    skin.extend(rear.ops(0.04));
    skin.push(rear.hem(cfg));
    if !cfg.fdm {
        skin.extend([0.3, 0.6].map(|w| rear.ridge(|x| (0.25 + 0.5 * x, w), 1.0, 0.12, 0.19)));
    }
    [bones, skin, cuts]
}

/// The outcrop it stands on, with a flat top, and loose stones.
fn crag(h: f64) -> Vec<Op> {
    let n1 = Arc::new(Noise3::new(0.8, SEED + 21));
    let rough = || relief(&n1, 0.07, V3::splat(1.0));
    let mut ops = Vec::new();
    for (i, (c, radii, yaw)) in [
        (v(0.0, -0.4, 2.35), v(4.1, 3.6, 2.75), 10.0),
        (v(-2.2, 1.0, 1.4), v(3.6, 3.2, 2.3), 50.0),
        (v(2.6, 0.9, 1.2), v(3.3, 3.0, 2.0), -30.0),
        (v(0.4, -3.1, 1.0), v(3.2, 2.2, 1.9), 5.0),
        (v(-0.3, 3.4, 0.7), v(3.0, 2.3, 1.5), 20.0),
    ]
    .into_iter()
    .enumerate()
    {
        let m = rot(if i % 2 == 0 { 4.0 } else { -4.0 }, 5.0 * ((i % 3) as f64 - 1.0), yaw);
        ops.push(add(Displace(Stone::new(c + UP * h, radii, m, SEED + i as u64, 18, 0.35), rough(), 0.08), 0.12));
    }
    // ledge under the feet
    let ledge = Cuboid(v(0.0, -0.75, h + CRAG - 1.1), v(3.2, 2.75, 1.22), 0.45, rot(0.0, 0.0, 12.0));
    ops.push(add(Displace(ledge, rough(), 0.08), 0.15));
    for (i, (x, y, r)) in
        [(-7.2, 3.4, 1.0), (-6.0, 5.2, 0.7), (6.6, 4.4, 0.95), (-4.4, -7.4, 0.75), (7.6, -1.2, 0.6)].into_iter().enumerate()
    {
        let (c, m) = (v(x, y, h + 0.35 * r + 0.1), rot(10.0, 5.0, 50.0 * i as f64));
        ops.push(add(Stone::new(c, v(r, r * 0.85, r * 0.7), m, SEED + 40 + i as u64, 14, 0.2), 0.05));
    }
    ops
}

/// A knight's great helm lying at the foot of the crag, its flat crown stove in by the rock still sitting in it.
fn crushed_helm(cfg: &Cfg, h: f64) -> Vec<Op> {
    let l = Local { c: v(4.6, -7.1, h + 1.35), r: rot(14.0, -24.0, 28.0), s: 1.0 };
    let r = cfg.r_feature(0.3);
    let brow = v(0.0, -1.85, 0.3);
    let mut ops = vec![
        add(disc(l.p(v(0.0, 0.0, -1.7)), l.p(v(0.0, 0.0, 1.55)), 1.5, 1.72, 0.0), 0.0),
        // keel down the face, and the brow band, the other bar of the cross
        add(l.cone(v(0.0, -1.5, -1.6), v(0.0, -1.78, 1.3), r, r), 0.12),
        add(l.cone(v(-1.35, -1.12, 0.3), brow, r, r), 0.08),
        add(l.cone(v(1.35, -1.12, 0.3), brow, r, r), 0.08),
    ];
    // eye slits under the band, and breaths
    for sx in [-1.0, 1.0] {
        let d = v(sx * 0.55, -1.0, 0.0).unit();
        let turn = rot(0.0, 0.0, sx * 0.55_f64.atan().to_degrees());
        ops.push(sub(l.cuboid(d * 1.7 - UP * 0.18, v(0.52, 0.55, cfg.pick(0.15, 0.27)), 0.04, turn), 0.03));
        if !cfg.fdm {
            for (x, z) in [(0.45, -0.85), (0.85, -0.85), (0.65, -1.2)] {
                ops.push(sub(l.sphere(v(sx * x, -(1.58_f64.powi(2) - x * x).sqrt(), z), 0.13), 0.02));
            }
        }
    }
    // the dent leaves a rim too thin for FDM; there the rock just sits in the crown
    if !cfg.fdm {
        ops.push(sub(l.ball(v(0.35, -0.15, 1.75), v(1.3, 1.2, 0.8)), 0.15));
    }
    let rock = Stone::new(l.p(v(0.4, -0.1, 1.85)), v(1.12, 1.0, 0.95), l.r * rot(20.0, 10.0, 30.0), 77, 16, 0.2);
    ops.push(add(rock, 0.05));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rh = cfg.r_haft(0.4);
    let (dag_ax, dag_out) = (v(0.1, -1.0, -0.35).unit(), v(1.0, -0.1, 0.25).unit());
    let up = |x: f64, y: f64, z: f64| v(x, y, z + CRAG);
    let el_l = up(3.3, -1.5, 9.2);
    let stance = Stance {
        pelvis: up(0.0, 0.45, 6.9),
        lean: 27.0,
        head: up(0.1, -3.95, 14.75),
        head_rot: v(13.0, 0.0, 12.0),
        legs: Pair([
            [up(-1.1, 0.45, 6.65), up(-1.8, -1.5, 4.3), up(-1.8, 1.4, 2.1), up(-1.85, 0.1, 0.45)],
            [up(1.1, 0.45, 6.65), up(1.75, -2.0, 4.5), up(1.7, 0.4, 2.0), up(1.75, -0.95, 0.45)],
        ]),
        feet: Pair([v(-0.3, -1.0, 0.0), v(0.15, -1.0, 0.0)]),
        // the right wrist is under the rock
        arms: Pair([
            (up(-3.5, -1.1, 12.3), up(-3.55, -2.5, 14.5)),
            (el_l, DAGGER + dag_out.perp(dag_ax) * (rh + 0.5) + (el_l - DAGGER).unit() * 0.75),
        ]),
        tail: vec![up(0.1, 3.2, 5.7), up(0.6, 5.2, 4.4), up(1.5, 7.0, 3.9), up(2.9, 8.1, 4.6), up(3.7, 8.3, 6.0)],
        top: 27.0,
    };
    let footing = Footing { height: CRAG, base: Style::Rocky, vox: fp(0.082, 0.085) };
    kobold::build_on(cfg, &stance, &footing, SEED, |f, body| {
        let tor = |x: f64, y: f64, z: f64| body.trunk(v(x, y, z));
        // wings on the shoulder blades
        let mut cuts = Vec::new();
        for sx in [-1.0, 1.0] {
            let [bones, skin, rents] =
                wing(cfg, sx, tor(sx * 0.95, 0.85, 3.75), tor(sx * 0.95, 1.0, 1.9), tor(sx * 0.85, 1.15, 0.5));
            f.apply_ops(&skin);
            f.apply_ops(&bones);
            cuts.extend(rents);
        }
        f.apply_ops(&cuts);
        // belt, loincloth, necklace
        kobold::loincloth(cfg, f, tor(0.0, 0.0, 0.3)[2], SEED, body.pelvis[1] + 0.1, 0.65);
        let (n0, n1) = body.neck;
        kobold::tooth_necklace(cfg, f, n0 + (n1 - n0) * 0.12, n1 - n0, v(0.0, -1.0, -0.3), 5, SEED);
        // strap from the right shoulder to a sack of stones at the left hip
        let (a0, a1) = (tor(-1.35, -0.4, 3.9), tor(1.2, -0.6, 0.9));
        let rays: Vec<_> = linspace(0.0, 1.0, 8).map(|t| (a0.lerp(a1, t) + v(0.0, 1.2, 0.0), v(0.0, -1.0, 0.2))).collect();
        let points = biped::rays_points(f, &rays, 0.0, 4.0);
        biped::strap(cfg, f, &points, 0.6, 0.25, 0.08, false, 0, 0.28);
        let sc = tor(1.75, 0.35, 0.35);
        let ms = basis(v(0.15, 0.0, 1.0), v(0.0, 1.0, 0.0));
        f.add(Ellipsoid(sc + v(0.35, 0.0, -0.75), v(1.05, 1.2, 1.35), ms), 0.15);
        f.add(Ellipsoid(sc + v(0.3, 0.0, 0.35), v(0.72, 0.85, 0.5), ms), 0.25);
        f.add(Ring(sc + v(0.3, 0.0, 0.3), ms.0[2], 0.78, cfg.r_feature(0.3)), 0.06); // drawstring neck
                                                                                     // lumps of the stones inside, and stones showing at the mouth
        for (c, r) in [(v(1.15, 0.3, -0.7), 0.55), (v(0.95, -0.75, -1.1), 0.55), (v(0.85, 0.8, -1.3), 0.5)] {
            f.add(Sphere(sc + c, r), 0.25);
        }
        for (i, (c, r)) in [(v(0.1, 0.35, 0.85), 0.52), (v(0.6, -0.25, 0.8), 0.55)].into_iter().enumerate() {
            let m = rot(20.0 * i as f64, 10.0, 40.0 * i as f64);
            f.add(Stone::new(sc + c, v(r, r, r * 0.85), m, SEED + 60 + i as u64, 14, 0.15), 0.05);
        }
        // the rock, balanced on the right claw
        let wr = body.arms[-1.0][2];
        let (fwd, palm) = (v(-0.35, 0.75, 0.42).unit(), v(-0.15, -0.3, 1.0).unit());
        kobold::alert_claw(cfg, f, wr, fwd, palm, fp(1.15, 1.3), 0.42, 1.5);
        let rk = wr + fwd * 0.75 + palm.perp(fwd) * 1.75;
        let n2 = Arc::new(Noise3::new(0.6, SEED + 31));
        let rock = Stone::new(rk, v(1.95, 1.75, 1.6), rot(15.0, 10.0, 35.0), SEED + 5, 20, 0.25);
        f.add(Displace(rock, relief(&n2, 0.06, V3::splat(1.0)), 0.06), 0.06);
        // dagger in the left
        let cw = body.up(DAGGER);
        kobold::crude_dagger(cfg, f, cw, dag_ax, dag_ax.cross(UP), 3.1, SEED);
        kobold::wrap_grip(cfg, f, cw, dag_ax, dag_out, rh, 0.9, 1.0);
        // the crag and what lies at its foot
        f.apply_ops(&crag(body.top));
        f.apply_ops(&crushed_helm(cfg, body.top));
        f.within(12.4 / kobold::SCALE);
    })
}

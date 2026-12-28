//! Earth Elemental (new monster, #661), Large, 50 mm base. A hulking giant of living rock surging
//! up out of the ground: the body rises from the waist out of a heaving mound of broken earth and
//! boulders, hunched forward with massive shoulders. Every part is built of cragged boulders laid in
//! strata, joined by deep crevices. A small head sits low between the shoulders under a slab brow,
//! with gem eyes in deep sockets and a cracked slit mouth. The right arm is raised high, the fist a
//! great clenched boulder; the left arm hammers down, its fist driven into the ground, which cracks
//! and throws up shards round it. Clusters of hexagonal crystals grow from the shoulders and the back.
//! Base: rocky with rubble and the broken ground. Engraved HP 126 (SRD 5.1 Earth Elemental).
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::common::parts_over;
use crate::kits::elemental::{crag, crystal_cluster, groove_cutter, ground, octa, rock, tube_ops};
use crate::kits::pose::Sides;
use crate::rng::Rng;
use crate::sdf::{add, rod, Cuboid, Displace, Ellipsoid, Field, Op, Prim, Sphere};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::TAU;

/// A boulder of rock in level beds: crag noise and wavy layers.
fn boulder(c: V3, radii: V3, r: M3, seed: u64, amp: f64) -> impl Prim + 'static {
    let n = crag(seed, 2.4);
    let beds = |p: V3| 0.12 * (p[2] * 1.5 + 0.8 * (p[0] * 0.5 + p[1] * 0.4).sin()).sin();
    Displace(Ellipsoid(c, radii, r), move |p| n(p) + beds(p), amp)
}

/// A great angular slab of rock: a rounded box with broken, cragged faces.
fn slab(c: V3, half: V3, r: M3, seed: u64, amp: f64, round: f64) -> impl Prim + 'static {
    Displace(Cuboid(c, half, round, r), crag(seed, 2.2), amp)
}

/// A limb of a few large slabs (one per segment, each a little twisted on its axis and stopping short of the joint), with a
/// smaller, set-back joint stone at the shoulder, elbow and wrist, so that the joints read as clefts between the slabs.
fn limb_ops(pts: &[V3; 3], radii: [f64; 2], seed: u64) -> Vec<Op> {
    let mut ops = Vec::new();
    for i in 0..2 {
        let (a, b, r) = (pts[i], pts[i + 1], radii[i]);
        let (l, w, n) = ((b - a).len(), (b - a).unit(), i as u64);
        let (yaw, pitch) = (w[1].atan2(w[0]).to_degrees(), w[2].asin().to_degrees());
        // local x along the segment
        let m = rot(0.0, 0.0, yaw) * rot(0.0, -pitch, 0.0) * rot(18.0 + 25.0 * i as f64, 0.0, 0.0);
        let c = (a + b) / 2.0;
        ops.push(add(slab(c, v(l / 2.0 - r * 0.32, r * 0.98, r * 0.84), m, seed + n, 0.45, 0.9), 0.12));
        // a second, thinner plate split off one face, for a broken, layered look
        let half = v(l / 2.0 - r * 0.6, r * 0.7, r * 0.42);
        ops.push(add(slab(c + m * v(0.0, 0.0, r * 0.62), half, m, seed + 20 + n, 0.3, 0.5), 0.15));
    }
    for (i, r) in [radii[0] * 0.6, radii[1] * 0.66, radii[1] * 0.6].into_iter().enumerate() {
        ops.push(add(rock(pts[i], v(r, r, r * 0.95), M3::ID, seed + 50 + i as u64, 0.35, 1.2), 0.2));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 62;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let (_, h, _) = base_dims(DIAM);
    let hs = cfg.vox(0.147);
    let g = h + 0.1;
    let mut ops = Vec::new();

    // the mound of broken earth the body rises from
    ops.push(add(boulder(v(0.0, 1.0, g + 1.0), v(14.0, 12.0, 5.0), M3::ID, SEED, 0.9), 0.0));
    for (i, (x, y, z, rx, ry, rz)) in [
        (-10.5, 7.0, g + 2.0, 4.2, 3.6, 3.0),
        (9.0, 9.0, g + 2.4, 4.6, 3.8, 3.2),
        (-12.0, -4.0, g + 1.6, 3.4, 3.0, 2.6),
        (3.0, 12.5, g + 1.4, 3.6, 2.8, 2.4),
        (-4.0, -9.5, g + 1.4, 3.0, 2.6, 2.2),
        (6.0, -8.5, g + 1.2, 2.8, 2.4, 2.0),
    ]
    .into_iter()
    .enumerate()
    {
        ops.push(add(rock(v(x, y, z), v(rx, ry, rz), rot(0.0, 0.0, 25.0 * i as f64), SEED + 10 + i as u64, 0.7, 1.5), 0.4));
    }

    // waist, belly, chest: hunched forward
    ops.push(add(boulder(v(0.0, 0.8, g + 9.5), v(8.2, 6.6, 5.5), M3::ID, SEED + 1, 0.9), 1.2));
    ops.push(add(boulder(v(0.0, -0.4, g + 17.0), v(9.4, 7.0, 5.8), rot(-10.0, 0.0, 0.0), SEED + 2, 0.9), 1.0));
    ops.push(add(boulder(v(0.0, -1.8, g + 24.5), v(11.0, 7.6, 6.4), rot(-16.0, 0.0, 0.0), SEED + 3, 0.9), 1.0));
    // hump
    ops.push(add(boulder(v(0.0, 2.6, g + 28.0), v(8.0, 5.6, 4.6), rot(-25.0, 0.0, 0.0), SEED + 4, 0.9), 1.0));
    // shoulders: big boulders above the chest
    let sh = Sides(v(-10.6, -1.6, g + 28.6), v(10.6, -0.6, g + 27.2));
    for (sx, c) in sh.both() {
        ops.push(add(
            boulder(c, v(5.6, 5.4, 4.8), rot(0.0, sx * 18.0, 0.0), if sx < 0.0 { SEED + 4 } else { SEED + 6 }, 0.9),
            0.9,
        ));
    }

    // head, low and forward between the shoulders
    let hc = v(0.0, -7.2, g + 30.4);
    ops.push(add(boulder(hc, v(3.6, 3.4, 3.6), M3::ID, SEED + 7, 0.45), 0.9));
    // slab brow, jutting deep over the eyes
    ops.push(add(slab(hc + v(0.0, -2.9, 2.1), v(4.8, 2.3, 1.15), rot(22.0, 0.0, 0.0), SEED + 8, 0.3, 0.5), 0.25));
    // jutting slab jaw, thrust forward
    ops.push(add(slab(hc + v(0.0, -3.6, -2.8), v(3.8, 3.0, fp(1.55, 2.0)), rot(-12.0, 0.0, 0.0), SEED + 9, 0.3, 0.55), 0.25));
    for sx in [-1.0, 1.0] {
        // jaw hinges
        ops.push(add(
            rock(hc + v(sx * 2.6, -2.2, -1.6), v(1.1, 1.5, 1.4), M3::ID, if sx < 0.0 { SEED + 9 } else { SEED + 11 }, 0.25, 1.5),
            0.3,
        ));
    }

    // right arm raised high, fist clenched overhead
    let arm_r = [sh[-1.0] + v(-1.5, 0.0, 0.8), v(-16.5, -3.0, g + 34.0), v(-17.0, -6.0, g + 41.0)];
    ops.extend(limb_ops(&arm_r, [3.6, 3.2], SEED + 20));
    let fr = v(-16.0, -7.0, g + 44.6);
    ops.push(add(boulder(fr, v(4.4, 4.2, 4.0), rot(0.0, -10.0, 20.0), SEED + 23, 0.9), 0.9));
    // knuckles across the front of the fist
    for i in 0..4 {
        ops.push(add(
            rock(
                fr + v(-2.4 + 1.6 * i as f64, -3.4, 1.2 - 0.3 * (i as f64 - 1.5).abs()),
                v(1.0, 1.0, 1.1),
                M3::ID,
                SEED + 30 + i as u64,
                0.2,
                1.5,
            ),
            0.35,
        ));
    }

    // left arm hammering down, the fist driven into the ground
    let arm_l = [sh[1.0] + v(1.5, 0.0, 0.5), v(17.0, -2.0, g + 20.0), v(18.0, -6.5, g + 10.5)];
    ops.extend(limb_ops(&arm_l, [3.4, 3.1], SEED + 40));
    let fl = v(18.0, -8.5, g + 4.4);
    ops.push(add(boulder(fl, v(4.3, 4.3, 4.0), rot(0.0, 10.0, -20.0), SEED + 43, 0.9), 0.9));
    for i in 0..4 {
        ops.push(add(
            rock(
                fl + v(2.6 - 1.6 * i as f64, -3.2, -0.6 - 0.3 * (i as f64 - 1.5).abs()),
                v(1.0, 1.0, 1.1),
                M3::ID,
                SEED + 50 + i as u64,
                0.2,
                1.5,
            ),
            0.35,
        ));
    }
    let mut f = Field::from_ops(&ops, hs, 2.0);

    // face: deep sockets with gem eyes, cracked slit mouth
    for sx in [-1.0, 1.0] {
        let e = hc + v(sx * 1.65, -3.9, 0.5);
        f.sub(Ellipsoid(e, v(1.55, 2.2, 1.15), M3::ID), 0.25);
        // big faceted gem eye, set into the back of the socket
        f.add(octa(e + v(0.0, 1.0, 0.0), 1.5, rot(20.0, 35.0, 10.0 * sx)), 0.15);
    }
    // FDM: the slit sits further back, so no thin lip is left on the jaw slab
    let my = fp(0.0, 0.5);
    // slit mouth above the jutting jaw
    f.sub(rod(hc + v(-2.2, -5.6 + my, -1.3), hc + v(2.2, -5.4 + my, -1.6), fp(0.5, 0.6)), 0.2);

    // crevices: a few deep cracks across the chest and arms
    for (a, b) in [
        (v(-6.0, -9.5, g + 26.0), v(-1.0, -9.0, g + 20.5)),
        (v(2.0, -9.2, g + 25.5), v(6.5, -8.2, g + 19.5)),
        (v(-3.0, -8.0, g + 15.0), v(4.0, -8.2, g + 13.5)),
        (v(-17.5, -6.6, g + 37.0), v(-16.0, -6.0, g + 34.5)),
    ] {
        let m = (a + b) / 2.0 + v(0.6, 0.0, 0.4);
        for (p0, p1) in [(a, m), (m, b)] {
            let s0 = f.surface_point(p0 + v(0.0, 6.0, 0.0), v(0.0, -1.0, 0.0), 12.0);
            let s1 = f.surface_point(p1 + v(0.0, 6.0, 0.0), v(0.0, -1.0, 0.0), 12.0);
            if let (Some(s0), Some(s1)) = (s0, s1) {
                f.sub(rod(s0, s1, fp(0.35, 0.45)), 0.15);
            }
        }
    }

    // strata breaks: clear horizontal partings where the belly, chest and hump boulders meet,
    // traced round the trunk on its surface
    for (zb, yc) in [(g + 13.0, 0.4), (g + 20.8, -1.0)] {
        let on = |i: usize| {
            let a = TAU * i as f64 / 36.0;
            f.surface_point(v(0.0, yc, zb), v(a.cos(), a.sin(), 0.03 * (3.0 * a).sin()), 14.0).filter(|q| q[0].abs() < 9.5)
        };
        let ring: Vec<Option<V3>> = (0..37).map(on).collect();
        for w in ring.windows(2) {
            if let [Some(q0), Some(q1)] = *w {
                if (q1 - q0).len() < 3.0 {
                    f.sub(rod(q0, q1, fp(0.42, 0.5)), 0.15);
                }
            }
        }
    }

    // crystal clusters on the shoulders and the back
    let mut rng = Rng::new(SEED);
    for (c, nrm) in [
        (sh[-1.0] + v(-1.0, 2.0, 4.0), v(-0.4, 0.3, 1.0)),
        (sh[1.0] + v(1.4, 2.4, 3.8), v(0.5, 0.4, 1.0)),
        (v(0.0, 4.8, g + 31.0), v(0.0, 0.7, 1.0)),
        (v(-4.5, 6.0, g + 24.0), v(-0.4, 1.0, 0.5)),
    ] {
        let top = f.surface_point(c - nrm.unit() * 4.0, nrm.unit(), 12.0);
        let Some(top) = top else {
            continue;
        };
        f.apply_each(&crystal_cluster(cfg, top, nrm, &mut rng, 4, (3.2, 5.6), (0.85, 1.2)));
    }
    // the points of a path moved to the surface, away from the axis
    let on_surface = |f: &Field, q: V3| {
        let n = v(q[0], q[1], 0.001).unit();
        f.surface_point(q - n * 6.0, n, 14.0)
    };
    // ore veins: raised mineral seams running across the chest, belly and right arm
    let paths = [
        vec![v(-7.0, -8.0, g + 25.5), v(-3.0, -9.0, g + 22.5), v(1.5, -8.5, g + 23.5), v(6.0, -7.0, g + 21.0)],
        vec![v(-5.0, -7.5, g + 14.0), v(0.0, -8.0, g + 16.5), v(4.5, -7.0, g + 13.5)],
        vec![v(-16.0, -4.5, g + 31.0), v(-17.5, -6.0, g + 35.0), v(-17.4, -7.0, g + 38.5)],
    ];
    for path in paths {
        let pts: Vec<V3> = path.into_iter().filter_map(|q| on_surface(&f, q)).collect();
        if pts.len() >= 2 {
            f.apply_each(&tube_ops(&pts, fp(0.38, 0.55), fp(0.32, 0.5), 5, 0.1, 1.0));
        }
    }
    // moss in the crevices: cushions of small lumps where boulders meet
    let mut rng2 = Rng::new(SEED + 7);
    for c in [
        v(-8.0, -5.5, g + 21.0),
        v(8.0, -5.0, g + 20.0),
        v(-6.0, -4.5, g + 13.0),
        v(6.5, -3.0, g + 12.5),
        v(-12.5, -2.0, g + 24.5),
        v(12.0, -1.0, g + 23.5),
        v(0.0, 7.5, g + 19.0),
        v(-9.0, 4.0, g + 6.0),
    ] {
        let Some(hit) = on_surface(&f, c) else {
            continue;
        };
        for _ in 0..16 {
            let q = hit + rng2.normal3(0.0, 0.6).zip(v(1.0, 1.0, 0.6), |a, b| a * b);
            f.add(Sphere(q, if cfg.fdm { rng2.uniform(0.55, 0.75) } else { rng2.uniform(0.45, 0.65) }), 0.3);
        }
    }
    // roots: torn from the earth, clinging to the waist and trailing down over the mound
    for a0 in [-2.4, -0.9, 0.6, 2.2] {
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 12) {
            let z = g + 12.5 - 10.5 * t;
            let a = a0 + 0.5 * t + 0.12 * (7.0 * t).sin();
            let hit = f.surface_point(v(0.0, 0.0, z), v(a.cos(), a.sin(), 0.0), 22.0);
            if let Some(hit) = hit {
                pts.push(hit + v(a.cos(), a.sin(), 0.0) * 0.15);
            }
        }
        let near = pts.windows(2).filter(|w| (w[1] - w[0]).len() < 4.0).map(|w| w[1]);
        let pts: Vec<V3> = pts.first().copied().into_iter().chain(near).collect();
        if pts.len() >= 5 {
            f.apply_each(&tube_ops(&pts, cfg.r_haft(0.6), cfg.r_haft(0.45), 3, 0.2, 1.0));
        }
    }
    f.floor(h - 0.6);
    let m_body = f.to_solid()?;

    // ground: shards thrown up round the impact, rubble
    let mut gops = Vec::new();
    for (i, a) in linspace(0.0, TAU, 8).take(7).enumerate() {
        let c = v(fl[0], fl[1], 0.0) + v(a.cos(), a.sin(), 0.0) * 7.4;
        let c = if c.len() > 21.5 { c.unit() * 21.5 } else { c };
        let d = v(a.cos(), a.sin(), 1.4).unit();
        gops.push(add(
            rock(
                v(c[0], c[1], h + 0.9) + d * 1.2,
                v(2.2, 1.1, 1.9),
                rot(0.0, 0.0, a.to_degrees()) * rot(0.0, -35.0, 0.0),
                SEED + 60 + i as u64,
                0.35,
                1.5,
            ),
            0.2,
        ));
    }
    // raised rim of heaved earth and clods round the impact, as far as it lies on the base
    let rim = linspace(0.0, TAU, 23).take(22).map(|a| (a, v(fl[0] + 5.6 * a.cos(), fl[1] + 5.6 * a.sin(), h + 0.4)));
    for (i, (a, q)) in rim.filter(|(_, q)| q[0].hypot(q[1]) < 22.4).enumerate() {
        let m = rot(0.0, 0.0, a.to_degrees()) * rot(0.0, -20.0, 0.0);
        gops.push(add(rock(q, v(1.8, 1.4, 1.7), m, SEED + 80 + i as u64, 0.4, 1.0), 0.6));
    }
    for (x, y, rx, ry, rz) in [
        (-17.0, 12.0, 2.2, 1.8, 1.4),
        (-18.5, -8.0, 1.6, 1.4, 1.1),
        (8.0, 19.0, 1.8, 1.5, 1.1),
        (-6.0, -18.0, 1.4, 1.2, 0.9),
        (17.0, 11.0, 1.3, 1.1, 0.8),
    ] {
        gops.push(add(rock(v(x, y, h - 0.3), v(rx, ry, rz), M3::ID, (x * 7.0 + y).abs() as u64 + 5, 0.6, 1.5), 0.3));
    }
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    // cracks radiating from the impact, cut into the base top
    let mut cops = Vec::new();
    for a in linspace(0.3, TAU + 0.3, 7).take(6) {
        let p0 = v(fl[0], fl[1], h + 0.2);
        let p1 = v(fl[0] + 9.0 * a.cos(), fl[1] + 9.0 * a.sin(), 0.0);
        let p1 = if p1.len() > 22.0 { p1.unit() * 22.0 } else { p1 } + v(0.0, 0.0, h + 0.2);
        cops.push((p0, p1, 0.55, 0.25));
    }
    // the impact bowl, sunk into the ground round the planted fist
    let bowl = Field::from_ops(&[add(Ellipsoid(v(fl[0], fl[1], h + 0.3), v(5.0, 5.0, 1.1), M3::ID), 0.0)], cfg.vox(0.15), 0.5);
    let base = base.difference(&bowl.to_solid()?).difference(&groove_cutter(&cops));
    let m = Manifold::batch_union(&[base, ground(&gops, cfg.vox(0.12), h - 0.7)?, m_body]);
    // without the slivers the crack cutter can leave on the rocky top
    figure(parts_over(m, 0.05), &[])
}

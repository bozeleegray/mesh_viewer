//! Mummy, Medium, 25 mm base: a withered, linen-wrapped corpse lurching out of its tomb, the left foot
//! stepping forward and the right dragging on its toes, the right arm reaching out with clawed fingers
//! bursting through the wraps and the left arm hanging, a long loose bandage trailing from the wrist to
//! the floor. The head is bound tight with crossing turns; one eye glares from a torn gap and the
//! wrappings over the mouth have rotted away from a gaping, lipless jaw.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, V3, linspace, rot, v};
use crate::kits::common::{arange, over};
use crate::kits::folk::mix;
use crate::kits::parts::{Band, Panel, membrane, polyline};
use crate::kits::{claws, linen};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1922;
    let diam = 25.0;
    let (_, hh, _) = base_dims(diam);
    let h = cfg.vox(0.075);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let th = cfg.pick(0.8, 1.05); // loose-strip thickness
    let mut ops = Vec::new();
    // skeleton of the pose (lurching forward)
    let pel = v(0.0, 0.4, zz(14.6));
    let waist = v(0.0, -0.1, zz(17.6));
    let chest = v(0.0, -0.9, zz(21.4));
    let neck = v(0.0, -1.9, zz(24.6));
    let head_c = v(0.1, -2.8, zz(26.9));
    let head_r = rot(14.0, 0.0, -10.0);
    let sh = Pair([v(-3.4, -0.9, zz(23.4)), v(3.4, -0.7, zz(23.2))]);
    // reaching hanging
    let arm = Pair([
        [sh[-1.0], v(-4.3, -4.3, zz(22.3)), v(-3.9, -7.9, zz(22.4))],
        [sh[1.0], v(4.4, 0.1, zz(19.2)), v(4.7, -0.9, zz(15.4))],
    ]);
    let leg = Pair([
        [v(-1.7, 0.6, zz(13.8)), v(-2.0, 1.4, zz(7.7)), v(-2.2, 3.7, zz(2.2))],
        [v(1.7, 0.2, zz(13.8)), v(2.1, -2.7, zz(8.0)), v(2.2, -2.9, zz(1.9))],
    ]);
    // gaunt core
    let trunk = [pel, waist, chest, neck];
    let trunk_r: [[f64; 2]; 4] = [[2.55, 1.75], [2.05, 1.45], [2.8, 1.85], [0.95, 0.95]];
    for ((a, ra), (b, rb)) in trunk[..trunk.len() - 1]
        .iter()
        .copied()
        .zip(trunk_r[..trunk_r.len() - 1].iter().copied())
        .zip(trunk[1..].iter().copied().zip(trunk_r[1..].iter().copied()))
    {
        ops.push(add(
            Cone(a, b, ra.iter().copied().fold(f64::MAX, f64::min) * 0.95, rb.iter().copied().fold(f64::MAX, f64::min) * 0.95),
            0.6,
        ));
    }
    ops.push(add(Ellipsoid(chest, v(2.7, 1.7, 2.3), rot(12.0, 0.0, 0.0)), 0.6));
    ops.push(add(Ellipsoid(pel, v(2.5, 1.7, 1.6), M3::ID), 0.6));
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(sh[sx] + v(-sx * 0.3, 0.2, 0.1), v(1.2, 1.0, 0.9), M3::ID), 0.6)); // shoulder
        let aa = arm[sx];
        ops.push(add(Cone(aa[0], aa[1], 0.72, 0.58), 0.25));
        ops.push(add(Cone(aa[1], aa[2], 0.58, 0.42), 0.2));
        let lg = leg[sx];
        ops.push(add(Cone(lg[0], lg[1], 1.15, 0.82), 0.3));
        ops.push(add(Cone(lg[1], lg[2], 0.82, 0.52), 0.25));
    }
    // head core: cranium, brow, cheekbones; the jaw shows through the rotted wraps
    let pp = |q: V3| head_c + head_r * q;
    ops.push(add(Ellipsoid(head_c, v(1.55, 1.75, 1.85), head_r), 0.0));
    ops.push(add(Ellipsoid(pp(v(0.0, -0.9, -1.2)), v(1.15, 1.0, 1.0), head_r), 0.5)); // face, gaunt
    // feet: wrapped, the left flat, the right on its toes
    let feet = Pair([(leg[-1.0][2], v(-0.1, -0.7, -0.7), zz(0.6), true), (leg[1.0][2], v(0.1, -1.0, 0.0), zz(0.55), false)]);
    for sx in [1.0, -1.0] {
        let (aa, fd, gz, on_toes) = feet[sx];
        let fd = fd.unit();
        let toe = if on_toes { aa + fd * 2.6 } else { v(aa[0], aa[1] - 2.5, gz + 0.1) };
        let heel = if !on_toes { aa + v(0.0, 0.35, -0.9) } else { aa + v(0.0, 0.4, -0.2) };
        ops.push(add(Cone(heel, toe, 0.85, 0.62), 0.4));
        ops.push(add(Ellipsoid(mix(heel, toe, 0.65) + v(0.0, 0.0, -0.1), v(0.95, 1.2, 0.55), rot(0.0, 0.0, 0.0)), 0.3));
    }
    // linen wraps
    let mut wr: Vec<Op> = Vec::new();
    wr.extend(linen::wrap(
        cfg,
        &trunk,
        &trunk_r.iter().copied().map(|[a, b]| [a + 0.05, b + 0.05]).collect::<Vec<_>>(),
        &mut rng,
        v(1.0, 0.0, 0.0),
        0.95,
        0.72,
        0.2,
        11.0,
        0.0,
        1.0,
    ));
    for sx in [-1.0, 1.0] {
        let aa = arm[sx];
        wr.extend(linen::wrap(
            cfg,
            &aa[..2],
            &[[0.72, 0.72], [0.58, 0.58]],
            &mut rng,
            v(1.0, 0.0, 0.0),
            0.7,
            0.55,
            0.2,
            13.0,
            0.05,
            1.0,
        ));
        wr.extend(linen::wrap(
            cfg,
            &aa[1..],
            &[[0.58, 0.58], [0.44, 0.44]],
            &mut rng,
            v(1.0, 0.0, 0.0),
            0.65,
            0.5,
            0.2,
            13.0,
            0.0,
            if sx < 0.0 { 0.9 } else { 0.95 },
        ));
        let lg = leg[sx];
        wr.extend(linen::wrap(
            cfg,
            &lg[..2],
            &[[1.15, 1.15], [0.85, 0.85]],
            &mut rng,
            v(1.0, 0.0, 0.0),
            0.85,
            0.66,
            0.2,
            13.0,
            0.04,
            1.0,
        ));
        wr.extend(linen::wrap(
            cfg,
            &lg[1..],
            &[[0.85, 0.85], [0.54, 0.54]],
            &mut rng,
            v(1.0, 0.0, 0.0),
            0.75,
            0.58,
            0.2,
            13.0,
            0.0,
            1.0,
        ));
        let (aaa, fd, gz, on_toes) = feet[sx];
        let fd = fd.unit();
        let toe = if on_toes { aaa + fd * 2.6 } else { v(aaa[0], aaa[1] - 2.5, gz + 0.1) };
        let heel = if !on_toes { aaa + v(0.0, 0.35, -0.9) } else { aaa + v(0.0, 0.4, -0.2) };
        wr.extend(linen::wrap(
            cfg,
            &[heel, toe],
            &[[0.9, 0.62], [0.68, 0.48]],
            &mut rng,
            v(1.0, 0.0, 0.0),
            0.7,
            0.55,
            0.2,
            13.0,
            0.0,
            0.85,
        ));
    }
    for sx in [-1.0, 1.0] {
        // the shoulder caps wrapped too, the turns running over the joint
        let c0 = sh[sx] + v(-sx * 0.5, 0.15, 0.15);
        let c1 = sh[sx] + v(sx * 0.55, 0.1, -0.55);
        wr.extend(linen::wrap(
            cfg,
            &[c0, c1],
            &[[0.95, 0.85], [0.78, 0.72]],
            &mut rng,
            v(0.0, 1.0, 0.0),
            0.6,
            0.5,
            0.05,
            18.0,
            0.0,
            1.0,
        ));
    }
    // a few diagonal crossing turns over the chest, belly and thighs, laid over the ring bands
    for (c, ax, aaaa, bb) in [
        (chest + v(0.0, -0.1, 0.3), v(0.55, 0.15, 1.0), 2.95, 2.05),
        (waist + v(0.0, 0.0, -0.4), v(-0.6, 0.1, 1.0), 2.3, 1.7),
        (mix(leg[1.0][0], leg[1.0][1], 0.5), (leg[1.0][1] - leg[1.0][0]).unit() + v(0.7, 0.0, 0.0), 1.15, 1.1),
        (mix(leg[-1.0][0], leg[-1.0][1], 0.45), (leg[-1.0][1] - leg[-1.0][0]).unit() + v(-0.7, 0.0, 0.0), 1.2, 1.15),
    ] {
        wr.push(add(Band::new(c, ax.unit(), aaaa, bb, 0.36, None), 0.04));
    }
    // head: turns crossing at different angles
    for (ax, n_b) in [(v(0.0, 0.25, 1.0), 7), (v(0.9, 0.0, 0.45), 5), (v(-0.9, 0.0, 0.45), 5)] {
        let axw = head_r * ax.unit();
        for j in 0..n_b {
            let o = (j as f64 - (n_b as f64 - 1.0) / 2.0) * 0.62;
            let c = head_c + axw * o;
            let rr = (1.9_f64.powi(2) - o.powi(2)).max(0.4).sqrt() + 0.15;
            let n = linen::tilt(
                axw,
                (if j % 2 == 1 { 9.0 } else { -9.0 }) + rng.uniform(-3.0, 3.0),
                axw.cross(rng.normal3(0.0, 1.0)),
            );
            wr.push(add(Band::new(c, n, rr * 0.92, rr, cfg.pick(0.33, 0.52), None), 0.04));
        }
    }
    let mut f = Field::from_ops(&[ops, wr].into_iter().flatten().collect::<Vec<_>>(), h, 1.2);
    // torn gaps in the wrapping showing the desiccated body beneath: ribs on the chest, withered
    // sinew on the right thigh and the hanging forearm
    let gaps = vec![
        [v(1.2, -2.6, zz(20.6)), v(0.0, -1.0, 0.0), v(1.1, 0.7, 0.9)],
        [mix(leg[1.0][0], leg[1.0][1], 0.3) + v(0.6, -0.7, 0.0), v(0.5, -1.0, 0.0), v(0.7, 0.5, 0.95)],
        [mix(arm[1.0][1], arm[1.0][2], 0.5) + v(0.3, -0.25, 0.0), v(0.6, -1.0, 0.0), v(0.45, 0.4, 0.75)],
    ];
    for (gi, [gc, gd, grad]) in (if !cfg.fdm { gaps } else { Vec::new() }).iter().copied().enumerate() {
        // (resin: too fine for FDM)
        let Some(hit) = f.surface_point(gc - gd.unit() * 1.5, gd.unit(), 5.0) else { continue };
        f.sub(Ellipsoid(hit + gd.unit() * 0.15, grad, M3::ID), 0.08);
        if gi == 0 {
            // ribs across the chest gap
            for dz in [-0.45, 0.0, 0.45] {
                f.add(
                    Cone(hit + v(-0.85, 0.2, dz - 0.1), hit + v(0.85, 0.3, dz + 0.15), cfg.r_feature(0.2), cfg.r_feature(0.2)),
                    0.08,
                );
            }
        } else {
            // dried sinew strands along the limb
            for o in [-0.18, 0.18] {
                f.add(
                    Cone(
                        hit + v(o, 0.25, -grad[2] * 0.8),
                        hit + v(o * 0.7, 0.25, grad[2] * 0.8),
                        cfg.r_feature(0.17),
                        cfg.r_feature(0.17),
                    ),
                    0.06,
                );
            }
        }
    }
    // the head: torn eye gap with a glaring eye, rotted mouth with a lipless jaw
    f.sub(Ellipsoid(pp(v(0.62, -1.75, -0.05)), v(0.62, 0.55, 0.36), head_r * rot(0.0, -12.0, 0.0)), 0.1); // torn gap
    f.add(Sphere(pp(v(0.62, -1.42, -0.05)), cfg.r_feature(0.33)), 0.06); // the eye, deep in the gap
    f.add(Ellipsoid(pp(v(-0.65, -1.62, 0.25)), v(0.5, 0.35, 0.22), head_r), 0.15); // bandaged-over eye, bulging
    f.sub(Ellipsoid(pp(v(0.0, -1.9, -1.45)), v(0.85, 0.7, 0.5), head_r), 0.12); // rotted mouth
    for k in 0..6 {
        // teeth, upper and lower
        let x = -0.5 + 0.2 * k as f64;
        // rooted in the jaw
        f.add(Cone(pp(v(x, -1.2, -1.05)), pp(v(x, -1.7, -1.38)), cfg.r_feature(0.15), cfg.r_feature(0.12)), 0.03);
        f.add(Cone(pp(v(x * 0.9, -1.15, -2.0)), pp(v(x * 0.9, -1.6, -1.6)), cfg.r_feature(0.15), cfg.r_feature(0.12)), 0.03);
    }
    // hands: clawed fingers bursting from the wraps
    let mut hops = Vec::new();
    claws::hand(
        cfg,
        &mut hops,
        arm[-1.0][2] + v(0.0, -0.2, 0.0),
        v(0.05, -1.0, -0.1),
        v(0.1, 0.0, -1.0),
        1.05,
        16.0,
        18.0,
        0.6,
        18.0,
    );
    claws::hand(
        cfg,
        &mut hops,
        arm[1.0][2] + v(0.0, 0.0, -0.2),
        v(0.05, -0.15, -1.0),
        v(-1.0, 0.0, 0.1),
        1.0,
        8.0,
        34.0,
        0.6,
        18.0,
    );
    f.apply_each(&hops);
    // loose ends of linen
    let mut loose = Vec::new();
    let wr_pt = arm[1.0][2] + v(0.2, 0.1, 0.1);
    let drop = linspace(0.0, 1.0, 11)
        .map(|t| {
            wr_pt + v(0.15 * (2.2 * t).sin(), 0.35 * (3.1 * t).sin(), 0.0) * 1.0 + v(0.5 * t, 0.6 * t, -(wr_pt[2] - zz(0.9)) * t)
        })
        .collect::<Vec<_>>();
    // the bandage falling from the wrist: a sheet of linen with soft folds, twisting as it falls, then
    // lying in a loose loop on the floor and ending in a frayed edge of separate tails
    let pool = vec![
        drop[drop.len() - 1] + v(0.5, 0.6, -0.5),
        drop[drop.len() - 1] + v(1.7, 1.3, -0.55),
        drop[drop.len() - 1] + v(3.0, 0.9, -0.55),
        drop[drop.len() - 1] + v(3.6, -0.4, -0.55),
        drop[drop.len() - 1] + v(2.8, -1.5, -0.55),
    ];
    let path = [&drop[..], &pool[..]].concat();
    let (mut aaa, mut bbb) = (Vec::new(), Vec::new());
    for (i, q) in path.iter().copied().enumerate() {
        let t = i as f64 / (path.len() as f64 - 1.0);
        let tg = (path[(i + 1).min(path.len() - 1)] - path[i.saturating_sub(1)]).unit();
        let on_floor = i >= drop.len();
        let base_n = if on_floor { v(0.0, 0.0, 1.0) } else { v((1.6 * t).cos(), (1.6 * t).sin(), 0.0) };
        let wv = tg.cross(base_n).unit();
        let fold = 0.25 * (i as f64 * 1.9).sin(); // soft folds: the width direction rocks back and forth
        let wv = (wv + tg.cross(wv) * fold).unit();
        let hw = 0.7 - 0.12 * t;
        aaa.push(q - wv * hw);
        bbb.push(q + wv * hw);
    }
    f.apply_each(&membrane(
        polyline(&aaa),
        polyline(&bbb),
        Panel { t: th, nu: 60, nv: 2, sag: 0.12, hint: v(0.0, -1.0, 0.3), k: 0.06, ..Panel::default() },
    ));
    let end = path[path.len() - 1];
    let tg_end = (path[path.len() - 1] - path[path.len() - 2]).unit();
    let w_end = tg_end.cross(v(0.0, 0.0, 1.0)).unit();
    for [o, ln] in [[-0.42, 1.0], [0.0, 1.4], [0.42, 0.8]] {
        // the frayed end
        let q0 = end + w_end * o;
        loose.extend(linen::strip(
            &[q0, q0 + tg_end * ln * 0.5 + w_end * o * 0.4, q0 + tg_end * ln + w_end * o * 0.9],
            cfg.pick(0.36, 0.5),
            th,
            v(0.0, 0.0, 1.0),
            0.06,
        ));
    }
    for [p0, d] in [
        [v(1.9, -1.45, zz(17.0)), v(0.4, -0.5, -3.2)],
        [v(-2.0, -0.9, zz(15.4)), v(-0.3, -0.2, -2.6)],
        [v(2.3, -3.4, zz(8.6)), v(0.3, -0.3, -2.2)],
    ] {
        loose.extend(linen::strip(
            &linen::curve(p0, p0 + d * 0.5 + v(0.0, -0.4, 0.0), p0 + d, 6),
            cfg.pick(0.7, 1.1),
            th,
            v(0.0, -1.0, 0.0),
            0.06,
        ));
    }
    let nape = pp(v(0.0, 1.7, -0.3));
    loose.extend(linen::strip(
        &linen::curve(nape, nape + v(0.3, 1.6, -1.2), nape + v(0.7, 2.2, -4.0), 7),
        cfg.pick(0.75, 1.1),
        th,
        v(0.0, 1.0, 0.0),
        0.06,
    ));
    f.apply_each(&loose);
    // burial goods: broad bead collar and a scarab pectoral
    for (row, dz) in [-0.6, -0.95, -1.35].into_iter().enumerate() {
        for a in arange(-95.0, 96.0, 11.0 - row as f64 * 2.5).map(f64::to_radians) {
            let d = v(a.sin() * 0.9, -a.cos(), dz).unit();
            if let Some(p) = f.surface_point(v(0.0, -1.3, zz(24.4)), d, 6.0) {
                // standing proud of the wrap
                f.add(Sphere(p + d * cfg.pick(0.18, 0.0), cfg.r_feature(0.32)), cfg.pick(0.05, 0.12));
            }
        }
    }
    if let Some(sp) = f.surface_point(v(0.0, -0.8, zz(21.4)), v(0.0, -1.0, 0.0), 6.0) {
        let s_r = rot(-75.0, 0.0, 0.0);
        f.add(Ellipsoid(sp + v(0.0, -0.2, 0.0), v(0.75, 0.38, 0.95), s_r), 0.12); // scarab body
        f.add(Ellipsoid(sp + v(0.0, -0.35, 0.95), v(0.45, 0.3, 0.32), M3::ID), 0.08); // head
        f.sub(Cone(sp + v(0.0, -0.62, -0.7), sp + v(0.0, -0.62, 0.6), 0.07, 0.07), 0.02); // wing seam
        for sx in [-1.0, 1.0] {
            // outspread wings
            f.add(Ellipsoid(sp + v(sx * 1.3, -0.1, 0.2), v(1.0, 0.25, 0.5), rot(0.0, sx * 18.0, 0.0)), 0.12);
        }
    }
    f.floor(hh - 0.6);
    let tp = f.surface_point(head_c, v(0.0, 0.0, 1.0), 40.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = over(f.to_solid()?, 0.5); // without stray flecks (a tooth or bead pinched off on FDM)
    // tomb floor
    let mut gops = Vec::new();
    let jc = v(-6.4, -5.4, zz(1.15)); // toppled canopic jar, mouth toward the front-left
    let ja = v(-0.8, -0.6, 0.05).unit();
    gops.push(add(Cone(jc - ja * 1.6, jc + ja * 1.3, 0.95, 1.25), 0.6));
    gops.push(add(Ellipsoid(jc, v(1.3, 1.3, 1.3), M3::ID), 0.6));
    gops.push(add(Ring(jc + ja * 1.3, ja.unit(), 0.82, cfg.pick(0.24, 0.36)), 0.08)); // a thick rolled rim round the mouth
    // open mouth, deep
    gops.push(sub(Cone(jc + ja * cfg.pick(0.6, 1.0), jc + ja * 2.0, cfg.pick(0.6, 0.28), cfg.pick(0.6, 0.28)), 0.1));
    for zzz in [-0.9, 0.2] {
        gops.push(sub(Ring(jc + ja * zzz, ja.unit(), 1.28 + 0.1 * zzz, 0.12), 0.02));
    }
    let lc = v(-8.4, -1.4, zz(0.9)); // jackal-head lid, rolled aside
    gops.push(add(Ellipsoid(lc, v(0.9, 0.9, 0.75), M3::ID), 0.0));
    gops.push(add(Cone(lc + v(0.0, -0.3, 0.2), lc + v(0.3, -1.7, 0.1), 0.55, 0.22), 0.3)); // snout
    for sx in [-1.0, 1.0] {
        gops.push(add(
            Cone(lc + v(sx * 0.45, 0.1, 0.5), lc + v(sx * 0.6, 0.2, 1.6), cfg.pick(0.3, 0.5), cfg.pick(cfg.tip(0.12), 0.45)),
            0.1,
        ));
    }
    // cracked corner of a sarcophagus lid with carved bands
    let sc = v(5.8, 7.2, zz(0.55));
    let s_r = rot(0.0, 0.0, -28.0);
    gops.push(add(Cuboid(sc, v(3.4, 2.0, 0.6), 0.2, s_r), 0.0));
    for k in 0..3 {
        gops.push(sub(Cuboid(sc + s_r * v(-2.2 + 1.6 * k as f64, 0.0, 0.6), v(0.12, 2.1, 0.12), 0.0, s_r), 0.03));
    }
    if !cfg.fdm {
        // (on FDM the break leaves a sliver)
        gops.push(sub(Cone(sc + s_r * v(3.6, -2.4, 0.3), sc + s_r * v(1.6, 2.4, 0.3), 0.45, 0.45), 0.1)); // broken edge
    }
    for (c, r) in [([-3.8, 7.6], 1.6), ([7.6, -4.6], 1.3), ([-8.0, 3.6], 1.1)] {
        // drifted sand
        gops.push(add(Ellipsoid(v(c[0], c[1], zz(0.0)), v(r * 1.4, r, 0.5), M3::ID), 0.4));
    }
    let ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}

//! Minotaur Skeleton, Large, 50 mm base: the towering bones of a minotaur risen from a labyrinth floor,
//! a huge notched double-bit greataxe gripped two-handed in a ready stance with its head raised out to the right,
//! its great horned bull skull lowered to charge, tattered hide and a rusted chain hanging from its pelvis.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, V3, linspace, rot, v};
use crate::kits::anatomy::{arm, chest_back, column, field_round, grip, leg, pelvis_ops, pitted, ribcage, spine};
use crate::kits::bones;
use crate::kits::monster::undead::ik;
use crate::kits::skeleton::shoulder;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const SCALE: f64 = 1.75;
/// Inflate every added part by dr: the Skeleton Warrior's long bones made massive for a minotaur.
fn thick(ops: Vec<Op>, dr: f64) -> impl Iterator<Item = Op> {
    ops.into_iter().map(move |o| if o.cut { o } else { add(Displace(o.prim, move |_: V3| -dr, dr), o.k) })
}

/// A bull's hind foot bones: digitigrade, the heel (hock) raised high, a single fused cannon bone down to the
/// fetlock, two short pasterns and a cloven pair of hoof-like toe bones splayed slightly on the ground.
/// Returns (ops, ankle).
fn hoof_ops(cfg: &Cfg, ball: V3, fwd: V3, ground: f64) -> (Vec<Op>, V3) {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let sd = f.cross(v(0.0, 0.0, 1.0)).unit();
    let up = v(0.0, 0.0, 1.0);
    let bb = v(ball[0], ball[1], ground);
    let aa = bb - f * 1.9 + up * 3.4; // hock / ankle
    let fet = bb - f * 0.35 + up * 1.05; // fetlock
    // tarsus knot calcaneal point of the hock cannon bone fetlock
    let mut ops = vec![
        add(Ellipsoid(aa, v(0.7, 0.75, 0.6), M3([sd, f, up])), 0.0),
        add(Cone(aa - f * 0.55 + up * 0.1, aa - f * 1.3 + up * 0.6, 0.5, 0.42), 0.15),
        add(Cone(aa, fet, 0.52, 0.46), 0.12),
        add(Ellipsoid(fet, v(0.72, 0.55, 0.5), M3([sd, f, up])), 0.15),
    ];
    for s in [-1.0, 1.0] {
        let dv = (f + sd * s * 0.18).unit();
        let pa = fet + sd * s * 0.3 + up * -0.1;
        let pb = bb + sd * s * 0.42 + f * 0.35 + up * 0.5;
        // pastern
        ops.push(add(Cone(pa, pb, 0.34, 0.32), 0.06));
        ops.push(add(Sphere(pb, 0.36), 0.05));
        let hc = bb + sd * s * 0.48 + dv * 0.95 + up * 0.38;
        ops.push(add(Ellipsoid(hc, v(0.4, 0.78, 0.4), M3([dv.cross(up).unit(), dv, up])), 0.08)); // hoof-like distal bone
        // its pointed toe
        ops.push(add(Cone(hc + dv * 0.5 - up * 0.05, hc + dv * 0.95 - up * 0.2, 0.3, cfg.r_feature(0.24)), 0.06));
    }
    (ops, aa)
}

/// Long bull skull facing local -Y. Returns (add ops, sub ops, horn tips).
fn bull_skull_ops(cfg: &Cfg, c: V3, rr: M3) -> (Vec<Op>, Vec<Op>, Vec<V3>) {
    let pp = |q: V3| c + rr * q;
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r, rr);
    // cranium broad flat brow long snout muzzle tip lower jaw, slightly open
    let mut adds = vec![
        add(ee(v(0.0, 0.2, 0.3), v(1.9, 1.8, 1.5)), 0.0),
        add(ee(v(0.0, -1.2, 0.9), v(2.0, 0.9, 0.6)), 0.4),
        add(ee(v(0.0, -3.0, -0.6), v(1.15, 2.4, 0.9)), 0.6),
        add(ee(v(0.0, -4.8, -1.0), v(1.0, 0.8, 0.75)), 0.4),
        add(ee(v(0.0, -2.6, -2.0), v(0.9, 2.2, 0.4)), 0.3),
    ];
    for sx in [-1.0, 1.0] {
        adds.push(add(ee(v(sx * 1.35, -1.4, 0.2), v(0.6, 0.7, 0.6)), 0.3)); // orbit rims
        // zygomatic arch jaw hinge: the condyle in its socket jaw ramus horn boss (the pedicle)
        adds.push(add(Cone(pp(v(sx * 1.4, -1.9, -0.35)), pp(v(sx * 1.3, -0.4, -0.9)), 0.3, 0.3), 0.15));
        adds.push(add(ee(v(sx * 1.05, -0.35, -1.25), v(0.42, 0.45, 0.55)), 0.15));
        adds.push(add(Cone(pp(v(sx * 1.0, -0.4, -1.35)), pp(v(sx * 0.85, -1.5, -2.15)), 0.36, 0.34), 0.12));
        adds.push(add(ee(v(sx * 1.55, -0.55, 0.95), v(0.75, 0.75, 0.7)), 0.3));
    }
    let mut subs = Vec::new();
    for sx in [-1.0, 1.0] {
        subs.push(sub(ee(v(sx * 1.35, -1.75, 0.25), v(0.48, 0.5, 0.5)), 0.12)); // eye sockets
        subs.push(sub(ee(v(sx * 0.4, -5.3, -0.8), v(0.28, 0.3, 0.4)), 0.06)); // nostrils
        subs.push(sub(ee(v(sx * 1.1, -3.0, -0.6), v(0.3, 1.2, 0.35)), 0.1)); // cheek fenestrae
    }
    let mut tips = Vec::new();
    for sx in [-1.0, 1.0] {
        let r0 = pp(v(sx * 1.6, -0.6, 1.0));
        let r1 = pp(v(sx * 4.4, -0.6, 1.6));
        let r2 = pp(v(sx * 5.4, -3.2, 3.6));
        let mut hp = bones::bezier_tube(r0, r1, r2, 0.9, cfg.r_feature(0.34), 14, 0.2);
        hp[1..].iter_mut().for_each(|o| o.k = 0.05);
        adds.extend(hp);
        for (j, u) in [0.08_f64, 0.16, 0.24].into_iter().enumerate() {
            // growth rings at the horn base
            let q = r0 * (1.0 - u).powi(2) + r1 * (2.0 * (1.0 - u) * u) + r2 * (u * u);
            let tg = ((r1 - r0) * (2.0 * (1.0 - u)) + (r2 - r1) * (2.0 * u)).unit();
            adds.push(add(Ring(q, tg.unit(), 0.84 - 0.04 * j as f64, 0.14), 0.06));
        }
        tips.push(r2);
    }
    for j in 0..5 {
        // grinding teeth
        for sx in [-1.0, 1.0] {
            let q = pp(v(sx * 0.65, -2.0 - 0.6 * j as f64, -1.45));
            adds.push(add(Cuboid(q, v(0.18, 0.25, 0.25), 0.05, rr), 0.04));
            // lower row
            adds.push(add(Cuboid(pp(v(sx * 0.62, -2.0 - 0.6 * j as f64, -1.75)), v(0.17, 0.24, 0.22), 0.05, rr), 0.04));
        }
    }
    (adds, subs, tips)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1067;
    let diam = 25.0;
    let (_, hh, _) = base_dims(diam);
    let (_, h50, r_top50) = base_dims(50.0);
    let h = cfg.vox(0.085);
    let at_z = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let ground = hh - 0.05;
    let (pel_c, pel_r) = (v(0.0, 0.8, at_z(13.4)), rot(6.0, 0.0, 8.0));
    let (chest_c, chest_r) = (v(0.0, -0.2, at_z(20.2)), rot(16.0, 0.0, 8.0));
    let (mut ops, hip) = pelvis_ops(cfg, pel_c, pel_r, 1.38);
    ops.extend(ribcage(cfg, chest_c, chest_r, 1.62, 0.38, 1.0)); // a massive barrel chest
    let back = chest_back(chest_r);
    let skull_c = chest_c + chest_r * v(0.0, -2.6, 6.4);
    let skull_r = rot(-6.0, 0.0, 6.0); // lowered to charge but raised enough that the face reads
    let neck_top = skull_c + skull_r * v(0.0, 1.4, -1.4);
    let path = column(&hip, (chest_c, chest_r, 1.62), neck_top);
    ops.extend(spine(cfg, &path, back));
    // a bull's heavy neck: thick cervical vertebrae with tall spines for the hump muscles, from the thorax to the skull
    let n0 = path[path.len() - 2];
    for j in 0..5 {
        let u = (j as f64 + 0.5) / 5.0;
        let q = n0 + (neck_top - n0) * u + back * 0.5 * (PI * u).sin();
        let tg = (neck_top - n0).unit();
        ops.push(add(Ellipsoid(q, v(0.95, 0.7, 0.42), M3([tg.cross(back).unit(), tg.cross(back).cross(tg).unit(), tg])), 0.08));
        // spinous process
        ops.push(add(Cone(q + back * 0.4, q + back * (1.7 - 0.25 * j as f64) + tg * -0.3, 0.32, cfg.r_feature(0.26)), 0.08));
        for sx in [-1.0, 1.0] {
            ops.push(add(Sphere(q + tg.cross(back).unit() * sx * 0.85 + back * 0.2, 0.3), 0.08)); // transverse processes
        }
    }
    // legs: a wide, low stance
    let feet = Pair([(v(-4.2, 3.2, 0.0), v(-0.3, -1.0, 0.0)), (v(4.4, -3.8, 0.0), v(0.25, -1.0, 0.0))]);
    for sx in [1.0, -1.0] {
        let (ball, fw) = feet[sx];
        let (fo, aa) = hoof_ops(cfg, ball, fw, ground);
        let hp = hip.hips[sx];
        let kkk = ik(hp, aa, 6.2, 5.6, v(sx * 0.4, -1.0, 0.1));
        ops.extend(thick(leg(cfg, hp, kkk, aa, v(sx, 0.0, 0.0), v(0.0, -1.0, 0.0)), 0.16));
        ops.extend(fo);
    }
    // arms: both hands on the axe haft, held across the body
    let hax = v(-1.05, -0.25, 1.0).unit(); // haft axis, butt low on the left, head high out to the right
    let hc = chest_c + v(0.2, -5.0, -2.4);
    let grips = Pair([hc + hax * 1.9, hc - hax * 1.9]);
    let mut wrists = Pair([V3::default(); 2]);
    for sx in [-1.0, 1.0] {
        let ss = shoulder(chest_c, chest_r, 1.62, sx);
        let www = grips[sx] + v(sx * 0.2, 0.8, -0.2);
        let ee = ik(ss, www, 5.2, 4.6, v(sx * 1.0, 0.4, -0.6));
        wrists[sx] = www;
        ops.extend(thick(arm(cfg, ss, ee, www, v(sx, 0.0, 0.0)), 0.12));
    }
    let rhh = cfg.r_haft(0.5);
    let mut hands = Vec::new();
    for sx in [-1.0, 1.0] {
        hands.extend(grip(cfg, grips[sx], hax, wrists[sx], rhh + 0.12, 4));
    }
    // greataxe
    let (butt, top) = (hc - hax * 6.0, hc + hax * 10.5);
    let mut axe = vec![add(Cone(butt, top, rhh, rhh), 0.0), add(Sphere(butt, rhh * 1.5), 0.15)];
    for t in [0.3, 0.45] {
        // grip wraps
        let q = butt + (top - butt) * t;
        axe.push(add(Ring(q, hax.unit(), rhh + 0.05, 0.22), 0.04));
    }
    let mut blade_dir = hax.cross(v(0.0, 1.0, 0.0)).unit(); // the bit faces out to the right side
    if blade_dir[0] > 0.0 {
        blade_dir = -blade_dir;
    }
    let flat = hax.cross(blade_dir).unit();
    let ra = M3([blade_dir, hax, flat]);
    let bh = top - hax * 2.0;
    let tb = cfg.pick(0.42, 0.5);
    // socket block round the haft top spike
    axe.push(add(Cuboid(bh, v(1.1, 1.5, 0.75), 0.25, ra), 0.1));
    axe.push(add(Cone(top - hax * 0.4, top + hax * 1.6, 0.55, cfg.r_feature(0.32)), 0.1));
    for sb in [-1.0, 1.0] {
        // a double bit: two broad, bearded crescent blades, the right one a touch larger
        let sc = if sb > 0.0 { 1.0 } else { 0.85 };
        // cheek crescent bit beard hollow upper horn hollow spine rib
        axe.push(add(Cuboid(bh + blade_dir * sb * 1.9 * sc, v(1.2 * sc, 1.25 * sc, tb), tb * 0.95, ra), 0.15));
        axe.push(add(Ellipsoid(bh + blade_dir * sb * 3.5 * sc, v(1.2 * sc, 4.0 * sc, tb), ra), 0.35));
        axe.push(sub(Ellipsoid(bh + blade_dir * sb * 2.0 * sc - hax * 3.6 * sc, v(1.4, 1.5, 1.2), ra), 0.2));
        axe.push(sub(Ellipsoid(bh + blade_dir * sb * 2.0 * sc + hax * 3.6 * sc, v(1.3, 1.3, 1.2), ra), 0.2));
        axe.push(add(
            Cone(bh + blade_dir * sb * 1.0, bh + blade_dir * sb * 4.4 * sc, cfg.r_feature(0.3), cfg.r_feature(0.3)),
            0.1,
        ));
        for j in 0..4 {
            // edge notches
            let q = bh + blade_dir * sb * 4.75 * sc + hax * (-2.4 + 1.6 * j as f64) * sc;
            axe.push(sub(Sphere(q, 0.38), 0.03));
        }
    }
    for tt in [0.62, 0.7] {
        // langets binding the head to the haft
        axe.push(add(Ring(butt + (top - butt) * tt, hax.unit(), rhh + 0.06, 0.2), 0.04));
    }
    let (sk_add, sk_sub, tips) = bull_skull_ops(cfg, skull_c, skull_r);
    let mut f = field_round(&[&ops, &axe, &hands, &sk_add], 1.0, hh - 1.0, h);
    ops.extend(sk_add);
    f.apply_ops(&ops);
    f.apply_each(&sk_sub);
    // bone surface: faint pitting
    let n_a = Noise3::new(0.45, seed);
    pitted(&mut f, &n_a, 0.025);
    axe.extend(hands);
    f.apply_ops(&axe);
    // broken tip on the left horn
    f.sub(Sphere(tips[1] + v(0.2, -0.2, 0.3), 0.55), 0.05);
    // rotted hide kilt scraps and a rusted chain round the pelvis
    let pu = pel_r * v(0.0, 0.0, 1.0);
    let th = cfg.pick(0.2, 0.3);
    for j in 0..9 {
        // tattered hide: strips that hug the hips, then hang and flare, with ragged ends and holes
        let a = -PI * 0.85 + j as f64 * PI * 1.7 / 8.0 + rng.uniform(-0.08, 0.08);
        let d = pel_r * v(a.sin(), -a.cos(), 0.0);
        let tg = pu.cross(d).unit();
        let topp = pel_c + pu * 0.7 + d * 2.75;
        let ln = rng.uniform(2.4, 3.6);
        let w = rng.uniform(0.55, 0.85);
        let mid = topp - pu * ln * 0.45 + d * 0.15;
        let bot = mid - pu * ln * 0.55 + d * rng.uniform(0.4, 0.7) + tg * rng.uniform(-0.3, 0.3);
        let turn = |along: V3| {
            let zz = along.unit();
            let xx = (tg - zz * tg.dot(zz)).unit();
            M3([xx, zz.cross(xx), zz])
        };
        for (aaa, b, ww, kk) in [(topp, mid, w, 0.12), (mid, bot, w * 0.85, 0.06)] {
            let rk = turn(b - aaa);
            f.add(Cuboid((aaa + b) / 2.0, v(ww, th, (b - aaa).len() / 2.0 + 0.15), th * 0.95, rk), kk);
        }
        let rk = turn(bot - mid);
        let zz = (bot - mid).unit();
        let xx = (tg - zz * tg.dot(zz)).unit();
        for qq in [-0.55, 0.05, 0.5] {
            // ragged, torn lower edge
            f.sub(Sphere(bot + zz * 0.3 + xx * qq * w + zz * rng.uniform(-0.25, 0.1), rng.uniform(0.25, 0.38)), 0.04);
        }
        if j % 3 == 1 {
            // a rotted hole
            f.sub(Ellipsoid(mid + zz * 0.3 + xx * rng.uniform(-0.2, 0.2), v(0.22, 0.6, 0.28), rk), 0.04);
        }
    }
    let links = linspace(-0.3, PI + 0.3, 14)
        .map(|a| pel_c + pu * 0.9 + pel_r * v(2.6 * a.cos(), 2.4 * a.sin(), -0.6 * a.sin().powi(2)))
        .collect::<Vec<_>>();
    for (i, q) in links.iter().copied().enumerate() {
        let tg = (links[(i + 1).min(links.len() - 1)] - links[i.saturating_sub(1)]).unit();
        let nrm = if i % 2 == 1 { tg.cross(v(0.0, 0.0, 1.0)).unit() } else { v(0.0, 0.0, 1.0) };
        f.add(Ring(q, nrm.unit(), 0.42, 0.2), 0.03);
    }
    f.floor(hh - 0.6);
    f.within((r_top50 - 0.4) / SCALE);
    let tp = f.surface_point(skull_c, v(0.0, 0.0, 1.0), 4.0).ok_or("no surface at the head")?;
    let m_body = f.to_solid()?;
    let m_body = largest(m_body);
    let top = (tp[2] - hh) * SCALE;
    // labyrinth floor: a broken wall stub, scattered bones, a horn shard
    // labyrinth wall stub: dressed blocks laid in staggered courses round a solid core (the joints never cut
    // through), broken off in steps, with fallen blocks and rubble at its foot
    let rw = rot(0.0, 0.0, 30.0);
    let wc = v(-7.4, 6.4, hh);
    let www = |q: V3| wc + rw * q;
    let ch = 0.95; // course height
    let tops = [5, 5, 4, 4, 3, 2]; // courses standing at each block slot: a stepped break
    let mut gops = vec![add(Cuboid(www(v(0.0, -0.2, 1.6)), v(1.0, 3.2, 1.6), 0.1, rw), 0.0)]; // core (under course 4)
    for cidx in 0i32..5 {
        let off = if cidx % 2 == 0 { 0.0 } else { 0.7 };
        for slot in -3i32..3 {
            if cidx >= tops[(slot + 3) as usize] || (cidx == tops[(slot + 3) as usize] - 1 && (slot + cidx) % 3 == 0 && cidx > 1)
            {
                continue;
            }
            let y0 = slot as f64 * 1.4 + off;
            if y0 + 0.7 > 3.4 || (y0 - 0.7) < -3.8 {
                continue;
            }
            let jit = rng.uniform(-0.04, 0.04);
            gops.push(add(Cuboid(www(v(jit, y0, ch * (cidx as f64 + 0.5))), v(1.18, 0.64, ch / 2.0 - 0.06), 0.12, rw), 0.02));
        }
        if cidx < 4 {
            // inner core grows with the courses so the joints stay shallow
            gops.push(add(
                Cuboid(
                    www(v(0.0, -1.2 + 0.0 * cidx as f64, ch * (cidx as f64 + 0.5))),
                    v(1.02, (2.7 - 0.55 * cidx as f64).max(0.5), ch / 2.0),
                    0.05,
                    rw,
                ),
                0.0,
            ));
        }
    }
    for [q, turn, sz] in [
        [v(1.9, 1.6, 0.42), v(8.0, 4.0, 20.0), v(0.62, 0.66, 0.42)],
        [v(2.3, 3.2, 0.4), v(-6.0, 10.0, 65.0), v(0.55, 0.6, 0.4)],
        [v(0.4, 4.4, 0.36), v(14.0, -8.0, 40.0), v(0.5, 0.52, 0.36)],
    ] {
        gops.push(add(Cuboid(www(q), sz, 0.1, rw * rot(turn[0], turn[1], turn[2])), 0.05)); // fallen blocks
    }
    for _ in 0..9 {
        // rubble
        let q = www(v(rng.uniform(1.3, 3.0), rng.uniform(-2.5, 4.2), 0.18));
        gops.push(add(
            Ellipsoid(q, V3(std::array::from_fn(|_| rng.uniform(0.28, 0.45))), {
                let r = V3(std::array::from_fn(|_| rng.uniform(-30.0, 30.0)));
                rot(r[0], r[1], r[2])
            }),
            0.06,
        ));
    }
    gops.extend(bones::bone(cfg, v(6.0, 6.0, hh + 0.4), v(9.0, 2.5, hh + 0.4), 0.45, 0.8));
    gops.extend(bones::bone(cfg, v(-8.6, -3.0, hh + 0.4), v(-6.0, -6.5, hh + 0.4), 0.4, 0.7));
    gops.extend(bones::bezier_tube(
        v(7.0, -6.0, hh + 0.4),
        v(8.4, -6.6, hh + 0.6),
        v(9.2, -5.2, hh + 0.8),
        0.6,
        cfg.r_feature(0.3),
        8,
        0.05,
    ));
    let mut gf = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    gf.floor(hh - 0.6);
    gf.within((r_top50 - 0.6) / SCALE);
    let fig = gf.to_solid()?.union(&m_body).scale(SCALE, SCALE, SCALE);
    let fig = fig.translate(0.0, 0.0, h50 - SCALE * hh);
    let base = textured_base(50.0, Style::Flagstone, seed, cfg)?;
    figure(base.union(&fig), &[("head_top", top)])
}

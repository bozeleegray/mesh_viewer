//! Baobhan sith, Medium, 25 mm base: the blood-drinking fairy woman of the Scottish Highlands, a female
//! spirit of Scottish folklore who appears to hunters in the hills as a beautiful woman in a long green dress.
//! She dances with them through the night and drains their blood with her long fingernails; the trailing
//! gown hides the deer's hooves she has in place of feet. She is caught mid-dance outside a hunters' shieling
//! fire, turning, her right arm raised over her head and her left hand held out to beckon the next partner,
//! the swirl of the skirt lifting its front hem just enough to show the cloven hooves.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::largest;
use crate::kits::pose::{arm, head, torso, Pose, Sides};
use crate::kits::talons::hand;
use crate::kits::undead::even;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::TAU;

/// Deer lower leg: pastern from the fetlock down to a cloven hoof, dewclaws behind, a tuft at the fetlock.
fn hoof(cfg: &Cfg, ops: &mut Vec<Op>, ankle: V3, toe: V3, fwd: V3) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let sd = v(-f[1], f[0], 0.0);
    let ax = (toe - ankle).unit();
    ops.push(add(Cone(ankle, toe - ax * 0.3, fp(0.55, 0.62), fp(0.45, 0.55)), 0.15));
    // fetlock joint
    ops.push(add(Ellipsoid(ankle, v(0.62, 0.62, 0.6), M3::ID), 0.2));
    // the two halves of the cloven hoof, a slit between them
    for sx in [-1.0, 1.0] {
        let c = toe + sd * sx * 0.27;
        ops.push(add(Cone(c - ax * 0.35, c + ax * 0.55 + f * 0.25, 0.38, 0.3), 0.08));
    }
    ops.push(sub(Cuboid(toe + ax * 0.3 + f * 0.35, v(0.05, 0.6, 0.6), 0.0, M3([sd, f, sd.cross(f)])), 0.02));
    // dewclaws behind the fetlock
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(ankle - f * 0.45 + sd * sx * 0.25 + ax * 0.35, rf(0.2)), 0.06));
    }
    // fetlock tuft
    ops.push(add(Cone(ankle - f * 0.2, ankle - f * 0.6 + v(0.0, 0.0, -0.5), fp(0.4, 0.5), rf(0.22)), 0.1));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 2141;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(0.1);
    let zs = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let pose = Pose {
        scale: 0.92,
        pelvis: v(0.0, 0.8, zs(13.6)),
        pelvis_rot: v(-2.0, 0.0, -12.0),
        chest_rot: v(6.0, -6.0, 16.0),
        head_rot: v(-10.0, 6.0, -12.0),
        span_mul: 0.84,
        head_scale: 1.0,
        arm_mul: 1.0,
        ankle: Sides(v(-1.2, 0.8, zs(1.2)), v(1.2, 0.8, zs(1.2))),
        hand: Sides(v(-5.6, 1.4, zs(27.6)), v(6.4, -4.6, zs(15.4))),
        elbow_pole: Sides(v(-1.0, 0.3, -0.4), v(0.8, 0.8, -0.6)),
        ..Pose::default()
    };
    let js = Pose::solve(&pose);
    let (s, rc) = (js.s, js.rc);
    let mut ops = torso(&js, -0.6, 0.86);
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, 1.0, false));
    }
    let (hb, hd) = head(cfg, &js, false, false, 0.86, false);
    let ps = |q: V3| js.on_head(q);
    ops.extend(hb);

    // deer legs below the hem: the right hoof planted, the left raised on its tip behind it
    hoof(cfg, &mut ops, v(-1.3, -2.3, zs(2.2)), v(-1.5, -3.2, zs(0.4)), v(-0.2, -1.0, 0.0));
    hoof(cfg, &mut ops, v(1.5, -1.2, zs(2.7)), v(2.0, -1.5, zs(0.4)), v(0.35, -1.0, 0.0));
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(30.0)), h1);
    f.apply_ops(&ops);
    f.apply_each(&hd);
    let (pel, chest) = (js.pelvis, js.chest);
    let (fwd_c, up_c, sd_c) = (rc * v(0.0, -1.0, 0.0), rc * UP, rc * v(1.0, 0.0, 0.0));

    // skirt: deep folds twisting round her with the turn, the front hem lifted, the back trailing
    let nf = 24;
    let mut hem_pts = Vec::new();
    for j in 0..nf {
        let a = TAU * (j as f64 + 0.25 * (j as f64 * 2.3).sin()) / nf as f64;
        let d = v(a.cos(), a.sin(), 0.0);
        // the hem swings round ahead of the waist
        let tw = a + 0.45;
        let dt = v(tw.cos(), tw.sin(), 0.0);
        let top = pel + up_c * 1.2 + d.zip(v(2.0, 1.6, 0.0), |a, b| a * b);
        let mid = v(pel[0] + (d[0] + dt[0]) * 1.4, pel[1] + (d[1] + dt[1]) * 1.25, pel[2] - 5.0);
        // 1 straight in front
        let front = 0.0_f64.max(-dt[1]);
        let lift = 3.4 * front.powf(1.3);
        // the back trails wider
        let rr = 4.6 + 0.5 * (j as f64 * 1.9).sin() + 1.0 * 0.0_f64.max(dt[1]);
        let bot = v(pel[0] + dt[0] * rr, pel[1] + dt[1] * rr * 0.9 + 0.3, zs(0.25 + lift));
        f.add(Tube::new(&[top, mid, bot], &[0.65, 0.75, 0.95 + 0.15 * (j as f64 * 1.7).sin()], false), 0.5);
        hem_pts.push(bot);
    }
    // rolled hem from fold to fold
    for j in 0..nf {
        let (a, b) = (hem_pts[j], hem_pts[(j + 1) % nf]);
        f.add(Tube::new(&[a, (a + b) / 2.0, b], &[0.5, 0.45, 0.5], false), 0.25);
    }
    // bodice, sloping shoulders, lacing down the front
    f.add(Ellipsoid(chest + up_c * 0.1, v(2.85, 2.05, 2.9) * s, rc), 0.6);
    f.add(Ellipsoid(chest + up_c * 2.0, v(3.5, 1.7, 1.0) * s, rc), 0.8);
    let lace_top = f.surface_point(chest + up_c * 1.3, fwd_c, 40.0);
    let lace_bot = f.surface_point(chest - up_c * 2.0, fwd_c, 40.0);
    if let (Some(lace_top), Some(lace_bot)) = (lace_top, lace_bot) {
        // the lacing seam
        f.sub(rod(lace_top, lace_bot, 0.12), 0.04);
        // crossed laces
        for t in linspace(0.1, 0.9, 5) {
            let q = lace_top.lerp(lace_bot, t);
            for sx in [-1.0, 1.0] {
                f.add(rod(q - sd_c * 0.45 + up_c * 0.2 * sx, q + sd_c * 0.45 - up_c * 0.2 * sx, rf(0.22)), 0.04);
            }
        }
    }
    // girdle cord at the waist, its end hanging down the front of the skirt
    let wc = chest - up_c * 2.3;
    f.add(Ring(wc, up_c.unit(), 2.15 * s, fp(0.22, 0.4)), 0.08);
    let knot = f.surface_point(wc, (fwd_c - sd_c * 0.4).unit(), 40.0);
    if let Some(knot) = knot {
        f.add(Sphere(knot, fp(0.4, 0.5)), 0.08);
        let hang = [knot, knot + fwd_c * 0.5 - up_c * 2.5, knot + fwd_c * 0.9 + v(0.3, 0.0, -5.2)];
        f.add(even(&hang, fp(0.22, 0.42)), 0.15);
        // tassel
        f.add(Ellipsoid(hang[hang.len() - 1] - v(0.0, 0.0, 0.5), v(0.35, 0.35, 0.65), M3::ID), 0.1);
    }

    // sleeves: long and fitted, ending in bell cuffs; slender hands with long pointed nails
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (js.sh[sx], js.elbow[sx], js.wrist[sx]);
        let ax = (wr - el).unit();
        f.add(Cone(sh, el, 0.95, 0.85), 0.3);
        f.add(Cone(el, wr - ax * 0.5, 0.85, 0.75), 0.25);
        // bell cuff
        f.add(Cone(wr - ax * 1.4, wr - ax * 0.05, 0.8, 1.15), 0.15);
        // its open mouth
        f.sub(Cone(wr - ax * 0.6, wr + ax * 0.15, 0.3, 0.5), 0.1);
        let mut ho = Vec::<Op>::new();
        // raised over her head, fingers loosely open
        if sx == -1.0 {
            ho.extend(hand(cfg, wr, (ax + v(0.3, 0.0, 0.2)).unit(), v(0.4, 0.1, -1.0), 0.82, 12.0, 28.0, 0.75));
        } else {
            // held out, palm up, beckoning with crooked fingers
            ho.extend(hand(cfg, wr, (ax + v(0.0, 0.0, 0.1)).unit(), UP, 0.82, 14.0, 42.0, 0.8));
        }
        f.apply_each(&ho);
    }

    // face: a half smile; a slim circlet; long loose hair swinging out with the turn
    let (rh, hs) = (js.rh, js.hs);
    let (fwd_h, up_h, sd_h) = (rh * v(0.0, -1.0, 0.0), rh * UP, rh * v(1.0, 0.0, 0.0));
    // the corner of the smile
    f.sub(Sphere(ps(v(0.55, -2.2, -1.38)), 0.12 * hs), 0.05);
    // hair over the crown
    f.add(Ellipsoid(ps(v(0.0, 0.5, 0.6)), v(2.1, 2.3, 2.05) * hs, rh), 0.3);
    // centre parting and strands swept back from it
    for j in 0..7 {
        let a = -0.9 + 1.8 * j as f64 / 6.0;
        let p0 = ps(v(0.0, -1.6, 1.65));
        let p1 = ps(v(a * 1.9, 0.3, 1.6 - 0.4 * a.abs()));
        // the centre parting stays bare
        if j != 3 {
            f.add(even(&[p0 + sd_h * a * 0.2, (p0 + p1) / 2.0 + up_h * 0.35 * hs, p1], 0.22 * hs), 0.1);
        }
    }
    // circlet
    f.add(Ring(ps(v(0.0, 0.0, 0.95)), (rh * v(0.0, 0.28, 1.0)).unit(), 2.12 * hs, fp(0.3, 0.4)), 0.05);
    let gem = f.surface_point(ps(v(0.0, -1.0, 0.9)), fwd_h, 40.0);
    if let Some(gem) = gem {
        f.add(Ellipsoid(gem, v(0.32, 0.2, 0.38), rh), 0.05);
    }
    // long locks fanning out behind her like a bell as she turns
    for j in 0..15 {
        // round the back of the head, from her left to her right
        let a = (-10.0 + 160.0 * j as f64 / 14.0).to_radians();
        // outward in plan: +x her left, +y behind her
        let u = v(a.cos(), a.sin(), 0.0);
        let root = js.head + u * 1.6 * hs + v(0.0, 0.5, -0.6) * hs;
        let ln = 7.2 + rng.uniform(-0.8, 0.8);
        // flying out further on her left, the way she turns
        let fly = 0.5 + 0.9 * (1.0 + a.cos()) / 2.0;
        let mid = root + u * fly * 0.9 - up_c * ln * 0.45 + v(0.4, 0.2, 0.0) + u * 0.25 * (3.0 * a).sin();
        let end = root + u * fly * 1.8 - up_c * ln + v(0.9, 0.5, 0.0);
        f.add(Tube::new(&[root, mid, end], &[fp(0.55, 0.62), fp(0.48, 0.58), fp(0.42, 0.5)], false), 0.32);
    }
    // FDM: the whole figure grows 0.12 mm
    let fat = fp(0.0, 0.12);
    f.map(|_, d| d - fat);
    f.floor(h - 0.6);
    f.within(r_top - 0.25);
    let head_top = js.crown[2] - h;
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);

    // the moor: heather, the shieling fire, the hunter's bonnet and dirk, hoofprints in peat
    let mut gops = Vec::new();
    let sn = Noise3::new(0.9, SEED + 5);
    let crag = move |p: V3| 0.2 * sn.at(p);
    // peat patch with a trail of cloven hoofprints coming in from the right
    gops.push(add(Displace(Ellipsoid(v(6.6, -3.6, h + 0.05), v(3.6, 4.6, 0.55), M3::ID), crag.clone(), 0.25), 0.5));
    for (x, y, a) in [(8.4, 0.2, 200), (6.0, -2.8, 205), (8.0, -6.2, 195), (5.4, -7.6, 210)] {
        let m = rot(0.0, 0.0, a as f64);
        let c = v(x, y, h + 0.6);
        for sx in [-1.0, 1.0] {
            gops.push(sub(Ellipsoid(c + m * v(sx * 0.4, 0.0, 0.0), v(0.32, 0.7, 0.35), m), 0.06));
        }
    }
    // the fire: a ring of stones, crossed peat-cut logs and flames
    let fc = v(-6.0, 5.4, h);
    for j in 0..8 {
        let a = TAU * j as f64 / 8.0 + rng.uniform(-0.15, 0.15);
        let q = fc + v(a.cos() * 2.6, a.sin() * 2.6, 0.35);
        gops.push(add(Displace(Ellipsoid(q, v(0.85, 0.75, 0.6), M3::ID), crag.clone(), 0.25), 0.15));
    }
    for a in [20, 80, 140] {
        let u = v((a as f64).to_radians().cos(), (a as f64).to_radians().sin(), 0.0);
        gops.push(add(Cone(fc - u * 1.8 + v(0.0, 0.0, 0.45), fc + u * 1.8 + v(0.0, 0.0, 0.8), 0.45, 0.42), 0.1));
    }
    // flame tongues licking up and twisting
    for j in 0..6 {
        let a = TAU * j as f64 / 6.0 + 0.3;
        let b = fc + v(a.cos() * 1.0, a.sin() * 1.0, 0.8);
        let hgt = if j % 2 != 0 { rng.uniform(2.6, 4.2) } else { rng.uniform(1.8, 2.8) };
        let tip = fc + v((a + 0.8).cos() * 0.3, (a + 0.8).sin() * 0.3, 0.8 + hgt);
        let mid = (b + tip) / 2.0 + v((a + 1.6).cos() * 0.4, (a + 1.6).sin() * 0.4, 0.0);
        gops.push(add(Tube::new(&[b, mid, tip], &[0.6, fp(0.5, 0.6), fp(rf(0.18), 0.45)], false), 0.3));
    }
    // heather tufts: low rounded mounds covered in little bell flowers
    for (x, y, ns) in [(-8.4, -3.6, 16), (-3.6, -8.6, 14), (2.0, 8.8, 15), (8.8, 5.4, 13), (-9.4, 1.4, 12), (0.6, -9.6, 10)] {
        let c = v(x, y, h + 0.2);
        gops.push(add(Displace(Ellipsoid(c, v(1.6, 1.4, 1.0), M3::ID), crag.clone(), 0.25), 0.3));
        for i in 0..ns {
            let a = TAU * i as f64 / ns as f64 * 2.618 + rng.uniform(-0.2, 0.2);
            let el = rng.uniform(15.0, 80.0).to_radians();
            let u = v(a.cos() * el.cos() * 1.6, a.sin() * el.cos() * 1.4, el.sin() * 1.0);
            gops.push(add(Sphere(c + u * 1.02, fp(0.34, 0.5)), 0.08));
        }
    }
    // the hunter's dropped bonnet: a flat round blue bonnet with a toorie on top, a band round its edge
    let bc = v(5.2, 6.4, h + 0.6);
    let mb = rot(12.0, -6.0, 0.0);
    gops.push(add(Ellipsoid(bc, v(2.3, 2.3, 0.55), mb), 0.15));
    // band
    gops.push(add(Ring(bc - mb * v(0.0, 0.0, 0.35), (mb * UP).unit(), 1.65, 0.4), 0.15));
    // toorie
    gops.push(add(Sphere(bc + mb * v(0.0, 0.0, 0.75), 0.6), 0.12));
    // his dirk lying in the heather: blade with a fuller, hilt with a ridged grip and a round pommel
    let dk = v(-2.6, -8.4, h + 0.35);
    let md = rot(0.0, 0.0, 18.0);
    let ux = md * v(1.0, 0.0, 0.0);
    gops.push(add(Cuboid(dk + ux * 1.8, v(2.4, 0.45, fp(0.3, 0.36)), 0.1, md), 0.04));
    // point
    gops.push(add(Cone(dk + ux * 4.2, dk + ux * 5.0, 0.4, rf(0.1)), 0.04));
    // fuller
    gops.push(sub(Cuboid(dk + ux * 1.6 + v(0.0, 0.0, 0.3), v(1.9, 0.08, 0.1), 0.0, md), 0.02));
    // guard
    gops.push(add(Cuboid(dk - ux * 0.75, v(0.18, 0.75, 0.35), 0.08, md), 0.04));
    // grip
    gops.push(add(Cone(dk - ux * 0.9, dk - ux * 2.6, 0.48, 0.42), 0.04));
    for t in [1.2, 1.6, 2.0, 2.4] {
        gops.push(sub(Ring(dk - ux * t, ux.unit(), 0.5, 0.06), 0.02));
    }
    // pommel
    gops.push(add(Sphere(dk - ux * 2.95, 0.58), 0.06));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(h - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    figure(Manifold::batch_union(&[base, ground.to_solid()?, m_fig]), &[("head_top", head_top)])
}

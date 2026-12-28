//! Baba Yaga, Medium, 25 mm base: the bony-legged witch of Slavic folklore, a hideous old woman who lives
//! deep in the forest in a hut that stands on chicken legs, behind a fence of bones topped with skulls whose eye
//! sockets glow. She flies through the woods standing in a great wooden mortar, rowing the air with its pestle
//! and sweeping away her tracks behind her with a broom. Here her mortar lurches up to the gate of the bone
//! fence: she leans out over its rim, hunched and grinning with her iron teeth, the pestle swung up over her
//! head in her right fist, the broom trailing from her left and brushing out the trail behind her.
use crate::bases::{Style, base_dims, textured_base};
use crate::figure;
use crate::geom::{M3, UP, V3, rot, v};
use crate::kits::common::largest;
use crate::kits::pose::{Pose, Sides, arm, fist, head, torso};
use crate::kits::undead::{even, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube, add, rod, sub};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

/// Hollowed-log mortar body: a tapered solid cylinder of height h from radius rb at its foot to rt at
/// its mouth, standing at c along M's local Z.
fn mortar(c: V3, m: M3, h: f64, rb: f64, rt: f64) -> impl Prim {
    let tan = (rt - rb) / h;
    let cs = 1.0 / (1.0 + tan * tan).sqrt();
    let fns = move |p: V3| {
        let V3([x, y, z]) = m.inv(p - c);
        let ds = ((x * x + y * y).sqrt() - (rb + tan * z)) * cs;
        let dc = (-z).max(z - h);
        (ds.max(0.0).powi(2) + dc.max(0.0).powi(2)).sqrt() + ds.max(dc).min(0.0)
    };

    let r = rb.max(rt) + 0.5;
    let lo = c - v(r, r, 0.5) - V3::splat(0.0);
    let hi = c + v(r, r, h + 1.0);
    Func(fns.clone(), lo - V3::splat(1.0), hi + V3::splat(1.0))
}

/// Stem and a domed cap with a few raised spots.
fn toadstool(cfg: &Cfg, ops: &mut Vec<Op>, c: V3, hgt: f64, r: f64, lean: (f64, f64)) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let stem = v(lean.0, lean.1, hgt);
    let top = c + stem;
    ops.push(add(Cone(c, top, fp(0.42, 0.55), fp(0.32, 0.5)), 0.15));
    ops.push(add(Ellipsoid(top + UP * 0.15, v(r, r, r * 0.6), M3::ID), 0.1));
    ops.push(sub(Ellipsoid(top - UP * 0.35, v(r * 0.8, r * 0.8, r * 0.3), M3::ID), 0.05));
    ops.push(add(Cone(c + stem * 0.6, top + UP * 0.2, fp(0.36, 0.5), fp(0.36, 0.5)), 0.1)); // stem into the cap
    for j in 0..5 {
        let a = TAU * j as f64 / 5.0 + 0.4;
        let el = (35.0 + 25.0 * (j % 2) as f64).to_radians();
        let u = v(a.cos() * el.cos() * r, a.sin() * el.cos() * r, el.sin() * r * 0.6);
        ops.push(add(Sphere(top + UP * 0.15 + u * 0.98, cfg.r_feature(0.16)), 0.04));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1171;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(fp(0.095, 0.1));
    let zs = |z: f64| h + z;
    let g = h + 0.15;
    let mut rng = Rng::new(SEED);
    let nz = Arc::new(Noise3::new(0.7, SEED));

    // pose: waist-deep in the mortar, hunched over its rim
    let pose = Pose {
        scale: 0.9,
        pelvis: v(0.0, 0.9, zs(9.6)),
        pelvis_rot: v(10.0, 0.0, -6.0),
        chest_rot: v(24.0, 0.0, 10.0),
        head_rot: v(-20.0, 0.0, -10.0),
        span_mul: 0.86,
        head_scale: 1.12,
        ankle: Sides(v(-1.4, 0.9, zs(1.0)), v(1.4, 0.9, zs(1.0))),
        hand: Sides(v(-4.8, -0.6, zs(24.6)), v(5.0, 3.4, zs(13.8))),
        elbow_pole: Sides(v(-1.0, 0.2, -0.5), v(1.0, 0.4, -0.6)),
        ..Pose::default()
    };
    let js = Pose::solve(&pose);
    let (s, rc) = (js.s, js.rc);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(33.5)), h1);

    // the mortar: a hollowed log, wider at the mouth, tilted forward
    let mm = rot(7.0, -3.0, 0.0);
    let m0 = v(0.0, 0.7, g - 0.45);
    let (mh, mrb, mrt) = (10.6, 3.7, 4.75);
    let ax_m = mm * UP;
    // long vertical grain
    let grain = |p: V3| 0.05 * nz.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 0.35));
    f.add(Displace(mortar(m0, mm, mh, mrb, mrt), &grain, 0.06), 0.0);
    let mouth = m0 + ax_m * mh;
    // rolled lip
    f.add(Ring(mouth - ax_m * 0.15, ax_m.unit(), mrt - 0.05, fp(0.42, 0.5)), 0.15);
    // foot ring where the log was trimmed
    f.add(Ring(m0 + ax_m * 0.5, ax_m.unit(), mrb + 0.1, 0.5), 0.2);
    // grain grooves running up the sides
    for j in 0..14 {
        let a = TAU * (j as f64 + 0.3 * (j as f64 * 2.1).sin()) / 14.0;
        let u = mm * v(a.cos(), a.sin(), 0.0);
        let b = m0 + ax_m * 1.2 + u * (mrb + (mrt - mrb) * 1.2 / mh + 0.02);
        let t = m0 + ax_m * (mh - 0.9) + u * (mrb + (mrt - mrb) * (mh - 0.9) / mh + 0.02);
        f.sub(rod(b, t, fp(0.07, 0.1)), 0.03);
    }
    // a split down from the lip, on her right front
    let a = (-100.0_f64).to_radians();
    let u = mm * v(a.cos(), a.sin(), 0.0);
    let sp = [
        mouth + u * (mrt + 0.05),
        m0 + ax_m * 7.2 + u * (mrb + 0.85) + mm * v(0.3, 0.0, 0.0),
        m0 + ax_m * 4.6 + u * (mrb + 0.6) + mm * v(0.1, 0.0, 0.0),
    ];
    f.sub(Tube::new(&sp, &[0.3, 0.2, 0.08], false), 0.03);
    // a knot on her left front
    let a = (-35.0_f64).to_radians();
    let mut u = mm * v(a.cos(), a.sin(), 0.0);
    let kc = m0 + ax_m * 4.0 + u * (mrb + (mrt - mrb) * 4.0 / mh);
    f.add(Ellipsoid(kc, v(0.75, 0.75, 1.0), mm), 0.25);
    f.sub(Sphere(kc + u * 0.55, 0.38), 0.08);
    // the hollow round her
    f.sub(mortar(mouth - ax_m * 2.6, mm, 3.0, mrt - 0.95, mrt - 0.65), 0.15);

    // body
    let mut ops = torso(&js, 0.2, 0.85);
    // hump
    ops.push(add(Ellipsoid(js.chest + rc * v(0.0, 1.4, 1.6) * s, v(2.9, 1.9, 2.5) * s, rc), 1.1));
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, 1.08, false));
    }
    // her own face below
    let (hb, _) = head(cfg, &js, false, false, 0.82, false);
    let ps = |q: V3| js.on_head(q);
    ops.extend(hb);
    f.apply_ops(&ops);
    let (chest, up_c) = (js.chest, rc * UP);
    let (rhs, hs) = (js.rh, js.hs);
    let (up_h, fwd_h, sd_h) = (rhs * UP, rhs * v(0.0, -1.0, 0.0), rhs * v(1.0, 0.0, 0.0));

    // face: deep eyes, heavy brows, a hooked nose with a wart, sunken cheeks, an upturned chin,
    // and a wide grin of iron teeth
    // heavy brow
    f.add(Ellipsoid(ps(v(0.0, -1.95, 0.6)), v(1.35, 0.5, 0.42) * hs, rhs), 0.25);
    for sx in [-1.0, 1.0] {
        // deep sockets
        f.sub(Sphere(ps(v(sx * 0.62, -2.2, 0.05)), 0.4 * hs), 0.12);
        // small glinting eyes
        f.add(Sphere(ps(v(sx * 0.62, -1.98, 0.02)), 0.24 * hs), 0.03);
        // drooping lids
        f.add(Ellipsoid(ps(v(sx * 0.62, -2.06, 0.24)), v(0.38, 0.18, 0.12) * hs, rhs), 0.06);
        // scowling brow tufts
        f.add(Ellipsoid(ps(v(sx * 0.75, -2.1, 0.55)), v(0.5, 0.25, 0.18) * hs, rhs * rot(0.0, -sx * 20.0, 0.0)), 0.08);
        // sunken cheeks
        f.sub(Sphere(ps(v(sx * 1.25, -1.7, -0.95)), 0.46 * hs), 0.18);
        // cheekbones
        f.add(Ellipsoid(ps(v(sx * 1.0, -1.75, -0.35)), v(0.45, 0.4, 0.3) * hs, rhs), 0.12);
    }
    let nose = spline(&[ps(v(0.0, -2.25, -0.05)), ps(v(0.0, -2.95, -0.6)), ps(v(0.0, -3.2, -1.15)), ps(v(0.0, -2.95, -1.55))], 3);
    // long hooked nose
    f.add(taper(&nose, 0.36 * hs, rf(0.2)), 0.15);
    for sx in [-1.0, 1.0] {
        // nostril wings
        f.add(Sphere(ps(v(sx * 0.3, -2.55, -0.95)), 0.2 * hs), 0.1);
    }
    // the wart
    f.add(Sphere(ps(v(0.28, -3.0, -0.6)), rf(0.17 * hs)), 0.04);
    // thin upper lip
    f.add(Ellipsoid(ps(v(0.0, -2.15, -1.7)), v(0.95, 0.25, 0.16) * hs, rhs), 0.08);
    // the wide grin
    f.sub(Ellipsoid(ps(v(0.0, -2.35, -1.95)), v(0.85, 0.45, 0.2) * hs, rhs), 0.06);
    // iron teeth along the upper and lower gums
    for j in 0..5 {
        let x = (-0.56 + 0.28 * j as f64) * hs;
        f.add(Ellipsoid(ps(v(x / hs, -2.25, -1.88)), v(fp(0.12, 0.2), 0.1, fp(0.14, 0.2)) * hs, rhs), 0.02);
        if j % 2 == 0 {
            f.add(Ellipsoid(ps(v(x / hs * 0.9, -2.25, -2.06)), v(fp(0.12, 0.2), 0.1, fp(0.13, 0.2)) * hs, rhs), 0.02);
        }
    }
    // lower lip
    f.add(Ellipsoid(ps(v(0.0, -2.1, -2.25)), v(0.8, 0.25, 0.14) * hs, rhs), 0.06);
    let chin = spline(&[ps(v(0.0, -1.9, -2.3)), ps(v(0.0, -2.4, -2.55)), ps(v(0.0, -2.85, -2.3))], 3);
    // chin jutting up toward the nose
    f.add(taper(&chin, 0.6 * hs, fp(0.28, 0.34) * hs), 0.2);
    // wrinkle folds from nose to mouth
    for sx in [-1.0, 1.0] {
        f.add(
            even(
                &[ps(v(sx * 0.45, -2.35, -0.95)), ps(v(sx * 0.85, -2.2, -1.5)), ps(v(sx * 0.9, -2.0, -2.05))],
                fp(0.11, 0.16) * hs,
            ),
            0.06,
        );
    }

    // kerchief over the head, framing the face, knotted under the chin
    let cloth = |p: V3| 0.05 * nz.at(p * 2.2);
    f.add(Displace(Ellipsoid(ps(v(0.0, 0.5, 0.45)), v(2.25, 2.55, 2.3) * hs, rhs), &cloth, 0.07), 0.3);
    for sx in [-1.0, 1.0] {
        // sides
        f.add(Ellipsoid(ps(v(sx * 1.8, -0.7, -0.9)), v(0.5, 1.45, 1.75) * hs, rhs), 0.4);
    }
    // folded front edge
    f.add(Ring(ps(v(0.0, -0.95, -0.25)), (fwd_h + up_h * 0.15).unit(), 2.15 * hs, fp(0.22, 0.3)), 0.1);
    // creases drawn back over the crown to the knot of the triangle
    for a in [-60.0_f64, -30.0, 0.0, 30.0, 60.0] {
        let (ca, sa) = (a.to_radians().cos(), a.to_radians().sin());
        let cr = [ps(v(sa * 2.1, -0.8, ca * 2.05 - 0.15)), ps(v(sa * 2.3, 0.7, ca * 2.25)), ps(v(sa * 1.6, 2.6, ca * 1.4 - 0.6))];
        f.add(Tube::new(&cr, &[fp(0.18, 0.28), fp(0.22, 0.3), fp(0.18, 0.28)], false), 0.15);
    }
    // the point down the back
    f.add(Cone(ps(v(0.0, 2.4, -0.2)), ps(v(0.0, 3.1, -2.4)), 0.75 * hs, 0.3 * hs), 0.3);
    let knot = ps(v(0.2, -1.05, -3.0));
    f.add(Sphere(knot, 0.55 * hs), 0.15);
    // the two ends of the knot under the chin
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(knot + sd_h * sx * 0.55 * hs - up_h * 0.2 * hs, v(0.5, 0.25, 0.32) * hs, rhs), 0.1);
        let tail = [
            knot + sd_h * sx * 0.35 * hs,
            knot + sd_h * sx * 0.75 * hs - up_h * 0.9 * hs + fwd_h * 0.2,
            knot + sd_h * sx * 0.9 * hs - up_h * 1.8 * hs + fwd_h * 0.15,
        ];
        f.add(Tube::new(&tail, &[fp(0.3, 0.36), fp(0.28, 0.34), fp(0.22, 0.32)], false), 0.12);
    }
    // lank wisps of hair escaping over the brow
    for (sx, j) in [(-1.0, 0), (-1.0, 1), (1.0, 0), (1.0, 1)] {
        let r0 = ps(v(sx * (0.75 + 0.45 * j as f64), -1.85, 0.95 - 0.1 * j as f64));
        let w = spline(
            &[
                r0,
                r0 + fwd_h * 0.35 - up_h * 0.35 + sd_h * sx * 0.2,
                r0 + fwd_h * 0.3 - up_h * (1.1 + 0.3 * j as f64) + sd_h * sx * 0.45,
            ],
            3,
        );
        f.add(taper(&w, fp(0.16, 0.26), rf(fp(0.1, 0.22))), 0.05);
    }

    // shawl over the shoulders, a knotted fringe, beads on the breast
    f.add(Displace(Ellipsoid(chest + up_c * 1.7, v(4.0, 2.7, 1.7) * s, rc), |p: V3| 0.08 * nz.at(p), 0.1), 0.6);
    for sx in [-1.0, 1.0] {
        let (sh, el) = (js.sh[sx], js.elbow[sx]);
        f.add(Cone(sh, sh + (el - sh) * 0.55, 1.3 * s, 1.05 * s), 0.3);
    }
    let mut fringe = Vec::new();
    // the shawl falls to a point down the back, shorter at the sides and front
    for j in 0..14 {
        let a = TAU * j as f64 / 14.0 + 0.1;
        let d = rc * v(a.cos(), a.sin(), 0.0);
        let back = 0.0_f64.max(a.sin());
        let top = js.neck + d * 1.3 * s;
        let bot = chest + d * 3.1 * s - up_c * (0.8 + 2.6 * back.powf(1.5) + rng.uniform(0.0, 0.4));
        f.add(Displace(Cone(top, bot, 0.72, 0.52), |p: V3| 0.06 * nz.at(p), 0.08), 0.5);
        fringe.push(bot);
    }
    for q in fringe.iter().copied() {
        let side = up_c.cross(q - chest).unit();
        for t in [-0.25, 0.25] {
            f.add(Cone(q + side * t - up_c * 0.2, q + side * t - up_c * 0.95, rf(fp(0.15, 0.25)), rf(fp(0.12, 0.22))), 0.05);
        }
        f.add(Sphere(q - up_c * 0.22, rf(fp(0.22, 0.3))), 0.05);
    }
    let mut beads = Vec::new();
    // a string of beads hanging on the breast, between the shawl's front edges
    for j in 0..11 {
        let t = j as f64 / 10.0;
        let a = (-150.0 + 120.0 * t).to_radians();
        let q0 = js.neck + rc * (v(a.cos() * 1.7, a.sin() * 1.2, 0.0) * s) - up_c * (1.4 * (PI * t).sin() + 0.5);
        if let Some(q) = f.surface_point(chest + up_c * 0.6, (q0 - (chest + up_c * 0.6)).unit(), 40.0) {
            beads.push(q);
            f.add(Sphere(q, rf(fp(0.26, 0.32))), 0.04);
        }
    }

    // right hand: the pestle swung up over her head
    let (hr, hl) = (js.hand[-1.0], js.hand[1.0]);
    let pa = v(-0.3, 0.55, 0.8).unit();
    let (b, d) = fist(cfg, hr, pa, v(-1.0, 0.2, 0.2), 0.92);
    f.apply_each(&b);
    f.apply_each(&d);
    f.add(Cone(js.wrist[-1.0], hr, 0.55, 0.55), 0.2);
    // handle
    f.add(Cone(hr - pa * 2.0, hr + pa * 2.4, cfg.r_haft(0.48), cfg.r_haft(0.5)), 0.05);
    // rounded butt
    f.add(Sphere(hr - pa * 2.0, cfg.r_haft(0.6)), 0.08);
    f.add(Displace(Cone(hr + pa * 2.4, hr + pa * 5.6, cfg.r_haft(0.52), 1.1), |p: V3| 0.05 * nz.at(p * 3.0), 0.06), 0.3);
    // the worn grinding end
    f.add(Ellipsoid(hr + pa * 5.8, V3::splat(1.2), M3::ID), 0.25);

    // left hand: the broom trailing behind, sweeping the trail
    let root = v(6.3, 6.6, zs(4.0));
    let ba = (hl - root).unit();
    let (b, d) = fist(cfg, hl, ba, v(1.0, -0.2, 0.3), 0.92);
    f.apply_each(&b);
    f.apply_each(&d);
    f.add(Cone(js.wrist[1.0], hl, 0.55, 0.55), 0.2);
    let top = hl + ba * 1.9;
    // a crooked handle
    let hp = spline(&[top, hl, (hl + root) / 2.0 + v(0.25, -0.15, 0.1), root], 4);
    f.add(even(&hp, cfg.r_haft(0.45)), 0.05);
    f.add(Sphere(top, cfg.r_haft(0.5)), 0.05);
    // two withy bindings
    for t in [0.4, 1.2] {
        f.add(Ring(root - ba * t, ba.unit(), fp(0.75, 0.85), fp(0.2, 0.3)), 0.05);
    }
    f.add(Ellipsoid(root - ba * 1.6, v(1.25, 1.25, 1.8), M3([ba.cross(UP).unit(), ba.cross(ba.cross(UP)).unit(), ba])), 0.3);
    // birch twigs splaying out over the ground, in two layers
    for j in 0..22 {
        let a = TAU * j as f64 / 11.0 + rng.uniform(-0.15, 0.15) + (if j >= 11 { 0.3 } else { 0.0 });
        let side = ba.cross(UP).unit();
        let upv = side.cross(ba).unit();
        let spread = side * a.cos() * 1.4 + upv * a.sin() * 0.5;
        let far = if j >= 11 { 0.5 } else { 0.0 };
        let p0 = root - ba * (1.0 + far) + spread * 0.45;
        let p2 = v(root[0] + 1.0 + spread[0] * (1.6 + far), root[1] + 2.0 + spread[1] * 1.6 + rng.uniform(-0.3, 0.3), g + 0.15);
        let p1 = (p0 + p2) / 2.0 + v(0.0, 0.0, 0.4);
        let tw = spline(&[p0, p1, p2], 3);
        f.add(taper(&tw, fp(0.36, 0.5), rf(fp(0.24, 0.44))), 0.08);
    }
    // swept dust where the twigs drag
    for j in 0..4 {
        let q = v(root[0] + 1.0 + (j as f64 - 1.5) * 1.0, root[1] + 2.4 + 0.3 * (j % 2) as f64, g);
        f.add(Ellipsoid(q, v(0.8, 0.5, 0.3), M3::ID), 0.2);
    }
    // FDM: the whole figure grows 0.1 mm
    let grown = cfg.pick(0.0, 0.1);
    f.map(|_, d| d - grown);
    let head_top = ps(v(0.0, 0.5, 2.6))[2].max((hr + pa * 5.8)[2] + 1.2) - h;
    f.floor(h - 0.6);
    f.within(r_top - 0.3);
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);

    // the base: bone fence post with a skull, toadstools, chicken-leg footprints in mud
    let mut gops = Vec::new();
    let near = nz.clone();
    let crag = move |p: V3| 0.15 * near.at(p * 1.3);
    // the post: a long bone lashed to a stake, a skull on top facing out toward the approach
    let pc = v(-7.6, -3.4, g - 0.3);
    let pt = pc + v(0.15, 0.1, 7.6);
    // heaped earth
    gops.push(add(Displace(Ellipsoid(pc + v(0.0, 0.0, 0.2), v(1.7, 1.6, 0.6), M3::ID), crag.clone(), 0.2), 0.4));
    // stake
    gops.push(add(
        Displace(Cone(pc, pt, 0.95, 0.75), move |p: V3| 0.08 * nz.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 0.5)), 0.1),
        0.1,
    ));
    // rope lashings
    for zz in [2.0, 5.4] {
        let q = pc + (pt - pc) * (zz / 7.6);
        gops.push(add(Ring(q, (pt - pc).unit(), 0.95, fp(0.2, 0.3)), 0.05));
        gops.push(add(Ring(q + v(0.0, 0.0, 0.45), (pt - pc).unit(), 0.92, fp(0.2, 0.3)), 0.05));
    }
    // the lashed thigh bone
    let (fb, ft) = (pc + v(0.9, -0.55, 1.2), pc + v(1.05, -0.45, 6.4));
    gops.push(add(Cone(fb, ft, 0.42, 0.42), 0.05));
    for (e, sgn) in [(fb, -1.0), (ft, 1.0)] {
        gops.push(add(Sphere(e + v(0.18, 0.0, 0.0), 0.55), 0.1));
        gops.push(add(Sphere(e + v(-0.25, 0.0, sgn * 0.15), 0.48), 0.1));
    }
    let sk = pt + v(0.0, 0.0, 1.4);
    // the skull turned out to face the approach (-Y, toward her right)
    let ms = rot(-6.0, 0.0, -35.0);
    let sks = |q: V3| sk + ms * q;
    // cranium
    gops.push(add(Ellipsoid(sks(v(0.0, 0.25, 0.25)), v(1.25, 1.45, 1.2), ms), 0.0));
    // face
    gops.push(add(Ellipsoid(sks(v(0.0, -0.75, -0.55)), v(0.95, 0.7, 0.75), ms), 0.35));
    // upper jaw
    gops.push(add(Ellipsoid(sks(v(0.0, -0.85, -1.15)), v(0.7, 0.5, 0.35), ms), 0.2));
    for sx in [-1.0, 1.0] {
        // cheekbones
        gops.push(add(Sphere(sks(v(sx * 0.8, -0.85, -0.55)), 0.4), 0.15));
        // the glowing sockets
        gops.push(sub(Sphere(sks(v(sx * 0.45, -1.4, -0.15)), 0.42), 0.08));
    }
    // nasal opening
    gops.push(sub(Cone(sks(v(0.0, -1.45, -0.55)), sks(v(0.0, -1.35, -0.95)), 0.2, 0.12), 0.04));
    // teeth
    for j in 0..6 {
        let x = -0.5 + 0.2 * j as f64;
        gops.push(sub(Cuboid(sks(v(x + 0.1, -1.35, -1.25)), v(0.03, 0.3, 0.18), 0.0, ms), 0.02));
    }
    // skull spiked on the stake
    gops.push(add(Cone(pt - v(0.0, 0.0, 0.3), sks(v(0.0, 0.1, -0.6)), 0.6, 0.5), 0.15));
    // toadstools at the foot of the post
    for (x, y, hg, r, ln) in
        [(-9.0, -0.4, 2.2, 1.1, (0.2, 0.1)), (-7.8, 0.9, 1.4, 0.8, (-0.1, 0.25)), (-5.6, -6.2, 1.6, 0.85, (0.3, -0.1))]
    {
        toadstool(cfg, &mut gops, v(x, y, g - 0.2), hg, r, ln);
    }
    // a mud patch with two of the hut's three-toed chicken footprints, walking off toward her left front
    let mc = v(5.0, -6.4, g - 0.1);
    gops.push(add(Displace(Ellipsoid(mc, v(4.4, 3.4, 0.5), M3::ID), crag.clone(), 0.2), 0.5));
    for (x, y, yaw) in [(3.2, -7.4, 20), (6.6, -5.0, 35)] {
        let mf = rot(0.0, 0.0, yaw as f64);
        let c = v(x, y, g + 0.4);
        // the pad
        gops.push(sub(Sphere(c, 0.55), 0.1));
        // three forward toes with claw tips
        for ta in [-32.0_f64, 0.0, 32.0] {
            let u = mf * v(ta.to_radians().sin(), -ta.to_radians().cos(), 0.0);
            let ln = if ta == 0.0 { 2.4 } else { 1.9 };
            gops.push(sub(Cone(c, c + u * ln, 0.32, 0.2), 0.06));
            gops.push(sub(Cone(c + u * ln, c + u * (ln + 0.5) - v(0.0, 0.0, 0.1), 0.18, 0.06), 0.03));
        }
        u = mf * v(0.0, 1.0, 0.0);
        // hind toe
        gops.push(sub(Cone(c, c + u * 1.0, 0.28, 0.16), 0.05));
    }
    // a few stones and grass tufts
    for (x, y, r) in [(-2.4, -9.6, 0.9), (9.4, 1.4, 1.1), (-9.6, 4.6, 0.8), (1.8, 9.8, 0.9)] {
        gops.push(add(Displace(Ellipsoid(v(x, y, g + 0.2), v(r, r * 0.85, r * 0.6), M3::ID), crag.clone(), 0.2), 0.15));
    }
    for (cx, cy) in [(-3.8, 8.6), (9.6, -2.6), (-1.0, -8.4)] {
        for _ in 0..7 {
            let (ang, r) = (rng.uniform(0.0, TAU), rng.uniform(0.0, 0.5));
            let p0 = v(cx + r * ang.cos(), cy + r * ang.sin(), g - 0.3);
            let lean = rng.uniform(15.0, 40.0).to_radians();
            let ln = rng.uniform(1.4, 2.2);
            let dv = v(ang.cos() * lean.sin(), ang.sin() * lean.sin(), lean.cos());
            gops.push(add(Cone(p0, p0 + dv * ln, rf(fp(0.26, 0.42)), rf(fp(0.14, 0.32))), 0.05));
        }
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    let by = fp(0.0, 0.08);
    ground.map(|_, d| d - by);
    ground.floor(h - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}

//! Blue Man of the Minch, Medium, 25 mm base: one of the blue men of the Minch (the storm kelpies) of Scottish
//! folklore, the blue-skinned, grey-bearded sea men of the strait between Lewis and the Shiant Isles in the Outer
//! Hebrides, who swim out to passing boats, call up storms and sink them, unless the skipper can answer the two
//! lines of verse their chief shouts to him with two of his own. Here one heaves up out of a swell to the waist,
//! seizing the bow of a foundering boat with one hand and calling down the storm with the other.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, modulo, v, M3, UP, V3};
use crate::kits::common::largest;
use crate::kits::pose::{arm, head, torso, Pose, Sides};
use crate::kits::talons::hand;
use crate::kits::undead::{even, relief, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, Cone, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::sync::Arc;

/// Open boat hull at c: a half-ellipsoid shell along a (bow at +a), open toward up, half-length l, half-beam b, depth d,
/// wall t; clinker steps (strakes) on the outside, a thwart across at u = 1.2.
#[allow(clippy::too_many_arguments)]
fn hull(c: V3, a: V3, up: V3, l: f64, b: f64, d: f64, t: f64, clinker: f64) -> impl Prim {
    let across = up.cross(a);
    let r = b.min(d);
    let shell = move |p: V3| {
        let q = p - c;
        let (u, s) = (q.dot(a), q.dot(across));
        let rise = (u / l).clamp(0.0, 1.0).powi(2);
        let wl = q.dot(up) - 0.35 * d * rise;
        let bu = b * (1.0 - 0.35 * rise);
        let mut outer = (v(u / l, s / bu, wl.min(0.0) / d).len() - 1.0) * r;
        if clinker > 0.0 {
            outer -= clinker * modulo(-wl / (d / 4.0), 1.0);
        }
        let inner = (v(u / (l - t), s / (bu - t).max(0.2), wl.min(0.0) / (d - t)).len() - 1.0) * (r - t);
        let thwart = ((u - 1.2).abs() - 0.5).max((wl + 0.45).abs() - 0.22).max(outer);
        outer.max(-inner).max(wl).min(thwart)
    };
    let m = V3::splat(l + d + 1.0);
    Func(shell, c - m, c + m)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1909;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(fp(0.105, 0.105));
    // mean sea level
    let w = h + 1.3;
    let zs = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let nz = Arc::new(Noise3::new(0.7, SEED));

    // the boat: bow rearing out of the water at his front left, stern under
    let bc = v(4.9, -3.3, w + 0.5);
    let ba = v(0.3, -0.55, 0.85).unit();
    let bup = (UP - ba * ba[2]).unit();
    let mut bv = bup.cross(ba);
    let (l_b, b_b, d_b) = (5.2, 2.4, 1.9);
    // bv points to the side nearest the figure
    if bv.dot(-bc) < 0.0 {
        bv = -bv;
    }
    let t_hull = fp(0.7, 1.05);
    let gu = 2.8;
    let grip = bc + ba * gu + bv * (b_b * (1.0 - 0.35 * (gu / l_b).powi(2)) - 0.25) + bup * (0.35 * d_b * (gu / l_b).powi(2));

    // pose
    let ss = 0.84;
    let js = Pose {
        scale: ss,
        pelvis: v(-0.6, 1.4, zs(3.4)),
        pelvis_rot: v(8.0, 0.0, 14.0),
        chest_rot: v(14.0, -8.0, 12.0),
        head_rot: v(-20.0, 6.0, -8.0),
        span_mul: 1.08,
        head_scale: 1.1,
        arm_mul: 1.04,
        ankle: Sides(v(-2.0, 1.4, zs(-3.0)), v(1.6, 1.4, zs(-3.0))),
        hand: Sides(v(-5.4, 1.0, zs(19.0)), grip + bup * 0.55 + bv * 0.35),
        elbow_pole: Sides(v(-1.0, 0.5, -0.3), v(1.0, 0.6, -0.4)),
        ..Pose::default()
    }
    .solve();
    let (s, rc) = (js.s, js.rc);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(24.0)), h1);
    let mut ops = torso(&js, -0.2, 1.08);
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, 0.98, true));
    }
    f.apply_ops(&ops);
    let (chest, pel) = (js.chest, js.pelvis);
    let (upc, fwd_c) = (rc * UP, rc * v(0.0, -1.0, 0.0));
    let pc = |q: V3| chest + rc * (q * s);

    // musculature: a groove between the pectorals, a few abdominal bands above the water
    f.sub(rod(pc(v(0.0, -2.35, 1.1)), pc(v(0.0, -2.3, -1.4)), rf(0.16)), 0.15);
    for z in [-2.2, -3.2] {
        f.sub(rod(pc(v(-1.4, -2.15, z)), pc(v(1.4, -2.15, z)), rf(0.12)), 0.15);
    }

    // head
    let (hb, hd) = head(cfg, &js, true, true, 1.08, false);
    f.apply_ops(&hb);
    f.apply_ops(&hd);
    let (rh, hs) = (js.rh, js.hs);
    let e = |q: V3, r: V3| Ellipsoid(js.on_head(q), r * hs, rh);
    let (up_h, fwd_h) = (rh * UP, rh * v(0.0, -1.0, 0.0));
    // heavy brow
    f.add(e(v(0.0, -2.0, 0.42), v(1.45, 0.45, 0.36)), 0.2);
    // broad nose
    f.add(Cone(js.on_head(v(0.0, -2.45, -0.3)), js.on_head(v(0.0, -2.7, -0.75)), 0.42 * hs, 0.4 * hs), 0.15);
    // mouth open, shouting the verse
    f.sub(e(v(0.0, -2.15, -1.55), v(0.6, 0.5, 0.4)), 0.1);
    // upper teeth
    f.add(rod(js.on_head(v(-0.45, -2.25, -1.3)), js.on_head(v(0.45, -2.25, -1.3)), rf(0.13 * hs)), 0.04);
    let mut hair = Vec::new();
    // long wet hair plastered back over the skull and down the back in clumps
    for j in 0..11 {
        let sa = -1.0 + 2.0 * j as f64 / 10.0;
        let r0 = js.on_head(v(sa * 1.25, -1.5, 1.75 - 0.5 * sa.abs()));
        let r1 = js.on_head(v(sa * 1.45, 0.4, 2.55 - 0.7 * sa * sa));
        let r2 = js.on_head(v(sa * 1.55, 2.25, 1.3 - 0.4 * sa * sa));
        let r3 = js.on_head(v(sa * 1.3, 2.6, -0.9));
        let r4 = pc(v(sa * 1.5 + rng.uniform(-0.2, 0.2), 2.45, 0.6));
        let r5 = pc(v(sa * 1.2 + rng.uniform(-0.3, 0.3), 2.35, -0.6 - rng.uniform(0.0, 1.0)));
        let qs = spline(&[r0, r1, r2, r3, r4, r5], 4);
        let rs = linspace(fp(0.4, 0.55), rf(fp(0.22, 0.5)), qs.len()).collect::<Vec<_>>();
        hair.push(add(Displace(Tube::new(&qs, &rs, false), relief(&nz, 0.04, V3::splat(3.0)), 0.05), 0.06));
    }
    f.apply_ops(&hair);
    let mut beard = Vec::new();
    // the long grey beard in wet, pointed clumps
    for j in 0..7 {
        let a = (-60.0 + 120.0 * j as f64 / 6.0).to_radians();
        let r0 = js.on_head(v(a.sin() * 1.35, -1.65 + 0.4 * a.sin().abs(), -1.0 - 0.6 * a.cos()));
        let ln = 4.2 - 1.6 * a.sin().abs() + rng.uniform(-0.3, 0.3);
        let r1 = r0 + fwd_h * 0.5 - up_h * 1.2 * hs;
        let r2 = v(r1[0] * 0.8 + chest[0] * 0.2, r1[1], r1[2]) + fwd_c * 0.7 - v(0.0, 0.0, ln * 0.55);
        let r3 = r2 - v(0.0, 0.0, ln * 0.45) + fwd_c * 0.2 + rng.normal3(0.0, 0.1);
        let qs = spline(&[r0, r1, r2, r3], 4);
        let rs = linspace(fp(0.62, 0.7), rf(fp(0.2, 0.5)), qs.len()).collect::<Vec<_>>();
        beard.push(add(Displace(Tube::new(&qs, &rs, false), relief(&nz, 0.04, V3::splat(3.3)), 0.05), 0.2));
    }
    f.apply_ops(&beard);
    // drooping moustache
    for sx in [-1.0, 1.0] {
        let qs = spline(
            &[js.on_head(v(sx * 0.15, -2.6, -1.0)), js.on_head(v(sx * 0.75, -2.5, -1.35)), js.on_head(v(sx * 1.05, -2.25, -2.3))],
            4,
        );
        f.add(taper(&qs, fp(0.3, 0.5), rf(fp(0.18, 0.45))), 0.1);
    }

    // hands: the right thrown up, open and spread; the left clamped over the gunwale
    let mut ho = hand(cfg, js.wrist[-1.0], js.hand[-1.0] - js.elbow[-1.0], v(0.3, -0.6, 0.4), 0.8, 18.0, 18.0, 0.25);
    ho.extend(hand(cfg, js.wrist[1.0], js.hand[1.0] - js.elbow[1.0], -bup, 0.82, 7.0, 72.0, 0.25));
    f.apply_each(&ho);

    // the storm answering: a twist of water spiralling up the raised forearm
    let (el, wr) = (js.elbow[-1.0], js.wrist[-1.0]);
    let ax = (wr - el).unit();
    let e1 = ax.cross(v(0.0, 0.3, 1.0)).unit();
    let e2 = ax.cross(e1);
    let ts = linspace(-0.25, 1.15, 26).collect::<Vec<_>>();
    let qs = ts
        .iter()
        .copied()
        .map(|t: f64| el + ax * ((wr - el).len() * t) + (e1 * (6.0 * t).cos() + e2 * (6.0 * t).sin()) * (0.78 * s - 0.08 * t))
        .collect::<Vec<_>>();
    f.add(taper(&qs, fp(0.26, 0.5), fp(0.34, 0.5)), 0.08);

    // kelp: ribbons of wrack slung over the left shoulder and down across the back
    for (dx, ln) in [(0.0, 1.0), (0.5, 0.85), (-0.45, 0.75)] {
        let sh = js.sh[1.0];
        let qs = spline(
            &[
                pc(v(2.4 + dx, -2.3, -0.6 * ln)),
                sh + upc * 1.2 * s + v(dx * 0.3, 0.0, 0.0),
                pc(v(1.2 + dx, 2.4, 0.6)),
                pc(v(-1.2 + dx, 2.5, -1.8 * ln)),
                pc(v(-2.4 + dx, 2.3, -3.6 * ln)),
            ],
            4,
        );
        let rib = even(&qs, fp(0.34, 0.52));
        f.add(Displace(rib, relief(&nz, 0.06, V3::splat(2.2)), 0.07), 0.1);
        // bladder floats on the wrack
        for t in [0.3, 0.7] {
            let i = (t * (qs.len() as f64 - 1.0)) as usize;
            f.add(Sphere(qs[i] + upc * 0.2, fp(0.42, 0.55)), 0.06);
        }
    }

    // skin: a faint wet sheen of noise
    let skin = Noise3::new(1.0, SEED + 1);
    f.ripple(0.3, |p| 0.03 * skin.at(p));
    let head_top = js.hand[-1.0][2] + 1.2 - h;
    f.floor(h - 0.6);
    f.within(r_top - 0.3);
    let m_fig = largest(f.to_solid()?);

    // the sea: a swell heaving up round him, chop over the base, a breaking crest at the back
    let mut gops = Vec::new();
    let chop = Arc::new(Noise3::new(1.1, SEED + 9));
    let sw_c = v(pel[0], pel[1], 0.0);
    // the swell reaches his waist
    let sw_top = pel[2] + 2.4 * s - w;
    let choppy = Arc::clone(&chop);
    let sea = move |p: V3| {
        let r2 = (p[0] - sw_c[0]).powi(2) + (p[1] - sw_c[1]).powi(2);
        let swell = sw_top * (-r2 / (2.0 * 3.8_f64.powi(2))).exp();
        let crest = 3.2 * (-((p[1] - 8.2 - 0.12 * p[0]) / 2.0).powi(2)).exp() * (0.75 + 0.25 * (p[0] * 0.45).cos());
        let top = w + swell + crest + 0.16 * choppy.at(v(p[0], p[1], p[2] * 0.3)) + 0.08 * (p[0] * 1.9 + p[1] * 1.3).sin();
        ((p[2] - top) * 0.45).max(h - 0.4 - p[2])
    };

    gops.push(add(Func(sea, v(-r_top, -r_top, h - 0.5), v(r_top, r_top, zs(9.5))), 0.0));
    // foam lip along the crest, curling forward
    for j in 0..13 {
        let x = -9.0 + 18.0 * j as f64 / 12.0;
        let yc = 8.2 + 0.12 * x;
        let zc = w + 3.2 * (0.75 + 0.25 * (x * 0.45).cos()) - 0.1;
        let c = v(x, yc - 0.9, zc);
        if c[0].hypot(c[1]) > (r_top - 1.2) {
            continue;
        }
        gops.push(add(Displace(Ellipsoid(c, v(1.0, 0.9, 0.55), M3::ID), relief(&chop, 0.12, V3::splat(3.0)), 0.15), 0.35));
    }
    // foam ring at his waist, and foam round the sinking hull
    let wz = w + sw_top - 0.35;
    gops.push(add(
        Displace(Ring(v(pel[0], pel[1] - 0.1, wz), UP, 2.7, fp(0.6, 0.7)), relief(&chop, 0.15, V3::splat(3.0)), 0.18),
        0.4,
    ));
    gops.push(add(
        Displace(Ring(v(bc[0], bc[1], w + 0.15), UP, 2.4, fp(0.45, 0.6)), relief(&chop, 0.12, V3::splat(3.0)), 0.15),
        0.3,
    ));
    // the boat
    gops.push(add(hull(bc, ba, bup, l_b, b_b, d_b, t_hull, fp(0.09, 0.0)), 0.0));
    let tip = bc + ba * l_b;
    // stem post
    gops.push(add(Cone(tip - ba * 0.9 - bup * 0.9, tip + ba * 0.25 + bup * 0.75, fp(0.4, 0.55), fp(0.32, 0.5)), 0.08));
    // the lost oar, floating at his front right
    let (o0, o1) = (v(-9.2, -1.4, w + 0.25), v(-4.0, -8.4, w + 0.25));
    let od = (o1 - o0).unit();
    gops.push(add(Cone(o0, o1, cfg.r_haft(fp(0.38, 0.55)), cfg.r_haft(fp(0.36, 0.55))), 0.05));
    let on = od.cross(UP).unit();
    gops.push(add(Ellipsoid(o1 + od * 1.6, v(fp(0.9, 1.0), 2.0, fp(0.3, 0.55)), M3([on, od, on.cross(od)])), 0.2));
    // a herring barrel floating on its side at the back right
    let kc = v(-6.6, 4.2, w + 0.6);
    let ka = v(1.0, 0.4, 0.15).unit();
    gops.push(add(Cone(kc - ka * 1.6, kc + ka * 1.6, 1.3, 1.3), 0.0));
    // bilge
    gops.push(add(Ellipsoid(kc, V3::splat(1.55), M3::ID), 0.4));
    for t in [-1.15_f64, -0.4, 0.4, 1.15] {
        // hoops
        gops.push(add(Ring(kc + ka * t, ka.unit(), 1.38 + 0.12 * (1.0 - t.abs()), rf(fp(0.16, 0.45))), 0.03));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(h - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}

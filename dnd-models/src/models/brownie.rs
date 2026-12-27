//! Brownie, Small, 25 mm base: the household spirit of Scottish folklore (the broonie, and the
//! bodach of the Highlands), a little shaggy brown man who comes out at night while the family sleeps to
//! churn the butter, thresh the corn and sweep the floor, asking nothing but a bowl of cream or porridge.
//! Offer him clothes as payment and he takes offence and leaves the house for ever. He is shown hunched over
//! a plunge churn, both hands on the dasher, grinning, with the forbidden gift of a folded coat and hood on
//! the floor behind him.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::{crust, largest};
use crate::kits::pose::{arm, fist, head, leg, torso, Pose, Sides};
use crate::kits::undead::even;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const CHURN_TOP: f64 = 6.4;
const CHURN: V3 = v(-3.4, -3.6, 0.0);
pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1171;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(0.07);
    let mut rng = Rng::new(SEED);
    let zs = |z: f64| h + z;
    let V3([dx, dy, _]) = CHURN;
    // dasher grip points: the upper hand (his left) above the lower (his right), both on the shaft
    let g_hi = v(dx + 0.15, dy + 0.1, zs(11.0));
    let g_lo = v(dx + 0.08, dy + 0.05, zs(9.0));
    let js = Pose {
        scale: 0.6,
        pelvis: v(0.2, 1.2, zs(7.4)),
        pelvis_rot: v(10.0, 0.0, -28.0),
        chest_rot: v(24.0, 0.0, -6.0),
        head_rot: v(-26.0, 0.0, 8.0),
        span_mul: 1.0,
        head_scale: 1.35,
        arm_mul: 1.12,
        leg_mul: 0.9,
        ankle: Sides(v(-1.8, 0.4, zs(0.9)), v(1.9, 2.6, zs(0.9))),
        toe: Sides(v(-0.5, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        knee_pole: Sides(v(-0.6, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        hand: Sides(g_lo + v(0.55, 0.0, 0.0), g_hi + v(0.55, 0.15, 0.0)),
        elbow_pole: Sides(v(-0.6, 0.4, -0.8), v(1.0, 0.6, -0.3)),
        ..Pose::default()
    }
    .solve();
    let s = js.s;
    let mut ops = torso(&js, 1.6, 0.95);
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, fp(0.92, 1.05), true));
        ops.extend(leg(&js, sx, 0.88));
    }
    let (hb, mut hd) = head(cfg, &js, false, false, 1.05, false);
    // no nose and nostril wings: the brownie's face has only nostril holes
    hd.remove(5);
    hd.drain(..2);

    ops.extend(hb);
    // ragged sack tunic: a flared skirt from the waist to mid-thigh
    let (pel, rp) = (js.pelvis, js.rp);
    let up_p = rp * UP;
    ops.push(add(Cone(pel + up_p * 2.2 * s, pel - up_p * 2.6 * s, 3.0 * s, 3.55 * s), 0.6));
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(17.0)), h1);
    f.apply_ops(&ops);
    f.apply_each(&hd);
    let (rh, hs) = (js.rh, js.hs);
    // face: flat nose pad with two nostril holes, wide grin, creased brow and cheeks, broad ears
    f.add(Ellipsoid(js.on_head(v(0.0, -2.3, -0.62)), v(0.6, 0.3, 0.38) * hs, rh), 0.2);
    for sx in [-1.0, 1.0] {
        // nostril holes
        f.sub(Sphere(js.on_head(v(sx * 0.22, -2.55, -0.72)), 0.14 * hs), 0.04);
    }
    let grin = linspace(-1.0, 1.0, 7)
        .map(|a: f64| js.on_head(v(a * 0.95, -2.2 + 0.25 * a.abs().powf(1.6), -1.45 + 0.35 * a.abs().powf(1.5))))
        .collect::<Vec<_>>();
    // wide grin
    f.sub(even(&grin, 0.1 * hs), 0.06);
    for sx in [-1.0, 1.0] {
        // apple cheeks
        f.add(Ellipsoid(js.on_head(v(sx * 0.95, -1.95, -1.0)), v(0.5, 0.35, 0.4) * hs, rh), 0.15);
        // crow's-feet creases
        for j in 0..3 {
            let a = js.on_head(v(sx * 1.15, -1.9, -0.05 + 0.18 * (j as f64 - 1.0)));
            f.sub(rod(a, a + rh * v(sx * 0.55, 0.35, 0.12 * (j as f64 - 1.0)) * hs, 0.06 * hs), 0.03);
        }
        // broad ears flapping out sideways
        let (e0, e1) = (js.on_head(v(sx * 1.85, 0.2, -0.3)), js.on_head(v(sx * 2.95, 0.55, 0.15)));
        f.add(Ellipsoid((e0 + e1) / 2.0, v(0.75, fp(0.3, 0.5), 0.9) * hs, rh * rot(0.0, 0.0, -sx * 25.0)), 0.12);
        if !cfg.fdm {
            // ear hollow
            f.sub(Sphere((e0 + e1) / 2.0 + rh * v(0.0, -0.32, 0.0) * hs, 0.42 * hs), 0.1);
        }
    }
    // creased brow
    for j in 0..3 {
        let (a, b) = (js.on_head(v(-0.9, -2.08, 0.5 + 0.2 * j as f64)), js.on_head(v(0.9, -2.08, 0.5 + 0.2 * j as f64)));
        f.sub(even(&[a, js.on_head(v(0.0, -2.2, 0.55 + 0.2 * j as f64)), b], 0.06 * hs), 0.03);
    }
    // wild mop of hair and a scrubby beard
    f.add(Ellipsoid(js.on_head(v(0.0, 0.5, 0.75)), v(2.15, 2.3, 1.95) * hs, rh), 0.35);
    let fur = crust(SEED, 0.12, 0.0, 0.4);
    let face_c = js.on_head(v(0.0, -2.3, -0.6));
    f.ripple(0.35, |p| {
        let face = ((p[0] - face_c[0]).powi(2) + (p[1] - face_c[1]).powi(2) + (p[2] - face_c[2]).powi(2)) < (1.7 * hs).powi(2);
        if face {
            0.0
        } else {
            fur(p)
        }
    });
    let back_h = rh * v(0.0, 1.0, 0.0);
    // tufts of hair swept back and drooping out of the mop
    for _ in 0..cfg.choose(48, 16) {
        let d = (rng.normal3(0.0, 1.0) + v(0.0, 0.4, 0.6)).unit();
        if rh.inv(d)[1] < -0.35 {
            continue;
        }
        // keep the face clear
        let tp = f.surface_point(js.head, d, 6.0);
        let Some(tp) = tp else { continue };
        let ln = rng.uniform(0.5, 0.9);
        let mid = tp + d * ln * 0.5 + back_h * 0.2;
        let end = tp + d * ln * 0.6 + back_h * 0.5 - v(0.0, 0.0, 0.45);
        f.add(Tube::new(&[tp - d * 0.15, mid, end], &[fp(0.34, 0.6), fp(0.27, 0.52), fp(rf(0.2), 0.46)], false), fp(0.12, 0.08));
    }
    // scrubby beard round the jaw
    for j in 0..9 {
        let a = -1.0 + 2.0 * j as f64 / 8.0;
        let q = js.on_head(v(a * 1.25, -1.7 + 0.5 * a.abs(), -2.0 + 0.3 * a.abs()));
        f.add(
            Cone(q, q + rh * v(a * 0.25, -0.25, -0.9) * hs + rng.normal3(0.0, 1.0) * 0.1, fp(0.36, 0.5), fp(rf(0.22), 0.44)),
            0.12,
        );
    }
    // shaggy locks over shoulders, arms and shins
    let nl = fp(1.0, 0.7);
    for (c0, n) in [(js.chest, 26), (js.elbow[-1.0], 6), (js.elbow[1.0], 6), (js.knee[-1.0], 7), (js.knee[1.0], 7)] {
        // FDM: no locks on the thin limbs
        let n = if c0 == js.chest || !cfg.fdm { (n as f64 * nl).round() as usize } else { 0 };
        for _ in 0..n {
            let d = rng.normal3(0.0, 1.0).zip(v(1.0, 1.0, 0.4), |a, b| a * b).unit();
            let tp = f.surface_point(c0, d, 5.0);
            let Some(tp) = tp else { continue };
            f.add(
                Cone(tp - d * 0.1, tp + d * 0.12 - v(0.0, 0.0, rng.uniform(0.4, 0.75)), fp(0.27, 0.36), fp(rf(0.2), 0.32)),
                0.08,
            );
        }
    }
    // tattered tunic hem: hanging rags round the skirt's lower edge
    let hem_c = pel - up_p * 2.6 * s;
    let (fwd_p, side_p) = (rp * v(0.0, -1.0, 0.0), rp * v(1.0, 0.0, 0.0));
    for j in 0..14 {
        let a = TAU * j as f64 / 14.0 + rng.uniform(-0.1, 0.1);
        let rad = 3.4 * s;
        let q = hem_c + (side_p * a.cos() + fwd_p * a.sin()) * rad;
        let out = (q - hem_c).unit();
        let ln = rng.uniform(0.6, 1.3);
        f.add(Cone(q + up_p * 0.4, q - up_p * ln + out * 0.25, fp(0.42, 0.62), fp(rf(0.24), 0.55)), fp(0.12, 0.06));
    }
    // straw rope belt: a twisted cord round the waist
    let wc = pel + up_p * 1.9 * s;
    for ph in [0.0_f64, PI] {
        let mut pts = Vec::new();
        for t in linspace(0.0, TAU, 25) {
            let rr = 3.25 * s * (1.0 + 0.15 * 1.6 * 0.0_f64.max(-t.sin()));
            pts.push(wc + (side_p * t.cos() + fwd_p * t.sin()) * rr + up_p * 0.12 * (3.0 * t + ph).sin());
        }
        f.add(even(&pts, rf(0.2)), 0.06);
    }
    // big bare feet with long toes
    for sx in [-1.0, 1.0] {
        let an = js.ankle[sx];
        let t = js.toe[sx];
        let t = v(t[0], t[1], 0.0).unit();
        let sd = t.cross(UP);
        let fc = v(an[0], an[1], zs(0.5)) + t * 0.8;
        f.add(Ellipsoid(fc, v(0.8, 1.6, 0.5), M3([sd, t, UP])), 0.3);
        for i in 0..5 {
            let o = (i as f64 - 2.0) * 0.32;
            let a = fc + t * 1.3 + sd * o;
            f.add(
                Cone(
                    a + v(0.0, 0.0, 0.1),
                    a + t * (0.7 - 0.08 * (i as f64 - 2.0).abs()) + sd * o * 0.25 + v(0.0, 0.0, -0.2),
                    rf(0.22),
                    rf(0.2),
                ),
                0.08,
            );
        }
    }
    // hands on the churn dasher
    let ax = (g_hi - g_lo).unit();
    for (sx, g) in [(-1.0, g_lo), (1.0, g_hi)] {
        let back = if sx == 1.0 { v(1.0, 0.3, 0.0) } else { v(1.0, -0.4, 0.0) };
        for part in <[_; 2]>::from(fist(cfg, g, ax, back, s * fp(1.1, 1.25))) {
            f.apply_each(&part);
        }
        // wrist into the fist
        f.add(Cone(js.wrist[sx], g + back.unit() * 0.3, fp(0.42, 0.56), fp(0.38, 0.52)), 0.2);
        // thicker forearm for the 0.4 mm nozzle
        if cfg.fdm {
            f.add(Cone(js.elbow[sx], js.wrist[sx], 0.6, 0.55), 0.2);
        }
    }
    f.floor(h - 0.6);
    f.within(r_top - 0.25);
    let head_top = js.crown[2] - h;
    let m = largest(f.to_solid()?);

    // churn, cream bowl, bannock, barley sheaf, folded coat and hood
    let mut gops = Vec::new();
    let cb = v(dx, dy, h);
    let ct = cb + v(0.0, 0.0, CHURN_TOP);
    // staved churn
    gops.push(add(Cone(cb + v(0.0, 0.0, 0.1), ct, 2.45, 1.85), 0.1));
    // stave joints
    for j in 0..12 {
        let a = TAU * j as f64 / 12.0;
        let u = v(a.cos(), a.sin(), 0.0);
        gops.push(sub(rod(cb + u * 2.5 + v(0.0, 0.0, 0.3), ct + u * 1.9, 0.07), 0.03));
    }
    // hoops
    for zz in [0.9, 3.4, 5.6] {
        let r = 2.45 + (1.85 - 2.45) * zz / CHURN_TOP;
        gops.push(add(Ring(cb + v(0.0, 0.0, zz), UP, r + 0.05, rf(0.22)), 0.04));
    }
    // lid
    gops.push(add(Cone(ct - v(0.0, 0.0, 0.15), ct + v(0.0, 0.0, 0.35), 2.0, 1.75), 0.06));
    // cream splashed on the lid and down the side
    for a in [0.6_f64, 2.4, 4.1] {
        let u = v(a.cos(), a.sin(), 0.0);
        gops.push(add(Ellipsoid(ct + u * 0.9 + v(0.0, 0.0, 0.35), v(0.5, 0.4, 0.18), M3::ID), 0.15));
    }
    let u = v(3.6_f64.cos(), 3.6_f64.sin(), 0.0);
    gops.push(add(
        Tube::new(
            &[ct + u * 1.8 + v(0.0, 0.0, 0.2), ct + u * 1.95 - v(0.0, 0.0, 1.2), ct + u * 2.0 - v(0.0, 0.0, 2.0)],
            &[rf(0.3), rf(0.26), rf(0.3)],
            false,
        ),
        0.1,
    ));
    // dasher shaft through the lid, up through both fists, with a knob on top
    let d_top = g_hi + ax * 2.0;
    gops.push(add(rod(ct, d_top, fp(cfg.r_haft(0.32), 0.62)), 0.05));
    gops.push(add(Sphere(d_top, 0.55), 0.1));
    // bowl of cream with a horn spoon
    let bw = v(2.6, -6.4, h + 0.45);
    gops.push(add(Ellipsoid(bw, v(1.55, 1.55, 0.8), M3::ID), 0.1));
    gops.push(sub(Ellipsoid(bw + v(0.0, 0.0, 0.7), v(1.15, 1.15, 0.62), M3::ID), 0.05));
    // cream
    gops.push(add(Cone(bw + v(0.0, 0.0, 0.22), bw + v(0.0, 0.0, 0.34), 1.1, 1.1), 0.05));
    // spoon handle
    gops.push(add(even(&[bw + v(0.5, 0.2, 0.45), bw + v(1.4, 0.8, 0.75), bw + v(2.3, 1.1, 0.6)], rf(0.24)), 0.04));
    // spoon bowl
    gops.push(add(Ellipsoid(bw + v(0.3, 0.05, 0.42), v(0.45, 0.32, 0.14), M3::ID), 0.05));
    // bannock, scored in quarters
    let bn = v(5.8, -3.4, h + 0.3);
    gops.push(add(Ellipsoid(bn, v(1.55, 1.55, 0.42), M3::ID), 0.1));
    for a in [0.3_f64, 0.3 + PI / 2.0] {
        let u = v(a.cos(), a.sin(), 0.0);
        gops.push(sub(rod(bn - u * 1.7 + v(0.0, 0.0, 0.42), bn + u * 1.7 + v(0.0, 0.0, 0.42), 0.1), 0.04));
    }
    // sheaf of barley leaning against the churn, tied at the waist
    let sb = v(-7.4, -1.2, h + 0.1);
    let st = v(-6.6, -2.2, h + 6.6);
    let sax = (st - sb).unit();
    let sside = sax.cross(UP).unit();
    let sfw = sside.cross(sax);
    let waist = sb + (st - sb) * 0.42;
    let ns = cfg.choose(13, 9);
    for j in 0..ns {
        let a = TAU * j as f64 / ns as f64 + rng.uniform(-0.15, 0.15);
        let rr = 0.35 + 0.5 * (j % 3) as f64 / 2.0;
        let u = sside * a.cos() + sfw * a.sin();
        let p0 = sb + u * rr * 2.2;
        let p1 = waist + u * rr * 0.9;
        let p2 = st + u * rr * 2.0 + sax * rng.uniform(-0.6, 0.3);
        gops.push(add(even(&[p0, p1, p2], fp(rf(0.22), 0.62)), 0.05));
        let er = fp(0.3, 0.6);
        // ear
        gops.push(add(Ellipsoid(p2 + sax * 0.45, v(er, er, 0.65), M3([sside, sfw, sax])), 0.08));
    }
    // straw band
    gops.push(add(Ring(waist, sax.unit(), 1.05, rf(0.25)), 0.05));
    // the forbidden gift: a little coat folded on the floor with the hood laid on top
    let cf = v(4.6, 5.6, h);
    let mc = rot(0.0, 0.0, -25.0);
    // lower fold
    gops.push(add(Cuboid(cf + mc * v(0.0, 0.0, 0.45), v(2.4, 1.7, 0.45), 0.25, mc), 0.05));
    // upper fold
    gops.push(add(Cuboid(cf + mc * v(0.1, 0.05, 1.15), v(2.2, 1.55, 0.35), 0.25, mc), 0.05));
    // buttons along the front edge
    for x in [-1.0, 0.2, 1.4] {
        gops.push(add(Sphere(cf + mc * v(x, -1.55, 1.15), rf(0.24)), 0.02));
    }
    // fold line
    gops.push(sub(Cuboid(cf + mc * v(0.0, -1.72, 0.8), v(2.5, 0.05, 0.05), 0.0, mc), 0.02));
    let hd_c = cf + mc * v(0.3, 0.3, 1.9);
    // hood
    gops.push(add(Ellipsoid(hd_c, v(1.15, 1.0, 0.55), mc), 0.2));
    // hood opening
    gops.push(sub(Ellipsoid(hd_c + mc * v(0.0, -0.55, 0.25), v(0.8, 0.65, 0.4), mc), 0.1));
    // liripipe tail
    gops.push(add(Cone(hd_c + mc * v(0.0, 0.8, 0.0), hd_c + mc * v(0.3, 2.0, -0.35), 0.42, rf(0.25)), 0.1));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.07), 0.6);
    ground.floor(h - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(DIAM, Style::Flagstone, SEED, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m), &[("head_top", head_top)])
}

//! Djinni, Large, 50 mm base: a noble genie of the elemental plane of air, a muscular giant whose body
//! below the waist becomes a whirling column of wind spiralling down to a sandy floor, the right hand
//! raising a great scimitar overhead, the left arm flung out with the palm open to summon a whirlwind.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::fur::{patch, LockFur};
use crate::kits::limbs::FlatCone;
use crate::kits::parts::{bezier_tube_ops, scimitar};
use crate::kits::pose::{arm, fist, head, open_hand, torso, Pose, Sides};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Displace, Ellipsoid, Field, Ring, Sphere};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

/// Rotation whose local Z axis is ax.
fn fz(ax: V3) -> M3 {
    let z = ax.unit();
    let x = (if z[2].abs() < 0.9 { UP } else { v(1.0, 0.0, 0.0) }).cross(z).unit();
    M3([x, z.cross(x), z])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 1611;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(0.15);
    let zs = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let pose = Pose {
        scale: 1.85,
        pelvis: v(0.0, 1.0, zs(21.0)),
        pelvis_rot: v(0.0, 0.0, -8.0),
        chest_rot: v(-6.0, 0.0, -6.0),
        head_rot: v(2.0, 0.0, 14.0),
        span_mul: 1.1,
        head_scale: 1.0,
        ankle: Sides(v(-2.0, 1.0, zs(8.0)), v(2.0, 1.0, zs(8.0))),
        hand: Sides(v(-9.0, 0.0, zs(50.0)), v(15.5, -6.5, zs(34.5))),
        elbow_pole: Sides(v(-1.0, 0.3, -0.4), v(0.6, 0.4, -1.0)),
        ..Pose::default()
    };
    let js = Pose::solve(&pose);
    let s = js.s;
    let mut ops = torso(&js, -0.2, 1.18);
    let pp = |q: V3| js.pelvis + js.rp * (q * s);
    let rc = js.rc;
    let pc = |q: V3| js.chest + rc * (q * s);
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, 1.12, false));
        let (sh, el, wr) = (js.sh[sx], js.elbow[sx], js.wrist[sx]);
        let ua = (el - sh).unit();
        // biceps
        // triceps
        // deltoid
        // forearm flexors
        ops.extend([
            add(
                Ellipsoid(sh + (el - sh) * 0.45 + ua.cross(v(1.0, 0.0, 0.0)).unit() * 0.35 * s, v(0.75, 0.75, 1.35) * s, fz(ua)),
                0.4,
            ),
            add(
                Ellipsoid(sh + (el - sh) * 0.4 - ua.cross(v(1.0, 0.0, 0.0)).unit() * 0.4 * s, v(0.7, 0.7, 1.45) * s, fz(ua)),
                0.4,
            ),
            add(Ellipsoid(sh + rc * v(sx * 0.25, 0.0, 0.1) * s, v(1.2, 1.15, 1.35) * s, fz(ua)), 0.5),
            add(Ellipsoid(el + (wr - el) * 0.25, v(0.75, 0.75, 1.3) * s, fz(wr - el)), 0.35),
        ]);
        // pectorals
        // serratus
        ops.extend([
            add(Ellipsoid(pc(v(sx * 1.5, -1.45, 0.75)), v(1.45, 0.75, 1.05) * s, rc * rot(0.0, sx * 8.0, 0.0)), 0.5),
            add(Ellipsoid(pc(v(sx * 2.55, -0.75, -0.9)), v(0.6, 0.6, 1.3) * s, rc * rot(0.0, 0.0, sx * 20.0)), 0.4),
        ]);
        // the abdominal blocks
        for r1 in 0..3 {
            ops.push(add(Ellipsoid(pc(v(sx * 0.62, -1.7, -1.1 - 0.85 * r1 as f64)), v(0.55, 0.35, 0.4) * s, rc), 0.25));
        }
    }

    // the vortex tail: a loose, billowing column of cloud and wind, streamers and puffs fanning out at the base
    let top_c = pp(v(0.0, 0.0, -0.2));
    let bot = v(1.5, 2.0, zs(0.8));
    let nv = Noise3::new(1.8, SEED + 4);
    ops.push(add(
        Displace(Cone(top_c, bot + v(0.0, 0.0, 1.4), 3.0 * s, 1.3), move |p: V3| 0.95 * nv.at(v(p[0], p[1], p[2] * 0.45)), 0.95),
        1.0,
    ));
    let nb = Noise3::new(1.2, SEED + 5);
    // the relief of a swirl of cloud or dust
    let puff = |r: f64| {
        let nb = nb.clone();
        move |p: V3| 0.25 * r * nb.at(p)
    };
    let ts = fp(0.7, 1.0);
    // loose wind streamers: flat ribbons spiralling down, each over part of the column
    for b in 0..5 {
        let (t0, t1) = (rng.uniform(0.0, 0.35), rng.uniform(0.65, 1.0));
        let ph = b as f64 * 2.0 * PI / 5.0 + rng.uniform(-0.3, 0.3);
        let mut pts = Vec::new();
        for t in linspace(t0, t1, 34) {
            let a = ph + TAU * 1.1 * t;
            let c = top_c + (bot - top_c) * t;
            let r = 3.4 * s * (1.0 - t) + 2.0 * t + 0.6 * (5.0 * t + b as f64).sin();
            pts.push(c + v(r * a.cos(), r * a.sin(), 0.0));
        }
        for i in 0..33 {
            let w = 1.05 * (PI * (i as f64 + 0.5) / 33.0).sin() + 0.3;
            let tg = pts[i + 1] - pts[i];
            // the ribbon lies along the column's surface
            let side = (UP - tg.unit() * tg.unit()[2]).unit();
            ops.push(add(FlatCone::new(pts[i], pts[i + 1], w, w * 0.95, ts, side).rounded(0.3), 0.3));
        }
    }
    // cloud puffs clinging to the column, bigger towards the base
    for _ in 0..30 {
        let t = rng.uniform(0.05, 1.0);
        let a = rng.uniform(0.0, TAU);
        let c = top_c + (bot - top_c) * t;
        let r = 3.0 * s * (1.0 - t) + 1.3 * t;
        let q = c + v(a.cos(), a.sin(), 0.0) * r * 0.9;
        let rr = 1.3 + 1.1 * (PI * 1.0_f64.min(t * 1.3)).sin();
        ops.push(add(Displace(Ellipsoid(q, v(rr * 1.2, rr, rr * 0.85), M3::ID), puff(rr), 0.25 * rr), 0.5));
    }
    // the hips dissolving into billowing cloud under the sash
    for j in 0..16 {
        let a = TAU * j as f64 / 16.0 + rng.uniform(-0.15, 0.15);
        let zz = rng.uniform(-1.8, 0.6);
        let q = pp(v(3.0 * a.cos(), 2.2 * a.sin(), zz));
        let rr = rng.uniform(1.6, 2.3);
        ops.push(add(Displace(Ellipsoid(q, v(rr * 1.15, rr, rr * 0.9), M3::ID), puff(rr), 0.25 * rr), 0.6));
    }
    // dust cloud fanning out over the sand from the foot of the column in spiral arms
    for j in 0..7 {
        let a = TAU * j as f64 / 7.0 + rng.uniform(-0.2, 0.2);
        for i in 0..7 {
            let u = i as f64 / 6.0;
            let rrs = 1.8 + 7.5 * u;
            let aa = a + 1.1 * u;
            let q = v(bot[0] + rrs * aa.cos(), bot[1] + rrs * aa.sin(), zs(0.25 + 0.8 * (1.0 - u)));
            let r1 = 1.5 - 0.75 * u;
            ops.push(add(
                Displace(Ellipsoid(q, v(r1 * 1.5, r1, r1 * 0.6), rot(0.0, 0.0, aa.to_degrees() + 90.0)), puff(r1), 0.25 * r1),
                0.6,
            ));
        }
    }
    let (hb, hd) = head(cfg, &js, true, false, 1.05, false);
    let ps = |q: V3| js.on_head(q);
    ops.extend(hb);
    let mut det = hd;

    // right fist raising the scimitar overhead; left hand open, palm up
    let h_r = js.hand[-1.0];
    let sax = v(0.5, -0.35, 0.8).unit();
    let (fb, fd) = fist(cfg, h_r, -sax, (h_r - js.elbow[-1.0]).unit(), 1.65);
    ops.extend(fb);
    det.extend(fd);
    // the broad flat to the front
    let sc = scimitar(cfg, h_r, sax, v(0.15, -1.0, 0.1), 12.0, 2.0);
    let h_l = js.hand[1.0];
    ops.extend(open_hand(cfg, h_l, (h_l - js.elbow[1.0]).unit(), UP, 1.65, 1.4));
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(62.0)), h1);
    f.apply_ops(&ops);
    f.apply_ops(&sc);
    f.apply_each(&det);
    let hs = js.hs;
    let rh = js.rh;
    let es = |q: V3, r: V3| Ellipsoid(ps(q), r * hs, rh);

    // face: an expressive brow (one raised in proud disdain), forehead creases; a combed beard; moustache
    for (sx, lift) in [(-1.0, 0.0), (1.0, 0.18)] {
        f.add(
            Ellipsoid(
                ps(v(sx * 0.58, -1.95, 0.5 + lift)),
                v(0.62, 0.28, 0.17) * hs,
                rh * rot(0.0, sx * (8.0 + 40.0 * lift), 0.0),
            ),
            0.25,
        );
    }
    for j in 0..2 {
        // forehead creases
        f.sub(rod(ps(v(-0.55, -2.0, 1.0 + 0.25 * j as f64)), ps(v(0.55, -2.0, 1.05 + 0.25 * j as f64)), 0.06 * hs * 1.5), 0.04);
    }
    // full beard
    f.add(es(v(0.0, -1.3, -2.1), v(1.3, 1.0, 1.0)), 0.5);
    // pointed beard
    f.add(Cone(ps(v(0.0, -1.6, -2.8)), ps(v(0.0, -1.5, -4.0)), rf(0.7 * hs), rf(0.4 * hs)), 0.3);
    for sx in [-1.0, 1.0] {
        // moustache
        f.add(Cone(ps(v(sx * 0.1, -2.35, -1.25)), ps(v(sx * 1.0, -2.05, -1.55)), rf(0.28 * hs), rf(0.18 * hs)), 0.1);
        // its curled tips
        f.add(Cone(ps(v(sx * 1.0, -2.05, -1.55)), ps(v(sx * 1.25, -1.85, -1.3)), rf(0.18 * hs), rf(0.15 * hs)), 0.06);
    }
    // combed beard strands
    let beard = [(ps(v(0.0, -1.4, -1.6)), ps(v(0.0, -1.5, -3.9)), 1.4 * hs)];
    patch(&mut f, &LockFur::new(cfg, beard.to_vec(), rh * v(0.0, -0.15, -1.0), 0.3, 0.6, 0.08, SEED + 9), &[], 0.9);

    // turban: crossing wraps with fold creases, a jewel in a setting with a plume, a tail of cloth trailing behind
    for j in 0..6 {
        let z = 1.05 + 0.48 * j as f64;
        let tilt = 14.0 * (if j % 2 != 0 { 1.0 } else { -1.0 });
        f.add(Ring(ps(v(0.0, 0.2, z)), (rh * rot(tilt, 0.0, 0.0) * UP).unit(), (2.1 - 0.1 * j as f64) * hs, rf(0.5 * hs)), 0.3);
    }
    f.add(es(v(0.0, 0.2, 2.6), v(1.9, 2.0, 1.4)), 0.4);
    // fold creases between the wraps
    for j in 0..5 {
        let a = (-60.0 + 30.0 * j as f64).to_radians();
        let o = ps(v(0.0, 0.2, 2.0));
        let d = rh * v(a.sin(), -a.cos(), 0.15);
        let tp = f.surface_point(o, d, 6.0);
        if let Some(tp) = tp {
            f.sub(rod(tp + rh * v(0.0, 0.0, 0.9), tp - rh * v(0.0, 0.0, 0.8), 0.09), 0.05);
        }
    }
    let jw = ps(v(0.0, -2.15, 1.7));
    // the setting
    f.add(Ellipsoid(jw, v(0.75, 0.3, 0.85) * hs, rh), 0.1);
    // the jewel
    f.add(Sphere(jw + rh * v(0.0, -0.2, 0.0) * hs, rf(0.45 * hs)), 0.04);
    // plume
    f.apply_ops(&bezier_tube_ops(
        ps(v(0.0, -1.95, 2.3)),
        ps(v(0.3, -1.7, 4.2)),
        ps(v(1.0, 0.2, 5.3)),
        rf(0.45 * hs),
        rf(0.3),
        8,
        0.15,
    ));
    let tl = [ps(v(0.9, 1.6, 1.4)), ps(v(1.3, 2.4, 0.2)), ps(v(1.6, 2.6, -1.6)), ps(v(1.9, 2.4, -3.2)), ps(v(2.0, 2.1, -4.5))];
    // the turban's tail
    for i in 0..4 {
        let side = (tl[i + 1] - tl[i]).cross(rh * v(0.0, 1.0, 0.0)).unit();
        f.add(
            FlatCone::new(tl[i], tl[i + 1], 0.75 * hs - 0.05 * i as f64, 0.7 * hs - 0.05 * i as f64, fp(0.7, 1.0), side)
                .rounded(0.3),
            0.15,
        );
    }

    // sash, arm bands, wrist cuffs
    f.add(Ring(pp(v(0.0, 0.0, 1.2)), (js.rp * UP).unit(), 3.0 * s, rf(0.75)), 0.3);
    let kn = pp(v(1.6, -2.75, 1.1));
    // the sash knot
    f.add(Ellipsoid(kn, v(1.1, 0.8, 0.9), M3::ID), 0.2);
    // its ends, fluttering in the wind
    for (dx, ln) in [(-0.3, 4.2), (0.5, 3.4)] {
        let e = [kn, kn + v(dx + 0.6, -0.8, -1.6), kn + v(dx + 1.6, -0.6, -ln + 0.4), kn + v(dx + 2.4, -1.2, -ln)];
        for i in 0..3 {
            f.add(
                FlatCone::new(
                    e[i],
                    e[i + 1],
                    0.8 - 0.1 * i as f64,
                    0.75 - 0.1 * i as f64,
                    fp(0.7, 1.0),
                    (e[i + 1] - e[i]).cross(v(0.0, 1.0, 0.0)),
                )
                .rounded(0.3),
                0.12,
            );
        }
    }
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (js.sh[sx], js.elbow[sx], js.wrist[sx]);
        f.add(Ring(sh + (el - sh) * 0.55, (el - sh).unit(), 1.15 * s, rf(0.32)), 0.08);
        f.add(Cone(wr - (wr - el) * 0.2, wr - (wr - el) * 0.02, 0.9 * s, 0.85 * s), 0.1);
    }

    // a small whirlwind spinning up off the open palm
    let w0 = h_l + v(0.0, 0.0, 0.6);
    // the whirl's root on the palm
    f.add(Cone(h_l, w0 + v(0.0, 0.0, 0.6), 0.55, 0.45), 0.2);
    for b in 0..2 {
        let pts = linspace(0.0, 1.0, 18)
            .map(|t: f64| {
                w0 + v(
                    (0.4 + 0.45 * t) * (TAU * 2.0 * t + b as f64 * PI).cos(),
                    (0.4 + 0.45 * t) * (TAU * 2.0 * t + b as f64 * PI).sin(),
                    4.0 * t,
                )
            })
            .collect::<Vec<_>>();
        for i in 0..17 {
            f.add(Cone(pts[i], pts[i + 1], rf(0.38), rf(0.38)), 0.1);
        }
    }
    f.floor(h - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(js.head, UP, 12.0);
    let head_top = tp.ok_or("no surface above the head")?[2] - h;
    let m_fig = f.to_solid()?;

    // desert floor: deep dunes with rippled flanks and crisp crests, a toppled oil lamp
    let nd = Noise3::new(3.0, SEED + 12);
    let mut gops = Vec::new();
    for (cx, cy, ang, ln, wd, ht) in
        [(-13.5, 9.0, 35.0, 9.0, 4.0, 2.6), (14.0, 10.0, -40.0, 8.0, 3.6, 2.3), (16.0, -6.0, 80.0, 7.0, 3.0, 2.0)]
    {
        let rd = rot(0.0, 0.0, ang);
        let c = v(cx, cy, zs(-0.4));
        let nd = nd.clone();
        let ripple = move |p: V3| 0.07 * (5.0 * ((p[0] - c[0]) * rd.0[1][0] + (p[1] - c[1]) * rd.0[1][1]) + 1.5 * nd.at(p)).sin();
        gops.push(add(Displace(Ellipsoid(c, v(ln, wd, ht), rd), ripple.clone(), 0.08), 0.8));
    }
    let lc = v(-11.0, -10.5, zs(1.05));
    let la = v(1.0, -0.4, 0.0).unit();
    let rl = rot(0.0, 0.0, la[1].atan2(la[0]).to_degrees());
    // the lamp's body
    // a band round its belly
    // long spout
    // its lip
    // handle
    // lid
    // finial
    // foot
    gops.extend([
        add(Ellipsoid(lc, v(2.1, 1.3, 1.05), rl), 0.0),
        add(Ring(lc + v(0.0, 0.0, 0.15), UP, 1.55, 0.18), 0.05),
        add(Cone(lc + la * 1.7, lc + la * 3.9 + v(0.0, 0.0, 0.55), 0.55, 0.3), 0.25),
        add(Ring(lc + la * 3.9 + v(0.0, 0.0, 0.55), la.unit(), 0.3, 0.12), 0.05),
        add(Ring(lc - la * 2.2 + v(0.0, 0.0, 0.35), la.cross(UP).unit(), 0.75, fp(0.24, 0.5)), 0.1),
        add(Cone(lc + v(0.0, 0.0, 0.8), lc + v(0.0, 0.0, 1.35), 0.75, 0.45), 0.1),
        add(Sphere(lc + v(0.0, 0.0, 1.6), 0.35), 0.05),
        add(Cone(lc + v(0.0, 0.0, -0.9), lc + v(0.0, 0.0, -0.5), 0.9, 0.8), 0.15),
    ]);
    // chased ornament round the body
    for j in 0..8 {
        let a = TAU * j as f64 / 8.0;
        gops.push(sub(Sphere(lc + rl * v(1.75 * a.cos(), 1.08 * a.sin(), 0.5), 0.16), 0.03));
    }
    let sp = lc + la * 3.9 + v(0.0, 0.0, 0.6);
    // a wisp of smoke from the spout
    gops.extend(bezier_tube_ops(sp, sp + v(0.6, -0.6, 1.4), sp + v(0.0, -0.4, 2.8), rf(0.45), rf(0.3), 7, 0.1));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    ground.floor(h - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    figure(Manifold::batch_union(&[base, ground.to_solid()?, m_fig]), &[("head_top", head_top)])
}

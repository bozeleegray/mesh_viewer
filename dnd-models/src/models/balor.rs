//! Balor, Large, 50 mm base: the tyrant king of the Fomorians in Irish mythology, a giant with one great eye
//! that wreaks destruction on whatever it looks upon. In the Cath Maige Tuired the eye is opened only on the
//! battlefield, its lid so heavy that it is lifted by a polished handle through the lid; Balor of the Evil Eye
//! keeps his tower on Tory Island and is slain at the Second Battle of Mag Tuired by his grandson Lugh, whose
//! sling-stone drives the eye out through the back of his head. Here the giant stands on the scorched shore,
//! his left fist hauling up the lid of the eye by its handle, a great spear grounded in his right hand.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, rot, v};
use crate::kits::garb::{Dress, Gown};
use crate::kits::pose::{Pose, Sides};
use crate::kits::prims::{Diff, Inter, Plane};
use crate::kits::{bones, pose};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Op, Ring, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const G: f64 = 0.5;
fn pose(hh: f64, hand_l: Option<V3>) -> Pose {
    let zz = |z: f64| hh + z;
    Pose {
        scale: 1.5,
        pelvis: v(0.0, 0.8, zz(G + 21.6)),
        pelvis_rot: v(-2.0, 0.0, 4.0),
        chest_rot: v(4.0, 0.0, -6.0),
        head_rot: v(-4.0, 0.0, 4.0),
        arm_mul: 1.08,
        leg_mul: 1.0,
        span_mul: 1.1,
        torso_mul: 1.02,
        head_scale: 1.02,
        ankle: Sides(v(-4.4, 2.6, zz(G + 2.1)), v(4.6, -2.6, zz(G + 2.1))),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        hand: Sides(v(-10.2, -3.2, zz(G + 21.0)), hand_l.unwrap_or(v(4.0, -6.0, zz(G + 44.0)))),
        elbow_pole: Sides(v(-1.0, 0.4, -0.4), v(1.0, -0.1, -0.3)),
    }
}

fn crag(n: Noise3) -> impl Fn(V3) -> f64 + Send + Sync {
    move |p: V3| 0.5 * n.at(p) - 0.22 * n.at(v(p[0] * 1.8, p[1] * 1.8, p[2] * 1.8)).abs()
}

/// Broad bare foot: sole slab, heel, instep and five toes.
fn bare_foot(ops: &mut Vec<Op>, an: V3, fwd: V3, s: f64, ground: f64) {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let sd = v(-f[1], f[0], 0.0);
    let mm = M3([sd, f, v(0.0, 0.0, 1.0)]);
    let c = v(an[0], an[1], ground) + f * 1.15 * s;
    ops.push(add(Ellipsoid(c + v(0.0, 0.0, 0.62 * s), v(1.05, 2.2, 0.68) * s, mm), 0.5 * s));
    ops.push(add(Sphere(an - f * 0.45 * s + v(0.0, 0.0, -0.55 * s), 0.82 * s), 0.35 * s)); // heel
    for (i, a) in [-1.6_f64, -0.8, 0.0, 0.8, 1.55].into_iter().enumerate() {
        let r = (if i == 0 { 0.42 } else { 0.33 - 0.025 * i as f64 }) * s;
        let b = c + f * 1.75 * s + sd * a * 0.42 * s + v(0.0, 0.0, 0.35 * s);
        let t = b + f * (0.85 - 0.08 * a.abs()) * s + v(0.0, 0.0, -0.18 * s);
        ops.push(add(Cone(b, t, r, r * 0.9), 0.15 * s));
        ops.push(sub(Sphere(t + f * 0.1 * s + v(0.0, 0.0, r * 0.7), r * 0.55), 0.06 * s)); // toenail bed
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4141;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    // solve once to find the head, then put the left fist on the lid handle above the eye
    let j0 = pose(hh, None).solve();
    let hs0 = j0.hs;
    let grip0 = j0.head + j0.rh * (v(0.0, -2.85, 2.75) * hs0);
    let jt = pose(hh, Some(grip0 + v(0.15, -0.35, 1.05))).solve();
    let (s, hs) = (jt.s, jt.hs);
    let pcc = |q: V3| jt.chest + jt.rc * (q * s);
    let mut ops = Vec::new();
    ops.extend(pose::torso(&jt, 0.15, 1.1));
    ops.push(add(Ellipsoid(pcc(v(0.0, -1.2, 0.3)), v(3.2, 1.35, 2.3) * s, jt.rc), 0.9 * s)); // deep chest
    // thick neck
    ops.push(add(Cone(pcc(v(0.0, 0.3, 2.2)), jt.neck + jt.rh * (v(0.0, 0.1, 1.2) * s), 1.45 * s, 1.25 * s), 0.6 * s));
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.06, false));
        ops.extend(pose::leg(&jt, sx, 1.04));
        ops.push(add(Sphere(jt.knee[sx] + v(0.0, -0.3, 0.0) * s, 1.08 * s), 0.3 * s));
        bare_foot(&mut ops, jt.ankle[sx], jt.toe[sx], s, zz(G - 0.1));
    }
    let (hb, _) = pose::head(cfg, &jt, true, false, 1.15, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    let ee = |q: V3, r: V3, rr: M3| Ellipsoid(pp(q), r * hs, jt.rh * rr);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(52.0)), cfg.vox(0.15));
    f.apply_ops(&ops);
    // the face: heavy brow broken by the single great eye
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 1.3, -1.8, 0.6), v(0.62, 0.42, 0.32), rot(0.0, sx * 18.0, 0.0)), 0.3 * hs); // brow ridge halves
        f.add(ee(v(sx * 1.98, 0.25, -0.35), v(cfg.pick(0.32, 0.45), 0.55, 0.8), rot(0.0, 0.0, -sx * 18.0)), 0.15); // ears
        f.add(ee(v(sx * 0.95, -1.75, -0.55), v(0.55, 0.45, 0.4), M3::ID), 0.25); // cheekbones
    }
    let eye = pp(v(0.0, -2.05, 0.3));
    let fwd = jt.rh * v(0.0, -1.0, 0.0);
    let up = jt.rh * v(0.0, 0.0, 1.0);
    let r_e = 0.95 * hs;
    f.sub(Sphere(eye - fwd * 0.12 * hs, r_e * 1.12), 0.15); // socket
    f.add(Sphere(eye, r_e), 0.03); // the great eyeball
    f.add(Ring(eye + fwd * r_e * 0.86, fwd.unit(), r_e * 0.5, cfg.r_feature(0.07 * hs)), 0.03); // iris ring
    f.sub(Sphere(eye + fwd * r_e * 1.12, r_e * 0.34), 0.04); // pupil
    // lower lid
    f.add(
        Ring(eye + fwd * 0.55 * r_e - up * 0.38 * r_e, (jt.rh * v(0.0, -0.5, 0.86)).unit(), r_e * 0.78, cfg.r_feature(0.1 * hs)),
        0.06,
    );
    // the heavy upper lid, raised: a thick fold over the top of the eye with wrinkles across it
    let lid_c = eye + up * 0.62 * r_e + fwd * 0.42 * r_e;
    f.add(Ellipsoid(lid_c, v(1.08, 0.55, 0.5) * hs, jt.rh * rot(-30.0, 0.0, 0.0)), 0.12);
    for j in 0..3 {
        let a = lid_c + up * (0.05 + 0.18 * j as f64) * hs + fwd * (0.42 - 0.12 * j as f64) * hs;
        let sd = jt.rh * v(1.0, 0.0, 0.0);
        f.sub(
            Tube::new(
                &[a - sd * 0.85 * hs + fwd * -0.12 * hs, a, a + sd * 0.85 * hs + fwd * -0.12 * hs],
                &vec![0.06 * hs; 3],
                false,
            ),
            0.03,
        );
    }
    // the polished handle through the lid: two posts and a bar
    let sd = jt.rh * v(1.0, 0.0, 0.0);
    let pa = lid_c + up * 0.3 * hs + fwd * 0.25 * hs;
    let bar_c = jt.head + jt.rh * (v(0.0, -2.85, 2.75) * hs);
    for sx in [-1.0, 1.0] {
        f.add(
            Cone(pa + sd * sx * 0.55 * hs, bar_c + sd * sx * 0.6 * hs, cfg.r_feature(0.3 * hs), cfg.r_feature(0.28 * hs)),
            0.08,
        );
        f.add(Sphere(bar_c + sd * sx * 0.62 * hs, cfg.r_feature(0.24 * hs)), 0.04);
    }
    let bar_r = 0.22 * hs;
    f.add(Tube::new(&[bar_c - sd * 0.8 * hs, bar_c + sd * 0.8 * hs], &[bar_r, bar_r], false), 0.04);
    // broad nose, scowl lines
    f.add(Cone(pp(v(0.0, -2.2, -0.35)), pp(v(0.0, -2.7, -0.95)), 0.32 * hs, 0.42 * hs), 0.2);
    for sx in [-1.0, 1.0] {
        f.add(Sphere(pp(v(sx * 0.38, -2.45, -1.0)), 0.26 * hs), 0.12); // nostril wings
        f.sub(Sphere(pp(v(sx * 0.25, -2.62, -1.12)), 0.11 * hs), 0.04);
        // scowl line
        f.sub(Tube::new(&[pp(v(sx * 0.55, -2.2, -0.9)), pp(v(sx * 0.85, -2.0, -1.5))], &vec![0.06 * hs; 2], false), 0.03);
    }
    // moustache and long forked beard
    for sx in [-1.0, 1.0] {
        let q0 = pp(v(sx * 0.15, -2.45, -1.3));
        f.apply_ops(&bones::bezier_tube(
            q0,
            pp(v(sx * 0.9, -2.35, -1.5)),
            pp(v(sx * 1.25, -2.0, -2.4)),
            cfg.r_feature(0.32 * hs),
            cfg.pick(0.3, 0.45),
            6,
            0.1,
        ));
    }
    let chin = pp(v(0.0, -1.9, -1.9));
    for _ in 0..22 {
        let a = rng.uniform(-1.0, 1.0);
        let fork = if a < 0.0 { -1 } else { 1 };
        let p0 = pp(v(a * 1.25, -1.7 - 0.35 * (1.0 - a.abs()), -1.4 - 0.4 * a.abs()));
        let tip = chin + v(fork as f64 * 1.1 * s + a * 0.5, -1.6 * s, -7.0 * s * rng.uniform(0.8, 1.0) * (1.0 - 0.25 * a.abs()));
        let tip = tip + rng.normal3(0.0, 1.0) * 0.25;
        let mid = (p0 + tip) / 2.0 + fwd * 1.1 * s;
        f.apply_ops(&bones::bezier_tube(p0, mid, tip, cfg.r_feature(rng.uniform(0.45, 0.6) * s), cfg.pick(0.34, 0.5), 8, 0.18));
    }
    f.sub(Ellipsoid(pp(v(0.0, -2.3, -1.7)), v(0.5, 0.25, 0.12) * hs, jt.rh), 0.05); // mouth under the moustache
    // long hair: a cap over the crown and locks down the back
    f.add(ee(v(0.0, 0.45, 0.6), v(2.05, 2.25, 2.05), M3::ID), 0.3);
    for j in 0..16 {
        let a = (-110.0 + 220.0 * j as f64 / 15.0 + rng.uniform(-6.0, 6.0)).to_radians();
        let q0 = pp(v(1.9 * a.sin(), 0.3 + 1.6 * a.cos(), 1.2 - 0.6 * a.sin().abs()));
        let out = (jt.rh * v(0.7 * a.sin(), 0.9 * a.cos() + 0.3, 0.1)).unit();
        let ln = rng.uniform(8.0, 11.0);
        let q2 = q0 + out * 1.8 + v(0.0, 0.0, -ln);
        f.apply_ops(&bones::bezier_tube(
            q0,
            q0 + out * 1.4 + v(0.0, 0.0, 0.3),
            q2,
            cfg.r_feature(0.55 * s),
            cfg.pick(0.36, 0.5),
            8,
            0.22,
        ));
    }
    for j in 0..10 {
        // strand grooves across the crown
        let a = (-70.0 + 140.0 * j as f64 / 9.0).to_radians();
        let q0 = pp(v(0.2 * a.sin(), -0.8, 2.25));
        let q1 = pp(v(1.9 * a.sin(), 0.6 + 0.5 * a.cos(), 1.0));
        f.sub(Tube::new(&[q0, (q0 + q1) / 2.0 + up * 0.25 * hs, q1], &vec![0.06 * hs; 3], false), 0.03);
    }
    // torc at the throat
    let nc = jt.neck + jt.rc * v(0.0, -0.15, 0.3) * s;
    f.add(Ring(nc, (jt.rc * v(0.0, 0.25, 1.0)).unit(), 1.55 * s, cfg.r_feature(0.26 * s)), 0.06);
    for sx in [-1.0, 1.0] {
        f.add(Sphere(nc + jt.rc * v(sx * 0.55, -1.45, -0.05) * s, cfg.r_feature(0.38 * s)), 0.05); // terminals
    }
    // hands: left fist round the handle bar, right fist round the spear
    f.apply_each(&{
        let (a, b) = pose::fist(cfg, bar_c, sd, jt.rh * v(0.0, 0.2, 1.0), s * 1.02);
        a.into_iter().chain(b).collect::<Vec<_>>()
    });
    let ws = jt.wrist[1.0];
    f.add(Cone(ws, bar_c + (ws - bar_c) * 0.25, 0.7 * s, 0.75 * s), 0.3); // wrist into the fist
    let butt = v(-10.6, -2.6, zz(G - 0.2));
    let stip = v(-9.3, -4.2, zz(49.0));
    let ax = (stip - butt).unit();
    let hand_r = butt + ax * ((zz(G + 21.0) - butt[2]) / ax[2]);
    f.apply_each(&{
        let (a, b) = pose::fist(cfg, hand_r, ax, v(-1.0, 0.3, 0.0).unit(), s * 1.02);
        a.into_iter().chain(b).collect::<Vec<_>>()
    });
    f.add(Cone(jt.wrist[-1.0], hand_r + (jt.wrist[-1.0] - hand_r) * 0.3, 0.7 * s, 0.75 * s), 0.3);
    // bronze bracers on both forearms
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let (a0, a1) = (el + (wr - el) * 0.45, el + (wr - el) * 0.98);
        f.add(Cone(a0, a1, 0.98 * s, 0.86 * s), 0.08);
        for t in [0.0, 1.0] {
            let q = a0 + (a1 - a0) * t;
            f.add(Ring(q, (a1 - a0).unit(), (0.98 - 0.12 * t) * s, cfg.r_feature(0.12 * s)), 0.03);
        }
        for j in 0..3 {
            // spiral tooling
            let q = a0 + (a1 - a0) * (0.25 + 0.25 * j as f64);
            f.sub(Ring(q, (a1 - a0).unit(), (0.96 - 0.12 * (0.25 + 0.25 * j as f64)) * s + 0.08, 0.06 * s), 0.02);
        }
    }
    // the pleated, belted kilt
    let pc = jt.pelvis;
    f.add(
        Gown::new(
            Dress {
                c: v(pc[0], pc[1] + 0.1, pc[2] + 0.8 * s),
                rx: 3.3 * s,
                ry: 2.45 * s,
                z_top: pc[2] + 1.2 * s,
                z_bot: pc[2] - 5.6 * s,
                flare: 0.2,
                folds: (0.3, 16.0),
                hem_amp: 0.25,
                bead: cfg.pick(0.32, 0.5),
                back_bulge: 0.0,
            },
            0.0,
            seed,
            0.0,
            (0.0, 0.0),
        ),
        0.3,
    );
    let bz = pc + jt.rp * v(0.0, 0.0, 1.25) * s;
    f.add(Ring(bz, (jt.rp * v(0.0, 0.0, 1.0)).unit(), 3.0 * s, 0.42 * s), 0.12); // belt
    // buckle ring
    f.add(Ring(bz + jt.rp * v(0.0, -2.6, 0.0) * s, (jt.rp * v(0.0, -1.0, 0.0)).unit(), 0.6 * s, cfg.r_feature(0.16 * s)), 0.03);
    // the heavy cloak: a curved shell hanging down the back, pinned with a ring brooch
    let cc = pcc(v(0.0, 0.2, -3.2));
    let cr = v(4.5, 3.4, 10.5) * s;
    let shell = Diff(
        Ellipsoid(cc + v(0.0, 0.25, 0.0), cr, M3::ID),
        Ellipsoid(cc + v(0.0, -0.55, 0.3), cr - v(1.0, 1.0, 0.3) * cfg.pick(1.25, 1.6), M3::ID),
        0.2,
    );
    let shell = Inter(shell, Plane(pcc(v(0.0, 0.1, 0.0)), v(0.0, -1.0, 0.0).unit()), 0.2); // keep only the back half
    let shell = Inter(shell, Plane(v(0.0, 0.0, zz(G + 8.5)), v(0.0, 0.0, -1.0).unit()), 0.2); // hem
    let shell = Inter(shell, Plane(pcc(v(0.0, 0.0, 2.7)), (jt.rc * v(0.0, 0.0, 1.0)).unit()), 0.4); // neckline
    let nzc = Noise3::new(1.6, seed + 7);
    f.add(
        Displace(
            shell,
            move |p: V3| 0.35 * (p[0] * 1.3 + 0.4 * nzc.at(p)).sin() + 0.08 * nzc.at(v(p[0] * 2.0, p[1] * 2.0, p[2])),
            0.45,
        ),
        0.35,
    );
    for sx in [-1.0, 1.0] {
        // cloak over the shoulders
        f.add(Ellipsoid(jt.sh[sx] + jt.rc * v(sx * 0.2, 0.5, 0.9) * s, v(1.5, 1.5, 0.6) * s, jt.rc), 0.4);
    }
    let br = pcc(v(-2.2, -2.35, 1.3));
    f.add(Ring(br, (jt.rc * v(0.0, -1.0, 0.2)).unit(), 0.75 * s, cfg.r_feature(0.17 * s)), 0.04); // ring brooch
    // pin
    f.add(
        Cone(
            br + jt.rc * v(-1.1, -0.1, 0.4) * s,
            br + jt.rc * v(1.2, -0.1, -0.5) * s,
            cfg.r_feature(0.13 * s),
            cfg.r_feature(0.13 * s),
        ),
        0.03,
    );
    // sinew on the forearms and calves, and coarse skin
    let tex = Noise3::new(1.3, seed + 3);
    f.ripple(0.45, |p| 0.05 * tex.at(p));
    // the great spear, grounded beside him
    f.add(Tube::new(&[butt, butt + ax * 2.0, stip - ax * 5.5], &[cfg.r_haft(0.72), 0.7, 0.62], false), 0.05);
    f.add(Cone(butt, butt + ax * 1.6, 0.85, 0.78), 0.04); // bronze butt-ferrule
    let so = stip - ax * 5.5;
    f.add(Cone(so - ax * 0.4, so + ax * 1.1, 0.8, 0.66), 0.05); // socket
    for j in 0..2 {
        f.add(Ring(so + ax * (0.2 + 0.5 * j as f64), ax.unit(), 0.72, cfg.r_feature(0.13)), 0.02);
    }
    let bw = ax.cross(v(0.0, 1.0, 0.0)).unit();
    let bf = bw.cross(ax);
    let blade_t = cfg.pick(0.5, 0.7);
    // leaf-shaped blade
    f.add(Diff(Ellipsoid(so + ax * 3.1, v(1.45, blade_t, 3.6), M3([bw, bf, ax])), Plane(so + ax * 0.6, (-ax).unit()), 0.0), 0.12);
    f.add(Cone(so + ax * 0.8, stip - ax * 0.2, 0.38, cfg.pick(0.2, 0.45)), 0.08); // midrib
    let head_top = pp(v(0.0, 0.45, 2.6))[2] - hh;
    if cfg.fdm {
        f.map(|_, d| d - 0.15);
    }
    // clip to the ground and the base disk
    f.floor(hh + G - 0.4);
    f.within(r_top - 0.3);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // the scorched shore: rock slabs, cracks, a blasted stump, a dropped shield, loose stones
    let mut gr = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(16.0)), cfg.vox(0.12));
    let gn = &Noise3::new(2.0, seed + 11);
    gr.add(Displace(Ellipsoid(v(0.0, 0.0, zz(G - 1.4)), v(r_top, r_top, 1.4), M3::ID), move |p: V3| 0.18 * gn.at(p), 0.2), 0.0);
    for [x, y, a, sxx, sy, sz] in [
        [14.5, 9.0, 30.0, 4.2, 3.0, 2.2],
        [-15.5, 8.5, -20.0, 4.6, 3.4, 2.6],
        [9.0, 16.0, 70.0, 3.0, 2.4, 1.5],
        [-17.0, -6.0, 50.0, 2.8, 2.2, 1.6],
    ] {
        gr.add(
            Displace(
                Ellipsoid(v(x, y, zz(G)), v(sxx, sy, sz), rot(0.0, 0.0, a)),
                crag(Noise3::new(1.3, ((seed as i64) + x as i64) as u64)),
                0.5,
            ),
            0.4,
        );
    }
    for V3([x, y, r]) in [v(6.0, 9.5, 0.9), v(-6.5, -13.0, 0.7), v(17.5, -3.5, 0.8), v(-12.0, 15.0, 0.75), v(2.0, 19.5, 0.6)] {
        gr.add(
            Displace(Sphere(v(x, y, zz(G + 0.15)), r), move |p: V3| 0.12 * gn.at(v(p[0] * 2.0, p[1] * 2.0, p[2] * 2.0)), 0.14),
            0.15,
        );
    }
    // cracks fanning out over the ground in front of him, where the gaze has fallen
    for j in 0..7 {
        let mut a = (-90.0 + (j as f64 - 3.0) * 18.0 + rng.uniform(-5.0, 5.0)).to_radians();
        let mut p = v(rng.uniform(-2.0, 2.0), -7.0, zz(G + 0.05));
        let mut pts = vec![p];
        for _ in 0..5 {
            a += rng.uniform(-20.0, 20.0).to_radians();
            p = p + v(a.cos(), a.sin(), 0.0) * rng.uniform(2.6, 3.4);
            pts.push(p);
        }
        let pts = pts.iter().copied().filter(|&q| q[0].hypot(q[1]) < r_top - 1.6).map(|q| q).collect::<Vec<_>>();
        if pts.len() >= 2 {
            gr.sub(Tube::new(&pts, &[[vec![0.32], vec![0.22; pts.len() - 2]].concat(), vec![0.12]].concat(), false), 0.08);
        }
    }
    // the blasted tree stump: a split, charred trunk with broken limbs
    let sb = v(7.5, -12.5, zz(G - 0.3));
    let bark = Noise3::new(0.5, seed + 13);
    let trunk_top = sb + v(-0.8, -0.4, 10.5);
    gr.add(
        Displace(
            Cone(sb, trunk_top, 2.2, 1.25),
            move |p: V3| 0.18 * ((p[1] - sb[1]).atan2(p[0] - sb[0]) * 9.0 + 0.6 * bark.at(p)).sin(),
            0.2,
        ),
        0.2,
    );
    for j in 0..4 {
        // roots
        let a = (30.0 + 90.0 * j as f64).to_radians();
        let d = v(a.cos(), a.sin(), 0.0);
        gr.add(Cone(sb + d * 1.4 + v(0.0, 0.0, 1.0), sb + d * 4.2 + v(0.0, 0.0, -0.2), 0.9, cfg.r_feature(0.35)), 0.3);
    }
    for j in 0..3 {
        // splintered top
        let a = (40.0 + 120.0 * j as f64).to_radians();
        let d = v(a.cos(), a.sin(), 0.0);
        gr.add(Cone(trunk_top + d * 0.5, trunk_top + d * 0.7 + v(0.0, 0.0, 1.4 + 0.6 * j as f64), 0.55, cfg.r_feature(0.2)), 0.1);
    }
    for [h0, a, ll, el] in [[5.8_f64, 140.0_f64, 4.5_f64, 35.0_f64], [8.2, 20.0, 3.6, 50.0], [3.6, 260.0, 3.0, 20.0]] {
        // broken limbs
        let p0 = sb + (trunk_top - sb) * (h0 / 10.5);
        let d =
            v(a.to_radians().cos() * el.to_radians().cos(), a.to_radians().sin() * el.to_radians().cos(), el.to_radians().sin());
        let p1 = p0 + d * ll;
        gr.add(Cone(p0, p1, 0.75, cfg.r_feature(0.42)), 0.2);
        gr.add(Cone(p1, p1 + (d + v(0.0, 0.0, 0.6)).unit() * 1.2, cfg.r_feature(0.42), cfg.r_feature(0.2)), 0.06);
    }
    // a warrior's round shield dropped on the ground, face up, scorched
    let sc = v(-8.5, -13.5, zz(G + 0.45));
    let sn = v(0.15, -0.1, 1.0).unit();
    let us = sn.cross(v(1.0, 0.0, 0.0)).unit();
    gr.add(Ellipsoid(sc - sn * 0.15, v(4.6, 4.6, cfg.pick(0.6, 0.75)), M3([us.cross(sn), us, sn])), 0.05);
    gr.add(Ring(sc + sn * 0.2, sn.unit(), 4.45, cfg.pick(0.45, 0.6)), 0.06); // rim
    gr.add(Sphere(sc + sn * 0.35, 1.25), 0.15); // boss
    for j in 0..8 {
        // rivets
        let a = 2.0 * PI * j as f64 / 8.0;
        let u = sn.cross(v(1.0, 0.0, 0.0)).unit();
        let vv = sn.cross(u);
        gr.add(Sphere(sc + sn * 0.3 + (u * a.cos() + vv * a.sin()) * 3.6, cfg.r_feature(0.3)), 0.03);
    }
    // a crack across it
    gr.sub(Tube::new(&[sc + v(-3.0, 2.0, 0.55), sc + v(0.5, 0.4, 0.6), sc + v(2.5, -3.0, 0.5)], &vec![0.12; 3], false), 0.03);
    if cfg.fdm {
        gr.map(|_, d| d - 0.2);
    }
    gr.floor(hh - 0.6);
    gr.within(r_top - 0.3);
    gr.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m_gr = gr.to_solid()?;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&m_gr).union(&m_fig), &[("head_top", head_top)])
}

//! Fear gorta, Medium, 25 mm base: the "man of hunger" of Irish folklore, a phantom of famine who wanders
//! the roads and the fields in the shape of a starving old man, so thin his bones show through his skin, begging
//! alms from those he meets. Whoever shares food with him is rewarded with good fortune; whoever turns him away
//! is cursed with ill luck. Some tellings tie him to the féar gortach, the "hungry grass", a cursed patch of
//! ground (said to grow where a famine victim lies unburied) that strikes anyone who walks over it with sudden,
//! crippling hunger. Here he stands at the edge of a blighted potato field, stooped over a blackthorn stick,
//! holding out an empty hand for a crust.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::common::grounded;
use crate::kits::garb::{Dress, Gown};
use crate::kits::pose::{Pose, Sides};
use crate::kits::undead::spline;
use crate::kits::{claws, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const STICK_FOOT: [f64; 2] = [-4.3, -5.0];
const BASKET: [f64; 2] = [6.4, -3.2];
const STONE: [f64; 2] = [-6.8, -1.2];
/// A rough lump: a clod, a potato or a stone.
fn lump(f: &mut Field, c: V3, r: f64, nz: &Noise3, k: f64, flat: f64) {
    f.add(
        Displace(
            Ellipsoid(c, v(r, r * 0.8, r * flat), M3::ID),
            |p: V3| 0.13 * r * nz.at(v(p[0] * 2.0, p[1] * 2.0, p[2] * 2.0)),
            0.2 * r,
        ),
        k,
    );
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1909;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.1, 0.11));
    let zz = |z: f64| hh + z;
    let gg = hh + 0.15;
    let mut rng = Rng::new(seed);
    let nz = Noise3::new(0.7, seed);
    let hand_beg = v(3.0, -6.4, zz(15.4));
    let stick_top = v(-3.9, -4.4, zz(15.2));
    let pose = Pose {
        scale: 1.0,
        pelvis: v(0.0, 1.0, zz(13.3)),
        pelvis_rot: v(6.0, 0.0, 4.0),
        chest_rot: v(24.0, 0.0, 2.0),
        head_rot: v(-28.0, 0.0, -6.0),
        head_scale: 1.08,
        span_mul: 0.92,
        ankle: Sides(v(-1.5, -0.4, zz(1.3)), v(1.4, 1.1, zz(1.3))),
        knee_pole: Sides(v(-0.2, -1.0, 0.0), v(0.25, -1.0, 0.0)),
        hand: Sides(stick_top + v(0.0, 0.0, -0.9), hand_beg),
        elbow_pole: Sides(v(-1.0, 0.6, -0.4), v(1.0, 0.4, -0.7)),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, rc, rp) = (jt.s, jt.rc, jt.rp);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(29.0)), h);
    let mut ops = pose::torso(&jt, 0.0, 0.82);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.78, true));
        ops.extend(pose::leg(&jt, sx, 0.62));
    }
    // his own face below
    let (hb, _) = pose::head(cfg, &jt, false, false, 0.78, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    f.apply_ops(&ops);
    let (rh, hs) = (jt.rh, jt.hs);
    let (up_h, fwd_h) = (rh * v(0.0, 0.0, 1.0), rh * v(0.0, -1.0, 0.0));
    let (up_c, _) = (rc * v(0.0, 0.0, 1.0), rc * v(0.0, -1.0, 0.0));
    let pc = |q: V3| jt.chest + rc * (q * s);
    let ppp = |q: V3| jt.pelvis + rp * (q * s);
    // the skull under the skin
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(pp(v(sx * 0.6, -2.28, -0.02)), 0.46 * hs), 0.14); // deep sockets
        f.add(Sphere(pp(v(sx * 0.6, -1.96, -0.06)), 0.27 * hs), 0.04); // staring eyes
        f.add(Ellipsoid(pp(v(sx * 0.6, -2.0, 0.2)), v(0.34, 0.18, 0.15) * hs, rh), 0.05); // thin lids, raised
        f.sub(Sphere(pp(v(sx * 1.28, -1.72, -1.0)), 0.55 * hs), 0.2); // hollow cheeks
        f.sub(Sphere(pp(v(sx * 1.8, -0.75, 0.5)), 0.46 * hs), 0.2); // hollow temples
        f.add(Ellipsoid(pp(v(sx * 1.02, -1.82, -0.35)), v(0.46, 0.38, 0.3) * hs, rh), 0.08); // jutting cheekbones
        // big ears standing out from the shrunken head
        let e0 = pp(v(sx * 1.88, 0.2, -0.35));
        let me = rh * rot(0.0, 0.0, -sx * 32.0);
        f.add(Ellipsoid(e0 + rh * v(sx * 0.15, 0.0, 0.0) * hs, v(cfg.pick(0.36, 0.48), 0.62, 0.95) * hs, me), 0.1);
        if !cfg.fdm {
            f.sub(Sphere(e0 + rh * v(sx * 0.62, -0.12, 0.0) * hs, 0.26 * hs), 0.06); // ear hollow
        }
    }
    f.add(Ellipsoid(pp(v(0.0, -1.98, 0.48)), v(1.35, 0.4, 0.32) * hs, rh), 0.25); // brow ridge over the sockets
    let nose = spline(&[pp(v(0.0, -2.2, 0.2)), pp(v(0.0, -2.62, -0.35)), pp(v(0.0, -2.72, -0.85)), pp(v(0.0, -2.45, -1.0))], 3);
    // long thin nose
    f.add(Tube::new(&nose, &linspace(0.24 * hs, cfg.r_feature(0.17), nose.len()).collect::<Vec<_>>(), false), 0.1);
    f.sub(Ellipsoid(pp(v(0.0, -2.1, -1.75)), v(0.5, 0.35, 0.36) * hs, rh), 0.08); // the mouth hanging open
    // thin lip
    f.add(
        Tube::new(
            &[pp(v(-0.6, -2.0, -1.42)), pp(v(0.0, -2.22, -1.38)), pp(v(0.6, -2.0, -1.42))],
            &vec![cfg.r_feature(0.12 * hs); 3],
            false,
        ),
        0.05,
    );
    for sx in [-0.28, 0.0, 0.3] {
        // a few long teeth left in the upper jaw
        let b = pp(v(sx, -2.12, -1.45));
        f.add(Cone(b, b - up_h * 0.42 * hs, cfg.r_feature(0.1 * hs), cfg.r_feature(0.07)), 0.02);
    }
    for sx in [-1.0, 1.0] {
        // cheek-to-jaw hollows
        f.sub(Sphere(pp(v(sx * 1.0, -1.35, -1.95)), 0.36 * hs), 0.15);
    }
    // bald crown; a few lank strands round the back and sides
    let lank = |p: V3| 0.05 * nz.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 3.0));
    for j in 0..9 {
        let a = (-115.0 + 230.0 * j as f64 / 8.0).to_radians();
        let r0 = pp(v(1.95 * a.sin(), 0.3 + 2.0 * a.cos(), -0.15));
        let mut out = (r0 - jt.head).unit();
        out[2] = 0.0;
        let ln = 2.6 + rng.uniform(-0.4, 0.7);
        let qq = spline(&[r0, r0 + out * 0.35 - up_h * 0.8, r0 + out * 0.55 - up_h * ln], 2);
        f.add(
            Displace(
                Tube::new(
                    &qq,
                    &linspace(cfg.pick(0.3, 0.56), cfg.r_feature(cfg.pick(0.16, 0.5)), qq.len()).collect::<Vec<_>>(),
                    false,
                ),
                lank,
                0.05,
            ),
            0.1,
        );
    }
    // thin straggling beard
    for j in 0..7 {
        let a = -1.0 + 2.0 * j as f64 / 6.0;
        let r0 = pp(v(a * 1.05, -1.55 + 0.4 * a.abs(), -1.95 + 0.25 * a.abs()));
        let end = pp(v(a * 0.8, -1.85, -3.4 - rng.uniform(0.0, 0.8) - 0.5 * (1.0 - a.abs())));
        let qq = spline(&[r0, (r0 + end) / 2.0 + fwd_h * 0.15, end], 3);
        f.add(
            Displace(
                Tube::new(
                    &qq,
                    &linspace(cfg.pick(0.25, 0.54), cfg.r_feature(cfg.pick(0.13, 0.5)), qq.len()).collect::<Vec<_>>(),
                    false,
                ),
                lank,
                0.04,
            ),
            0.08,
        );
    }
    // stringy neck: two tendons and a jutting collarbone
    for sx in [-1.0, 1.0] {
        let a0 = pp(v(sx * 1.25, -0.2, -1.6));
        let a1 = pc(v(sx * 0.45, -1.7, 2.1));
        f.add(Cone(a0, a1, cfg.pick(0.32, 0.45), cfg.pick(0.28, 0.42)), 0.15);
        let (c0, c1) = (pc(v(sx * 0.4, -1.85, 2.0)), pc(v(sx * 3.4, -0.9, 2.45)));
        f.add(Cone(c0, c1, cfg.pick(0.32, 0.45), cfg.pick(0.3, 0.45)), 0.12); // collarbone
        f.sub(Sphere(pc(v(sx * 1.9, -1.75, 1.7)), 0.55 * s), 0.2); // hollow above the collarbone
    }
    // the sunken chest: ribs standing out through the open shirt, a hollow belly
    f.sub(Ellipsoid(ppp(v(0.0, -2.1, 2.5)), v(1.9, cfg.pick(0.8, 0.6), 1.5) * s, rp), 0.6); // hollow belly
    for i in 0..6 {
        // ribs: arcs round the front of the ribcage, sloping down from the sternum
        let zc = 1.35 - 0.62 * i as f64;
        let rx = 2.55 + 0.25 * (i as f64 * 0.6).sin();
        for sx in [-1.0, 1.0] {
            let qq = linspace(0.2, 1.35, 7)
                .map(|a| pc(v(sx * rx * a.sin(), -2.05 * a.cos() - 0.1, zc - 0.55 * a)))
                .collect::<Vec<_>>();
            f.add(Tube::new(&qq, &vec![cfg.pick(0.3, 0.52); qq.len()], false), 0.12);
        }
    }
    f.add(Cone(pc(v(0.0, -2.0, 1.6)), pc(v(0.0, -2.0, -1.4)), cfg.pick(0.32, 0.42), cfg.pick(0.3, 0.4)), 0.15); // sternum
    // the torn shirt: two hanging panels at the sides of the chest, a ragged hem over the hips
    for sx in [-1.0, 1.0] {
        let qq = vec![
            pc(v(sx * 2.55, -1.7, 2.2)),
            pc(v(sx * 2.95, -1.3, 0.0)),
            ppp(v(sx * 2.75, -1.6, 1.6)),
            ppp(v(sx * 2.6, -1.7, 0.2)),
        ];
        f.add(Tube::new(&spline(&qq, 3), &vec![0.75 * s; spline(&qq, 3).len()], false), 0.4);
    }
    // the frieze coat: over the shoulders and back, sleeves torn off at the elbow, skirt in rags to the knees
    let chest = jt.chest;
    f.add(Ellipsoid(chest + up_c * 1.5 + rc * v(0.0, 0.75, 0.0) * s, v(3.9, 2.4, 2.4) * s, rc), 0.7);
    for sx in [-1.0, 1.0] {
        let (sh, el) = (jt.sh[sx], jt.elbow[sx]);
        f.add(Cone(sh, el + (sh - el) * 0.1, 1.22 * s, 0.98 * s), 0.3); // sleeve
        for j in 0..4 {
            // ragged sleeve end at the elbow
            let ang = 2.0 * PI * j as f64 / 4.0 + 0.4 * sx;
            let d = (el - sh).unit();
            let e1 = d.cross(v(0.0, 0.0, 1.0)).unit();
            let e2 = e1.cross(d);
            let q = el + (sh - el) * 0.12 + (e1 * ang.cos() + e2 * ang.sin()) * 0.85 * s;
            f.add(Cone(q, q + d * cfg.pick(0.7, 0.9) + v(0.0, 0.0, -0.35), cfg.pick(0.36, 0.56), cfg.pick(0.3, 0.52)), 0.12);
        }
        // lapels: the coat front hanging open from the shoulders down past the shirt
        let qq = spline(
            &[
                pc(v(sx * 2.0, -1.4, 2.6)),
                pc(v(sx * 3.1, -1.05, 0.3)),
                ppp(v(sx * 3.15, -1.25, 1.3)),
                ppp(v(sx * 3.25, -1.0, -0.6)),
            ],
            3,
        );
        f.add(Tube::new(&qq, &linspace(0.6, 0.85, qq.len()).map(|q| q * s).collect::<Vec<_>>(), false), 0.35);
    }
    let pel = jt.pelvis;
    f.add(
        Gown::new(
            Dress {
                c: v(pel[0], pel[1] + 0.35, 0.0),
                rx: 3.15,
                ry: 2.55,
                z_top: pel[2] + 1.0,
                z_bot: zz(6.6),
                flare: 0.17,
                folds: (0.3, 11.0),
                hem_amp: 0.35,
                bead: cfg.pick(0.36, 0.45),
                back_bulge: 0.4,
            },
            cfg.pick(0.4, 0.2),
            seed,
            0.0,
            (0.0, 0.0),
        ),
        0.5,
    );
    f.add(Ellipsoid(v(pel[0], pel[1] + 0.4, zz(6.7)), v(2.8, 2.4, 0.9), M3::ID), 0.3); // solid under the hem, between the legs
    for j in 0..11 {
        // rags hanging from the hem
        let a = (-160.0 + 320.0 * j as f64 / 10.0 + rng.uniform(-7.0, 7.0)).to_radians();
        let rr = 3.15 + 0.17 * (pel[2] + 1.0 - zz(6.6));
        let q = v(pel[0] + a.sin() * rr * 0.95, pel[1] + 0.35 - a.cos() * rr * 0.8, zz(6.9));
        f.add(
            Cone(
                q,
                q + v(a.sin() * 0.35, -a.cos() * 0.3, -cfg.pick(1.1, 1.0) - rng.uniform(0.0, 0.6)),
                cfg.pick(0.4, 0.64),
                cfg.pick(0.3, 0.58),
            ),
            0.1,
        );
    }
    // the coat's back: from the shoulders down over the back to the skirt
    f.add(Ellipsoid(pc(v(0.0, 0.95, 0.4)), v(3.5, 1.95, 3.1) * s, rc), 0.6);
    f.add(Ellipsoid(ppp(v(0.0, 0.85, 2.1)), v(3.15, 1.95, 2.4) * s, rp), 0.6);
    for sx in [-1.0, 1.0] {
        // the sides, down from the armpits
        f.add(Ellipsoid(pc(v(sx * 2.75, 0.2, -0.6)), v(0.9, 1.6, 2.6) * s, rc), 0.5);
    }
    for (px, pz, a) in [(1.4, 0.4, 12.0), (-1.3, -1.8, -20.0)] {
        // patches sewn over the tears
        let q = pc(v(px, 2.75, pz));
        f.add(Ellipsoid(q, v(0.85, cfg.pick(0.3, 0.5), 0.7) * s, rc * rot(0.0, a, 0.0)), cfg.pick(0.05, 0.2));
        if !cfg.fdm {
            for d in [-1.0, 1.0] {
                // stitch line
                f.sub(Sphere(q + rc * v(d * 0.7, 0.25, 0.0) * s, 0.1), 0.03);
            }
        }
    }
    for j in 0..5 {
        // long folds down the back
        let x = -2.0 + j as f64;
        let qq = vec![pc(v(x, 2.0 - 0.1 * x.abs(), 1.4)), pc(v(x * 1.05, 2.05, -1.0)), ppp(v(x * 1.0, 2.15, 1.6))];
        f.add(Tube::new(&spline(&qq, 3), &vec![0.42 * s; spline(&qq, 3).len()], false), 0.4);
    }
    // the rope belt: a hank of rope round the waist, knotted, the ends hanging
    let bc = ppp(v(0.0, 0.3, 1.6));
    let bn = rp * v(0.0, 0.12, 1.0);
    f.add(Ring(bc, bn.unit(), 2.85, cfg.pick(0.34, 0.45)), 0.25);
    let kn = ppp(v(1.3, -2.55, 1.55));
    f.add(Sphere(kn, cfg.pick(0.5, 0.7)), 0.06);
    for dx in [0.0, 0.45] {
        f.add(
            Tube::new(
                &spline(&[kn, kn + v(dx, -0.25, -1.3), kn + v(dx + 0.15, -0.1, -2.6)], 2),
                &[cfg.pick(0.3, 0.56); 5],
                false,
            ),
            0.05,
        );
    }
    // knobbed knees and bony bare feet
    for sx in [-1.0, 1.0] {
        let (knee, an) = (jt.knee[sx], jt.ankle[sx]);
        f.add(Sphere(knee + jt.toe[sx].unit() * 0.45, 0.82 * s), 0.2); // knee cap
        f.add(Cone(knee, an, 0.55 * s, 0.4 * s), 0.15); // shin bone
        let fw = v(jt.toe[sx][0], jt.toe[sx][1], 0.0).unit();
        let sd = fw.cross(v(0.0, 0.0, 1.0));
        let mf = M3([sd, fw, v(0.0, 0.0, 1.0)]);
        f.add(Sphere(an, 0.58 * s), 0.12); // ankle knob
        f.add(Ellipsoid(v(an[0], an[1], gg + 0.4) + fw * 0.9, v(0.78, 1.9, 0.48), mf), 0.35); // foot
        f.add(Ellipsoid(v(an[0], an[1], gg + 0.55) - fw * 0.35, v(0.6, 0.6, 0.6), mf), 0.25); // heel
        for [t, l] in [[-0.5, 0.75], [-0.17, 0.65], [0.15, 0.6], [0.45, 0.5]] {
            // long bony toes
            let b = v(an[0], an[1], gg + 0.3) + fw * 2.25 + sd * t * 1.2 * sx;
            f.add(Cone(b, b + fw * l, cfg.pick(0.32, 0.4), cfg.pick(0.3, 0.38)), 0.08);
        }
        for t in [-0.3, 0.0, 0.3] {
            // tendons over the instep
            f.add(
                Cone(
                    an + sd * t * sx - fw * 0.1,
                    v(an[0], an[1], gg + 0.55) + fw * 2.1 + sd * t * 1.2 * sx,
                    cfg.pick(0.2, 0.3),
                    cfg.pick(0.18, 0.28),
                ),
                0.08,
            );
        }
    }
    // arms: bony bare forearms, the begging hand palm up, the right hand on the stick
    for side in [-1.0, 1.0] {
        f.add(Cone(jt.elbow[side], jt.wrist[side], 0.5 * s, cfg.pick(0.36, 0.5)), 0.15);
        f.add(Sphere(jt.elbow[side], 0.62 * s), 0.12); // sharp elbow
    }
    let mut hops = Vec::new();
    let wr = jt.wrist[1.0];
    let fw = (jt.hand[1.0] - jt.elbow[1.0]).zip(v(1.0, 1.0, 0.25), |a, b| a * b).unit();
    claws::hand(cfg, &mut hops, wr, fw, v(0.1, 0.0, 1.0), 1.1, 12.0, 16.0, cfg.pick(0.55, 0.75), 8.0);
    f.apply_each(&hops);
    // the blackthorn stick, knobbed and knotted, planted in front of him
    let sb = v(STICK_FOOT[0], STICK_FOOT[1], gg - 0.3);
    let sax = (stick_top - sb).unit();
    let qq = spline(
        &[sb, sb + (stick_top - sb) * 0.35 + v(0.2, 0.1, 0.0), sb + (stick_top - sb) * 0.7 + v(-0.15, 0.0, 0.0), stick_top],
        4,
    );
    f.add(
        Displace(
            Tube::new(&qq, &linspace(cfg.pick(0.42, 0.62), cfg.pick(0.5, 0.66), qq.len()).collect::<Vec<_>>(), false),
            |p: V3| 0.04 * nz.at(v(p[0] * 4.0, p[1] * 4.0, p[2] * 4.0)),
            0.05,
        ),
        0.05,
    );
    for t in [0.18, 0.33, 0.5, 0.64, 0.8] {
        // knots and snapped-off thorn stubs
        let q = sb + (stick_top - sb) * t;
        let d = sax.cross(rng.normal3(0.0, 1.0)).unit();
        f.add(Sphere(q + d * 0.25, cfg.pick(0.4, 0.5)), 0.1);
        f.add(
            Cone(q + d * 0.3, q + d * cfg.pick(0.8, 0.95) + sax * 0.2, cfg.pick(0.22, 0.55), cfg.r_feature(cfg.pick(0.08, 0.28))),
            0.04,
        );
    }
    f.add(Ellipsoid(stick_top + sax * 0.6, v(0.95, 0.85, 0.75), M3::ID), 0.15); // the knob
    let (mut body, det) = pose::fist(cfg, stick_top - sax * 0.5, sax, rc * v(-1.0, -0.3, 0.2), 0.95);
    body.extend(det);
    f.apply_ops(&body);
    // tendons on the back of the gripping hand into the forearm
    let head_top = pp(v(0.0, 0.25, 2.3))[2] - hh;
    // the lazy beds: potato ridges across the back of the base, haulms withered and fallen
    for (yr, x0, x1) in [(6.2, -9.0, 9.0), (2.4, 4.0, 9.6)] {
        let pts = linspace(x0, x1, 9).map(|x| v(x, yr + 0.35 * (x * 0.4).sin(), gg - 0.3)).collect::<Vec<_>>();
        let qr = spline(&pts, 3);
        f.add(
            Displace(
                Tube::new(&qr, &vec![1.7; qr.len()], false),
                |p: V3| 0.22 * nz.at(v(p[0] * 1.4, p[1] * 1.4, p[2] * 1.4)),
                0.3,
            ),
            0.6,
        );
        for x in linspace(x0 + 1.0, x1 - 1.0, if yr > 5.0 { 5 } else { 3 }) {
            // a withered haulm every so often
            let b = v(x + rng.uniform(-0.4, 0.4), yr + 0.35 * (x * 0.4).sin(), gg + 1.15);
            for _ in 0..3 {
                let ang = rng.uniform(0.0, 2.0 * PI);
                let d = v(ang.cos(), ang.sin(), 0.0);
                let e = b + d * 3.0;
                let d = if e[0].hypot(e[1]) > r_top - 0.8 { -d } else { d };
                // keep the haulm off the rim, where the clip would leave slivers
                let qh = spline(
                    &[b, b + d * 0.6 + v(0.0, 0.0, 1.1), b + d * 1.7 + v(0.0, 0.0, 0.9), b + d * 2.4 + v(0.0, 0.0, 0.15)],
                    3,
                );
                f.add(
                    Tube::new(&qh, &linspace(cfg.pick(0.38, 0.5), cfg.pick(0.36, 0.46), qh.len()).collect::<Vec<_>>(), false),
                    0.06,
                );
                let e = qh[qh.len() - 1];
                // shrivelled leaf
                f.add(
                    Ellipsoid(
                        e + v(0.0, 0.0, 0.1),
                        v(cfg.pick(0.6, 0.7), cfg.pick(0.45, 0.55), cfg.pick(0.36, 0.46)),
                        rot(0.0, 0.0, ang.to_degrees()),
                    ),
                    0.08,
                );
            }
        }
    }
    for [px, py] in [[-3.8, 3.6], [-1.2, 4.0], [6.6, 0.4], [3.4, 4.0]] {
        // rotten potatoes turned up in the furrow
        lump(&mut f, v(px, py, hh + 0.05), rng.uniform(0.55, 0.75), &nz, 0.1, 0.7);
        if !cfg.fdm {
            f.sub(Sphere(v(px + 0.2, py - 0.2, gg + 0.85), 0.22), 0.05); // rot hole
        }
    }
    // tufts of the hungry grass at his feet
    for [gx, gy] in [[2.8, -2.4], [-0.4, -6.4], [-6.2, -4.4], [5.2, -6.2], [-2.6, 1.6]] {
        f.add(
            Displace(
                Ellipsoid(v(gx, gy, hh), v(1.1, 1.0, 0.45), M3::ID),
                |p: V3| 0.1 * nz.at(v(p[0] * 2.0, p[1] * 2.0, p[2] * 2.0)),
                0.12,
            ),
            0.2,
        );
        for _ in 0..cfg.choose(7, 5) {
            let ang = rng.uniform(0.0, 2.0 * PI);
            let lean = v(ang.cos(), ang.sin(), 0.0);
            let b = v(gx, gy, hh + 0.2) + lean * rng.uniform(0.0, 0.35);
            let tip = b + lean * rng.uniform(0.5, 1.0) + v(0.0, 0.0, rng.uniform(1.3, 2.0));
            f.add(Cone(b, tip, cfg.pick(0.34, 0.5), cfg.r_feature(cfg.pick(0.06, 0.26))), 0.06);
        }
    }
    // the overturned skib: a shallow wicker basket upside down, and a field stone
    let bc0 = v(BASKET[0], BASKET[1], gg - 0.2);
    f.add(Ellipsoid(bc0, v(2.2, 2.0, 1.5), M3::ID), 0.2);
    if !cfg.fdm {
        // weave
        for j in 0..4 {
            f.sub(
                Ring(
                    bc0 + v(0.0, 0.0, 0.3 + 0.3 * j as f64),
                    UP,
                    (1.0 - ((0.3 + 0.3 * j as f64) / 1.5).powi(2)).max(0.2).sqrt() * 2.1,
                    0.08,
                ),
                0.03,
            );
        }
        for j in 0..10 {
            let a = 2.0 * PI * j as f64 / 10.0;
            f.sub(Cone(bc0 + v(2.15 * a.cos(), 1.95 * a.sin(), 0.1), bc0 + v(0.0, 0.0, 1.55), 0.07, 0.07), 0.03);
        }
    }
    f.add(Ring(bc0 + v(0.0, 0.0, 0.15), UP, 2.15, cfg.pick(0.3, 0.4)), 0.05); // rim
    lump(&mut f, v(STONE[0], STONE[1], hh - 0.1), 1.25, &nz, 0.2, 0.6);
    // clip to the base
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = grounded(f.to_solid()?, 1.0, hh);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}

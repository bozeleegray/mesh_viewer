//! Likho, Medium, 25 mm base: the one-eyed bringer of misfortune of Slavic folklore ("Likho Odnoglazoye",
//! One-eyed Likho), evil fate in the shape of a tall, gaunt old woman in black with a single great eye, who lives
//! in the depths of the forest. In the East Slavic tale a man who has never known sorrow goes looking for it and
//! finds her hut; he gets away by a trick, but on the forest path he sees an axe with a golden haft standing in a
//! tree. He grasps it, his hand sticks fast, and he has to cut it off to escape her. Here she comes stooping up
//! behind that lure, one long arm stretched out over it to seize the next traveller, the other crooked back with
//! its fingers spread.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::common::grounded;
use crate::kits::garb::{Dress, Gown};
use crate::kits::pose::{Pose, Sides};
use crate::kits::undead::spline;
use crate::kits::{claws, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const STUMP: [f64; 2] = [-4.9, -5.6];
const SHOE: [f64; 2] = [5.6, -6.6];
const BRIAR: [f64; 2] = [6.6, 5.6];
pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1313;
    let diam = 25.0;
    let (rrr, hhh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.1, 0.11));
    let at_z = |z: f64| hhh + z;
    let gg = hhh + 0.15;
    let mut rng = Rng::new(seed);
    let nz = Noise3::new(0.7, seed);
    let pose = Pose {
        scale: 1.0,
        pelvis: v(0.8, 1.9, at_z(14.6)),
        pelvis_rot: v(8.0, 0.0, -6.0),
        chest_rot: v(26.0, 0.0, -4.0),
        head_rot: v(-32.0, 0.0, 8.0),
        head_scale: 1.2,
        span_mul: 0.9,
        arm_mul: 1.16,
        ankle: Sides(v(-0.6, 1.0, at_z(1.3)), v(2.2, 2.4, at_z(1.3))),
        hand: Sides(v(-3.9, -9.3, at_z(17.6)), v(7.4, -3.4, at_z(20.6))),
        elbow_pole: Sides(v(-1.0, 0.2, -0.5), v(0.7, 0.6, -1.0)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, rc, rp, rhh, hs) = (jt.s, jt.rc, jt.rp, jt.rh, jt.hs);
    let mut f = Field::new(v(-rrr - 1.5, -rrr - 2.5, hhh - 0.7), v(rrr + 1.5, rrr, at_z(31.5)), h);
    let mut ops = pose::torso(&jt, 0.0, 0.84);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.76, true));
    }
    // her own face below
    let (hb, _) = pose::head(cfg, &jt, false, false, 0.76, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    f.apply_ops(&ops);
    let (up_h, fwd_h) = (rhh * v(0.0, 0.0, 1.0), rhh * v(0.0, -1.0, 0.0));
    let pc = |q: V3| jt.chest + rc * (q * s);
    let ppp = |q: V3| jt.pelvis + rp * (q * s);
    let ee = |q: V3, r: V3, mm: Option<M3>| Ellipsoid(pp(q), r * hs, mm.map_or(rhh, |mm| rhh * mm));
    let cloth = |p: V3| 0.05 * nz.at(v(p[0] * 1.6, p[1] * 1.6, p[2] * 1.6));
    // face: the one great eye in the middle
    let ez = 0.3;
    f.add(ee(v(0.0, -1.55, ez), v(1.55, 0.8, 1.35), None), 0.35); // the swelling round the socket
    f.sub(ee(v(0.0, -2.45, ez), v(1.24, 0.66, 0.98), None), 0.12);
    f.add(Sphere(pp(v(0.0, -1.5, ez)), 1.02 * hs), 0.02); // the eyeball
    let ic = pp(v(0.0, -2.41, ez - 0.04));
    f.add(Ring(ic, fwd_h.unit(), 0.47 * hs, cfg.pick(0.1, 0.15) * hs), 0.03); // iris ring
    f.sub(Sphere(pp(v(0.0, -2.56, ez - 0.04)), 0.27 * hs), 0.03); // pupil
    for [sgn, drop] in [[1.0, 0.8], [-1.0, 0.78]] {
        // heavy upper and lower lids
        for [j, rr] in [[0.0, 0.2], [1.0, 0.15]] {
            let qq = linspace(-1.2, 1.2, 9)
                .map(|x| pp(v(x, -2.28 + 0.36 * x * x + 0.12 * j, ez + sgn * (drop + 0.26 * j) * (1.0 - 0.5 * x * x))))
                .collect::<Vec<_>>();
            f.add(Tube::new(&qq, &vec![(rr * hs).max(cfg.pick(0.14, 0.24)); 9], false), 0.07);
        }
    }
    for j in 0..3 {
        // furrows over the eye
        let zz = ez + 1.42 + 0.4 * j as f64;
        let qq = linspace(-0.85, 0.85, 7)
            .filter_map(|x| f.surface_point(pp(v(0.0, 0.0, 0.0)), rhh * v(x, -2.0, zz - 0.2 * x * x), 40.0))
            .collect::<Vec<_>>();
        f.add(Tube::new(&qq, &vec![cfg.pick(0.13, 0.2) * hs; 7], false), 0.05);
    }
    let nose = spline(&[pp(v(0.0, -2.05, -0.6)), pp(v(0.0, -2.7, -0.85)), pp(v(0.03, -3.0, -1.12)), pp(v(0.03, -2.9, -1.45))], 3);
    // long drooping nose
    f.add(Tube::new(&nose, &linspace(0.36 * hs, cfg.r_feature(0.24), nose.len()).collect::<Vec<_>>(), false), 0.12);
    for sx in [-1.0, 1.0] {
        f.add(Sphere(pp(v(sx * 0.32, -2.38, -1.2)), 0.23 * hs), 0.1); // nostril wings
        f.add(ee(v(sx * 1.12, -1.7, -0.62), v(0.45, 0.42, 0.28), None), 0.12); // cheekbones
        f.sub(Sphere(pp(v(sx * 1.3, -1.62, -1.35)), 0.42 * hs), 0.3); // hollow cheeks
        // creases from nose to mouth
        f.sub(
            Tube::new(
                &[pp(v(sx * 0.62, -2.1, -1.15)), pp(v(sx * 0.95, -1.95, -1.55)), pp(v(sx * 1.02, -1.7, -2.1))],
                &vec![0.13 * hs; 3],
                false,
            ),
            0.1,
        );
    }
    f.add(ee(v(0.0, -1.75, -1.95), v(0.95, 0.42, 0.55), None), 0.25); // the muzzle round the mouth
    f.sub(ee(v(0.0, -2.25, -2.0), v(0.86, 0.5, 0.3), None), 0.07); // wide lipless mouth
    for (x, l, dn) in
        [(-0.46, 0.3, 1.0), (-0.12, 0.36, 1.0), (0.34, 0.3, 1.0), (-0.28, 0.28, -1.0), (0.12, 0.3, -1.0), (0.5, 0.24, -1.0)]
    {
        let b = pp(v(x, -2.0 + 0.25 * x * x, -2.0 + dn * 0.3));
        // crooked teeth
        f.add(Cone(b, b - up_h * dn * l * hs, cfg.r_feature(0.15 * hs) * cfg.pick(1.0, 0.8), cfg.r_feature(0.1) * 0.8), 0.03);
    }
    f.add(Tube::new(&[pp(v(0.0, -1.75, -2.5)), pp(v(0.0, -2.25, -2.8))], &[0.55 * hs, 0.34 * hs], false), 0.2); // bony chin
    // shawl and gown
    f.add(Displace(Ellipsoid(pc(v(0.0, 0.75, 1.3)), v(3.75, 2.5, 2.3) * s, rc), cloth, 0.07), 0.7);
    f.add(Ellipsoid(pc(v(0.0, 0.7, -0.6)), v(3.1, 2.0, 3.4) * s, rc), 0.7);
    let pel = jt.pelvis;
    f.add(
        Gown::new(
            Dress {
                c: v(pel[0], pel[1] + 0.25, 0.0),
                rx: 2.75,
                ry: 2.3,
                z_top: pel[2] + 1.9,
                z_bot: gg + 0.3,
                flare: 0.17,
                folds: (0.36, 13.0),
                hem_amp: 0.25,
                bead: cfg.pick(0.32, 0.45),
                back_bulge: 0.6,
            },
            cfg.pick(0.45, 0.2),
            seed,
            0.0,
            (0.0, 0.0),
        ),
        0.7,
    );
    // solid down to the ground
    f.add(Cone(v(pel[0], pel[1] + 0.3, gg - 0.4), v(pel[0], pel[1] + 0.3, at_z(4.0)), 3.6, 3.2), 0.3);
    let (zt, zb) = (pel[2] + 1.9, gg + 0.3);
    for j in 0..15 {
        // rags of the hem trailing over the ground
        let a = 2.0 * PI * j as f64 / 15.0 + rng.uniform(-0.1, 0.1);
        let d = v(a.sin(), -a.cos(), 0.0);
        let rr = (2.75 * d[0].abs() + 2.3 * d[1].abs()) * 0.9 + 0.17 * (zt - zb);
        let q = v(pel[0], pel[1] + 0.25, 0.0) + d * rr;
        let ln = rng.uniform(1.1, 1.9);
        let tilt = (d - v(0.0, 0.0, 0.45)).unit();
        let sd = v(-d[1], d[0], 0.0);
        let mr = M3([sd, tilt, sd.cross(tilt)]);
        f.add(Displace(Ellipsoid(q + v(0.0, 0.0, gg + 0.45), v(rng.uniform(0.75, 1.15), ln, 0.42), mr), cloth, 0.07), 0.35);
    }
    // shawl points: a deep one down the back, tatters round the sides
    for j in 0..13 {
        let a = (-120.0 + 240.0 * j as f64 / 12.0).to_radians();
        let d = rc * v(a.sin(), a.cos(), 0.0);
        let top = jt.neck + d * 1.5 * s;
        let drop = 1.6 + 2.6 * a.cos().max(0.0).powi(2) + rng.uniform(-0.3, 0.6);
        let end = jt.chest + v(d[0] * 3.35, d[1] * 2.75, d[2] * 2.7) * s - rc * v(0.0, 0.0, drop);
        f.add(Displace(Cone(top, end, 0.75, cfg.pick(0.42, 0.55)), cloth, 0.07), 0.4);
    }
    // the shawl's front edges crossed on the breast
    for sx in [-1.0, 1.0] {
        let qq = spline(
            &[
                pc(v(sx * 2.1, -0.9, 2.9)),
                pc(v(sx * 1.3, -2.1, 1.2)),
                pc(v(-sx * 0.5, -2.45, -0.6)),
                ppp(v(-sx * 1.6, -2.1, 2.2)),
            ],
            4,
        );
        f.add(Tube::new(&qq, &linspace(0.62, 0.5, qq.len()).collect::<Vec<_>>(), false), 0.22);
    }
    f.add(Ring(ppp(v(0.0, 0.15, 2.2)), (rp * v(0.0, 0.1, 1.0)).unit(), 2.55, cfg.pick(0.34, 0.45)), 0.2); // cord at the waist
    // sleeves slit into tatters, bony forearms, long clawed hands
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        let mid = el + (wr - el) * 0.28;
        f.add(Displace(Cone(sh, el, 1.25 * s, 1.15 * s), cloth, 0.07), 0.4);
        f.add(Displace(Cone(el, mid, 1.12 * s, 1.35 * s), cloth, 0.07), 0.3);
        let ax = (wr - el).unit();
        let e1 = ax.cross(v(0.0, 0.0, 1.0)).unit();
        let e2 = e1.cross(ax); // points up, so the longest tatters hang from the under side
        for j in 0..8 {
            let a = 2.0 * PI * j as f64 / 8.0 + 0.3;
            let u = e1 * a.cos() + e2 * a.sin();
            let under = (-u[2]).max(0.0);
            let q = mid + u * 0.95 * s;
            let tip = q + ax * (0.9 - 0.4 * under) + v(0.0, 0.0, -0.5 - 3.2 * under - rng.uniform(0.0, 0.6) * under);
            f.add(
                Tube::new(
                    &spline(&[q - ax * 0.6, q + ax * 0.35, tip], 3),
                    &linspace(0.62, cfg.pick(0.32, 0.52), 7).collect::<Vec<_>>(),
                    false,
                ),
                0.2,
            );
        }
        f.add(Cone(mid, wr, 0.62 * s, cfg.pick(0.46, 0.55) * s), 0.15);
        f.add(Sphere(wr, cfg.pick(0.52, 0.6) * s), 0.12); // wrist bone
        for t in [-1.0, 1.0] {
            // tendons down the forearm
            f.add(Cone(mid + e1 * t * 0.35, wr + e1 * t * 0.2, cfg.pick(0.24, 0.32), cfg.pick(0.22, 0.3)), 0.1);
        }
    }
    let mut hops = Vec::new();
    let fw = (jt.hand[-1.0] - jt.elbow[-1.0]).unit();
    claws::hand(
        cfg,
        &mut hops,
        jt.wrist[-1.0],
        (fw + v(0.0, 0.0, -0.1)).unit(),
        v(0.25, 0.0, -1.0),
        1.25,
        17.0,
        20.0,
        cfg.pick(0.7, 0.6),
        12.0,
    );
    claws::hand(
        cfg,
        &mut hops,
        jt.wrist[1.0],
        v(0.25, -0.35, 1.0).unit(),
        v(-0.4, -1.0, 0.0),
        1.25,
        17.0,
        20.0,
        cfg.pick(0.7, 0.6),
        12.0,
    );
    f.apply_each(&hops);
    // hair: a parted cap over the crown, long lank strands past the shoulders and down the back
    let strand = |p: V3| 0.09 * nz.at(v(p[0] * 2.6, p[1] * 2.6, p[2] * 0.5));
    f.add(Displace(ee(v(0.0, 0.6, 0.55), v(1.98, 2.06, 2.08), None), strand, 0.12), 0.15);
    let n_h = 15;
    for layer in 0..2 {
        for j in 0..n_h {
            let a = (-128.0 + 256.0 * (j as f64 + 0.5 * layer as f64) / (n_h as f64 - 1.0)).to_radians();
            if a.abs() > 130.0_f64.to_radians() {
                continue;
            }
            let (c, sn) = (a.cos(), a.sin());
            let r0 = pp(v(0.35 * sn, 0.25 + 0.75 * c, 2.52)); // at the parting
            let r1 = pp(v(1.72 * sn, 0.4 + 1.85 * c, 1.55));
            let r2 = pp(v(2.12 * sn, 0.4 + 2.2 * c, 0.0));
            let side = 1.0 - c.abs();
            let out = v(r2[0] - jt.head[0], r2[1] - jt.head[1], 0.0).unit();
            let lift = 0.16 * ((j + layer) % 2) as f64 + rng.uniform(-0.05, 0.08); // locks lie over and under each other
            let (r1, r2) = (r1 + out * lift * 0.7, r2 + out * lift);
            let ln = 3.4 + 2.2 * c.max(0.0) + rng.uniform(-0.9, 1.6) + 0.7 * layer as f64;
            let r3 = r2 + out * (0.25 + 0.2 * side) - v(0.0, 0.0, ln * 0.5);
            let r4 = r2 + out * (0.55 + 0.6 * c.max(0.0)) - v(0.0, 0.0, ln)
                + v(rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25), 0.0 * rng.uniform(-0.25, 0.25));
            let qq = spline(&[r0, r1, r2, r3, r4], 4);
            // the tips had 0.2 mm in Python; they need 0.24 to stay under 1 % of thin walls
            let w = linspace(0.0, 1.0, qq.len())
                .map(|t| interp(t, &[0.0, 0.45, 1.0], &[cfg.pick(0.24, 0.34), cfg.pick(0.4, 0.5), cfg.pick(0.24, 0.48)]))
                .collect::<Vec<_>>();
            f.add(Displace(Tube::new(&qq, &w, false), strand, 0.12), 0.05);
        }
    }
    let head_top = pp(v(0.0, 0.4, 2.75))[2] - hhh;
    // the stump: flared roots, bark, a sloping cut with growth rings
    let sc = v(STUMP[0], STUMP[1], 0.0);
    let st = at_z(5.0);
    let bark = |p: V3| 0.14 * nz.at(v(p[0] * 1.8, p[1] * 1.8, p[2] * 0.35));
    f.add(Displace(Cone(sc + v(0.0, 0.0, gg - 0.5), sc + v(0.0, 0.0, st - 0.6), 2.75, 2.2), bark, 0.2), 0.15);
    for a in [20.0_f64, 95.0, 165.0, 235.0, 300.0] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let far = sc + d * 4.6;
        let lim = if far[0].hypot(far[1]) < r_top - 0.8 { 3.9 } else { 2.6 };
        let qq = spline(
            &[sc + d * 1.6 + v(0.0, 0.0, at_z(1.9)), sc + d * 2.7 + v(0.0, 0.0, gg + 0.6), sc + d * lim + v(0.0, 0.0, gg - 0.1)],
            3,
        );
        f.add(Displace(Tube::new(&qq, &linspace(0.85, 0.45, qq.len()).collect::<Vec<_>>(), false), bark, 0.2), 0.4);
    }
    let cutn = v(0.08, -0.16, 1.0).unit();
    let ct = sc + v(0.0, 0.0, st);
    let mm = M3([v(0.0, 1.0, 0.0).cross(cutn).unit(), cutn.cross(v(0.0, 1.0, 0.0).cross(cutn)).unit(), cutn]);
    f.sub(Cuboid(ct + cutn * 2.0, v(4.0, 4.0, 2.0), 0.0, mm), 0.08);
    if !cfg.fdm {
        for r in [0.5, 1.0, 1.5] {
            f.sub(Ring(ct, cutn.unit(), r, 0.09), 0.03);
        }
    }
    f.sub(Cone(ct + mm * v(0.2, 0.0, 0.0), ct + mm * v(2.6, 0.5, -0.2), 0.08, 0.24), 0.03); // drying crack
    // the axe, its bit sunk in the cut, the haft slanting up and out; the severed hand on it
    let hx = v(-0.62, -0.18, 0.62).unit(); // haft direction, from the head outward
    let bit = v(0.62, 0.1, -0.78).unit();
    let bit = (bit - hx * bit.dot(hx)).unit(); // edge direction, square to the haft
    let fl = hx.cross(bit);
    let head = ct - bit * 1.75 + v(0.1, 0.1, 0.0);
    let ma = M3([bit, hx, fl]);
    f.add(Cuboid(head - bit * 0.35, v(0.75, 0.75, 0.6), 0.2, ma), 0.06); // eye and poll
    for t in linspace(-1.0, 1.0, 15) {
        // the bit: one wedge, fanning out to the edge
        f.add(
            Cone(head + bit * 0.2 + hx * 0.4 * t, head + bit * (2.3 - 0.35 * t * t) + hx * 1.35 * t, 0.5, cfg.pick(0.33, 0.5)),
            0.0,
        );
    }
    let he = head + hx * 6.4;
    f.add(Cone(head - hx * 1.0, he, cfg.r_haft(0.46), cfg.r_haft(0.46)), 0.05);
    f.add(Sphere(he, cfg.r_haft(0.64)), 0.12); // swell at the end of the haft
    for t in [1.5, 5.6] {
        // gilded bands
        f.add(Ring(head + hx * t, hx.unit(), cfg.r_haft(0.48), cfg.pick(0.16, 0.2)), 0.04);
    }
    let hc = head + hx * 3.7;
    let bk = v(-0.2, -1.0, 0.35).unit();
    let (mut body, det) = pose::fist(cfg, hc, hx, bk, 0.98);
    body.extend(det);
    f.apply_ops(&body);
    let bk = (bk - hx * bk.dot(hx)).unit();
    let wd = (-hx.cross(bk) * 0.9 + bk * 0.5).unit(); // the wrist, cut off short
    let (w0, w1) = (hc + bk * 0.35, hc + bk * 0.35 + wd * 2.0);
    f.add(Cone(w0, w1, 0.62, 0.66), 0.2);
    f.sub(Cuboid(w1 + wd * 0.9, v(1.2, 1.2, 0.9), 0.0, M3([hx, wd.cross(hx).unit(), wd])), 0.04);
    if !cfg.fdm {
        f.sub(Ring(w1, wd.unit(), 0.42, 0.09), 0.03);
    }
    // the dead briar behind her
    let bc = v(BRIAR[0], BRIAR[1], gg - 0.3);
    f.add(Displace(Ellipsoid(bc, v(1.7, 1.5, 0.9), M3::ID), bark, 0.2), 0.3);
    for [dx, dy, hh, bx, by] in [[1.5, 0.9, 7.6, -0.6, 0.7], [-2.6, 2.2, 5.8, 0.4, 0.8], [0.9, -3.2, 4.6, 0.9, -0.3]] {
        let qq = spline(&[bc, bc + v(bx, by, hh * 0.45), bc + v(dx * 0.6, dy * 0.6, hh * 0.9), bc + v(dx, dy, hh)], 5);
        let w = linspace(cfg.pick(0.62, 0.74), cfg.pick(0.44, 0.64), qq.len()).collect::<Vec<_>>();
        f.add(Tube::new(&qq, &w, false), 0.12);
        for i in (2..qq.len() - 1).step_by(2) {
            // thorns
            let t = (qq[i + 1] - qq[i - 1]).unit();
            let d = (t.cross(rng.normal3(0.0, 1.0)) + v(0.0, 0.0, 0.3)).unit();
            f.add(Cone(qq[i], qq[i] + d * cfg.pick(1.15, 1.2), cfg.pick(0.44, 0.62), cfg.pick(0.27, 0.52)), 0.06);
        }
    }
    // the snapped horseshoe, half sunk, and a few stones
    let hz = gg + 0.1;
    for (a0, a1, off, yaw) in [(-20.0, 95.0, [0.0, 0.0], 0.0), (105.0, 205.0, [-0.75, 0.35], 14.0)] {
        let o = v(SHOE[0] + off[0], SHOE[1] + off[1], hz);
        let qq = linspace(a0, a1, 9)
            .map(|a| o + rot(0.0, 0.0, yaw) * v(1.75 * a.to_radians().cos(), 2.0 * a.to_radians().sin(), 0.0))
            .collect::<Vec<_>>();
        f.add(Tube::new(&qq, &vec![0.52; 9], false), 0.05);
        if !cfg.fdm {
            for i in [2, 4, 6] {
                f.sub(Sphere(qq[i] + v(0.0, 0.0, 0.5), 0.17), 0.03);
            }
        }
    }
    let crag = |p: V3| 0.16 * nz.at(v(p[0] * 1.4, p[1] * 1.4, p[2] * 1.4));
    for (x, y, r) in [(1.6, -9.4, 0.9), (-9.3, 1.6, 1.2), (-7.6, 5.6, 0.8), (-2.2, 9.6, 1.0), (9.8, -1.4, 0.8)] {
        f.add(Displace(Ellipsoid(v(x, y, gg), v(r, r * 0.8, r * 0.7), M3::ID), crag, 0.2), 0.15);
    }
    // clip: nothing below the base top, nothing on the ground past the rim
    f.floor(hhh - 0.6);
    f.within(r_top - 0.3);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = grounded(f.to_solid()?, 0.5, hhh);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}

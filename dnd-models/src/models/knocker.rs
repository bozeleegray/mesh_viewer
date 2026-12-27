//! Knocker, Small, 25 mm base: the mine spirit of Cornish and Devon folklore (the knacker, the bucca of
//! the tin mines, the Tommyknocker of the miners who took him to America), a wizened little man about two
//! feet high who lives deep in the workings and is heard tapping in the rock. Miners who heard his knocking
//! followed it to rich lodes, or took it as a warning of a coming fall; they left him the last crust of their
//! pasty and never whistled or swore underground, for fear of angering him. He is shown at a lode in the rock
//! face, hunched over a chisel with a hammer raised to strike, a tallow candle stuck to the front of his hat.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::{crust, largest};
use crate::kits::pose::{arm, boot_ops, fist, head, leg, torso, Pose, Sides};
use crate::kits::undead::even;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const ROCK: V3 = v(4.6, -3.2, 0.0);
pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1172;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(0.075);
    let mut rng = Rng::new(SEED);
    let zs = |z: f64| h + z;
    // chisel: point on the lode, butt toward him; hammer raised above and behind the butt
    let c_tip = v(4.35, -4.1, zs(8.0));
    // from the tip back toward the butt
    let c_ax = v(-0.85, 0.45, 0.25).unit();
    let c_len = 4.2;
    let c_grip = c_tip + c_ax * 2.2;
    let c_butt = c_tip + c_ax * c_len;
    let hm_grip = v(-2.9, -0.9, zs(12.6));
    // haft, toward the head
    let hm_ax = v(0.35, -0.25, 0.9).unit();
    let js = Pose {
        scale: 0.62,
        pelvis: v(-0.4, 1.0, zs(7.9)),
        pelvis_rot: v(6.0, 0.0, 24.0),
        chest_rot: v(20.0, 0.0, 8.0),
        head_rot: v(-24.0, 0.0, -12.0),
        span_mul: 1.0,
        head_scale: 1.32,
        arm_mul: 1.1,
        leg_mul: 0.88,
        ankle: Sides(v(-2.4, 1.6, zs(1.25)), v(1.2, -0.6, zs(1.25))),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        knee_pole: Sides(v(-0.4, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        hand: Sides(hm_grip + v(-0.35, 0.25, -0.2), c_grip + v(-0.2, 0.35, -0.35)),
        elbow_pole: Sides(v(-1.0, 0.6, -0.2), v(0.6, 0.4, -1.0)),
        ..Pose::default()
    }
    .solve();
    let s = js.s;
    let mut ops = torso(&js, 0.8, 0.95);
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, fp(0.95, 1.05), false));
        ops.extend(leg(&js, sx, 0.98));
    }
    let mut bdet = Vec::new();
    for sx in [-1.0, 1.0] {
        let (b, d) = boot_ops(&js, sx, true, 0.38, h + 0.05);
        ops.extend(b);
        bdet.extend(d);
    }
    let (hb, mut hd) = head(cfg, &js, false, false, 1.0, false);
    // the long hooked nose is added below
    hd.remove(0);
    ops.extend(hb);
    // smock: a flared skirt from the waist to mid-thigh
    let (pel, rp) = (js.pelvis, js.rp);
    let up_p = rp * UP;
    ops.push(add(Cone(pel + up_p * 2.2 * s, pel - up_p * 3.1 * s, 3.05 * s, 3.65 * s), 0.6));
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(19.0)), h1);
    f.apply_ops(&ops);
    f.apply_each(&hd);
    f.apply_each(&bdet);
    let (rh, hs) = (js.rh, js.hs);
    // face: long hooked nose, bushy brows, crafty grin, wrinkles, big pointed ears
    let nose = [
        js.on_head(v(0.0, -2.1, 0.2)),
        js.on_head(v(0.0, -2.75, -0.25)),
        js.on_head(v(0.0, -3.05, -0.85)),
        js.on_head(v(0.0, -2.85, -1.25)),
    ];
    f.add(Tube::new(&nose, &[0.26 * hs, 0.3 * hs, 0.3 * hs, 0.2 * hs], false), 0.15);
    for sx in [-1.0, 1.0] {
        // nostril wings
        f.add(Sphere(js.on_head(v(sx * 0.3, -2.5, -0.98)), 0.22 * hs), 0.1);
        let brow =
            [js.on_head(v(sx * 0.15, -2.15, 0.42)), js.on_head(v(sx * 0.65, -2.2, 0.55)), js.on_head(v(sx * 1.15, -2.0, 0.6))];
        // bushy brows
        f.add(Tube::new(&brow, &[0.2 * hs, 0.22 * hs, fp(rf(0.15 * hs), 0.2 * hs)], false), 0.08);
        // cheeks
        f.add(Ellipsoid(js.on_head(v(sx * 0.9, -1.95, -0.85)), v(0.45, 0.3, 0.35) * hs, rh), 0.15);
        // crow's-feet creases
        for j in 0..3 {
            let a = js.on_head(v(sx * 1.15, -1.9, -0.05 + 0.18 * (j as f64 - 1.0)));
            f.sub(rod(a, a + rh * v(sx * 0.55, 0.35, 0.12 * (j as f64 - 1.0)) * hs, 0.06 * hs), 0.03);
        }
        // big pointed ears, swept up and back
        let (e0, e1) = (js.on_head(v(sx * 1.85, 0.25, -0.35)), js.on_head(v(sx * 2.8, 1.05, 0.9)));
        let ea = (e1 - e0).unit();
        let en = ea.cross(rh * UP).unit();
        f.add(Ellipsoid((e0 + e1) / 2.0, v(fp(0.36, 0.5), 0.6 * hs, 1.0 * hs), M3([en, ea.cross(en).unit(), ea])), 0.12);
        f.add(Cone((e0 + e1) / 2.0, e1 + ea * 0.5, fp(0.3, 0.5), fp(rf(0.15), 0.42)), 0.1);
        if !cfg.fdm {
            f.sub(Sphere((e0 + e1) / 2.0 - en * sx * 0.35 + rh * v(0.0, -0.2, 0.0) * hs, 0.38 * hs), 0.1);
        }
    }
    let grin = linspace(-1.0, 1.0, 7)
        .map(|a: f64| js.on_head(v(a * 0.75, -2.22 + 0.2 * a.abs().powf(1.6), -1.6 + 0.3 * a.abs().powf(1.5))))
        .collect::<Vec<_>>();
    f.sub(even(&grin, 0.09 * hs), 0.05);
    // furrowed forehead
    for j in 0..3 {
        let (a, b) = (js.on_head(v(-0.85, -2.05, 0.9 + 0.2 * j as f64)), js.on_head(v(0.85, -2.05, 0.9 + 0.2 * j as f64)));
        f.sub(even(&[a, js.on_head(v(0.0, -2.2, 0.85 + 0.2 * j as f64)), b], 0.055 * hs), 0.03);
    }
    // long forked beard from the jaw down over the chest, in two locks with strands
    let (up_h, fwd_h) = (rh * UP, rh * v(0.0, -1.0, 0.0));
    let chin = js.on_head(v(0.0, -1.75, -2.0));
    for fk in [-1.0, 1.0] {
        let root = js.on_head(v(fk * 0.55, -1.7, -1.7));
        let mid = chin + fwd_h * 0.35 - v(0.0, 0.0, 1.4) + rh * v(fk * 0.55, 0.0, 0.0);
        let tip = chin + fwd_h * 0.25 - v(0.0, 0.0, 3.1) + rh * v(fk * 0.75, 0.0, 0.0);
        f.add(Tube::new(&[root, mid, tip], &[0.75, 0.6, fp(0.3, 0.5)], false), 0.3);
        // strands combed down each lock
        for j in 0..cfg.choose(4, 2) {
            let o = rh * v(fk * (0.35 + 0.3 * j as f64), 0.0, 0.0);
            let ln = rng.uniform(2.4, 3.2);
            let a0 = root + o * 0.8 - fwd_h * 0.1;
            let a2 = chin + fwd_h * 0.3 - v(0.0, 0.0, ln) + rh * v(fk * (0.6 + 0.25 * j as f64), 0.0, 0.0);
            f.add(
                Tube::new(&[a0, (a0 + a2) / 2.0 + fwd_h * 0.3, a2], &[fp(0.34, 0.45), fp(0.32, 0.45), fp(rf(0.15), 0.4)], false),
                0.06,
            );
        }
    }
    // moustache drooping over the grin
    for j in 0..2 {
        for sx in [-1.0, 1.0] {
            let a = js.on_head(v(sx * 0.15, -2.6, -1.25));
            f.add(
                Tube::new(
                    &[
                        a,
                        js.on_head(v(sx * 0.7, -2.35, -1.45 - 0.1 * j as f64)),
                        js.on_head(v(sx * 1.05, -2.05, -2.0 - 0.2 * j as f64)),
                    ],
                    &[fp(0.32, 0.42), fp(0.3, 0.42), fp(rf(0.2), 0.38)],
                    false,
                ),
                0.06,
            );
        }
    }
    // straggling hair under the hat brim, over the ears and nape
    let back_h = rh * v(0.0, 1.0, 0.0);
    for j in 0..cfg.choose(22, 12) {
        let a = PI * (0.1 + 0.8 * j as f64 / cfg.pick(21.0, 11.0));
        let q = js.on_head(v(a.cos() * 2.0, a.sin() * 2.0 + 0.3, 0.6));
        let end = q + back_h * rng.uniform(0.3, 0.8) - up_h * rng.uniform(1.2, 2.0) + (q - js.head) * 0.12;
        f.add(
            Tube::new(
                &[q, (q + end) / 2.0 + (q - js.head) * 0.08, end],
                &[fp(0.36, 0.5), fp(0.32, 0.46), fp(rf(0.2), 0.42)],
                false,
            ),
            0.08,
        );
    }
    // round felt miner's hat: a domed crown and a narrow brim, a lump of clay with a candle on the front
    // hat tipped back off the brow
    let rt = rh * rot(-16.0, 0.0, 0.0);
    let up_h = rt * UP;
    let hc = js.on_head(v(0.0, 0.45, 1.45));
    f.add(Ellipsoid(hc + up_h * 0.6 * hs, v(2.1, 2.3, 1.6) * hs, rt), 0.2);
    // brim
    f.add(Ellipsoid(hc - up_h * 0.2 * hs, v(3.05, 3.2, fp(0.5, 0.85)) * hs, rt), 0.12);
    // rolled brim edge
    f.add(Ring(hc - up_h * 0.2 * hs, up_h.unit(), 3.1 * hs - 0.2, fp(0.24, 0.4)), 0.08);
    // hat band
    f.add(Ring(hc + up_h * 0.25 * hs, up_h.unit(), 2.1 * hs, rf(0.18)), 0.06);
    let fwd_h = rt * v(0.0, -1.0, 0.0);
    let clay = hc + fwd_h * 2.05 * hs + up_h * 0.75 * hs;
    f.add(Ellipsoid(clay, v(0.6, 0.45, 0.5), M3::ID), 0.15);
    let cand_top = clay + fwd_h * 0.25 + up_h * 1.9;
    f.add(Cone(clay + up_h * 0.1, cand_top, fp(0.36, 0.62), fp(0.34, 0.6)), 0.08);
    // tallow drips
    for j in 0..3 {
        let a = TAU * j as f64 / 3.0 + 0.4;
        let u = rh * v(a.cos(), a.sin(), 0.0) * 0.28;
        f.add(
            Tube::new(&[cand_top + u - up_h * 0.1, cand_top + u * 1.05 - up_h * 0.7], &[fp(0.3, 0.5), fp(0.32, 0.52)], false),
            0.06,
        );
    }
    let fl = cand_top + up_h * 0.55;
    f.add(Ellipsoid(fl, v(1.0, 1.0, 1.8) * fp(0.34, 0.55), rt), 0.1);
    f.add(Cone(fl + up_h * 0.3, fl + up_h * 0.95, fp(0.36, 0.55), fp(0.3, 0.5)), 0.08);
    // belt with buckle and pouch, patches on the trousers, smock hem folds
    let wc = pel + up_p * 1.9 * s;
    let (fwd_p, side_p) = (rp * v(0.0, -1.0, 0.0), rp * v(1.0, 0.0, 0.0));
    let mut ring = Vec::new();
    for t in linspace(0.0, TAU, 33) {
        let rr = 3.15 * s * (1.0 + 0.1 * 0.0_f64.max(-t.sin()));
        ring.push(wc + (side_p * t.cos() + fwd_p * t.sin()) * rr);
    }
    f.add(even(&ring, 0.42), 0.08);
    let bk = wc + fwd_p * 3.3 * s;
    let mb = M3([side_p, fwd_p, up_p]);
    f.add(Cuboid(bk, v(0.6, 0.2, 0.55), 0.08, mb), 0.05);
    f.sub(Cuboid(bk + fwd_p * 0.2, v(0.32, 0.12, 0.28), 0.04, mb), 0.03);
    let pch = wc + (side_p * (-2.4_f64).cos() + fwd_p * (-2.4_f64).sin()) * 3.2 * s - up_p * 0.9;
    // pouch
    f.add(Ellipsoid(pch, v(0.9, 0.7, 1.0), mb), 0.15);
    // pouch flap
    f.add(Ellipsoid(pch + up_p * 0.75 + fwd_p * 0.1, v(0.95, 0.75, 0.35), mb), 0.08);
    let hem_c = pel - up_p * 3.1 * s;
    // smock folds
    for j in 0..12 {
        let a = TAU * j as f64 / 12.0 + rng.uniform(-0.1, 0.1);
        let u = side_p * a.cos() + fwd_p * a.sin();
        f.add(Cone(hem_c + u * 3.4 * s + up_p * 3.5 * s, hem_c + u * 3.7 * s + up_p * 0.1, rf(0.15), fp(rf(0.28), 0.5)), 0.15);
    }
    // a square patch on each knee
    for sx in [-1.0, 1.0] {
        let kn = js.knee[sx];
        let th = (js.hip[sx] - kn).unit();
        let out = th.cross(UP).unit() * sx;
        let mut fw = out.cross(th).unit() * sx;
        if fw[1] > 0.0 {
            fw = -fw;
        }
        f.add(Cuboid(kn + fw * 0.85 * s + th * 0.8, v(0.55, 0.15, 0.6), 0.05, M3([out, fw, th])), 0.04);
    }
    // hands: chisel in the left, hammer in the right
    for part in <[_; 2]>::from(fist(cfg, c_grip, -c_ax, v(0.2, 0.3, 1.0), s * fp(1.1, 1.25))) {
        f.apply_each(&part);
    }
    f.add(Cone(js.wrist[1.0], c_grip + v(0.0, 0.0, 0.3), fp(0.42, 0.56), fp(0.38, 0.52)), 0.2);
    for part in <[_; 2]>::from(fist(cfg, hm_grip, hm_ax, v(-0.6, 0.5, 0.3), s * fp(1.1, 1.25))) {
        f.apply_each(&part);
    }
    f.add(Cone(js.wrist[-1.0], hm_grip + v(-0.2, 0.2, 0.0), fp(0.42, 0.56), fp(0.38, 0.52)), 0.2);
    if cfg.fdm {
        for sx in [-1.0, 1.0] {
            f.add(Cone(js.elbow[sx], js.wrist[sx], 0.6, 0.55), 0.2);
        }
    }
    // chisel: an octagon-ish steel bar, mushroomed butt
    f.add(Cone(c_tip + c_ax * 0.1, c_butt, fp(0.36, 0.55), fp(0.4, 0.6)), 0.04);
    f.add(Cone(c_butt - c_ax * 0.1, c_butt + c_ax * 0.25, 0.48, fp(0.42, 0.62)), 0.05);
    // hammer: short haft through the fist, square head poised behind the chisel butt
    let h_top = hm_grip + hm_ax * 2.4;
    f.add(rod(hm_grip - hm_ax * 1.4, h_top, fp(cfg.r_haft(0.32), 0.62)), 0.05);
    let hd_ax = (c_butt - h_top).unit();
    let hd_ax = (hd_ax - hm_ax * hd_ax.dot(hm_ax)).unit();
    let mh = M3([hd_ax, hm_ax, hd_ax.cross(hm_ax)]);
    f.add(Cuboid(h_top, v(1.25, 0.5, 0.5), 0.1, mh), 0.05);
    // faces of the head
    for sgn in [-1.0, 1.0] {
        f.add(Cuboid(h_top + hd_ax * sgn * 1.25, v(0.12, 0.58, 0.58), 0.06, mh), 0.03);
    }
    f.floor(h - 0.6);
    f.within(r_top - 0.25);
    let head_top = js.crown[2].max(fl[2] + 1.0) - h;
    let m = largest(f.to_solid()?);

    // outcrop with the lode, rubble, pasty crust, candle stub, pick
    let mut gops = Vec::new();
    let V3([rx, ry, _]) = ROCK;
    gops.push(add(Ellipsoid(v(rx + 2.6, ry + 2.4, h + 3.5), v(2.9, 4.0, 6.0), rot(0.0, 8.0, 25.0)), 0.0));
    gops.push(add(Ellipsoid(v(rx + 2.1, ry - 0.6, h + 5.0), v(2.0, 2.5, 4.8), rot(-6.0, -10.0, 10.0)), 0.8));
    gops.push(add(Ellipsoid(v(rx + 1.8, ry + 6.4, h + 2.2), v(2.6, 2.8, 3.4), rot(0.0, 0.0, 40.0)), 0.8));
    gops.push(add(Ellipsoid(v(rx + 1.3, ry - 2.4, h + 1.3), v(2.0, 1.9, 1.8), M3::ID), 0.6));
    gops.push(sub(Cuboid(v(rx + 1.4, ry + 2.6, h + 13.2), v(5.0, 7.0, 2.0), 0.4, rot(14.0, -18.0, 20.0)), 0.6));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.07), 0.8);
    let rock_fn = crust(SEED, 0.35, 0.0, 1.3);
    ground.ripple(0.6, rock_fn);
    // the lode: a band of tin crystals across the face where the chisel bites, and chisel marks
    for j in 0..cfg.choose(26, 14) {
        let t = j as f64 / cfg.pick(25.0, 13.0);
        let base_p = c_tip + v(0.6 - 1.4 * t, 2.4 * t - 1.4, 2.2 - 4.4 * t) * 1.0;
        let d0 = (c_tip - c_butt).unit();
        let tp = ground.surface_point(base_p - d0 * 2.0, d0, 6.0);
        let Some(tp) = tp else { continue };
        let n_out = -d0 + rng.normal3(0.0, 1.0) * 0.35;
        let sz = rng.uniform(0.35, 0.6) * fp(1.0, 1.5);
        ground.add(Cone(tp - n_out * 0.2, tp + n_out.unit() * sz * 0.9, (sz * 0.5).max(fp(0.34, 0.6)), fp(0.3, 0.5)), 0.05);
    }
    if !cfg.fdm {
        // chisel marks round the bite
        for j in 0..5 {
            let a = c_tip + v(0.25, -0.4, 0.0) + v(0.0, 0.0, (j as f64 - 2.0) * 0.55);
            ground.sub(rod(a - c_ax * 0.4, a + c_ax * 0.3 + v(0.0, 0.5, 0.0), 0.12), 0.05);
        }
    }
    let mut gops2 = Vec::new();
    // rubble and ore chips at the foot of the face
    for _ in 0..9 {
        let p = v(rx - 1.0 + rng.uniform(-1.6, 1.6), ry - 1.2 + rng.uniform(-1.5, 1.8), h + 0.2);
        let sz = rng.uniform(0.45, 0.95);
        let turn = rng.uniforms(0.0, 180.0, 3);
        gops2.push(add(Ellipsoid(p, v(sz, sz * 0.8, sz * 0.6), rot(turn[0], turn[1], turn[2])), 0.08));
    }
    // crust of pasty on a flat stone, left for the knocker
    let st = v(-5.2, -4.4, h + 0.35);
    gops2.push(add(Ellipsoid(st, v(2.3, 1.8, 0.45), rot(0.0, 0.0, 20.0)), 0.1));
    let mp = rot(0.0, 0.0, -30.0);
    let pc = st + v(0.0, 0.0, 0.75);
    gops2.push(add(Ellipsoid(pc, v(1.3, 0.85, 0.55), mp), 0.1));
    // bitten end
    gops2.push(sub(Cuboid(pc + mp * v(1.35, 0.0, 0.0), v(0.6, 1.2, 1.0), 0.1, mp), 0.1));
    // crimped edge along the top
    for j in 0..6 {
        let q = pc + mp * v(-1.05 + 0.4 * j as f64, 0.0, 0.5);
        gops2.push(add(
            Ellipsoid(q, v(fp(0.3, 0.45), 0.35, fp(0.3, 0.42)), mp * rot(0.0, if j % 2 == 0 { 30.0 } else { -30.0 }, 0.0)),
            0.05,
        ));
    }
    // spare candle stub in a lump of clay
    let cs = v(-6.2, 2.6, h + 0.4);
    gops2.push(add(Ellipsoid(cs, v(0.9, 0.85, 0.55), M3::ID), 0.12));
    gops2.push(add(Cone(cs, cs + v(0.1, 0.0, 1.6), fp(0.34, 0.52), fp(0.32, 0.5)), 0.06));
    // pick laid on the ground behind him
    let pk = v(-2.6, 6.2, h + 0.45);
    let pax = v(1.0, -0.2, 0.0).unit();
    gops2.push(add(rod(pk - pax * 3.4, pk + pax * 2.6, fp(0.38, 0.55)), 0.05));
    let hd_c = pk + pax * 2.4 + v(0.0, 0.0, 0.15);
    let pside = pax.cross(UP).unit();
    gops2.push(add(Cone(hd_c, hd_c + pside * 2.6 + v(0.0, 0.0, -0.2), fp(0.42, 0.6), fp(0.34, 0.5)), 0.06));
    gops2.push(add(Cone(hd_c, hd_c - pside * 2.2 + v(0.0, 0.0, -0.2), fp(0.42, 0.6), fp(0.34, 0.5)), 0.06));
    gops2.push(add(Sphere(hd_c, 0.55), 0.08));
    let g2 = Field::from_ops(&gops2, cfg.vox(0.07), 0.6);
    let mut out = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    for mut g in [ground, g2] {
        g.floor(h - 0.6);
        g.within(r_top - 0.3);
        out = out.union(&g.to_solid()?);
    }
    figure(out.union(&m), &[("head_top", head_top)])
}

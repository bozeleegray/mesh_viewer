//! Abhartach, Medium, 25 mm base: the dwarf chieftain of Irish folklore who rose from his grave as one of the
//! undead (marbh bheo) of Slaghtaverty in County Londonderry. A small, cruel tyrant and sorcerer, he was killed by
//! the chieftain Cathán, buried standing upright, and came back out of the earth the next night to demand a bowl of
//! blood from the veins of his subjects; killed twice more, he rose twice more, until a druid told Cathán to slay
//! him with a sword of yew, bury him upside down, ring the grave with thorns and roll a great stone over it. The
//! stone, the Giant's Grave, still lies there under a lone hawthorn. Here he has just come up out of the grave,
//! the stone shoved askew behind him, and holds out his bowl for blood.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::common::grounded;
use crate::kits::garb::{Dress, Gown};
use crate::kits::pose::{Pose, Sides};
use crate::kits::undead::spline;
use crate::kits::{claws, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, Tube, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const SLAB_C: [f64; 2] = [5.2, 5.4];
const TREE: [f64; 2] = [-6.6, 5.6];
/// A lump of turned earth or a stone with a rough surface.
fn clod(f: &mut Field, c: V3, r: f64, nz: &Noise3, k: f64, flat: f64) {
    f.add(
        Displace(
            Ellipsoid(c, v(r, r * 0.85, r * flat), M3::ID),
            |p: V3| 0.14 * r * nz.at(v(p[0] * 1.8, p[1] * 1.8, p[2] * 1.8)),
            0.22 * r,
        ),
        k,
    );
}

/// A branch along pts with short sharp thorns standing off it.
fn thorny(cfg: &Cfg, f: &mut Field, pts: &[V3], r: f64, rng: &mut Rng, n_thorn: usize, k: f64) {
    let qq = spline(&pts.iter().copied().map(|p| p).collect::<Vec<_>>(), 3);
    f.add(Tube::new(&qq, &linspace(r, (r * 0.55).max(cfg.pick(0.18, 0.4)), qq.len()).collect::<Vec<_>>(), false), k);
    for _ in 0..n_thorn {
        let i = rng.integers(1, (qq.len() - 1) as i64) as usize as usize;
        let d = (qq[i + 1] - qq[i - 1]).unit();
        let sd = d.cross(rng.normal3(0.0, 1.0)).unit();
        f.add(
            Cone(
                qq[i],
                qq[i] + (sd + d * 0.35).unit() * cfg.pick(0.7, 0.9),
                cfg.pick(0.3, 0.4),
                cfg.r_feature(cfg.pick(0.05, 0.25)),
            ),
            0.03,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1171;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.11, 0.115));
    let zz = |z: f64| hh + z;
    let gg = hh + 0.15;
    let mut rng = Rng::new(seed);
    let nz = Noise3::new(0.7, seed);
    let pose = Pose {
        head_scale: 1.12,
        torso_mul: 0.84,
        leg_mul: 0.58,
        arm_mul: 0.8,
        span_mul: 1.22,
        scale: 1.0,
        pelvis: v(0.0, 0.4, zz(8.6)),
        pelvis_rot: v(4.0, 0.0, 6.0),
        chest_rot: v(14.0, 0.0, 4.0),
        head_rot: v(-12.0, 0.0, -8.0),
        ankle: Sides(v(-1.6, 0.6, zz(1.4)), v(1.6, 0.2, zz(1.4))),
        hand: Sides(v(-5.6, -4.6, zz(12.6)), v(3.6, -6.6, zz(12.2))),
        elbow_pole: Sides(v(-1.0, 0.4, -0.6), v(1.0, 0.3, -0.8)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, rc) = (jt.s, jt.rc);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(23.0)), h);
    let mut ops = pose::torso(&jt, 0.0, 0.92);
    ops.push(add(Ellipsoid(jt.chest + rc * v(0.0, 1.2, 1.4) * s, v(3.2, 1.8, 2.3) * s, rc), 1.1)); // bowed back
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.12, false));
    }
    // his own face below, not the kit's
    let (hb, _) = pose::head(cfg, &jt, false, false, 0.82, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    f.apply_ops(&ops);
    let (rh, hs) = (jt.rh, jt.hs);
    let (up_h, fwd_h) = (rh * v(0.0, 0.0, 1.0), rh * v(0.0, -1.0, 0.0));
    // face: heavy brow over deep sockets, small glaring eyes, sunken cheeks, hooked nose, fangs, pointed ears
    f.add(Ellipsoid(pp(v(0.0, -1.95, 0.55)), v(1.45, 0.48, 0.42) * hs, rh), 0.3); // heavy brow ridge
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(pp(v(sx * 0.62, -2.25, -0.05)), 0.42 * hs), 0.14); // deep sockets
        f.add(Sphere(pp(v(sx * 0.62, -1.98, -0.08)), 0.22 * hs), 0.04); // small eyes, set back
        f.add(Ellipsoid(pp(v(sx * 0.64, -2.06, 0.17)), v(0.34, 0.18, 0.1) * hs, rh), 0.06); // lids pulled down in a glare
        f.sub(Sphere(pp(v(sx * 1.2, -1.7, -0.95)), 0.5 * hs), 0.18); // sunken cheeks
        f.sub(Sphere(pp(v(sx * 1.75, -0.8, 0.45)), 0.42 * hs), 0.2); // hollow temples
        f.add(Ellipsoid(pp(v(sx * 1.0, -1.85, -0.32)), v(0.42, 0.36, 0.3) * hs, rh), 0.1); // sharp cheekbones
        // pointed ears swept back
        let e0 = pp(v(sx * 1.9, 0.2, -0.3));
        let me = rh * rot(-25.0, 0.0, -sx * 24.0);
        f.add(Ellipsoid(e0, v(cfg.pick(0.32, 0.5), 0.55, 0.8) * hs, me), 0.12);
        f.add(
            Cone(
                e0 + rh * v(0.0, 0.1, 0.35) * hs,
                e0 + rh * v(sx * 0.35, 0.95, 1.35) * hs,
                cfg.pick(0.3, 0.45) * hs,
                cfg.r_feature(cfg.pick(0.08, 0.3)),
            ),
            0.12,
        );
        if !cfg.fdm {
            f.sub(Sphere(e0 + rh * v(sx * 0.38, 0.0, 0.0) * hs, 0.22 * hs), 0.06); // ear hollow
        }
    }
    let nose = spline(&[pp(v(0.0, -2.25, 0.15)), pp(v(0.0, -2.8, -0.45)), pp(v(0.0, -2.85, -0.95)), pp(v(0.0, -2.55, -1.1))], 3);
    // thin hooked nose
    f.add(Tube::new(&nose, &linspace(0.27 * hs, cfg.r_feature(0.18), nose.len()).collect::<Vec<_>>(), false), 0.12);
    f.sub(Ellipsoid(pp(v(0.0, -2.2, -1.62)), v(0.62, 0.3, 0.2) * hs, rh), 0.06); // mouth open, lips drawn back
    // thin upper lip
    f.add(
        Tube::new(
            &[pp(v(-0.7, -2.0, -1.38)), pp(v(0.0, -2.28, -1.33)), pp(v(0.7, -2.0, -1.38))],
            &vec![cfg.r_feature(0.13 * hs); 3],
            false,
        ),
        0.05,
    );
    for sx in [-1.0, 1.0] {
        // two long fangs from the upper jaw
        let b = pp(v(sx * 0.34, -2.18, -1.42));
        f.add(Cone(b, b - up_h * 0.75 * hs + fwd_h * 0.06, cfg.r_feature(0.17 * hs), cfg.r_feature(0.07)), 0.02);
    }
    // gold circlet round the brow, a few studs on it
    let ring_c = pp(v(0.0, 0.15, 0.75));
    f.add(Ring(ring_c, (rh * v(0.0, 0.18, 1.0).unit()).unit(), 2.08 * hs, cfg.pick(0.3, 0.48)), 0.06);
    for a in linspace(-0.9, 0.9, 5) {
        let q = ring_c + rh * v(2.1 * a.sin(), -2.1 * a.cos(), -0.08 * a.cos()) * hs;
        f.add(Sphere(q, cfg.r_feature(cfg.pick(0.24, 0.34))), 0.04);
    }
    // lank hair from under the circlet, over the shoulders and down the back
    let lank = |p: V3| 0.05 * nz.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 3.0));
    f.add(Ellipsoid(pp(v(0.0, 0.45, 0.6)), v(2.05, 2.15, 1.85) * hs, rh), 0.3); // skull cap of hair
    for j in 0..13 {
        let a = (-120.0 + 240.0 * j as f64 / 12.0).to_radians(); // round the back and sides of the head
        let r0 = pp(v(1.95 * a.sin(), 0.35 + 1.9 * a.cos() * 0.95, 0.2));
        let mut out = (r0 - jt.head).unit();
        out[2] = 0.0;
        let sidee = a.sin().abs() > 0.75;
        let ln = (if !sidee { 5.2 } else { 4.4 }) + rng.uniform(-0.5, 0.6);
        let qq = spline(&[r0, r0 + out * 0.6 - up_h * 1.2, r0 + out * 0.9 - up_h * ln * 0.6, r0 + out * 0.8 - up_h * ln], 2);
        f.add(
            Displace(
                Tube::new(
                    &qq,
                    &linspace(cfg.pick(0.42, 0.55), cfg.r_feature(cfg.pick(0.2, 0.48)), qq.len()).collect::<Vec<_>>(),
                    false,
                ),
                lank,
                0.06,
            ),
            0.14,
        );
    }
    // long straggling beard, forked strands down the chest
    f.add(Ellipsoid(pp(v(0.0, -1.45, -2.0)), v(1.35, 0.85, 0.85) * hs, rh), 0.35);
    let chest_fwd = rc * v(0.0, -1.0, 0.0);
    for j in 0..9 {
        let a = -1.0 + 2.0 * j as f64 / 8.0;
        let r0 = pp(v(a * 1.1, -1.65 + 0.45 * a.abs(), -1.75 + 0.3 * a.abs()));
        let fork = if a < 0.0 { -0.5 } else { 0.5 };
        let mid = pp(v(a * 0.7, -2.05, -3.2));
        let end = pp(v(fork + a * 0.25, -1.75, -5.4 - rng.uniform(0.0, 0.9) - 0.6 * (1.0 - a.abs())));
        let end = end + chest_fwd * 0.25;
        let qq = spline(&[r0, mid, end], 3);
        f.add(
            Displace(
                Tube::new(
                    &qq,
                    &linspace(cfg.pick(0.36, 0.52), cfg.r_feature(cfg.pick(0.17, 0.48)), qq.len()).collect::<Vec<_>>(),
                    false,
                ),
                lank,
                0.05,
            ),
            0.1,
        );
    }
    for sx in [-1.0, 1.0] {
        // thin moustache drooping into the beard
        let (a0, a1) = (pp(v(sx * 0.12, -2.5, -1.2)), pp(v(sx * 0.95, -2.2, -2.3)));
        f.add(Cone(a0, a1, cfg.pick(0.26, 0.5), cfg.r_feature(cfg.pick(0.16, 0.46))), 0.06);
    }
    // torc: a twisted gold ring round the neck, open at the front with knobbed terminals
    let nk = jt.neck + rc * v(0.0, -0.1, 0.25) * s;
    let up_c = rc * v(0.0, 0.0, 1.0);
    let pts =
        linspace(0.45, 2.0 * PI - 0.45, 28).map(|a| nk + rc * v(1.75 * a.sin(), -1.6 * a.cos(), 0.0) * s).collect::<Vec<_>>();
    f.add(Tube::new(&pts, &vec![cfg.pick(0.32, 0.48); pts.len()], false), 0.05);
    if !cfg.fdm {
        for i in (0..pts.len() - 1).step_by(2) {
            // twist
            f.sub(Sphere(pts[i] + (pts[i] - nk).unit() * 0.25, 0.09), 0.02);
        }
    }
    for q in [pts[0], pts[pts.len() - 1]] {
        f.add(Sphere(q, cfg.pick(0.42, 0.48)), 0.04);
    }
    // the léine: ankle-length, belted, mouldered and torn at the hem
    f.add(
        Gown::new(
            Dress {
                c: v(0.0, 0.5, gg),
                rx: 2.8,
                ry: 2.4,
                z_top: zz(9.6),
                z_bot: gg,
                flare: 0.22,
                folds: (0.28, 11.0),
                hem_amp: 0.2,
                bead: cfg.pick(0.22, 0.4),
                back_bulge: 0.0,
            },
            0.3,
            seed,
            0.0,
            (0.0, 0.0),
        ),
        0.6,
    );
    let belt_c = jt.pelvis + jt.rp * v(0.0, 0.1, 1.25);
    f.add(Ring(belt_c, (jt.rp * v(0.0, 0.1, 1.0)).unit(), 3.05, cfg.pick(0.32, 0.5)), 0.08);
    for j in 0..7 {
        // torn strips hanging at the hem
        let a = (-70.0 + 140.0 * j as f64 / 6.0 + rng.uniform(-6.0, 6.0)).to_radians();
        let q = v(0.0, 0.5, 0.0) + v(a.sin() * 4.6, -a.cos() * 4.2, gg + 0.9);
        f.add(Cone(q, q + v(a.sin() * 0.5, -a.cos() * 0.5, -1.0), cfg.pick(0.36, 0.5), cfg.pick(0.25, 0.42)), 0.1);
    }
    for sx in [-1.0, 1.0] {
        // bony toes just out from under the hem
        for t in [-0.35, 0.0, 0.35] {
            let b = v(sx * 1.6 + t, -4.2, gg + 0.35);
            f.add(Ellipsoid(b + v(0.0, -0.5, 0.0), v(0.34, 0.6, 0.34), M3::ID), 0.1);
        }
    }
    // the mantle: over the shoulders, falling in tattered folds behind to the ground
    let chest = jt.chest;
    f.add(Ellipsoid(chest + up_c * 1.8 + rc * v(0.0, 0.5, 0.0) * s, v(4.4, 2.8, 1.7) * s, rc), 0.6);
    for sx in [-1.0, 1.0] {
        let (sh, el) = (jt.sh[sx], jt.elbow[sx]);
        f.add(Cone(sh, sh + (el - sh) * 0.55, 1.4 * s, 1.15 * s), 0.3); // mantle over the upper arm
    }
    for j in 0..13 {
        // folds behind, from the shoulder line to a ragged hem on the ground
        let a = (-100.0 + 200.0 * j as f64 / 12.0).to_radians();
        let d = v(a.sin(), a.cos(), 0.0); // round the back (+Y)
        let top = jt.neck - up_c * 0.6 + rc * (v(a.sin() * 3.4, a.cos() * 1.9, 0.0) * s);
        let reach = 4.6 + 1.0 * a.cos();
        let mut bot = v(0.0, 0.8, 0.0) + d * reach;
        bot[2] = gg + 0.4 + (if a.sin().abs() < 0.8 { 0.0 } else { 2.0 }) + rng.uniform(0.0, 0.7);
        let midp = (top + bot) / 2.0 + d * 0.9;
        let qq = spline(&[top, midp, bot], 3);
        f.add(
            Tube::new(&qq, &linspace(1.0, 0.72, qq.len()).map({ let k = rng.uniform(0.8, 1.15); move |q| q * k }).collect::<Vec<_>>(), false),
            0.35,
        );
    }
    // great penannular brooch at the right shoulder, pin slanting up across it
    let bc = jt.sh[-1.0] + rc * v(1.1, -1.45, 0.6) * s;
    let bn = (rc * v(-0.3, -1.0, 0.25)).unit();
    f.add(Ring(bc, bn.unit(), 0.85, cfg.pick(0.3, 0.36)), 0.04);
    let bu = bn.cross(v(0.0, 0.0, 1.0)).unit();
    for sg in [-1.0, 1.0] {
        f.add(Sphere(bc - up_c * 0.7 + bu * sg * 0.35, cfg.pick(0.3, 0.38)), 0.04); // terminals at the gap
    }
    // pin
    f.add(
        Cone(
            bc - bu * 1.3 - up_c * 0.6 + bn * 0.2,
            bc + bu * 1.4 + up_c * 0.9 + bn * 0.2,
            cfg.pick(0.3, 0.36),
            cfg.r_feature(cfg.pick(0.08, 0.28)),
        ),
        0.03,
    );
    // hands: the left palm-up under the bowl, the right clawed, reaching
    let mut hops = Vec::new();
    for (side, palm, curl, spread) in [(1.0, v(0.0, 0.0, 1.0), 6.0, 10.0), (-1.0, v(0.1, -0.2, -1.0), 42.0, 24.0)] {
        let wr = jt.wrist[side];
        let mut fw = (jt.hand[side] - jt.elbow[side]).unit();
        if side == 1.0 {
            fw = fw.zip(v(1.0, 1.0, 0.2), |a, b| a * b).unit();
        }
        claws::hand(cfg, &mut hops, wr, fw, palm, 1.12, spread, curl, cfg.pick(1.45, 1.2), 18.0);
    }
    f.apply_each(&hops);
    for side in [-1.0, 1.0] {
        // bony forearm into the sleeve
        f.add(Cone(jt.elbow[side], jt.wrist[side], 0.62 * s, cfg.pick(0.42, 0.55)), 0.2);
    }
    // the bowl: a shallow round bowl with a foot ring, full of blood to below the rim
    let wl = jt.wrist[1.0];
    let fwl = (jt.hand[1.0] - jt.elbow[1.0]).zip(v(1.0, 1.0, 0.2), |a, b| a * b).unit();
    let bowl_c = wl + fwl * 1.5 + v(0.0, 0.0, 0.55);
    let rim = bowl_c + v(0.0, 0.0, 1.6);
    f.add(Ellipsoid(rim, v(2.0, 2.0, 1.45), M3::ID), 0.15);
    f.sub(Cuboid(rim + v(0.0, 0.0, 0.75), v(2.1, 2.1, 0.75), 0.0, M3::ID), 0.0); // cut flat at the rim: a half-round bowl
    f.sub(Ellipsoid(rim, v(cfg.pick(1.3, 1.0), cfg.pick(1.3, 1.0), cfg.pick(0.75, 0.55)), M3::ID), 0.06); // the hollow
    // blood, a flat pool below the rim
    f.add(Ellipsoid(rim - v(0.0, 0.0, cfg.pick(0.4, 0.3)), v(cfg.pick(1.25, 0.95), cfg.pick(1.25, 0.95), 0.28), M3::ID), 0.05);
    f.add(Ring(rim - v(0.0, 0.0, 0.05), UP, 1.8, cfg.pick(0.3, 0.5)), 0.05); // rolled lip
    f.add(Ellipsoid(bowl_c + v(0.0, 0.0, 0.3), v(0.95, 0.95, 0.3), M3::ID), 0.06); // foot ring
    let head_top = pp(v(0.0, 0.4, 2.55))[2].max(ring_c[2] + 0.35) - hh;
    // the opened grave: turned earth heaped round his feet, clods
    f.add(
        Displace(
            Ellipsoid(v(0.0, 0.8, gg - 0.2), v(6.0, 5.4, 1.4), M3::ID),
            |p: V3| 0.3 * nz.at(v(p[0] * 1.2, p[1] * 1.2, p[2])),
            0.35,
        ),
        0.6,
    );
    for _ in 0..9 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(4.8, 6.8));
        let c = v(r * a.cos(), 0.8 + r * a.sin() * 0.9, gg + 0.35);
        if (c[0] - SLAB_C[0]).hypot(c[1] - SLAB_C[1]) > 4.0 && (c[0] - TREE[0]).hypot(c[1] - TREE[1]) > 2.4 {
            clod(&mut f, c, rng.uniform(0.55, 0.95), &nz, 0.15, 0.7);
        }
    }
    // the capstone, shoved off and tipped up on its left edge behind him
    let ms = rot(0.0, 16.0, 32.0);
    let sc = v(SLAB_C[0], SLAB_C[1], gg + 1.9);
    f.add(
        Displace(Cuboid(sc, v(3.6, 2.4, 0.95), 0.45, ms), |p: V3| 0.16 * nz.at(v(p[0] * 1.3, p[1] * 1.3, p[2] * 1.3)), 0.25),
        0.2,
    );
    clod(&mut f, v(SLAB_C[0] + 2.3, SLAB_C[1] - 2.2, gg + 0.3), 0.9, &nz, 0.15, 0.7); // chock stone under the low edge
    clod(&mut f, v(SLAB_C[0] - 2.4, SLAB_C[1] + 2.0, gg + 0.5), 1.1, &nz, 0.15, 0.7);
    if !cfg.fdm {
        // lichen pocks on the top face
        let nrm = ms * v(0.0, 0.0, 1.0);
        for _ in 0..7 {
            let q = sc + ms * v(rng.uniform(-2.8, 2.8), rng.uniform(-1.8, 1.8), 1.05);
            f.sub(Sphere(q + nrm * 0.15, rng.uniform(0.2, 0.32)), 0.06);
        }
    }
    // the lone hawthorn: a twisted, leaning trunk with thorny branches and clumps of leaves
    let tb = v(TREE[0], TREE[1], gg - 0.4);
    let trunk = vec![tb, tb + v(0.4, 0.2, 4.5), tb + v(-0.4, 0.5, 9.0), tb + v(0.5, 0.2, 13.2), tb + v(0.9, -0.4, 16.2)];
    let qq = spline(&trunk, 4);
    f.add(
        Displace(
            Tube::new(&qq, &linspace(1.35, 0.75, qq.len()).collect::<Vec<_>>(), false),
            |p: V3| 0.12 * nz.at(v(p[0] * 2.5, p[1] * 2.5, p[2] * 0.8)),
            0.15,
        ),
        0.2,
    );
    for j in 0..4 {
        // root flares
        let a = 2.0 * PI * (j as f64 + 0.2) / 4.0;
        let u = v(a.cos(), a.sin(), 0.0);
        f.add(Cone(tb + u * 0.5 + v(0.0, 0.0, 1.6), tb + u * 2.3 + v(0.0, 0.0, 0.5), 0.7, 0.3), 0.35);
    }
    if !cfg.fdm {
        // twisting bark furrows
        for j in 0..5 {
            let ptss = linspace(1.0, 7.5, 8)
                .map(|zzz| {
                    tb + v(
                        1.3 * (0.6 * zzz / 3.0 + 1.25 * j as f64).cos(),
                        1.3 * (0.6 * zzz / 3.0 + 1.25 * j as f64).sin(),
                        zzz + 0.5,
                    )
                })
                .collect::<Vec<_>>();
            f.sub(Tube::new(&ptss, &vec![0.1; ptss.len()], false), 0.04);
        }
    }
    let branches = vec![
        vec![trunk[2], trunk[2] + v(-1.6, -1.2, 2.3), trunk[2] + v(-1.5, -2.9, 3.4)],
        vec![trunk[3], trunk[3] + v(-1.3, 0.1, 1.5), trunk[3] + v(-2.0, -0.2, 2.2)],
        vec![trunk[3], trunk[3] + v(1.8, -0.6, 1.6), trunk[3] + v(3.2, -1.2, 2.2)],
        vec![trunk[4], trunk[4] + v(0.2, -0.5, 1.5), trunk[4] + v(0.6, -1.2, 2.6)],
    ];
    for br in branches.iter() {
        thorny(cfg, &mut f, &br, cfg.pick(0.55, 0.7), &mut rng, 2, 0.15);
    }
    for br in branches.iter() {
        // leaf clumps at the branch ends
        let e = br[br.len() - 1];
        for _ in 0..3 {
            let c = e + rng.normal3(0.0, 1.0).zip(v(0.7, 0.7, 0.4), |a, b| a * b);
            f.add(
                Displace(
                    Ellipsoid(c, v(1.3, 1.2, 0.9), M3::ID),
                    |p: V3| 0.12 * nz.at(v(p[0] * 2.2, p[1] * 2.2, p[2] * 2.2)),
                    0.18,
                ),
                0.35,
            );
        }
    }
    // a ring of cut thorn branches lying round the grave
    for (a0, a1, rr) in [(200.0, 250.0, 8.6), (285.0, 335.0, 8.8), (100.0, 140.0, 9.0)] {
        let ptss = linspace(a0, a1, 4)
            .map(|a| v(rr * a.to_radians().cos(), 0.4 + rr * a.to_radians().sin(), hh + 0.05 + 0.1 * a.sin()))
            .collect::<Vec<_>>();
        thorny(cfg, &mut f, &ptss, cfg.pick(0.36, 0.55), &mut rng, cfg.choose(4, 3), 0.1);
    }
    // the broken yew-wood sword in front of him: the hilt half and the snapped-off point
    let (sw0, swd) = (v(3.6, -8.4, hh + 0.12), v(1.0, 0.25, 0.0).unit());
    let swn = v(-swd[1], swd[0], 0.0);
    let mw = M3([swd, swn, v(0.0, 0.0, 1.0)]);
    f.add(Cuboid(sw0 + swd * 1.6, v(1.7, 0.55, cfg.pick(0.32, 0.42)), 0.15, mw), 0.08); // blade stub
    f.add(Cuboid(sw0 - swd * 0.25, v(0.22, 1.25, 0.32), 0.12, mw), 0.06); // crossguard
    f.add(Cone(sw0 - swd * 0.3, sw0 - swd * 2.2, cfg.pick(0.3, 0.42), cfg.pick(0.3, 0.42)), 0.05); // grip
    f.add(Sphere(sw0 - swd * 2.35, cfg.pick(0.46, 0.52)), 0.05); // pommel
    let tipc = v(-3.4, -8.8, hh + 0.12);
    let td = v(-1.0, 0.45, 0.0).unit();
    let mt = M3([td, v(-td[1], td[0], 0.0), v(0.0, 0.0, 1.0)]);
    f.add(Cuboid(tipc, v(1.2, 0.5, cfg.pick(0.32, 0.4)), 0.15, mt), 0.08);
    f.add(Cone(tipc + td * 1.1, tipc + td * 2.2, cfg.pick(0.5, 0.55), cfg.r_feature(cfg.pick(0.08, 0.3))), 0.06); // the point
    // clip to the base
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = grounded(f.to_solid()?, 1.0, hh);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}

//! Wight, Medium, 25 mm base: a barrow-lord risen from its tomb, striding forward with its longsword raised
//! overhead to strike, the left hand thrust out, clawed fingers spread to drain the life from its victim.
//! It wears the corroded war gear it was buried in: a rust-pitted breastplate with riveted pauldrons over
//! a mail skirt, a tarnished circlet on its brow, and a long burial cloak that hangs from its shoulders
//! in tatters to the ground behind it.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::parts::{Panel, membrane, polyline};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, claws, fiend, garb, pose};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4545;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.108);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.0,
        pelvis: v(0.0, 0.6, zz(15.6)),
        pelvis_rot: v(4.0, 0.0, -6.0),
        chest_rot: v(10.0, 0.0, 10.0),
        head_rot: v(-6.0, 0.0, -6.0),
        span_mul: 0.9,
        ankle: Sides(v(-1.9, 3.6, zz(1.9)), v(2.2, -3.0, zz(1.9))),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.15, -1.0, 0.0)),
        knee_pole: Sides(v(-0.1, -1.0, 0.0), v(0.1, -1.0, 0.1)),
        hand: Sides(v(-3.0, 0.6, zz(31.0)), v(3.6, -7.6, zz(21.2))),
        elbow_pole: Sides(v(-1.0, 0.3, 0.0), v(0.6, 0.2, -1.0)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // a wasted corpse: the kit's abdomen, hips and buttocks pulled in so nothing bellies under the armour
    ops.extend(pose::torso(&jt, -1.0, 0.92));
    let hollow = |c: V3, r: V3| Ellipsoid(jt.pelvis + jt.rp * (c * s), r * s, jt.rp);
    ops[0] = add(hollow(v(0.0, 0.1, 0.1), v(2.2, 1.5, 1.9)), 0.0); // hips
    for (i, sx) in [(6, -1.0), (9, 1.0)] {
        ops[i] = add(hollow(v(sx * 1.35, 0.75, -0.55), v(1.1, 0.8, 1.15)), 0.7); // buttocks
    }
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.95, sx == 1.0));
        ops.extend(pose::leg(&jt, sx, 0.98));
        let (b, d) = pose::boot_ops(&jt, sx, false, 0.48, zz(0.15));
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = pose::head(cfg, &jt, true, false, 0.95, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    // armour: breastplate, pauldrons, mail skirt
    let pc = |q: V3| jt.chest + jt.rc * (q * s);
    let ppp = |q: V3| jt.pelvis + jt.rp * (q * s);
    ops.push(add(Ellipsoid(pc(v(0.0, -0.3, 0.1)), v(3.3, 2.35, 3.3) * s, jt.rc), 0.4)); // breastplate
    // mail skirt, A-line, to mid-thigh
    ops.push(add(Cone(ppp(v(0.0, 0.1, 0.2)), ppp(v(0.0, 0.3, -4.4)), 2.25 * s, 3.05 * s), 0.3));
    for sx in [-1.0, 1.0] {
        let sh = jt.sh[sx];
        ops.push(add(Ellipsoid(sh + jt.rc * v(sx * 0.3, 0.1, 0.4), v(1.8, 1.7, 1.2) * s, jt.rc), 0.3)); // pauldron
    }
    // the free hand: bony, clawed, reaching
    let mut hops = Vec::new();
    let wr = jt.wrist[1.0];
    claws::hand(cfg, &mut hops, wr, (jt.hand[1.0] - jt.elbow[1.0]).unit(), v(0.2, -0.2, -1.0), 1.0, 18.0, 30.0, 0.7, 18.0);
    // sword raised overhead in the right fist
    let hand_r = jt.hand[-1.0];
    let blade_up = v(0.25, 0.75, 0.6).unit(); // held back over the shoulder, ready to strike
    let bl = 12.0;
    let tip = hand_r + blade_up * (bl + 1.6);
    let sword = [bones::sword(cfg, tip, -blade_up, bl, 80.0), fiend::notch_and_rust(cfg, tip, -blade_up, bl, seed, 80.0, 5, 8)]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    let (fb, fd) = pose::fist(cfg, hand_r, -blade_up, v(-1.0, 0.2, 0.3).unit(), 1.0);
    ops.extend(fb);
    det.extend(fd);
    // the burial cloak: a panel between the two shoulder-to-hem edges, the hem torn
    let back = jt.rc * v(0.0, 1.0, 0.0);
    let (sh_l, sh_r) = (jt.sh[1.0] + back * 1.3, jt.sh[-1.0] + back * 1.3);
    let hem_l = v(4.6, 7.2, zz(0.6));
    let hem_r = v(-4.2, 8.0, zz(0.6));
    let aa = polyline(&[sh_l, sh_l + v(1.2, 2.4, -6.0), hem_l]);
    let bb = polyline(&[sh_r, sh_r + v(-1.2, 2.8, -6.0), hem_r]);
    let cloak = membrane(
        &aa,
        &bb,
        Panel { t: cfg.pick(0.85, 1.1), nu: 18, nv: 8, scallop: 0.12, sag: 2.2, hint: v(0.0, 1.0, 0.2), ..Panel::default() },
    );
    let body = ops.len();
    ops.extend([hops, sword, cloak].into_iter().flatten());
    let mut f = Field::from_ops(&ops, h, 1.2);
    // withered skin over the face, then the details
    f.apply_each(&det);
    for sx in [-1.0, 1.0] {
        f.sub(Ellipsoid(pp(v(sx * 1.3, -1.6, -0.95)), v(0.42, 0.5, 0.6) * jt.hs, M3::ID), 0.25); // hollow cheeks
        f.sub(Sphere(pp(v(sx * 0.6, -2.25, -0.02)), 0.44 * jt.hs), 0.15); // deeper sockets
        f.add(Sphere(pp(v(sx * 0.6, -2.0, -0.04)), cfg.r_feature(0.24)), 0.04); // a burning point in each
    }
    f.sub(Ellipsoid(pp(v(0.0, -2.3, -1.5)), v(0.6, 0.3, 0.24) * jt.hs, M3::ID), 0.08); // lipless mouth
    for j in 0..cfg.choose(6, 0) {
        // long teeth (resin only: below the nozzle)
        let x = -0.45 + 0.18 * j as f64;
        f.add(Cone(pp(v(x, -2.0, -1.28)), pp(v(x, -2.25, -1.62)), cfg.r_feature(0.18), cfg.r_feature(0.15)), 0.03);
    }
    for j in 0..7 {
        // long straggling locks from the crown
        let a = (-120.0 + 40.0 * j as f64).to_radians();
        let q0 = pp(v(1.6 * a.sin(), 0.6 + 1.2 * a.cos() * 0.5, 1.4));
        let q2 = q0 + v(0.5 * a.sin(), 0.8, -rng.uniform(3.5, 5.0));
        f.apply_ops(&bones::bezier_tube(q0, q0 + v(0.6 * a.sin(), 0.6, -1.0), q2, cfg.r_feature(0.46), cfg.tip(0.26), 7, 0.1));
    }
    // circlet on the brow
    f.add(Ring(pp(v(0.0, 0.15, 0.95)), (jt.rh * v(0.0, 0.18, 1.0)).unit(), 2.05 * jt.hs, cfg.r_feature(0.36)), 0.06);
    f.add(Cone(pp(v(0.0, -2.1, 1.0)), pp(v(0.0, -2.25, 1.7)), cfg.r_feature(0.32), cfg.tip(0.12)), 0.05); // its peak
    f.apply_each(&ops[body..]);
    // the breastplate's rolled rim round its lower edge and arm-holes, and a gorget round the throat
    f.add(Ring(pc(v(0.0, -0.35, -2.75)), (jt.rc * v(0.0, 0.25, 1.0)).unit(), 2.85 * s, cfg.r_feature(0.32)), 0.08);
    for sx in [-1.0, 1.0] {
        f.add(Ring(pc(v(sx * 2.75, -0.1, 1.2)), (jt.rc * v(sx * 1.0, 0.0, 0.35)).unit(), 1.35 * s, cfg.r_feature(0.3)), 0.08);
    }
    let g0 = pc(v(0.0, 0.15, 2.5));
    let gax = (jt.neck - g0).unit();
    for (r, dz) in [(1.75, 0.0), (1.55, 0.55)] {
        // two overlapping lames
        f.add(Cone(g0 + gax * (dz - 0.1), g0 + gax * (dz + 0.5), (r + 0.15) * s, r * s), 0.12);
    }
    f.add(Ring(g0 + gax * 1.05, gax.unit(), 1.45 * s, cfg.r_feature(0.28)), 0.06); // rolled top edge
    // sword belt at the waist
    f.add(Ring(ppp(v(0.0, 0.05, 0.75)), (jt.rp * v(0.0, 0.0, 1.0)).unit(), 2.3 * s, cfg.r_feature(0.42)), 0.1);
    // burial cloak: deep vertical folds and a few rents, so it hangs as cloth, not a board
    let mut rng_c = Rng::new(seed + 31);
    for u in linspace(0.1, 0.9, 7) {
        let mut line = Vec::new();
        for t in linspace(0.12, 0.92, 15) {
            let (aaa, bbb) = (aa(t), bb(t));
            let q0 = aaa + (bbb - aaa) * u;
            let o = v(q0[0], q0[1] - 4.0, q0[2]);
            // the cloak's outer face
            if let Some(q) = f.surface_point(o, v(0.0, 1.0, 0.0), 8.0) {
                line.push(q);
            }
        }
        if line.len() < 4 {
            continue;
        }
        let mut sm = line; // smooth the sampled line so the fold runs clean, not beaded
        for _ in 0..3 {
            let old = sm.clone();
            for i in 1..sm.len() - 1 {
                sm[i] = old[i - 1] * 0.25 + old[i] * 0.5 + old[i + 1] * 0.25;
            }
        }
        // troughs are left between the ridges: cutting them would thin the 0.85 mm panel
        for i in 0..sm.len() - 1 {
            // folds deepen toward the hem
            let (r0, r1) = (0.45 + 0.25 * i as f64 / sm.len() as f64, 0.45 + 0.25 * (i as f64 + 1.0) / sm.len() as f64);
            f.add(Cone(sm[i] - v(0.0, 0.22, 0.0), sm[i + 1] - v(0.0, 0.22, 0.0), r0, r1), 0.3);
        }
    }
    for _ in 0..cfg.choose(3, 0) {
        // rents torn through the lower cloak (resin only)
        let (u, t) = (rng_c.uniform(0.25, 0.75), rng_c.uniform(0.6, 0.85));
        let (aaa, bbb) = (aa(t), bb(t));
        let q0 = aaa + (bbb - aaa) * u;
        if let Some(q) = f.surface_point(v(q0[0], q0[1] - 4.0, q0[2]), v(0.0, 1.0, 0.0), 8.0) {
            f.sub(Ellipsoid(q, v(0.45, 1.6, 1.3), rot(0.0, rng_c.uniform(-15.0, 15.0), 0.0)), 0.1);
        }
    }
    // rust pits and rivets on the breastplate, rivets on the pauldrons, mail rings on the skirt
    for _ in 0..16 {
        if let Some(q) = f.surface_point(jt.chest, (jt.rc * v(rng.uniform(-0.9, 0.9), -1.0, rng.uniform(-0.6, 0.7))).unit(), 6.0)
        {
            f.sub(Sphere(q, rng.uniform(0.16, 0.26)), 0.05);
        }
    }
    for sx in [-1.0, 1.0] {
        for a in [-0.6, 0.0, 0.6] {
            if let Some(q) = f.surface_point(jt.sh[sx], (jt.rc * v(sx * 0.6 + a * 0.2, -0.6 + a, 0.8)).unit(), 5.0) {
                f.add(Sphere(q, cfg.r_feature(0.22)), 0.03);
            }
        }
    }
    // mail on the skirt only: a ring texture confined to a cylinder round the skirt's axis (it used to land on the cloak)
    let (sk0, sk1) = (ppp(v(0.0, 0.15, -0.3)), ppp(v(0.0, 0.25, -4.6)));
    let skax = (sk1 - sk0).unit();
    let skirt = |p: V3| {
        let w = p - sk0;
        let z = w.dot(skax);
        z > 0.0 && z < (sk1 - sk0).len() && (w - skax * z).len() < 3.6 * s
    };
    garb::mail(&mut f, skirt, sk0, -skax, jt.rp * v(0.0, -1.0, 0.0), cfg.pick(0.55, 0.8), cfg.pick(0.08, 0.1));
    // the cloak's hem torn into tongues trailing on the floor
    for t in linspace(0.05, 0.95, 7) {
        let q = hem_l + (hem_r - hem_l) * t + v(0.0, 0.3 * (9.0 * t).sin(), 0.2);
        let ln = rng.uniform(1.0, 2.2);
        f.add(Cone(q, q + v(rng.uniform(-0.4, 0.4), ln, -0.25), cfg.r_feature(0.48), cfg.r_feature(0.3)), 0.15);
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 6.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?;
    // barrow floor: a cracked burial urn, bones, a toppled grave marker
    let mut gops = Vec::new();
    let uc = v(-7.0, -6.0, zz(1.6));
    gops.push(add(Ellipsoid(uc, v(1.6, 1.6, 1.8), M3::ID), 0.0));
    gops.push(add(Cone(uc + v(0.0, 0.0, 1.4), uc + v(0.0, 0.0, 2.4), 1.0, 1.15), 0.4));
    // mouth, walls kept thick
    gops.push(sub(Cone(uc + v(0.0, 0.0, 1.6), uc + v(0.0, 0.0, 2.8), cfg.pick(0.42, 0.28), cfg.pick(0.42, 0.28)), 0.1));
    gops.push(sub(Cone(uc + v(-1.8, -0.6, 2.0), uc + v(-0.6, -1.6, -0.6), 0.14, 0.14), 0.03)); // crack
    gops.extend(bones::bone(cfg, v(5.0, -8.0, zz(0.45)), v(8.4, -5.4, zz(0.45)), 0.42, 0.75));
    gops.extend(bones::bone(cfg, v(-2.0, -9.2, zz(0.4)), v(0.8, -10.0, zz(0.4)), 0.36, 0.62));
    gops.push(add(Cuboid(v(6.6, 4.6, zz(0.65)), v(1.6, 2.6, 0.6), 0.2, rot(0.0, 8.0, 30.0)), 0.0)); // toppled grave marker
    gops.push(sub(Cone(v(5.9, 3.4, zz(1.35)), v(7.3, 5.8, zz(1.35)), 0.14, 0.14), 0.03)); // its worn inscription line
    let ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}

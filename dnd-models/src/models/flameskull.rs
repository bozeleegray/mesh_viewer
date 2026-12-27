//! Flameskull, Tiny (on a 25 mm base): the burning skull of a dead wizard hovering over the flagstones
//! of its crypt, jaw dropped in a cackle, a pinpoint of light burning deep in each orbit, wreathed in a
//! mane of flame that streams up and back off the cranium. Beneath it a twisting column of fire pours
//! down from the base of the skull to a burning pool on the floor and holds it aloft, with two smaller
//! licks spiralling round the column. Around it lies what is left of its study: a broken tomb slab, an
//! open spellbook with fanned pages, two half-melted candle stubs with wax runs and a scatter of bones.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, linspace, rot, v};
use crate::kits::{bones, fiend, monster};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 909;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.085);
    let mut rng = Rng::new(seed);
    let s = 1.25;
    let sc = v(0.3, -0.6, hh + 12.2); // cranium centre
    let s_r = rot(-16.0, 0.0, 14.0); // chin up, turned to its left
    let pp = |q: V3| sc + s_r * q * s;
    let (ops, _) = monster::undead::skull_ops(cfg, sc, s_r, s, 24.0, true);
    let mut f = Field::from_ops(&ops, h, 3.5);
    // cracks across the cranium and a chipped brow
    for [a, b, c] in
        [[v(0.4, -1.2, 1.9), v(0.9, 0.2, 2.1), v(1.5, 1.0, 1.4)], [v(-0.6, 0.6, 2.0), v(-1.3, 1.2, 1.4), v(-1.8, 1.0, 0.6)]]
    {
        let (pa, pb, pc) = (pp(a), pp(b), pp(c));
        f.sub(Cone(pa, pb, 0.11, 0.11), 0.03);
        f.sub(Cone(pb, pc, 0.11, 0.11), 0.03);
    }
    f.sub(Sphere(pp(v(1.2, -2.2, 0.15)), 0.32), 0.08);
    // crisp teeth: square-edged crowns over the kit's rounded ones, each turned to the line of the arch,
    // so the cackling jaw reads sharp at this scale
    let hinge = v(0.0, -0.05, -1.2);
    let rj = rot(24.0, 0.0, 0.0);
    let jt = |q: V3| hinge + rj * (q - hinge);
    for i in 0..8 {
        let a = (-60.0 + i as f64 * (120.0 / 7.0)).to_radians();
        let q = v(0.92 * a.sin(), -1.62 - 0.88 * a.cos(), -2.12);
        f.add(Cuboid(pp(q), v(0.17, 0.13, cfg.pick(0.26, 0.3)) * s, 0.03, s_r * rot(0.0, 0.0, -a.to_degrees())), 0.02);
        let a = (-58.0 + i as f64 * (116.0 / 7.0)).to_radians();
        let q = jt(v(0.82 * a.sin(), -1.55 - 0.8 * a.cos(), -2.16));
        f.add(Cuboid(pp(q), v(0.16, 0.12, cfg.pick(0.24, 0.28)) * s, 0.03, s_r * rj * rot(0.0, 0.0, -a.to_degrees())), 0.02);
    }
    // pinpoints of light deep in the orbits
    for sx in [-1.0, 1.0] {
        // rooted in the orbit
        f.add(Cone(pp(v(sx * 0.8, -1.45, -0.38)), pp(v(sx * 0.82, -1.78, -0.38)), cfg.r_feature(0.3), cfg.r_feature(0.24)), 0.08);
    }
    // flames: a cap of fire hugging the back and crown, with licks streaming up and back off it
    let mut fops = Vec::new();
    let back = s_r * v(0.0, 1.0, 0.35).unit();
    fops.push(add(Ellipsoid(pp(v(0.0, 0.9, 0.5)), v(2.05, 2.0, 2.0) * s, s_r), 0.0));
    for _ in 0..16 {
        let th = rng.uniform(-1.3, 1.3); // around the cranium, side to side
        let ph = rng.uniform(0.0, 1.2); // front-to-back over the top
        let q = v(2.0 * th.sin(), -0.8 + 2.4 * ph, 2.1 * th.cos() * (1.0 - 0.2 * ph));
        let root = pp(q * 0.92);
        let nrm = (s_r * q).unit();
        let up = (nrm * 0.5 + v(0.0, 0.0, 1.0) * 0.8 + back * 0.3).unit();
        let ln = (2.6 + 3.0 * th.cos() * (0.5 + 0.5 * ph)) * rng.uniform(0.7, 1.1);
        fiend::lick(cfg, &mut fops, root, up, ln, cfg.r_feature(0.95), &mut rng, back + v(0.0, 0.0, 0.5), true, 9);
    }
    let cap_c = pp(v(0.0, 0.9, 0.5));
    for _ in 0..14 {
        // licks covering the back of the cap, streaming up and back
        let a = rng.uniform(-1.3, 1.3);
        let b = rng.uniform(-0.9, 0.5);
        let q = v(a.sin() * b.cos(), a.cos() * b.cos(), b.sin()); // local, toward +Y
        let dn = (s_r * q).unit();
        let root = cap_c + dn * 1.9 * s;
        // long licks swept hard back off the back of the cap, so the back view reads as fire
        fiend::lick(
            cfg,
            &mut fops,
            root,
            (dn * 0.4 + back * 0.3 + v(0.0, 0.0, 1.0)).unit(),
            rng.uniform(3.6, 5.4),
            cfg.r_feature(0.9),
            &mut rng,
            back * 0.9 + v(0.0, 0.0, 0.7),
            true,
            9,
        );
    }
    for sx in [-1.0, 1.0] {
        // licks off the temples and the back of the jaw
        for q in [v(sx * 1.95, 0.0, -0.4), v(sx * 1.6, 0.8, -1.5)] {
            fiend::lick(
                cfg,
                &mut fops,
                pp(q),
                (s_r * v(sx * 0.8, 0.6, 0.6)).unit(),
                rng.uniform(1.8, 2.6),
                cfg.r_feature(0.7),
                &mut rng,
                back + v(0.0, 0.0, 0.7),
                true,
                9,
            );
        }
    }
    // the column of fire holding it up, from under the skull to a burning pool on the floor
    let top = pp(v(0.0, 0.6, -1.6));
    let bot = v(0.6, 1.4, hh + 0.3);
    let mid = (top + bot) * 0.5 + v(-0.9, 0.6, 0.0);
    fops.extend(bones::bezier_tube(top, mid, bot + v(0.0, 0.0, 1.0), 0.95, 1.6, 12, 0.5));
    fops.push(add(Ellipsoid(bot + v(0.0, 0.0, 0.35), v(3.0, 2.6, 0.7), M3::ID), 0.7)); // pool of fire
    for i in 0..3 {
        // three braided strands twisting round the column, giving it a twisted profile
        let a0 = 2.0 * PI * i as f64 / 3.0;
        let mut pts = Vec::new();
        for u in linspace(0.02, 0.95, 26) {
            let c = top * (1.0 - u).powi(2) + mid * (2.0 * (1.0 - u) * u) + (bot + v(0.0, 0.0, 1.0)) * (u * u);
            let tg = ((mid - top) * (2.0 * (1.0 - u)) + (bot + v(0.0, 0.0, 1.0) - mid) * (2.0 * u)).unit();
            let (uu, vv, _) = frame(tg, UP);
            let a = a0 + 4.4 * u;
            pts.push(c + (uu * a.cos() + vv * a.sin()) * (0.85 + 0.5 * u));
        }
        for (j, (q0, q1)) in pts.windows(2).map(|w| (w[0], w[1])).enumerate() {
            let r = 0.62 + 0.3 * j as f64 / pts.len() as f64;
            fops.push(add(Cone(q0, q1, r, r + 0.3 / pts.len() as f64), 0.35));
        }
    }
    for i in 0..5 {
        // flicker ridges: thin flames running up the column between the strands
        let a0 = 2.0 * PI * i as f64 / 5.0 + 0.3;
        let mut pts = Vec::new();
        for u in linspace(0.25, 0.85, 12) {
            let c = top * (1.0 - u).powi(2) + mid * (2.0 * (1.0 - u) * u) + (bot + v(0.0, 0.0, 1.0)) * (u * u);
            let tg = ((mid - top) * (2.0 * (1.0 - u)) + (bot + v(0.0, 0.0, 1.0) - mid) * (2.0 * u)).unit();
            let (uu, vv, _) = frame(tg, UP);
            let a = a0 - 1.2 * u + 0.25 * (9.0 * u + i as f64).sin();
            pts.push(c + (uu * a.cos() + vv * a.sin()) * (1.05 + 0.45 * u));
        }
        for (q0, q1) in pts.windows(2).map(|w| (w[0], w[1])) {
            fops.push(add(Cone(q0, q1, cfg.r_feature(0.34), cfg.r_feature(0.34)), 0.25));
        }
    }
    for u in [0.3_f64, 0.45, 0.6, 0.75] {
        // tongues peeling up off the column
        let c = top * (1.0 - u).powi(2) + mid * (2.0 * (1.0 - u) * u) + (bot + v(0.0, 0.0, 1.0)) * (u * u);
        let a = rng.uniform(0.0, 2.0 * PI);
        let d = v(a.cos(), a.sin(), 0.0);
        fiend::lick(
            cfg,
            &mut fops,
            c + d * 1.1,
            d * 0.6 + v(0.0, 0.0, 1.0),
            rng.uniform(1.6, 2.4),
            cfg.r_feature(0.6),
            &mut rng,
            v(d[0] * 0.5, d[1] * 0.5, 1.0),
            false,
            9,
        );
    }
    for k in 0..7 {
        // tongues licking up off the pool
        let a = 2.0 * PI * k as f64 / 7.0 + rng.uniform(-0.2, 0.2);
        let q0 = bot + v(a.cos() * 2.2, a.sin() * 1.8, 0.4);
        fiend::lick(
            cfg,
            &mut fops,
            q0,
            v(a.cos() * 0.3, a.sin() * 0.3, 1.0),
            rng.uniform(1.6, 2.6),
            cfg.r_feature(0.7),
            &mut rng,
            v(a.cos() * 0.4, a.sin() * 0.4, 1.0),
            false,
            9,
        );
    }
    let mut fire = Field::from_ops(&fops, h, 0.8);
    for fl in [&mut f, &mut fire] {
        fl.floor(hh - 0.6);
        fl.within(r_top - 0.25);
    }
    let tp = f.surface_point(sc + v(0.0, 0.0, 0.0), v(0.0, 0.0, 1.0), 40.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?.union(&fire.to_solid()?);
    // crypt floor dressing
    let mut gops = Vec::new();
    // broken tomb slab: two pieces, one tilted up on the other's edge
    gops.push(add(Cuboid(v(-6.0, 4.6, hh + 0.35), v(3.0, 2.2, 0.5), 0.15, rot(0.0, 0.0, 18.0)), 0.0));
    gops.push(add(Cuboid(v(-5.4, 7.6, hh + 1.0), v(2.2, 1.1, 0.45), 0.15, rot(-22.0, 0.0, 14.0)), 0.0));
    for [x, y] in [[-6.6, 8.0], [-4.0, 8.6]] {
        // rubble wedged under the raised edge, so the slab is not a bare overhang
        gops.push(add(Ellipsoid(v(x, y, hh + 0.45), v(0.9, 0.7, 0.75), rot(0.0, 0.0, 30.0)), 0.25));
    }
    gops.push(sub(Cone(v(-8.6, 3.8, hh + 0.85), v(-4.0, 5.4, hh + 0.85), 0.14, 0.14), 0.03)); // carved border line
    gops.push(sub(Cone(v(-8.0, 5.6, hh + 0.85), v(-3.4, 7.1, hh + 0.85), 0.14, 0.14), 0.03));
    // open spellbook in front of the skull: two covers in a shallow V, a thick page block on each, ruled
    let bc = v(4.4, -6.4, hh + 0.15);
    let b_r = rot(0.0, 0.0, -24.0);
    for sx in [-1.0, 1.0] {
        let c_r = b_r * rot(0.0, sx * 7.0, 0.0);
        gops.push(add(Cuboid(bc + b_r * v(sx * 1.75, 0.0, 0.35), v(1.75, 2.3, 0.22), 0.1, c_r), 0.0)); // cover
        gops.push(add(Cuboid(bc + b_r * v(sx * 1.6, 0.0, 0.8), v(1.5, 2.05, 0.35), 0.25, c_r), 0.15)); // pages
        for j in 0..4 {
            // text lines
            let y = -1.3 + 0.85 * j as f64;
            gops.push(sub(Cuboid(bc + b_r * v(sx * 1.7, y, 1.15 + sx * 0.0), v(1.0, 0.07, 0.12), 0.0, c_r), 0.02));
        }
    }
    gops.push(add(Cone(bc + b_r * v(0.0, -2.3, 0.45), bc + b_r * v(0.0, 2.3, 0.45), 0.38, 0.38), 0.05)); // spine
    for (j, ang) in [28.0, 52.0, 76.0].into_iter().enumerate() {
        // a fan of pages lifting off the right-hand block, turning in the heat
        let p_r = b_r * rot(0.0, -ang, 0.0);
        gops.push(add(
            Cuboid(
                bc + b_r * v(0.15, 0.0, 1.15) + p_r * v(1.35, 0.0, 0.0),
                v(1.3, 1.95 - 0.1 * j as f64, cfg.pick(0.3, 0.52)),
                0.14,
                p_r,
            ),
            0.06,
        ));
    }
    // candle stubs with wax runs and a puddle
    for V3([cx, cy, ht]) in [v(-7.8, -3.6, 2.4), v(7.6, 2.4, 1.6)] {
        let c0 = v(cx, cy, hh);
        gops.push(add(Ellipsoid(c0 + v(0.0, 0.0, 0.1), v(1.3, 1.1, 0.3), M3::ID), 0.2)); // wax puddle
        gops.push(add(Cone(c0, c0 + v(0.0, 0.0, ht), 0.7, 0.62), 0.2));
        for a in [0.4_f64, 2.3, 4.4] {
            gops.extend(bones::bezier_tube(
                c0 + v(0.62 * a.cos(), 0.62 * a.sin(), ht - 0.1),
                c0 + v(0.75 * a.cos(), 0.75 * a.sin(), ht * 0.6),
                c0 + v(0.85 * a.cos(), 0.85 * a.sin(), 0.3),
                cfg.r_feature(0.24),
                cfg.r_feature(0.32),
                5,
                0.12,
            ));
        }
        // wick
        gops.push(add(Cone(c0 + v(0.0, 0.0, ht), c0 + v(0.05, 0.0, ht + 0.5), cfg.r_feature(0.16), cfg.r_feature(0.16)), 0.05));
        let fl0 = c0 + v(0.05, 0.0, ht + 0.95); // the candle flame: a teardrop on the wick, leaning in the draught
        gops.push(add(Ellipsoid(fl0, v(0.42, 0.38, 0.6), M3::ID), 0.15));
        gops.push(add(
            Cone(fl0 + v(0.0, 0.0, 0.2), fl0 + v(-0.25, 0.1, 1.2), cfg.pick(0.36, 0.5), cfg.pick(cfg.r_feature(0.16), 0.5)),
            0.2,
        ));
    }
    // scattered bones: a long bone, a rib and a jaw fragment
    gops.extend(bones::bone(cfg, v(2.2, 6.8, hh + 0.35), v(7.2, 5.6, hh + 0.35), 0.38, 0.7));
    gops.extend(bones::bezier_tube(
        v(-3.0, -8.6, hh + 0.25),
        v(-1.2, -9.6, hh + 0.7),
        v(0.6, -9.0, hh + 0.25),
        cfg.r_feature(0.32),
        cfg.r_feature(0.24),
        7,
        0.05,
    ));
    let ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}

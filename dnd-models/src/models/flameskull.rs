//! Flameskull, Tiny (on a 25 mm base): the burning skull of a dead wizard has caught a goblin making off
//! with its spellbook. It has shot off its stone pedestal in a sweeping trail of fire and comes down on the
//! thief, jaw gaping, a pinpoint of light in each orbit, its mane of flame streaming back. The goblin runs
//! over the flagstones of the crypt with the book hugged to its chest, eyes wide and the seat of its
//! breeches alight. Behind lie the pages it dropped, two half-melted candle stubs and a scatter of bones.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, linspace, rot, v};
use crate::kits::goblin::{self, Mood, foot_ops};
use crate::kits::limbs::limb_swell;
use crate::kits::place::{Local, two_bone};
use crate::kits::{bones, fiend, folk, monster};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// The thief, running toward -X with the spellbook hugged to its chest and the seat of its breeches alight.
/// `g`: the top of the base. Returns the parts of the goblin and those of the flames at its back.
fn thief(cfg: &Cfg, g: f64, rng: &mut Rng) -> (Vec<Op>, Vec<Op>) {
    let at = |x: f64, y: f64, z: f64| v(x, y, g + z);
    let mut o = Vec::new();
    let hip = at(-4.2, -1.0, 4.5);
    let chest = at(-5.3, -1.2, 7.1);
    // seat of the breeches, belly and hunched back
    o.push(add(Ellipsoid(hip, v(1.55, 1.45, 1.35), M3::ID), 0.3));
    o.push(add(limb_swell(&[hip, hip.lerp(chest, 0.5), chest], &[1.25, 1.15, 1.45], 6, &[]), 0.5));
    o.push(add(Ellipsoid(chest, v(1.65, 1.65, 1.7), M3::ID), 0.45));
    let belt = |w: f64| hip + v(1.5 * w.cos(), 1.4 * w.sin(), 0.8 + 0.25 * w.cos());
    let ring: Vec<V3> = linspace(0.0, 2.0 * PI, 21).map(belt).collect();
    for (a, b) in ring.windows(2).map(|w| (w[0], w[1])) {
        o.push(add(Cone(a, b, cfg.pick(0.32, 0.5), cfg.pick(0.32, 0.5)), 0.06));
    }

    // legs: the right one planted ahead, the left one kicked up behind. side: -1 right, +1 left (nearer the viewer)
    let fwd = v(-1.0, -0.1, 0.0).unit();
    for (side, knee, ankle, ground) in [
        (1.0, at(-6.9, -2.2, 3.4), at(-7.2, -2.1, 1.05), g - 0.35),
        (-1.0, at(-2.6, 0.2, 2.5), at(-0.6, 0.4, 3.5), g + 2.6),
    ] {
        let h = hip + v(0.0, -0.8 * side, -0.3);
        o.push(add(Sphere(h, 1.05), 0.35));
        o.push(add(limb_swell(&[h, h.lerp(knee, 0.5), knee], &[1.1, 0.95, 0.72], 6, &[]), 0.35));
        o.push(add(limb_swell(&[knee, knee.lerp(ankle, 0.5), ankle], &[0.68, 0.66, 0.52], 6, &[(0.35, 0.1)]), 0.2));
        o.push(add(Ring(knee.lerp(ankle, 0.28), (ankle - knee).unit(), 0.68, cfg.pick(0.3, 0.5)), 0.08)); // ragged cuff
        let (body, det) = foot_ops(cfg, ankle, fwd, ground, side, 0.0, 0.8, knee - ankle);
        o.extend(body);
        o.extend(det);
    }
    // the ball of the planted foot pressed well into the stones
    o.push(add(Ellipsoid(at(-8.4, -2.2, -0.05), v(0.75, 0.55, 0.5), M3::ID), 0.2));

    // the spellbook, its front board to the viewer
    let z = v(-0.45, -0.89, 0.0).unit();
    let bk = Local::new(at(-6.2, -2.75, 6.1), M3([UP.cross(z), UP, z]), 1.0);
    let half = [1.55, 1.85, 0.8];
    o.extend(folk::book(cfg, &bk, half));
    // a clasp and a boss on the front board, so it reads as a wizard's book
    o.push(add(bk.ell([0.1, 0.0, half[2]], [0.55, 0.55, 0.3]), 0.04));
    o.push(add(bk.cuboid([half[0] - 0.2, 0.0, half[2]], [0.45, 0.35, 0.25], 0.1), 0.04));

    // arms round the book: the near hand over the front board, the far hand on its leading edge
    let near = (chest + v(0.2, -1.35, 0.6), bk.p(1.0, -0.7, half[2] + 0.35), v(0.6, -0.6, -1.0));
    let far = (chest + v(0.0, 1.35, 0.7), bk.p(-half[0] - 0.2, -0.5, 0.0), v(0.2, 1.0, -0.6));
    for (sh, hand, pole) in [near, far] {
        let (el, _) = two_bone(sh, hand, 2.3, 2.3, pole);
        o.push(add(Sphere(sh, 0.85), 0.35));
        o.push(add(limb_swell(&[sh, sh.lerp(el, 0.5), el], &[0.75, 0.68, 0.55], 6, &[]), 0.25));
        o.push(add(limb_swell(&[el, el.lerp(hand, 0.5), hand], &[0.55, 0.58, 0.45], 6, &[]), 0.15));
        o.push(add(Ellipsoid(hand, v(0.6, 0.6, 0.55), M3::ID), 0.12));
    }
    // long fingers spread over the front board and curled round the leading edge
    for i in 0..3 {
        let y = -1.05 + 0.6 * f64::from(i);
        let r = cfg.pick(0.32, 0.5);
        o.push(add(Cone(near.1, bk.p(-0.55, y, half[2] + 0.2), r, r * 0.95), 0.08));
        let knuckle = bk.p(-half[0] - 0.1, y, half[2] + 0.1);
        o.push(add(Cone(far.1, knuckle, r, r), 0.08));
        o.push(add(Cone(knuckle, bk.p(-half[0] + 0.7, y, half[2] + 0.15), r, r * 0.9), 0.06));
    }

    // the head, looking out of the picture in terror, ears blown back
    let head = Local::new(at(-6.4, -1.8, 9.8), rot(-6.0, 0.0, -35.0), 0.95);
    o.push(add(Cone(chest + v(-0.2, -0.1, 0.8), head.p(0.0, 0.5, -0.9), 0.9, 0.85), 0.4));
    let tips = [[4.2, 1.5, 1.3], [4.2, 1.5, 0.9]];
    o.extend(goblin::head_ears(cfg, &head, Mood::Stare, tips));
    for (side, tip) in [(-1.0, tips[0]), (1.0, tips[1])] {
        // a thicker midrib behind each ear, so that the leaf does not print too thin
        let (a, b) = (head.p(1.75 * side, 0.5, 0.3), head.p(tip[0] * side * 0.93, tip[1] + 0.1, tip[2] * 0.93));
        o.push(add(Cone(a, b, 0.45, cfg.pick(0.32, 0.5)), 0.15));
    }
    for (x, y) in [(-0.5, 0.2), (0.4, 0.6), (0.0, 1.3)] {
        // tufts of hair streaming back
        o.push(add(head.vine(&[[x, y, 2.0], [1.3 * x, y + 1.1, 2.7], [1.8 * x, y + 2.4, 2.8]], &[0.45, 0.4, cfg.pick(0.3, 0.5)]), 0.12));
    }

    // the seat of the breeches alight
    let mut fops = Vec::new();
    for (dy, len, r) in [(-0.8, 2.8, 0.65), (0.0, 3.8, 0.85), (0.85, 3.0, 0.7)] {
        let root = hip + v(0.9, dy, 0.25);
        let dir = v(0.8, 0.25 * dy, 0.75);
        fiend::lick(cfg, &mut fops, root, dir, len, cfg.r_feature(r), rng, v(0.5, 0.0, 1.0), true, 9);
    }
    (o, fops)
}

/// The pinpoints of light in the orbits; `pp` places a point of the skull. Their radius does not grow with the skull, so they
/// start in the bone behind the orbit (its back is at y = -1.16): from inside the orbit they hung free once the skull was
/// scaled above 1.25.
fn lights(cfg: &Cfg, pp: impl Fn(V3) -> V3) -> [Op; 2] {
    [-1.0, 1.0].map(|sx| {
        let (root, tip) = (pp(v(sx * 0.8, -1.0, -0.38)), pp(v(sx * 0.82, -1.78, -0.38)));
        add(Cone(root, tip, cfg.r_feature(0.3), cfg.r_feature(0.24)), 0.08)
    })
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 909;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.085);
    let mut rng = Rng::new(seed);
    let s = 1.25;
    let sc = v(0.5, -0.1, hh + 13.4); // cranium centre
    let s_r = rot(14.0, 0.0, -55.0); // face down on the thief, turned a little to the viewer
    let pp = |q: V3| sc + s_r * q * s;
    let gape = 38.0;
    let (ops, _) = monster::undead::skull_ops(cfg, sc, s_r, s, gape, true);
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
    // so the gaping jaw reads sharp at this scale
    let hinge = v(0.0, -0.05, -1.2);
    let rj = rot(gape, 0.0, 0.0);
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
    f.apply_each(&lights(cfg, pp));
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
    // the trail of fire it rides, sweeping up from the top of its pedestal to the back of the skull
    let top = pp(v(0.0, 1.3, -0.4));
    let bot = v(7.0, 2.8, hh + 4.6);
    let mid = v(9.2, 2.2, hh + 13.0);
    let path = |u: f64| top * (1.0 - u).powi(2) + mid * (2.0 * (1.0 - u) * u) + bot * (u * u);
    let tangent = |u: f64| ((mid - top) * (2.0 * (1.0 - u)) + (bot - mid) * (2.0 * u)).unit();
    fops.extend(bones::bezier_tube(top, mid, bot, 1.45, 1.0, 16, 0.5));
    for i in 0..3 {
        // three braided strands twisting round the trail
        let a0 = 2.0 * PI * i as f64 / 3.0;
        let pts: Vec<V3> = linspace(0.03, 0.97, 26)
            .map(|u| {
                let (uu, vv, _) = frame(tangent(u), UP);
                let a = a0 + 5.0 * u;
                path(u) + (uu * a.cos() + vv * a.sin()) * (0.95 - 0.3 * u)
            })
            .collect();
        for (j, (q0, q1)) in pts.windows(2).map(|w| (w[0], w[1])).enumerate() {
            let r = 0.62 - 0.2 * j as f64 / pts.len() as f64;
            fops.push(add(Cone(q0, q1, r, r), 0.35));
        }
    }
    for u in [0.2_f64, 0.36, 0.52, 0.68] {
        // tongues torn off the outer side of the trail, streaming back the way it came
        let t = tangent(u);
        let (uu, vv, _) = frame(t, UP);
        let out = if uu[0] > 0.0 { uu } else { uu * -1.0 };
        let d = out * 0.7 + t * 0.7 + vv * rng.uniform(-0.3, 0.3);
        fiend::lick(cfg, &mut fops, path(u) + out * 0.8, d, rng.uniform(1.8, 2.8), cfg.r_feature(0.65), &mut rng, t + UP * 0.6, false, 9);
    }
    let mut fire = Field::from_ops(&fops, h, 0.8);
    for fl in [&mut f, &mut fire] {
        fl.floor(hh - 0.6);
        fl.within(r_top - 0.25);
    }
    let tp = f.surface_point(sc + v(0.0, 0.0, 0.0), v(0.0, 0.0, 1.0), 40.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let (thief_ops, ember_ops) = thief(cfg, hh, &mut rng);
    let mut gob = Field::from_ops(&thief_ops, h, 0.8);
    let mut embers = Field::from_ops(&ember_ops, h, 0.8);
    for fl in [&mut gob, &mut embers] {
        fl.floor(hh - 0.6);
        fl.within(r_top - 0.25);
    }
    gob.fill_voids();
    let m_fig = f.to_solid()?.union(&fire.to_solid()?).union(&gob.to_solid()?).union(&embers.to_solid()?);
    // crypt floor dressing
    let mut gops = Vec::new();
    // the pedestal it has just left: a plinth, a round shaft and a moulded cap, the edges chipped
    let pc = v(7.0, 2.8, hh);
    let turn = rot(0.0, 0.0, 20.0);
    gops.push(add(Cuboid(pc + v(0.0, 0.0, 0.45), v(2.1, 2.1, 0.75), 0.2, turn), 0.0));
    gops.push(add(Cone(pc + v(0.0, 0.0, 1.0), pc + v(0.0, 0.0, 4.0), 1.55, 1.35), 0.15));
    for z in [1.45, 3.7] {
        gops.push(add(Ring(pc + v(0.0, 0.0, z), UP, 1.5, cfg.pick(0.32, 0.5)), 0.08));
    }
    gops.push(add(Cuboid(pc + v(0.0, 0.0, 4.5), v(1.95, 1.95, 0.55), 0.18, turn), 0.1));
    gops.push(sub(Sphere(pc + turn * v(-2.1, -2.1, 5.1), 0.8), 0.08));
    gops.push(sub(Sphere(pc + turn * v(2.2, -1.9, 0.9), 0.7), 0.08));
    // pages torn out of the book, dropped along the way
    for (x, y, a) in [(-0.6, -5.4, 24.0), (2.8, -7.0, -38.0), (-4.4, -7.6, 8.0)] {
        gops.push(add(Cuboid(v(x, y, hh + 0.1), v(1.0, 1.35, 0.36), 0.1, rot(0.0, 0.0, a)), 0.05));
        for j in 0..3 {
            let d = rot(0.0, 0.0, a) * v(0.0, -0.6 + 0.6 * f64::from(j), 0.0);
            gops.push(sub(Cuboid(v(x, y, hh + 0.45) + d, v(0.65, 0.08, 0.12), 0.0, rot(0.0, 0.0, a)), 0.02));
        }
    }
    // candle stubs with wax runs and a puddle
    for V3([cx, cy, ht]) in [v(-3.0, 7.4, 2.4), v(7.4, -4.4, 1.6)] {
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
    gops.extend(bones::bone(cfg, v(0.4, 7.8, hh + 0.35), v(5.2, 7.0, hh + 0.35), 0.38, 0.7));
    gops.extend(bones::bezier_tube(
        v(-8.4, 3.6, hh + 0.25),
        v(-7.6, 5.6, hh + 0.7),
        v(-5.8, 6.4, hh + 0.25),
        cfg.r_feature(0.32),
        cfg.r_feature(0.24),
        7,
        0.05,
    ));
    let ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lights hold to the bone at any scale of the skull (#2116).
    #[test]
    fn lights_are_rooted() -> Result<()> {
        for fdm in [false, true] {
            let cfg = Cfg { fdm, ..Cfg::default() };
            for s in [1.0, 1.25, 1.3, 1.4, 1.6] {
                let (skull, _) = monster::undead::skull_ops(&cfg, V3::default(), M3::ID, s, 38.0, false);
                // the orbits and what lies round them
                let (mut f, at) = (Field::new(v(-2.0, -2.6, -1.1) * s, v(2.0, 0.0, 0.5) * s, 0.06), |q: V3| q * s);
                f.apply_ops(&skull);
                f.apply_each(&lights(&cfg, at));
                assert_eq!(f.to_solid()?.decompose().len(), 1, "fdm {fdm}, skull scaled by {s}");
            }
        }
        Ok(())
    }
}

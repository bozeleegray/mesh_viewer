//! Vrock, Large, 50 mm base: a vulture-headed demon landing on a heap of bones, great ragged feathered
//! wings raised, the long bare neck craned forward, the hooked beak open in a screech, the clawed hands and
//! taloned feet raking out.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::fur::{FurRegion, LockFur, fur_pass};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::vrock::scaled;
use crate::kits::parts::Band;
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, claws, griffon, parts, pose};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Ring, Sphere, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const WS: f64 = 1.55;
/// The Griffon's feathered wing re-jointed to spread wide and half raised, its primaries ragged: uneven
/// lengths, some torn short, gaps between them, notched tips. Built around the shoulder at the origin.
fn ragged_wing_ops(cfg: &Cfg, sx: f64, rng: &mut Rng) -> Vec<Op> {
    let z = |x: f64, y: f64, zz: f64| v(sx * x, y, zz);
    let (el, wr, hd) = (z(2.7, 1.4, 1.7), z(5.2, 1.0, 3.3), z(7.3, 0.5, 4.6));
    let span = (hd - wr).unit();
    let back0 = v(0.0, 0.5, -0.87).unit(); // the feathers hang down and back from the arm, broad side to the front
    let back = (back0 - span * back0.dot(span)).unit();
    let nrm = span.cross(back).unit();
    let mut ops = vec![
        add(Cone(V3::default(), el, 0.62, 0.48), 0.3),
        add(Cone(el, wr, 0.48, 0.38), 0.2),
        add(Cone(wr, hd, 0.38, 0.28), 0.15),
    ];
    let hh = cfg.pick(0.2, 0.3);
    for i in 0..10 {
        // primaries: uneven, a few torn short, splayed with gaps
        let t = i as f64 / 9.0;
        let root = hd + (wr - hd) * t * 0.9;
        let ph = (4.0 + 72.0 * t + rng.uniform(-4.0, 4.0)).to_radians();
        let d = (span * ph.cos() + back * ph.sin()).unit();
        let ll = (4.3 - 1.2 * t) * (if [2, 6].contains(&i) { rng.uniform(0.55, 0.75) } else { rng.uniform(0.9, 1.08) });
        ops.push(add(Band::new(root + d * ll * 0.5 + nrm * 0.05 * i as f64, nrm, ll * 0.5, 0.42, hh, Some(d)), 0.05));
    }
    for i in 0..8 {
        // secondaries along the forearm
        let t = i as f64 / 7.0;
        let root = wr + (el - wr) * t;
        let d = (back - span * 0.15).unit();
        let ll = (3.3 - 0.4 * t) * rng.uniform(0.85, 1.05);
        ops.push(add(Band::new(root + d * ll * 0.5 - nrm * 0.04 * i as f64, nrm, ll * 0.5, 0.5, hh, Some(d)), 0.05));
    }
    for i in 0..3 {
        // tertials by the body
        let root = el * (1.0 - i as f64 / 3.0);
        let d = (back + v(0.0, 0.0, -0.3)).unit();
        ops.push(add(Band::new(root + d * 1.2, nrm, 1.3, 0.55, hh, Some(d)), 0.05));
    }
    for [a, b] in [[V3::default(), el], [el, wr], [wr, hd]] {
        // coverts over the arm
        let m = (a + b) / 2.0 + back * 0.8;
        ops.push(add(Band::new(m, nrm, (b - a).len() * 0.6, 1.1, hh + 0.12, Some((b - a).unit())), 0.3));
    }
    for i in 0..7 {
        // a row of greater coverts
        let root = wr + (el - wr) * (i as f64 / 6.0);
        let d = (back - span * 0.1).unit();
        ops.push(add(Band::new(root + d * 0.95 + nrm * 0.2, nrm, 0.95, 0.42, hh, Some(d)), 0.05));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1044;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.15);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.6,
        pelvis: v(0.0, 2.4, zz(20.6)),
        pelvis_rot: v(14.0, 0.0, 0.0),
        chest_rot: v(26.0, 0.0, 6.0),
        head_rot: v(-20.0, 0.0, 0.0),
        span_mul: 0.95,
        leg_mul: 1.0,
        arm_mul: 1.15,
        ankle: Sides(v(-4.2, 5.0, zz(5.4)), v(4.0, -2.0, zz(5.0))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.4, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        hand: Sides(v(-11.0, -9.0, zz(23.5)), v(10.0, -10.0, zz(18.5))),
        elbow_pole: Sides(v(-0.8, 0.6, -0.3), v(0.8, 0.6, -0.5)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let mut ops = pose::torso(&jt, -0.6, 0.9);
    let pc = |q: V3| jt.chest + jt.rc * (q * s);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.85, true));
        ops.extend(pose::leg(&jt, sx, 0.9));
        let an = jt.ankle[sx];
        let foot = v(an[0], an[1] - 0.6, an[2] - 2.4);
        ops.push(add(Cone(an, foot, 0.85, 0.75), 0.4)); // scaly shin to the foot
        // toes curled, gripping the bones
        ops.extend(scaled(griffon::talon_ops(cfg, V3::default(), v(0.2 * sx, -1.0, 0.0), true), foot, WS));
    }
    // long bare neck craned forward out of a feather ruff
    let neck0 = pc(v(0.0, 0.2, 2.6));
    let hc = neck0 + v(0.0, -6.6, 5.4);
    let ncv = vec![neck0, neck0 + v(0.0, 0.9, 4.6), neck0 + v(0.0, -4.6, 6.6), hc + v(0.0, 1.0, -0.7)];
    let npts = linspace(0.0, 1.0, 14)
        .map(|t| {
            ncv[0] * (1.0 - t).powi(3)
                + ncv[1] * (3.0 * (1.0 - t).powi(2) * t)
                + ncv[2] * (3.0 * (1.0 - t) * t * t)
                + ncv[3] * t.powi(3)
        })
        .collect::<Vec<_>>();
    for i in 0..13 {
        // the long, bare, S-curved neck rising out of the ruff
        ops.push(add(
            Cone(npts[i], npts[i + 1], 1.25 - 0.4 * i as f64 / 13.0, 1.25 - 0.4 * (i as f64 + 1.0) / 13.0),
            if i > 0 { 0.3 } else { 0.6 },
        ));
    }
    ops.push(add(Ellipsoid(pc(v(0.0, 0.4, 2.2)), v(3.4, 2.4, 1.5) * s, jt.rc), 0.9)); // the ruff mass
    ops.extend(scaled(griffon::eagle_head_ops(cfg, V3::default(), rot(-12.0, 0.0, 6.0)), hc, WS));
    let mut wing_ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let root = pc(v(sx * 1.6, 1.6, 1.8));
        wing_ops.extend(scaled(ragged_wing_ops(cfg, sx, &mut rng), root, WS * 1.15));
    }
    let mut hops = Vec::new();
    for sx in [-1.0, 1.0] {
        let wr = jt.wrist[sx];
        claws::hand(cfg, &mut hops, wr, (jt.hand[sx] - jt.elbow[sx]).unit(), v(0.0, -0.2, -1.0), s * 1.15, 24.0, 36.0, 1.0, 18.0);
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(48.0)), h);
    ops.extend(wing_ops);
    f.apply_ops(&ops);
    f.apply_each(&hops);
    // feathers on the back and thighs (lock fur, fading out into the bare skin)
    let rc = jt.rc;
    let back_caps = vec![(pc(v(0.0, 1.6, 2.0)), pc(v(0.0, 1.8, -2.6)), 2.6 * s)];
    let mut regs = vec![LockFur::new(cfg, back_caps, rc * v(0.0, 0.3, -1.0).unit(), 0.55, 0.85, 0.13, seed + 1)];
    let mut thigh_caps = Vec::new();
    for sx in [-1.0, 1.0] {
        let (hp, kn) = (jt.hip[sx], jt.knee[sx]);
        thigh_caps.push((hp, hp + (kn - hp) * 0.8, 1.9 * s));
        regs.push(LockFur::new(
            cfg,
            vec![thigh_caps[thigh_caps.len() - 1]],
            (kn - hp).unit(),
            0.5,
            0.8,
            0.12,
            (seed as f64 + 2.0 + sx) as u64,
        ));
    }
    fur_pass(&mut f, &regs, &FurRegion::new(&[], v(0.0, 0.0, -1.0), 0.3, 2.0, 0.0, seed + 4), &[], 0.9);
    // a shaggy collar: three rings of long feather blades bristling out and down round the base of the neck
    for (ring, (rad, dz, ln, n)) in
        [(2.4, 0.3, 2.9, 20), (2.1, 1.0, 2.5, 18), (1.7, 1.7, 2.1, 16), (1.3, 2.3, 1.7, 13)].into_iter().enumerate()
    {
        for j in 0..n {
            // broad, ragged feather blades lying out and down, overlapping into a collar
            let a = 2.0 * PI * (j as f64 + 0.5 * ring as f64) / n as f64;
            let q = pc(v(rad * a.sin(), 0.4 + rad * 0.75 * a.cos(), 2.4 + dz));
            let d = (rc * v(a.sin() * 0.8, a.cos() * 0.6, -0.9 + 0.12 * ring as f64)).unit();
            let tang = rc * v(a.cos(), -0.75 * a.sin(), 0.0);
            f.add(
                FlatCone::new(q - d * 0.3, q + d * ln * rng.uniform(0.8, 1.1), 0.85, 0.3, cfg.pick(0.7, 1.0), tang).rounded(0.25),
                0.2,
            );
        }
    }
    // wrinkles ringing the bare neck
    for i in (2..12).step_by(2) {
        let tg = (npts[i + 1] - npts[i - 1]).unit();
        f.sub(Ring(npts[i], tg.unit(), 1.25 - 0.4 * i as f64 / 13.0 + 0.02, 0.1), 0.06);
    }
    // warts over the bare skin
    let mut origins = vec![jt.chest, jt.pelvis];
    for sx in [-1.0, 1.0] {
        for (a, b) in [(jt.sh, jt.elbow), (jt.elbow, jt.wrist), (jt.hip, jt.knee), (jt.knee, jt.ankle)] {
            origins.push(a[sx] * 0.5 + b[sx] * 0.5);
        }
    }
    for _ in 0..90 {
        let o = origins[rng.integers(0, (origins.len()) as i64) as usize];
        let d = rng.normal3(0.0, 1.0).unit();
        if let Some(tp) = f.surface_point(o, d, 8.0) {
            if tp[2] > zz(6.0) {
                let on_back = rc.inv(tp - pc(v(0.0, 1.6, 0.0))).zip(v(1.0, 1.0, 0.45), |a, b| a * b).len() < 2.8 * s;
                if !on_back {
                    // warts on the bare skin only
                    f.add(Sphere(tp - d * 0.1, cfg.r_feature(rng.uniform(0.32, 0.55))), 0.12);
                }
            }
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(hc, v(0.0, 0.0, 1.0), 6.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?;
    // a heap of bones and skulls piled under its feet, a few more strewn round it, a broken spear
    let mut gops = vec![add(Ellipsoid(v(0.0, 1.5, zz(0.0)), v(8.5, 7.5, 2.6), M3::ID), 0.0)]; // the heap's core
    for _ in 0..34 {
        // bones piled over it at all angles
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 7.0));
        let mut c = v(r * a.cos(), 1.5 + r * a.sin() * 0.88, zz(0.0));
        let top = 2.6 * (1.0 - (r / 8.3).powi(2)).max(0.0).sqrt();
        c[2] = zz(top + 0.2);
        let b = rng.uniform(0.0, 2.0 * PI);
        let d = v(b.cos(), b.sin(), rng.uniform(-0.25, 0.25));
        let ln = rng.uniform(1.4, 2.4);
        gops.extend(bones::bone(cfg, c - d * ln, c + d * ln, 0.5, 0.85));
    }
    for (c, yaw) in [([-6.0_f64, -3.0_f64], 30.0), ([5.5, 6.5], -140.0), ([-3.5, 7.5], 160.0), ([2.5, -4.5], -20.0)] {
        let rr = c[0].hypot(c[1] - 1.5);
        gops.extend(parts::small_skull(
            cfg,
            v(c[0], c[1], zz(2.6 * (1.0 - (rr / 8.3).powi(2)).max(0.0).sqrt() + 1.1)),
            yaw,
            -10.0,
            0.0,
            0.9,
            false,
            None,
        ));
    }
    for _ in 0..6 {
        // strays at the edge
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(12.0, 18.0));
        let c = v(r * a.cos(), r * a.sin(), zz(0.6));
        let b = rng.uniform(0.0, 2.0 * PI);
        let d = v(b.cos(), b.sin(), 0.05);
        gops.extend(bones::bone(cfg, c - d * 1.8, c + d * 1.8, 0.55, 0.9));
    }
    let sp0 = v(12.0, -9.0, zz(0.5));
    // spear head
    gops.push(add(Cone(sp0, sp0 + v(-6.0, -2.0, 1.4), 0.5, 0.45), 0.05));
    gops.push(add(Cone(sp0 + v(-6.0, -2.0, 1.4), sp0 + v(-8.4, -2.8, 1.8), 0.9, 0.3), 0.1));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}

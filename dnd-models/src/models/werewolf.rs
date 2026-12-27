//! Werewolf (hybrid form), Medium, 25 mm base: a wolf-headed lycanthrope rearing up on a forest floor, taller and
//! heavier than the Wererat, the trunk leaning only a little forward, both clawed hands raised and spread to strike,
//! howling-snarl jaws open, a broken iron manacle still on each wrist.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{basis, frame, linspace, rot, v, Pair, M3, UP, V3};
use crate::kits::garb::Drape;
use crate::kits::fur::{Cap, LockFur};
use crate::kits::{biped, fur, gnoll, parts, wolf};
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Field, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const S_HEAD: f64 = 1.35;
/// Riveted iron cuff round the wrist, a little up the forearm from wr, with a broken chain link.
fn manacle(cfg: &Cfg, f: &mut Field, wr: V3, el: V3, links: usize) {
    let ax = (wr - el).unit();
    let c = wr - ax * 1.0;
    let (u, vv, _) = frame(ax, UP);
    let rc = cfg.pick(0.32, 0.55);
    let pts = linspace(0.0, 2.0 * PI, 25).map(|a| c + (u * a.cos() + vv * a.sin()) * 1.15).collect::<Vec<_>>();
    for (p0, p1) in pts.windows(2).map(|w| (w[0], w[1])) {
        f.add(rod(p0 - ax * 0.35, p1 - ax * 0.35, rc), 0.1);
        f.add(rod(p0 + ax * 0.35, p1 + ax * 0.35, rc), 0.1);
    }
    for i in 1..5 {
        let a = 2.0 * PI * i as f64 / 6.0;
        f.add(Sphere(c + (u * a.cos() + vv * a.sin()) * 1.45, cfg.pick(0.22, 0.35)), 0.05);
    }
    // hinge knuckle on one side: a barrel along the arm, split in three leaves, with a pin head
    let hp = c + u * 1.45;
    f.add(rod(hp - ax * 0.55, hp + ax * 0.55, cfg.pick(0.34, 0.45)), 0.05);
    for e in [-1.0, 1.0] {
        f.sub(rod(hp + ax * (e * 0.2) - u * 0.6, hp + ax * (e * 0.2) + u * 0.6, cfg.pick(0.05, 0.08)), 0.01);
        f.add(Sphere(hp + ax * e * 0.62, cfg.pick(0.2, 0.3)), 0.03);
    }
    // the lock plate opposite, with a keyhole
    let lp = c - u * 1.45;
    f.add(Cuboid(lp, v(0.3, 0.55, 0.62), 0.1, M3([u, vv, ax])), 0.05);
    if !cfg.fdm {
        f.sub(Sphere(lp - u * 0.32 + ax * 0.12, 0.13), 0.01);
        f.sub(rod(lp - u * 0.32 + ax * 0.12, lp - u * 0.32 - ax * 0.2, 0.07), 0.01);
    }
    // one broken oval link hanging from the bottom of the cuff
    let down = v(0.0, 0.0, -1.0) - ax * -ax[2];
    let down = if down.len() > 1e-06 { down.unit() } else { -vv };
    let top = c + down * 1.4;
    let side = down.cross(ax).unit();
    let lr = cfg.pick(0.3, 0.55);
    let q = linspace(0.0, 1.75 * PI, 12).map(|a| top + down * (0.7 - 0.7 * a.cos()) + side * 0.45 * a.sin()).collect::<Vec<_>>();
    for (p0, p1) in q.windows(2).map(|w| (w[0], w[1])) {
        f.add(rod(p0, p1, lr), 0.05);
    }
    // a second link through the first, sprung open where it broke from the chain
    if links > 1 {
        let top2 = top + down * 1.25;
        let q = linspace(0.25 * PI, 1.6 * PI, 11).map(|a| top2 + down * (0.7 - 0.7 * a.cos()) + ax * 0.45 * a.sin()).collect::<Vec<_>>();
        for (p0, p1) in q.windows(2).map(|w| (w[0], w[1])) {
            f.add(rod(p0, p1, lr), 0.05);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 5151;
    let diam = 25.0;
    let (_, hh, _) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.11, 0.115));
    let zz = |z: f64| hh + z;
    let g = hh + 0.05;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    let lean = rot(14.0, 0.0, 0.0);
    // heavy wedge trunk: barrel chest, round shoulders, narrow waist, humped mane
    ops.extend([
        add(Ellipsoid(v(0.0, 1.0, zz(14.6)), v(2.6, 2.1, 2.3), M3::ID), 0.0), // hips
        add(Ellipsoid(v(0.0, 0.2, zz(17.8)), v(2.5, 2.0, 2.4), rot(10.0, 0.0, 0.0)), 1.3), // waist
        add(Ellipsoid(v(0.0, -0.8, zz(21.4)), v(3.7, 2.8, 3.1), lean), 1.4),  // barrel chest
        add(Ellipsoid(v(0.0, 0.6, zz(22.8)), v(3.6, 2.4, 2.6), lean), 1.4),   // upper back
        add(Ellipsoid(v(0.0, 0.4, zz(24.6)), v(2.8, 2.4, 1.8), rot(-15.0, 0.0, 0.0)), 1.2), // mane hump
        add(Cone(v(0.0, -0.8, zz(23.6)), v(0.0, -3.0, zz(26.6)), 2.5, 2.1), 0.9), // thick neck
    ]);
    for sx in [-1.0, 1.0] {
        // round shoulders
        ops.push(add(Sphere(v(sx * 4.0, -0.6, zz(23.2)), 1.7), 1.0));
        // trapezius
        ops.push(add(Ellipsoid(v(sx * 2.2, 0.6, zz(25.0)), v(1.8, 1.6, 1.0), rot(-20.0, 0.0, sx * 25.0)), 0.8));
        // pectorals
        ops.push(add(Ellipsoid(v(sx * 1.7, -2.6, zz(21.8)), v(1.6, 0.8, 1.3), rot(15.0, 0.0, sx * 12.0)), 0.7));
        ops.push(add(Ellipsoid(v(sx * 2.0, -1.2, zz(18.4)), v(0.9, 0.8, 1.7), rot(10.0, 0.0, sx * 8.0)), 0.7)); // ribs
        ops.push(add(Ellipsoid(v(sx * 1.9, 1.6, zz(21.6)), v(1.4, 1.0, 2.3), rot(-15.0, 0.0, sx * 14.0)), 0.7));
        // lats
    }
    // head: wolf kit, jaws open, lifted and turned a little to its right
    let hc = v(-0.3, -3.8, zz(28.0));
    let hr = rot(-18.0, 0.0, -3.0);
    let (hb, hd, head) = wolf::head_ops(cfg, hc, hr, S_HEAD, 0.9, 0.92, 32.0, 0.16);
    ops.extend(hb);
    det.extend(hd);
    // cheek ruff: a fan of fur off the back of the jaw, blending into the mane
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(hc + hr * (v(sx * 1.5, 0.9, -0.9) * S_HEAD), v(1.1, 1.2, 1.3) * S_HEAD, hr * rot(20.0, 0.0, sx * 25.0)), 0.8));
    }
    // realism-kit muscle masses under the fur: abdominal plates and serratus on the barrel chest
    for (row, z) in [19.2, 17.9, 16.7].into_iter().enumerate() {
        for sx in [-1.0, 1.0] {
            ops.push(add(Ellipsoid(v(sx * 0.62, -1.75 + 0.12 * (row as f64), zz(z)), v(0.6, 0.42, 0.55), rot(12.0, 0.0, 0.0)), 0.35));
        }
    }
    for sx in [-1.0, 1.0] {
        for (j, z) in [21.0, 20.0, 19.0].into_iter().enumerate() {
            ops.push(add(
                Ellipsoid(v(sx * (3.05 - 0.25 * (j as f64)), -1.3 + 0.2 * (j as f64), zz(z)), v(0.45, 0.7, 0.38), rot(0.0, sx * 35.0, sx * 15.0)),
                0.35,
            ));
        }
    }
    // digitigrade legs on wolf hind paws; right foot leading
    let legs = Pair([
        [v(-2.3, 0.8, zz(13.8)), v(-3.0, -3.4, zz(9.0)), v(-3.1, -0.8, zz(3.8)), v(-3.1, -1.4, g + 1.3)],
        [v(2.3, 1.4, zz(13.8)), v(3.0, -1.2, zz(8.8)), v(3.1, 3.4, zz(3.6)), v(3.1, 2.6, g + 1.3)],
    ]);
    let mut feet = Vec::new();
    for sx in [1.0, -1.0] {
        let jt = legs[sx];
        ops.extend(biped::limb_ops(&jt, &[2.0, 1.3, 0.9, 0.8], 0.6, 1.04));
        // quad / haunch
        ops.push(add(Ellipsoid(jt[0].lerp(jt[1], 0.35) + v(sx * 0.3, 0.6, 0.4), v(2.2, 2.2, 3.0), basis(jt[1] - jt[0], v(0.0, -1.0, 0.0))), 0.9));
        // hock
        ops.push(add(Sphere(jt[1] + v(0.0, 0.9, 0.2), 1.35), 0.5));
        // thigh
        ops.push(add(Ellipsoid(jt[0].lerp(jt[1], 0.45), v(1.9, 2.0, 2.8), basis(jt[1] - jt[0], v(0.0, -1.0, 0.0))), 0.8));
        ops.push(add(Ellipsoid(jt[0].lerp(jt[1], 0.55) + v(sx * 0.2, 0.8, 0.0), v(1.4, 1.3, 2.2), basis(jt[1] - jt[0], v(0.0, 1.0, 0.0))), 0.6));
        // calf
        ops.push(add(Ellipsoid(jt[1].lerp(jt[2], 0.3) + v(0.0, 0.35, 0.2), v(1.15, 1.25, 1.9), basis(jt[2] - jt[1], UP)), 0.6));
        ops.push(add(Cone(jt[1].lerp(jt[2], 0.55) + v(0.0, 0.5, 0.0), jt[2] + v(0.0, 0.7, 0.1), 0.55, 0.42), 0.3));
        let c = v(jt[3][0], jt[3][1] - 0.7, g - 0.1);
        let (b, d) = wolf::paw_ops(cfg, c, v(0.1 * sx, -1.0, 0.0), UP, 1.3, false, sx, false);
        ops.extend(b);
        det.extend(d);
        feet.push((c, v(0.1 * sx, -1.0, 0.0)));
    }
    // arms: both raised and clawing, the right higher
    let arms = Pair([
        [v(-4.0, -0.6, zz(23.2)), v(-7.0, -1.0, zz(21.0)), v(-8.0, -2.8, zz(24.8))],
        [v(4.0, -0.6, zz(23.2)), v(6.6, -2.2, zz(19.8)), v(6.0, -5.2, zz(22.6))],
    ]);
    let mut claws_all = Vec::new();
    for sx in [-1.0, 1.0] {
        let jt = arms[sx];
        ops.extend(gnoll::lean_arm_ops(&jt, 0.86));
        let (s_, e_) = (jt[0], jt[1]);
        let ua = (e_ - s_).unit();
        // deltoid capping the shoulder
        ops.push(add(Ellipsoid(s_.lerp(e_, 0.18) + v(0.0, 0.0, 0.3), v(1.45, 1.35, 1.6), basis(ua, v(0.0, -1.0, 0.0))), 0.6));
        // biceps
        ops.push(add(Ellipsoid(s_.lerp(e_, 0.55) + v(0.0, -0.55, 0.1), v(0.75, 0.7, 1.15), basis(ua, v(0.0, -1.0, 0.0))), 0.45));
        // triceps
        ops.push(add(Ellipsoid(s_.lerp(e_, 0.5) + v(0.0, 0.6, 0.0), v(0.8, 0.75, 1.3), basis(ua, v(0.0, 1.0, 0.0))), 0.45));
        let (el, wr) = (jt[1], jt[2]);
        let fa = (wr - el).unit();
        let (hb_, claws) = gnoll::raised_claw_hand(cfg, wr + fa * 0.9, fa, v(-0.3 * sx, -1.0, -0.1), cfg.pick(1.15, 1.3), 1.35, 1.0);
        det.extend(hb_);
        claws_all.extend(claws);
    }
    // tail: bushy brush hanging behind, swinging out to the left
    let tail = [v(0.0, 2.8, zz(14.2)), v(0.6, 5.0, zz(12.0)), v(1.8, 6.6, zz(8.4)), v(3.0, 7.2, zz(5.0))];
    ops.extend(parts::bezier_tube_ops(tail[0], v(0.2, 4.2, zz(13.6)), tail[1], 0.9, 1.35, 6, 0.4));
    ops.extend(parts::bezier_tube_ops(tail[1], v(1.2, 6.0, zz(10.4)), tail[2], 1.35, 1.45, 6, 0.3));
    ops.extend(parts::bezier_tube_ops(tail[2], v(2.4, 7.0, zz(6.6)), tail[3], 1.45, cfg.r_haft(0.6), 6, 0.3));
    // field
    let mut f = Field::from_ops(&ops, h, 2.4);
    let hair = |caps: &[Cap], flow: V3, width: f64, length: f64, amp: f64, seed: u64, spacing: f64, depth: f64| {
        LockFur::plain(caps, flow, width, length, amp, seed).hair(cfg, seed, spacing, depth)
    };
    let mut regions = vec![
        hair(&[(head.muzzle.0, head.muzzle.1, 1.0)], hr * v(0.0, 1.0, 0.2), 0.26, 0.5, 0.03, seed, 0.2, 0.035),
        hair(&[(hc, head.skull, 2.0), (head.brow, head.muzzle.0, 1.3)], hr * v(0.0, 1.0, 0.15), 0.32, 0.75, 0.06, seed + 1, 0.24, 0.05),
        LockFur::plain(
            &[(v(0.0, -2.4, zz(26.4)), v(0.0, 1.0, zz(23.6)), 3.4), (v(0.0, 1.4, zz(23.0)), v(0.0, 2.3, zz(18.0)), 1.9)],
            v(0.0, 0.75, -0.65),
            0.7,
            1.8,
            cfg.pick(0.34, 0.28),
            seed + 2,
        ), // mane: long lock clumps over the nape and down the spine
        LockFur::plain(
            &[-1.0, 1.0].into_iter().map(|sx| (v(sx * 2.6, 0.0, zz(25.0)), v(sx * 4.4, -0.4, zz(22.4)), 1.7)).collect::<Vec<_>>(),
            v(0.0, 0.3, -1.0),
            0.6,
            1.4,
            cfg.pick(0.26, 0.22),
            seed + 30,
        ), // over the shoulders
        LockFur::plain(
            &[-1.0, 1.0]
                .into_iter()
                .map(|sx| (hc + hr * (v(sx * 1.5, 0.9, -0.9) * S_HEAD), hc + hr * (v(sx * 1.7, 2.0, -1.3) * S_HEAD), 1.4))
                .collect::<Vec<_>>(),
            hr * v(0.0, 0.8, -0.5),
            0.5,
            1.1,
            cfg.pick(0.22, 0.18),
            seed + 31,
        ), // cheek ruff
        hair(&[(v(0.0, -2.8, zz(23.4)), v(0.0, -2.6, zz(18.6)), 2.4)], v(0.0, -0.15, -1.0), 0.5, 1.4, 0.18, seed + 4, 0.3, 0.11),
        hair(&[(v(0.0, 1.6, zz(21.6)), v(0.0, 2.2, zz(15.6)), 2.4)], v(0.0, 0.25, -1.0), 0.42, 1.0, 0.1, seed + 3, 0.28, 0.08),
        hair(&[(tail[0], tail[3], 1.8)], v(0.25, 0.4, -0.9), 0.5, 1.4, 0.18, seed + 5, 0.3, 0.1),
    ];
    for sx in [-1.0, 1.0] {
        let [s, e, w] = arms[sx];
        regions.push(hair(
            &[(s, s.lerp(e, 0.5), 2.0)],
            v(sx * 0.4, 0.2, -1.0),
            0.45,
            1.1,
            0.12,
            (seed + 8).wrapping_add_signed(sx as i64),
            0.32,
            0.1,
        ));
        regions.push(hair(&[(s.lerp(e, 0.4), e, 1.5)], e - s, 0.36, 0.85, 0.07, (seed + 11).wrapping_add_signed(sx as i64), 0.25, 0.1));
        regions.push(hair(
            &[(e, e.lerp(w, 0.85), 1.3)],
            (e - w).unit() + v(0.0, 0.0, -0.7),
            0.32,
            0.75,
            0.06,
            (seed + 14).wrapping_add_signed(sx as i64),
            0.25,
            0.1,
        ));
        let [hp, kk, aa, ft] = legs[sx];
        regions.push(hair(&[(hp, hp.lerp(kk, 0.9), 2.3)], v(0.0, 0.2, -1.0), 0.42, 1.0, 0.09, (seed + 17).wrapping_add_signed(sx as i64), 0.32, 0.1));
        regions.push(hair(&[(kk, aa, 1.6)], v(0.0, 0.35, -1.0), 0.32, 0.75, 0.06, (seed + 20).wrapping_add_signed(sx as i64), 0.25, 0.1));
        regions.push(hair(&[(aa, ft, 1.2)], (ft - aa).unit(), 0.26, 0.45, 0.03, (seed + 23).wrapping_add_signed(sx as i64), 0.22, 0.04));
    }
    let body_fur = hair(&[], v(0.0, 0.5, -1.0), 0.4, 0.9, 0.08, seed + 26, 0.32, 0.1);
    let mut quiet = vec![(head.muzzle.1, head.nose, 0.9), (head.jaw.0, head.jaw.1, 0.8)];
    quiet.extend(feet.iter().copied().map(|(c, fw)| (c, c + fw * 2.0, 1.1)));
    fur::fur_pass(&mut f, &regions, &body_fur, &quiet, 0.9);
    for part in [det, claws_all] {
        f.apply_each(&part);
    }
    f.apply_each(&wolf::ear_ops(cfg, hc, hr, S_HEAD));
    fur::surface_details(&mut f, &head);
    // tattered breeches as a kilt front and back under a rope belt
    let th = cfg.pick(1.0, 1.4);
    for (x0, half, y, z, seed, folds) in [
        (0.2, (2.3, 2.9), (-1.6, -4.1), (zz(15.8), zz(10.4)), seed + 40, (2.2, 0.38, 0.6)),
        (-0.1, (2.5, 3.1), (3.0, 4.3), (zz(15.6), zz(10.8)), seed + 41, (2.4, 0.38, 2.0)),
    ] {
        let mut panel = Drape::new(x0, half, y, z, th, seed, folds);
        if cfg.fdm {
            panel.rag = (0.48, 0.75); // broader, shallower tongues
        }
        f.add(panel, 0.1);
    }
    // a split torn up the front over the left thigh, and loose threads on the hem (resin)
    f.sub(Cone(v(1.5, -3.6, zz(10.0)), v(1.2, -2.6, zz(13.4)), 0.05, cfg.pick(0.32, 0.45)), 0.08);
    if !cfg.fdm {
        let mut rng = Rng::new(seed + 44);
        for x in linspace(-2.4, 2.6, 11) {
            let y0 = -1.6 + (-4.1 + 1.6) * 0.98;
            if let Some(hit) = f.surface_point(v(x, y0 + 1.4, zz(10.9)), v(0.0, -1.0, -0.05), 40.0).filter(|p| p[1] < -2.5) {
                let ln = rng.uniform(0.6, 1.2);
                f.add(Cone(hit + v(0.0, 0.25, 0.1), hit + v(rng.uniform(-0.2, 0.2), 0.1, -ln), 0.17, 0.12), 0.05);
            }
        }
    }
    let belt_c = v(0.0, 0.9, zz(15.6));
    let rays: Vec<(V3, V3)> = (0..30).map(|i| f64::to_radians(12.0 * i as f64)).map(|a| (belt_c, v(a.cos(), a.sin(), 0.0))).collect();
    let belt = biped::rays_points(&f, &rays, -0.05, 7.0);
    biped::strap(cfg, &mut f, &belt, cfg.pick(0.9, 1.2), cfg.pick(0.55, 0.9), 0.08, true, 0, 0.28);
    // rope twist (resin only)
    for i in (0..(cfg.choose(belt.len(), 0))).step_by(2) {
        f.sub(Sphere(belt[i].0 + belt[i].1 * 0.55, cfg.pick(0.2, 0.25)), 0.05);
    }
    if let Some(knot) = f.surface_point(belt_c, v(0.6, -1.0, 0.0).unit(), 40.0) {
        f.add(Sphere(knot + v(0.6, -1.0, 0.0).unit() * 0.3, 0.6), 0.15);
        for dx in [-0.3, 0.3] {
            f.add(rod(knot + v(dx, -0.4, -0.2), knot + v(dx * 2.0, -0.6, -2.2), cfg.r_haft(0.28)), 0.1);
            f.add(Sphere(knot + v(dx * 2.0, -0.6, -2.2), cfg.r_haft(0.28) * 1.2), 0.05);
            // knotted rope end
        }
    }
    // broken manacles
    for sx in [-1.0, 1.0] {
        manacle(cfg, &mut f, arms[sx][2], arms[sx][1], if sx > 0.0 { 2 } else { 1 });
    }
    f.floor(hh - 0.6);
    let head_top = f.surface_point(hc + v(0.0, 0.4, 0.0), UP, 40.0).map(|p| p[2] - hh);
    let m_body = f.to_solid()?;
    // ground: split gnawed bone, fallen branch with twigs, pebbles
    let t = hh + 0.15;
    let mut gops = Vec::new();
    gops.extend(parts::bone_ops(cfg, v(-8.6, 3.0, t + 0.4), v(-4.4, 7.6, t + 0.45), 0.55, 0.9));
    gops.push(sub(rod(v(-6.6, 5.2, t + 1.2), v(-5.4, 6.4, t + 1.2), 0.35), 0.05)); // split along the shaft
    let br = [v(3.4, -9.4, t + 0.5), v(6.2, -6.6, t + 0.55), v(8.6, -2.4, t + 0.5)];
    gops.extend(parts::bezier_tube_ops(br[0], br[1], br[2], cfg.r_haft(0.75), cfg.r_haft(0.5), 7, 0.2));
    for (p0, p1) in [(v(5.4, -7.6, t + 0.5), v(4.6, -5.0, t + 0.6)), (v(7.4, -4.6, t + 0.5), v(9.4, -5.6, t + 0.55))] {
        gops.push(add(Cone(p0, p1, cfg.r_haft(0.4), cfg.r_haft(0.3)), 0.1));
    }
    for (x, y, r) in [(-9.4, -3.0, 0.9), (-7.2, -7.4, 0.6), (8.4, 4.6, 0.75), (2.0, 9.6, 0.6), (-2.6, 9.8, 0.5)] {
        gops.push(add(Ellipsoid(v(x, y, hh - 0.05), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    // a torn shirt scrap dropped on the ground, rumpled, with a ragged edge
    for (i, (x, y, rx, ry)) in [(-6.4, -4.6, 1.9, 1.3), (-5.0, -5.8, 1.3, 1.0), (-7.4, -6.0, 1.0, 0.8)].into_iter().enumerate() {
        gops.push(add(Ellipsoid(v(x, y, t - 0.05), v(rx, ry, 0.42 + 0.08 * (i as f64)), rot(0.0, 0.0, (30 + 25 * i) as f64)), 0.3));
    }
    for (x, y) in [(-6.0, -4.4), (-5.4, -5.6), (-7.0, -5.2)] {
        gops.push(add(rod(v(x - 0.8, y + 0.3, t + 0.32), v(x + 0.7, y - 0.4, t + 0.32), 0.17), 0.15));
        // rumple
    }
    // torn edge
    gops.push(sub(rod(v(-4.6, -4.2, t + 0.6), v(-4.0, -5.4, t + 0.6), 0.35), 0.1));
    // claw gouges raked into a raised patch of earth beside the right foot
    gops.push(add(Ellipsoid(v(5.6, 2.0, hh - 0.05), v(2.2, 1.6, 0.6), rot(0.0, 0.0, -25.0)), 0.4));
    for j in 0..3 {
        let o = v(4.6 + 0.55 * (j as f64), 0.9 + 0.2 * (j as f64), hh + 0.62);
        gops.push(sub(rod(o, o + v(1.2, 2.0, -0.05), cfg.pick(0.13, 0.18)), 0.06));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    gf.floor(hh - 0.6);
    figure(on_base(cfg, diam, Style::Rocky, seed, &[gf.to_solid()?, m_body])?, &[("head_top", head_top.unwrap_or(f64::NAN))])
}

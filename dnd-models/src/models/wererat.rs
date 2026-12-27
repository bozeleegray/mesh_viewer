//! Wererat (hybrid form), Medium, 25 mm base: a rat-headed lycanthrope creeping forward out of the sewers on sewer
//! cobbles, hunched low with the knees bent, a shortsword held up in guard in the right fist and the clawed left hand
//! raised and spread, snarling over a stolen wedge of cheese.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{basis, linspace, rot, v, Pair, M3, UP, V3};
use crate::kits::folk::Drape;
use crate::kits::fur::{Capsule, LockFur};
use crate::kits::prims::Disc;
use crate::kits::undead::spline;
use crate::kits::{arms, biped, fur, gnoll, parts, rat};
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Field, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const S_HEAD: f64 = 1.3;
/// Naked scaly rat tail: out of the base of the spine, down behind the figure to the cobbles, then
/// lying round the left side to the front. Returns ops for its own field.
fn tail_ops(cfg: &Cfg, top: f64) -> Vec<Op> {
    let ctrl = [
        v(0.0, 3.4, top + 13.6),
        v(0.3, 5.4, top + 11.6),
        v(0.8, 7.0, top + 7.6),
        v(1.4, 8.3, top + 3.0),
        v(2.6, 9.4, top + 1.05),
        v(5.4, 9.2, top + 0.85),
        v(8.2, 7.0, top + 0.75),
        v(9.7, 3.8, top + 0.68),
        v(10.0, 0.4, top + 0.62),
        v(9.2, -3.0, top + 0.6),
        v(7.6, -5.6, top + 0.62),
        v(5.6, -7.2, top + 0.8),
    ];
    let pts = spline(&ctrl, 8);
    let (pitch, amp) = (cfg.pick(0.4, 0.75), cfg.pick(0.05, 0.08));
    let r_tip = cfg.r_haft(0.45) + amp;
    // a rat's tail is thick and muscular where it leaves the rump and tapers steadily along its whole
    // length to a fine tip (no hose of even width): fast taper over the first third, then slower
    let radius = |t: f64| r_tip + (1.5 - r_tip) * (1.0 - t).powf(2.2);
    rat::tail_ops(&pts, radius, pitch, amp, cfg.choose(10, 0))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 4141;
    let diam = 25.0;
    let (_, hh, _) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.11, 0.115));
    let zz = |z: f64| hh + z;
    let g = hh + 0.05;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    let lean = rot(26.0, 0.0, 0.0);
    // wiry trunk leaning forward from the hips
    ops.extend([
        add(Ellipsoid(v(0.0, 1.2, zz(13.6)), v(2.5, 2.1, 2.2), M3::ID), 0.0), // narrow hips
        add(Ellipsoid(v(0.0, 0.1, zz(16.9)), v(2.4, 1.9, 2.4), rot(18.0, 0.0, 0.0)), 1.3), // waist
        add(Ellipsoid(v(0.0, -1.1, zz(20.2)), v(3.1, 2.4, 2.8), lean), 1.4),  // chest
        add(Ellipsoid(v(0.0, 0.6, zz(21.6)), v(3.2, 2.2, 2.3), lean), 1.4),   // rounded upper back
        add(Cone(v(0.0, -1.2, zz(22.0)), v(0.0, -3.9, zz(24.4)), 1.95, 1.6), 0.9), // short thick neck, thrust forward
        add(Ellipsoid(v(0.0, -0.9, zz(23.0)), v(2.2, 1.8, 1.2), rot(-22.0, 0.0, 0.0)), 0.9), // trapezius
    ]);
    for sx in [-1.0, 1.0] {
        // round shoulders
        ops.push(add(Sphere(v(sx * 3.4, -1.0, zz(21.9)), 1.35), 0.9));
        // pectorals
        ops.push(add(Ellipsoid(v(sx * 1.4, -2.7, zz(20.4)), v(1.35, 0.7, 1.1), rot(20.0, 0.0, sx * 12.0)), 0.7));
        ops.push(add(Ellipsoid(v(sx * 1.9, -1.5, zz(17.4)), v(0.85, 0.8, 1.7), rot(14.0, 0.0, sx * 8.0)), 0.7)); // ribcage
        ops.push(add(Ellipsoid(v(sx * 1.6, 1.5, zz(20.6)), v(1.2, 0.9, 2.1), rot(-20.0, 0.0, sx * 14.0)), 0.7));
        // lats
    }
    // head: rat kit, nose lifted in a snarl, turned a little to its left
    let hc = v(0.2, -5.3, zz(25.6));
    let hr = rot(-10.0, 0.0, 8.0);
    let (hb, hd, head) = rat::head_ops(cfg, hc, hr, S_HEAD);
    ops.extend(hb);
    det.extend(hd);
    // digitigrade legs on long rat feet; left foot leading, crouched
    let legs = Pair([
        [v(-2.2, 1.5, zz(12.8)), v(-2.9, -0.6, zz(7.8)), v(-3.0, 4.0, zz(3.4)), v(-3.0, 3.5, g + 0.9)],
        [v(2.2, 0.8, zz(12.8)), v(2.9, -3.2, zz(8.2)), v(3.0, -0.6, zz(3.4)), v(3.0, -1.1, g + 0.9)],
    ]);
    let mut feet = Vec::new();
    for sx in [1.0, -1.0] {
        let jt = legs[sx];
        ops.extend(biped::limb_ops(&jt, &[1.8, 1.2, 0.85, 0.75], 0.6, 1.04));
        // thigh
        ops.push(add(Ellipsoid(jt[0].lerp(jt[1], 0.45), v(1.7, 1.85, 2.6), basis(jt[1] - jt[0], v(0.0, -1.0, 0.0))), 0.8));
        // hamstrings
        ops.push(add(Ellipsoid(jt[0].lerp(jt[1], 0.55) + v(sx * 0.2, 0.8, 0.0), v(1.3, 1.2, 2.1), basis(jt[1] - jt[0], v(0.0, 1.0, 0.0))), 0.6));
        // calf
        ops.push(add(Ellipsoid(jt[1].lerp(jt[2], 0.3) + v(0.0, 0.35, 0.2), v(1.05, 1.15, 1.8), basis(jt[2] - jt[1], UP)), 0.6));
        // hock tendon
        ops.push(add(Cone(jt[1].lerp(jt[2], 0.55) + v(0.0, 0.45, 0.0), jt[2] + v(0.0, 0.65, 0.1), 0.5, 0.4), 0.3));
        let heel = v(jt[3][0], jt[3][1] + 0.4, g - 0.1);
        let fwd = v(0.12 * sx, -1.0, 0.0);
        // ankle to heel
        ops.push(add(Cone(jt[3], heel + v(0.0, 0.0, 0.5), 0.75, 0.55), 0.3));
        // long rat hind feet (about a third of the shank): the sole carries the weight of the crouch
        let (fb, fd) = rat::foot_ops(cfg, heel, fwd, cfg.pick(4.9, 5.1), cfg.pick(2.0, 2.2));
        ops.extend(fb);
        det.extend(fd);
        feet.push((heel, fwd.unit()));
    }
    // arms: right fist round the shortsword in guard, left hand raised and clawing
    let (blade, grip) = (6.6, 3.0);
    let bd = v(-0.12, -0.55, 1.0).unit(); // blade direction: up and forward
    let ax = -bd; // longsword(): from the point back toward the pommel
    let r_grip = v(-4.9, -4.4, zz(16.6));
    let tip = r_grip + bd * (blade + 0.9 + grip / 2.0);
    let o_r = (v(-1.0, 0.15, 0.0) - ax * v(-1.0, 0.15, 0.0).dot(ax)).unit();
    let rg = cfg.r_haft(0.45);
    let mut arms = Pair([
        [v(-3.4, -1.0, zz(21.9)), v(-5.6, -1.2, zz(17.8)), V3::splat(0.0)],
        [v(3.4, -1.0, zz(21.9)), v(5.8, -2.6, zz(19.6)), v(5.5, -4.9, zz(23.6))],
    ]);
    arms[-1.0][2] = r_grip + o_r * (rg + 0.8) + (arms[-1.0][1] - r_grip).unit() * 0.9;
    for sx in [-1.0, 1.0] {
        let jt = arms[sx];
        ops.extend(gnoll::lean_arm_ops(&jt, 0.74));
    }
    let (el, wr) = (arms[1.0][1], arms[1.0][2]);
    let fa = (wr - el).unit();
    let (hb_, claws) = gnoll::raised_claw_hand(cfg, wr + fa * 0.9, fa, v(-0.3, -1.0, -0.1), cfg.pick(1.05, 1.2), 1.3, 1.0);
    det.extend(hb_);
    // field
    let mut f = Field::from_ops(&ops, h, 2.4);
    // fur: short hair, lying back along the head and down the body and limbs
    let hair = |caps: &[Capsule], flow: V3, width: f64, length: f64, amp: f64, seed: u64, spacing: f64, depth: f64| {
        LockFur::new(caps, flow, width, length, amp, seed).hair(cfg, seed, spacing, depth)
    };
    let mut regions = vec![
        hair(&[(head.muzzle.0, head.muzzle.1, 1.2)], hr * v(0.0, 1.0, 0.2), 0.28, 0.55, 0.03, seed, 0.2, 0.035),
        hair(&[(hc, head.skull, 2.4), (head.brow, head.muzzle.0, 1.5)], hr * v(0.0, 1.0, 0.15), 0.32, 0.75, 0.05, seed + 1, 0.24, 0.05),
        hair(&[(v(0.0, -3.6, zz(24.2)), v(0.0, 0.4, zz(22.8)), 2.2)], v(0.0, 0.8, -0.6), 0.42, 1.0, 0.1, seed + 2, 0.28, 0.08),
        hair(&[(v(0.0, 1.4, zz(21.0)), v(0.0, 2.4, zz(15.0)), 2.2)], v(0.0, 0.25, -1.0), 0.4, 0.95, 0.09, seed + 3, 0.28, 0.08),
        hair(&[(v(0.0, -2.6, zz(21.4)), v(0.0, -2.0, zz(16.8)), 2.2)], v(0.0, -0.15, -1.0), 0.42, 1.0, 0.1, seed + 4, 0.32, 0.08),
    ];
    for sx in [-1.0, 1.0] {
        let [s, e, w] = arms[sx];
        // shoulder
        regions.push(hair(
            &[(s, s.lerp(e, 0.5), 1.8)],
            v(sx * 0.4, 0.2, -1.0),
            0.38,
            0.85,
            0.07,
            (seed + 8).wrapping_add_signed(sx as i64),
            0.32,
            0.1,
        ));
        // upper arm
        regions.push(hair(&[(s.lerp(e, 0.4), e, 1.4)], e - s, 0.34, 0.75, 0.05, (seed + 11).wrapping_add_signed(sx as i64), 0.25, 0.1));
        // forearm
        regions.push(hair(
            &[(e, e.lerp(w, 0.85), 1.3)],
            (e - w).unit() + v(0.0, 0.0, -0.7),
            0.32,
            0.7,
            0.05,
            (seed + 14).wrapping_add_signed(sx as i64),
            0.25,
            0.1,
        ));
        let [hp, kk, aa, ft] = legs[sx];
        // thigh
        regions.push(hair(
            &[(hp, hp.lerp(kk, 0.9), 2.1)],
            v(0.0, 0.2, -1.0),
            0.38,
            0.85,
            0.06,
            (seed + 17).wrapping_add_signed(sx as i64),
            0.32,
            0.1,
        ));
        regions.push(hair(&[(kk, aa, 1.5)], v(0.0, 0.35, -1.0), 0.3, 0.65, 0.05, (seed + 20).wrapping_add_signed(sx as i64), 0.25, 0.1)); // shank
        regions.push(hair(&[(aa, ft, 1.1)], (ft - aa).unit(), 0.26, 0.45, 0.03, (seed + 23).wrapping_add_signed(sx as i64), 0.22, 0.04));
        // hock
    }
    let body_fur = hair(&[], v(0.0, 0.5, -1.0), 0.38, 0.85, 0.07, seed + 26, 0.32, 0.1);
    let mut quiet = vec![(head.muzzle.1, head.nose, 0.9), (head.jaw.0, head.jaw.1, 0.8)];
    // bare scaly soles and toes
    quiet.extend(feet.iter().copied().map(|(hl, fw)| (hl, hl + fw * 4.0, 1.0)));
    fur::fur_pass(&mut f, &regions, &body_fur, &quiet, 0.9);
    for part in [det, claws] {
        f.apply_each(&part);
    }
    f.apply_each(&rat::ear_ops(cfg, hc, hr, S_HEAD));
    rat::head_surface_details(cfg, &mut f, &head, hc, hr);
    // tattered kilt (cut-down breeches) front and back under a leather belt
    let th = cfg.pick(1.0, 1.4);
    for (x0, half, y, z, seed, folds) in [
        (0.2, (2.1, 2.7), (-1.5, -3.9), (zz(15.0), zz(9.6)), seed + 40, (2.2, 0.36, 0.6)),
        (-0.1, (2.3, 2.9), (3.0, 4.2), (zz(14.8), zz(10.0)), seed + 41, (2.4, 0.36, 2.0)),
    ] {
        let mut panel = Drape::new(x0, half, y, z, th, seed, folds);
        if cfg.fdm {
            panel.rag = (0.48, 0.75); // broader, shallower tongues
        }
        f.add(panel, 0.1);
    }
    let belt_c = v(0.0, 1.0, zz(14.7));
    let rays: Vec<(V3, V3)> = (0..30).map(|i| f64::to_radians(12.0 * i as f64)).map(|a| (belt_c, v(a.cos(), a.sin(), 0.0))).collect();
    let belt = biped::rays_points(&f, &rays, -0.05, 7.0);
    biped::strap(cfg, &mut f, &belt, 1.1, 0.45, 0.08, true, 0, 0.28);
    // square buckle with its pin
    if let Some(bk) = f.surface_point(belt_c, v(0.0, -1.0, 0.0), 40.0) {
        let mb = basis(v(0.0, -1.0, 0.0), UP);
        f.add(Cuboid(bk + v(0.0, -0.1, 0.0), v(0.75, 0.75, 0.22), 0.1, mb), 0.05);
        f.sub(Cuboid(bk + v(0.0, -0.35, 0.0), v(0.42, 0.42, 0.3), 0.06, mb), 0.03);
        f.add(rod(bk + v(0.0, -0.25, 0.4), bk + v(0.0, -0.25, -0.35), cfg.r_feature(0.16)), 0.03);
    }
    // coin pouch at the left hip, drawstring neck and flap
    if let Some(pc) = f.surface_point(belt_c, v(1.0, -0.35, 0.0).unit(), 40.0) {
        let o = v(1.0, -0.35, 0.0).unit();
        let pb = pc + o * 0.7 + v(0.0, 0.0, -1.4);
        f.add(Ellipsoid(pb, v(1.0, 0.9, 1.25), basis(o, UP)), 0.3);
        f.add(Cone(pb + UP, pc + o * 0.4 + v(0.0, 0.0, 0.1), 0.55, 0.45), 0.15);
        f.add(Ellipsoid(pb + v(0.0, 0.0, 1.05), v(0.75, 0.7, 0.3), M3::ID), 0.08);
        // drawstring
    }
    // leather strap across the chest (right shoulder to left hip) and the back
    let (a0, a1) = (v(-3.2, -1.2, zz(22.4)), v(2.5, -0.6, zz(15.4)));
    let rays: Vec<(V3, V3)> = linspace(0.0, 1.0, 10).map(|t| (a0.lerp(a1, t), v(0.0, -1.0, 0.35).unit())).collect();
    let points = biped::rays_points(&f, &rays, 0.0, 6.0);
    biped::strap(cfg, &mut f, &points, 0.95, 0.42, 0.08, false, 0, 0.28);
    let (b0, b1) = (v(-3.0, 0.4, zz(22.8)), v(2.4, 2.0, zz(15.2)));
    let rays: Vec<(V3, V3)> = linspace(0.0, 1.0, 10).map(|t| (b0.lerp(b1, t), v(0.0, 1.0, 0.25).unit())).collect();
    let points = biped::rays_points(&f, &rays, 0.0, 6.0);
    biped::strap(cfg, &mut f, &points, 0.95, 0.42, 0.08, false, 0, 0.28);
    // shortsword in the right fist
    let (_, gc, _) = arms::longsword(cfg, &mut f, tip, ax, v(1.0, 0.25, 0.0), blade, grip, None, None);
    let (hops, hclaws) = gnoll::grip_hand(cfg, gc, ax, o_r, rg, -1.0);
    f.apply_each(&hops);
    f.apply_each(&hclaws);
    f.floor(hh - 0.6);
    let head_top = f.surface_point(hc + v(0.0, 0.4, 0.0), UP, 40.0).map(|p| p[2] - hh);
    let m_body = f.to_solid()?;
    // tail: own field, its root buried in the hips
    let mut tf = Field::from_ops(&tail_ops(cfg, hh), cfg.vox(0.06), 0.4);
    tf.floor(hh - 0.6);
    // ground: wedge of cheese, gnawed bone, coins, pebbles
    let tt = hh + 0.15;
    let mut gops = Vec::new();
    let cc = v(-6.6, -5.6, tt + 1.0);
    let rc = rot(0.0, 0.0, -30.0);
    gops.push(add(Cuboid(cc, v(2.4, 1.6, 1.05), 0.15, rc), 0.0));
    let a = 2.1_f64.atan2(4.8); // sloped top: full height at the rind end, down to a thin edge at the point
    let nw = v(a.sin(), 0.0, a.cos());
    let mw = M3([v(0.0, 1.0, 0.0).cross(nw), v(0.0, 1.0, 0.0), nw]);
    gops.push(sub(Cuboid(cc + rc * (nw * 3.0 + v(0.0, 0.0, 0.12)), v(4.0, 3.0, 3.0), 0.0, rc * mw), 0.05));
    for (q, r) in [
        (v(-1.2, -1.6, 0.2), 0.5),
        (v(0.3, -1.6, -0.4), 0.38),
        (v(-1.6, 0.4, 1.05), 0.45),
        (v(-2.4, -0.5, -0.2), 0.42),
        (v(0.6, 0.6, -0.2), 0.36),
        (v(-0.6, 1.6, 0.1), 0.4),
    ] {
        gops.push(sub(Sphere(cc + rc * q, r), 0.05)); // holes
    }
    for q in [v(-2.4, -1.6, 0.9), v(-2.1, -1.6, 0.4), v(-2.4, -1.25, 0.6)] {
        gops.push(sub(Sphere(cc + rc * q, 0.32), 0.04)); // tooth marks on the corner
    }
    gops.extend(parts::bone_ops(cfg, v(-4.0, 7.6, tt + 0.35), v(0.6, 9.4, tt + 0.4), 0.5, 0.85));
    let ct = cfg.pick(0.3, 0.36);
    for (x, y) in [(-2.2, -8.6), (-1.0, -9.7), (0.4, -8.8), (5.4, 4.0), (4.2, 6.6), (-8.6, 2.2)] {
        gops.push(add(Disc(v(x, y, tt + ct), UP, 0.62, ct, 0.06), 0.03));
    }
    for (x, y, r) in [(-9.4, -2.0, 0.8), (-8.0, 5.6, 0.6), (6.6, -7.4, 0.7), (-1.6, 10.0, 0.55)] {
        gops.push(add(Ellipsoid(v(x, y, hh - 0.05), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    gf.floor(hh - 0.6);
    figure(on_base(cfg, diam, Style::Cobblestone, seed, &[gf.to_solid()?, tf.to_solid()?, m_body])?, &[("head_top", head_top.unwrap_or(f64::NAN))])
}

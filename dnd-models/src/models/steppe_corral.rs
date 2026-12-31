//! Horse Corral (#175, 3x3), one print: a round pole fence with an open gate, a snubbing post in the middle, a tack rail outside.
//!
//! Detail pass (#2753): the horse breaker has fled to the top of his own snubbing post and squats there, his plait on end. The
//! wild horse is a foal a few days old: up on its hind legs, it licks the toe of his boot. His hat hangs on a fence post, and
//! a magpie watches from it.
use crate::geom::{rot, v, UP, V3};
use crate::kits::arctic::{coat, hand};
use crate::kits::folk::{face, hoop, plait, spline, two_bone, Local, Mouth};
use crate::kits::place::facing;
use crate::kits::steppe::{grass_plate, hoof_print, stone, GP};
use crate::kits::steppe_camp::{
    bucket, horses_clip, horses_lashing, horses_ring, horses_rope, loop_, post, rack_saddle, rope_coil, standard,
};
use crate::kits::steppe_folk::{boot_leg, closing, foal_head, foal_mane, sash, sleeve_on};
use crate::kits::village::{at, bx, cone, cyl, cyl_x, cylinder, hull, linspace_open, rod, solid, sphere, union, G};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Field, Op};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(175);
    let hp = 1.5 * G;
    // fence post circle
    let rf = 30.5;
    // gate half-angle (deg), gate at the front
    let ga = 20.0;
    let angs = (0..13).map(|k| 270.0 + ga + (360.0 - 2.0 * ga) * k as f64 / 12.0).collect::<Vec<_>>();
    // trampled disc, worn track
    let (ri, r0, r1) = (28.8, 16.5, 24.5);
    let (zi, zt) = (GP - 0.3, GP - 0.6);
    // tack rail across the back-left corner
    let (rt, at_) = (40.5, 135.0);
    let pa = [-1.0, 1.0]
        .into_iter()
        .map(|s| [rt * f64::to_radians(at_ + s * 13.0).cos(), rt * f64::to_radians(at_ + s * 13.0).sin()])
        .collect::<Vec<_>>();
    let lt = f64::hypot(pa[0][0] - pa[1][0], pa[0][1] - pa[1][1]);
    let mid = [(pa[0][0] + pa[1][0]) / 2.0, (pa[0][1] + pa[1][1]) / 2.0];
    let rot = f64::atan2(pa[1][1] - pa[0][1], pa[1][0] - pa[0][0]).to_degrees();
    let tack_keep =
        bx(-lt / 2.0 - 3.0, lt / 2.0 + 3.0, -6.5, 8.0, -1.0, 80.0).rotate(0.0, 0.0, rot).translate(mid[0], mid[1], 0.0);
    let keep = &(&cyl(0.0, 0.0, -1.0, rf + 3.0, 80.0, cfg.seg(96)) + &tack_keep) + &bx(-9.0, 9.0, -38.1, -27.0, -1.0, 80.0);
    let plate = grass_plate(cfg, hp, hp, &mut rng, &keep, 26, 5, &[[0.0, -32.5, 7.5, 4.2]], &[]);
    let sg = cfg.seg(128);
    let mut cuts = vec![cyl(0.0, 0.0, zi, ri, 3.0, sg), &cyl(0.0, 0.0, zt, r1, 3.0, sg) - &cyl(0.0, 0.0, zt - 1.0, r0, 5.0, sg)];
    // hoof prints round the track, both directions
    let rm = (r0 + r1) / 2.0;
    // print centers, kept 3 mm apart
    let mut pc: Vec<[f64; 2]> = Vec::new();
    let (mut a, mut i) = (0.0, 0);
    while a < 2.0 * PI - 0.05 {
        let rr = rm
            + (if i64::rem_euclid(i, 2) != 0 { 1.0 } else { -1.0 }) * (1.6 + 0.6 * (i64::rem_euclid(i, 4) > 1) as i64 as f64)
            + rng.uniform(-0.3, 0.3);
        if rng.unit() > 0.15 {
            pc.push([rr * a.cos(), rr * a.sin()]);
            cuts.push(print(
                cfg,
                rr * a.cos(),
                rr * a.sin(),
                a.to_degrees() + (if i64::rem_euclid(i, 7) == 3 { 180.0 } else { 0.0 }) + rng.uniform(-12.0, 12.0),
                zt,
            ));
        }
        a += 2.6 / rm + rng.uniform(-0.01, 0.01);
        i += 1;
    }
    let mut placed = 0.0;
    // scattered prints on the rest of the trampled earth
    for _ in 0..600 {
        if placed >= 26.0 {
            break;
        }
        let rr = rng.uniform(5.0, ri - 1.6);
        a = rng.uniform(0.0, 2.0 * PI);
        let q = [rr * a.cos(), rr * a.sin()];
        if r0 - 1.4 < rr && rr < r1 + 1.4 || pc.iter().copied().any(|c| (q[0] - c[0]).hypot(q[1] - c[1]) < 3.0) {
            continue;
        }
        pc.push(q);
        placed += 1.0;
        cuts.push(print(cfg, q[0], q[1], rng.uniform(0.0, 360.0), zi));
    }
    let plate = &plate - &union(&cuts);
    let mut parts = vec![plate];
    let s = sphere(1.0, 10);
    let mut placed = 0.0;
    // clods and pebbles on the trampled earth, off the prints and track edges
    for _ in 0..800 {
        if placed >= 80.0 {
            break;
        }
        let rr = rng.uniform(4.6_f64.powi(2), (ri - 1.2).powi(2)).sqrt();
        a = rng.uniform(0.0, 2.0 * PI);
        let q = [rr * a.cos(), rr * a.sin()];
        if [r0, r1].into_iter().any(|e| (rr - e).abs() < 1.2)
            || pc.iter().copied().any(|c| (q[0] - c[0]).hypot(q[1] - c[1]) < 2.4)
        {
            continue;
        }
        placed += 1.0;
        let zs = if r0 <= rr && rr <= r1 { zt } else { zi };
        let cr = cfg.pick(0.45, 0.6) * rng.uniform(1.0, 1.6);
        parts.push(s.scale(cr * rng.uniform(1.0, 1.4), cr, cr * 0.65).rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(
            rr * a.cos(),
            rr * a.sin(),
            zs,
        ));
    }
    // fence: posts, three lashed rails per bay, taller gate posts with horsehair tassels
    let pr = 1.25;
    let rail_r = cfg.pick(0.7, 0.75);
    let zrs = [GP + 7.5, GP + 14.5, GP + 21.5];
    let lr = cfg.pick(0.33, 0.6);
    for (k, a) in angs.iter().copied().enumerate() {
        let ar = a.to_radians();
        let (x, y) = (rf * ar.cos(), rf * ar.sin());
        if matches!(k, 0 | 12) {
            parts.extend([post(cfg, x, y, GP, 28.0, 1.5, true), standard(cfg, x, y, GP, 30.6, &mut rng, None)]);
        } else {
            parts.push(post(cfg, x, y, GP, 24.5 + rng.uniform(-0.8, 0.8), pr * rng.uniform(0.94, 1.06), false));
        }
        // lashing round post and rails (FDM: one thicker turn)
        for zr in zrs {
            for dz in if cfg.fdm { vec![0.0] } else { vec![-0.55, 0.55] } {
                let (c, s_) = (ar.cos(), ar.sin());
                // rope center on the post and rail surfaces
                let (ra, rb) = ((pr + 1.4 + rail_r) / 2.0, pr + 0.1);
                let (cx, cy) = (x + c * (1.4 + rail_r - pr) / 2.0, y + s_ * (1.4 + rail_r - pr) / 2.0);
                let pts = linspace_open(0.0, 2.0 * PI, 10)
                    .map(|t_b| {
                        v(cx + ra * t_b.cos() * c - rb * t_b.sin() * s_, cy + ra * t_b.cos() * s_ + rb * t_b.sin() * c, zr + dz)
                    })
                    .collect::<Vec<_>>();
                parts.push(horses_rope(&pts, lr, true));
            }
        }
    }
    let ro = rf + 1.4;
    let da = (0.9 / ro).to_degrees();
    for k in 0..12 {
        let (a0, a1) = ((angs[k as usize] - da).to_radians(), (angs[(k + 1) as usize] + da).to_radians());
        for zr in zrs {
            let (z0, z1) = (zr + rng.uniform(-0.3, 0.3), zr + rng.uniform(-0.3, 0.3));
            let rr = rail_r * rng.uniform(0.95, 1.08);
            parts.push(rod(v(ro * a0.cos(), ro * a0.sin(), z0), v(ro * a1.cos(), ro * a1.sin(), z1), rr, 12));
        }
    }
    // the gate, swung open inward on the left gate post; a latch loop on the right post
    let hinge = angs[12];
    let (hx, hy) = (rf * hinge.to_radians().cos(), rf * hinge.to_radians().sin());
    let lg = 2.0 * rf * ga.to_radians().sin() - 2.4;
    parts.push(gate_leaf(cfg, lg, zi).rotate(0.0, 0.0, 68.0).translate(hx, hy, 0.0));
    let (lx, ly) = (rf * angs[0].to_radians().cos(), rf * angs[0].to_radians().sin());
    parts.push(horses_ring(1.3, lr, "y").rotate(0.0, 0.0, angs[0]).translate(lx - 1.6, ly - 0.4, GP + 17.0));
    parts.push(horses_lashing(cfg, lx, ly, GP + 18.4, 1.5 * 0.95, 2));
    parts.push(snub_post(cfg, 0.0, 0.0, zi, &mut rng));
    parts.push(tack_rail(cfg, lt, GP).rotate(0.0, 0.0, rot).translate(mid[0], mid[1], 0.0));
    parts.push(bucket(cfg, -17.0, -34.2, GP, 1.6, 3.0));
    // they draw no random numbers, so everything else stays as it was
    parts.extend([breaker(cfg), foal(cfg), magpie(cfg, rf, angs[HAT_POST])].map(|o| sculpted(cfg, &o)));
    Ok(Built { pieces: vec![("base", horses_clip(&union(&parts), hp, hp))], info: Vec::new() })
}

/// Hoof print cut 0.35 mm into a surface at z_top; in FDM a plain oval (the heel notch would leave a
/// thin tongue of plate in the print).
fn print(cfg: &Cfg, x: f64, y: f64, ang: f64, z_top: f64) -> Manifold {
    if cfg.fdm {
        let c = cylinder(0.85, 1.0, 1.0, 20).scale(1.05, 1.25, 1.0);
        return c.rotate(0.0, 0.0, ang).translate(x, y, z_top - 0.35);
    }
    hoof_print(x, y, ang, 0.35).translate(0.0, 0.0, z_top - GP)
}

/// Gate of poles in the local XZ plane, hinge stile at x = 1.6 and free stile at x = L; its foot
/// rests on the ground at z. Stiles, four rails, a brace from the low hinge side to the high latch side.
fn gate_leaf(cfg: &Cfg, l: f64, z: f64) -> Manifold {
    let (sr, rr) = (cfg.r_haft(0.9), cfg.r_haft(0.7));
    let mut parts =
        vec![rod(v(1.6, 0.0, z + 0.6), v(1.6, 0.0, z + 24.0), sr, 12), rod(v(l, 0.0, z - 0.8), v(l, 0.0, z + 23.6), sr, 12)];
    for zz in [z + 3.6, z + 10.4, z + 17.2, z + 23.0] {
        parts.push(rod(v(0.9, 0.0, zz), v(l + 0.7, 0.0, zz - 0.25), rr, 10));
    }
    parts.push(rod(v(2.2, 0.0, z + 3.6), v(l - 0.6, 0.0, z + 22.6), rr, 10));
    let lr = cfg.pick(0.35, 0.5);
    // rope hinges round the stile and the gate post
    for zz in [z + 6.0, z + 20.0] {
        let pts = linspace_open(0.0, 2.0 * PI, 12).map(|t| v(0.8 + 2.1 * t.cos(), 1.6 * t.sin(), zz)).collect::<Vec<_>>();
        parts.push(horses_rope(&pts, lr, true));
    }
    union(&parts)
}

/// Snubbing post: a stout post with a rope wound round its waist, the end trailing to a coil on the
/// ground, chocked with stones in an earth collar.
fn snub_post(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let (r, h) = (2.3, 24.0);
    let mut parts = vec![
        cone(x, y, z - 1.2, r, r * 0.88, h + 1.2, cfg.seg(40)),
        sphere(r * 0.88, cfg.seg(40)).scale(1.0, 1.0, 0.45).translate(x, y, z + h),
        sphere(1.0, cfg.seg(32)).scale(r + 2.0, r + 2.0, 1.0).translate(x, y, z - 0.3),
    ];
    for k in 0..5 {
        let a = 2.0 * PI * k as f64 / 5.0 + 0.4;
        // equator below ground: no undercut
        parts.push(stone(x + (r + 1.6) * a.cos(), y + (r + 1.6) * a.sin(), 0.9, rng, z - 0.1));
    }
    let rr = cfg.pick(0.5, 0.6);
    let zh = z + 12.0;
    // post radius at height zz (it tapers to 0.88 r)
    let r_at = |zz: f64| -> f64 { r * (1.0 - 0.12 * (zz - z + 1.2) / (h + 1.2)) };
    let mut pts: Vec<V3> = Vec::new();
    for i in 0..55 {
        let t = i as f64 / 24.0;
        let a = 2.0 * PI * t;
        // rope sunk 0.65 of its radius into the worn post
        let rad = r_at(zh + 1.4 * t) + rr * 0.35;
        pts.push(v(x + rad * a.cos(), y + rad * a.sin(), zh + 1.4 * t));
    }
    // at the last turn
    let rad = r_at(zh + 1.4 * 54.0 / 24.0) + rr * 0.35;
    let ae = 2.0 * PI * 54.0 / 24.0;
    let (c, s) = (ae.cos(), ae.sin());
    let tail = [
        [1.2, 0.3, zh + 2.6],
        [2.6, 1.0, zh - 1.0],
        [3.6, 1.6, zh - 6.0],
        [4.4, 2.2, z + 3.0],
        [5.0, 2.6, z + rr - 0.2],
        [6.6, 3.0, z + rr - 0.2],
    ]
    .into_iter()
    .map(|[d, dd, zz]| v(x + (rad + d) * c + 0.6 * dd * s, y + (rad + d) * s - 0.6 * dd * c, zz))
    .collect::<Vec<_>>();
    parts.push(horses_rope(&[pts, tail.clone()].concat(), rr, false));
    let end = tail[tail.len() - 1];
    parts.push(rope_coil(cfg, end[0] + 1.4 * c, end[1] + 1.4 * s, z - 0.15, 1.8, 2));
    union(&parts)
}

/// Bridle hung over a rail along X: headstall loop, browband, a bit with rings and a rein loop.
fn bridle(cfg: &Cfg, x: f64, zr: f64, rr: f64) -> Manifold {
    let cr = cfg.pick(0.35, 0.55);
    let r = 2.3;
    let zc = zr + rr + cr - r - 0.15;
    let mut parts = vec![loop_([x, 0.0, zc], r * 0.75, r, "yz", cr, 14)];
    // browband
    parts.push(rod(v(x, -r * 0.75 + 0.1, zc + 0.9), v(x, r * 0.75 - 0.1, zc + 0.9), cr, 8));
    let zb = zc - r + 0.2;
    // bit
    parts.push(rod(v(x, -1.8, zb), v(x, 1.8, zb), cr, 8));
    for s in [-1.0, 1.0] {
        parts.push(horses_ring(0.75, cr, "y").translate(x, s * 1.8, zb));
    }
    // reins
    parts.push(loop_([x + 0.6, 0.0, zb - 2.4], 1.15, 2.85, "yz", cr, 14));
    union(&parts)
}

/// Felt blanket folded over a rail along X (y = 0, z = zr), hanging down both sides, with a hem band.
fn rail_blanket(cfg: &Cfg, x0: f64, x1: f64, zr: f64, rr: f64, drop: f64) -> Manifold {
    let t = cfg.pick(0.8, 1.1);
    let mut parts: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        parts.push(hull(&[
            bx(x0, x1, s * (rr + t / 2.0) - t / 2.0, s * (rr + t / 2.0) + t / 2.0, zr, zr + 0.01),
            bx(x0 + 0.3, x1 - 0.3, s * (rr + 0.9) - t / 2.0, s * (rr + 0.9) + t / 2.0, zr - drop, zr - drop + 0.01),
        ]));
        let hb = cfg.pick(0.35, 0.5);
        // outer face of the hanging flap
        let yo = s * (rr + 0.9 + t / 2.0);
        parts.push(bx(
            x0 + 0.35,
            x1 - 0.35,
            (yo - s * 0.5).min(yo + s * hb),
            (yo - s * 0.5).max(yo + s * hb),
            zr - drop + 0.6,
            zr - drop + cfg.pick(1.3, 1.8),
        ));
    }
    parts.push(&cyl_x(0.0, zr, rr + t, x0, x1, 24) ^ &bx(x0 - 1.0, x1 + 1.0, -5.0, 5.0, zr, zr + 5.0));
    union(&parts)
}

/// Lasso pole: a long pole from foot leaning over the point `over`, a rope noose hanging at its tip.
fn lasso_pole(cfg: &Cfg, foot: [f64; 3], over: [f64; 3], l: f64, loop_r: f64) -> Manifold {
    let pr = cfg.r_haft(0.7);
    let (f, o) = (V3(foot), V3(over));
    let d = (o - f) / (o - f).len();
    let tip = f + d * l;
    let mut parts = vec![rod(f, tip, pr, 12), at(&sphere(pr, 12), tip)];
    let cr = cfg.pick(0.38, 0.55);
    let c = tip + v(0.0, 0.0, -loop_r - 0.1);
    let pts = linspace_open(0.0, 2.0 * PI, 14).map(|t| c + v(loop_r * 0.8 * t.cos(), 0.0, loop_r * t.sin())).collect::<Vec<_>>();
    parts.push(horses_rope(&pts, cr, true));
    // rope bound along the pole
    parts.push(horses_rope(&[tip, tip + v(0.4, 0.0, -1.0) - d * 2.5, tip - d * 6.0], cr, false));
    union(&parts)
}

/// Tack rail in a local frame: rail along X (-L/2..L/2) at y = 0; +Y faces the corral. A saddle
/// astride it, a bridle and a folded blanket over it, two lasso poles leaning on it.
fn tack_rail(cfg: &Cfg, l: f64, z: f64) -> Manifold {
    let zr = z + 14.0;
    let (pr, rr) = (1.15, cfg.r_haft(0.8));
    let mut parts: Vec<Manifold> = Vec::new();
    for x in [-l / 2.0, l / 2.0] {
        parts.extend([post(cfg, x, 0.0, z, 15.4, pr, true), horses_lashing(cfg, x, 0.0, zr, pr * 0.95, 2)]);
    }
    parts.push(cyl_x(0.0, zr, rr, -l / 2.0 - 1.2, l / 2.0 + 1.2, 16));
    parts.push(rack_saddle(cfg, -0.8, 0.0, zr + rr - 0.5, 0.0, 4.2));
    parts.push(bridle(cfg, -l / 2.0 + 3.8, zr, rr));
    parts.push(rail_blanket(cfg, 3.3, 6.5, zr, rr, 5.0));
    let zp = zr + rr + cfg.r_haft(0.7) - 0.3;
    parts.push(lasso_pole(cfg, [-6.8, -4.2, z - 0.6], [-7.4, 0.0, zp], 43.0, 2.2));
    parts.push(lasso_pole(cfg, [6.6, -4.0, z - 0.6], [7.4, 0.0, zp], 40.0, 2.2));
    union(&parts)
}

// ---------------------------------------------------------------- the wild horse
/// The fence post with the hat: at the back on the right, so that the magpie looks to the middle and to the front.
const HAT_POST: usize = 4;

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// Frame round the snubbing post on the trampled earth: -Y points to the foal, to the front on the right, clear of the gate.
fn pen() -> Local {
    Local::new(v(0.0, 0.0, GP - 0.3), rot(0.0, 0.0, 50.0), 1.0)
}

/// The top of the snubbing post in the same direction; the soles stand on z = 0.13, a little inside its dome.
fn perch() -> Local {
    Local::new(pen().p(0.0, 0.0, 24.5), pen().r, 1.0)
}

/// The horse breaker, squatting on the post with his knees apart: one hand on his head, the other held out against the foal.
fn breaker(cfg: &Cfg) -> Vec<Op> {
    let k = perch();
    let t = Local::new(k.p(0.0, 1.5, 3.0), k.r * rot(10.0, 0.0, 0.0), 1.0);
    // looking down at the foal
    let h = Local::new(t.p(0.0, -0.6, 10.6), k.r * rot(24.0, 0.0, 0.0), 0.95);
    let mut o = vec![
        // he sits on his heels; the tail of the coat hangs down behind the post and lies against it
        add(k.ell([0.0, 1.2, 1.9], [2.0, 1.7, 1.9]), 0.0),
        add(k.ell([0.0, 2.5, 1.1], [1.9, 0.85, 2.7]), 0.4),
    ];
    for s in [-1.0, 1.0] {
        let fwd = k.dir(0.35 * s, -1.0, 0.0);
        o.extend(boot_leg(cfg, k.p(1.3 * s, 1.4, 3.2), k.p(1.15 * s, -0.4, 1.45), fwd, k.dir(0.9 * s, -1.0, 0.7), (3.9, 3.8)));
    }
    let c = coat(t, -1.5, 0.2, 0.0);
    let mut trim = closing(cfg, &c, -1.0);
    trim.extend(sash(cfg, &c, -28.0));
    o.push(add(Cone(t.p(0.0, 0.2, 8.0), h.p(0.0, 0.5, -1.2), 1.4, 1.2), 0.3));
    o.push(add(t.cone([-2.4, 0.1, 6.9], [2.4, 0.1, 6.9], 1.45, 1.45), 0.5));
    o.push(add(c, 0.25));
    o.extend(trim);

    // the head: shaved but for the plait, which stands on end
    o.extend(face(cfg, &h, Mouth::Grit, (0.0, -0.18), (0.5, 0.5), 0.0));
    for s in [-1.0, 1.0] {
        let thin = cfg.r_feature(0.28);
        // moustache, and eyebrows that rise to the middle
        o.push(add(h.vine(&[[0.15 * s, -2.2, -0.84], [0.9 * s, -1.95, -0.9], [1.4 * s, -1.75, -2.1]], &[0.33, 0.33, thin]), 0.05));
        o.push(add(h.cone([0.3 * s, -1.95, 1.05], [1.25 * s, -1.55, 0.72], thin, thin), 0.06));
    }
    let tail = [[-0.7, 0.2, 2.0], [-0.85, 0.3, 3.5], [-0.65, 0.3, 5.1], [-0.2, 0.2, 6.5]];
    o.extend(plait(cfg, &tail.map(|q| h.at(V3(q))), h.dir(0.0, -1.0, 0.0), 0.85));

    // the left hand lies on his head, the fingers over the forehead
    let (palm, ahead) = (h.p(1.15, 0.1, 2.4), h.dir(-0.2, -1.0, -0.05));
    let shoulder = t.p(2.8, 0.1, 6.9);
    let (elbow, wrist) = two_bone(shoulder, palm - ahead * 1.15, 4.2, 4.0, k.dir(1.0, 0.2, -0.1));
    o.extend(sleeve_on(cfg, [shoulder, elbow, wrist]));
    o.push(add(Cone(wrist, palm - ahead * 0.3, 0.6, 0.55), 0.2));
    o.extend(hand(cfg, palm, ahead, h.dir(-0.5, 0.0, -0.85), 1.0, true, [(18.0, 1.0), (20.0, 1.0), (20.0, 1.0), (22.0, 1.0)], 0.0));
    // the right one says stop
    let (palm, up) = (k.p(-1.6, -6.2, 7.2), k.dir(0.0, -0.45, 0.9));
    let shoulder = t.p(-2.8, 0.1, 6.9);
    let (elbow, wrist) = two_bone(shoulder, palm - up * 1.15, 4.3, 4.1, k.dir(-1.0, 0.0, -0.5));
    o.extend(sleeve_on(cfg, [shoulder, elbow, wrist]));
    o.push(add(Cone(wrist, palm - up * 0.3, 0.6, 0.55), 0.2));
    o.extend(hand(cfg, palm, up, k.dir(0.1, -0.9, -0.45), 1.08, false, [(4.0, 1.0), (3.0, 1.0), (4.0, 1.0), (6.0, 1.0)], 0.0));
    o
}

/// The foal on its hind legs, forefeet on the post under the rope, its tongue on the toe of his left boot.
fn foal(cfg: &Cfg) -> Vec<Op> {
    let k = pen();
    let x0 = 0.5;
    let up = rot(54.6, 0.0, 0.0); // Y along the back, from the rump to the withers
    let mut o = vec![
        add(k.ell_r([x0, -9.5, 11.7], [1.95, 3.7, 2.0], up), 0.0),
        add(k.ell_r([x0, -11.2, 9.3], [1.95, 2.1, 2.1], up), 0.5),
        add(k.ell_r([x0, -7.7, 14.3], [1.7, 1.9, 2.1], up), 0.5),
    ];
    let neck = [[x0, -7.6, 15.0], [1.0, -7.5, 17.9], [1.7, -6.95, 20.2]];
    o.push(add(k.tube(&neck, &[1.65, 1.22, 0.97]), 0.6));
    let haft = cfg.r_haft(0.55);
    for s in [-1.0, 1.0] {
        // the right forefoot (s = -1) meets the post nearer its middle, so farther out
        let x = x0 + s;
        let sole = if s < 0.0 { -1.85 } else { -1.25 };
        let (elbow, knee, fetlock) = ([x, -7.0, 12.5], [x + 0.15 * s, -4.75, 13.4 + 0.3 * s], [x, -3.35, 10.4]);
        o.push(add(k.cone(elbow, knee, 1.15, 0.72), 0.4));
        o.push(add(k.sphere(knee, 0.8), 0.1));
        o.push(add(k.cone(knee, fetlock, 0.64, 0.57), 0.15));
        o.push(add(k.sphere(fetlock, 0.67), 0.1));
        o.push(add(k.cone(fetlock, [x, -2.7, 9.8], haft, 0.6), 0.1));
        o.push(add(k.disc([x, sole, 9.2], [x, -2.85, 9.9], 0.9, 0.68, 0.1), 0.08));
        // hind legs, one a step ahead
        let x = x0 + 1.25 * s;
        let y = if s > 0.0 { -10.6 } else { -11.4 };
        let (hock, fetlock) = ([x, y - 1.2, 4.6], [x, y, 1.4]);
        o.push(add(k.ell([x0 + 1.0 * s, -10.9, 8.2], [1.1, 1.7, 2.1]), 0.5));
        o.push(add(k.cone([x0 + 1.15 * s, -10.2, 7.0], hock, 1.15, 0.7), 0.4));
        o.push(add(k.sphere(hock, 0.77), 0.1));
        o.push(add(k.cone(hock, fetlock, 0.64, 0.57), 0.15));
        o.push(add(k.sphere(fetlock, 0.67), 0.1));
        o.push(add(k.cone(fetlock, [x, y + 0.35, 0.75], haft, 0.6), 0.1));
        o.push(add(k.disc([x, y + 0.45, -0.5], [x, y + 0.35, 0.85], 0.95, 0.7, 0.1), 0.08));
    }
    // tail up: it has found a friend
    let tail = [[x0, -12.5, 10.3], [x0, -13.9, 11.2], [x0 + 0.1, -14.9, 9.8], [x0 + 0.2, -14.8, 7.7]];
    o.push(add(k.tube(&tail, &[0.6, 0.72, 0.68, cfg.pick(0.4, 0.54)]), 0.15));
    let line = spline(&neck.map(|q| k.at(V3(q))), 5);
    o.extend(foal_mane(cfg, &line, k.dir(0.0, -1.0, 0.1), &[(0.0, 1.6), (0.5, 1.2), (1.0, 0.95)]));
    // what is left of the lasso: the noose
    let noose = cfg.pick(0.36, 0.5);
    o.push(add(hoop(k.p(0.95, -7.5, 17.4), k.dir(0.2, 0.0, 1.0), 1.28, noose), 0.05));
    let end = [[2.15, -7.2, 17.2], [2.5, -6.9, 16.2], [2.35, -6.9, 14.9]];
    o.push(add(k.sphere(end[0], noose + 0.25), 0.05));
    o.push(add(k.tube(&end, &[noose]), 0.05));

    // the head stretched up, the forehead away from the post
    let nose = k.dir(0.15, 0.49, 0.86);
    let q = Local::new(k.p(1.75, -6.9, 20.3), facing(nose, k.dir(0.0, -0.87, 0.5)), 1.1);
    o.extend(foal_head(cfg, &q, [[-1.25, 0.5, 2.2], [1.25, 0.5, 2.2]], false));
    let licks = [q.local(k.p(2.2, -5.0, 22.9)).0, q.local(k.p(2.25, -4.3, 23.9)).0, q.local(k.p(2.2, -3.3, 24.7)).0];
    o.push(add(q.tube(&licks, &[0.45, 0.5, 0.48]), 0.05));
    o
}

/// The hat of the horse breaker on a fence post of the circle rf, and the magpie on it, looking at him.
fn magpie(cfg: &Cfg, rf: f64, ang: f64) -> Vec<Op> {
    let (s, c) = ang.to_radians().sin_cos();
    // the posts end between 25.7 and 27.8 mm: the crown of the hat covers both
    let k = Local::new(v(rf * c, rf * s, GP + 24.4), rot(0.0, 0.0, ang - 90.0), 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 0.0], [1.95, 1.95, 1.2]), 0.0),
        add(hoop(k.p(0.0, 0.0, 0.1), UP, 1.9, cfg.pick(0.58, 0.66)), 0.05),
        add(k.cone([0.0, 0.0, 0.8], [0.0, 0.0, 2.7], 1.4, 0.75), 0.2),
    ];
    let b = Local::new(k.p(0.0, 0.0, 4.2), k.r * rot(-18.0, 0.0, 0.0), 1.0);
    o.extend([
        add(b.ell([0.0, 0.0, 0.0], [1.15, 1.7, 1.2]), 0.1),
        add(b.ell([0.0, -1.0, 0.5], [0.95, 1.0, 1.05]), 0.3),
        // the long tail slopes down behind the hat
        add(b.vine(&[[0.0, 1.1, 0.2], [0.0, 2.6, 0.1], [0.0, 4.6, 0.3]], &[0.75, 0.6, cfg.pick(0.42, 0.52)]), 0.2),
    ]);
    let h = Local::new(b.p(0.0, -1.45, 1.75), k.r * rot(12.0, 0.0, 0.0), 1.0);
    o.push(add(h.sphere([0.0, 0.0, 0.0], 0.92), 0.2));
    o.push(add(h.cone([0.0, -0.6, -0.05], [0.0, -2.0, -0.3], 0.46, cfg.r_feature(0.3)), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(b.ell_r([1.0 * s, 0.6, 0.15], [0.42, 1.75, 0.8], rot(-6.0, 0.0, 6.0 * s)), 0.04));
        o.push(add(h.sphere([0.68 * s, -0.5, 0.25], cfg.pick(0.27, 0.36)), 0.02));
        if !cfg.fdm {
            // flight feathers
            for z in [-0.1, 0.3] {
                o.push(sub(b.cone([1.45 * s, 0.4, z], [1.2 * s, 2.0, z - 0.1], 0.12, 0.12), 0.03));
            }
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Man, foal and magpie are one body each and touch what carries them; between man and foal there is only the tongue.
    #[test]
    fn the_foal_licks_the_boot() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let zi = GP - 0.3;
            let snub = snub_post(cfg, 0.0, 0.0, zi, &mut Rng::new(1));
            let hinge = 250.0_f64.to_radians();
            let gate = gate_leaf(cfg, 18.46, zi).rotate(0.0, 0.0, 68.0).translate(30.5 * hinge.cos(), 30.5 * hinge.sin(), 0.0);
            let ang = 290.0 + 320.0 * HAT_POST as f64 / 12.0;
            let [man, foal, bird] = [breaker(cfg), foal(cfg), magpie(cfg, 30.5, ang)].map(|o| sculpted(cfg, &o));
            for (name, m) in [("man", &man), ("foal", &foal), ("magpie", &bird)] {
                m.status().unwrap();
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
                let b = bounds(m);
                let e = 1.5 * G - 0.3;
                assert!(b[0] > -e && b[1] > -e && b[3] < e && b[4] < e, "{name} {b:?}, fdm {fdm}");
            }
            // the hoofs go into the ground, but not through the plate
            let b = bounds(&foal);
            assert!(b[2] < zi - 0.2 && b[2] > 0.5, "{b:?}, fdm {fdm}");
            assert!(!(&man ^ &snub).is_empty() && !(&foal ^ &snub).is_empty(), "post, fdm {fdm}");
            let tongue = &man ^ &foal;
            assert!(!tongue.is_empty() && tongue.volume() < 1.0, "tongue {}, fdm {fdm}", tongue.volume());
            assert!((&foal ^ &gate).is_empty() && (&man ^ &gate).is_empty(), "gate, fdm {fdm}");
            // the hat holds on the shortest and on the tallest post
            let (s, c) = ang.to_radians().sin_cos();
            for h in [23.7, 25.3] {
                let p = post(cfg, 30.5 * c, 30.5 * s, GP, h, 1.25, false);
                assert!((&bird ^ &p).volume() > 0.5, "hat on a post of {h}, fdm {fdm}");
            }
        }
    }
}

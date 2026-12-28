//! Androsphinx, Large, 50 mm base: a lion-bodied sphinx with the bearded head of a man and great
//! feathered wings, crouched watchful on a desert ruin with one forepaw raised, its stern face framed by a
//! lion's mane under a striped nemes headdress.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{rot, v, M3, V3};
use crate::kits::fur::catmull;
use crate::kits::monster::num::{arange};
use crate::kits::monster::pelt::{fur_pass, Pelt};
use crate::kits::monster::sheet::Band;
use crate::kits::monster::{bugbear, lion, vrock, wolf};
use crate::kits::parts;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const SCALE: f64 = 1.9;
const TAIL: &[V3] = &[v(0.0, 7.2, 9.0), v(0.3, 9.4, 9.4), v(0.8, 11.0, 8.6), v(1.4, 11.6, 7.0), v(2.0, 11.0, 5.8)];

/// A man's serene, regal head under a striped nemes headdress, with a banded false beard and a rearing
/// cobra on the brow (local -Y forward). Returns ops.
fn man_head_ops(cfg: &Cfg, c: V3, rm: M3) -> Vec<Op> {
    let p = |q: V3| c + rm * q;
    let e = |q: V3, r: V3, rr: Option<M3>| Ellipsoid(p(q), r, rr.map_or(rm, |rr| rm * rr));
    let mut ops = vec![
        add(e(v(0.0, 0.1, 0.3), v(1.25, 1.45, 1.45), None), 0.0),
        add(e(v(0.0, -0.8, -0.5), v(0.95, 0.95, 1.05), None), 0.5),
        add(e(v(0.0, -1.56, 0.42), v(0.85, 0.22, 0.15), None), 0.3),
        add(Cone(p(v(0.0, -1.72, 0.3)), p(v(0.0, -2.0, -0.36)), 0.16, 0.23), 0.15),
        add(e(v(0.0, -1.8, -0.66), v(0.34, 0.13, 0.1), None), 0.08),
        add(e(v(0.0, -1.76, -0.84), v(0.3, 0.13, 0.11), None), 0.08),
        add(e(v(0.0, -1.58, -1.18), v(0.42, 0.33, 0.28), None), 0.25),
    ]; // cranium; face and jaw; a soft, level brow; long straight nose; upper lip; fuller lower lip; rounded chin
    for sx in [-1.0, 1.0] {
        ops.push(add(e(v(sx * 0.62, -1.32, -0.22), v(0.36, 0.3, 0.26), None), 0.3)); // cheekbones
        ops.push(add(e(v(sx * 0.16, -1.93, -0.36), v(0.11, 0.1, 0.09), None), 0.06)); // nostril wings
        ops.push(sub(Cone(p(v(0.0, -1.92, -0.76)), p(v(sx * 0.32, -1.88, -0.72)), 0.035, 0.035), 0.02)); // mouth, the corners lifting
        ops.push(sub(e(v(sx * 0.42, -1.62, 0.12), v(0.26, 0.14, 0.12), Some(rot(0.0, -sx * 6.0, 0.0))), 0.06)); // almond socket
        ops.push(add(Sphere(p(v(sx * 0.42, -1.5, 0.1)), 0.16), 0.02)); // eyeball
        ops.push(add(e(v(sx * 0.42, -1.62, 0.2), v(0.27, 0.12, 0.07), Some(rot(0.0, -sx * 6.0, 0.0))), 0.04)); // calm, half-lowered lid
        ops.push(add(e(v(sx * 0.42, -1.6, 0.0), v(0.23, 0.08, 0.05), None), 0.03)); // lower lid
        if !cfg.fdm {
            ops.push(sub(Cone(p(v(sx * 0.66, -1.52, 0.13)), p(v(sx * 0.86, -1.36, 0.1)), 0.03, 0.03), 0.02));
            // kohl line
        }
    }
    // the false beard: a long plaited shaft from the chin, banded, its tip curling forward; a strap along the jaw
    let bp = vec![p(v(0.0, -1.62, -1.3)), p(v(0.0, -1.7, -1.75)), p(v(0.0, -1.76, -2.2)), p(v(0.0, -1.86, -2.55)), p(v(0.0, -2.05, -2.72))];
    let br = vec![0.27, 0.26, 0.24, 0.22, 0.2];
    for i in 0..4 {
        ops.push(add(Cone(bp[i], bp[i + 1], br[i], br[i + 1]), 0.06));
    }
    for i in 0..4 {
        for t in [0.25, 0.75] {
            let q = bp[i] + (bp[i + 1] - bp[i]) * t;
            ops.push(sub(Ring(q, (bp[i + 1] - bp[i]).unit(), br[i] + 0.02, 0.035), 0.02));
            // bands of the plait
        }
    }
    for sx in [-1.0, 1.0] {
        ops.extend(parts::bezier_tube_ops(
            p(v(sx * 0.22, -1.55, -1.32)),
            p(v(sx * 0.75, -1.25, -1.1)),
            p(v(sx * 1.0, -0.65, -0.65)),
            0.08,
            0.08,
            5,
            0.04,
        ));
    }
    // the nemes: a headcloth over the crown, flaring wings at the sides, lappets resting on the chest, stripes
    ops.push(add(e(v(0.0, 0.2, 0.75), v(1.5, 1.6, 1.15), None), 0.3));
    for sx in [-1.0, 1.0] {
        ops.push(add(Cuboid(p(v(sx * 1.45, -0.2, -0.3)), v(0.25, 0.75, 1.1), 0.15, rm * rot(0.0, sx * 12.0, 0.0)), 0.3)); // side wings
        let lc = p(v(sx * 1.12, -0.72, -1.25));
        let rl = rm * rot(-8.0, 0.0, 0.0);
        ops.push(add(Cuboid(lc, v(0.2, 0.42, 0.62), 0.16, rl), 0.2)); // lappets, short, resting on the chest
        for j in 0..4 {
            ops.push(sub(Cuboid(lc + rl * v(0.0, -0.43, 0.42 - 0.28 * j as f64), v(0.3, 0.05, 0.05), 0.0, rl), 0.02));
        }
    }
    for j in 0..6 {
        ops.push(sub(Cuboid(p(v(0.0, -1.25 + 0.2 * j as f64, 1.55 - 0.12 * j as f64)), v(1.4, 0.05, 0.05), 0.0, rm), 0.02));
        // headcloth stripes
    }
    ops.push(add(e(v(0.0, -1.45, 1.05), v(1.35, 0.16, 0.2), None), 0.1)); // brow band

    // the uraeus: a cobra rearing from the brow band, hood spread, its body coiling back over the crown
    let fdm = cfg.fdm; // on FDM the cobra is stockier and lower, braced against the headcloth
    ops.extend(parts::bezier_tube_ops(
        p(v(0.0, -1.5, 1.05)),
        p(v(0.0, if !fdm { -1.86 } else { -1.7 }, 1.35)),
        p(v(0.0, if !fdm { -1.7 } else { -1.55 }, if !fdm { 1.8 } else { 1.6 })),
        if !fdm { 0.14 } else { 0.2 },
        if !fdm { 0.12 } else { 0.19 },
        6,
        if !fdm { 0.04 } else { 0.1 },
    ));
    ops.push(add(
        e(if !fdm { v(0.0, -1.74, 1.92) } else { v(0.0, -1.58, 1.72) }, if !fdm { v(0.3, 0.11, 0.34) } else { v(0.32, 0.2, 0.32) }, None),
        if !fdm { 0.05 } else { 0.15 },
    )); // the hood
    if !fdm {
        ops.push(sub(e(v(0.0, -1.86, 1.9), v(0.16, 0.04, 0.2), None), 0.03)); // the hood's throat panel
    }
    ops.push(add(
        e(if !fdm { v(0.0, -1.84, 2.25) } else { v(0.0, -1.66, 2.0) }, if !fdm { v(0.12, 0.17, 0.1) } else { v(0.17, 0.2, 0.15) }, None),
        if !fdm { 0.04 } else { 0.12 },
    )); // its head
    ops.extend(parts::bezier_tube_ops(p(v(0.0, -1.42, 1.15)), p(v(0.32, -0.95, 1.5)), p(v(0.05, -0.45, 1.72)), 0.1, 0.09, 6, 0.04));
    ops
}

/// Feathered wing: arm bones, coverts, secondaries and a fan of primaries. Returns ops.
fn feather_wing_ops(cfg: &Cfg, sx: f64, sh: V3) -> Vec<Op> {
    let z = |x: f64, y: f64, zz: f64| sh + v(sx * x, y, zz);
    let (el, wr, hd) = (z(2.6, 1.4, 1.5), z(5.0, 0.8, 3.1), z(6.9, 0.2, 4.6));
    let span = (hd - wr).unit();
    let nrm = span.cross(v(0.0, 1.0, -0.6)).unit() * sx;
    let mut back = nrm.cross(span).unit() * sx;
    if back[1] < 0.0 {
        back = -back;
    }
    let mut ops = vec![add(Cone(sh, el, 0.62, 0.48), 0.3), add(Cone(el, wr, 0.48, 0.38), 0.2), add(Cone(wr, hd, 0.38, 0.28), 0.15)];
    let hh = cfg.pick(0.17, 0.28); // feather half-thickness: on FDM each feather reaches the 1 mm floor
    for i in 0..9 {
        // primaries
        let t = i as f64 / 8.0;
        let root = hd + (wr - hd) * t * 0.9;
        let ph = (8.0 + 70.0 * t).to_radians();
        let d = (span * ph.cos() + back * ph.sin()).unit();
        let l = 3.8 - 1.0 * t;
        ops.push(add(Band::new(root + d * l * 0.5 + nrm * 0.04 * i as f64, nrm, l * 0.5, 0.5, hh, Some(d), 0.06), 0.05));
    }
    for i in 0..7 {
        // secondaries along the forearm
        let t = i as f64 / 6.0;
        let root = wr + (el - wr) * t;
        let d = (back - span * 0.15).unit();
        let l = 3.1 - 0.4 * t;
        ops.push(add(Band::new(root + d * l * 0.5 - nrm * 0.04 * i as f64, nrm, l * 0.5, 0.55, hh, Some(d), 0.06), 0.05));
    }
    for i in 0..3 {
        // tertials by the body
        let root = el + (sh - el) * (i as f64 / 3.0);
        let d = (back + v(0.0, 0.0, -0.3)).unit();
        ops.push(add(Band::new(root + d * 1.2, nrm, 1.3, 0.55, hh, Some(d), 0.06), 0.05));
    }
    for (a, b) in [(sh, el), (el, wr), (wr, hd)] {
        // coverts over the arm
        let m = (a + b) / 2.0 + back * 0.8;
        ops.push(add(Band::new(m, nrm, (b - a).len() * 0.6, 1.1, hh + 0.12, Some((b - a).unit()), 0.06), 0.3));
    }
    for i in 0..8 {
        // greater coverts: separate feathers over the secondaries
        let root = wr + (el - wr) * (i as f64 / 7.0);
        let d = (back - span * 0.1).unit();
        ops.push(add(Band::new(root + d * 0.95 + nrm * 0.18, nrm, 0.95, 0.42, hh, Some(d), 0.06), 0.05));
    }
    for i in 0..6 {
        // primary coverts over the hand
        let root = hd + (wr - hd) * (i as f64 / 5.0);
        let d = (span * 0.5 + back).unit();
        ops.push(add(Band::new(root + d * 0.8 + nrm * 0.18, nrm, 0.8, 0.38, hh, Some(d), 0.06), 0.05));
    }
    ops
}

/// Rotation whose local Z axis is ax.
fn frame_z(ax: V3) -> M3 {
    let z = ax.unit();
    let x = (if z[2].abs() < 0.9 { v(0.0, 0.0, 1.0) } else { v(1.0, 0.0, 0.0) }).cross(z).unit();
    M3([x, z.cross(x), z])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1468;
    let dd_ = 25.0;
    let (_, top_, _) = base_dims(dd_);
    let h = cfg.vox(cfg.pick(0.08, 0.09));
    let g = top_ + 0.15;
    let s = lion::skeleton(g);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // ---- torso: deep chest, heavy shoulders, straight back, slim loin, rounded haunches
    ops.push(add(Ellipsoid(v(0.0, -1.0, g + 8.5), v(2.25, 3.6, 2.4), rot(-3.0, 0.0, 0.0)), 0.0)); // ribcage
    ops.push(add(Ellipsoid(v(0.0, -3.6, g + 7.8), v(1.9, 1.7, 2.2), M3::ID), 0.9)); // deep chest
    ops.push(add(Ellipsoid(v(0.0, -4.5, g + 8.4), v(1.4, 1.1, 1.5), M3::ID), 0.6)); // point of the chest
    ops.push(add(Ellipsoid(v(0.0, 2.6, g + 8.9), v(1.75, 2.6, 1.75), M3::ID), 0.9)); // slim loin
    ops.push(add(Ellipsoid(v(0.0, 5.6, g + 9.0), v(2.0, 2.0, 1.9), rot(-8.0, 0.0, 0.0)), 0.9)); // rump
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 1.4, -3.0, g + 9.4), v(0.8, 1.5, 1.8), rot(-30.0, sx * 10.0, 0.0)), 1.0)); // shoulder blade
        ops.push(add(Ellipsoid(v(sx * 1.15, -2.9, g + 10.3), v(0.55, 1.1, 0.4), rot(-20.0, 0.0, 0.0)), 0.9)); // blade tip, standing up in the stalk
        ops.push(add(Ellipsoid(v(sx * 1.75, -3.3, g + 7.2), v(0.9, 1.3, 1.7), rot(20.0, 0.0, 0.0)), 0.6)); // deltoid / triceps mass
        ops.push(add(Ellipsoid(v(sx * 1.45, 5.2, g + 7.2), v(1.15, 2.4, 2.4), rot(22.0, 0.0, 0.0)), 0.8));
        // haunch
    }
    // ---- neck, carried low and forward
    ops.push(add(Cone(v(0.0, -3.8, g + 9.2), v(0.25, -6.3, g + 8.4), 1.75, 1.35), 0.8));
    ops.push(add(Ellipsoid(v(0.1, -5.0, g + 8.7), v(1.6, 1.6, 1.5), M3::ID), 0.7));
    // ---- legs
    for key in ["rf", "lf"] {
        let jj = s.leg(key);
        ops.extend(wolf::foreleg_ops(cfg, jj));
        let [_, el, wr, _] = *jj;
        let mut fwd = v(1.0, 0.0, 0.0).cross((wr - el).unit()).unit();
        if fwd[1] > 0.0 {
            fwd = -fwd;
        }
        ops.push(add(bugbear::seg_ell(el, wr, 0.3, v(1.0, 1.05, 1.5), fwd * 0.15, fwd), 0.4)); // big cat forearm
        ops.push(add(Cone(el, wr, 0.95, 0.72), 0.35)); // heavy wrist and lower forearm
    }
    for key in ["lh", "rh"] {
        ops.extend(wolf::hindleg_ops(cfg, s.leg(key)));
        let (hp, st) = (s.leg(key)[0], s.leg(key)[1]);
        ops.push(add(bugbear::seg_ell(hp, st, 0.55, v(1.15, 1.3, 1.8), v(0.0, 0.0, 0.0), v(0.0, -1.0, 0.0)), 0.6));
        // thick thigh
    }
    let paws = vec![
        ("rf", v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0), true, -1.0, false, 1.2),
        ("lh", v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0), false, 1.0, false, 1.1),
        ("rh", v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0), false, -1.0, false, 1.1),
        ("lf", v(0.0, 0.34, -0.94), v(0.0, -0.94, -0.34), true, 1.0, true, 1.15),
    ];
    for (key, f_, u_, front, side, pads, sc) in paws.iter().copied() {
        let foot = s.leg(key)[3];
        let c = if key == "lf" { foot + v(0.0, 0.45, -0.35) } else { v(foot[0], foot[1] - 0.2, g - 0.1) };
        let [b, d] = wolf::paw_ops(cfg, c, f_, u_, sc, front, side, pads);
        ops.extend(b);
        det.extend(d);
    }
    // ---- tail: long and thick, nearly even to a rounded tip
    let (tpts, tu) = catmull(&TAIL.iter().copied().map(|V3([x, y, z])| v(x, y, g + z)).collect::<Vec<_>>(), 200);
    let tr = |q: f64| 0.8 - 0.42 * q; // tapering to the tuft
    for i in 0..tpts.len() - 1 {
        ops.push(add(Cone(tpts[i], tpts[i + 1], cfg.r_haft(tr(tu[i])), cfg.r_haft(tr(tu[i + 1]))), if i != 0 { 0.15 } else { 0.6 }));
    }
    ops.push(add(Sphere(tpts[tpts.len() - 1], cfg.r_haft(tr(1.0))), 0.1));
    let tip = tpts[tpts.len() - 1];
    let td = (tpts[tpts.len() - 1] - tpts[tpts.len() - 6]).unit();
    ops.push(add(Ellipsoid(tip + td * 0.75, v(0.8, 0.8, 1.25), frame_z(td)), 0.3)); // a teardrop tuft
    ops.push(add(Cone(tip + td * 1.5, tip + td * 2.35, 0.5, cfg.r_feature(0.22)), 0.25));
    // ---- head
    let (hc, h_r) = (s.head_c, s.head_r);
    ops.extend(vrock::scaled(man_head_ops(cfg, V3::default(), h_r), hc + (h_r * v(0.0, -0.95, -0.05)), 1.72));
    // ---- ruff of hackles round the neck and over the chest
    let pt = |q: V3| hc + (h_r * q);
    ops.push(add(Ellipsoid(pt(v(0.0, 1.6, 0.0)), v(2.3, 1.8, 2.4), h_r), 0.8)); // the mane round the head
    ops.push(add(Ellipsoid(v(0.0, -4.4, g + 8.2), v(2.3, 2.3, 2.4), M3::ID), 0.8));
    ops.push(add(Ellipsoid(v(0.0, -3.4, g + 6.2), v(1.5, 2.4, 1.2), M3::ID), 0.7)); // chest fringe
    for (ring, (rr0, yb, ln, n_)) in [(2.2, 0.3, 2.1, 19), (2.5, 0.9, 2.0, 17), (2.3, 1.6, 1.8, 15)].into_iter().enumerate() {
        // flame-shaped locks ringing the headdress
        for j in 0..n_ {
            let a = (-155.0 + 310.0 * j as f64 / (n_ as f64 - 1.0)).to_radians() + 0.09 * ring as f64;
            let rd = v(a.sin(), 0.0, a.cos());
            let b0 = pt(rd * rr0 + v(0.0, yb, 0.1));
            let dd = (h_r * (rd * 0.75 + v(0.0, 0.85, -0.3))).unit();
            let mid = b0 + dd * ln * 0.45 + (h_r * v(0.0, 0.0, -0.15));
            ops.push(add(Cone(b0, mid, 0.5, 0.42), 0.3));
            ops.push(add(Cone(mid, b0 + dd * ln, 0.42, cfg.r_feature(0.18)), 0.15));
        }
    }
    // ---- feathered wings rooted over the shoulder blades, raised half open
    let mut wing_ops = Vec::new();
    for sx in [-1.0, 1.0] {
        wing_ops.extend(feather_wing_ops(cfg, sx, v(sx * 1.1, -2.6, g + 10.4)));
    }
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 1.2, -2.5, g + 10.2), v(0.8, 1.0, 0.7), M3::ID), 0.5));
        // wing roots
    } // wing roots
    let n_body = ops.len();
    ops.extend(wing_ops);
    let mut f = Field::from_ops(&ops, h, 1.4);
    // ---- mane: thick lock fur round the headdress and over the chest (replacing the sine ridges)
    let regs = vec![
        Pelt::locks(
            cfg,
            &[(pt(v(0.0, 0.8, 0.2)), pt(v(0.0, 2.4, -0.6)), 2.6)],
            (h_r * v(0.0, 1.0, -0.5)).unit(),
            0.36,
            0.6,
            0.12,
            seed + 5,
        ),
        Pelt::locks(cfg, &[(v(0.0, -4.4, g + 8.6), v(0.0, -3.6, g + 6.2), 2.3)], v(0.0, 0.25, -1.0), 0.34, 0.6, 0.11, seed + 6),
        Pelt::locks(cfg, &[(tip + td * 0.3, tip + td * 1.9, 1.0)], td, 0.26, 0.4, 0.07, seed + 7),
    ];
    fur_pass(&mut f, &regs, &Pelt::clumps(&[], v(0.0, 0.0, -1.0), 0.3, 2.0, 0.0, seed + 8), &[], 0.9);
    // ---- coat: short and sleek, fine streaks (resin) over a faint ripple
    let (n1, n2) = (Arc::new(Noise3::new(1.6, seed)), Arc::new(Noise3::new(0.45, seed + 1)));
    f.map(|p, d| {
        let band = d.abs() < 0.5;
        let [xb, yb, zb] = p.0;
        let disp = cfg.pick(0.035, 0.05) * n1.at(p)
            + if cfg.fdm { 0.0 } else { 0.008 * (26.0 * (xb * 0.55 + zb * 0.85) + 2.5 * n2.at(v(xb, yb * 0.3, zb))).sin() };
        if band {
            d + disp
        } else {
            d
        }
    });
    f.apply_each(&det);
    f.apply_each(&ops[n_body..]);
    // keep everything above the ground plane
    f.map(|p, d| d.max(top_ - 0.6 - p[2]));
    let top = f.surface_point(v(-1.25, -2.85, g + 9.0), v(0.0, 0.0, 1.0), 4.0);
    let top = top.map(|top| (top[2] - top_) * SCALE); // -> info
    let m_body = f.to_solid()?;
    // ---- rocky ledge: a slab, a gnawed bone, grass tufts, pebbles
    let t = top_ + 0.1;
    let mut gops = vec![
        add(Ellipsoid(v(-6.6, 6.2, top_ + 0.4), v(3.0, 2.2, 1.6), rot(0.0, 8.0, 30.0)), 0.2),
        add(Ellipsoid(v(-8.2, 3.6, top_ + 0.2), v(1.6, 1.3, 1.1), rot(0.0, -10.0, 60.0)), 0.4),
        add(Ellipsoid(v(-5.0, 8.8, top_ + 0.1), v(1.3, 1.1, 0.8), rot(0.0, 0.0, 10.0)), 0.35),
        sub(Ellipsoid(v(-4.6, 4.8, top_ + 2.4), v(2.0, 2.0, 0.9), rot(0.0, 30.0, 30.0)), 0.2),
        sub(Cone(v(-9.4, 5.0, top_ + 2.2), v(-5.0, 8.6, top_ + 1.6), 0.16, 0.16), 0.05),
    ]; // weathered boulder; fractured face; crack
    let bc = v(-6.2, -6.6, t + 0.45); // gnawed bone
    let ba = v(1.0, -0.5, 0.0).unit();
    gops.push(add(Cone(bc - ba * 1.8, bc + ba * 1.8, cfg.r_haft(0.36), cfg.r_haft(0.32)), 0.1));
    for e in [-1.0, 1.0] {
        for o in [-1.0, 1.0] {
            gops.push(add(Sphere(bc + ba * e * 1.9 + v(-ba[1], ba[0], 0.0) * o * 0.3, cfg.r_haft(0.42)), 0.15));
        }
    }
    let mut rng = Rng::new(seed);
    for (cx, cy) in [(7.5, -6.0), (-9.0, -1.5), (4.0, -9.4)] {
        for _ in 0..9 {
            let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 0.8));
            let p0 = v(cx + r * a.cos(), cy + r * a.sin(), top_ - 0.2);
            let lean = rng.uniform(20.0, 45.0);
            let ln = rng.uniform(1.1, 1.8);
            let d = v(a.cos() * lean.to_radians().sin(), a.sin() * lean.to_radians().sin(), lean.to_radians().cos());
            gops.extend(parts::bezier_tube_ops(
                p0,
                p0 + v(0.0, 0.0, ln * 0.55) + d * ln * 0.15,
                p0 + d * ln,
                cfg.r_feature(0.3),
                cfg.r_feature(0.2),
                4,
                0.05,
            ));
        }
    }
    for (x, y, r) in [(9.4, 1.0, 0.7), (-2.0, -10.2, 0.6), (2.6, 10.4, 0.55)] {
        gops.push(add(Ellipsoid(v(x, y, top_), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    let oc = v(5.8, 7.0, top_ + 0.0); // a broken obelisk with glyph bands
    gops.push(add(Cuboid(oc + v(0.0, 0.0, 2.4), v(1.1, 1.1, 2.4), 0.1, rot(0.0, 4.0, 20.0)), 0.0));
    gops.push(sub(Ellipsoid(oc + v(1.0, 0.4, 5.2), v(1.6, 1.6, 1.2), rot(30.0, 0.0, 0.0)), 0.15)); // broken top
    let ro = rot(0.0, 4.0, 20.0);
    let oo = |x: f64, z: f64| oc + ro * v(x, -1.1, z);
    let n_o = ro * v(0.0, -1.0, 0.0);
    for x0 in [-0.5, 0.5] {
        // two columns of glyphs, each framed, the right one as a cartouche
        gops.push(sub(Cuboid(oo(x0, 2.3), v(0.42, 0.06, 1.95), 0.0, ro), 0.0));
        gops.push(add(Cuboid(oo(x0, 2.3) - n_o * 0.02, v(0.36, 0.08, 1.89), 0.05, ro), 0.0)); // sunk panel with a raised field
        for (r_, z) in arange(0.75, 4.0, 0.62).enumerate() {
            let kind = (r_ + (if x0 < 0.0 { 0 } else { 3 })) % 6;
            let q = oo(x0, z) - n_o * 0.06;
            let (ux, uz) = (ro * v(1.0, 0.0, 0.0), ro * v(0.0, 0.0, 1.0));
            if kind == 0 {
                // sun disc
                gops.push(sub(Sphere(q, 0.17), 0.02));
            } else if kind == 1 {
                // ankh
                gops.push(sub(Cone(q - uz * 0.22, q + uz * 0.02, 0.045, 0.045), 0.01));
                gops.push(sub(Ring(q + uz * 0.12, n_o.unit(), 0.09, 0.04), 0.01));
                gops.push(sub(Cone(q - ux * 0.13, q + ux * 0.13, 0.04, 0.04), 0.01));
            } else if kind == 2 {
                // water
                for zz in [-0.08, 0.08] {
                    gops.push(sub(Cone(q - ux * 0.22 + uz * zz, q + ux * 0.22 + uz * (zz + 0.04), 0.04, 0.04), 0.01));
                }
            } else if kind == 3 {
                // eye
                gops.push(sub(Ellipsoid(q, v(0.2, 0.06, 0.08), ro), 0.02));
                gops.push(sub(Cone(q - uz * 0.08, q - uz * 0.22 + ux * 0.1, 0.035, 0.035), 0.01));
            } else if kind == 4 {
                // bird
                gops.push(sub(Ellipsoid(q, v(0.18, 0.06, 0.09), ro * rot(0.0, -25.0, 0.0)), 0.02));
                gops.push(sub(Sphere(q + ux * 0.16 + uz * 0.1, 0.06), 0.01));
                gops.push(sub(Cone(q - uz * 0.05, q - uz * 0.22, 0.03, 0.03), 0.01));
            } else {
                gops.push(sub(Cone(q - uz * 0.22, q + uz * 0.2, 0.04, 0.04), 0.01));
                gops.push(sub(Ellipsoid(q + uz * 0.12 + ux * 0.07, v(0.07, 0.05, 0.12), ro), 0.01));
            }
        }
    }
    // sand drifts: banked against the obelisk and the boulder, and a rippled sheet out in front
    gops.push(add(Ellipsoid(oc + v(-1.0, -1.6, 0.0), v(2.6, 1.4, 0.75), rot(0.0, 0.0, 25.0)), 0.6));
    gops.push(add(Ellipsoid(v(-4.2, 3.8, top_), v(2.2, 1.3, 0.65), rot(0.0, 0.0, -30.0)), 0.6));
    gops.push(add(
        Displace(
            Ellipsoid(v(-8.0, -2.6, top_ - 0.05), v(3.4, 2.6, 0.45), rot(0.0, 0.0, 20.0)),
            |p: V3| 0.05 * (6.0 * (0.8 * p[0] + 0.6 * p[1])).sin(),
            0.06,
        ),
        0.6,
    ));
    let mut gf = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    gf.map(|p, d| d.max(top_ - 0.6 - p[2]));
    let h50 = base_dims(DIAM).1;
    let fig = gf.to_solid()?.union(&m_body).scale(SCALE, SCALE, SCALE).translate(0.0, 0.0, h50 - SCALE * top_);
    let base = textured_base(DIAM, Style::Rocky, seed, cfg)?;
    let solid = base.union(&fig);
    Ok(Built { pieces: vec![("", solid)], info: top.map(|t| ("top", t)).into_iter().collect() })
}

//! Gynosphinx, Large, 50 mm base: a lion-bodied sphinx with the serene head of a woman and great
//! feathered wings, crouched watchful on a desert ruin with one forepaw raised, her calm face framed by a
//! heavy fall of braided hair under a jewelled circlet with a rearing cobra on the brow.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{rot, v, M3, V3};
use crate::kits::fur::catmull;
use crate::kits::monster::num::FieldExt;
use crate::kits::monster::sheet::Band;
use crate::kits::monster::{bugbear, lion, parts, vrock, wolf};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Op, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const SCALE: f64 = 1.9;
const TAIL: &[V3] = &[v(0.0, 7.2, 9.0), v(0.3, 9.4, 9.4), v(0.8, 11.0, 8.6), v(1.4, 11.6, 7.0), v(2.0, 11.0, 5.8)];

/// A woman's serene head with long beaded braids under a jewelled circlet (local -Y forward). Returns ops.
fn woman_head_ops(cfg: &Cfg, c: V3, rm: M3) -> Vec<Op> {
    let p = |q: V3| c + rm * q;
    let e = |q: V3, r: V3| Ellipsoid(p(q), r, rm);
    let mut ops = vec![
        add(e(v(0.0, 0.1, 0.3), v(1.15, 1.35, 1.4)), 0.0),
        add(e(v(0.0, -0.75, -0.45), v(0.88, 0.9, 0.98)), 0.5),
        add(e(v(0.0, -1.42, 0.42), v(0.8, 0.26, 0.18)), 0.25),
        add(Cone(p(v(0.0, -1.6, 0.3)), p(v(0.0, -1.85, -0.35)), 0.16, 0.22), 0.12),
        add(e(v(0.0, -1.55, -0.72), v(0.36, 0.17, 0.13)), 0.1),
        sub(Cone(p(v(-0.3, -1.72, -0.72)), p(v(0.3, -1.72, -0.72)), 0.045, 0.045), 0.03),
        add(e(v(0.0, -1.25, -1.12), v(0.42, 0.32, 0.3)), 0.2),
    ]; // cranium; face, tapering to the chin; fine brow; slender straight nose; full lips; mouth line; rounded chin
    for sx in [-1.0, 1.0] {
        ops.push(sub(e(v(sx * 0.4, -1.42, 0.12), v(0.26, 0.16, 0.14)), 0.06)); // almond socket
        ops.push(add(Sphere(p(v(sx * 0.4, -1.32, 0.1)), 0.15), 0.03)); // eye
        ops.push(add(e(v(sx * 0.62, -0.95, -0.35), v(0.3, 0.28, 0.32)), 0.25)); // cheekbone
    }
    // hair: a mass over the crown, falling behind the ears
    ops.push(add(e(v(0.0, 0.35, 0.55), v(1.35, 1.5, 1.25)), 0.3));
    for sx in [-1.0, 1.0] {
        ops.push(add(e(v(sx * 1.15, 0.0, -0.5), v(0.4, 0.9, 1.4)), 0.3)); // side falls over the ears
        for j in 0..2 {
            // long beaded braids falling over the chest
            let x0 = sx * (0.95 + 0.3 * j as f64);
            let pts = (0..4)
                .map(|i| p(v(x0, -0.6 - 0.1 * j as f64, -0.6 - 0.6 * i as f64)) + rm * v(0.0, -0.1 * i as f64, 0.0))
                .collect::<Vec<_>>();
            for i in 0..3 {
                ops.push(add(Cone(pts[i], pts[i + 1], cfg.r_feature(0.26), cfg.r_feature(0.24)), 0.1));
                ops.push(add(Sphere((pts[i] + pts[i + 1]) / 2.0, cfg.r_feature(0.3)), 0.04));
                // bead / plait knot
            }
            ops.push(add(
                Cone(pts[pts.len() - 1], pts[pts.len() - 1] + rm * v(0.0, 0.0, -0.5), cfg.r_feature(0.32), cfg.r_feature(0.24)),
                0.05,
            )); // end cap
        }
    }
    // jewelled circlet with a central jewel and the uraeus
    ops.push(add(e(v(0.0, 0.1, 0.95), v(1.3, 1.45, 0.16)), 0.08));
    ops.push(add(Sphere(p(v(0.0, -1.45, 0.85)), cfg.r_feature(0.22)), 0.04));
    ops.push(add(Cone(p(v(0.0, -1.45, 1.0)), p(v(0.0, -1.65, 1.6)), cfg.r_feature(0.2), cfg.r_feature(0.18)), 0.05));
    ops.push(add(e(v(0.0, -1.7, 1.7), v(0.26, 0.13, 0.22)), 0.05));
    ops
}

/// Feathered wing: arm bones, coverts, secondaries and a fan of primaries. Returns ops.
fn feather_wing_ops(sx: f64, sh: V3) -> Vec<Op> {
    let z = |x: f64, y: f64, zz: f64| sh + v(sx * x, y, zz);
    let (el, wr, hd) = (z(2.6, 1.4, 1.5), z(5.0, 0.8, 3.1), z(6.9, 0.2, 4.6));
    let span = (hd - wr).unit();
    let nrm = span.cross(v(0.0, 1.0, -0.6)).unit() * sx;
    let mut back = nrm.cross(span).unit() * sx;
    if back[1] < 0.0 {
        back = -back;
    }
    let mut ops = vec![add(Cone(sh, el, 0.62, 0.48), 0.3), add(Cone(el, wr, 0.48, 0.38), 0.2), add(Cone(wr, hd, 0.38, 0.28), 0.15)];
    let hh = 0.17;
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
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1471;
    let dd = 25.0;
    let (_, top_, _) = base_dims(dd);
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
    // ---- head
    let (hc, h_r) = (s.head_c, s.head_r);
    ops.extend(vrock::scaled(woman_head_ops(cfg, V3::default(), h_r), hc + (h_r * v(0.0, -0.7, -0.1)), 1.5));
    // ---- ruff of hackles round the neck and over the chest
    let pt = |q: V3| hc + (h_r * q);
    ops.push(add(Ellipsoid(pt(v(0.0, 1.6, 0.0)), v(2.3, 1.8, 2.4), h_r), 0.8)); // the mane round the head
    ops.push(add(Ellipsoid(v(0.0, -4.4, g + 8.2), v(2.3, 2.3, 2.4), M3::ID), 0.8));
    ops.push(add(Ellipsoid(v(0.0, -3.4, g + 6.2), v(1.5, 2.4, 1.2), M3::ID), 0.7)); // chest fringe

    // ---- feathered wings rooted over the shoulder blades, raised half open
    let mut wing_ops = Vec::new();
    for sx in [-1.0, 1.0] {
        wing_ops.extend(feather_wing_ops(sx, v(sx * 1.1, -2.6, g + 10.4)));
    }
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 1.2, -2.5, g + 10.2), v(0.8, 1.0, 0.7), M3::ID), 0.5));
        // wing roots
    } // wing roots
    let n_body = ops.len();
    ops.extend(wing_ops);
    let mut f = Field::from_ops(&ops, h, 1.4);
    let mc = hc;
    f.map(|p, d| {
        let near = d.abs() < 0.6 && p[1] < -1.0 && p[1] > -7.0 && p[2] > g + 5.0;
        let xs = p[0];
        let ys = p[1];
        let zs = p[2];
        let ang = (zs - (mc[2] + 0.3)).atan2(xs - mc[0]);
        let rad = (zs - (mc[2] + 0.3)).hypot(xs - mc[0]);
        let locks = 0.12 * (14.0 * ang + 0.8 * ys).sin() * (rad / 3.0).clamp(0.0, 1.0);
        if near {
            d + locks
        } else {
            d
        }
    });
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
    // ---- tail tuft
    let tip = tpts[tpts.len() - 1];
    let td = (tpts[tpts.len() - 1] - tpts[tpts.len() - 6]).unit();
    f.add(Ellipsoid(tip + td * 0.6, v(0.9, 0.9, 0.9), M3::ID), 0.3);
    let mut rngs = Rng::new(seed + 3);
    for _ in 0..7 {
        let d = (td + V3(std::array::from_fn(|_| rngs.normal(0.0, 1.0))) * 0.35).unit();
        f.add(Cone(tip + td * 0.5, tip + td * 0.5 + d * rngs.uniform(1.3, 1.9), cfg.r_feature(0.36), cfg.r_feature(0.26)), 0.15);
    }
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
    for j in 0..4 {
        gops.push(sub(
            Cuboid(oc + rot(0.0, 0.0, 20.0) * v(0.0, -1.12, 0.8 + 0.9 * j as f64), v(0.8, 0.08, 0.1), 0.0, rot(0.0, 4.0, 20.0)),
            0.02,
        ));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    gf.map(|p, d| d.max(top_ - 0.6 - p[2]));
    let h50 = base_dims(DIAM).1;
    let fig = gf.to_solid()?.union(&m_body).scale(SCALE, SCALE, SCALE).translate(0.0, 0.0, h50 - SCALE * top_);
    let base = textured_base(DIAM, Style::Rocky, seed, cfg)?;
    let solid = base.union(&fig);
    Ok(Built { pieces: vec![("", solid)], info: top.map(|t| ("top", t)).into_iter().collect() })
}

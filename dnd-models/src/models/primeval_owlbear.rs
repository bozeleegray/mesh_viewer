//! Primeval Owlbear, Large, 50 mm base: an old, hulking owlbear on all fours, both forepaws planted on a
//! toppled standing stone, a tall crest of blade feathers down its spine and two broken spear shafts in its flank.
//! Described in `detailed/primeval_owlbear.py`. x > 0 is its left side.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::fur::{Cap, Coat, LockFur, fur_pass};
use crate::kits::limbs::FlatCone;
use crate::kits::owlbear::{FeatherFur, Head, foreleg, forepaw, hindfoot, hindleg};
use crate::kits::parts::surface_groove;
use crate::kits::place::Local;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Sphere, add, ops_bounds, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
const SEED: u64 = 1152;

fn lerp(a: V3, b: V3, t: f64) -> V3 {
    a + (b - a) * t
}

/// Blade feathers standing in a row down the spine, raked back, longest over the shoulder hump, with a shorter row on
/// either side. Each is rooted below the surface.
fn crest(cfg: &Cfg, f: &mut Field, h: f64, head_y: f64) {
    let t = cfg.pick(0.85, 1.2);
    let rows = [(0.0, head_y + 4.0, 13.0, 11, 1.0), (-2.3, -5.0, 10.5, 7, 0.6), (2.3, -5.0, 10.5, 7, 0.6)];
    // find every root before adding any blade, so that blades do not stack
    let mut roots = Vec::new();
    for (x, y0, y1, n, scale) in rows {
        roots.extend(linspace(y0, y1, n).filter_map(|y| Some((x, f.surface_point(v(x, y, h + 14.0), UP, 50.0)?, scale))));
    }
    for (x, p, scale) in roots {
        let y = p[1];
        let ln = scale * (3.2 + 4.6 * (-((y + 1.5) / 7.5).powi(2)).exp());
        let d = v(x * 0.12, 0.75, 0.68).unit();
        let root = p - d * 1.4 + v(0.0, 0.0, -0.5);
        let mid = p + d * ln * 0.5;
        let tip = mid + (d + v(0.0, 0.45, -0.3)).unit() * ln * 0.5;
        let side = v(1.0, 0.0, 0.0);
        let w = 0.6 + 0.4 * scale;
        f.add(FlatCone::new(root, mid, 1.25 * w, w, t, side.cross(d)).rounded(0.3 * t), 0.3);
        f.add(FlatCone::new(mid, tip, w, cfg.r_feature(0.2), t, side.cross(tip - mid)).rounded(0.3 * t), 0.1);
        // resin: a raised quill and slanting barb grooves on both faces (too fine for FDM)
        if !cfg.fdm {
            let across = side.cross(d).unit();
            for face in [-1.0, 1.0] {
                let off = side * face * t * 0.5;
                f.add(Cone(root + off, mid + off + (tip - mid).unit() * ln * 0.25, 0.22, 0.14), 0.04);
                for u in [0.25, 0.5, 0.75] {
                    let c = lerp(p, tip, u * 0.85);
                    for side_of in [-1.0, 1.0] {
                        f.sub(Cone(c + off * 1.15, c + off * 1.15 + d * 0.9 + across * side_of * 0.9, 0.11, 0.11), 0.02);
                    }
                }
            }
        }
    }
}

/// Two old spear shafts snapped off in the left flank and hump.
fn broken_spears(cfg: &Cfg, f: &mut Field, h: f64) {
    let r = cfg.r_feature(0.75);
    for (o, d, ln) in [(v(2.0, 1.0, h + 24.0), v(1.0, 0.25, 0.62), 9.5), (v(2.0, 7.5, h + 18.0), v(1.0, 0.55, 0.45), 7.8)] {
        let d = d.unit();
        let Some(p) = f.surface_point(o, d, 30.0) else {
            continue;
        };
        let end = p + d * ln;
        f.add(Cone(p - d * 1.5, end, r, r), 0.15);
        f.add(Sphere(p + d * 0.2, r + 0.35), 0.7); // puckered scar around the shaft
        let u = d.cross(UP).unit();
        for (off, ex) in [(u * r * 0.45, 1.5), (-u * r * 0.5, 0.8)] {
            // splintered break
            f.add(Cone(end + off - d * 0.3, end + off * 1.3 + d * ex, r * 0.6, cfg.r_feature(0.2)), 0.08);
        }
        for s in [0.55, 0.68] {
            // old binding
            let c = p + d * ln * s;
            f.add(Cone(c, c + d * 0.45, r + 0.22, r + 0.22), 0.05);
        }
    }
}

/// The toppled standing stone: a long, squared-off boulder lying across the front, with worn carvings, a crack and moss.
fn stone(cfg: &Cfg, g: f64) -> Result<Manifold> {
    let a = v(-15.0, -11.0, g + 3.4);
    let b = v(13.5, -15.0, g + 3.4);
    let axis = (b - a).unit();
    let across = UP.cross(axis);
    let m = M3([axis, across, UP]);
    let ln = (b - a).len();
    let mid = (a + b) * 0.5;
    let ops = vec![
        add(Cuboid(mid, v(ln / 2.0, 3.7, 3.7), 1.1, m), 0.0),
        add(Cuboid(a + axis * ln * 0.44 + v(0.0, 0.0, 0.2), v(ln * 0.3, 4.1, 3.9), 1.3, m), 0.3),
        sub(Cuboid(b + axis * 1.0 + v(0.0, 0.0, 4.0), v(3.0, 7.0, 2.2), 0.3, m * rot(0.0, 32.0, 0.0)), 0.15),
        sub(Cuboid(a - axis * 0.8 + v(0.0, -4.0, 3.2), v(2.6, 2.6, 2.2), 0.3, m * rot(25.0, -30.0, 0.0)), 0.15),
    ];

    let lo = v(-21.0, -21.0, g - 1.0);
    let hi = v(20.0, -4.0, g + 10.0);
    let mut f = Field::new(lo, hi, cfg.vox(0.14));
    f.apply_ops(&ops);
    let noise = Noise3::new(2.3, SEED);
    f.map(|p, d| d + 0.28 * noise.at(p)); // weathered faces
    let front = if across[1] > 0.0 { -across } else { across }; // the face turned to -Y
    // banded grooves round the stone near both ends
    for t in [0.07, 0.14, 0.87, 0.93] {
        let c = a + axis * ln * t;
        let ring = linspace(-0.6, 3.4, 18).map(|q| c + (front * q.cos() + UP * q.sin())).collect::<Vec<_>>();
        for w in ring.windows(2) {
            surface_groove(&mut f, c, w[0] - c, w[1] - c, cfg.pick(0.28, 0.45), 0.2, 3, 0.0);
        }
    }
    // a carved spiral on the front face
    let c = a + axis * ln * 0.5;
    let (step, end) = if cfg.fdm { (0.34, 2.4 * PI) } else { (0.2, 4.6 * PI) }; // FDM: fewer, wider turns
    let way = |q: f64| axis * (step * q * q.cos()) + UP * (step * q * q.sin() - 0.2) + front * 4.3;
    let pts: Vec<V3> = linspace(0.3, end, 60).map(way).collect();
    for w in pts.windows(2) {
        surface_groove(&mut f, c, w[0], w[1], cfg.pick(0.28, 0.42), 0.22, 3, 0.0);
    }
    // a crack
    for (t0, t1, z0, z1) in [(0.68, 0.71, 4.5, 1.5), (0.71, 0.69, 1.5, -0.5), (0.69, 0.73, -0.5, -3.0)] {
        let p0 = a + axis * ln * t0 + front * 4.0 + v(0.0, 0.0, z0);
        let p1 = a + axis * ln * t1 + front * 4.0 + v(0.0, 0.0, z1);
        for u in linspace(0.0, 1.0, 6) {
            let q = lerp(p0, p1, u);
            let o = a + axis * (q - a).dot(axis);
            if let Some(s) = f.surface_point(o, (q - o).unit(), 12.0) {
                f.sub(Sphere(s, cfg.pick(0.34, 0.5)), 0.1);
            }
        }
    }
    // moss patches
    let mut rng = Rng::new(SEED);
    for t in [0.02, 0.27, 0.33, 0.66, 0.98] {
        let o = a + axis * ln * t;
        for _ in 0..9 {
            let d = v(rng.normal(0.0, 0.45), rng.normal(0.0, 0.45), 1.0).unit();
            if let Some(s) = f.surface_point(o, d, 12.0) {
                f.add(Sphere(s - d * 0.35, rng.uniform(0.55, 0.9)), 0.25);
            }
        }
    }
    f.map(|p, d| d.max(g - 0.6 - p[2]));
    f.to_solid()
}

/// A horned beast skull lying on the ground, muzzle toward -Y.
fn skull_ops(cfg: &Cfg, c: V3) -> Vec<Op> {
    let p = |x: f64, y: f64, z: f64| c + v(x, y, z);
    let mut ops = vec![
        add(Ellipsoid(p(0.0, 0.4, 0.0), v(1.9, 2.0, 1.6), M3::ID), 0.0),
        add(Cone(p(0.0, -0.6, -0.1), p(0.0, -3.6, -0.7), 1.3, 0.8), 0.6),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(sub(Sphere(p(sx * 1.1, -1.4, 0.75), 0.65), 0.1));
        ops.push(add(Cone(p(sx * 1.3, 0.4, 0.6), p(sx * 3.2, 0.8, 0.5), cfg.r_feature(0.75), cfg.r_feature(0.55)), 0.3));
        ops.push(add(Cone(p(sx * 3.2, 0.8, 0.5), p(sx * 3.9, -0.6, 1.4), cfg.r_feature(0.55), cfg.r_feature(0.28)), 0.1));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, _) = base_dims(DIAM);
    let g = h + 0.15;
    // torso: a long, low back rising to a towering shoulder hump
    let mut ops = vec![
        add(Ellipsoid(v(0.0, 10.5, h + 16.0), v(8.0, 6.8, 6.8), M3::ID), 0.0),
        add(Ellipsoid(v(0.0, 6.0, h + 18.0), v(7.6, 6.6, 6.6), rot(-18.0, 0.0, 0.0)), 2.5),
        add(Ellipsoid(v(0.0, 0.5, h + 20.0), v(9.2, 7.6, 8.0), rot(-20.0, 0.0, 0.0)), 2.5),
        add(Ellipsoid(v(0.0, -5.0, h + 21.0), v(7.6, 4.6, 6.2), rot(-20.0, 0.0, 0.0)), 2.2),
        add(Ellipsoid(v(0.0, -2.5, h + 25.0), v(10.2, 6.0, 5.6), M3::ID), 2.5),
        add(Ellipsoid(v(0.0, -0.8, h + 27.5), v(6.8, 6.0, 5.6), rot(-20.0, 0.0, 0.0)), 2.5),
        add(Ellipsoid(v(0.0, -8.0, h + 25.0), v(6.0, 5.2, 5.2), rot(12.0, 0.0, 0.0)), 2.5),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 8.2, -4.0, h + 22.5), v(4.3, 5.0, 5.6), rot(15.0, 0.0, 0.0)), 2.0)); // shoulders
    }
    let head_c = v(0.0, -12.4, h + 25.6);
    let head_r = rot(5.0, 0.0, 0.0) * rot(0.0, -6.0, 0.0) * rot(0.0, 0.0, -11.0);
    let head = Head(Local::new(head_c, head_r, 1.34));
    let (head_body, mut det) = head.ops(cfg);
    ops.extend(head_body);
    // hind legs on long plantigrade feet
    let mut legs = Vec::new();
    for (sx, dy) in [(-1.0, 0.8), (1.0, -1.2)] {
        let j = [v(sx * 5.8, 10.8, h + 15.0), v(sx * 8.0, 5.2 + dy, h + 9.0), v(sx * 8.4, 11.0 + dy, g + 2.6)];
        legs.push(j);
        ops.extend(hindleg(&j, sx));
        let (b, dd) = hindfoot(cfg, v(sx * 8.5, 12.4 + dy, g - 0.15), v(sx * 0.14, -1.0, 0.0), sx, 1.18);
        ops.extend(b);
        det.extend(dd);
    }
    // forelimbs: bowed, elbows out, paws on the stone
    let mut arms = Vec::new();
    for (sx, lift) in [(-1.0, 0.0), (1.0, 0.4)] {
        let yy = if sx < 0.0 { -11.6 } else { -14.4 }; // follow the slant of the stone
        let j = [v(sx * 8.4, -4.0, h + 22.5), v(sx * 12.4, -3.0, h + 16.0), v(sx * 11.0, yy + 2.6, h + 10.8 + lift)];
        let pc = v(sx * 10.6, yy - 0.2, g + 8.3 + lift);
        arms.push((j, pc));
        ops.extend(foreleg(&j, v(sx * 0.25, 0.8, -0.6)));
        for (a, bb) in [(j[0], j[1]), (j[1], j[2])] {
            // thicker than the Owlbear's arms
            ops.push(add(Cone(a, bb, 3.9, 3.0), 1.0));
        }
        let (b, dd) = forepaw(cfg, pc, v(sx * 0.12, -1.0, -0.12), v(0.0, -0.12, 1.0), 1.55, 1.12);
        ops.extend(b);
        det.extend(dd);
    }
    ops.push(add(Ellipsoid(v(0.0, 16.6, h + 16.0), v(1.6, 1.4, 1.4), M3::ID), 1.4)); // stub tail
    let ((lo, hi), (dlo, dhi)) = (ops_bounds(&ops), ops_bounds(&det));
    let room = v(3.0, 3.0, 9.0); // for the crest and the spear shafts
    let mut f = Field::new(lo.min(dlo) - V3::splat(1.5), hi.max(dhi) + V3::splat(1.5) + room, cfg.vox(0.165));
    f.apply_ops(&ops);
    // feathers on the head, neck and breast, fur elsewhere
    let l = &head.0;
    let feathers = |a: V3, b: V3, r: f64, flow: V3, w: f64, l: f64, amp: f64, k: u64| -> Box<dyn Coat> {
        Box::new(FeatherFur::new(vec![(a, b, r)], flow, w, l, amp, SEED + k))
    };
    // the same locks on both printers
    let locks = |caps: Vec<Cap>, flow: V3, w: f64, l: f64, amp: f64, k: u64| LockFur::new(&Cfg::default(), caps, flow, w, l, amp, SEED + k);
    let fur = |caps: Vec<Cap>, flow: V3, w: f64, l: f64, amp: f64, k: u64| -> Box<dyn Coat> { Box::new(locks(caps, flow, w, l, amp, k)) };
    let arm = |a: f64, b: f64, r: f64| arms.iter().map(|(j, _)| (lerp(j[0], j[1], a), lerp(j[1], j[2], b), r)).collect::<Vec<Cap>>();
    let leg = |a: usize, b: usize, r: f64| legs.iter().map(|j| (j[a], j[b], r)).collect::<Vec<Cap>>();
    let flanks = [-1.0, 1.0].map(|sx| (v(sx * 8.0, 0.0, h + 22.0), v(sx * 7.0, 8.0, h + 14.0), 5.0)).into();
    let paws = arms.iter().map(|(j, pc)| (j[2], *pc, 2.9)).collect();
    let feet = legs.iter().map(|j| (j[2] + v(0.0, 0.0, -1.5), j[2] + v(0.0, -7.0, -1.6), 2.5)).collect();
    let regions = [
        feathers(l.c + l.r * v(0.0, -1.0, 3.0), l.c + l.r * v(0.0, 3.5, 2.0), 5.0, l.r * v(0.0, 1.0, -0.15), 0.85, 0.75, 0.15, 0), // crown
        feathers(l.c + l.r * v(0.0, 4.0, -1.0), v(0.0, -2.0, h + 28.0), 5.4, v(0.0, 1.0, -0.4), 1.25, 1.15, 0.24, 1), // nape and ruff
        feathers(v(0.0, -11.0, h + 20.0), v(0.0, -6.0, h + 14.5), 5.6, v(0.0, 0.35, -1.0), 1.55, 1.35, 0.3, 2),       // throat and breast
        fur(vec![(v(0.0, -0.5, h + 30.0), v(0.0, 9.0, h + 23.0), 6.0)], v(0.0, 0.8, -0.55), 0.65, 2.4, 0.36, 3),      // back
        fur(flanks, v(0.0, 0.5, -1.0), 0.6, 2.2, 0.34, 4),
        fur(arm(0.1, 0.0, 4.4), v(0.0, 0.4, -1.0), 0.55, 1.8, 0.3, 5),
        fur(arm(1.0, 0.75, 4.0), v(0.0, 0.7, -0.7), 0.6, 2.3, 0.36, 6),
        fur(paws, v(0.0, -1.0, -0.3), 0.3, 0.5, 0.06, 7),
        fur(leg(0, 1, 5.0), v(0.0, 0.35, -1.0), 0.55, 1.9, 0.32, 8),
        fur(leg(1, 2, 3.0), v(0.0, 0.2, -1.0), 0.4, 0.9, 0.14, 9),
        fur(feet, v(0.0, 0.0, -1.0), 0.28, 0.4, 0.05, 10),
    ];
    let body_fur = locks(vec![], v(0.0, 0.4, -1.0), 0.55, 1.8, 0.28, 11);
    fur_pass(&mut f, &regions, &body_fur, &[head.quiet()], 1.0);
    det.iter().for_each(|op| f.apply_op(op));
    head.details(cfg, &mut f);
    crest(cfg, &mut f, h, head_c[1]);
    broken_spears(cfg, &mut f, h);
    f.map(|p, d| d.max(h - 0.6 - p[2]));
    let head_top = f.surface_point(head_c, UP, 40.0).ok_or("no crown")?[2] - h;
    // the ground: the stone, the skull and a few rocks
    let mut rng = Rng::new(SEED);
    let mut gops = skull_ops(cfg, v(17.0, -4.0, g + 1.3));
    for (x, y) in [(-17.0, -2.0), (17.5, 7.0), (-13.0, 15.0), (2.0, 20.0), (13.0, 17.0)] {
        let rad = v(rng.uniform(1.3, 2.1), rng.uniform(1.1, 1.7), rng.uniform(0.8, 1.2));
        gops.push(add(Ellipsoid(v(x, y, h + 0.1), rad, rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.2));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.6);
    ground.map(|p, d| d.max(h - 0.6 - p[2]));
    let m = textured_base(DIAM, Style::Earth, SEED, cfg)?.union(&stone(cfg, g)?).union(&ground.to_solid()?).union(&f.to_solid()?);
    Ok(Built { info: vec![("head_top", head_top)], ..m.into() })
}

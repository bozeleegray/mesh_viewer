//! Blink Dog, Medium, 25 mm base: a lean, long-legged fey hound standing alert on a mossy stone,
//! head raised and turned, tall pricked ears, caught in the moment of blinking in: its hindquarters and
//! tail are still wrapped in the teleport, a spiral of three shimmering ribbons that rises from the ground,
//! winds round the haunches and flicks off the tail tip, strewn with four-point star sparkles.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{frame, linspace, rot, v, M3, UP, V3};
use crate::kits::fur::{fur_pass, surface_details, Cap, LockFur};
use crate::kits::limbs::FlatCone;
use crate::kits::membrane::{membrane_ops, polyline};
use crate::kits::parts::bezier_tube_ops;
use crate::kits::quadruped::{foreleg, hindleg, wolf_paw};
use crate::kits::wolf::head_ops;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Op, Sphere};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

/// Tall upright ears, broad at the base, cupped forward with a ridge of guard hair inside.
fn pricked_ear_ops(cfg: &Cfg, c: V3, r: M3, s: f64) -> Vec<Op> {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let cs = c;
    let p = |q: V3| cs + r * q * s;
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let b0 = p(v(sx * 0.85, 0.35, 1.2));
        let tip = p(v(sx * 1.45, 0.75, 3.9));
        let opening = r * v(sx * 0.35, -1.0, 0.1).unit();
        let side = opening.cross(tip - b0);
        let t = fp(0.7, 1.15);
        ops.push(add(FlatCone::new(b0, tip, 1.0 * s, rf(0.2 * s), t, side).rounded(0.3 * t), 0.25 * s));
        // a rounded tip, not a flat cut
        ops.push(add(Sphere(tip - (tip - b0).unit() * 0.12 * s, t * 0.5), 0.08 * s));
        ops.push(add(Ellipsoid(b0 + r * v(0.0, 0.25, -0.2) * s, v(0.72, 0.6, 0.55) * s, r), 0.25 * s));
        let cut = opening * (t * 0.5 + 0.1 * s);
        ops.push(sub(
            FlatCone::new(b0 + (tip - b0) * 0.12 + cut, b0 + (tip - b0) * 0.82 + cut, 0.68 * s, 0.12 * s, 0.6 * s, side),
            0.15 * s,
        ));
        let ax = (tip - b0).unit();
        let wv = (side - ax * side.dot(ax)).unit();
        for o in [-0.2, 0.2] {
            let q0 = b0 + ax * 0.25 * s + wv * o * s + opening * 0.08 * s;
            ops.extend(bezier_tube_ops(
                q0,
                q0 + ax * 0.5 * s,
                q0 + ax * 0.95 * s - wv * o * 0.4 * s,
                rf(0.17),
                rf(0.15),
                5,
                0.05,
            ));
        }
    }
    ops
}

/// A four-point star sparkle: two crossed flattened spindles through c, facing n_axis.
fn star_ops(cfg: &Cfg, c: V3, n_axis: V3, r: f64, rng: &mut Rng) -> Vec<Op> {
    let rf = |r| cfg.r_feature(r);
    let (u, vs, _) = frame(n_axis.unit(), UP);
    let a = rng.uniform(0.0, PI);
    let d1 = u * a.cos() + vs * a.sin();
    let d2 = u * -a.sin() + vs * a.cos();
    let mut ops = vec![add(Sphere(c, rf(0.32 * r)), 0.0)];
    for (d, ln) in [(d1, 1.0), (d2, 0.75)] {
        ops.push(add(Cone(c - d * r * ln, c, cfg.tip(0.08), rf(0.3 * r)), 0.1));
        ops.push(add(Cone(c, c + d * r * ln, rf(0.3 * r), cfg.tip(0.08)), 0.1));
    }
    ops
}

/// The solid without its parts of up to 0.5 mm3.
fn without_flecks(m: Manifold) -> Manifold {
    Manifold::batch_union(&m.decompose().into_iter().filter(|q| q.volume() > 0.5).collect::<Vec<_>>())
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 4471;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let hs = cfg.vox(0.095);
    let g = h + 0.15;
    // head up and turned to its right
    let (hc, hr) = (v(-0.5, -6.1, g + 16.9), rot(-14.0, 0.0, -18.0));
    let at = |q: [[f64; 3]; 4]| q.map(|q| v(q[0], q[1], g + q[2]));
    // fore paws up on the stone
    let rf_leg = at([[-1.45, -4.0, 11.4], [-1.45, -2.7, 8.4], [-1.45, -3.3, 3.1], [-1.45, -3.8, 1.7]]);
    let lf_leg = at([[1.45, -4.0, 11.4], [1.5, -2.6, 8.4], [1.5, -3.0, 3.1], [1.5, -3.5, 1.7]]);
    let lh_leg = at([[1.45, 5.8, 11.6], [1.65, 3.9, 7.6], [1.6, 7.0, 3.8], [1.55, 6.5, 0.85]]);
    let rh_leg = at([[-1.45, 5.8, 11.6], [-1.65, 4.1, 7.5], [-1.6, 7.2, 3.7], [-1.55, 6.8, 0.85]]);
    let mut rng = Rng::new(SEED);
    let (mut ops, mut det): (Vec<Op>, Vec<Op>) = (Vec::new(), Vec::new());

    // torso: slim deep chest, tuck-up, light loin
    ops.extend([
        add(Ellipsoid(v(0.0, -1.5, g + 11.7), v(1.9, 3.7, 3.0), rot(-6.0, 0.0, 0.0)), 0.0),
        add(Ellipsoid(v(0.0, -3.2, g + 10.3), v(1.35, 2.0, 1.9), M3::ID), 0.9),
        add(Ellipsoid(v(0.0, -4.2, g + 11.3), v(1.3, 1.15, 1.45), M3::ID), 0.7),
        add(Ellipsoid(v(0.0, -2.3, g + 14.1), v(1.3, 2.1, 0.9), M3::ID), 0.8),
        add(Ellipsoid(v(0.0, 1.6, g + 11.8), v(1.7, 1.9, 1.95), rot(18.0, 0.0, 0.0)), 0.9),
        add(Ellipsoid(v(0.0, 3.3, g + 13.0), v(1.45, 2.5, 1.4), M3::ID), 0.9),
        add(Ellipsoid(v(0.0, 5.8, g + 12.8), v(1.75, 2.2, 1.9), rot(-10.0, 0.0, 0.0)), 0.9),
    ]);
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 1.3, -2.7, g + 12.4), v(0.8, 1.85, 2.5), rot(-25.0, 0.0, 0.0)), 0.7));
        ops.push(add(Ellipsoid(v(sx * 1.35, 5.4, g + 10.6), v(0.95, 2.2, 2.4), rot(24.0, 0.0, 0.0)), 0.8));
    }

    // neck: long and raised

    let nape = hc + hr * v(0.0, 1.4, -0.1);
    let root = v(0.0, -3.4, g + 13.2);
    ops.extend(bezier_tube_ops(root, root.lerp(nape, 0.5) + v(0.0, -0.3, 0.2), nape, 1.75, 1.35, 7, 0.7));
    // chest bib
    ops.push(add(Ellipsoid(v(0.0, -4.6, g + 12.0), v(1.4, 1.1, 1.4), M3::ID), 0.7));

    // legs
    ops.extend(foreleg(cfg, &rf_leg));
    ops.extend(foreleg(cfg, &lf_leg));
    ops.extend(hindleg(cfg, &lh_leg));
    ops.extend(hindleg(cfg, &rh_leg));
    // fore paws on the stone
    for (leg, front, side) in [(&rf_leg, true, -1.0), (&lf_leg, true, 1.0), (&lh_leg, false, 1.0), (&rh_leg, false, -1.0)] {
        let c = v(leg[3][0], leg[3][1] - 0.2, g - 0.1 + if front { 1.35 } else { 0.0 });
        let (b, d) = wolf_paw(cfg, c, v(0.0, -1.0, 0.0), UP, 0.95, front, side, false);
        ops.extend(b);
        det.extend(d);
    }

    // tail: slim, raised in a curve as it whips through the blink
    let tail = [v(0.0, 7.6, g + 13.3), v(0.6, 9.4, g + 13.9), v(1.4, 10.4, g + 15.8), v(1.6, 10.0, g + 17.6)];
    ops.extend(bezier_tube_ops(tail[0], v(0.2, 8.6, g + 13.4), tail[1], 0.8, 0.85, 6, 0.3));
    ops.extend(bezier_tube_ops(tail[1], v(1.1, 10.2, g + 14.6), tail[2], 0.85, 0.75, 6, 0.3));
    ops.extend(bezier_tube_ops(tail[2], v(1.6, 10.5, g + 16.8), tail[3], 0.75, cfg.r_haft(0.45), 6, 0.3));

    // head: fine, tapering, mouth just open
    // lips barely parted: the small teeth read blocky
    let (hb, hd, head) = head_ops(cfg, hc, hr, 0.95, 0.85, 0.86, 4.0, 0.12);
    ops.extend(hb);
    det.extend(hd);
    let mut f = Field::from_ops(&ops, hs, 1.6);

    // fur: sleek and short
    let lower = [&rf_leg, &lf_leg, &lh_leg, &rh_leg].map(|l| (l[1].lerp(l[2], 0.5), l[3], 1.0));

    let lock = |caps: &[Cap], flow: V3, w: f64, l: f64, a: f64, seed: u64| LockFur::plain(caps, flow, w, l, a, seed);
    let skull = [(hc, head.skull, 1.6), (head.brow, head.muzzle.0, 0.9)];
    let regions = [
        lock(&[(head.muzzle.0, head.muzzle.1, 1.0)], hr * v(0.0, 1.0, 0.3), 0.18, 0.3, 0.025, SEED),
        lock(&skull, hr * v(0.0, 1.0, 0.2), 0.22, 0.4, 0.05, SEED + 1),
        lock(&[(root, nape, 2.2)], v(0.0, 0.6, -0.8), 0.36, 0.95, 0.15, SEED + 2), // light neck ruff
        lock(&lower, v(0.0, 0.15, -1.0), 0.2, 0.34, 0.03, SEED + 4),
        lock(&[(tail[0], tail[3], 1.3)], v(0.1, 0.3, 0.9), 0.36, 0.9, 0.14, SEED + 5),
    ];
    let body_fur = lock(&[], v(0.0, 0.95, -0.3), 0.3, 0.6, 0.07, SEED + 6);
    let quiet = [(head.muzzle.1, head.nose, 0.65), (head.jaw.0, head.jaw.1, 0.75)];
    fur_pass(&mut f, &regions, &body_fur, &quiet, 0.8);
    f.apply_each(&det);
    surface_details(&mut f, &head);
    f.apply_ops(&pricked_ear_ops(cfg, hc, hr, 0.95));

    // the blink: three ribbons spiralling up from the ground round the hindquarters to the tail tip
    let mut bops = Vec::new();
    let axis_c = v(0.0, 6.2, 0.0);
    let tail_tip = tail[3];
    let (z0, z1) = (h + 0.1, tail_tip[2] + 0.2);
    for (i, spots) in [[0.3, 0.75], [0.5, 0.9], [0.4, 0.8]].into_iter().enumerate() {
        let a0 = TAU * i as f64 / 3.0 + 0.4;
        let mut pts = Vec::new();
        for u in linspace(0.0, 1.0, 26) {
            let z = z0 + (z1 - z0) * u;
            let ease = u * u * (3.0 - 2.0 * u);
            // the spiral axis drifts onto the tail tip
            let V3([cx, cy, _]) = axis_c.lerp(tail_tip, ease);
            let rad = (3.7 + 0.25 * (7.0 * u + i as f64).sin()) * (1.0 - ease) + 0.15 * ease;
            let a = a0 + TAU * 1.15 * u;
            pts.push(v(cx + rad * a.cos(), cy + rad * a.sin() * 0.8, z));
        }
        // a flat band of light, twisting as it climbs, swelling and then thinning to the tail
        let (mut a1, mut bs) = (Vec::new(), Vec::new());
        let ns = pts.len();
        for (j, q) in pts.iter().copied().enumerate() {
            let u = j as f64 / (ns as f64 - 1.0);
            let tg = (pts[(j + 1).min(ns - 1)] - pts[j.saturating_sub(1)]).unit();
            let radial = v(q[0] - axis_c[0], q[1] - axis_c[1], 0.0);
            let radial =
                if radial.len() > 0.001 { (radial - tg * radial.dot(tg)).unit() } else { tg.cross(v(1.0, 0.0, 0.0)).unit() };
            let tw = 1.4 * PI * u + i as f64;
            let wv = tg.cross(radial).unit() * tw.cos() + radial * tw.sin() * 0.5;
            let wv = (wv - tg * wv.dot(tg)).unit();
            let hw = 0.25 + 0.5 * (PI * 1.0_f64.min(u * 1.25)).sin();
            a1.push(q - wv * hw);
            bs.push(q + wv * hw);
        }
        bops.extend(membrane_ops(polyline(&a1), polyline(&bs), fp(0.6, 1.0), (50, 1), 0.0, 0.0, UP, 0.05));
        // sparkles strung along each ribbon
        for u in spots {
            let q = pts[(u * (ns - 1) as f64) as usize];
            let out = v(q[0] - axis_c[0], q[1] - axis_c[1], 0.15).unit();
            let size = rng.uniform(0.8, 1.0);
            bops.extend(star_ops(cfg, q + out * 0.3, out, size, &mut rng));
        }
    }
    // end the ribbons where they meet the tail tip
    let tt = tail[3];
    bops.push(add(Sphere(tt + v(0.0, 0.0, 0.25), rf(0.55)), 0.3));
    bops.extend(star_ops(cfg, tt + v(0.2, 0.1, 1.2), v(0.3, 1.0, 0.2), 1.4, &mut rng));
    let mut blink = Field::from_ops(&bops, hs, 0.8);
    for fl in [&mut f, &mut blink] {
        fl.floor(h - 0.6);
        fl.within(r_top - 0.25);
    }
    let top = f.surface_point(hc, UP, 40.0);
    let head_top = top.ok_or("no head")?[2] - h;
    let m_body = f.to_solid()?.union(&blink.to_solid()?);
    // drop stray flecks the fur noise can pinch off
    let m_body = without_flecks(m_body);

    // ground: a flat mossy stone under the fore paws, grass tufts, fallen star motes
    // a flat-topped, cragged stone standing clear of the earth under the fore paws
    let mut gops = vec![add(Cuboid(v(0.0, -3.6, h + 0.7), v(2.9, 2.0, 0.85), 0.5, rot(0.0, 0.0, 12.0)), 0.0)];
    for (x, y, z, r) in [(2.6, -2.2, h + 1.5, 0.9), (-2.7, -4.9, h + 1.4, 0.8), (1.2, -5.7, h + 1.6, 0.7)] {
        // chipped edges
        gops.push(sub(Sphere(v(x, y, z), r), 0.2));
    }
    // moss cushions on the stone
    for _ in 0..26 {
        let (a, r) = (rng.uniform(0.0, TAU), rng.uniform(0.3, 1.6));
        gops.push(add(Sphere(v(r * a.cos(), -3.6 + r * a.sin() * 0.6, h + 1.5), rf(0.32)), 0.12));
    }
    for (cx, cy) in [(-7.6, -3.5), (7.2, -5.8), (-5.0, -8.6), (6.4, 6.8)] {
        for _ in 0..9 {
            let (a, r) = (rng.uniform(0.0, TAU), rng.uniform(0.0, 0.9));
            let p0 = v(cx + r * a.cos(), cy + r * a.sin(), h - 0.2);
            let lean = rng.uniform(20.0, 45.0);
            let ln = rng.uniform(1.1, 1.8);
            let d = v(a.cos() * lean.to_radians().sin(), a.sin() * lean.to_radians().sin(), lean.to_radians().cos());
            gops.extend(bezier_tube_ops(
                p0,
                p0 + v(0.0, 0.0, ln * 0.55) + d * ln * 0.15,
                p0 + d * ln,
                rf(0.32),
                rf(0.22),
                4,
                0.05,
            ));
        }
    }
    for c in [(3.6, -8.8), (-8.4, 2.0), (8.6, -1.0)] {
        gops.extend(star_ops(cfg, v(c.0, c.1, h + 0.3), UP, 1.1, &mut rng));
    }
    let ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?;
    let m = base.union(&ground.to_solid()?).union(&m_body);
    // drop stray flecks the stone's crag noise can pinch off
    let m = without_flecks(m);
    figure(m, &[("head_top", head_top)])
}

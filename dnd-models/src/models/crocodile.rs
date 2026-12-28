//! Crocodile (new monster), Large, 50 mm base: a big river crocodile crawling up a muddy bank, its
//! body swinging in an S-curve, the head turned toward the viewer and the tail sweeping round behind.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, interp, linspace, rot, v};
use crate::kits::common::{arange, parts_over};
use crate::kits::monster::num::{arclen, gradient, resample};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Sphere, add};
use crate::{Built, Cfg, Manifold, Result, figure};
use std::f64::consts::PI;

const GAPE: f64 = 18.0;
const CTRL: [V3; 12] = [
    v(-3.0, -21.6, 2.0),
    v(-2.2, -16.0, 2.5),
    v(-1.0, -11.0, 3.4),
    v(0.0, -6.0, 4.0),
    v(0.6, 0.0, 4.3),
    v(0.8, 5.0, 4.1),
    v(-0.6, 9.6, 3.3),
    v(-4.6, 13.6, 2.4),
    v(-10.0, 15.0, 1.7),
    v(-15.0, 12.6, 1.3),
    v(-18.4, 8.0, 1.05),
    v(-19.6, 3.0, 0.95),
];

/// Half-width and half-height of the section at u (0 snout tip, 1 tail tip).
fn profile(u: f64) -> [f64; 2] {
    const KNOTS: [V3; 12] = [
        v(0.0, 1.2, 0.8),
        v(0.05, 1.7, 1.05),
        v(0.13, 2.5, 1.45),
        v(0.19, 3.3, 1.9),
        v(0.24, 3.2, 2.1),
        v(0.32, 4.6, 2.5),
        v(0.42, 5.3, 2.75),
        v(0.52, 4.9, 2.6),
        v(0.58, 3.4, 2.35),
        v(0.7, 1.75, 2.0),
        v(0.85, 0.95, 1.45),
        v(1.0, 0.42, 0.62),
    ];
    [1, 2].map(|c| interp(u, &KNOTS.map(|k| k[0]), &KNOTS.map(|k| k[c])))
}

fn frame_at(t: V3) -> M3 {
    let t = t.unit();
    let x = t.cross(UP).unit(); // to the animal's right... (sign irrelevant, symmetric)
    let z = x.cross(t);
    M3([x, t, z])
}

/// The upper surface over q.
fn top(f: &Field, q: V3, hh: f64) -> Option<V3> {
    f.surface_point(v(q[0], q[1], hh - 0.5), UP, 14.5)
}

fn chain(f: &mut Field, pp: &[Option<V3>], r: f64, cut: bool, k: f64) {
    let pp = pp.iter().copied().flatten().collect::<Vec<_>>();
    for w in pp.windows(2) {
        let c = Cone(w[0], w[1], r, r);
        if cut { f.sub(c, k) } else { f.add(c, k) }
    }
}
pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 19;
    let diam = 50.0;
    let (_, hhh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.11, 0.12));
    let (pts, u) = resample(&spline(&CTRL.map(|p| p + UP * hhh), 30), 400);
    let tang = gradient(&pts);
    let mut ops = Vec::new();
    let step = 2;
    for i in (0..pts.len()).step_by(step) {
        let [w, hh] = profile(u[i]);
        let rm = frame_at(tang[i]);
        let ln = tang[i].len() * step as f64 * 0.9 + 0.3;
        ops.push(add(Ellipsoid(pts[i] - v(0.0, 0.0, 0.25 * hh), v(w, ln, hh), rm), 0.6));
    }
    // legs: splayed, sprawling

    let mut legs = Vec::new();
    for (ui, front) in [(0.3, true), (0.56, false)] {
        let i = (ui * (pts.len() as f64 - 1.0)) as usize;
        let rm = frame_at(tang[i]);
        let (side_x, fwd) = (rm.0[0], rm.0[1]); // fwd points toward the tail (spline runs snout -> tail)
        for sx in [-1.0, 1.0] {
            let hip = pts[i] + side_x * sx * profile(ui)[0] * 0.75;
            // detail pass 2: the elbows and knees drop lower, the limb angling down from the body wall
            let knee = hip + side_x * sx * 3.3 + v(0.0, 0.0, -1.7) + fwd * (if front { -0.8 } else { 0.9 });
            let ankle = knee + side_x * sx * 1.2 + v(0.0, 0.0, -(knee[2] - hhh - 0.8)) + fwd * (if front { -1.4 } else { 0.6 });
            let r0 = if front { 1.55 } else { 2.05 };
            ops.push(add(Cone(hip, knee, r0, r0 * 0.7), 0.6));
            ops.push(add(Cone(knee, ankle, r0 * 0.7, r0 * 0.5), 0.4));
            ops.push(add(Sphere(knee, r0 * 0.75), 0.4));
            // muscle: a heavy shoulder/thigh mass at the body wall and a swelling forearm/shank
            ops.push(add(Ellipsoid(hip + side_x * sx * 0.8 + v(0.0, 0.0, 0.1), v(r0 * 1.3, r0 * 1.7, r0 * 1.05), M3::ID), 0.8));
            // a loose skin fold wrapped round the limb where it leaves the body wall
            ops.push(add(
                Ellipsoid(
                    hip + side_x * sx * (profile(ui)[0] * 0.3 + r0 * 0.9) + v(0.0, 0.0, -0.2),
                    v(cfg.pick(0.45, 0.6), r0 * 1.5, r0 * 0.95),
                    rm,
                ),
                0.35,
            ));
            ops.push(add(
                Ellipsoid(knee * 0.55 + ankle * 0.45 + v(0.0, 0.0, 0.1), v(r0 * 0.62, r0 * 0.62, r0 * 0.9), M3::ID),
                0.4,
            ));
            legs.push((ankle, sx, front, side_x, fwd));
        }
    }
    let mut f = Field::from_ops(&ops, h, 2.0);
    // skin: fine pebbly noise
    let n1 = Noise3::new(0.55, seed);
    f.ripple(0.8, |p| cfg.pick(0.06, 0.1) * n1.at(p));
    // feet: flat webbed foot, clawed toes splayed
    for (ankle, sx, front, side_x, fwd) in legs.iter().copied() {
        let nt = if front { 5 } else { 4 };
        let sole = v(ankle[0], ankle[1], hhh + 0.45);
        f.add(Ellipsoid(sole, v(1.4, 1.4, 0.55), M3::ID), 0.4);
        let base_dir = (side_x * sx * 0.6 - fwd * (if front { 0.8 } else { 0.4 })).unit();
        for k in 0..nt {
            let a = (-50.0 + 100.0 * k as f64 / (nt as f64 - 1.0)).to_radians();
            let d = v(base_dir[0] * a.cos() - base_dir[1] * a.sin(), base_dir[0] * a.sin() + base_dir[1] * a.cos(), 0.0).unit();
            let tl = 2.0 + 0.5 * (PI * k as f64 / (nt as f64 - 1.0)).sin();
            let t1 = sole + d * tl + v(0.0, 0.0, -0.1);
            f.add(Cone(sole, t1, cfg.r_haft(0.45), cfg.r_haft(0.32)), 0.2);
            f.add(Cone(t1, t1 + d * 0.7 + v(0.0, 0.0, -0.15), cfg.r_haft(0.3), cfg.r_feature(0.15)), 0.05); // claw
        }
        if !cfg.fdm {
            // webbing between the toes
            f.add(Ellipsoid(sole + base_dir * 1.1, v(1.6, 1.6, 0.3), M3::ID), 0.2);
        }
    }
    // detail pass 2: the jaws gape. Everything above the lip plane in front of the hinge at the
    // back of the skull is turned up about a crosswise axis through it (the field is resampled at the
    // rotated points), so the skull and upper jaw lift as a crocodile's do and both jaws keep their
    // full depth. U() carries a point on the upper jaw to where it now sits.
    let ig = (0.2 * (pts.len() as f64 - 1.0)) as usize;
    let rg = frame_at(tang[ig]);
    let (gx, gfw, gz) = (rg.0[0], -rg.0[1], rg.0[2]); // crosswise, toward the snout, up
    let pg = pts[ig] - v(0.0, 0.0, 0.25 * profile(u[ig])[1]) - gz * 0.08 * profile(u[ig])[1];
    let gape = cfg.pick(GAPE, GAPE).to_radians();
    let (ca, sa) = (gape.cos(), gape.sin());
    let uu = |p: V3| {
        let q = p - pg;
        let (lf, lz) = (q.dot(gfw), q.dot(gz));
        pg + gx * q.dot(gx) + gfw * (lf * ca - lz * sa) + gz * (lf * sa + lz * ca)
    };
    let whole = f.clone();
    f.map_box(pg - V3::splat(16.0), pg + V3::splat(16.0), |p, d0| {
        let q = p - pg;
        let (lf, lz) = (q.dot(gfw), q.dot(gz));
        let lower = if lf > 0.0 { d0.max(lz) } else { d0 };
        let (sf, sz) = (lf * ca + lz * sa, -lf * sa + lz * ca); // the point before it was turned up
        let du = whole.sample(pg + gfw * sf + gz * sz + gx * q.dot(gx));
        lower.min(du.max(-sz).max(-sf))
    });
    // the fleshy gape corner closing the angle at the hinge
    let wg = profile(u[ig])[0];
    f.add(Ellipsoid(pg + gfw * 0.9 + gz * 0.2, v(wg * 0.75, 1.4, 0.75), rg), 0.5);
    // a deeper lower jaw (it was the thin bottom slice of the snout): its chin rests on the mud
    for i in (0..ig - 2).step_by(2) {
        let [w, hh] = profile(u[i]);
        let c = pts[i] - v(0.0, 0.0, 0.25 * hh);
        let c = c + gz * (pg - c).dot(gz);
        f.add(Ellipsoid(c - gz * 0.95, v(w * 0.9, 1.0, 0.95), frame_at(tang[i])), 0.4);
    }
    // the floor of the mouth: a shallow trough between the lower jaw's edges, and a tongue pad in it
    for i in (6..ig - 4).step_by(3) {
        let [w, hh] = profile(u[i]);
        let c = pts[i] - v(0.0, 0.0, 0.25 * hh);
        let c = c + gz * (pg - c).dot(gz);
        f.sub(Ellipsoid(c + gz * 0.3, v(w * 0.5, 1.2, 0.4), frame_at(tang[i])), 0.15);
    }
    let it = (0.13 * (pts.len() as f64 - 1.0)) as usize;
    let ct = pts[it] - v(0.0, 0.0, 0.25 * profile(u[it])[1]);
    let ct = ct + gz * (pg - ct).dot(gz);
    f.add(Ellipsoid(ct - gz * 0.05, v(profile(u[it])[0] * 0.45, 2.6, 0.35), frame_at(tang[it])), 0.2);
    // head details: eyes, nostrils, jawline and teeth
    let ih = (0.15 * (pts.len() as f64 - 1.0)) as usize;
    let rhh = frame_at(tang[ih]);
    let (hx, hy) = (rhh.0[0], rhh.0[1]);
    for sx in [-1.0, 1.0] {
        let eb = uu(pts[ih] + hx * sx * 1.4 + v(0.0, 0.0, 1.45));
        f.add(Sphere(eb, 0.95), 0.3); // raised orbit
        let top = eb + gz * 0.6 - hy * 0.25;
        f.add(Sphere(top, 0.55), 0.1); // eye
        f.sub(Ellipsoid(top + gz * 0.5, v(cfg.pick(0.12, 0.2), 0.45, 0.12), rhh), 0.02); // slit pupil
    }
    let ntt = uu(pts[4] + v(0.0, 0.0, 0.75));
    f.add(Ellipsoid(ntt, v(1.0, 0.9, 0.5), rhh), 0.3); // nostril dome
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(ntt + hx * sx * 0.35 + gz * 0.45, 0.22), 0.03);
    }
    // teeth along both jaw edges, now bared: conical, the upper row hanging from the lifted jaw, the
    // lower row standing up from the lower jaw, staggered so they would interlock
    let gdn = uu(pg - gz) - uu(pg);
    for i in (3..ig - 3).step_by(2) {
        if i % 4 == 1 && i % 8 != 1 {
            continue; // spaced teeth: a gap after each upper tooth
        }
        let [w, hh] = profile(u[i]);
        let rm = frame_at(tang[i]);
        let c = pts[i] - v(0.0, 0.0, 0.25 * hh);
        let c = c + gz * (pg - c).dot(gz); // on the lip plane
        for sx in [-1.0, 1.0] {
            let e = c + rm.0[0] * sx * (w * 0.8 - 0.25).max(0.5);
            let ll = 0.4 + 0.25 * (i as f64 / (ig as f64 * 0.6)).min(1.0);
            if i % 4 == 3 {
                let tq = uu(e) - gdn * 0.15;
                f.add(Cone(tq, tq + gdn * ll, cfg.r_feature(0.3), cfg.r_feature(0.1)), 0.05);
            } else {
                let tq = e - gz * 0.15;
                f.add(Cone(tq, tq + gz * ll, cfg.r_feature(0.3), cfg.r_feature(0.1)), 0.05);
            }
        }
    }
    // head: bony preorbital ridges, the enlarged fourth lower tooth, sensory pits on the jaws
    for sx in [-1.0, 1.0] {
        let rp = linspace(0.0, 1.0, 7)
            .map(|t| top(&f, pts[ih] + hx * sx * (0.9 + 0.15 * t) - hy * (1.2 + 4.2 * t), hhh))
            .collect::<Vec<_>>();
        let rp = rp.into_iter().map(|q| q.map(|q| q - v(0.0, 0.0, 0.12))).collect::<Vec<_>>();
        chain(&mut f, &rp, cfg.pick(0.32, 0.5), false, 0.25);
        let i4 = (0.045 * (pts.len() as f64 - 1.0)) as usize;
        let [w4, h4] = profile(u[i4]);
        let rm4 = frame_at(tang[i4]);
        let tb = pts[i4] + rm4.0[0] * sx * (w4 + 0.05) + v(0.0, 0.0, -0.4 * h4);
        f.add(Cone(tb, tb + v(0.0, 0.0, 1.15) + rm4.0[0] * sx * 0.15, cfg.r_feature(0.34), cfg.r_feature(0.1)), 0.05);
        if !cfg.fdm {
            for i in (6..(0.14 * (pts.len() as f64 - 1.0)) as usize).step_by(3) {
                let [w, hh] = profile(u[i]);
                let rm = frame_at(tang[i]);
                // one row, on the lifted upper jaw and kept off its lower edge (pits there left thin lips)
                f.sub(Sphere(uu(pts[i] + rm.0[0] * sx * (w + 0.3) + v(0.0, 0.0, 0.3 * hh + 0.07 * (i % 2) as f64)), 0.4), 0.02);
            }
        }
    }
    // osteoderms: a nuchal cluster on the neck, then a shield of keeled, squared scutes in
    // transverse rows over the back, separated by grooves; two rows of upright crest scales down the
    // tail merging into a single crest
    let sarc = arclen(&pts);
    let at = |sv: f64| (0..sarc.len()).min_by(|&a, &b| (sarc[a] - sv).abs().total_cmp(&(sarc[b] - sv).abs())).unwrap_or(0);
    let sh = cfg.pick(0.42, 0.5);
    let kr = cfg.pick(0.3, 0.5);
    for (sv, xs, big) in [(11.2, [-0.75, 0.75], 0.55), (12.8, [-1.25, 1.25], 0.85), (14.4, [-1.15, 1.15], 0.8)] {
        let i = at(sv);
        let rm = frame_at(tang[i]);
        for x in xs.iter().copied() {
            let q = top(&f, pts[i] + rm.0[0] * x, hhh);
            if let Some(q) = q {
                f.add(Ellipsoid(q + v(0.0, 0.0, 0.05), v(big * 0.85, big, big * 0.75), rm), 0.2);
                f.add(Ellipsoid(q + v(0.0, 0.0, big * 0.6), v(kr, big * 0.85, kr), rm), 0.15);
            }
        }
    }
    let rows = arange(17.0, 36.2, cfg.pick(1.55, 1.9)).collect::<Vec<_>>();
    let mut grid = Vec::new();
    for sv in rows.iter().copied() {
        let i = at(sv);
        let w = profile(u[i])[0];
        let rm = frame_at(tang[i]);
        let nc = if w > 4.3 { 6 } else { 4 };
        let xs = linspace(-w * 0.62, w * 0.62, nc).collect::<Vec<_>>();
        let dx = xs[1] - xs[0];
        let mut cells = Vec::new();
        for x in xs.iter().copied() {
            let q = top(&f, pts[i] + rm.0[0] * x, hhh);
            if let Some(q) = q {
                f.add(Ellipsoid(q - v(0.0, 0.0, 0.05), v(dx * 0.62, cfg.pick(0.95, 1.15), sh), rm), 0.12);
            }
            cells.push(q);
        }
        grid.push((rm, xs, cells));
    }
    for ((_, xs, _), sv) in grid.iter().zip(rows.iter().copied()) {
        // grooves between the rows and the columns
        let j = at(sv + cfg.pick(0.78, 0.95));
        let rj = frame_at(tang[j]);
        let wj = profile(u[j])[0];
        let gr = cfg.pick(0.3, 0.4);
        let row = linspace(-wj * 0.95, wj * 0.95, 13).map(|x| top(&f, pts[j] + rj.0[0] * x, hhh)).collect::<Vec<_>>();
        chain(&mut f, &row, gr, true, 0.03);
        // FDM: rows only, the tiles stay broad
        for xb in xs.windows(2).filter(|_| !cfg.fdm).map(|w| (w[0] + w[1]) / 2.0) {
            let column = [-0.8, 0.0, 0.8].map(|d| at(sv + d)).map(|i| top(&f, pts[i] + frame_at(tang[i]).0[0] * xb, hhh));
            chain(&mut f, &column, gr, true, 0.03);
        }
    }
    for (rm, _, cells) in &grid {
        // a keel down the middle of each scute
        for q in cells.iter().copied() {
            if let Some(q) = q {
                f.add(Ellipsoid(q + v(0.0, 0.0, sh * 0.75), v(kr, 0.6, kr), *rm), 0.12);
            }
        }
    }
    // flanks: a lateral fold above rectangular belly-scale panels
    for sx in [-1.0, 1.0] {
        let mut fold = Vec::new();
        for sv in arange(15.0, 36.0, 0.9).collect::<Vec<_>>() {
            let i = at(sv);
            let [w, hh] = profile(u[i]);
            let rm = frame_at(tang[i]);
            fold.push(Some(pts[i] + rm.0[0] * sx * (w * 0.9) + v(0.0, 0.0, -0.3 * hh)));
        }
        chain(&mut f, &fold, cfg.pick(0.3, 0.45), false, 0.3);
        if cfg.fdm {
            // FDM: the fold alone; the panel grooves leave slivers under the 1.0 mm minimum
            continue;
        }
        for sv in rows.iter().copied() {
            let i = at(sv + 0.78);
            let [w, hh] = profile(u[i]);
            let rm = frame_at(tang[i]);
            // a shallow score between belly panels (it cut under the lateral fold and left a thin flap)
            let a = pts[i] + rm.0[0] * sx * (w * 1.02) + v(0.0, 0.0, -0.62 * hh);
            let b = pts[i] + rm.0[0] * sx * (w * 0.9) + v(0.0, 0.0, -1.0 * hh);
            f.sub(Cone(a, b, cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5)), 0.03);
        }
        chain(
            &mut f,
            &arange(17.0, 35.0, 1.0)
                .map(at)
                .map(|i| Some(pts[i] + frame_at(tang[i]).0[0] * sx * (profile(u[i])[0] * 0.9) - UP * 0.82 * profile(u[i])[1]))
                .collect::<Vec<_>>(),
            cfg.pick(0.3, 0.5),
            true,
            0.03,
        );
    }
    // tail: two rows of upright crest scales that merge into one
    let th = cfg.pick(0.3, 0.5);
    for sv in arange(36.4, sarc[sarc.len() - 1] - 1.0, 1.15).collect::<Vec<_>>() {
        let i = at(sv);
        let w = profile(u[i])[0];
        let rm = frame_at(tang[i]);
        let ht = 2.3 * (1.12 - u[i]) + 0.55;
        let xs: &[f64] = if u[i] < 0.8 { &[-w * 0.5, w * 0.5] } else { &[0.0] };
        for x in xs.iter().copied() {
            let q = top(&f, pts[i] + rm.0[0] * x, hhh);
            let Some(q) = q else { continue };
            // an upright, laterally flat crest scale: a broad keel plate rising to a blunt, back-raked point
            f.add(Ellipsoid(q + v(0.0, 0.0, ht * 0.3), v(th, 0.6, ht * 0.45), rm), 0.15);
            f.add(
                Cone(
                    q + v(0.0, 0.0, ht * 0.35),
                    q + v(0.0, 0.0, ht * 0.95) + rm.0[1] * 0.25,
                    cfg.pick(0.46, 0.55),
                    if !cfg.fdm { 0.42 } else { 0.5 },
                ),
                0.12,
            );
        }
    }
    f.floor(hhh - 0.6);
    let m_body = f.to_solid()?;
    let body_top = m_body.bounding_box().ok_or("empty figure")?.max()[2] - hhh;
    // riverbank: pool, reeds, broken spear, pebbles
    let tt = hhh + 0.1;
    let mut gops = Vec::new();
    let mut rng = Rng::new(seed);
    for (x, y, n) in [(14.0, 4.0, 6), (10.6, 17.0, 4)] {
        gops.push(add(Ellipsoid(v(x, y, tt), v(2.0, 1.8, 0.6), M3::ID), 0.3)); // a muddy tussock at the root
        for k in 0..n {
            let a = 2.0 * PI * k as f64 / n as f64 + rng.uniform(-0.3, 0.3);
            let b = v(x + 0.7 * a.cos(), y + 0.7 * a.sin(), tt);
            let ht = rng.uniform(5.0, 10.0);
            let lean = v(a.cos(), a.sin(), 0.0);
            let mid = b + lean * 0.4 + v(0.0, 0.0, ht * 0.55);
            let top = b + lean * 1.3 + v(0.0, 0.0, ht);
            gops.push(add(Cone(b, mid, cfg.r_haft(0.55), cfg.r_haft(0.45)), 0.1));
            gops.push(add(Cone(mid, top, cfg.r_haft(0.45), cfg.r_haft(0.36)), 0.05));
            if k % 2 == 0 {
                // a cattail head with its spike
                gops.push(add(Ellipsoid(top + lean * 0.12 + UP, v(0.75, 0.75, 1.35), M3::ID), 0.1));
                gops.push(add(Cone(top + v(0.0, 0.0, 2.2), top + v(0.0, 0.0, 3.2), cfg.r_haft(0.4), cfg.r_haft(0.3)), 0.05));
            }
        }
    }
    let (sp0, sp1) = (v(-18.0, -3.5, tt + 0.45), v(-12.6, -10.2, tt + 0.45));
    gops.push(add(Cone(sp0, sp1, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.05)); // broken shaft
    let sd = (sp1 - sp0).unit();
    let sw = v(-sd[1], sd[0], 0.0);
    gops.push(add(Cone(sp1 - sd * 0.6, sp1 + sd * 0.2, 0.62, 0.55), 0.05)); // socket
    for t in [-0.45, -0.15] {
        // binding
        gops.push(add(
            Cone(
                sp1 + sd * t + sw * 0.6,
                sp1 + sd * t - sw * 0.6,
                if !cfg.fdm { 0.36 } else { 0.45 },
                if !cfg.fdm { 0.36 } else { 0.45 },
            ),
            0.03,
        ));
    }
    let blade = Ellipsoid(sp1 + sd * 1.8, v(1.1, 1.9, cfg.pick(0.38, 0.5)), M3([sw, sd, UP]));
    gops.push(add(blade, 0.08)); // leaf-shaped blade
    gops.push(add(Cone(sp1 + sd * 0.3, sp1 + sd * 3.4, cfg.pick(0.42, 0.55), cfg.r_feature(0.3)), 0.06)); // midrib
    for t in [-2.2, -0.9] {
        // the splintered break at the shaft's far end
        gops.push(add(Cone(sp0, sp0 + sd * t * 0.5 + sw * 0.25 * t, cfg.r_haft(0.3), cfg.r_feature(0.3)), 0.03));
    }
    for (x, y, r) in [(18.0, -6.0, 0.9), (-16.0, -2.0, 0.7), (3.0, 20.0, 0.8), (-20.0, -10.0, 0.6)] {
        gops.push(add(Ellipsoid(v(x, y, hhh), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    gf.floor(hhh - 0.6);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    // still pool the snout slides into: cut into the bank, a smooth water surface below the mud
    let sn = pts[0];
    let (pc, pa, pb, prot) = ([sn[0] + 1.5, sn[1] + 1.2], 8.5, 4.6, 12.0);
    let clip = Manifold::cylinder(10.0, r_top - 1.2, r_top - 1.2, 128, false).translate(0.0, 0.0, hhh - 0.9);
    let pool = |deep: f64| {
        let round = Manifold::cylinder(deep, 1.0, 1.0, 128, false).scale(pa, pb, 1.0).rotate(0.0, 0.0, prot);
        round.translate(pc[0], pc[1], hhh - 0.9).intersection(&clip)
    };
    let (basin, water) = (pool(10.0), pool(0.6)); // surface 0.3 mm below the base top
    let mut base = base.difference(&basin).union(&water);
    let (cr, sr) = (prot.to_radians().cos(), prot.to_radians().sin());
    let in_pool = |x: f64, y: f64| {
        let (dx, dy) = (x - pc[0], y - pc[1]);
        let (lx, ly) = (dx * cr + dy * sr, -dx * sr + dy * cr);
        ((lx / pa).powi(2) + (ly / pb).powi(2)) < 0.8 && x.hypot(y) < r_top - 1.6
    };
    let mut rops = Vec::new();
    let rr = cfg.pick(0.16, 0.3);
    for (k, rad) in [1.9, 3.1, 4.3, 5.5].into_iter().enumerate() {
        let ring =
            linspace(0.0, 2.0 * PI, 64).map(|a| v(sn[0] + rad * a.cos(), sn[1] + rad * a.sin(), hhh - 0.3)).collect::<Vec<_>>();
        for (a, b) in ring.windows(2).map(|w| (w[0], w[1])) {
            if in_pool(a[0], a[1]) && in_pool(b[0], b[1]) {
                rops.push(add(Cone(a, b, rr * (1.0 - 0.12 * k as f64), rr * (1.0 - 0.12 * k as f64)), 0.05));
            }
        }
    }
    if !rops.is_empty() {
        let rff = Field::from_ops(&rops, cfg.vox(0.07), 0.4);
        base = base.union(&rff.to_solid()?);
    }
    // drag marks: the tail's furrow trailing back through the mud, and footprints behind the feet
    let mut cops = Vec::new();
    let path = vec![[-9.6, 16.0], [-8.6, 18.4], [-6.8, 20.4], [-4.6, 21.8]];
    for ([x0, y0], [x1, y1]) in path.windows(2).map(|w| (w[0], w[1])) {
        for t in linspace(0.0, 1.0, 6 + 1).take(6) {
            let (x, y) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
            let yaw = (y1 - y0).atan2(x1 - x0).to_degrees();
            cops.push(add(Ellipsoid(v(x, y, hhh + 0.32), v(0.9, 0.75, 0.42), rot(0.0, 0.0, yaw)), 0.3));
        }
    }
    for (ankle, sx, front, side_x, _) in legs.iter().copied() {
        let nt = if front { 5 } else { 4 };
        for step in [6.0, 12.0] {
            let c0 = v(ankle[0] + 0.8 * sx * side_x[0], ankle[1] + step, hhh + 0.3);
            if c0[0].hypot(c0[1]) > r_top - 3.0 {
                continue;
            }
            cops.push(add(Ellipsoid(c0, v(0.9, 1.0, 0.36), M3::ID), 0.2));
            let bd = v(side_x[0] * sx * 0.4, -1.0, 0.0).unit();
            for k in 0..nt {
                let a = (-45.0 + 90.0 * k as f64 / (nt as f64 - 1.0)).to_radians();
                let d = v(bd[0] * a.cos() - bd[1] * a.sin(), bd[0] * a.sin() + bd[1] * a.cos(), 0.0);
                cops.push(add(Cone(c0 + d * 0.8, c0 + d * 2.0, 0.32, 0.22), 0.1));
            }
        }
    }
    let cf = Field::from_ops(&cops, cfg.vox(0.08), 0.4);
    let base = base.difference(&cf.to_solid()?);
    // cutting the furrow can leave a sliver a few microns across
    let m = parts_over(base.union(&gf.to_solid()?).union(&m_body), 1e-3);
    figure(m, &[("body_top", body_top)])
}

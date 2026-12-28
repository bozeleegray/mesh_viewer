//! Orc head (brow, tusks, long ringed ears and a crest of hair), arms and hide boots. From `detailed/orc_warrior.py`.
use crate::Cfg;
use crate::geom::{M3, UP, V3, basis, linspace, v};
use crate::kits::bandit::seg_ell;
use crate::kits::biped::{rays_points, tube};
use crate::kits::limbs::FlatCone;
use crate::kits::parts;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Sphere, add, rod, sub};
use std::f64::consts::PI;

/// Long swept-back orc ear from b0 to tip, its bowl opening toward n_hint: a tapering blade, a
/// hollowed bowl inside a rolled rim, two notches in the rim and `rings` iron rings through the rim.
pub fn ear_ops(cfg: &Cfg, b0: V3, tip: V3, n_hint: V3, rings: usize) -> (Vec<Op>, Vec<Vec<V3>>) {
    let e = (tip - b0).unit();
    let l = (tip - b0).len();
    let n = n_hint.perp(e);
    let sd = n.cross(e);
    let t = cfg.pick(0.95, 1.2);
    let m = M3([sd, n, e]);
    let mut ops = vec![
        add(FlatCone::new(b0, tip, 0.85, cfg.r_feature(0.16), t, sd).rounded(0.35 * t), 0.25),
        add(Ellipsoid(b0 + e * 0.1 * l - n * 0.1, v(0.85, 0.6, 0.8), m), 0.35), // thick root
    ];
    ops.push(sub(Ellipsoid(b0 + e * 0.42 * l + n * (t * 0.5 + 0.22), v(0.42, 0.45, 0.33 * l), m), 0.12)); // bowl
    // tragus
    ops.push(add(Sphere(b0 + e * 0.1 * l + n * t * 0.35 + sd * 0.35, 0.3), 0.08));
    // notches bitten out of the upper rim
    for (u, w) in [(0.48, 0.22), (0.66, 0.18)] {
        ops.push(sub(Sphere(b0 + e * u * l + sd * (0.85 * (1.0 - u) + 0.1), w), 0.04));
    }
    let mut det = Vec::new();
    for j in 0..rings {
        let p = b0 + e * (0.3 + 0.13 * (j as f64)) * l - sd * (0.85 * (0.7 - 0.13 * (j as f64)) - 0.05);
        let ra = 0.42;
        let pts = linspace(0.0, 360.0, 13)
            .map(f64::to_radians)
            .map(|q| p + (-sd * q.cos() + n * q.sin()) * ra - sd * 0.15)
            .collect::<Vec<_>>();
        det.push(pts);
    }
    (ops, det)
}

/// Center and radii of the cranium in head units.
pub const CRANIUM: (V3, V3) = (v(0.0, 0.2, 0.2), v(2.0, 2.3, 2.25));

/// Strip of hair 1.1 mm wide standing 0.35 mm proud along the scalp's midline, forehead to crown (q: head frame).
fn crest_band(q: V3) -> f64 {
    let (cc, cr) = CRANIUM;
    let u = (q - cc).zip(cr + V3::splat(0.35), |a, b| a / b);
    let ang = (q[1] - cc[1]).atan2(q[2] - cc[2]);
    let along = (f64::to_radians(-48.0) - ang).max(ang - f64::to_radians(105.0)) * 2.3;
    ((u.len() - 1.0) * 2.2).max(q[0].abs() - 0.55).max(along)
}

/// Orc head (local -Y forward). Returns (body ops, detail ops, ear ops, ring polylines, hair ops).
pub fn head_ops(cfg: &Cfg, c: V3, r: M3) -> (Vec<Op>, Vec<Op>, Vec<Op>, Vec<Vec<V3>>, Vec<Op>) {
    let c0 = c;
    let p = |q: V3| c0 + r * q;
    let e = |q: V3, rad: V3| Ellipsoid(p(q), rad, r);
    let mut body = vec![
        add(e(CRANIUM.0, CRANIUM.1), 0.0),
        add(e(v(0.0, -1.85, 0.62), v(1.8, 0.62, 0.5)), 0.4), // heavy brow ridge
        add(e(v(0.0, -1.25, -1.4), v(1.75, 1.45, 1.1)), 0.5), // massive jaw
        add(e(v(0.0, -2.25, -1.9), v(1.05, 0.7, 0.62)), 0.4), // underslung chin
        add(Cone(p(v(0.0, -2.0, 0.35)), p(v(0.0, -2.55, -0.35)), 0.42, 0.62), 0.25), // nose bridge
        add(e(v(0.0, -2.45, -0.45), v(0.78, 0.45, 0.42)), 0.25), // broad flat nose
        add(e(v(0.0, -2.2, -0.9), v(1.05, 0.42, 0.3)), 0.2), // upper lip, behind the lower
        add(e(v(0.0, -2.6, -1.3), v(1.22, 0.45, 0.33)), 0.22), // thick jutting lower lip
    ];
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 1.2, -1.5, -0.35), v(0.72, 0.68, 0.5)), 0.3)); // cheekbones
        body.push(add(e(v(sx * 0.85, -2.05, 0.75), v(0.68, 0.5, 0.42)), 0.25)); // brow bosses
        body.push(add(e(v(sx * 1.45, -0.6, -1.75), v(0.7, 1.0, 0.9)), 0.4)); // masseters
    }
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        det.push(sub(Sphere(p(v(sx * 0.72, -2.15, 0.12)), 0.42), 0.12)); // deep eye sockets
        det.push(add(Sphere(p(v(sx * 0.72, -1.98, 0.1)), 0.27), 0.04)); // eyes
        det.push(add(Ellipsoid(p(v(sx * 0.72, -2.08, 0.33)), v(0.42, 0.22, cfg.pick(0.18, 0.26)), r), 0.08)); // hooded lids
        if !cfg.fdm {
            det.push(add(Ellipsoid(p(v(sx * 0.72, -2.04, -0.14)), v(0.36, 0.2, 0.16), r), 0.06));
            // lower lids
        }
        det.push(add(e(v(sx * 0.55, -2.62, -0.58), v(0.34, 0.3, 0.3)), 0.1)); // flared nostril wings
        det.push(sub(e(v(sx * 0.33, -2.85, -0.68), v(0.18, 0.14, 0.12)), 0.05)); // nostrils
        det.push(sub(rod(p(v(sx * 0.72, -2.55, -0.5)), p(v(sx * 1.15, -2.3, -1.25)), 0.09), 0.05)); // nasolabial creases
        det.push(sub(rod(p(v(sx * 0.25, -2.42, 1.05)), p(v(sx * 0.15, -2.48, 0.55)), 0.08), 0.04)); // frown furrows
        // crow's feet
        det.push(sub(rod(p(v(sx * 1.2, -1.95, 0.1)), p(v(sx * 1.45, -1.75, -0.05)), 0.06), 0.03));
        // lower tusks: rooted in the jaw behind the lip, rising past the upper lip and splaying out
        det.extend(parts::bezier_tube_ops(
            p(v(sx * 0.72, -2.45, -1.45)),
            p(v(sx * 0.95, -2.85, -0.95)),
            p(v(sx * 1.18, -2.65, -0.2)),
            cfg.r_feature(0.4),
            cfg.tip(0.13),
            8,
            0.07,
        ));
    }
    det.push(sub(rod(p(v(-0.95, -2.52, -1.08)), p(v(0.95, -2.52, -1.08)), 0.09), 0.05)); // mouth line
    det.push(sub(rod(p(v(-0.4, -2.88, -1.85)), p(v(0.4, -2.88, -1.85)), 0.08), 0.05)); // crease under the lip
    det.push(sub(rod(p(v(-1.2, -2.0, 1.05)), p(v(-0.55, -2.2, -0.85)), 0.11), 0.05)); // scar over the right eye
    let (mut ears, mut rings) = (Vec::new(), Vec::new());
    for sx in [-1.0, 1.0] {
        let (eo, er) = ear_ops(
            cfg,
            p(v(sx * 1.9, 0.0, 0.15)),
            p(v(sx * 3.55, 1.25, 0.95)),
            r * v(sx * 0.4, -1.0, 0.25),
            if sx > 0.0 { 2 } else { 0 },
        );
        ears.extend(eo);
        rings.extend(er);
    }
    // hair: a crest of swept-back locks from the hairline to the crown, and a bound queue
    let mut hair = Vec::new();
    let band = move |p: V3| crest_band(r.inv(p - c0));
    hair.push(add(Func(band, c0 - V3::splat(3.0), c0 + V3::splat(3.0)), 0.15)); // hair mass on the scalp
    hair.extend(crest_lock_ops(cfg, c0, r, 7)); // crest of swept-back locks
    (body, det, ears, rings, hair)
}

/// Crest of hair along the scalp's midline, forehead to crown (realism pass): rows of tapered locks
/// rooted in the hair band, each rising off the scalp and sweeping back in a curve, two or three to a
/// row with slightly different lengths and a little splay, tallest over the crown, so the crest reads
/// as stiffened hair instead of a toothed fin.
pub fn crest_lock_ops(cfg: &Cfg, c: V3, r: M3, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let (cc, cr) = CRANIUM;
    let p = |q: V3| c + r * q;
    let mut ops = Vec::new();
    let angs = linspace(-40.0, 96.0, 17).map(f64::to_radians);
    let row: [&[f64]; 2] = [&[-0.36, -0.12, 0.12, 0.36], &[-0.45, -0.22, 0.0, 0.22, 0.45]];
    for (i, a) in angs.enumerate() {
        let u = i as f64 / 16.0;
        let root = cc + v(0.0, cr[1] * a.sin(), cr[2] * a.cos());
        let nrm = v(0.0, a.sin() / cr[1], a.cos() / cr[2]).unit();
        let tan = v(0.0, a.cos(), -a.sin()); // toward the back of the head
        let l = (1.0 + 1.25 * (PI * (u * 1.15).min(1.0)).sin().powf(0.7)) * rng.uniform(0.9, 1.08);
        for x in row[i % 2].iter().copied() {
            let lk = l * rng.uniform(0.82, 1.0) * (1.0 - 0.25 * x.abs());
            let sp = v(x * 0.35, 0.0, 0.0); // splay
            let x = x + rng.uniform(-0.05, 0.05);
            let p0 = root + v(x, 0.0, 0.0) - nrm * 0.25;
            let p1 = root + v(x, 0.0, 0.0) + nrm * lk * 0.6 + tan * lk * 0.12 + sp * 0.5;
            let p2 = root + v(x, 0.0, 0.0) + nrm * lk * 0.75 + tan * lk * (0.85 + 0.25 * u) + sp;
            ops.extend(parts::bezier_tube_ops(p(p0), p(p1), p(p2), cfg.pick(0.3, 0.42), cfg.r_feature(0.2), 7, 0.1));
        }
    }
    ops
}

/// Heavy orc arm through shoulder, elbow and wrist: three-headed deltoid, biceps, triceps, olecranon, brachioradialis
/// and flexors tapering to a flattened wrist.
pub fn arm_ops(sh: V3, el: V3, wr: V3) -> Vec<Op> {
    let (ua, fa) = (el - sh, wr - el);
    let fl_u = fa.perp(ua.unit()); // flexion side of the upper arm
    let fl_f = (-ua).perp(fa.unit());
    let out_f = fa.cross(fl_f).unit();
    let fwd = v(0.0, -1.0, 0.0);
    let upper = |t: f64, r: V3, off: V3, k: f64| add(seg_ell(sh, el, t, r, off, fwd), k);
    let fore = |t: f64, r: V3, off: V3, k: f64| add(seg_ell(el, wr, t, r, off, fwd), k);
    vec![
        add(Cone(sh, el, 1.6, 1.25), 0.6),
        add(Sphere(el, 1.25), 0.4),
        add(Cone(el, wr, 1.4, 0.85), 0.5),
        upper(0.16, v(1.7, 1.7, 2.2), V3::default(), 0.7), // deltoid: middle, front and rear head
        upper(0.18, v(1.2, 1.1, 1.9), fwd * 0.9, 0.45),
        upper(0.18, v(1.2, 1.1, 1.9), -fwd * 0.9, 0.45),
        upper(0.58, v(1.3, 1.35, 1.9), fl_u * 0.7, 0.45),                 // biceps
        upper(0.45, v(1.35, 1.35, 2.4), -fl_u * 0.6, 0.5),                // triceps
        add(Sphere(el - fl_u * 0.95, 0.7), 0.35),                         // olecranon
        fore(0.22, v(1.35, 1.25, 1.7), out_f * 0.55 + fl_f * 0.35, 0.45), // brachioradialis
        fore(0.3, v(1.3, 1.2, 1.9), -out_f * 0.4 + fl_f * 0.15, 0.45),    // flexors
        fore(0.4, v(1.2, 1.1, 2.0), -fl_f * 0.35, 0.45),                  // extensors
        add(seg_ell(el, wr, 0.92, v(1.0, 0.75, 0.85), V3::default(), fl_f), 0.3), // flattened wrist
    ]
}

/// Hide boot: raised heel, instep, a rounded toe box with the big toe pushing through and a sole; the shaft rises to
/// mid-shin. Returns (ops, detail ops, points along the welt, for its stitches).
pub fn boot_ops(a: V3, fwd: V3, s: f64, ground: f64) -> (Vec<Op>, Vec<Op>, Vec<V3>) {
    let fw = v(fwd[0], fwd[1], 0.0).unit();
    let sd = fw.cross(UP);
    let m = basis(UP, fw);
    let at = |p: V3, z: f64| v(p[0], p[1], ground + z * s);
    let ell = |along: f64, z: f64, r: V3| Ellipsoid(at(a + fw * along * s, z), r * s, m);
    let ops = vec![
        add(ell(-0.35, 1.0, v(1.05, 1.1, 1.0)), 0.45), // heel
        add(Cone(a - UP * 0.3 * s, at(a + fw * 1.9 * s, 0.9), 1.15 * s, 0.95 * s), 0.45), // instep
        add(ell(1.7, 0.68, v(1.2, 1.7, 0.72)), 0.4),   // sole of the foot
        add(ell(2.75, 0.6, v(1.1, 0.85, 0.6)), 0.35),  // toe box
        add(Cone(a - UP * 0.4 * s, a + UP * 3.2 * s, 1.18 * s, 1.25 * s), 0.35), // shaft
    ];
    let det = vec![
        add(Ellipsoid(at(a + fw * 2.95 * s + sd * 0.45 * s, 0.68), v(0.5, 0.55, 0.45) * s, m), 0.12), // big toe
        add(Cuboid(at(a + fw * 1.25 * s, 0.17), v(1.12, 2.45, 0.17) * s, 0.12 * s, m), 0.08),         // sole
    ];
    let welt = |i: i32| {
        let q = (i as f64 * 20.0).to_radians();
        at(a + fw * (1.25 + 2.3 * q.sin()) * s + sd * 1.08 * q.cos() * s, 0.42)
    };
    (ops, det, (0..18).map(welt).collect())
}

/// Healed scar along the surface points hit by rays (start, direction): a raised welt split by a groove of radius r,
/// crossed by stitch marks.
pub fn scar(cfg: &Cfg, f: &mut Field, rays: &[(V3, V3)], r: f64) {
    let mut pts: Vec<(V3, V3)> = Vec::new();
    for (p, n) in rays_points(f, rays, 0.0, 6.0) {
        if pts.last().is_none_or(|q| (p - q.0).len() < 2.2) {
            pts.push((p, n)); // hits that jump to another surface are dropped
        }
    }
    if pts.len() < 2 {
        return;
    }
    let rw = cfg.pick(0.4, 0.6);
    let welt: Vec<V3> = pts.iter().map(|(p, n)| *p - *n * (rw - 0.16)).collect();
    tube(f, &welt, &vec![rw; pts.len()], 0.12, false);
    if cfg.fdm {
        return;
    }
    let cut: Vec<V3> = pts.iter().map(|(p, n)| *p + *n * 0.1).collect();
    tube(f, &cut, &vec![r; pts.len()], 0.05, true);
    for w in pts.windows(2) {
        let ((p, n), (q, _)) = (w[0], w[1]);
        let m = (p + q) / 2.0 + n * 0.1;
        let x = n.cross(q - p).unit() * 0.32;
        f.sub(rod(m - x, m + x, 0.06), 0.02);
    }
}

//! Goblin skirmishers (scimitar, bow): the head, sinewy limbs, clawed hands and feet, cloth wraps and scimitar of `detailed/goblin_scimitar.py`.
use crate::Cfg;
use crate::geom::{M3, UP, V3, basis, frame, interp, linspace, rot, v};
use crate::kits::common::Local;
use crate::kits::insect::polygon;
use crate::kits::limbs::FlatCone;
use crate::kits::monster::{bugbear, imp};
use crate::kits::place::Union;
use crate::kits::prims::Diff;
use crate::kits::snake::ProfileLimb;
use crate::kits::{biped, garb, outfit};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Prim, Sphere, add, sub};
use std::f64::consts::PI;

/// Long, low skull (its center and radii): the forehead slopes back.
const CRANIUM: (V3, V3) = (v(0.0, 0.45, 0.3), v(1.95, 2.0, 1.7));

/// Long goblin ear swept back and out from the side of the skull to a point. A flat cartilage leaf
/// (thick at the root) with a rolled helix rim along the upper edge, a smaller rim on the lower edge,
/// the scapha groove inside the helix, an antihelix ridge forking at its root, a deep concha bowl, a
/// tragus and a small lobe. Notches (more on a torn ear) are cut from the ear alone, so never from the
/// skull. Returns ops.
pub fn ear_ops(cfg: &Cfg, pp: impl Fn(V3) -> V3, rrr: M3, sx: f64, torn: bool) -> Vec<Op> {
    let b0 = pp(v(sx * 1.75, 0.45, 0.0));
    let tip = pp(v(sx * 4.8, 2.85, 2.1 - (if torn { 0.4 } else { 0.0 }))); // swept back, a little drooped
    let e = (tip - b0).unit();
    let lr = (tip - b0).len();
    let n = (rrr * v(sx * 0.5, -1.0, 0.45)).perp(e); // front face
    let mut sd = n.cross(e).unit();
    if sd.dot(rrr * v(0.0, 0.0, 1.0)) < 0.0 {
        sd = -sd; // sd: toward the upper (helix) edge
    }
    let t = cfg.pick(1.1, 1.2);
    let (r0, r1) = (1.0, cfg.r_feature(0.13));
    let hw = |u: f64| r0 + (r1 - r0) * u;
    let mm = M3([sd, n, e]);
    let ww = |u: f64, s: f64, z: f64| b0 + e * u * lr + sd * s + n * z;
    // fuller lower edge (convex)
    let mut leaf = vec![
        Box::new(FlatCone::new(b0, tip, r0, r1, t, sd).rounded(0.3 * t)) as Box<dyn Prim>,
        Box::new(Ellipsoid(ww(0.28, -0.2, 0.0), v(0.95, t * 0.5, 0.32 * lr), mm)),
    ];
    let rim = linspace(0.02, 0.93, 12).map(|u| ww(u, hw(u) * 0.97 - 0.1, t * 0.2)).collect::<Vec<_>>();
    let rr = linspace(0.02, 0.93, 12).map(|u| cfg.r_feature(0.27 - 0.1 * u)).collect::<Vec<_>>();
    for i in 0..rim.len() - 1 {
        // rolled helix along the upper edge
        leaf.push(Box::new(Cone(rim[i], rim[i + 1], rr[i], rr[i + 1])));
    }
    let low = linspace(0.05, 0.6, 6)
        .map(|u| ww(u, -(hw(u) + 0.2 * (PI * (u / 0.56).min(1.0)).sin()) * 0.97 + 0.08, t * 0.15))
        .collect::<Vec<_>>();
    for (a, b) in low.windows(2).map(|w| (w[0], w[1])) {
        // thinner rim on the lower edge
        leaf.push(Box::new(Cone(a, b, cfg.r_feature(0.2), cfg.r_feature(0.2))));
    }
    let mut holes: Vec<Box<dyn Prim>> = Vec::new();
    let dep = cfg.pick(0.24, 0.14); // cupped blade: a shallow bowl down the front face, narrowing to the tip
    let (ca, cb) = (0.85, 0.3); // one smooth tapered cut along the blade, so the bowl has no beads
    holes.push(Box::new(Cone(
        ww(0.17, hw(0.17) * 0.1, t * 0.5 + ca - dep),
        ww(0.74, hw(0.74) * 0.05, t * 0.5 + cb - dep * 0.35),
        ca,
        cb,
    )));
    if !cfg.fdm {
        for [u0, u1] in [[0.22, 0.5], [0.5, 0.78]] {
            // scapha: a soft groove inside the helix
            holes.push(Box::new(Cone(ww(u0, hw(u0) - 0.42, t * 0.5 + 0.12), ww(u1, hw(u1) - 0.32, t * 0.5 + 0.12), 0.16, 0.12)));
        }
    }
    holes.push(Box::new(Ellipsoid(ww(0.16, -0.12, t * 0.5 + 0.33), v(0.5, 0.42, 0.55), mm))); // concha bowl
    let notch = match (cfg.fdm, torn) {
        (false, true) => vec![(0.4, -1.0, 0.22), (0.36, 1.0, 0.34), (0.74, 1.0, 0.24)],
        (false, false) => vec![(0.4, -1.0, 0.22), (0.55, 1.0, 0.24)],
        (true, true) => vec![(0.4, 1.0, 0.45)], // one broad bite; small notches leave lips under 1.0 mm
        (true, false) => Vec::new(),
    };
    for (u, side, r) in notch {
        let edge = hw(u) + (if side < 0.0 { 0.2 * (PI * (u / 0.56).min(1.0)).sin() } else { 0.0 });
        holes.push(Box::new(Sphere(ww(u, side * (edge + r * cfg.pick(0.35, 0.05)), 0.0), r)));
    }
    let ear = Diff(Union(leaf, 0.12), Union(holes, 0.0), 0.08);
    // root blended into the skull
    let mut ops = vec![add(Ellipsoid(b0 - e * 0.15, v(0.75, 0.6, 0.7), mm), 0.35), add(ear, 0.2)];
    // antihelix: a ridge from above the concha out along the middle of the ear, its root forked (crura)
    ops.push(add(Cone(ww(0.27, 0.02, t * 0.45), ww(0.7, hw(0.7) - 0.62, t * 0.4), 0.2, 0.15), 0.08));
    ops.push(add(Cone(ww(0.27, 0.02, t * 0.45), ww(0.17, 0.42, t * 0.42), 0.18, 0.15), 0.08));
    ops.push(add(Ellipsoid(ww(0.06, -0.2, t * 0.5 - 0.02), v(0.24, 0.14, 0.2), mm), 0.12)); // tragus, a flattened flap
    ops.push(add(Ellipsoid(ww(0.1, -0.95, -0.05), v(0.38, t * 0.5, 0.35), mm), 0.15)); // lobe
    ops
}

/// Goblin head (local -Y forward). Returns (body ops, detail ops, ear ops).
pub fn head_ops(cfg: &Cfg, c: V3, rr: M3) -> (Vec<Op>, Vec<Op>, Vec<Op>) {
    let cc = c;
    let pp = |q: V3| cc + rr * q;
    let ee = |q: V3, rad: V3, rl: Option<M3>| Ellipsoid(pp(q), rad, rl.map_or(rr, |rl| rr * rl));
    // occiput sloping forehead heavy brow ridge midface upper lip over the muzzle lower jaw, narrowing to the chin underbite: the jaw juts past the lip chin
    let mut body = vec![
        add(ee(CRANIUM.0, CRANIUM.1, None), 0.0),
        add(ee(v(0.0, 1.45, 0.1), v(1.55, 1.15, 1.35), None), 0.5),
        add(ee(v(0.0, -0.85, 0.65), v(1.55, 1.0, 0.8), Some(rot(-32.0, 0.0, 0.0))), 0.6),
        add(ee(v(0.0, -1.55, 0.4), v(1.65, 0.5, 0.36), None), 0.35),
        add(ee(v(0.0, -1.3, -0.5), v(1.3, 0.95, 0.85), None), 0.45),
        add(ee(v(0.0, -1.9, -0.95), v(0.9, 0.55, 0.32), None), 0.3),
        add(ee(v(0.0, -1.2, -1.3), v(1.12, 1.1, 0.55), None), 0.45),
        add(ee(v(0.0, -2.05, -1.5), v(0.85, 0.5, 0.3), None), 0.3),
        add(ee(v(0.0, -2.1, -1.8), v(0.5, 0.38, 0.3), None), 0.25),
    ];
    for sx in [-1.0, 1.0] {
        body.push(add(ee(v(sx * 0.72, -1.78, 0.42), v(0.62, 0.38, 0.3), Some(rot(0.0, -sx * 18.0, 0.0))), 0.2)); // brow bosses
        body.push(add(ee(v(sx * 1.15, -1.25, -0.22), v(0.6, 0.55, 0.4), None), 0.3)); // cheekbones
        body.push(add(ee(v(sx * 1.2, -0.4, -1.1), v(0.4, 0.55, 0.45), None), 0.35)); // jaw angles
    }
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        det.push(sub(Sphere(pp(v(sx * 0.72, -2.0, 0.04)), 0.36), 0.28)); // deep eye sockets under the brow
        det.push(sub(ee(v(sx * 1.3, -1.45, -0.78), v(0.32, 0.25, 0.32), None), 0.25)); // hollow cheeks
        let ec = v(sx * 0.72, -1.8, 0.0);
        det.push(add(Sphere(pp(ec), 0.26), 0.02)); // eyes
        // hooded upper lids, angry tilt
        det.push(add(ee(v(ec[0], ec[1] - 0.02, 0.11), v(0.36, 0.29, 0.2), Some(rot(0.0, -sx * 14.0, 0.0))), 0.08));
        det.push(add(ee(v(ec[0], ec[1] + 0.01, -0.14), v(0.33, 0.27, 0.13), None), 0.07)); // lower lids
        det.push(add(ee(v(sx * 0.78, -1.78, -0.36), v(0.38, 0.2, 0.13), None), 0.08)); // bags under the eyes
        if !cfg.fdm {
            det.push(sub(Sphere(pp(v(sx * 0.7, -2.07, -0.01)), 0.08), 0.02)); // pupils
        }
    }
    // long hooked nose: a hump on the bridge, the tip hooking down over the mouth, flared wings
    let nr = cfg.pick(0.04, 0.2); // FDM: a thicker nose
    // hump hook septum
    det.push(add(Cone(pp(v(0.0, -1.95, 0.3)), pp(v(0.0, -2.7, -0.1)), 0.3 + nr, 0.3 + nr), 0.15));
    det.push(add(Sphere(pp(v(0.0, -2.48, 0.02)), 0.32), 0.1));
    det.push(add(Cone(pp(v(0.0, -2.7, -0.1)), pp(v(0.0, -3.25, -0.55)), 0.31 + nr, 0.3 + nr), 0.1));
    det.push(add(Cone(pp(v(0.0, -3.25, -0.55)), pp(v(0.0, -3.12, -0.95)), 0.3 + nr, 0.26 + nr), 0.08));
    det.push(add(Cone(pp(v(0.0, -3.05, -0.92)), pp(v(0.0, -2.45, -0.85)), 0.22, 0.18), 0.1));
    for sx in [-1.0, 1.0] {
        det.push(add(ee(v(sx * 0.28, -2.6, -0.7), v(0.24, 0.34, 0.22), None), 0.1)); // nostril wings
        det.push(sub(ee(v(sx * 0.2, -2.75, -0.9), v(0.08, 0.1, 0.07), None), 0.03)); // nostrils
    }
    // wide, thin-lipped mouth with downturned corners over the underbite
    let hw = 1.25;
    let mouth = |x: f64, dy: f64, dz: f64| pp(v(x, -2.28 + 0.6 * (x / hw).powi(2) + dy, -1.13 - 0.14 * (x / hw).powi(2) + dz));
    let xs = linspace(-hw, hw, 9).collect::<Vec<_>>();
    for (a, b) in xs.windows(2).map(|w| (w[0], w[1])) {
        // mouth slit
        det.push(sub(Cone(mouth(a, 0.0, 0.0), mouth(b, 0.0, 0.0), cfg.pick(0.11, 0.15), cfg.pick(0.11, 0.15)), 0.05));
    }
    for (a, b) in xs[1..xs.len() - 2].iter().copied().zip(xs[2..xs.len() - 1].iter().copied()) {
        det.push(add(Cone(mouth(a, -0.04, 0.18), mouth(b, -0.04, 0.18), 0.15, 0.15), 0.08)); // thin upper lip
        det.push(add(Cone(mouth(a, -0.14, -0.21), mouth(b, -0.14, -0.21), 0.16, 0.16), 0.08)); // lower lip, pushed forward
    }
    // uneven fangs: a long lower fang on the left, a broken one on the right, a small upper fang
    for (x, ln, brk) in [(0.58, 0.6, false), (-0.62, 0.42, true)] {
        let b = mouth(x, -0.16, -0.25);
        let tp = b + rr * v(x * 0.12, -0.18, ln);
        det.push(add(Cone(b, tp, cfg.r_feature(0.21), if brk { cfg.r_feature(0.17) * 0.85 } else { cfg.tip(0.15) }), 0.05));
    }
    det.push(add(Cone(mouth(-0.3, -0.05, 0.12), mouth(-0.32, -0.1, -0.22), cfg.r_feature(0.14), cfg.tip(0.06)), 0.03));
    let mut ears = Vec::new();
    for sx in [-1.0, 1.0] {
        ears.extend(ear_ops(cfg, &pp, rr, sx, sx < 0.0));
    }
    (body, det, ears)
}

/// Creases cut along the surface (rays from the head centre): forehead creases, frown furrows, crow's
/// feet, nasolabial folds, creases at the mouth corners; warts on the nose, cheek and brow.
pub fn head_wrinkles(cfg: &Cfg, f: &mut Field, c: V3, rr: M3) {
    let cc = c;
    let mut groove = |dirs: &[V3], r: f64, depth: f64| {
        let pts = biped::rays_points(f, &dirs.iter().copied().map(|d| (cc, rr * d.unit())).collect::<Vec<_>>(), 0.0, 5.0)
            .into_iter()
            .map(|(p, _)| p)
            .collect::<Vec<_>>();
        if pts.len() > 1 {
            biped::tube_even(
                f,
                &pts.iter().copied().map(|p| p + (p - cc) / (p - cc).len() * depth).collect::<Vec<_>>(),
                r,
                0.03,
                true,
            );
        }
    };
    if cfg.fdm {
        return;
    }
    for (j, z) in [0.62, 0.8, 0.98].into_iter().enumerate() {
        // forehead creases, wavering
        groove(
            &linspace(-0.6 + 0.1 * j as f64, 0.6 - 0.05 * j as f64, 7)
                .map(|x| v(x, -1.0, z + 0.05 * (4.0 * x + j as f64).sin()))
                .collect::<Vec<_>>(),
            0.08,
            0.03,
        );
    }
    for sx in [-1.0, 1.0] {
        groove(&[v(sx * 0.14, -1.0, 0.36), v(sx * 0.17, -1.0, 0.5), v(sx * 0.21, -1.0, 0.64)], 0.08, 0.03); // frown furrows
        for dz in [-0.14, 0.0, 0.14] {
            // crow's feet
            groove(&[v(sx * 0.82, -0.62, 0.02 + dz * 0.3), v(sx * 0.95, -0.42, 0.02 + dz)], 0.07, 0.03);
        }
        // nasolabial
        groove(
            &[v(sx * 0.22, -1.0, -0.33), v(sx * 0.32, -1.0, -0.45), v(sx * 0.43, -1.0, -0.6), v(sx * 0.52, -1.0, -0.72)],
            0.09,
            0.03,
        );
        // mouth-corner creases
        groove(&[v(sx * 0.66, -0.85, -0.62), v(sx * 0.7, -0.85, -0.76), v(sx * 0.7, -0.85, -0.92)], 0.07, 0.03);
    }
    for (q, r) in [
        (v(0.13, -1.0, -0.12), 0.12),
        (v(-0.55, -0.7, -0.35), 0.15),
        (v(0.5, -0.9, 0.38), 0.11),
        (v(-0.6, -0.3, 0.55), 0.13),
        (v(0.75, -0.55, -0.62), 0.12),
    ] {
        if let Some(p) = f.surface_point(cc, rr * q.unit(), 5.0) {
            f.add(Sphere(p - (p - cc).unit() * r * 0.45, r), 0.05); // warts, half sunk
        }
    }
}

pub fn head_top(c: V3, rr: M3) -> f64 {
    let cz = c + rr * CRANIUM.0;
    cz[2] + (0..3).map(|i| (rr.0[i][2] * CRANIUM.1[i]).powi(2)).sum::<f64>().sqrt()
}

/// Back of the neck: the trapezius rising from the upper back into the base of the skull, a pair of
/// splenius cords either side of the nuchal furrow and a low occipital ridge, so the head sits on a
/// muscled nape rather than a stalk. L: trunk frame, P: head-local point map.
pub fn nape_ops(cfg: &Cfg, ll: &Local, pp: impl Fn(V3) -> V3) -> Vec<Op> {
    // nape occipital ridge
    let mut ops = vec![
        add(Cone(ll.p(v(0.0, 0.85, 4.35)), pp(v(0.0, 1.2, -0.75)), 0.85, 0.6), 0.5),
        add(Ellipsoid(pp(v(0.0, 1.55, -0.35)), v(1.05, 0.32, 0.3), M3::ID), 0.35),
    ];
    for sx in [-1.0, 1.0] {
        // splenius
        ops.push(add(
            Cone(ll.p(v(sx * 0.55, 0.95, 4.2)), pp(v(sx * 0.5, 1.35, -0.55)), cfg.pick(0.3, 0.5), cfg.pick(0.26, 0.5)),
            0.25,
        ));
        // upper trapezius
        ops.push(add(
            Cone(ll.p(v(sx * 1.7, 0.35, 4.3)), pp(v(sx * 0.35, 1.25, -0.85)), cfg.pick(0.4, 0.5), cfg.pick(0.3, 0.5)),
            0.4,
        ));
    }
    if !cfg.fdm {
        ops.push(sub(Cone(ll.p(v(0.0, 1.15, 4.45)), pp(v(0.0, 1.42, -0.8)), 0.1, 0.09), 0.1)); // nuchal furrow
    }
    ops
}

/// Lean goblin trunk in the local frame L (x left, -y forward, z up from the pelvis). Returns (ops,
/// clothing shells [(centre, radii, R, k)]).
pub fn torso_ops(ll: &Local) -> (Vec<Op>, Vec<(V3, V3, M3, f64)>) {
    let rr = ll.r;
    // pelvis small pot belly ribcage hunched upper back
    let parts = vec![
        (v(0.0, 0.15, 0.0), v(1.7, 1.25, 1.15), 0.0),
        (v(0.0, -0.4, 1.35), v(1.45, 1.2, 1.1), 0.75),
        (v(0.0, -0.05, 2.95), v(1.85, 1.4, 1.6), 0.75),
        (v(0.0, 0.6, 3.85), v(1.75, 1.15, 1.05), 0.65),
    ];
    let shells = parts.iter().copied().map(|(q, r, k)| (ll.p(q), r, rr, k)).collect::<Vec<_>>();
    let mut ops = shells.iter().copied().map(|(c, rrr, rrrr, k)| add(Ellipsoid(c, rrr, rrrr), k)).collect::<Vec<_>>();
    for sx in [-1.0, 1.0] {
        // thin pectorals trapezius scapulae obliques over the hips
        ops.push(add(ll.ell(v(sx * 0.82, -1.08, 3.72), v(0.88, 0.36, 0.58), M3::ID), 0.35));
        ops.push(add(ll.cone(v(sx * 0.3, 0.5, 4.7), v(sx * 2.0, 0.3, 4.35), 0.55, 0.36), 0.45));
        ops.push(add(ll.ell(v(sx * 1.05, 1.3, 3.45), v(0.8, 0.32, 1.05), rot(0.0, sx * 10.0, sx * 12.0)), 0.3));
        ops.push(add(ll.ell(v(sx * 1.55, -0.25, 1.4), v(0.45, 0.9, 0.85), M3::ID), 0.5));
    }
    ops.push(sub(ll.cone(v(0.0, 1.58, 1.3), v(0.0, 1.62, 4.0), 0.12, 0.12), 0.12)); // spinal furrow
    (ops, shells)
}

/// Thin, sinewy arm built from swept elliptical sections (imp `_Limb`) with a radius profile instead of
/// tubes meeting in ball joints: a stringy three-headed deltoid over the shoulder, a thin biceps belly on
/// the flexion side and the triceps behind, narrowing to the elbow; a knobbly elbow (olecranon and
/// epicondyles); the brachioradialis and flexor mass high on the forearm wasting to a flattened, bony
/// wrist with the ulnar styloid.
pub fn arm_ops(cfg: &Cfg, ss: V3, ee: V3, ww: V3) -> Vec<Op> {
    let (ua, fa) = (ee - ss, ww - ee);
    let fl_u = fa.perp(ua); // flexion side of the upper arm
    let fl_f = (-ua).perp(fa);
    let out_f = fa.cross(fl_f).unit();
    let side = ua.cross(fl_u).unit();
    let fwd = v(0.0, -1.0, 0.0);
    let k = cfg.pick(1.0, 1.12); // FDM: a little fuller so the wrist stays above the 1.0 mm minimum
    let up_prof = [
        (0.0, 0.5 * k, 0.5 * k, 0.0),
        (0.18, 0.47 * k, 0.48 * k, 0.02),
        (0.48, 0.37 * k, 0.43 * k, 0.07),
        (0.8, 0.3 * k, 0.31 * k, 0.02),
        (1.0, 0.34 * k, 0.3 * k, -0.04),
    ];
    let fa_prof = [
        (0.0, 0.34 * k, 0.31 * k, -0.02),
        (0.22, 0.4 * k, 0.36 * k, 0.05),
        (0.55, 0.31 * k, 0.28 * k, 0.03),
        (0.88, 0.27 * k, 0.19 * k, 0.0),
        (1.0, 0.29 * k, 0.21 * k, 0.0),
    ];
    // deltoid, front head middle head rear head olecranon epicondyles brachioradialis ulnar styloid
    vec![
        add(ProfileLimb::new(cfg, ss, ee, fl_u, &up_prof), 0.22),
        add(ProfileLimb::new(cfg, ee, ww, fl_f, &fa_prof), 0.18),
        add(bugbear::seg_ell(ss, ee, 0.13, v(0.4, 0.36, 0.8), fwd.perp(ua) * 0.26, fwd), 0.12),
        add(bugbear::seg_ell(ss, ee, 0.12, v(0.4, 0.38, 0.85), v(ss[0].signum(), 0.0, 0.3).perp(ua) * 0.12, fwd), 0.14),
        add(bugbear::seg_ell(ss, ee, 0.15, v(0.38, 0.34, 0.8), -fwd.perp(ua) * 0.26, fwd), 0.12),
        add(Ellipsoid(ee - fl_u * 0.27 + ua.unit() * 0.05, v(0.2, 0.22, 0.27), basis(-fl_u, ua)), 0.08),
        add(Sphere(ee + side * 0.27 - fl_u * 0.04, 0.15), 0.07),
        add(Sphere(ee - side * 0.27 - fl_u * 0.04, 0.15), 0.07),
        add(bugbear::seg_ell(ee, ww, 0.25, v(0.27, 0.25, 0.65), out_f * 0.16 + fl_f * 0.08, fl_f), 0.12),
        add(Sphere(ww - out_f * 0.24 - fl_f * 0.04, 0.13), 0.05),
    ]
}

/// Thin goblin leg from swept elliptical sections with a radius profile (no ball joints): a lean
/// quadriceps belly high on the front of the thigh with the teardrop vastus medialis above the knee,
/// hamstrings behind; a knobbly knee (kneecap, femoral condyles, tibial tuberosity); a shin whose calf
/// belly sits high behind and wastes to a thin ankle, with a sharp tibial crest down the front and the
/// malleoli. Returns (ops, shin front direction).
pub fn leg_ops(cfg: &Cfg, hp: V3, kk: V3, aa: V3, side: f64) -> (Vec<Op>, V3) {
    let kf = (kk - (hp + aa) / 2.0).perp(aa - hp); // the way the knee points
    let tf = kf.perp(kk - hp);
    let sf = kf.perp(aa - kk);
    let sd = (aa - kk).cross(sf).unit() * side;
    let k = cfg.pick(1.0, 1.08);
    let th_prof = [
        (0.0, 0.92 * k, 0.88 * k, 0.0),
        (0.3, 0.82 * k, 0.86 * k, 0.1),
        (0.65, 0.64 * k, 0.66 * k, 0.06),
        (0.9, 0.52 * k, 0.5 * k, 0.0),
        (1.0, 0.52 * k, 0.47 * k, -0.02),
    ];
    let sh_prof = [
        (0.0, 0.5 * k, 0.48 * k, 0.0),
        (0.24, 0.45 * k, 0.62 * k, -0.15),
        (0.55, 0.37 * k, 0.45 * k, -0.08),
        (0.86, 0.27 * k, 0.29 * k, 0.0),
        (1.0, 0.31 * k, 0.29 * k, 0.0),
    ];
    // vastus medialis kneecap femoral condyles tibial tuberosity tibial crest malleoli
    (
        vec![
            add(ProfileLimb::new(cfg, hp, kk, tf, &th_prof), 0.3),
            add(ProfileLimb::new(cfg, kk, aa, sf, &sh_prof), 0.22),
            add(
                bugbear::seg_ell(hp, kk, 0.78, v(0.36, 0.32, 0.52), tf * 0.16 + (kk - hp).cross(tf).unit() * side * 0.24, tf),
                0.14,
            ),
            add(Ellipsoid(kk + kf * 0.34, v(0.24, 0.27, 0.2), basis(kf, aa - kk)), 0.12),
            add(Ellipsoid(kk + sd * 0.25 - kf * 0.05, v(0.2, 0.3, 0.17), basis(sd, aa - kk)), 0.16),
            add(Ellipsoid(kk - sd * 0.25 - kf * 0.05, v(0.2, 0.3, 0.17), basis(sd, aa - kk)), 0.16),
            add(Sphere((kk + (aa - kk) * 0.14) + sf * 0.28, 0.15), 0.12),
            add(
                Cone(
                    (kk + (aa - kk) * 0.17) + sf * 0.27,
                    (kk + (aa - kk) * 0.85) + sf * 0.16,
                    cfg.r_feature(0.13),
                    cfg.r_feature(0.11),
                ),
                0.1,
            ),
            add(Sphere(aa + sd * 0.24, 0.17), 0.06),
            add(Sphere(aa - sd * 0.24 - sf * 0.03, 0.16), 0.06),
        ],
        sf,
    )
}

/// Long-toed goblin foot: heel, a long instep with extensor tendons, the Achilles tendon, and four long
/// toes of waisted phalanges with knuckle swellings (imp `_digit`), raised at the first knuckle and curling
/// down so the hooked claws dig into the ground. side: +1 left, -1 right (the big toe on the inside).
/// Returns (body ops, detail ops).
pub fn foot_ops(cfg: &Cfg, aa: V3, fwd: V3, ground: f64, side: f64, heel_lift: f64, s: f64, shin: V3) -> (Vec<Op>, Vec<Op>) {
    let fw = v(fwd[0], fwd[1], 0.0).unit();
    let sd = v(0.0, 0.0, 1.0).cross(fw) * side; // toward the inside of the foot
    let up = v(0.0, 0.0, 1.0);
    let g = ground;
    let heel = {
        let q = aa - fw * 0.5 * s;
        v(q[0], q[1], g + 0.36 + heel_lift)
    };
    let ball = {
        let q = aa + fw * 1.65 * s;
        v(q[0], q[1], g + 0.32)
    };
    let mm = basis(up, fw);
    // heel instep, widening ball of the foot Achilles tendon
    let ops = vec![
        add(Ellipsoid(heel, v(0.42, 0.5, 0.38) * s, mm), 0.25),
        add(
            ProfileLimb::new(
                cfg,
                aa,
                ball + up * 0.05,
                up,
                &[(0.0, 0.38 * s, 0.34 * s, 0.0), (0.45, 0.5 * s, 0.3 * s, 0.0), (1.0, 0.62 * s, 0.28 * s, 0.0)],
            ),
            0.3,
        ),
        add(Ellipsoid(ball, v(0.7 * s, 0.42 * s, 0.32 * s), mm), 0.2),
        add(Cone(aa + shin.unit() * 1.1 - fw * 0.3, heel + up * 0.15 - fw * 0.05, 0.2, 0.24), 0.15),
    ];
    let mut det = Vec::new();
    let rt = cfg.pick(0.29, 0.5);
    // (offset, splay, length, girth)
    let toes = [[0.42_f64, -12.0_f64, 1.5, 1.1], [0.14, -3.0, 1.6, 1.0], [-0.15, 7.0, 1.45, 0.94], [-0.42, 17.0, 1.2, 0.88]];
    for [x, ang, ln, gth] in toes {
        let a = ang.to_radians();
        let d = (fw * a.cos() - sd * a.sin()).unit();
        let mut root = ball + sd * x * s + fw * 0.05;
        root[2] = g + (rt * gth).max(cfg.pick(0.29, 0.5)) + 0.04;
        let ll = ln * s;
        let d0 = (d + up * 0.32).unit(); // raised first knuckle
        let ax = up.cross(d).unit(); // positive curl bends the toe down
        det.push(add(Ellipsoid(root, v(0.28 * gth, 0.3, 0.26), basis(up, d)), 0.12)); // metatarsal head
        imp::digit(cfg, &mut det, root, d0, ax, &[ll * 0.4, ll * 0.33, ll * 0.27], rt * gth, 24.0, (0.42 * s, 55.0), Some(up));
        if !cfg.fdm {
            // extensor tendon from the ankle to the knuckle
            det.push(add(Cone(aa + (ball - aa) * 0.3 + up * 0.22, root + up * 0.2 - d * 0.1, 0.09, 0.08), 0.08));
        }
    }
    (ops, det)
}

/// Goblin hand gripping a bar of radius rh at c: back of the hand toward `out`, long three-segment
/// fingers (four on resin, three on FDM) with knuckles wrapped round the bar, pointed nails, the thumb
/// over the index finger at the `thumb_end` (+1 / -1 along axis) end. Returns ops.
pub fn grip_hand_ops(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, thumb_end: f64, a1: f64) -> Vec<Op> {
    let (u, vv, w) = frame(axis, out);
    let nf = cfg.choose(4, 3);
    let rf = cfg.pick(0.3, 0.5);
    let sp = cfg.pick(0.56, 0.98);
    let mh = M3([u, vv, w]);
    let mut ops = vec![add(Ellipsoid(c + vv * (rh + 0.5), v(0.75, 0.45, nf as f64 * sp * 0.55 + 0.15), mh), 0.25)];
    let rr = rh + rf * 0.95;
    let ring = |z: f64, a: f64, r: f64| c + w * z + (vv * a.cos() + u * a.sin()) * r;
    for kf in 0..nf {
        let z = (kf as f64 - (nf as f64 - 1.0) / 2.0) * sp;
        let [a0, j1, j2, ae] = [-35.0_f64, 55.0, 140.0, a1].map(|q| q.to_radians());
        ops.push(add(Sphere(ring(z, a0, rr + 0.12), rf * 1.18), 0.1)); // knuckle
        for [p, q] in [[a0, j1], [j1, j2], [j2, ae]] {
            ops.push(add(Cone(ring(z, p, rr), ring(z, q, rr), rf, rf), 0.06));
        }
        for q in [j1, j2] {
            ops.push(add(Sphere(ring(z, q, rr + 0.04), rf * 1.1), 0.05)); // finger joints
        }
        let tp = ring(z, ae, rr);
        let tg = vv * -ae.sin() + u * ae.cos();
        let inward = -(vv * ae.cos() + u * ae.sin());
        ops.push(add(Cone(tp, tp + tg * 0.32 + inward * 0.12, cfg.r_feature(0.24), cfg.tip(0.07)), 0.04)); // nail
        if !cfg.fdm {
            // tendon over the back of the hand
            ops.push(add(Cone(c + vv * (rh + 0.9) + w * z * 0.5, ring(z, a0, rr + 0.25), 0.1, 0.1), 0.08));
        }
    }
    let zt = thumb_end * ((nf as f64 - 1.0) / 2.0 * sp + 0.25);
    let t0 = c + vv * (rh + 0.35) + u * (rh + 0.35) + w * (zt - thumb_end * 0.35);
    let t1 = c + vv * 0.05 - u * (rh + 0.4) + w * (zt + thumb_end * 0.1);
    ops.push(add(Cone(t0, t1, 0.36, 0.3), 0.12)); // thumb over the index finger
    ops.push(add(Sphere(t0 + (t1 - t0) * 0.45 + (t0 + (t1 - t0) * 0.45 - c).unit() * 0.12, 0.3), 0.06)); // thumb knuckle
    ops.push(add(Cone(t1, t1 - u * 0.25 - vv * 0.15 + w * thumb_end * 0.05, cfg.r_feature(0.22), cfg.tip(0.07)), 0.04));
    ops
}

/// Distance from a point to the open polyline.
fn line_dist(x: f64, y: f64, line: &[[f64; 2]]) -> f64 {
    let near = line.windows(2).map(|w| {
        let ([ax, ay], [bx, by]) = (w[0], w[1]);
        let (ex, ey, wx, wy) = (bx - ax, by - ay, x - ax, y - ay);
        let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey + 1e-12)).clamp(0.0, 1.0);
        (wx - ex * t).powi(2) + (wy - ey * t).powi(2)
    });
    near.fold(f64::INFINITY, f64::min).sqrt()
}

/// Curved blade in the frame m (along the blade, toward the cutting edge, through the faces) at o. The half thickness is
/// a lens: thin (te / 2) at the cutting edge and the false edge, rising convexly to the squared spine, whose thickness
/// goes from t.0 at the guard to t.1 at the tip; a ground bevel along both edges leaves a crease on the convex face.
struct ScimitarBlade {
    o: V3,
    m: M3,
    outline: Vec<[f64; 2]>,
    edges: [Vec<[f64; 2]>; 2],
    width: (Vec<f64>, Vec<f64>),
    len: f64,
    t: (f64, f64),
    te: f64,
    /// The spine, if a smooth groove runs parallel to it.
    fuller: Option<Vec<[f64; 2]>>,
}

impl Prim for ScimitarBlade {
    fn bbox(&self) -> (V3, V3) {
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for q in &self.outline {
            for k in 0..2 {
                (lo[k], hi[k]) = (lo[k].min(q[k] - 0.2), hi[k].max(q[k] + 0.2));
            }
        }
        let corners = (0..8).map(|i| {
            let side = |bit: usize, k: usize| if i & bit == 0 { lo[k] } else { hi[k] };
            self.o + self.m * v(side(1, 0), side(2, 1), if i & 4 == 0 { -self.t.0 } else { self.t.0 })
        });
        corners.fold((V3::splat(f64::MAX), V3::splat(f64::MIN)), |(a, b), q| (a.min(q), b.max(q)))
    }
    fn at(&self, p: V3) -> f64 {
        let V3([a, b, n]) = self.m.inv(p - self.o);
        let s = line_dist(a, b, &self.edges[0]).min(line_dist(a, b, &self.edges[1]));
        let w = interp(a, &self.width.0, &self.width.1);
        let tb = (self.t.0 + (self.t.1 - self.t.0) * (a / self.len).clamp(0.0, 1.0)) / 2.0;
        let x = (s / (0.8 * w)).clamp(0.0, 1.0);
        let lens = self.te / 2.0 + (tb - self.te / 2.0) * (1.0 - (1.0 - x).powi(2));
        let mut half = lens.min(self.te / 2.0 + 0.5 * s);
        if let Some(spine) = &self.fuller {
            let ramp = (a / 0.6).clamp(0.0, 1.0) * ((0.6 * self.len - a) / 1.2).clamp(0.0, 1.0);
            half -= 0.09 * ramp * (-((line_dist(a, b, spine) - 0.3) / 0.11).powi(2)).exp();
        }
        polygon([a, b], &self.outline).max((n.abs() - half) * 0.85)
    }
}

/// Forged scimitar gripped at hc, the blade along `axis` curving back toward the spine, its cutting edge
/// toward `edge`. Returns the blade root.
pub fn scimitar(cfg: &Cfg, f: &mut Field, hc: V3, axis: V3, edge: V3) -> V3 {
    let ll = 7.2;
    let ax = axis.unit();
    let eb = edge.perp(ax);
    let nn = ax.cross(eb);
    let mm = M3([ax, eb, nn]);
    let oo = hc + ax * 1.5; // blade root, just above the guard
    let wd = |a: f64, b: f64, z: f64| oo + ax * a + eb * b + nn * z;
    // outline: spine, clipped false edge, point, convex cutting edge
    let (cb, ce) = cfg.choose((1.75, 1.8), (1.3, 1.9)); // FDM keeps the earlier, gentler outline (#502 thin audit)
    let cl = |a: f64| -cb * (a.max(0.0) / ll).powf(ce); // centre line bends back toward the spine
    let (w0, w1, wp) = cfg.choose((0.5, 0.58, 1.7), (0.52, 0.45, 1.3));
    let we = |u: f64| w0 + w1 * ((u - 0.05) / 0.75).clamp(0.0, 1.0).powf(wp); // narrow at the guard, flaring to the yelman
    let ac = 0.7 * ll;
    let tip = [ll, cl(ll) - 0.28];
    let spine: Vec<_> = linspace(-0.1, ac, 12).map(|a| [a, cl(a) - 0.4]).collect();
    let clipped = vec![spine[11], [0.5 * (ac + ll), 0.5 * (spine[11][1] + tip[1]) + 0.07], tip];
    let mut cutting: Vec<_> = linspace(-0.1, ll, 34)
        .map(|a| {
            let u = a / ll;
            let q = ((u - 0.8) / 0.2).min(1.0);
            [a, if u <= 0.8 { cl(a) + we(u) } else { cl(a) - 0.28 + (we(0.8) + 0.28) * (1.0 - q.powf(1.7)).max(0.0).sqrt() }]
        })
        .collect();
    cutting[33] = tip;
    let outline = spine.iter().chain(&clipped[1..2]).chain(cutting.iter().rev()).copied().collect();
    let wa: Vec<f64> = linspace(0.0, ll, 30).collect();
    let wv = wa.iter().map(|a| (we((a / ll).min(0.8)) + 0.4).max(0.3)).collect();
    let t0 = cfg.pick(1.0, 1.35);
    let bl = ScimitarBlade {
        o: oo,
        m: mm,
        outline,
        edges: [cutting[2..].to_vec(), clipped],
        width: (wa, wv),
        len: ll,
        t: (t0, cfg.pick(0.82, 1.15)),
        te: cfg.pick(0.72, 1.02),
        fuller: (!cfg.fdm).then_some(spine),
    };
    f.add(bl, 0.0);
    let rt = cfg.pick(0.3, 0.52); // a slightly rounded point (FDM: well rounded), not a knife tip
    f.add(Sphere(wd(ll - rt * 0.85, cl(ll) - 0.15, 0.0), rt), 0.15);
    for &(u, r) in cfg.choose(&[(0.33, 0.22), (0.58, 0.2)][..], &[(0.45, 0.38)]) {
        // nicks in the edge
        let a = u * ll;
        // a notch cut through the full thickness of the edge (a sphere left a round pit on the edge flat)
        f.sub(Ellipsoid(wd(a, cl(a) + we(u) + r * 0.35, 0.0), v(r * 1.3, r, 1.2), mm), 0.02);
    }
    // crossguard: a bar across the blade root, knobbed quillons curling toward the blade (edge side)
    // and toward the pommel (spine side), and a langet over the blade
    let gt = cfg.pick(0.45, 0.6);
    f.add(Cuboid(wd(-0.28, 0.1, 0.0), v(0.26, 0.85, gt), 0.12, mm), 0.06);
    let rq = cfg.r_feature(0.36);
    f.add(Cone(wd(-0.28, 0.85, 0.0), wd(-0.05, 1.2, 0.0), rq, rq * 0.95), 0.06);
    f.add(Ellipsoid(wd(0.02, 1.28, 0.0), v(0.32, 0.3, gt.max(cfg.r_feature(0.36))), mm), 0.06);
    f.add(Cone(wd(-0.28, -0.65, 0.0), wd(-0.5, -0.95, 0.0), rq, rq * 0.95), 0.06);
    f.add(Ellipsoid(wd(-0.55, -1.02, 0.0), v(0.32, 0.3, gt.max(cfg.r_feature(0.36))), mm), 0.06);
    f.add(Cuboid(wd(0.18, 0.1, 0.0), v(0.32, 0.4, t0 / 2.0 + 0.1), 0.1, mm), 0.05); // langet
    // grip: curving toward the edge at the pommel, spiral leather wrap, beaked pommel, peened tang
    let rg = cfg.r_haft(0.42);
    let gp = linspace(0.0, 1.0, 6).map(|t| wd(-0.45 - 2.6 * t, 0.12 + 0.35 * t * t, 0.0)).collect::<Vec<_>>();
    biped::tube(f, &gp, &[rg * 0.95, rg, rg, rg, rg * 0.95, rg * 0.9], 0.04, false);
    let n_turn = 6.0;
    let pts = linspace(0.02, 0.98, 60)
        .map(|t| {
            wd(-0.45 - 2.6 * t, 0.12 + 0.35 * t * t, 0.0)
                + (eb * (2.0 * PI * n_turn * t).cos() + nn * (2.0 * PI * n_turn * t).sin()) * (rg + 0.02)
        })
        .collect::<Vec<_>>();
    biped::tube_even(f, &pts, cfg.r_feature(0.16), 0.03, false);
    let pc = wd(-3.25, 0.55, 0.0);
    f.add(Ellipsoid(pc, v(0.42, 0.5, cfg.pick(0.42, 0.55)), mm), 0.1); // pommel cap
    // beak toward the edge
    f.add(Cone(pc + eb * 0.3, pc + eb * 0.85 + ax * 0.25, cfg.r_feature(0.3), cfg.r_feature(0.2)), 0.08);
    f.add(Sphere(pc - ax * 0.4 + eb * 0.05, cfg.r_feature(0.22)), 0.04); // peened tang
    oo
}

/// Cloth strip wound in a spiral round a limb from a to b (rays from the axis), with an optional loose
/// tail hanging from the top end toward `tail`.
pub fn wrap_spiral(cfg: &Cfg, f: &mut Field, a: V3, b: V3, turns: f64, w: f64, tail: Option<V3>) {
    let ax = (b - a).unit();
    let mut pts = biped::rays_points(f, &spiral(a, b, turns), 0.0, 1.0);
    pts.retain(|(p, _)| (*p - a).cross(ax).len() < 1.0); // keep hits on this limb only
    // strap each unbroken run (a ray that slipped past the limb breaks it)
    for run in pts.chunk_by(|a, b| (b.0 - a.0).len() < 0.9).filter(|r| r.len() > 1) {
        biped::strap(cfg, f, run, w, 0.2, 0.06, false, 0, 0.28);
    }
    if let (Some(tail), Some(&(p, nn))) = (tail, pts.last()) {
        let q = p + nn * 0.1 + tail;
        f.add(Cuboid(p + (q - p) * 0.5, v(w / 2.0, cfg.pick(0.3, 0.5), (q - p).len() / 2.0), 0.1, basis(q - p, nn)), 0.08);
    }
}

/// Rays from the axis of a limb that wind round it from a to b.
pub fn spiral(a: V3, b: V3, turns: f64) -> Vec<(V3, V3)> {
    let ax = (b - a).unit();
    let (u, w, _) = frame(ax, UP);
    let at = |t: f64| (2.0 * PI * turns * t).sin_cos();
    linspace(0.0, 1.0, (turns * 12.0) as usize + 1).map(|t| (a + (b - a) * t, u * at(t).1 + w * at(t).0 + ax * 0.15)).collect()
}

/// Hanging hide flap whose ragged hem has short, broad tongues, which print.
pub fn flap(x0: f64, half: (f64, f64), y: (f64, f64), z: (f64, f64), t: f64, seed: u64, folds: (f64, f64, f64)) -> garb::Drape {
    let mut d = garb::Drape::new(x0, half, y, z, t, seed, folds);
    d.rag = (0.45, 1.0 / 1.1);
    d
}

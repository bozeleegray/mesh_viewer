//! Zombie (#62, realism passes #385 and this one), Medium, 25 mm base: a gaunt human corpse shambling
//! forward, shoulders slumped (the right one lower), the back hunched, the head lolling onto its left
//! shoulder, both arms reaching out with the elbows sagging and the wrists hanging slack; the right leg is
//! planted with the knee bent and the left foot drags behind on the tops of its curled toes, which have
//! ploughed a furrow in the earth.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::smoothstep;
use crate::geom::{M3, V3, basis, linspace, rot, v};
use crate::kits::bandit;
use crate::kits::common::{arange, grain};
use crate::kits::human::{fold_path, grad};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::undead::rf;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::undead::{spline, taper};
use crate::noise::Noise2;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Op, Prim, Sphere, Tube, add, sub};
use crate::sdf::{ops_bounds, smax, smin};
use crate::{Built, Cfg, Result, figure};
use crate::Manifold;
use std::f64::consts::PI;
use std::sync::Arc;

fn rx(deg: f64) -> M3 {
    let (c, s) = (deg.to_radians().cos(), deg.to_radians().sin());
    M3([v(1.0, 0.0, 0.0), v(0.0, c, s), v(0.0, -s, c)])
}

fn ry(deg: f64) -> M3 {
    let (c, s) = (deg.to_radians().cos(), deg.to_radians().sin());
    M3([v(c, 0.0, -s), v(0.0, 1.0, 0.0), v(s, 0.0, c)])
}

/// Joint dict for the shamble, plus the dragging foot's frame (ankle, heel-to-toe, dorsum).
fn pose(cfg: &Cfg, hh: f64) -> (Pose, [V3; 3]) {
    let dl = v(0.06, -0.5, -0.86).unit(); // dragging foot: pointed down, the toes curled under
    let upl = (v(0.0, 0.0, 1.0) - dl * dl[2]).unit();
    let al = v(2.15, 4.55, hh + 3.5);
    let (_, tip) = bony_foot_ops(cfg, al, dl, upl, -1.0, cfg.pick(0.75, 0.4));
    let al = al + v(0.0, 0.0, hh + 0.05 - tip[2]); // toe tips dug into the ground
    let p = Pose {
        scale: 1.0,
        pelvis: v(0.0, 0.9, hh + 15.9),
        pelvis_rot: v(5.0, 0.0, -5.0),
        chest_rot: v(17.0, -7.0, 6.0),
        head_rot: v(-12.0, 22.0, -10.0),
        span_mul: 0.93,
        ankle: Sides(v(-1.75, -0.9, hh + 1.8), al),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        knee_pole: Sides(v(-0.1, -1.0, 0.1), v(0.15, -1.0, 0.0)),
        hand: Sides(v(-3.0, -9.3, hh + 20.6), v(3.3, -8.6, hh + 18.8)),
        elbow_pole: Sides(v(-0.5, 0.2, -1.0), v(0.7, 0.3, -0.8)),
        ..Pose::default()
    };
    (p, [al, dl, upl])
}

/// Gaunt torso: narrow hips with iliac crests, a sunken belly, a slim ribcage, a hunched upper back,
/// wasted pectorals, bony shoulder points, a thin neck and prominent collarbones. Returns (ops, parts)
/// with parts the torso prims the shirt hangs on.
fn torso_ops(jt: &Joints) -> (Vec<Op>, Vec<Box<dyn Prim>>) {
    let (s, rp, rc) = (jt.s, jt.rp, jt.rc);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let ep = |q: V3, r: V3| Ellipsoid(jt.pelvis + rp * (q * s), r * s, rp);
    let ec = |q: V3, r: V3| Ellipsoid(pc(q), r * s, rc);
    let hips = || ep(v(0.0, 0.15, 0.1), v(2.7, 1.9, 1.85));
    let belly = || ep(v(0.0, 0.4, 2.6), v(2.15, 1.4, 2.1));
    let ribs = || ec(v(0.0, 0.0, 0.1), v(2.9, 2.1, 2.8));
    let girdle = || ec(v(0.0, 0.3, 1.9), v(3.55, 1.7, 1.2));
    let back = || ec(v(0.0, 0.85, 0.7), v(2.45, 1.55, 2.1));
    let mut ops = vec![add(hips(), 0.0), add(belly(), 1.0), add(ribs(), 1.1), add(girdle(), 0.9), add(back(), 1.0)];
    let mut parts = [ribs(), girdle(), back(), belly()].into_iter().map(|p| Box::new(p) as Box<dyn Prim>).collect::<Vec<_>>();
    for sx in [-1.0, 1.0] {
        let pec = || ec(v(sx * 1.35, -1.2, 0.8), v(1.2, 0.65, 0.95));
        ops.push(add(pec(), 0.7));
        ops.push(add(ep(v(sx * 1.2, 0.85, -0.55), v(1.2, 0.85, 1.2)), 0.7)); // wasted buttocks
        ops.push(add(ep(v(sx * 2.05, -0.35, 1.0), v(0.55, 0.65, 0.45)), 0.45)); // iliac crests
        let knob = Sphere(jt.sh[sx], 0.78 * s);
        ops.push(add(knob, 0.7));
        parts.push(Box::new(pec()));
        // collarbone: from the notch at the top of the sternum out to the shoulder point
        ops.push(add(Cone(pc(v(sx * 0.35, -1.65, 2.5)), jt.sh[sx] + rc * v(-sx * 0.35, -0.6, 0.4) * s, 0.3 * s, 0.33 * s), 0.3));
    }
    ops.push(add(Cone(pc(v(0.0, 0.35, 2.3)), jt.neck + jt.rh * v(0.0, 0.1, 1.1) * s, 0.92 * s, 0.78 * s), 0.5)); // neck
    ops.extend(bandit::torso_extra_ops(jt));
    (ops, parts)
}

/// Ribs standing out under the skin, a sternum ridge, vertebrae and shoulder blades (traced on the
/// torso surface). Returns the rib ops (for re-adding bare ribs in the chest wound).
fn bone_details(cfg: &Cfg, f: &mut Field, jt: &Joints) -> Vec<Vec<(V3, f64)>> {
    let rc = jt.rc;
    let c = jt.chest;
    let mut ribs = Vec::new();
    for i in 0..6 {
        let zc = 1.6 - 0.78 * i as f64;
        for sx in [-1.0, 1.0] {
            let mut pts = Vec::new();
            for th in linspace(105.0, 24.0, 7).map(f64::to_radians).collect::<Vec<_>>() {
                let dz = -0.35 * (1.0 - (th.to_degrees() - 24.0) / 81.0) - 0.02 * i as f64;
                let d = rc * v(sx * th.sin(), -th.cos(), dz);
                if let Some(p) = f.surface_point(c + rc * v(0.0, 0.1, zc), d, 6.0) {
                    pts.push(p - d.unit() * 0.14);
                }
            }
            if pts.len() >= 3 {
                let q = spline(&pts, 3);
                let r: Vec<f64> = linspace(rf(cfg, 0.34), rf(cfg, 0.29), q.len()).collect();
                f.add(Tube::new(&q, &r, false), 0.25);
                ribs.push(q.into_iter().zip(r).collect());
            }
        }
    }
    if let Some(st) = f.surface_point(c + rc * v(0.0, 0.0, 0.2), rc * v(0.0, -1.0, 0.1), 40.0) {
        let up = rc * v(0.0, 0.0, 1.0);
        f.add(Cone(st + up * 1.5, st - up * 1.3, 0.36, 0.28), 0.3);
    }
    for z in arange(2.9, -3.6, -0.7).collect::<Vec<_>>() {
        // vertebrae
        if let Some(p) = f.surface_point(c + rc * v(0.0, 0.3, z), rc * v(0.0, 1.0, -0.05), 6.0) {
            f.add(Ellipsoid(p - rc * v(0.0, 0.12, 0.0), v(0.42, 0.3, 0.26), rc), 0.15);
        }
    }
    for sx in [-1.0, 1.0] {
        // shoulder blades
        let mut pts = Vec::new();
        for z in [2.3, 1.4, 0.5, -0.3] {
            if let Some(p) = f.surface_point(c + rc * v(sx * 0.9, 0.3, z), rc * v(sx * 0.35, 1.0, 0.0), 6.0) {
                pts.push(p);
            }
        }
        for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
            f.add(Cone(a - grad(f, a) * 0.2, b - grad(f, b) * 0.2, 0.34, 0.34), 0.25);
        }
    }
    ribs
}

/// Wasted arm (the bandit kit's muscle groups shrunk) with a bony elbow, the ulna ridge and the
/// knob of the ulna at the wrist.
fn arm_ops(jt: &Joints, sx: f64) -> Vec<Op> {
    let mut ops = bandit::arm_ops(jt, sx, 0.72, false);
    let (ee, ww) = (jt.elbow[sx], jt.wrist[sx]);
    let fl = (ww - ee).unit();
    let back = (v(0.0, 0.0, 1.0) - fl * fl[2]).unit();
    let inner = fl.cross(back).unit() * -sx; // toward the little finger with the palm down
    ops.push(add(Sphere(ee + (ee - ww).unit() * 0.25 + back * 0.15, 0.5), 0.25)); // point of the elbow
    ops.push(add(Cone(ee + fl * 0.4 + inner * 0.35 + back * 0.2, ww + inner * 0.38 + back * 0.1, 0.24, 0.26), 0.4)); // ulna
    ops.push(add(Sphere(ww + inner * 0.4 + back * 0.12, 0.3), 0.12)); // ulnar head
    ops
}

/// Wasted leg (bandit kit, thinned) with a sharp shin crest below the knee.
fn leg_ops(jt: &Joints, sx: f64) -> Vec<Op> {
    let mut ops = bandit::leg_ops(jt, sx, 0.84);
    let (kk, aa) = (jt.knee[sx], jt.ankle[sx]);
    let toe = jt.toe[sx];
    let fw = toe.perp((aa - kk).unit());
    ops.push(add(Cone(kk + (aa - kk) * 0.12 + fw * 0.55, aa + (kk - aa) * 0.12 + fw * 0.4, 0.3, 0.26), 0.3)); // shin crest
    ops
}

/// Rotting human head (head frame J["head"], J["Rh"], scale J["hs"]), facing local -Y.
/// Returns (body ops, detail ops, P).
fn head_ops(cfg: &Cfg, jt: &Joints, jaw_open: f64, rag: impl Fn(V3) -> f64 + Send + Sync + 'static) -> (Vec<Op>, Vec<Op>) {
    let s = jt.hs;
    let (cc, rrr) = (jt.head, jt.rh);
    let pp = |q: V3| cc + rrr * (q * s);
    let ee = |q: V3, r: V3, rr: Option<M3>| Ellipsoid(pp(q), r * s, rr.map_or(rrr, |rr| rrr * rr));
    let hinge = v(0.0, 0.1, -1.0);
    let rj = ry(-6.0) * rx(jaw_open); // slack jaw, dropped further on the torn (left) side
    let jq = |q: V3| hinge + rj * (q - hinge);
    let rm = rx(jaw_open * 0.5);
    let rfs = |r: f64| rf(cfg, r * s) / s;
    // cranium midface brow ridge maxilla upper gum chin floor of the mouth lower gum
    let mut body = vec![
        add(ee(v(0.0, 0.3, 0.2), v(1.76, 2.15, 2.1), None), 0.0),
        add(ee(v(0.0, -0.95, -0.4), v(1.34, 1.3, 1.15), None), 0.55),
        add(ee(v(0.0, -1.92, 0.42), v(1.32, 0.4, 0.32), None), 0.3),
        add(ee(v(0.0, -1.62, -1.25), v(0.95, 0.72, 0.5), None), 0.4),
        add(ee(v(0.0, -1.98, -1.42), v(0.7, 0.3, 0.24), None), 0.2),
        add(ee(jq(v(0.0, -1.82, -2.05)), v(0.6, 0.44, 0.46), Some(rj)), 0.35),
        add(ee(jq(v(0.0, -1.05, -1.98)), v(0.92, 0.9, 0.38), Some(rj)), 0.3),
        add(ee(jq(v(0.0, -1.78, -1.78)), v(0.64, 0.3, 0.22), Some(rj)), 0.2),
    ];
    for sx in [-1.0, 1.0] {
        let jaw_angle = jq(v(sx * 1.18, -0.5, -1.92));
        body.push(add(Cone(pp(v(sx * 1.28, 0.15, -0.9)), pp(jaw_angle), 0.46 * s, 0.44 * s), 0.3)); // ramus
        body.push(add(Cone(pp(jaw_angle), pp(jq(v(sx * 0.5, -1.72, -2.1))), 0.44 * s, 0.38 * s), 0.3)); // jaw line
        body.push(add(ee(v(sx * 1.08, -1.52, -0.42), v(0.55, 0.5, 0.36), Some(rot(0.0, 0.0, -sx * 20.0))), 0.28)); // cheekbone
        // zygomatic arch
        body.push(add(Cone(pp(v(sx * 1.3, -1.3, -0.5)), pp(v(sx * 1.72, 0.05, -0.55)), 0.26 * s, 0.26 * s), 0.2));
    }
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        det.push(sub(ee(v(sx * 1.66, -0.8, 0.6), v(0.34, 0.8, 0.62), None), 0.35)); // sunken temple
        det.push(sub(ee(v(sx * 0.62, -2.12, -0.02), v(0.5, 0.42, 0.38), None), 0.15)); // deep socket
        det.push(add(Sphere(pp(v(sx * 0.62, -1.76, -0.08)), 0.26 * s), 0.04)); // shrivelled eye, far back
        det.push(add(ee(v(sx * 0.64, -1.92, 0.14), v(0.42, 0.22, rfs(0.13)), Some(rx(-18.0))), 0.1)); // drooping upper lid
        det.push(add(ee(v(sx * 0.66, -2.0, -0.44), v(0.4, 0.2, rfs(0.13)), None), 0.12)); // baggy lower lid
        det.push(sub(ee(v(sx * 1.34, -1.55, -1.1), v(0.32, 0.5, 0.45), None), 0.3)); // hollow cheek
        // sagging crease
        det.push(sub(Cone(pp(v(sx * 1.3, -1.5, -0.95)), pp(v(sx * 1.15, -1.75, -1.75)), 0.07 * s, 0.07 * s), 0.05));
    }
    for [z, w] in [[0.95, 0.9], [1.25, 0.7]] {
        // forehead creases
        let pts = linspace(-w, w, 5)
            .map(|x| pp(v(x, -1.8 - 0.25 * (1.0 - (x / 1.3).powi(2)) + 0.25 * (z - 0.95), z + 0.06 * x)))
            .collect::<Vec<_>>();
        for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
            det.push(sub(Cone(a, b, 0.06 * s, 0.06 * s), 0.04));
        }
    }
    // nose rotted back to the bridge: a stub and an inverted-heart nasal cavity
    det.push(add(Cone(pp(v(0.0, -2.12, 0.25)), pp(v(0.0, -2.3, -0.3)), 0.24 * s, 0.3 * s), 0.18));
    for sx in [-1.0, 1.0] {
        det.push(sub(Cone(pp(v(sx * 0.13, -2.48, -0.78)), pp(v(sx * 0.04, -2.2, -0.42)), 0.2 * s, 0.1 * s), 0.05));
    }
    // open mouth: lips shrunk back off the teeth
    det.push(sub(Ellipsoid(pp(v(0.0, -1.95, -1.72)), v(0.55, 0.8, 0.3) * s, rrr * rm), 0.12));
    let tear = Ellipsoid(pp(v(1.15, -1.2, -1.65)), v(0.42, 0.75, 0.48) * s, rrr * rot(0.0, 0.0, -18.0));
    det.push(if cfg.fdm { sub(tear, 0.2) } else { sub(Displace(tear, rag, 0.15), 0.08) });
    // bared mandible ramus
    det.push(add(Cone(pp(jq(v(1.22, -0.5, -1.95))), pp(v(1.3, -0.1, -1.0)), rf(cfg, 0.28), rf(cfg, 0.25)), 0.1));
    let lens_u = [0.22, 0.28, 0.0, 0.3, 0.26, 0.0, 0.2]; // irregular, two missing, one broken
    for (i, ln) in lens_u.iter().copied().enumerate() {
        if ln > 0.0 {
            let a = (-54.0 + i as f64 * 18.0).to_radians();
            let rrrr = cfg.pick(0.6, 0.58) * (1.0 + 0.12 * a.sin().abs());
            det.push(add(
                ee(v(rrrr * a.sin(), -1.6 - rrrr * a.cos(), -1.5 - ln * 0.5), v(rfs(0.19), rfs(0.16), rfs(ln)), None),
                0.03,
            ));
        }
    }
    let lens_l = [0.0, 0.0, 0.22, 0.0, 0.2, 0.16, 0.0, 0.0];
    for (i, ln) in lens_l.iter().copied().enumerate() {
        if ln > 0.0 {
            let a = (-60.0 + i as f64 * 22.0).to_radians();
            let rrrr = cfg.pick(0.6, 0.56) * (1.0 + 0.12 * a.sin().abs());
            det.push(add(
                ee(
                    jq(v(rrrr * a.sin(), -1.55 - rrrr * a.cos(), -1.95 + ln * 0.4)),
                    v(rfs(if i < 7 { 0.18 } else { 0.22 }), rfs(0.15), rfs(ln)),
                    Some(rj),
                ),
                0.03,
            ));
        }
    }
    det.push(add(ee(jq(v(0.0, -1.35, -1.95)), v(0.4, 0.5, rfs(0.15)), Some(rj)), 0.08)); // shrivelled tongue
    // sinew across the tear
    det.push(add(Cone(pp(v(0.95, -1.62, -1.35)), pp(jq(v(1.0, -1.35, -2.0))), rf(cfg, 0.24), rf(cfg, 0.24)), 0.06));
    for sx in [-1.0, 1.0] {
        det.extend(bandit::ear_ops(cfg, &pp, rrr, s, sx));
    }
    if !cfg.fdm {
        // gash on the brow: a sliver at FDM size
        // gash across the brow
        det.push(sub(Cone(pp(v(-1.15, -1.5, 1.45)), pp(v(-0.35, -1.78, 0.95)), 0.1 * s, 0.1 * s), 0.06));
    }
    (body, det)
}

/// Sparse, straggly hair: thin matted strands rooted at the crown and lying on the bare scalp, combed
/// back and down the sides and the back, receding from the brow, every third one trailing down onto the
/// nape; the strands are half sunk into the scalp and sink in at both ends. FDM: every other strand,
/// thicker.
fn hair_ops(cfg: &Cfg, jt: &Joints, seed: u64) -> Vec<Op> {
    let (s, ccc, rr) = (jt.hs, jt.head, jt.rh);
    let (cc, cr) = (v(0.0, 0.3, 0.2), v(1.76, 2.15, 2.1) + V3::splat(0.08));
    let mut rng = Rng::new(seed);
    let r0 = cfg.pick(0.27, 0.56); // relief strands, half sunk in the scalp
    let on = |lon: f64, lat: f64| {
        // point on the scalp; lon 0 at the back, positive toward +X (the figure's left)
        let (lo, la) = (lon.to_radians(), lat.to_radians());
        ccc + rr * ((cc + cr.zip(v(la.cos() * lo.sin(), la.cos() * lo.cos(), la.sin()), |a, b| a * b)) * s)
    };
    let mut ops = Vec::new();
    let locks =
        (-105..106).step_by(15).enumerate().map(|(k, lon)| [lon as f64, if k % 3 == 1 { 1.0 } else { 0.0 }]).collect::<Vec<_>>();
    for [lon0, hang] in locks.into_iter().step_by(cfg.choose(1, 2)) {
        let lat0 = rng.uniform(55.0, 72.0);
        let lat1 = if hang > 0.0 { -24.0 } else { rng.uniform(2.0, 16.0) };
        let drift = rng.uniform(-12.0, 12.0) + (if lon0 > 0.0 { 6.0 } else { -6.0 });
        let pts = linspace(0.0, 1.0, 5).map(|u| on(lon0 + drift * u * u, lat0 + (lat1 - lat0) * u)).collect::<Vec<_>>();
        // matted down, rooted at the crown, sinking at the tips
        let pts = pts
            .iter()
            .copied()
            .enumerate()
            .map(|(i, p)| {
                p + (p - ccc) / (p - ccc).len()
                    * (cfg.pick(-0.24, -0.3) + cfg.pick(0.16, 0.24) * (PI * i as f64 / (pts.len() as f64 - 1.0)).sin().powf(0.5))
            })
            .collect::<Vec<_>>();
        ops.push(add(taper(&spline(&pts, 3), r0 * 1.08, r0), 0.15));
    }
    ops
}

/// Bony hand hanging slack from the wrist W: fingers along fwd, curling toward `palm`; knuckles,
/// finger joints, broken nails, tendons over the back; the thumb on the thumb_side (+1 / -1 along
/// palm x fwd). Four fingers on resin, three thicker ones on FDM. Returns ops.
fn slack_hand_ops(cfg: &Cfg, ww: V3, fwd: V3, palm: V3, thumb_side: f64, s: f64, curl: V3, spread: f64) -> Vec<Op> {
    let f = fwd.unit();
    let pn = palm.perp(f.unit());
    let a = pn.cross(f).unit();
    let mm = M3([a, pn, f]);
    let mut ops = vec![add(Ellipsoid(ww + f * 0.85 * s, v(0.82, cfg.pick(0.36, 0.5), 0.92) * s, mm), 0.22)]; // palm
    ops.push(add(Ellipsoid(ww + f * 0.15 * s, v(0.62, 0.42, 0.45) * s, mm), 0.2)); // wrist
    let nf = cfg.choose(4, 3);
    let r0 = cfg.pick(0.21, 0.5) * s;
    for k in 0..nf {
        let u = (k as f64 - (nf as f64 - 1.0) / 2.0) / ((nf as f64 - 1.0) / 2.0); // 1 .. 1 across the hand
        let x = u * 0.62 * s;
        let kn = ww + f * 1.62 * s + a * x - pn * 0.08 * s;
        ops.push(add(Sphere(kn - pn * 0.06 * s, rf(cfg, r0 * 1.3)), 0.08)); // knuckle
        if !cfg.fdm {
            // tendon
            ops.push(add(
                Cone(ww + f * 0.45 * s + a * x * 0.45 - pn * 0.3 * s, kn - pn * 0.18 * s, rf(cfg, 0.1), rf(cfg, 0.13)),
                0.08,
            ));
        }
        let mid = 1.0 - 0.12 * (u + 0.15).abs();
        let lens = v(0.82, 0.55, 0.42) * mid * s;
        let d0 = (f + a * u * spread).unit();
        let (mut prev, mut dj, mut ang) = (kn, d0, 0.0_f64);
        for (j, (ln, cu)) in lens.0.into_iter().zip(curl.0.into_iter()).enumerate() {
            ang += (cu * (1.0 + 0.15 * u * thumb_side)).to_radians();
            dj = (d0 * ang.cos() + pn * ang.sin()).unit();
            let p = prev + dj * ln;
            ops.push(add(Cone(prev, p, rf(cfg, r0 * (1.0 - 0.06 * j as f64)), rf(cfg, r0 * (0.94 - 0.06 * j as f64))), 0.05));
            if j < 2 {
                ops.push(add(Sphere(p, rf(cfg, r0 * 1.1)), 0.04)); // knobbly joint
            }
            prev = p;
        }
        ops.push(add(Cone(prev, prev + dj * 0.2 * s, rf(cfg, r0 * 0.85), cfg.tip(0.12)), 0.03)); // broken nail
    }
    let tb = ww + f * 0.45 * s + a * thumb_side * 0.62 * s + pn * 0.12 * s;
    let t1 = tb + (f * 0.7 + a * thumb_side * 0.45 + pn * 0.45).unit() * 0.75 * s;
    let t2 = t1 + (f * 0.8 + a * thumb_side * 0.05 + pn * 0.6).unit() * 0.6 * s;
    let rt = cfg.pick(0.27, 0.52) * s;
    ops.push(add(Ellipsoid(tb, v(0.36, 0.34, 0.5) * s, mm), 0.15));
    ops.push(add(Cone(tb, t1, rf(cfg, rt * 1.1), rf(cfg, rt)), 0.12));
    ops.push(add(Sphere(t1, rf(cfg, rt * 1.05)), 0.05));
    ops.push(add(Cone(t1, t2, rf(cfg, rt), rf(cfg, rt * 0.85)), 0.05));
    ops
}

/// Bare, bony foot: d from heel to toes, up the dorsum normal; sole 1.05 below the ankle. curl (0..1)
/// bends the toes under. Returns (ops, toe tip point).
fn bony_foot_ops(cfg: &Cfg, aa: V3, d: V3, up: V3, medial_sign: f64, curl: f64) -> (Vec<Op>, V3) {
    let mm = basis(d, up); // columns: side, up, along
    let (a, b, f) = (mm.0[0], mm.0[1], mm.0[2]);
    let sole = aa - b * 1.05;
    let mut ops = vec![add(Sphere(aa, 0.6), 0.2)];
    ops.push(add(Ellipsoid(sole - f * 0.35 + b * 0.52, v(0.58, 0.55, 0.72), mm), 0.35)); // heel
    ops.push(add(Cone(aa - f * 0.5 + b * 1.2, sole - f * 0.62 + b * 0.62, 0.3, 0.36), 0.2)); // Achilles tendon
    ops.push(add(Ellipsoid(sole + f * 1.2 + b * 0.45, v(0.8, 0.42, 1.45), mm), 0.45)); // narrow foot
    ops.push(add(Ellipsoid(sole + f * 2.15 + a * 0.12 * medial_sign + b * 0.38, v(0.98, 0.36, 0.5), mm), 0.3)); // ball
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(aa + a * sx * 0.55 - b * 0.1 + f * 0.05 * sx, 0.32), 0.15)); // ankle bones
    }
    let toes = [v(0.66, 0.42, 0.62), v(0.25, 0.35, 0.58), v(-0.1, 0.34, 0.52), v(-0.43, 0.34, 0.46), v(-0.74, 0.34, 0.4)];
    let mut tips = Vec::new();
    for V3([x, r, ln]) in toes.iter().copied() {
        let x = x * medial_sign;
        let p0 = sole + f * 2.3 + a * x * 0.85 + b * 0.55;
        let p1 = p0 + f * ln + a * x * 0.18 + b * (0.2 - 0.3 * curl); // raised knuckle
        let dn = (f * (1.0 - 0.7 * curl) - b * (0.55 + 0.9 * curl)).unit();
        let p2 = p1 + dn * (ln * 0.85);
        // metatarsal
        ops.push(add(Cone(sole + f * 1.2 + a * x * 0.45 + b * 0.72, p0 + b * 0.12, rf(cfg, 0.2), rf(cfg, 0.24)), 0.15));
        ops.push(add(Cone(p0, p1, rf(cfg, r), rf(cfg, r * 0.95)), 0.1));
        ops.push(add(Sphere(p1 + b * 0.05, rf(cfg, r * 1.02)), 0.06)); // knobbly joint
        ops.push(add(Cone(p1, p2, rf(cfg, r * 0.95), rf(cfg, r * 0.85)), 0.06));
        ops.push(sub(Sphere(p2 + b * rf(cfg, r) * 0.95 + dn * 0.06, r * 0.4), 0.03)); // broken nail
        tips.push(p2);
    }
    // shallow clefts between the toes, on the dorsum
    for x in if cfg.fdm { [].iter() } else { [0.45, 0.08, -0.27, -0.59].iter() } {
        let x = x * medial_sign;
        let g0 = sole + f * 2.35 + a * x * 0.85 + b * 0.95;
        ops.push(sub(Cone(g0, g0 + f * 1.1 + a * x * 0.15 - b * 0.4, 0.09, 0.09), 0.04));
    }
    (ops, tips.iter().fold(V3::default(), |a, b| a + *b) / tips.len() as f64)
}

/// A cross-section of the hanging part of the shirt: height, center, radii.
struct Ring {
    z: f64,
    c: [f64; 2],
    r: [f64; 2],
}

/// Loose shirt: cloth grown over the chest, shoulders and back (bridging the hollows), and from the pectorals down a hanging
/// part lofted to a ragged hem round the hips, so the cloth falls clear of the sunken belly in vertical folds. Below the hem
/// hang tongues (resin only), each a cloth-thick shell rather than a wedge through the body. Minus the collar opening and
/// ragged holes.
struct Shirt {
    parts: Vec<Box<dyn Prim>>,
    t: f64,
    top: Ring,
    hem: Ring,
    holes: Vec<Box<dyn Prim>>,
    neck: Box<dyn Prim>,
    noise: [Noise2; 2],
    harm: [[f64; 3]; 4],
    /// Angle from the front toward +X, half width in radians, drop.
    tongues: &'static [[f64; 3]],
    t_tongue: f64,
    torn: f64,
    edge: f64,
}

impl Shirt {
    fn new(
        cfg: &Cfg,
        parts: Vec<Box<dyn Prim>>,
        t: f64,
        [top, hem]: [Ring; 2],
        holes: Vec<Box<dyn Prim>>,
        neck: Box<dyn Prim>,
        seed: u64,
    ) -> Shirt {
        let mut rng = Rng::new(seed);
        let harm = [5.0, 7.0, 9.0, 12.0].map(|n| [n, rng.uniform(0.0, 2.0 * PI), rng.uniform(0.5, 1.0) / (1.0 + 0.08 * n)]);
        // no tongues on FDM: each tongue edge is a free cloth edge, too thin to slice
        let tongues: &[[f64; 3]] = if cfg.fdm {
            &[]
        } else {
            &[[-2.5, 0.26, 1.6], [-1.55, 0.24, 1.1], [-0.45, 0.26, 1.3], [1.4, 0.28, 1.7], [2.2, 0.24, 1.2], [2.95, 0.26, 1.5]]
        };
        Shirt {
            parts,
            t,
            top,
            hem,
            holes,
            neck,
            harm,
            tongues,
            noise: [Noise2::new(1.0, seed), Noise2::new(1.0, seed + 1)],
            t_tongue: cfg.pick(1.0, 1.3),
            torn: cfg.pick(0.05, 0.0),
            edge: cfg.pick(0.2, 0.32),
        }
    }
    fn rip(&self, th: f64) -> f64 {
        let hn = self.harm.iter().map(|h| h[2]).sum::<f64>() * 0.6;
        (1.3 * self.harm.iter().map(|[n, p, a]| a * (n * th + p).sin()).sum::<f64>() / hn).tanh() / 1.3_f64.tanh()
    }
    fn hem(&self, th: f64, tongues: bool) -> f64 {
        let (s, c) = th.sin_cos();
        let mut z = self.hem.z + 0.45 * self.noise[0].at(c * 1.6 + 3.0, s * 1.6 + 3.0) + 0.25 * self.rip(th);
        for [t0, w, drop] in if tongues { self.tongues } else { &[] } {
            z -= drop * smoothstep(1.0, 0.25, ((th - t0 + PI).rem_euclid(2.0 * PI) - PI).abs() / w);
        }
        z + self.torn * self.noise[1].at(c * 4.0, s * 4.0) // torn edge (FDM: shards)
    }
}

impl Prim for Shirt {
    fn bbox(&self) -> (V3, V3) {
        let boxes = || self.parts.iter().map(|p| p.bbox());
        let (lo, hi) = boxes().fold(boxes().next().unwrap(), |a, b| (a.0.min(b.0), a.1.max(b.1)));
        let (g, r) = (V3::splat(self.t + 0.3), self.hem.r[0].max(self.hem.r[1]) + 1.5);
        ((lo - g).min(v(self.hem.c[0] - r, self.hem.c[1] - r, self.hem.z - 3.0)), hi + g)
    }
    fn at(&self, p: V3) -> f64 {
        let (top, hem) = (&self.top, &self.hem);
        let d = self.parts.iter().map(|q| q.at(p)).reduce(|a, b| smin(a, b, 1.1)).unwrap() - self.t;
        // hanging part
        let u = ((top.z - p[2]) / (top.z - hem.z)).clamp(0.0, 1.25);
        let [cx, cy] = [0, 1].map(|k| top.c[k] + (hem.c[k] - top.c[k]) * u);
        let [rx, ry] = [0, 1].map(|k| top.r[k] + (hem.r[k] - top.r[k]) * u);
        let (dx, dy) = (p[0] - cx, p[1] - cy);
        let th = dx.atan2(-dy);
        let r0 = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let rc = r0 + 0.55 * (0.15 + 0.85 * u.min(1.0).powf(1.2)) * self.rip(th + 0.15 * u);
        let rho = (dx * dx + dy * dy).sqrt();
        let dr = (rho - rc) * 0.75;
        let e = 0.01;
        // the tongues are cloth-thick shells hanging below the main hem
        let [main, low] = [false, true].map(|tg| {
            let dh = (self.hem(th + e, tg) - self.hem(th - e, tg)) / (2.0 * e) / rho.max(0.5);
            dr.max((self.hem(th, tg) - p[2]) / (1.0 + dh * dh).sqrt())
        });
        let hang = smax(main.min(smax(low, -(dr + self.t_tongue), self.edge)), p[2] - top.z, 1.0);
        let d = smax(smin(d, hang, 1.0), -self.neck.at(p), self.edge);
        self.holes.iter().fold(d, |d, h| smax(d, -h.at(p), self.edge))
    }
}

/// Loose cloth tube (sleeve or trouser leg) round the line `pts`, smoothly joined to the `extra` parts (a sag under the arm,
/// the seat), cut off where the distance along the line passes a ragged hem (`len` + noise + tongues), and pierced by holes.
/// The cuff is either open on resin (a mouth of depth `mouth`, the cloth standing off the limb inside) or drawn in toward
/// the limb at the hem by `gather`, so it does not end in a wide, thin ledge.
struct Rag {
    pts: Vec<V3>,
    cones: Vec<Box<dyn Prim>>,
    extra: Vec<Box<dyn Prim>>,
    len: f64,
    mouth: f64,
    gather: f64,
    /// Highest z of the cloth.
    keep: f64,
    holes: Vec<Box<dyn Prim>>,
    /// Center, half width, extra length.
    tongues: Vec<(V3, f64, f64)>,
    noise: [Noise3; 2],
    fray: f64,
    edge: f64,
}

impl Rag {
    fn new(
        cfg: &Cfg,
        pts: Vec<V3>,
        rs: &[f64],
        len: f64,
        seed: u64,
        tongues: Vec<(V3, f64, f64)>,
        mouth: f64,
        gather: f64,
        extra: Vec<Box<dyn Prim>>,
    ) -> Rag {
        let mut cones: Vec<Box<dyn Prim>> = Vec::new();
        for i in 1..pts.len() {
            cones.push(Box::new(Cone(pts[i - 1], pts[i], rs[i - 1], rs[i])));
        }
        for i in 1..pts.len() - 1 {
            cones.push(Box::new(Sphere(pts[i], rs[i])));
        }
        let mouth = if cfg.fdm { 0.0 } else { mouth };
        Rag {
            pts,
            cones,
            extra,
            len,
            mouth,
            tongues,
            gather: if mouth == 0.0 { gather } else { 0.0 },
            keep: f64::INFINITY,
            holes: Vec::new(),
            noise: [Noise3::new(0.9, seed), Noise3::new(0.35, seed + 1)],
            fray: cfg.pick(0.08, 0.0),
            edge: cfg.pick(0.2, 0.32),
        }
    }
    /// Distance along the line of its point nearest to p (extrapolated past both ends).
    fn axial(&self, p: V3) -> f64 {
        let (mut best, mut out, mut done) = (f64::INFINITY, 0.0, 0.0);
        let last = self.pts.len() - 2;
        for (i, w) in self.pts.windows(2).enumerate() {
            let (ab, l) = (w[1] - w[0], (w[1] - w[0]).len());
            let mut t = (p - w[0]).dot(ab) / ab.dot(ab);
            if i > 0 {
                t = t.max(0.0);
            }
            if i < last {
                t = t.min(1.0);
            }
            let q = p - (w[0] + ab * t);
            if q.dot(q) < best {
                (best, out) = (q.dot(q), done + t * l);
            }
            done += l;
        }
        out
    }
}

impl Prim for Rag {
    fn bbox(&self) -> (V3, V3) {
        let boxes = || self.cones.iter().chain(&self.extra).map(|p| p.bbox());
        let (lo, hi) = boxes().fold(boxes().next().unwrap(), |a, b| (a.0.min(b.0), a.1.max(b.1)));
        (lo - V3::splat(1.5), hi + V3::splat(1.5))
    }
    fn at(&self, p: V3) -> f64 {
        let limb = self.cones.iter().map(|q| q.at(p)).reduce(|a, b| smin(a, b, 0.5)).unwrap();
        let mut d = self.extra.iter().fold(limb, |d, q| smin(d, q.at(p), 0.5));
        let s = self.axial(p);
        let mut hem = self.len + 0.4 * self.noise[0].at(p) + self.fray * self.noise[1].at(p);
        for (c, w, drop) in &self.tongues {
            hem += drop * smoothstep(*w, 0.3 * w, (p - *c).len());
        }
        d += self.gather * smoothstep(self.len - 1.8, self.len + 0.3, s);
        d = smax(d, s - hem, self.edge);
        if self.keep.is_finite() {
            d = smax(d, p[2] - self.keep, self.edge);
        }
        if self.mouth > 0.0 {
            // open cuff: the cloth stands off the limb inside
            d = smax(d, -smax(limb + 0.88, (self.len - self.mouth) - s, 0.3), 0.12);
        }
        self.holes.iter().fold(d, |d, h| smax(d, -h.at(p), self.edge))
    }
}

/// Folds laid on the cloth: tension folds pulled from the shoulder blades toward the reaching arms,
/// catenary sag folds across the chest under the collar, sleeve folds bunched at the armpit and the
/// elbow, diagonal drape folds on the thighs, compression folds at the knees and drape down the shins.
fn cloth_folds(cfg: &Cfg, f: &mut Field, jt: &Joints, holes: &[Box<dyn Prim>]) {
    let rc = jt.rc;
    let gw = cfg.pick(1.0, 1.35);
    let c = jt.chest;
    // fold_path over the runs of points that land on cloth (not inside a hole)
    let path = |f: &mut Field, centers: &[V3], dirs: &[V3], r0: f64, r1: f64, k: f64, out: f64, t_max: f64| {
        let mut runs = vec![Vec::new()];
        for (q, d) in centers.iter().copied().zip(dirs.iter().copied()) {
            match f.surface_point(q, d, t_max) {
                Some(p) if holes.iter().all(|h| h.at(p) > 0.35) => runs.last_mut().unwrap().push((q, d)),
                _ => runs.push(Vec::new()),
            }
        }
        for run in runs.iter().filter(|r| r.len() >= 3) {
            fold_path(f, run, r0, r1, k, true, out, t_max, 1.6);
        }
    };
    // catenary sag folds across the chest (between the arms), hanging lowest at the middle
    for [z0, sag] in [[1.5, 0.8]] {
        let xs = linspace(-2.2, 2.2, 7).collect::<Vec<_>>();
        let cs = xs.iter().copied().map(|x| c + rc * v(x, 0.2, z0 - sag * (1.0 - (x / 2.2).powi(2)))).collect::<Vec<_>>();
        let ds = xs.iter().copied().map(|x| rc * v(0.35 * x / 2.2, -1.0, 0.0).unit()).collect::<Vec<_>>();
        path(f, &cs, &ds, 0.3 * gw, 0.36 * gw, 0.25, 0.0, 6.0);
    }
    // tension folds on the back, from the shoulder blades out toward the reaching arms
    for sx in [-1.0, 1.0] {
        for [z0, z1] in [[1.1, 1.0], [-0.1, 0.5]] {
            let ts = linspace(0.0, 1.0, 6).collect::<Vec<_>>();
            let cs = ts.iter().copied().map(|t| c + rc * v(sx * (0.6 + 2.5 * t), 0.4, z0 + (z1 - z0) * t)).collect::<Vec<_>>();
            let ds = ts.iter().copied().map(|t| rc * v(sx * 0.6 * t, 1.0, 0.1).unit()).collect::<Vec<_>>();
            path(f, &cs, &ds, 0.22 * gw, 0.34 * gw, 0.2, -0.05, 6.0);
        }
    }
    // sleeves: folds bunched round the armpit and over the shoulder
    for sx in [-1.0, 1.0] {
        let (ss, ee) = (jt.sh[sx], jt.elbow[sx]);
        let ax = (ee - ss).unit();
        let u = (v(0.0, 0.0, -1.0) - ax * -ax[2]).unit();
        let vv = ax.cross(u);
        for (t0, a0, a1) in [(1.1, -70.0, 70.0), (1.9, -60.0, 80.0), (2.7, -80.0, 60.0)] {
            if sx == 1.0 && t0 > 2.0 {
                continue;
            }
            let angs = linspace(a0, a1, 6).map(f64::to_radians).collect::<Vec<_>>();
            let cs = angs.iter().copied().map(|a| ss + ax * (t0 + 0.25 * a.sin())).collect::<Vec<_>>();
            let ds = angs.iter().copied().map(|a| u * a.cos() + vv * a.sin() * sx).collect::<Vec<_>>();
            path(f, &cs, &ds, 0.24 * gw, 0.24 * gw, 0.15, -0.12, 3.0);
        }
    }
    // trousers
    for sx in [-1.0, 1.0] {
        let (hp, kk, aa) = (jt.hip[sx], jt.knee[sx], jt.ankle[sx]);
        let (dth, dsh) = ((kk - hp).unit(), (aa - kk).unit());
        let fw = jt.toe[sx].perp(dth.unit());
        let side = dth.cross(fw).unit() * sx;
        // diagonal drape folds on the front of the thigh, from the crotch out toward the knee
        for [t0, t1, o0, o1] in [[0.15, 0.6, -0.7, 0.6], [0.35, 0.85, -0.8, 0.4]] {
            let ts = linspace(0.0, 1.0, 6).collect::<Vec<_>>();
            let cs = ts.iter().copied().map(|t| hp + (kk - hp) * (t0 + (t1 - t0) * t)).collect::<Vec<_>>();
            let ds = ts.iter().copied().map(|t| (fw + side * (o0 + (o1 - o0) * t)).unit()).collect::<Vec<_>>();
            path(f, &cs, &ds, 0.26 * gw, 0.4 * gw, 0.2, -0.12, 6.0);
        }
        // compression folds behind and over the knee
        let fs = jt.toe[sx].perp(dsh.unit());
        for (t0, base_d, a0, a1) in [(-0.9, -fw, -70.0, 70.0), (0.6, -fs, -60.0, 70.0)] {
            let axv = if t0 < 0.0 { dth } else { dsh };
            let u = base_d.perp(axv.unit());
            let vv = axv.cross(u);
            let angs = linspace(a0, a1, 6).map(f64::to_radians).collect::<Vec<_>>();
            let cs = angs.iter().copied().map(|a| kk + axv * (t0 + 0.2 * (2.0 * a).sin())).collect::<Vec<_>>();
            let ds = angs.iter().copied().map(|a| u * a.cos() + vv * a.sin()).collect::<Vec<_>>();
            path(f, &cs, &ds, 0.26 * gw, 0.26 * gw, 0.15, -0.12, 3.5);
        }
        // vertical drape folds down the shin to the hem
        for az in [-85.0_f64, -30.0, 25.0, 75.0, 135.0] {
            let u = fs.perp(dsh.unit());
            let vv = dsh.cross(u);
            let d = u * az.to_radians().cos() + vv * az.to_radians().sin() * sx;
            let cs = linspace(1.0, 3.8, 6).map(|t| kk + dsh * t).collect::<Vec<_>>();
            path(f, &cs, &[d; 6], 0.24 * gw, 0.38 * gw, 0.18, -0.12, 3.5);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 62;
    let diam = 25.0;
    let (_, hh, _) = base_dims(25.0);
    let h = cfg.vox(0.08);
    let (p, [_, dl, upl]) = pose(cfg, hh);
    let jt = p.solve();
    let s = jt.s;
    let nh = Arc::new(Noise3::new(0.45, seed + 3));
    let nf = Arc::new(Noise3::new(0.22, seed + 4));
    let rag = grain([(0.17, &nh), (0.08, &nf)]);
    let rag_soft = grain([(0.15, &nh)]); // wounds in flesh: no fine fray, which leaves slivers on a curved rim
    let (rc, rp) = (jt.rc, jt.rp);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let pp = |q: V3| jt.pelvis + rp * (q * s);
    // body
    let (mut ops, tparts) = torso_ops(&jt);
    for sx in [-1.0, 1.0] {
        ops.extend(arm_ops(&jt, sx));
        ops.extend(leg_ops(&jt, sx));
    }
    let (hb, hd) = head_ops(cfg, &jt, 21.0, rag_soft.clone());
    ops.extend(hb);
    let (fr, _) = bony_foot_ops(cfg, jt.ankle[-1.0], v(-0.12, -1.0, 0.0), v(0.0, 0.0, 1.0), 1.0, 0.0);
    let (fl, toe_l) = bony_foot_ops(cfg, jt.ankle[1.0], dl, upl, -1.0, cfg.pick(0.75, 0.4));
    ops.extend(fr);
    ops.extend(fl);
    let mut hands = Vec::new();
    for (sx, droop, cu) in [(-1.0, 0.75, v(16.0, 24.0, 20.0)), (1.0, 1.0, v(22.0, 30.0, 26.0))] {
        let (ww, ee) = (jt.wrist[sx], jt.elbow[sx]);
        let fa = (ww - ee).unit();
        let fwd = (fa - v(0.0, 0.0, droop)).unit(); // the wrist hangs slack
        let palm = (v(0.0, 0.0, -1.0) - fwd * -fwd[2] + fa * 0.3).unit();
        hands.extend(slack_hand_ops(cfg, ww, fwd, palm, sx, 1.12, cu, 0.3));
    }
    // cloth
    let tc = cfg.pick(0.42, 0.62);
    // ripped away over the left ribs
    let holes = || {
        let mut holes: Vec<Box<dyn Prim>> =
            vec![Box::new(Displace(Ellipsoid(pc(v(1.65, -1.95, -0.45)), v(1.3, 1.6, 1.55) * s, rc), rag.clone(), 0.25))];
        if !cfg.fdm {
            // the rip down the back and a small hole: their rims would be slivers at FDM thickness
            holes.push(Box::new(Displace(
                Ellipsoid(pc(v(-0.4, 1.9, -1.1)), v(0.85, 1.4, 1.65) * s, rc * rot(0.0, 14.0, 0.0)),
                rag.clone(),
                0.25,
            )));
            holes.push(Box::new(Displace(Sphere(pc(v(-1.1, -2.1, 1.3)), 0.5), rag.clone(), 0.25)));
        }
        holes
    };
    // torn collar
    let neck_cut =
        Displace(Cone(pc(v(0.05, -0.1, 2.2)), jt.neck + rc * v(0.0, -0.1, 2.5) * s, 0.9, 0.85), rag_soft.clone(), 0.15);
    let zt = jt.chest[2] + 0.6;
    let zh = jt.pelvis[2] - 1.0;
    let (ca, cb) = (pc(v(0.0, -0.05, 0.5)), pp(v(0.0, 0.0, -0.3)) + v(0.0, -0.3, 0.0));
    let (top, hem) = (Ring { z: zt, c: [ca[0], ca[1]], r: [3.05, 2.35] }, Ring { z: zh, c: [cb[0], cb[1]], r: [3.7, 3.05] });
    let shirt = Shirt::new(cfg, tparts, tc, [top, hem], holes(), Box::new(neck_cut), seed);
    let mut sleeves = Vec::new();
    for (sx, frac, tng) in [(-1.0_f64, 1.05_f64, 0.9_f64), (1.0, 0.42, 1.2)] {
        let (ss, ee) = (jt.sh[sx], jt.elbow[sx]);
        let ww = jt.wrist[sx];
        let ll = (ee - ss).len();
        let down = v(0.0, 0.0, -1.0);
        let pts = if frac > 1.0 {
            vec![ss - (ee - ss) * 0.12, ee, ee + (ww - ee) * 0.35]
        } else {
            vec![ss - (ee - ss) * 0.12, ss + (ee - ss) * 0.8]
        };
        let rs = if frac > 1.0 { vec![0.9, 1.0, 1.02] } else { vec![0.9, 1.05] };
        let sag = Ellipsoid(
            ss + (ee - ss) * frac.min(0.9) * 0.6 + down * 0.45,
            v(0.7, 0.6, 1.3) * (if frac > 1.0 { 1.0 } else { 0.8 }),
            basis(ee - ss, down),
        );
        let tongue = vec![(ss + (ee - ss) * frac * 0.95 + down * 0.9 + (ee - ss).unit() * 0.2, 0.9, tng)];
        let mouth = if frac > 1.0 { 1.4 } else { 0.0 };
        let extra: Vec<Box<dyn Prim>> = vec![Box::new(sag), Box::new(Sphere(ss, 0.72))];
        sleeves.push(Rag::new(
            cfg,
            pts,
            &rs,
            ll * 0.12 + ll * frac,
            (seed + 20).strict_add_signed(sx as i64),
            tongue,
            mouth,
            0.3,
            extra,
        ));
    }
    // trousers: loose legs from a sagging seat, ragged calf-length hems, the left knee torn through
    let (kl, al) = (jt.knee[1.0], jt.ankle[1.0]);
    let kfront = jt.toe[1.0].perp((al - kl).unit());
    let knee_hole = Displace(Ellipsoid(kl + kfront * 1.25, v(0.8, 1.0, 1.1), basis(kfront, v(1.0, 0.0, 0.0))), rag.clone(), 0.25);
    let mut legs_tr = Vec::new();
    for [sx, hem_frac] in [[-1.0, 0.62], [1.0, 0.42]] {
        let (hp, kk, aa) = (jt.hip[sx], jt.knee[sx], jt.ankle[sx]);
        let top = hp + v(0.0, 0.0, 1.4) - v(sx * 0.3, 0.0, 0.0);
        let pts = vec![top, kk, aa];
        let ll = (kk - top).len() + (aa - kk).len() * hem_frac;
        let back = (-jt.toe[sx]).perp((aa - kk).unit());
        let tng = vec![
            (kk + (aa - kk) * (hem_frac + 0.05) + back * 1.2, 1.0, 1.0),
            (kk + (aa - kk) * (hem_frac + 0.05) - back * 1.0 + v(sx, 0.0, 0.0) * 0.8, 0.8, 0.7),
        ];
        let seat = Ellipsoid(pp(v(sx * 1.2, 0.5, -0.9)), v(1.45, 1.35, 1.6) * s, rp);
        let extra: Vec<Box<dyn Prim>> =
            vec![Box::new(seat), Box::new(Ellipsoid(pp(v(0.0, 0.15, 0.45)), v(2.8, 1.95, 1.9) * s, rp))];
        let mut leg = Rag::new(cfg, pts, &[2.0, 1.6, 1.8], ll, (seed + 30).strict_add_signed(sx as i64), tng, 0.0, 0.75, extra);
        leg.keep = jt.pelvis[2] + 1.8;
        legs_tr.push(leg);
    }
    legs_tr[1].holes.push(Box::new(knee_hole));
    // the trouser waist bunched under the shirt, so the shirt hem stands off it as a cloth-thick step
    ops.push(add(
        Ellipsoid(
            v(shirt.hem.c[0], shirt.hem.c[1], shirt.hem.z + 0.2),
            v(shirt.hem.r[0] - cfg.pick(0.65, 1.05), shirt.hem.r[1] - cfg.pick(0.65, 1.05), 1.8),
            M3::ID,
        ),
        0.6,
    ));
    // field
    let cloth: Vec<&dyn Prim> =
        [&shirt as &dyn Prim].into_iter().chain(sleeves.iter().chain(&legs_tr).map(|q| q as &dyn Prim)).collect();
    let boxes = [&ops, &hd, &hands].map(|o| ops_bounds(o)).into_iter().chain(cloth.iter().map(|q| q.bbox()));
    let (lo, hi) = boxes.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).unwrap();
    let mut lo = lo - V3::splat(1.5);
    lo[2] = lo[2].max(hh - 1.0);
    let mut f = Field::new(lo, hi + V3::splat(1.5), h);
    for op in &ops {
        f.apply(&*op.prim, op.cut, op.k, op.k + 2.0 / 1.5); // window wider by 2 mm
    }
    let ribs = bone_details(cfg, &mut f, &jt);
    // bare ribs in a wound on the left chest, where the shirt is ripped away
    let wound_c = pc(v(1.65, -2.0, -0.3));
    f.sub(Ellipsoid(wound_c, v(0.75, 0.6, 1.0), rc * rot(0.0, 0.0, 25.0)), 0.25);
    for w in ribs.iter().flat_map(|r| r.windows(2)) {
        let c = Cone(w[0].0, w[1].0, w[0].1, w[1].1);
        let (lo, hi) = c.bbox();
        if (0..3).all(|k| hi[k] > wound_c[k] - 1.2 && lo[k] < wound_c[k] + 1.2) {
            f.add(c, 0.05);
        }
    }
    // skin: fine wrinkling
    let (n_a, n_b) = (Noise3::new(1.1, seed), Noise3::new(0.35, seed + 1));
    f.ripple(0.5, |p| 0.07 * n_a.at(p) + 0.03 * n_b.at(p));
    f.apply_each(&hd);
    f.apply_each(&hair_ops(cfg, &jt, seed));
    // wounds: bite on the right side of the neck, torn left forearm baring the ulna
    if !cfg.fdm {
        let nb = jt.neck + rc * v(-0.75, -0.55, 0.9) * s;
        f.sub(Displace(Ellipsoid(nb, v(0.4, 0.5, 0.6), rot(-30.0, 0.0, 20.0)), rag_soft.clone(), 0.15), 0.15);
    }
    let (e1, w1) = (jt.elbow[1.0], jt.wrist[1.0]);
    let fa1 = (w1 - e1).unit();
    let top1 = (v(0.0, 0.0, 1.0) - fa1 * fa1[2]).unit();
    let fw_c = e1 + (w1 - e1) * 0.42 + top1 * 0.55;
    f.sub(Ellipsoid(fw_c, v(0.36, 0.4, 0.85), basis(w1 - e1, top1)), 0.2);
    f.add(Cone(e1 + (w1 - e1) * 0.2 + top1 * 0.35, e1 + (w1 - e1) * 0.66 + top1 * 0.32, rf(cfg, 0.26), rf(cfg, 0.26)), 0.06);
    // cloth
    for (i, q) in cloth.into_iter().enumerate() {
        f.add(q, if i == 0 { 0.08 } else { 0.1 });
    }
    cloth_folds(cfg, &mut f, &jt, &holes());
    // torn flap of the knee hole, peeled down over the shin
    let shin_d = (al - kl).unit();
    let fb = kl + kfront * 1.25 + shin_d * 0.9;
    let tstrip = cfg.pick(0.78, 1.1);
    f.add(
        FlatCone::new(fb, fb + shin_d * 1.2 + kfront * 0.35, 0.7, 0.5, tstrip + cfg.pick(0.12, 0.0), kfront.cross(shin_d))
            .rounded(0.2),
        0.1,
    );
    // strip hanging from the torn left sleeve stump
    let s1 = jt.sh[1.0];
    let sb = s1 + (jt.elbow[1.0] - s1) * 0.5 + v(0.3, 0.2, -1.1);
    f.add(
        FlatCone::new(sb, sb + v(0.1, 0.2, -1.4), cfg.pick(0.7, 0.8), cfg.pick(0.48, 0.6), tstrip, (jt.elbow[1.0] - s1).unit())
            .rounded(0.2),
        0.12,
    );
    // cloth surface: a soft crumple (away from the face)
    let n_c = Noise3::new(1.5, seed + 9);
    f.ripple(0.4, |p| 0.04 * (((p - jt.head).len() - 3.0) / 0.8).clamp(0.0, 1.0) * n_c.at(p));
    f.apply_each(&hands);
    // dirt ridges along the furrow left by the dragging foot
    let fur0 = toe_l;
    let fur1 = v(toe_l[0] + 0.25, 10.2, 0.0);
    for sx in [-1.0, 1.0] {
        for [t0, t1] in [[0.0, 0.35], [0.35, 0.7], [0.7, 1.0]] {
            let a = fur0 + (fur1 - fur0) * t0;
            let b = fur0 + (fur1 - fur0) * t1;
            let a = v(a[0] + sx * 0.98, a[1], hh + 0.12); // clear of the furrow (r = 0.55), so no lip overhangs it
            let b = v(b[0] + sx * 0.98, b[1], hh + 0.12);
            f.add(Cone(a, b, 0.36 - 0.08 * t0, 0.36 - 0.08 * t1), 0.15);
        }
    }
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let top = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 40.0).ok_or("no skin where top belongs")?;
    let head_top = top[2] - hh;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    let ll = (fur1[0] - fur0[0]).hypot(fur1[1] - fur0[1]);
    let ang = (fur1[0] - fur0[0]).atan2(fur1[1] - fur0[1]).to_degrees();
    let groove = Manifold::cylinder(ll, 0.55, 0.42, cfg.seg(32) as i32, false).rotate(-90.0, 0.0, 0.0).rotate(0.0, 0.0, -ang);
    let groove = groove.translate(fur0[0], fur0[1], hh + 0.22);
    let base = base.difference(&groove);
    figure(base.union(&m_body), &[("head_top", head_top)])
}

//! Satyr, Medium, 25 mm base: a goat-legged fey reveller caught mid-dance on a forest floor, its left
//! hoof up on a mossy tree stump, playing a set of panpipes held to its lips in both hands.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, linspace, rot, v, Pair, M3, V3};
use crate::kits::biped::{limb_ops, rays_points, strap, tube};
use crate::kits::common::arange;
use crate::kits::fur::{fur_pass, FurRegion, LockFur};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::kobold::catmull;
use crate::kits::place::two_bone;
use crate::kits::pose;
use crate::kits::satyr::{hoof_ops, leaf};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

fn rf(cfg: &Cfg, r: f64) -> f64 {
    cfg.r_feature(r)
}

/// Panpipes: seven tubes in a row along X, open tops on a line through top_c, hanging along Dn,
/// stepping down in length from the -X end. Bound by two cord bands. Returns tube centres and lengths.
fn pipes(cfg: &Cfg, f: &mut Field, top_c: V3, xx: V3, dn: V3, fw: V3, r: f64) {
    let pitch = 2.0 * r + 0.04;
    let lens = vec![4.6, 4.0, 3.5, 3.05, 2.65, 2.3, 2.0];
    let xs = (0..7).map(|i| (i as f64 - 3.0) * pitch).collect::<Vec<_>>();

    for (x, ln) in xs.iter().copied().zip(lens.iter().copied()) {
        let t = top_c + xx * x;
        let b = t + dn * ln;
        f.add(Cone(t, b, r, r * 0.97), 0.06);
        f.add(Sphere(b, r * 0.97), 0.05); // rounded, stopped end
    }
    for (x, ln) in xs.iter().copied().zip(lens.iter().copied()) {
        let t = top_c + xx * x;
        if !cfg.fdm {
            // growth node on each reed
            f.add(Cone(t + dn * (ln * 0.62 - 0.08), t + dn * (ln * 0.62 + 0.08), r + 0.06, r + 0.06), 0.03);
        }
    }
    // cord bands across front and back of the row
    for dz in [0.55, 1.35] {
        let a = top_c + xx * (xs[0] - r * 0.6) + dn * dz;
        let b = top_c + xx * (xs[xs.len() - 1] + r * 0.6) + dn * dz;
        f.add(
            Cuboid((a + b) / 2.0, v((b - a).len() / 2.0, r + cfg.pick(0.1, 0.18), cfg.pick(0.17, 0.3)), 0.12, M3([xx, fw, -dn])),
            0.04,
        );
    }
}

/// Hand cupping the end of the pipe row: palm on the outer end tube (centre c), fingers across the
/// front of the tubes, the thumb across the back. out: along the row, away from it. Returns the wrist.
fn pipe_hand(cfg: &Cfg, f: &mut Field, c: V3, out: V3, fwd: V3, dn: V3, r: f64, s: f64) -> V3 {
    let (out, fwd, dn) = (out.unit(), fwd.unit(), dn.unit());
    let palm = c + out * (r + 0.42 * s);
    f.add(Ellipsoid(palm, v(0.48, 0.95, 1.05) * s, M3([out, fwd, dn])), 0.15);
    let rf = rf(cfg, 0.31 * s);
    for i in 0..4 {
        let z = (-0.85 + 0.55 * i as f64) * s;
        let a = palm + fwd * 0.55 * s + dn * z;
        let m = c + fwd * (r + rf * 0.7) + out * 0.15 + dn * z;
        let e = c + fwd * (r + rf * 0.5) - out * (1.05 - 0.12 * (i as f64 - 1.5).abs()) * s + dn * z;
        f.add(Cone(a, m, rf * 1.1, rf), 0.08);
        f.add(Sphere(m, rf * 1.08), 0.05); // knuckle
        f.add(Cone(m, e, rf, rf * 0.9), 0.06);
    }
    let t0 = palm - fwd * 0.5 * s - dn * 0.4 * s;
    let t1 = c - fwd * (r + 0.28) - out * 0.9 * s - dn * 0.3 * s;
    f.add(Cone(t0, t1, cfg.r_feature(0.3 * s), cfg.r_feature(0.26 * s)), 0.1); // thumb behind the row
    palm + out * 0.2 * s + dn * 1.15 * s - fwd * 0.15 * s
}

/// Goat horn from the forehead, sweeping up and back and turning outward at the tip; growth rings.
pub fn horn(cfg: &Cfg, f: &mut Field, pp: impl Fn(V3) -> V3, sx: f64, s: f64) -> Vec<V3> {
    let pts = catmull(
        &[
            pp(v(sx * 0.72, -1.25, 1.55)),
            pp(v(sx * 0.95, -0.85, 2.75)),
            pp(v(sx * 1.25, 0.35, 3.55)),
            pp(v(sx * 1.6, 1.85, 3.55)),
            pp(v(sx * 2.0, 2.95, 2.85)),
            pp(v(sx * 2.4, 3.45, 2.1)),
        ],
        5,
    );
    let u = linspace(0.0, 1.0, pts.len()).collect::<Vec<_>>();
    let mut rs = u.iter().copied().map(|t| (0.68 * s * (1.0 - t).powf(0.6)).max(cfg.pick(0.33, 0.5))).collect::<Vec<_>>();
    *rs.last_mut().unwrap() = cfg.pick(0.26, 0.5);
    for i in 0..pts.len() - 1 {
        f.add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), if i == 0 { 0.25 } else { 0.05 });
    }
    let rings = cfg.choose(&[0.1, 0.17, 0.24, 0.31, 0.39, 0.47, 0.56, 0.66][..], &[0.15, 0.35, 0.55][..]);
    for t in rings.iter().copied() {
        let i = (t * (pts.len() as f64 - 1.0)) as usize;
        let tg = (pts[i + 1] - pts[i]).unit();
        let w = cfg.pick(0.06, 0.13);
        f.add(Cone(pts[i] - tg * w, pts[i] + tg * w, rs[i] + cfg.pick(0.07, 0.08), rs[i] + cfg.pick(0.07, 0.08)), 0.03);
    }
    pts
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 41;
    let mut rng = Rng::new(seed);
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.1);
    let zz = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 32.5), h);
    let (n1, n2) = (Noise3::new(0.9, seed + 1), Noise3::new(0.3, seed + 2));
    let fine = !cfg.fdm;
    let skin = move |p: V3| {
        let vv = 0.02 * n1.at(p);
        if fine {
            vv + 0.012 * n2.at(p)
        } else {
            vv
        }
    };
    let amp = 0.04;
    let lean = rot(-6.0, 0.0, 10.0); // leaning back, turned to its left
    let pc = zz(0.0, 0.7, 14.2);
    let tor = |q: V3| pc + lean * q;
    // trunk: furred haunches, bare torso
    // haunches abdomen ribcage upper back
    let mut ops = vec![
        add(Ellipsoid(tor(v(0.0, 0.15, 0.0)), v(2.55, 2.0, 1.85), lean), 0.0),
        add(Displace(Ellipsoid(tor(v(0.0, -0.1, 2.6)), v(2.05, 1.5, 1.95), lean), skin.clone(), amp), 1.1),
        add(Displace(Ellipsoid(tor(v(0.0, 0.05, 5.4)), v(2.65, 1.75, 2.3), lean), skin.clone(), amp), 1.2),
        add(Ellipsoid(tor(v(0.0, 0.45, 6.3)), v(2.45, 1.2, 1.8), lean), 0.9),
    ];
    let sh = Pair([-1.0, 1.0].map(|sx: f64| tor(v(sx * 2.95, 0.25, 6.95))));
    for sx in [-1.0, 1.0] {
        ops.push(add(Displace(Sphere(sh[sx], 1.05), skin.clone(), amp), 0.8)); // deltoids
                                                                               // pectorals
        ops.push(add(Ellipsoid(tor(v(sx * 1.3, -1.2, 6.05)), v(1.3, 0.45, 0.95), lean * rot(8.0, 0.0, sx * 12.0)), 0.6));
        // shoulder blades
        ops.push(add(Ellipsoid(tor(v(sx * 1.35, 1.4, 6.3)), v(0.9, 0.3, 1.1), lean * rot(-8.0, 0.0, sx * 10.0)), 0.45));
        ops.push(add(Cone(tor(v(sx * 0.4, -1.2, 7.55)), tor(v(sx * 2.6, -0.35, 7.45)), 0.3, 0.3), 0.35)); // collarbones
                                                                                                          // obliques
        ops.push(add(Ellipsoid(tor(v(sx * 1.75, -0.4, 3.0)), v(0.6, 1.1, 1.7), lean * rot(0.0, sx * 10.0, 0.0)), 0.6));
    }
    // neck and head: head tipped back a little, turned with the shoulders
    let hc = zz(-0.35, -0.6, 26.0);
    let h_r = rot(-9.0, 0.0, 14.0);
    let neck0 = tor(v(0.0, 0.25, 7.2));
    let neck1 = hc + h_r * v(0.0, 0.35, -1.7);
    ops.push(add(Displace(Cone(neck0, neck1, 1.2, 0.98), skin.clone(), amp), 0.6));
    let jt = pose::Joints { hs: 1.0, head: hc, rh: h_r, ..pose::Pose::default().solve() };
    let (hb, hdet) = pose::head(cfg, &jt, false, false, 0.95, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    for sx in [-1.0, 1.0] {
        // cheeks puffed round the pipes
        ops.push(add(Ellipsoid(pp(v(sx * 1.05, -1.6, -1.15)), v(0.62, 0.5, 0.5), h_r), 0.3));
    }
    // goat legs
    let up = v(0.0, 0.0, 1.0);
    let mut legs = Pair([[V3::default(); 5]; 2]);
    // right leg: weight-bearing; left leg: hoof up on the stump
    let (stump_c, stump_top) = ([3.7, -3.3], 4.0);
    // hip, hock, fetlock, top and sole of the hoof, the way it points
    let spec = Pair([
        [
            tor(v(-1.6, 0.35, -0.3)),
            zz(-2.0, 2.2, 4.7),
            zz(-2.25, 0.5, 1.85),
            zz(-2.35, -0.35, 1.05),
            zz(-2.4, -0.75, 0.0),
            v(-0.12, -1.0, 0.0),
        ],
        [
            tor(v(1.6, 0.35, -0.3)),
            zz(3.0, 0.9, 8.4),
            zz(3.4, -1.5, 5.95),
            zz(3.6, -2.55, 5.15),
            zz(3.7, -3.05, stump_top - 0.15),
            v(0.12, -1.0, 0.0),
        ],
    ]);
    let mut hoof_cut = Vec::new();
    for sx in [-1.0, 1.0] {
        let [hip, hock, fet, htop, hbot, fwd] = spec[sx];
        let (knee, _) = two_bone(hip, hock, 5.4, 4.9, v(sx * 0.15, -1.0, 0.25));
        let jl = [hip, knee, hock, fet, htop];
        legs[sx] = jl;
        ops.extend(limb_ops(&jl, &[1.8, 0.95, 0.66, 0.48, 0.5], 0.4, 1.1));
        // heavy haunch
        ops.push(add(
            Ellipsoid(
                jl[0] + (jl[1] - jl[0]) * 0.42 + v(0.0, 0.35, 0.0),
                v(1.9, 2.0, 2.9),
                basis(jl[1] - jl[0], v(0.0, -1.0, 0.0)),
            ),
            0.7,
        ));
        // gaskin
        ops.push(add(
            Ellipsoid(
                jl[1] + (jl[2] - jl[1]) * 0.3 + v(0.0, 0.35, 0.05),
                v(1.0, 1.1, 1.9),
                basis(jl[2] - jl[1], v(0.0, 1.0, 0.0)),
            ),
            0.45,
        ));
        ops.push(add(Sphere(jl[2] + v(0.0, 0.25, 0.1), 0.6), 0.25)); // point of the hock
        ops.push(add(Sphere(jl[3] + v(0.0, 0.12, 0.0), 0.55), 0.2)); // fetlock joint
        let (ho, hcc) = hoof_ops(cfg, htop, hbot, fwd);
        ops.extend(ho);
        hoof_cut.push(hcc);
    }
    // tail
    let tb = tor(v(0.0, 1.9, 0.9));
    let tt = tor(v(0.0, 3.3, 2.6));
    ops.push(add(Cone(tb, tt, 0.75, 0.42), 0.4));
    // arms (posed to the pipes)
    let (xx, fww, dn) = (h_r.0[0], -h_r.0[1], -h_r.0[2]);
    let r_p = cfg.pick(0.42, 0.52);
    let mouth = pp(v(0.0, -2.32, -1.42));
    let top_c = mouth + fww * (r_p + 0.12) + dn * 0.05;
    let pitch = 2.0 * r_p + 0.04;
    let end = Pair([-1.0, 1.0].map(|sx: f64| top_c + xx * sx * 3.0 * pitch));
    let grip = Pair([end[-1.0] + dn * 1.7, end[1.0] + dn * 1.05]);
    let mut arm_j = Pair([[V3::default(); 3]; 2]);
    for sx in [-1.0, 1.0] {
        // provisional wrist for the IK (refined by the hand below)
        let w0 = grip[sx] + xx * sx * (r_p + 0.62) + dn * 1.15 - fww * 0.15;
        let (el, _) = two_bone(sh[sx], w0, 4.7, 4.1, v(sx * 0.9, 0.35, -1.0));
        arm_j[sx] = [sh[sx], el, w0];
        ops.extend(limb_ops(&arm_j[sx], &[0.95, 0.68, 0.52], 0.35, 1.0));
        // biceps
        ops.push(add(
            Displace(
                Ellipsoid(sh[sx] + (el - sh[sx]) * 0.45, v(0.95, 0.9, 1.75), basis(el - sh[sx], v(0.0, -1.0, 0.0))),
                skin.clone(),
                amp,
            ),
            0.4,
        ));
        ops.push(add(Ellipsoid(el + (w0 - el) * 0.3, v(0.75, 0.7, 1.35), basis(w0 - el, v(0.0, 0.0, 1.0))), 0.35));
        // forearm
    }
    f.apply_ops(&ops);
    // fur pass: shaggy goat legs
    let coat = |a: V3, b: V3, r: f64, flow: V3, size: [f64; 3], s: u64, tier: f64, strand: f64| {
        LockFur::new(cfg, vec![(a, b, r)], flow, size[0], size[1], size[2], s).strands(cfg, s, tier, strand)
    };
    let mut regions = Vec::new();
    for sx in [-1.0, 1.0] {
        let jl = legs[sx];
        let [hp, kk, aa, ft, _] = jl;
        let side = if sx > 0.0 { 11 } else { 9 };
        // haunch
        regions.push(coat(
            hp + v(0.0, 0.0, 1.0),
            hp + (kk - hp) * 0.95,
            2.6,
            v(0.0, 0.25, -1.0),
            [0.6, 1.2, 0.2],
            seed + side,
            0.9,
            0.3,
        ));
        // shank
        regions.push(coat(kk, aa, 1.6, (aa - kk).unit() + v(0.0, 0.0, -0.6), [0.5, 0.9, 0.15], seed + 10 + side, 0.8, 0.28));
        // cannon
        regions.push(coat(aa, ft, 1.1, (ft - aa).unit(), [0.4, 0.6, 0.08], seed + 20 + side, 0.7, 0.24));
    }
    // haunches
    regions.push(coat(
        tor(v(0.0, 0.2, 0.3)),
        tor(v(0.0, 0.3, -1.2)),
        2.7,
        v(0.0, 0.2, -1.0),
        [0.6, 1.2, 0.2],
        seed + 40,
        0.9,
        0.3,
    ));
    regions.push(coat(tb, tt, 1.1, (tt - tb).unit(), [0.4, 0.8, 0.15], seed + 41, 0.9, 0.3)); // tail
    let none = FurRegion::new(&[], v(0.0, 0.0, 1.0), 1.0, 1.0, 0.0, seed);
    let quiet = vec![(tor(v(0.0, -0.1, 3.4)), tor(v(0.0, 0.1, 9.0)), 2.9)]; // keep the bare torso smooth
    fur_pass(&mut f, &regions, &none, &quiet, 0.9);
    // waist fringe: hanging tufts where the hair meets the skin
    let wc = tor(v(0.0, 0.15, 1.35));
    for (i, a) in rng.uniforms(-5.0, 5.0, 18).into_iter().enumerate() {
        let a = (20.0 * i as f64 + a).to_radians();
        let d = lean * v(a.cos(), a.sin(), 0.0);
        let Some(q) = f.surface_point(wc, d, 6.0) else { continue };
        let ln = rng.uniform(1.0, 1.6);
        let tip = q + d * 0.35 - lean * v(0.0, 0.0, ln) + d * 0.15;
        f.add(Cone(q - d * 0.2 + lean * v(0.0, 0.0, 0.25), tip, rf(cfg, 0.52), cfg.tip(0.2)), 0.18);
    }
    // fetlock feathering and tail tuft
    for sx in [-1.0, 1.0] {
        let jl = legs[sx];
        let (ft, _) = (jl[3], jl[4]);
        for j in 0..5 {
            let a = (40.0 + 25.0 * j as f64).to_radians(); // round the back of the fetlock
            let d = v(a.cos() * (if j % 2 == 1 { 1.0 } else { -1.0 }) * 0.7, a.sin(), 0.0);
            let q = ft + d.unit() * 0.4;
            f.add(Cone(q + up * 0.3, q + d.unit() * 0.35 - up * cfg.pick(1.0, 0.8), rf(cfg, 0.36), cfg.tip(0.22)), 0.1);
        }
        for s in [-1.0, 1.0] {
            // two dewclaws behind the fetlock
            let fw = spec[sx][5].unit();
            let sd = fw.cross(up);
            let q = ft - fw * 0.55 + sd * s * 0.28 - up * 0.25;
            f.add(
                Ellipsoid(
                    q,
                    v(if fine { 0.22 } else { 0.5 }, if fine { 0.28 } else { 0.5 }, if fine { 0.32 } else { 0.5 }),
                    basis(up, fw),
                ),
                0.06,
            );
        }
    }
    for (_, [dx, dz]) in [[0.0, 1.0], [-0.45, 0.75], [0.45, 0.75]].into_iter().enumerate() {
        f.add(Cone(tt - (tt - tb).unit() * 0.3, tt + lean * v(dx, 0.35, dz), rf(cfg, 0.56), cfg.tip(0.25)), 0.12);
    }
    f.apply_each(&hoof_cut);
    // torso details
    if fine {
        if let Some(nv) = f.surface_point(tor(v(0.0, 0.0, 2.0)), lean * v(0.0, -1.0, 0.0), 4.0) {
            f.sub(Sphere(nv + lean * v(0.0, -0.05, 0.0), 0.22), 0.08); // navel
        }
        f.sub(Cone(tor(v(0.0, -1.65, 3.0)), tor(v(0.0, -1.95, 5.6)), 0.12, 0.12), 0.15); // linea alba
        for z in [3.6, 4.6] {
            // abdominal divisions
            f.sub(Cone(tor(v(-0.9, -1.55, z)), tor(v(0.9, -1.55, z)), 0.08, 0.08), 0.15);
        }
    }
    // face, hair, beard, ears, horns
    f.apply_each(&hdet);
    // curly hair: small curls over the crown, back and sides of the skull
    for _ in 0..cfg.choose(110, 60) {
        let (u, vvv) = (rng.uniform(-1.0, 1.0), rng.uniform(0.0, 1.0));
        let az = PI * u; // 0: forward
        let el = if (vvv * 1.1 - 0.15) < 1.0 { (vvv * 1.1 - 0.15).asin() } else { PI / 2.0 };
        let dl = v(az.sin() * el.cos(), -az.cos() * el.cos(), el.sin());
        if dl[1] < -0.25 && dl[2] < 0.55 {
            // leave the face clear
            continue;
        }
        if dl[2] < -0.05 && dl[1] < 0.3 {
            // not on the cheeks
            continue;
        }
        let d = h_r * dl;
        let Some(q) = f.surface_point(hc, d, 4.0) else { continue };
        let rc = cfg.pick(rng.uniform(0.4, 0.5), 0.55);
        f.add(Sphere(q + d * rc * 0.3, rc), 0.08);
    }
    // goatee: a pointed beard from the chin, its strands grooved
    let chin = pp(v(0.0, -1.72, -2.25));
    let gt = vec![chin + h_r * v(0.0, 0.25, 0.3), chin + h_r * v(0.0, -0.15, -0.7), chin + h_r * v(0.0, -0.35, -1.9)];
    tube(&mut f, &gt, &[0.62, 0.48, if fine { cfg.tip(0.12) } else { 0.5 }], 0.2, false);
    if fine {
        for dx in [-0.25, 0.0, 0.25] {
            f.sub(Cone(gt[0] + xx * dx * 1.4 - h_r.0[1] * 0.55, gt[2] + xx * dx * 0.3 - h_r.0[1] * 0.1, 0.05, 0.05), 0.02);
        }
    }
    // goat ears, standing out sideways with hollowed fronts
    for sx in [-1.0, 1.0] {
        let b0 = pp(v(sx * 1.75, 0.35, -0.05));
        let tip = pp(v(sx * 3.55, 0.75, -0.55));
        let t_e = cfg.pick(0.72, 1.05);
        f.add(FlatCone::new(b0, tip, 0.62, if fine { 0.16 } else { 0.45 }, t_e, h_r.0[2]).rounded(0.14), 0.2);
        let mut nrm = (tip - b0).unit().cross(h_r.0[2]).unit();
        if nrm.dot(h_r.0[1]) > 0.0 {
            nrm = -nrm;
        }
        if fine {
            f.sub(Ellipsoid(b0 + (tip - b0) * 0.42 + nrm * 0.42, v(0.3, 0.12, 0.6), basis(tip - b0, nrm)), 0.06);
        }
    }
    let horns = Pair([-1.0, 1.0].map(|sx: f64| horn(cfg, &mut f, pp, sx, 1.0)));
    // ivy wreath in the curls: a twisted vine with leaves round the crown
    let mut ring = Vec::new();
    for a in arange(-150.0, 151.0, 20.0).map(f64::to_radians) {
        let dl = v(a.sin() * 0.82, -a.cos() * 0.82, 0.58);
        if let Some(q) = f.surface_point(hc, h_r * dl, 4.5) {
            ring.push(q);
        }
    }
    if ring.len() > 6 {
        tube(&mut f, &ring, &vec![rf(cfg, 0.22); ring.len()], 0.08, false);
        for (i, q) in ring[1..ring.len() - 1].iter().step_by(2).copied().enumerate() {
            let nn = f.normal(q);
            let tg = (ring[(2 * i + 2).min(ring.len() - 1)] - ring[2 * i]).unit();
            leaf(cfg, &mut f, q, q + (tg * 0.6 + nn * 0.5).unit() * 1.3, nn - tg * 0.4, 0.55, cfg.pick(0.78, 1.0), false);
        }
    }
    // panpipes and hands
    pipes(cfg, &mut f, top_c, xx, dn, fww, r_p);
    for sx in [-1.0, 1.0] {
        let wrist = pipe_hand(cfg, &mut f, grip[sx], xx * sx, fww, dn, r_p, 1.0);
        let el = arm_j[sx][1];
        tube(&mut f, &[el, el + (wrist - el) * 0.6, wrist], &[0.62, 0.52, 0.45], 0.25, false);
        // forearm to the true wrist
    }
    // baldric, scabbard, belt, wineskin
    let mut rays = Vec::new();
    for t in linspace(0.0, 1.0, 9) {
        let o = tor(v(-1.9, 0.2, 7.2)) + (tor(v(1.9, 0.2, 0.9)) - tor(v(-1.9, 0.2, 7.2))) * t;
        rays.push((o, lean * v(0.0, -1.0, 0.15)));
    }
    let front = rays_points(&f, &rays, -0.05, 5.0);
    let rays = linspace(0.0, 1.0, 9)
        .map(|t| (tor(v(1.9, 0.2, 0.9)) + (tor(v(-1.9, 0.2, 7.2)) - tor(v(1.9, 0.2, 0.9))) * t, lean * v(0.0, 1.0, 0.15)))
        .collect::<Vec<_>>();
    let back = rays_points(&f, &rays, -0.05, 5.0);
    let over = rays_points(&f, &[(sh[-1.0] + v(0.6, 0.0, -0.5), v(0.0, 0.1, 1.0))], -0.05, 4.0);
    strap(cfg, &mut f, &[front, back, over].concat(), 0.9, 0.3, 0.06, true, 0, 0.28);
    // shortsword in its scabbard behind the left hip, hilt forward and up
    let hip_b = tor(v(2.25, 1.5, 0.8));
    let s_dir = v(0.2, 0.38, -0.9).unit();
    let s_tip = hip_b + s_dir * 5.4;
    tube(&mut f, &[hip_b, s_tip], &[cfg.pick(0.55, 0.62), cfg.pick(0.4, 0.5)], 0.1, false);
    f.add(Ellipsoid(s_tip, v(0.48, 0.48, 0.6), basis(s_dir, v(0.0, 0.0, 1.0))), 0.08); // chape
    f.add(Cone(hip_b - s_dir * 0.1, hip_b + s_dir * 0.35, 0.72, 0.72), 0.06); // throat
    let gc = hip_b - s_dir * 0.25;
    // crossguard
    f.add(
        Cuboid(gc, v(1.25, cfg.pick(0.22, 0.5), cfg.pick(0.22, 0.5)), 0.1, basis(s_dir, v(0.0, 0.0, 1.0)) * rot(0.0, 0.0, 0.0)),
        0.04,
    );
    f.add(Cone(gc, gc - s_dir * 1.6, 0.36, 0.34), 0.04); // grip
    f.add(Sphere(gc - s_dir * 1.8, 0.48), 0.05); // pommel
    if fine {
        for j in 0..4 {
            // grip wrap
            let c = gc - s_dir * (0.3 + 0.35 * j as f64);
            f.add(Cone(c - s_dir * 0.06, c + s_dir * 0.06, 0.42, 0.42), 0.02);
        }
    }
    // cord belt over the waist fringe
    let belt_c = tor(v(0.0, 0.15, 1.15));
    let belt = rays_points(
        &f,
        &arange(0.0, 360.0, 12.0).map(f64::to_radians).map(|a| (belt_c, lean * v(a.cos(), a.sin(), 0.0))).collect::<Vec<_>>(),
        -0.08,
        6.0,
    );
    let loop_ = [belt.iter().copied().map(|(p, _)| p).collect::<Vec<_>>(), vec![belt[0].0]].concat();
    tube(&mut f, &loop_, &vec![if fine { rf(cfg, 0.32) } else { 0.55 }; loop_.len()], 0.06, false);
    // wineskin at the right hip
    if let Some(ws_top) = f.surface_point(belt_c, lean * v(-1.0, -0.35, 0.0), 6.0) {
        let bag = ws_top + v(-0.95, -0.35, -2.0);
        f.add(Ellipsoid(bag, v(1.05, 0.8, 1.5), rot(6.0, -14.0, 20.0)), 0.25);
        let nk = bag + v(0.15, -0.35, 1.55);
        f.add(Cone(bag + v(0.0, 0.0, 0.9), nk, 0.55, 0.35), 0.2);
        f.add(Cone(nk, nk + v(0.05, -0.1, 0.55), 0.36, 0.3), 0.05); // stopper
        tube(
            &mut f,
            &[nk + v(0.0, 0.0, 0.2), nk + (ws_top - nk) * 0.5 + v(0.0, -0.3, 0.0), ws_top],
            &[if fine { rf(cfg, 0.22) } else { 0.5 }; 3],
            0.06,
            false,
        );
        if fine {
            f.add(Cone(nk - v(0.0, 0.0, 0.1), nk + v(0.0, 0.0, 0.1), 0.48, 0.48), 0.03); // tie
            for z in [-0.6, 0.3] {
                // creases in the skin
                f.sub(Cone(bag + v(-0.9, -0.5, z), bag + v(0.6, -0.8, z + 0.25), 0.06, 0.06), 0.05);
            }
        }
    }
    // clip, mesh the figure
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let crown = horns[-1.0]
        .iter()
        .copied()
        .map(|p| p[2])
        .fold(f64::MIN, f64::max)
        .max(horns[1.0].iter().copied().map(|p| p[2]).fold(f64::MIN, f64::max))
        .max((hc + h_r * v(0.0, 0.3, 2.6))[2]);

    let m_body = f.to_solid()?;
    // ground: stump, toadstools, leaf, acorn
    let mut gops = Vec::new();
    let sc = v(stump_c[0], stump_c[1], hh - 0.3);
    let top_z = hh + stump_top;
    let rs = 2.05;
    gops.push(add(Cone(sc, v(sc[0], sc[1], top_z - 0.1), rs + 0.35, rs), 0.0));
    gops.push(add(Cone(v(sc[0], sc[1], top_z - 0.25), v(sc[0], sc[1], top_z), rs - 0.1, rs - 0.2), 0.15));
    for j in 0..cfg.choose(14, 8) {
        // bark ridges
        let a = 2.0 * PI * j as f64 / cfg.pick(14.0, 8.0) + rng.uniform(-0.12, 0.12);
        let d = v(a.cos(), a.sin(), 0.0);
        gops.push(add(
            Cone(sc + d * (rs + 0.3), v(sc[0], sc[1], top_z - 0.35) + d * (rs - 0.05), cfg.pick(0.22, 0.35), cfg.pick(0.18, 0.3)),
            0.08,
        ));
    }
    gops.push(sub(Cuboid(v(sc[0], sc[1], top_z + 2.0), v(rs + 0.8, rs + 0.8, 2.0), 0.0, M3::ID), 0.05)); // sawn flat top
    for [a, ln] in [[200.0_f64.to_radians(), 2.8_f64], [95.0_f64.to_radians(), 2.4]] {
        // roots running into the ground
        let d = v(a.cos(), a.sin(), 0.0);
        let p0 = sc + d * (rs - 0.2) + v(0.0, 0.0, 1.4);
        let p1 = sc + d * (rs + ln * 0.5) + v(0.0, 0.0, 0.55);
        let p2 = sc + d * (rs + ln) + v(0.0, 0.0, 0.1);
        gops.push(add(Cone(p0, p1, 0.8, 0.55), 0.3));
        gops.push(add(Cone(p1, p2, 0.55, 0.3), 0.2));
    }
    // moss cushion on the stump top behind the hoof
    gops.push(add(Ellipsoid(v(sc[0] + 0.6, sc[1] + 1.0, top_z + 0.05), v(1.05, 0.8, 0.38), M3::ID), 0.25));
    // three toadstools behind the right leg
    for [x, y, hs, rcap] in [[-6.8, 4.6, 3.1, 1.35], [-5.2, 6.3, 2.2, 1.0], [-7.9, 2.6, 1.6, 0.8]] {
        let b = v(x, y, hh - 0.2);
        let top = b + v(0.15, 0.1, hs);
        gops.push(add(Ellipsoid(top + v(0.0, 0.0, 0.15), v(rcap, rcap, rcap * 0.55), M3::ID), 0.15));
        // gills underneath
        gops.push(sub(Ellipsoid(top - v(0.0, 0.0, 0.42 * rcap), v(rcap * 0.72, rcap * 0.72, rcap * 0.4), M3::ID), 0.08));
        // stem, into the cap
        gops.push(add(Cone(b, top + v(0.0, 0.0, 0.2), rf(cfg, 0.42 * rcap + 0.08), rf(cfg, 0.3 * rcap + 0.06)), 0.1));
        if fine {
            for _ in 0..4 {
                // spots on the cap
                let az = rng.uniform(0.0, 2.0 * PI);
                let rr = rng.uniform(0.25, 0.7) * rcap;
                let q = top + v(az.cos() * rr, az.sin() * rr, 0.15 + rcap * 0.55 * (1.0 - (rr / rcap).powi(2)).max(0.0).sqrt());
                gops.push(add(Sphere(q, 0.17), 0.04));
            }
        }
    }
    if fine {
        // concentric growth rings on the stump top (after the moss so they cut the wood only)
        for rr in [0.6, 1.1, 1.55] {
            let n = 24;
            let pts = (0..n + 1)
                .map(|i| {
                    v(
                        sc[0] + (2.0 * PI * i as f64 / n as f64).cos() * rr,
                        sc[1] + (2.0 * PI * i as f64 / n as f64).sin() * rr,
                        top_z,
                    )
                })
                .collect::<Vec<_>>();
            for (aaa, bb) in pts.windows(2).map(|w| (w[0], w[1])) {
                gops.push(sub(Cone(aaa, bb, 0.06, 0.06), 0.02));
            }
        }
    }
    let mut gf_parts = Vec::new();
    // fallen oak leaf and acorn at the front, pebbles
    let mut lf = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 2.0), cfg.vox(0.1));
    leaf(cfg, &mut lf, v(-3.6, -8.4, hh + 0.1), v(-0.9, -9.6, hh + 0.25), v(0.0, 0.0, 1.0), 1.05, cfg.pick(0.5, 1.0), true);
    for s in [-1.0, 1.0] {
        // oak-leaf lobes
        for t in [0.3, 0.6] {
            let p = v(-3.6, -8.4, hh + 0.1) + (v(-0.9, -9.6, hh + 0.25) - v(-3.6, -8.4, hh + 0.1)) * t;
            let dd = v(2.7, -1.2, 0.0).cross(v(0.0, 0.0, 1.0)).unit() * s;
            lf.add(Ellipsoid(p + dd * 0.8, v(0.55, 0.45, cfg.pick(0.25, 0.5)), basis(v(0.0, 0.0, 1.0), dd)), 0.15);
        }
    }
    let ac = v(1.6, -9.0, hh + 0.45);
    lf.add(Ellipsoid(ac, v(0.55, 0.85, 0.55), rot(0.0, 0.0, 60.0)), 0.0);
    let cup = ac + v(0.45, 0.25, 0.0);
    lf.add(Ellipsoid(cup, v(0.62, 0.45, 0.62), rot(0.0, 0.0, 60.0)), 0.1);
    lf.add(Cone(cup + v(0.3, 0.2, 0.1), cup + v(0.75, 0.45, 0.2), rf(cfg, 0.15), rf(cfg, 0.15)), 0.05);
    for (x, y, r) in [(8.6, 3.6, 0.6), (-1.2, 9.6, 0.55), (9.6, -3.4, 0.5), (5.8, 8.0, 0.65), (-9.6, -2.6, 0.5), (0.4, 7.4, 0.45)]
    {
        lf.add(Ellipsoid(v(x, y, hh - 0.1), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2);
    }
    lf.floor(hh - 0.6);
    gf_parts.push(lf.to_solid()?);
    let mut gf = Field::from_ops(&gops, cfg.vox(0.1), 0.8);
    gf.floor(hh - 0.6);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    let mut out = base.union(&gf.to_solid()?).union(&m_body);
    for p in gf_parts {
        out = out.union(&p);
    }
    figure(out, &[("crown", crown - hh)])
}

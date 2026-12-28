//! Giant Goat (new monster), Large, 50 mm base: a great mountain goat charging off a rock step, the
//! head raised to brow level with the chin tucked so the brow and horn bosses lead, the neck thrust out,
//! the body tilted forward, the forelegs gathered back under the chest and the hind legs extended in a
//! drive, its massive ridged horns sweeping back and round over the neck.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, rot, v, M3, V3};
use crate::kits::bones;
use crate::kits::monster::num::{arclen, gradient, interp3};
use crate::kits::spinefur::{spine_noise, Spines};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const CTRL: [V3; 10] = [
    v(0.0, -17.4, 11.6),
    v(0.0, -17.9, 13.6),
    v(0.0, -17.2, 15.7),
    v(0.0, -14.6, 17.0),
    v(0.0, -10.6, 16.9),
    v(0.0, -6.6, 16.8),
    v(0.0, -2.0, 17.4),
    v(0.0, 3.0, 17.9),
    v(0.0, 7.4, 18.4),
    v(0.0, 9.4, 19.4),
];
const STEP: f64 = 1.6;
/// Points evenly spaced along a spline, and how far along it each is, from 0 to 1.
fn catmull(ctrl: &[V3], n: usize) -> (Vec<V3>, Vec<f64>) {
    let pts = spline(ctrl, 30);
    let s = arclen(&pts);
    let end = s[s.len() - 1];
    linspace(0.0, 1.0, n).map(|u| (interp3(u * end, &s, &pts), u)).unzip()
}

fn profile(u: f64) -> [f64; 2] {
    const K: [[f64; 3]; 10] = [
        [0.0, 0.9, 1.0],
        [0.07, 1.5, 1.6],
        [0.14, 2.1, 2.3],
        [0.2, 2.0, 2.4],
        [0.3, 2.6, 3.4],
        [0.42, 3.6, 4.4],
        [0.6, 3.8, 4.2],
        [0.8, 3.6, 4.0],
        [0.92, 2.6, 2.6],
        [1.0, 0.8, 0.7],
    ];
    let u_ = K.map(|k| k[0]);
    [1, 2].map(|i| interp(u, &u_, &K.map(|k| k[i])))
}

fn frame_at(t: V3) -> M3 {
    let t = t.unit();
    let x = t.cross(v(0.0, 0.0, 1.0)).unit();
    let z = x.cross(t);
    M3([x, t, z])
}

/// Two spiral horns from the crown: adds their ops, returns [(points, radii)] for the growth rings.
/// Module-level so a figure built on this goat can swap the horns.
fn make_horns(ops: &mut Vec<Op>, crown: V3) -> Vec<(Vec<V3>, Vec<f64>)> {
    let mut horn_pts = Vec::new();
    for sx in [-1.0, 1.0] {
        let root = crown + v(sx * 0.9, 0.0, 0.0);
        let mut hp = Vec::new();
        let n_hat = v(sx * 0.8, 0.0, 0.6).unit(); // spiral plane tilted outward from the head
        let r0 = 3.8;
        let cc = root + v(0.0, r0, 0.0);
        for t in linspace(0.0, 1.0, 36) {
            let a = 1.4 * PI * t;
            let r = r0 * (-0.2 * a).exp();
            hp.push(cc + (v(0.0, 1.0, 0.0) * -a.cos() + n_hat * a.sin()) * r + v(sx * 0.45 * a, 0.0, 0.0));
        }
        // heavier at the base
        let radii = linspace(0.0, 1.0, 36).map(|t| 1.7 * (1.0 - 0.8 * t).powf(1.1) + 0.14).collect::<Vec<_>>();
        for i in 0..hp.len() - 1 {
            ops.push(add(Cone(hp[i], hp[i + 1], radii[i], radii[i + 1]), 0.2));
            // triangular section: a keel along the front (outer) edge of the curl and a flat inner face
            let ax = (hp[i + 1] - hp[i]).unit();
            let out = (ax.cross(v(sx * 1.0, 0.0, 0.0)) * -1.0).unit();
            let out = (out - ax * out.dot(ax)).unit();
            ops.push(add(
                Cone(hp[i] + out * radii[i] * 0.55, hp[i + 1] + out * radii[i + 1] * 0.55, radii[i] * 0.55, radii[i + 1] * 0.55),
                0.15,
            ));
        }
        horn_pts.push((hp, radii));
    }
    horn_pts
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 19;
    let diam = 50.0;
    let (_, hhh, _) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.12, 0.13));
    let (pts, u) = catmull(&CTRL.iter().copied().map(|V3([x, y, z])| v(x, y, hhh + z)).collect::<Vec<_>>(), 300);
    let tang = gradient(&pts);
    let mut ops = Vec::new();
    for i in (0..pts.len()).step_by(2) {
        let [w, hh] = profile(u[i]);
        let rm = frame_at(tang[i]);
        ops.push(add(Ellipsoid(pts[i], v(w, tang[i].len() * 1.8 + 0.35, hh), rm), 0.7));
    }
    // realism pass: body masses under the swept form, so the trunk is not a uniform tube: the
    // shoulder blades and the point of the shoulder, a deep brisket between the forelegs, the belly
    // tucked up behind the ribs, and round haunches over the hind legs
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 2.55, -6.4, hhh + 15.0), v(1.0, 2.2, 2.9), rot(-22.0, 0.0, 0.0)), 0.9)); // shoulder blade
        ops.push(add(Ellipsoid(v(sx * 2.4, -7.6, hhh + 12.6), v(1.1, 1.4, 1.5), M3::ID), 0.8)); // point of the shoulder
        ops.push(add(Ellipsoid(v(sx * 2.25, 6.4, hhh + 14.6), v(1.5, 2.9, 2.9), rot(18.0, 0.0, 0.0)), 0.9));
        // haunch
    }
    ops.push(add(Ellipsoid(v(0.0, -7.0, hhh + 12.4), v(2.3, 2.0, 2.0), M3::ID), 1.0)); // brisket
    ops.push(sub(Ellipsoid(v(0.0, 3.4, hhh + 10.6), v(4.6, 3.4, 1.6), M3::ID), 1.2)); // tuck-up of the belly
                                                                                      // throat: the dewlap and the long throat
                                                                                      // mane under the lowered neck
    ops.push(add(Ellipsoid(pts[(0.24 * pts.len() as f64) as usize] - v(0.0, 0.0, 2.6), v(1.7, 2.4, 2.2), M3::ID), 1.2));
    // legs (realism pass): jointed limbs in place of straight cones on ball knees. Fore: upper arm
    // back to the elbow against the chest, forearm with its muscle belly forward to a flat knee
    // (carpus), a slim cannon, the fetlock and a sloping pastern; braced forward for the charge.
    // Hind: thigh, the stifle forward under the flank, the gaskin back to a sharp hock with the
    // Achilles tendon behind, a long cannon down to the fetlock.
    let (mut hooves, mut legs) = (Vec::new(), Vec::new());
    for sx in [-1.0, 1.0] {
        // forelegs gathered back under the chest; hind legs driving off the rock step, extended back
        let lead = if sx < 0.0 { 0.8 } else { -0.6 }; // one foreleg a little ahead of the other
        let fj = vec![
            v(sx * 2.55, -7.4, hhh + 12.4),
            v(sx * 2.7, -5.4, hhh + 9.4),
            v(sx * 2.85, -6.9 + lead, hhh + 5.4),
            v(sx * 2.9, -7.0 + lead, hhh + 2.1),
            v(sx * 2.95, -7.2 + lead, hhh + 0.9),
        ];
        let hj = vec![
            v(sx * 2.6, 6.8, hhh + 14.0),
            v(sx * 2.95, 5.0, hhh + 10.0),
            v(sx * 2.95, 10.4, hhh + 7.4),
            v(sx * 2.95, 11.4, hhh + STEP + 2.1),
            v(sx * 2.95, 11.6, hhh + STEP + 0.9),
        ];
        for (jt, front) in [(fj, true), (hj, false)] {
            let rr = if front { [1.7, 1.15, 0.74, 0.7, 0.64] } else { [2.0, 1.25, 0.78, 0.7, 0.64] };
            for i in 1..jt.len() {
                let (a, b, ra, rb) = (jt[i - 1], jt[i], rr[i - 1], rr[i]);
                ops.push(add(Cone(a, b, cfg.r_haft(ra), cfg.r_haft(rb)), 0.35));
            }
            if front {
                // triceps
                ops.push(add(
                    Ellipsoid(jt[0] + (jt[1] - jt[0]) * 0.45 + v(0.0, -0.3, 0.0), v(1.25, 1.3, 1.9), rot(-25.0, 0.0, 0.0)),
                    0.6,
                ));
                ops.push(add(Sphere(jt[1] + v(0.0, 0.55, 0.1), 0.6), 0.35)); // point of the elbow
                let fa = jt[2] - jt[1];
                // forearm belly
                ops.push(add(
                    Ellipsoid(
                        jt[1] + fa * 0.35 + v(0.0, -0.35, 0.0),
                        v(0.95, 0.95, 1.7),
                        rot(fa[1].atan2(-fa[2]).to_degrees(), 0.0, 0.0),
                    ),
                    0.45,
                ));
                ops.push(add(Ellipsoid(jt[2], v(0.78, 0.62, 0.75), M3::ID), 0.25));
            // flat knee
            } else {
                // thigh
                ops.push(add(
                    Ellipsoid(jt[0] + (jt[1] - jt[0]) * 0.4 + v(0.0, 0.4, 0.0), v(1.4, 1.9, 2.4), rot(15.0, 0.0, 0.0)),
                    0.7,
                ));
                // gaskin
                ops.push(add(
                    Ellipsoid(jt[1] + (jt[2] - jt[1]) * 0.35 + v(0.0, 0.3, 0.2), v(0.95, 1.05, 1.6), rot(-55.0, 0.0, 0.0)),
                    0.45,
                ));
                // Achilles tendon
                ops.push(add(
                    Cone(jt[1] + (jt[2] - jt[1]) * 0.35 + v(0.0, 0.85, 0.0), jt[2] + v(0.0, 0.45, 0.1), 0.5, 0.36),
                    0.3,
                ));
                ops.push(add(Sphere(jt[2] + v(0.0, 0.42, 0.05), 0.42), 0.2)); // point of the hock
            }
            ops.push(add(Ellipsoid(jt[3], v(0.68, 0.72, 0.62), M3::ID), 0.2)); // fetlock
            hooves.push((jt[4], sx));
            legs.push(jt);
        }
    }
    // beard (realism pass): a tapering fall of separate locks from the chin, hanging and curling
    // a little forward at the ends, instead of a single drip
    let ib = (0.05 * (pts.len() as f64 - 1.0)) as usize;
    let rbb = frame_at(tang[ib]);
    let chin = pts[ib] - rbb.0[2] * 0.75;
    let mut rng_b = Rng::new(seed + 7);
    // a flowing tuft: locks packed together under the chin, swept back by the charge and spreading a
    // little toward ragged tips of uneven length; the strand grooves between them are cut later
    let mut beard = Vec::new();
    for k in 0..9 {
        let x0 = (k as f64 - 4.0) * 0.22;
        let row = k % 2;
        let q0 = chin + v(x0, 0.3 + 0.35 * row as f64, 0.3);
        let ln = 3.4 - 0.25 * (k as f64 - 4.0).abs() + rng_b.uniform(-0.4, 0.4);
        let q2 = q0 + v(x0 * 0.9, 1.8 + 0.3 * row as f64, -ln); // swept back under the throat
        let q1 = q0 + v(x0 * 0.3, 0.3, -ln * 0.55);
        ops.extend(bones::bezier_tube(q0, q1, q2, cfg.r_haft(0.62), cfg.r_haft(0.34), 7, 0.45));
        beard.push([q0, q1, q2]);
    }
    // horns: tapering tubes along a logarithmic spiral, back and outward from the crown
    let ih = (0.12 * (pts.len() as f64 - 1.0)) as usize;
    let crown = pts[ih] + v(0.0, 0.4, 1.8);
    let horn_pts = make_horns(&mut ops, crown);
    let mut f = Field::from_ops(&ops, h, 2.2);
    // coat (realism pass): long shaggy hair as grooves that run along the body and down the
    // legs (detailed/spinefur.py; the old world-aligned streaks drew contour rings round the body),
    // longer and deeper on the lower flanks and the throat, short and close below the knees and
    // hocks and on the face; a softer noise breaks it into locks
    let up = v(0.0, 0.0, 1.0);
    let mut spines = Spines::default();
    pts.iter().zip(&tang).for_each(|(p, t)| spines.push(*p, *t, up));
    legs.iter().for_each(|jt| spines.chain(&jt[..4], v(0.0, -1.0, 0.0)));
    let nb = pts.len();
    let lz: Vec<f64> = spines.p.iter().enumerate().map(|(i, p)| if i < nb { 99.0 } else { p[2] - hhh }).collect();
    let wt = |j: usize, ang: f64| {
        let head = if j < nb && u[j] < 0.13 { 0.35 } else { 1.0 };
        let low = ((lz[j] - 4.0) / 5.0).clamp(0.25, 1.0); // close coat below the knee and hock
        let skirt = if j < nb { 0.8 + 0.35 * (ang.abs() / PI).clamp(0.0, 1.0) } else { 1.0 };
        // fade where the leg angle wraps
        let seam = if j < nb { 1.0 } else { ((PI - ang.abs()) / 0.7).clamp(0.0, 1.0) };
        head * low * skirt * seam
    };
    // body locks hang down and back from the dorsal line (the groove phase runs with the distance
    // along the spine, slanted back as it descends the flank); on the legs the grain runs down the leg
    let [pitch, amp] = cfg.choose([1.3, 0.1], [1.1, 0.045]);
    let (n1, n2) = (Noise3::new(0.9, seed), Noise3::new(0.35, seed + 1));
    let near: Vec<bool> = f.d.iter().map(|d| d.abs() < 0.8).collect();
    spines.relief(&mut f, 0.8, |p, j, arc, along, ang| {
        let phase = 2.0 * PI * (if j < nb { along + 0.45 * arc.abs() } else { arc }) / pitch + 1.4 * n1.at(p);
        amp * (0.55 + 0.45 * (n2.at(p) * 1.6 + 0.3).clamp(0.0, 1.0)) * wt(j, ang) * phase.sin()
    });
    // soften the lock crests a little (a sub-voxel blur over the coat band): where the spine bends at
    // the shoulders the locks crowd together and their crests would otherwise sharpen into fins
    let crisp = f.d.clone();
    f.blur(0.9);
    f.d.iter_mut().zip(crisp).zip(near).for_each(|((d, c), near)| *d = if near { *d } else { c });
    spine_noise(&mut f, cfg.pick(0.06, 0.05), 1.4, seed + 3, 0.8);
    // horn annulations (realism pass): close growth rings cut as shallow grooves into the horn,
    // closer together toward the tip, with the bulging ridge left between them (the old added rings
    // stood proud like hoops)
    for (hp, radii) in &horn_pts {
        for i in 1..hp.len() - 9 {
            // stop short of the tip, which lies against the neck
            if i > 18 && i % 2 == 1 {
                continue;
            }
            let ax = (hp[i + 1] - hp[i - 1]).unit();
            let uu = ax.cross(v(1.0, 0.0, 0.0)).unit();
            let vv = ax.cross(uu);
            let sxh = if hp[0][0] > 0.0 { 1 } else { -1 };
            let out = (ax.cross(v(sxh as f64 * 1.0, 0.0, 0.0)) * -1.0).unit();
            let ang0 = out.dot(vv).atan2(out.dot(uu)); // the rings ride up over the keel
            let ring = linspace(0.0, 2.0 * PI, 19)
                .map(|a| hp[i] + (uu * a.cos() + vv * a.sin()) * (radii[i] * (1.0 + 0.35 * (a - ang0).cos().max(0.0)) + 0.06))
                .collect::<Vec<_>>();
            for (p0, p1) in ring.windows(2).map(|w| (w[0], w[1])) {
                f.sub(Cone(p0, p1, cfg.pick(0.17, 0.2), cfg.pick(0.17, 0.2)), 0.06);
            }
        }
    }
    // strand grooves down the beard tuft (resin), between and along the locks
    if !cfg.fdm {
        for [q0, q1, q2] in beard.iter().copied().step_by(2) {
            for _ in [0.15] {
                let pa = q0 + (q1 - q0) * 0.4;
                let pb = q1 + (q2 - q1) * 0.75;
                for e in [-1.0, 1.0] {
                    f.sub(Cone(pa + v(e * 0.3, -0.4, 0.0), pb + v(e * 0.3, -0.25, 0.0), 0.09, 0.09), 0.03);
                }
            }
        }
    }
    // head: eyes, ears, nostrils
    let ie = (0.09 * (pts.len() as f64 - 1.0)) as usize;
    let rhh = frame_at(tang[ie]);
    let (hx, hy, hz) = (rhh.0[0], rhh.0[1], rhh.0[2]);
    let [w, _] = profile(u[ie]);
    for sx in [-1.0, 1.0] {
        let e = pts[ie] + hx * sx * (w - 0.25) + hz * 0.6;
        f.add(Sphere(e, 0.5), 0.1);
        f.sub(Cuboid(e + hx * sx * 0.45, v(0.12, 0.35, 0.08), 0.03, rhh), 0.01); // horizontal pupil
        let ea = pts[(0.14 * (pts.len() as f64 - 1.0)) as usize] + hx * sx * 2.4 + hz * 0.6;
        f.add(Ellipsoid(ea, v(1.4, 0.5, 0.45), rhh * rot(0.0, sx * 15.0, 0.0)), 0.2); // ear swept sideways
        f.sub(Sphere(pts[1] + hx * sx * 0.45 + hz * 0.3 - hy * 0.2, 0.22), 0.02);
        // nostril
    }
    // cloven hooves (realism pass): two wedge-shaped claws with flat soles and a cleft between
    // them, the walls angled forward to blunt tips, and two dewclaws behind the fetlock
    for (fe, _) in hooves.iter().copied() {
        for side in [-1.0, 1.0] {
            let c = v(fe[0] + side * 0.42, fe[1] - 0.35, fe[2] - 0.4);
            f.add(Ellipsoid(c, v(0.48, 0.95, 0.62), rot(-12.0, 0.0, side * 6.0)), 0.12);
        }
        f.add(Cone(fe + v(0.0, 0.1, 0.3), fe + v(0.0, -0.1, -0.1), 0.66, 0.85), 0.2); // coronet
        f.sub(Cuboid(v(fe[0], fe[1] - 0.9, fe[2] - 0.35), v(0.07, 0.75, 0.6), 0.03, M3::ID), 0.04); // cleft
        for side in [-1.0, 1.0] {
            f.add(Ellipsoid(fe + v(side * 0.32, 0.62, 0.75), v(0.2, 0.22, 0.28), M3::ID), 0.08);
            // dewclaws
        }
    }
    f.floor(hhh - 0.6);
    let mid = pts[pts.len() / 2];
    let top = f.surface_point(mid, v(0.0, 0.0, 1.0), 8.0).map_or(0.0, |p| p[2] - hhh);
    let m_body = f.to_solid()?;
    // ledge: stepped slabs, scree, grass tuft
    let tt = hhh + 0.1;
    let mut gops = Vec::new();
    let mut rng = Rng::new(seed);
    for [x, y, ww, d, t, a] in
        [[-14.0, 8.0, 6.0, 4.0, 1.2, 20.0], [13.0, 12.0, 5.0, 3.6, 1.6, -30.0], [-12.0, -12.0, 4.0, 3.0, 0.8, 50.0]]
    {
        gops.push(add(Cuboid(v(x, y, tt + t / 2.0), v(ww, d, t / 2.0 + 0.3), 0.3, rot(0.0, 0.0, a)), 0.1));
    }
    for _ in 0..8 {
        let c = v(rng.uniform(-18.0, 18.0), rng.uniform(-18.0, 18.0), tt + 0.3);
        if c[0].hypot(c[1]) > 21.0 || c[0].hypot(c[1]) < 9.0 {
            continue;
        }
        gops.push(add(Cuboid(c, v(0.6, 0.5, 0.4), 0.1, rot(rng.uniform(0.0, 30.0), 0.0, rng.uniform(0.0, 90.0))), 0.05));
    }
    // the rock step the hind legs drive off: a slab of fractured rock with a broken front edge
    for [x, y, ww, d, a] in [[0.0, 12.0, 6.4, 4.2, 4.0], [-4.6, 15.4, 3.4, 2.4, -18.0], [4.8, 15.0, 3.0, 2.6, 22.0]] {
        gops.push(add(Cuboid(v(x, y, hhh + STEP / 2.0), v(ww, d, STEP / 2.0 + 0.3), 0.45, rot(0.0, 0.0, a)), 0.4));
    }
    for _ in 0..6 {
        // fallen chips at the foot of the step
        let c = v(rng.uniform(-5.0, 5.0), rng.uniform(6.6, 7.6), tt + 0.25);
        gops.push(add(Cuboid(c, v(0.55, 0.45, 0.35), 0.1, rot(rng.uniform(0.0, 30.0), 0.0, rng.uniform(0.0, 90.0))), 0.05));
    }
    // mountain flowers: cushions of small round blooms on short stems, here and there among the rocks
    for [x, y] in [[-16.0, -4.0], [8.0, -16.0], [17.0, 2.0], [-7.0, 19.0], [-19.0, 6.0]] {
        let b = v(x, y, tt);
        gops.push(add(Ellipsoid(b, v(1.3, 1.1, 0.5), M3::ID), 0.3)); // leafy cushion
        for j in 0..5 {
            let a = 2.0 * PI * j as f64 / 5.0 + rng.uniform(-0.3, 0.3);
            let st = b + v(0.7 * a.cos(), 0.7 * a.sin(), 0.2);
            let top = st + v(0.25 * a.cos(), 0.25 * a.sin(), 1.0 + rng.uniform(0.0, 0.5));
            gops.push(add(Cone(st, top, cfg.r_haft(0.3), cfg.r_haft(0.28)), 0.08));
            gops.push(add(Sphere(top, cfg.pick(0.5, 0.6)), 0.1)); // bloom
            for q in 0..5 {
                let aq = 2.0 * PI * q as f64 / 5.0;
                gops.push(add(Sphere(top + v(0.4 * aq.cos(), 0.4 * aq.sin(), -0.1), cfg.pick(0.3, 0.42)), 0.08));
                // petals
            }
        }
    }
    let gc = v(12.0, -9.0, tt);
    for k in 0..7 {
        let a = 2.0 * PI * k as f64 / 7.0;
        gops.push(add(Cone(gc, gc + v(1.2 * a.cos(), 1.2 * a.sin(), 2.6), cfg.r_haft(0.4), cfg.r_haft(0.25)), 0.1));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.11), 0.6);
    gf.floor(hhh - 0.6);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&gf.to_solid()?).union(&m_body), &[("top", top)])
}

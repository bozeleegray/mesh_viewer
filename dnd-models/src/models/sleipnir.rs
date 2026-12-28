//! Sleipnir, Large, 50 mm base: the eight-legged grey horse of Odin in Norse mythology, as the Gotlandic picture
//! stones show him: striding out at a fast walk on eight legs, four under the chest and four under the
//! hindquarters, saddled and bridled for his rider, his mane and tail flying. The Sigrdrífumál tells of runes cut on
//! Sleipnir's teeth.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::fiend::cubic;
use crate::kits::horse::{along, legs_and_dock, run, whole_horse};
use crate::kits::monster::num::FieldExt;
use crate::kits::quadruped::hoof;
use crate::kits::{biped, fur};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Op, Ring, Sphere, add, ops_bounds};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const S_: f64 = 1.05;
const Y0: f64 = 1.4;
/// A foot hanging clear of the ground: its hoof, sole at c, at the end of the pastern along `dir`.
fn raised_hoof(c: V3, dir: V3, s: f64) -> Op {
    let up = along(-dir) * UP;
    add(Cone(c + up * 0.1, c + up * 1.2 * s, 1.05 * s, 0.82 * s), 0.12)
}

/// A kit foreleg, moved dx outward and dy back (mm). lift: None planted, else the height factor of
/// the raised leg, its knee forward, cannon folded back and hoof cocked.
fn fore_leg(ops: &mut Vec<Op>, ss: impl Fn(V3) -> V3, s: f64, sx: f64, dx: f64, dy: f64, lift: Option<f64>) {
    let at = |x: f64, y: f64, z: f64| ss(v(x, y, z)) + v(sx * dx, dy, 0.0);
    let pp = |y: f64, z: f64| at(sx * 2.3, y, z);
    let el = at(sx * 2.48, -7.4, 11.4);
    let [kn, fl, hc] = match lift {
        None => [pp(-7.8, 6.3), pp(-8.0, 1.75), pp(-8.7, 0.0)],
        Some(lift) => [pp(-10.7, 7.0 + 1.0 * lift), pp(-9.6, 3.2 + 1.2 * lift), pp(-8.6, 1.3 + 1.2 * lift)],
    };
    ops.push(add(Ellipsoid(el + (kn - el) * 0.3, v(1.2, 1.3, 2.4) * s, along(kn - el)), 0.5));
    run(ops, [el, kn], [1.2 * s, 0.8 * s], 0.4);
    ops.push(add(Ellipsoid(kn, v(0.85, 0.9, 0.95) * s, M3::ID), 0.2));
    run(ops, [kn, fl], [0.66 * s, 0.6 * s], 0.2);
    ops.push(add(Sphere(fl, 0.76 * s), 0.2));
    if lift.is_none() {
        run(ops, [fl, pp(-8.35, 1.25)], [0.66 * s, 0.62 * s], 0.2);
        ops.extend(hoof(hc, v(0.0, -1.0, 0.0), s));
    } else {
        let hf = (hc - fl).unit();
        run(ops, [fl, hc - hf * 0.4 * s], [0.66 * s, 0.6 * s], 0.2);
        ops.push(raised_hoof(hc, hf, s));
    }
}

/// A kit hind leg, moved like a foreleg. step: swung forward, the hoof just clear of the ground.
fn hind_leg(ops: &mut Vec<Op>, ss: impl Fn(V3) -> V3, s: f64, sx: f64, dx: f64, dy: f64, step: bool) {
    let at = |x: f64, y: f64, z: f64| ss(v(x, y, z)) + v(sx * dx, dy, 0.0);
    let pp = |y: f64, z: f64| at(sx * 2.5, y, z);
    let st = at(sx * 2.5 * 1.12, 4.8, 12.4);
    let [ho, fh, hh, pt] = if step {
        [pp(8.0, 6.9), pp(5.8, 2.9), pp(4.8, 1.0), pp(5.2, 2.3)]
    } else {
        [pp(10.6, 6.6), pp(9.8, 1.75), pp(9.2, 0.0), pp(9.4, 1.25)]
    };
    ops.push(add(Ellipsoid(at(sx * 2.8, 7.2, 12.6), v(1.6, 2.4, 3.0) * s, rot(-20.0, 0.0, 0.0)), 0.8));
    run(ops, [st, ho], [1.4 * s, 0.82 * s], 0.5);
    ops.push(add(Ellipsoid(ho + v(0.0, 0.25, 0.1) * s, v(0.8, 1.05, 0.95) * s, M3::ID), 0.2));
    run(ops, [ho, fh], [0.7 * s, 0.6 * s], 0.2);
    ops.push(add(Sphere(fh, 0.76 * s), 0.2));
    run(ops, [fh, pt], [0.66 * s, 0.62 * s], 0.2);
    if step {
        ops.push(raised_hoof(hh, (hh - fh).unit(), s));
    } else {
        ops.extend(hoof(hh, v(0.0, -1.0, 0.0), s));
    }
}

/// The surface from o along d, `off` above it, with the direction.
fn on_surface(f: &Field, o: V3, d: V3, off: f64, reach: f64) -> Option<(V3, V3)> {
    let d = d.unit();
    fur::first_hit(f, o, d, reach).map(|p| (p + d * off, d))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2079;
    let diam = 50.0;
    let (_, hhh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let (s, y0) = (S_, Y0);
    let ss = |q: V3| v(q[0] * s, y0 + q[1] * s, hhh + q[2] * s);
    let (mut ops, tail_root, neck) = whole_horse(cfg, hhh, 0.0, 55.0, 1.1, s, y0);
    // the kit appends its legs and dock last
    let mut legs = Vec::new();
    legs_and_dock(&mut legs, hhh, 0.0, s, y0);
    ops.truncate(ops.len() - legs.len());
    ops.push(add(Cone(ss(v(0.0, 10.4, 18.8)), tail_root, 1.0 * s, 0.75 * s), 0.4)); // dock
    // eight legs: on each side the inner fore is lifted and the inner hind steps; the outer ones stand
    for sx in [-1.0, 1.0] {
        fore_leg(&mut ops, ss, s, sx, -0.1, -0.5, Some(if sx < 0.0 { 1.0 } else { 0.45 }));
        fore_leg(&mut ops, ss, s, sx, 1.8, 2.5, None);
        hind_leg(&mut ops, ss, s, sx, -0.2, -0.3, true);
        hind_leg(&mut ops, ss, s, sx, 1.7, 2.6, false);
        ops.push(add(Ellipsoid(ss(v(sx * 3.1, -4.6, 14.2)), v(1.6, 2.4, 3.2) * s, rot(-20.0, 0.0, 0.0)), 1.0));
        ops.push(add(Ellipsoid(ss(v(sx * 3.2, 9.6, 14.6)), v(1.6, 2.8, 3.4) * s, rot(18.0, 0.0, 0.0)), 1.0));
    }
    let (lo, hi) = ops_bounds(&ops);
    // room behind for the flying tail
    let mut f = Field::new(lo - V3::splat(4.0), hi + v(4.0, 10.0, 4.0), cfg.vox(0.12));
    f.apply_ops(&ops);
    // head frame
    let a = 55.0_f64.to_radians();
    let poll = neck.poll;
    let muzzle = poll + v(0.0, -a.cos(), -a.sin()) * 8.8 * s;
    let fwd = (muzzle - poll).unit();
    let sd = v(1.0, 0.0, 0.0);
    let up = fwd.cross(sd).unit();
    let ll = (muzzle - poll).len();
    let pp = |t: f64, x: f64, z: f64| poll + fwd * ll * t + sd * x * s + up * z * s;
    // parted lips: a gape cut into the front of the muzzle, the incisors set in it facing forward
    let tn = (fwd + up * 0.85).unit(); // outward normal of the tooth row
    let mut tv = tn.cross(sd).unit();
    if tv[2] < 0.0 {
        tv = -tv;
    }
    let mm = M3([sd, tn, tv]);
    let hitm = fur::first_hit(&f, pp(0.88, 0.0, -0.55), tn, 5.0).ok_or("no muzzle")?;
    let mc = hitm - tn * 0.05;
    f.sub(Cuboid(mc + tn * 0.35, v(1.0, 0.7, 0.7), 0.25, mm), 0.12);
    // saddle cloth: an offset of the smoothed body inside a rectangle, with a rolled edge
    let (ya, yb, zc) = (y0 - 4.4 * s, y0 + 3.4 * s, hhh + 13.4 * s);
    let mut sm = Field { d: f.d.clone(), ..f };
    sm.blur(if cfg.draft { 1.0 } else { 2.5 });
    f.zip(&sm, |p, d, sm| {
        let region = (ya - p[1]).max(p[1] - yb).max(zc - p[2]);
        d.min((sm - cfg.pick(0.45, 0.6)).max(region))
    });
    let hz = hhh + 15.5 * s;
    let hit = |y: f64, th: f64| fur::first_hit(&f, v(0.0, y, hz), v(th.sin(), 0.0, th.cos()), 10.0);
    let th_end = 108.0_f64.to_radians();
    let along_y = |a: f64, b: f64, th: f64| linspace(a, b, 10).skip(1).map(move |y| (y, th));
    let round = linspace(-th_end, th_end, 25).map(|th| (ya + 0.2, th));
    let round = round.chain(along_y(ya + 0.2, yb - 0.2, th_end));
    let round = round.chain(linspace(th_end, -th_end, 25).skip(1).map(|th| (yb - 0.2, th)));
    let round = round.chain(along_y(yb - 0.2, ya + 0.2, -th_end));
    let edge = round.filter_map(|(y, th)| hit(y, th)).collect::<Vec<_>>();
    for (p, q) in edge.windows(2).map(|w| (w[0], w[1])) {
        if (q - p).len() < 3.0 {
            f.add(Cone(p, q, cfg.pick(0.4, 0.55), cfg.pick(0.4, 0.55)), 0.08);
        }
    }
    // girth round the barrel, over the cloth
    let gy = y0 - 1.6 * s;
    let around = |f: &Field, y: f64, a: f64, off: f64| on_surface(f, v(0.0, y, hz), v(a.sin(), 0.0, a.cos()), off, 12.0);
    let girth = linspace(0.0, 2.0 * PI, 44 + 1).take(44).filter_map(|a| around(&f, gy, a, 0.0)).collect::<Vec<_>>();
    biped::strap(cfg, &mut f, &girth, 1.3, 0.55, 0.08, true, 0, 0.28);
    // saddle: seat, raised pommel and cantle, side flaps
    let sy = y0 - 0.8 * s;
    let seat_z = fur::first_hit(&f, v(0.0, sy, hz), UP, 12.0).ok_or("no back")?[2];
    f.add(Ellipsoid(v(0.0, sy, seat_z + 0.15), v(2.5, 3.2, 0.95), M3::ID), 0.4);
    let pom = v(0.0, sy - 2.8, seat_z + 1.25);
    f.add(Ellipsoid(pom, v(1.35, 0.7, 1.35), rot(12.0, 0.0, 0.0)), 0.4);
    f.add(Sphere(pom + v(0.0, -0.15, 1.2), 0.65), 0.25); // pommel knob
    f.add(Ellipsoid(v(0.0, sy + 2.9, seat_z + 1.15), v(2.2, 0.75, 1.5), rot(-18.0, 0.0, 0.0)), 0.4); // cantle
    for sx in [-1.0, 1.0] {
        let flap = linspace(8.0, 78.0, 9).filter_map(|a| around(&f, sy, sx * a.to_radians(), 0.1)).collect::<Vec<_>>();
        biped::strap(cfg, &mut f, &flap, 3.0, 0.55, 0.08, false, 0, 0.28);
    }
    // stirrup leathers and D-ring stirrups
    for sx in [-1.0, 1.0] {
        let lea = linspace(40.0, 112.0, 10).filter_map(|a| around(&f, sy + 0.5, sx * a.to_radians(), 0.35));
        let mut lea = lea.collect::<Vec<_>>();
        let end = lea[lea.len() - 1].0 + v(sx * 0.15, 0.0, -2.2);
        lea.push((end, v(sx, 0.0, 0.0)));
        biped::strap(cfg, &mut f, &lea, 1.0, 0.55, 0.08, false, 0, 0.28);
        let c = end + v(sx * 0.2, 0.0, -1.0);
        f.add(Ring(c, v(1.0, 0.0, 0.0).unit(), 1.05, cfg.pick(0.38, 0.52)), 0.06);
        f.add(Cuboid(c + v(0.0, 0.0, -1.05), v(cfg.pick(0.45, 0.55), 1.0, 0.3), 0.15, M3::ID), 0.08); // tread
    }
    // bridle
    let round_head = |f: &Field, c: V3, a: f64| on_surface(f, c, sd * a.sin() + up * a.cos(), 0.05, 5.0);
    for (t, a0, a1, width, thick) in [(0.72, 0.0, 360.0, 0.85, 0.55), (0.2, -80.0, 80.0, 0.8, 0.5)] {
        // noseband, browband
        let c = pp(t, 0.0, 0.0);
        let band = linspace(a0, a1, 24).filter_map(|a| round_head(&f, c, f64::to_radians(a))).collect::<Vec<_>>();
        biped::strap(cfg, &mut f, &band, width, thick, 0.08, false, 0, 0.28);
    }
    let mut bits = [V3::default(); 2];
    for (bit, sx) in bits.iter_mut().zip([-1.0, 1.0]) {
        let mut cheek = Vec::new();
        for t in linspace(0.0, 1.0, 12) {
            // headstall: from behind the ears down the cheek to the bit
            let tt = 0.04 + 0.82 * t;
            let a = (sx * (18.0 + 92.0 * (t * 1.6).min(1.0))).to_radians();
            let p = round_head(&f, pp(tt, 0.0, -0.35 * t), a);
            if let Some(p) = p {
                cheek.push(p);
            }
        }
        biped::strap(cfg, &mut f, &cheek, 0.8, 0.5, 0.08, false, 0, 0.28);
        let c = pp(0.04, 0.0, 0.0);
        let crown = linspace(0.0, sx * 20.0, 4).filter_map(|a| round_head(&f, c, a.to_radians())).collect::<Vec<_>>();
        biped::strap(cfg, &mut f, &crown, 0.8, 0.5, 0.08, false, 0, 0.28);
        let bp = cheek[cheek.len() - 1].0 + sd * sx * 0.15;
        *bit = bp;
        f.add(Ring(bp, sd.unit(), 0.6, cfg.pick(0.3, 0.5)), 0.05); // bit ring
    }
    // reins from the bit back along the neck to the pommel
    for (a, sx) in bits.into_iter().zip([-1.0, 1.0]) {
        let b = pom + v(sx * 0.8, -0.2, 0.3);
        let ctrl = [a, a + v(sx * 0.7, 4.0, -3.6), b + v(sx * 3.0, -4.0, -3.0), b];
        let mut pts = Vec::new();
        for (i, t) in linspace(0.0, 1.0, 26).enumerate() {
            let mut p = cubic(&ctrl, t);
            let o = v(0.0, p[1], p[2]);
            if 0 < i && i < 25 && f.sample(o) < 0.0 {
                // lie on the neck
                if let Some(q) = fur::first_hit(&f, o, v(sx, 0.0, 0.0), 8.0).filter(|q| q[0].abs() + 0.2 > p[0].abs() * 0.5) {
                    p = q + v(sx * 0.2, 0.0, 0.0);
                }
            }
            pts.push(p);
        }
        for (p, q) in pts.windows(2).map(|w| (w[0], w[1])) {
            f.add(Cone(p, q, cfg.pick(0.36, 0.52), cfg.pick(0.36, 0.52)), 0.06);
        }
    }
    // mane streaming back, forelock
    let crest = neck.crest;
    for (i, c) in crest[1..].iter().copied().enumerate() {
        let t = i as f64 / (crest.len() as f64 - 2.0);
        for [sx, lift] in [[-0.55, 0.0], [0.55, 0.0], [0.0, 0.8]] {
            let a = c + v(sx, 0.1, 0.1);
            let ctrl = [
                a,
                a + v(sx * 1.0, 1.6, 1.0 + lift * 0.5),
                a + v(sx * 1.7, 2.8, -0.1 + lift),
                a + v(sx * 2.0 + rng.uniform(-0.3, 0.3), 4.2 + rng.uniform(-0.4, 0.5), 0.2 + lift * 0.6 - 1.0 * t),
            ];
            let lp = linspace(0.0, 1.0, 8).map(|u| cubic(&ctrl, u)).collect::<Vec<_>>();
            for j in 0..7 {
                let r0 = 0.72 - 0.065 * j as f64;
                f.add(Cone(lp[j], lp[j + 1], r0.max(cfg.r_feature(0.34)), (r0 - 0.065).max(cfg.r_feature(0.3))), 0.2);
            }
        }
    }
    let fl = poll + up * 1.1 * s;
    f.add(Cone(fl, fl + fwd * 1.8 + up * 0.1 + sd * 0.4, 0.65, cfg.r_feature(0.34)), 0.2);
    // tail flying
    let tr = tail_root;
    for [a, rise, ey, ez] in [
        [-2.4, 0.8, 7.0, -4.6],
        [-1.6, 2.4, 8.2, -1.6],
        [-0.8, 1.4, 7.8, -5.4],
        [0.0, 3.0, 8.6, 0.4],
        [0.8, 1.6, 7.4, -6.4],
        [1.6, 2.6, 8.2, -2.8],
        [2.4, 1.0, 6.8, -3.8],
    ] {
        let ctrl = [tr, tr + v(a * 0.2, 2.8, 1.8), tr + v(a * 0.6, 5.6, rise), tr + v(a, ey, ez)];
        let lp = linspace(0.0, 1.0, 13).map(|u| cubic(&ctrl, u)).collect::<Vec<_>>();
        for i in 0..12 {
            let r0 = 1.0 - 0.06 * i as f64;
            f.add(Cone(lp[i], lp[i + 1], r0.max(cfg.r_feature(0.34)), (r0 - 0.06).max(cfg.r_feature(0.3))), 0.4);
        }
    }
    f.floor(hhh - 0.6);
    f.within(r_top - 0.3);
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    let head_top = m_fig.bounding_box().map_or(0.0, |b| b.max()[2]) - hhh;
    // the teeth, on a fine grid of their own so the runes resolve
    let half = v(0.88, 0.6, 0.62);
    let tc = mc - tn * half[1];
    let mut tf = Field::new(tc - V3::splat(1.8), tc + V3::splat(1.8), cfg.vox(0.05));
    tf.add(Cuboid(tc, half, 0.18, mm), 0.0);
    let face = tc + tn * half[1];
    tf.sub(Cuboid(face, v(half[0] + 0.1, 0.18, 0.055), 0.0, mm), 0.02); // the bite between the rows
    let w = cfg.pick(0.08, 0.1);
    for [x0, z0, x1, z1] in [
        [-0.58, 0.48, -0.58, 0.14],
        [-0.58, 0.4, -0.36, 0.25],
        [-0.1, 0.48, -0.1, 0.14],
        [0.32, 0.48, 0.32, 0.14],
        [0.32, 0.48, 0.56, 0.32],
        [-0.34, -0.15, -0.34, -0.48],
        [0.1, -0.15, 0.1, -0.48],
        [-0.04, -0.23, 0.25, -0.39],
        [0.55, -0.15, 0.55, -0.48],
    ] {
        tf.sub(Cone(face + sd * x0 + tv * z0, face + sd * x1 + tv * z1, w, w), 0.0);
    }
    let teeth = tf.to_solid()?;
    // ground: grass tufts and stones
    let mut gops = Vec::new();
    for [x, y, rx, ry, rz] in [[-15.0, -8.0, 2.4, 2.0, 1.6], [15.5, 3.0, 1.8, 1.5, 1.2], [-12.0, 14.0, 1.6, 1.4, 1.1]] {
        let nn = Noise3::new(1.5, f64::abs(x * 7.0 + y) as u64 + 3);
        gops.push(add(Displace(Ellipsoid(v(x, y, hhh - 0.3), v(rx, ry, rz), M3::ID), move |p: V3| 0.45 * nn.at(p), 0.6), 0.2));
    }
    for [x, y] in [
        [-12.5, -14.0],
        [13.0, -13.0],
        [17.0, -4.0],
        [-17.5, 2.0],
        [14.0, 14.0],
        [-8.0, 18.0],
        [6.0, -19.0],
        [-3.0, -19.5],
        [-14.0, -4.5],
    ] {
        for k in 0..9 {
            // a tuft of fine curving blades, all bent by the same wind
            let a = 2.0 * PI * k as f64 / 9.0 + rng.uniform(-0.3, 0.3);
            let d = v(a.cos(), a.sin(), 0.0);
            let p = v(x, y, hhh - 0.2) + d * (if k % 3 > 0 { 0.7 } else { 0.2 });
            let hh = rng.uniform(1.4, 2.6) * (if k % 3 == 0 { 1.25 } else { 1.0 });
            let mid = p + d * 0.2 + v(0.0, 0.15, hh * 0.65);
            let tip = p + d * 0.55 + v(0.0, 0.9, hh);
            gops.push(add(Cone(p, mid, 0.4, cfg.pick(0.31, 0.5)), 0.12));
            gops.push(add(Cone(mid, tip, cfg.pick(0.31, 0.5), cfg.r_feature(0.12)), 0.03));
        }
    }
    let mut gr = Field::from_ops(&gops, cfg.vox(0.11), 0.8);
    gr.floor(hhh - 0.7);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&gr.to_solid()?).union(&m_fig).union(&teeth), &[("head_top", head_top)])
}

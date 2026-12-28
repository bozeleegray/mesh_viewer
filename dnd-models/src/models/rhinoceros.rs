//! Rhinoceros, Large, 50 mm base: the great armoured grazer of the savanna, short-sighted and
//! short-tempered, that answers a threat by charging it. It is in mid-charge at a heavy trot, its head
//! dropped low so the long front horn points forward at whatever it is running down, its tail up.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, rot, v};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Sphere, Tube, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const SCALE: f64 = 1.8;
/// Distance of p from the line through the points q.
fn off_line(q: &[V3], p: V3) -> f64 {
    let d = |a: V3, b: V3| {
        let ab = b - a;
        (p - a - ab * ((p - a).dot(ab) / ab.dot(ab)).clamp(0.0, 1.0)).len()
    };
    q.windows(2).map(|w| d(w[0], w[1])).fold(9.0, f64::min)
}

/// Local-to-world rotation with columns (side, up, along w).
fn turned(w: V3, up: V3) -> M3 {
    let (u, vv, ww) = frame(w, up);
    M3([u, vv, ww])
}

/// Long, low rhino head from the occiput q along fwd (pitched down). Returns the horn tip and the
/// detail points used later (eyes, horns) as a dict.
fn head(cfg: &Cfg, f: &mut Field, q: V3, fwd: V3) -> [Vec<V3>; 2] {
    let mm = turned(fwd, v(0.0, 0.0, 1.0)); // columns: side, up, forward
    let (side, up) = (mm.0[0], mm.0[1]);
    let pp = |x: f64, y: f64, z: f64| q + side * x + up * y + fwd * z;
    f.add(Ellipsoid(pp(0.0, 0.25, 0.7), v(1.55, 1.55, 1.45), mm), 0.6); // cranium
    f.add(Ellipsoid(pp(0.0, 0.05, 2.5), v(1.3, 1.35, 1.9), mm), 0.6); // face
    f.add(Ellipsoid(pp(0.0, -0.25, 4.1), v(1.1, 1.1, 1.2), mm), 0.5); // muzzle
    f.add(Ellipsoid(pp(0.0, -1.05, 2.6), v(1.12, 0.75, 2.0), mm), 0.5); // lower jaw
    f.add(Ellipsoid(pp(0.0, -0.85, 4.55), v(0.78, 0.6, 0.7), mm), 0.35); // lower lip
    // hooked, pointed upper lip over the lower one
    f.add(Cone(pp(0.0, -0.35, 4.6), pp(0.0, -0.95, 5.35), 0.62, cfg.r_feature(0.22)), 0.25);
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(pp(sx * 1.05, -0.55, 1.7), v(0.55, 0.85, 1.1), mm), 0.6); // cheek / jaw muscle
        f.add(Ellipsoid(pp(sx * 0.95, 0.75, 1.7), v(0.42, 0.32, 0.6), mm), 0.3); // heavy brow
        f.sub(Ellipsoid(pp(sx * 1.25, 0.35, 1.85), v(0.28, 0.3, 0.38), mm), 0.08); // socket
        f.add(Sphere(pp(sx * 1.05, 0.33, 1.85), 0.24), 0.03); // small eye, deep set
        f.sub(Ellipsoid(pp(sx * 0.62, -0.05, 4.95), v(0.2, 0.3, 0.26), mm * rot(0.0, sx * 25.0, 0.0)), 0.05); // nostril
        f.sub(Cone(pp(sx * 0.78, -0.85, 4.6), pp(sx * 1.08, -0.95, 2.6), 0.09, 0.09), 0.05); // mouth line
        // ear: a long oval, leaf-shaped shell on a short stalk, rolled into a cup that opens forward and out;
        // thin-walled, with its pointed tip turned up
        let e0 = pp(sx * 0.95, 1.25, -0.1);
        let e1 = pp(sx * 1.45, 2.05, -0.35);
        let ax = (e1 - e0).unit();
        let op = (fwd * 0.8 + side * sx * 0.5).unit();
        let op = (op - ax * op.dot(ax)).unit();
        let re = turned(ax, op); // columns: x, op, ax
        f.add(Ellipsoid(e0, v(0.45, 0.42, 0.45), mm), 0.3);
        f.add(Cone(e0, e1, 0.36, 0.42), 0.2); // stalk
        let ec = e1 + ax * 0.55;
        f.add(Ellipsoid(ec, v(0.6, 0.42, 0.95), re), 0.15); // the shell
        f.add(Cone(ec + ax * 0.6, ec + ax * 1.15 - op * 0.1, 0.34, cfg.r_feature(0.12)), 0.2); // pointed tip
        f.sub(Ellipsoid(ec + op * 0.3 + ax * 0.15, v(0.42, 0.3, 0.85), re), 0.08); // the cup, open to the front
    }
    // horns: the long front horn sweeps up and forward off the nose, the short rear horn behind it
    let tr = cfg.pick(0.16, 0.26);
    let fh = spline(&[pp(0.0, 0.7, 4.0), pp(0.0, 1.9, 4.25), pp(0.0, 3.1, 4.0), pp(0.0, 4.05, 3.4)], 5);
    let nf = fh.len();
    f.add(Ellipsoid(pp(0.0, 0.75, 3.95), v(0.82, 0.45, 0.95), mm), 0.3); // horn boss on the nose
    f.add(
        Tube::new(
            &fh,
            &(0..nf)
                .map(|i| 0.8 * (1.0 - i as f64 / (nf as f64 - 1.0)).powf(0.85) + tr * (i as f64 / (nf as f64 - 1.0)))
                .collect::<Vec<_>>(),
            false,
        ),
        0.2,
    );
    let rh = spline(&[pp(0.0, 0.85, 2.25), pp(0.0, 1.65, 2.25), pp(0.0, 2.2, 1.95)], 4);
    let nr = rh.len();
    f.add(Ellipsoid(pp(0.0, 0.9, 2.2), v(0.65, 0.35, 0.7), mm), 0.3);
    f.add(
        Tube::new(
            &rh,
            &(0..nr)
                .map(|i| 0.62 * (1.0 - i as f64 / (nr as f64 - 1.0)).powf(0.8) + tr * (i as f64 / (nr as f64 - 1.0)))
                .collect::<Vec<_>>(),
            false,
        ),
        0.15,
    );
    [fh, rh]
}

/// Columnar leg through joints J (top, elbow/stifle, carpus/hock, foot centre) with radii r, a muscle
/// belly at the top, a round foot pad with three broad nails at the front.
fn leg(f: &mut Field, jt: [V3; 4], r: [f64; 4], toe_dir: V3, (c, rad, rr): (V3, V3, M3)) {
    f.add(Ellipsoid(c, rad, rr), 0.9);
    f.add(Tube::new(&jt, &r, false), 0.45);
    f.add(Sphere(jt[1], r[1] * 1.08), 0.4); // elbow / stifle
    f.add(Sphere(jt[2], r[2] * 1.12), 0.35); // knee / hock: thick, wrinkled
    let foot = jt[3];
    let toe_dir = toe_dir.unit();
    let sd = v(-toe_dir[1], toe_dir[0], 0.0);
    f.add(Ellipsoid(foot + v(0.0, 0.0, -0.1), v(r[3] * 1.15, r[3] * 1.15, 0.6), turned(toe_dir, v(0.0, 0.0, 1.0))), 0.35);
    for a in [-0.75, 0.0, 0.75] {
        // three broad nails round the front of the foot
        let d = (toe_dir + sd * a).unit();
        let p = foot + d * r[3] * 1.05 + v(0.0, 0.0, -0.32);
        f.add(Ellipsoid(p, v(0.42, 0.3, 0.34), turned(d, v(0.0, 0.0, 1.0))), 0.12);
    }
}

/// A small oxpecker perched on the back: plump body, round head, stout beak, tail laid down the back.
fn bird(cfg: &Cfg, f: &mut Field, c: V3, yaw: f64, s: f64) {
    let d = v(yaw.to_radians().sin(), -yaw.to_radians().cos(), 0.0) * s;
    let sd = v(-d[1], d[0], 0.0);
    let up = v(0.0, 0.0, s);
    let rr = turned(d, v(0.0, 0.0, 1.0));
    f.add(Ellipsoid(c + up * 0.25, v(0.38, 0.4, 0.62) * s, rr * rot(-15.0, 0.0, 0.0)), 0.12); // body
    let hc = c + d * 0.55 + up * 0.7;
    f.add(Sphere(hc, 0.27 * s), 0.2); // head
    f.add(Cone(hc + d * 0.2, hc + d * 0.62 - up * 0.06, cfg.pick(0.13, 0.2) * s, cfg.r_feature(0.06)), 0.04); // beak
    f.add(Ellipsoid(c - d * 0.75 + up * 0.05, v(cfg.pick(0.22, 0.3) * s, cfg.pick(0.14, 0.25), 0.5 * s), rr), 0.08); // tail
    for sx in [-1.0, 1.0] {
        // folded wings
        f.add(Ellipsoid(c + sd * sx * 0.27 + up * 0.28 - d * 0.25, v(0.1, 0.26, 0.62) * s, rr * rot(-10.0, 0.0, 0.0)), 0.12);
        f.sub(Sphere(hc + sd * sx * 0.27 + d * 0.06 + up * 0.06, 0.07 * s), 0.02); // eye
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2203;
    let (_, hh, _) = base_dims(25.0);
    let (_, h50, r_top50) = base_dims(50.0);
    let h = cfg.vox(0.064);
    let zz = |z: f64| hh + z;
    let lim = r_top50 / SCALE;
    let mut f = Field::new(v(-lim, -lim, hh - 0.5), v(lim, lim, zz(12.8)), h);
    // body: barrel, forequarters, hump, rump, neck
    f.add(Ellipsoid(v(0.0, 1.2, zz(7.2)), v(3.55, 6.4, 3.35), M3::ID), 0.0); // barrel
    f.add(Ellipsoid(v(0.0, -3.4, zz(7.5)), v(3.4, 3.2, 3.55), M3::ID), 1.2); // forequarters
    f.add(Ellipsoid(v(0.0, -4.2, zz(9.7)), v(1.9, 2.4, 1.5), rot(-10.0, 0.0, 0.0)), 1.0); // low shoulder hump
    f.add(Ellipsoid(v(0.0, 6.0, zz(7.7)), v(3.15, 3.0, 3.25), M3::ID), 1.1); // rump
    f.add(Ellipsoid(v(0.0, 6.8, zz(9.0)), v(2.4, 2.2, 1.9), M3::ID), 1.0); // rise of the croup
    f.add(Ellipsoid(v(0.0, -1.0, zz(4.6)), v(2.6, 3.4, 1.4), M3::ID), 1.2); // belly, slung low
    f.add(Ellipsoid(v(0.0, -6.6, zz(6.9)), v(2.55, 2.4, 2.6), rot(30.0, 0.0, 0.0)), 1.0); // neck, dropping to the head
    f.add(Ellipsoid(v(0.0, -6.0, zz(4.9)), v(1.7, 1.8, 1.4), M3::ID), 1.0); // dewlap under the neck
    // head: low for the charge
    let fwd = v(0.03, -1.0, -0.62).unit();
    let horns = head(cfg, &mut f, v(0.0, -7.9, zz(7.3)), fwd);
    // legs at a trot
    let legs = [
        (
            [v(2.35, -3.6, zz(6.4)), v(2.55, -4.5, zz(4.0)), v(2.45, -5.7, zz(1.8)), v(2.4, -6.0, zz(0.55))],
            [1.55, 1.2, 1.0, 1.0],
            v(0.05, -1.0, 0.0),
            (v(2.5, -3.6, zz(5.8)), v(1.35, 1.9, 2.3), rot(-12.0, 0.0, 0.0)),
        ),
        (
            [v(-2.35, -3.3, zz(6.4)), v(-2.55, -2.9, zz(4.0)), v(-2.45, -1.9, zz(1.85)), v(-2.4, -1.5, zz(0.55))],
            [1.55, 1.2, 1.0, 1.0],
            v(-0.05, -1.0, 0.0),
            (v(-2.5, -3.3, zz(5.8)), v(1.35, 1.9, 2.3), rot(10.0, 0.0, 0.0)),
        ),
        (
            [v(-2.3, 6.0, zz(7.0)), v(-2.6, 4.4, zz(4.4)), v(-2.45, 6.1, zz(2.3)), v(-2.4, 5.1, zz(0.55))],
            [1.7, 1.25, 1.0, 1.0],
            v(-0.05, -1.0, 0.0),
            (v(-2.4, 5.6, zz(6.0)), v(1.45, 2.2, 2.4), rot(-20.0, 0.0, 0.0)),
        ),
        (
            [v(2.3, 6.0, zz(7.0)), v(2.6, 5.0, zz(4.3)), v(2.45, 7.7, zz(2.4)), v(2.4, 8.1, zz(0.55))],
            [1.7, 1.25, 1.0, 1.0],
            v(0.05, -1.0, 0.0),
            (v(2.4, 6.0, zz(6.0)), v(1.45, 2.2, 2.4), rot(15.0, 0.0, 0.0)),
        ),
    ];
    for (jt, r, toe, mus) in legs {
        leg(&mut f, jt, r, toe, mus);
    }
    // tail: raised, curling down, flat tassel
    let tq = spline(&[v(0.0, 8.7, zz(9.0)), v(0.1, 9.7, zz(9.6)), v(0.25, 10.6, zz(9.7)), v(0.4, 11.3, zz(9.2))], 5);
    let nt = tq.len();
    let (tr0, tr1) = (0.55, cfg.pick(0.3, 0.42));
    f.add(Tube::new(&tq, &(0..nt).map(|i| tr0 + (tr1 - tr0) * i as f64 / (nt as f64 - 1.0)).collect::<Vec<_>>(), false), 0.35);
    let tt = tq[tq.len() - 1];
    let td = (tq[tq.len() - 1] - tq[tq.len() - 3]).unit();
    // tassel, in line with the tail
    f.add(Ellipsoid(tt + td * 0.45, v(cfg.pick(0.22, 0.34), 0.36, 0.6), turned(td, UP)), 0.12);
    if !cfg.fdm {
        for o in [-0.15, 0.15] {
            f.sub(Cone(tt + v(0.3, o, -0.3), tt + v(0.3, o, -1.1), 0.06, 0.06), 0.02);
            f.sub(Cone(tt + v(-0.3, o, -0.3), tt + v(-0.3, o, -1.1), 0.06, 0.06), 0.02);
        }
    }
    // hide: plate folds, pebbled and cracked skin, wrinkles
    let (sn, fine) = (Noise3::new(0.32, seed), Noise3::new(0.16, seed + 5));
    let (cn, cn2) = (Noise3::new(0.5, seed + 3), Noise3::new(0.28, seed + 7));
    f.ripple(0.3, |p| {
        let V3([x, y, z]) = p;
        let zr = z - hh;
        let within = |on: bool, d: f64| if on { d } else { 0.0 };
        // thick hide is smooth at a distance: a faint fine grain, a network of shallow creases (the zero sets of two
        // noises, the finer one fainter), and no large lumps
        let pebble = 0.012 * fine.at(p) + 0.008 * sn.at(p);
        // lengthwise fibrous grooves on the horns
        if horns.iter().any(|q| off_line(q, p) < 0.9) {
            return 0.25 * pebble + cfg.pick(0.03, 0.0) * (x * 16.0).cos();
        }
        let mut tex = 0.0;
        // folds: (y at the back, shift of the fold per mm of height, depth); the fold curves forward low down
        for (y0, lean, dep) in [(-1.6, 0.32, 0.17), (3.6, -0.3, 0.15), (-5.4, 0.15, 0.12), (-6.9, 0.2, 0.1)] {
            let u = y - (y0 + lean * (zr - 8.0) + 0.04 * (zr - 8.0).powi(2));
            // groove, lip in front of it; neck folds stay on the neck
            let fold = dep * (-(u / 0.2).powi(2)).exp() - dep * 0.55 * (-((u + 0.38) / 0.28).powi(2)).exp();
            tex += within(if y0 > -5.0 { zr > 3.4 } else { y < -4.5 && y > -8.2 }, fold);
        }
        let crack = 0.03 * (-(cn.at(p) / 0.07).powi(2)).exp() + 0.018 * (-(cn2.at(p) / 0.06).powi(2)).exp();
        // sagging skin: long, shallow, roughly horizontal creases low on the flanks and belly, where the hide hangs
        let sag = 0.03 * (zr * 5.0 + 1.5 * sn.at(v(x * 0.5, y * 0.5, z))).sin().clamp(0.0, 1.0).powi(3);
        tex += pebble + within(zr > 2.6, crack + within(zr > 3.4 && zr < 6.0, sag));
        // ring wrinkles round the legs (below the body) and the neck
        if zr < 4.0 {
            let wr = (z * 7.0 + 2.0 * sn.at(p) + 0.35 * x).sin().clamp(0.0, 1.0).powi(3);
            tex += 0.035 * wr * (0.6 + cn.at(v(x * 1.7, y * 1.7, z))).clamp(0.0, 1.0) + crack * 0.6;
        }
        tex + within(y < -5.0 && y > -8.0 && zr > 4.0, 0.04 * (y * 8.0 + z * 2.0).sin().clamp(0.0, 1.0).powi(2))
    });
    // oxpecker on the shoulders (after the hide)
    bird(cfg, &mut f, v(0.6, -3.3, zz(10.75)), -25.0, 1.45);
    // clip, mesh, scale onto the 50 mm base
    f.floor(hh - 0.5);
    f.within(lim - 0.2);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let top = f.surface_point(v(0.0, -4.2, zz(9.0)), v(0.0, 0.0, 1.0), 40.0);
    let m = f.to_solid()?;
    let m = largest(m);
    let m = m.translate(0.0, 0.0, -hh).scale(SCALE, SCALE, SCALE).translate(0.0, 0.0, h50);
    let tip_z = horns[0].last().unwrap()[2];
    let head_top = (tip_z.max(top.map_or(zz(11.0), |top| top[2])) - hh) * SCALE;
    // ground: dry grass, clods, broken spear, stones
    let mut rng = Rng::new(seed);
    let mut gops = Vec::new();
    let bl = cfg.pick(0.19, 0.32);
    let tipr = (cfg.min_feature() / 2.0 / SCALE).max(0.08); // true-scale minimum at the tip
    for (cx, cy, n) in [(-8.6, -6.4, 16), (9.2, 1.0, 15), (-9.6, 4.6, 13), (6.6, -9.4, 13), (-3.6, 11.4, 12)] {
        let c = v(cx, cy, hh + 0.1);
        gops.push(add(Ellipsoid(c, v(0.65, 0.65, 0.25), M3::ID), 0.15)); // tuft root
        for j in 0..n {
            let a = 2.0 * PI * j as f64 / n as f64 + rng.uniform(-0.3, 0.3);
            let ln = rng.uniform(2.0, 3.4);
            let lean = rng.uniform(0.35, 0.75);
            let d = v(a.cos() * lean, a.sin() * lean, 1.0);
            let p0 = c + v(a.cos() * 0.3, a.sin() * 0.3, 0.1);
            let p1 = p0 + d.unit() * ln * 0.55;
            let p2 = p1 + (d + v(a.cos(), a.sin(), -0.4) * 0.6).unit() * ln * 0.45;
            // dry grass blade, drooping to a fine tip
            gops.push(add(Tube::new(&[p0, p1, p2], &[bl + 0.04, (bl * 0.85).max(tipr), tipr], false), 0.03));
        }
    }
    for _ in 0..10 {
        // clods behind the pushing hind foot
        let (a, r) = (rng.uniform(-0.8, 0.8), rng.uniform(1.4, 3.6));
        let (cx, cy) = (2.4 + r * a.sin(), 8.3 + r * a.cos() * 0.8);
        if cx.hypot(cy) > lim - 1.0 {
            continue;
        }
        let rad = v(rng.uniform(0.35, 0.65), rng.uniform(0.35, 0.65), rng.uniform(0.25, 0.4));
        gops.push(add(Ellipsoid(v(cx, cy, hh + 0.12), rad, rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.12));
    }
    // broken hunting spear trampled in its path: a snapped shaft with a leaf blade, and the splintered butt
    let (s0, s1) = (v(-5.6, -10.6, hh + 0.3), v(-0.6, -9.2, hh + 0.3));
    let sr = cfg.pick(0.24, 0.32);
    gops.push(add(Cone(s0, s1, sr, sr), 0.06));
    let sd = (s0 - s1).unit();
    let nrm = v(-sd[1], sd[0], 0.0);
    // leaf blade, lying flat
    gops.push(add(
        Ellipsoid(s0 + sd * 0.8 + v(0.0, 0.0, 0.05), v(cfg.pick(0.16, 0.26), 1.05, 0.5), M3([v(0.0, 0.0, 1.0), sd, nrm])),
        0.04,
    ));
    gops.push(add(Cone(s0 + sd * 0.1, s0 - sd * 0.2, sr + 0.08, sr + 0.08), 0.04)); // binding at the socket
    for j in 0..3 {
        // splinters at the break
        let dj = (-sd + nrm * (j as f64 - 1.0) * 0.35).unit();
        gops.push(add(Cone(s1, s1 + dj * 0.55 + v(0.0, 0.0, 0.05), sr * 0.7, cfg.r_feature(0.07)), 0.03));
    }
    let (b0, b1) = (v(3.4, -11.4, hh + 0.3), v(5.6, -10.4, hh + 0.3));
    gops.push(add(Cone(b0, b1, sr, sr), 0.06));
    for (x, y, r) in [(10.6, -4.2, 0.7), (-11.2, -1.4, 0.6), (5.2, 10.6, 0.55), (-6.8, 9.6, 0.5), (11.0, 5.6, 0.45)] {
        gops.push(add(Ellipsoid(v(x, y, hh + 0.2), v(r, r * 0.8, r * 0.6), rot(0.0, 0.0, x * 17.0)), 0.2));
    }
    let mut gf = Field::new(v(-lim, -lim, hh - 0.5), v(lim, lim, hh + 3.2), h);
    gf.apply_ops(&gops);
    gf.floor(hh - 0.45);
    gf.within(lim - 0.3);
    gf.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let ground = gf.to_solid()?.translate(0.0, 0.0, -hh).scale(SCALE, SCALE, SCALE).translate(0.0, 0.0, h50);
    let base = textured_base(50.0, Style::Earth, seed, cfg)?;
    figure(base.union(&m).union(&ground), &[("head_top", head_top)])
}

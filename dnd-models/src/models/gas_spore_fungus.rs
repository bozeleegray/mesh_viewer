//! Gas Spore Fungus (#1055, #2072), Large plant, 50 mm base, no SRD stat block: a drifting puffball that passes for a
//! beholder, swollen to bursting. A goblin on a toadstool, a finger in one ear, pushes a spear into the bag; every false
//! eye stares at the point. A second goblin has taken cover under a cooking pot.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::figure::grip_ops;
use crate::kits::fungus::{bracket, cap, cavern, rough, toadstool};
use crate::kits::goblin::{self, Mood};
use crate::kits::limbs::{limb, limb_swell, FlatCone};
use crate::kits::parts::stalagmite;
use crate::kits::person;
use crate::kits::prims::Stone;
use crate::kits::sculpt::*;
use crate::kits::skeleton::{arm_ops, ribcage_ops, shoulder};
use crate::noise::{hide, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, smin, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 50.0;
/// Top of the base.
const H: f64 = 3.6;
/// Middle and radius of the gas bag.
const C: V3 = v(5.0, 3.6, H + 29.0);
const R: f64 = 11.8;
/// Where the spear pushes the skin in, seen from the middle of the bag, and how deep.
const PRICK: (f64, f64) = (-56.0, -16.0);
const DENT: f64 = 2.3;
/// The way the false eye looks out of the bag, and the middle of the false mouth.
const EYE: (f64, f64) = (7.0, 11.0);
const MOUTH: (f64, f64) = (7.0, -38.0);
/// Where the mycelium comes out of the floor.
const ROOT: V3 = v(9.0, 8.0, H + 0.6);

fn a(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Direction at an azimuth from the front (positive toward its left) and an elevation, degrees.
fn ray((az, el): (f64, f64)) -> V3 {
    let (a, e) = (az.to_radians(), el.to_radians());
    v(a.sin() * e.cos(), -a.cos() * e.cos(), e.sin())
}

/// Frame whose -Y points along dir and whose Z leans toward up.
fn facing(dir: V3, up: V3) -> M3 {
    let y = dir.unit() * -1.0;
    let z = up.perp(y).unit();
    M3([y.cross(z), y, z])
}

/// The point of the spear.
fn point() -> V3 {
    C + ray(PRICK) * (R - DENT + 0.35)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    assert_eq!(h, H);
    let mut o = vec![cavern(H, r_top, 2072)];
    floor(cfg, &mut o);
    remains(cfg, &mut o);
    mycelium(&mut o);
    let skin = Skin(Field::from_ops(&[bag(cfg)], 0.4, 1.0));
    o.push(bag(cfg));
    growths(cfg, &skin, &mut o);
    false_face(cfg, &skin, &mut o);
    stalks(cfg, &skin, &mut o);
    tendrils(cfg, &skin, &mut o);
    pricker(cfg, &mut o);
    coward(cfg, &mut o);
    Ok(finish(cfg, DIAM, 0.17, cfg.pick(0.04, 0.09), &o)?.into())
}

// ---------------------------------------------------------------- the gas bag
/// Surface of the bag, to plant things on.
struct Skin(Field);

impl Skin {
    fn at(&self, dir: V3) -> (V3, V3) {
        on(&self.0, C, dir, 30.0).unwrap_or((C + dir * R, dir))
    }
}

/// A blown-up puffball: its crown cracked into plates, lobes and gills drawn down to the root, the skin dented round the
/// spear and creased toward it.
fn bag(cfg: &Cfg) -> Op {
    let (big, mid, fine) = (Noise3::new(7.0, 2072), Noise3::new(1.7, 2073), Noise3::new(0.6, 2074));
    let (plates, scurf) = (hide(cfg.pick(2.5, 2.9), 2075), hide(1.05, 2076));
    let (prick, eye) = (ray(PRICK), ray(EYE));
    let e1 = prick.cross(UP).unit();
    let e2 = prick.cross(e1);
    let fdm = cfg.fdm;
    let f = move |p: V3| {
        let q = p - C;
        let r = q.len().max(1e-6);
        let d = q / r;
        let az = q[0].atan2(-q[1]);
        // seen from the root: 0 on the crown, 1 at the bottom
        let low = step(-0.35, -0.85, d[2]);
        let crown = step(-0.3, 0.45, d[2] + 0.12 * big.at(p)) * step(0.80, 0.70, d.dot(eye));
        let mut w = R * (1.0 + 0.03 * d[2]) + 0.45 * big.at(p) + 0.07 * mid.at(p);
        w += 0.28 * (9.0 * az + 0.6 * mid.at(p)).cos() * step(0.75, 0.1, d[2].abs()) * (1.0 - crown); // lobes
        w += low * cfg_gill(fdm) * (if fdm { 22.0 } else { 34.0 } * az).cos();
        // the dent, a swollen ring round it, creases running into it
        let t = d.dot(prick).clamp(-1.0, 1.0).acos();
        let phi = q.dot(e1).atan2(q.dot(e2));
        w += -DENT * (-(t / 0.16).powi(2)).exp() + 0.55 * (-((t - 0.40) / 0.13).powi(2)).exp();
        w += 0.24 * (11.0 * phi + 0.7 * mid.at(p)).cos() * bump(t - 0.30, 0.24);
        let calm = step(0.35, 0.62, t);
        w -= calm * crown * (if fdm { 0.26 } else { 0.30 }) * plates(p);
        if !fdm {
            w -= calm * (1.0 - crown) * (1.0 - low) * 0.055 * scurf(p) - 0.03 * fine.at(p);
        }
        // drawn out into the root
        let k = q - v(0.18, 0.12, -1.0) * (-q[2]).max(0.0);
        let neck = k[0].hypot(k[1]) - (1.9 + 0.06 * (q[2] + 20.0).clamp(0.0, 14.0).powf(1.6));
        let neck = neck.max(q[2] + 6.0).max(-15.0 - q[2]);
        0.9 * smin(r - w, 0.85 * neck, 2.6)
    };
    let e = V3::splat(14.0);
    add(Func(f, C - e - UP * 2.0, C + e), 0.0)
}

fn cfg_gill(fdm: bool) -> f64 {
    if fdm { 0.26 } else { 0.22 }
}

/// Vents, shelves of bracket fungus and small toadstools.
fn growths(cfg: &Cfg, skin: &Skin, o: &mut Vec<Op>) {
    for (at, s) in [((70.0, -2.0), 1.25), ((122.0, 18.0), 1.5), ((-122.0, 12.0), 1.35), ((172.0, -8.0), 1.45), ((-96.0, 30.0), 1.0), ((-160.0, 34.0), 1.1)] {
        let d = ray(at);
        let (p, n) = skin.at(d);
        let n = (n + d).unit();
        o.push(add(Cone(p - n * 0.9, p + n * (0.75 * s), 1.9 * s, 0.62 * s + cfg.pick(0.65, 0.9)), 0.6));
        o.push(add(Ring(p + n * (0.95 * s), n, 0.82 * s + cfg.pick(0.05, 0.15), cfg.pick(0.45, 0.6)), 0.15)); // puckered lip
        o.push(sub(Cone(p + n * (2.0 * s), p - n * (1.1 * s), cfg.pick(0.62, 0.55) * s, 0.3 * s), 0.1));
    }
    for (at, r) in [((98.0, -16.0), 2.7), ((110.0, -30.0), 2.1), ((86.0, -32.0), 1.6), ((-142.0, -14.0), 3.0), ((-156.0, -28.0), 2.3), ((-128.0, -30.0), 1.9), ((152.0, 10.0), 2.3), ((164.0, 24.0), 1.7), ((-84.0, -30.0), 1.5)] {
        let d = ray(at);
        let (p, _) = skin.at(d);
        bracket(cfg, p, d, r, o);
    }
    let set = [((140.0, 34.0), 1.5), ((150.0, 44.0), 1.1), ((132.0, 46.0), 1.0), ((-118.0, 40.0), 1.3), ((-108.0, 48.0), 0.95), ((62.0, 22.0), 1.05), ((52.0, 16.0), 0.85), ((-178.0, 12.0), 1.2)];
    for (i, (at, r)) in set.into_iter().enumerate() {
        let (p, n) = skin.at(ray(at));
        toadstool(cfg, p, n, r, r * 1.1, 300 + i as i64, o);
    }
}

// ---------------------------------------------------------------- the false face
/// An eyeball of radius 1 in the frame l, looking out along `gaze` (world): iris in growth zones, a pupil torn open
/// like an earthstar.
fn eyeball(l: Local, gaze: V3, wide: f64) -> Op {
    let g = l.r.inv(gaze).unit();
    let e1 = g.cross(UP).unit();
    let e2 = g.cross(e1);
    let s = l.s;
    let f = move |p: V3| {
        let q = l.local(p);
        let r = q.len();
        let t = (q.dot(g) / r.max(1e-6)).clamp(-1.0, 1.0).acos();
        let phi = q.dot(e1).atan2(q.dot(e2));
        let pupil = wide * (0.72 + 0.42 * (3.5 * phi).cos().abs().powi(2));
        let iris = step(0.66, 0.60, t);
        let mut z = 0.035 * iris - 0.055 * bump(t - 0.67, 0.07) - 0.035 * bump(t - 0.95, 0.06);
        z -= 0.022 * iris * (18.0 * phi).cos() * step(pupil, pupil + 0.1, t);
        z -= 0.2 * step(pupil + 0.04, pupil - 0.05, t);
        s * 0.9 * (r - 1.0 - z)
    };
    let e = V3::splat(1.08 * s);
    add(Func(f, l.c - e, l.c + e), 0.12)
}

/// Lid of bracket fungi round an eyeball: shelves (radius, elevation of the edge), each set back from the one below.
/// `side`: 1 the upper lid, -1 the lower one.
fn lid(l: Local, side: f64, shelves: &[(f64, f64)], frill: f64, o: &mut Vec<Op>) {
    for (i, &(r, edge)) in shelves.iter().enumerate() {
        let (sn, cs) = edge.to_radians().sin_cos();
        let s = l.s;
        let f = move |p: V3| {
            let q = l.local(p);
            let q = v(q[0], q[1], side * q[2]);
            let over = q[1] * sn + q[2] * cs; // how far above the edge
            let w = q[0].atan2(-q[1]);
            let rag = frill * ((7.0 * w + 1.7 * i as f64).sin() + 0.6 * (12.0 * w + i as f64).sin());
            let zones = 0.022 * ((over + rag) * 34.0).cos() * step(0.02, 0.12, over);
            s * 0.9 * smax(q.len() - r - zones, rag - over, 0.05)
        };
        let e = V3::splat((r + 0.05) * s);
        o.push(add(Func(f, l.c - e, l.c + e), 0.06));
    }
}

fn false_face(cfg: &Cfg, skin: &Skin, o: &mut Vec<Op>) {
    let d = ray(EYE);
    let l = Local::new(C + d * (R - 2.6), facing(d, UP) * rot(0.0, -7.0, 0.0), 5.7);
    o.push(add(l.sphere([0.0, 0.5, 0.0], 1.0), 1.3)); // the swelling it sits in
    let gaze = d + (point() - l.c).unit() * 0.62;
    o.push(eyeball(l, gaze, 0.27));
    let deep = cfg.pick(0.035, 0.03);
    lid(l, 1.0, &[(1.15, 38.0), (1.27, 55.0), (1.37, 73.0)], deep, o);
    lid(l, -1.0, &[(1.12, 40.0), (1.22, 58.0)], deep, o);

    // the mouth: a tear across the gills, its corners drawn down
    let n = 29;
    let az: Vec<f64> = linspace(-46.0, 46.0, n).collect();
    let line: Vec<V3> = az.iter().map(|t| skin.at(ray((MOUTH.0 + t, MOUTH.1 + 5.0 - 9.0 * (t / 46.0).powi(2) + 2.0 * (t * 0.17).sin()))).0).collect();
    let open: Vec<f64> = az.iter().map(|t| 0.4 + 1.75 * (t / 46.0 * PI / 2.0).cos().max(0.0).powf(0.6)).collect();
    let away = |p: V3| (p - C).unit();
    for s in [-1.0, 1.0] {
        let p: Vec<V3> = line.iter().zip(&open).map(|(p, w)| *p + (UP * s).perp(away(*p)).unit() * (w + 0.35) - away(*p) * 0.1).collect();
        let r: Vec<f64> = (0..n).map(|i| 0.85 + 0.16 * (1.9 * i as f64 + s).sin()).collect();
        o.push(add(Displace(Tube::new(&p, &r, false), rough(2080, 0.0, 0.16), 0.2), 0.45));
    }
    o.push(sub(Tube::new(&line.iter().map(|p| *p + away(*p) * 0.5).collect::<Vec<_>>(), &open, false), 0.15));
    for x in linspace(1.8, n as f64 - 2.8, cfg.choose(17, 11)) {
        let i = x as usize;
        let t = x - i as f64;
        let (p, w) = (line[i].lerp(line[i + 1], t), lerp(open[i], open[i + 1], t));
        let out = away(p);
        let up = UP.perp(out).unit();
        o.push(add(Ellipsoid(p - out * 0.85, v(cfg.pick(0.42, 0.6), 1.35, w + 0.8), M3([out.cross(up), out, up])), 0.1));
    }
}

/// Toadstools for eyestalks; a hole in each cap shows a button that has turned to the spear.
fn stalks(cfg: &Cfg, skin: &Skin, o: &mut Vec<Op>) {
    // from (azimuth, elevation) on the bag, to the cap (from C), radius of the cap, how far the lid is shut
    let set = [
        ((-34.0, 50.0), v(-11.4, -8.6, 16.6), 2.9, 0.15),
        ((36.0, 50.0), v(6.0, -11.6, 17.6), 2.6, 0.55),
        ((-2.0, 66.0), v(-3.6, -6.4, 22.0), 3.2, 0.0),
        ((-74.0, 42.0), v(-16.6, 0.4, 13.0), 2.7, 0.35),
        ((74.0, 42.0), v(14.6, -5.4, 14.4), 2.8, 0.0),
        ((-112.0, 56.0), v(-11.4, 6.6, 20.6), 2.5, 0.5),
        ((100.0, 60.0), v(11.6, 3.4, 21.4), 3.0, 0.2),
        ((-160.0, 52.0), v(-5.2, 13.0, 16.6), 2.8, 0.0),
        ((150.0, 58.0), v(5.6, 12.6, 19.6), 2.5, 0.4),
        ((40.0, 82.0), v(3.0, 1.6, 23.6), 2.4, 0.0),
    ];
    for (i, (at, tip, r, shut)) in set.into_iter().enumerate() {
        let d = ray(at);
        let (p, _) = skin.at(d);
        let top = C + tip;
        // the cap turns to the spear as far as its place allows
        let out = v(tip[0], tip[1], 0.0).unit();
        let to = (point() - top).unit();
        let w = (out * 0.75 + to * 0.65 + UP * 0.42).unit();
        let sway = UP.cross(d).unit() * (if i % 2 == 0 { 2.2 } else { -2.2 });
        let back = top - w * (0.55 * r);
        // one sweep: out of the bag along d, into the cap along w
        let len = (back - p).len();
        let (b0, b1, b2) = (p - d * 1.2, p + d * (0.62 * len) + sway, back - w * (0.5 * len));
        let sweep = |t: f64| {
            let u = 1.0 - t;
            b0 * u.powi(3) + b1 * (3.0 * u * u * t) + b2 * (3.0 * u * t * t) + back * t.powi(3)
        };
        let mut pts: Vec<V3> = linspace(0.0, 1.0, 9).map(sweep).collect();
        pts.push(top + w * 0.2);
        let ph = i as f64;
        let ringed = Noise3::new(1.3, 2090 + i as u64);
        o.push(add(Displace(vine(&pts, &[1.9, 1.35, 0.95, 0.82, 0.85, 0.95]), move |p: V3| 0.09 * ((p - C).len() * 3.6 + ph + ringed.at(p)).sin(), 0.1), 0.7));
        let (q, e) = (sweep(0.6), (sweep(0.65) - sweep(0.55)).unit());
        o.push(add(disc(q + e * 0.5, q - e * cfg.pick(0.7, 0.8), 1.2, 1.8, 0.35), 0.12)); // torn ring on the stem
        let l = Local::new(top, basis(w, UP), 1.0);
        let t = 0.62 * r;
        cap(cfg, l, r, t, 400 + i as i64, o);
        // the hole and the button
        let ball = Local::new(l.p(0.0, 0.0, t - 0.28 * r), facing(w, UP), 0.6 * r);
        o.push(add(Ring(l.p(0.0, 0.0, t - 0.02 * r), w, 0.55 * r, (0.17 * r).max(cfg.pick(0.35, 0.5))), 0.12));
        o.push(sub(l.sphere([0.0, 0.0, t + 0.22 * r], 0.5 * r), 0.06));
        let gaze = (w + to * 0.45).unit();
        o.push(add(Sphere(ball.c, ball.s), 0.02));
        o.push(sub(Sphere(ball.c + gaze * (1.05 * ball.s), (0.34 * ball.s).max(0.42)), 0.04));
        if shut > 0.0 {
            lid(ball, 1.0, &[(1.2, 62.0 - 80.0 * shut)], 0.0, o);
        }
    }
}

// ---------------------------------------------------------------- what holds it
/// The rope of mycelium the spore strains at: strands wound round each other, roots gripping the floor.
fn mycelium(o: &mut Vec<Op>) {
    let top = C + v(-1.6, -1.2, -12.6);
    let path = spline(&[ROOT - UP * 1.2, ROOT + v(0.6, 0.6, 3.4), ROOT.lerp(top, 0.5) + v(1.2, 1.0, -0.6), top - v(0.0, 0.0, 1.4), top + UP * 2.0], 8);
    let rr = ramp(&[2.7, 1.7, 1.25, 1.6, 2.4], path.len());
    o.push(add(Tube::new(&path, &rr, false), 0.6));
    let last = path.len() - 1;
    for j in 0..5 {
        let pts: Vec<V3> = (0..=last)
            .map(|k| {
                let t = k as f64 / last as f64;
                let m = basis(path[(k + 1).min(last)] - path[k.saturating_sub(1)], v(0.31, 0.95, 0.05));
                let w = TAU * (j as f64 / 5.0 + 0.95 * t) + 0.3 * (6.0 * t + j as f64).sin();
                path[k] + (m.0[0] * w.cos() + m.0[1] * w.sin()) * (rr[k] + 0.12)
            })
            .collect();
        let q = 0.66 + 0.14 * (1.9 * j as f64).sin();
        o.push(add(Tube::new(&pts, &ramp(&[q * 1.3, q, q * 1.2], pts.len()), false), 0.16));
    }
    let mut rng = Rng::new(2091);
    for i in 0..13 {
        let mut w = TAU * i as f64 / 13.0 + rng.uniform(-0.18, 0.18);
        let d = v(w.cos(), w.sin(), 0.0);
        let mut p = ROOT + d * 3.6 + UP * 0.9;
        let mut pts = vec![ROOT + d * 0.9 + UP * 3.4, ROOT + d * 2.2 + UP * 2.1, p];
        for _ in 0..3 + i % 3 {
            w += rng.uniform(-0.5, 0.5);
            p = p + v(w.cos(), w.sin(), 0.0) * 2.1;
            pts.push(v(p[0], p[1], H + rng.uniform(0.8, 1.35)));
        }
        pts.retain(|p| p[0].hypot(p[1]) < 23.0);
        o.push(add(vine(&pts, &[1.0, 1.05, 0.8, 0.6, 0.5]), 0.35));
    }
}

/// Tendrils that hang from the bag, loose, with curled ends.
fn tendrils(cfg: &Cfg, skin: &Skin, o: &mut Vec<Op>) {
    let set = [(-44.0, -60.0, 7.0, 1.0), (52.0, -58.0, 8.6, -1.0), (96.0, -56.0, 6.4, 1.0), (-98.0, -54.0, 8.8, -1.0), (8.0, -66.0, 5.6, 1.0), (-150.0, -58.0, 6.8, 1.0), (150.0, -60.0, 8.0, -1.0)];
    for (i, (az, el, len, turn)) in set.into_iter().enumerate() {
        let d = ray((az, el));
        let (p, _) = skin.at(d);
        let out = v(d[0], d[1], 0.0).unit();
        let s = UP.cross(out) * (0.9 * turn);
        let e = p + out * 1.8 - UP * len;
        let mut pts = vec![p - d * 1.0, p + d * 1.2, p + out * 1.7 - UP * (0.45 * len) + s, p + out * 1.0 - UP * (0.8 * len) - s];
        for k in 0..7 {
            let w = 0.8 * k as f64;
            let q = 1.75 * (1.0 - 0.09 * k as f64);
            pts.push(e + out * (q * w.sin()) + UP * (1.3 - q * w.cos()));
        }
        let ph = i as f64;
        o.push(add(Displace(vine(&pts, &[1.7, 1.15, 0.9, 0.75, 0.62, cfg.pick(0.48, 0.56)]), move |p: V3| 0.07 * (p[2] * 4.2 + ph).sin(), 0.08), 0.55));
    }
}

/// The last one who took it for a beholder: ribs, a skull and an arm reaching out of the roots, and a young spore on it.
fn remains(cfg: &Cfg, o: &mut Vec<Op>) {
    let z = v(-0.42, -0.88, 0.16).unit(); // to the head
    let y = v(0.0, 0.0, -1.0).perp(z).unit(); // to the back
    let m = M3([y.cross(z), y, z]);
    let c = a(7.6, 4.0, 2.7);
    o.extend(ribcage_ops(cfg, c, m, 1.3, cfg.pick(0.44, 0.55), 0.3));
    let s = shoulder(c, m, 1.3, 1.0);
    o.extend(person::skull(cfg, a(3.4, -6.6, 2.9), rot(-34.0, 12.0, -24.0), 1.12, true));
    let (e, w) = (a(-3.8, -3.2, 1.9), a(-4.4, -10.4, 1.7));
    o.extend(arm_ops(cfg, s, e, w, v(-1.0, 0.0, 0.0), 0.62));
    o.push(add(Ellipsoid(w + v(0.1, -0.7, 0.1), v(0.95, 0.9, 0.6), M3::ID), 0.15));
    for i in 0..4 {
        let x = i as f64 - 1.5;
        let p = w + v(0.5 * x, -1.2, 0.1);
        o.push(add(vine(&[p, p + v(0.3 * x, -1.3, 0.75), p + v(0.5 * x, -2.7, -0.5)], &[cfg.pick(0.38, 0.52)]), 0.06));
    }
    // the young spore
    let (root, c) = (a(16.4, -1.6, 0.6), a(18.0, -4.2, 8.4));
    o.push(add(vine(&[root, root + v(1.9, 0.6, 2.8), c + v(0.3, 1.0, -3.0), c], &[1.5, 0.85, 0.8, 1.2]), 0.4));
    let to = point() - c;
    let d = v(to[0], to[1], 0.0).unit() * 0.5 + v(-0.1, -0.9, 0.25);
    let plates = hide(1.2, 2093);
    o.push(add(Displace(Sphere(c, 2.75), move |p: V3| 0.13 * plates(p) * step(-0.3, 0.4, (p[2] - c[2]) / 2.75), 0.15), 0.5));
    let l = Local::new(c + d.unit() * 1.35, facing(d, UP), 1.75);
    o.push(eyeball(l, d.unit() + to.unit() * 0.5, 0.3));
    lid(l, 1.0, &[(1.2, 45.0)], 0.0, o);
    lid(l, -1.0, &[(1.18, 55.0)], 0.0, o);
    for (x, y) in [(-1.5, -0.6), (1.4, -0.9), (1.5, 1.2), (-1.0, 1.5)] {
        let q = c + v(1.55 * x, 1.45 * y, 4.1 + 0.3 * x);
        o.push(add(vine(&[c + v(0.7 * x, 0.7 * y, 2.0), c + v(1.3 * x, 1.2 * y, 3.0), q], &[0.72, 0.5]), 0.25));
        o.push(add(Sphere(q, 0.85), 0.1));
        o.push(sub(Sphere(q + (d.unit() + UP * 0.2).unit() * 0.85, 0.36), 0.05));
    }
}

fn floor(cfg: &Cfg, o: &mut Vec<Op>) {
    for (x, y, tall, s, seed) in [(-11.6, 14.6, 11.0, 0.78, 2081), (-16.4, 11.2, 6.6, 0.6, 2082), (-7.2, 18.6, 5.0, 0.52, 2083), (14.0, 14.8, 6.0, 0.6, 2084)] {
        o.push(add(stalagmite(x, y, H, tall, s, seed), 0.4));
    }
    for (i, (x, y, r)) in [(-20.4, -3.4, 2.3), (-19.0, 0.8, 1.6), (-9.4, -17.0, 1.7), (20.8, 4.6, 1.7), (-2.6, -20.0, 1.2), (10.2, 20.0, 1.4)].into_iter().enumerate() {
        o.push(add(Stone::new(a(x, y, 0.35 * r + 0.4), v(r, 0.85 * r, 0.8 * r), rot(8.0, 12.0, 50.0 * i as f64), 2085 + i as u64, 15, 0.3), 0.12));
    }
    let set = [(-19.2, 4.6, 1.6), (-20.8, 6.4, 1.1), (-17.4, 5.6, 0.95), (-6.4, -19.8, 1.35), (-4.6, -21.4, 0.95), (20.6, -9.0, 1.3), (21.6, -6.8, 0.95), (17.8, 12.2, 1.2), (3.0, 20.8, 1.5), (5.2, 21.6, 1.0), (1.2, 19.4, 0.95)];
    for (i, (x, y, r)) in set.into_iter().enumerate() {
        let n = v(0.14 * (2.0 * i as f64).sin(), 0.14 * (3.0 * i as f64).cos(), 1.0).unit();
        toadstool(cfg, a(x, y, 0.8), n, r, r * 1.2, 500 + i as i64, o);
    }
}

// ---------------------------------------------------------------- the goblins
/// Bare foot, three long toes: ankle, the way it points, the slope of the sole.
fn foot(cfg: &Cfg, ankle: V3, d: V3, s: f64, o: &mut Vec<Op>) {
    let side = UP.cross(d).unit();
    let up = d.cross(side).unit();
    let heel = ankle - up * (0.55 * s);
    o.push(add(Sphere(heel - d * (0.35 * s), 0.62 * s), 0.25));
    o.push(add(Ellipsoid(heel + d * (0.7 * s), v(0.85, 1.35, 0.5) * s, M3([side, d, up])), 0.25));
    for x in [-1.0, 0.0, 1.0] {
        let p = heel + d * (1.6 * s) + side * (0.55 * x * s);
        let q = p + d * ((1.0 - 0.15 * x * x) * s) + side * (0.35 * x * s) - up * (0.15 * s);
        o.push(add(Cone(p, q, 0.42 * s, cfg.pick(0.34, 0.5)), 0.12));
    }
}

/// The one with the idea: on tiptoe on a toadstool, leaning away from its own spear.
fn pricker(cfg: &Cfg, o: &mut Vec<Op>) {
    // the toadstool
    let c = a(-14.4, -10.6, 9.4);
    let base = a(-15.4, -9.4, 0.6);
    let stem = [base, base + v(0.9, -0.3, 3.4), c + v(-0.2, 0.2, -2.6), c + UP * 0.8];
    o.push(add(Displace(vine(&stem, &[2.6, 1.9, 1.6, 1.8]), rough(2095, 0.1, 0.12), 0.25), 0.4));
    o.push(add(disc(c + v(-0.2, 0.2, -2.2), c + v(-0.2, 0.2, -3.7), 2.3, 3.0, 0.4), 0.2)); // ring
    for i in 0..9 {
        let w = TAU * i as f64 / 9.0;
        let d = v(w.cos(), w.sin(), 0.0);
        o.push(add(Cone(base + d * 1.9, base + d * 2.7 + UP * (1.3 + 0.4 * (2.3 * i as f64).sin()), 0.9, cfg.pick(0.36, 0.5)), 0.25)); // torn volva
    }
    cap(cfg, Local::new(c, rot(0.0, -3.0, 20.0), 1.0), 6.0, 3.0, 600, o);

    let k = Local::new(c + UP * 2.75, rot(0.0, 0.0, 30.0), 1.08);
    // breeches and body
    let hip = [-0.3, 0.1, 4.5];
    o.push(add(k.ell(hip, [1.75, 1.45, 1.35]), 0.12));
    o.push(add(k.ell_r([-0.85, 0.15, 6.4], [1.65, 1.35, 1.8], rot(0.0, -14.0, 0.0)), 0.5));
    o.push(add(k.ell_r([-1.4, 0.2, 8.0], [2.05, 1.35, 1.35], rot(0.0, -14.0, 0.0)), 0.5));
    o.push(add(k.cone([-1.6, 0.1, 8.8], [-2.0, -0.3, 10.6], 0.85, 0.8), 0.3));
    let legs = [([-1.1, 0.0, 4.2], [-2.9, -1.5, 2.9], [-2.7, 0.1, 0.95], v(-0.75, -0.66, 0.0)), ([0.6, 0.0, 4.2], [2.0, -1.5, 3.0], [2.4, 0.2, 1.55], v(0.45, -0.75, -0.5))];
    for (h, n, f, d) in legs {
        let [h, n, f] = [h, n, f].map(|q: [f64; 3]| k.p(q[0], q[1], q[2]));
        o.push(add(limb(&[h, h.lerp(n, 0.5), n], &[1.2, 1.05, 0.85], 6), 0.4));
        o.push(add(limb_swell(&[n, n.lerp(f, 0.5), f], &[0.82, 0.74, 0.55], 6, &[(0.35, 0.12)]), 0.2));
        o.push(add(Ring(n.lerp(f, 0.35), (f - n).unit(), 0.72, cfg.pick(0.3, 0.45)), 0.08)); // cuff
        foot(cfg, f, k.dir(d[0], d[1], d[2]), 1.0, o);
    }
    // ragged tunic, belt, pouch
    for i in 0..cfg.choose(13, 9) {
        let w = TAU * f64::from(i) / f64::from(cfg.choose(13, 9));
        let l = 2.0 + 0.5 * (2.7 * f64::from(i)).sin();
        let (p, q) = ([hip[0] + 1.55 * w.cos(), hip[1] + 1.25 * w.sin(), 5.1], [hip[0] + 2.15 * w.cos(), hip[1] + 1.85 * w.sin(), 5.1 - l]);
        let side = k.dir(-w.sin(), w.cos(), 0.0);
        o.push(add(FlatCone::new(k.p(p[0], p[1], p[2]), k.p(q[0], q[1], q[2]), 0.75, cfg.pick(0.35, 0.5), cfg.pick(0.7, 1.0), side).rounded(0.2), 0.12));
    }
    let belt: Vec<V3> = linspace(0.0, TAU, 25).map(|w| k.p(hip[0] - 0.2 + 1.78 * w.cos(), hip[1] + 1.48 * w.sin(), 5.35 + 0.2 * w.cos())).collect();
    o.push(add(Tube::new(&belt, &[cfg.pick(0.36, 0.48); 25], false), 0.06));
    o.push(add(k.cuboid([0.3, -1.6, 5.3], [0.55, 0.3, 0.5], 0.12), 0.05));
    o.push(add(k.ell([-1.7, -1.1, 4.3], [0.8, 0.65, 0.95]), 0.1));
    // the strap of a sack over the chest
    let strap: Vec<V3> = [[-3.1, -0.3, 8.9], [-2.0, -1.25, 8.3], [-0.7, -1.4, 7.0], [0.7, -1.2, 5.6]].map(|q| k.p(q[0], q[1], q[2])).to_vec();
    o.push(add(vine(&strap, &[cfg.pick(0.34, 0.48)]), 0.08));

    // spear arm, stretched as far as it goes
    let tip = point();
    let hand = k.p(4.6, 0.2, 10.4);
    let d = (tip - hand).unit();
    let sh = k.p(0.35, 0.15, 8.5);
    let (el, _) = two_bone(sh, hand, 2.5, 2.5, k.dir(0.1, -0.4, -1.0));
    o.push(add(Sphere(sh, 0.95), 0.35));
    o.push(add(limb_swell(&[sh, sh.lerp(el, 0.5), el], &[0.85, 0.75, 0.62], 6, &[(0.45, 0.12)]), 0.25));
    o.push(add(limb_swell(&[el, el.lerp(hand, 0.5), hand - (hand - el).unit() * 0.5], &[0.62, 0.62, 0.45], 6, &[(0.3, 0.14)]), 0.15));
    o.push(add(Ring(el.lerp(hand, 0.55), (hand - el).unit(), 0.56, cfg.pick(0.26, 0.42)), 0.06));
    let haft = cfg.r_haft(0.45);
    o.extend(grip_ops(cfg, hand, d, (UP * 0.8 - k.dir(0.0, 1.0, 0.0) * 0.6).perp(d).unit(), haft, 0.85));
    o.push(add(Cone(hand - d * 4.2, tip - d * 2.6, haft, haft), 0.03));
    o.push(add(FlatCone::new(tip - d * 3.0, tip + d * 0.2, 1.0, cfg.pick(0.25, 0.4), cfg.pick(0.72, 1.0), UP).rounded(0.2), 0.08));
    for i in 0..3 {
        o.push(add(Ring(tip - d * (3.3 + 0.5 * f64::from(i)), (d + UP * 0.1).unit(), haft + 0.1, cfg.pick(0.26, 0.38)), 0.05)); // binding
    }

    // the other arm: a finger in the ear
    let head = Local::new(k.p(-2.5, -0.7, 12.3), rot(0.0, 0.0, -30.0) * rot(8.0, 0.0, 0.0) * rot(0.0, -14.0, 0.0), 1.08);
    let ear = head.p(-2.2, 0.15, -0.1);
    let sh = k.p(-3.2, 0.1, 8.2);
    let wr = ear + head.dir(-1.0, 0.1, -0.5) * 2.0;
    let (el, _) = two_bone(sh, wr, 2.7, 2.7, k.dir(-1.0, -0.2, -0.6));
    o.push(add(Sphere(sh, 0.95), 0.35));
    o.push(add(limb_swell(&[sh, sh.lerp(el, 0.5), el], &[0.85, 0.75, 0.62], 6, &[(0.45, 0.12)]), 0.25));
    o.push(add(limb_swell(&[el, el.lerp(wr, 0.5), wr], &[0.62, 0.62, 0.45], 6, &[(0.3, 0.14)]), 0.15));
    let f = (ear - wr).unit();
    o.push(add(Ellipsoid(wr + f * 0.35, v(0.62, 0.75, 0.75), basis(f, UP)), 0.15));
    o.push(add(Cone(wr + f * 0.7, ear, cfg.pick(0.34, 0.5), cfg.pick(0.3, 0.5)), 0.08));
    for z in [-0.45, 0.0, 0.45] {
        let p = wr + f * 0.75 - UP * 0.25 + f.cross(UP).unit() * z;
        o.push(add(Sphere(p, 0.36), 0.08)); // the other fingers, closed
    }
    o.extend(goblin::head(cfg, &head, Mood::Wince, [5.0, 1.6, 0.9]));
    // tufts of hair
    for (x, y) in [(-0.5, 0.2), (0.4, 0.6), (0.0, 1.3)] {
        o.push(add(head.vine(&[[x, y, 2.0], [1.4 * x, y + 0.5, 3.1], [2.4 * x, y + 1.4, 3.7]], &[0.5, 0.42, cfg.pick(0.28, 0.46)]), 0.12));
    }
}

/// The one who knows how this ends: under an upturned pot, only face, fingers and toes to be seen.
fn coward(cfg: &Cfg, o: &mut Vec<Op>) {
    let b = Local::new(a(9.6, -15.4, 0.9), rot(0.0, 0.0, -16.0), 1.0);
    o.push(add(b.ell([0.0, 0.6, 1.6], [3.2, 2.7, 2.8]), 0.3)); // the rest of it
    let pot = Local::new(b.p(0.0, 0.7, 4.5), b.r * rot(-27.0, 5.0, 0.0), 1.0);
    let sooty = Noise3::new(1.5, 2096);
    let f = move |p: V3| {
        let q = pot.local(p);
        let r = v(q[0], q[1], q[2] * 0.96).len();
        let dent = 0.5 * (-((q - v(2.9, -2.4, 2.4)).len() / 1.2).powi(2)).exp();
        let shell = (r - 4.7 + dent + 0.05 * sooty.at(p)).max(3.7 - r);
        smax(shell, -q[2], 0.1)
    };
    let e = V3::splat(5.2);
    o.push(add(Func(f, pot.c - e, pot.c + e), 0.05));
    let up = pot.dir(0.0, 0.0, 1.0);
    o.push(add(Ring(pot.p(0.0, 0.0, 0.1), up, 4.6, 0.52), 0.08));
    o.push(add(Ring(pot.p(0.0, 0.0, 2.1), up, 4.12, cfg.pick(0.3, 0.42)), 0.06));
    for i in 0..3 {
        let w = TAU * f64::from(i) / 3.0 + 0.5;
        o.push(add(pot.cone([1.9 * w.cos(), 1.9 * w.sin(), 3.9], [2.8 * w.cos(), 2.8 * w.sin(), 6.2], 0.75, 0.55), 0.2));
    }
    for s in [-1.0, 1.0] {
        o.push(add(Ring(pot.p(4.7 * s, 0.9, 1.6), pot.dir(0.0, 1.0, 0.25), 0.95, cfg.pick(0.34, 0.5)), 0.06)); // handles
        // fingers over the rim
        for i in 0..cfg.choose(4, 3) {
            let w = (s * (32.0 + cfg.pick(8.5, 11.5) * f64::from(i))).to_radians();
            let q = |r: f64, z: f64| [r * w.sin(), -r * w.cos(), z];
            o.push(add(pot.vine(&[q(3.9, -0.55), q(4.75, -0.6), q(5.25, 0.1), q(5.0, 0.95)], &[cfg.pick(0.36, 0.5)]), 0.06));
        }
        let w = (s * (32.0 + 13.0)).to_radians();
        let hand = pot.p(4.3 * w.sin(), -4.3 * w.cos(), -0.6);
        o.push(add(Ellipsoid(hand, v(1.0, 0.6, 0.55), pot.r * rot(0.0, 0.0, s * 45.0)), 0.2));
        let sh = b.p(2.3 * s, 0.2, 3.0);
        o.push(add(limb(&[sh, sh.lerp(hand, 0.5) - UP * 0.5, hand], &[0.95, 0.75, 0.55], 6), 0.25));
        foot(cfg, b.p(1.9 * s, -2.6, 0.9), b.dir(0.3 * s, -1.0, 0.12), 0.95, o);
    }
    o.push(add(b.cone([0.0, 1.3, 2.6], [0.0, 1.5, 7.4], 1.9, 1.7), 0.4)); // the pot rests on its back
    let head = Local::new(b.p(0.0, -2.0, 3.1), b.r * rot(-8.0, 0.0, -12.0), 0.98);
    o.extend(goblin::head(cfg, &head, Mood::Stare, [5.6, 0.6, -1.1]));
}

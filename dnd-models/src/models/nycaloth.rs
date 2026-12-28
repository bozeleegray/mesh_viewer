//! Nycaloth, Large, 50 mm base: a four-armed, bat-winged fiend for hire dropping onto a castle wall, greataxe overhead.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, interp, linspace, rot, v};
use crate::kits::common::grain;
use crate::kits::monster;
use crate::kits::monster::imp::{Cyl, Panel};
use crate::kits::monster::num::{Cells, thinned};
use crate::kits::monster::undead::ik;
use crate::kits::parts::polyline;
use crate::kits::spined::{GROW, horn, limb, taper};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// Open hand of size s: palm, three hooked fingers fanned along d and an opposed thumb, curling toward `palm`.
fn hand(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, palm: V3, s: f64) {
    let d = d.unit();
    let n = (palm - d * palm.dot(d)).unit();
    let w = d.cross(n);
    f.add(Ellipsoid(wr + d * 0.9 * s, v(1.2, 0.75, 1.25) * s, M3([w, n, d])), 0.5);
    let mut rows = [v(-0.5, -0.75, 0.9), v(0.0, 0.0, 1.05), v(0.5, 0.75, 0.9)]
        .into_iter()
        .map(|V3([sp, o, l])| (wr + d * 1.5 * s + w * o * s, (d + w * sp).unit(), l))
        .collect::<Vec<_>>();
    rows.push((wr + d * 0.5 * s - w * 0.85 * s, (-w + n * 0.5 + d * 0.45).unit(), 0.8));
    for (b, e, l) in rows.iter().copied() {
        let k1 = b + e * 1.35 * l * s - n * 0.15 * s;
        let k2 = k1 + (e + n * 0.5).unit() * 1.05 * l * s;
        f.add(Cone(b, k1, 0.52 * s, 0.46 * s), 0.25);
        f.add(Sphere(k1, 0.54 * s), 0.12);
        f.add(Cone(k1, k2, 0.46 * s, 0.4 * s), 0.1);
        horn(
            cfg,
            f,
            &[k2 - e * 0.2 * s, k2 + (e + n * 0.9).unit() * 0.7 * s, k2 + (e * 0.5 + n).unit() * 1.5 * s],
            0.42 * s,
            0.24,
            0.08,
            1.8,
            6,
        );
    }
}

/// Fist closed round a haft (radius r) at p: the palm on the wrist's side, four knuckled fingers, a thumb across.
fn fist(cfg: &Cfg, f: &mut Field, p: V3, axis: V3, wrist: V3, r: f64) {
    let a = axis.unit();
    let w = wrist - p;
    let w = (w - a * w.dot(a)).unit();
    let s = a.cross(w);
    let s = if s[1] > 0.0 { s } else { -s }; // the fingers start at the back and close toward the front
    let fr = 0.58;
    let rr = r + fr * 0.8;
    f.add(Ellipsoid(p + w * (r + 0.75) + s * 0.3, v(1.5, 1.15, 2.15), M3([w.cross(a), w, a])), 0.35);
    f.add(Cone(wrist, p + w * (r + 0.9), 1.2, 1.15), 0.4);
    for i in 0..4 {
        let dz = -1.62 + 1.08 * i as f64;
        let ring = |t: f64, k: f64| p + a * dz + (w * t.cos() + s * t.sin()) * (rr + k);
        let q = linspace(30.0, 292.0, 16)
            .map(f64::to_radians)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|t| ring(t, 0.0))
            .collect::<Vec<_>>();
        f.add(Tube::new(&q, &taper(fr * 1.08, fr * 0.86, q.len(), 1.8), false), 0.05);
        for t in [85.0_f64, 175.0] {
            // knuckles
            f.add(Sphere(ring(t.to_radians(), 0.12), fr * 1.16), 0.08);
        }
        let t = 292.0_f64.to_radians();
        horn(cfg, f, &[ring(t, 0.0), ring(t + 0.35, 0.25), ring(t + 0.6, 0.75)], 0.42, 0.26, 0.05, 1.8, 6);
    }
    let q = linspace(15.0, 72.0, 8)
        .map(f64::to_radians)
        .collect::<Vec<_>>()
        .into_iter()
        .enumerate()
        .map(|(k, t)| p + a * (2.0 - 0.055 * k as f64) + (w * t.cos() - s * t.sin()) * (rr + 0.15))
        .collect::<Vec<_>>();
    f.add(Tube::new(&q, &taper(0.8, 0.62, q.len(), 1.8), false), 0.15);
}

/// Three-toed taloned foot at c; `drop` lowers the claw tips (toes hooked over an edge).
fn foot(cfg: &Cfg, f: &mut Field, c: V3, fwd: &[f64], drop: f64, s: f64) {
    let fw = v(fwd[0], fwd[1], 0.0).unit();
    let sd = fw.cross(UP);
    f.add(Ellipsoid(c + UP * 0.2, v(1.9, 2.0, 1.25) * s, M3([sd, fw, UP])), 0.6);
    for t in [-1.0, 0.0, 1.0] {
        let e = (fw + sd * t * 0.5).unit();
        let a = c + sd * t * 0.9 * s;
        let ll = (if t == 0.0 { 3.7 } else { 3.3 }) * s;
        let q = spline(&[a, a + e * ll * 0.55 + UP * 0.65, a + e * ll - UP * (0.2 + 0.25 * drop)], 5);
        f.add(Tube::new(&q, &taper(1.15 * s, 0.85 * s, q.len(), 1.0), false), 0.2);
        f.add(Sphere(a + e * ll * 0.6 + UP * 0.55, 1.05 * s), 0.15);
        horn(
            cfg,
            f,
            &[a + e * (ll - 0.4), a + e * (ll + 1.0) - UP * (0.3 + 0.5 * drop), a + e * (ll + 1.5) - UP * (0.9 + drop)],
            0.7 * s,
            0.26,
            0.12,
            1.8,
            6,
        );
    }
    horn(cfg, f, &[c - fw * 1.0, c - fw * 2.4 + UP * 0.2, c - fw * 3.3 - UP * 0.7], 0.8 * s, 0.28, 0.25, 1.8, 6);
}

/// Raised wing: arm, thumb hook, three fingers and the webs between them.
fn wing(cfg: &Cfg, f: &mut Field, sx: f64, pp: impl Fn(f64, f64, f64) -> V3) {
    let tm = cfg.pick(0.85, 1.0);
    let q = |x: f64, y: f64, z: f64| pp(sx * x, y, z);
    let (sh, el, wr) = (q(3.2, 4.2, 33.6), q(9.6, 10.2, 37.6), q(12.8, 10.2, 48.0));
    let fing = vec![
        vec![wr, q(16.4, 9.6, 53.2), q(20.4, 7.0, 56.0)],
        vec![wr, q(18.8, 10.8, 46.4), q(21.8, 8.2, 38.6)],
        vec![wr, q(17.0, 13.6, 38.0), q(17.2, 13.4, 26.6)],
    ];
    let low = vec![sh, q(4.4, 8.2, 27.0), q(6.4, 10.6, 21.0)];
    let mid = q(10.6, 14.0, 25.4);
    let hint = v(0.0, 1.0, 0.0);
    for (aa, bb, nu, sc, sag) in [
        (fing[0].clone(), fing[1].clone(), 12, 0.32, 0.8),
        (fing[1].clone(), fing[2].clone(), 12, 0.34, 0.9),
        ([vec![el, wr], fing[2][1..].to_vec()].concat(), vec![el, mid], 14, 0.2, 0.8),
        (vec![sh, el, mid], low, 14, 0.28, 1.0),
    ] {
        f.apply_each(&Panel::new(polyline(&aa), polyline(&bb), tm, sc, sag, hint, false).ops(cfg, (nu, 7)));
    }
    f.add(Tube::new(&[sh, (sh + el) / 2.0 + UP * 0.5, el], &[2.2, 1.7, 1.35], false), 0.7);
    f.add(Tube::new(&[el, (el + wr) / 2.0 + v(sx * 0.6, 0.0, 0.0), wr], &[1.35, 1.15, 1.1], false), 0.25);
    f.add(Sphere(el, 1.55), 0.25);
    f.add(Sphere(wr, 1.45), 0.25);
    for g in [fing, vec![vec![el, mid]]].concat().iter() {
        let e = (g[g.len() - 1] - g[g.len() - 2]).unit();
        let qq = spline(&[g.clone(), vec![g[g.len() - 1] + e * 1.3]].concat(), 6);
        f.add(Tube::new(&qq, &taper(0.95, cfg.tip(0.36), qq.len(), 1.7), false), 0.18);
        if g.len() == 3 {
            f.add(Sphere(g[1], 1.05), 0.2);
        }
    }
    horn(cfg, f, &[wr, wr + v(-sx * 0.6, -1.8, 1.6), wr + v(-sx * 0.8, -3.6, 1.0)], 1.05, 0.3, 0.2, 1.8, 6);
}

/// Greataxe: butt a, head centre b; the bits lie along `face` and its opposite.
fn axe(cfg: &Cfg, f: &mut Field, a: V3, b: V3, face: V3) {
    let d = (b - a).unit();
    let vv = (face - d * face.dot(d)).unit();
    let n = d.cross(vv);
    let mm = M3([vv, n, d]);
    let r = 0.88;
    f.add(Cone(a, b + d * 2.6, r, r), 0.0);
    horn(cfg, f, &[a + d * 0.4, a - d * 1.0, a - d * 2.8], 1.25, 0.32, 0.15, 1.3, 6);
    f.add(Ring(a + d * 0.4, d.unit(), 1.0, 0.45), 0.08);
    horn(cfg, f, &[b + d * 2.0, b + d * 3.6, b + d * 5.4], 1.15, 0.32, 0.15, 1.3, 6);
    f.add(Cuboid(b, v(1.55, 1.35, 2.5), 0.35, mm), 0.1);
    for z in [-2.5, 2.5] {
        f.add(Ring(b + d * z, d.unit(), 1.05, 0.5), 0.1);
    }
    let arc = linspace(-72.0, 72.0, 25)
        .map(f64::to_radians)
        .collect::<Vec<_>>()
        .into_iter()
        .map(|t| [6.9 * t.sin(), 2.0 + 6.6 * t.cos()])
        .collect::<Vec<_>>();
    let pts = [[vec![[-1.7, 0.8], [-2.2, 2.4], [-3.8, 3.4]], arc].concat(), vec![[3.8, 3.4], [2.2, 2.4], [1.7, 0.8]]].concat();
    let mask = [[vec![false, false, false], vec![true; 24]].concat(), vec![false; 4]].concat();
    for g in [-1.0, 1.0] {
        f.add(monster::arms::Plate::new(b, d, vv * g, &pts, 1.5, Some(cfg.pick(0.62, 0.95)), 1.9, Some(&mask), 0.08), 0.12);
        for w in [-1.0, 1.0] {
            f.add(Sphere(b + vv * g * 1.0 + n * w * 1.3, 0.5), 0.05);
            f.add(Sphere(b + vv * g * 3.1 + n * w * 0.72, 0.5), 0.05);
        }
    }
}

/// Pebbled scales: Voronoi cells of points scattered on the skin, with a groove along the cell borders.
/// quiet: (centre, radius) balls in which the grooves are only a third as deep (hands, feet, face).
fn scales(f: &mut Field, seed: u64, z0: f64, quiet: &[(V3, f64)], cell: f64, depth: f64) {
    let mut skin = f.near_surface(0.6 * f.h);
    skin.retain(|p| p[2] > z0);
    let order = Rng::new(seed).permutation(skin.len());
    let pts = thinned(&order.iter().map(|&i| skin[i]).collect::<Vec<_>>(), cell * 0.82);
    let cells = Cells::new(&pts, cell);
    f.map(|p, d| {
        if d.abs() >= 0.6 || p[2] <= z0 {
            return d;
        }
        let [(_, a), (_, b)] = cells.nearest::<2>(p);
        let amp = quiet
            .iter()
            .map(|&(c, rad)| depth * (0.33 + 0.67 * (((p - c).len() - rad) / 1.5).clamp(0.0, 1.0)))
            .fold(depth, f64::min);
        let g = (1.0 - (b - a) / 0.42).clamp(0.0, 1.0);
        d + amp * g * g * (3.0 - 2.0 * g) - 0.05
    });
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1148;
    let diam = 50.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let mut f =
        Field::new(v(-r_b - 0.4, -r_b - 0.4, hh - 0.7), v(r_b + 0.4, r_b + 0.4, hh + 62.0), cfg.vox(cfg.pick(0.18, 0.183)));
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut rng = Rng::new(seed);
    let (n3, n1) = (Arc::new(Noise3::new(2.4, seed + 1)), Arc::new(Noise3::new(0.8, seed + 2)));
    let stone = grain([(0.2, &n3), (0.09, &n1)]);
    // trunk
    let (pelvis, chest) = (pp(0.0, 3.4, 20.6), pp(0.0, 0.4, 29.4));
    let cc = Local { c: chest, r: rot(20.0, 0.0, 0.0), s: 1.0 };
    let bb = Local { c: pp(0.0, 2.0, 24.4), r: rot(18.0, 0.0, 0.0), s: 1.0 };
    f.add(Ellipsoid(pelvis, v(4.0, 3.2, 3.2), M3::ID), 0.0);
    f.add(bb.ell(v(0.0, 0.0, 0.0), v(3.7, 3.0, 4.2), M3::ID), 1.4);
    f.add(cc.ell(v(0.0, 0.0, 0.0), v(5.3, 3.8, 5.0), M3::ID), 1.6);
    f.add(cc.ell(v(0.0, 1.4, 3.2), v(6.0, 3.2, 3.0), M3::ID), 1.2); // hunched shoulders
    for sx in [-1.0, 1.0] {
        f.add(cc.ell(v(sx * 2.5, -2.5, 2.2), v(2.7, 1.8, 2.1), rot(0.0, sx * 12.0, 0.0)), 0.45); // pectorals
        f.add(cc.ell(v(sx * 2.9, 2.6, 0.6), v(2.4, 1.7, 3.6), rot(0.0, sx * 14.0, 0.0)), 0.6); // back
        f.add(cc.ell(v(sx * 4.3, -0.4, -1.8), v(1.6, 2.4, 2.4), M3::ID), 0.7); // ribs behind the lower arms
        f.add(Cone(cc.p(v(sx * 1.6, 0.8, 5.0)), cc.p(v(sx * 5.2, 0.8, 4.2)), 1.7, 1.7), 1.2); // trapezius
    }
    // legs
    let top_z = 9.0; // of the merlon
    let mut quiet = Vec::new(); // where the scales are fainter
    for (sx, knee, hock, sole, fwd) in [
        (-1.0, pp(-8.0, -4.2, 20.6), pp(-7.4, 3.0, 14.2), pp(-6.6, -3.0, top_z + 0.9), [-0.15, -1.0]),
        (1.0, pp(8.2, -2.8, 14.6), pp(8.8, 5.4, 8.0), pp(9.4, 1.6, 1.2), [0.3, -1.0]),
    ] {
        let hip = pelvis + v(sx * 2.6, 0.0, -0.4);
        limb(&mut f, hip, knee, &[(0.0, 3.0), (0.4, 2.9), (0.85, 1.75), (1.0, 1.7)], 1.1);
        limb(&mut f, knee, hock, &[(0.0, 1.7), (0.35, 2.0), (0.8, 1.15), (1.0, 1.2)], 0.4);
        limb(&mut f, hock, sole, &[(0.0, 1.2), (0.5, 1.1), (1.0, 1.45)], 0.35);
        f.add(Sphere(knee, 1.85), 0.3);
        let bk = (hock - knee).unit();
        horn(cfg, &mut f, &[hock, hock + v(0.0, 1.6, 0.6), hock + v(0.0, 3.0, 2.0)], 1.05, 0.3, 0.25, 1.8, 6);
        let out = (v(sx * 0.2, -1.0, 0.5) - bk * 0.2).unit();
        horn(cfg, &mut f, &[knee, knee + out * 1.9, knee + out * 3.1 + UP * 0.6], 1.2, 0.32, 0.3, 1.8, 6);
        quiet.push((sole + v(fwd[0], fwd[1], 0.0) * 2.5, 4.0));
        foot(cfg, &mut f, sole, &fwd, if sx < 0.0 { 1.0 } else { 0.0 }, 1.0);
    }
    // upper arms and the axe haft
    let (h_r, h_l) = (pp(-8.8, -2.6, 48.8), pp(8.2, -4.4, 44.2));
    let ax = (h_r - h_l).unit();
    let (butt, head) = (h_l - ax * 4.6, h_r + ax * 8.2);
    let mut arms = Vec::new();
    for (sx, hd, pole) in [(-1.0, h_r, v(-1.0, -0.1, 0.0)), (1.0, h_l, v(1.0, -0.1, 0.0))] {
        let sh = cc.p(v(sx * 6.0, 0.4, 3.6));
        let away = (sh + v(sx * 4.0, 0.0, 2.0) - hd).unit();
        let wr = hd + away * 1.9;
        let el = ik(sh, wr, 8.6, 8.0, pole);
        arms.push((sx, sh, el, wr, hd));
        f.add(Sphere(sh, 2.6), 0.9);
        limb(&mut f, sh, el, &[(0.0, 2.1), (0.45, 2.15), (0.85, 1.45), (1.0, 1.5)], 0.6);
        limb(&mut f, el, wr, &[(0.0, 1.5), (0.3, 1.85), (0.85, 1.15), (1.0, 1.2)], 0.35);
        let o = (el - (sh + wr) / 2.0).unit();
        horn(cfg, &mut f, &[el, el + o * 2.0, el + o * 3.6 + UP * 0.8], 1.15, 0.3, 0.25, 1.8, 6);
    }
    // lower arms, set on the ribs
    for (sx, wr, pole, d, palm) in [
        (-1.0, pp(-10.6, -11.2, 24.6), v(-1.0, 0.6, -0.5), v(-0.15, -1.0, 0.15), v(0.45, -0.25, -0.9)),
        (1.0, pp(14.2, -7.2, 26.6), v(0.4, 0.7, -1.0), v(0.45, -0.7, 0.6), v(-0.6, -0.6, 0.1)),
    ] {
        let sh = cc.p(v(sx * 5.0, -0.9, -1.4));
        let el = ik(sh, wr, 7.4, 7.2, pole);
        f.add(Sphere(sh, 2.1), 0.8);
        limb(&mut f, sh, el, &[(0.0, 1.75), (0.45, 1.75), (0.88, 1.2), (1.0, 1.3)], 0.5);
        limb(&mut f, el, wr, &[(0.0, 1.3), (0.3, 1.55), (0.85, 0.98), (1.0, 1.05)], 0.3);
        let o = (el - (sh + wr) / 2.0).unit();
        horn(cfg, &mut f, &[el, el + o * 1.7, el + o * 3.0 + UP * 0.6], 1.0, 0.3, 0.2, 1.8, 6);
        hand(cfg, &mut f, wr, d, palm, 1.75);
        quiet.push((wr + d.unit() * 4.0, 4.6));
    }
    // tail: out behind, round the merlon, its barbed end lifting
    let tail = spline(
        &[
            pelvis + v(0.0, 1.4, -0.4),
            pp(-0.6, 9.8, 17.0),
            pp(-3.0, 15.0, 11.4),
            pp(-8.6, 17.2, 7.4),
            pp(-14.6, 14.2, 7.0),
            pp(-18.2, 8.6, 9.6),
            pp(-18.8, 3.6, 14.0),
        ],
        8,
    );
    f.add(
        Tube::new(
            &tail,
            &linspace(0.0, 1.0, tail.len())
                .map(|t| interp(t, &[0.0, 0.15, 0.55, 1.0], &[2.6, 2.1, 1.35, 0.8]))
                .collect::<Vec<_>>(),
            false,
        ),
        0.8,
    );
    // head
    let kk = Local { c: pp(0.0, -6.0, 38.0), r: rot(6.0, 0.0, -12.0), s: 1.85 };
    f.add(Cone(cc.p(v(0.0, 0.2, 4.0)), kk.p(v(0.0, 0.9, -0.2)), 3.0, 2.5), 0.9);
    f.add(kk.ell(v(0.0, 0.3, 0.45), v(1.9, 2.0, 1.6), M3::ID), 0.5);
    f.add(kk.ell(v(0.0, -1.6, -0.25), v(1.3, 1.6, 0.85), M3::ID), 0.5); // muzzle
    f.add(kk.ell(v(0.0, -2.95, 0.05), v(0.72, 0.5, 0.45), M3::ID), 0.2); // nose
    f.add(kk.ell(v(0.0, -1.15, -2.0), v(1.25, 1.85, 0.6), rot(24.0, 0.0, 0.0)), 0.35); // jaw
    for sx in [-1.0, 1.0] {
        f.add(kk.cone(v(sx * 1.4, 0.3, -0.3), v(sx * 1.1, -0.4, -1.75), 0.72, 0.6), 0.4);
        f.add(kk.ell(v(sx * 1.35, -0.7, -0.2), v(0.6, 0.8, 0.5), M3::ID), 0.3); // cheekbone
    }
    quiet.push((kk.p(v(0.0, -1.6, -0.6)), 3.6));
    // skin: scales over everything so far
    scales(&mut f, seed, hh + 1.5, &quiet, 1.25, 0.19);
    // belly plates
    for j in 0..6 {
        let z = -2.6 - 1.45 * j as f64;
        let o = if j < 2 { cc.p(v(0.0, 0.0, z)) } else { bb.p(v(0.0, 0.0, 2.2 - 1.45 * (j as f64 - 2.0))) };
        if let Some(q) = f.surface_point(o, cc.r * v(0.0, -1.0, 0.0), 7.0) {
            f.add(Ellipsoid(q + v(0.0, 0.35, 0.0), v(2.5 - 0.17 * j as f64, 0.95, 0.92), cc.r * rot(-14.0, 0.0, 0.0)), 0.1);
        }
    }
    // spines from the nape to the end of the tail
    for ([y, z], ll) in [[2.6, 5.2], [3.9, 3.2], [4.1, 1.0], [3.8, -1.2]].into_iter().zip([3.2, 3.6, 3.4, 3.0].into_iter()) {
        let b = cc.p(v(0.0, y - 0.6, z));
        let d = (cc.r * v(0.0, 1.0, 0.35)).unit();
        horn(cfg, &mut f, &[b, b + d * ll * 0.6, b + d * ll + UP * ll * 0.35], 1.15, 0.3, 0.3, 1.8, 6);
    }
    for j in (5..tail.len() - 4).step_by(5) {
        let tg = (tail[j + 1] - tail[j - 1]).unit();
        let u = (UP - tg * tg[2]).unit();
        let t = j as f64 / tail.len() as f64;
        let (b, ll) = (tail[j] + u * (1.5 - 0.9 * t), 2.9 - 1.5 * t);
        horn(cfg, &mut f, &[b, b + u * ll * 0.6 - tg * -0.4, b + u * ll + tg * ll * 0.5], 0.95 - 0.35 * t, 0.28, 0.2, 1.8, 6);
    }
    let (tip, td) = (tail[tail.len() - 1], (tail[tail.len() - 1] - tail[tail.len() - 4]).unit());
    let side = td.cross(v(1.0, 0.3, 0.0)).unit();
    for g in [-1.0_f64, 0.0, 1.0] {
        let e = (td + side * g * 0.9).unit();
        horn(
            cfg,
            &mut f,
            &[tip - td * 0.5, tip + e * 1.8, tip + e * (if g == 0.0 { 4.2 } else { 3.0 }) - td * 0.4 * g.abs()],
            0.95,
            0.28,
            0.3,
            1.8,
            6,
        );
    }
    // face
    f.sub(kk.ell(v(0.0, -2.05, -1.2), v(1.5, 1.85, 0.52), rot(12.0, 0.0, 0.0)), 0.1);
    f.add(kk.ell(v(0.0, -1.45, -1.72), v(0.62, 1.5, 0.26), rot(20.0, 0.0, 0.0)), 0.12); // tongue
    for sx in [-1.0, 1.0] {
        f.sub(kk.ell(v(sx * 0.92, -1.45, 0.5), v(0.52, 0.62, 0.38), rot(0.0, sx * -22.0, 0.0)), 0.1);
        f.add(kk.sphere(v(sx * 0.88, -1.08, 0.48), 0.36), 0.03);
        f.add(
            Tube::new(
                &spline(&[kk.p(v(sx * 0.14, -1.95, 0.55)), kk.p(v(sx * 0.85, -1.62, 1.0)), kk.p(v(sx * 1.85, -0.75, 1.3))], 5),
                &linspace(0.62, 0.72, 11).collect::<Vec<_>>(),
                false,
            ),
            0.18,
        );
        f.sub(kk.sphere(v(sx * 0.3, -3.35, 0.05), 0.15), 0.05); // nostril
        if !cfg.fdm {
            for j in 0..3 {
                // snarl wrinkles
                f.sub(
                    kk.cone(
                        v(sx * 0.25, -2.35 + 0.3 * j as f64, 0.62 + 0.04 * j as f64),
                        v(sx * 0.95, -2.2 + 0.3 * j as f64, 0.1),
                        0.07,
                        0.07,
                    ),
                    0.05,
                );
            }
        }
        for [x, y, ln, r] in
            [[0.62, -2.75, 1.05, 0.3], [0.95, -2.1, 0.55, 0.25], [1.08, -1.45, 0.45, 0.25], [0.2, -3.0, 0.42, 0.22]]
        {
            f.add(kk.cone(v(sx * x, y, -0.62), v(sx * x, y - 0.05, -0.7 - ln), r, cfg.tip(0.24) / 1.85), 0.05);
        }
        for [x, y, z, ln] in [[0.72, -2.55, -2.35, 1.15], [0.98, -1.75, -1.95, 0.6]] {
            f.add(kk.cone(v(sx * x, y, z), v(sx * x * 1.03, y - 0.12, z + ln), 0.28, cfg.tip(0.24) / 1.85), 0.06);
        }
        // horns: out, forward and up
        let h = [
            kk.p(v(sx * 1.2, 0.1, 1.4)),
            kk.p(v(sx * 2.6, 0.3, 2.0)),
            kk.p(v(sx * 3.5, -0.7, 2.2)),
            kk.p(v(sx * 3.5, -1.9, 2.9)),
            kk.p(v(sx * 3.2, -2.3, 4.1)),
        ];
        let q = spline(&h, 6);
        horn(cfg, &mut f, &h, 1.4, 0.32, 0.3, 1.5, 6);
        for j in (3..14).step_by(2) {
            // growth rings on the lower half
            f.add(
                Ring(q[j], (q[j + 1] - q[j - 1]).unit(), 1.4 - 1.08 * (j as f64 / (q.len() as f64 - 1.0)).powf(1.5) - 0.1, 0.32),
                0.12,
            );
        }
        // ears: ragged, laid back below the horns
        f.add(Ellipsoid(kk.p(v(sx * 2.35, 0.9, 0.25)), v(1.0, 2.2, 0.62), kk.r * rot(18.0, sx * 20.0, -sx * 38.0)), 0.3);
        horn(
            cfg,
            &mut f,
            &[kk.p(v(sx * 2.5, 1.2, 0.3)), kk.p(v(sx * 3.2, 2.0, 0.7)), kk.p(v(sx * 3.7, 2.7, 1.3))],
            0.85,
            0.3,
            0.3,
            1.8,
            6,
        );
        for j in 0..2 {
            // jaw spines
            let b = kk.p(v(sx * (1.2 - 0.1 * j as f64), -0.5 - 0.7 * j as f64, -1.95 - 0.25 * j as f64));
            horn(cfg, &mut f, &[b, b + kk.r * v(sx * 0.8, 0.5, -0.5), b + kk.r * v(sx * 1.5, 1.2, -0.7)], 0.7, 0.28, 0.2, 1.8, 6);
        }
    }
    // wings, then the axe in the fists
    for sx in [-1.0, 1.0] {
        wing(cfg, &mut f, sx, pp);
    }
    axe(cfg, &mut f, butt, head, v(0.0, -0.45, 0.9));
    for j in 0..8 {
        f.add(Ring(h_l + (h_r - h_l) * (0.2 + 0.085 * j as f64), (ax + ax.cross(UP) * 0.3).unit(), 0.85, 0.32), 0.08);
    }
    for (_, _, _, wr, hd) in arms.iter().copied() {
        fist(cfg, &mut f, hd, ax, wr, 0.88);
    }
    // the merlon: courses of dressed blocks, its top broken
    let (mx, my) = (-7.2, 0.6);
    let mm = rot(0.0, 0.0, 6.0);
    let ww = Local { c: pp(mx, my, 0.0), r: mm, s: 1.0 };
    for (lev, (z, n)) in [(1.2, 2), (4.1, 2), (7.0, 2)].into_iter().enumerate() {
        let off = if lev % 2 == 1 { 0.0 } else { 1.6 };
        for j in 0..n {
            let [x0, x1] = if j == 0 { [-6.2, off] } else { [off, 6.2] };
            let c = ww.p(v((x0 + x1) / 2.0, rng.uniform(-0.15, 0.15), z));
            f.add(
                Displace(
                    Cuboid(
                        c,
                        v((x1 - x0) / 2.0 - 0.12, 5.6, 1.72),
                        0.4,
                        mm * rot(rng.uniform(-1.0, 1.0), 0.0, rng.uniform(-1.2, 1.2)),
                    ),
                    stone.clone(),
                    0.3,
                ),
                0.06,
            );
        }
    }
    // what is left of the next course
    f.add(Displace(Cuboid(ww.p(v(-3.6, 3.0, 9.6)), v(2.4, 2.4, 1.9), 0.4, mm * rot(6.0, -9.0, 14.0)), stone.clone(), 0.3), 0.15);
    // broken corner
    f.sub(Displace(Cuboid(ww.p(v(6.6, -5.4, 8.6)), v(2.6, 2.4, 2.4), 0.3, rot(24.0, 30.0, 20.0)), stone.clone(), 0.3), 0.1);
    // fallen blocks and chips
    for (x, y, z, e, rot_) in [
        (13.8, 13.2, 1.4, v(3.2, 2.2, 1.9), v(12.0, -8.0, 35.0)),
        (5.6, 17.6, 1.0, v(2.3, 1.9, 1.6), v(-10.0, 14.0, -20.0)),
        (17.4, -7.4, 0.9, v(1.9, 1.6, 1.4), v(14.0, 10.0, 50.0)),
        (-17.6, -8.0, 0.8, v(1.8, 2.2, 1.4), v(8.0, -14.0, 25.0)),
    ] {
        f.add(
            Displace(
                Cuboid(pp(x, y, z), e, 0.4, {
                    let r = rot_;
                    rot(r[0], r[1], r[2])
                }),
                stone.clone(),
                0.3,
            ),
            0.15,
        );
    }
    for _ in 0..16 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(11.0, 20.5));
        let s = rng.uniform(0.6, 1.1);
        f.add(
            Displace(
                Cuboid(pp(r * a.cos(), r * a.sin(), 0.2), v(s, s * 0.8, s * 0.7), 0.2, {
                    let r = V3(std::array::from_fn(|_| rng.uniform(-30.0, 30.0)));
                    rot(r[0], r[1], r[2])
                }),
                stone.clone(),
                0.3,
            ),
            0.12,
        );
    }
    // the snapped standard: staff, finial and torn cloth over the rubble
    let (s0, s1) = (pp(-9.0, -15.6, 1.0), pp(12.6, -14.0, 1.6));
    let d = (s1 - s0).unit();
    f.add(Cone(s0, s1, 0.72, 0.72), 0.1);
    for g in [-1.0, 0.0, 1.0] {
        // splintered end
        horn(cfg, &mut f, &[s0, s0 - d * 1.2 + UP * 0.3 * g, s0 - d * (2.0 + 0.5 * g) + UP * 0.5 * g], 0.55, 0.3, 0.1, 1.8, 6);
    }
    f.add(Sphere(s1, 1.05), 0.1);
    f.add(Ellipsoid(s1 + d * 2.0, v(0.75, 0.55, 1.9), M3([d.cross(UP), UP, d])), 0.15);
    let (cx0, cx1) = (0.4, 10.6);
    let cloth = |p: V3| {
        let (_u, vv) = (p[0], -14.4 - p[1] + 0.074 * p[0]); // along the staff, away from it
        let top = hh
            + 0.95
            + 0.45
            + 0.55 * (1.25 * p[0] + 0.5 * vv).sin()
            + 0.3 * (0.9 * vv + 1.0).sin()
            + 0.5 * (-(vv / 1.0).powi(2)).exp();
        let hem = 5.0 + 0.9 * (2.1 * p[0]).sin() + 0.6 * (4.7 * p[0] + 1.0).sin();
        (0.8 * (p[2] - top)).max(hh - 0.5 - p[2]).max(0.8 * (cx0 - p[0]).max(p[0] - cx1).max((-0.9 - vv).max(vv - hem)))
    };
    f.add(Func(cloth, v(cx0 - 0.3, -22.0, hh - 0.6), v(cx1 + 0.3, -12.0, hh + 3.0)), 0.15);
    // dented shield leaning on the wall walk
    let ms = rot(-24.0, 14.0, 0.0);
    let sc = pp(16.4, 1.2, 1.7);
    let nrm = ms * UP;
    f.add(Cyl::new(sc, nrm, 3.9, 0.6, 0.2), 0.1);
    f.add(Ring(sc + nrm * 0.45, nrm.unit(), 3.7, 0.5), 0.06);
    f.add(Ellipsoid(sc + nrm * 0.5, v(1.35, 1.35, 1.0), ms), 0.1);
    for j in 0..8 {
        let t = 2.0 * PI * j as f64 / 8.0;
        f.add(Sphere(sc + ms * v(2.6 * t.cos(), 2.6 * t.sin(), 0.6), 0.42), 0.05);
    }
    f.sub(Cuboid(sc + ms * v(-1.6, -2.6, 0.9), v(0.35, 1.8, 0.6), 0.15, ms * rot(0.0, 0.0, 30.0)), 0.05); // axe cut
    if cfg.fdm {
        f.map(|_, d| d - GROW);
    }
    // trim to the base
    f.floor(hh - 0.6);
    f.map(|p, d| if p[2] < hh + 0.4 { d.max(p[0].hypot(p[1]) - (r_top - 0.2)) } else { d });
    f.within(r_b - 0.05);
    f.fill_voids();
    let head_top = kk.p(v(0.0, 0.3, 2.05))[2] - hh;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(largest(base.union(&f.to_solid()?)), &[("head_top", head_top)])
}

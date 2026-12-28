//! Knight (#1061), Medium, 25 mm base: the last one standing in the breach of a castle wall.
use crate::bases::{Style, base_dims, bevel_base, heightfield};
use crate::geom::{M3, Pair, UP, V3, basis, interp, linspace, modulo, rot, smoothstep, v};
use crate::kits::courtly::{self, Sheet};
use crate::kits::{common, plate, undead};
use crate::mesh::no_specks;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// waist; wound up to the right
const O: V3 = v(0.0, 0.2, 11.7);
/// waist; wound up to the right
const RT: M3 = M3([
    v(0.9396926207859084, -0.3420201433256687, 0.0),
    v(0.3386916268018251, 0.9305475967963663, 0.13917310096006544),
    v(-0.04760000393743934, -0.13077993598406573, 0.9902680687415704),
]);
const FRONT: V3 = v(-0.3386916268018251, -0.9305475967963663, -0.13917310096006544);
const HIP: Pair<V3> = Pair([v(-1.6, 0.9, 10.4), v(1.6, 0.0, 10.5)]);
const ANK: Pair<V3> = Pair([v(-3.9, 5.0, 1.35), v(2.9, -4.3, 1.35)]);
const TOE: Pair<V3> = Pair([v(-0.7071067811865476, -0.7071067811865476, 0.0), v(0.11914522061843064, -0.9928768384869221, 0.0)]);
const KNEE: Pair<V3> = Pair([
    v(-3.725700170080064, 1.6844956366228396, 5.608761602357767),
    v(2.5185221182886988, -3.563595272966037, 6.685933161478609),
]);
const SH: Pair<V3> = Pair([
    v(-3.7158036040078235, 0.9551800034719775, 16.771243115726016),
    v(3.33189105188649, -1.609971071470538, 16.771243115726016),
]);
/// from the pommel to the point of the sword
const AX: V3 = v(-0.2575899292536977, 0.4557360286796191, 0.8520282275314617);
const HAND: Pair<V3> = Pair([v(-4.4, -3.7, 17.9), v(-3.6916276945523316, -4.953274078868953, 15.55692237428848)]);
const EL: Pair<V3> = Pair([
    v(-7.685670689043409, -1.046743623196704, 16.076651782540246),
    v(0.9670285815261069, -4.395088217874555, 14.14435370482815),
]);
/// along AX from the right hand
const GUARD: f64 = 1.5;
/// along AX from the right hand
const BLADE: f64 = 14.2;
const HC: V3 = v(-0.6197150105336893, -1.502652997938395, 20.2813417409127);
const RH: M3 = M3([
    v(0.9975640502598242, 0.0697564737441253, 0.0),
    v(-0.06937434048221469, 0.9920992900156518, 0.10452846326765347),
    v(0.007291537003443835, -0.10427383718471565, 0.9945218953682733),
]);
fn w_(x: f64, y: f64, z: f64) -> V3 {
    O + RT * v(x, y, z)
}

/// Signed distance (roughly) to the badge: a tower with three merlons, a wider foot and a door.
fn tower(u: f64, vv: f64) -> f64 {
    let box_ = |cx: f64, cy: f64, a: f64, b: f64| ((u - cx).abs() - a).max((vv - cy).abs() - b);
    let d = box_(0.0, -0.05, 0.62, 0.95).min(box_(0.0, -0.95, 0.9, 0.24));
    let mut d = d.min(box_(0.0, 0.75, 0.9, 0.2));
    for x in [-0.68, 0.0, 0.68] {
        d = d.min(box_(x, 1.08, 0.2, 0.26));
    }
    let door = (if vv > -0.55 { u.hypot(vv + 0.55) } else { u.abs() }) - 0.25;
    d.max(-door)
}

fn mail(cfg: &Cfg, _q: f64, g: f64, w: f64, n: f64) -> f64 {
    let p = cfg.pick(0.62, 0.95);
    cfg.pick(0.1, 0.07) * (2.0 * PI * w / (1.6 * p)).cos() * ((n / p).round_ties_even() * g + PI * (w / (0.8 * p)).floor()).cos()
}

fn trunk(cfg: &Cfg, f: &mut Field) {
    let cfg = *cfg;
    f.add(Ellipsoid(v(0.0, 0.4, 10.5), v(2.8, 2.0, 1.9), M3::ID), 0.0);
    let skirt = [[0.0, 2.4, 1.9, 1.9], [0.45, 3.0, 2.35, 2.4], [1.0, 3.45, 2.6, 2.9]];
    let relief = move |q: f64, g: f64, w: f64| mail(&cfg, q, g, w, 18.0);
    f.add(plate::shell(v(0.0, 0.35, 11.8), v(0.0, 0.5, 7.9), v(0.0, -1.0, 0.0), &skirt, [0.0, 0.28], 0.4, relief), 0.15);
    // surcoat over the breastplate: the fold lines hang from the shoulders into the belt, the badge stands proud
    let rows = [
        [0.0, 2.4, 1.9, 1.75],
        [0.16, 2.5, 2.1, 1.85],
        [0.4, 3.05, 2.65, 2.1],
        [0.6, 3.35, 2.75, 2.25],
        [0.78, 3.0, 2.3, 1.95],
        [0.9, 2.2, 1.6, 1.55],
        [1.0, 1.6, 1.3, 1.3],
    ];
    let coat = move |q: f64, g: f64, w: f64| {
        let a = g.abs();
        let d = tower(g * 2.55 / 1.12, (w - 3.75) / 1.12);
        let quiet = smoothstep(0.15, 0.7, d);
        let fold = cfg.pick(0.17, 0.12) * (8.5 * g + 1.2 * (1.1 * w).sin()).sin() * smoothstep(5.0, 0.6, w) * quiet;
        fold + cfg.pick(0.26, 0.26) * smoothstep(0.07, -0.07, d) * f64::from(a < 1.2)
            + plate::rim(q, 0.86 - 0.03 * g.cos(), 0.04, 0.24)
    };
    f.add(plate::shell(w_(0.0, 0.0, 0.0), w_(0.0, 0.0, 6.5), FRONT, &rows, [0.0, 0.28], 0.15, coat), 0.05);
    // sword belt with a round buckle and its hanging tongue
    let belt = [[0.0, 3.05, 2.6, 2.55], [1.0, 2.95, 2.5, 2.4]];
    let studs = |_: f64, g: f64, _: f64| 0.12 * (1.0 - ((modulo(g * 8.0 / PI, 1.0) - 0.5) / 0.24).powi(2)).clamp(0.0, 1.0).sqrt();
    f.add(plate::shell(w_(0.0, 0.0, -0.5), w_(0.0, 0.0, 0.55), FRONT, &belt, [0.0, 0.28], 0.14, studs), 0.04);
    f.add(Ring(w_(0.0, -2.68, 0.0), FRONT.unit(), 0.7, cfg.pick(0.31, 0.44)), 0.04);
    // gorget
    f.add(Cone(w_(0.0, 0.1, 5.6), HC + v(0.0, 0.2, -1.0), 1.1, 1.1), 0.2);
    let gorget = [[0.0, 1.95, 1.75, 1.8], [1.0, 1.5, 1.4, 1.5]];
    let lames = |_: f64, _: f64, w: f64| 0.18 * plate::lap(1.0 - modulo(w / 0.55, 1.0));
    f.add(plate::shell(w_(0.0, 0.1, 5.5), w_(0.0, -0.15, 7.15), FRONT, &gorget, [0.0, 0.28], 0.12, lames), 0.06);
}

fn legs(cfg: &Cfg, f: &mut Field) {
    let cfg = *cfg;
    for s in [-1.0, 1.0] {
        let (h, k, a, t) = (HIP[s], KNEE[s], ANK[s], TOE[s]);
        let bend = ((k - h).unit() - (a - k).unit()).unit();
        let fr = (bend + t * 0.4).unit();
        let cu = move |q: f64, g: f64, _: f64| {
            plate::rim(q, 0.72, 0.05, 0.24) - cfg.pick(0.12, 0.06) * (1.0 - (3.0 * g).sin().abs()) * smoothstep(0.75, 0.65, q)
        };
        let thigh = [[0.0, 1.75, 1.7, 1.85], [0.35, 1.65, 1.6, 1.7], [0.7, 1.3, 1.3, 1.3], [1.0, 1.12, 1.15, 1.1]];
        f.add(plate::shell(h, k, fr, &thigh, [0.22, 0.28], 0.12, cu), 0.12);

        let gr = |q: f64, g: f64, _: f64| {
            plate::rim(q, 0.2, 0.045, 0.2) + plate::rim(q, 0.92, 0.05, 0.2) - 0.14 * (-((g.abs() - 1.6) / 0.09).powi(2)).exp()
        };
        let shin = [
            [0.0, 1.05, 1.05, 1.05],
            [0.2, 1.22, 1.15, 1.35],
            [0.42, 1.28, 1.15, 1.55],
            [0.75, 0.98, 0.95, 1.05],
            [1.0, 1.0, 1.0, 0.98],
        ];
        f.add(plate::shell(k, a, t, &shin, [0.3, 0.22], 0.12, gr), 0.08);
        f.add(plate::dome(k + fr * 0.2, fr, UP, v(1.4, 1.5, 1.45), 2.0, 0.26, [0.7, 1.7], 0.1), 0.06);
        f.add(Cone(k + fr * 1.2, k + fr * 1.85, 0.6, cfg.pick(0.36, 0.54)), 0.2);
        let o = t.cross(UP).unit() * (if t.cross(UP)[0] * s > 0.0 { 1.0 } else { -1.0 });
        for g in [-0.8_f64, 0.0, 0.8] {
            // fluted wing on the outer side
            let e = (-fr * g.cos() + fr.cross(o) * g.sin()).unit();
            let p = k + o * 1.1 - fr * 0.1;
            f.add(Cone(p, p + e * 1.4 + o * 0.35, cfg.pick(0.44, 0.54), cfg.pick(0.33, 0.53)), 0.22);
        }

        let sab = move |p: V3| {
            let (x, y, z) = (p[0] - a[0], p[1] - a[1], p[2]);
            let (q, u) = (x * t[0] + y * t[1], x * t[1] - y * t[0]);
            let w = interp(q, &[-1.3, -0.6, 0.6, 1.9, 2.9, 3.9], &[0.6, 0.95, 1.0, 1.12, 0.8, 0.12]);
            let hh = interp(q, &[-1.3, -0.4, 0.8, 1.8, 2.8, 3.9], &[1.2, 1.55, 1.45, 0.98, 0.72, 0.42]);
            let hh = hh
                + cfg.pick(0.18, 0.14)
                    * plate::lap(1.0 - modulo(q / 0.62, 1.0))
                    * smoothstep(0.3, 0.7, q)
                    * smoothstep(3.4, 3.1, q);
            let kk = ((u / w.max(0.1)).powi(2) + z.max(0.0).powi(2) / hh.powi(2)).sqrt();
            smax(smax((kk - 1.0) * w.min(hh) * 0.8, -1.35 - q, 0.3), -0.35 - z, 0.1)
        };
        f.add(Func(sab, a + v(-4.4, -4.4, -a[2] - 0.4), a + v(4.4, 4.4, -a[2] + 2.0)), 0.08);
    }
}

fn arms(cfg: &Cfg, f: &mut Field) {
    let cfg = *cfg;
    for s in [-1.0, 1.0] {
        let (sh, e, h) = (SH[s], EL[s], HAND[s]);
        let wr = e + (h - e) * 0.78;
        let bd = ((e - sh).unit() - (h - e).unit()).unit();
        let out = (bd + v(0.4 * s, -0.1, 0.3)).unit();
        f.add(Cone(sh, e, 1.15, 1.0), 0.2);
        let sleeve = [[0.2, 1.2, 1.2, 1.2], [1.0, 1.05, 1.05, 1.05]];
        let links = move |q: f64, g: f64, w: f64| mail(&cfg, q, g, w, 7.5);
        f.add(plate::shell(sh, e, out, &sleeve, [0.0, 0.28], 0.12, links), 0.05);
        let band = [[0.5, 1.32, 1.32, 1.32], [0.8, 1.18, 1.18, 1.18]];
        let rims = |q: f64, _: f64, _: f64| plate::rim(q, 0.55, 0.05, 0.16) + plate::rim(q, 0.76, 0.05, 0.16);
        f.add(plate::shell(sh, e, out, &band, [0.15, 0.28], 0.12, rims), 0.04);
        f.add(plate::dome(e + bd * 0.1, bd, UP, v(1.3, 1.3, 1.35), 1.0, 0.18, [0.85, 1.75], 0.12), 0.06);
        f.add(Cone(e + bd * 1.0, e + bd * 1.7, 0.58, cfg.pick(0.36, 0.54)), 0.15);
        let fore = [[0.1, 1.0, 1.0, 1.0], [0.4, 1.08, 1.08, 1.05], [1.0, 0.78, 0.78, 0.78]];
        let flutes =
            move |q: f64, g: f64, _: f64| plate::rim(q, 0.3, 0.05, 0.18) - cfg.pick(0.1, 0.05) * (1.0 - (2.5 * g).sin().abs());
        f.add(plate::shell(e, wr, out, &fore, [0.2, 0.28], 0.12, flutes), 0.06);
        let cuff = [[0.5, 1.36, 1.36, 1.3], [0.76, 1.0, 1.0, 0.98], [1.0, 0.84, 0.84, 0.84]];
        let pleats = move |q: f64, g: f64, _: f64| {
            plate::rim(q, 0.56, 0.06, 0.14) - cfg.pick(0.12, 0.06) * (1.0 - (4.0 * g).sin().abs()) * smoothstep(1.0, 0.8, q)
        };
        f.add(plate::shell(e, wr, out, &cuff, [0.12, 0.28], 0.3, pleats), 0.04);
        let up = (v(s * 0.75, 0.0, 0.8) + (e - sh).unit() * 0.2).unit();
        let up = (rot(0.0, 0.0, -20.0) * up).unit();
        let c = sh + up * 0.05;
        f.add(plate::dome(c, up, FRONT, v(2.05, 2.2, 1.75), cfg.choose(3.0, 2.0), 0.25, [0.55, 1.95], 0.2), 0.05);
        f.add(Ellipsoid(c + up * 1.75, v(0.62, 0.62, 0.45), basis(up, FRONT)), 0.08); // rosette
        for g in common::arange(0.0, 6.0, 1.0).map(|t| t * PI / 3.0) {
            f.add(Sphere(c + up * 1.62 + basis(up, FRONT) * v(0.72 * g.cos(), 0.72 * g.sin(), 0.0), cfg.pick(0.34, 0.44)), 0.05);
        }
    }
}

fn sword(cfg: &Cfg, f: &mut Field) {
    let e = AX.cross(v(0.45, -1.0, 0.0)).unit(); // across the blade: the flat is seen from the front
    let e = (e - AX * e.dot(AX)).unit();
    let n = AX.cross(e);
    let rr = M3([e, n, AX]);
    let o = HAND[-1.0] + AX * GUARD;
    let p = |u: f64, vv: f64, q: f64| o + rr * v(u, vv, q);
    let cf = *cfg;
    let blade = move |x: V3| {
        let V3([u, vv, q]) = rr.inv(x - o);
        let au = u.abs();
        let wd = interp(q, &[0.0, 2.2, 2.3, BLADE - 2.4, BLADE], &[0.75, 0.75, 1.1, 0.85, cf.pick(0.0, 0.3)]);
        let th = cf.pick(0.48, 0.7)
            * interp(q, &[BLADE - 2.6, BLADE], &[1.0, cf.pick(0.6, 0.8)])
            * (1.0 - cf.pick(0.36, 0.3) * ((au / wd.max(0.3) - 0.35) / 0.65).clamp(0.0, 1.2));
        let ful = cf.pick(0.2, 0.14) * smoothstep(0.36, 0.24, au) * smoothstep(2.4, 3.0, q) * smoothstep(9.6, 8.6, q);
        let mut d = smax((vv.abs() - th + ful) * 0.9, (au - wd) * 0.9, 0.1);
        for (s, z0, r) in [(-1.0, 6.1, 0.26), (1.0, 8.2, 0.3), (1.0, 9.4, 0.2)] {
            // nicks
            d = d.max(r * 1.3 - (u - s * (wd + 0.35 * r)).hypot((q - z0) * 0.8));
        }
        d.max((q - BLADE).max(-q))
    };
    let mut c = Vec::new();
    for a in [-1.3, 1.3] {
        for b in [-0.9, 0.9] {
            for q in [0.0, BLADE] {
                c.push(p(a, b, q));
            }
        }
    }
    let (lo, hi) = c.iter().fold((c[0], c[0]), |(lo, hi), q| (lo.min(*q), hi.max(*q)));
    f.add(Func(blade, lo, hi), 0.02);
    for s in [-1.0, 1.0] {
        f.add(Cone(p(s * 0.7, 0.0, 1.95), p(s * 1.45, 0.0, 2.45), cfg.pick(0.42, 0.54), cfg.pick(0.3, 0.52)), 0.1); // parrying lugs
        let q = undead::spline(&[p(0.0, 0.0, 0.0), p(s * 1.6, 0.0, 0.05), p(s * 3.0, 0.0, 0.55)], 5);
        f.add(Tube::new(&q, &linspace(0.6, cfg.pick(0.42, 0.56), q.len()).collect::<Vec<_>>(), false), 0.08);
        f.add(Ellipsoid(q[q.len() - 1], v(0.66, 0.5, 0.6), rr), 0.06);
    }
    f.add(Ellipsoid(p(0.0, 0.0, 0.0), v(0.95, 0.75, 0.62), rr), 0.08);
    let end = -(GUARD + 2.75 + 1.5);
    f.add(Cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, end), cfg.pick(0.52, 0.56), cfg.pick(0.52, 0.56)), 0.03);
    f.add(Ellipsoid(p(0.0, 0.0, end - 0.6), v(0.95, 0.72, 0.9), rr), 0.06);
    f.add(Ring(p(0.0, 0.0, end + 0.15), AX.unit(), 0.45, 0.3), 0.05);
    for s in [-1.0, 1.0] {
        // gauntlets: fingers running on from the forearm and round the grip
        let (h, el) = (HAND[s], EL[s]);
        let fo = h - el;
        let ft = (fo - AX * fo.dot(AX)).unit();
        let bck = AX.cross(ft);
        let bck = bck * (if bck.dot(v(0.2 * s, -1.0, 0.1)) > 0.0 { 1.0 } else { -1.0 });
        let det = bck.dot(ft.cross(AX));
        let m = M3([if det > 0.0 { bck } else { -bck }, ft, AX]);
        f.add(Ellipsoid(h + bck * 0.8 - ft * 0.4, v(0.58, 1.05, 1.1), m), 0.15);
        f.add(Cone(el + (h - el) * 0.74, h + bck * 0.7 - ft * 0.55, 0.78, 0.72), 0.2);
        for i in 0..4 {
            let z = 0.88 - 0.58 * i as f64;
            let q = [0.3_f64, 1.25, 2.25, 3.2]
                .into_iter()
                .map(|g| h + AX * z + bck * (0.88 * g.cos()) + ft * (0.95 * g.sin()))
                .collect::<Vec<_>>();
            f.apply_ops(&plate::finger(&q, cfg.pick(0.33, 0.42)));
        }
        f.apply_ops(&plate::finger(
            &[h + AX * 0.85 - ft * 0.7 + bck * 0.3, h + AX * 0.95 - ft * 0.88 - bck * 0.45, h + AX * 0.55 - bck * 1.0],
            cfg.pick(0.36, 0.5),
        ));
    }
}

fn helm(cfg: &Cfg, f: &mut Field) -> f64 {
    let p = |x: f64, y: f64, z: f64| HC + RH * v(x, y, z);
    let fr = RH * v(0.0, -1.0, 0.0);
    let rows =
        [[0.0, 1.65, 2.05, 1.75], [0.22, 1.78, 2.1, 1.85], [0.6, 1.8, 1.95, 1.9], [0.84, 1.5, 1.5, 1.6], [1.0, 0.8, 0.8, 0.85]];
    let rims = |q: f64, _: f64, _: f64| plate::rim(q, 0.045, 0.05, 0.18) + plate::rim(q, 0.72, 0.035, 0.14);
    f.add(plate::shell(p(0.0, 0.0, -2.1), p(0.0, 0.0, 2.15), fr, &rows, [0.3, 0.18], 0.35, rims), 0.05);
    for s in [-1.0, 1.0] {
        f.sub(Cuboid(p(s * 0.98, -1.75, 0.45), v(0.72, 0.8, cfg.pick(0.23, 0.27)), 0.05, RH * rot(0.0, 0.0, s * 28.0)), 0.04); // sights
        for i in 0..cfg.choose(3, 0) {
            // breaths
            for j in 0..2 {
                let x = 0.62 + 0.5 * j as f64;
                f.sub(
                    Cone(p(s * x, -2.6, -0.45 - 0.45 * i as f64), p(s * x * 0.85, -1.45, -0.45 - 0.45 * i as f64), 0.13, 0.13),
                    0.03,
                );
            }
        }
    }
    f.add(
        Tube::new(
            &[p(0.0, -2.32, -1.7), p(0.0, -2.38, -0.6), p(0.0, -2.28, 0.55), p(0.0, -2.0, 1.35)],
            &vec![cfg.pick(0.3, 0.42); 4],
            false,
        ),
        0.04,
    ); // cross
    let g = linspace(-1.05, 1.05, 11).collect::<Vec<_>>();
    f.add(
        Tube::new(
            &g.iter()
                .copied()
                .map(|a| p(1.93 * a.sin(), -(2.02 + 0.2 * (-(a / 0.2).powi(2)).exp()) * a.cos(), 0.95))
                .collect::<Vec<_>>(),
            &vec![cfg.pick(0.29, 0.42); 11],
            false,
        ),
        0.04,
    );
    // twisted wreath
    let n = 72;
    for ph in [0.0, PI] {
        let mut q: Vec<V3> = Vec::new();
        for a in linspace(0.0, 2.0 * PI, n + 1) {
            let t = 5.0 * a + ph;
            let r = 1.32 + 0.24 * t.cos();
            q.push(p(r * a.sin(), -r * a.cos(), 1.72 + 0.24 * t.sin()));
        }
        f.add(Tube::new(&q, &vec![0.36; q.len()], false), 0.05);
    }
    f.add(Ellipsoid(p(0.0, 0.0, 1.9), v(1.15, 1.15, 0.75), RH), 0.1);
    // crest: two wings, each a stack of feathers fanned back from an upright leading edge
    for s in [-1.0, 1.0] {
        let base = p(s * 0.62, -0.1, 2.05);
        for (i, (a, ln)) in [(-14.0_f64, 4.7), (6.0, 4.5), (25.0, 3.9), (43.0, 3.1), (62.0, 2.3)].into_iter().enumerate() {
            let t = a.to_radians();
            let d = RH * v(s * (0.3 + 0.95 * t.sin().max(0.0)), 0.75 * t.sin(), t.cos()).unit();
            let bow = RH * v(0.0, 1.0, 0.0) * (0.32 + 0.1 * i as f64);
            let q = undead::spline(&[base, base + d * ln * 0.5 - bow * 0.35, base + d * ln + bow], 6);
            let r = linspace(0.0, 1.0, q.len())
                .map(|w| {
                    interp(w, &[0.0, 0.55, 0.85, 1.0], &[0.42, cfg.pick(0.5, 0.6), cfg.pick(0.44, 0.56), cfg.pick(0.3, 0.52)])
                })
                .collect::<Vec<_>>();
            f.add(Tube::new(&q, &r, false), cfg.pick(0.07, 0.1));
        }
        let q = undead::spline(
            &[base - RH * v(0.0, 0.25, 0.2), base + RH * v(s * 0.45, -0.75, 1.5), base + RH * v(s * 0.85, -0.85, 3.0)],
            6,
        );
        f.add(Tube::new(&q, &linspace(0.6, if !cfg.fdm { 0.42 } else { 0.54 }, q.len()).collect::<Vec<_>>(), false), 0.12);
    }
    p(0.0, 0.0, 0.0)[2]
}

/// Torn cloth from under the wreath, over the back of the helm and away to the left on the wind.
fn mantling(cfg: &Cfg, f: &mut Field) {
    let (nu, nv) = (90, 150);
    let c = undead::spline(
        &[
            HC + v(0.0, 1.35, 1.75),
            HC + v(0.25, 2.1, 0.9),
            HC + v(0.8, 2.75, -0.5),
            HC + v(2.1, 3.7, -1.5),
            HC + v(4.0, 4.9, -1.6),
            HC + v(6.0, 5.6, -0.9),
        ],
        24,
    );
    let s = linspace(0.0, 1.0, c.len()).collect::<Vec<_>>();
    let cx: [Vec<f64>; 3] = std::array::from_fn(|i| c.iter().map(|p| p[i]).collect());
    let mut pts = Vec::with_capacity(nu * nv);
    for u in linspace(-1.0, 1.0, nu) {
        let hem = interp(
            u,
            &[-1.0, -0.8, -0.62, -0.5, -0.25, -0.08, 0.05, 0.3, 0.48, 0.6, 0.85, 1.0],
            &[0.6, 0.72, 0.5, 0.5, 0.86, 0.9, 0.62, 0.98, 0.96, 0.66, 0.84, 0.7],
        );
        for vv in linspace(0.0, 1.0, nv) {
            let vv = vv * hem;
            let cc = V3(std::array::from_fn(|i| interp(vv, &s, &cx[i])));
            // across: round the back of the helm at first, then a hanging, waving band
            let wrap = v(1.75 * (1.35 * u).sin(), 1.75 * ((1.35 * u).cos() - 1.0), 0.0);
            let band = v(-0.55 * u, 0.75 * u, -1.75 * u);
            let m = smoothstep(0.12, 0.6, vv);
            let w = 0.42 * (6.2 * u + 5.5 * vv).sin() * (2.0 * vv).clamp(0.0, 1.0);
            pts.push(cc + wrap * (1.0 - m) + band * m + v(-0.6 * w, 0.8 * w, 0.25 * w));
        }
    }
    f.add(Sheet::new(pts, cfg.pick(0.8, 1.25)), 0.06);
}

fn skirt(cfg: &Cfg, f: &mut Field) {
    let (nu, nv) = (330, 130);
    let slit: f64 = 0.14; // over the leading leg; g runs to the left from the front
    let mut pts = Vec::with_capacity(nu * nv);
    for u in linspace(0.0, 1.0, nu) {
        for vv in linspace(0.0, 1.0, nv) {
            let (lo, hi) = (slit + 0.12 + 0.55 * vv.powf(0.8), slit + 2.0 * PI - 0.12 - 0.5 * vv.powf(0.8));
            let g = lo + (hi - lo) * u;
            let hem = 1.0
                - 0.05 * (5.0 * g + 1.0).sin()
                - 0.12 * (-((g - 4.4) / 0.09).powi(2)).exp()
                - 0.1 * (-((g - 2.2) / 0.08).powi(2)).exp();
            let q = vv * hem;
            let back = 0.5 - 0.5 * g.cos();
            let rx = interp(q, &[0.0, 0.2, 0.5, 1.0], &[2.4, 3.05, 3.55, 4.1]);
            let ry = interp(q, &[0.0, 0.2, 0.5, 1.0], &[1.95, 2.6, 3.2, 3.9]) + back * q * 1.9;
            let fold = (11.0 * g + 0.8 * (2.0 * g).sin() + 1.1 * q).sin() * cfg.pick(0.46, 0.42) * (1.6 * q).clamp(0.06, 1.0);
            let x = (rx + fold) * g.sin() + 1.9 * q.powf(1.6) * (0.35 + 0.65 * back); // the wind takes it back and to the left
            let y = -(ry + fold) * g.cos() + 0.35;
            let z = 11.3 - (6.7 - 1.5 * back * g.sin().clamp(0.0, 1.0)) * q;
            pts.push(v(x, y, z));
        }
    }
    f.add(Sheet::new(pts, cfg.pick(0.84, 1.3)), 0.06);
}

/// Heater shield leaning against a fallen block, its tower badge and three arrows to the front.
fn shield(cfg: &Cfg, f: &mut Field) {
    let n = v(-0.35, -1.0, 0.5).unit();
    let up = (UP - n * n[2]).unit();
    let sd = up.cross(n);
    let c = v(-6.1, -5.6, 3.15);
    let mut r = M3([sd, n, up]);
    if sd.dot(n.cross(up)) < 0.0 {
        r.0[0] = -r.0[0];
    }
    let cf = *cfg;
    let face = move |p: V3| {
        let V3([u, w, vv]) = r.inv(p - c);
        let au = u.abs();
        let half = 2.65 * (1.0 - ((0.6 - vv) / 4.35).clamp(0.0, 1.0).powf(1.75)).clamp(0.0, 1.0).sqrt();
        let e = ((au - half) * interp(vv, &[-3.8, -2.4, 0.5], &[0.45, 0.7, 1.0])).max(vv - 2.75);
        let k = w + 0.075 * u * u;
        let rel = cf.pick(0.26, 0.24) * smoothstep(-0.62, -0.5, e)
            + 0.24 * smoothstep(0.07, -0.07, tower(u / 1.28, (vv - 0.55) / 1.28));
        smax((k - 0.42 - rel).max(-k - cf.pick(0.4, 0.6)) * 0.9, e, 0.15)
    };
    f.add(Func(face, c - V3::splat(4.4), c + V3::splat(4.4)), 0.04);
    let p = |u: f64, vv: f64| c + r * v(u, 0.3 - 0.075 * u * u, vv);
    courtly::arrow(cfg, f, p(1.75, 1.75), n + v(0.25, 0.1, 0.3), 3.3);
    courtly::arrow(cfg, f, p(-0.5, -2.35), n + v(-0.35, 0.2, 0.55), 3.0);
    f.add(Cone(p(-1.7, 1.7), p(-1.7, 1.7) + n * 1.5 + v(0.0, 0.0, 0.2), cfg.pick(0.34, 0.54), cfg.pick(0.34, 0.54)), 0.05); // snapped shaft
}

fn ground(cfg: &Cfg, f: &mut Field, seed: u64) {
    let height = heightfield(Style::Flagstone, seed);
    let fl = move |p: V3| {
        let h = height(p[0], p[1]) + 0.12;
        p[2] - h.max(0.02) * ((11.4 - p[0].hypot(p[1])) / 0.8).clamp(0.0, 1.0)
    };
    f.add(Func(fl, v(-12.0, -12.0, -0.7), v(12.0, 12.0, 1.0)), 0.05);
    courtly::block(f, v(-6.0, -2.9, 1.2), v(1.9, 1.3, 1.6), rot(6.0, -7.0, 24.0), 1); // holds up the shield
    courtly::block(f, v(6.6, 4.6, 1.3), v(2.2, 1.6, 1.6), rot(-9.0, 12.0, 38.0), 2);
    courtly::block(f, v(5.0, 7.6, 0.7), v(1.4, 1.2, 1.1), rot(14.0, 5.0, -20.0), 3);
    courtly::block(f, v(8.6, 1.3, 0.5), v(1.0, 0.9, 0.8), rot(-12.0, 10.0, 15.0), 4);
    let mut rng = Rng::new(seed);
    for _ in 0..16 {
        let (a, r) = (rng.uniform(-0.3, 2.3), rng.uniform(5.5, 10.2));
        let s = rng.uniform(0.35, 0.65);
        let [x, y, z] = std::array::from_fn(|_| rng.uniform(-40.0, 40.0));
        f.add(Cuboid(v(r * a.cos(), r * a.sin(), 0.25 + 0.3 * s), v(s, s * 0.8, s * 0.8), 0.1, rot(x, y, z)), 0.06);
    }
    courtly::arrow(cfg, f, v(7.4, -4.6, 0.2), v(0.12, -0.25, 1.0), 5.6);
    courtly::arrow(cfg, f, v(-1.8, -8.6, 0.2), v(-0.2, -0.05, 1.0), 4.6);
    courtly::arrow(cfg, f, v(-8.0, 5.6, 0.2), v(-0.12, 0.3, 1.0), 5.2);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1061;
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, -0.7), v(r_top, r_top, 34.5), cfg.vox(cfg.pick(0.085, 0.088)));
    ground(cfg, &mut f, seed);
    trunk(cfg, &mut f);
    legs(cfg, &mut f);
    skirt(cfg, &mut f);
    arms(cfg, &mut f);
    let mut bow = Vec::<Op>::new(); // crossbow on the back, muzzle up
    courtly::crossbow(cfg, &mut bow, w_(0.0, 3.0, 0.2), RT * UP, 0.98);
    f.apply_ops(&bow);
    let helm = helm(cfg, &mut f);
    mantling(cfg, &mut f);
    sword(cfg, &mut f);
    shield(cfg, &mut f);
    courtly::arrow(cfg, &mut f, SH[1.0] + v(1.6, -0.6, 1.36), v(0.75, -0.9, 0.55), 3.9);
    if cfg.fdm {
        f.map(|_, d| d - 0.06); // grow every surface a little, as the roster's FDM_GROW does
    }
    f.map(|p, d| d.max(-0.55 - p[2]));
    f.map(|p, d| d.max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.12)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    let m = bevel_base(DIAM, cfg).union(&f.to_solid()?.translate(0.0, 0.0, h));
    let m = common::one_piece(m, 0.05)?;
    figure(no_specks(&m.simplify(cfg.vox(0.004)), 60)?, &[("helm", helm)])
}

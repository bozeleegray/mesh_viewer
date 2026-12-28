//! Nightmare, Large, 50 mm base: a gaunt fiend-horse launching into a charge off its hind legs, screaming, its
//! mane, tail and fetlocks streaming fire, over ground that splits and burns where its hooves strike.
use crate::bases::{Stones, base_dims, bevel_base};
use crate::geom::{M3, Pair, V3, linspace, rot, v};
use crate::kits::loft::muscle;
use crate::kits::monster::loft::{Loft, cord};
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Sphere};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// A row of a loft: center and three sizes.
fn at6(c: V3, a: f64, b: f64, d: f64) -> [f64; 6] {
    [c[0], c[1], c[2], a, b, d]
}

/// One tongue of flame: a flat blade from p0 leaving along d0 and curling toward `bend`, L long, w its
/// half width near the root. `side` is the direction it is broad in.
fn tongue(cfg: &Cfg, p0: V3, d0: V3, ll: f64, w: f64, side: V3, bend: V3, t: f64, wob: f64) -> Loft {
    let (p0, d0, bend, side) = (p0, d0.unit(), bend.unit(), side.unit());
    let t = t.max(cfg.pick(0.34, 0.52));
    let tip = cfg.pick(0.26, 0.56);
    let mut rows = Vec::new();
    for u in linspace(0.0, 1.0, 8) {
        let p = p0 + (d0 * (u - 0.45 * u * u) + bend * 0.6 * u * u) * ll + side * ll * wob * (2.0 * PI * u * 0.95).sin();
        let prof = if u < 0.35 { 0.7 + 0.86 * u } else { 1.0 - ((u - 0.35) / 0.65).powf(1.7) };
        let hw = tip.max(w * prof);
        let th = tip.max(t * (1.0 - 0.35 * u));
        rows.push([p[0], p[1], p[2], th, hw, hw]);
    }
    Loft::new(&rows, Some(side), 12).blade(0.0)
}

/// Pastern and hoof from the fetlock to the middle of the sole at `toe`. Returns the hoof axis.
fn hoof(cfg: &Cfg, f: &mut Field, fet: V3, toe: V3, r: f64, flat: bool) -> V3 {
    let ax = (toe - fet).unit();
    f.add(Cone(fet, fet + (toe - fet) * 0.62, 0.92, 0.95), 0.3);
    let c = fet + (toe - fet) * 0.55;
    let n = if flat { v(0.0, 0.0, 1.0) } else { -ax }; // normal of the flat sole
    let ll = (toe - c).len();
    let horn = move |p: V3| {
        let d = vec![p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        let t = (0..3).map(|i| d[i] * ax[i]).sum::<f64>();
        let q = (d.iter().copied().map(|vv| vv * vv).sum::<f64>() - t * t).max(0.0).sqrt();
        let ring = 0.05 * (t.clamp(0.0, ll) * 2.0 * PI / 0.62).sin();
        let sole = -((p[0] - toe[0]) * n[0] + (p[1] - toe[1]) * n[1] + (p[2] - toe[2]) * n[2]);
        let frog = cfg.pick(0.45, 0.2) * (1.0 - q / (0.62 * r)).clamp(0.0, 1.0); // hollow under the foot
        ((q - r * (0.86 + 0.4 * t / ll)) * 0.93 + ring).max(sole + frog).max(-t - 0.2)
    };
    let m = r * 1.6;
    f.add(Func(horn, c.min(toe) - V3::splat(m), c.max(toe) + V3::splat(m)), 0.08);
    f.add(Ellipsoid(c + ax * 0.05, V3::splat(r * 0.98), M3::ID), 0.12); // coronet
    ax
}

/// Head in the frame L (x its left, -y toward the muzzle, z the forehead side).
fn head(cfg: &Cfg, f: &mut Field, ll: &Local) {
    let up = ll.r.0[2];
    let row = |y: f64, z: f64, w: f64, a: f64, b: f64| at6(ll.p(v(0.0, y, z)), w * ll.s, a * ll.s, b * ll.s);
    f.add(
        Loft::new(
            &[
                row(0.9, -0.5, 1.2, 1.3, 1.5),
                row(-1.0, 0.0, 1.7, 1.45, 1.6),
                row(-2.8, 0.0, 1.72, 1.35, 1.6),
                row(-5.0, 0.0, 1.28, 1.1, 1.15),
                row(-7.4, -0.1, 1.02, 0.92, 0.92),
                row(-9.0, -0.2, 1.06, 0.95, 0.9),
                row(-10.1, -0.4, 0.85, 0.7, 0.7),
            ],
            Some(up),
            16,
        ),
        0.8,
    );
    // lower jaw, swung open about the hinge below the ear
    let jt = Local { c: ll.p(v(0.0, -1.4, -1.3)), r: ll.r * rot(27.0, 0.0, 0.0), s: ll.s };
    let fat = cfg.pick(0.0, 0.2);
    let jr = |y: f64, z: f64, w: f64, a: f64, b: f64| at6(jt.p(v(0.0, y, z)), w * ll.s + fat, a * ll.s + fat, b * ll.s + fat);
    f.add(
        Loft::new(
            &[
                jr(0.4, -0.3, 1.25, 1.0, 1.2),
                jr(-1.5, -0.55, 1.2, 0.85, 1.15),
                jr(-3.6, -0.35, 0.85, 0.55, 0.75),
                jr(-6.0, -0.2, 0.7, 0.48, 0.55),
                jr(-7.7, 0.0, 0.82, 0.5, 0.6),
            ],
            Some(jt.r.0[2]),
            12,
        ),
        0.3,
    );
    for sx in [-1.0, 1.0] {
        f.add(ll.ell(v(sx * 1.15, -1.3, -1.25), v(0.72, 1.75, 1.6), M3::ID), 0.5); // round cheek (masseter)
        f.add(ll.cone(v(sx * 1.62, -2.3, -0.35), v(sx * 1.08, -5.6, -0.42), 0.36, 0.26), 0.25); // facial crest
        f.sub(ll.ell(v(sx * 1.55, -4.9, 0.42), v(0.35, 1.5, 0.36), M3::ID), 0.3); // hollow face above it
        f.sub(ll.ell(v(sx * 1.2, -0.3, 1.35), v(0.45, 0.75, 0.5), M3::ID), 0.3); // sunken temple
        // sunken socket, burning eye, hard slanting brow
        f.sub(ll.ell(v(sx * 1.8, -2.6, 0.55), v(0.6, 0.95, 0.66), M3::ID), 0.12);
        f.add(ll.sphere(v(sx * 1.36, -2.6, 0.55), 0.58), 0.0);
        f.add(ll.cone(v(sx * 1.32, -1.6, 1.12), v(sx * 1.18, -3.7, 0.78), 0.42, 0.24), 0.25);
        // flared nostril: a raised rim round a deep comma
        f.add(ll.ell(v(sx * 0.85, -9.35, 0.12), v(0.45, 0.85, 0.62), M3::ID), 0.3);
        f.sub(ll.ell(v(sx * 1.3, -9.45, 0.15), v(cfg.pick(0.6, 0.42), 0.44, 0.34), rot(-25.0, 0.0, 0.0)), 0.08);
        // ears laid flat back
        let (a, b) = (v(sx * 0.95, 0.2, 1.2), v(sx * 1.85, 3.1, 2.1));
        let e = Local {
            c: ll.p(a),
            r: ll.r
                * M3([
                    (b - a).cross(v(sx * 0.7, 0.0, 0.7)).unit(),
                    (b - a).unit(),
                    (b - a).cross(v(sx * 0.7, 0.0, 0.7)).unit().cross(b - a).unit(),
                ]),
            s: ll.s,
        };
        f.add(e.ell(v(0.0, 1.0, 0.0), v(0.78, 1.45, 0.5), M3::ID), 0.2);
        f.add(e.cone(v(0.0, 1.3, 0.0), v(0.0, 3.3, 0.0), 0.6, cfg.pick(0.26, 0.5)), 0.2);
        // teeth: fangs top and bottom, cheek teeth in the corner of the mouth
        let tr = cfg.pick(0.3, 0.5);
        f.add(ll.cone(v(sx * 0.62, -8.5, -0.75), v(sx * 0.68, -8.55, -2.2), 0.42, tr * 0.8), 0.06);
        f.add(jt.cone(v(sx * 0.58, -7.1, 0.3), v(sx * 0.66, -7.2, 1.6), 0.4, tr * 0.8), 0.06);
        if !cfg.fdm {
            for i in 0..4 {
                let y = -4.4 - 0.72 * i as f64;
                f.add(ll.cone(v(sx * 0.62, y, -0.75), v(sx * 0.72, y, -1.42), 0.32, 0.27), 0.03);
                f.add(jt.cone(v(sx * 0.5, y + 1.1, 0.05), v(sx * 0.52, y + 1.1, 0.5), 0.32, 0.27), 0.03);
            }
        }
        if sx == 1.0 {
            for x in [-0.3, 0.3] {
                f.add(ll.cone(v(x, -9.6, -0.75), v(x, -9.7, -1.5), 0.32, 0.27), 0.03); // incisors
                f.add(jt.cone(v(x, -8.0, 0.2), v(x, -8.05, 0.95), 0.34, 0.3), 0.03);
            }
        }
    }
    // tongue
    f.add(
        Loft::new(
            &[jr(-1.5, 0.35, 0.5, 0.4, 0.5), jr(-4.0, 0.5, 0.5, 0.36, 0.4), jr(-6.2, 0.95, 0.42, 0.32, 0.36)],
            Some(jt.r.0[2]),
            6,
        ),
        0.1,
    );
    f.add(ll.cone(v(0.0, -1.2, 1.35), v(0.0, -6.8, 0.72), 0.36, 0.28), 0.35); // nasal ridge
}

/// Charred flight feather lying at c on the ground, pointing along `ang` degrees.
fn feather(cfg: &Cfg, c: [f64; 2], ang: f64, ll: f64, w: f64, hh: f64, tilt: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let a = ang.to_radians();
    let (ca, sa) = (a.cos(), a.sin());
    let fn_ = move |p: V3| {
        let (dx, dy) = (p[0] - c[0], p[1] - c[1]);
        let u = (dx * ca + dy * sa) / ll; // 0 quill .. 1 tip
        let vv = -dx * sa + dy * ca - 0.1 * ll * (PI * u.clamp(0.0, 1.0)).sin();
        let t = ((u - 0.18) / 0.82).clamp(0.0, 1.0);
        let hw = w
            * (4.0 * t * (1.0 - t).powf(0.7)).clamp(0.0, 1.2).sqrt()
            * (1.0 - (if !cfg.fdm { if (u - 0.62 - 0.04 * vv.signum()).abs() < 0.03 { 0.3 } else { 0.0 } } else { 0.0 }));
        let z0 = hh + cfg.pick(0.75, 0.55) + tilt * u * ll;
        let barb = cfg.pick(0.09, 0.05) * ((u * ll - vv.abs() * 0.9) * 2.0 * PI / 0.75).sin() - cfg.pick(0.22, 0.1) * vv.abs();
        let vane = (vv.abs() - hw).max(p[2] - z0 - (if vv.abs() > 0.25 { barb } else { 0.0 })).max(0.0 - (p[2] - (hh - 0.2)));
        let shaft = ((vv.powi(2) + (p[2] - z0).powi(2)).sqrt() - (cfg.pick(0.36, 0.55) - 0.12 * u.clamp(0.0, 1.0)))
            .max((u - 0.5).abs() * ll - 0.5 * ll);
        (vane * 0.7).min(shaft)
    };
    let e = ll + 1.0;
    Func(fn_, v(c[0] - e, c[1] - e, hh - 0.3), v(c[0] + e, c[1] + e, hh + 1.6 + tilt.abs() * ll))
}

fn ground(f: &mut Field, hh: f64, r_top: f64, seed: u64, prints: &[[f64; 2]], fissure: &[V3]) {
    let (n1, n2) = (Noise2::new(2.2, seed), Noise2::new(0.7, seed + 1));
    let (fx, prints) = (fissure.to_vec(), prints.to_vec());
    let crusts = Stones::new(7.2, seed + 3, 1.5, 1.0);
    let fn_ = move |p: V3| {
        let (_x, _y) = (p[0], p[1]);
        let (wx, wy) = (p[0] + 0.8 * n1.at(p[0], p[1]), p[1] + 0.8 * n1.at(p[1] + 9.0, p[0]));
        let crust = crusts.at(wx, wy);
        let mut d = 1e9_f64;
        for (a, b) in fx.windows(2).map(|w| (w[0], w[1])) {
            // main fissure: a jagged open crack with a raised lip
            let ba = v(b[0] - a[0], b[1] - a[1], 0.0);
            let t = (((p[0] - a[0]) * ba[0] + (p[1] - a[1]) * ba[1]) / ba.dot(ba)).clamp(0.0, 1.0);
            d = d.min((p[0] - a[0] - ba[0] * t).hypot(p[1] - a[1] - ba[1] * t) - (a[2] + (b[2] - a[2]) * t));
        }
        let d = d + 0.35 * n1.at(p[1], p[0]);
        let crust = crust + 0.7 * (-(d.clamp(0.0, 9.0) / 1.1).powi(2)).exp();
        let lava = 0.1 + 0.09 * (2.6 * wx + 1.3 * (1.7 * wy).sin()).sin();
        let k = (d / 0.7).clamp(0.0, 1.0);
        let mut hf = (crust * k + (if crust > 0.4 { 0.07 * n2.at(p[0], p[1]) } else { 0.0 })).max(lava);
        for &[px, py] in prints.iter() {
            // hoofprints: horseshoe rims round a sunk sole
            let q = (p[0] - px).hypot(p[1] - py);
            hf = hf * ((q - 0.6) / 1.4).clamp(0.25, 1.0) + 0.45 * (-((q - 1.9) / 0.4).powi(2)).exp();
        }
        for [px, py] in [[3.1, 6.6], [-3.1, 12.1]] {
            // the planted hooves stand on level crust
            let w = ((2.9 - (p[0] - px).hypot(p[1] - py)) / 0.9).clamp(0.0, 1.0);
            hf = hf * (1.0 - w) + 1.0 * w;
        }
        let r = p[0].hypot(p[1]);
        let top = hh - 0.15 + (hf + 0.15) * ((r_top - 0.2 - r) / 1.0).clamp(0.0, 1.0);
        ((p[2] - top) * 0.75).max(r - (r_top - 0.2))
    };
    f.add(Func(fn_, v(-r_top, -r_top, hh - 0.6), v(r_top, r_top, hh + 2.4)), 0.0);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1501;
    let diam = 50.0;
    let (rr, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.135, 0.14));
    let mut rng = Rng::new(seed);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_top, -24.6, hh - 0.6), v(r_top, 24.6, hh + 48.0), h);
    // barrel, pitched up into the leap; neck, arched and turned a little to its left
    let dors = v(0.0, 0.33, 1.0).unit();
    let barrel = Loft::new(
        &[
            at6(vv(0.0, 14.6, 18.6), 2.2, 2.3, 2.6),
            at6(vv(0.0, 11.6, 19.2), 3.7, 3.5, 3.6),
            at6(vv(0.0, 7.4, 19.6), 3.5, 3.0, 2.9),
            at6(vv(0.0, 3.0, 20.6), 3.5, 2.9, 3.4),
            at6(vv(0.0, -1.6, 21.6), 3.8, 3.5, 4.5),
            at6(vv(0.0, -5.6, 22.4), 3.5, 4.4, 5.2),
            at6(vv(0.0, -9.0, 22.6), 2.6, 3.4, 3.9),
        ],
        Some(dors),
        20,
    );
    f.add(barrel.clone(), 0.0);
    let neck = Loft::new(
        &[
            at6(vv(0.0, -5.2, 24.0), 2.6, 3.8, 4.4),
            at6(vv(0.1, -8.6, 27.6), 2.1, 3.1, 3.7),
            at6(vv(0.6, -11.2, 31.6), 1.7, 2.6, 2.7),
            at6(vv(1.2, -13.0, 35.0), 1.5, 2.2, 2.0),
            at6(vv(1.6, -14.6, 36.6), 1.4, 1.7, 1.6),
        ],
        Some(v(0.0, 1.0, 0.9).unit()),
        16,
    );
    f.add(neck.clone(), 1.6);
    // legs. Joints: (x, y, z) above the ground
    let q = |sx: f64, a: [V3; 5]| a.map(|p| vv(sx * p[0], p[1], p[2]));
    let hind = Pair([
        q(-1.0, [v(2.7, 11.8, 18.8), v(3.7, 7.0, 13.2), v(3.1, 15.2, 9.0), v(3.0, 14.0, 3.6), v(3.1, 12.3, 0.95)]),
        q(1.0, [v(2.7, 11.6, 19.0), v(3.7, 5.2, 14.4), v(3.1, 11.6, 8.6), v(3.0, 8.5, 3.6), v(3.1, 6.8, 0.95)]),
    ]);
    let fore = Pair([
        q(-1.0, [v(2.7, -9.2, 20.2), v(3.0, -6.6, 16.8), v(3.0, -13.8, 13.2), v(2.9, -10.4, 8.6), v(2.9, -7.7, 7.6)]),
        q(1.0, [v(2.7, -9.2, 20.4), v(3.0, -6.8, 17.2), v(3.0, -15.0, 18.4), v(2.9, -18.6, 13.8), v(2.9, -20.9, 11.9)]),
    ]);
    let mut fire = Vec::new(); // fetlock, hoof axis, planted?
    for sx in [-1.0, 1.0] {
        let [hip, st, ho, fe, to] = hind[sx];
        f.add(muscle(hip + v(0.0, 1.6, 2.2), st + v(0.0, 0.6, 0.6), 2.1, 3.2, 0.62), 0.9); // thigh
        f.add(muscle(hip + v(0.0, 3.0, 0.6), ho + (st - ho) * 0.55 + v(0.0, 1.2, 0.0), 1.5, 1.7, 0.6), 0.7); // hamstring
        f.add(Sphere(st, 1.45), 0.7); // stifle
        f.add(Cone(st, ho, 1.5, 0.95), 0.5);
        f.add(muscle(st + (ho - st) * 0.05 + v(sx * 0.25, 0.3, 0.2), st + (ho - st) * 0.62, 1.3, 1.6, 0.6), 0.5); // gaskin
        f.add(Cone(ho + (st - ho) * 0.55 + v(0.0, 1.7, 0.6), ho + v(0.0, 0.95, 0.75), 0.5, 0.55), 0.3); // Achilles tendon
        f.add(Ellipsoid(ho, v(0.95, 1.15, 1.2), M3::ID), 0.25);
        f.add(Sphere(ho + v(0.0, 0.95, 0.65), 0.62), 0.2); // point of the hock
        f.add(Cone(ho, fe, 0.86, 0.76), 0.3);
        let bk = v(0.0, 0.62, -0.05);
        f.add(Cone(ho + bk, fe + bk * 0.8, 0.45, 0.45), 0.12); // flexor tendon
        f.add(Sphere(fe, 1.02), 0.25);
        let ax = hoof(cfg, &mut f, fe, to, 1.3, true);
        fire.push((fe, ax, true));
        let [sh, el, kn, fe, to] = fore[sx];
        f.add(muscle(barrel.surf(0.8, 28.0, sx, -0.9), sh, 1.15, 2.1, 0.58), 0.7); // shoulder blade
        f.add(muscle(sh + v(0.0, -0.4, 0.6), el, 1.55, 1.9, 0.75), 0.6); // upper arm
        f.add(Ellipsoid(vv(sx * 1.25, -9.7, 20.4), v(1.5, 1.35, 3.0), rot(18.0, 0.0, 0.0)), 0.9); // breast
        f.add(Sphere(el + v(0.0, 0.5, 0.3), 0.95), 0.5);
        f.add(Cone(el, kn, 1.25, 0.88), 0.5);
        f.add(muscle(el, el + (kn - el) * 0.62, 1.35, 1.6, 0.6), 0.5);
        f.add(Ellipsoid(kn, v(1.05, 1.1, 1.15), M3::ID), 0.25);
        f.add(Cone(kn, fe, 0.86, 0.76), 0.25);
        let w = (fe - kn).unit();
        let bk = v(1.0, 0.0, 0.0).cross(w).unit() * (if v(1.0, 0.0, 0.0).cross(w)[1] > 0.0 { 0.6 } else { -0.6 });
        f.add(Cone(kn + bk, fe + bk * 0.8, 0.45, 0.45), 0.12);
        f.add(Sphere(fe, 1.02), 0.25);
        fire.push((fe, hoof(cfg, &mut f, fe, to, 1.3, false), false));
    }
    // starved hide: ribs, hip bones, spine, neck tendons and a jugular vein
    for sx in [-1.0, 1.0] {
        for j in 0..7 {
            let t0 = 0.4 + 0.054 * j as f64;
            let pts = (32..150)
                .step_by(13)
                .map(|a| barrel.surf(t0 - 0.05 * (a as f64).to_radians().sin() - 0.0005 * (a as f64 - 30.0), a as f64, sx, 0.0))
                .collect::<Vec<_>>();
            f.add(
                cord(
                    &pts,
                    &(0..pts.len())
                        .map(|i| 0.2 + 0.34 * (PI * (i as f64 + 1.0) / (pts.len() as f64 + 1.0)).sin())
                        .collect::<Vec<_>>(),
                ),
                0.3,
            );
            if j < 6 {
                // hollow between this rib and the next
                let pts = (45..135)
                    .step_by(13)
                    .map(|a| {
                        barrel.surf(
                            t0 + 0.027 - 0.05 * (a as f64).to_radians().sin() - 0.0005 * (a as f64 - 30.0),
                            a as f64,
                            sx,
                            0.12,
                        )
                    })
                    .collect::<Vec<_>>();
                f.sub(
                    cord(
                        &pts,
                        &(0..pts.len())
                            .map(|i| 0.12 + 0.28 * (PI * (i as f64 + 1.0) / (pts.len() as f64 + 1.0)).sin())
                            .collect::<Vec<_>>(),
                    ),
                    0.3,
                );
            }
        }
        let p = barrel.surf(0.27, 48.0, sx, -0.2);
        f.add(muscle(p + v(0.0, -1.3, 0.4), p + v(0.0, 1.7, -0.5), 0.75, 0.9, 0.5), 0.5); // hip bone
        f.sub(Ellipsoid(barrel.surf(0.385, 92.0, sx, 0.8), v(1.1, 1.3, 1.7), M3::ID), 0.9); // hollow flank
        let pts = linspace(0.12, 0.88, 8).map(|t| neck.surf(t, 118.0 - 25.0 * t, sx, 0.02)).collect::<Vec<_>>();
        f.add(cord(&pts, &vec![0.45; 8]), 0.5); // neck muscle edge
        let pts = linspace(0.2, 0.85, 7).map(|t| neck.surf(t, 150.0 - 10.0 * t, sx, 0.0)).collect::<Vec<_>>();
        f.add(cord(&pts, &vec![0.3; 7]), 0.2);
        let (sh, el) = (fore[sx][0], fore[sx][1]);
        let a = barrel.surf(0.76, 40.0, sx, 0.1);
        let x1 = |q: V3, x: f64| v(sx * x, q[1], q[2]);
        f.sub(
            cord(&[a, x1(a * 0.5 + el * 0.5 + v(0.0, 1.0, 0.0), 4.75), x1(el + v(0.0, 1.6, 1.6), 4.5)], &[0.35, 0.5, 0.35]),
            0.5,
        );
        f.sub(
            cord(
                &[x1(a + v(0.0, -2.4, -2.0), 4.3), x1(sh + v(0.0, 1.6, 0.6), 4.75), x1(el + v(0.0, -1.6, 1.7), 4.75)],
                &[0.3, 0.45, 0.3],
            ),
            0.45,
        );
    }
    for t in linspace(0.12, 0.78, 13) {
        f.add(Ellipsoid(barrel.surf(t, 0.0, 1.0, -0.2), v(0.45, 0.6, 0.62), M3::ID), 0.35); // knuckled spine
    }
    // torn wing stumps: a ragged collar of flesh round a snapped bone
    for sx in [-1.0, 1.0] {
        let c = barrel.surf(0.655, 38.0, sx, 0.0);
        let o = v(sx * 0.95, 0.5, 0.75).unit();
        let e1 = o.cross(v(0.0, 1.0, 0.0)).unit();
        let e2 = o.cross(e1);
        f.add(Cone(c - o * 0.8, c + o * 1.3, 1.9, 1.25), 0.8);
        for i in 0..6 {
            // torn edge of the hide round the bone
            let a = 2.0 * PI * (i as f64 + 0.3) / 6.0;
            let e = e1 * a.cos() + e2 * a.sin();
            f.add(
                tongue(
                    cfg,
                    c + e * 1.05 + o * 0.5,
                    o + e * 0.15,
                    rng.uniform(1.5, 2.3),
                    0.85,
                    o.cross(e),
                    o + e * 0.5,
                    0.38,
                    0.0,
                ),
                0.3,
            );
        }
        f.add(Cone(c, c + o * 3.0, 0.72, 0.62), 0.1);
        f.add(Cone(c + o * 2.7 + e1 * 0.25, c + o * 4.3 + e1 * 0.4, 0.46, cfg.pick(0.28, 0.5)), 0.05); // splintered bone
    }
    // head
    let hd = vv(1.8, -15.4, 37.0);
    let hl = Local { c: hd, r: rot(0.0, 0.0, 16.0) * rot(47.0, 0.0, 0.0), s: 1.0 };
    head(cfg, &mut f, &hl);
    // hide grain
    let (g1, g2) = (Noise3::new(0.6, seed), Noise3::new(1.7, seed + 5));
    f.ripple(0.4, |p| 0.035 * g1.at(p) + 0.03 * g2.at(p));
    // fire
    let back = v(0.0, 1.0, 0.25);
    for (row, V3([x, n, sp])) in [v(0.0, 11.0, 0.0), v(-0.75, 9.0, -0.42), v(0.75, 9.0, 0.42)].into_iter().enumerate() {
        for (i, t) in linspace(if row > 0 { 0.05 } else { 0.0 }, 1.0, n as usize).enumerate() {
            let (c, tt, uu, _ss, r) = neck.at_t(t);
            let o = c + uu * (r[1] - 0.35 - (if row > 0 { 0.35 } else { 0.0 })) + v(x, 0.0, 0.0);
            let ll =
                (if row == 0 { 8.6 } else { 6.6 }) * (0.75 + 0.45 * (PI * (t + 0.12).min(1.0)).sin()) * rng.uniform(0.85, 1.15);
            let d = (uu * 0.9 + back * 0.8 + v(sp + rng.uniform(-0.1, 0.1), 0.0, 0.0)).unit();
            let b = v(sp * 0.7, 0.55, 0.9 + rng.uniform(-0.25, 0.35)).unit();
            f.add(
                tongue(
                    cfg,
                    o,
                    d,
                    ll,
                    rng.uniform(1.15, 1.5),
                    tt,
                    b,
                    0.38,
                    rng.uniform(0.07, 0.13) * (if i % 2 == 1 { 1.0 } else { -1.0 }),
                ),
                0.22,
            );
        }
    }
    for [x, ll] in [[-0.6, 3.6], [0.1, 4.8], [0.7, 3.8]] {
        // forelock
        f.add(
            tongue(
                cfg,
                hl.p(v(x, -0.3, 1.1)),
                hl.r * v(x * 0.3, 0.25, 1.0),
                ll,
                0.75,
                hl.r * v(1.0, 0.0, 0.0),
                v(x * 0.3, 1.0, 0.5),
                0.38,
                0.12,
            ),
            0.2,
        );
    }
    for sx in [-1.0, 1.0] {
        // fire trailing from the eyes
        f.add(
            tongue(
                cfg,
                hl.p(v(sx * 1.62, -1.35, 0.95)),
                hl.r * v(sx * 0.55, 0.9, 0.35),
                3.0,
                0.45,
                hl.r * v(0.0, 0.2, 1.0),
                v(sx * 0.3, 0.8, 0.8),
                0.38,
                0.12,
            ),
            0.1,
        );
    }
    // tail: a plume rising off the dock
    let dock = vv(0.0, 15.6, 20.2);
    let tl = Loft::new(
        &[
            at6(dock, 1.0, 1.0, 1.0),
            at6(vv(0.1, 18.0, 22.2), 0.95, 1.2, 1.2),
            at6(vv(0.4, 19.4, 25.6), 0.8, 1.3, 1.3),
            at6(vv(0.6, 19.6, 29.4), 0.6, 0.9, 0.9),
        ],
        Some(v(0.0, 1.0, -0.3)),
        10,
    );
    f.add(Cone(vv(0.0, 13.6, 20.4), dock, 1.4, 1.1), 0.7);
    f.add(tl.clone(), 0.4);
    for i in 0..20 {
        let t = i as f64 / 2.0 / 9.0;
        let (c, tt, uu, ss, r) = tl.at_t(0.12 + 0.88 * t);
        let sg = if i % 2 == 1 { 1 } else { -1 }; // behind / in front of the plume's spine
        let o = c + uu * sg as f64 * r[1] * 0.45 + ss * rng.uniform(-0.6, 0.6);
        let sp = rng.uniform(-0.3, 0.3);
        let d = (tt + uu * sg as f64 * (0.55 - 0.35 * t) + v(sp, 0.0, 0.0)).unit();
        let ll = (5.0 + 4.2 * t) * rng.uniform(0.85, 1.15) * (if sg > 0 { 1.0 } else { 0.85 });
        f.add(
            tongue(
                cfg,
                o,
                d,
                ll,
                rng.uniform(1.15, 1.55),
                uu,
                v(sp, -0.15 + 0.1 * sg as f64, 1.0),
                0.38,
                0.1 * (if (i % 4) < 2 { 1.0 } else { -1.0 }),
            ),
            0.22,
        );
    }
    // fetlocks: swept rings of flame
    for (fe, ax, planted) in fire.iter().copied() {
        let s1 = v(1.0, 0.0, 0.0);
        for i in 0..7 {
            let a = 2.0 * PI * (i as f64 + 0.25) / 7.0;
            let e = s1 * a.cos() + ax.cross(s1).unit() * a.sin();
            let aft = e[1] > 0.2;
            let ll = if aft { rng.uniform(4.0, 5.2) } else { rng.uniform(2.2, 3.0) };
            let d = (e * 0.9 + v(0.0, 0.55, if planted { 0.45 } else { 0.25 })).unit();
            f.add(tongue(cfg, fe + ax * 0.75 + e * 0.75, d, ll, 0.95, d.cross(e), v(e[0] * 0.3, 0.55, 1.0), 0.38, 0.09), 0.15);
        }
    }
    // ground, and the burst of fire from the fissure up to the folded forehoof
    let fis = vec![
        v(9.5, -19.0, 0.4),
        v(4.0, -15.0, 1.0),
        v(-1.5, -11.8, 1.5),
        v(-4.5, -7.0, 1.6),
        v(-9.0, -3.0, 1.0),
        v(-13.5, 1.5, 0.7),
        v(-20.0, 3.0, 0.3),
    ];
    ground(&mut f, hh, r_top, seed, &[[12.0, -7.5], [7.6, 17.5]], &fis);
    for (i, [x, y, ll, lean]) in [
        [-2.9, -8.6, 9.6, 0.05],
        [-4.2, -7.0, 8.2, 0.15],
        [-1.7, -10.6, 8.0, -0.05],
        [-3.3, -9.9, 6.6, -0.1],
        [-5.6, -5.6, 6.2, 0.2],
        [0.3, -12.4, 6.4, -0.1],
        [-6.9, -4.6, 4.6, 0.1],
        [2.2, -13.8, 4.6, 0.0],
        [-8.6, -3.2, 3.6, 0.1],
        [4.2, -15.0, 3.2, 0.0],
        [-11.4, -0.6, 2.8, 0.1],
        [-2.4, -7.2, 6.0, 0.3],
    ]
    .into_iter()
    .enumerate()
    {
        let tw = rng.uniform(-0.6, 0.6);
        f.add(
            tongue(
                cfg,
                vv(x, y, 0.0),
                v(0.12 * (if i % 2 == 1 { 1.0 } else { -1.0 }), lean, 1.0),
                ll,
                1.05 + 0.09 * ll,
                v((tw - 0.7).cos(), (tw - 0.7).sin(), 0.0),
                v(0.0, 0.35, 1.0),
                0.45,
                0.1 * (if i % 2 == 1 { 1.0 } else { -1.0 }),
            ),
            0.3,
        );
    }
    for (c, a, ll, w, tll) in
        [([15.5, -4.0], 68.0, 9.5, 1.9, 0.03), ([10.6, -13.8], 150.0, 8.0, 1.6, 0.02), ([-13.0, 9.5], 118.0, 9.5, 1.9, 0.03)]
    {
        f.add(feather(cfg, c, a, ll, w, hh + cfg.pick(0.75, 0.6), cfg.pick(tll, 0.0)), 0.05);
    }
    for _ in 0..20 {
        // clinker
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(9.0, 22.0));
        let s = rng.uniform(0.45, 1.0);
        f.add(
            Cuboid(vv(r * a.cos(), r * a.sin(), 0.75), v(s, s * 0.75, s * 0.65), 0.12, {
                let r = V3(std::array::from_fn(|_| rng.uniform(0.0, 90.0)));
                rot(r[0], r[1], r[2])
            }),
            0.08,
        );
        f.add(
            Cuboid(vv(r * a.cos() + 0.5 * s, r * a.sin() - 0.3 * s, 0.7), v(s * 0.7, s * 0.8, s * 0.6), 0.12, {
                let r = V3(std::array::from_fn(|_| rng.uniform(0.0, 90.0)));
                rot(r[0], r[1], r[2])
            }),
            0.08,
        );
    }
    f.map(|p, d| d.max((hh - 0.55 - p[2]).max(if p[2] < hh + 1.5 { p[0].hypot(p[1]) - (r_top - 0.2) } else { -9.0 })));
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (rr - 0.25)));
    // fill the air pockets left where flames and muscles overlap: air not joined to the outside
    f.fill_voids();
    let head_top = hl.p(v(0.0, -1.0, 1.45))[2] - hh;
    let m = f.to_solid()?;
    let m = largest(m);
    figure(bevel_base(diam, cfg).union(&m), &[("head_top", head_top)])
}

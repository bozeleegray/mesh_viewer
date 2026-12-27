//! Raiju, Medium, 25 mm base: the thunder beast of Japanese folklore, the companion of the thunder god
//! Raijin, a lithe wolf- or weasel-like animal made of lightning that leaps down with the bolt during storms and
//! leaves claw marks on the trees it strikes. It crouches snarling on the stump of a tree it has just split,
//! its fur bristling in spikes, crackling bolts forking off its back and legs, its tail a jagged zigzag of
//! lightning, the stump scorched and torn open beneath its claws.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::common::clipped;
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{rod, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

/// A flat tapering plate from p (half width wa) to q (half width wb) with the normal nrm: sharp-cornered, not a rod.
fn plate(f: &mut Field, p: V3, q: V3, wa: f64, wb: f64, nrm: V3, th: f64) {
    let (tg, l, ext) = ((q - p).unit(), (q - p).len(), 0.5 * wa.max(wb));
    let wv = nrm.cross(tg).unit();
    let nn = tg.cross(wv);
    let at = move |x: V3| {
        let d = x - p;
        let u = d.dot(tg);
        let half = wa + (wb - wa) * (u / l).clamp(0.0, 1.0);
        let end = (u - l / 2.0).abs() - l / 2.0 - if u < l / 2.0 { ext } else { 0.0 };
        end.max(d.dot(wv).abs() - half).max(d.dot(nn).abs() - th)
    };
    let m = V3::splat(wa.max(wb) + l + th + 0.3);
    f.add(Func(at, p.min(q) - m, p.max(q) + m), 0.03);
}

/// A flat, angular lightning bolt from a to b: n straight ribbon segments zigzagging by `jag` in the bolt's own plane (normal
/// about nrm), its half width from w.0 to w.1, ending in `forks` short prongs. Returns its corners.
#[allow(clippy::too_many_arguments)]
fn bolt(
    cfg: &Cfg,
    f: &mut Field,
    rng: &mut Rng,
    a: V3,
    b: V3,
    n: usize,
    jag: f64,
    w: (f64, f64),
    nrm: V3,
    forks: usize,
) -> Vec<V3> {
    let d = b - a;
    let dh = d.unit();
    let nrm = (nrm - dh * nrm.dot(dh)).unit();
    let side = nrm.cross(dh).unit();
    let (th, wmin) = (cfg.pick(0.32, 0.5), cfg.pick(0.2, 0.5));
    let mut pts = vec![a];
    for i in 1..n {
        let s = if i % 2 == 1 { 1.0 } else { -1.0 };
        pts.push(a + d * (i as f64 / n as f64) + side * (s * rng.uniform(0.55, 1.0) * jag));
    }
    pts.push(b);
    let wide = |i: usize| (w.0 + (w.1 - w.0) * i as f64 / n as f64).max(wmin);
    for i in 0..n {
        plate(f, pts[i], pts[i + 1], wide(i), wide(i + 1), nrm, th);
    }
    // branching tip
    for j in 0..forks {
        let ang = (j as f64 - (forks as f64 - 1.0) / 2.0) * 0.9 + rng.uniform(-0.15, 0.15);
        let q = b + (dh * ang.cos() + side * ang.sin()) * (d.len() / n as f64 * 0.55);
        plate(f, b, q, (w.1 * 0.8).max(wmin), wmin, nrm, th);
    }
    pts
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 4141;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 19.0), cfg.vox(0.075));
    let nz = Noise3::new(0.6, SEED);
    let mut rng = Rng::new(SEED);
    let g = h + 0.2;
    let bark = |p: V3| 0.1 * nz.at(v(p[0] * 1.5, p[1] * 1.5, p[2] * 0.5));

    // the split stump: two halves split apart in a V, charred bark, splintered heartwood, a glowing seam
    let st = g + 5.6;
    let r_at = |z: f64| 3.0 - 0.12 * (z - g);
    let (g0, gr) = (fp(0.25, 0.3), fp(0.06, 0.03));
    // half-width of the split
    let gap = |z: f64| g0 + gr * (z - g);
    for sx in [-1.0_f64, 1.0] {
        let half = Func(
            |p: V3| {
                ((p[0].powi(2) + (p[1] - 1.0).powi(2)).sqrt() - (3.0 - 0.12 * (p[2] - g)))
                    .max(sx * -p[0] + g0 + gr * (p[2] - g))
                    .max((g - 0.5 - p[2]).max(p[2] - (st + 0.4 * sx * p[0] * 0.3)))
            },
            v(-3.4, -2.4, g - 0.6),
            v(3.4, 4.4, st + 1.5),
        );
        f.add(Displace(&half, &bark, 0.12), 0.1);
        // splinters on the burnt crown
        for _ in 0..6 {
            let x = sx * rng.uniform(0.9, 2.3);
            let y = 1.0 + rng.uniform(-1.8, 1.8);
            if (x * x + (y - 1.0).powi(2)) > 5.0 {
                continue;
            }
            let p = v(x, y, st - 0.2);
            f.add(Cone(p, p + v(sx * 0.3, 0.0, rng.uniform(0.8, 1.6)), 0.35, rf(0.26)), 0.08);
        }
        // exposed heartwood on the split face: grain ridges and splinters along the split edge
        if !cfg.fdm {
            for y in linspace(-0.6, 2.6, 5) {
                let zt = st - 0.3;
                let pts =
                    linspace(g + 0.6, zt, 5).map(|z: f64| v(sx * gap(z), y + 0.15 * (z * 2.1 + y).sin(), z)).collect::<Vec<_>>();
                f.add(even(&pts, fp(0.2, 0.34)), 0.05);
            }
        }
        for j in 0..4 {
            let y = -0.8 + 3.4 * (j as f64 + rng.uniform(0.2, 0.8)) / 4.0;
            let p = v(sx * gap(st), y, st - 0.3);
            // splinter
            f.add(Cone(p, p + v(-sx * 0.25, 0.1, rng.uniform(0.9, 1.5)), fp(0.3, 0.45), rf(0.2)), 0.06);
        }
        // glowing seam: a raised zigzag ridge running down the split face
        let rs = fp(0.32, 0.46);
        let seam = linspace(st - 0.6, g + 0.3, 7)
            .enumerate()
            .map(|(i, z)| v(sx * (gap(z) + rs - 0.14), 1.0 + (if i % 2 != 0 { 0.5 } else { -0.5 }), z))
            .collect::<Vec<_>>();
        // standing 0.14 proud of the face, clear of the other half
        f.add(even(&seam, rs), 0.06);
        // charred bark cracks on the outer round surface
        // kept clear of the split edges
        for t0 in linspace(-PI / 2.0 + 0.6, PI / 2.0 - 0.6, cfg.choose(5, 3)) {
            let t0 = if sx > 0.0 { t0 } else { PI - t0 };
            // zigzagging down the stump
            let th0 = t0 + rng.uniform(-0.1, 0.1);
            let mut pts = Vec::new();
            for (i, z) in linspace(st - 0.4, g + 0.5, 6).enumerate() {
                let t = th0 + if i % 2 == 1 { 0.12 } else { -0.12 } * rng.uniform(0.5, 1.0);
                let r = r_at(z) + fp(0.05, 0.16);
                pts.push(v(r * t.cos(), 1.0 + r * t.sin(), z));
            }
            f.sub(even(&pts, fp(0.17, 0.32)), 0.04);
        }
    }
    // the slot's lips are too thin to print: the split opens only near the crown
    if cfg.fdm {
        let zs = st - 0.5;
        let core = Func(
            |p: V3| {
                ((p[0].powi(2) + (p[1] - 1.0).powi(2)).sqrt() - (3.0 - 0.12 * (p[2] - g)))
                    .max(p[0].abs() - 1.0)
                    .max((g - 0.5 - p[2]).max(p[2] - zs))
            },
            v(-1.2, -2.4, g - 0.6),
            v(1.2, 4.4, zs + 0.2),
        );
        f.add(Displace(&core, &bark, 0.12), 0.3);
    }
    // roots
    for a in [-120.0_f64, -40.0, 30.0, 100.0, 170.0, 240.0] {
        let r = a.to_radians();
        let d = v(r.cos(), r.sin(), 0.0);
        let p0 = v(0.0, 1.0, g + 1.5) + d * 2.6;
        f.add(
            Displace(
                Tube::new(
                    &spline(&[p0, p0 + d * 1.8 + v(0.0, 0.0, -1.0), p0 + d * 3.2 + v(0.0, 0.0, -1.6)], 3),
                    &[0.9, 0.75, 0.6, 0.5, 0.42, 0.38, 0.36],
                    false,
                ),
                &bark,
                0.1,
            ),
            0.5,
        );
    }
    // claw gouges down the front
    let gouges: &[f64] = if cfg.fdm { &[-2.0, 1.5] } else { &[-2.0, -1.4, 0.9, 1.5] };
    for x in gouges {
        f.sub(rod(v(*x, -1.9, st - 0.6), v(x - 0.1, -1.75, st - 3.2), fp(0.17, 0.3)), 0.03);
    }
    // clear of the split

    // the beast, enlarged, lunging off the stump: haunches up, back arched, head thrust low
    let s = 1.12;
    let piv = v(0.0, 1.0, st);
    let bs = |vs: V3| piv + (vs - piv) * s;
    let furf = |p: V3| 0.07 * nz.at(p * 2.0);
    let ch = v(0.0, -0.8, st + 2.4);
    let hp = v(0.0, 2.9, st + 3.0);
    // deep chest
    f.add(Displace(Ellipsoid(bs(ch), v(1.7, 1.9, 1.75) * s, M3::ID), &furf, 0.09), 0.6);
    // raised haunches
    f.add(Displace(Ellipsoid(bs(hp), v(1.65, 1.55, 1.55) * s, M3::ID), &furf, 0.09), 0.6);
    let back = spline(&[bs(ch + v(0.0, 0.3, 0.7)), bs((ch + hp) / 2.0 + v(0.0, 0.0, 1.75)), bs(hp + v(0.0, 0.0, 0.5))], 3);
    // arched back, tucked belly
    f.add(Displace(Tube::new(&back, &[1.4, 1.2, 1.0, 0.95, 1.0, 1.12, 1.3].map(|r: f64| r * s), false), &furf, 0.09), 0.6);
    for sx in [-1.0, 1.0] {
        let sh = ch + v(sx * 1.1, -0.3, -0.5);
        let pw = v(sx * 1.35, -1.15, st + 0.35);
        // foreleg reaching
        f.add(
            Tube::new(
                &spline(&[sh, sh + v(sx * 0.25, -0.7, -0.8), pw], 3).into_iter().map(bs).collect::<Vec<_>>(),
                &[0.7, 0.6, 0.52, 0.46, 0.42, 0.4, 0.4].map(|r: f64| r * s),
                false,
            ),
            0.35,
        );
        let hk = hp + v(sx * 1.2, 0.2, -0.4);
        let hpw = v(sx * 1.55, 2.3, st + 0.35);
        // coiled hind leg
        f.add(
            Tube::new(
                &spline(&[hk, hk + v(sx * 0.35, -1.1, -1.1), hk + v(sx * 0.35, 0.6, -2.0), hpw], 3)
                    .into_iter()
                    .map(bs)
                    .collect::<Vec<_>>(),
                &[0.9, 0.75, 0.6, 0.5, 0.45, 0.42, 0.42, 0.42, 0.42, 0.42].map(|r: f64| r * s),
                false,
            ),
            0.35,
        );
        for p in [pw, hpw] {
            f.add(Ellipsoid(bs(p + v(0.0, -0.25, 0.0)), v(0.45, 0.6, 0.3) * s, M3::ID), 0.15);
            for j in [-1.0, 0.0, 1.0] {
                let c0 = bs(p + v(j * 0.25, -0.75, 0.0));
                // claws
                f.add(Cone(c0, c0 + v(0.0, -0.35, -0.5), rf(0.18), rf(0.16)), 0.04);
            }
        }
    }
    // long wolf-weasel head thrust low and forward, snarling, ears pinned back
    let hc = ch + v(0.0, -2.2, 0.55);
    // neck
    f.add(Cone(bs(ch + v(0.0, -0.8, 0.9)), bs(hc + v(0.0, 0.6, 0.0)), 1.0 * s, 0.9 * s), 0.4);
    f.add(Ellipsoid(bs(hc), v(1.15, 1.3, 1.0) * s, M3::ID), 0.3);
    // a slot gape leaves lips too thin for FDM: an upper muzzle over a dropped lower jaw
    if cfg.fdm {
        // muzzle
        f.add(Cone(bs(hc + v(0.0, -0.8, 0.0)), bs(hc + v(0.0, -2.45, -0.3)), 0.62 * s, 0.47 * s), 0.3);
        // lower jaw
        f.add(Cone(bs(hc + v(0.0, -0.7, -0.55)), bs(hc + v(0.0, -2.0, -1.35)), 0.55 * s, 0.47 * s), 0.2);
    } else {
        // muzzle
        f.add(Cone(bs(hc + v(0.0, -0.8, -0.15)), bs(hc + v(0.0, -2.45, -0.5)), 0.72 * s, 0.38 * s), 0.3);
    }
    // nose
    f.add(Sphere(bs(hc + v(0.0, -2.55, -0.42)), 0.35 * s), 0.1);
    if !cfg.fdm {
        // snarling gape
        f.sub(Cuboid(bs(hc + v(0.0, -1.9, -0.72)), v(0.7, 0.9, 0.15) * s, 0.05, rot(-16.0, 0.0, 0.0)), 0.04);
    }
    for sx in [-1.0, 1.0] {
        // fang
        f.add(Cone(bs(hc + v(sx * 0.38, -2.1, -0.6)), bs(hc + v(sx * 0.36, -2.15, -1.1)), rf(0.18), rf(0.15)), 0.03);
        // ear, pinned back
        f.add(Cone(bs(hc + v(sx * 0.6, 0.3, 0.55)), bs(hc + v(sx * 1.0, 1.6, 1.45)), 0.42 * s, rf(0.22)), 0.15);
        // narrowed eye
        f.sub(Ellipsoid(bs(hc + v(sx * 0.55, -0.95, 0.35)), v(0.32, 0.2, 0.15) * s, rot(0.0, sx * -20.0, 0.0)), 0.04);
        // scowling brow
        f.add(Ellipsoid(bs(hc + v(sx * 0.5, -0.9, 0.6)), v(0.4, 0.22, 0.14) * s, rot(0.0, sx * 25.0, 0.0)), 0.06);
        // cheek spikes, swept back
        for j in 0..3 {
            let p = bs(hc + v(sx * 0.95, -0.25 - 0.3 * j as f64, -0.2));
            let mid = p + v(sx * 0.5, 0.45, 0.05 + 0.1 * j as f64) * s;
            f.add(Cone(p, mid, 0.26 * s, fp(0.2, 0.32)), 0.06);
            f.add(Cone(mid, mid + v(sx * 0.25, 0.55, 0.15) * s, fp(0.2, 0.32), rf(0.16)), 0.03);
        }
    }
    let head_top = bs(hc + v(0.0, 1.6, 1.45))[2] + 0.3 - h;
    // crest of crackling, swept fur spikes along the spine: kinked, leaning back
    let sp = spline(&[ch + v(0.0, 0.0, 1.6), (ch + hp) / 2.0 + v(0.0, 0.0, 2.6), hp + v(0.0, 0.3, 1.5)], 4);
    for (i, p) in sp.iter().copied().enumerate() {
        let t = i as f64 / (sp.len() as f64 - 1.0);
        let l = (2.1 - 0.9 * t) * rng.uniform(0.85, 1.1);
        let sides: &[f64] = if i % 2 == 1 && !cfg.fdm { &[-1.0, 1.0] } else { &[0.0] };
        for sx in sides {
            let base = bs(p + v(sx * 0.45, 0.0, -0.1));
            let d1 = v(sx * 0.35, 0.3, 1.0).unit();
            let d2 = v(sx * 0.45 + if i % 3 != 0 { 0.3 } else { -0.3 }, 1.0, 0.75).unit();
            let mid = base + d1 * l * 0.55 * s;
            f.add(Cone(base, mid, 0.46 * s, fp(0.33, 0.42)), 0.08);
            f.add(Cone(mid, mid + d2 * l * 0.5 * s, fp(0.33, 0.42), rf(0.12)), 0.03);
        }
    }
    // zigzag lightning tail, broad at the root, and forked bolts crackling off the body
    let tl0 = bs(hp + v(0.0, 1.3, 0.4));
    let tail = bolt(cfg, &mut f, &mut rng, tl0, tl0 + v(0.8, 2.4, 6.0), 5, 0.55, (1.3, 0.3), v(1.0, -0.3, 0.0), 3);
    // tail root
    f.add(Ellipsoid(tl0, V3::splat(0.9), M3::ID), 0.4);
    let head_top = head_top.max(tail.iter().map(|q| q[2]).fold(f64::MIN, f64::max) + 0.9 - h);
    for (a, b, nm) in [
        (bs(ch + v(1.5, 0.0, 0.8)), bs(ch + v(4.0, -0.6, 2.4)), v(0.0, 1.0, 0.0)),
        (bs(ch + v(-1.5, 0.0, 0.6)), bs(ch + v(-3.8, -0.2, 2.0)), v(0.0, 1.0, 0.0)),
        (bs(hp + v(1.4, 0.4, 0.4)), bs(hp + v(3.6, 1.2, -1.6)), v(0.0, 1.0, 0.2)),
        (bs(sp[sp.len() / 2] + v(-0.5, 0.0, 0.0)), bs(sp[sp.len() / 2] + v(-1.8, 0.5, 2.6)), v(0.0, 1.0, 0.0)),
    ] {
        bolt(cfg, &mut f, &mut rng, a, b, 4, 0.3, (fp(0.5, 0.6), fp(0.26, 0.4)), nm, 2);
    }

    // scorched ground with ember clusters seated in the ground
    for _ in 0..6 {
        let a = rng.uniform(0.0, TAU);
        let r = rng.uniform(5.8, 9.5);
        let c = v(r * a.cos(), r * a.sin(), h);
        // ash patch
        f.add(Ellipsoid(c, v(1.2, 0.9, 0.22), rot(0.0, 0.0, a.to_degrees())), 0.15);
        for _ in 0..3 {
            let q = c + v(rng.uniform(-0.6, 0.6), rng.uniform(-0.45, 0.45), 0.15);
            // ember
            f.add(Sphere(q, rng.uniform(0.32, 0.42)), 0.1);
        }
    }
    // without crumbs, but with the ash and embers on the ground
    let mut parts = clipped(f, h, r_top - 0.3).to_solid()?.decompose();
    if parts.len() > 1 {
        parts.retain(|p| p.volume() > 1.0 || p.bounding_box().is_some_and(|b| b.min()[2] < h + 0.05));
    }
    parts.push(textured_base(DIAM, Style::Earth, SEED, cfg)?);
    figure(Manifold::batch_union(&parts), &[("head_top", head_top)])
}

//! Mujina, Small, 25 mm base: the shape-shifting badger of Japanese folklore, a trickster that takes human form to
//! fool travellers, most famously as the faceless person (noppera-bo) of Lafcadio Hearn's tale on the Kii-no-kuni slope.
//! Here the badger is caught mid-transformation on a dark road by a moat wall: a squat badger standing upright in a
//! merchant's kimono and straw hat, half its face still a stripy badger muzzle and half already a smooth, blank, egg-like
//! face, a paper lantern in one paw, its bushy tail poking out from under the kimono hem.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::common::{gradient, nearest};
use crate::kits::garb::Dress;
use crate::kits::undead::{even, relief, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, SQRT_2, TAU};
use std::sync::Arc;

/// Combed fur at p: strands along `d` round the axis point a, `round` of them per turn, broken into clumps by the two
/// noises; `along` is how far down the strand p lies.
fn fur(noise: &[Noise3; 2], p: V3, a: V3, d: V3, along: f64, round: f64, amp: f64) -> f64 {
    let w = d.unit();
    let u = if w[2].abs() > 0.9 { v(1.0, 0.0, 0.0) } else { UP }.cross(w).unit();
    let r = p - a;
    let ang = r.dot(w.cross(u)).atan2(r.dot(u));
    let ph = ang * round / TAU + 0.8 * noise[0].at(p) + 0.35 * along;
    amp * ((ph - ph.floor() - 0.5).abs() * 2.0 - 0.5) + 0.03 * noise[1].at(p)
}

/// Wide conical straw hat (kasa) centred at hz, tipped back by tilt degrees (the front brim lifts).
fn hat_fn(hz: V3, tilt: f64, rb: f64) -> impl Fn(V3) -> f64 + Copy {
    let a = tilt.to_radians();
    // hat axis, leaning back (+Y)
    let ax = v(0.0, a.sin(), a.cos());
    let ay = v(0.0, a.cos(), -a.sin());
    move |p: V3| {
        let V3([x, y, z]) = p - hz;
        let zl = y * ax[1] + z * ax[2];
        let yl = y * ay[1] + z * ay[2];
        let r = (x.powi(2) + yl.powi(2)).sqrt();
        let cone = (r - (rb - (rb - 0.25) * (zl / 0.95).clamp(0.0, 1.0))).max((-zl).max(zl - 0.95)) * 0.8;
        let brim = (r - rb).max((-0.6 - zl).max(zl - 0.05));
        // concentric straw plaits
        let weave =
            0.035 * (r * TAU / 0.32).sin() * ((zl + 0.1) / 0.2).clamp(0.0, 1.0) * ((rb - 0.12 - r) / 0.12).clamp(0.0, 1.0);
        cone.min(brim) + weave
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 11313;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 13.0), cfg.vox(fp(0.07, 0.075)));
    let nz = Arc::new(Noise3::new(0.8, SEED));
    let g = h + 0.2;

    // the moat edge at the back: still water behind a kerb of rough, rounded stones
    let ye = |x: f64| 4.7 + 0.35 * (0.45 * x + 0.6).sin();
    let wn = Noise3::new(0.7, SEED + 7);
    let rings = [(-5.6, 7.4), (-8.3, 6.2), (2.5, 7.6), (-3.2, 9.5)];
    let water = |p: V3| {
        let mut rip = 0.04 * wn.at(v(p[0], p[1], 1.0));
        for (rx, ry) in rings.iter().copied() {
            let q = ((p[0] - rx).powi(2) + (p[1] - ry).powi(2)).sqrt();
            rip += 0.06 * (q * 2.0 * PI / 0.9).cos() * (-q / 1.6).exp();
        }
        (p[2] - (g + 0.3 + rip)).max((h - 0.6 - p[2]).max(ye(p[0]) + 0.45 - p[1]))
    };

    f.add(Func(water, v(-r_top, 3.8, h - 0.7), v(r_top, r_top, g + 0.5)), 0.05);
    let mut rng = Rng::new(SEED + 5);
    let mut x = -r_top;
    while x < r_top {
        let w = rng.uniform(0.7, 1.05);
        let xc = x + w;
        let y0 = ye(xc) + rng.uniform(-0.15, 0.15);
        if (xc.powi(2) + y0.powi(2)) < (r_top - 0.6).powi(2) {
            f.add(
                Displace(
                    Ellipsoid(
                        v(xc, y0, g + 0.2),
                        v(w * 0.95, rng.uniform(0.6, 0.85), rng.uniform(0.55, 0.75)),
                        rot(0.0, 0.0, rng.uniform(-25.0, 25.0)),
                    ),
                    relief(&nz, 0.09, V3::splat(3.0)),
                    0.1,
                ),
                0.12,
            );
        }
        x += 2.0 * w + rng.uniform(0.0, 0.15);
    }

    // a weeping willow on the moat bank, its long shoots trailing down to the water
    let tw = [v(-6.9, 3.4, g - 0.4), v(-6.6, 3.7, g + 2.6), v(-6.0, 4.3, g + 5.6), v(-5.8, 4.7, g + 8.2)];
    let bark = Noise3::new(0.5, SEED + 2);
    // fine, leafy nubs along the shoots
    let leaf = Arc::new(Noise3::new(0.12, SEED + 6));
    let tws = spline(&tw, 4);
    f.add(Displace(taper(&tws, 1.25, 0.7), |p: V3| 0.1 * bark.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 0.6)), 0.12), 0.2);
    // root flares
    for j in 0..4 {
        let a = j as f64 * 2.0 * PI / 4.0 + 0.4;
        f.add(Cone(tw[0] + v(0.0, 0.0, 1.3), tw[0] + v(1.7 * a.cos(), 1.7 * a.sin(), 0.45), 0.6, rf(0.3)), 0.3);
    }
    let top = tw[tw.len() - 1];
    let n_sh = cfg.choose(3, 2);
    // boughs arching out, each trailing shoots
    for j in 0..5 {
        let a = (-20.0 + j as f64 * 72.0).to_radians();
        let o = v(a.cos(), a.sin(), 0.0);
        let bp = [top - v(0.0, 0.0, 0.6), top + o * 1.2 + v(0.0, 0.0, 0.9), top + o * 2.4 + v(0.0, 0.0, 0.9)];
        f.add(taper(&spline(&bp, 3), 0.55, rf(0.35)), 0.15);
        for s in 0..n_sh {
            let t = 0.45 + 0.55 * s as f64 / (n_sh - 1).max(1) as f64;
            let p = top + o * 2.4 * t + v(0.0, 0.0, 0.9 - 0.25 * (1.0 - t) + 0.25);
            let side = v(-o[1], o[0], 0.0);
            let o2 = o + side * (0.65 * (s as f64 - 1.0) + rng.uniform(-0.2, 0.2));
            let drop = rng.uniform(3.0, 6.8);
            let sway = side * rng.uniform(-0.35, 0.35);
            let mut q = [
                p,
                p + o2 * 0.5 + v(0.0, 0.0, 0.1),
                p + o2 * 0.85 + sway + v(0.0, 0.0, -drop * 0.4),
                p + o2 * 0.95 - sway * 0.5 + v(0.0, 0.0, -drop * 0.75),
                p + o2 * 1.1 + sway * 0.3 + v(0.0, 0.0, -drop),
            ];
            let end = q[4];
            // over the water: trail into it
            if end[1] > (ye(end[0]) + 0.5) {
                q[4][2] = g + 0.2;
            } else {
                if end[2] < (g + 1.5) {
                    q[4][2] = g + 1.5;
                }
            }
            let qs = spline(&q, 3);
            f.add(Displace(even(&qs, rf(0.38)), relief(&leaf, 0.06, V3::splat(1.0)), 0.07), 0.06);
        }
    }

    // the mujina standing upright in a kimono
    let c = v(0.8, -0.5, 0.0);
    let mut feet = Vec::new();
    // stubby legs and clawed feet
    for sx in [-1.0, 1.0] {
        let ft = v(c[0] + sx * 0.7, c[1] - 0.2, g);
        feet.push(ft);
        f.add(Tube::new(&[ft + v(0.0, 0.1, 0.4), ft + v(0.0, 0.1, 1.6)], &[0.45, 0.5], false), 0.15);
        f.add(Ellipsoid(ft + v(0.0, -0.4, 0.3), v(0.5, 0.75, 0.32), M3::ID), 0.1);
        for k in 0..3 {
            f.add(
                Cone(
                    ft + v((k as f64 - 1.0) * 0.25, -1.0, 0.2),
                    ft + v((k as f64 - 1.0) * 0.28, -1.4, 0.05),
                    if rf(0.15) == 0.15 { 0.15 } else { 0.18 },
                    rf(0.1),
                ),
                0.02,
            );
        }
    }
    // kimono
    f.add(
        Dress {
            c: v(c[0], c[1], g + 1.2),
            rx: 1.6,
            ry: 1.4,
            z_top: g + 5.0,
            z_bot: g + 1.2,
            flare: 0.2,
            folds: (0.22, 9.0),
            hem_amp: 0.15,
            bead: 0.25,
            back_bulge: 0.0,
        },
        0.2,
    );
    let tc = v(c[0], c[1], g + 5.6);
    // squat body
    f.add(Ellipsoid(tc, v(1.6, 1.3, 1.4), M3::ID), 0.5);
    let oz = g + 4.8;
    // obi
    f.add(Ring(v(c[0], c[1], oz), UP, 1.55, 0.35), 0.2);
    // obi knot at the back
    f.add(Cuboid(v(c[0], c[1] + 1.75, oz + 0.1), v(0.75, 0.3, 0.38), 0.15, M3::ID), 0.15);
    f.add(Cuboid(v(c[0], c[1] + 1.8, oz - 0.45), v(0.4, 0.22, 0.45), 0.12, rot(-12.0, 0.0, 0.0)), 0.1);
    let on_body = |dx: f64, dz: f64| {
        let dy = -1.3 * (1.0 - (dx / 1.6).powi(2) - (dz / 1.4).powi(2)).max(0.02).sqrt();
        tc + v(dx, dy - 0.05, dz)
    };
    let rc = rf(0.25);
    let mut lap = Vec::new();
    let nape = tc + v(0.0, 0.5, 1.55);
    for (line, k) in [
        ([on_body(-0.45, 1.25), on_body(-0.2, 0.4), on_body(0.15, -0.55)], 0.06), // under lapel (its right)
        ([on_body(0.45, 1.25), on_body(0.15, 0.4), on_body(-0.5, -0.65)], 0.06),  // over lapel: left over right
        ([on_body(-0.45, 1.25), nape, on_body(0.45, 1.25)], 0.08),                // collar round the neck
    ] {
        let line = spline(&line, 6);
        f.add(even(&line, rc), k);
        lap.extend(line);
    }
    // bushy striped tail poking out from under the hem
    let tb = v(c[0], c[1] + 1.4, g + 1.6);
    let tl = spline(&[tb, tb + v(0.6, 1.4, -0.6), tb + v(1.6, 2.2, -0.4), tb + v(2.4, 2.4, 0.4)], 3);
    let tr = (0..tl.len())
        .map(|i| 0.9 + 0.2 * (PI * i as f64 / (tl.len() as f64 - 1.0)).sin() - 0.4 * (i as f64 / (tl.len() as f64 - 1.0)).powi(2))
        .collect::<Vec<_>>();
    f.add(Tube::new(&tl, &tr, false), 0.2);
    for i in [2, 4] {
        let d = (tl[i + 1] - tl[i - 1]).unit();
        // stripes
        f.add(Ring(tl[i], d.unit(), 1.0, 0.18), 0.05);
    }
    // short arms in sleeves: right holds a lantern on a short pole
    let sh_r = tc + v(-1.5, 0.0, 0.6);
    let hd_r = sh_r + v(-1.0, -1.2, -0.6);
    f.add(Tube::new(&[sh_r, hd_r], &[0.65, 0.45], false), 0.25);
    // sleeve
    f.add(Ellipsoid((sh_r + hd_r) / 2.0 + v(0.0, 0.3, -0.6), v(0.6, 0.75, 0.85), M3::ID), 0.25);
    f.add(Sphere(hd_r, 0.42), 0.1);
    let lp = hd_r + v(-0.2, -0.2, 0.3);
    f.add(even(&[lp + v(0.0, 0.0, -0.3), lp + v(-0.6, -0.4, 1.6)], if rf(0.25) == 0.25 { 0.25 } else { 0.28 }), 0.02);
    let lc = lp + v(-0.6, -0.4, 0.2);
    f.add(even(&[lp + v(-0.6, -0.4, 1.6), lc + v(0.0, 0.0, 0.9)], if rf(0.22) == 0.22 { 0.22 } else { 0.25 }), 0.02);
    // paper lantern
    f.add(Ellipsoid(lc, v(0.7, 0.7, 0.85), M3::ID), 0.04);
    for z in [-0.4, 0.4] {
        f.add(Ring(lc + v(0.0, 0.0, z), UP, 0.65, if rf(0.12) == 0.12 { 0.12 } else { 0.15 }), 0.01);
    }

    // the head, half badger, half blank face, under a straw hat tipped back
    let hc = tc + v(0.0, -0.3, 2.2);
    f.add(Tube::new(&[tc + UP, hc + v(0.0, 0.2, -0.6)], &[0.6, 0.55], false), 0.3);
    f.add(Ellipsoid(hc, v(1.2, 1.15, 1.2), M3::ID), 0.3);
    // badger half (its right, x < 0): snout, eye-mask stripe, small eye, ear
    // snout
    f.add(Ellipsoid(hc + v(-0.45, -1.05, -0.25), v(0.5, 0.8, 0.45), rot(0.0, 0.0, -10.0)), 0.2);
    let nose = hc + v(-0.5, -1.8, -0.2);
    // nose
    f.add(Sphere(nose, 0.24), 0.04);
    // mask stripe
    f.add(
        Tube::new(
            &[hc + v(-0.15, -1.0, 0.65), hc + v(-0.55, -1.0, 0.25), hc + v(-1.05, -0.5, 0.05), hc + v(-1.15, 0.1, 0.35)],
            &[0.22, 0.24, 0.22, 0.2],
            false,
        ),
        0.05,
    );
    let eye = hc + v(-0.6, -1.08, 0.25);
    // eye
    f.add(Sphere(eye, 0.2), 0.02);
    // ear
    f.add(Ellipsoid(hc + v(-1.0, 0.05, 0.65), v(0.32, 0.22, 0.38), M3::ID), 0.08);
    // mouth line
    f.sub(
        Tube::new(
            &[hc + v(-0.15, -1.55, -0.55), hc + v(-0.55, -1.35, -0.6), hc + v(-0.85, -0.95, -0.5)],
            &[0.07, 0.08, 0.07],
            false,
        ),
        0.03,
    );
    // blank half (its left, x > 0): smooth, egg-like, featureless
    f.add(Ellipsoid(hc + v(0.45, -0.75, 0.0), v(0.75, 0.6, 1.05), M3::ID), 0.35);
    let hz = hc + v(0.0, 0.35, 0.95);
    let (tilt, rb) = (32.0, 2.1);
    let hat = hat_fn(hz, tilt, rb);
    f.add(Func(hat, hz - v(2.4, 2.4, 1.6), hz + v(2.4, 2.4, 1.9)), 0.05);
    // left arm raised at the side, the paw gripping the brim's edge
    let sh_l = tc + v(1.5, 0.0, 0.6);
    let el_l = tc + v(2.55, -0.2, 1.4);
    let hd_l = hz + v(rb - 0.05, -0.15, 0.0);
    f.add(Tube::new(&[sh_l, el_l, hd_l], &[0.62, 0.5, 0.42], false), 0.25);
    // sleeve falling from the raised arm
    f.add(Ellipsoid(el_l + v(0.0, 0.25, -0.6), v(0.5, 0.6, 0.8), M3::ID), 0.25);
    // paw clasping the brim
    f.add(Ellipsoid(hd_l, v(0.42, 0.42, 0.5), M3::ID), 0.1);
    let head_top = hz[2] + 0.95 * tilt.to_radians().cos() - h;

    // fur on the badger parts and a lattice pattern on the kimono (near-surface voxels only)

    let amp = fp(0.08, 0.1);
    let tail = spline(&tl, 4);
    let along_tail = gradient(&tail);
    let rmax = tr.iter().copied().fold(f64::MIN, f64::max) + 0.45;
    let [tail_fur, head_fur, leg_fur] = [3, 4, 5].map(|i| [Noise3::new(0.5, SEED + i), Noise3::new(0.35, SEED + i + 1)]);
    let (pitch, line, dot) = (fp(0.85, 1.1), fp(0.07, 0.09), fp(0.06, 0.08));
    f.ripple(0.3, |p| {
        let far = |q: V3, d: f64| (p - q).len() > d;
        let round = |q: V3| (p[0] - q[0]).hypot(p[1] - q[1]);
        let (i, d) = nearest(&tail, p);
        if d < rmax && p[1] > c[1] + 1.0 {
            return fur(&tail_fur, p, tail[i], along_tail[i], i as f64 * 0.1, 22.0, amp);
        }
        let mut relief = 0.0;
        let blank = p[0] > hc[0] + 0.02 && p[1] < hc[1] + 0.25;
        if !far(hc - v(0.0, 0.3, 0.0), 2.0)
            && p[2] > hc[2] - 1.4
            && !blank
            && hat(p) > 0.3
            && far(nose, 0.4)
            && far(eye, 0.32)
            && far(hd_l, 0.8)
        {
            relief += fur(&head_fur, p, nose, v(0.15, 1.0, 0.1), (p - nose).len(), 26.0, amp * 0.8);
        }
        if feet.iter().any(|&ft| round(ft) < 1.0) && p[2] < g + 1.05 && p[2] > g + 0.35 {
            let foot = if p[0] < c[0] { feet[0] } else { feet[1] };
            return relief + fur(&leg_fur, p, foot, UP, p[2], 14.0, amp);
        }
        // kimono: a diamond lattice (hishi) with a dot in each diamond, on the robe and sleeves, not the obi or collar
        let robe = p[2] > g + 1.6 && p[2] < tc[2] + 1.05 && round(c) < 2.9 && p[1] < c[1] + 1.4 && (p[2] - oz).abs() > 0.5;
        if robe && far(hd_r, 0.75) && far(lp, 1.0) && nearest(&lap, p).1 > rc + 0.12 {
            let u = (p[1] - c[1]).atan2(p[0] - c[0]) * 1.6;
            let cell = [(u + p[2]) / pitch, (u - p[2]) / pitch];
            let edge = cell.map(|a| (a - a.round_ties_even()).abs());
            let mid = cell.map(|a| a - a.floor() - 0.5);
            let dl = edge[0].min(edge[1]) * pitch / SQRT_2;
            let dc = mid[0].hypot(mid[1]) * pitch / SQRT_2;
            relief += line * (1.0 - dl / fp(0.1, 0.15)).clamp(0.0, 1.0) - dot * (1.0 - dc / fp(0.14, 0.2)).clamp(0.0, 1.0);
        }
        relief
    });
    if cfg.fdm {
        f.map(|_, d| d - 0.2);
    }

    // clip to the base
    f.floor(h - 0.6);
    f.within(r_top - 0.3);
    let m = f.to_solid()?;
    let parts: Vec<_> = m.decompose().into_iter().filter(|p| p.volume() > 1.0).collect();
    let m = Manifold::batch_union(&parts);
    let base = textured_base(DIAM, Style::Cobblestone, SEED, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}

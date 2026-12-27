//! Mokumokuren, Medium, 25 mm base: the many-eyed paper screen of Japanese folklore, the torn shoji of an
//! abandoned house in which dozens of eyes open, one to a pane, and follow anyone who enters. A corner of the
//! ruined house stands on its rotten veranda: two shoji screens in a timber frame with a lintel and a scrap of
//! tiled eave above, their paper torn and sagging, eyes of every size staring out of the panes, a few of them
//! blinking half-shut. A fallen paper lantern and fallen roof tiles lie on the boards.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::{arange, on_base};
use crate::kits::undead::even;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 9001;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 21.5), cfg.vox(0.096));
    let nz = Noise3::new(0.6, SEED);
    let mut rng = Rng::new(SEED);
    let g = h + 0.2;
    let wood = |p: V3| 0.05 * nz.at(v(p[0] * 2.0, p[1] * 0.5, p[2] * 2.0));

    // rotten veranda of planks
    let vt = g + 1.4;
    for j in -5..6 {
        let x = j as f64 * 2.05;
        let sag = -0.12 * rng.uniform(0.0, 1.0);
        f.add(
            Displace(
                Cuboid(
                    v(x, 1.0, vt - 0.3 + sag),
                    v(fp(0.95, 1.08), 7.0, fp(0.36, 0.5)),
                    fp(0.12, 0.3),
                    rot(rng.uniform(-1.5, 1.5), 0.0, 0.0),
                ),
                &wood,
                0.06,
            ),
            0.05,
        );
    }
    // joists under the planks
    for sy in [-1.0, 1.0] {
        f.add(Cuboid(v(0.0, 1.0 + sy * 4.5, vt - 1.0), v(11.5, 0.5, 0.45), 0.1, M3::ID), 0.05);
    }
    // broken plank hole
    f.sub(Cuboid(v(4.1, -4.4, vt - 0.3), v(1.1, 1.6, 0.6), 0.2, rot(0.0, 0.0, 12.0)), 0.1);

    // posts, sill, lintel
    // plane of the screens
    let yss = 2.2;
    let (x0, x1) = (-7.6, 7.6);
    let zt = vt + 15.0;
    // long vertical grain
    let grain = |p: V3| {
        fp(1.0, 0.5)
            * (0.07 * nz.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 0.25)) + 0.03 * nz.at(v(p[0] * 6.0, p[1] * 6.0, p[2] * 0.6)))
    };
    for x in [x0, x1] {
        f.add(
            Displace(Cuboid(v(x, yss, (vt + zt) / 2.0 + 0.3), v(0.75, 0.75, (zt - vt) / 2.0 + 0.3), 0.12, M3::ID), &grain, 0.1),
            0.05,
        );
        // rot eating the foot of the post
        if !cfg.fdm {
            for (sxf, syf) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                f.sub(
                    Displace(
                        Ellipsoid(v(x + sxf * 0.8, yss + syf * 0.8, vt + 0.9 + 0.3 * rng.unit()), v(0.55, 0.55, 1.1), M3::ID),
                        |p: V3| 0.15 * nz.at(p * 4.0),
                        0.16,
                    ),
                    0.15,
                );
            }
        }
    }
    // sill with its track
    f.add(Cuboid(v(0.0, yss, vt + 0.3), v(x1, 0.6, fp(0.3, 0.5)), 0.08, M3::ID), 0.05);
    // lintel
    f.add(Displace(Cuboid(v(0.0, yss, zt + 0.4), v(x1 + 0.9, 0.7, 0.6), 0.1, M3::ID), &wood, 0.06), 0.05);

    // eave of round tiles over a rafter end
    let er = rot(25.0, 0.0, 0.0);
    let ec = v(0.0, yss - 1.2, zt + 0.55);
    f.add(Cuboid(ec, v(x1 + 1.2, 2.6, fp(0.3, 0.5)), 0.1, er), 0.1);
    for (ti, x) in arange(x0 - 0.6, x1 + 0.7, 1.2).enumerate() {
        if ti == 9 {
            // a broken tile gap
            continue;
        }
        // its neighbour cracked and slipped down the slope
        if ti == 10 {
            let a = ec + v(x, 0.0, 0.0) + er * v(0.0, 1.6, 0.35);
            let b = ec + v(x, 0.0, 0.0) + er * v(0.0, -3.1, 0.35);
            f.add(Cone(a, b, 0.42, 0.45), 0.06);
            if !cfg.fdm {
                f.sub(Cuboid((a + b) / 2.0, v(0.6, 0.08, 0.6), 0.0, er), 0.02);
            }
            continue;
        }
        let a = ec + v(x, 0.0, 0.0) + er * v(0.0, 2.4, 0.35);
        let b = ec + v(x, 0.0, 0.0) + er * v(0.0, -2.6, 0.35);
        f.add(Cone(a, b, fp(0.42, 0.52), fp(0.45, 0.55)), 0.06);
        f.add(Sphere(b, fp(0.48, 0.58)), 0.05);
    }
    // bargeboards along the ends of the eave
    for sx in [-1.0, 1.0] {
        f.add(Cuboid(ec + v(sx * (x1 + 1.25), 0.0, 0.0) + er * v(0.0, -0.1, 0.25), v(fp(0.25, 0.5), 2.75, 0.55), 0.08, er), 0.05);
    }
    // a cobweb strung in the top corner between the left post and the lintel
    if !cfg.fdm {
        let cw = v(x0 + 0.75, yss - 0.9, zt - 0.2);
        let spokes = linspace(0.0, PI / 2.0, 4).map(|a: f64| cw + v(2.6 * a.cos(), 0.0, -2.6 * a.sin())).collect::<Vec<_>>();
        for q in spokes.iter().copied() {
            f.add(even(&[cw, q], 0.3), 0.04);
        }
        for rr in [1.1, 1.9] {
            let arc = linspace(0.0, PI / 2.0, 6).map(|a: f64| cw + v(rr * a.cos(), 0.0, -rr * a.sin())).collect::<Vec<_>>();
            let arc = arc
                .iter()
                .copied()
                .enumerate()
                .map(|(i, q)| cw + (q - cw) * (1.0 - 0.06 * (i as f64 * PI / 5.0).sin()))
                .collect::<Vec<_>>();
            f.add(even(&arc, 0.3), 0.04);
        }
    }
    let head_top = ec[2] + 1.6 - h;

    // two shoji screens: paper web, kumiko lattice, torn panes, eyes
    // half thickness of the paper web
    let ts = fp(0.4, 0.52);
    // paper mid-plane (FDM: flush with the back of the frame)
    let py = yss + fp(0.12, -0.1);
    // kumiko bars' offset from the screen plane
    let by = fp(-0.2, -0.5);
    let (nx, nzs) = (2, 4);
    let mut cells = Vec::new();
    for (s, (xa, xb)) in [(x0 + 0.75, -0.05), (0.05, x1 - 0.75)].into_iter().enumerate() {
        let (za, zb) = (vt + 0.6, zt - 0.2);
        let cx = (xa + xb) / 2.0;
        // frame block
        f.add(Cuboid(v(cx, yss, (za + zb) / 2.0), v((xb - xa) / 2.0, 0.45, (zb - za) / 2.0), 0.06, M3::ID), 0.0);
        // opening
        f.sub(Cuboid(v(cx, yss, (za + zb) / 2.0), v((xb - xa) / 2.0 - 0.5, 0.6, (zb - za) / 2.0 - 0.5), 0.0, M3::ID), 0.0);
        let w = (xb - xa - 1.0) / nx as f64;
        let hs = (zb - za - 1.0) / nzs as f64;
        let pbox = Cuboid(v(cx, py, (za + zb) / 2.0), v((xb - xa) / 2.0 - 0.4, ts, (zb - za) / 2.0 - 0.4), 0.0, M3::ID);
        let washi = Noise3::new(0.25, SEED + 3);
        // sagging back between the bars, with long-fibred washi grain
        let paper = |p: V3| {
            let V3([xs, ys, z]) = p;
            let sag = fp(0.06, 0.0) * ((PI * (xs - xa - 0.5) / w).sin() * (PI * (z - za - 0.5) / hs).sin()).abs();
            pbox.at(v(xs, ys - sag, z)) + 0.03 * washi.at(v(xs, ys, z * 0.3))
        };
        let (lo, hi) = pbox.bbox();
        f.add(Func(&paper, lo - V3::splat(0.3), hi + V3::splat(0.3)), 0.0);
        for i in 1..nx {
            // vertical bars, wide and shallow
            f.add(
                Cuboid(v(xa + 0.5 + i as f64 * w, yss + by, (za + zb) / 2.0), v(0.42, 0.22, (zb - za) / 2.0 - 0.4), 0.06, M3::ID),
                0.0,
            );
        }
        for j in 1..nzs {
            // horizontal bars
            f.add(Cuboid(v(cx, yss + by, za + 0.5 + j as f64 * hs), v((xb - xa) / 2.0 - 0.4, 0.22, 0.42), 0.06, M3::ID), 0.0);
        }
        for i in 0..nx {
            for j in 0..nzs {
                cells.push((s, v(xa + 0.5 + (i as f64 + 0.5) * w, yss, za + 0.5 + (j as f64 + 0.5) * hs), w, hs));
            }
        }
    }
    let order = rng.permutation(cells.len());
    let torn = &order[..3];
    let eyes = &order[4..4 + cells.len() / 2 + 1];
    for (k, (_, c, w, hs)) in cells.iter().copied().enumerate() {
        // a torn pane: a ragged hole through the paper, its edge fringed with torn flaps
        if torn.contains(&k) {
            let ragged = Displace(
                Ellipsoid(c + v(0.0, 0.1, 0.0), v(w * 0.33, 1.2, hs * 0.28), M3::ID),
                |p: V3| fp(0.14, 0.06) * nz.at(p * 3.0),
                0.15,
            );
            f.sub(ragged, 0.05);
            continue;
        }
        if !eyes.contains(&k) {
            continue;
        }
        // almond eyes of varied size, kept inside the pane
        let r = ((w / 2.0 - 0.5) / 1.4).min(hs * 0.3) * rng.uniform(0.72, 1.0);
        // paper front
        let pf = py - ts;
        let mut e = c + v(0.0, 0.0, rng.uniform(-0.15, 0.15) * hs);
        e[1] = pf;
        // almond opening in the paper
        f.sub(Ellipsoid(e, v(r * 1.3, 0.35, r * 0.64), M3::ID), 0.05);
        let blink = rng.unit() < 0.2;
        // eyeball, bulging a little out of the opening
        f.add(Ellipsoid(e + v(0.0, 0.12, 0.0), v(r * 1.25, 0.42, r * 0.62), M3::ID), 0.04);
        // a shut eye: the lid drawn down, a lash line across it
        if blink {
            f.add(Ellipsoid(e + v(0.0, -0.05, 0.0), v(r * 1.25, 0.4, r * 0.6), M3::ID), 0.05);
            f.sub(
                even(
                    &linspace(-1.05, 1.05, 7)
                        .map(|x: f64| e + v(x * r, -0.42, -0.08 * r - 0.25 * r * (1.0 - x * x)))
                        .collect::<Vec<_>>(),
                    rf(0.14),
                ),
                0.04,
            );
        } else {
            let look = v(rng.uniform(-0.3, 0.3) * r, 0.0, rng.uniform(-0.1, 0.1) * r);
            // iris disc
            f.add(Ellipsoid(e + look + v(0.0, -0.32, 0.0), v(r * 0.5, 0.14, r * 0.5), M3::ID), 0.04);
            // pupil
            f.sub(Sphere(e + look + v(0.0, -0.42 - (r * 0.2).max(rf(0.2)) * 0.6, 0.0), (r * 0.2).max(rf(0.2))), 0.02);
        }
        let lt = fp(0.3, 0.45);
        // crisp lids: a raised rim round the almond, heavier above
        for sz in [1.0, -1.0] {
            let pts = linspace(0.08, PI - 0.08, 9)
                .map(|t: f64| e + v(r * 1.32 * t.cos(), -0.08, sz * r * 0.66 * t.sin()))
                .collect::<Vec<_>>();
            f.add(even(&pts, lt * (if sz > 0.0 { 1.25 } else { 1.0 })), 0.05);
        }
    }

    // a fallen paper lantern and fallen roof tiles on the boards
    let lc = v(-4.8, -4.6, vt + fp(0.95, 0.75));
    let rl = rot(70.0, 0.0, 30.0);
    let ax = rl * UP;
    // the paper body, resting on the boards
    f.add(Ellipsoid(lc, v(1.1, 1.1, 1.45), rl), 0.25);
    // torn on its upper side, facing the viewer
    let side = v(0.2, -0.6, 0.77) / v(0.2, -0.6, 0.77).len();
    if !cfg.fdm {
        // torn side, a dark pocket
        f.sub(
            Displace(Ellipsoid(lc + side * 1.15 + ax * 0.2, v(0.75, 0.85, 0.85), rl), |p: V3| 0.15 * nz.at(p * 4.0), 0.16),
            0.05,
        );
    }
    // bamboo ribs
    if !cfg.fdm {
        for s in linspace(-1.05, 1.05, 7) {
            f.add(Ring(lc + ax * s, ax.unit(), 1.1 * (1.0 - (s / 1.45).powi(2)).max(0.08).sqrt() + 0.05, fp(0.22, 0.32)), 0.08);
        }
    }
    // the frame: rims top and bottom, and the hanging hoop
    for s in [-1.0, 1.0] {
        f.add(Ring(lc + ax * s * 1.35, ax.unit(), 0.6, fp(0.22, 0.48)), 0.05);
    }
    f.add(Ring(lc + ax * 1.75, (rl * v(1.0, 0.0, 0.0)).unit(), 0.45, fp(0.18, 0.48)), 0.05);
    for (x, y, a) in [(3.0, -6.2, 20.0), (5.0, -5.0, -40.0), (1.6, -3.8, 70.0)] {
        let c = v(x, y, vt + fp(0.2, 0.0));
        let d = rot(0.0, 0.0, a) * v(1.0, 0.0, 0.0);
        f.add(Cone(c - d * 1.1, c + d * 1.1, fp(0.42, 0.52), fp(0.45, 0.55)), 0.2);
    }
    figure(on_base(cfg, f, DIAM, Style::Flagstone, SEED)?, &[("head_top", head_top)])
}

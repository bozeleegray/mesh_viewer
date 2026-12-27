//!
use crate::geom::{linspace, modulo, v, M3, V3};
use crate::kits::infernal::{chained_figure, glyph, hook, lava_plate, pol, square_frustum};
use crate::kits::underdark::ball;
use crate::kits::village::{arange, bx, chain, cyl, diff, hull, hull_points, prism_on, union, G};
use crate::kits::village_props::skull;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// prism map: profile (x, z), extruded towards -Y
const XZ: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(236);
    let hp = G / 2.0 - 0.2;
    // die foot, cornice foot, shaft foot, shaft head
    let (zd, zc, zs, zt) = (6.4, 24.0, 27.0, 73.0);
    // half-sizes: die, shaft foot, shaft head
    let (hd, h0, h1) = (7.2, 6.3, 3.9);
    let m = vec![
        square_frustum(11.0, 0.5, 10.6, 4.8, 0.0, 0.0),
        square_frustum(10.1, 4.7, 9.7, zd, 0.0, 0.0),
        bx(-hd, hd, -hd, hd, zd - 0.1, zc + 0.1),
        square_frustum(hd, zc - 1.6, hd + 1.7, zc + 0.2, 0.0, 0.0),
        square_frustum(hd + 1.7, zc + 0.19, hd + 1.7, zc + 1.4, 0.0, 0.0),
        square_frustum(hd + 1.0, zc + 1.3, h0 - 0.2, zs + 0.6, 0.0, 0.0),
    ];
    // edges cut back 1 mm
    let shaft = &square_frustum(h0, zs - 1.0, h1, zt, 0.0, 0.0)
        ^ &square_frustum(2.0_f64.sqrt() * (h0 - 0.5), zs - 1.0, 2.0_f64.sqrt() * (h1 - 0.5), zt, 0.0, 0.0)
            .rotate(0.0, 0.0, 45.0);
    let (mut cut, mut add) = (Vec::new(), Vec::new());
    let lean = ((h0 - h1) / (zt - zs + 1.0)).atan().to_degrees();
    let half = |z: f64| h0 + (h1 - h0) * (z - zs + 1.0) / (zt - zs + 1.0);
    for f in 0..4 {
        let ro = |q: &Manifold| q.rotate(0.0, 0.0, 90.0 * f as f64);
        // face frame of the shaft
        let lay = |q: &Manifold| ro(&q.rotate(-lean, 0.0, 0.0).translate(0.0, -h0, zs - 1.0));
        let mut z = 3.4;
        // five sunk panels, each with a raised mark
        for k in 0..5 {
            let h = 7.8 - 0.55 * k as f64;
            let b = half(zs - 1.0 + z + h) - 1.9;
            let a = half(zs - 1.0 + z) - 1.9;
            // FDM: the marks stand proud of the plain face
            if !cfg.fdm {
                cut.push(lay(&prism_on(
                    &[[-a, z], [a, z], [b, z + h], [0.0, z + h + 0.9], [-b, z + h]],
                    -0.7,
                    2.0,
                    XZ,
                    V3::splat(0.0),
                )));
            }
            add.push(lay(&glyph(
                cfg,
                (5 * f + 3 * k) as usize,
                2.0 * b - 0.8,
                h - 1.2,
                cfg.pick(-0.1, -0.65),
                0.8,
                Some(cfg.pick(0.85, 1.45)),
            )
            .translate(0.0, 0.0, z + 0.75)));
            z += h + 1.75;
        }
        add.push(ro(&chained_figure(cfg, f).translate(0.0, -hd + 0.15, zd)));
        // fangs under the cornice, between the chains
        for x in [-5.9, -2.0, 0.0, 2.0, 5.9] {
            let ln = if x != 0.0 { 2.6 } else { 3.6 };
            add.push(ro(&hull(&[
                ball(cfg, x, -hd - 0.4, zc - 0.7, 0.95, [1.0, 1.0, 1.0], 12),
                ball(cfg, x, -hd - 0.15, zc - 0.7 - ln, cfg.pick(0.35, 0.5), [1.0, 1.0, 1.0], 10),
            ])));
        }
        // skulls along the lower step
        for x in [-5.2, 0.0, 5.2] {
            add.push(ro(&skull(cfg, x, -10.9, 3.75, 2.7, 0.0)));
        }
        // rivets on the cornice band
        for x in linspace(-7.6, 7.6, 7) {
            add.push(ro(&ball(cfg, x, -hd - 1.7, zc + 0.8, 0.55, [1.0, 0.8, 1.0], 12)));
        }
        // claw horns on the plinth corners, clasping the die and flaring past the cornice
        let c = ro(&hook(
            cfg,
            &[v(10.3, -10.3, 2.4), v(11.6, -11.6, 11.0), v(7.4, -7.4, 20.0), v(10.8, -10.8, 28.5)],
            1.75,
            cfg.pick(0.45, 0.6),
            14,
            14,
        ));
        add.push(c.clone());
        add.extend([
            ro(&chain(&[v(9.0, -11.0, 3.2), v(10.9, -11.9, 2.0)], &[1.1, 0.7], 12)),
            ro(&chain(&[v(11.0, -9.0, 3.2), v(11.9, -10.9, 2.0)], &[1.1, 0.7], 12)),
        ]);
    }
    // glowing cracks: jagged clefts down the shaft edges, with side branches between the panels
    let rc = cfg.pick(0.42, 0.5);
    // clefts that climb the die on both sides of the figure
    for f in 0..4 {
        for q in [-1.0, 1.0] {
            let (mut p, mut z) = (Vec::new(), zd + 0.4);
            while z < zc - 6.5 {
                p.push(v(q * (hd - 1.3 - 1.3 * modulo(p.len() as f64, 2.0) - rng.uniform(0.0, 0.5)), -hd, z));
                z += rng.uniform(1.5, 2.6);
            }
            let p2 = vec![p[p.len() / 2], p[p.len() / 2] + V3([-q * 2.0, 0.0, 1.6]), p[p.len() / 2] + V3([-q * 2.6, 0.0, 3.4])];
            cut.push(
                union(&{
                    let mut list = Vec::new();
                    for l in [p, p2] {
                        for (a, b) in l.windows(2).map(|w| (w[0], w[1])) {
                            list.push(hull(&[
                                ball(cfg, a[0], a[1], a[2], rc, [1.0, 1.0, 1.0], 8),
                                ball(cfg, b[0], b[1], b[2], rc, [1.0, 1.0, 1.0], 8),
                            ]));
                        }
                    }
                    list
                })
                .rotate(0.0, 0.0, 90.0 * f as f64),
            );
        }
    }
    for f in 0..4 {
        let (mut z, mut pts, mut q) = (zs + 1.5 + 2.0 * f as f64, Vec::new(), 1.0);
        // zigzag down the middle of the cut-back edge
        while z < zt - 4.0 - 3.0 * modulo(f as f64, 2.0) {
            let (h, e) = (half(z) - 0.5, q * rng.uniform(0.12, 0.28));
            pts.push(v(h + e, -h + e, z));
            z += rng.uniform(1.5, 2.8);
            q = -q;
        }
        let mut c = pts
            .windows(2)
            .map(|w| (w[0], w[1]))
            .map(|(a, b)| {
                hull(&[
                    ball(cfg, a[0], a[1], a[2], rc, [1.0, 1.0, 1.0], 10),
                    ball(cfg, b[0], b[1], b[2], rc, [1.0, 1.0, 1.0], 10),
                ])
            })
            .collect::<Vec<_>>();
        // FDM: a line of long gashes instead of one fine crack
        if cfg.fdm {
            c = arange(zs + 4.0 + f as f64, zt - 5.0, 7.4)
                .into_iter()
                .map(|z| ball(cfg, half(z) - 0.3, -half(z) + 0.3, z, 0.75, [1.0, 1.0, 2.4], 12))
                .collect::<Vec<_>>();
        }
        cut.push(union(&c).rotate(0.0, 0.0, 90.0 * f as f64));
    }
    let m = diff(&union(&[m, vec![shaft]].concat()), &cut);
    // shattered head, hidden pin, drifting shards and the floating tip
    for f in 0..4 {
        let t = 1.4 + 1.6 * rng.uniform(0.2, 1.0);
        add.push(
            hull_points(&[
                v(h1 - 0.15, -h1 + 0.15, zt - 0.5),
                v(h1 - 2.9, -h1 + 0.15, zt - 0.5),
                v(h1 - 0.15, -h1 + 2.9, zt - 0.5),
                v(h1 - 2.2, -h1 + 2.2, zt - 0.5),
                v(h1 - 0.7, -h1 + 0.6, zt + t),
                v(h1 - 1.4, -h1 + 0.7, zt + t - 0.3),
                v(h1 - 0.8, -h1 + 1.5, zt + t - 0.4),
            ])
            .rotate(0.0, 0.0, 90.0 * f as f64),
        );
        let [x, y] = pol(1.7, 90.0 * f as f64 + 20.0);
        let zz = zt + 2.4 + 0.9 * f as f64;
        let o = hull_points(&[
            v(1.5, 0.0, 0.0),
            v(-1.4, 0.2, 0.1),
            v(0.0, 1.2, 0.0),
            v(0.1, -1.2, 0.0),
            v(0.2, 0.0, 1.7),
            v(0.0, 0.1, -1.6),
        ]);
        add.push(o.rotate(15.0, 20.0, 70.0 * f as f64).translate(x, y, zz));
    }
    add.push(cyl(0.0, 0.0, zt - 1.0, cfg.pick(1.05, 1.2), 9.0, 16));
    let zq = zt + 5.0;
    let tip =
        union(&[square_frustum(0.9, zq, 4.0, zq + 4.4, 0.0, 0.0), square_frustum(4.0, zq + 4.39, 0.55, zq + 19.0, 0.0, 0.0)]);
    let mut tip = &tip + &square_frustum(4.0, zq + 4.39, 4.0, zq + 5.6, 0.0, 0.0);
    for f in 0..4 {
        let tl = f64::atan(3.45 / 14.6).to_degrees();
        tip = if cfg.fdm {
            tip.clone()
        } else {
            &tip - &glyph(cfg, [0.0, 2.0, 8.0, 6.0][f as usize] as usize, 3.0, 4.4, -0.4, 1.0, Some(cfg.pick(0.6, 0.75)))
                .rotate(-tl, 0.0, 0.0)
                .translate(0.0, -4.0 + 3.45 / 14.6 * 2.6, zq + 4.4 + 2.6)
                .rotate(0.0, 0.0, 90.0 * f as f64)
        };
    }
    add.push(tip);
    let keep = square_frustum(11.0, 0.0, 11.0, 5.0, 0.0, 0.0);
    let m = &union(&[vec![lava_plate(cfg, hp, hp, &mut rng, cfg.pick(4.2, 7.0), &keep), m], add].concat())
        ^ &bx(-hp, hp, -hp, hp, 0.0, 200.0);
    Ok(Built { pieces: vec![("obelisk", m)], info: Vec::new() })
}

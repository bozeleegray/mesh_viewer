//! Ranger's Lookout (1x1). Pieces: base, lookout.
use crate::geom::{v, V3};
use crate::kits::forest::{small_plate, small_toadstool, SMALL_HP};
use crate::kits::village::{bx, chain, cone, cyl, rod, sphere, union};
use crate::kits::village_organic::{bark_trunk, buttress_roots, leaf_spray};
use crate::kits::village_props::{deck, ladder, pin, stilts_lashing};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// moss plate height (top surface)
const PH: f64 = 2.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(322);
    // limb tips = deck underside
    let z_p = 48.0;
    let z_fork = 32.0;
    // limb tip offset
    let q = 7.0;
    let tips = {
        let mut list = Vec::new();
        for sy in [-1.0, 1.0] {
            for sx in [-1.0, 1.0] {
                list.push([sx * q, sy * q]);
            }
        }
        list
    };
    let tr = |z: f64| -> f64 { 2.6 + 2.0 * (-(z - PH) / 3.0).exp() - 0.006 * (z - 8.0).max(0.0) };
    let trunk = bark_trunk(cfg, 0.0, 0.0, PH - 0.3, z_fork + 1.5, &tr, &mut rng, 9, Some([PH + 1.0, z_fork]));
    let roots_ = buttress_roots(cfg, 0.0, 0.0, 3.6, &[20.0, 110.0, 200.0, 300.0, 160.0], &mut rng, 5.0, 5.5, 2.0);
    let (mut limbs, mut pins) = (Vec::new(), Vec::new());
    for [x, y] in tips.iter().copied() {
        let r_f = tr(z_fork);
        let p0 = [0.25 * x / q, 0.25 * y / q, z_fork - 1.0];
        let p1 = [x * 0.55, y * 0.55, z_fork + 7.5];
        let p2 = [x, y, z_p - 3.5];
        limbs.push(chain(&[V3(p0), V3(p1), V3(p2)], &[r_f * 0.75, 1.75, 1.6], cfg.seg(24)));
        limbs.push(cyl(x, y, z_p - 3.6, 1.6, 3.6, cfg.seg(24)));
        pins.push(pin(cfg, x, y, z_p));
    }
    // snapped branch stubs and one living twig with leaves on the trunk
    let mut stubs: Vec<Manifold> = Vec::new();
    for [a, z, l] in [[40.0_f64, 14.0, 3.6], [215.0, 22.0, 3.0], [300.0, 27.0, 2.6]] {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        let r0 = tr(z);
        stubs.push(chain(
            &[v(r0 * 0.5 * c, r0 * 0.5 * s, z - 0.6), v((r0 + l) * c, (r0 + l) * s, z + l * 1.0)],
            &[1.2, cfg.r_haft(0.8)],
            cfg.seg(16),
        ));
    }
    let twig = chain(&[v(1.0, -1.0, 18.0), v(6.5, -4.8, 23.5), v(9.4, -6.4, 27.0)], &[1.2, 0.9, cfg.r_haft(0.55)], cfg.seg(20));
    let leaves = leaf_spray(cfg, v(9.4, -6.4, 27.4), -40.0, &mut rng, 6, 1.9);
    // cross bar under the deck front, tied to the two front limbs; the rope ladder hangs from it
    let zbar = z_p - 3.0;
    let bar = union(&[
        rod(v(-q - 0.6, -q, zbar), v(q + 0.6, -q, zbar), 0.95, cfg.seg(20)),
        stilts_lashing(cfg, -q, -q, zbar - 0.7, 1.7, 1),
        stilts_lashing(cfg, q, -q, zbar - 0.7, 1.7, 1),
    ]);
    let lad = ladder(cfg, [0.0, -10.6, PH - 0.2], [0.0, -q - 1.05, zbar - 0.2], 5.0, 13, 0.5, 0.45, 0.0);
    let knots = [-1.0, 1.0]
        .into_iter()
        .map(|sx| sphere(cfg.r_haft(0.5) + 0.4, cfg.seg(16)).translate(sx * 2.5, -10.6, PH + 0.2))
        .collect::<Vec<_>>();
    let shrooms = vec![
        small_toadstool(cfg, 9.6, 9.0, PH - 0.2, 2.4, 1.5),
        small_toadstool(cfg, -9.8, 8.4, PH - 0.2, 3.0, 1.8),
        small_toadstool(cfg, -10.8, 10.4, PH - 0.2, 1.6, 1.0),
    ];
    let plate = small_plate(cfg, &mut rng, &[[0.0, 0.0, 9.0], [0.0, -10.6, 3.6]]);
    let base = &union(&[vec![plate, trunk, roots_, twig, leaves, bar, lad], limbs, pins, stubs, knots, shrooms].concat())
        ^ &bx(-SMALL_HP, SMALL_HP, -SMALL_HP, SMALL_HP, -1.0, 200.0);
    // lookout: square plank deck on the four limb pins, corner posts, splayed rails, lantern
    let big_a = 12.5;
    let (deck_, zt) = deck(cfg, &[(-big_a, big_a, -big_a, big_a, "x", vec!["x0", "x1", "y0", "y1"])], &mut rng, z_p, &tips);
    let c = 10.6;
    let cp = cfg.pick(0.95, 1.0);
    let h_post = 13.0;
    let posts = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(union(&[
                    cyl(sx * c, sy * c, zt - 0.3, cp, h_post + 0.3, cfg.seg(20)),
                    sphere(cp * 1.25, cfg.seg(16)).translate(sx * c, sy * c, zt + h_post),
                ]));
            }
        }
        list
    };
    let (e, s_end) = (11.6, 7.4);
    let rr = cfg.r_haft(0.55);
    let sr = cfg.r_haft(0.75);
    let mut rail: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let pc = [sx * c, sy * c];
            for [x, y] in [[sx * s_end, sy * e], [sx * e, sy * s_end]] {
                if sy < 0.0 && x.abs() < 8.0 {
                    // front opening over the ladder
                    continue;
                }
                rail.push(cyl(x, y, zt - 0.3, sr, 9.8, cfg.seg(16)));
                rail.push(sphere(sr * 1.15, cfg.seg(16)).translate(x, y, zt + 9.6));
                for zr in [zt + 4.6, zt + 9.0] {
                    rail.push(rod(v(pc[0], pc[1], zr), v(x, y, zr), rr, cfg.seg(24)));
                }
            }
            for zr in [zt + 4.6, zt + 9.0] {
                rail.push(stilts_lashing(cfg, pc[0], pc[1], zr - 0.5, cp, 1));
            }
        }
    }
    // lantern on a short bracket on the outer side of the back-left post, outside the 25 mm circle
    let lz = zt + h_post - 1.0;
    let (lx, ly) = (-11.45, 11.45);
    let lr = 1.0;
    let lantern = union(&[
        rod(v(-c, c, lz), v(lx, ly, lz), cfg.r_haft(0.5), cfg.seg(24)),
        rod(v(lx, ly, lz), v(lx, ly, lz - 2.0), cfg.r_haft(0.4), cfg.seg(24)),
        cyl(lx, ly, lz - 5.6, lr, 3.6, cfg.seg(16)),
        cone(lx, ly, lz - 2.1, lr, 0.45, 0.9, cfg.seg(16)),
        cone(lx, ly, lz - 6.2, 0.45, lr, 0.65, cfg.seg(16)),
    ]);
    let lookout = &union(&[vec![deck_], posts, rail, vec![lantern]].concat())
        ^ &bx(-SMALL_HP - 0.1, SMALL_HP + 0.1, -SMALL_HP - 0.1, SMALL_HP + 0.1, -1.0, 200.0);
    Ok(Built { pieces: vec![("base", base), ("lookout", lookout)], info: Vec::new() })
}

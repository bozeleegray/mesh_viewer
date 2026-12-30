//! Ranger's Lookout (1x1). A bear has climbed the trunk after the wild bees' nest under the fork. Pieces: base, lookout.
use crate::geom::{v, V3};
use crate::kits::forest::{small_plate, small_toadstool, SMALL_HP};
use crate::kits::village::{bx, chain, cone, cyl, diff, rod, sphere, union};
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
    let base = &union(&[vec![plate, trunk, roots_, twig, leaves, bar, lad, bees_nest(cfg), bear(cfg)], limbs, pins, stubs, knots, shrooms].concat())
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

/// Ellipsoid with the half axes r round p.
fn ell(cfg: &Cfg, p: [f64; 3], r: [f64; 3]) -> Manifold {
    sphere(1.0, cfg.seg(24)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2])
}

/// Middle of the wild bees' nest; it hangs from the front left limb.
const NEST: V3 = V3([-5.6, -4.7, 33.6]);

/// A bee that sits at p.
fn bee(cfg: &Cfg, p: V3) -> Manifold {
    let g = cfg.pick(1.0, 1.25);
    let wing = |q: f64| ell(cfg, [p[0] + q * 0.55 * g, p[1], p[2] + 0.45 * g], [0.6 * g, 0.4 * g, 0.4 * g]);
    union(&[ell(cfg, p.0, [0.5 * g, 0.5 * g, 0.75 * g]), wing(-1.0), wing(1.0)])
}

/// The nest: combs in layers with a hole at the front, honey that runs from it down to the bear's paw, three bees.
fn bees_nest(cfg: &Cfg) -> Manifold {
    let at = |x: f64, y: f64, z: f64| NEST + v(x, y, z);
    let layers = [(-1.9, 1.5), (-0.7, 2.2), (0.6, 2.4), (1.8, 1.8)];
    let mut out: Vec<Manifold> = layers.iter().map(|&(z, r)| ell(cfg, at(0.0, 0.0, z).0, [r, r, 1.0])).collect();
    out.push(chain(&[at(0.0, 0.0, -1.6), at(0.0, 0.0, 1.6)], &[1.3, 1.5], cfg.seg(20)));
    out.push(chain(&[at(0.0, 0.0, 1.8), v(-4.7, -4.6, 40.4)], &[1.3, 1.1], cfg.seg(16)));
    let nest = diff(&union(&out), &[sphere(0.75, cfg.seg(16)).translate(NEST[0], NEST[1] - 2.3, NEST[2] - 0.5)]);
    let honey = chain(&[at(-0.2, -0.3, -2.2), at(-0.5, 0.0, -3.4)], &[0.8, 0.55], cfg.seg(14));
    let bees = [at(-1.5, -1.8, 0.8), at(1.3, -1.6, 1.6), at(-1.7, -1.2, -1.2)].map(|p| bee(cfg, p));
    &union(&[nest, honey]) + &union(&bees)
}

/// The bear, belly against the left side of the trunk: one paw round it, the other one under the nest, a bee on its nose.
fn bear(cfg: &Cfg) -> Manifold {
    let s = cfg.seg(24);
    let claw = cfg.pick(0.36, 0.5);
    let (rump, chest) = (v(-5.4, 0.0, 13.5), v(-5.2, 0.0, 19.0));
    let mut out = vec![
        chain(&[rump, chest], &[3.1, 2.7], cfg.seg(32)),
        ell(cfg, [-5.9, 0.0, 20.2], [2.0, 2.2, 2.0]),
        sphere(0.9, s).translate(-8.4, 0.0, 12.9),
    ];
    // tufts of the coat, pointing down
    for k in 0..5 {
        let z = 12.4 + 1.8 * k as f64;
        let r = 3.1 - 0.4 * ((z - rump[2]) / 5.5).clamp(0.0, 1.0);
        for j in 0..4 {
            let a = (-66.0 + 40.0 * j as f64 + if k % 2 == 0 { 0.0 } else { 14.0 }).to_radians();
            let p = v(-5.3 - 0.93 * r * a.cos(), 0.93 * r * a.sin(), z);
            let q = v(-5.3 - (r + 0.3) * a.cos(), (r + 0.3) * a.sin(), z - 1.7);
            out.push(chain(&[p, q], &[0.75, cfg.pick(0.4, 0.5)], cfg.seg(12)));
        }
    }
    // head, turned up to the nest: d to the nose, w to the crown, e to the side
    let d = v(-0.35, -0.62, 0.70);
    let d = d / d.len();
    let w = v(-1.0, 0.0, 0.0) + d * d[0];
    let w = w / w.len();
    let e = d.cross(w);
    let c = v(-5.3, 0.2, 24.3);
    let nose = c + d * 3.7 + w * 0.2;
    out.push(chain(&[v(-5.4, 0.0, 20.6), c], &[2.2, 1.9], s));
    out.push(sphere(2.1, s).translate(c[0], c[1], c[2]));
    out.push(chain(&[c + d * 1.0, c + d * 3.2], &[1.35, 0.95], s));
    out.push(sphere(0.65, s).translate(nose[0], nose[1], nose[2]));
    for q in [-1.0, 1.0] {
        let (ear, eye) = (c + w * 1.5 + e * (1.5 * q) - d * 0.5, c + d * 1.45 + w * 1.25 + e * (0.85 * q));
        let hollow = ear + d * 0.75 + w * 0.2;
        out.push(&sphere(0.95, s).translate(ear[0], ear[1], ear[2]) - &sphere(0.5, 14).translate(hollow[0], hollow[1], hollow[2]));
        out.push(sphere(cfg.pick(0.4, 0.5), 14).translate(eye[0], eye[1], eye[2]));
    }
    out.push(bee(cfg, nose + v(0.0, 0.0, 0.9)));
    // hind legs, their claws in the bark
    for q in [-1.0, 1.0] {
        let foot = v(-1.5, q * 3.1, 9.4);
        out.push(chain(&[v(-5.2, q * 1.9, 12.6), v(-4.4, q * 3.7, 11.6), foot], &[2.0, 1.5, 1.1], s));
        for t in [-0.7, 0.0, 0.7] {
            out.push(chain(&[foot + v(0.4, 0.0, t), foot + v(1.6, -0.5 * q, t + 0.1)], &[0.5, claw], 10));
        }
    }
    // the paw round the trunk
    let paw = v(-0.6, 3.4, 22.8);
    out.push(chain(&[v(-5.0, 1.8, 19.8), v(-3.6, 4.2, 21.6), paw], &[1.6, 1.25, 1.1], s));
    for t in [-0.7, 0.0, 0.7] {
        out.push(chain(&[paw + v(0.4, 0.0, t), paw + v(1.7, -0.5, t + 0.1)], &[0.5, claw], 10));
    }
    // the paw under the honey
    let cup = NEST + v(-0.6, 0.1, -4.0);
    out.push(chain(&[v(-5.6, -1.7, 19.8), v(-7.4, -4.2, 24.6), cup], &[1.6, 1.25, 1.1], s));
    for t in [-0.8, 0.0, 0.8] {
        out.push(chain(&[cup + v(t, -0.6, 0.2), cup + v(1.2 * t, -1.5, 1.2)], &[0.5, claw], 10));
    }
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bodies(m: &Manifold) -> usize {
        m.status().unwrap();
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// Bear and nest are whole, the bear holds on to the trunk, and both stay under the deck and over the plate.
    #[test]
    fn the_bear_reaches_the_honey() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let trunk = cyl(0.0, 0.0, 2.0, 2.4, 31.0, 24);
            assert_eq!(bodies(&bear(cfg)), 1, "fdm {fdm}");
            assert_eq!(bodies(&bees_nest(cfg)), 1, "nest, fdm {fdm}");
            assert_eq!(bodies(&union(&[trunk, bear(cfg), bees_nest(cfg)])), 1, "fdm {fdm}");
            // the limb that carries the nest, as in `build`
            let limb = chain(&[v(-3.85, -3.85, 39.5), v(-7.0, -7.0, 44.5)], &[1.75, 1.6], 16);
            assert_eq!(bodies(&(&limb + &bees_nest(cfg))), 1, "on the limb, fdm {fdm}");
            let b = crate::kits::village::bounds(&(&bear(cfg) + &bees_nest(cfg)));
            assert!(b[0] > -SMALL_HP && b[1] > -SMALL_HP && b[4] < SMALL_HP && b[5] < 48.0, "{b:?}, fdm {fdm}");
        }
    }
}

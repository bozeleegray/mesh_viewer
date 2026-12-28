//! Faerie Dragon, Tiny, 25 mm base: a cat-sized, playful little dragon perched with its forefeet up on a
//! mossy stone in a fairy ring, neck raised in a curious S-curve and head cocked, a pair of broad butterfly
//! wings spread in a V behind it, and its long tail curling round the base to a leaf-shaped tip.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::v;
use crate::kits::common::flat_ellipse;
use crate::kits::monster::small_dragon::{ground, perched, Perched};
use crate::kits::place::frame;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Ellipsoid, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2131;
    let mut rng = Rng::new(seed);
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let tt = hh; // ground
    let up = v(0.0, 0.0, 1.0);
    let Perched { mut f, chest, pelvis: _, tail: (tail, dend), stone, n2 } = perched(cfg, seed);
    // wings: half raised behind
    let wt = cfg.pick(0.34, 0.42); // half thickness of a wing plate
    let mut wops = Vec::new();
    for sx in [-1.0, 1.0] {
        let sh = chest + v(sx * 0.85, 0.55, 1.3);
        let nrm = v(sx * -0.25, 1.0, 0.15).unit(); // wing plane faces back, tilted
        for (ll, ww, ang) in [(3.9_f64, 2.0_f64, 55.0_f64), (2.6, 1.7, 15.0)] {
            let aa = ang.to_radians();
            let lng = v(sx * aa.cos(), 0.0, aa.sin()).perp(nrm);
            let wid = nrm.cross(lng);
            let c = sh + lng * (ll * 0.95);
            wops.push(add(flat_ellipse(c, lng, wid, nrm, ll, ww, wt), 0.25));
            for va in [-0.5_f64, -0.15, 0.2, 0.55] {
                // veins radiating from the root
                let tipv = c + lng * ll * 0.85 * va.cos() + wid * ww * 0.85 * va.sin() * 1.6;
                wops.push(add(
                    Cone(sh + lng * 0.4 + nrm * wt * 0.6, tipv + nrm * wt * 0.6, cfg.pick(0.2, 0.3), cfg.pick(0.16, 0.26)),
                    0.05,
                ));
            }
            // leading edge
            wops.push(add(Cone(sh, c + lng * ll * 0.92 - wid * ww * 0.35, cfg.pick(0.34, 0.45), cfg.pick(0.24, 0.32)), 0.1));
            if ll > 3.0 {
                // eye spot on the forewing
                let ec = c + lng * ll * 0.35 + wid * ww * 0.15 + nrm * wt * 0.7;
                wops.push(add(Ring(ec, nrm.unit(), 0.7, cfg.pick(0.18, 0.28)), 0.05));
                wops.push(add(Sphere(ec, 0.32), 0.05));
            }
        }
    }
    f.apply_ops(&wops);
    // stinger
    let lup = v(0.3, -0.2, 1.0).perp(dend);
    let lsd = dend.cross(lup);
    // leaf tip
    f.apply_ops(&vec![add(flat_ellipse(tail + dend * 0.9, dend, lsd, lup, 1.3, 0.75, cfg.pick(0.3, 0.4)), 0.15)]);
    // base dressing: stone, hoard, toadstools, pebbles
    f.apply_ops(&stone);
    let mut ops = Vec::new();
    for c in [[5.8, -6.6], [-6.4, -6.0]] {
        // two five-petalled flowers
        let fc = v(c[0], c[1], tt);
        ops.push(add(Cone(fc, fc + up * 1.4, cfg.pick(0.4, 0.5), cfg.pick(0.36, 0.45)), 0.08));
        for k in 0..5 {
            let a = 2.0 * PI * k as f64 / 5.0;
            let d = v(a.cos(), a.sin(), 0.25);
            ops.push(add(
                Ellipsoid(
                    fc + up * 1.5 + d * 0.55,
                    v(0.6, 0.42, cfg.pick(0.34, 0.4)),
                    frame((v(0.0, 0.0, 1.0) - d * 0.3).unit(), d),
                ),
                0.05,
            ));
        }
        ops.push(add(Sphere(fc + up * 1.6, 0.32), 0.05));
    }
    f.apply_ops(&ops);
    ground(
        cfg,
        &mut f,
        &[
            ([7.6, 4.6], 2.0, 0.95),
            ([8.6, 1.2], 1.3, 0.7),
            ([5.2, 7.8], 1.5, 0.8),
            ([-8.4, 2.4], 1.7, 0.85),
            ([-6.8, 6.0], 1.2, 0.65),
            ([8.2, -3.6], 1.1, 0.6),
        ],
        &n2,
        &mut rng,
    );
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let fig = f.to_solid()?;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let out = base.union(&fig);
    let top = out.bounding_box().map_or(0.0, |b| b.max()[2]) - hh;
    figure(out, &[("fig_top", top)])
}

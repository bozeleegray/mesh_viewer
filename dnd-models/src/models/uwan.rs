//! Uwan, Medium, 25 mm base: the shouting yokai of Japanese folklore (Toriyama Sekien), which lurks in old temples and
//! abandoned houses and bursts out with a deafening shout of "Uwan!" at anyone who passes. Here it bursts half out of a
//! crumbling earthen temple wall under a tiled coping, a hulking, wild-haired figure with blackened ohaguro teeth and
//! a mouth stretched in a roar, its clawed hands spread wide, plaster cracking and tumbling round it, a startled crow
//! flapping off the coping.
use crate::bases::{base_dims, Style};
use crate::geom::{rot, v, M3, V3};
use crate::kits::common::{arange, on_base};
use crate::kits::undead::{even, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 7373;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 16.0), cfg.vox(0.078));
    let nz = Noise3::new(0.8, SEED);
    let mut rng = Rng::new(SEED);
    let g = h + 0.2;

    // the earthen tsuijibei wall with a tiled coping, a timber post at one end and a broken end at the other
    let yw = 4.0;
    let wts = g + 11.0;
    let wl = 9.6;
    f.add(
        Displace(
            Cuboid(v(0.0, yw, (g - 0.6 + wts) / 2.0), v(wl, 1.6, (wts - g + 0.6) / 2.0), 0.2, M3::ID),
            |p: V3| 0.08 * nz.at(p * 1.5),
            0.1,
        ),
        0.05,
    );
    // horizontal lines (sujibei)
    for z in [g + 3.0, g + 6.0, g + 9.0] {
        f.add(Cuboid(v(0.0, yw - 1.6, z), v(wl, fp(0.2, 0.45), fp(0.2, 0.5)), 0.05, M3::ID), fp(0.02, 0.1));
    }
    // coping eaves
    f.add(Cuboid(v(0.0, yw, wts + 0.4), v(wl + 0.5, 2.4, fp(0.34, 0.5)), 0.1, M3::ID), 0.03);
    // coping
    f.add(Cuboid(v(0.0, yw, wts + 1.1), v(wl + 0.3, 1.2, 0.5), 0.1, M3::ID), 0.05);
    // tile rolls on the eaves
    for x in arange(-wl + 0.3, wl + 0.1, 1.2) {
        f.add(even(&[v(x, yw - 2.4, wts + 0.75), v(x, yw + 2.4, wts + 0.75)], fp(0.33, 0.5)), 0.03);
    }
    // ridge
    f.add(even(&[v(-wl - 0.3, yw, wts + 1.7), v(wl + 0.3, yw, wts + 1.7)], 0.5), 0.05);
    // timber corner post
    f.add(Cuboid(v(wl - 0.1, yw, (g - 0.6 + wts) / 2.0), v(0.75, 1.9, (wts - g + 0.6) / 2.0), 0.1, M3::ID), 0.05);
    // end tile on the ridge
    f.add(Sphere(v(wl + 0.3, yw, wts + 1.75), 0.75), 0.1);
    let mut rngw = Rng::new(SEED + 9);
    // the other end broken away on a slant
    f.sub(Cuboid(v(-wl - 1.2, yw, g + 4.6), v(1.6, 2.5, 5.6), 0.1, rot(0.0, 18.0, 0.0)), 0.1);
    for zz in [3.0, 7.5] {
        // bites out of the broken edge
        f.sub(Sphere(v(-wl + 0.1, yw - 0.3, g + zz), 1.0), 0.25);
    }
    // rubble at its foot
    for _ in 0..5 {
        f.add(
            Cuboid(
                v(-wl + rngw.uniform(-0.8, 1.0), yw - 2.2 + rngw.uniform(-0.8, 0.8), g + 0.3),
                v(0.6, 0.5, fp(0.35, 0.47)),
                0.1,
                rot(rngw.uniform(-15.0, 15.0), 0.0, rngw.uniform(0.0, 90.0)),
            ),
            0.05,
        );
    }

    // the jagged hole it bursts out of: cracks radiating across the plaster, the straw-and-mud core exposed
    let hc0 = v(0.5, yw - 1.6, g + 6.0);
    for _ in 0..8 {
        let o = v(rngw.uniform(-2.2, 2.2), 0.0, rngw.uniform(-2.2, 2.2));
        f.sub(
            Cuboid(
                hc0 + o + v(0.0, 0.2, 0.0),
                v(rngw.uniform(1.2, 2.0), 1.0, rngw.uniform(1.0, 1.8)),
                fp(0.25, 0.45),
                rot(0.0, rngw.uniform(-45.0, 45.0), 0.0),
            ),
            fp(0.1, 0.3),
        );
    }
    // straw-and-mud core
    f.add(Displace(Cuboid(hc0 + v(0.0, 1.4, 0.0), v(4.0, 0.3, 3.8), 0.3, M3::ID), |p: V3| 0.25 * nz.at(p * 3.0), 0.3), 0.1);
    // straw poking out of the broken core
    for _ in 0..cfg.choose(14, 6) {
        let a = rngw.uniform(0.0, TAU);
        let rr = rngw.uniform(2.4, 3.4);
        let p = hc0 + v(rr * a.cos(), 0.4, rr * a.sin());
        let dd = v((a + rngw.uniform(-0.6, 0.6)).cos(), -0.5, (a + rngw.uniform(-0.6, 0.6)).sin()).unit();
        f.add(Tube::new(&[p, p + dd * rngw.uniform(0.6, 1.0)], &[fp(0.29, 0.47), fp(0.28, 0.46)], false), 0.05);
    }
    // cracks radiating out across the plaster
    for k in 0..(if !cfg.fdm { 9 } else { 0 }) {
        let a = k as f64 * 2.0 * PI / 9.0 + rngw.uniform(-0.2, 0.2);
        let p0 = hc0 + v(3.2 * a.cos(), -0.05, 3.2 * a.sin());
        let mut cq = vec![p0];
        for _ in 0..3 {
            cq.push(
                cq[cq.len() - 1] + v(1.2 * (a + rngw.uniform(-0.5, 0.5)).cos(), 0.0, 1.2 * (a + rngw.uniform(-0.5, 0.5)).sin()),
            );
        }
        f.sub(even(&cq, fp(0.09, 0.14)), 0.02);
    }
    // broken plaster rim
    for j in 0..12 {
        let a = j as f64 * 2.0 * PI / 12.0;
        let p = hc0 + v(3.4 * a.cos(), -0.6, 3.4 * a.sin());
        f.add(
            Cuboid(
                p,
                v(0.6, fp(0.4, 0.5), fp(0.45, 0.5)),
                0.1,
                rot(rng.uniform(-30.0, 30.0), rng.uniform(-30.0, 30.0), a.to_degrees()),
            ),
            fp(0.05, 0.15),
        );
    }

    // the uwan bursting out
    let tc = hc0 + v(0.0, -1.8, 0.3);
    // hulking torso
    f.add(Ellipsoid(tc, v(2.6, 1.8, 2.6), M3::ID), 0.7);
    for sx in [-1.0, 1.0] {
        // huge shoulders
        f.add(Sphere(tc + v(sx * 2.4, -0.2, 1.4), 1.2), 0.6);
    }
    // arms flung wide, clawed hands spread
    for sx in [-1.0, 1.0] {
        let sh = tc + v(sx * 2.8, -0.3, 1.4);
        let el = sh + v(sx * 2.0, -1.4, 0.8);
        let hd = el + v(sx * 1.2, -1.6, 1.4);
        f.add(Tube::new(&[sh, el, hd], &[1.0, 0.75, 0.6], false), 0.35);
        f.add(Sphere(hd, 0.65), 0.15);
        for k in 0..4 {
            let a = (-40.0 + 27.0 * k as f64).to_radians();
            let d = v(sx * a.cos() * 0.6, -0.7, a.sin() + 0.3).unit();
            // claws
            f.add(
                Tube::new(
                    &spline(&[hd, hd + d * 0.9, hd + d * 1.4 - v(0.0, 0.3, 0.3)], 2),
                    &[fp(0.32, 0.5), fp(0.3, 0.48), fp(0.28, 0.47), fp(0.27, 0.47), rf(0.22)],
                    false,
                ),
                0.04,
            );
        }
    }
    // head thrust forward, roaring
    let hc = tc + v(0.0, -2.0, 2.0);
    f.add(Tube::new(&[tc + v(0.0, -0.8, 1.6), hc + v(0.0, 0.6, -0.6)], &[1.2, 1.0], false), 0.5);
    f.add(Ellipsoid(hc, v(1.6, 1.5, 1.7), M3::ID), 0.4);
    // heavy brow
    f.add(Ellipsoid(hc + v(0.0, -1.2, 0.75), v(1.4, 0.45, 0.35), M3::ID), 0.2);
    for sx in [-1.0, 1.0] {
        let e = hc + v(sx * 0.6, -1.35, 0.35);
        // bulging eyes
        f.add(Sphere(e, 0.42), 0.04);
        f.sub(Sphere(e + v(0.0, -0.35, 0.0), 0.18), 0.02);
    }
    // broad nose
    f.add(Cone(hc + v(0.0, -1.5, 0.3), hc + v(0.0, -2.0, -0.15), 0.4, 0.5), 0.15);
    let mo = hc + v(0.0, -1.35, -0.9);
    // huge roaring mouth
    f.sub(Ellipsoid(mo, v(1.45, 0.9, 1.0), M3::ID), 0.08);
    // curled upper lip
    f.add(even(&[mo + v(-1.45, -0.3, 0.1), mo + v(0.0, -0.75, 0.95), mo + v(1.45, -0.3, 0.1)], fp(0.3, 0.46)), 0.1);
    // lower lip
    f.add(even(&[mo + v(-1.35, -0.3, -0.1), mo + v(0.0, -0.75, -0.95), mo + v(1.35, -0.3, -0.1)], fp(0.3, 0.46)), 0.1);
    // big blackened ohaguro teeth, top and bottom, the focal point
    for j in 0..7 {
        let x = -0.96 + 0.32 * j as f64;
        let cz = 1.0 - 0.18 * (j as f64 - 3.0).abs() / 3.0;
        f.add(Cuboid(mo + v(x, -0.62, 0.62 * cz), v(fp(0.2, 0.22), fp(0.22, 0.24), 0.3), 0.05, M3::ID), 0.01);
        f.add(Cuboid(mo + v(x, -0.62, -0.62 * cz), v(fp(0.2, 0.22), fp(0.22, 0.24), 0.3), 0.05, M3::ID), 0.01);
    }
    let mut rngh = Rng::new(SEED + 11);
    // wild, tangled hair
    for _ in 0..22 {
        let d = (rngh.normal3(0.0, 1.0) + v(0.0, 0.6, 0.8)).unit();
        let p = hc + d.zip(v(1.4, 1.3, 1.5), |a, b| a * b);
        let l = rngh.uniform(1.4, 2.4);
        let hq = spline(
            &[
                p,
                p + d * l * 0.4 + rngh.normal3(0.0, 0.35),
                p + d * l * 0.75 + rngh.normal3(0.0, 0.45),
                p + d * l + rngh.normal3(0.0, 0.5) + v(0.0, 0.0, -0.3),
            ],
            3,
        );
        f.add(taper(&hq, fp(0.45, 0.55), fp(0.3, 0.47)), 0.15);
    }
    let head_top = wts + 3.6 - h;

    // fallen plaster on the lane
    for _ in 0..7 {
        let p = v(rng.uniform(-7.0, 7.0), rng.uniform(-8.0, -1.0), g + 0.3);
        f.add(
            Cuboid(
                p,
                v(rng.uniform(0.5, 0.9), rng.uniform(0.4, 0.8), fp(0.35, 0.47)),
                0.1,
                rot(rng.uniform(-15.0, 15.0), rng.uniform(-15.0, 15.0), rng.uniform(0.0, 90.0)),
            ),
            0.03,
        );
    }

    // a startled crow on the coping: beak, tail, wings spread into primaries
    let cw = v(-6.0, yw, wts + 2.0);
    // body
    f.add(Ellipsoid(cw + v(0.0, 0.0, 0.5), v(0.6, 1.0, 0.6), rot(-25.0, 0.0, 0.0)), 0.15);
    // head
    f.add(Sphere(cw + v(0.0, -0.9, 1.05), 0.45), 0.12);
    // beak
    f.add(Cone(cw + v(0.0, -1.25, 1.05), cw + v(0.0, -2.0, 0.9), fp(0.25, 0.42), rf(0.15)), 0.04);
    for sg in [-1.0, 1.0] {
        // eyes
        f.add(Sphere(cw + v(sg * 0.3, -1.1, 1.2), fp(0.12, 0.18)), 0.02);
    }
    // fanned tail
    f.add(Cuboid(cw + v(0.0, 1.2, 0.2), v(0.45, 0.6, fp(0.28, 0.52)), 0.1, rot(20.0, 0.0, 0.0)), 0.08);
    for sg in [-1.0, 1.0] {
        let sh = cw + v(sg * 0.45, -0.1, 0.8);
        let wt = sh + v(sg * 1.6, 0.2, 1.2);
        // wing arm
        f.add(Tube::new(&[sh, wt], &[fp(0.35, 0.47), fp(0.28, 0.47)], false), 0.1);
        // coverts
        f.add(Ellipsoid((sh + wt) / 2.0 + v(0.0, 0.25, -0.05), v(0.9, 0.5, fp(0.29, 0.52)), rot(0.0, sg * -35.0, 0.0)), 0.1);
        // spread primaries
        for k in 0..(if !cfg.fdm { 5 } else { 3 }) {
            let a = (-50.0 + cfg.choose(25, 45) as f64 * k as f64).to_radians();
            let dd = v(sg * a.cos(), 0.35, a.sin() + 0.3).unit();
            f.add(Tube::new(&[wt, wt + dd * 1.2], &[fp(0.31, 0.52), fp(0.3, 0.5)], false), 0.06);
        }
    }
    for sg in [-1.0, 1.0] {
        // legs gripping the ridge
        f.add(even(&[cw + v(sg * 0.25, 0.1, 0.1), cw + v(sg * 0.3, -0.2, -0.45)], fp(0.28, 0.45)), 0.05);
    }
    figure(on_base(cfg, f, DIAM, Style::Rocky, SEED)?, &[("head_top", head_top)])
}

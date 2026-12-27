//! Jorogumo, Large, 50 mm base: the binding bride of Japanese folklore, a golden orb-weaver spider that lives four
//! hundred years and gains the power to take the form of a beautiful woman, luring men to her lair with the music of a
//! biwa and binding them in silk. She is shown half-transformed: the upper body of a woman in a kimono rising from the
//! front of a huge spider's body, her long hair loose, one hand plucking a thread of her web like a lute string, the
//! other beckoning; the spider's eight striped legs stand on the stones of a waterfall pool, a wrapped victim hangs in
//! the web strung between two dead trees behind her.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, UP, V3, linspace, modulo, rot, v};
use crate::kits::common::on_base;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
const SEED: u64 = 4004;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 32.0), cfg.vox(cfg.pick(0.12, 0.126))); // FDM a touch coarser to stay under the triangle cap
    let nz = Noise3::new(0.8, SEED);
    let mut rng = Rng::new(SEED);
    let g = h + 0.3;
    let th_r = cfg.pick(0.3, 0.5); // silk thread radius
    // a waterfall pool at the front: rim stones, still water, a fall off a rock ledge
    let p0 = [1.0, -17.2];
    let (pa, pb) = (5.6, 3.4);
    f.add(Ellipsoid(v(p0[0], p0[1], g - 0.1), v(pa, pb, 0.6), M3::ID), 0.3); // water surface
    for (dx, dy, rr) in [(-2.6, -0.4, 0.9), (-2.4, 0.3, 1.6), (-1.8, -0.2, 2.3)] {
        // ripples spreading from the fall
        f.add(Ring(v(p0[0] + dx, p0[1] + dy, g + 0.5), UP, rr, cfg.pick(0.18, 0.3)), 0.05);
    }
    for j in 0..13 {
        // rim stones
        let t = 2.0 * PI * j as f64 / 13.0 + rng.uniform(-0.08, 0.08);
        let c = v(p0[0] + (pa + 0.5) * t.cos(), p0[1] + (pb + 0.5) * t.sin(), g + 0.35);
        f.add(
            Displace(
                Cuboid(c, v(rng.uniform(0.9, 1.3), rng.uniform(0.6, 0.9), rng.uniform(0.5, 0.8)), 0.4, rot(0.0, 0.0, t.to_degrees())),
                |p: V3| 0.12 * nz.at(v(p[0] * 1.5, p[1] * 1.5, p[2] * 1.5)),
                0.14,
            ),
            0.2,
        );
    }
    let ledge = v(p0[0] - 6.4, p0[1] - 0.4, g);
    for (dx, dy, dz, ex, ey, ez) in [(0.0, 0.0, 1.3, 1.9, 1.7, 1.4), (0.2, 0.3, 3.4, 1.6, 1.5, 1.0), (0.5, -0.1, 4.6, 1.3, 1.2, 0.5)] {
        f.add(
            Displace(
                Cuboid(ledge + v(dx, dy, dz), v(ex, ey, ez), 0.45, M3::ID),
                |p: V3| 0.15 * nz.at(v(p[0] * 1.3, p[1] * 1.3, p[2] * 1.3)),
                0.17,
            ),
            0.35,
        ); // rock ledge
    }
    let fall = spline(&[ledge + v(1.7, 0.0, 5.0), ledge + v(2.4, 0.0, 4.0), ledge + v(2.8, 0.0, 2.2), ledge + v(3.0, 0.0, 0.5)], 3);
    let fth = cfg.pick(0.36, 0.5);
    for i in 0..(fall.len() - 1) {
        // the falling sheet of water
        let tg = (fall[i + 1] - fall[i]).unit();
        let wv = v(0.0, 1.0, 0.0);
        let nn = tg.cross(wv);
        let l = (fall[i + 1] - fall[i]).len();
        f.add(Cuboid((fall[i] + fall[i + 1]) / 2.0, v(l / 2.0 + 0.15, 1.0 + 0.08 * i as f64, fth), 0.15, M3([tg, wv, nn])), 0.1);
    }
    for (dy, dz) in [(-0.9, 0.4), (-0.3, 0.6), (0.4, 0.5), (0.9, 0.3)] {
        // foam where it lands
        f.add(Sphere(ledge + v(3.2, dy, dz), 0.5), 0.2);
    }
    // two dead trees with an orb web between them, at the back
    let wy = 13.5;
    let mut tops = Vec::new();
    for sx in [-1.0, 1.0] {
        let b = v(sx * 15.0, wy, g - 0.5);
        let q = spline(&[b, b + v(-sx * 0.8, 0.3, 10.0), b + v(-sx * 0.3, -0.3, 20.0), b + v(-sx * 1.6, 0.0, 28.0)], 4);
        let n = q.len();
        f.add(
            Displace(
                Tube::new(&q, &(0..n).map(|i| 1.9 - 1.2 * i as f64 / (n as f64 - 1.0)).collect::<Vec<_>>(), false),
                |p: V3| 0.15 * nz.at(v(p[0], p[1], p[2] * 0.3)),
                0.17,
            ),
            0.3,
        );
        for (t, dx, dz) in [(0.55, -1.0, 1.0), (0.8, 1.0, 1.0)] {
            // bare branches
            let p = q[(t * (n as f64 - 1.0)) as usize];
            f.add(
                Tube::new(
                    &spline(&[p, p + v(sx * dx * 2.4, 0.0, dz * 1.6), p + v(sx * dx * 4.0, 0.3, dz * 3.4)], 3),
                    &[0.7f64, 0.6, 0.5, 0.42, 0.38, 0.36, 0.36].into_iter().map(|rr_| rr_.max(cfg.pick(0.36, 0.55))).collect::<Vec<_>>(),
                    false,
                ),
                0.25,
            );
        }
        tops.push(q[q.len() - 1]);
    }
    let wc = v(0.0, wy, g + 17.0);
    let anchors = [
        v(-14.2, wy, g + 26.0),
        v(14.2, wy, g + 26.0),
        v(-14.6, wy, g + 8.0),
        v(14.6, wy, g + 8.0),
        v(-14.4, wy, g + 17.0),
        v(14.4, wy, g + 17.0),
        v(0.0, wy, g + 1.0),
    ];
    for &a in &anchors {
        // radial threads (also braces)
        f.add(Cone(wc, a, cfg.r_feature(0.33), cfg.r_feature(0.33)), 0.05);
    }
    for j in 0..10 {
        // extra radials
        let ang = j as f64 * 2.0 * PI / 10.0 + 0.15;
        let mut e = wc + v(ang.cos() * 11.0, 0.0, ang.sin() * 9.0);
        e[2] = e[2].max(g + 1.0);
        f.add(Cone(wc, e, cfg.r_feature(0.32), cfg.r_feature(0.32)), 0.04);
    }
    f.add(Sphere(wc, 0.9), 0.2); // hub
    // a true spiral, slack between the radials (bowing in and sagging), with a few broken strands and dew drops
    let nr = 12;
    let breaks = [(3.1, 3.6), (7.9, 8.4), (12.5, 13.0)];
    let mut seg = Vec::new();
    let tt = 5.0 * 2.0 * PI;
    for th in linspace(0.0, tt, 5 * 72 + 1) {
        let rr_ = 2.0 + 7.4 * th / tt;
        let fr = modulo(th * nr as f64 / (2.0 * PI), 1.0);
        let sag = (PI * fr).sin();
        let rr_0 = rr_ * (1.0 - 0.05 * sag);
        let p = wc + v(th.cos() * rr_0 * 1.15, -0.05 * sag, th.sin() * rr_0 - 0.28 * sag);
        let broken = breaks.iter().any(|&(b0, b1)| b0 <= th && th <= b1);
        if broken || p[2] < g + 1.2 {
            if seg.len() > 1 {
                f.add(Tube::new(&seg, &vec![th_r; seg.len()], false), 0.03);
            }
            if broken && seg.len() > 1 {
                // the broken end hangs down
                f.add(
                    Tube::new(
                        &[seg[seg.len() - 1], seg[seg.len() - 1] + v(0.2, -0.1, -1.2), seg[seg.len() - 1] + v(0.1, -0.15, -2.0)],
                        &[th_r; 3],
                        false,
                    ),
                    0.03,
                );
            }
            seg = Vec::new();
            continue;
        }
        seg.push(p);
    }
    if seg.len() > 1 {
        f.add(Tube::new(&seg, &vec![th_r; seg.len()], false), 0.03);
    }
    for _ in 0..14 {
        // dew drops on the spiral
        let th = rng.uniform(0.5, tt - 0.5);
        let rr_ = 2.0 + 7.4 * th / tt;
        let p = wc + v(th.cos() * rr_ * 1.15 * 0.97, -0.03, th.sin() * rr_ - 0.2);
        if p[2] > g + 1.5 && !breaks.iter().any(|&(b0, b1)| b0 - 0.3 <= th && th <= b1 + 0.3) {
            f.add(Sphere(p, cfg.pick(0.42, 0.55)), 0.05);
        }
    }
    let head_top = tops.iter().map(|&t| t[2]).fold(f64::NEG_INFINITY, f64::max) + 0.8 - h;
    // silk-wrapped victim hanging in the web
    let vc = wc + v(5.0, -0.4, -3.0);
    f.add(
        Displace(Ellipsoid(vc, v(1.3, 1.2, 3.2), rot(0.0, 15.0, 0.0)), |p: V3| 0.1 * nz.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 3.0)), 0.12),
        0.3,
    );
    for z in linspace(-2.4, 2.4, 6) {
        f.add(Ring(vc + v(z * 0.25, 0.0, z), v(0.25, 0.0, 1.0).unit(), 1.15 * (1.0 - (z / 3.2).powi(2)).max(0.2).sqrt(), 0.18), 0.05); // silk bands
    }
    // the spider body: golden orb-weaver abdomen with raised stripes
    let ab = v(0.0, 5.5, g + 9.0);
    let ra = rot(-15.0, 0.0, 0.0);
    f.add(Displace(Ellipsoid(ab, v(6.0, 7.0, 5.0), ra), |p: V3| 0.05 * nz.at(p), 0.06), 0.6); // abdomen
    for j in 0..7 {
        // transverse bands, sharp and raised
        let t = -0.72 + 0.24 * j as f64;
        let c = ab + ra * v(0.0, 7.0 * t, 0.0);
        let rr = (1.0 - t * t).max(0.05).sqrt();
        f.add(Ellipsoid(c, v(6.0 * rr + 0.28, 0.42, 5.0 * rr + 0.28), ra), 0.12);
    }
    for sx in [-1.0, 1.0] {
        // paired longitudinal stripes down the back and flanks
        for (ox, oz) in [(0.32, 0.93), (0.78, 0.55)] {
            let mut pts = Vec::new();
            for t in linspace(-0.8, 0.8, 9) {
                let qq = (1.0 - t * t - 0.0).max(0.0).sqrt();
                pts.push(ab + ra * v(sx * 6.0 * ox * qq, 7.0 * t, 5.0 * oz * qq));
            }
            f.add(Tube::new(&pts, &vec![cfg.pick(0.35, 0.5); pts.len()], false), 0.15);
        }
    }
    for t in [-0.45f64, -0.05, 0.35] {
        // dorsal spots
        let qq = (1.0 - t * t).sqrt();
        f.add(Sphere(ab + ra * v(0.0, 7.0 * t, 5.0 * qq), 0.6), 0.2);
    }
    let ct = v(0.0, -2.0, g + 8.0);
    f.add(Ellipsoid(ct, v(4.0, 4.2, 2.8), M3::ID), 0.8); // cephalothorax
    for sx in [-1.0, 1.0] {
        // eight long, thin, hairy legs, banded with raised rings and set with spines
        for i in 0..4 {
            let root = ct + v(sx * 3.2, -2.4 + 1.6 * i as f64, -0.2);
            let ang = (-50.0 + 33.0 * i as f64).to_radians();
            let out = v(sx * ang.cos(), ang.sin(), 0.0);
            let knee = root + out * 7.0 + v(0.0, 0.0, 9.0 - 0.7 * i as f64);
            let mut foot = root + out * 15.5;
            foot[2] = g + 0.4;
            let reach = foot[0].hypot(foot[1]);
            if reach > r_top - 1.5 {
                foot = v(foot[0] * (r_top - 1.5) / reach, foot[1] * (r_top - 1.5) / reach, foot[2]);
            }
            let ank = foot + (knee - foot) * 0.3 + v(0.0, 0.0, 1.4);
            let segs = [(root, knee, 0.72f64, 0.52f64, 4), (knee, ank, 0.5, 0.42, 3), (ank, foot, 0.4, 0.32, 2)];
            for &(aa, bb, r0, r1, nb) in &segs {
                let (r0, r1) = (r0.max(cfg.pick(0.3, 0.5)), r1.max(cfg.pick(0.3, 0.5)));
                f.add(Tube::new(&[aa, bb], &[r0, r1], false), 0.25);
                let d = (bb - aa).unit();
                for jb in 0..nb {
                    // raised bands
                    let t = (jb as f64 + 0.6) / (nb as f64 + 0.4);
                    f.add(Ring(aa + (bb - aa) * t, d.unit(), r0 + (r1 - r0) * t, cfg.pick(0.17, 0.3)), 0.05);
                }
                let u = d.cross(v(0.0, 0.0, 1.0)).unit();
                for js in 0..2 * nb {
                    // spines / bristles
                    let t = (js as f64 + 0.5) / (2.0 * nb as f64);
                    let side = u * (if js % 2 != 0 { 1.0 } else { -1.0 });
                    let p = aa + (bb - aa) * t;
                    let rad = r0 + (r1 - r0) * t;
                    let dd = (side * 0.7 + d * 1.2 + v(0.0, 0.0, 0.3)).unit(); // raked toward the tip, like bristles
                    f.add(Cone(p + dd * rad * 0.7, p + dd * (rad + 0.5), cfg.pick(0.3, 0.45), cfg.r_feature(0.12)), 0.06);
                }
            }
            f.add(Sphere(knee, 0.72), 0.2);
            f.add(Sphere(ank, cfg.pick(0.3, 0.5).max(0.5)), 0.15);
        }
    }
    // the woman rising from the front of the spider, scaled up to lead the front view
    let wb = ct + v(0.0, -2.6, 2.0);
    let sw = 1.4;
    let w = |vv: V3| wb + (vv - wb) * sw;
    f.add(Cone(wb, w(wb + v(0.0, -0.6, 4.5)), 2.0 * sw, 1.5 * sw), 0.8); // waist rising from the cephalothorax
    f.add(Ring(w(wb + v(0.0, -0.4, 2.2)), v(0.0, 0.15, 1.0).unit(), 1.75 * sw, 0.55 * sw), 0.2); // obi
    f.add(Cuboid(w(wb + v(0.0, 1.6, 2.5)), v(1.1, 0.5, 0.7) * sw, 0.3, rot(-10.0, 0.0, 0.0)), 0.2); // obi bow at the back
    let ch = wb + v(0.0, -0.7, 5.8);
    f.add(Ellipsoid(w(ch), v(2.2, 1.6, 2.0) * sw, M3::ID), 0.6); // bodice
    let bod = |x: f64, z: f64, lift: f64| {
        // a point on the bodice's front surface
        let qq = 1.0 - (x / 2.2).powi(2) - (z / 2.0).powi(2);
        w(ch + v(x, -1.6 * qq.max(0.0).sqrt() - lift, z))
    };
    for sx in [-1.0, 1.0] {
        // crossed collar: a broad band from each side of the neck down to the obi, left over right, in a V
        f.add(
            Tube::new(
                &[bod(sx * 0.6, 1.5, 0.05), bod(sx * 0.35, 0.4, 0.12), bod(-sx * 0.12, -1.3, if sx > 0.0 { 0.12 } else { 0.04 })],
                &[0.3 * sw; 3],
                false,
            ),
            0.15,
        );
        for (x0, x1) in [(1.25, 0.8), (1.7, 1.35)] {
            // soft kimono folds from the shoulder down to the obi
            let pts = vec![bod(sx * x0, 1.0, -0.1), bod(sx * (x0 + x1) / 2.0, 0.0, -0.1), bod(sx * x1, -1.2, -0.1)];
            f.add(Tube::new(&pts, &[cfg.pick(0.16, 0.3) * sw; 3], false), 0.25);
        }
    }
    // right hand plucking a web thread like a lute string; left hand beckoning; sleeves hanging from the forearms
    let sh = ch + v(-2.0, 0.0, 1.0);
    let el = sh + v(-1.5, -1.0, -1.6);
    let hd = el + v(-0.4, -2.0, 1.4);
    let sh2 = ch + v(2.0, 0.0, 1.0);
    let el2 = sh2 + v(1.4, -1.4, -0.4);
    let hd2 = el2 + v(0.2, -1.2, 2.2);
    for (s, ee, hh) in [(sh, el, hd), (sh2, el2, hd2)] {
        f.add(Tube::new(&[w(s), w(ee), w(hh)], &[0.75 * sw, 0.6 * sw, 0.45 * sw], false), 0.3);
        let ax = (w(hh) - w(ee)).unit();
        let uu = v(ax[0], ax[1], 0.0).unit(); // the sleeve hangs plumb below the forearm
        let dn = v(0.0, 0.0, -1.0);
        let c0 = w(ee) + uu * 0.35 * sw + dn * 1.05 * sw;
        let st = cfg.pick(0.32, 0.5);
        f.add(Cuboid(c0, v(0.95, 1.35, 0.0) * sw + v(0.0, 0.0, st), st * 0.9, M3([uu, dn, uu.cross(dn)])), 0.35); // long furisode sleeve, square-cut
        f.add(
            Tube::new(
                &[c0 + dn * 1.25 * sw - uu * 0.7 * sw, c0 + dn * 1.35 * sw, c0 + dn * 1.25 * sw + uu * 0.7 * sw],
                &[cfg.pick(0.3, 0.5); 3],
                false,
            ),
            0.15,
        ); // sleeve hem
    }
    f.add(Ellipsoid(w(hd), v(0.4, 0.5, 0.35) * sw, M3::ID), 0.1);
    f.add(Cone(w(hd + v(0.0, -0.4, 0.2)), wc + v(-9.5, 0.0, -6.5), cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.03); // the thread she plucks
    f.add(Ellipsoid(w(hd2), v(0.38, 0.32, 0.5) * sw, M3::ID), 0.1);
    for j in 0..4 {
        f.add(
            Cone(
                w(hd2 + v(-0.1 + 0.07 * j as f64, -0.1, 0.35)),
                w(hd2 + v(-0.2 + 0.1 * j as f64, -0.6, 0.65 + 0.05 * j as f64)),
                cfg.r_feature(0.2 * sw),
                cfg.r_feature(0.18 * sw),
            ),
            0.04,
        ); // curling fingers
    }
    let hc = ch + v(0.0, -0.4, 3.4);
    f.add(Cone(w(ch + v(0.0, 0.0, 1.6)), w(hc + v(0.0, 0.2, -1.2)), 0.6 * sw, 0.6 * sw), 0.3);
    f.add(Ellipsoid(w(hc), v(1.25, 1.35, 1.6) * sw, M3::ID), 0.2);
    f.add(Ellipsoid(w(hc + v(0.0, -0.45, -0.85)), v(0.9, 0.9, 0.7) * sw, M3::ID), 0.35);
    let fy = hc[1] - 1.4;
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(w(v(hc[0] + sx * 0.5, fy + 0.15, hc[2] + 0.15)), v(0.42, 0.14, 0.14) * sw, rot(0.0, sx * 10.0, 0.0)), 0.04); // almond eyes
        f.add(
            Tube::new(
                &[w(v(sx * 0.2, fy + 0.25, hc[2] + 0.5)), w(v(sx * 0.75, fy + 0.3, hc[2] + 0.55))],
                &[cfg.r_feature(0.1 * sw); 2],
                false,
            ),
            0.04,
        ); // fine brows
    }
    f.add(Cone(w(v(0.0, fy + 0.1, hc[2])), w(v(0.0, fy - 0.15, hc[2] - 0.45)), 0.17 * sw, 0.24 * sw), 0.1);
    f.add(Ellipsoid(w(v(0.0, fy + 0.25, hc[2] - 0.85)), v(0.38, 0.14, 0.12) * sw, M3::ID), 0.04); // calm smile
    let hair = |p: V3| 0.05 * nz.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 3.0));
    f.add(Displace(Ellipsoid(w(hc + v(0.0, 0.35, 0.4)), v(1.45, 1.45, 1.6) * sw, M3::ID), hair, 0.06), 0.15);
    f.add(Displace(Ellipsoid(w(hc + v(0.0, 0.6, 1.6)), v(1.3, 0.8, 0.75) * sw, M3::ID), hair, 0.06), 0.25); // bun
    for sx in [-1.0, 1.0] {
        let pe = w(hc + v(sx * 1.6, 0.9, 2.05));
        f.add(Cone(w(hc + v(sx * 0.4, 0.6, 1.7)), pe, cfg.r_feature(0.24), cfg.r_feature(0.22)), 0.04); // kanzashi pins
        f.add(Sphere(pe, 0.4), 0.05); // ornament
    }
    f.add(Displace(Cuboid(w(ch + v(0.0, 1.4, 0.2)), v(1.4, 0.45, 3.4) * sw, 0.35, rot(-10.0, 0.0, 0.0)), hair, 0.06), 0.4); // long hair down her back
    Ok(Built { info: vec![("head_top", head_top)], ..on_base(cfg, f, DIAM, Style::Rocky, SEED)?.into() })
}

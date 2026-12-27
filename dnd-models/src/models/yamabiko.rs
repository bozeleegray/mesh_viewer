//! Yamabiko, Small, 25 mm base: the mountain echo of Japanese folklore, a shaggy little ape-like spirit of
//! the mountains that answers back whenever someone shouts in the valleys; the echo is its voice. It squats on
//! the lip of a mountain crag, leaning out with both hands cupped round its wide mouth as it hollers back
//! across the valley, its shaggy coat blowing, long arms and a short tail, a twisted pine clinging to the rock
//! beside it.
use crate::bases::{base_dims, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::common::on_base;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 8484;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 17.0), cfg.vox(0.076));
    let nz = Noise3::new(0.8, SEED);
    let g = h + 0.2;
    let rock = |p: V3| 0.1 * nz.at(v(p[0] * 1.4, p[1] * 1.4, p[2] * 0.5));

    // a crag of layered rock strata: sharp-faced slabs, a sheer drop-off at the front, stepped behind
    let mut lrng = Rng::new(SEED + 7);
    // irregular strata: flush at the front for a sheer drop, ragged and stepped at the sides and back
    for k in 0..5 {
        let zt = g + 1.22 * (k as f64 + 1.0);
        let a = 7.2 - 0.7 * k as f64 + lrng.uniform(-0.6, 0.6);
        let b = 5.8 - 0.55 * k as f64 + lrng.uniform(-0.4, 0.4);
        let yf = -3.25 + lrng.uniform(-0.18, 0.18);
        let rz = lrng.uniform(-9.0, 9.0);
        let c = v(0.4 - 0.3 * k as f64 + lrng.uniform(-0.8, 0.8), yf + b, zt - 0.62 - (if k == 0 { 0.6 } else { 0.0 }));
        f.add(Displace(Cuboid(c, v(a, b, 0.62 + (if k == 0 { 0.6 } else { 0.0 })), 0.14, rot(0.0, 0.0, rz)), &rock, 0.12), 0.22);
    }
    // rubble fallen from the face
    for (x, y, rs) in [(-3.2, -5.0, 0.9), (-1.8, -5.6, 0.6), (2.6, -4.9, 0.75), (4.0, -4.2, 0.5)] {
        let rs = rs * fp(1.0, 1.4);
        f.add(
            Displace(Cuboid(v(x, y, g + rs * 0.5), v(rs, rs * 0.8, rs * 0.6), 0.15, rot(0.0, 0.0, x * 20.0)), &rock, 0.12),
            0.15,
        );
    }
    // ledge top
    let l = g + 6.1;

    // the yamabiko squatting on the lip
    let fur = |p: V3| 0.05 * nz.at(p * 3.0);
    let pel = v(-0.4, 0.6, l + 1.4);
    // squat haunches
    f.add(Displace(Ellipsoid(pel, v(1.7, 1.5, 1.4), M3::ID), &fur, 0.06), 0.5);
    let ch = pel + v(0.0, -0.9, 2.2);
    // chest leaning out
    f.add(Displace(Ellipsoid(ch, v(1.7, 1.5, 1.7), rot(-25.0, 0.0, 0.0)), &fur, 0.06), 0.7);
    // the wind off the valley, blowing its coat to its left
    let wind = v(1.0, 0.25, 0.0);
    let tt = fp(0.34, 0.47);
    let rows = if !cfg.fdm {
        vec![(-1.3, 9, 1.75), (-0.2, 9, 1.75), (0.9, 8, 1.6), (1.8, 7, 1.35)]
    } else {
        vec![(-0.9, 7, 1.75), (0.8, 7, 1.6)]
    };
    // soft, layered tufts of fur
    for (row, (zr, nrow, rr)) in rows.iter().copied().enumerate() {
        for j in 0..nrow {
            let a = (j as f64 + 0.5 * (row % 2) as f64) * 2.0 * PI / nrow as f64;
            if a.sin() < -0.55 && zr > 0.0 {
                // keep the front of the chest clear for the arms
                continue;
            }
            let o = v(a.cos(), a.sin(), 0.0);
            let root = ch + v(o[0] * rr, o[1] * rr * 0.9, zr);
            let d1 = (o * 0.6 + wind * 0.7 + v(0.0, 0.0, -0.5)).unit();
            let d2 = (o * 0.2 + wind * 1.0 + v(0.0, 0.0, -0.05)).unit();
            let m1 = root + d1 * 0.6;
            let tip = m1 + d2 * 0.95;
            // a broad root lifting into a long, wind-drawn point
            for (p0, p1, w) in [(root, m1, fp(0.5, 0.62)), (m1, tip, fp(0.36, 0.52))] {
                let u = (p1 - p0).unit();
                let vs = (u.cross(o) + V3::splat(1e-6)).unit();
                f.add(
                    Displace(
                        Ellipsoid((p0 + p1) / 2.0, v((p1 - p0).len() * 0.72 + 0.12, w, tt), M3([u, vs, u.cross(vs)])),
                        &fur,
                        0.06,
                    ),
                    fp(0.15, 0.3),
                );
            }
        }
    }
    // short bowed legs, gripping feet on the ledge
    for sx in [-1.0, 1.0] {
        let kn = pel + v(sx * 1.4, -1.2, 0.6);
        let ft = v(pel[0] + sx * 1.3, pel[1] - 1.0, l + 0.3);
        f.add(Tube::new(&[pel + v(sx * 0.9, 0.0, -0.3), kn, ft], &[0.75, 0.6, 0.5], false), 0.3);
        f.add(Ellipsoid(ft + v(0.0, -0.4, 0.0), v(0.55, 0.85, 0.32), M3::ID), 0.15);
        for j in 0..4 {
            // toes over the lip
            f.add(
                Cone(
                    ft + v(-0.35 + 0.23 * j as f64, -1.1, 0.05),
                    ft + v(-0.38 + 0.25 * j as f64, -1.6, -0.25),
                    rf(0.2),
                    rf(0.18),
                ),
                0.04,
            );
        }
    }
    // short tail
    f.add(Cone(pel + v(0.0, 1.3, -0.2), pel + v(0.6, 2.6, 0.8), 0.5, rf(0.3)), 0.2);

    // round head with big ears; a short fringe and open hands either side of the hollering mouth, so the face reads
    let hc = ch + v(0.0, -1.2, 2.4);
    f.add(Cone(ch + v(0.0, -0.4, 1.2), hc + v(0.0, 0.4, -0.8), 0.8, 0.8), 0.3);
    f.add(Displace(Ellipsoid(hc, v(1.6, 1.5, 1.5), M3::ID), &fur, 0.06), 0.3);
    let fy = hc[1] - 1.45;
    let mc = v(hc[0], fy - 0.2, hc[2] - 0.5);
    // pushed-out muzzle
    f.add(Ellipsoid(mc + v(0.0, 0.3, 0.0), v(1.0, 0.7, 0.8), M3::ID), 0.3);
    // wide open hollering mouth
    f.sub(Ellipsoid(mc + v(0.0, -0.4, -0.05), v(fp(0.62, 0.52), fp(0.55, 0.45), fp(0.55, 0.45)), M3::ID), 0.08);
    // broad nose
    f.add(Ellipsoid(v(hc[0], fy - 0.2, hc[2] + 0.2), v(0.45, 0.35, 0.3), M3::ID), 0.12);
    for sx in [-1.0, 1.0] {
        let e = v(hc[0] + sx * 0.6, fy + 0.15, hc[2] + 0.55);
        // bright eye
        f.add(Sphere(e, 0.33), 0.04);
        f.sub(Sphere(e + v(0.0, -0.3, 0.0), 0.17), 0.02);
        // raised brow
        f.add(Ellipsoid(e + v(sx * 0.1, 0.05, 0.42), v(0.4, fp(0.2, 0.3), fp(0.16, 0.28)), rot(0.0, sx * 20.0, 0.0)), 0.06);
        // big round ear
        f.add(Ellipsoid(hc + v(sx * 1.65, 0.2, 0.4), v(fp(0.3, 0.46), 0.85, 0.95), rot(0.0, 0.0, sx * 20.0)), 0.15);
    }
    // a short fringe high on the brow
    for j in 0..7 {
        let x = -0.9 + 0.3 * j as f64;
        let p0 = hc + v(x, -0.75, 1.3);
        f.add(Cone(p0, p0 + v(x * 0.15 + 0.15, -0.35, -0.2), fp(0.3, 0.45), rf(0.22)), 0.08);
    }
    let head_top = hc[2] + 1.6 - h;
    // long arms up, hands held open beside the mouth like a megaphone
    for sx in [-1.0, 1.0] {
        let sh = ch + v(sx * 1.6, 0.0, 0.9);
        let el = sh + v(sx * 1.3, -1.2, -1.1);
        let hd = mc + v(sx * 1.45, -0.35, 0.15);
        f.add(Displace(Tube::new(&[sh, el, hd], &[0.65, 0.55, 0.45], false), &fur, 0.06), 0.3);
        // palm facing in and forward
        let pn = v(-sx * 0.8, -0.6, 0.0).unit();
        let pu = UP;
        let pv = pn.cross(pu);
        // open palm
        f.add(Ellipsoid(hd, v(0.6, 0.62, 0.3), M3([pu, pv, pn])), 0.12);
        for j in 0..4 {
            let p0 = hd + pu * (0.45 - 0.3 * j as f64) - pv * 0.15 * sx;
            // fingers spread forward
            f.add(
                Cone(
                    p0,
                    p0 + (-pv * sx * 0.2 + v(0.0, -1.0, 0.0) + pu * (0.25 - 0.15 * j as f64)).unit() * 0.75,
                    rf(0.2),
                    rf(0.18),
                ),
                0.04,
            );
        }
        // thumb
        f.add(Cone(hd - pu * 0.35, hd - pu * 0.5 + v(0.0, -0.6, -0.2), rf(0.22), rf(0.19)), 0.04);
    }

    // a gnarled pine with flat cloud-like foliage pads, a startled bird bursting from it
    let pb = v(4.4, 4.6, g + 4.6);
    let bark = |p: V3| 0.1 * nz.at(v(p[0] * 2.5, p[1] * 2.5, p[2] * 1.2));
    let tr = spline(&[pb, pb + v(1.0, 0.2, 1.4), pb + v(-0.4, 0.6, 2.8), pb + v(0.9, 0.1, 4.0), pb + v(0.2, 0.4, 5.2)], 4);
    // twisting trunk
    f.add(
        Displace(
            Tube::new(
                &tr,
                &(0..tr.len()).map(|i| (0.85 - 0.4 * i as f64 / (tr.len() as f64 - 1.0)).max(fp(0.3, 0.55))).collect::<Vec<_>>(),
                false,
            ),
            &bark,
            0.12,
        ),
        0.25,
    );
    for i in [3, 8, 12] {
        // burls
        f.add(Sphere(tr[i] + v(0.3, -0.25, 0.0), 0.45), 0.2);
    }
    let mut pads = Vec::new();
    for (i, d, ls) in [(5, v(-1.0, -0.4, 0.25), 2.4), (9, v(1.0, 0.2, 0.2), 2.0), (tr.len() - 1, v(-0.3, -0.6, 0.3), 1.4)] {
        let b0 = tr[i];
        let bd = d.unit();
        let bend = b0 + bd * ls * 0.55 + v(0.0, 0.0, 0.35);
        let tipb = b0 + bd * ls + v(0.0, 0.0, 0.3);
        // branch
        f.add(Displace(Tube::new(&[b0, bend, tipb], &[fp(0.4, 0.52), fp(0.32, 0.5), fp(0.28, 0.48)], false), &bark, 0.1), 0.15);
        pads.push(tipb);
    }
    pads.push(tr[tr.len() - 1] + v(0.0, 0.0, 0.4));
    let tuft = |p: V3| fp(0.12, 0.06) * nz.at(p * 3.0);
    // flat cloud pads of needles
    for c in pads.iter().copied() {
        f.add(Displace(Ellipsoid(c + v(0.0, 0.0, 0.35), v(1.5, 1.2, fp(0.5, 0.62)), M3::ID), &tuft, 0.14), 0.2);
        for k in 0..4 {
            let a = k as f64 * PI / 2.0 + 0.4;
            f.add(
                Displace(Ellipsoid(c + v(0.9 * a.cos(), 0.75 * a.sin(), 0.3), v(0.8, 0.7, fp(0.42, 0.56)), M3::ID), &tuft, 0.14),
                0.2,
            );
        }
    }
    // the bird: taking off from the top pad, wings raised, one foot still on the needles
    let bp = pads[pads.len() - 1] + v(-0.4, -0.6, 1.5);
    // body
    f.add(Ellipsoid(bp, v(0.42, 0.65, 0.42), rot(25.0, 0.0, 0.0)), 0.1);
    // head
    f.add(Sphere(bp + v(0.0, -0.6, 0.35), 0.32), 0.08);
    // beak
    f.add(Cone(bp + v(0.0, -0.9, 0.35), bp + v(0.0, -1.25, 0.3), rf(0.15), rf(0.12)), 0.03);
    for sx in [-1.0, 1.0] {
        let wr = bp + v(sx * 0.3, 0.05, 0.2);
        let wd = v(sx * 1.0, 0.25, 0.9).unit();
        let wv = wd.cross(v(0.0, 1.0, 0.0)).unit();
        // raised wing
        f.add(Ellipsoid(wr + wd * 0.9, v(1.0, fp(0.42, 0.55), fp(tt, 0.52)), M3([wd, wv.cross(wd).unit(), wv])), 0.08);
    }
    // tail
    f.add(Ellipsoid(bp + v(0.0, 0.75, -0.2), v(fp(0.3, 0.5), 0.55, fp(tt, 0.5)), rot(-30.0, 0.0, 0.0)), 0.06);
    // leg still on the pad
    f.add(Cone(bp + v(0.0, 0.1, -0.35), pads[pads.len() - 1] + v(0.0, -0.4, 0.75), rf(0.15), rf(0.15)), 0.05);
    figure(on_base(cfg, f, DIAM, Style::Rocky, SEED)?, &[("head_top", head_top)])
}

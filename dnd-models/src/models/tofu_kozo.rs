//! Tofu-kozo, Small, 25 mm base: the tofu boy of Japanese folklore, a small child under an enormous straw
//! hat who appears on rainy nights carrying a tray with a block of tofu stamped with a maple leaf, and trots
//! along behind travellers offering it; he is harmless, though in some tellings the tofu grows mould on
//! whoever eats it. He stands on a wet stone path in a short kimono and geta, holding his tray out in both
//! hands, the big hat tipped back to show a round, shy face.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::common::{flat_ellipse, on_base};
use crate::kits::garb::Dress;
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 8181;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 17.0), cfg.vox(0.07));
    let nz = Noise3::new(0.5, SEED);
    let gs = h + 0.15;

    // geta and bare feet
    for sx in [-1.0, 1.0] {
        let gc = v(sx * 1.1, 0.3, gs);
        f.add(Cuboid(gc + UP, v(0.7, 1.5, fp(0.3, 0.45)), 0.1, M3::ID), 0.05);
        for ty in [-0.9, 0.8] {
            f.add(Cuboid(gc + v(0.0, ty, 0.42), v(0.65, fp(0.3, 0.46), 0.42), 0.08, M3::ID), 0.04);
        }
        let ft = gc + v(0.0, -0.15, 1.5);
        f.add(Ellipsoid(ft, v(0.48, 1.0, 0.3), M3::ID), 0.15);
        // thong
        f.add(even(&spline(&[ft + v(-0.45, 0.2, -0.15), ft + v(0.0, -0.5, 0.25), ft + v(0.45, 0.2, -0.15)], 3), rf(0.24)), 0.05);
        // shin
        f.add(Cone(ft + v(0.0, 0.2, 0.1), v(sx * 1.0, 0.1, gs + 3.6), 0.42, 0.5), 0.25);
    }

    // short kimono with a sash
    f.add(
        Dress {
            c: v(0.0, 0.1, 0.0),
            rx: 1.75,
            ry: 1.45,
            z_top: gs + 7.2,
            z_bot: gs + 3.0,
            flare: 0.12,
            folds: (0.16, 12.0),
            hem_amp: 0.1,
            bead: fp(0.32, 0.46),
            back_bulge: 0.0,
        },
        0.2,
    );
    f.add(Ellipsoid(v(0.0, 0.1, gs + 7.8), v(1.8, 1.4, 1.6), M3::ID), 0.6);
    // sash
    f.add(Ring(v(0.0, 0.1, gs + 6.6), UP, 1.8, fp(0.3, 0.46)), fp(0.06, 0.2));
    // sash knot
    f.add(Ellipsoid(v(0.9, -1.3, gs + 6.6), v(0.4, 0.2, 0.35), M3::ID), 0.06);
    for sx in [-1.0, 1.0] {
        // collar
        f.add(even(&[v(sx * 0.85, -0.6, gs + 9.1), v(-sx * 0.35, -1.35, gs + 6.9)], fp(0.26, 0.42)), 0.1);
    }

    // arms forward holding the tray, kimono sleeves hanging from the forearms
    let tc = v(0.0, -3.3, gs + 7.2);
    for sx in [-1.0, 1.0] {
        let sh = v(sx * 1.7, 0.1, gs + 8.6);
        let el = v(sx * 2.0, -1.4, gs + 7.2);
        let wr = tc + v(sx * 1.75, 0.55, -0.3);
        f.add(Tube::new(&[sh, el, wr], &[0.68, 0.55, 0.42], false), 0.3);
        // hanging sleeve: a flat panel below the forearm, its hem swinging a little back
        let ax = (wr - el).unit();
        let down = (v(0.0, 0.25, -1.0) - ax * v(0.0, 0.25, -1.0).dot(ax)).unit();
        let sc = el + ax * 0.75 + down * 0.85;
        f.add(flat_ellipse(sc, ax, down, ax.cross(down), 1.15, 1.0, fp(0.32, 0.48)), 0.25);
        // sleeve hem
        f.add(even(&[sc + down * 0.95 - ax * 0.8, sc + down * 1.0, sc + down * 0.95 + ax * 0.8], fp(0.3, 0.46)), 0.1);
        // small hand gripping the tray's rim: palm under the edge, fingers wrapped over onto the top
        let hd = tc + v(sx * 1.85, 0.4, -0.35);
        f.add(Ellipsoid(hd, v(0.38, 0.5, 0.28), M3::ID), 0.12);
        for j in 0..4 {
            let y0 = tc[1] + 0.85 - 0.33 * j as f64;
            let pts = [v(sx * 2.05, y0, tc[2] - 0.25), v(sx * 2.15, y0, tc[2] + 0.2), v(sx * 1.8, y0, tc[2] + 0.48)];
            // finger
            f.add(even(&pts, rf(0.16)), 0.05);
        }
        // thumb
        f.add(
            Tube::new(&[hd + v(-sx * 0.2, 0.45, 0.1), v(sx * 1.55, tc[1] + 1.25, tc[2] + 0.45)], &[rf(0.17), rf(0.16)], false),
            0.05,
        );
    }
    // lacquered tray
    f.add(Cuboid(tc, v(1.9, 1.5, fp(0.22, 0.45)), 0.12, M3::ID), 0.05);
    f.add(Cuboid(tc + v(0.0, 0.0, 0.3), v(1.9, 1.5, 0.12), 0.06, M3::ID), 0.0);
    let tf = tc + UP;
    let moist = |p: V3| 0.012 * nz.at(p * 6.0);
    // block of tofu, soft-edged and moist
    f.add(Displace(Cuboid(tf, v(1.1, 0.85, 0.75), 0.32, M3::ID), &moist, 0.04), 0.05);
    // beads of moisture
    for (dx, dy, dz) in [(0.75, -0.86, 0.3), (-0.5, -0.86, -0.15), (0.2, -0.86, 0.45), (1.11, -0.2, 0.1)] {
        f.add(Sphere(tf + v(dx, dy, dz), fp(0.16, 0.3)), 0.04);
    }
    let leaf_c = tf + v(0.0, 0.05, 0.76);
    let dep = fp(0.22, 0.3);
    // leaf centre
    f.sub(Sphere(leaf_c + v(0.0, 0.0, 0.12), 0.3), 0.03);
    // maple-leaf stamp pressed deep into the top
    for lobe in 0..5 {
        let a = (90.0 + (lobe as f64 - 2.0) * 42.0).to_radians();
        let u = v(a.cos(), a.sin(), 0.0);
        let ln = if lobe == 2 {
            0.42
        } else {
            if [1, 3].contains(&lobe) {
                0.36
            } else {
                0.28
            }
        };
        f.sub(flat_ellipse(leaf_c + u * (ln + 0.05), u, v(-u[1], u[0], 0.0), UP, ln, fp(0.15, 0.2), dep), 0.02);
    }
    // stem
    f.sub(even(&[leaf_c, leaf_c + v(0.0, -0.6, 0.0)], fp(0.1, 0.16)), 0.02);

    // round child's head with a bowl-cut fringe, big eyes, brows and a clear smile
    let hc = v(0.0, -0.2, gs + 11.1);
    f.add(Cone(v(0.0, 0.1, gs + 9.0), hc + v(0.0, 0.2, -1.2), 0.6, 0.6), 0.3);
    f.add(Ellipsoid(hc, v(1.75, 1.65, 1.75), M3::ID), 0.3);
    // round cheeks
    f.add(Ellipsoid(hc + v(0.0, -0.4, -0.9), v(1.35, 1.2, 0.9), M3::ID), 0.5);
    let (hcz, hcy) = (hc[2], hc[1]);
    let bowl = Func(
        |p: V3| {
            Ellipsoid(hc + v(0.0, 0.08, 0.12), v(1.92, 1.82, 1.9), M3::ID)
                .at(p)
                .max(hcz + 0.62 - 0.42 * (p[1] - (hcy - 1.8)) - p[2])
        },
        hc - V3::splat(2.2),
        hc + V3::splat(2.2),
    );
    // bowl-cut hair, a straight fringe over the brows
    f.add(&bowl, 0.08);
    if !cfg.fdm {
        // fringe strands
        for j in 0..9 {
            let x = -1.2 + 0.3 * j as f64;
            let yb = hcy - 1.86 * (1.0 - (x / 1.92).powi(2)).max(0.0).sqrt();
            f.sub(Tube::new(&[v(x, yb - 0.1, hcz + 0.5), v(x * 1.05, yb - 0.05, hcz + 1.1)], &[0.09, 0.07], false), 0.02);
        }
    }
    let fy = hcy - 1.85;
    for sx in [-1.0, 1.0] {
        let e = v(sx * 0.62, fy + 0.22, hcz + 0.05);
        // deep socket
        f.sub(Ellipsoid(e, v(0.46, 0.32, 0.48), M3::ID), 0.06);
        // big eye
        f.add(Sphere(e + v(0.0, 0.06, 0.0), 0.42), 0.02);
        // pupil
        f.sub(Sphere(e + v(0.0, -0.38, 0.03), 0.22), 0.02);
        // brow, raised shyly
        f.add(
            Tube::new(
                &[v(sx * 0.25, fy + 0.4, hcz + 0.55), v(sx * 0.62, fy + 0.32, hcz + 0.7), v(sx * 0.98, fy + 0.5, hcz + 0.58)],
                &[rf(0.13), rf(0.15), rf(0.12)],
                false,
            ),
            0.05,
        );
        // rosy cheek
        f.add(Ellipsoid(v(sx * 1.0, fy + 0.45, hcz - 0.55), v(0.38, 0.16, 0.24), M3::ID), 0.08);
        // ear
        f.add(Ellipsoid(hc + v(sx * 1.7, 0.1, -0.1), v(0.3, 0.45, 0.55), M3::ID), 0.15);
    }
    // button nose
    f.add(Sphere(v(0.0, fy + 0.05, hcz - 0.38), 0.28), 0.08);
    let smile = linspace(-0.62, 0.62, 7)
        .map(|x| v(x, hcy - 1.66 + 0.3 * x * x, hcz - 0.95 + 0.32 * (x / 0.62).powi(2)))
        .collect::<Vec<_>>();
    // clear smile, corners up
    f.sub(even(&smile, fp(0.13, 0.18)), 0.03);

    // enormous straw hat tipped well back: woven texture and a frayed brim
    let hn = v(0.0, 0.62, 1.0).unit();
    let kc = hc + v(0.0, 0.95, 1.35);
    let ku = v(1.0, 0.0, 0.0);
    let kv = hn.cross(ku).unit();
    let weave = |p: V3| {
        let (px, py, pz) = (p[0] - kc[0], p[1] - kc[1], p[2] - kc[2]);
        let a1 = (px * kv[0] + py * kv[1] + pz * kv[2]).atan2(px);
        let r1 = (px.powi(2) + py.powi(2) + pz.powi(2)).sqrt();
        fp(0.045, 0.03) * (a1 * 44.0).sin() * (r1 * 2.0 * PI / 0.6).sin()
    };

    // a flat-based cone (the round-ended Cone would bulge a 3.2 mm ball down over the face)
    let crown = |p: V3| {
        let (px, py, pz) = (p[0] - kc[0], p[1] - kc[1], p[2] - kc[2]);
        let hs = px * hn[0] + py * hn[1] + pz * hn[2];
        let rr = (px.powi(2) + py.powi(2) + pz.powi(2) - hs * hs).max(0.0).sqrt();
        let sl = (3.2_f64 - 0.4).atan2(2.6);
        ((rr - (3.2 - (3.2 - 0.4) * hs / 2.6)) * sl.cos()).max(-hs).max(hs - 2.6)
    };

    // broad brim
    f.add(Displace(flat_ellipse(kc, ku, kv, hn, 5.4, 5.4, fp(0.4, 0.58)), &weave, 0.06), 0.15);
    // conical crown
    f.add(Displace(Func(&crown, kc - V3::splat(3.6), kc + V3::splat(3.6)), &weave, 0.05), 0.3);
    // knot at the peak
    f.add(Sphere(kc + hn * 2.6, 0.45), 0.2);
    for r in [1.6, 3.0] {
        // plaited rings
        f.add(Ring(kc + hn * 0.4, hn.unit(), r, fp(0.15, 0.22)), 0.03);
    }
    let mut rng = Rng::new(SEED);
    // straw ends too fine for FDM: a rolled brim edge instead
    if cfg.fdm {
        f.add(Ring(kc, hn.unit(), 5.25, 0.62), 0.15);
    }
    // frayed brim edge: ragged bites and short straw ends
    for j in 0..(if !cfg.fdm { 34 } else { 0 }) {
        let t = TAU * j as f64 / 34.0 + rng.uniform(-0.05, 0.05);
        let d = ku * t.cos() + kv * t.sin();
        if j % 2 != 0 {
            if !cfg.fdm {
                f.sub(Sphere(kc + d * rng.uniform(5.45, 5.6), rng.uniform(0.3, 0.42)), 0.04);
            }
        } else {
            let p0 = kc + d * 5.2;
            f.add(Cone(p0, p0 + d * rng.uniform(0.4, 0.6) + hn * rng.uniform(-0.1, 0.1), fp(0.36, 0.5), fp(0.3, 0.45)), 0.05);
        }
    }
    for sx in [-1.0, 1.0] {
        // chin cord, behind the cheeks
        f.add(
            even(&spline(&[kc + ku * sx * 1.6 - hn * 0.2, hc + v(sx * 1.6, -0.15, -1.2), hc + v(0.0, -0.9, -2.05)], 3), rf(0.22)),
            0.05,
        );
    }
    let head_top = (kc + hn * 2.6)[2] + 0.4 - h;

    // puddles and a dropped paper umbrella, half open, ribbed and torn
    for (x, y, a) in [(-5.6, -4.6, 1.8), (5.2, -5.4, 1.4), (6.2, 4.2, 1.2)] {
        // still puddle surface
        f.add(Ellipsoid(v(x, y, gs - 0.3), v(a, a * 0.7, 0.42), M3::ID), 0.3);
    }
    let ts = v(-6.8, 1.0, gs + 2.3);
    // rim resting on the path at one point, not sunk into it
    let ua = v(0.35, 0.9, -0.25).unit();
    let (al, lc, th) = (50.0_f64.to_radians(), 2.6, fp(0.37, 0.5));
    let hmax = lc * al.cos();
    let canopy = |p: V3| {
        let (qx, qy, qz) = (p[0] - ts[0], p[1] - ts[1], p[2] - ts[2]);
        let hs = qx * ua[0] + qy * ua[1] + qz * ua[2];
        let rr = (qx.powi(2) + qy.powi(2) + qz.powi(2) - hs * hs).max(0.0).sqrt();
        let dsurf = rr * al.cos() - hs * al.sin();
        (dsurf.abs() - th).max(-hs).max(hs - hmax)
    };

    // paper canopy, half open
    f.add(Func(&canopy, ts - V3::splat(3.5), ts + V3::splat(3.5)), 0.05);
    // the folded ribs bunched at the top fill the canopy's narrow apex
    let hub = |p: V3| {
        let (qx, qy, qz) = (p[0] - ts[0], p[1] - ts[1], p[2] - ts[2]);
        let hs = qx * ua[0] + qy * ua[1] + qz * ua[2];
        let rr = (qx.powi(2) + qy.powi(2) + qz.powi(2) - hs * hs).max(0.0).sqrt();
        (rr * al.cos() - hs * al.sin()).max(-hs).max(hs - 1.1)
    };

    f.add(Func(&hub, ts - V3::splat(2.0), ts + V3::splat(2.0)), 0.25);
    let uu = ua.cross(UP).unit();
    let uv = ua.cross(uu);
    // bamboo ribs on the outside of the canopy
    for j in 0..10 {
        let t = TAU * j as f64 / 10.0;
        let g = ua * al.cos() + (uu * t.cos() + uv * t.sin()) * al.sin();
        let nrm = ua * -al.sin() + (uu * t.cos() + uv * t.sin()) * al.cos();
        // merged into the paper, ending at the rim
        f.add(even(&[ts + nrm * th, ts + g * (lc - 0.1) + nrm * th], fp(0.34, 0.45)), 0.12);
    }
    // rolled rim
    f.add(Ring(ts + ua * hmax, ua.unit(), hmax * al.tan(), fp(0.38, 0.5)), 0.1);
    // torn paper: ragged bites out of the rim, between the ribs
    for (t, r) in [(0.94_f64, 0.5), (4.71, 0.55)] {
        let q = ts + (ua * al.cos() + (uu * t.cos() + uv * t.sin()) * al.sin()) * (lc + 0.35);
        f.sub(Sphere(q, r + 0.3), 0.15);
    }
    // shaft
    f.add(Cone(ts - ua * 0.35, ts + ua * 4.4, fp(0.3, 0.46), fp(0.3, 0.46)), 0.05);
    // handle
    f.add(Cone(ts + ua * 3.4, ts + ua * 4.5, 0.36, 0.34), 0.05);
    // top cap
    f.add(Sphere(ts - ua * 0.35, 0.3), 0.05);
    figure(on_base(cfg, f, DIAM, Style::Flagstone, SEED)?, &[("head_top", head_top)])
}

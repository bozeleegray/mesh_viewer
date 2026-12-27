//! Basan, Medium, 25 mm base: the fire-breathing rooster of Japanese folklore (Iyo, Shikoku), a great
//! chicken-like bird with a crimson crest that lives in bamboo groves, comes out at night beating its wings with a
//! "basa-basa" sound and breathes a ghostly fire that burns nothing. It stands in a bamboo grove with its wings
//! flared and its neck stretched forward, crowing out a ribbon of cold flame, its huge crest and wattles flaring,
//! its long sickle tail feathers sweeping behind.
//!
//! Built directly as one signed-distance field in the 25 mm frame: a heavy rooster body with layered hackle
//! feathers on the neck, wings half-opened with fanned flight feathers, long arching sickle tail feathers, strong
//! scaled legs with spurs and splayed toes, a head with a tall serrated crest, hanging wattles, a hooked beak
//! open, and a ribbon of flame tongues pouring from it; a few bamboo culms with nodes and leaf sprays.
//!
//! Base (earth): a bamboo grove floor.
//!
//! Folklore creature (no SRD statistics).
//!
//! Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::figure::{arange, flat_ellipse, on_base};
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

/// A flat, pointed feather blade from root along d, width along side.
fn feather(cfg: &Cfg, f: &mut Field, root: V3, d: V3, side: V3, l: f64, w: f64, k: f64) {
    let nrm = d.cross(side).unit();
    // a round-edged feather: a flat-cut rim is too thin at its edge for FDM
    if cfg.fdm {
        f.add(Cuboid(root + d * l * 0.5, v(l * 0.5, w.max(0.55), 0.5), 0.48, M3([d, side, nrm])), k);
        return;
    }
    f.add(flat_ellipse(root + d * l * 0.5, d, side, nrm, l * 0.5, w.max(0.42), 0.37), k);
}

/// A flat ribbon along path Q, its plane containing Q and lying across nrm_hint; widest at its middle
/// (or tapering from w0 at its root), pointed at the tip.
fn sheet(cfg: &Cfg, f: &mut Field, q: &[V3], w0: f64, nrm_hint: V3, k: f64, taper: bool, grow: Option<f64>, box_: bool) {
    let th = cfg.pick(0.4, 0.56);
    let n = q.len();
    for i in 0..(n - 1) {
        let t = i as f64 / (n as f64 - 2.0).max(1.0);
        let tg = (q[i + 1] - q[i]).unit();
        let nn = (nrm_hint - tg * nrm_hint.dot(tg)).unit();
        let pw = nn.cross(tg);
        // widening from w0 to grow along its length
        let w = if let Some(grow) = grow {
            w0 + (grow - w0) * t
        } else {
            th.max(w0 * (if taper { (1.0 - t).powf(0.7) } else { (PI * (0.12 + 0.88 * t).min(0.95)).sin().powf(0.6) }))
        };
        let seg = (q[i + 1] - q[i]).len();
        // an even-thickness plate (an ellipsoid thins toward its ends)
        if box_ {
            f.add(Cuboid((q[i] + q[i + 1]) / 2.0, v(seg * 0.5 + 0.1, w, th), th * 0.9, M3([tg, pw, nn])), k);
        } else {
            f.add(Ellipsoid((q[i] + q[i + 1]) / 2.0, v(seg * 0.75 + th, w, th), M3([tg, pw, nn])), k);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1919;
    let (_, hh, r_top) = base_dims(DIAM);
    let rf = |r| cfg.r_feature(r);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 20.0), cfg.vox(0.078));
    let nz = Noise3::new(0.6, SEED);
    let mut rng = Rng::new(SEED);
    let g = hh + 0.2;
    let fp = |a, b| cfg.pick(a, b);
    // bamboo culms with nodes and leaf sprays
    for (x, y, h, lean) in [(-7.6, 4.2, 18.5, -0.15), (-5.4, 6.8, 17.0, 0.05), (7.4, 5.0, 18.0, 0.12)] {
        let b = v(x, y, g - 0.4);
        let t = b + v(lean * h, 0.0, h);
        f.add(Cone(b, t, 0.75, 0.62), 0.1);
        for z in arange(2.5, h - 0.5, 2.6) {
            let p = b + (t - b) * (z / h);
            // nodes
            f.add(Ring(p, (t - b).unit(), 0.72, fp(0.17, 0.28)), 0.04);
        }
        let tip = t;
        let nl = if cfg.fdm { 4 } else { 6 };
        // a spray of long, narrow, drooping leaves
        for j in 0..nl {
            let a_ = j as f64 * 2.0 * PI / nl as f64 + rng.uniform(-0.3, 0.3);
            let d = v(a_.cos(), a_.sin(), 0.0);
            let r0 = tip - v(0.0, 0.0, 0.5 + fp(0.25, 0.7) * (j % 2) as f64);
            let mut reach = 1.0;
            while (r0 + d * 2.8 * reach)[0].hypot((r0 + d * 2.8 * reach)[1]) > r_top - 1.0 && reach > 0.45 {
                // keep every leaf inside the base's rim (the rim clip would slice it thin)
                reach -= 0.05;
            }
            let d = d * reach;
            let sd = v(-d[1], d[0], 0.0);
            // one straight, drooping capsule per leaf (a bent pair leaves a crevice at the bend)
            if cfg.fdm {
                f.add(Tube::new(&[r0, r0 + d * 2.3 + v(0.0, 0.0, -0.8)], &[0.52, 0.5], false), 0.12);
                continue;
            }
            for (p0, p1, b_) in [
                (r0, r0 + d * 1.6 + v(0.0, 0.0, 0.1), 0.42),
                (r0 + d * 1.4 + v(0.0, 0.0, 0.1), r0 + d * 2.6 + v(0.0, 0.0, -1.1), 0.34),
            ] {
                let u = (p1 - p0).unit();
                // a round leaf: a flat leaf this narrow is all rim, too thin for FDM
                if cfg.fdm {
                    f.add(Tube::new(&[p0, p1], &[0.52, 0.5], false), 0.12);
                } else {
                    // long, narrow, drooping leaf
                    f.add(flat_ellipse((p0 + p1) / 2.0, u, sd, u.cross(sd).unit(), (p1 - p0).len() * 0.55 + 0.1, b_, 0.3), 0.1);
                }
            }
        }
    }
    // fallen leaves on the floor
    for (x, y, a_) in [(-3.4, -6.5, 30f64), (3.8, -6.0, -60.0), (-6.0, -1.5, 100.0), (5.6, -1.0, 160.0), (1.6, -8.4, 10.0)] {
        let d = v(a_.to_radians().cos(), a_.to_radians().sin(), 0.0);
        // a low mound of a leaf, sunk into the floor
        if cfg.fdm {
            f.add(Ellipsoid(v(x, y, g + 0.02), v(1.3, 0.5, 0.42), M3([d, v(-d[1], d[0], 0.0), UP])), 0.15);
        } else {
            f.add(flat_ellipse(v(x, y, g + 0.12), d, v(-d[1], d[0], 0.0), UP, 1.3, 0.38, 0.3), 0.1);
        }
    }
    // strong scaled legs with spurs and splayed toes
    let bc = v(0.3, 0.8, g + 6.6);
    for sx in [-1.0, 1.0] {
        let th = bc + v(sx * 1.3, 0.3, -1.6);
        let hk = v(sx * 1.4, 0.4, g + 2.6);
        let ft = v(sx * 1.5, -0.2, g + 0.35);
        f.add(Ellipsoid(th, v(1.0, 1.2, 1.4), M3::ID), 0.4); // feathered thigh
        f.add(Tube::new(&[th, hk, ft], &[0.65, fp(0.42, 0.55), fp(0.38, 0.52)], false), 0.25);
        for z in linspace(0.2, 0.85, 5) {
            // leg scales
            f.add(Ring(hk + (ft - hk) * z, (ft - hk).unit(), fp(0.38, 0.5), fp(0.1, 0.2)), 0.02);
        }
        // spur
        f.add(Cone(hk + (ft - hk) * 0.5, hk + (ft - hk) * 0.5 + v(sx * 0.2, 0.9, 0.2), fp(0.25, 0.46), rf(0.2)), 0.04);
        for a in [-35f64, 0.0, 35.0] {
            let r = a.to_radians();
            let d = v(r.sin(), -r.cos(), 0.0);
            f.add(
                Tube::new(
                    &spline(&[ft, ft + d * 1.2, ft + d * 1.8 + v(0.0, 0.0, -0.25)], 2),
                    &[0.34, 0.33, 0.32, 0.32, 0.32].into_iter().map(|r_| fp(r_, 0.5)).collect::<Vec<_>>(),
                    false,
                ),
                0.06,
            );
        }
        // hind toe
        f.add(Cone(ft, ft + v(0.0, 1.0, -0.15), fp(0.28, 0.48), rf(0.2)), 0.04);
    }
    // heavy body, hackle feathers, neck stretched forward
    f.add(Displace(Ellipsoid(bc, v(2.4, 3.2, 2.4), rot(-20.0, 0.0, 0.0)), |p: V3| 0.05 * nz.at(p * 3.0), 0.06), 0.5);
    let nk = spline(&[bc + v(0.0, -1.8, 1.4), bc + v(0.0, -3.2, 3.4), bc + v(0.0, -4.8, 4.4)], 4);
    f.add(Tube::new(&nk, &[1.6, 1.45, 1.3, 1.2, 1.1, 1.0, 0.95, 0.9, 0.9], false), 0.5);
    // long, pointed, overlapping hackles draping back over the shoulders
    for row in 0..3 {
        let i = 2 + 2 * row;
        let p = nk[i];
        for j in (0..9).map(f64::from) {
            let a_ = (-160.0 + 40.0 * j + 20.0 * (row % 2) as f64).to_radians();
            let out = v(a_.cos(), 0.15, a_.sin() * 0.75 + 0.25).unit();
            let d = (v(0.0, 1.0, -0.75) + out * 0.55).unit();
            let root = p + out * (1.15 - 0.1 * row as f64);
            feather(cfg, &mut f, root, d, d.cross(out).unit(), 2.4 - 0.2 * row as f64, 0.5, 0.1);
        }
    }
    let rb = rot(-20.0, 0.0, 0.0);
    let br = v(2.4, 3.2, 2.4);
    // body feathers: overlapping rounded tips in offset rows, pointing back
    for row in 0..6 {
        let el = (-25.0 + 16.0 * row as f64).to_radians();
        for j in (0..12).map(f64::from) {
            let az = (j + 0.5 * (row % 2) as f64) * 2.0 * PI / 12.0;
            let q = v(az.cos() * el.cos(), az.sin() * el.cos(), el.sin());
            if q[1] < -0.55 {
                continue; // leave the breast under the neck smooth
            }
            let pl = rb * q.zip(br, |a, b| a * b);
            let nrm = (rb * q.zip(br, |a, b| a / b)).unit();
            let back = (v(0.0, 1.0, -0.2) - nrm * v(0.0, 1.0, -0.2).dot(nrm)).unit();
            let tilt = (nrm + back * 0.3).unit();
            f.add(Ellipsoid(bc + pl + back * 0.2, v(0.85, 0.65, fp(0.22, 0.3)), M3([back, tilt.cross(back).unit(), tilt])), 0.08);
        }
    }
    let hc = nk[nk.len() - 1] + v(0.0, -0.6, 0.6);
    f.add(Ellipsoid(hc, v(0.95, 1.2, 1.0), M3::ID), 0.3);
    let cn = v(28f64.to_radians().sin(), 0.0, 28f64.to_radians().cos()).unit(); // the comb flops over to one side
    let cs = v(0.0, 1.0, 0.0);
    let cnr = cs.cross(cn).unit();
    let cth = fp(0.32, 0.47);
    f.add(flat_ellipse(hc + v(0.0, -0.1, 0.8) + cn * 0.6, cs, cn, cnr, 1.3, 0.85, cth), 0.15); // large, floppy single comb

    // its points
    for j in (0..6).map(f64::from) {
        let p = hc + v(0.0, -0.85 + 0.38 * j, 0.8) + cn * (1.2 + 0.25 * (PI * j / 5.0).sin());
        let l = 0.9 + 0.5 * (PI * j / 5.0).sin();
        f.add(
            flat_ellipse(
                p + cn * l * 0.5 + cs * 0.1 * (j - 2.5),
                (cn + cs * 0.12 * (j - 2.5)).unit(),
                cs,
                cnr,
                l * 0.6,
                0.34,
                cth,
            ),
            0.1,
        );
    }
    // hanging wattles
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(hc + v(sx * 0.35, -0.8, -1.0), v(fp(0.35, 0.46), fp(0.3, 0.45), 0.65), M3::ID), 0.12);
        let e = hc + v(sx * 0.75, -0.3, 0.25);
        f.add(Sphere(e, 0.26), 0.03);
        f.sub(Sphere(e + v(sx * 0.15, -0.1, 0.0), if rf(0.15) == 0.15 { 0.15 } else { 0.17 }), 0.02);
    }
    f.add(Cone(hc + v(0.0, -0.9, 0.15), hc + v(0.0, -2.0, -0.15), fp(0.4, 0.52), rf(0.22)), 0.1); // upper beak
    f.add(Cone(hc + v(0.0, -0.9, -0.3), hc + v(0.0, -1.7, -0.75), fp(0.3, 0.48), rf(0.2)), 0.08); // lower beak, open
    let head_top = (hc[2] + 2.3).max(g + 18.0) - hh;
    // the ribbon of ghostly flame pouring from the beak
    let fl = spline(
        &[
            hc + v(0.0, -1.6, -0.3),
            hc + v(0.5, -3.4, -0.9),
            hc + v(-0.4, -4.4, -2.2),
            hc + v(0.6, -5.6, -4.2),
            v(0.8, -7.4, g + 0.6),
        ],
        4,
    );
    let nf = fl.len();
    // the stream's core (also a support)
    f.add(Tube::new(&fl, &(0..nf).map(|i| i as f64).map(|i| 0.42 + 0.3 * i / (nf as f64 - 1.0)).collect::<Vec<_>>(), false), 0.2);
    // the broad ribbon of flame itself, widening away from the beak
    sheet(cfg, &mut f, &fl, 0.5, v(1.0, 0.0, 0.0), 0.2, true, Some(2.0), true);
    // flickering tongues licking upward off the ribbon, longer away from the beak
    for i in 1..(nf - 1) {
        let t = i as f64 / (nf as f64 - 1.0);
        let d = (fl[i + 1] - fl[i - 1]).unit();
        let side = d.cross(UP).unit();
        let sg = if i % 2 != 0 { 1.0 } else { -1.0 };
        let ph = 1.3 * i as f64;
        let l = 0.9 + 2.0 * t + 0.4 * ph.sin();
        let out = (side * sg * 0.55 + UP + d * 0.35).unit();
        let bend = side * sg * 0.45 * (ph + 1.0).sin() + d * 0.3;
        let qq =
            spline(&[fl[i], fl[i] + out * l * 0.45, fl[i] + out * l * 0.8 + bend, fl[i] + out * l + bend * 1.8 + d * 0.3], 2);
        sheet(cfg, &mut f, &qq, 0.55 + 0.55 * t, out.cross(d) + side * 0.3, 0.18, true, None, false);
    }
    // wings half-opened, fanned flight feathers
    for sx in [-1.0, 1.0] {
        let sh = bc + v(sx * 2.0, -0.8, 1.2);
        let wr = sh + v(sx * 2.6, 0.8, 1.6);
        f.add(Tube::new(&[sh, wr], &[0.9, 0.55], false), 0.4);
        // coverts
        f.add(
            flat_ellipse(
                (sh + wr) / 2.0 + v(0.0, 0.8, -0.6),
                (wr - sh).unit(),
                v(0.0, 0.4, -1.0),
                (wr - sh).unit().cross(v(0.0, 0.4, -1.0)).unit(),
                1.8,
                1.4,
                fp(0.35, 0.5),
            ),
            0.25,
        );
        for j in (0..6).map(f64::from) {
            let a = (-10.0 + 20.0 * j).to_radians();
            let d = v(sx * a.cos() * 0.8, 0.5, -a.sin() - 0.3).unit();
            feather(
                cfg,
                &mut f,
                wr - (wr - sh).unit() * 0.45 * j,
                d,
                d.cross(v(0.0, 1.0, 0.0)).unit(),
                3.0 - 0.25 * j,
                0.45,
                0.08,
            );
        }
    }
    // long arching sickle tail feathers
    let tr = bc + v(0.0, 2.8, 1.0);
    // long, broad, arching sickle feathers, each with a central shaft
    for j in (0..5).map(f64::from) {
        let a_ = (j - 2.0) * 0.35;
        let qq = spline(
            &[
                tr,
                tr + v(a_.sin() * 1.0, 1.6, 2.8),
                tr + v(a_.sin() * 1.8, 3.6, 2.4 - 0.4 * (j - 2.0).abs()),
                tr + v(a_.sin() * 2.2, 4.6, 0.2 - 0.4 * (j - 2.0).abs()),
            ],
            3,
        );
        let nn = v(a_.cos(), -a_.sin() * 0.3, 0.0);
        sheet(cfg, &mut f, &qq, 0.85, nn, 0.1, false, None, false);
        // shaft
        f.add(
            even(&qq[1..qq.len() - 1].iter().copied().map(|q| q + nn * fp(0.3, 0.42)).collect::<Vec<_>>(), fp(0.15, 0.22)),
            0.04,
        );
        f.add(
            even(&qq[1..qq.len() - 1].iter().copied().map(|q| q - nn * fp(0.3, 0.42)).collect::<Vec<_>>(), fp(0.15, 0.22)),
            0.04,
        );
    }
    Ok(Built { info: vec![("head_top", head_top)], ..on_base(cfg, f, DIAM, Style::Earth, SEED)?.into() })
}

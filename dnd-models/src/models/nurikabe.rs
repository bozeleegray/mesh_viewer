//! Nurikabe, Large, 50 mm base: the wall yokai of Japanese folklore (Kyushu), an invisible wall that rises
//! across a road at night so that a traveller can go neither forward nor round it; tapping the foot of it
//! with a stick makes it vanish. Shown here made visible: a length of old plastered earthen wall with a tiled
//! coping has come alive across a country road. Two heavy-lidded eyes and a wide, flat mouth have opened in
//! its plaster, its belly bulges, and two stubby arms reach out from its ends to plant their hands on the
//! road and bar the way; stubby toes show under its stone footing. A traveller's paper lantern and walking
//! stick lie dropped in the road before it.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::{arange, clipped, flat_ellipse, whole};
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 8113;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 27.0), cfg.vox(0.11));
    let nz = Noise3::new(1.2, SEED);
    let fine = Noise3::new(0.35, SEED + 1);
    let mut rng = Rng::new(SEED);
    let gs = h + 0.2;
    // half width, half thickness of the wall body
    let (ws, ts) = (13.5, 2.9);
    // wall centre line, set back so the arms reach forward
    let yc = 2.0;
    // plaster bottom (on the footing) and top (under the coping)
    let (zb, zt) = (gs + 2.6, gs + 19.0);
    let plaster = |p: V3| 0.16 * nz.at(p) + 0.05 * fine.at(p);

    // fieldstone footing: two staggered courses of flat-faced, roughly squared stones, the mortar
    // core set back between them so the joints read
    for (course, (zc, hh)) in [(gs + 0.68, 0.62), (gs + 1.95, 0.58)].into_iter().enumerate() {
        let mut x = -ws - 0.6 + (if course == 0 { 0.0 } else { 0.9 });
        while x < (ws + 0.6) {
            let mut w = rng.uniform(0.95, 1.7);
            // the last stone of the course stops at the wall end
            if (x + 2.0 * w) > (ws + 0.6) {
                w = (ws + 0.6 - x) / 2.0;
                if w < 0.45 {
                    break;
                }
            }
            for sy in [-1.0, 1.0] {
                let c = v(x + w, yc + sy * (ts - 0.35), zc + rng.uniform(-0.08, 0.08));
                f.add(
                    Displace(
                        Cuboid(
                            c,
                            v(w - 0.12, 0.75, hh - 0.08),
                            0.32,
                            rot(rng.uniform(-4.0, 4.0), rng.uniform(-4.0, 4.0), rng.uniform(-5.0, 5.0)),
                        ),
                        |p: V3| 0.06 * fine.at(p),
                        0.08,
                    ),
                    0.08,
                );
            }
            x += 2.0 * w;
        }
    }
    // mortar core, set back, up into the plaster
    f.add(Cuboid(v(0.0, yc, gs + 1.45), v(ws + 0.3, ts - 0.45, 1.45), 0.3, M3::ID), 0.2);

    // plastered body with a bulging belly
    let zm = (zb + zt) / 2.0;
    // the wall leans forward over the road
    let lean = 2.5_f64.to_radians();
    // forward shift of the wall at height z
    let ly = |z: f64| -(z - zm) * lean.tan();
    f.add(Displace(Cuboid(v(0.0, yc, zm), v(ws, ts, (zt - zb) / 2.0), 1.3, rot(2.5, 0.0, 0.0)), &plaster, 0.22), 0.6);
    // belly
    f.add(Displace(Ellipsoid(v(0.0, yc - ts + 0.4, gs + 8.8), v(8.5, 1.6, 5.2), M3::ID), &plaster, 0.22), 1.5);

    // gabled tile coping
    let zr = zt + 0.2;
    let yt = yc + ly(zt);
    let mut tile_rng = Rng::new(SEED + 9);
    for sy in [-1.0, 1.0] {
        let sc = v(0.0, yt + sy * 2.3, zr + 1.05);
        let rss = rot(sy * -24.0, 0.0, 0.0);
        // roof board
        f.add(Cuboid(sc, v(ws + 1.4, 2.9, 0.4), 0.2, rss), 0.3);
        let up = rss * UP;
        // down the slope
        let dn = rss * v(0.0, sy * 1.0, 0.0);
        // hongawara: flat pan tiles under round cover tiles
        for (k, xi) in arange(-ws - 0.9, ws + 1.0, 0.95).enumerate() {
            // pan tile: a shallow flat channel
            if k % 2 == 0 {
                f.add(Cuboid(sc + v(xi, 0.0, 0.0) + up * 0.42 + dn * 0.1, v(0.55, 2.75, fp(0.3, 0.5)), 0.12, rss), 0.05);
                continue;
            }
            // a missing cover tile: the joint shows
            if [(-1.0, 9), (1.0, 21)].contains(&(sy, k)) {
                continue;
            }
            // two slipped tiles
            let slip = if [(-1.0, 23), (1.0, 7)].contains(&(sy, k)) { 0.9 } else { 0.0 };
            let yaw = v(0.25 * slip * tile_rng.uniform(-1.0, 1.0), 0.0, 0.0);
            let a = sc + v(xi, 0.0, 0.0) + up * 0.55 - dn * (2.6 - slip) + yaw;
            let b = sc + v(xi, 0.0, 0.0) + up * 0.55 + dn * (2.8 + slip) - yaw;
            f.add(Cone(a, b, 0.42, 0.45), 0.08);
            // tile end
            f.add(Sphere(b, 0.5), 0.06);
        }
    }
    let ridge = zr + 2.3;
    // rounded plaster cap under the coping
    f.add(Cuboid(v(0.0, yt, (zt + ridge) / 2.0 - 0.2), v(ws + 0.6, ts - 0.4, (ridge - zt) / 2.0), 0.6, M3::ID), 0.5);
    // ridge
    f.add(Cone(v(-ws - 1.2, yt, ridge), v(ws + 1.2, yt, ridge), 0.85, 0.85), 0.3);
    // end ridge tiles
    for sx in [-1.0, 1.0] {
        f.add(flat_ellipse(v(sx * (ws + 1.6), yt, ridge + 0.4), v(0.0, 1.0, 0.0), UP, v(1.0, 0.0, 0.0), 1.2, 1.3, 0.35), 0.15);
    }
    let head_top = ridge + 1.7 - h;

    // the face: two large, sleepy, heavy-lidded eyes with a crease above each lid, and a deep mouth
    // with a tongue and a crumbling inner edge
    // front face (at mid-height; ly() adds the lean)
    let fy = yc - ts;
    for sx in [-1.0, 1.0] {
        let ez = gs + 14.2;
        let ec = v(sx * 4.7, fy + ly(ez), ez);
        // socket
        f.sub(Ellipsoid(ec, v(2.75, 1.4, 1.8), M3::ID), 0.3);
        // eyeball
        f.add(Sphere(ec + v(0.0, 1.2, -0.2), 1.72), 0.1);
        // iris, looking down at the road
        f.add(Sphere(ec + v(-sx * 0.3, -0.35, -0.7), 0.72), 0.05);
        // pupil
        f.sub(Sphere(ec + v(-sx * 0.35, -0.88, -0.8), 0.34), 0.04);
        // heavy lid, half closed
        f.add(Displace(Ellipsoid(ec + v(0.0, 0.05, 0.6), v(2.85, 1.15, 1.0), rot(-14.0, 0.0, -sx * 6.0)), &plaster, 0.2), 0.2);
        let cr = linspace(-2.3, 2.3, 7)
            .map(|x: f64| ec + v(sx * x, -0.15 - 0.1 * (1.0 - x.abs() / 2.4), 1.55 - 0.22 * (x / 2.4).powi(2)))
            .collect::<Vec<_>>();
        // FDM: no crease, it left a sliver between the lid and the brow
        if !cfg.fdm {
            // crease above the lid
            f.sub(even(&cr, 0.3), 0.08);
        }
        // brow ridge
        f.add(Ellipsoid(ec + v(sx * 0.2, -0.2, 2.5), v(2.2, 0.6, 0.48), rot(0.0, 0.0, sx * 10.0)), 0.4);
    }
    let mz = gs + 8.2;
    let mc = v(0.0, fy + ly(mz) - 0.9, mz);
    // deep mouth
    f.sub(Ellipsoid(mc + v(0.0, 0.5, 0.1), v(5.0, 2.6, 1.15), M3::ID), 0.3);
    // tongue
    f.add(Displace(Ellipsoid(mc + v(0.6, 1.3, -0.65), v(2.8, 1.5, 0.55), M3::ID), &plaster, 0.1), 0.3);
    // lower lip
    f.add(Displace(Ellipsoid(mc + v(0.0, -0.15, -1.25), v(4.6, 0.85, 0.6), M3::ID), &plaster, 0.2), 0.35);
    // crumbled upper edge, with crumbs on the lip
    for (j, x) in linspace(-3.8, 3.8, 9).enumerate() {
        f.sub(
            Sphere(
                mc + v(x + 0.2 * (j as f64 * 2.1).sin(), -0.5, 1.05 + 0.12 * (j as f64 * 1.7).cos()),
                0.42 + 0.1 * (j % 3) as f64,
            ),
            0.08,
        );
        if j % 3 == 1 {
            f.add(Sphere(mc + v(x, -0.65, -0.72), rf(0.32)), 0.05);
        }
    }

    // plaster surface: trowel scallops, straw streaks and a rain-splashed lower band
    for sy in [-1.0, 1.0] {
        for _ in 0..34 {
            let (x, z) = (rng.uniform(-ws + 1.0, ws - 1.0), rng.uniform(zb + 2.6, zt - 0.8));
            if sy < 0.0 && x.abs() < 8.2 && z > (gs + 6.0) {
                // keep the face clear
                continue;
            }
            let c = v(x, yc + sy * ts + ly(z), z);
            // trowel scallop
            f.sub(Ellipsoid(c + v(0.0, sy * 1.05, 0.0), v(1.7, 1.25, 0.95), rot(0.0, rng.uniform(-30.0, 30.0), 0.0)), 0.35);
        }
        for _ in 0..10 {
            let (x, z) = (rng.uniform(-ws + 1.0, ws - 1.5), rng.uniform(zb + 2.4, zt - 1.0));
            if sy < 0.0 && x.abs() < 8.2 && z > (gs + 6.0) {
                continue;
            }
            let c = v(x, yc + sy * (ts - 0.12) + ly(z), z);
            // straw streak
            f.add(Cone(c, c + v(rng.uniform(0.9, 1.6), 0.0, rng.uniform(-0.12, 0.12)), rf(0.17), rf(0.15)), 0.05);
        }
    }

    // hairline cracks and chipped plaster patches
    for _ in 0..7 {
        let mut p = v(rng.uniform(-ws + 1.5, ws - 1.5), fy - 0.05, rng.uniform(zb + 1.5, zt - 1.0));
        // keep clear of the face
        if p[0].abs() < 7.5 && p[2] > (gs + 6.5) {
            p[0] = rng.uniform(8.5, ws - 1.5).copysign(p[0]);
        }
        let mut pts = vec![p];
        for _ in 0..4 {
            pts.push(pts[pts.len() - 1] + v(rng.uniform(-1.2, 1.2), 0.0, -rng.uniform(0.6, 1.4)));
        }
        f.sub(Tube::new(&pts, &[0.22, 0.2, 0.18, 0.18, 0.17], false), 0.06);
    }
    for (px, pz, sy) in [(-10.0, gs + 5.2, -1.0), (9.6, gs + 16.6, -1.0), (-6.0, gs + 13.0, 1.0)] {
        let c = v(px, yc + sy * ts, pz);
        // chipped patch
        f.sub(Ellipsoid(c, v(1.9, 0.9, 1.4), M3::ID), 0.2);
        // stones and lath showing through
        for _ in 0..4 {
            f.add(Sphere(c + v(rng.uniform(-1.1, 1.1), -sy * 0.55, rng.uniform(-0.8, 0.8)), rng.uniform(0.35, 0.55)), 0.08);
        }
        // lath
        f.add(rod(c + v(-1.5, -sy * 0.6, -0.2), c + v(1.5, -sy * 0.6, 0.3), 0.22), 0.05);
    }

    // stubby arms from the ends of the wall, hands planted on the road
    for sx in [-1.0, 1.0] {
        let sh = v(sx * (ws - 0.6), yc - 0.6, gs + 11.5);
        let el = v(sx * (ws + 4.0), yc - 2.6, gs + 8.5);
        let wr = v(sx * (ws + 5.0), yc - 7.0, gs + 1.8);
        f.add(
            Displace(
                Tube::new(&spline(&[sh, el, wr], 4), &[2.3, 2.1, 1.9, 1.75, 1.6, 1.5, 1.45, 1.4, 1.35], false),
                &plaster,
                0.22,
            ),
            1.0,
        );
        // mass where the arm leaves the wall
        f.add(Displace(Ellipsoid(sh + v(sx * 0.6, -0.4, -0.2), v(2.4, 2.6, 3.2), M3::ID), &plaster, 0.2), 1.2);
        let arm = spline(&[sh, el, wr], 4);
        // fieldstones showing through the plaster
        for t in [0.25_f64, 0.42, 0.62, 0.8] {
            let q = arm[(t * (arm.len() as f64 - 1.0)) as usize];
            let d = v(sx * 0.4, -1.0, 0.5 * (t * 9.0).sin()).unit();
            f.add(
                Displace(
                    Cuboid(q + d * fp(1.35, 1.15), v(0.6, 0.45, 0.5), 0.25, rot(t * 60.0, t * 40.0, 0.0)),
                    |p: V3| 0.05 * fine.at(p),
                    0.06,
                ),
                0.2,
            );
        }
        // cracks across the elbow (one on FDM: three left slivers between them)
        for j in 0..(if !cfg.fdm { 3 } else { 1 }) {
            let a0 = el + v(0.0, -0.9 - 0.3 * j as f64, 0.9 - 0.9 * j as f64);
            let pts = (0..5)
                .map(|i| {
                    a0 + v(
                        sx * (-1.4 + 0.7 * i as f64),
                        -0.25 * (i as f64 + j as f64).sin(),
                        0.25 * (i as f64 * 1.7 + j as f64).cos(),
                    )
                })
                .collect::<Vec<_>>();
            f.sub(even(&pts, fp(0.28, 0.5)), 0.05);
        }
        let hd = wr + v(0.0, -1.2, -0.75);
        // flat palm
        f.add(Displace(Ellipsoid(hd, v(1.9, 1.7, 0.85), M3::ID), &plaster, 0.2), 0.6);
        // stubby fingers splayed on the road
        for a in [-50.0_f64, -22.0, 4.0, 30.0] {
            let r = a.to_radians();
            let d = v(r.sin() * sx, -r.cos(), 0.0);
            f.add(Cone(hd + d * 1.0 + v(0.0, 0.0, -0.2), hd + d * 2.4 + v(0.0, 0.0, -0.45), 0.55, 0.48), 0.25);
        }
        let d = v(-sx * 0.95, -0.3, 0.0);
        // thumb
        f.add(Cone(hd + d * 1.2, hd + d * 2.2 + v(0.0, 0.0, -0.3), 0.55, 0.48), 0.25);
    }

    // stubby toes poking out under the footing
    for sx in [-1.0, 1.0] {
        for j in 0..3 {
            let c = v(sx * (4.0 + 1.25 * j as f64), yc - ts - 1.3, gs + 0.55);
            f.add(Ellipsoid(c, v(0.62, 0.9, 0.55), M3::ID), 0.25);
            // nail
            f.add(Ellipsoid(c + v(0.0, -0.62, 0.15), v(0.42, 0.25, 0.3), M3::ID), 0.05);
        }
    }

    // the traveller's dropped lantern and walking stick
    // lantern scale
    let ls = 1.3;
    // resting on the road, sunk a little
    let lc = v(-6.0, -14.5, gs + 1.3 * ls - 0.35);
    let la = v(1.0, 0.35, 0.12).unit();
    f.add(Ellipsoid(lc, v(1.6 * ls, 1.3 * ls, 1.3 * ls), M3([la, UP.cross(la).unit(), la.cross(UP.cross(la)).unit()])), 0.1);
    for s in [-1.25_f64, -0.6, 0.0, 0.6, 1.25] {
        let rr = 1.3 * ls * (1.0 - (s / 1.6).powi(2)).max(0.05).sqrt();
        // ribs
        f.add(Ring(lc + la * s * ls, la.unit(), rr, fp(0.16, 0.3)), 0.04);
    }
    for s in [-1.0, 1.0] {
        // rims
        f.add(Cone(lc + la * s * 1.45 * ls, lc + la * s * 1.75 * ls, 0.8 * ls, 0.8 * ls), 0.05);
    }
    // carrying rod from the top rim, with its hook
    let hb = lc - la * 1.75 * ls;
    let hr = fp(0.32, 0.5);
    let mut he = hb - la * 3.2 + v(0.0, 0.0, -0.9);
    he[2] = h + hr * 0.4;
    f.add(Cone(hb, he, hr, hr), 0.08);
    f.add(Cone(he, he + v(0.2, -0.5, 0.5), hr, hr * 0.9), 0.06);
    // stick
    f.add(Cone(v(4.0, -18.5, gs + 0.45), v(11.5, -12.5, gs + 0.45), 0.45, 0.42), 0.1);
    // knob
    f.add(Sphere(v(4.0, -18.5, gs + 0.5), 0.55), 0.1);
    // crumbling plaster toward the footing
    let pit = Noise3::new(0.32, SEED + 21);
    let deep = fp(0.16, 0.2);
    f.ripple(0.8, |p| {
        if p[2] > zb - 0.2 && p[2] < zb + 2.6 && p[0].abs() < ws - 0.2 && ((p[1] - yc).abs() - ts).abs() < 1.6 {
            deep * ((zb + 2.6 - p[2]) / 2.2).clamp(0.0, 1.0) * pit.at(p).abs()
        } else {
            0.0
        }
    });
    let body = whole(clipped(f, h, r_top - 0.3).to_solid()?);

    // the scorched ground at the lantern's open end, and its candle
    let open_end = lc + la * 1.9 * ls;
    let sc = v(open_end[0] + 2.2, open_end[1] + 0.6, h + 0.25);
    let scorch = Displace(
        Ellipsoid(sc, v(2.4, 1.7, 0.42), rot(0.0, 0.0, 20.0)),
        move |p: V3| 0.35 * nz.at(v(p[0] * 2.0, p[1] * 2.0, p[2])),
        0.4,
    );
    let scorch = Field::from_ops(&[add(scorch, 0.3)], cfg.vox(0.08), 0.6).to_solid()?;
    let base = textured_base(DIAM, Style::Earth, SEED, cfg)?.difference(&scorch);
    let cd = v(0.9, -0.4, 0.0).unit();
    let cst = sc + v(-0.4, 0.2, -0.05);
    let candle = [
        add(Cone(cst, cst + cd * 1.6, rf(0.48), rf(0.48)), 0.05),
        add(Cone(cst + cd * 1.6, cst + cd * 2.1, rf(0.15), rf(0.12)), 0.03),
        add(Ellipsoid(cst - UP * 0.3, v(0.9, 0.7, 0.3), M3::ID), 0.2),
    ];
    let mut cf = Field::from_ops(&candle, cfg.vox(0.07), 0.4);
    cf.floor(h - 0.6);
    figure(Manifold::batch_union(&[base, body, cf.to_solid()?]), &[("head_top", head_top)])
}

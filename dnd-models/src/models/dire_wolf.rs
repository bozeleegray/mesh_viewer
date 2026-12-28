//! Dire Wolf (#68), Large, 50 mm base. Not a scaled wolf: a Pleistocene dire wolf, heavier and
//! stockier than the grey wolf, with a broad, massive skull and jaw, a thick neck, heavy shoulders and a
//! deep barrel chest on comparatively short, stout legs; scars (across the left eye, a notched left ear,
//! three claw scars on the right flank). Lunging pose: hind paws crouched on a boulder, right fore paw
//! reaching to the ground, left fore paw raised to strike with the pads forward. Rocky 50 mm base.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, linspace, rot, v};
use crate::kits::bones;
use crate::kits::fur::{LockFur, first_hit, fur_pass};

use crate::kits::monster::canine::{surface_details, surface_groove};
use crate::kits::monster::dire_wolf::{ear_ops, foreleg_ops, head_ops, hindleg_ops, lerp};
use crate::kits::monster::wolf;
use crate::kits::parts::polyline;
use crate::noise::Noise3;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 31;
    let diam = 50.0;
    let (_, hh, _) = base_dims(diam);
    let h = cfg.vox(0.14);
    let g = hh + 0.2;
    let sh = 1.9; // head scale relative to the wolf kit
    let sl = 2.4; // forelegs: stout
    let shl = 2.3; // hind legs
    let sp = 2.1; // paws: broad
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // torso: deep barrel chest, heavy shoulders, the spine sloping down to the crouched rear
    // ribcage, deep and broad keel of the brisket, down between the elbows point of the chest withers, heavy last ribs rising to the tuck loin croup tuck-up of the flank behind the ribs
    ops.push(add(Ellipsoid(v(0.0, -2.5, g + 19.6), v(5.4, 7.6, 6.9), rot(-8.0, 0.0, 0.0)), 0.0));
    ops.push(add(Ellipsoid(v(0.0, -6.6, g + 16.2), v(3.7, 4.0, 4.4), M3::ID), 1.8));
    ops.push(add(Ellipsoid(v(0.0, -9.0, g + 18.6), v(3.2, 2.6, 3.2), M3::ID), 1.4));
    ops.push(add(Ellipsoid(v(0.0, -5.0, g + 25.6), v(3.6, 4.8, 2.6), M3::ID), 1.6));
    ops.push(add(Ellipsoid(v(0.0, 3.6, g + 19.8), v(4.2, 4.2, 4.6), rot(14.0, 0.0, 0.0)), 1.8));
    ops.push(add(Ellipsoid(v(0.0, 6.6, g + 20.8), v(3.5, 4.6, 3.3), rot(-6.0, 0.0, 0.0)), 1.8));
    ops.push(add(Ellipsoid(v(0.0, 11.4, g + 19.6), v(3.9, 4.2, 3.8), rot(-12.0, 0.0, 0.0)), 1.8));
    ops.push(sub(Ellipsoid(v(0.0, 6.2, g + 13.0), v(6.5, 3.2, 3.3), rot(-18.0, 0.0, 0.0)), 1.4));
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(sx * 3.9, -5.4, g + 21.4), v(2.4, 3.9, 5.2), rot(-25.0, 0.0, 0.0)), 1.4)); // shoulder blades
        // thigh, one smooth mass
        ops.push(add(Ellipsoid(v(sx * 3.0, 10.3, g + 16.6), v(2.3, 4.6, 5.0), rot(28.0, 0.0, 0.0)), 1.8));
    }
    // thick neck under the ruff
    ops.push(add(Cone(v(0.0, -7.6, g + 22.4), v(0.3, -11.6, g + 27.0), 4.6, 3.8), 1.4));
    ops.push(add(Ellipsoid(v(0.0, -9.0, g + 24.0), v(5.9, 4.5, 5.5), rot(-25.0, 0.0, 0.0)), 1.6)); // ruff mass
    ops.push(add(Ellipsoid(v(0.0, -10.6, g + 19.6), v(3.9, 2.8, 3.6), M3::ID), 1.6)); // chest bib
    // legs (front: point of shoulder, elbow, carpus, pastern end; hind: hip, stifle, hock, pastern end)
    let at = |x: f64, y: f64, z: f64| v(x, y, g + z);
    let fr = [at(-3.8, -7.6, 18.4), at(-3.9, -7.9, 12.6), at(-3.6, -12.0, 4.3), at(-3.6, -13.4, 1.7)];
    let fl = [at(3.8, -7.6, 18.4), at(4.1, -10.6, 14.6), at(4.0, -14.9, 13.4), at(4.0, -15.5, 10.9)];
    let hl = [at(3.3, 11.8, 18.4), at(3.9, 6.8, 12.6), at(3.6, 14.8, 9.0), v(3.5, 13.9, hh + 5.3)];
    let hr = [at(-3.3, 11.8, 18.4), at(-3.8, 7.4, 11.9), at(-3.5, 15.8, 8.4), v(-3.4, 14.9, hh + 5.1)];
    for leg in [&fr, &fl] {
        ops.extend(foreleg_ops(cfg, leg, sl));
    }
    for leg in [&hl, &hr] {
        ops.extend(hindleg_ops(cfg, leg, shl));
    }
    // raised fore paw: the carpus flexed, the paw hanging and curled back, pads turned to the rear
    let lff = v(0.0, 0.3, -0.95).unit();
    let lfu = v(0.0, -0.95, -0.3).unit();
    let ahead = v(0.0, -1.0, 0.0);
    for (c, ff, u, front, side, pads) in [
        (v(-3.6, -14.0, g - 0.12), ahead, UP, true, -1.0, false),
        (fl[3] - lfu * 0.55 * sp + lff * 0.3 * sp, lff, lfu, true, 1.0, true),
        (v(3.5, 13.4, hh + 3.75), ahead, UP, false, 1.0, false),
        (v(-3.4, 14.4, hh + 3.65), ahead, UP, false, -1.0, false),
    ] {
        let [b, d] = wolf::paw_ops(cfg, c, ff, u, sp, front, side, pads);
        ops.extend(b);
        det.extend(d);
    }
    // tail: a bushy brush drooping behind the lunge
    let tail = vec![v(0.0, 13.0, g + 21.6), v(0.15, 17.0, g + 20.0), v(0.35, 18.9, g + 16.8), v(0.5, 19.6, g + 13.4)];
    ops.extend(bones::bezier_tube(tail[0], v(0.05, 15.4, g + 21.4), tail[1], 1.6, 2.25, 8, 1.0));
    ops.extend(bones::bezier_tube(tail[1], v(0.3, 18.4, g + 18.8), tail[2], 2.3, 2.45, 7, 0.5));
    ops.extend(bones::bezier_tube(tail[2], v(0.45, 19.5, g + 15.2), tail[3], 2.45, cfg.r_haft(0.9), 7, 0.5));
    // head: heavy and broad, lowered for the lunge
    let hc = v(-0.6, -12.6, g + 28.0);
    let h_r = rot(-12.0, 0.0, -10.0);
    let (hb, hd, info) = head_ops(cfg, hc, h_r, sh, 1.08, 1.1, 30.0);
    ops.extend(hb);
    det.extend(hd);
    let mut f = Field::from_ops(&ops, h, 2.6);
    // fur: directional locks graded by region
    let (neck0, neck1) = (v(0.0, -7.4, g + 22.8), v(0.2, -11.2, g + 26.6));
    let fore = [&fr, &fl];
    let hind = [&hl, &hr];
    let mut lf = fore.map(|j| (lerp(j[1], j[2], 0.5), j[3], 2.0)).to_vec();
    lf.extend(hind.map(|j| (lerp(j[1], j[2], 0.55), j[3], 1.9)));
    let mut uf = fore.map(|j| (j[0], lerp(j[1], j[2], 0.4), 2.6)).to_vec();
    uf.extend(hind.map(|j| (j[1], lerp(j[1], j[2], 0.45), 2.4))); // muzzle: velvet neck ruff: long tiers back and down chest bib: down cheek ruff: swept back forearm feathering and breeches: longer, hanging saddle: body coat, deeper upper legs: the body coat carried down lower legs: short and close tail: down along it
    let regions = vec![
        LockFur::plain(&vec![(info.muzzle0, info.muzzle1, 2.0)], h_r * v(0.0, 1.0, 0.3), 0.34, 0.55, 0.05, seed),
        LockFur::plain(
            &vec![(hc, info.skull, 3.1), (info.brow, info.muzzle0, 1.9)],
            h_r * v(0.0, 1.0, 0.2),
            0.42,
            0.8,
            0.1,
            seed + 1,
        ),
        LockFur::plain(&vec![(neck0, neck1, 5.8)], v(0.0, 0.85, -0.5), 0.85, 2.6, 0.42, seed + 2),
        LockFur::plain(
            &vec![(v(0.0, -10.6, g + 21.8), v(0.0, -10.0, g + 16.6), 3.6)],
            v(0.0, 0.25, -0.97),
            0.8,
            2.3,
            0.38,
            seed + 3,
        ),
        LockFur::plain(
            &[-1.0, 1.0]
                .into_iter()
                .map(|sx| (hc + h_r * (v(sx * 1.45, 0.3, -0.9) * sh), hc + h_r * (v(sx * 1.55, 1.3, -1.05) * sh), 1.7))
                .collect::<Vec<_>>(),
            h_r * v(0.0, 1.0, -0.3).unit(),
            0.7,
            1.9,
            0.32,
            seed + 10,
        ),
        LockFur::plain(
            &[
                fore.into_iter().map(|j| (lerp(j[1], j[2], 0.05), lerp(j[1], j[2], 0.55), 1.6)).collect::<Vec<_>>(),
                [-1.0, 1.0]
                    .into_iter()
                    .map(|sx| (v(sx * 3.0, 13.6, g + 17.4), v(sx * 3.5, 10.6, g + 11.6), 2.0))
                    .collect::<Vec<_>>(),
            ]
            .concat(),
            v(0.0, 0.25, -1.0),
            0.72,
            2.1,
            0.32,
            seed + 11,
        ),
        LockFur::plain(&vec![(v(0.0, -5.0, g + 26.4), v(0.0, 6.0, g + 23.4), 3.4)], v(0.0, 0.95, -0.3), 0.7, 1.6, 0.26, seed + 9),
        LockFur::plain(&uf, v(0.0, 0.3, -1.0), 0.62, 1.4, 0.2, seed + 5),
        LockFur::plain(&lf, v(0.0, 0.15, -1.0), 0.38, 0.65, 0.06, seed + 6),
        LockFur::plain(
            &[-1.0, 1.0].into_iter().map(|sx| (v(sx * 3.0, 10.3, g + 19.0), v(sx * 3.6, 8.2, g + 12.6), 3.4)).collect::<Vec<_>>(),
            v(0.0, 0.45, -0.9),
            0.68,
            1.6,
            0.24,
            seed + 7,
        ),
        LockFur::plain(&vec![(tail[0], tail[1], 3.0), (tail[1], tail[3], 3.0)], v(0.05, 0.4, -0.9), 0.85, 2.5, 0.4, seed + 8),
    ];
    let body_fur = LockFur::plain(&Vec::new(), v(0.0, 0.95, -0.3), 0.7, 1.6, 0.22, seed + 9);
    let quiet = vec![(info.muzzle1, info.nose, 1.4), (info.jaw0, info.jaw1, 1.4), (info.muzzle0, info.muzzle1, 0.9)];
    fur_pass(&mut f, &regions, &body_fur, &quiet, 1.3);
    f.apply_each(&det);
    surface_details(&mut f, &info);
    // three parallel claw scars across the right flank, cut through the fur
    let c0 = v(0.0, -2.0, g + 20.0);
    for k in 0..3 {
        surface_groove(&mut f, c0 + v(0.0, 2.2 * k as f64, 0.0), v(-1.0, -0.25, 0.75), v(-1.0, 0.45, -0.35), 0.32, 0.12, 9, 0.0);
    }
    // tail brush: long locks parted by V grooves running down the tail, twisting, converging on the tip
    let tp = polyline(&tail.iter().copied().map(|q| q).collect::<Vec<_>>());
    for j in 0..8 {
        let a0 = 2.0 * PI * j as f64 / 8.0;
        let mut pts = Vec::new();
        for u in linspace(0.25, 0.97, 15) {
            let c = tp(u);
            let tg = (tp((u + 0.04).min(1.0)) - tp((u - 0.04).max(0.0))).unit();
            let (uu, vv, _) = frame(tg, UP);
            let a = a0 + 0.5 * u + 0.25 * (7.0 * u + j as f64).sin();
            let dv = uu * a.cos() + vv * a.sin();
            let hit = first_hit(&f, c, dv, 5.0);
            if let Some(hit) = hit {
                pts.push(hit + dv * cfg.pick(0.07, 0.16)); // FDM: shallower, so the locks between stay >= 1 mm
            }
        }
        for (q0, q1) in pts.windows(2).map(|w| (w[0], w[1])) {
            f.sub(Cone(q0, q1, cfg.pick(0.2, 0.3), cfg.pick(0.2, 0.3)), 0.1);
        }
    }
    // ears last, so no ruff lock lands on them
    f.apply_each(&ear_ops(cfg, hc, h_r, sh, 1.08));
    f.floor(hh - 0.6);
    let top = f.surface_point(hc, UP, 40.0).ok_or("no skin where top belongs")?;
    let head_top = top[2] - hh;
    let m_body = f.to_solid()?;
    // ground: boulder under the hind paws, scattered rocks
    let mut gops = Vec::new();
    let crag = |n: Noise3| move |p: V3| 0.55 * n.at(p) - 0.25 * n.at(v(p[0] * 1.8, p[1] * 1.8, p[2] * 1.8)).abs();

    gops.push(add(
        Displace(Ellipsoid(v(0.0, 15.5, hh - 0.4), v(7.8, 6.0, 4.8), rot(0.0, 0.0, 12.0)), crag(Noise3::new(2.4, seed + 7)), 0.9),
        0.0,
    ));
    for [x, y, rx, ry, rz] in [
        [-15.0, -6.0, 2.6, 2.2, 1.8],
        [13.5, -10.0, 2.0, 1.7, 1.4],
        [-10.0, -18.0, 1.6, 1.4, 1.1],
        [16.0, 6.0, 1.4, 1.2, 1.0],
        [-14.5, 12.5, 2.2, 1.8, 1.5],
    ] {
        gops.push(add(
            Displace(
                Ellipsoid(v(x, y, hh - 0.4), v(rx, ry, rz), M3::ID),
                crag(Noise3::new(1.5, ((x * 7.0 + y) as i64).unsigned_abs() + 3)),
                0.6,
            ),
            0.3,
        ));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    ground.floor(hh - 0.7);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_body), &[("head_top", head_top)])
}

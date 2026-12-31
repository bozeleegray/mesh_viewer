//! Field Forge (#178, 2x1), one print: a clay hearth with a pair of skin bellows, an anvil on a stump, lamellar armor on a
//! stand, a quenching tub, charcoal and two spears inside a felt wind screen on poles.
//!
//! Detail pass (#2757): one of the lumps the smith shoveled into the hearth was a dragon's egg. The hatchling sits in the
//! lower half of the shell among the coals, the upper half on its head, and has taken the first beard it saw for its mother.
//! The smith has dropped his tongs and pulls at the other end. In the charcoal basket the next egg lifts its lid.
use crate::geom::{interp, linspace, modulo, rot, v, V3};
use crate::kits::arctic::{coat, hand};
use crate::kits::folk::{curve, face, hoop, plait, two_bone, Local, Mouth};
use crate::kits::steppe::{cloud_scroll, eagle_relief, frame, grass_plate, horse_relief, GP};
use crate::kits::steppe_camp::{horses_clip, horses_lashing, horses_ring, horses_rope, loft, tub};
use crate::kits::steppe_folk::{boot_leg, closing, sash, sleeve, sleeve_on};
use crate::kits::village::{bx, cone, cyl, cyl_x, hull, revolve, rod, section, solid, sphere, union, G};
use crate::kits::village_props::{anvil, stitch_seam};
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Field, Func, Op, Prim};
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(178);
    let (hx, hy) = (G, G / 2.0);
    let z = GP;
    let h = 21.0;
    let nodes = vec![[-23.6, 0.4], [-20.0, 10.2], [-10.0, 10.2], [0.0, 10.2], [10.0, 10.2], [20.0, 10.2], [23.6, 0.4]];
    let mut parts = vec![
        screen(cfg, &nodes, z, h),
        clay_hearth(cfg, -12.6, 2.6, z, &mut rng),
        skin_bellows(cfg, -6.0, 4.4, 3.4, z),
        stump_anvil(cfg, 0.6, -6.4, z - 0.35, 0.0, 1.3),
        armor_stand(cfg, 14.2, 1.4, z, 0.0),
        tub(cfg, 9.0, -8.2, z, 2.5, 3.8),
        charcoal(cfg, -20.0, -7.8, z, &mut rng),
        spear(cfg, [5.6, 6.4, z - 0.1], [4.8, 8.8, z + h + 1.0]),
        spear(cfg, [8.6, 6.4, z - 0.1], [8.4, 8.8, z + h + 0.4]),
    ];
    // tongs on the ground before the hearth
    let tr = cfg.r_haft(0.45);
    // they lie in the trampled patch, 0.3 mm down
    let zt = z - 0.3 + tr * 0.7;
    parts.extend([rod(v(-12.8, -8.8, zt), v(-7.0, -8.0, zt), tr, 10), rod(v(-12.6, -7.6, zt), v(-7.2, -9.2, zt), tr, 10)]);
    let work = union(&parts);
    let keep = &work + &bx(-15.0, 13.0, -12.7, 8.0, -1.0, 30.0);
    let plate = grass_plate(cfg, hx, hy, &mut rng, &keep, 9, 2, &[[-5.0, -7.4, 8.6, 4.2]], &[[14.0, -10.0, 22.6, -5.6]]);
    // they draw no random numbers, so everything else stays as it was
    let family = union(&[smith(cfg), hatchling(cfg), next_egg(cfg)].map(|o| sculpted(cfg, &o)));
    Ok(Built { pieces: vec![("base", horses_clip(&(&(&plate + &work) + &family), hx, hy))], info: Vec::new() })
}

/// Felt wind screen on poles through the plan points `nodes`: one felt panel per bay, its top edge
/// sagging between the poles, with a foot hem, a stitched seam, a top rope and a motif on both faces.
fn screen(cfg: &Cfg, nodes: &[[f64; 2]], z: f64, big_h: f64) -> Manifold {
    let th = cfg.pick(1.3, 1.6);
    let rr = cfg.pick(0.5, 0.65);
    let motifs = ["cloud", "eagle", "horse", "horse", "eagle", "cloud"];
    let mut parts: Vec<Manifold> = Vec::new();
    for [x, y] in nodes.iter().copied() {
        parts.extend([
            cyl(x, y, z - 0.6, 1.0, big_h + 3.2, 16),
            sphere(1.25, 16).scale(1.0, 1.0, 0.9).translate(x, y, z + big_h + 3.0),
            sphere(1.0, 20).scale(2.0, 2.0, 0.8).translate(x, y, z - 0.1),
            horses_lashing(cfg, x, y, z + big_h - 0.3, 1.0, 2),
            horses_lashing(cfg, x, y, z + big_h * 0.5, 1.0, 2),
        ]);
    }
    for (k, (a, b)) in nodes.windows(2).map(|w| (w[0], w[1])).enumerate() {
        let l = (a[0] - b[0]).hypot(a[1] - b[1]);
        let u_ = [(b[0] - a[0]) / l, (b[1] - a[1]) / l, 0.0];
        let fr = frame(v(a[0], a[1], z), V3(u_), v(0.0, 0.0, 1.0));
        let sg = linspace(0.0, 1.0, 13).map(|t| [t * l, big_h - 1.8 * 4.0 * t * (1.0 - t)]).collect::<Vec<_>>();
        let cloth = Manifold::extrude(
            &section(&[vec![[0.0, -0.3], [l, -0.3]], sg.iter().rev().cloned().collect::<Vec<_>>()].concat()),
            th,
        )
        .translate(0.0, 0.0, -th / 2.0);
        let hem = bx(0.0, l, -0.3, 1.6, -th / 2.0 - 0.45, th / 2.0 + 0.45);
        parts.extend([
            fr.on(&cloth),
            fr.on(&hem),
            horses_rope(&sg.iter().copied().map(|[s, h]| fr.o + fr.u * s + v(0.0, 0.0, h)).collect::<Vec<_>>(), rr + 0.25, false),
        ]);
        for sgn in [-1.0, 1.0] {
            let o = fr.o + fr.u * (l / 2.0) + fr.n * (sgn * th / 2.0);
            let f2 = frame(o + v(0.0, 0.0, big_h * 0.58), fr.u * sgn, v(0.0, 0.0, 1.0));
            let m = motifs[k % motifs.len()];
            let wd = l - 3.0;
            parts.push(if m == "cloud" {
                cloud_scroll(cfg, &f2, wd, None)
            } else {
                if m == "eagle" {
                    eagle_relief(cfg, &f2, wd, None)
                } else {
                    horse_relief(cfg, &f2, wd, None)
                }
            });
            let q = fr.o + fr.n * (sgn * th / 2.0) + v(0.0, 0.0, big_h * 0.24);
            parts.push(stitch_seam(cfg, q + fr.u * 1.6, q + fr.u * (l - 1.6), cfg.pick(0.45, 0.6), 4, fr.n * sgn));
        }
    }
    union(&parts)
}

/// Clay hearth: a round block with an arched ash door, a bowl of coals, a raised clay back and
/// finger-smoothed bands.
fn clay_hearth(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let h = 5.6;
    let mut parts = vec![loft(cfg, &[[-0.1, 5.4, 4.9], [0.8, 5.4, 4.9], [h - 0.8, 4.7, 4.3], [h, 5.0, 4.6]], 44)];
    let back =
        &loft(cfg, &[[h - 0.3, 5.0, 4.6], [h + 4.6, 4.3, 3.9]], 44) - &loft(cfg, &[[h - 0.5, 3.6, 3.3], [h + 5.0, 3.0, 2.7]], 44);
    let cut = hull(&[bx(-9.0, 9.0, -9.0, -0.4, h - 1.0, h + 0.0), bx(-9.0, 9.0, -9.0, 2.0, h + 5.0, h + 5.1)]);
    parts.push(&back - &cut);
    let m = &union(&parts) - &sphere(1.0, 36).scale(3.5, 3.1, 2.0).translate(0.0, -0.2, h + 0.05);
    let door =
        Manifold::extrude(&section(&[[-1.4, 0.6], [1.4, 0.6], [1.4, 1.9], [0.0, 3.3], [-1.4, 1.9]]), 3.0).rotate(90.0, 0.0, 0.0);
    let mut m = &m - &door.translate(0.0, -3.2, 0.0);
    // drying cracks in the clay
    if !cfg.fdm {
        let mut cuts: Vec<Manifold> = Vec::new();
        for a in [-50.0_f64, 200.0, -20.0, 160.0, 235.0] {
            let (mut aa, mut zz) = (a.to_radians(), rng.uniform(1.0, 2.0));
            for _ in 0..4 {
                let (a2, z2) = (aa + rng.uniform(-0.14, 0.14), zz + rng.uniform(0.6, 1.0));
                let [p, q] =
                    [[aa, zz], [a2, z2]].map(|[t, w]| [5.25 * t.cos() * (1.0 - 0.02 * w), 4.75 * t.sin() * (1.0 - 0.02 * w), w]);
                cuts.push(rod(V3(p), V3(q), 0.2, 6));
                aa = a2;
                zz = z2;
            }
        }
        m = &m - &union(&cuts);
    }
    // ash spilling out
    let mut parts = vec![m, sphere(1.0, 14).scale(1.3, 1.2, 0.8).translate(0.0, -4.6, 0.1)];
    for _ in 0..16 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), 2.2 * rng.uniform(0.0, 1.0).sqrt());
        parts.push(
            ({
                let q = [rng.uniform(0.0, 90.0), rng.uniform(0.0, 90.0), rng.uniform(0.0, 90.0)];
                sphere(rng.uniform(0.65, 0.9), 8).rotate(q[0], q[1], q[2])
            })
            .translate(r * a.cos(), -0.2 + r * 0.9 * a.sin(), h - 1.4),
        );
    }
    // blade heating in the coals
    let bt = cfg.pick(0.38, 0.6);
    parts.push(
        hull(&[bx(-0.8, 0.8, -8.4, -8.3, -bt, bt), bx(-0.8, 0.8, -1.0, -0.9, -bt, bt)]).rotate(0.0, 0.0, -28.0).translate(
            0.0,
            0.0,
            h + 0.35,
        ),
    );
    union(&parts).translate(x, y, z)
}

/// Pair of goatskin bellows on a plank, nozzles to -X (at x0): one bag full, one pressed flat, both
/// pleated, with a slatted wooden mouth and a hand strap at the +X end.
fn skin_bellows(cfg: &Cfg, x0: f64, x1: f64, y: f64, z: f64) -> Manifold {
    let mut parts = vec![bx(x0 + 1.0, x1 + 1.0, y - 3.9, y + 3.9, z - 0.2, z + 1.0)];
    let s = sphere(1.0, cfg.seg(24));
    for [sy, kz] in [[-1.0, 1.0], [1.0, 0.62]] {
        let yc = y + sy * 1.95;
        let l = x1 - x0;
        let secs = vec![[0.22, 0.7], [0.36, 1.35], [0.55, 1.85], [0.75, 1.95], [0.94, 1.6]];
        let zc = z + 0.9 + 1.75 * kz;
        let balls = secs.iter().copied().map(|[f, r]| s.scale(0.7, r, r * kz).translate(x0 + f * l, yc, zc)).collect::<Vec<_>>();
        for (p, q) in balls.windows(2).map(|w| (&w[0], &w[1])) {
            parts.push(hull(&[p.clone(), q.clone()]));
        }
        // pleats
        for f in linspace(0.4, 0.86, 5) {
            let r = interp(
                f,
                &secs.iter().copied().map(|[a, _]| a).collect::<Vec<_>>(),
                &secs.iter().copied().map(|[_, b]| b).collect::<Vec<_>>(),
            ) + 0.28;
            parts.push(s.scale(cfg.pick(0.42, 0.6), r, r * kz).translate(x0 + f * l, yc, zc));
        }
        // nozzle
        parts.push(rod(v(x0 + 0.24 * l, yc, zc), v(x0 - 1.4, y + sy * 0.5, z + 2.6), 0.75, 14));
        // binding
        parts.push(cyl(0.0, 0.0, -0.45, 1.05, 0.9, 16).rotate(0.0, 90.0, 0.0).translate(x0 + 0.24 * l, yc, zc));
        let st = cfg.pick(0.8, 1.1);
        // wooden slats of the mouth
        for dx in [0.0, st + 0.5] {
            parts.push(bx(x1 - 0.4 + dx, x1 - 0.4 + dx + st, yc - 1.6, yc + 1.6, z + 0.8, zc + 1.95 * kz));
        }
        parts.push(bx(x1 - 0.4, x1 + 0.1 + 2.0 * st, yc - 1.0, yc + 1.0, z + 0.8, zc + 1.2 * kz));
        // hand strap
        parts.push(horses_ring(1.0, cfg.pick(0.4, 0.55), "x").translate(x1 + st * 0.5, yc, zc + 1.95 * kz + 0.2));
    }
    // clay tuyere
    parts.push(hull(&[
        sphere(1.5, 16).translate(x0 - 1.0, y, z + 2.4),
        sphere(1.1, 16).translate(x0 + 0.4, y, z + 2.4),
        bx(x0 - 2.0, x0 + 0.8, y - 1.6, y + 1.6, z - 0.1, z),
    ]));
    union(&parts)
}

/// Anvil (buildings.anvil, scaled s) on a log stump with a sawn top and a binding hoop.
fn stump_anvil(cfg: &Cfg, x: f64, y: f64, z: f64, rot: f64, s: f64) -> Manifold {
    let hs = 4.5;
    let stump = cone(0.0, 0.0, -0.1, 2.9, 2.6, hs + 0.1, cfg.seg(32));
    let hoop = cyl(0.0, 0.0, hs - 1.6, 2.95, cfg.fdm_min(0.8, 1.1), cfg.seg(32));
    let a = anvil(cfg, 0.0, 0.0, 0.0).scale(s, s, s).translate(-1.0, 0.0, hs - 0.05);
    union(&[stump, hoop, a]).rotate(0.0, 0.0, rot).translate(x, y, z)
}

/// Rows of overlapping lamellar plates round an elliptical body prof [(z, a, b)] from z0 up to z1.
fn lamellae(cfg: &Cfg, z0: f64, z1: f64, prof: &[[f64; 3]], n_rows: i64) -> Vec<Manifold> {
    let zs = prof.iter().copied().map(|q| q[0]).collect::<Vec<_>>();
    let aa = prof.iter().copied().map(|q| q[1]).collect::<Vec<_>>();
    let bb = prof.iter().copied().map(|q| q[2]).collect::<Vec<_>>();
    let hrow = (z1 - z0) / n_rows as f64;
    let th = cfg.pick(0.7, 1.1);
    let mut parts: Vec<Manifold> = Vec::new();
    for j in 0..n_rows {
        let zm = z0 + (j as f64 + 0.5) * hrow;
        let (a, b) = (interp(zm, &zs, &aa), interp(zm, &zs, &bb));
        let per = PI * (3.0 * (a + b) - ((3.0 * a + b) * (a + 3.0 * b)).sqrt());
        let n = (per / cfg.pick(1.45, 2.3)) as i64;
        let w = per / n as f64 * 1.12;
        // equal steps along the ellipse
        let t = linspace(0.0, 2.0 * PI, 721).collect::<Vec<_>>();
        let arc = {
            let mut arc = vec![0.0];
            for q in t.windows(2) {
                let step = (a * (q[1].cos() - q[0].cos())).hypot(b * (q[1].sin() - q[0].sin()));
                arc.push(arc[arc.len() - 1] + step);
            }
            arc
        };
        for k in 0..n {
            let tt = interp((k as f64 + 0.5 * modulo(j as f64, 2.0)) / n as f64 * arc[arc.len() - 1], &arc, &t);
            let yaw = (tt.sin() / b).atan2(tt.cos() / a).to_degrees();
            let pl = bx(-th / 2.0, th / 2.0, -w / 2.0, w / 2.0, -hrow * 0.56, hrow * 0.56).rotate(0.0, -11.0, 9.0);
            parts.push(pl.rotate(0.0, 0.0, yaw).translate(a * tt.cos(), b * tt.sin(), zm));
        }
    }
    parts
}

/// Lamellar armor on a stand: crossed feet, a pole flaring into the wooden body form, a coat of
/// lamellar rows with a belt and a chest disc, shoulder guards on the crossbar, and a spiked helmet with
/// a lamellar neck guard and a horsehair plume.
fn armor_stand(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    let mut parts =
        vec![bx(-4.6, 4.6, -0.8, 0.8, -0.2, 1.1), bx(-0.8, 0.8, -4.0, 4.0, -0.2, 1.1), cyl(0.0, 0.0, 0.0, 1.0, 21.0, 16)];
    let prof = vec![
        [1.6, 1.0, 1.0],
        [5.6, 4.7, 3.5],
        [9.9, 2.8, 2.1],
        [14.2, 4.3, 2.8],
        [16.6, 4.3, 2.3],
        [18.0, 1.6, 1.5],
        [19.0, 1.4, 1.4],
    ];
    parts.push(loft(cfg, &prof, 40));
    parts.extend(lamellae(cfg, 5.6, 16.6, &prof, cfg.choose(7, 5)));
    let belt = loft(cfg, &[[9.3, 3.7, 3.0], [10.5, 3.7, 3.0]], 40);
    parts.extend([belt, bx(-0.9, 0.9, -3.5, -2.5, 9.1, 10.7)]);
    let mut d = cyl(0.0, 0.0, 0.0, 1.6, 1.0, 28);
    if !cfg.fdm {
        d = &d - &(&cyl(0.0, 0.0, 0.75, 1.15, 1.0, 24) - &cyl(0.0, 0.0, 0.0, 0.8, 3.0, 24));
    }
    parts.push(d.rotate(90.0, 0.0, 0.0).translate(0.0, -2.8, 14.0));
    parts.push(cyl_x(0.0, 16.4, 0.75, -5.9, 5.9, 14));
    let th = cfg.pick(0.7, 1.1);
    // shoulder guards: three rows of plates on a backing
    for sx in [-1.0, 1.0] {
        let mut g = vec![bx(-0.5, 0.5, -2.2, 2.2, -5.2, 0.3)];
        let n = cfg.choose(3, 2);
        for j in 0..3 {
            for k in 0..n {
                let yk = (k as f64 - (n as f64 - 1.0) / 2.0) * 4.4 / n as f64;
                g.push(
                    bx(-0.3, th, yk - 2.2 / n as f64 + 0.14, yk + 2.2 / n as f64 - 0.14, -0.95, 0.95)
                        .rotate(0.0, 7.0, 0.0)
                        .translate(0.45, 0.0, -4.3 + j as f64 * 1.8),
                );
            }
        }
        let mut g = union(&[g, vec![sphere(1.0, 14).scale(0.9, 2.2, 0.8).translate(0.0, 0.0, 0.3)]].concat());
        if sx < 0.0 {
            g = g.mirror([1.0, 0.0, 0.0]);
        }
        parts.push(g.rotate(0.0, -14.0 * sx, 0.0).translate(sx * 5.5, 0.0, 16.6));
    }
    // helmet, its plume standing up from the spike
    let zh = 19.6;
    let neck = vec![[18.2, 2.5, 2.7], [20.2, 2.1, 2.3]];
    parts.push(loft(cfg, &[vec![[17.4, 1.5, 1.4]], neck.clone()].concat(), 40));
    parts.extend(lamellae(cfg, 18.2, 20.0, &neck, 1));
    parts.push(loft(
        cfg,
        &[
            [zh, 2.5, 2.7],
            [zh + 1.0, 2.75, 2.95],
            [zh + 1.7, 2.6, 2.8],
            [zh + 2.8, 2.35, 2.5],
            [zh + 3.9, 1.6, 1.7],
            [zh + 4.7, 0.7, 0.7],
            [zh + 6.4, 0.55, 0.55],
        ],
        32,
    ));
    // riveted ribs
    for k in 0..8 {
        let a = 2.0 * PI * k as f64 / 8.0;
        let rr = cfg.pick(0.32, 0.5);
        let pts = [[zh + 1.2, 2.7], [zh + 2.8, 2.36], [zh + 3.9, 1.62], [zh + 4.7, 0.75]]
            .into_iter()
            .map(|[h, r]| [r * a.cos(), r * 1.07 * a.sin(), h])
            .collect::<Vec<_>>();
        for (p, q) in pts.windows(2).map(|w| (w[0], w[1])) {
            parts.push(rod(V3(p), V3(q), rr, 8));
        }
    }
    parts.push(sphere(0.85, 12).translate(0.0, 0.0, zh + 6.0));
    // plume
    for k in 0..9 {
        let a = 2.0 * PI * k as f64 / 9.0;
        parts.push(rod(
            v(0.2 * a.cos(), 0.2 * a.sin(), zh + 5.8),
            v(1.0 * a.cos(), 1.0 * a.sin(), zh + 8.8 - 0.5 * modulo(k as f64, 2.0)),
            cfg.pick(0.4, 0.55),
            8,
        ));
    }
    union(&parts).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Basket of charcoal with lumps spilled at its foot.
fn charcoal(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let b = cone(x, y, z - 0.2, 2.2, 2.8, 3.4, cfg.seg(28));
    let mut parts =
        [
            vec![b],
            cfg.choose(vec![0.5, 1.4, 2.3, 3.2], vec![0.6, 1.9, 3.2])
                .into_iter()
                .map(|h| {
                    revolve(&CrossSection::circle(cfg.pick(0.35, 0.5), 8 as i32).translate(2.2 + 0.6 * h / 3.2, 0.0), 28)
                        .translate(x, y, z + h)
                })
                .collect::<Vec<_>>(),
        ]
        .concat();
    // lumps in the basket, then seven spilled
    let n = cfg.choose(15, 9);
    for k in 0..n + 7 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let r = if k < n { 2.1 * rng.uniform(0.0, 1.0).sqrt() } else { rng.uniform(3.0, 4.0) };
        let zz = if k < n { z + 3.2 + 0.5 * (1.0 - r / 2.1) } else { z + 0.2 };
        let sz = if k < n {
            rng.uniform(cfg.choose([0.65, 0.85], [0.9, 1.1])[0], cfg.choose([0.65, 0.85], [0.9, 1.1])[1])
        } else {
            cfg.pick(0.8, 1.0)
        };
        let tilt = if k < n { 40 } else { 15 };
        parts.push(
            ({
                let q = [
                    rng.uniform(-tilt as f64, tilt as f64),
                    rng.uniform(-tilt as f64, tilt as f64),
                    rng.uniform(-tilt as f64, tilt as f64),
                ];
                bx(-sz, sz, -sz * 0.7, sz * 0.7, -sz * 0.7, sz * 0.7).rotate(q[0], q[1], q[2])
            })
            .translate(x + r * a.cos(), y + r * a.sin(), zz),
        );
    }
    union(&parts)
}

/// Spear leaning from foot to top, with a leaf-shaped blade and a collar.
fn spear(cfg: &Cfg, foot: [f64; 3], top: [f64; 3]) -> Manifold {
    let (foot, top) = (V3(foot), V3(top));
    let d = (top - foot) / (top - foot).len();
    let fr = frame(top, v(1.0, 0.0, 0.0), d.cross(v(1.0, 0.0, 0.0)));
    let fr = if fr.n.dot(d) > 0.0 { fr } else { frame(top, v(-1.0, 0.0, 0.0), d.cross(v(1.0, 0.0, 0.0))) };
    let k = cfg.pick(0.5, 0.75);
    let blade = loft(cfg, &[[-0.4, 0.5, k], [1.2, 1.1, k], [4.2, 0.45, cfg.pick(0.35, 0.5)]], 16);
    union(&[rod(foot, top, cfg.r_haft(0.5), 12), fr.on(&blade), rod(top - d * 1.0, top - d * 0.1, 0.8, 12)])
}

// ---------------------------------------------------------------- the dragon in the coals
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The smith's place on the trampled ground, between the hearth and the anvil: -Y points to the hatchling.
fn stand() -> Local {
    Local::new(v(-7.9, -7.3, GP - 0.3), rot(0.0, 0.0, 205.4), 1.0)
}

/// The hatchling's place: z = 0 is the top of the coals, -Y points to the smith.
fn nest() -> Local {
    Local::new(v(-12.81, 3.05, GP + 5.0), rot(0.0, 0.0, 25.4), 1.0)
}

fn smith_head() -> Local {
    let k = stand();
    Local::new(k.p(0.0, -3.0, 18.3), k.r * rot(-4.0, 0.0, 0.0), 0.95)
}

/// The smith's beard: from his chin to the paws of the hatchling, and the end that hangs out of them.
fn beard() -> [V3; 4] {
    let (root, paws) = (smith_head().p(0.0, -1.7, -2.0), nest().p(0.0, -3.4, 4.1));
    [root, root.lerp(paws, 0.5) - v(0.0, 0.0, 0.2), paws, nest().p(0.1, -3.1, 2.3)]
}

/// Half an egg in the frame l, broken along a zigzag line of n teeth round the height z0: the upper half or the lower one.
fn half_egg(l: Local, radii: [f64; 3], z0: f64, n: f64, upper: bool) -> impl Prim {
    let egg = l.ell([0.0, 0.0, 0.0], radii);
    let (lo, hi) = egg.bbox();
    Func(
        move |p: V3| {
            let q = l.local(p);
            let tooth = (n * q[0].atan2(-q[1])).sin().asin() * 2.0 / PI;
            let edge = z0 + 0.28 * tooth * (q[0].hypot(q[1]) / radii[0]).min(1.0);
            let cut = if upper { edge - q[2] } else { q[2] - edge };
            smax(egg.at(p), 0.7 * cut * l.s, 0.08)
        },
        lo,
        hi,
    )
}

/// The smith, leaning back: one hand holds on to his beard, the other calls for help.
fn smith(cfg: &Cfg) -> Vec<Op> {
    let k = stand();
    let t = Local::new(k.p(0.0, 1.0, 8.7), k.r * rot(16.0, 0.0, 0.0), 1.0);
    let h = smith_head();
    let mut o = vec![add(k.ell([0.0, 1.1, 8.6], [2.5, 2.1, 2.0]), 0.0)];
    for s in [-1.0, 1.0] {
        // the left foot is braced ahead of him
        let y = if s > 0.0 { -1.4 } else { 1.2 };
        o.extend(boot_leg(cfg, k.p(1.3 * s, 1.0, 8.4), k.p(1.65 * s, y, 1.15), k.dir(0.2 * s, -1.0, 0.0), k.dir(0.3 * s, -1.0, 0.2), (4.2, 4.1)));
    }
    let c = coat(t, -1.4, 0.3, 0.0);
    let mut trim = closing(cfg, &c, -1.0);
    trim.extend(sash(cfg, &c, 180.0));
    o.push(add(Cone(t.p(0.0, 0.0, 7.8), h.p(0.0, 0.4, -1.2), 1.4, 1.2), 0.3));
    o.push(add(t.cone([-2.4, 0.1, 6.9], [2.4, 0.1, 6.9], 1.45, 1.45), 0.5));
    o.push(add(c, 0.25));
    o.extend(trim);

    o.extend(face(cfg, &h, Mouth::Grit, (0.0, -0.16), (0.5, 0.52), 0.0));
    for s in [-1.0, 1.0] {
        let thin = cfg.r_feature(0.28);
        // the beard starts at the ears and is drawn together at the chin
        o.push(add(h.vine(&[[1.7 * s, -0.4, -0.7], [1.35 * s, -1.0, -1.65], [0.4 * s, -1.6, -2.1]], &[0.42, 0.6, 0.65]), 0.15));
        o.push(add(h.vine(&[[0.15 * s, -2.2, -0.84], [0.9 * s, -1.95, -0.85], [1.55 * s, -1.75, -1.5]], &[0.33, 0.33, thin]), 0.05));
        o.push(add(h.cone([0.3 * s, -1.95, 1.0], [1.25 * s, -1.55, 0.7], thin, thin), 0.06));
    }
    // felt cap, slipping back
    let hat = Local::new(h.p(0.0, 0.35, 1.3), h.r * rot(-12.0, 0.0, 0.0), 0.95);
    o.extend([
        add(hat.ell([0.0, 0.0, 0.0], [1.95, 2.0, 1.25]), 0.05),
        add(hoop(hat.p(0.0, 0.0, 0.05), hat.dir(0.0, 0.0, 1.0), 1.8, cfg.pick(0.55, 0.62)), 0.05),
        add(hat.cone([0.0, 0.0, 0.8], [0.0, 0.1, 2.5], 1.35, 0.6), 0.2),
        add(hat.sphere([0.0, 0.1, 3.0], 0.65), 0.05),
    ]);

    let line = beard();
    o.push(add(curve(&line, &[0.75, 0.6, 0.55, 0.45]), 0.2));
    o.extend(plait(cfg, &line, k.dir(0.0, -0.8, 0.6), 0.9));
    // the right hand holds on to it below the chin, thumb up
    let along = line[2] - line[0];
    let c = line[0].lerp(line[2], 0.36) - v(0.0, 0.0, 0.18);
    o.extend(sleeve(cfg, -1.0, t.p(-2.8, 0.1, 6.9), c, along, 0.8, k.dir(-1.0, 0.2, -0.5), (4.2, 4.0)));
    let (palm, up) = (k.p(6.4, -2.7, 21.2), k.dir(0.25, 0.0, 1.0));
    let shoulder = t.p(2.8, 0.1, 6.9);
    let (elbow, wrist) = two_bone(shoulder, palm - up * 1.15, 4.2, 4.0, k.dir(1.0, 0.3, -0.5));
    o.extend(sleeve_on(cfg, [shoulder, elbow, wrist]));
    o.push(add(Cone(wrist, palm - up * 0.3, 0.6, 0.55), 0.2));
    o.extend(hand(cfg, palm, up, k.dir(-0.2, -1.0, 0.1), 1.08, true, [(4.0, 1.0), (3.0, 1.0), (4.0, 1.0), (6.0, 1.0)], 0.0));
    o
}

/// The hatchling in its half of the shell, both paws round the end of the beard, its tail over the rim of the hearth.
fn hatchling(cfg: &Cfg) -> Vec<Op> {
    let q = nest();
    let claw = cfg.r_feature(0.27);
    let mut o = vec![
        add(q.ell([0.0, 0.1, 2.2], [1.6, 1.5, 2.1]), 0.0),
        add(q.ell([0.0, -0.45, 2.1], [1.3, 1.2, 1.6]), 0.3),
        add(q.cone([0.0, 0.0, 3.3], [0.0, -0.4, 5.0], 1.05, 0.9), 0.4),
    ];
    if !cfg.fdm {
        // plates of the belly
        for z in [2.3, 2.9, 3.5] {
            o.push(sub(q.tube(&[[-0.9, -1.35, z + 0.15], [0.0, -1.68, z], [0.9, -1.35, z + 0.15]], &[0.12]), 0.04));
        }
    }
    let shell = Local::new(q.p(0.0, 0.1, 1.3), q.r, 1.0);
    o.push(add(half_egg(shell, [2.1, 2.0, 2.2], 0.4, 7.0, false), 0.03));
    let tail = [[0.9, 0.8, 1.7], [2.1, 0.3, 2.35], [2.75, -0.7, 1.6], [2.8, -2.2, 1.05], [3.0, -3.5, 0.9], [2.8, -4.2, -0.4], [2.2, -4.45, -1.7]];
    o.push(add(q.tube(&tail, &[0.8, 0.72, 0.66, 0.6, 0.55, 0.5, cfg.r_haft(0.45)]), 0.1));
    o.push(add(q.ell([2.1, -4.5, -2.0], [0.75, 0.5, 0.85]), 0.1));
    for s in [-1.0, 1.0] {
        // hind legs hang over the edge of the shell
        o.push(add(q.cone([0.9 * s, -0.7, 2.1], [1.1 * s, -2.2, 2.15], 0.85, 0.6), 0.2));
        o.push(add(q.ell([1.15 * s, -2.55, 2.05], [0.62, 0.65, 0.75]), 0.15));
        for x in [-0.36, 0.0, 0.36] {
            o.push(add(q.cone([1.15 * s + x, -2.75, 2.45], [1.15 * s + 1.15 * x, -3.05, 2.95], 0.3, claw), 0.05));
        }
        // forelegs up to the beard, claws round it
        let (elbow, paw) = ([1.55 * s, -1.9, 3.0], [0.85 * s, -3.35, 4.1 + 0.3 * s]);
        o.push(add(q.cone([1.15 * s, -0.5, 3.5], elbow, 0.68, 0.52), 0.25));
        o.push(add(q.cone(elbow, paw, 0.52, 0.45), 0.1));
        o.push(add(q.sphere(paw, 0.62), 0.12));
        for z in [-0.38, 0.0, 0.38] {
            let z = paw[2] + z;
            o.push(add(q.tube(&[[0.95 * s, -3.6, z], [0.7 * s, -4.15, z], [0.15 * s, -4.35, z]], &[0.3, 0.3, claw]), 0.04));
        }
        // the wings, not yet unfolded: rays with skin between them
        let root = [0.9 * s, 0.9, 3.5];
        let n = cfg.choose(7, 5);
        for i in 0..n {
            let f = f64::from(i) / f64::from(n - 1);
            let (sa, ca) = (75.0 - 95.0 * f).to_radians().sin_cos();
            // a finger is longer and thicker than the skin beside it
            let (l, r) = if i % 2 == 0 { (2.6 - 0.5 * f, cfg.pick(0.42, 0.52)) } else { (2.0 - 0.4 * f, cfg.pick(0.36, 0.5)) };
            o.push(add(q.cone(root, [root[0] + s * l * ca, 0.9 + 0.35 * l, root[2] + l * sa], 0.5, r), 0.1));
        }
    }

    // the head looks up to the smith
    let h = Local::new(q.p(0.0, -0.5, 5.7), q.r * rot(-28.0, 0.0, 0.0), 1.0);
    o.push(add(h.sphere([0.0, 0.0, 0.0], 1.35), 0.2));
    o.push(add(h.ell([0.0, -1.25, -0.2], [0.85, 1.05, 0.52]), 0.2));
    o.push(add(h.cone([0.0, -0.4, -0.85], [0.0, -1.6, -1.2], 0.55, 0.38), 0.12));
    o.push(sub(h.ell([0.0, -1.75, -0.76], [0.62, 0.8, cfg.pick(0.17, 0.2)]), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.36 * s, -2.0, 0.08], 0.28), 0.1));
        o.push(add(h.sphere([0.8 * s, -0.85, 0.3], 0.46), 0.03));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.4 * s, -2.28, 0.14], 0.12), 0.03));
            o.push(sub(h.sphere([0.84 * s, -1.31, 0.42], 0.17), 0.02));
        }
        o.push(add(h.cone([1.1 * s, 0.3, 0.0], [2.2 * s, 0.75, 0.5], 0.48, cfg.pick(0.32, 0.5)), 0.1));
    }
    let cap = Local::new(h.p(0.0, 0.15, 0.95), h.r * rot(-10.0, 6.0, 0.0), 1.0);
    o.push(add(half_egg(cap, [1.65, 1.65, 1.8], -0.05, 6.0, true), 0.03));
    o
}

/// The next egg in the charcoal basket: two eyes under the lifted lid, toward the smith.
fn next_egg(cfg: &Cfg) -> Vec<Op> {
    let e = Local::new(v(-19.8, -7.9, GP + 4.8), rot(0.0, 0.0, 50.0) * rot(-6.0, 6.0, 0.0), 1.0);
    let size = [1.5, 1.5, 1.9];
    let lid = Local::new(e.p(0.0, 0.15, 0.95), e.r * rot(-14.0, 0.0, 0.0), 1.0);
    let mut o = vec![
        add(half_egg(e, size, 0.15, 6.0, false), 0.0),
        add(e.ell([0.0, 0.05, 0.6], [1.2, 1.2, 1.3]), 0.03),
        add(half_egg(lid, size, 0.15, 6.0, true), 0.03),
        add(e.ell([0.0, -1.15, 0.35], [0.45, 0.5, 0.32]), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(e.sphere([0.5 * s, -0.98, 0.78], 0.42), 0.03));
        if !cfg.fdm {
            o.push(sub(e.sphere([0.5 * s, -1.4, 0.82], 0.16), 0.02));
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Smith, hatchling and egg are one body each and touch what carries them; the smith keeps clear of hearth and anvil.
    #[test]
    fn the_hatchling_has_the_beard() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let hearth = clay_hearth(cfg, -12.6, 2.6, GP, &mut Rng::new(1));
            let bellows = skin_bellows(cfg, -6.0, 4.4, 3.4, GP);
            let anvil = stump_anvil(cfg, 0.6, -6.4, GP - 0.35, 0.0, 1.3);
            let basket = charcoal(cfg, -20.0, -7.8, GP, &mut Rng::new(1));
            let [man, whelp, egg] = [smith(cfg), hatchling(cfg), next_egg(cfg)].map(|o| sculpted(cfg, &o));
            for (name, m) in [("smith", &man), ("hatchling", &whelp), ("egg", &egg)] {
                m.status().unwrap();
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
                let b = bounds(m);
                assert!(b[0] > 0.3 - G && b[1] > 0.3 - G / 2.0 && b[3] < G - 0.3 && b[4] < G / 2.0 - 0.3, "{name} {b:?}, fdm {fdm}");
            }
            // the soles go into the ground, but not through the plate
            let b = bounds(&man);
            assert!(b[2] < GP - 0.4 && b[2] > 0.5, "{b:?}, fdm {fdm}");
            for (name, a, b) in [("beard", &man, &whelp), ("coals", &whelp, &hearth), ("basket", &egg, &basket)] {
                assert!((a ^ b).volume() > 0.3, "{name}, fdm {fdm}");
            }
            for (name, a, b) in [
                ("smith and hearth", &man, &hearth),
                ("smith and anvil", &man, &anvil),
                ("smith and bellows", &man, &bellows),
                ("smith and egg", &man, &egg),
                ("hatchling and bellows", &whelp, &bellows),
            ] {
                assert!((a ^ b).is_empty(), "{name}, fdm {fdm}");
            }
        }
    }
}

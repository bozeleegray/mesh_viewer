//!
use crate::geom::{modulo, v, V3};
use crate::kits::desert::{basket, lip_gap};
use crate::kits::steppe::{cloud_scroll, eagle_relief, frame, grass_plate, horse_relief, GP};
use crate::kits::steppe_camp::{bow, bowl, chest, horse_skull, offering_bowl, quiver, rock, saddle, spirit_clip};
use crate::kits::village::{
    arange, at, bx, cone, cyl, cyl_x, cyl_y, cylinder, hull, revolve, revolve_part, rod, section, sphere, union, G,
};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;
use std::f64::consts::PI;

/// radius of the recess (top rim 2.4 mm tall)
const R1: f64 = 22.015409623025;
/// mound foot radius and height above the plate
const RM: f64 = 31.0;
/// mound foot radius and height above the plate
const HM: f64 = 23.0;
/// top of the chamber walls: the lower mound's recess floor and the top's underside
const ZC: f64 = 11.0;
/// chamber clear half-sizes
const CX: f64 = 14.0;
/// lining log radius
const LR: f64 = 1.0;
/// chamber clear half-sizes
const CY: f64 = 9.5;
/// chamber floor (plank top)
const FZ: f64 = 2.5;
/// robber's tunnel center line (y) and half-width
const TY: f64 = -3.0;
/// robber's tunnel center line (y) and half-width
const TW: f64 = 2.8;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(183);
    let hp = 1.5 * G;
    let z = GP;
    let sg = cfg.seg(128);
    let g = lip_gap(cfg);
    // lower mound: grass bank from the foot to the recess rim, a 1 mm land, the recess floor at ZC
    let land = R1 + 1.0;
    let prof = [
        vec![[0.0, z - 0.1], [RM, z - 0.1]],
        mound_profile(RM, land, 40)[1..].to_vec(),
        vec![[R1, zm(land)], [R1, ZC], [0.0, ZC]],
    ]
    .concat();
    let lower = revolve(&section(&prof), sg);
    // chamber pit, robber's tunnel (arched, under the recess floor) and the open trench outside
    let pit = bx(-CX - 2.0 * LR, CX + 2.0 * LR, -CY - 2.0 * LR, CY + 2.0 * LR, FZ - 0.05, ZC + 5.0);
    let (x_t0, x_m) = (CX - 0.5, 24.0);
    let tunnel =
        union(&[bx(x_t0, x_m + 0.6, TY - TW, TY + TW, z, z + 3.8), cyl_x(TY, z + 3.8, TW, x_t0, x_m + 0.6, cfg.seg(32))]);
    let trench = hull(&[
        bx(x_m, 33.0, TY - TW - 0.2, TY + TW + 0.2, z, z + 0.1),
        bx(x_m, 33.0, TY - TW - 1.4, TY + TW + 1.4, ZC + 2.0, ZC + 2.1),
    ]);
    let lower = &lower - &pit;
    let lower = &(&union(&[lower, lining(cfg), floor(cfg)]) - &tunnel) - &trench;
    // kerb of small stones at the mound foot, gapped at the trench
    let mut kerb: Vec<Manifold> = Vec::new();
    for k in 0..40 {
        let a = 2.0 * PI * (k as f64 + 0.5) / 40.0;
        let (px, py) = ((RM - 0.4) * a.cos(), (RM - 0.4) * a.sin());
        if px > 20.0 && (py - TY).abs() < TW + 3.0 {
            continue;
        }
        kerb.push({
            let r_a = rng.uniform(1.0, 1.3);
            rock(cfg, px, py, z + 0.3, r_a, &mut rng, 0.8, 0.3)
        });
    }
    // tunnel mouth: two props and a lintel, an earth slump half blocking it; spoil heaps outside
    let pr = cfg.pick(0.75, 0.8);
    let mut mouth =
        [-1.0, 1.0].into_iter().map(|sy| cyl(x_m + 0.5, TY + sy * (TW + 0.5), z - 0.1, pr, 7.6, 12)).collect::<Vec<_>>();
    mouth.push(cyl_y(x_m + 0.4, z + 7.9, 0.85, TY - TW - 1.6, TY + TW + 1.6, 12));
    mouth.push(heap(cfg, x_m + 1.8, TY, z, 2.2, TW + 0.2, 3.0, &mut rng, 3));
    let spoil = vec![
        heap(cfg, 33.0, -10.0, z, 3.6, 3.0, 4.0, &mut rng, 6),
        heap(cfg, 32.5, 5.2, z, 3.0, 2.6, 3.0, &mut rng, 6),
        spade(cfg, 33.6, -9.6, z + 3.4, 70.0, 22.0),
        basket(cfg, 30.0, 9.8, z - 0.1, 1.6, 1.8, true),
    ];
    // inside the chamber
    let cy = 3.6;
    let (coffin_, f1) = coffin(cfg, cy);
    let mut goods = vec![coffin_, skeleton(cfg, cy, f1)];
    let mut lid = bx(-12.8, -3.6, -5.0, -0.6, FZ - 0.1, FZ + 1.2);
    if !cfg.fdm {
        lid = &lid
            - &union(
                &[-3.6, -2.0].into_iter().map(|y| bx(-12.2, -4.2, y - 0.15, y + 0.15, FZ + 0.95, FZ + 2.0)).collect::<Vec<_>>(),
            );
    }
    let lid = &lid
        - &hull(&[
            bx(-3.6, -3.5, -5.1, -5.0, FZ - 1.0, FZ + 3.0),
            bx(-5.0, -4.9, -2.9, -2.8, FZ - 1.0, FZ + 3.0),
            bx(-3.6, -3.5, -0.6, -0.5, FZ - 1.0, FZ + 3.0),
        ]);
    // sunk: not tangent to the lid
    goods.extend([
        lid,
        horse_skull(cfg, -8.6, -2.8, FZ + 1.15, 4.4, 0.0, 0.0),
        saddle(cfg, -9.4, -7.35, FZ, 0.0, 0.55),
        cauldron(cfg, -1.6, -6.8, FZ),
        bowl(cfg, -1.2, -1.8, FZ, 0.9, 0.8),
        bowl(cfg, 1.4, -2.6, FZ, 0.8, 0.7),
        chest(cfg, 4.6, -6.8, FZ, 6.0, 3.4, 3.8, 0.0, "horse"),
        bow(cfg, v(4.6, -6.6, FZ + 3.8 + 0.5 + cfg.pick(0.45, 0.55) * 0.6), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), 6.6),
        quiver(cfg, 9.4, -7.4, FZ, 6.0, [14.0, 0.0, 0.0], 0.0),
        horse_skull(cfg, 11.8, -8.2, FZ, 4.4, 180.0, 0.0),
        spear(cfg, [-12.4, -7.8, FZ - 0.1], [-13.4, -5.2, ZC - 3.4]),
        spear(cfg, [-12.2, -5.6, FZ - 0.1], [-13.4, -3.0, ZC - 3.8]),
        heap(cfg, 12.6, TY, FZ, 2.4, 2.8, 2.0, &mut rng, 3),
        rod(v(13.4, TY - 2.6, FZ + 1.9), v(10.2, TY + 1.4, FZ + 0.6), LR * 0.9, 12),
    ]);
    // ring of standing stones: a carved stele at the front, a toppled stone where the trench comes out
    let mut stones: Vec<Manifold> = Vec::new();
    let rs = 34.6;
    for k in 0..12 {
        let az = -90.0 + 30.0 * k as f64;
        if (modulo(az + 180.0, 360.0) - 180.0).abs() < 1.0 {
            continue;
        }
        let a = az.to_radians();
        let (px, py) = (rs * a.cos(), rs * a.sin());
        if k == 0 {
            stones.push(stele(cfg, px, py, z, 5.4, 2.0, 16.0, &["horse", "eagle"]));
            stones.extend([offering_bowl(px - 4.0, py - 0.6, z, 0.9, 0.7), offering_bowl(px + 3.9, py - 0.3, z, 0.8, 0.6)]);
        } else {
            stones.push({
                let h_a = rng.uniform(9.0, 13.0);
                standing_stone(cfg, px, py, h_a, az + 90.0, &mut rng)
            });
        }
    }
    let top_ = sphere(1.0, cfg.seg(20)).scale(1.6, 4.4, 1.2);
    stones.push(hull(&[top_.translate(35.6, -2.8, z + 0.6), top_.scale(0.85, 0.9, 0.9).translate(35.4, -1.2, z + 0.7)]));
    // grass: plate, bank tufts
    let keep = union(
        &[
            vec![
                cyl(0.0, 0.0, -1.0, RM + 1.4, 60.0, 64),
                bx(x_m - 1.0, 38.1, TY - 6.0, TY + 6.0, -1.0, 60.0),
                cyl(33.0, -10.0, -1.0, 4.6, 60.0, 24),
                cyl(32.5, 5.2, -1.0, 3.8, 60.0, 24),
                cyl(30.0, 9.8, -1.0, 2.4, 60.0, 16),
            ],
            (0..12)
                .map(|k| {
                    cyl(
                        rs * (-90.0 + 30.0 * k as f64).to_radians().cos(),
                        rs * (-90.0 + 30.0 * k as f64).to_radians().sin(),
                        -1.0,
                        3.2,
                        60.0,
                        16,
                    )
                })
                .collect::<Vec<_>>(),
            vec![bx(-5.2, 5.2, -38.1, -31.0, -1.0, 60.0)],
        ]
        .concat(),
    );
    let plate = grass_plate(
        cfg,
        hp,
        hp,
        &mut rng,
        &keep,
        26,
        5,
        &[[36.0, -1.0, 2.0, 4.0]],
        &[[-36.0, -27.0, -27.0, -36.0], [26.0, 36.0, 36.0, 26.0], [-36.0, 27.0, -28.0, 35.5]],
    );
    let zf = |x: f64, y: f64| -> f64 { zm(x.hypot(y)) };
    let on_bank = |x: f64, y: f64| -> bool {
        let r = x.hypot(y);
        (land + 0.6 < r && r < RM - 2.0) && !(x > 20.0 && (y - TY).abs() < TW + 2.6)
    };
    let mut bank_tufts = surface_tufts(cfg, 56, &on_bank, &zf, &mut rng, [-RM, RM, -RM, RM], None);
    // stones sunk in the bank
    for k in 0..8 {
        let a = (22.5 + 45.0 * k as f64 + rng.uniform(-12.0, 12.0)).to_radians();
        let rr = rng.uniform(land + 1.5, RM - 3.0);
        let (px, py) = (rr * a.cos(), rr * a.sin());
        if !(px > 20.0 && (py - TY).abs() < TW + 3.0) {
            bank_tufts.push({
                let r_a = rng.uniform(1.1, 1.5);
                rock(cfg, px, py, zm(rr) - 0.25, r_a, &mut rng, 0.6, 0.3)
            });
        }
    }
    // packed stone layer on the recess floor round the chamber mouth; the top has matching pockets
    let (mut packed, mut pockets) = (Vec::new(), Vec::new());
    let mut cen: Vec<[f64; 2]> = Vec::new();
    for _ in 0..900 {
        let (px, py) = (rng.uniform(-R1, R1), rng.uniform(-R1, R1));
        let (rx, ry, ang) = (rng.uniform(1.3, 1.8), rng.uniform(1.0, 1.4), rng.uniform(0.0, 180.0));
        if px.hypot(py) + rx > R1 - 1.2 {
            continue;
        }
        if px.abs() < CX + 2.0 * LR + 0.9 + rx && py.abs() < CY + 2.0 * LR + 0.9 + rx {
            continue;
        }
        if cen.iter().copied().any(|[qx, qy]| (px - qx).hypot(py - qy) < 3.0) {
            continue;
        }
        cen.push([px, py]);
        let hz = cfg.pick(0.6, 0.7);
        packed.push(sphere(1.0, cfg.seg(16)).scale(rx, ry, hz).rotate(0.0, 0.0, ang).translate(px, py, ZC));
        pockets.push(sphere(1.0, cfg.seg(16)).scale(rx + g, ry + g, hz + g).rotate(0.0, 0.0, ang).translate(px, py, ZC));
    }
    bank_tufts.extend(packed);
    let base = spirit_clip(&union(&[vec![plate, lower], kerb, mouth, spoil, goods, stones, bank_tufts].concat()), hp);
    // mound top: solid dome on a flat underside, rim 2.4 mm tall seated in the recess, grass tufts,
    // a few sunk stones and a carved marker stone on the crown
    let rt = R1 - g;
    let tprof = [vec![[0.0, ZC], [rt, ZC]], mound_profile(rt, 0.0, 40)].concat();
    let top = revolve(&section(&tprof), sg);
    let ztop = zm(0.0);
    let marker = stele(cfg, 0.0, 0.6, ztop - 0.4, 3.6, 1.6, 7.6, &["eagle"]);
    let mut sunk: Vec<Manifold> = Vec::new();
    for k in 0..6 {
        let a = (30.0 + 60.0 * k as f64 + rng.uniform(-15.0, 15.0)).to_radians();
        let rr = rng.uniform(8.0, 17.0);
        let (px, py) = (rr * a.cos(), rr * a.sin());
        sunk.push({
            let r_a = rng.uniform(1.1, 1.5);
            rock(cfg, px, py, zm(rr) - 0.2, r_a, &mut rng, 0.6, 0.3)
        });
    }
    let tkeep = bx(-3.4, 3.4, -1.4, 2.6, 0.0, 60.0);
    let top_tufts =
        surface_tufts(cfg, 46, &(|x: f64, y: f64| x.hypot(y) < rt - 1.4), &zf, &mut rng, [-rt, rt, -rt, rt], Some(&tkeep));
    let top = &union(&[vec![top, marker], sunk, top_tufts].concat()) - &union(&pockets);
    Ok(Built { pieces: vec![("base", base), ("top", spirit_clip(&top, hp))], info: Vec::new() })
}

/// Mound surface height at radius r.
fn zm(r: f64) -> f64 {
    GP + HM * (1.0 - (r / RM).powi(2)).max(0.0)
}

fn mound_profile(r_a: f64, r_b: f64, n: i64) -> Vec<[f64; 2]> {
    (0..n + 1).map(|i| [r_a + (r_b - r_a) * i as f64 / n as f64, zm(r_a + (r_b - r_a) * i as f64 / n as f64)]).collect::<Vec<_>>()
}

/// Log lining of the chamber: four courses of round logs on each wall, crossing at the corners, a
/// wall plate on top and a post in each corner. The logs sink 0.3 mm into the pit wall and the floor
/// and overlap each other by 0.15 mm, so no face touches another tangentially and no void is sealed
/// behind them.
fn lining(cfg: &Cfg) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    let (xo, yo) = (CX + 2.0 * LR - 0.3, CY + 2.0 * LR - 0.3);
    for k in 0..4 {
        let zc = FZ + LR - 0.3 + 1.85 * LR * k as f64;
        for sy in [-1.0, 1.0] {
            parts.push(cyl_x(sy * yo, zc, LR, -xo - LR - 0.3, xo + LR + 0.3, cfg.seg(16)));
        }
        for sx in [-1.0, 1.0] {
            parts.push(cyl_y(sx * xo, zc, LR, -yo - LR - 0.3, yo + LR + 0.3, cfg.seg(16)));
        }
    }
    let (p, q) = (CX + 2.0 * LR, CY + 2.0 * LR);
    parts
        .push(&bx(-p - 0.1, p + 0.1, -q - 0.1, q + 0.1, ZC - 1.4, ZC) - &bx(-CX + 0.2, CX - 0.2, -CY + 0.2, CY - 0.2, 0.0, 20.0));
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            parts.push(cyl(sx * (CX - 0.3), sy * (CY - 0.3), FZ - 0.1, 1.1, ZC - FZ - 0.05, 12));
        }
    }
    union(&parts)
}

fn floor(cfg: &Cfg) -> Manifold {
    let mut m = bx(-CX - 2.0 * LR - 0.1, CX + 2.0 * LR + 0.1, -CY - 2.0 * LR - 0.1, CY + 2.0 * LR + 0.1, GP - 0.1, FZ);
    if !cfg.fdm {
        m = &m
            - &union(
                &arange(-CY + 2.4, CY - 1.0, 2.4)
                    .into_iter()
                    .map(|y| bx(-CX, CX, y - 0.15, y + 0.15, FZ - 0.25, FZ + 1.0))
                    .collect::<Vec<_>>(),
            );
    }
    m
}

/// Lumpy earth heap with clods and pebbles.
fn heap(cfg: &Cfg, x: f64, y: f64, z: f64, rx: f64, ry: f64, h: f64, rng: &mut Rng, n: i64) -> Manifold {
    let sp = sphere(1.0, cfg.seg(24));
    let mut parts = vec![
        &sp.scale(rx, ry, h).translate(x, y, z - 0.1)
            ^ &bx(x - rx - 1.0, x + rx + 1.0, y - ry - 1.0, y + ry + 1.0, z - 0.1, z + h + 1.0),
    ];
    for _ in 0..n {
        let a = rng.uniform(0.0, 2.0 * PI);
        let f = rng.uniform(0.3, 0.8);
        let (px, py) = (x + rx * f * a.cos(), y + ry * f * a.sin());
        let pz = z - 0.1 + h * (1.0 - f * f).max(0.0).sqrt() - 0.4;
        parts.push({
            let r_a = rng.uniform(0.9, 1.3);
            rock(cfg, px, py, pz, r_a, rng, 0.8, 0.3)
        });
    }
    union(&parts)
}

/// Spade stuck in the ground at (x, y, z): blade buried 1.6 mm, haft and a T grip.
fn spade(cfg: &Cfg, x: f64, y: f64, z: f64, yaw: f64, tilt: f64) -> Manifold {
    let t = cfg.pick(0.6, 1.0);
    let hr = cfg.r_haft(cfg.pick(0.45, 0.6));
    let parts =
        vec![bx(-1.1, 1.1, -t / 2.0, t / 2.0, -1.6, 2.0), cyl(0.0, 0.0, 1.8, hr, 9.0, 10), bx(-1.2, 1.2, -0.5, 0.5, 10.6, 11.6)];
    union(&parts).rotate(tilt, 0.0, 0.0).rotate(0.0, 0.0, yaw).translate(x, y, z)
}

/// Coffin hewn from a trunk (oval section), its top sawn flat and hollowed to a trough with upright
/// sides and a flat floor, three iron straps and a cloud scroll on each end; returns (coffin, inner
/// floor z).
fn coffin(cfg: &Cfg, cy: f64) -> (Manifold, f64) {
    let l = 13.0;
    let (r, zc) = (cfg.pick(3.0, 3.2), FZ + 2.6);
    let ztop = FZ + 3.6;
    let f1 = FZ + 1.0;
    let trunk = |rr: f64, x0: f64, x1: f64| -> Manifold {
        cyl_x(0.0, 0.0, rr, x0, x1, cfg.seg(40)).scale(1.0, 1.25, 1.0).translate(0.0, cy, zc)
    };
    let clip = bx(-l - 1.0, l + 1.0, cy - 5.0, cy + 5.0, FZ - 0.1, ztop);
    let inner = bx(-l + 1.0, l - 1.0, cy - 2.4, cy + 2.4, f1, ztop + 1.0);
    let mut parts = vec![&(&trunk(r, -l, l) ^ &clip) - &inner];
    for xs in [-8.0, 0.0, 8.0] {
        parts.push(&(&trunk(r + 0.3, xs - 0.4, xs + 0.4) ^ &clip) - &inner);
    }
    for sx in [-1.0, 1.0] {
        parts.push(cloud_scroll(
            cfg,
            &frame(v(sx * l, cy, FZ + 1.6), v(0.0, sx, 0.0), v(0.0, 0.0, 1.0)),
            3.6,
            Some(cfg.pick(1.0, 0.7)),
        ));
    }
    (union(&parts), f1)
}

/// The chief lying in the coffin, head toward -X: skull with jaw and eye sockets (resin), spine,
/// five rib pairs and a sternum, pelvis, arms along the sides and legs, a gold torc at the neck and a
/// sword laid on the chest.
fn skeleton(cfg: &Cfg, cy: f64, f1: f64) -> Manifold {
    let br = cfg.pick(0.42, 0.55);
    let zb = f1 + 0.3;
    let s = sphere(1.0, cfg.seg(16));
    let mut parts =
        vec![s.scale(1.45, 1.25, 1.1).translate(-10.0, cy, f1 + 1.0), s.scale(0.8, 0.9, 0.55).translate(-11.0, cy, f1 + 0.5)];
    if !cfg.fdm {
        parts[0] = &parts[0]
            - &union(
                &[-1.0, 1.0]
                    .into_iter()
                    .map(|sy| s.scale(0.38, 0.38, 0.38).translate(-10.9, cy + sy * 0.5, f1 + 1.8))
                    .collect::<Vec<_>>(),
            );
    }
    parts.push(rod(v(-8.8, cy, zb), v(-0.6, cy, zb), br, 10));
    for [x, rr] in [[-7.4, 1.35], [-6.3, 1.5], [-5.2, 1.55], [-4.1, 1.45], [-3.0, 1.25]] {
        let arc = revolve_part(&CrossSection::circle(br, 8 as i32).translate(rr, 0.0), cfg.seg(20), 180.0);
        parts.push(arc.rotate(90.0, 0.0, 0.0).rotate(0.0, 0.0, 90.0).scale(1.0, 1.0, 0.75).translate(x, cy, zb));
    }
    parts.push(rod(v(-7.6, cy, zb + 1.3), v(-4.2, cy, zb + 1.2), br, 10));
    parts.push(hull(
        &[-1.0, 1.0].into_iter().map(|sy| s.scale(0.9, 0.8, 0.5).translate(-0.6, cy + sy * 0.9, zb + 0.2)).collect::<Vec<_>>(),
    ));
    for sy in [-1.0, 1.0] {
        let (sh, el, wr) = ([-7.9, cy + sy * 1.45, zb + 0.1], [-3.6, cy + sy * 1.5, zb + 0.1], [0.2, cy + sy * 1.1, zb + 0.1]);
        let (hip, kn, an) = ([0.0, cy + sy * 0.8, zb + 0.1], [4.8, cy + sy * 0.8, zb + 0.1], [9.4, cy + sy * 0.7, zb + 0.1]);
        for [a, b] in [[sh, el], [el, wr], [hip, kn], [kn, an]] {
            parts.push(rod(V3(a), V3(b), br, 10));
        }
        for p in [sh, el, kn] {
            parts.push(at(&s.scale(br * 1.35, br * 1.35, br * 1.35), V3(p)));
        }
        parts.push(hull(&[at(&s.scale(0.4, 0.45, 0.3), V3(an)), s.scale(0.5, 0.55, 0.3).translate(10.6, an[1], zb)]));
    }
    let torc = revolve(&CrossSection::circle(cfg.pick(0.35, 0.5), 10 as i32).translate(1.25, 0.0), cfg.seg(24));
    parts.push(torc.rotate(0.0, 90.0, 0.0).translate(-8.7, cy, f1 + 0.7));
    for sy in [-1.0, 1.0] {
        parts.push(s.scale(0.55, 0.55, 0.55).translate(-8.7, cy + sy * 0.5, f1 + 1.9));
    }
    // sword on the chest: blade from the sternum to the knees, cross guard, grip and pommel
    let bt = cfg.pick(0.6, 1.0);
    let (za, zb_) = (zb + 1.85, zb + 0.6);
    let blade = hull(&[
        bx(-5.6, -5.5, cy - 0.5, cy + 0.5, za - bt / 2.0, za + bt / 2.0),
        bx(4.8, 4.9, cy - cfg.pick(0.2, 0.5), cy + cfg.pick(0.2, 0.5), zb_ - bt / 2.0, zb_ + bt / 2.0),
    ]);
    parts.extend([
        blade,
        bx(-6.0, -5.5, cy - 1.3, cy + 1.3, za - 0.45, za + 0.45),
        rod(v(-8.0, cy, za + 0.2), v(-6.0, cy, za), 0.5, 10),
        sphere(0.75, 12).translate(-8.2, cy, za + 0.2),
    ]);
    union(&parts)
}

/// Bronze cauldron on a hollow conical foot with two upright loop handles.
fn cauldron(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let sg = cfg.seg(32);
    let mut parts = vec![cone(x, y, z - 0.1, 1.4, 0.8, 1.6, sg)];
    let mut body =
        &sphere(1.0, sg).scale(2.2, 2.2, 1.9).translate(x, y, z + 3.0) ^ &bx(x - 3.0, x + 3.0, y - 3.0, y + 3.0, z, z + 4.2);
    if !cfg.fdm {
        body = &body
            - &(&sphere(1.0, sg).scale(1.7, 1.7, 1.5).translate(x, y, z + 3.2)
                ^ &bx(x - 3.0, x + 3.0, y - 3.0, y + 3.0, z + 2.2, z + 6.0));
    }
    parts.push(body);
    parts.push(&cyl(x, y, z + 3.9, 2.0, 0.4, sg) - &cyl(x, y, z + 3.0, cfg.pick(1.7, 1.2), 2.0, sg));
    let hr = cfg.pick(0.4, 0.55);
    for sx in [-1.0, 1.0] {
        let h = revolve_part(&CrossSection::circle(hr, 8 as i32).translate(0.9, 0.0), 16, 180.0).rotate(90.0, 0.0, 0.0);
        parts.push(h.translate(x + sx * 1.3, y, z + 4.1));
    }
    union(&parts)
}

fn spear(cfg: &Cfg, foot: [f64; 3], top: [f64; 3]) -> Manifold {
    let (foot, top) = (V3(foot), V3(top));
    let d = (top - foot) / (top - foot).len();
    let r = cfg.r_haft(0.45);
    let tip = top + d * 2.4;
    let s = sphere(1.0, 10);
    let blade = hull(&[
        at(&s.scale(0.75, 0.75, 0.75), top + d * 0.6),
        at(&s.scale(cfg.pick(0.2, 0.5), cfg.pick(0.2, 0.5), cfg.pick(0.2, 0.5)), tip),
    ]);
    union(&[rod(foot, top, r, 10), blade, at(&sphere(r * 1.4, 10), top)])
}

/// Dressed standing stone w x d, h tall, set 0.6 mm into the ground, with a rounded head; its front
/// (-Y) face carries the reliefs named in motifs (bottom to top) over a cloud scroll, its back a
/// cloud scroll.
fn stele(cfg: &Cfg, x: f64, y: f64, z: f64, w: f64, d: f64, h: f64, motifs: &[&'static str]) -> Manifold {
    let s = sphere(1.0, cfg.seg(20));
    let zs = z + h - w * 0.45;
    let body = bx(x - w / 2.0, x + w / 2.0, y - d / 2.0, y + d / 2.0, z - 0.6, zs);
    let head = hull(&[
        bx(x - w / 2.0, x + w / 2.0, y - d / 2.0, y + d / 2.0, zs - 0.01, zs),
        s.scale(w * 0.32, d / 2.0, w * 0.3).translate(x, y, z + h - w * 0.3),
    ]);
    let mut parts = vec![body, head];
    let n = motifs.len();
    let span = zs - z - 3.6;
    for (i, mo) in motifs.iter().copied().enumerate() {
        let zc = z + 3.4 + span * (i as f64 + 0.5) / n as f64;
        let fr = frame(v(x, y - d / 2.0, zc), v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0));
        parts.push(if mo == "horse" { horse_relief(cfg, &fr, w - 1.2, None) } else { eagle_relief(cfg, &fr, w - 1.0, None) });
    }
    parts.push(cloud_scroll(cfg, &frame(v(x, y - d / 2.0, z + 1.8), v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0)), w - 1.0, None));
    parts.push(cloud_scroll(cfg, &frame(v(x, y + d / 2.0, z + h * 0.55), v(-1.0, 0.0, 0.0), v(0.0, 0.0, 1.0)), w - 1.0, None));
    union(&parts)
}

/// Rough standing stone h mm high with a slight lean, set 0.6 mm into the plate.
fn standing_stone(cfg: &Cfg, x: f64, y: f64, h: f64, yaw: f64, rng: &mut Rng) -> Manifold {
    let s = sphere(1.0, cfg.seg(20));
    let lean = [rng.uniform(-0.7, 0.7), rng.uniform(-0.7, 0.7)];
    let (a, b) = (rng.uniform(2.0, 2.4), rng.uniform(1.3, 1.6));
    let mut secs = [[0.0, 1.0], [0.45, 0.92], [0.85, 0.75]]
        .into_iter()
        .map(|[f, k]| s.scale(a * k, b * k, 1.4).translate(lean[0] * f, lean[1] * f, GP - 0.6 + 1.4 + f * (h - 2.8)))
        .collect::<Vec<_>>();
    secs.push(s.scale(a * 0.5, b * 0.55, 1.0).translate(lean[0], lean[1], GP + h - 1.5));
    hull(&secs).rotate(0.0, 0.0, yaw).translate(x, y, 0.0)
}

/// Grass blade as the kit's, 1.25 mm thick at the foot in FDM (the kit blade measures under 0.9 mm on
/// a slope, where the blades make up much of the surface).
fn blade_t(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, lean: f64, az: f64) -> Manifold {
    let (r0, r1) = (cfg.pick(0.4, 0.65), cfg.pick(0.36, 0.6));
    cylinder(h, r0, r1, 8).rotate(lean, 0.0, az).translate(x, y, z - 0.2)
}

/// n grass tufts on the surface z = zf(x, y), each blade sunk at its own foot; ok(x, y) says where a
/// tuft may stand, lim = (x0, x1, y0, y1) bounds the search and keep is a keep-out solid.
fn surface_tufts(
    cfg: &Cfg,
    n: i64,
    ok: &dyn Fn(f64, f64) -> bool,
    zf: &dyn Fn(f64, f64) -> f64,
    rng: &mut Rng,
    lim: [f64; 4],
    keep: Option<&Manifold>,
) -> Vec<Manifold> {
    let (mut out, mut placed) = (Vec::new(), 0.0);
    for _ in 0..n * 30 {
        if placed >= n as f64 {
            break;
        }
        let (x, y) = (rng.uniform(lim[0], lim[1]), rng.uniform(lim[2], lim[3]));
        if !ok(x, y) {
            continue;
        }
        let mut blades: Vec<Manifold> = Vec::new();
        for _ in 0..rng.integers(4, 7) {
            let (bx_, by) = (x + rng.uniform(-0.6, 0.6), y + rng.uniform(-0.6, 0.6));
            blades.push(blade_t(
                cfg,
                bx_,
                by,
                zf(bx_, by) - 0.15,
                rng.uniform(1.3, 2.3),
                rng.uniform(10.0, 30.0),
                rng.uniform(0.0, 360.0),
            ));
        }
        let t = union(&blades);
        if keep.is_some_and(|k| !t.intersection(k).is_empty()) {
            continue;
        }
        out.push(t);
        placed += 1.0;
    }
    out
}

//! Ash-Waste Hovels (#249), 2x2. The notes are in `dnd-minis/src/village/hell_terrain.py`.
use crate::geom::{linspace, modulo, v, M3, V3};
use crate::kits::infernal::{basalt_plate, bone, extrude, flame, horn, horned_skull, iron_chain, lay, pave, rect, PH};
use crate::kits::underdark::{ball, lathe, polar, shackles};
use crate::kits::village::{
    bx, ccw, cyl, cyl_y, diff, hull, hull_points, len2, place, relief_slab, revolve, rod, section, section_bounds, sub2, union, G,
};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::{CrossSection, JoinType};
use std::f64::consts::PI;

const HUT_A: [[f64; 2]; 6] = [[-23.5, 0.6], [-1.8, 0.6], [-1.2, 9.0], [-3.4, 22.6], [-14.6, 23.6], [-23.5, 20.8]];
const HUT_B: [[f64; 2]; 6] = [[3.0, -3.6], [22.4, -3.6], [23.5, 4.6], [23.5, 17.6], [16.6, 20.2], [2.6, 18.4]];
/// hut walls
const TW: f64 = 2.6;
/// wall heads
const WH: f64 = 35.2;
/// depth and width of the 45-degree seat in a wall head
const SEAT: f64 = 1.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(249);
    let plate = basalt_plate(cfg, 2.0, 2.0, &mut rng, &[], Some(&(&grown(&HUT_A, 0.2) + &grown(&HUT_B, 0.2))), 5.0, 0.2, PH);
    let (a, ia) = hut(
        cfg,
        &HUT_A,
        &mut rng,
        ["slag", "bone", "scrap", "slag", "bone", "scrap"],
        [0.0, 0.0, 13.0, 30.0],
        [[2.0, 0.0, 22.0, 2.4], [5.0, 0.0, 22.0, 2.4]],
    );
    let (b, ib) = hut(
        cfg,
        &HUT_B,
        &mut rng,
        ["scrap", "bone", "slag", "bone", "scrap", "slag"],
        [0.0, 0.0, 13.0, 30.0],
        [[2.0, 0.0, 22.0, 2.4], [4.0, 0.0, 22.0, 2.4]],
    );
    let drift = ash(
        cfg,
        [
            [-25.0, 0.0, 8.0, 6.0, 20.0, 5.0],
            [-1.5, -2.0, 5.0, 7.0, 70.0, 4.2],
            [25.0, -5.0, 6.0, 9.0, 0.0, 4.6],
            [23.0, 24.0, 13.0, 5.0, -8.0, 5.0],
            [-7.0, 25.0, 9.0, 3.4, 0.0, 3.0],
            [-17.5, -20.6, 6.5, 3.6, -6.0, 2.0],
            [19.5, -21.0, 5.0, 3.2, 8.0, 1.8],
            [1.0, 20.0, 4.0, 6.0, 0.0, 3.4],
        ],
    );
    let drift = diff(
        &drift,
        &[
            extrude(&ia.offset(1.0, JoinType::Round, 2.0, 0), 0.0, 60.0),
            extrude(&ib.offset(1.0, JoinType::Round, 2.0, 0), 0.0, 60.0),
            bx(-20.0, -6.0, -9.0, 5.0, PH, 60.0),
            bx(5.6, 19.6, -13.0, 2.0, PH, 60.0),
        ],
    );
    let mut parts =
        vec![plate, drift, a.clone(), b, hearth(cfg, -1.6, -13.6, PH, &mut rng), begging_bowl(cfg, 8.0, -19.6, PH + 0.1)];
    // inside: bedding against the back walls, a shelf of finds, chains on hooks
    parts.extend([
        bed(cfg, 14.0, 6.4, &mut rng).rotate(0.0, 0.0, -6.0).translate(-13.2, 17.6, PH),
        bed(cfg, 12.5, 5.6, &mut rng).rotate(0.0, 0.0, 90.0).translate(18.6, 10.8, PH),
    ]);
    parts.extend([
        horned_skull(cfg, -6.6, 8.4, PH, 1.7, -30.0, true),
        ball(cfg, 6.6, 13.6, PH + 1.2, 1.7, [1.0, 1.0, 0.9], 16),
        cyl(6.6, 13.6, PH + 2.2, 0.9, 1.6, 16),
    ]);
    for [x, y, a] in [[-10.0, 20.45, 5.0], [8.0, 16.45, -7.0]] {
        parts.push(shackles(cfg, x, y, 24.0, 7.0, a));
    }
    // broken chains: a stake with a ring, a run of chain that ends in the ash, cuffs sprung open
    let (sx, sy) = (-18.6, -14.6);
    parts.extend([
        horn(cfg, &[v(sx, sy, 1.0), v(sx + 0.2, sy, 5.0), v(sx - 0.4, sy + 0.2, 9.4)], 1.7, 0.7, 3, 16, 1.0),
        diff(&cyl(sx, sy, PH + 3.4, 2.3, 1.3, 24), &[cyl(sx, sy, PH, 1.2, 9.0, 20)]),
    ]);
    let zc = PH + 0.75;
    parts.extend([
        iron_chain(cfg, v(sx + 1.9, sy, PH + 3.8), v(sx + 5.6, sy - 1.6, zc), 0.5, Some(1.3)),
        ground_chain(cfg, &[[sx + 5.6, sy - 1.6], [sx + 8.4, sy - 5.0], [sx + 6.4, sy - 7.8]], zc, 1.3),
        cuff(cfg, sx + 4.0, sy - 8.0, PH, 160.0, 1.9),
    ]);
    parts.extend([
        cuff(cfg, 18.2, -17.6, PH, 40.0, 1.9),
        ground_chain(cfg, &[[16.4, -18.8], [13.6, -21.4]], zc, 1.3),
        bone(cfg, v(-9.0, -8.0, PH + 0.9), v(-5.6, -6.4, PH + 0.9), 0.8),
        bone(cfg, v(20.0, -13.0, PH + 0.9), v(22.6, -10.4, PH + 0.9), 0.8),
    ]);
    let base = &union(&parts) ^ &bx(-G + 0.2, G - 0.2, -G + 0.2, G - 0.2, 0.0, WH);
    Ok(Built {
        pieces: vec![
            ("base", base),
            ("roof_scrap", hut_roof(cfg, &HUT_A, &mut rng, "scrap", [0.8, 0.6], 14.5)),
            ("roof_slag", hut_roof(cfg, &HUT_B, &mut rng, "slag", [-0.6, 0.8], 14.5)),
        ],
        info: Vec::new(),
    })
}

fn grown(p: &[[f64; 2]], d: f64) -> CrossSection {
    section(p).offset(d, JoinType::Miter, 2.0, 0)
}

/// Sides of a counter-clockwise outline: (length, angle, middle x, middle y).
fn edges(p: &[[f64; 2]]) -> Vec<[f64; 4]> {
    let mut out: Vec<[f64; 4]> = Vec::new();
    for ([ax, ay], [bx_, by]) in p.iter().copied().zip([p[1..].to_vec(), p[..1].to_vec()].concat()) {
        let l = (bx_ - ax).hypot(by - ay);
        let a = (by - ay).atan2(bx_ - ax).to_degrees();
        out.push([l, a, (ax + bx_) / 2.0, (ay + by) / 2.0]);
    }
    out
}

/// Relief built on the ground plane (z up) turned into face-local coordinates (x along, -y out, z up).
fn on_wall(m: &Manifold) -> Manifold {
    m.rotate(90.0, 0.0, 0.0)
}

/// Face-local: lumps of slag fused into a wall.
fn slag_face(cfg: &Cfg, l: f64, z0: f64, z1: f64, rng: &mut Rng, size: f64, rise: f64) -> Manifold {
    let mut m = vec![on_wall(&pave(cfg, &rect(-l / 2.0, l / 2.0, z0, z1), 0.1, rng, size, rise))];
    for _ in 0..(l * (z1 - z0) / 38.0) as i64 {
        let r = rng.uniform(1.0, 1.9);
        m.push(ball(cfg, rng.uniform(-l / 2.0 + r, l / 2.0 - r), 0.1, rng.uniform(z0 + r, z1 - r), r, [1.15, 0.65, 0.8], 14));
    }
    union(&m)
}

/// Ground-plane sheet of scrap iron about the origin, lying on z = 0: bent rim, ribs or patches, rivets.
fn scrap_sheet(cfg: &Cfg, w: f64, h: f64, rng: &mut Rng) -> Manifold {
    let t = cfg.pick(0.85, 1.1);
    let c = 0.8;
    let o = vec![
        [-w / 2.0 + c, -h / 2.0],
        [w / 2.0, -h / 2.0],
        [w / 2.0, h / 2.0 - c],
        [w / 2.0 - c, h / 2.0],
        [-w / 2.0, h / 2.0],
        [-w / 2.0, -h / 2.0 + c],
    ];
    let mut m = vec![extrude(&section(&ccw(&o)), -0.6, t)];
    let k = rng.integers(0, 3);
    // corrugated
    if k == 0 {
        let n = ((w / 1.9) as i64).max(2);
        for i in 0..n {
            m.push(cyl_y(-w / 2.0 + (i as f64 + 0.5) * w / n as f64, t - 0.1, 0.5, -h / 2.0 + 0.5, h / 2.0 - 0.5, 10));
        }
    } else {
        // patched
        if k == 1 {
            m.push(bx(-w * 0.28, w * 0.2, -h * 0.25, h * 0.22, 0.0, t + 0.5).rotate(0.0, 0.0, rng.uniform(-14.0, 14.0)));
        }
    }
    let r = cfg.pick(0.42, 0.55);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            m.push(ball(cfg, sx * (w / 2.0 - 1.1), sy * (h / 2.0 - 1.1), t, r, [1.0, 1.0, 1.0], 10));
        }
    }
    union(&m)
}

/// Ground-plane shingling of scrap sheets over a rectangle, each askew.
fn scrap_field(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, rng: &mut Rng, w: f64, h: f64) -> Manifold {
    let mut m: Vec<Manifold> = Vec::new();
    let (nx, ny) = (((x1 - x0) / w).round_ties_even().max(1.0), ((y1 - y0) / h).round_ties_even().max(1.0));
    let (dx, dy) = ((x1 - x0) / nx, (y1 - y0) / ny);
    for j in 0..ny as i64 {
        for i in 0..(nx + modulo(j as f64, 2.0)) as i64 {
            let x = x0 + (i as f64 + 0.5 - 0.5 * modulo(j as f64, 2.0)) * dx;
            m.push(
                ({
                    let w_a = dx * rng.uniform(1.0, 1.18);
                    let h_a = dy * rng.uniform(1.0, 1.15);
                    scrap_sheet(cfg, w_a, h_a, rng)
                })
                .rotate(0.0, 0.0, rng.uniform(-7.0, 7.0))
                .translate(x, y0 + (j as f64 + 0.5) * dy, rng.uniform(-0.25, 0.3)),
            );
        }
    }
    union(&m)
}

/// Face-local: long bones stood side by side and tied with two cords.
fn lashed_bones(cfg: &Cfg, l: f64, z0: f64, z1: f64, rng: &mut Rng) -> Manifold {
    let mut m: Vec<Manifold> = Vec::new();
    let n = ((l / 2.9) as i64).max(2);
    for i in 0..n {
        let x = -l / 2.0 + (i as f64 + 0.5) * l / n as f64;
        let t = z1 - rng.uniform(0.6, 3.0);
        m.push(bone(cfg, v(x + rng.uniform(-0.3, 0.3), -0.25, z0 + 1.2), v(x + rng.uniform(-0.3, 0.3), -0.25, t - 1.2), 1.05));
    }
    for z in [z0 + (z1 - z0) * 0.3, z0 + (z1 - z0) * 0.7] {
        for q in [0.0, cfg.pick(1.05, 1.7)] {
            m.push(bx(-l / 2.0 + 0.2, l / 2.0 - 0.2, -1.6, 0.2, z + q, z + q + cfg.pick(0.75, 1.2)));
        }
    }
    union(&m)
}

/// Puts a face-local solid on a side from `edges`.
fn on_side(m: &Manifold, e: [f64; 4]) -> Manifold {
    m.rotate(0.0, 0.0, e[1]).translate(e[2], e[3], 0.0)
}

/// Hull of outline a at z0 and outline b at z1.
fn loft(a: &CrossSection, z0: f64, b: &CrossSection, z1: f64) -> Manifold {
    hull(&[extrude(a, z0, z0 + 0.001), extrude(b, z1 - 0.001, z1)])
}

/// Walls of a hut on outline P. clad: cladding per side ('slag', 'scrap', 'bone'); door: (side, offset, w, h);
/// holes: (side, offset, z, r) spy holes barred with a bone. Returns (solid, inside outline).
fn hut(
    cfg: &Cfg,
    p: &[[f64; 2]],
    rng: &mut Rng,
    clad: [&'static str; 6],
    door: [f64; 4],
    holes: [[f64; 4]; 2],
) -> (Manifold, CrossSection) {
    let inn = grown(p, -TW);
    let body = extrude(&grown(p, 0.0), 0.5, WH);
    let (mut tex, mut cut, mut extra, mut room_tex) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let es = edges(p);
    for (e, c) in es.iter().copied().zip(clad) {
        let l = e[0];
        let (z0, z1) = (PH - 0.3, WH - 0.2);
        let t: Manifold;
        if c == "slag" {
            t = slag_face(cfg, l - 1.0, z0, z1, rng, 4.2, 0.8);
        } else if c == "scrap" {
            t = &on_wall(&scrap_field(cfg, -l / 2.0 + 0.6, l / 2.0 - 0.6, z0, z1, rng, 6.0, 6.5))
                ^ &bx(-l / 2.0 - 0.4, l / 2.0 + 0.4, -4.0, 1.0, z0, z1);
        } else {
            t = lashed_bones(cfg, l - 1.2, z0, z1, rng);
        }
        tex.push(on_side(&t, e));
        // inside: rough blocks pressed into the slag, none at the seat
        let w = l - 2.0 * TW - 1.0;
        if w > 3.0 {
            room_tex.push(on_side(
                &on_wall(&pave(cfg, &rect(-w / 2.0, w / 2.0, PH, WH - 3.4), 0.0, rng, 4.8, 0.3))
                    .mirror([0.0, 1.0, 0.0])
                    .translate(0.0, TW, 0.0),
                e,
            ));
        }
    }
    // corner posts of tusk, foot in the ground, tip over the wall head
    for [x, y] in p.iter().copied() {
        let (mx, my) = (
            p.iter().copied().map(|q| q[0]).sum::<f64>() / p.len() as f64,
            p.iter().copied().map(|q| q[1]).sum::<f64>() / p.len() as f64,
        );
        let dn = (x - mx).hypot(y - my);
        let (dx, dy) = ((x - mx) / dn, (y - my) / dn);
        extra.push(
            &horn(
                cfg,
                &[
                    v(x - dx * 0.9, y - dy * 0.9, 1.0),
                    v(x - dx * 0.6, y - dy * 0.6, 12.0),
                    v(x - dx * 0.8, y - dy * 0.8, 24.0),
                    v(x - dx * 1.2, y - dy * 1.2, WH - 0.9),
                ],
                1.7,
                1.25,
                5,
                16,
                1.0,
            ) ^ &bx(-99.0, 99.0, -99.0, 99.0, 0.0, WH - 0.4),
        );
    }
    let [k, u_, w, h] = door;
    let e0 = es[k as i64 as usize];
    cut.push(on_side(&pointed_shape(cfg, u_, PH, w, h, -6.0, TW + 2.0, 0.0, None), e0));
    // two tusks lean together over the door
    for s in [-1.0, 1.0] {
        extra.push(on_side(
            &horn(
                cfg,
                &[
                    v(u_ + s * (w / 2.0 + 1.0), -1.3, 1.2),
                    v(u_ + s * (w / 2.0 + 2.1), -1.6, h * 0.35),
                    v(u_ + s * (w / 2.0 + 0.9), -1.5, h * 0.72),
                    v(u_ + s * 1.6, -1.5, PH + h + 1.9),
                    v(u_ - s * 2.4, -1.4, PH + h + 4.4),
                ],
                1.65,
                cfg.pick(0.6, 0.7),
                6,
                16,
                1.0,
            ),
            e0,
        ));
    }
    for [k2, u2, z, r] in holes {
        let e2 = es[k2 as i64 as usize];
        cut.push(on_side(&cyl_y(u2, z, r, -6.0, TW + 2.0, 24), e2));
        extra.push(on_side(
            &union(&[
                bone(cfg, v(u2 - 0.6, -0.1, z - r - 0.8), v(u2 + 0.6, -0.1, z + r + 0.8), 0.8),
                diff(&cyl_y(u2, z, r + 1.3, -1.7, 0.6, 24), &[cyl_y(u2, z, r, -6.0, 6.0, 24)]),
            ]),
            e2,
        ));
    }
    let m = diff(
        &union(&[vec![body], tex].concat()),
        &[
            vec![
                extrude(&inn, PH - 0.45, 99.0),
                loft(
                    &inn.offset(-0.01, JoinType::Round, 2.0, 0),
                    WH - SEAT,
                    &inn.offset(SEAT, JoinType::Miter, 2.0, 0),
                    WH + 0.01,
                ),
            ],
            cut.clone(),
        ]
        .concat(),
    );
    let room = extrude(&inn.offset(-0.01, JoinType::Round, 2.0, 0), PH, 99.0);
    let extra = diff(
        &union(&extra),
        &[
            cut.clone(),
            vec![
                room,
                loft(
                    &inn.offset(-0.01, JoinType::Round, 2.0, 0),
                    WH - SEAT,
                    &inn.offset(SEAT, JoinType::Miter, 2.0, 0),
                    WH + 0.01,
                ),
            ],
        ]
        .concat(),
    );
    let room_tex = diff(&union(&room_tex), &cut);
    let floor = pave(cfg, &inn.offset(-0.1, JoinType::Round, 2.0, 0), PH, rng, 4.6, 0.12);
    (&union(&[m, extra, room_tex, floor]) ^ &bx(-99.0, 99.0, -99.0, 99.0, 0.0, WH), inn)
}

/// Drifted ash: smooth mounds (x, y, rx, ry, turn, height) with wind ripples on them.
fn ash(cfg: &Cfg, bumps: [[f64; 6]; 8]) -> Manifold {
    let step = if cfg.draft { 0.8 } else { 0.4 };
    let surface = |x: f64, y: f64| {
        let mut z = 0.9_f64;
        for [px, py, rx, ry, a, h] in bumps.iter().copied() {
            let (s, c) = a.to_radians().sin_cos();
            let (u, w) = ((x - px) * c + (y - py) * s, -(x - px) * s + (y - py) * c);
            let d = (u / rx).powi(2) + (w / ry).powi(2);
            z = z.max(0.9 + (h + 1.1) * (1.0 - d).max(0.0).powf(0.8));
        }
        let on = (z - 2.2).clamp(0.0, 1.0);
        z + on * 0.24 * (2.0 * PI * (x * 0.86 + y * 0.5 + 0.7 * (y * 0.45).sin()) / 2.3).sin()
    };
    let e = G - 0.9; // drifts run out before the edge of the plate
    let n = (2.0 * e / step).round_ties_even() as usize + 1;
    let grid: Vec<f64> = linspace(-e, e, n).collect();
    relief_slab(&grid, &grid, 0.5, |x, y| surface(x, y).min(1.9 + 1.1 * (e - x.abs()).min(e - y.abs())).max(0.7))
}

/// Meager fire: a broken ring of slag, three embers and one low flame under a dented pot on bone legs.
fn hearth(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let mut m = vec![cyl(x, y, z - 0.6, 3.6, 0.9, 28)];
    for k in 0..8 {
        if k == 5 {
            continue;
        }
        let r = rng.uniform(1.1, 1.5);
        let [bx_, by] = polar(x, y, 3.7, 45.0 * k as f64 + rng.uniform(-8.0, 8.0));
        m.push(ball(cfg, bx_, by, z + 0.5, r, [1.1, 1.0, 0.8], 10));
    }
    m.extend([
        rod(v(x - 2.4, y - 0.8, z + 0.6), v(x + 2.0, y + 1.0, z + 0.9), 0.75, 12),
        rod(v(x + 1.6, y - 1.9, z + 0.6), v(x - 1.2, y + 2.0, z + 1.0), 0.7, 12),
    ]);
    m.push(flame(cfg, x, y, z + 0.5, 4.4, 1.3, rng, 4));
    let top = [x, y, z + 11.5];
    for a in [35.0, 155.0, 275.0] {
        m.push(bone(
            cfg,
            {
                let pt = polar(x, y, 4.9, a);
                v(pt[0], pt[1], z + 0.3)
            },
            {
                let pt = polar(x, y, 0.9, a + 180.0);
                v(pt[0], pt[1], z + 12.0)
            },
            0.7,
        ));
    }
    let pr = 2.3;
    let pot = diff(
        &lathe(
            cfg,
            &[[0.0, 0.0], [1.3, 0.0], [pr, 1.2], [pr, 2.9], [pr + 0.35, 3.3], [pr + 0.35, 3.9], [0.0, 3.9]],
            x,
            y,
            z + 5.0,
            28,
        ),
        &[cyl(x, y, z + 7.6, pr - 0.85, 3.0, 24)],
    );
    m.extend([pot, rod(v(x, y, z + 6.5), V3(top), cfg.pick(0.6, 0.75), 12)]);
    union(&m)
}

/// Cracked bowl with two coins in it on a square of rag.
fn begging_bowl(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let mut m = vec![hull_points(&{
        let mut list = Vec::new();
        for [a, b] in [[-3.4, -2.6], [3.0, -3.0], [3.5, 2.4], [-2.9, 2.9]] {
            for q in [-0.4, 0.45] {
                list.push(v(x + a, y + b, z + q));
            }
        }
        list
    })];
    let b = diff(
        &lathe(cfg, &[[0.0, 0.0], [1.2, 0.0], [1.4, 0.5], [2.5, 2.2], [2.6, 2.9], [0.0, 2.9]], x, y, z + 0.3, 32),
        &[lathe(
            cfg,
            &[[0.0, 1.3], [1.0, 1.3], [cfg.pick(1.65, 1.3), 2.3], [cfg.pick(1.8, 1.45), 4.0], [0.0, 4.0]],
            x,
            y,
            z + 0.3,
            28,
        )],
    );
    let b = diff(
        &b,
        &[hull_points(&[
            v(x - 0.1, y - 1.5, z + 1.9),
            v(x - 0.9, y - 4.0, z + 4.4),
            v(x + 0.9, y - 4.0, z + 4.4),
            v(x - 0.9, y - 1.2, z + 4.4),
            v(x + 0.9, y - 1.2, z + 4.4),
        ])],
    );
    m.extend([
        b,
        cyl(x - 0.5, y + 0.3, z + 1.3, 0.85, 0.75, 16),
        cyl(x + 0.55, y - 0.1, z + 1.3, 0.85, 1.1, 16),
        cyl(x + 2.4, y - 2.2, z + 0.2, 0.85, 0.75, 16),
    ]);
    union(&m)
}

/// Bedding along x, foot at z = 0: a heap of ash and rag, a torn blanket with folds, a bundle for a pillow.
fn bed(cfg: &Cfg, l: f64, w: f64, rng: &mut Rng) -> Manifold {
    let mut m = vec![hull_points(&{
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                for [q, z] in [[0.3, -0.5], [0.0, 0.4], [0.9, 1.5]] {
                    list.push(v(sx * (l / 2.0 - q), sy * (w / 2.0 - q), z));
                }
            }
        }
        list
    })];
    for (k, y) in linspace(-w / 2.0 + 1.2, w / 2.0 - 1.2, 5).enumerate() {
        m.push(lay(
            cfg,
            &[
                v(-l * 0.12 + 0.9 * (k as f64 * 2.1).sin(), y, 1.45),
                v(l * 0.18, y + 0.5 * (k as f64 * 3.0).sin(), 1.75),
                v(l / 2.0 - 0.9, y * 0.95, 1.3),
            ],
            cfg.pick(0.6, 0.75),
            10,
        ));
    }
    // turned-down edge
    m.push(bx(-l * 0.17, -l * 0.17 + 1.3, -w / 2.0 + 0.1, w / 2.0 - 0.1, 0.0, 2.2));
    m.extend([
        ball(cfg, -l / 2.0 + 2.0, 0.0, 1.6, 1.7, [0.95, w / 4.4, 0.8], 18),
        bx(-l / 2.0 + 1.7, -l / 2.0 + 2.4, -w / 2.0 + 0.9, w / 2.0 - 0.9, 0.5, 3.1),
    ]);
    for _ in 0..6 {
        let y = rng.uniform(-w / 2.0 + 0.6, w / 2.0 - 0.6);
        m.push(rod(
            v(-l / 2.0 + 0.4, y, 0.7),
            v(-l / 2.0 + rng.uniform(3.4, 5.0), y + rng.uniform(-0.8, 0.8), 1.7),
            cfg.pick(0.4, 0.55),
            8,
        ));
    }
    union(&m)
}

/// Chain dropped on the ground along P.
fn ground_chain(cfg: &Cfg, p: &[[f64; 2]], z: f64, s: f64) -> Manifold {
    union(
        &p.windows(2)
            .map(|w| (w[0], w[1]))
            .map(|(a, b)| iron_chain(cfg, v(a[0], a[1], z), v(b[0], b[1], z), 0.0, Some(s)))
            .collect::<Vec<_>>(),
    )
}

/// Iron cuff lying on the ground, sprung open.
fn cuff(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, r: f64) -> Manifold {
    let t = cfg.pick(0.6, 0.75);
    let m = revolve(&rect(r - t, r + t, -0.3, 1.5), 28);
    let m = &m
        - &hull_points(&[
            v(0.0, 0.0, -2.0),
            v(0.0, 0.0, 3.0),
            v(5.0, -2.6, -2.0),
            v(5.0, -2.6, 3.0),
            v(5.0, 2.6, -2.0),
            v(5.0, 2.6, 3.0),
        ]);
    union(&[m, ball(cfg, -r - 0.5, 0.0, 0.6, 0.95, [1.0, 1.0, 1.0], 12)]).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Lift-off roof for the hut on outline P: frustum with a 45-degree plug in the wall head seat, hollow inside.
fn hut_roof(cfg: &Cfg, p: &[[f64; 2]], rng: &mut Rng, kind: &str, lean: [f64; 2], rise: f64) -> Manifold {
    let inn = grown(p, -TW);
    let bb = section_bounds(&section(p));
    let c = vec![(bb[0] + bb[2]) / 2.0 + lean[0], (bb[1] + bb[3]) / 2.0 + lean[1]];
    let shrink =
        |f: f64| section(&p.iter().copied().map(|[x, y]| [c[0] + (x - c[0]) * f, c[1] + (y - c[1]) * f]).collect::<Vec<_>>());
    let ov = 1.5;
    let (z1, z2) = (WH + ov, WH + ov + 1.3);
    let cl = cfg.pick(0.2, 0.3);
    let f1 = 0.24;
    let zt = z2 + rise;
    let eave = grown(p, ov);
    let m = vec![
        loft(
            &inn.offset(-cl, JoinType::Miter, 2.0, 0),
            WH - SEAT + 0.15,
            &inn.offset(SEAT - cl, JoinType::Miter, 2.0, 0),
            WH + 0.15,
        ),
        extrude(&grown(p, -0.4), WH + 0.02, WH + 0.6),
        loft(&grown(p, 0.0), WH + 0.02, &eave, z1),
        extrude(&eave, z1 - 0.01, z2),
        loft(&grown(p, ov - 0.7), z2 - 0.01, &shrink(f1), zt),
    ];
    // cladding, side by side
    let lo = grown(p, ov - 0.7).to_polygons()[0].clone();
    let hi = p.iter().copied().map(|[x, y]| [c[0] + (x - c[0]) * f1, c[1] + (y - c[1]) * f1]).collect::<Vec<_>>();
    let p0 = p[0];
    let k0 = (0..lo.len()).min_by(|&a, &b| len2(sub2(lo[a], p0)).total_cmp(&len2(sub2(lo[b], p0)))).unwrap();
    let lo = [lo[k0..].to_vec(), lo[..k0].to_vec()].concat();
    let (mut clad, mut ribs) = (Vec::new(), Vec::new());
    for i in 0..p.len() {
        let j = (i + 1) % p.len();
        let (a, b, d_, e) =
            (v(lo[i][0], lo[i][1], z2), v(lo[j][0], lo[j][1], z2), v(hi[j][0], hi[j][1], zt), v(hi[i][0], hi[i][1], zt));
        let big_x = (b - a) / (b - a).len();
        let n = big_x.cross((d_ + e) / 2.0 - (a + b) / 2.0);
        let n = n / n.len();
        let v_ = n.cross(big_x);
        let o = (a + b) / 2.0;
        let quad = section(&ccw(&[a, b, d_, e].into_iter().map(|q| [(q - o).dot(big_x), (q - o).dot(v_)]).collect::<Vec<_>>()));
        let [x0, y0, x1, y1] = section_bounds(&quad);
        let mut t: Manifold;
        if kind == "scrap" {
            t = &scrap_field(cfg, x0, x1, y0, y1, rng, 6.4, 6.0)
                ^ &extrude(&quad.offset(0.2, JoinType::Miter, 2.0, 0), -1.0, 4.0);
        } else {
            t = pave(cfg, &quad, 0.1, rng, 5.2, 0.9);
            for _ in 0..(quad.area() / 45.0) as i64 {
                let (x, y) = (rng.uniform(x0, x1), rng.uniform(y0, y1));
                t = &t + &(&ball(cfg, x, y, 0.4, rng.uniform(1.0, 1.8), [1.2, 1.0, 0.7], 14) ^ &extrude(&quad, -1.0, 4.0));
            }
        }
        clad.push(place(&t, M3([big_x, v_, n]), o));
        let n2 = v(lo[i][0] - c[0], lo[i][1] - c[1], 0.0);
        let n2 = n2 / n2.len();
        let (big_a, big_e) = (a, e);
        // ribs of a great beast up the hips, tips past the smoke hole
        if kind == "scrap" {
            ribs.push(horn(
                cfg,
                &[
                    big_a - n2 * 0.6 + V3([0.0, 0.0, 0.2]),
                    big_a + (big_e - big_a) * 0.33 + n2 * 1.0 + V3([0.0, 0.0, 0.8]),
                    big_a + (big_e - big_a) * 0.7 + n2 * 0.9 + V3([0.0, 0.0, 0.6]),
                    big_e + n2 * 0.6 + V3([0.0, 0.0, 1.0]),
                    big_e + n2 * 0.9 + V3([0.0, 0.0, 5.0]),
                    big_e - n2 * 1.0 + V3([0.0, 0.0, 8.4]),
                ],
                1.5,
                cfg.pick(0.5, 0.6),
                0,
                14,
                1.0,
            ));
        } else {
            ribs.push(bone(cfg, big_a - n2 * 1.3 + V3([0.0, 0.0, 2.2]), big_e + n2 * 0.2 + V3([0.0, 0.0, 0.6]), 1.15));
        }
    }
    // smoke hole with a wisp caught in it
    if kind == "scrap" {
        ribs.push(diff(
            &extrude(&shrink(f1).offset(0.6, JoinType::Round, 2.0, 0), zt - 1.5, zt + 1.4),
            &[extrude(&shrink(f1).offset(-1.2, JoinType::Round, 2.0, 0), zt - 0.4, zt + 3.0)],
        ));
        ribs.push(lay(
            cfg,
            &[
                v(c[0], c[1], zt - 1.0),
                v(c[0] + 1.0, c[1], zt + 2.4),
                v(c[0] - 0.8, c[1] + 0.6, zt + 5.2),
                v(c[0] + 0.4, c[1] - 0.4, zt + 7.8),
            ],
            cfg.pick(1.0, 1.1),
            14,
        ));
    } else {
        ribs.extend([
            extrude(&shrink(f1).offset(0.9, JoinType::Round, 2.0, 0), zt - 1.0, zt + 1.2),
            horned_skull(cfg, c[0], c[1] - 0.4, zt + 0.9, 3.0, 0.0, true),
        ]);
    }
    let m = union(&[m, clad, ribs].concat());
    let lim = &hull(&[extrude(&grown(p, 0.0), WH, WH + 0.01), extrude(&grown(p, 5.0), WH + 5.0, zt + 30.0)])
        + &extrude(&grown(p, 0.0), WH - 3.0, WH + 0.01);
    // hollow: from the plug up to a small roof top, everywhere steeper than 45 degrees
    let hol = loft(&inn.offset(-cl - 1.35, JoinType::Miter, 2.0, 0), WH - SEAT + 0.14, &shrink(0.1), zt - 3.6);
    &diff(&(&m ^ &lim), &[hol]) ^ &bx(-G + 0.05, G - 0.05, -G + 0.05, G - 0.05, 0.0, 200.0)
}

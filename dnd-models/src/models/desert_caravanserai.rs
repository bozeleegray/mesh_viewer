//! Caravanserai (4x4). Pieces: base (walls, corner towers, gate with pishtaq, rooms, courtyard with
//! well) and four removable roof sections (front, back, left, right).
use crate::geom::{modulo, v};
use crate::kits::desert::{arch, dome, hatch, lattice, lip, lip_gap, parapet, rbox, spout, vigas, FR, PT};
use crate::kits::forest::sack;
use crate::kits::mountain::face_xf;
use crate::kits::village::{arange, bx, cone, cyl, cyl_x, cyl_y, diff, jar, make_room, minmax, rod, sphere, union, Opening, T};
use crate::kits::village_masonry::brick_patches;
use crate::kits::village_terrain::sand_plate;
use crate::kits::village_walls::{opening_cut, opening_dress, pointed_shape};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const FX_C: f64 = 50.75;
/// corner tower center offset, base and top radius
const TOW: [f64; 3] = [45.5, 5.2, 4.8];
/// outer wall half-size and thickness
const CO: f64 = 47.0;
/// sand plate top
const PH: f64 = 2.0;
/// courtyard half-size and court wall thickness
const KI: f64 = 24.0;
const ZW_C: f64 = 40.0;
/// rounded wall-corner radius
const RC: f64 = 1.5;
/// 44.0 outer wall inner face
const CI: f64 = 44.0;
/// 27.2
const KO: f64 = 27.2;
/// half-width of the gate passage / back iwan
const GW: f64 = 12.6;
/// outer wall half-size and thickness
const CT: f64 = 3.0;
/// courtyard half-size and court wall thickness
const KT: f64 = 3.2;
/// parapet height above the slab
const PAR: f64 = 3.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(277);
    let mut out = vec![("base", carav_base(cfg, &mut rng))];
    out.extend(carav_roofs(cfg));
    let mut pieces = out;
    make_room(&mut pieces, "roof_front", "base", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn well(cfg: &Cfg) -> Manifold {
    let sg = cfg.seg(64);
    let curb = &cyl(0.0, 0.0, PH - 0.2, 5.6, 6.0, sg) - &cyl(0.0, 0.0, PH + 1.0, 3.9, 8.0, sg);
    let mut stones: Vec<Manifold> = Vec::new();
    for k in 0..16 {
        let a = 360.0 * k as f64 / 16.0;
        stones.push(
            bx(3.95, 5.9, -0.95, 0.95, PH + 0.6 + modulo(k as f64, 2.0) * 2.4, PH + 2.8 + modulo(k as f64, 2.0) * 2.4).rotate(
                0.0,
                0.0,
                a + modulo(k as f64, 2.0) * 11.25,
            ),
        );
    }
    let rim = &cyl(0.0, 0.0, PH + 5.6, 6.0, 1.0, sg) - &cyl(0.0, 0.0, PH + 5.0, 3.6, 3.0, sg);
    let water = cyl(0.0, 0.0, PH + 0.9, 3.95, 0.3, sg);
    let posts = [-4.8, 4.8].into_iter().map(|x| bx(x - 0.9, x + 0.9, -0.9, 0.9, PH + 6.0, PH + 21.0)).collect::<Vec<_>>();
    let beam = bx(-6.2, 6.2, -1.0, 1.0, PH + 20.0, PH + 22.0);
    let wheel = cyl_y(0.0, PH + 18.0, 1.8, -0.6, 0.6, cfg.seg(32));
    let hang = bx(-0.4, 0.4, -0.6, 0.6, PH + 18.0, PH + 20.1);
    let rope = rod(v(1.8, 0.0, PH + 18.0), v(4.7, 0.0, PH + 9.6), cfg.r_haft(0.45), cfg.seg(12));
    let bucket = &cone(4.7, 0.0, PH + 6.5, 1.5, 1.7, 2.6, cfg.seg(24)) - &cyl(4.7, 0.0, PH + 7.3, 1.1, 3.0, cfg.seg(24));
    let bail = &rod(v(3.3, 0.0, PH + 9.0), v(4.7, 0.0, PH + 9.8), cfg.r_haft(0.4), cfg.seg(12))
        + &rod(v(6.1, 0.0, PH + 9.0), v(4.7, 0.0, PH + 9.8), cfg.r_haft(0.4), cfg.seg(12));
    union(&[vec![curb], stones, vec![rim, water], posts, vec![beam, wheel, hang, rope, bucket, bail]].concat())
}

fn court(cfg: &Cfg, rng: &mut Rng) -> (Manifold, Vec<Manifold>) {
    let mut g = vec![well(cfg)];
    // paving ring round the well and a path to the gate
    let pav = &cyl(0.0, 0.0, PH - 0.2, 10.5, 0.6, cfg.seg(64)) + &bx(-5.0, 5.0, -KI - 0.5, -8.0, PH - 0.2, PH + 0.4);
    let mut joints = arange(-KI + 3.0, -8.0, 3.6)
        .into_iter()
        .map(|y| bx(-12.0, 12.0, y - 0.2, y + 0.2, PH + 0.1, PH + 1.0))
        .collect::<Vec<_>>();
    for a in (0..180).step_by(30) {
        joints.push(
            &bx(-0.2, 0.2, -12.0, 12.0, PH + 0.1, PH + 1.0).rotate(0.0, 0.0, a as f64)
                ^ &(&cyl(0.0, 0.0, 0.0, 10.6, 5.0, cfg.seg(48)) - &cyl(0.0, 0.0, 0.0, 6.0, 5.0, cfg.seg(48))),
        );
    }
    joints.push(&cyl(0.0, 0.0, PH + 0.1, 8.4, 1.0, cfg.seg(64)) - &cyl(0.0, 0.0, PH, 8.0, 2.0, cfg.seg(64)));
    g.push(diff(&pav, &joints));
    // water trough, hitching rail, bales and sacks
    let tr = &bx(11.0, 14.6, -9.0, 3.0, PH - 0.2, PH + 3.6) - &bx(11.9, 13.7, -8.1, 2.1, PH + 1.0, PH + 5.0);
    g.push(tr);
    // water in the trough
    g.push(bx(11.9, 13.7, -8.1, 2.1, PH + 1.0, PH + 2.6));
    for y in [-18.0, -12.0] {
        g.push(cyl(-16.0, y, PH - 0.2, 0.9, 9.2, cfg.seg(20)));
    }
    g.push(rod(v(-16.0, -18.6, PH + 8.6), v(-16.0, -11.4, PH + 8.6), 0.8, cfg.seg(16)));
    for [x, y] in [[-18.0, 14.0], [-13.5, 15.2], [-16.0, 18.4]] {
        g.push(sack(cfg, x, y, PH - 0.1));
    }
    g.push(bx(14.0, 20.0, 14.0, 20.0, PH - 0.1, PH + 4.0));
    g.push(bx(15.0, 19.0, 15.0, 19.0, PH + 3.9, PH + 6.5));
    g.extend([jar(cfg, 19.0, 9.0, PH - 0.1, 1.8, 5.5, true), jar(cfg, 16.4, 10.0, PH - 0.1, 1.5, 4.2, false)]);
    // packed earth: shallow random cracks
    let mut cr: Vec<Manifold> = Vec::new();
    for _ in 0..26 {
        let (x, y) = (rng.uniform(-KI + 2.0, KI - 2.0), rng.uniform(-KI + 2.0, KI - 2.0));
        if x.hypot(y) < 12.0
            || x.abs() < 6.0 && y < -6.0
            || (10.0 < x && x < 21.0) && (-10.0 < y && y < 21.0)
            || x < -11.0 && y.abs() > 9.0
        {
            continue;
        }
        let l = rng.uniform(2.5, 5.0);
        cr.push(
            bx(-l / 2.0, l / 2.0, -0.17, 0.17, PH - 0.3, PH + 1.0).rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(x, y, 0.0),
        );
    }
    (union(&g), cr)
}

fn tower(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let [_, r0, r1] = TOW;
    let sg = cfg.seg(64);
    let zt = 48.0;
    let t = cone(x, y, PH - 0.3, r0, r1, zt - PH + 0.3, sg);
    let bands = [20.0, ZW_C - 1.0]
        .into_iter()
        .map(|z| cyl(x, y, z, r0 - (r0 - r1) * (z - PH) / (zt - PH) + 0.25, 1.0, sg))
        .collect::<Vec<_>>();
    let para = cyl(x, y, zt - 0.1, r1 + 0.2, 3.4, sg);
    let notches = (0..360)
        .step_by(45)
        .map(|a| bx(-0.9, 0.9, 0.0, r1 + 2.0, zt + 2.0, zt + 4.0).rotate(0.0, 0.0, a as f64).translate(x, y, 0.0))
        .collect::<Vec<_>>();
    let top = cyl(x, y, zt + 1.4, r1 - 1.0, 3.0, sg);
    let slits = [[y.atan2(x).to_degrees() - 90.0 + 45.0, 28.0], [y.atan2(x).to_degrees() - 90.0 - 45.0, 12.0]]
        .into_iter()
        .map(|[a, z]| bx(-0.5, 0.5, r1 - 1.0, r1 + 2.0, z, z + 4.0).rotate(0.0, 0.0, a).translate(x, y, 0.0))
        .collect::<Vec<_>>();
    diff(&union(&[vec![t, para], bands].concat()), &[notches, vec![top], slits].concat())
}

fn carav_walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let bo = [-CO, CO, -CO, CO];
    let outer = &rbox(cfg, -CO, CO, -CO, CO, PH - 0.3, ZW_C, RC) - &bx(-CI, CI, -CI, CI, PH - 0.1, ZW_C + 1.0);
    let court = &bx(-KO, KO, -KO, KO, PH - 0.3, ZW_C) - &bx(-KI, KI, -KI, KI, PH - 1.0, ZW_C + 1.0);
    let mut walls = vec![outer, court];
    // corner partitions (continuing the court wall lines out to the outer wall on the left and right)
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let [x0, x1] = minmax(sx * KO, sx * (CI + 0.5));
            let [y0, y1] = minmax(sy * KI, sy * KO);
            walls.push(bx(x0, x1, y0, y1, PH - 0.3, ZW_C));
        }
    }
    // gate passage and iwan side walls; side-room partitions
    for sy in [-1.0, 1.0] {
        for sx in [-1.0, 1.0] {
            let [x0, x1] = minmax(sx * GW, sx * (GW + T));
            let [y0, y1] = minmax(sy * (KO - 0.5), sy * (CI + 0.5));
            walls.push(bx(x0, x1, y0, y1, PH - 0.3, ZW_C));
        }
        for sx in [-1.0, 1.0] {
            for yy in [-8.0, 8.0] {
                let [x0, x1] = minmax(sx * (KO - 0.5), sx * (CI + 0.5));
                walls.push(bx(x0, x1, yy - T / 2.0, yy + T / 2.0, PH - 0.3, ZW_C));
            }
        }
    }
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    // grand gate: arch through the outer wall, pishtaq in front of it
    let ga = arch(0.0, PH, 24.0, 34.0);
    cuts.push(face_xf(&opening_cut(cfg, &ga, CT), "front", bo[0], bo[1], bo[2], bo[3]));
    let pish = bx(-17.0, 17.0, -49.4, -CO + 0.3, PH - 0.3, 56.0);
    let pcut = pointed_shape(cfg, 0.0, PH, 24.0, 34.0, -49.4 - 1.0, -CO + 2.0, 0.0, None);
    let recess = bx(-14.6, 14.6, -49.4 - 1.0, -48.4, PH, 52.0);
    let merl = arange(-14.0, 14.1, 4.0)
        .into_iter()
        .map(|x| bx(x - 1.2, x + 1.2, -49.4 - 1.0, -CO + 1.0, 54.6, 57.0))
        .collect::<Vec<_>>();
    let pish = diff(&pish, &[vec![pcut, recess], merl].concat());
    let band = bx(-13.0, 13.0, -48.9, -48.3, PH + 41.0, PH + 43.0);
    let band = diff(
        &band,
        &arange(-12.0, 12.1, 1.5)
            .into_iter()
            .map(|u_| bx(u_ - 0.3, u_ + 0.3, -50.0, -48.6, PH + 41.4, PH + 42.6))
            .collect::<Vec<_>>(),
    );
    let frame = &pointed_shape(cfg, 0.0, PH, 24.0, 34.0, -48.9, -48.3, 1.6, None)
        - &pointed_shape(cfg, 0.0, PH - 1.0, 24.0, 35.0, -50.0, -47.0, 0.0, None);
    let frame = &frame ^ &bx(-14.6, 14.6, -50.0, -47.0, PH, 52.0);
    adds.extend([pish, band, frame]);
    // flanking engaged columns
    for x in [-15.8, 15.8] {
        adds.push(cyl(x, -48.6, PH - 0.3, 1.2, 54.0, cfg.seg(24)));
        adds.push(sphere(1.6, cfg.seg(24)).translate(x, -48.6, 54.0));
    }
    // gate passage: court-side arch; doors into the guard rooms; iwan arch on the back side
    cuts.push(pointed_shape(cfg, 0.0, PH, 22.0, 32.0, -KO - 1.0, -KI + 1.0, 0.0, None));
    adds.push(
        &pointed_shape(cfg, 0.0, PH, 22.0, 32.0, -KI - 0.3, -KI + 0.6, 1.4, None)
            - &pointed_shape(cfg, 0.0, PH - 1.0, 22.0, 33.0, -KI - 1.0, -KI + 1.0, 0.0, None),
    );
    cuts.push(pointed_shape(cfg, 0.0, PH, 22.0, 34.0, KI - 1.0, KO + 1.0, 0.0, None));
    adds.push(
        &pointed_shape(cfg, 0.0, PH, 22.0, 34.0, KI - 0.6, KI + 0.3, 1.4, None)
            - &pointed_shape(cfg, 0.0, PH - 1.0, 22.0, 35.0, KI - 1.0, KI + 1.0, 0.0, None),
    );
    for sy in [-1.0, 1.0] {
        // pointed doorway (9 x 30 mm) from the passage / iwan into each side room
        for sx in [-1.0, 1.0] {
            let yc = sy * (KO + CI) / 2.0;
            let [xa, xb] = minmax(sx * (GW - 1.0), sx * (GW + T + 1.0));
            cuts.push(
                &bx(xa, xb, yc - 4.5, yc + 4.5, PH, PH + 30.0 - 9.0 * 3.0_f64.sqrt() / 2.0)
                    + &(&(&cyl_x(yc - 4.5, PH + 30.0 - 9.0 * 3.0_f64.sqrt() / 2.0, 9.0, xa, xb, cfg.seg(48))
                        ^ &cyl_x(yc + 4.5, PH + 30.0 - 9.0 * 3.0_f64.sqrt() / 2.0, 9.0, xa, xb, cfg.seg(48)))
                        ^ &bx(xa, xb, yc - 4.5, yc + 4.5, PH, PH + 31.0)),
            );
        }
    }
    // court-side arches for the rooms on the left and right; blind niches on the front and back runs
    for (sx, face) in [(-1.0, "right"), (1.0, "left")] {
        let wb = if sx < 0.0 { [-KO, -KI, -KI, KI] } else { [KI, KO, -KI, KI] };
        let ops = [-16.6, 0.0, 16.6].into_iter().map(|u_| arch(u_, PH, 10.0, 30.0)).collect::<Vec<_>>();
        for o in &ops {
            cuts.push(face_xf(&opening_cut(cfg, o, KT), face, wb[0], wb[1], wb[2], wb[3]));
            adds.push(face_xf(&opening_dress(cfg, o, "adobe", KT), face, wb[0], wb[1], wb[2], wb[3]));
        }
    }
    for (sy, face) in [(-1.0, "back"), (1.0, "front")] {
        let wb = if sy < 0.0 { [-KI, KI, -KO, -KI] } else { [-KI, KI, KI, KO] };
        for u_ in [-19.0, 19.0] {
            let n = pointed_shape(cfg, u_, PH + 4.0, 6.0, 24.0, -1.0, 0.8, 0.0, None);
            let ring = &pointed_shape(cfg, u_, PH + 4.0, 6.0, 24.0, -0.5, 0.3, 1.0, None)
                - &pointed_shape(cfg, u_, PH + 3.0, 6.0, 25.0, -1.0, 1.0, 0.0, None);
            cuts.push(face_xf(&n, face, wb[0], wb[1], wb[2], wb[3]));
            adds.push(face_xf(&ring, face, wb[0], wb[1], wb[2], wb[3]));
        }
    }
    // outer faces: brick patches, vigas, arrow slits, lattice windows on the back
    for face in ["front", "right", "back", "left"] {
        let l = 2.0 * CO;
        let us = arange(-35.0, 35.1, 7.0)
            .into_iter()
            .filter(|&u_| !(face == "front" && u_.abs() < 19.5))
            .map(|u_| u_)
            .collect::<Vec<_>>();
        adds.push(face_xf(&vigas(cfg, &us, ZW_C - 2.5, 2.5, CT, 1.0), face, bo[0], bo[1], bo[2], bo[3]));
        let mut sl = [-28.0, -14.0, 14.0, 28.0]
            .into_iter()
            .filter(|&u_| !(face == "front" && f64::abs(u_) < 19.5))
            .map(|u_| u_)
            .collect::<Vec<_>>();
        // the +-14 splays cut the iwan side-wall ends (x 12.6-15.0) to slivers (#507)
        if face == "back" && cfg.fdm {
            sl = sl.iter().copied().map(|u_| if f64::abs(u_) == 14.0 { 18.0_f64.copysign(u_) } else { u_ }).collect::<Vec<_>>();
        }
        for u_ in sl.iter().copied() {
            cuts.push(face_xf(
                &opening_cut(cfg, &Opening { kind: "slit", u: u_, z0: PH + 18.0, w: 1.4, h: 9.0, ..Opening::default() }, CT),
                face,
                bo[0],
                bo[1],
                bo[2],
                bo[3],
            ));
        }
        let mut avoid = [
            sl.iter().copied().map(|u_| [u_ - 3.0, u_ + 3.0, PH + 15.0, PH + 29.0]).collect::<Vec<_>>(),
            if face == "front" { vec![[-20.0, 20.0, 0.0, 60.0]] } else { Vec::new() },
        ]
        .concat();
        if face == "back" {
            for u_ in [-6.0, 6.0] {
                let [c, a] = lattice(cfg, u_, PH + 22.0, 5.0, 7.0, CT);
                cuts.push(face_xf(&c, face, bo[0], bo[1], bo[2], bo[3]));
                adds.push(face_xf(&a, face, bo[0], bo[1], bo[2], bo[3]));
            }
            avoid.push([-10.0, 10.0, PH + 18.0, PH + 32.0]);
        }
        adds.push(face_xf(&brick_patches(cfg, l - 16.0, PH + 2.0, ZW_C - 5.0, rng, 5, &avoid), face, bo[0], bo[1], bo[2], bo[3]));
    }
    let body = diff(&union(&walls), &cuts);
    let towers = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(tower(cfg, sx * TOW[0], sy * TOW[0]));
            }
        }
        list
    };
    union(&[vec![body], adds, towers].concat())
}

/// Room furnishings: bedrolls and saddle bags in the side rooms, stores in the guard rooms.
fn rooms(cfg: &Cfg) -> Manifold {
    let mut g: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        let x = sx * (KO + CI) / 2.0;
        for yc in [-16.6, 0.0, 16.6] {
            g.push(cyl_y(x + sx * 4.0, PH + 1.3, 1.4, yc - 4.0, yc + 4.0, cfg.seg(24)));
            g.push(cyl_y(x + sx * 1.0, PH + 1.3, 1.4, yc - 4.0, yc + 4.0, cfg.seg(24)));
            g.push(sack(cfg, x - sx * 3.5, yc + 4.0, PH - 0.1));
        }
    }
    for sy in [-1.0, 1.0] {
        for sx in [-1.0, 1.0] {
            let yc = sy * (KO + CI) / 2.0;
            g.push(bx(sx * 30.0 - 3.0, sx * 30.0 + 3.0, yc - 3.0, yc + 3.0, PH - 0.1, PH + 6.0));
            g.extend([
                jar(cfg, sx * 22.0, yc + 3.5, PH - 0.1, 1.8, 5.5, false),
                jar(cfg, sx * 25.0, yc + 4.0, PH - 0.1, 1.5, 4.5, true),
                sack(cfg, sx * 36.0, yc - 3.0, PH - 0.1),
                sack(cfg, sx * 38.0, yc + 2.0, PH - 0.1),
            ]);
        }
    }
    // gate leaves folded back against the passage walls
    for sx in [-1.0, 1.0] {
        let [x0, x1] = minmax(sx * (GW - 1.2), sx * GW);
        let leaf = bx(x0, x1, -CI + 0.6, -CI + 12.6, PH, PH + 32.0);
        let gr = arange(-CI + 2.6, -CI + 12.0, 2.6)
            .into_iter()
            .map(|y| {
                bx(
                    if sx > 0.0 { x0 - 1.0 } else { x1 - 0.3 },
                    if sx > 0.0 { x0 + 0.3 } else { x1 + 1.0 },
                    y - 0.17,
                    y + 0.17,
                    PH - 1.0,
                    PH + 33.0,
                )
            })
            .collect::<Vec<_>>();
        let studs = {
            let mut list = Vec::new();
            for y in [-CI + 3.9, -CI + 9.1] {
                for z in arange(PH + 5.0, PH + 30.0, 6.0) {
                    list.push(sphere(0.55, cfg.seg(12)).translate(if sx > 0.0 { x0 } else { x1 }, y, z));
                }
            }
            list
        };
        g.push(union(&[vec![diff(&leaf, &gr)], studs].concat()));
    }
    union(&g)
}

fn carav_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let plate = sand_plate(
        cfg,
        -FX_C,
        FX_C,
        -FX_C,
        FX_C,
        rng,
        &{
            let mut list = Vec::new();
            for sx in [-1.0, 1.0] {
                for sy in [-1.0, 1.0] {
                    list.push([sx * TOW[0], sy * TOW[0], TOW[1] + 1.0]);
                }
            }
            list
        },
        &[
            [-FX_C + 1.1, FX_C - 1.1, -FX_C + 1.1, -CO - 2.8],
            [-FX_C + 1.1, FX_C - 1.1, CO + 0.4, FX_C - 1.1],
            [-FX_C + 1.1, -CO - 0.4, -CO, CO],
            [CO + 0.4, FX_C - 1.1, -CO, CO],
        ],
        2.4,
    );
    let (court_, cracks) = court(cfg, rng);
    let walls = carav_walls(cfg, rng);
    let lips = vec![
        lip(cfg, -CI, CI, -CI, -KO, ZW_C, 0.0),
        lip(cfg, -CI, CI, KO, CI, ZW_C, 0.0),
        &lip(cfg, -CI, -KO, -KI - 5.0, KI + 5.0, ZW_C, 0.0) ^ &bx(-CO, 0.0, -KI, KI, 0.0, 99.0),
        &lip(cfg, KO, CI, -KI - 5.0, KI + 5.0, ZW_C, 0.0) ^ &bx(0.0, CO, -KI, KI, 0.0, 99.0),
    ];
    let base = union(
        &[vec![diff(&plate, &cracks.iter().map(|c| c.clone()).collect::<Vec<_>>()), walls, court_, rooms(cfg)], lips].concat(),
    );
    &base ^ &bx(-FX_C, FX_C, -FX_C, FX_C, -1.0, 200.0)
}

fn carav_roofs(cfg: &Cfg) -> Vec<(&'static str, Manifold)> {
    let zt = ZW_C + FR;
    // the front and back lids cover the corner partitions; the side lids stop at their inner faces
    let split = KI;
    let towers = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(cyl(sx * TOW[0], sy * TOW[0], ZW_C - 2.0, TOW[1] + 0.45, 20.0, cfg.seg(64)));
            }
        }
        list
    };
    let mut out = vec![];
    let specs = vec![
        ("roof_front", [-CO, CO, -CO, -split], [-CI, CI, -CI, -KO], vec!["front", "left", "right"]),
        ("roof_back", [-CO, CO, split, CO], [-CI, CI, KO, CI], vec!["back", "left", "right"]),
        ("roof_left", [-CO, -split, -split, split], [-CI, -KO, -KI - 5.0, KI + 5.0], vec!["left"]),
        ("roof_right", [split, CO, -split, split], [KO, CI, -KI - 5.0, KI + 5.0], vec!["right"]),
    ];
    for &(name, rect, inner, ref faces) in &specs {
        let [x0, x1, y0, y1] = rect;
        // side lids: the groove runs out through both ends (open-ended lip bars on the base)
        let slab = &bx(x0, x1, y0, y1, ZW_C, zt) - &lip(cfg, inner[0], inner[1], inner[2], inner[3], ZW_C, lip_gap(cfg));
        // round only the outer corners
        let slab = &slab ^ &rbox(cfg, -CO, CO, -CO, CO, ZW_C - 1.0, zt + 1.0, RC);
        let par = &parapet(cfg, -CO, CO, -CO, CO, zt, faces, PAR, RC) ^ &bx(x0, x1, y0, y1, ZW_C, 80.0);
        // low curb along the court edge
        let mut curb: Vec<Manifold> = Vec::new();
        if name == "roof_front" {
            curb.push(bx(-KI, KI, -KI - PT, -KI, zt - 0.1, zt + 1.6));
        } else if name == "roof_back" {
            curb.push(bx(-KI, KI, KI, KI + PT, zt - 0.1, zt + 1.6));
        } else if name == "roof_left" {
            curb.push(bx(-KI - PT, -KI, -split, split, zt - 0.1, zt + 1.6));
        } else {
            curb.push(bx(KI, KI + PT, -split, split, zt - 0.1, zt + 1.6));
        }
        let mut parts = [vec![slab, par], curb].concat();
        if name == "roof_front" {
            parts.push(dome(cfg, 0.0, -(KO + CI) / 2.0, zt - 0.1, 6.5, 1.6));
            // guards' post on the gate roof: water jars and a bedroll by the parapet
            parts.extend([
                jar(cfg, -30.0, -40.0, zt - 0.1, 1.8, 5.0, true),
                jar(cfg, -26.5, -41.0, zt - 0.1, 1.5, 4.2, false),
                cyl_x(-40.0, zt + 1.3, 1.4, 26.0, 34.0, cfg.seg(24)),
                sack(cfg, 37.0, -34.0, zt - 0.1),
            ]);
            for x in [-20.0, 20.0] {
                parts.push(spout(cfg, x, -KI - 0.4, zt + 0.3, 90.0, 2.6));
            }
        } else if name == "roof_back" {
            parts.push(dome(cfg, 0.0, (KO + CI) / 2.0, zt - 0.1, 7.5, 1.6));
            for sx in [-1.0, 1.0] {
                parts.push(dome(cfg, sx * 30.0, (KO + CI) / 2.0, zt - 0.1, 3.6, 1.6));
            }
            for x in [-20.0, 20.0] {
                parts.push(spout(cfg, x, KI + 0.4, zt + 0.3, -90.0, 2.6));
            }
        } else if name == "roof_left" {
            parts.push(hatch(cfg, -38.5, 12.0, zt, 5.0, 5.0));
            // bedroll, water jars and fodder sacks stored on the roof
            parts.push(cyl_y(-36.0, zt + 1.3, 1.4, -16.0, -8.0, cfg.seg(24)));
            parts.extend([
                jar(cfg, -32.0, -2.0, zt - 0.1, 1.8, 5.0, true),
                jar(cfg, -35.0, -1.0, zt - 0.1, 1.5, 4.2, false),
                sack(cfg, -40.0, 0.0, zt - 0.1),
                sack(cfg, -38.5, 3.6, zt - 0.1),
            ]);
            parts.push(spout(cfg, -KI - 0.4, -8.0, zt + 0.3, 0.0, 2.6));
        } else {
            parts.push(spout(cfg, KI + 0.4, 8.0, zt + 0.3, 180.0, 2.6));
            // awning of palm fronds over a roof sleeping place
            for y in [-14.0, -4.0] {
                for x in [31.0, 40.0] {
                    parts.push(cyl(x, y, zt - 0.1, 0.8, 10.0, cfg.seg(16)));
                }
            }
            parts.push(bx(30.0, 41.0, -15.0, -3.0, zt + 9.8, zt + 11.0));
            parts.push(diff(
                &bx(30.0, 41.0, -15.0, -3.0, zt + 10.9, zt + 11.5),
                &arange(31.0, 40.5, 1.4)
                    .into_iter()
                    .map(|x| bx(x - 0.2, x + 0.2, -16.0, -2.0, zt + 11.1, zt + 12.0))
                    .collect::<Vec<_>>(),
            ));
            parts.push(cyl_y(35.5, zt + 1.3, 1.4, -13.0, -6.0, cfg.seg(24)));
            parts.extend([
                jar(cfg, 36.0, 6.0, zt - 0.1, 1.8, 5.0, true),
                sack(cfg, 39.5, 12.0, zt - 0.1),
                sack(cfg, 33.5, 14.0, zt - 0.1),
            ]);
        }
        let r = diff(&union(&parts), &towers);
        out.push((name, r));
    }
    out
}

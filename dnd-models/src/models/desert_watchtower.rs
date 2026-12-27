//!
use crate::geom::{v, V3};
use crate::kits::desert::{batter_xf, corners, frustum_rr, lip, lip_gap, pebbles, rbox, vigas};
use crate::kits::village::{at, bx, cyl, cyl_y, diff, hull, rod, section, sphere, union, Opening, T};
use crate::kits::village_masonry::brick_patches;
use crate::kits::village_props::ladder;
use crate::kits::village_terrain::sand_plate;
use crate::kits::village_walls::{opening_cut, opening_dress};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const HALF: f64 = 12.7;
/// outer half-size at the plate and at the wall top
const WT_HB: f64 = 10.2;
/// sand plate top
const PH: f64 = 2.0;
/// outer half-size at the plate and at the wall top
const WT_HT: f64 = 8.2;
/// corner radius at the plate and at the wall top
const WT_RB: f64 = 1.6;
/// corner radius at the plate and at the wall top
const WT_RT: f64 = 1.0;
/// wall top
const WT_ZT: f64 = 58.0;
const WT_K: f64 = 0.035714285714;
/// floor slab above the plate
const FL: f64 = 1.6;
/// ladder axis distance in front of the face
const WT_LAD: f64 = 1.5;
/// deck top
const WT_ZD: f64 = 64.0;
/// ladder width between rail axes
const WT_LW: f64 = 5.2;
/// 45-degree corbel height
const WT_CB: f64 = 4.4;
/// platform half-size
const WT_HP: f64 = 12.6;
/// clear circle for a 25 mm base
const WT_RIN: f64 = 12.6;
/// ladder well, open to the front edge
const WT_HOLE: [f64; 4] = [-3.9, 3.9, -13.0, -8.3];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(292);
    Ok(Built { pieces: vec![("base", wt_base(cfg, &mut rng)), ("platform", wt_top(cfg))], info: Vec::new() })
}

fn wt_h(z: f64) -> f64 {
    WT_HB - WT_K * (z - PH)
}

fn wt_xf(m: &Manifold, turn: f64) -> Manifold {
    batter_xf(m, WT_HB, WT_K, PH, turn)
}

fn wt_faces(cfg: &Cfg, rng: &mut Rng) -> [Vec<Manifold>; 2] {
    let (mut adds, mut cuts) = (Vec::new(), Vec::new());
    let pl = cfg.pick(1.0, 1.3);
    for turn in [0.0, 90.0, 180.0, 270.0] {
        let (mut a, mut c) = (Vec::new(), Vec::new());
        let mut avoid: Vec<[f64; 4]> = Vec::new();
        let us_v: Vec<f64>;
        if turn == 0.0 {
            avoid.push([-4.5, 4.5, 0.0, 99.0]);
            us_v = vec![-4.6, 4.6];
        } else {
            us_v = vec![-4.6, 0.0, 4.6];
        }
        let zs: f64;
        if turn == 180.0 {
            let o = Opening { kind: "pointed_door", u: 0.0, z0: PH + FL, w: 9.0, h: 30.0, ..Opening::default() };
            c.push(opening_cut(cfg, &o, T));
            a.extend([opening_dress(cfg, &o, "adobe", T), bx(-5.6, 5.6, -1.6, 0.5, PH - 0.1, PH + FL)]);
            avoid.push([-6.5, 6.5, 0.0, PH + FL + 33.0]);
            zs = 46.0;
        } else {
            zs = if [90.0, 270.0].contains(&turn) { 34.0 } else { 0.0 };
        }
        if zs > 0.0 {
            let o = Opening { kind: "slit", u: 0.0, z0: zs, w: cfg.pick(1.4, 1.6), h: 7.0, ..Opening::default() };
            c.push(opening_cut(cfg, &o, T));
            a.push(bx(-1.8, 1.8, -1.0, 0.5, zs - 1.0, zs));
            avoid.push([-2.5, 2.5, zs - 2.5, zs + 9.0]);
        }
        a.push(brick_patches(cfg, 14.0, PH + 5.0, WT_ZT - 7.0, rng, 2, &avoid));
        a.push(vigas(cfg, &us_v, WT_ZT - 2.6, 2.0, T, 1.0));
        for (i, z) in [13.0, 25.0, 37.0, 49.0].into_iter().enumerate() {
            for u in if i % 2 == 0 { vec![-4.0, 4.0] } else { vec![-1.6, 1.6] } {
                if turn == 180.0 && z < PH + FL + 33.0 {
                    continue;
                }
                if zs > 0.0 && f64::abs(u) < 3.0 && (zs - 3.0 < z && z < zs + 9.0) {
                    continue;
                }
                c.push(bx(u - pl / 2.0, u + pl / 2.0, -1.0, 0.9, z, z + pl));
            }
        }
        for m in &a {
            adds.push(wt_xf(m, turn));
        }
        for m in &c {
            cuts.push(wt_xf(m, turn));
        }
    }
    [adds, cuts]
}

fn wt_lad_y(z: f64) -> f64 {
    -wt_h(z) - WT_LAD
}

/// Hide shield on the left face with two crossed spears behind it.
fn wt_shield(cfg: &Cfg) -> Manifold {
    let (u_, z) = (0.0, 20.0);
    let rs = cfg.pick(0.5, 0.65);
    let rt = cfg.pick(0.35, 0.6);
    let mut a = vec![
        cyl_y(u_, z, 3.0, -1.1, 0.3, cfg.seg(40)),
        cyl_y(u_, z, 2.3, -1.4, -0.9, cfg.seg(40)),
        sphere(0.9, cfg.seg(16)).scale(1.0, 0.7, 1.0).translate(u_, -1.5, z),
    ];
    for s in [-1.0, 1.0] {
        let (p0, p1) = ([u_ - s * 5.0, -rs + 0.25, z - 5.0], [u_ + s * 4.4, -rs + 0.25, z + 4.4]);
        a.push(rod(V3(p0), V3(p1), rs, cfg.seg(12)));
        let tip = [u_ + s * 6.0, -rs + 0.25, z + 6.0];
        a.push(hull(&[at(&sphere(rs + 0.35, cfg.seg(12)), V3(p1)), at(&sphere(rt, cfg.seg(10)), V3(tip))]));
    }
    wt_xf(&union(&a), 270.0)
}

/// Goatskin water bag hung from a peg on the right face.
fn wt_waterskin(cfg: &Cfg) -> Manifold {
    let (u_, z) = (-5.6, 23.0);
    let peg = cyl_y(u_, z + 6.0, 0.6, -1.6, 0.5, cfg.seg(12));
    let bag = hull(&[
        sphere(2.1, cfg.seg(24)).scale(1.0, 0.6, 1.0).translate(u_, -0.6, z),
        sphere(1.6, cfg.seg(24)).scale(1.0, 0.6, 1.0).translate(u_ + 0.4, -0.6, z + 2.4),
    ]);
    let neck = cyl(u_ + 0.6, -0.9, z + 3.4, 0.7, 1.3, cfg.seg(12));
    let strap = rod(v(u_ + 0.6, -0.9, z + 4.5), v(u_, -1.2, z + 6.0), cfg.pick(0.4, 0.55), cfg.seg(10));
    wt_xf(&union(&[peg, bag, neck, strap]), 90.0)
}

fn wt_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let plate = sand_plate(cfg, -HALF, HALF, -HALF, HALF, rng, &[[0.0, 0.0, WT_HB + 1.0]], &[[-11.8, 11.8, -11.8, 11.8]], 2.4);
    let peb = pebbles(cfg, &corners(PH, 9.8, 10.8), rng, 8.0);
    let body = frustum_rr(cfg, WT_HB, WT_HT, WT_RB, WT_RT, PH - 0.3, WT_ZT);
    let cav = frustum_rr(cfg, wt_h(PH + FL) - T, wt_h(WT_ZT + 1.0) - T, 0.4, 0.4, PH + FL, WT_ZT + 1.0);
    let ih = WT_HT - T;
    let lipm = lip(cfg, -ih, ih, -ih, ih, WT_ZT, 0.0);
    let [adds, cuts] = wt_faces(cfg, rng);
    let tower = diff(&union(&[vec![&body - &cav, lipm], adds].concat()), &cuts);
    let p0 = [0.0, wt_lad_y(PH), PH - 0.2];
    let p1 = [0.0, wt_lad_y(WT_ZD), WT_ZD];
    let lad = ladder(cfg, p0, p1, WT_LW, 12, 0.65, 0.5, 2.5);
    let ties = {
        let mut list = Vec::new();
        for z in [20.0, 42.0] {
            for s in [-1.0, 1.0] {
                list.push(rod(v(s * WT_LW / 2.0, wt_lad_y(z), z), v(s * WT_LW / 2.0, -wt_h(z) + 0.8, z), 0.5, cfg.seg(24)));
            }
        }
        list
    };
    union(&[vec![plate, peb, tower, lad, wt_shield(cfg), wt_waterskin(cfg)], ties].concat())
}

fn wt_wedges(span: f64, z1: f64) -> Manifold {
    let r = 20.0;
    let (a0, a1) = ((45.0 - span).to_radians(), (45.0 + span).to_radians());
    let cs = section(&[[0.0, 0.0], [r * a0.cos(), r * a0.sin()], [r * a1.cos(), r * a1.sin()]]);
    let w = Manifold::extrude(&cs, z1 - WT_ZD + 0.1).translate(0.0, 0.0, WT_ZD - 0.1);
    union(&(0..4).map(|k| w.rotate(0.0, 0.0, 90.0 * k as f64)).collect::<Vec<_>>())
}

/// Signal pole on the back-right merlon, with a pennant in the resin build.
fn wt_flag(cfg: &Cfg) -> Manifold {
    let (x, y) = (9.95, 9.95);
    let (z0, zt) = (WT_ZD + 6.0, WT_ZD + 17.0);
    let pole = cyl(x, y, z0, cfg.pick(0.6, 0.85), zt - z0, cfg.seg(16));
    let knob = sphere(cfg.pick(0.9, 1.1), cfg.seg(16)).translate(x, y, zt);
    let mut parts = vec![pole, knob];
    if !cfg.fdm {
        let t = 0.8;
        parts.push(hull(&[
            bx(x - 0.8, x + 0.1, y - t / 2.0, y + t / 2.0, zt - 5.5, zt - 0.6),
            bx(x - 7.0, x - 6.6, y - t / 2.0, y + t / 2.0, zt - 2.6, zt - 2.0),
        ]));
    }
    union(&parts)
}

fn wt_top(cfg: &Cfg) -> Manifold {
    let z0 = WT_ZT;
    // concentric corner radius keeps the corbel at 45 degrees all round
    let rp = WT_RT + WT_CB;
    let corb = hull(&[
        rbox(cfg, -WT_HT, WT_HT, -WT_HT, WT_HT, z0, z0 + 0.01, WT_RT),
        rbox(cfg, -WT_HP, WT_HP, -WT_HP, WT_HP, z0 + WT_CB - 0.01, z0 + WT_CB, rp),
    ]);
    let slab = rbox(cfg, -WT_HP, WT_HP, -WT_HP, WT_HP, z0 + WT_CB - 0.01, WT_ZD, rp);
    let band = &rbox(cfg, -WT_HP, WT_HP, -WT_HP, WT_HP, WT_ZD - 0.1, WT_ZD + 8.0, rp)
        - &cyl(0.0, 0.0, WT_ZD - 1.0, WT_RIN, 10.0, cfg.seg(192));
    let merl = union(&[
        &band ^ &wt_wedges(18.0, WT_ZD + 4.0),
        &band ^ &wt_wedges(11.0, WT_ZD + 5.4),
        &band ^ &wt_wedges(5.0, WT_ZD + 6.8),
    ]);
    // palm-trunk beam ends carrying the platform, out of the corbel (the front pair flank the ladder well)
    let (zb, rb) = (z0 + 2.2, 1.0);
    let mut beams: Vec<Manifold> = Vec::new();
    for turn in [0.0, 90.0, 180.0, 270.0] {
        for u_ in if turn == 0.0 { vec![-6.4, 6.4] } else { vec![-6.4, 0.0, 6.4] } {
            let b = cyl_y(u_, zb, rb, -(WT_HT + 3.6), -(WT_HT - 1.0), cfg.seg(48));
            beams.push(b.rotate(0.0, 0.0, turn));
        }
    }
    let ih = WT_HT - T;
    let groove = lip(cfg, -ih, ih, -ih, ih, z0, lip_gap(cfg));
    let [hx0, hx1, hy0, hy1] = WT_HOLE;
    let hole = bx(hx0, hx1, hy0, hy1, z0 - 1.0, WT_ZD + 1.0);
    let cw = cfg.pick(1.0, 1.4);
    let coping = &diff(
        &rbox(cfg, hx0 - cw, hx1 + cw, -WT_HP - 1.0, hy1 + cw, WT_ZD - 0.1, WT_ZD + 0.5, 0.6),
        &[bx(hx0, hx1, hy0, hy1, z0, WT_ZD + 2.0)],
    ) ^ &rbox(cfg, -WT_HP, WT_HP, -WT_HP, WT_HP, z0, WT_ZD + 1.0, rp);
    &(&diff(&union(&[vec![corb, slab, merl], beams].concat()), &[groove, hole]) + &coping) + &wt_flag(cfg)
}

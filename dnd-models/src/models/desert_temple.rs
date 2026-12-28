//! Domed Temple (3x3). Pieces: base (plate, courtyard, minaret, prayer hall), roof (hall roof and
//! the great dome).
use crate::geom::modulo;
use crate::kits::desert::{
    adobe, arcade_wall, civic_vigas, crbox, dome_cavity, door, drum_dome, finial, pointed_lattice, roof_lid, rring_lip, water,
    FL, PH,
};
use crate::kits::village::{arange, bx, cone, cyl, cyl_y, cylinder, diff, hull, jar, sphere, union, G, T};
use crate::kits::village_terrain::ripple_plate;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const TP_HX: f64 = 30.0;
const TP_HY: f64 = 19.0;
const TP_ZT: f64 = 42.0;
const TP_R: f64 = 5.0;
/// prayer hall center (hall y -6 .. 32)
const TP_CY: f64 = 13.0;
/// courtyard front wall outer face
const CY_Y0: f64 = -36.0;
/// courtyard side walls outer face
const CY_X: f64 = 32.4;
/// courtyard arcade wall top
const CY_WALL: f64 = 24.0;
/// minaret axis
const MN: [f64; 2] = [-30.0, -30.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(280);
    let hp = 1.5 * G - 0.2;
    let zf = PH + FL;
    let (hx, hy) = (TP_HX, TP_HY);
    let zb = TP_ZT - 4.0;
    // hall faces (local frame centerd on the hall)
    let front = vec![
        door(cfg, 0.0, zf, 14.0, 32.0, 1.4),
        pointed_lattice(cfg, -17.0, zf + 15.0, 7.0, 13.0, T),
        pointed_lattice(cfg, 17.0, zf + 15.0, 7.0, 13.0, T),
    ];
    let sides =
        || vec![pointed_lattice(cfg, 0.0, zf + 15.0, 7.0, 13.0, T), (None, civic_vigas(cfg, &[-14.0, -7.0, 7.0, 14.0], zb))];
    let back_beams = (None, civic_vigas(cfg, &[-24.0, -18.0, -12.0, 12.0, 18.0, 24.0], zb));
    let shell = adobe(
        cfg,
        hx,
        hy,
        TP_R,
        TP_ZT,
        &vec![("front", front), ("left", sides()), ("right", sides()), ("back", vec![back_beams])],
    );
    // mihrab: a half-round bay standing out of the back wall, with a deep pointed niche inside
    let sg = cfg.seg(48);
    let rb = 5.0;
    let bay = union(&[
        &cyl(0.0, hy - 0.5, 0.0, rb, 26.0, sg) ^ &bx(-rb, rb, hy - 0.5, hy + rb, -1.0, 40.0),
        &cone(0.0, hy - 0.5, 26.0 - 0.01, rb, 0.0, rb, sg) ^ &bx(-rb, rb, hy - 0.5, hy + rb, -1.0, 40.0),
    ]);
    let niche = pointed_shape(cfg, 0.0, zf, 7.0, 21.0, -1.0, rb + 0.6, 0.0, None).translate(0.0, hy - T - 0.5, 0.0);
    let niche = &niche ^ &(&cyl(0.0, hy - 0.5, 0.0, rb - 1.2, 40.0, sg) + &bx(-4.0, 4.0, hy - T - 1.0, hy - 0.4, 0.0, 40.0));
    let nframe = &pointed_shape(cfg, 0.0, zf, 7.0, 21.0, hy - T - 0.8, hy - T + 0.1, 1.4, None)
        - &pointed_shape(cfg, 0.0, zf - 1.0, 7.0, 22.0, hy - T - 3.0, hy - T + 1.0, 0.0, None);
    let shell = diff(&union(&[shell, bay]), &[niche]);
    let hall =
        union(&[shell, nframe, temple_hall_interior(cfg), rring_lip(cfg, hx - T, hy - T, TP_R - T, TP_ZT, 1.2, 0.5, 0.0, 0.0)])
            .translate(0.0, TP_CY, 0.0);
    // courtyard: front arcade wall with the gate portal, side arcade walls, flagstones, fountain
    let (yf0, yf1) = (CY_Y0, CY_Y0 + T);
    let hall_front = TP_CY - hy;
    let wl =
        arcade_wall(cfg, -CY_X, -CY_X + T, yf0, hall_front + 6.0, CY_WALL, &[[-18.0, 6.0, 15.0], [-9.0, 6.0, 15.0]], "y", &[]);
    let wr = arcade_wall(
        cfg,
        CY_X - T,
        CY_X,
        yf0,
        hall_front + 6.0,
        CY_WALL,
        &[[-27.0, 6.0, 15.0], [-18.0, 6.0, 15.0], [-9.0, 6.0, 15.0]],
        "y",
        &[],
    );
    let wf = arcade_wall(
        cfg,
        -CY_X,
        CY_X,
        yf0,
        yf1,
        CY_WALL,
        &[[-14.0, 6.0, 15.0], [0.0, 14.0, 30.0], [14.0, 6.0, 15.0], [23.0, 6.0, 15.0]],
        "x",
        &[[-12.5, 12.5]],
    );
    // gate portal (pishtaq): a raised rectangular frame rising above the wall around the main arch
    let portal = &bx(-11.0, 11.0, yf0 - 1.2, yf1, 0.0, 38.0) - &bx(-9.0, 9.0, yf0 - 2.0, yf0 - 0.4, PH + 0.6, 36.0);
    let portal = diff(&portal, &[pointed_shape(cfg, 0.0, PH + 0.6, 14.0, 30.0, yf0 - 3.0, yf1 + 3.0, 0.0, None)]);
    let portal_cap = hull(&[bx(-11.6, 11.6, yf0 - 1.8, yf1 + 0.4, 37.4, 38.0), bx(-11.0, 11.0, yf0 - 1.2, yf1, 36.8, 36.81)]);
    let pmerl = arange(-9.9, 10.0, 3.3)
        .into_iter()
        .map(|u_| {
            union(&[bx(u_ - 1.1, u_ + 1.1, yf0 - 1.2, yf1, 38.0 - 0.01, 39.6), cyl_y(u_, 39.6, 1.1, yf0 - 1.2, yf1, cfg.seg(16))])
        })
        .collect::<Vec<_>>();
    let portal = union(&[vec![portal, portal_cap], pmerl].concat());
    // courtyard paving: flagstones raised 0.4 mm with grooved joints
    let (cx0, cx1, cy0, cy1) = (-CY_X + T, CY_X - T, yf1, hall_front);
    let pave = bx(cx0, cx1, cy0, cy1 + 0.5, PH - 0.1, PH + 0.4);
    let gw = cfg.pick(0.4, 0.6);
    let mut joints: Vec<Manifold> = Vec::new();
    for (k, y) in arange(cy0 + 5.0, cy1, 5.0).into_iter().enumerate() {
        joints.push(bx(cx0, cx1, y - gw / 2.0, y + gw / 2.0, PH + 0.1, PH + 1.0));
        let off = 3.5 * modulo(k as f64, 2.0);
        for x in arange(cx0 + 3.0 + off, cx1, 7.0) {
            joints.push(bx(x - gw / 2.0, x + gw / 2.0, y - 5.0, y, PH + 0.1, PH + 1.0));
        }
    }
    let pave = diff(&pave, &joints);
    // ablution fountain: an octagonal basin with water, a pillar and a bowl
    let (fx, fy) = (8.0, -20.0);
    let oct = |r: f64, z0: f64, h: f64| cylinder(h, r, r, 8).rotate(0.0, 0.0, 22.5).translate(fx, fy, z0);
    let basin = &oct(6.0, PH, 4.0) - &oct(6.0 - cfg.pick(1.3, 1.5), PH + 0.8, 5.0);
    let water_ = oct(6.0 - cfg.pick(1.3, 1.5) + 0.05, PH + 0.6, 2.2);
    let pillar =
        union(&[cyl(fx, fy, PH, 1.3, 6.5, sg), cone(fx, fy, PH + 6.5, 1.3, 3.1, 1.8, sg), cyl(fx, fy, PH + 8.3, 3.1, 0.6, sg)]);
    let pillar = diff(&pillar, &[cyl(fx, fy, PH + 8.5, 2.3, 2.0, sg)]);
    let fountain = union(&[basin, water_, water(cfg, fx - 4.0, fx + 4.0, fy - 4.0, fy + 4.0, PH + 2.8, &mut rng, 2), pillar]);
    let jars = vec![jar(cfg, -20.0, -14.0, PH + 0.3, 2.16, 6.12, false), jar(cfg, -16.5, -12.5, PH + 0.3, 1.8, 5.1, false)];
    let minaret_ = minaret(cfg);
    let keep = union(&[
        crbox(cfg, hx + 1.6, hy + 7.0, TP_R + 1.6, 0.0, 10.0, 0.0).translate(0.0, TP_CY, 0.0),
        bx(-CY_X - 1.6, CY_X + 1.6, CY_Y0 - 1.6, hall_front + 2.0, 0.0, 10.0),
        cyl(MN[0], MN[1], 0.0, 8.5, 10.0, cfg.seg(48)),
    ]);
    let plate = ripple_plate(cfg, hp, &mut rng, &keep, 12.0);
    let base = union(&[vec![plate, hall, wl, wr, wf, portal, pave, fountain, minaret_], jars].concat());
    let base = &base ^ &bx(-hp - 0.1, hp + 0.1, -hp - 0.1, hp + 0.1, -1.0, 200.0);
    // roof lid: flat roof with merlons, the great dome on a niche-cut drum, two small corner domes
    let (roof, z1) = roof_lid(cfg, hx, hy, TP_R, TP_ZT, true);
    let (great, _) = drum_dome(cfg, 0.0, 0.0, z1, 16.0, 6.0, 1.12, 16, 1.3);
    let (c1, _) = drum_dome(cfg, -22.0, 11.0, z1, 4.2, 1.6, 1.0, 0, 0.6);
    let (c2, _) = drum_dome(cfg, 22.0, 11.0, z1, 4.2, 1.6, 1.0, 0, 0.6);
    let roof = diff(&union(&[roof, great, c1, c2]), &[dome_cavity(cfg, 0.0, 0.0, TP_ZT, 13.0)]);
    let roof = roof.translate(0.0, TP_CY, 0.0);
    Ok(Built { pieces: vec![("base", base), ("roof", roof)], info: Vec::new() })
}

/// Prayer hall: rows of prayer rugs, a pulpit stair (minbar) beside the mihrab, hanging-lamp hooks.
fn temple_hall_interior(cfg: &Cfg) -> Manifold {
    let zf = PH + FL;
    let (_, hiy) = (TP_HX - T, TP_HY - T);
    let mut parts: Vec<Manifold> = Vec::new();
    let rug_t = cfg.pick(0.5, 1.2);
    let gw = cfg.pick(0.4, 0.6);
    for (_, y) in [-12.5, -4.5].into_iter().enumerate() {
        for x in arange(-21.0, 21.1, 7.0) {
            if x.abs() < 4.0 {
                continue;
            }
            let rug = bx(x - 2.6, x + 2.6, y - 3.4, y + 3.4, zf - 0.1, zf + rug_t);
            let border = bx(x - 2.6 + 0.8, x + 2.6 - 0.8, y - 3.4 + 0.8, y + 3.4 - 0.8, zf + rug_t - 0.25, zf + 2.0);
            let inner = bx(x - 2.6 + 0.8 + gw, x + 2.6 - 0.8 - gw, y - 3.4 + 0.8 + gw, y + 3.4 - 0.8 - gw, zf - 0.1, zf + rug_t);
            parts.push(if cfg.fdm { rug.clone() } else { union(&[diff(&rug, &[border]), inner]) });
        }
    }
    // minbar: a stair of six steps rising towards the back wall, between solid triangular side walls,
    // with a small canopy-topped platform
    let (mx0, mx1) = (7.0, 11.0);
    let y0 = hiy - 14.0;
    let steps =
        (0..6).map(|k| bx(mx0, mx1, y0 + 2.0 * k as f64, hiy + 0.2, zf - 0.1, zf + 2.2 * (k as f64 + 1.0))).collect::<Vec<_>>();
    let sw = cfg.pick(1.0, 1.2);
    let side = [mx0 - sw, mx1]
        .into_iter()
        .map(|x| {
            hull(&[bx(x, x + sw, y0, y0 + 0.01, zf - 0.1, zf + 2.2), bx(x, x + sw, hiy - 0.01, hiy + 0.2, zf - 0.1, zf + 15.0)])
        })
        .collect::<Vec<_>>();
    let posts =
        [mx0 - sw, mx1].into_iter().map(|x| bx(x, x + sw, hiy - 3.0, hiy - 3.0 + sw, zf + 13.0, zf + 20.0)).collect::<Vec<_>>();
    let cap = hull(&[
        bx(mx0 - sw, mx1 + sw, hiy - 3.4, hiy + 0.2, zf + 20.0, zf + 20.6),
        bx((mx0 + mx1) / 2.0 - 0.3, (mx0 + mx1) / 2.0 + 0.3, hiy - 1.8, hiy - 1.2, zf + 23.0, zf + 23.01),
    ]);
    parts.extend(steps);
    parts.extend(side);
    parts.extend(posts);
    parts.push(cap);
    union(&parts)
}

/// Tall slender tower: square plinth to the wall top, round brick-banded shaft, a balcony on a
/// 45-degree corbel with a pierced railing, a slimmer upper shaft with a door, a small dome and finial.
fn minaret(cfg: &Cfg) -> Manifold {
    let [x, y] = MN;
    let sg = cfg.seg(48);
    let z_pl = CY_WALL + 2.0;
    let plinth = hull(&[
        bx(x - 5.6, x + 5.6, y - 5.6, y + 5.6, 0.0, z_pl - 1.2),
        bx(x - 5.0, x + 5.0, y - 5.0, y + 5.0, z_pl - 0.01, z_pl),
    ]);
    let (r1, zb1) = (4.2, 62.0);
    let shaft = &cone(x, y, z_pl - 0.5, r1 + 0.4, r1, 2.0, sg) + &cyl(x, y, z_pl, r1, zb1 - z_pl, sg);
    let (gw, gd) = (cfg.pick(0.5, 0.7), cfg.pick(0.35, 0.5));
    let bands = arange(z_pl + 4.0, zb1 - 4.0, 4.0)
        .into_iter()
        .map(|z| &cyl(x, y, z, r1 + 1.0, gw, sg) - &cyl(x, y, z - 1.0, r1 - gd, gw + 2.0, sg))
        .collect::<Vec<_>>();
    let shaft = diff(&shaft, &bands);
    // blind slit windows up the shaft, turned to the courtyard
    let mut slits: Vec<Manifold> = Vec::new();
    for [z, a] in [[36.0, 45.0], [47.0, 135.0], [55.0, 45.0]] {
        let s = hull(&[bx(-0.6, 0.6, -1.0, 1.0, z, z + 4.0), bx(-0.01, 0.01, -1.0, 1.0, z + 4.6, z + 4.61)]);
        slits.push(s.translate(0.0, -r1, 0.0).rotate(0.0, 0.0, a).translate(x, y, 0.0));
    }
    let shaft = diff(&shaft, &slits);
    let rb = 7.0;
    let corbel = cone(x, y, zb1 - (rb - r1), r1, rb, rb - r1, sg);
    let floor = cyl(x, y, zb1 - 0.01, rb, 1.0, sg);
    let rt = cfg.pick(1.0, 1.2);
    let rail = &cyl(x, y, zb1 + 0.9, rb, 3.2, sg) - &cyl(x, y, zb1, rb - rt, 6.0, sg);
    let mut holes: Vec<Manifold> = Vec::new();
    for j in 0..16 {
        let a = 360.0 * j as f64 / 16.0;
        holes.push(
            pointed_shape(cfg, 0.0, zb1 + 1.3, 1.4, 1.6, -2.0, 2.0, 0.0, None)
                .translate(0.0, -rb + rt / 2.0, 0.0)
                .rotate(0.0, 0.0, a)
                .translate(x, y, 0.0),
        );
    }
    let rail = diff(&rail, &holes);
    let cap_rail = &cyl(x, y, zb1 + 4.0, rb + 0.3, 0.6, sg) - &cyl(x, y, zb1, rb - rt - 0.3, 6.0, sg);
    let (r2, zt2) = (3.0, zb1 + 13.0);
    let upper = cyl(x, y, zb1 + 0.5, r2, zt2 - zb1 - 0.5, sg);
    let door = pointed_shape(cfg, 0.0, zb1 + 1.0, 2.2, 5.5, -1.0, 0.9, 0.0, None)
        .translate(0.0, -r2, 0.0)
        .rotate(0.0, 0.0, 45.0)
        .translate(x, y, 0.0);
    let upper = diff(&upper, &[door]);
    let mould = union(&[cone(x, y, zt2 - 0.8, r2, r2 + 0.8, 0.8, sg), cyl(x, y, zt2, r2 + 0.8, 0.6, sg)]);
    let dome = (&sphere(r2 + 0.4, sg).scale(1.0, 1.0, 1.25) ^ &bx(-9.0, 9.0, -9.0, 9.0, 0.0, 9.0)).translate(x, y, zt2 + 0.5);
    let fin = finial(cfg, x, y, zt2 + 0.5 + (r2 + 0.4) * 1.25 - 0.4, 0.7);
    union(&[plinth, shaft, corbel, floor, rail, cap_rail, upper, mould, dome, fin])
}

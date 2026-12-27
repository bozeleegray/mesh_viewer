//!
use crate::geom::{modulo, v};
use crate::kits::desert::{batter_xf, corners, dome, lip_gap, pebbles, ring_lip};
use crate::kits::village::{at, bx, cone, cyl, cyl_y, diff, hull, revolve, rod, section, sphere, union, T};
use crate::kits::village_terrain::sand_plate;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const HALF: f64 = 12.7;
/// outer radius at the plate and at the wall top
const DV_R0: f64 = 10.4;
/// sand plate top
const PH: f64 = 2.0;
const DV_K: f64 = 0.05;
/// outer radius at the plate and at the wall top
const DV_R1: f64 = 8.0;
const DV_ZT: f64 = 50.0;
/// floor slab above the plate
const FL: f64 = 1.6;
const DV_ROWS: [f64; 5] = [16.0, 22.5, 29.0, 35.5, 42.0];
/// nest holes per row
const DV_N: i64 = 12;
/// roof rim radius
const DV_RL: f64 = 9.8;
const DV_ZD: f64 = 53.2;
/// parapet height above the deck
const DV_PAR: f64 = 3.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(283);
    Ok(Built { pieces: vec![("base", dv_base(cfg, &mut rng)), ("roof", dv_roof(cfg))], info: Vec::new() })
}

fn dv_r(z: f64) -> f64 {
    DV_R0 - DV_K * (z - PH)
}

/// Perching ledge round the tower: flat top at z_top, a vertical edge band, 45-degree underside.
fn ring_ledge(cfg: &Cfg, z_top: f64, out: f64) -> Manifold {
    let band = cfg.pick(0.6, 1.0);
    let rw = dv_r(z_top);
    let ro = rw + out;
    let prof = vec![[rw - 0.6, z_top - band - out - 0.6], [ro, z_top - band], [ro, z_top], [rw - 0.6, z_top]];
    revolve(&section(&prof), cfg.seg(96))
}

fn dv_xf(m: &Manifold, turn: f64) -> Manifold {
    batter_xf(m, DV_R0, DV_K, PH, turn)
}

/// Keeper's door on the front: a closed plank door in a pointed recess with a raised frame.
/// Returns (adds, cuts, panel) in face-local coordinates.
fn dv_door(cfg: &Cfg) -> (Vec<Manifold>, Vec<Manifold>, Manifold) {
    let (w, h, z0) = (7.0, 12.0, PH);
    let cut = pointed_shape(cfg, 0.0, z0, w, h, -3.0, 1.2, 0.0, None);
    let frame = &pointed_shape(cfg, 0.0, z0, w, h, -0.6, 2.0, 1.3, None)
        - &pointed_shape(cfg, 0.0, z0 - 1.0, w, h + 1.0, -1.0, 3.0, 0.0, None);
    let step = bx(-4.6, 4.6, -1.5, 0.5, PH - 0.1, PH + cfg.pick(0.6, 1.2));
    let panel = pointed_shape(cfg, 0.0, z0, w, h, 0.7, 1.4, 0.0, None);
    let gw = 0.3;
    let panel = diff(
        &panel,
        &[-1.75, 0.0, 1.75]
            .into_iter()
            .map(|u_| bx(u_ - gw / 2.0, u_ + gw / 2.0, 0.6, 0.95, z0, z0 + h + 1.0))
            .collect::<Vec<_>>(),
    );
    let sh = cfg.pick(0.8, 1.1);
    let straps = [z0 + 2.5, z0 + 7.5]
        .into_iter()
        .map(|z| &bx(-3.0, 3.0, 0.3, 0.95, z, z + sh) ^ &pointed_shape(cfg, 0.0, z0, w, h, 0.0, 1.0, 0.0, None))
        .collect::<Vec<_>>();
    let knob = cyl_y(2.2, z0 + 5.6, cfg.pick(0.5, 0.6), 0.2, 0.8, 16);
    (vec![frame, step], vec![cut], union(&[vec![panel, knob], straps].concat()))
}

fn dv_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let sg = cfg.seg(96);
    let plate = sand_plate(cfg, -HALF, HALF, -HALF, HALF, rng, &[[0.0, 0.0, DV_R0 + 0.5]], &[[-11.8, 11.8, -11.8, 11.8]], 2.4);
    let peb = pebbles(cfg, &corners(PH, 9.0, 10.8), rng, 10.0);
    let body = cone(0.0, 0.0, PH - 0.3, dv_r(PH - 0.3), DV_R1, DV_ZT - PH + 0.3, sg);
    let cav = cone(0.0, 0.0, PH + FL, dv_r(PH + FL) - T, dv_r(DV_ZT + 1.0) - T, DV_ZT + 1.0 - PH - FL, sg);
    // mud-brick plinth band, 45-degree top
    let pz = PH + 3.0;
    let plinth = union(&[
        cone(0.0, 0.0, PH - 0.3, dv_r(PH) + 0.8, dv_r(pz) + 0.8, pz - PH + 0.3, sg),
        cone(0.0, 0.0, pz - 0.01, dv_r(pz) + 0.8, dv_r(pz + 0.8), 0.8, sg),
    ]);
    let lipm = ring_lip(cfg, DV_R1 - T, DV_ZT, 0.0, None);
    let (mut adds, mut cuts, mut late) = (vec![plinth], Vec::new(), Vec::new());
    let (hw, hh) = (1.8, cfg.pick(2.8, 3.0));
    let pr = cfg.pick(0.45, 0.6);
    for (i, z) in DV_ROWS.into_iter().enumerate() {
        if i % 2 == 0 {
            adds.push(ring_ledge(cfg, z - 0.2, 1.2));
        }
        for k in 0..DV_N {
            let ang = 360.0 * (k as f64 + 0.5 * modulo(i as f64, 2.0)) / DV_N as f64;
            if i == 0 && ang.min(360.0 - ang) < 28.0 {
                // keep the door frame clear
                continue;
            }
            cuts.push(dv_xf(&pointed_shape(cfg, 0.0, z, hw, hh, -3.0, T + 3.0, 0.0, None), ang));
            if i % 2 == 1 && k % 2 == 0 {
                adds.push(dv_xf(&cyl_y(0.0, z - 0.8, pr, -2.2, 1.2, 12), ang));
            }
        }
    }
    let (da, dc, panel) = dv_door(cfg);
    for m in &da {
        adds.push(dv_xf(m, 0.0));
    }
    for m in &dc {
        cuts.push(dv_xf(m, 0.0));
    }
    late.push(dv_xf(&panel, 0.0));
    let tower = union(&[vec![diff(&union(&[vec![&body - &cav, lipm], adds].concat()), &cuts)], late].concat());
    union(&[plate, peb, tower])
}

/// Pigeon about 4.4 mm long at s = 1, perched on z = 0 (belly sunk 0.3 s into it) facing +X; turn swings
/// the head (deg).
fn dove(cfg: &Cfg, s: f64, turn: f64, peck: bool) -> Manifold {
    let sg = cfg.seg(20);
    let e = sphere(1.0, sg);
    let body = e.scale(1.55 * s, 0.82 * s, 0.85 * s).translate(0.0, 0.0, 0.75 * s);
    let t = turn.to_radians();
    let d = v(t.cos(), t.sin(), 0.0);
    let [hz, hx] = if peck { [1.0 * s, 1.75 * s] } else { [1.75 * s, 1.2 * s] };
    let hc = v(0.9 * s, 0.0, 0.0) + d * (hx - 0.9 * s) + v(0.0, 0.0, hz);
    let head = at(&e.scale(0.58 * s, 0.58 * s, 0.58 * s), hc);
    let neck = hull(&[e.scale(0.55 * s, 0.55 * s, 0.55 * s).translate(0.8 * s, 0.0, 1.2 * s), head.clone()]);
    let tt = cfg.pick(0.75, 1.6);
    let tl = cfg.pick(2.4, 2.1) * s;
    let tail = hull(&[
        e.scale(0.4 * s, 0.4 * s, 0.25 * s).translate(-1.1 * s, 0.0, 1.1 * s),
        e.scale(0.3 * s, 0.65 * s, tt / 2.0).translate(-tl + 0.3 * s, 0.0, 1.0 * s + tt / 2.0),
    ]);
    let mut parts = vec![body, neck, head, tail];
    // FDM: no beak (below the 1.0 mm minimum at this scale), shorter, thicker tail
    if !cfg.fdm {
        parts.push(rod(hc + d * 0.4 * s, hc + d * 1.0 * s - v(0.0, 0.0, 0.12 * s), 0.36, 10));
    }
    // sunk, so the belly meets the perch steeply
    union(&parts).translate(0.0, 0.0, -0.3 * s)
}

fn dv_roof(cfg: &Cfg) -> Manifold {
    let sg = cfg.seg(96);
    let z0 = DV_ZT;
    let zf = z0 + DV_RL - DV_R1;
    let flare = cone(0.0, 0.0, z0, DV_R1, DV_RL, DV_RL - DV_R1, sg);
    let slab = cyl(0.0, 0.0, zf - 0.01, DV_RL, DV_ZD - zf + 0.01, sg);
    let groove = ring_lip(cfg, DV_R1 - T, z0, lip_gap(cfg), None);
    let pt = cfg.pick(1.6, 2.4);
    let par = &cyl(0.0, 0.0, DV_ZD - 0.1, DV_RL, DV_PAR + 0.1, sg) - &cyl(0.0, 0.0, DV_ZD - 1.0, DV_RL - pt, DV_PAR + 2.0, sg);
    let (nc, cw) = (8, cfg.pick(1.8, 2.0));
    let crenels = (0..nc)
        .map(|k| {
            bx(-cw / 2.0, cw / 2.0, -DV_RL - 1.0, -DV_RL + pt + 1.0, DV_ZD + DV_PAR - 1.4, DV_ZD + DV_PAR + 1.0).rotate(
                0.0,
                0.0,
                360.0 * (k as f64 + 0.5) / nc as f64,
            )
        })
        .collect::<Vec<_>>();
    let par = diff(&par, &crenels);
    let (dr, drum) = (3.0, 3.6);
    let cup = dome(cfg, 0.0, 0.0, DV_ZD, dr, drum);
    let s = cfg.pick(1.15, 1.45);
    let rm = DV_RL - pt / 2.0;
    let zt = DV_ZD + DV_PAR - 0.05;
    let mut doves: Vec<Manifold> = Vec::new();
    // merlon doves face along the radius, so their bodies cross the parapet faces steeply (no thin wedges)
    for (k, [head, face]) in
        [1.0, 3.0, 4.0, 6.0, 7.0].into_iter().zip([[0.0, -90.0], [25.0, 90.0], [-30.0, -90.0], [0.0, 90.0], [20.0, -90.0]])
    {
        doves.push(dove(cfg, s, head, false).rotate(0.0, 0.0, face).translate(0.0, -rm, zt).rotate(
            0.0,
            0.0,
            360.0 * k / nc as f64,
        ));
    }
    for (ang, face, peck) in [(125.0, 40.0, true), (250.0, 200.0, false)] {
        doves.push(dove(cfg, s, 0.0, peck).rotate(0.0, 0.0, face).translate(0.0, -5.8, DV_ZD - 0.05).rotate(0.0, 0.0, ang));
    }
    diff(&union(&[vec![flare, slab, par, cup], doves].concat()), &[groove])
}

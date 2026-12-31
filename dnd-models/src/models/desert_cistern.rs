//! Desert Oasis Town (#272): Water Cistern (#282, `desert_cistern`, 2x2), built on the shared desert
//! kit (dnd-models/src/kits/desert.rs, #466).
//!
//! A round mud-brick cistern house on a wind-rippled sand plate. Outside steps climb to a raised pointed
//! doorway (30 mm clear) at the front; inside, a landing behind the door and a curved flight of steps
//! along the inner wall lead down to the water, which fills the floor with ripple rings. Two square
//! ventilation towers (badgirs) stand against the left and right of the drum, with louvred slots near
//! their tops, a vent slot through the drum wall into the cistern, a 45-degree corbelled cap and
//! palm-trunk beam ends. The drum carries coursed brick grooves, a plinth band and a ring of beam ends
//! under the wall top.
//!
//! The low dome is a separate lid: a flat ring slab that sits on a round locating lip on the wall top
//! (the groove in its underside has a 45-degree peaked ceiling) and a shallow dome (rise 0.42 of its
//! radius) on a short drum with a finial and four small vent cowls. The lid is solid and prints flat
//! on its underside.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{linspace, modulo, v, V3};
use crate::kits::desert::{course_grooves, drum_dome, lip_gap, pebbles, rbox, ring_lip, trough, water};
use crate::kits::village::{at, bx, cone, cyl, cyl_y, cylinder, diff, hull, jar, minmax, rod, sphere, union, G};
use crate::kits::village_terrain::sand_plate;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// sand plate top
const PH: f64 = 2.0;
/// drum outer radius
const CI_R: f64 = 16.5;
/// wall top
const CI_ZT: f64 = 42.0;
/// water surface
const CI_ZW: f64 = 3.6;
/// inner radius
const CI_RI: f64 = 14.1;
/// vent-tower axis, |x| (0.4 mm clear of the lid rim)
const CI_VX: f64 = 19.9;
/// vent-tower half-size
const CI_VH: f64 = 2.8;
/// vent-tower top
const CI_VZ: f64 = 56.0;
/// landing / threshold level
const CI_ZL: f64 = 9.0;
/// doorway
const CI_DW: f64 = 10.0;
/// doorway
const CI_DH: f64 = 30.0;
/// drum center (pushed back to leave room for the outside steps)
const CI_Y: f64 = 3.0;
/// lid rim radius (a small drip overhang; clears the vent towers)
const CI_RL: f64 = 16.7;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 282;
    let mut rng = Rng::new(seed as u64);
    let base = ci_base(cfg, &mut rng);
    let keep = vec![
        [0.0, CI_Y, CI_R + 1.5],
        [-CI_VX, CI_Y, 4.5],
        [CI_VX, CI_Y, 4.5],
        [0.0, -20.0, 7.0],
        [-17.0, -19.0, 6.0],
        [20.0, 20.0, 3.0],
        [20.5, -13.0, 5.0],
    ];
    let plate = sand_plate(
        cfg,
        -G + 0.2,
        G - 0.2,
        -G + 0.2,
        G - 0.2,
        &mut rng,
        &keep,
        &[[-24.4, 24.4, -24.4, -14.0], [-24.4, 24.4, 20.0, 24.4]],
        2.4,
    );
    let peb = pebbles(
        cfg,
        &[[10.0, 23.0, -23.0, -15.0, PH], [-23.0, -12.0, 15.0, 23.0, PH], [14.0, 23.0, 16.0, 23.0, PH]],
        &mut rng,
        14.0,
    );
    // a stone drinking trough and water jars by the steps
    let mut extras = vec![
        trough(cfg, -23.0, -13.0, -22.0, -17.2, 4.0, &mut rng),
        jar(cfg, 12.0, -20.0, PH - 0.1, 1.8, 4.6, true),
        jar(cfg, 15.2, -21.6, PH - 0.1, 1.5, 3.8, false),
        jar(cfg, -20.5, 15.5, PH - 0.1, 1.7, 4.2, false),
    ];
    // detail pass: a date palm in the back-right corner and a carrier's yoke with two buckets
    extras.extend([palm(cfg, 20.0, 20.0, &mut Rng::new((seed + 7) as u64)), yoke(cfg, 20.5, -16.2, -9.8)]);
    let base = &union(&[vec![plate, peb, base], extras].concat()) ^ &bx(-G + 0.05, G - 0.05, -G + 0.05, G - 0.05, -1.0, 200.0);
    Ok(Built { pieces: vec![("base", base), ("dome", ci_lid(cfg))], info: Vec::new() })
}

/// Palm-trunk beam ends standing radially out of the drum at z, teardrop section (45-degree
/// underside), sawn ends with a growth ring.
fn beam_ring(cfg: &Cfg, r: f64, z: f64, n: i64, rng: &mut Rng, skip: [[f64; 2]; 3]) -> Manifold {
    let rb = 1.0;
    let mut out: Vec<Manifold> = Vec::new();
    for j in 0..n {
        let a = 360.0 * (j as f64 + 0.5) / n as f64;
        if skip.into_iter().any(|[s, w]| (modulo(a - s + 180.0, 360.0) - 180.0).abs() < w) {
            continue;
        }
        let l = rng.uniform(1.6, 2.4);
        let c = cyl_y(0.0, z, rb, -(r + l), -(r - 1.0), cfg.seg(20));
        let k = bx(-0.05, 0.05, -(r + l), -(r - 1.0), z - rb * 1.414, z - rb * 1.414 + 0.01);
        let mut b = hull(&[c, k]);
        if !cfg.fdm {
            let ring = &cyl_y(0.0, z, rb * 0.55, -(r + l) - 0.3, -(r + l) + 0.2, cfg.seg(16))
                - &cyl_y(0.0, z, rb * 0.55 - 0.35, -(r + l) - 1.0, -(r + l) + 1.0, cfg.seg(16));
            b = diff(&b, &[ring]);
        }
        // a = 0 at the front (-Y)
        out.push(b.rotate(0.0, 0.0, a + 90.0));
    }
    union(&out)
}

/// Square ventilation tower against the drum on side sx (-1 left, +1 right), local to the drum
/// center. Returns (adds, cuts).
fn vent_tower(cfg: &Cfg, sx: f64) -> [Vec<Manifold>; 2] {
    let x = sx * CI_VX;
    let h = CI_VH;
    // louvred slots near the top on the three free faces, each with a 45-degree sill hood above
    let (sw, sh, z0s) = (cfg.pick(1.0, 1.6), 7.0, CI_VZ - 10.0);
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    for u in if cfg.fdm { vec![0.0] } else { vec![-1.2, 1.2] } {
        let [xa, xb] = minmax(x + sx * (h - 1.6), x + sx * (h + 1.0));
        // outer face
        cuts.push(bx(xa, xb, u - sw / 2.0, u + sw / 2.0, z0s, z0s + sh));
        for sy in [-1.0, 1.0] {
            let [ya, yb] = minmax(sy * (h - 1.6), sy * (h + 1.0));
            cuts.push(bx(x + u - sw / 2.0, x + u + sw / 2.0, ya, yb, z0s, z0s + sh));
        }
    }
    // dark shaft behind the slots so they read as openings, not grooves
    cuts.push(bx(x - h + 1.2, x + h - 1.2, -h + 1.2, h - 1.2, z0s - 1.0, CI_VZ - 1.6));
    // 45-degree corbelled cap with a stepped top
    let zc = CI_VZ;
    let cap = hull(&[
        rbox(cfg, x - h, x + h, -h, h, zc - 0.01, zc, 0.8),
        rbox(cfg, x - h - 0.9, x + h + 0.9, -h - 0.9, h + 0.9, zc + 0.9 - 0.01, zc + 0.9, 1.2),
    ]);
    let slab = rbox(cfg, x - h - 0.9, x + h + 0.9, -h - 0.9, h + 0.9, zc + 0.89, zc + 2.0, 1.2);
    let top = hull(&[
        rbox(cfg, x - h, x + h, -h, h, zc + 1.99, zc + 2.0, 0.8),
        rbox(cfg, x - 0.6, x + 0.6, -0.6, 0.6, zc + 4.2, zc + 4.21, 0.3),
    ]);
    adds.extend([cap, slab, top]);
    // beam ends under the cap on the outer face
    for v_ in [-1.4, 1.4] {
        let b = cyl_y(0.0, 0.0, 0.7, -1.8, 0.5, cfg.seg(16));
        let k = bx(-0.05, 0.05, -1.8, 0.5, -0.7 * 1.414, -0.7 * 1.414 + 0.01);
        let b = hull(&[b, k]).rotate(0.0, 0.0, 90.0 * sx).translate(x + sx * h, v_, z0s - 2.4);
        adds.push(b);
    }
    // brick neck joining the tower to the drum below the wall top
    let [xa, xb] = minmax(sx * (CI_R - 1.0), sx * (CI_VX - h + 0.5));
    adds.push(bx(xa, xb, -2.0, 2.0, PH - 0.3, CI_ZT - 0.6));
    // plinth step
    adds.push(rbox(cfg, x - h - 0.7, x + h + 0.7, -h - 0.7, h + 0.7, PH - 0.3, PH + 1.6, 1.0));
    // vent slot through the drum wall into the cistern, under the tower's dark shaft
    cuts.push(bx(
        (sx * (CI_RI - 1.0)).min(sx * (CI_VX - h + 1.6)),
        (sx * (CI_RI - 1.0)).max(sx * (CI_VX - h + 1.6)),
        -1.2,
        1.2,
        CI_ZT - 9.0,
        CI_ZT - 4.0,
    ));
    [adds, cuts]
}

/// Pointed doorway at the front of the drum: cut, raised frame, threshold slab and lintel beams.
fn ci_door(cfg: &Cfg) -> [Manifold; 2] {
    let (z0, w, h) = (CI_ZL, CI_DW, CI_DH);
    let (y0, y1) = (-(CI_R + 3.0), -(CI_RI - 2.0));
    let cut = pointed_shape(cfg, 0.0, z0, w, h, y0, y1, 0.0, None);
    let frame = &pointed_shape(cfg, 0.0, z0, w, h, -(CI_R + 0.8), -(CI_R - 1.5), 1.4, None)
        - &pointed_shape(cfg, 0.0, z0 - 1.0, w, h + 1.0, -(CI_R + 2.0), -(CI_RI - 1.0), 0.0, None);
    [cut, frame]
}

/// Landing behind the door, steps curving down the right-hand wall to the water, water surface.
fn ci_interior(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let sg = cfg.seg(128);
    let mut adds: Vec<Manifold> = Vec::new();
    // landing: a solid block behind the threshold, clipped to the cistern
    let land = &bx(-CI_DW / 2.0 - 1.5, CI_DW / 2.0 + 1.5, -CI_RI - 0.5, -CI_RI + 6.5, PH - 0.3, CI_ZL)
        ^ &cyl(0.0, 0.0, PH - 1.0, CI_RI + 0.3, 20.0, sg);
    adds.push(land);
    // curved flight: annular sectors stepping down counter-clockwise (towards the right wall)
    let r0 = CI_RI - 5.6;
    let a_land = (CI_DW / 2.0 + 1.5).atan2(CI_RI - 6.5).to_degrees();
    let n = 6;
    let rise = (CI_ZL - CI_ZW) / (n as f64 + 0.5);
    let span = 15.0;
    for k in 0..n {
        let zt = CI_ZL - rise * (k as f64 + 1.0);
        let a0 = -90.0 + a_land - 1.0 + span * k as f64;
        let sector = &cyl(0.0, 0.0, PH - 0.3, CI_RI + 0.3, zt - PH + 0.3, sg) - &cyl(0.0, 0.0, PH - 1.0, r0, 20.0, sg);
        let wedge = hull(&[
            bx(0.0, 0.01, -0.01, 0.01, PH - 1.0, zt + 1.0),
            bx(
                30.0 * a0.to_radians().cos(),
                30.0 * a0.to_radians().cos() + 0.01,
                30.0 * a0.to_radians().sin(),
                30.0 * a0.to_radians().sin() + 0.01,
                PH - 1.0,
                zt + 1.0,
            ),
            bx(
                30.0 * (a0 + span + 0.5).to_radians().cos(),
                30.0 * (a0 + span + 0.5).to_radians().cos() + 0.01,
                30.0 * (a0 + span + 0.5).to_radians().sin(),
                30.0 * (a0 + span + 0.5).to_radians().sin() + 0.01,
                PH - 1.0,
                zt + 1.0,
            ),
        ]);
        adds.push(&sector ^ &wedge);
    }
    // a mooring post and a bucket on the landing, a dipping jar on the last step
    adds.push(cyl(-CI_DW / 2.0 + 0.2, -CI_RI + 4.6, CI_ZL - 0.1, cfg.pick(0.7, 0.8), 3.6, cfg.seg(16)));
    let bt = cfg.pick(0.7, 1.1);
    let (bx_, by) = (3.4, -CI_RI + 4.2);
    let bucket = &cone(bx_, by, CI_ZL - 0.1, 1.5, 1.9, 2.4, cfg.seg(32))
        - &cone(bx_, by, CI_ZL + 0.6, 1.5 - bt + 0.1, 1.9 - bt + 0.4, 2.4, cfg.seg(32));
    adds.push(bucket);
    let ak = (-90.0 + a_land + span * (n as f64 - 1.0) + span / 2.0).to_radians();
    let rj = (r0 + CI_RI) / 2.0;
    adds.push(jar(cfg, rj * ak.cos(), rj * ak.sin(), CI_ZL - rise * n as f64 - 0.1, 1.5, 3.4, true));
    // the water: ripple rings on the floor, centerd off the stairs
    adds.push(water(cfg, -9.0, 5.0, -2.0, 11.0, CI_ZW, rng, 3));
    // tide mark: a slightly proud band round the wall above the water
    let tm = &cyl(0.0, 0.0, CI_ZW + 3.0, CI_RI + 0.05, 0.6, sg) - &cyl(0.0, 0.0, CI_ZW, CI_RI - 0.3, 5.0, sg);
    adds.push(tm);
    adds
}

/// Outside flight from the sand up to the threshold, with low cheek walls.
fn ci_steps_out(cfg: &Cfg) -> Manifold {
    let n = 5;
    let rise = (CI_ZL - PH) / n as f64;
    let run = 1.9;
    let w = 6.0;
    // where the flight meets the drum
    let yd = -(CI_R - 0.6);
    let mut parts: Vec<Manifold> = Vec::new();
    for k in 0..n {
        let zt = PH + rise * (k as f64 + 1.0);
        let ya = yd - (n - k) as f64 * run;
        parts.push(bx(-w, w, ya, yd + 1.0, PH - 0.3, zt));
    }
    let cw = cfg.pick(1.2, 1.4);
    for sx in [-1.0, 1.0] {
        let [xa, xb] = minmax(sx * w, sx * (w + cw));
        let ya = yd - n as f64 * run;
        let cheek = hull(&[bx(xa, xb, ya, ya + 0.01, PH - 0.3, PH + 1.6), bx(xa, xb, yd - 0.5, yd + 1.0, PH - 0.3, CI_ZL + 2.4)]);
        parts.push(cheek);
    }
    union(&parts)
}

fn ci_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let sg = cfg.seg(160);
    let drum = cyl(0.0, 0.0, PH - 0.3, CI_R, CI_ZT - PH + 0.3, sg);
    let cav = cyl(0.0, 0.0, CI_ZW, CI_RI, CI_ZT, sg);
    let plinth = union(&[cyl(0.0, 0.0, PH - 0.3, CI_R + 0.9, 2.6, sg), cone(0.0, 0.0, PH + 2.29, CI_R + 0.9, CI_R, 0.9, sg)]);
    let lipm = ring_lip(cfg, CI_RI, CI_ZT, 0.0, Some(sg as f64));
    let (adds, cuts) = (vec![plinth], course_grooves(cfg, CI_R, PH + 3.2, CI_ZT - 1.0, rng, 2.6));
    let beams = beam_ring(cfg, CI_R, CI_ZT - 2.4, 14, rng, [[0.0, 16.0], [90.0, 18.0], [270.0, 18.0]]);
    let (mut vt_adds, mut vt_cuts) = (Vec::new(), Vec::new());
    for sx in [-1.0, 1.0] {
        let [a, c] = vent_tower(cfg, sx);
        vt_adds.extend(a);
        vt_cuts.extend(c);
    }
    let [dcut, dframe] = ci_door(cfg);
    // outside steps and the threshold lead in; the door cut runs through drum, plinth and frame
    let shell = &(&(&diff(&union(&[vec![drum], adds].concat()), &[cuts, vec![cav.clone()]].concat()) + &lipm)
        + &diff(&dframe, &[cav]))
        + &beams;
    let shell = diff(&shell, &[dcut]);
    let interior = ci_interior(cfg, rng);
    let bodies = [-1.0, 1.0]
        .into_iter()
        .map(|sx| rbox(cfg, sx * CI_VX - CI_VH, sx * CI_VX + CI_VH, -CI_VH, CI_VH, PH - 0.3, CI_VZ, 0.8))
        .collect::<Vec<_>>();
    let house = diff(&union(&[vec![shell], bodies, vt_adds, interior, vec![ci_steps_out(cfg)]].concat()), &vt_cuts);
    house.translate(0.0, CI_Y, 0.0)
}

/// Small date palm in the back corner: a leaning trunk of stacked, slightly flared drums (leaf-scar
/// rings), a crown of seven drooping fronds and a cluster of dates under them.
fn palm(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    let top = v(x - 1.2, y - 1.0, PH + 24.0);
    let base = v(x, y, PH - 0.3);
    let n = 9;
    for k in 0..n {
        let a = base + (top - base) * k as f64 / n as f64;
        let b = base + (top - base) * (k + 1) as f64 / n as f64;
        let r0 = 1.5 - 0.5 * k as f64 / n as f64;
        let seg = cylinder((b - a).len() + 0.1, r0 * 0.85, r0, cfg.seg(16));
        let d = b - a;
        let tilt = (d[2] / d.len()).acos().to_degrees();
        let az = d[1].atan2(d[0]).to_degrees();
        parts.push(at(&seg.rotate(0.0, tilt, 0.0).rotate(0.0, 0.0, az), a));
    }
    // root flare in the sand
    parts.push(cone(x, y, PH - 0.3, 2.4, 1.5, 1.0, cfg.seg(16)));
    let ft = cfg.pick(0.45, 0.62);
    for j in 0..7 {
        let az = (360.0 * j as f64 / 7.0 + rng.uniform(-10.0, 10.0)).to_radians();
        let l = rng.uniform(4.6, 5.4);
        let mut pts: Vec<V3> = Vec::new();
        for t in linspace(0.0, 1.0, 6) {
            pts.push(top + v(az.cos() * l * t, az.sin() * l * t, 1.8 * t - 4.2 * t * t + 0.4));
        }
        let mut blobs: Vec<Manifold> = Vec::new();
        for (t, p) in linspace(0.0, 1.0, 6).zip(pts.iter().copied()) {
            let w = 1.3 - 0.75 * t;
            blobs.push(at(&sphere(1.0, 12).scale(w, w, ft), p));
        }
        for (a, b) in blobs.windows(2).map(|w| (&w[0], &w[1])) {
            parts.push(hull(&[a.clone(), b.clone()]));
        }
    }
    parts.push(at(&sphere(1.4, 16), top + v(0.0, 0.0, 0.3)));
    for j in 0..5 {
        let az = (72.0 * j as f64 + 20.0).to_radians();
        parts.push(at(&sphere(cfg.pick(0.5, 0.6), 10), top + v(1.1 * az.cos(), 1.1 * az.sin(), -1.3)));
    }
    union(&parts)
}

/// Water-carrier's yoke resting across the rims of two wooden buckets on the sand, with the rope
/// loops from its ends to the bucket handles.
fn yoke(cfg: &Cfg, x: f64, y0: f64, y1: f64) -> Manifold {
    let w = cfg.pick(0.6, 1.0);
    let mut parts: Vec<Manifold> = Vec::new();
    for y in [y0, y1] {
        let b = &cone(x, y, PH - 0.1, 1.3, 1.55, 2.6, 24) - &cyl(x, y, PH + 0.7, 1.55 - w, 3.0, 24);
        parts.extend([b, cyl(x, y, PH + 0.4, 1.4, cfg.pick(0.4, 0.7), 24), cyl(x, y, PH + 1.8, 1.55, cfg.pick(0.4, 0.7), 24)]);
        // water in it
        parts.push(cyl(x, y, PH + 0.7, 1.55 - w + 0.05, 1.3, 24));
    }
    let zy = PH + 2.9;
    parts.push(rod(v(x, y0 - 1.6, zy), v(x, y1 + 1.6, zy), cfg.r_haft(0.6), cfg.seg(12)));
    let rr = cfg.r_haft(0.4);
    for [y, s] in [[y0, -1.0], [y1, 1.0]] {
        parts.push(rod(v(x, y + s * 1.2, zy), v(x - 1.1, y, PH + 2.4), rr, cfg.seg(8)));
        parts.push(rod(v(x, y + s * 1.2, zy), v(x + 1.1, y, PH + 2.4), rr, cfg.seg(8)));
    }
    union(&parts)
}

fn ci_lid(cfg: &Cfg) -> Manifold {
    let sg = cfg.seg(160);
    let z0 = CI_ZT;
    let th = 2.2;
    let slab = cyl(0.0, 0.0, z0, CI_RL, th, sg);
    // 45-degree drip molding round the rim
    let mould = cone(0.0, 0.0, z0 + th - 0.01, CI_RL, CI_RL - 0.8, 0.8, sg);
    let groove = ring_lip(cfg, CI_RI, z0, lip_gap(cfg), Some(sg as f64));
    let zb = z0 + th + 0.7;
    let (dome, _) = drum_dome(cfg, 0.0, 0.0, zb, CI_RL - 2.4, 1.6, 0.42, 0, 0.9);
    // four small vent cowls on the dome shoulder, open to the front and back
    let mut cowls: Vec<Manifold> = Vec::new();
    let rd = CI_RL - 2.4;
    for j in 0..4 {
        let a = 45.0 + 90.0 * j as f64;
        let rc = rd * 0.62;
        let zc = zb + 1.6 + rd * 0.42 * (1.0 - (rc / rd).powi(2)).max(0.0).sqrt() - 0.6;
        let mut c =
            union(&[cyl(0.0, -rc, zc - 1.5, 1.6, 3.4, cfg.seg(24)), sphere(1.6, cfg.seg(24)).translate(0.0, -rc, zc + 1.9)]);
        if !cfg.fdm {
            c = &c - &cyl_y(0.0, zc + 1.0, 0.6, -rc - 2.0, -rc + 2.0, cfg.seg(16));
        }
        cowls.push(c.rotate(0.0, 0.0, a));
    }
    let lid = diff(&union(&[vec![slab, mould, dome], cowls].concat()), &[groove]);
    lid.translate(0.0, CI_Y, 0.0)
}

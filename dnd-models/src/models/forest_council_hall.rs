//! Root Council Hall (3x3). Pieces: base, canopy.
use crate::geom::{linspace, modulo, v, V3};
use crate::kits::forest::{grove_plate, lancet_prism, rock, toadstool, PH};
use crate::kits::village::{
    arange, bx, chain, cone, cyl, diff, hull, make_room, revolve, rod, section, sphere, union, CLEAR, G, T,
};
use crate::kits::village_organic::{bark_trunk, buttress_roots, leaf, leaf_shingle_cone};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// hall wall outer radius
const R_W: f64 = 29.5;
/// inner radius
const R_IN: f64 = 27.1;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(319);
    let hx = 1.5 * G - 0.2;
    // wall top
    let z_w = PH + 36.0;
    let sg = cfg.seg(128);
    let wall = &cyl(0.0, 0.0, PH - 0.2, R_W, z_w - PH + 0.2, sg) - &cyl(0.0, 0.0, PH - 1.0, R_IN, 60.0, sg);
    // wood grain on the outer face: vertical ridges 0.35 proud
    let rr = cfg.pick(0.45, 0.55);
    let mut grain: Vec<Manifold> = Vec::new();
    for k in 0..64 {
        let a = 2.0 * PI * (k as f64 + rng.uniform(-0.3, 0.3)) / 64.0;
        let (za, zb) = (PH + rng.uniform(0.5, 4.0), z_w - rng.uniform(1.0, 6.0));
        let pts = linspace(za, zb, 8)
            .map(|z| {
                v(
                    (R_W + 0.35 - rr) * (a + 0.03 * (z * 0.3 + k as f64).sin()).cos(),
                    (R_W + 0.35 - rr) * (a + 0.03 * (z * 0.3 + k as f64).sin()).sin(),
                    z,
                )
            })
            .collect::<Vec<_>>();
        grain.push(chain(&pts, &[rr], cfg.seg(8)));
    }
    // eight root pillars between the bays; the front bay is centerd on -90 degrees
    let pillar_angs = (0..8).map(|k| -90.0 + 22.5 + 45.0 * k as f64).collect::<Vec<_>>();
    let pillars = pillar_angs.iter().copied().map(|a| root_pillar(cfg, a, z_w)).collect::<Vec<_>>();
    // FDM: no rib over the front bay; the door cut pares its crown to a 0.15 mm cap over the lancet head (#508)
    let arches = pillar_angs
        .iter()
        .copied()
        .filter(|&a| !(cfg.fdm && (modulo(a, 360.0) - 247.5).abs() < 1.0))
        .map(|a| root_arch(cfg, a, a + 45.0, PH + 17.0, z_w - 5.5, R_W + 0.7, 18))
        .collect::<Vec<_>>();
    // wall-top band: a root ring capping the wall
    let band = &cyl(0.0, 0.0, z_w - 3.0, R_W + 0.6, 2.3, sg) - &cyl(0.0, 0.0, z_w - 3.0, R_IN, 5.0, sg);
    // openings: lancet door at the front (16 wide, 32 tall) and four lancet windows
    let mut cuts = vec![radial_cut(16.0, 32.0, PH + 0.4, -90.0, R_W, R_IN - 1.0, R_W + 4.0)];
    for a in [0.0, 180.0, 45.0, 135.0] {
        cuts.push(radial_cut(7.0, 13.0, PH + 15.0, a, R_W, R_IN - 1.0, R_W + 4.0));
    }
    // window sills: short root ledges under each window (45-degree undersides)
    let mut sills: Vec<Manifold> = Vec::new();
    for a in [0.0_f64, 180.0, 45.0, 135.0] {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        sills.push(hull(&[
            sphere(1.0, cfg.seg(12)).scale(1.2, 1.2, 1.2).translate(
                (R_W + 0.9) * c + 3.0 * s,
                (R_W + 0.9) * s - 3.0 * c,
                PH + 14.4,
            ),
            sphere(1.0, cfg.seg(12)).scale(1.2, 1.2, 1.2).translate(
                (R_W + 0.9) * c - 3.0 * s,
                (R_W + 0.9) * s + 3.0 * c,
                PH + 14.4,
            ),
        ]));
    }
    let shell = diff(&union(&[vec![wall, band], grain, arches, sills].concat()), &cuts);
    let (floor, zf) = ring_floor(cfg, &mut rng);
    // door threshold root across the doorway
    let sill = rod(v(-7.0, -R_W + 0.3, PH + 0.3), v(7.0, -R_W + 0.3, PH + 0.3), 1.0, cfg.seg(12));
    let table = council_table(cfg, &mut rng);
    let thrones = [
        vec![throne(cfg, 90.0, 17.5, 1.15)],
        [145.0, 35.0, -150.0, -30.0].into_iter().map(|a| throne(cfg, a, 16.5, 1.0)).collect::<Vec<_>>(),
    ]
    .concat();
    let thrones = thrones.iter().map(|t| t.translate(0.0, 0.0, zf - PH)).collect::<Vec<_>>();
    // path stones to the door and a few toadstools by the roots
    let path = [[0.5, -34.5, 2.6, 1.8, 10.0], [-1.2, -37.0, 2.2, 1.4, -15.0]]
        .into_iter()
        .map(|[x, y, rx, ry, yaw]| rock(cfg, x, y, PH - 0.3, rx, ry, 1.0, &mut rng, yaw))
        .collect::<Vec<_>>();
    let shrooms = vec![
        toadstool(cfg, -33.5, -24.0, PH - 0.2, 2.2, 1.6),
        toadstool(cfg, -31.5, -27.0, PH - 0.2, 1.5, 1.1),
        toadstool(cfg, 33.0, 26.0, PH - 0.2, 2.4, 1.6),
        toadstool(cfg, 26.0, -33.0, PH - 0.2, 1.8, 1.3),
    ];
    let keep = vec![[0.0, 0.0, 37.5], [-33.0, -25.0, 3.0], [33.0, 26.0, 2.5], [26.0, -33.0, 2.0]];
    let plate = grove_plate(cfg, hx, hx, &mut rng, &keep, 20.0, 14.0);
    let base = &union(&[vec![plate, shell, floor, sill, table], pillars, thrones, path, shrooms].concat())
        ^ &bx(-hx, hx, -hx, hx, 0.0, 200.0);
    // canopy: 45-degree cone of leaf shingles, ring lip inside the wall, bud finial
    let p = 45.0_f64.to_radians();
    let tp = p.tan();
    let tv = T / p.cos();
    let r_e = R_W + 3.5;
    let z_u = |r: f64| -> f64 { z_w + (R_W - r) * tp };
    // blunt eave: short horizontal soffit instead of a knife edge
    let sf = cfg.pick(0.9, 1.4);
    // eave soffit (lowest point of the canopy)
    let z_e = z_u(r_e) + sf;
    let prof = vec![[0.0, z_u(0.0)], [r_e - sf / tp, z_e], [r_e, z_e], [r_e, z_u(r_e) + tv], [0.0, z_u(0.0) + tv]];
    let mut cone_ = revolve(&section(&prof), cfg.seg(128));
    if cone_.volume() <= 0.0 {
        cone_ = revolve(&section(&prof.iter().rev().cloned().collect::<Vec<_>>()), cfg.seg(128));
    }
    let (r_lo, r_hi) = (R_IN - CLEAR - 1.6, R_IN - CLEAR);
    let lip = &cyl(0.0, 0.0, z_e, r_hi, z_u(r_lo) - z_e + 1.5, sg) - &cyl(0.0, 0.0, z_e - 1.0, r_lo, 80.0, sg);
    let lip = &lip
        - &revolve(
            &section(&[[0.0, z_u(0.0) + tv], [r_e + 5.0, z_u(r_e + 5.0) + tv], [r_e + 5.0, 200.0], [0.0, 200.0]]),
            cfg.seg(128),
        );
    let leaves = leaf_shingle_cone(cfg, r_e, &(|r: f64| z_u(r) + tv), &mut rng, 45.0, 6.2, 3.8, 3.3, 5.0);
    let z_top = z_u(0.0) + tv;
    let bud = sphere(1.0, cfg.seg(24)).scale(4.6, 4.6, 4.4).translate(0.0, 0.0, z_top - 1.2);
    let sprout = chain(
        &[v(0.0, 0.0, z_top + 1.5), v(0.6, 0.3, z_top + 4.5), v(1.8, 0.6, z_top + 6.5), v(3.2, 0.4, z_top + 7.2)],
        &[1.1, 0.9, 0.75, 0.65],
        cfg.seg(12),
    );
    let sprout_leaves =
        vec![leaf(cfg, v(1.0, 0.4, z_top + 4.0), 150.0, 30.0, 2.6), leaf(cfg, v(2.4, 0.5, z_top + 6.8), 10.0, 30.0, 2.4)];
    let canopy =
        &union(&[vec![cone_, lip, bud, sprout], leaves, sprout_leaves].concat()) ^ &bx(-hx, hx, -hx, hx, z_e - 0.01, 300.0);
    let mut pieces = vec![("base", base.clone()), ("canopy", canopy)];
    make_room(&mut pieces, "base", "canopy", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Giant root hugging the hall wall at angle ang (degrees): flared, buttressed foot on the plate,
/// rising against the wall to z_top, with bark ridges.
fn root_pillar(cfg: &Cfg, ang: f64, z_top: f64) -> Manifold {
    let (c, s) = (ang.to_radians().cos(), ang.to_radians().sin());
    let prof = vec![
        [36.0, PH - 0.2, 2.6],
        [34.0, PH + 2.5, 3.2],
        [32.2, PH + 8.0, 2.9],
        [31.3, PH + 16.0, 2.6],
        [31.0, PH + 26.0, 2.4],
        [30.9, z_top - 4.0, 2.2],
    ];
    let pts = prof.iter().copied().map(|[r, z, _]| v(r * c, r * s, z)).collect::<Vec<_>>();
    let rs = prof.iter().copied().map(|[_, _, w]| w).collect::<Vec<_>>();
    let mut parts = vec![chain(&pts, &rs, cfg.seg(20))];
    // bark ridges up the outer face
    let rr = cfg.r_haft(0.5);
    for da in [-0.6_f64, 0.0, 0.6] {
        let mut rp: Vec<V3> = Vec::new();
        for [r, z, w] in prof[1..].iter().copied() {
            let off = w - rr + 0.35;
            let aa = ang.to_radians() + da * (w / r);
            rp.push(v((r + off * da.cos()) * aa.cos(), (r + off * da.cos()) * aa.sin(), z));
        }
        parts.push(chain(&rp, &[rr], cfg.seg(12)));
    }
    // two buttress roots splaying sideways from the foot
    for side in [-1.0, 1.0] {
        let a2 = (ang + side * 14.0).to_radians();
        let tip = sphere(1.0, cfg.seg(16)).scale(1.4, 1.4, 0.8).translate(37.0 * a2.cos(), 37.0 * a2.sin(), PH - 0.1);
        let root = sphere(1.6, cfg.seg(16)).translate(33.0 * c, 33.0 * s, PH + 3.5);
        parts.push(hull(&[root, tip]));
    }
    union(&parts)
}

/// Pointed root rib running round the wall face from angle a0 to a1 (degrees): springs at zs at both
/// ends and rises to z_apex at mid-bay (z = zs + H (1 - |u|)^0.55, a pointed crown).
fn root_arch(cfg: &Cfg, a0: f64, a1: f64, zs: f64, z_apex: f64, r: f64, n: usize) -> Manifold {
    let (mut pts, mut rs) = (Vec::new(), Vec::new());
    for t in linspace(0.0, 1.0, n) {
        let u = 2.0 * t - 1.0;
        let a = (a0 + (a1 - a0) * t).to_radians();
        let z = zs + (z_apex - zs) * (1.0 - u.abs()).powf(0.55);
        pts.push(v(r * a.cos(), r * a.sin(), z));
        rs.push(1.25 + 0.6 * u.abs());
    }
    chain(&pts, &rs, cfg.seg(16))
}

/// Lancet opening cut radially through a round wall: the outline is w wide at radius r_ref and scales
/// with the radius, so the jambs are radial planes and leave no thin wedges. ang: direction (degrees from
/// +X) the opening faces.
fn radial_cut(w: f64, h: f64, z0: f64, ang: f64, r_ref: f64, r0: f64, r1: f64) -> Manifold {
    let a = lancet_prism(w * r0 / r_ref, h, z0, -r0 - 0.01, -r0);
    let b = lancet_prism(w * r1 / r_ref, h, z0, -r1, -r1 + 0.01);
    hull(&[a, b]).rotate(0.0, 0.0, ang + 90.0)
}

/// Hall floor: a disc 0.6 mm proud of the plate carved as the top of a felled stump, with growth-ring
/// grooves and three radial checks.
fn ring_floor(cfg: &Cfg, rng: &mut Rng) -> (Manifold, f64) {
    let sg = cfg.seg(96);
    let zf = PH + 0.6;
    let floor = cyl(0.0, 0.0, PH - 0.2, R_IN + 0.2, zf - PH + 0.2, sg);
    let (gw, gd) = (cfg.pick(0.6, 1.0), cfg.fdm_min(0.3, 0.45));
    let mut cuts: Vec<Manifold> = Vec::new();
    for r in arange(4.0, R_IN - 1.5, 3.1) {
        cuts.push(
            &cyl(0.0, 0.0, zf - gd, r + gw / 2.0 + rng.uniform(-0.1, 0.1), 1.0, sg)
                - &cyl(0.0, 0.0, zf - 1.0, r - gw / 2.0, 3.0, sg),
        );
    }
    for a in [25.0, 150.0, 260.0] {
        cuts.push(bx(-gw / 2.0, gw / 2.0, 10.0, R_IN - 2.0, zf - gd, zf + 1.0).rotate(0.0, 0.0, a));
    }
    (diff(&floor, &cuts), zf)
}

/// Round council table: a stump pedestal with root feet and a 45-degree flared top (radius 9.0 mm,
/// top at PH + 12) cut with growth-ring grooves and a sunk leaf inlay.
fn council_table(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let sg = cfg.seg(64);
    let zt = PH + 12.0;
    let (rt, rp) = (9.0, 3.4);
    let ped = bark_trunk(
        cfg,
        0.0,
        0.0,
        PH - 0.2,
        zt - (rt - rp) - 0.5,
        &(|z: f64| rp + 1.2 * (-(z - PH) / 1.8).exp()),
        rng,
        8,
        Some([PH + 1.0, zt - 6.0]),
    );
    let feet = buttress_roots(cfg, 0.0, 0.0, rp, &[20.0, 140.0, 260.0], rng, PH + 3.0, 3.0, 2.0);
    let top = union(&[cone(0.0, 0.0, zt - (rt - rp) - 0.6, rp, rt, rt - rp + 0.01, sg), cyl(0.0, 0.0, zt - 0.6, rt, 0.6, sg)]);
    let (gw, gd) = (cfg.pick(0.6, 1.0), cfg.fdm_min(0.35, 0.6));
    let grooves = [2.6, 4.9, 7.4]
        .into_iter()
        .map(|r| &cyl(0.0, 0.0, zt - gd, r + gw / 2.0, 1.0, sg) - &cyl(0.0, 0.0, zt - 1.0, r - gw / 2.0, 3.0, sg))
        .collect::<Vec<_>>();
    let inlay = sphere(1.0, cfg.seg(20)).scale(1.9, 0.9, 1.0).translate(0.0, 0.0, zt);
    let crack = bx(-0.3, 0.3, 2.0, 8.0, zt - gd, zt + 1.0).rotate(0.0, 0.0, 35.0);
    diff(&union(&[ped, feet, top]), &[grooves, vec![inlay, crack]].concat())
}

/// Carved throne seat on the floor at radius rad, angle ang (degrees), facing the hall center.
/// Seat block, a tall back with a lancet head, a sunk lancet panel carrying a raised leaf, root-scroll
/// arms on front posts, and root feet at the back.
fn throne(cfg: &Cfg, ang: f64, rad: f64, scale: f64) -> Manifold {
    let (sw, sd, zs) = (7.0 * scale, 6.0, PH + 7.5);
    let hb = if scale <= 1.0 { 20.0 } else { 24.0 };
    let seat = bx(-sw / 2.0, sw / 2.0, -sd / 2.0, sd / 2.0, PH - 0.2, zs);
    // back: lancet-topped slab, 2.0 mm thick, behind the seat
    let (yb0, yb1) = (sd / 2.0 - 0.4, sd / 2.0 + 2.0);
    let back = lancet_prism(sw, hb, PH - 0.2, yb0, yb1);
    // carving on the front face: sunk lancet panel 0.6 deep with a raised leaf in it
    let dp = cfg.fdm_min(0.6, 1.0);
    let panel = lancet_prism(sw - 2.6, hb - zs - 3.2 + PH, zs + 1.4, yb0 - 1.0, yb0 + dp);
    let lz = zs + (hb + PH - zs) * 0.48;
    let leaf = sphere(1.0, cfg.seg(20)).scale(1.3 * scale, 0.5, 3.4 * scale).translate(0.0, yb0 + dp, lz);
    let leaf = &leaf ^ &bx(-5.0, 5.0, yb0 - 0.3, yb0 + dp + 0.1, 0.0, 100.0);
    let vein = bx(-cfg.pick(0.2, 0.35), cfg.pick(0.2, 0.35), yb0 - 1.0, yb0 + 0.25, lz - 2.6 * scale, lz + 2.6 * scale);
    // crest knob on the apex
    let knob = sphere(1.2 * scale, cfg.seg(16)).translate(0.0, (yb0 + yb1) / 2.0, PH - 0.2 + hb + 0.4);
    // arms: rods from the back to front posts ending in scroll knobs
    let mut arms: Vec<Manifold> = Vec::new();
    let ra = cfg.r_haft(0.8);
    let za = zs + 3.4;
    for sx in [-1.0, 1.0] {
        let x = sx * (sw / 2.0 + 0.2);
        arms.push(rod(v(x, yb0 + 0.5, za), v(x, -sd / 2.0 + 0.6, za), ra, cfg.seg(12)));
        arms.push(rod(v(x, -sd / 2.0 + 0.6, zs - 0.5), v(x, -sd / 2.0 + 0.6, za), ra, cfg.seg(12)));
        arms.push(sphere(ra * 1.5, cfg.seg(16)).translate(x, -sd / 2.0 + 0.3, za + 0.2));
    }
    // root feet splaying back from the base of the back
    let mut feet: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        let a = sphere(1.3, cfg.seg(12)).translate(sx * sw * 0.35, yb1 - 0.4, PH + 2.0);
        let b = sphere(1.0, cfg.seg(12)).scale(1.0, 1.0, 0.6).translate(sx * sw * 0.5, yb1 + 2.0, PH - 0.1);
        feet.push(hull(&[a, b]));
    }
    let th = diff(&union(&[vec![seat, back, knob], arms, feet].concat()), &[panel, vein]);
    let th = union(&[th, leaf]);
    // local front is -Y; turn so it faces the center
    let face = ang + 180.0;
    th.rotate(0.0, 0.0, face - 270.0).translate(rad * ang.to_radians().cos(), rad * ang.to_radians().sin(), 0.0)
}

//! Hidden sea cave, 2x2. A stratified rock outcrop fills the back of the tile with low rock wings
//! running forward on both sides of a small cove; an irregular arched mouth 30 mm clear above the
//! water opens into a chamber. Inside, a water channel runs in from the mouth along the west wall to
//! a rock ledge 7 mm up, where a hidden plank landing stage on piles (with a mooring post and a
//! ladder down to the water) serves a small rowing boat. Contraband stands on the ledge: barrels (one
//! with a lantern), stacked crates, a rope coil and a tarpaulin-covered pile. Two sea rocks with swash
//! stand in the cove. Pieces: base (water, rock to 38 mm, everything inside) and a removable cliff top
//! whose underside groove locates on a lip round the chamber.
use crate::geom::v;
use crate::kits::coast::{rowing_boat, stone, wash};
use crate::kits::desert::{lip, lip_gap};
use crate::kits::swamp::{WATER, coil, crate_box, lantern, water_plate};
use crate::kits::village::{G, arange, bx, cyl, diff, hull, rod, sphere, union};
use crate::kits::village_base::barrel;
use crate::mesh::largest;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// rock ledge (landing) floor inside the cave
const SC_LZ: f64 = 7.0;
/// split height between the base and the removable cliff top
const SC_ZS: f64 = 38.0;
/// chamber plan box (the lid lip runs round it at the split)
const SC_CH: [f64; 4] = [-16.0, 16.0, -1.0, 17.2];
/// the water channel runs inside x < SC_CHX; the ledge lies east of it
const SC_CHX: f64 = -3.0;
/// plate half-size
const SC_HP: f64 = G - 0.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 271;
    let mut rng = Rng::new(seed);
    let water = water_plate(cfg, 2.0, 2.0, &mut rng, &[], None, &[]);
    let rock = cave_rock(cfg, &mut rng);
    let chamber = chamber_cut();
    let mouth = mouth_cut(cfg);
    let rock = &diff(&rock, &[chamber, mouth.clone()]) + &(&chamber_bulges(cfg, &mut rng) - &mouth);
    let [cx0, cx1, cy0, cy1] = SC_CH;
    let base_rock = largest(&rock ^ &bx(-50.0, 50.0, -50.0, 50.0, -1.0, SC_ZS));
    let top_rock = largest(&rock ^ &bx(-50.0, 50.0, -50.0, 50.0, SC_ZS, 90.0));
    let lipm = lip(cfg, cx0, cx1, cy0, cy1, SC_ZS, 0.0);
    let groove = lip(cfg, cx0, cx1, cy0, cy1, SC_ZS, lip_gap(cfg));
    // the lid closes the chamber: a slab over the chamber opening, joined to the rock round it
    let cap = bx(cx0 - 0.5, cx1 + 0.5, cy0 - 0.5, cy1 + 0.5, SC_ZS, SC_ZS + 3.0);
    let top = diff(&union(&[top_rock, cap]), &[groove]);
    let boat = rowing_boat(cfg, 15.0, 6.2, 3.2, false).rotate(0.0, 0.0, 90.0).translate(-9.4, 7.0, WATER - 0.8);
    let inside = vec![landing_stage(cfg), contraband(cfg), boat];
    let base = &union(&[vec![water, base_rock, lipm, sea_rocks(cfg, &mut rng)], inside].concat()) ^ &bx(-G, G, -G, G, 0.0, 100.0);
    Ok(Built { pieces: vec![("base", base), ("cliff", top)], info: Vec::new() })
}

/// Angular rock slab: hull of six jittered, randomly tilted small boxes in a box of half-size
/// rx, ry, rz, so faces break at irregular angles like weathered bedrock.
fn slab(cx: f64, cy: f64, cz: f64, rx: f64, ry: f64, rz: f64, rng: &mut Rng, yaw: f64) -> Manifold {
    let mut pts = Vec::new();
    for _ in 0..6 {
        let (a, b, c) = (rx * rng.uniform(0.25, 0.45), ry * rng.uniform(0.25, 0.45), rz * rng.uniform(0.3, 0.5));
        let q = bx(-a, a, -b, b, -c, c).rotate(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), rng.uniform(0.0, 90.0));
        pts.push(q.translate(
            rng.uniform(-1.0, 1.0) * (rx - a),
            rng.uniform(-1.0, 1.0) * (ry - b),
            rng.uniform(-1.0, 1.0) * (rz - c),
        ));
    }
    hull(&pts).rotate(0.0, 0.0, yaw).translate(cx, cy, cz)
}

/// Stratified rock mass over the plan box x0..x1, y0..y1 up to z_top: a core with rounded rubble
/// boulders bedded along each chosen face in tiers about `tier` mm high, each tier set back `step` mm
/// so the face reads as weathered bedding planes, and flattened slabs strewn over the top.
fn crag(
    cfg: &Cfg,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    z_top: f64,
    rng: &mut Rng,
    faces: &[&'static str],
    tier: f64,
    step: f64,
    split: Option<f64>,
    lim: f64,
) -> Manifold {
    let mut st = Vec::new();
    let mut core = Vec::new();
    let mut k = 0.0;
    let mut z = 0.4;
    while z < z_top - 1.0 {
        let mut rz = (tier * rng.uniform(0.42, 0.55)).min((z_top - z) / 2.0 + 0.4).max(1.4);
        let zn = match split {
            // end a tier just under the split: no stone straddles it
            Some(q) if z < q - 0.5 && z + 2.0 * rz * 0.88 > q - 2.0 => {
                rz = (q - z) / 2.0 - 0.15;
                q
            }
            _ => z + 2.0 * rz * 0.88,
        };
        let sb = k * step;
        let set = |face: &str| if faces.contains(&face) { sb } else { 0.0 };
        core.push(bx(
            x0 + set("left"),
            x1 - set("right"),
            y0 + set("front"),
            y1 - set("back"),
            if k == 0.0 { 0.0 } else { z - 0.2 },
            if zn >= z_top - 1.0 { z_top } else { zn },
        ));
        for face in faces.iter().copied() {
            let a0;
            let a1;
            if matches!(face, "front" | "back") {
                (a0, a1) = (x0 + sb, x1 - sb);
            } else {
                (a0, a1) = (y0 + sb, y1 - sb);
            }
            let mut u = a0 - rng.uniform(0.0, 3.0);
            while u < a1 + 2.0 {
                let ru = rng.uniform(3.2, 7.0);
                let rn = rng.uniform(cfg.pick(1.5, 2.1), 2.6);
                let c = u + ru;
                let off = sb - rn * 0.1;
                let p;
                if face == "front" {
                    p = [c, y0 + off, ru, rn];
                } else if face == "back" {
                    p = [c, y1 - off, ru, rn];
                } else if face == "left" {
                    p = [x0 + off, c, rn, ru];
                } else {
                    p = [x1 - off, c, rn, ru];
                }
                // no slivers cut by the plate edge
                if p[0].abs() + p[2] * 0.75 <= lim && p[1].abs() + p[3] * 0.75 <= lim {
                    let yaw = rng.uniform(-8.0, 8.0);
                    st.push(slab(p[0], p[1], z + rz, p[2], p[3], rz, rng, yaw));
                }
                u += 2.0 * ru * rng.uniform(0.7, 0.85);
            }
        }
        z = zn;
        k += 1.0;
    }
    let core = union(&core);
    for _ in 0..((x1 - x0) * (y1 - y0) / 60.0) as i64 {
        let r = rng.uniform(2.5, 4.5);
        st.push(slab(
            rng.uniform(x0 + 2.0, x1 - 2.0),
            rng.uniform(y0 + 2.0, y1 - 2.0),
            z_top - 0.8,
            r,
            r * 0.8,
            rng.uniform(1.5, 2.2),
            rng,
            0.0,
        ));
    }
    union(&[vec![core], st].concat())
}

/// The whole rock outcrop (before the chamber and mouth are cut), clipped to the plate: the main
/// crag across the back of the tile and two lower wings running forward round the cove.
fn cave_rock(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let m = SC_HP - 2.8;
    let main = crag(cfg, -m, m, -7.0, m, 47.0, rng, &["front", "right", "back", "left"], 5.0, 0.3, Some(SC_ZS), G - 0.2);
    let wl = crag(cfg, -m, -17.0, -m, -5.0, 24.0, rng, &["front", "right", "left"], 5.0, 0.3, None, G - 0.2);
    let wr = crag(cfg, 18.5, m, -m + 3.0, -5.0, 17.0, rng, &["front", "left", "right"], 5.0, 0.3, None, G - 0.2);
    let clip = bx(-SC_HP, SC_HP, -SC_HP, SC_HP, -0.5, 80.0);
    &union(&[main, wl, wr]) ^ &clip
}

/// Cave chamber: straight-sided through the split (so the lid lifts off it), its floor the ledge at
/// SC_LZ, with the water channel cut down to the water along the west and out through the mouth.
/// Rock bulges are added back inside afterwards (_chamber_bulges).
fn chamber_cut() -> Manifold {
    let [cx0, cx1, cy0, cy1] = SC_CH;
    let ch = bx(cx0, cx1, cy0, cy1, SC_LZ, SC_ZS + 1.0);
    let chan = union(&[
        bx(cx0, SC_CHX, cy0, cy1 - 3.0, WATER, SC_LZ + 1.0),
        bx(-14.0, SC_CHX, -SC_HP - 1.0, cy0 + 1.0, WATER, SC_LZ + 1.0),
    ]);
    &ch + &chan
}

/// Boulders bulging from the chamber walls below the split, so the cave walls are rough.
fn chamber_bulges(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [cx0, cx1, cy0, cy1] = SC_CH;
    let mut st = Vec::new();
    for z in [SC_LZ + 2.5, SC_LZ + 9.0, SC_LZ + 15.5, SC_LZ + 21.5] {
        for x in arange(cx0 + 3.0, cx1 - 2.0, 6.5) {
            st.push(slab(
                x + rng.uniform(-1.0, 1.0),
                cy1 + 0.4,
                z,
                rng.uniform(2.4, 3.4),
                cfg.pick(1.6, 2.3),
                rng.uniform(2.2, 3.0),
                rng,
                0.0,
            ));
        }
        for y in arange(cy0 + 4.0, cy1 - 2.0, 6.5) {
            for xs in [cx0 - 0.4, cx1 + 0.4] {
                st.push(slab(
                    xs,
                    y + rng.uniform(-1.0, 1.0),
                    z,
                    cfg.pick(1.6, 2.3),
                    rng.uniform(2.4, 3.4),
                    rng.uniform(2.2, 3.0),
                    rng,
                    0.0,
                ));
            }
        }
    }
    let keep = bx(cx0 - 3.0, cx1 + 3.0, cy0 + 1.5, cy1 + 3.0, SC_LZ - 0.5, SC_ZS);
    &union(&st) ^ &keep
}

/// Cave mouth through the front rock: an irregular arch over the channel and the end of the
/// ledge, 30 mm clear above the water, its crown below the split so a rock lintel stays on the base.
fn mouth_cut(cfg: &Cfg) -> Manifold {
    let s = sphere(1.0, cfg.seg(14));
    let prof = vec![[9.0, 1.0, -5.0, WATER], [8.6, 1.0, -4.5, 18.0], [6.5, 3.5, -5.5, 28.5], [3.0, 2.0, -4.0, 32.6]];
    // extruded straight along Y, so the jambs meet the chamber wall square instead of at a grazing angle
    let m = hull(&{
        let mut list = Vec::new();
        for [rx, rz, x, z] in prof.iter().copied() {
            for y in [-16.0, 2.0] {
                list.push(s.scale(rx, 0.01, rz).translate(x, y, z));
            }
        }
        list
    });
    m
}

/// Hidden landing stage: a plank deck along the ledge edge, overhanging the channel on two rows of
/// piles from the water, with a mooring post and a ladder down to the water at its north end.
fn landing_stage(cfg: &Cfg) -> Manifold {
    let f = SC_LZ + 0.6;
    let (x0, x1) = (SC_CHX - 5.5, SC_CHX + 1.0);
    let (y0, y1) = (0.0, 13.6);
    let dt = cfg.fdm_min(1.2, 1.4);
    let deck = bx(x0, x1, y0, y1, f - dt, f);
    let cuts = arange(y0 + 2.6, y1 - 0.5, 2.6)
        .into_iter()
        .map(|y| bx(x0 - 1.0, x1 + 1.0, y - 0.17, y + 0.17, f - 0.3, f + 1.0))
        .collect::<Vec<_>>();
    let deck = diff(&deck, &cuts);
    let pr = cfg.pick(0.9, 1.0);
    let piles = [y0 + 1.0, (y0 + y1) / 2.0, y1 - 1.0]
        .into_iter()
        .map(|y| cyl(x0 + 1.0, y, WATER - 0.2, pr, f - WATER + 1.4, cfg.seg(16)))
        .collect::<Vec<_>>();
    // 45-degree knee braces from the piles to the deck underside keep the overhang self-supporting
    let braces = [y0 + 1.0, y1 - 1.0]
        .into_iter()
        .map(|y| rod(v(x0 + 1.0, y, f - 4.6), v(x0 + 1.0, y, f - dt), cfg.r_haft(0.5), cfg.seg(12)))
        .collect::<Vec<_>>();
    let stringers = bx(x0, x0 + 1.6, y0, y1, f - dt - 1.0, f - dt + 0.1);
    let post = cyl(x0 + 1.0, y0 + 1.0, f - 0.1, 0.95, 4.2, cfg.seg(16));
    let mut lad = Vec::new();
    let rr = cfg.r_haft(0.45);
    for y in [y1 - 4.4, y1 - 1.6] {
        lad.push(rod(v(x0 - 0.4, y, WATER - 0.2), v(x0 - 0.4, y, f + 1.2), cfg.r_haft(0.5), cfg.seg(12)));
    }
    for z in arange(WATER + 1.4, f, 1.8) {
        lad.push(rod(v(x0 - 0.4, y1 - 4.4, z), v(x0 - 0.4, y1 - 1.6, z), rr, cfg.seg(12)));
    }
    // cleat joining the ladder to the deck
    lad.push(bx(x0 - 0.8, x0 + 0.2, y1 - 4.6, y1 - 1.4, f - dt, f - 0.2));
    union(&[vec![deck, stringers, post], piles, braces, lad].concat())
}

/// Contraband on the ledge: barrels (one with a lantern on it), crates in a stack, a rope coil and a
/// pile of sacks under a tarpaulin.
fn contraband(cfg: &Cfg) -> Manifold {
    let f = SC_LZ;
    let mut parts = vec![
        barrel(cfg, 11.6, 13.2, f - 0.1, 3.2, 8.6),
        barrel(cfg, 5.2, 13.4, f - 0.1, 3.2, 8.6),
        barrel(cfg, 11.8, 6.6, f - 0.1, 3.2, 8.6),
        crate_box(cfg, 5.0, 6.4, f - 0.1, 6.0, 6.0),
        crate_box(cfg, 5.2, 6.4, f - 0.1 + 5.1, 5.2, -10.0),
        crate_box(cfg, 10.6, 1.6, f - 0.1, 5.4, -4.0),
        coil(cfg, 2.0, 1.6, f - 0.1, 2.6, 3),
    ];
    // lantern standing on the north-east barrel: its finial rests in a dish on the lid
    let zt = f - 0.1 + 8.6;
    parts.push(&lantern(cfg, 11.6, 13.2, zt + 7.0, 0.2) + &cyl(11.6, 13.2, zt - 0.1, 1.7, cfg.pick(0.6, 1.1), cfg.seg(20)));
    // tarpaulin over a sack pile: a lumpy hull with a draped hem
    let s = sphere(1.0, cfg.seg(14));
    let tarp = &hull(
        &[[-1.0, -0.8], [1.2, 0.4], [0.0, 1.4]]
            .into_iter()
            .map(|[dx, dy]| s.scale(3.0, 2.6, 2.4).translate(-0.5 + dx, 11.8 + dy, f + 0.6))
            .collect::<Vec<_>>(),
    ) ^ &bx(-6.0, 6.0, 8.0, 18.0, f - 0.1, 20.0);
    parts.push(tarp);
    union(&parts)
}

/// Two rocks standing out of the water in front of the cove, with swash round them.
fn sea_rocks(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out = Vec::new();
    let (rw, rh) = (cfg.fdm_min(0.8, 1.1), cfg.pick(0.35, 0.45));
    for [x, y, r, h] in [[10.0, -18.0, 4.2, 9.0], [-20.0, -20.5, 3.0, 5.5]] {
        out.push(
            &stone(cfg, x, y, WATER + h * 0.3, r, r * 0.8, h * 0.6, rng, None)
                ^ &bx(-SC_HP, SC_HP, -SC_HP, SC_HP, WATER - 0.5, 40.0),
        );
        out.push(stone(cfg, x + r * 0.7, y + 1.0, WATER + 0.6, r * 0.55, r * 0.5, 1.8, rng, None));
        let pts = arange(0.0, 361.0, 30.0)
            .into_iter()
            .map(f64::to_radians)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|a| [x + (r + 1.6) * a.cos(), y + (r + 1.3) * a.sin()])
            .collect::<Vec<_>>();
        let pts = pts
            .iter()
            .copied()
            .map(|[px, py]| [(-SC_HP + 0.8).max((SC_HP - 0.8).min(px)), (-SC_HP + 0.8).max((SC_HP - 0.8).min(py))])
            .collect::<Vec<_>>();
        out.push(wash(cfg, &pts, rw, rh));
    }
    union(&out)
}

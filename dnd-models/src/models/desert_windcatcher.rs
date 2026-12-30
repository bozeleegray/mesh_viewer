//! Wind-Catcher House: a flat-roofed adobe house with a tall wind-catcher tower on its back-left
//! corner. The tower rises 20 mm above the parapet; each face has two pointed vent slots with
//! crossed vanes in the shaft head behind them, under a stepped cornice and a low cap. At the foot
//! of the shaft two pointed outlets open into the room over a water basin. The front has a wooden
//! lattice window in a projecting oriel on a 45-degree corbel; the east wall a flush lattice
//! window. Palm-trunk beam ends, a palm-log lintel and mat roll over the door, render patches
//! showing mud brick. Inside: rug, cushions, low table, basin, jars, bench. The removable roof
//! deck fits round the tower; on it a hatch (the lifting grip), sleeping rug and cushions, a jar.
//! Two pieces: house (with sand base and tower) and roof.
//!
//! A goblin thief went down the wind-catcher head first and is stuck in the outlet that faces the room: shoulders wedged
//! between the jambs, both hands on the floor, loot spilled. The house cat sits in front and pats its nose. On the roof,
//! out of the cat's sight, the accomplice bends to a vent slot and calls down, the rope and the empty sack at their feet.
use crate::geom::{V3, rot, v};
use crate::kits::desert::{
    adobe_door, bench, canale, cs_rrect, cushion, deck, deck_hatch, dress_faces, ext, fu, kit_place, lattice_window, ledge,
    low_table, patches, pebbles, plan_walls, pointed_window, potted_palm, rug, sand_base, viga_row, DECK, PZ,
};
use crate::kits::mountain::{basket, sack};
use crate::kits::goblin::{Mood, foot_ops, head_ears};
use crate::kits::place::Local;
use crate::kits::village::{bx, cyl, diff, hull, jar, solid, union, Opening, FLOOR, G, T};
use crate::kits::village_walls::opening_cut;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::{CrossSection, JoinType};

const WC_X0: f64 = -21.4;
const WC_X1: f64 = 21.4;
const WC_Y0: f64 = -15.4;
const WC_Y1: f64 = 21.4;
const WC_R: f64 = 5.0;
/// tower plan (back-left corner)
const TW_X0: f64 = -21.4;
/// tower plan (back-left corner)
const TW_X1: f64 = -8.4;
/// tower plan (back-left corner)
const TW_Y0: f64 = 8.4;
/// tower plan (back-left corner)
const TW_Y1: f64 = 21.4;
/// tower plan (back-left corner)
const TW_R: f64 = 3.0;
const WC_PAR: f64 = 46.5;
const WC_TOP: f64 = 42.0;
/// deck ledge width (45-degree underside)
const LEDGE: f64 = 1.6;
const TW_TOP: f64 = 66.5;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 278;
    let mut rng = Rng::new(seed as u64);
    let zf = PZ + FLOOR;
    let house = cs_rrect(cfg, WC_X0, WC_X1, WC_Y0, WC_Y1, WC_R);
    let tower = cs_rrect(cfg, TW_X0, TW_X1, TW_Y0, TW_Y1, TW_R);
    let outer = &house + &tower;
    let inner = house.offset(-T, JoinType::Round, 2.0, 0);
    let room = &inner - &tower;
    let shaft = tower.offset(-T, JoinType::Round, 2.0, 0);
    let body = plan_walls(&outer, &[room.clone(), shaft.clone()], WC_PAR, &[], 0.0);
    let body = &body + &ledge(cfg, &inner, WC_TOP - DECK, LEDGE);
    let body = diff(
        &body,
        &[
            ext(&shaft, PZ + FLOOR, TW_TOP),
            ext(&(&inner.offset(-LEDGE - 0.01, JoinType::Round, 2.0, 0) - &tower), WC_TOP - DECK - LEDGE - 1.0, WC_TOP + 10.0),
        ],
    );
    let body = &body + &windcatcher_tower(cfg, &tower);
    let sl = 0.5 * (WC_X1 - WC_X0) - WC_R;
    let zv = WC_TOP - DECK - 1.6;
    let [dc, dd] = adobe_door(cfg, -4.0, 13.0, 30.0, PZ + FLOOR);
    let [lc, ld] = lattice_window(cfg, 11.0, zf + 15.0, 9.0, 11.0, true);
    let [lc2, ld2] = lattice_window(cfg, fu("+x", 2.0), zf + 16.0, 7.0, 9.0, false);
    let [wc, wd] = pointed_window(cfg, fu("+y", 6.0), zf + 15.0, 6.0, 11.0);
    let [wl, wld] = pointed_window(cfg, fu("-x", -4.0), zf + 16.0, 5.0, 9.0);
    let oc = Opening { kind: "pointed_door", z0: zf + 3.0, w: 6.0, h: 13.0, ..Opening::default() };
    let out1 = opening_cut(cfg, &Opening { u: fu("+x", (TW_Y0 + TW_Y1) / 2.0), ..oc.clone() }, T);
    let out2 = opening_cut(cfg, &Opening { u: fu("-y", (TW_X0 + TW_X1) / 2.0), ..oc }, T);
    let spec = vec![
        (
            "-y",
            WC_Y0,
            [
                vec![("cut", dc), ("add", dd), ("cut", lc), ("add", ld)],
                viga_row(cfg, -sl + 1.5, sl - 1.0, zv, &mut rng, 5.2, &[[-13.0, 6.0]]),
                patches(cfg, 2.0 * sl, zf + 3.0, WC_TOP - 6.0, &mut rng, 1.0, &[[-12.0, 18.0]], 0.0),
            ]
            .concat(),
        ),
        (
            "+y",
            WC_Y1,
            [
                vec![("cut", wc), ("add", wd), ("add", canale(fu("+y", 14.0), WC_TOP + 0.6))],
                viga_row(cfg, fu("+y", 15.0), fu("+y", -6.0), zv, &mut rng, 5.2, &[]),
                patches(cfg, 2.0 * sl, zf + 3.0, WC_TOP - 6.0, &mut rng, 1.0, &[[-11.0, 0.0], [6.0, 20.0]], 0.0),
            ]
            .concat(),
        ),
        (
            "-x",
            WC_X0,
            [
                vec![("cut", wl), ("add", wld)],
                patches(
                    cfg,
                    WC_Y1 - WC_Y0 - 2.0 * WC_R,
                    zf + 3.0,
                    WC_TOP - 4.0,
                    &mut rng,
                    1.0,
                    &[[3.0, 11.0], [-20.0, -5.0]],
                    fu("-x", 3.0),
                ),
            ]
            .concat(),
        ),
        (
            "+x",
            WC_X1,
            [
                vec![("cut", lc2), ("add", ld2)],
                patches(cfg, WC_Y1 - WC_Y0 - 2.0 * WC_R, zf + 3.0, WC_TOP - 4.0, &mut rng, 1.0, &[[-6.0, 4.0]], fu("+x", 3.0)),
            ]
            .concat(),
        ),
        ("+x", TW_X1, vec![("cut", out1)]),
        ("-y", TW_Y0, vec![("cut", out2)]),
    ];
    let [cuts, adds] = dress_faces(&spec);
    // tower faces above the roof: render patches
    let tw_spec = vec![
        (
            "-y",
            TW_Y0,
            patches(
                cfg,
                TW_X1 - TW_X0 - 2.0 * TW_R,
                WC_PAR + 1.0,
                TW_TOP - 17.0,
                &mut rng,
                1.0,
                &[],
                fu("-y", (TW_X0 + TW_X1) / 2.0),
            ),
        ),
        (
            "-x",
            TW_X0,
            patches(
                cfg,
                TW_Y1 - TW_Y0 - 2.0 * TW_R,
                WC_PAR + 1.0,
                TW_TOP - 17.0,
                &mut rng,
                1.0,
                &[],
                fu("-x", (TW_Y0 + TW_Y1) / 2.0),
            ),
        ),
    ];
    let [c2, a2] = dress_faces(&tw_spec);
    let body = union(&[vec![diff(&body, &[cuts, c2].concat())], adds, a2].concat());
    let mut rng_i = Rng::new((seed + 1) as u64);
    let th = cfg.pick(0.6, 1.0);
    let inner_p = vec![
        rug(cfg, -4.0, 12.0, -8.0, 4.0, zf),
        cushion(cfg, -1.5, -6.0, zf + th, 5.5, 4.0, 1.8, 0.0),
        cushion(cfg, 9.5, -5.5, zf + th, 4.5, 4.0, 1.8, 90.0),
        low_table(cfg, 4.0, -2.0, zf + th, 3.0, 3.2),
        water_basin(cfg, -4.6, 5.0, zf, 3.4),
        bench(11.0, WC_X1 - T, 8.0, WC_Y1 - T, zf, 4.0),
        cushion(cfg, 15.0, 14.0, zf + 4.0, 6.0, 3.6, 1.8, 0.0),
        jar(cfg, WC_X0 + T + 2.4, WC_Y0 + T + 2.4, zf - 0.2, 2.0, 6.0, false),
        jar(cfg, WC_X0 + T + 6.6, WC_Y0 + T + 2.0, zf - 0.2, 1.5, 4.4, false),
        basket(cfg, WC_X0 + T + 3.0, -5.6, zf - 0.1, &mut rng_i, 2.3, 3.2, None),
        sculpt(cfg, stuck_goblin(cfg, zf)),
        sculpt(cfg, cat(cfg, zf)),
        sculpt(cfg, loot(cfg, zf)),
    ];
    let body = union(&[vec![body], inner_p].concat());
    let roof_x = vec![
        deck_hatch(cfg, 12.0, -6.0, WC_TOP, 7.0, 6.0),
        rug(cfg, -4.0, 6.0, -10.0, 0.0, WC_TOP),
        cushion(cfg, -1.0, 2.6, WC_TOP, 6.0, 3.0, 1.8, 0.0),
        jar(cfg, 14.0, 14.0, WC_TOP - 0.2, 1.8, 5.0, false),
        basket(cfg, -15.0, -9.0, WC_TOP - 0.1, &mut rng_i, 2.2, 3.2, None),
        sculpt(cfg, accomplice(cfg)),
        // the sack for the loot, still flat and empty
        sack(cfg, 4.2, 15.5, WC_TOP - 0.1, 5.0, 3.6, 2.4),
    ];
    let roof = deck(&room, WC_TOP, &roof_x);
    let half = G - 0.8;
    let base = sand_base(cfg, half, &mut Rng::new((seed + 2) as u64), 3.4);
    let yard = vec![
        potted_palm(cfg, -16.5, -20.5, PZ, &mut rng_i),
        jar(cfg, 16.5, -20.8, PZ - 0.2, 2.2, 6.2, false),
        jar(cfg, 20.6, -21.6, PZ - 0.2, 1.5, 4.4, false),
        sack(cfg, -10.5, -21.5, PZ - 0.1, 4.0, 3.4, 5.2),
    ];
    let grit = pebbles(
        cfg,
        &[[-half + 2.0, half - 2.0, -half + 2.0, WC_Y0 - 1.5, PZ]],
        &mut Rng::new((seed + 3) as u64),
        if !cfg.draft { 30.0 } else { 12.0 },
    );
    let keep = bx(-half, half, -half, half, 0.0, 200.0);
    Ok(Built {
        pieces: vec![("house", &union(&[vec![base, body, grit], yard].concat()) ^ &keep), ("roof", roof)],
        info: Vec::new(),
    })
}

/// Tower above the house walls: shaft walls, two pointed vent slots per face, crossed vanes in
/// the shaft head, a stepped cornice and a low pyramidal cap.
fn windcatcher_tower(cfg: &Cfg, tower: &CrossSection) -> Manifold {
    let shaft = tower.offset(-T, JoinType::Round, 2.0, 0);
    let band = tower - &shaft;
    let mut parts = vec![ext(&band, WC_PAR - 1.0, TW_TOP)];
    parts.push(ext(&(&tower.offset(0.6, JoinType::Round, 2.0, 0) - &shaft), TW_TOP - 1.2, TW_TOP - 0.6));
    parts.push(ext(&(&tower.offset(1.2, JoinType::Round, 2.0, 0) - &shaft), TW_TOP - 0.6, TW_TOP));
    parts.push(hull(&[
        ext(&tower.offset(1.2, JoinType::Round, 2.0, 0), TW_TOP - 0.01, TW_TOP + 1.0),
        ext(&tower.offset(-3.0, JoinType::Round, 2.0, 0), TW_TOP + 3.0, TW_TOP + 3.01),
    ]));
    let (cx, cy) = ((TW_X0 + TW_X1) / 2.0, (TW_Y0 + TW_Y1) / 2.0);
    let vt = cfg.pick(1.0, 1.2);
    let vanes = union(
        &[45.0, -45.0]
            .into_iter()
            .map(|a| bx(-9.0, 9.0, -vt / 2.0, vt / 2.0, TW_TOP - 16.0, TW_TOP).rotate(0.0, 0.0, a).translate(cx, cy, 0.0))
            .collect::<Vec<_>>(),
    );
    parts.push(&vanes ^ &ext(&shaft.offset(0.2, JoinType::Round, 2.0, 0), TW_TOP - 16.0, TW_TOP));
    let mut cuts: Vec<Manifold> = Vec::new();
    let (z0, h) = (TW_TOP - 15.0, 11.0);
    let slot = |u_: f64| opening_cut(cfg, &Opening { kind: "pointed", u: u_, z0: z0, w: 2.4, h: h, ..Opening::default() }, T);
    for (side, c, mid) in
        [("-y", TW_Y0, fu("-y", cx)), ("+y", TW_Y1, fu("+y", cx)), ("-x", TW_X0, fu("-x", cy)), ("+x", TW_X1, fu("+x", cy))]
    {
        for s in [-1.0, 1.0] {
            cuts.push(kit_place(&slot(mid + s * 2.0), side, c));
        }
    }
    // the vanes stay whole behind the slots; only the walls are cut
    let walls = diff(&union(&parts.iter().filter(|_| true).map(|p| p.clone()).collect::<Vec<_>>()), &cuts);
    union(&[walls, parts[parts.len() - 1].clone()])
}

fn sculpt(cfg: &Cfg, ops: Vec<Op>) -> Manifold {
    solid(Field::from_ops(&ops, cfg.vox(0.1), 0.5))
}

/// The thief's front half, out of the outlet in the south wall of the shaft, facing -y. The shoulders fill the opening
/// from jamb to jamb and rest on its sill; the hands stand on the floor at `zf`.
fn stuck_goblin(cfg: &Cfg, zf: f64) -> Vec<Op> {
    let x = (TW_X0 + TW_X1) / 2.0;
    let sill = zf + 3.0;
    let at = |dx: f64, y: f64, z: f64| v(x + dx, y, z);
    let mut o = vec![
        add(Ellipsoid(at(0.0, TW_Y0 + 1.0, sill + 2.3), v(3.15, 2.0, 2.4), rot(0.0, 0.0, 0.0)), 0.0),
        add(Cone(at(0.0, TW_Y0 + 0.4, sill + 3.0), at(0.0, TW_Y0 - 1.4, sill + 4.4), 1.3, 1.1), 0.4),
    ];
    let h = Local::new(at(0.0, TW_Y0 - 2.1, sill + 5.0), rot(-6.0, 9.0, 0.0), 0.9);
    o.extend(head_ears(cfg, &h, Mood::Stare, [[3.5, 1.0, 1.4], [3.5, 1.3, 0.2]]));
    let r = cfg.r_haft(0.5);
    for s in [-1.0, 1.0] {
        let shoulder = at(2.3 * s, TW_Y0 + 0.2, sill + 2.0);
        let elbow = at(3.5 * s, TW_Y0 - 1.6, sill - 0.2);
        let hand = at(2.9 * s, TW_Y0 - 3.5, zf + 0.35);
        o.push(add(Cone(shoulder, elbow, 1.05, 0.75), 0.4));
        o.push(add(Cone(elbow, hand, 0.75, r), 0.15));
        o.push(add(Ellipsoid(hand, v(0.85, 0.95, 0.5), rot(0.0, 0.0, 0.0)), 0.15));
        // spread fingers, flat on the floor
        for d in cfg.choose(vec![-0.8, 0.0, 0.8], vec![-0.6, 0.6]) {
            let tip = hand + v(d * 1.1, -1.7, -0.05);
            o.push(add(Cone(hand, tip, cfg.pick(0.38, 0.52), cfg.pick(0.3, 0.5)), 0.08));
        }
    }
    o
}

/// The house cat, sitting in front of the thief and facing +y, its right forepaw on the thief's nose.
fn cat(cfg: &Cfg, zf: f64) -> Vec<Op> {
    let k = Local::new(v((TW_X0 + TW_X1) / 2.0 + 0.2, TW_Y0 - 7.4, zf), rot(0.0, 0.0, 180.0), 1.0);
    let r = cfg.r_haft(0.45);
    let mut o = vec![
        add(k.cone([0.0, 0.1, -0.4], [0.0, 0.3, 1.0], 1.2, 1.4), 0.0),
        add(k.ell([0.0, 0.6, 1.9], [1.45, 1.5, 1.9]), 0.25),
        add(k.cone([0.0, 0.3, 2.8], [0.0, -0.4, 5.0], 1.2, 0.85), 0.45),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([1.0 * s, 0.5, 1.0], [0.72, 1.2, 1.1]), 0.15));
        o.push(add(k.ell([1.05 * s, -0.6, 0.3], [0.45, 0.75, 0.45]), 0.08));
    }
    // one foreleg on the floor, the other reaching up to the nose
    o.push(add(k.cone([0.55, -0.5, 3.2], [0.5, -1.2, 0.3], 0.62, r), 0.15));
    o.push(add(k.ell([0.5, -1.4, 0.3], [0.48, 0.65, 0.42]), 0.08));
    let nose = v((TW_X0 + TW_X1) / 2.0, TW_Y0 - 4.8, zf + 8.0);
    let elbow = k.p(-0.9, -2.0, 4.4);
    o.push(add(Cone(k.p(-0.6, -0.4, 3.6), elbow, 0.68, r), 0.15));
    o.push(add(Cone(elbow, nose, r, r), 0.08));
    o.push(add(Sphere(nose, cfg.pick(0.62, 0.7)), 0.08));
    // the tail lies round its haunches, the tip raised
    let tail = [[0.3, 1.8, 0.5], [1.8, 1.5, 0.4], [2.4, 0.2, 0.4], [2.2, -1.0, 0.5], [2.5, -1.4, 1.6]];
    o.push(add(k.vine(&tail, &[0.6, 0.55, 0.5, r, r]), 0.12));

    let h = Local::new(k.p(0.25, -0.7, 5.9), k.r * rot(14.0, 8.0, 0.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.2, 1.05, 1.0]), 0.2));
    o.push(add(h.ell([0.0, -0.85, -0.3], [0.6, 0.44, 0.42]), 0.12));
    o.push(add(h.sphere([0.0, -1.27, -0.12], cfg.pick(0.18, 0.3)), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([0.7 * s, 0.1, 0.6], [1.05 * s, 0.1, 1.75], 0.5, cfg.r_feature(0.3)), 0.06));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.45 * s, -1.0, 0.22], 0.2), 0.03));
        }
    }
    o
}

/// What fell out of the thief's pockets: a goblet on its side and coins, to the right of the cat.
fn loot(cfg: &Cfg, zf: f64) -> Vec<Op> {
    let k = Local::new(v(-10.6, 1.2, zf), rot(0.0, 0.0, 35.0), 1.0);
    let mut o = vec![
        add(k.cone([-1.4, 0.0, 1.0], [0.2, 0.0, 0.85], 1.25, 0.7), 0.0),
        add(k.cone([0.2, 0.0, 0.85], [1.4, 0.0, 0.7], 0.55, 0.55), 0.1),
        add(k.cone([1.4, 0.0, 0.9], [1.8, 0.0, 0.9], 1.0, 1.0), 0.05),
        sub(k.sphere([-1.9, 0.0, 1.05], 0.85), 0.05),
    ];
    for (x, y) in [(-2.4, 1.9), (0.3, -2.2), (1.9, 1.8), (2.8, 1.0)] {
        o.push(add(Cone(k.p(x, y, -0.2), k.p(x, y, cfg.pick(0.35, 0.5)), 0.8, 0.8), 0.0));
    }
    o
}

/// The other goblin, on the roof deck east of the tower: it stands bent toward a vent slot (-x), one hand beside its
/// mouth, the other holding the coil of rope. Nothing of it reaches under the tower's cornice, so the roof still lifts.
fn accomplice(cfg: &Cfg) -> Vec<Op> {
    // local -y is forward; turned to face -x
    let k = Local::new(v(-1.8, 13.0, WC_TOP), rot(0.0, 0.0, -90.0), 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.7, 5.0], [1.7, 1.5, 1.35]), 0.0),
        add(k.ell([0.0, 0.1, 6.6], [1.75, 1.55, 1.6]), 0.5),
        add(k.ell([0.0, -0.4, 8.4], [2.0, 1.45, 1.6]), 0.5),
        add(k.cone([0.0, -0.5, 9.4], [0.0, -0.9, 10.8], 0.95, 0.9), 0.3),
        add(Ring(k.p(0.0, 0.5, 5.6), k.dir(0.0, 0.0, 1.0), 1.6, cfg.pick(0.32, 0.5)), 0.05),
    ];
    let leg = cfg.r_haft(0.55);
    let mut toes = Vec::new();
    for s in [-1.0, 1.0] {
        let (hip, knee, ankle) = (k.p(0.95 * s, 0.7, 4.7), k.p(1.35 * s, -0.5, 2.9), k.p(1.35 * s, 0.5, 0.9));
        o.push(add(Cone(hip, knee, 1.05, 0.75), 0.3));
        o.push(add(Cone(knee, ankle, 0.75, leg), 0.12));
        let (body, det) = foot_ops(cfg, ankle, k.dir(0.0, -1.0, 0.0), WC_TOP - 0.15, -s, 0.0, 0.85, knee - ankle);
        o.extend(body);
        toes.extend(det);
    }
    o.extend(toes);
    // head thrust at the slot
    let h = Local::new(k.p(0.0, -1.1, 12.0), rot(0.0, 0.0, -90.0) * rot(8.0, 0.0, 0.0), 0.9);
    o.extend(head_ears(cfg, &h, Mood::Grin, [[3.4, 1.4, 1.0], [3.4, 1.4, 1.0]]));
    let r = cfg.r_haft(0.5);
    let arm = |o: &mut Vec<Op>, pts: [V3; 3]| {
        o.push(add(Cone(pts[0], pts[1], 0.9, 0.62), 0.3));
        o.push(add(Cone(pts[1], pts[2], 0.62, r), 0.1));
        o.push(add(Sphere(pts[2], cfg.pick(0.62, 0.7)), 0.1));
    };
    // right hand flat beside the mouth
    arm(&mut o, [k.p(-1.9, -0.3, 9.0), k.p(-3.0, -1.3, 8.8), k.p(-1.7, -2.3, 10.7)]);
    // left hand low, with the rope
    let hand = k.p(2.6, -0.4, 5.6);
    arm(&mut o, [k.p(1.9, -0.3, 9.0), k.p(2.9, 0.4, 7.2), hand]);
    // the rope: from the hand down to its coil on the deck
    let rr = cfg.r_haft(0.45);
    let drop = k.p(3.4, -0.5, 0.5);
    o.push(add(Cone(hand, drop, rr, rr), 0.05));
    let coil = k.p(4.6, 0.2, 0.0);
    for (z, w) in [(0.4, 1.7), (1.1, 1.5)] {
        o.push(add(Ring(coil + v(0.0, 0.0, z), v(0.0, 0.0, 1.0), w, cfg.pick(0.5, 0.55)), 0.03));
    }
    o.push(add(Cone(drop, coil + v(-1.5, 0.0, 0.4), rr, rr), 0.05));
    o
}

/// Low plastered basin under the wind-catcher outlet, with a still water surface.
fn water_basin(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let seg = cfg.seg(32);
    let rim = &cyl(x, y, z - 0.1, r, 2.4, seg) - &cyl(x, y, z + 0.8, r - cfg.pick(1.0, 1.3), 3.0, seg);
    let water = cyl(x, y, z + 0.6, r - 0.9, 0.9, seg);
    union(&[rim, water])
}

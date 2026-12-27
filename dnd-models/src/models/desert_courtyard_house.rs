//! Courtyard House: rooms round an open courtyard inside a rounded adobe outer wall. A pointed
//! gateway in the front wall opens into the courtyard, where a date palm grows from a round
//! planter beside a flagstone path. West: a kitchen wing (hearth, quern, jars, sacks) with a
//! door and a projecting lattice window onto the courtyard. East: a gallery open to the courtyard
//! through an arcade of three pointed arches, with a bench and water jars. Back: a living room
//! (rug, cushions, low table, bench) and a store room (sacks, jars), entered from the courtyard and
//! the gallery. Three removable roof sections drop inside the parapets onto 45-degree ledges:
//! the back one is the rooftop terrace (rug, cushions, low table, potted palm), the west one has
//! dates drying on a mat, the east one jars; each has a hatch to lift it by. Four pieces.
use crate::kits::desert::{
    bench, canale, cs_rect, cs_rrect, cushion, date_palm, dates_mat, deck, deck_hatch, dress_faces, flagstones, fu, hearth,
    lattice_window, ledge, low_table, patches, pebbles, plan_walls, pointed_arch, pointed_window, potted_palm, quern, rug,
    sand_base, viga_row, DECK, PZ,
};
use crate::kits::mountain::{basket, sack};
use crate::kits::village::{bx, cyl, diff, jar, union, FLOOR, G, T};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::JoinType;

const CY_X: f64 = 35.0;
const CY_Y0: f64 = -27.0;
const CY_Y1: f64 = 35.0;
const CY_R: f64 = 5.0;
/// back wing front wall: y in [YB, YB + T]
const YB: f64 = 10.6;
/// left wing inner wall: x in [XL, XL + T]
const XL: f64 = -11.4;
/// arcade wall: x in [XA, XA + T]
const XA: f64 = 16.6;
/// back wing partition: x in [XP, XP + T], up to the deck underside
const XP: f64 = 6.8;
const CY_TOP: f64 = 40.0;
const CY_PAR: f64 = 44.5;
/// deck ledge width (45-degree underside)
const LEDGE: f64 = 1.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 274;
    let mut rng = Rng::new(seed as u64);
    let zf = PZ + FLOOR;
    let outer = cs_rrect(cfg, -CY_X, CY_X, CY_Y0, CY_Y1, CY_R);
    let inner = outer.offset(-T, JoinType::Round, 2.0, 0);
    let big = 60.0;
    let back = &cs_rect(-big, big, YB + T, big) ^ &inner;
    let left = &cs_rect(-big, XL, -big, YB) ^ &inner;
    let court = &cs_rect(XL + T, XA, -big, YB) ^ &inner;
    let gall = &cs_rect(XA + T, big, -big, YB) ^ &inner;
    let part = &cs_rect(XP, XP + T, YB, big) ^ &inner;
    let zu = CY_TOP - DECK;
    let body = plan_walls(&outer, &[back.clone(), left.clone(), court, gall.clone()], CY_PAR, &[part], zu);
    let body = &body
        + &union(&[back.clone(), left.clone(), gall.clone()].into_iter().map(|r| ledge(cfg, &r, zu, LEDGE)).collect::<Vec<_>>());
    let (sx, sy) = (CY_X - CY_R, 0.5 * (CY_Y1 - CY_Y0) - CY_R);
    let ymid = 0.5 * (CY_Y0 + CY_Y1);
    let zv = zu - 1.6;
    let gate = pointed_arch(cfg, 3.8, zf, 13.0, 31.0);
    let d_left = pointed_arch(cfg, fu("+x", -8.0), zf, 12.0, 30.0);
    let d_back = pointed_arch(cfg, -1.0, zf, 12.0, 30.0);
    let d_store = pointed_arch(cfg, 26.0, zf, 11.0, 30.0);
    let orl = lattice_window(cfg, fu("+x", 4.0), zf + 14.0, 7.0, 10.0, true);
    let arches = [-16.0, -6.6, 2.8].into_iter().map(|y| pointed_arch(cfg, fu("-x", y), zf, 7.0, 26.0)).collect::<Vec<_>>();
    let wf = pointed_window(cfg, -22.0, zf + 15.0, 6.0, 11.0);
    let wl = [-8.0, 24.0].into_iter().map(|y| pointed_window(cfg, fu("-x", y), zf + 15.0, 6.0, 11.0)).collect::<Vec<_>>();
    let wb = [-20.0, 20.0].into_iter().map(|x| pointed_window(cfg, fu("+y", x), zf + 15.0, 6.0, 11.0)).collect::<Vec<_>>();
    let wr = [-8.0, 24.0].into_iter().map(|y| lattice_window(cfg, fu("+x", y), zf + 15.0, 7.0, 9.0, false)).collect::<Vec<_>>();
    let pair = |cd: [Manifold; 2]| vec![("cut", cd[0].clone()), ("add", cd[1].clone())];
    let spec = vec![
        (
            "-y",
            CY_Y0,
            [
                pair(gate),
                pair(wf),
                patches(cfg, 2.0 * sx, zf + 3.0, CY_TOP - 4.0, &mut rng, 2.0, &[[-26.0, -18.0], [-5.0, 12.0]], 0.0),
            ]
            .concat(),
        ),
        (
            "-x",
            -CY_X,
            [
                pair(wl[0].clone()),
                pair(wl[1].clone()),
                viga_row(cfg, fu("-x", 8.0), fu("-x", -22.0), zv, &mut rng, 5.2, &[]),
                patches(cfg, 2.0 * sy, zf + 3.0, zv - 3.0, &mut rng, 2.0, &[[8.0, 16.0], [-24.0, -16.0]], fu("-x", ymid)),
            ]
            .concat(),
        ),
        (
            "+y",
            CY_Y1,
            [
                pair(wb[0].clone()),
                pair(wb[1].clone()),
                vec![("add", canale(0.0, CY_TOP + 0.6))],
                viga_row(cfg, -30.0, 30.0, zv, &mut rng, 5.6, &[[-2.0, 2.0]]),
                patches(cfg, 2.0 * sx, zf + 3.0, zv - 3.0, &mut rng, 2.0, &[[-24.0, -16.0], [16.0, 24.0]], 0.0),
            ]
            .concat(),
        ),
        (
            "+x",
            CY_X,
            [
                pair(wr[0].clone()),
                pair(wr[1].clone()),
                viga_row(cfg, -22.0, 8.0, zv, &mut rng, 5.2, &[]),
                patches(cfg, 2.0 * sy, zf + 3.0, zv - 3.0, &mut rng, 1.0, &[[-16.0, -8.0], [16.0, 24.0]], fu("+x", ymid)),
            ]
            .concat(),
        ),
        (
            "+x",
            XL + T,
            [
                pair(d_left),
                pair(orl),
                viga_row(cfg, -22.0, 8.0, zv, &mut rng, 5.2, &[]),
                patches(cfg, YB - CY_Y0 - 2.0 * T - 2.0, zf + 3.0, zv - 3.0, &mut rng, 1.0, &[[-8.0, 15.0]], fu("+x", -7.0)),
            ]
            .concat(),
        ),
        (
            "-x",
            XA,
            [
                pair(arches[0].clone()),
                pair(arches[1].clone()),
                pair(arches[2].clone()),
                viga_row(cfg, fu("-x", 8.0), fu("-x", -22.0), zv, &mut rng, 5.2, &[]),
            ]
            .concat(),
        ),
        ("-y", YB, [pair(d_back), pair(d_store), viga_row(cfg, -8.0, 30.0, zv, &mut rng, 5.2, &[[15.0, 20.0]])].concat()),
    ];
    let [cuts, adds] = dress_faces(&spec);
    let body = union(&[vec![diff(&body, &cuts)], adds].concat());
    // courtyard: flagstone path, planter with palm; interiors
    let mut rng_i = Rng::new((seed + 1) as u64);
    let th = cfg.pick(0.6, 1.0);
    let court_p = vec![
        flagstones(-0.5, 8.1, CY_Y0 + T, -13.0, zf, &mut rng_i, 4.2),
        flagstones(-5.0, 3.0, 1.5, YB, zf, &mut rng_i, 4.2),
        planter_palm(cfg, 4.0, -5.0, zf, &mut rng_i),
        bench(XL + T, XL + T + 4.0, -24.0, -16.0, zf, 3.6),
        jar(cfg, 14.0, -22.0, zf - 0.2, 2.0, 5.6, false),
    ];
    let lw = vec![
        hearth(cfg, -22.0, -12.0, zf, 3.4),
        quern(cfg, -29.0, -20.5, zf),
        jar(cfg, -30.0, 4.0, zf - 0.2, 2.0, 6.0, false),
        jar(cfg, -30.2, 8.2, zf - 0.2, 1.6, 4.6, false),
        jar(cfg, -26.0, 8.2, zf - 0.2, 1.5, 4.2, false),
        sack(cfg, -15.0, 7.0, zf - 0.1, 4.6, 3.8, 6.5),
        basket(cfg, -15.5, -21.0, zf - 0.1, &mut rng_i, 2.4, 3.2, None),
    ];
    let br = vec![
        rug(cfg, -22.0, 2.0, 17.0, 28.0, zf),
        cushion(cfg, -18.0, 30.0, zf - 0.1, 6.0, 4.0, 1.8, 0.0),
        cushion(cfg, -6.0, 30.0, zf - 0.1, 6.0, 4.0, 1.8, 0.0),
        low_table(cfg, -10.0, 22.5, zf + th, 3.0, 3.2),
        bench(-32.6, -26.0, 13.0, 32.6, zf, 4.0),
        cushion(cfg, -29.3, 22.0, zf + 4.0, 3.6, 6.0, 1.8, 0.0),
    ];
    let st = vec![
        sack(cfg, 12.5, 29.5, zf - 0.1, 4.6, 3.8, 6.5),
        sack(cfg, 17.0, 30.0, zf - 0.1, 4.6, 3.8, 6.0),
        sack(cfg, 12.5, 25.0, zf - 0.1, 4.6, 3.8, 5.6),
        jar(cfg, 30.0, 30.0, zf - 0.2, 2.0, 6.0, false),
        jar(cfg, 30.0, 25.6, zf - 0.2, 1.6, 4.8, false),
        basket(cfg, 21.0, 29.5, zf - 0.1, &mut rng_i, 2.4, 3.2, None),
    ];
    let gl = vec![
        bench(28.6, 32.6, -20.0, 2.0, zf, 3.6),
        jar(cfg, 22.0, -22.0, zf - 0.2, 2.0, 6.0, false),
        jar(cfg, 25.8, -22.4, zf - 0.2, 1.6, 4.6, false),
    ];
    let body = union(&[vec![body], court_p, lw, br, st, gl].concat());
    // roof sections
    let roof_b = deck(
        &back,
        CY_TOP,
        &[
            deck_hatch(cfg, 26.0, 22.0, CY_TOP, 7.0, 6.0),
            rug(cfg, -24.0, -4.0, 17.0, 29.0, CY_TOP),
            cushion(cfg, -20.0, 30.6, CY_TOP, 6.0, 3.0, 1.8, 0.0),
            cushion(cfg, -8.0, 30.6, CY_TOP, 6.0, 3.0, 1.8, 0.0),
            low_table(cfg, -14.0, 23.0, CY_TOP + th, 3.0, 3.2),
            potted_palm(cfg, 4.0, 28.0, CY_TOP, &mut rng_i),
            jar(cfg, 12.0, 28.5, CY_TOP - 0.2, 1.8, 5.0, false),
        ],
    );
    let roof_l = deck(
        &left,
        CY_TOP,
        &[deck_hatch(cfg, -22.0, 2.0, CY_TOP, 7.0, 6.0), dates_mat(cfg, -22.0, -12.0, CY_TOP, &mut rng_i, 10.0, 8.0)],
    );
    let roof_g = deck(
        &gall,
        CY_TOP,
        &[
            deck_hatch(cfg, 26.0, -2.0, CY_TOP, 6.0, 6.0),
            jar(cfg, 26.0, -16.0, CY_TOP - 0.2, 1.8, 5.0, false),
            basket(cfg, 26.0, -21.0, CY_TOP - 0.1, &mut rng_i, 2.0, 3.2, None),
            sack(cfg, 25.5, -9.5, CY_TOP - 0.1, 4.0, 3.4, 5.0),
        ],
    );
    let half = 1.5 * G - 0.8;
    let base = sand_base(cfg, half, &mut Rng::new((seed + 2) as u64), 3.4);
    let yard = vec![
        jar(cfg, -28.0, -32.5, PZ - 0.2, 2.2, 6.2, false),
        jar(cfg, -23.6, -33.4, PZ - 0.2, 1.5, 4.4, false),
        potted_palm(cfg, 14.0, -32.0, PZ, &mut rng_i),
        sack(cfg, 26.0, -32.6, PZ - 0.1, 4.0, 3.4, 5.2),
    ];
    let grit = pebbles(
        cfg,
        &[[-half + 2.0, half - 2.0, -half + 2.0, CY_Y0 - 1.5, PZ]],
        &mut Rng::new((seed + 3) as u64),
        if !cfg.draft { 40.0 } else { 15.0 },
    );
    let keep = bx(-half, half, -half, half, 0.0, 200.0);
    Ok(Built {
        pieces: vec![
            ("house", &union(&[vec![base, body, grit], yard].concat()) ^ &keep),
            ("roof_back", roof_b),
            ("roof_west", roof_l),
            ("roof_east", roof_g),
        ],
        info: Vec::new(),
    })
}

/// Round mud-brick planter with a date palm growing from it.
fn planter_palm(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let seg = cfg.seg(40);
    let ring = &cyl(x, y, z - 0.1, 4.6, 3.2, seg) - &cyl(x, y, z + 1.0, 3.4, 5.0, seg);
    let soil = cyl(x, y, z + 0.5, 3.6, 1.9, seg);
    union(&[ring, soil, date_palm(cfg, x, y, z + 2.2, 32.0, rng, 9, 10.0, 0.35)])
}

//! Adobe Dwelling: a small flat-roofed mud-brick house with rounded corners and walls rendered
//! smooth (patches fallen away show the bricks). Palm-trunk beam ends stand out under the roof line
//! front and back; a palm-log lintel and a rolled reed mat over the doorway; pointed windows.
//! A pole ladder leans on the east wall up to the roof parapet. Inside: hearth with a pot, quern,
//! a mud-brick bench along the back wall with a sleeping mat, jars and a basket. The removable roof
//! deck drops inside the parapet onto a 45-degree ledge; on it a hatch (the lifting grip), a mat of
//! drying dates and a water jar. Two pieces: house (with the sand base) and roof.
use crate::kits::desert::{
    adobe_door, bench, canale, cs_rrect, cushion, dates_mat, deck, deck_hatch, face_dress, hearth, ledge, patches, pebbles,
    plan_walls, pointed_window, quern, rug, sand_base, viga, PZ,
};
use crate::kits::mountain::{basket, sack};
use crate::kits::village::{arange, bx, diff, jar, union, FLOOR, G, T};
use crate::kits::village_props::ladder;
use crate::rng::Rng;
use crate::{Built, Cfg, Result};
use manifold_csg::JoinType;

/// house outer size and corner radius
const AD_W: f64 = 36.0;
/// house outer size and corner radius
const AD_D: f64 = 34.0;
/// house outer size and corner radius
const AD_R: f64 = 5.0;
/// parapet top
const AD_PAR: f64 = 46.5;
/// deck top
const AD_TOP: f64 = 42.0;
/// deck slab thickness
const DECK: f64 = 2.4;
/// deck ledge width (45-degree underside)
const LEDGE: f64 = 1.6;
/// house center (leaves a front yard and room for the ladder)
const AD_X: f64 = -6.4;
/// house center (leaves a front yard and room for the ladder)
const AD_Y: f64 = 4.8;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 273;
    let mut rng = Rng::new(seed as u64);
    let (w, d_, r) = (AD_W, AD_D, AD_R);
    let outer = cs_rrect(cfg, -w / 2.0, w / 2.0, -d_ / 2.0, d_ / 2.0, r);
    let inner = outer.offset(-T, JoinType::Round, 2.0, 0);
    let body = plan_walls(&outer, &[inner.clone()], AD_PAR, &[], 0.0);
    let body = &body + &ledge(cfg, &inner, AD_TOP - DECK, LEDGE);
    let zf = PZ + FLOOR;
    let (lw, ld) = (w - 2.0 * r, d_ - 2.0 * r);
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    // front: door left of center, window right; vigas under the roof line
    let [dc, dd] = adobe_door(cfg, -5.0, 13.0, 30.0, PZ + FLOOR);
    let [wc, wd] = pointed_window(cfg, 8.5, zf + 15.0, 6.0, 11.0);
    let mut items = vec![("cut", dc), ("add", dd), ("cut", wc), ("add", wd)];
    for u_ in arange(-lw / 2.0 + 1.5, lw / 2.0 - 1.0, 5.2) {
        if !(-15.0 < u_ && u_ < 5.0) {
            items.push(("add", viga(cfg, u_, AD_TOP - DECK - 1.6, &mut rng, 2.6)));
        }
    }
    items.extend(patches(cfg, lw, zf + 3.0, AD_TOP - 6.0, &mut rng, 2.0, &[[-13.0, 3.0], [4.5, 12.5]], 0.0));
    let [c, a] = face_dress("-y", -d_ / 2.0, &items);
    cuts.extend(c);
    adds.extend(a);
    // back: window, vigas, drain spout
    let [wc, wd] = pointed_window(cfg, -4.0, zf + 15.0, 6.0, 11.0);
    let mut items = vec![("cut", wc), ("add", wd), ("add", canale(6.0, AD_TOP + 0.6))];
    for u_ in arange(-lw / 2.0 + 1.5, lw / 2.0 - 1.0, 5.2) {
        items.push(("add", viga(cfg, u_, AD_TOP - DECK - 1.6, &mut rng, 2.6)));
    }
    items.extend(patches(cfg, lw, zf + 3.0, AD_TOP - 6.0, &mut rng, 2.0, &[[-8.0, 0.0]], 0.0));
    let [c, a] = face_dress("+y", d_ / 2.0, &items);
    cuts.extend(c);
    adds.extend(a);
    // west: small window; east: ladder side, one patch
    let [wc, wd] = pointed_window(cfg, 2.0, zf + 17.0, 5.0, 9.0);
    let [c, a] = face_dress(
        "-x",
        -w / 2.0,
        &[vec![("cut", wc), ("add", wd)], patches(cfg, ld, zf + 3.0, AD_TOP - 4.0, &mut rng, 1.0, &[[-2.0, 6.0]], 0.0)].concat(),
    );
    cuts.extend(c);
    adds.extend(a);
    let [c, a] = face_dress("+x", w / 2.0, &patches(cfg, ld, zf + 3.0, AD_TOP - 4.0, &mut rng, 1.0, &[[-6.0, 6.0]], 0.0));
    cuts.extend(c);
    adds.extend(a);
    let body = union(&[vec![diff(&body, &cuts)], adds].concat());
    // interior (house-local)
    let (ix, iy) = (w / 2.0 - T, d_ / 2.0 - T);
    let mut rng_i = Rng::new((seed + 1) as u64);
    let inner_p = vec![
        bench(-ix, ix - 9.0, iy - 6.0, iy, zf, 4.0),
        rug(cfg, -ix + 1.0, ix - 11.0, iy - 5.4, iy - 0.6, zf + 4.0),
        cushion(cfg, -ix + 4.5, iy - 3.0, zf + 4.0 + cfg.pick(0.6, 1.0), 5.0, 4.0, 1.8, 0.0),
        hearth(cfg, 5.0, -1.0, zf, 3.4),
        quern(cfg, -ix + 3.6, -2.0, zf),
        jar(cfg, ix - 2.4, iy - 2.4, zf - 0.2, 2.0, 6.0, false),
        jar(cfg, ix - 2.4, iy - 6.8, zf - 0.2, 1.6, 4.8, false),
        jar(cfg, ix - 6.4, iy - 2.2, zf - 0.2, 1.5, 4.4, false),
        basket(cfg, -ix + 3.4, -iy + 8.0, zf - 0.1, &mut rng_i, 2.4, 3.2, None),
    ];
    let body = union(&[vec![body], inner_p].concat());
    let roof_x = vec![
        deck_hatch(cfg, 4.0, 3.0, AD_TOP, 7.0, 6.0),
        dates_mat(cfg, -7.0, -2.0, AD_TOP, &mut rng_i, 9.0, 6.0),
        jar(cfg, -9.0, 8.0, AD_TOP - 0.2, 1.8, 5.0, false),
        basket(cfg, 9.5, -8.0, AD_TOP - 0.1, &mut rng_i, 2.2, 3.2, None),
    ];
    let roof = deck(&inner, AD_TOP, &roof_x).translate(AD_X, AD_Y, 0.0);
    let body = body.translate(AD_X, AD_Y, 0.0);
    // site: sand base, yard props, ladder against the east wall
    let half = G - 0.8;
    let base = sand_base(cfg, half, &mut Rng::new((seed + 2) as u64), 3.4);
    let ex = AD_X + w / 2.0;
    let lad = ladder(cfg, [ex + 11.0, AD_Y - 2.0, PZ], [ex + 0.4, AD_Y - 2.0, AD_PAR - 0.6], 6.0, 9, 0.65, 0.5, 2.6);
    let yard = vec![
        jar(cfg, -17.0, -20.5, PZ - 0.2, 2.2, 6.4, false),
        jar(cfg, -12.6, -21.2, PZ - 0.2, 1.6, 4.6, false),
        sack(cfg, 15.0, -19.5, PZ - 0.1, 4.2, 3.6, 5.4),
        bench(AD_X + 6.0, AD_X + 16.0, AD_Y - d_ / 2.0 - 4.2, AD_Y - d_ / 2.0 + 0.5, PZ, 3.6),
    ];
    let grit = pebbles(
        cfg,
        &[
            [-half + 2.0, half - 2.0, -half + 2.0, AD_Y - d_ / 2.0 - 5.0, PZ],
            [ex + 2.0, half - 2.0, AD_Y - d_ / 2.0, half - 2.0, PZ],
        ],
        &mut Rng::new((seed + 3) as u64),
        if !cfg.draft { 40.0 } else { 15.0 },
    );
    let keep = bx(-half, half, -half, half, 0.0, 200.0);
    let house = &union(&[vec![base, body, lad, grit], yard].concat()) ^ &keep;
    Ok(Built { pieces: vec![("house", house.clone()), ("roof", roof)], info: Vec::new() })
}

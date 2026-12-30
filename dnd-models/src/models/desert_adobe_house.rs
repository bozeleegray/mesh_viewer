//! Adobe Dwelling: a small flat-roofed mud-brick house with rounded corners and walls rendered
//! smooth (patches fallen away show the bricks). Palm-trunk beam ends stand out under the roof line
//! front and back; a palm-log lintel and a rolled reed mat over the doorway; pointed windows.
//! A pole ladder leans on the east wall up to the roof parapet. Inside: hearth with a pot, quern,
//! a mud-brick bench along the back wall with a sleeping mat, jars and a basket. The removable roof
//! deck drops inside the parapet onto a 45-degree ledge; on it a hatch (the lifting grip), a mat of
//! drying dates and a water jar. Goats are after the dates: one stands on the roof with its cheeks full, the second is still on
//! the ladder. Two pieces: house (with the sand base) and roof.
use crate::geom::{v, V3};
use crate::kits::desert::{
    adobe_door, bench, canale, cs_rrect, cushion, dates_mat, deck, deck_hatch, face_dress, hearth, ledge, patches, pebbles,
    plan_walls, pointed_window, quern, rug, sand_base, viga, PZ,
};
use crate::kits::mountain::{basket, sack};
use crate::kits::village::{arange, bx, chain, diff, hull, jar, sphere, union, FLOOR, G, T};
use crate::kits::village_props::ladder;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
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
        roof_goat(cfg),
    ];
    let roof = deck(&inner, AD_TOP, &roof_x).translate(AD_X, AD_Y, 0.0);
    let body = body.translate(AD_X, AD_Y, 0.0);
    // site: sand base, yard props, ladder against the east wall
    let half = G - 0.8;
    let base = sand_base(cfg, half, &mut Rng::new((seed + 2) as u64), 3.4);
    let ex = AD_X + w / 2.0;
    let lad = &roof_ladder(cfg) + &ladder_goat(cfg);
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

/// Foot and top of the ladder at the east wall, and its rungs.
const LADDER: [[f64; 3]; 2] = [[AD_X + AD_W / 2.0 + 11.0, AD_Y - 2.0, PZ], [AD_X + AD_W / 2.0 + 0.4, AD_Y - 2.0, AD_PAR - 0.6]];
const RUNGS: i64 = 9;

fn roof_ladder(cfg: &Cfg) -> Manifold {
    ladder(cfg, LADDER[0], LADDER[1], 6.0, RUNGS, 0.65, 0.5, 2.6)
}

/// How a goat stands: where its front hooves are, where its neck ends, how the head is turned (down, to its left).
struct Goat {
    fore: [f64; 2],
    neck: V3,
    head: [f64; 2],
}

/// Goat 10 mm long and 13 mm high to the horns, facing -Y, its hooves on z = 0.
fn goat(cfg: &Cfg, g: &Goat) -> Manifold {
    let s = cfg.seg(18);
    let e = |p: [f64; 3], r: [f64; 3]| sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(p[0], p[1], p[2]);
    let thin = cfg.pick(0.42, 0.55);
    // head round the end of the neck: skull and muzzle, full cheeks, beard, ears, horns
    let mut head = vec![
        hull(&[e([0.0, -0.3, 0.7], [1.05, 1.1, 1.05]), e([0.0, -2.5, -0.1], [0.75, 0.7, 0.65])]),
        chain(&[v(0.0, -2.1, -0.5), v(0.0, -2.3, -2.2)], &[0.6, thin], s),
    ];
    for q in [-1.0, 1.0] {
        head.push(e([q * 0.75, -1.4, 0.0], [0.75, 0.85, 0.75]));
        head.push(e([q * 0.85, -0.9, 1.15], [0.4, 0.45, 0.4]));
        head.push(chain(&[v(q * 0.8, 0.0, 1.0), v(q * 1.7, 0.1, 0.8), v(q * 2.4, -0.1, 0.1)], &[0.5, 0.6, thin], s));
        head.push(chain(&[v(q * 0.5, 0.1, 1.5), v(q * 0.8, 0.9, 3.0), v(q * 1.2, 2.2, 3.5)], &[0.65, 0.58, thin], s));
    }
    let head = union(&head).rotate(g.head[0], 0.0, 0.0).rotate(0.0, 0.0, g.head[1]).translate(g.neck[0], g.neck[1], g.neck[2]);
    let mut out = vec![
        chain(&[v(0.0, -2.5, 5.7), v(0.0, 0.2, 5.3), v(0.0, 2.6, 5.7)], &[1.75, 1.9, 1.7], cfg.seg(28)),
        chain(&[v(0.0, -3.0, 6.3), g.neck], &[1.35, 0.95], s),
        chain(&[v(0.0, 3.8, 6.6), v(0.0, 4.9, 7.9)], &[0.65, thin], s),
        head,
    ];
    for (q, y) in [-1.0, 1.0].into_iter().zip(g.fore) {
        let knee = v(q * 1.1, (y - 2.7) / 2.0 - 0.5, 2.7);
        out.push(chain(&[v(q * 1.0, -2.6, 5.0), knee, v(q * 1.1, y, 0.9)], &[0.95, 0.62, 0.55], s));
        out.push(e([q * 1.1, y - 0.1, 0.4], [0.65, 0.75, 0.6]));
        out.push(chain(&[v(q * 1.0, 2.7, 5.1), v(q * 1.15, 2.1, 3.3), v(q * 1.15, 3.3, 2.0), v(q * 1.1, 2.9, 0.9)], &[1.15, 0.8, 0.58, 0.55], s));
        out.push(e([q * 1.1, 2.8, 0.4], [0.65, 0.75, 0.6]));
    }
    union(&out)
}

/// On the roof (house-local), behind the mat with the dates: it looks over its shoulder at the yard.
fn roof_goat(cfg: &Cfg) -> Manifold {
    let g = goat(cfg, &Goat { fore: [-2.8, -3.4], neck: v(0.0, -4.5, 9.0), head: [8.0, 55.0] });
    g.rotate(0.0, 0.0, -90.0).translate(-5.6, 3.1, AD_TOP)
}

/// On the ladder: hind hooves on the seventh rung, front hooves on the eighth and ninth.
fn ladder_goat(cfg: &Cfg) -> Manifold {
    let (foot, top) = (V3(LADDER[0]), V3(LADDER[1]));
    let step = (top - foot) / (RUNGS as f64 + 1.0);
    let pitch = step.len();
    let hind = 2.8;
    let g = goat(cfg, &Goat { fore: [hind - 2.0 * pitch, hind - pitch], neck: v(0.0, -5.6, 7.2), head: [45.0, 0.0] });
    // its back to the yard, then as steep as the ladder
    let lean = (step[0] / step[2]).atan().to_degrees();
    let at = foot + step * 7.0;
    g.translate(0.0, -hind, 0.0).rotate(-90.0, 0.0, 0.0).rotate(0.0, 0.0, -90.0).rotate(0.0, lean, 0.0).translate(at[0], at[1], at[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bodies(m: &Manifold) -> usize {
        m.status().unwrap();
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// Both goats are one body; one stands on the roof deck, the other holds on to the ladder and stays on the plate.
    #[test]
    fn the_goats_stand() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let (a, b) = (roof_goat(cfg), ladder_goat(cfg));
            assert_eq!([bodies(&a), bodies(&b)], [1, 1], "fdm {fdm}");
            let low = crate::kits::village::bounds(&a)[2] - AD_TOP;
            assert!(low < -0.1 && low > -1.0, "{low}, fdm {fdm}");
            assert_eq!(bodies(&(&roof_ladder(cfg) + &b)), 1, "on the ladder, fdm {fdm}");
            // every hoof has its rung
            assert!((&roof_ladder(cfg) ^ &b).decompose().len() >= 3, "fdm {fdm}");
            let box_ = crate::kits::village::bounds(&b);
            assert!(box_[3] < G - 0.8 && box_[0] > AD_X + AD_W / 2.0, "{box_:?}, fdm {fdm}");
        }
    }
}

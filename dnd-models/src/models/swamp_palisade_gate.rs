//! Spiked Palisade Gate (3x1): a gate on stilts in a sharpened-stake palisade. Middle square: a
//! boardwalk deck (separate print, on the pins of four braced log piles) passes between two tall
//! lashed gateposts that rise from the water, sharpened, each crowned with an impaled skull; a lintel
//! log tied across them carries three more skulls, with knee braces on the inside. The gateposts with
//! the lintel are a separate print: it is set down after the deck, through the notches of the deck, and
//! a tenon under each post stands in the water plate. On the deck stands
//! the double gate of pointed vertical logs with battens and a diagonal brace: the west leaf closed,
//! the east leaf swung open into the village. Either side, a palisade segment (separate print, its
//! own water plate): a run of sharpened stakes with mud at their feet, two lashed rails and a raking
//! prop on the inside, three spikes leaning out over the water in front, and skull warnings impaled
//! on stakes, on a spike and hung from the rail. Pieces: base, deck, gate, palisade_w, palisade_e.
use crate::geom::{V3, linspace, v};
use crate::kits::palisade::{Log, log};
use crate::kits::swamp::{EDGE, PR, WALK_W, WATER, Z_P, footing, lily_pad, reeds, round_pile, water_plate};
use crate::kits::village::{G, bx, cone, cyl, cyl_x, diff, hull, make_room, rod, sphere, union};
use crate::kits::village_props::{cross_brace, deck, deck_h, pin_r, stilts_lashing};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// under 1.5 mm: palisade._log cuts no bark groove, which leaves slivers where stakes overlap
const STAKE_R: f64 = 1.45;
/// gatepost centre (x) and top radius
const GP_X: f64 = 10.8;
/// gatepost centre (x) and top radius
const GP_R: f64 = 1.7;
/// foot of a gatepost: `round_pile` widens to this
const FOOT_R: f64 = GP_R * 1.08;
/// play round a gatepost and its tenon in the base
const PLAY: f64 = 0.2;
/// tenon axis, inward of the gatepost's: the tile ends right beside the post
const TENON_IN: f64 = 0.6;
/// half-width of one tile's crop
const HX: f64 = G / 2.0 - 0.05;

/// Where a skull warning hangs on a palisade segment.
#[derive(Clone, Copy)]
enum Warning {
    /// impaled on the k-th stake
    Stake(usize),
    /// hung from the upper rail at x
    Rail(f64),
    /// on the middle spike
    Spike,
}
use Warning::{Rail, Spike, Stake};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 309;
    let mut rng = Rng::new(seed as u64);
    let hw = WALK_W / 2.0;
    let pile_xy = [-7.0, 7.0].into_iter().flat_map(|y| [-6.5, 6.5].into_iter().map(move |x| [x, y])).collect::<Vec<_>>();
    let top = Z_P + deck_h(cfg);
    // middle square: water and piles; gateposts and lintel are set on it after the deck
    // FDM: no ripple rings round the piles; on this small, tall piece their 1.1 mm ridges are too large
    // a share of the sampled surface
    let plate = water_plate(
        cfg,
        1.0,
        1.0,
        &mut rng,
        &if cfg.fdm { Vec::new() } else { pile_xy.iter().map(|&[x, y]| [x, y, PR]).collect::<Vec<_>>() },
        None,
        &[],
    );
    let piles = pile_xy.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, Z_P, PR, &mut rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, PR, &mut rng, "mud")).collect::<Vec<_>>();
    let braces = [-7.0, 7.0]
        .into_iter()
        .map(|y| cross_brace(cfg, [-6.5, y], [6.5, y], 3.6, Z_P - cfg.pick(1.2, 1.6), PR, true))
        .collect::<Vec<_>>();
    // lintel axis: the opening is 33.4 mm clear above the deck
    let z_lin = top + 35.0;
    // gatepost sawn height before the point
    let gh = z_lin + 7.0;
    let (mut posts, mut mounds, mut seats) = (Vec::new(), Vec::new(), Vec::new());
    for s in [-1.0, 1.0] {
        let x = s * GP_X;
        posts.push(&round_pile(cfg, x, 0.0, 0.6, gh, GP_R, &mut rng, false) ^ &bx(x - 5.0, x + 5.0, -5.0, 5.0, WATER, 120.0));
        // tenon in the water plate; the mud round the post is open toward the tile edge, where it would be a sliver
        let (xt, rt) = (x - s * TENON_IN, pin_r(cfg));
        posts.push(cyl(xt, 0.0, 0.9, rt, WATER, cfg.seg(24)));
        seats.push(cyl(xt, 0.0, 0.8, rt + PLAY, WATER, cfg.seg(24)));
        seats.push(cyl(x, 0.0, WATER, FOOT_R + PLAY, 5.0, cfg.seg(32)));
        seats.push(bx(x.min(x + s * 5.0), x.max(x + s * 5.0), -FOOT_R - PLAY, FOOT_R + PLAY, WATER, WATER + 5.0));
        posts.push(cone(x, 0.0, gh - 0.05, GP_R, cfg.r_feature(cfg.fdm_min(0.55, 0.7)), 2.4 * GP_R, cfg.seg(24)));
        mounds.push(footing(cfg, x, 0.0, WATER, FOOT_R + PLAY + 0.8, &mut rng, "mud"));
        for zl in [top + 4.0, z_lin - 3.2] {
            posts.push(stilts_lashing(cfg, x, 0.0, zl, GP_R * 1.05, 2));
        }
        posts.push(impaled_skull(cfg, x, 0.0, gh + 2.4 * GP_R, 1.0, -12.0 * s));
        // knee brace on the inside from post to lintel
        posts.push(rod(v(x, 1.0, z_lin - 9.0), v(x - s * 5.5, 1.0, z_lin - 0.4), cfg.r_haft(0.8), cfg.seg(24)));
    }
    let lr = 1.6;
    posts.push(cyl_x(0.0, z_lin, lr, -GP_X - 1.0, GP_X + 1.0, cfg.seg(24)));
    posts.push(cyl_x(0.0, z_lin, lr * 0.9, -GP_X + 0.9, GP_X - 0.9, cfg.seg(24)).translate(0.0, 1.0, 0.0));
    for [x, rot] in [[-5.5, 15.0], [0.0, 0.0], [5.5, -15.0]] {
        let (sk, _) = skull(cfg, cfg.pick(0.75, 0.9), false);
        posts.push(sk.rotate(0.0, 0.0, rot).translate(x, 0.9, z_lin + lr - 0.8));
    }
    let deco = vec![
        reeds(cfg, 11.0, -10.5, 3, &mut rng, 2.4, 0.6, [5.0, 7.0]),
        reeds(cfg, -10.6, 10.2, 3, &mut rng, 2.4, 0.5, [5.0, 7.0]),
    ];
    let tile = bx(-HX, HX, -HX, HX, -1.0, 120.0);
    let base = &diff(&union(&[vec![plate], piles, feet, braces, mounds, deco].concat()), &seats) ^ &tile;
    let gate = &union(&posts) ^ &tile;
    // deck with the gate leaves; notched round the gateposts
    let (deck_, top) = deck(cfg, &[(-hw, hw, -EDGE, EDGE, "y", vec!["x0", "x1", "y0", "y1"])], &mut rng, 8.0, &pile_xy);
    let deck_ = diff(
        &deck_,
        &[-1.0, 1.0]
            .into_iter()
            .map(|s| cyl(s * GP_X, 0.0, Z_P - 1.0, FOOT_R + 0.45, 10.0, cfg.seg(32)))
            .collect::<Vec<_>>(),
    );
    let zl0 = top - 0.1;
    // inner face of the gatepost notch
    let x_in = GP_X - FOOT_R - 0.45;
    let mut leaves = vec![leaf(cfg, -x_in, -0.15, zl0, &mut rng)];
    let east = leaf(cfg, 0.15, x_in, zl0, &mut rng);
    leaves.push(east.translate(-x_in, 0.0, 0.0).rotate(0.0, 0.0, -78.0).translate(x_in - 0.6, 0.8, 0.0));
    let deck_ = union(&[vec![deck_], leaves].concat());
    let mut pieces = vec![
        ("base", base),
        ("deck", deck_),
        ("gate", gate),
        ("palisade_w", segment(cfg, seed + 1, &[Stake(2), Stake(6), Rail(-6.0), Spike]).translate(-G, 0.0, 0.0)),
        ("palisade_e", segment(cfg, seed + 2, &[Stake(3), Stake(7), Rail(4.5), Spike]).translate(G, 0.0, 0.0)),
    ];
    make_room(&mut pieces, "deck", "base", 60.0, 1.0);
    // the lashings of the gateposts come down past the hinge ends of the leaves
    make_room(&mut pieces, "deck", "gate", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Skull (no candle) pushed down onto a stake whose point is at z_tip, the point inside the cranium.
fn impaled_skull(cfg: &Cfg, x: f64, y: f64, z_tip: f64, s: f64, rot: f64) -> Manifold {
    let (sk, _) = skull(cfg, s, false);
    let k = s * cfg.pick(1.0, 1.25);
    sk.rotate(0.0, 0.0, rot).translate(x, y, z_tip - 3.2 * k)
}

/// Skull hung by a cord L mm long from z_top (a rail or crossbar).
fn hanging_skull(cfg: &Cfg, x: f64, y: f64, z_top: f64, l: f64, s: f64, rot: f64) -> Manifold {
    let (sk, _) = skull(cfg, s, false);
    let k = s * cfg.pick(1.0, 1.25);
    let zc = z_top - l;
    let cord = rod(v(x, y, z_top + 0.3), v(x, y, zc - 0.5), cfg.r_haft(0.4), cfg.seg(24));
    union(&[cord, sk.rotate(0.0, 0.0, rot).translate(x, y, zc - 4.5 * k)])
}

/// Sharpened stake driven into the water bed at (x, y), leaning `tilt` degrees out towards -Y.
fn spike(cfg: &Cfg, x: f64, y: f64, h: f64, r: f64, tilt: f64, rng: &mut Rng) -> Manifold {
    let st = log(cfg, 0.0, 0.0, -0.6, h, r, rng, Log { vary: false, tip: cfg.fdm_min(0.6, 0.9), tl: 2.6, ..Log::default() });
    st.rotate(tilt, 0.0, 0.0).translate(x, y, 0.6)
}

/// One palisade segment on a 1x1 water plate centered at the origin: nine sharpened stakes on y = 0
/// with mud heaped at their feet, two lashed rails on the inside, a raking prop, three sharpened
/// spikes leaning out over the water in front, and skull warnings (skulls).
fn segment(cfg: &Cfg, seed: i64, skulls: &[Warning]) -> Manifold {
    let mut rng = Rng::new(seed as u64);
    let plate = water_plate(cfg, 1.0, 1.0, &mut rng, &[], None, &[]);
    let xs = linspace(-10.4, 10.4, 9).collect::<Vec<_>>();
    let mut parts = vec![plate];
    let mut tips = Vec::new();
    for x in xs.iter().copied() {
        let h = rng.uniform(27.0, 32.0);
        let r = STAKE_R + rng.uniform(-0.1, 0.04);
        let lean = [rng.uniform(-2.5, 2.5), rng.uniform(-2.0, 2.0)];
        let st = log(cfg, 0.0, 0.0, -0.6, h, r, &mut rng, Log { vary: false, ..Log::default() })
            .rotate(lean[0], lean[1], 0.0)
            .translate(x, 0.0, 0.6);
        parts.push(st);
        let tip_h = h - 0.6 + 2.4 * r;
        let (a, b) = (lean[0].to_radians(), lean[1].to_radians());
        tips.push(v(x + tip_h * b.sin(), -tip_h * a.sin(), 0.6 + tip_h * a.cos() * b.cos()));
    }
    // mud heaped along the foot of the stakes
    for x in linspace(-10.0, 10.0, 6) {
        parts.push(sphere(1.0, cfg.seg(24)).scale(2.6, 2.8, 1.5).translate(x, 0.0, WATER - 0.3));
    }
    // lashed rails on the inside (+Y), ending short of the tile edges
    let yr = STAKE_R + 0.7;
    let rr = cfg.r_haft(0.9);
    for zr in [9.0, 21.0] {
        parts.push(cyl_x(yr, zr, rr, -11.6, 11.6, cfg.seg(16)));
        for x in xs.iter().copied().skip(1).step_by(3) {
            parts.push(rod(v(x, yr - 0.4, zr - 1.3), v(x, yr - 0.4, zr + 1.3), rr + 0.35, cfg.seg(24)));
        }
    }
    // raking prop on the inside
    parts.push(rod(v(-4.0, 10.0, 0.6), v(-4.0, yr, 19.5), cfg.r_haft(0.95), cfg.seg(24)));
    parts.push(footing(cfg, -4.0, 10.0, WATER, 1.0, &mut rng, "mud"));
    // spikes leaning out over the water in front
    let spikes = [[-7.5, -4.5, 10.0, 32.0_f64], [0.5, -5.0, 11.0, 28.0], [8.0, -4.2, 9.5, 34.0]];
    for [x, y, h, t] in spikes.iter().copied() {
        parts.push(spike(cfg, x, y, h, 1.2, t, &mut rng));
        parts.push(footing(cfg, x, y, WATER, 1.2, &mut rng, "mud"));
    }
    for kind in skulls.iter().copied() {
        match kind {
            Warning::Stake(k) => {
                let tip: V3 = tips[k];
                parts.push(impaled_skull(cfg, tip[0], tip[1], tip[2], 0.95, rng.uniform(-20.0, 20.0)));
            }
            Warning::Rail(x) => parts.push(hanging_skull(cfg, x, yr + 0.1, 21.0 - 0.8, 2.0, 0.8, rng.uniform(-15.0, 15.0))),
            // pushed onto the spike along its axis, tilted with it
            Warning::Spike => {
                let [x, y, h, t] = spikes[1];
                let l = h - 0.6 + 2.4 * 1.2;
                let (ty, tz) = (y - l * t.to_radians().sin(), 0.6 + l * t.to_radians().cos());
                let k = 0.8 * cfg.pick(1.0, 1.25);
                parts.push(skull(cfg, 0.8, false).0.translate(0.0, 0.0, -3.0 * k).rotate(t, 0.0, 0.0).translate(x, ty, tz));
            }
        }
    }
    parts.extend([
        reeds(cfg, -9.0, -10.0, 4, &mut rng, 2.4, 1.0, [5.0, 8.0]),
        reeds(cfg, 9.5, 8.5, 4, &mut rng, 2.4, 1.0, [5.0, 8.0]),
        lily_pad(cfg, -3.5, -10.5, 1.6, &mut rng),
        lily_pad(cfg, 4.5, 9.5, 1.5, &mut rng),
    ]);
    &union(&parts) ^ &bx(-HX, HX, -HX, HX, 0.0, 100.0)
}

/// Gate leaf at y = 0 standing on z0: a row of vertical logs flattened to a 1.4 mm (FDM 1.6 mm) slab,
/// sharpened at the top, with two battens and a diagonal brace on the inside (+Y).
fn leaf(cfg: &Cfg, x0: f64, x1: f64, z0: f64, rng: &mut Rng) -> Manifold {
    let th = cfg.fdm_min(1.4, 1.6) / 2.0;
    let h = 27.5;
    let n = (((x1 - x0) / 2.0).round_ties_even() as i64).max(4);
    let xs = linspace(x0 + 1.0, x1 - 1.0, n as usize).collect::<Vec<_>>();
    let mut cols = Vec::new();
    for x in xs.iter().copied() {
        let hh = h + rng.uniform(-0.6, 0.6);
        cols.push(cyl(x, 0.0, z0, 1.0, hh, cfg.seg(16)));
        cols.push(cone(x, 0.0, z0 + hh - 0.05, 1.0, cfg.r_feature(cfg.fdm_min(0.35, 0.55)), 2.2, cfg.seg(16)));
    }
    let body = &union(&cols) ^ &bx(x0, x1, -th, th, z0, z0 + h + 3.0);
    let (yb0, yb1) = (th - 0.1, th + cfg.pick(0.8, 1.0));
    let bat = [4.0, 22.0].into_iter().map(|zz| bx(x0, x1, yb0, yb1, z0 + zz, z0 + zz + 2.0)).collect::<Vec<_>>();
    let brace = hull(&[bx(x0, x0 + 1.6, yb0, yb1, z0 + 5.6, z0 + 7.2), bx(x1 - 1.6, x1, yb0, yb1, z0 + 20.4, z0 + 22.0)]);
    union(&[vec![body], bat, vec![brace]].concat())
}

/// Skull lantern resting on z = 0, facing -Y, about 4 s mm wide: a domed cranium, cheek and jaw
/// masses, two deep eye sockets, a nose hole and a mouth groove. candle=True: a stub candle with
/// a wax drip and a flame on the crown. Returns (skull, top_z).
fn skull(cfg: &Cfg, mut s: f64, candle: bool) -> (Manifold, f64) {
    let sg = cfg.seg(32);
    let cran = sphere(1.0, sg).scale(2.0, 2.3, 2.0).translate(0.0, 0.35, 2.7);
    let face = sphere(1.0, sg).scale(1.75, 1.4, 1.45).translate(0.0, -1.0, 1.9);
    let jaw = sphere(1.0, sg).scale(1.35, 1.25, 1.0).translate(0.0, -1.25, 1.0);
    let sk = &union(&[cran, face, jaw]) ^ &bx(-5.0, 5.0, -5.0, 5.0, 0.0, 10.0);
    // FDM: sockets further apart, a smaller nose hole and a lower, shallower mouth, so the bone between them is not a sliver
    let [er, ex] = cfg.choose([0.62, 0.78], [0.58, 0.98]);
    let mut cuts = [-1.0, 1.0]
        .into_iter()
        .map(|sx| sphere(er, cfg.seg(20)).scale(1.0, 1.1, 1.0).translate(sx * ex, -2.25, 2.55))
        .collect::<Vec<_>>();
    cuts.push(sphere(cfg.pick(0.36, 0.4), cfg.seg(16)).scale(1.0, 1.4, 1.2).translate(0.0, -2.35, 1.75));
    cuts.push(bx(-1.05, 1.05, -3.5, cfg.pick(-1.9, -2.1), cfg.pick(1.05, 0.5), cfg.pick(1.37, 0.9)));
    // tooth notches along the upper row
    if !cfg.fdm {
        cuts.extend([-0.55, 0.0, 0.55].into_iter().map(|x| bx(x - 0.15, x + 0.15, -3.5, -2.0, 1.3, 1.7)));
    }
    let sk = diff(&sk, &cuts);
    let mut top = 4.7;
    let mut parts = vec![sk];
    if candle {
        let cr = cfg.pick(0.7, 0.8);
        parts.push(cyl(0.0, 0.4, top - 0.3, cr, 2.0, cfg.seg(20)));
        parts.push(sphere(1.0, cfg.seg(16)).scale(cr + 0.15, cr + 0.15, 0.6).translate(0.0, 0.4, top - 0.1));
        parts.push(sphere(0.55, cfg.seg(16)).scale(0.7, 0.7, 1.0).translate(cr * 0.7, 0.0, top + 0.9));
        parts.push(sphere(cfg.pick(0.48, 0.55), cfg.seg(16)).scale(1.0, 1.0, 1.7).translate(0.0, 0.4, top + 2.2));
        top += 3.4;
    }
    // FDM: a larger skull keeps the socket rims at the 1 mm minimum
    s *= cfg.pick(1.0, 1.25);
    (union(&parts).scale(s, s, s), top * s)
}

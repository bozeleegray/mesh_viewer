//! Bog-Iron Forge (2x2): a smithy on a raised mud island that fills the back of a water base.
//! A wattle smithy with a wide 30 mm doorway holds a raised clay smithing hearth with glowing coals,
//! worked by a foot bellows, an anvil on a hooped log stump, a quench tub with tongs, a tool board of
//! hammer, tongs and fuller, a basket of charcoal and a stack of blooms and bars. In the yard a clay
//! bloomery furnace (open shaft, tapping arch with a slag puddle) is blown through a clay tuyere by a
//! second foot bellows; a heap of raked bog ore with a shovel in it, a basket of ore and a woodpile
//! stand on the bank; a punt loaded with ore and a rake is drawn up in the water at the front. The
//! reed-thatch roof lifts off and carries a ridge smoke vent over the hearth. Pieces: base, roof.
use crate::geom::{M3, V3, linspace, v};
use crate::kits::swamp::{WATER, barrel, basket, lily_pad, punt, reeds, ridge_bands, water_plate, wattle_house};
use crate::kits::village::{
    G, T, arange, bx, cone, cyl, cyl_x, cyl_y, diff, hull, make_room, nonzero, place, prism, prism_on, rod, sphere, union,
};
use crate::kits::village_props::anvil;
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 313;
    let mut rng = Rng::new(seed as u64);
    let hx = G - 0.05;
    // ground level of the island
    let zg = WATER + 1.8;
    // front edge of the island top
    let y_edge = -12.5;
    // base: water and island
    let plate = water_plate(cfg, 2.0, 2.0, &mut rng, &[], None, &[]);
    let island = hull(&[
        bx(-G - 1.0, G + 1.0, y_edge - 3.0, G + 1.0, WATER - 0.4, WATER - 0.39),
        bx(-G - 1.0, G + 1.0, y_edge, G + 1.0, zg - 0.01, zg),
    ]);
    let lumps = arange(-22.0, 23.0, 5.0)
        .into_iter()
        .map(|xx| {
            sphere(1.0, cfg.seg(24)).scale(rng.uniform(2.2, 3.4), rng.uniform(1.6, 2.2), 1.0).translate(
                xx + rng.uniform(-1.0, 1.0),
                y_edge - 1.2 + rng.uniform(-0.4, 0.4),
                zg - 0.7,
            )
        })
        .collect::<Vec<_>>();
    let mut ground = &union(&[vec![island], lumps].concat()) ^ &bx(-G, G, -G, G, 0.5, zg + 0.3);
    if !cfg.fdm {
        let pocks = (0..10)
            .map(|_| {
                sphere(0.6, 12).scale(1.4, 1.0, 0.6).rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(
                    rng.uniform(-6.0, 9.0),
                    rng.uniform(-11.0, -4.0),
                    zg + 0.05,
                )
            })
            .collect::<Vec<_>>();
        ground = diff(&ground, &pocks);
    }
    // smithy (hut-local: floor at z = 0 on the ground)
    let (w, d, hw) = (28.0, 22.0, 34.0);
    // hut x -23.5 .. 4.5, y -3 .. 19
    let (hcx, hcy) = (-9.5, 8.0);
    let door = [0.0, 16.0, 30.0];
    let windows = vec![("left", 0.0, 14.0, 7.0, 7.0), ("back", 6.0, 15.0, 8.0, 7.0)];
    let walls = wattle_house(cfg, w, d, hw, &mut rng, door, &windows, None, 1.9, false);
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let mut inner = vec![smith_hearth(cfg, -ix + 0.2, -3.5, 1.5, iy + 0.1, 6.0, &mut rng)];
    let bel = foot_bellows(cfg, 0.0, 10.0, 0.0, -0.1).rotate(0.0, 0.0, 180.0).translate(9.2, 5.0, 0.0);
    inner.push(bel);
    inner.push(stump_anvil(cfg, 2.5, -3.0, -0.1, -10.0, 1.3));
    inner.push(quench_tub(cfg, -8.5, -5.5, -0.1, 2.8, 3.6));
    inner.push(tool_board(cfg, ix + 0.05, -6.0, 1.0, 13.0));
    let coal = basket(cfg, -1.8, -6.5, -0.1, 2.0, 2.6, 3.2, 0, None);
    let coal = union(
        &[
            vec![coal.clone()],
            (0..6)
                .map(|_| {
                    sphere(rng.uniform(0.55, 0.75), cfg.seg(12)).translate(
                        -1.8 + rng.uniform(-1.2, 1.2),
                        -6.5 + rng.uniform(-1.2, 1.2),
                        2.7 + rng.uniform(0.0, 0.4),
                    )
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    inner.push(coal);
    let blooms = [[0.0, 0.0], [2.4, 1.6]]
        .into_iter()
        .map(|[dx, dy]| sphere(1.0, cfg.seg(20)).scale(1.8, 1.5, 1.1).translate(8.5 + dx, -7.0 + dy, 0.8))
        .collect::<Vec<_>>();
    let mut bars = (0..3).map(|k| bx(5.5, 11.0, -1.0 + k as f64 * 1.4, k as f64 * 1.4, -0.1, 0.9)).collect::<Vec<_>>();
    bars.push(bx(6.0, 10.5, -0.6, 2.4, 0.85, 1.85));
    inner.extend(blooms);
    inner.extend(bars);
    let smithy = union(&[vec![walls], inner].concat()).translate(hcx, hcy, zg);
    // yard
    let (fx, fy) = (15.5, 12.0);
    let (furnace, tu) = clay_furnace(cfg, fx, fy, zg, &mut rng, 17.0, 5.2, 3.6);
    let yb = foot_bellows(cfg, 0.0, 9.0, 0.0, zg - 0.1).rotate(0.0, 0.0, 90.0);
    // nozzle tip 1.4 mm inside the tuyere mouth
    let yb = yb.translate(fx, tu[1] - 11.4 + 1.4, 0.0);
    let ore = ore_pile(cfg, 6.0, -8.0, zg, 4.6, 3.6, 2.8, &mut rng, 16);
    let shovel_ = shovel(cfg, v(7.6, -7.4, zg + 1.6), v(10.5, -5.2, zg + 11.0), 2.6, 3.2);
    let obasket = basket(cfg, 11.5, -10.0, zg - 0.1, 2.0, 2.5, 3.0, 0, None);
    let obasket = union(
        &[
            vec![obasket.clone()],
            (0..5)
                .map(|_| {
                    sphere(rng.uniform(0.6, 0.8), cfg.seg(12)).translate(
                        11.5 + rng.uniform(-1.0, 1.0),
                        -10.0 + rng.uniform(-1.0, 1.0),
                        zg + 2.5 + rng.uniform(0.0, 0.5),
                    )
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let mut wood = Vec::new();
    for yy in [-6.6, -4.6, -2.6] {
        wood.push(cyl_x(yy, zg + 1.0, 1.1, 19.5, 24.5, cfg.seg(16)));
    }
    for yy in [-5.6, -3.6] {
        wood.push(cyl_x(yy, zg + 2.7, 1.1, 19.8, 24.2, cfg.seg(16)));
    }
    let barrel_ = barrel(cfg, 21.5, 21.5, zg - 0.1, 2.4, 5.0);
    let yard = [vec![furnace, yb, ore, shovel_, obasket, barrel_], wood].concat();
    // water at the front: punt with ore and a rake (resin only, as in #299: its raked ends
    // sample thin at the FDM wall), reeds and lily pads
    let mut boat = Vec::new();
    if !cfg.fdm {
        let (px, py, pzb) = (-9.0, -19.5, WATER - 0.9);
        boat.push(punt(cfg, px, py, pzb, 18.0, 7.0, 0.0));
        boat.extend((0..9).map(|_| {
            sphere(rng.uniform(0.7, 1.0), cfg.seg(12)).translate(
                px + rng.uniform(-4.5, 4.5),
                py + rng.uniform(-1.6, 1.6),
                pzb + 1.6 + rng.uniform(0.0, 0.4),
            )
        }));
        boat.push(rod(v(px - 7.0, py + 2.2, pzb + 2.9), v(px + 9.0, py + 1.0, pzb + 2.9), cfg.r_haft(0.5), cfg.seg(12)));
        boat.push(bx(px + 8.6, px + 9.4, py - 0.6, py + 2.6, pzb + 2.5, pzb + 3.3));
    }
    let deco = vec![
        reeds(cfg, -22.5, -22.0, 6, &mut rng, 2.4, 1.5, [6.0, 9.0]),
        reeds(cfg, 20.0, -21.0, 7, &mut rng, 2.4, 1.6, [7.0, 12.0]),
        reeds(cfg, 5.5, -22.5, 4, &mut rng, 2.4, 1.2, [5.0, 8.0]),
        reeds(cfg, -23.0, -13.5, 3, &mut rng, 2.4, 1.0, [5.0, 7.0]),
        lily_pad(cfg, 12.0, -20.0, 2.0, &mut rng),
        lily_pad(cfg, 1.0, -17.0, 1.8, &mut rng),
        lily_pad(cfg, -22.0, -17.5, 1.6, &mut rng),
    ];
    let base = &union(&[vec![plate, ground, smithy], yard, boat, deco].concat()) ^ &bx(-hx, hx, -hx, hx, -1.0, 100.0);
    // roof: reed thatch with a plank smoke vent over the hearth
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, info) = gable_roof(cfg, w, d, hw, &mut rng_r, 50.0, "thatch", 2.6, 1.8, 2.4, "plank", None, None, 3.0, None);
    let vx = -7.5;
    let (cut, cap) = ridge_vent(cfg, 6.0, info.ridge_top, 11.0, 3.0, 50.0);
    let roof = union(&[
        diff(&roof, &[cut.translate(vx, 0.0, 0.0)]),
        cap.translate(vx, 0.0, 0.0),
        ridge_bands(cfg, info.ridge_top, &[-12.5, -2.0, 4.0, 10.0], 3.4),
    ])
    .translate(hcx, hcy, zg);
    let mut pieces = vec![("base", base), ("roof", roof)];
    make_room(&mut pieces, "base", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// One foot bellows along X, nozzle at x1: a fixed bottom board, a top board hinged at the
/// nozzle end and raised at the back, the leather between them gathered in pleats, a foot cleat
/// on the top board and a tapered iron nozzle.
fn foot_bellows(cfg: &Cfg, x0: f64, x1: f64, yc: f64, z0: f64) -> Manifold {
    let wb = 5.2;
    let hb = cfg.fdm_min(0.9, 1.2);
    let bot = bx(x0, x1, yc - wb / 2.0, yc + wb / 2.0, z0, z0 + hb);
    // back end of the top board above the bottom one
    let lift = 4.6;
    let top = prism_on(
        &[[x0, z0 + hb + lift], [x1, z0 + hb + 0.4], [x1, z0 + 2.0 * hb + 0.4], [x0, z0 + 2.0 * hb + lift]],
        yc - wb / 2.0,
        yc + wb / 2.0,
        M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]),
        v(0.0, 0.0, 0.0),
    );
    // leather: a wedge slightly inset from the boards, with horizontal pleat grooves
    let mut leather = prism_on(
        &[[x0 + 0.8, z0 + hb - 0.05], [x1 - 0.3, z0 + hb - 0.05], [x1 - 0.3, z0 + hb + 0.45], [x0 + 0.8, z0 + hb + lift + 0.05]],
        yc - wb / 2.0 + 0.6,
        yc + wb / 2.0 - 0.6,
        M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]),
        v(0.0, 0.0, 0.0),
    );
    if !cfg.fdm {
        let mut pleats = Vec::new();
        for f in [0.33, 0.66] {
            let zc = z0 + hb + f * lift;
            pleats.push(
                &bx(x0 + 0.6, x1 - 4.0, yc - wb / 2.0, yc + wb / 2.0, zc - 0.17, zc + 0.17)
                    - &bx(x0 + 0.6 + 0.5, x1 - 4.0 + 1.0, yc - wb / 2.0 + 0.95, yc + wb / 2.0 - 0.95, zc - 1.0, zc + 1.0),
            );
        }
        leather = diff(&leather, &pleats);
    }
    let cleat =
        bx(x0 + 1.0, x0 + 2.4, yc - wb / 2.0 + 0.6, yc + wb / 2.0 - 0.6, z0 + 2.0 * hb + lift - 1.0, z0 + 2.0 * hb + lift + 0.9);
    // r 0.85: the two nozzles sit 1.6 mm apart, so at r 0.8 they touched along a line (#511)
    let nozzle = rod(v(x1 - 0.5, yc, z0 + hb + 0.6), v(x1 + 2.4, yc, z0 + hb + 0.6), cfg.fdm_min(0.85, 1.0), 16);
    union(&[bot, top, leather, cleat, nozzle])
}

/// Raised smoke vent on a gable ridge (ridge along X, centered, roof slopes at `pitch` degrees):
/// returns (cut, add). The cut opens the whole thatch ridge roll (radius 3.4) for length L. A plank
/// curb 1.4 mm thick frames the opening and covers the cut ends of the thatch rows (a bare cut leaves
/// slivers of the row lips); four posts on the curb corners carry a small plank gable cap.
fn ridge_vent(cfg: &Cfg, l: f64, r_top: f64, w_cap: f64, h: f64, pitch: f64) -> (Manifold, Manifold) {
    // half-width of the opening
    let oy = 3.7;
    // curb wall
    let cw = 1.4;
    let cut = bx(-l / 2.0, l / 2.0, -oy, oy, r_top - 7.0, r_top + 6.0);
    // curb foot, inside the slab
    let z_in = r_top - (oy + cw) * pitch.to_radians().tan() - 0.6;
    let curb = &bx(-l / 2.0 - cw, l / 2.0 + cw, -oy - cw, oy + cw, z_in, r_top + 0.6)
        - &bx(-l / 2.0, l / 2.0, -oy, oy, z_in - 1.0, r_top + 2.0);
    let zc = r_top + h;
    // cap edge thickness
    let et = cfg.pick(0.9, 1.4);
    let pr = cfg.r_haft(0.6);
    let posts = [-1.0, 1.0]
        .into_iter()
        .flat_map(|sx| {
            [-1.0, 1.0]
                .into_iter()
                .map(move |sy| cyl(sx * (l / 2.0 + cw / 2.0), sy * (oy + cw / 2.0), r_top, pr, zc - r_top + 0.5, cfg.seg(16)))
        })
        .collect::<Vec<_>>();
    let mut cap = prism(
        &[
            [-w_cap / 2.0, zc],
            [w_cap / 2.0, zc],
            [w_cap / 2.0, zc + et],
            [0.0, zc + et + w_cap / 2.0 * 0.9],
            [-w_cap / 2.0, zc + et],
        ],
        -l / 2.0 - 1.8,
        l / 2.0 + 1.8,
    );
    let planks = arange(-l / 2.0 - 1.2, l / 2.0 + 1.3, 2.0)
        .into_iter()
        .map(|x| bx(x - 0.15, x + 0.15, -w_cap, w_cap, zc + 1.0, zc + 6.0))
        .collect::<Vec<_>>();
    if !cfg.fdm {
        cap = diff(
            &cap,
            &planks
                .iter()
                .map(|p| {
                    p ^ &(&prism(
                        &[
                            [-w_cap / 2.0 - 1.0, zc + et + 0.3 - 1.0],
                            [w_cap / 2.0 + 1.0, zc + et + 0.3 - 1.0],
                            [0.0, zc + et + w_cap / 2.0 * 0.9 + 1.0],
                        ],
                        -l,
                        l,
                    ) - &prism(
                        &[
                            [-w_cap / 2.0 - 1.0, zc + et - 0.3],
                            [w_cap / 2.0 + 1.0, zc + et - 0.3],
                            [0.0, zc + et - 0.3 + (w_cap / 2.0 + 1.0) * 0.9],
                        ],
                        -l,
                        l,
                    ))
                })
                .collect::<Vec<_>>(),
        );
    }
    (cut, union(&[vec![curb], posts, vec![cap]].concat()))
}

/// Clay bloomery furnace standing at z: a tapering shaft open at the top, built in coils
/// (resin: shallow coil grooves), a tapping arch at the foot facing -X with a slag puddle and
/// lumps in front, and a clay tuyere pipe entering low on the -Y side. Returns (furnace, tuyere
/// mouth point).
fn clay_furnace(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, h: f64, r0: f64, r1: f64) -> (Manifold, V3) {
    let sg = cfg.seg(48);
    let wt = cfg.pick(1.6, 1.8);
    let shaft = cone(x, y, z - 0.2, r0, r1, h + 0.2, sg);
    let bore = cone(x, y, z + 0.8, r0 - wt - 0.4, r1 - wt, h, sg);
    let mut cuts = vec![bore];
    if !cfg.fdm {
        for zc in arange(z + 2.0, z + h - 1.0, 2.2) {
            let rc = r0 + (r1 - r0) * (zc - z) / h;
            cuts.push(&cyl(x, y, zc - 0.17, rc + 1.0, 0.34, sg) - &cyl(x, y, zc - 1.0, rc - 0.25, 3.0, sg));
        }
    }
    let (aw, ah) = (3.6, 3.4);
    cuts.push(bx(x - r0 - 2.0, x - 1.0, y - aw / 2.0, y + aw / 2.0, z + 0.6, z + ah));
    cuts.push(cyl_x(y, z + ah, aw / 2.0, x - r0 - 2.0, x - 1.0, cfg.seg(24)));
    let rim = &cyl(x, y, z + h - 0.6, r1 + 0.5, 0.9, sg) - &cyl(x, y, z + h - 1.0, r1 - wt + 0.1, 3.0, sg);
    let lip = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            rod(
                v(x - r0 - 0.4, y + s * (aw / 2.0 + 0.5), z),
                v(x - r0 - 0.1, y + s * (aw / 2.0 + 0.5), z + ah + 0.6),
                0.8,
                cfg.seg(12),
            )
        })
        .collect::<Vec<_>>();
    let mut slag = vec![sphere(1.0, cfg.seg(24)).scale(3.4, 2.6, 0.7).translate(x - r0 - 2.2, y, z)];
    for _ in 0..4 {
        slag.push(sphere(rng.uniform(0.6, 0.9), cfg.seg(12)).translate(
            x - r0 - 2.0 + rng.uniform(-2.0, 2.0),
            y + rng.uniform(-2.0, 2.0),
            z + 0.4,
        ));
    }
    let tz = z + 1.6;
    let tu = v(x, y - r0 - 1.2, tz);
    let tuyere =
        vec![rod(tu, v(x, y - r0 + 1.6, tz + 0.6), 1.1, cfg.seg(16)), cyl_y(x, tz, 1.5, y - r0 - 0.6, y - r0 + 0.6, cfg.seg(20))];
    let f = diff(&union(&[vec![shaft, rim], lip, tuyere].concat()), &cuts);
    let f = diff(&f, &[rod(v(tu[0], tu[1] - 1.0, tz), v(x, y - r0 + 1.0, tz + 0.5), 0.55, cfg.seg(12))]);
    (union(&[vec![f], slag].concat()), tu)
}

/// Heap of raked bog-ore nodules: a low mound clipped at z, studded with rounded lumps.
fn ore_pile(cfg: &Cfg, x: f64, y: f64, z: f64, rx: f64, ry: f64, h: f64, rng: &mut Rng, n: i64) -> Manifold {
    let mound = sphere(1.0, cfg.seg(40)).scale(rx, ry, h).translate(x, y, z - 0.2);
    let mound = &mound ^ &bx(x - rx - 1.0, x + rx + 1.0, y - ry - 1.0, y + ry + 1.0, z - 0.3, z + h + 1.0);
    let mut lumps = Vec::new();
    for _ in 0..n {
        let a = rng.uniform(0.0, 2.0 * PI);
        let f = rng.uniform(0.0, 0.85).sqrt();
        let (px, py) = (x + rx * f * a.cos(), y + ry * f * a.sin());
        let pz = z - 0.2 + h * (1.0 - f * f).max(0.0).sqrt() - 0.3;
        let rr = rng.uniform(0.7, 1.2);
        lumps.push(
            sphere(1.0, cfg.seg(16))
                .scale(rr * 1.2, rr, rr * 0.85)
                .rotate(0.0, 0.0, rng.uniform(0.0, 180.0))
                .translate(px, py, pz),
        );
    }
    union(&[vec![mound], lumps].concat())
}

/// Shovel driven into a heap: blade (a thick plate) at `foot`, handle to `top` with a T grip.
fn shovel(cfg: &Cfg, foot: V3, top: V3, w: f64, l: f64) -> Manifold {
    let (foot, top) = (foot, top);
    let ax = (top - foot) / (top - foot).len();
    let t = cfg.fdm_min(0.7, 1.1);
    let blade = bx(-w / 2.0, w / 2.0, -t / 2.0, t / 2.0, -l, 0.4);
    let side = ax.cross(v(0.0, 0.0, 1.0));
    let side = side / nonzero(side.len(), 1.0);
    let fwd = ax.cross(side);
    let blade = place(&blade, M3([side, fwd, ax]), foot);
    let mut parts = vec![blade, rod(foot, top, cfg.r_haft(0.55), cfg.seg(12))];
    parts.push(rod(top - side * 1.3, top + side * 1.3, cfg.r_haft(0.5), cfg.seg(12)));
    union(&parts)
}

/// Low stave quench tub standing at z, filled with water to 0.7 mm below the rim, with two hoops
/// and a pair of tongs leaning on its rim.
fn quench_tub(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let wt = cfg.pick(0.9, 1.2);
    let tub = &cone(x, y, z, r * 0.9, r, h, cfg.seg(32)) - &cyl(x, y, z + h - 0.7, r - wt, 2.0, cfg.seg(32));
    let bh = cfg.fdm_min(0.6, 1.1);
    let hoops = [0.5, h - bh - 0.5]
        .into_iter()
        .map(|hh| {
            &cyl(x, y, z + hh, r * (0.9 + 0.1 * (hh + bh) / h) + 0.25, bh, cfg.seg(32))
                - &cyl(x, y, z + hh - 1.0, r * 0.9 - 0.5, bh + 2.0, cfg.seg(32))
        })
        .collect::<Vec<_>>();
    let tr = cfg.r_haft(0.45);
    let tongs = [-1.0, 1.0]
        .into_iter()
        .map(|s| rod(v(x + r - 0.6, y + s * 0.5, z + h - 0.9), v(x + r + 2.6, y + s * 0.9, z - 0.1 + tr), tr, cfg.seg(12)))
        .collect::<Vec<_>>();
    union(&[vec![tub], hoops, tongs].concat())
}

/// Anvil (buildings.anvil, scaled s) on a log stump with a sawn top and a binding hoop.
fn stump_anvil(cfg: &Cfg, x: f64, y: f64, z: f64, rot: f64, s: f64) -> Manifold {
    let hs = 4.5;
    let stump = cone(0.0, 0.0, -0.1, 2.9, 2.6, hs + 0.1, cfg.seg(32));
    let hoop = cyl(0.0, 0.0, hs - 1.6, 2.95, cfg.fdm_min(0.8, 1.1), cfg.seg(32));
    let a = anvil(cfg, 0.0, 0.0, 0.0).scale(s, s, s).translate(-1.0, 0.0, hs - 0.05);
    union(&[stump, hoop, a]).rotate(0.0, 0.0, rot).translate(x, y, z)
}

/// Raised clay smithing hearth on the floor (z = 0): a block with a rounded fire bowl in its
/// top holding glowing coals, a stone kerb on its front edge and a clay hood-back rising behind
/// the bowl to the wall.
fn smith_hearth(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, h: f64, rng: &mut Rng) -> Manifold {
    let blk = bx(x0, x1, y0, y1, -0.1, h);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0 - 0.5);
    let bowl = sphere(1.0, cfg.seg(32)).scale(2.6, 2.0, 1.6).translate(cx, cy, h);
    let blk = diff(&blk, &[bowl]);
    let coals = (0..7)
        .map(|_| {
            sphere(rng.uniform(0.6, 0.8), cfg.seg(12)).translate(
                cx + rng.uniform(-1.4, 1.4),
                cy + rng.uniform(-0.9, 0.9),
                h - 0.9,
            )
        })
        .collect::<Vec<_>>();
    let kerb = arange(x0 + 1.2, x1 - 0.8, 2.2)
        .into_iter()
        .map(|xx| sphere(1.0, cfg.seg(16)).scale(1.2, 0.9, 0.8).translate(xx, y0 + 0.4, h))
        .collect::<Vec<_>>();
    let back = bx(x0 + 1.0, x1 - 1.0, y1 - 1.6, y1, h - 0.1, h + 6.0);
    let mut cuts = Vec::new();
    if !cfg.fdm {
        cuts =
            [1.6, 3.4].into_iter().map(|zc| bx(x0 - 1.0, x1 + 1.0, y0 - 1.0, y0 + 0.3, zc - 0.17, zc + 0.17)).collect::<Vec<_>>();
    }
    union(&[vec![diff(&blk, &cuts), back], coals, kerb].concat())
}

/// Tool board on the inner face of the right wall (x = wall face): a plank with pegs from which
/// hang a hammer, a pair of tongs and a fuller.
fn tool_board(cfg: &Cfg, x: f64, y0: f64, y1: f64, z: f64) -> Manifold {
    let t = 0.9;
    let board = bx(x - t, x, y0, y1, z - 2.5, z + 0.6);
    let mut parts = vec![board];
    let pr = cfg.r_haft(0.45);
    for (k, yy) in linspace(y0 + 1.5, y1 - 1.5, 3).enumerate() {
        parts.push(rod(v(x - t + 0.1, yy, z - 0.4), v(x - t - 1.4, yy, z - 0.1), pr, cfg.seg(12)));
        // hammer: handle down, head at the bottom
        if k == 0 {
            parts.push(rod(v(x - t - 1.0, yy, z - 0.4), v(x - t - 1.0, yy, z - 6.5), pr, cfg.seg(12)));
            parts.push(bx(x - t - 1.7, x - t - 0.3, yy - 1.3, yy + 1.3, z - 7.6, z - 6.2));
        } else if k == 1 {
            // tongs: two long jaws
            for s in [-1.0, 1.0] {
                parts.push(rod(v(x - t - 1.0, yy, z - 0.4), v(x - t - 1.0, yy + s * 0.9, z - 8.0), pr, cfg.seg(12)));
            }
        } else {
            // fuller
            parts.push(rod(v(x - t - 1.0, yy, z - 0.4), v(x - t - 1.0, yy, z - 5.0), pr, cfg.seg(12)));
            parts.push(cyl(x - t - 1.0, yy, z - 7.0, 0.9, 2.0, cfg.seg(16)));
        }
    }
    union(&parts)
}

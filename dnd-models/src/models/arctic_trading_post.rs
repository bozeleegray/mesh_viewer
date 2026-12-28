//! Trading Post (3x2). Pieces: base, porch_roof, roof.
use crate::geom::v;
use crate::kits::arctic_village::{G, bundle, drift, fur, plank_floor, snow_cap, snow_roof, wedge_roof};
use crate::kits::swamp::{hanging_sign, round_pile};
use crate::kits::village::{T, arange, bx, cyl, cyl_x, cylinder, diff, hull, make_room, on_face, rod, union};
use crate::kits::village_masonry::log_walls;
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::kits::village_walls::door_leaf;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const P_W: f64 = 48.0;
const P_D: f64 = 24.0;
const P_HW: f64 = 46.0;
/// cabin centre y: walls y -3.5 .. 20.5
const P_CY: f64 = 8.5;
/// wall foot
const P_Z0: f64 = SNOW - 0.3;
/// floor / porch deck top above the wall foot
const P_FZ: f64 = 2.5;
/// front wall outer face
const P_YF: f64 = P_CY - P_D / 2.0;
/// front edge thick enough over the FDM pin-socket cones
const P_TF: f64 = 4.6;
/// front edge thick enough over the FDM pin-socket cones
const P_SLOPE: f64 = 10.0;
/// porch roof front / back edges
const P_RY0: f64 = -24.6;
/// porch roof front / back edges
const P_RY1: f64 = P_YF - 1.2;
/// porch post x
const P_PX: [f64; 4] = [-21.5, -9.0, 9.0, 21.5];
/// posts 3.1 mm in from the porch-roof front edge (socket wall >= 1.6 mm)
const P_PY: f64 = -21.5;
/// cabin-local inner faces of the back and east log walls (round logs)
const TP_YB: f64 = 9.6;
/// cabin-local inner faces of the back and east log walls (round logs)
const TP_XR: f64 = 21.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 199;
    let mut rng = Rng::new(seed as u64);
    let base = tp_base(cfg, &mut rng);
    let (roof, _) = snow_roof(cfg, P_W, P_D, P_HW, &mut Rng::new((seed + 1) as u64), 40.0, 2.4, 2.0, 0.6);
    let roof = roof.translate(0.0, P_CY, P_Z0);
    let porch = wedge_roof(
        cfg,
        -24.5,
        24.5,
        P_RY0,
        P_RY1,
        p_zb(),
        P_TF,
        P_SLOPE,
        &P_PX.into_iter().map(|x| [x, P_PY]).collect::<Vec<_>>(),
        &mut Rng::new((seed + 2) as u64),
        0.65,
    );
    // in the order they go on: make_room needs it
    let mut pieces = vec![("base", base), ("porch_roof", porch), ("roof", roof)];
    make_room(&mut pieces, "base", "porch_roof", 60.0, 80.0);
    make_room(&mut pieces, "porch_roof", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Pelt hung flat on a wall whose face is at y_back (pelt in the XZ plane, standing out toward -Y):
/// half-width a, half-height b.
fn pelt_v(cfg: &Cfg, xc: f64, y_back: f64, zc: f64, a: f64, b: f64, rng: &mut Rng) -> Manifold {
    fur(cfg, -a, a, -b, b, 0.0, rng).rotate(90.0, 0.0, 0.0).translate(xc, y_back, zc)
}

/// Pelt hanging in the YZ plane centered on x = xc: half-width a along Y, half-height b.
fn pelt_x(cfg: &Cfg, xc: f64, yc: f64, zc: f64, a: f64, b: f64, rng: &mut Rng) -> Manifold {
    let t = cfg.pick(1.0, 1.3);
    fur(cfg, -a, a, -b, b, 0.0, rng).rotate(90.0, 0.0, 0.0).rotate(0.0, 0.0, 90.0).translate(xc - t / 2.0, yc, zc)
}

/// Porch-roof underside (world z): its back top edge sits 1.6 mm under the cabin eave.
fn p_zb() -> f64 {
    let top = P_Z0 + P_HW - 1.6;
    top - P_TF - (P_RY1 - P_RY0) * P_SLOPE.to_radians().tan()
}

fn tp_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (w, d, hw) = (P_W, P_D, P_HW);
    let walls = log_walls(cfg, w, d, hw, 1.5, 2.9, 3.2);
    let (dw, dh) = (12.0, P_FZ + 30.0);
    let mut cuts = vec![on_face(&bx(-dw / 2.0, dw / 2.0, -4.0, T + 3.0, P_FZ, dh), "front", w, d)];
    for face in ["left", "right"] {
        cuts.push(on_face(&bx(-3.5, 3.5, -4.0, T + 3.0, 17.0, 24.0), face, w, d));
    }
    let mut adds = vec![on_face(&cyl_x(-0.6, dh + 1.1, 1.3, -dw / 2.0 - 2.0, dw / 2.0 + 2.0, cfg.seg(20)), "front", w, d)];
    adds.extend(
        [-1.0, 1.0]
            .into_iter()
            .map(|s| on_face(&bx(s * (dw / 2.0 + 0.6) - 0.7, s * (dw / 2.0 + 0.6) + 0.7, -1.6, 0.5, 0.0, dh), "front", w, d)),
    );
    for face in ["left", "right"] {
        // sills
        adds.push(on_face(&bx(-4.6, 4.6, -1.8, 0.5, 15.8, 17.0), face, w, d));
        // heads
        adds.push(on_face(&bx(-4.6, 4.6, -1.6, 0.5, 24.0, 25.2), face, w, d));
    }
    let walls = diff(&union(&[vec![walls], adds].concat()), &cuts);
    let leaf =
        on_face(&door_leaf(cfg, dw / 2.0 + 1.4, dw / 2.0 + 1.4 + dw, P_FZ, dh - 0.4).translate(0.0, -1.0, 0.0), "front", w, d);
    let mut inner = vec![plank_floor(cfg, w, d, P_FZ)];
    let zf = P_FZ;
    let mut counter = bx(-16.0, 6.0, 1.5, 4.0, zf - 0.1, zf + 9.0);
    if !cfg.fdm {
        counter = diff(
            &counter,
            &arange(-13.4, 6.0, 2.6).into_iter().map(|x| bx(x - 0.17, x + 0.17, 1.2, 1.8, zf, zf + 8.4)).collect::<Vec<_>>(),
        );
    }
    inner.extend([counter, bx(-16.6, 6.6, 1.0, 4.6, zf + 9.0, zf + 10.0)]);
    inner.push(fur(cfg, -13.0, -5.0, 1.4, 4.2, zf + 9.9, rng));
    inner.push(fur(cfg, -12.0, -6.0, 1.6, 4.0, zf + 9.9 + cfg.pick(1.0, 1.3), rng));
    for [bx_, by] in [[-19.0, 7.5], [-18.5, 2.6]] {
        inner.push(cyl(bx_, by, zf - 0.1, 2.2, 6.0, cfg.seg(32)));
        inner.push(cyl(bx_, by, zf + 1.2, 2.45, cfg.fdm_min(0.8, 1.0), cfg.seg(32)));
        inner.push(cyl(bx_, by, zf + 4.0, 2.45, cfg.fdm_min(0.8, 1.0), cfg.seg(32)));
    }
    inner.push(bundle(cfg, 15.0, 6.0, zf, 3.6, 2.0, 1.8, 20.0, &[-0.45, 0.0, 0.45]));
    inner.extend(tp_fittings(cfg, zf));
    let cabin = union(&[vec![walls, leaf], inner].concat()).translate(0.0, P_CY, P_Z0);
    // pelts nailed to the front wall
    let yb = P_YF - 0.9;
    let pelts = vec![pelt_v(cfg, -15.0, yb, P_Z0 + 20.0, 3.5, 4.8, rng), pelt_v(cfg, 17.5, yb, P_Z0 + 19.0, 3.2, 4.4, rng)];
    // porch deck, step and posts
    let zd = P_Z0 + P_FZ;
    let mut deck = bx(-24.0, 24.0, P_RY0, P_YF + 0.5, P_Z0, zd);
    if !cfg.fdm {
        deck = diff(
            &deck,
            &arange(P_RY0 + 2.6, P_YF - 0.5, 2.6)
                .into_iter()
                .map(|y| bx(-24.5, 24.5, y - 0.17, y + 0.17, zd - 0.3, zd + 0.1))
                .collect::<Vec<_>>(),
        );
    }
    let step = bx(-6.0, 6.0, -25.3, P_RY0 + 0.2, P_Z0, P_Z0 + 1.3);
    let zb = p_zb();
    let posts = P_PX.into_iter().map(|x| round_pile(cfg, x, P_PY, zd - 0.5, zb, 1.4, rng, true)).collect::<Vec<_>>();
    let ledger = cyl_x(P_YF - 1.8, zb - 1.1, 1.1, -22.5, 22.5, cfg.seg(20));
    // fur display poles from the outer posts back to the wall, hung with pelts
    let zr = zd + 23.0;
    let mut show = Vec::new();
    let pr = cfg.r_haft(0.6);
    for sx in [-1.0, 1.0] {
        let x = sx * P_PX[3];
        show.push(rod(v(x, P_PY, zr), v(x, P_YF - 0.6, zr), pr, cfg.seg(16)));
        for [yc, b] in [[-18.6, 4.8], [-13.4, 4.2], [-8.2, 4.6]] {
            show.push(pelt_x(cfg, x, yc, zr - b + 0.6, 2.2, b, rng));
        }
    }
    // crate of folded furs at the front right
    let mut fur_crate = bx(12.5, 18.5, -17.0, -12.0, zd - 0.1, zd + 4.0);
    if !cfg.fdm {
        fur_crate = diff(
            &fur_crate,
            &[zd + 1.4, zd + 2.7]
                .into_iter()
                .map(|z| &bx(12.4, 18.6, -17.1, -11.9, z - 0.17, z + 0.17) - &bx(12.8, 18.2, -16.7, -12.3, z - 1.0, z + 1.0))
                .collect::<Vec<_>>(),
        );
    }
    show.extend([
        fur_crate,
        fur(cfg, 12.8, 18.2, -16.7, -12.3, zd + 3.9, rng),
        fur(cfg, 13.2, 17.8, -16.4, -12.6, zd + 3.9 + cfg.pick(1.0, 1.3), rng),
    ]);
    // hanging sign on a bracket from the post at x = 9
    let za = zb - 3.0;
    let mut sign = vec![
        rod(v(9.0, P_PY, za), v(17.5, P_PY, za), 0.6, cfg.seg(16)),
        rod(v(9.6, P_PY, za - 5.0), v(13.5, P_PY, za - 0.3), cfg.r_haft(0.5), cfg.seg(12)),
        hanging_sign(cfg, 11.0, 16.5, P_PY, za - 10.5, za - 4.5),
    ];
    for x in [12.0, 15.5] {
        sign.push(rod(v(x, P_PY, za - 4.8), v(x, P_PY, za), cfg.pick(0.45, 0.55), cfg.seg(10)));
    }
    // snow
    let mut snow =
        [-1.0, 1.0].into_iter().map(|sx| snow_cap(cfg, sx * 23.0, P_RY0 + 1.6, zd - 0.1, 2.0, 1.6, 0.8)).collect::<Vec<_>>();
    snow.extend([
        drift(cfg, -26.5, P_CY + 4.0, SNOW - 0.1, 5.0, 1.8, 2.4, 90.0),
        drift(cfg, 27.0, P_CY - 2.0, SNOW - 0.1, 5.5, 1.6, 2.2, 90.0),
        drift(cfg, 6.0, P_CY + P_D / 2.0 + 3.0, SNOW - 0.1, 9.0, 1.6, 2.6, 0.0),
    ]);
    let keep = union(&[bx(-29.0, 29.0, P_RY0 - 1.5, P_CY + P_D / 2.0 + 5.0, 0.0, 80.0)]);
    let plate = snow_plate(cfg, 1.5 * G, rng, &keep, 3, 3, Some(G));
    let base = union(&[vec![plate, cabin, deck, step, ledger], pelts, posts, show, sign, snow].concat());
    &base ^ &bx(-1.5 * G, 1.5 * G, -G, G, 0.0, 200.0)
}

/// Cabin-local fittings: two shelves of trade goods on the back wall, a balance scale on the
/// counter, a mounted pair of antlers over the shelves and a pair of snowshoes on the east wall.
/// Wall-mounted parts reach 0.5 mm into the round logs.
fn tp_fittings(cfg: &Cfg, zf: f64) -> Vec<Manifold> {
    let mut out = Vec::new();
    let yw = TP_YB + 0.5;
    let bt = cfg.pick(0.9, 1.2);
    for z in [zf + 14.0, zf + 20.0] {
        out.push(bx(-14.0, 2.0, yw - 3.0, yw, z, z + bt));
        // 45-degree cleat
        out.push(hull(&[bx(-13.5, 1.5, yw - 0.01, yw, z - 2.0, z + 0.01), bx(-13.5, 1.5, yw - 2.0, yw, z - 0.01, z + 0.01)]));
    }
    let zs = zf + 14.0 + bt;
    // jars
    for x in [-12.6, -10.6, -8.6] {
        out.extend([cyl(x, yw - 1.5, zs - 0.05, 0.8, 1.8, cfg.seg(16)), cyl(x, yw - 1.5, zs + 1.7, 0.5, 0.5, cfg.seg(12))]);
    }
    // folded blankets
    out.push(bx(-6.6, -2.6, yw - 2.8, yw - 0.4, zs - 0.01, zs + 1.0));
    out.push(bx(-6.3, -2.9, yw - 2.6, yw - 0.6, zs + 0.99, zs + 1.9));
    let zs2 = zf + 20.0 + bt;
    let nr = cfg.pick(0.3, 0.45);
    // bottles
    for x in arange(-12.8, 1.0, 1.9) {
        out.extend([cyl(x, yw - 1.4, zs2 - 0.05, 0.65, 1.9, cfg.seg(14)), cyl(x, yw - 1.4, zs2 + 1.8, nr, 0.9, cfg.seg(10))]);
    }
    // balance scale on the counter (top at zf + 10)
    let zc = zf + 10.0;
    let sp = cfg.pick(0.5, 0.65);
    out.extend([
        cyl(2.6, 2.8, zc - 0.01, 1.0, cfg.pick(0.4, 0.8), cfg.seg(20)),
        cyl(2.6, 2.8, zc + 0.3, sp, 3.6, cfg.seg(12)),
        bx(0.2, 5.0, 2.8 - 0.4 - cfg.pick(0.0, 0.15), 2.8 + 0.4 + cfg.pick(0.0, 0.15), zc + 3.8, zc + 3.8 + cfg.pick(0.6, 1.0)),
        cyl(0.6, 2.8, zc - 0.01, 1.1, cfg.pick(0.6, 0.9), cfg.seg(20)),
        cyl(4.6, 2.8, zc - 0.01, 1.1, cfg.pick(0.6, 0.9), cfg.seg(20)),
    ]);
    // antlers over the shelves: a skull plate and two branching beams
    let za = zf + 28.0;
    let ar = cfg.r_haft(0.55);
    out.push(hull(&[bx(-7.2, -4.8, yw - 1.4, yw, za - 1.6, za + 1.0), bx(-6.6, -5.4, yw - 1.0, yw, za - 3.2, za - 3.1)]));
    for s in [-1.0, 1.0] {
        let x0 = -6.0 + s * 1.0;
        let p1 = v(-6.0 + s * 4.2, yw - 1.6, za + 2.8);
        let p2 = v(-6.0 + s * 6.0, yw - 1.2, za + 6.4);
        out.extend([
            rod(v(x0, yw - 0.8, za + 0.6), p1, ar, cfg.seg(10)),
            rod(p1, p2, ar, cfg.seg(10)),
            rod(p1, v(-6.0 + s * 3.4, yw - 2.6, za + 5.2), ar, cfg.seg(10)),
            rod(
                v((p1[0] + p2[0]) / 2.0, yw - 1.4, (p1[2] + p2[2]) / 2.0),
                v(-6.0 + s * 7.4, yw - 1.0, za + 4.6),
                ar,
                cfg.seg(10),
            ),
        ]);
    }
    // snowshoes hung on the east wall: flat ovals with a cross bar each, on a peg
    let xw = TP_XR + 0.5;
    let st = cfg.pick(0.9, 1.2);
    for y in [5.0, 7.6] {
        let shoe = cylinder(st, 1.0, 1.0, cfg.seg(24)).scale(1.0, 1.1, 1.0).rotate(0.0, 90.0, 0.0);
        let shoe = shoe.scale(1.0, 1.0, 3.6).translate(xw - st, y, zf + 17.0);
        out.push(shoe);
    }
    // peg
    out.push(bx(xw - 2.4, xw, 5.8, 6.8, zf + 20.4, zf + 21.2));
    out
}

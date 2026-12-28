//! Modular stone harbor quay, 3x1 in two pieces: a 2-square straight with a flight of steps down to
//! the water and a 1-square outer corner. The deck stands 16 mm above the water base on a coursed
//! ashlar face with a proud coping, iron bollards on the deck and mooring rings on the face. Every
//! piece meets its neighbours at the same deck height and face line, so straights and corners chain
//! into any length of quay or a pier head.
use crate::geom::v;
use crate::kits::coast::{COPE, QZ, bollard, coping_joints, pot_stack, resin_float};
use crate::kits::swamp::{WATER, coil, water_plate};
use crate::kits::village::{G, arange, bx, cyl_y, diff, hull, rod, union};
use crate::kits::village_walls::stone_texture;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// quay face line, tile-local: deck behind it (+Y), water in front (-Y)
const QF: f64 = -2.7;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 256;
    let mut rng = Rng::new(seed as u64);
    let straight = quay_straight(cfg, &mut rng, 2.0 * G).translate(-G / 2.0, 0.0, 0.0);
    let corner = quay_corner(cfg, &mut Rng::new((seed + 1) as u64)).translate(G, 0.0, 0.0);
    Ok(Built { pieces: vec![("straight", straight), ("corner", corner)], info: Vec::new() })
}

/// Solid ashlar quay block over the rectangle x0..x1, y0..y1 from the plate to QZ. The coping
/// course at the top stands 0.6 mm proud of the front face (y0) and, with grow_x1, of the side face
/// (x1), on a 45-degree weathering so it prints without support.
fn quay_block(x0: f64, x1: f64, y0: f64, y1: f64, grow_x1: bool) -> Manifold {
    let g = 0.6;
    let lo = bx(x0, x1, y0, y1, 0.0, QZ - COPE);
    let hi = bx(x0, x1 + (if grow_x1 { g } else { 0.0 }), y0 - g, y1, QZ - COPE + g, QZ);
    hull(&[lo, hi])
}

/// Coursed ashlar face texture in face-local coords (u along the face, y < 0 outward), from the
/// water line up to the coping.
fn ashlar(cfg: &Cfg, l: f64, rng: &mut Rng) -> Manifold {
    stone_texture(
        l,
        WATER - 0.4,
        QZ - COPE - 0.4,
        rng,
        0,
        [3.2, 3.6],
        [5.5, 8.5],
        0.4,
        cfg.choose([0.35, 0.6], [0.45, 0.7]),
        false,
        0.0,
    )
}

/// Flagstone joints on the deck top over x0..x1, y0..y1 (courses along X, staggered cross joints).
/// FDM: larger flags, so fewer shallow groove walls.
fn deck_flags(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, rng: &mut Rng) -> Vec<Manifold> {
    let size = cfg.pick(4.8, 7.0);
    let mut g = Vec::new();
    for y in arange(y0, y1 - 1.0, size) {
        if y > y0 {
            g.push(bx(x0, x1, y - 0.18, y + 0.18, QZ - 0.3, QZ + 1.0));
        }
        for x in arange(x0 + rng.uniform(1.0, size), x1 - 1.0, size * 1.3) {
            g.push(bx(x - 0.18, x + 0.18, y, (y + size).min(y1), QZ - 0.3, QZ + 1.0));
        }
    }
    g
}

/// Iron mooring ring hanging flat against a quay face from a staple plate. along: 'x' for a face
/// on the plane y = y_face (outward -Y), 'y' for a face on the plane x = y_face (outward +X).
fn mooring_ring(cfg: &Cfg, u: f64, zc: f64, y_face: f64, along: &'static str) -> Manifold {
    let t = cfg.fdm_min(0.7, 1.1);
    let (ro, rw) = (2.1, cfg.fdm_min(0.7, 1.1));
    let ring =
        &cyl_y(0.0, zc - ro + 0.3, ro, -t, 0.2, cfg.seg(32)) - &cyl_y(0.0, zc - ro + 0.3, ro - rw, -t - 1.0, 1.0, cfg.seg(32));
    let plate = bx(-1.3, 1.3, -cfg.fdm_min(0.6, 1.1), 0.2, zc - 0.4, zc + 2.0);
    let m = union(&[ring, plate]);
    if along == "x" {
        return m.translate(u, y_face, 0.0);
    }
    m.rotate(0.0, 0.0, 90.0).translate(y_face, u, 0.0)
}

/// Straight quay piece (L long, 1 square deep) centered on the origin: deck, coping, ashlar face,
/// a flight of steps down to the water along the face, two bollards and two mooring rings.
fn quay_straight(cfg: &Cfg, rng: &mut Rng, l: f64) -> Manifold {
    let (hx, hy) = (l / 2.0, G / 2.0 - 0.2);
    let plate = water_plate(cfg, l / G, 1.0, rng, &[], None, &[]);
    let block = quay_block(-hx, hx, QF, hy, false);
    let face = ashlar(cfg, l, rng).translate(0.0, QF, 0.0);
    // steps along the face, landing at the deck edge on the left and running down to the water
    let (n, tread, sw) = (6, 3.2, 6.2);
    let rise = (QZ - WATER - 0.6) / n as f64;
    let xs = -hx + 13.0;
    let mut steps = Vec::new();
    for k in 0..n {
        let zt = QZ - (k + 1) as f64 * rise;
        steps.push(bx(
            xs + k as f64 * tread,
            xs + (k + 1) as f64 * tread + (if k < n - 1 { 0.0 } else { 0.6 }),
            QF - sw,
            QF + 0.1,
            0.0,
            zt,
        ));
    }
    // a 45-degree weathered cheek along the outer edge of the flight keeps the steps from looking pasted on
    steps.push(bx(xs - 0.6, xs, QF - sw, QF + 0.1, 0.0, QZ - COPE + 0.6));
    let flight = union(&steps);
    // tread joints: a shallow groove at the nosing of each step
    let nose = (1..n)
        .map(|k| {
            bx(
                xs + k as f64 * tread - 0.17,
                xs + k as f64 * tread + 0.17,
                QF - sw - 1.0,
                QF,
                QZ - (k + 1) as f64 * rise - 0.3,
                QZ,
            )
        })
        .collect::<Vec<_>>();
    let flight = diff(&flight, &nose);
    let mut cuts = coping_joints(&arange(-hx + 5.5, hx - 1.0, 6.4), QF);
    cuts.extend(deck_flags(cfg, -hx, hx, QF + COPE, hy, rng));
    let body = diff(&union(&[block, face]), &cuts);
    let mut adds = vec![
        bollard(cfg, -hx + 6.5, QF + 3.8, QZ),
        bollard(cfg, hx - 9.0, QF + 3.8, QZ),
        mooring_ring(cfg, -hx + 4.0, QZ - COPE - 2.4, QF - 0.3, "x"),
        mooring_ring(cfg, hx - 6.0, QZ - COPE - 2.4, QF - 0.3, "x"),
    ];
    // cargo on the deck: lobster pots, a rope coil and a glass float
    adds.push(pot_stack(cfg, 4.0, 6.5, -6.0, QZ));
    adds.push(coil(cfg, 13.0, 6.0, QZ - 0.1, 3.2, 3));
    adds.push(resin_float(cfg, -4.0, 8.0, QZ));
    union(&[vec![plate, body, flight], adds].concat())
}

/// Outer corner piece (1 square) centered on the origin: the deck turns the corner at (-QF, QF), so
/// a straight piece fits on its west side and a straight piece turned 90 degrees on its north side.
/// Ashlar on both faces with long quoins at the arris, a bollard on the corner and a ring on the east face.
fn quay_corner(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let h = G / 2.0 - 0.2;
    let xf = -QF;
    let plate = water_plate(cfg, 1.0, 1.0, rng, &[], None, &[]);
    let block = quay_block(-h, xf, QF, h, true);
    let front = ashlar(cfg, xf + h, rng).translate((xf - h) / 2.0, QF, 0.0);
    let side = ashlar(cfg, h - QF, rng).rotate(0.0, 0.0, 90.0).translate(xf, (h + QF) / 2.0, 0.0);
    // quoins: long and short dressed blocks alternating on the arris
    let mut quoins = Vec::new();
    let gap = 0.4;
    for (k, z) in arange(WATER - 0.4, QZ - COPE - 1.0, 3.4).into_iter().enumerate() {
        let zt = (z + 3.4).min(QZ - COPE - 0.4);
        let [lf, ls] = if k % 2 == 0 { [6.0, 3.0] } else { [3.0, 6.0] };
        quoins.push(bx(xf - lf, xf + 0.5, QF - 0.5, QF + 0.3, z + gap / 2.0, zt - gap / 2.0));
        quoins.push(bx(xf - 0.3, xf + 0.5, QF - 0.5, QF + ls, z + gap / 2.0, zt - gap / 2.0));
    }
    let mut cuts = coping_joints(&arange(-h + 4.0, xf - 2.0, 6.4), QF);
    cuts.extend(
        arange(QF + 6.0, h - 1.0, 6.4).into_iter().map(|y| bx(xf - 1.0, xf + 1.0 + 0.6, y - 0.17, y + 0.17, QZ - 0.35, QZ + 1.0)),
    );
    cuts.extend(
        arange(QF + 6.0, h - 1.0, 6.4).into_iter().map(|y| bx(xf + 0.25, xf + 1.6, y - 0.17, y + 0.17, QZ - COPE, QZ + 1.0)),
    );
    cuts.extend(deck_flags(cfg, -h, xf - COPE, QF + COPE, h, rng));
    let body = diff(&union(&[vec![block, front, side], quoins].concat()), &cuts);
    let mut adds = vec![bollard(cfg, xf - 4.0, QF + 4.0, QZ), mooring_ring(cfg, -1.0, QZ - COPE - 2.4, xf + 0.3, "y")];
    adds.push(iron_ladder(cfg, xf + 0.3, 7.0, 5.0));
    adds.push(coil(cfg, -6.0, 6.5, QZ - 0.1, 3.2, 3));
    adds.push(resin_float(cfg, -1.5, 9.5, QZ));
    union(&[vec![plate, body], adds].concat())
}

/// Iron ladder on an east-facing quay face (plane x = x_face) from the water to the deck: two
/// stiles stood off the face on stays and rungs every 2.6 mm, the stiles bent over the coping.
fn iron_ladder(cfg: &Cfg, x_face: f64, yc: f64, w: f64) -> Manifold {
    let (rs, rr) = (cfg.r_haft(0.5), cfg.r_haft(0.45));
    let xo = x_face + 1.4;
    let mut parts = Vec::new();
    for y in [yc - w / 2.0, yc + w / 2.0] {
        parts.push(rod(v(xo, y, WATER - 0.4), v(xo, y, QZ + 1.6), rs, cfg.seg(12)));
        parts.push(rod(v(xo, y, QZ + 1.6), v(x_face - 1.5, y, QZ + 1.6), rs, cfg.seg(12)));
        parts.push(rod(v(x_face - 1.5, y, QZ + 1.6), v(x_face - 1.5, y, QZ - 0.2), rs, cfg.seg(12)));
        for z in [WATER + 3.0, QZ - COPE - 1.5] {
            parts.push(rod(v(x_face - 0.2, y, z), v(xo, y, z), rr, cfg.seg(12)));
        }
    }
    for z in arange(WATER + 1.6, QZ, 2.6) {
        parts.push(rod(v(xo, yc - w / 2.0, z), v(xo, yc + w / 2.0, z), rr, cfg.seg(12)));
    }
    union(&parts)
}

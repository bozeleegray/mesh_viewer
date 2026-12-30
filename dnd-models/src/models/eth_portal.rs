//! Veil Gate (#1515), 2x1. Pieces: gate, veil. A freestanding pointed arch, 37 mm high in the clear, on a landing with steps in
//! front and behind. The veil, a panel of mist that turns about an eye, slides in from behind and stands on its own foot; its
//! edge lies in a rebate behind the front of the arch.
use crate::geom::{V3, v};
use crate::kits::eth::{Drift, bank, curl, drift, mark, mist_plate, star, upright, wisp};
use crate::kits::eth_house::{ashlar, crystal_row, doorway, star_finial, steps};
use crate::kits::infernal::outer;
use crate::kits::underdark::{Area, PH, filled, frustum, inset, turn};
use crate::kits::village::{bx, diff, union};
use crate::kits::village_walls::pointed_shape;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Field, Func, add};
use crate::{Built, Cfg, Manifold, Result};

/// Half sizes of the plate, less a hair.
const HX: f64 = 25.2;
const HY: f64 = 12.5;
/// Top of the landing.
const FZ: f64 = 5.0;
/// Clear width and height of the arch, half its depth, width of the masonry round it.
const W: f64 = 17.0;
const H: f64 = 37.0;
const D: f64 = 4.0;
const BAND: f64 = 8.4;
/// Rebate for the veil: depth into the jambs, front plane.
const REBATE: f64 = 0.9;
const YR: f64 = -0.8;
/// From here up the right shoulder is broken.
const ZB: f64 = FZ + 17.0;

/// Height at which the arch springs.
fn spring() -> f64 {
    FZ + H - W * 3f64.sqrt() / 2.0
}

/// Point (x, z) of the right half of the arch, g outside its edge, t degrees above the springing (60: the apex).
fn arc(g: f64, t: f64) -> [f64; 2] {
    let (s, c) = t.to_radians().sin_cos();
    [-W / 2.0 + (W + g) * c, spring() + (W + g) * s]
}

/// The masonry between the outlines g0 and g1 round the opening, from y0 to y1.
fn band(cfg: &Cfg, g0: f64, g1: f64, y0: f64, y1: f64) -> Manifold {
    &pointed_shape(cfg, 0.0, FZ - 0.4, W, H + 0.4, y0, y1, g1, None)
        - &pointed_shape(cfg, 0.0, FZ - 5.0, W, H + 5.0, y0 - 1.0, y1 + 1.0, g0, None)
}

fn gate(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let e = W / 2.0 + BAND;
    let whole = |y0: f64, y1: f64| pointed_shape(cfg, 0.0, FZ - 0.4, W, H + 0.4, y0, y1, BAND, None);
    let r = [-e, e, -D, D];
    let (solid, cut) = doorway(cfg, 0.0, FZ, W, H, 2.0 * D, false);
    // dressed stone, front and back alike, kept off the moldings of the opening and off the marks
    let marks = [(-14.4, FZ + 7.4, 0), (-14.4, FZ + 14.6, 2), (14.4, FZ + 7.4, 1)];
    let haunch = [(18.0, 1), (40.0, 0)];
    let face = |k0: usize, side: f64, rng: &mut Rng| {
        let blocks = ashlar(cfg, 2.0 * e, FZ, FZ + H + BAND + 2.0, rng, [3.5, 4.3], [4.4, 7.4], false, [0.12, 0.4]).translate(0.0, -D, 0.0);
        let mut m = vec![&(&blocks ^ &whole(-D - 1.0, -D + 0.5)) - &band(cfg, -1.0, 3.0, -D - 2.0, -D + 1.0)];
        m.push(solid.translate(0.0, -D, 0.0));
        for (x, z, k) in marks {
            m.push(mark(cfg, k + k0, 1.9, -0.85, 0.3).translate(x, -D, z));
        }
        for (t, k) in haunch {
            // on the haunch that is whole
            let [x, z] = arc(5.6, t);
            m.push(mark(cfg, k + k0, 1.75, -0.85, 0.3).translate(side * x, -D, z));
        }
        // keystone
        m.push(upright(&star(cfg, 2.0, 8, 0.4), -D - 1.4, -D + 0.4).translate(0.0, 0.0, FZ + H + 3.4));
        union(&m)
    };
    let front = face(0, -1.0, rng);
    let back = turn(&face(1, 1.0, rng), 0.0, 0.0, 180.0);
    let mut m = vec![whole(-D, D), front, back];
    for (f, top) in [("left", spring()), ("right", ZB)] {
        m.push(outer(&ashlar(cfg, 2.0 * D, FZ, top, rng, [3.5, 4.3], [3.4, 4.6], false, [0.12, 0.35]), f, r));
    }
    // coping over the head
    m.push(&band(cfg, BAND - 0.9, BAND + 0.6, -D - 0.55, D + 0.55) ^ &bx(-40.0, 40.0, -20.0, 20.0, spring(), 90.0));
    // the right shoulder has come away as far as the moldings; the toothing of the next stones is left
    let broken = &bx(2.6, 40.0, -20.0, 20.0, ZB, 90.0) - &pointed_shape(cfg, 0.0, FZ - 1.0, W, H + 1.0, -30.0, 30.0, 3.2, None);
    let slot = pointed_shape(cfg, 0.0, FZ, W, H, YR, 30.0, REBATE, None);
    let m = diff(&union(&m), &[cut.translate(0.0, -D, 0.0), broken, slot]);
    let mut out = vec![m];
    for (t, a, b, g) in [(4.0, 1.7, 3.2, 2.6), (15.0, 1.6, 2.4, 1.5), (26.0, 1.8, 3.4, 3.0), (38.0, 1.5, 2.2, 1.3), (47.0, 1.7, 3.0, 2.4)] {
        let [x, z] = arc(3.0 + g / 2.0 - 0.4, t);
        let y = if a > 1.65 { 0.4 } else { -0.4 };
        out.push(bx(-g / 2.0 - 0.6, g / 2.0, y - b, y + b, -a, a).rotate(0.0, -t, 0.0).translate(x, 0.0, z));
    }
    let top = spring() + ((W + BAND + 0.6).powi(2) - W * W / 4.0).sqrt();
    out.push(star_finial(cfg, 0.0, 0.0, top - 0.3, 2.9, 2.2));
    union(&out)
}

/// The veil: mist that turns about an eye in the arch, with a foot of billows behind and two strands that run out in front.
fn veil(cfg: &Cfg) -> Result<Manifold> {
    const GAP: f64 = 0.3;
    let zs = spring();
    let (n1, n2) = (Noise3::new(4.0, 1515), Noise3::new(2.6, 1516));
    let (ez, yc) = (FZ + 20.0, YR + 0.2 + 1.55);
    let half = W / 2.0 + REBATE - GAP;
    let pitch = cfg.pick(4.4, 5.6);
    let panel = move |p: V3| {
        let [x, y, z] = p.0;
        // distance to the outline, GAP inside the rebate
        let edge = if z > zs { (x.abs() + W / 2.0).hypot(z - zs) - (W + REBATE - GAP) } else { x.abs() - half };
        let (dx, dz) = (x, (z - ez) * 0.8);
        let rho = dx.hypot(dz);
        let a = dz.atan2(dx);
        let w = 0.9 * n1.at(v(x, 0.0, z));
        // three arms, drawn out toward the rim
        let s = 0.5 + 0.5 * (3.0 * a + 2.0 * std::f64::consts::PI * (rho + w) / pitch).cos();
        let calm = (rho / 2.4).clamp(0.0, 1.0);
        let t = 0.8 + 0.75 * (calm * s.sqrt() + (1.0 - calm));
        ((y - yc).abs() - t).max(edge).max(FZ + 0.02 - z) * 0.7
    };
    // billows behind, on the landing
    let foot = move |p: V3| {
        let [x, y, z] = p.0;
        let b = n2.at(v(x, y, z)).abs().powf(0.8);
        let top = 3.4 + 1.3 * b - 0.10 * (y - yc).powi(2);
        (z - FZ - top).max(x.abs() - half).max(yc - 0.6 - y).max(y - 6.2 - 0.6 * b).max(FZ + 0.02 - z) * 0.6
    };
    let ops = [
        add(Func(panel, v(-half, yc - 1.6, FZ), v(half, yc + 1.6, FZ + H + 1.0)), 0.0),
        add(Func(foot, v(-half, yc - 0.6, FZ), v(half, 7.0, FZ + 5.0)), 0.5),
    ];
    let m = Field::from_ops(&ops, cfg.vox(0.25), 0.8).to_solid()?;
    // clear of the front opening, through which the strands pass
    let mut out = vec![m];
    for s in [-1.0, 1.0] {
        let p = [v(s * 2.6, yc - 0.4, FZ + 17.0), v(s * 5.2, -1.6, FZ + 11.0), v(s * 3.4, -3.0, FZ + 5.4), v(s * 5.4, -4.0, FZ + 1.1)];
        out.push(wisp(cfg, &p, 0.8, 1.0, 14));
        out.push(curl(cfg, v(s * 5.4, -4.0, FZ + 1.1), 3.8, if s > 0.0 { 180.0 } else { 0.0 }, 0.8));
    }
    Ok(&union(&out) ^ &bx(-half, half, -9.0, 9.0, FZ + 0.02, 90.0))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const SEED: u64 = 1515;
    let mut rng = Rng::new(SEED);
    let mut ops = Vec::new();
    for (x, y, r, h) in [(-21.6, -9.0, 3.4, 4.2), (21.4, -9.2, 3.2, 3.4), (-21.4, 9.0, 3.2, 3.6), (21.6, 9.0, 3.6, 4.6)] {
        ops.extend(bank(x, y, r, h, &mut rng, 6));
    }
    let plate = mist_plate(
        cfg,
        2,
        1,
        SEED,
        &[Area::Rect([-10.4, 10.4, -20.0, 20.0])],
        &[[-14.6, -9.8, 2.6, 1.0], [14.6, 9.8, 2.6, -1.0]],
        ops,
        0.3,
    )?;
    let l = [-19.0, 19.0, -7.0, 7.0];
    let landing = union(&[frustum(&inset(l, -0.8), PH - 0.4, &inset(l, -0.4), PH + 1.4), frustum(&inset(l, -0.1), PH + 1.3, &l, FZ)]);
    // paving joints on both sides of the arch
    let g = cfg.pick(0.18, 0.28);
    let joints: Vec<Manifold> = [-12.6, -6.4, 0.0, 6.4, 12.6].map(|x| bx(x - g, x + g, -7.6, 7.6, FZ - 0.35, FZ + 1.0)).to_vec();
    let flight = steps(cfg, -10.0, 10.0, -12.4, -6.6, PH, FZ, 2);
    let ground = union(&[diff(&landing, &joints), flight.clone(), turn(&flight, 0.0, 0.0, 180.0)]);
    let mut parts = vec![plate, ground, gate(cfg, &mut rng)];
    parts.extend([
        // tall crystals beside the left pier, lesser ones on the right
        crystal_row(cfg, [-24.0, 1.6], [-18.6, -0.6], PH + 0.4, &mut rng, 4, [5.0, 15.0], [1.0, 1.7], 0.8),
        crystal_row(cfg, [18.8, -3.4], [24.0, -5.0], PH + 0.4, &mut rng, 3, [3.6, 8.0], [0.9, 1.4], 0.2),
        // stones of the shoulder on their way
        drift(
            cfg,
            &[v(14.6, 0.6, ZB - 1.6), v(18.6, 2.0, ZB + 4.0), v(20.6, 0.4, ZB + 10.0), v(17.4, -2.0, ZB + 16.0)],
            &mut rng,
            Drift { n: 4, size: [4.2, 2.4], r: 1.0, end: 5.0, ang: 180.0 },
        ),
        drift(
            cfg,
            &[v(20.6, 7.6, PH + 0.6), v(22.4, 5.4, 9.0), v(20.8, 2.4, 16.0), v(18.8, 1.8, ZB + 4.4)],
            &mut rng,
            Drift { n: 2, size: [3.6, 2.8], r: 1.05, end: 0.0, ang: 0.0 },
        ),
        curl(cfg, v(-22.0, -7.6, PH + 1.2), 6.6, 20.0, 0.95),
        curl(cfg, v(21.6, -9.8, PH + 0.8), 5.6, 170.0, 0.9),
        curl(cfg, v(-21.0, 9.6, PH + 1.0), 5.8, 0.0, 0.9),
    ]);
    let gate = &union(&parts) ^ &bx(-HX, HX, -HY, HY, 0.0, 90.0);
    filled(vec![("gate", gate), ("veil", veil(cfg)?)])
}

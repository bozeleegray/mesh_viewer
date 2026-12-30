//! Water Tower (#1615), 1x1. Pieces: frame, tank, lid.
//!
//! No bar of the frame lies level: the legs lean, the braces cross at more than 45 degrees, and the head of the frame is hollow
//! below, a pyramid at 45 degrees. So it stands without supports.
use crate::geom::{v, V3};
use crate::kits::cog::{gauge, pipe, plate, rivet, street, valve, Gear, GROUND};
use crate::kits::cog_house::{finial, hoop, on_drum, round_plug, round_seat, CROWN, GEAR, SEAT};
use crate::kits::infernal::outer;
use crate::kits::underdark::{ball, filled, frustum, lathe};
use crate::kits::village::{bx, chain, cyl, diff, hull, rod, union, CLEAR};
use crate::kits::village_props::ladder;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Height of the deck that carries the tank, and where the frame begins to widen into it.
const DECK: f64 = 48.4;
const NECK: f64 = 43.4;
/// Half the distance of the legs at the ground and at the neck.
const LEGS: [f64; 2] = [9.4, 6.4];
/// Half the width of the deck.
const HALF: f64 = 10.4;
/// Tank: radius, bore, water level, rim.
const RT: f64 = 9.2;
const Q: f64 = 7.0;
const WATER: f64 = 64.0;
const RIM: f64 = 70.0;
/// Cone on the deck that centers the tank: radius at its foot and its top, height.
const KEY: [f64; 3] = [6.0, 4.6, 1.8];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1615);
    filled(vec![("frame", frame(cfg, &mut rng)), ("tank", tank(cfg)), ("lid", lid(cfg))])
}

/// Middle of the leg in the corner (sx, sy) at the height z.
fn leg(sx: f64, sy: f64, z: f64) -> V3 {
    let a = LEGS[0] + (LEGS[1] - LEGS[0]) * (z - GROUND) / (NECK - GROUND);
    v(a * sx, a * sy, z)
}

fn frame(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let h = 1.1;
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let mut out = vec![street(cfg, 1.0, 1.0, &[], &[[-6.4, 6.4, -12.6, -5.6]], rng)];
    let foot = |p: V3, z: f64| bx(p[0] - h, p[0] + h, p[1] - h, p[1] + h, z, z + 0.05);
    let bays = [GROUND, (GROUND + NECK) / 2.0, NECK];
    let q = cfg.pick(0.75, 0.9);
    for k in 0..4 {
        let [a, b] = [corners[k], corners[(k + 1) % 4]];
        out.push(hull(&[foot(leg(a[0], a[1], GROUND), GROUND - 0.5), foot(leg(a[0], a[1], NECK + 0.6), NECK + 0.6)]));
        // cast foot with a bolt
        let p = leg(a[0], a[1], GROUND);
        out.push(hull(&[bx(p[0] - 2.1, p[0] + 2.1, p[1] - 2.1, p[1] + 2.1, GROUND - 0.5, GROUND + 0.7), bx(p[0] - h, p[0] + h, p[1] - h, p[1] + h, GROUND + 2.2, GROUND + 2.3)]));
        for z in bays.windows(2) {
            let (lo, hi) = (z[0] + 1.6, z[1] - 0.4);
            out.push(rod(leg(a[0], a[1], lo), leg(b[0], b[1], hi), q, 16));
            out.push(rod(leg(b[0], b[1], lo), leg(a[0], a[1], hi), q, 16));
            // rosette where they cross
            let c = (leg(a[0], a[1], lo) + leg(b[0], b[1], hi)) * 0.5;
            out.push(ball(cfg, c[0], c[1], c[2], 1.7, [1.0; 3], 24));
            out.push(ball(cfg, leg(a[0], a[1], hi)[0], leg(a[0], a[1], hi)[1], hi, 1.7, [1.0; 3], 20));
        }
    }
    // head: widens at 45 degrees to the deck, hollow below
    let (n, w) = (LEGS[1] + h, HALF);
    let out_z = NECK + (w - n);
    let head = union(&[
        frustum(&[-n, n, -n, n], NECK, &[-w, w, -w, w], out_z),
        bx(-w, w, -w, w, out_z - 0.01, DECK),
        lathe(cfg, &[[0.0, DECK - 0.5], [KEY[0], DECK - 0.5], [KEY[0], DECK], [KEY[1], DECK + KEY[2]], [0.0, DECK + KEY[2]]], 0.0, 0.0, 0.0, 96),
    ]);
    let c = LEGS[1] - h;
    let vault = frustum(&[-c, c, -c, c], NECK - 0.01, &[-0.2, 0.2, -0.2, 0.2], NECK + c - 0.2);
    out.push(&head - &vault);
    for f in ["front", "back", "left", "right"] {
        let edge = [-HALF, HALF, -HALF, HALF];
        out.extend([-8.0, -4.0, 0.0, 4.0, 8.0].map(|x| outer(&rivet(cfg, x, 0.0, DECK - 0.9, cfg.pick(0.42, 0.55)), f, edge)));
    }
    // down pipe with its valve, the spout over the trough, water that runs
    let line = [v(0.0, 0.0, NECK + 4.0), v(0.0, 0.0, 26.0), v(0.0, -6.6, 19.0), v(0.0, -9.2, 17.6), v(0.0, -9.6, 14.6)];
    out.push(pipe(cfg, &line, 1.2, &[(0, 0.35), (0, 0.8), (2, 0.4)]));
    out.push(valve(cfg, v(0.0, -0.9, 32.0), 2.4, 1.6));
    out.push(chain(&[v(0.0, -9.6, 14.6), v(0.0, -9.5, 5.0)], &[0.95, 0.8], 16));
    let t = [-5.8, 5.8, -12.3, -6.2];
    let trough = hull(&[bx(t[0] + 0.7, t[1] - 0.7, t[2] + 0.7, t[3] - 0.7, GROUND - 0.5, GROUND), bx(t[0], t[1], t[2], t[3], GROUND + 0.7, GROUND + 5.6)]);
    let rings: Vec<Manifold> = [1.6, 2.8].map(|r| &cyl(0.0, -9.4, GROUND + 3.7, r + 0.25, 2.0, 32) - &cyl(0.0, -9.4, GROUND + 3.0, r - 0.25, 4.0, 32)).to_vec();
    out.push(diff(&trough, &[vec![bx(t[0] + 1.1, t[1] - 1.1, t[2] + 1.1, t[3] - 1.1, GROUND + 4.0, 20.0)], rings].concat()));
    out.extend([-4.4, -1.5, 1.5, 4.4].map(|x| rivet(cfg, x, t[2], GROUND + 2.6, 0.45)));
    // pump by the right legs with its gear, a gauge on its front
    let b = [4.0, 8.8, -3.6, 4.8];
    out.push(bx(b[0], b[1], b[2], b[3], GROUND - 0.5, GROUND + 10.0));
    out.push(outer(&Gear { c: [0.0, GROUND + 5.4], n: 8, a: 0.0 }.solid(cfg, GEAR), "right", b));
    out.push(outer(&gauge(cfg, 0.0, 0.0, GROUND + 6.4, 1.8, 60.0), "front", b));
    out.push(pipe(cfg, &[v(5.4, 1.0, GROUND + 9.0), v(5.4, 1.0, GROUND + 14.0), v(0.0, 0.0, GROUND + 21.0), v(0.0, 0.0, 26.0)], 0.95, &[(0, 0.6)]));
    // ladder up the rear
    out.push(ladder(cfg, [0.0, 11.2, GROUND - 0.4], [0.0, 11.2, DECK - 0.8], 5.0, 13, 0.85, 0.8, 0.0));
    &union(&out) ^ &bx(-12.5, 12.5, -12.5, 12.5, 0.0, 99.0)
}

fn tank(cfg: &Cfg) -> Manifold {
    let c = CLEAR;
    let mut out = vec![lathe(cfg, &[[0.0, DECK], [RT, DECK], [RT, RIM], [0.0, RIM]], 0.0, 0.0, 0.0, 128)];
    out.extend([DECK + 0.6, DECK + 7.2, DECK + 13.8, RIM - 3.0].map(|z| hoop(cfg, RT, 0.6, z, z + 2.2)));
    // level gauge at the front: a glass with a scale and the float
    let glass = [v(0.0, 0.3, 52.0), v(0.0, -1.5, 53.6), v(0.0, -1.5, 66.0), v(0.0, 0.3, 67.6)];
    let mut dress = vec![pipe(cfg, &glass, cfg.pick(0.75, 0.85), &[(1, 0.06), (1, 0.94)])];
    dress.extend((0..6).map(|k| 55.2 + 1.9 * k as f64).map(|z| bx(1.2, if (z - 55.2) % 3.8 < 0.1 { 3.4 } else { 2.6 }, -0.5, 1.4, z - 0.35, z + 0.35)));
    dress.push(ball(cfg, 0.0, -1.5, WATER, 1.25, [1.0, 1.0, 0.8], 20));
    let mut round = vec![on_drum(&union(&dress), RT, 0.0)];
    // seams of the plates, a patch, the ladder at the rear
    for k in 0..8 {
        let bar = bx(-0.6, 0.6, -0.35, 1.0, DECK + 1.0, RIM - 1.0);
        round.push(on_drum(&bar, RT, 45.0 * k as f64 + 22.5));
        round.extend([4.6, 11.2, 17.4].map(|z| on_drum(&rivet(cfg, 0.0, -0.35, DECK + z, cfg.pick(0.42, 0.55)), RT, 45.0 * k as f64 + 22.5)));
    }
    let patch = &plate(cfg, -2.6, 2.6, 57.0, 62.6) + &bx(-2.6, 2.6, -0.4, 1.4, 57.0, 62.6);
    round.push(on_drum(&patch, RT, 90.0));
    let pad = &plate(cfg, -2.4, 2.4, 56.4, 62.0) + &bx(-2.4, 2.4, -0.4, 1.4, 56.4, 62.0);
    round.push(on_drum(&union(&[pad, gauge(cfg, 0.0, -0.4, 59.2, 1.9, 120.0)]), RT, -90.0));
    round.push(on_drum(&ladder(cfg, [0.0, -0.4, DECK + 0.9], [0.0, -0.4, RIM - 1.0], 4.6, 6, 0.85, 0.8, 0.0), RT, 180.0));
    let key = lathe(cfg, &[[0.0, DECK - 1.0], [KEY[0] + c, DECK - 1.0], [KEY[0] + c, DECK], [KEY[1] + c, DECK + KEY[2] + c], [0.0, DECK + KEY[2] + c]], 0.0, 0.0, 0.0, 96);
    let mut cuts = vec![cyl(0.0, 0.0, WATER, Q, 20.0, cfg.seg(96)), round_seat(cfg, Q, RIM), key];
    cuts.extend([2.6, 4.6].map(|r| &cyl(0.0, 0.0, WATER - 0.3, r + 0.25, 1.0, 48) - &cyl(0.0, 0.0, WATER - 1.0, r - 0.25, 3.0, 48)));
    let m = diff(&union(&[out, round].concat()), &cuts);
    &m ^ &bx(-12.5, 12.5, -12.5, 12.5, DECK, RIM)
}

/// Conical copper lid with seams and a brass finial; it sits in the rim of the tank.
fn lid(cfg: &Cfg) -> Manifold {
    let (r0, r1) = (Q - CLEAR + SEAT, RT + 1.3);
    let ze = RIM + r1 - r0;
    let zt = ze + 0.9 + (r1 - CROWN) * 1.15;
    let cone = |g: f64| lathe(cfg, &[[0.0, RIM], [r0, RIM], [r1 + g, ze + g], [r1 + g, ze + 0.9], [CROWN + g, zt], [0.0, zt]], 0.0, 0.0, 0.0, 96);
    let ribs: Vec<Manifold> = (0..10).map(|k| bx(-0.6, 0.6, 0.0, 20.0, RIM, zt).rotate(0.0, 0.0, 36.0 * k as f64)).collect();
    let mut out = vec![round_plug(cfg, Q, RIM), cone(0.0), &cone(0.5) ^ &union(&ribs), finial(cfg).translate(0.0, 0.0, zt)];
    let slope = |t: f64| [r1 + (CROWN - r1) * t + 0.4, ze + 0.9 + (zt - ze - 0.9) * t];
    for k in 0..10 {
        out.extend([0.2, 0.55].map(|t| ball(cfg, 0.0, slope(t)[0], slope(t)[1], 0.55, [1.0; 3], 12).rotate(0.0, 0.0, 36.0 * k as f64)));
    }
    union(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// Every brace climbs at 45 degrees or steeper, so that the frame prints without supports.
    #[test]
    fn braces_are_steep() {
        for (lo, hi) in [(GROUND, (GROUND + NECK) / 2.0), ((GROUND + NECK) / 2.0, NECK)] {
            let (a, b) = (leg(-1.0, -1.0, lo + 1.6), leg(1.0, -1.0, hi - 0.4));
            assert!(b[2] - a[2] > (b[0] - a[0]).hypot(b[1] - a[1]), "a brace lies too flat");
        }
    }

    /// The seat of the lid leaves a rim on the tank, the water is not cut by it, the vault keeps a skin below the key.
    #[test]
    fn tank_is_closed() {
        assert!(Q + SEAT < RT - 0.3 && WATER < RIM - SEAT - 2.0);
        assert!(NECK + LEGS[1] - 1.1 - 0.2 < DECK + KEY[2] - 1.0);
        assert!(NECK + HALF - LEGS[1] - 1.1 < DECK, "the deck has no edge");
    }
}

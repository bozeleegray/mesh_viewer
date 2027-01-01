//! Water Tower (#1615), 1x1. Pieces: frame, tank, lid.
//!
//! No bar of the frame lies level: the legs lean, the braces cross at more than 45 degrees, and the head of the frame is hollow
//! below, a pyramid at 45 degrees. So it stands without supports.
//!
//! Detail pass (#2851): there is a fish in the water supply. It is stuck in the level gauge; a cat has climbed the tower and pats at
//! it, a kitten waits on the pump for its share. Under the lid a catfish fills the tank; it wears the collar of the last cat.
use crate::geom::{rot, v, M3, V3};
use crate::kits::cog::{gauge, pipe, plate, rivet, street, valve, Gear, GROUND};
use crate::kits::cog_house::{finial, hoop, on_drum, round_plug, round_seat, CROWN, GEAR, SEAT};
use crate::kits::infernal::outer;
use crate::kits::limbs::FlatCone;
use crate::kits::lumberwoods::small_cat_head;
use crate::kits::place::Local;
use crate::kits::underdark::{ball, filled, frustum, lathe};
use crate::kits::village::{bx, chain, cyl, diff, field, hull, rod, solid, union, CLEAR};
use crate::kits::village_props::ladder;
use crate::rng::Rng;
use crate::sdf::{add, sub, Op, Ring};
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
/// Housing of the pump (x0, x1, y0, y1) and its top.
const PUMP: [f64; 4] = [4.0, 8.8, -3.6, 4.8];
const PUMP_TOP: f64 = GROUND + 10.0;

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
    let b = PUMP;
    out.push(bx(b[0], b[1], b[2], b[3], GROUND - 0.5, PUMP_TOP));
    out.push(outer(&Gear { c: [0.0, GROUND + 5.4], n: 8, a: 0.0 }.solid(cfg, GEAR), "right", b));
    out.push(outer(&gauge(cfg, 0.0, 0.0, GROUND + 6.4, 1.8, 60.0), "front", b));
    out.push(pipe(cfg, &[v(5.4, 1.0, GROUND + 9.0), v(5.4, 1.0, GROUND + 14.0), v(0.0, 0.0, GROUND + 21.0), v(0.0, 0.0, 26.0)], 0.95, &[(0, 0.6)]));
    out.push(sculpted(cfg, &kitten(cfg)));
    // ladder up the rear
    out.push(ladder(cfg, [0.0, 11.2, GROUND - 0.4], [0.0, 11.2, DECK - 0.8], 5.0, 13, 0.85, 0.8, 0.0));
    &union(&out) ^ &bx(-12.5, 12.5, -12.5, 12.5, 0.0, 99.0)
}

fn tank(cfg: &Cfg) -> Manifold {
    let c = CLEAR;
    let mut out = vec![lathe(cfg, &[[0.0, DECK], [RT, DECK], [RT, RIM], [0.0, RIM]], 0.0, 0.0, 0.0, 128)];
    out.extend([DECK + 0.6, DECK + 7.2, DECK + 13.8, RIM - 3.0].map(|z| hoop(cfg, RT, 0.6, z, z + 2.2)));
    // level gauge at the front: a glass with a scale and the float
    let mut dress = vec![glass(cfg)];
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
    let m = union(&[m, sculpted(cfg, &stuck(cfg)), sculpted(cfg, &cat(cfg)), sculpted(cfg, &catfish(cfg))]);
    &m ^ &bx(-12.5, 12.5, -12.5, 12.5, DECK, RIM)
}

/// Glass of the level gauge, in front of a drum whose face is y = 0.
fn glass(cfg: &Cfg) -> Manifold {
    let line = [v(0.0, 0.3, 52.0), v(0.0, -1.5, 53.6), v(0.0, -1.5, 66.0), v(0.0, 0.3, 67.6)];
    pipe(cfg, &line, cfg.pick(0.75, 0.85), &[(1, 0.06), (1, 0.94)])
}

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(field(cfg, ops, 0.11, 0.6))
}

/// The fish in the gauge: its frame stands upright in the glass, the head up, the belly to the front.
fn fish_frame() -> Local {
    Local::new(v(0.0, -RT - 1.5, 58.8), M3::ID, 1.0)
}

/// It is twice as wide as the glass and looks out on both sides.
fn stuck(cfg: &Cfg) -> Vec<Op> {
    let k = fish_frame();
    let t = cfg.pick(0.65, 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 0.0], [1.5, 1.4, 2.3]), 0.0),
        // lips pressed against the upper glass
        add(Ring(k.p(0.0, 0.0, 2.15), k.dir(0.0, 0.0, 1.0), cfg.pick(0.75, 0.85), cfg.pick(0.32, 0.5)), 0.12),
        // tail, spread in front of the lower glass
        add(k.cone([0.0, -0.3, -1.8], [0.0, -0.75, -2.7], 0.8, 0.55), 0.2),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(FlatCone::new(k.p(0.1 * s, -0.75, -2.4), k.p(0.95 * s, -0.8, -3.9), 0.45, 0.6, t, k.dir(1.0, 0.0, 0.5 * s)), 0.1));
        // fins pressed to its sides
        o.push(add(FlatCone::new(k.p(1.2 * s, -0.5, 0.1), k.p(2.0 * s, -0.5, -1.0), 0.4, 0.55, t, k.dir(0.0, 1.0, 0.0)), 0.12));
        o.push(add(k.sphere([0.95 * s, -0.85, 1.15], cfg.pick(0.42, 0.5)), 0.03));
        if !cfg.fdm {
            o.push(sub(k.sphere([1.08 * s, -1.24, 1.25], 0.17), 0.02));
            // gill
            o.push(sub(k.vine(&[[0.35 * s, -1.4, 0.75], [0.8 * s, -1.2, 0.3], [0.7 * s, -1.2, -0.3]], &[0.13; 3]), 0.03));
        }
    }
    o
}

/// The cat's frame: on the deck beside the tank, looking along it to the fish; +x is away from the tank.
fn cat_frame() -> Local {
    Local::new(v(7.6, -8.9, DECK), rot(0.0, 0.0, -80.0), 1.0)
}

/// Its paws: the left one on the fish, the right one on the glass below.
const PAWS: [[f64; 3]; 2] = [[0.9, -6.6, 11.3], [0.1, -6.95, 7.6]];

/// The cat, on its hind legs, nose to nose with the fish.
fn cat(cfg: &Cfg) -> Vec<Op> {
    let k = cat_frame();
    let r = cfg.r_haft(0.5);
    let mut o = vec![
        add(k.ell([0.1, 0.1, 2.5], [1.25, 1.35, 1.5]), 0.0),
        add(k.cone([0.2, -0.3, 3.0], [0.4, -3.4, 7.5], 1.15, 1.0), 0.4),
        add(k.cone([0.4, -3.4, 7.5], [0.6, -4.4, 9.0], 0.85, 0.7), 0.3),
        // tail up, its tip curled
        add(k.vine(&[[0.1, 1.1, 2.0], [0.2, 2.3, 2.0], [0.3, 3.0, 3.2], [0.5, 2.7, 4.8], [0.9, 2.9, 6.0], [1.4, 2.5, 6.6]], &[0.6, r, r, r, r, r]), 0.15),
    ];
    for s in [-1.0, 1.0] {
        // hind leg, on tiptoe
        o.push(add(k.ell_r([0.1 + 0.85 * s, -0.1, 2.1], [0.6, 1.05, 1.2], rot(20.0, 0.0, 0.0)), 0.25));
        o.push(add(k.cone([0.1 + 0.95 * s, 0.5, 1.6], [0.1 + 0.95 * s, 0.35, 0.5], 0.6, r), 0.15));
        o.push(add(k.ell([0.1 + 0.95 * s, -0.15, 0.3], [0.55, 0.9, 0.5]), 0.1));
    }
    for ([a, b], paw) in [[[1.0, -3.3, 7.3], [1.9, -4.5, 8.9]], [[-0.1, -3.4, 7.1], [-0.1, -5.0, 6.5]]].into_iter().zip(PAWS) {
        o.push(add(k.cone(a, b, 0.65, r), 0.2));
        o.push(add(k.cone(b, paw, r, r), 0.08));
        o.push(add(k.sphere(paw, 0.6), 0.1));
    }
    o.extend(small_cat_head(cfg, &Local::new(k.p(0.65, -4.7, 9.5), k.r * rot(-14.0, 0.0, 0.0), 1.05)));
    o
}

/// The kitten's frame: on the pump, before its pipe.
fn kitten_frame() -> Local {
    Local::new(v(5.9, -2.0, PUMP_TOP - 0.1), rot(0.0, 0.0, 12.0), 0.85)
}

/// The kitten, sitting, one paw stretched up to where the fish is going to come from.
fn kitten(cfg: &Cfg) -> Vec<Op> {
    let k = kitten_frame();
    let r = cfg.r_haft(0.45) / k.s;
    let mut o = vec![
        add(k.ell([0.0, 0.35, 1.0], [1.15, 1.05, 1.25]), 0.0),
        add(k.cone([0.0, 0.2, 1.5], [0.0, -0.35, 3.2], 0.95, 0.75), 0.35),
        // tail round its feet
        add(k.vine(&[[-0.5, 1.1, 0.4], [-1.4, 0.9, 0.35], [-1.7, -0.1, 0.35], [-1.3, -1.0, 0.4]], &[r; 4]), 0.12),
        // one paw stands, the other one begs
        add(k.cone([-0.5, -0.45, 2.3], [-0.5, -0.95, 0.35], 0.6, r), 0.15),
        add(k.cone([0.5, -0.4, 2.7], [1.15, -1.0, 3.3], 0.6, r), 0.15),
        add(k.cone([1.15, -1.0, 3.3], [1.2, -1.35, 4.6], r, r), 0.08),
        add(k.sphere([1.2, -1.35, 4.6], 0.6), 0.08),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.85 * s, 0.0, 0.7], [0.6, 1.05, 0.85]), 0.15));
        o.push(add(k.ell([0.85 * s, -0.95, 0.25], [0.5, 0.6, 0.45]), 0.1));
    }
    o.extend(small_cat_head(cfg, &Local::new(k.p(-0.1, -0.5, 4.1), k.r * rot(-48.0, 0.0, 8.0), 0.9)));
    o
}

/// The catfish in the tank, curled up because there is no more room, its mouth open toward the gauge. Seen from above once the
/// lid is off. z = 0 of its frame is the water.
fn catfish(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(0.0, 0.0, WATER), M3::ID, 1.0);
    let t = cfg.pick(0.7, 1.0);
    let feeler = cfg.r_haft(0.45);
    let body = [[-1.2, -3.0, -0.2], [-2.6, -0.4, -0.2], [-2.6, 2.6, -0.2], [0.2, 4.2, -0.2], [3.1, 3.3, -0.2], [4.2, 0.6, -0.1], [3.9, -1.9, 0.0]];
    let mut o = vec![
        add(k.vine(&body, &[2.0, 2.1, 2.0, 1.7, 1.3, 0.9, 0.65]), 0.0),
        add(k.ell([-0.9, -3.6, 0.5], [2.7, 2.5, 1.6]), 0.5),
        // the lower lip comes forward
        add(k.ell([-0.9, -4.7, 0.0], [2.3, 1.6, 0.9]), 0.2),
        // fins of the back and the tail
        add(FlatCone::new(k.p(-2.7, 0.4, 1.3), k.p(-2.75, 1.5, 3.0), 1.1, 0.5, t, k.dir(0.0, 1.0, 0.0)), 0.15),
        add(FlatCone::new(k.p(3.95, -1.5, 0.1), k.p(3.5, -3.5, 0.7), 0.6, 1.3, t, k.dir(0.0, 0.0, 1.0)), 0.15),
    ];
    // the gape
    o.push(sub(k.ell_r([-0.9, -6.0, 1.05], [1.75, 2.2, 0.55], rot(-8.0, 0.0, 0.0)), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere([-0.9 + 1.25 * s, -3.3, 1.95], cfg.pick(0.45, 0.55)), 0.04));
        if !cfg.fdm {
            o.push(sub(k.sphere([-0.9 + 1.3 * s, -3.5, 2.4], 0.17), 0.02));
        }
    }
    // feelers on the water
    for line in [[[-3.0, -4.6, 0.6], [-4.4, -4.0, 0.2], [-5.4, -2.6, 0.15]], [[1.2, -4.6, 0.6], [2.0, -5.0, 0.2], [2.3, -5.7, 0.15]]] {
        o.push(add(k.vine(&line, &[feeler; 3]), 0.08));
    }
    // the collar of the last cat behind its head, with the bell on top
    let (c, along) = ([-2.05, -1.4, -0.2], k.dir(-0.45, 0.9, 0.0));
    o.push(add(Ring(k.p(c[0], c[1], c[2]), along, 2.2, cfg.pick(0.38, 0.5)), 0.04));
    let bell = [c[0], c[1], 2.65];
    o.push(add(k.sphere(bell, 0.75), 0.05));
    if !cfg.fdm {
        let slot = along.cross(v(0.0, 0.0, 1.0)) * 0.4;
        let top = k.p(bell[0], bell[1], bell[2] + 0.75);
        o.push(sub(crate::sdf::Cone(top - slot, top + slot, 0.14, 0.14), 0.02));
    }
    o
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
    use crate::kits::village::bounds;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// One body, without a sealed hollow (which would be a body with a negative volume).
    fn whole(m: &Manifold) -> bool {
        let parts = m.decompose();
        parts.iter().filter(|b| b.volume() > 0.01).count() == 1 && parts.iter().all(|b| b.volume() > -1e-3)
    }

    fn cfgs() -> [Cfg; 2] {
        [false, true].map(|fdm| Cfg { draft: true, fdm, ..Cfg::default() })
    }

    fn hit(a: &Manifold, b: &Manifold) -> f64 {
        (a ^ b).volume()
    }

    /// The cat stands on the deck with both feet and has both paws on its prey; everything stays within the square.
    #[test]
    fn the_cat_reaches_the_fish() {
        for cfg in &cfgs() {
            let fdm = cfg.fdm;
            let deck = bx(-HALF, HALF, -HALF, HALF, DECK, DECK + 0.2);
            let (fish, puss, glass) = (sculpted(cfg, &stuck(cfg)), sculpted(cfg, &cat(cfg)), glass(cfg).translate(0.0, -RT, 0.0));
            for (name, m) in [("fish", &fish), ("cat", &puss)] {
                let b = bounds(m);
                assert!(whole(m), "{name} {b:.2?}, fdm {fdm}");
                assert!(b[1] > -12.5 && b[3] < 12.5 && b[5] < RIM, "{name} {b:.2?}, fdm {fdm}");
            }
            assert!(hit(&fish, &glass) > 1.0, "fdm {fdm}");
            let k = cat_frame();
            for s in [-1.0, 1.0] {
                let p = k.p(0.1 + 0.95 * s, -0.1, 0.0);
                let print = &(&puss ^ &deck) ^ &cyl(p[0], p[1], DECK - 1.0, 1.1, 3.0, 24);
                assert!(print.volume() > 0.15, "foot {s}: {:.3}, fdm {fdm}", print.volume());
                let below = &puss ^ &bx(-20.0, 20.0, -20.0, 20.0, DECK, DECK + 0.1);
                assert!((&below - &deck).volume() < 1e-3, "a foot hangs over the edge, fdm {fdm}");
            }
            for (q, prey) in PAWS.iter().zip([&fish, &glass]) {
                let p = k.p(q[0], q[1], q[2]);
                let paw = &puss ^ &ball(cfg, p[0], p[1], p[2], 0.9, [1.0; 3], 24);
                assert!(hit(&paw, prey) > 0.02, "paw {q:?}: {:.3}, fdm {fdm}", hit(&paw, prey));
            }
            // it is not sunk into the tank
            let drum = cyl(0.0, 0.0, DECK, RT, RIM - DECK, 128);
            assert!(hit(&puss, &drum) < 0.05 * puss.volume(), "{:.2} of {:.2}, fdm {fdm}", hit(&puss, &drum), puss.volume());
        }
    }

    /// The kitten sits on the pump and is clear of the braces beside it.
    #[test]
    fn the_kitten_sits_on_the_pump() {
        for cfg in &cfgs() {
            let fdm = cfg.fdm;
            let m = sculpted(cfg, &kitten(cfg));
            let b = bounds(&m);
            assert!(whole(&m), "{b:.2?}, fdm {fdm}");
            let top = bx(PUMP[0], PUMP[1], PUMP[2], PUMP[3], PUMP_TOP - 1.0, PUMP_TOP + 0.1);
            assert!(hit(&m, &top) > 0.5 && b[2] > PUMP_TOP - 1.0, "{b:.2?}, fdm {fdm}");
            let (lo, hi) = (GROUND + 1.6, (GROUND + NECK) / 2.0 - 0.4);
            for s in [-1.0, 1.0] {
                let brace = rod(leg(1.0, s, lo), leg(1.0, -s, hi), cfg.pick(0.75, 0.9), 16);
                assert!(hit(&m, &brace) == 0.0, "brace {s}: {b:.2?}, fdm {fdm}");
            }
        }
    }

    /// The catfish lies in the water, leaves the rim of the tank free and does not touch the closed lid.
    #[test]
    fn the_lid_closes_over_the_catfish() {
        for cfg in &cfgs() {
            let fdm = cfg.fdm;
            let m = sculpted(cfg, &catfish(cfg));
            let b = bounds(&m);
            assert!(whole(&m), "{b:.2?}, fdm {fdm}");
            assert!(b[2] > DECK + KEY[2] + CLEAR + 1.0, "{b:.2?}, fdm {fdm}");
            assert!(b[5] < RIM - SEAT - 0.2, "{b:.2?}, fdm {fdm}");
            assert!((&m - &cyl(0.0, 0.0, 0.0, Q - 0.3, 99.0, 96)).volume() < 1e-3, "{b:.2?}, fdm {fdm}");
        }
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

//! Goblinoid War Camp (#189), batch 4: Grog Pit (#201), 2x2. An open drinking den round a fermenting vat with a ladder: a
//! plank bar with casks behind it, log benches and a hide for gambling. Pieces: `base`; `awning`, stitched hides on a frame
//! of poles over the bar, whose beams sit on pins on the four posts and which lifts off.
//!
//! Detail pass (#2604): the game is over. A toad sits on the gambling hide among all the coins, wearing the horned helmet of the
//! goblin opposite, and turns a die over with its tongue. The goblin sits on the left bench in a cask on two straps, head in
//! hands; its breeches and boots, lost as well, are on the right bench.
//!
//! Units mm, Z up, front = -Y.
use crate::geom::{linspace, rot, v};
use crate::kits::cavern::cask;
use crate::kits::folk::interp;
use crate::kits::forest_folk::turned;
use crate::kits::goblin::{self, Mood};
use crate::kits::infernal::{bone, horned_skull};
use crate::kits::place::Local;
use crate::kits::steppe_camp::{bucket, rock, sack};
use crate::kits::townsfolk::frog_ops;
use crate::kits::underdark::{filled, lathe};
use crate::kits::village::{G, bx, chain, cone, cyl, cyl_x, cyl_y, diff, hull, make_room, section, solid, sphere, torus, union};
use crate::kits::village_base::barrel;
use crate::kits::village_props::{PIN_H, ladder, pin, pin_r, skull};
use crate::kits::war::{DEEP, Mud, PH, Roof, along, boards, clan_mark, cleaver, log, mud, put, stake, tie, tusk};
use crate::rng::Rng;
use crate::sdf::{self, Field, Op, Ring, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Half side of the plate.
const C: f64 = G;
/// Height at which things are set down.
const Z: f64 = PH - 0.3;
/// Vat: middle, radius at the foot and at the rim, height, and height of the grog in it.
const VAT: [f64; 2] = [10.8, 10.4];
const VR: [f64; 2] = [8.2, 7.8];
const VH: f64 = 17.0;
const GROG: f64 = 15.0;
/// Gambling hide: its middle, and the height of its upper side over the ground.
const MAT: [f64; 2] = [10.4, -13.8];
fn mat_top(cfg: &Cfg) -> f64 {
    0.4 + cfg.pick(0.9, 1.1)
}
/// Height of the seat of a bench over the ground.
const SEAT: f64 = 4.2;
/// The toad and the die it turns, from the middle of the hide.
const TOAD: [f64; 2] = [3.5, -0.4];
const DIE: [f64; 2] = [-1.6, -0.4];
/// Cask the goblin wears: radius by height.
const WORN: &[(f64, f64)] = &[(0.0, 2.3), (1.4, 2.55), (2.8, 2.7), (4.2, 2.55), (5.6, 2.3)];
/// Awning: middle, half distance of the posts across and along it, and the lower edge of its beams.
const AWN: [f64; 2] = [-10.4, 8.0];
const PX: f64 = 7.6;
const PY: f64 = 14.0;
const Z0: f64 = 34.0;
/// Thickness of the beams that lie on the posts.
const BEAM: f64 = 4.2;
/// The slopes of the awning; its ridge runs along Y after a turn.
const ROOF: Roof = Roof { hw: PX + BEAM / 2.0, hl: PY, z1: Z0 + 0.6, t: BEAM, over: 1.0 };

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(201);
    let base = base(cfg, &mut rng);
    let mut pieces = vec![("base", base), ("awning", awning(cfg, &mut rng))];
    make_room(&mut pieces, "awning", "base", 40.0, 60.0);
    filled(pieces)
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let ground = Mud {
        level: &[[-23.0, 22.0, 0.0, 23.0], [0.0, 22.0, -23.0, -7.0], [-19.0, -8.0, -21.0, -10.0]],
        ruts: &[],
        prints: &[[-3.4, -20.6, 80.0, 5.8], [-0.4, -13.6, 96.0, 5.8], [-4.0, -7.6, 100.0, 5.8], [-20.6, -7.6, 60.0, 5.4], [4.4, -4.6, 70.0, 5.4]],
        pits: &[],
    };
    let mut parts = vec![mud(cfg, C, C, rng, &ground)];
    parts.extend(vat(cfg, rng));
    parts.extend(bar(cfg, rng));
    parts.extend(gamblers(cfg, rng));
    parts.extend([loser(cfg), winner(cfg), stakes_lost(cfg)]);
    parts.extend(posts(cfg, rng));
    parts.extend(litter(cfg, rng));
    &union(&parts) ^ &bx(-C, C, -C, C, 0.0, 90.0)
}

/// The vat: staves with four hoops, grog with foam that runs over the rim, a paddle, a ladder, a tap over a bucket.
fn vat(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let [x, y] = VAT;
    let [r0, r1] = VR;
    let wall = cfg.pick(1.1, 1.3);
    let s = cfg.seg(72);
    let at_height = |z: f64| r0 + (r1 - r0) * z / VH;
    let mut tub = lathe(cfg, &[[0.0, -0.4], [r0, -0.4], [r1, VH], [r1 - wall, VH], [r1 - wall, GROG], [0.0, GROG]], 0.0, 0.0, 0.0, 72);
    let n = cfg.choose(26, 18);
    let k = cfg.pick(0.24, 0.32);
    let joints: Vec<Manifold> = (0..n)
        .map(|i| {
            let a = 2.0 * PI * i as f64 / n as f64;
            let (p, q) = (at_height(0.6), at_height(VH + 0.6));
            chain(&[v(p * a.cos(), p * a.sin(), 0.6), v(q * a.cos(), q * a.sin(), VH + 0.6)], &[k], 6)
        })
        .collect();
    tub = diff(&tub, &joints);
    let mut m = vec![tub];
    let hoop = cfg.pick(0.5, 0.6);
    for z in [1.6, 6.0, 11.4, 15.4] {
        let r = at_height(z);
        let ring = &cone(0.0, 0.0, z - 0.7, r + hoop, r + hoop, 1.4, s) - &cyl(0.0, 0.0, z - 1.0, r - 0.5, 2.0, s);
        m.push(ring);
        for i in 0..6 {
            let a = PI * i as f64 / 3.0 + 0.3 * z;
            m.push(sphere(cfg.pick(0.45, 0.6), 10).translate((r + hoop) * a.cos(), (r + hoop) * a.sin(), z));
        }
    }
    // foam: flat bubbles all over the grog, a crust along the rim, and a run down the left side
    for i in 0..cfg.choose(34, 20) {
        // golden angle: spread evenly
        let (a, d) = (2.399963 * i as f64, (r1 - wall - 0.6) * ((i as f64 + 0.5) / cfg.choose(34.0, 20.0)).sqrt());
        m.push(sphere(rng.uniform(0.7, 1.25), 12).scale(1.0, 1.0, 0.75).translate(d * a.cos(), d * a.sin(), GROG));
    }
    for (a, l) in [(168.0, 5.4), (182.0, 4.6), (196.0, 3.6)] {
        let (sa, ca) = f64::to_radians(a).sin_cos();
        let p = |z: f64, out: f64| v((at_height(z) + out) * ca, (at_height(z) + out) * sa, z);
        let run = [v(5.6 * ca, 5.6 * sa, GROG + 0.4), p(VH, -0.5).with_z(VH + 0.3), p(VH - 1.0, 0.1), p(VH - l, 0.1)];
        m.push(chain(&run, &[1.0, 1.0, 0.9, 0.75], 12));
        m.push(crate::kits::village::at(&sphere(1.0, 12), p(VH - l, 0.2)));
    }
    m.push(skull(cfg, 1.8, -3.4, GROG + 0.8, 3.0, 20.0));
    m.push(bone(cfg, v(-3.0, -2.8, GROG), v(-4.2, -1.0, GROG + 2.2), 0.55));
    // paddle to stir with, leaning on the rim at the back right
    let paddle = union(&[cyl(0.0, 0.0, 0.0, 0.75, 13.0, 14), hull(&[bx(-0.6, 0.6, -0.5, 0.5, 9.6, 9.8), bx(-1.9, 1.9, -0.5, 0.5, 11.4, 15.6)])]);
    m.push(along(&paddle, v(3.4, 3.1, GROG - 0.6), v(5.2, 4.7, VH + 0.6)));
    // clan mark between two hoops, to the left of the ladder and at the right side
    for (a, mark) in [(-48.0, 0), (62.0, 1), (170.0, 2)] {
        let r = at_height(8.7);
        m.push(clan_mark(cfg, mark, 1.9).translate(0.0, -r + 0.05, 8.7).rotate(0.0, 0.0, a));
    }
    let mut out = vec![union(&m).translate(x, y, Z)];
    out.push(ladder(cfg, [x, y - 13.6, Z - 0.5], [x, y - r1, Z + VH], 5.2, 6, 0.7, 0.6, 3.4));
    // tap toward the bar, with a bucket under it
    let (tx, ty, tz) = (x - at_height(6.0), y - 0.6, Z + 8.6);
    out.push(cyl_x(ty, tz, 0.85, tx - 2.6, tx + 1.0, 14));
    out.push(cyl(tx - 2.2, ty, tz - 1.7, 0.7, 3.2, 14));
    out.push(bx(tx - 2.6, tx - 1.8, ty - 1.3, ty + 1.3, tz + 1.2, tz + 2.1));
    out.push(bucket(cfg, tx - 2.2, ty, Z, 1.9, 3.8));
    out
}

/// Horn to drink from, its mouth up at the origin, curved toward +X.
fn drinking_horn(cfg: &Cfg) -> Manifold {
    let h = tusk(cfg, &[v(0.0, 0.0, 0.0), v(0.3, 0.0, -1.8), v(1.4, 0.0, -3.4), v(3.4, 0.0, -4.0)], 1.05);
    let mouth = cyl(0.0, 0.0, -0.5, 1.25, 1.1, 18);
    diff(&union(&[h, mouth]), &[cyl(0.0, 0.0, 0.0, cfg.pick(0.6, 0.35), 2.0, 14)])
}

/// Wooden mug with a handle and foam on top.
fn mug(cfg: &Cfg) -> Manifold {
    union(&[
        cone(0.0, 0.0, -0.3, 1.15, 1.0, 2.6, cfg.seg(28)),
        torus(0.9, cfg.pick(0.35, 0.5), 8, 16).rotate(90.0, 0.0, 0.0).translate(1.2, 0.0, 1.1),
        sphere(0.95, 14).scale(1.0, 1.0, 0.6).translate(0.0, 0.0, 2.3),
    ])
}

/// The bar, a plank on two casks with boards in front of it, and the store of casks behind.
fn bar(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let (x0, x1, y, h) = (-23.0, -4.6, 3.2, 9.6);
    let mut out = Vec::new();
    for x in [x0 + 3.4, x1 - 3.4] {
        out.push(barrel(cfg, x, y, Z, 2.8, h));
    }
    // boards between the casks, nailed to two rails
    let mid = (x0 + x1) / 2.0;
    out.push(boards(cfg, [x0 + 3.0 - mid, x1 - 3.0 - mid], [DEEP, Z + h + 0.3], rng, [0.6, 1.0], false).translate(mid, y - 1.6, 0.0));
    out.push(bx(x0 + 3.4, x1 - 3.4, y - 1.4, y - 0.2, Z + 1.0, Z + 2.6));
    out.push(bx(x0 + 3.4, x1 - 3.4, y - 1.4, y - 0.2, Z + h - 2.0, Z + h + 0.3));
    out.push(clan_mark(cfg, 1, 2.9).translate(mid, y - 2.5, Z + 4.8));
    // three planks of uneven length on top
    let g = cfg.pick(0.15, 0.25);
    out.push(bx(x0 + 1.4, x1 - 1.4, y - 2.8, y + 2.8, Z + h - 0.2, Z + h + 0.7));
    for (i, (a, b)) in [(0.0, 0.9), (0.8, 0.0), (0.2, 0.6)].into_iter().enumerate() {
        let c = y - 3.3 + 2.2 * i as f64;
        out.push(bx(x0 + a, x1 - b, c + g, c + 2.2 - g, Z + h, Z + h + 1.3 + 0.1 * i as f64));
    }
    let top = Z + h + 1.3;
    let mut set = |m: &Manifold, dx: f64, dy: f64, a: f64| out.push(put(m, mid + dx, y + dy, top, a));
    set(&mug(cfg), -5.6, -1.6, 200.0);
    set(&mug(cfg), 2.0, -2.0, 300.0);
    set(&mug(cfg), 4.4, 0.4, 40.0);
    set(&skull(cfg, 0.0, 0.0, 1.0, 2.7, 0.0), -1.8, -1.0, -14.0);
    let knife = cleaver(cfg, 6.0).rotate(170.0, 0.0, 0.0).translate(0.0, 0.0, 4.9);
    set(&knife, -7.4, 0.8, 30.0);
    // a horn in a stand made of a jaw: two tusks hold it
    let stand = union(&[
        drinking_horn(cfg).translate(-0.6, 0.0, 4.4),
        bx(-1.3, 2.8, -0.9, 0.9, -0.3, 0.7),
        cyl(0.3, 0.0, 0.0, 0.75, 1.6, 12),
    ]);
    set(&stand, 6.2, 0.6, -20.0);
    // casks: two lying with taps toward the bar, one on top of them, and one standing with horns on its head
    let (cy, r) = (17.8, 3.0);
    for x in [-19.8, -13.4] {
        out.push(cask(cfg, x, cy, Z, r, 8.0, 0.0, true, true));
    }
    out.push(cask(cfg, -16.6, cy + 0.3, Z + 5.1, r, 7.6, 0.0, true, true));
    out.push(barrel(cfg, -7.0, 18.6, Z, 2.7, 7.6));
    out.push(mug(cfg).translate(-7.8, 17.8, Z + 7.6));
    out.push(skull(cfg, -6.2, 19.4, Z + 8.4, 2.4, -30.0));
    // stools for the drinkers
    for (x, y) in [(-15.4, -2.4), (-9.4, -2.8)] {
        out.push(log(cfg, v(x, y, DEEP), v(x, y, Z + 4.6), 2.0, rng));
    }
    out
}

/// Log bench from (x0, y0) to (x1, y1): a trunk with a flat seat on two short logs.
fn bench(cfg: &Cfg, [x0, y0]: [f64; 2], [x1, y1]: [f64; 2], rng: &mut Rng) -> Manifold {
    let (l, a) = ((x1 - x0).hypot(y1 - y0), (y1 - y0).atan2(x1 - x0).to_degrees());
    let trunk = log(cfg, v(0.0, 0.0, 3.0), v(l, 0.0, 3.0), 2.0, rng);
    let mut out = vec![diff(&trunk, &[bx(-1.0, l + 1.0, -3.0, 3.0, SEAT, 6.0)])];
    for x in [0.2 * l, 0.8 * l] {
        out.push(log(cfg, v(x, -2.0, 0.6), v(x, 2.0, 0.6), 1.2, rng));
        out.push(bx(x - 0.8, x + 0.8, -1.2, 1.2, 0.0, 2.4));
    }
    put(&union(&out), x0, y0, Z, a)
}

/// Gambling: a hide on the ground with dice, a heap of coins, knucklebones and a knife in it, and three benches round it.
fn gamblers(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let [x, y] = MAT;
    let mut out = vec![
        bench(cfg, [3.4, -22.4], [17.6, -22.2], rng),
        bench(cfg, [21.4, -20.0], [21.8, -7.6], rng),
        bench(cfg, [-0.2, -9.6], [0.4, -19.2], rng),
    ];
    // outline of a flayed hide: legs at the corners
    let edge = [
        [-6.4, -4.2], [-4.6, -4.8], [-3.4, -3.8], [3.2, -3.7], [4.8, -4.9], [6.5, -4.0], [5.4, -2.4], [5.6, 2.2], [6.6, 3.8], [5.0, 4.8], [3.4, 3.8],
        [0.8, 3.9], [0.0, 5.2], [-0.9, 3.9], [-3.6, 3.7], [-5.0, 4.7], [-6.5, 3.8], [-5.4, 2.2], [-5.5, -2.4],
    ];
    let up = cfg.pick(0.9, 1.1);
    let mut mat = vec![Manifold::extrude(&section(&edge), up + 0.5).translate(0.0, 0.0, -0.5)];
    // stitches along the edge and a ring drawn in the middle
    let r = cfg.pick(0.35, 0.5);
    for i in 0..9 {
        let u = -3.2 + 0.8 * i as f64;
        for q in [-1.0, 1.0] {
            mat.push(chain(&[v(u, 3.2 * q, up), v(u + 0.2, 2.6 * q, up)], &[r], 8));
        }
    }
    mat.push(torus(2.3, r, 8, cfg.seg(36)).translate(0.6, 0.0, up));
    let die = |a: f64, s: f64| {
        let m = bx(-s, s, -s, s, -0.2, 2.0 * s - 0.2);
        let pits = [[-0.4, -0.4], [0.4, 0.4], [0.0, 0.0]].map(|[a, b]| sphere(0.2, 8).translate(a * s, b * s, 2.0 * s - 0.2));
        if cfg.fdm { m } else { diff(&m, &pits) }.rotate(0.0, 0.0, a)
    };
    for (dx, dy, a) in [(-3.4, 1.2, 20.0), (-3.0, -2.0, 65.0)] {
        mat.push(die(a, 0.75).translate(dx, dy, up));
    }
    // the third one stands on an edge: the toad's tongue lifts its near side
    mat.push(die(0.0, 0.75).translate(0.0, 0.0, -0.55).rotate(0.0, -25.0, 0.0).translate(DIE[0], DIE[1], up + 0.85));
    let coin = cyl(0.0, 0.0, -0.3, cfg.pick(0.8, 1.0), cfg.pick(0.6, 0.9), 14);
    for (px, py, n) in [(4.2, 2.9, 4), (2.6, 3.0, 2), (3.9, -3.4, 3), (2.2, -3.0, 3), (5.0, -3.4, 2)] {
        for i in 0..n {
            let k = 0.55 * i as f64;
            mat.push(coin.rotate(rng.uniform(-8.0, 8.0), 0.0, 0.0).translate(px + rng.uniform(-0.15, 0.15), py, up + 0.2 + k));
        }
    }
    // more of them under the toad, slipping out all round
    for i in 0..9 {
        let a = 2.0 * PI * i as f64 / 9.0;
        let tilted = coin.rotate(0.0, 12.0, a.to_degrees());
        mat.push(tilted.translate(TOAD[0] + 2.3 * a.cos(), TOAD[1] + 2.1 * a.sin(), up + 0.2));
    }
    mat.push(cleaver(cfg, 6.0).rotate(168.0, 0.0, 0.0).translate(-1.0, 1.4, up + 4.9));
    out.push(union(&mat).translate(x, y, Z + 0.4));
    // mugs on the benches, a horn on the ground
    out.push(mug(cfg).translate(5.4, -22.4, Z + 4.2));
    out.push(mug(cfg).translate(21.5, -17.6, Z + 4.2));
    // a keg as a table in the left front corner
    let (kx, ky) = (-13.6, -15.4);
    out.push(barrel(cfg, kx, ky, Z, 3.2, 8.4));
    out.push(cyl(kx, ky, Z + 7.8, 4.0, 1.3, cfg.seg(40)));
    for (dx, dy, a) in [(-1.8, 0.6, 160.0), (1.6, 1.4, 20.0)] {
        out.push(put(&mug(cfg), kx + dx, ky + dy, Z + 9.1, a));
    }
    out.push(bone(cfg, v(kx - 1.0, ky - 2.2, Z + 9.4), v(kx + 2.2, ky - 1.4, Z + 9.4), 0.6));
    for (dx, dy) in [(-6.6, -2.0), (5.4, -4.8)] {
        out.push(log(cfg, v(kx + dx, ky + dy, DEEP), v(kx + dx, ky + dy, Z + 4.4), 1.9, rng));
    }
    out
}

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The goblin that has lost everything, on the left bench, facing +X: a cask on two straps instead of clothes, its bare
/// legs hanging out below, its elbows on the rim and its cheeks in its hands. z = 0 is the bottom of the cask.
fn loser(cfg: &Cfg) -> Manifold {
    let k = Local::new(v(1.3, -14.4, Z + SEAT - 0.3), rot(0.0, 0.0, 90.0), 1.0);
    let finger = cfg.r_feature(0.36);
    let mut o = vec![add(turned(k, WORN), 0.0)];
    // joints between the staves, then the hoops over them
    let n = cfg.choose(16, 10);
    let groove = cfg.pick(0.18, 0.26);
    for i in 0..n {
        let a = 2.0 * PI * (i as f64 + 0.5) / n as f64;
        let line: Vec<[f64; 3]> = linspace(-0.3, 5.9, 7)
            .map(|z| {
                let r = interp(z, WORN) + 0.05;
                [r * a.sin(), -r * a.cos(), z]
            })
            .collect();
        o.push(sub(k.tube(&line, &[groove; 7]), 0.04));
    }
    for z in [0.8, 2.0, 3.6, 4.8] {
        o.push(add(Ring(k.p(0.0, 0.0, z), k.dir(0.0, 0.0, 1.0), interp(z, WORN), cfg.pick(0.3, 0.42)), 0.03));
    }
    if !cfg.fdm {
        // a gap between the rim and the goblin
        o.push(sub(k.disc([0.0, 0.0, 4.9], [0.0, 0.0, 7.0], 1.72, 1.72, 0.1), 0.03));
    }
    o.extend([
        add(k.cone([0.0, 0.05, 3.5], [0.0, 0.0, 5.8], 1.3, 1.25), 0.05),
        add(k.ell([0.0, 0.0, 6.3], [1.75, 1.15, 1.3]), 0.3),
        add(k.cone([0.0, -0.1, 7.1], [0.0, -0.6, 8.6], 0.85, 0.8), 0.3),
    ]);
    let strap = cfg.pick(0.32, 0.5);
    for s in [-1.0, 1.0] {
        // over the shoulder, from rim to rim
        let over = [[0.95 * s, -2.05, 5.3], [1.0 * s, -1.25, 6.7], [1.05 * s, -0.1, 7.5], [1.0 * s, 1.2, 6.7], [0.95 * s, 2.05, 5.3]];
        o.push(add(k.tube(&over, &[strap; 5]), 0.05));
        // elbow on the rim, the hand under the cheek and two or three fingers up its side
        o.push(add(k.cone([1.55 * s, 0.0, 6.8], [1.75 * s, -1.5, 6.1], 0.72, 0.62), 0.25));
        o.push(add(k.cone([1.75 * s, -1.5, 6.1], [1.7 * s, -1.75, 8.4], 0.6, 0.5), 0.12));
        o.push(add(k.ell([1.68 * s, -1.8, 8.8], [0.5, 0.65, 0.6]), 0.12));
        // leg: a knobby knee, and a foot that just reaches the ground
        o.push(add(k.cone([0.9 * s, -1.3, 0.6], [0.95 * s, -1.45, -1.5], 0.78, 0.66), 0.1));
        o.push(add(k.sphere([0.95 * s, -1.6, -1.5], 0.76), 0.15));
        o.push(add(k.cone([0.95 * s, -1.45, -1.6], [1.0 * s, -1.4, -3.2], 0.62, 0.56), 0.12));
        o.push(add(k.cone([1.0 * s, -1.3, -3.25], [1.1 * s, -2.4, -3.3], 0.6, 0.55), 0.12));
        for d in cfg.choose(vec![-0.5, 0.0, 0.5], vec![-0.45, 0.45]) {
            o.push(add(k.cone([1.1 * s + 0.7 * d, -2.5, -3.3], [1.15 * s + 1.1 * d, -3.35, -3.4], 0.4, finger), 0.06));
        }
    }
    // it cannot believe that the toad is still playing; the ears hang
    let head = Local::new(k.p(0.0, -0.8, 9.6), k.r * rot(8.0, 0.0, 0.0), 0.9);
    o.extend(goblin::head(cfg, &head, Mood::Stare, [3.7, 0.9, -1.1]));
    // the fingers lie over the cheeks
    for s in [-1.0, 1.0] {
        for y in cfg.choose(vec![-2.05, -1.55, -1.05], vec![-1.9, -1.1]) {
            o.push(add(k.cone([1.7 * s, y, 8.8], [1.82 * s, y + 0.15, 9.75], finger, finger), 0.06));
        }
    }
    sculpted(cfg, &o)
}

/// The toad that has won, on its coins, facing -X: the goblin's horned helmet on the back of its head, its tongue out on the
/// raised die.
fn winner(cfg: &Cfg) -> Manifold {
    let top = Z + mat_top(cfg);
    let (c, r, s) = (v(MAT[0] + TOAD[0], MAT[1] + TOAD[1], top + 0.15), rot(0.0, 0.0, -90.0), 1.45);
    let k = Local::new(c, r, s);
    let mut o = frog_ops(cfg, &sdf::Local { c, r, s }, 2, 16, 0.12, 2604);
    // helmet: a dome, its rim, a crest and two horns; it sits askew
    let h = Local::new(k.p(0.0, 0.55, 1.9), r * rot(-10.0, 9.0, 0.0), s);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.05, 1.05, 1.0]), 0.03));
    o.push(add(Ring(h.c, h.dir(0.0, 0.0, 1.0), 1.05 * s, cfg.pick(0.32, 0.5)), 0.05));
    o.push(add(h.vine(&[[0.0, -0.95, 0.35], [0.0, -0.6, 0.9], [0.0, 0.0, 1.1], [0.0, 0.6, 0.9], [0.0, 0.95, 0.35]], &[cfg.pick(0.16, 0.3); 5]), 0.05));
    let tip = cfg.pick(0.26, 0.36);
    for q in [-1.0, 1.0] {
        o.push(add(h.vine(&[[0.8 * q, 0.0, 0.4], [1.5 * q, 0.0, 0.55], [1.95 * q, 0.0, 1.0], [2.0 * q, 0.0, 1.7]], &[0.42, 0.4, 0.34, tip]), 0.06));
    }
    // tongue: out of the mouth, down onto the side of the die that it lifts
    let x = MAT[0] + DIE[0];
    let y = c[1];
    let t = cfg.pick(0.45, 0.6);
    let world = Local::new(v(0.0, 0.0, 0.0), rot(0.0, 0.0, 0.0), 1.0);
    let way = [[c[0] - 1.45 * s, y, top + 2.05], [c[0] - 2.1 * s, y, top + 2.35], [x + 1.4, y, top + 2.45], [x + 0.5, y, top + 1.85]];
    o.push(add(world.tube(&way, &[t, t, 0.95 * t, 1.15 * t]), 0.06));
    o.push(add(world.ell([x + 0.45, y, top + 1.85], [0.6, 0.65, 0.45]), 0.1));
    sculpted(cfg, &o)
}

/// What else the goblin has lost, on the right bench: its breeches, hung over the seat with a patch on one leg, and its boots.
fn stakes_lost(cfg: &Cfg) -> Manifold {
    // the origin is on the seat, -Y points to the hide
    let k = Local::new(v(21.62, -13.7, Z + SEAT), rot(0.0, 0.0, -90.0), 1.0);
    let cloth = cfg.pick(0.62, 0.75);
    let mut o = vec![add(k.cuboid([0.0, 0.9, 0.35], [1.6, 0.75, 0.6], 0.25), 0.0)];
    // waistband
    o.push(add(k.cone([-1.5, 1.6, 0.4], [1.5, 1.6, 0.4], 0.55, 0.55), 0.08));
    for s in [-1.0, 1.0] {
        let leg = [[0.75 * s, 0.9, 0.35], [0.85 * s, -1.3, 0.35], [0.95 * s, -2.15, -0.8], [1.05 * s, -2.3, -2.7]];
        o.push(add(k.tube(&leg, &[cloth, cloth, cloth, 1.1 * cloth]), 0.15));
        // frayed cuff
        o.push(add(k.disc([1.05 * s, -2.3, -2.5], [1.05 * s, -2.3, -3.1], 1.3 * cloth, 1.35 * cloth, 0.12), 0.06));
        // boot: shaft with a turned-down top, foot, sole
        let x = -3.2 + 0.85 * s;
        o.push(add(k.disc([x, 0.75, -0.2], [x, 0.85, 2.7], 0.68, 0.75, 0.12), 0.0));
        o.push(add(k.disc([x, 0.83, 2.0], [x, 0.85, 2.75], 0.85, 0.92, 0.15), 0.05));
        o.push(add(k.cone([x, 0.6, 0.5], [x + 0.1 * s, -0.95, 0.42], 0.68, 0.6), 0.2));
        o.push(add(k.cuboid([x, -0.1, 0.05], [0.66, 1.4, 0.25], 0.15), 0.05));
        if !cfg.fdm {
            o.push(sub(k.disc([x, 0.85, 1.9], [x, 0.85, 3.4], 0.42, 0.48, 0.05), 0.03));
        }
    }
    // patch on the thigh with its stitches
    o.push(add(k.cuboid([-0.8, -0.5, 0.95], [0.48, 0.55, 0.16], 0.06), 0.03));
    if !cfg.fdm {
        for (x, y) in [(-1.28, -0.8), (-1.28, -0.2), (-0.32, -0.8), (-0.32, -0.2)] {
            o.push(add(k.cone([x - 0.2, y, 1.02], [x + 0.2, y, 1.02], 0.15, 0.15), 0.03));
        }
    }
    sculpted(cfg, &o)
}

/// The four posts of the awning with a pin on each, horned skulls and horns hanging from them.
fn posts(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let (x, y) = (AWN[0] + sx * PX, AWN[1] + sy * PY);
        out.push(log(cfg, v(x, y, DEEP), v(x, y, Z0), 1.6, rng));
        out.push(pin(cfg, x, y, Z0));
        out.push(tie(cfg, v(x, y, Z0 - 2.6), v(0.0, 0.0, 1.0), 1.45));
        for k in 0..2 {
            // stones wedge the foot
            let a = PI * (k as f64 + 0.25 * sx);
            out.push(rock(cfg, x + 1.9 * a.cos(), y + 1.9 * a.sin(), PH, 1.3, rng, 0.9, 0.15));
        }
        if sy < 0.0 {
            out.push(horned_skull(cfg, x, y - 1.9, 21.0, 1.6, 0.0, true));
            out.push(tie(cfg, v(x, y, 20.4), v(0.0, 0.0, 1.0), 1.5));
        }
    }
    // rail between the back posts with horns on pegs
    let (y, z) = (AWN[1] + PY - 0.6, 22.0);
    out.push(log(cfg, v(AWN[0] - PX - 1.6, y, z), v(AWN[0] + PX + 1.6, y, z + 0.4), 1.1, rng));
    for dx in [-3.8, 0.0, 3.8] {
        out.push(drinking_horn(cfg).rotate(0.0, 0.0, 180.0).translate(AWN[0] + dx, y - 1.3, z + 0.8));
    }
    out
}

/// Stakes and a rail behind the vat, sacks of grain, bones and stones.
fn litter(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out = Vec::new();
    for i in 0..6 {
        let x = 2.0 + 4.1 * i as f64;
        out.push(stake(cfg, v(x, 23.4, DEEP), v(x + rng.uniform(-0.6, 0.6), 23.4, PH + rng.uniform(10.0, 14.0)), 1.1));
    }
    out.push(log(cfg, v(0.4, 22.8, 7.6), v(24.4, 22.8, 8.2), 0.95, rng));
    out.push(sack(cfg, 21.8, 1.6, Z, 96.0, 1.1));
    out.push(sack(cfg, 22.0, -2.6, Z, 200.0, 1.0));
    for (x, y, a) in [(-22.4, -20.4, 30.0), (-6.4, -22.6, -15.0), (5.0, -3.6, 60.0)] {
        let d = v(f64::to_radians(a).cos(), f64::to_radians(a).sin(), 0.0) * 1.8;
        out.push(bone(cfg, v(x, y, PH + 0.2) - d, v(x, y, PH + 0.2) + d, 0.55));
    }
    for (x, y, r) in [(-23.6, -11.0, 1.7), (24.0, -23.6, 1.6), (-23.8, 11.4, 1.5), (-1.0, 18.0, 1.6)] {
        out.push(rock(cfg, x, y, PH + 0.2, r, rng, 0.9, 0.2));
    }
    // one drinker left his mug in the mud
    out.push(mug(cfg).rotate(84.0, 0.0, 40.0).translate(-22.6, -14.8, PH + 0.6));
    out
}

/// Two beams on the posts, tied at both ends, rafters, a ridge pole and hides over them. Its underside is flat.
fn awning(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let places = [-13.4, -4.6, 4.6, 13.4];
    let e = PY + 1.7;
    let mut frame = Vec::new();
    // built with the ridge along X
    for q in [-1.0, 1.0] {
        let y = q * PX;
        let b = BEAM / 2.0;
        frame.push(hull(&[bx(-e, e, y - b, y + b, Z0, Z0 + BEAM - 0.8), bx(-e, e, y - b + 0.6, y + b - 0.6, Z0, Z0 + BEAM)]));
        // tie beam and king post at both ends
        frame.push(bx(q * PY - 1.4, q * PY + 1.4, -PX, PX, Z0, Z0 + 3.0));
        frame.push(log(cfg, v(q * PY, 0.0, Z0 + 1.0), v(q * PY, 0.0, ROOF.apex() - 0.6), 1.3, rng));
        for x in places {
            let slope = log(cfg, v(x, 3.9, 0.0), v(x, ROOF.slope() - 0.3, 0.0), 1.05, rng);
            frame.push(ROOF.on_slope(&slope, q > 0.0));
        }
    }
    frame.push(log(cfg, v(-e, 0.0, ROOF.apex() - 0.7), v(e, 0.0, ROOF.apex() - 0.7), 1.3, rng));
    let holes: Vec<Manifold> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(a, b)| cyl(a * PY, b * PX, Z0 - 1.0, pin_r(cfg) + 0.3, PIN_H + 1.5, cfg.seg(24)))
        .to_vec();
    let mut out = vec![diff(&union(&frame), &holes)];
    let patches = [(-8.0, 7.0, 3.2, false), (6.4, 11.4, 2.8, false), (0.0, 6.6, 3.0, true), (-10.0, 12.0, 2.6, true)];
    out.extend(ROOF.hides(cfg, rng, 8.9, &patches, None));
    out.extend(ROOF.ridge_log(cfg, rng, 6.4));
    let mut m = union(&out).rotate(0.0, 0.0, -90.0);
    // sign over the way in: a skull on the tie beam with a mug on each side; at the back a clan mark on a board
    let y = -PY - 0.9;
    let mut sign = vec![horned_skull(cfg, 0.0, y, Z0 + 2.7, 1.9, 0.0, true)];
    for q in [-1.0, 1.0] {
        sign.push(mug(cfg).translate(4.4 * q, y + 0.3, Z0 + 3.0));
    }
    let board = union(&[
        cyl_y(0.0, 0.0, 3.1, -0.7, 0.9, cfg.seg(32)),
        clan_mark(cfg, 2, 2.2).translate(0.0, -0.8, 0.0),
    ]);
    sign.push(board.rotate(0.0, 0.0, 180.0).translate(0.0, PY + 1.7, Z0 + 5.6));
    m = &m + &union(&sign);
    let m = m.translate(AWN[0], AWN[1], 0.0);
    &m ^ &bx(-C, C, -C, C, Z0, 90.0)
}

//! Cliff Landing (#1549), 3x1, one piece.
//!
//! The way into the fortress for those who do not use the gate. A landing stage with iron rings, a stair of three deep treads cut
//! into the cliff, a niche for the guard halfway up, and a ledge at the top, from which steep steps lead down at the back: their
//! foot is the paving that all pieces have behind the walls. The guard has gone to look for bait. His line is still in the water, and
//! a crab has it by the other end.
//!
//! The water is in front (-Y), the paving at the back.
use crate::geom::{rot, v};
use crate::kits::capital::xz_prism;
use crate::kits::isle::*;
use crate::kits::isle_yard::*;
use crate::kits::mountain::{flag_joints, tool_marks};
use crate::kits::river::sculpted;
use crate::kits::swamp::{coil, lantern, water_plate, WATER};
use crate::kits::underdark::{filled, lathe};
use crate::kits::village::{bx, chain, cyl, cyl_y, diff, hull, rod, torus, union};
use crate::kits::war::spear;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const X: f64 = 1.5 * crate::kits::village::G - EDGE;
const Y: f64 = 0.5 * crate::kits::village::G - EDGE;
/// Landing stage: its right end, front edge and height.
const STAGE: [f64; 3] = [-20.6, -8.6, 5.6];
/// Treads: depth, height of a step, how many. The ledge at the top is one step higher.
const TREAD: f64 = 12.2;
const RISE: f64 = 4.9;
const TREADS: usize = 3;
/// The stair and the ledge have their front edge here; behind this line the cliff goes on up.
const LEDGE: f64 = -10.6;
const CLIFF: f64 = 0.4;
/// Niche of the guard: middle, width, height, back.
const NICHE: [f64; 4] = [-2.3, 11.0, 23.0, 7.6];
/// Steps down to the paving at the back: where they begin (x, y), and how many.
const DOWN: [f64; 2] = [18.4, 0.8];
const STEPS: usize = 5;

/// Front of tread i, and its height; i = TREADS is the ledge.
fn tread(i: usize) -> [f64; 2] {
    [STAGE[0] + TREAD * i as f64, STAGE[2] + RISE * (i + 1) as f64]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1549);
    filled(vec![("landing", landing(cfg, &mut rng))])
}

fn landing(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [_, top] = tread(TREADS);
    let rock = |s: &[[f64; 6]], seed: u64| sea_rock(cfg, &s.iter().map(|s| (v(s[0], s[1], s[2]), v(s[3], s[4], s[5]))).collect::<Vec<_>>(), seed);
    // the cliff rises behind the stair and falls to the ledge at its right end
    let cliff = rock(
        &[
            [-30.0, 5.0, 6.0, 9.0, 8.5, 25.0],
            [-17.0, 5.0, 10.0, 10.0, 8.5, 34.0],
            [-3.0, 5.0, 12.0, 12.0, 8.8, 38.0],
            [9.0, 5.0, 8.0, 8.6, 8.5, 29.0],
            [-24.0, 1.8, 3.0, 5.0, 2.4, 11.0],
            [16.0, 6.0, 6.0, 3.0, 6.0, 20.0],
        ],
        31,
    );
    // rough rock under the front of the stair and of the ledge
    let foot = rock(
        &[
            [-13.0, -7.6, 3.0, 7.5, 3.8, 11.0],
            [-2.0, -7.6, 4.0, 7.5, 3.9, 14.0],
            [10.0, -7.6, 4.0, 7.5, 3.8, 18.0],
            [22.0, -7.4, 5.0, 7.6, 3.8, 23.0],
            [33.0, -7.2, 5.0, 6.0, 4.0, 23.0],
            [35.0, -2.0, 4.0, 3.4, 5.0, 22.0],
        ],
        32,
    );
    let mut steps = vec![bx(STAGE[0] - 0.5, X, LEDGE + 2.0, CLIFF + 1.0, 0.0, STAGE[2])];
    for i in 0..=TREADS {
        let [x, z] = tread(i);
        // the lip of a tread is dressed, the rock under it is not
        steps.push(bx(x, X, LEDGE + 2.0, CLIFF + 1.0, 0.0, z));
        steps.push(hull(&[bx(x - 0.3, X, LEDGE, CLIFF + 1.0, z - 1.6, z), bx(x, X, LEDGE + 2.0, CLIFF + 1.0, z - 3.6, z - 3.5)]));
    }
    let body = union(&[
        cliff,
        foot,
        union(&steps),
        water_plate(cfg, 3.0, 1.0, rng, &[[-35.0, -10.6, 1.0]], None, &[]),
        // core of the cliff and the paving at the back
        bx(-X, 14.0, CLIFF + 1.6, Y, 0.0, 9.0),
        bx(-X, X, CLIFF, Y, 0.0, YARD),
        bx(DOWN[0] - 3.0, X, CLIFF, DOWN[1] + 0.2, 0.0, top),
        stage(cfg),
    ]);

    // free the stage, the treads and the ledge up to the face of the cliff
    let mut cuts = vec![bx(-X - 1.0, STAGE[0], -Y - 1.0, CLIFF, STAGE[2], 60.0)];
    for i in 0..TREADS {
        let [x, z] = tread(i);
        cuts.push(bx(x, x + TREAD, -Y - 1.0, CLIFF, z, 60.0));
    }
    let [x, _] = tread(TREADS);
    cuts.push(bx(x, X + 1.0, -Y - 1.0, CLIFF, top, 60.0));
    // steps at the back, from the ledge down to the paving
    let (run, rise) = ((Y - 1.2 - DOWN[1]) / (STEPS - 1) as f64, (top - YARD) / STEPS as f64);
    let mut p = vec![[DOWN[1], top + 40.0], [DOWN[1], top - rise]];
    for i in 1..STEPS {
        let y = DOWN[1] + run * i as f64;
        p.extend([[y, top - rise * i as f64], [y, top - rise * (i + 1) as f64]]);
    }
    p.extend([[Y + 1.0, YARD], [Y + 1.0, top + 40.0]]);
    let stairs = crate::kits::village::prism(&p, DOWN[0], X + 1.0);
    let mut fill = vec![];
    for i in 1..STEPS {
        fill.push(bx(DOWN[0] - 1.0, X, DOWN[1] - 0.2, DOWN[1] + run * i as f64, 0.0, top - rise * i as f64));
    }
    cuts.push(stairs);

    // the niche with a bench hewn out of the rock, a bowl worn into every tread
    let [nx, nw, nh, ny] = NICHE;
    let [_, z] = tread(1);
    let bench = bx(nx - nw, nx + nw, ny - 3.6, ny + 1.0, z - 1.0, z + 4.6);
    cuts.push(&xz_prism(&opening(nw, nh), CLIFF - 2.0, ny).translate(nx, 0.0, z) - &bench);
    for i in 0..TREADS {
        let [x, z] = tread(i);
        cuts.push(&cyl_y(x + 5.4, z + 23.6, 24.0, LEDGE - 1.0, CLIFF - 1.2, cfg.seg(128)) ^ &bx(x, x + TREAD - 0.5, -Y, Y, z - 1.0, z + 1.0));
    }
    // marks of the pick on the cliff over the stair, joints of the flags on the ledge
    let skip = [[nx - 0.5 * nw - 1.0, nx + 0.5 * nw + 1.0, z, z + nh + 1.5]];
    let picked = tool_marks(cfg, STAGE[0] - 12.0, 14.0, STAGE[2] + 1.0, 34.0, rng, &skip).translate(0.0, CLIFF, 0.0);
    cuts.push(picked);
    cuts.push(&union(&flag_joints(cfg, x, X, LEDGE, CLIFF + 0.4, top, rng, 5.4, &[])) ^ &bx(x + 0.6, X - 0.6, LEDGE + 0.6, CLIFF + 0.3, 0.0, 60.0));

    // at the back the rock is faced with ashlar up to where it breaks off
    let back = &flat_joints(cfg, -X, X, 9, |_| 0.0, rng).rotate(0.0, 0.0, 180.0).translate(0.0, Y, 0.0) ^ &bx(-X, DOWN[0] - 1.0, 0.0, Y + 2.0, YARD + 1.0, 60.0);
    cuts.push(back);

    // cut square to the footprint first, so that the joints lie on the face at the back
    let body = &(&body - &bx(DOWN[0], X + 1.0, DOWN[1], Y + 1.0, YARD, 60.0)) + &union(&fill);
    let mut out = vec![diff(&(&body ^ &bx(-X, X, -Y, Y, 0.0, 60.0)), &cuts)];
    out.extend(fittings(cfg));
    out.extend(guard(cfg));
    out.extend(sea(cfg, rng));
    &union(&out) ^ &bx(-X, X, -Y, Y, 0.0, 70.0)
}

/// Block of ashlar with a deck of planks, on which boats land.
fn stage(cfg: &Cfg) -> Manifold {
    let [x1, y0, z] = STAGE;
    let x0 = 0.4 - X;
    let g = cfg.pick(0.35, 0.6);
    let block = bx(x0 + 0.5, x1 + 1.0, y0 + 0.5, CLIFF + 1.0, 0.0, z - 1.0);
    let planks = bx(x0, x1 + 0.6, y0, CLIFF + 1.0, z - 1.3, z);
    let gaps: Vec<Manifold> = (1..5).map(|i| x0 + (x1 - x0) * f64::from(i) / 5.0).map(|x| bx(x - g / 2.0, x + g / 2.0, y0 - 1.0, CLIFF - 0.4, z - 0.5, z + 1.0)).collect();
    let joints: Vec<Manifold> = (1..4).map(|i| x0 + (x1 - x0) * f64::from(i) / 4.0).map(|x| bx(x - g / 2.0, x + g / 2.0, y0 - 1.0, y0 + 0.85, 0.0, z - 1.3)).collect();
    union(&[diff(&block, &joints), diff(&planks, &gaps)])
}

/// Rings on the stage and the cliff, mooring posts, the chain along the open side of the ledge.
fn fittings(cfg: &Cfg) -> Vec<Manifold> {
    let s = cfg.seg(24);
    let [_, sy, sz] = STAGE;
    let r = cfg.pick(0.5, 0.65);
    let mut out = Vec::new();
    // rings that lie on the planks in their eyes, and one on the cliff over the stage
    for x in [-31.9, -27.2] {
        out.push(torus(1.7, r, 12, cfg.seg(40)).translate(x, sy + 2.6, sz + 0.3));
        out.push(cyl(x, sy + 0.9, sz - 0.2, 0.9, 1.4, s));
    }
    out.push(mooring_ring(cfg, v(-31.0, CLIFF + 0.2, 14.0), v(0.0, -1.0, 0.0)));
    // iron posts with a flat head; a rope is made fast to the left one
    for x in [-36.0, -22.4] {
        out.push(lathe(cfg, &[[0.0, -0.3], [1.5, -0.3], [1.5, 0.5], [0.95, 1.0], [0.95, 3.4], [1.6, 4.1], [1.6, 4.7], [0.0, 5.2]], x, sy + 1.9, sz, 32));
    }
    out.extend([1.4, 2.3].map(|h| torus(1.15, cfg.pick(0.45, 0.55), 12, s).translate(-36.0, sy + 1.9, sz + h)));
    out.push(coil(cfg, -34.4, -1.7, sz - 0.1, 2.2, 3));
    let [x, top] = tread(TREADS);
    let posts = [x + 1.4, 0.5 * (x + X), X - 1.4];
    for px in posts {
        out.push(lathe(cfg, &[[0.0, -0.3], [1.3, -0.3], [1.3, 0.5], [0.7, 1.0], [0.7, 7.2], [1.2, 7.8], [0.7, 9.0], [0.0, 9.2]], px, LEDGE + 1.7, top, 28));
    }
    for w in posts.windows(2) {
        let p = |q: f64, h: f64| v(w[0] + (w[1] - w[0]) * q, LEDGE + 1.7, top + h);
        out.push(iron_chain(cfg, &[p(0.0, 6.6), p(0.25, 5.2), p(0.5, 4.7), p(0.75, 5.2), p(1.0, 6.6)], v(0.0, -1.0, 0.0)));
    }
    // a hand rope along the cliff, through rings beside the treads; it leaves the niche open
    let line = [[-19.4, 20.0], [-9.6, 24.6], [4.8, 28.8], [11.6, 31.4]].map(|[x, z]| v(x, CLIFF - 0.5, z));
    for w in [[line[0], line[1]], [line[2], line[3]]] {
        let sag = w[0].lerp(w[1], 0.5) - v(0.0, 0.0, 1.0);
        out.push(chain(&[w[0], sag, w[1]], &[cfg.pick(0.55, 0.65)], 16));
        out.extend(w.map(|p| cyl_y(p[0], p[2], 1.0, p[1] - 0.8, CLIFF + 2.4, s)));
    }
    out
}

/// What the guard has left in the niche, and what goes on at the other end of the line.
fn guard(cfg: &Cfg) -> Vec<Manifold> {
    let [nx, nw, nh, ny] = NICHE;
    let [_, z] = tread(1);
    let thin = cfg.r_haft(0.45);
    let e = 0.5 * nw;
    // rod held by a stone at the edge of the niche, out over the stage, and the line straight down to the crab
    let (a, b) = (v(nx - 1.7, CLIFF - 0.2, z + 1.2), v(-26.6, -4.6, z + 20.0));
    let claws = v(b[0], b[1], STAGE[2] + 3.4);
    let mut out = vec![
        chain(&[a, a.lerp(b, 0.6), b], &[0.75, 0.6, 0.5], 16),
        hull(&[bx(a[0] - 1.5, a[0] + 1.6, -1.2, 1.5, z - 0.6, z + 1.0), bx(a[0] - 0.8, a[0] + 0.9, -0.7, 1.0, z + 1.8, z + 2.0)]),
        rod(b, claws, thin, 12),
        // spear against the jamb, helmet and mug on the bench, a lantern under the point of the arch
        spear(cfg, 19.0).rotate(-7.0, 0.0, 0.0).translate(nx - e + 0.4, CLIFF + 1.6, z - 0.1),
        sculpted(cfg, &kettle_hat(&ground(v(nx - 1.4, ny - 1.8, z + 4.6), 20.0))),
        cyl(nx + 3.4, ny - 1.8, z + 4.4, 0.8, 1.8, cfg.seg(20)),
        torus(0.8, cfg.pick(0.4, 0.5), 10, 20).rotate(90.0, 0.0, 0.0).translate(nx + 4.2, ny - 1.8, z + 5.3),
        lantern(cfg, nx, ny - 2.0, z + nh, 2.0),
    ];
    // the crab leans back and pulls, both claws on the line
    let k = crate::kits::place::Local::new(v(b[0] + 3.0, b[1] + 0.2, STAGE[2] - 0.1), rot(0.0, 0.0, -90.0), 1.0);
    out.push(sculpted(cfg, &crab(cfg, &k, [[0.55, -2.9, 2.4], [-0.55, -2.9, 3.5]])));
    out
}

/// Surf, weed and barnacles along the foot of the rock, and two low rocks in the water.
fn sea(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let line: Vec<[f64; 2]> = (0..=14).map(|i| [-19.0 + 4.0 * f64::from(i), -11.0 + 0.4 * (1.9 * f64::from(i)).sin()]).collect();
    // the front of the rock is rough: what grows on it is set a little into it
    let on = |u: f64, z: f64| (v(u, LEDGE + 0.9 + 0.03 * z, z), v(0.0, -1.0, 0.0));
    vec![
        foam(cfg, &line, 0.85, 33),
        foam(cfg, &[[-37.0, -9.4], [-32.0, -9.3], [-26.0, -9.5], [-20.0, -9.8]], 0.6, 34),
        splash(cfg, &|u, z| (v(u, LEDGE - 0.6, z), v(0.0, -1.0, 0.0)), 26.0, 6.0, 9.0),
        &weed(cfg, &on, [-16.0, 36.0], 1.8, rng) + &barnacles(cfg, &on, [-8.0, 34.0], 1.5, cfg.choose(26, 14), rng),
        sea_rock(cfg, &[(v(-17.6, -10.2, WATER - 0.4), v(2.4, 1.9, 2.4)), (v(35.4, -10.4, WATER - 0.4), v(2.2, 1.8, 3.0))], 35),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }
}

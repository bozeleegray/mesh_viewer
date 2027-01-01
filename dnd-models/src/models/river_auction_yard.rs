//! Auction Yard (#1529), 3x2: a fenced yard inland of the wharf where cargo is sold. On the right the auctioneer's platform, with a desk, a
//! gavel and a canopy that lifts off; tiered benches on the left and behind; lots with tags: bales, casks and jars. The lot under the hammer is a horned
//! beast in a cage, which has got hold of a bidding paddle and bids for itself. Three rats on the back bench keep up with it.
//! Four 25 mm bases stand on the floor when the two benches are taken out. Pieces: yard, bench_left, bench_back, canopy.
use crate::geom::{rot, v};
use crate::kits::folk::Local;
use crate::kits::river::*;
use crate::kits::sewer::rat;
use crate::kits::underdark::filled;
use crate::kits::village::{bx, cone, cyl, cyl_y, diff, hull, jar, rod, solid, sphere, union};
use crate::sdf::{Field, add, sub};
use crate::{Built, Cfg, Manifold, Result};

const LAND: f64 = 6.0;
/// Inner faces of the fence: x to either side, front and back.
const IN: [f64; 4] = [-36.2, 36.2, -22.9, 23.4];
/// Platform x0, x1, y0, y1, and its top.
const P: [f64; 4] = [15.4, 36.0, -22.7, -2.4];
const PZ: f64 = LAND + 7.0;
/// Head of the posts of the canopy: 32 mm above the platform.
const HEAD: f64 = PZ + 32.0;
/// Benches: x0, x1, y0, y1; two steps of 4.5 mm.
const LEFT: [f64; 4] = [-35.8, -26.8, -17.0, 6.0];
const BACK: [f64; 4] = [-18.0, 26.0, 14.2, 23.0];
/// Lots on the ground: x0, x1, y0, y1.
const LOTS: [[f64; 4]; 2] = [[-35.6, -22.95, 10.6, 23.0], [31.4, 36.0, 6.0, 23.0]];
const STEPS: [f64; 4] = [30.4, 36.0, -2.4, 4.2];

/// Paddle with a number, upright on its handle: 7 mm high, its face toward -Y.
fn paddle(cfg: &Cfg, marks: usize) -> Manifold {
    let (t, r) = (cfg.pick(0.4, 0.55), cfg.r_haft(0.5));
    let mut cuts = Vec::new();
    for k in 0..marks {
        let x = 0.8 * (k as f64 - (marks as f64 - 1.0) / 2.0);
        cuts.push(bx(x - 0.18, x + 0.18, -t - 1.0, -t + 0.2, 4.4, 6.0));
    }
    let face = diff(&cyl_y(0.0, 5.2, 1.8, -t, t, cfg.seg(32)), &cuts);
    union(&[face, rod(v(0.0, 0.0, 0.0), v(0.0, 0.0, 4.2), r, 12)])
}

/// Tag of a lot, on the front of what stands behind y = 0: its string, a hole and `n` strokes.
fn tag(cfg: &Cfg, n: usize) -> Manifold {
    let t = cfg.pick(0.7, 1.0);
    let mut cuts = vec![cyl_y(0.0, 2.7, cfg.pick(0.35, 0.45), -t - 1.0, -t + 0.35, 12)];
    for k in 0..n {
        let x = 0.65 * (k as f64 - (n as f64 - 1.0) / 2.0);
        cuts.push(bx(x - 0.16, x + 0.16, -t - 1.0, -t + 0.25, 0.4, 1.7));
    }
    let board = hull(&[bx(-1.3, 1.3, -t, 0.6, 0.0, 2.3), bx(-0.6, 0.6, -t, 0.6, 0.0, 3.4)]);
    diff(&board, &cuts)
}

/// Two steps along X, `l` long, 9 mm deep, the front at y = 0, on z = 0. The planks are marked by grooves on the seats and the risers.
fn bench(cfg: &Cfg, l: f64) -> Manifold {
    let body = union(&[bx(0.0, l, 0.0, 9.0, 0.0, 4.5), bx(0.0, l, 4.5, 9.0, 0.0, 9.0)]);
    let g = cfg.pick(0.18, 0.26);
    let mut cuts = Vec::new();
    for (y0, z) in [(0.0, 4.5), (4.5, 9.0)] {
        cuts.push(bx(-1.0, l + 1.0, y0 + 2.2 - g, y0 + 2.2 + g, z - 0.4, z + 1.0));
        cuts.push(bx(-1.0, l + 1.0, y0 - 1.0, y0 + 0.35, z - 1.5 - g, z - 1.5 + g));
        // posts between recessed boards on the riser
        let n = (l / 7.4).round() as usize;
        for k in 0..n {
            let (a, b) = (k as f64 * l / n as f64 + 0.7, (k + 1) as f64 * l / n as f64 - 0.7);
            cuts.push(bx(a, b, y0 - 1.0, y0 + 0.4, z - 4.6, z - 1.9));
        }
    }
    // the back is boarded too
    for z in [2.2, 4.5, 6.8] {
        cuts.push(bx(-1.0, l + 1.0, 8.65, 10.0, z - g, z + g));
    }
    diff(&body, &cuts)
}

/// Platform with its boarded front, desk, posts and the frame that carries the canopy.
fn platform(cfg: &Cfg) -> Manifold {
    let [x0, x1, y0, y1] = P;
    let g = cfg.pick(0.18, 0.26);
    let mut cuts = Vec::new();
    // boards of the floor along X; upright boards round the sides
    let mut y = y0 + 2.9;
    while y < y1 - 1.0 {
        cuts.push(bx(x0 - 1.0, x1 + 1.0, y - g, y + g, PZ - 0.4, PZ + 1.0));
        y += 2.9;
    }
    let mut x = x0 + 2.7;
    while x < x1 - 1.0 {
        for (a, b) in [(y0 - 1.0, y0 + 0.4), (y1 - 0.4, y1 + 1.0)] {
            cuts.push(bx(x - g, x + g, a, b, LAND - 1.0, PZ - 1.4));
        }
        x += 2.7;
    }
    let mut y = y0 + 2.9;
    while y < y1 - 1.0 {
        cuts.push(bx(x0 - 1.0, x0 + 0.4, y - g, y + g, LAND - 1.0, PZ - 1.4));
        y += 2.9;
    }
    let mut parts = vec![diff(&bx(x0, x1, y0, y1, LAND - 1.0, PZ), &cuts)];
    // posts with knees below the frame
    let p = 1.1;
    let b = cfg.pick(0.7, 0.8);
    let (px, py) = ([x0 + p + 0.3, x1 - p - 0.3], [y0 + p + 0.3, y1 - p - 0.3]);
    for (i, &x) in px.iter().enumerate() {
        for (k, &y) in py.iter().enumerate() {
            parts.push(bx(x - p, x + p, y - p, y + p, PZ - 0.5, HEAD));
            let (ux, uy) = (1.0 - 2.0 * i as f64, 1.0 - 2.0 * k as f64);
            for (dx, dy) in [(ux, 0.0), (0.0, uy)] {
                let at = |d: f64, z: f64| bx(x + dx * d - b, x + dx * d + b, y + dy * d - b, y + dy * d + b, z, z + 0.5);
                parts.push(hull(&[at(0.3, HEAD - 8.4), at(0.3, HEAD - 6.8), at(4.4, HEAD - 3.0), at(5.6, HEAD - 3.0)]));
            }
        }
    }
    let ring = |a: f64, z0: f64, z1: f64| bx(px[0] - a, px[1] + a, py[0] - a, py[1] + a, z0, z1);
    parts.push(&ring(p, HEAD - 2.8, HEAD) - &ring(-p, HEAD - 5.0, HEAD + 2.0));
    // the sign of the house hangs on the frame, toward the front
    parts.push(trade_sign(cfg, 11.0, 6.4, Emblem::Scales).translate((x0 + x1) / 2.0, py[0] - p + 0.3, HEAD - 6.6));
    // desk with a gavel and the list of the lots; it faces the floor
    let (dx, dy) = (x0 + 4.4, y1 - 5.6);
    parts.push(bx(dx - 1.6, dx + 1.6, dy - 2.4, dy + 2.4, PZ - 0.3, PZ + 9.0));
    parts.push(hull(&[bx(dx - 2.2, dx + 2.2, dy - 3.0, dy + 3.0, PZ + 9.0, PZ + 9.8), bx(dx - 1.6, dx + 1.6, dy - 2.4, dy + 2.4, PZ + 8.4, PZ + 8.6)]));
    parts.push(bx(dx - 1.5, dx + 1.4, dy - 2.4, dy - 0.2, PZ + 9.7, PZ + 9.8 + cfg.pick(0.4, 0.5)));
    parts.push(cyl(dx, dy + 1.4, PZ + 9.7, 1.2, 0.7, cfg.seg(24)));
    parts.push(rod(v(dx - 0.9, dy + 1.4, PZ + 11.0), v(dx + 0.9, dy + 1.4, PZ + 11.0), 0.85, cfg.seg(24)));
    parts.push(rod(v(dx, dy + 1.4, PZ + 11.0), v(dx + 0.4, dy - 1.6, PZ + 10.7), cfg.r_haft(0.5), 12));
    union(&parts)
}

/// The beast in its cage, on the origin: 9 x 8 mm, 14 mm high. A horned head looks out between the bars, a paw holds the paddle.
fn caged_beast(cfg: &Cfg) -> Manifold {
    let (hx, hy, top) = (4.6, 4.2, 14.0);
    let r = cfg.pick(0.5, 0.6);
    let mut parts = vec![bx(-hx, hx, -hy, hy, -0.2, 1.3), bx(-hx, hx, -hy, hy, top - 1.4, top)];
    let q = 0.7;
    for x in [-1.0, -1.0 / 3.0, 1.0 / 3.0, 1.0] {
        for y in [-1.0, 1.0] {
            parts.push(cyl(x * (hx - q), y * (hy - q), 1.0, r, top - 2.0, 16));
        }
    }
    for x in [-1.0, 1.0] {
        parts.extend([-1.0 / 3.0, 1.0 / 3.0].map(|y| cyl(x * (hx - q), y * (hy - q), 1.0, r, top - 2.0, 16)));
    }
    parts.push(tag(cfg, 3).translate(2.2, -hy, top - 3.2));
    let k = Local(v(0.0, 0.3, 1.2), rot(0.0, 0.0, 0.0), 1.0);
    let mut o = vec![
        // it fills the cage to its lid
        add(k.ell([0.0, 0.6, 4.6], [3.3, 2.9, 4.6]), 0.0),
        add(k.ell([0.0, -1.5, 7.6], [2.4, 2.1, 2.1]), 0.5),
        add(k.ell([0.0, -4.0, 6.9], [0.95, 1.5, 0.85]), 0.4), // snout between the middle bars
        add(k.sphere([0.0, -5.35, 7.3], cfg.pick(0.5, 0.6)), 0.05),
        sub(k.vine(&[[-0.6, -5.0, 6.55], [0.0, -5.5, 6.4], [0.6, -5.0, 6.55]], &[cfg.pick(0.14, 0.2); 3]), 0.03),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.sphere([0.95 * s, -3.1, 8.5], cfg.pick(0.55, 0.62)), 0.05));
        o.push(add(k.vine(&[[1.6 * s, -1.4, 9.0], [2.7 * s, -1.8, 9.8], [2.9 * s, -2.4, 11.0]], &[0.75, 0.62, cfg.pick(0.4, 0.5)]), 0.2));
        o.push(add(k.ell([1.9 * s, -2.6, 0.7], [1.0, 1.4, 0.8]), 0.3));
    }
    // the arm through the bars
    o.push(add(k.vine(&[[-2.2, -1.2, 5.4], [-2.6, -4.0, 4.6], [-2.5, -5.6, 5.2]], &[1.0, 0.8, 0.75]), 0.4));
    o.push(add(k.sphere([-2.5, -5.8, 5.4], 1.05), 0.2));
    parts.push(solid(Field::from_ops(&o, cfg.vox(0.12), 0.6)));
    parts.push(paddle(cfg, 2).translate(-2.5, -5.5, 6.0));
    union(&parts)
}

/// Fence round the yard, open in front of the floor, with two gateposts there and a pennant on one of them.
fn fence(cfg: &Cfg) -> Manifold {
    let [x0, x1, y0, y1] = IN;
    let (e, z, h) = (0.8, LAND - 0.2, 11.0);
    let (a, b) = ([x0 - e, y0 - e], [x1 + e, y1 + e]);
    let gate = [-31.0, 12.4];
    let mut parts = vec![
        railing(cfg, a, [gate[0], a[1]], z, h),
        railing(cfg, [gate[1], a[1]], [b[0], a[1]], z, h),
        railing(cfg, [b[0], a[1]], b, z, h),
        railing(cfg, [a[0], b[1]], b, z, h),
        railing(cfg, a, [a[0], b[1]], z, h),
    ];
    for x in gate {
        parts.push(bx(x - 1.1, x + 1.1, a[1] - 1.1, a[1] + 1.1, z, z + 15.0));
        parts.push(hull(&[bx(x - 1.4, x + 1.4, a[1] - 1.4, a[1] + 1.4, z + 14.6, z + 15.4), cone(x, a[1], z + 15.4, 1.2, 0.5, 1.2, 16)]));
    }
    parts.push(pennant(cfg, 13.0).translate(gate[0], a[1], z + 16.0));
    union(&parts)
}

/// Lots on the ground, each with its tag.
fn lots(cfg: &Cfg) -> Manifold {
    let z = LAND - 0.3;
    let [[ax, _, ay, _], [bx0, _, by, _]] = LOTS;
    union(&[
        // bales, two and one
        bale(cfg, 6.0, 5.4, 4.4).translate(ax + 3.1, ay + 9.4, z),
        bale(cfg, 6.0, 5.4, 4.4).translate(ax + 9.4, ay + 9.4, z),
        bale(cfg, 5.8, 5.0, 4.0).translate(ax + 6.2, ay + 9.2, z + 4.3),
        tag(cfg, 1).translate(ax + 6.2, ay + 9.2 - 2.5, z + 4.9),
        tapped_cask(cfg, 2.6, 5.0).translate(ax + 2.9, ay + 4.0, z),
        jar(cfg, ax + 7.7, ay + 3.4, z, 1.7, 5.8, false),
        jar(cfg, ax + 10.9, ay + 3.2, z, 1.6, 5.2, false),
        tag(cfg, 2).translate(ax + 7.7, ay + 3.4 - 1.4, z + 1.4),
        // beside the steps
        bale(cfg, 7.0, 4.2, 4.2).rotate(0.0, 0.0, 90.0).translate(bx0 + 2.4, by + 3.8, z),
        jar(cfg, bx0 + 2.4, by + 10.0, z, 1.8, 5.6, false),
        jar(cfg, bx0 + 2.4, by + 14.6, z, 1.9, 6.2, false),
        tag(cfg, 4).rotate(0.0, 0.0, -90.0).translate(bx0 + 0.3, by + 3.8, z + 0.6),
    ])
}

/// Steps up to the platform from behind.
fn steps() -> Manifold {
    let [x0, x1, y0, _] = STEPS;
    let rise = (PZ - LAND) / 4.0;
    union(&[1.0, 2.0, 3.0].map(|k| bx(x0, x1, y0 - 0.2, y0 + 2.2 * (4.0 - k), LAND - 1.0, LAND + k * rise)))
}

/// Pyramid of striped cloth with a scalloped hem and a ball on top; a lip fits into the frame on the posts.
fn canopy(cfg: &Cfg) -> Manifold {
    let [x0, x1, y0, y1] = P;
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let (hx, hy) = ((x1 - x0) / 2.0 + 1.2, (y1 - y0) / 2.0 + 1.2);
    let slope = |up: f64| {
        hull(&[
            bx(-hx - up, hx + up, -hy - up, hy + up, 0.0, 1.0 + up),
            bx(-1.0 - up, 1.0 + up, -0.6 - up, 0.6 + up, 9.0 + up, 9.4 + up),
        ])
    };
    let mut parts = vec![slope(0.0)];
    // every second stripe of the cloth lies a little higher
    let raised = &slope(cfg.pick(0.3, 0.45)) - &bx(-60.0, 60.0, -60.0, 60.0, -5.0, 0.0);
    let w = 2.0 * hx / 7.0;
    parts.extend([-3.0, -1.0, 1.0, 3.0].map(|k| &raised ^ &bx((k - 0.5) * w, (k + 0.5) * w, -60.0, 60.0, 0.0, 30.0)));
    // hem: half rounds on the edge, which rise from it so that the underside stays flat
    for s in [-1.0, 1.0] {
        for k in 0..7 {
            let x = (k as f64 - 3.0) * w;
            parts.push(&cyl_y(x, 0.0, 0.5 * w - 0.15, s * hy - 0.5, s * hy + 0.5, cfg.seg(24)) ^ &bx(-60.0, 60.0, -60.0, 60.0, 0.0, 9.0));
        }
    }
    parts.push(cyl(0.0, 0.0, 9.0, 0.7, 1.6, 16));
    parts.push(sphere(1.2, cfg.seg(24)).translate(0.0, 0.0, 11.2));
    // the frame is 2.2 mm wide and begins 0.3 mm inside the edge of the platform
    let gap = cfg.pick(0.3, 0.35);
    let (lx, ly) = ((x1 - x0) / 2.0 - 2.5 - gap, (y1 - y0) / 2.0 - 2.5 - gap);
    let lip = |a: f64| bx(-lx + a, lx - a, -ly + a, ly - a, -2.0, 0.5);
    parts.push(&lip(0.0) - &lip(1.6).translate(0.0, 0.0, -0.4));
    union(&parts).translate(cx, cy, HEAD)
}

/// Rats on the back bench that bid against the beast: x and the height of their step over the lower one (as deep as it is high).
const BIDDERS: [[f64; 2]; 3] = [[-9.0, 0.0], [3.4, 4.5], [14.0, 0.0]];

/// Rat along its step, half turned to the platform, with its paddle at its shoulder; the bench stands at the height z.
fn bidder(cfg: &Cfg, [x, up]: [f64; 2], z: f64) -> Manifold {
    let (y, zs) = (BACK[2] + 1.75 + up, z + 4.5 + up);
    union(&[rat(cfg, x, y, zs, -25.0, 0.85), paddle(cfg, 3).translate(x + 1.6, y + 0.65, zs - 0.2)])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let yard = union(&[
        // inland: earth to all four edges, no water
        bank(cfg, [-37.9, 37.9, -25.2, 25.2], LAND, 0.3, 1529),
        // trodden flat where bases and benches stand
        bx(IN[0], IN[1], IN[2], IN[3], 0.0, LAND),
        fence(cfg),
        platform(cfg),
        steps(),
        caged_beast(cfg).translate(28.2, -10.0, PZ),
        lots(cfg),
    ]);
    let z = LAND + 0.05;
    let left = union(&[bench(cfg, LEFT[3] - LEFT[2]).rotate(0.0, 0.0, 90.0).translate(LEFT[0] + 9.0, LEFT[2], z), paddle(cfg, 1).rotate(0.0, 0.0, 90.0).translate(LEFT[0] + 7.0, 2.0, z + 4.3)]);
    let mut seats = vec![bench(cfg, BACK[1] - BACK[0]).translate(BACK[0], BACK[2] - 0.2, z)];
    seats.extend(BIDDERS.map(|b| bidder(cfg, b, z)));
    filled(vec![("yard", yard), ("bench_left", left), ("bench_back", union(&seats)), ("canopy", canopy(cfg))])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }

    /// The bidding rats lie on their steps: neither in the riser behind them nor over the edge, and clear of the fence.
    #[test]
    fn bidders_fit_their_steps() {
        for cfg in [Cfg::default(), Cfg { fdm: true, ..Cfg::default() }] {
            for b in BIDDERS {
                let front = BACK[2] - 0.2 + b[1];
                let [x0, y0, _, x1, y1, _] = crate::kits::village::bounds(&bidder(&cfg, b, LAND));
                assert!(y0 > front && y1 < front + 4.5, "{b:?}: y {y0} to {y1} on the step from {front}");
                assert!(x0 > BACK[0] && x1 < BACK[1], "{b:?}: x {x0} to {x1}");
            }
        }
    }

    /// Four 25 mm bases stand side by side on the floor without the benches, clear of the fence, the platform, the steps and the lots.
    #[test]
    fn four_bases_fit() {
        let bases = [[-23.7, -10.4], [2.9, -10.4], [-10.4, 10.9], [17.0, 10.9]];
        for (i, a) in bases.iter().enumerate() {
            assert!(a[0] - 12.5 >= IN[0] && a[0] + 12.5 <= IN[1] && a[1] - 12.5 >= IN[2] && a[1] + 12.5 <= IN[3], "{a:?} and the fence");
            for b in &bases[i + 1..] {
                assert!((a[0] - b[0]).hypot(a[1] - b[1]) >= 25.0, "{a:?} and {b:?}");
            }
            for r in [P, STEPS, LOTS[0], LOTS[1]] {
                let (x, y) = (a[0].clamp(r[0], r[1]), a[1].clamp(r[2], r[3]));
                assert!((a[0] - x).hypot(a[1] - y) >= 12.5, "{a:?} and {r:?}");
            }
        }
    }
}

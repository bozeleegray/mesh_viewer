//! Forest Treetop Village (#314): Herb Greenhouse (#326, `forest_greenhouse`, 2x2).
//!
//! A living-wood glasshouse for a forest gardener. A moss plate carries four bark-textured corner trunks
//! on buttress roots, tied together by crooked sill and top-rail branches and a flat top ring beam. The
//! left, right and back walls are lattices of crooked diagonal branches crossing at lashed binding knots,
//! with leaf sprigs at some knots and a vine climbing each side wall; the front wall is the same lattice
//! broken by a door framed with two jamb branches under an arched lintel branch. Inside, a stepping-stone
//! aisle runs between two raised plank planter beds (grooved planks, corner posts, soil with crumbs)
//! planted with herb clumps, seedlings and bushy herbs. Two small baskets of trailing foliage hang from
//! brackets on the front corner trunks; a watering can and three toadstools stand by the door. The
//! removable roof frame is a gable of crooked living branches (ridge pole, paired rafters, purlins, gable
//! braces) with a leaf cover and vines along the ridge, a seat ring with a locating lip that drops inside
//! the top ring beam, and three hanging baskets of trailing plants swinging from the ridge.
//!
//! Two printed pieces: base (plate, walls, beds and plants) and roof (lift off to reach the beds). Branch
//! and bark forms follow forest_small.py, leaves and moss follow forest_moonwell.py. Units mm, Z up,
//! front = -Y.
use crate::geom::{linspace, v, V3};
use crate::kits::forest::{glade_plate, rock, toadstool};
use crate::kits::village::{arange, at, bx, chain, cyl, diff, pick_distinct, rod, sphere, union, CLEAR, G};
use crate::kits::village_organic::{bark_trunk, buttress_roots, leaf, leaf_spray};
use crate::kits::village_walls::lip_frame;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// moss plate height (top surface)
const PH: f64 = 2.0;
/// frame top / eave
const ZE: f64 = 34.0;
/// corner trunk centers
const TX: f64 = 21.0;
/// corner trunk centers
const TY: f64 = 20.0;
/// lattice branch radius
const BR: f64 = 0.95;
const W: f64 = 44.0;
const DP: f64 = 42.0;
/// 45-degree rafters (spec RIDGE = ZE + 18 adjusted)
const RIDGE: f64 = 55.7;
/// rafter foot height at the seat ring
const ZS: f64 = 35.7;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(326);
    let base_ = base(cfg, &mut rng);
    let roof_ = roof(cfg, &mut rng);
    Ok(Built { pieces: vec![("base", base_), ("roof", roof_)], info: Vec::new() })
}

/// Gently crooked branch from a to b: a chain through 5 points, the 3 interior ones jittered.
fn branch(cfg: &Cfg, a: [f64; 3], b: [f64; 3], r: f64, rng: &mut Rng, wobble: f64) -> Manifold {
    let (a, b) = (V3(a), V3(b));
    let mut pts = linspace(0.0, 1.0, 5).map(|t| a + (b - a) * t).collect::<Vec<_>>();
    for p in &mut pts[1..4] {
        *p = *p + V3([rng.uniform(-wobble, wobble), rng.uniform(-wobble, wobble), rng.uniform(-wobble, wobble)]);
    }
    chain(&pts, &[r], cfg.seg(12))
}

fn greenhouse_ring(x: f64, y: f64, x_in: f64, y_in: f64, z0: f64, z1: f64) -> Manifold {
    &bx(-x, x, -y, y, z0, z1) - &bx(-x_in, x_in, -y_in, y_in, z0 - 1.0, z1 + 1.0)
}

/// Diagonal members of one wall in wall coordinates (s along the wall, z). Returns (segments, knots):
/// segments [((s0, z0), (s1, z1))], knots [(s, z)]. door = half-width of an open door, or 0.
fn wall_lattice(l: f64, zb: f64, zt: f64, door: f64) -> (Vec<[[f64; 2]; 2]>, Vec<[f64; 2]>) {
    let h = zt - zb;
    let mut fam: Vec<Vec<(f64, [f64; 2], [f64; 2])>> = Vec::new();
    for sgn in [1.0, -1.0] {
        let mut lst: Vec<(f64, [f64; 2], [f64; 2])> = Vec::new();
        // +45: z = zb + (s - c); -45: z = zb + (c - s)
        for c in if sgn == 1.0 { arange(-l - h, l + 1e-06, 7.0) } else { arange(-l, l + h + 1e-06, 7.0) } {
            if sgn == 1.0 {
                let (s0, s1) = (c.max(-l), l.min(c + h));
                if s1 - s0 < 1.0 {
                    continue;
                }
                lst.push((c, [s0, zb + (s0 - c)], [s1, zb + (s1 - c)]));
            } else {
                let cc = c;
                let (s0, s1) = ((cc - h).max(-l), l.min(cc));
                if s1 - s0 < 1.0 {
                    continue;
                }
                lst.push((cc, [s0, zb + (cc - s0)], [s1, zb + (cc - s1)]));
            }
        }
        fam.push(lst);
    }
    let mut segs: Vec<[[f64; 2]; 2]> = Vec::new();
    for (_, lst) in [1.0, -1.0].into_iter().zip(fam.iter()) {
        for (_, p, q) in lst.iter().copied() {
            if door == 0.0 {
                segs.push([p, q]);
                continue;
            }
            // clip to |s| >= door
            let [[s0, z0], [s1, z1]] = [p, q];
            for [lo, hi] in [[s0, s1.min(-door)], [s0.max(door), s1]] {
                if hi - lo >= 1.0 {
                    let zl = z0 + (z1 - z0) * (lo - s0) / (s1 - s0);
                    let zh = z0 + (z1 - z0) * (hi - s0) / (s1 - s0);
                    segs.push([[lo, zl], [hi, zh]]);
                }
            }
        }
    }
    // knots at crossings of a +45 and a -45 line
    let mut knots: Vec<[f64; 2]> = Vec::new();
    for (c1, _, _) in fam[0].iter().copied() {
        for (c2, _, _) in fam[1].iter().copied() {
            let s = (c1 + c2) / 2.0;
            let z = zb + (c2 - c1) / 2.0;
            if s.abs() > l - 0.5 || z < zb + 0.5 || z > zt - 0.5 {
                continue;
            }
            if door > 0.0 && s.abs() < door + 0.8 {
                continue;
            }
            knots.push([s, z]);
        }
    }
    (segs, knots)
}

fn walls(cfg: &Cfg, rng: &mut Rng) -> (Vec<Manifold>, Vec<([f64; 3], f64)>) {
    let (zb, zt) = (PH + 1.2, ZE - 1.2);
    let (mut parts, mut knots3d) = (Vec::new(), Vec::new());
    // (name, fixed coordinate axis, fixed value, half length, outward yaw, door)
    let walls = vec![
        ("left", "x", -TX, TY, 180.0, 0.0),
        ("right", "x", TX, TY, 0.0, 0.0),
        ("back", "y", TY, TX, 90.0, 0.0),
        ("front", "y", -TY, TX, 270.0, 6.5),
    ];
    for (_, ax, v_, l, yaw, door) in walls.iter().copied() {
        let (segs, knots) = wall_lattice(l, zb, zt, door);
        let p = |s: f64, z: f64| -> [f64; 3] {
            if ax == "x" {
                [v_, s, z]
            } else {
                [s, v_, z]
            }
        };
        for [p_, q] in segs.iter().copied() {
            parts.push(branch(cfg, p(p_[0], p_[1]), p(q[0], q[1]), BR, rng, 0.35));
        }
        for [s, z] in knots.iter().copied() {
            parts.push(at(&sphere(BR * 1.4, cfg.seg(16)), V3(p(s, z))));
            knots3d.push((p(s, z), yaw));
        }
    }
    // door jambs and arched lintel
    for sx in [-1.0, 1.0] {
        parts.push(branch(cfg, [sx * 6.5, -TY, PH], [sx * 6.5, -TY, zt], BR * 1.4, rng, 0.35));
    }
    let mut arch: Vec<V3> = Vec::new();
    for th in linspace(PI, 0.0, 9) {
        arch.push(v(6.5 * th.cos(), -TY, PH + 26.0 + 4.5 * th.sin()));
    }
    parts.push(chain(&arch, &[BR * 1.3], cfg.seg(12)));
    (parts, knots3d)
}

/// One climbing vine per side wall, winding up across the lattice, leaves every second point.
fn vines(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut out: Vec<Manifold> = Vec::new();
    let vr = cfg.r_haft(0.45);
    let (zb, zt) = (PH + 1.2, ZE - 1.2);
    for [sx, yaw] in [[-1.0, 180.0], [1.0, 0.0]] {
        let mut pts: Vec<V3> = Vec::new();
        for k in 0..14 {
            let f = k as f64 / 13.0;
            let s = 15.0 * (k as f64 * 0.95 + (if sx < 0.0 { 0.0 } else { 2.0 })).sin();
            pts.push(v(sx * (TX + 0.5), s, zb + 1.0 + f * (zt - zb - 2.0)));
        }
        out.push(chain(&pts, &[vr], cfg.seg(12)));
        for k in (0..14).step_by(2) {
            out.push(leaf(cfg, pts[k as usize], yaw + rng.uniform(-60.0, 60.0), 30.0, 1.5));
        }
    }
    out
}

fn bed(cfg: &Cfg, x0: f64, x1: f64, rng: &mut Rng) -> Manifold {
    let (y0, y1) = (-17.0, 17.6);
    let wt = cfg.pick(1.6, 1.6);
    let zr = PH + 7.0;
    let shell = &bx(x0, x1, y0, y1, PH - 0.1, zr) - &bx(x0 + wt, x1 - wt, y0 + wt, y1 - wt, PH + 1.0, zr + 1.0);
    let mut grooves: Vec<Manifold> = Vec::new();
    for z in arange(PH + 0.6, zr - 0.2, 2.3) {
        grooves.push(
            &bx(x0 - 1.0, x1 + 1.0, y0 - 1.0, y1 + 1.0, z, z + 0.3)
                - &bx(x0 + 0.3, x1 - 0.3, y0 + 0.3, y1 - 0.3, z - 1.0, z + 1.3),
        );
    }
    let shell = diff(&shell, &grooves);
    let posts = {
        let mut list = Vec::new();
        for [px, sx] in [[x0, 1.0], [x1, -1.0]] {
            for [py, sy] in [[y0, 1.0], [y1, -1.0]] {
                list.push(bx(
                    px.min(px + 1.8 * sx),
                    px.max(px + 1.8 * sx),
                    py.min(py + 1.8 * sy),
                    py.max(py + 1.8 * sy),
                    PH - 0.1,
                    zr + 0.8,
                ));
            }
        }
        list
    };
    let zs = PH + 6.0;
    let soil = bx(x0 + wt - 0.2, x1 - wt + 0.2, y0 + wt - 0.2, y1 - wt + 0.2, PH + 0.5, zs);
    let mut crumbs: Vec<Manifold> = Vec::new();
    for _ in 0..40 {
        let cx = rng.uniform(x0 + wt + 0.8, x1 - wt - 0.8);
        let cy = rng.uniform(y0 + wt + 0.8, y1 - wt - 0.8);
        crumbs.push(sphere(0.7, cfg.seg(12)).scale(1.0, 1.0, 0.5).translate(cx, cy, zs - 0.05));
    }
    let mut parts = [vec![shell, soil], posts, crumbs].concat();
    let cols = if x0 < 0.0 { [x0 + 3.3, x0 + 9.8] } else { [x0 + 3.3, x0 + 9.8] };
    let sr = cfg.r_haft(0.4);
    for (i, y) in [-13.0, -5.0, 3.0, 11.0].into_iter().enumerate() {
        for (j, x) in cols.into_iter().enumerate() {
            let kind = (i + j) % 3;
            // herb clump
            if kind == 0 {
                for _ in 0..5 {
                    let r = rng.uniform(1.0, 1.4);
                    let d_ = rng.uniform(0.0, 2.0);
                    let a = rng.uniform(0.0, 2.0 * PI);
                    parts.push(sphere(r, cfg.seg(16)).translate(x + d_ * a.cos(), y + d_ * a.sin(), zs + rng.uniform(0.3, 0.9)));
                }
                for _ in 0..4 {
                    let a = rng.uniform(0.0, 360.0);
                    parts.push(leaf(
                        cfg,
                        v(x + 0.8 * a.to_radians().cos(), y + 0.8 * a.to_radians().sin(), zs + 1.6),
                        a,
                        35.0,
                        1.5,
                    ));
                }
            } else {
                // seedling
                if kind == 1 {
                    let top = [x, y, zs + 5.0];
                    parts.push(rod(v(x, y, zs - 0.4), V3(top), sr, cfg.seg(24)));
                    for k in 0..3 {
                        parts.push(leaf(cfg, V3(top), 120.0 * k as f64 + rng.uniform(0.0, 60.0), 35.0, 1.7));
                    }
                } else {
                    // bushy plant
                    for k in 0..3 {
                        let a = (120.0 * k as f64 + rng.uniform(0.0, 40.0)).to_radians();
                        let h = rng.uniform(6.0, 8.0);
                        let tip = [
                            x + h * 15.0_f64.to_radians().sin() * a.cos(),
                            y + h * 15.0_f64.to_radians().sin() * a.sin(),
                            zs + h * 15.0_f64.to_radians().cos(),
                        ];
                        parts.push(rod(v(x, y, zs - 0.4), V3(tip), sr, cfg.seg(24)));
                        parts.push(leaf_spray(cfg, V3(tip), a.to_degrees(), rng, 4, 1.6));
                    }
                }
            }
        }
    }
    union(&parts)
}

/// Hanging basket centerd at (x, y, zc) (rim top zc + 0.5): hemisphere bowl radius R hollow from
/// the top, a rim ring, foliage spheres and three trailing strands each ending in a leaf. The cord
/// (separate) ends at zc - 0.4 on the axis, in the foliage.
fn basket(cfg: &Cfg, x: f64, y: f64, zc: f64, r: f64, fall: f64, rng: &mut Rng, angles: [f64; 3]) -> Manifold {
    let wall = cfg.pick(0.8, 1.2);
    let ri = r - wall;
    let sg = cfg.seg(32);
    let bowl = &sphere(r, sg) ^ &bx(-r - 1.0, r + 1.0, -r - 1.0, r + 1.0, -r - 1.0, 0.0);
    let bowl = &bowl - &sphere(ri, sg);
    let rim = &cyl(0.0, 0.0, -0.1, r + 0.1, 0.6, sg) - &cyl(0.0, 0.0, -1.0, ri, 3.0, sg);
    let mut parts = vec![bowl, rim];
    for k in 0..3 {
        let a = 2.0 * PI * k as f64 / 3.0 + 0.5;
        parts.push(sphere(1.0, cfg.seg(16)).translate(0.8 * a.cos(), 0.8 * a.sin(), -0.9));
    }
    parts.push(sphere(1.0, cfg.seg(16)).translate(0.0, 0.0, -0.3));
    let sr = cfg.r_haft(0.4);
    for a in angles {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        let rr = r - 0.3;
        let pts = vec![
            v(rr * c, rr * s, 0.0),
            v((rr + 0.35) * c, (rr + 0.35) * s, -fall * 0.33),
            v((rr + 0.5) * c, (rr + 0.5) * s, -fall * 0.66),
            v((rr + 0.4) * c, (rr + 0.4) * s, -fall),
        ];
        parts.push(chain(&pts, &[sr], cfg.seg(12)));
        parts.push(leaf(cfg, pts[pts.len() - 1], a + rng.uniform(-40.0, 40.0), 35.0, 1.4));
    }
    union(&parts).translate(x, y, zc)
}

fn watering_can(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let body = cyl(x, y, PH - 0.1, 2.0, 3.3, cfg.seg(32));
    let r = cfg.r_haft(0.45);
    let spout = rod(
        v(x - 1.5, y, PH + 1.2),
        v(x - 1.5 - 3.0 / 2.0_f64.sqrt() * 1.0 - 1.4, y, PH + 1.2 + 3.0 / 2.0_f64.sqrt() * 1.0 + 1.4),
        r,
        cfg.seg(24),
    );
    let pts = linspace(PI, 0.0, 7).map(|th| v(x, y + 1.9 * th.cos(), PH + 2.8 + 2.6 * th.sin())).collect::<Vec<_>>();
    union(&[body, spout, chain(&pts, &[cfg.r_haft(0.4)], cfg.seg(12))])
}

fn base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut keep = [
        {
            let mut list = Vec::new();
            for sx in [-1.0, 1.0] {
                for sy in [-1.0, 1.0] {
                    list.push([sx * 11.0, sy * 10.5, 12.0]);
                }
            }
            list
        },
        vec![[0.0, 0.0, 12.0]],
    ]
    .concat();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            keep.push([sx * TX, sy * TY, 6.5]);
        }
    }
    keep.extend([[0.0, -24.0, 3.6], [-3.0, -22.5, 3.2], [20.0, -23.0, 3.0], [18.3, -22.5, 2.5], [21.2, -24.4, 2.0]]);
    let mut parts = vec![glade_plate(cfg, rng, &keep)];
    // corner trunks and roots
    let r_of = |z: f64| -> f64 { 2.6 - 0.5 * (z - PH) / (ZE - PH) };
    for sx in [-1.0_f64, 1.0] {
        for sy in [-1.0_f64, 1.0] {
            parts.push(bark_trunk(cfg, sx * TX, sy * TY, PH - 0.3, ZE, &r_of, rng, 8, None));
            let base_a = sy.atan2(sx).to_degrees();
            parts.push(buttress_roots(cfg, sx * TX, sy * TY, 2.6, &[base_a - 40.0, base_a, base_a + 40.0], rng, 5.0, 3.5, 2.0));
        }
    }
    // sills, top rails, top ring beam
    let rr = BR * 1.3;
    for z in [PH + 1.2, ZE - 1.2] {
        // top rails stay low so the roof seat clears them
        let w = if z < PH + 5.0 { 0.35 } else { 0.12 };
        parts.push(branch(cfg, [-TX, TY, z], [TX, TY, z], rr, rng, w));
        parts.push(branch(cfg, [-TX, -TY, z], [-TX, TY, z], rr, rng, w));
        parts.push(branch(cfg, [TX, -TY, z], [TX, TY, z], rr, rng, w));
        // front sill stops at the door opening
        if z < PH + 5.0 {
            parts.push(branch(cfg, [-TX, -TY, z], [-6.5, -TY, z], rr, rng, 0.35));
            parts.push(branch(cfg, [6.5, -TY, z], [TX, -TY, z], rr, rng, 0.35));
        } else {
            parts.push(branch(cfg, [-TX, -TY, z], [TX, -TY, z], rr, rng, w));
        }
    }
    parts.push(greenhouse_ring(W / 2.0, DP / 2.0, 19.6, 18.6, ZE - 2.4, ZE));
    let (walls_, knots) = walls(cfg, rng);
    parts.extend(walls_);
    parts.extend(vines(cfg, rng));
    // leaf sprigs at 24 random knots, on the outside of the wall plane
    // keep sprigs below the roof seat
    let knots = knots.iter().copied().filter(|&k| k.0[2] < ZE - 4.0).map(|k| k).collect::<Vec<_>>();
    for i in pick_distinct(rng, knots.len(), 24) {
        let ([px, py, pz], yaw) = knots[i];
        let o = v(yaw.to_radians().cos(), yaw.to_radians().sin(), 0.0) * 0.6;
        parts.push(leaf_spray(cfg, v(px + o[0], py + o[1], pz), yaw, rng, 3, 1.6));
    }
    // aisle
    for (_, y) in linspace(-24.0, 14.0, 5).enumerate() {
        parts.push({
            let yaw_a = rng.uniform(-20.0, 20.0);
            rock(cfg, 0.0, y, PH - 0.3, 3.0, 2.2, 0.9 + 0.3, rng, yaw_a)
        });
    }
    parts.extend([bed(cfg, -19.6, -6.5, rng), bed(cfg, 6.5, 19.6, rng)]);
    // hanging planters on the front corner trunks
    let (l, r) = (3.0, 2.0);
    for sx in [-1.0, 1.0] {
        let za = PH + 24.0;
        let ye = -TY - l;
        let ra = cfg.r_haft(0.6);
        parts.push(rod(v(sx * TX, -TY, za), v(sx * TX, ye, za), ra, cfg.seg(24)));
        parts.push(rod(v(sx * TX, ye, za), v(sx * TX, ye, za - 1.0), ra, cfg.seg(24)));
        parts.push(sphere(ra, cfg.seg(12)).translate(sx * TX, ye, za));
        let zc = PH + 18.4;
        parts.push(rod(v(sx * TX, ye, za - 0.5), v(sx * TX, ye, zc - 0.4), cfg.r_haft(0.35), cfg.seg(24)));
        // FDM: the front strand (275 / 265 degrees) is sliced by the tile edge to a 0.6 mm sliver; hang it at the back (#508)
        let front = if sx > 0.0 { cfg.pick(275.0, 95.0) } else { cfg.pick(265.0, 85.0) };
        parts.push(basket(cfg, sx * TX, ye, zc, r, 5.0, rng, if sx > 0.0 { [35.0, 155.0, front] } else { [145.0, 25.0, front] }));
    }
    parts.push(watering_can(cfg, -3.0, -22.5));
    for [x, y, h, rc] in [[20.0, -23.0, 2.2, 1.6], [18.2, -22.6, 1.5, 1.1], [21.4, -24.2, 1.8, 1.3]] {
        parts.push(toadstool(cfg, x, y, PH - 0.2, h, rc));
    }
    let hx = G - 0.05;
    // keep the opening above the top ring beam free for the roof lip (0.15 mm margin each side)
    diff(&(&union(&parts) ^ &bx(-hx, hx, -hx, hx, -1.0, 200.0)), &[bx(-19.45, 19.45, -18.45, 18.45, ZE - 2.4, ZE + 5.0)])
}

fn roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let z0 = ZE + CLEAR;
    // seat ring inner edge pulled in to x +-18.0, y +-17.0 and lip raised into it so the two overlap
    let mut parts =
        vec![greenhouse_ring(W / 2.0, DP / 2.0, 18.0, 17.0, z0, z0 + 2.0), lip_frame(W, DP, z0 + 0.8, 3.29, 2.4, 1.6, 0.0)];
    let rr = BR * 1.3;
    parts.push(branch(cfg, [-22.6, 0.0, RIDGE], [22.6, 0.0, RIDGE], BR * 1.6, rng, 0.35));
    let xs = [-21.0, -14.0, -7.0, 0.0, 7.0, 14.0, 21.0];
    // (point_a, point_b, radius) for leaf placement
    let mut members: Vec<([f64; 3], [f64; 3], f64)> = Vec::new();
    for x in xs {
        for sy in [-1.0, 1.0] {
            let (a, b) = ([x, sy * 20.0, ZS], [x, 0.0, RIDGE]);
            parts.push(branch(cfg, a, b, rr, rng, 0.35));
            members.push((a, b, rr));
        }
    }
    for sy in [-1.0, 1.0] {
        for f in [1.0 / 3.0, 2.0 / 3.0] {
            let (y, z) = (sy * 20.0 * (1.0 - f), ZS + 20.0 * f);
            let (a, b) = ([-21.0, y, z], [21.0, y, z]);
            parts.push(branch(cfg, a, b, BR * 1.1, rng, 0.35));
            members.push((a, b, BR * 1.1));
        }
    }
    for x in [-21.0, 21.0] {
        for sy in [-1.0, 1.0] {
            parts.push(branch(cfg, [x, sy * 7.0, ZS], [x, sy * 7.0, ZS + 13.0], BR, rng, 0.35));
        }
        parts.push(branch(cfg, [x, -7.0, ZS + 0.5], [x, 7.0, ZS + 12.5], BR, rng, 0.35));
    }
    // leaf cover
    for _ in 0..60 {
        let (a, b, r) = members[rng.integers(0, members.len() as i64) as usize];
        let (a, b) = (V3(a), V3(b));
        let p = a + (b - a) * rng.uniform(0.08, 0.92);
        let p = p + v(0.0, 0.0, r - 0.6);
        parts.push(leaf(cfg, p, rng.uniform(0.0, 360.0), rng.uniform(25.0, 40.0), rng.uniform(2.2, 2.8)));
    }
    // vines wandering along the ridge
    let vr = cfg.r_haft(0.45);
    for (v_, [xa, xb]) in [[-21.0, -5.0], [-9.0, 8.0], [4.0, 21.0]].into_iter().enumerate() {
        let mut pts: Vec<V3> = Vec::new();
        for (k, x) in linspace(xa, xb, 11).enumerate() {
            let th = k as f64 * 0.9 + v_ as f64 * 2.1;
            pts.push(v(x, 1.3 * th.cos(), RIDGE + 1.3 * th.sin()));
        }
        parts.push(chain(&pts, &[vr], cfg.seg(12)));
    }
    // hanging baskets
    let big_r = 2.6;
    let zc = ZE + 3.0 - 0.5;
    for x in [-12.0, 0.0, 12.0] {
        parts.push(rod(v(x, 0.0, RIDGE), v(x, 0.0, zc - 0.4), cfg.r_haft(0.35), cfg.seg(24)));
        parts.push(basket(cfg, x, 0.0, zc, big_r, zc - (ZE - 4.0), rng, [35.0, 155.0, 275.0]));
    }
    let hx = G - 0.05;
    &union(&parts) ^ &bx(-hx, hx, -hx, hx, -1.0, 200.0)
}

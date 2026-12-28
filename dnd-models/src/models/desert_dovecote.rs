//! Dovecote, 1x1. A round mud-brick tower that leans inwards, with five staggered rows of nest holes on perching ledges
//! and pegs, and a keeper's door. A snake has wound its way up the tower, swallowed a dove, gone in at one nest hole and
//! come out at the next; the bulge does not fit through the hole, so there it stays. One dove uses the bulge as a perch,
//! another one stands on its peg with raised wings and faces the snake down, and three lean over the parapet to watch.
//! In the corners: a basket of eggs, a sack of droppings with its shovel, a water bowl with a dove in it that has noticed
//! nothing. Inside, the ladder that turns round a middle post, from which the keeper reaches every nest. Two pieces: base
//! (tower) and roof (parapet, dome, doves).
use crate::geom::{M3, V3, interp, modulo, v};
use crate::kits::desert::{basket, batter_xf, corners, dome, lip_gap, open_sack, pebbles, ring_lip};
use crate::kits::undead::spline;
use crate::kits::village::{
    T, at, bx, chain, cone, cyl, cyl_y, diff, hull, place, revolve, rod, section, sphere, union,
};
use crate::kits::village_props::ladder;
use crate::kits::village_terrain::sand_plate;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const HALF: f64 = 12.7;
/// outer radius at the plate and at the wall top
const DV_R0: f64 = 10.4;
/// sand plate top
const PH: f64 = 2.0;
const DV_K: f64 = 0.05;
/// outer radius at the plate and at the wall top
const DV_R1: f64 = 8.0;
const DV_ZT: f64 = 50.0;
/// floor slab above the plate
const FL: f64 = 1.6;
const DV_ROWS: [f64; 5] = [16.0, 22.5, 29.0, 35.5, 42.0];
/// nest holes per row
const DV_N: i64 = 12;
/// roof rim radius
const DV_RL: f64 = 9.8;
const DV_ZD: f64 = 53.2;
/// parapet height above the deck
const DV_PAR: f64 = 3.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(283);
    Ok(Built { pieces: vec![("base", dv_base(cfg, &mut rng)), ("roof", dv_roof(cfg))], info: Vec::new() })
}

fn dv_r(z: f64) -> f64 {
    DV_R0 - DV_K * (z - PH)
}

/// Perching ledge round the tower: flat top at z_top, a vertical edge band, 45-degree underside.
fn ring_ledge(cfg: &Cfg, z_top: f64, out: f64) -> Manifold {
    let band = cfg.pick(0.6, 1.0);
    let rw = dv_r(z_top);
    let ro = rw + out;
    let prof = vec![[rw - 0.6, z_top - band - out - 0.6], [ro, z_top - band], [ro, z_top], [rw - 0.6, z_top]];
    revolve(&section(&prof), cfg.seg(96))
}

fn dv_xf(m: &Manifold, turn: f64) -> Manifold {
    batter_xf(m, DV_R0, DV_K, PH, turn)
}

/// Point at the radius r, `deg` round the tower from the front towards +X.
fn polar(deg: f64, r: f64, z: f64) -> V3 {
    let (s, c) = deg.to_radians().sin_cos();
    v(r * s, -r * c, z)
}

/// Ellipsoid with the semi-axes r at c.
fn egg(cfg: &Cfg, c: [f64; 3], r: [f64; 3]) -> Manifold {
    at(&sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]), V3(c))
}

/// The snake from the tip of its tail to the back of its head: points of its middle line and the radius at each.
struct Snake {
    line: Vec<V3>,
    r: Vec<f64>,
}

impl Snake {
    fn new(cfg: &Cfg) -> Snake {
        // degrees round the tower against the direction of `polar`, so they rise along the snake
        let radius = |t: f64| {
            let r = interp(
                t,
                &[31.0, 60.0, 90.0, 130.0, 200.0, 240.0, 253.0, 262.0, 271.0, 281.0, 295.0, 362.0],
                &[0.35, 0.5, 0.75, 0.95, 1.1, 1.15, 1.6, 1.95, 1.6, 1.05, 0.9, 0.85],
            );
            r.max(cfg.pick(0.35, 0.55))
        };
        // on the wall it is sunk in by half its radius; it passes over the edge of the ledges at 15.8 and 28.8
        let wall = |t: f64, z: f64| {
            let ledge = |top: f64| interp(z - top, &[-2.6, -1.0, 0.6, 1.8], &[0.0, 1.2, 1.2, 0.0]);
            v(t, dv_r(z) + 0.45 * radius(t) + ledge(15.8) + ledge(28.8), z)
        };
        // (degrees, radius, height): over the sand from the front left corner and onto the plinth
        let mut p = vec![
            v(31.0, 13.3, 2.15),
            v(34.0, 14.2, 2.15),
            v(40.0, 14.6, 2.2),
            v(47.0, 13.6, 2.25),
            v(56.0, 12.2, 2.4),
            v(64.0, 11.55, 3.1),
            v(72.0, 11.35, 4.4),
            v(82.0, 11.0, 5.9),
        ];
        let climb = [
            (96.0, 7.6),
            (112.0, 9.7),
            (130.0, 11.9),
            (144.0, 13.4),
            (155.0, 14.7),
            (165.0, 16.2),
            (178.0, 17.7),
            (194.0, 18.7),
            (212.0, 19.4),
            (232.0, 20.3),
            (248.0, 21.5),
            (262.0, 22.8),
            (273.0, 24.7),
            (280.0, 26.6),
            (285.0, 28.2),
            (289.0, 29.4),
        ];
        p.extend(climb.map(|(t, z)| wall(t, z)));
        // in at the hole at 60 degrees, along the inside of the wall, out at the one at 15 degrees, and round to the left
        p.extend([
            v(294.0, 10.1, 30.3),
            v(299.0, 8.7, 30.7),
            v(304.5, 6.9, 31.1),
            v(317.0, 5.6, 32.6),
            v(333.0, 5.8, 35.2),
            v(342.5, 7.3, 36.4),
            v(345.5, 9.0, 36.7),
            v(349.0, 10.5, 37.0),
            v(354.0, 11.2, 37.7),
            v(359.0, 11.35, 38.1),
            v(363.0, 11.2, 38.15),
        ]);
        let p = spline(&p, 5);
        Snake { line: p.iter().map(|q| polar(-q[0], q[1], q[2])).collect(), r: p.iter().map(|q| radius(q[0])).collect() }
    }

    /// Room between the point p and the skin.
    fn gap(&self, p: V3) -> f64 {
        self.line.iter().zip(&self.r).map(|(&q, r)| (p - q).len() - r).fold(f64::INFINITY, f64::min)
    }

    fn solid(&self, cfg: &Cfg) -> Manifold {
        let mut parts = vec![chain(&self.line, &self.r, cfg.seg(20))];
        if !cfg.fdm {
            // dark bands, raised
            let mut s = 0.0;
            for i in 1..self.line.len() {
                let (a, b) = (self.line[i - 1], self.line[i]);
                s += (b - a).len();
                if self.r[i] > 0.6 && modulo(s, 2.6) > 1.5 {
                    parts.push(rod(a, b, self.r[i] + 0.16, cfg.seg(24)));
                }
            }
        }
        // the head looks along the wall to the left, and a little down
        let f = v(-1.0, 0.15, -0.2).unit();
        let left = v(0.0, 0.0, 1.0).cross(f).unit();
        parts.push(place(&snake_head(cfg), M3([f, left, f.cross(left)]), self.line[self.line.len() - 1]));
        union(&parts)
    }
}

/// Head of the snake facing +X, the neck joins at the origin: jaws open, tongue out.
fn snake_head(cfg: &Cfg) -> Manifold {
    let jaw = cfg.pick(0.36, 0.52);
    let mut parts = vec![
        hull(&[
            egg(cfg, [0.0, 0.0, 0.1], [1.05, 1.05, 0.85]),
            egg(cfg, [0.8, 0.7, 0.35], [0.7, 0.6, 0.5]),
            egg(cfg, [0.8, -0.7, 0.35], [0.7, 0.6, 0.5]),
            egg(cfg, [2.6, 0.0, 0.75], [0.6, 0.65, 0.45]),
        ]),
        hull(&[
            egg(cfg, [0.0, 0.0, -0.2], [0.9, 0.9, 0.6]),
            egg(cfg, [0.8, 0.0, -0.5], [0.6, 0.8, 0.4]),
            egg(cfg, [2.2, 0.0, -1.15], [0.5, 0.55, jaw]),
        ]),
    ];
    for s in [-1.0, 1.0] {
        parts.push(egg(cfg, [1.1, s * 0.95, 0.8], [cfg.pick(0.36, 0.5); 3]));
    }
    if !cfg.fdm {
        let fork = v(3.3, 0.0, -0.1);
        parts.push(chain(&[v(0.8, 0.0, -0.3), fork], &[0.32], cfg.seg(12)));
        parts.extend([-0.5, 0.5].map(|y| chain(&[fork, v(4.1, y, 0.0)], &[0.32, 0.28], cfg.seg(12))));
    }
    union(&parts)
}

/// Bricks where the plaster has come off between plinth and first ledge: rows of (degrees of the first brick, number).
fn bare_brick(cfg: &Cfg, z0: f64, rows: &[(f64, i32)]) -> Vec<Manifold> {
    let brick = |z: f64| bx(-1.2, 1.2, -cfg.pick(0.35, 0.5), 0.6, z, z + 1.05);
    let mut parts = Vec::new();
    for (j, &(a0, n)) in rows.iter().enumerate() {
        let m = brick(z0 + 1.45 * j as f64);
        parts.extend((0..n).map(|k| dv_xf(&m, a0 + 16.0 * k as f64)));
    }
    parts
}

/// What stands in the corners of the plot: eggs in straw, droppings (sold as manure) with the shovel, a water bowl.
fn yard(cfg: &Cfg) -> Vec<Manifold> {
    let z = PH - 0.1;
    let c = 10.2;
    let mut parts = vec![basket(cfg, c, -c, z, 2.0, 2.6, false), cyl(c, -c, z, 1.6, 1.8, cfg.seg(24))];
    for (dx, dy, dz) in [(-0.65, -0.4, 2.0), (0.65, -0.4, 2.0), (0.0, 0.7, 2.0), (0.0, 0.0, 2.9)] {
        parts.push(egg(cfg, [c + dx, -c + dy, z + dz], [0.65, 0.65, 0.8]));
    }
    // the handle of the shovel leans on the tower
    parts.push(open_sack(cfg, c, c, z, 1.9, 4.2));
    parts.push(rod(polar(135.0, 14.6, z + 3.4), polar(135.0, 10.1, 14.0), cfg.r_haft(0.5), cfg.seg(16)));
    parts.push(at(&sphere(cfg.pick(0.75, 0.85), cfg.seg(16)), polar(135.0, 10.1, 14.0)));
    let bowl = &cone(-c, c, z, 1.6, 2.2, 1.7, cfg.seg(32)) - &cyl(-c, c, z + 1.1, cfg.pick(1.5, 1.15), 2.0, cfg.seg(32));
    parts.push(bowl);
    parts.push(at(&dove(cfg, cfg.pick(1.0, 1.15), 30.0, false).rotate(0.0, 0.0, 225.0), v(-c, c, z + 1.1)));
    parts
}

/// Post in the middle with the ladder that turns round it, on the side away from the snake.
fn turning_ladder(cfg: &Cfg) -> Manifold {
    let (z0, zt, y) = (PH + FL - 0.1, 47.0, -3.7);
    let (post, arm) = (cfg.pick(1.0, 1.2), cfg.pick(0.6, 0.8));
    let mut parts = vec![
        cyl(0.0, 0.0, z0, post, zt - z0, cfg.seg(24)),
        ladder(cfg, [0.0, y, z0], [0.0, y, zt - 2.0], 3.6, 11, cfg.pick(0.55, 0.65), cfg.pick(0.45, 0.6), 1.0),
    ];
    // braces rise from the post to a rung bar at 45 degrees
    for z in [9.0, 26.0, 43.0] {
        parts.push(bx(-1.9, 1.9, y - arm, y + arm, z - arm, z + arm));
        parts.push(rod(v(0.0, 0.0, z + y), v(0.0, y, z), arm, cfg.seg(16)));
    }
    union(&parts).rotate(0.0, 0.0, 218.0)
}

/// Keeper's door on the front: a closed plank door in a pointed recess with a raised frame.
/// Returns (adds, cuts, panel) in face-local coordinates.
fn dv_door(cfg: &Cfg) -> (Vec<Manifold>, Vec<Manifold>, Manifold) {
    let (w, h, z0) = (7.0, 12.0, PH);
    let cut = pointed_shape(cfg, 0.0, z0, w, h, -3.0, 1.2, 0.0, None);
    let frame = &pointed_shape(cfg, 0.0, z0, w, h, -0.6, 2.0, 1.3, None)
        - &pointed_shape(cfg, 0.0, z0 - 1.0, w, h + 1.0, -1.0, 3.0, 0.0, None);
    let step = bx(-4.6, 4.6, -1.5, 0.5, PH - 0.1, PH + cfg.pick(0.6, 1.2));
    let panel = pointed_shape(cfg, 0.0, z0, w, h, 0.7, 1.4, 0.0, None);
    let gw = 0.3;
    let panel = diff(
        &panel,
        &[-1.75, 0.0, 1.75]
            .into_iter()
            .map(|u_| bx(u_ - gw / 2.0, u_ + gw / 2.0, 0.6, 0.95, z0, z0 + h + 1.0))
            .collect::<Vec<_>>(),
    );
    let sh = cfg.pick(0.8, 1.1);
    let straps = [z0 + 2.5, z0 + 7.5]
        .into_iter()
        .map(|z| &bx(-3.0, 3.0, 0.3, 0.95, z, z + sh) ^ &pointed_shape(cfg, 0.0, z0, w, h, 0.0, 1.0, 0.0, None))
        .collect::<Vec<_>>();
    let knob = cyl_y(2.2, z0 + 5.6, cfg.pick(0.5, 0.6), 0.2, 0.8, 16);
    (vec![frame, step], vec![cut], union(&[vec![panel, knob], straps].concat()))
}

fn dv_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let sg = cfg.seg(96);
    let plate = sand_plate(cfg, -HALF, HALF, -HALF, HALF, rng, &[[0.0, 0.0, DV_R0 + 0.5]], &[[-11.8, 11.8, -11.8, 11.8]], 2.4);
    // not in the front left corner, where the tail of the snake lies
    let peb = pebbles(cfg, &corners(PH, 9.0, 10.8)[1..], rng, 7.5);
    let snake = Snake::new(cfg);
    let body = cone(0.0, 0.0, PH - 0.3, dv_r(PH - 0.3), DV_R1, DV_ZT - PH + 0.3, sg);
    let cav = cone(0.0, 0.0, PH + FL, dv_r(PH + FL) - T, dv_r(DV_ZT + 1.0) - T, DV_ZT + 1.0 - PH - FL, sg);
    // mud-brick plinth band, 45-degree top
    let pz = PH + 3.0;
    let plinth = union(&[
        cone(0.0, 0.0, PH - 0.3, dv_r(PH) + 0.8, dv_r(pz) + 0.8, pz - PH + 0.3, sg),
        cone(0.0, 0.0, pz - 0.01, dv_r(pz) + 0.8, dv_r(pz + 0.8), 0.8, sg),
    ]);
    let lipm = ring_lip(cfg, DV_R1 - T, DV_ZT, 0.0, None);
    let (mut adds, mut cuts, mut late) = (vec![plinth], Vec::new(), Vec::new());
    let (hw, hh) = (1.8, cfg.pick(2.8, 3.0));
    let pr = cfg.pick(0.45, 0.6);
    for (i, z) in DV_ROWS.into_iter().enumerate() {
        if i % 2 == 0 {
            adds.push(ring_ledge(cfg, z - 0.2, 1.2));
        }
        for k in 0..DV_N {
            let ang = 360.0 * (k as f64 + 0.5 * modulo(i as f64, 2.0)) / DV_N as f64;
            if i == 0 && ang.min(360.0 - ang) < 28.0 {
                // keep the door frame clear
                continue;
            }
            cuts.push(dv_xf(&pointed_shape(cfg, 0.0, z, hw, hh, -3.0, T + 3.0, 0.0, None), ang));
            if i % 2 == 1 && k % 2 == 0 {
                // no peg where the snake lies
                if [0.0, 1.1, 2.2].iter().all(|out| snake.gap(polar(ang, dv_r(z) + out, z - 0.8)) > pr + 0.3) {
                    adds.push(dv_xf(&cyl_y(0.0, z - 0.8, pr, -2.2, 1.2, 12), ang));
                }
            } else if i % 2 == 1 {
                // droppings below the sill
                let u = rng.uniform(-0.4, 0.4);
                let low = z - rng.uniform(1.4, 3.4);
                if snake.gap(polar(ang, dv_r(z), z - 1.0)) > 0.8 {
                    let (thin, drop) = cfg.choose((0.32, 0.45), (0.5, 0.6));
                    let run = chain(&[v(u, 0.1, z + 0.1), v(u, 0.0, z - 0.7), v(u, 0.0, low)], &[thin, thin, drop], cfg.seg(12));
                    adds.push(dv_xf(&run, ang));
                }
            }
        }
    }
    let (da, dc, panel) = dv_door(cfg);
    adds.extend(bare_brick(cfg, 6.6, &[(42.0, 2), (50.0, 3), (58.0, 3), (66.0, 1)]));
    adds.extend(bare_brick(cfg, 8.0, &[(166.0, 1), (158.0, 2), (166.0, 2), (174.0, 1)]));
    for m in &da {
        adds.push(dv_xf(m, 0.0));
    }
    for m in &dc {
        cuts.push(dv_xf(m, 0.0));
    }
    late.push(dv_xf(&panel, 0.0));
    let tower = union(&[vec![diff(&union(&[vec![&body - &cav, lipm], adds].concat()), &cuts)], late].concat());
    let mut parts = vec![plate, peb, tower, turning_ladder(cfg), snake.solid(cfg)];
    parts.extend(yard(cfg));
    // one dove on the bulge, looking out; one on the peg in front of the snake's nose
    let s = cfg.pick(1.15, 1.45);
    parts.push(at(&dove(cfg, s, 50.0, false).rotate(0.0, 0.0, 98.0 + 180.0), polar(98.0, 10.3, 22.8 + 1.95 - 0.15)));
    let brave = union(&[dove(cfg, s, 0.0, false), raised_wings(cfg, s)]);
    parts.push(at(&brave.rotate(0.0, 0.0, -45.0), polar(-45.0, 10.2, DV_ROWS[3] - 0.8 + pr - 0.05)));
    &union(&parts) ^ &bx(-HALF, HALF, -HALF, HALF, -1.0, 100.0)
}

/// Wings of a `dove`, spread and raised to look big.
fn raised_wings(cfg: &Cfg, s: f64) -> Manifold {
    let t = cfg.pick(0.38, 0.55) / s;
    let wing = |y: f64| {
        hull(&[
            egg(cfg, [0.4, 0.55 * y, 0.9], [0.45, 0.3, 0.4]),
            egg(cfg, [-0.7, 0.5 * y, 0.8], [0.35, 0.3, 0.35]),
            egg(cfg, [0.0, 1.35 * y, 3.0], [0.5, t, 0.5]),
            egg(cfg, [-1.5, 1.45 * y, 2.7], [0.45, t, 0.45]),
        ])
    };
    union(&[wing(-1.0), wing(1.0)]).scale(s, s, s).translate(0.0, 0.0, -0.3 * s)
}

/// Pigeon about 4.4 mm long at s = 1, perched on z = 0 (belly sunk 0.3 s into it) facing +X; turn swings
/// the head (deg).
fn dove(cfg: &Cfg, s: f64, turn: f64, peck: bool) -> Manifold {
    let sg = cfg.seg(20);
    let e = sphere(1.0, sg);
    let body = e.scale(1.55 * s, 0.82 * s, 0.85 * s).translate(0.0, 0.0, 0.75 * s);
    let t = turn.to_radians();
    let d = v(t.cos(), t.sin(), 0.0);
    let [hz, hx] = if peck { [1.0 * s, 1.75 * s] } else { [1.75 * s, 1.2 * s] };
    let hc = v(0.9 * s, 0.0, 0.0) + d * (hx - 0.9 * s) + v(0.0, 0.0, hz);
    let head = at(&e.scale(0.58 * s, 0.58 * s, 0.58 * s), hc);
    let neck = hull(&[e.scale(0.55 * s, 0.55 * s, 0.55 * s).translate(0.8 * s, 0.0, 1.2 * s), head.clone()]);
    let tt = cfg.pick(0.75, 1.6);
    let tl = cfg.pick(2.4, 2.1) * s;
    let tail = hull(&[
        e.scale(0.4 * s, 0.4 * s, 0.25 * s).translate(-1.1 * s, 0.0, 1.1 * s),
        e.scale(0.3 * s, 0.65 * s, tt / 2.0).translate(-tl + 0.3 * s, 0.0, 1.0 * s + tt / 2.0),
    ]);
    let mut parts = vec![body, neck, head, tail];
    // FDM: no beak (below the 1.0 mm minimum at this scale), shorter, thicker tail
    if !cfg.fdm {
        parts.push(rod(hc + d * 0.4 * s, hc + d * 1.0 * s - v(0.0, 0.0, 0.12 * s), 0.36, 10));
    }
    // sunk, so the belly meets the perch steeply
    union(&parts).translate(0.0, 0.0, -0.3 * s)
}

fn dv_roof(cfg: &Cfg) -> Manifold {
    let sg = cfg.seg(96);
    let z0 = DV_ZT;
    let zf = z0 + DV_RL - DV_R1;
    let flare = cone(0.0, 0.0, z0, DV_R1, DV_RL, DV_RL - DV_R1, sg);
    let slab = cyl(0.0, 0.0, zf - 0.01, DV_RL, DV_ZD - zf + 0.01, sg);
    let groove = ring_lip(cfg, DV_R1 - T, z0, lip_gap(cfg), None);
    let pt = cfg.pick(1.6, 2.4);
    let par = &cyl(0.0, 0.0, DV_ZD - 0.1, DV_RL, DV_PAR + 0.1, sg) - &cyl(0.0, 0.0, DV_ZD - 1.0, DV_RL - pt, DV_PAR + 2.0, sg);
    let (nc, cw) = (8, cfg.pick(1.8, 2.0));
    let crenels = (0..nc)
        .map(|k| {
            bx(-cw / 2.0, cw / 2.0, -DV_RL - 1.0, -DV_RL + pt + 1.0, DV_ZD + DV_PAR - 1.4, DV_ZD + DV_PAR + 1.0).rotate(
                0.0,
                0.0,
                360.0 * (k as f64 + 0.5) / nc as f64,
            )
        })
        .collect::<Vec<_>>();
    let par = diff(&par, &crenels);
    let (dr, drum) = (3.0, 3.6);
    let cup = dome(cfg, 0.0, 0.0, DV_ZD, dr, drum);
    let s = cfg.pick(1.15, 1.45);
    let rm = DV_RL - pt / 2.0;
    let zt = DV_ZD + DV_PAR - 0.05;
    let mut doves: Vec<Manifold> = Vec::new();
    // merlon doves face along the radius, so their bodies cross the parapet faces steeply (no thin wedges)
    // the three at the front lean over the edge and look down at the snake
    for (k, head, face, peck) in [
        (0.0, -15.0, -90.0, true),
        (1.0, -35.0, -90.0, true),
        (3.0, 25.0, 90.0, false),
        (4.0, -30.0, -90.0, false),
        (6.0, 0.0, 90.0, false),
        (7.0, 20.0, -90.0, true),
    ] {
        doves.push(dove(cfg, s, head, peck).rotate(0.0, 0.0, face).translate(0.0, -rm, zt).rotate(
            0.0,
            0.0,
            360.0 * k / nc as f64,
        ));
    }
    for (ang, face, peck) in [(125.0, 40.0, true), (250.0, 200.0, false)] {
        doves.push(dove(cfg, s, 0.0, peck).rotate(0.0, 0.0, face).translate(0.0, -5.8, DV_ZD - 0.05).rotate(0.0, 0.0, ang));
    }
    diff(&union(&[vec![flare, slab, par, cup], doves].concat()), &[groove])
}

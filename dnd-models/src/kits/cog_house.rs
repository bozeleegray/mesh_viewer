//! Houses of the Clockwork Artificer Town (#1603), on the parts of `kits::cog`: brick storeys that stack, copper roofs and domes,
//! openings, door leaves, stairs, chimneys, lamps, clockwork servants. (Rust only)
//!
//! Every underside of roofs and domes rises at 45 degrees or steeper, except the ceilings of their hollows.
use crate::geom::v;
use crate::kits::cog::{brick_joints, gauge, pipe, plate, porthole, rivet, upright, wind_key, Gear, GROUND, SINK};
use crate::kits::eth::curl;
use crate::kits::infernal::{inner, outer};
use crate::kits::underdark::{ball, frustum, inset, lathe, seat_hole, seat_plate};
use crate::kits::village::{arange, bx, chain, cyl, cyl_y, diff, hull, rod, torus, union, CLEAR, T};
use crate::{Cfg, Manifold};
use std::f64::consts::{FRAC_PI_4, PI, SQRT_2};

/// Depth of the seat of a roof or an upper storey.
pub const SEAT: f64 = 1.8;
/// Thickness of the gears on a wall.
pub const GEAR: f64 = 1.8;
/// Names of the faces of a storey, in the order of `Storey::faces`.
pub const FACES: [&str; 4] = ["front", "back", "left", "right"];

/// Upper end of an opening.
#[derive(Clone, Copy, PartialEq)]
pub enum Head {
    Round,
    Flat,
    /// The corners cut off at 45 degrees.
    Cut,
}

/// Outline of an opening [middle, sill, clear width, clear height] as a solid between y0 and y1, `grow` wider all round but not
/// downward.
pub fn outline(cfg: &Cfg, [x, z0, w, h]: [f64; 4], head: Head, grow: f64, y0: f64, y1: f64) -> Manifold {
    let (r, zt) = (w / 2.0 + grow, z0 + h + grow);
    match head {
        Head::Round => {
            let zs = z0 + h - w / 2.0;
            union(&[bx(x - r, x + r, y0, y1, z0, zs), cyl_y(x, zs, r, y0, y1, cfg.seg(64))])
        }
        Head::Flat => bx(x - r, x + r, y0, y1, z0, zt),
        Head::Cut => {
            let c = 0.32 * w;
            upright(&[[x - r, z0], [x + r, z0], [x + r, zt - c], [x + r - c, zt], [x - r + c, zt], [x - r, zt - c]], y0, y1)
        }
    }
}

/// Rivets on the frame of an opening, `q` outside of its clear width, on the jambs from `from` up and round the head.
pub fn studs(cfg: &Cfg, [x, z0, w, h]: [f64; 4], head: Head, q: f64, from: f64) -> Manifold {
    let rr = cfg.pick(0.42, 0.55);
    let r = w / 2.0 + q;
    let zs = if head == Head::Round { z0 + h - w / 2.0 } else { z0 + h };
    let mut m: Vec<Manifold> = match head {
        Head::Round => (0..=6).map(|k| (PI * k as f64 / 6.0).sin_cos()).map(|(s, c)| rivet(cfg, x + r * c, -0.9, zs + r * s, rr)).collect(),
        _ => [-0.15, 0.15].map(|k| rivet(cfg, x + k * w, -0.9, zs + q, rr)).to_vec(),
    };
    let end = if head == Head::Round { zs - 1.5 } else { zs - 0.4 * w };
    m.extend(arange(from, end, 4.0).into_iter().flat_map(|z| [-r, r].map(|u| rivet(cfg, x + u, -0.9, z, rr))));
    union(&m)
}

/// Timber post on a wall, w wide on either side of x, with two pegs.
pub fn post(cfg: &Cfg, x: f64, w: f64, z0: f64, z1: f64) -> Manifold {
    let pegs = [z0 + 3.0, z1 - 2.0].map(|z| cyl_y(x, z, cfg.pick(0.45, 0.6), -0.9, 0.0, 12));
    union(&[bx(x - w, x + w, -0.6, SINK, z0, z1), union(&pegs)])
}

/// Joints of floor boards along X in the room r, whose floor is at z. The butt joints lie at the parts `ends` of its length.
pub fn boards(cfg: &Cfg, r: [f64; 4], z: f64, ends: [f64; 3]) -> Manifold {
    let g = cfg.pick(0.17, 0.25);
    let ys = arange(r[2] + 3.4, r[3] - 1.0, 3.4);
    let mut cuts: Vec<Manifold> = ys.iter().map(|y| bx(r[0] + 0.5, r[1] - 0.5, y - g, y + g, z - 0.3, z + 1.0)).collect();
    cuts.extend(ys.iter().enumerate().map(|(i, y)| {
        let x = r[0] + ends[i % 3] * (r[1] - r[0]);
        bx(x - g, x + g, y - 3.4, *y, z - 0.3, z + 1.0)
    }));
    union(&cuts)
}

/// One side of a storey, face-local: x along the face from its middle, the wall face at y = 0, -Y out of the wall.
#[derive(Default, Clone)]
pub struct Face {
    /// What is on the wall; the openings are cut through it.
    pub dress: Vec<Manifold>,
    pub holes: Vec<Manifold>,
    /// What stands in the openings or must not be cut by them.
    pub bars: Vec<Manifold>,
}

impl Face {
    pub fn add(&mut self, parts: impl IntoIterator<Item = Manifold>) -> &mut Self {
        self.dress.extend(parts);
        self
    }

    /// Round window of radius r.
    pub fn porthole(&mut self, cfg: &Cfg, x: f64, z: f64, r: f64) -> &mut Self {
        let [frame, cut, cross] = porthole(cfg, x, z, r, T);
        self.dress.push(frame);
        self.holes.push(cut);
        self.bars.push(cross);
        self
    }

    /// Opening [middle, sill, width, height] in a riveted iron frame.
    pub fn door(&mut self, cfg: &Cfg, o: [f64; 4], head: Head) -> &mut Self {
        self.dress.extend([outline(cfg, o, head, 1.6, -0.9, SINK), studs(cfg, o, head, 0.8, o[1] + 4.0)]);
        self.holes.push(outline(cfg, o, head, 0.0, -4.0, T + 1.0));
        self
    }

    /// Window [middle, sill, width, height] with glazing bars and a sill; `flowers`: with a box of flowers on brackets.
    pub fn window(&mut self, cfg: &Cfg, o: [f64; 4], head: Head, flowers: bool) -> &mut Self {
        let [x, z0, w, h] = o;
        let e = w / 2.0 + 1.6;
        self.dress.extend([outline(cfg, o, head, 1.3, -0.9, SINK), studs(cfg, o, head, 0.65, z0 + 2.0)]);
        // the sill rises at 45 degrees
        self.dress.push(hull(&[bx(x - e, x + e, -1.8, SINK, z0 - 0.8, z0), bx(x - e, x + e, -0.01, SINK, z0 - 2.6, z0)]));
        self.holes.push(outline(cfg, o, head, 0.0, -4.0, T + 1.0));
        let b = cfg.pick(0.45, 0.6);
        let grid = union(&[
            bx(x - b, x + b, 0.7, 0.7 + 2.0 * b, z0 - 0.3, z0 + h + 0.4),
            bx(x - w / 2.0 - 0.4, x + w / 2.0 + 0.4, 0.7, 0.7 + 2.0 * b, z0 + 0.45 * h - b, z0 + 0.45 * h + b),
        ]);
        self.bars.push(grid);
        if flowers {
            self.bars.push(flower_box(cfg, w).translate(x, 0.0, z0 - 0.4));
        }
        self
    }
}

/// Box of flowers w long under a window, its top at z = 0; face-local.
fn flower_box(cfg: &Cfg, w: f64) -> Manifold {
    let (e, d) = (w / 2.0 + 0.6, 3.3);
    let mut out = vec![
        bx(-e, e, -d, 0.0, -2.8, 0.0),
        hull(&[bx(-e + 0.6, e - 0.6, -d + 0.3, SINK, -2.81, -2.8), bx(-e + 0.6, e - 0.6, -0.01, SINK, -5.9, -5.8)]),
        bx(-e, e, -d - 0.4, -d + 0.2, -0.8, 0.0),
    ];
    let n = (2.0 * e / 2.3).floor() as usize;
    for i in 0..n {
        let x = -e + 2.0 * e * (i as f64 + 0.5) / n as f64;
        out.push(ball(cfg, x, -1.9, 0.3, 1.35, [1.0, 1.0, 0.9], 16));
        let up = [1.5, 2.3, 1.8][i % 3];
        out.push(rod(v(x, -2.0, 0.2), v(x, -2.3, up), cfg.pick(0.45, 0.55), 12));
        out.push(ball(cfg, x, -2.3, up + 0.3, 0.95, [1.0, 1.0, 0.8], 12));
    }
    out.extend([-0.3, 0.3].map(|k| rivet(cfg, k * w, -d, -1.7, cfg.pick(0.42, 0.55))));
    union(&out)
}

/// Brick storey with a boarded floor between timber posts, a riveted band at its foot.
pub struct Storey {
    /// Outer faces of the walls (x0, x1, y0, y1).
    pub r: [f64; 4],
    /// Underside, floor, wall head.
    pub z: [f64; 3],
    /// The opening that the seat of the piece above fills; the room itself unless a neighbor needs the wall head.
    pub seat: [f64; 4],
    pub faces: [Face; 4],
}

impl Storey {
    pub fn new(r: [f64; 4], z: [f64; 3]) -> Storey {
        Storey { r, z, seat: inset(r, T), faces: Default::default() }
    }

    /// The room between the walls.
    pub fn inn(&self) -> [f64; 4] {
        inset(self.r, T)
    }

    /// Space for furniture: it reaches into the walls, never through them.
    pub fn space(&self) -> Manifold {
        let r = inset(self.r, 1.2);
        bx(r[0], r[1], r[2], r[3], self.z[1] - 0.4, self.z[2] - SEAT - 0.4)
    }

    pub fn solid(&self, cfg: &Cfg) -> Manifold {
        let (r, inn, [z0, fz, zw]) = (self.r, self.inn(), self.z);
        let mut cuts = seat_hole(self.seat, fz, zw, SEAT);
        cuts.push(bx(inn[0], inn[1], inn[2], inn[3], fz, zw + 5.0));
        let core = inset(r, 1.0);
        let core = bx(core[0], core[1], core[2], core[3], 0.0, zw + 5.0);
        let (mut dress, mut holes, mut bars) = (Vec::new(), Vec::new(), Vec::new());
        for (i, (name, face)) in FACES.iter().zip(&self.faces).enumerate() {
            let (l, room) = if i < 2 { (r[1] - r[0], inn[1] - inn[0]) } else { (r[3] - r[2], inn[3] - inn[2]) };
            cuts.push(outer(&brick_joints(cfg, l, fz + 2.6, zw - 2.4), name, r));
            cuts.push(&inner(&brick_joints(cfg, room - 0.8, fz + 1.2, zw - 2.6), name, inn) ^ &core);
            let e = l / 2.0;
            let mut d = vec![plate(cfg, -e - 0.5, e + 0.5, z0, fz + 2.6), bx(-e - 0.6, e + 0.6, -0.6, SINK, zw - 2.6, zw)];
            d.extend([-1.0, 1.0].map(|s| post(cfg, s * (e - 1.0), 1.6, fz + 2.4, zw - 2.4)));
            d.extend(face.dress.iter().cloned());
            dress.push(outer(&union(&d), name, r));
            holes.extend(face.holes.iter().map(|m| outer(m, name, r)));
            bars.extend(face.bars.iter().map(|m| outer(m, name, r)));
        }
        let shell = diff(&bx(r[0], r[1], r[2], r[3], z0, zw), &cuts);
        let dress = &union(&dress) - &bx(inn[0], inn[1], inn[2], inn[3], fz, zw + 50.0);
        let floor = &bx(r[0], r[1], r[2], r[3], z0, fz) - &boards(cfg, inn, fz, [0.33, 0.7, 0.51]);
        union(&[vec![diff(&(&shell + &dress), &holes), floor], bars].concat())
    }
}

/// Inner wall of brick in the box r between two heights.
pub fn partition(cfg: &Cfg, r: [f64; 4], z0: f64, z1: f64) -> Manifold {
    let along_x = r[1] - r[0] > r[3] - r[2];
    let (l, faces) = if along_x { (r[1] - r[0], ["front", "back"]) } else { (r[3] - r[2], ["left", "right"]) };
    diff(&bx(r[0], r[1], r[2], r[3], z0, z1), &faces.map(|f| outer(&brick_joints(cfg, l - 1.6, z0 + 1.2, z1 - 0.8), f, r)))
}

/// Copper roof of flat plates on the walls r, its foot at zw: a hip of any pitch from 45 degrees up, cut off level at `rise` above
/// the eaves.
pub struct Mansard {
    pub r: [f64; 4],
    pub zw: f64,
    /// How far the eaves reach out on each side; a side with 0 stands upright against a neighbor.
    pub over: [f64; 4],
    pub rise: f64,
    /// How far the slopes run in from the eaves.
    pub run: f64,
    /// The opening of the walls below that the seat fills.
    pub seat: [f64; 4],
}

impl Mansard {
    pub fn new(r: [f64; 4], zw: f64, rise: f64, run: f64) -> Mansard {
        Mansard { r, zw, over: [1.6; 4], rise, run, seat: inset(r, T) }
    }

    fn grown(&self, d: impl Fn(usize) -> f64) -> [f64; 4] {
        [self.r[0] - d(0), self.r[1] + d(1), self.r[2] - d(2), self.r[3] + d(3)]
    }

    /// Height of the eaves and of the level top.
    pub fn eaves(&self) -> f64 {
        self.zw + self.over.iter().fold(0.0, |a: f64, b| a.max(*b))
    }
    pub fn top(&self) -> f64 {
        self.eaves() + self.rise
    }

    /// Rectangle of the slopes `t` of the way up (0 at the eaves, 1 at the top), `g` outside of the plates.
    pub fn at(&self, t: f64, g: f64) -> [f64; 4] {
        self.grown(|i| if self.over[i] > 0.0 { self.over[i] - self.run * t + g } else { 0.0 })
    }

    /// The hollow below the roof, open downward.
    pub fn hollow(&self) -> Manifold {
        let h = inset(self.seat, 2.0);
        let ze = self.eaves();
        let up = (self.rise - 1.8).min((h[1] - h[0]).min(h[3] - h[2]) / 2.0 - 0.6);
        union(&[bx(h[0], h[1], h[2], h[3], self.zw - 9.0, ze + 0.01), frustum(&h, ze, &inset(h, up), ze + up)])
    }

    /// The roof with its hollow and seat; `more`: what stands on it, cut by the hollow like the plates.
    pub fn solid(&self, cfg: &Cfg, more: &[Manifold]) -> Manifold {
        let (ze, zt) = (self.eaves(), self.top());
        let (e, g) = (self.at(0.0, 0.0), 0.5);
        let mut out = vec![
            frustum(&self.r, self.zw, &e, ze),
            frustum(&e, ze - 0.01, &self.at(1.0, 0.0), zt),
            seat_plate(self.seat, self.zw, SEAT),
        ];
        // folded seams over the plates and round the eaves
        let skin = &frustum(&e, ze - g, &self.at(0.0, g), ze) + &frustum(&self.at(0.0, g), ze - 0.01, &self.at(1.0, g), zt + g);
        let w = cfg.pick(0.55, 0.7);
        let lines = |a: f64, b: f64| {
            let n = ((b - a) / cfg.pick(6.4, 8.0)).round().max(2.0);
            (1..n as usize).map(|k| a + (b - a) * k as f64 / n).collect::<Vec<f64>>()
        };
        let (xs, ys) = (lines(e[0], e[1]), lines(e[2], e[3]));
        let mut grid: Vec<Manifold> = xs.iter().map(|x| bx(x - w, x + w, e[2] - 2.0, e[3] + 2.0, ze - 2.0, zt + 2.0)).collect();
        grid.extend(ys.iter().map(|y| bx(e[0] - 2.0, e[1] + 2.0, y - w, y + w, ze - 2.0, zt + 2.0)));
        grid.push(bx(e[0] - 2.0, e[1] + 2.0, e[2] - 2.0, e[3] + 2.0, ze - 2.0, ze + 1.3));
        out.push(&skin ^ &union(&grid));
        let rr = cfg.pick(0.42, 0.55);
        for t in [0.3, 0.55, 0.8] {
            let q = self.at(t, g);
            let z = ze + t * self.rise;
            for x in xs.iter().filter(|x| **x > q[0] + 0.8 && **x < q[1] - 0.8) {
                out.extend([2, 3].into_iter().filter(|i| self.over[*i] > 0.0).map(|i| ball(cfg, *x, q[i], z, rr, [1.0; 3], 12)));
            }
            for y in ys.iter().filter(|y| **y > q[2] + 0.8 && **y < q[3] - 0.8) {
                out.extend([0, 1].into_iter().filter(|i| self.over[*i] > 0.0).map(|i| ball(cfg, q[i], *y, z, rr, [1.0; 3], 12)));
            }
        }
        out.extend(more.iter().cloned());
        diff(&union(&out), &[self.hollow()])
    }
}

/// Skylight on a level roof at z, clear size w x d: [curb, cutter that reaches down by `deep`, glazing bars].
pub fn skylight(cfg: &Cfg, x: f64, y: f64, z: f64, [w, d]: [f64; 2], deep: f64) -> [Manifold; 3] {
    let r = [x - w / 2.0, x + w / 2.0, y - d / 2.0, y + d / 2.0];
    let (o, p) = (inset(r, -1.4), inset(r, -2.0));
    let mut curb = vec![bx(o[0], o[1], o[2], o[3], z - 0.5, z + 2.0), bx(p[0], p[1], p[2], p[3], z - 0.5, z + 1.1)];
    curb.extend([p[0], p[1]].into_iter().flat_map(|a| [p[2], p[3]].map(|b| ball(cfg, a, b, z + 0.7, 0.8, [1.0; 3], 16))));
    let b = cfg.pick(0.5, 0.6);
    let mut bars = vec![bx(r[0] - 0.4, r[1] + 0.4, y - b, y + b, z + 0.3, z + 1.5)];
    let n = (w / 4.0).round().max(2.0) as usize;
    bars.extend((1..n).map(|k| r[0] + w * k as f64 / n as f64).map(|a| bx(a - b, a + b, r[2] - 0.4, r[3] + 0.4, z + 0.3, z + 1.5)));
    [union(&curb), bx(r[0], r[1], r[2], r[3], z - deep, z + 5.0), union(&bars)]
}

/// Half section of a dome from (r, 0) up: round to 45 degrees, then straight at 45 degrees to the radius `top`.
fn dome_line(r: f64, top: f64) -> Vec<[f64; 2]> {
    let mut p: Vec<[f64; 2]> = (0..=12).map(|k| FRAC_PI_4 * k as f64 / 12.0).map(|t| [r * t.cos(), r * t.sin()]).collect();
    p.push([top, r * SQRT_2 - top]);
    p
}

/// Radius of the level top of a dome, for a finial.
pub const CROWN: f64 = 2.6;

/// Height of a dome of radius r above its springing.
pub fn dome_height(r: f64) -> f64 {
    r * SQRT_2 - CROWN
}

/// Copper dome of radius r on the origin, t thick, with n ribs, hollow; its springing at z = 0. The caller adds what it stands on.
pub fn dome(cfg: &Cfg, r: f64, t: f64, n: usize) -> Manifold {
    let turned = |r: f64, top: f64, z0: f64| {
        let line = dome_line(r, top);
        let h = line[line.len() - 1][1];
        lathe(cfg, &[vec![[0.0, z0], [r, z0]], line[1..].to_vec(), vec![[0.0, h]]].concat(), 0.0, 0.0, 0.0, 96)
    };
    let (outer, skin) = (turned(r, CROWN, 0.0), turned(r + 0.6, CROWN + 0.6, 0.0));
    let w = cfg.pick(0.7, 0.8);
    let slabs: Vec<Manifold> =
        (0..n).map(|k| bx(-w, w, 0.0, r + 5.0, -1.0, 2.0 * r).rotate(0.0, 0.0, 360.0 * k as f64 / n as f64)).collect();
    let ribs = &skin ^ &union(&slabs);
    let band = &skin ^ &bx(-2.0 * r, 2.0 * r, -2.0 * r, 2.0 * r, -1.0, 1.4);
    let q = r - t;
    // the hollow stays 1.6 below the crown
    let inner_top = (CROWN + 1.6 - t * SQRT_2).max(0.5);
    let rr = cfg.pick(0.42, 0.55);
    let rivets = (0..n).flat_map(|k| {
        let a = 360.0 * k as f64 / n as f64;
        [0.25_f64, 0.55].map(|t| ball(cfg, 0.0, (r + 0.6) * t.cos(), (r + 0.6) * t.sin(), rr, [1.0; 3], 12).rotate(0.0, 0.0, a))
    });
    let all = union(&[vec![outer, ribs, band], rivets.collect()].concat());
    &all - &turned(q, inner_top, -1.0)
}

/// Brass finial on the origin, about 9 high: a stem with a ball through a small gear.
pub fn finial(cfg: &Cfg) -> Manifold {
    let r = cfg.pick(0.75, 0.85);
    union(&[
        lathe(cfg, &[[0.0, -0.5], [CROWN, -0.5], [CROWN, 0.6], [1.2, 2.0], [r, 2.6], [r, 8.0], [0.0, 8.0]], 0.0, 0.0, 0.0, 32),
        ball(cfg, 0.0, 0.0, 3.4, 1.4, [1.0; 3], 24),
        Gear { c: [0.0, 0.0], n: 8, a: 22.5 }.solid(cfg, 1.0).scale(0.55, 0.8, 0.55).translate(0.0, 0.2, 7.0),
        ball(cfg, 0.0, 0.0, 9.6, 0.9, [1.0; 3], 16),
    ])
}

/// Round brick wall on the origin between two heights: outer radius r, bore q, joints outside.
pub fn drum(cfg: &Cfg, r: f64, q: f64, z0: f64, z1: f64) -> Manifold {
    let (len, course, g) = (cfg.pick(4.8, 6.4), cfg.pick(2.2, 3.0), cfg.pick(0.17, 0.25));
    let seg = cfg.seg(128);
    let n = (2.0 * PI * r / len).round() as usize;
    let mut cuts = vec![cyl(0.0, 0.0, z0 - 1.0, q, z1 - z0 + 2.0, seg)];
    let rows = ((z1 - z0) / course).round() as usize;
    for i in 0..rows {
        let (a, b) = (z0 + i as f64 * course, (z0 + (i + 1) as f64 * course).min(z1));
        if i > 0 {
            cuts.push(&cyl(0.0, 0.0, a - g, r + 1.0, 2.0 * g, seg) - &cyl(0.0, 0.0, a - 1.0, r - 0.35, 2.0, seg));
        }
        let turn = if i % 2 == 0 { 0.0 } else { 0.5 };
        cuts.extend((0..n).map(|k| bx(-g, g, -r - 1.0, -r + 0.35, a, b).rotate(0.0, 0.0, 360.0 * (k as f64 + turn) / n as f64)));
    }
    diff(&cyl(0.0, 0.0, z0, r, z1 - z0, seg), &cuts)
}

/// Riveted hoop round a drum of radius r between two heights, p proud, reaching `SINK` into it; the underside at 45 degrees.
pub fn hoop(cfg: &Cfg, r: f64, p: f64, z0: f64, z1: f64) -> Manifold {
    let n = (2.0 * PI * r / cfg.pick(3.4, 4.4)).round() as usize;
    let s = lathe(cfg, &[[r - SINK, z0 - SINK], [r + p, z0 + p], [r + p, z1], [r - SINK, z1]], 0.0, 0.0, 0.0, 128);
    let zm = (z0 + p + z1) / 2.0;
    let heads = (0..n).map(|k| rivet(cfg, 0.0, -r - p, zm, cfg.pick(0.42, 0.55)).rotate(0.0, 0.0, 360.0 * k as f64 / n as f64));
    union(&[vec![s], heads.collect()].concat())
}

/// A face-local part on a drum of radius r on the origin, turned by `ang` degrees from -Y toward +X.
pub fn on_drum(m: &Manifold, r: f64, ang: f64) -> Manifold {
    m.translate(0.0, -r, 0.0).rotate(0.0, 0.0, ang)
}

/// Round plug that sits in a bore of radius q below z, on the origin; it widens at 45 degrees to rest on the cut wall head.
pub fn round_plug(cfg: &Cfg, q: f64, z: f64) -> Manifold {
    let r = q - CLEAR;
    lathe(cfg, &[[0.0, z - SEAT], [r, z - SEAT], [r + SEAT, z], [r + SEAT, z + 0.02], [0.0, z + 0.02]], 0.0, 0.0, 0.0, 128)
}

/// Cutter for that plug in a wall head at z.
pub fn round_seat(cfg: &Cfg, q: f64, z: f64) -> Manifold {
    lathe(cfg, &[[0.0, z - SEAT], [q, z - SEAT], [q + SEAT + 0.5, z + 0.5], [0.0, z + 0.5]], 0.0, 0.0, 0.0, 128)
}

/// Gabled dormer over the middle u of a face, for a slope of 45 degrees or steeper that starts at the eaves z, 1.6 out of the
/// wall: a round window with a hood of copper. Face-local, `deep` into the roof.
pub fn dormer(cfg: &Cfg, u: f64, z: f64, deep: f64) -> Manifold {
    let house = |w: f64, z0: f64, y0: f64, y1: f64| {
        upright(&[[u - w, z0], [u + w, z0], [u + w, z + 8.0], [u, z + 8.0 + w], [u - w, z + 8.0]], y0, y1)
    };
    let block = &house(4.6, z + 1.2, -1.2, deep) - &house(3.4, z + 2.6, -5.0, -0.5);
    let zc = z + 6.9;
    let ring = &cyl_y(u, zc, 3.0, -1.4, 0.0, cfg.seg(40)) - &cyl_y(u, zc, 1.9, -3.0, -0.6, cfg.seg(40));
    let b = cfg.pick(0.4, 0.55);
    let cross = [bx(u - b, u + b, -1.1, 0.0, zc - 2.4, zc + 2.4), bx(u - 2.4, u + 2.4, -1.1, 0.0, zc - b, zc + b)];
    let heads = [[-4.0, 3.0], [4.0, 3.0], [-4.0, 7.6], [4.0, 7.6], [0.0, 11.8]].map(|[x, h]| rivet(cfg, u + x, -1.2, z + h, 0.45));
    union(&[vec![block, ring], cross.to_vec(), heads.to_vec()].concat())
}

/// Door leaf w x h, open against a wall: face-local to the inner side of the wall, standing on z = 0.
pub fn leaf(cfg: &Cfg, w: f64, h: f64, head: Head) -> Manifold {
    let (t, g, rr) = (1.6, cfg.pick(0.17, 0.25), cfg.pick(0.42, 0.55));
    let o = [0.0, 0.0, w, h];
    let zl = 0.76 * h;
    let light = |r: f64, y0: f64, y1: f64| match head {
        Head::Round => cyl_y(0.0, zl, r, y0, y1, cfg.seg(32)),
        Head::Flat => bx(-r, r, y0, y1, zl - r, zl + r),
        Head::Cut => cyl_y(0.0, zl, 1.15 * r, y0, y1, 6),
    };
    let mut cuts: Vec<Manifold> = [-0.25, 0.0, 0.25].iter().map(|q| bx(q * w - g, q * w + g, -t - 1.0, -t + 0.3, 0.8, 0.6 * h)).collect();
    cuts.push(light(2.2, -t - 2.0, -t + 0.7));
    let mut out = vec![diff(&outline(cfg, o, head, 0.0, -t, SINK), &cuts), &light(3.0, -t - 0.5, 0.0) - &light(2.2, -t - 2.0, -t + 0.7)];
    for z in [0.13 * h, 0.5 * h] {
        out.push(bx(-w / 2.0, w / 2.0, -t - 0.4, 0.0, z - 0.9, z + 0.9));
        out.extend([-0.36, -0.12, 0.12, 0.36].map(|q| rivet(cfg, q * w, -t - 0.4, z, rr)));
    }
    out.push(ball(cfg, 0.36 * w, -t - 0.4, 0.38 * h, 0.9, [1.0; 3], 16));
    union(&out)
}

/// Flight of n steps that climbs along +X from (0, 0) to (l, h), between y0 and y1; the underside runs parallel to it.
pub fn flight(l: f64, h: f64, n: usize, y0: f64, y1: f64) -> Manifold {
    let (run, rise) = (l / n as f64, h / n as f64);
    let mut p = vec![[0.0, -0.5], [run + 0.9 * l / h, -0.5], [l, h - rise - 1.4], [l, h]];
    for k in (0..n).rev() {
        p.push([k as f64 * run, (k + 1) as f64 * rise]);
        if k > 0 {
            p.push([k as f64 * run, k as f64 * rise]);
        }
    }
    upright(&p, y0, y1)
}

/// Iron railing along the points, `h` high, with a post at each point.
pub fn railing(cfg: &Cfg, pts: &[[f64; 3]], h: f64) -> Manifold {
    let r = cfg.pick(0.6, 0.7);
    let up = |p: &[f64; 3], z: f64| v(p[0], p[1], p[2] + z);
    let mut out: Vec<Manifold> = pts.iter().flat_map(|p| [rod(up(p, -0.6), up(p, h), r, 16), ball(cfg, p[0], p[1], p[2] + h, 1.05, [1.0; 3], 16)]).collect();
    for z in [0.5 * h, h - 0.2] {
        out.push(chain(&pts.iter().map(|p| up(p, z)).collect::<Vec<_>>(), &[r], 16));
    }
    union(&out)
}

/// Brick chimney 2a square on (x, y) with a copper pot; `smoke`: height of its curl of steam, 0 for none.
pub fn chimney(cfg: &Cfg, [x, y]: [f64; 2], a: f64, z0: f64, z1: f64, smoke: f64) -> Manifold {
    let r = [x - a, x + a, y - a, y + a];
    let mut cuts: Vec<Manifold> = FACES.map(|f| outer(&brick_joints(cfg, 2.0 * a, z0, z1 - 1.2), f, r)).to_vec();
    let q = 0.6 * a;
    cuts.push(cyl(x, y, z1 - 4.0, q - 0.7, 20.0, cfg.seg(32)));
    let cap = inset(r, -0.9);
    let pot = [[0.0, 1.1], [q + 0.4, 1.1], [q + 0.4, 1.6], [q + 0.1, 2.0], [q + 0.1, 3.4], [q + 0.6, 4.0], [q + 0.6, 4.8], [0.0, 4.8]];
    let stack = union(&[
        bx(r[0], r[1], r[2], r[3], z0, z1),
        frustum(&r, z1 - 0.9, &cap, z1),
        bx(cap[0], cap[1], cap[2], cap[3], z1 - 0.01, z1 + 1.2),
        lathe(cfg, &pot, x, y, z1, 40),
    ]);
    let m = diff(&stack, &cuts);
    if smoke > 0.0 { union(&[m, curl(cfg, v(x + q, y, z1 + 4.4), smoke, 0.0, 1.2)]) } else { m }
}

/// Round grating in the street that lets off steam.
pub fn vent(cfg: &Cfg, x: f64, y: f64, steam: f64) -> Manifold {
    let slots = [-1.0, 0.0, 1.0].map(|k| bx(x + 1.1 * k - 0.28, x + 1.1 * k + 0.28, y - 1.0, y + 1.0, GROUND + 0.1, 9.0));
    let grate = diff(&cyl(x, y, GROUND - 0.5, 2.1, 1.0, cfg.seg(40)), &slots);
    if steam > 0.0 { union(&[grate, curl(cfg, v(x, y, GROUND + 0.6), steam, 0.0, 1.0)]) } else { grate }
}

/// Street lamp h high on (x, y): a cast foot, a gear as collar, a glass globe under a copper hat.
pub fn lamp(cfg: &Cfg, x: f64, y: f64, h: f64) -> Manifold {
    let r = cfg.pick(0.85, 0.95);
    let z = h - 6.0;
    let prof = [
        [0.0, -0.5], [2.2, -0.5], [2.2, 0.8], [1.5, 1.6], [1.5, 4.0], [r, 5.0], [r, z - 1.2], [1.5, z - 0.4], [1.5, z + 0.3], [2.3, z + 1.4],
        [2.5, z + 2.6], [2.3, z + 3.7], [2.8, z + 4.2], [2.8, z + 4.6], [0.7, z + 6.0], [0.0, z + 6.0],
    ];
    let gear = Gear { c: [0.0, 0.0], n: 8, a: 0.0 }.solid(cfg, 1.0).rotate(-90.0, 0.0, 0.0).scale(0.55, 0.55, 1.0);
    let ring = torus(2.5, cfg.pick(0.35, 0.5), 12, cfg.seg(32)).translate(0.0, 0.0, z + 2.6);
    union(&[lathe(cfg, &prof, 0.0, 0.0, 0.0, 32), gear.translate(0.0, 0.0, z - 3.5), ring]).translate(x, y, GROUND)
}

/// Rack: an upright toothed bar on a wall between two heights, in mesh with the gears of the town.
pub fn rack(x: f64, z0: f64, z1: f64) -> Manifold {
    let mut out = vec![bx(x - 1.2, x + 1.2, -0.7, SINK, z0, z1)];
    out.extend(arange(z0 + 1.0, z1 - 1.6, PI).into_iter().map(|z| {
        hull(&[bx(x - 1.2, x + 1.2, -0.7, 0.0, z, z + 1.7), bx(x - 1.2, x + 1.2, -1.6, 0.0, z + 0.35, z + 1.35)])
    }));
    union(&out)
}

/// Great clock dial of radius r (12 or more) on a wall: riveted rim, minute ring, twelve marks, hands with rings (degrees from +X
/// toward +Z), a gear on the axle.
pub fn great_dial(cfg: &Cfg, x: f64, z: f64, r: f64, hands: [f64; 2]) -> Manifold {
    let seg = cfg.seg(128);
    let turn = |m: Manifold, a: f64| m.rotate(0.0, -a, 0.0).translate(x, 0.0, z);
    let ring = |a: f64, b: f64, y: f64| &cyl_y(x, z, a, y, 0.0, seg) - &cyl_y(x, z, b, y - 1.0, 1.0, seg);
    let mut out = vec![cyl_y(x, z, r, -0.7, SINK, seg), ring(r, r - 1.7, -1.7), ring(r - 5.4, r - 6.3, -1.3)];
    for k in 0..12 {
        let w = if k % 3 == 0 { 0.95 } else { 0.5 };
        out.push(turn(bx(r - 4.9, r - 2.3, -1.4, 0.0, -w, w), 30.0 * k as f64));
        let (s, c) = (PI * (k as f64 + 0.5) / 6.0).sin_cos();
        out.push(rivet(cfg, x + (r - 0.85) * c, -1.7, z + (r - 0.85) * s, 0.55));
    }
    // hands: a blade, a ring, a point
    for (a, l, w) in [(hands[0], r - 6.6, 0.75), (hands[1], r - 2.6, 0.55)] {
        let hole = cyl_y(0.6 * l, 0.0, 1.5 - cfg.pick(0.65, 0.8), -9.0, 9.0, 24);
        let blade = union(&[bx(-2.4, l - 1.4, -2.2, -0.5, -w, w), cyl_y(0.6 * l, 0.0, 1.5, -2.2, -0.5, 24)]);
        out.push(turn(union(&[&blade - &hole, upright(&[[l - 1.5, -w], [l, -0.3], [l, 0.3], [l - 1.5, w]], -2.2, -0.5)]), a));
    }
    out.push(Gear { c: [0.0, 0.0], n: 8, a: hands[0] }.solid(cfg, 1.4).scale(0.62, 1.0, 0.62).translate(x, -1.4, z));
    union(&out)
}

/// Clockwork doorman on the origin, 30 tall, looking toward -Y: he lifts his hat and holds out a tray with a letter.
pub fn doorman(cfg: &Cfg) -> Manifold {
    let r = cfg.pick(0.9, 1.0);
    let body = [[0.0, 8.0], [2.4, 8.0], [3.7, 10.2], [4.1, 14.5], [3.6, 18.0], [1.9, 19.6], [0.0, 19.6]];
    let head = [[0.0, 20.4], [1.8, 20.4], [2.2, 21.4], [2.2, 24.6], [1.4, 26.0], [0.0, 26.0]];
    let hat = [[0.0, 25.2], [2.4, 25.2], [3.3, 25.9], [3.3, 26.5], [2.1, 26.7], [2.3, 30.0], [0.0, 30.0]];
    let mut out: Vec<Manifold> = [&body[..], &head, &hat].map(|p| lathe(cfg, p, 0.0, 0.0, 0.0, 40)).to_vec();
    out.extend([
        cyl(0.0, 0.0, 19.0, 1.2, 2.0, cfg.seg(20)),
        torus(3.95, cfg.pick(0.45, 0.55), 12, cfg.seg(48)).translate(0.0, 0.0, 12.0),
        gauge(cfg, 0.0, -3.5, 15.6, 1.9, 50.0),
        wind_key(cfg, v(0.0, 3.7, 14.0)).translate(0.0, 0.0, 0.0),
        // hat band
        torus(2.15, cfg.pick(0.4, 0.5), 12, cfg.seg(32)).translate(0.0, 0.0, 27.2),
    ]);
    for s in [-1.0, 1.0] {
        out.push(hull(&[bx(1.7 * s - 1.2, 1.7 * s + 1.2, -2.9, 1.3, -0.3, 0.6), bx(1.7 * s - 0.9, 1.7 * s + 0.9, -1.6, 1.0, 0.6, 1.6)]));
        out.push(chain(&[v(1.7 * s, 0.0, 0.9), v(1.8 * s, -0.4, 4.8), v(1.5 * s, 0.0, 9.0)], &[r], 20));
        out.push(ball(cfg, 1.8 * s, -0.4, 4.8, 1.35, [1.0; 3], 20));
        out.push(ball(cfg, 4.0 * s, 0.0, 17.0, 1.6, [1.0; 3], 24));
        // eyes and a mustache of brass
        out.push(ball(cfg, 0.85 * s, -2.0, 23.7, 0.65, [1.0, 0.8, 1.0], 16));
        out.push(chain(&[v(0.0, -2.1, 22.0), v(1.3 * s, -2.1, 21.7), v(2.4 * s, -1.6, 22.5)], &[0.5, 0.55, cfg.pick(0.35, 0.5)], 12));
    }
    out.extend([
        chain(&[v(4.0, 0.0, 17.0), v(5.2, -0.4, 13.0), v(4.8, -4.6, 12.4)], &[r], 20),
        ball(cfg, 5.2, -0.4, 13.0, 1.2, [1.0; 3], 20),
        ball(cfg, 4.8, -4.6, 12.6, 1.2, [1.0; 3], 20),
        cyl(4.8, -6.0, 13.0, 3.0, 0.9, cfg.seg(40)),
        bx(-1.4, 1.4, -1.0, 1.0, 0.0, 0.8).rotate(0.0, 0.0, 20.0).translate(4.8, -6.4, 13.7),
        chain(&[v(-4.0, 0.0, 17.0), v(-7.2, -0.6, 19.6), v(-3.4, -0.8, 25.4)], &[r], 20),
        ball(cfg, -7.2, -0.6, 19.6, 1.2, [1.0; 3], 20),
        ball(cfg, -3.2, -0.8, 25.7, 1.15, [1.0; 3], 20),
    ]);
    union(&out)
}

/// Pipes up a wall in front of its face: a riser at x with a flange every storey half, bent into the wall at both ends.
pub fn riser(cfg: &Cfg, x: f64, z0: f64, z1: f64) -> Manifold {
    pipe(cfg, &[v(x, 0.3, z0), v(x, -1.7, z0 + 2.0), v(x, -1.7, z1 - 2.0), v(x, 0.3, z1)], 1.0, &[(1, 0.12), (1, 0.5), (1, 0.88)])
}

/// For the tests of the buildings: each piece is one body, and no piece cuts into another, at both print targets.
#[cfg(test)]
pub fn check_pieces(build: fn(&Cfg) -> crate::Result<crate::Built>) {
    for fdm in [false, true] {
        let built = build(&Cfg { draft: true, fdm, ..Cfg::default() }).unwrap();
        for (name, m) in &built.pieces {
            let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
            assert_eq!(bodies, 1, "{name}, fdm {fdm}: loose parts");
        }
        let pieces: Vec<_> = built.pieces.iter().map(|(name, m)| (*name, m)).collect();
        let shared = crate::check::overlaps(&pieces);
        assert!(shared.is_empty(), "fdm {fdm}: {shared:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Each part is one closed body within the expected box, at both print targets.
    #[test]
    fn parts_are_one_body() {
        let mut wrong = Vec::new();
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let r = [-14.0, 14.0, -10.0, 10.0];
            let mut room = Storey::new(r, [1.5, 3.4, 40.0]);
            room.faces[0].door(cfg, [-4.0, 3.4, 12.0, 30.4], Head::Cut).window(cfg, [7.5, 14.0, 6.0, 12.0], Head::Round, true);
            room.faces[2].door(cfg, [0.0, 3.4, 12.0, 30.4], Head::Flat);
            room.faces[3].porthole(cfg, 0.0, 20.0, 4.0).add([riser(cfg, 7.0, 8.0, 34.0), rack(-6.5, 8.0, 34.0)]);
            let mut side = Mansard::new(r, 40.0, 7.0, 6.0);
            side.over[0] = 0.0;
            let [curb, cut, bars] = skylight(cfg, 0.0, 0.0, 48.6, [8.0, 5.0], 5.0);
            let lit = union(&[diff(&Mansard::new(r, 40.0, 7.0, 6.0).solid(cfg, &[curb]), &[cut]), bars]);
            let turned = |z: f64, m: Manifold| union(&[m, cyl(0.0, 0.0, z, 3.0, 1.0, 32)]);
            let wall = |m: Manifold, z0: f64, z1: f64| &m + &bx(-20.0, 20.0, 0.0, 2.4, z0, z1);
            let parts = [
                ("storey", room.solid(cfg), [-15.4, -14.0, 1.5], [17.4, 11.0, 40.0]),
                ("mansard", side.solid(cfg, &[]), [-14.1, -12.6, 38.2], [16.6, 12.6, 49.2]),
                ("lit mansard", lit, [-16.6, -12.6, 38.2], [16.6, 12.6, 50.7]),
                ("partition", partition(cfg, [-1.2, 1.2, -9.0, 9.0], 3.0, 38.0), [-1.2, -9.0, 3.0], [1.2, 9.0, 38.0]),
                ("dome", dome(cfg, 12.6, 1.8, 8), [-13.8, -13.8, 0.0], [13.8, 13.8, 16.1]),
                ("finial", finial(cfg), [-2.7, -2.7, -0.5], [2.7, 2.7, 10.6]),
                ("drum", drum(cfg, 12.6, 10.2, 2.0, 30.0), [-12.6, -12.6, 2.0], [12.6, 12.6, 30.0]),
                ("hoop", hoop(cfg, 12.6, 0.8, 2.0, 5.0), [-14.0, -14.0, 1.5], [14.0, 14.0, 5.0]),
                ("dormer", dormer(cfg, 1.0, 2.0, 7.0), [-3.6, -1.6, 3.2], [5.6, 7.0, 14.6]),
                ("round plug", round_plug(cfg, 10.0, 5.0), [-11.5, -11.5, 3.2], [11.5, 11.5, 5.1]),
                ("leaf", leaf(cfg, 11.0, 29.0, Head::Cut), [-5.6, -2.9, 0.0], [5.6, 0.5, 29.0]),
                ("round leaf", leaf(cfg, 11.0, 29.0, Head::Round), [-5.6, -2.9, 0.0], [5.6, 0.5, 29.0]),
                ("flight", flight(26.0, 36.4, 12, 0.0, 4.0), [0.0, 0.0, -0.5], [26.0, 4.0, 36.4]),
                ("railing", railing(cfg, &[[0.0, 0.0, 0.0], [6.0, 0.0, 4.0], [12.0, 0.0, 8.0]], 9.0), [-1.1, -1.1, -0.8], [13.1, 1.1, 18.1]),
                ("chimney", chimney(cfg, [0.0, 0.0], 3.6, 0.0, 20.0, 8.0), [-4.6, -4.6, 0.0], [12.0, 4.6, 36.0]),
                ("vent", vent(cfg, 0.0, 0.0, 7.0), [-9.0, -3.0, 1.3], [9.0, 3.0, 13.0]),
                ("lamp", lamp(cfg, 0.0, 0.0, 30.0), [-3.1, -3.1, 1.5], [3.1, 3.1, 32.0]),
                ("great dial", great_dial(cfg, 0.0, 0.0, 14.0, [150.0, 60.0]), [-14.0, -3.8, -14.0], [14.0, 0.5, 14.0]),
                ("doorman", doorman(cfg), [-8.5, -9.1, -0.3], [8.0, 6.2, 30.1]),
                ("riser", wall(riser(cfg, 0.0, 0.0, 20.0), 0.0, 20.0), [-20.0, -3.4, -1.0], [20.0, 2.4, 21.0]),
                ("crowned dome", turned(12.6 * SQRT_2 - 3.0, dome(cfg, 12.6, 1.8, 8)), [-13.8, -13.8, 0.0], [13.8, 13.8, 16.5]),
            ];
            for (name, m, low, high) in parts {
                m.status().unwrap();
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                let b = bounds(&m);
                if bodies != 1 || !(0..3).all(|i| b[i] > low[i] - 0.02 && b[i + 3] < high[i] + 0.02) {
                    wrong.push(format!("{name}, fdm {fdm}: {bodies} bodies, {b:.2?}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// A roof lifts off the walls it stands on: nothing but touching faces in common.
    #[test]
    fn roof_fits_the_walls() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let r = [-14.0, 14.0, -10.0, 10.0];
            let (walls, roof) = (Storey::new(r, [1.5, 3.4, 40.0]).solid(cfg), Mansard::new(r, 40.0, 12.0, 11.6).solid(cfg, &[]));
            let shared = crate::check::overlaps(&[("walls", &walls), ("roof", &roof)]);
            assert!(shared.is_empty(), "fdm {fdm}: {shared:?}");
        }
    }
}

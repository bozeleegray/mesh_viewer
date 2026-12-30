//! Sauna Hut (2x1). Pieces: base, roof.
//!
//! Detail pass (#2544): a snowman takes a sauna. He leans back on the lower bench in a felt hat, blissful, and melts: an eye and a
//! button have slid down and his carrot droops. Two hares want that carrot. One pours more water on the stones, the other waits
//! below with a napkin round its neck. A leveret that came for the sauna lies on a towel with a cloth over its eyes.
use crate::geom::{M3, V3, rot, v};
use crate::kits::arctic_village::snow_cap;
use crate::kits::arctic_walls::{G, H, LP, LR, LX, TW, inner_log_lines, logs_x, logs_y, snow_roof};
use crate::kits::desert::{lip, lip_gap};
use crate::kits::place::Local;
use crate::kits::village::{arange, bx, cone, cyl, cyl_x, diff, hull, rod, solid, sphere, union};
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::rng::Rng;
use crate::sdf::{Field, Op, Ring, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// outer wall half sizes
const SX: f64 = 23.6;
/// outer wall half sizes
const SY: f64 = 10.4;
/// inner faces (21.2, 8.0)
const SIX: f64 = SX - TW;
/// inner faces (21.2, 8.0)
const SIY: f64 = SY - TW;
/// floor top
const FL: f64 = SNOW + 0.8;
/// wall top
const SZT: f64 = FL + 33.0;
/// door opening
const DX0: f64 = -19.0;
/// door opening
const DX1: f64 = -10.0;
/// door opening
const DZ: f64 = FL + 30.5;
/// bench x range
const BX0: f64 = -17.0;
/// bench x range
const BX1: f64 = 6.0;
/// stove footprint (to the back and right walls)
const STX0: f64 = 9.6;
/// stove footprint (to the back and right walls)
const STX1: f64 = SIX;
/// stove footprint (to the back and right walls)
const STY0: f64 = 1.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 205;
    let mut rng = Rng::new(seed);
    let base = sauna_base(cfg, &mut rng);
    let (rise, e) = (6.0, 2.0);
    let ry = H - 0.2;
    let top = |y: f64| SZT + e + rise * (1.0 - y.abs() / ry);
    let (vx, vy, vw) = (15.0, 4.6, 4.4);
    let zv = top(vy + vw / 2.0) - 0.5;
    let mut vent = bx(vx - vw / 2.0, vx + vw / 2.0, vy - vw / 2.0, vy + vw / 2.0, zv, top(vy - vw / 2.0) + 3.6);
    if !cfg.fdm {
        vent = diff(
            &vent,
            &arange(zv + 1.4, top(vy - vw / 2.0) + 3.2, 1.3)
                .into_iter()
                .map(|z| {
                    &bx(vx - vw / 2.0 - 0.1, vx + vw / 2.0 + 0.1, vy - vw / 2.0 - 0.1, vy + vw / 2.0 + 0.1, z - 0.17, z + 0.17)
                        - &bx(
                            vx - vw / 2.0 + 0.3,
                            vx + vw / 2.0 - 0.3,
                            vy - vw / 2.0 + 0.3,
                            vy + vw / 2.0 - 0.3,
                            z - 1.0,
                            z + 1.0,
                        )
                })
                .collect::<Vec<_>>(),
        );
    }
    let vent = diff(&vent, &[bx(vx - 1.0, vx + 1.0, vy - 1.0, vy + 1.0, top(vy - vw / 2.0) + 1.6, top(vy - vw / 2.0) + 5.0)]);
    let cap = &snow_cap(cfg, vx, vy, top(vy - vw / 2.0) + 3.5, vw / 2.0 + 0.3, vw / 2.0 + 0.3, 0.8)
        - &cyl(vx, vy, 0.0, 1.0, 100.0, cfg.seg(16));
    let roof =
        snow_roof(cfg, G - 0.85, ry, SZT, rise, &mut rng, e, &[lip(cfg, -SIX, SIX, -SIY, SIY, SZT, lip_gap(cfg))], &[vent, cap]);
    Ok(Built { pieces: vec![("base", base), ("roof", roof)], info: Vec::new() })
}

/// Log courses on all four outer faces of a hx x hy rectangle, notched corners: long-wall and
/// end-wall courses are offset half a pitch so the log ends interleave, and run LX past the corners.
fn log_ring(cfg: &Cfg, hx: f64, hy: f64, z0: f64, z1: f64) -> Manifold {
    union(&[
        logs_x(cfg, -hx - LX, hx + LX, -hy, -1.0, z0, z1, 0.0),
        logs_x(cfg, -hx - LX, hx + LX, hy, 1.0, z0, z1, 0.0),
        logs_y(cfg, -hy - LX, hy + LX, -hx, -1.0, z0, z1, LP / 2.0),
        logs_y(cfg, -hy - LX, hy + LX, hx, 1.0, z0, z1, LP / 2.0),
    ])
}

fn stone(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, rng: &mut Rng) -> Manifold {
    // all offsets are drawn before the radii
    let offsets: [V3; 4] = std::array::from_fn(|_| rng.normal3(0.0, r * 0.25));
    hull(&offsets.map(|o| sphere(r * rng.uniform(0.6, 0.85), cfg.seg(16)).translate(x + o[0], y + o[1], z + o[2])))
}

/// Fieldstone stove in the back-right corner: a rubble core with fitted stones on the free faces,
/// a fire mouth with two logs, and a heap of sauna stones on top.
fn stove(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let z1 = FL + 8.5;
    let core = bx(STX0 + 0.6, STX1 + 0.2, STY0 + 0.6, SIY + 0.2, FL - 0.2, z1);
    let mut parts = Vec::new();
    // coursed stones on the front and left faces
    for z in arange(FL + 1.2, z1 - 0.6, 2.4) {
        for x in arange(STX0 + 1.4 + rng.uniform(-0.3, 0.3), STX1 - 0.8, 2.6) {
            parts.push(stone(cfg, x, STY0 + 1.1, z, 1.35, rng));
        }
        for y in arange(STY0 + 2.4 + rng.uniform(-0.3, 0.3), SIY - 0.6, 2.6) {
            parts.push(stone(cfg, STX0 + 1.1, y, z, 1.35, rng));
        }
    }
    let stove = union(&[vec![core], parts].concat());
    let mx = (STX0 + STX1) / 2.0;
    let mouth = bx(mx - 2.0, mx + 2.0, STY0 - 2.0, STY0 + 3.6, FL + 0.1, FL + 3.6);
    let stove = &stove - &mouth;
    let mut adds = vec![stove];
    let lr = cfg.pick(0.6, 0.7);
    // logs in the fire mouth
    for [dx, dz] in [[-0.8, 0.0], [0.9, 0.0]] {
        adds.push(rod(
            v(mx + dx, STY0 + 0.8, FL + lr - 0.05 + dz),
            v(mx + dx * 0.6, STY0 + 3.6, FL + lr - 0.05 + dz),
            lr,
            cfg.seg(12),
        ));
    }
    // lintel stone
    adds.push(bx(mx - 2.6, mx + 2.6, STY0 - 0.2, STY0 + 0.9, FL + 3.6, FL + 4.6));
    let (hx, hy) = ((STX1 - STX0) / 2.0 - 1.2, (SIY - STY0) / 2.0 - 1.2);
    adds.push(
        &sphere(1.0, cfg.seg(32)).scale(hx, hy, 1.6).translate((STX0 + STX1) / 2.0, (STY0 + SIY) / 2.0, z1 - 0.1)
            ^ &bx(STX0, STX1, STY0, SIY, z1 - 0.2, z1 + 3.0),
    );
    // sauna stones heaped on top
    for _ in 0..16 {
        let x = rng.uniform(STX0 + 1.8, STX1 - 1.4);
        let y = rng.uniform(STY0 + 1.8, SIY - 1.4);
        let r = rng.uniform(0.9, 1.3);
        let dome = 1.6 * (1.0 - ((x - (STX0 + STX1) / 2.0) / 7.0).powi(2) - ((y - (STY0 + SIY) / 2.0) / 5.0).powi(2));
        adds.push(sphere(r, cfg.seg(14)).scale(1.0, 1.0, 0.8).translate(x, y, z1 + dome.max(0.0) * 0.8 + r * 0.1));
    }
    union(&adds)
}

/// Two-tier plank bench along the back wall, skirted to the floor, with a birch whisk.
fn benches(cfg: &Cfg) -> Manifold {
    let lo = bx(BX0, BX1, SIY - 7.6, SIY + 0.1, FL - 0.2, FL + 7.0);
    let hi = bx(BX0, BX1, SIY - 3.6, SIY + 0.1, FL - 0.2, FL + 13.0);
    let mut cuts = Vec::new();
    if !cfg.fdm {
        // seat planks
        for y in arange(SIY - 7.6 + 1.3, SIY - 3.7, 1.3) {
            cuts.push(bx(BX0 - 0.1, BX1 + 0.1, y - 0.15, y + 0.15, FL + 6.7, FL + 7.5));
        }
        for y in arange(SIY - 3.6 + 1.2, SIY - 0.1, 1.2) {
            cuts.push(bx(BX0 - 0.1, BX1 + 0.1, y - 0.15, y + 0.15, FL + 12.7, FL + 13.5));
        }
        // vertical skirt boards
        for x in arange(BX0 + 2.6, BX1 - 0.5, 2.6) {
            cuts.push(bx(x - 0.15, x + 0.15, SIY - 7.9, SIY - 7.3, FL + 0.4, FL + 6.6));
            cuts.push(bx(x - 0.15, x + 0.15, SIY - 3.9, SIY - 3.3, FL + 7.4, FL + 12.6));
        }
    }
    let mut parts = vec![diff(&union(&[lo, hi]), &cuts)];
    // nosing strips along both bench fronts
    let nw = cfg.fdm_min(1.0, 1.1);
    parts.push(bx(BX0, BX1, SIY - 7.6 - 0.5, SIY - 7.6 + 0.6, FL + 7.0 - nw, FL + 7.0 + 0.2));
    parts.push(bx(BX0, BX1, SIY - 3.6 - 0.5, SIY - 3.6 + 0.6, FL + 13.0 - nw, FL + 13.0 + 0.2));
    // birch whisk on the upper bench: a twig bundle with a bound handle and a leafy head
    let z = FL + 13.0;
    let hr = cfg.pick(0.55, 0.6);
    parts.push(rod(v(-12.0, SIY - 1.8, z + hr - 0.1), v(-8.4, SIY - 1.8, z + hr - 0.1), hr, cfg.seg(12)));
    parts.push(cyl_x(SIY - 1.8, z + hr - 0.1, hr + 0.35, -9.6, -8.8, cfg.seg(16)));
    let head = sphere(1.0, cfg.seg(24)).scale(3.4, 1.6, 0.9).translate(-5.6, SIY - 1.8, z + 0.7);
    parts.push(head);
    if !cfg.fdm {
        for dy in [-0.9, 0.0, 0.9] {
            parts.push(sphere(1.0, cfg.seg(16)).scale(1.1, 0.7, 0.45).translate(-3.4, SIY - 1.8 + dy, z + 1.0));
        }
    }
    union(&parts)
}

/// Stave bucket of water with two hoops; a hare has the ladle.
fn bucket(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let (r, h) = (2.2, 3.6);
    let wt = cfg.pick(0.7, 1.1);
    let tub = &cone(x, y, FL - 0.1, r * 0.85, r, h, cfg.seg(32)) - &cone(x, y, FL + 0.7, r * 0.85 - wt, r - wt, h, cfg.seg(32));
    let water = cone(x, y, FL + 0.5, r * 0.85 - wt + 0.05, r - wt - 0.15, h - 1.3, cfg.seg(32));
    let bh = cfg.fdm_min(0.6, 1.1);
    let hoops = [0.5, h - bh - 0.4]
        .into_iter()
        .map(|hh| {
            &cyl(x, y, FL + hh, r * (0.85 + 0.15 * hh / h) + 0.25, bh, cfg.seg(32))
                - &cyl(x, y, FL + hh - 1.0, r * 0.85 - wt + 0.1, bh + 2.0, cfg.seg(32))
        })
        .collect::<Vec<_>>();
    union(&[vec![tub, water], hoops].concat())
}

/// Plank door standing open inward, hinged at the left jamb, flat against nothing: it stands at
/// right angles to the front wall.
fn door_leaf(cfg: &Cfg) -> Manifold {
    let lt = cfg.pick(1.2, 1.4);
    let x0 = DX0 + 0.2;
    let (y0, y1) = (-SIY - 0.1, -SIY + (DX1 - DX0) - 0.4);
    let mut leaf = bx(x0, x0 + lt, y0, y1, FL - 0.2, DZ - 0.6);
    if !cfg.fdm {
        leaf = diff(
            &leaf,
            &arange(y0 + 2.2, y1 - 0.5, 2.2)
                .into_iter()
                .map(|y| bx(x0 + lt - 0.3, x0 + lt + 0.1, y - 0.17, y + 0.17, FL + 0.3, DZ - 1.0))
                .collect::<Vec<_>>(),
        );
    }
    let bw = cfg.fdm_min(1.2, 1.2);
    let mut parts = vec![leaf];
    // ledges on the inner face
    for z in [FL + 4.0, DZ - 6.0] {
        parts.push(bx(x0 + lt - 0.05, x0 + lt + cfg.pick(0.6, 0.9), y0 + 0.6, y1 - 0.6, z, z + bw));
    }
    parts.push(rod(v(x0 + lt + 0.6, y1 - 1.6, FL + 14.0), v(x0 + lt + 0.6, y1 - 1.6, FL + 17.0), cfg.r_haft(0.45), cfg.seg(12)));
    parts.push(bx(x0 + lt - 0.05, x0 + lt + 0.7, y1 - 2.1, y1 - 1.1, FL + 13.6, FL + 14.4));
    parts.push(bx(x0 + lt - 0.05, x0 + lt + 0.7, y1 - 2.1, y1 - 1.1, FL + 16.6, FL + 17.4));
    union(&parts)
}

fn sauna_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let keep = bx(-SX - LX - 0.3, SX + LX + 0.3, -SY - 2.0, SY + LX + 0.3, 0.0, 60.0);
    let mut parts = vec![snow_plate(cfg, G, rng, &keep, 2, 0, Some(H))];
    let z0 = SNOW - 0.4;
    let shell = &bx(-SX, SX, -SY, SY, z0, SZT) - &bx(-SIX, SIX, -SIY, SIY, FL, SZT + 1.0);
    let logs = log_ring(cfg, SX, SY, z0, SZT);
    let door = bx(DX0, DX1, -SY - 2.0, -SIY + 0.5, FL, DZ);
    let vent = bx(SX - 4.0, SX + 3.0, -2.0, 2.0, FL + 19.0, FL + 23.0);
    let lines = inner_log_lines(
        cfg,
        &[("x", -SIY, 1, -SIX, SIX), ("x", SIY, -1, -SIX, SIX), ("y", -SIX, 1, -SIY, SIY), ("y", SIX, -1, -SIY, SIY)],
        FL,
        SZT,
    );
    let mut walls = diff(&union(&[shell, logs]), &[vec![door, vent], lines].concat());
    // floor planks
    if !cfg.fdm {
        walls = diff(
            &walls,
            &arange(-SIY + 2.6, SIY - 0.5, 2.6)
                .into_iter()
                .map(|y| bx(-SIX, SIX, y - 0.15, y + 0.15, FL - 0.3, FL + 0.1))
                .collect::<Vec<_>>(),
        );
    }
    parts.push(walls);
    // door frame (jambs and lintel cover the log ends) and a step log
    let jw = 1.2;
    let (jy0, jy1) = (-SY - 1.0, -SIY);
    parts.extend([
        bx(DX0 - jw, DX0, jy0, jy1, FL - 0.4, DZ + 1.4),
        bx(DX1, DX1 + jw, jy0, jy1, FL - 0.4, DZ + 1.4),
        bx(DX0 - jw, DX1 + jw, jy0, jy1, DZ, DZ + 1.4),
    ]);
    parts.push(cyl_x(-SY - 1.2, SNOW + 0.5, 0.9, DX0 - 0.6, DX1 + 0.6, cfg.seg(16)));
    parts.push(snow_cap(cfg, DX1 + 0.2, -SY - 1.2, SNOW + 1.2, 1.4, 0.6, 0.5));
    // vent frame
    let vw = cfg.fdm_min(0.8, 1.0);
    parts.push(
        &bx(SX - 0.4, SX + 1.0, -2.0 - vw, 2.0 + vw, FL + 19.0 - vw, FL + 23.0 + vw)
            - &bx(SX - 1.0, SX + 2.0, -2.0, 2.0, FL + 19.0, FL + 23.0),
    );
    parts.extend([door_leaf(cfg), benches(cfg), stove(cfg, rng), bucket(cfg, 6.6, -5.2)]);
    // the guests
    parts.extend([log_seat(cfg), hat_and_scarf(cfg)]);
    parts.extend([snowman(cfg), pouring_hare(cfg), waiting_hare(cfg), leveret(cfg), steam()].map(|o| solid(Field::from_ops(&o, cfg.vox(0.1), 0.6))));
    // snow caps on the projecting log ends at the four corners (top course)
    let zc = z0 + LR + LP * (((SZT - z0 - 2.0 * LR) / LP).floor() as i64) as f64 + LR;
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            parts.push(snow_cap(cfg, sx * (SX + 0.6), sy * (SY - 0.4), zc - 0.4, 0.9, 1.2, 0.6));
        }
    }
    // lip for the roof
    parts.push(lip(cfg, -SIX, SIX, -SIY, SIY, SZT, 0.0));
    &union(&parts) ^ &bx(-G, G, -H, H, 0.0, 200.0)
}

/// The snowman on the lower bench, leaning against the upper one, and the meltwater that runs off the bench.
fn snowman(cfg: &Cfg) -> Vec<Op> {
    // the seat is z = 0, the floor z = -7, the edge of the upper bench y = 1.3, z = 6.2
    let k = Local::new(v(1.6, 2.6, FL + 7.0), M3::ID, 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 2.5], [3.5, 3.3, 2.9]), 0.0),
        add(k.ell([0.0, 0.0, 0.3], [4.2, 3.1, 0.85]), 0.5),
        add(k.ell([-0.1, 0.1, 6.2], [2.6, 2.4, 2.2]), 0.45),
        // puddle on the floor
        add(k.ell([0.0, -4.0, -7.0], [3.6, 2.4, 0.5]), 0.0),
    ];
    // rivulets over the nosing and down the skirt; the first and the third reach the puddle
    let r = cfg.pick(0.45, 0.55);
    for (x, z) in [(-1.9, -6.9), (-0.5, -4.2), (0.9, -6.9), (2.3, -3.2)] {
        o.push(add(k.tube(&[[x, -1.9, 0.6], [x, -2.75, 0.1], [x + 0.1, -2.75, -1.1], [x, -2.3, -2.1], [x + 0.1, -2.25, z]], &[r]), 0.15));
        if z > -6.0 {
            o.push(add(k.ell([x + 0.1, -2.3, z], [r + 0.15, r + 0.1, r + 0.35]), 0.1));
        }
    }
    // arms of twigs, laid along the edge of the upper bench
    let r = cfg.r_haft(0.45);
    for s in [-1.0, 1.0] {
        o.push(add(k.tube(&[[1.9 * s, 0.3, 6.9], [2.9 * s, 1.0, 6.75], [3.8 * s, 2.0, 6.5]], &[r]), 0.12));
        o.push(add(k.cone([3.5 * s, 1.7, 6.55], [3.7 * s, 3.0, 6.45], r, cfg.pick(0.35, 0.5)), 0.08));
        o.push(add(k.cone([3.5 * s, 1.7, 6.55], [4.3 * s, 2.4, 6.45], r, cfg.pick(0.35, 0.5)), 0.08));
    }
    // buttons of coal: the lowest has slid onto his belly
    let lump = cfg.pick(0.38, 0.5);
    for q in [[0.0, -1.98, 7.3], [-0.05, -2.3, 6.2], [0.5, -3.1, 3.4]] {
        o.push(add(k.sphere(q, lump), 0.03));
    }
    // head, leaning to one side
    let h = Local::new(k.p(0.25, -0.1, 9.9), rot(-4.0, 9.0, 0.0), 1.0);
    o.extend([
        add(h.ell([0.0; 3], [2.0, 1.95, 1.9]), 0.3),
        // felt hat
        add(h.ell([0.0, 0.1, 1.2], [2.3, 2.2, cfg.pick(0.38, 0.5)]), 0.08),
        add(h.ell([0.0, 0.1, 1.5], [1.6, 1.55, 1.9]), 0.12),
        add(h.sphere([0.0, 0.1, 3.4], 0.42), 0.12),
    ]);
    if !cfg.fdm {
        // the track of the eye that has slid, seam of the hat
        o.push(sub(h.tube(&[[0.72, -1.78, 0.6], [0.74, -1.88, 0.2]], &[0.2]), 0.05));
        o.push(sub(h.tube(&[[0.0, -1.42, 1.8], [0.0, -1.2, 2.5], [0.0, -0.6, 3.15]], &[0.13]), 0.04));
    }
    o.push(add(h.sphere([-0.72, -1.72, 0.5], lump), 0.03));
    o.push(add(h.sphere([0.74, -1.82, 0.08], lump), 0.03));
    // smile
    if cfg.fdm {
        o.push(sub(h.tube(&[[-1.1, -1.6, -0.55], [0.0, -1.68, -1.15], [1.1, -1.6, -0.6]], &[0.28]), 0.03));
    } else {
        for [x, y, z] in [[-1.2, -1.48, -0.42], [-0.65, -1.58, -0.9], [0.0, -1.57, -1.12], [0.65, -1.58, -0.9], [1.25, -1.43, -0.5]] {
            o.push(add(h.sphere([x, y, z], 0.26), 0.02));
        }
    }
    // the carrot
    let nose = [[-0.05, -1.7, 0.05], [-0.05, -2.9, -0.05], [0.0, -3.8, -0.6], [0.05, -4.2, -1.5]];
    o.push(add(h.tube(&nose, &[0.62, 0.56, 0.46, cfg.pick(0.32, 0.5)]), 0.05));
    if !cfg.fdm {
        for (y, z, r) in [(-2.35, 0.0, 0.62), (-3.0, -0.1, 0.57)] {
            o.push(sub(Ring(h.p(-0.05, y, z), h.dir(0.0, -1.0, -0.12), r, 0.09), 0.03));
        }
    }
    o
}

/// Hare standing on its hind legs on z = 0, facing -Y, 9.5 mm high to the tips of its ears. `nod`: degrees the nose points down;
/// `hands`: where its forepaws are, right (-X) first, in the frame k.
fn hare(cfg: &Cfg, k: &Local, nod: f64, hands: [[f64; 3]; 2]) -> Vec<Op> {
    let mut o = vec![
        add(k.cone([0.0, 0.5, 1.9], [0.0, 0.0, 4.6], 1.5, 1.15), 0.0),
        add(k.ell([0.0, -0.65, 4.2], [0.9, 0.75, 1.0]), 0.3),
        add(k.cone([0.0, 0.0, 4.6], [0.0, -0.2, 6.0], 1.0, 0.9), 0.3),
        add(k.sphere([0.0, 2.05, 1.2], 0.75), 0.12),
    ];
    for (s, hand) in [(-1.0, hands[0]), (1.0, hands[1])] {
        o.push(add(k.ell([1.05 * s, 0.5, 1.6], [0.85, 1.35, 1.45]), 0.15));
        o.push(add(k.ell([0.95 * s, -0.7, 0.4], [0.55, 1.4, 0.45]), 0.12));
        let elbow = [1.45 * s, -1.0, 3.7];
        o.push(add(k.cone([0.95 * s, -0.2, 4.6], elbow, 0.6, 0.48), 0.2));
        o.push(add(k.cone(elbow, hand, 0.48, cfg.pick(0.42, 0.5)), 0.1));
        o.push(add(k.sphere(hand, 0.55), 0.1));
        if !cfg.fdm {
            // fur of the haunch and the back
            o.push(sub(k.tube(&[[1.6 * s, -0.5, 2.3], [1.95 * s, 0.4, 2.3], [1.7 * s, 1.4, 2.0]], &[0.12]), 0.06));
            o.push(sub(k.tube(&[[0.5 * s, 1.7, 3.3], [0.55 * s, 1.5, 4.1]], &[0.12]), 0.06));
        }
    }
    let h = Local::new(k.p(0.0, -0.3, 6.4), k.r * rot(nod, 0.0, 0.0), k.s);
    o.extend([
        add(h.ell([0.0; 3], [1.1, 1.3, 1.1]), 0.2),
        add(h.ell([0.0, -1.1, -0.25], [0.75, 0.75, 0.62]), 0.15),
        add(h.sphere([0.0, -1.8, -0.05], cfg.pick(0.26, 0.36)), 0.05),
    ]);
    for s in [-1.0, 1.0] {
        let tip = cfg.pick(0.34, 0.5);
        o.push(add(h.tube(&[[0.45 * s, 0.4, 0.7], [0.65 * s, 0.7, 2.0], [0.9 * s, 0.9, 3.4]], &[0.45, 0.55, tip]), 0.1));
        o.push(add(h.sphere([0.88 * s, -0.65, 0.35], cfg.pick(0.3, 0.4)), 0.03));
        if !cfg.fdm {
            o.push(sub(h.tube(&[[0.6 * s, 0.05, 1.4], [0.75 * s, 0.2, 2.6]], &[0.2]), 0.05));
        }
    }
    o
}

/// Where the hare with the ladle stands; it faces the middle of the stove.
const SEAT: [f64; 2] = [11.2, -2.0];
/// height of the log it stands on
const SEAT_H: f64 = 4.2;

/// A log on end, for firewood, with bark and rings.
fn log_seat(cfg: &Cfg) -> Manifold {
    let [x, y] = SEAT;
    let log = cyl(x, y, FL - 0.2, 2.3, SEAT_H + 0.2, cfg.seg(40));
    if cfg.fdm {
        return log;
    }
    let mut cuts = vec![&cyl(x, y, FL + SEAT_H - 0.2, 1.95, 1.0, cfg.seg(40)) - &cyl(x, y, FL + SEAT_H - 1.0, 1.65, 3.0, cfg.seg(40))];
    // cracks in the bark
    for i in 0..9 {
        let a = (f64::from(i) * 40.0 + 7.0 * f64::from(i % 3)).to_radians();
        let z = FL + 0.5 + 0.5 * f64::from(i % 3);
        let (c, s) = (x + 2.36 * a.cos(), y + 2.36 * a.sin());
        cuts.push(rod(v(c, s, z), v(c, s, z + 2.2), 0.22, cfg.seg(10)));
    }
    diff(&log, &cuts)
}

/// The hare on the log, emptying the ladle over the stones. The water runs down into the heap and carries the ladle.
fn pouring_hare(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(SEAT[0], SEAT[1], FL + SEAT_H - 0.1), rot(0.0, 0.0, 154.2), 1.0);
    let (a, b) = ([0.0, -3.0, 6.0], [0.0, -6.4, 8.0]);
    let on = |t: f64, x: f64| [x, a[1] + t * (b[1] - a[1]), a[2] + t * (b[2] - a[2])];
    let mut o = hare(cfg, &k, 4.0, [on(0.26, -0.2), on(0.04, 0.2)]);
    let r = cfg.r_haft(0.45);
    o.extend([
        add(k.cone(a, b, r, r), 0.05),
        add(k.ell([0.0, -6.9, 8.1], [1.1, 1.1, 0.95]), 0.1),
        sub(k.sphere([0.0, -7.25, 8.75], 0.72), 0.04),
        add(k.tube(&[[0.0, -7.55, 8.0], [0.0, -7.8, 6.9], [0.0, -7.8, 4.9]], &[0.42, 0.42, 0.55]), 0.1),
    ]);
    o
}

/// The hare on the floor, paws held out for the carrot, a napkin round its neck.
fn waiting_hare(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-2.4, -3.8, FL - 0.1), rot(0.0, 0.0, 127.0), 1.0);
    let mut o = hare(cfg, &k, -36.0, [[-0.5, -2.7, 4.8], [0.5, -2.7, 4.8]]);
    let t = cfg.pick(0.35, 0.5);
    o.extend([
        add(k.ell([0.0, -1.2, 3.7], [1.15, t + 0.1, 1.35]), 0.05),
        add(Ring(k.p(0.0, -0.1, 5.1), k.dir(0.0, 0.25, 1.0), 1.05, t), 0.05),
        // the knot
        add(k.sphere([0.0, 0.95, 4.95], 0.42), 0.05),
        add(k.cone([0.0, 0.95, 4.95], [-0.75, 1.5, 5.3], t, t), 0.05),
        add(k.cone([0.0, 0.95, 4.95], [0.75, 1.5, 5.3], t, t), 0.05),
    ]);
    o
}

/// The leveret, flat on its back on a towel on the lower bench, head on a rolled towel, a cloth over its eyes.
fn leveret(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-6.6, 2.2, FL + 7.4), M3::ID, 1.0);
    let ear = cfg.pick(0.34, 0.5);
    let mut o = vec![
        add(k.cuboid([-0.2, 0.0, -0.1], [3.7, 1.6, 0.35], 0.15), 0.0),
        add(k.cone([-2.7, -1.3, 0.45], [-2.7, 1.3, 0.45], 0.6, 0.6), 0.1),
        add(k.ell([0.0, 0.0, 0.95], [1.95, 1.1, 1.0]), 0.08),
        add(k.ell([-2.3, 0.0, 1.45], [1.0, 0.95, 0.9]), 0.15),
        add(k.ell([-1.85, 0.0, 2.1], [0.55, 0.55, 0.5]), 0.12),
        add(k.ell([-2.6, 0.0, 2.15], [0.42, 1.05, 0.35]), 0.04),
    ];
    for s in [-1.0, 1.0] {
        // ears back over the roll, thighs, feet in the air, paws folded on the belly
        o.push(add(k.tube(&[[-2.8, 0.4 * s, 1.5], [-3.6, 0.65 * s, 1.0], [-4.3, 0.85 * s, 0.3]], &[0.42, 0.48, ear]), 0.1));
        o.push(add(k.ell([1.5, 0.7 * s, 0.9], [1.05, 0.65, 0.8]), 0.12));
        o.push(add(k.ell([2.6, 0.65 * s, 1.35], [0.45, 0.45, 1.25]), 0.1));
        o.push(add(k.cone([-1.1, 0.9 * s, 1.2], [-0.1, 0.35 * s, 1.85], cfg.pick(0.4, 0.5), cfg.pick(0.36, 0.5)), 0.08));
    }
    if !cfg.fdm {
        for x in [-3.5, 3.1] {
            o.push(sub(k.cone([x, -1.7, 0.25], [x, 1.7, 0.25], 0.12, 0.12), 0.03)); // stripes of the towel
        }
    }
    o
}

/// Steam rolling up from the stones along the back wall.
fn steam() -> Vec<Op> {
    [(17.2, 5.4, 9.8, 1.6), (18.3, 6.2, 11.7, 1.5), (17.2, 6.7, 13.5, 1.35), (18.4, 7.1, 15.2, 1.15), (17.7, 7.4, 16.8, 0.85)]
        .into_iter()
        .map(|(x, y, z, r)| add(Local::new(v(x, y, FL + z), M3::ID, 1.0).sphere([0.0; 3], r), 0.12))
        .collect()
}

/// What the snowman has taken off: the top hat on the lower bench, the scarf over the edge of the upper one.
fn hat_and_scarf(cfg: &Cfg) -> Manifold {
    let (x, y, z) = (-13.5, 2.3, FL + 6.9);
    let n = cfg.seg(40);
    let brim = cyl(x, y, z, 1.9, cfg.pick(0.7, 1.0), n);
    let crown = cone(x, y, z, 1.2, 1.35, 3.4, n);
    let band = cyl(x, y, z + 0.6, 1.45, cfg.pick(0.7, 1.0), n);
    let (xs, w, zt) = (-16.0, 0.8, FL + 13.0);
    let lying = bx(xs - w, xs + w, 3.4, 7.0, zt - 0.1, zt + 0.7);
    let hanging = bx(xs - w, xs + w, 3.3, 4.5, zt - 3.8, zt + 0.7);
    let mut cuts = Vec::new();
    if !cfg.fdm {
        // fringe and stripes
        for dx in [-0.4, 0.0, 0.4] {
            cuts.push(bx(xs + dx - 0.1, xs + dx + 0.1, 3.0, 3.6, zt - 4.0, zt - 3.1));
        }
        for q in [0.5, 1.1, 1.7] {
            cuts.push(bx(xs - 1.0, xs + 1.0, 3.0, 3.45, zt - q - 0.12, zt - q + 0.12));
            cuts.push(bx(xs - 1.0, xs + 1.0, 4.0 + q - 0.12, 4.0 + q + 0.12, zt + 0.55, zt + 1.0));
        }
    }
    union(&[brim, crown, band, diff(&union(&[lying, hanging]), &cuts)])
}

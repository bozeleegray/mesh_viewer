//! Sauna Hut (2x1). Pieces: base, roof.
use crate::geom::{V3, v};
use crate::kits::arctic_village::snow_cap;
use crate::kits::arctic_walls::{G, H, LP, LR, LX, TW, inner_log_lines, logs_x, logs_y, snow_roof};
use crate::kits::desert::{lip, lip_gap};
use crate::kits::village::{arange, bx, cone, cyl, cyl_x, diff, hull, rod, sphere, union};
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::rng::Rng;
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

/// Stave bucket of water with two hoops and a ladle resting in it, handle over the rim.
fn bucket_ladle(cfg: &Cfg, x: f64, y: f64) -> Manifold {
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
    let zw = FL + h - 0.8;
    let cup_r = 0.95;
    let cup = sphere(cup_r, cfg.seg(20)).scale(1.0, 1.0, 0.8).translate(x - 0.5, y + 0.3, zw);
    let hr = cfg.r_haft(0.45);
    let handle = rod(v(x - 0.5, y + 0.3, zw + 0.3), v(x + 3.6, y - 1.0, FL + h + 2.6), hr, cfg.seg(12));
    union(&[vec![tub, water, cup, handle], hoops].concat())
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
    parts.extend([door_leaf(cfg), benches(cfg), stove(cfg, rng), bucket_ladle(cfg, 4.0, -3.2)]);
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

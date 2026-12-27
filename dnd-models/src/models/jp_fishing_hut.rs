//! Japan-Inspired Village (#230): Fishing Hut and Net Racks (#248, `jp_fishing_hut`, 2x1).
//!
//! A shore hut with net-drying racks on a sand-and-water base: a small thatched hut with a hip-and-gable
//! thatch roof stands on the sand bank at the back right, bamboo racks with draped nets and hanging fish
//! dry on the left, and a small boat is pulled up on the shore, moored to a stake at the water's edge
//! (the front, -Y, is the water side). Two pieces: base (with hut walls, racks and boat) and the
//! removable roof. Detail pass: a plank jetty with a bucket and a basket of fish by the door. Original design; not a copy of a specific building.
use crate::geom::v;
use crate::kits::japan::pits;
use crate::kits::village::{
    arange, bevel_plate, bounds, bx, cone, cyl, cyl_x, cyl_y, cylinder, diff, hull, make_room, on_face, prism, rod, sphere,
    union, Opening, DRESS, FLOOR, T,
};
use crate::kits::village_hip::hip_roof;
use crate::kits::village_masonry::lattice_screen;
use crate::kits::village_walls::walls;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// water surface, sand top, sand front edge (y)
const ZW: f64 = 1.2;
/// water surface, sand top, sand front edge (y)
const SHORE: f64 = -6.0;
/// water surface, sand top, sand front edge (y)
const ZS: f64 = 2.4;
/// wall shell
const HWID: f64 = 21.0;
/// wall shell
const HDEP: f64 = 15.0;
/// wall shell
const HH: f64 = 33.0;
/// hut center
const HX: f64 = 12.0;
/// hut center
const HY: f64 = 2.5;
/// thatch eave
const OE: f64 = 2.4;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(248);
    // water plate with drifting ripples
    // FDM: a 0.3 mm bevel keeps the 1.2 mm plate's rim at least 0.9 mm thick (0.6 mm with the default)
    let plate = bevel_plate(-25.2, 25.2, -12.5, 12.5, ZW, cfg.pick(0.6, 0.3));
    let rh = cfg.fdm_min(0.25, 0.45);
    let rw = cfg.fdm_min(0.7, 1.1);
    let mut adds: Vec<Manifold> = Vec::new();
    for _ in 0..10 {
        let ln = rng.uniform(5.0, 9.0);
        let (x, y) = (rng.uniform(-20.0, 20.0), rng.uniform(-11.0, SHORE - 1.0));
        adds.push(
            cylinder(ln, rw / 2.0, rw / 2.0, 12)
                .rotate(0.0, 90.0, 0.0)
                .scale(1.0, 1.0, rh / (rw / 2.0))
                .translate(-ln / 2.0, 0.0, 0.0)
                .rotate(0.0, 0.0, rng.uniform(-25.0, 25.0))
                .translate(x, y, ZW - 0.05),
        );
    }
    let ripples = &union(&adds) ^ &bx(-24.4, 24.4, -11.8, SHORE - 0.3, 0.0, 5.0);
    // sand bank sloping into the water at 45 degrees, pitted
    let bank = prism(&[[SHORE - 1.2, ZW - 0.1], [12.5, ZW - 0.1], [12.5, ZS], [SHORE, ZS]], -25.2, 25.2);
    let bank = &(&bank ^ &bx(-25.2, 25.2, -12.5, 12.5, 0.0, 10.0)) ^ &bevel_plate(-25.2, 25.2, -12.5, 12.5, ZS, 0.6);
    let bank = diff(&bank, &[pits(cfg, -24.5, 24.5, SHORE + 0.5, 12.0, ZS, &mut rng, 0.18)]);
    // hut walls with lattice windows, packed-earth floor, rope coil and barrel
    let faces = vec![
        ("left", vec![Opening { kind: "door", u: 0.0, z0: FLOOR, w: 10.0, h: 30.0, ..Opening::default() }]),
        ("back", vec![Opening { kind: "window", u: 0.0, z0: 16.0, w: 7.0, h: 7.0, shutters: false, ..Opening::default() }]),
        ("front", vec![Opening { kind: "window", u: 4.0, z0: 16.0, w: 7.0, h: 7.0, shutters: false, ..Opening::default() }]),
    ];
    let mut body = walls(cfg, HWID, HDEP, HH, &faces, "timber", &mut rng, 3.0, 0.0, T, FLOOR);
    for &(face, ref ops) in &faces {
        for o in ops {
            if o.kind != "window" {
                continue;
            }
            body = &body - &on_face(&bx(o.u - o.w / 2.0, o.u + o.w / 2.0, -0.1, T + 0.1, o.z0, o.z0 + o.h), face, HWID, HDEP);
            body = &body + &on_face(&lattice_screen(cfg, o.u, o.z0, o.w, o.h, T), face, HWID, HDEP);
        }
    }
    let body = body.translate(HX, HY, 0.0);
    let (fx0, fx1, fy0, fy1) = (HX - HWID / 2.0 + T, HX + HWID / 2.0 - T, HY - HDEP / 2.0 + T, HY + HDEP / 2.0 - T);
    let floor = &bx(fx0, fx1, fy0, fy1, 0.0, ZS + 0.4) - &pits(cfg, fx0, fx1, fy0, fy1, ZS + 0.4, &mut rng, 0.3);
    let rope = &cyl(HX + 5.0, HY + 3.0, ZS + 0.4, 2.2, 1.4, cfg.seg(48)) - &cyl(HX + 5.0, HY + 3.0, ZS, 1.0, 3.0, cfg.seg(48));
    let barrel = cone(HX + 5.5, HY - 2.5, ZS + 0.4, 1.9, 1.7, 4.5, cfg.seg(48));
    let net = on_face(&wall_net(cfg, -8.0, 0.0, 8.0, 24.0, &mut rng), "front", HWID, HDEP).translate(HX, HY, 0.0);
    // net racks with draped nets and drying fish
    let (r1y, r2y) = (8.0, 0.5);
    let racks = vec![rack(cfg, -23.0, -3.0, r1y, 22.0), rack(cfg, -14.0, -3.0, r2y, 18.0)];
    let fish = [-18.0, -8.0].into_iter().map(|x| hanging_fish(cfg, x, r1y, ZS + 22.0 - 9.0, 5.6)).collect::<Vec<_>>();
    // beached boat, mooring stake and rope
    let boat = skiff(cfg, 15.0, 5.8, 3.2).rotate(0.0, 0.0, 78.0).translate(-17.5, -4.5, ZW - 0.2);
    let bb = bounds(&boat);
    let dx = (-25.2 + 0.3 - bb[0]).max(0.0) - (bb[3] - 25.2 + 0.3).max(0.0);
    let dy = (-12.5 + 0.3 - bb[1]).max(0.0) - (bb[4] - 12.5 + 0.3).max(0.0);
    let boat = boat.translate(dx, dy, 0.0);
    let ends = [-1.0, 1.0]
        .into_iter()
        .map(|s| vec![-17.5 + dx + 7.0 * 78.0_f64.to_radians().cos() * s, -4.5 + dy + 7.0 * 78.0_f64.to_radians().sin() * s])
        .collect::<Vec<_>>();
    let (sx, sy) = (-15.5, -11.0);
    let end = if (ends[0][0] - sx).hypot(ends[0][1] - sy) <= (ends[1][0] - sx).hypot(ends[1][1] - sy) {
        ends[0].clone()
    } else {
        ends[1].clone()
    };
    let stake = rod(v(sx, sy, ZW - 0.2), v(sx, sy, ZW + 6.0), cfg.r_haft(0.8), 8);
    let line = rod(v(sx, sy, ZW + 5.6), v(end[0], end[1], ZW + 4.8), cfg.r_haft(0.4), 8);
    // detail pass: jetty with a bucket, a basket of fish by the door
    let extras = vec![jetty(cfg, 7.2, 12.6, -11.9, -5.2), fish_basket(cfg, -0.4, -2.6)];
    let walls_piece = union(
        &[vec![plate, ripples, bank, body, floor, rope, barrel, net], racks, fish, vec![boat, stake, line], extras].concat(),
    );
    // thatched hip-and-gable roof with a ridge log
    let (roof, _) = hip_roof(cfg, HWID, HDEP, HH, "thatch", Some(7.5), OE, 0.6, 1.5, 1.5, 0.0, None, T, 3.0, None, DRESS);
    let px = 25.2 - HX;
    let pole = cyl_x(0.0, bounds(&roof)[5] - 0.8, cfg.r_haft(1.1), -px, px, cfg.seg(48));
    let roof = union(&[roof, pole]).translate(HX, HY, 0.0);
    let mut pieces = vec![("walls", walls_piece), ("roof", roof)];
    make_room(&mut pieces, "walls", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Fishing net hanging flat in the XZ plane at y: a cord panel with square meshes.
fn net(cfg: &Cfg, x0: f64, x1: f64, y: f64, z0: f64, z1: f64) -> Manifold {
    let t = cfg.fdm_min(0.8, 1.1);
    let cord = cfg.pick(0.7, 1.1);
    let hole = cfg.pick(1.3, 1.6);
    let p = cord + hole;
    let holes = {
        let mut list = Vec::new();
        for xa in arange(x0 + cord, x1 - hole - cord + 1e-06, p) {
            for za in arange(z0 + cord + 2.0, z1 - hole - cord + 1e-06, p) {
                list.push(bx(xa, xa + hole, y - 1.0, y + 1.0, za, za + hole));
            }
        }
        list
    };
    diff(&bx(x0, x1, y - t / 2.0, y + t / 2.0, z0, z1), &holes)
}

/// Net hung on a wall in face-local coords (u along the face, y < 0 outward, wall face at y = 0):
/// a mesh panel lying on the face from z0 up to a head rope on three pegs at z1, with cork floats
/// strung along the head rope and a lead-line roll along the foot. Returns a Manifold to place with
/// on_face().
fn wall_net(cfg: &Cfg, u0: f64, u1: f64, z0: f64, z1: f64, rng: &mut Rng) -> Manifold {
    let tn = cfg.fdm_min(0.8, 1.1);
    let panel = net(cfg, u0, u1, -tn / 2.0 + 0.15, z0, z1);
    let rr = cfg.r_haft(0.5);
    let head = cyl_x(-tn - rr + 0.3, z1 - 0.2, rr, u0 - 0.6, u1 + 0.6, cfg.seg(12));
    let foot = cyl_x(-tn / 2.0 - 0.2, z0 + 0.6, cfg.pick(0.7, 0.8), u0, u1, cfg.seg(12));
    let pegs = [u0 - 0.3, (u0 + u1) / 2.0, u1 + 0.3]
        .into_iter()
        .map(|u_| cyl_y(u_, z1 + 0.6, cfg.pick(0.6, 0.7), -tn - 2.2, 0.3, cfg.seg(12)))
        .collect::<Vec<_>>();
    let mut parts = [vec![panel, head, foot], pegs].concat();
    let s = sphere(1.0, cfg.seg(16));
    for u_ in arange(u0 + 2.0, u1 - 1.5, 3.6) {
        parts.push(s.scale(1.1, cfg.pick(0.9, 1.0), 0.8).translate(u_ + rng.uniform(-0.3, 0.3), -tn - rr - 0.2, z1 - 0.9));
    }
    union(&parts)
}

/// Bamboo pole with node rings.
fn pole(cfg: &Cfg, x: f64, y: f64, z0: f64, h: f64) -> Manifold {
    let r = cfg.r_haft(0.7);
    let mut parts = vec![rod(v(x, y, z0), v(x, y, z0 + h), r, 8)];
    for dz in [4.0, 9.0, 14.0, 19.0] {
        if dz < h - 1.0 {
            parts.push(cyl(x, y, z0 + dz, r + cfg.pick(0.25, 0.35), cfg.fdm_min(0.6, 1.0), 8));
        }
    }
    union(&parts)
}

/// Net panel hanging over the top bar, leaning 12 degrees away from it (side -1 front, +1 back).
fn panel(cfg: &Cfg, xa: f64, xb: f64, y: f64, h: f64, l: f64, side: f64) -> Manifold {
    let a = 12.0_f64.to_radians();
    let m = net(cfg, xa, xb, 0.0, 0.0, l).rotate(-12.0 * side, 0.0, 0.0);
    let m = m.translate(0.0, y + 0.4 * side - side * l * a.sin(), ZS + h - 1.0 - l * a.cos());
    let (zb, yb) = (ZS + h - 1.0 - l * a.cos(), y + 0.4 * side - side * l * a.sin());
    let s = sphere(1.0, cfg.seg(12)).scale(0.9, 0.72, 0.72);
    let floats = arange(xa + 0.8, xb - 0.5, 3.2).into_iter().map(|x| s.translate(x, yb, zb + 0.3)).collect::<Vec<_>>();
    union(&[vec![m], floats].concat())
}

/// Bamboo net-drying rack: three poles, a top bar and a lower bar, nets draped over the top bar.
fn rack(cfg: &Cfg, x0: f64, x1: f64, y: f64, h: f64) -> Manifold {
    let xm = (x0 + x1) / 2.0;
    let mut parts = [x0, xm, x1].into_iter().map(|x| pole(cfg, x, y, ZS - 0.3, h)).collect::<Vec<_>>();
    let rb = cfg.r_haft(0.6);
    parts.push(rod(v(x0 - 1.0, y, ZS + h - 1.0), v(x1 + 1.0, y, ZS + h - 1.0), rb, 8));
    parts.push(rod(v(x0 - 1.0, y, ZS + h - 9.0), v(x1 + 1.0, y, ZS + h - 9.0), rb, 8));
    let l = h - 7.0;
    for [a, b] in [[x0, xm], [xm, x1]] {
        for side in [-1.0, 1.0] {
            parts.push(panel(cfg, a + 1.4, b - 1.4, y, h, l, side));
        }
    }
    union(&parts)
}

/// Split fish (kipper) hung head-down by the tail from a rod at z_top, flat in the XZ plane:
/// a flat oval body tapering up to a forked tail that wraps the rod.
fn hanging_fish(cfg: &Cfg, x: f64, y: f64, z_top: f64, l: f64) -> Manifold {
    let t = cfg.pick(0.8, 1.1);
    let s = sphere(1.0, cfg.seg(16));
    let zb = z_top - l;
    let body = hull(&[
        s.scale(1.3, t / 2.0, 1.3).translate(x, y, zb + 1.6),
        s.scale(0.9, t / 2.0, 0.9).translate(x, y, zb + 1.0),
        s.scale(0.45, t / 2.0, 0.45).translate(x, y, z_top - 1.4),
    ]);
    let tail = hull(&[
        s.scale(0.4, t / 2.0, 0.4).translate(x, y, z_top - 1.4),
        s.scale(0.5, t / 2.0, 0.4).translate(x - 1.0, y, z_top + 0.2),
        s.scale(0.5, t / 2.0, 0.4).translate(x + 1.0, y, z_top + 0.2),
    ]);
    union(&[body, tail])
}

/// Small open boat with a pointed bow (+X) and a square stern, bottom at z = 0: thick-walled hull
/// (1.2 mm, 1.5 mm FDM) flaring outward, one thwart and an oar lying inside.
fn skiff(cfg: &Cfg, l: f64, w: f64, h: f64) -> Manifold {
    let wt = cfg.pick(1.2, 1.5);
    let plan = |l_: f64, w_: f64, z: f64| -> Vec<Manifold> {
        let pts = vec![
            [-l_ / 2.0, -w_ / 2.0 * 0.8],
            [l_ / 6.0, -w_ / 2.0],
            [l_ / 2.0, 0.0],
            [l_ / 6.0, w_ / 2.0],
            [-l_ / 2.0, w_ / 2.0 * 0.8],
        ];
        pts.iter().copied().map(|[x, y]| bx(x - 0.01, x + 0.01, y - 0.01, y + 0.01, z, z + 0.01)).collect::<Vec<_>>()
    };
    let hull_ = hull(&[plan(l - 3.0, w - 2.0, 0.0), plan(l, w, h)].concat());
    let inner = hull(&[plan(l - 3.0 - 2.0 * wt, w - 2.0 - 2.0 * wt, wt), plan(l - 2.4 * wt, w - 2.0 * wt, h + 0.5)].concat());
    let thwart = bx(-1.0, 1.0, -w / 2.0 + 0.5, w / 2.0 - 0.5, h - 1.2, h - 0.3);
    let oar = rod(v(-l / 2.0 + 2.0, -0.8, wt + 0.5), v(l / 2.0 - 3.5, 0.6, wt + 0.5), cfg.r_haft(0.55), 8);
    let blade = bx(-l / 2.0 + 1.2, -l / 2.0 + 4.2, -1.6, 0.0, wt - 0.1, wt + cfg.fdm_min(0.7, 1.1));
    union(&[&hull_ - &inner, thwart, oar, blade])
}

/// Short plank jetty from the sand bank out over the water: a deck resting on the sand at its back
/// end (y1), plank joints along X on resin, four posts down into the water (the front pair stand 1.2 mm
/// proud as bollards) and a hooped bucket near the end.
fn jetty(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64) -> Manifold {
    let dt = cfg.pick(1.0, 1.3);
    let (z0, z1) = (ZS - 0.1, ZS - 0.1 + dt);
    let mut deck = bx(x0, x1, y0, y1, z0, z1);
    if !cfg.fdm {
        deck = diff(
            &deck,
            &arange(y0 + 1.25, y1 - 0.5, 1.25)
                .into_iter()
                .map(|y| bx(x0 - 1.0, x1 + 1.0, y - 0.15, y + 0.15, z1 - 0.3, z1 + 0.1))
                .collect::<Vec<_>>(),
        );
    }
    let mut parts = vec![deck];
    let rp = cfg.r_haft(0.8);
    for x in [x0 + 0.5, x1 - 0.5] {
        for [y, top] in [[y0 + 0.5, z1 + 1.2], [y0 + 3.6, z1 - 0.05]] {
            parts.push(cyl(x, y, ZW - 0.2, rp, top - ZW + 0.2, 10));
        }
    }
    let (bx_, by) = (x1 - 1.9, y0 + 2.3);
    let w = cfg.pick(0.6, 1.0);
    let bucket = &cone(bx_, by, z1 - 0.05, 1.0, 1.2, 2.0, 20) - &cyl(bx_, by, z1 + 0.6, 1.2 - w, 2.0, 20);
    let hoops = [0.3, 1.3]
        .into_iter()
        .map(|z| cyl(bx_, by, z1 + z, 1.08 + z * 0.1 + 0.15, cfg.fdm_min(0.4, 0.7), 20))
        .collect::<Vec<_>>();
    let handle = rod(v(bx_ - 1.0, by, z1 + 1.9), v(bx_ + 1.0, by, z1 + 1.9), cfg.r_haft(0.35), 8);
    union(&[parts, vec![bucket, handle], hoops].concat())
}

/// Round woven basket of the catch beside the door: tapering body with weave rings (resin), a rim,
/// and fish heads and tails poking up out of it.
fn fish_basket(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let w = cfg.pick(0.7, 1.0);
    let body = cone(x, y, ZS - 0.1, 1.6, 2.1, 3.0, 24);
    let mut body = &body - &cyl(x, y, ZS + 1.6, 2.1 - w, 3.0, 24);
    if !cfg.fdm {
        body = diff(
            &body,
            &[0.7, 1.5, 2.3]
                .into_iter()
                .map(|z| &cyl(x, y, ZS + z, 2.5, 0.25, 24) - &cyl(x, y, ZS + z - 1.0, 1.55 + z * 0.17, 3.0, 24))
                .collect::<Vec<_>>(),
        );
    }
    let mut parts = vec![body, &cyl(x, y, ZS + 2.85, 2.25, cfg.fdm_min(0.5, 0.8), 24) - &cyl(x, y, ZS + 2.0, 2.1 - w, 3.0, 24)];
    // the catch filling it
    parts.push(cyl(x, y, ZS + 1.5, 2.1 - w + 0.05, 0.9, 24));
    for [a, tilt] in [[20.0_f64, 25.0], [140.0, -20.0], [260.0, 15.0]] {
        let ar = a.to_radians();
        let (fx, fy) = (x + 0.6 * ar.cos(), y + 0.6 * ar.sin());
        let f =
            sphere(1.0, 12).scale(cfg.pick(0.45, 0.6), cfg.pick(0.35, 0.6), 1.4).rotate(tilt, 0.0, a).translate(fx, fy, ZS + 3.0);
        parts.push(f);
    }
    union(&parts)
}

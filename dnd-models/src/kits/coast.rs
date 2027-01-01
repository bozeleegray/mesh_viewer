//! Fishing village on the coast: shingle beach, whitewashed rubble walls, nets, floats, lobster pots, boats and small wares
//! (`coast_kit.py`, `vkit_masonry.py`, `coastal.py`, `coast_market.py`, `coast_yard.py`).
use crate::geom::{V3, v};
use crate::kits::swamp::{net, WATER};
use crate::kits::village::{cone, 
    FLOOR, Opening, arange, bevel_plate, bx, cyl, cyl_x, cyl_y, diff, face_ops, hull, minmax, on_face, prism, rod, sphere, union,
};
use crate::kits::village_walls::{face_len, grow, opening_cut, opening_dress, shell};
use crate::rng::Rng;
use crate::{Cfg, Manifold};

/// Top of the shingle plate (same as the shell floor, so doorways sit flush).
pub const SH: f64 = FLOOR;

/// Whitewashed rubble walling in face-local coords (u along the face, y < 0 outward): irregular
/// rounded stones in rough courses, each a flattened hull of four jittered spheres standing at most
/// `proud` mm off the face. The limewash is shown by the soft, low relief and the shallow joints.
/// margin: half the joint between neighboring stones.
pub fn rubble_texture(
    cfg: &Cfg,
    l: f64,
    z0: f64,
    z1: f64,
    rng: &mut Rng,
    proud: f64,
    course: [f64; 2],
    length: [f64; 2],
    margin: f64,
) -> Manifold {
    let mut stones = Vec::new();
    let s = sphere(1.0, cfg.seg(12));
    let mut z = z0 + 0.2;
    let mut row = 0;
    while z < z1 - 1.0 {
        let ch = rng.uniform(course[0], course[1]).min(z1 - z);
        let mut u = -l / 2.0 + 0.2 - (if row % 2 != 0 { rng.uniform(0.0, 3.0) } else { 0.0 });
        while u < l / 2.0 - 0.4 {
            let ln = rng.uniform(length[0], length[1]);
            let (ua, ub) = (u.max(-l / 2.0 + 0.2), (u + ln).min(l / 2.0 - 0.2));
            if (ub - ua) > 1.6 {
                let (cu, cz) = ((ua + ub) / 2.0, z + ch / 2.0);
                let (hu, hz) = ((ub - ua) / 2.0 - margin, ch / 2.0 - margin);
                let mut pts = Vec::new();
                for su in [-1.0, 1.0] {
                    for sz in [-1.0, 1.0] {
                        let (ru, rz) = (hu * rng.uniform(0.35, 0.55), hz * rng.uniform(0.35, 0.55));
                        pts.push(s.scale(ru, proud + 0.3, rz).translate(
                            cu + su * (hu - ru) * rng.uniform(0.8, 1.0),
                            0.3,
                            cz + sz * (hz - rz) * rng.uniform(0.8, 1.0),
                        ));
                    }
                }
                stones.push(&hull(&pts) ^ &bx(-l / 2.0, l / 2.0, -proud - 0.1, 0.3, z0, z1));
            }
            u += ln;
        }
        z += ch;
        row += 1;
    }
    union(&stones)
}

/// Shingle-beach plate of half-size hx x hy (top at SH) strewn with flattened rounded pebbles,
/// none of which touch keep_out (a Manifold). n: number of pebbles (default by area).
pub fn shingle_plate(cfg: &Cfg, hx: f64, hy: f64, rng: &mut Rng, keep_out: &Manifold, n: Option<i64>) -> Manifold {
    let mut parts = vec![bevel_plate(-hx, hx, -hy, hy, SH, 0.6)];
    let n = n.unwrap_or((hx * hy / 9.0) as i64);
    let s = sphere(1.0, cfg.seg(16));
    let mut placed = 0;
    for _ in 0..n * 8 {
        if placed >= n {
            break;
        }
        let r = rng.uniform(0.9, 1.8) * cfg.pick(1.0, 1.2);
        let (x, y) = (rng.uniform(-hx + 1.2 + r, hx - 1.2 - r), rng.uniform(-hy + 1.2 + r, hy - 1.2 - r));
        let p = s.scale(r, r * rng.uniform(0.6, 0.95), cfg.pick(0.55, 0.75)).rotate(0.0, 0.0, rng.uniform(0.0, 180.0));
        let p = p.translate(x, y, SH - 0.15);
        if (&p ^ keep_out).is_empty() {
            parts.push(p);
            placed += 1;
        }
    }
    union(&parts)
}

/// Wall shell of outer size w x d and height hw with whitewashed rubble on all four faces and the
/// openings of `faces` ({face: [opening dicts]}) cut and dressed with stone lintels and jambs.
pub fn rubble_walls(
    cfg: &Cfg,
    w: f64,
    d: f64,
    hw: f64,
    faces: &[(&str, Vec<Opening>)],
    rng: &mut Rng,
    t: f64,
    floor: f64,
) -> Manifold {
    let s = shell(w, d, hw, t, floor, 0.0);
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    for face in ["front", "right", "back", "left"] {
        let ops = face_ops(faces, face);
        let l = face_len(face, w, d);
        let lc = ops.iter().map(|o| opening_cut(cfg, o, t)).collect::<Vec<_>>();
        let texture = rubble_texture(cfg, l, 0.0, hw, rng, 0.45, [2.8, 4.2], [3.2, 6.5], 0.2);
        adds.push(on_face(&diff(&texture, &grow(&lc, 1.2)), face, w, d));
        adds.extend(ops.iter().map(|o| on_face(&opening_dress(cfg, o, "stone", t), face, w, d)));
        cuts.extend(lc.iter().map(|c| on_face(c, face, w, d)));
    }
    union(&[vec![diff(&s, &cuts)], adds].concat())
}

/// Net hung on a wall in face-local coords (u along the face, y < 0 outward, wall face at y = 0):
/// a mesh panel lying on the face from z0 up to a head rope on three pegs at z1, with cork floats
/// strung along the head rope and a lead-line roll along the foot. Returns a Manifold to place with
/// on_face().
pub fn wall_net(cfg: &Cfg, u0: f64, u1: f64, z0: f64, z1: f64, rng: &mut Rng, floats: bool) -> Manifold {
    let tn = cfg.fdm_min(0.8, 1.1);
    let panel = net(cfg, u0, u1, -tn / 2.0 + 0.15, z0, z1);
    let rr = cfg.r_haft(0.5);
    let head = cyl_x(-tn - rr + 0.3, z1 - 0.2, rr, u0 - 0.6, u1 + 0.6, cfg.seg(12));
    let foot = cyl_x(-tn / 2.0 - 0.2, z0 + 0.6, cfg.pick(0.7, 0.8), u0, u1, cfg.seg(12));
    let pegs = [u0 - 0.3, (u0 + u1) / 2.0, u1 + 0.3]
        .into_iter()
        .map(|u| cyl_y(u, z1 + 0.6, cfg.pick(0.6, 0.7), -tn - 2.2, 0.3, cfg.seg(12)))
        .collect::<Vec<_>>();
    let mut parts = [vec![panel, head, foot], pegs].concat();
    if floats {
        let s = sphere(1.0, cfg.seg(16));
        for u in arange(u0 + 2.0, u1 - 1.5, 3.6) {
            parts.push(s.scale(1.1, cfg.pick(0.9, 1.0), 0.8).translate(u + rng.uniform(-0.3, 0.3), -tn - rr - 0.2, z1 - 0.9));
        }
    }
    union(&parts)
}

/// Glass float in its rope cage, resting on a surface at z.
pub fn glass_float(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let rb = cfg.fdm_min(0.5, 0.6);
    let ball = sphere(r, cfg.seg(24)).translate(x, y, z + r - 0.15);
    let cage = vec![
        cyl(x, y, z + r - 0.15 - rb / 2.0, r + 0.25, rb, cfg.seg(24)),
        &cyl_x(y, z + r - 0.15, r + 0.25, x - rb / 2.0, x + rb / 2.0, cfg.seg(24))
            - &cyl_x(y, z + r - 0.15, r - 0.6, x - 1.0, x + 1.0, cfg.seg(48)),
    ];
    let knot = sphere(cfg.pick(0.5, 0.6), cfg.seg(12)).translate(x, y, z + 2.0 * r - 0.1);
    union(&[vec![ball, knot], cage].concat())
}

/// Lobster pot (creel) at the origin, long axis along X, resting on z = 0: a plank base, a netted
/// body under three bent-withy hoops with a rounded top, an entrance eye on each long side and a rope
/// bridle on top. Solid, so it prints without support.
pub fn lobster_pot(cfg: &Cfg, l: f64, w: f64, h: f64) -> Manifold {
    let r = w / 2.0 - 0.35;
    let zc = h - r;
    let base = bx(-l / 2.0, l / 2.0, -w / 2.0, w / 2.0, 0.0, cfg.pick(0.9, 1.1));
    let core =
        hull(&[bx(-l / 2.0 + 0.4, l / 2.0 - 0.4, -r, r, 0.5, zc), cyl_x(0.0, zc, r, -l / 2.0 + 0.4, l / 2.0 - 0.4, cfg.seg(32))]);
    let hb = cfg.fdm_min(0.7, 1.0);
    let mut hoops = Vec::new();
    for xh in [-l / 2.0 + 0.5, 0.0, l / 2.0 - 0.5 - hb] {
        let xa = xh - (if xh == 0.0 { hb / 2.0 } else { 0.0 });
        let ring = hull(&[bx(xa, xa + hb, -r - 0.4, r + 0.4, 0.5, zc), cyl_x(0.0, zc, r + 0.4, xa, xa + hb, cfg.seg(32))]);
        hoops.push(ring);
    }
    let mut eyes = Vec::new();
    let er = cfg.pick(1.1, 1.3);
    let ew = cfg.fdm_min(0.6, 1.0);
    for sy in [-1.0, 1.0] {
        for xe in [-l / 4.0, l / 4.0] {
            let [y0, y1] = minmax(sy * (r - 0.3), sy * (r + 0.45));
            eyes.push(
                &cyl_y(xe, zc * 0.75, er + ew, y0, y1, cfg.seg(24)) - &cyl_y(xe, zc * 0.75, er, y0 - 1.0, y1 + 1.0, cfg.seg(24)),
            );
        }
    }
    let mut mesh = Vec::new();
    // shallow mesh lines on the flat sides
    if !cfg.fdm {
        for xm in arange(-l / 2.0 + 1.6, l / 2.0 - 1.0, 1.4) {
            for sy in [-1.0, 1.0] {
                let [y0, y1] = minmax(sy * (r - 0.25), sy * (r + 1.0));
                mesh.push(bx(xm - 0.15, xm + 0.15, y0, y1, 1.4, zc - 0.4));
            }
        }
    }
    let rr = cfg.r_haft(0.45);
    let bridle = rod(v(-l / 4.0, 0.0, h - 0.2), v(l / 4.0, 0.0, h - 0.2), rr, cfg.seg(12));
    let body = if !mesh.is_empty() { diff(&core, &mesh) } else { core };
    union(&[vec![base, body, bridle], hoops, eyes].concat())
}

/// Three lobster pots by a door: two side by side on the ground and one across them on top.
pub fn pot_stack(cfg: &Cfg, x: f64, y: f64, yaw: f64, z: f64) -> Manifold {
    let a = lobster_pot(cfg, 8.0, 5.6, 5.0).translate(0.0, -2.9, 0.0);
    let b = lobster_pot(cfg, 8.0, 5.6, 5.0).translate(0.0, 2.9, 0.0);
    let c = lobster_pot(cfg, 7.6, 5.4, 4.8).rotate(0.0, 0.0, 90.0).translate(0.4, 0.0, 5.0 - 0.15);
    union(&[a, b, c]).rotate(0.0, 0.0, yaw).translate(x, y, z - 0.1)
}

/// Stacked logs along Y on a surface at z between x0..x1 (bonded rows, about 1.9 mm logs), on a
/// core block so the pile is solid; end grain rings on resin.
pub fn log_pile(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, rows: i64, rng: &mut Rng) -> Manifold {
    let r = 0.95;
    let mut parts = vec![bx(x0 + 0.5, x1 - 0.5, y0 + 0.4, y1 - 0.4, z - 0.1, z + (rows - 1) as f64 * 1.7 + r)];
    for row in 0..rows {
        let zz = z + r + row as f64 * 1.7;
        let off = if row % 2 == 0 { 0.0 } else { 0.95 };
        for xx in arange(x0 + r + off, x1 - r + 0.01, 1.9) {
            parts.push(rod(v(xx, y0, zz), v(xx, y1, zz), r * rng.uniform(0.9, 1.05), cfg.seg(12)));
        }
    }
    union(&parts)
}

/// Chopping block with an axe buried in it.
pub fn chopping_block(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let hr = cfg.r_haft(0.5);
    let parts = vec![
        cyl(x, y, z - 0.2, 2.2, 4.4, cfg.seg(32)),
        rod(v(x + 0.3, y, z + 4.0), v(x + 4.2, y - 1.2, z + 6.6), hr, cfg.seg(12)),
        bx(-0.9, 0.9, -0.3 * cfg.pick(1.0, 1.7), 0.3 * cfg.pick(1.0, 1.7), z + 3.0, z + 4.8)
            .rotate(0.0, 0.0, -17.0)
            .translate(x, y, 0.0),
    ];
    union(&parts)
}

/// Split fish (kipper) hung head-down by the tail from a rod at z_top, flat in the XZ plane:
/// a flat oval body tapering up to a forked tail that wraps the rod.
pub fn hanging_fish(cfg: &Cfg, x: f64, y: f64, z_top: f64, l: f64) -> Manifold {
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

/// Louvered smoke vent astride the ridge at x = xv: a solid core whose long sides carry four
/// louver slats each (45-degree undersides and tops, so the notches between them print without
/// support) under a small gabled cap with 45-degree soffits.
pub fn ridge_louver(xv: f64, r_top: f64, l: f64) -> Manifold {
    let (cy, sp) = (2.6, 1.7);
    let (z0, zt) = (r_top - 1.2, r_top + 5.6);
    let mut parts = vec![bx(xv - l / 2.0, xv + l / 2.0, -cy, cy, r_top - 4.0, zt)];
    for sy in [-1.0, 1.0] {
        for k in 0..4 {
            let zb = z0 + k as f64 * sp;
            let mut poly = vec![[cy - 0.1, zb], [cy + 1.1, zb + 1.2], [cy + 1.1, zb + 1.6], [cy - 0.1, zb + 2.8]];
            if sy < 0.0 {
                poly = poly.iter().copied().rev().map(|[y, z]| [-y, z]).collect::<Vec<_>>();
            }
            parts.push(prism(&poly, xv - l / 2.0, xv + l / 2.0));
        }
    }
    let cap = vec![[-4.4, zt], [-cy, zt - 1.8], [cy, zt - 1.8], [4.4, zt], [4.4, zt + 1.0], [0.0, zt + 3.6], [-4.4, zt + 1.0]];
    parts.push(prism(&cap, xv - l / 2.0 - 0.8, xv + l / 2.0 + 0.8));
    union(&parts)
}

/// Smoke louver like `ridge_louver`, open to the room below: two walls of slats that fall outward at 45 degrees, between end walls
/// and a middle post, under a gabled cap. Returns the louver and the shaft to cut out of the roof before the louver is added.
/// For a roof of 45 degrees with a slab of 2.4 mm.
pub fn ridge_louver_open(cfg: &Cfg, xv: f64, r_top: f64, l: f64) -> [Manifold; 2] {
    // wall from yi to yo, width of a post; slots in a wall, their pitch and their height
    let (yi, yo, post) = (2.0, 3.9, 1.6);
    let (n, pitch, gap) = if cfg.fdm { (2, 2.9, 1.4) } else { (3, 2.3, 1.2) };
    let (x0, x1, deep) = (xv - l / 2.0, xv + l / 2.0, yo - yi);
    let low = r_top - 1.6;
    let zs = low + (n - 1) as f64 * pitch + deep + gap;
    let zt = zs + 1.5;
    let body = bx(x0, x1, -yo, yo, r_top - 4.8, zs + 0.1);
    let cap = [[-yo - 1.5, zt], [-yo, zs], [yo, zs], [yo + 1.5, zt], [yo + 1.5, zt + 1.0], [0.0, zt + 3.6], [-yo - 1.5, zt + 1.0]];
    let cap = prism(&cap, x0 - 0.8, x1 + 0.8);
    // the shaft ends in a gable, so that its ceiling prints without support
    let shaft = prism(&[[-yi, r_top - 9.0], [yi, r_top - 9.0], [yi, zs], [0.0, zs + yi], [-yi, zs]], x0 + post, x1 - post);
    let mut cuts = vec![shaft.clone()];
    for s in [-1.0, 1.0] {
        for k in 0..n {
            let z = low + k as f64 * pitch;
            // past both faces of the wall along the slope
            let (a, b) = (yi - 0.1, yo + 0.1);
            let slot = [[s * b, z - 0.1], [s * b, z + gap - 0.1], [s * a, z + deep + gap + 0.1], [s * a, z + deep + 0.1]];
            cuts.push(prism(&slot, x0 + post, xv - post / 2.0));
            cuts.push(prism(&slot, xv + post / 2.0, x1 - post));
        }
    }
    [diff(&union(&[body, cap]), &cuts), shaft]
}

/// Filled sack lying on a surface at z, tied neck toward +X before the yaw a.
pub fn sack(cfg: &Cfg, x: f64, y: f64, z: f64, a: f64, l: f64, w: f64, h: f64) -> Manifold {
    let s = sphere(1.0, cfg.seg(16));
    let body = hull(&[
        s.scale(l / 2.0 - 0.5, w / 2.0, h / 2.0).translate(0.0, 0.0, h / 2.0),
        bx(-l / 2.0 + 0.9, l / 2.0 - 0.9, -w / 2.0 + 0.5, w / 2.0 - 0.5, 0.0, 0.6),
    ]);
    let neck = cyl_x(0.0, h / 2.0, cfg.pick(0.7, 0.8), l / 2.0 - 0.8, l / 2.0 + 0.5, cfg.seg(16));
    let tuft = s.scale(0.6, 0.9, 0.9).translate(l / 2.0 + 0.9, 0.0, h / 2.0);
    union(&[body, neck, tuft]).rotate(0.0, 0.0, a).translate(x, y, z - 0.1)
}

/// Clinker-style rowing boat at the origin, bow toward +X, keel bottom at z = 0: a flat-floored
/// hull with a raked transom and a fine bow, wall fdm 1.3 / 1.6 mm, two thwarts, a stern seat and
/// (oars=True) a pair of oars lying on the thwarts. Solid hull, open on top.
pub fn rowing_boat(cfg: &Cfg, l: f64, w: f64, h: f64, oars: bool) -> Manifold {
    let wt = cfg.pick(1.3, 1.6);
    let hull = |dx: f64, dy: f64, dz: f64, top: f64| {
        let hw_ = |v: f64| (v - dy).max(0.05);
        hull(&[
            bx(-l / 2.0 + dx, -l / 2.0 + dx + 0.01, -hw_(w * 0.34), hw_(w * 0.34), 1.0 + dz, top),
            bx(-l * 0.2, l * 0.12, -hw_(w / 2.0), hw_(w / 2.0), h - 0.01, top),
            bx(-l * 0.32 + dx, l * 0.2 - dx, -hw_(w * 0.24), hw_(w * 0.24), dz, dz + 0.01),
            bx(l / 2.0 - 0.01 - 2.5 * dx, l / 2.0 - 2.5 * dx, -(0.35 - dy).max(0.01), (0.35 - dy).max(0.01), 1.6 + dz, top),
        ])
    };
    let outer = hull(0.0, 0.0, 0.0, h);
    let boat = &outer - &hull(wt, wt, wt, h + 3.0);
    let mut parts = vec![boat];
    let th = cfg.fdm_min(0.9, 1.1);
    // thwarts
    for xt in [-l * 0.12, l * 0.1] {
        parts.push(&bx(xt - 1.1, xt + 1.1, -w / 2.0, w / 2.0, h - 1.0 - th, h - 1.0) ^ &outer);
    }
    // stern seat
    parts.push(&bx(-l / 2.0 + 0.5, -l / 2.0 + 3.2, -w / 2.0, w / 2.0, h - 1.0 - th, h - 1.0) ^ &outer);
    // strakes: shallow lands along the outside of the hull (resin only)
    if !cfg.fdm {
        for zl in [h * 0.38, h * 0.68] {
            parts.push(&(&hull(-0.25, -0.25, -0.25, h) - &hull(0.0, 0.0, 0.0, h + 3.0)) ^ &bx(-l, l, -w, w, zl, zl + 0.6));
        }
    }
    if oars {
        let r = cfg.r_haft(0.5);
        let zo = h - 1.0 + r - 0.25;
        let mut ors = Vec::new();
        for sy in [-1.0, 1.0] {
            let (a, b) = ([-l * 0.36, sy * 0.9, zo], [l * 0.18, sy * 1.4, zo]);
            ors.push(rod(V3(a), V3(b), r, cfg.seg(12)));
            let tb = cfg.fdm_min(0.7, 1.0);
            ors.push(bx(-l * 0.36 - 0.6, -l * 0.36 + 4.0, sy * 0.9 - 0.8, sy * 0.9 + 0.8, zo - tb / 2.0, zo + tb / 2.0));
        }
        parts.push(&union(&ors) ^ &outer);
    }
    union(&parts)
}

/// quay deck top (about 0.9 m above the water at heroic scale)
pub const QZ: f64 = 16.0;
/// coping course height; it stands 0.6 mm proud of the face on a 45-degree weathering
pub const COPE: f64 = 3.0;

/// A glass float in its rope cage, for resin only: in FDM the 0.6 mm cage bands are too thin.
pub fn resin_float(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    if cfg.fdm { Manifold::empty() } else { glass_float(cfg, x, y, z, 1.6) }
}

/// Joints across the coping at x in xs: a groove on the deck top and down the proud face.
pub fn coping_joints(xs: &[f64], y0: f64) -> Vec<Manifold> {
    let mut out = Vec::new();
    for x in xs.iter().copied() {
        out.push(bx(x - 0.17, x + 0.17, y0 - 1.0, y0 + COPE, QZ - 0.35, QZ + 1.0));
        out.push(bx(x - 0.17, x + 0.17, y0 - 1.0, y0 - 0.25, QZ - COPE, QZ + 1.0));
    }
    out
}

/// Cast-iron bollard: a footing flange, a waisted post and a domed head whose 45-degree flare
/// prints without support.
pub fn bollard(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let r = 1.6;
    let seg = cfg.seg(32);
    let foot = cyl(x, y, z - 0.1, 2.1, 0.7, seg);
    let post = cone(x, y, z + 0.5, r, r * 0.92, 3.4, seg);
    let flare = hull(&[cyl(x, y, z + 3.8, r * 0.92, 0.01, seg), cyl(x, y, z + 4.4, r * 0.92 + 0.6, 0.6, seg)]);
    let dome = sphere(r * 0.92 + 0.6, seg).scale(1.0, 1.0, 0.45).translate(x, y, z + 5.0);
    union(&[foot, post, flare, dome])
}

/// Rounded rubble stone: hull of five jittered flattened spheres in a box of half-size rx, ry, rz.
pub fn stone(cfg: &Cfg, cx: f64, cy: f64, cz: f64, rx: f64, ry: f64, rz: f64, rng: &mut Rng, yaw: Option<f64>) -> Manifold {
    let s = sphere(1.0, cfg.seg(14));
    let mut pts = Vec::new();
    for _ in 0..5 {
        let (a, b, c) = (rx * rng.uniform(0.45, 0.65), ry * rng.uniform(0.45, 0.65), rz * rng.uniform(0.5, 0.7));
        pts.push(s.scale(a, b, c).translate(
            rng.uniform(-1.0, 1.0) * (rx - a),
            rng.uniform(-1.0, 1.0) * (ry - b),
            rng.uniform(-1.0, 1.0) * (rz - c),
        ));
    }
    let m = hull(&pts);
    m.rotate(0.0, 0.0, yaw.unwrap_or_else(|| rng.uniform(0.0, 180.0))).translate(cx, cy, cz)
}

/// Swash line on the water: low rounded ridge through the plan points pts (x, y).
pub fn wash(cfg: &Cfg, pts: &[[f64; 2]], rw: f64, rh: f64) -> Manifold {
    let nub = sphere(1.0, cfg.seg(14)).scale(rw / 2.0, rw / 2.0, rh);
    union(
        &pts[..pts.len() - 1]
            .iter()
            .copied()
            .zip(pts[1..].iter().copied())
            .map(|(a, b)| hull(&[nub.translate(a[0], a[1], WATER - 0.05), nub.translate(b[0], b[1], WATER - 0.05)]))
            .collect::<Vec<_>>(),
    )
}

/// n flattened rounded pebbles strewn over x0..x1, y0..y1 on a surface at z, none touching keep.
pub fn pebbles(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, rng: &mut Rng, keep: &Manifold, n: i64) -> Manifold {
    let s = sphere(1.0, cfg.seg(16));
    let (mut out, mut placed) = (Vec::new(), 0);
    for _ in 0..n * 8 {
        if placed >= n {
            break;
        }
        let r = rng.uniform(0.9, 1.7) * cfg.pick(1.0, 1.2);
        let (x, y) = (rng.uniform(x0 + r + 0.6, x1 - r - 0.6), rng.uniform(y0 + r + 0.6, y1 - r - 0.6));
        let p = s.scale(r, r * rng.uniform(0.6, 0.95), cfg.pick(0.55, 0.75)).rotate(0.0, 0.0, rng.uniform(0.0, 180.0));
        let p = p.translate(x, y, z - 0.15);
        if (&p ^ keep).is_empty() {
            out.push(p);
            placed += 1;
        }
    }
    union(&out)
}

/// Ellipsoid with the half-axes r round c.
pub fn egg(cfg: &Cfg, c: V3, r: V3) -> Manifold {
    sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(c[0], c[1], c[2])
}

/// Ball of radius r at the distance l from c in the direction d.
pub fn at_dir(cfg: &Cfg, c: V3, d: V3, l: f64, r: f64) -> Manifold {
    let p = c + d.unit() * l;
    sphere(r, cfg.seg(12)).translate(p[0], p[1], p[2])
}

/// Gull facing -X and looking down, its feet on a ridge along X at the origin.
pub fn gull(cfg: &Cfg) -> Manifold {
    let e = |c: [f64; 3], r: [f64; 3]| egg(cfg, V3(c), V3(r));
    let tip = cfg.pick(0.32, 0.5);
    let head = v(-1.9, 0.0, 2.3);
    let mut parts = vec![
        hull(&[e([1.0, 0.0, 1.9], [2.4, 1.5, 1.45]), e([3.2, 0.0, 2.1], [1.2, 0.9, 0.8])]),
        // tail
        hull(&[e([3.0, 0.0, 2.1], [1.0, 0.8, 0.6]), e([4.8, 0.6, 2.2], [0.6, 0.5, 0.5]), e([4.8, -0.6, 2.2], [0.6, 0.5, 0.5])]),
        // neck, head and beak
        hull(&[e([-0.3, 0.0, 2.4], [1.15, 1.15, 1.15]), egg(cfg, head, V3::splat(1.05))]),
        hull(&[e([-2.4, 0.0, 1.9], [0.6, 0.5, 0.55]), e([-3.1, 0.0, 0.7], [tip, tip, tip])]),
    ];
    for s in [-1.0, 1.0] {
        // folded wing with its points over the tail, and a leg
        parts.push(hull(&[e([0.6, s * 1.25, 2.2], [1.6, 0.55, 1.0]), e([4.0, s * 0.75, 2.6], [0.8, 0.5, 0.5])]));
        parts.push(cone(0.8, s * 0.65, -0.8, cfg.pick(0.5, 0.6), cfg.pick(0.5, 0.6), 2.0, cfg.seg(16)));
        if !cfg.fdm {
            parts.push(at_dir(cfg, head, v(-0.5, s * 0.75, 0.43), 0.95, 0.3));
        }
    }
    union(&parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Smoke passes through the open louver: from the room up the shaft, and out through the lowest slot on both sides.
    #[test]
    fn open_louver_lets_smoke_out() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let (top, slab) = (20.0, 2.4 * 2f64.sqrt());
            let roof = prism(&[[-9.0, top - 9.0 - slab], [0.0, top - slab], [9.0, top - 9.0 - slab], [9.0, top - 9.0], [0.0, top], [-9.0, top - 9.0]], -12.0, 12.0);
            let [louver, shaft] = ridge_louver_open(cfg, -2.0, top, 12.0);
            let roof = &(&roof - &shaft) + &louver;
            let bodies = roof.decompose().iter().filter(|b| b.volume() > 0.01).count();
            assert_eq!(bodies, 1, "fdm {fdm}");
            for x in [-5.0, 1.0] {
                let up = rod(v(x, 0.0, top - 8.0), v(x, 0.0, top + 3.0), 0.4, 12);
                assert!((&roof ^ &up).is_empty(), "{x}, fdm {fdm}");
                for s in [-1.0, 1.0] {
                    let z = top - 1.6 + if fdm { 0.7 } else { 0.6 };
                    let out = rod(v(x, 1.2 * s, z + 2.7), v(x, 5.0 * s, z - 1.1), 0.3, 12);
                    assert!((&roof ^ &out).is_empty(), "{x} {s}, fdm {fdm}");
                }
            }
        }
    }
}

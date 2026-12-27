//! Wall shells, openings, face textures and gable roofs of the village buildings, from `village/vkit.py`.
use crate::geom::V3;
use crate::kits::village::{arange, bounds, bx, cyl_y, diff, face_ops, hull, hull_points, on_face, prism, union, Opening, CLEAR};
use crate::rng::Rng;
use crate::{Cfg, Manifold};

pub fn shell(w: f64, d: f64, hw: f64, t: f64, floor: f64, chamfer: f64) -> Manifold {
    let mut s = &bx(-w / 2.0, w / 2.0, -d / 2.0, d / 2.0, 0.0, hw)
        - &bx(-w / 2.0 + t, w / 2.0 - t, -d / 2.0 + t, d / 2.0 - t, floor, hw + 1.0);
    if chamfer > 0.0 {
        let a = bx(-w / 2.0 + t, w / 2.0 - t, -d / 2.0 + t, d / 2.0 - t, hw - chamfer, hw - chamfer + 0.01);
        let b = bx(
            -w / 2.0 + t - chamfer - 0.01,
            w / 2.0 - t + chamfer + 0.01,
            -d / 2.0 + t - chamfer - 0.01,
            d / 2.0 - t + chamfer + 0.01,
            hw,
            hw + 0.01,
        );
        s = &s - &hull(&[a, b]).translate(0.0, 0.0, 0.005);
    }
    s
}

pub fn floorboards(w: f64, d: f64, z: f64, t: f64, pitch: f64) -> Manifold {
    let (ix, iy) = (w / 2.0 - t, d / 2.0 - t);
    union(
        &arange(-iy + pitch, iy, pitch)
            .into_iter()
            .map(|y| bx(-ix, ix, y - 0.15, y + 0.15, z - 0.3, z + 0.1))
            .collect::<Vec<_>>(),
    )
}

/// V-shaped cutter along the surface segment p-q with outward unit normal n: 45-degree flanks,
/// 2 * dep wide at the surface, apex dep under it (no thin side walls).
pub fn vgroove(p: V3, q: V3, n: V3, dep: f64, up: f64) -> Manifold {
    let (p, q, n) = (p, q, n);
    let d = (q - p) / (q - p).len();
    let e = n.cross(d);
    let w = dep + up;
    let mut pts: Vec<V3> = Vec::new();
    for c in [p, q] {
        pts.extend([c - n * dep, c + n * up + e * w, c + n * up - e * w]);
    }
    hull_points(&pts)
}

pub fn face_len(face: &str, w: f64, d: f64) -> f64 {
    if matches!(face, "front" | "back") {
        w
    } else {
        d
    }
}

/// Equilateral pointed (Gothic) arch outline in face-local coords: straight jambs up to the
/// springing line, then two arcs of radius w centerd on the opposite springing points, meeting at
/// the apex z0 + h. grow offsets the whole outline outwards (the arcs stay concentric). The arc
/// tangent is 30 degrees off vertical at the apex, so the head prints without supports.
pub fn pointed_shape(cfg: &Cfg, u: f64, z0: f64, w: f64, h: f64, y0: f64, y1: f64, grow: f64, seg: Option<usize>) -> Manifold {
    let seg = seg.unwrap_or(cfg.seg(96));
    let zs = z0 + h - w * 3.0_f64.sqrt() / 2.0;
    let g = grow;
    let jamb = bx(u - w / 2.0 - g, u + w / 2.0 + g, y0, y1, z0, zs);
    let head = &(&cyl_y(u - w / 2.0, zs, w + g, y0, y1, seg) ^ &cyl_y(u + w / 2.0, zs, w + g, y0, y1, seg))
        ^ &bx(u - w / 2.0 - g, u + w / 2.0 + g, y0, y1, zs, z0 + h + g + 1.0);
    &jamb + &head
}

pub fn opening_cut(cfg: &Cfg, o: &Opening, t: f64) -> Manifold {
    let (k, u, z0, w, h) = (o.kind, o.u, o.z0, o.w, o.h);
    if matches!(k, "pointed" | "pointed_door") {
        return pointed_shape(cfg, u, z0, w, h, -3.0, t + 3.0, 0.0, None);
    }
    if k == "round" {
        return cyl_y(u, z0 + h / 2.0, w / 2.0, -3.0, t + 3.0, cfg.seg(48));
    }
    let rect_top = z0 + h - (if matches!(k, "arch" | "arch_door") { w / 2.0 } else { 0.0 });
    let mut c = bx(u - w / 2.0, u + w / 2.0, -3.0, t + 3.0, z0, rect_top);
    if matches!(k, "arch" | "arch_door") {
        c = &c + &cyl_y(u, rect_top, w / 2.0, -3.0, t + 3.0, cfg.seg(48));
    }
    // arrow slit splayed on the inside
    if k == "slit" {
        c = &c
            + &hull(&[
                bx(u - w / 2.0, u + w / 2.0, t * 0.4, t * 0.4 + 0.01, z0, z0 + h),
                bx(u - w * 1.6, u + w * 1.6, t + 0.5, t + 0.51, z0 - 1.0, z0 + h + 1.0),
            ]);
    }
    c
}

/// Coursed stones; `least` > 0 merges end stones shorter than that into their neighbors (no slivers).
pub fn stone_texture(
    l: f64,
    z0: f64,
    z1: f64,
    rng: &mut Rng,
    parity: i64,
    course: [f64; 2],
    length: [f64; 2],
    gap: f64,
    proud: [f64; 2],
    quoins: bool,
    least: f64,
) -> Manifold {
    let mut stones: Vec<Manifold> = Vec::new();
    let mut z = z0;
    let mut row = 0;
    let q = if quoins { 5.2 } else { 0.0 };
    while z < z1 - 0.8 {
        let mut ch = rng.uniform(course[0], course[1]).min(z1 - z);
        // no sliver course at the top
        if z1 - z - ch < 1.6 {
            ch = z1 - z;
        }
        let mut x = -l / 2.0 + q - rng.uniform(0.0, length[0]);
        while x < l / 2.0 - q {
            let mut ln = rng.uniform(length[0], length[1]);
            if least != 0.0 {
                ln = ln.max(-l / 2.0 + q + least - x);
                if l / 2.0 - q - x - ln < least {
                    ln = l / 2.0 - q - x;
                }
            }
            let (xa, xb) = (x.max(-l / 2.0 + q), (x + ln).min(l / 2.0 - q));
            if xb - xa > 1.2 {
                let p = rng.uniform(proud[0], proud[1]);
                stones.push(bx(xa + gap / 2.0, xb - gap / 2.0, -p, 0.3, z + gap / 2.0, z + ch - gap / 2.0));
            }
            x += ln;
        }
        if quoins {
            for s in [-1, 1] {
                let long = (row + parity + i64::from(s > 0)).rem_euclid(2) == 0;
                let ln = if long { 5.0 } else { 3.0 };
                let [xa, xb] = if s > 0 { [l / 2.0 - ln, l / 2.0 + 0.5] } else { [-l / 2.0 - 0.5, -l / 2.0 + ln] };
                stones.push(bx(
                    xa + gap / 2.0 * (s < 0) as i64 as f64,
                    xb - gap / 2.0 * (s > 0) as i64 as f64,
                    -0.5,
                    0.3,
                    z + gap / 2.0,
                    z + ch - gap / 2.0,
                ));
            }
        }
        z += ch;
        row += 1;
    }
    union(&stones)
}

pub fn clapboard_texture(l: f64, z0: f64, z1: f64, rng: &mut Rng, board: f64) -> Manifold {
    let mut boards: Vec<Manifold> = Vec::new();
    for z in arange(z0, z1 - 0.5, board) {
        let zb = (z + board).min(z1);
        // (y, z): thick, beveled bottom edge
        let poly = vec![[0.3, z], [-0.32, z], [-0.5, z + 0.3], [-0.12, zb], [0.3, zb]];
        let mut x = -l / 2.0 - rng.uniform(0.0, 8.0);
        while x < l / 2.0 {
            let ln = rng.uniform(10.0, 22.0);
            let (xa, xb) = (x.max(-l / 2.0), (x + ln).min(l / 2.0));
            if xb - xa > 1.0 {
                boards.push(prism(&poly, xa + 0.15, xb - 0.15));
            }
            x += ln;
        }
    }
    // corner boards
    boards.extend([bx(-l / 2.0 - 0.6, -l / 2.0 + 1.8, -0.8, 0.3, z0, z1), bx(l / 2.0 - 1.8, l / 2.0 + 0.6, -0.8, 0.3, z0, z1)]);
    union(&boards)
}

pub fn brace(xa: f64, za: f64, xb: f64, zb: f64, bw: f64) -> Manifold {
    let l = (xb - xa).hypot(zb - za);
    let ang = (zb - za).atan2(xb - xa).to_degrees();
    let b = bx(0.0, l, -0.6, 0.3, -bw / 2.0, bw / 2.0).rotate(0.0, -ang, 0.0).translate(xa, 0.0, za);
    b
}

pub fn grow(cuts: &[Manifold], g: f64) -> Vec<Manifold> {
    let mut out: Vec<Manifold> = Vec::new();
    for c in cuts {
        let [x0, y0, z0, x1, y1, z1] = bounds(c);
        out.push(bx(x0 - g, x1 + g, y0, y1, z0 - g, z1 + g));
    }
    out
}

/// Half-timber framing (beams 0.6 mm proud) with grain grooves; plaster panels stay flat.
pub fn timber_texture(cfg: &Cfg, l: f64, z0: f64, z1: f64, cuts: &[Manifold], rng: &mut Rng) -> Manifold {
    let bw = 1.8;
    let mut beams: Vec<Manifold> = Vec::new();
    let zm = (z0 + z1) / 2.0;
    beams.extend([bx(-l / 2.0 - 0.6, -l / 2.0 + 2.2, -0.6, 0.3, z0, z1), bx(l / 2.0 - 2.2, l / 2.0 + 0.6, -0.6, 0.3, z0, z1)]);
    beams.extend([
        bx(-l / 2.0, l / 2.0, -0.6, 0.3, z0, z0 + bw),
        bx(-l / 2.0, l / 2.0, -0.6, 0.3, z1 - bw, z1),
        bx(-l / 2.0, l / 2.0, -0.6, 0.3, zm - bw / 2.0, zm + bw / 2.0),
    ]);
    for x in arange(-l / 2.0 + 10.5, l / 2.0 - 6.0, 10.5) {
        beams.push(bx(x - bw / 2.0, x + bw / 2.0, -0.6, 0.3, z0, z1));
    }
    // diagonal braces in the end panels, lower and upper story
    for s in [-1.0, 1.0] {
        for [za, zb] in [[z0 + bw, zm - bw / 2.0], [zm + bw / 2.0, z1 - bw]] {
            let (xa, xb) = (s * (l / 2.0 - 2.2), s * (l / 2.0 - 10.5 + bw / 2.0));
            beams.push(brace(xa, za, xb, zb, bw));
        }
    }
    let mut grain: Vec<Manifold> = Vec::new();
    // resin only: in FDM the beam edge left beside a groove would be < 1 mm
    for b in 0..3 {
        let zz = vec![z0 + 0.6, z1 - 1.2, zm - 0.3][b as usize];
        let z_g = zz + rng.uniform(0.0, 0.4);
        if !cfg.fdm {
            grain.push(bx(-l / 2.0, l / 2.0, -0.7, -0.45, z_g, z_g + 0.25));
        }
    }
    let frame = diff(&union(&beams), &[grow(cuts, 1.6), grain].concat());
    frame
}

pub fn planks(x0: f64, x1: f64, z0: f64, z1: f64, y0: f64, y1: f64, vertical: bool, pitch: f64, groove: f64) -> Manifold {
    let panel = bx(x0, x1, y0, y1, z0, z1);
    let g: Vec<Manifold>;
    if vertical {
        g = arange(x0 + pitch, x1 - 0.5, pitch)
            .into_iter()
            .map(|x| bx(x - 0.17, x + 0.17, y0 - 0.1, y0 + groove, z0 - 0.1, z1 + 0.1))
            .collect::<Vec<_>>();
    } else {
        g = arange(z0 + pitch, z1 - 0.5, pitch)
            .into_iter()
            .map(|z| bx(x0 - 0.1, x1 + 0.1, y0 - 0.1, y0 + groove, z - 0.17, z + 0.17))
            .collect::<Vec<_>>();
    }
    diff(&panel, &g)
}

/// Plank door leaf lying open against the outer wall face (y from -1.0 to 0.05; -1.3 in FDM).
pub fn door_leaf(cfg: &Cfg, x0: f64, x1: f64, z0: f64, z1: f64) -> Manifold {
    let y0 = cfg.pick(-1.0, -1.3);
    let leaf = planks(x0, x1, z0, z1, y0, 0.05, true, 2.6, 0.3);
    // iron straps: they fill the plank grooves beneath them, so no thin bridge is left over a groove
    let straps = [z0 + 4.0, z1 - (x1 - x0) * 0.0 - 5.0]
        .into_iter()
        .map(|z| bx(x0 + 0.4, x1 - 0.4, y0 - 0.3, -0.6, z, z + cfg.fdm_min(0.9, 1.1)))
        .collect::<Vec<_>>();
    let ring = cyl_y(if x1 > 0.0 { x0 + 1.4 } else { x1 - 1.4 }, (z0 + z1) / 2.0, 0.7, -1.6, -0.9, 16);
    union(&[vec![leaf], straps, vec![ring]].concat())
}

pub fn opening_dress(cfg: &Cfg, o: &Opening, style: &str, t: f64) -> Manifold {
    let (k, u_, z0, w, h) = (o.kind, o.u, o.z0, o.w, o.h);
    let mf = cfg.min_feature().max(1.0);
    let mut parts: Vec<Manifold> = Vec::new();
    let cut = opening_cut(cfg, o, t);
    if matches!(k, "window" | "arch" | "round") {
        if k == "round" {
            let cz = z0 + h / 2.0;
            let bars = vec![
                bx(u_ - mf / 2.0, u_ + mf / 2.0, t / 2.0 - 0.5, t / 2.0 + 0.5, z0, z0 + h),
                bx(u_ - w / 2.0, u_ + w / 2.0, t / 2.0 - 0.5, t / 2.0 + 0.5, cz - mf / 2.0, cz + mf / 2.0),
            ];
            let ring = &cyl_y(u_, cz, w / 2.0 + 1.2, -0.5, 0.3, cfg.seg(48)) - &cyl_y(u_, cz, w / 2.0, -1.0, 1.0, cfg.seg(48));
            parts.extend([&union(&bars) ^ &cut, ring.clone()]);
        } else {
            let top = z0 + h - (if k == "arch" { w / 2.0 } else { 0.0 });
            let bars = vec![
                bx(u_ - mf / 2.0, u_ + mf / 2.0, t / 2.0 - 0.5, t / 2.0 + 0.5, z0, z0 + h),
                bx(
                    u_ - w / 2.0,
                    u_ + w / 2.0,
                    t / 2.0 - 0.5,
                    t / 2.0 + 0.5,
                    z0 + (top - z0) * 0.55 - mf / 2.0,
                    z0 + (top - z0) * 0.55 + mf / 2.0,
                ),
            ];
            parts.push(&union(&bars) ^ &cut);
            // sill
            parts.push(bx(u_ - w / 2.0 - 1.0, u_ + w / 2.0 + 1.0, -1.2, 0.5, z0 - 1.0, z0));
            if matches!(style, "timber" | "plank") && k == "window" && o.shutters {
                let sw = w / 2.0;
                // shutter face, plank pitch
                let (sy, sp) = (cfg.pick(-0.9, -1.3), cfg.pick(1.8, 2.6));
                parts.push(planks(u_ - w / 2.0 - 0.3 - sw, u_ - w / 2.0 - 0.3, z0, z0 + h, sy, 0.05, true, sp, 0.3));
                parts.push(planks(u_ + w / 2.0 + 0.3, u_ + w / 2.0 + 0.3 + sw, z0, z0 + h, sy, 0.05, true, sp, 0.3));
            }
        }
    }
    // timber (or dressed-stone) frame following the arch: jambs and head in one ring
    if matches!(k, "pointed" | "pointed_door") {
        let fw = if style != "stone" { 1.4 } else { 2.0 };
        let ring = &pointed_shape(cfg, u_, z0, w, h, -0.6, 0.3, fw, None)
            - &pointed_shape(cfg, u_, z0 - 1.0, w, h + 1.0, -1.0, 1.0, 0.0, None);
        parts.push(ring.clone());
        if k == "pointed" {
            // mullion
            parts.push(&bx(u_ - mf / 2.0, u_ + mf / 2.0, t / 2.0 - 0.5, t / 2.0 + 0.5, z0, z0 + h) ^ &cut);
            // sill
            parts.push(bx(u_ - w / 2.0 - fw - 0.6, u_ + w / 2.0 + fw + 0.6, -1.2, 0.5, z0 - 1.0, z0));
        }
    }
    if matches!(k, "window" | "door") {
        if matches!(style, "timber" | "plank") {
            // lintel
            parts.push(bx(u_ - w / 2.0 - 1.6, u_ + w / 2.0 + 1.6, -0.6, 0.3, z0 + h, z0 + h + 1.8));
            parts.push(bx(u_ - w / 2.0 - 1.6, u_ - w / 2.0, -0.6, 0.3, z0, z0 + h));
            parts.push(bx(u_ + w / 2.0, u_ + w / 2.0 + 1.6, -0.6, 0.3, z0, z0 + h));
        } else {
            // stone lintel and jambs
            parts.push(bx(u_ - w / 2.0 - 2.0, u_ + w / 2.0 + 2.0, -0.7, 0.3, z0 + h, z0 + h + 2.6));
            for s in [-1.0, 1.0] {
                for zz in arange(z0, z0 + h - 0.1, 3.4) {
                    let x_in = u_ + s * w / 2.0;
                    let wide = if (((zz - z0) / 3.4) as i64).rem_euclid(2) == 0 { 2.2 } else { 1.4 };
                    parts.push(bx(
                        x_in.min(x_in + s * wide),
                        x_in.max(x_in + s * wide),
                        -0.6,
                        0.3,
                        zz + 0.2,
                        (zz + 3.2).min(z0 + h),
                    ));
                }
            }
        }
    }
    if matches!(k, "arch" | "arch_door") && style == "stone" {
        let top = z0 + h - w / 2.0;
        let ring = &(&cyl_y(u_, top, w / 2.0 + 2.0, -0.7, 0.3, cfg.seg(48)) - &cyl_y(u_, top, w / 2.0, -1.0, 1.0, cfg.seg(48)))
            - &bx(u_ - w, u_ + w, -1.0, 1.0, top - w, top);
        parts.push(ring);
        for s in [-1.0, 1.0] {
            parts.push(bx(
                (u_ + s * w / 2.0).min(u_ + s * (w / 2.0 + 2.0)),
                (u_ + s * w / 2.0).max(u_ + s * (w / 2.0 + 2.0)),
                -0.7,
                0.3,
                z0,
                top,
            ));
        }
    }
    if !o.leaf.is_empty() {
        let arch = k == "arch_door";
        let lw = if o.leaf == "both" { w / 2.0 } else { w };
        let sides = if o.leaf == "both" { vec!["left", "right"] } else { vec![o.leaf] };
        for sd in sides.iter().copied() {
            let gap = if style == "stone" { 2.4 } else { 1.9 };
            if sd == "right" {
                let x0 = u_ + w / 2.0 + gap;
                parts.push(door_leaf(cfg, x0, x0 + lw, z0, z0 + h - (if arch { w / 2.0 - lw / 2.0 } else { 0.0 })));
            } else {
                let x1 = u_ - w / 2.0 - gap;
                parts.push(door_leaf(cfg, x1 - lw, x1, z0, z0 + h - (if arch { w / 2.0 - lw / 2.0 } else { 0.0 })));
            }
        }
    }
    union(&parts)
}

/// Wall shell with textured faces. faces: {face: [opening dicts]}.
/// style: 'stone' | 'plank' | 'timber'; plinth > 0 adds a stone course band below timber/plank.
pub fn walls(
    cfg: &Cfg,
    w: f64,
    d_: f64,
    hw: f64,
    faces: &[(&str, Vec<Opening>)],
    style: &str,
    rng: &mut Rng,
    plinth: f64,
    chamfer: f64,
    t: f64,
    floor: f64,
) -> Manifold {
    let s = shell(w, d_, hw, t, floor, chamfer);
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    for (i, face) in ["front", "right", "back", "left"].into_iter().enumerate() {
        let ops = face_ops(&faces, face);
        let l = face_len(face, w, d_);
        let lc = ops.iter().map(|o| opening_cut(cfg, o, t)).collect::<Vec<_>>();
        let zt = if style != "stone" { plinth } else { 0.0 };
        let mut tex: Vec<Manifold> = Vec::new();
        if style == "stone" {
            tex.push(stone_texture(l, 0.0, hw, rng, (i % 2) as i64, [3.0, 3.8], [4.0, 7.5], 0.35, [0.15, 0.4], true, 0.0));
        } else {
            if plinth > 0.0 {
                tex.push(stone_texture(
                    l,
                    0.0,
                    plinth,
                    rng,
                    (i % 2) as i64,
                    [3.0, 3.8],
                    [4.0, 7.5],
                    0.35,
                    [0.3, 0.6],
                    false,
                    0.0,
                ));
            }
            if style == "plank" {
                tex.push(clapboard_texture(l, zt, hw, rng, 3.0));
            } else {
                tex.push(timber_texture(cfg, l, zt, hw, &lc, rng));
            }
        }
        let t_all = diff(&union(&tex), &lc);
        adds.push(on_face(&t_all, face, w, d_));
        for o in ops {
            adds.push(on_face(&opening_dress(cfg, o, style, t), face, w, d_));
        }
        for c in &lc {
            cuts.push(on_face(c, face, w, d_));
        }
    }
    union(&[vec![diff(&s, &cuts)], adds].concat())
}

/// Locating lip that drops inside a wall shell of outer size w x d.
/// With chamfer > 0 it widens at 45 degrees into a matching wall-top chamfer.
pub fn lip_frame(w: f64, d: f64, z_top: f64, depth: f64, t: f64, width: f64, chamfer: f64) -> Manifold {
    let (ix, iy) = (w / 2.0 - t - CLEAR, d / 2.0 - t - CLEAR);
    let mut f = &bx(-ix, ix, -iy, iy, z_top - depth, z_top)
        - &bx(-ix + width, ix - width, -iy + width, iy - width, z_top - depth - 1.0, z_top + 1.0);
    if chamfer > 0.0 {
        let c = chamfer - CLEAR * 0.7;
        let a = bx(-ix, ix, -iy, iy, z_top - c, z_top - c + 0.01);
        let b = bx(-ix - c, ix + c, -iy - c, iy + c, z_top - 0.01, z_top);
        let ring = &hull(&[a, b]) - &bx(-ix + width, ix - width, -iy + width, iy - width, z_top - 5.0, z_top + 1.0);
        f = &f + &ring;
    }
    f
}

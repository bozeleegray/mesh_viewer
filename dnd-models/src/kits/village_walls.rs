//! Wall shells, openings, face textures and gable roofs of the village buildings, from `village/vkit.py`.
use crate::geom::{v, M3, V3};
use crate::kits::village::{
    arange, bounds, bx, cyl_x, cyl_y, diff, face_ops, hull, hull_points, minmax, on_face, place, prism, prism_on, union,
    GableInfo, Opening, CLEAR, DRESS,
};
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

pub fn floor_flags(w: f64, d: f64, z: f64, rng: &mut Rng, t: f64, size: f64) -> Manifold {
    let (ix, iy) = (w / 2.0 - t, d / 2.0 - t);
    let mut g: Vec<Manifold> = Vec::new();
    for y in arange(-iy + size, iy - 1.0, size) {
        g.push(bx(-ix, ix, y - 0.2, y + 0.2, z - 0.3, z + 0.1));
        let xs = arange(-ix + rng.uniform(1.0, size), ix - 1.0, size);
        for x in xs.iter().copied() {
            g.push(bx(x - 0.2, x + 0.2, y - size, y, z - 0.3, z + 0.1));
        }
    }
    union(&g)
}

/// Shingle / slate / thatch rows in slope-local coords (a = up-slope, b = normal, e = along ridge).
pub fn roof_rows(cfg: &Cfg, length: f64, slope_len: f64, kind: &str, rng: &mut Rng, row: Option<f64>) -> Manifold {
    let (mut rows, mut slits) = (Vec::new(), Vec::new());
    // the heavy stone slabs have deep rows and thick butts
    let row = row.unwrap_or(match kind {
        "thatch" => 3.4,
        "slab" => 6.0,
        "slate" => 2.6,
        _ => 3.0,
    });
    let n = (slope_len / row).floor() as i64;
    for k in 0..n + 1 {
        let r0 = k as f64 * row;
        let r1 = (r0 + row + 0.8).min(slope_len);
        if r1 - r0 < row {
            break;
        }
        let end = match kind {
            "thatch" => vec![[r1, 0.3], [r0 + 1.0, 1.4], [r0 + 0.3, 1.45], [r0, 1.1]],
            "slab" => vec![[r1, 0.4], [r0 + 0.7, 1.5], [r0, 1.1]],
            "slate" => vec![[r1, 0.25], [r0 + 0.35, 0.8], [r0, 0.5]],
            _ => vec![[r1, 0.3], [r0 + 0.4, 0.9], [r0, 0.6]],
        };
        let prof = [vec![[r0, -0.3], [r1, -0.3]], end].concat();
        rows.push(prism_on(&prof, -length / 2.0, length / 2.0, M3::ID, V3::splat(0.0)));
        let mut e = -length / 2.0 + 1.0 + rng.uniform(0.0, 2.5);
        // reed grooves on the butt; FDM: wider, sparser grooves so every reed is >= 1.5 mm
        if kind == "thatch" {
            let (gw, gap) = cfg.choose((0.3, [1.05, 1.6]), (0.5, [2.0, 3.0]));
            while e < length / 2.0 - 0.8 {
                slits.push(bx(r0 - 0.1, r0 + 1.6, 0.85 + rng.uniform(0.0, 0.2), 2.0, e, e + gw));
                e += rng.uniform(gap[0], gap[1]);
            }
        } else {
            let [wmin, wmax] = match kind {
                "shingle" => [2.6, 4.4],
                "slab" => [6.5, 10.0],
                _ => [3.4, 5.0],
            };
            let hw = if kind == "slab" { cfg.pick(0.25, 0.4) } else { 0.17 };
            // FDM slab: the end slate of each row is at least 1.0 mm wide (a 0.6 mm end fin is fragile, #506)
            let em = if cfg.fdm && kind == "slab" { 0.4 } else { 0.0 };
            e += em;
            while e < length / 2.0 - 1.0 - em {
                slits.push(bx(r0 - 0.1, (r0 + row).min(slope_len), -0.2, 2.0, e - hw, e + hw));
                e += rng.uniform(wmin, wmax);
            }
        }
    }
    diff(&union(&rows), &slits)
}

pub fn halfspace_y(s: f64, y0: f64) -> Manifold {
    let big = 500.0;
    if s > 0.0 {
        bx(-big, big, y0, big, -big, big)
    } else {
        bx(-big, big, -big, y0, -big, big)
    }
}

/// From the frame of a roof slope (a up the slope, b away from it, e along the eave) to o + a dir + b n + e x.
pub fn slope_xf(m: &Manifold, o: V3, x: V3, dir: V3, n: V3) -> Manifold {
    place(m, M3([dir, n, x]), o)
}

/// Removable gable roof, ridge along X, sitting on a w x d shell of height hw.
/// gable_ops: openings for the front (-X... see code) gable, in gable-local coords.
/// row: roof-row pitch along the slope (default per kind; larger for big stone slabs).
/// Returns the roof piece in assembled position.
pub fn gable_roof(
    cfg: &Cfg,
    w: f64,
    d_: f64,
    hw: f64,
    rng: &mut Rng,
    pitch: f64,
    kind: &str,
    oe: f64,
    og: f64,
    t: f64,
    gable: &str,
    gable_ops: Option<&[Opening]>,
    chimney: Option<[f64; 3]>,
    lip_depth: f64,
    row: Option<f64>,
) -> (Manifold, GableInfo) {
    let p = pitch.to_radians();
    let tp = p.tan();
    let tv = t / p.cos();
    let ye = d_ / 2.0 + oe;
    let z_u = |y: f64| hw + (d_ / 2.0 - y.abs()) * tp;
    let (r_und, r_top) = (z_u(0.0), z_u(0.0) + tv);
    let xe = w / 2.0 + og;
    // blunt eave: short horizontal soffit instead of a knife edge
    let sf = cfg.pick(0.9, 1.4);
    let slab = prism(
        &[
            [-ye, z_u(ye) + sf],
            [-ye + sf / tp, z_u(ye) + sf],
            [0.0, r_und],
            [ye - sf / tp, z_u(ye) + sf],
            [ye, z_u(ye) + sf],
            [ye, z_u(ye) + tv],
            [0.0, r_top],
            [-ye, z_u(ye) + tv],
        ],
        -xe,
        xe,
    );
    let under_top = prism(
        &[[-ye, hw - lip_depth - 1.0], [ye, hw - lip_depth - 1.0], [ye, z_u(ye) + tv], [0.0, r_top], [-ye, z_u(ye) + tv]],
        -xe,
        xe,
    );
    let tri = vec![[-d_ / 2.0, hw], [d_ / 2.0, hw], [0.0, r_und + 0.2]];
    let mut parts = vec![slab];
    // gable end walls over the end walls of the shell
    for s in [-1.0, 1.0] {
        let [x0, x1] = if s > 0.0 { [w / 2.0 - t, w / 2.0] } else { [-w / 2.0, -w / 2.0 + t] };
        let g = prism(&tri, x0, x1);
        parts.push(g.clone());
    }
    // gable texture (outer faces) and openings
    let (mut gtex, mut gcut) = (Vec::new(), Vec::new());
    for s in [-1.0, 1.0] {
        let xo = s * w / 2.0;
        if gable == "plank" {
            // clipped to the gable triangle: no slots through the eaves
            for y in arange(-d_ / 2.0 + 2.6, d_ / 2.0, 2.6) {
                gcut.push(&bx(xo - 0.3, xo + 0.3, y - 0.17, y + 0.17, hw - 0.1, r_und + 1.0) ^ &prism(&tri, xo - 1.0, xo + 1.0));
            }
        } else if gable == "timber" {
            for y in [-d_ / 4.0, 0.0, d_ / 4.0] {
                gtex.push(bx(
                    xo - 0.6 * (s < 0.0) as i64 as f64 - 0.3 * (s > 0.0) as i64 as f64,
                    xo + 0.6 * (s > 0.0) as i64 as f64 + 0.3 * (s < 0.0) as i64 as f64,
                    y - 0.9,
                    y + 0.9,
                    hw,
                    r_und,
                ));
            }
            gtex.push(bx(xo - 0.6, xo + 0.6, -d_ / 2.0, d_ / 2.0, hw, hw + 1.8));
            gtex.push(bx(xo - 0.6, xo + 0.6, -d_ / 2.0, d_ / 2.0, hw + d_ / 4.0 * tp - 0.9, hw + d_ / 4.0 * tp + 0.9));
            let n_t = 5.0;
            let inside = prism(&tri, xo - 1.0, xo + 1.0);
            for g in gtex.iter_mut().rev().take(n_t as usize) {
                *g = &*g ^ &inside;
            }
        } else if gable == "stone" {
            let st = stone_texture(d_, hw, r_und, rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.15, 0.4], false, 0.0);
            let st = st.rotate(0.0, 0.0, if s < 0.0 { -90.0 } else { 90.0 }).translate(xo, 0.0, 0.0);
            gtex.push(&st ^ &prism(&tri, xo - 1.0, xo + 1.0));
        }
    }
    if let Some(gable_ops) = gable_ops {
        for o in gable_ops {
            let loc = opening_cut(cfg, o, t);
            let dress = opening_dress(cfg, o, if gable != "plank" { gable } else { "plank" }, t);
            // gable-local frame: face the -X end, x along +Y?  Use the front (-X) gable: map via rotate -90
            let dress = dress.rotate(0.0, 0.0, -90.0).translate(-w / 2.0, 0.0, 0.0);
            // the plank grooves do not slit the window trim
            gcut = gcut.iter().map(|c| c - &dress).collect::<Vec<_>>();
            gcut.push(loc.rotate(0.0, 0.0, -90.0).translate(-w / 2.0, 0.0, 0.0));
            gtex.push(dress);
        }
    }
    parts.extend(gtex);
    // rows on both slopes
    let sl = ye / p.cos();
    for s in [-1.0, 1.0] {
        let dir = v(0.0, -s * p.cos(), p.sin());
        let n = v(0.0, s * p.sin(), p.cos());
        let x = dir.cross(n);
        let big_o = v(0.0, s * ye, z_u(ye) + tv);
        let rows = roof_rows(cfg, 2.0 * xe, sl, kind, rng, row);
        parts
            .push(&(&place(&rows, M3([dir, n, x]), big_o) ^ &bx(-xe, xe, -ye, ye, hw - 6.0, r_top + 3.0)) ^ &halfspace_y(s, 0.0));
    }
    if kind == "thatch" {
        parts.push(cyl_x(0.0, r_top - 0.2, 3.4, -xe, xe, cfg.seg(48)));
    } else {
        parts.push(cyl_x(0.0, r_top - 0.2, 2.0, -xe, xe, cfg.seg(48)));
    }
    // locating lip
    let (ix, iy) = (w / 2.0 - t - CLEAR, d_ / 2.0 - t - CLEAR);
    let mut rails = vec![bx(-ix, ix, -iy, -iy + 1.6, hw - lip_depth, r_top), bx(-ix, ix, iy - 1.6, iy, hw - lip_depth, r_top)];
    for s in [-1.0, 1.0] {
        rails.push(bx(
            s * ix - 1.6 * (s > 0.0) as i64 as f64,
            s * ix + 1.6 * (s < 0.0) as i64 as f64,
            -iy,
            iy,
            hw - lip_depth,
            hw + 0.2,
        ));
        let [xa, xb] = minmax(s * (ix - 1.6), s * (w / 2.0 - t + 0.1));
        // bridge from the lip up into the gable wall
        rails.push(bx(xa, xb, -iy, iy, hw, hw + 2.0));
    }
    parts.push(&union(&rails) ^ &under_top);
    if let Some(chimney) = chimney {
        let [cx, cy, cw] = chimney;
        let top = r_top + 6.0;
        let ch = bx(cx - cw / 2.0, cx + cw / 2.0, cy - cw / 2.0, cy + cw / 2.0, hw - lip_depth, top);
        let tex = arange(hw + 1.0, top - 1.0, 2.6)
            .into_iter()
            .map(|z| {
                &bx(cx - cw / 2.0 - 0.1, cx + cw / 2.0 + 0.1, cy - cw / 2.0 - 0.1, cy + cw / 2.0 + 0.1, z, z + 0.3)
                    - &bx(cx - cw / 2.0 + 0.3, cx + cw / 2.0 - 0.3, cy - cw / 2.0 + 0.3, cy + cw / 2.0 - 0.3, z - 1.0, z + 1.0)
            })
            .collect::<Vec<_>>();
        let cap = bx(cx - cw / 2.0 - 0.6, cx + cw / 2.0 + 0.6, cy - cw / 2.0 - 0.6, cy + cw / 2.0 + 0.6, top, top + 1.2);
        let flue = bx(cx - cw / 2.0 + 1.2, cx + cw / 2.0 - 1.2, cy - cw / 2.0 + 1.2, cy + cw / 2.0 - 1.2, top - 3.0, top + 2.0);
        parts.push(diff(&union(&[diff(&ch, &tex), cap]), &[flue]));
    }
    // the underside meets the shell at its outer edge and falls from there: make room for the wall dressing (#1649).
    // A short overhang is cut through to its edge: what would hang outside the step is too thin to print
    let [xd, yd] = [og, oe].map(|o| if o > DRESS + 1.0 { DRESS } else { o + 0.1 });
    let room = bx(-w / 2.0 - xd, w / 2.0 + xd, d_ / 2.0, d_ / 2.0 + yd, z_u(ye) - 1.0, hw);
    gcut.extend([room.clone(), room.mirror([0.0, 1.0, 0.0])]);
    let roof = diff(&union(&parts), &gcut);
    (roof, GableInfo { ridge_top: r_top, ridge_under: r_und })
}

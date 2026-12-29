//! Tents, carts, tack and furniture of the Steppe Nomad Camp, from `village/steppe_kit.py`.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::desert::{lip_gap, ring_lip};
use crate::kits::steppe::{cloud_scroll, eagle_relief, frame, horse_relief, GP};
use crate::kits::village::{
    arange, at, bx, cone, cyl, cyl_x, cylinder, hull, hull_points, linspace_open, minmax, nonzero, place, revolve, rod, section,
    sphere, union, T,
};
use crate::kits::village_props::stitch_seam;
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use manifold_csg::{CrossSection, JoinType};
use std::f64::consts::PI;

pub const ZUP: [f64; 3] = [0.0, 0.0, 1.0];

/// Ring of hearth stones round an ash bed with embers.
pub fn hearth_ring(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, rng: &mut Rng, n: i64) -> Manifold {
    let mut parts = vec![cyl(x, y, z - 0.1, r - 0.5, 0.45, 24)];
    for k in 0..n {
        let a = 2.0 * PI * k as f64 / n as f64 + rng.uniform(-0.1, 0.1);
        let sr = rng.uniform(0.8, 1.1);
        parts.push(sphere(1.0, 12).scale(sr * 1.2, sr, sr * 0.75).rotate(0.0, 0.0, a.to_degrees()).translate(
            x + r * a.cos(),
            y + r * a.sin(),
            z + 0.25,
        ));
    }
    for _ in 0..4 {
        let [ex, ey] = [rng.uniform(-r * 0.4, r * 0.4), rng.uniform(-r * 0.4, r * 0.4)];
        parts.push(rod(
            v(x + ex - 0.8, y + ey, z + 0.6),
            v(x + ex + 0.8, y + ey + rng.uniform(-0.5, 0.5), z + 0.6),
            cfg.pick(0.4, 0.5),
            8,
        ));
    }
    union(&parts)
}

/// Solid through elliptical sections [(z, a, b)], hulled pair by pair.
pub fn loft(cfg: &Cfg, sections: &[[f64; 3]], sg: usize) -> Manifold {
    let disc = sections
        .iter()
        .copied()
        .map(|[z, a, b]| cyl(0.0, 0.0, 0.0, 1.0, 0.02, cfg.seg(sg)).scale(a, b, 1.0).translate(0.0, 0.0, z))
        .collect::<Vec<_>>();
    union(&disc.windows(2).map(|w| (&w[0], &w[1])).map(|(p, q)| hull(&[p.clone(), q.clone()])).collect::<Vec<_>>())
}

/// Torus of radius R and tube radius cr centerd on the origin, its axis along X, Y or Z.
pub fn horses_ring(r: f64, cr: f64, axis: &str) -> Manifold {
    let m = revolve(&CrossSection::circle(cr, 8 as i32).translate(r, 0.0), 20);
    match axis {
        "x" => m.rotate(0.0, 90.0, 0.0),
        "y" => m.rotate(90.0, 0.0, 0.0),
        "z" => m,
        _ => unreachable!(),
    }
}

/// Felt floor rug with a raised border and corner scrolls (resin) or a plain border (FDM).
pub fn felt_rug(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, motif: bool) -> Manifold {
    let th = cfg.pick(0.6, 0.9);
    let m = bx(x0, x1, y0, y1, z - 0.1, z + th);
    let bw = cfg.pick(0.65, 0.9);
    let mut m = &m
        + &(&bx(x0 + 0.6, x1 - 0.6, y0 + 0.6, y1 - 0.6, z + th - 0.1, z + th + 0.3)
            - &bx(x0 + 0.6 + bw, x1 - 0.6 - bw, y0 + 0.6 + bw, y1 - 0.6 - bw, z, z + th + 1.0));
    if motif && (x1 - x0).min(y1 - y0) > 8.0 {
        let fr = frame(v((x0 + x1) / 2.0, (y0 + y1) / 2.0, z + th), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0));
        m = &m + &cloud_scroll(cfg, &fr, (x1 - x0).min(y1 - y0) * 0.55, None);
    }
    m
}

/// Recurved composite bow, strung, lying in the plane (fr_u along the bow, fr_v the belly side).
pub fn bow(cfg: &Cfg, fr_o: V3, fr_u: V3, fr_v: V3, l: f64) -> Manifold {
    let [o, u_, v_] = [fr_o, fr_u, fr_v].map(|a| a);
    let br = cfg.pick(0.45, 0.55);
    let mut pts: Vec<V3> = Vec::new();
    for i in 0..13 {
        let t = -1.0 + 2.0 * i as f64 / 12.0;
        let bulge = 1.3 * (1.0 - t * t) - 0.5 * (t.abs() - 0.75).max(0.0) * 4.0;
        pts.push(o + u_ * (t * l / 2.0) + v_ * bulge);
    }
    let mut parts = [
        pts.windows(2).map(|w| (w[0], w[1])).map(|(p, q)| rod(p, q, br, 8)).collect::<Vec<_>>(),
        pts[1..pts.len() - 1].iter().copied().map(|p| at(&sphere(br, 8), p)).collect::<Vec<_>>(),
    ]
    .concat();
    parts.push(rod(pts[1], pts[pts.len() - 2], cfg.pick(0.36, 0.5), 8));
    union(&parts)
}

/// n helical laths of horizontal section radius rr round radius r, from z0 up h, rising at slope degrees.
pub fn helices(r: f64, z0: f64, h: f64, rr: f64, n: i64, sign: f64, phase: f64, slope: f64) -> Manifold {
    let tw = (h / slope.to_radians().tan() / r).to_degrees() * sign;
    let circ = CrossSection::circle(rr, 10 as i32);
    let mut cs = CrossSection::empty();
    for k in 0..n {
        let a = (phase + 360.0 * k as f64 / n as f64).to_radians();
        cs = &cs + &circ.translate(r * a.cos(), r * a.sin());
    }
    Manifold::extrude_with_options(&cs, h, ((tw.abs() / 4.0) as i64 + 2) as i32, tw, 1.0, 1.0).translate(0.0, 0.0, z0)
}

pub fn door_cut(dw: f64, dh: f64, r: f64) -> Manifold {
    bx(-dw / 2.0, dw / 2.0, -r - 5.0, 0.0, GP - 0.05, GP + dh)
}

/// Round felt wall of outer radius R and height hw on the plate, with a door dw x dh at the front.
/// Returns (wall, door_keep): the wall solid with door frame, laths, ropes and lip, and a keep-out
/// volume for furniture round the door swing.
pub fn tent_wall(cfg: &Cfg, r: f64, hw: f64, dw: f64, dh: f64, seams: i64, bands: &[f64], leaves: bool) -> [Manifold; 2] {
    let ri = r - T;
    let zt = GP + hw;
    let sg = cfg.seg(128);
    let wall = &cyl(0.0, 0.0, GP - 0.1, r, hw + 0.1, sg) - &cyl(0.0, 0.0, GP - 1.0, ri, hw + 2.0, sg);
    // felt skirt at the foot and the upper felt layer (45-degree lower edge), both proud of the wall
    let sk = 0.55;
    let prof = vec![[ri + 0.5, GP - 0.1], [r + sk, GP - 0.1], [r + sk, GP + 2.4], [r, GP + 2.4 + sk], [ri + 0.5, GP + 2.4 + sk]];
    let mut parts = vec![wall, revolve(&section(&prof), sg)];
    let zl = GP + hw * 0.47;
    let prof = vec![[ri + 0.5, zl], [r, zl], [r + sk, zl + sk], [r + sk, zt], [ri + 0.5, zt]];
    parts.push(revolve(&section(&prof), sg));
    // panel seams with stitches (skip the door sector)
    for k in 0..seams {
        let a = (90.0 + 360.0 * (k as f64 + 0.5) / seams as f64).to_radians();
        let (c, s) = (a.cos(), a.sin());
        if s < 0.0 && (r * c).abs() < dw / 2.0 + 4.0 {
            continue;
        }
        let nrm = [c, s, 0.0];
        let (p0, p1) = ([c * (r + sk), s * (r + sk), GP + 3.2], [c * (r + sk), s * (r + sk), zt - 1.0]);
        parts.push(stitch_seam(cfg, V3(p0), V3(p1), cfg.pick(0.5, 0.7), (hw / 3.5) as i64, V3(nrm)));
    }
    // rope bands
    let rr = cfg.pick(0.55, 0.7);
    for f in bands.iter().copied() {
        let z = GP + hw * f;
        let rb = r + (if z > zl { sk } else { 0.0 }) + rr * 0.5;
        parts.push(revolve(&CrossSection::circle(rr, 12 as i32).translate(rb, z), sg));
        // rope ties: small knots on the band
        for k in 0..4 {
            let a = (45.0 + 90.0 * k as f64).to_radians();
            parts.push(sphere(rr * 1.6, 12).scale(1.0, 1.0, 0.8).translate(rb * a.cos(), rb * a.sin(), z));
        }
    }
    let fx = dw / 2.0 + 1.8;
    let yin = -(ri * ri - fx * fx).sqrt() + 0.6;
    let frame_box = bx(-fx, fx, -r - 1.0, yin, GP - 0.1, GP + dh + 2.2);
    let shell = union(&parts);
    // keep the skirt under the frame
    let shell = &(&shell - &bx(-fx, fx, -r - 5.0, yin - 0.2, GP + 2.6 + sk, GP + dh + 2.8))
        + &(&union(&parts[..2]) ^ &bx(-fx, fx, -r - 5.0, 0.0, GP - 1.0, GP + 2.6 + sk));
    // inner lattice wall: two sets of crossing helical laths, a head band and a foot band
    let n = (2.0 * PI * ri / 3.6) as i64;
    let lr = cfg.pick(0.5, 0.7);
    let rl = ri - lr * 0.55;
    let (zl0, hl) = (GP + 0.6, hw - 1.6);
    let lat = &helices(rl, zl0, hl, lr, n, 1.0, 0.0, 52.0) + &helices(rl, zl0, hl, lr, n, -1.0, 180.0 / n as f64, 52.0);
    let hb = cfg.pick(0.6, 0.8);
    let lat = &lat + &revolve(&CrossSection::square(hb * 1.6, hb * 1.4, false).translate(ri - hb * 1.2, zt - 1.0 - hb * 1.4), sg);
    let lat = &lat + &revolve(&CrossSection::square(hb * 1.6, 1.8, false).translate(ri - hb * 1.2, GP - 0.1), sg);
    let mut shell = &shell + &(&lat - &bx(-fx, fx, -r - 5.0, 0.0, GP - 1.0, GP + dh + 2.3));
    // door-side stiles closing the lattice ends
    for sx in [-1.0, 1.0] {
        let y0 = -(ri * ri - fx * fx).sqrt() - 0.3;
        let y1 = -((ri - 1.4).powi(2) - fx * fx).max(1.0).sqrt();
        let [x0, x1] = if sx > 0.0 { [fx - 0.1, fx + 1.4] } else { [-fx - 1.4, -fx + 0.1] };
        shell = &shell + &(&bx(x0, x1, y0, y1, GP - 0.1, zt - 0.4) ^ &cyl(0.0, 0.0, GP - 1.0, ri + 0.5, hw + 2.0, sg));
    }
    let shell = &shell - &door_cut(dw, dh, r);
    // painted door frame: posts, lintel with a scroll, threshold
    let mut fr_parts = vec![
        &frame_box - &bx(-dw / 2.0, dw / 2.0, -r - 5.0, 0.0, GP + 0.6, GP + dh),
        bx(-fx - 0.4, fx + 0.4, -r - 1.4, yin, GP + dh + 2.2, GP + dh + 3.0),
    ];
    // raised border strip on each post
    for sx in [-1.0, 1.0] {
        let x = sx * (dw / 2.0 + 0.9);
        let sw = cfg.pick(0.4, 0.55);
        fr_parts.push(bx(x - sw, x + sw, -r - 1.35, -r - 0.9, GP + 1.2, GP + dh - 0.4));
    }
    fr_parts.push(cloud_scroll(
        cfg,
        &frame(v(0.0, -r - 1.0, GP + dh + 1.1), v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0)),
        (dw - 1.0).min(10.0),
        None,
    ));
    let mut parts = [vec![shell], fr_parts].concat();
    let keep = bx(-dw / 2.0 - 1.0, dw / 2.0 + 1.0, -r, -r + 9.0, GP, GP + dh);
    if leaves {
        let lt = cfg.pick(1.0, 1.2);
        let lw = dw / 2.0 - 0.2;
        for sx in [-1.0_f64, 1.0] {
            let (hx, hy) = (sx * (dw / 2.0), -(ri * ri - (dw / 2.0).powi(2)).sqrt() + lt + 0.2);
            let leaf = bx(0.0, lw, -lt / 2.0, lt / 2.0, GP - 0.1, GP + dh - 0.6);
            let pan = vec![
                bx(0.6, lw - 0.6, -lt / 2.0 - 0.35, -lt / 2.0 + 0.05, GP + 1.4, GP + dh * 0.45),
                bx(0.6, lw - 0.6, -lt / 2.0 - 0.35, -lt / 2.0 + 0.05, GP + dh * 0.5, GP + dh - 2.0),
            ];
            let mut leaf = union(&[vec![leaf], pan].concat());
            // painted scroll on the upper panel (outer face, -Y when closed)
            if lw > 4.0 {
                leaf = &leaf
                    + &cloud_scroll(
                        cfg,
                        &frame(v(lw / 2.0, -lt / 2.0 - 0.3, GP + dh * 0.72), v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0)),
                        (lw - 1.6).min(5.0),
                        Some(cfg.pick(1.0, 0.7)),
                    );
            }
            if sx > 0.0 {
                leaf = leaf.mirror([1.0, 0.0, 0.0]);
            }
            parts.push(leaf.rotate(0.0, 0.0, 100.0 * -sx).translate(hx, hy, 0.0));
        }
    }
    let lip = ring_lip(cfg, ri, zt, 0.0, None);
    [union(&[parts, vec![lip]].concat()), keep]
}

/// Round felt tent with its center at (cx, cy) and `inside` (parts about the tent center). Returns
/// (solid, keep-out for the ground, ri, zt).
pub fn tent(
    cfg: &Cfg,
    cx: f64,
    cy: f64,
    inside: &[Manifold],
    r: f64,
    hw: f64,
    dw: f64,
    dh: f64,
) -> (Manifold, Manifold, f64, f64) {
    let [wall, _] = tent_wall(cfg, r, hw, dw, dh, 6, &[0.22, 0.52, 0.82], true);
    let keep = &cyl(cx, cy, -1.0, r + 1.0, 60.0, cfg.seg(64))
        + &bx(cx - dw / 2.0 - 2.5, cx + dw / 2.0 + 2.5, cy - r - 2.2, cy, -1.0, 60.0);
    (union(&[vec![wall], inside.to_vec()].concat()).translate(cx, cy, 0.0), keep, r - T, GP + hw)
}

/// Rope through the points: rods joined by spheres.
pub fn horses_rope(pts: &[V3], rr: f64, closed: bool) -> Manifold {
    let mut pts = pts.to_vec();
    if closed {
        pts.push(pts[0]);
    }
    let mut parts: Vec<Manifold> =
        pts.windows(2).filter(|w| (w[1] - w[0]).len() > 0.05).map(|w| rod(w[0], w[1], rr, 8)).collect();
    let end = if closed { pts.len() } else { pts.len() - 1 };
    parts.extend(pts[1..end].iter().map(|&p| at(&sphere(rr, 8), p)));
    union(&parts)
}

pub fn horses_clip(m: &Manifold, hx: f64, hy: f64) -> Manifold {
    m ^ &bx(-hx, hx, -hy, hy, -1.0, 300.0)
}

/// Inner roof profile [(r, z)] from (ri, zt) to (rc, ztop): slopes is (eave, crown) in degrees,
/// interpolated; drum = (r1, h) inserts a vertical drum of height h at radius r1 (two-tier roof).
pub fn roof_profile(ri: f64, zt: f64, rc: f64, slopes: [f64; 2], drum: Option<[f64; 2]>) -> Vec<[f64; 2]> {
    let (mut r, mut z) = (ri, zt);
    let mut pts = vec![[r, z]];
    let segs = drum.map_or(vec![[ri, rc]], |d| vec![[ri, d[0]], [d[0], rc]]);
    let steps = 24;
    for (j, &[ra, rb]) in segs.iter().enumerate() {
        let dr = (ra - rb) / steps as f64;
        for i in 0..steps {
            let t = (i as f64 + 0.5) / steps as f64;
            let s = slopes[0] + (slopes[1] - slopes[0]) * ((ri - (ra + (rb - ra) * t)) / (ri - rc));
            r -= dr;
            z += dr * s.max(45.0).to_radians().tan();
            pts.push([r, z]);
        }
        if let (0, Some(d)) = (j, drum) {
            z += d[1];
            pts.push([r, z]);
        }
    }
    pts
}

/// Removable roof: the inner profile prof [(r, z)] (from roof_profile) revolved as the cavity, the
/// shell t thick outside it, an eave band to R + eave, the lip groove for the wall lip at ri, roof
/// poles on the inner face, radial ropes and an optional ring of cloud scrolls outside, and a raised
/// crown ring round the opening at the top (open_crown) or a closed crown.
/// Returns (roof, crown_z, cavity): crown_z is the top of the shell at the crown, cavity the revolved
/// inner solid (to trim crown ornaments added later).
pub fn felt_roof(
    cfg: &Cfg,
    ri: f64,
    big_r: f64,
    zt: f64,
    prof: &[[f64; 2]],
    t: f64,
    eave: f64,
    ropes: i64,
    poles: i64,
    scrolls: i64,
    open_crown: bool,
) -> (Manifold, f64, Manifold) {
    let [_, _] = prof[prof.len() - 1];
    let sg = cfg.seg(128);
    let re = big_r + eave;
    let th0 = (prof[1][1] - prof[0][1]).atan2(prof[0][0] - prof[1][0]);
    // flat inner ledge so the groove has a solid inner wall
    let ledge = lip_gap(cfg) + 0.9;
    let prof = prof.iter().copied().map(|[r, z]| [r - ledge, z]).collect::<Vec<_>>();
    let [rc, ztop] = prof[prof.len() - 1];
    let drip = 1.0;
    // outer slope reaches the drip edge
    let t = t.max(th0.cos() * (drip + (re - prof[0][0]) * th0.tan()));
    let cav = [vec![[0.0, zt - 1.0], [ri, zt - 1.0]], prof.clone(), vec![[0.0, ztop]]].concat();
    let cav_cs = section(&cav);
    let outer_cs =
        &cav_cs.offset(t, JoinType::Round, 2.0, 24 as i32) ^ &CrossSection::square(re, 200.0, false).translate(0.0, zt);
    let sec = &outer_cs - &cav_cs;
    let roof = revolve(&sec, sg);
    // drip edge: vertical eave band, its top under the roof slope
    let eb = vec![[ri + 0.2, zt], [re, zt], [re, zt + drip], [ri + 0.2, zt + drip]];
    let roof = &roof + &revolve(&section(&eb), sg);
    let roof = &roof - &ring_lip(cfg, ri, zt, lip_gap(cfg), None);
    // outer surface sampler: outward normal offset of the inner profile
    let out_pt = |i: i64, off: f64| -> (f64, f64, [f64; 2]) {
        let [r0, z0] = prof[i as usize];
        let [mut r1, mut z1] =
            if i + 1 < prof.len() as i64 { prof[(i + 1).min((prof.len() - 1) as i64) as usize] } else { prof[(i - 1) as usize] };
        if i + 1 >= prof.len() as i64 {
            r1 = r0 - (prof[(i - 1) as usize][0] - r0);
            z1 = z0 - (prof[(i - 1) as usize][1] - z0);
        }
        let (dr, dz) = (r1 - r0, z1 - z0);
        let l = dr.hypot(dz);
        // outward (away from the axis, upward)
        let (mut nr, mut nz) = (dz / l, -dr / l);
        if nr < 0.0 {
            [nr, nz] = [-nr, -nz];
        }
        (r0 + nr * (t + off), z0 + nz * (t + off), [nr, nz])
    };
    let mut parts = vec![roof];
    // roof poles inside, along the inner profile
    let pr = cfg.pick(0.5, 0.65);
    for k in 0..poles {
        let a = (360.0 * (k as f64 + 0.5) / poles as f64).to_radians();
        let (c, s) = (a.cos(), a.sin());
        let mut pts: Vec<V3> = Vec::new();
        for [r, z] in prof.iter().copied() {
            if r < rc + 1.0 {
                continue;
            }
            pts.push(v(c * (r - pr * 0.4), s * (r - pr * 0.4), z + 0.2));
        }
        let pts = pts[2..].to_vec();
        for (p, q) in pts.windows(2).map(|w| (w[0], w[1])) {
            if (q - p).len() > 0.05 {
                parts.push(rod(p, q, pr, 10));
            }
        }
    }
    // inner crown ring (wheel rim seen from inside)
    if open_crown {
        parts.push(revolve(&CrossSection::square(1.4, 1.6, false).translate(rc, ztop - 1.6), sg));
    }
    // radial ropes over the outside
    let rr = cfg.pick(0.5, 0.65);
    for k in 0..ropes {
        let a = (360.0 * k as f64 / ropes as f64).to_radians();
        let (c, s) = (a.cos(), a.sin());
        let mut pts: Vec<V3> = Vec::new();
        pts.push(v(c * (re + rr * 0.2), s * (re + rr * 0.2), zt + drip * 0.5));
        for i in (2..prof.len()).step_by(2) {
            let (r, z, _) = out_pt(i as i64, -rr * 0.55);
            if r < re - 0.3 {
                pts.push(v(c * r, s * r, z));
            }
        }
        for (p, q) in pts.windows(2).map(|w| (w[0], w[1])) {
            parts.push(rod(p, q, rr, 10));
        }
        for p in pts[1..pts.len() - 1].iter().copied() {
            parts.push(at(&sphere(rr, 10), p));
        }
    }
    // cloud scrolls round the lower slope between the ropes
    if scrolls != 0 {
        let i = prof.len() / 5;
        let (r, z, [nr, nz]) = out_pt(i as i64, -0.05);
        for k in 0..scrolls {
            let a = (360.0 * (k as f64 + 0.5) / scrolls as f64).to_radians();
            let (c, s) = (a.cos(), a.sin());
            let o = [c * r, s * r, z];
            let u_ = [-s, c, 0.0];
            let v_ = [-c * nz, -s * nz, nr];
            parts.push(cloud_scroll(cfg, &frame(V3(o), V3(u_), V3(v_)), 6.0, None));
        }
    }
    let crown_z = out_pt((prof.len() - 1) as i64, 0.0).1;
    if open_crown {
        let cut = cyl(0.0, 0.0, ztop - 3.0, rc, 40.0, cfg.seg(64));
        parts = parts.iter().map(|p| p - &cut).collect::<Vec<_>>();
        // wooden crown ring standing proud of the felt
        let cr = vec![[rc, ztop - 1.8], [rc + 2.2, ztop - 1.8], [rc + 2.2, crown_z + 1.2], [rc, crown_z + 1.2]];
        parts.push(revolve(&section(&cr), cfg.seg(64)));
    }
    (union(&parts), crown_z, revolve(&cav_cs, sg))
}

/// Three iron legs meeting over a hearth with a pot hung under the apex.
pub fn pot_tripod(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, pot_r: f64) -> Manifold {
    let lr = cfg.r_haft(0.45);
    let apex = [x, y, z + h];
    let mut parts: Vec<Manifold> = Vec::new();
    for a in [90.0_f64, 210.0, 330.0] {
        let f = [x + 3.0 * a.to_radians().cos(), y + 3.0 * a.to_radians().sin(), z - 0.1];
        parts.push(rod(V3(f), V3(apex), lr, 10));
    }
    let zp = z + 1.2;
    let mut pot = cone(x, y, zp, pot_r * 0.85, pot_r, 2.4, 20);
    if !cfg.fdm {
        pot = &pot - &cyl(x, y, zp + 1.6, pot_r - 0.5, 2.0, 20);
    }
    parts.extend([pot, rod(V3(apex), v(x, y, zp + 2.2), cfg.r_haft(0.35), 8)]);
    union(&parts)
}

/// Rope lashing: `turns` wraps round a vertical post of radius r, centerd at height z.
pub fn horses_lashing(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, turns: i64) -> Manifold {
    let lr = cfg.pick(0.35, 0.55);
    // FDM: one thick turn instead of two thin ones with a slit between
    let turns = if cfg.fdm { 1 } else { turns };
    let ring = revolve(&CrossSection::circle(lr, 8 as i32).translate(r + lr * 0.4, 0.0), 20);
    union(&(0..turns).map(|k| ring.translate(x, y, z + (k as f64 - (turns as f64 - 1.0) / 2.0) * lr * 1.8)).collect::<Vec<_>>())
}

/// Low painted table with turned legs and an apron.
pub fn low_table(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, w: f64, h: f64, ang: f64) -> Manifold {
    let tt = cfg.pick(0.8, 1.0);
    let mut parts = vec![bx(-l / 2.0, l / 2.0, -w / 2.0, w / 2.0, z + h - tt, z + h)];
    let lr = cfg.r_haft(0.55);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            parts.push(cyl(sx * (l / 2.0 - 0.9), sy * (w / 2.0 - 0.9), z - 0.1, lr, h, 10));
        }
    }
    parts.push(bx(-l / 2.0 + 0.5, l / 2.0 - 0.5, -w / 2.0 + 0.5, w / 2.0 - 0.5, z + h - tt - 0.7, z + h - tt + 0.1));
    union(&parts).rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

pub fn bowl(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let mut b = cone(x, y, z - 0.1, r * 0.7, r, h + 0.1, 16);
    if !cfg.fdm {
        b = &b - &cone(x, y, z + 0.35, r * 0.55, r - 0.3, h, 16);
    }
    b
}

/// Leather bucket: tapered body with a stitched seam, a rolled rim, water inside and a rope handle.
pub fn bucket(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let w = cfg.pick(0.6, 1.0);
    let body = cone(x, y, z - 0.2, r * 0.85, r, h + 0.2, cfg.seg(28));
    let body = &body - &cyl(x, y, z + h - 0.7, r - w, 3.0, cfg.seg(28));
    let rim =
        revolve(&CrossSection::circle(cfg.pick(0.35, 0.5), 8 as i32).translate(r, 0.0), cfg.seg(28)).translate(x, y, z + h - 0.1);
    let seam = rod(v(x + r * 0.86, y, z + 0.2), v(x + r * 0.99, y, z + h - 0.3), cfg.pick(0.3, 0.5), 8);
    let hr = cfg.r_haft(0.4);
    let pts = [
        vec![v(x - r, y, z + h - 0.2)],
        linspace(0.3, PI - 0.3, 6).map(|t| v(x - r * t.cos(), y, z + h + 1.6 * t.sin())).collect::<Vec<_>>(),
        vec![v(x + r, y, z + h - 0.2)],
    ]
    .concat();
    union(&[body, rim, seam, horses_rope(&pts, hr, false)])
}

/// Tether line between two pegs, sagging to lie on the grass, with tie loops along it.
pub fn tether(cfg: &Cfg, xa: f64, xb: f64, y: f64) -> Manifold {
    let pr = cfg.r_haft(cfg.pick(0.6, 0.7));
    let rr = cfg.pick(0.42, 0.55);
    let zp = GP + 2.6;
    let mut parts: Vec<Manifold> = Vec::new();
    for x in [xa, xb] {
        parts.extend([cyl(x, y, GP - 0.2, pr, 3.0, 12), sphere(pr * 1.4, 12).scale(1.0, 1.0, 0.7).translate(x, y, GP + 2.8)]);
    }
    let xs = linspace(xa, xb, 15).collect::<Vec<_>>();
    let half = (xb - xa) / 2.0;
    let mut pts: Vec<[f64; 3]> = Vec::new();
    for x in xs.iter().copied() {
        let d = (x - (xa + xb) / 2.0).abs();
        let f = ((d - half * 0.55) / (half * 0.45)).max(0.0);
        pts.push([x, y + 0.12 * x.sin(), GP + rr - 0.1 + f * f * (zp - GP - rr)]);
    }
    for (p, q) in pts.windows(2).map(|w| (w[0], w[1])) {
        parts.push(rod(V3(p), V3(q), rr, 8));
    }
    for p in pts[1..pts.len() - 1].iter().copied() {
        parts.push(at(&sphere(rr, 8), V3(p)));
    }
    // tie loops
    for x in [xa + half * 0.6, xa + half, xa + half * 1.4] {
        let lr = revolve(&CrossSection::circle(rr, 8 as i32).translate(1.0, 0.0), 16).rotate(90.0, 0.0, 0.0);
        parts.push(lr.translate(x, y - 0.6, GP + 1.0));
    }
    union(&parts)
}

/// Stave tub of soaking water with two hoops and a strap of leather hanging over its rim.
pub fn tub(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let sg = cfg.seg(40);
    let w = cfg.pick(0.8, 1.1);
    let body = cone(x, y, z - 0.2, r * 0.92, r, h + 0.2, sg);
    let mut body = &body - &cyl(x, y, z + h - 0.7, r - w, 2.0, sg);
    // stave joints
    if !cfg.fdm {
        body = &body
            - &union(
                &(0..14)
                    .map(|k| {
                        bx(r * 0.9, r * 1.1, -0.12, 0.12, z + 0.6, z + h - 0.2)
                            .rotate(0.0, 0.0, 360.0 * k as f64 / 14.0)
                            .translate(x, y, 0.0)
                    })
                    .collect::<Vec<_>>(),
            );
    }
    let hb = cfg.pick(0.3, 0.5);
    let mut parts = [
        vec![body],
        [z + 0.7, z + h - 1.6]
            .into_iter()
            .map(|zz| cyl(x, y, zz, r * (0.92 + 0.08 * (zz - z) / h) + hb, cfg.pick(0.7, 1.2), sg))
            .collect::<Vec<_>>(),
    ]
    .concat();
    // leather strap over the rim
    let st = cfg.fdm_min(0.6, 1.1);
    let sw = cfg.pick(0.7, 1.0);
    parts.push(bx(x + r - 0.8, x + r + st, y - sw, y + sw, z + h - 0.01, z + h + st));
    parts.push(bx(x + r, x + r + st, y - sw, y + sw, z + h - 3.2, z + h + st));
    parts.push(bx(x + r - 2.4, x + r - 0.8, y - sw, y + sw, z + h - 0.9, z + h - 0.9 + st));
    union(&parts)
}

/// Flat cloth band from p to q: w wide, t thick along nrm (made perpendicular to the band), with square
/// edges, extended ext at both ends so consecutive bands overlap at a bend.
pub fn band(p: V3, q: V3, w: f64, t: f64, nrm: V3, ext: f64) -> Manifold {
    let (p, q) = (p, q);
    let d = (q - p) / (q - p).len();
    let n = nrm;
    let mut n = n - d * n.dot(d);
    n = n / n.len();
    let sd = d.cross(n);
    let (p, q) = (p - d * ext, q + d * ext);
    let pts = {
        let mut list = Vec::new();
        for c in [p, q] {
            for a in [-w / 2.0, w / 2.0] {
                for b in [-t / 2.0, t / 2.0] {
                    list.push(c + sd * a + n * b);
                }
            }
        }
        list
    };
    hull_points(&pts)
}

/// Head of a ritual pole at zt: a disc, a ball and a leaf-shaped spear tip, with a horsehair tassel of
/// fourteen strands (0.84 mm resin, 1.0 mm FDM) hanging from under the disc.
pub fn pole_head(cfg: &Cfg, x: f64, y: f64, zt: f64, rng: &mut Rng) -> Manifold {
    let s = sphere(1.0, 14);
    let mut parts = vec![
        cyl(x, y, zt - 0.6, 2.0, 0.8, 20),
        s.scale(0.9, 0.9, 0.9).translate(x, y, zt + 0.6),
        hull(&[
            s.scale(0.85, cfg.pick(0.65, 0.8), 1.0).translate(x, y, zt + 1.9),
            s.scale(cfg.pick(0.32, 0.5), cfg.pick(0.32, 0.5), cfg.pick(0.32, 0.5)).translate(x, y, zt + 4.0),
        ]),
    ];
    let sr = cfg.pick(0.42, 0.62);
    for k in 0..14 {
        let a = 2.0 * PI * k as f64 / 14.0 + rng.uniform(-0.1, 0.1);
        let l = rng.uniform(4.0, 5.5);
        parts.push(rod(
            v(x + 1.5 * a.cos(), y + 1.5 * a.sin(), zt - 0.4),
            v(x + 2.2 * a.cos(), y + 2.2 * a.sin(), zt - 0.4 - l),
            sr,
            8,
        ));
    }
    union(&parts)
}

/// Quiver with arrow nocks and fletchings showing at the mouth, leaning lean (X, Y tilt in degrees).
pub fn quiver(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, lean: [f64; 3], az: f64) -> Manifold {
    let q = cone(0.0, 0.0, 0.0, 0.9, 1.1, l, 16);
    let mut parts = vec![q, cyl(0.0, 0.0, l - 0.6, 1.25, 0.6, 16), cyl(0.0, 0.0, 1.2, 1.15, 0.6, 16)];
    let fr = cfg.pick(0.35, 0.5);
    for k in 0..4 {
        let a = 2.0 * PI * k as f64 / 4.0 + 0.3;
        let p = [0.5 * a.cos(), 0.5 * a.sin(), l - 0.2];
        parts.push(rod(V3(p), v(p[0] * 1.2, p[1] * 1.2, l + 1.6), fr, 8));
        parts.push(sphere(1.0, 8).scale(0.6, cfg.pick(0.25, 0.5), 0.9).rotate(0.0, 0.0, a.to_degrees()).translate(
            p[0] * 1.2,
            p[1] * 1.2,
            l + 1.2,
        ));
    }
    union(&parts).rotate(lean[0], lean[1], lean[2]).rotate(0.0, 0.0, az).translate(x, y, z)
}

/// Wooden-tree steppe saddle: padded seat between a high pommel and cantle, side flaps, stirrups;
/// scaled by s_ (stirrup straps and rings keep their printable thickness).
pub fn saddle(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, s_: f64) -> Manifold {
    let s = sphere(1.0, 16);
    let k = cfg.pick(1.0, 1.6) / s_;
    let seat = hull(&{
        let mut list = Vec::new();
        for sx in [-0.4, 0.4] {
            for sy in [-1.8, 1.8] {
                list.push(s.scale(1.6, 1.0, 0.8).translate(sx, sy, 1.0));
            }
        }
        list
    });
    let mut parts = vec![seat];
    for [sy, hgt] in [[-3.0, 3.6], [3.0, 3.0]] {
        let board = hull(&[
            s.scale(1.9, 0.5 * k, 0.6).translate(0.0, sy, 0.8),
            s.scale(1.1, 0.5 * k, 0.5).translate(0.0, sy * 1.06, hgt),
        ]);
        parts.push(board);
    }
    for sx in [-1.0, 1.0] {
        let flap = hull(&[
            s.scale(0.4 * k, 2.6, 0.6).translate(sx * 1.9, 0.0, 0.9),
            s.scale(0.4 * k, 2.2, 0.5).translate(sx * 2.4, 0.0, 0.4),
        ]);
        parts.push(flap);
        let sr = cfg.pick(0.36, 0.52) / s_;
        parts.push(rod(v(sx * 2.2, 0.0, 0.8), v(sx * 3.4, 0.6, 0.4), sr, 8));
        let tor = revolve(&CrossSection::circle(sr, 8 as i32).translate(0.8, 0.0), 16).rotate(0.0, 0.0, 0.0).scale(1.0, 1.3, 0.6);
        parts.push(tor.translate(sx * 3.9, 0.6, 0.35));
    }
    union(&parts).scale(s_, s_, s_).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Rolled felt bedroll lying on z with two tie bands.
pub fn bedroll(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, r: f64, ang: f64) -> Manifold {
    let sg = cfg.seg(24);
    let mut m = cyl_x(0.0, z + r, r, -l / 2.0, l / 2.0, sg);
    let bw = cfg.pick(0.6, 1.0);
    for xb in [-l / 4.0, l / 4.0] {
        m = &m + &cyl_x(0.0, z + r, r + 0.3, xb - bw / 2.0, xb + bw / 2.0, sg);
    }
    // spiral end shown as a raised ring
    for sx in [-1.0, 1.0] {
        let ring = revolve(&CrossSection::circle(cfg.pick(0.25, 0.4), 8 as i32).translate(r * 0.55, 0.0), 20);
        m = &m + &ring.rotate(0.0, 90.0, 0.0).translate(sx * l / 2.0, 0.0, z + r);
    }
    m.rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

pub fn rope_coil(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, n: i64) -> Manifold {
    let cr = cfg.pick(0.4, 0.55);
    union(
        &(0..n)
            .map(|i| {
                revolve(&CrossSection::circle(cr, 10 as i32).translate(r - i as f64 * 0.15, 0.0), 24).translate(
                    x,
                    y,
                    z + cr + i as f64 * cr * 1.6,
                )
            })
            .collect::<Vec<_>>(),
    )
}

/// Ellipsoid of semi-axes r centerd on c.
pub fn ell(cfg: &Cfg, c: V3, r: V3, seg: usize) -> Manifold {
    at(&sphere(1.0, cfg.seg(seg)).scale(r[0], r[1], r[2]), c)
}

/// Pole post dug in below z0 (earth collar at its foot) with a rounded top or a turned knob.
pub fn post(cfg: &Cfg, x: f64, y: f64, z0: f64, h: f64, r: f64, knob: bool) -> Manifold {
    let mut parts = vec![cone(x, y, z0 - 1.0, r, r * 0.94, h + 1.0, cfg.seg(20))];
    let zt = z0 + h;
    if knob {
        parts.extend([
            cyl(x, y, zt - 0.2, r * 0.7, 0.8, cfg.seg(20)),
            sphere(r * 1.05, cfg.seg(20)).scale(1.0, 1.0, 0.8).translate(x, y, zt + 1.2),
        ]);
    } else {
        parts.push(sphere(r * 0.94, cfg.seg(20)).scale(1.0, 1.0, 0.45).translate(x, y, zt));
    }
    parts.push(sphere(1.0, cfg.seg(24)).scale(r + 1.3, r + 1.3, 0.7).translate(x, y, z0 - 0.15));
    union(&parts)
}

/// Painted chest with a framed front panel carrying a horse or cloud-scroll relief; its front faces
/// -Y before rotation by ang.
pub fn chest(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, w: f64, h: f64, ang: f64, motif: &str) -> Manifold {
    let mut parts = vec![bx(-l / 2.0, l / 2.0, -w / 2.0, w / 2.0, z - 0.1, z + h)];
    // lid rim
    parts.push(bx(-l / 2.0 - 0.3, l / 2.0 + 0.3, -w / 2.0 - 0.3, w / 2.0 + 0.3, z + h - 0.8, z + h));
    parts.push(bx(-l / 2.0 + 0.5, l / 2.0 - 0.5, -w / 2.0 + 0.5, w / 2.0 - 0.5, z + h - 0.1, z + h + 0.5));
    let fw = cfg.pick(0.5, 1.0);
    let (x0, x1, z0, z1) = (-l / 2.0 + 0.5, l / 2.0 - 0.5, z + 0.6, z + h - 1.3);
    for [a, b, c, d] in [[x0, x1, z0, z0 + fw], [x0, x1, z1 - fw, z1], [x0, x0 + fw, z0, z1], [x1 - fw, x1, z0, z1]] {
        parts.push(bx(a, b, -w / 2.0 - cfg.pick(0.35, 0.5), -w / 2.0 + 0.05, c, d));
    }
    // normal -Y
    let fr = frame(v(0.0, -w / 2.0, (z0 + z1) / 2.0), v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0));
    if motif == "horse" {
        parts.push(horse_relief(cfg, &fr, (l - 2.6).min((z1 - z0 - 1.2) * 10.2 / 7.1), None));
    } else {
        parts.push(cloud_scroll(cfg, &fr, l - 2.6, None));
    }
    // feet
    for xf in [-l / 2.0 + 0.6, l / 2.0 - 0.6] {
        parts.push(bx(xf - 0.5, xf + 0.5, -w / 2.0 - 0.2, w / 2.0 + 0.2, z - 0.1, z + 0.6));
    }
    union(&parts).rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

/// Tied grain sack lying on z: a lumpy body, a gathered neck and a cord.
pub fn sack(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, s_: f64) -> Manifold {
    let s = sphere(1.0, 16);
    let body = hull(&[s.scale(1.6, 1.3, 1.1).translate(-0.6, 0.0, 1.1), s.scale(1.3, 1.2, 1.0).translate(0.9, 0.0, 1.0)]);
    let neck = hull(&[s.scale(0.55, 0.55, 0.5).translate(2.0, 0.0, 1.0), s.scale(0.6, 0.75, 0.6).translate(2.9, 0.0, 1.0)]);
    let cord = cyl_x(0.0, 1.0, 0.65, 2.0, 2.0 + cfg.pick(0.5, 0.7), 12);
    union(&[body, neck, cord]).scale(s_, s_, s_).rotate(0.0, 0.0, ang).translate(x, y, z - 0.1)
}

/// Folded felt saddle blanket with a stitched border.
pub fn saddle_blanket(cfg: &Cfg, x: f64, y: f64, z: f64, w: f64, d: f64, ang: f64) -> Manifold {
    let th = cfg.pick(0.7, 1.0);
    let mut parts = vec![
        bx(-w / 2.0, w / 2.0, -d / 2.0, d / 2.0, z - 0.1, z + th),
        bx(-w / 2.0 + 0.3, w / 2.0 - 0.3, -d / 2.0 + 0.3, d / 2.0, z + th - 0.1, z + 2.0 * th),
    ];
    parts.push(bx(-w / 2.0 + 0.8, w / 2.0 - 0.8, -d / 2.0 + 0.8, d / 2.0 - 0.8, z + 2.0 * th - 0.1, z + 2.0 * th + 0.3));
    union(&parts).rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

/// Standard pole h tall with a leaf-shaped spear tip, a disc and a hanging horsehair tassel.
/// banner = (width, height) hangs a cloth banner with an eagle from a crossbar below the tassel.
pub fn standard(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, rng: &mut Rng, banner: Option<[f64; 2]>) -> Manifold {
    let pr = cfg.r_haft(cfg.pick(0.55, 0.7));
    let mut parts = vec![cyl(x, y, z - 0.2, pr * 1.8, 0.8, 16), cyl(x, y, z, pr, h, 12)];
    let zt = z + h;
    let tip = cylinder(3.2, 0.9, cfg.pick(0.0, 0.5), 4).scale(1.0, cfg.pick(0.6, 1.0), 1.0).translate(x, y, zt + 1.0);
    parts.extend([tip, sphere(0.9, 12).translate(x, y, zt + 0.8), cyl(x, y, zt - 0.6, 2.0, 0.7, 20)]);
    let sr = cfg.pick(0.32, 0.5);
    for k in 0..14 {
        let a = 2.0 * PI * k as f64 / 14.0 + rng.uniform(-0.1, 0.1);
        let l = rng.uniform(4.0, 5.5);
        let p0 = [x + 1.6 * a.cos(), y + 1.6 * a.sin(), zt - 0.5];
        let p1 = [x + 2.3 * a.cos(), y + 2.3 * a.sin(), zt - 0.5 - l];
        parts.push(rod(V3(p0), V3(p1), sr, 8));
    }
    if let Some(banner) = banner {
        let [bw, bh] = banner;
        let zb = zt - 7.0;
        let bt = cfg.pick(0.9, 1.2);
        parts.push(cyl_x(y, zb, cfg.pick(0.45, 0.6), x - 0.5, x + bw + 0.6, 10));
        let cloth = bx(x + 0.5, x + bw, y - bt / 2.0, y + bt / 2.0, zb - bh, zb);
        // swallow-tailed foot
        let nc = 2.2 / 2.0_f64.sqrt();
        let cloth =
            &cloth - &bx(-nc, nc, y - bt, y + bt, -nc, nc).rotate(0.0, 45.0, 0.0).translate(x + 0.5 + bw / 2.0, 0.0, zb - bh);
        parts.push(cloth);
        parts.push(eagle_relief(
            cfg,
            &frame(v(x + 0.5 + bw / 2.0, y - bt / 2.0, zb - bh / 2.0 + 0.5), v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0)),
            bw - 1.2,
            None,
        ));
    }
    union(&parts)
}

/// Eagle on the back of a kit banner bw x bh whose pole at (x, y) ends at zt (the kit puts one on the front).
pub fn banner_back_eagle(cfg: &Cfg, x: f64, y: f64, zt: f64, bw: f64, bh: f64) -> Manifold {
    let bt = cfg.pick(0.9, 1.2);
    eagle_relief(
        cfg,
        &frame(v(x + 0.5 + bw / 2.0, y + bt / 2.0, zt - 7.0 - bh / 2.0 + 0.5), v(-1.0, 0.0, 0.0), V3(ZUP)),
        bw - 1.2,
        None,
    )
}

/// Kit standard with an eagle banner on a cross-foot weighted with stones; the banner flies
/// along ang degrees.
pub fn banner_stand(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, ang: f64, rng: &mut Rng) -> Manifold {
    let mut parts = vec![
        standard(cfg, 0.0, 0.0, z, h, rng, Some([9.0, 15.0])),
        banner_back_eagle(cfg, 0.0, 0.0, z + h, 9.0, 15.0),
        cone(0.0, 0.0, z - 0.2, 1.7, 1.2, 2.6, 20),
    ];
    // core that fuses the tassel strands
    if cfg.fdm {
        parts.push(cone(0.0, 0.0, z + h - 4.6, 2.15, 1.5, 4.2, 20));
    }
    let ft = cfg.pick(0.7, 0.8);
    for a in [45.0, 135.0] {
        parts.push(bx(-4.2, 4.2, -ft, ft, z - 0.2, z + 1.2).rotate(0.0, 0.0, a));
    }
    for k in 0..4 {
        let a = (90.0 * k as f64 + rng.uniform(-8.0, 8.0)).to_radians();
        parts.push(ell(cfg, v(2.7 * a.cos(), 2.7 * a.sin(), z + 0.35), v(1.35, 1.2, 0.95), 12));
    }
    union(&parts).rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

/// Points of a rope hung from p0 to p1, sagging sag mm at mid-span.
pub fn sag(p0: [f64; 3], p1: [f64; 3], sag: f64, n: usize) -> Vec<V3> {
    let (p0, p1) = (V3(p0), V3(p1));
    linspace(0.0, 1.0, n + 1).map(|t| p0 + (p1 - p0) * t - v(0.0, 0.0, 4.0 * sag * t * (1.0 - t))).collect::<Vec<_>>()
}

/// Arrow shot into a surface: shaft from the fletched tail to `head`, running embed past it.
pub fn arrow(cfg: &Cfg, tail: [f64; 3], head: [f64; 3], embed: f64) -> Manifold {
    let (t, h) = (V3(tail), V3(head));
    let d = (h - t) / (h - t).len();
    let sr = cfg.pick(0.32, 0.58);
    let mut parts = vec![rod(t, h + d * embed, sr, 10), at(&sphere(sr * 1.3, 8), t)];
    let mut side = d.cross(v(0.0, 0.0, 1.0));
    if side.len() < 0.1 {
        side = v(1.0, 0.0, 0.0);
    }
    let side = side / side.len();
    let up = side.cross(d);
    // one solid fletching spindle
    if cfg.fdm {
        let s = sphere(1.0, 12);
        parts.push(hull(&[
            at(&s.scale(0.62, 0.62, 0.62), t + d * 0.4),
            at(&s.scale(0.95, 0.95, 0.95), t + d * 1.3),
            at(&s.scale(0.6, 0.6, 0.6), t + d * 2.4),
        ]));
        return union(&parts);
    }
    let (vt, vw) = (0.62, 0.65);
    // three vanes
    for k in 0..3 {
        let a = 2.0 * PI * k as f64 / 3.0 + 0.4;
        let nv = side * a.cos() + up * a.sin();
        let b = nv.cross(d);
        let vane = bx(0.3, 2.4, -vt / 2.0, vt / 2.0, 0.0, sr + vw * 0.7);
        let mat = (M3([d, b, nv]), t);
        parts.push(place(&vane, mat.0, mat.1));
    }
    union(&parts)
}

/// Round wicker basket of arrows: woven rings on the basket and a sheaf of fletched shafts.
pub fn arrow_basket(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let sg = cfg.seg(32);
    let mut parts = vec![cone(x, y, z - 0.1, 1.9, 2.2, 3.6, sg)];
    let cr = cfg.pick(0.3, 0.5);
    for zz in arange(z + 0.5, z + 3.2, cr * 2.2) {
        let rr = 1.9 + 0.3 * (zz - z) / 3.6;
        parts.push(revolve(&CrossSection::circle(cr, 8 as i32).translate(rr, 0.0), sg).translate(x, y, zz));
    }
    for k in 0..9 {
        let a = 2.0 * PI * k as f64 / 9.0 + rng.uniform(-0.2, 0.2);
        let rr = if k != 0 { 1.1 } else { 0.0 };
        let b = [x + rr * a.cos(), y + rr * a.sin(), z + 3.0];
        let t = [b[0] + rr * 0.35 * a.cos(), b[1] + rr * 0.35 * a.sin(), z + 3.0 + rng.uniform(4.6, 5.4)];
        parts.push(arrow(cfg, t, b, 0.4));
    }
    union(&parts)
}

/// Kit saddle (seat, pommel and cantle) with its long axis at ang degrees, for a saddle on a rail or a
/// stand: its side flaps hang down as felt slabs and the stirrups hang drop mm below the seat.
pub fn rack_saddle(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, drop: f64) -> Manifold {
    // the kit's flaps and stirrups lie flat; replaced below
    let s = &saddle(cfg, 0.0, 0.0, 0.0, 0.0, 1.0) ^ &bx(-1.25, 1.25, -9.0, 9.0, -3.0, 9.0);
    let sr = cfg.pick(0.36, 0.6);
    let ft = cfg.pick(0.7, 1.1);
    let mut parts = vec![s];
    for sx in [-1.0, 1.0] {
        let slab = |xi: f64, y0: f64, y1: f64, z0: f64, z1: f64| -> Manifold {
            let [xa, xb] = minmax(sx * xi, sx * (xi + ft));
            bx(xa, xb, y0, y1, z0, z1)
        };
        parts.push(hull(&[slab(1.0, -2.7, 2.7, 0.4, 1.4), slab(1.6, -2.1, 2.1, -2.6, -2.2)]));
        let xs = sx * (1.6 + ft);
        parts.push(rod(v(xs, 0.6, -1.4), v(sx * 2.4, 0.6, -drop), sr, 8));
        let ring_ = horses_ring(0.95, sr, "x").scale(1.0, 1.2, 1.0).translate(sx * 2.4, 0.6, -drop - 0.8);
        parts.extend([
            ring_,
            bx(sx * 2.4 - 0.45, sx * 2.4 + 0.45, 0.6 - 1.0, 0.6 + 1.0, -drop - 1.95, -drop - 1.95 + cfg.pick(0.6, 1.0)),
        ]);
    }
    union(&parts).rotate(0.0, 0.0, ang - 90.0).translate(x, y, z)
}

/// Closed rope loop: an ellipse of semi-axes a (horizontal) and b (vertical) round the point c, in the
/// XZ or YZ plane (a ring flattened this way keeps its rope thickness, unlike a scaled torus).
pub fn loop_(c: [f64; 3], a: f64, b: f64, plane: &str, cr: f64, n: usize) -> Manifold {
    let c = V3(c);
    let h = if plane == "xz" { v(1.0, 0.0, 0.0) } else { v(0.0, 1.0, 0.0) };
    let pts = linspace_open(0.0, 2.0 * PI, n).map(|t| c + h * a * t.cos() + v(0.0, 0.0, b * t.sin())).collect::<Vec<_>>();
    horses_rope(&pts, cr, true)
}

/// Rough stone about (x, y, z), radius about r: hull of four jittered flattened spheres.
pub fn rock(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, rng: &mut Rng, flat: f64, j: f64) -> Manifold {
    let s = sphere(1.0, cfg.seg(14));
    let off = (0..4).map(|_| V3([rng.normal(0.0, r * j), rng.normal(0.0, r * j), rng.normal(0.0, r * j)])).collect::<Vec<_>>();
    let pts = off
        .iter()
        .copied()
        .map(|o| {
            s.scale(r * rng.uniform(0.55, 0.8), r * rng.uniform(0.55, 0.8), r * flat * rng.uniform(0.6, 0.8)).translate(
                x + o[0],
                y + o[1],
                z + o[2] * 0.5,
            )
        })
        .collect::<Vec<_>>();
    hull(&pts)
}

/// Horse skull L mm long lying on z, muzzle toward +X before pitch (nose down for positive pitch) and
/// yaw (degrees about Z): broad cranium with brow ridges, a long tapering face, the lower jaw beneath,
/// and eye sockets and nostrils cut in resin.
pub fn horse_skull(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, yaw: f64, pitch: f64) -> Manifold {
    let k = l / 6.7;
    // FDM: every part grows 0.3 mm
    let gk = cfg.pick(0.0, 0.3) / k;
    let grown = |a: f64, b: f64, c: f64| sphere(1.0, cfg.seg(18)).scale(a + gk, b + gk, c + gk);
    let cran = grown(1.5, 1.35, 1.2).translate(0.0, 0.0, 1.25);
    let face = hull(&[grown(1.2, 1.1, 1.0).translate(1.0, 0.0, 1.3), grown(0.75, 0.62, 0.55).translate(4.4, 0.0, 0.95)]);
    let nose = grown(0.6, 0.7, 0.5).translate(4.6, 0.0, 0.8);
    let jaw = hull(&[grown(0.9, 1.0, 0.55).translate(-0.3, 0.0, 0.55), grown(0.5, 0.45, 0.4).translate(4.2, 0.0, 0.42)]);
    let brows = [-1.0, 1.0].into_iter().map(|sy| grown(0.65, 0.55, 0.5).translate(0.5, sy * 0.95, 2.05)).collect::<Vec<_>>();
    let mut m = union(&[vec![cran, face, nose, jaw], brows].concat());
    if !cfg.fdm {
        let mut cuts = [-1.0, 1.0]
            .into_iter()
            .map(|sy| sphere(1.0, 14).scale(0.4, 0.4, 0.35).translate(0.75, sy * 1.25, 1.55))
            .collect::<Vec<_>>();
        // nostrils only where the septum stays 0.6 mm thick
        if l >= 6.0 {
            for sy in [-1.0, 1.0] {
                cuts.push(sphere(1.0, 14).scale(0.35, 0.22, 0.3).translate(5.0, sy * 0.55, 1.05));
            }
        }
        m = &m - &union(&cuts);
    }
    let m = m.translate(0.0, 0.0, -0.2).scale(k, k, k);
    m.rotate(0.0, pitch, 0.0).rotate(0.0, 0.0, yaw).translate(x, y, z)
}

/// Solid bowl heaped with grain (no thin rim).
pub fn offering_bowl(x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    // nearly straight: no undercut rim
    let b = cone(x, y, z - 0.1, r * 0.97, r, h + 0.1, 20);
    // equator under the rim plane
    &b + &sphere(1.0, 16).scale(r - 0.18, r - 0.18, 0.55).translate(x, y, z + h - 0.15)
}

pub fn spirit_clip(m: &Manifold, h: f64) -> Manifold {
    m ^ &bx(-h, h, -h, h, 0.0, 300.0)
}

/// Low painted bed along Y (L x W): frame, mattress, pillow, folded blanket and a headboard with a
/// cloud scroll at the +Y end; rotated by ang about Z.
pub fn bed(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, w: f64, ang: f64) -> Manifold {
    let h = 3.2;
    let mut parts = vec![bx(-w / 2.0, w / 2.0, -l / 2.0, l / 2.0, z - 0.1, z + h)];
    let s = sphere(1.0, 16);
    parts.push(hull(&{
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(s.scale(0.8, 0.8, 0.7).translate(sx * (w / 2.0 - 1.0), sy * (l / 2.0 - 1.2), z + h + 0.2));
            }
        }
        list
    }));
    parts.push(hull(
        &[-1.0, 1.0]
            .into_iter()
            .map(|sx| s.scale(0.9, 0.7, 0.6).translate(sx * (w / 2.0 - 1.5), l / 2.0 - 2.4, z + h + 1.0))
            .collect::<Vec<_>>(),
    ));
    // folded blanket
    parts.push(bx(-w / 2.0 + 0.2, w / 2.0 - 0.2, -l / 2.0 + 1.2, -l / 2.0 + 4.6, z + h + 0.6, z + h + 1.7));
    let hb = cfg.pick(1.0, 1.2);
    parts.push(bx(-w / 2.0 - 0.2, w / 2.0 + 0.2, l / 2.0 - 0.1, l / 2.0 + hb, z - 0.1, z + h + 4.6));
    parts.push(bx(-w / 2.0 - 0.2, w / 2.0 + 0.2, -l / 2.0 - hb, -l / 2.0 + 0.1, z - 0.1, z + h + 2.0));
    let fr = frame(v(0.0, l / 2.0 - 0.1, z + h + 2.6), v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0));
    parts.push(cloud_scroll(cfg, &fr, w - 1.4, Some(cfg.pick(1.0, 0.7))));
    let fw = cfg.pick(0.5, 1.0);
    // painted side rails
    parts.push(bx(-w / 2.0 - 0.35, -w / 2.0 + 0.05, -l / 2.0 + 0.6, l / 2.0 - 0.6, z + h - 1.0 - fw, z + h - 1.0));
    parts.push(bx(w / 2.0 - 0.05, w / 2.0 + 0.35, -l / 2.0 + 0.6, l / 2.0 - 0.6, z + h - 1.0 - fw, z + h - 1.0));
    union(&parts).rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

pub fn tents_clip(m: &Manifold, h: f64) -> Manifold {
    m ^ &bx(-h, h, -h, h, 0.0, 300.0)
}

/// Plank bed L x W (along Y x X) at zb with slatted side rails hb high.
pub fn cart_bed(cfg: &Cfg, l: f64, w: f64, zb: f64, hb: f64) -> Vec<Manifold> {
    let bt = cfg.pick(0.9, 1.2);
    let mut parts = vec![bx(-w / 2.0, w / 2.0, -l / 2.0, l / 2.0, zb, zb + bt)];
    let pw = cfg.pick(0.6, 1.0);
    for sx in [-1.0, 1.0] {
        let x = sx * (w / 2.0 - pw / 2.0);
        parts.push(bx(x - pw / 2.0, x + pw / 2.0, -l / 2.0, l / 2.0, zb + hb - pw, zb + hb));
        for yk in linspace(-l / 2.0 + pw / 2.0, l / 2.0 - pw / 2.0, ((l / 3.0) as i64).max(3) as usize) {
            parts.push(bx(x - pw / 2.0, x + pw / 2.0, yk - pw / 2.0, yk + pw / 2.0, zb, zb + hb));
        }
    }
    // plank joints
    for yk in linspace(-l / 2.0 + 1.0, l / 2.0 - 1.0, ((l / 2.2) as i64).max(2) as usize) {
        parts.push(bx(-w / 2.0 + 0.3, w / 2.0 - 0.3, yk - 0.15, yk + 0.15, zb + bt - 0.1, zb + bt + 0.2));
    }
    parts
}

/// Spoked wheel standing on z (bottom at z) centerd at (x, y); axis along X (default) or Y.
pub fn wheel(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, spokes: i64) -> Manifold {
    let w = cfg.pick(0.9, 1.2);
    let rim = cfg.pick(0.7, 1.0);
    let sg = cfg.seg(40);
    let m = &cyl(0.0, 0.0, -w / 2.0, r, w, sg) - &cyl(0.0, 0.0, -w, r - rim, 2.0 * w, sg);
    let mut m = &m + &cyl(0.0, 0.0, -w * 0.9, r * 0.22, w * 1.8, 16);
    let sr = cfg.pick(0.35, 0.5);
    for k in 0..spokes {
        let a = 2.0 * PI * k as f64 / spokes as f64;
        m = &m + &rod(v(0.0, 0.0, 0.0), v((r - rim * 0.5) * a.cos(), (r - rim * 0.5) * a.sin(), 0.0), sr, 8);
    }
    let m = m.rotate(0.0, 90.0, 0.0);
    m.translate(x, y, z + r)
}

/// Two-wheeled cart, shafts resting on the ground ahead (+Y before rotation by ang).
pub fn cart2(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, l: f64, w: f64, r: f64, shaft: f64, load: &Manifold) -> Manifold {
    let zb = r + 0.4;
    let mut parts = cart_bed(cfg, l, w, z + zb, 2.2);
    let ar = cfg.pick(0.5, 0.65);
    parts.push(cyl_x(0.0, z + r, ar, -w / 2.0 - 1.3, w / 2.0 + 1.3, 12));
    parts.push(bx(-w / 2.0, w / 2.0, -0.6, 0.6, z + r, z + zb + 0.1));
    for sx in [-1.0, 1.0] {
        parts.push(wheel(cfg, sx * (w / 2.0 + 0.8), 0.0, z - 0.3, r, 8));
        let sr = cfg.pick(0.5, 0.65);
        parts.push(rod(
            v(sx * (w / 2.0 - 0.6), -l / 2.0 + 0.5, z + zb + 0.4),
            v(sx * (w / 2.0 - 1.2), l / 2.0 + shaft, z + sr - 0.25),
            sr,
            10,
        ));
    }
    parts.push(load.translate(0.0, 0.0, z + zb + 0.9));
    union(&parts).rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

pub fn round_rug(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let th = cfg.pick(0.6, 0.9);
    let bw = cfg.pick(0.5, 0.8);
    let m = cyl(x, y, z - 0.1, r, th + 0.1, cfg.seg(48));
    &m + &(&cyl(x, y, z + th - 0.1, r - 0.5, 0.4, cfg.seg(48)) - &cyl(x, y, z, r - 0.5 - bw, 2.0, cfg.seg(48)))
}

/// Heavy spoked wheel, axle along Y, bottom at z, centerd at (x, y): an iron tyre (narrower than
/// the rim, so it shows as a step) on a felloe rim with joints between spoke pairs (resin), tapered
/// spokes, and a turned nave with two iron bands and a linchpin.
pub fn big_wheel(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, w: f64, spokes: i64) -> Manifold {
    let w = nonzero(w, cfg.pick(1.6, 1.8));
    let sg = cfg.seg(56);
    let ty = cfg.pick(0.35, 0.5);
    let fe = cfg.pick(1.1, 1.4);
    let rf = r - ty;
    let mut parts = vec![
        &cyl(0.0, 0.0, -w / 2.0, rf, w, sg) - &cyl(0.0, 0.0, -w, rf - fe, 2.0 * w, sg),
        &cyl(0.0, 0.0, -w * 0.4, r, w * 0.8, sg) - &cyl(0.0, 0.0, -w, rf - 0.2, 2.0 * w, sg),
    ];
    let rh = (r * 0.19).max(1.3);
    let h = w * 1.15;
    parts.extend([cyl(0.0, 0.0, -h, rh * 0.78, 2.0 * h, 24), cyl(0.0, 0.0, -w / 2.0 - 0.1, rh, w + 0.2, 24)]);
    let bw = cfg.pick(0.6, 1.0);
    for sz in [-1.0, 1.0] {
        let zc = sz * (w / 2.0 + 0.1 + bw / 2.0 + 0.05);
        parts.push(cyl(0.0, 0.0, zc - bw / 2.0, rh * 0.78 + cfg.pick(0.25, 0.4), bw, 24));
    }
    let lp = cfg.pick(0.6, 1.0);
    // linchpin through the nave end
    parts.push(bx(-lp / 2.0, lp / 2.0, -rh * 1.05, rh * 1.05, h - 0.2 - lp, h - 0.2));
    let (s1, s2) = (cfg.pick(0.5, 0.65), cfg.pick(0.38, 0.58));
    for k in 0..spokes {
        let a = 2.0 * PI * (k as f64 + 0.5) / spokes as f64;
        let (c, s) = (a.cos(), a.sin());
        parts.push(hull(&[
            sphere(s1, 10).translate(c * rh * 0.8, s * rh * 0.8, 0.0),
            sphere(s2, 10).translate(c * (rf - fe + 0.3), s * (rf - fe + 0.3), 0.0),
        ]));
    }
    let mut m = union(&parts);
    if !cfg.fdm {
        let mut cuts: Vec<Manifold> = Vec::new();
        for k in 0..spokes / 2 {
            let a = 360.0 * (k as f64 + 0.5) / (spokes / 2) as f64;
            for sz in [-1.0, 1.0] {
                let z0 = if sz > 0.0 { w / 2.0 - 0.25 } else { -w / 2.0 - 1.0 };
                cuts.push(bx(rf - fe - 0.5, rf + 0.1, -0.15, 0.15, z0, z0 + 1.25).rotate(0.0, 0.0, a));
            }
        }
        m = &m - &union(&cuts);
    }
    m.rotate(90.0, 0.0, 0.0).translate(x, y, z + r)
}

pub fn polyrod(pts: &[V3], r: f64, seg: usize) -> Manifold {
    let mut parts: Vec<Manifold> =
        pts.windows(2).filter(|w| (w[1] - w[0]).len() > 0.02).map(|w| rod(w[0], w[1], r, seg)).collect();
    parts.extend(pts[1..pts.len() - 1].iter().map(|&p| at(&sphere(r, seg), p)));
    union(&parts)
}

/// Iron chain from p0 to p1 sagging `sag` at the middle: oval links alternately turned 90 degrees
/// about the chain, each crossing its neighbors (FDM: links fused round a core rod). s: link size.
pub fn wagons_chain(cfg: &Cfg, p0: V3, p1: V3, sag: f64, s: f64) -> Manifold {
    let (p0, p1) = (p0, p1);
    let (wr, lr) = (s * cfg.pick(0.3, 0.58), s * cfg.pick(0.6, 0.85));
    let a = lr * 1.5;
    let pitch = 2.0 * a - 0.9 * wr;
    let l = (p1 - p0).len();
    let n = ((l / pitch) as i64).max(2) as usize;
    let path =
        linspace(0.0, 1.0, 4 * n + 1).map(|t| p0 + (p1 - p0) * t - v(0.0, 0.0, sag * 4.0 * t * (1.0 - t))).collect::<Vec<_>>();
    let link = revolve(&CrossSection::circle(wr, 8 as i32).translate(lr, 0.0), 14).scale(1.5, 1.0, 1.0);
    let mut parts: Vec<Manifold> = Vec::new();
    for i in 0..n {
        let t = (i as f64 + 0.5) / n as f64;
        let c = p0 + (p1 - p0) * t - v(0.0, 0.0, sag * 4.0 * t * (1.0 - t));
        let d = p1 - p0 - v(0.0, 0.0, sag * 4.0 * (1.0 - 2.0 * t));
        let d = d / d.len();
        let side = d.cross(v(0.0, 0.0, 1.0));
        let side = side / side.len();
        let up = side.cross(d);
        let nrm = if i % 2 != 0 { up } else { side };
        let b = nrm.cross(d);
        let mat = (M3([d, b, nrm]), c);
        parts.push(place(&link, mat.0, mat.1));
    }
    if cfg.fdm {
        parts.push(polyrod(&path.iter().copied().map(|p| p).collect::<Vec<_>>(), wr * 0.9, 8));
    } else {
        parts.push(polyrod(&path.iter().copied().map(|p| p).collect::<Vec<_>>(), wr * (if s <= 1.0 { 0.6 } else { 0.85 }), 8));
    }
    union(&parts)
}

/// Rope from p0 to p1 sagging at the middle, with a knot at each end.
pub fn wagons_rope(cfg: &Cfg, p0: [f64; 3], p1: [f64; 3], sag: f64) -> Manifold {
    let (p0, p1) = (V3(p0), V3(p1));
    let rr = cfg.pick(0.4, 0.6);
    let pts = linspace(0.0, 1.0, 13).map(|t| p0 + (p1 - p0) * t - v(0.0, 0.0, sag * 4.0 * t * (1.0 - t))).collect::<Vec<_>>();
    let mut parts = vec![polyrod(&pts, rr, 10)];
    for p in [p0, p1] {
        parts.push(at(&sphere(rr * 1.9, 12).scale(1.0, 1.0, 0.8), p));
    }
    union(&parts)
}

pub fn wagons_clip(m: &Manifold, hx: f64, hy: f64) -> Manifold {
    m ^ &bx(-hx, hx, -hy, hy, 0.0, 300.0)
}

/// Square lashing where two poles cross at c: a rope pad with two diagonal bands over the crossing.
pub fn cross_lash(cfg: &Cfg, c: V3, d1: V3, d2: V3, r: f64) -> Manifold {
    let d1 = d1 / d1.len();
    let d2 = d2 / d2.len();
    let mut n = d1.cross(d2);
    n = n / n.len();
    let rr = cfg.pick(0.42, 0.58);
    let h = r + rr * 0.8;
    let mut parts: Vec<Manifold> = Vec::new();
    for v_ in [d1 + d2, d1 - d2] {
        let v_ = v_ / v_.len();
        for s in [-1.0, 1.0] {
            let o = c + n * s * (h - rr * 0.6);
            parts.push(rod(o - v_ * r * 1.5, o + v_ * r * 1.5, rr, 10));
            for e in [-1.0, 1.0] {
                parts.push(at(&sphere(rr, 10), o + v_ * r * 1.5 * e));
            }
        }
    }
    parts.push(at(&sphere(h * 0.98, 16), c));
    union(&parts)
}

/// Rope lashing round a pole of radius r at c along axis: `turns` touching turns and a knot.
pub fn defense_lashing(cfg: &Cfg, c: V3, axis: V3, r: f64, turns: i64) -> Manifold {
    let rr = cfg.pick(0.38, 0.55);
    let p = rr * 1.5;
    let (c, d) = (c, axis);
    let d = d / d.len();
    let mut parts: Vec<Manifold> = Vec::new();
    for i in 0..turns {
        let o = c + d * (i as f64 - (turns as f64 - 1.0) / 2.0) * p;
        // each turn is a beveled ring
        for [s, k] in [[-1.0, 0.55], [1.0, 0.55]] {
            let (a, _) = (o, o + d * s * rr);
            let m = cylinder(rr, r + rr, r + rr * k, 20);
            let th = (d[2] * s).min(1.0).max(-1.0).acos().to_degrees();
            let ph = (d[1] * s).atan2(d[0] * s).to_degrees();
            parts.push(at(&m.rotate(0.0, th, ph), a));
        }
    }
    union(&parts)
}

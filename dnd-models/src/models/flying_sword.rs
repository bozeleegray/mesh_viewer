//! Flying Sword (new monster), Small, 25 mm base: an animated longsword in mid-slash over a wizard's
//! rune circle, guarding a tower vault. A sword cannot stand by itself, so the magic that moves it is
//! given form: a spiral ribbon of arcane force rising out of the rune circle and winding up to the
//! cross-guard.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::arms::longsword;
use crate::kits::limbs::chain_even;
use crate::kits::membrane::{membrane_ops, polyline};
use crate::kits::monster::imp::Cyl;
use crate::rng::Rng;
use crate::sdf::{add, cuts, rod, sub, Cone, Cuboid, Ellipsoid, Field, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const BLADE: f64 = 18.0;
const GRIP: f64 = 3.4;

/// Rotation whose local z is n and local x is a projected perpendicular to n.
fn frame3(ns: V3, a: V3) -> M3 {
    let ns = ns.unit();
    let x = (a - ns * a.dot(ns)).unit();
    M3([x, ns.cross(x), ns])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 17;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let (_, h, r_top) = base_dims(DIAM);
    let hs = cfg.vox(fp(0.08, 0.09));
    // from the point back toward the guard
    let ax = v(-0.42, 0.3, 0.86).unit();
    let flat = v(0.55, 0.8, 0.0);
    let g = v(-1.6, 1.6, h + 21.5);
    let tip = g - ax * BLADE;
    let nn = (flat - ax * flat.dot(ax)).unit();
    let wd = nn.cross(ax);
    let pommel = g + ax * (1.6 + GRIP + 1.0);
    // grid anchors (inside the sword)
    let mut ops = vec![add(Sphere(tip + ax * 0.5, 0.2), 0.0), add(Sphere(pommel, 0.2), 0.0)];

    // arcane ribbon: two strands spiralling up from the circle center to the guard
    let c0 = v(0.4, 2.4, h + 0.9);
    let mut strands = Vec::new();
    for j in 0..2 {
        let mut p = Vec::new();
        for t in linspace(0.0, 1.0, 90) {
            let c = c0 + (g - c0) * t;
            let rr = 3.4 * (1.0 - t).powf(0.8) + 0.25;
            let a = PI * j as f64 + 3.4 * PI * t;
            p.push(c + v(rr * a.cos(), rr * a.sin(), 0.0));
        }
        strands.push(p.clone());
        // root of the strand in the boss
        ops.push(add(Sphere(p[0], fp(0.75, 0.9)), 0.2));
    }
    // grid anchors round the ribbons
    for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        ops.push(add(Sphere(c0 + v(sx * 4.4, sy * 4.4, 0.0), 0.1), 0.0));
    }
    // the strands close round the guard
    ops.push(add(Sphere(g + ax * 0.3, 0.9), 0.4));
    // grid anchors for the slash trail, swept either way about the guard
    for sg in [-1.0, 1.0] {
        let vs = -ax * BLADE;
        let sw = vs * 0.55_f64.cos() + nn.cross(vs) * 0.55_f64.sin() * sg + nn * nn.dot(vs) * (1.0 - 0.7_f64.cos());
        ops.push(add(Sphere(g + sw, 0.1), 0.0));
    }
    let mut f = Field::from_ops(&ops, hs, 1.6);

    // the two strands as flat ribbons of force, twisting as they wind, embossed with runes (resin)
    // and shedding motes off their edges
    let mut rng = Rng::new(SEED);
    let tr = fp(0.72, 1.0);
    for (j, p) in strands.iter().enumerate() {
        let (mut a2, mut bs, mut frames) = (Vec::new(), Vec::new(), Vec::new());
        let ns = p.len();
        for i in 0..ns {
            let t = i as f64 / (ns as f64 - 1.0);
            let tg = (p[(i + 1).min(ns - 1)] - p[i.saturating_sub(1)]).unit();
            let rad = p[i] - (c0 + (g - c0) * t);
            let rad = if rad.len() > 0.001 { (rad - tg * rad.dot(tg)).unit() } else { tg.cross(UP).unit() };
            let bn = tg.cross(rad);
            // the ribbon twists about its own line as it climbs
            let tw = 2.6 * PI * t + j as f64 * 0.8;
            let wv = rad * tw.cos() + bn * tw.sin();
            let hw = fp(0.85, 1.05) * (1.0 - 0.4 * t);
            a2.push(p[i] - wv * hw);
            bs.push(p[i] + wv * hw);
            frames.push((tg, wv, tg.cross(wv), hw));
        }
        f.apply_ops(&membrane_ops(polyline(&a2), polyline(&bs), tr, (120, 1), 0.0, 0.0, UP, 0.05));
        for i in (6..(ns - 8)).step_by(7) {
            let (tg, wv, nv, hw) = frames[i];
            // rune glyphs raised on both faces
            if !cfg.fdm {
                for sg in [-1.0, 1.0] {
                    let q = p[i] + nv * sg * (tr * 0.5 - 0.04);
                    let ms = M3([tg, wv, nv]);
                    let kind = (i / 7 + j) % 3;
                    if kind == 0 {
                        f.add(Cuboid(q, v(0.11, hw * 0.5, 0.11), 0.05, ms), 0.03);
                        f.add(Cuboid(q + tg * 0.22, v(0.2, 0.1, 0.11), 0.05, ms), 0.03);
                    } else {
                        if kind == 1 {
                            f.add(Cuboid(q, v(0.24, 0.1, 0.11), 0.05, ms * rot(0.0, 0.0, 35.0)), 0.03);
                            f.add(Cuboid(q, v(0.24, 0.1, 0.11), 0.05, ms * rot(0.0, 0.0, -35.0)), 0.03);
                        } else {
                            f.add(Sphere(q, 0.17), 0.03);
                        }
                    }
                }
            }
            // a mote spinning off the outer edge, trailing a spark
            if i % 14 == 6 && 0.1 < i as f64 / ns as f64 && (i as f64 / ns as f64) < 0.85 {
                let e = p[i] + wv * hw * rng.choice(&[-1.0, 1.0]);
                let out = (e - p[i]).unit();
                let m = e + out * 0.45 - tg * 0.2;
                f.add(Cone(e, m, fp(0.28, 0.45), fp(0.3, 0.45)), 0.05);
                f.add(Sphere(m, fp(0.36, 0.5)), 0.04);
            }
        }
    }

    // the sword
    // the blade is most of the figure: a sturdier resin blade (0.9 mm, 0.45 mm edges; FDM unchanged)
    let tb = fp(0.9, 1.15);
    let (gc0, gc, pc) = longsword(cfg, &mut f, tip, ax, flat, BLADE, GRIP, Some(tb), Some(fp(0.45, 0.75)));
    if !cfg.fdm {
        // an inscription in the fuller: a run of small raised letters down each face
        for sg in [-1.0, 1.0] {
            for (i, u) in linspace(0.8, BLADE * 0.56, 16).enumerate() {
                let q = gc0 - ax * u + nn * sg * (tb * 0.5 - 0.05);
                let ms = M3([wd, ax, nn]);
                if i % 3 == 2 {
                    // word gaps
                    continue;
                }
                f.add(Cuboid(q, v(0.1, 0.18, 0.1), 0.05, ms * rot(0.0, 0.0, 25.0 * ((i % 2) as f64 * 2.0 - 1.0))), 0.03);
            }
        }
        // engraved guard: grooves round the quillons and a lozenge cut into the écusson
        for x in [-2.2, -1.8, 1.8, 2.2] {
            let q = gc0 + ax * 0.55 + wd * x - ax * 0.08 * x * x;
            f.sub(Ring(q, wd.unit(), 0.36, 0.06), 0.01);
        }
    }
    // a cabochon gem set in each face of the pommel
    for sg in [-1.0, 1.0] {
        f.add(Ring(pc + nn * sg * 0.45, nn.unit(), 0.42, fp(0.1, 0.16)), 0.02);
        f.add(Ellipsoid(pc + nn * sg * 0.5, v(0.38, 0.38, 0.22), M3([wd, ax, nn])), 0.02);
    }

    // slash trail: separated speed lines sweeping back from the point along its arc
    let swing = |vs: V3, a: f64| vs * a.cos() + nn.cross(vs) * a.sin() + nn * nn.dot(vs) * (1.0 - a.cos());
    let sgn = if swing(tip - g, 0.3)[2] > (tip - g)[2] { 1.0 } else { -1.0 };
    // the slash trail: a narrow ribbon of force peeling off the point, sweeping back along the arc the
    // point has just cut, and twisting round to rejoin the spiral (so it reads as motion and is held at
    // both ends)
    let p1s = g + swing(-ax * (BLADE - 1.2), sgn * 0.3);
    // the point of the spiral nearest to it, but not one far below it
    let away = |p: &V3| (*p - p1s).len() + if p[2] < p1s[2] - 4.0 { 4.0 } else { 0.0 };
    let qs = strands.concat().into_iter().min_by(|a, b| away(a).total_cmp(&away(b))).ok_or("no spiral")?;
    let t0 = tip + ax * 0.4;
    let ctrl = [t0, g + swing(-ax * (BLADE - 0.4), sgn * 0.15), p1s, (p1s + qs) / 2.0 + UP * 1.2, qs];
    let mut cl = Vec::new();
    // Catmull-Rom through the control points
    for i in 0..4usize {
        let (p0, p1, p2, p3) = (ctrl[i.saturating_sub(1)], ctrl[i], ctrl[i + 1], ctrl[(i + 2).min(4)]);
        let (s, e) = (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3, p1 * 3.0 - p0 - p2 * 3.0 + p3);
        for u in (0..12).map(|j| f64::from(j) / 12.0) {
            cl.push((p1 * 2.0 + (p2 - p0) * u + s * (u * u) + e * u.powi(3)) * 0.5);
        }
    }
    cl.push(qs);
    let (mut a2, mut bs) = (Vec::new(), Vec::new());
    for (i, q) in cl.iter().copied().enumerate() {
        let t = i as f64 / (cl.len() as f64 - 1.0);
        let tg = (cl[(i + 1).min(cl.len() - 1)] - cl[i.saturating_sub(1)]).unit();
        let base_w = if tg.dot(nn).abs() < 0.95 { tg.cross(nn).unit() } else { tg.cross(ax).unit() };
        let tw = 1.6 * PI * t;
        let wv = base_w * tw.cos() + tg.cross(base_w) * tw.sin();
        let hw = fp(0.3, 0.55) + fp(0.45, 0.4) * (PI * (t * 1.4).min(1.0) / 2.0).sin();
        a2.push(q - wv * hw);
        bs.push(q + wv * hw);
    }
    f.apply_ops(&membrane_ops(polyline(&a2), polyline(&bs), tr, (70, 1), 0.0, 0.0, UP, 0.05));
    // where the trail leaves the point
    f.add(Sphere(t0, fp(0.4, 0.55)), 0.1);
    // sword knot: a cord loop round the grip below the pommel and a hanging tassel
    let rc = fp(0.32, 0.5);
    let kc = gc + ax * (GRIP * 0.38);
    let loops = linspace(0.0, TAU, 13).map(|a: f64| kc + (wd * a.cos() + nn * a.sin()) * 0.62).collect::<Vec<_>>();
    f.apply_ops(&chain_even(&loops, rc, 0.05));
    let hang = loops[3];
    let cord = [hang, hang + v(0.3, 0.2, -1.2), hang + v(0.5, 0.5, -2.4)];
    f.apply_ops(&chain_even(&cord, rc, 0.08));
    let tq = cord[cord.len() - 1];
    // tassel head
    f.add(Sphere(tq, 0.55), 0.1);
    // tassel skirt, shortened
    f.add(Cone(tq - v(0.0, 0.0, 0.3), tq - v(0.0, 0.0, 1.2), 0.55, 0.62), 0.15);
    // binding
    f.add(Ring(tq - v(0.0, 0.0, 0.5), UP, 0.55, fp(0.14, 0.2)), 0.03);
    // a few thick cords hanging below
    for a in (0..5).map(|i| f64::from(i) * TAU / 5.0) {
        let d = v(a.cos(), a.sin(), 0.0);
        let q0 = tq - UP + d * 0.3;
        f.add(Cone(q0, q0 + d * 0.25 - v(0.0, 0.0, 1.6 + 0.2 * (3.0 * a).sin()), fp(0.34, 0.42), fp(0.32, 0.4)), 0.06);
    }
    f.floor(h - 0.6);
    let m_body = f.to_solid()?;

    // floor: inlaid rune disc, boss, cast-aside scabbard, coins
    let ts = h + 0.1;
    let mut rng = Rng::new(SEED + 9);
    let ring = |a: f64, r: f64, z: f64| v(0.4 + r * a.cos(), 2.4 + r * a.sin(), ts + z);
    let mut gops = vec![
        add(Cyl::new(v(0.4, 2.4, ts + 0.15), UP, 7.6, 0.4, 0.25), 0.0),
        add(Cone(v(0.4, 2.4, ts + 0.3), v(0.4, 2.4, ts + 1.3), 2.0, 1.0), 0.4), // boss
    ];
    for r in [5.4, 6.9] {
        let pts: Vec<V3> = linspace(0.0, TAU, 41).map(|a| ring(a, r, 0.62)).collect();
        gops.extend(cuts(chain_even(&pts, fp(0.2, 0.3), 0.03)));
    }
    for i in 0..12 {
        // glyphs raised, glowing, above the inlay
        let a = TAU * i as f64 / 12.0;
        let (d, e) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        let b = ring(a, 6.15, 0.5);
        let rg = fp(0.2, 0.3);
        let mut stroke = |a, b, r| gops.push(add(rod(a, b, r), 0.02));
        match i % 3 {
            0 => {
                // staff with a crossbar
                stroke(b - d * 0.45, b + d * 0.45, rg);
                stroke(b + d * 0.15 - e * 0.3, b + d * 0.15 + e * 0.3, rg * 0.9);
            }
            1 => {
                // chevron
                stroke(b - d * 0.4 - e * 0.35, b + d * 0.3, rg);
                stroke(b - d * 0.4 + e * 0.35, b + d * 0.3, rg);
            }
            _ => {
                // ringed dot
                gops.push(add(Sphere(b, rg * 1.2), 0.02));
                gops.push(add(Ring(b - UP * 0.05, UP, 0.42, rg * 0.6), 0.02));
            }
        }
    }
    // a scorched ring burnt round the circle: a crazed, blistered band just outside the inlay
    for i in 0..46 {
        let a = f64::from(i) * TAU / 46.0;
        let q = ring(a, 8.25 + rng.uniform(-0.3, 0.3), -0.05);
        if q[0].hypot(q[1]) < r_top - 1.2 {
            let blister = v(0.55, 0.4, 0.22 + rng.uniform(0.0, 0.08));
            gops.push(add(Ellipsoid(q, blister, rot(0.0, 0.0, a.to_degrees() + 90.0)), 0.15));
        }
    }
    // scabbard: a flattened tapering sheath with a chape and a locket, lying at the front left
    let (s0, s1) = (v(5.0, -8.6, ts + 0.55), v(-6.0, -5.2, ts + 0.45));
    let (sd, half, mid) = ((s1 - s0).unit(), (s1 - s0).len() / 2.0, (s0 + s1) / 2.0);
    let along = |c: V3, x: f64, y: f64, z: f64| Ellipsoid(c, v(x, y, z), frame3(UP, sd));
    gops.push(add(along(mid, half + 0.3, 0.95, 0.6), 0.0));
    gops.push(add(along(s1 + sd * 0.1, 0.9, 0.85, 0.6), 0.15)); // chape
    gops.push(add(along(s0 + sd, 0.7, 1.15, 0.75), 0.1)); // locket
    gops.push(sub(along(s0 - sd * 0.25 + UP * 0.15, 0.6, 0.65, 0.25), 0.05)); // mouth
    for u in [0.2, 0.8] {
        // throat and middle bands so it reads as a leather sheath, not a bone
        gops.push(add(along(s0.lerp(s1, u), 0.28, 1.05, 0.68), 0.05));
    }
    gops.push(add(along(mid + UP * 0.45, half - 0.6, 0.18, 0.2), 0.05)); // center seam
                                                                         // belt frog: a loop round the sheath below the locket, its strap trailing on the floor to a buckle
    let fc = s0 + sd * 2.4;
    let side = UP.cross(sd).unit();
    gops.push(add(along(fc, 0.5, 1.12, 0.78), 0.04));
    let st = [fc + side - UP * 0.2, fc + side * 2.2 + sd * 0.6 - UP * 0.35, fc + side * 3.0 + sd * 1.6 - UP * 0.38];
    for w in st.windows(2) {
        let d = w[1] - w[0];
        let strap = v(d.len() / 2.0 + 0.1, 0.42, fp(0.3, 0.32));
        gops.push(add(Cuboid((w[0] + w[1]) / 2.0, strap, 0.05, frame3(UP, d)), 0.05));
    }
    let bd = (st[2] - st[1]).unit();
    let bq = st[2] + bd * 0.5;
    let rb = fp(0.3, 0.32);
    let corners = [(-0.45, -0.6), (0.45, -0.6), (0.45, 0.6), (-0.45, 0.6), (-0.45, -0.6)];
    let buckle = corners.map(|(x, y)| bq + bd * x + UP.cross(bd) * y + UP * 0.05);
    gops.extend(chain_even(&buckle, rb, 0.03));
    gops.push(add(rod(bq - bd * 0.45 + UP * 0.05, bq + bd * 0.3 + UP * 0.12, rb * 0.9), 0.03)); // tongue
                                                                                                // a broken round shield lying behind the circle, split into two pieces, its boss on the larger one
    let sc = v(-7.0, 6.6, ts);
    for (a0, a1, off) in [(0.0, 4.0, V3::splat(0.0)), (4.15, 6.1, v(-0.5, 0.5, 0.0))] {
        for a in linspace(a0, a1, 9) {
            gops.push(add(Ellipsoid(sc + off + v(a.cos(), a.sin(), 0.0) * 1.4, v(1.5, 1.5, 0.35), M3::ID), 0.25));
        }
    }
    gops.push(sub(Cuboid(sc + v(-1.0, 1.3, 0.3), v(0.12, 2.0, 1.0), 0.03, rot(0.0, 0.0, 25.0)), 0.04)); // the split
    let boss = sc + v(0.2, -0.2, 0.25);
    gops.push(add(Sphere(boss, 0.75), 0.15));
    gops.push(add(Ring(boss, UP, 2.85, fp(0.18, 0.25)), 0.05)); // rim
    let ct = fp(0.3, 0.5);
    for (x, y) in [(-8.4, 3.0), (-7.2, 4.4), (8.6, 5.6), (7.4, -1.8)] {
        gops.push(add(Cyl::new(v(x, y, ts + ct), UP, 0.85, ct, 0.06), 0.03));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    gf.floor(h - 0.6);
    let base = textured_base(DIAM, Style::Flagstone, SEED, cfg)?;
    figure(base.union(&gf.to_solid()?).union(&m_body), &[])
}

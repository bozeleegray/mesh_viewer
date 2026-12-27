//! Marilith, Large, 50 mm base: a general of the Abyss, a six-armed demon whose armoured upper body
//! rises from the coils of a great serpent tail, every hand gripping a curved blade, the arms fanned out in
//! a whirling guard round it, its horned, crowned head held high.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, frame, linspace, rot, v};
use crate::kits::parts::Band;
use crate::kits::place::two_bone;
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, fiend, parts, pose};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Crisp curved scimitar gripped at hd: a flat blade (rounded-box segments) widening toward a clipped
/// point and curving back toward its spine, a crossguard with down-turned quillons, a grip and a pommel.
/// edge: the side the cutting edge faces (the blade curves away from it).
fn scimitar(cfg: &Cfg, hd: V3, bdir: V3, edge: V3, ll: f64, ww: f64) -> (Vec<Op>, V3) {
    let ax = bdir.unit();
    let e = (edge - ax * edge.dot(ax)).unit();
    let nrm = ax.cross(e);
    let tt = cfg.pick(0.4, 0.56);
    let bev = cfg.pick(0.3, 0.1); // how much the blade thins toward its edge
    let base = hd + ax * 1.7;
    let blade = move |p: V3| {
        let (dx, dy, dz) = (p[0] - base[0], p[1] - base[1], p[2] - base[2]);
        let a = dx * ax[0] + dy * ax[1] + dz * ax[2];
        let b = dx * e[0] + dy * e[1] + dz * e[2];
        let c = dx * nrm[0] + dy * nrm[1] + dz * nrm[2];
        let ac = a.clamp(0.0, ll);
        // clipped back near the point
        let back =
            -0.32 * ac * ac / ll - ww * 0.45 + (if ac > 0.86 * ll { (ac - 0.86 * ll) / (0.14 * ll) * ww * 0.55 } else { 0.0 });
        let wid = if ac < 0.8 * ll {
            ww * (0.85 + 0.44 * ac / ll)
        } else {
            ww * 1.2 * (1.0 - (ac - 0.8 * ll) / (0.2 * ll)).clamp(0.0, 1.0)
        };
        let u = ((b - back) / wid.max(0.001)).clamp(0.0, 1.0);
        let d2 = (back - b).max(b - (back + wid)).max((-a).max(a - ll));
        let d3 = c.abs() - tt * (1.0 - bev * u); // thick spine, bevelled toward the edge
        d2.max(d3) / 1.2
    };
    let ext = ll + ww + 2.0;
    let mut ops = vec![add(Func(blade, base - V3::splat(ext), base + V3::splat(ext)), 0.0)];
    let tip = base + ax * ll + e * (-0.32 * ll + 0.1 * ww);
    ops.push(add(Cuboid(hd + ax * 1.35, v(ww * 1.25, 0.42, 0.32), 0.12, M3([e, nrm, ax])), 0.05)); // crossguard
    for sg in [-1.0, 1.0] {
        let q = hd + ax * 1.35 + e * sg * ww * 1.25;
        ops.push(add(Cone(q, q - ax * 0.7 + e * sg * 0.15, 0.36, cfg.r_feature(0.3)), 0.05)); // quillons
    }
    ops.push(add(Cone(hd - ax * 1.4, hd + ax * 1.3, cfg.r_haft(0.5), cfg.r_haft(0.5)), 0.0)); // grip
    ops.push(add(Sphere(hd - ax * 1.75, 0.72), 0.1)); // pommel
    ops.push(add(Cone(hd - ax * 2.3, hd - ax * 3.0, 0.4, cfg.r_feature(0.3)), 0.05));
    (ops, tip)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1899;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.15);
    let zz = |z: f64| hh + z;
    let pose = Pose {
        scale: 1.55,
        pelvis: v(0.0, 1.0, zz(16.0)),
        pelvis_rot: v(4.0, 0.0, 0.0),
        chest_rot: v(2.0, 0.0, 6.0),
        head_rot: v(-4.0, 0.0, -6.0),
        span_mul: 1.0,
        head_scale: 1.0,
        ankle: Sides(v(-2.0, 1.0, zz(4.0)), v(2.0, 1.0, zz(4.0))),
        hand: Sides(v(-12.0, -4.0, zz(40.0)), v(12.0, -5.0, zz(41.0))),
        elbow_pole: Sides(v(-0.6, 0.6, -0.6), v(0.6, 0.6, -0.6)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let mut ops = pose::torso(&jt, -0.4, 1.0);
    let pp = |q: V3| jt.pelvis + jt.rp * (q * s);
    let pc = |q: V3| jt.chest + jt.rc * (q * s);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.95, true));
    }
    // the serpent tail rearing into the waist and coiling on the ground
    let rise = vec![pp(v(0.0, 0.2, -0.4)), pp(v(0.0, 1.0, -4.0)), v(0.0, 6.0, zz(3.0)), v(0.0, 7.0, zz(2.6))];
    let mut pts = linspace(0.0, 1.0, 14).map(|t| fiend::cubic(&rise, t)).collect::<Vec<_>>();
    let mut rads = linspace(0.0, 1.0, 14).map(|t| 3.2 * s * 0.85 * (1.0 - 0.2 * t)).collect::<Vec<_>>();
    for i in 1..81 {
        let u = i as f64 / 80.0;
        let th = (90.0 + 520.0 * u).to_radians();
        let r = 7.0 + 12.5 * u;
        let rt = rads[13] * (1.0 - u) + 0.6 * u;
        pts.push(v(r * th.cos(), r * th.sin(), zz(rt * 0.9)));
        rads.push(rt);
    }
    for i in 0..pts.len() - 1 {
        ops.push(add(Cone(pts[i], pts[i + 1], rads[i], rads[i + 1]), if i < 14 { 0.6 } else { 0.35 }));
    }
    ops.push(add(Ellipsoid(pp(v(0.0, 0.3, -0.9)), v(3.0, 2.5, 2.4) * s, jt.rp), 1.2)); // hips flaring into the tail
    // two extra pairs of arms below the first, each gripping a scimitar
    let mut arms = Vec::new();
    for sx in [-1.0, 1.0] {
        arms.push((jt.sh[sx], jt.elbow[sx], jt.hand[sx], sx, 0.0));
        let mids = Pair([v(-13.0, -3.0, zz(33.0)), v(11.0, -8.5, zz(27.0))]);
        let lows = Pair([v(-9.5, -10.5, zz(19.0)), v(11.5, -5.0, zz(18.0))]);
        for (row, (dz, tgt)) in [(-2.6, mids[sx]), (-5.0, lows[sx])].into_iter().enumerate() {
            let sh = pc(v(sx * 3.3, 0.2, 2.35 + dz));
            let (el, hd) = two_bone(sh, tgt, 5.4 * s, 5.4 * s, v(sx * 0.6, 0.7, -0.5));
            ops.push(add(Sphere(sh, 1.25 * s), 0.6));
            ops.push(add(Cone(sh, el, 1.0 * s, 0.82 * s), 0.4));
            ops.push(add(Sphere(el, 0.8 * s), 0.3));
            ops.push(add(Cone(el, hd, 0.8 * s, 0.6 * s), 0.3));
            arms.push((sh, el, hd, sx, row as f64 + 1.0));
        }
    }
    let mut blades = Vec::new();
    let mut det = Vec::new();
    let mut tips = Vec::new();
    // a whirling fan: each blade at its own angle (raised overhead, cocked back, thrust forward, low guard, cutting down)
    let bdirs = [
        v(0.3, 0.3, 1.0),
        v(0.45, -0.1, 1.0),
        v(-0.55, 0.65, 0.55),
        v(0.05, -1.0, 0.25),
        v(0.25, -1.0, -0.35),
        v(0.9, -0.1, -0.45),
    ];
    let edges = [v(-1.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 0.0, -1.0), v(0.0, 0.0, -1.0), v(0.0, -1.0, 0.0)];
    for (sh, el, hd, sx, row) in arms.iter().copied() {
        let n = row as usize * 2 + (sx > 0.0) as usize;
        let (bdir, edge) = (bdirs[n].unit(), edges[n]);
        let (fb, fd) = pose::fist(cfg, hd, bdir, (bdir.cross(edge) + bdir * 0.01).unit(), 1.5);
        ops.extend(fb);
        det.extend(fd);
        let (bo, tip) = scimitar(cfg, hd, bdir, edge, 10.0 - 1.2 * row, 1.3);
        blades.extend(bo);
        tips.push(tip);
        // muscle: deltoid, biceps, forearm
        let (a1, a2) = ((el - sh).unit(), (hd - el).unit());
        det.push(add(
            Ellipsoid(sh + (el - sh) * 0.5, v(1.1, 1.1, 2.2) * s * 0.7, M3([frame(a1, UP).0, frame(a1, UP).1, a1])),
            0.6,
        ));
        det.push(add(
            Ellipsoid(el + (hd - el) * 0.3, v(0.95, 0.95, 1.8) * s * 0.7, M3([frame(a2, UP).0, frame(a2, UP).1, a2])),
            0.5,
        ));
    }
    let (hb, hdd) = pose::head(cfg, &jt, false, false, 0.9, false);
    let ppp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hdd);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(58.0)), h);
    ops.extend(blades);
    f.apply_ops(&ops);
    f.apply_each(&det);
    let (hs, rh) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(ppp(q), r * hs, rh);
    // head: pointed chin, swept-back horns, spiked crown, streaming hair
    f.add(ee(v(0.0, -1.8, -2.1), v(0.5, 0.5, 0.5)), 0.3);
    for sx in [-1.0, 1.0] {
        // a stern, regal face: level heavy brows drawn down at the centre, high cheekbones, a set mouth
        f.add(Cone(ppp(v(sx * 1.15, -1.75, 0.55)), ppp(v(sx * 0.2, -2.0, 0.38)), cfg.r_feature(0.22), cfg.r_feature(0.2)), 0.12);
        f.add(ee(v(sx * 0.95, -1.55, -0.45), v(0.45, 0.3, 0.3)), 0.25);
        f.add(ee(v(sx * 0.55, -1.98, 0.12), v(0.34, 0.12, 0.08)), 0.04); // heavy upper lids over narrowed eyes
    }
    // a straight nose
    f.add(Cone(ppp(v(0.0, -2.0, 0.35)), ppp(v(0.0, -2.35, -0.55)), cfg.r_feature(0.2), cfg.r_feature(0.24)), 0.12);
    f.sub(Cone(ppp(v(-0.42, -2.05, -1.15)), ppp(v(0.42, -2.05, -1.15)), 0.07, 0.07), 0.02); // the mouth, set in a hard line
    for sx in [-1.0, 1.0] {
        f.apply_ops(&bones::bezier_tube(
            ppp(v(sx * 1.0, -1.0, 1.6)),
            ppp(v(sx * 2.0, 0.6, 2.6)),
            ppp(v(sx * 2.2, 2.8, 2.4)),
            cfg.r_feature(0.55 * hs),
            cfg.tip(0.2),
            10,
            0.2,
        ));
    }
    let up = rh * v(0.0, 0.0, 1.0);
    f.add(Ring(ppp(v(0.0, 0.1, 1.5)), up.unit(), 1.95 * hs, cfg.r_feature(0.45)), 0.15);
    f.add(Ring(ppp(v(0.0, 0.1, 1.05)), up.unit(), 2.02 * hs, cfg.r_feature(0.32)), 0.1); // the lower circlet
    for j in 0..9 {
        let a = (-90.0 + (j as f64 - 4.0) * 22.0).to_radians();
        let b = ppp(v(1.95 * a.cos(), 0.1 + 1.95 * a.sin(), 1.5));
        let ln = if j == 4 { 2.4 } else { 1.9 - 0.25 * (j as f64 - 4.0).abs() };
        f.add(Cone(b - up * 0.2, b + up * ln, cfg.r_feature(0.5), cfg.tip(0.18)), 0.06);
        f.add(Sphere(b + (b - ppp(v(0.0, 0.1, 1.5))).unit() * 0.25, cfg.r_feature(0.3)), 0.03); // a jewel at each spike's foot
        if j < 8 {
            // filigree arcs between the spikes
            let a2 = (-90.0 + (j as f64 - 3.0) * 22.0).to_radians();
            let b2 = ppp(v(1.95 * a2.cos(), 0.1 + 1.95 * a2.sin(), 1.5));
            f.apply_ops(&bones::bezier_tube(
                b + up * 0.3,
                (b + b2) / 2.0 + up * 0.9,
                b2 + up * 0.3,
                cfg.r_feature(0.22),
                cfg.r_feature(0.22),
                5,
                0.03,
            ));
        }
    }
    f.add(Ellipsoid(ppp(v(0.0, -1.95, 2.1)), v(0.42, 0.22, 0.55) * hs, rh), 0.05); // the central gem
    for j in 0..12 {
        let a = (-110.0 + 220.0 * j as f64 / 11.0).to_radians();
        let q0 = ppp(v(1.9 * a.sin(), 0.6 + 1.0 * a.cos() * 0.5, 0.9));
        let out = (rh * v(a.sin() * 0.5, 1.0, 0.0)).unit();
        f.apply_ops(&bones::bezier_tube(
            q0,
            q0 + out * 2.4 + v(0.0, 0.0, -0.6),
            q0 + out * 4.6 + v(0.0, 0.0, -3.0),
            cfg.r_feature(0.5),
            cfg.r_feature(0.32),
            8,
            0.15,
        ));
    }
    // armour: breastplate with a raised rim, waist bands where the scales begin, pauldrons, bracers
    let zc = jt.rc * v(0.0, 0.0, 1.0);
    f.add(Ellipsoid(pc(v(0.0, -0.2, 0.4)), v(2.95, 2.0, 2.7) * s, jt.rc), 0.4); // cuirass, shaped
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(pc(v(sx * 1.2, -1.45, 0.95)), v(1.25, 0.95, 1.05) * s, jt.rc), 0.5); // breast cups
        for j in 0..7 {
            // bead filigree arcs under them
            let a = (-70.0 + 140.0 * j as f64 / 6.0).to_radians();
            if let Some(q) = f.surface_point(
                pc(v(sx * 1.2, 0.0, 0.85 + 0.0)),
                (jt.rc * v(a.sin() * 0.7 * sx, -1.0, -0.55 + 0.25 * a.cos())).unit(),
                8.0,
            ) {
                f.add(Sphere(q, cfg.r_feature(0.32)), 0.04);
            }
        }
    }
    // the central keel
    f.add(Cone(pc(v(0.0, -1.85, 0.6)), pc(v(0.0, -1.55, -1.7)), cfg.r_feature(0.36), cfg.r_feature(0.3)), 0.15);
    if let Some(sb) = f.surface_point(pc(v(0.0, 0.0, -0.3)), (jt.rc * v(0.0, -1.0, 0.0)).unit(), 8.0) {
        // a sunburst boss on the keel
        f.add(Sphere(sb, 0.85), 0.15);
        let fw = (jt.rc * v(0.0, -1.0, 0.0)).unit();
        let (uu, vv, _) = frame(fw, UP);
        for j in 0..8 {
            let a = 2.0 * PI * j as f64 / 8.0;
            let dv = uu * a.cos() + vv * a.sin();
            f.add(Cone(sb + dv * 0.7, sb + dv * 1.6 - fw * 0.3, cfg.r_feature(0.3), cfg.tip(0.12)), 0.05);
        }
    }
    f.add(Ring(pc(v(0.0, 0.0, -2.0)), zc.unit(), 2.35 * s, cfg.r_feature(0.5)), 0.25); // rolled lower rim
    let nk = jt.chest + (jt.head - jt.chest) * 0.52;
    f.add(Band::new(nk, zc, 1.25 * s, 1.15 * s, 0.55, Some(jt.rc.0[0])), 0.15); // gorget
    f.add(Band::new(nk - zc * 0.9, zc, 2.0 * s, 1.6 * s, 0.35, Some(jt.rc.0[0])), 0.2); // its lower lame over the collarbones
    let zp = jt.rp * v(0.0, 0.0, 1.0);
    for j in 0..3 {
        // faulds: overlapping lames over the hips where the scales begin
        let c = pp(v(0.0, 0.05, 1.7 - 0.72 * j as f64));
        f.add(Band::new(c, zp, (2.6 + 0.16 * j as f64) * s, (2.05 + 0.14 * j as f64) * s, 0.3, Some(jt.rp.0[0])), 0.12);
        for kk in 0..9 {
            // rivets along each
            let a = (-80.0 + 160.0 * kk as f64 / 8.0).to_radians();
            f.add(
                Sphere(
                    c + (jt.rp.0[0] * a.sin() * (2.6 + 0.16 * j as f64) - jt.rp.0[1] * a.cos() * (2.05 + 0.14 * j as f64))
                        * s
                        * 1.02
                        - zp * 0.15,
                    cfg.r_feature(0.22),
                ),
                0.03,
            );
        }
    }
    for sx in [-1.0, 1.0] {
        let sh = jt.sh[sx];
        for rr in 0..3 {
            let d = v(sx * 1.0, 0.0, 0.9 - 0.35 * rr as f64).unit();
            f.add(
                Band::new(
                    sh + d * (2.2 + 0.1 * rr as f64) + v(0.0, 0.0, -0.9 * rr as f64),
                    d,
                    2.2,
                    1.4,
                    cfg.pick(0.35, 0.52),
                    Some(v(0.0, 1.0, 0.0)),
                ),
                0.15,
            );
        }
    }
    for (_, el, hd, _, _) in arms.iter().copied() {
        f.add(Cone(hd - (hd - el) * 0.45, hd - (hd - el) * 0.12, 0.95 * s, 0.85 * s), 0.12);
    }
    // tail belly scutes and fin spines
    for i in 2..14 {
        let tg = (pts[i + 1] - pts[i - 1]).unit();
        let belly = v(0.0, -1.0, 0.0) - tg * tg.dot(v(0.0, -1.0, 0.0));
        if belly.len() < 0.001 {
            continue;
        }
        let belly = belly.unit();
        let sd = tg.cross(belly).unit();
        f.add(Ellipsoid(pts[i] + belly * rads[i] * 0.85, v(rads[i] * 0.65, 0.45, 0.6), M3([sd, belly, tg])), 0.15);
    }
    for i in 2..pts.len() - 3 {
        // overlapping scale rows over the back and flanks of the tail and its coil
        let tg = (pts[i + 1] - pts[i - 1]).unit();
        let sd = tg.cross(v(0.0, 0.0, 1.0)).unit();
        let dors = sd.cross(tg).unit();
        for kk in -2..3 {
            let a = (30.0 * kk as f64 + (if i % 2 == 1 { 15.0 } else { 0.0 })).to_radians();
            let nn = dors * a.cos() + sd * a.sin();
            f.add(
                Ellipsoid(
                    pts[i] + nn * rads[i] * 0.93 - tg * 0.25,
                    v(rads[i] * 0.28, rads[i] * 0.35, 0.3),
                    M3([nn.cross(tg), tg, nn]),
                ),
                0.08,
            );
        }
    }
    for i in (6..pts.len() - 6).step_by(4) {
        let tg = (pts[i + 1] - pts[i - 1]).unit();
        let sd = tg.cross(v(0.0, 0.0, 1.0));
        let dors = if sd.len() > 0.001 { sd.cross(tg).unit() } else { v(0.0, 1.0, 0.0) };
        let q = pts[i] + dors * rads[i] * 0.85;
        f.add(Cone(q, q + (dors - tg * 0.5).unit() * (rads[i] * 0.5).max(0.8), cfg.r_feature(0.5), cfg.tip(0.2)), 0.12);
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let head_top = jt.crown[2] - hh; // the crown of the head, under the spiked crown
    let m_fig = f.to_solid()?;
    // Abyssal rock, a shattered shield, bones
    let sc = v(-8.0, -13.0, zz(0.5));
    // boss
    let mut gops = vec![
        add(Ellipsoid(sc, v(2.8, 2.6, cfg.pick(0.5, 0.65)), rot(6.0, -4.0, 30.0)), 0.0),
        sub(Cone(sc + v(3.0, -1.0, 0.0), sc + v(0.6, 1.4, 0.0), 0.7, 0.7), 0.1),
        add(Sphere(sc + v(0.0, 0.0, 0.45), 0.7), 0.2),
    ];
    gops.extend(bones::bone(cfg, v(8.0, -14.0, zz(0.6)), v(12.6, -10.6, zz(0.6)), 0.7, 1.2));
    // battlefield debris: a broken spear and a sword stuck in the ground, arrows, a dented helm, a fallen banner, a skull
    let sp0 = v(-16.0, -15.0, zz(-0.5));
    let sdd = v(0.35, 0.2, 1.0).unit();
    // snapped
    gops.push(add(Cone(sp0, sp0 + sdd * 7.5, cfg.r_haft(0.5), cfg.r_haft(0.45)), 0.0));
    gops.push(add(Cone(sp0 + sdd * 7.5, sp0 + sdd * 7.9 + v(0.5, -0.3, 0.2), cfg.r_haft(0.45), 0.2), 0.05));
    let sw0 = v(15.5, -15.0, zz(-1.0));
    let swd = v(-0.25, 0.3, 1.0).unit();
    gops.push(add(
        Cuboid(
            sw0 + swd * 3.0,
            v(0.75, cfg.pick(0.3, 0.52), 3.4),
            0.06,
            M3([swd.cross(v(0.0, 1.0, 0.0)).unit(), swd.cross(swd.cross(v(0.0, 1.0, 0.0))).unit(), swd]),
        ),
        0.0,
    ));
    gops.push(add(
        Cuboid(
            sw0 + swd * 6.6,
            v(2.0, 0.4, 0.35),
            0.1,
            M3([swd.cross(v(0.0, 1.0, 0.0)).unit(), swd.cross(swd.cross(v(0.0, 1.0, 0.0))).unit(), swd]),
        ),
        0.05,
    ));
    gops.push(add(Cone(sw0 + swd * 6.8, sw0 + swd * 9.0, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.05));
    gops.push(add(Sphere(sw0 + swd * 9.3, 0.65), 0.05));
    for (c, d) in [
        ([5.5, -19.5], v(0.3, -0.5, 1.0)),
        ([7.5, -19.0], v(-0.2, -0.4, 1.0)),
        ([17.0, 9.5], v(0.5, 0.2, 1.0)),
        ([-19.5, -3.0], v(-0.3, 0.4, 1.0)),
    ] {
        let a0 = v(c[0], c[1], zz(-0.3));
        let dd = d.unit();
        gops.push(add(Cone(a0, a0 + dd * 4.0, cfg.r_haft(0.3), cfg.r_haft(0.3)), 0.0));
        for sg in [-1.0, 1.0] {
            // fletching
            gops.push(add(
                Cuboid(
                    a0 + dd * 3.5 + dd.cross(v(0.0, 0.0, 1.0)) * sg * 0.35,
                    v(0.35, cfg.pick(0.15, 0.45), 0.55),
                    0.05,
                    M3([dd.cross(v(0.0, 0.0, 1.0)).unit(), dd.cross(dd.cross(v(0.0, 0.0, 1.0))).unit(), dd]),
                ),
                0.05,
            ));
        }
    }
    let hm = v(-18.0, 6.0, zz(1.2));
    // dented helm with a brim
    gops.push(add(Ellipsoid(hm, v(1.9, 2.1, 1.7), rot(25.0, 0.0, 40.0)), 0.0));
    gops.push(sub(Sphere(hm + v(1.1, -1.2, 1.0), 0.7), 0.1));
    gops.push(add(Ring(hm + v(0.0, 0.0, -0.9), v(0.3, 0.0, 1.0).unit(), 2.0, cfg.pick(0.35, 0.52)), 0.1));
    let (bp0, bp1) = (v(-4.0, 20.0, zz(0.6)), v(9.0, 18.5, zz(0.6)));
    gops.push(add(Cone(bp0, bp1, cfg.r_haft(0.5), cfg.r_haft(0.5)), 0.0)); // the banner pole
    for j in 0..5 {
        // its torn cloth lying in folds
        let q = bp0 + (bp1 - bp0) * (0.1 + 0.15 * j as f64) + v(0.0, -1.6, -0.3);
        gops.push(add(
            Cuboid(
                q,
                v(1.1, 1.5 + 0.3 * (j % 2) as f64, 0.3),
                0.2,
                rot(0.0, 8.0 * ((j % 2) as f64 * 2.0 - 1.0), 10.0 * j as f64),
            ),
            0.2,
        ));
    }
    gops.extend(parts::small_skull(cfg, v(16.5, 2.0, zz(1.4)), 60.0, -15.0, 0.0, 0.8, false, None));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}

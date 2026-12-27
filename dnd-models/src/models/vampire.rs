//! Vampire, Medium, 25 mm base: an undead noble rising to strike in a crypt, the left arm flung up and
//! out holding the edge of its great cape so it spreads behind like a wing, the right hand reaching
//! forward, fingers hooked into long-nailed claws, lips drawn back from the fangs.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::parts::{Panel, membrane, polyline};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{claws, pose};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Prim, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};

/// Slicked-back hair in the head frame: a shell just over the cranium, cut off in front along a clean hairline that
/// recedes at the temples and dips to a widow's peak, and falling lower at the back to the nape.
fn slick_hair(c: V3, m: M3, s: f64) -> impl Prim {
    let (o, r) = (v(0.0, 0.4, 0.5), v(2.2, 2.42, 2.25));
    let hair = move |p: V3| {
        let q = m.inv(p - c) / s;
        let shell = ((q - o).zip(r, |a, b| a / b).len() - 1.0) * 2.2;
        let line = -1.45 + 0.6 * (q[0] / 1.6).powi(2) - 0.5 * (-(q[0] / 0.38).powi(2)).exp();
        let nape = -0.25 - ((q[1] + 0.4) / 2.4).clamp(0.0, 1.0);
        shell.max((line - q[1]) * 0.8).max((nape - q[2]) * 0.8) * s
    };
    let e = V3::splat((0.5 + 2.42) * s + 0.2);
    Func(hair, c - e, c + e)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1441;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.12, 0.12));
    let zz = |z: f64| hh + z;
    let pose = Pose {
        scale: 1.0,
        pelvis: v(0.0, 1.0, zz(14.4)),
        pelvis_rot: v(4.0, 0.0, -8.0),
        chest_rot: v(6.0, 0.0, -6.0),
        head_rot: v(-6.0, 0.0, 10.0),
        span_mul: 0.95,
        head_scale: 1.06,
        leg_mul: 1.03,
        ankle: Sides(v(-2.4, 3.4, zz(1.5)), v(2.0, -2.0, zz(1.5))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        hand: Sides(v(-3.8, -8.4, zz(18.0)), v(8.4, 1.4, zz(25.0))),
        elbow_pole: Sides(v(-0.8, 0.3, -0.8), v(0.9, 0.6, -0.6)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let mut ops = pose::torso(&jt, -0.4, 0.95);
    let mut det = Vec::new();
    let pp = |q: V3| jt.pelvis + jt.rp * (q * s);
    let pc = |q: V3| jt.chest + jt.rc * (q * s);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.0, false));
        ops.extend(pose::leg(&jt, sx, 0.95));
        let (b, d) = pose::boot_ops(&jt, sx, false, 0.6, zz(0.0));
        ops.extend(b);
        det.extend(d);
    }
    // coat skirts: open at the front, round the hips, falling to tails split by a vent at the back
    let mut skirt = Vec::new();
    for sx in [-1.0, 1.0] {
        // cut away to the sides
        let af = polyline(&[pp(v(sx * 0.95, -2.35, 1.1)), pp(v(sx * 2.45, -1.95, -1.6)), pp(v(sx * 3.3, -0.4, -4.6))]);
        let bv = polyline(&[pp(v(sx * 0.32, 2.35, 1.1)), pp(v(sx * 0.36, 2.95, -3.0)), pp(v(sx * 0.42, 3.4, -6.7))]);
        skirt.extend(membrane(
            &af,
            &bv,
            Panel { t: cfg.pick(0.8, 1.0), nu: 9, nv: 5, sag: 0.9, hint: v(sx, 0.5, 0.0), ..Panel::default() },
        ));
        for (ua, ub) in linspace(0.0, 1.0, 8).collect::<Vec<_>>().windows(2).map(|w| (w[0], w[1])) {
            // the coat's front edge, faced
            skirt.push(add(Cone(af(ua), af(ub), cfg.r_feature(0.4), cfg.r_feature(0.42)), 0.1));
        }
    }
    ops.extend(skirt);
    // the waist seam
    ops.push(add(Ring(pp(v(0.0, 0.2, 1.15)), (jt.rp * v(0.0, 0.0, 1.0)).unit(), 2.75, cfg.r_feature(0.36)), 0.15));
    let (hb, hd) = pose::head(cfg, &jt, false, false, 0.92, false);
    let ppp = |q: V3| jt.on_head(q);
    ops.push(add(slick_hair(jt.head, jt.rh, jt.hs), 0.08)); // slicked-back hair, a crisp hairline
    ops.extend(hb);
    det.extend(hd);
    // left fist raised, gripping the cape edge
    let hl = jt.hand[1.0];
    let (fb, fd) = pose::fist(cfg, hl, v(0.0, 0.0, 1.0), (hl - jt.elbow[1.0]).unit(), 1.0);
    ops.extend(fb);
    det.extend(fd);
    let mut hops = Vec::new();
    let wr = jt.wrist[-1.0];
    let fw = (jt.hand[-1.0] - jt.elbow[-1.0]).unit();
    let pnv = v(0.0, -0.2, -1.0);
    claws::hand(cfg, &mut hops, wr, fw, pnv, 1.05, 22.0, 40.0, 1.55, 18.0); // long nails
    let pn = (pnv - fw * pnv.dot(fw)).unit();
    let sd = pn.cross(fw).unit();
    // the ring finger's knuckle (as ghoul._hand)
    let knk = wr + fw * 0.75 * 1.05 + fw * 0.7 * 1.05 + sd * 0.5 * 0.32 * 1.05;
    let ring = knk + fw * 0.3 - pn * 0.36;
    hops.push(add(Ellipsoid(ring, v(0.3, 0.16, 0.3) * cfg.pick(1.0, 1.6), M3([sd, -pn, fw])), 0.05)); // signet ring
    // the cape: from the shoulders, the left edge carried up and out by the fist, pooling behind
    let back = jt.rc * v(0.0, 1.0, 0.0);
    let (sh_l, sh_r) = (jt.sh[1.0] + back * 1.0, jt.sh[-1.0] + back * 1.0);
    let aa = polyline(&[sh_l, hl + v(0.0, 0.3, 0.2), hl + v(1.3, 3.2, -9.0), v(8.0, 7.0, zz(0.6))]);
    let bb = polyline(&[sh_r, sh_r + v(-2.0, 2.4, -6.0), v(-6.0, 8.2, zz(0.6))]);
    let mut cape = membrane(
        &aa,
        &bb,
        Panel { t: cfg.pick(0.85, 1.0), nu: 20, nv: 9, scallop: 0.0, sag: 3.3, hint: v(0.0, 1.0, 0.1), ..Panel::default() },
    );
    for (sx, u0) in [(1.0, 0.1), (-1.0, 0.06)] {
        // the rolled lining edge down both free edges
        let ee = |u: f64| if sx > 0.0 { aa(u) } else { bb(u) };
        let us = linspace(u0, 1.0, 14).collect::<Vec<_>>();
        for (ua, ub) in us.windows(2).map(|w| (w[0], w[1])) {
            cape.push(add(Cone(ee(ua), ee(ub), cfg.r_feature(0.42), cfg.r_feature(0.42)), 0.12));
        }
    }
    // the high stiff collar standing up behind the head
    let nb = jt.neck + back * 1.2;
    let c0 = polyline(&[nb + jt.rc * v(-2.0, -0.6, 0.0), nb + jt.rc * v(0.0, 0.5, 0.0), nb + jt.rc * v(2.0, -0.6, 0.0)]);
    let c1 = polyline(&[nb + jt.rc * v(-3.6, 1.1, 3.2), nb + jt.rc * v(0.0, 2.3, 3.7), nb + jt.rc * v(3.6, 1.1, 3.2)]);
    let mut collar =
        membrane(&c0, &c1, Panel { t: cfg.pick(0.85, 0.9), nu: 10, nv: 4, hint: v(0.0, 1.0, 0.0), ..Panel::default() });
    let us = linspace(0.0, 1.0, 10).collect::<Vec<_>>();
    for (ua, ub) in us.windows(2).map(|w| (w[0], w[1])) {
        // the collar's stiff rolled edge
        collar.push(add(Cone(c1(ua), c1(ub), cfg.r_feature(0.4), cfg.r_feature(0.4)), 0.1));
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(29.0)), h);
    ops.extend(cape);
    ops.extend(collar);
    f.apply_ops(&ops);
    // drape folds radiating from the raised fist over the cape's outer face (found by probing for the
    // rearmost solid along +Y), widening to the hem
    let mut fops = Vec::new();
    let ys = arange(-5.0, 7.0, 0.05).collect::<Vec<_>>();
    for kk in 0..7 {
        let ss = aa(0.13) + (bb(0.06) - aa(0.13)) * 0.06 * kk as f64;
        let w = kk as f64 / 6.0;
        let ee = aa(0.97) * (1.0 - w) + bb(0.97) * w;
        let mut found = Vec::new();
        for t in linspace(0.1, 1.0, 10) {
            let q = ss + (ee - ss) * t;
            // the rearmost solid along Y
            let inside = ys.iter().map(|&y| q + v(0.0, y, 0.0)).filter(|&p| f.sample(p) < -0.05).last();
            if let Some(p) = inside {
                found.push((t, p - v(0.0, 0.12, 0.0)));
            }
        }
        if found.len() < 3 {
            continue;
        }
        let ts = found.iter().copied().map(|(a, _)| a).collect::<Vec<_>>();
        let mut cs = found.iter().copied().map(|(_, b)| b).collect::<Vec<_>>();
        // smooth the probed depth
        let ys: Vec<f64> = cs.iter().map(|c: &V3| c[1]).collect();
        for i in 1..cs.len() - 1 {
            cs[i].0[1] = 0.25 * ys[i - 1] + 0.5 * ys[i] + 0.25 * ys[i + 1];
        }
        for i in 0..cs.len() - 1 {
            if (cs[i + 1] - cs[i]).len() < 3.0 {
                fops.push(add(
                    Cone(cs[i], cs[i + 1], cfg.r_feature(0.3 + 0.5 * ts[i]), cfg.r_feature(0.3 + 0.5 * ts[i + 1])),
                    0.3,
                ));
            }
        }
    }
    f.apply_ops(&fops);
    f.apply_each(&det);
    f.apply_each(&hops);
    let hs = jt.hs;
    let eee = |q: V3, r: V3| Ellipsoid(ppp(q), r * hs, jt.rh);
    // face: widow's peak, pointed ears, brow, hollow cheeks, open mouth with fangs
    for sx in [-1.0, 1.0] {
        // pointed ears
        f.add(Cone(ppp(v(sx * 1.85, 0.2, -0.3)), ppp(v(sx * 2.7, 0.75, 0.8)), cfg.r_feature(0.45), cfg.tip(0.12)), 0.2);
        f.sub(eee(v(sx * 1.2, -1.6, -1.0), v(0.38, 0.45, 0.5)), 0.2); // hollow cheeks
        f.add(eee(v(sx * 0.62, -2.0, 0.38), v(0.5, 0.22, 0.16)), 0.08); // sharp brow
        // fangs
        f.add(Cone(ppp(v(sx * 0.32, -2.2, -1.38)), ppp(v(sx * 0.3, -2.25, -1.85)), cfg.r_feature(0.16), cfg.tip(0.07)), 0.02);
    }
    f.sub(eee(v(0.0, -2.3, -1.55), v(0.55, 0.3, 0.22)), 0.08); // the snarl
    let gr = cfg.pick(0.13, 0.17) * hs;
    for x in linspace(-1.7, 1.7, 10) {
        // combed strands: grooves following the hair's surface front to back
        let mut prev = None;
        for y in linspace(-1.3, 2.7, 14) {
            let w2 = 1.0 - (x / 2.2).powi(2) - ((y - 0.4) / 2.42).powi(2);
            if w2 <= 0.02 {
                prev = None;
                continue;
            }
            let q = ppp(v(x, y, 0.5 + 2.25 * w2.sqrt()));
            if let Some(prev) = prev {
                f.sub(Cone(prev, q, gr, gr), 0.03);
            }
            prev = Some(q);
        }
    }
    // jabot, brooch, waistcoat buttons, coat cuffs and lapels
    let pr = cfg.pick(0.3, 0.5);
    for j in 0..5 {
        // the jabot: tiers of vertical pleats cascading down from the throat, narrowing
        let w = 0.9 - 0.13 * j as f64;
        for xx in linspace(-w, w, 5) {
            let q = pc(v(xx, -2.45 - 0.1 * j as f64 - 0.16 * (1.0 - (xx / w).powi(2)), 2.15 - 0.5 * j as f64));
            f.add(Ellipsoid(q, v(pr, pr, 0.45), jt.rc * rot(0.0, -18.0 * xx / w, 0.0)), 0.08);
        }
    }
    f.add(Sphere(pc(v(0.0, -2.6, 2.1)), cfg.r_feature(0.36)), 0.05); // brooch
    for j in 0..3 {
        f.add(Sphere(pc(v(0.5, -2.2, -0.2 - 0.7 * j as f64)), cfg.r_feature(0.22)), 0.02);
    }
    for sx in [-1.0, 1.0] {
        // lapel edge
        f.add(Cone(pc(v(sx * 1.2, -2.2, 2.0)), pc(v(sx * 0.7, -2.2, -1.8)), cfg.r_feature(0.4), cfg.r_feature(0.3)), 0.15);
        let (el, wr2) = (jt.elbow[sx], jt.wrist[sx]);
        let cuff = wr2 - (wr2 - el) * 0.15;
        f.add(Cone(cuff, cuff - (wr2 - el) * 0.18, 0.95 * s, 0.85 * s), 0.1);
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 5.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?;
    // crypt floor: a cracked coffin lid behind, a toppled goblet
    let rl = rot(0.0, 0.0, -25.0);
    let lc = v(-3.4, 7.4, zz(0.35));
    // carved cross crack
    let mut gops = vec![
        add(Cuboid(lc, v(1.9, 3.6, 0.4), 0.15, rl), 0.0),
        add(Cuboid(lc + rl * v(0.0, -1.0, 0.45), v(0.25, 1.4, 0.15), 0.05, rl), 0.05),
        add(Cuboid(lc + rl * v(0.0, -1.6, 0.45), v(0.9, 0.25, 0.15), 0.05, rl), 0.05),
        sub(Cone(lc + rl * v(-2.2, 1.0, 0.5), lc + rl * v(2.2, 1.8, 0.5), 0.12, 0.12), 0.03),
    ];
    let gc = v(-6.6, -5.4, zz(0.75));
    let ga = v(1.0, 0.4, 0.0).unit();
    // bowl, on its side stem foot spilled wine
    gops.push(add(Cone(gc, gc + ga * 1.6, 0.45, 0.85), 0.1));
    gops.push(add(Cone(gc - ga * 0.9, gc, 0.22, 0.25), 0.1));
    gops.push(add(Cone(gc - ga * 1.15, gc - ga * 0.9, 0.7, 0.7), 0.05));
    gops.push(add(Ellipsoid(gc + ga * 2.6 + v(0.0, 0.0, -0.55), v(1.3, 0.9, 0.2), M3::ID), 0.2));
    let cr = cfg.pick(0.48, 0.58);
    for (cb, ch) in [(lc + rl * v(1.1, 2.4, 0.4), 2.2), (lc + rl * v(-1.0, 2.0, 0.4), 1.5), (v(5.6, -6.2, zz(0.0)), 1.9)] {
        let top = cb + v(0.0, 0.0, ch);
        // candle flame wax drips
        gops.push(add(Cone(cb, top, cr, cr * 0.94), 0.05));
        gops.push(add(Ellipsoid(top + v(0.0, 0.0, 0.62), v(cfg.r_feature(0.3), cfg.r_feature(0.3), 0.55), M3::ID), 0.1));
        gops.push(add(Ellipsoid(top + v(cr * 0.8, 0.0, -0.45), v(cfg.r_feature(0.25), cfg.r_feature(0.25), 0.5), M3::ID), 0.08));
        gops.push(add(
            Ellipsoid(top + v(-cr * 0.6, cr * 0.5, -0.7), v(cfg.r_feature(0.24), cfg.r_feature(0.24), 0.45), M3::ID),
            0.08,
        ));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}

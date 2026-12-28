//! Dwarf Fighter (#23), Medium, 25 mm base: a stocky axe-and-shield fighter in an aggressive broad stance, left
//! foot forward, a bearded axe raised up and back over the right shoulder ready to strike, a round shield
//! held forward on the left forearm.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, basis, linspace, v};
use crate::kits::garb::Dress;
use crate::kits::monster::arms::Plate;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::prims::{Inter, Plane};
use crate::kits::{bandit, biped, dwarf, garb, outfit, pose, props};
use crate::rng::Rng;
use crate::sdf::Prim;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere, add, bounds, ops_bounds};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const CROWN: f64 = 22.7;
const AXE_UP: V3 = v(0.15, 0.55, 1.0);
const HAFT: f64 = 11.0;
const BELOW: f64 = 3.0;
/// Strokes round the center of each rune: across the forearm, along it.
const RUNES: [[[[f64; 2]; 2]; 3]; 4] = [
    [[[0.0, -0.3], [0.0, 0.3]], [[0.0, 0.3], [0.25, 0.5]], [[0.0, 0.05], [0.25, 0.25]]],
    [[[-0.15, -0.3], [-0.15, 0.3]], [[-0.15, 0.3], [0.15, 0.1]], [[0.15, 0.1], [0.15, -0.3]]],
    [[[-0.1, -0.3], [-0.1, 0.3]], [[-0.1, 0.12], [0.2, 0.0]], [[0.2, 0.0], [-0.1, -0.12]]],
    [[[0.0, -0.3], [0.0, 0.3]], [[0.0, 0.3], [-0.2, 0.1]], [[0.0, 0.3], [0.2, 0.1]]],
];
fn pose(hh: f64) -> (Pose, f64) {
    let s = 1.0;
    let g = hh - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        pelvis: v(0.0, 0.0, 0.0),
        pelvis_rot: v(-3.0, 0.0, -18.0),
        chest_rot: v(8.0, 0.0, -10.0),
        head_rot: v(-4.0, 0.0, 18.0),
        ankle: Sides(v(-2.8, 2.0, za), v(2.4, -2.4, za)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        knee_pole: Sides(v(-0.35, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        hand: Sides(v(-3.2, 1.0, hh + CROWN + 1.0), v(3.6, -3.4, hh + CROWN - 11.0)),
        elbow_pole: Sides(v(-1.0, 0.4, 0.2), v(1.0, 0.1, -0.7)),
        ..dwarf::dwarf()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.0, hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Low forged comb in the sagittal plane over the skull from the brow band to the nape (realism pass:
/// at most 0.75 mm proud, swelling over the crown, with a rounded top edge instead of a notched fin).
fn crest_op(cfg: &Cfg, jt: &Joints) -> Vec<Op> {
    let pp = |q: V3| jt.on_head(q);
    let hs = jt.hs;
    let (phi0, phi1) = (9.0_f64.to_radians(), 171.0_f64.to_radians());
    let ph = linspace(phi0, phi1, 13).collect::<Vec<_>>();
    let hg = |a: f64| (0.75 * ((a - phi0) * PI / (phi1 - phi0)).sin().powf(0.8)).max(0.18);
    let mut outer = Vec::new();
    for a in ph.iter().copied() {
        let (ny, nz) = (-a.cos() / 2.75, a.sin() / 2.5); // outward normal of the skull ellipse in (y, z)
        let nn = ny.hypot(nz);
        outer.push([0.25 - 2.75 * a.cos() + hg(a) * ny / nn, 0.6 + 2.5 * a.sin() + hg(a) * nz / nn]);
    }
    let inner = ph.iter().copied().map(|a| [0.25 - 2.75 * a.cos() * 0.96, 0.6 + 2.5 * a.sin() * 0.96]).collect::<Vec<_>>();
    let poly: Vec<[f64; 2]> = inner.iter().chain(outer.iter().rev()).map(|[y, z]| [y * hs, z * hs]).collect();
    let c = pp(v(0.0, 0.0, 0.0));
    let u = jt.rh * v(0.0, 1.0, 0.0);
    let vv = jt.rh * v(0.0, 0.0, 1.0);
    let t = cfg.pick(0.5, 1.0);
    let mut ops = vec![add(Plate::new(c, u, vv, &poly, t, None, 0.0, None, 0.12), 0.1)];
    let edge = outer.iter().map(|&[y, z]| pp(v(0.0, y, z))).collect::<Vec<_>>();
    // rounded top
    ops.extend(
        edge.windows(2)
            .map(|w| (w[0], w[1]))
            .map(|(a, b)| add(Cone(a, b, cfg.r_feature(t * 0.62), cfg.r_feature(t * 0.62)), 0.06))
            .collect::<Vec<_>>(),
    );
    ops
}

/// Nasal bar hanging from the brow band, clear of the nose tip, with a flared tip.
fn nasal_bar(cfg: &Cfg, f: &mut Field, jt: &Joints) {
    let pp = |q: V3| jt.on_head(q);
    let (hs, rh) = (jt.hs, jt.rh);
    let (a, b) = (pp(v(0.0, -2.62, 0.95)), pp(v(0.0, -2.98, -0.42)));
    let vv = (b - a).unit();
    let side = rh * v(1.0, 0.0, 0.0);
    let mut nrm = vv.cross(side).unit();
    if nrm.dot(rh * v(0.0, -1.0, 0.0)) < 0.0 {
        nrm = -nrm;
    }
    let ll = (b - a).len();
    let mm = M3([side, nrm, vv]);
    f.add(Cuboid(a + (b - a) * 0.5, v(cfg.fdm_min(0.26 * hs, 0.55), cfg.pick(0.3, 0.5), ll / 2.0), 0.1, mm), 0.06);
    f.add(Cuboid(b - vv * 0.1, v(cfg.fdm_min(0.36 * hs, 0.6), cfg.pick(0.32, 0.5), 0.22), 0.12, mm), 0.04);
}

/// Flowing dwarven beard (realism pass): a mass over the cheeks and jaw joining the sideburns, a parted,
/// drooping moustache, and one broad sweep down the chest to z_end (under the belt), laid as a continuous
/// run of overlapping sections that narrows and drifts a little to one side, split into three loose
/// hanks by deeper partings, with unbroken strand grooves from the chin to the belt and a combed texture.
fn long_beard(cfg: &Cfg, f: &mut Field, jt: &Joints, z_end: f64, seed: u64) {
    let pp = |q: V3| jt.on_head(q);
    let (hs, rh, rc) = (jt.hs, jt.rh, jt.rc);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rh);
    let (cc, neck) = (jt.chest, jt.neck);
    let fwd_xy = (rc * v(0.0, -1.0, 0.0)).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let side_c = rc * v(1.0, 0.0, 0.0);
    // over the face: cheeks, jaw, sideburns, the start of the fall under the chin
    f.add(ee(v(0.0, -1.55, -1.95), v(1.75, 0.98, 1.05)), 0.4);
    f.add(ee(v(0.0, -1.75, -2.9), v(1.55, 0.9, 1.2)), 0.45);
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 1.32, -1.05, -1.35), v(0.56, 0.82, 1.08)), 0.35);
        f.add(ee(v(sx * 1.62, -0.2, -0.6), v(0.36, 0.56, 0.86)), 0.3);
    }
    // the long fall: overlapping sections down the chest
    let chin_z = pp(v(0.0, -1.8, -3.6))[2];
    let bo = |z: f64| cc + (neck - cc) * ((z - cc[2]) / (neck[2] - cc[2])).clamp(0.0, 1.2);
    let drift = |u: f64| 0.25 * (PI * u).sin(); // a slight sideways sway
    let width = |u: f64| 1.95 - 0.65 * u.powf(1.2);
    let zs = linspace(chin_z + 0.4, z_end, 14).collect::<Vec<_>>();
    let seg = (zs[0] - zs[zs.len() - 1]).abs() / 13.0;
    let mut secs = Vec::new(); // sample the chest first: placed one by one, each section would sit on the one before
    for (i, z) in zs.iter().copied().enumerate() {
        let u = i as f64 / 13.0;
        let o = bo(z) + side_c * drift(u);
        if let Some(q) = f.surface_point(v(o[0], o[1], z), fwd_xy, 8.0) {
            secs.push(Ellipsoid(q + fwd_xy * (0.35 - 0.15 * u), v(width(u), 1.0 - 0.2 * u, seg * 1.6), rc));
        }
    }
    for e in secs {
        f.add(e, 0.35);
    }
    // moustache: parted, drooping round the mouth into the beard
    for sx in [-1.0, 1.0] {
        let (a0, a1, a2) = (pp(v(sx * 0.08, -2.64, -1.2)), pp(v(sx * 0.78, -2.5, -1.45)), pp(v(sx * 1.05, -2.32, -2.25)));
        f.add(Cone(a0, a1, 0.31 * hs, 0.27 * hs), 0.1);
        f.add(Cone(a1, a2, 0.27 * hs, cfg.r_feature(0.15 * hs)), 0.08);
        if !cfg.fdm {
            for off in [-0.08, 0.1] {
                f.sub(
                    Cone(
                        a0 + (a1 - a0) * 0.2 + rh * v(0.0, -0.22, off) * hs,
                        a2 + rh * v(0.0, -0.15, off) * hs,
                        0.045 * hs,
                        0.045 * hs,
                    ),
                    0.02,
                );
            }
        }
    }
    if cfg.fdm {
        return;
    }
    f.sub(Cone(pp(v(0.0, -2.9, -1.05)), pp(v(0.0, -2.88, -1.35)), 0.05 * hs, 0.05 * hs), 0.02); // parting under the nose
    let mut rng = Rng::new(seed + 11);
    let z_top = pp(v(0.0, -2.0, -1.6))[2];
    let mut line = |f: &mut Field, x0: f64, r: f64| {
        let mut pts = Vec::new();
        for z in linspace(z_top, z_end + 0.1, 26) {
            let u = ((zs[0] - z) / (zs[0] - zs[zs.len() - 1])).clamp(0.0, 1.0);
            let w = if z < zs[0] { width(u) } else { 1.95 };
            let o = bo(z) + side_c * (x0 * w + drift(u) + rng.uniform(-0.03, 0.03));
            if let Some(q) = f.surface_point(v(o[0], o[1], z), fwd_xy, 8.0) {
                pts.push(q);
            }
        }
        for run in pts.chunk_by(|a, b| (*b - *a).len() < 1.2).filter(|r| r.len() > 1) {
            biped::tube_even(f, run, r, 0.03, true);
        }
    };
    for x0 in [-0.33_f64, 0.33] {
        // partings between three hanks
        line(f, x0, 0.1);
    }
    for x0 in linspace(-0.82, 0.82, 15) {
        // strand grooves
        if (x0 - 0.33).abs().min((x0 + 0.33).abs()) > 0.06 {
            line(f, x0, 0.055);
        }
    }
    let beard = |_: &Field, xx: V3| {
        let q = xx - cc;
        ((xx[2] < z_top && xx[2] > z_end - 0.2) && q.dot(side_c).abs() < 2.1) && q.dot(fwd_xy) > 0.5
    };
    outfit::texture(f, beard, 0.04, 0.12, seed + 6, v(1.4, 1.4, 0.35), 0.25);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 23;
    let diam = 25.0;
    let (_, hhh, r_top) = base_dims(diam);
    let h = cfg.vox(0.125);
    let (p, g) = pose(hhh);
    let jt = p.solve();
    let s = jt.s;
    let (hs, _, rc, _) = (jt.hs, jt.rh, jt.rc, jt.rp);
    let pel = jt.pelvis;
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let side_c = rc * v(1.0, 0.0, 0.0);
    let fwd_xy = fwd_c.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(pose::torso(&jt, 0.6, 1.3));
    ops.push(add(Ellipsoid(jt.chest + rc * (v(0.0, -0.9, 0.3) * s), v(3.6, 1.6, 2.8) * s, rc), 1.2));
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.2, false));
        ops.extend(pose::leg(&jt, sx, 1.15));
        let (b, d) = pose::boot_ops(&jt, sx, true, 0.5, g);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, false, 1.15, 0.8, true);
    let _pp = |q: V3| jt.on_head(q);
    let cap = [dwarf::skull_cap(cfg, &jt), crest_op(cfg, &jt)].into_iter().flatten().collect::<Vec<_>>();
    let guards = [-1.0, 1.0].into_iter().map(|sx| dwarf::cheek_guard(cfg, &jt, sx, -1.2)).collect::<Vec<_>>();
    let zt = pel[2] + 1.0 * s;
    let hauberk = Dress {
        c: v(pel[0], pel[1] + 0.05, 0.0),
        rx: 3.5 * s,
        ry: 2.7 * s,
        z_top: zt,
        z_bot: jt.knee[1.0][2] + 0.6,
        flare: 0.2,
        folds: (0.12, 12.0),
        hem_amp: 0.12,
        bead: cfg.pick(0.3, 0.55),
        back_bulge: 0.0,
    };
    let (rh, lh) = (jt.hand[-1.0], jt.hand[1.0]);
    let up = AXE_UP.unit();
    let (fb_r, fd_r) = pose::fist(cfg, rh, up, v(-0.75, 0.0, -0.3), s * 1.05);
    let sh_n = v(0.4, -1.0, 0.05).unit();
    let (fb_l, fd_l) = pose::fist(cfg, lh, v(0.05, 0.1, 1.0), sh_n.cross(v(0.0, 0.0, 1.0)).unit() * -1.0, s * 1.05);
    let (mut lo, mut hi) = {
        let (lo, hi) = bounds([
            ops_bounds(&ops),
            ops_bounds(&hb),
            ops_bounds(&hd),
            ops_bounds(&cap),
            ops_bounds(&guards),
            hauberk.bbox(),
            ops_bounds(&fb_r),
            ops_bounds(&fb_l),
        ]);
        {
            let (lo, hi) = (lo - V3::splat(1.4), hi + V3::splat(1.4));
            (lo.min(v(-r_top, -r_top, f64::MAX)), hi.max(v(r_top, r_top, f64::MIN)))
        }
    };
    lo[2] = lo[2].max(hhh - 1.0);
    hi[2] = hi[2].max((rh + up * (HAFT - BELOW))[2] + 4.5);
    let mut f = Field::new(lo, hi, h);
    f.apply_each(&ops);
    f.apply_each(&det);
    for sx in [-1.0, 1.0] {
        dwarf::heavy_boot(cfg, &mut f, &jt, sx, g);
        dwarf::greaves(cfg, &mut f, &jt, sx);
    }
    let (pitch, amp) = (cfg.pick(0.82, 1.3), cfg.pick(0.075, 0.11));
    // mail sleeves, chest and hauberk skirt
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        for (a, b, least) in [(sh, el, 0.5), (el, wr, 0.05)] {
            let ax = (b - a).unit();
            let sleeve = |p: V3| {
                let along = (p - a).dot(ax);
                let tt = along / (b - a).len();
                (tt > least && tt < 1.1) && (p - a - ax * along).len() < 1.8 * s
            };
            garb::mail(&mut f, sleeve, a, ax, if sx < 0.0 { -up_c } else { up_c }, pitch, amp);
        }
    }
    let zb_mail = hauberk.z_bot;
    f.add(hauberk, 0.3);
    garb::mail(
        &mut f,
        |xx: V3| (xx[2] < zt - 0.2 && xx[2] > zb_mail - 0.6) && (xx[0] - pel[0]).hypot(xx[1] - pel[1]) < 6.5,
        v(pel[0], pel[1], 0.0),
        v(0.0, 0.0, 1.0),
        v(0.0, 1.0, 0.0),
        pitch,
        amp,
    );
    let (cc, neck) = (jt.chest, jt.neck);
    let z_belt = dwarf::belt_top(&jt, cfg.fdm_min(1.15, 1.5));
    let shirt_region = |p: V3| {
        let sd = (p - cc).dot(side_c);
        (zt - 0.2 - p[2]).max(p[2] - (neck[2] - 0.3)).max(sd.abs() - 4.0 * s)
    };
    let shirt_taper = |p: V3| {
        let sd = (p - cc).dot(side_c);
        ((4.0 * s - sd.abs()) / 0.9).clamp(0.0, 1.0)
    };
    outfit::feathered_panel(
        &mut f,
        |p: V3| cfg.pick(0.35, 0.6) * shirt_taper(p),
        shirt_region,
        cc - V3::splat(8.0),
        cc + V3::splat(8.0),
        0.1,
    );
    let chest_zone = |xx: V3| {
        let q = xx - cc;
        (xx[2] > zt + 0.1 && xx[2] < neck[2] - 0.5) && q.dot(side_c).abs() < 3.9 * s
    };
    garb::mail(&mut f, chest_zone, cc, up_c, fwd_c, pitch * 0.9, amp);
    garb::cloth_noise(&mut f, seed, 0.03, 1.3, &[(jt.head, 3.8 * hs), (rh, 2.0), (lh, 2.0)]);
    // pauldrons (domes x1.1)
    for sx in [-1.0, 1.0] {
        let (sh, el) = (jt.sh[sx], jt.elbow[sx]);
        let ax = (el - sh).unit();
        let out = (rc * v(sx * 1.0, 0.0, 0.45)).unit();
        let dc = sh + out * 0.35 * s + up_c * 0.3;
        f.add(Ellipsoid(dc, v(2.0, 2.05, 1.3) * s * 1.1, basis(out, fwd_c)), 0.12);
        f.add(Ring(dc + out * 0.6 * s, out.unit(), 1.92 * s * 1.1, cfg.r_feature(0.24)), 0.06);
        for kk in 0..3 {
            let c0 = sh + ax * (1.05 + 0.68 * kk as f64) * s + out * 0.15;
            let rr = (1.62 - 0.1 * kk as f64) * s * 1.1;
            let half = || Plane(c0, (-(out - ax * out.dot(ax)).unit()).unit()); // keep only the outer half of the arm
            f.add(Inter(Cone(c0 - ax * 0.32, c0 + ax * 0.36, rr + 0.08, rr + 0.02), half(), 0.0), 0.12);
            f.add(Inter(Ring(c0 + ax * 0.33, ax.unit(), rr - 0.03, cfg.r_feature(0.12)), half(), 0.0), 0.12);
            if kk == 0 {
                if let Some(q) = f.surface_point(c0, out, 3.0) {
                    f.add(Sphere(q, cfg.r_feature(0.2)), 0.03);
                }
            }
        }
    }
    // rune-etched bracers
    let rbr = 1.12 * s;
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let axf = (wr - el).unit();
        let (a0, a1) = (el + (wr - el) * 0.3, el + (wr - el) * 0.85);
        f.add(Cone(a0, a1, rbr, rbr * 0.93), 0.05);
        for q in [a0, a1] {
            f.add(Ring(q, axf.unit(), rbr * 0.97, cfg.r_feature(0.15)), 0.03);
        }
    }
    // head, face, helm
    f.apply_each(&hb);
    f.apply_each(&hd);
    dwarf::face_features(cfg, &mut f, &jt);
    f.apply_each(&cap);
    f.apply_each(&guards);
    nasal_bar(cfg, &mut f, &jt);
    // long beard down the chest, its end tucked under the belt
    long_beard(cfg, &mut f, &jt, z_belt - 0.6, seed);
    dwarf::wide_belt(cfg, &mut f, &jt);
    let zb = z_belt - cfg.fdm_min(1.15, 1.5) - 0.3;
    let o = cc + (neck - cc) * 0.0;
    let q = f.surface_point(v(o[0], o[1], zb), fwd_xy, 8.0);
    if let Some(q) = q {
        // the forked end of the beard showing below the belt: two tapering hanks
        for sx in [-1.0, 1.0] {
            let aa = q + fwd_xy * 0.1 + side_c * sx * 0.3 + v(0.0, 0.0, 0.5);
            let bb = aa + side_c * sx * 0.25 + v(0.0, 0.0, -1.6) + fwd_xy * 0.2;
            f.add(Cone(aa, bb, 0.55, cfg.r_feature(0.16)), 0.15);
        }
    }
    // bearded axe, raised up and back over the right shoulder
    let bot = rh - up * BELOW;
    let top = bot + up * HAFT;
    f.add(Cone(bot, top, cfg.r_haft(0.5), cfg.r_haft(0.5)), 0.05);
    pose::grip_wrap(&mut f, rh + up * 0.3, up, 2.4, cfg.r_haft(0.5), 6.0, s);
    f.add(Sphere(bot, 0.55), 0.05);
    f.add(Cone(top - up * 1.8, top - up * 0.1, 0.62, 0.55), 0.05); // tapered socket
    f.add(Cone(top - up * 0.15, top + up * 0.05, 0.42, 0.42), 0.05); // haft end, peened over the socket
    for [dz, rr] in [[0.3, 0.6], [1.6, 0.66]] {
        f.add(Ring(top - up * dz, up.unit(), rr, cfg.r_feature(0.14)), 0.04);
    }
    let bd = -up.cross(v(0.0, -1.0, 0.0)).unit(); // blade points away from the head
    let bd = (bd - up * bd.dot(up)).unit();
    let poly = vec![
        [0.6, 0.7],
        [2.0, 0.95],
        [3.4, 1.5],
        [3.75, 0.6],
        [3.85, -0.4],
        [3.65, -1.4],
        [3.1, -2.4],
        [2.3, -3.0],
        [1.6, -2.2],
        [1.0, -1.0],
        [0.6, -0.6],
    ];
    let mask: Vec<bool> = (0..poly.len()).map(|i| (2..=8).contains(&i)).collect();
    let tb = cfg.pick(0.8, 1.2);
    let bc = top - up * 0.9;
    let nb = bd.unit().cross(up);
    let blade = Plate::new(bc, bd, up, &poly, tb, Some(cfg.pick(0.25, 1.0)), 0.55, Some(&mask), 0.05);
    f.add(blade, 0.05);
    for [aa, bb] in [[1.15, 0.2], [1.15, -0.5]] {
        for sg in [-1.0, 1.0] {
            f.add(Sphere(bc + bd * aa + up * bb + nb * sg * tb / 2.0, cfg.r_feature(0.2)), 0.03);
        }
    }
    f.add(Cone(top - up * 0.6 - bd * 0.3, top - up * 0.6 - bd * 1.6, 0.5, cfg.r_feature(0.12)), 0.05); // back spike
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    // round shield on the left forearm
    let (el, wr) = (jt.elbow[1.0], jt.wrist[1.0]);
    let fa = el + (wr - el) * 0.6;
    let sc_c = fa + sh_n * (rbr + cfg.pick(0.85, 1.2) / 2.0 - 0.1);
    props::shield(cfg, &mut f, sc_c, sh_n, v(0.0, 0.0, 1.0), seed + 5);
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    // runes on the outer face of each bracer (last, so nothing covers them)
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let axf = (wr - el).unit();
        let out = (side_c * sx - axf * (side_c * sx).dot(axf)).unit();
        let tang = axf.cross(out);
        for (i, rune) in RUNES.iter().enumerate() {
            let cpt = el + (wr - el) * 0.3 + axf * (0.4 + 0.8 * i as f64);
            for stroke in rune {
                let mut pts = Vec::new();
                for [w, hh] in *stroke {
                    let ang = w / rbr;
                    let d = out * ang.cos() + tang * ang.sin();
                    if let Some(q) = f.surface_point(cpt + axf * hh, d, 3.0) {
                        pts.push(q);
                    }
                }
                if pts.len() == 2 {
                    outfit::groove_line(&mut f, &pts, 0.06, 0.03, 0.03, 1.6);
                }
            }
        }
    }
    f.floor(hhh - 0.6);
    let m_body = f.to_solid()?;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", jt.crown[2] - hhh)])
}

//! Bakeneko, Small, 25 mm base: the monster cat of Japanese folklore, a house cat grown old and large that gains
//! uncanny powers: it walks on its hind legs, licks the lamp oil, and dances at night with a tenugui towel tied on its
//! head. It dances on its hind legs on the tatami beside a toppled andon lamp, a cloth tied over its head, one paw
//! raised beckoning and the other swinging a fan, its tail curling up, a ghostly will-o'-the-wisp flame floating by.
use crate::bases::{base_dims, Style};
use crate::geom::{interp, linspace, rot, v, M3, V3};
use crate::kits::common::on_base;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const SEED: u64 = 10505;

fn cyl(c: (f64, f64), r: f64, z0: f64, z1: f64) -> impl Prim {
    Func(
        move |p: V3| (((p[0] - c.0).powi(2) + (p[1] - c.1).powi(2)).sqrt() - r).max((p[2] - z1).max(z0 - p[2])),
        v(c.0 - r - 0.1, c.1 - r - 0.1, z0 - 0.1),
        v(c.0 + r + 0.1, c.1 + r + 0.1, z1 + 0.1),
    )
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 14.0), cfg.vox(0.058));
    let g = h + 0.2;
    // round tatami floor with seams
    f.add(cyl((0.0, 0.0), r_top - 1.2, g - 0.7, g + 0.5), 0.1);
    for x in [-3.5, 3.5] {
        f.sub(Cuboid(v(x, 0.0, g + 0.5), v(0.25, 11.0, 0.2), 0.05, M3::ID), 0.03);
    }
    let t = g + 0.5;
    // the cat dancing on its hind legs
    let c = [-0.5, 0.0];
    for (sx, dy, lift) in [(-1.0, -0.6, 0.0), (1.0, 0.6, 0.8)] {
        // hind legs, one lifted mid-step
        let ft = v(c[0] + sx * 0.9, c[1] + dy, t + lift);
        let kn = v(c[0] + sx * 1.1, c[1] + dy - 0.8, t + 2.0 + lift * 0.5);
        let hp = v(c[0] + sx * 0.7, c[1] + 0.3, t + 3.6);
        f.add(Tube::new(&[hp, kn, ft + v(0.0, 0.4, 0.4)], &[0.9, 0.6, 0.42], false), 0.25);
        f.add(Ellipsoid(ft + v(0.0, -0.4, 0.25), v(0.45, 0.9, 0.3), M3::ID), 0.1); // long hind paw
    }
    f.add(Ellipsoid(v(c[0], c[1] + 0.3, t + 3.8), v(1.4, 1.2, 1.05), M3::ID), 0.4); // haunches
    let tc = v(c[0], c[1] + 0.1, t + 5.6);
    f.add(Ellipsoid(tc, v(1.3, 1.1, 1.9), M3::ID), 0.5); // long furry body
    let bl = tc + v(0.0, -0.55, -0.55);
    f.add(Ellipsoid(bl, v(1.05, 0.75, 1.15), M3::ID), 0.45); // chubby round belly
    // beckoning paw raised high beside the head (maneki pose), clear of the face
    let sh_r = tc + v(-1.0, -0.2, 1.2);
    let el_r = sh_r + v(-1.2, -0.3, 0.4);
    let hd_r = el_r + v(-0.35, -0.2, 1.65);
    f.add(Tube::new(&[sh_r, el_r, hd_r], &[0.55, 0.42, 0.4], false), 0.15);
    // fan arm swung out to its left side
    let sh_l = tc + v(1.0, -0.2, 1.2);
    let el_l = sh_l + v(1.2, -0.4, -0.7);
    let hd_l = el_l + v(0.9, -0.5, 0.3);
    f.add(Tube::new(&[sh_l, el_l, hd_l], &[0.55, 0.42, 0.4], false), 0.15);
    f.add(Sphere(hd_l, 0.45), 0.1);
    // long curling tail
    let tb = v(c[0], c[1] + 1.1, t + 3.6);
    let tl = spline(&[tb, tb + v(0.6, 1.8, 0.4), tb + v(1.8, 2.4, 2.6), tb + v(1.2, 1.8, 4.4), tb + v(0.2, 1.4, 4.6)], 3);
    f.add(Tube::new(&tl, &linspace(0.58, 0.45, tl.len()).collect::<Vec<_>>(), false), 0.15);
    // round head
    let hc = tc + v(0.0, -0.2, 2.8);
    f.add(Tube::new(&[tc + v(0.0, 0.0, 1.5), hc + v(0.0, 0.1, -0.7)], &[0.7, 0.62], false), 0.3);
    f.add(Ellipsoid(hc, v(1.35, 1.2, 1.15), M3::ID), 0.3);
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(hc + v(sx * 0.75, -0.55, -0.45), v(0.6, 0.5, 0.45), M3::ID), 0.3); // plump cheeks
    }
    // fur and calico patches on the cat (before the face, towel and props are added)
    let (n3, nc, np) = (Noise3::new(0.5, SEED + 3), Noise3::new(0.35, SEED + 4), Noise3::new(1.5, SEED + 5));
    f.map(|p, d| {
        if d.abs() >= 0.3 || p[2] <= t + 0.3 || (p[0] - c[0]).hypot(p[1] - c[1]) >= 4.6 {
            return d;
        }
        let ph = (p[1] - c[1]).atan2(p[0] - c[0]) * 5.5 + 0.45 * n3.at(p);
        let mut strand = cfg.pick(0.075, 0.09) * ((ph - ph.floor() - 0.5).abs() * 2.0 - 0.5); // combed strands, broken into clumps
        strand *= (0.6 + nc.at(p)).clamp(0.2, 1.0);
        let belly = ((p[0] - bl[0]) / 1.1).powi(2) + ((p[2] - bl[2]) / 1.3).powi(2) < 1.0 && p[1] < bl[1] - 0.1;
        // calico patches (raised plateaus for painting); the white belly stays clear
        let patch = if belly { 0.0 } else { ((np.at(p) - 0.2) / 0.1).clamp(0.0, 1.0) };
        if (p - (hc + v(0.0, -0.9, -0.2))).zip(v(1.0, 0.6, 0.8), |a, b| a / b).len() < 1.0 {
            strand *= 0.3; // the face
        }
        d + strand - 0.15 * patch
    });
    // beckoning paw with toe beans facing out, tip curled forward
    f.add(Sphere(hd_r, 0.48), 0.1);
    f.add(Ellipsoid(hd_r + v(0.0, -0.25, 0.4), v(0.38, 0.28, 0.3), M3::ID), 0.06); // curled paw tip
    for (dx, dz) in [(-0.22, 0.32), (0.0, 0.42), (0.22, 0.32), (0.0, -0.05)] {
        f.add(Sphere(hd_r + v(dx, -0.46, dz), if dz > 0.0 { cfg.r_feature(0.13) } else { cfg.r_feature(0.18) }), 0.03); // toe beans and pad
    }
    // face
    for sx in [-1.0, 1.0] {
        f.add(Cone(hc + v(sx * 0.75, 0.1, 0.65), hc + v(sx * 1.05, 0.1, 1.8), 0.5, cfg.r_feature(0.2)), 0.08); // pointed ears
        let e = hc + v(sx * 0.5, -1.0, 0.15);
        f.add(Sphere(e, 0.3), 0.03); // big round eyes
        f.sub(Cuboid(e + v(0.0, -0.27, 0.0), v(if cfg.r_feature(0.06) == 0.06 { 0.06 } else { 0.12 }, 0.1, 0.22), 0.02, M3::ID), 0.01); // slit pupils
    }
    f.add(Ellipsoid(hc + v(0.0, -1.05, -0.4), v(0.55, 0.35, 0.35), M3::ID), 0.15); // muzzle
    f.add(Sphere(hc + v(0.0, -1.35, -0.2), if cfg.r_feature(0.15) == 0.15 { 0.15 } else { 0.18 }), 0.02); // nose
    f.sub(
        Tube::new(
            &[hc + v(-0.3, -1.3, -0.6), hc + v(0.0, -1.38, -0.5), hc + v(0.3, -1.3, -0.6)],
            &[if cfg.r_feature(0.08) == 0.08 { 0.08 } else { 0.12 }; 3],
            false,
        ),
        0.01,
    ); // little grin
    // whiskers: fine lines incised across the plump cheeks (raised bars this size hid the face)
    let wr = cfg.pick(0.075, 0.1);
    for sx in [-1.0, 1.0] {
        for k in 0..3 {
            let mut q = Vec::new();
            for xx in linspace(0.45, 1.25, 5) {
                let o = hc + v(sx * xx, 0.0, -0.3 - 0.13 * k as f64 + 0.12 * (xx - 0.45) * (1.0 - k as f64));
                if let Some(sp) = f.surface_point(o, v(0.0, -1.0, 0.0), 1.8) {
                    q.push(sp + v(0.0, 0.03, 0.0));
                }
            }
            if q.len() >= 3 {
                f.sub(Tube::new(&q, &vec![wr; q.len()], false), 0.02);
            }
        }
    }
    // tenugui towel tied over the head, ears poking through, knot under the chin, raised polka dots
    let tw = hc + v(0.0, 0.15, 0.15);
    let ta = v(1.5, 1.35, 1.3);
    f.add(
        Func(
            |p: V3| {
                (((p[0] - tw[0]).powi(2) / ta[0].powi(2) + (p[1] - tw[1]).powi(2) / ta[1].powi(2) + (p[2] - tw[2]).powi(2) / ta[2].powi(2))
                    .sqrt()
                    - 1.0)
                    .max(hc[2] + 0.4 - p[2])
            },
            hc - V3::splat(1.8),
            hc + V3::splat(1.8),
        ),
        0.08,
    ); // towel cap
    let mut side = Vec::new();
    for sx in [-1.0, 1.0] {
        let s = [hc + v(sx * 1.25, -0.2, 0.4), hc + v(sx * 0.9, -0.85, -0.85), hc + v(sx * 0.2, -1.05, -1.25)];
        f.add(Tube::new(&s, &[0.3, 0.3, 0.3], false), 0.1); // towel sides down the cheeks
        side.push(s);
    }
    let kt = hc + v(0.0, -1.0, -1.35);
    f.add(Sphere(kt, 0.35), 0.05); // knot under the chin
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(kt + v(sx * 0.55, -0.15, -0.25), v(0.5, 0.2, 0.3), rot(0.0, sx * 30.0, 0.0)), 0.05); // knot ends
    }
    let dr = cfg.pick(0.19, 0.24);
    let ears = [-1.0, 1.0].into_iter().map(|sx| hc + v(sx * 0.85, 0.1, 1.0)).collect::<Vec<_>>();
    for (thc, nph, ph0) in [(0.0f64, 1, 0.0), (0.55, 6, 0.3), (1.0, 9, 0.0), (1.33, 11, 0.15)] {
        for j in 0..nph {
            let phi = ph0 + 2.0 * PI * j as f64 / nph as f64;
            let u = v(thc.sin() * phi.cos(), thc.sin() * phi.sin(), thc.cos());
            let q = tw + ta.zip(u, |a, b| a * b);
            if q[2] < hc[2] + 0.55 || ears.iter().map(|&ee| (q - ee).len()).fold(f64::INFINITY, f64::min) < 0.6 {
                continue;
            }
            let nrm = u.zip(ta, |a, b| a / b).unit();
            f.add(Sphere(q - nrm * 0.07, dr), 0.03); // raised polka dot
        }
    }
    for &s in &side {
        for q in [s[0] * 0.4 + s[1] * 0.6, s[1] * 0.6 + s[2] * 0.4] {
            let out = v(q[0] - hc[0], q[1] - hc[1] - 0.3, 0.0).unit();
            f.add(Sphere(q + out * 0.22, dr), 0.03);
        }
    }
    // open folding fan: pleated paper on ribs, a painted sun and waves in relief on its face
    let uu = v(0.6, -0.1, 0.8).unit(); // fan centre line, tilted out to the side
    let w = (v(0.0, -1.0, 0.0) - uu * v(0.0, -1.0, 0.0).dot(uu)).unit(); // face normal (towards the viewer)
    let vv = w.cross(uu);
    let fp = hd_l + v(0.05, -0.25, 0.1);
    let (fr, fa) = (2.1, 0.9);
    let pt: f64 = 0.3; // half thickness of the paper
    let ribs = linspace(-fa, fa, 11).collect::<Vec<f64>>();
    let sun = (1.4, -0.38f64);
    let waves = [(1.3, 0.38f64), (1.62, 0.2), (1.62, 0.56)];
    let fan = |p: V3| {
        let (dx, dy, dz) = (p[0] - fp[0], p[1] - fp[1], p[2] - fp[2]);
        let a = dx * uu[0] + dy * uu[1] + dz * uu[2];
        let b = dx * vv[0] + dy * vv[1] + dz * vv[2];
        let cc = dx * w[0] + dy * w[1] + dz * w[2];
        let rr = (a * a + b * b).sqrt() + 1e-6;
        let tt = b.atan2(a);
        let x = tt / 0.2;
        let off = 0.035 * ((x - x.floor() - 0.5).abs() * 4.0 - 1.0) * ((rr - 0.8) / 0.4).clamp(0.0, 1.0); // accordion pleats
        let sect = (rr - fr).max(rr * (tt.abs() - fa));
        let paper = ((cc - off).abs() - pt).max(sect);
        // ribs on the back, guard sticks full depth
        let dr_ = ribs.iter().map(|a| (tt - a).abs()).fold(f64::INFINITY, f64::min) * rr;
        let rib = (dr_ - 0.1).max(rr - (fr - 0.08)).max((-(cc - off) - pt - 0.1).max(cc - off));
        let guard = ((tt - fa).abs().min((tt + fa).abs()) * rr - 0.12).max(rr - fr).max(cc.abs() - pt - 0.1);
        // painted relief on the face: sun disc, wave arcs, a border line along the top edge
        let p1 = [rr * tt.cos(), rr * tt.sin()];
        let sd = (p1[0] - sun.0 * sun.1.cos()).hypot(p1[1] - sun.0 * sun.1.sin()) - 0.34;
        let mut wv = 9.0f64;
        for &(wr, wt) in &waves {
            let (q0, q1) = (wr * wt.cos(), wr * wt.sin());
            let dd = (p1[0] - q0).hypot(p1[1] - q1);
            wv = wv.min(((dd - 0.22).abs() - 0.055).max(-((p1[0] - q0) * wt.cos() + (p1[1] - q1) * wt.sin()))); // seigaiha half-rings
        }
        let border = ((rr - (fr - 0.17)).abs() - 0.06).max(rr * (tt.abs() - fa + 0.05));
        let mark = sd.min(wv).min(border);
        let relief = mark.max(sect).max((cc - off - pt - 0.13).max(-(cc - off)));
        paper.min(relief).min(rib.min(guard))
    };
    f.add(Func(fan, fp - V3::splat(fr) - V3::splat(0.5), fp + V3::splat(fr) + V3::splat(0.5)), 0.02);
    f.add(Sphere(fp, cfg.r_feature(0.3)), 0.03); // pivot rivet
    let head_top = hc[2] + 1.9 - h;
    // toppled andon lamp, spilt oil dish
    let al = v(5.5, 3.5, t + 0.8);
    f.add(Cuboid(al, v(0.9, 0.9, 1.6), 0.1, rot(70.0, 0.0, -30.0)), 0.05);
    let od = v(3.6, 2.0, t);
    f.add(
        Func(
            |p: V3| (((p[0] - od[0]).powi(2) + (p[1] - od[1]).powi(2)).sqrt() - 0.9).max((p[2] - od[2] - 0.15).abs() - 0.15),
            od - V3::splat(1.1),
            od + V3::splat(1.1),
        ),
        0.03,
    );
    f.add(Ellipsoid(od + v(0.9, -0.6, 0.12), v(1.2, 0.8, if cfg.r_feature(0.12) == 0.12 { 0.12 } else { 0.2 }), M3::ID), 0.1); // spilt oil
    // onibi: a flickering ghost flame trailing a wispy tail down to the mats
    let ob = v(-5.2, -3.2, t);
    let fl = ob + v(0.3, -0.2, 5.4);
    let fz = Noise3::new(0.4, SEED + 7);
    let flick = |p: V3| 0.06 * fz.at(p);
    f.add(Displace(Ellipsoid(fl, v(0.95, 0.85, 0.85), M3::ID), flick, 0.08), 0.2); // round flame head
    f.add(Displace(Cone(fl, fl + v(-0.1, 0.05, 1.3), 0.92, 0.6), flick, 0.08), 0.3); // teardrop flame body
    let tongues: [(&[V3], &[f64], f64); 3] = [
        (&[fl + v(-0.1, 0.05, 1.2), fl + v(0.25, 0.1, 1.9), fl + v(0.0, 0.1, 2.5), fl + v(-0.45, 0.1, 2.9)], &[0.6, 0.45, 0.34, 0.3], 0.35),
        (&[fl + v(-0.65, 0.05, 0.4), fl + v(-0.95, 0.1, 1.0), fl + v(-0.75, 0.1, 1.5)], &[0.45, 0.36, 0.3], 0.45),
        (&[fl + v(0.65, 0.1, 0.5), fl + v(0.95, 0.15, 1.1), fl + v(0.7, 0.2, 1.65)], &[0.45, 0.36, 0.3], 0.45),
    ];
    for &(pts, rr, kk) in &tongues {
        let qq = spline(pts, 4);
        let rr_ =
            linspace(0.0, 1.0, qq.len()).map(|t| interp(t, &linspace(0.0, 1.0, rr.len()).collect::<Vec<_>>(), rr)).collect::<Vec<_>>();
        f.add(Displace(Tube::new(&qq, &rr_.iter().map(|&rr_0| cfg.r_feature(rr_0)).collect::<Vec<_>>(), false), flick, 0.08), kk); // flickering flame tongues
    }
    for sx in [-1.0, 1.0] {
        f.sub(Ellipsoid(fl + v(sx * 0.32, -0.82, 0.15), v(if !cfg.fdm { 0.14 } else { 0.2 }, 0.15, 0.2), M3::ID), 0.04); // hollow ghost eyes
    }
    f.sub(Ellipsoid(fl + v(0.0, -0.85, -0.3), v(0.22, 0.15, if !cfg.fdm { 0.13 } else { 0.18 }), M3::ID), 0.04); // wailing mouth
    let ww = spline(
        &[
            fl + v(0.1, 0.3, -0.5),
            fl + v(0.7, 0.7, -1.4),
            fl + v(0.3, 0.9, -2.5),
            fl + v(-0.6, 0.6, -3.3),
            fl + v(-0.5, 0.0, -4.3),
            ob + v(0.2, -0.1, 0.25),
        ],
        4,
    );
    f.add(Tube::new(&ww, &linspace(0.75, cfg.r_haft(0.45), ww.len()).collect::<Vec<_>>(), false), 0.25); // wispy tail, swirling as it fades
    let wi = ww[ww.len() / 3];
    let w2 = spline(&[wi, wi + v(-0.7, 0.1, 0.1), wi + v(-1.0, 0.0, 0.7), wi + v(-0.6, -0.1, 0.9)], 3);
    f.add(Tube::new(&w2, &linspace(0.42, cfg.r_feature(0.3), w2.len()).collect::<Vec<_>>(), false), 0.15); // a wisp curling off the tail
    if cfg.fdm {
        f.map(|_, d| d - 0.2);
    }
    Ok(Built { info: vec![("head_top", head_top)], ..on_base(cfg, f, DIAM, Style::Flagstone, SEED)?.into() })
}

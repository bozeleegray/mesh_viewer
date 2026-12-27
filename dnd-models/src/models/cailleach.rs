//! Cailleach, Medium, 25 mm base: the divine hag of winter in Scottish and Irish (and Manx) folklore, the
//! Cailleach Bheur or Cailleach Bhéarra, a giant old woman with a blue-grey face, one eye in the middle of her
//! forehead, rust-red teeth and hair white as frost. She rules from Samhain to Bealltainn; with her staff (the
//! slachdan) she strikes the ground and freezes it, and the hills of Scotland and Ireland are the stones that fell
//! from her apron as she strode over the land. Here she stands on a frozen hilltop in a plaid shawl drawn over her
//! head, the slachdan driven into the ground with frost spreading from its foot, and the lap of her apron held up
//! in her other hand, heavy with boulders.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::on_base;
use crate::kits::garb::{Dress, Gown};
use crate::kits::pose::{arm, fist, head, torso, Pose, Sides};
use crate::kits::undead::{even, spline, taper};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Displace, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

/// A rounded boulder with a weathered surface.
fn stone(f: &mut Field, c: V3, r: f64, nz: &Noise3, k: f64, flat: f64) {
    f.add(Displace(Ellipsoid(c, v(r, r * 0.88, r * flat), M3::ID), move |p: V3| 0.12 * r * nz.at(p * 1.6), 0.2 * r), k);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1170;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(fp(0.095, 0.1));
    let zs = |z: f64| h + z;
    let g = h + 0.15;
    let mut rng = Rng::new(SEED);
    let nz = Noise3::new(0.7, SEED);
    let pose = Pose {
        scale: 0.95,
        pelvis: v(0.0, 0.6, zs(13.4)),
        pelvis_rot: v(6.0, 0.0, 0.0),
        chest_rot: v(20.0, 0.0, 0.0),
        head_rot: v(-8.0, 0.0, 4.0),
        span_mul: 0.9,
        head_scale: 1.12,
        ankle: Sides(v(-1.6, 0.8, zs(1.4)), v(1.6, 0.4, zs(1.4))),
        hand: Sides(v(-5.3, -3.0, zs(15.6)), v(1.7, -4.2, zs(12.4))),
        elbow_pole: Sides(v(-1.0, 0.4, -0.6), v(1.0, 0.5, -0.5)),
        ..Pose::default()
    };
    let js = Pose::solve(&pose);
    let (s, rc) = (js.s, js.rc);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(29.5)), h1);
    let mut ops = torso(&js, 0.0, 0.88);
    // bowed back
    ops.push(add(Ellipsoid(js.chest + rc * v(0.0, 1.3, 1.5) * s, v(3.0, 1.8, 2.4) * s, rc), 1.1));
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, 1.05, false));
    }
    // her own face below, not the kit's
    let (hb, _) = head(cfg, &js, false, false, 0.85, false);
    let ps = |q: V3| js.on_head(q);
    ops.extend(hb);
    f.apply_ops(&ops);
    let (rhs, hs) = (js.rh, js.hs);
    let (up_h, fwd_h) = (rhs * UP, rhs * v(0.0, -1.0, 0.0));

    // face: one eye in the brow, a hooked nose, sunken cheeks, a jutting chin, two long red teeth
    // heavy brow
    f.add(Ellipsoid(ps(v(0.0, -1.95, 0.75)), v(1.05, 0.5, 0.55) * hs, rhs), 0.3);
    // the socket
    f.sub(Sphere(ps(v(0.0, -2.25, 0.2)), 0.62 * hs), 0.15);
    // the great eye
    f.add(Sphere(ps(v(0.0, -1.95, 0.15)), 0.5 * hs), 0.04);
    // its heavy upper lid
    f.add(Ellipsoid(ps(v(0.0, -2.1, 0.5)), v(0.66, 0.34, 0.2) * hs, rhs), 0.08);
    // lower lid
    f.add(Ellipsoid(ps(v(0.0, -2.15, -0.22)), v(0.55, 0.22, 0.12) * hs, rhs), 0.06);
    let nose = spline(&[ps(v(0.0, -2.3, -0.2)), ps(v(0.0, -2.95, -0.75)), ps(v(0.0, -3.0, -1.2)), ps(v(0.0, -2.7, -1.35))], 3);
    // long hooked nose
    f.add(taper(&nose, 0.34 * hs, rf(0.22)), 0.15);
    for sx in [-1.0, 1.0] {
        // sunken cheeks
        f.sub(Sphere(ps(v(sx * 1.25, -1.75, -0.95)), 0.48 * hs), 0.18);
        // cheekbones
        f.add(Ellipsoid(ps(v(sx * 0.95, -1.8, -0.3)), v(0.45, 0.4, 0.32) * hs, rhs), 0.12);
        // crow's feet / wrinkle pads
        f.add(Sphere(ps(v(sx * 0.62, -2.3, -0.55)), 0.18 * hs), 0.08);
    }
    // thin upper lip
    f.add(Ellipsoid(ps(v(0.0, -2.1, -1.65)), v(0.7, 0.24, 0.16) * hs, rhs), 0.08);
    // mouth line
    f.sub(even(&[ps(v(-0.7, -2.3, -1.85)), ps(v(0.0, -2.36, -1.92)), ps(v(0.7, -2.3, -1.85))], 0.1 * hs), 0.04);
    // jutting chin
    f.add(Sphere(ps(v(0.0, -2.05, -2.45)), 0.62 * hs), 0.25);
    // two long teeth standing up from the lower jaw over the lip
    for sx in [-1.0, 1.0] {
        let b = ps(v(sx * 0.36, -2.3, -2.0));
        f.add(Cone(b, b + up_h * 0.8 * hs + fwd_h * 0.12, fp(0.17, 0.28) * hs, rf(0.1)), 0.03);
    }

    // plaid shawl over the head and shoulders
    // hood, set back off the face
    f.add(Displace(Ellipsoid(ps(v(0.0, 0.85, 0.3)), v(2.3, 2.6, 2.35) * hs, rhs), |p: V3| 0.06 * nz.at(p * 2.0), 0.08), 0.3);
    for sx in [-1.0, 1.0] {
        // sides framing the face
        f.add(Ellipsoid(ps(v(sx * 1.85, -0.6, -0.6)), v(0.5, 1.5, 1.9) * hs, rhs), 0.4);
    }
    // soft folds drawn back from the face edge over the crown
    for a in [-55.0_f64, -25.0, 0.0, 25.0, 55.0] {
        let (ca, sa) = (a.to_radians().cos(), a.to_radians().sin());
        let fold = [
            ps(v(sa * 2.1, -0.9 + 0.1 * sa.abs(), ca * 2.0 - 0.2)),
            ps(v(sa * 2.25, 0.6, ca * 2.25)),
            ps(v(sa * 2.0, 2.4, ca * 1.6 - 0.4)),
        ];
        f.add(Tube::new(&fold, &[fp(0.22, 0.3), fp(0.26, 0.34), fp(0.2, 0.3)], false), 0.18);
    }
    // rolled edge round the face
    f.add(Ring(ps(v(0.0, -0.75, -0.1)), fwd_h.unit(), 2.15 * hs, fp(0.22, 0.32)), 0.1);
    let (chest, up_c) = (js.chest, rc * UP);
    f.add(Displace(Ellipsoid(chest + up_c * 1.6, v(4.2, 2.8, 1.8) * s, rc), |p: V3| 0.08 * nz.at(p), 0.1), 0.6);
    for sx in [-1.0, 1.0] {
        let (sh, el) = (js.sh[sx], js.elbow[sx]);
        // the shawl over the upper arm
        f.add(Cone(sh, sh + (el - sh) * 0.8, 1.35 * s, 1.1 * s), 0.3);
    }
    let mut fringe = Vec::new();
    // the shawl falls in a long point down the back, shorter at the sides and front
    for j in 0..16 {
        let a = TAU * j as f64 / 16.0;
        let d = rc * v(a.cos(), a.sin(), 0.0);
        // 1 at the back
        let back = 0.0_f64.max(a.sin());
        let top = js.neck + d * 1.3 * s;
        let bot = chest + d * 3.2 * s - up_c * (1.2 + 3.2 * back.powf(1.5) + rng.uniform(0.0, 0.5));
        f.add(Displace(Cone(top, bot, 0.75, 0.55), |p: V3| 0.07 * nz.at(p), 0.1), 0.5);
        fringe.push(bot);
    }
    // knotted fringe along the hem
    for q in fringe.iter().copied() {
        for t in [-0.25, 0.25] {
            let side = up_c.cross(q - chest).unit() * t;
            f.add(Cone(q + side - up_c * 0.2, q + side - up_c * 1.05, rf(fp(0.16, 0.25)), rf(fp(0.12, 0.22))), 0.05);
        }
        f.add(Sphere(q - up_c * 0.25, rf(fp(0.24, 0.3))), 0.05);
    }

    // frost-white hair: stiff, matted locks from under the hood, over the shoulders and breast
    let matt = |p: V3| 0.07 * nz.at(p * 2.6);
    for sx in [-1.0, 1.0] {
        for j in 0..4 {
            let r0 = ps(v(sx * (1.15 + 0.22 * j as f64), -1.3 + 0.35 * j as f64, -0.5 - 0.25 * j as f64));
            let dn = 4.2 + rng.uniform(0.0, 1.6) - 0.5 * j as f64;
            let out = v(sx * 0.35, 0.0, 0.0);
            let qs = spline(
                &[
                    r0,
                    r0 - up_h * 1.4 + fwd_h * 0.5 + out,
                    r0 - up_h * (dn * 0.6) + fwd_h * (0.9 - 0.15 * j as f64) + out * 1.5,
                    r0 - up_h * dn + fwd_h * (0.7 - 0.15 * j as f64) + out * 1.2,
                ],
                2,
            );
            f.add(Displace(taper(&qs, fp(0.42, 0.5), rf(fp(0.26, 0.42))), &matt, 0.08), 0.12);
        }
    }

    // long heavy skirt to the ground
    let c = v(0.0, 0.5, 0.0);
    let gown = Dress {
        c: v(c[0], c[1], g),
        rx: 2.7,
        ry: 2.3,
        z_top: zs(14.0),
        z_bot: g,
        flare: 0.24,
        folds: (0.3, 12.0),
        hem_amp: 0.25,
        bead: fp(0.28, 0.45),
        back_bulge: 0.0,
    };
    f.add(Gown::new(gown, 0.12, SEED, 0.0, (0.0, 0.0)), 0.6);
    // the toes of her brogues just showing at the hem
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(v(sx * 1.5, -5.4, g + 0.4), v(0.75, 1.0, 0.5), M3::ID), 0.2);
    }

    // the apron: gathered up in her left fist into a sling of boulders in front of her
    let hl = js.hand[1.0];
    let sling_c = v(0.4, -3.9, zs(12.8));
    // the full sling
    f.add(Ellipsoid(sling_c, v(2.7, 1.5, 1.7), rot(0.0, -12.0, 0.0)), 0.4);
    // right corner to the waist
    f.add(Cone(v(-1.8, -3.0, zs(14.2)), sling_c + v(-2.0, -0.3, -0.3), 0.55, 0.65), 0.4);
    // bunched in the fist
    f.add(Cone(sling_c + v(1.4, -0.2, 0.2), hl + v(0.0, 0.2, 0.0), 0.9, 0.55), 0.3);
    // tension folds pulled toward the fist
    for t in linspace(-0.6, 0.6, 4) {
        let a0 = sling_c + v(-1.6, -1.3, t * 1.6);
        f.add(even(&[a0, (a0 + hl) / 2.0 + v(0.0, -0.45, -0.1), hl + v(-0.4, -0.5, 0.0)], fp(0.18, 0.3)), 0.15);
    }
    for (dx, dy, dz, r) in
        [(-1.3, -0.1, 1.6, 0.85), (0.1, -0.3, 1.85, 0.95), (1.3, 0.0, 1.5, 0.8), (-0.4, 0.6, 1.4, 0.75), (0.8, 0.7, 1.35, 0.7)]
    {
        // boulders heaped in the sling
        stone(&mut f, sling_c + v(dx, dy, dz), r, &nz, 0.12, 0.75);
    }

    // hands: right fist on the slachdan, left fist on the apron
    let foot = v(-6.6, -5.0, g - 0.5);
    let hr = js.hand[-1.0];
    let ax = (hr - foot).unit();
    let top = hr + ax * 6.0;
    for (side, cs, axis, back) in [(-1.0, hr, ax, v(-1.0, 0.3, 0.0)), (1.0, hl, v(1.0, 0.0, -0.2), v(0.6, 0.2, 1.0))] {
        let (b, d) = fist(cfg, cs, axis, back, 0.95);
        f.apply_each(&b);
        f.apply_each(&d);
        f.add(Cone(js.wrist[side], cs, 0.55, 0.55), 0.2);
    }

    // the slachdan: a knotted blackthorn staff with a burl at its head
    let sp =
        spline(&[foot, foot + (top - foot) * 0.35 + v(0.25, 0.0, 0.0), foot + (top - foot) * 0.7 + v(-0.2, 0.15, 0.0), top], 4);
    f.add(taper(&sp, cfg.r_haft(0.5), cfg.r_haft(0.42)), 0.06);
    // knots and thorn stubs
    for t in [0.18, 0.46, 0.83] {
        let q = foot + (top - foot) * t;
        f.add(Sphere(q, fp(0.62, 0.7)), 0.12);
        let sd = ax.cross(v(0.3 * t, 1.0, 0.2)).unit();
        f.add(Cone(q, q + sd * 0.85 + ax * 0.3, fp(0.3, 0.5), rf(0.18)), 0.05);
    }
    // burl
    f.add(Displace(Ellipsoid(top + ax * 0.6, v(1.0, 0.95, 1.2), M3::ID), |p: V3| 0.12 * nz.at(p * 3.0), 0.15), 0.2);

    // frost spreading from the staff's foot: a star of ridges on the ground and leaning ice crystals
    let fc = v(foot[0], foot[1], g);
    // cracked, heaved earth round the foot
    f.add(Ellipsoid(fc + v(0.0, 0.0, 0.1), v(1.6, 1.6, 0.6), M3::ID), 0.3);
    for j in 0..9 {
        let a = TAU * j as f64 / 9.0 + 0.2;
        let d = v(a.cos(), a.sin(), 0.0);
        let ln = 3.0 + rng.uniform(0.0, 1.6);
        let pts = [fc + d * 1.0, fc + d * ln * 0.55 + d.cross(UP) * 0.25, fc + d * ln];
        // frost ridge
        f.add(Tube::new(&pts, &[fp(0.3, 0.42), fp(0.24, 0.4), rf(fp(0.14, 0.32))], false), 0.08);
        // feathered side branches
        for t in [0.5, 0.8] {
            let q = fc + d * ln * t;
            for sg in [-1.0, 1.0] {
                let bd = (d + d.cross(UP) * sg * 1.2).unit();
                f.add(Cone(q, q + bd * 0.8, fp(0.16, 0.3), rf(fp(0.1, 0.25))), 0.04);
            }
        }
    }
    // ice crystals leaning out of the frozen ground round the staff
    for j in 0..7 {
        let a = TAU * j as f64 / 7.0 + 0.5;
        let d = v(a.cos(), a.sin(), 0.0);
        let b = fc + d * (1.3 + 0.3 * (j % 2) as f64);
        let tip = b + (d * 0.7 + UP).unit() * (1.4 + 0.5 * (j % 3) as f64);
        f.add(Cone(b - v(0.0, 0.0, 0.3), tip, fp(0.42, 0.55), rf(fp(0.12, 0.3))), 0.05);
    }

    // hilltop: a small cairn behind her, boulders fallen from the apron, frosted heather
    for (x, y, zz, r) in
        [(5.6, 6.0, 0.6, 1.9), (7.6, 4.2, 0.5, 1.5), (6.4, 4.6, 2.1, 1.3), (6.9, 5.6, 3.3, 0.95), (4.4, 7.4, 0.5, 1.3)]
    {
        stone(&mut f, v(x, y, g + zz), r, &nz, 0.15, 0.75);
    }
    stone(&mut f, v(4.2, -6.6, g + 0.6), 1.3, &nz, 0.2, 0.75);
    stone(&mut f, v(5.9, -5.0, g + 0.45), 0.9, &nz, 0.2, 0.75);
    // heather tufts, rimed with frost (beaded tips)
    for (cx, cy) in [(-6.8, 4.6), (8.2, -1.6)] {
        for _ in 0..9 {
            let (ang, r) = (rng.uniform(0.0, TAU), rng.uniform(0.0, 0.7));
            let p0 = v(cx + r * ang.cos(), cy + r * ang.sin(), g - 0.3);
            let lean = rng.uniform(15.0, 40.0).to_radians();
            let ln = rng.uniform(1.4, 2.1);
            let d = v(ang.cos() * lean.sin(), ang.sin() * lean.sin(), lean.cos());
            f.add(
                Tube::new(
                    &[p0, p0 + v(0.0, 0.0, ln * 0.5) + d * ln * 0.2, p0 + d * ln],
                    &[rf(fp(0.26, 0.4)), rf(fp(0.23, 0.37)), rf(fp(0.2, 0.34))],
                    false,
                ),
                0.05,
            );
            f.add(Sphere(p0 + d * ln, rf(fp(0.28, 0.42))), 0.05);
        }
    }
    let head_top = ps(v(0.0, 0.9, 3.3))[2] - h;
    figure(on_base(cfg, f, DIAM, Style::Rocky, SEED)?, &[("head_top", head_top)])
}

//! Onyudo, Large, 50 mm base: the great priest of Japanese folklore, a gigantic shaven-headed monk who
//! appears on mountain roads at night, growing taller the longer one looks up at him; looking down at his feet
//! makes him shrink away. He towers over a tiny frightened traveller on the road, rising out of a bank of
//! mist, his robe and stole hanging in heavy folds, a ringed priest's staff (shakujo) in one hand and the other
//! reaching down, his heavy-browed face leaning over to look at the traveller.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::common::on_base;
use crate::kits::garb::Dress;
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// A flat-ended truncated cone from a (radius ra) to b (radius rb): no ball caps.
fn frustum(a: V3, b: V3, ra: f64, rb: f64) -> impl Prim {
    let (a, b) = (a, b);
    let ax = b - a;
    let l = ax.len();
    let ax = ax / l;
    let sl = (ra - rb).abs().atan2(l);
    let fns = move |p: V3| {
        let (px, py, pz) = (p[0] - a[0], p[1] - a[1], p[2] - a[2]);
        let h = px * ax[0] + py * ax[1] + pz * ax[2];
        let rr = (px.powi(2) + py.powi(2) + pz.powi(2) - h * h).max(0.0).sqrt();
        ((rr - (ra + (rb - ra) * h / l)) * sl.cos()).max((-h).max(h - l))
    };

    let m = ra.max(rb) + 0.3;
    Func(fns, a.min(b) - V3::splat(m), a.max(b) + V3::splat(m))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 9393;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 41.0), cfg.vox(0.13));
    let nz = Noise3::new(1.5, SEED);
    let mut rng = Rng::new(SEED);
    let g = h + 0.3;
    let (cx, cy) = (0.0, 5.0);

    // a rolling, layered mist bank at the giant's feet
    let mist = |p: V3| 0.22 * nz.at(p * 0.8);
    for (ns, rad, z, e, off) in
        [(16, 11.2, 0.9, v(3.4, 2.5, 1.4), 0.0), (14, 9.9, 2.6, v(3.1, 2.3, 1.3), 0.25), (12, 8.9, 4.2, v(2.8, 2.1, 1.2), 0.5)]
    {
        for j in 0..ns {
            let a2 = (j as f64 + off) * 2.0 * PI / ns as f64;
            let c = v(cx + rad * a2.cos(), cy + rad * 0.82 * a2.sin(), g + z + rng.uniform(-0.2, 0.2));
            // flat lens of mist
            f.add(Displace(Ellipsoid(c, e, rot(0.0, 0.0, a2.to_degrees() + 90.0)), &mist, 0.25), 1.0);
        }
    }
    // rolling breakers along the bank's edge, curling over
    for (a0, a1, rr) in [(-150.0, -50.0, 1.3_f64), (-20.0, 70.0, 1.2), (110.0, 200.0, 1.4)] {
        let mut pts = Vec::new();
        for t in linspace(a0, a1, 9) {
            let r1 = t.to_radians();
            pts.push(v(cx + 13.4 * r1.cos(), cy + 12.4 * 0.82 * r1.sin(), g + 1.0 + 0.4 * (3.0 * r1).sin()));
        }
        f.add(
            Displace(
                Tube::new(&pts, &(0..9).map(|i| rr * (0.7 + 0.3 * (PI * i as f64 / 8.0).sin())).collect::<Vec<_>>(), false),
                &mist,
                0.25,
            ),
            0.8,
        );
        let tip = pts[pts.len() - 1];
        let dd = (pts[pts.len() - 1] - pts[pts.len() - 2]).unit();
        // curl
        f.add(
            Tube::new(
                &spline(&[tip, tip + dd * 1.0 + UP, tip + v(0.0, 0.0, 1.8) - dd * 0.3], 3),
                &[rr * 0.7, 0.6 * rr, 0.5 * rr, 0.45 * rr, 0.42 * rr, 0.4 * rr, (0.38 * rr).max(fp(0.3, 0.5))],
                false,
            ),
            0.3,
        );
    }

    // the towering robe, flowing down into the mist
    let drape = |p: V3| {
        (0.35 * ((p[1] - cy).atan2(p[0] - cx) * 5.0 + 0.7).sin() + 0.25 * ((p[1] - cy).atan2(p[0] - cx) * 8.0 + 2.1).sin())
            * ((g + 24.0 - p[2]) / 22.0).clamp(0.0, 1.0)
    };
    f.add(
        Displace(
            Dress {
                c: v(cx, cy, 0.0),
                rx: 4.6,
                ry: 4.0,
                z_top: g + 24.0,
                z_bot: g + 0.5,
                flare: 0.16,
                folds: (0.32, 11.0),
                hem_amp: 0.4,
                bead: 0.5,
                back_bulge: 0.0,
            },
            &drape,
            0.62,
        ),
        1.2,
    );
    // irregular drapes falling from the waist
    for j in 0..7 {
        let a2 = (-160.0 + 50.0 * j as f64 + rng.uniform(-12.0, 12.0)).to_radians();
        let rt = v(cx + 4.4 * a2.cos(), cy + 3.8 * a2.sin(), g + 22.0);
        let rb = v(cx + 7.6 * (a2 + 0.08).cos(), cy + 6.6 * (a2 + 0.08).sin(), g + 4.0);
        let mid = (rt + rb) / 2.0 + v(a2.cos() * 0.3, a2.sin() * 0.3, 0.0);
        f.add(Tube::new(&[rt, mid, rb], &[0.6, rng.uniform(0.7, 1.0), rng.uniform(0.8, 1.2)], false), 1.0);
    }
    let ch = v(cx, cy - 0.6, g + 26.5);
    // massive chest and shoulders
    f.add(Ellipsoid(ch, v(5.0, 3.8, 4.0), M3::ID), 1.2);
    // kesa: a flat patchwork stole over the left shoulder and across the chest: rectangular panels, raised seams and borders
    let st = spline(
        &[
            v(cx + 4.0, cy - 0.7, g + 29.5),
            v(cx + 1.0, cy - 4.2, g + 26.5),
            v(cx - 3.0, cy - 3.8, g + 20.0),
            v(cx - 4.6, cy - 2.2, g + 15.0),
        ],
        4,
    );
    let kt = fp(0.3, 0.45);
    for i in 0..(st.len() - 1) {
        let d = (st[i + 1] - st[i]).unit();
        let side = d.cross(v(0.0, -1.0, 0.2)).unit();
        let nn = side.cross(d).unit();
        let l = (st[i + 1] - st[i]).len();
        let c0 = (st[i] + st[i + 1]) / 2.0;
        // panel
        f.add(Cuboid(c0, v(1.9, l / 2.0 + 0.05, kt), 0.2_f64.min(kt * 0.8), M3([side, d, nn])), 0.3);
        // seam between panels
        f.add(even(&[st[i] - side * 1.9 + nn * kt * 0.5, st[i] + side * 1.9 + nn * kt * 0.5], fp(0.22, 0.38)), 0.06);
        for sg in [-1.0, 1.0] {
            // border
            f.add(even(&[st[i] + side * sg * 1.9, st[i + 1] + side * sg * 1.9], fp(0.26, 0.4)), 0.08);
        }
        if i % 2 == 0 {
            // split seam down the panel
            f.add(even(&[c0 + nn * kt * 0.5 - d * l * 0.45, c0 + nn * kt * 0.5 + d * l * 0.45], fp(0.2, 0.36)), 0.06);
        }
    }
    // kesa ring
    f.add(Ring(st[3] + v(0.0, -0.8, 0.0), v(0.0, 1.0, 0.2).unit(), 0.8, fp(0.28, 0.42)), 0.1);
    // right arm holding the staff; left arm reaching down toward the traveller
    let sh = ch + v(-4.6, 0.4, 1.0);
    let el = sh + v(-2.4, -2.2, -6.0);
    let hd = el + v(0.2, -2.6, 1.2);
    f.add(Tube::new(&[sh, el, hd], &[2.0, 1.6, 1.2], false), 0.8);
    // great sleeve
    f.add(
        Displace(Ellipsoid(el + v(-0.4, 0.8, -2.4), v(2.2, 2.4, 3.6), rot(-10.0, 0.0, 0.0)), |p: V3| 0.15 * nz.at(p), 0.18),
        0.8,
    );
    // fist round the staff
    f.add(Ellipsoid(hd, v(1.0, 1.1, 1.0), M3::ID), 0.3);
    let sb = v(hd[0] - 0.2, hd[1] - 0.5, g + 0.5);
    let stop = v(hd[0] - 0.4, hd[1] - 0.8, g + 34.0);
    // staff
    f.add(Cone(sb, stop, 0.55, 0.5), 0.2);
    let fin = stop + v(0.0, 0.0, 1.6);
    // ringed finial
    f.add(Ring(fin, v(0.0, 1.0, 0.0), 1.5, fp(0.3, 0.45)), 0.1);
    f.add(Cone(stop, fin + v(0.0, 0.0, 1.8), 0.45, rf(0.3)), 0.1);
    for a in [-60.0_f64, -20.0, 20.0, 60.0] {
        let r = a.to_radians();
        // jingle rings
        f.add(
            Ring(fin + v(1.5 * r.sin() * 1.05, 0.0, -1.5 * r.cos() * 0.7), v(1.0, 0.0, 0.0), fp(0.5, 0.55), fp(0.18, 0.34)),
            0.04,
        );
    }
    // left arm reaching down, bent at the elbow, the sleeve slid back from the wrist, the hand cupped over the traveller
    let tr = v(2.5, -10.5, g - 0.3);
    let sh2 = ch + v(4.6, 0.4, 1.0);
    let el2 = v(8.0, -1.0, g + 17.5);
    let palm = v(2.6, -12.4, g + 9.8);
    let fa = (palm - el2).unit();
    let wr2 = palm - fa * 1.4;
    // upper arm
    f.add(Tube::new(&[sh2, el2], &[2.0, 1.55], false), 0.8);
    // elbow
    f.add(Sphere(el2, 1.6), 0.5);
    // great sleeve hanging from the upper arm and elbow, its open mouth fallen back to mid-forearm
    let op = el2 + fa * 5.2;
    // bell of the sleeve
    f.add(Displace(frustum(el2 - fa * 1.2, op, 1.8, 2.55), |p: V3| 0.1 * nz.at(p), 0.12), 0.6);
    // the sleeve's open mouth
    f.sub(frustum(op - fa * 2.6, op + fa * 0.4, 1.2, fp(2.0, 1.85)), 0.15);
    // cloth sagging under the sleeve
    f.add(
        Displace(
            Ellipsoid(el2 + fa * 2.2 + v(0.0, 0.6, -1.6), v(1.7, 2.0, 2.2), rot(-15.0, 0.0, 0.0)),
            |p: V3| 0.12 * nz.at(p),
            0.15,
        ),
        0.9,
    );
    // forearm
    f.add(Tube::new(&[el2, wr2], &[1.45, 1.0], false), 0.4);
    let fu = fa.cross(UP).unit();
    // forearm muscle
    f.add(Ellipsoid(el2 + fa * 3.8 + fu * 0.2, v(1.55, 1.45, 3.8), M3([fu, fa.cross(fu), fa])), 0.6);
    // cupped hand, palm down over the traveller, fingers curling down round him
    let hu = fu;
    // forward
    let hv = hu.cross(UP).unit();
    // palm
    f.add(Ellipsoid(palm, v(1.4, 1.5, 0.75), M3([hu, -hv, UP])), 0.4);
    for j in 0..4 {
        let sp = (j as f64 - 1.5) * 0.75;
        let k0 = palm + hu * sp - hv * 1.25 + v(0.0, 0.0, 0.15);
        let k1 = k0 - hv * 1.1 + v(0.0, 0.0, -0.4);
        let k2 = k1 - hv * 0.5 + v(0.0, 0.0, -1.2);
        let k3 = k2 + hv * 0.35 + v(0.0, 0.0, -0.8);
        let rr = 0.48 - 0.03 * (j as f64 - 1.5).abs();
        // curled finger
        f.add(Tube::new(&[k0, k1, k2, k3], &[rr, rr * 0.95, rr * 0.88, (rr * 0.8).max(fp(0.3, 0.5))], false), 0.15);
    }
    let tb = palm - hu * 1.3 + hv * 0.2;
    // thumb
    f.add(
        Tube::new(
            &[tb, tb - hu * 0.9 - hv * 0.6 + v(0.0, 0.0, -0.6), tb - hu * 0.9 - hv * 1.3 + v(0.0, 0.0, -1.6)],
            &[0.55, 0.48, 0.42],
            false,
        ),
        0.2,
    );

    // the head leaning over
    let hc = ch + v(0.0, -3.2, 5.4);
    // neck
    f.add(Cone(ch + v(0.0, -1.0, 2.6), hc + v(0.0, 1.0, -2.2), 2.0, 1.9), 0.6);
    let rh = rot(-15.0, 0.0, 0.0);
    // tall, domed bald skull
    f.add(Ellipsoid(hc + v(0.0, 0.2, 0.3), v(3.1, 3.3, 3.9), rh), 0.4);
    // occipital swell
    f.add(Ellipsoid(hc + v(0.0, 1.4, 0.9), v(2.8, 2.4, 2.8), rh), 1.0);
    // jaw
    f.add(Ellipsoid(hc + v(0.0, -1.0, -2.0), v(2.7, 2.4, 2.0), M3::ID), 0.8);
    let fy = hc[1] - 3.1;
    // heavy brow, blended into the skull
    f.add(Ellipsoid(v(hc[0], fy + 0.75, hc[2] + 1.25), v(2.4, 0.9, 0.75), rh), 1.0);
    // furrows across the forehead
    for (dz, w) in [(2.0, 1.4), (2.45, 1.15)] {
        let pts = linspace(-w, w, 7)
            .map(|x: f64| v(hc[0] + x, fy + 0.45 + 0.12 * x.abs() + 0.35 * (dz - 2.1), hc[2] + dz - 0.12 * x * x))
            .collect::<Vec<_>>();
        f.sub(even(&pts, fp(0.2, 0.28)), 0.08);
    }
    for sx in [-1.0, 1.0] {
        // scowl furrow
        f.sub(
            even(&[v(hc[0] + sx * 0.35, fy + 0.15, hc[2] + 1.0), v(hc[0] + sx * 0.45, fy + 0.35, hc[2] + 1.9)], fp(0.18, 0.26)),
            0.06,
        );
        let e = v(hc[0] + sx * 1.25, fy + 0.6, hc[2] + 0.4);
        f.sub(Ellipsoid(e, v(0.85, 0.6, 0.5), M3::ID), 0.2);
        // deep eye glaring down
        f.add(Sphere(e + v(0.0, 0.25, -0.1), 0.5), 0.05);
        // hooded lid
        f.add(Ellipsoid(e + v(0.0, -0.15, 0.42), v(0.8, 0.35, 0.22), rot(0.0, -sx * 12.0, 0.0)), 0.1);
        // heavy jowl
        f.add(Ellipsoid(hc + v(sx * 1.9, -1.9, -2.3), v(1.0, 0.9, 1.25), M3::ID), 0.7);
        // long earlobe, close to the head
        f.add(Ellipsoid(hc + v(sx * 3.0, 0.4, -0.5), v(0.5, 0.95, 1.7), rot(0.0, sx * 8.0, 0.0)), 0.35);
        // ear hollow
        f.sub(Ellipsoid(hc + v(sx * 3.3, 0.3, 0.1), v(0.3, 0.5, 0.7), M3::ID), 0.1);
        // nasolabial fold
        f.sub(
            even(&[v(hc[0] + sx * 0.95, fy - 0.25, hc[2] - 0.6), v(hc[0] + sx * 1.5, fy + 0.25, hc[2] - 1.9)], fp(0.18, 0.26)),
            0.08,
        );
    }
    // broad nose
    f.add(Cone(v(hc[0], fy + 0.3, hc[2] + 0.5), v(hc[0], fy - 0.6, hc[2] - 0.9), 0.6, 0.95), 0.4);
    // heavy upper lip
    f.add(Ellipsoid(v(hc[0], fy + 0.55, hc[2] - 2.1), v(1.4, 0.5, 0.35), M3::ID), 0.3);
    let mouth = [-1.3, -0.65, 0.0, 0.65, 1.3].map(|x: f64| v(hc[0] + x, fy + 0.65, hc[2] - 2.4 - 0.3 * (x.abs() / 1.3)));
    // stern mouth, a hard line turned down at the corners
    f.sub(even(&mouth, fp(0.2, 0.28)), 0.05);
    let head_top = (hc[2] + 3.7).max(fin[2] + 1.8) - h;

    // the traveller, fallen back on one hand, looking up, a paper lantern held out
    let t0 = tr + v(0.0, 0.0, 0.45);
    let pel = t0 + v(0.0, 0.0, 1.35);
    let chs = t0 + v(0.0, -1.65, 3.9);
    // body leaning back
    f.add(Tube::new(&[pel, chs], &[1.28, 1.12], false), 0.3);
    f.add(Ellipsoid(pel + v(0.0, 0.15, -0.15), v(1.5, 1.35, 1.05), M3::ID), 0.3);
    // straw rain cape over the shoulders
    for j in 0..12 {
        let a2 = j as f64 * 2.0 * PI / 12.0;
        let top = chs + v(0.75 * a2.cos(), 0.68 * a2.sin(), 0.6);
        f.add(Cone(top, top + v(1.1 * a2.cos(), 0.98 * a2.sin() - 0.45, -2.4), 0.42, rf(0.24)), 0.08);
    }
    let hd_t = chs + v(0.0, -0.525, 1.875);
    // neck
    f.add(Cone(chs + v(0.0, 0.0, 0.6), hd_t, 0.5, 0.5), 0.15);
    // head tipped back
    f.add(Ellipsoid(hd_t, v(0.93, 0.93, 1.02), rot(35.0, 0.0, 0.0)), 0.2);
    let nose = hd_t + v(0.0, 0.675, 0.6);
    f.add(Sphere(nose, rf(0.25)), 0.05);
    // mouth open in fright
    f.sub(Ellipsoid(hd_t + v(0.0, 0.63, 0.075), v(0.3, 0.18, 0.24), M3::ID), 0.03);
    for sx in [-1.0, 1.0] {
        // wide eyes, looking up
        f.sub(Sphere(hd_t + v(sx * 0.25, 0.4, 0.4), fp(0.19, 0.24)), 0.02);
        let kn = pel + v(sx * 0.55, 1.7, 0.7);
        let ft = pel + v(sx * 0.7, 3.1, -0.7);
        // legs out toward the giant
        f.add(Tube::new(&[pel + v(sx * 0.45, 0.2, 0.0), kn, ft], &[0.68, 0.6, 0.5], false), 0.15);
        // straw sandal
        f.add(Ellipsoid(ft + v(0.0, 0.375, 0.15), v(0.45, 0.75, 0.38), M3::ID), 0.08);
    }
    // left hand propped behind on the road
    let shl = chs + v(-1.125, 0.0, 0.3);
    let hl = t0 + v(-1.95, -3.9, 0.15);
    f.add(Tube::new(&[shl, shl + v(-0.6, -1.35, -1.5), hl], &[0.5, 0.45, 0.42], false), 0.12);
    f.add(Ellipsoid(hl, v(0.52, 0.6, 0.3), M3::ID), 0.06);
    // right arm holding a paper lantern up on a short pole
    let shr = chs + v(1.125, 0.0, 0.3);
    let hr = shr + v(1.35, 0.9, 1.5);
    f.add(Tube::new(&[shr, shr + v(1.05, 0.0, 0.3), hr], &[0.5, 0.45, 0.42], false), 0.12);
    f.add(Sphere(hr, 0.48), 0.06);
    let ptip = hr + v(2.25, 0.6, 0.75);
    // pole
    f.add(Cone(hr, ptip, rf(0.28), rf(0.26)), 0.04);
    let lc = ptip + v(0.0, 0.0, -1.875);
    // cord
    f.add(Cone(ptip, lc + v(0.0, 0.0, 1.05), rf(0.15), rf(0.15)), 0.03);
    // chochin paper lantern
    f.add(Ellipsoid(lc, v(0.93, 0.93, 1.17), M3::ID), 0.05);
    for dz in [-0.68_f64, -0.23, 0.23, 0.68] {
        // bamboo hoops
        f.add(Ring(lc + v(0.0, 0.0, dz), UP, 0.93 * (1.0 - (dz / 1.17).powi(2)).sqrt(), fp(0.16, 0.3)), 0.03);
    }
    for dz in [-1.17, 1.17] {
        // top and bottom rims
        f.add(Cone(lc + v(0.0, 0.0, dz * 0.95), lc + v(0.0, 0.0, dz * 1.12), 0.55, 0.55), 0.04);
    }
    // his straw hat knocked off behind him, and the dropped walking stick
    let hh = t0 + v(-0.6, -5.7, 0.15);
    f.add(Cone(hh, hh + v(0.45, -0.6, 0.9), 1.9, 0.3), 0.1);
    f.add(Cone(t0 + v(1.5, 0.45, 0.0), t0 + v(4.8, -2.1, 0.0), rf(0.32), rf(0.32)), 0.05);
    figure(on_base(cfg, f, DIAM, Style::Rocky, SEED)?, &[("head_top", head_top)])
}

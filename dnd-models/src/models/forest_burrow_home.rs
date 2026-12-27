//! Forest Treetop Village (#314): Hillside Burrow Home (#324, `forest_burrow_home`, 2x2).
//!
//! A hobbit-style home dug into a grassy hill. Base: a moss plate carries the lower hill as a 2.4 mm shell
//! whose flat front facade holds a round plank door (recessed leaf with vertical plank grooves, two iron
//! straps and a round knob) in a raised stone frame with a keystone, flanked by fitted facade stones along
//! the foot and up both edges. Two round flank windows have raised rings and cross mullions. The hill is
//! dotted with grass tufts and little flower clusters. Inside stand a stone hearth with an arched firebox,
//! embers and a chamfered mantel shelf, a pedestal round table, two stools, a bed with a pillow and a hooped
//! barrel. In the front yard are a stepping-stone path, a cabbage patch with leaf rosettes, a hooped water
//! barrel, toadstools and moss. Hilltop: a separate solid grassy cap with a tufted dome and a stacked stone
//! chimney (stone courses, cap slab and flue); a locating plug drops into the hollow below with a
//! 0.3 mm clearance, so lifting the cap off reveals the furnished interior.
//!
//! Detail pass: picket fence, lantern post, woodpile with chopping block, a hearth pot, a braided rug and a crock
//! shelf. Units mm, Z up, front = -Y.
use crate::geom::{linspace, v, V3};
use crate::kits::forest::{glade_plate, rock, toadstool};
use crate::kits::village::{at, bx, cone, cyl, cyl_x, cyl_y, cylinder, diff, hull, make_room, sphere, union, CLEAR, G, T};
use crate::kits::village_organic::leaf;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const HC: [f64; 3] = [0.0, 4.5, 2.0];
const RX: f64 = 24.0;
const RY: f64 = 20.5;
const RZ: f64 = 48.0;
const YF: f64 = -8.0;
/// moss plate height (top surface)
const PH: f64 = 2.0;
const ZD: f64 = 17.0;
const DW: f64 = 13.0;
const DH: f64 = 16.0;
const ZS: f64 = 36.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(324);
    let outer = ell(cfg, RX, RY, RZ);
    let inner = ell(cfg, RX - T, RY - T, RZ - T);
    let solid = &outer ^ &bx(-30.0, 30.0, YF, 30.0, PH - 0.3, 100.0);
    let hollow = &inner ^ &bx(-30.0, 30.0, YF + T, 30.0, PH, 100.0);
    let shell = &solid - &hollow;
    let grown = ell(cfg, RX + 1.0, RY + 1.0, RZ + 1.0);
    // door cut, leaf, frame, keystone
    let ell_y = |rx: f64, rz: f64, y0: f64, y1: f64| -> Manifold {
        cyl_y(0.0, 0.0, 1.0, y0, y1, cfg.seg(64)).scale(rx, 1.0, rz).translate(0.0, 0.0, ZD)
    };
    let door_cut = &ell_y(DW, DH, YF - 5.0, YF + 5.0) ^ &bx(-30.0, 30.0, -30.0, 30.0, PH, 100.0);
    let shell = &shell - &door_cut;
    let leaf_ = &ell_y(DW - 0.2, DH - 0.2, YF + 1.0, YF + 2.6) ^ &bx(-30.0, 30.0, -30.0, 30.0, PH - 0.1, 100.0);
    let (gw, gd) = (cfg.pick(0.3, 0.8), cfg.pick(0.35, 0.5));
    let grooves = (-5..6)
        .map(|k| bx(k as f64 * 2.6 - gw / 2.0, k as f64 * 2.6 + gw / 2.0, YF + 0.9, YF + 1.0 + gd, PH - 1.0, ZD + DH))
        .collect::<Vec<_>>();
    let leaf_ = diff(&leaf_, &grooves);
    let leaf_ell = ell_y(DW - 0.2, DH - 0.2, YF, YF + 3.0);
    let straps = [-7.0, 7.0]
        .into_iter()
        .map(|dz| &bx(-DW, DW, YF + 0.5, YF + 1.3, ZD + dz - 0.5, ZD + dz + 0.5) ^ &leaf_ell)
        .collect::<Vec<_>>();
    let knob = sphere(1.3, cfg.seg(20)).translate(0.0, YF + 0.5, ZD);
    let frame = &(&ell_y(DW + 2.2, DH + 2.2, YF - 1.2, YF + 0.5) - &ell_y(DW, DH, YF - 2.0, YF + 1.0))
        ^ &bx(-30.0, 30.0, -30.0, 30.0, PH - 0.3, 100.0);
    let keystone = bx(-1.6, 1.6, YF - 1.6, YF + 0.5, ZD + DH + 0.6, ZS - 0.3);
    // facade stones
    let mut stones: Vec<Manifold> = Vec::new();
    let xs = [linspace(-19.0, -14.5, 5).collect::<Vec<_>>(), linspace(14.5, 19.0, 4).collect::<Vec<_>>()].concat();
    for x in xs.iter().copied() {
        stones.push({
            let rx_a = rng.uniform(2.2, 3.0);
            let h_a = rng.uniform(2.5, 4.0);
            let yaw_a = rng.uniform(-10.0, 10.0);
            rock(cfg, x, YF - 0.8, PH - 0.3, rx_a, 1.4, h_a, &mut rng, yaw_a)
        });
    }
    let ry_f = (1.0 - ((YF - HC[1]) / RY).powi(2)).sqrt();
    for h in [8.0, 16.0, 24.0] {
        let xe = RX * ry_f * (1.0 - (h / (RZ * ry_f)).powi(2)).sqrt() - 1.5;
        for s in [-1.0, 1.0] {
            stones.push({
                let rx_a = rng.uniform(2.2, 3.0);
                let h_a = rng.uniform(2.5, 4.0);
                let yaw_a = rng.uniform(-10.0, 10.0);
                rock(cfg, s * xe, YF - 0.5, PH + h, rx_a, 1.4, h_a, &mut rng, yaw_a)
            });
        }
    }
    // round flank windows
    let (mut holes, mut rings, mut mulls) = (Vec::new(), Vec::new(), Vec::new());
    let wz = PH + 14.0;
    let mw = cfg.pick(0.9, 1.2);
    for s in [-1.0, 1.0] {
        let [x0, x1] = if s > 0.0 { [0.0, 30.0] } else { [-30.0, 0.0] };
        let hole = cyl_x(2.0, wz, 2.8, x0, x1, cfg.seg(48));
        let ring = &(&(&cyl_x(2.0, wz, 4.0, x0, x1, cfg.seg(48)) ^ &grown) - &hole) - &hollow;
        let bars = &union(&[
            bx(x0, x1, 2.0 - mw / 2.0, 2.0 + mw / 2.0, wz - 3.0, wz + 3.0),
            bx(x0, x1, 2.0 - 3.0, 2.0 + 3.0, wz - mw / 2.0, wz + mw / 2.0),
        ]) ^ &(&grown - &hollow);
        holes.push(hole);
        rings.push(ring);
        mulls.push(bars);
    }
    let shell = union(&[vec![diff(&shell, &holes)], rings, mulls].concat());
    // grass
    let base_tufts = tufts(cfg, &samples(&mut rng, 150.0, PH + 2.0, ZS - 1.5));
    let top_tufts = tufts(cfg, &samples(&mut rng, 90.0, ZS + 1.0, 1000000000.0));
    let flowers_ = flowers(cfg, &mut rng, 12.0);
    // interior
    let sg = cfg.seg(32);
    let hearth = bx(-12.0, -4.0, 16.5, 23.0, PH - 0.1, PH + 9.0);
    let firebox = union(&[bx(-10.5, -5.5, 16.0, 19.0, PH, PH + 4.5), cyl_y(-8.0, PH + 4.5, 2.5, 16.0, 19.0, sg)]);
    let hearth = &hearth - &firebox;
    let embers =
        [-9.2, -8.0, -6.8].into_iter().map(|x| sphere(0.9, cfg.seg(12)).translate(x, 17.8, PH + 0.5)).collect::<Vec<_>>();
    let mantel = bx(-13.0, -3.0, 15.4, 17.0, PH + 9.0, PH + 10.0);
    let chamfer = hull(&[bx(-13.0, -3.0, 16.3, 16.7, PH + 7.9, PH + 9.0), bx(-13.0, -3.0, 15.4, 15.6, PH + 8.9, PH + 9.1)]);
    let table = vec![
        cyl(4.0, 6.0, PH - 0.1, cfg.r_haft(1.0), 7.0, cfg.seg(16)),
        cyl(4.0, 6.0, PH + 6.0, 4.0, 1.0, sg),
        cone(4.0, 6.0, PH + 3.2, 1.2, 4.0, 2.8, sg),
    ];
    let bed = sphere(1.0, sg).scale(5.5, 3.0, 1.6).translate(12.0, 14.0, PH + 0.8);
    let pillow = sphere(1.0, sg).scale(1.8, 1.4, 1.0).translate(16.0, 14.0, PH + 2.0);
    let pot = union(&[
        &sphere(1.3, cfg.seg(20)).scale(1.0, 1.0, 0.85).translate(-8.0, 17.6, PH + 2.6)
            - &cyl(-8.0, 17.6, PH + 3.2, cfg.pick(0.8, 0.4), 2.0, cfg.seg(16)),
        burrow_rod(cfg, [-8.0, 17.6, PH + 2.4], [-8.0, 17.6, PH + 7.6], cfg.r_haft(0.4)),
    ]);
    let interior = union(
        &[
            vec![hearth, mantel, chamfer, bed, pillow, stool(cfg, -1.0, 6.5), stool(cfg, 9.0, 5.0), barrel(cfg, -14.0, 2.0)],
            embers,
            table,
            vec![pot, rug(cfg), crock_shelf(cfg)],
        ]
        .concat(),
    );
    // front yard
    let path = (0..4)
        .map(|k| {
            let yaw_a = rng.uniform(-15.0, 15.0);
            rock(cfg, 0.5 - 0.5 * k as f64 / 3.0, -23.0 + 12.5 * k as f64 / 3.0, PH - 0.3, 2.6, 1.8, 1.0, &mut rng, yaw_a)
        })
        .collect::<Vec<_>>();
    let mut cabbages: Vec<Manifold> = Vec::new();
    let cab_xy = {
        let mut list = Vec::new();
        for y in [-20.0, -15.0] {
            for x in [-20.0, -16.5, -13.0, -9.5] {
                list.push([x, y]);
            }
        }
        list
    };
    for [x, y] in cab_xy.iter().copied() {
        cabbages.push(sphere(1.8, cfg.seg(20)).scale(1.0, 1.0, 0.8).translate(x, y, PH + 1.0));
        for k in 0..4 {
            cabbages.push(leaf(cfg, v(x, y, PH + 1.0), 90.0 * k as f64 + 20.0, 30.0, 1.6));
        }
    }
    let water = barrel(cfg, 16.5, -12.0);
    let shroom_xy = vec![[20.0, -20.0], [21.5, -17.5], [11.0, -22.5]];
    let shrooms = shroom_xy.iter().copied().map(|[x, y]| toadstool(cfg, x, y, PH - 0.2, 2.0, 1.4)).collect::<Vec<_>>();
    let fence = picket_fence(cfg, &[[-23.4, -23.6], [-6.2, -23.6], [-6.2, -11.6]]);
    let yard = union(
        &[path, cabbages, vec![water], shrooms, vec![lantern_post(cfg, 5.4, -17.0), woodpile(cfg, 8.6, -12.6), fence]].concat(),
    );
    let mut keep = vec![[0.0, 4.5, 21.0], [-12.0, 4.5, 13.0], [12.0, 4.5, 13.0]];
    for k in 0..4 {
        keep.push([0.5 - 0.5 * k as f64 / 3.0, -23.0 + 12.5 * k as f64 / 3.0, 3.4]);
    }
    for [x, y] in cab_xy.iter().copied() {
        keep.push([x, y, 3.2]);
    }
    keep.push([16.5, -12.0, 3.6]);
    for [x, y] in shroom_xy.iter().copied() {
        keep.push([x, y, 2.4]);
    }
    keep.extend([[5.4, -17.0, 1.6], [10.8, -11.0, 3.0], [10.0, -15.2, 2.0]]);
    let plate = glade_plate(cfg, &mut rng, &keep);
    let hx = G - 0.05;
    let foot = bx(-hx, hx, -hx, hx, -1.0, ZS);
    // the rim is cut square: the top 1.2 mm of the wall is a vertical prism (no thin 63-degree wedge)
    let rim = &(&slice_prism(cfg, RX, RY, RZ, ZS - 1.2, ZS) ^ &bx(-30.0, 30.0, YF, 30.0, 0.0, 100.0)) - &hollow;
    let base_shell = union(&[&shell ^ &bx(-30.0, 30.0, -30.0, 30.0, -1.0, ZS - 1.2), rim]);
    let base = &union(
        &[
            vec![plate, base_shell, leaf_],
            straps,
            vec![knob, frame, keystone],
            stones,
            vec![base_tufts, flowers_, interior, yard],
        ]
        .concat(),
    ) ^ &foot;
    // hilltop: solid cap, tufts, plug, chimney
    // a 1.2 mm vertical skirt under the dome keeps the rim from ending in a thin 63-degree wedge
    let cap = union(&[
        &outer ^ &bx(-30.0, 30.0, YF, 30.0, ZS, 100.0),
        &slice_prism(cfg, RX, RY, RZ, ZS, ZS + 1.2) ^ &bx(-30.0, 30.0, YF, 30.0, 0.0, 100.0),
    ]);
    // plug: the same hollow-minus-clearance section, extruded vertically so its lower rim is square
    let plug = &slice_prism(cfg, RX - T - CLEAR, RY - T - CLEAR, RZ - T - CLEAR, ZS - 2.5, ZS + 0.01)
        ^ &bx(-30.0, 30.0, YF + T + CLEAR, 30.0, ZS - 2.5, ZS + 0.01);
    let (cx, cy) = (-8.0, 11.0);
    let (z0, z1) = (ZS + 1.0, PH + 50.0);
    let mut chim = vec![bx(cx - 2.5, cx + 2.5, cy - 2.5, cy + 2.5, z0, z1)];
    let mut k = 0;
    let mut z = z0 + 1.0;
    while z + 1.6 < z1 - 1.2 {
        let ox = if i64::rem_euclid(k, 2) != 0 { 0.3 } else { -0.3 };
        chim.push(bx(cx + ox - 2.8, cx + ox + 2.8, cy - 2.8, cy + 2.8, z, z + 1.6));
        z += 2.4;
        k += 1;
    }
    chim.push(bx(cx - 3.3, cx + 3.3, cy - 3.3, cy + 3.3, z1 - 1.0, z1));
    let chimney = &union(&chim) - &cyl(cx, cy, z1 - 3.0, 1.4, 4.0, cfg.seg(24));
    let hilltop = &union(&[cap, top_tufts, plug, chimney]) ^ &bx(-hx, hx, -hx, hx, -1.0, 200.0);
    let mut pieces = vec![("base", base), ("hilltop", hilltop)];
    make_room(&mut pieces, "base", "hilltop", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn ell(cfg: &Cfg, rx: f64, ry: f64, rz: f64) -> Manifold {
    at(&sphere(1.0, cfg.seg(96)).scale(rx, ry, rz), V3(HC))
}

/// Flat grass tufts lying on the slope (short axis along the surface normal), 0.2 mm sunk in.
fn tufts(cfg: &Cfg, pts: &[V3]) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    let hc = V3(HC);
    for q in pts.iter().copied() {
        let d = hc - q;
        let c = q + d / d.len() * 0.2;
        let mut nrm = v((q[0] - HC[0]) / RX.powi(2), (q[1] - HC[1]) / RY.powi(2), (q[2] - HC[2]) / RZ.powi(2));
        nrm = nrm / nrm.len();
        let tilt = nrm[2].min(1.0).max(-1.0).acos().to_degrees();
        let yaw = nrm[1].atan2(nrm[0]).to_degrees();
        let tuft = sphere(1.0, cfg.seg(12)).scale(1.3, 1.3, cfg.pick(0.55, 0.8)).rotate(0.0, tilt, yaw);
        out.push(at(&tuft, c));
    }
    union(&out)
}

fn surface(th: f64, ph: f64) -> V3 {
    v(HC[0] + RX * ph.cos() * th.cos(), HC[1] + RY * ph.cos() * th.sin(), HC[2] + RZ * ph.sin())
}

/// n surface points of the outer ellipsoid (theta, phi uniform) between zlo and zhi, on the open
/// sides (y > YF + 1.5), clear of the flank windows.
fn samples(rng: &mut Rng, n: f64, zlo: f64, zhi: f64) -> Vec<V3> {
    let th = rng.uniforms(0.0, 2.0 * PI, 40000);
    let ph = rng.uniforms(-PI / 2.0, PI / 2.0, 40000);
    let mut out: Vec<V3> = Vec::new();
    for (t, p) in th.iter().copied().zip(ph.iter().copied()) {
        let q = surface(t, p);
        if !(q[1] > YF + 1.5 && q[0].abs() < 24.8 && q[1].abs() < 24.8 && (zlo < q[2] && q[2] < zhi)) {
            continue;
        }
        if q[0].abs() > 14.0 && (q[1] - 2.0).hypot(q[2] - (PH + 14.0)) < 5.8 {
            continue;
        }
        out.push(q);
        if (out.len() as f64) >= n {
            break;
        }
    }
    out
}

fn flowers(cfg: &Cfg, rng: &mut Rng, n: f64) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    let r = cfg.pick(0.6, 0.8);
    for q in samples(rng, n, PH + 2.0, ZS - 1.5) {
        let mut nrm = v((q[0] - HC[0]) / RX.powi(2), (q[1] - HC[1]) / RY.powi(2), (q[2] - HC[2]) / RZ.powi(2));
        nrm = nrm / nrm.len();
        let mut t1 = nrm.cross(v(0.0, 0.0, 1.0));
        t1 = t1 / t1.len();
        let t2 = nrm.cross(t1);
        let a0 = rng.uniform(0.0, 2.0 * PI);
        for k in 0..3 {
            let a = a0 + k as f64 * 2.0 * PI / 3.0;
            let c = q + (t1 * a.cos() + t2 * a.sin()) * (0.9 / 3.0_f64.sqrt()) + nrm * (0.3 - r);
            out.push(at(&sphere(r, cfg.seg(12)), c));
        }
    }
    union(&out)
}

fn burrow_rod(cfg: &Cfg, a: [f64; 3], b: [f64; 3], r: f64) -> Manifold {
    let (a, b) = (V3(a), V3(b));
    let d = b - a;
    let l = d.len();
    let c = cylinder(l, r, r, cfg.seg(12));
    let tilt = (d[2] / l).min(1.0).max(-1.0).acos().to_degrees();
    let az = d[1].atan2(d[0]).to_degrees();
    at(&c.rotate(0.0, tilt, 0.0).rotate(0.0, 0.0, az), a)
}

fn stool(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let sg = cfg.seg(24);
    union(&[
        cone(x, y, PH + 3.0, 0.8, 2.0, 1.2, sg),
        cyl(x, y, PH + 4.2, 2.0, cfg.pick(0.7, 1.0), sg),
        cyl(x, y, PH - 0.1, cfg.r_haft(0.8), 3.3, cfg.seg(12)),
    ])
}

fn barrel(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let sg = cfg.seg(32);
    let (hp, hh) = (cfg.pick(0.3, 0.5), cfg.pick(0.6, 1.0));
    union(
        &[
            vec![cyl(x, y, PH - 0.1, 2.6, 6.0, sg)],
            [1.0, 4.4].into_iter().map(|z| cyl(x, y, PH + z, 2.6 + hp, hh, sg)).collect::<Vec<_>>(),
        ]
        .concat(),
    )
}

/// Oval braided rug on the floor under the table (concentric grooves on resin).
fn rug(cfg: &Cfg) -> Manifold {
    let mut rug = cyl(0.0, 0.0, PH - 0.1, 1.0, 0.6, cfg.seg(48)).scale(7.0, 4.6, 1.0).translate(3.0, 4.0, 0.0);
    if !cfg.fdm {
        let cuts = [2.2, 3.8, 5.4]
            .into_iter()
            .map(|k| {
                (&cyl(0.0, 0.0, PH + 0.3, 1.0, 1.0, cfg.seg(48)).scale(k + 0.15, (k + 0.15) * 4.6 / 7.0, 1.0)
                    - &cyl(0.0, 0.0, PH + 0.2, 1.0, 1.2, cfg.seg(48)).scale(k - 0.15, (k - 0.15) * 4.6 / 7.0, 1.0))
                    .translate(3.0, 4.0, 0.0)
            })
            .collect::<Vec<_>>();
        rug = diff(&rug, &cuts);
    }
    rug
}

/// Shelf on the right inner wall with three crocks and a bracket under it.
fn crock_shelf(cfg: &Cfg) -> Manifold {
    let zt = PH + 11.0;
    let mut parts = vec![
        bx(16.8, 21.9, -2.0, 6.0, zt - cfg.pick(1.0, 1.3), zt),
        hull(&[bx(20.6, 21.9, 1.4, 2.6, zt - 1.0, zt - 0.99), bx(21.0, 21.9, 1.4, 2.6, zt - 4.0, zt - 3.99)]),
    ];
    for [y, r, h] in [[-0.6, 1.0, 2.6], [2.2, 1.2, 2.0], [4.7, 0.9, 3.0]] {
        parts.push(cone(18.8, y, zt - 0.05, r, r * 0.75, h, cfg.seg(20)));
        // lid knob
        parts.push(cyl(18.8, y, zt + h - 0.1, r * 0.55, cfg.pick(0.5, 0.9), cfg.seg(20)));
    }
    union(&parts)
}

/// Low picket fence along a polyline: pointed pickets every 1.6 mm on two rails.
fn picket_fence(cfg: &Cfg, pts: &[[f64; 2]]) -> Manifold {
    let pw = cfg.pick(0.9, 1.1);
    let tp = 0.1;
    let mut parts: Vec<Manifold> = Vec::new();
    for ([xa, ya], [xb, yb]) in pts.windows(2).map(|w| (w[0], w[1])) {
        let l = (xb - xa).hypot(yb - ya);
        let n = (l / 1.6).floor() as i64 + 1;
        for i in 0..n {
            let t = i as f64 / (n - 1).max(1) as f64;
            let (x, y) = (xa + (xb - xa) * t, ya + (yb - ya) * t);
            parts.push(bx(x - pw / 2.0, x + pw / 2.0, y - pw / 2.0, y + pw / 2.0, PH - 0.2, PH + 4.2));
            // pointed tops (flat in FDM)
            if !cfg.fdm {
                parts.push(hull(&[
                    bx(x - pw / 2.0, x + pw / 2.0, y - pw / 2.0, y + pw / 2.0, PH + 4.19, PH + 4.2),
                    bx(x - tp, x + tp, y - tp, y + tp, PH + 5.0, PH + 5.01),
                ]));
            }
        }
        for z in [PH + 1.4, PH + 3.3] {
            parts.push(burrow_rod(cfg, [xa, ya, z], [xb, yb, z], cfg.r_haft(0.5)));
        }
    }
    union(&parts)
}

/// Crook-topped post beside the path with a lantern hanging from the crook: a tapered post, a curved
/// arm (three straight segments), a short chain link and a round-capped lantern with recessed panes.
fn lantern_post(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let rp = cfg.r_haft(0.7);
    let zt = PH + 15.0;
    let mut parts = vec![cone(x, y, PH - 0.2, 0.95, 0.75, zt - PH + 0.2, cfg.seg(16))];
    let pts = vec![[x, y, zt], [x - 0.6, y, zt + 1.4], [x - 2.0, y, zt + 2.0], [x - 3.4, y, zt + 1.5]];
    for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
        parts.extend([at(&sphere(rp, 12), V3(a)), burrow_rod(cfg, a, b, rp)]);
    }
    let (lx, ly) = (pts[pts.len() - 1][0], y);
    let lz = zt - 3.6;
    parts.push(burrow_rod(cfg, pts[pts.len() - 1], [lx, ly, lz + 2.6], cfg.r_haft(0.45)));
    let mut body = cyl(lx, ly, lz, 1.0, 2.2, cfg.seg(20));
    if !cfg.fdm {
        body = diff(
            &body,
            &[
                bx(lx - 0.45, lx + 0.45, ly - 1.2, ly - 0.75, lz + 0.4, lz + 1.8),
                bx(lx - 1.2, lx - 0.75, ly - 0.45, ly + 0.45, lz + 0.4, lz + 1.8),
                bx(lx + 0.75, lx + 1.2, ly - 0.45, ly + 0.45, lz + 0.4, lz + 1.8),
            ],
        );
    }
    parts.extend([body, cone(lx, ly, lz + 2.1, 1.3, 0.4, 0.9, cfg.seg(20)), cone(lx, ly, lz - 0.5, 0.7, 1.0, 0.55, cfg.seg(16))]);
    union(&parts)
}

/// Split-log pile against the facade right of the door: logs along X stacked 3-2-1 with end rings
/// (resin) and a chopping block with a hatchet beside it.
fn woodpile(cfg: &Cfg, x0: f64, y0: f64) -> Manifold {
    let r = 0.95;
    let l = 4.4;
    let mut parts: Vec<Manifold> = Vec::new();
    for (row, n) in [3, 2, 1].into_iter().enumerate() {
        for k in 0..n {
            let y = y0 + r + (k as f64 + row as f64 * 0.5) * 2.0 * r * 0.95;
            let z = PH + r - 0.1 + row as f64 * 2.0 * r * 0.86;
            let mut log = cyl_x(y, z, r, x0, x0 + l, cfg.seg(14));
            if !cfg.fdm {
                log = diff(
                    &log,
                    &[x0, x0 + l]
                        .into_iter()
                        .map(|xe| {
                            &cyl_x(y, z, r * 0.55 + 0.15, xe - 0.3, xe + 0.3, cfg.seg(48))
                                - &cyl_x(y, z, r * 0.55 - 0.15, xe - 1.0, xe + 1.0, cfg.seg(48))
                        })
                        .collect::<Vec<_>>(),
                );
            }
            parts.push(log);
        }
    }
    let (bx_, by) = (x0 + 1.4, y0 - 2.6);
    parts.push(cyl(bx_, by, PH - 0.1, 1.5, 2.6, cfg.seg(20)));
    let hz = PH + 2.5;
    parts.push(burrow_rod(cfg, [bx_ - 0.3, by, hz], [bx_ + 0.6, by - 2.6, hz + 1.2], cfg.r_haft(0.45)));
    let hb = cfg.pick(0.6, 1.0);
    parts.push(hull(&[
        bx(bx_ - 1.0, bx_ + 0.4, by - hb / 2.0, by + hb / 2.0, hz - 0.5, hz + 0.3),
        bx(bx_ - 1.6, bx_ - 1.4, by - hb / 2.0, by + hb / 2.0, hz - 1.1, hz + 0.6),
    ]));
    union(&parts)
}

/// Vertical prism over the horizontal section of the ellipsoid (rx, ry, rz) at z = ZS.
fn slice_prism(cfg: &Cfg, rx: f64, ry: f64, rz: f64, z0: f64, z1: f64) -> Manifold {
    let k = (1.0 - ((ZS - PH) / rz).powi(2)).sqrt();
    cyl(0.0, 0.0, z0, 1.0, z1 - z0, cfg.seg(96)).scale(rx * k, ry * k, 1.0).translate(HC[0], HC[1], 0.0)
}

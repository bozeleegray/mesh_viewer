//! Open-sided carpenter's workshop. A board wall on a fieldstone plinth closes the back; the front
//! and both ends stand open between corner posts with 45-degree knee braces, under a removable 45-degree
//! shingle lean-to roof. The packed-earth floor holds a plank-lined saw pit with a ladder and a heap of
//! sawdust, bridged by two trestles carrying a bark-covered log; a two-man pit saw stands upright in the
//! kerf at the log's end. A joiner's bench with a leg vise and tools stands against the back wall under a
//! tool rail, and a stickered stack of planks with squared beams beside it fills the east end.
//! Two pieces: workshop and roof.
use crate::geom::{linspace, v};
use crate::kits::rustic_village::{earth, ell};
use crate::kits::village::{CLEAR, G, T, arange, bx, cyl_x, cyl_y, diff, hull, linspace_open, prism, rod, sphere, union};
use crate::kits::village_walls::{clapboard_texture, planks, roof_rows, slope_xf, stone_texture};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// packed-earth base slab; deep enough to sink the saw pit into it
const BASE: f64 = 5.5;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 154;
    let mut rng = Rng::new(seed as u64);
    // the set's standard 4 mm inset each side (buildings.W)
    let w = 2.0 * G - 8.0;
    let d = w;
    let (x0, x1, y0, y1) = (-w / 2.0, w / 2.0, -d / 2.0, d / 2.0);
    let z0 = BASE;
    // front beam top; its underside clears a Medium mini by ~31 mm
    let zf = z0 + 34.0;
    // 45-degree roof underside
    let slope = |y: f64| zf + (y - y0);
    let big = 300.0;
    // base with the saw pit
    let (px0, px1, py0, py1) = (-17.5, 2.0, -14.0, -5.0);
    let pit_floor = 1.2;
    let base = bx(x0, x1, y0, y1, 0.0, z0);
    let pit = bx(px0, px1, py0, py1, pit_floor, z0 + 1.0);
    let (cuts, adds) = earth(cfg, x0 + T, x1 - 1.0, y0 + 1.0, y1 - T, z0, &mut rng, &[[px0, px1, py0, py1]]);
    let base = diff(&base, &[vec![pit], cuts].concat());
    let mut parts = [vec![base], adds].concat();
    // plank revetment on the pit walls (vertical boards, the outer one at each corner overlapping)
    let rv = cfg.fdm_min(0.6, 1.0);
    let mut lin = vec![
        planks(px0, px1, pit_floor - 0.05, z0 + 0.4, py0, py0 + rv, true, 2.4, 0.3).mirror([0.0, 1.0, 0.0]).translate(
            0.0,
            2.0 * py0 + rv,
            0.0,
        ),
        planks(px0, px1, pit_floor - 0.05, z0 + 0.4, py1 - rv, py1, true, 2.4, 0.3),
    ];
    lin.extend([
        bx(px0, px0 + rv, py0, py1, pit_floor - 0.05, z0 + 0.4),
        bx(px1 - rv, px1, py0, py1, pit_floor - 0.05, z0 + 0.4),
    ]);
    // sill timbers along the long edges, the trestle feet stand on them
    lin.extend([
        bx(px0 - 1.0, px1 + 1.0, py0 - 2.4, py0 + rv, z0 - 0.05, z0 + 0.7),
        bx(px0 - 1.0, px1 + 1.0, py1 - rv, py1 + 2.4, z0 - 0.05, z0 + 0.7),
    ]);
    // ladder into the west end of the pit
    let lx = px0 + rv + 0.9;
    let rr = cfg.r_haft(0.5);
    let mut lad = [py0 + 2.4, py0 + 6.6]
        .into_iter()
        .map(|ly| rod(v(lx, ly, pit_floor), v(lx + 2.0, ly, z0 + 2.4), rr, cfg.seg(24)))
        .collect::<Vec<_>>();
    for f in linspace(0.2, 0.8, 3) {
        lad.push(rod(
            v(lx + 2.0 * f, py0 + 2.4, pit_floor + f * (z0 + 2.4 - pit_floor)),
            v(lx + 2.0 * f, py0 + 6.6, pit_floor + f * (z0 + 2.4 - pit_floor)),
            rr,
            cfg.seg(24),
        ));
    }
    // sawdust heap under the cut
    let dust = vec![
        sphere(1.0, cfg.seg(24)).scale(4.0, 2.8, 1.0).translate(-0.5, (py0 + py1) / 2.0, pit_floor),
        sphere(1.0, cfg.seg(24)).scale(2.4, 2.0, 0.8).translate(-4.0, (py0 + py1) / 2.0 + 1.0, pit_floor),
    ];
    parts.extend(lin);
    parts.extend(lad);
    parts.extend([&union(&dust) ^ &bx(px0, px1, py0, py1, pit_floor - 0.1, z0)]);
    // log on trestles over the pit, with the pit saw in its kerf
    let yc = (py0 + py1) / 2.0;
    let tz = z0 + 0.7 + 8.0;
    let trestles = [-13.5, -3.5].into_iter().map(|x| trestle(cfg, x, yc, 7.4, z0 + 0.7, tz)).collect::<Vec<_>>();
    let lr = 3.4;
    let log_ = log(cfg, -18.8, 5.0, yc, tz + lr - 0.3, lr, &mut rng, [-0.5, lr * 1.6]);
    let saw = pit_saw(cfg, -0.5, yc, pit_floor + 0.2, tz + 2.0 * lr + 10.0);
    parts.extend(trestles);
    parts.extend([log_, saw]);
    // frame: back wall (boards on a stone plinth), corner posts, front beam, side rails, knee braces
    let zb = slope(y1 - T);
    let plinth = z0 + 6.0;
    let bw = bx(x0, x1, y1 - T, y1, 0.0, zb);
    let tex = union(&[
        stone_texture(w, 0.0, plinth, &mut rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.15, 0.4], false, 0.0),
        clapboard_texture(w, plinth, zb, &mut rng, 3.0),
    ]);
    let bw = &bw + &(&tex.rotate(0.0, 0.0, 180.0).translate(0.0, y1, 0.0) ^ &bx(x0, x1, y1 - T, y1 + 2.0, -1.0, zb + 1.0));
    let p = 3.0;
    let mut posts = [x0 + p / 2.0, x1 - p / 2.0]
        .into_iter()
        .map(|x| bx(x - p / 2.0, x + p / 2.0, y0, y0 + p, z0 - 0.1, zf))
        .collect::<Vec<_>>();
    posts
        .extend([x0 + p / 2.0, x1 - p / 2.0].into_iter().map(|x| bx(x - p / 2.0, x + p / 2.0, y1 - T - p, y1 - T, z0 - 0.1, zb)));
    let beam = bx(x0, x1, y0, y0 + p, zf - 3.2, zf);
    // end tie beams from the front posts back to the wall, at the front beam's height
    let ties = [x0 + p / 2.0, x1 - p / 2.0]
        .into_iter()
        .map(|x| bx(x - p / 2.0, x + p / 2.0, y0, y1 - T, zf - 3.2, zf - 0.4))
        .collect::<Vec<_>>();
    let mut braces = Vec::new();
    let bl = 7.0 * 2.0_f64.sqrt();
    // front knee braces, post to beam
    for s in [-1.0, 1.0] {
        let mut br = bx(0.0, bl, y0, y0 + p, -0.8, 0.8).rotate(0.0, -45.0, 0.0);
        if s > 0.0 {
            br = br.mirror([1.0, 0.0, 0.0]);
        }
        braces.push(br.translate(s * (w / 2.0 - p), 0.0, zf - 10.0));
        // end knee braces, post to tie beam
        for [ya, sy] in [[y0 + p, 1.0], [y1 - T - p, -1.0]] {
            let bb =
                bx(0.0, bl, -0.8, 0.8, -0.8, 0.8).rotate(0.0, -45.0, 0.0).rotate(0.0, 0.0, if sy > 0.0 { 90.0 } else { -90.0 });
            braces.push(bb.translate(s * (w / 2.0 - p / 2.0), ya, zf - 10.0));
        }
    }
    let grain = if cfg.fdm {
        Vec::new()
    } else {
        [zf - 2.2, zf - 1.0].into_iter().map(|z| bx(x0, x1, y0 - 0.1, y0 + 0.15, z, z + 0.25)).collect::<Vec<_>>()
    };
    let frame = diff(&union(&[vec![bw], posts, vec![beam], ties, braces].concat()), &grain);
    let under =
        prism(&[[y0 - 10.0, -10.0], [y1 + 10.0, -10.0], [y1 + 10.0, slope(y1 + 10.0)], [y0 - 10.0, slope(y0 - 10.0)]], -big, big);
    parts.push(&frame ^ &under);
    // workbench and tools along the back wall, tool rail above
    let iy1 = y1 - T;
    let bz = z0 + 10.5;
    let (bx0, bx1, by0, by1) = (-17.5, 4.5, iy1 - 7.0, iy1 - 0.2);
    parts.extend([bench(cfg, bx0, bx1, by0, by1, z0, bz), bench_tools(cfg, bx0 + 1.5, by0, by1, bz)]);
    parts.push(wall_rack(cfg, -17.0, 2.0, iy1, z0 + 27.0));
    // shavings on the floor under the bench
    if !cfg.fdm {
        parts.extend((0..8).map(|_| ell(cfg, rng.uniform(-12.0, 0.0), rng.uniform(by0 - 3.0, by0 + 2.0), z0, 0.9, 0.6, 0.4, 12)));
    }
    // timber yard end: stickered plank stack, squared beams, boards leaning on the back wall
    let (stack, _) = plank_stack(cfg, 7.0, 18.0, -17.0, 2.0, z0, 3, &mut rng);
    parts.push(stack);
    parts.push(beams_pile(6.5, 18.5, 4.5, z0));
    for (k, x) in [8.5, 12.0, 15.5].into_iter().enumerate() {
        let lean = 14.0;
        let ztop = z0 + 24.0 - k as f64 * 1.5;
        let bd = bx(x - 1.6, x + 1.6, -0.8, 0.8, 0.0, ztop - z0).rotate(-lean, 0.0, 0.0);
        parts.push(
            &bd.translate(0.0, iy1 - 0.9 - (ztop - z0) * lean.to_radians().sin(), z0 - 0.3)
                ^ &bx(-big, big, -big, iy1, z0 - 0.3, big),
        );
    }
    // detail pass: treadle grindstone, a lantern under the front beam, a half-built cartwheel
    parts.extend([
        grindstone(cfg, 12.0, -19.0, z0),
        hanging_lantern(cfg, -8.0, y0 + p / 2.0, zf - 3.2),
        cartwheel(cfg, x0 + p / 2.0, y1 - T - p - 4.0, z0, 4.4),
    ]);
    let building = union(&parts);
    // roof: lean-to slab on the 45-degree plane, eaves overhang, shingle rows, locating rail
    let tv = T / 45.0_f64.to_radians().cos();
    let (ye0, ye1) = (y0 - 2.6, y1 + 1.0);
    let xe = w / 2.0 + 2.0;
    let sf = 0.9;
    let k = T * 0.5_f64.sqrt();
    let slab = prism(
        &[
            [ye0, slope(ye0) + sf],
            [ye0 + sf, slope(ye0) + sf],
            [ye1, slope(ye1)],
            [ye1 - k, slope(ye1) + k],
            [ye0, slope(ye0) + tv],
        ],
        -xe,
        xe,
    );
    let dir = v(0.0, 45.0_f64.to_radians().cos(), 45.0_f64.to_radians().sin());
    let n = v(0.0, -45.0_f64.to_radians().sin(), 45.0_f64.to_radians().cos());
    let gx = dir.cross(n);
    let rows = roof_rows(
        cfg,
        2.0 * xe,
        (ye1 - ye0) / 45.0_f64.to_radians().cos() - T,
        "shingle",
        &mut Rng::new((seed + 1) as u64),
        None,
    );
    let rows = slope_xf(&rows, v(0.0, ye0, slope(ye0) + tv), gx, dir, n);
    let rail = bx(x0 + p + 0.5, x1 - p - 0.5, y0 + p + CLEAR, y0 + p + CLEAR + 1.6, zf - 3.0, slope(y0 + p + 2.5) + 1.0);
    let rail = &rail
        ^ &prism(
            &[[y0 - 10.0, -10.0], [y1 + 10.0, -10.0], [y1 + 10.0, slope(y1 + 10.0) + tv], [y0 - 10.0, slope(y0 - 10.0) + tv]],
            -big,
            big,
        );
    // keep the rail clear of the end tie beams
    let rail = &rail
        - &union(
            &[x0 + p / 2.0, x1 - p / 2.0]
                .into_iter()
                .map(|x| bx(x - p / 2.0 - CLEAR, x + p / 2.0 + CLEAR, -big, big, -big, big))
                .collect::<Vec<_>>(),
        );
    let roof = union(&[slab, rows, rail]);
    Ok(Built { pieces: vec![("workshop", building), ("roof", roof)], info: Vec::new() })
}

/// Bark-covered log along X with sawn ends (growth rings) and, if kerf = (xk, depth), a saw kerf
/// cut down from the top from xk to the x1 end.
fn log(cfg: &Cfg, x0: f64, x1: f64, y: f64, zc: f64, r: f64, rng: &mut Rng, kerf: [f64; 2]) -> Manifold {
    let lg = cyl_x(y, zc, r, x0, x1, cfg.seg(48));
    let mut cuts = Vec::new();
    if !cfg.fdm {
        for a in linspace_open(0.0, 360.0, 12) {
            let a2 = a + rng.uniform(-6.0, 6.0);
            let g = bx(x0 + 0.8 + rng.uniform(0.0, 2.0), x1 - 0.8 - rng.uniform(0.0, 2.0), -0.17, 0.17, r - 0.3, r + 0.5);
            cuts.push(g.rotate(a2, 0.0, 0.0).translate(0.0, y, zc));
        }
        for xe in [x0, x1] {
            for rr in [r * 0.35, r * 0.7] {
                let ring = &cyl_x(y, zc, rr + 0.14, xe - 0.3, xe + 0.3, 40) - &cyl_x(y, zc, rr - 0.14, xe - 1.0, xe + 1.0, 40);
                cuts.push(ring);
            }
        }
    }
    let [xk, dep] = kerf;
    let kw = cfg.pick(0.6, 1.0);
    cuts.push(bx(xk, x1 + 1.0, y - kw / 2.0, y + kw / 2.0, zc + r - dep, zc + r + 1.0));
    diff(&lg, &cuts)
}

/// Sawyer's trestle (cross along Y): a squared top beam with a V notch and splayed legs at each end,
/// each pair joined by a stretcher.
fn trestle(cfg: &Cfg, x: f64, yc: f64, half: f64, z0: f64, ztop: f64) -> Manifold {
    let tb = cfg.fdm_min(1.6, 1.8);
    let beam = bx(x - 1.4, x + 1.4, yc - half, yc + half, ztop - tb * 1.4, ztop);
    let rl = cfg.r_haft(0.6);
    let mut legs = Vec::new();
    for s in [-1.0, 1.0] {
        let ye = yc + s * (half - 1.0);
        for dx in [-1.0, 1.0] {
            legs.push(rod(v(x + dx * 0.6, ye, ztop - tb), v(x + dx * 3.2, ye + s * 0.8, z0 - 0.2), rl, cfg.seg(24)));
        }
        legs.push(bx(x - 2.2, x + 2.2, ye - 0.5, ye + 0.5, z0 + 2.6, z0 + 3.6));
    }
    // chocks nailed on top to stop the log rolling
    let chocks = [-1.0, 1.0]
        .into_iter()
        .map(|s| prism(&[[yc + s * 2.7, ztop - 0.05], [yc + s * 4.5, ztop - 0.05], [yc + s * 4.5, ztop + 1.4]], x - 1.2, x + 1.2))
        .collect::<Vec<_>>();
    union(&[vec![beam], legs, chocks].concat())
}

/// Two-man pit saw standing upright in the kerf: a long tapered blade with a cross tiller handle
/// for the top sawyer and a box handle (the 'box') clamped on the bottom for the pit man.
fn pit_saw(cfg: &Cfg, x: f64, y: f64, z_bot: f64, z_top: f64) -> Manifold {
    let bt = cfg.fdm_min(0.6, 1.0);
    let mut blade = hull(&[
        bx(x - 2.0, x + 0.4, y - bt / 2.0, y + bt / 2.0, z_top - 2.0, z_top - 1.9),
        bx(x - 0.7, x + 0.3, y - bt / 2.0, y + bt / 2.0, z_bot + 1.6, z_bot + 1.7),
    ]);
    // notches along the leading (-x) edge, which tapers from 2.0 mm wide at the top to 0.7 at the bottom
    if !cfg.fdm {
        for z in arange(z_bot + 2.2, z_top - 3.0, 1.5) {
            let f = (z - z_bot - 1.6) / (z_top - 2.0 - z_bot - 1.6);
            let xe = x - 0.7 - 1.3 * f;
            blade = &blade - &bx(xe - 0.1, xe + 0.35, y - 1.0, y + 1.0, z, z + 0.7);
        }
    }
    let rh = cfg.r_haft(0.55);
    let tiller = vec![
        bx(x - 0.6, x + 0.6, y - 0.6, y + 0.6, z_top - 2.4, z_top + 0.4),
        rod(v(x - 0.1, y - 3.8, z_top + 0.1), v(x - 0.1, y + 3.8, z_top + 0.1), rh, cfg.seg(24)),
    ];
    let box_h = vec![
        bx(x - 0.8, x + 0.8, y - 0.8, y + 0.8, z_bot + 0.4, z_bot + 2.4),
        rod(v(x, y - 3.0, z_bot + 1.0), v(x, y + 3.0, z_bot + 1.0), rh, cfg.seg(24)),
    ];
    union(&[vec![blade], tiller, box_h].concat())
}

/// Joiner's workbench: thick plank top, four legs with low stretchers and a shelf, a leg vise with
/// its screw and tommy bar at the left end, and a planing stop.
fn bench(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, ztop: f64) -> Manifold {
    let tt = cfg.fdm_min(1.8, 2.0);
    let mut top = bx(x0, x1, y0, y1, ztop - tt, ztop);
    if !cfg.fdm {
        top = diff(
            &top,
            &arange(y0 + 2.4, y1 - 1.0, 2.4)
                .into_iter()
                .map(|y| bx(x0 - 1.0, x1 + 1.0, y, y + 0.3, ztop - 0.25, ztop + 1.0))
                .collect::<Vec<_>>(),
        );
    }
    let lw = 1.6;
    let legs = [x0 + 1.5, x1 - 1.5]
        .into_iter()
        .flat_map(|x| {
            [y0 + 1.3, y1 - 1.3]
                .into_iter()
                .map(move |y| bx(x - lw / 2.0, x + lw / 2.0, y - lw / 2.0, y + lw / 2.0, z0 - 0.3, ztop - tt + 0.05))
        })
        .collect::<Vec<_>>();
    let shelf = bx(x0 + 0.7, x1 - 0.7, y0 + 0.7, y1 - 0.7, z0 + 2.2, z0 + 2.2 + cfg.fdm_min(1.0, 1.2));
    // leg vise: a chop board in front of the left front leg, with a screw boss and tommy bar
    let vx = x0 + 1.5;
    let chop = bx(vx - 1.2, vx + 1.2, y0 - 1.2, y0 + 0.5, z0 + 3.4, ztop + 0.3);
    let screw = cyl_y(vx, ztop - 3.2, 0.8, y0 - 2.4, y0 - 1.2, 20);
    let bar = rod(v(vx - 2.2, y0 - 2.0, ztop - 3.2), v(vx + 2.2, y0 - 2.0, ztop - 3.2), cfg.r_haft(0.4), cfg.seg(24));
    let stop = bx(x1 - 4.0, x1 - 2.6, (y0 + y1) / 2.0 - 1.5, (y0 + y1) / 2.0 + 1.5, ztop - 0.1, ztop + 0.8);
    union(&[vec![top, shelf, chop, screw, bar, stop], legs].concat())
}

/// Tools laid on the bench: a jack plane, a mallet, two chisels and a set square.
fn bench_tools(cfg: &Cfg, x0: f64, y0: f64, y1: f64, ztop: f64) -> Manifold {
    let rh = cfg.r_haft(0.4);
    let ym = (y0 + y1) / 2.0;
    let plane = hull(&[
        bx(x0, x0 + 6.0, ym - 1.0, ym + 1.0, ztop - 0.05, ztop + 1.2),
        bx(x0 + 0.6, x0 + 5.4, ym - 0.9, ym + 0.9, ztop - 0.05, ztop + 1.7),
    ]);
    let tote = bx(x0 + 3.6, x0 + 4.6, ym - 0.4, ym + 0.4, ztop + 1.6, ztop + 3.0);
    let knob = ell(cfg, x0 + 1.4, ym, ztop + 2.0, 0.6, 0.6, 0.6, 12);
    let mx = x0 + 9.0;
    let mallet = vec![
        bx(mx - 1.2, mx + 1.2, y0 + 1.0, y0 + 3.4, ztop - 0.05, ztop + 2.2),
        rod(v(mx, y0 + 3.4, ztop + 1.0), v(mx + 1.0, y1 - 0.6, ztop + 0.6), rh, cfg.seg(24)),
    ];
    let mut chisels = Vec::new();
    for (k, cy) in [y1 - 1.6, y1 - 3.2].into_iter().enumerate() {
        let cx = x0 + 10.5 + k as f64 * 0.8;
        chisels.push(bx(cx, cx + 2.4, cy - 0.35, cy + 0.35, ztop - 0.05, ztop + cfg.fdm_min(0.5, 0.9)));
        chisels.push(rod(v(cx + 2.4, cy, ztop + 0.5), v(cx + 5.0, cy, ztop + 0.5), rh, cfg.seg(24)));
    }
    let sq = &bx(x0 + 16.5, x0 + 20.5, y0 + 0.8, y0 + 1.6, ztop - 0.05, ztop + cfg.fdm_min(0.5, 0.9))
        + &bx(x0 + 16.5, x0 + 17.3, y0 + 0.8, y0 + 4.5, ztop - 0.05, ztop + cfg.fdm_min(0.5, 0.9));
    union(&[vec![plane, tote, knob, sq], mallet, chisels].concat())
}

/// Tool rail on the back wall (inside face at y_wall, room at -y) with a bow saw, an auger and an adze
/// hanging from pegs.
fn wall_rack(cfg: &Cfg, x0: f64, x1: f64, y_wall: f64, z: f64) -> Manifold {
    let rh = cfg.r_haft(0.45);
    let rail = bx(x0, x1, y_wall - 1.0, y_wall + 0.1, z - 1.0, z + 0.6);
    let pegs = [x0 + 2.5, x0 + 10.0, x1 - 3.0]
        .into_iter()
        .map(|x| rod(v(x, y_wall - 0.9, z - 0.2), v(x, y_wall - 2.0, z + 0.3), rh, cfg.seg(24)))
        .collect::<Vec<_>>();
    // bow saw: an H frame of two arms and a stretcher, the blade across the bottom, hanging on the first peg
    let bx_ = x0 + 2.5;
    let yb = y_wall - 1.5;
    let saw = vec![
        rod(v(bx_ - 3.0, yb, z - 0.6), v(bx_ - 3.0, yb, z - 9.0), rh, cfg.seg(24)),
        rod(v(bx_ + 3.0, yb, z - 0.6), v(bx_ + 3.0, yb, z - 9.0), rh, cfg.seg(24)),
        rod(v(bx_ - 3.0, yb, z - 4.6), v(bx_ + 3.0, yb, z - 4.6), rh, cfg.seg(24)),
        bx(bx_ - 3.2, bx_ + 3.2, yb - cfg.fdm_min(0.3, 0.5), yb + cfg.fdm_min(0.3, 0.5), z - 9.0, z - 7.9),
        rod(v(bx_ - 3.0, yb, z - 0.6), v(bx_ + 3.0, yb, z - 0.6), rh, cfg.seg(24)),
    ];
    // auger: T handle and a long shank ending in a twisted bit
    let ax = x0 + 10.0;
    let mut aug = vec![
        rod(v(ax - 2.4, yb, z - 0.4), v(ax + 2.4, yb, z - 0.4), rh, cfg.seg(24)),
        rod(v(ax, yb, z - 0.4), v(ax, yb, z - 10.0), rh, cfg.seg(24)),
    ];
    aug.extend((0..4).map(|k| ell(cfg, ax, yb, z - 10.0 - 0.6 * k as f64, 0.55, 0.55, 0.4, 12)));
    // adze: haft down, head across at the bottom
    let dx = x1 - 3.0;
    let adz = vec![
        rod(v(dx, yb, z - 0.2), v(dx, yb, z - 9.0), rh, cfg.seg(24)),
        bx(dx - 0.7, dx + 2.6, yb - 0.5, yb + 0.5, z - 10.2, z - 8.6),
    ];
    union(&[vec![rail], pegs, saw, aug, adz].concat())
}

/// Stickered stack of sawn planks running along Y: each layer of boards sits on thin cross sticks so
/// the air can get through.
fn plank_stack(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, layers: i64, rng: &mut Rng) -> (Manifold, f64) {
    let mut parts = Vec::new();
    let mut z = z0;
    let th = cfg.fdm_min(1.2, 1.4);
    for _ in 0..layers {
        // sticks (bearers on the bottom)
        for yy in [y0 + 1.5, (y0 + y1) / 2.0, y1 - 1.5] {
            parts.push(bx(x0 - 0.3, x1 + 0.3, yy - 0.6, yy + 0.6, z - 0.05, z + 1.0));
        }
        z += 1.0;
        let mut x = x0;
        while x < x1 - 1.5 {
            let bw = rng.uniform(3.0, 4.6).min(x1 - x);
            // ragged ends would leave sub-1 mm steps in FDM
            let dy = if cfg.fdm { 0.0 } else { rng.uniform(-0.8, 0.8) };
            parts.push(bx(x + 0.15, x + bw - 0.15, y0 + dy, y1 + dy, z - 0.05, z + th));
            x += bw;
        }
        z += th;
    }
    (union(&parts), z)
}

/// Three adze-squared beams lying along X, two below and one on top.
fn beams_pile(x0: f64, x1: f64, y0: f64, z0: f64) -> Manifold {
    let s = 2.8;
    let b = vec![
        bx(x0, x1, y0, y0 + s, z0 - 0.05, z0 + s),
        bx(x0 + 1.0, x1 - 0.5, y0 + s + 0.2, y0 + 2.0 * s + 0.2, z0 - 0.05, z0 + s),
        bx(x0 + 2.0, x1 - 1.5, y0 + s / 2.0 + 0.1, y0 + 1.5 * s + 0.1, z0 + s - 0.05, z0 + 2.0 * s),
    ];
    union(&b)
}

/// Treadle grindstone: a stone wheel on an axle (axis along X) in a two-post frame over a small water
/// trough, with a crank linked down to a floor treadle.
fn grindstone(cfg: &Cfg, x: f64, y: f64, z0: f64) -> Manifold {
    let (r, tw) = (3.0, 1.6);
    let zc = z0 + 5.2;
    let rl = cfg.r_haft(0.5);
    let mut parts = vec![cyl_x(y, zc, r, x - tw / 2.0, x + tw / 2.0, cfg.seg(40))];
    // worn face and side rings
    if !cfg.fdm {
        parts[0] = diff(
            &parts[0],
            &[x - 0.35, x + 0.35]
                .into_iter()
                .map(|xs| {
                    &cyl_x(y, zc, r + 1.0, xs - 0.12, xs + 0.12, cfg.seg(48))
                        - &cyl_x(y, zc, r - 0.25, xs - 1.0, xs + 1.0, cfg.seg(48))
                })
                .collect::<Vec<_>>(),
        );
    }
    // axle
    parts.push(cyl_x(y, zc, cfg.r_haft(0.55), x - 3.2, x + 3.2, 16));
    for xp in [x - 2.4, x + 2.4] {
        parts.push(bx(xp - 0.6, xp + 0.6, y - 0.6, y + 0.6, z0 - 0.1, zc + 0.6));
        // foot
        parts.push(bx(xp - 0.6, xp + 0.6, y - 2.2, y + 2.2, z0 - 0.1, z0 + 1.0));
    }
    let w = cfg.fdm_min(0.7, 1.1);
    let tr = &bx(x - 1.6, x + 1.6, y - 1.7, y + 1.7, z0 - 0.1, z0 + 2.4)
        - &bx(x - 1.6 + w, x + 1.6 - w, y - 1.7 + w, y + 1.7 - w, z0 + 1.0, z0 + 3.0);
    parts.extend([tr, bx(x - 1.6 + w - 0.05, x + 1.6 - w + 0.05, y - 1.7 + w - 0.05, y + 1.7 - w + 0.05, z0 + 0.9, z0 + 1.7)]);
    let cx = x + 3.2;
    // crank arm
    parts.push(rod(v(cx, y, zc), v(cx, y + 1.4, zc - 0.8), rl, cfg.seg(24)));
    // link to the treadle
    parts.push(rod(v(cx, y + 1.4, zc - 0.8), v(cx, y + 1.4, z0 + 0.9), rl, cfg.seg(24)));
    let tt = cfg.fdm_min(0.8, 1.1);
    parts.push(hull(&[
        bx(cx - 0.6, cx + 0.6, y - 2.0, y - 1.4, z0 - 0.1, z0 - 0.1 + tt),
        bx(cx - 0.6, cx + 0.6, y + 1.0, y + 1.8, z0 + 0.6, z0 + 0.6 + tt),
    ]));
    union(&parts)
}

/// Lantern hung from the underside of the front beam on a hook and short cord.
fn hanging_lantern(cfg: &Cfg, x: f64, y: f64, z_beam: f64) -> Manifold {
    let zt = z_beam - 1.4;
    let rr = cfg.r_haft(0.4);
    let mut parts = vec![rod(v(x, y, z_beam + 0.3), v(x, y, zt), rr, cfg.seg(24))];
    let mut body = bx(x - 0.9, x + 0.9, y - 0.9, y + 0.9, zt - 3.2, zt - 0.6);
    if !cfg.fdm {
        // shallow pane recesses
        body = diff(
            &body,
            &[
                bx(x - 0.4, x + 0.4, y - 1.2, y - 0.65, zt - 2.8, zt - 1.0),
                bx(x - 0.4, x + 0.4, y + 0.65, y + 1.2, zt - 2.8, zt - 1.0),
                bx(x - 1.2, x - 0.65, y - 0.4, y + 0.4, zt - 2.8, zt - 1.0),
                bx(x + 0.65, x + 1.2, y - 0.4, y + 0.4, zt - 2.8, zt - 1.0),
            ],
        );
    }
    let ct = cfg.fdm_min(0.7, 1.1);
    parts.extend([
        body,
        hull(&[
            bx(x - 1.15, x + 1.15, y - 1.15, y + 1.15, zt - 0.65, zt - 0.65 + ct),
            bx(x - 0.3, x + 0.3, y - 0.3, y + 0.3, zt + 0.4, zt + 0.45),
        ]),
        hull(&[
            bx(x - 1.1, x + 1.1, y - 1.1, y + 1.1, zt - 3.3, zt - 3.15),
            bx(x - 0.5, x + 0.5, y - 0.5, y + 0.5, zt - 3.9, zt - 3.85),
        ]),
    ]);
    union(&parts)
}

/// Half-built cartwheel standing on edge (plane YZ) against a corner post: a felloe rim with six of
/// its eight spokes fitted, a turned hub with an axle hole, and two loose spokes on the floor.
fn cartwheel(cfg: &Cfg, x: f64, y: f64, z0: f64, r: f64) -> Manifold {
    let zc = z0 + r - 0.4;
    let tw = cfg.fdm_min(1.1, 1.3);
    let rim = &cyl_x(y, zc, r, x - tw / 2.0, x + tw / 2.0, cfg.seg(48))
        - &cyl_x(y, zc, r - cfg.fdm_min(0.8, 1.1), x - 2.0, x + 2.0, cfg.seg(48));
    let hub = &cyl_x(y, zc, 1.1, x - 1.0, x + 1.0, 24) - &cyl_x(y, zc, 0.4, x - 2.0, x + 2.0, 12);
    let sp = cfg.r_haft(0.45);
    let mut parts = vec![rim, hub];
    for k in 0..8 {
        if matches!(k, 3 | 4) {
            // two spokes still to fit
            continue;
        }
        let a = (22.5 + (45 * k) as f64).to_radians();
        parts.push(rod(
            v(x, y + 0.9 * a.cos(), zc + 0.9 * a.sin()),
            v(x, y + (r - 0.5) * a.cos(), zc + (r - 0.5) * a.sin()),
            sp,
            10,
        ));
    }
    for (k, dy) in [-2.0, -3.4].into_iter().enumerate() {
        parts.push(rod(
            v(x + 1.6 + 0.3 * k as f64, y + dy - 1.6, z0 + sp - 0.1),
            v(x + 2.2 + 0.3 * k as f64, y + dy + 1.6, z0 + sp - 0.1),
            sp,
            10,
        ));
    }
    union(&parts)
}

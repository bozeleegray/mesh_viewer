//! Overgrown Ruins (2x2). Pieces: base (one print; solid scenery).
use crate::geom::{v, M3, V3};
use crate::kits::forest::{crafts_plate, rock, small_toadstool};
use crate::kits::village::{
    arange, bx, chain, cyl, cyl_y, cylinder, diff, hull, place, prism_on, revolve, rod, sphere, union, G,
};
use crate::kits::village_organic::{bark_trunk, leaf};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;

/// moss plate height (top surface)
const PH: f64 = 2.0;
/// prism: (a, b, e) -> (a, -e, b)
const XZ: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(334);
    let hp = G - 0.2;
    // walls: corner tower stub, back wall with an arch, left wall falling away to the front
    let (stub, stub_tops) = block_wall(-22.5, -14.5, 14.5, 22.5, &(|_: f64| 22.0), &mut rng, "x", 3.2, 0.3, 1.2);
    let stub = union(&[stub, bx(-22.0, -15.0, 15.0, 22.0, PH, PH + 20.5)]);
    let back_prof = |x: f64| -> f64 {
        if x < 4.0 {
            28.0
        } else {
            (28.0 - (x - 4.0) * 1.6).max(5.0)
        }
    };
    let (back, back_tops) = block_wall(-15.0, 18.0, 19.0, 22.5, &back_prof, &mut rng, "x", 3.2, 0.3, 1.2);
    let (ax, az, ar0, ar1) = (-3.0, PH + 17.0, 5.5, 8.8);
    let back = diff(&back, &[union(&[bx(ax - ar0, ax + ar0, 18.0, 23.5, PH, az), cyl_y(ax, az, ar0, 18.0, 23.5, cfg.seg(48))])]);
    let back = union(&[vec![back], voussoirs(ax, az, ar0, ar1, 0.0, 180.0, 9, 19.0, 22.5, 0.3, 0.4)].concat());
    let left_prof = |y: f64| -> f64 { (3.0 + (y + 10.0) * 0.85).max(3.0) };
    let (left, left_tops) = block_wall(-10.0, 15.0, -22.5, -19.0, &left_prof, &mut rng, "y", 3.2, 0.3, 1.2);
    // free-standing broken arch, front right
    let (py0, py1) = (-16.6, -13.0);
    let (lp, lp_tops) = block_wall(4.4, 8.0, py0, py1, &(|_: f64| 19.6), &mut rng, "x", 3.2, 0.3, 0.0);
    let (rp, rp_tops) = block_wall(16.0, 19.6, py0, py1, &(|_: f64| 11.0), &mut rng, "x", 3.2, 0.3, 0.0);
    let zl = lp_tops.iter().copied().map(|[_, _, z]| z).fold(f64::NEG_INFINITY, f64::max);
    let impost = bx(4.0, 8.4, py0 - 0.4, py1 + 0.4, zl - 0.2, zl + 0.8);
    let half_arch = voussoirs(12.0, zl + 0.8, 4.0, 7.4, 180.0, 100.0, 4, py0, py1, 0.3, 0.2);
    let fallen = voussoirs(0.0, 0.0, 4.0, 7.4, 0.0, 20.0, 1, -1.8, 1.8, 0.3, 0.0)[0].clone();
    let fallen = fallen.translate(-5.6, 0.0, 0.0).rotate(90.0, 0.0, 0.0).rotate(0.0, 0.0, 35.0).translate(19.0, -21.0, PH + 1.4);
    let walls = union(&[vec![stub, back, left, lp, rp, impost, fallen], half_arch].concat());
    let tops =
        [stub_tops, back_tops, left_tops.iter().copied().map(|[u_, v_, z]| [v_, u_, z]).collect::<Vec<_>>(), lp_tops, rp_tops]
            .concat();
    // flagstone floor with missing flags
    let (mut flags, mut holes) = (Vec::new(), Vec::new());
    for fx in arange(-18.4, 16.0, 5.2) {
        for fy in arange(-11.6, 18.0, 5.2) {
            if rng.unit() < 0.16 && !((-15.0 < fx && fx < -4.0) && (-9.0 < fy && fy < 3.0)) {
                holes.push([fx + 2.3, fy + 2.3]);
                continue;
            }
            let zt = PH + 0.5 + rng.uniform(0.0, 0.4);
            flags.push(bx(fx + 0.3, fx + 4.9, fy + 0.3, (fy + 4.9).min(18.7), PH - 0.3, zt));
        }
    }
    let floor = union(&flags);
    // statue: plinth with broken feet, fallen torso, rolled head
    let (px, py) = (-10.0, -3.0);
    let plinth = hull(&[bx(-4.0, 4.0, -4.0, 4.0, PH - 0.3, PH + 4.0), bx(-3.4, 3.4, -3.4, 3.4, PH + 4.6, PH + 4.61)]);
    let plinth = diff(&plinth, &[bx(-2.6, 2.6, -5.0, -3.6, PH + 1.0, PH + 3.4)]);
    let stump = cyl(0.0, 0.0, 0.0, 1.0, 6.0, cfg.seg(32)).scale(3.0, 2.2, 1.0).translate(0.0, 0.3, PH + 4.5);
    let stump = &stump ^ &bx(-10.0, 10.0, -10.0, 10.0, -20.0, 0.0).rotate(20.0, 0.0, 10.0).translate(0.0, 0.0, PH + 7.6);
    let toes = [-1.0, 1.0]
        .into_iter()
        .map(|s| sphere(1.0, cfg.seg(16)).scale(0.9, 1.4, 0.7).translate(s * 1.1, -2.3, PH + 4.8))
        .collect::<Vec<_>>();
    let statue_base = union(&[vec![plinth, stump], toes].concat()).translate(px, py, 0.0);
    let bust = statue_torso(cfg);
    let torso = place(&bust, M3([v(0.0, -1.0, 0.0), v(0.0, 0.0, -1.0), v(1.0, 0.0, 0.0)]), V3::splat(0.0))
        .rotate(12.0, 0.0, 0.0)
        .translate(-4.6, -4.0, PH + 0.6 + 2.0);
    let head = statue_head(cfg).rotate(0.0, 70.0, 0.0).rotate(0.0, 0.0, -25.0).translate(13.6, 6.0, PH + 2.6);
    // tree on the tower stub, roots pouring down its faces
    let (tx, ty, tz) = (-18.5, 18.5, PH + 20.6);
    let trunk = bark_trunk(
        cfg,
        tx,
        ty,
        tz - 1.0,
        tz + 14.0,
        &(|z: f64| 2.6 + 1.8 * (-(z - tz) / 3.0).exp()),
        &mut rng,
        9,
        Some([tz + 0.5, tz + 12.0]),
    );
    let rr = vec![1.5, 1.3, 1.15, 1.0, 0.9, cfg.r_haft(0.7)];
    let roots = vec![
        chain(
            &[
                v(tx + 2.4, ty - 1.0, tz + 1.2),
                v(-14.0, 17.6, tz - 1.0),
                v(-13.9, 16.8, tz - 8.0),
                v(-13.8, 17.8, tz - 14.0),
                v(-13.8, 16.6, PH + 1.2),
                v(-11.0, 15.2, PH + 0.3),
            ],
            &rr,
            cfg.seg(20),
        ),
        chain(
            &[
                v(tx - 0.4, ty - 2.3, tz + 1.2),
                v(-19.4, 13.9, tz - 1.4),
                v(-20.2, 13.9, tz - 7.0),
                v(-19.0, 13.9, tz - 13.0),
                v(-19.8, 13.9, PH + 1.4),
                v(-20.6, 11.0, PH + 0.3),
            ],
            &rr,
            cfg.seg(20),
        ),
        chain(
            &[
                v(tx + 1.6, ty - 1.8, tz + 1.0),
                v(-16.0, 13.9, tz - 2.0),
                v(-15.4, 13.9, tz - 9.5),
                v(-16.6, 13.9, PH + 4.0),
                v(-16.4, 13.0, PH + 0.6),
                v(-15.0, 10.6, PH + 0.3),
            ],
            &rr,
            cfg.seg(20),
        ),
        chain(
            &[
                v(tx - 2.2, ty + 0.4, tz + 1.0),
                v(-23.1, 19.6, tz - 2.0),
                v(-23.1, 18.6, tz - 10.0),
                v(-23.1, 20.0, PH + 3.0),
                v(-23.6, 21.4, PH + 0.3),
            ],
            &rr[..5],
            cfg.seg(20),
        ),
        chain(
            &[v(tx + 1.0, ty + 2.0, tz + 1.0), v(-15.0, 21.2, tz + 0.2), v(-10.0, 20.75, PH + 25.6), v(-6.0, 20.75, PH + 26.4)],
            &[1.3, 1.1, 0.9, cfg.r_haft(0.7)],
            cfg.seg(20),
        ),
    ];
    let mut crown: Vec<Manifold> = Vec::new();
    let zb = tz + 12.5;
    for (tip, yaw) in [
        ([-10.5, 12.5, tz + 21.0], -40.0),
        ([-21.0, 10.5, tz + 19.0], 200.0),
        ([-12.5, 21.0, tz + 22.0], 70.0),
        ([-19.0, 20.5, tz + 24.0], 150.0),
        ([-16.0, 16.0, tz + 25.5], 0.0),
        ([-20.5, 14.5, tz + 21.5], 180.0),
    ] {
        let mid = [(tx + tip[0]) / 2.0, (ty + tip[1]) / 2.0, zb + (tip[2] - zb) * 0.55];
        crown.push(chain(&[v(tx, ty, zb), V3(mid), V3(tip)], &[1.8, 1.2, cfg.r_haft(0.6)], cfg.seg(16)));
        for k in 0..9 {
            let off = v(rng.uniform(-1.2, 1.2), rng.uniform(-1.2, 1.2), rng.uniform(-1.0, 0.8));
            crown.push(leaf(
                cfg,
                V3(tip) + off,
                yaw + k as f64 * 40.0 + rng.uniform(-15.0, 15.0),
                rng.uniform(22.0, 42.0),
                rng.uniform(2.0, 2.9),
            ));
        }
        for k in 0..5 {
            crown.push(leaf(
                cfg,
                V3(mid),
                yaw + 72.0 * k as f64 + rng.uniform(-20.0, 20.0),
                rng.uniform(28.0, 40.0),
                rng.uniform(1.9, 2.4),
            ));
        }
    }
    // vines, moss cushions, rubble
    let mut vines: Vec<Manifold> = Vec::new();
    let mut vp: Vec<V3> = Vec::new();
    let (mut x, mut z) = (7.0, PH);
    while z < PH + back_prof(x) - 2.5 {
        vp.push(v(x, 19.0 - 0.3, z));
        z += 2.2;
        x += rng.uniform(-0.6, 1.2);
    }
    if vp.len() > 3 {
        vines.push(vine(cfg, &vp, &mut rng, -90.0, 2));
    }
    let vp = (0..11).map(|k| v(-9.6 + 0.8 * (k as f64 * 0.9).sin(), 19.0 - 0.3, PH + 0.5 + 2.2 * k as f64)).collect::<Vec<_>>();
    vines.push(vine(cfg, &vp, &mut rng, -90.0, 2));
    // vine axis 0.3 mm off the pier end face (x 4.4), not 0.5: a vine just touching the face leaves
    // non-manifold edges (#508, #511)
    let vp = (0..9).map(|k| v(4.4 - 0.3, -14.8 + 1.0 * (k as f64 * 1.1).sin(), PH + 0.5 + 2.1 * k as f64)).collect::<Vec<_>>();
    vines.push(vine(cfg, &vp, &mut rng, 180.0, 2));
    let vp = (0..6)
        .map(|k| {
            v(
                -19.0 + 0.3,
                -6.0 + 3.0 * k as f64 + 0.8 * (k as f64).sin(),
                PH + 0.5 + (1.8 * k as f64).min(left_prof(-6.0 + 3.0 * k as f64) - 1.0),
            )
        })
        .collect::<Vec<_>>();
    vines.push(vine(cfg, &vp, &mut rng, 0.0, 2));
    let mut moss: Vec<Manifold> = Vec::new();
    for [u_, v_, z] in tops.iter().copied() {
        if rng.unit() < 0.45 && !((u_ - tx).hypot(v_ - ty) < 5.0) {
            moss.push(sphere(1.0, cfg.seg(16)).scale(rng.uniform(1.4, 2.0), 1.3, 1.0).translate(u_, v_, z - 0.3));
        }
    }
    let mut rubble: Vec<Manifold> = Vec::new();
    for [x_, y_, s_] in [
        [14.0, 16.0, 1.6],
        [16.5, 15.0, 1.2],
        [-17.0, -12.0, 1.5],
        [-15.6, -14.2, 1.1],
        [21.6, -10.5, 1.6],
        [12.0, -19.6, 1.3],
        [22.0, -18.0, 1.0],
        [1.0, 16.4, 1.0],
    ] {
        rubble.push({
            let yaw_a = rng.uniform(0.0, 180.0);
            rock(cfg, x_, y_, PH - 0.4, s_ * 1.3, s_, s_ * 1.2 + 0.4, &mut rng, yaw_a)
        });
    }
    let hole_moss = holes
        .iter()
        .copied()
        .map(|[hx, hy]| sphere(1.0, cfg.seg(16)).scale(2.0, 2.0, 1.0).translate(hx, hy, PH - 0.3))
        .collect::<Vec<_>>();
    let shrooms = vec![
        small_toadstool(cfg, -22.4, -16.0, PH - 0.2, 2.2, 1.5),
        small_toadstool(cfg, -21.0, -18.0, PH - 0.2, 1.5, 1.1),
        small_toadstool(cfg, 22.0, 14.0, PH - 0.2, 2.4, 1.6),
        small_toadstool(cfg, 8.6, -20.6, PH - 0.2, 1.6, 1.1),
    ];
    let plate = crafts_plate(
        cfg,
        hp,
        hp,
        &mut rng,
        &[],
        &[[-19.0, 16.4, -12.0, 19.0], [-23.0, 18.5, 14.0, 23.0], [-23.0, -18.5, -10.5, 15.0], [3.8, 20.2, -17.2, -12.4]],
        30.0,
        20.0,
    );
    let base = union(
        &[vec![plate, walls, floor, statue_base, torso, head, trunk], roots, crown, vines, moss, rubble, hole_moss, shrooms]
            .concat(),
    );
    let hx_ = G - 0.05;
    Ok(Built { pieces: vec![("base", &base ^ &bx(-hx_, hx_, -hx_, hx_, -1.0, 200.0))], info: Vec::new() })
}

/// Ruined ashlar wall from u0 to u1 along the wall (X if along == 'x', else Y) and v0..v1 through it,
/// built course by course with blocks 4-7 mm long (alternate courses offset), joints gap wide and
/// gap / 2 deep on both faces. prof(u) is the broken top height above PH at u. Returns (wall, tops):
/// tops lists (u_mid, v_mid, z_top) of the blocks that end a column, for moss and debris.
fn block_wall(
    u0: f64,
    u1: f64,
    v0: f64,
    v1: f64,
    prof: &dyn Fn(f64) -> f64,
    rng: &mut Rng,
    along: &str,
    course: f64,
    gap: f64,
    jitter: f64,
) -> (Manifold, Vec<[f64; 3]>) {
    let mk = |a: f64, b: f64, c: f64, d: f64, z0: f64, z1: f64| -> Manifold {
        if along == "x" {
            bx(a, b, c, d, z0, z1)
        } else {
            bx(c, d, a, b, z0, z1)
        }
    };
    let (mut parts, mut tops) = (Vec::new(), Vec::new());
    let mut k = 0;
    let mut z0 = PH - 0.3;
    while z0 < PH + 60.0 {
        let z1 = z0 + course;
        let mut u_ = u0 - (if i64::rem_euclid(k, 2) != 0 { rng.uniform(1.0, 3.0) } else { 0.0 });
        let mut any_block = false;
        while u_ < u1 {
            let l = rng.uniform(4.0, 7.0);
            let (a, b) = (u_.max(u0), (u_ + l).min(u1));
            u_ += l;
            if b - a < 1.2 {
                continue;
            }
            let top = PH + prof((a + b) / 2.0) + (if jitter != 0.0 { rng.uniform(-jitter, jitter) } else { 0.0 });
            if z0 >= top - 1.0 {
                continue;
            }
            let zt = z1.min(top);
            any_block = true;
            let g = gap / 2.0;
            parts.push(mk(a + g, b - g, v0, v1, z0 + (if k != 0 { g } else { 0.0 }), zt - g));
            parts.push(mk(a, b, v0 + g, v1 - g, z0 - (if k != 0 { gap } else { 0.0 }), zt - g));
            if zt < z1 || z1 + 1.0 >= PH + prof((a + b) / 2.0) + jitter {
                tops.push([(a + b) / 2.0, (v0 + v1) / 2.0, zt - g]);
            }
        }
        if !any_block {
            break;
        }
        z0 = z1;
        k += 1;
    }
    (union(&parts), tops)
}

/// Arch stones between radii r0 and r1 round (cx_, zc) in the XZ plane, from angle a0 to a1 (degrees),
/// n stones with gap-wide joints, standing `proud` out of both faces of the wall y0..y1.
fn voussoirs(
    cx: f64,
    zc: f64,
    r0: f64,
    r1: f64,
    a0: f64,
    a1: f64,
    n: i64,
    y0: f64,
    y1: f64,
    gap: f64,
    proud: f64,
) -> Vec<Manifold> {
    let mut out: Vec<Manifold> = Vec::new();
    let da = (a1 - a0) / n as f64;
    let gd = (gap / ((r0 + r1) / 2.0)).to_degrees() / 2.0;
    for k in 0..n {
        let aa = vec![(a0 + k as f64 * da + gd).to_radians(), (a0 + (k as f64 + 1.0) * da - gd).to_radians()];
        let poly = vec![
            [cx + r0 * aa[0].cos(), zc + r0 * aa[0].sin()],
            [cx + r1 * aa[0].cos(), zc + r1 * aa[0].sin()],
            [cx + r1 * aa[1].cos(), zc + r1 * aa[1].sin()],
            [cx + r0 * aa[1].cos(), zc + r0 * aa[1].sin()],
        ];
        out.push(prism_on(&poly, -(y1 + proud), -(y0 - proud), XZ, V3::splat(0.0)));
    }
    out
}

/// Fallen statue torso, built standing (front -Y, broken waist at z = 0): a robed body with folds and a
/// belt, sloping shoulders, arms folded with the hands clasped on a carved leaf, a broken neck stub.
fn statue_torso(cfg: &Cfg) -> Manifold {
    let sg = cfg.seg(24);
    let levels = vec![[0.0, 3.0, 2.3], [4.0, 3.2, 2.3], [8.0, 3.7, 2.4], [11.4, 4.4, 2.5], [13.2, 4.0, 2.3]];
    let sl = levels.iter().copied().map(|[z, a, b]| sphere(1.0, sg).scale(a, b, 0.7).translate(0.0, 0.0, z)).collect::<Vec<_>>();
    let body = &union(&sl.windows(2).map(|w| (&w[0], &w[1])).map(|(p, q)| hull(&[p.clone(), q.clone()])).collect::<Vec<_>>())
        ^ &bx(-10.0, 10.0, -10.0, 10.0, 0.0, 20.0);
    let mut parts = vec![body];
    parts.push(
        cyl(0.0, 0.0, 0.0, 1.0, 1.0, cfg.seg(32)).scale(cfg.pick(3.55, 3.8), cfg.pick(2.6, 2.85), 1.0).translate(0.0, 0.0, 4.0),
    );
    for k in [-2.0, -1.0, 0.0, 1.0, 2.0] {
        let x = k * 1.15;
        let yf = -2.3 * f64::max(1.0 - f64::powi(x / 3.1, 2), 0.0).sqrt() + cfg.pick(0.05, -0.3);
        parts.push(chain(
            &[v(x * 0.95, yf, 0.3), v(x * 1.0, yf, 2.0), v(x * 1.05, yf - 0.05, 3.7)],
            &[cfg.r_haft(0.45)],
            cfg.seg(10),
        ));
    }
    for s in [-1.0, 1.0] {
        parts.push(chain(&[v(s * 3.9, 0.2, 12.2), v(s * 4.3, -0.5, 7.6)], &[1.3, 1.15], cfg.seg(16)));
        parts.push(chain(&[v(s * 4.3, -0.5, 7.6), v(s * 1.3, -2.6, 9.0)], &[1.15, 1.05], cfg.seg(16)));
        parts.push(sphere(1.1, cfg.seg(16)).translate(s * 0.9, -2.9, 9.3));
    }
    let leaf = cylinder(1.1, 1.0, 1.0, cfg.seg(24)).rotate(-90.0, 0.0, 0.0).scale(1.5, 1.0, 2.6).translate(0.0, -3.9, 11.6);
    let rib = rod(v(0.0, -3.95, 9.4), v(0.0, -3.95, 13.8), cfg.r_haft(0.4), cfg.seg(10));
    let neck = cyl(0.0, 0.2, 13.0, 1.5, 1.4, cfg.seg(20));
    let hood = sphere(1.0, sg).scale(3.4, 1.6, 1.4).translate(0.0, 1.2, 12.6);
    union(&[parts, vec![leaf, rib, neck, hood]].concat())
}

/// Hooded statue head, built upright facing -Y: face with brow, nose and closed eyes, a cowl with a
/// rolled rim round the face opening, and a broken neck stub.
fn statue_head(cfg: &Cfg) -> Manifold {
    let sg = cfg.seg(24);
    let face = sphere(2.3, sg).scale(1.0, 1.05, 1.15);
    let hood = &sphere(1.0, sg).scale(3.0, 3.1, 3.4).translate(0.0, 0.6, 0.5) - &cyl_y(0.0, -0.2, 2.25, -6.0, -0.6, cfg.seg(32));
    let rim = revolve(&CrossSection::circle(0.6, cfg.seg(12) as i32).translate(2.5, 0.0), cfg.seg(32))
        .rotate(90.0, 0.0, 0.0)
        .translate(0.0, -1.45, -0.2);
    let nose = rod(v(0.0, -2.3, 0.3), v(0.0, -2.75, -0.7), 0.5, cfg.seg(12));
    let brow = chain(&[v(-1.2, -1.95, 0.75), v(0.0, -2.3, 0.85), v(1.2, -1.95, 0.75)], &[cfg.r_haft(0.42)], cfg.seg(10));
    let eyes = [-1.0, 1.0]
        .into_iter()
        .map(|s| sphere(0.45, cfg.seg(12)).scale(1.3, 1.0, 0.8).translate(s * 0.8, -2.15, 0.15))
        .collect::<Vec<_>>();
    let neck = cyl(0.0, 0.3, -3.8, 1.5, 1.8, cfg.seg(20));
    let mouth = bx(-0.6, 0.6, -3.0, -2.0, -1.35, -1.05);
    diff(&union(&[vec![face, hood, rim, nose, brow, neck], eyes].concat()), &[mouth])
}

/// Climbing vine through pts with leaves (square-edged plates pitched 30-40 degrees) at every second
/// point, alternating side to side round side_yaw (the direction the wall faces).
fn vine(cfg: &Cfg, pts: &[V3], rng: &mut Rng, side_yaw: f64, every: usize) -> Manifold {
    let vr = cfg.r_haft(0.5);
    let mut parts = vec![chain(pts, &[vr], cfg.seg(10))];
    for k in (1..pts.len()).step_by(every) {
        let yaw = side_yaw + (if k % 4 == 1 { 40.0 } else { -40.0 }) + rng.uniform(-10.0, 10.0);
        parts.push(leaf(cfg, pts[k], yaw, rng.uniform(30.0, 40.0), rng.uniform(1.4, 1.8)));
    }
    union(&parts)
}

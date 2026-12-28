//! NOT BUILT: the draft of Assassin (`assassin`) from `python3 dnd-models/port.py draft assassin`, parked outside
//! `src/models` so `build.rs` does not compile it. Step 1 of the detail pass (#2091). The TODO lines name what is still
//! to be ported; see the pull request. Move this file to `src/models/assassin.rs` when it compiles.
//! Assassin (#1100), Medium, 25 mm base: a hooded killer crouched astride the ridge of a tiled roof, a light crossbow
//! levelled at someone in the street below, a poisoned shortsword held up and back in the other hand.
use crate::bases::base_dims;
use crate::geom::{M3, UP, V3, basis, linspace, modulo, v};
use crate::kits::bandit::head_ops;
use crate::kits::common::arange;
use crate::kits::pose::Pose;
use crate::kits::undead::{even, spline};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring, Sphere, Tube, rod};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const CH: V3 = V3::splat(5.1);
const CHW: V3 = V3::splat(1.9);
/* TODO class: an `impl Prim`, or a function that returns `Func`
class Sheet(Func):
    """Cloth: a surface given as a dense grid of points (n, m, 3), thickened to t with a round rim."""

    def __init__(self, S, t):
        P = np.asarray(S, float).reshape(-1, 3)
        self.tree, self.h, m = (cKDTree(P), 0.5 * t, 0.5 * t + 0.6)
        super().__init__(self._d, P.min(0) - m, P.max(0) + m)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        d = self.tree.query(q, distance_upper_bound=self.h + 1.2, workers=-1)[0]
        return (np.minimum(d, self.h + 1.2) - self.h).reshape(X.shape)
*/
/// TODO: what it makes.
fn pose(h: f64) {
    let s = 1.04;
    // sole height on the tiles
    /* TODO No name RIDGE
    foot = lambda x: H + RIDGE - SLOPE * (abs(x) + 0.55) + 0.14 */
    /* TODO No call foot
    p = {'scale': s, 'pelvis': (0.0, 1.7, H + 13.6), 'pelvis_rot': (16, 0, -8), 'chest_rot': (12, 0, 14), 'head_rot': (-26, 2, -10), 'ankle': {1: (3.3, -4.6, foot(3.3) + 1.25 * s), -1: (-3.6, 3.4, foot(3.6) + 1.25 * s)}, 'toe': {1: (0.22, -1.0, 0), -1: (-0.5, -0.9, 0)}, 'knee_pole': {1: (0.75, -1.0, 0.3), -1: (-0.9, -0.9, 0.2)}, 'hand': {1: (4.3, -6.0, H + 17.6), -1: (-7.9, 0.4, H + 25.4)}, 'elbow_pole': {1: (0.9, 0.3, -0.7), -1: (-0.8, 0.7, -0.6)}} */
    /* TODO DictComp {sx: p['ankle'][sx][2] - 1.25 * s for sx in (-1, 1)}
    return (p, {sx: p['ankle'][sx][2] - 1.25 * s for sx in (-1, 1)})
    */
    todo!()
}

/// Light crossbow: wrist of the stock at c, bolt along a.
fn crossbow(cfg: &Cfg, f: &mut Field, c: V3, a: V3, s: f64) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let a = a.unit();
    let sd = a.cross(UP).unit();
    let u = sd.cross(a);
    let m = M3([sd, u, a]);
    let at = |x: f64, y: f64, z: f64| c + (a * x + u * y + sd * z) * s;
    f.add(
        Tube::new(
            &spline(&[at(-2.3, -0.55, 0.0), at(-1.2, -0.1, 0.0), at(0.3, 0.3, 0.0), at(2.0, 0.6, 0.0)], 4),
            &[&[0.62 * s; 4][..], &[0.5 * s; 5], &[0.5 * s; 4]].concat(),
            false,
        ),
        0.05,
    );
    // butt
    f.add(Cuboid(at(-2.35, -0.55, 0.0), v(0.42, 0.85, 0.35) * s, 0.2 * s, m), 0.25);
    // tiller
    f.add(Cuboid(at(2.9, 0.72, 0.0), v(0.46, 0.5, 2.3) * s, 0.12 * s, m), 0.1);
    if !cfg.fdm {
        // bolt groove
        f.sub(rod(at(1.6, 1.3, 0.0), at(5.4, 1.3, 0.0), 0.16 * s), 0.03);
    }
    for x in [1.0, 4.6] {
        f.add(Cuboid(at(x, 0.72, 0.0), v(0.56, 0.6, 0.18) * s, 0.06 * s, m), 0.04);
    }
    // bow: thick at the tiller, thinner to the nocks, recurved tips
    let prof = [(0.0, 4.95), (1.2, 4.85), (2.4, 4.35), (3.3, 3.75), (3.75, 3.75)];
    for z in [-1.0, 1.0] {
        let qs = spline(&prof.iter().copied().map(|(w, x)| at(x, 0.75, z * w)).collect::<Vec<_>>(), 4);
        /* TODO No float wanted: np.linspace(fp(0.46, 0.6), fp(0.34, 0.55), len(Q)) is ('L', 'F')
        r = np.linspace(fp(0.46, 0.6), fp(0.34, 0.55), len(Q)) * s */
        for o in [-0.17, 0.17] {
            f.add(
                Tube::new(
                    &qs.iter()
                        .copied()
                        .enumerate()
                        .map(|(i, q)| q + u * o * s * (1.0 - 0.6 * i as f64 / qs.len() as f64))
                        .collect::<Vec<_>>(),
                    &r,
                    false,
                ),
                0.08,
            );
        }
        f.add(Sphere(qs[qs.len() - 1], fp(0.36, 0.55) * s), 0.04);
        // string
        f.add(even(&[qs[qs.len() - 3], at(1.35, 1.12, 0.0)], fp(0.29, 0.5) * s), 0.04);
    }
    for x in [4.55, 5.0, 5.4] {
        // lashing
        f.add(Cuboid(at(x, 0.74, 0.0), v(0.6, 0.66, 0.11) * s, 0.05, m), 0.04);
    }
    // nut
    f.add(rod(at(1.35, 1.0, -0.42), at(1.35, 1.0, 0.42), fp(0.34, 0.5) * s), 0.05);
    // bolt
    f.add(rod(at(1.5, 1.32, 0.0), at(5.9, 1.32, 0.0), fp(0.31, 0.5) * s), 0.03);
    f.add(Cone(at(5.7, 1.32, 0.0), at(6.9, 1.32, 0.0), fp(0.42, 0.52) * s, fp(0.1, 0.45) * s), 0.04);
    // fletching
    /* TODO No call Blade
    f.add(Blade([at(1.6, 1.55), at(2.7, 1.45)], [0.42 * s, 0.15 * s], fp(0.4, 0.9), sd), k=0.04) */
    // stirrup
    f.add(
        even(
            &linspace(0.0, PI, 11).map(|t: f64| at(5.1 + 1.25 * t.sin(), 0.45, 0.85 * t.cos())).collect::<Vec<_>>(),
            fp(0.31, 0.52) * s,
        ),
        0.05,
    );
    // trigger bar
    f.add(even(&spline(&[at(1.0, 0.1, 0.0), at(0.2, -0.75, 0.0), at(-0.9, -1.0, 0.0)], 4), fp(0.31, 0.52) * s), 0.05);
    /* TODO unhashable type: 'list'
    return (at, u, sd)
    */
    todo!()
}

/// Leaf-pointed shortsword: grip centre c, blade along ax, flat: normal of the blade.
fn shortsword(cfg: &Cfg, f: &mut Field, c: V3, ax: V3, flat: V3, l: f64) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let ax = ax.unit();
    let ns = (flat - ax * flat.dot(ax)).unit();
    let w = ns.cross(ax);
    f.add(rod(c - ax * 1.25, c + ax * 1.2, cfg.r_haft(0.42)), 0.0);
    for t in arange(-1.0, 1.05, fp(0.34, 0.7)) {
        f.add(Ring(c + ax * t, (ax + w * 0.2).unit(), cfg.r_haft(0.42), fp(0.1, 0.12)), 0.04);
    }
    f.add(Sphere(c - ax * 1.6, 0.68), 0.08);
    f.add(Ring(c - ax * 1.6, ns.unit(), 0.55, 0.2), 0.05);
    let g = c + ax * 1.35;
    f.add(
        even(&spline(&[g - w * 1.75 + ax * 0.45, g - w * 0.9, g, g + w * 0.9, g + w * 1.75 + ax * 0.45], 3), fp(0.34, 0.5)),
        0.08,
    );
    for sg in [-1.0, 1.0] {
        f.add(Sphere(g + w * sg * 1.75 + ax * 0.45, fp(0.42, 0.56)), 0.05);
    }
    let p = [g, g + ax * l * 0.3, g + ax * l * 0.62, g + ax * l * 0.8, g + ax * l * 0.93, g + ax * l];
    let t = fp(0.72, 1.15);
    /* TODO No call Blade
    f.add(Blade(p, [0.72, 0.68, 0.78, 0.74, fp(0.42, 0.6), fp(0.06, 0.52)], t, n), k=0.05) */
    for sg in [-1.0, 1.0] {
        if !cfg.fdm {
            // fuller
            f.sub(rod(g + ax * 0.5 + ns * sg * (0.5 * t + 0.1), g + ax * l * 0.68 + ns * sg * (0.5 * t + 0.1), 0.24), 0.05);
        }
        // poison running to the hilt
        for (x, o, r) in [(0.86, 0.1, 0.3), (0.6, -0.38, 0.26), (0.42, 0.3, 0.3), (0.2, -0.2, 0.26)] {
            let q = g + ax * l * x + w * o + ns * sg * (0.5 * t - 0.05);
            f.add(Cone(q, q - ax * 0.9, 0.13, r), 0.06);
        }
    }
}

/// TODO: what it makes.
fn roof_height(ax: V3) {
    /* TODO name RIDGE
    return RIDGE - SLOPE * ax
    */
    todo!()
}

/// Tiled roof with its ridge along Y, cut to a round brick wall of radius Rw.
fn roof_ops(cfg: &Cfg, h: f64, rw: M3, seed: f64) -> f64 {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let mut rng = Rng::new(SEED);
    let jit = rng.uniforms(-0.07, 0.07, 512);
    // tile gauge and width
    let (pr, pc) = (2.35, 2.15);
    let tiles = |xx: f64, yy: f64| {
        let vs = xx.abs() - 0.6;
        /* TODO No float wanted: XX > 0 is B
        side = (XX > 0) * 137 */
        let r0 = (vs / pr).floor();
        let best = V3::splat(0.0);
        // each tile lies over the head of the one below: take the higher of the two
        for k in [0, 1] {
            let rs = r0 - k as f64;
            let c = yy / pc + 0.5 * modulo(rs, 2.0);
            let i = c.floor();
            let a = 2.0 * (c - i) - 1.0;
            let b = (vs / pr - rs) / 1.42;
            let lim = 1.0 - 0.42 * (1.0 - (1.0 - 0.96 * a * a).sqrt());
            /* TODO No call ((r_ * 31 + i * 7 + side) % 512).astype
            hgt = 0.12 + 0.5 * b + jit[((r_ * 31 + i * 7 + side) % 512).astype(int)] */
            let gap = ((0.985 - a.abs()) / 0.07).clamp(0.0, 1.0);
            /* TODO No float wanted: best is V
            best = np.maximum(best, np.where((b < lim) & (r_ >= -1), hgt * gap, 0.0)) */
        }
        best
    };
    /* TODO No float wanted: Rw is M
    def fn(X, Y, Z):
        XX, YY = np.broadcast_arrays(X, Y)
        ax = np.abs(XX)
        top = H + roof_height(ax) + tiles(XX, YY)
        r = np.sqrt(XX ** 2 + YY ** 2)
        dz = H + roof_height(ax) - Z
        th = np.arctan2(XX, -YY)
        s = th * Rw
        ch, cl = (fp(1.05, 1.35), fp(2.3, 2.9))
        zz = (Z - H) / ch
        row = np.floor(zz)
        q = s / cl + 0.5 * (row % 2)
        joint = np.minimum((0.5 - np.abs(zz - row - 0.5)) * ch, (0.5 - np.abs(q - np.floor(q) - 0.5)) * cl)
        brick = 0.34 + fp(0.2, 0.16) * np.clip(1 - joint / fp(0.2, 0.26), 0, 1)
        board = np.clip((1.05 - dz) / 0.12, 0, 1)
        rec = brick * (1 - board)
        x, z = (np.where(YY < 0, XX, 99.0), Z - H - 2.0)
        w = np.sqrt(x * x + z * z)
        ring = np.clip((0.4 - np.abs(w - 1.35)) / 0.1, 0, 1)
        pane = (w < 1.02) * (np.minimum(np.abs(x), np.abs(z)) > fp(0.28, 0.45))
        rec = rec * (1 - ring) + pane * 0.45
        return np.maximum((Z - top) * 0.82, r - Rw + rec) */
    /* TODO No float wanted: -Rw is M
    ops = [('add', Func(fn, V(-Rw, -Rw, H - 0.7), V(Rw, Rw, H + RIDGE + 1.0)), 0.0)] */
    /* TODO No float wanted: Rw is M
    def caps(X, Y, Z):
        q = (Y + 20.3) / 3.1
        t = q - np.floor(q)
        rr = 1.02 + 0.26 * t
        d = np.sqrt(X * X + (Z - H - RIDGE + 0.05) ** 2) - rr
        return np.maximum(d * 0.95, np.sqrt(X * X + Y * Y) - Rw) */
    /* TODO No expr
    ops.append(('add', Func(caps, V(-1.5, -Rw - 0.2, H + RIDGE - 1.6), V(1.5, Rw + 0.2, H + RIDGE + 1.5)), 0.05)) */
    ops
}

/// TODO: what it makes.
fn chimney_ops(cfg: &Cfg, h: f64, top: V3) -> f64 {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let c = CH;
    /* TODO No float wanted: Z - top is V
    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = (X - c[0], Y - c[1])
        zz = (Z - H) / fp(1.0, 1.3)
        row = np.floor(zz)
        cap = np.where(Z > top - 1.1, 0.5, np.where(Z > top - 1.9, 0.25, 0.0))
        dx, dy = (np.abs(x) - CHW[0] - cap, np.abs(y) - CHW[1] - cap)
        t = np.where(dx > dy, y, x) / 2.0 + 0.5 * (row % 2)
        joint = np.minimum((0.5 - np.abs(zz - row - 0.5)) * fp(1.0, 1.3), (0.5 - np.abs(t - np.floor(t) - 0.5)) * 2.0)
        g = fp(0.18, 0.15) * np.clip(1 - joint / fp(0.17, 0.24), 0, 1) * (cap < 0.4)
        return np.maximum(np.maximum(dx, dy) + g, np.maximum(Z - top, H - 0.5 - Z)) * 0.95 */
    let e = V3::splat(CHW[0] + 0.7);
    /* TODO No Starred *c - e
    ops = [('add', Func(fn, V(*c - e, H - 0.6), V(*c + e, top + 0.1)), 0.05)] */
    /* TODO No float wanted: top is V
    p = V(c[0], c[1], top) */
    /* TODO No float wanted: [('add', Cone(p + UP * 0.1, p + UP * 1.7, 1.25, 1.1), 0.08), ('add', Torus(p + UP * 2.2, UP, 0.88, 0.42), 0.08)] is ('L', 'OP')
    ops += [('add', Cone(p + UP * 0.1, p + UP * 1.7, 1.25, 1.1), 0.08), ('add', Torus(p + UP * 2.2, UP, 0.88, 0.42), 0.08)] */
    if !cfg.fdm {
        /* TODO No expr
        ops.append(('sub', Cone(p + UP * 1.5, p + UP * 3.4, 0.5), 0.05)) */
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1100;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let (_, h, r_top) = base_dims(DIAM);
    let fdm = cfg.fdm;
    let h1 = cfg.vox(fp(0.118, 0.122));
    /* TODO No assign
    p, ground = pose(H) */
    let js = Pose::solve(&p);
    let (s, hs, rc, rp, rh) = (js.s, js.hs, js.rc, js.rp, js.rh);
    /* TODO No name INFO
    INFO['crown'] = float(J['crown'][2] - H) */
    /* TODO No name INFO
    INFO['reach'] = {k: float(np.linalg.norm(J[k[0], k[1]] - np.asarray(p[k[0]][k[1]]))) for k in (('ankle', 1), ('ankle', -1), ('hand', 1), ('hand', -1))} */
    let pc = |q: V3| js.chest + rc * (q * s);
    let pp = |q: V3| js.pelvis + rp * (q * s);
    let (up_c, up_p) = (rc * UP, rp * UP);
    let mut f = Field::new(v(-rs - 0.3, -rs - 0.3, h - 0.7), v(rs + 0.3, rs + 0.3, h + 38.0), h1);

    // body
    /* TODO No name bk
    ops = torso_ops(J) + bk.torso_extra_ops(J) + bk.garment_ops(J) */
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        /* TODO No name bk
        ops += bk.leg_ops(J, sx, trouser=1.1) + bk.arm_ops(J, sx, sleeve=1.12) */
        /* TODO No name bk
        b, d = bk.boot_ops(J, sx, ground=ground[sx], top=0.62, sole_fdm=0.3) */
        ops += b;
        let (a1, ts) = (js.ankle[sx], js.toe[sx].zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit());
        /* TODO No Subscript ground[sx]
        g = V(A[0], A[1], ground[sx] + fp(0.2, 0.3) * s) */
        // sole
        /* TODO No call Blade
        det.append(('add', Blade([g - t_ * 0.5 * s, g + t_ * 1.5 * s, g + t_ * 2.5 * s], V(0.86, 1.0, 0.78) * s, fp(0.4, 0.6) * s, UP), 0.05)) */
        /* TODO No list wanted
        det += d[2:] */
    }
    let (hb, hd) = head_ops(cfg, &js, true, true, 1.0, 0.0, true);
    let ps = |q: V3| js.on_head(q);
    /* TODO No list of parts wanted
    f.apply_ops(ops + hb) */
    /* TODO No call Skirt
    f.add(Skirt((J['pelvis'][0], J['pelvis'][1] - 0.2, 0), 3.0 * s, 2.35 * s, J['pelvis'][2] + 0.9, J['pelvis'][2] - 2.9 * s, fp(0.85, 1.15), flare=0.34, open0=0.1, open1=0.5, folds=(0.12, 10), hem_amp=0.12, vent=0.0, yaw=-8), k=0.25) */
    f.apply_ops(&det);
    f.apply_ops(&hd);
    // the cloth without its rolled hem, which read as a pair of lips in the hood's shadow
    /* TODO No name bk
    f.apply_ops(bk.mask_ops(J, P, top=-0.12)[0][:1]) */
    // centre seam
    f.add(
        even(
            &spline(&[ps(v(0.0, -2.92, -0.5)), ps(v(0.0, -2.72, -1.2)), ps(v(0.0, -2.45, -1.9)), ps(v(0.0, -2.0, -2.5))], 4),
            fp(0.17, 0.3),
        ),
        0.1,
    );
    // brows drawn down and together
    for sx in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &[ps(v(sx * 0.2, -2.3, 0.2)), ps(v(sx * 0.62, -2.28, 0.36)), ps(v(sx * 1.15, -1.98, 0.6))],
                &[fp(0.26, 0.4), fp(0.3, 0.42), fp(0.24, 0.36)],
                false,
            ),
            0.08,
        );
    }

    // studded leather: a panel line down the front, studs in staggered rows
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    // the bandolier lies in this plane
    let (bax, bo) = (rc * v(0.68, 0.0, 0.73).unit(), js.chest - up_c * 0.5 * s);
    /* TODO No name np
    rows = np.arange(-4.6, 2.4, fp(1.2, 1.7)) */
    /* TODO No Name rows
    for i, z in enumerate(rows):
        n = fp(16, 11)
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * (i % 2)) / n
            q = f.surface_point(Pc((0, 0.1, z)), Rc @ V(math.sin(a), -math.cos(a), 0), t_max=6.5)
            if q is not None and (q - bo_) @ fwd_c > -1.4 and (np.linalg.norm(q - Pc((0, 0.1, z))) < 4.3 * s) and (abs((q - bo_) @ bax) > (1.25 if (q - bo_) @ fwd_c > 0 else 0.8)):
                f.add(Sphere(q, fp(0.28, 0.5)), k=0.03) */
    let zs = js.pelvis[2] - 2.0 * s;
    // and along the hem of the skirt
    for j in 0..cfg.choose(20, 13) {
        let a = TAU * (j as f64 + 0.5) / cfg.choose(20, 13) as f64;
        if let Some(q) = f.surface_point(v(js.pelvis[0], js.pelvis[1], zs), v(a.sin(), -a.cos(), 0.0), 6.0) {
            f.add(Sphere(q, fp(0.27, 0.5)), 0.03);
        }
    }

    // belt, buckle, pouch, bolt case
    let wc = pp(v(0.0, 0.0, 1.35));
    /* TODO No call surface_ring
    ring = surface_ring(f, wc, up_p, Rp @ V(0, -1, 0), 0.4 * s, n=44, out=0.1, t_max=6.0) */
    /* TODO No expr
    add_strap(f, ring, wc, 0.95 * s, config.fdm_min(0.42 * s, 1.0), k=0.08) */
    let fd = (rp * v(0.0, -1.0, 0.0)).unit();
    let mb = M3([fd.cross(up_p), fd, up_p]);
    /* TODO No call min
    fr = min(ring, key=lambda q: q @ -fd) */
    f.add(Cuboid(V3::splat(fr) + fd * 0.22, v(0.98, 0.42, 0.85), 0.15, mb), 0.05);
    if !fdm {
        f.sub(Cuboid(V3::splat(fr) + fd * 0.75, v(0.4, 0.35, 0.27), 0.08, mb), 0.03);
    }
    let d = (rp * v(0.95, 0.35, 0.0)).unit();
    let q = f.surface_point(pp(v(0.0, 0.0, 0.3)), d, 8.0);
    let m = basis(d, up_p);
    /* TODO No vec wanted: q is O
    f.add(Box(q + d * 0.4, V(0.95, 1.0, 0.65), 0.35, M), k=0.12) */
    /* TODO No vec wanted: q is O
    f.add(Box(q + d * 0.52 + M[:, 1] * 0.55, V(1.02, 0.45, 0.68), 0.25, M), k=0.05) */
    /* TODO No vec wanted: q is O
    f.add(Sphere(q + d * 1.2 + M[:, 1] * 0.2, fp(0.25, 0.5)), k=0.04) */
    let d = (rp * v(-1.0, 0.25, 0.0)).unit();
    let q = f.surface_point(pp(v(0.0, 0.0, 0.2)), d, 8.0);
    let ax = (up_p + rp * v(-0.15, 0.55, 0.0)).unit();
    /* TODO No vec wanted: q is O
    c = q + d * 0.75 */
    f.add(Cone(V3::splat(c) - ax * 2.6, V3::splat(c) + ax * 1.4, 0.72, 0.95), 0.1);
    for t in [-2.2, 1.3] {
        f.add(Ring(V3::splat(c) + ax * t, ax.unit(), if t < 0.0 { 0.72 } else { 0.92 }, fp(0.2, 0.34)), 0.05);
    }
    let bs = basis(ax, d);
    for i in 0..cfg.choose(5, 3) {
        let a = TAU * i as f64 / cfg.choose(5, 3) as f64;
        let o = (bs.0[0] * a.cos() + bs.0[1] * a.sin()) * fp(0.52, 0.5);
        f.add(Cone(V3::splat(c) + ax * 1.2 + o, V3::splat(c) + ax * 2.6 + o * 1.25, fp(0.3, 0.5), fp(0.26, 0.5)), 0.03);
    }

    // bandolier with poison vials
    /* TODO No call surface_ring
    strap = surface_ring(f, bo_, bax, fwd_c, 0.3, n=48, out=0.05, t_max=9.0) */
    /* TODO No expr
    add_strap(f, strap, J['chest'], 1.0 * s, config.fdm_min(0.4 * s, 1.0), k=0.08) */
    for (x, z) in [(-2.05, 1.55), (-0.95, 0.5), (0.2, -0.55), (1.3, -1.6)] {
        let Some(q) = f.surface_point(pc(v(x * 0.5, 0.0, z)), (rc * v(x * 0.35, -1.0, 0.0)).unit(), 6.5) else {
            continue;
        };
        let o = (q - js.chest - up_c * (q - js.chest).dot(up_c)).unit();
        let dv = (up_c + rc * v(0.25, 0.0, 0.0)).unit();
        f.add(Ellipsoid(q + o * 0.32 - dv * 0.45, v(0.56, 0.56, 0.72), basis(dv, o)), 0.05);
        f.add(rod(q + o * 0.32 + dv * 0.1, q + o * 0.32 + dv * 0.75, fp(0.27, 0.5)), 0.06);
        f.add(rod(q + o * 0.32 + dv * 0.75, q + o * 0.32 + dv * 1.0, fp(0.36, 0.52)), 0.03);
        f.add(Ring(q + o * 0.3 - dv * 0.2, dv.unit(), 0.55, fp(0.14, 0.2)), 0.04);
    }

    // shoulder guards, bracers, shin guards, sleeve folds
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (js.sh[sx], js.elbow[sx], js.wrist[sx]);
        let ax = (el - sh).unit();
        let out = (v(sx, 0.0, 0.35) - ax * v(sx, 0.0, 0.35).dot(ax)).unit();
        let m = basis(ax, out);
        for (o, r) in [(0.35, 1.72), (1.25, 1.62), (2.1, 1.48)] {
            let c = sh + ax * o + out * 0.22;
            f.add(Ellipsoid(c, v(r, r, 0.95) * s, m), 0.03);
            for a in [-0.9_f64, 0.0, 0.9] {
                f.add(Sphere(c + (m.0[0] * a.sin() + m.0[1] * a.cos()) * r * s * 0.97 + ax * 0.3, fp(0.24, 0.48)), 0.03);
            }
        }
        let ax = (wr - el).unit();
        let (a2, b1) = (el + ax * 1.7 * s, wr - ax * 0.15 * s);
        f.add(Cone(a2, b1, 1.08 * s, 0.82 * s), 0.04);
        let side = ax.cross(UP).unit();
        for t in [0.02, 0.98] {
            f.add(Ring(a2 + (b1 - a2) * t, ax.unit(), (1.08 - 0.26 * t) * s, fp(0.18, 0.3)), 0.05);
        }
        // straps
        for t in [0.3, 0.55, 0.8] {
            f.add(Ring(a2 + (b1 - a2) * t, ax.unit(), (1.06 - 0.26 * t) * s, fp(0.14, 0.24)), 0.03);
            f.add(Cuboid(a2 + (b1 - a2) * t + side * (1.12 - 0.26 * t) * s, v(0.32, 0.32, 0.3), 0.08, basis(ax, side)), 0.03);
        }
        /* TODO No expr
        sleeve_folds(f, el, sh, 1.0 * s, n=fp(2, 1), s=s, side=wr - el) */
        let (an, kn, hp) = (js.ankle[sx], js.knee[sx], js.hip[sx]);
        let toe = js.toe[sx];
        let ax = (kn - an).unit();
        let frs = (toe - ax * toe.dot(ax)).unit();
        // three overlapping plates down the shin
        for (t, r) in [(0.42, 0.9), (0.62, 1.0), (0.82, 1.05)] {
            let c = an + (kn - an) * t + frs * 0.28;
            f.add(Ellipsoid(c, v(0.98, 0.95, 1.25) * r * s, basis(ax, frs)), 0.03);
        }
        c = kn + frs * 0.42 * s + ax * 0.1;
        // knee cop
        f.add(Ellipsoid(V3::splat(c), v(0.98, 0.8, 1.02) * s, basis(ax, frs)), 0.05);
        f.add(Sphere(V3::splat(c) + frs * 0.8 * s, fp(0.3, 0.5)), 0.05);
        for t in [0.45, 0.75] {
            f.add(Ring(an + (kn - an) * t, ax.unit(), 0.98 * s, fp(0.17, 0.3)), 0.04);
        }
        /* TODO No expr
        sleeve_folds(f, kn, hp, 1.18 * s, n=fp(2, 1), s=s, side=an - kn) */
        f.add(Cone(js.wrist[sx], js.hand[sx] - (js.hand[sx] - el).unit() * 0.2, 0.52 * s, 0.6 * s), 0.15);
    }

    // thigh sheath with two throwing knives (left leg)
    let (hp, kn) = (js.hip[1.0], js.knee[1.0]);
    let ax = (kn - hp).unit();
    let out = (v(1.0, -0.2, 0.25) - ax * v(1.0, -0.2, 0.25).dot(ax)).unit();
    for t in [0.42, 0.66] {
        /* TODO No call surface_ring
        rg = surface_ring(f, hp + (kn - hp) * t, ax, out, 0.2, n=22, t_max=3.2) */
        /* TODO No points wanted
        f.add(Tube(rg + rg[:1], [fp(0.26, 0.42)] * (len(rg) + 1)), k=0.06) */
    }
    let q0 = f.surface_point(hp + (kn - hp) * 0.55, out, 4.0);
    let sd = out.cross(ax);
    /* TODO No vec wanted: q0 is O
    f.add(Box(q0 + out * 0.12, V(1.05, fp(0.36, 0.52), 1.45), 0.2, np.stack([sd, out, ax], 1)), k=0.06) */
    for o in [-0.56, 0.56] {
        /* TODO No vec wanted: q0 is O
        b = q0 + out * 0.3 + sd * o - ax * 1.35 */
        f.add(rod(V3::splat(b), V3::splat(b) - ax * 1.35, fp(0.32, 0.52)), 0.04);
        f.add(Sphere(V3::splat(b) - ax * 1.55, fp(0.36, 0.52)), 0.04);
    }

    // hood, then the cloak from under its cowl
    /* TODO No call hood_ops
    ho, hdt = hood_ops(J) */
    // rim and seam only: the kit's cowl folds would leave pits beside the cloak
    /* TODO No list of parts wanted
    f.apply_ops(ho + hdt[:28]) */
    /* TODO No expr
    hood_folds(f, J) */
    // the hood's front edge: a peaked lip that stands out over the brow and shades the eyes
    let lip = |p: V3| {
        let (dx, dy, dz) = (p[0] - js.head[0], p[1] - js.head[1], p[2] - js.head[2]);
        /* TODO No Subscript Rh[0, i]
        a, b, c = ((dx * Rh[0, i] + dy * Rh[1, i] + dz * Rh[2, i]) / hs for i in range(3)) */
        let peak = 0.3 * (-(a / 0.55).powi(2)).exp() * (-b / 1.5).clamp(0.0, 1.0);
        let q = ((a / 2.38).powi(2) + ((b - 0.25) / (3.1 + peak)).powi(2) + ((c - 0.15) / (2.42 + 0.6 * peak)).powi(2)).sqrt();
        let edge = -2.95 + 0.5 * (1.75 - c) - 0.25 * (-(a / 0.6).powi(2)).exp();
        let shell = ((q - 1.0) * 2.45).abs() - fp(0.28, 0.47);
        let d1 = shell.max(((edge - b) * 0.85).max((b - 0.4).max(-1.9 - c)));
        let bead = (((q - 1.0) * 2.45).powi(2) + ((edge - b) * 0.85 + 0.2).powi(2)).sqrt() - fp(0.32, 0.5);
        d1.min(bead.max(-1.9 - c)) * hs * 0.9
    };

    f.add(Func(&lip, ps(v(0.0, -1.0, 0.0)) - V3::splat(4.6), ps(v(0.0, -1.0, 0.0)) + V3::splat(4.6)), 0.2);
    let (nu, nv) = (170, 190);
    /* TODO No Slice :
    u = np.linspace(-1, 1, nu)[:, None] */
    /* TODO No Constant None
    v = np.linspace(0, 1, nv)[None, :] */
    /* TODO No Subscript u[:, 0]
    top = np.stack([4.3 * u[:, 0], 1.9 - 1.5 * u[:, 0] ** 2, 2.9 - 0.8 * u[:, 0] ** 2], 1) * s */
    /* TODO No Attribute Rc.T
    top = J['chest'] + top @ Rc.T */
    // middle of the hem, blown back and to the right
    let e = v(-3.4, 8.7, h + 9.6);
    let wide = v(1.0, 0.45, -0.12).unit();
    let hem = e + wide * (u * 6.0) + UP * (0.7 * (2.1 * u + 0.6).sin() + 0.9 * u.powi(2));
    // the wind fills it
    let mid = (V3::splat(top) + hem) * 0.5 + v(0.2, 1.4, 1.2);
    /* TODO No Subscript ((1 - v) ** 2)[..., None]
    S = ((1 - v) ** 2)[..., None] * top[:, None] + (2 * v * (1 - v))[..., None] * mid[:, None] + (v ** 2)[..., None] * hem[:, None] */
    let fold = vs.powf(1.2) * (0.85 * (7.4 * u + 1.2 * vs + 0.4).sin() + 0.3 * (15.0 * u + 2.0 * vs + 1.0).sin());
    /* TODO No Subscript fold[..., None]
    S = S + fold[..., None] * _n(V(-0.35, 1.0, 0.35)) */
    /* TODO No Subscript u[:, 0]
    torn = 1.0 - 0.1 * (np.sin(9.0 * u[:, 0] + 0.5) * 0.5 + 0.5) - 0.07 * np.abs(np.sin(17.0 * u[:, 0])) */
    /* TODO No Constant None
    jj = np.linspace(0, 1, nv)[None, :] * torn[:, None] * (nv - 1) */
    /* TODO No Call jj.astype(int)
    j0 = np.clip(jj.astype(int), 0, nv - 2) */
    /* TODO No Subscript (jj - j0)[..., None]
    w = (jj - j0)[..., None] */
    /* TODO No name np
    ii = np.arange(nu)[:, None] */
    /* TODO No Subscript S[ii, j0]
    S = S[ii, j0] * (1 - w) + S[ii, j0 + 1] * w */
    /* TODO No call Sheet
    f.add(Sheet(S, fp(0.78, 1.15)), k=0.18) */
    // hemmed sides
    for side in [0.0, -1.0] {
        /* TODO No Subscript S[side, ::10]
        f.add(Tube(S[side, ::10], [fp(0.45, 0.6)] * len(S[side, ::10])), k=0.08) */
    }
    // rolled seam where it meets the cowl
    /* TODO No Subscript S[::8, 2]
    f.add(Tube(S[::8, 2] + up_c * 0.15, [0.62] * len(S[::8, 2])), k=0.45) */
    // clasp at the throat
    if let Some(q) = f.surface_point(js.neck - up_c * 1.0 * s, (fwd_c + up_c * 0.1).unit(), 6.0) {
        f.add(Ellipsoid(q, v(0.62, 0.62, 0.4), basis(fwd_c, up_c)), 0.05);
        f.add(Ring(q + fwd_c * 0.2, fwd_c.unit(), 0.55, fp(0.16, 0.26)), 0.04);
    }

    // weapons and hands
    let hl = js.hand[1.0];
    let aim = v(-0.1, -0.95, -0.32).unit();
    /* TODO No assign
    at, u_, sd_ = crossbow(f, hl, aim, s=1.0) */
    /* TODO No name bk
    f.apply_ops(bk.grip_ops(hl + u_ * 0.1, aim, _n(sd_ * -0.55 - u_ * 0.8), 0.5, s=0.98 * s, thumb_end=1)) */
    let hr = js.hand[-1.0];
    let sxs = v(-0.3, -0.42, 0.86).unit();
    shortsword(cfg, &mut f, hr, sxs, v(0.35, -1.0, 0.1), 9.4);
    /* TODO No name bk
    f.apply_ops(bk.grip_ops(hr, sx_, V(-1.0, 0.35, 0.1), config.r_haft(0.42), s=s, thumb_end=1)) */

    // roof, chimney, rope
    let rw = r_top - 0.2;
    /* TODO No mat wanted
    f.apply_ops(roof_ops(H, Rw, seed)) */
    let ztop = h + 12.2;
    /* TODO No list of parts wanted
    f.apply_ops(chimney_ops(H, ztop)) */
    let rr = fp(0.36, 0.52);
    let mut qs = Vec::new();
    let zr = h + 6.3;
    for a in linspace(0.0, TAU * 3.25, 118) {
        let (c, s1) = (a.cos(), a.sin());
        let e = 0.42;
        qs.push(v(
            CH[0] + (CHW[0] + 0.12) * c.abs().powf(e).copysign(c),
            CH[1] + (CHW[1] + 0.12) * s1.abs().powf(e).copysign(s1),
            zr + 0.68 * a / TAU,
        ));
    }
    let mut tail = vec![qs[0]];
    for (x, y) in [(7.3, 4.0), (7.9, 1.2), (7.2, -1.6), (7.9, -4.2), (9.0, -6.0)] {
        /* TODO No float wanted: roof_height(x) is ()
        tail.append(V(x, y, H + roof_height(x) + 0.72)) */
    }
    let lay = |xs: f64, ys: f64, zz: f64| 0.06 * (9.0 * (xs + 0.8 * ys + 1.1 * zz)).sin();
    f.add(Displace(even(&qs, rr), &lay, 0.07), 0.05);
    f.add(Displace(even(&spline(&tail.iter().step_by(-1).copied().collect::<Vec<_>>(), 7), rr), &lay, 0.07), 0.06);
    let kns = v(CH[0] - 0.3, CH[1] - CHW[1] - 0.45, zr + 0.9);
    f.add(Ellipsoid(kns, v(0.75, 0.6, 0.85), M3::ID), 0.1);
    f.add(even(&spline(&[kns, kns + v(-0.5, -0.5, -0.9), kns + v(-0.7, -0.4, -2.0)], 4), rr), 0.06);

    // clip and join
    /* TODO No name X
    r_ = np.sqrt(X ** 2 + Y ** 2) */
    /* TODO No name Zg
    low = np.clip((Zg - H - 1.0) / 3.0, 0, 1) */
    f.floor(h - 0.6);
    /* TODO No assign
    f.d = np.maximum(f.d, r_ - (R_top - 0.05) - 0.8 * low).astype(np.float32) */
    /* TODO No name INFO
    INFO['voids filled'] = f.fill_voids() */
    /* TODO No solid wanted
    parts = sorted(f.to_manifold().decompose(), key=lambda q_: -q_.volume()) */
    /* TODO No name INFO
    INFO['dropped'] = [(round(q_.volume(), 3), [round(b, 1) for b in q_.bounding_box()]) for q_ in parts[1:]] */
    /* TODO No name INFO
    if INFO['dropped']:
        print('dropped', INFO['dropped']) */
    /* TODO No solid wanted
    return bevel_base(D) + parts[0] */
}

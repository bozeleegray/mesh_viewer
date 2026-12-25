"""Faerie Dragon, Tiny, 25 mm base: a cat-sized, playful little dragon perched with its forefeet up on a
mossy stone in a fairy ring, neck raised in a curious S-curve and head cocked, a pair of broad butterfly
wings spread in a V behind it, and its long tail curling round the base to a leaf-shaped tip.

Built from the Pseudodragon (spine-swept trunk, scale pass, dorsal fins, imp-kit limbs, dragon head with
horns and frills), reworked: the bat wings are replaced by butterfly wings, and the stinger by a flat
leaf-shaped tail tip. Wings: on each side a broad forewing and a smaller, rounder hindwing, each a flat
plate of even thickness (an ellipse in its plane, so the edge stays printable), with raised veins
radiating from the root, a thickened leading edge and an eye-spot ring on the forewing.

Base (rocky): the stone under the forefeet, a ring of toadstools around it (a fairy ring), two small
five-petalled flowers and pebbles.

Engraved HP 14 (SRD 5.1 Faerie Dragon).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix
from detailed.canine import FlatCone
from detailed.imp import _Cyl, _Limb, _bend_out, _foot, _frame, _n, _perp, _rtube, _tipr, _wing
from detailed.kobold import catmull
from detailed.undead import Tube
from detailed.young_dragon import scale_pass

META = {"name": "Faerie Dragon", "diam": 25.0, "size": "S", "height": 15.0, "color": (120, 110, 168)}
TAGS = {"category": "monster", "race": "faerie dragon", "creature_type": "dragon", "role": "trickster",
        "weapons": [], "gear": ["stone", "toadstools", "flowers"], "armor": "none",
        "features": ["butterfly wings", "scales", "horns", "frill", "claws", "fangs", "tail", "spines", "digitigrade"],
        "pose": "perched, forefeet on a stone, wings spread"}
FIG_TOP = None


class _FlatEllipse(Func):
    """Flat elliptical plate of even half-thickness t in the plane (u, v) through c, normal n."""

    def __init__(self, c, u, v, n, a, b, t):
        c, u, v, n = (np.asarray(q, float) for q in (c, u, v, n))
        r = min(a, b)

        def fn(X, Y, Z):
            px, py, pz = X - c[0], Y - c[1], Z - c[2]
            uu = px * u[0] + py * u[1] + pz * u[2]
            vv = px * v[0] + py * v[1] + pz * v[2]
            ww = px * n[0] + py * n[1] + pz * n[2]
            e = (np.sqrt((uu / a) ** 2 + (vv / b) ** 2) - 1.0) * r
            return np.maximum(e, np.abs(ww) - t)
        m = max(a, b) + t + 0.2
        super().__init__(fn, c - m, c + m)


# ------------------------------------------------------------------ head
def _head_ops(hc, hf, hu):
    """Short-snouted dragon head at hc looking along hf. Returns (body, cut, late, eyes, quiet): `body` is
    the skull mass (scaled with the hide), `cut` the eye sockets, nostrils and lip line, `late` eyes,
    fangs, horns, frills and crest; `quiet` capsules where the scale texture fades out."""
    hs = _n(np.cross(hf, hu))
    hs = hs if hs[0] > 0 else -hs
    P = lambda q: hc + q[0] * hs + q[1] * hf + q[2] * hu  # noqa: E731
    M = np.stack([hs, hf, hu], 1)
    E = lambda q, r: Ellipsoid(P(q), r, M)  # noqa: E731
    t_fin = config.fdm_pick(0.66, 1.15)
    body, cut, late = OpList(), OpList(), OpList()
    body.add(E((0, -0.2, 0.15), (1.25, 1.3, 1.08)), 0.0)                         # rounded cranium
    body.add(E((0, 1.3, -0.25), (0.82, 1.3, 0.66)), 0.55)                        # muzzle
    body.add(E((0, 2.35, -0.25), (0.56, 0.48, 0.46)), 0.3)                       # snout tip
    body.add(E((0, 1.1, -0.72), (0.74, 1.3, 0.4)), 0.3)                          # lower jaw
    body.add(E((0, -0.5, -0.75), (0.8, 0.9, 0.7)), 0.5)                          # throat
    body.add(Cone(P((0, 2.3, 0.15)), P((0, 0.2, 0.95)), 0.26, 0.4), 0.3)          # nasal ridge
    for sx in (-1, 1):
        body.add(E((sx * 0.62, 0.55, 0.62), (0.46, 0.72, 0.3)), 0.3)             # brow ridge
        body.add(E((sx * 0.85, 0.15, -0.35), (0.5, 0.78, 0.55)), 0.4)            # cheek / jaw muscle
    # big eyes under the brow, looking forward and out
    eyes = []
    for sx in (-1, 1):
        ec = P((sx * 0.8, 0.62, 0.22))
        cut.add(Ellipsoid(ec + hs * sx * 0.1, (0.42, 0.5, 0.38), M), 0.08)
        late.add(Sphere(ec, config.fdm_pick(0.44, 0.56)), 0.04)
        eyes.append((ec, _n(hs * sx * 0.75 + hf * 0.6 + hu * 0.1)))
    # nostrils on top of the snout tip
    for sx in (-1, 1):
        cut.add(Sphere(P((sx * 0.24, 2.62, 0.1)), config.fdm_pick(0.1, 0.17)), 0.03)
    # closed mouth: a lip line from the snout round to a smiling corner under each cheek
    for sx in (-1, 1):
        lip = [P((0.0, 2.78, -0.42)), P((sx * 0.38, 2.45, -0.46)), P((sx * 0.7, 1.4, -0.5)),
               P((sx * 0.86, 0.35, -0.42)), P((sx * 0.86, 0.05, -0.25))]
        cut.add(Tube(catmull(lip, 3), [config.fdm_pick(0.06, 0.16)] * 13), 0.02)
    # two small fangs over the lower lip
    for sx in (-1, 1):
        a = P((sx * 0.4, 2.05, -0.42))
        late.add(Cone(a, a - hu * config.fdm_pick(0.42, 0.5) + hf * 0.04, config.fdm_pick(0.24, 0.36), _tipr(0.12)), 0.04)
    # horns swept back from the top of the skull, with growth rings
    for sx in (-1, 1):
        p0, p1, p2 = P((sx * 0.55, -0.35, 0.95)), P((sx * 0.82, -1.45, 1.45)), P((sx * 0.98, -2.75, 1.25))
        ctrl = [(1 - u) ** 2 * p0 + 2 * (1 - u) * u * p1 + u * u * p2 for u in np.linspace(0, 1, 5)]
        rb, tr = config.fdm_pick(0.4, 0.56), _tipr(0.17)
        nr, amp = config.fdm_pick(6, 3), config.fdm_pick(0.09, 0.05)

        def hr(u, rb=rb, tr=tr, nr=nr, amp=amp):
            base = tr + (rb - tr) * (1 - u ** 2.0) ** 0.7
            return base * (1 + amp * (0.5 + 0.5 * math.cos(2 * math.pi * nr * u)) * max(0.0, 1 - u / 0.75))
        tb, _, _ = _rtube(ctrl, hr, n_per=16)
        late.add(tb, 0.1)
    # fan frill behind each cheek: three webbed spines splaying back and out
    for sx in (-1, 1):
        for j in range(3):
            a = P((sx * 0.95, -0.55, -0.35 + 0.33 * j))
            b = a + hs * sx * (0.55 + 0.1 * j) - hf * (1.15 + 0.15 * j) + hu * (-0.45 + 0.42 * j)
            late.add(FlatCone(a, b, 0.5, config.fdm_pick(0.28, 0.32), t_fin, side=hu - hf * 0.3, rr=0.3 * t_fin), 0.12)
            late.add(Cone(a, b + _n(b - a) * 0.1, config.fdm_pick(0.2, 0.4), _tipr(0.14)), 0.05)        # fin ray
    # short crest down the midline of the skull
    for j in range(3):
        a = P((0, -0.35 - 0.5 * j, 1.05 - 0.12 * j))
        b = a + hu * (0.5 - 0.08 * j) - hf * 0.45
        late.add(FlatCone(a, b, 0.36, config.fdm_pick(0.18, 0.3), t_fin, side=hf, rr=0.3 * t_fin), 0.08)
    quiet = [(P((-0.8, 0.62, 0.22)), P((0.8, 0.62, 0.22)), 0.45), (P((0, 2.6, -0.45)), P((0, 0.2, -0.45)), 0.5)]
    return body, cut, late, eyes, quiet, hs


# ------------------------------------------------------------------ stinger
def _stinger_ops(p, d, up):
    """Scorpion-like stinger: a curved tapering spike with two backswept side barbs (the Quasit's barb,
    `quasit._barb_ops`, with sturdier FDM radii)."""
    d, up = _n(d), _n(up)
    sd = _n(np.cross(d, up))
    ops = OpList()
    r0 = config.fdm_pick(0.45, 0.7)
    pts = [p, p + d * 0.6 + up * 0.05, p + d * 1.15 + up * 0.25, p + d * 1.5 + up * 0.6]
    ops.add(Tube(pts, [r0, r0 * 0.88, config.fdm_pick(r0 * 0.55, 0.56), _tipr(0.08)]), 0.08)
    ops.add(Ellipsoid(p + d * 0.15, (0.62, 0.62, 0.62) if config.FDM else (0.42, 0.5, 0.36), _frame(d, up)), 0.1)
    for sg in (-1, 1):
        a = p + d * 0.35 + sd * sg * 0.25
        ops.add(Cone(a, a - d * 0.55 + sd * sg * 0.45 + up * 0.1, config.fdm_pick(0.38, 0.62), _tipr(0.14)), 0.08)
    return ops.ops


# ------------------------------------------------------------------ feet
def _pf(prof):
    """Limb profile, thickened in FDM mode so the slim limbs of a Tiny creature stay above 1 mm."""
    k = config.fdm_pick(1.0, 1.3)
    return [(t, w * k, d * k, o) for t, w, d, o in prof]


def _instep(ops, hock, ball, fwd):
    """Sturdier metatarsus over the Imp foot's: a dragon's instep, thick enough to print at this scale."""
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    ax = _n(ball - hock)
    top = _perp(-f + np.array([0, 0, 0.4]), ax)
    ops.add(_Limb(hock, ball, top, _pf([(0.0, 0.46, 0.44, -0.03), (0.4, 0.42, 0.4, 0.0), (0.85, 0.5, 0.38, 0.0),
                                    (1.0, 0.55, 0.38, 0.0)])), 0.15)


# ------------------------------------------------------------------ build
def build(seed=2131):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), h)
    n1 = Noise3(0.22, seed + 1)
    n2 = Noise3(1.6, seed + 2)
    n4 = Noise3(0.7, seed + 4)
    T = H  # ground
    up = np.array([0, 0, 1.0])

    def skin(X, Y, Z):  # fine hide undulation under the scales
        return 0.02 * n1(X, Y, Z) + 0.025 * n4(X, Y, Z)

    # --------------------------------------------------------------- stone under the forefeet
    rk_c = np.array([0.2, -4.5, T + 0.75])
    stone = [("add", Displace(Ellipsoid(rk_c, (2.9, 2.1, 1.35), rot_matrix(0, 0, 12)),
                              lambda X, Y, Z: 0.22 * n2(X, Y, Z) + 0.06 * n1(X, Y, Z), 0.3), 0.0)]

    # --------------------------------------------------------------- spine: back of the skull to the stinger
    gz = config.fdm_pick(0.45, 0.82)  # height of the grounded tail's axis
    hc = np.array([0.3, -5.0, T + 10.3])
    hf = _n(np.array([0.18, -1.0, -0.22]))
    hu0 = np.array([0.3, 0.1, 1.0])
    hu = _n(hu0 - hf * (hu0 @ hf))
    ctrl = [hc - hf * 0.9 - hu * 0.25, np.array([0.05, -3.5, T + 8.5]), np.array([0, -2.9, T + 6.8]),
            np.array([0, -1.3, T + 5.3]), np.array([0, 0.8, T + 4.5]), np.array([0, 2.8, T + 4.0]),
            np.array([0, 4.6, T + 2.8]), np.array([0.3, 6.6, T + 1.05]), np.array([-1.5, 8.6, T + gz + 0.05]),
            np.array([-5.0, 8.9, T + gz]), np.array([-7.9, 6.3, T + gz]), np.array([-8.9, 2.4, T + gz + 0.05]),
            np.array([-8.5, -1.4, T + 1.3]), np.array([-7.4, -4.1, T + 2.6])]
    rk = [0.82, 0.86, 1.02, 1.32, 1.28, 1.2, 0.98, 0.8, 0.7, 0.62, 0.55, 0.49, 0.44, 0.4]
    rmin = config.fdm_pick(0.36, 0.64)
    n_per = 8
    Psp = catmull(ctrl, n_per)
    idx = np.arange(len(Psp)) / n_per
    rsp = np.maximum(np.interp(idx, np.arange(len(ctrl)), rk) * config.fdm_pick(1.0, 1.15), rmin)
    s_arc = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(Psp, axis=0), axis=1))]
    Tsp = np.gradient(Psp, axis=0)
    Tsp /= np.linalg.norm(Tsp, axis=1)[:, None]
    dors = []
    for p, t in zip(Psp, Tsp):
        d = up - t * (up @ t)
        dors.append(_n(d) if np.linalg.norm(d) > 1e-6 else _n(np.array([0, 1.0, 0])))
    dors = np.asarray(dors)

    ops = OpList()
    ops.add(Displace(Tube(Psp, list(rsp)), skin, 0.04), 0.0)
    chest = np.array([0, -1.3, T + 5.0])
    belly = np.array([0, 0.9, T + 4.35])
    pelvis = np.array([0, 2.9, T + 3.95])
    ops.add(Ellipsoid(chest, (1.7, 1.55, 1.65), rot_matrix(-25, 0, 0)), 0.8)
    ops.add(Ellipsoid(belly, (1.55, 1.7, 1.42)), 0.8)
    ops.add(Ellipsoid(pelvis, (1.5, 1.4, 1.3), rot_matrix(20, 0, 0)), 0.8)
    for sx in (-1, 1):
        ops.add(Ellipsoid(chest + np.array([sx * 1.15, -0.15, -0.35]), (0.65, 0.95, 0.9)), 0.5)      # shoulders
        ops.add(Ellipsoid(chest + np.array([sx * 0.75, 0.6, 1.1]), (0.6, 0.9, 0.4), rot_matrix(-20, 0, 0)), 0.4)  # shoulder blades
        ops.add(Ellipsoid(pelvis + np.array([sx * 1.15, -0.1, -0.45]), (0.8, 1.25, 1.05)), 0.55)       # haunches

    # --------------------------------------------------------------- hind legs: crouched, feet flat on the ground
    for sx in (-1, 1):
        hip = pelvis + np.array([sx * 1.25, 0.0, -0.4])
        knee = np.array([sx * 2.35, 1.0, T + 2.35])
        hock = np.array([sx * 2.15, 3.5, T + 1.05])
        ball = np.array([sx * 2.3, 1.75, T + 0.42])
        ok = _bend_out(hip, knee, hock)
        th, sh_d = _n(knee - hip), _n(hock - knee)
        ops.add(Displace(_Limb(hip, knee, ok, _pf([(0.0, 1.0, 0.98, -0.05), (0.3, 0.9, 0.92, 0.1), (0.7, 0.62, 0.62, 0.05),
                                               (0.92, 0.46, 0.44, 0.0), (1.0, 0.5, 0.46, -0.03)])), skin, 0.04), 0.4)
        ops.add(Ellipsoid(knee + ok * 0.3 - th * 0.08, (0.3, 0.22, 0.34), _frame(_n(th - sh_d), ok)), 0.12)   # kneecap
        fs = _perp(ok, sh_d)
        ops.add(Displace(_Limb(knee, hock, fs, _pf([(0.0, 0.5, 0.48, 0.0), (0.2, 0.47, 0.58, -0.15), (0.5, 0.38, 0.42, -0.08),
                                                (0.85, 0.36, 0.36, 0.0), (1.0, 0.39, 0.37, 0.0)])), skin, 0.04), 0.25)
        oh = _bend_out(knee, hock, ball)
        ops.add(Ellipsoid(hock + oh * 0.3, (0.26, 0.26, 0.34), _frame(oh, sh_d)), 0.12)                    # heel point
        _foot(ops, hock, ball, (sx * 0.25, -1.0, 0), T, toe_r=config.fdm_pick(0.42, 0.5))
        _instep(ops, hock, ball, (sx * 0.25, -1.0, 0))

    # --------------------------------------------------------------- forelegs: elbows tucked back, feet on the stone
    T_rk = T + 2.12
    for sx in (-1, 1):
        sh = chest + np.array([sx * 1.2, -0.25, -0.4])
        el = np.array([sx * 1.95, -0.55, T + 3.2])
        wr = np.array([sx * 1.55, -3.05, T + 2.95])
        ball = np.array([sx * 1.5, -4.15, T + 2.28])
        out = _bend_out(sh, el, wr)
        fd = _n(wr - el)
        ops.add(Displace(_Limb(sh, el, -out, _pf([(0.0, 0.66, 0.7, 0.0), (0.3, 0.56, 0.6, 0.05), (0.7, 0.42, 0.44, 0.03),
                                              (1.0, 0.4, 0.38, 0.0)])), skin, 0.04), 0.3)
        ops.add(Displace(_Limb(el, wr, -out, _pf([(0.0, 0.44, 0.42, 0.0), (0.25, 0.5, 0.47, 0.05), (0.6, 0.41, 0.39, 0.02),
                                              (1.0, 0.39, 0.37, 0.0)])), skin, 0.04), 0.2)
        oc = _perp(out, fd)
        ops.add(Ellipsoid(el + oc * 0.22, (0.24, 0.22, 0.3), _frame(_n(fd + _n(sh - el)), oc)), 0.1)      # olecranon
        _foot(ops, wr, ball, (sx * 0.15, -1.0, 0), T_rk, toe_r=config.fdm_pick(0.42, 0.5))
        _instep(ops, wr, ball, (sx * 0.15, -1.0, 0))

    # --------------------------------------------------------------- head and neck
    hbody, hcut, hlate, eyes, quiet, hs = _head_ops(hc, hf, hu)
    ops.ops += [(op, Displace(p, skin, 0.04), k) for op, p, k in hbody.ops]
    f.apply_ops(ops.ops)
    f.apply_ops([("sub", p, k) for _op, p, k in hcut.ops])

    # --------------------------------------------------------------- scales and belly plates (at half pitch)
    if not config.FDM:  # relief below a 0.4 mm nozzle's resolution; in FDM it only notches the slim limbs
        scale_pass(f, Psp, rsp, s_arc * 2.0, Tsp, dors, quiet, band=0.5, seed=seed)

    # --------------------------------------------------------------- crisp head details, slit pupils
    f.apply_ops(hlate.ops)
    if not config.FDM:
        for ec, d in eyes:
            p = ec + d * 0.43  # resin eye radius 0.44
            f.apply_ops([("sub", Cone(p - hu * 0.22, p + hu * 0.22, 0.06), 0.02)])

    # --------------------------------------------------------------- dorsal fins: neck, back and tail
    t_fin = config.fdm_pick(0.66, 1.15)
    fins = []
    s_end = s_arc[-1]
    for sv in np.arange(1.2, s_end * 0.34, 0.95):
        i = int(np.searchsorted(s_arc, sv))
        p, t, d, rr = Psp[i], Tsp[i], dors[i], rsp[i]
        q = p + d * (rr * 0.65)
        q2 = q + d * 3.0
        hit = None
        vals = f.sample(np.linspace(q, q2, 60))
        j = np.nonzero((vals[:-1] < 0) & (vals[1:] >= 0))[0]
        if len(j):
            hit = q + d * 3.0 * (j[0] / 59.0)
        if hit is None:
            continue
        L = float(np.interp(sv / s_end, (0, 0.15, 0.27, 0.34), (0.6, 0.85, 0.9, 0.6))) * config.fdm_pick(1.0, 0.8)
        base = hit - d * 0.25
        tip = base + d * L * 0.85 + t * L * 1.15  # swept well back, like a shark's dorsal
        fins.append(("add", FlatCone(base, tip, 0.5 * L + 0.32, config.fdm_pick(0.15, 0.3), t_fin, side=t,
                                     rr=0.3 * t_fin), 0.12))
    f.apply_ops(fins)

    # --------------------------------------------------------------- wings: half raised behind
    wt = config.fdm_pick(0.34, 0.42)  # half thickness of a wing plate
    wops = []
    for sx in (-1, 1):
        sh = chest + np.array([sx * 0.85, 0.55, 1.3])
        nrm = _n(np.array([sx * -0.25, 1.0, 0.15]))  # wing plane faces back, tilted
        for (ox, oz, ob), L, W, ang in (((3.4, 3.4, 0.5), 3.9, 2.0, 55.0), ((2.6, 0.4, 1.4), 2.6, 1.7, 15.0)):
            a_ = math.radians(ang)
            lng = _perp(np.array([sx * math.cos(a_), 0.0, math.sin(a_)]), nrm)
            wid = np.cross(nrm, lng)
            c = sh + lng * (L * 0.95)
            wops.append(("add", _FlatEllipse(c, lng, wid, nrm, L, W, wt), 0.25))
            for va in (-0.5, -0.15, 0.2, 0.55):  # veins radiating from the root
                tipv = c + lng * L * 0.85 * math.cos(va) + wid * W * 0.85 * math.sin(va) * 1.6
                wops.append(("add", Cone(sh + lng * 0.4 + nrm * wt * 0.6, tipv + nrm * wt * 0.6, config.fdm_pick(0.2, 0.3), config.fdm_pick(0.16, 0.26)), 0.05))
            wops.append(("add", Cone(sh, c + lng * L * 0.92 - wid * W * 0.35, config.fdm_pick(0.34, 0.45), config.fdm_pick(0.24, 0.32)), 0.1))  # leading edge
            if L > 3.0:  # eye spot on the forewing
                ec = c + lng * L * 0.35 + wid * W * 0.15 + nrm * wt * 0.7
                from detailed.folk import Torus
                wops.append(("add", Torus(ec, nrm, 0.7, config.fdm_pick(0.18, 0.28)), 0.05))
                wops.append(("add", Sphere(ec, 0.32), 0.05))
    f.apply_ops(wops)

    # --------------------------------------------------------------- stinger
    dend = _n(Psp[-1] - Psp[-4])
    lup = _perp(np.array([0.3, -0.2, 1.0]), dend)
    lsd = np.cross(dend, lup)
    f.apply_ops([("add", _FlatEllipse(Psp[-1] + dend * 0.9, dend, lsd, lup, 1.3, 0.75, config.fdm_pick(0.3, 0.4)), 0.15)])  # leaf tip

    # --------------------------------------------------------------- base dressing: stone, hoard, toadstools, pebbles
    f.apply_ops(stone)
    ops = OpList()
    for c in ((5.8, -6.6), (-6.4, -6.0)):  # two five-petalled flowers
        fc = np.array([c[0], c[1], T])
        ops.add(Cone(fc, fc + up * 1.4, config.fdm_pick(0.4, 0.5), config.fdm_pick(0.36, 0.45)), 0.08)
        for k in range(5):
            a = 2 * math.pi * k / 5
            d = np.array([math.cos(a), math.sin(a), 0.25])
            ops.add(Ellipsoid(fc + up * 1.5 + d * 0.55, (0.6, 0.42, config.fdm_pick(0.34, 0.4)), _frame(_n(np.array([0, 0, 1.0]) - d * 0.3), d)), 0.05)
        ops.add(Sphere(fc + up * 1.6, 0.32), 0.05)
    f.apply_ops(ops.ops)
    ops = OpList()
    RING = (((7.6, 4.6), 2.0, 0.95), ((8.6, 1.2), 1.3, 0.7), ((5.2, 7.8), 1.5, 0.8), ((-8.4, 2.4), 1.7, 0.85), ((-6.8, 6.0), 1.2, 0.65), ((8.2, -3.6), 1.1, 0.6))
    for c, hgt, rc in RING:
        b0 = np.array([c[0], c[1], T])
        top = b0 + np.array([0.15, 0.1, hgt])
        ops.add(Cone(b0, top, config.fdm_pick(0.34, 0.55), config.fdm_pick(0.28, 0.5)), 0.12)          # stalk
        ops.add(Ellipsoid(top + up * 0.15, (rc, rc, max(rc * 0.62, 0.55))), 0.15)                                    # cap
    for c, r in (((-6.0, -7.4), 0.6), ((-4.2, -8.6), 0.42), ((3.0, 9.4), 0.55), ((8.8, -1.0), 0.45), ((-3.4, 3.6), 0.5),
                 ((2.0, -9.4), 0.4)):
        ops.add(Displace(Ellipsoid((c[0], c[1], T + 0.15), (r * 1.2, r, r * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))),
                         lambda X, Y, Z: 0.05 * n2(X, Y, Z), 0.05), 0.15)
    f.apply_ops(ops.ops)
    if not config.FDM:  # gills under the toadstool caps
        gills = []
        for c, hgt, rc in RING:
            ctr = np.array([c[0] + 0.15, c[1] + 0.1, T + hgt + 0.1])
            for k in range(10):
                a = 2 * math.pi * k / 10
                d = np.array([math.cos(a), math.sin(a), 0.0])
                gills.append(("sub", Cone(ctr + d * rc * 0.4 - up * 0.42, ctr + d * rc * 0.95 - up * 0.22, 0.04), 0.02))
        f.apply_ops(gills)

    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    fig = f.to_manifold()

    global FIG_TOP
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + fig
    FIG_TOP = out.bounding_box()[5] - H
    return out


def measure_height(m):
    return FIG_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), FIG_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/faerie_dragon.py",
#  "items": [
#   {"id": "detail:faerie_dragon", "name": "Faerie Dragon", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/faerie_dragon.jpg", "hp": 14, "armor_class": 15, "challenge": 2.0, "stat_block": "Faerie Dragon (Monster Manual 2014)", "engraved": "HP 14",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["piercing"],
#     "environment": ["feywild", "forest"],
#     "features": ["butterfly wings", "claws", "digitigrade", "fangs", "frill", "horns", "scales", "spines", "tail"],
#     "gear": ["flowers", "stone", "toadstools"],
#     "pose": ["perched, forefeet on a stone, wings spread"],
#     "race": ["faerie dragon"],
#     "role": ["trickster"]}}
#  ]}
# ///

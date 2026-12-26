"""Satyr Revelmaster, Medium, 25 mm base: the master of the revels, a stout old satyr roaring a toast with one hoof up
on a cask of wine that is emptying itself over the forest floor.

Pose: weight on the right leg, the left hoof planted on the cask, chest and belly thrown out. The right hand holds a
thyrsus (a tall staff wound with ivy and topped with a pine cone) planted on the ground; the left throws a goblet up
over the head, the wine slopping over its rim. The head is tipped back, mouth wide open.

Body: the Satyr's goat legs and hooves (`satyr._hoof_ops`, `bugbear.StrandFur`) under a heavier trunk: a round drinker's
belly with a deep navel, a soft chest, thick arms. Ram's horns coil a full turn round the ears, ridged with growth
rings. A full beard falls in curling locks to the chest. A wreath of vine leaves with bunches of grapes at the temples.

Dress: a leopard's pelt hung down the back from the shoulders (rosettes, a ragged hem), its forepaws knotted on the
chest; a rope belt with a drinking horn at the right hip.

Base: forest earth; a hooped oak cask on its side, wine pouring out of its bung into a spreading puddle, a bunch of
grapes and a dropped set of panpipes. No SRD stat block, so the base carries the name only.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix, smax
from detailed.biped import grad, grip_ops, lerp, limb_ops, rays_points, tube
from detailed.bugbear import StrandFur
from detailed.canine import FlatCone, FurRegion, _basis, _n, _tip, fur_pass
from detailed.folk import Torus
from detailed.human import head_ops, two_bone
from detailed.kobold import catmull
from detailed.satyr import _hoof_ops, _leaf

META = {"name": "Satyr Revelmaster", "diam": 25.0, "size": "M", "height": 28.1, "color": (150, 116, 92)}
TAGS = {"category": "monster", "race": "satyr", "creature_type": "fey", "role": "reveller",
        "weapons": ["thyrsus"], "gear": ["goblet", "leopard pelt", "vine wreath", "grapes", "drinking horn", "rope belt",
                                         "wine cask", "panpipes"],
        "armor": "none", "features": ["ram horns", "goat legs", "hooves", "fur", "beard", "pot belly",
                                      "pointed ears", "open mouth"],
        "pose": "raising a toast, hoof on a wine cask"}

INFO = {}
UP = np.array([0, 0, 1.0])


def _rf(r):
    return config.r_feature(r)


def _ram_horn(f, P, sx):
    """Ram's horn: from the forehead up, back and down round the ear, its tip coming forward beside the cheek."""
    th = np.radians(np.linspace(62, 385, 30))  # 90: up, 180: back, 270: down, 360: forward
    pts, rs = [], []
    for i, a in enumerate(th):
        t = i / (len(th) - 1)
        r = 1.95 - 0.5 * t
        pts.append(P((sx * (1.15 + 2.0 * t ** 0.8), 0.55 - r * math.cos(a), 0.55 + r * math.sin(a))))
        rs.append(max(0.88 * (1 - t) ** 0.55, config.fdm_pick(0.34, 0.52)))
    tube(f, pts, rs, k=0.06)
    for i in range(2, len(pts) - 3, config.fdm_pick(2, 4)):
        tg = _n(pts[i + 1] - pts[i - 1])
        w = config.fdm_pick(0.05, 0.12)
        f.add(Cone(pts[i] - tg * w, pts[i] + tg * w, rs[i] + 0.09), k=0.05)
    return max(p[2] + r for p, r in zip(pts, rs))


def _grapes(f, top, down, n, r, rng, spread=1.0):
    """Hanging bunch of grapes: a tapering cone of berries round a solid core."""
    top, down = np.asarray(top, float), _n(down)
    M = _basis(down, (0, -1, 0.01))
    ln = r * (1.5 + 0.42 * n ** 0.75)
    f.add(Cone(top, top + down * ln, r * 1.2 * spread, r * 0.7), k=0.05)
    for i in range(n):
        t = (i + 0.5) / n
        a = i * 2.4 + rng.uniform(-0.2, 0.2)
        q = top + down * ln * t + (M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)) * r * (1.5 * (1 - t) + 0.4) * spread
        f.add(Sphere(q, r), k=0.03)
    f.add(Sphere(top + down * (ln + r * 0.5), r), k=0.03)


def build(seed=57):
    rng = np.random.default_rng(seed)
    fine = not config.FDM
    D = META["diam"]
    _, H, R_top = base_dims(D)
    Z = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 37.5), config.vox(config.fdm_pick(0.103, 0.107)))
    n1 = Noise3(0.9, seed + 1)
    skin = lambda X, Y, Z_: 0.02 * n1(X, Y, Z_)  # noqa: E731
    AMP = 0.03
    lean = rot_matrix(-7, 3, 8)
    pc = Z(-0.5, 1.2, 13.6)
    tor = lambda q: pc + lean @ np.asarray(q, float)  # noqa: E731
    L_ = lambda v: lean @ np.asarray(v, float)  # noqa: E731
    E = lambda q, r, R=None: Displace(Ellipsoid(tor(q), r, lean if R is None else lean @ R), skin, AMP)  # noqa: E731

    # --------------------------------------------------------------- trunk
    ops = [("add", Ellipsoid(tor((0, 0.15, 0)), (2.85, 2.25, 2.0), lean), 0.0),
           ("add", E((0, -0.85, 2.75), (2.75, 2.45, 2.45)), 0.8),  # belly
           ("add", E((0, 0.05, 5.7), (3.0, 2.0, 2.3)), 1.0),  # ribcage
           ("add", E((0, 0.5, 6.7), (2.8, 1.35, 1.8)), 0.9)]  # upper back
    sh = {-1: tor((-3.3, 0.2, 7.0)), 1: tor((3.25, 0.1, 7.6))}
    for sx in (-1, 1):
        ops += [("add", Displace(Sphere(sh[sx], 1.3), skin, AMP), 0.8),
                ("add", E((sx * 1.4, -1.45, 5.95), (1.4, 0.7, 1.0), rot_matrix(10, 0, sx * 12)), 0.4),  # soft chest
                ("add", Cone(tor((sx * 0.45, -1.35, 7.7)), tor((sx * 2.8, -0.4, 7.7)), 0.32), 0.35),  # collarbones
                ("add", E((sx * 2.15, 0.3, 2.1), (0.8, 1.3, 0.8)), 0.5)]  # flanks over the belt
    hc = tor((-0.1, -0.6, 11.2))
    hR = rot_matrix(-14, 0, 6)
    ops.append(("add", Displace(Cone(tor((0, 0.3, 7.4)), hc + hR @ np.array([0, 0.35, -1.6]), 1.5, 1.2), skin, AMP), 0.6))
    hb, hdet, P = head_ops({"hs": 1.05, "head": hc, "Rh": hR}, ears=False, hair="none", jaw=1.1)
    hdet = hdet[:-2]  # the lips give way to an open mouth
    ops += hb
    ops.append(("add", Ellipsoid(P((0, -1.35, -2.3)), (1.2, 1.0, 0.75), hR), 0.4))  # dropped jaw
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(P((sx * 1.12, -1.75, -0.65)), (0.62, 0.55, 0.5), hR), 0.25))  # laughing cheeks

    # --------------------------------------------------------------- goat legs
    cask_c, cask_r, cask_top = np.array([4.4, -4.0]), 2.35, 4.75
    spec = {-1: dict(hip=tor((-1.75, 0.3, -0.3)), hock=Z(-3.0, 2.9, 4.6), fet=Z(-3.2, 1.2, 1.85),
                     htop=Z(-3.3, 0.35, 1.05), hbot=Z(-3.35, -0.05, 0.0), fwd=(-0.2, -1.0, 0)),
            1: dict(hip=tor((1.75, 0.3, -0.3)), hock=Z(3.9, 0.3, 9.0), fet=Z(4.2, -2.1, 6.75),
                    htop=Z(4.35, -3.2, 5.9), hbot=Z(4.4, -3.75, cask_top - 0.2), fwd=(0.12, -1.0, 0))}
    legs, hoof_cut = {}, []
    for sx, S in spec.items():
        knee, _ = two_bone(S["hip"], S["hock"], 5.3, 4.9, (sx * 0.3, -1.0, 0.25))
        J = [S["hip"], knee, S["hock"], S["fet"], S["htop"]]
        legs[sx] = J
        ops += limb_ops(J, [1.95, 1.05, 0.74, 0.56, 0.56], k=0.4, knuckle=1.1)
        ops += [("add", Ellipsoid(lerp(J[0], J[1], 0.42) + np.array([0, 0.35, 0]), (2.05, 2.1, 2.9), _basis(J[1] - J[0], (0, -1, 0))), 0.7),
                ("add", Ellipsoid(lerp(J[1], J[2], 0.3) + np.array([0, 0.35, 0.05]), (1.1, 1.2, 1.9), _basis(J[2] - J[1], (0, 1, 0))), 0.45),
                ("add", Sphere(J[2] + np.array([0, 0.25, 0.1]), 0.68), 0.25),
                ("add", Sphere(J[3] + np.array([0, 0.12, 0]), 0.62), 0.2)]
        a, c = _hoof_ops(S["htop"], S["hbot"], S["fwd"])
        ops += a
        hoof_cut += c
    tb, tt = tor((0, 1.6, 0.0)), tor((0.2, 2.7, -2.4))
    ops.append(("add", Cone(tb, tt, 0.8, 0.5), 0.4))

    # --------------------------------------------------------------- arms
    st0, st1 = Z(-7.4, -4.0, -0.3), Z(-6.7, -2.9, 30.0)  # thyrsus
    st_ax = _n(st1 - st0)
    r_st = config.fdm_pick(0.5, 0.62)
    gr = lerp(st0, st1, 0.62)
    gb_ax = _n(np.array([0.28, -0.12, 1.0]))  # goblet axis
    gb = Z(6.3, -1.6, 26.6)  # hand on its stem
    out_r = _n(np.array([-0.35, 0.75, -0.1]))
    out_l = _n(np.array([0.1, 0.9, -0.35]))
    hands = {-1: gr + out_r * 1.35, 1: gb + out_l * 1.1 - gb_ax * 0.4}
    arms = {}
    for sx, pole in ((-1, (-0.7, 0.8, -0.9)), (1, (1.0, 0.5, -0.5))):
        el, w = two_bone(sh[sx], hands[sx], 4.6, 4.3, pole)
        arms[sx] = (el, w)
        ops += limb_ops([sh[sx], el, w], [1.12, 0.82, 0.6], k=0.35)
        ops.append(("add", Displace(Ellipsoid(lerp(sh[sx], el, 0.45), (1.12, 1.05, 1.8), _basis(el - sh[sx], (0, -1, 0.1))), skin, AMP), 0.4))
        ops.append(("add", Ellipsoid(lerp(el, w, 0.32), (0.92, 0.86, 1.5), _basis(w - el, (0, 1, 0.1))), 0.35))
    f.apply_ops(ops)

    # --------------------------------------------------------------- leopard pelt down the back
    hem = Noise3(1.3, seed + 5)

    def pelt_y(x, z):
        u = np.clip((8.2 - z) / 13.0, 0, 1)  # 0 at the shoulders, 1 at the hem
        return 1.5 + 2.1 * np.sin(np.minimum(u * 2.2, 1.57)) + 0.8 * u - 0.075 * x * x * (1 - 0.65 * u) + 0.42 * u * np.cos(x * 1.75 + 0.6)

    def pelt_w(z):
        u = np.clip((8.2 - z) / 13.0, 0, 1)
        return 3.3 + 0.9 * u + 0.5 * np.sin(z * 1.1) * u

    def pelt(X, Y, Z_):
        dx, dy, dz = X - pc[0], Y - pc[1], Z_ - pc[2]
        x = lean[0, 0] * dx + lean[1, 0] * dy + lean[2, 0] * dz
        y = lean[0, 1] * dx + lean[1, 1] * dy + lean[2, 1] * dz
        z = lean[0, 2] * dx + lean[1, 2] * dy + lean[2, 2] * dz
        ys, w = pelt_y(x, z), pelt_w(z)
        t = config.fdm_pick(0.6, 0.98)
        low = -5.0 + 1.0 * np.cos(x * 1.7) + 0.7 * hem(x, x * 0, x * 0 + 3.0)
        return 0.75 * smax(np.abs(y - ys) - t, np.maximum(np.maximum(np.abs(x) - w, z - 8.1), low - z), 0.45)
    f.add(Func(pelt, tor((0, 2, 1.5)) - np.array([6.5, 6.0, 8.5]), tor((0, 2, 1.5)) + np.array([6.5, 6.0, 8.5])), k=0.3)
    if not fine:  # rounded side edges
        for sx in (-1, 1):
            tube(f, [tor((sx * (pelt_w(z) - 0.35), pelt_y(sx * (pelt_w(z) - 0.35), z), z)) for z in np.arange(-4.4, 7.6, 0.8)], 0.78, k=0.2)
    for sx in (-1, 1):  # rolled over the shoulders, forepaws knotted on the chest
        roll = catmull([tor((sx * 2.4, 1.7, 7.3)), tor((sx * 2.35, 0.5, 8.3)), tor((sx * 1.9, -1.2, 7.7)), tor((sx * 0.3, -2.35, 6.4))], 4)
        tube(f, roll, np.linspace(0.95, 0.62, len(roll)), k=0.25)

    # --------------------------------------------------------------- fur
    regions = []
    for sx, (Hp, K, A, Ft, _Ht) in legs.items():
        regions += [StrandFur([(Hp + UP, lerp(Hp, K, 0.95), 2.7)], (0, 0.25, -1.0), 0.65, 1.3, 0.22, seed + 10 + sx, tier=0.9, strand=0.3),
                    StrandFur([(K, A, 1.7)], _n(A - K) + np.array([0, 0, -0.6]), 0.5, 0.9, 0.16, seed + 20 + sx, tier=0.8, strand=0.28),
                    StrandFur([(A, Ft, 1.1)], _n(Ft - A), 0.4, 0.6, 0.08, seed + 30 + sx, tier=0.7, strand=0.24)]
    regions.append(StrandFur([(tor((0, 0.2, 0.2)), tor((0, 0.3, -1.2)), 2.9)], (0, 0.2, -1.0), 0.6, 1.2, 0.2, seed + 40, tier=0.9))
    regions.append(StrandFur([(tb, tt, 1.1)], _n(tt - tb), 0.4, 0.8, 0.15, seed + 41, tier=0.9))
    regions.append(StrandFur([(tor((-1.6, 3.6, 6.5)), tor((-2.0, 4.4, -4.0)), 2.6), (tor((1.6, 3.6, 6.5)), tor((2.0, 4.4, -4.0)), 2.6)], (0, 0.1, -1.0), 0.5, 1.3, config.fdm_pick(0.1, 0.06), seed + 42, tier=0.8, strand=0.26))
    none = FurRegion([], (0, 0, 1), 1.0, 1.0, 0.0, seed)
    fur_pass(f, regions, none, quiet=[(tor((0, -1.2, 3.4)), tor((0, -0.4, 9.0)), 3.0)], band=0.9)

    wc = tor((0, 0, 1.0))
    for a in np.radians(np.arange(0, 360, 18) + rng.uniform(-5, 5, 20)):  # ragged fringe under the belly
        d = L_([math.cos(a), math.sin(a), 0.0])
        if d[1] > 0.45:
            continue  # under the pelt
        q = f.surface_point(wc, d, t_max=5.0)
        if q is not None:
            f.add(Cone(q - d * 0.35, q + d * 0.25 - UP * rng.uniform(1.2, 1.9), _rf(0.55), _tip(0.22)), k=0.18)
    for sx, J in legs.items():  # feathering and dewclaws behind the fetlock
        fw = _n(np.array([*spec[sx]["fwd"][:2], 0.0]))
        sd = np.cross(fw, UP)
        for a in np.radians((-70, -35, 0, 35, 70)):
            d = -fw * math.cos(a) + sd * math.sin(a)
            q = J[3] + d * 0.4
            f.add(Cone(q + UP * 0.35, q + d * 0.45 - UP * 0.8, _rf(0.4), _tip(0.24)), k=0.12)
    for dx, dy, dz in ((0, 0.2, -1.3), (-0.5, 0.1, -0.9), (0.5, 0.1, -0.9)):  # tail tuft
        f.add(Cone(tt - _n(tt - tb) * 0.3, tt + np.array([dx, dy, dz]), 0.6, _tip(0.28)), k=0.12)
    for op, p, k in hoof_cut:
        f.apply(p, op, k)
    if not fine:  # keep only the front of the cleft, so the toes do not stand as thin plates
        for S in spec.values():
            f.add(Ellipsoid(S["hbot"] + _n(S["fwd"]) * 0.3 + UP * 0.6, (0.6, 0.85, 0.6)), k=0.1)
    # rosettes on the pelt: broken rings of pits round a raised centre
    for zc in np.arange(-3.2, 7.0, 1.75 if fine else 2.6):
        for xc in np.arange(-3.0, 3.1, 1.75 if fine else 2.6):
            x = xc + (0.8 if int(round(zc * 4)) % 2 else 0.0) + rng.uniform(-0.2, 0.2)
            q = f.surface_point(tor((x, 0.8, zc)), L_((0, 1.0, 0)), t_max=6.0)
            if q is None or abs(x) > 3.4:
                continue
            nn = grad(f, q)
            B = _basis(nn, (0, 0, 1))
            rr = config.fdm_pick(0.48, 0.7)
            for a in np.radians(np.arange(0, 290, config.fdm_pick(36, 48)) + rng.uniform(0, 360)):
                f.sub(Sphere(q + (B[:, 0] * math.cos(a) + B[:, 1] * math.sin(a)) * rr + nn * 0.08, config.fdm_pick(0.17, 0.24)), k=0.04)
    # knot of the paws on the chest
    kn = f.surface_point(tor((0, 0, 6.2)), L_((0, -1, 0)), t_max=6.0)
    f.add(Ellipsoid(kn, (0.85, 0.65, 0.7), lean), k=0.12)
    for sx in (-1, 1):
        e = f.surface_point(tor((sx * 0.8, 0, 4.5)), L_((0, -1, 0)), t_max=6.0) + L_((0, -0.12, 0))
        f.add(Cone(kn, e, 0.5, 0.55), k=0.12)
        f.add(Ellipsoid(e, (0.68, 0.52, 0.62), lean), k=0.12)
        for j in (-1, 0, 1):  # toes
            f.add(Sphere(e + L_((j * 0.38, -0.12, -0.55)), _rf(0.29)), k=0.06)

    # --------------------------------------------------------------- belly and face
    nv = f.surface_point(tor((0, -0.5, 2.5)), L_((0, -1, -0.05)), t_max=6.0)
    f.sub(Ellipsoid(nv, (0.3, 0.5, 0.36), lean), k=0.15)
    for op, p, k in hdet:
        f.apply(p, op, k)
    for sx in (-1, 1):
        # moustache and bushy brows
        tube(f, [P((sx * 0.12, -2.5, -1.12)), P((sx * 0.85, -2.4, -1.12)), P((sx * 1.7, -1.9, -0.95))], config.fdm_pick(1.0, 1.15) * np.array([0.33, 0.36, 0.3]), k=0.1)
        tube(f, [P((sx * 0.3, -2.25, 0.72)), P((sx * 0.8, -2.15, 0.85)), P((sx * 1.4, -1.7, 0.35))], config.fdm_pick(1.0, 1.25) * np.array([0.26, 0.3, 0.22]), k=0.08)
    # beard: curling locks from the jaw line to the chest
    f.add(Ellipsoid(P((0, -1.35, -3.55)), (1.35, 0.8, 1.0), hR), k=0.3)
    for i, a in enumerate(np.linspace(-1, 1, 9)):
        root = P((a * 1.85, -1.75 + 1.35 * a * a, -3.15 + 2.0 * a * a))
        ln = 3.0 - 1.35 * abs(a) + (0.35 if i % 2 else 0)
        s_ = 1 if i % 2 else -1
        pts = catmull([root, root + np.array([a * 0.45 + s_ * 0.2, -0.45, -ln * 0.4]), root + np.array([a * 0.4 - s_ * 0.25, -0.35, -ln * 0.8]),
                       root + np.array([a * 0.3 + s_ * 0.25, -0.75, -ln])], 4)
        tube(f, pts, np.linspace(0.58, config.fdm_pick(0.3, 0.52), len(pts)), k=0.1)
    f.sub(Ellipsoid(P((0, -2.3, -2.05)), np.array([0.98, 1.2, config.fdm_pick(0.78, 0.9)]), hR), k=0.12)  # roaring mouth
    f.add(Ellipsoid(P((0, -1.7, config.fdm_pick(-2.6, -2.85))), (0.55, 0.75, 0.3), hR @ rot_matrix(12, 0, 0)), k=0.08)  # tongue
    if fine:
        f.add(Box(P((0, -1.95, -1.42)), (0.6, 0.35, 0.18), 0.08, hR), k=0.05)  # upper teeth
    # hair at the back and sides
    for _ in range(config.fdm_pick(130, 70)):
        az, z_ = rng.uniform(-math.pi, math.pi), rng.uniform(-0.55, 1.0)
        c = math.sqrt(max(0.0, 1 - z_ * z_))
        dl = np.array([math.sin(az) * c, -math.cos(az) * c, z_])
        if dl[1] < 0.05 and dl[2] < 0.55:
            continue
        q = f.surface_point(hc, hR @ dl, t_max=2.9)
        if q is not None:
            rc = config.fdm_pick(rng.uniform(0.38, 0.52), 0.56)
            f.add(Sphere(q + hR @ dl * rc * 0.25, rc), k=0.08)
    crown = max(_ram_horn(f, P, sx) for sx in (-1, 1))
    for sx in (-1, 1):  # ears through the coil of the horns
        b0, tip = P((sx * 1.7, 0.1, 0.05)), P((sx * 4.3, -0.15, 0.55))
        f.add(FlatCone(b0, tip, 0.7, 0.2 if fine else 0.5, config.fdm_pick(0.75, 1.05), hR[:, 2], rr=0.14), k=0.2)
    # vine wreath, leaves and grapes at the temples
    ring = []
    for a in np.radians(np.arange(-165, 166, 22)):
        q = f.surface_point(hc, hR @ np.array([math.sin(a) * 0.74, -math.cos(a) * 0.74, 0.68]), t_max=3.4)
        if q is not None:
            ring.append(q)
    tube(f, ring, _rf(0.3), k=0.08)
    for i in range(1, len(ring) - 1):
        nn = _n(ring[i] - hc)
        tg = _n(ring[i + 1] - ring[i - 1]) * (1 if i % 2 else -1)
        _leaf(f, ring[i], ring[i] + _n(tg * 0.7 + nn * 0.35 + UP * 0.45) * 1.55, nn, r=0.62, t=config.fdm_pick(0.95, 1.2), veins=False)
    for sx in (-1, 1):
        q = f.surface_point(hc, hR @ _n(np.array([sx * config.fdm_pick(0.42, 0.72), -0.72, config.fdm_pick(0.62, 0.8)])), t_max=5.0)
        _grapes(f, q + UP * 0.1, hR @ np.array([sx * 0.35, -0.25, -1.0]), config.fdm_pick(6, 4), config.fdm_pick(0.34, 0.5), rng, 0.7)

    # --------------------------------------------------------------- thyrsus
    tube(f, [st0, lerp(st0, st1, 0.3) + np.array([0.12, 0, 0]), lerp(st0, st1, 0.7) - np.array([0.08, 0, 0]), st1], r_st, k=0.05)
    u, v = _basis(st_ax, (0, 1, 0))[:, 0], _basis(st_ax, (0, 1, 0))[:, 1]
    Ls = float(np.linalg.norm(st1 - st0))
    for lo, hi in ((0.1, 0.53), (0.71, 0.97)):  # ivy climbing the staff on either side of the hand
        n = int((hi - lo) * 70)
        vine = []
        for i in range(n + 1):
            t = lo + (hi - lo) * i / n
            a = t * Ls * 0.95
            d = u * math.cos(a) + v * math.sin(a)
            p = lerp(st0, st1, t) + d * (r_st + 0.08)
            vine.append(p)
            if i % 4 == 2:
                tg = np.cross(st_ax, d)
                _leaf(f, p, p + _n(tg * (0.8 if i % 8 == 2 else -0.8) + st_ax * 0.55 + d * 0.15) * 1.5, d, r=0.66, t=config.fdm_pick(0.95, 1.2), veins=False)
        tube(f, vine, _rf(0.24), k=0.05)
    pc0 = st1 + st_ax * 0.1  # pine cone: scales in a golden-angle spiral
    f.add(Ellipsoid(pc0 + st_ax * 1.7, (1.15, 1.15, 1.95), _basis(st_ax, (0, 1, 0))), k=0.15)
    f.add(Cone(pc0 - st_ax * 0.25, pc0 + st_ax * 0.1, 0.8), k=0.1)
    ns = config.fdm_pick(44, 24)
    for i in range(ns):
        t = 0.06 + 0.9 * i / ns
        a = i * 2.39996
        zc = -1.95 + 3.9 * t
        rr = 1.15 * math.sqrt(max(0.0, 1 - (zc / 1.95) ** 2))
        d = u * math.cos(a) + v * math.sin(a)
        q = pc0 + st_ax * (1.7 + zc) + d * rr
        f.add(Cone(q - d * 0.3 - st_ax * 0.15, q + d * 0.05 + st_ax * 0.2, config.fdm_pick(0.42, 0.56), config.fdm_pick(0.32, 0.5)), k=0.04)
    f.apply_ops(grip_ops(gr, st_ax, out_r, r_st, s=1.05))
    f.add(Cone(arms[-1][1], gr + out_r * (r_st + 0.7), 0.62, 0.7), k=0.25)

    # --------------------------------------------------------------- goblet, held by the stem, slopping over
    G = _basis(gb_ax, (0, 1, 0))
    gp = lambda x, y, z: gb + G @ np.array([x, y, z], float)  # noqa: E731
    f.add(Cone(gp(0, 0, -1.7), gp(0, 0, 1.6), 0.48), k=0.05)
    f.add(Ellipsoid(gp(0, 0, -1.75), (1.35, 1.35, config.fdm_pick(0.42, 0.55)), G), k=0.15)  # foot
    f.add(Ellipsoid(gp(0, 0, 3.0), (1.75, 1.75, 1.75), G), k=0.2)
    f.add(Cone(gp(0, 0, 3.1), gp(0, 0, 3.5), 1.75, 1.85), k=0.1)
    f.sub(Box(gp(0, 0, 6.4), (3, 3, 2.2), 0.0, G), k=0.0)  # level rim
    f.add(Torus(gp(0, 0, 4.1), gb_ax, 1.62, _rf(0.34)), k=0.05)
    f.add(Torus(gp(0, 0, 2.6), gb_ax, 1.66, _rf(0.3)), k=0.05)
    f.sub(Ellipsoid(gp(0, 0, 4.5), (1.3, 1.3, 0.75), G), k=0.08)
    for a in np.radians(np.arange(0, 360, 45)):  # gadroons on the bowl
        f.add(Ellipsoid(gp(1.25 * math.cos(a), 1.25 * math.sin(a), 1.95), (0.36, 0.36, 0.62), G), k=0.06)
    f.add(Ellipsoid(gp(0.7, -0.4, 4.1), (1.0, 0.95, 0.55), G), k=0.2)  # wave of wine at the rim
    a0 = gp(1.35, -0.75, 4.35)
    tube(f, [gp(0.6, -0.3, 4.2), a0, a0 + np.array([0.6, -0.35, -0.7]), a0 + np.array([0.7, -0.42, -2.0])], [0.55, 0.58, 0.5, _rf(0.36)], k=0.15)
    f.add(Sphere(a0 + np.array([0.7, -0.42, -2.15]), 0.5), k=0.15)  # drop
    for x, y, z, ex, ey, ez in ((0.7, 0.3, 4.2, 1.5, 0.9, 5.2), (0.2, -0.8, 4.2, 0.5, -1.7, 5.4), (-0.4, 0.2, 4.1, -0.7, 0.2, 4.9)):
        f.add(Cone(gp(x, y, z), gp(ex, ey, ez), 0.7, _rf(0.36)), k=0.3)  # tongues of wine thrown up
    f.apply_ops(grip_ops(gb, gb_ax, out_l, 0.48, s=1.0))
    f.add(Cone(arms[1][1], gb + out_l * 1.05, 0.62, 0.7), k=0.25)

    # --------------------------------------------------------------- rope belt, drinking horn
    belt = rays_points(f, [(tor((0, 0, 0.75)), L_((math.cos(a), math.sin(a), 0))) for a in np.radians(np.arange(-205, 26, 9))], off=0.0, t_max=5.5)
    pts = [p for p, _nn in belt]
    tube(f, pts, _rf(0.36), k=0.06)
    if fine:
        for a, b in zip(pts[:-1], pts[1:]):  # lay of the rope
            f.add(Ellipsoid((a + b) / 2, (0.32, 0.4, 0.48), _basis(b - a + UP * 0.35, UP)), k=0.03)
    q = f.surface_point(tor((0, 0, 0.75)), L_((-1, -0.45, 0)), t_max=5.5)
    horn = catmull([q + np.array([-0.3, -0.2, -0.3]), q + np.array([-0.75, -0.35, -1.8]), q + np.array([-0.6, -0.85, -3.3]), q + np.array([-0.2, -1.7, -4.2])], 5)
    rs = np.linspace(0.95, config.fdm_pick(0.34, 0.52), len(horn))
    tube(f, horn, rs, k=0.08)
    ax = _n(horn[0] - horn[1])
    f.add(Torus(horn[0] + ax * 0.45, ax, 0.72, _rf(0.32)), k=0.06)
    f.sub(Sphere(horn[0] + ax * config.fdm_pick(1.0, 1.15), config.fdm_pick(0.62, 0.5)), k=0.05)

    # --------------------------------------------------------------- clip and mesh
    Xg, Yg, Zg = f.grid()
    f.d = np.maximum(f.d, np.maximum((H - 0.6) - Zg, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.15))).astype(np.float32)
    f.fill_voids()
    INFO["crown"] = float(crown - H)
    body = f.to_manifold()

    # --------------------------------------------------------------- base: cask, wine, grapes, panpipes
    g = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 6.5), config.vox(0.12))
    cx = _n(np.array([0.62, 0.78, 0.0]))  # cask axis; the head with the bung faces front right
    side = np.cross(UP, cx)
    cc = np.array([cask_c[0], cask_c[1], H + cask_top - cask_r - 0.05])
    hl = 3.1

    def cask(X, Y, Z_):
        dx, dy, dz = X - cc[0], Y - cc[1], Z_ - cc[2]
        a = dx * cx[0] + dy * cx[1]
        b = dx * side[0] + dy * side[1]
        r = np.sqrt(b * b + dz * dz)
        R = cask_r - 0.055 * a * a
        phi = np.arctan2(dz, b) * 14 / (2 * math.pi)
        groove = config.fdm_pick(0.1, 0.16) * np.clip(1 - np.abs(phi - np.round(phi)) / 0.09, 0, 1)
        hoop = np.zeros_like(r)
        for h0 in (-2.55, -1.35, 1.35, 2.55):
            hoop = np.maximum(hoop, np.clip((0.33 - np.abs(a - h0)) / 0.08, 0, 1))
        d = r - (R - groove * (1 - hoop) + 0.17 * hoop)
        d = np.maximum(d, np.abs(a) - hl)
        recess = np.maximum(r - (R - config.fdm_pick(0.5, 0.8)), (hl - 0.35) - np.abs(a))  # sunken heads
        return 0.9 * np.maximum(d, -recess)
    g.add(Func(cask, cc - 4.4, cc + 4.4))
    for s_ in (-1, 1):  # chocks
        g.add(Ellipsoid(np.array([*(cc[:2] + cx[:2] * s_ * 1.2 + side[:2] * 1.7), H + 0.2]), (1.0, 0.8, 0.8)), k=0.15)
        g.add(Ellipsoid(np.array([*(cc[:2] + cx[:2] * s_ * 1.2 - side[:2] * 1.7), H + 0.2]), (1.0, 0.8, 0.8)), k=0.15)
    fr = -cx
    bung = cc + fr * (hl - 0.3) + UP * 0.1
    g.add(Cone(bung, bung + fr * 0.75, 0.75, 0.68), k=0.08)
    pud = np.array([*(bung + fr * 2.6 - side * 0.6)[:2], H])
    tube(g, [bung + fr * 0.5, bung + fr * 1.2 - UP * 0.1, bung + fr * 1.75 - UP * 1.0, np.array([*(bung + fr * 1.95)[:2], H + 0.2])], [0.55, 0.58, 0.55, 0.75], k=0.12)
    Xp, Yp = pud[0], pud[1]
    edge = Noise3(2.2, seed + 8)

    def wine(X, Y, Z_):
        dx, dy = (X - Xp) / 1.6, Y - Yp
        r = np.sqrt(dx * dx + dy * dy)
        d0 = np.sqrt((X - bung[0] - fr[0] * 1.95) ** 2 + (Y - bung[1] - fr[1] * 1.95) ** 2)
        rip = 0.09 * np.cos(d0 * 3.6) * np.exp(-d0 / 3.5)
        return 0.7 * smax(Z_ - (H + 0.5 + rip), r - (2.7 + 0.7 * edge(X, Y, X * 0)), 0.8)
    g.add(Func(wine, (Xp - 5.8, Yp - 3.6, H - 0.7), (Xp + 5.8, Yp + 3.6, H + 0.9)), k=0.12)
    _grapes(g, np.array([-7.6, 3.4, H + 0.55]), (0.75, 0.7, 0.0), 15, config.fdm_pick(0.48, 0.56), rng)
    _leaf(g, np.array([-7.7, 3.3, H + 0.7]), np.array([-9.2, 1.5, H + 0.65]), UP, r=1.0, t=config.fdm_pick(0.7, 1.0))
    pr = config.fdm_pick(0.42, 0.54)
    for i, ln in enumerate((4.2, 3.7, 3.2, 2.8, 2.4, 2.0)):  # panpipes dropped behind
        a = np.array([4.2 + 0.2 * i, 5.0 + (2 * pr) * i * 0.96, H + 0.5])
        g.add(Cone(a, a + np.array([ln * 0.98, -ln * 0.2, 0]), pr), k=0.04)
    g.add(Box((5.35, 5.0 + pr * 5, H + 0.55), (config.fdm_pick(0.2, 0.35), pr * 5.6, pr + 0.12), 0.1, rot_matrix(0, 0, -12)), k=0.04)
    for (x, y, r) in [(-9.4, -2.2, 0.6), (-1.0, 9.8, 0.6), (9.9, 2.4, 0.55), (-4.6, 8.4, 0.7), (1.2, 7.2, 0.5)]:
        g.add(Ellipsoid((x, y, H), (r, r * 0.85, r * 0.7), rot_matrix(0, 0, x * 13)), k=0.2)
    Xg, Yg, Zg = g.grid()
    g.d = np.maximum(g.d, np.maximum((H - 0.6) - Zg, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.05))).astype(np.float32)
    g.fill_voids()
    base, _ = textured_base(D, "earth", seed=seed)
    return base + g.to_manifold() + body


def measure_height(m):
    """Top of the horns above the base top (staff and goblet excluded)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/satyr_revelmaster.py",
#  "items": [
#   {"id": "detail:satyr_revelmaster", "name": "Satyr Revelmaster", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.1, "preview": "dnd-minis/previews/detail/satyr_revelmaster.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "forest", "hills", "jungle"],
#     "features": ["beard", "fur", "goat legs", "hooves", "open mouth", "pointed ears", "pot belly", "ram horns"],
#     "gear": ["drinking horn", "goblet", "grapes", "leopard pelt", "panpipes", "rope belt", "vine wreath", "wine cask"],
#     "pose": ["raising a toast, hoof on a wine cask"],
#     "race": ["satyr"],
#     "role": ["reveller"],
#     "weapons": ["thyrsus"]}}
#  ]}
# ///

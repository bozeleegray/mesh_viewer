"""Níðhöggr, Large, 50 mm base: the dragon of Norse mythology that gnaws from beneath at a root of the world tree Yggdrasil, in Niflheim among the serpents of Náströnd. The Völuspá calls it a gleaming adder and a dragon flying, carrying corpses in its feathers. It crouches under the great arched root, jaws clamped on the wood, its feathered wings half raised, the bones and skulls of the dead strewn about it.

Built here:
- Root of Yggdrasil: a gnarled, furrowed root arching from the back-left to the front-right of the base, two
  side roots, and a splintered bitten hollow in its underside.
- Dragon: one seamless tube from the skull down an S-curved neck, through a low body and round the base edge in a
  long tail; four clawed legs; head, hind legs, claws, scale texture and back spines from the Young Dragon
  (`young_dragon.py`), forelegs after the Lindworm (`lindworm.py`).
- Wings: the Griffon's feathered wings (`griffon.feather_wing_ops`), lowered and swept, half raised.
- Corpses: human skulls and long bones (`parts.skull_ops`, `parts.bone_ops`), one skull under a forefoot.

Base (rocky): the dark caves of Niflheim.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Noise3, field_from_ops, frame, rot_matrix
from detailed import young_dragon as yd
from detailed.canine import FlatCone, _n
from detailed.griffon import feather_wing_ops
from detailed.parts import bone_ops, skull_ops
from detailed.undead import Tube, tube_chunks

META = {"name": "Níðhöggr", "diam": 50.0, "size": "L", "height": 14.2, "color": (70, 74, 66)}
TAGS = {"category": "monster", "race": "nidhogg", "creature_type": "dragon", "role": "corpse-gnawer under the world tree",
        "weapons": ["bite", "claws"], "gear": [], "armor": "scale",
        "features": ["dragon", "feathered wings", "gnawing a root", "world tree root", "skulls", "bones", "back spines"],
        "pose": "crouched under an arched root of yggdrasil, gnawing it"}
HEAD_TOP = None

UP = np.array([0.0, 0.0, 1.0])
U = _n((-0.78, -0.62, 0.0))  # along the root, toward its front-right foot
N = np.array([-U[1], U[0], 0.0])  # across the root, toward the front left


class _Placed(Func):
    """A primitive built around the origin, scaled by s, turned by R and moved to c."""

    def __init__(self, p, c, R, s, grow=0.0):
        lo, hi = p.bbox()
        cs = np.array([[x, y, z] for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])])
        w = c + s * cs @ R.T

        def fn(X, Y, Z):
            d = [(X - c[0]) / s, (Y - c[1]) / s, (Z - c[2]) / s]
            q = [R[0, i] * d[0] + R[1, i] * d[1] + R[2, i] * d[2] for i in range(3)]
            return s * p(*q) - grow
        super().__init__(fn, w.min(0), w.max(0))


def _place(ops, c, R, s, grow=0.0):
    return [(op, _Placed(p, np.asarray(c, float), np.asarray(R, float), s, grow if op == "add" else 0.0), k * s) for op, p, k in ops]


def _clip(f, z):
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, z - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)


def _turn(a, b):
    """Right-handed frame (columns) with the first axis along a and the second as near b as possible."""
    a = _n(a)
    b = _n(np.asarray(b, float) - a * (a @ np.asarray(b, float)))
    return np.stack([a, b, np.cross(a, b)], 1)


# ------------------------------------------------------------------ root of Yggdrasil
def root_field(H, seed):
    """The great root: tubes, bark furrows along each limb's axis, and the bitten hollow."""
    Z = lambda x, y, z: (x, y, H + z)  # noqa: E731
    limbs = [([Z(15.0, 11.4, -1.5), Z(11.6, 9.0, 9.6), Z(5.6, 4.6, 15.6), Z(0, 0, 17.0), Z(-5.6, -4.4, 16.2),
               Z(-11.4, -8.6, 10.6), Z(-14.8, -11.4, -1.5)], (4.5, 4.0, 3.7, 3.7, 3.7, 3.9, 4.5)),
             ([Z(8.4, 6.6, 13.2), Z(7.6, 11.8, 9.0), Z(5.0, 15.6, 4.0), Z(3.6, 18.6, -1.2)], (1.8, 1.55, 1.5, 1.5)),
             ([Z(-7.4, -5.6, 14.8), Z(-12.6, -2.0, 11.8), Z(-16.6, 1.0, 5.0), Z(-18.6, 3.0, -1.2)], (1.8, 1.55, 1.5, 1.5)),
             ([Z(12.0, 9.2, 6.5), Z(16.6, 7.0, 3.0), Z(19.8, 5.6, -1.0)], (1.9, 1.55, 1.45))]
    ops, axes = [], []
    for ctrl, rr in limbs:
        P = yd.catmull(ctrl, 10)
        r = np.interp(np.linspace(0, 1, len(P)), np.linspace(0, 1, len(rr)), rr)
        ops.append(("add", Tube(P, list(r), exact=True), 0.9))
        axes.append((P, r))
    for c, rad in (((9.4, 6.4, 12.0), 2.6), ((-9.6, -8.8, 12.8), 2.3), ((-1.0, 0.4, 19.0), 2.2)):  # burls and knuckles
        ops.append(("add", Ellipsoid(Z(*c), (rad, rad, rad * 0.85)), 1.6))
    f = field_from_ops(ops, config.vox(0.16), pad=1.4)
    nB, nF = Noise3(1.7, seed + 3), Noise3(3.0, seed + 4)
    idx = np.nonzero(np.abs(f.d) < 1.2)
    Pb = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    best, ang, along = np.full(len(Pb), 1e9), np.zeros(len(Pb)), np.zeros(len(Pb))
    for C, r in axes:
        L0 = 0.0
        for i in range(len(C) - 1):
            a, e = C[i], C[i + 1] - C[i]
            L = float(np.linalg.norm(e))
            e = e / L
            w = Pb - a
            t = np.clip(w @ e, 0, L)
            q = w - np.outer(t, e)
            dist = np.linalg.norm(q, axis=1) - r[i]
            sel = dist < best
            u_, v_, _w = frame(e)
            best[sel] = dist[sel]
            ang[sel] = np.arctan2(q[sel] @ v_, q[sel] @ u_)
            along[sel] = t[sel] + L0
            L0 += L
    furrow = np.abs(np.sin(ang * 5.0 + along * 0.22 + 1.8 * nB(Pb[:, 0], Pb[:, 1], Pb[:, 2])))
    disp = (config.fdm_pick(0.45, 0.35) * np.clip(1.0 - furrow / 0.5, 0, 1) - 0.14
            + 0.32 * nF(Pb[:, 0], Pb[:, 1], Pb[:, 2]))
    f.d[idx] = (f.d[idx] + disp).astype(np.float32)
    # the gnawed hollow in the underside, either side of the jaws
    G = np.array([-4.0, -3.2, H + 16.6])
    Ru = np.stack([U, N, UP], 1)
    for du, dn, dz, rad in ((3.0, 1.0, -3.7, (1.9, 3.0, 2.1)), (-2.9, 0.8, -3.6, (1.8, 2.8, 2.2)),
                            (4.2, 2.6, -2.2, (1.3, 2.0, 1.5))):
        f.sub(Ellipsoid(G + U * du + N * dn + UP * dz, rad, Ru), k=0.15)
    rng = np.random.default_rng(seed + 9)
    for du in (-4.2, -3.2, 3.0, 4.2, 5.4, 6.4):  # splinters hanging round the bite
        a = G + U * du + N * rng.uniform(0.6, 2.4) + UP * -1.7
        b = a + np.array([rng.uniform(-0.4, 0.4), rng.uniform(-0.4, 0.4), -rng.uniform(2.0, 2.8)])
        f.add(Cone(a, b, 0.65, config.r_feature(0.3)), k=0.15)
    _clip(f, H - 0.6)
    return f


# ------------------------------------------------------------------ dragon
def dragon(H, R_top, seed):
    """Returns (manifold, head top above the base top)."""
    Z = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    t_fin = config.fdm_pick(0.7, 1.1)
    # the head in profile to the front, jaws raised and open into the underside of the root
    K = 1.3  # size of the dragon over the Young Dragon parts it is built from
    fwd = _n((-0.76, -0.12, 0.64))
    hz = _n(UP - fwd * (UP @ fwd))
    hR = np.stack([np.cross(-fwd, hz), -fwd, hz], 1)
    bite = Z(-2.2, -5.9, 10.8)
    hc = bite - K * (hR @ np.array([0, -3.2, -2.5]))
    hb0, det0, info = yd.head_ops(np.zeros(3), np.eye(3), jaw_open=33.0)
    # without the chin frill: its fins made the open lower jaw read as a second spiny tail
    det0 = [o for o in det0 if not (isinstance(o[1], FlatCone) and abs(o[1].b0[0]) < 0.1 and o[1].b0[2] < -2.2)]
    hb, det = _place(hb0, hc, hR, K), _place(det0, hc, hR, K)
    at = lambda q: hc + K * (hR @ np.asarray(q))  # noqa: E731
    info = {"eyes": [(at(o), hR @ d) for o, d in info["eyes"]], "top": at(info["top"]),
            "mouth0": at(info["mouth0"]), "mouth1": at(info["mouth1"])}
    for sx in (-1, 1):  # the corners of the gape, carrying the lower jaw clearly off the skull
        hb.append(("add", Cone(at((sx * 1.2, 0.9, -0.6)), at((sx * 0.9, -0.5, -2.5)), 0.95, 0.75), 0.5))
    hinge = np.array([0, 1.0, -1.15])
    chin = hinge + rot_matrix(33.0, 0, 0) @ (np.array([0, -5.0, -1.95]) - hinge)
    hb.append(("add", Cone(at((0, 0.3, -2.0)), at(chin), 1.75, 1.05), 0.45))  # a deep lower jaw that reads at a distance
    neck = hc + K * (hR @ np.array([0, 1.4, -0.4]))
    ctrl = [neck, neck - fwd * 2.6 + np.array([0.2, 0.0, -0.3]), Z(5.4, -7.4, 7.4), Z(9.0, -8.6, 6.8),
            Z(11.8, -5.6, 7.0), Z(13.4, -1.4, 6.4), Z(16.6, 1.8, 4.4), Z(20.0, -1.8, 2.6), Z(18.8, -9.0, 2.0),
            Z(13.8, -15.2, 1.8), Z(6.0, -19.3, 1.5), Z(-1.8, -20.2, 1.4), Z(-7.4, -18.2, 1.6), Z(-9.0, -15.6, 3.0)]
    P = yd.catmull(ctrl, 8)
    s = yd.arclen(P)
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    r = np.interp(s, [0, 4, 8, 11, 15, 19, 23, 28, 36, 48, s[-1]],
                  [1.9, 2.0, 2.6, 3.2, 3.6, 3.4, 2.9, 2.4, 1.75, 1.2, 0.65])
    r = np.maximum(r, config.r_haft(0.5))
    dors = []
    for p, t, sv in zip(P, T, s):
        w = np.clip((9.0 - sv) / 6.0, 0.0, 1.0)
        hint = w * hz + (1 - w) * UP
        dors.append(_n(hint - t * (hint @ t)))
    dors = np.asarray(dors)
    f_dir = _n((-0.55, -0.83, 0.0))  # the way the body faces
    lat = np.array([-f_dir[1], f_dir[0], 0.0])  # its left
    yaw = math.degrees(math.atan2(f_dir[0], -f_dir[1]))
    Ry = rot_matrix(0, 0, yaw)
    S, Hp = Z(9.8, -7.8, 7.0), Z(13.0, -2.2, 6.6)
    ops = [("add", tb, 0.1) for tb in tube_chunks(P, list(r), 20, exact=True)]
    ops += [("add", Ellipsoid(S + f_dir * 0.2, (2.7, 3.6, 2.7), Ry), 1.4),
            ("add", Ellipsoid((S + Hp) / 2 + UP * -0.4, (4.0, 5.2, 3.9), Ry), 1.4),
            ("add", Ellipsoid(Hp, (3.9, 4.0, 3.6), Ry), 1.4)]
    ops += hb
    ops.append(("add", Cone(P[0], neck, r[0], 2.1), 0.7))
    # hind legs (the Young Dragon's, smaller and turned to the body's heading)
    for sx in (-1, 1):
        b, d = yd.hind_leg(sx, 0.0)
        g = config.fdm_pick(0.0, 0.1)  # the kit's minimum toe and claw widths shrink with the 0.88 scale
        c = np.array([Hp[0], Hp[1], H]) - Ry @ np.array([0.0, 2.8 * 0.88, 0.0])
        ops += _place(b, c, Ry, 0.88, grow=g)
        det += _place(d, c, Ry, 0.88, grow=g)
    # forelegs, the right forefoot planted on a skull
    skull_paw = None
    for sx in (-1, 1):
        paw = S + lat * sx * 6.2 + f_dir * 3.8
        paw[2] = H + (3.7 if sx < 0 else 0.9)
        if sx < 0:
            skull_paw = paw.copy()
        sh = S + lat * sx * 3.3 + UP * 0.6
        el = S + lat * sx * 6.8 - f_dir * 0.6
        wr = paw - f_dir * 1.1 + UP * 2.1
        ops += [("add", Ellipsoid(sh, (2.6, 2.9, 3.1), Ry), 1.1),
                ("add", yd.limb_tube([sh, el, wr, paw], [2.2, 1.6, 1.25, 1.3], n_per=8), 0.5),
                ("add", Ellipsoid(paw, (1.75, 1.9, 0.9), Ry), 0.4)]
        for a in (-34, 0, 34):
            d = rot_matrix(0, 0, a) @ f_dir
            q = paw + d * 3.2
            q[2] = H + 0.5 if sx > 0 else paw[2] - 1.5
            ops.append(("add", yd.limb_tube([paw + d * 0.8, (paw + q) / 2 + UP * 0.55, q], [0.8, 0.72, 0.62]), 0.15))
            det += yd.claw_ops(q, _n(q - paw), (0, 0, -1.0), 1.9, 0.54)
    # feathered wings, half raised
    wings = []
    for sx in (-1, 1):
        root = S - f_dir * (1.0 if sx > 0 else 3.4) + lat * sx * 2.6 + UP * 2.8
        # half raised, broad side to the front: turn the wing's own span and feather directions to these
        span, back = (((0.56, 0.3, 0.77), (0.66, 0.12, -0.74)) if sx > 0 else
                      ((-0.04, 0.6, 0.8), (-0.92, 0.3, -0.25)))
        Rw = _turn(span, back) @ _turn((sx * 6.1, 0.1, 7.0), (0.0, 1.0, -0.3)).T
        w = feather_wing_ops(sx, np.zeros(3))
        wings += _place(w, root, Rw, 1.3, grow=config.fdm_pick(0.26, 0.38))  # thick enough to print
        ops.append(("add", Ellipsoid(root, (2.2, 2.6, 1.9), Ry), 1.0))
    f = field_from_ops(ops + wings, config.vox(config.fdm_pick(0.14, 0.145)), pad=2.0)
    body = Field(f.lo, f.lo + f.h * (f.n - 1), f.h)
    body.apply_ops(ops)
    yd.scale_pass(body, P, r, s, T, dors, [(info["mouth0"], info["mouth1"], 0.9)], seed=seed)
    for op, p, k in det + yd.dorsal_spines(P, r, s, T, dors, t_fin) + wings:
        body.apply(p, op, k)
    yd.eye_details(body, info)
    _clip(body, H - 0.6)
    top = body.surface_point(info["top"], (0, 0, 1), t_max=4.0)
    return body.to_manifold(), (float(top[2] - H) if top is not None else None), skull_paw


def remains(H, skull_paw):
    """Skulls and long bones of the dead."""
    g = []
    c = np.array([skull_paw[0], skull_paw[1], H + 1.4])
    g += skull_ops(c, yaw=-38, pitch=-6, scale=1.0)
    for x, y, yaw, pitch, roll, sc, jaw, z in ((-4.2, -12.2, 4, -14, 0, 1.15, True, 2.9), (-10.8, -5.4, -20, -12, 8, 1.05, False, 2.2),
                                               (2.6, -15.0, -14, -14, -6, 1.05, False, 2.5)):
        g += skull_ops(np.array([x, y, H + z * sc]), yaw=yaw, pitch=pitch, roll=roll, scale=sc, jaw=jaw)
    for a, b in (((-9.0, -15.4), (-3.6, -16.4)), ((-12.6, 1.6), (-7.2, -1.0)), ((-1.0, -7.4), (-7.8, -7.0)),
                 ((0.4, -17.0), (-1.8, -12.6)), ((-8.6, 9.6), (-3.0, 11.0)), ((-6.4, 5.2), (-8.4, 10.8))):
        g += bone_ops((a[0], a[1], H + 0.55), (b[0], b[1], H + 0.6), r=0.55, knob=1.0)
    ground = field_from_ops(g, config.vox(0.11), pad=0.8)
    _clip(ground, H - 0.6)
    return ground.to_manifold()


def build(seed=2093):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    m, HEAD_TOP, skull_paw = dragon(H, R_top, seed)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + root_field(H, seed).to_manifold() + m + remains(H, skull_paw)


def measure_height(m):
    """Crown of the skull above the base top (horns, wings and the root excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nidhogg.py",
#  "items": [
#   {"id": "detail:nidhogg", "name": "Níðhöggr", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 14.2, "preview": "dnd-minis/previews/detail/nidhogg.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["dragon"],
#     "environment": ["caves", "underdark"],
#     "features": ["back spines", "bones", "dragon", "feathered wings", "gnawing a root", "skulls", "world tree root"],
#     "origin": ["norse"],
#     "pose": ["crouched under an arched root of yggdrasil, gnawing it"],
#     "race": ["nidhogg"],
#     "role": ["corpse-gnawer under the world tree"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

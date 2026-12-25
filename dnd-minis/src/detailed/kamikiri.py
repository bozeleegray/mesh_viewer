"""Kamikiri, Small, 25 mm base: the hair-cutter of Japanese folklore, a creature that sneaks up at night
and snips off people's topknots and hair without their noticing. It is pictured with a bird's beak, a thin
body and arms ending in scissor blades. It stands on tatami in a mid-snip pose, blades open, a severed
topknot with its paper tie lying at its feet among clipped locks, a comb and a fallen hairpin beside it.

Built directly as one signed-distance field in the 25 mm frame: digitigrade bird-like legs with clawed
feet, a thin segmented insect-like body with a crest of spines, a long neck and a head with a long pointed
beak, round eyes and a crest, two arms ending in pairs of open scissor blades (flat tapered blades with a
pivot), a short stiff tail; on the tatami (grain, border) a severed topknot (a bound lock with a paper tie),
scattered locks, a comb and a hairpin.

Base (flagstone): tatami laid over the base top.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Kamikiri", "diam": 25.0, "size": "S", "height": 15.0, "color": (90, 80, 70)}
TAGS = {"category": "monster", "race": "kamikiri", "creature_type": "monstrosity", "role": "thief",
        "weapons": ["scissor-blade hands"], "gear": [], "armor": "none",
        "features": ["bird beak", "scissor hands", "thin body", "cuts hair"],
        "pose": "standing mid-snip over a severed topknot"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _blade(f, pivot, d, up, L, rf, edge_sign=1.0):
    """A smooth scissor blade from the pivot along d, flat face normal `up`: it tapers to a point, curves a
    little toward its cutting edge, and the cutting edge (on the edge_sign side) is bevelled."""
    d, up = _n(d), _n(up)
    side = _n(np.cross(d, up)) * edge_sign
    th = config.fdm_pick(0.42, 0.52)
    the = config.fdm_pick(0.36, 0.47)
    w0 = 1.6

    def fn(X, Y, Z):
        qx, qy, qz = X - pivot[0], Y - pivot[1], Z - pivot[2]
        a_ = qx * d[0] + qy * d[1] + qz * d[2]
        t = np.clip(a_ / L, 0.0, 1.0)
        v = qx * side[0] + qy * side[1] + qz * side[2] + 0.35 * t * t  # curving toward the edge
        nn = qx * up[0] + qy * up[1] + qz * up[2]
        w = np.maximum(w0 * (1 - 0.72 * t ** 1.2), 2.0 * th)  # tapering width, never narrower than it is thick
        bev = np.clip((v - (w * 0.5 - 0.3)) / 0.3, 0.0, 1.0)
        th_e = th - (th - the) * bev
        return np.maximum(np.maximum(np.abs(nn) - th_e, np.abs(v) - w * 0.5), np.maximum(-a_ - 0.2, a_ - L)) * 0.85
    m = L + w0 + 0.5
    f.add(Func(fn, pivot - m, pivot + m), k=0.05)


def _scales(f, a, b, r, n, rr):
    """Raised scute rings round a leg segment from a to b of radius r."""
    d = _n(b - a)
    for i in range(n):
        t = (i + 0.5) / n
        f.add(Torus(a + (b - a) * t, d, r, rr), k=0.03)


def build(seed=6464):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(0.058))
    nz = Noise3(0.5, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.15
    TT = G + 0.6
    # ---- tatami (solid into the base), border, grain
    f.add(Box(np.array([0, 0, (TT + H - 0.5) / 2]), np.array([12.5, 12.5, (TT - H + 0.5) / 2]), 0.05), k=0.0)
    for x in np.arange(-12.0, 12.0, 0.8):
        f.sub(Box(np.array([x, 0, TT + 0.02]), np.array([0.07, 12.5, 0.07]), 0.0), k=0.0)
    fp = config.fdm_pick
    # ---- digitigrade bird legs: scaled shanks and toes, spurs, hooked claws
    hip = np.array([0, 1.0, TT + 5.8])
    for sx in (-1, 1):
        kn = hip + np.array([sx * 1.1, -1.6, -1.8])
        hk = np.array([sx * 1.2, 1.8, TT + 1.8])
        ft = np.array([sx * 1.3, 0.6, TT + 0.3])
        f.add(Tube([hip + np.array([sx * 0.7, 0, 0]), kn, hk, ft], [0.7, fp(0.5, 0.56), fp(0.38, 0.5), fp(0.34, 0.48)]), k=0.2)
        f.add(Sphere(kn, 0.5), k=0.1)
        f.add(Sphere(hk, 0.42), k=0.08)  # hock joint
        _scales(f, hk, ft, 0.33, 5, fp(0.12, 0.2))  # scutes down the shank
        _scales(f, kn, hk, 0.4, 4, fp(0.12, 0.2))
        f.add(Cone(hk + (ft - hk) * 0.45 + np.array([0, 0.25, 0]), hk + (ft - hk) * 0.45 + np.array([sx * 0.1, 1.0, -0.15]), fp(0.28, 0.46), rf(0.18)), k=0.05)  # spur
        for a_ in (-30, 0, 30):
            r = math.radians(a_)
            d = np.array([math.sin(r), -math.cos(r), 0])
            tp = ft + d * 1.3 + np.array([0, 0, -0.1])
            f.add(Tube([ft, ft + d * 0.8, tp], [fp(0.33, 0.48), fp(0.31, 0.47), fp(0.3, 0.46)]), k=0.06)  # toe
            _scales(f, ft + d * 0.35, tp, 0.31, 2, fp(0.1, 0.18))
            f.add(Cone(tp, tp + d * 0.5 + np.array([0, 0, -0.3]), fp(0.26, 0.45), rf(0.14)), k=0.04)  # hooked claw
        f.add(Cone(ft, ft + np.array([0, 0.9, -0.2]), fp(0.26, 0.46), rf(0.2)), k=0.05)  # back toe
    # ---- an insect-like body: a plated abdomen, a narrow waist, a shielded thorax; back spines and a stiff tail
    A = hip + np.array([0, 0.45, 0.35])
    f.add(Ellipsoid(A, (1.15, 1.35, 0.95), rot_matrix(-20, 0, 0)), k=0.3)  # abdomen
    for j in range(4):  # overlapping tergite plates down the abdomen
        c = A + np.array([0, -0.75 + 0.5 * j, 0.55 - 0.18 * j])
        f.add(Ellipsoid(c, (1.05 - 0.08 * j, 0.42, 0.55), rot_matrix(-35, 0, 0)), k=0.06)
    Wt = hip + np.array([0, -0.4, 1.75])
    f.add(Cone(A + np.array([0, -0.6, 0.6]), Wt, 0.55, 0.42), k=0.15)  # narrow waist
    T = hip + np.array([0, -0.9, 3.25])
    f.add(Cone(Wt, T + np.array([0, 0.1, -0.6]), 0.42, 0.7), k=0.15)
    f.add(Ellipsoid(T, (1.0, 0.85, 1.05)), k=0.3)  # thorax
    f.add(Ellipsoid(T + np.array([0, 0.3, 0.35]), (1.12, 0.78, 0.62), rot_matrix(-25, 0, 0)), k=0.08)  # pronotum shield
    f.sub(Torus(T + np.array([0, 0.15, -0.15]), _n(np.array([0, 0.4, 1.0])), 1.0, fp(0.1, 0.16)), k=0.03)  # plate seam
    for (c, s_) in ((A + np.array([0, 0.3, 0.9]), 1.0), (T + np.array([0, 0.75, 0.55]), 0.8)):  # back spines
        f.add(Cone(c, c + np.array([0, 0.9, 0.7]) * s_, fp(0.28, 0.46), rf(0.2)), k=0.06)
    f.add(Cone(A + np.array([0, 1.1, -0.4]), hip + np.array([0, 2.9, -1.3]), 0.5, rf(0.25)), k=0.15)  # stiff tail
    sp = [hip, Wt, T + np.array([0, 0, 0.4]), T + np.array([0, -0.4, 0.95])]
    # ---- long neck, beaked head
    hc = sp[-1] + np.array([0, -1.0, 2.0])
    f.add(Cone(sp[-1], hc + np.array([0, 0.5, -0.6]), 0.55, 0.45), k=0.2)
    f.add(Ellipsoid(hc, (0.95, 1.05, 0.95)), k=0.2)
    f.add(Cone(hc + np.array([0, -0.8, 0.0]), hc + np.array([0, -3.0, -0.6]), 0.55, fp(0.3, 0.46)), k=0.12)  # long pointed beak
    for sx in ((-1, 1) if not config.FDM else ()):  # the beak's parting line, a shallow groove along each side
        f.sub(Tube([hc + np.array([sx * 0.55, -0.9, -0.15]), hc + np.array([sx * 0.3, -2.6, -0.55])], [fp(0.1, 0.16)] * 2), k=0.02)
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.7, -0.4, 0.25])
        f.add(Sphere(e, 0.32), k=0.04)  # round eye
        f.sub(Sphere(e + np.array([sx * 0.2, -0.12, 0]), 0.17), k=0.02)
    for j in range(4):  # crest
        f.add(Cone(hc + np.array([0, 0.2 + 0.25 * j, 0.7]), hc + np.array([0, 0.9 + 0.35 * j, 2.0 - 0.25 * j]), fp(0.25, 0.46), rf(0.2)), k=0.06)
    HEAD_TOP = float(hc[2] + 2.0 - H)
    # ---- arms ending in open scissor blades, mid-snip
    for sx in (-1, 1):
        sh = T + np.array([sx * 0.9, 0, 0.45])
        el = sh + np.array([sx * 1.6, -0.6, -1.0])
        pv = el + np.array([sx * 0.2, -1.8, 0.6])  # blade pivot
        f.add(Tube([sh, el, pv], [fp(0.4, 0.52), fp(0.34, 0.5), fp(0.32, 0.48)]), k=0.15)
        f.add(Sphere(el, fp(0.38, 0.55)), k=0.08)
        d1 = _n(np.array([-sx * 0.25, -1.0, 0.45]))
        d2 = _n(np.array([-sx * 0.25, -1.0, -0.35]))
        upv = np.array([1.0, 0, 0])
        _blade(f, pv + upv * 0.2, d1, upv, 2.8, rf, edge_sign=-1.0)
        _blade(f, pv - upv * 0.2, d2, upv, 2.8, rf, edge_sign=1.0)
        f.add(Cone(pv - upv * 0.55, pv + upv * 0.55, fp(0.32, 0.46), fp(0.32, 0.46)), k=0.04)  # pivot screw
        f.add(Sphere(pv + upv * 0.55, 0.36), k=0.03)
        for (dd, o) in ((d1, 0.2), (d2, -0.2)):
            f.add(Torus(pv - dd * 0.95 + upv * o, upv, 0.5, fp(0.29, 0.5)), k=0.04)  # finger loops behind the pivot
    # ---- the severed topknot (chonmage), enlarged, its tie still on and its cut end splayed
    tk = np.array([1.6, -5.4, TT + 0.6])
    td = _n(np.array([1.0, 0.3, 0]))
    tn = np.array([-td[1], td[0], 0])
    f.add(Tube(spline([tk - td * 2.4, tk - td * 0.6 + np.array([0, 0, 0.35]), tk + td * 0.8 + np.array([0, 0, 0.6]), tk + td * 1.8 + np.array([0, 0, 0.3])], 3),
               [0.7, 0.8, 0.85, 0.85, 0.82, 0.78, 0.72, 0.65, 0.6, 0.55]), k=0.15)  # the folded lock
    hair = lambda X, Y, Z: 0.05 * nz(X * 6, Y * 6, Z * 6)
    for j in range(5):  # strands along the lock
        o = (j - 2) * 0.32
        f.add(Displace(Tube(spline([tk - td * 2.3 + tn * o * 0.8, tk - td * 0.6 + tn * o + np.array([0, 0, 0.35 + 0.65]), tk + td * 1.7 + tn * o * 0.7 + np.array([0, 0, 0.3])], 3), [fp(0.22, 0.46)] * 7), hair, 0.06), k=0.1)
    for (o, w) in ((-0.9, 0.85), (-0.35, 0.85)):  # white paper motoyui ties
        f.add(Torus(tk + td * o + np.array([0, 0, 0.45]), td, w, fp(0.2, 0.3)), k=0.05)
    for j in range(7):  # the cut end splayed into a brush of hair
        a_ = (j - 3) * 0.28
        dd = _n(-td * math.cos(a_) + tn * math.sin(a_))
        st = tk - td * 2.2
        f.add(Cone(st, st + dd * rng.uniform(1.1, 1.6) + np.array([0, 0, -0.35]), fp(0.35, 0.48), rf(0.22)), k=0.08)
    for j in range(9):  # scattered locks
        p = np.array([rng.uniform(-6, 6), rng.uniform(-7.5, -2.5), TT + 0.08])
        a_ = rng.uniform(0, math.pi)
        d = np.array([math.cos(a_), math.sin(a_), 0])
        f.add(Tube(spline([p - d, p + np.array([0.2, 0.2, 0.1]), p + d], 2), [rf(0.22)] * 5), k=0.04)
    # ---- the sleeping victim's wooden box pillow (makura) and the edge of the futon
    fu = np.array([6.0, -2.0, TT])
    f.add(Displace(Box(fu + np.array([1.5, 1.0, 0.45]), np.array([3.0, 3.2, 0.5]), 0.45, rot_matrix(0, 0, -30)), lambda X, Y, Z: 0.08 * nz(X * 1.5, Y * 1.5, Z * 1.5), 0.1), k=0.1)  # futon
    f.add(Tube([fu + np.array([-1.2, -1.6, 1.0]), fu + np.array([3.6, 1.2, 1.0])], [fp(0.42, 0.55)] * 2), k=0.15)  # quilt's rolled edge
    mk = np.array([3.9, -5.6, TT])
    Rm = rot_matrix(0, 0, -30)
    f.add(Box(mk + Rm @ np.array([0, 0, 0.5]), np.array([1.4, 0.55, 0.5]), 0.1, Rm), k=0.05)  # wooden box
    f.add(Tube([mk + Rm @ np.array([-1.3, 0, 1.4]), mk + Rm @ np.array([1.3, 0, 1.4])], [0.5, 0.5]), k=0.15)  # cushion roll
    for sx in (-1, 1):
        f.add(Sphere(mk + Rm @ np.array([sx * 1.35, 0, 1.4]), 0.5), k=0.1)
    # ---- a lacquered comb with finely cut teeth and inlay, and a kanzashi hairpin with a dangling ornament
    cb = np.array([-5.2, -2.8, TT + 0.17])  # sunk a little so nothing bridges the mat's grain grooves
    Rc = rot_matrix(0, 0, 20)
    f.add(Ellipsoid(cb + Rc @ np.array([0, 0.15, 0]), (1.6, 0.6, 0.28), Rc), k=0.05)  # half-moon spine
    f.add(Tube([cb + Rc @ np.array([x, 0.2 + 0.4 * math.sqrt(max(1 - (x / 1.55) ** 2, 0)), 0.18]) for x in np.linspace(-1.45, 1.45, 9)], [fp(0.12, 0.2)] * 9), k=0.04)  # gilt rim
    for x in (-0.7, 0.0, 0.7):  # inlaid flower dots
        f.add(Sphere(cb + Rc @ np.array([x, 0.25, 0.2]), fp(0.17, 0.24)), k=0.04)
    nt = fp(11, 7)
    for j in range(nt):
        x = -1.4 + 2.8 * j / (nt - 1)
        f.add(Box(cb + Rc @ np.array([x, -0.65, -0.02]), np.array([fp(0.13, 0.26), 0.42, fp(0.28, 0.4)]), 0.05, Rc), k=0.02)  # finely cut teeth
    kp0 = np.array([4.6, 3.8, TT + 0.16])
    kp1 = np.array([7.4, 2.6, TT + 0.16])
    f.add(Cone(kp0, kp1, fp(0.26, 0.36), fp(0.22, 0.32)), k=0.05)  # hairpin
    for k_ in range(6):  # its flower head
        a_ = k_ * math.pi / 3
        f.add(Ellipsoid(kp0 + np.array([0.4 * math.cos(a_), 0.4 * math.sin(a_), 0.15]), (0.36, fp(0.28, 0.32), fp(0.28, 0.3)), rot_matrix(0, 0, math.degrees(a_))), k=0.04)
    f.add(Sphere(kp0 + np.array([0, 0, 0.25]), 0.3), k=0.05)
    chain = [kp0 + np.array([-0.3 - 0.45 * i, -0.4 - 0.25 * i + 0.1 * i * i, 0.0]) for i in range(5)]  # a dangle of beads lying on the mat
    f.add(Tube(chain, [rf(0.15)] * 5), k=0.03)
    for q in chain[1:]:
        f.add(Sphere(q, fp(0.26, 0.36)), k=0.03)
    f.add(Ellipsoid(chain[-1] + np.array([-0.35, -0.2, 0]), (0.45, 0.35, fp(0.28, 0.3))), k=0.03)  # petal pendant
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the head crest above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kamikiri.py",
#  "items": [
#   {"id": "detail:kamikiri", "name": "Kamikiri", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/kamikiri.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["urban"],
#     "features": ["bird beak", "cuts hair", "scissor hands", "thin body"],
#     "origin": ["japanese"],
#     "pose": ["standing mid-snip over a severed topknot"],
#     "race": ["kamikiri"],
#     "role": ["thief"],
#     "weapons": ["scissor-blade hands"]}}
#  ]}
# ///

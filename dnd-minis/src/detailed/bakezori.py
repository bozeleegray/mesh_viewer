"""Bakezori, Small, 25 mm base: the haunted straw sandal of Japanese folklore, one of the tsukumogami. A
zori thrown away carelessly comes to life after many years, grows a single eye, a mouth and thin arms and
legs, and runs about the house at night singing that it has three eyes and two teeth. Here it stands on end
on its two thin legs on the boards of a veranda, its woven sole as its body, one big eye between the
straps of its thong, its mouth open in song with its tongue out, one arm waving and the other on its hip.
A worn-out geta lies on the boards beside it.

Built directly as one signed-distance field in the 25 mm frame: an oval sole of woven straw (a slab with
cross-weave grooves and a plaited rim of twisted bumps), the thong post and two cloth straps in a V, the
eye (socket, eyeball, pupil, lid), the singing mouth with two teeth and a tongue, thin knobbly legs with
splayed toes, thin arms with three-fingered hands; and a cracked old geta.

Base (flagstone): veranda flagstones.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Bakezori", "diam": 25.0, "size": "S", "height": 15.0, "color": (204, 178, 122)}
TAGS = {"category": "monster", "race": "bakezori", "creature_type": "construct", "role": "trickster",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["straw sandal", "single eye", "two teeth", "thin legs", "tsukumogami"],
        "pose": "standing on end, singing, one arm waving"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=3307):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), config.vox(0.07))
    nz = Noise3(0.4, seed)
    G = H + 0.2
    A, B, T = 3.0, 6.0, config.fdm_pick(0.8, 1.05)  # sole half width, half length, half thickness
    sc = np.array([0.0, 0.0, G + 4.0 + B])
    Rb = rot_matrix(-6, 0, 4)  # leaning back a touch, head cocked
    U, V, N = Rb @ np.array([1.0, 0, 0]), Rb @ np.array([0, 0, 1.0]), Rb @ np.array([0, -1.0, 0])
    S = lambda u, v, w=0.0: sc + U * u + V * v + N * w  # sole coordinates: across, along (up), out of the face
    straw = lambda X, Y, Z: 0.05 * nz(X, Y, Z)
    # ---- the woven sole, standing on end
    f.add(Displace(_FlatEllipse(sc, U, V, N, A, B, T), straw, 0.06), k=0.1)
    gr = config.fdm_pick(0.14, 0.6)
    go = config.fdm_pick(0.02, 0.42)  # FDM: shallow, wide grooves (a wide tube set mostly above the face)
    for j in range(-9, 10):  # herringbone plait: chevron grooves on the face and the back
        v = j * config.fdm_pick(0.6, 1.3)
        w = A * math.sqrt(max(1 - (v / B) ** 2, 0.0)) - config.fdm_pick(0.5, 0.95)
        if w <= 0.2 or abs(v) > B - 0.4:
            continue
        for side in (1, -1):
            for sgn in (-1, 1):
                f.sub(Cone(S(sgn * w, v, side * (T + go)), S(0, v + 0.45, side * (T + go)), gr), k=0.03)
        if j % 2 == 0:  # the spine where the plaits meet
            for side in (1, -1):
                f.sub(Cone(S(0, v - 0.2, side * (T + go)), S(0, v + 0.65, side * (T + go)), gr), k=0.03)
    # worn, frayed patch at the heel: a hollow scuffed into the face and loose straws sticking out
    f.sub(Ellipsoid(S(0.3, -B + 1.6, T + 0.25), (1.6, 0.35, 1.1), np.stack([U, N, V], 1)), k=0.25)
    rngf = np.random.default_rng(seed + 4)
    for t in np.linspace(math.radians(235), math.radians(305), 7):
        p0 = S(A * math.cos(t) * 0.92, B * math.sin(t) * 0.92, rngf.uniform(-0.3, 0.3))
        out = _n(U * math.cos(t) * B + V * math.sin(t) * A)
        f.add(Cone(p0, p0 + out * rngf.uniform(0.7, 1.1) + N * rngf.uniform(-0.3, 0.3), rf(0.17), rf(0.12)), k=0.05)
    rim = [S(A * math.cos(t), B * math.sin(t)) for t in np.linspace(0, 2 * math.pi, 49)]
    f.add(Tube(rim, [config.fdm_pick(0.48, 1.12)] * len(rim)), k=0.1)  # plaited rim (FDM: as thick as the sole)
    for i, p in enumerate(rim[:-1]):
        if i % 2 == 0 and not config.FDM:
            f.add(Sphere(p + N * 0.2 * (1 if i % 4 == 0 else -1), 0.38), k=0.06)  # twists of the plait
    # ---- thong post near the top and two cloth straps in a V
    post = S(0, 4.1, T + 0.45)
    f.add(Sphere(post, 0.6), k=0.1)
    for sx in (-1, 1):  # twisted-cloth straps: two strands wound round each other
        a = S(sx * (A - 0.15), 0.0, T + 0.1)
        Q = spline([post, S(sx * 1.85, 2.9, T + 0.8), a], 8)
        sr = config.fdm_pick(0.3, 0.42)
        if config.FDM:  # FDM: one round strap; the twisted strands leave creases under the 1.0 mm minimum
            f.add(Tube(Q, [0.5] * len(Q)), k=0.1)
            continue
        for ph in (0.0, math.pi):
            pts = []
            for i, q in enumerate(Q):
                t = i / (len(Q) - 1)
                tg = _n(Q[min(i + 1, len(Q) - 1)] - Q[max(i - 1, 0)])
                e1 = _n(np.cross(tg, N))
                e2 = np.cross(tg, e1)
                ang = ph + t * 7.0 * math.pi
                pts.append(q + (e1 * math.cos(ang) + e2 * math.sin(ang)) * 0.2)
            f.add(Tube(pts, [sr] * len(pts)), k=0.08)
    for q, r in ((post + N * 0.35 + V * 0.15, 0.45), (post + N * 0.3 - U * 0.4 - V * 0.25, 0.35), (post + N * 0.3 + U * 0.4 - V * 0.25, 0.35)):
        f.add(Sphere(q, r), k=0.1)  # the knot at the post
    for sx in (-1, 1):  # its loose ends
        f.add(Cone(post + N * 0.3 + U * sx * 0.3 + V * 0.3, post + N * 0.55 + U * sx * 0.9 + V * 1.0, rf(0.28), rf(0.22)), k=0.06)
    # ---- one big eye between the straps
    ec = S(0, 1.25, T)
    f.sub(Ellipsoid(ec, (1.75, 1.0, 1.45), Rb), k=0.15)  # socket in the straw
    f.add(Sphere(ec + N * 0.1, 1.42), k=0.05)  # the big eye, a third of the sole's width, bulging
    f.add(Sphere(ec + N * 1.05 + V * -0.12 + U * 0.2, 0.72), k=0.04)  # iris
    f.sub(Sphere(ec + N * config.fdm_pick(1.62, 1.8) + V * -0.14 + U * 0.23, 0.36), k=0.03)  # pupil (FDM: a shallower dimple)
    f.add(Ellipsoid(ec + V * 1.15 + N * 0.55, (1.75, config.fdm_pick(0.42, 0.52), 0.5), Rb), k=0.1)  # upper lid
    # ---- the singing mouth with two teeth and a tongue
    mc = S(0, -2.2, T + 0.1)
    f.sub(Ellipsoid(mc, (1.6, config.fdm_pick(0.9, 0.7), 1.0), Rb), k=0.15)
    for sx in (-1, 1):
        f.add(Box(mc + U * sx * 0.5 + V * 0.78 - N * 0.05, np.array([0.42, config.fdm_pick(0.32, 0.46), 0.55]), 0.08, Rb), k=0.04)  # two big square front teeth, hanging from the upper lip
    T_ = spline([mc - N * 0.3 - V * 0.4, mc + N * 0.6 - V * 0.85, mc + N * 1.1 - V * 1.6 + U * 0.2], 3)
    for i in range(len(T_) - 1):
        d = _n(T_[i + 1] - T_[i])
        f.add(_FlatEllipse((T_[i] + T_[i + 1]) / 2, U, d, _n(np.cross(U, d)), 0.62 - 0.05 * i, np.linalg.norm(T_[i + 1] - T_[i]) * 0.7 + 0.2, config.fdm_pick(0.3, 0.5)), k=0.1)
    HEAD_TOP = float(max(r[2] for r in rim) + 0.5 - H)
    # ---- thin, wiry, hairy legs in a dance: the left heel up on its toes, the right foot flat
    rngh = np.random.default_rng(seed + 6)
    for sx, (kn, an, toe_dir, heel_up) in ((-1, (np.array([-2.3, -1.2, G + 2.6]), np.array([-2.0, -0.9, G + 1.55]), -15, True)),
                                           (1, (np.array([2.1, -0.5, G + 2.6]), np.array([2.2, 0.1, G + 1.1]), 20, False))):
        hip = S(sx * 1.4, -B + 0.4, 0)
        Q = spline([hip, kn, an], 3)
        f.add(Tube(Q, [r + config.fdm_pick(0, 0.1) for r in (0.48, 0.45, 0.42, 0.45, 0.42, 0.4, 0.4)]), k=0.15)
        f.add(Sphere(kn, 0.55), k=0.1)  # knobbly knee
        sd = _n(an - kn)
        for i in range(5 if not config.FDM else 0):  # wiry hairs bristling off the shin, swept down (resin)
            q = kn + (an - kn) * (0.2 + 0.15 * i)
            a = i * 2.4 + sx
            d = _n(np.array([math.cos(a), math.sin(a), 0.0]) + sd * 0.6)
            f.add(Cone(q + d * 0.3, q + d * 0.8, rf(0.16), rf(0.12)), k=0.04)
        if heel_up:  # on tiptoe: the foot pitched steeply down, the toes on the boards
            fc_ = np.array([an[0], an[1] - 0.45, G + 1.0])
            f.add(Ellipsoid(fc_, (0.6, 0.9, 0.42), rot_matrix(48, 0, 0)), k=0.25)
            c0 = fc_ + 0.85 * np.array([0, -0.67, -0.74])
            c0[2] = G + 0.35
        else:
            f.add(Ellipsoid(np.array([an[0], an[1] - 0.35, G + 0.45]), (0.65, 0.9, 0.42)), k=0.25)  # foot
            c0 = np.array([an[0], an[1] - 0.5, G + 0.35])
        for j, a in enumerate((-30, 0, 30)):
            r = math.radians(a + toe_dir)
            d = np.array([math.sin(r), -math.cos(r), 0])
            f.add(Cone(c0 + d * 0.3, c0 + d * 1.25, config.fdm_pick(0.3, 0.48), config.fdm_pick(0.27, 0.45)), k=0.08)
    # ---- thin arms: the right one waving high, the left one on its hip
    sh = S(-A + 0.1, 0.4, 0)
    el = sh + np.array([-1.9, -0.6, 1.2])
    hd = el + np.array([-0.2, -0.4, 2.3])
    f.add(Tube(spline([sh, el, hd], 3), [r + config.fdm_pick(0, 0.12) for r in (0.42, 0.4, 0.38, 0.38, 0.36, 0.35, 0.35)]), k=0.12)
    f.add(Sphere(el, 0.45), k=0.08)
    for a in (-30, 0, 30):
        r = math.radians(a)
        f.add(Cone(hd, hd + np.array([math.sin(r) * 0.95, -0.1, math.cos(r) * 0.95]), config.fdm_pick(0.3, 0.5), config.fdm_pick(0.27, 0.45)), k=0.08)
    HEAD_TOP = float(max(HEAD_TOP + H, hd[2] + 1.2) - H)
    sh = S(A - 0.1, -0.6, 0)
    el = sh + np.array([1.8, -0.3, -1.3])
    hd = S(A + 0.3, -2.6, 0.2)
    f.add(Tube(spline([sh, el, hd], 3), [r + config.fdm_pick(0, 0.12) for r in (0.42, 0.4, 0.38, 0.38, 0.36, 0.35, 0.35)]), k=0.12)
    f.add(Sphere(el, 0.45), k=0.08)
    f.add(Ellipsoid(hd, (0.5, 0.45, 0.55)), k=0.12)  # fist on its hip
    # ---- a worn-out geta on the boards
    gc = np.array([5.6, 4.6, G])
    Rg = rot_matrix(0, 0, 40)
    gz = config.fdm_pick(0.0, 0.45)  # FDM: the geta stands taller, so the slot under its board is not a sliver
    f.add(Displace(Box(gc + np.array([0, 0, 1.0 + gz]), np.array([1.3, 2.8, config.fdm_pick(0.32, 0.5)]), 0.15, Rg), straw, 0.06), k=0.1)
    for ty in (-0.95, 1.5):
        f.add(Box(gc + Rg @ np.array([0, ty, 0.4 + gz / 2]), np.array([1.2, config.fdm_pick(0.35, 0.5), 0.42 + gz / 2]), 0.08, Rg), k=0.05)
    if not config.FDM:
        f.sub(Box(gc + Rg @ np.array([0.3, 0.4, 1.35]), np.array([0.06, 1.6, 0.25]), 0.0, Rg @ rot_matrix(0, 0, 12)), k=0.03)  # crack
    if not config.FDM:
        f.sub(Ellipsoid(gc + Rg @ np.array([0.0, 0.2, 1.42]), (0.85, 2.0, 0.16), Rg), k=0.2)  # hollow worn by the foot
    for hx, hy in ((0.0, -1.95),) + (((-0.6, 0.05), (0.6, 0.05)) if not config.FDM else ()):  # FDM: the front hole only  # thong holes, clear of the teeth and the edges
        hq = gc + Rg @ np.array([hx, hy, 1.0 + gz])
        f.sub(Cone(hq - np.array([0, 0, 0.9]), hq + np.array([0, 0, 0.7]), config.fdm_pick(0.3, 0.4)), k=0.03)
    f.add(Tube(spline([gc + Rg @ np.array([0, -1.8, 1.4 + gz]), gc + Rg @ np.array([0.7, -1.0, 1.75 + gz]), gc + Rg @ np.array([1.0, 0.3, 1.4 + gz])], 3), [rf(0.26)] * 7), k=0.05)  # broken thong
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
    """Top of the waving hand or the sole, whichever is higher, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bakezori.py",
#  "items": [
#   {"id": "detail:bakezori", "name": "Bakezori", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/bakezori.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["urban"],
#     "features": ["single eye", "straw sandal", "thin legs", "tsukumogami", "two teeth"],
#     "origin": ["japanese"],
#     "pose": ["standing on end, singing, one arm waving"],
#     "race": ["bakezori"],
#     "role": ["trickster"]}}
#  ]}
# ///

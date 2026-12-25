"""Hyakume, Medium, 25 mm base: the hundred-eyed yokai of Japanese folklore, a round, fleshy creature covered
in eyes that lives in temple precincts and keeps watch at night; if someone approaches, an eye flies off and
clings to them. It squats under the eaves of a temple gate on its stubby legs, a lump of furred flesh studded
with eyes of every size all staring different ways, one eye floating loose above it on a wisp, a pair of
stubby clawed hands planted on the stone step.

Built directly as one signed-distance field in the 25 mm frame: a squat, lumpy, furred body (noise-displaced
ellipsoids with a fur ripple), about seventy eyes placed over its surface by a Fibonacci spiral (each a
socket, lids, eyeball, iris and pupil, sized and aimed at random), stubby legs and hands with claws; the
loose eye on a smoke wisp; a temple gate pillar on a stone base and a granite step.

Base (flagstone): a temple precinct.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit import config
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Hyakume", "diam": 25.0, "size": "M", "height": 14.0, "color": (170, 120, 110)}
TAGS = {"category": "monster", "race": "hyakume", "creature_type": "aberration", "role": "watcher",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["hundred eyes", "fleshy furred body", "flying eye"],
        "pose": "squatting by a temple gate pillar, eyes staring every way"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _eye(f, c, out, r, look, rf, lids=True, kind="open"):
    """An eye at surface point c with outward normal out, radius r, gaze offset `look` (in the tangent plane).
    kind: open, closed (a lid drawn over it with a lash line), bloodshot (veins over the white), lashed."""
    up = _n(np.array([0, 0, 1.0]) - out * out[2]) if abs(out[2]) < 0.95 else np.array([0, 1.0, 0])
    side = _n(np.cross(out, up))
    if kind == "closed":
        f.sub(Sphere(c + out * r * 0.25, r * 1.05), k=0.06)
        f.add(Sphere(c - out * r * 0.12, r * 1.02), k=0.05)  # the lid, drawn down over the eye
        f.sub(Tube([c + out * r * 1.12 + side * x * r - up * (0.15 * r + 0.18 * r * (1 - x * x)) for x in np.linspace(-0.85, 0.85, 7)], [0.36] * 7), k=0.05)  # a shallow lash line
        f.add(Torus(c + out * r * 0.05, out, r * 1.02, max(r * 0.2, rf(0.29))), k=0.06)
        return
    f.sub(Sphere(c + out * r * 0.25, r * 1.05), k=0.06)  # socket
    f.add(Sphere(c - out * r * 0.15, r), k=0.03)  # eyeball
    g = _n(out + look)
    f.add(Sphere(c - out * r * 0.15 + g * r * 0.72, r * 0.45), k=0.02)  # iris
    f.sub(Sphere(c - out * r * 0.15 + g * r * 1.08, max(r * 0.22, 0.17)), k=0.02)  # pupil
    if lids:
        f.add(Torus(c + out * r * 0.05 + up * r * 0.15, out, r * 1.02, max(r * 0.24, rf(0.29))), k=0.06)  # lid rim
    if kind == "bloodshot" and not config.FDM:  # veins creeping in over the white from the rim
        e0 = c - out * r * 0.15
        for a in np.linspace(0.3, 2 * math.pi, 5, endpoint=False):
            d = side * math.cos(a) + up * math.sin(a)
            pts = [e0 + _n(out * 0.55 + d * 0.85) * r * 0.86, e0 + _n(out * 0.75 + d * 0.65 + side * 0.15) * r * 0.86, e0 + _n(out * 0.9 + d * 0.43) * r * 0.86]
            f.add(Tube(pts, [0.3, 0.3, 0.3]), k=0.04)  # raised veins, sunk so they stand only a little proud
    if kind == "lashed" and not config.FDM:
        for x in np.linspace(-0.6, 0.6, 3):
            q = c + out * r * 0.2 + up * r * (1.12 - 0.15 * x * x) + side * x * r
            f.add(Cone(q, q + up * 0.45 + out * 0.3 + side * x * 0.3, 0.3, 0.22), k=0.03)


def build(seed=1100):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(0.075))
    nz = Noise3(1.0, seed)
    fur = Noise3(0.22, seed + 1)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- granite step and the gate pillar
    f.add(Box(np.array([0, 3.5, G + 0.4]), np.array([11.0, 4.5, 0.55]), 0.25), k=0.2)  # step
    ST = G + 0.95
    pc = np.array([6.6, 6.4])
    f.add(Box(np.array([pc[0], pc[1], ST + 0.6]), np.array([1.8, 1.8, 0.6]), 0.25), k=0.2)  # pillar base stone
    f.add(Displace(Cone(np.array([pc[0], pc[1], ST + 1.0]), np.array([pc[0], pc[1], ST + 15.0]), 1.25, 1.15),
                   lambda X, Y, Z: 0.05 * nz(X * 3, Y * 3, Z * 0.4), 0.06), k=0.2)  # round wooden pillar
    for z in (ST + 4.0, ST + 11.0):
        f.add(Torus(np.array([pc[0], pc[1], z]), (0, 0, 1.0), 1.25, 0.16), k=0.04)  # iron bands
    f.add(Cone(np.array([pc[0], pc[1], ST + 15.0]), np.array([pc[0], pc[1], ST + 15.6]), 1.45, 0.9), k=0.15)  # pillar cap
    f.add(Box(np.array([0.0, 7.3, ST + 0.3]), np.array([6.8, 0.6, 0.32]), 0.1), k=0.1)  # the gate's sill beam
    # a small stone lantern on the step behind
    lt = np.array([-6.6, 5.4, ST])
    f.add(Box(lt + np.array([0, 0, 0.35]), np.array([1.1, 1.1, 0.35]), 0.15), k=0.1)  # base
    f.add(Cone(lt + np.array([0, 0, 0.6]), lt + np.array([0, 0, 3.0]), 0.5, 0.45), k=0.15)  # post
    f.add(Box(lt + np.array([0, 0, 3.15]), np.array([0.95, 0.95, 0.2]), 0.1), k=0.1)  # platform
    f.add(Box(lt + np.array([0, 0, 3.95]), np.array([0.7, 0.7, 0.6]), 0.1), k=0.1)  # fire box
    if not config.FDM:
        f.sub(Box(lt + np.array([0, -0.7, 4.0]), np.array([0.4, 0.3, 0.38]), 0.05), k=0.03)  # its window
    f.add(Cone(lt + np.array([0, 0, 4.5]), lt + np.array([0, 0, 5.4]), 1.35, 0.35), k=0.1)  # roof
    f.add(Sphere(lt + np.array([0, 0, 5.55]), 0.35), k=0.1)  # jewel
    lth = config.fdm_pick(0.3, 0.5)
    for (x, y, a) in ((-3.8, 2.2, 30), (3.2, 1.2, -60), (1.0, 5.2, 120), (-4.6, 6.8, 200), (4.6, 3.4, 75)):  # fallen ginkgo leaves
        c0 = np.array([x, y, ST + lth * 0.6])
        d = rot_matrix(0, 0, a) @ np.array([1.0, 0, 0])
        sd = np.array([-d[1], d[0], 0])
        for lobe in (-1, 1):  # two lobes of the fan, notched in the middle
            dd = _n(d + sd * lobe * 0.42)
            f.add(Ellipsoid(c0 + dd * 0.65, (0.75, 0.55, lth), rot_matrix(0, 0, math.degrees(math.atan2(dd[1], dd[0])))), k=0.06)
        f.add(Cone(c0, c0 - d * 0.75, rf(0.18), rf(0.15)), k=0.04)  # stalk
    # ---- squat furred body
    bc = np.array([-0.8, -0.6, ST + 5.0])
    furf = lambda X, Y, Z: 0.12 * nz(X, Y, Z) + 0.04 * nz(X * 2.5, Y * 2.5, Z * 2.5)  # noqa: E731
    f.add(Displace(Ellipsoid(bc, (5.0, 4.3, 4.4)), furf, 0.38), k=0.6)
    f.add(Displace(Ellipsoid(bc + np.array([0, -0.3, -2.4]), (5.4, 4.6, 2.2)), furf, 0.38), k=1.0)  # sagging bottom
    # stubby legs and clawed hands
    for sx in (-1, 1):
        lg = bc + np.array([sx * 2.6, -0.2, -4.2])
        f.add(Displace(Cone(lg + np.array([0, 0, 1.6]), np.array([lg[0], lg[1] - 0.3, ST + 0.5]), 1.3, 1.1), furf, 0.38), k=0.6)
        for j in (-1, 0, 1):
            f.add(Cone(np.array([lg[0] + j * 0.5, lg[1] - 1.2, ST + 0.4]), np.array([lg[0] + j * 0.6, lg[1] - 1.9, ST + 0.25]), config.fdm_pick(0.3, 0.5), rf(0.24)), k=0.08)
        hd = bc + np.array([sx * 4.6, -2.6, -3.9])
        f.add(Displace(Tube(spline([bc + np.array([sx * 4.0, -1.4, -1.2]), hd + np.array([0, 0, 1.0]), hd], 3), [1.0, 0.92, 0.85, 0.8, 0.75, 0.72, 0.7]), furf, 0.3), k=0.5)
        for j in (-1, 0, 1):
            f.add(Cone(hd + np.array([j * 0.45, -0.5, -0.1]), hd + np.array([j * 0.6, -1.3, -0.45]), config.fdm_pick(0.32, 0.5), rf(0.24)), k=0.08)
    # ---- eyes all over the body (Fibonacci spiral over the upper surface)
    def surf(dirv):  # point on the body ellipsoid in direction dirv from its centre, and its normal
        d = _n(dirv)
        t = 1.0 / math.sqrt((d[0] / 5.0) ** 2 + (d[1] / 4.3) ** 2 + (d[2] / 4.4) ** 2)
        p = bc + d * t * 0.98
        return p, _n(np.array([(p - bc)[0] / 25.0, (p - bc)[1] / 18.5, (p - bc)[2] / 19.4]))
    placed = []
    # a face on the front: two very large eyes over a smaller middle one, and a wide grinning mouth below
    for dv, r, kind, look in (((-0.42, -1.0, 0.28), 1.35, "lashed", (0.15, 0, -0.25)), ((0.42, -1.0, 0.28), 1.3, "bloodshot", (-0.1, 0, -0.25)),
                               ((0.0, -1.0, 0.62), 0.8, "open", (0, 0, -0.3))):
        p, o = surf(np.array(dv))
        placed.append((p, r))
        _eye(f, p, o, r, np.array(look), rf, kind=kind)
    mpts = []
    for x in np.linspace(-0.62, 0.62, 9):
        p, o = surf(np.array([x, -1.0, -0.4 - 0.15 * (1 - (x / 0.62) ** 2)]))  # low, clear of the big eyes' lids
        mpts.append(p + o * 0.12)
    if not config.FDM:
        f.sub(Tube(mpts, [0.3, 0.38, 0.45, 0.5, 0.52, 0.5, 0.45, 0.38, 0.3]), k=0.08)  # wide grin
    else:  # FDM: thick lips over a shallow, wide mouth line
        for dz in (0.55, -0.55):
            f.add(Tube([q + np.array([0, 0, dz]) for q in mpts], [0.5] * len(mpts)), k=0.2)
        f.sub(Tube([q + np.array([0, -0.35, 0]) for q in mpts], [0.5] * len(mpts)), k=0.1)
    mouth_zone = [(q, 0.6) for q in mpts]
    n = 90
    golden = math.pi * (3 - math.sqrt(5))
    kinds = ["open"] * 6 + ["closed", "closed", "bloodshot", "lashed"]
    for i in range(n):
        zf = 1 - (i + 0.5) / n * 1.55  # from the crown down to below the equator
        if zf < -0.55:
            break
        rr = math.sqrt(max(1 - zf * zf, 0))
        a = i * golden
        out = _n(np.array([rr * math.cos(a) / 5.0, rr * math.sin(a) / 4.3, zf / 4.4]))
        p = bc + np.array([5.0 * rr * math.cos(a), 4.3 * rr * math.sin(a), 4.4 * zf]) * 0.98
        r = rng.uniform(0.32, 0.75) if i % 7 else rng.uniform(0.85, 1.05)
        if any(np.linalg.norm(p - q) < (r + rq) * 1.25 for q, rq in placed + mouth_zone):
            continue
        if out[1] > 0.6 and p[0] > 2.0:
            continue  # the side against the pillar
        placed.append((p, r))
        look = rng.uniform(-0.5, 0.5, 3)
        kind = kinds[i % len(kinds)] if r > 0.45 else ("closed" if i % 5 == 0 else "open")
        _eye(f, p, out, r, look, rf, kind=kind)
    # combed fur: locks lying down the body between the eyes, combed down and back
    for i in range(170):
        zf = 1 - (i + 0.5) / 170 * 1.6
        if zf < -0.6:
            break
        rr = math.sqrt(max(1 - zf * zf, 0))
        a = i * golden + 0.9
        p, o = surf(np.array([rr * math.cos(a), rr * math.sin(a), zf]))
        if any(np.linalg.norm(p - q) < rq * 1.4 + 0.65 for q, rq in placed + mouth_zone):
            continue
        down = _n(np.array([0, 0.35, -1.0]) - o * np.dot(o, np.array([0, 0.35, -1.0])))
        wd = _n(np.cross(o, down))
        f.add(Ellipsoid(p + o * 0.02 + down * 0.3, (config.fdm_pick(0.3, 0.45), 0.22, 0.85), np.stack([wd, o, down], 1)), k=config.fdm_pick(0.1, 0.2))
    # one eye flying loose on a wisp
    lp = bc + np.array([-2.9, -1.9, 6.7])
    root = bc + np.array([-1.2, -0.6, 4.25])
    smoke = [root + np.array([-0.9 * t + 0.6 * math.sin(t * 7.0), -0.4 * t + 0.5 * math.cos(t * 7.0) - 0.5, 2.3 * t]) for t in np.linspace(0, 1, 9)]
    f.add(Tube(spline(smoke + [lp + np.array([0.25, 0.7, -0.6])], 2), [max(0.7 - 0.5 * i / 18, rf(0.32)) for i in range(19)]), k=0.25)  # curling smoke trail
    f.add(Sphere(lp, 0.8), k=0.12)
    nerve = [lp + np.array([0.3, 0.6, -0.1]), lp + np.array([0.9, 1.2, -0.6]), lp + np.array([0.7, 1.7, -1.3]), lp + np.array([1.2, 1.9, -1.9])]
    f.add(Tube(spline(nerve, 3), [rf(0.34)] * 9 + [rf(0.3)]), k=0.12)  # trailing optic nerve
    _eye(f, lp + np.array([0, -0.68, 0.05]), np.array([0, -1.0, 0.05]), 0.62, np.array([0.3, 0, -0.2]), rf)
    HEAD_TOP = float(max(lp[2] + 0.9, bc[2] + 4.8) - H)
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
    """Top of the loose eye or the body, whichever is higher, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hyakume.py",
#  "items": [
#   {"id": "detail:hyakume", "name": "Hyakume", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/hyakume.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["temple"],
#     "features": ["fleshy furred body", "flying eye", "hundred eyes"],
#     "origin": ["japanese"],
#     "pose": ["squatting by a temple gate pillar, eyes staring every way"],
#     "race": ["hyakume"],
#     "role": ["watcher"]}}
#  ]}
# ///

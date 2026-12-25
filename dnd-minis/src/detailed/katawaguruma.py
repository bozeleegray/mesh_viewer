"""Katawaguruma, Medium, 25 mm base: the one-wheeled cart of Japanese (Omi) folklore, a burning ox-cart wheel ridden
by a naked, wailing woman, that rolls through villages at night; whoever looks at it has their child spirited away.
A great wooden spoked wheel wreathed in flames rolls down a village lane, a woman with long streaming hair crouched
atop its hub clinging to the spokes, her face anguished, flames licking up around her.

Built directly as one signed-distance field in the 25 mm frame: a big spoked cartwheel with a thick rim of felloes
and iron nails, a hub and an axle stub, standing on edge; flame tongues licking up and back off the rim and the
spokes; the woman crouched on the hub, gripping the rim, with a hunched back, bent knees, long hair streaming back
in the wind, a wailing face; a scorched track behind the wheel, a fence and a lantern-lit house gatepost.

Base (cobblestone): a village lane.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Katawaguruma", "diam": 25.0, "size": "M", "height": 19.0, "color": (90, 60, 40)}
TAGS = {"category": "monster", "race": "katawaguruma", "creature_type": "undead", "role": "burning wheel",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["flaming wheel", "wailing woman", "streaming hair"],
        "pose": "rolling down a lane, the woman crouched on the hub"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=6767):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), config.vox(0.075))
    G = H + 0.2
    # ---- the great wheel on edge, rolling toward -Y (axle along X), leaning a little into the roll
    nz = Noise3(0.9, seed)
    WR = 7.2
    Rw = rot_matrix(0, 7, 0)
    contact = np.array([0.0, 0.5, G - 0.3])
    wc = contact + Rw @ np.array([0, 0, WR])
    W = lambda v: wc + Rw @ np.asarray(v, float)  # wheel-local point -> world
    ax = Rw @ np.array([1.0, 0, 0])
    f.add(Torus(wc, ax, WR - 0.55, 0.7), k=0.05)  # rim of felloes
    for j in range(16):  # iron nails round the rim
        a = j * 2 * math.pi / 16
        f.add(Sphere(W([0, (WR - 0.05) * math.cos(a), (WR - 0.05) * math.sin(a)]), fp(0.3, 0.42)), k=0.03)
    for j in range(6):  # felloe joints
        a = j * 2 * math.pi / 6 + 0.26
        f.add(Box(W([0, (WR - 0.55) * math.cos(a), (WR - 0.55) * math.sin(a)]), (0.85, fp(0.3, 0.45), fp(0.3, 0.45)), 0.05, Rw @ rot_matrix(math.degrees(a), 0, 0)), k=0.03)
    f.add(Tube([W([-1.3, 0, 0]), W([1.3, 0, 0])], [1.3, 1.3]), k=0.1)  # hub
    f.add(Tube([W([-2.4, 0, 0]), W([-1.3, 0, 0])], [0.55, 0.6]), k=0.05)  # axle stub
    f.add(Tube([W([1.3, 0, 0]), W([2.6, 0, 0])], [0.6, 0.55]), k=0.05)  # axle stub she sits on
    for j in range(12):  # spokes
        a = j * 2 * math.pi / 12
        d = np.array([0, math.cos(a), math.sin(a)])
        f.add(Tube([W(d * 1.2), W(d * (WR - 1.0))], [fp(0.38, 0.52), fp(0.33, 0.5)]), k=0.05)
    # ---- broad, wavy licks of flame off the rear and top of the rim, merging into sheets that trail behind the roll
    for j in range(15):
        a = math.radians(-35 + 200 * j / 14)  # angle measured from the rear (+Y)
        b = W([0.2 * ((-1) ** j), (WR - 0.3) * math.cos(a), (WR - 0.3) * math.sin(a)])
        out = Rw @ _n(np.array([0, math.cos(a), math.sin(a)]))
        L = 1.4 + 0.5 * ((j * 7) % 3) / 2
        wv = 0.35 * math.sin(j * 1.7)
        Q = spline([b, b + out * 0.5 * L + np.array([wv, 0.7 * L, 0.35 * L]), b + out * 0.75 * L + np.array([-wv, 1.5 * L, 0.7 * L]),
                    b + out * 0.8 * L + np.array([wv * 1.5, 2.3 * L, 0.9 * L])], 3)
        f.add(Tube(Q, np.linspace(0.85, fp(0.3, 0.47), len(Q)).tolist()), k=0.45)
    for j in range(4):  # flames running along spokes
        a = math.radians(20 + 35 * j)
        b = W([0.45, 3.4 * math.cos(a), 3.4 * math.sin(a)])
        f.add(Tube(spline([b, b + np.array([0.3, 0.8, 0.7]), b + np.array([0.1, 1.7, 1.4])], 2), np.linspace(0.6, fp(0.3, 0.47), 5).tolist()), k=0.3)
    # ---- the woman, enlarged, seated on the outer axle facing the viewer
    S = 1.35
    hb = W([2.4, -0.2, 0.4])
    f.add(Ellipsoid(hb + np.array([0.3, 0.1, 1.2]) * S, (0.9 * S, 0.8 * S, 1.3 * S), rot_matrix(-10, 0, 0)), k=0.5)  # torso in a kimono
    f.add(Ellipsoid(hb + np.array([0.3, -0.3, -0.1]) * S, (1.2 * S, 1.2 * S, 0.7 * S)), k=0.5)  # lap
    for sg in (-1, 1):  # knees drawn up, feet tucked
        kn = hb + np.array([0.3 + sg * 0.55, -1.2, 0.5]) * S
        f.add(Tube([hb + np.array([0.3 + sg * 0.5, -0.2, 0.1]) * S, kn, hb + np.array([0.3 + sg * 0.45, -0.8, -0.7]) * S], [0.55 * S, 0.45 * S, fp(0.38, 0.47) * S]), k=0.25)
    hd = hb + np.array([0.3, -0.35, 3.0]) * S
    f.add(Tube([hb + np.array([0.3, -0.1, 2.3]) * S, hd + np.array([0, 0.2, -0.6]) * S], [fp(0.35, 0.5) * S] * 2), k=0.15)  # neck
    f.add(Ellipsoid(hd, (0.75 * S, 0.8 * S, 0.9 * S)), k=0.2)
    for sg in (-1, 1):
        f.sub(Ellipsoid(hd + np.array([sg * 0.3, -0.72, 0.15]) * S, (0.19 * S, 0.15 * S, fp(0.13, 0.18) * S)), k=0.03)  # anguished eyes
        f.add(Tube([hd + np.array([sg * 0.12, -0.72, 0.42]) * S, hd + np.array([sg * 0.45, -0.65, 0.3]) * S], [fp(0.1, 0.35) * S] * 2), k=0.04)  # brows drawn up
    f.sub(Ellipsoid(hd + np.array([0, -0.74, -0.42]) * S, (0.22 * S, 0.2 * S, 0.3 * S)), k=0.04)  # wailing mouth
    for (sg, ang) in ((-1, 75), (1, 105)):  # arms out, gripping the burning rim
        sh = hb + np.array([0.3 + sg * 0.85, -0.1, 2.0]) * S
        rimp = W([0.65, (WR - 0.85) * math.cos(math.radians(ang)), (WR - 0.85) * math.sin(math.radians(ang))])
        el = (sh + rimp) / 2 + np.array([0.9, -0.3, -0.2])
        f.add(Tube([sh, el, rimp], [fp(0.4, 0.5), fp(0.34, 0.48), fp(0.3, 0.47)]), k=0.12)
        f.add(Sphere(rimp, 0.4), k=0.05)
    rngh = np.random.default_rng(seed)
    for j in range(10):  # long hair streaming back in the wind, up and over the top of the rim
        a = math.radians(-80 + 18 * j)
        p = hd + np.array([0.6 * math.sin(a), 0.45, 0.55 * math.cos(a) + 0.25]) * S
        end = W([0.3 + 0.25 * math.sin(a), (WR + 0.6) * math.cos(math.radians(55 + 4 * j)), (WR + 0.6) * math.sin(math.radians(55 + 4 * j))])
        Q = spline([p, p + np.array([0.3 * math.sin(a), 1.2, 0.8]) + rngh.normal(0, 0.15, 3), (p + end) / 2 + np.array([0.6, 0.2, 1.4]), end,
                    end + np.array([0, 1.4, -0.4])], 3)
        f.add(Tube(Q, np.linspace(fp(0.42, 0.52), fp(0.3, 0.47), len(Q)).tolist()), k=0.12)
    HEAD_TOP = float(max(wc[2] + WR + 2.6, hd[2] + 1.2) - H)
    # ---- the lane: scorched track, dust kicked up behind, scattered embers
    for j in range(3):
        f.add(Box(np.array([0.0, 6.5 + 1.6 * j, G + 0.15]), (0.8, 0.6, fp(0.15, 0.3)), 0.1), k=0.05)  # scorch marks
    for (o, r_) in (((0.4, 2.2, 0.5), 1.0), ((-0.6, 3.2, 0.8), 0.9), ((0.5, 4.0, 1.3), 0.75), ((-0.2, 4.8, 1.8), 0.6)):  # dust cloud behind
        f.add(Displace(Sphere(contact + np.array(o), r_), lambda X, Y, Z: 0.12 * nz(X * 3, Y * 3, Z * 3), 0.15), k=0.4)
    rnge = np.random.default_rng(seed + 5)
    for j in range(12):  # embers scattered on the lane
        p = np.array([rnge.uniform(-3.5, 4.5), rnge.uniform(-6.0, 8.0), G + 0.15])
        if math.hypot(p[0], p[1]) > R_top - 1.0:
            continue
        f.add(Sphere(p, fp(0.3, 0.45)), k=0.08)
    # ---- the house: a plastered wall on a timber frame, its sliding door left ajar
    wx = -8.6
    f.add(Box(np.array([wx, -0.5, G + 3.2]), (fp(0.4, 0.5), 4.6, 3.4), 0.08), k=0.03)  # wall
    f.sub(Box(np.array([wx - 0.2, 0.2, G + 2.4]), (1.0, 1.3, 2.4), 0.05), k=0.03)  # door opening
    for y in (-5.0, -1.1, 1.5, 3.9):
        f.add(Box(np.array([wx + 0.25, y, G + 3.2]), (0.35, 0.3, 3.45), 0.05), k=0.03)  # timber posts
    f.add(Box(np.array([wx + 0.25, -0.5, G + 4.9]), (0.35, 4.6, 0.3), 0.05), k=0.03)  # lintel beam
    f.add(Box(np.array([wx + 0.25, -0.5, G + 6.75]), (1.0, 4.8, fp(0.25, 0.47)), 0.08, rot_matrix(0, -12, 0)), k=0.04)  # eave
    dr = np.array([wx + 0.55, -0.65, G + 2.4])  # the sliding door, slid half open
    f.add(Box(dr, (fp(0.2, 0.45), 0.85, 2.35), 0.04), k=0.03)
    if not config.FDM:
        for zz in (-1.2, -0.4, 0.4, 1.2):
            f.sub(Box(dr + np.array([0.2, 0, zz]), (0.06, 0.7, 0.04), 0.01), k=0.01)  # door lattice
    f.add(Box(dr + np.array([0.25, 0.75, 0]), (0.12, 0.08, 0.3), 0.03), k=0.02)  # pull
    gp = np.array([7.5, -5.0, G])
    f.add(Box(gp + np.array([0, 0, 4.0]), (0.5, 0.5, 4.2), 0.05), k=0.03)  # gatepost
    f.add(Box(gp + np.array([-0.85, 0, 6.6]), (0.4, 0.4, 0.65), 0.1), k=0.03)  # lantern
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
    base, _ = textured_base(META["diam"], "cobblestone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the rim flames above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/katawaguruma.py",
#  "items": [
#   {"id": "detail:katawaguruma", "name": "Katawaguruma", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/katawaguruma.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["flaming wheel", "streaming hair", "wailing woman"],
#     "origin": ["japanese"],
#     "pose": ["rolling down a lane, the woman crouched on the hub"],
#     "race": ["katawaguruma"],
#     "role": ["burning wheel"]}}
#  ]}
# ///

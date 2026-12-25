"""Tofu-kozo, Small, 25 mm base: the tofu boy of Japanese folklore, a small child under an enormous straw
hat who appears on rainy nights carrying a tray with a block of tofu stamped with a maple leaf, and trots
along behind travellers offering it; he is harmless, though in some tellings the tofu grows mould on
whoever eats it. He stands on a wet stone path in a short kimono and geta, holding his tray out in both
hands, the big hat tipped back to show a round, shy face.

Built directly as one signed-distance field in the 25 mm frame: geta and bare feet, a short kimono with a
sash, arms forward holding a lacquered tray with a block of tofu (a maple-leaf stamp pressed into its top),
a round child's head with a shy smile and big eyes, a wide conical straw hat with plaited rings and a chin
cord; puddles and a dropped umbrella on the path.

Base (flagstone): a wet stone path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Tofu-kozo", "diam": 25.0, "size": "S", "height": 15.0, "color": (200, 160, 120)}
TAGS = {"category": "monster", "race": "tofu-kozo", "creature_type": "fey", "role": "harmless follower",
        "weapons": [], "gear": ["straw hat", "tofu tray", "geta"], "armor": "none",
        "features": ["child", "huge straw hat", "tofu with a maple-leaf stamp"],
        "pose": "standing on a wet path, offering a tray of tofu"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=8181):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(0.07))
    nz = Noise3(0.5, seed)
    G = H + 0.15
    # ---- geta and bare feet
    for sx in (-1, 1):
        gc = np.array([sx * 1.1, 0.3, G])
        f.add(Box(gc + np.array([0, 0, 1.0]), np.array([0.7, 1.5, config.fdm_pick(0.3, 0.45)]), 0.1), k=0.05)
        for ty in (-0.9, 0.8):
            f.add(Box(gc + np.array([0, ty, 0.42]), np.array([0.65, config.fdm_pick(0.3, 0.46), 0.42]), 0.08), k=0.04)
        ft = gc + np.array([0, -0.15, 1.5])
        f.add(Ellipsoid(ft, (0.48, 1.0, 0.3)), k=0.15)
        f.add(Tube(spline([ft + np.array([-0.45, 0.2, -0.15]), ft + np.array([0, -0.5, 0.25]), ft + np.array([0.45, 0.2, -0.15])], 3), [rf(0.24)] * 7), k=0.05)  # thong
        f.add(Cone(ft + np.array([0, 0.2, 0.1]), np.array([sx * 1.0, 0.1, G + 3.6]), 0.42, 0.5), k=0.25)  # shin
    # ---- short kimono with a sash
    f.add(Dress((0.0, 0.1), 1.75, 1.45, G + 7.2, G + 3.0, flare=0.12, folds=(0.16, 12), hem_amp=0.1, bead=config.fdm_pick(0.32, 0.46), seed=seed), k=0.2)
    f.add(Ellipsoid(np.array([0, 0.1, G + 7.8]), (1.8, 1.4, 1.6)), k=0.6)
    f.add(Torus(np.array([0, 0.1, G + 6.6]), (0, 0, 1.0), 1.8, config.fdm_pick(0.3, 0.46)), k=config.fdm_pick(0.06, 0.2))  # sash
    f.add(Ellipsoid(np.array([0.9, -1.3, G + 6.6]), (0.4, 0.2, 0.35)), k=0.06)  # sash knot
    for sx in (-1, 1):
        f.add(Tube([np.array([sx * 0.85, -0.6, G + 9.1]), np.array([-sx * 0.35, -1.35, G + 6.9])], [config.fdm_pick(0.26, 0.42)] * 2), k=0.1)  # collar
    # ---- arms forward holding the tray, kimono sleeves hanging from the forearms
    fp = config.fdm_pick
    tc = np.array([0, -3.3, G + 7.2])
    for sx in (-1, 1):
        sh = np.array([sx * 1.7, 0.1, G + 8.6])
        el = np.array([sx * 2.0, -1.4, G + 7.2])
        wr = tc + np.array([sx * 1.75, 0.55, -0.3])
        f.add(Tube([sh, el, wr], [0.68, 0.55, 0.42]), k=0.3)
        # hanging sleeve: a flat panel below the forearm, its hem swinging a little back
        ax = _n(wr - el)
        down = _n(np.array([0, 0.25, -1.0]) - np.dot(np.array([0, 0.25, -1.0]), ax) * ax)
        sc = el + ax * 0.75 + down * 0.85
        f.add(_FlatEllipse(sc, ax, down, np.cross(ax, down), 1.15, 1.0, fp(0.32, 0.48)), k=0.25)
        f.add(Tube([sc + down * 0.95 - ax * 0.8, sc + down * 1.0, sc + down * 0.95 + ax * 0.8], [fp(0.3, 0.46)] * 3), k=0.1)  # sleeve hem
        # small hand gripping the tray's rim: palm under the edge, fingers wrapped over onto the top
        hd = tc + np.array([sx * 1.85, 0.4, -0.35])
        f.add(Ellipsoid(hd, (0.38, 0.5, 0.28)), k=0.12)
        for j in range(4):
            y0 = tc[1] + 0.85 - 0.33 * j
            pts = [np.array([sx * 2.05, y0, tc[2] - 0.25]), np.array([sx * 2.15, y0, tc[2] + 0.2]), np.array([sx * 1.8, y0, tc[2] + 0.48])]
            f.add(Tube(pts, [rf(0.16)] * 3), k=0.05)  # finger
        f.add(Tube([hd + np.array([-sx * 0.2, 0.45, 0.1]), np.array([sx * 1.55, tc[1] + 1.25, tc[2] + 0.45])], [rf(0.17), rf(0.16)]), k=0.05)  # thumb
    f.add(Box(tc, np.array([1.9, 1.5, fp(0.22, 0.45)]), 0.12), k=0.05)  # lacquered tray
    f.add(Box(tc + np.array([0, 0, 0.3]), np.array([1.9, 1.5, 0.12]), 0.06), k=0.0)
    tf = tc + np.array([0, 0, 1.0])
    moist = lambda X, Y, Z: 0.012 * nz(X * 6, Y * 6, Z * 6)
    f.add(Displace(Box(tf, np.array([1.1, 0.85, 0.75]), 0.32), moist, 0.04), k=0.05)  # block of tofu, soft-edged and moist
    for (dx, dy, dz) in ((0.75, -0.86, 0.3), (-0.5, -0.86, -0.15), (0.2, -0.86, 0.45), (1.11, -0.2, 0.1)):  # beads of moisture
        f.add(Sphere(tf + np.array([dx, dy, dz]), fp(0.16, 0.3)), k=0.04)
    leaf_c = tf + np.array([0, 0.05, 0.76])
    dep = fp(0.22, 0.3)
    f.sub(Sphere(leaf_c + np.array([0, 0, 0.12]), 0.3), k=0.03)  # leaf centre
    for lobe in range(5):  # maple-leaf stamp pressed deep into the top
        a = math.radians(90 + (lobe - 2) * 42)
        u = np.array([math.cos(a), math.sin(a), 0])
        ln = 0.42 if lobe == 2 else (0.36 if lobe in (1, 3) else 0.28)
        f.sub(_FlatEllipse(leaf_c + u * (ln + 0.05), u, np.array([-u[1], u[0], 0]), np.array([0, 0, 1.0]), ln, fp(0.15, 0.2), dep), k=0.02)
    f.sub(Tube([leaf_c, leaf_c + np.array([0, -0.6, 0])], [fp(0.1, 0.16)] * 2), k=0.02)  # stem
    # ---- round child's head with a bowl-cut fringe, big eyes, brows and a clear smile
    hc = np.array([0, -0.2, G + 11.1])
    f.add(Cone(np.array([0, 0.1, G + 9.0]), hc + np.array([0, 0.2, -1.2]), 0.6, 0.6), k=0.3)
    f.add(Ellipsoid(hc, (1.75, 1.65, 1.75)), k=0.3)
    f.add(Ellipsoid(hc + np.array([0, -0.4, -0.9]), (1.35, 1.2, 0.9)), k=0.5)  # round cheeks
    hcz, hcy = hc[2], hc[1]
    bowl = Func(lambda X, Y, Z: np.maximum(Ellipsoid(hc + np.array([0, 0.08, 0.12]), (1.92, 1.82, 1.9))(X, Y, Z),
                                           (hcz + 0.62 - 0.42 * (Y - (hcy - 1.8))) - Z),
                hc - 2.2, hc + 2.2)
    f.add(bowl, k=0.08)  # bowl-cut hair, a straight fringe over the brows
    if not config.FDM:
        for j in range(9):  # fringe strands
            x = -1.2 + 0.3 * j
            yb = hcy - 1.86 * math.sqrt(max(1 - (x / 1.92) ** 2, 0.0))
            f.sub(Tube([np.array([x, yb - 0.1, hcz + 0.5]), np.array([x * 1.05, yb - 0.05, hcz + 1.1])], [0.09, 0.07]), k=0.02)
    fy = hcy - 1.85
    for sx in (-1, 1):
        e = np.array([sx * 0.62, fy + 0.22, hcz + 0.05])
        f.sub(Ellipsoid(e, (0.46, 0.32, 0.48)), k=0.06)  # deep socket
        f.add(Sphere(e + np.array([0, 0.06, 0]), 0.42), k=0.02)  # big eye
        f.sub(Sphere(e + np.array([0, -0.38, 0.03]), 0.22), k=0.02)  # pupil
        f.add(Tube([np.array([sx * 0.25, fy + 0.4, hcz + 0.55]), np.array([sx * 0.62, fy + 0.32, hcz + 0.7]), np.array([sx * 0.98, fy + 0.5, hcz + 0.58])], [rf(0.13), rf(0.15), rf(0.12)]), k=0.05)  # brow, raised shyly
        f.add(Ellipsoid(np.array([sx * 1.0, fy + 0.45, hcz - 0.55]), (0.38, 0.16, 0.24)), k=0.08)  # rosy cheek
        f.add(Ellipsoid(hc + np.array([sx * 1.7, 0.1, -0.1]), (0.3, 0.45, 0.55)), k=0.15)  # ear
    f.add(Sphere(np.array([0, fy + 0.05, hcz - 0.38]), 0.28), k=0.08)  # button nose
    smile = [np.array([x, hcy - 1.66 + 0.3 * x * x, hcz - 0.95 + 0.32 * (x / 0.62) ** 2]) for x in np.linspace(-0.62, 0.62, 7)]
    f.sub(Tube(smile, [fp(0.13, 0.18)] * 7), k=0.03)  # clear smile, corners up
    # ---- enormous straw hat tipped well back: woven texture and a frayed brim
    hn = _n(np.array([0, 0.62, 1.0]))
    kc = hc + np.array([0, 0.95, 1.35])
    ku = np.array([1.0, 0, 0])
    kv = _n(np.cross(hn, ku))

    def weave(X, Y, Z):
        px, py, pz = X - kc[0], Y - kc[1], Z - kc[2]
        a_ = np.arctan2(px * kv[0] + py * kv[1] + pz * kv[2], px)
        r_ = np.sqrt(px ** 2 + py ** 2 + pz ** 2)
        return fp(0.045, 0.03) * np.sin(a_ * 44) * np.sin(r_ * 2 * math.pi / 0.6)  # over-and-under plait

    def crown(X, Y, Z):  # a flat-based cone (the round-ended Cone would bulge a 3.2 mm ball down over the face)
        px, py, pz = X - kc[0], Y - kc[1], Z - kc[2]
        h = px * hn[0] + py * hn[1] + pz * hn[2]
        rr = np.sqrt(np.maximum(px ** 2 + py ** 2 + pz ** 2 - h * h, 0.0))
        sl = math.atan2(3.2 - 0.4, 2.6)
        return np.maximum(np.maximum((rr - (3.2 - (3.2 - 0.4) * h / 2.6)) * math.cos(sl), -h), h - 2.6)
    f.add(Displace(_FlatEllipse(kc, ku, kv, hn, 5.4, 5.4, fp(0.4, 0.58)), weave, 0.06), k=0.15)  # broad brim
    f.add(Displace(Func(crown, kc - 3.6, kc + 3.6), weave, 0.05), k=0.3)  # conical crown
    f.add(Sphere(kc + hn * 2.6, 0.45), k=0.2)  # knot at the peak
    for r in (1.6, 3.0):
        f.add(Torus(kc + hn * 0.4, hn, r, fp(0.15, 0.22)), k=0.03)  # plaited rings
    rng = np.random.default_rng(seed)
    if config.FDM:  # straw ends too fine for FDM: a rolled brim edge instead
        f.add(Torus(kc, hn, 5.25, 0.62), k=0.15)
    for j in range(34 if not config.FDM else 0):  # frayed brim edge: ragged bites and short straw ends
        t = 2 * math.pi * j / 34 + rng.uniform(-0.05, 0.05)
        d = math.cos(t) * ku + math.sin(t) * kv
        if j % 2:
            if not config.FDM:
                f.sub(Sphere(kc + d * rng.uniform(5.45, 5.6), rng.uniform(0.3, 0.42)), k=0.04)
        else:
            p0 = kc + d * 5.2
            f.add(Cone(p0, p0 + d * rng.uniform(0.4, 0.6) + hn * rng.uniform(-0.1, 0.1), fp(0.36, 0.5), fp(0.3, 0.45)), k=0.05)
    for sx in (-1, 1):
        f.add(Tube(spline([kc + ku * sx * 1.6 - hn * 0.2, hc + np.array([sx * 1.6, -0.15, -1.2]), hc + np.array([0, -0.9, -2.05])], 3), [rf(0.22)] * 7), k=0.05)  # chin cord, behind the cheeks
    HEAD_TOP = float((kc + hn * 2.6)[2] + 0.4 - H)
    # ---- puddles and a dropped paper umbrella, half open, ribbed and torn
    for (x, y, a) in ((-5.6, -4.6, 1.8), (5.2, -5.4, 1.4), (6.2, 4.2, 1.2)):
        f.add(Ellipsoid(np.array([x, y, G - 0.3]), (a, a * 0.7, 0.42)), k=0.3)  # still puddle surface
    T = np.array([-6.8, 1.0, G + 2.3])
    ua = _n(np.array([0.35, 0.9, -0.25]))  # rim resting on the path at one point, not sunk into it
    al, Lc, th = math.radians(50), 2.6, fp(0.37, 0.5)
    hmax = Lc * math.cos(al)

    def canopy(X, Y, Z):
        qx, qy, qz = X - T[0], Y - T[1], Z - T[2]
        h = qx * ua[0] + qy * ua[1] + qz * ua[2]
        rr = np.sqrt(np.maximum(qx ** 2 + qy ** 2 + qz ** 2 - h * h, 0.0))
        dsurf = rr * math.cos(al) - h * math.sin(al)
        return np.maximum(np.maximum(np.abs(dsurf) - th, -h), h - hmax)
    f.add(Func(canopy, T - 3.5, T + 3.5), k=0.05)  # paper canopy, half open

    def hub(X, Y, Z):  # the folded ribs bunched at the top fill the canopy's narrow apex
        qx, qy, qz = X - T[0], Y - T[1], Z - T[2]
        h = qx * ua[0] + qy * ua[1] + qz * ua[2]
        rr = np.sqrt(np.maximum(qx ** 2 + qy ** 2 + qz ** 2 - h * h, 0.0))
        return np.maximum(np.maximum(rr * math.cos(al) - h * math.sin(al), -h), h - 1.1)
    f.add(Func(hub, T - 2.0, T + 2.0), k=0.25)
    uu = _n(np.cross(ua, (0, 0, 1)))
    uv = np.cross(ua, uu)
    for j in range(10):  # bamboo ribs on the outside of the canopy
        t = 2 * math.pi * j / 10
        g = math.cos(al) * ua + math.sin(al) * (math.cos(t) * uu + math.sin(t) * uv)
        nrm = -math.sin(al) * ua + math.cos(al) * (math.cos(t) * uu + math.sin(t) * uv)
        f.add(Tube([T + nrm * th, T + g * (Lc - 0.1) + nrm * th], [fp(0.34, 0.45)] * 2), k=0.12)  # merged into the paper, ending at the rim
    f.add(Torus(T + ua * hmax, ua, hmax * math.tan(al), fp(0.38, 0.5)), k=0.1)  # rolled rim
    for (t, r) in ((0.94, 0.5), (4.71, 0.55)):  # torn paper: ragged bites out of the rim, between the ribs
        q = T + (Lc + 0.35) * (math.cos(al) * ua + math.sin(al) * (math.cos(t) * uu + math.sin(t) * uv))
        f.sub(Sphere(q, r + 0.3), k=0.15)
    f.add(Cone(T - ua * 0.35, T + ua * 4.4, fp(0.3, 0.46), fp(0.3, 0.46)), k=0.05)  # shaft
    f.add(Cone(T + ua * 3.4, T + ua * 4.5, 0.36, 0.34), k=0.05)  # handle
    f.add(Sphere(T - ua * 0.35, 0.3), k=0.05)  # top cap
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
    """Top of the straw hat's crown above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tofu_kozo.py",
#  "items": [
#   {"id": "detail:tofu_kozo", "name": "Tofu-kozo", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/tofu_kozo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["child", "huge straw hat", "tofu with a maple-leaf stamp"],
#     "gear": ["geta", "straw hat", "tofu tray"],
#     "origin": ["japanese"],
#     "pose": ["standing on a wet path, offering a tray of tofu"],
#     "race": ["tofu-kozo"],
#     "role": ["harmless follower"]}}
#  ]}
# ///

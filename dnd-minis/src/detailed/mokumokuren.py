"""Mokumokuren, Medium, 25 mm base: the many-eyed paper screen of Japanese folklore, the torn shoji of an
abandoned house in which dozens of eyes open, one to a pane, and follow anyone who enters. A corner of the
ruined house stands on its rotten veranda: two shoji screens in a timber frame with a lintel and a scrap of
tiled eave above, their paper torn and sagging, eyes of every size staring out of the panes, a few of them
blinking half-shut. A fallen paper lantern and fallen roof tiles lie on the boards.

Built directly as one signed-distance field in the 25 mm frame: a veranda of planks with gaps and a
raised sill, two posts and a lintel, an eave of round tiles over a rafter end, two shoji screens with a
kumiko lattice of thin bars over a paper web, several panes torn open with ragged edges, and an eye
(socket, lids, eyeball, iris, pupil) in most of the intact panes.

Base (flagstone): the yard of the ruined house.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Mokumokuren", "diam": 25.0, "size": "M", "height": 20.0, "color": (190, 170, 140)}
TAGS = {"category": "monster", "race": "mokumokuren", "creature_type": "aberration", "role": "watcher",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["many eyes", "shoji screen", "haunted house", "torn paper", "tsukumogami"],
        "pose": "eyes staring from every pane of a ruined screen"}
HEAD_TOP = None


def build(seed=9001):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.5), config.vox(0.096))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    wood = lambda X, Y, Z: 0.05 * nz(X * 2, Y * 0.5, Z * 2)
    # ---- rotten veranda of planks
    VT = G + 1.4
    for j in range(-5, 6):
        x = j * 2.05
        sag = -0.12 * rng.uniform(0, 1)
        f.add(Displace(Box(np.array([x, 1.0, VT - 0.3 + sag]), np.array([config.fdm_pick(0.95, 1.08), 7.0, config.fdm_pick(0.36, 0.5)]), config.fdm_pick(0.12, 0.3), rot_matrix(rng.uniform(-1.5, 1.5), 0, 0)), wood, 0.06), k=0.05)
    for sy in (-1, 1):  # joists under the planks
        f.add(Box(np.array([0, 1.0 + sy * 4.5, VT - 1.0]), np.array([11.5, 0.5, 0.45]), 0.1), k=0.05)
    f.sub(Box(np.array([4.1, -4.4, VT - 0.3]), np.array([1.1, 1.6, 0.6]), 0.2, rot_matrix(0, 0, 12)), k=0.1)  # broken plank hole
    # ---- posts, sill, lintel
    YS = 2.2  # plane of the screens
    X0, X1 = -7.6, 7.6
    ZT = VT + 15.0
    grain = lambda X, Y, Z: config.fdm_pick(1.0, 0.5) * (0.07 * nz(X * 3.0, Y * 3.0, Z * 0.25) + 0.03 * nz(X * 6, Y * 6, Z * 0.6))  # noqa: E731  long vertical grain
    for x in (X0, X1):
        f.add(Displace(Box(np.array([x, YS, (VT + ZT) / 2 + 0.3]), np.array([0.75, 0.75, (ZT - VT) / 2 + 0.3]), 0.12), grain, 0.1), k=0.05)
        for sxf, syf in (((-1, -1), (1, -1), (-1, 1), (1, 1)) if not config.FDM else ()):  # rot eating the foot of the post
            f.sub(Displace(Ellipsoid(np.array([x + sxf * 0.8, YS + syf * 0.8, VT + 0.9 + 0.3 * rng.uniform()]), (0.55, 0.55, 1.1)),
                           lambda X, Y, Z: 0.15 * nz(X * 4, Y * 4, Z * 4), 0.16), k=0.15)
    f.add(Box(np.array([0, YS, VT + 0.3]), np.array([X1, 0.6, config.fdm_pick(0.3, 0.5)]), 0.08), k=0.05)  # sill with its track
    f.add(Displace(Box(np.array([0, YS, ZT + 0.4]), np.array([X1 + 0.9, 0.7, 0.6]), 0.1), wood, 0.06), k=0.05)  # lintel
    # ---- eave of round tiles over a rafter end
    er = rot_matrix(25, 0, 0)
    ec = np.array([0, YS - 1.2, ZT + 0.55])
    f.add(Box(ec, np.array([X1 + 1.2, 2.6, config.fdm_pick(0.3, 0.5)]), 0.1, er), k=0.1)
    for ti, x in enumerate(np.arange(X0 - 0.6, X1 + 0.7, 1.2)):
        if ti == 9:
            continue  # a broken tile gap
        if ti == 10:  # its neighbour cracked and slipped down the slope
            a = ec + np.array([x, 0, 0]) + er @ np.array([0, 1.6, 0.35])
            b = ec + np.array([x, 0, 0]) + er @ np.array([0, -3.1, 0.35])
            f.add(Cone(a, b, 0.42, 0.45), k=0.06)
            if not config.FDM:
                f.sub(Box((a + b) / 2, np.array([0.6, 0.08, 0.6]), 0.0, er), k=0.02)
            continue
        a = ec + np.array([x, 0, 0]) + er @ np.array([0, 2.4, 0.35])
        b = ec + np.array([x, 0, 0]) + er @ np.array([0, -2.6, 0.35])
        f.add(Cone(a, b, config.fdm_pick(0.42, 0.52), config.fdm_pick(0.45, 0.55)), k=0.06)
        f.add(Sphere(b, config.fdm_pick(0.48, 0.58)), k=0.05)
    for sx in (-1, 1):  # bargeboards along the ends of the eave
        f.add(Box(ec + np.array([sx * (X1 + 1.25), 0, 0]) + er @ np.array([0, -0.1, 0.25]), np.array([config.fdm_pick(0.25, 0.5), 2.75, 0.55]), 0.08, er), k=0.05)
    if not config.FDM:  # a cobweb strung in the top corner between the left post and the lintel
        cw = np.array([X0 + 0.75, YS - 0.9, ZT - 0.2])
        spokes = [cw + np.array([2.6 * math.cos(a), 0, -2.6 * math.sin(a)]) for a in np.linspace(0, math.pi / 2, 4)]
        for q in spokes:
            f.add(Tube([cw, q], [0.3, 0.3]), k=0.04)
        for rr in (1.1, 1.9):
            arc = [cw + np.array([rr * math.cos(a), 0.0, -rr * math.sin(a)]) * 1 + np.array([0, 0, 0]) for a in np.linspace(0, math.pi / 2, 6)]
            arc = [cw + (q - cw) * (1.0 - 0.06 * math.sin(i * math.pi / 5)) for i, q in enumerate(arc)]
            f.add(Tube(arc, [0.3] * len(arc)), k=0.04)
    HEAD_TOP = float(ec[2] + 1.6 - H)
    # ---- two shoji screens: paper web, kumiko lattice, torn panes, eyes
    T = config.fdm_pick(0.4, 0.52)  # half thickness of the paper web
    PY = YS + config.fdm_pick(0.12, -0.1)  # paper mid-plane (FDM: flush with the back of the frame)
    BY = config.fdm_pick(-0.2, -0.5)  # kumiko bars' offset from the screen plane
    nx, nz_ = 2, 4
    cells = []
    for s, (xa, xb) in enumerate(((X0 + 0.75, -0.05), (0.05, X1 - 0.75))):
        za, zb = VT + 0.6, ZT - 0.2
        cx = (xa + xb) / 2
        f.add(Box(np.array([cx, YS, (za + zb) / 2]), np.array([(xb - xa) / 2, 0.45, (zb - za) / 2]), 0.06), k=0.0)  # frame block
        f.sub(Box(np.array([cx, YS, (za + zb) / 2]), np.array([(xb - xa) / 2 - 0.5, 0.6, (zb - za) / 2 - 0.5]), 0.0), k=0.0)  # opening
        w = (xb - xa - 1.0) / nx
        h = (zb - za - 1.0) / nz_
        pbox = Box(np.array([cx, PY, (za + zb) / 2]), np.array([(xb - xa) / 2 - 0.4, T, (zb - za) / 2 - 0.4]), 0.0)
        washi = Noise3(0.25, seed + 3)
        def paper(X, Y, Z, pbox=pbox, xa=xa, za=za, w=w, h=h):  # sagging back between the bars, with long-fibred washi grain
            sag = config.fdm_pick(0.06, 0.0) * np.abs(np.sin(math.pi * (X - xa - 0.5) / w) * np.sin(math.pi * (Z - za - 0.5) / h))
            return pbox(X, Y - sag, Z) + 0.03 * washi(X * 1.0, Y * 1.0, Z * 0.3)
        lo_, hi_ = pbox.bbox()
        f.add(Func(paper, lo_ - 0.3, hi_ + 0.3), k=0.0)
        for i in range(1, nx):
            f.add(Box(np.array([xa + 0.5 + i * w, YS + BY, (za + zb) / 2]), np.array([0.42, 0.22, (zb - za) / 2 - 0.4]), 0.06), k=0.0)  # vertical bars, wide and shallow
        for j in range(1, nz_):
            f.add(Box(np.array([cx, YS + BY, za + 0.5 + j * h]), np.array([(xb - xa) / 2 - 0.4, 0.22, 0.42]), 0.06), k=0.0)  # horizontal bars
        for i in range(nx):
            for j in range(nz_):
                cells.append((s, np.array([xa + 0.5 + (i + 0.5) * w, YS, za + 0.5 + (j + 0.5) * h]), w, h))
    order = rng.permutation(len(cells))
    torn = set(order[:3].tolist())
    eyes = set(order[4:4 + len(cells) // 2 + 1].tolist())
    for k_, (s_, c, w, h) in enumerate(cells):
        if k_ in torn:  # a torn pane: a ragged hole through the paper, its edge fringed with torn flaps
            f.sub(Displace(Ellipsoid(c + np.array([0, 0.1, 0]), (w * 0.33, 1.2, h * 0.28)), lambda X, Y, Z: config.fdm_pick(0.14, 0.06) * nz(X * 3, Y * 3, Z * 3), 0.15), k=0.05)
            continue
        if k_ not in eyes:
            continue
        r = min((w / 2 - 0.5) / 1.4, h * 0.3) * rng.uniform(0.72, 1.0)  # almond eyes of varied size, kept inside the pane
        pf = PY - T  # paper front
        e = c + np.array([0, 0, rng.uniform(-0.15, 0.15) * h])
        e[1] = pf
        f.sub(Ellipsoid(e, (r * 1.3, 0.35, r * 0.64)), k=0.05)  # almond opening in the paper
        blink = rng.uniform() < 0.2
        f.add(Ellipsoid(e + np.array([0, 0.12, 0]), (r * 1.25, 0.42, r * 0.62)), k=0.04)  # eyeball, bulging a little out of the opening
        if blink:  # a shut eye: the lid drawn down, a lash line across it
            f.add(Ellipsoid(e + np.array([0, -0.05, 0]), (r * 1.25, 0.4, r * 0.6)), k=0.05)
            f.sub(Tube([e + np.array([x * r, -0.42, -0.08 * r - 0.25 * r * (1 - x * x)]) for x in np.linspace(-1.05, 1.05, 7)], [rf(0.14)] * 7), k=0.04)
        else:
            look = np.array([rng.uniform(-0.3, 0.3) * r, 0, rng.uniform(-0.1, 0.1) * r])
            f.add(Ellipsoid(e + look + np.array([0, -0.32, 0]), (r * 0.5, 0.14, r * 0.5)), k=0.04)  # iris disc
            f.sub(Sphere(e + look + np.array([0, -0.42 - max(r * 0.2, rf(0.2)) * 0.6, 0]), max(r * 0.2, rf(0.2))), k=0.02)  # pupil
        lt = config.fdm_pick(0.3, 0.45)
        for sz in (1, -1):  # crisp lids: a raised rim round the almond, heavier above
            pts = [e + np.array([r * 1.32 * math.cos(t), -0.08, sz * r * 0.66 * math.sin(t)]) for t in np.linspace(0.08, math.pi - 0.08, 9)]
            f.add(Tube(pts, [lt * (1.25 if sz > 0 else 1.0)] * len(pts)), k=0.05)
    # ---- a fallen paper lantern and fallen roof tiles on the boards
    lc = np.array([-4.8, -4.6, VT + config.fdm_pick(0.95, 0.75)])
    Rl = rot_matrix(70, 0, 30)
    ax = Rl @ np.array([0, 0, 1.0])
    sh_t = config.fdm_pick(0.36, 0.5)
    f.add(Ellipsoid(lc, (1.1, 1.1, 1.45), Rl), k=0.25)  # the paper body, resting on the boards
    side = np.array([0.2, -0.6, 0.77]) / np.linalg.norm([0.2, -0.6, 0.77])  # torn on its upper side, facing the viewer
    if not config.FDM:
        f.sub(Displace(Ellipsoid(lc + side * 1.15 + ax * 0.2, (0.75, 0.85, 0.85), Rl), lambda X, Y, Z: 0.15 * nz(X * 4, Y * 4, Z * 4), 0.16), k=0.05)  # torn side, a dark pocket
    for s in (np.linspace(-1.05, 1.05, 7) if not config.FDM else ()):  # bamboo ribs
        f.add(Torus(lc + ax * s, ax, 1.1 * math.sqrt(max(1 - (s / 1.45) ** 2, 0.08)) + 0.05, config.fdm_pick(0.22, 0.32)), k=0.08)
    for s in (-1, 1):  # the frame: rims top and bottom, and the hanging hoop
        f.add(Torus(lc + ax * s * 1.35, ax, 0.6, config.fdm_pick(0.22, 0.48)), k=0.05)
    f.add(Torus(lc + ax * 1.75, Rl @ np.array([1.0, 0, 0]), 0.45, config.fdm_pick(0.18, 0.48)), k=0.05)
    for (x, y, a) in ((3.0, -6.2, 20), (5.0, -5.0, -40), (1.6, -3.8, 70)):
        c = np.array([x, y, VT + config.fdm_pick(0.2, 0.0)])
        d = rot_matrix(0, 0, a) @ np.array([1.0, 0, 0])
        f.add(Cone(c - d * 1.1, c + d * 1.1, config.fdm_pick(0.42, 0.52), config.fdm_pick(0.45, 0.55)), k=0.2)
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
    """Top of the eave tiles above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mokumokuren.py",
#  "items": [
#   {"id": "detail:mokumokuren", "name": "Mokumokuren", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/mokumokuren.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["ruins", "urban"],
#     "features": ["haunted house", "many eyes", "shoji screen", "torn paper", "tsukumogami"],
#     "origin": ["japanese"],
#     "pose": ["eyes staring from every pane of a ruined screen"],
#     "race": ["mokumokuren"],
#     "role": ["watcher"]}}
#  ]}
# ///

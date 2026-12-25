"""Shrieker, Medium, 25 mm base: a giant cave fungus, a squat, swollen stalk crowned by a broad,
lumpy cap. Its pale stem is split by a ragged vertical mouth-slit that gapes as it shrieks, sound
rings rippling out across the cave floor. It is ringed by a cluster of lesser toadstools and puffballs.

Detail pass:
- Cap: thrown back off the mouth so the gills show, with an irregular, wavy rim and an inrolled lip that is
  part of the flesh (it was a dome sitting on a plain torus). True hollow underneath with radial gills, every
  other one short. Torn, flattened scabs in rings over the crown: the old warts were probed downward from
  above the cap, and `Field.surface_point` returns the last exit along a ray, so they ended up underneath.
- Stalk: a bowed stem with sinuous fibres, a swollen foot and root cords gripping the rock; a torn veil skirt.
- Mouth: a ragged gash with rolled lips of varying thickness, a ribbed throat and strands of flesh across it.
- Base: the shriek's ripples are three tapering arcs thrown forward of the mouth; bent-stemmed toadstools and
  pored puffballs stand wholly inside the plate (the old ones were sliced flat at its edge); a victim's skull.

Engraved HP 13 (SRD 5.1 Shrieker).

Conventions: millimetres, Z up, its mouth faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Sphere, field_from_ops, frame, rot_matrix, smax, smin
from detailed.canine import _n
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube, skull_ops

META = {"name": "Shrieker", "diam": 25.0, "size": "M", "height": 17.0, "color": (196, 170, 150)}
TAGS = {"category": "monster", "race": "shrieker", "creature_type": "plant", "role": "alarm",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["fungus", "mushroom cap", "gills", "mouth slit", "toadstools", "skull"], "pose": "shrieking"}
HEAD_TOP = None


class _Local(Func):
    """fn(u, v, w) in the frame R (columns u, v, w) about c, valid within radius r of c."""

    def __init__(self, c, R, fn, r):
        c = np.asarray(c, float)

        def world(X, Y, Z):
            dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
            return fn(*(R[0, i] * dx + R[1, i] * dy + R[2, i] * dz for i in range(3)))
        super().__init__(world, c - r, c + r)


def _rim(a):
    """Cap outline: relative radius at azimuth a, irregular with one deep lobe."""
    return 1.0 + 0.035 * np.sin(2 * a + 0.6) + 0.03 * np.sin(5 * a + 1.9) + 0.018 * np.sin(9 * a)


def _shell(rc, hc, zu, wob=0.0):
    """Cap flesh: the upper part of an ellipsoid (radius rc, height hc), hollowed below into a shallow cone zu
    deep at the rim, which leaves an inrolled lip round the edge."""
    def fn(u, v, w):
        a = np.arctan2(v, u)
        r = np.sqrt(u * u + v * v) / _rim(a)
        w = w - wob * (r / rc) ** 2 * np.sin(3 * a + 0.8)  # the rim rises and falls
        k0 = np.sqrt((r / rc) ** 2 + (w / hc) ** 2)
        k1 = np.sqrt((r / rc ** 2) ** 2 + (w / hc ** 2) ** 2) + 1e-6
        dome = k0 * (k0 - 1.0) / k1
        lip = np.sqrt((r - rc + 0.55) ** 2 + (w + 0.1) ** 2) - 0.75
        under = (zu * np.clip(1.0 - r / rc, 0.0, 1.0) - w) * 0.95
        return smin(smax(dome, under, 0.25), lip, 0.4) * 0.92
    return fn


def _gills(rc, zu, n, w0):
    """Radial gills hanging from the hollow, every other one short, their lower edges level with the lip."""
    def fn(u, v, w):
        a = np.arctan2(v, u)
        r = np.sqrt(u * u + v * v) / _rim(a)
        w = w - 0.45 * (r / rc) ** 2 * np.sin(3 * a + 0.8)
        d = None
        for off, r_in in ((0.0, 0.0), (math.pi / n, 0.62 * rc)):
            t = np.mod(a + off + math.pi / n, 2 * math.pi / n) - math.pi / n
            side = np.abs(t) * r - w0 / 2
            q = np.maximum(np.maximum(side, r_in - r), r - rc + 0.6)
            d = q if d is None else np.minimum(d, q)
        low = -0.12 - 0.5 * np.sin(np.clip(r / rc, 0, 1) * math.pi) - w  # bellied lower edge
        return np.maximum(np.maximum(d, low), w - zu * np.clip(1.0 - r / rc, 0, 1) - 0.5) * 0.9
    return fn


def _toadstool(x, y, H, hh, rc, lean):
    """A lesser toadstool: a bent stem swollen at the foot and a domed cap with a nipple, flat beneath."""
    q = np.array([x, y, H - 0.2])
    d = np.array([lean[0], lean[1], 0.0])
    st = config.r_haft(rc * 0.36)
    top = q + d * 0.6 + np.array([0, 0, hh])
    axis = _n(np.array([lean[0] * 0.5, lean[1] * 0.5, 1.0]))
    ops = [("add", Tube([q, q + d * 0.45 + np.array([0, 0, hh * 0.35]), q + d * 0.7 + np.array([0, 0, hh * 0.7]), top],
                        [st * 1.5, st * 1.1, st, st]), 0.2)]
    M = np.stack(frame(axis), 1)

    def cap(u, v, w):
        r = np.sqrt(u * u + v * v)
        k0 = np.sqrt((r / rc) ** 2 + (w / (rc * 0.85)) ** 2)
        k1 = np.sqrt((r / rc ** 2) ** 2 + (w / (rc * 0.85) ** 2) ** 2) + 1e-6
        return smax(k0 * (k0 - 1.0) / k1, -0.12 * rc - w, 0.2)
    ops.append(("add", _Local(top, M, cap, rc * 1.1), 0.1))
    ops.append(("add", Sphere(top + axis * rc * 0.78, rc * 0.24), 0.25))
    return ops


def build(seed=1703):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.092)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    lumpy = crust_fn(seed, amp=0.18, crack=0.0, cell=1.6)
    foot = np.array([0.3, 1.5, H])
    # the stalk bows back, then forward into the cap; the cap is thrown back off the mouth
    path = [foot + np.array(q) for q in ((0, 0, 1.2), (-0.1, 0.35, 4.0), (0.0, 0.35, 7.0), (0.25, 0.0, 9.6), (0.35, -0.2, 11.6))]
    ax0 = foot[:2]

    def fibres(X, Y, Z):  # sinuous longitudinal fibres, dying out toward the swollen foot
        a = np.arctan2(Y - ax0[1], X - ax0[0])
        q = np.sin(19 * a + 0.9 * np.sin(0.55 * Z) + 1.3 * np.sin(3 * a))
        return 0.15 * np.abs(q) * np.clip((Z - H - 0.8) / 2.0, 0.0, 1.0) + lumpy(X, Y, Z)
    ops = [("add", Displace(Ellipsoid(foot + np.array([0, 0, 1.5]), (4.3, 4.1, 2.5)), lumpy, 0.3), 0.0),  # swollen foot
           ("add", Displace(Tube(path, [3.7, 3.45, 3.1, 2.6, 2.4]), fibres, 0.4), 1.4)]
    for j in range(9):  # root cords gripping the rock
        a = 2 * math.pi * (j + rng.uniform(-0.25, 0.25)) / 9
        d = np.array([math.cos(a), math.sin(a), 0.0])
        e = np.array([-d[1], d[0], 0.0]) * rng.uniform(-0.7, 0.7)
        ln = rng.uniform(1.2, 2.2)
        ops.append(("add", Tube([foot + d * 3.2 + np.array([0, 0, 1.3]), foot + d * 4.5 + np.array([0, 0, 0.45]),
                                 foot + d * (4.4 + ln) + e + np.array([0, 0, 0.05])], [0.75, 0.55, rf(0.32)]), 0.5))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), h)
    f.apply_ops(ops)
    # ---- mouth: a ragged gash, widest above the middle, rolled lips, strands of flesh across the throat
    zs = np.linspace(1.9, 8.6, 13)
    half = lambda t: 1.45 * math.sin(math.pi * min(1.0, max(0.0, t)) ** 0.8) ** 0.7  # noqa: E731
    mid = lambda t: 0.3 + 0.28 * math.sin(5.5 * t + 0.4)  # noqa: E731
    lips = {-1: [], 1: []}
    for i, z in enumerate(zs):
        t = i / (len(zs) - 1)
        w = max(0.12, half(t))
        for sx in (-1, 1):
            x = mid(t) + sx * (w + (0.12 * math.sin(2.6 * i + sx) if 0 < i < len(zs) - 1 else 0.0))
            tp = f.surface_point((x, foot[1] + 0.2, H + z), (0, -1.0, 0), t_max=6.0)
            lips[sx].append(np.array([x, tp[1] + 0.12, H + z]))
    for i in range(1, len(zs) - 1):  # cut after every lip point is measured on the uncut stalk
        t = i / (len(zs) - 1)
        yf = min(lips[-1][i][1], lips[1][i][1])
        f.sub(Ellipsoid((mid(t), yf + 0.4, H + zs[i]), (max(0.12, half(t)), 2.5, 0.75)), k=config.fdm_pick(0.12, 0.4))
    for sx in (-1, 1):
        rs = [rf(0.34 + 0.2 * math.sin(math.pi * i / 12) + 0.07 * math.sin(2.1 * i + sx)) for i in range(13)]
        f.add(Tube(lips[sx], rs), k=0.3)
    for i, dz in ((3, 0.5), (6, -0.6), (9, 0.35)):
        a, b = lips[-1][i] + np.array([0, 0.75, 0]), lips[1][i] + np.array([0, 0.75, dz])
        m = (a + b) / 2 + np.array([0, 0.15, -0.2])
        f.add(Tube([a, (a + m) / 2, m, (b + m) / 2, b], [0.55, *config.fdm_pick((0.36, 0.33, 0.36), (0.62, 0.6, 0.62)), 0.55]), k=0.15)
    # ---- veil: the torn skirt left on the stalk, gone in front of the mouth
    vc = np.array([foot[0] + 0.25, foot[1], H + 9.9])

    def veil(X, Y, Z):
        dx, dy, z = X - vc[0], Y - vc[1], Z - vc[2]
        a = np.arctan2(dx, dy)  # 0 at the back
        r = np.sqrt(dx * dx + dy * dy)
        t = np.clip(-z / 1.9, 0.0, 1.0)
        shell = np.abs(r - (2.75 + config.fdm_pick(1.35, 0.55) * t ** 1.5 + 0.16 * t * np.sin(11 * a))) * 0.75 - config.fdm_pick(0.42, 0.85)
        hem = -(1.55 + 0.3 * np.sin(4 * a + 1.0) + 0.2 * np.sin(9 * a)) * np.clip((2.45 - np.abs(a)) / 0.35, 0.0, 1.0) + 2.0 * np.clip((np.abs(a) - 2.4) / 0.3, 0.0, 1.0)
        return smax(smax(shell, hem - z, 0.5), z - 0.2, 0.3) * 0.85
    f.apply(Func(veil, vc - np.array([5.2, 5.2, 2.6]), vc + np.array([5.2, 5.2, 0.6])), "add", 0.3)
    # ---- cap
    cc = path[-1] + np.array([0.0, -0.1, -0.2])
    M = rot_matrix(-13, 5, 0)
    rc, hc, zu = 7.6, 5.0, 1.7
    f.add(Displace(_Local(cc, M, _shell(rc, hc, zu, 0.45), 9.0), lumpy, 0.3), k=0.35)
    f.add(_Local(cc, M, _gills(rc, zu, config.fdm_pick(24, 13), config.fdm_pick(0.76, 1.5)), 9.0), k=0.06)
    f.add(Cone(path[-2], cc + M @ np.array([0, 0, 2.0]), 2.5, 2.7), k=0.5)  # the stalk runs up into the cap
    # warts: torn, flattened scabs in loose rings, big at the crown and small toward the rim
    for ring, (th, n, sz) in enumerate(((0.0, 1, 1.15), (0.36, 6, 0.95), (0.68, 10, 0.78), (0.98, 14, 0.62), (1.22, 17, 0.5))):
        for j in range(n):
            a = 2 * math.pi * (j + rng.uniform(-0.28, 0.28)) / n + ring * 0.7
            t = th + (rng.uniform(-0.08, 0.08) if ring else 0.0)
            d = M @ np.array([math.sin(t) * math.cos(a), math.sin(t) * math.sin(a), math.cos(t) * hc / rc])
            o = cc + M @ np.array([0, 0, 2.2])
            tp = f.surface_point(o, d, t_max=9.0)
            if tp is None:
                continue
            nrm = _n(np.array([f.sample([tp + e])[0] - f.sample([tp - e])[0] for e in np.eye(3) * 0.5]))
            u, v, _ = frame(nrm)
            sp = rng.uniform(0, math.pi)
            u, v = u * math.cos(sp) + v * math.sin(sp), v * math.cos(sp) - u * math.sin(sp)
            s = sz * rng.uniform(0.8, 1.2)
            f.add(Ellipsoid(tp + nrm * 0.05, (s, s * rng.uniform(0.6, 0.9), 0.4 * s + 0.1), np.stack([u, v, nrm], 1)), k=0.08)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    tp = f.surface_point(cc + np.array([0, 0, 2.2]), (0, 0, 1.0), t_max=9.0)
    HEAD_TOP = float(tp[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- cave floor: the shriek's ripples thrown forward, toadstools, puffballs, a victim's skull
    gops = []
    for j in range(3):
        r = 6.3 + 1.55 * j
        arc = math.radians(50 - 5 * j)
        A = np.linspace(-arc, arc, 25)
        pts = [np.array([foot[0] + r * math.sin(a), foot[1] - r * math.cos(a), H + 0.12]) for a in A]
        gops.append(("add", Tube(pts, [0.12 + 0.36 * math.cos(a / arc * math.pi / 2) ** 0.6 for a in A]), 0.12))
    for x, y, hh, r_, lean in ((-8.3, 3.6, 3.6, 1.65, (-0.7, 0.3)), (-6.8, 6.6, 2.5, 1.25, (-0.2, 0.7)), (-9.0, 0.7, 1.9, 1.0, (-0.5, -0.4)),
                               (8.3, 4.6, 2.9, 1.45, (0.6, 0.3)), (6.3, 7.4, 1.9, 1.05, (0.2, 0.6))):
        gops += _toadstool(x, y, H, hh, r_, lean)
    for x, y, r in ((8.7, -1.0, 1.25), (9.3, 1.3, 0.85), (7.7, -3.0, 0.75)):  # puffballs, each with its pore
        c = np.array([x, y, H + r * 0.6])
        gops += [("add", Displace(Sphere(c, r), lumpy, 0.2), 0.25), ("add", Sphere(c + np.array([0, 0, r * 0.95]), r * 0.34), 0.25),
                 ("sub", Sphere(c + np.array([0, 0, r * 1.35]), r * 0.24), 0.08)]
    sb, _ = skull_ops(np.array([-7.3, -5.0, H + 1.45]), rot_matrix(-14, -12, -30), s=config.fdm_pick(0.78, 0.9), jaw_open=0.0,
                       teeth=not config.FDM)
    gops += sb
    for x, y, r in ((-4.6, -9.0, 0.6), (4.4, 9.4, 0.7), (-3.2, 9.6, 0.5), (5.4, -8.4, 0.5)):
        gops.append(("add", Ellipsoid((x, y, H + 0.1), (r, r * 0.8, r * 0.65), rot_matrix(0, 0, 40 * x)), 0.15))
    ground = field_from_ops(gops, config.vox(0.092), pad=0.6)
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(ground.grid()[2], ground.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the cap above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shrieker.py",
#  "items": [
#   {"id": "detail:shrieker", "name": "Shrieker", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/shrieker.jpg", "hp": 13, "armor_class": 5, "challenge": 0.0, "stat_block": "Shrieker (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["caves", "forest", "swamp", "underdark"],
#     "features": ["fungus", "gills", "mouth slit", "mushroom cap", "skull", "toadstools"],
#     "pose": ["shrieking"],
#     "race": ["shrieker"],
#     "role": ["alarm"],
#     "theme": ["mushroom"]}}
#  ]}
# ///

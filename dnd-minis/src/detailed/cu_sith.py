"""Cù-sìth, Large, 50 mm base: the fairy hound of Scottish folklore (and of the Irish, as the cú sídhe), a
huge dog the size of a young bull with a shaggy dark-green coat, paws as broad as a man's hand and a long
tail coiled up over its back or plaited. It roams the moors silently, or lies in wait in the clefts of rocks,
and bays three times; whoever has not reached safety by the third bay is overtaken by terror, or carried
off to the fairy mound. Here it stands four-square on the moor before a standing stone, head raised, baying.

Body on the Dire Wolf's realism kit (`dire_wolf.py`): its canine legs and regional lock fur, with the
wolf's longer, narrower head (`wolf.py`) for a hound's muzzle, on a deep-chested, tucked-up frame. The coat
is shaggy all over rather than maned: long locks over the back, chest bib, breeches and leg feathering.
The paws are oversized, as the tale has them.

Built here:
- The tail: thick and furred, rising from the croup, arching up and forward and curled down onto the loin,
  its tip resting on the back (so it needs no support in resin).
- Ground (rocky base): moor stones, and a weathered standing stone behind on the left, leaning a little,
  its face worn with a ring-and-cup mark.

FDM: no V grooves in the tail fur (the locks between them print as fins), and the ring-and-cup mark is cut
wider and shallower.

Mythological creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import LockFur
from detailed.canine import _n, fur_pass, surface_details
from detailed.dire_wolf import foreleg_ops, hindleg_ops, lerp
from detailed.parts import bezier_tube_ops
from detailed.wolf import ear_ops, head_ops, paw_ops

META = {"name": "Cu-sith", "diam": 50.0, "size": "L", "height": 34.0, "color": (58, 84, 62)}
TAGS = {"category": "monster", "race": "cu-sith", "creature_type": "fey", "role": "fairy hound",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["giant hound", "shaggy coat", "coiled tail", "huge paws", "fangs", "claws", "fur", "standing stone"],
        "pose": "standing four-square, head raised, baying"}
HEAD_TOP = None
STONE = (-13.6, 13.0)  # standing stone: centre (x, y) on the base top


def build(seed=5309):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.14)
    g = H + 0.2
    SH = 2.15  # head scale relative to the wolf kit
    SL = 2.35  # forelegs
    SHL = 2.3  # hind legs
    SP = 2.45  # paws: as broad as a man's hand
    ops, det = [], []
    # ---- torso: deep chest, a tucked-up waist, the back level
    ops += [("add", Ellipsoid((0, -3.0, g + 19.6), (4.7, 7.4, 6.4), rot_matrix(-6, 0, 0)), 0.0),  # ribcage
            ("add", Ellipsoid((0, -6.4, g + 15.8), (3.4, 3.8, 4.4)), 1.8),  # deep brisket
            ("add", Ellipsoid((0, -9.2, g + 19.0), (3.0, 2.5, 3.1)), 1.4),  # point of the chest
            ("add", Ellipsoid((0, -5.0, g + 24.8), (3.4, 4.4, 2.6)), 1.6),  # withers
            ("add", Ellipsoid((0, 3.4, g + 20.0), (3.8, 4.0, 4.0), rot_matrix(12, 0, 0)), 1.8),  # last ribs
            ("add", Ellipsoid((0, 7.0, g + 20.6), (3.2, 4.4, 3.0), rot_matrix(-4, 0, 0)), 1.8),  # loin
            ("add", Ellipsoid((0, 11.0, g + 19.6), (3.7, 4.0, 3.7), rot_matrix(-12, 0, 0)), 1.8),  # croup
            ("sub", Ellipsoid((0, 6.0, g + 13.0), (6.5, 3.6, 3.6), rot_matrix(-14, 0, 0)), 1.4)]  # tuck-up
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 3.6, -5.2, g + 20.8), (2.2, 3.7, 5.0), rot_matrix(-18, 0, 0)), 1.4))  # shoulder blades
        ops.append(("add", Ellipsoid((sx * 2.9, 10.0, g + 16.4), (2.3, 4.4, 4.8), rot_matrix(26, 0, 0)), 1.8))  # thighs
    # ---- neck: raised, carrying the head up to bay
    neck0, neck1 = np.array([0, -7.6, g + 22.0]), np.array([0, -10.6, g + 28.0])
    ops.append(("add", Cone(neck0, neck1, 4.0, 3.2), 1.4))
    ops.append(("add", Ellipsoid((0, -8.6, g + 24.6), (4.7, 3.9, 5.2), rot_matrix(-35, 0, 0)), 1.6))  # ruff
    ops.append(("add", Ellipsoid((0, -10.6, g + 20.0), (3.4, 2.5, 3.5)), 1.6))  # chest bib
    # ---- legs, standing square (front: point of shoulder, elbow, carpus, pastern end; hind: hip, stifle, hock, pastern end)
    legs = {
        "rf": [(-3.6, -7.4, g + 18.0), (-3.8, -7.0, g + 12.2), (-3.9, -8.6, g + 4.4), (-4.0, -9.6, g + 1.7)],
        "lf": [(3.6, -7.4, g + 18.0), (3.8, -7.0, g + 12.2), (3.9, -8.4, g + 4.4), (4.0, -9.3, g + 1.7)],
        "lh": [(3.2, 11.2, g + 18.2), (3.6, 6.4, g + 11.8), (3.5, 13.4, g + 6.2), (3.4, 12.8, g + 1.5)],
        "rh": [(-3.2, 11.2, g + 18.2), (-3.6, 6.8, g + 11.6), (-3.5, 13.8, g + 6.0), (-3.4, 13.2, g + 1.5)],
    }
    for k in ("rf", "lf"):
        ops += foreleg_ops(legs[k], SL)
    for k in ("lh", "rh"):
        ops += hindleg_ops(legs[k], SHL)
    for key, side, front in (("rf", -1, True), ("lf", 1, True), ("lh", 1, False), ("rh", -1, False)):
        e = np.asarray(legs[key][3], float)
        c = (e[0], e[1] - 0.8, g - 0.12)
        b, d = paw_ops(c, (0, -1, 0), (0, 0, 1), s=SP, front=front, side=side, pads=False)
        ops += b
        det += d
    # ---- tail: up from the croup, arched forward and curled down onto the loin
    tail = [(0, 13.6, g + 21.0), (0, 16.4, g + 24.0), (0, 15.8, g + 28.0), (0.2, 12.2, g + 29.4),
            (0.5, 9.0, g + 27.4), (0.7, 9.6, g + 22.6)]
    ctrl = [(0, 15.6, g + 22.0), (0, 17.0, g + 26.4), (0.1, 14.4, g + 29.6), (0.35, 10.0, g + 29.6), (0.6, 8.0, g + 25.2)]
    rad = [2.0, 2.4, 2.4, 2.2, 1.8, 1.3]
    for i in range(5):
        ops += bezier_tube_ops(tail[i], ctrl[i], tail[i + 1], rad[i], rad[i + 1], n=7, k=0.6 if i else 1.0)
    # ---- head: raised to bay, the jaws open
    hc = np.array([0.0, -12.2, g + 30.4])
    hR = rot_matrix(-26.0, 0.0, -3.0)
    hb, hd, info = head_ops(hc, hR, s=SH, jaw_open=34.0)
    ops += hb
    det += hd
    f = field_from_ops(ops, h, pad=2.6)
    # ---- fur: shaggy all over, directional locks graded by region
    Jn = {k: [np.asarray(p, float) for p in legs[k]] for k in legs}
    LF = [(lerp(Jn[k][1], Jn[k][2], 0.5), Jn[k][3], 1.9) for k in ("rf", "lf")] + \
         [(lerp(Jn[k][1], Jn[k][2], 0.55), Jn[k][3], 1.8) for k in ("lh", "rh")]
    UF = [(Jn[k][0], lerp(Jn[k][1], Jn[k][2], 0.4), 2.4) for k in ("rf", "lf")] + \
         [(Jn[k][1], lerp(Jn[k][1], Jn[k][2], 0.45), 2.3) for k in ("lh", "rh")]
    T = [np.asarray(q, float) for q in tail]
    regions = [
        LockFur([(info["muzzle0"], info["muzzle1"], 1.9)], hR @ np.array([0, 1.0, 0.3]), 0.34, 0.55, 0.05, seed),  # muzzle: short
        LockFur([(hc, info["skull"], 3.0), (info["brow"], info["muzzle0"], 1.9)], hR @ np.array([0, 1.0, 0.2]), 0.42, 0.85, 0.1, seed + 1),
        LockFur([(neck0, neck1, 5.4)], (0, 0.6, -0.8), 0.85, 2.3, 0.4, seed + 2),  # shaggy ruff
        LockFur([((0, -11.0, g + 22.0), (0, -10.2, g + 16.8), 3.3)], (0, 0.25, -0.97), 0.8, 2.2, 0.36, seed + 3),  # chest bib
        LockFur([(hc + hR @ (np.array([sx * 1.25, 0.3, -0.9]) * SH), hc + hR @ (np.array([sx * 1.35, 1.3, -1.05]) * SH), 1.7)
                 for sx in (-1, 1)], hR @ _n((0, 1.0, -0.3)), 0.65, 1.7, 0.3, seed + 10),  # cheek tufts
        LockFur([(lerp(Jn[k][1], Jn[k][2], 0.05), lerp(Jn[k][1], Jn[k][2], 0.55), 1.5) for k in ("rf", "lf")] +
                [((sx * 2.9, 13.0, g + 17.0), (sx * 3.4, 10.2, g + 11.0), 1.9) for sx in (-1, 1)],
                (0, 0.25, -1.0), 0.72, 2.1, 0.32, seed + 11),  # feathering and breeches
        LockFur([((0, -5.0, g + 25.4), (0, 9.0, g + 23.6), 3.4)], (0, 0.6, -0.8), 0.78, 1.9, 0.3, seed + 9),  # shaggy saddle
        LockFur([((sx * 4.2, -3.0, g + 19.0), (sx * 3.6, 5.0, g + 19.0), 3.0) for sx in (-1, 1)], (0, 0.3, -0.95), 0.75, 1.9, 0.3, seed + 12),  # flanks hang down
        LockFur(UF, (0, 0.3, -1.0), 0.6, 1.4, 0.2, seed + 5),
        LockFur(LF, (0, 0.15, -1.0), 0.38, 0.65, 0.06, seed + 6),
        LockFur([((sx * 2.9, 10.0, g + 18.6), (sx * 3.5, 7.8, g + 12.2), 3.2) for sx in (-1, 1)], (0, 0.45, -0.9), 0.68, 1.6, 0.24, seed + 7),
        LockFur([(T[0], T[2], 3.0), (T[2], T[4], 3.0), (T[4], T[5], 2.4)], (0.0, -0.2, -0.95), 0.75, 1.9, 0.32, seed + 8),  # tail: locks hang down
    ]
    body_fur = LockFur([], (0, 0.9, -0.4), 0.72, 1.7, 0.24, seed + 9)
    quiet = [(info["muzzle1"], info["nose"], 1.4), (info["jaw0"], info["jaw1"], 1.6), (info["muzzle0"], info["muzzle1"], 0.9)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=1.3)
    for op, p, k in det:
        f.apply(p, op, k)
    surface_details(f, info)
    for op, p, k in ear_ops(hc, hR, SH):
        f.apply(p, op, k)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    top = f.surface_point(hc, (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- ground: the standing stone and moor stones
    crag = lambda n: (lambda X, Y, Z: 0.5 * n(X, Y, Z) - 0.22 * np.abs(n(X * 1.8, Y * 1.8, Z * 1.8)))  # noqa: E731
    sx_, sy_ = STONE
    sR = rot_matrix(4.0, -6.0, 28.0)  # leaning a little, turned to face the hound
    sc = np.array([sx_, sy_, H + 8.4])
    gops = [("add", Displace(Box(sc, (2.6, 1.7, 9.4), 1.0, sR), crag(Noise3(2.6, seed + 3)), 0.7), 0.0),
            ("add", Displace(Ellipsoid((sx_ + 0.5, sy_ + 0.3, H + 17.2), (2.2, 1.5, 1.6), sR), crag(Noise3(2.0, seed + 4)), 0.5), 0.9),  # rounded crown
            ("add", Displace(Ellipsoid((sx_, sy_, H - 0.2), (3.8, 3.0, 1.2)), crag(Noise3(1.6, seed + 5)), 0.5), 0.8)]  # packed earth at the foot
    for (x, y, ax, ay, az) in [(15.6, 10.0, 2.4, 1.9, 1.5), (-16.4, -5.0, 2.0, 1.7, 1.3), (12.0, -16.4, 1.7, 1.4, 1.1),
                               (17.4, -2.0, 1.3, 1.1, 0.9), (-8.6, -18.8, 1.5, 1.3, 1.0), (-9.0, 18.4, 1.3, 1.1, 0.9)]:
        gops.append(("add", Displace(Ellipsoid((x, y, H - 0.4), (ax, ay, az)), crag(Noise3(1.5, abs(int(x * 7 + y)) + 3)), 0.6), 0.3))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    # ring-and-cup mark on the face toward the hound: a cup and one ring round it
    fn = sR @ np.array([0, -1.0, 0])  # the face normal
    mc = sc + sR @ np.array([0.2, -1.7, 2.4])
    ground.sub(Sphere(mc - fn * 0.35, config.fdm_pick(0.75, 0.9)), k=0.15)
    ring_r, ring_w = config.fdm_pick(1.75, 1.95), config.fdm_pick(0.32, 0.5)
    pts = [mc + sR @ np.array([ring_r * math.cos(a), 0.0, ring_r * math.sin(a)]) for a in np.linspace(0, 2 * math.pi, 25)]
    for q0, q1 in zip(pts[:-1], pts[1:]):
        ground.sub(Cone(q0 - fn * 0.15, q1 - fn * 0.15, ring_w), k=0.08)
    ground.d = np.maximum(ground.d, (H - 0.7) - np.broadcast_to(ground.grid()[2], ground.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + ground.to_manifold() + m_body
    parts = out.decompose()
    if len(parts) > 1:  # drop any crumb that does not touch the figure or the base
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)

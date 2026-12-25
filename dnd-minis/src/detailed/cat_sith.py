"""Cat-sìth, Medium, 25 mm base: the fairy cat of Scottish folklore (and of the Irish, as the cat sídhe), a
black cat as large as a dog with one white spot on its breast, which walks the Highlands with its back arched
and its hair on end. It was said to steal the soul of a corpse before the gods could claim it, so the dead
were watched night and day (the Feill Fadalach) until burial; on Samhain a saucer of milk left by the door
earned its blessing. Here it stands stiff-legged on a hearthstone beside that saucer, back arched high, every
hair bristling, the tail raised straight up with a crook at the tip, head low and turned, hissing.

Body: the Panther's cat kit (`panther.py`): its short, broad feline head with the jaw dropped and the ears
laid back, on the Wolf's leg kit (`wolf.foreleg_ops`, `hindleg_ops`, `paw_ops`), with the legs drawn under a
torso bent into a high arch (the withers and croup dropped, the loin raised). Coat: directional lock fur
(`bugbear.LockFur` through `canine.fur_pass`) standing out from the spine over the arch, the hackles and the
puffed tail; shorter and close on the legs and face. The white spot is a raised patch of soft, downward fur
on the breast, so it can be picked out in paint.

Built here:
- The tail: thick and bristling, rising from the croup straight up, then hooked forward at the tip.
- Ground (flagstone): a stone saucer of milk with a rolled rim, a peat sod and two heather tufts.

FDM: shallower fur tiers and thicker heather stems.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import LockFur, _seg_ell
from detailed.canine import _n, fur_pass
from detailed.panther import head_ops
from detailed.parts import bezier_tube_ops
from detailed.wolf import foreleg_ops, hindleg_ops, lerp, paw_ops

META = {"name": "Cat-sith", "diam": 25.0, "size": "M", "height": 13.5, "color": (72, 72, 82)}
TAGS = {"category": "monster", "race": "cat-sith", "creature_type": "fey", "role": "fairy cat",
        "weapons": ["bite", "claws"], "gear": ["saucer of milk"], "armor": "none",
        "features": ["black cat", "white breast spot", "arched back", "bristling fur", "raised tail", "fangs",
                     "laid-back ears", "hearthstone"],
        "pose": "arched back, hair on end, hissing"}
HEAD_TOP = None
SAUCER = (5.6, -6.8)  # saucer of milk: centre (x, y) on the base top


def skeleton(g):
    S = {}
    S["head_c"] = np.array([0.6, -6.4, g + 8.0])
    S["head_R"] = rot_matrix(-4.0, 0.0, 24.0)  # head low and turned to its left, toward the viewer
    # stiff-legged: front: point of shoulder, elbow, carpus, paw; hind: hip, stifle, hock, paw
    S["rf"] = [(-1.6, -3.5, g + 9.0), (-1.85, -3.2, g + 5.9), (-1.85, -3.8, g + 2.0), (-1.85, -4.2, g + 0.85)]
    S["lf"] = [(1.6, -3.5, g + 9.0), (1.85, -3.2, g + 5.9), (1.85, -3.8, g + 2.0), (1.85, -4.2, g + 0.85)]
    S["lh"] = [(1.6, 4.0, g + 9.6), (1.95, 2.4, g + 6.4), (1.85, 5.0, g + 3.0), (1.85, 4.4, g + 0.85)]
    S["rh"] = [(-1.6, 4.0, g + 9.6), (-1.95, 2.4, g + 6.4), (-1.85, 5.0, g + 3.0), (-1.85, 4.4, g + 0.85)]
    # the arch of the spine: nape, withers, apex over the loin, croup, tail root
    S["spine"] = [np.array(p, float) for p in ((0.3, -5.0, g + 9.4), (0, -2.9, g + 11.0), (0, 0.4, g + 13.1),
                                                (0, 3.4, g + 11.9), (0, 5.0, g + 10.6))]
    S["tail"] = [(0, 5.0, g + 10.6), (0, 6.0, g + 12.8), (0, 6.3, g + 15.6), (0, 6.0, g + 17.8),
                 (0, 4.9, g + 18.6), (0, 4.1, g + 17.9)]
    return S


def build(seed=1847):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.085, 0.095))
    rh, rf = config.r_haft, config.r_feature
    g = H + 0.15
    S = skeleton(g)
    sp = S["spine"]
    ops, det = [], []
    # ---- torso bent into an arch: ribcage tipped up behind the withers, a raised loin, a dropped croup
    ops += [("add", Ellipsoid((0, -2.0, g + 9.2), (2.1, 2.8, 2.3), rot_matrix(16, 0, 0)), 0.0),  # ribcage, tipped up toward the loin
            ("add", Ellipsoid((0, -3.6, g + 8.0), (1.7, 1.5, 2.0)), 0.9),  # deep chest
            ("add", Ellipsoid((0, -4.4, g + 8.6), (1.3, 1.0, 1.4)), 0.6),  # point of the chest
            ("add", Ellipsoid((0, 0.6, g + 11.4), (1.75, 2.2, 1.6), rot_matrix(4, 0, 0)), 0.9),  # loin, at the top of the arch
            ("add", Ellipsoid((0, 3.0, g + 10.2), (1.9, 1.9, 1.9), rot_matrix(-38, 0, 0)), 0.9),  # rump, dropped
            ("sub", Ellipsoid((0, 0.8, g + 7.0), (3.2, 2.2, 1.4), rot_matrix(-6, 0, 0)), 0.9)]  # belly drawn up under the arch
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 1.35, -2.9, g + 9.8), (0.8, 1.4, 1.8), rot_matrix(-20, sx * 8, 0)), 0.9))  # shoulder blade
        ops.append(("add", Ellipsoid((sx * 1.6, -3.3, g + 7.6), (0.85, 1.2, 1.6), rot_matrix(10, 0, 0)), 0.6))  # triceps mass
        ops.append(("add", Ellipsoid((sx * 1.45, 3.6, g + 8.2), (1.1, 1.9, 2.4), rot_matrix(14, 0, 0)), 0.8))  # haunch
    # ---- neck: down and forward from the withers to the lowered head
    ops.append(("add", Cone(sp[1] + np.array([0, -0.4, -0.9]), (0.45, -5.6, g + 8.3), 1.65, 1.3), 0.8))
    ops.append(("add", Ellipsoid((0.25, -4.9, g + 8.7), (1.55, 1.5, 1.6)), 0.7))
    # the white spot: a soft patch raised on the breast, below the throat
    spot_c = np.array([0.15, -5.15, g + 7.2])
    ops.append(("add", Ellipsoid(spot_c, (0.95, 0.55, 1.15), rot_matrix(-15, 0, 0)), 0.35))
    # ---- legs: straight and stiff under the arch
    for key in ("rf", "lf"):
        J = S[key]
        ops += foreleg_ops(J)
        el, wr = np.asarray(J[1], float), np.asarray(J[2], float)
        fwd = _n(np.cross((1, 0, 0), _n(wr - el)))
        if fwd[1] > 0:
            fwd = -fwd
        ops.append(("add", _seg_ell(el, wr, 0.3, (0.95, 1.0, 1.45), off=fwd * 0.12, up=fwd), 0.4))  # cat forearm
    for key in ("lh", "rh"):
        ops += hindleg_ops(S[key])
        hp, st = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        ops.append(("add", _seg_ell(hp, st, 0.55, (1.05, 1.2, 1.7)), 0.6))  # thigh
    for key, side, front in (("rf", -1, True), ("lf", 1, True), ("lh", 1, False), ("rh", -1, False)):
        foot = np.array(S[key][-1], float)
        b, d = paw_ops((foot[0], foot[1] - 0.2, g - 0.1), (0, -1, 0), (0, 0, 1), s=1.05, front=front, side=side, pads=False)
        ops += b
        det += d
    # ---- tail: thick and puffed, straight up from the croup, the tip hooked forward
    T = [np.asarray(q, float) for q in S["tail"]]
    ctrl = [(0, 5.6, g + 11.6), (0, 6.3, g + 14.2), (0, 6.3, g + 16.8), (0, 5.6, g + 18.6), (0, 4.4, g + 18.5)]
    rad = [0.95, 1.05, 1.05, 0.95, 0.8, rh(0.55)]
    for i in range(5):
        ops += bezier_tube_ops(T[i], ctrl[i], T[i + 1], rad[i], rad[i + 1], n=6, k=0.45 if i else 0.7)
    # ---- head: low and turned, jaws open in a hiss, ears flat
    hc, hR = S["head_c"], S["head_R"]
    hb, hd, he, info = head_ops(hc, hR, s=1.05, jaw_open=38.0)
    ops += hb
    f = field_from_ops(ops, h, pad=1.6)
    # ---- coat: the hair on end over the arch, the hackles and the tail; close and short on legs and face
    Jn = {k: [np.asarray(p, float) for p in S[k]] for k in ("rf", "lf", "lh", "rh")}
    LF = [(lerp(Jn[k][1], Jn[k][2], 0.45), Jn[k][3], 0.95) for k in ("rf", "lf", "lh", "rh")]
    UF = [(Jn[k][0], lerp(Jn[k][1], Jn[k][2], 0.45), 1.2) for k in ("rf", "lf", "lh", "rh")]
    a = config.fdm_pick(1.0, 0.75)  # fur tier depth
    up_back = _n((0, 0.15, 1.0))
    regions = [
        LockFur([(info["muzzle"], info["nose"], 0.9)], hR @ np.array([0, 1.0, 0.3]), 0.18, 0.3, 0.025 * a, seed),  # muzzle: velvet
        LockFur([(hc, info["skull"], 1.5)], hR @ np.array([0, 1.0, 0.25]), 0.22, 0.4, 0.05 * a, seed + 1),  # head: short
        LockFur([(sp[0], sp[1], 2.0)], _n((0, 0.4, 0.9)), 0.4, 1.1, 0.24 * a, seed + 2),  # hackles raised along the nape
        LockFur([(sp[1], sp[2], 2.2), (sp[2], sp[3], 2.2), (sp[3], sp[4], 2.0)], up_back, 0.42, 1.2, 0.26 * a, seed + 3),  # bristling arch
        LockFur([((sx * 1.9, -2.0, g + 9.0), (sx * 1.9, 3.0, g + 9.6), 1.9) for sx in (-1, 1)],
                (0, 0.2, -0.98), 0.38, 0.95, 0.16 * a, seed + 4),  # flanks
        LockFur([(spot_c + np.array([0, 0, 0.7]), spot_c - np.array([0, 0, 0.8]), 1.1)], (0, 0.2, -1.0), 0.26, 0.55, 0.08 * a, seed + 5),  # white spot: soft, downward
        LockFur(UF, (0, 0.2, -1.0), 0.3, 0.7, 0.1 * a, seed + 6),  # upper legs
        LockFur(LF, (0, 0.1, -1.0), 0.2, 0.36, 0.03 * a, seed + 7),  # lower legs: close
        LockFur([((sx * 1.5, 4.8, g + 9.2), (sx * 1.7, 3.4, g + 6.2), 1.5) for sx in (-1, 1)], (0, 0.5, -0.85), 0.34, 0.85, 0.14 * a, seed + 8),  # breeches
        LockFur([(T[0], T[2], 1.9), (T[2], T[4], 1.9), (T[4], T[5], 1.4)], (0, 0.15, 0.99), 0.4, 1.0, 0.22 * a, seed + 9),  # tail: bottle-brush
    ]
    body_fur = LockFur([], (0, 0.9, 0.2), 0.36, 0.9, 0.14 * a, seed + 10)
    quiet = [(info["muzzle"], info["nose"], 0.55)] + [(e, e, 0.45) for e in info["eyes"]]
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.8)
    for op, p, k in det + hd + he:
        f.apply(p, op, k)
    # keep everything above the ground plane
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(sp[2] - np.array([0, 0, 1.0]), (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- hearthstone: a saucer of milk, a peat sod, heather
    gops = []
    sx_, sy_ = SAUCER
    sc = np.array([sx_, sy_, H])
    gops.append(("add", Ellipsoid(sc + (0, 0, 0.35), (2.3, 2.3, 0.55)), 0.0))  # saucer body
    gops.append(("add", Ellipsoid(sc + (0, 0, 0.1), (1.4, 1.4, 0.4)), 0.3))  # foot
    rim = [sc + np.array([2.15 * math.cos(t), 2.15 * math.sin(t), 0.78]) for t in np.linspace(0, 2 * math.pi, 29)]
    for q0, q1 in zip(rim[:-1], rim[1:]):  # rolled rim
        gops.append(("add", Cone(q0, q1, rh(0.32)), 0.08))
    gops.append(("sub", Ellipsoid(sc + (0, 0, 1.25), (1.9, 1.9, 0.6)), 0.12))  # the bowl
    gops.append(("add", Ellipsoid(sc + (0, 0, 0.5), (1.85, 1.85, 0.25)), 0.1))  # milk, filling it short of the rim
    # peat sod behind on the right, cut square-ish and weathered
    gops.append(("add", Ellipsoid((-6.4, 6.4, H + 0.5), (2.2, 1.4, 1.0), rot_matrix(0, 4, 34)), 0.2))
    gops.append(("add", Ellipsoid((-7.6, 4.6, H + 0.3), (1.2, 1.0, 0.7), rot_matrix(0, 0, 60)), 0.3))
    rng = np.random.default_rng(seed)
    for cx, cy in ((-7.4, -4.6), (7.8, 3.6)):  # heather tufts: wiry stems, beaded with flower buds
        for _ in range(9):
            ang, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.7)
            p0 = np.array([cx + r * math.cos(ang), cy + r * math.sin(ang), H - 0.2])
            lean = rng.uniform(15, 40)
            ln = rng.uniform(1.4, 2.1)
            d = np.array([math.cos(ang) * math.sin(math.radians(lean)), math.sin(ang) * math.sin(math.radians(lean)),
                          math.cos(math.radians(lean))])
            mid = p0 + np.array([0, 0, ln * 0.5]) + d * ln * 0.2
            gops += bezier_tube_ops(p0, mid, p0 + d * ln, rf(config.fdm_pick(0.26, 0.4)), rf(config.fdm_pick(0.2, 0.34)), n=4, k=0.05)
            gops.append(("add", Sphere(p0 + d * ln, rf(config.fdm_pick(0.26, 0.4))), 0.06))
    for (x, y, r) in [(9.2, -2.0, 0.6), (-2.6, -10.0, 0.55), (3.0, 9.8, 0.5)]:  # hearth grit
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    out = base + gf.to_manifold() + m_body
    parts = out.decompose()
    if len(parts) > 1:  # drop any crumb that does not touch the figure or the base
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the arched back above the base top (the raised tail excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cat_sith.py",
#  "items": [
#   {"id": "detail:cat_sith", "name": "Cat-sith", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 13.5, "preview": "dnd-minis/previews/detail/cat_sith.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "hills"],
#     "features": ["arched back", "black cat", "bristling fur", "fangs", "hearthstone", "laid-back ears", "raised tail", "white breast spot"],
#     "gear": ["saucer of milk"],
#     "origin": ["irish", "scottish"],
#     "pose": ["arched back, hair on end, hissing"],
#     "race": ["cat-sith"],
#     "role": ["fairy cat"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

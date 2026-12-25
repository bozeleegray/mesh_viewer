"""Saber-Toothed Tiger, Large, 50 mm base: a heavy-shouldered ice-age cat planted over the bones of its
last kill on a frozen rocky ledge, head thrown up and jaws gaped wide in a roar to bare its two long,
blade-like upper canines.

Built like the Lion (`lion.py`): modelled at Medium scale on the Panther/Lion body (wolf leg kit,
big-cat forearms and paws, coiled hind legs) and scaled up 1.9x onto a 50 mm base, with every
feature-size clamp divided by the scale while it is built (`lion._true_scale`). It reuses the lion's
snarling cat head (`lion.head_ops`) with the jaw dropped far wider, and adds:

- sabers: two long, laterally flattened, gently back-curved upper canines (two `FlatCone` blades each,
  wide fore-and-aft, thin side-to-side) reaching well below the chin, with a low flange on the lower
  jaw in front of them;
- a powerful, sloping build: thick forearms, shoulders set higher than the hips under one withers
  hump, a short neck, a cheek ruff, haunches tied into a broad rump, and a short bobbed tail;
- a sleek coat: low noise only (no combed ripple, which printed as contour lines), with faint,
  soft-edged, noise-warped bands over the back and flanks (resin only);
- base (rocky): a fractured boulder, the skull and scattered ribs and a long bone of a horned grazer,
  snow drifts banked against the rock, pebbles.

Engraved HP 52 (SRD 5.1 Saber-Toothed Tiger).

Conventions: millimetres, Z up, the tiger faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.bugbear import _seg_ell
from detailed.canine import FlatCone, _n, _tip
from detailed.lion import SCALE, _true_scale, catmull, head_ops
from detailed.parts import bezier_tube_ops
from detailed.wolf import foreleg_ops, hindleg_ops, paw_ops

META = {"name": "Saber-Toothed Tiger", "diam": 50.0, "size": "L", "height": 26.0, "color": (190, 150, 96)}
TAGS = {"category": "monster", "race": "saber-toothed tiger", "creature_type": "beast", "role": "predator",
        "weapons": ["bite", "claws"], "gear": ["bones"], "armor": "none",
        "features": ["sabers", "roar", "stripes", "bobbed tail", "cheek ruff"],
        "pose": "standing over a kill, head up, roaring"}
TAIL = [(0.0, 6.9, 9.0), (0.06, 7.55, 8.65), (0.13, 7.95, 8.15), (0.18, 8.1, 7.8)]  # a short bob
TOP = None


def _ss(x):
    return x * x * (3.0 - 2.0 * x)


def skeleton(g):
    S = {}
    S["head_c"] = np.array([0.25, -7.0, g + 11.5])
    S["head_R"] = rot_matrix(-28.0, 0.0, 8.0)  # muzzle thrown up for the roar, turned a little to its left
    # front: point of shoulder, elbow, carpus, paw; hind: hip, stifle, hock, paw
    S["rf"] = [(-1.8, -3.9, g + 8.3), (-2.1, -2.6, g + 5.0), (-2.0, -4.6, g + 1.9), (-2.0, -5.1, g + 0.85)]
    S["lf"] = [(1.8, -3.9, g + 8.3), (2.1, -2.3, g + 5.0), (2.0, -3.7, g + 1.9), (2.0, -4.2, g + 0.85)]
    S["lh"] = [(1.6, 5.3, g + 8.0), (1.95, 2.7, g + 4.8), (1.85, 6.9, g + 2.6), (1.85, 6.3, g + 0.85)]
    S["rh"] = [(-1.6, 5.3, g + 8.0), (-1.95, 3.1, g + 4.6), (-1.85, 7.5, g + 2.5), (-1.85, 7.0, g + 0.85)]
    return S


def saber_ops(c, R, s=1.0, jaw_open=58.0):
    """The two sabers and the lower-jaw flanges, in the same head frame as `lion.head_ops`."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))  # noqa: E731
    rf = config.r_feature
    piv = np.array([0, -0.2, -0.75])
    Rj0 = rot_matrix(jaw_open, 0, 0)
    J = lambda q: C + s * (R @ (piv + Rj0 @ (np.asarray(q, float) - piv)))  # noqa: E731
    fwd = R @ np.array([0, -1.0, 0])  # blade width runs fore-and-aft
    t = config.fdm_pick(0.34, 0.5) * s
    ops = []
    for sx in (-1, 1):
        root = P((sx * 0.46, -2.12, -0.55))
        mid = P((sx * 0.44, -2.02, -1.75))
        tip = P((sx * 0.38, -1.72, -2.95))
        ops.append(("add", FlatCone(root, mid, 0.3 * s, 0.24 * s, t, side=fwd, rr=0.12 * t), 0.06 * s))
        ops.append(("add", FlatCone(mid, tip, 0.24 * s, _tip(0.07 * s), t * 0.85, side=fwd, rr=0.1 * t), 0.06 * s))
        ops.append(("add", Ellipsoid(P((sx * 0.46, -2.1, -0.55)), np.array([0.26, 0.36, 0.3]) * s, R), 0.08 * s))  # root bulge in the lip
        # bony flange on the lower jaw where the saber tips would rest when closed
        ops.append(("add", Ellipsoid(J((sx * 0.42, -1.85, -1.25)), np.array([0.2, 0.42, 0.34]) * s, R @ Rj0), 0.1 * s))
        # stubby lower canine, much shorter than the saber
        ops.append(("add", Cone(J((sx * 0.34, -1.95, -0.92)), J((sx * 0.33, -2.0, -0.55)), rf(0.16 * s), _tip(0.06 * s)), 0.04 * s))
    return ops


# ------------------------------------------------------------------ build
def build(seed=52):
    with _true_scale():
        return _build(seed)


def _build(seed):
    global TOP
    D = 25.0
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.08, 0.09))
    rh, rf = config.r_haft, config.r_feature
    g = H + 0.15
    S = skeleton(g)
    ops, det = [], []
    # ---- torso: massive chest and shoulders sloping back to lighter hips
    ops += [("add", Ellipsoid((0, -1.0, g + 8.6), (2.45, 3.6, 2.55), rot_matrix(-6, 0, 0)), 0.0),  # ribcage
            ("add", Ellipsoid((0, -3.6, g + 8.0), (2.15, 1.8, 2.4)), 0.9),  # deep chest
            ("add", Ellipsoid((0, -4.6, g + 8.6), (1.55, 1.15, 1.6)), 0.6),  # point of the chest
            ("add", Ellipsoid((0, 2.5, g + 8.6), (1.8, 2.6, 1.7)), 0.9),  # loin
            ("add", Ellipsoid((0, 5.4, g + 8.5), (2.2, 1.9, 1.8), rot_matrix(-10, 0, 0)), 0.9),  # rump, set low
            ("add", Ellipsoid((0, -2.9, g + 10.5), (1.6, 1.5, 0.75), rot_matrix(-18, 0, 0)), 0.9)]  # withers: one hump over both blades
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 1.5, -3.0, g + 9.8), (0.9, 1.6, 1.9), rot_matrix(-30, sx * 10, 0)), 1.0))  # shoulder blade
        ops.append(("add", Ellipsoid((sx * 1.95, -3.4, g + 7.4), (1.05, 1.45, 1.9), rot_matrix(20, 0, 0)), 0.6))  # triceps mass
        ops.append(("add", Ellipsoid((sx * 1.35, 5.1, g + 7.3), (1.0, 2.3, 2.1), rot_matrix(22, 0, 0)), 1.1))  # haunch, tied into the rump
    ops.append(("add", Ellipsoid((0, 6.2, g + 7.4), (1.45, 1.1, 1.7)), 0.9))  # fills the cleft between the haunches
    # ---- neck: short and thick, raised to carry the head up
    ops.append(("add", Cone((0, -3.8, g + 9.6), (0.2, -6.0, g + 11.1), 2.0, 1.55), 0.8))
    ops.append(("add", Ellipsoid((0.1, -5.0, g + 10.2), (1.8, 1.7, 1.9)), 0.7))
    ops.append(("add", Ellipsoid((0.1, -5.6, g + 9.2), (1.4, 1.3, 1.4)), 0.6))  # throat
    # ---- legs
    for key in ("rf", "lf"):
        J = S[key]
        ops += foreleg_ops(J)
        sh, el, wr = (np.asarray(p, float) for p in J[:3])
        fwd = _n(np.cross((1, 0, 0), _n(wr - el)))
        if fwd[1] > 0:
            fwd = -fwd
        ops.append(("add", _seg_ell(el, wr, 0.3, (1.15, 1.2, 1.6), off=fwd * 0.15, up=fwd), 0.4))  # bear-thick forearm
        ops.append(("add", Cone(el, wr, 1.05, 0.8), 0.35))  # heavy wrist
    for key in ("lh", "rh"):
        ops += hindleg_ops(S[key])
        hp, st = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        ops.append(("add", _seg_ell(hp, st, 0.5, (1.0, 1.2, 1.6)), 0.8))  # thigh
    paws = [("rf", True, -1, 1.3), ("lf", True, 1, 1.3), ("lh", False, 1, 1.1), ("rh", False, -1, 1.1)]
    for key, front, side, sc in paws:
        foot = np.array(S[key][-1], float)
        c = np.array([foot[0], foot[1] - 0.2, g - 0.1])
        b, d = paw_ops(c, (0, -1, 0), (0, 0, 1), s=sc, front=front, side=side, pads=False)
        ops += b
        det += d
    # ---- short bobbed tail
    tpts, tu = catmull([(x, y, g + z) for x, y, z in TAIL], n=40)
    tr = lambda q: 0.62 - 0.22 * q  # noqa: E731
    for i in range(len(tpts) - 1):
        ops.append(("add", Cone(tpts[i], tpts[i + 1], rh(tr(tu[i])), rh(tr(tu[i + 1]))), 0.15 if i else 0.6))
    ops.append(("add", Sphere(tpts[-1], rh(0.42)), 0.2))
    # ---- head with the jaw dropped wide, cheek ruff, sabers
    hc, hR = S["head_c"], S["head_R"]
    jaw = 58.0
    hb, hd, he, info = head_ops(hc, hR, jaw_open=jaw)
    ops += hb
    P = lambda q: hc + hR @ np.asarray(q, float)  # noqa: E731
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(P((sx * 1.35, 0.5, -0.75)), (0.75, 1.1, 0.95), hR), 0.5))  # cheek ruff
    ops.append(("add", Ellipsoid(P((0, 1.3, -0.6)), (1.6, 1.4, 1.4), hR), 0.7))  # nape into the neck
    det += saber_ops(hc, hR, jaw_open=jaw)
    f = field_from_ops(ops, h, pad=1.4)
    # ---- coat: short sleek ripple everywhere, faint warped stripes over the back and flanks (resin)
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Z))
    n1, n3 = Noise3(1.6, seed), Noise3(0.7, seed + 2)
    disp = config.fdm_pick(0.035, 0.05) * n1(Xb, Yb, Zb)
    if not config.FDM:
        # stripes: bands across the body (phase along Y), bent down the flanks and broken up by noise
        ph = 2.3 * Yb + 0.35 * np.abs(Xb) * np.sign(Zb - (g + 9.0)) + 1.6 * n3(Xb, Yb, Zb)
        on_body = np.clip((Zb - (g + 5.2)) / 1.2, 0, 1) * np.clip((Yb + 4.6) / 0.8, 0, 1) * np.clip((7.0 - Yb) / 0.8, 0, 1)
        stripe = _ss(np.clip((np.sin(ph) - 0.6) / 0.4, 0, 1))  # soft-edged, so no step lines
        disp = disp + 0.03 * stripe * on_body
    f.d[band] = (f.d[band] + disp).astype(np.float32)
    for op, p, k in det + hd + he:
        f.apply(p, op, k)
    # keep everything above the ground plane
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(P((0, 0.3, 0.2)), tuple(hR @ np.array([0, 0.15, 1.0])), t_max=4.0)
    TOP = float((top[2] - H) * SCALE) if top is not None else None
    m_body = f.to_manifold()
    parts = m_body.decompose()
    if len(parts) > 1:
        m_body = max(parts, key=lambda q: q.volume())
    # ---- frozen ledge: fractured boulder, the kill's bones, snow drifts, pebbles
    T = H + 0.1
    bcen = np.array([6.8, 6.6, H + 0.4])
    gops = [("add", Ellipsoid(bcen, (3.0, 2.4, 2.0), rot_matrix(0, -8, -30)), 0.0),
            ("add", Ellipsoid((8.4, 3.8, H + 0.2), (1.5, 1.3, 1.1), rot_matrix(0, 10, -60)), 0.3)]
    for nrm, dist in (((-0.15, 0.1, 1.0), 1.5), ((-0.85, -0.2, 0.55), 1.85), ((0.7, 0.45, 0.6), 1.95),
                      ((-0.2, 0.9, 0.5), 1.7), ((-0.45, -0.85, 0.35), 1.8), ((0.85, -0.3, 0.4), 2.0)):
        nv = _n(np.array(nrm, float))
        u_, v_, w_ = frame(nv)
        gops.append(("sub", Box(bcen + nv * (dist + 4.0), (6.0, 6.0, 4.0), 0.0, np.stack([u_, v_, w_], 1)), 0.12))
    gops.append(("sub", Cone((9.2, 5.4, H + 2.3), (6.2, 7.8, H + 2.2), 0.12), 0.04))  # crack
    # snow drifts banked against the boulder's windward side and in hollows of the ledge
    sn = Noise3(0.9, seed + 11)
    for (x, y, rx, ry, rz, a) in ((4.6, 8.4, 2.6, 1.3, 0.75, 20), (9.3, 7.8, 1.6, 1.1, 0.6, -40),
                                  (-8.6, 4.0, 2.2, 1.4, 0.55, 70), (-3.0, 9.6, 1.6, 1.0, 0.45, 10)):
        gops.append(("add", Ellipsoid((x, y, H - 0.1), (rx, ry, rz), rot_matrix(0, 0, a)), 0.5))
    # the kill: a horned grazer's skull under the tiger's chest, a long bone and a few ribs
    sc = np.array([-1.2, -9.4, T + 0.55])
    SR = rot_matrix(0, 0, 35)
    Q = lambda q: sc + SR @ np.asarray(q, float)  # noqa: E731
    gops += [("add", Ellipsoid(Q((0, 0.6, 0.15)), (1.05, 1.2, 0.85), SR), 0.0),  # braincase
             ("add", Ellipsoid(Q((0, -1.0, -0.1)), (0.6, 1.4, 0.5), SR), 0.4),  # long face
             ("add", Ellipsoid(Q((0, -2.25, -0.2)), (0.45, 0.45, 0.35), SR), 0.3)]  # muzzle tip
    for sx in (-1, 1):
        gops.append(("sub", Sphere(Q((sx * 0.72, -0.05, 0.25)), 0.38), 0.1))  # orbits
        gops += bezier_tube_ops(Q((sx * 0.6, 1.0, 0.75)), Q((sx * 1.9, 1.5, 1.2)), Q((sx * 2.2, 0.5, 1.8)),
                                rh(0.34), rh(0.16), n=6, k=0.12)  # curved horn cores
    gops.append(("sub", Ellipsoid(Q((0, -2.6, -0.15)), (0.22, 0.3, 0.15), SR), 0.05))  # nasal opening
    lb = np.array([-7.0, -3.2, T + 0.45])
    la = _n(np.array([0.6, -1.0, 0.0]))
    gops.append(("add", Cone(lb - la * 2.4, lb + la * 2.4, rh(0.4), rh(0.36)), 0.1))
    for e in (-1, 1):
        for o in (-1, 1):
            gops.append(("add", Sphere(lb + la * e * 2.5 + np.array([-la[1], la[0], 0]) * o * 0.32, rh(0.46)), 0.15))
    for k in range(4):  # ribs: arcs lying on their sides
        x0 = 3.2 + 1.0 * k
        p0 = np.array([x0, -7.6 + 0.3 * k, H + 0.12])  # sunk a little into the ledge so they join it
        gops += bezier_tube_ops(p0, p0 + np.array([1.2, -1.6, 0.1]), p0 + np.array([0.6, -3.4, 0.0]),
                                rh(0.28), rh(0.2), n=6, k=0.08)
    for (x, y, r) in [(-9.6, -1.0, 0.65), (2.2, -11.2, 0.55), (-5.2, 10.0, 0.6), (10.6, -2.4, 0.5)]:
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gX, gY, gZ = gf.grid()
    snow = (np.abs(gf.d) < 0.3) & (np.broadcast_to(gZ, gf.d.shape) < H + 1.0)
    gf.d[snow] += (0.04 * sn(*(np.broadcast_to(A, gf.d.shape)[snow] for A in (gX, gY, gZ)))).astype(np.float32)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gZ, gf.d.shape)).astype(np.float32)
    gf.d = np.maximum(gf.d, np.sqrt(np.broadcast_to(gX, gf.d.shape) ** 2 + np.broadcast_to(gY, gf.d.shape) ** 2)
                      - (R_top - 0.2)).astype(np.float32)
    fig = (gf.to_manifold() + m_body).scale((SCALE, SCALE, SCALE))
    R50, H50, _ = base_dims(META["diam"])
    fig = fig.translate((0.0, 0.0, H50 - SCALE * H))
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + fig


def measure_height(m):
    """Top of the head above the base top."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/saber_toothed_tiger.py",
#  "items": [
#   {"id": "detail:saber_toothed_tiger", "name": "Saber-Toothed Tiger", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/saber_toothed_tiger.jpg", "hp": 52, "armor_class": 12, "challenge": 2.0, "stat_block": "Saber-Toothed Tiger (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "mountain"],
#     "features": ["bobbed tail", "cheek ruff", "roar", "sabers", "stripes"],
#     "gear": ["bones"],
#     "pose": ["standing over a kill, head up, roaring"],
#     "race": ["saber-toothed tiger"],
#     "role": ["predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

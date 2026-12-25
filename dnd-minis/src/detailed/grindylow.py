"""Grindylow, Small, 25 mm base: the water demon of English folklore, from Yorkshire and Lancashire, a
bogeyman that lurks in ponds, meres and marsh pools and seizes children who come too close to the edge,
dragging them under with its long arms. Like Jenny Greenteeth and Peg Powler it was a nursery bogey, told of
to keep children away from deep water. It is shown risen to the waist out of a weedy pond, one long arm
stretched out over the water toward the viewer with its clawed fingers trailing in the surface, the other
clawing at the water by a stone on the bank, its wide mouth open on rows of needle teeth.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`), gaunt, hunched and long-armed; the legs
are under the water and are not built.
- Head: big and round-skulled, bulging round eyes under a heavy brow, a flat slit-nosed snout, a wide gaping
  mouth with needle teeth in both jaws, finned ears swept back, and long lank hair like pondweed hanging
  down the back and over the shoulders into the water.
- Body: a starved ribcage (rib grooves, a spine ridge of knobs), clammy skin noise, a dorsal fin-crest of
  spines down the nape, and pondweed draped over one shoulder.
- Hands: the ghoul's long knuckled hands with hooked talons (`ghoul._hand`): the right reaching forward,
  palm down, fingers dipping into the water; the left clawing down at the edge of the bank.

Base (rocky): a pond: the water surface with ripples spreading from its waist and from its trailing
fingers, a stony bank behind it with reeds and a bulrush, lily pads with a flower, and a child's wooden toy
boat with a sail drifting just out of reach, the lure.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, solve_pose, torso_ops
from detailed.magma_mephit import crust_fn
from detailed.membrane import Slab
from detailed.undead import Tube

META = {"name": "Grindylow", "diam": 25.0, "size": "S", "height": 13.0, "color": (92, 116, 98)}
TAGS = {"category": "monster", "race": "grindylow", "creature_type": "fey", "role": "ambusher",
        "weapons": ["claws", "bite"], "gear": ["toy boat"], "armor": "none",
        "features": ["long arms", "needle teeth", "bulging eyes", "weed hair", "fin ears", "gaunt"],
        "pose": "rising from a pond, reaching"}
HEAD_TOP = None

BANK = np.array([5.6, 2.6])  # the bank stone his left hand grips (x, y)
BOAT = np.array([4.6, -6.4])  # the toy boat
REACH = np.array([-2.4, -6.6])  # under the reaching right hand


def build(seed=1731):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.076)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    W = H + 1.3  # water surface
    S = 0.66
    Z = lambda z: W + z  # noqa: E731
    pose = {"scale": S, "pelvis": (0.2, 1.4, Z(-0.3)), "pelvis_rot": (14, 0, -6), "chest_rot": (26, 0, -6),
            "head_rot": (-38, 0, 10), "span_mul": 0.95, "head_scale": 1.38, "arm_mul": 1.4, "torso_mul": 0.95,
            "ankle": {-1: (-1.6, 1.6, H), 1: (1.6, 1.6, H)},
            "hand": {-1: (REACH[0], REACH[1], Z(1.6)), 1: (BANK[0] - 0.9, BANK[1] - 0.2, Z(2.9))},
            "elbow_pole": {-1: (-1.0, 0.2, 0.6), 1: (1.0, 0.4, 0.4)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc = J["Rc"]
    ops = torso_ops(J, belly=-0.3, chest_mul=0.9)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.7, bare_forearm=True)
    hops = OpList()
    # right hand reaching out, palm down, fingers curling down into the water
    _hand(hops, J[("wrist", -1)], _n(J[("hand", -1)] - J[("elbow", -1)] + np.array([0, 0, -0.5])),
          np.array([0.0, 0.0, -1.0]), s=1.2, spread=16.0, curl=30.0, talon=1.0)
    # left hand hooked over the bank stone
    _hand(hops, J[("wrist", 1)], _n(J[("hand", 1)] - J[("elbow", 1)] + np.array([0.8, 0.6, -0.9])),
          np.array([0.0, 0.0, -1.0]), s=1.1, spread=14.0, curl=40.0, talon=0.9)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(17.0)), h)
    f.apply_ops(ops)
    for op, q, k in hops.ops:
        f.apply(q, op, k)
    for sx in (-1, 1):  # skinny forearm tendons, kept printable
        if config.FDM:
            f.add(Cone(J[("sh", sx)], J[("elbow", sx)], 0.68, 0.62), k=0.2)
        f.add(Cone(J[("elbow", sx)], J[("wrist", sx)], config.fdm_pick(0.5, 0.62), config.fdm_pick(0.42, 0.56)), k=0.2)
    # ---- gaunt ribcage, spine knobs, fin-crest
    chest, neck = J["chest"], J["neck"]
    up_c, fwd_c, sd_c = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0]), Rc @ np.array([1.0, 0, 0])
    if not config.FDM:
        for i in range(4):
            for sx in (-1, 1):
                pts = []
                for a in np.linspace(0.15, 1.15, 6):
                    q = chest + up_c * (0.6 - 0.9 * i) * s + (sd_c * sx * math.sin(a) * 3.0 - fwd_c * (math.cos(a) * 2.2 - 0.05)) * s
                    tp = f.surface_point(q + (q - chest) * 0.6, _n(chest - q), t_max=4.0)
                    if tp is not None:
                        pts.append(tp)
                if len(pts) >= 3:
                    f.sub(Tube(pts, [0.12] * len(pts)), k=0.08)  # rib grooves between the ribs
    back = -fwd_c
    for i in range(6):  # spine knobs down the hunched back
        q = neck + (chest - neck) * (0.25 + 0.3 * i) - up_c * 0.3 * i * s
        tp = f.surface_point(q + back * 4.0, -back, t_max=6.0)
        if tp is not None:
            f.add(Sphere(tp, config.fdm_pick(0.36, 0.5)), k=0.12)
    for i in range(5):  # fin-crest of spines down the nape, joined by a web
        q = neck + (chest - neck) * (0.05 + 0.18 * i) - up_c * 0.15 * i * s
        tp = f.surface_point(q + back * 4.0, -back, t_max=6.0)
        if tp is not None:
            ln = 1.5 - 0.2 * i
            f.add(Cone(tp - back * 0.2, tp + _n(back + up_c * 0.6) * ln, config.fdm_pick(0.32, 0.5), config.fdm_pick(rf(0.12), 0.45)), k=0.08)
    # ---- head
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    up_h, fwd_h, sd_h = Rh @ np.array([0, 0, 1.0]), Rh @ np.array([0, -1.0, 0]), Rh @ np.array([1.0, 0, 0])
    f.add(Cone(neck - up_c * 0.6 * s, P((0, 0.4, -1.2)), 1.0 * s, 1.15 * s), k=0.4)  # scrawny neck
    f.add(E((0, 0.3, 0.3), (2.1, 2.2, 1.95)), k=0.4)  # round skull
    f.add(E((0, -1.0, -0.9), (2.0, 1.7, 1.1)), k=0.5)  # wide upper jaw / snout
    f.add(E((0, -0.7, -2.0), (1.85, 1.6, 0.6)), k=0.45)  # lower jaw, dropped open
    f.add(E((0, -1.9, 0.35), (1.6, 0.45, 0.35)), k=0.3)  # heavy brow
    # gaping mouth: a wide wedge carved between the jaws, then needle teeth top and bottom
    f.sub(E((0, -1.75, -1.55), (1.5, 1.2, 0.42)), k=0.12)
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 1.45, -1.25, -1.5)), 0.32 * hs), k=0.1)  # corners of the mouth
    nt = config.fdm_pick(9, 5)
    for j in range(nt):
        a = (j / (nt - 1) - 0.5) * 2.2
        top = P((math.sin(a) * 1.45, -1.05 - math.cos(a) * 1.15, -1.18))
        bot = P((math.sin(a) * 1.35, -0.95 - math.cos(a) * 1.05, -1.92))
        ln = (0.62 - 0.12 * abs(a)) * hs
        f.add(Cone(top + up_h * 0.15, top - up_h * ln, config.fdm_pick(0.26, 0.5), config.fdm_pick(rf(0.08), 0.44)), k=0.03)
        if j % 2 == 0 or config.FDM:
            f.add(Cone(bot - up_h * 0.15, bot + up_h * ln * 0.85, config.fdm_pick(0.24, 0.5), config.fdm_pick(rf(0.08), 0.44)), k=0.03)
    # flat slit-nosed snout
    for sx in (-1, 1):
        f.sub(Ellipsoid(P((sx * 0.35, -2.25, -0.55)), np.array([0.1, 0.3, 0.16]) * hs, Rh @ rot_matrix(0, 0, sx * 25)), k=0.05)
    # bulging round eyes in lid rims
    for sx in (-1, 1):
        ec = P((sx * 0.95, -1.75, 0.0))
        f.add(Sphere(ec, 0.6 * hs), k=0.15)
        f.add(Torus(ec + fwd_h * 0.12 * hs, _n(fwd_h + sd_h * sx * 0.35), 0.55 * hs, rf(0.15)), k=0.06)
        f.sub(Sphere(ec + _n(fwd_h + sd_h * sx * 0.3) * 0.62 * hs, 0.16 * hs), k=0.04)  # pupil pit
    # finned ears, swept back: three spines joined by a web
    for sx in (-1, 1):
        e0 = P((sx * 1.9, 0.3, -0.2))
        tips = [P((sx * 2.6, 2.0, 0.9)), P((sx * 2.9, 1.7, -0.1)), P((sx * 2.6, 1.3, -1.1))]
        for tp in tips:
            f.add(Cone(e0, tp, config.fdm_pick(0.3, 0.5), config.fdm_pick(rf(0.12), 0.42)), k=0.06)
        f.add(Slab(e0, tips[0], tips[1], config.fdm_pick(0.66, 0.8)), k=0.05)
        f.add(Slab(e0, tips[1], tips[2], config.fdm_pick(0.66, 0.8)), k=0.05)
    # warts and lumps on the skull
    for j in range(7):
        a = rng.uniform(0, 2 * math.pi)
        q = P((math.cos(a) * 1.6, 0.4 + math.sin(a) * 1.6, 1.2 + rng.uniform(-0.3, 0.4)))
        f.add(Sphere(q, config.fdm_pick(0.22, 0.4)), k=0.06)
    # long lank weed-hair from the crown, down the back and shoulders into the water
    nh = config.fdm_pick(22, 10)
    for j in range(nh):
        a = math.pi * (-0.15 + 1.3 * j / (nh - 1))
        root = P((math.cos(a) * 1.7, 0.6 + math.sin(a) * 1.5, 1.5))
        out = _n(root - C)
        drop = rng.uniform(4.0, 7.0)
        mid = root + out * 1.0 + back * 0.6 - np.array([0, 0, drop * 0.4])
        end = mid + out * 0.6 + back * 0.4 - np.array([0, 0, drop * 0.6])
        end[2] = max(end[2], W - 0.3)
        f.add(Tube([root, mid, end], [config.fdm_pick(0.34, 0.62), config.fdm_pick(0.32, 0.6), config.fdm_pick(rf(0.2), 0.56)]), k=0.1)
    # pondweed draped over the right shoulder, with little leaves
    shR = J[("sh", -1)]
    wpts = [shR + back * 1.2 + up_c * 0.8, shR + up_c * 1.2, shR - fwd_c * 1.2 + up_c * 0.3, shR - fwd_c * 1.6 - np.array([0, 0, 2.5])]
    f.add(Tube(wpts, [config.fdm_pick(0.34, 0.5)] * 4), k=0.12)
    for j in range(5):
        t = 0.15 + 0.17 * j
        i0 = min(int(t * 3), 2)
        q = wpts[i0] + (wpts[i0 + 1] - wpts[i0]) * (t * 3 - i0)
        d = _n(rng.normal(size=3))
        f.add(Ellipsoid(q + d * 0.4, (0.6, config.fdm_pick(0.36, 0.5), config.fdm_pick(0.34, 0.5))), k=0.06)
    # clammy skin
    skin = Noise3(0.9, seed)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.3
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.04 * skin(Xb, Yb, Zb)).astype(np.float32)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(max(P((0, 0.3, 2.25))[2], max(P((sx * 2.6, 2.0, 0.9))[2] for sx in (-1, 1))) - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    # ---- the pond: water, ripples, bank, reeds, lily pads, toy boat
    gops = []
    water = Noise3(0.7, seed + 9)
    gops.append(("add", Displace(Box(np.array([0, 0, (H + W) / 2 - 0.3]), np.array([R_top, R_top, (W - H) / 2 + 0.3]), 0.2),
                                 lambda X, Y, Z: 0.07 * water(X, Y, Z), 0.1), 0.0))
    waist = J["pelvis"] + J["Rp"] @ np.array([0, 0, 2.6 * s])
    for j, r in enumerate((3.6, 4.8, 6.0)):  # rings spreading from the waist
        gops.append(("add", Torus(np.array([waist[0], waist[1], W - 0.15]), (0, 0, 1.0), r, config.fdm_pick(0.34 + 0.03 * (2 - j), 0.5)), 0.08))
    for r in (0.9, 1.7):  # rings round the trailing fingers
        gops.append(("add", Torus(np.array([REACH[0] - 0.4, REACH[1] - 1.6, W - 0.15]), (0, 0, 1.0), r, config.fdm_pick(0.32, 0.48)), 0.08))
    # stony bank behind, on his left
    bx, by = BANK
    gops.append(("add", Ellipsoid(np.array([bx + 0.4, by + 0.4, W + 0.7]), (2.3, 2.0, 1.9), rot_matrix(0, 10, 30)), 0.0))
    gops.append(("add", Ellipsoid(np.array([bx + 2.6, by + 3.6, W + 0.3]), (2.6, 3.0, 1.4), rot_matrix(0, 0, 10)), 0.8))
    gops.append(("add", Ellipsoid(np.array([bx - 1.4, by + 5.6, W + 0.1]), (2.8, 2.0, 0.9)), 0.8))
    gops.append(("add", Ellipsoid(np.array([-6.0, 6.0, W + 0.0]), (2.6, 2.2, 0.8), rot_matrix(0, 0, -20)), 0.8))
    pops = []  # plants: kept out of the rock noise
    for c in ((bx + 2.4, by + 4.6), (bx + 3.4, by + 2.6), (bx - 0.6, by + 6.6), (-6.6, 6.6), (-7.4, 4.8)):
        b = np.array([c[0], c[1], W])
        for k_ in range(3):
            tip = b + np.array([rng.uniform(-1.0, 1.0), rng.uniform(-0.6, 0.8), rng.uniform(4.0, 7.0)])
            pops.append(("add", Cone(b, tip, config.fdm_pick(0.34, 0.62), config.fdm_pick(rf(0.16), 0.56)), 0.05))  # reeds
    bul = np.array([bx + 3.0, by + 3.8, W])  # a bulrush with its brown head
    bt = bul + np.array([-0.4, 0.2, 7.4])
    pops.append(("add", Cone(bul, bt, config.fdm_pick(0.4, 0.62), config.fdm_pick(0.36, 0.58)), 0.05))
    pops.append(("add", Cone(bt - np.array([0, 0, 2.4]), bt - np.array([0, 0, 0.2]), 0.62, 0.6), 0.15))
    pops.append(("add", Cone(bt - np.array([0, 0, 0.2]), bt + np.array([0, 0, 0.8]), config.fdm_pick(0.3, 0.56), config.fdm_pick(rf(0.15), 0.52)), 0.05))
    # lily pads with a notch, and a flower
    for c, r, a in (((-6.4, -2.6), 1.7, 30), ((-4.0, 2.8), 1.3, 120), ((-7.2, 0.2), 1.1, 250), ((1.6, -8.4), 1.2, 200)):
        cc = np.array([c[0], c[1], W - 0.12])
        gops.append(("add", _FlatEllipse(cc, (1, 0, 0), (0, 1, 0), (0, 0, 1), r, r * 0.92, config.fdm_pick(0.34, 0.5)), 0.05))
        u = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        cz = cc + np.array([0, 0, 0.3])
        gops.append(("sub", Slab(cz, cz + u * 2 * r + np.cross(u, (0, 0, 1)) * 0.5 * r, cz + u * 2 * r - np.cross(u, (0, 0, 1)) * 0.5 * r, 0.4), 0.03))
    fl = np.array([-6.6, -2.4, W + 0.25])
    for j in range(6):  # water-lily flower petals
        a = 2 * math.pi * j / 6
        d = np.array([math.cos(a), math.sin(a), 0.9])
        pops.append(("add", Ellipsoid(fl + d * 0.45, (config.fdm_pick(0.45, 0.55), config.fdm_pick(0.36, 0.45), 0.6),
                                      rot_matrix(0, 0, math.degrees(a)) @ rot_matrix(0, -40, 0)), 0.05))
    pops.append(("add", Sphere(fl + np.array([0, 0, 0.4]), 0.4), 0.05))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    rock_fn = crust_fn(seed, amp=0.45, crack=0.06, cell=1.0)
    Xg, Yg, Zg2 = ground.grid()
    rocky = (np.broadcast_to(Zg2, ground.d.shape) > W + 0.15) & (np.abs(ground.d) < 0.5)
    Xb, Yb, Zb = (np.broadcast_to(A, ground.d.shape)[rocky] for A in (Xg, Yg, Zg2))
    ground.d[rocky] = (ground.d[rocky] + rock_fn(Xb, Yb, Zb) * np.clip((Zb - W - 0.15) * 2.0, 0, 1)).astype(np.float32)
    # the toy boat: a little wooden hull with a deck line, a mast and a triangular sail
    bops = []
    Mb = rot_matrix(0, 0, 35)
    ax_b, sd_b = Mb @ np.array([1.0, 0, 0]), Mb @ np.array([0, 1.0, 0])
    hc = np.array([BOAT[0], BOAT[1], W + 0.2])
    bops.append(("add", Ellipsoid(hc, (2.3, 0.95, 0.85), Mb), 0.0))
    bops.append(("add", Cone(hc + ax_b * 1.8, hc + ax_b * 2.9 + np.array([0, 0, 0.5]), 0.6, config.fdm_pick(0.3, 0.45)), 0.4))  # prow
    bops.append(("sub", Box(hc + np.array([0, 0, 1.55]), np.array([3.5, 1.5, 0.75]), 0.05, Mb), 0.1))  # flat deck
    if not config.FDM:
        bops.append(("sub", Ellipsoid(hc + np.array([0, 0, 0.8]), (1.6, 0.5, 0.3), Mb), 0.08))  # shallow well
    mast_b = hc + ax_b * 0.2 + np.array([0, 0, 0.4])
    mast_t = mast_b + np.array([0, 0, 3.4])
    bops.append(("add", Cone(mast_b, mast_t, config.fdm_pick(0.34, 0.5), config.fdm_pick(0.3, 0.48)), 0.05))
    bops.append(("add", Slab(mast_t - np.array([0, 0, 0.3]) + sd_b * 0.1, mast_b + np.array([0, 0, 0.6]) + sd_b * 0.1,
                             mast_b + np.array([0, 0, 0.6]) - ax_b * 1.5 + sd_b * 0.3, config.fdm_pick(0.7, 0.85)), 0.05))  # sail
    for r in (2.6, 3.4):  # ripples round the boat
        bops.append(("add", Torus(np.array([hc[0], hc[1], W - 0.15]), (0, 0, 1.0), r, config.fdm_pick(0.32, 0.48)), 0.08))
    bops += pops
    boat = field_from_ops(bops, config.vox(0.07), pad=0.6)
    out = None
    for g in (ground, boat):
        Xg, Yg, Zg2 = g.grid()
        g.d = np.maximum(g.d, (H - 0.6) - np.broadcast_to(Zg2, g.d.shape)).astype(np.float32)
        g.d = np.maximum(g.d, np.sqrt(np.broadcast_to(Xg, g.d.shape) ** 2 + np.broadcast_to(Yg, g.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
        gm = g.to_manifold()
        out = gm if out is None else out + gm
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + out + m


def measure_height(m):
    """Top of the skull or ear fins above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/grindylow.py",
#  "items": [
#   {"id": "detail:grindylow", "name": "Grindylow", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/grindylow.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["hills", "swamp", "water"],
#     "features": ["bulging eyes", "fin ears", "gaunt", "long arms", "needle teeth", "weed hair"],
#     "gear": ["toy boat"],
#     "origin": ["britannic"],
#     "pose": ["rising from a pond, reaching"],
#     "race": ["grindylow"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

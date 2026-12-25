"""Abhartach, Medium, 25 mm base: the dwarf chieftain of Irish folklore who rose from his grave as one of the
undead (marbh bheo) of Slaghtaverty in County Londonderry. A small, cruel tyrant and sorcerer, he was killed by
the chieftain Cathán, buried standing upright, and came back out of the earth the next night to demand a bowl of
blood from the veins of his subjects; killed twice more, he rose twice more, until a druid told Cathán to slay
him with a sword of yew, bury him upside down, ring the grave with thorns and roll a great stone over it. The
stone, the Giant's Grave, still lies there under a lone hawthorn. Here he has just come up out of the grave,
the stone shoved askew behind him, and holds out his bowl for blood.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops` without its face details) with
the dwarf proportions of `dwarf.DWARF`: short and broad, the back a little bowed, the head thrust forward.
- Face: gaunt and grave-withered: deep sockets with small glaring eyes under a heavy brow, sunken cheeks and
  temples, a thin hooked nose, the lips drawn back from two long fangs, pointed ears.
- Hair and beard: long, lank locks from under a plain gold circlet, falling over the shoulders and down the
  back; a long, thin, straggling beard in forked strands down his chest.
- Clothes: a chieftain's ankle-length léine, mouldered and torn at the hem, belted at the waist; a heavy
  mantle (brat) over the shoulders, falling in tattered folds to the ground behind, pinned at the right
  shoulder with a great penannular brooch; a twisted gold torc round his neck.
- Hands: bony, with long hooked nails (`ghoul._hand`). The left holds the bowl out at chest height on its
  palm; the right reaches forward, clawed.

Base (earth): the opened grave, a heap of turned earth and clods round his feet; the great flat capstone
shoved off it and tipped up behind him on his left; the lone hawthorn growing at the back on his right, its
trunk twisted and leaning, with thorny branches and clumps of leaves; a ring of cut thorn branches lying round
the grave; and in front, the broken yew-wood sword.

FDM: thicker nails, thorns, beard strands, hair locks, brooch pin and hem rags.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, rot_matrix
from detailed.canine import _n
from detailed.dwarf import DWARF
from detailed.folk import Dress, Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, solve_pose, torso_ops
from detailed.undead import Tube, spline

META = {"name": "Abhartach", "diam": 25.0, "size": "M", "height": 21.0, "color": (96, 92, 84)}
TAGS = {"category": "monster", "race": "abhartach", "creature_type": "undead", "role": "vampire chieftain",
        "weapons": ["claws", "bite"], "gear": ["bowl of blood", "gold circlet", "torc", "brooch", "mantle"],
        "armor": "none",
        "features": ["dwarf", "vampire", "fangs", "claws", "long beard", "long hair", "pointed ears", "grave",
                     "capstone", "hawthorn", "thorns", "yew sword"],
        "pose": "risen from his grave, holding out a bowl for blood, the other hand clawed"}
HEAD_TOP = None

SLAB_C = np.array([5.2, 5.4])  # the capstone, centre (x, y)
TREE = np.array([-6.6, 5.6])   # foot of the hawthorn


def _clod(f, c, r, nz, k=0.15, flat=0.7):
    """A lump of turned earth or a stone with a rough surface."""
    f.add(Displace(Ellipsoid(np.asarray(c, float), (r, r * 0.85, r * flat)), lambda X, Y, Z: 0.14 * r * nz(X * 1.8, Y * 1.8, Z * 1.8),
                   0.22 * r), k=k)


def _thorny(f, pts, r, rng, n_thorn, fp, rf, k=0.06):
    """A branch along pts with short sharp thorns standing off it."""
    Q = spline([np.asarray(p, float) for p in pts], 3)
    f.add(Tube(Q, np.linspace(r, max(r * 0.55, fp(0.18, 0.4)), len(Q)).tolist()), k=k)
    for _ in range(n_thorn):
        i = int(rng.integers(1, len(Q) - 1))
        d = _n(Q[i + 1] - Q[i - 1])
        sd = _n(np.cross(d, rng.normal(size=3)))
        f.add(Cone(Q[i], Q[i] + _n(sd + d * 0.35) * fp(0.7, 0.9), fp(0.3, 0.4), rf(fp(0.05, 0.25))), k=0.03)


def build(seed=1171):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, rf = config.fdm_pick, config.r_feature
    h = config.vox(config.fdm_pick(0.11, 0.115))
    Z = lambda z: H + z  # noqa: E731
    G = H + 0.15
    rng = np.random.default_rng(seed)
    nz = Noise3(0.7, seed)
    pose = dict(DWARF, scale=1.0, pelvis=(0.0, 0.4, Z(8.6)), pelvis_rot=(4, 0, 6), chest_rot=(14, 0, 4),
                head_rot=(-12, 0, -8), head_scale=1.12,
                ankle={-1: (-1.6, 0.6, Z(1.4)), 1: (1.6, 0.2, Z(1.4))},
                hand={1: (3.6, -6.6, Z(12.2)), -1: (-5.6, -4.6, Z(12.6))},
                elbow_pole={1: (1.0, 0.3, -0.8), -1: (-1.0, 0.4, -0.6)})
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(23.0)), h)
    ops = torso_ops(J, belly=0.0, chest_mul=0.92)
    ops.append(("add", Ellipsoid(J["chest"] + Rc @ np.array([0, 1.2, 1.4]) * s, np.array([3.2, 1.8, 2.3]) * s, Rc), 1.1))  # bowed back
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.12)
    hb, _hd, P = head_ops(J, ears=False, hair=None, jaw=0.82)  # his own face below, not the kit's
    ops += hb
    f.apply_ops(ops)
    Rh, hs = J["Rh"], J["hs"]
    up_h, fwd_h = Rh @ np.array([0, 0, 1.0]), Rh @ np.array([0, -1.0, 0])
    # ---- face: heavy brow over deep sockets, small glaring eyes, sunken cheeks, hooked nose, fangs, pointed ears
    f.add(Ellipsoid(P((0, -1.95, 0.55)), np.array([1.45, 0.48, 0.42]) * hs, Rh), k=0.3)  # heavy brow ridge
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.62, -2.25, -0.05)), 0.42 * hs), k=0.14)  # deep sockets
        f.add(Sphere(P((sx * 0.62, -1.98, -0.08)), 0.22 * hs), k=0.04)  # small eyes, set back
        f.add(Ellipsoid(P((sx * 0.64, -2.06, 0.17)), np.array([0.34, 0.18, 0.1]) * hs, Rh), k=0.06)  # lids pulled down in a glare
        f.sub(Sphere(P((sx * 1.2, -1.7, -0.95)), 0.5 * hs), k=0.18)  # sunken cheeks
        f.sub(Sphere(P((sx * 1.75, -0.8, 0.45)), 0.42 * hs), k=0.2)  # hollow temples
        f.add(Ellipsoid(P((sx * 1.0, -1.85, -0.32)), np.array([0.42, 0.36, 0.3]) * hs, Rh), k=0.1)  # sharp cheekbones
        # pointed ears swept back
        e0 = P((sx * 1.9, 0.2, -0.3))
        Me = Rh @ rot_matrix(-25, 0, -sx * 24)
        f.add(Ellipsoid(e0, np.array([fp(0.32, 0.5), 0.55, 0.8]) * hs, Me), k=0.12)
        f.add(Cone(e0 + Rh @ np.array([0, 0.1, 0.35]) * hs, e0 + Rh @ np.array([sx * 0.35, 0.95, 1.35]) * hs,
                   fp(0.3, 0.45) * hs, rf(fp(0.08, 0.3))), k=0.12)
        if not config.FDM:
            f.sub(Sphere(e0 + Rh @ np.array([sx * 0.38, 0.0, 0.0]) * hs, 0.22 * hs), k=0.06)  # ear hollow
    nose = spline([P((0, -2.25, 0.15)), P((0, -2.8, -0.45)), P((0, -2.85, -0.95)), P((0, -2.55, -1.1))], 3)
    f.add(Tube(nose, np.linspace(0.27 * hs, rf(0.18), len(nose)).tolist()), k=0.12)  # thin hooked nose
    f.sub(Ellipsoid(P((0, -2.2, -1.62)), np.array([0.62, 0.3, 0.2]) * hs, Rh), k=0.06)  # mouth open, lips drawn back
    f.add(Tube([P((-0.7, -2.0, -1.38)), P((0, -2.28, -1.33)), P((0.7, -2.0, -1.38))], [rf(0.13 * hs)] * 3), k=0.05)  # thin upper lip
    for sx in (-1, 1):  # two long fangs from the upper jaw
        b = P((sx * 0.34, -2.18, -1.42))
        f.add(Cone(b, b - up_h * 0.75 * hs + fwd_h * 0.06, rf(0.17 * hs), rf(0.07)), k=0.02)
    # ---- gold circlet round the brow, a few studs on it
    ring_c = P((0, 0.15, 0.75))
    f.add(Torus(ring_c, Rh @ _n(np.array([0, 0.18, 1.0])), 2.08 * hs, fp(0.3, 0.48)), k=0.06)
    for a in np.linspace(-0.9, 0.9, 5):
        q = ring_c + Rh @ np.array([2.1 * math.sin(a), -2.1 * math.cos(a), -0.08 * math.cos(a)]) * hs
        f.add(Sphere(q, rf(fp(0.24, 0.34))), k=0.04)
    # ---- lank hair from under the circlet, over the shoulders and down the back
    lank = lambda X, Y, Z: 0.05 * nz(X * 3.0, Y * 3.0, Z * 3.0)  # noqa: E731
    f.add(Ellipsoid(P((0, 0.45, 0.6)), np.array([2.05, 2.15, 1.85]) * hs, Rh), k=0.3)  # skull cap of hair
    for j in range(13):
        a = math.radians(-120 + 240 * j / 12)  # round the back and sides of the head
        r0 = P((1.95 * math.sin(a), 0.35 + 1.9 * math.cos(a) * 0.95, 0.2))
        out = _n(r0 - J["head"])
        out[2] = 0.0
        side_ = abs(math.sin(a)) > 0.75
        ln = (5.2 if not side_ else 4.4) + rng.uniform(-0.5, 0.6)
        Q = spline([r0, r0 + out * 0.6 - up_h * 1.2, r0 + out * 0.9 - up_h * ln * 0.6, r0 + out * 0.8 - up_h * ln], 2)
        f.add(Displace(Tube(Q, np.linspace(fp(0.42, 0.55), rf(fp(0.2, 0.48)), len(Q)).tolist()), lank, 0.06), k=0.14)
    # ---- long straggling beard, forked strands down the chest
    f.add(Ellipsoid(P((0, -1.45, -2.0)), np.array([1.35, 0.85, 0.85]) * hs, Rh), k=0.35)
    chest_fwd = Rc @ np.array([0, -1.0, 0])
    for j in range(9):
        a = -1.0 + 2.0 * j / 8
        r0 = P((a * 1.1, -1.65 + 0.45 * abs(a), -1.75 + 0.3 * abs(a)))
        fork = -0.5 if a < 0 else 0.5
        mid = P((a * 0.7, -2.05, -3.2))
        end = P((fork + a * 0.25, -1.75, -5.4 - rng.uniform(0, 0.9) - 0.6 * (1 - abs(a))))
        end = end + chest_fwd * 0.25
        Q = spline([r0, mid, end], 3)
        f.add(Displace(Tube(Q, np.linspace(fp(0.36, 0.52), rf(fp(0.17, 0.48)), len(Q)).tolist()), lank, 0.05), k=0.1)
    for sx in (-1, 1):  # thin moustache drooping into the beard
        a0, a1 = P((sx * 0.12, -2.5, -1.2)), P((sx * 0.95, -2.2, -2.3))
        f.add(Cone(a0, a1, fp(0.26, 0.5), rf(fp(0.16, 0.46))), k=0.06)
    # ---- torc: a twisted gold ring round the neck, open at the front with knobbed terminals
    nk = J["neck"] + Rc @ np.array([0, -0.1, 0.25]) * s
    up_c = Rc @ np.array([0, 0, 1.0])
    pts = [nk + Rc @ np.array([1.75 * math.sin(a), -1.6 * math.cos(a), 0.0]) * s for a in np.linspace(0.45, 2 * math.pi - 0.45, 28)]
    f.add(Tube(pts, [fp(0.32, 0.48)] * len(pts)), k=0.05)
    if not config.FDM:
        for i in range(0, len(pts) - 1, 2):  # twist
            f.sub(Sphere(pts[i] + _n(pts[i] - nk) * 0.25, 0.09), k=0.02)
    for q in (pts[0], pts[-1]):
        f.add(Sphere(q, fp(0.42, 0.48)), k=0.04)
    # ---- the léine: ankle-length, belted, mouldered and torn at the hem
    f.add(Dress((0.0, 0.5, G), 2.8, 2.4, Z(9.6), G, flare=0.22, folds=(0.28, 11), hem_amp=0.2, bead=fp(0.22, 0.4),
                ragged=0.3, seed=seed), k=0.6)
    belt_c = J["pelvis"] + J["Rp"] @ np.array([0, 0.1, 1.25])
    f.add(Torus(belt_c, J["Rp"] @ np.array([0, 0.1, 1.0]), 3.05, fp(0.32, 0.5)), k=0.08)
    for j in range(7):  # torn strips hanging at the hem
        a = math.radians(-70 + 140 * j / 6 + rng.uniform(-6, 6))
        q = np.array([0.0, 0.5, 0]) + np.array([math.sin(a) * 4.6, -math.cos(a) * 4.2, G + 0.9])
        f.add(Cone(q, q + np.array([math.sin(a) * 0.5, -math.cos(a) * 0.5, -1.0]), fp(0.36, 0.5), fp(0.25, 0.42)), k=0.1)
    for sx in (-1, 1):  # bony toes just out from under the hem
        for t in (-0.35, 0.0, 0.35):
            b = np.array([sx * 1.6 + t, -4.2, G + 0.35])
            f.add(Ellipsoid(b + np.array([0, -0.5, 0]), (0.34, 0.6, 0.34)), k=0.1)
    # ---- the mantle: over the shoulders, falling in tattered folds behind to the ground
    chest = J["chest"]
    f.add(Ellipsoid(chest + up_c * 1.8 + Rc @ np.array([0, 0.5, 0]) * s, np.array([4.4, 2.8, 1.7]) * s, Rc), k=0.6)
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        f.add(Cone(sh, sh + (el - sh) * 0.55, 1.4 * s, 1.15 * s), k=0.3)  # mantle over the upper arm
    for j in range(13):  # folds behind, from the shoulder line to a ragged hem on the ground
        a = math.radians(-100 + 200 * j / 12)
        d = np.array([math.sin(a), math.cos(a), 0.0])  # round the back (+Y)
        top = J["neck"] - up_c * 0.6 + Rc @ (np.array([math.sin(a) * 3.4, math.cos(a) * 1.9, 0.0]) * s)
        reach = 4.6 + 1.0 * math.cos(a)
        bot = np.array([0.0, 0.8, 0.0]) + d * reach
        bot[2] = G + 0.4 + (0.0 if abs(math.sin(a)) < 0.8 else 2.0) + rng.uniform(0.0, 0.7)
        midp = (top + bot) / 2 + d * 0.9
        Q = spline([top, midp, bot], 3)
        f.add(Tube(Q, np.linspace(1.0, 0.72, len(Q)) * rng.uniform(0.8, 1.15)), k=0.35)
    # ---- great penannular brooch at the right shoulder, pin slanting up across it
    bc = J[("sh", -1)] + Rc @ np.array([1.1, -1.45, 0.6]) * s
    bn = _n(Rc @ np.array([-0.3, -1.0, 0.25]))
    f.add(Torus(bc, bn, 0.85, fp(0.3, 0.36)), k=0.04)
    bu = _n(np.cross(bn, (0, 0, 1.0)))
    for sg in (-1, 1):
        f.add(Sphere(bc - up_c * 0.7 + bu * sg * 0.35, fp(0.3, 0.38)), k=0.04)  # terminals at the gap
    f.add(Cone(bc - bu * 1.3 - up_c * 0.6 + bn * 0.2, bc + bu * 1.4 + up_c * 0.9 + bn * 0.2, fp(0.3, 0.36), rf(fp(0.08, 0.28))), k=0.03)  # pin
    # ---- hands: the left palm-up under the bowl, the right clawed, reaching
    hops = OpList()
    for side, palm, curl, spread in ((1, np.array([0.0, 0.0, 1.0]), 6.0, 10.0), (-1, np.array([0.1, -0.2, -1.0]), 42.0, 24.0)):
        wr = J[("wrist", side)]
        fw = _n(J[("hand", side)] - J[("elbow", side)])
        if side == 1:
            fw = _n(fw * np.array([1, 1, 0.2]))
        _hand(hops, wr, fw, palm, s=1.12, spread=spread, curl=curl, talon=fp(1.45, 1.2))
    for op, q, k in hops.ops:
        f.apply(q, op, k)
    for side in (-1, 1):  # bony forearm into the sleeve
        f.add(Cone(J[("elbow", side)], J[("wrist", side)], 0.62 * s, fp(0.42, 0.55)), k=0.2)
    # the bowl: a shallow round bowl with a foot ring, full of blood to below the rim
    wl = J[("wrist", 1)]
    fwl = _n((J[("hand", 1)] - J[("elbow", 1)]) * np.array([1, 1, 0.2]))
    bowl_c = wl + fwl * 1.5 + np.array([0, 0, 0.55])
    rim = bowl_c + np.array([0, 0, 1.6])
    f.add(Ellipsoid(rim, (2.0, 2.0, 1.45)), k=0.15)
    f.sub(Box(rim + np.array([0, 0, 0.75]), (2.1, 2.1, 0.75), 0.0), k=0.0)  # cut flat at the rim: a half-round bowl
    f.sub(Ellipsoid(rim, (fp(1.3, 1.0), fp(1.3, 1.0), fp(0.75, 0.55))), k=0.06)  # the hollow
    f.add(Ellipsoid(rim - np.array([0, 0, fp(0.4, 0.3)]), (fp(1.25, 0.95), fp(1.25, 0.95), 0.28)), k=0.05)  # blood, a flat pool below the rim
    f.add(Torus(rim - np.array([0, 0, 0.05]), (0, 0, 1.0), 1.8, fp(0.3, 0.5)), k=0.05)  # rolled lip
    f.add(Ellipsoid(bowl_c + np.array([0, 0, 0.3]), (0.95, 0.95, 0.3)), k=0.06)  # foot ring
    HEAD_TOP = float(max(P((0, 0.4, 2.55))[2], ring_c[2] + 0.35) - H)
    # ---- the opened grave: turned earth heaped round his feet, clods
    f.add(Displace(Ellipsoid(np.array([0.0, 0.8, G - 0.2]), (6.0, 5.4, 1.4)), lambda X, Y, Z: 0.3 * nz(X * 1.2, Y * 1.2, Z), 0.35), k=0.6)
    for _ in range(9):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(4.8, 6.8)
        c = np.array([r * math.cos(a), 0.8 + r * math.sin(a) * 0.9, G + 0.35])
        if np.linalg.norm(c[:2] - SLAB_C) > 4.0 and np.linalg.norm(c[:2] - TREE) > 2.4:
            _clod(f, c, rng.uniform(0.55, 0.95), nz)
    # ---- the capstone, shoved off and tipped up on its left edge behind him
    Ms = rot_matrix(0, 16, 32)
    sc = np.array([SLAB_C[0], SLAB_C[1], G + 1.9])
    f.add(Displace(Box(sc, (3.6, 2.4, 0.95), 0.45, Ms), lambda X, Y, Z: 0.16 * nz(X * 1.3, Y * 1.3, Z * 1.3), 0.25), k=0.2)
    _clod(f, (SLAB_C[0] + 2.3, SLAB_C[1] - 2.2, G + 0.3), 0.9, nz)  # chock stone under the low edge
    _clod(f, (SLAB_C[0] - 2.4, SLAB_C[1] + 2.0, G + 0.5), 1.1, nz)
    if not config.FDM:  # lichen pocks on the top face
        nrm = Ms @ np.array([0, 0, 1.0])
        for _ in range(7):
            q = sc + Ms @ np.array([rng.uniform(-2.8, 2.8), rng.uniform(-1.8, 1.8), 1.05])
            f.sub(Sphere(q + nrm * 0.15, rng.uniform(0.2, 0.32)), k=0.06)
    # ---- the lone hawthorn: a twisted, leaning trunk with thorny branches and clumps of leaves
    tb = np.array([TREE[0], TREE[1], G - 0.4])
    trunk = [tb, tb + np.array([0.4, 0.2, 4.5]), tb + np.array([-0.4, 0.5, 9.0]), tb + np.array([0.5, 0.2, 13.2]),
             tb + np.array([0.9, -0.4, 16.2])]
    Q = spline(trunk, 4)
    f.add(Displace(Tube(Q, np.linspace(1.35, 0.75, len(Q)).tolist()), lambda X, Y, Z: 0.12 * nz(X * 2.5, Y * 2.5, Z * 0.8), 0.15), k=0.2)
    for j in range(4):  # root flares
        a = 2 * math.pi * (j + 0.2) / 4
        u = np.array([math.cos(a), math.sin(a), 0.0])
        f.add(Cone(tb + u * 0.5 + np.array([0, 0, 1.6]), tb + u * 2.3 + np.array([0, 0, 0.5]), 0.7, 0.3), k=0.35)
    if not config.FDM:  # twisting bark furrows
        for j in range(5):
            pts_ = [tb + np.array([1.3 * math.cos(0.6 * z_ / 3 + 1.25 * j), 1.3 * math.sin(0.6 * z_ / 3 + 1.25 * j), z_ + 0.5])
                    for z_ in np.linspace(1.0, 7.5, 8)]
            f.sub(Tube(pts_, [0.1] * len(pts_)), k=0.04)
    branches = [
        [trunk[2], trunk[2] + np.array([-1.6, -1.2, 2.3]), trunk[2] + np.array([-1.5, -2.9, 3.4])],
        [trunk[3], trunk[3] + np.array([-1.3, 0.1, 1.5]), trunk[3] + np.array([-2.0, -0.2, 2.2])],
        [trunk[3], trunk[3] + np.array([1.8, -0.6, 1.6]), trunk[3] + np.array([3.2, -1.2, 2.2])],
        [trunk[4], trunk[4] + np.array([0.2, -0.5, 1.5]), trunk[4] + np.array([0.6, -1.2, 2.6])],
    ]
    for br in branches:
        _thorny(f, br, fp(0.55, 0.7), rng, 2, fp, rf, k=0.15)
    for br in branches:  # leaf clumps at the branch ends
        e = br[-1]
        for _ in range(3):
            c = e + rng.normal(size=3) * np.array([0.7, 0.7, 0.4])
            f.add(Displace(Ellipsoid(c, (1.3, 1.2, 0.9)), lambda X, Y, Z: 0.12 * nz(X * 2.2, Y * 2.2, Z * 2.2), 0.18), k=0.35)
    # ---- a ring of cut thorn branches lying round the grave
    for (a0, a1, rr) in ((200, 250, 8.6), (285, 335, 8.8), (100, 140, 9.0)):
        pts_ = [np.array([rr * math.cos(math.radians(a)), 0.4 + rr * math.sin(math.radians(a)), H + 0.05 + 0.1 * math.sin(a)])
                for a in np.linspace(a0, a1, 4)]
        _thorny(f, pts_, fp(0.36, 0.55), rng, config.fdm_pick(4, 3), fp, rf, k=0.1)
    # ---- the broken yew-wood sword in front of him: the hilt half and the snapped-off point
    sw0, swd = np.array([3.6, -8.4, H + 0.12]), _n(np.array([1.0, 0.25, 0.0]))
    swn = np.array([-swd[1], swd[0], 0.0])
    Mw = np.stack([swd, swn, np.array([0, 0, 1.0])], 1)
    f.add(Box(sw0 + swd * 1.6, (1.7, 0.55, fp(0.32, 0.42)), 0.15, Mw), k=0.08)  # blade stub
    f.add(Box(sw0 - swd * 0.25, (0.22, 1.25, 0.32), 0.12, Mw), k=0.06)  # crossguard
    f.add(Cone(sw0 - swd * 0.3, sw0 - swd * 2.2, fp(0.3, 0.42)), k=0.05)  # grip
    f.add(Sphere(sw0 - swd * 2.35, fp(0.46, 0.52)), k=0.05)  # pommel
    tipc = np.array([-3.4, -8.8, H + 0.12])
    td = _n(np.array([-1.0, 0.45, 0.0]))
    Mt = np.stack([td, np.array([-td[1], td[0], 0.0]), np.array([0, 0, 1.0])], 1)
    f.add(Box(tipc, (1.2, 0.5, fp(0.32, 0.4)), 0.15, Mt), k=0.08)
    f.add(Cone(tipc + td * 1.1, tipc + td * 2.2, fp(0.5, 0.55), rf(fp(0.08, 0.3))), k=0.06)  # the point
    # ---- clip to the base
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in parts if p.volume() < 100])
        keep = [q for q in parts if q.volume() > 1.0 and q.bounding_box()[2] < H]  # pieces standing on the base
        m = keep[0]
        for q in keep[1:]:
            m = m + q
    base, _ = textured_base(D, "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/abhartach.py",
#  "items": [
#   {"id": "detail:abhartach", "name": "Abhartach", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/abhartach.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["grassland", "hills", "shadowfell", "tomb"],
#     "features": ["capstone", "claws", "dwarf", "fangs", "grave", "hawthorn", "long beard", "long hair", "pointed ears", "thorns", "vampire", "yew sword"],
#     "gear": ["bowl of blood", "brooch", "gold circlet", "mantle", "torc"],
#     "origin": ["irish"],
#     "pose": ["risen from his grave, holding out a bowl for blood, the other hand clawed"],
#     "race": ["abhartach"],
#     "role": ["vampire chieftain"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///

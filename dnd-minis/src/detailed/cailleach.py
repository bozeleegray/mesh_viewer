"""Cailleach, Medium, 25 mm base: the divine hag of winter in Scottish and Irish (and Manx) folklore, the
Cailleach Bheur or Cailleach Bhéarra, a giant old woman with a blue-grey face, one eye in the middle of her
forehead, rust-red teeth and hair white as frost. She rules from Samhain to Bealltainn; with her staff (the
slachdan) she strikes the ground and freezes it, and the hills of Scotland and Ireland are the stones that fell
from her apron as she strode over the land. Here she stands on a frozen hilltop in a plaid shawl drawn over her
head, the slachdan driven into the ground with frost spreading from its foot, and the lap of her apron held up
in her other hand, heavy with boulders.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops` without its face details), tall,
the back bowed and the head thrust forward.
- Face: one large eye in the middle of the brow under a heavy lid, a long hooked nose, sunken cheeks, a jutting
  chin and two long teeth standing up over the upper lip.
- Hair: long, stiff, frost-matted locks falling from under the hood over her shoulders and breast.
- Clothing: a plaid shawl over her head and shoulders (its sett left to the painter), finished
  with a knotted fringe; a long, heavy skirt in deep folds to the ground; the apron gathered up in her
  left fist into a sling holding five boulders.
- The slachdan: a knotted blackthorn staff with a burl at its head, gripped in her right fist, its foot driven
  into the ground; frost radiates from it as a star of ridges and a ring of leaning ice crystals.

Base (rocky): a hilltop with a small cairn behind her, two boulders fallen from the apron at her feet and two
tufts of frosted heather.

FDM: thicker crystals, fringe and heather stems.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Dress, Torus
from detailed.human import arm_ops, fist_ops, head_ops, solve_pose, torso_ops
from detailed.undead import Tube, spline

META = {"name": "Cailleach", "diam": 25.0, "size": "M", "height": 27.0, "color": (150, 160, 178)}
TAGS = {"category": "monster", "race": "cailleach", "creature_type": "fey", "role": "winter hag",
        "weapons": ["staff"], "gear": ["slachdan", "plaid shawl", "apron of stones"], "armor": "none",
        "features": ["one eye", "blue face", "red teeth", "frost-white hair", "hooked nose", "frost", "cairn"],
        "pose": "striking the ground with her staff, frost spreading, apron of boulders held up"}
HEAD_TOP = None


def _stone(f, c, r, nz, k=0.15, flat=0.75):
    """A rounded boulder with a weathered surface."""
    f.add(Displace(Ellipsoid(np.asarray(c, float), (r, r * 0.88, r * flat)), lambda X, Y, Z: 0.12 * r * nz(X * 1.6, Y * 1.6, Z * 1.6),
                   0.2 * r), k=k)


def build(seed=1170):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, rf, rh = config.fdm_pick, config.r_feature, config.r_haft
    h = config.vox(config.fdm_pick(0.095, 0.1))
    Z = lambda z: H + z  # noqa: E731
    G = H + 0.15
    rng = np.random.default_rng(seed)
    nz = Noise3(0.7, seed)
    pose = {"scale": 0.95, "pelvis": (0.0, 0.6, Z(13.4)), "pelvis_rot": (6, 0, 0), "chest_rot": (20, 0, 0),
            "head_rot": (-8, 0, 4), "span_mul": 0.9, "head_scale": 1.12,
            "ankle": {-1: (-1.6, 0.8, Z(1.4)), 1: (1.6, 0.4, Z(1.4))},
            "hand": {-1: (-5.3, -3.0, Z(15.6)), 1: (1.7, -4.2, Z(12.4))},
            "elbow_pole": {-1: (-1.0, 0.4, -0.6), 1: (1.0, 0.5, -0.5)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(29.5)), h)
    ops = torso_ops(J, belly=0.0, chest_mul=0.88)
    ops.append(("add", Ellipsoid(J["chest"] + Rc @ np.array([0, 1.3, 1.5]) * s, np.array([3.0, 1.8, 2.4]) * s, Rc), 1.1))  # bowed back
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.05)
    hb, _hd, P = head_ops(J, ears=False, hair=None, jaw=0.85)  # her own face below, not the kit's
    ops += hb
    f.apply_ops(ops)
    Rh, hs = J["Rh"], J["hs"]
    up_h, fwd_h = Rh @ np.array([0, 0, 1.0]), Rh @ np.array([0, -1.0, 0])
    # ---- face: one eye in the brow, a hooked nose, sunken cheeks, a jutting chin, two long red teeth
    f.add(Ellipsoid(P((0, -1.95, 0.75)), np.array([1.05, 0.5, 0.55]) * hs, Rh), k=0.3)  # heavy brow
    f.sub(Sphere(P((0, -2.25, 0.2)), 0.62 * hs), k=0.15)  # the socket
    f.add(Sphere(P((0, -1.95, 0.15)), 0.5 * hs), k=0.04)  # the great eye
    f.add(Ellipsoid(P((0, -2.1, 0.5)), np.array([0.66, 0.34, 0.2]) * hs, Rh), k=0.08)  # its heavy upper lid
    f.add(Ellipsoid(P((0, -2.15, -0.22)), np.array([0.55, 0.22, 0.12]) * hs, Rh), k=0.06)  # lower lid
    nose = spline([P((0, -2.3, -0.2)), P((0, -2.95, -0.75)), P((0, -3.0, -1.2)), P((0, -2.7, -1.35))], 3)
    f.add(Tube(nose, np.linspace(0.34 * hs, rf(0.22), len(nose)).tolist()), k=0.15)  # long hooked nose
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 1.25, -1.75, -0.95)), 0.48 * hs), k=0.18)  # sunken cheeks
        f.add(Ellipsoid(P((sx * 0.95, -1.8, -0.3)), np.array([0.45, 0.4, 0.32]) * hs, Rh), k=0.12)  # cheekbones
        f.add(Sphere(P((sx * 0.62, -2.3, -0.55)), 0.18 * hs), k=0.08)  # crow's feet / wrinkle pads
    f.add(Ellipsoid(P((0, -2.1, -1.65)), np.array([0.7, 0.24, 0.16]) * hs, Rh), k=0.08)  # thin upper lip
    f.sub(Tube([P((-0.7, -2.3, -1.85)), P((0, -2.36, -1.92)), P((0.7, -2.3, -1.85))], [0.1 * hs] * 3), k=0.04)  # mouth line
    f.add(Sphere(P((0, -2.05, -2.45)), 0.62 * hs), k=0.25)  # jutting chin
    for sx in (-1, 1):  # two long teeth standing up from the lower jaw over the lip
        b = P((sx * 0.36, -2.3, -2.0))
        f.add(Cone(b, b + up_h * 0.8 * hs + fwd_h * 0.12, fp(0.17, 0.28) * hs, rf(0.1)), k=0.03)
    # ---- plaid shawl over the head and shoulders
    f.add(Displace(Ellipsoid(P((0, 0.85, 0.3)), np.array([2.3, 2.6, 2.35]) * hs, Rh), lambda X, Y, Z: 0.06 * nz(X * 2, Y * 2, Z * 2), 0.08), k=0.3)  # hood, set back off the face
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 1.85, -0.6, -0.6)), np.array([0.5, 1.5, 1.9]) * hs, Rh), k=0.4)  # sides framing the face
    for a in (-55, -25, 0, 25, 55):  # soft folds drawn back from the face edge over the crown
        ca, sa = math.cos(math.radians(a)), math.sin(math.radians(a))
        fold = [P((sa * 2.1, -0.9 + 0.1 * abs(sa), ca * 2.0 - 0.2)), P((sa * 2.25, 0.6, ca * 2.25)), P((sa * 2.0, 2.4, ca * 1.6 - 0.4))]
        f.add(Tube(fold, [fp(0.22, 0.3), fp(0.26, 0.34), fp(0.2, 0.3)]), k=0.18)
    f.add(Torus(P((0, -0.75, -0.1)), fwd_h, 2.15 * hs, fp(0.22, 0.32)), k=0.1)  # rolled edge round the face
    chest, up_c, fwd_c = J["chest"], Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0])
    f.add(Displace(Ellipsoid(chest + up_c * 1.6, np.array([4.2, 2.8, 1.8]) * s, Rc), lambda X, Y, Z: 0.08 * nz(X, Y, Z), 0.1), k=0.6)
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        f.add(Cone(sh, sh + (el - sh) * 0.8, 1.35 * s, 1.1 * s), k=0.3)  # the shawl over the upper arm
    fringe = []
    for j in range(16):  # the shawl falls in a long point down the back, shorter at the sides and front
        a = 2 * math.pi * j / 16
        d = Rc @ np.array([math.cos(a), math.sin(a), 0])
        back = max(0.0, math.sin(a))  # 1 at the back
        top = J["neck"] + d * 1.3 * s
        bot = chest + d * 3.2 * s - up_c * (1.2 + 3.2 * back ** 1.5 + rng.uniform(0, 0.5))
        f.add(Displace(Cone(top, bot, 0.75, 0.55), lambda X, Y, Z: 0.07 * nz(X, Y, Z), 0.1), k=0.5)
        fringe.append(bot)
    for q in fringe:  # knotted fringe along the hem
        for t in (-0.25, 0.25):
            side = _n(np.cross(up_c, q - chest)) * t
            f.add(Cone(q + side - up_c * 0.2, q + side - up_c * 1.05, rf(fp(0.16, 0.25)), rf(fp(0.12, 0.22))), k=0.05)
        f.add(Sphere(q - up_c * 0.25, rf(fp(0.24, 0.3))), k=0.05)
    # ---- frost-white hair: stiff, matted locks from under the hood, over the shoulders and breast
    matt = lambda X, Y, Z: 0.07 * nz(X * 2.6, Y * 2.6, Z * 2.6)  # noqa: E731
    for sx in (-1, 1):
        for j in range(4):
            r0 = P((sx * (1.15 + 0.22 * j), -1.3 + 0.35 * j, -0.5 - 0.25 * j))
            dn = 4.2 + rng.uniform(0, 1.6) - 0.5 * j
            out = np.array([sx * 0.35, 0, 0])
            Q = spline([r0, r0 - up_h * 1.4 + fwd_h * 0.5 + out, r0 - up_h * (dn * 0.6) + fwd_h * (0.9 - 0.15 * j) + out * 1.5,
                        r0 - up_h * dn + fwd_h * (0.7 - 0.15 * j) + out * 1.2], 2)
            f.add(Displace(Tube(Q, np.linspace(fp(0.42, 0.5), rf(fp(0.26, 0.42)), len(Q)).tolist()), matt, 0.08), k=0.12)
    # ---- long heavy skirt to the ground
    c = np.array([0.0, 0.5])
    f.add(Dress((c[0], c[1], G), 2.7, 2.3, Z(14.0), G, flare=0.24, folds=(0.3, 12), hem_amp=0.25, bead=fp(0.28, 0.45),
                ragged=0.12, seed=seed), k=0.6)
    for sx in (-1, 1):  # the toes of her brogues just showing at the hem
        f.add(Ellipsoid(np.array([sx * 1.5, -5.4, G + 0.4]), (0.75, 1.0, 0.5)), k=0.2)
    # ---- the apron: gathered up in her left fist into a sling of boulders in front of her
    hl = J[("hand", 1)]
    sling_c = np.array([0.4, -3.9, Z(12.8)])
    f.add(Ellipsoid(sling_c, (2.7, 1.5, 1.7), rot_matrix(0, -12, 0)), k=0.4)  # the full sling
    f.add(Cone(np.array([-1.8, -3.0, Z(14.2)]), sling_c + np.array([-2.0, -0.3, -0.3]), 0.55, 0.65), k=0.4)  # right corner to the waist
    f.add(Cone(sling_c + np.array([1.4, -0.2, 0.2]), hl + np.array([0, 0.2, 0]), 0.9, 0.55), k=0.3)  # bunched in the fist
    for t in np.linspace(-0.6, 0.6, 4):  # tension folds pulled toward the fist
        a0 = sling_c + np.array([-1.6, -1.3, t * 1.6])
        f.add(Tube([a0, (a0 + hl) / 2 + np.array([0, -0.45, -0.1]), hl + np.array([-0.4, -0.5, 0])], [fp(0.18, 0.3)] * 3), k=0.15)
    for (dx, dy, dz, r) in ((-1.3, -0.1, 1.6, 0.85), (0.1, -0.3, 1.85, 0.95), (1.3, 0.0, 1.5, 0.8), (-0.4, 0.6, 1.4, 0.75), (0.8, 0.7, 1.35, 0.7)):
        _stone(f, sling_c + np.array([dx, dy, dz]), r, nz, k=0.12)  # boulders heaped in the sling
    # ---- hands: right fist on the slachdan, left fist on the apron
    foot = np.array([-6.6, -5.0, G - 0.5])
    hr = J[("hand", -1)]
    ax = _n(hr - foot)
    top = hr + ax * 6.0
    for side, c_, axis_, back in ((-1, hr, ax, np.array([-1.0, 0.3, 0.0])), (1, hl, np.array([1.0, 0.0, -0.2]), np.array([0.6, 0.2, 1.0]))):
        b, d = fist_ops(c_, axis_, back, s=0.95, rh=0.5)
        for op, q, k in b + d:
            f.apply(q, op, k)
        f.add(Cone(J[("wrist", side)], c_, 0.55, 0.55), k=0.2)
    # ---- the slachdan: a knotted blackthorn staff with a burl at its head
    sp = spline([foot, foot + (top - foot) * 0.35 + np.array([0.25, 0, 0]), foot + (top - foot) * 0.7 + np.array([-0.2, 0.15, 0]), top], 4)
    f.add(Tube(sp, np.linspace(rh(0.5), rh(0.42), len(sp)).tolist()), k=0.06)
    for t in (0.18, 0.46, 0.83):  # knots and thorn stubs
        q = foot + (top - foot) * t
        f.add(Sphere(q, fp(0.62, 0.7)), k=0.12)
        sd = _n(np.cross(ax, (0.3 * t, 1.0, 0.2)))
        f.add(Cone(q, q + sd * 0.85 + ax * 0.3, fp(0.3, 0.5), rf(0.18)), k=0.05)
    f.add(Displace(Ellipsoid(top + ax * 0.6, (1.0, 0.95, 1.2)), lambda X, Y, Z: 0.12 * nz(X * 3, Y * 3, Z * 3), 0.15), k=0.2)  # burl
    # ---- frost spreading from the staff's foot: a star of ridges on the ground and leaning ice crystals
    fc = np.array([foot[0], foot[1], G])
    f.add(Ellipsoid(fc + np.array([0, 0, 0.1]), (1.6, 1.6, 0.6)), k=0.3)  # cracked, heaved earth round the foot
    for j in range(9):
        a = 2 * math.pi * j / 9 + 0.2
        d = np.array([math.cos(a), math.sin(a), 0.0])
        ln = 3.0 + rng.uniform(0, 1.6)
        pts = [fc + d * 1.0, fc + d * ln * 0.55 + np.cross(d, (0, 0, 1)) * 0.25, fc + d * ln]
        f.add(Tube(pts, [fp(0.3, 0.42), fp(0.24, 0.4), rf(fp(0.14, 0.32))]), k=0.08)  # frost ridge
        for t in (0.5, 0.8):  # feathered side branches
            q = fc + d * ln * t
            for sg in (-1, 1):
                bd = _n(d + np.cross(d, (0, 0, 1)) * sg * 1.2)
                f.add(Cone(q, q + bd * 0.8, fp(0.16, 0.3), rf(fp(0.1, 0.25))), k=0.04)
    for j in range(7):  # ice crystals leaning out of the frozen ground round the staff
        a = 2 * math.pi * j / 7 + 0.5
        d = np.array([math.cos(a), math.sin(a), 0.0])
        b = fc + d * (1.3 + 0.3 * (j % 2))
        tip = b + _n(d * 0.7 + np.array([0, 0, 1.0])) * (1.4 + 0.5 * (j % 3))
        f.add(Cone(b - np.array([0, 0, 0.3]), tip, fp(0.42, 0.55), rf(fp(0.12, 0.3))), k=0.05)
    # ---- hilltop: a small cairn behind her, boulders fallen from the apron, frosted heather
    for (x, y, zz, r) in ((5.6, 6.0, 0.6, 1.9), (7.6, 4.2, 0.5, 1.5), (6.4, 4.6, 2.1, 1.3), (6.9, 5.6, 3.3, 0.95), (4.4, 7.4, 0.5, 1.3)):
        _stone(f, (x, y, G + zz), r, nz, k=0.15)
    _stone(f, (4.2, -6.6, G + 0.6), 1.3, nz, k=0.2)
    _stone(f, (5.9, -5.0, G + 0.45), 0.9, nz, k=0.2)
    for cx, cy in ((-6.8, 4.6), (8.2, -1.6)):  # heather tufts, rimed with frost (beaded tips)
        for _ in range(9):
            ang, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.7)
            p0 = np.array([cx + r * math.cos(ang), cy + r * math.sin(ang), G - 0.3])
            lean = math.radians(rng.uniform(15, 40))
            ln = rng.uniform(1.4, 2.1)
            d = np.array([math.cos(ang) * math.sin(lean), math.sin(ang) * math.sin(lean), math.cos(lean)])
            f.add(Tube([p0, p0 + np.array([0, 0, ln * 0.5]) + d * ln * 0.2, p0 + d * ln], [rf(fp(0.26, 0.4)), rf(fp(0.23, 0.37)), rf(fp(0.2, 0.34))]), k=0.05)
            f.add(Sphere(p0 + d * ln, rf(fp(0.28, 0.42))), k=0.05)
    HEAD_TOP = float(P((0, 0.9, 3.3))[2] - H)
    # ---- clip to the base
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        keep = [q for q in parts if q.volume() > 1.0 and q.bounding_box()[2] < H]  # stones and heather standing on the base
        m = keep[0]
        for q in keep[1:]:
            m = m + q
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the hood above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cailleach.py",
#  "items": [
#   {"id": "detail:cailleach", "name": "Cailleach", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/cailleach.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["arctic", "hills", "mountain"],
#     "features": ["blue face", "cairn", "frost", "frost-white hair", "hooked nose", "one eye", "red teeth"],
#     "gear": ["apron of stones", "plaid shawl", "slachdan"],
#     "origin": ["irish", "scottish"],
#     "pose": ["striking the ground with her staff, frost spreading, apron of boulders held up"],
#     "race": ["cailleach"],
#     "role": ["winter hag"],
#     "weapons": ["staff"]}}
#  ]}
# ///

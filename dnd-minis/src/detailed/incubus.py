"""Incubus, Medium, 25 mm base: a fiendish tempter in the guise of a handsome noble, strolling across a
ballroom floor in a high-collared frock coat, one clawed hand extending a goblet in invitation and the
other resting on a slender cane, swept-back horns in his slicked hair, leathery bat wings half-open
behind him and a barbed tail coiled round the cane.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), slim and
elegant. Clothes: a frock coat with a standing collar. Lapels fold back from the collar to the waist as
smooth sheets (`membrane.membrane_ops`) along a rolled front edge. The front is cut away to show the
waistcoat's buttons and points, there is a pocket flap on each hip, and long swallowtail coat tails
(membranes) billow behind and end in a hem. Cuffs, fitted breeches and tall boots (`human.boot_ops`).
Head: handsome but sinister, with sharp high cheekbones over lean hollows, arched brows, a smirk lifted at
one corner, a pointed goatee, slicked-back hair, and clearly visible swept-back horns ringed at the base.
Hands: long-nailed claws (`ghoul._hand`). One holds a goblet (spreading foot, knopped stem, rounded
hollow bowl with a lip). The other rests on a cane with a knob, a collar, a finial and a ferrule. Wings:
the Bone Devil's bony wing (`bone_devil._wing`, intact, with finger bones and a thumb claw), kept
and half-folded. Tail: sweeping out from under the coat tails and coiling one and a half times round
the cane, ending in an arrowhead barb. For FDM, the collar stays closed and the finest face details are
dropped.

Base: a flat ballroom floor (`bases.bevel_base`) with an inlaid chequer of tiles set in fine joints,
alternate tiles standing a hair proud, a border band, and a dropped rose.

Engraved HP 66 (SRD 5.1 Incubus).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, OpList, Sphere, field_from_ops
from detailed.bone_devil import _cubic, _frame_z, _tube, _wing
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, boot_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.membrane import membrane_ops, polyline
from detailed.parts import bezier_tube_ops
from detailed.couatl import _Grown

META = {"name": "Incubus", "diam": 25.0, "size": "M", "height": 25.0, "color": (120, 60, 70)}
TAGS = {"category": "monster", "race": "incubus", "creature_type": "fiend", "role": "tempter",
        "weapons": ["claws", "charm"], "gear": ["goblet", "cane", "frock coat"], "armor": "none",
        "features": ["bat wings", "small horns", "tail", "noble dress"], "pose": "strolling, goblet offered"}
HEAD_TOP = None


def build(seed=1066):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.094, 0.098))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.96, "pelvis": (0.0, 0.6, Z(14.6)), "pelvis_rot": (-2, 0, 10), "chest_rot": (-6, 0, 14),
            "head_rot": (6, 0, -22), "span_mul": 0.9, "head_scale": 1.0,
            "ankle": {-1: (-1.6, -3.0, Z(1.6)), 1: (1.8, 3.2, Z(1.6))},
            "toe": {-1: (-0.15, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "hand": {-1: (-3.4, -7.2, Z(17.2)), 1: (4.4, -2.4, Z(10.8))},
            "elbow_pole": {-1: (-1.0, 0.2, -0.6), 1: (0.9, 0.5, -0.4)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=-0.5, chest_mul=0.95)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.08, bare_forearm=False)
        ops += leg_ops(J, sx, trouser=0.98)
        bb, bd = boot_ops(J, sx, cuff=True, top=0.55, ground=H)
        ops += bb
        det += bd
    hb, hd, P = head_ops(J, ears=False, hair="short", jaw=0.95)
    ops += hb
    det += hd
    hops = OpList()
    _hand(hops, J[("wrist", -1)], _n(J[("hand", -1)] - J[("elbow", -1)]), np.array([0, 0, 1.0]), s=0.95, spread=14.0, curl=40.0, talon=0.7)
    _hand(hops, J[("wrist", 1)], _n(J[("hand", 1)] - J[("elbow", 1)]), np.array([0, 0, -1.0]), s=0.95, spread=10.0, curl=60.0, talon=0.7)
    # goblet in the offered hand, cane under the other
    gc = J[("hand", -1)] + np.array([0, -0.2, 0.9])
    zv = np.array([0, 0, 1.0])
    ops += [("add", Ellipsoid(gc - zv * 0.85, (0.75, 0.75, config.fdm_pick(0.3, 0.5))), 0.05),  # spreading foot
            ("add", Cone(gc - zv * 0.7, gc + zv * 0.5, rf(0.3), rf(0.3)), 0.1),  # slender stem
            ("add", Sphere(gc - zv * 0.1, 0.42), 0.08),  # knop
            ("add", Ellipsoid(gc + zv * 1.25, (0.95, 0.95, 0.85)), 0.15)]  # rounded bowl
    ck = J[("hand", 1)] + np.array([0, 0, 0.6])
    cfoot = np.array([ck[0] + 0.8, ck[1] - 0.6, Z(0.1)])
    cax = _n(ck - cfoot)
    ops += [("add", Ellipsoid(ck + cax * 0.25, (0.72, 0.72, 0.62)), 0.1),  # knob
            ("add", Cone(ck + cax * 0.75, ck + cax * 1.15, 0.38, rf(0.28)), 0.06),  # its finial
            ("add", Torus(ck - cax * 0.35, cax, 0.42, 0.2), 0.05),  # collar under the knob
            ("add", Cone(ck, cfoot, config.r_haft(0.36), config.r_haft(0.36)), 0.05),
            ("add", Cone(cfoot, cfoot + cax * 0.9, config.r_haft(0.36) + 0.1, config.r_haft(0.36) + 0.1), 0.05)]  # ferrule
    # tail curling from under the coat
    # the tail sweeps out from under the coat tails and coils one and a half times round the cane
    cs = lambda zz: cfoot + cax * ((zz - cfoot[2]) / cax[2])  # noqa: E731
    h0, h1 = Z(7.5), Z(2.6)
    cr_ = _n(np.cross(cax, (0, 0, 1.0)))
    cu_ = np.cross(cax, cr_)
    helix = []
    for t in np.linspace(0, 1, 22):
        zz = h0 + (h1 - h0) * t
        a = 2 * math.pi * 1.5 * t
        helix.append(cs(zz) + (cr_ * math.cos(a) + cu_ * math.sin(a)) * 0.95)
    tc = [Pp((0, 1.6, -0.6)), Pp((0, 1.6, -0.6)) + np.array([0.6, 3.2, -3.0]), helix[0] + np.array([0.4, 2.6, 1.6]), helix[0]]
    tpts = [_cubic(tc, t) for t in np.linspace(0, 1, 16)] + helix[1:]
    _tube(ops, tpts, 0.65, 0.4, k=0.15, rmin=rf(0.36))
    end, td = tpts[-1], _n(tpts[-1] - tpts[-3])
    sd = _n(np.cross(td, (0, 0, 1)))
    ops += [("add", Cone(end, end + td * 1.2, 0.6, rf(0.3)), 0.06)]
    for sg in (-1, 1):
        ops.append(("add", Cone(end + td * 0.5, end - td * 0.1 + sd * sg * 0.7, 0.42, rf(0.3)), 0.05))
    # wings, half-folded
    wings = []
    t_mem = config.fdm_pick(0.7, 1.08)
    for sx in (-1, 1):
        w, _ = _wing(sx, np.zeros(3), rng, t_mem / 0.56 - 0.3, torn=False)
        wings += [(op, _Grown(p, 0.56, Pc((sx * 1.3, 1.6, 1.8)), 0.18), kk * 0.56) for op, p, kk in w]  # as large as the base rim allows
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(30.0)), h)
    f.apply_ops(ops + wings)
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    f.sub(Ellipsoid(gc + zv * 2.0, (0.52, 0.52, 0.6)), k=0.08)  # the bowl's hollow, with wine in it
    f.add(Torus(gc + zv * 1.85, (0, 0, 1), 0.72, config.fdm_pick(0.3, 0.42)), k=0.06)  # lip
    hs, Rh = J["hs"], J["Rh"]
    # ---- frock coat: body, standing collar, buttons, cuffs, flaring split tails
    f.add(Ellipsoid(Pc((0, 0.0, 0.2)), np.array([2.95, 2.15, 3.1]) * s, Rc), k=0.4)
    f.add(Cone(J["neck"] + Rc @ np.array([0, 0.3, -0.6]) * s, J["neck"] + Rc @ np.array([0, 0.5, 0.9]) * s, 1.45 * s, 1.65 * s), k=0.2)  # collar
    if not config.FDM:  # (FDM keeps the collar closed: cut open, its walls are too thin)
        f.sub(Cone(J["neck"] + Rc @ np.array([0, -0.6, -0.4]) * s, J["neck"] + Rc @ np.array([0, -1.4, 1.2]) * s, 0.9 * s, 1.4 * s), k=0.2)  # open at the front
    for j in range(5):
        tp = f.surface_point(Pc((0.35, 0, 1.4 - 0.7 * j)), _n(Rc @ np.array([0.1, -1.0, 0])), t_max=6.0)
        if tp is not None:
            f.add(Sphere(tp, rf(0.3)), k=0.03)
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        f.add(Cone(wr - ax * 1.4, wr - ax * 0.2, 0.7, 0.8), k=0.15)  # turned-back cuff
    fwd = Rc @ np.array([0, -1.0, 0])
    up = Rc @ np.array([0, 0, 1.0])
    tl = config.fdm_pick(0.34, 0.5)
    for sx in (-1, 1):
        # lapels folded back from the collar to the waist, either side of the waistcoat
        o = [Pc((sx * (0.55 + 0.75 * u), -3.0, 2.2 - 3.3 * u)) for u in np.linspace(0, 1, 5)]
        edge = []
        for q in o:
            tp = f.surface_point(q, fwd, t_max=6.0)
            if tp is None:
                tp = f.surface_point(q - fwd * 3.0, fwd, t_max=6.0)
            if tp is not None:
                edge.append(tp)
        if len(edge) >= 3:  # a smooth lapel: a sheet from the front edge out to a tapering outer edge
            A_, B_ = [], []
            for j, q in enumerate(edge):
                u = j / (len(edge) - 1)
                x_ = _n(np.cross(fwd, up)) * -sx
                A_.append(q + fwd * 0.18)
                B_.append(q + fwd * 0.12 + x_ * (1.15 * (1 - u) ** 0.8 + 0.05) - up * 0.15 * (1 - u))
            f.apply_ops(membrane_ops(polyline(A_), polyline(B_), config.fdm_pick(0.6, 1.0), nu=8, nv=2, hint=tuple(fwd), k=0.05))
            for a_, b_ in zip(A_[:-1], A_[1:]):
                f.add(Cone(a_, b_, rf(0.3), rf(0.3)), k=0.05)  # the coat's rolled front edge
        if edge:  # the notch where the lapel meets the collar
            f.add(Ellipsoid(edge[0] + fwd * 0.15 + Rc @ np.array([sx * 0.9, 0, 0.2]), (0.55, tl, 0.35), Rc), k=0.06)
        # a pocket flap on each hip
        tp = f.surface_point(Pp((sx * 1.6, -3.0, 0.0)), _n(Rp @ np.array([sx * 0.45, -1.0, 0])), t_max=6.0)
        if tp is not None:
            nv = _n(Rp @ np.array([sx * 0.45, -1.0, 0]))
            xv = _n(np.cross(Rp @ np.array([0, 0, 1.0]), nv))
            f.add(Box(tp + nv * 0.12, np.array([0.85, tl, 0.35]), tl * 0.9, np.stack([xv, nv, np.cross(xv, nv)], 1)), k=0.05)
        # long coat tails behind: swallowtail panels flaring out and back, with a hem
        t0 = Pp((sx * 0.4, 1.9, -0.2))
        t1 = Pp((sx * 2.2, 1.6, -0.2))
        b0 = np.array([t0[0] + sx * 0.6, t0[1] + 2.0, Z(5.0)])
        b1 = np.array([t1[0] + sx * 1.6, t1[1] + 1.6, Z(4.4)])
        A = polyline([t0, (t0 + b0) / 2 + np.array([0, 0.6, 0]), b0])
        B = polyline([t1, (t1 + b1) / 2 + np.array([sx * 0.4, 0.5, 0]), b1])
        f.apply_ops(membrane_ops(A, B, config.fdm_pick(0.7, 1.05), nu=6, nv=3, sag=0.25, hint=(0, 1.0, 0)))
        f.add(Cone(b0, b1, 0.4, 0.4), k=0.08)  # hem
    # cutaway: the coat's front below the waist cut back to the hips, showing the waistcoat's points
    for sx in (-1, 1):
        q = Pp((sx * 0.55, -2.4, -0.2))
        f.add(Cone(q, q + Rp @ np.array([-sx * 0.45, -0.1, -0.9]) * s, 0.4, rf(0.3)), k=0.15)  # waistcoat point
    # ---- face and horns
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    for sx in (-1, 1):  # swept-back horns, clearly visible, ridged at the base
        hp = bezier_tube_ops(P((sx * 0.85, -0.9, 1.7)), P((sx * 1.55, 0.3, 2.9)), P((sx * 1.3, 2.0, 3.0)), 0.5, rf(0.3), n=9, k=0.1)
        f.apply_ops(hp[:1] + [(o_, p_, 0.04) for o_, p_, _k in hp[1:]])
        if not config.FDM:
            f.add(Torus(P((sx * 0.95, -0.75, 1.9)), _n(Rh @ np.array([sx * 0.4, 0.6, 0.7])), 0.48, rf(0.27)), k=0.05)  # growth ring
        f.add(E((sx * 1.05, -1.85, -0.35), (0.42, 0.32, config.fdm_pick(0.22, 0.42))), k=0.08)  # sharp, high cheekbones
        if not config.FDM:
            f.sub(E((sx * 1.0, -1.55, -1.05), (0.35, 0.5, 0.42)), k=0.2)  # lean hollow under them
        if not config.FDM:
            f.add(Cone(P((sx * 0.3, -2.15, 0.55)), P((sx * 1.0, -2.05, 0.75)), 0.17 * hs, 0.15 * hs), k=0.06)  # arched brows
    if not config.FDM:  # face details finer than an FDM nozzle can lay down
        f.sub(Cone(P((-0.45, -2.25, -1.3)), P((0.5, -2.25, -1.12)), 0.08 * hs, 0.08 * hs), k=0.03)  # a smirk, one corner lifted
        f.add(E((0.0, -2.0, -2.15), (0.3, 0.25, 0.25)), k=0.15)  # pointed goatee
    if config.FDM:  # slicked-back hair as one smooth cap: separate strands crease too finely for FDM
        f.add(E((0, 0.45, 1.05), (1.7, 2.15, 1.45)), k=0.3)
    for j in range(0 if config.FDM else 6):  # slicked-back hair
        x = -1.1 + 0.44 * j
        f.apply_ops(bezier_tube_ops(P((x, -1.2, 1.7)), P((x * 1.05, 0.6, 2.3)), P((x * 0.9, 2.2, 0.8)), rf(0.38), rf(0.32), n=8, k=0.15))
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- ballroom floor: chequered tiles (alternate tiles slightly raised), a dropped rose
    # a flat ballroom floor with an inlaid chequer: every tile set in with a fine joint, alternate tiles
    # standing a hair proud of the others so the chequer reads, and a border band round the edge
    gops = []
    for i in range(-6, 7):
        for j in range(-6, 7):
            c = np.array([i * 2.2, j * 2.2, 0.0])
            if np.hypot(abs(c[0]) + 1.1, abs(c[1]) + 1.1) < R_top - 1.0:
                hgt = 0.22 if (i + j) % 2 == 0 else 0.1
                gops.append(("add", Box(np.array([c[0], c[1], H - 0.2 + hgt / 2]), np.array([1.0, 1.0, 0.2 + hgt / 2]), 0.04), 0.0))
    gops.append(("add", Torus(np.array([0, 0, H + 0.02]), (0, 0, 1.0), R_top - 1.1, config.fdm_pick(0.3, 0.5)), 0.02))  # border band
    rc = np.array([-6.0, -6.0, Z(0.5)])
    gops += [("add", Ellipsoid(rc, (0.7, 0.7, 0.55)), 0.1), ("add", Cone(rc, rc + np.array([3.0, 0.8, -0.2]), config.fdm_pick(0.3, 0.5), config.fdm_pick(0.3, 0.5)), 0.05)]
    for j in range(5):
        a = 2 * math.pi * j / 5
        gops.append(("add", Ellipsoid(rc + np.array([0.5 * math.cos(a), 0.5 * math.sin(a), 0.1]), (0.42, 0.42, 0.35)), 0.05))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base = bevel_base(D)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (horns and wings excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/incubus.py",
#  "items": [
#   {"id": "detail:incubus", "name": "Incubus", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/incubus.jpg", "hp": 66, "armor_class": 15, "challenge": 4.0, "stat_block": "Incubus (SRD 5.2)", "engraved": "HP 66",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["psychic"],
#     "environment": ["any"],
#     "features": ["bat wings", "noble dress", "small horns", "tail"],
#     "gear": ["cane", "frock coat", "goblet"],
#     "origin": ["germanic"],
#     "pose": ["strolling, goblet offered"],
#     "race": ["incubus"],
#     "resistance": ["cold", "fire", "poison", "psychic"],
#     "role": ["tempter"],
#     "weapons": ["charm", "claws"]}}
#  ]}
# ///

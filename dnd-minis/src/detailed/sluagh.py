"""Sluagh, Medium, 25 mm base: the host of the unforgiven dead in Scottish and Irish folklore (the sluagh na
marbh), restless souls that fly from the west at night in a great flock like starlings or crows, seeking the
dying. They come in through west-facing windows to carry a soul away, which is why west windows were kept shut
where someone lay ill. Here the host streams up out of the moor in a twisting column of rags, crow-spirits,
faces and reaching arms, and the foremost of them, a gaunt, winged corpse, has hooked its claws over the wall
of a ruined cottage beside the open west window.

Lead figure on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops` without its face
details), lean and stooped forward, turned to its right toward the window; it has no legs: below the waist it
is a tattered shroud that streams down into the column.
- Face: a skull-like face with deep, empty eye sockets under a heavy brow, a hollow nose, sunken cheeks and a
  gaping mouth; long lank hair blown back.
- Body: an emaciated chest with the ribs showing, a sunken belly, rags of the shroud over its shoulders.
- Wings: ragged crow wings raised behind it, each a wing bone with a fan of long primaries and secondaries
  joined by a thin vane (`membrane.membrane_ops`) with a scalloped, torn edge, some feathers broken short.
- Hands: the Ghoul's long, taloned hands; the right one hooked over the top of the cottage wall, the left
  reaching forward.
- The host: a whirling column of four twisted strands of rag, with five crow-spirits flying round it, three
  gaunt faces pressing out of it and two thin arms reaching from it.

Base (rocky): the moor, with a ruined drystone cottage wall on its right holding the open west window (stone
sill and lintel, a wooden shutter hanging open from its hinge), and rubble at the foot of the wall.

FDM: thicker vanes, feathers, strands, sill and shutter; the shutter has no plank grooves.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, rot_matrix
from detailed.canine import _n
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, solve_pose, torso_ops
from detailed.membrane import membrane_ops, polyline
from detailed.undead import Tube, spline

META = {"name": "Sluagh", "diam": 25.0, "size": "M", "height": 26.0, "color": (92, 96, 108)}
TAGS = {"category": "monster", "race": "sluagh", "creature_type": "undead", "role": "host of the dead",
        "weapons": ["claws"], "gear": ["shroud"], "armor": "none",
        "features": ["crow wings", "skull face", "emaciated", "flock of spirits", "crow spirits", "faces of the dead",
                     "west window", "ruined cottage"],
        "pose": "streaming up from the moor in a column of the host, claws hooked over a cottage wall by the west window"}
HEAD_TOP = None


def _wing(sx, root, Ry, rng, fp, rf, t_mem):
    """Ragged crow wing raised behind the shoulder: bone, a fan of feathers and a torn vane between them."""
    v = lambda x, y, z: root + Ry @ np.array([sx * x, y, z])  # noqa: E731
    el = v(2.3, 1.7, 1.9)
    wr = v(4.4, 2.5, 4.6)
    ops = [("add", Tube(spline([root, el, wr], 3), list(np.linspace(fp(0.62, 0.7), fp(0.42, 0.55), 7))), 0.25),
           ("add", Sphere(el, fp(0.55, 0.62)), 0.15), ("add", Sphere(wr, fp(0.48, 0.58)), 0.12)]
    ops.append(("add", Cone(wr, v(4.7, 1.9, 5.5), fp(0.32, 0.5), rf(0.18)), 0.06))  # alula claw
    feathers = []
    # primaries from the wrist, fanning from up to out-and-down; secondaries along the forearm, down and back
    prim = [((0.2, 0.25, 1.0), 4.3), ((0.45, 0.3, 0.9), 4.7), ((0.7, 0.4, 0.7), 4.9), ((0.9, 0.45, 0.4), 4.8),
            ((1.0, 0.5, 0.1), 4.4)]
    for d, L in prim:
        feathers.append((wr, _n(Ry @ np.array([sx * d[0], d[1], d[2]])), L))
    for t, d, L in ((0.8, (0.85, 0.6, -0.3), 4.0), (0.55, (0.7, 0.7, -0.6), 3.8), (0.3, (0.5, 0.75, -0.8), 3.5),
                    (0.05, (0.3, 0.8, -0.9), 3.1)):
        b = el + (wr - el) * t if t > 0.2 else root + (el - root) * 0.6
        feathers.append((b, _n(Ry @ np.array([sx * d[0], d[1], d[2]])), L))
    broken = set(rng.choice(len(feathers), 2, replace=False).tolist())
    lines = []
    for j, (b, d, L) in enumerate(feathers):
        L = L * (0.62 if j in broken else rng.uniform(0.88, 1.02))
        bend = Ry @ np.array([0, 0.35, 0])  # feathers sweep back a little
        pts = spline([b, b + d * L * 0.5 + bend * 0.5, b + d * L + bend], 3)
        ops.append(("add", Tube(pts, list(np.linspace(fp(0.3, 0.5), rf(fp(0.16, 0.4)), len(pts)))), 0.06))
        lines.append([b, b + d * L * 0.5 + bend * 0.5, b + d * L * 0.9 + bend * 0.95])
    for a in range(len(lines) - 1):  # the vane, torn along its trailing edge
        ops += membrane_ops(polyline(lines[a]), polyline(lines[a + 1]), t_mem, nu=6, nv=2,
                            scallop=0.22, sag=0.25, hint=Ry @ np.array([0, 1.0, 0]), k=0.04)
    ops += membrane_ops(polyline([root, el, wr]), polyline(lines[-1]), t_mem, nu=5, nv=2, scallop=0.2, sag=0.1,
                        hint=Ry @ np.array([0, 1.0, 0]), k=0.04)
    return ops


def _crow(f, c, fwd, up, s, fp, rf, flap):
    """A small crow-spirit in flight: body, head, beak, a tail fan and two raised wings of three feathers."""
    fwd, up = _n(fwd), _n(up)
    side = _n(np.cross(fwd, up))
    M = np.stack([side, fwd, up], 1)
    f.add(Ellipsoid(c, np.array([0.55, 1.15, 0.5]) * s, M), k=0.1)
    hd = c + fwd * 1.15 * s + up * 0.25 * s
    f.add(Sphere(hd, 0.46 * s), k=0.15)
    f.add(Cone(hd + fwd * 0.3 * s, hd + fwd * 1.05 * s - up * 0.12 * s, fp(0.24, 0.4) * s, rf(0.12)), k=0.05)  # beak
    for t in (-0.35, 0.0, 0.35):  # tail fan
        f.add(Cone(c - fwd * 0.8 * s, c - fwd * 1.9 * s + side * t * s, fp(0.26, 0.42), rf(fp(0.18, 0.38))), k=0.06)
    for sg in (-1, 1):
        sh = c + side * sg * 0.35 * s + fwd * 0.25 * s + up * 0.2 * s
        for j, (a, L) in enumerate(((0.0, 1.9), (0.3, 1.7), (0.6, 1.35))):
            d = _n(side * sg + up * flap - fwd * a)
            f.add(Cone(sh - fwd * 0.25 * j * s, sh - fwd * 0.25 * j * s + d * L * s, fp(0.3, 0.45), rf(fp(0.14, 0.36))), k=0.06)


def _face(f, c, out, up, s):
    """A gaunt face of the dead pressing out of the column: skull dome, deep sockets, gaping mouth."""
    out, up = _n(out), _n(up)
    side = _n(np.cross(up, out))
    M = np.stack([side, out, up], 1)
    f.add(Ellipsoid(c, np.array([0.95, 0.8, 1.15]) * s, M), k=0.35)
    f.add(Ellipsoid(c + out * 0.55 * s + up * 0.3 * s, np.array([0.85, 0.3, 0.22]) * s, M), k=0.15)  # brow
    for sg in (-1, 1):
        f.sub(Sphere(c + out * 0.85 * s + side * sg * 0.38 * s + up * 0.05 * s, 0.3 * s), k=0.08)  # sockets
    f.sub(Ellipsoid(c + out * 0.8 * s - up * 0.6 * s, np.array([0.3, 0.3, 0.38]) * s, M), k=0.1)  # gaping mouth


def _reaching_arm(f, a, b, fp, rf):
    """A thin arm of the dead reaching from the column, ending in three hooked fingers."""
    d = _n(b - a)
    f.add(Tube(spline([a, (a + b) / 2 + np.array([0, 0, 0.4]), b], 3), list(np.linspace(fp(0.5, 0.6), fp(0.36, 0.5), 7))), k=0.2)
    f.add(Sphere(b + d * 0.25, fp(0.42, 0.55)), k=0.1)
    side = _n(np.cross(d, (0, 0, 1)))
    for t in (-0.3, 0.0, 0.3):
        q = b + d * 0.5 + side * t
        f.add(Tube([q, q + d * 0.6 + side * t * 0.4, q + d * 0.9 - np.array([0, 0, 0.4])], [fp(0.2, 0.42), rf(fp(0.17, 0.4)), rf(fp(0.15, 0.38))]), k=0.05)


def build(seed=1171):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, rf = config.fdm_pick, config.r_feature
    h = config.vox(fp(0.1, 0.105))
    Z = lambda z: H + z  # noqa: E731
    G = H + 0.15
    rng = np.random.default_rng(seed)
    nz = Noise3(0.6, seed)
    yaw = -22.0
    Ry = rot_matrix(0, 0, yaw)
    pose = {"scale": 0.8, "pelvis": (1.4, 1.6, Z(11.0)), "pelvis_rot": (20, 0, yaw), "chest_rot": (12, 0, -4),
            "head_rot": (-16, 0, -10), "span_mul": 0.88, "head_scale": 1.08, "arm_mul": 1.22,
            "ankle": {-1: (0.4, 2.0, Z(4.0)), 1: (2.4, 2.0, Z(4.0))},
            "hand": {-1: (-7.9, -1.0, Z(11.6)), 1: (4.8, -5.8, Z(15.4))},
            "elbow_pole": {-1: (-0.4, 0.8, 0.6), 1: (1.0, 0.4, -0.5)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(29.5)), h)
    ops = torso_ops(J, belly=-0.5, chest_mul=0.82)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.82, bare_forearm=True)
    hb, _hd, P = head_ops(J, ears=False, hair=None, jaw=0.82)  # its own skull face below
    ops += hb
    f.apply_ops(ops)
    Rh, hs = J["Rh"], J["hs"]
    up_h, fwd_h = Rh @ np.array([0, 0, 1.0]), Rh @ np.array([0, -1.0, 0])
    # ---- skull face: deep empty sockets, hollow nose, sunken cheeks, gaping mouth
    f.add(Ellipsoid(P((0, -1.98, 0.5)), np.array([1.35, 0.42, 0.34]) * hs, Rh), k=0.25)  # heavy brow
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.68, -2.2, -0.1)), 0.5 * hs), k=0.1)  # deep, empty sockets
        f.sub(Sphere(P((sx * 1.2, -1.75, -1.05)), 0.5 * hs), k=0.2)  # sunken cheeks
        f.add(Ellipsoid(P((sx * 1.0, -1.8, -0.55)), np.array([0.42, 0.36, 0.28]) * hs, Rh), k=0.12)  # cheekbones
    f.sub(Ellipsoid(P((0, -2.3, -0.75)), np.array([0.28, 0.25, 0.34]) * hs, Rh), k=0.06)  # hollow nose
    f.sub(Ellipsoid(P((0, -2.15, -1.75)), np.array([0.62, 0.45, 0.6]) * hs, Rh), k=0.1)  # gaping mouth
    for sx in (-0.45, -0.15, 0.15, 0.45):  # a few long teeth at the top of the mouth
        b = P((sx, -2.2, -1.3))
        f.add(Cone(b, b - up_h * 0.42 * hs + fwd_h * 0.05, rf(fp(0.13, 0.25) * hs), rf(0.08)), k=0.03)
    # ---- lank hair blown back from the crown
    for j in range(9):
        a = math.pi * (0.1 + 0.8 * j / 8)
        r0 = P((math.cos(a) * 1.6, 0.4 + math.sin(a) * 0.6, 1.4 - 0.3 * abs(math.cos(a))))
        back = Ry @ np.array([math.cos(a) * 0.6, 3.2 + rng.uniform(0, 1.2), -1.4 - rng.uniform(0, 1.0)])
        Q = spline([r0, r0 + back * 0.45 + np.array([0, 0, 0.45]), r0 + back], 3)
        f.add(Displace(Tube(Q, list(np.linspace(fp(0.42, 0.52), rf(fp(0.24, 0.42)), len(Q)))),
                       lambda X, Y, Z: 0.05 * nz(X * 2.5, Y * 2.5, Z * 2.5), 0.06), k=0.15)
    f.add(Ellipsoid(P((0, 0.5, 0.7)), np.array([2.0, 2.2, 1.9]) * hs, Rh), k=0.3)  # hair cap
    # ---- emaciated chest: ribs showing, sunken belly
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    for z in (-1.9, -1.1, -0.3):
        arc = [Pc((math.sin(t) * 2.75, -math.cos(t) * 1.95 + 0.05, z - 0.25 * abs(math.sin(t)))) for t in np.linspace(-1.1, -0.2, 4)]
        f.sub(Tube(arc, [0.2 * s] * 4), k=0.08)
        arc = [Pc((math.sin(t) * 2.75, -math.cos(t) * 1.95 + 0.05, z - 0.25 * abs(math.sin(t)))) for t in np.linspace(0.2, 1.1, 4)]
        f.sub(Tube(arc, [0.2 * s] * 4), k=0.08)
    f.sub(Tube([Pc((0, -2.0, -0.4)), Pc((0, -1.9, -2.4))], [0.22 * s] * 2), k=0.1)  # breastbone hollow
    # ---- shroud rags over the shoulders
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        for t, (dx, dy) in enumerate(((0.3, -1.0), (0.6, 0.0), (0.2, 1.1))):
            a0 = sh + Rc @ np.array([-sx * 0.6, dy * 0.6, 0.9]) * s
            a1 = sh + Ry @ np.array([sx * dx, dy * 0.8 + 0.6, -3.2 - 0.6 * t])
            f.add(Displace(Cone(a0, a1, 0.9, 0.42), lambda X, Y, Z: 0.06 * nz(X, Y, Z), 0.08), k=0.35)
    # ---- the shroud below the waist, streaming down into the column
    pel = J["pelvis"]
    col_top = pel + np.array([0.4, 1.4, -2.6])
    col_bot = np.array([3.0, 4.2, G - 0.3])
    for j in range(11):
        a = 2 * math.pi * j / 11
        d = Ry @ np.array([math.cos(a), math.sin(a), 0])
        top = pel + d * 1.9 + np.array([0, 0, 1.4])
        bot = col_top + d * 1.2 + np.array([0, 0, -1.8 - rng.uniform(0, 1.6)])
        f.add(Displace(Cone(top, bot, 1.05, 0.55), lambda X, Y, Z: 0.07 * nz(X, Y, Z), 0.1), k=0.5)
    for j in range(7):  # torn rag ends of the shroud fluttering back in the wind of the flight
        a = math.radians(-30 + 240 * j / 6)
        d = Ry @ np.array([math.cos(a), abs(math.sin(a)) * 0.6 + 0.5, 0])
        q0 = pel + d * 1.6 + np.array([0, 0, -1.0 - 0.5 * (j % 3)])
        L = 3.0 + rng.uniform(0, 1.4)
        q2 = q0 + _n(d + Ry @ np.array([0, 1.2, -0.2])) * L
        Q = spline([q0, (q0 + q2) / 2 + np.array([0, 0, 0.5 * (-1) ** j]), q2], 3)
        f.add(Displace(Tube(Q, list(np.linspace(fp(0.7, 0.8), rf(fp(0.22, 0.42)), len(Q)))),
                       lambda X, Y, Z: 0.06 * nz(X * 2, Y * 2, Z * 2), 0.08), k=0.25)
    # ---- the host: a whirling column of twisted rag strands rising out of the moor
    def axis(t):
        return col_bot + (col_top - col_bot) * t + np.array([0.9 * math.sin(math.pi * t), -0.5 * math.sin(math.pi * t), 0])
    f.add(Displace(Tube([axis(t) for t in np.linspace(0, 1, 9)], list(np.linspace(1.5, 1.15, 9))),
                   lambda X, Y, Z: 0.12 * nz(X * 1.5, Y * 1.5, Z * 1.5), 0.15), k=0.4)  # core
    for j in range(4):
        pts, rs = [], []
        for t in np.linspace(0, 1, 16):
            ang = 2 * math.pi * (j / 4 + 1.1 * t)
            rad = 2.6 - 1.4 * t + 0.6 * t * t
            pts.append(axis(t) + np.array([math.cos(ang) * rad, math.sin(ang) * rad, 0]))
            rs.append(fp(0.8, 0.85) - 0.25 * t)
        f.add(Displace(Tube(pts, rs), lambda X, Y, Z: 0.08 * nz(X * 2, Y * 2, Z * 2), 0.1), k=0.3)
    f.add(Ellipsoid(col_bot + np.array([0, 0, 0.4]), (3.0, 3.0, 1.0)), k=0.6)  # swirl of rags where it leaves the ground
    # five crow-spirits flying round the column
    for j, (t, ang) in enumerate(((0.12, 200), (0.3, 320), (0.5, 80), (0.66, 170), (0.85, 280))):
        a = math.radians(ang)
        rad = 2.6 - 1.4 * t + 0.6 * t * t
        c = axis(t) + np.array([math.cos(a), math.sin(a), 0]) * (rad + 1.4)
        tang = np.array([-math.sin(a), math.cos(a), 0.35])  # flying round and upward with the whirl
        _crow(f, c, tang, (0, 0, 1.0), 1.3, fp, rf, flap=0.6 + 0.4 * (j % 2))
    # three faces of the dead pressing out of the column
    for t, ang in ((0.22, 260), (0.45, 20), (0.7, 120)):
        a = math.radians(ang)
        out = np.array([math.cos(a), math.sin(a), 0.1])
        _face(f, axis(t) + out * 1.3, out, (0, 0, 1.0), 1.0)
    # two thin arms reaching out of it
    for t, ang, L in ((0.35, 150, 3.6), (0.58, 300, 3.2)):
        a = math.radians(ang)
        out = np.array([math.cos(a), math.sin(a), 0.25])
        b0 = axis(t) + out * 1.0
        _reaching_arm(f, b0, b0 + _n(out) * L, fp, rf)
    # ---- ragged crow wings
    t_mem = fp(0.6, 1.25)
    wops = []
    for sx in (-1, 1):
        wops += _wing(sx, J["chest"] + Rc @ (np.array([sx * 1.4, 1.7, 1.3]) * s), Ry, rng, fp, rf, t_mem)
    f.apply_ops(wops)
    # ---- the ruined cottage wall with the open west window (its outside faces +x, toward the host)
    wx, wt = -8.6, 1.0  # wall centre line and half thickness
    win_y, win_z = (-3.0, 0.4), (Z(4.9), Z(8.5))
    top_of = lambda y: Z(10.4) - 1.6 * max(0.0, (y - 1.8) / 2.5) - 1.2 * max(0.0, (-4.2 - y) / 2.0)  # noqa: E731
    for ci, z0 in enumerate(np.arange(G - 0.4, Z(11.2), 1.3)):
        y = -6.6 + (0.9 if ci % 2 else 0.0)
        while y < 4.4:
            ln = rng.uniform(1.6, 2.4)
            yc, zc = y + ln / 2, z0 + 0.6
            inside_win = win_y[0] - 0.2 < yc < win_y[1] + 0.2 and win_z[0] - 0.3 < zc < win_z[1] + 0.3
            if zc < top_of(yc) and not inside_win and math.hypot(wx, yc) < R_top + 0.5:
                e = (wt + rng.uniform(-0.08, 0.1), ln / 2 - 0.08, 0.6)
                f.add(Displace(Box((wx + rng.uniform(-0.1, 0.1), yc, zc), e, 0.25),
                               lambda X, Y, Z: 0.07 * nz(X * 3, Y * 3, Z * 3), 0.08), k=0.05)
                f.add(Box((wx, yc, zc), (wt - fp(0.25, 0.18), ln / 2 + 0.12, 0.72), 0.1), k=0.02)  # mortar core: seams stay shallow
            y += ln
    f.add(Box((wx, (win_y[0] + win_y[1]) / 2, Z(2.0)), (wt * 0.95, 5.0, 2.0), 0.3), k=0.1)  # solid footing behind the courses
    for yj in (win_y[0] - 0.45, win_y[1] + 0.45):  # dressed jamb stones
        f.add(Box((wx, yj, (win_z[0] + win_z[1]) / 2), (wt + 0.12, 0.55, (win_z[1] - win_z[0]) / 2 + 0.2), 0.2), k=0.05)
    f.add(Box((wx + 0.4, (win_y[0] + win_y[1]) / 2, win_z[0] - 0.3), (wt + 0.55, 2.4, fp(0.32, 0.55)), 0.15), k=0.05)  # sill
    f.add(Box((wx, (win_y[0] + win_y[1]) / 2, win_z[1] + 0.45), (wt + 0.15, 2.6, 0.5), 0.2), k=0.05)  # lintel
    # the shutter, hanging open on its hinge at the window's back jamb, swung out toward the host
    ha = math.radians(55)
    hinge = np.array([wx + wt + 0.1, win_y[1] + 0.1, 0])
    dirn = np.array([math.sin(ha), -math.cos(ha), 0])
    sh_w, sh_t = 3.2, fp(0.6, 1.2)
    Rs = rot_matrix(0, 0, math.degrees(math.atan2(dirn[1], dirn[0])))
    sc = hinge + dirn * sh_w / 2
    f.add(Box((sc[0], sc[1], (win_z[0] + win_z[1]) / 2), (sh_w / 2, sh_t / 2, 1.75), 0.12, Rs), k=0.05)
    for zz in (win_z[0] + 0.6, win_z[1] - 0.6):  # ledges and iron hinge straps
        f.add(Box((sc[0], sc[1], zz), (sh_w / 2 - 0.1, sh_t / 2 + 0.22, fp(0.28, 0.5)), 0.1, Rs), k=0.03)
        f.add(Box((hinge[0], hinge[1], zz), (0.35, 0.35, 0.3), 0.1), k=0.05)
    nrm = np.array([-dirn[1], dirn[0], 0])
    for k_ in ((-1, 0, 1) if not config.FDM else ()):  # plank joints, grooved into both faces (resin only)
        for sg in (-1, 1):
            q = sc + dirn * k_ * 0.8 + nrm * sg * sh_t / 2
            f.sub(Box((q[0], q[1], (win_z[0] + win_z[1]) / 2), (0.08, 0.14, 1.5), 0.0, Rs), k=0.02)
    # rubble at the wall foot and a few moor stones
    for (x, y, r) in ((-6.6, -5.0, 1.0), (-6.4, 3.0, 0.95), (-7.0, 1.6, 0.8), (6.8, -5.8, 1.2), (7.6, 3.8, 1.0)):
        f.add(Displace(Ellipsoid((x, y, G + 0.15), (r, r * 0.85, r * 0.6)), lambda X, Y, Z: 0.1 * r * nz(X * 2, Y * 2, Z * 2), 0.15), k=0.2)
    # ---- the hands: right hooked over the wall top beside the window, left reaching forward
    for sx, palm in ((-1, np.array([0.0, 0.0, -1.0])), (1, np.array([0.0, -0.4, -1.0]))):
        ho = OpList()
        _hand(ho, J[("wrist", sx)], J[("hand", sx)] - J[("elbow", sx)], palm, s=0.7, spread=14.0,
              curl=50.0 if sx < 0 else 26.0, talon=1.0)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    HEAD_TOP = float(J["crown"][2] - H)
    # ---- clip to the base
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        keep = [q for q in parts if q.volume() > 1.0 and q.bounding_box()[2] < H]
        m = keep[0]
        for q in keep[1:]:
            m = m + q
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the raised wings above the base top."""
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sluagh.py",
#  "items": [
#   {"id": "detail:sluagh", "name": "Sluagh", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/sluagh.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["grassland", "hills", "ruins", "shadowfell"],
#     "features": ["crow spirits", "crow wings", "emaciated", "faces of the dead", "flock of spirits", "ruined cottage", "skull face", "west window"],
#     "gear": ["shroud"],
#     "origin": ["irish", "scottish"],
#     "pose": ["streaming up from the moor in a column of the host, claws hooked over a cottage wall by the west window"],
#     "race": ["sluagh"],
#     "role": ["host of the dead"],
#     "weapons": ["claws"]}}
#  ]}
# ///

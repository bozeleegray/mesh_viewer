"""Flying Sword (new monster), Small, 25 mm base: an animated longsword in mid-slash over a wizard's
rune circle, guarding a tower vault. A sword cannot stand by itself, so the magic that moves it is
given form: a spiral ribbon of arcane force rising out of the rune circle and winding up to the
cross-guard.

Sword (`arms.longsword`): an 18 mm fullered blade (fuller on resin) cutting down and forward, its
point low at the front, with a ricasso block, a cross-guard with quillons flaring toward the blade
and knobbed ends, an écusson, a wrapped grip and a wheel pommel set with a cabochon gem in each face;
an inscription down the fuller and engraved grooves round the quillons (resin). A cord sword-knot
loops round the grip below the pommel and ends in a bound tassel with five thick hanging cords.

Magic: two flat ribbons of force spiral up from the centre of the circle, twisting and narrowing as
they wind, embossed with rune glyphs (resin) and shedding motes off their edges, and close round the
guard. The slash trail is a narrower ribbon peeling off the point, sweeping back along the arc it has
just cut and twisting round to rejoin the spiral, so it reads as motion and is held at both ends.

Base (flagstone, a vault floor): a smooth inlaid disc with two engraved rings and twelve raised,
glowing glyphs between them, a raised boss where the ribbons rise, and a blistered scorched ring burnt
round the circle; an empty leather scabbard (chape, locket, bands, centre seam) cast aside with its
belt frog and strap trailing to a buckle; a broken round shield split in two; scattered coins.

Engraved HP 17 (SRD 5.1 Flying Sword).

Conventions: millimetres, Z up, the sword cuts toward -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, field_from_ops, rot_matrix
from detailed.arms import longsword
from detailed.canine import _n
from detailed.folk import Torus
from detailed.imp import _Cyl
from detailed.membrane import membrane_ops, polyline

META = {"name": "Flying Sword", "diam": 25.0, "size": "M", "height": 28.0, "color": (170, 172, 178)}
TAGS = {"category": "monster", "race": "flying sword", "creature_type": "construct", "role": "guardian",
        "weapons": ["longsword"], "gear": ["scabbard", "sword knot", "coins"], "armor": "none",
        "features": ["animated object", "arcane ribbon", "rune circle", "hovering"],
        "pose": "mid-slash"}
BLADE = 18.0
GRIP = 3.4


def build(seed=17):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.08, 0.09))
    rh = config.r_haft
    ax = _n((-0.42, 0.3, 0.86))  # from the point back toward the guard
    flat = np.array([0.55, 0.8, 0.0])
    g = np.array([-1.6, 1.6, H + 21.5])
    tip = g - ax * BLADE
    nn = _n(flat - ax * (flat @ ax))
    wd = np.cross(nn, ax)
    pommel = g + ax * (1.6 + GRIP + 1.0)
    ops = [("add", Sphere(tip + ax * 0.5, 0.2), 0.0), ("add", Sphere(pommel, 0.2), 0.0)]  # grid anchors (inside the sword)
    # ---- arcane ribbon: two strands spiralling up from the circle centre to the guard
    c0 = np.array([0.4, 2.4, H + 0.9])
    strands = []
    for j in range(2):
        P = []
        for t in np.linspace(0, 1, 90):
            c = c0 + (g - c0) * t
            rr = 3.4 * (1 - t) ** 0.8 + 0.25
            a = math.pi * j + 3.4 * math.pi * t
            P.append(c + np.array([rr * math.cos(a), rr * math.sin(a), 0.0]))
        strands.append(np.array(P))
        ops.append(("add", Sphere(P[0], config.fdm_pick(0.75, 0.9)), 0.2))  # root of the strand in the boss
    for sx, sy in ((1, 1), (-1, 1), (1, -1), (-1, -1)):  # grid anchors round the ribbons
        ops.append(("add", Sphere(c0 + np.array([sx * 4.4, sy * 4.4, 0.0]), 0.1), 0.0))
    ops.append(("add", Sphere(g + ax * 0.3, 0.9), 0.4))  # the strands close round the guard
    nn0 = _n(flat - ax * (flat @ ax))
    for sg in (-1, 1):  # grid anchors for the slash trail, swept either way about the guard
        v = -ax * BLADE
        sw = v * math.cos(0.55) + np.cross(nn0, v) * math.sin(0.55) * sg + nn0 * (nn0 @ v) * (1 - math.cos(0.7))
        ops.append(("add", Sphere(g + sw, 0.1), 0.0))
    f = field_from_ops(ops, h, pad=1.6)
    # ---- the two strands as flat ribbons of force, twisting as they wind, embossed with runes (resin)
    # and shedding motes off their edges
    rng = np.random.default_rng(seed)
    tr = config.fdm_pick(0.72, 1.0)
    for j, P in enumerate(strands):
        A_, B_, frames = [], [], []
        n = len(P)
        for i in range(n):
            t = i / (n - 1)
            tg = _n(P[min(i + 1, n - 1)] - P[max(i - 1, 0)])
            rad = P[i] - (c0 + (g - c0) * t)
            rad = _n(rad - tg * (rad @ tg)) if np.linalg.norm(rad) > 1e-3 else _n(np.cross(tg, (0, 0, 1.0)))
            bn = np.cross(tg, rad)
            tw = 2.6 * math.pi * t + j * 0.8  # the ribbon twists about its own line as it climbs
            wv = rad * math.cos(tw) + bn * math.sin(tw)
            hw = config.fdm_pick(0.85, 1.05) * (1.0 - 0.4 * t)
            A_.append(P[i] - wv * hw)
            B_.append(P[i] + wv * hw)
            frames.append((tg, wv, np.cross(tg, wv), hw))
        f.apply_ops(membrane_ops(polyline(A_), polyline(B_), tr * (1.0 - 0.15 * np.linspace(0, 1, 2)[0]), nu=120, nv=1, hint=(0, 0, 1.0), k=0.05))
        for i in range(6, n - 8, 7):
            tg, wv, nv_, hw = frames[i]
            if not config.FDM:  # rune glyphs raised on both faces
                for sg in (-1, 1):
                    q = P[i] + nv_ * sg * (tr * 0.5 - 0.04)
                    M = np.stack([tg, wv, nv_], 1)
                    kind = (i // 7 + j) % 3
                    if kind == 0:
                        f.add(Box(q, np.array([0.11, hw * 0.5, 0.11]), 0.05, M), k=0.03)
                        f.add(Box(q + tg * 0.22, np.array([0.2, 0.1, 0.11]), 0.05, M), k=0.03)
                    elif kind == 1:
                        f.add(Box(q, np.array([0.24, 0.1, 0.11]), 0.05, M @ rot_matrix(0, 0, 35)), k=0.03)
                        f.add(Box(q, np.array([0.24, 0.1, 0.11]), 0.05, M @ rot_matrix(0, 0, -35)), k=0.03)
                    else:
                        f.add(Sphere(q, 0.17), k=0.03)
            if i % 14 == 6 and 0.1 < i / n < 0.85:  # a mote spinning off the outer edge, trailing a spark
                e = P[i] + wv * hw * rng.choice([-1, 1])
                out = _n(e - P[i])
                m = e + out * 0.45 - tg * 0.2
                f.add(Cone(e, m, config.fdm_pick(0.28, 0.45), config.fdm_pick(0.3, 0.45)), k=0.05)
                f.add(Sphere(m, config.fdm_pick(0.36, 0.5)), k=0.04)
    # ---- the sword
    # the blade is most of the figure: a sturdier resin blade (0.9 mm, 0.45 mm edges; FDM unchanged)
    tb = config.fdm_pick(0.9, 1.15)
    gc0, gc, pc = longsword(f, tip, ax, flat, blade=BLADE, grip=GRIP, t=tb, te=config.fdm_pick(0.45, 0.75))
    if not config.FDM:
        # an inscription in the fuller: a run of small raised letters down each face
        for sg in (-1, 1):
            for i, u in enumerate(np.linspace(0.8, BLADE * 0.56, 16)):
                q = gc0 - ax * u + nn * sg * (tb * 0.5 - 0.05)
                M = np.stack([wd, ax, nn], 1)
                if i % 3 == 2:
                    continue  # word gaps
                f.add(Box(q, np.array([0.1, 0.18, 0.1]), 0.05, M @ rot_matrix(0, 0, 25 * ((i % 2) * 2 - 1))), k=0.03)
        # engraved guard: grooves round the quillons and a lozenge cut into the écusson
        for x in (-2.2, -1.8, 1.8, 2.2):
            q = gc0 + ax * 0.55 + wd * x - ax * 0.08 * x * x
            f.sub(Torus(q, wd, 0.36, 0.06), k=0.01)
    for sg in (-1, 1):  # a cabochon gem set in each face of the pommel
        f.add(Torus(pc + nn * sg * 0.45, nn, 0.42, config.fdm_pick(0.1, 0.16)), k=0.02)
        f.add(Ellipsoid(pc + nn * sg * 0.5, (0.38, 0.38, 0.22), np.stack([wd, ax, nn], 1)), k=0.02)
    # ---- slash trail: separated speed lines sweeping back from the point along its arc
    def swing(v, a):
        return v * math.cos(a) + np.cross(nn, v) * math.sin(a) + nn * (nn @ v) * (1 - math.cos(a))
    sgn = 1 if swing(tip - g, 0.3)[2] > (tip - g)[2] else -1
    # the slash trail: a narrow ribbon of force peeling off the point, sweeping back along the arc the
    # point has just cut, and twisting round to rejoin the spiral (so it reads as motion and is held at
    # both ends)
    P1 = g + swing(-ax * (BLADE - 1.2), sgn * 0.3)
    allp = np.concatenate(strands)
    Q = allp[np.argmin(np.linalg.norm(allp - P1, axis=1) + 4.0 * (allp[:, 2] < P1[2] - 4.0))]
    t0 = tip + ax * 0.4
    ctrl = [t0, g + swing(-ax * (BLADE - 0.4), sgn * 0.15), P1, (P1 + Q) / 2 + np.array([0, 0, 1.2]), Q]
    cl = []
    for i in range(len(ctrl) - 1):  # Catmull-Rom through the control points
        p0, p1, p2, p3 = ctrl[max(i - 1, 0)], ctrl[i], ctrl[i + 1], ctrl[min(i + 2, len(ctrl) - 1)]
        for u in np.linspace(0, 1, 12, endpoint=False):
            cl.append(0.5 * ((2 * p1) + (-p0 + p2) * u + (2 * p0 - 5 * p1 + 4 * p2 - p3) * u * u + (-p0 + 3 * p1 - 3 * p2 + p3) * u ** 3))
    cl.append(Q)
    A_, B_ = [], []
    for i, q in enumerate(cl):
        t = i / (len(cl) - 1)
        tg = _n(cl[min(i + 1, len(cl) - 1)] - cl[max(i - 1, 0)])
        base_w = _n(np.cross(tg, nn)) if abs(tg @ nn) < 0.95 else _n(np.cross(tg, ax))
        tw = 1.6 * math.pi * t
        wv = base_w * math.cos(tw) + np.cross(tg, base_w) * math.sin(tw)
        hw = config.fdm_pick(0.3, 0.55) + config.fdm_pick(0.45, 0.4) * math.sin(math.pi * min(t * 1.4, 1.0) / 2)
        A_.append(q - wv * hw)
        B_.append(q + wv * hw)
    f.apply_ops(membrane_ops(polyline(A_), polyline(B_), tr, nu=70, nv=1, hint=(0, 0, 1.0), k=0.05))
    f.add(Sphere(t0, config.fdm_pick(0.4, 0.55)), k=0.1)  # where the trail leaves the point
    # sword knot: a cord loop round the grip below the pommel and a hanging tassel
    rc = config.fdm_pick(0.32, 0.5)
    kc = gc + ax * (GRIP * 0.38)
    loop = [kc + 0.62 * (math.cos(a) * wd + math.sin(a) * nn) for a in np.linspace(0, 2 * math.pi, 13)]
    for p0, p1 in zip(loop[:-1], loop[1:]):
        f.add(Cone(p0, p1, rc), k=0.05)
    hang = loop[3]
    cord = [hang, hang + np.array([0.3, 0.2, -1.2]), hang + np.array([0.5, 0.5, -2.4])]
    for p0, p1 in zip(cord[:-1], cord[1:]):
        f.add(Cone(p0, p1, rc), k=0.08)
    tq = cord[-1]
    f.add(Sphere(tq, 0.55), k=0.1)  # tassel head
    f.add(Cone(tq - (0, 0, 0.3), tq - (0, 0, 1.2), 0.55, 0.62), k=0.15)  # tassel skirt, shortened
    f.add(Torus(tq - (0, 0, 0.5), (0, 0, 1.0), 0.55, config.fdm_pick(0.14, 0.2)), k=0.03)  # binding
    for a in np.linspace(0, 2 * math.pi, 5, endpoint=False):  # a few thick cords hanging below
        d = np.array([math.cos(a), math.sin(a), 0.0])
        q0 = tq - (0, 0, 1.0) + d * 0.3
        f.add(Cone(q0, q0 + d * 0.25 - (0, 0, 1.6 + 0.2 * math.sin(3 * a)), config.fdm_pick(0.34, 0.42), config.fdm_pick(0.32, 0.4)), k=0.06)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    # ---- floor: inlaid rune disc, boss, cast-aside scabbard, coins
    T = H + 0.1
    rng = np.random.default_rng(seed + 9)
    gops = [("add", _Cyl(np.array([0.4, 2.4, T + 0.15]), np.array([0, 0, 1.0]), 7.6, 0.4, 0.25), 0.0),
            ("add", Cone((0.4, 2.4, T + 0.3), (0.4, 2.4, T + 1.3), 2.0, 1.0), 0.4)]  # boss
    for r in (5.4, 6.9):
        pts = [np.array([0.4 + r * math.cos(a), 2.4 + r * math.sin(a), T + 0.62]) for a in np.linspace(0, 2 * math.pi, 41)]
        for p0, p1 in zip(pts[:-1], pts[1:]):
            gops.append(("sub", Cone(p0, p1, config.fdm_pick(0.2, 0.3)), 0.03))
    for i in range(12):
        a = 2 * math.pi * i / 12
        d = np.array([math.cos(a), math.sin(a), 0.0])
        e = np.array([-math.sin(a), math.cos(a), 0.0])
        b = np.array([0.4, 2.4, T + 0.62]) + d * 6.15
        shape = i % 3
        b = b - np.array([0, 0, 0.12])  # glyphs raised, glowing, above the inlay
        rg = config.fdm_pick(0.2, 0.3)
        if shape == 0:  # staff with a crossbar
            gops.append(("add", Cone(b - d * 0.45, b + d * 0.45, rg), 0.02))
            gops.append(("add", Cone(b + d * 0.15 - e * 0.3, b + d * 0.15 + e * 0.3, rg * 0.9), 0.02))
        elif shape == 1:  # chevron
            gops.append(("add", Cone(b - d * 0.4 - e * 0.35, b + d * 0.3, rg), 0.02))
            gops.append(("add", Cone(b - d * 0.4 + e * 0.35, b + d * 0.3, rg), 0.02))
        else:  # ringed dot
            gops.append(("add", Sphere(b, rg * 1.2), 0.02))
            gops.append(("add", Torus(b - np.array([0, 0, 0.05]), np.array([0, 0, 1.0]), 0.42, rg * 0.6), 0.02))
    # a scorched ring burnt round the circle: a crazed, blistered band just outside the inlay
    for a in np.linspace(0, 2 * math.pi, 46, endpoint=False):
        rr = 8.25 + rng.uniform(-0.3, 0.3)
        q = np.array([0.4 + rr * math.cos(a), 2.4 + rr * math.sin(a), T - 0.05])
        if 0.4 + rr * math.cos(a) and np.hypot(q[0], q[1]) < R_top - 1.2:
            gops.append(("add", Ellipsoid(q, (0.55, 0.4, 0.22 + rng.uniform(0, 0.08)), rot_matrix(0, 0, math.degrees(a) + 90)), 0.15))
    # scabbard: a flattened tapering sheath with a chape and a locket, lying at the front left
    s0, s1 = np.array([5.0, -8.6, T + 0.55]), np.array([-6.0, -5.2, T + 0.45])
    sd = _n(s1 - s0)
    gops.append(("add", Ellipsoid((s0 + s1) / 2, (np.linalg.norm(s1 - s0) / 2 + 0.3, 0.95, 0.6), _frame3((0, 0, 1.0), sd)), 0.0))
    gops.append(("add", Ellipsoid(s1 + sd * 0.1, (0.9, 0.85, 0.6), _frame3((0, 0, 1.0), sd)), 0.15))  # chape
    gops.append(("add", Ellipsoid(s0 + sd * 1.0, (0.7, 1.15, 0.75), _frame3((0, 0, 1.0), sd)), 0.1))  # locket
    gops.append(("sub", Ellipsoid(s0 - sd * 0.25 + (0, 0, 0.15), (0.6, 0.65, 0.25), _frame3((0, 0, 1.0), sd)), 0.05))  # mouth
    for u in (0.2, 0.8):  # throat and middle bands so it reads as a leather sheath, not a bone
        q = s0 + (s1 - s0) * u
        gops.append(("add", Ellipsoid(q, (0.28, 1.05, 0.68), _frame3((0, 0, 1.0), sd)), 0.05))
    gops.append(("add", Ellipsoid((s0 + s1) / 2 + (0, 0, 0.45), (np.linalg.norm(s1 - s0) / 2 - 0.6, 0.18, 0.2), _frame3((0, 0, 1.0), sd)), 0.05))  # centre seam
    # belt frog: a loop round the sheath below the locket, its strap trailing on the floor to a buckle
    fc = s0 + sd * 2.4
    side = _n(np.cross((0, 0, 1.0), sd))
    gops.append(("add", Ellipsoid(fc, (0.5, 1.12, 0.78), _frame3((0, 0, 1.0), sd)), 0.04))
    st = [fc + side * 1.0 + (0, 0, -0.2), fc + side * 2.2 + sd * 0.6 + (0, 0, -0.35), fc + side * 3.0 + sd * 1.6 + (0, 0, -0.38)]
    for p0, p1 in zip(st[:-1], st[1:]):
        d_ = _n(p1 - p0)
        gops.append(("add", Box((p0 + p1) / 2, np.array([np.linalg.norm(p1 - p0) / 2 + 0.1, 0.42, config.fdm_pick(0.3, 0.32)]), 0.05, _frame3((0, 0, 1.0), d_)), 0.05))
    bq = st[-1] + _n(st[-1] - st[-2]) * 0.5
    bd = _n(st[-1] - st[-2])
    rb = config.fdm_pick(0.3, 0.32)
    corners = [bq + bd * x + np.cross((0, 0, 1.0), bd) * y for x, y in ((-0.45, -0.6), (0.45, -0.6), (0.45, 0.6), (-0.45, 0.6))]
    for c_a, c_b in zip(corners, corners[1:] + corners[:1]):
        gops.append(("add", Cone(c_a + (0, 0, 0.05), c_b + (0, 0, 0.05), rb), 0.03))  # buckle frame
    gops.append(("add", Cone(bq - bd * 0.45 + (0, 0, 0.05), bq + bd * 0.3 + (0, 0, 0.12), rb * 0.9), 0.03))  # tongue
    # a broken round shield lying behind the circle, split into two pieces, its boss on the larger one
    sc = np.array([-7.0, 6.6, T])
    for piece, (a0, a1, off) in enumerate(((0.0, 4.0, (0.0, 0.0)), (4.15, 6.1, (-0.5, 0.5)))):
        for a in np.linspace(a0, a1, 9):
            q = sc + np.array([off[0], off[1], 0.0]) + np.array([math.cos(a), math.sin(a), 0.0]) * 1.4
            gops.append(("add", Ellipsoid(q, (1.5, 1.5, 0.35)), 0.25))
    gops.append(("sub", Box(sc + np.array([-1.0, 1.3, 0.3]), np.array([0.12, 2.0, 1.0]), 0.03, rot_matrix(0, 0, 25)), 0.04))  # the split
    gops.append(("add", Sphere(sc + np.array([0.2, -0.2, 0.25]), 0.75), 0.15))  # boss
    gops.append(("add", Torus(sc + np.array([0.2, -0.2, 0.25]), np.array([0, 0, 1.0]), 2.85, config.fdm_pick(0.18, 0.25)), 0.05))  # rim
    ct = config.fdm_pick(0.3, 0.5)
    for (x, y) in ((-8.4, 3.0), (-7.2, 4.4), (8.6, 5.6), (7.4, -1.8)):
        gops.append(("add", _Cyl(np.array([x, y, T + ct]), np.array([0, 0, 1.0]), 0.85, ct, 0.06), 0.03))
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + gf.to_manifold() + m_body


def _frame3(n, a):
    """Rotation whose local z is n and local x is a projected perpendicular to n."""
    n = _n(n)
    a = np.asarray(a, float)
    x = _n(a - n * (a @ n))
    return np.stack([x, np.cross(n, x), n], 1)


def measure_height(m):
    """Top of the pommel above the base top."""
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/flying_sword.py",
#  "items": [
#   {"id": "detail:flying_sword", "name": "Flying Sword", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/flying_sword.jpg", "hp": 17, "armor_class": 17, "challenge": 0.25, "stat_block": "Flying Sword (SRD 5.1)", "engraved": "HP 17",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["slashing"],
#     "environment": ["laboratory", "ruins"],
#     "features": ["animated object", "arcane ribbon", "hovering", "rune circle"],
#     "gear": ["coins", "scabbard", "sword knot"],
#     "immunity": ["poison", "psychic"],
#     "pose": ["mid-slash"],
#     "race": ["flying sword"],
#     "role": ["guardian"],
#     "weapons": ["longsword"]}}
#  ]}
# ///

"""Air Elemental (new monster, #661), Large, 50 mm base. A living whirlwind: a funnel of wind that
rises from a skirt of whirling dust, narrow at the ground and widening upward, leaning a little
forward and to its left. Seven wind bands spiral up its surface, twisting faster near the ground.
The open crown is hollowed into the calm eye of the storm. A face shows in the front of the funnel:
deep-set eye hollows under a heavy brow of wind and a wide howling mouth, with the bands parting
round it. Two gust arms curl out of the upper funnel, one reaching forward to its right, one
sweeping back to its left, each ending in a tight curl. Debris caught in the wind: pebbles, leaves
and a snapped branch carried round in the bands. Base: rocky ground with spiral dust ridges and
pebbles. Engraved HP 90 (SRD 5.1 Air Elemental).

Detail pass (#61, Personal#679): most of the issue (the sculpted face with brow, sockets and howling
mouth, breath ribbons, the spiralling crown lip with streaks, the shield and cart-wheel debris) was
already in place. The gust arms are now flat sheets of wind (half-thickness 0.62 mm, was 1.0) that thin
toward the curl, and they fray into five flat streaks each (were three round tubes) peeling off their
edges. Voxel 0.14 -> 0.145 (891k triangles, near the 900k cap), and the body is clipped to the base
footprint."""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.elemental import Vortex, _n, ribbon_ops, rock, tube_ops

META = {"name": "Air Elemental", "diam": 50.0, "size": "L", "height": 44.0, "color": (184, 192, 200)}
TAGS = {"category": "monster", "race": "air elemental", "creature_type": "elemental", "role": "brute",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["whirlwind", "face", "debris", "no legs"], "pose": "whirling"}

TOP = 40.0  # funnel height above the ground plane (mm)


def build(seed=61):
    D = META["diam"]
    R, H, _ = base_dims(D)
    h = config.vox(0.145)  # (0.14 sat at 891k triangles, near the 900k cap)
    g = H + 0.1
    z1 = g + TOP

    def axis(Z):
        t = np.clip((Z - g) / TOP, 0.0, 1.0)
        return 1.6 * t * t, -1.4 * t * t  # lean forward and to its left

    def radius(Z):
        t = np.clip((Z - g) / TOP, 0.0, 1.0)
        return 2.6 + 10.2 * t ** 1.55 + 4.2 * np.exp(-(Z - g) / 1.6)  # dust skirt at the foot

    face_th, face_z = -math.pi / 2, g + 31.5

    def amp_fn(th, Z):
        # bands part round the face: flute depth fades out in a patch on the front
        dth = np.angle(np.exp(1j * (th - face_th)))
        m = np.exp(-(dth / 0.7) ** 2 - ((Z - face_z) / 6.0) ** 2)
        t = np.clip((Z - g) / TOP, 0.0, 1.0)
        return (0.07 + 0.06 * t) * (1.0 - m)

    nz = Noise3(2.2, seed)
    noise = lambda X, Y, Z: nz(X, Y * 1.0, Z * 0.45)  # streaky along the height
    vort = Vortex(g - 0.8, z1, radius, axis, lobes=7, amp_fn=amp_fn, twist=0.16, noise=noise, namp=0.25,
                  rmax=15.5, lip=0.6)
    ops = [("add", vort, 0.0)]
    # rounded rim of the crown, closed under a spiralling, overhanging lip
    cx, cy = (float(v) for v in axis(np.array(z1)))
    rtop = float(radius(np.array(z1)))
    ops.append(("add", Ellipsoid((cx, cy, z1 - 0.9), (rtop - 0.6, rtop - 0.6, 1.3)), 0.8))
    lip = []
    for t in np.linspace(0, 1, 15):
        a = -0.6 + 2.15 * math.pi * t
        r = rtop - 0.3 + 1.6 * t
        lip.append((cx + r * math.cos(a), cy + r * math.sin(a), z1 - 1.6 + 2.2 * t))
    a = -0.6 + 2.15 * math.pi
    lip_end = np.array(lip[-1])
    out = np.array([math.cos(a), math.sin(a), 0.0])
    tang = np.array([-math.sin(a), math.cos(a), 0.0])
    lip += [tuple(lip_end + tang * 1.8 + out * 1.4 + (0, 0, 1.4)), tuple(lip_end + tang * 2.4 + out * 3.0 + (0, 0, 3.0))]
    ops += ribbon_ops(lip, 2.2, 0.9, 0.95, 0.5, (0, 0, 1.0), n=5, k=0.7, ease=0.7)  # flat, overhanging lip
    for a in (0.9, 3.4):  # streaks peeling off the rim
        p0 = np.array([cx + (rtop + 0.3) * math.cos(a), cy + (rtop + 0.3) * math.sin(a), z1 - 0.6])
        o = np.array([math.cos(a), math.sin(a), 0.0])
        tg = np.array([-math.sin(a), math.cos(a), 0.0])
        ops += ribbon_ops([p0, p0 + o * 1.4 + tg * 1.6 + (0, 0, 0.3), p0 + o * 2.4 + tg * 3.0 + (0, 0, 0.1),
                           p0 + o * 2.6 + tg * 4.0 + (0, 0, -0.8)], 1.4, 0.6, 0.7, 0.5, (0, 0, 1.0), n=5, k=0.5)
    # ---- gust arms: flat ribbons of wind curling out to tight curls, fraying into streaks
    arm_r = [(-8.0, -5.0, g + 27.0), (-14.0, -9.0, g + 29.5), (-18.5, -10.0, g + 33.0), (-20.0, -7.0, g + 36.5),
             (-18.0, -5.0, g + 37.5), (-16.6, -6.6, g + 35.6), (-17.6, -8.0, g + 34.6)]
    arm_l = [(8.5, 2.0, g + 25.0), (14.0, 5.0, g + 24.0), (18.5, 7.0, g + 26.5), (20.0, 4.0, g + 30.0),
             (18.0, 1.6, g + 30.4), (16.8, 3.2, g + 28.6), (17.9, 4.6, g + 28.2)]
    for arm, w0 in ((arm_r, 3.4), (arm_l, 3.2)):
        d = np.asarray(arm[2]) - np.asarray(arm[0])
        nrm = _n(np.cross(d, (0, 0, 1.0)))  # thickness across the plane of the curl
        # a flat sheet of wind (it read as a uniform tube), thinning toward the curl
        ops += ribbon_ops(arm, w0 * 1.15, 0.9, config.fdm_pick(0.62, 0.7), 0.4, nrm, n=6, k=0.9, ease=1.1)
        # the sheet frays into flat streaks that peel off its edges and trail below and behind it
        for j, (dw, dz, ln) in enumerate(((1.0, -1.6, 1.0), (-1.1, -1.2, 1.0), (0.2, -2.6, 1.2), (0.6, 1.8, 0.8),
                                          (-0.5, -0.4, 1.3))):
            base_i = 1 + (j % 3)
            a0 = np.asarray(arm[base_i]) * 0.97
            a1 = np.asarray(arm[base_i + 1]) + nrm * dw + (0, 0, dz)
            a2 = a0 + (a1 - a0) * (1.0 + 0.45 * ln) + nrm * dw * 0.8 + (0, 0, dz * 0.6)
            ops += ribbon_ops([a0, a1, a2], 1.0, 0.45, config.fdm_pick(0.38, 0.5), 0.34, nrm, n=8, k=0.5, ease=0.8)
    # ---- brow and cheeks of the face
    fc = np.array([cx * 0.8, -1.2 * 0.6, face_z])
    rf = float(radius(np.array(face_z)))
    front = np.array([float(axis(np.array(face_z))[0]), float(axis(np.array(face_z))[1]) - rf, face_z])
    f = field_from_ops(ops, h, pad=2.0)
    F = lambda *off: front + 1.2 * np.asarray(off, float)  # face offsets, scaled up
    # a shallow face plate recessed into the wind
    f.sub(Ellipsoid(F(0, -0.9, -0.4), (5.0, 1.8, 5.6)), k=1.0)
    # brow: a frowning ridge dipping to a notch over the nose; cheekbones below the eyes
    brow = [F(-5.0, 1.4, 2.2), F(-2.6, 0.1, 3.3), F(-0.3, -0.2, 2.2), F(0.3, -0.2, 2.2),
            F(2.6, 0.1, 3.3), F(5.0, 1.4, 2.2)]
    for op, p, k in tube_ops(brow, 1.15, 0.9, n=5, k=0.6):
        f.apply(p, op, k)
    for sx in (-1, 1):
        cheek = [F(sx * 1.2, 0.2, -1.0), F(sx * 3.2, 0.3, -0.8), F(sx * 4.8, 1.2, 0.2)]
        for op, p, k in tube_ops(cheek, 0.8, 0.6, n=5, k=0.5):
            f.apply(p, op, k)
    f.add(Cone(F(0, 0.2, 2.0), F(0, -0.6, -0.6), 0.7, 0.9), k=0.5)  # nose ridge
    # eye of the storm: hollow the crown into a bowl
    f.sub(Ellipsoid((cx, cy, z1 + 2.4), (rtop - 2.0, rtop - 2.0, 5.4)), k=0.8)
    # face: eye hollows, mouth
    for sx in (-1, 1):
        f.sub(Ellipsoid(F(sx * 2.3, 0.6, 1.0), (1.35, 2.8, 1.05), rot_matrix(0, sx * 14, 0)), k=0.3)
    mc = F(0, 0.2, -3.6)
    f.sub(Ellipsoid(mc, (2.4, 3.2, 2.2)), k=0.4)  # howling mouth
    for a0, a1 in zip(np.linspace(0, 2 * math.pi, 17)[:-1], np.linspace(0, 2 * math.pi, 17)[1:]):  # rolled lips
        q0 = mc + (2.55 * math.cos(a0), -1.0, 2.35 * math.sin(a0))
        q1 = mc + (2.55 * math.cos(a1), -1.0, 2.35 * math.sin(a1))
        f.add(Cone(q0, q1, config.fdm_pick(0.5, 0.6)), k=0.3)
    for sx in (-1, 1):  # breath streaming out of the mouth in two flat ribbons that sweep down round the body
        r0 = mc + (sx * 1.0, -0.6, -1.4)
        pts = [r0, r0 + (sx * 1.2, -1.8, -1.6), r0 + (sx * 3.2, -1.6, -4.0), r0 + (sx * 5.4, 0.4, -6.4)]
        for op, p, k in ribbon_ops(pts, 1.5, 0.6, 0.7, 0.5, _n((0, -1.0, 0.4)), n=5, k=0.5, ease=0.9):
            f.apply(p, op, k)
    # ---- debris carried round in the bands: pebbles, leaves, a snapped branch
    rng = np.random.default_rng(seed)
    for i in range(9):
        zz = g + 6.0 + i * 3.6
        th = 2.4 * i + rng.uniform(-0.3, 0.3)
        if abs(np.angle(np.exp(1j * (th - face_th)))) < 0.7 and abs(zz - face_z) < 6:
            continue
        ax = axis(np.array(zz))
        rr = float(radius(np.array(zz)))
        p = np.array([float(ax[0]) + rr * math.cos(th), float(ax[1]) + rr * math.sin(th), zz])
        if i % 3 == 0:  # leaf: flat ellipsoid lying along the band
            tang = _n((-math.sin(th), math.cos(th), 0.35))
            R_ = rot_matrix(0, 0, math.degrees(math.atan2(tang[1], tang[0])))
            f.add(Ellipsoid(p, (1.5, config.fdm_pick(0.5, 0.6), 0.9), R_ @ rot_matrix(25, 0, 0)), k=0.2)
        else:
            f.add(rock(p, (0.9, 0.8, 0.7), seed=seed + i, amp=0.2, cell=0.8), k=0.2)
    th = 1.0
    zz = g + 18.0
    ax = axis(np.array(zz))
    rr = float(radius(np.array(zz)))
    p0 = np.array([float(ax[0]) + rr * math.cos(th), float(ax[1]) + rr * math.sin(th), zz])
    tang = _n((-math.sin(th), math.cos(th), 0.3))
    f.add(Cone(p0 - tang * 3.5, p0 + tang * 3.5, config.r_haft(0.6), config.r_haft(0.5)), k=0.2)  # branch
    f.add(Cone(p0 + tang * 1.2, p0 + tang * 1.2 + _n(tang + (0, 0, 1.2)) * 2.0, config.r_haft(0.45)), k=0.1)
    def on_funnel(th, zz, lift=0.0):
        ax = axis(np.array(zz))
        rr = float(radius(np.array(zz))) + lift
        o = np.array([math.cos(th), math.sin(th), 0.0])
        return np.array([float(ax[0]), float(ax[1]), zz]) + rr * o, o
    # a round shield caught in the wind, tilted against the funnel's left back
    sc, so = on_funnel(2.5, g + 22.0, 0.3)
    up = _n(np.array([0, 0, 1.0]) + so * 0.25)
    sR = np.stack([np.cross(up, so), up, so], 1) @ rot_matrix(0, 0, 20)
    f.add(Ellipsoid(sc, (2.9, 2.9, config.fdm_pick(0.6, 0.7)), sR), k=0.35)
    f.add(Sphere(sc + so * 0.5, 0.95), k=0.2)  # boss
    for a0 in np.linspace(0, 2 * math.pi, 18, endpoint=False):  # rim
        u0, v0 = sR[:, 0], sR[:, 1]
        q0 = sc + 2.8 * (math.cos(a0) * u0 + math.sin(a0) * v0) + so * 0.25
        q1 = sc + 2.8 * (math.cos(a0 + 0.36) * u0 + math.sin(a0 + 0.36) * v0) + so * 0.25
        f.add(Cone(q0, q1, config.fdm_pick(0.4, 0.5)), k=0.1)
    # a broken cart-wheel fragment on the right back: part of the rim, the hub and three spokes
    wc, wo = on_funnel(-2.2, g + 12.5, 0.6)
    wu = _n(np.cross((0, 0, 1.0), wo))
    wv = _n(np.cross(wo, wu) + wu * 0.4)
    wu = _n(np.cross(wv, wo))
    rim = [wc + 3.3 * (math.cos(a) * wu + math.sin(a) * wv) for a in np.linspace(-0.6, 2.9, 9)]
    for q0, q1 in zip(rim[:-1], rim[1:]):
        f.add(Cone(q0, q1, config.r_haft(0.6)), k=0.15)
    f.add(Sphere(wc + wo * 0.2, 1.0), k=0.25)
    for a in (-0.3, 1.15, 2.6):
        f.add(Cone(wc, wc + 3.2 * (math.cos(a) * wu + math.sin(a) * wv), config.r_haft(0.45)), k=0.15)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R - 0.3)).astype(np.float32)  # inside the footprint
    m_body = f.to_manifold()
    # ---- ground: spiral dust ridges round the foot and scattered pebbles
    gops = []
    for j in range(3):
        a0 = j * 2 * math.pi / 3
        pts = []
        for t in np.linspace(0, 1, 6):
            a = a0 + 2.6 * t
            r = 6.5 + 14.0 * t
            pts.append((r * math.cos(a), r * math.sin(a), H + 0.15 - 0.2 * t))
        gops += tube_ops(pts, 1.1, 0.55, n=6, k=0.3)
    for (x, y, rx, ry, rz) in [(-15.0, 12.0, 2.4, 2.0, 1.5), (16.0, -10.0, 1.9, 1.6, 1.3), (13.0, 15.5, 1.3, 1.1, 0.9),
                               (-18.0, -6.0, 1.2, 1.0, 0.8), (-6.0, -19.0, 1.0, 0.9, 0.7)]:
        gops.append(("add", rock((x, y, H - 0.3), (rx, ry, rz), seed=abs(int(x * 7 + y)) + 3), 0.3))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    ground.d = np.maximum(ground.d, (H - 0.7) - np.broadcast_to(ground.grid()[2], ground.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_body


def measure_height(m):
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/air_elemental.py",
#  "items": [
#   {"id": "detail:air_elemental", "name": "Air Elemental", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/air_elemental.jpg", "hp": 90, "armor_class": 15, "challenge": 5.0, "stat_block": "Air Elemental (SRD 5.1)", "engraved": "HP 90",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["laboratory", "mountain", "plane-of-air"],
#     "features": ["debris", "face", "no legs", "whirlwind"],
#     "immunity": ["poison"],
#     "origin": ["germanic"],
#     "pose": ["whirling"],
#     "race": ["air elemental"],
#     "resistance": ["bludgeoning", "lightning", "piercing", "slashing", "thunder"],
#     "role": ["brute"]}}
#  ]}
# ///

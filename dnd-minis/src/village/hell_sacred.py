"""Infernal Citadel (#229), batch 6: the sacred places of the set.

  hell_dark_altar   Altar of Flame (#246, 2x2): horned altar on a three-step octagonal platform. Two lava falls run from
                    the altar down the steps into a ring channel with three arms; four fire bowls stand
                    on the steps and four chained guardians crouch on the corners. One piece, solid scenery.
  hell_portal       Planar Gate (#247, 2x1): freestanding pointed arch, 36 mm clear in width and more in height, of
                    marked rune blocks held by claws, with fallen rune stones at its foot. The swirling portal surface is
                    a separate insert: its foot stands in a groove of the sill, its edge in a rebate open to the back.

Shared parts come from `hell_kit.py`. Units mm, Z up, front = -Y."""
import functools
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from detailkit.sdf import Cone, Ellipsoid, field_from_ops
from village.hell_kit import (C8, PH, basalt_joints, basalt_plate, brazier, chain, claw_buttress, extrude, flame, horn, jag, lava_pool,
                              mark, octagon, pave, rect, skull)
from village.hell_punishment import soul_face
from village.hell_towers import glyph, horned_mask
from village.ud_deepworks import hull
from village.ud_kit import ball, turn
from village.vkit import D, U, box, cyl, pointed_shape
from village.vkit_organic import chain as limb

TIP = lambda: fdm_pick(0.42, 0.58)


# ------------------------------------------------------------------ Altar of Flame
STEP = 2.6                                         # rise of a platform step
AP = (14.4, 11.2, 8.0)                             # apothems of the three steps
RING = (15.0, 18.8)                                # ring channel, inner and outer apothem
CH = 3.4                                           # width of a lava fall


def oct_cs(a):
    return octagon(0, 0, 0, 1, a).slice(0.5)


@functools.lru_cache(maxsize=None)
def _guardian(quality, fdm):
    """Crouching horned guardian, 15 mm tall, facing -y: fists planted between splayed feet, folded wings."""
    r = fdm_pick(0.7, 0.8)
    E, C = Ellipsoid, Cone
    ops = [("add", E((0, 0.9, 3.2), (2.1, 1.8, 2.0)), 0.0), ("add", C((0, 0.8, 4.0), (0, -0.5, 7.6), 1.7, 2.0), 0.9),
           ("add", E((0, -0.7, 8.2), (2.7, 1.8, 1.8)), 0.6), ("add", C((0, -0.9, 9.2), (0, -1.7, 10.6), 1.1, 1.0), 0.5),
           ("add", E((0, -2.2, 11.4), (1.45, 1.6, 1.65)), 0.35), ("add", C((0, -3.0, 10.7), (0, -3.9, 10.4), 0.85, 0.65), 0.3),
           ("add", C((-1.2, -3.2, 12.0), (0, -3.75, 11.6), 0.4, 0.4), 0.2), ("add", C((1.2, -3.2, 12.0), (0, -3.75, 11.6), 0.4, 0.4), 0.2),
           ("sub", E((-0.65, -3.75, 11.35), (0.38, 0.5, 0.26)), 0.08), ("sub", E((0.65, -3.75, 11.35), (0.38, 0.5, 0.26)), 0.08)]
    for s in (-1, 1):
        ops += [("add", C((s * 1.2, 0.6, 3.0), (s * 3.3, -1.7, 4.4), 1.45, 1.05), 0.5), ("add", C((s * 3.3, -1.7, 4.4), (s * 2.9, -0.8, 0.9), 1.0, r), 0.3),
                ("add", C((s * 2.9, -0.8, 0.6), (s * 3.2, -2.6, 0.4), 0.85, 0.75), 0.3),
                ("add", E((s * 2.7, -0.7, 8.4), (1.25, 1.2, 1.3)), 0.4), ("add", C((s * 2.9, -0.9, 8.1), (s * 2.6, -2.9, 5.2), 0.95, 0.8), 0.35),
                ("add", C((s * 2.6, -2.9, 5.2), (s * 1.1, -3.3, 1.4), 0.8, 0.75), 0.3), ("add", E((s * 1.1, -3.4, 0.7), (0.95, 0.95, 0.9)), 0.3),
                ("add", E((s * 1.1, -2.0, 8.0), (1.2, 0.8, 0.95)), 0.35)]
    m = [field_from_ops(ops, config.vox(0.2), pad=0.6).to_manifold()]
    t = TIP()
    for s in (-1, 1):
        m.append(horn([(s * 0.9, -2.0, 12.4), (s * 2.2, -1.6, 13.2), (s * 2.7, -1.6, 14.4), (s * 2.1, -2.2, 15.7)], 0.75, t, seg=12))
        # folded wing: three fingers from the shoulder knuckle, membrane between them
        k = (s * 2.4, 1.6, 12.4)
        f = [(s * 4.4, 1.6, 2.2), (s * 3.2, 2.7, 1.4), (s * 1.3, 3.2, 1.8)]
        w = fdm_pick(0.5, 0.6)
        m += [limb([(s * 1.4, 0.6, 8.6), k], [1.0, 0.8], 12), horn([(k[0], k[1], k[2] - 0.6), (k[0] + s * 0.2, k[1], k[2] + 0.9), (k[0] - s * 0.2, k[1] - 0.5, k[2] + 2.2)], 0.75, t, seg=10)]
        for a in f:
            m.append(limb([k, ((k[0] + a[0]) / 2 + s * 0.5, (k[1] + a[1]) / 2 + 0.4, (k[2] + a[2]) / 2 + 0.6), a], [0.75, 0.7, 0.6], 12))
        for a, b in zip(f[:-1], f[1:]):
            mid = [((k[0] + q[0]) / 2 + s * 0.35, (k[1] + q[1]) / 2 + 0.2, (k[2] + q[2]) / 2 + 0.6) for q in (a, b)]
            m += [Manifold.batch_hull([ball(*q, w, seg=8) for q in (k, *mid)]), Manifold.batch_hull([ball(*q, w, seg=8) for q in (*mid, a, b)])]
        m.append(Manifold.batch_hull([ball(s * 1.0, 1.8, 7.5, 0.8, seg=10), ball(s * 1.9, 2.2, 7.6, 0.8, seg=10)]))
    # iron collar
    m.append((cyl(0, 0, -0.6, 1.75, 1.2, 24) - cyl(0, 0, -1, 0.8, 2, 16)).rotate((28, 0, 0)).translate((0, -1.35, 9.9)))
    return U(m)


def guardian(x, y, ang, rng, k):
    """Guardian on a round clawed pedestal, chained by the wrists to the pedestal and by the collar to the platform."""
    z = PH + 4.6
    p = [octagon(0, 0, PH - 0.6, PH + 1.2, 4.35), octagon(0, 0, PH + 1.19, PH + 3.2, 3.6), octagon(0, 0, PH + 3.19, z - 0.7, 3.6, 4.3), octagon(0, 0, z - 0.71, z, 4.3)]
    p += [turn(glyph(k + 3 * i, 2.0, 1.9, -0.45, 0.4, fdm_pick(0.62, 1.05)).translate((0, -3.6, PH + 1.25)), 0, 0, 45 * i) for i in range(0, 8, fdm_pick(1, 2))]
    m = [U(p), _guardian(config.QUALITY, config.FDM).translate((0, 0.4, z - 0.15))]
    for s in (-1, 1):
        m += [ball(s * 3.5, -2.4, z + 0.1, 0.85, seg=12), chain((s * 2.45, -2.6, z + 5.0), (s * 3.5, -2.4, z + 0.3), 0.0, fdm_pick(1.2, 1.0))]
        m.append(cyl(0, 0, -0.55, 1.35, 1.1, 16).translate((s * 1.7, -2.75, z + 3.0)))
    return turn(U(m), x, y, ang)


def lava_fall(rng):
    """Fall down the front steps (local, flowing to -y): (solid, cutter). Curbs carry it over the treads."""
    h = [PH + STEP * (i + 1) for i in range(3)]
    line = [(-AP[2] + 1.6, h[2]), (-AP[2], h[2]), (-AP[0], h[0]), (-RING[0] - 0.4, PH - 0.7)]
    def ramp(x0, x1, up):
        q = [(y, z + up) for y, z in line]
        return U([hull([(x, y, zz) for x in (x0, x1) for y, z in e for zz in (z, 1.0)]) for e in zip(q[:-1], q[1:])])
    w = CH / 2
    s = [ramp(-w - 0.1, w + 0.1, -0.5)]
    for i in range(6):
        f = (i + 0.5) / 6
        y, z = -AP[2] + f * (AP[2] - AP[0]), h[2] + f * (h[0] - h[2]) - 0.5
        a = rng.uniform(-0.6, 0.6)
        s.append(hull([(a + 0.95 * math.cos(t) * q, y + 0.95 * math.sin(t) * q, z + e - 0.8 * 0.95 * math.sin(t) * -q) for t in np.linspace(0, 2 * math.pi, 6)[:-1] for q, e in ((1, -0.2), (0.85, 0.5))]))
    cut = box(-w, w, -AP[0] - 1, -AP[2] + 1.6, PH, h[2] + 3)
    curb = U([ramp(a, b, 0.55) for a, b in ((-w - 1.3, -w), (w, w + 1.3))]) ^ box(-9, 9, -AP[0] - 0.3, 0, 0, 99)
    return U(s + [curb]), cut


def altar_block(z, rng):
    """Horned altar 13 x 8 mm: clawed corners, a skull and marks on its faces, runnels in the slab, two great horns."""
    zt = z + 8.4
    m = [hull([(i * a, j * b, q) for i in (-1, 1) for j in (-1, 1) for a, b, q in ((6.0, 3.6, z - 0.3), (6.0, 3.6, z + 1.2), (5.2, 2.9, z + 2.0))]),
         box(-5.0, 5.0, -2.8, 2.8, z, zt - 1.6),
         hull([(i * a, j * b, q) for i in (-1, 1) for j in (-1, 1) for a, b, q in ((5.0, 2.8, zt - 2.9), (6.4, 4.1, zt - 1.5), (6.4, 4.1, zt))])]
    cut = [box(-9, 9, -1.8, -0.8, zt - 0.6, zt + 1), cyl(0, -1.3, zt - 0.6, 1.9, 2, 32)]
    m = [D(U(m), cut)]
    t = TIP()
    for i in (-1, 1):
        for j in (-1, 1):
            m.append(horn([(i * 5.5, j * 3.2, zt - 1.0), (i * 6.1, j * 3.7, zt + 0.9), (i * 6.3, j * 3.8, zt + 2.4), (i * 5.6, j * 3.4, zt + 4.0)], 0.95, t, seg=14))
            m.append(horn([(i * 4.9, j * 2.7, zt - 2.2), (i * 5.7, j * 3.3, z + 4.2), (i * 5.5, j * 3.2, z + 2.4), (i * 6.3, j * 3.9, z + 0.1)], 1.0, 0.75, seg=14))
        m.append(horn([(i * 4.6, 3.0, z + 0.4), (i * 7.0, 4.0, z + 7.0), (i * 9.6, 4.2, z + 14.0), (i * 8.0, 3.6, z + 21.0), (i * 4.0, 3.0, z + 25.0)], 1.75, 0.6, rings=6, seg=18))
        m.append(turn(mark(3, 2.0, -5.0 - 0.6, -4.6), 0, 0, 90 * i).translate((0, 0, z + 4.6)))
    m += [skull(0, -3.2, z + 2.4, 1.75), turn(mark(0, 2.4, -2.8 - 0.7, -2.4), 0, 0, 180).translate((0, 0, z + 4.7))]
    m += [mark(1, 1.7, -2.8 - 0.6, -2.4, ring=False).translate((i * 3.5, 0, z + 4.6)) for i in (-1, 1)]
    return U(m + [flame(0, 1.7, zt - 0.4, 11.0, 2.4, rng, 6)])


def dark_altar(seed=246):
    rng = np.random.default_rng(seed)
    z = PH + 3 * STEP
    channel = oct_cs(RING[1]) - oct_cs(RING[0])
    arms = rect(-23.4, -RING[1] + 0.5, -2, 2) + rect(RING[1] - 0.5, 23.4, -2, 2) + rect(-2, 2, RING[1] - 0.5, 23.4)
    lava = channel + arms
    cr = [jag((s * 6.5, -19.4), (s * 11, -24.2), rng, 5, 0.9) for s in (-1, 1)] + [jag((s * a, 19.6), (s * b, 24.4), rng, 5, 0.9) for s in (-1, 1) for a, b in ((6, 9),)]
    cr += [jag((s * 19.6, t * 5.5), (s * 24.4, t * 9.5), rng, 5, 0.9) for s in (-1, 1) for t in (-1, 1)]
    rim = lava.offset(1.1) - lava - oct_cs(RING[0])               # kerb that sets the lava off from the paving
    plate = D(basalt_plate(2, 2, rng, () if config.FDM else cr, skip=oct_cs(RING[0]) + lava + rim, size=fdm_pick(5.5, 6.5)) + extrude(rim, 0.6, PH + 0.75), [extrude(lava, 0.8, 9)])
    steps, joints = [extrude(oct_cs(RING[0]), 0.5, PH)], []
    for i, a in enumerate(AP):
        zt = PH + STEP * (i + 1)
        inner = oct_cs(AP[i + 1] - 0.4) if i < 2 else None
        tread = oct_cs(a - 0.35)
        steps += [octagon(0, 0, PH - 0.5, zt - 0.45, a), pave(tread - inner if inner is not None else tread, zt - 0.2, rng, fdm_pick(4.6, 7.0), 0.2)]
        L = 2 * a * math.tan(math.pi / 8)
        joints += [turn(basalt_joints(L, zt - STEP, zt + 1, rng, 0.45).translate((0, -a, 0)), 0, 0, 45 * k) for k in range(8)]
    m = D(U(steps), joints)
    add = []
    for s in (-90, 90):
        f, c = lava_fall(rng)
        m = D(m, [turn(c, 0, 0, s)])
        add.append(turn(f, 0, 0, s))
    # slab bridge over the ring channel in front, with marks along its sides
    add.append(D(hull([(i * q, y, zz) for i in (-1, 1) for y in (-RING[1] - 0.9, -AP[0] + 0.4) for q, zz in ((4.6, 0.7), (4.6, PH + 0.2), (4.2, PH + 0.6))]),
                 [box(-9, 9, y - 0.2, y + 0.2, PH + 0.2, PH + 2) for y in (-17.9, -16.2)]))
    add += [horn([(i * 4.9, -RING[1] - 0.6, PH - 0.4), (i * 5.6, -RING[1] - 0.9, PH + 2.0), (i * 5.4, -RING[1] - 0.8, PH + 4.2), (i * 4.4, -RING[1] - 0.4, PH + 6.2)], 1.15, TIP(), seg=14) for i in (-1, 1)]
    add.append(altar_block(z, rng))
    d = 12.9 / math.sqrt(2)
    for k, (i, j) in enumerate(((-1, -1), (1, -1), (1, 1), (-1, 1))):
        ang = {(-1, -1): -45, (1, -1): 45, (1, 1): 135, (-1, 1): -135}[i, j]
        add += [brazier(i * d, j * d, PH + STEP, rng, 8.6, fdm_pick(2.9, 3.4), 7.0), guardian(i * 19.8, j * 19.8, ang, rng, k)]
        # collar chain from the guardian's nape to the stem of the fire bowl
        a, b = 27.6 / math.sqrt(2), 14.2 / math.sqrt(2)
        add.append(chain((i * a, j * a, PH + 4.6 + 9.4), (i * b, j * b, PH + STEP + 6.7), 1.6, fdm_pick(1.25, 1.05)))
    add.append(lava_pool(lava, 1.15, rng))
    return {"altar": U([plate, m] + add) ^ box(-25.2, 25.2, -25.2, 25.2, 0, 99)}


dark_altar.open_view = ((),)
dark_altar.open_el = 58.0


# ------------------------------------------------------------------ Planar Gate
PW, PHT, PZ = 36.0, 42.0, 3.4                      # clear width and height of the arch, top of the sill
FR, FD = 5.0, 4.0                                  # width of the frame and half its depth
ZS = PZ + PHT - PW * math.sqrt(3) / 2              # springing line
REB = 1.6                                          # rebate round the insert
VC = (0.0, PZ + 19.5)                              # eye of the vortex


def arc(g, t):
    """Point (x, z) of the right half of the arch outline grown by g, t degrees above the springing line."""
    return -PW / 2 + (PW + g) * math.cos(math.radians(t)), ZS + (PW + g) * math.sin(math.radians(t))


def rune_blocks(rng):
    """Marked blocks on the front of the frame (face-local, frame face at y = 0), both jambs and both arcs."""
    out, g = [], fdm_pick(0.22, 0.3)
    k = 0
    for s in (-1, 1):
        n = 2
        dz = (ZS - PZ) / n
        spec = [([(PW / 2 + a, PZ + dz * i + b) for a in (0.5, FR + 0.3) for b in (g, dz - g)], (PW / 2 + 2.9, PZ + dz * (i + 0.5)), 90.0) for i in range(n)]
        ts = np.linspace(0, 56, 7)
        for a, b in zip(ts[:-1], ts[1:]):
            e = math.degrees(g / PW)
            spec.append(([arc(q, t) for q in (0.5, FR + 0.3) for t in (a + e, (a + b) / 2, b - e)], arc(2.95, (a + b) / 2), (a + b) / 2))
        for pts, c, t in spec:
            p = rng.uniform(0.6, 1.0)
            cx, cz = np.mean([q[0] for q in pts]), np.mean([q[1] for q in pts])
            out.append(hull([(s * x, 0.4, z) for x, z in pts] + [(s * x, -p + 0.35, z) for x, z in pts] + [(s * (x + 0.35 * np.sign(cx - x)), -p, z + 0.35 * np.sign(cz - z)) for x, z in pts]))
            h = 3.3
            gl = glyph(k, 3.5, h, -p - 0.6, -p + 0.3, fdm_pick(0.7, 1.05)).translate((0, 0, -h / 2)).rotate((0, s * (90 - t), 0))
            out.append(gl.translate((s * c[0], 0, c[1])))
            k += 5
    return U(out)


def rune_stone(x, y, k, rng, size=(6.2, 5.2, 4.0), ang=0.0, tilt=(0, 0)):
    """Fallen rune block with a corner broken off, its mark facing up."""
    a, b, c = (q / 2 for q in size)
    p = [(i * a * f, j * b * f, h) for i in (-1, 1) for j in (-1, 1) for f, h in ((1, -c - 1), (1, c - 0.4), (0.9, c)) if (i, j) != (1, 1)]
    p += [(a, b * 0.1, -c - 1), (a * 0.95, b * 0.0, c - 0.3), (a * 0.2, b, -c - 1), (a * 0.05, b * 0.95, c - 0.6), (a * 0.7, b * 0.6, -c - 1), (a * 0.5, b * 0.35, c * 0.3)]
    g = glyph(k, 3.1, 3.4, -0.6, 0.4, fdm_pick(0.7, 1.0)).rotate((-90, 0, 0)).translate((-0.8, -2.1, c))
    return U([hull(p), g]).rotate((tilt[0], tilt[1], ang)).translate((x, y, PH + c - 0.3))


def portal_surface():
    """Insert: a vortex of eight arms round a slit eye, with two souls drawn in. Relief in front, grooves in the flat back."""
    y0, y1, cl = 0.0, 2.6, 0.3
    body = pointed_shape(0, PZ + 0.0, PW, PHT, y0, y1, grow=REB - cl) + box(-PW / 2 - REB + cl, PW / 2 + REB - cl, y0, y1, PZ - 1.3, PZ + 0.5)
    front, back = [], []
    n = 9 if config.QUALITY == "draft" else 22
    for k in range(8):
        f, b = [], []
        for u in np.linspace(0, 1, n):
            r = 3.4 + 29.0 * u ** 1.25
            a = math.radians(45 * k + 215 * u ** 0.75)
            x, z = VC[0] + r * math.cos(a), VC[1] + r * math.sin(a) * 1.12
            w = (0.75 + 1.35 * u) * (1.0 if k % 2 else 0.72)
            # an arm ends short of the edge: cut by it at a flat angle, it would leave a sliver
            half = PW / 2 if z < ZS else math.sqrt(max(0.0, PW ** 2 - (z - ZS) ** 2)) - PW / 2
            inside = abs(x) < half - w - 0.8 and z > PZ + w + 0.5
            f.append(ball(x, 0.2, z, w, (1, (1.5 - 0.5 * u) / max(w, 0.9), 1), 12) if inside else None)
            if k % 2:
                b.append(ball(x, y1 + 0.35, z, 0.75 + 0.35 * u, (1, 1, 1), 10) if inside else None)
        front += [Manifold.batch_hull([p, q]) for p, q in zip(f[:-1], f[1:]) if p and q]
        back += [Manifold.batch_hull([p, q]) for p, q in zip(b[:-1], b[1:]) if p and q]
    front += [ball(VC[0], 0.0, VC[1], 3.9, (1, 0.5, 1.1), 36)]
    slit = [ball(VC[0], -2.0, VC[1], 2.7, (0.32, 0.4, 1), 20)]
    front += [soul_face(-9.0, VC[1] - 11.5, 1, 1.0), soul_face(8.6, VC[1] + 9.0, 0, 1.0, -20)]
    relief = D(U(front), slit) ^ pointed_shape(0, PZ, PW, PHT, -3.6, 0.9, grow=-0.5)
    return D(body, back) + relief


def planar_gate(seed=247):
    rng = np.random.default_rng(seed)
    sill = hull([(i * a, j * b, q) for i in (-1, 1) for j in (-1, 1) for a, b, q in ((24.4, 7.0, PH - 0.8), (24.4, 7.0, PZ - 0.5), (23.9, 6.5, PZ))])
    sill = D(sill, [basalt_joints(48.8, PH, PZ + 1, rng, 0.45).translate((0, -7.0, 0)), turn(basalt_joints(48.8, PH, PZ + 1, rng, 0.45).translate((0, -7.0, 0)), 0, 0, 180)]
             + [box(x - 0.2, x + 0.2, -6.4, 6.4, PZ - 0.35, PZ + 1) for x in (-12, -4, 4, 12)])
    frame = pointed_shape(0, PZ - 0.5, PW, PHT + 0.5, -FD, FD, grow=FR)
    open_ = pointed_shape(0, PZ, PW, PHT, -20, 20)
    rebate = pointed_shape(0, PZ, PW, PHT, -0.1, 20, grow=REB)
    # the groove takes the foot of the insert, which is tipped in from the back
    groove = box(-PW / 2 - REB, PW / 2 + REB, -0.1, 3.2, PZ - 1.6, PZ + 1)
    arch = D(frame, [open_, rebate])
    # soffit and extrados joints in line with the blocks
    m = [arch, rune_blocks(rng).translate((0, -FD, 0)), D(turn(rune_blocks(rng).translate((0, -FD, 0)), 0, 0, 180), [rebate])]
    t = TIP()
    for s in (-1, 1):
        for a, L in ((14, 4.6), (25, 6.0), (36, 7.4), (47, 9.0)):          # crest of horns on the outside of the arch
            x, z = arc(FR - 0.6, a)
            q = math.radians(a)
            d, e = np.array([math.cos(q), math.sin(q)]), np.array([-math.sin(q), math.cos(q)])
            p = [np.array([x, z]) + d * L * u + e * L * v for u, v in ((0, 0), (0.42, 0.1), (0.72, 0.42), (0.78, 0.92))]
            m.append(horn([(s * u, 0, v) for u, v in p], 1.2 + 0.09 * L, t, rings=2, seg=16))
        for ang in (0, 180):                                   # the back claws leave the way of the insert free
            c = turn(claw_buttress(17.0, 5.6, 4.6).translate((0, -FD - 0.3, PH - 0.3)), s * 20.6, 0, ang)
            m.append(D(c, [rebate]) if ang else c)
        m.append(horn([(s * 22.4, 0, PZ - 0.4), (s * 23.6, 0, PZ + 5), (s * 23.5, 0, PZ + 10), (s * 22.3, 0, PZ + 14)], 1.6, 0.8, seg=16))      # claw on the jamb's end
    xa, za = 0.0, ZS + math.sqrt((PW + FR) ** 2 - (PW / 2) ** 2)
    key = hull([(i * a, y, z) for i in (-1, 1) for y in (-FD - 1.2, FD + 1.2) for a, z in ((2.4, PZ + PHT + 1.7), (4.6, za - 0.5), (3.2, za + 1.6))])
    key = D(key, [rebate])
    m += [key, horned_mask(1.25).translate((0, -FD - 1.0, za - 2.0)), turn(mark(0, 2.9, -FD - 1.9, -FD - 0.9), 0, 0, 180).translate((0, 0, za - 1.6))]
    m += [horn([(i * 1.6, 0, za + 0.8), (i * 3.4, 0, za + 3.6), (i * 3.6, 0, za + 6.6), (i * 2.0, 0, za + 9.4)], 1.35, t, rings=2, seg=16) for i in (-1, 1)]
    m.append(horn([(0, 0, za + 1.0), (0, 0.3, za + 5.0), (0, 0, za + 8.0), (0, 0, za + 12.5)], 1.3, t, seg=16))
    # fallen stones of a broken gate, clear of the way through
    st = [rune_stone(-13.6, -9.7, 1, rng, ang=24, tilt=(4, -5)), rune_stone(13.8, -9.9, 6, rng, (6.6, 4.6, 3.4), -152, (-4, 3)),
          rune_stone(13.4, 9.8, 3, rng, (6.0, 4.8, 4.2), 160, (3, 6)), rune_stone(-13.9, 9.9, 12, rng, (6.8, 4.6, 3.2), -20, (-5, 0))]
    for x, y, r in ((-9.0, -10.8, 1.2), (9.2, -11.0, 1.0), (-17.4, -11.2, 0.9), (17.8, -11.2, 1.1), (8.6, 10.6, 1.3), (-9.0, 11.0, 1.0)):
        st.append(ball(x, y, PH + 0.3, r, (1.2, 0.9, 0.9), 6))
    cr = [jag((s * 1.5, j * 7.2), (s * 5.5, j * 12.0), rng, 5, 0.8) for s in (-1, 1) for j in (-1, 1)]
    plate = basalt_plate(2, 1, rng, () if config.FDM else cr, skip=rect(-24.2, 24.2, -6.8, 6.8))
    gate = D(U([plate, sill] + m + st), [groove]) ^ box(-25.2, 25.2, -12.5, 12.5, 0, 99)
    return {"gate": gate, "portal": portal_surface().translate((0, 0.1, 0))}


planar_gate.open_view = (("portal",),)
planar_gate.open_el = 25.0


HELL_SACRED = {
    "hell_dark_altar": ("Altar of Flame", (2, 2), dark_altar),
    "hell_portal": ("Planar Gate", (2, 1), planar_gate),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/hell_sacred.py",
#  "items": [
#   {"id": "village:hell_dark_altar", "name": "Altar of Flame", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_dark_altar.jpg", "function": "dark_altar",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_portal", "name": "Planar Gate", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/hell_portal.jpg", "function": "planar_gate",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}}
#  ]}
# ///

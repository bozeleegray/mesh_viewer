"""Infernal Citadel (#229), batch 3: the buildings where the damned are held, punished and shown off.

  hell_soul_prison    Soul Prison (#237, 3x2): six barred cells round a guard room; faces press out of the walls.
  hell_torture_works  Hall of Torment (#238, 2x2): rack, wheel, iron maiden, brazier and hanging cages (no gore).
  hell_arena          Blood Arena (#239, 3x3): 51 mm arena floor in a lava moat, two beast gates, a lord's box.

Common parts: `soul_face` (screaming face and hands pressing out of a wall), `grate`
(barred cell front), `hip_cover` (lift-off roof of overlapping basalt slabs that prints without supports), `hung_cage`,
`claw` (claw buttress), `maw` (fanged doorway with horns). The other infernal parts come from `hell_kit.py`.

Face-local frame: x along the face, y = 0 on the surface with -y outward, z up. Units mm, Z up, front = -Y."""
import functools
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from detailkit.sdf import Box, Cone, Ellipsoid, field_from_ops
from village.hell_kit import ball, basalt_face, chain, chained_figure, flags, flame, glyph, hook, hull, lava_plate
from village.hell_towers import ZG, horned_mask
from village.jungle_ceremonial import skull
from village.ud_deepworks import frustum, inset, seat_hole, seat_plate
from village.ud_kit import lathe, turn
from village.ud_outskirts import shackles
from village.vkit import D, G, U, box, cyl, cyl_x, cyl_y, pointed_shape, rod
from village.vkit_organic import chain as limb

TIP = lambda: fdm_pick(0.42, 0.58)                 # radius of horn and spike tips


# ------------------------------------------------------------------ placement
def outer(m, face, r):
    """Place a face-local solid on an outer face of the rectangle r = (x0, x1, y0, y1)."""
    xc, yc = (r[0] + r[1]) / 2, (r[2] + r[3]) / 2
    return {"front": lambda: m.translate((xc, r[2], 0)), "back": lambda: m.rotate((0, 0, 180)).translate((xc, r[3], 0)),
            "left": lambda: m.rotate((0, 0, -90)).translate((r[0], yc, 0)), "right": lambda: m.rotate((0, 0, 90)).translate((r[1], yc, 0))}[face]()


def inner(m, face, r):
    """Place a face-local solid on the inner face of the wall `face` of a room r (outward -y = into the room)."""
    xc, yc = (r[0] + r[1]) / 2, (r[2] + r[3]) / 2
    return {"back": lambda: m.translate((xc, r[3], 0)), "front": lambda: m.rotate((0, 0, 180)).translate((xc, r[2], 0)),
            "right": lambda: m.rotate((0, 0, -90)).translate((r[1], yc, 0)), "left": lambda: m.rotate((0, 0, 90)).translate((r[0], yc, 0))}[face]()


@functools.lru_cache(maxsize=None)
def _soul_face(kind, quality, fdm):
    """Screaming face that presses out of a wall, about 7 mm tall, centred on z = 0. kind 0: face alone, 1: with both hands
    clawing beside it, 2: face turned, one hand."""
    e = lambda c, r: Ellipsoid(c, r)
    yaw = {0: 0.0, 1: 0.0, 2: 0.7}[kind]
    q = fdm_pick(1.0, 1.15)
    ops = [("add", Box((0, 1.0, 0), (3.6, 0.9, 4.6), 0.4), 0.0),
           ("add", e((0, 0.0, 0.5), (2.5, 2.3, 3.0)), 1.2), ("add", e((yaw * 0.5, -0.5, -2.0), (1.6, 1.7, 2.3)), 1.0),
           ("add", Cone((yaw - 1.7, -1.75, 1.75), (yaw - 0.35, -2.25, 1.15), 0.5, 0.5), 0.4),
           ("add", Cone((yaw + 1.7, -1.75, 1.75), (yaw + 0.35, -2.25, 1.15), 0.5, 0.5), 0.4),
           ("add", Cone((yaw, -2.05, 1.2), (yaw, -2.5, -0.1), 0.4, 0.55), 0.35),
           ("add", e((yaw - 1.45, -1.6, -0.1), (0.7, 0.6, 0.7)), 0.5), ("add", e((yaw + 1.45, -1.6, -0.1), (0.7, 0.6, 0.7)), 0.5),
           ("sub", e((yaw - 1.0, -2.3, 0.75), (0.68 * q, 0.95, 0.55 * q)), 0.2), ("sub", e((yaw + 1.0, -2.3, 0.75), (0.68 * q, 0.95, 0.55 * q)), 0.2),
           ("sub", e((yaw * 0.9, -2.3, -2.0), (0.85 * q, 1.5, 1.35 * q)), 0.25)]
    r = fdm_pick(0.42, 0.6)
    for s in {0: (), 1: (-1, 1), 2: (-1,)}[kind]:
        x0, z0 = s * 4.6, -1.6 if s < 0 else -0.6
        ops += [("add", Box((x0, 1.0, z0), (1.7, 0.9, 2.6), 0.4), 0.8), ("add", e((x0, -0.2, z0 - 0.9), (1.25, 0.95, 1.25)), 0.6)]
        n = fdm_pick(4, 3)
        for k in range(n):                          # fingers splayed against the stone
            u = (k - (n - 1) / 2) * fdm_pick(0.85, 1.35)
            a, b, c = (x0 + u * 0.75, -0.7, z0 - 0.1), (x0 + u * 1.1, -1.25, z0 + 1.1), (x0 + u * 1.25, -0.4, z0 + 2.2 - 0.25 * abs(u))
            ops += [("add", Cone(a, b, r + 0.08, r), 0.15), ("add", Cone(b, c, r, r - 0.04), 0.15)]
        ops.append(("add", Cone((x0 - s * 0.9, -0.5, z0 - 1.0), (x0 - s * 1.9, -0.7, z0 + 0.1), r + 0.06, r), 0.2))
    return field_from_ops(ops, config.vox(0.16), pad=0.6).to_manifold() ^ box(-9, 9, -9, 1.2, -9, 9)


def soul_face(x, z, kind=0, s=1.0, tilt=0.0):
    return _soul_face(kind, config.QUALITY, config.FDM).scale((s, min(s, 1.0), s)).rotate((0, tilt, 0)).translate((x, 0, z))


def grate(L, H, gate=None, z0=ZG):
    """Barred iron cell front along x, centred on x = 0, y = 0: sill, two cross rails, spiked head rail. gate: (u, w) of the
    barred door in it, with stiles, hinges and a skull lock."""
    r = fdm_pick(0.62, 0.72)
    m = [box(-L / 2, L / 2, -1.1, 1.1, z0 - 0.3, z0 + 1.3), box(-L / 2, L / 2, -1.0, 1.0, z0 + H - 1.8, z0 + H)]
    m += [box(-L / 2, L / 2, -0.75, 0.75, z0 + H * f, z0 + H * f + 1.3) for f in (0.33, 0.67)]
    n = max(2, int(round(L / 2.75)))
    p = L / n
    for k in range(n):
        x = -L / 2 + p * (k + 0.5)
        m += [cyl(x, 0, z0, r, H, 12), hull([(x + a, b, z0 + H - 0.05) for a, b in ((-0.85, 0), (0.85, 0), (0, 0.85), (0, -0.85))] + [(x + a, b, z0 + H + 2.3) for a in (-0.3, 0.3) for b in (-0.3, 0.3)])]
    if gate:
        u, w = gate
        for s in (-1, 1):
            m += [box(u + s * w / 2 - 0.9, u + s * w / 2 + 0.9, -1.2, 1.2, z0, z0 + H - 0.4)]
            m += [ball(u + s * w / 2, -1.2, z0 + H * f, 0.62, seg=10) for f in (0.1, 0.24, 0.5, 0.8, 0.93)]
        m += [cyl(u - w / 2, -1.3, z0 + H * f, 0.95, 3.0, 14) for f in (0.12, 0.78)]
        m += [box(u + w / 2 - 3.3, u + w / 2 + 0.9, -1.4, 1.2, z0 + H * 0.4, z0 + H * 0.4 + 4.8), skull(u + w / 2 - 1.2, -1.5, z0 + H * 0.4 + 2.4, 2.6)]
    return U(m)


def claw(H, r=2.1, out=2.1, w=1.0):
    """Claw buttress on a face: a thick talon with knuckles that hugs the wall and curls away at its tip (height H)."""
    m = [hook([(0, -out * 0.95, ZG - 0.6), (0, -out * 1.1, H * 0.35), (0, 0.9, H * 0.75), (0, -out * 0.9, H)], r, TIP(), 14, 12)]
    m += [ball(0, -out * 0.9, ZG + 0.4, r * 1.0, (1.25, 0.95, 0.9), 14), ball(0, -out * 0.72, H * 0.26, r * 0.98, (1.1, 1, 0.6), 14), ball(0, -out * 0.4, H * 0.47, r * 0.86, (1.1, 1, 0.6), 14)]
    m += [hook([(s * 0.9, -out * 0.9, ZG + 1.6), (s * 2.6, -out, ZG + 1.4), (s * 3.2, -out * 1.0, ZG - 0.4)], 0.95, 0.6, 6, 10) for s in (-1, 1)]
    return U(m).scale((w, 1, 1)) ^ box(-9, 9, -9, 1.6, 0, 99)


def maw(w, h, t, y1=0.6, L=3.4, horns=True, u=0.0):
    """Doorway shaped as a fanged mouth, foot at ZG. Returns (dress, cutter): two stepped jaws round the pointed opening,
    fangs in the head, tusks at the threshold and (horns) a brow with eyes and two horns above it."""
    c = pointed_shape(u, ZG, w, h, -9, t + 3)
    m = [pointed_shape(u, ZG - 0.5, w, h + 0.5, -1.6, y1, grow=1.3), pointed_shape(u, ZG - 0.5, w, h + 0.5, -0.9, y1, grow=2.8)]
    zs = ZG + h - w * math.sqrt(3) / 2
    for s in (-1, 1):                               # gum folds down the jambs
        m += [ball(u + s * (w / 2 + 1.9), -1.1, z, 1.05, (0.9, 0.75, 1.3), 14) for z in np.arange(ZG + 3.0, zs - 0.5, 3.6)]
    m = [D(U(m), [c])]
    for s in (-1, 1):
        for a, k in ((10, 0.8), (24, 1.15), (38, 0.8), (51, 0.95)):
            q = math.radians(a)
            x, z = u + s * (-w / 2 + w * math.cos(q)), zs + w * math.sin(q)
            nx, nz = -s * math.cos(q) * 0.55, -math.sin(q) * 0.4 - 0.75
            m.append(limb([(x - nx * 1.0, -0.4, z - nz * 0.8), (x + nx * L * k * 0.5, -0.7, z + nz * L * k * 0.55), (x + nx * L * k * 0.7, -0.4, z + nz * L * k)], [1.25, 0.85, TIP()], 12))
        m.append(hook([(u + s * (w / 2 + 1.5), -1.5, ZG - 0.3), (u + s * (w / 2 + 2.3), -2.2, ZG + 4), (u + s * (w / 2 + 0.6), -1.7, ZG + 7.6)], 1.25, TIP(), 8, 12))
    if horns:
        z = ZG + h
        for s in (-1, 1):
            m.append(D(ball(u + s * 3.0, -0.5, z + 2.7, 1.9, (1.15, 0.85, 0.8), 20), [hull([(u + s * a, y, z + b) for y, k in ((-3, 1), (-1.55, 1)) for a, b in ((1.7, 2.1), (4.3, 3.2), (3.0, 3.3), (2.8, 1.9))])]))
            m.append(limb([(u + s * 0.6, -1.3, z + 3.0), (u + s * 2.8, -1.9, z + 4.2), (u + s * 5.0, -1.1, z + 5.4)], [0.9, 0.95, 0.7], 14))
            m.append(hook([(u + s * 4.2, 0.2, z + 4.0), (u + s * 11.0, -1.9, z + 3.6), (u + s * 9.4, -1.2, z + 10.5)], 1.6, TIP(), 11, 14))
        m.append(hull([(u + a, y, zz) for a, y, zz in ((-1.4, 0.4, z + 0.8), (1.4, 0.4, z + 0.8), (0, -2.0, z + 1.2), (-1.0, 0.4, z + 5.2), (1.0, 0.4, z + 5.2), (0, -1.7, z + 3.6))]))
    return U(m), c


def slit(u, z0, w, h, t=3.0):
    """Pointed barred window with a stepped frame, a claw sill and one bar. Returns (frame, cutter)."""
    c = pointed_shape(u, z0, w, h, -5, t + 3)
    r = fdm_pick(0.6, 0.7)
    f = [pointed_shape(u, z0, w, h, -1.3, 0.6, grow=1.3), pointed_shape(u, z0, w, h, -0.8, 0.6, grow=2.3),
         hull([(u + s * a, y, z) for s in (-1, 1) for a, y, z in ((w / 2 + 2.6, -1.8, z0 - 1.3), (w / 2 + 2.6, -1.8, z0 + 0.03), (w / 2 + 2.6, 0.6, z0 + 0.03), (w / 2 + 1.6, 0.6, z0 - 3.6))])]
    f = [D(U(f), [c])] + [hook([(u + s * (w / 2 + 1.4), -1.4, z0 - 1.0), (u + s * (w / 2 + 1.6), -1.9, z0 - 3.0), (u + s * (w / 2 + 0.6), -1.0, z0 - 5.0)], 0.9, TIP(), 6, 10) for s in (-1, 1)]
    xs = (0,) if w < 4.4 else (-w / 6, w / 6)
    f += [cyl(u + q, t / 2, z0 - 0.4, r, h * 0.96, 12) for q in xs] + [cyl_x(t / 2, z0 + h * f0, r, u - w / 2 - 0.4, u + w / 2 + 0.4, 12) for f0 in (0.3, 0.62)]
    return U(f), c


def edge_irons(r, z0, z1, e=0.9):
    """Riveted iron angles on the four outer corners of the wall rectangle r."""
    e = fdm_min(e, 1.1)
    m = []
    for i in (0, 1):
        for j in (2, 3):
            sx, sy = (1 if i == 0 else -1), (1 if j == 2 else -1)
            x, y = r[i], r[j]
            m += [box(*sorted((x - sx * e, x + sx * 1.6)), *sorted((y - sy * e, y + sy * 3.0)), z0, z1), box(*sorted((x - sx * e, x + sx * 3.0)), *sorted((y - sy * e, y + sy * 1.6)), z0, z1)]
            for z in np.arange(z0 + 3.0, z1 - 1.0, 5.6):
                m += [ball(x - sx * e, y + sy * 1.4, z, 0.65, seg=10), ball(x + sx * 1.4, y - sy * e, z, 0.65, seg=10)]
    return U(m)


def frieze(L, z, rng, k0=0, h=3.6, pitch=5.2, p=0.6):
    """Band under the wall head: iron strips above and below a row of invented marks."""
    n = max(2, int(L / pitch))
    lw = fdm_pick(0.75, 1.1)
    m = [box(-L / 2, L / 2, -0.55, 0.4, z, z + h + 2.4), box(-L / 2, L / 2, -1.15, 0.4, z - 0.6, z + 0.5), box(-L / 2, L / 2, -1.15, 0.4, z + h + 1.9, z + h + 3.0)]
    m += [glyph(k0 + 3 * k, h * 0.78, h, -0.55 - p, 0.0, lw).translate((-L / 2 + L * (k + 0.5) / n, 0, z + 1.2)) for k in range(n)]
    m += [ball(-L / 2 + L * k / n, -0.55, z + 1.2 + h / 2, 0.75, (1, 0.9, 1), 12) for k in range(1, n)]
    return U(m)


def slab_floor(r, rng, pitch=5.4):
    return flags(r[0] + 0.3, r[1] - 0.3, r[2] + 0.3, r[3] - 0.3, ZG, rng, pitch)


def wall_joints(r, z0, z1, rng, faces=("front", "back", "left", "right"), course=5.0):
    """Cutter: joints of the block courses on the inner faces of a room r, 0.35 mm deep (FDM: courses only)."""
    g = fdm_pick(0.18, 0.3)
    m = []
    for f in faces:
        L = (r[1] - r[0]) if f in ("front", "back") else (r[3] - r[2])
        zs = np.arange(z0 + course, z1 - 1.5, course)
        c = [box(-L / 2 + 0.6, L / 2 - 0.6, -0.2, 0.35, z - g, z + g) for z in zs]
        for i, z in enumerate([] if config.FDM else [z0] + list(zs)):
            u = -L / 2 + (3.0 if i % 2 else 6.0) + rng.uniform(-0.8, 0.8)
            while u < L / 2 - 1.5:
                c.append(box(u - g, u + g, -0.2, 0.35, z, min(z + course, z1)))
                u += rng.uniform(6.0, 8.4)
        m.append(inner(U(c), f, r))
    return U(m)


def hip_cover(r, inn, z, rise, ridge, rng, layers=6, g=1.7, eave=1.7, ribs=((), ())):
    """Lift-off roof over the wall rectangle r and room inn, wall head at z. It seats in the 45-degree wall head cut by
    `seat_hole(inn, z0, z, g)`, and its hollow underside is steeper than 45 degrees, so it prints upright without supports.
    ridge: (x0, x1, y0, y1) of the flat top at z + rise + 3. Overlapping basalt slabs, iron ribs with rivets on the hips and
    at the x (long sides) and y (ends) positions of ribs. Returns (roof, core), core = the cutter of the hollow."""
    zb, zt = z + eave + 1.4, z + rise + 3.0
    e = inset(r, -eave + 0.6)
    at = lambda f: tuple(a + (b - a) * f for a, b in zip(e, ridge))
    m = [seat_plate(inn, z, g), frustum(r, z, inset(r, -eave), z + eave), frustum(inset(r, -eave), z + eave - 0.01, inset(r, -eave), zb), frustum(e, zb - 0.01, ridge, zt)]
    lap = fdm_pick(0.75, 0.95)
    gw = fdm_pick(0.22, 0.35)
    cu, zs = [], np.linspace(zb, zt - 0.6, layers + 1)
    f = lambda q: (q - zb) / (zt - zb)
    for i, (a, b) in enumerate(zip(zs[:-1], zs[1:])):
        ra, rb = inset(at(f(a)), -lap), inset(at(f(b)), -0.12)
        bt = min(fdm_pick(0.75, 1.15), (b - a) * 0.4)       # blunt butt
        lo_ = at(f(a))                                   # rock face under the butt, reached at 45 degrees
        m += [frustum(lo_, a - lap, ra, a + 0.01), frustum(ra, a, ra, a + bt), frustum(ra, a + bt - 0.01, rb, b)]
        ca, cb = inset(ra, 0.5), inset(rb, 0.5)
        lim = box(*inset(lo_, -9), a - lap, b + 3) - frustum(inset(lo_, 0.5), a - lap - 0.01, ca, a + 0.01) - frustum(ca, a, ca, a + bt) - frustum(ca, a + bt - 0.01, cb, b + 0.01)
        for lo, hi, ax in ((rb[0], rb[1], 0), (rb[2], rb[3], 1)):      # clear of the hips, where a joint would shave the next face
            u = lo + rng.uniform(1.2, 4.6)
            while u < hi - 1.2:
                c = box(u - gw, u + gw, -99, 99, a - lap, b) - box(-99, 99, cb[2], cb[3], 0, 199) if ax == 0 else box(-99, 99, u - gw, u + gw, a - lap, b) - box(cb[0], cb[1], -99, 99, 0, 199)
                cu.append(c ^ lim)
                u += rng.uniform(4.6, 7.4)
    m = [D(U(m), cu)]
    w, p = 1.1, 1.25                                # iron ribs: half width, height over the slope
    def rib(a, b, n):
        a, b = np.asarray(a, float), np.asarray(b, float)
        d = (b - a) / np.linalg.norm(b - a)
        s = np.cross(d, (0, 0, 1.0))
        s = s / np.linalg.norm(s)
        up = np.cross(s, d)
        up = up if up[2] > 0 else -up
        q = [hull([tuple(c + i * w * k * s + j * up) for c in (a, b) for i in (-1, 1) for k, j in ((1, -1.0), (1, p - 0.4), (0.6, p + 0.2))])]
        return q + [ball(*(a + (b - a) * (k + 0.5) / n + up * (p + 0.15)), 0.72, seg=10) for k in range(n)]
    ez = zb + 0.4
    L = math.hypot(rise, 10)
    for i in (0, 1):
        for j in (2, 3):
            m += rib((e[i], e[j], ez), (ridge[i], ridge[j], zt), max(4, int(L / 3.6)))
            sx, sy = (1 if i else -1), (1 if j == 3 else -1)
            m.append(hook([(e[i] - sx * 1.2, e[j] - sy * 1.2, zb - 0.6), (e[i] + sx * 0.7, e[j] + sy * 0.7, zb + 3.4), (e[i] - sx * 0.9, e[j] - sy * 0.9, zb + 8.6)], 1.6, TIP(), 9, 12))
    for x in ribs[0]:
        xr = min(max(x, ridge[0]), ridge[1])
        for j in (2, 3):
            m += rib((x, e[j], ez), (xr, ridge[j], zt), max(4, int(L / 3.8)))
    for y in ribs[1]:
        yr = min(max(y, ridge[2]), ridge[3])
        for i in (0, 1):
            m += rib((e[i], y, ez), (ridge[i], yr, zt), max(4, int(L / 3.8)))
    t = 2.7                                         # hollow, 2.7 mm of rock (measured level) over it at every height
    zi = z - g
    a0, a1 = inset(inn, 1.9), inset(ridge, 0.9)
    top = zt - 3.6
    fi = (top - zb) / (zt - zb)
    b1 = inset(at(fi), t + 0.4)
    b1 = (min(b1[0], -0.4 + (r[0] + r[1]) / 2), max(b1[1], 0.4 + (r[0] + r[1]) / 2), min(b1[2], -0.4 + (r[2] + r[3]) / 2), max(b1[3], 0.4 + (r[2] + r[3]) / 2))
    core = frustum(a0, zi - 0.1, b1, top)
    # eave studs
    q = inset(r, -eave)
    st = [ball(x, y, z + eave + 0.75, 0.72, seg=10) for y in (q[2], q[3]) for x in np.linspace(q[0] + 2, q[1] - 2, int((q[1] - q[0]) / 4.6))]
    st += [ball(x, y, z + eave + 0.75, 0.72, seg=10) for x in (q[0], q[1]) for y in np.linspace(q[2] + 2, q[3] - 2, int((q[3] - q[2]) / 4.6))]
    return D(U(m), [core]) + U(st), core


def hung_cage(x, y, z, H=12.0, r=3.4, soul=None):
    """Iron cage with its foot at z: a dished floor (45 degrees underneath), bars bent into a dome, a ring on top (z + H + 3).
    soul: optional solid (local, foot at z = 0) sitting in it."""
    b = fdm_pick(0.5, 0.62)
    n = 7
    m = [lathe([(0, -r + 0.9), (0.7, -r + 0.9), (r, 0), (r, 1.0), (0, 1.0)], 0, 0, 0, 28)]
    zc = H - r * 0.9
    for k in range(n):
        c, s = math.cos(2 * math.pi * k / n), math.sin(2 * math.pi * k / n)
        rr = r - b
        m.append(limb([(rr * c, rr * s, 0.6), (rr * c, rr * s, zc), (rr * 0.8 * c, rr * 0.8 * s, zc + r * 0.5), (0.4 * c, 0.4 * s, H)], b, 10))
    for zz in (zc * 0.5, zc):
        m.append(cyl(0, 0, zz - 0.6, r + 0.15, 1.2, 28) - cyl(0, 0, zz - 1, r - fdm_pick(0.85, 1.05), 2.4, 28))
    m += [ball(0, 0, H, 0.95, seg=14), chain((0, 0, H - 0.3), (0.01, 0, H + 3.2), 0.0)]
    if soul is not None:
        m.append(soul)
    return U(m).translate((x, y, z))


@functools.lru_cache(maxsize=None)
def _wraith(kind, quality, fdm):
    """Damned soul: a ragged spirit whose lower body thins into a drifting tail, about 17 mm tall, facing -y.
    kind 0: arms stretched forward, 1: hands clutching the head, 2: hunched, small enough for a cage (8 mm)."""
    r = fdm_pick(0.5, 0.62)
    if kind == 2:
        ops = [("add", Ellipsoid((0, 0.5, 2.4), (1.7, 1.5, 2.4)), 0.0), ("add", Ellipsoid((0, -0.4, 5.6), (1.35, 1.4, 1.7)), 0.5),
               ("sub", Ellipsoid((-0.55, -1.75, 5.9), (0.38, 0.5, 0.35)), 0.1), ("sub", Ellipsoid((0.55, -1.75, 5.9), (0.38, 0.5, 0.35)), 0.1), ("sub", Ellipsoid((0, -1.7, 4.8), (0.42, 0.6, 0.62)), 0.1)]
        for s in (-1, 1):
            ops += [("add", Cone((s * 1.3, 0.2, 3.9), (s * 1.9, -1.2, 2.2), r, r), 0.3), ("add", Cone((s * 1.9, -1.2, 2.2), (s * 0.5, -1.8, 3.0), r, r), 0.3), ("add", Cone((s * 0.8, 0, 0.9), (s * 1.2, -1.7, 1.2), 0.8, 0.8), 0.5)]
        ops.append(("add", Ellipsoid((0, 0, 0.5), (2.0, 2.0, 0.9)), 0.6))
        return field_from_ops(ops, config.vox(0.18), pad=0.6).to_manifold()
    ops = [("add", Ellipsoid((0, 0, 0.0), (3.3, 2.7, 1.2)), 0.0), ("add", Cone((0.5, 0.5, 0.5), (-0.6, 0.2, 4.4), 1.7, 1.3), 1.0), ("add", Cone((-0.6, 0.2, 4.4), (0, 0, 9.4), 1.3, 1.75), 0.8),
           ("add", Ellipsoid((0, 0, 10.6), (2.4, 1.6, 1.9)), 0.7), ("add", Cone((0, -0.3, 11.6), (0, -0.7, 13.0), 0.8, 0.8), 0.5), ("add", Ellipsoid((0, -0.9, 14.6), (1.55, 1.7, 2.1)), 0.4),
           ("add", Cone((-1.2, -1.9, 15.6), (0, -2.45, 15.0), 0.35, 0.35), 0.25), ("add", Cone((1.2, -1.9, 15.6), (0, -2.45, 15.0), 0.35, 0.35), 0.25),
           ("sub", Ellipsoid((-0.68, -2.5, 14.8), (0.46, 0.7, 0.42)), 0.12), ("sub", Ellipsoid((0.68, -2.5, 14.8), (0.46, 0.7, 0.42)), 0.12), ("sub", Ellipsoid((0, -2.4, 13.3), (0.52, 0.9, 0.85)), 0.12)]
    for k in range(7):                              # tatters winding down from the chest
        a = 2 * math.pi * k / 7
        p = [((2.0 - 0.9 * f) * math.cos(a + 1.3 * f), (1.4 - 0.5 * f + 0.2) * math.sin(a + 1.3 * f), 9.6 - 7.6 * f) for f in (0, 0.35, 0.7, 1.0)]
        ops += [("add", Cone(b, c, 0.65, 0.6), 0.45) for b, c in zip(p[:-1], p[1:])]
    for s in (-1, 1):
        sh = (s * 2.0, -0.1, 11.4)
        el, ha = ((s * 2.9, -2.4, 9.8), (s * 1.9, -4.8, 11.4)) if kind == 0 else ((s * 3.6, -1.6, 12.6), (s * 1.75, -1.5, 15.4))
        ops += [("add", Cone(sh, el, 0.75, r + 0.05), 0.4), ("add", Cone(el, ha, r + 0.05, r), 0.3), ("add", Ellipsoid(ha, (0.75, 0.75, 0.95)), 0.3)]
    return field_from_ops(ops, config.vox(0.2), pad=0.6).to_manifold() ^ box(-9, 9, -9, 9, -0.6, 30)


def wraith(x, y, ang, kind=0, z=ZG, s=1.0):
    return turn(_wraith(kind, config.QUALITY, config.FDM).scale(s).translate((0, 0, z)), x, y, ang)


def bones(x, y, rng, z=ZG):
    """Skull and crossed bones on a floor."""
    r = fdm_pick(0.6, 0.72)
    m = [skull(x, y, z + 1.4, 2.9, rng.uniform(-50, 50))]
    for k in range(2):
        a = math.radians(rng.uniform(0, 180))
        px, py = x + rng.uniform(1.6, 2.6) * (1 if k else -1), y + rng.uniform(-1.4, 1.4)
        p, q = (px - 2.1 * math.cos(a), py - 2.1 * math.sin(a), z + 0.35), (px + 2.1 * math.cos(a), py + 2.1 * math.sin(a), z + 0.35)
        m += [rod(p, q, r, 12)] + [ball(e[0] + d * math.sin(a), e[1] - d * math.cos(a), e[2], r + 0.2, seg=12) for e in (p, q) for d in (-0.45, 0.45)]
    return U(m)


def torch(z):
    """Face-local wall sconce: a clawed bracket under a cup of flame."""
    rng = np.random.default_rng(int(z * 7))
    m = [box(-1.0, 1.0, -0.7, 0.6, z - 3.0, z + 1.6), hook([(0, 0.2, z - 2.6), (0, -2.6, z - 2.4), (0, -2.4, z + 0.6)], 0.95, 0.8, 7, 12)]
    m.append(lathe([(0, -0.8), (0.7, -0.8), (1.6, 0.6), (1.6, 1.5), (0, 1.5)], 0, -2.4, z + 0.3, 20))
    return U(m + [flame(0, -2.4, z + 1.6, 5.4, 1.5, rng, 4)])


# ------------------------------------------------------------------ Soul Prison
def warden_desk(x, y, rng):
    """Desk 8 x 15 mm, its front towards -x: ledger, inkwell, candle and skull; two claw-footed pedestals."""
    w, l, h = 3.8, 7.2, 9.6
    t = fdm_min(1.3, 1.4)
    m = [box(-w, w, -l, l, h - t, h), box(-w + 0.6, w - 0.6, -l + 0.5, -l + 4.6, -0.3, h), box(-w + 0.6, w - 0.6, l - 4.6, l - 0.5, -0.3, h), box(w - 2.0, w - 0.7, -l + 1, l - 1, 2.6, h)]
    for s in (-1, 1):
        for zz in (1.2, 4.6):
            m += [box(-w + 0.15, -w + 1.0, s * (l - 2.55) - 1.6, s * (l - 2.55) + 1.6, zz, zz + 2.7), ball(-w + 0.1, s * (l - 2.55), zz + 1.35, 0.62, seg=10)]
    led = [hull([(q, s * a, z) for q in (-1.9, 1.9) for a, z in ((0, 0), (3.0, 0), (2.8, 0.95), (0.3, 0.6))]) for s in (-1, 1)]
    ln = [box(q - 0.15, q + 0.15, s * 1.6 - 1.0, s * 1.6 + 1.0, 0.45, 2) for s in (-1, 1) for q in (-1.1, -0.3, 0.5, 1.3)] if not config.FDM else []
    m.append(D(U(led), ln).rotate((0, 0, 8)).translate((-0.6, 0.4, h - 0.1)))
    m += [lathe([(0, 0), (1.0, 0), (1.0, 1.2), (0.6, 1.6), (0, 1.6)], 1.8, 4.6, h - 0.1, 16), skull(0.2, -5.0, h + 1.4, 2.8, -90)]
    m.append(lathe([(0, 0), (1.3, 0), (1.3, 0.5), (0.75, 0.6), (0.75, 3.0), (0.45, 4.2), (0, 4.4)], -2.2, 5.4, h - 0.1, 16))
    return U(m).translate((x, y, ZG))


def winch(rng, zt):
    """Chain winch against the front wall (local: wall face y = 0, room towards -y): drum between two clawed cheeks, a spoked
    hand wheel, and the chain up to a horned pulley block at zt."""
    y, z = -3.6, ZG + 9.0
    m = [hull([(s * 3.6 + a, b, q) for a in (-0.8, 0.8) for b, q in ((0.4, ZG - 0.3), (-6.0, ZG - 0.3), (y - 1.4, z + 1.8), (y + 1.4, z + 1.8), (0.4, z + 0.5))]) for s in (-1, 1)]
    m += [cyl_x(y, z, 1.9, -3.8, 3.8, 24), cyl_x(y, z, 0.95, -4.8, 6.4, 14)]
    m += [cyl_x(y, z, 2.45, q - 0.65, q + 0.65, 20) for q in (-1.9, -0.6, 0.7, 2.0)]
    R, r = 3.9, fdm_pick(0.6, 0.72)
    whl = [cyl_x(y, z, R, 5.2, 6.6, 32) - cyl_x(y, z, R - 1.25, 0, 9, 32)] + [rod((5.9, y, z), (5.9, y + (R + 1.0) * math.cos(a), z + (R + 1.0) * math.sin(a)), r, 10) for a in np.arange(6) * math.pi / 3 + 0.3]
    whl += [ball(5.9, y + (R + 1.0) * math.cos(a), z + (R + 1.0) * math.sin(a), 0.85, seg=10) for a in np.arange(6) * math.pi / 3 + 0.3] + [cyl_x(y, z, 1.4, 5.0, 6.9, 16)]
    m += whl
    m += [chain((0, y + 1.6, z + 1.4), (0.01, y + 1.9, zt - 0.8), 0.0)]
    m += [hull([(a, b, q) for a in (-1.5, 1.5) for b, q in ((0.4, zt - 3.4), (0.4, zt + 2.4), (y + 0.6, zt - 0.6), (y + 0.6, zt + 1.8))]), cyl_x(y + 1.2, zt + 0.2, 1.9, -1.9, 1.9, 22)]
    m += [hook([(s * 1.0, -1.2, zt + 1.6), (s * 3.4, -1.6, zt + 2.0), (s * 3.2, -1.4, zt + 5.4)], 0.95, TIP(), 7, 10) for s in (-1, 1)]
    return U(m)


def soul_prison(seed=237):
    """Soul Prison (#237), 3x2. Pieces: base, roof."""
    rng = np.random.default_rng(seed)
    ZW = 45.0
    r = (-35.0, 35.0, -22.3, 22.3)
    inn = inset(r, 3.0)                                               # (-32, 32, -19.3, 19.3)
    lim = box(-37.9, 37.9, -25.2, 25.2, 0, 200)
    m = [lava_plate(37.9, 25.2, rng, keep=box(*r, 0, 9)), box(*r, 0, ZW)]
    du, dw, dh = -5.4, 14.0, 37.5                                     # door axis, width, height
    cut = seat_hole(inn, ZG, ZW, 1.7) + [slab_floor(inn, rng), wall_joints(inn, ZG, ZW - 2.5, rng)]
    add, tex = [], []
    # openings: (face, u, z0, w, h); u is face-local
    wins = [("front", 17.0, 20.0, 4.0, 14.0), ("front", 27.0, 20.0, 4.0, 14.0), ("front", -27.0, 20.0, 4.0, 14.0)]
    wins += [("back", u, 20.0, 4.0, 14.0) for u in (-24.0, -8.0, 8.0, 24.0)] + [("left", 6.6, 20.0, 4.0, 14.0), ("right", -6.6, 20.0, 4.0, 14.0)]
    fc = {f: [] for f in ("front", "back", "left", "right")}
    dr, dc = maw(dw, dh, 3.0, horns=False, u=du)
    ins = [outer(dr, "front", r)]                                     # joined after the openings are cut
    cut.append(outer(dc, "front", r))
    fc["front"].append(pointed_shape(du, ZG - 1, dw, dh + 1, -9, 9, grow=2.6))
    for f, u, z0, w, h in wins:
        a, c = slit(u, z0, w, h)
        ins.append(outer(a, f, r))
        cut.append(outer(c, f, r))
        fc[f] += [pointed_shape(u, z0, w, h, -9, 9, grow=2.2), box(u - w / 2 - 1.7, u + w / 2 + 1.7, -9, 9, z0 - 3.0, z0 + 0.1)]
    # trapped faces in the outer walls
    souls = {"front": [(17.0, 9.6, 1, 1.0, -5), (28.6, 8.0, 0, 1.0, 12), (-21.6, 11.0, 0, 1.0, -8), (-28.6, 8.0, 2, 1.0, 6), (22.0, 28.5, 0, 0.9, 8), (-20.4, 27.0, 0, 0.85, -6), (8.2, 32.0, 0, 0.9, -14)],
             "back": [(-24.0, 9.6, 1, 1.0, 6), (-8.6, 8.6, 0, 1.0, -10), (0.0, 25.0, 1, 1.0, 0), (8.0, 9.4, 2, 1.0, 5), (24.4, 9.4, 1, 1.0, -6), (-16.0, 29.0, 0, 0.95, 9), (16.0, 28.6, 2, 0.95, -8)],
             "left": [(-10.0, 10.0, 1, 1.0, 5), (6.4, 9.4, 0, 1.0, -8), (-10.0, 27.0, 2, 1.0, -5), (15.6, 24.0, 0, 0.9, 6)],
             "right": [(10.0, 10.0, 1, 1.0, -5), (-6.4, 9.4, 2, 1.0, 8), (10.0, 27.0, 0, 1.0, 5), (-15.6, 24.0, 0, 0.9, -6)]}
    for i, (f, fs) in enumerate(souls.items()):
        L = (r[1] - r[0]) if f in ("front", "back") else (r[3] - r[2])
        tex.append(outer(basalt_face(L, ZG, ZW - 7.0, rng, cuts=fc[f]), f, r))
        add += [outer(soul_face(*q), f, r) for q in fs]
        add.append(outer(frieze(L, ZW - 6.65, rng, 5 * i), f, r))
    for f, us, H in (("front", (-16.9, 12.2), 40), ("back", (-16.0, 0.0, 16.0), 23), ("left", (-2.0,), 38), ("right", (2.0,), 38)):
        add += [outer(claw(H if u or f != "back" else 17).translate((u, 0, 0)), f, r) for u in us]
    add.append(edge_irons(r, ZG - 0.3, ZW - 0.02))
    # chains swagged between iron rings on the front
    for a, b in (((-32.0, 36.4), (-22.0, 36.4)), ((14.0, 37.0), (31.0, 37.0))):
        add += [outer(U([ball(p[0], -0.6, p[1], 1.15, seg=14) for p in (a, b)] + [chain((a[0], -1.5, a[1]), (b[0], -1.5, b[1]), 1.6)]), "front", r)]
    # cells: four at the back, one on each side; partitions, grates, chains and their souls
    yb, xs = 7.0, 18.6                                                # grate lines
    H = 27.0
    part = [box(x - 1.1, x + 1.1, yb - 1.0, inn[3] + 0.2, ZG - 0.2, ZG + H + 1.6) for x in (-16.0, 0.0, 16.0)]
    part += [box(*sorted((s * (xs - 1.3), s * (inn[1] + 0.2))), yb - 1.2, yb + 1.2, ZG - 0.2, ZG + H + 1.6) for s in (-1, 1)]
    for s in (-1, 1):                                                 # posts where the grates meet
        part += [box(s * xs - 1.7, s * xs + 1.7, yb - 1.7, yb + 1.7, ZG - 0.2, ZG + H + 2.4), hook([(s * xs, yb, ZG + H + 2), (s * xs + 1.2, yb - 1.2, ZG + H + 6), (s * xs - 1.0, yb + 0.6, ZG + H + 9)], 1.4, TIP(), 8, 12)]
    part += [hook([(x, yb, ZG + H + 1.2), (x, yb - 1.6, ZG + H + 4), (x, yb, ZG + H + 7)], 1.2, TIP(), 7, 12) for x in (-16.0, 0.0, 16.0)]
    ins += part
    for x, u in ((-24.6, 0.4), (-8.0, 0.0), (8.0, 0.0), (24.6, -0.4)):
        ins.append(grate(14.2 if abs(x) < 20 else 14.0, H, (u, 7.4)).translate((x, yb, 0)))
    ly = yb - 1.0 - inn[2]
    for s in (-1, 1):
        ins.append(grate(ly + 0.4, H, (s * 3.0, 7.8)).rotate((0, 0, 90 * s)).translate((s * xs, (inn[2] + yb - 1.0) / 2, 0)))
    ins += [wraith(-24.4, 13.4, -6, 0), wraith(8.2, 13.6, 10, 1), wraith(25.6, -5.4, -90, 0), wraith(-8.6, 14.0, -12, 1, s=0.9)]
    ins += [bones(24.4, 13.4, rng), bones(-25.0, -11.6, rng)]
    for x in (-27.6, -8.0, 8.0, 27.8):                                # shackles on the cell walls, under the windows
        ins.append(shackles(x, inn[3], 17.0, 5.0))
    ins += [shackles(inn[0], 0.6, 21.0, 6.6, 90), shackles(inn[1], 1.4, 15.0, 5.0, -90), shackles(inn[0], -14.6, 21.0, 6.6, 90)]
    for f, fs in (("back", [(-16.4 + 8.0 + 4.6, 26.0, 0, 0.8, 0), (12.6, 27.0, 0, 0.8, 0), (-19.4, 28.0, 0, 0.8, 0), (19.4, 28.0, 0, 0.8, 0)]), ("front", [(-7.6, 30.0, 1, 0.9, 6), (17.0, 12.0, 0, 0.9, -8), (24.4, 13.0, 1, 0.9, 5), (-24.4, 14.0, 2, 0.9, 0)]),
                  ("left", [(-6.0, 11.0, 1, 0.9, 4), (4.0, 30.0, 0, 0.9, 0)]), ("right", [(-12.0, 12.0, 1, 0.9, -4), (12.6, 13.0, 0, 0.9, 6), (-13.0, 29.0, 0, 0.9, 0)])):
        ins += [inner(soul_face(*q), f, inn) for q in fs]
    ins += [warden_desk(12.8, -3.6, rng), inner(winch(rng, ZG + 32.0), "front", inn).translate((8.6, 0, 0))]
    ins += [inner(torch(ZG + 22.0).translate((-15.2 + 0.4, 0, 0)), "front", inn)]
    base = U([D(U(m + tex + add), cut)] + ins) ^ lim
    # ---- roof
    rd = (-19.0, 19.0, -1.7, 1.7)
    roof, core = hip_cover(r, inn, ZW, 25.0, rd, rng, layers=6, ribs=((-20.0, -7.0, 7.0, 20.0), ()))
    zt = ZW + 28.0
    x = [frustum((-20.0, 20.0, -2.4, 2.4), zt - 2.0, (-20.0, 20.0, -2.4, 2.4), zt - 0.4), frustum((-20.0, 20.0, -2.4, 2.4), zt - 0.41, (-19.0, 19.0, -1.3, 1.3), zt + 1.2)]
    for i, q in enumerate(np.linspace(-15.0, 15.0, 7)):
        h = 8.5 if i % 2 else 5.4
        x += [ball(q, 0, zt + 0.8, 1.6, (1.1, 1, 0.7), 14), hook([(q, 0, zt), (q + 0.5, 0.6, zt + h * 0.6), (q - 0.4 * np.sign(q), 0, zt + h)], 1.25, TIP(), 8, 12)]
    for s in (-1, 1):
        x += [hook([(s * 18.5, 0, zt - 0.6), (s * 24.5, 0, zt + 1.0), (s * 22.5, 0, zt + 10.0)], 1.9, TIP(), 11, 14)]
    # dormers: a soul screams out of a pointed gable on both long sides
    for s in (-1, 1):
        g = [pointed_shape(0, ZW + 5.0, 9.0, 13.0, -17.4, -4.0, grow=1.2), hull([(q, -17.8, z) for q, z in ((-6.4, ZW + 4.4), (6.4, ZW + 4.4), (-6.0, ZW + 5.8), (6.0, ZW + 5.8))] + [(q, -8.0, z) for q, z in ((-6.4, ZW + 4.4), (6.4, ZW + 4.4), (-6.0, ZW + 5.8), (6.0, ZW + 5.8))])]
        g = D(U(g), [pointed_shape(0, ZW + 5.9, 8.4, 11.6, -30, -16.2)])
        g = U([g, soul_face(0, ZW + 11.4, 0, 1.15).translate((0, -16.4, 0))] + [hook([(q * 5.0, -15.6, ZW + 13.0), (q * 9.0, -16.4, ZW + 14.0), (q * 7.6, -16.0, ZW + 20.0)], 1.35, TIP(), 9, 12) for q in (-1, 1)])
        x.append(turn(g, 0, 0, 0 if s < 0 else 180))
    roof = U([roof, D(U(x), [core])]) ^ (lim ^ box(-99, 99, -99, 99, ZW - 1.7, 200))
    return {"base": base, "roof": roof}


soul_prison.open_view = (("roof",),)
soul_prison.open_el = 60.0


# ------------------------------------------------------------------ Hall of Torment
def rack(x, y, ang=0.0):
    """Rack 7.6 x 17 mm: plank bed on a beam frame, a roller with handspikes at each end, ropes to four cuffs."""
    r = fdm_pick(0.55, 0.68)
    m = [box(s * 3.2 - 0.7, s * 3.2 + 0.7, -8.2, 8.2, 4.6, 6.6) for s in (-1, 1)] + [box(-3.2, 3.2, -6.0, 6.0, 5.0, 6.1)]
    m += [box(s * 3.2 - 0.9, s * 3.2 + 0.9, q * 7.2 - 0.9, q * 7.2 + 0.9, -0.3, 7.4) for s in (-1, 1) for q in (-1, 1)]
    m += [box(-3.2, 3.2, q * 7.2 - 0.6, q * 7.2 + 0.6, 1.4, 2.8) for q in (-1, 1)] + [box(-0.7, 0.7, -7.2, 7.2, 1.4, 2.7)]
    m = [D(U(m), [box(u - 0.17, u + 0.17, -6.1, 6.1, 5.8, 9) for u in (-1.5, 0.0, 1.5)])] if not config.FDM else m
    for q in (-1, 1):
        m += [cyl_x(q * 7.2, 6.9, 1.25, -3.9, 3.9, 20)] + [cyl_x(q * 7.2, 6.9, 1.6, u - 0.45, u + 0.45, 18) for u in (-1.7, 1.7)]
        a = [math.radians(d) for d in (35, 125)]
        m += [rod((s * 4.1, q * 7.2 - 2.6 * math.cos(t), 6.9 - 2.6 * math.sin(t)), (s * 4.1, q * 7.2 + 2.6 * math.cos(t), 6.9 + 2.6 * math.sin(t)), r, 10) for t in a for s in (1,)] + [cyl_x(q * 7.2, 6.9, 1.1, 3.8, 4.8, 14)]
        for s in (-1, 1):                           # ropes and open cuffs
            m += [limb([(s * 1.7, q * 6.4, 7.4), (s * 1.6, q * 4.4, 6.5), (s * 1.5, q * 3.4, 6.4)], r, 10), (cyl(s * 1.5, q * 2.4, 6.0, 1.25, 1.3, 20) - cyl(s * 1.5, q * 2.4, 6.1 + 0.4, fdm_pick(0.6, 0.55), 3, 16))]
    return turn(U(m).translate((0, 0, ZG)), x, y, ang)


def torment_wheel(R=7.2):
    """Upright breaking wheel in front of a wall (face-local, wall face y = 0): studded rim, eight spokes, four cuffs, two raking
    posts and a cradle block under the rim."""
    r = fdm_pick(0.68, 0.78)
    z = ZG + R + 2.6
    yw = -3.6
    m = [cyl_y(0, z, R, yw - 1.0, yw + 1.0, 56) - cyl_y(0, z, R - 1.7, yw - 3, yw + 3, 48), cyl_y(0, z, 1.9, yw - 1.7, 0.4, 24), cyl_y(0, z, 1.0, yw - 2.4, yw, 16)]
    for k in range(8):
        a = math.radians(45 * k + 22.5)
        m.append(rod((0, yw, z), ((R - 0.8) * math.cos(a), yw, z + (R - 0.8) * math.sin(a)), r, 12))
        b = math.radians(45 * k)
        m.append(ball((R - 0.85) * math.cos(b), yw - 1.0, z + (R - 0.85) * math.sin(b), 0.62, seg=10))
    for a in (40, 140, 220, 320):                   # leather cuffs across the rim
        a = math.radians(a)
        m.append(box(-1.0, 1.0, yw - 1.45, yw + 1.0, -0.8, 0.8).rotate((0, -math.degrees(a), 0)).translate(((R - 0.85) * math.cos(a), 0, z + (R - 0.85) * math.sin(a))))
    m.append(hull([(s * a, y, q) for s in (-1, 1) for y in (yw - 1.6, 0.3) for a, q in ((4.4, ZG - 0.3), (4.4, ZG + 1.4), (3.0, ZG + 3.6))]) - cyl_y(0, z, R - 0.3, yw - 1.1, yw + 1.1, 56))
    for s in (-1, 1):                               # raking posts from the floor to the hub, behind the wheel
        m.append(hull([(s * 5.6 + a, b, ZG - 0.3) for a in (-0.9, 0.9) for b in (-1.9, 0.3)] + [(s * 0.6 + a, b, z + 0.6) for a in (-0.9, 0.9) for b in (-1.9, 0.3)]))
    return U(m)


def iron_maiden(x, y, ang):
    """Iron maiden 25 mm tall: a coffin in the shape of a crowned fiend, both spiked doors standing open, nobody inside."""
    k = 0.84
    prof = [(3.3, 0.0), (3.3, 1.6), (3.0, 2.0), (4.0, 8.0), (4.5, 14.6), (3.9, 17.4), (2.2, 18.9)]
    body = lathe([(0, 0)] + prof + [(0, 18.9)], seg=40).scale((1, k, 1))
    cav = lathe([(0, 2.4)] + [(a - 1.25, max(b, 2.4)) for a, b in prof[2:6]] + [(1.3, 17.6), (0, 17.9)], seg=40).scale((1, k * 0.94, 1))
    shell = D(body, [cav])
    front = box(-9, 9, -9, -0.6, 2.0, 17.3)
    sp = fdm_pick(0.34, 0.5)
    spike = lambda u, v, z, d, L: spike_rod((u, v, z), (u, v + d * L, z), fdm_pick(0.62, 0.75), sp)
    back = U([D(shell, [front])] + [spike(u, 2.6 + 0.2, z, -1, 2.0) for u in (-1.2, 1.2) for z in (6.0, 9.4, 12.8)])
    out = [back]
    leaf = shell ^ front
    for s, op in ((-1, 100), (1, 72)):
        half = leaf ^ box(*sorted((s * 0.12, s * 9)), -9, 0, 0, 30)
        dress = [ball(s * q, -4.2 * k + dy, z, 0.6, seg=10) for q, dy, z in ((1.6, 0.5, 5.0), (1.8, 0.3, 9.4), (1.9, 0.1, 13.8))]
        half = U([half] + [spike(s * u, -3.2, z, 1, 2.1) for u in (1.6,) for z in (6.4, 10.0, 13.6)] + dress)
        hx = s * 4.1
        out.append(half.translate((-hx, 0.6, 0)).rotate((0, 0, s * op)).translate((hx, -0.6, 0)))
        out += [cyl(hx + s * 0.1, -0.5, z, 0.95, 2.4, 14) for z in (3.6, 9.0, 13.4)]
        out.append(cyl(hx + s * 0.1, -0.5, 0.0, 0.75, 15.6, 12))
    # stern horned head
    hz = 21.0
    out += [ball(0, 0, hz, 2.5, (0.95, 0.95, 1.12), 28), cyl(0, 0, 18.2, 2.1, 2.0, 24), hull([(a, b, z) for a, b, z in ((-0.5, -2.2, hz + 0.7), (0.5, -2.2, hz + 0.7), (0, -3.0, hz - 0.7), (-0.7, -2.0, hz - 0.8), (0.7, -2.0, hz - 0.8))])]
    out = [D(U(out), [ball(q * 1.05, -2.45, hz + 0.35, 0.6, (1.1, 1, 0.65), 12) for q in (-1, 1)] + [box(-1.1, 1.1, -3.2, -1.9, hz - 1.95, hz - 1.35)])]
    out += [limb([(q * 0.4, -2.25, hz + 0.9), (q * 1.9, -1.75, hz + 1.6)], [0.5, 0.5], 10) for q in (-1, 1)]
    out += [hook([(q * 1.7, 0, hz + 1.4), (q * 4.0, -0.2, hz + 1.8), (q * 3.4, 0, hz + 5.2)], 0.95, TIP(), 8, 12) for q in (-1, 1)]
    out.append(cyl(0, 0, -0.3, 4.6, 1.5, 8).rotate((0, 0, 22.5)).scale((1, 0.92, 1)))
    return turn(U(out).translate((0, 0, ZG)), x, y, ang)


def spike_rod(a, b, ra, rb):
    """Straight spike from a to b with rounded ends."""
    return limb([a, b], [ra, rb], 12)


def fire_basket(x, y, rng, h=6.6, irons=True):
    """Claw-footed brazier heaped with coals and flame; irons: three branding irons heating in it."""
    m = [lathe([(0, h - 3.2), (0.9, h - 3.2), (3.1, h - 0.6), (3.1, h + 0.8), (2.2, h + 0.8), (2.0, h), (0, h)], seg=32), cyl(0, 0, 0.6, 0.95, h - 2.6, 16)]
    for k in range(3):
        a = 120 * k + 20
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        m.append(hook([(0.3 * c, 0.3 * s, 3.6), (2.6 * c, 2.6 * s, 4.6), (2.9 * c, 2.9 * s, 0.4)], 0.8, 0.8, 8, 12))
        m.append(ball(3.0 * c, 3.0 * s, 0.3, 0.95, (1, 1, 0.8), 12))
    m += [ball(rng.uniform(-1.5, 1.5), rng.uniform(-1.5, 1.5), h + 0.3, rng.uniform(0.75, 1.0), (1, 1, 0.8), 10) for _ in range(7)]
    m.append(flame(0, 0, h + 0.2, 5.4, 1.6, rng, 5))
    r = fdm_pick(0.5, 0.62)
    if irons:
        for a, L in ((150, 6.6), (195, 7.4), (245, 6.8)):
            c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
            p, q = np.array([1.0 * c, 1.0 * s, h + 0.4]), np.array([(1.0 + L * 0.66) * c, (1.0 + L * 0.66) * s, h + 0.4 + L * 0.75])
            m += [rod(p, q, r, 10), rod(p + (q - p) * 0.72, q, r + 0.3, 10), ball(*q, r + 0.45, seg=12)]
    return U(m).translate((x, y, ZG))


def tool_board(L, z, rng):
    """Face-local wall board with hanging tools: tongs, hook, saw and key ring."""
    r = fdm_pick(0.5, 0.62)
    y = -1.1
    m = [box(-L / 2, L / 2, -0.8, 0.5, z, z + 1.8), box(-L / 2, L / 2, -0.8, 0.5, z - 9.0, z - 7.6)]
    us = np.linspace(-L / 2 + 1.8, L / 2 - 1.8, 4)
    m += [cyl_y(u, z + 0.9, 0.75, -1.9, 0.2, 12) for u in us]
    u = us[0]                                       # tongs
    m += [limb([(u - 0.5, y, z + 0.6), (u + 0.75, y, z - 4.0), (u - 0.5, y, z - 7.4)], r, 10), limb([(u + 0.5, y, z + 0.6), (u - 0.75, y, z - 4.0), (u + 0.5, y, z - 7.4)], r, 10)]
    u = us[1]                                       # hook on a chain
    m += [ball(u, -0.75, z - 0.6 - 1.3 * k, 0.9, ((0.65, 0.9, 1.05) if k % 2 else (1.0, 0.75, 1.0)), 10) for k in range(4)] + [limb([(u, y, z - 5.0), (u, y, z - 7.4), (u + 0.9, y, z - 8.6), (u + 1.9, y, z - 7.4)], [r, r, r, r - 0.05], 10)]
    u = us[2]                                       # saw
    m += [hull([(u + a, b, z + c) for b in (-1.3, 0.1) for a, c in ((-0.6, 0.2), (0.6, 0.2), (-1.2, -7.6), (0.9, -7.6))]), box(u - 1.6, u + 1.5, -1.6, 0.1, z - 9.8, z - 7.5)]
    m += [hull([(u - 0.8 - 0.07 * k, b, z - 1.0 - 1.4 * k + c) for b in (-1.2, 0.1) for c in (0.0, -1.2)] + [(u - 1.65 - 0.07 * k, b, z - 1.6 - 1.4 * k) for b in (-1.2, 0.1)]) for k in range(4)]
    u = us[3]                                       # ring of keys
    m += [cyl_y(u, z - 1.4, 2.0, -1.5, -0.2, 24) - cyl_y(u, z - 1.4, 2.0 - fdm_pick(0.9, 1.05), -3, 1, 20), cyl_y(u, z - 1.4, 1.3, -0.4, 0.3, 14)]
    m += [box(u + d - 0.45, u + d + 0.45, -1.4, 0.2, z - 7.0 + e, z - 2.6) for d, e in ((-1.0, 0.0), (0.7, 0.9))] + [box(u + d - 0.4, u + d + 1.3, -1.4, 0.2, z - 7.0 + e, z - 5.9 + e) for d, e in ((-1.0, 0.0), (0.7, 0.9))]
    return U(m)


def hull_rods(a, b, w, r):
    """Slat between two horizontal rods at (y, z) = a and b, half-width w: round edges, no knife edge."""
    return Manifold.batch_hull([cyl_x(*a, r, -w, w, 16), cyl_x(*b, r, -w, w, 16)])


def torture_works(seed=238):
    """Hall of Torment (#238), 2x2. Pieces: base, roof. A forecourt with two gibbets lies before the door."""
    rng = np.random.default_rng(seed)
    ZW = 45.0
    r = (-22.2, 22.2, -15.4, 22.3)
    inn = inset(r, 3.0)                                               # (-19.2, 19.2, -12.4, 19.3)
    lim = box(-25.2, 25.2, -25.2, 25.2, 0, 200)
    m = [lava_plate(25.2, 25.2, rng, keep=box(*r, 0, 9)), box(*r, 0, ZW)]
    dw, dh = 13.0, 33.6
    cut = seat_hole(inn, ZG, ZW, 1.7) + [slab_floor(inn, rng), wall_joints(inn, ZG, ZW - 2.5, rng)]
    dr, dc = maw(dw, dh, 3.0, horns=False)
    ins, add, tex = [outer(dr, "front", r)], [], []
    cut.append(outer(dc, "front", r))
    fc = {"front": [pointed_shape(0, ZG - 1, dw, dh + 1, -9, 9, grow=2.6)], "back": [], "left": [], "right": []}
    for f, u, z0, w, h in (("back", -14.0, 19.0, 4.0, 14.0), ("back", 14.0, 19.0, 4.0, 14.0), ("left", 10.0, 21.0, 4.0, 13.0), ("left", -10.0, 21.0, 4.0, 13.0), ("right", -10.0, 21.0, 4.0, 13.0), ("right", 10.0, 21.0, 4.0, 13.0)):
        a, c = slit(u, z0, w, h)
        ins.append(outer(a, f, r))
        cut.append(outer(c, f, r))
        fc[f] += [pointed_shape(u, z0, w, h, -9, 9, grow=2.2), box(u - w / 2 - 1.7, u + w / 2 + 1.7, -9, 9, z0 - 3.0, z0 + 0.1)]
    # back wall: a great wheel of torment in relief, the sign of the house
    wh = [cyl_y(0, 24.0, 7.4, -1.5, 0.5, 56) - cyl_y(0, 24.0, 5.8, -9, 9, 48), cyl_y(0, 24.0, 1.9, -2.0, 0.5, 24)]
    wh += [box(-0.75, 0.75, -1.1, 0.5, 0, 6.6).rotate((0, 45 * k, 0)).translate((0, 0, 24.0)) for k in range(8)]
    wh += [hook([(7.0 * math.sin(a), -0.6, 24.0 + 7.0 * math.cos(a)), (8.6 * math.sin(a + 0.05), -1.4, 24.0 + 8.6 * math.cos(a + 0.05)), (9.6 * math.sin(a + 0.28), -0.9, 24.0 + 9.6 * math.cos(a + 0.28))], 1.0, TIP(), 6, 10) for a in np.arange(8) * math.pi / 4 + math.pi / 8]
    add.append(outer(U(wh), "back", r))
    fc["back"].append(cyl_y(0, 24.0, 7.0, -9, 9, 48))
    souls = {"front": [(-13.8, 10.0, 0, 1.0, 6), (14.2, 11.0, 0, 1.0, -8), (-14.6, 31.0, 2, 0.95, 5), (13.6, 30.0, 0, 1.0, 8)], "back": [(-13.6, 9.0, 1, 1.0, -5), (13.8, 9.2, 1, 1.0, 5), (0.0, 9.6, 0, 1.1, 0)],
             "left": [(10.0, 10.6, 1, 1.0, 5), (-10.4, 10.0, 2, 1.0, -6)], "right": [(-10.0, 10.4, 1, 1.0, -5), (10.4, 10.0, 0, 1.0, 7)]}
    for i, (f, fs) in enumerate(souls.items()):
        L = (r[1] - r[0]) if f in ("front", "back") else (r[3] - r[2])
        tex.append(outer(basalt_face(L, ZG, ZW - 7.0, rng, cuts=fc[f]), f, r))
        add += [outer(soul_face(*q), f, r) for q in fs]
        add.append(outer(frieze(L, ZW - 6.65, rng, 4 * i + 2), f, r))
    add += [outer(claw(38), f, r) for f in ("left", "right")]
    add.append(edge_irons(r, ZG - 0.3, ZW - 0.02))
    ins.append(outer(horned_mask(0.86).translate((0, -1.2, ZG + dh + 2.6)), "front", r))
    # instruments, set round a clear disc for a 25 mm base
    ins += [rack(-15.0, 3.8), inner(torment_wheel(), "back", inn).translate((-2.6, 0, 0)), iron_maiden(13.4, 13.6, -38), fire_basket(15.6, -8.6, rng)]
    ins += [inner(tool_board(17.0, ZG + 22.0, rng).translate((0.4, 0, 0)), "left", inn)]
    ins += [shackles(inn[1], 1.0, 17.0, 6.0, -90), inner(torch(ZG + 23.0).translate((13.6, 0, 0)), "front", inn), inner(torch(ZG + 23.0).translate((-13.6, 0, 0)), "front", inn)]
    ins += [inner(soul_face(-15.0, 10.4, 0, 0.9), "front", inn), inner(soul_face(12.0, 29.0, 1, 0.9, 5), "back", inn), inner(soul_face(-15.6, 10.0, 2, 0.9, 5), "back", inn), inner(soul_face(2.0, 32.0, 1, 0.9, -4), "right", inn), inner(soul_face(3.0, 33.0, 0, 0.9, 4), "back", inn)]
    # cage on a claw arm inside
    cx, cy, zc = 14.0, 2.6, ZG + 15.6
    ins += [hook([(inn[1] + 0.8, cy, zc + 10.0), (inn[1] - 1.8, cy, zc + 22.6), (cx - 0.6, cy, zc + 17.4), (cx - 0.4, cy, zc + 14.0)], 1.7, 0.95, 12, 12), hung_cage(cx, cy, zc, 11.4, 3.5, wraith(0, 0, -60, 2, 0.7))]
    # gibbets in the forecourt
    for s in (-1, 1):
        px, py, gx, gy, zt = s * 22.8, -22.4, s * 15.8, -20.7, 36.0
        ins += [box(px - 1.3, px + 1.3, py - 1.3, py + 1.3, 1.0, zt + 2.0), hull([(px + a * k, py + b * k, z) for a in (-1, 1) for b in (-1, 1) for k, z in ((2.3, 1.0), (2.3, ZG + 1.2), (1.3, ZG + 4.4))]), hook([(px, py, zt + 1.0), (px + s * 0.6, py, zt + 5.0), (px - s * 1.6, py, zt + 9.0)], 1.45, TIP(), 9, 12)]
        ins += [hull([(px - s * a, py + b * 0.0 + q, z) for b in (0,) for a, y0 in ((0.4, 0),) for q in (-1.0, 1.0) for z in (zt - 1.1, zt + 1.1)] + [(gx - s * 1.2, gy + q, z) for q in (-1.0, 1.0) for z in (zt - 1.0, zt + 0.8)])]
        ins += [limb([(px - s * 0.6, py, zt - 6.6), (px - s * 5.2, py + 1.2, zt - 0.8)], 0.95, 12), hook([(gx - s * 0.8, gy, zt), (gx - s * 3.0, gy, zt + 0.6), (gx - s * 2.6, gy, zt + 4.4)], 1.05, TIP(), 7, 12)]
        ins.append(hung_cage(gx, gy, 19.0, 11.4, 3.4, wraith(0, 0, s * 20, 2, 0.7) if s < 0 else U([skull(0, -0.2, 2.6, 3.0, -15), limb([(-1.6, 0.9, 1.3), (1.6, 1.2, 1.3)], 0.65, 12)])))
        ins.append(cyl(gx, gy, 33.0, fdm_pick(0.6, 0.7), 2.4, 12))
    ins += [bones(16.0, -20.6, rng, ZG + 0.1), ball(-16.0, -20.6, ZG, 1.8, (1.2, 0.9, 0.5), 16)]
    base = U([D(U(m + tex + add), cut)] + ins) ^ lim
    # ---- roof with a smoke lantern and four hooded vents
    yc = (r[2] + r[3]) / 2
    rd = (-5.4, 5.4, yc - 5.4, yc + 5.4)
    roof, core = hip_cover(r, inn, ZW, 21.0, rd, rng, layers=5, ribs=((), ()))
    zt = ZW + 24.0
    at = lambda q: tuple(v + q0 for v, q0 in zip(q, (0, 0, yc, yc)))
    sq = lambda a: at((-a, a, -a, a))
    lan = [frustum(sq(6.2), zt - 1.0, sq(6.2), zt + 0.6), box(*sq(4.9), zt - 1.0, zt + 10.0), frustum(sq(4.9), zt + 9.0, sq(6.6), zt + 10.7), frustum(sq(6.6), zt + 10.69, sq(6.6), zt + 11.9), frustum(sq(6.0), zt + 11.8, sq(0.9), zt + 20.0)]
    lcut = [frustum(sq(3.3), zt - 6.0, sq(3.3), zt + 7.4), frustum(sq(3.3), zt + 7.39, sq(0.3), zt + 11.2)]
    lcut += [turn(pointed_shape(0, zt + 1.4, 5.0, 7.0, -9, 9), 0, 0, a).translate((0, yc, 0)) for a in (0, 90)]
    lx = [hook([(0, yc, zt + 19.0), (0.4, yc, zt + 24.0), (-0.6, yc, zt + 28.0)], 1.3, TIP(), 8, 12)]
    for i in (-1, 1):
        for j in (-1, 1):
            lx.append(limb([(i * 6.0, yc + j * 6.0, zt + 12.0), (i * 0.8, yc + j * 0.8, zt + 20.0)], 0.85, 12))
            lx += [ball(i * a, yc + j * b, zt + 11.3, 0.7, seg=10) for a, b in ((6.6, 1.9), (6.6, 4.4), (1.9, 6.6), (4.4, 6.6))]
            lx.append(hook([(i * 5.4, yc + j * 5.4, zt + 11.0), (i * 7.4, yc + j * 7.4, zt + 12.6), (i * 5.8, yc + j * 5.8, zt + 18.0)], 1.35, TIP(), 9, 12))
    lx += [turn(glyph(3 + 2 * q, 3.4, 4.0, -0.55, 0.5).rotate((-41, 0, 0)).translate((0, -5.1, zt + 13.2)), 0, 0, 90 * q).translate((0, yc, 0)) for q in range(4)]
    br = fdm_pick(0.65, 0.75)
    lx += [cyl(*p, zt + 1.0, br, 7.0, 12) for p in ((0, yc - 4.1), (0, yc + 4.1), (4.1, yc), (-4.1, yc))]
    vent, vcut, vx = [], [], []
    for a, d in ((0, r[3] - yc), (180, r[3] - yc), (90, r[1]), (-90, r[1])):
        zv = ZW + 6.4
        yv = -(d - 2.6)                                               # front of the hood, on the slope
        vent.append(turn(pointed_shape(0, zv - 3.0, 5.0, 12.4, yv, yv + 12.0, grow=1.7), 0, 0, a).translate((0, yc, 0)))
        vcut.append(turn(pointed_shape(0, zv + 0.6, 5.0, 8.8, yv - 5, yv + 12.0), 0, 0, a).translate((0, yc, 0)))
        lv = [hull_rods((yv + 0.9, zv + z), (yv + 2.3, zv + z + 1.7), 3.1, fdm_pick(0.7, 0.85)) for z in (0.6, 3.9, 7.2)]
        vx.append(turn(U(lv) ^ pointed_shape(0, zv + 0.4, 5.0, 9.0, yv, yv + 5, grow=0.3), 0, 0, a).translate((0, yc, 0)))
        vx.append(turn(U([hook([(q * 3.6, yv + 1.6, zv + 6.4), (q * 7.2, yv + 0.6, zv + 7.4), (q * 5.8, yv + 1.0, zv + 13.0)], 1.25, TIP(), 9, 12) for q in (-1, 1)] + [skull(0, yv + 0.2, zv + 11.0, 3.4)]), 0, 0, a).translate((0, yc, 0)))
    roof = U([D(U([roof, D(U(vent + vx[1::2]), [core]), U(lan)]), lcut + vcut)] + lx + vx[0::2]) ^ (box(-25.2, 25.2, -25.2, 25.2, ZW - 1.7, 300))
    return {"base": base, "roof": roof}


torture_works.open_view = (("roof",),)
torture_works.open_el = 60.0


# ------------------------------------------------------------------ Blood Arena
FZ = 3.6                                           # arena floor
RF, RW = 25.7, 29.4                                # radius of the floor, radius of the arena wall
HB = 35.2                                          # half-size of the stands
TIERS = ((RW, 13.0), (33.4, 17.0), (38.0, 21.0), (43.0, 25.0))      # (inner radius, seat height)


def beast_gate(rng):
    """Gatehouse on the +y side: a fanged mouth to the arena and one to the outside, a slot for the loose portcullis (open at the
    top) and a bridge over the lava. Returns (solids, dress, cutters); foot at the arena floor."""
    y0, y1, w, h, x = 28.2, 35.8, 14.0, 32.0, 11.6
    zt = FZ + 38.0
    dz = FZ - ZG
    s = [box(-x, x, y0, y1, 0, zt), hull([(q * a, b, z) for q in (-1, 1) for a, b, z in ((x + 0.0, y0 - 0.0, zt - 1.6), (x + 1.3, y0 - 1.3, zt), (x + 1.3, y0 - 1.3, zt + 1.6), (x, y1, zt - 1.6), (x + 1.3, y1 + 1.3, zt), (x + 1.3, y1 + 1.3, zt + 1.6))])]
    a, c = maw(w, h, 3.0, L=3.6)
    d = [a.translate((0, y0, dz)), a.rotate((0, 0, 180)).translate((0, y1, dz))]
    cut = [pointed_shape(0, FZ, w, h, y0 - 9, y1 + 9), box(-8.7, 8.7, 30.8, 33.1, FZ, zt + 9)]
    br = [box(-7.6, 7.6, 24.6, 37.9, 0, FZ)]
    br = [D(U(br), [box(-6.4, 6.4, b - 0.2, b + 0.2, FZ - 0.35, FZ + 1) for b in np.arange(26.0, 37.0, 2.2)])] + [ball(q * 7.0, b, FZ, 0.65, seg=10) for q in (-1, 1) for b in np.arange(25.6, 28.0, 1.8)]
    for q in (-1, 1):                               # flanking talons, crown of horns
        d += [hook([(q * (x - 0.6), y0 - 0.4, 0.8), (q * (x + 0.4), y0 - 2.2, 16.0), (q * (x - 1.4), y0 - 0.2, 30.0), (q * (x - 0.2), y0 - 1.6, 37.0)], 1.7, TIP(), 14, 12)]
        d += [hook([(q * x, yy, zt + 0.8), (q * (x + 2.0), yy, zt + 5.0), (q * (x - 1.6), yy, zt + 10.5)], 1.75, TIP(), 10, 14) for yy in (y0 + 0.6, y1 - 0.6)]
    d += [hook([(u, yy, zt + 1.0), (u, yy + b, zt + 3.6), (u, yy - b * 0.4, zt + 6.4)], 1.2, TIP(), 7, 12) for u in (-7.6, -3.8, 0.0, 3.8, 7.6) for yy, b in ((y0 + 0.4, -0.9), (y1 - 0.4, 0.9))]
    # sides of the gatehouse
    for q in (-1, 1):
        d += [turn(soul_face(0.0, 29.0, 0, fdm_pick(0.95, 1.1)), 0, 0, 90 * q).translate((q * x, (y0 + y1) / 2 + 0.4, 0))]
        d += [turn(basalt_face(y1 - y0 - 0.6, 14.0, zt - 2.0, rng), 0, 0, 90 * q).translate((q * x, (y0 + y1) / 2, 0))]
    return s + br, d, cut


def portcullis():
    """Loose portcullis for a beast gate, standing in its slot: spiked bars, cross bars, a head beam with a skull to lift it by."""
    y, r = 31.95, fdm_pick(0.72, 0.8)
    t = 0.85
    zt = FZ + 40.6
    m = [box(-8.3, 8.3, y - t, y + t, z, z + 1.7) for z in np.arange(FZ + 4.4, zt - 6.0, 6.6)] + [box(-8.3, 8.3, y - t, y + t, zt - 3.0, zt)]
    for u in np.linspace(-7.5, 7.5, 6):
        m += [box(u - r, u + r, y - t, y + t, FZ + 2.6, zt - 1), hull([(u + a, b, FZ + 2.61) for a in (-r - 0.25, r + 0.25) for b in (y - t, y + t)] + [(u + a, y + b, FZ + 0.1) for a in (-0.45, 0.45) for b in (-0.45, 0.45)])]
        m += [ball(u, y - t, z + 0.85, 0.62, (1, 0.5, 1), 10) for z in np.arange(FZ + 4.4, zt - 6.0, 6.6)]
    m += [hook([(q * 7.4, y, zt - 0.8), (q * 9.0, y, zt + 1.6), (q * 7.4, y, zt + 5.0)], 1.0, TIP(), 8, 12) for q in (-1, 1)]
    m += [box(-2.0, 2.0, y - t, y + t, zt - 1, zt + 2.6), skull(0, y - 0.3, zt + 3.2, 4.0)]
    return U(m) ^ box(-20, 20, 0, y + t, 0, 200)       # flat back: prints lying down


def lord_box(rng):
    """The lord's box over the back of the arena wall. Returns (solids, dress, post positions, height of the posts)."""
    zb, zp, x = 23.0, 51.0, 13.4
    yf, yb = 25.6, HB
    s = [box(-x, x, RW - 0.4, yb, 0, zb), hull([(q * x, b, z) for q in (-1, 1) for b, z in ((RW, 17.2), (RW, zb), (yf, 20.8), (yf, zb))])]
    s += [box(-x, x, yf, yf + 1.5, zb - 0.1, zb + 4.4), box(-x, x, yf - 0.5, yf + 1.9, zb + 4.2, zb + 5.6)] + [box(*sorted((q * (x - 1.5), q * x)), yf, yb, zb - 0.1, zb + 4.4) for q in (-1, 1)] + [box(*sorted((q * (x - 1.9), q * (x + 0.4))), yf, yb, zb + 4.2, zb + 5.6) for q in (-1, 1)]
    s = [D(U(s), [flags(-x + 2, x - 2, yf + 2, yb - 0.6, zb, rng, 4.4).translate((0, 0, 0))])]
    d = []
    # front of the parapet: devil mask, marks and fangs; the banner of the house below
    d.append(horned_mask(1.0).translate((0, yf + 0.2, zb + 1.6)))
    d += [glyph(k, 2.9, 3.2, -0.65, 0.3).translate((u, yf, zb + 0.6)) for k, u in enumerate((-10.4, -6.9, 6.9, 10.4))]
    ban = hull([(q * a, b, z) for q in (-1, 1) for a, z in ((3.6, 17.6), (3.6, 9.0), (0.3, 5.6)) for b in (RW - 2.0, RW + 0.8)])
    d += [ban, glyph(4, 4.6, 6.2, RW - 2.75, RW - 1.5, fdm_pick(0.9, 1.2)).translate((0, 0, 9.4)), cyl_x(RW - 1.4, 17.6, 1.1, -5.0, 5.0, 16)]
    # throne
    y = 31.6
    th = [box(-3.6, 3.6, y - 2.8, yb - 0.4, zb - 0.1, zb + 1.2), box(-2.7, 2.7, y - 1.8, yb - 0.6, zb, zb + 5.6), hull([(q * a, b, z) for q in (-1, 1) for b in (y + 1.4, yb - 0.6) for a, z in ((2.7, zb), (3.2, zb + 13.0), (1.0, zb + 18.0))])]
    th += [box(*sorted((q * 2.2, q * 3.5)), y - 2.0, yb - 0.7, zb, zb + 8.2) for q in (-1, 1)] + [ball(q * 2.9, y - 2.0, zb + 8.0, 1.05, seg=14) for q in (-1, 1)]
    th += [hook([(q * 2.6, y + 2.0, zb + 13.6), (q * 6.6, y + 1.6, zb + 14.4), (q * 5.4, y + 1.8, zb + 20.6)], 1.25, TIP(), 9, 12) for q in (-1, 1)]
    th += [skull(0, y + 1.0, zb + 14.4, 3.4), glyph(2, 3.0, 4.2, y + 0.85, y + 1.6).translate((0, 0, zb + 7.4))]
    d += th
    posts = [(q * (x - 1.4), b) for q in (-1, 1) for b in (yf + 1.5, yb - 1.7)]
    for px, py in posts:
        d += [lathe([(0, 0), (2.1, 0), (2.1, 1.2), (1.35, 2.4), (1.35, zp - zb - 8.0), (2.1, zp - zb - 7.1), (2.1, zp - zb - 5.8), (0, zp - zb - 5.8)], px, py, zb + 5.4, 20), cyl(px, py, zp - 0.5, 1.0, 2.4, 20)]
        d += [ball(px + 1.35 * math.cos(3.6 * f * 2), py + 1.35 * math.sin(3.6 * f * 2), zb + 8.0 + f * (zp - zb - 11.0), 0.8, seg=10) for f in np.linspace(0, 1, 26)]
    # back of the box: parapet, a blind fanged door, the throne's back with its mark
    s += [box(-x, x, yb - 1.5, yb, zb - 0.1, zb + 4.4), box(-x, x, yb - 1.9, yb + 0.4, zb + 4.2, zb + 5.6)]
    a, c = maw(9.0, 17.0, 3.0, L=2.4, horns=False)
    leaf = [box(-5, 5, 1.3, 3.0, ZG - 0.5, ZG + 18)] + [box(q - 0.75, q + 0.75, 0.7, 2.0, ZG - 0.5, ZG + 18) for q in (-2.6, 0.0, 2.6)] + [box(-5, 5, 0.5, 2.0, z, z + 1.4) for z in (5.0, 11.0)] + [ball(q, 0.45, z + 0.7, 0.62, seg=10) for q in (-2.6, 0.0, 2.6) for z in (5.0, 11.0)]
    back = [a, basalt_face(2 * x, ZG, 19.0, rng, cuts=[pointed_shape(0, ZG - 1, 9.0, 18.0, -9, 9, grow=2.6)]), frieze(2 * x, 20.0, rng, 6)]
    back += [soul_face(q * 9.6, 10.0, 0, fdm_pick(0.95, 1.05), 6 * q) for q in (-1, 1)] + [glyph(6, 3.6, 7.0, -0.7, 0.6).translate((0, 0.6, zb + 6.6))]
    s = [D(U(s), [pointed_shape(0, ZG, 9.0, 17.0, yb - 1.6, yb + 3)])]
    d += [q.rotate((0, 0, 180)).translate((0, yb, 0)) for q in back + [U(leaf) ^ pointed_shape(0, ZG - 0.4, 9.0, 17.4, 0, 3, grow=0.4)]]
    return s, d, posts, zp


def canopy(posts, zp):
    """Canopy of the lord's box: a swept tent roof on four sockets, hollow under 45 degrees or steeper."""
    a = (-14.4, 14.4, 24.5, 36.6)
    yc = (a[2] + a[3]) / 2
    prof = ((0.0, 0.0), (1.6, 0.0), (4.0, 1.7), (8.5, 4.2), (13.0, 5.4))
    m = [frustum(inset(a, q0), zp + z0, inset(a, q1), zp + z1) for (z0, q0), (z1, q1) in zip(prof[:-1], prof[1:])]
    m = [U(m), frustum(inset(a, -0.0), zp, inset(a, 0.0), zp + 2.8)]
    inn = [frustum(inset(a, 2.2), zp - 0.1, inset(a, 2.2), zp + 0.3), frustum(inset(a, 2.2), zp + 0.29, inset(a, 5.6), zp + 6.2)]
    c = fdm_pick(0.25, 0.32)
    blk = [cyl(px, py, zp, 2.3, 5.0, 24) for px, py in posts]
    hole = [cyl(px, py, zp - 1, 1.0 + c, 3.4, 24) for px, py in posts] + [cyl(px, py, zp + 2.39, 1.0 + c, 1.2, 24, 0.1) for px, py in posts]
    m = U([D(U(m), inn), U(blk) ^ frustum(a, zp, inset(a, 1.2), zp + 5.0)])
    x = []
    n = 9
    for k in range(n):                              # pennant border on the long sides, three on each end
        u = -14.4 + 28.8 * (k + 0.5) / n
        x += [hull([(u + p, b, zp + z) for b in (e - 0.65 * s, e + 0.6 * s) for p, z in ((-1.3, 2.5), (1.3, 2.5), (0.35, 0.25), (-0.35, 0.25))]) for e, s in ((a[2], 1), (a[3], -1))]
    x += [hull([(e + b, u + p, zp + z) for b in (-0.65, 0.65) for p, z in ((-1.4, 2.5), (1.4, 2.5), (0.35, 0.25), (-0.35, 0.25))]) for e in (a[0], a[1]) for u in (yc - 3.9, yc, yc + 3.9)]
    x += [box(a[0] - 0.7, a[1] + 0.7, a[2] - 0.7, a[3] + 0.7, zp + 2.4, zp + 3.8)]
    for q in (-1, 1):                               # ridge ribs and corner horns
        for e, sy in ((a[2], 1), (a[3], -1)):
            pts = [(q * (14.4 - o), e + sy * o, zp + z + 0.5) for z, o in ((2.8, 0.4), (4.0, 1.7), (8.5, 4.2), (13.0, 5.4))]
            x += [limb(pts, 0.95, 12), hook([(q * 13.6, e + sy * 0.9, zp + 3.0), (q * 15.0, e - sy * 0.0, zp + 6.0), (q * 13.4, e + sy * 0.8, zp + 10.0)], 1.35, TIP(), 8, 12)]
    x += [limb([(u, e + sy * o, zp + z + 0.15) for z, o in ((2.8, 0.2), (4.0, 1.7), (8.5, 4.2), (13.0, 5.4))], 0.8, 10) for u in (-7.0, 0.0, 7.0) for e, sy in ((a[2], 1), (a[3], -1))]
    x += [box(-9.4, 9.4, yc - 1.4, yc + 1.4, zp + 12.0, zp + 14.2)]
    x += [hook([(u, yc, zp + 13.6), (u * 1.05, yc, zp + 13.6 + h * 0.6), (u * 0.95, yc, zp + 13.6 + h)], 1.25, TIP(), 7, 12) for u, h in ((-8.0, 6), (-4.0, 7.5), (4.0, 7.5), (8.0, 6))]
    x += [horned_mask(0.95).translate((0, a[2] + 3.0, zp + 8.0)), horned_mask(0.95).rotate((0, 0, 180)).translate((0, a[3] - 3.0, zp + 8.0)), hook([(0, yc, zp + 13.0), (0.6, yc, zp + 20.0), (-0.6, yc, zp + 26.0)], 1.7, TIP(), 9, 14)]
    return D(U([m] + x), hole) ^ box(-37.9, 37.9, 20.0, 37.9, zp, 200)


def arena(seed=239):
    """Blood Arena (#239), 3x3. Pieces: base, canopy and two portcullises."""
    rng = np.random.default_rng(seed)
    lim = box(-37.9, 37.9, -37.9, 37.9, 0, 200)
    sg = config.seg(160)
    m = [lava_plate(37.9, 37.9, rng, keep=cyl(0, 0, 0, 33.0, 9, sg)), cyl(0, 0, 0, RF, FZ - 0.4, sg), cyl(0, 0, FZ - 0.41, RF, 0.41, sg, RF - 0.4)]
    # lava ring: drifting crust plates on the melt
    k = 0.0
    while k < 356:
        for q in (RF + 1.05, RF + 2.75):
            a = k + rng.uniform(0, 3) + (3 if q > RF + 2 else 0)
            c = np.array([q * math.sin(math.radians(a)), -q * math.cos(math.radians(a))])
            p = [c + rng.uniform(0.75, 1.2) * np.array([math.cos(t), math.sin(t)]) for t in np.arange(6) * math.pi / 3 + rng.uniform(0, 1)]
            z = ZG + rng.uniform(0.35, 0.8)
            m.append(hull([(*v, ZG - 0.4) for v in p] + [(*(c + (v - c) * 0.85), z) for v in p]))
        k += 6.2
    # stands
    block = lambda ri, h: box(-HB, HB, -HB, HB, 0, h) - cyl(0, 0, -1, ri, h + 2, sg)
    m += [block(ri, h) for ri, h in TIERS]
    cut = []
    g = fdm_pick(0.2, 0.32)
    for i, (ri, h) in enumerate(TIERS):             # joints between the seat slabs, a lip shadow under each seat
        ro = TIERS[i + 1][0] if i < 3 else 54.0
        step = 9.0 if i < 3 else 8.0
        cut += [turn(box(-g, g, ri + 0.7, ro - 0.5, h - 0.4, h + 2), 0, 0, a + step * 0.5 * (i % 2)) for a in np.arange(2, 362, step)]
    m = [D(U(m), cut)]
    for ri, h in TIERS:                             # blunt ends where a tier runs out in a wedge at an outer face or the stairs
        for f, y in ((0, HB), (180, HB), (90, HB), (-90, HB), (0, HB - 4.4)):
            if ri > y:
                e = math.sqrt(ri * ri - y * y)
                m += [box(*sorted((q * e, q * (e + 4.0))), -y, -y + 1.7, 0, h).rotate((0, 0, f)) for q in (-1, 1) if e < 30]
    # arena wall: basalt columns, horns leaning in over the lava, trapped faces
    skip = lambda a, w: any(abs((a - b + 180) % 360 - 180) < w for b in (90, 270))
    col = []
    for a in np.arange(0, 360, 5.0):
        if skip(a, 23):
            continue
        h = TIERS[0][1] + rng.uniform(0.1, 1.5)
        rr = rng.uniform(1.4, 1.75)
        col.append(turn(cyl(0, RW + 0.75 + rng.uniform(-0.25, 0.25), 0, rr, h, 6).rotate((0, 0, 0)), 0, 0, a))
        if abs((a + 180) % 360 - 180) > 27 and int(a) % 10 == 0:
            col.append(turn(hook([(0, RW + 1.2, h - 0.8), (0, RW + 1.4, h + 3.6), (0, RW - 1.9, h + 5.6)], 1.15, TIP(), 8, 12), 0, 0, a))
    add = col + [turn(soul_face(0, z, kd, fdm_pick(1.0, 1.2), tl).translate((0, RW - 0.3, 0)), 0, 0, a) for a, z, kd, tl in ((38, 8.2, 1, 6), (57, 8.0, 0, -8), (-38, 8.0, 2, -5), (-57, 8.4, 0, 8), (122, 8.2, 1, 5), (146, 8.0, 0, -8), (170, 8.6, 2, 5), (-122, 8.0, 0, -6), (-146, 8.3, 1, 5), (-168, 8.0, 0, 9))]
    # outer faces: columnar basalt up to the seats behind, crowned with horned merlons
    prof = [box(-14.7, 14.7, -9, 9, TIERS[1][1] - 0.3, 99), box(-26, 26, -9, 9, TIERS[2][1] - 0.3, 99)] + [box(*sorted((q * 25.88, q * 40)), -9, 9, 0, 99) for q in (-1, 1)]
    r = (-HB, HB, -HB, HB)
    mer = []
    for u0, u1, z in ((-25.4, -14.4, 21.0), (14.4, 25.4, 21.0)):
        n = max(1, int(round((u1 - u0) / 5.6)))
        mer.append((u0, u1, box(u0, u1, -0.6, 1.5, z - 0.6, z + 2.2)))
        for j in range(n):
            u = u0 + (u1 - u0) * (j + 0.5) / n
            mer[-1] += (U([hook([(u + q * 0.9, 0.5, z + 1.8), (u + q * 2.6, 0.3, z + 3.4), (u + q * 1.2, 0.5, z + 6.8)], 1.05, TIP(), 7, 12) for q in (-1, 1)]),)
    stair = []
    N, x0, run = 11, 6.6, 1.72
    rise = (TIERS[2][1] - ZG) / N
    for s in (-1, 1):                               # two stairs climb outward along the front
        for i in range(N):
            xa, xb = x0 + run * i, x0 + run * (i + 1) + (0.0 if i < N - 1 else 0.6)
            stair.append(box(*sorted((s * xa, s * xb)), -HB - 5, -HB + 4.4, ZG + rise * (i + 1) , 60))
    cut2 = []
    for f in ("front", "back", "left", "right"):
        cc = list(prof)
        if f in ("left", "right"):
            cc.append(box(-11.4, 11.4, -9, 9, 0, 99))
        if f == "front":
            cc.append(box(-6.6, 6.6, -9, 9, 0, 99))
        if f == "back":
            cc.append(box(-13.45, 13.45, -9, 9, 0, 99))
        add.append(outer(basalt_face(2 * HB, ZG, 25.0, rng, cuts=cc), f, r))
        for u0, u1, *ms in mer:
            if f != "front":                        # the stairs arrive there
                add.append(outer(U(ms), f, r))
        fs = {"front": [(-20.6, 7.8, 0, 1.0, 6), (20.6, 7.6, 0, 1.0, -6), (-14.0, 5.6, 0, 0.75, -8), (14.0, 5.6, 0, 0.75, 8)], "back": [(-19.6, 9.4, 1, 1.0, -4), (19.6, 9.8, 2, 1.0, 6)],
              "left": [(-19.0, 9.4, 1, 0.95, 4), (18.8, 10.0, 2, 1.0, -5)], "right": [(-19.0, 10.0, 0, 1.05, 6), (18.6, 9.4, 1, 0.95, -4)]}[f]
        add += [outer(soul_face(*q), f, r) for q in fs]
    m = [D(U(m + add), stair + [pointed_shape(0, ZG + 0.6, 10.2, 14.2, -HB - 5, -HB + 2.2)])]
    m += [box(*sorted((s * (x0 + run * i - 0.01), s * min(x0 + run * (i + 1), 26.0))), -HB - 0.8, -HB + 0.6, ZG + rise * (i + 1) - 2.6, ZG + rise * (i + 1)) for s in (-1, 1) for i in range(N)]   # stringers
    # stair dress: rail horns, inner parapet; the gate of the front wall with the devil's head
    dr = []
    for s in (-1, 1):
        for i in range(1, N, 2):
            z = ZG + rise * (i + 1)
            dr.append(hook([(s * (x0 + run * (i + 0.5)), -HB + 0.7, z - 0.4), (s * (x0 + run * (i + 0.5)), -HB - 0.3, z + 3.0), (s * (x0 + run * (i + 0.2)), -HB + 0.6, z + 5.6)], 1.05, TIP(), 7, 12))
    dr += [horned_mask(1.12).translate((0, -HB + 2.0, 9.0)), box(-6.4, 6.4, -HB - 0.7, -HB + 1.4, 16.6, 19.4)] + [glyph(k, 2.4, 2.0, -HB - 1.3, -HB, fdm_pick(0.7, 0.95)).translate((u, 0, 17.0)) for k, u in enumerate((-3.6, 0.0, 3.6))]
    dr += [hook([(u, -HB + 0.4, 18.8), (u * 1.3, -HB, 21.4), (u * 0.95, -HB + 0.4, 24.0)], 1.1, TIP(), 7, 12) for u in (-4.6, -1.6, 1.6, 4.6)]
    # corner pylons with fire bowls
    pc = 30.6
    for i in (-1, 1):
        for j in (-1, 1):
            x, y = i * pc, j * pc
            sq = lambda a: (x - a, x + a, y - a, y + a)
            dr += [box(*sq(4.7), 0.5, 26.6), frustum(sq(4.6), 20.4, sq(5.2), 21.6), box(*sq(5.2), 21.59, 23.0), frustum(sq(4.7), 26.59, sq(2.9), 29.0), frustum(sq(2.9), 28.9, sq(2.4), 39.0), frustum(sq(2.4), 38.9, sq(3.9), 40.6), frustum(sq(3.9), 40.59, sq(3.9), 42.0)]
            dr += [flame(x, y, 41.6, 9.0, 3.0, rng, 6)] + [hook([(x + a * 3.4, y + b * 3.4, 41.4), (x + a * 5.4, y + b * 5.4, 43.4), (x + a * 3.6, y + b * 3.6, 48.0)], 1.15, TIP(), 8, 12) for a in (-1, 1) for b in (-1, 1)]
            for q in range(4):
                dr.append(turn(glyph(q + 2 * i + j + 4, 3.0, 6.2, -0.7, 0.4).translate((0, -2.55, 30.6)), 0, 0, 90 * q).translate((x, y, 0)))
            for f, w in ((0 if j < 0 else 180, 1), (90 if i > 0 else -90, 1)):
                dr.append(turn(chained_soul(rng).scale(fdm_pick((0.82, 0.74, 0.86), (0.92, 0.78, 1.0))).translate((0, fdm_pick(-4.6, -4.25), 6.4)) + box(-3.8, 3.8, -6.2, -4, 4.6, 6.5), 0, 0, f).translate((x, y, 0)))
    # beast gates left and right, the lord's box at the back
    gs, gd, gc = beast_gate(rng)
    bs, bd, posts, zp = lord_box(rng)
    solid = D(U(m + dr + [q.rotate((0, 0, a)) for a in (90, -90) for q in gs]), [pointed_shape(0, ZG, 9.0, 17.0, HB - 1.6, HB + 9)] + [U(gc).rotate((0, 0, a)) for a in (90, -90)])
    dress = [q.rotate((0, 0, a)) for a in (90, -90) for q in gd]
    slot = U([box(-8.7, 8.7, 30.8, 33.1, FZ, 99).rotate((0, 0, a)) for a in (90, -90)])
    dress = D(U(dress), [slot])
    # floor: the great circle of the pit, claw marks, relics of the last bout, a chain ring
    fc = [_sigil(FZ)]
    solid = D(solid, [U(fc) ^ cyl(0, 0, 0, RF - 1.0, 99, sg)])
    # all of it near the front and back rim, clear of two 25 mm bases side by side on the x axis
    rl = [bones(-7.4, 18.6, rng, FZ - 0.1), bones(2.6, -18.8, rng, FZ - 0.1)]
    rl += [cyl(0, 15.4, FZ - 0.5, 2.5, 1.1, 8), (cyl(0, 15.4, FZ + 0.3, 1.9, 1.3, 32) - cyl(0, 15.4, FZ, 0.95, 3, 24))]
    rl += [chain((1.5, 16.0, FZ + 0.9), (10.6, 19.0, FZ + 0.55), 0.0), cyl(11.8, 19.5, FZ - 0.2, 1.7, 1.3, 20) - cyl(11.8, 19.5, FZ + 0.4, fdm_pick(0.85, 0.7), 3, 16)]
    sw = [hull([(q, b, z) for b in (-0.95, 0.95) for q in (0, 6.4) for z in (-0.2, 0.75)] + [(8.4, 0, -0.2), (8.4, 0, 0.6)]), box(-0.8, 0.2, -2.3, 2.3, -0.2, 1.15), cyl_x(0, 0.45, 0.7, -3.2, 0, 12), ball(-3.4, 0, 0.45, 1.0, seg=12)]
    rl.append(U(sw).rotate((0, 0, 200)).translate((-10.0, -15.4, FZ)))
    rl.append((cyl(11.6, -18.0, FZ - 0.2, 3.3, 1.1, 40) + ball(11.6, -18.0, FZ + 0.7, 1.3, (1, 1, 0.7), 16)) - box(12.6, 16, -17.6, -14, 0, 9))
    base = U([solid, dress] + bs + bd + rl) ^ lim
    out = {"base": base, "canopy": canopy(posts, zp)}
    p = portcullis()
    out["portcullis_left"], out["portcullis_right"] = p.rotate((0, 0, 90)), p.rotate((0, 0, -90))
    return out


def _sigil(z):
    """Cutter: the circle of the pit, two rings with invented marks between them and a seven-pointed star, 0.5 mm deep."""
    lw = fdm_pick(0.8, 0.95)
    ring = lambda q, w=lw: cyl(0, 0, z - 0.5, q + w / 2, 1.5, config.seg(128)) - cyl(0, 0, z - 1, q - w / 2, 3, config.seg(128))
    m = [ring(23.2, 1.0), ring(17.0), ring(5.2)]
    p = [(16.6 * math.sin(2 * math.pi * k / 7), 16.6 * math.cos(2 * math.pi * k / 7)) for k in range(7)]
    m.append(U([hull([(*(np.array(a) + d), zz) for a in (p[k], p[(k + 3) % 7]) for d in ((lw / 2, 0), (-lw / 2, 0), (0, lw / 2), (0, -lw / 2)) for zz in (z - 0.5, z + 1)]) for k in range(7)]) - cyl(0, 0, 0, 5.2, 9, 64))
    m += [cyl(*q, z - 0.5, 1.5, 1.5, 24) for q in p]        # round nodes at the points: no slivers between star and ring
    for k in range(14):
        m.append(turn(glyph(k, 3.4, fdm_pick(3.4, 3.0), -0.5, 1.0, lw).rotate((90, 0, 0)).translate((0, -fdm_pick(18.35, 18.6), z)), 0, 0, 360 * k / 14 + 13))
    return U(m)


def chained_soul(rng):
    m = chained_figure(rng, int(rng.integers(0, 4)))
    if fdm_pick(0, 1):                              # a core in the waist chain: its links are too thin once scaled down
        m += limb([(-3.6 + 1.2 * i, -1.7 - 0.75 * math.sin(math.pi * i / 6), 5.0 - 0.5 * math.sin(math.pi * i / 6)) for i in range(7)], 0.95, 12)
    return m


arena.open_view = ((), ("canopy", "portcullis_left", "portcullis_right"))
arena.open_el = 52.0


HELL_PUNISHMENT = {
    "hell_soul_prison": ("Soul Prison", (3, 2), soul_prison),
    "hell_torture_works": ("Hall of Torment", (2, 2), torture_works),
    "hell_arena": ("Blood Arena", (3, 3), arena),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/hell_punishment.py",
#  "items": [
#   {"id": "village:hell_arena", "name": "Blood Arena", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/hell_arena.jpg", "function": "arena",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_soul_prison", "name": "Soul Prison", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_soul_prison.jpg", "function": "soul_prison",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_torture_works", "name": "Hall of Torment", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_torture_works.jpg", "function": "torture_works",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}}
#  ]}
# ///

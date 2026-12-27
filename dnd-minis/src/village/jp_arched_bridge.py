"""Japan-Inspired Village (#230): Arched Bridge (#244, `jp_arched_bridge`, 3x1).

A high arched timber footbridge over a stream: the plank deck rises 9 mm over a 58 mm span with raised cleats
across it for footing, carried on two curved stringers and two timber pile bents standing in the water.
Railings on both sides, dressed-stone abutments at both ends. One piece. Original design; not a copy of a
specific bridge.
Detail pass (#23): stone steps climb between cheek walls at both ends (the deck used to end in a blank 5 mm
wall); three-rail balustrades with onion-bulb caps on ringed sleeves, iron post shoes and handrail sleeves;
joist ends, strapped stringers and battered, cross-braced piles with wedged ties under lidded cap beams; the
stream is one flowing surface that heaps up against the piles, with a heron on a boulder, koi, lily pads,
water iris and rocks.
"""
import math

import numpy as np
from manifold3d import CrossSection, Manifold, Mesh
from scipy.interpolate import PchipInterpolator

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.jp_farmhouse import _pits
from village.vkit import G, D, U, box, cyl, on_face, prism, rod
from village.vkit_masonry import ashlar_texture

HX, HY = 1.5 * G - 0.3, G / 2 - 0.3      # plate half extents
XE = 29.0                                # deck springing |x|
XW = XE - 3.0                            # abutment inner faces / water edge
H = 9.0                                  # deck rise (#553: 10 mm on a circular arc gave 38-degree ends)
DW = 8.4                                 # deck half width
RY = 9.4                                 # railing line |y|
TD = 1.6                                 # deck thickness
XD = 33.4                                # deck end |x|: the stone steps climb from the plate edge to here
XP = 35.6                                # end posts |x|, on the cheek walls beside the steps
YS = 7.4                                 # half width of the steps between the cheek walls
XB = 12.5                                # pile bents |x|
XZ = [[1, 0, 0], [0, 0, -1], [0, 1, 0]]  # (a, b, e) -> (a, -e, b): XZ profile extruded along Y


def _za():
    return fdm_pick(1.8, 2.2)


def _zw():
    return _za() - 1.0


def _za_top():
    return _za() + 3.6                   # abutment top


def _arc():
    """Deck-top height along X. Detail pass #553: a half-cosine profile, z = za + H cos(pi x / 2 XE),
    instead of a circular arc. Its steepest pitch (at the ends) is atan(pi H / 2 XE) = 26 degrees for
    the 9 mm rise over the 58 mm span; the circular arc with a 10 mm rise reached 38 degrees."""
    za = _za_top() + TD                  # deck top at the springing
    return lambda x: za + H * math.cos(math.pi * x / (2 * XE)) if abs(x) <= XE else za


def _xz(poly, y0, y1):
    return prism(poly, -y1, -y0, A=XZ)


def _ball(x, y, z, a, b=None, c=None, seg=16):
    return Manifold.sphere(1.0, config.seg(seg)).scale((a, b or a, c or a)).translate((x, y, z))


def _pitch(x):
    """Slope of the deck at x, degrees (positive uphill along +X)."""
    z = _arc()
    return math.degrees(math.atan2(z(x + 0.01) - z(x - 0.01), 0.02))


def _tilted(x0, x1, y0, y1, z0, z1, x):
    """Box in deck-local coordinates (origin on the deck top at x, Z square to the deck)."""
    return box(x0, x1, y0, y1, z0, z1).rotate((0, -_pitch(x), 0)).translate((x, 0, _arc()(x)))


def _deck():
    z = _arc()
    xs = np.linspace(-XD, XD, 81)
    xs = np.unique(np.concatenate([xs, np.linspace(-XE, XE, 61)]))
    top = [(float(x), z(x)) for x in xs]
    bot = [(float(x), z(x) - TD) for x in xs[::-1]]
    deck = _xz(top + bot, -DW, DW)
    # plank joints across the deck and raised cleats on the slopes
    g = fdm_pick(0.3, 0.5)
    cuts, cleats = [], []
    cw, ch = fdm_pick((0.9, 0.8), (1.2, 1.0))            # #553: 0.5 mm resin cleats were shallow
    for x in np.arange(-XD + 2.0, XD - 1.0, 2.4):
        a = math.atan2(z(x + 0.01) - z(x - 0.01), 0.02)
        nz = z(x)
        j = box(-g / 2, g / 2, -DW - 1, DW + 1, -0.4, 0.4).rotate((0, -math.degrees(a), 0)).translate((x, 0, nz))
        cuts.append(j)
    deck = D(deck, cuts)
    for x in np.arange(-XE + 1.0, XE - 1.0, fdm_pick(2.4, 4.8)):
        if abs(x + 1.2) < 5.0:                             # crown (under 10 degrees) left smooth
            continue
        a = math.atan2(z(x + 0.01) - z(x - 0.01), 0.02)
        c = box(-cw / 2, cw / 2, -DW + 0.8, DW - 0.8, -0.2, ch).rotate((0, -math.degrees(a), 0)).translate((x + 1.2, 0, z(x + 1.2)))
        cleats.append(c)
    return U([deck] + cleats)


def _under():
    z = _arc()
    zw = _zw()
    parts = []
    sd = 2.4
    xs = np.linspace(-XE, XE, 61)
    for y in (-DW + 1.0, DW - 1.0):
        top = [(float(x), z(x) - TD + 0.05) for x in xs]
        bot = [(float(x), z(x) - TD - sd) for x in xs[::-1]]
        parts.append(_xz(top + bot, y - 0.8, y + 0.8))
    # joists under the planks: a row of squared beam ends along both edges of the deck
    jw, jh = fdm_pick((0.55, 1.3), (0.65, 1.4))
    for x in np.arange(-25.2, 25.3, fdm_pick(3.6, 7.2)):
        parts.append(_tilted(-jw, jw, -DW - 0.75, DW + 0.75, -TD - jh, -TD + 0.2, x))
    # iron straps round the stringers, each with a bolt head
    sp = fdm_pick(0.3, 0.45)
    for x in (-19.8, -5.4, 5.4, 19.8):
        for s in (-1, 1):
            y0, y1 = sorted((s * (DW - 0.5), s * (DW - 0.2 + sp)))
            parts.append(_tilted(-0.75, 0.75, y0, y1, -TD - sd - 0.05, -TD + 0.1, x))
            if not config.FDM:
                parts.append(_ball(0, s * (DW - 0.2 + sp), -TD - sd * 0.5, 0.42, 0.3, 0.42).rotate((0, -_pitch(x), 0)).translate((x, 0, z(x))))
    # two pile bents in the water: battered posts, a capped cap beam, wedged tie and crossed braces
    pr = fdm_pick(1.05, 1.15)
    yt, yb = DW - 1.0, DW + 0.5
    for xb in (-XB, XB):
        zt = z(xb) - TD - sd + 0.3
        zc = zt - 1.9
        at = lambda q: yb + (yt - yb) * (q - zw) / (zt - zw)          # noqa: E731  pile centre |y| at height q
        for s in (-1, 1):
            parts.append(rod((xb, s * yb, zw - 0.3), (xb, s * yt, zt), pr, seg=20))
            parts.append(cyl(xb, s * yb, zw - 0.2, pr + 1.0, 0.8, 20, r2=pr + 0.8))              # stone pad
            parts.append(cyl(xb, s * at(zw + 1.6), zw + 0.55, pr + sp, 1.5, 20))                 # iron shoe
            zq = zw + 4.3
            parts.append(box(xb - pr - 0.55, xb + pr + 0.55, s * at(zq) - 0.5, s * at(zq) + 0.5, zq - 0.5, zq + 0.5))   # wedge
            # weather board on the cap beam's end, under a little sloping lid
            ye = s * (DW + 1.3)
            y0, y1 = sorted((ye - s * 0.9, ye))
            parts.append(box(xb - 1.5, xb + 1.5, y0, y1, zc - 0.3, zt + 0.3))
            o, v = fdm_pick((0.4, 0.25), (0.15, 0.1))
            parts.append(Manifold.batch_hull([box(xb - 1.5, xb + 1.5, y0, y1, zt + 0.2, zt + 0.3),
                                              box(xb - 1.5 - o, xb + 1.5 + o, y0 - v, y1 + v, zt + 0.6, zt + 1.1),
                                              box(xb - 0.5, xb + 0.5, y0 - v, y1 + v, zt + 1.5, zt + 1.9)]))
        parts.append(box(xb - 1.1, xb + 1.1, -DW - 0.8, DW + 0.8, zc, zt + 0.1))                 # cap beam
        rb = config.r_haft(0.55)
        for s in (-1, 1):
            parts.append(rod((xb, -s * at(zw + 2), zw + 2.0), (xb, s * at(zc), zc + 0.2), rb, seg=12))
        yq = at(zw + 4.3) + pr + 0.7
        parts.append(box(xb - 0.7, xb + 0.7, -yq, yq, zw + 3.7, zw + 3.7 + fdm_min(1.2, 1.3)))   # tie, through the piles
    return U(parts)


def _cap(x, y, z, r):
    """Bronze giboshi post cap: a sleeve over the post head with two rings, a waist and an onion bulb drawn to a blunt tip."""
    s = config.seg(28)
    q = r * 0.92
    tip = fdm_pick(0.22, 0.42)
    prof = [(0, -r * 1.7), (q, -r * 1.7), (q, -r * 1.25), (q * 0.93, -r * 1.2), (q * 0.93, -r * 0.4), (q * 1.12, -r * 0.2), (q * 1.12, 0.05),
            (q * 0.72, r * 0.3), (q * 0.72, r * 0.42), (r * 0.98, r * 0.8), (r * 1.08, r * 1.15), (r * 1.0, r * 1.5), (r * 0.72, r * 1.9),
            (tip + r * 0.12, r * 2.3), (tip, r * 2.75), (0, r * 2.85)]
    return Manifold.revolve(CrossSection([[(float(a), float(b)) for a, b in prof]]), s).translate((x, y, z))


def _railings():
    z = _arc()
    pw = fdm_pick(1.4, 1.6)
    ph = 5.6
    rr = fdm_pick(0.62, 0.75)
    xs = list(np.linspace(-XE + 1.0, XE - 1.0, 9))
    allx = [-XP] + xs + [XP]
    big = (0, len(allx) - 1)
    zr = lambda x: z(min(max(x, -XD), XD))                             # noqa: E731
    parts = []
    sp = fdm_pick(0.28, 0.4)
    for y in (-RY, RY):
        for i, x in enumerate(allx):
            w = pw / 2 + (0.35 if i in big else 0)
            zb, top = zr(x) - TD - 0.4, zr(x) + ph
            parts.append(box(x - w, x + w, y - w, y + w, zb, top))
            parts.append(_cap(x, y, top + (0.6 if i in big else 0.3), 1.45 if i in big else 1.05))
            # iron shoe at the post's foot
            parts.append(box(x - w - sp, x + w + sp, y - w - sp, y + w + sp, zb, zr(x) + (1.0 if i in big else -0.1)))
        # rails: a square ground beam on the deck edge, a flat middle rail and a round handrail
        n = 49
        px = np.linspace(-XP, XP, n)
        up = [(float(x), zr(x) + 2.2 + fdm_pick(0.9, 1.1)) for x in px]
        dn = [(float(x), zr(x) + 2.2) for x in px[::-1]]
        parts.append(_xz(up + dn, y - fdm_pick(0.45, 0.6), y + fdm_pick(0.45, 0.6)))
        up = [(float(x), zr(x) + 0.55) for x in px]
        dn = [(float(x), zr(x) - 0.6) for x in px[::-1]]
        parts.append(_xz(up + dn, y - 0.6, y + 0.6))
        pts = [np.array([x, y, zr(x) + ph - 1.0]) for x in px]
        parts += [rod(a, b, rr, seg=14) for a, b in zip(pts[:-1], pts[1:])]
        parts += [Manifold.sphere(rr, 14).translate(tuple(p)) for p in pts[1:-1]]
        # bronze sleeves where two lengths of handrail meet, half way between posts
        for a, b in zip(allx[2:-3:2], allx[3:-2:2]):
            x = (a + b) / 2
            d = np.array([1.0, 0, math.tan(math.radians(_pitch(x)))]) * 0.8
            c = np.array([x, y, zr(x) + ph - 1.0])
            parts.append(rod(c - d, c + d, rr + sp, seg=16))
        # short struts from the ground beam to the middle rail, one to each bay
        for a, b in zip(allx[:-1], allx[1:]):
            x = (a + b) / 2
            parts.append(box(x - fdm_pick(0.4, 0.55), x + fdm_pick(0.4, 0.55), y - 0.45, y + 0.45, zr(x) + 0.2, zr(x) + 2.6))
    # outriggers joining each post foot to the deck edge
    for x in allx[1:-1]:
        for y0, y1 in ((-RY, -DW + 0.1), (DW - 0.1, RY)):
            parts.append(box(x - pw / 2, x + pw / 2, y0, y1, z(x) - TD - 0.4, z(x) - 0.2))
    # the ground beam sits on the deck edge: close the slot between it and the planks
    top = [(float(x), z(x) - 0.25) for x in np.linspace(-XD, XD, 61)]
    bot = [(x, q - TD + 0.45) for x, q in top[::-1]]
    parts += [_xz(top + bot, -RY - 0.2, -DW + 0.1), _xz(top + bot, DW - 0.1, RY + 0.2)]
    return U(parts)


def _base(rng):
    za, zw = _za(), _zw()
    plate = box(-HX, HX, -HY, HY, 0, za)
    plate = plate - _pits(-HX, HX, -HY, HY, za, rng, density=0.18)
    # stream bed: wavy banks, recessed water with flow ripples
    n = 40
    ys = np.linspace(-HY - 1, HY + 1, n)
    bank = [(XW - 0.6 + 1.2 * math.sin(1.7 * y / HY + 0.5) + 0.8 * math.sin(3.1 * y / HY), float(y)) for y in ys]
    poly = [(x, y) for x, y in bank] + [(-(XW - 0.6 + 1.0 * math.sin(1.3 * y / HY + 2.0) + 0.7 * math.sin(2.6 * y / HY + 1.0)), float(y)) for y in ys[::-1]]
    water_cut = Manifold.extrude(CrossSection([poly]), 5.0).translate((0, 0, zw))
    plate = plate - water_cut
    clip = Manifold.extrude(CrossSection([poly]), 12.0).translate((0, 0, zw - 0.5)) ^ box(-HX, HX, -HY, HY, 0, 20)
    return U([plate, _current(zw) ^ clip])


def _current(zw):
    """The stream's surface: one height field of long swells running with the current (+Y), a bow wave heaped against the
    upstream side of each pile and a pair of wake crests spreading downstream (the old water was loose strokes)."""
    nx, ny = (105, 50) if config.QUALITY == "print" else (53, 25)
    x = np.linspace(-XW - 2.5, XW + 2.5, nx)
    y = np.linspace(-HY, HY, ny)
    X, Y = np.meshgrid(x, y, indexing="ij")
    amp = fdm_pick(0.24, 0.3)
    k = fdm_pick(1.0, 0.72)
    f = amp * np.sin(k * (1.55 * X + 1.1 * np.sin(0.42 * Y + 0.13 * X) + 0.5 * np.sin(0.9 * Y - 0.31 * X)))
    f = f * (0.65 + 0.35 * np.sin(0.33 * Y + 0.21 * X + 1.0))
    for xb in (-XB, XB):
        for yb in (-DW - 0.5, DW + 0.5):
            dx, dy = X - xb, Y - yb
            q = np.hypot(dx, dy)
            calm = np.clip((q - 2.0) / 3.0, 0, 1)
            wake = np.where(dy > 0, np.exp(-((np.abs(dx) - 1.9 - 0.42 * dy) / 0.6) ** 2) * np.exp(-dy / 7.0), 0)
            bow = np.exp(-((q - 2.7) / 0.55) ** 2) * np.clip(-dy / 2.2 + 0.35, 0, 1)
            f = f * calm + 0.5 * wake + 0.6 * bow
    z = zw + 0.3 + f
    top = np.stack([X, Y, z], -1).reshape(-1, 3)
    low = top.copy()
    low[:, 2] = zw - 0.3
    i = np.arange(nx * ny).reshape(nx, ny)
    a, b, c, d = (q.ravel() for q in (i[:-1, :-1], i[1:, :-1], i[1:, 1:], i[:-1, 1:]))
    n = nx * ny
    tri = [np.stack([a, b, c], 1), np.stack([a, c, d], 1), np.stack([a, c, b], 1) + n, np.stack([a, d, c], 1) + n]
    rim = np.concatenate([i[:, 0], i[-1, 1:], i[-2::-1, -1], i[0, -2:0:-1]])
    nxt = np.roll(rim, -1)
    tri += [np.stack([rim, rim + n, nxt], 1), np.stack([nxt, rim + n, nxt + n], 1)]
    m = Manifold(Mesh(vert_properties=np.ascontiguousarray(np.vstack([top, low]), np.float32),
                      tri_verts=np.ascontiguousarray(np.vstack(tri), np.uint32)))
    assert m.volume() > 0, "water surface is inside out"
    return m


def _koi(x, y, yaw, s=1.0, bend=1.0):
    """Koi at the surface: a fat curved back with a dorsal fin, pectoral fins and a forked tail."""
    zw = _zw() + 0.35
    st = [(-2.6, 0.5, 0.75), (-1.5, 0.1, 1.05), (0.0, 0.0, 1.15), (1.5, 0.25, 0.8), (2.8, 0.8, fdm_pick(0.42, 0.55))]
    b = [_ball(bend * q, u, 0, r, r, r * 0.75, 14) for u, q, r in st]
    parts = [Manifold.batch_hull([p, q]) for p, q in zip(b[:-1], b[1:])]
    e = fdm_pick(0.35, 0.5)
    tail = _ball(bend * 0.8, 2.8, 0, e, e, e, 10)
    parts += [Manifold.batch_hull([tail, _ball(bend * q, 4.5, 0.05, e, e, e, 10)]) for q in (0.3, 2.1)]
    parts += [Manifold.batch_hull([_ball(k * 0.8, -1.2, 0, e, e, e, 10), _ball(k * 1.9, -0.4, 0, e, e, e, 10)]) for k in (-1, 1)]
    parts.append(Manifold.batch_hull([_ball(0, -0.8, 0.7, e, e, e, 10), _ball(bend * 0.1, 0.0, 1.05, e, e, e, 10), _ball(bend * 0.2, 1.3, 0.55, e, e, e, 10)]))
    return U(parts).scale((s, s, s)).rotate((0, 0, yaw)).translate((x, y, zw))


def _rock(x, y, r, rng, h=0.8):
    """Water-worn boulder: a hull of jittered points, flat enough to print without support."""
    p = rng.normal(size=(26, 3))
    p /= np.linalg.norm(p, axis=1)[:, None]
    p *= rng.uniform(0.88, 1.08, (26, 1))
    return Manifold.hull_points(p).scale((r, r * rng.uniform(0.75, 1.0), r * h)).rotate((0, 0, rng.uniform(0, 180))).translate((x, y, _zw() + 0.1))


def _iris(x, y, rng, n=7):
    """Clump of water iris: sword leaves fanning out of a tussock, two of the stems in flower."""
    zw = _zw()
    out = [_ball(x, y, zw + 0.1, 1.5, 1.4, 0.9)]
    t = fdm_pick(0.34, 0.5)
    for k in range(n):
        a = 2 * math.pi * k / n + rng.uniform(-0.3, 0.3)
        h, sp = rng.uniform(3.6, 5.4), rng.uniform(0.8, 1.5)
        c, q = math.cos(a), math.sin(a)
        leaf = [box(-0.65, 0.65, -t, t, -0.1, 0.1).rotate((0, 0, math.degrees(a) + 90)).translate((x + 0.5 * c, y + 0.5 * q, zw + 0.3)),
                box(-0.6, 0.6, -t, t, -0.1, 0.1).rotate((0, 0, math.degrees(a) + 90)).translate((x + (0.5 + 0.45 * sp) * c, y + (0.5 + 0.45 * sp) * q, zw + 0.6 * h)),
                _ball(x + (0.5 + sp) * c, y + (0.5 + sp) * q, zw + h, t, t, t, 10)]
        out += [Manifold.batch_hull(leaf[:2]), Manifold.batch_hull(leaf[1:])]
    for k in range(2):
        a = rng.uniform(0, 2 * math.pi)
        p = (x + 0.5 * math.cos(a) * (1 if k else -1), y + 0.5 * math.sin(a), zw + 5.4 + 1.1 * k)
        out.append(rod((x, y, zw), p, config.r_haft(0.45), seg=10))
        out.append(_ball(*p, 0.75, 0.75, 0.95, 12))
        out += [_ball(p[0] + 0.7 * math.cos(b), p[1] + 0.7 * math.sin(b), p[2] - 0.15, 0.6, 0.6, 0.5, 10) for b in (a, a + 2.1, a + 4.2)]
    return U(out)


def _heron(x, y, yaw):
    """Grey heron fishing from a boulder: S-curved neck drawn back, dagger bill, folded wings and a crest plume."""
    z = _zw() + 1.5
    lg = config.r_haft(0.45)
    body = Manifold.batch_hull([_ball(0, -1.0, z + 4.6, 1.05, 1.1, 1.15), _ball(0, 0.9, z + 4.2, 0.95, 1.2, 0.95), _ball(0, 2.9, z + 3.3, 0.45, 0.6, 0.4)])
    e = fdm_pick(0.42, 0.52)
    parts = [body]
    for k in (-1, 1):
        parts.append(rod((k * 0.55, 0.3, z - 0.6), (k * 0.5, 0.2, z + 4.0), lg, seg=12))
        parts.append(_ball(k * 0.55, 0.0, z - 0.1, 0.6, 0.95, 0.4))
        parts.append(Manifold.batch_hull([_ball(k * 0.75, -0.8, z + 4.8, 0.5, 0.8, 0.8), _ball(k * 0.8, 1.0, z + 4.2, 0.5, 0.9, 0.75), _ball(k * 0.35, 3.1, z + 3.2, e)]))   # wing
    # neck: an S through these points, resampled so that it bends smoothly
    nk = np.array([(-1.3, 4.9, 0.9), (-2.35, 5.6, 0.68), (-2.55, 6.6, 0.56), (-1.75, 7.5, 0.52), (-1.75, 8.5, 0.55)])
    q = np.linspace(0, 1, len(nk))
    nk = PchipInterpolator(q, nk)(np.linspace(0, 1, 15))
    b = [_ball(0, u, z + h, r) for u, h, r in nk]
    parts += [Manifold.batch_hull([p, q]) for p, q in zip(b[:-1], b[1:])]
    # head and dagger bill in one taper, angled down at the water; the crest lies back and down
    parts += [_ball(0, -2.15, z + 8.75, 0.66, 0.95, 0.64), Manifold.batch_hull([_ball(0, -2.6, z + 8.65, 0.5), _ball(0, -5.0, z + 7.6, fdm_pick(0.3, 0.5))]),
              Manifold.batch_hull([_ball(0, -1.9, z + 9.0, 0.42), _ball(0, -0.75, z + 8.55, fdm_pick(0.32, 0.5))])]
    return U(parts).rotate((0, 0, yaw)).translate((x, y, 0))


def _stream_life(rng):
    """What lives in the stream: boulders and iris along the banks, a heron, koi and lily pads."""
    zw = _zw()
    parts = []
    for x, y, r in ((-XW + 1.4, -10.2, 1.9), (-XW + 3.7, -11.0, 1.2), (-XW + 1.2, 3.0, 1.5), (-XW + 2.0, 10.6, 1.6), (XW - 1.4, -4.5, 1.7),
                    (XW - 1.6, 10.3, 2.0), (XW - 4.1, 11.0, 1.1), (XW - 3.4, -10.9, 1.2)):
        parts.append(_rock(x, y, r, rng))
    parts += [_iris(-XW + 1.9, -6.6, rng), _iris(XW - 1.9, -8.2, rng), _iris(-XW + 5.4, 10.4, rng, 6)]
    # the heron's boulder stands out in front of the arch
    parts += [_rock(3.6, -10.0, 2.2, rng, 0.75), cyl(3.6, -10.0, zw - 0.1, 1.5, 1.7, 14, r2=1.3), _heron(3.6, -10.0, 62)]
    parts += [_koi(-5.6, -6.8, 205, 0.95), _koi(-2.0, -2.6, 160, 0.9, -1.0), _koi(4.0, 7.2, 20, 1.0), _koi(19.0, 3.0, 340, 0.85, -1.0)]
    # lily pads, each with its notch, and one bud
    t = fdm_pick(0.6, 0.9)
    for x, y, r, a in ((-5.0, 9.6, 1.7, 30), (-2.0, 10.6, 1.2, 200), (-7.8, 10.9, 1.1, 110), (18.6, -9.8, 1.6, 300), (-17.6, 1.0, 1.4, 80)):
        pad = cyl(x, y, zw + 0.1, r, 0.3 + t, 24)
        notch = prism([(0, 0), (r * 1.3, -0.45 * r), (r * 1.3, 0.45 * r)], zw + 0.45, zw + 3, A=np.eye(3)).rotate((0, 0, a)).translate((x, y, 0))
        parts.append(pad - notch)
    parts += [_ball(-5.4, 9.3, zw + 1.35, 0.7, 0.7, 1.0, 12)]
    parts += [_ball(-5.4 + 0.65 * math.cos(b), 9.3 + 0.65 * math.sin(b), zw + 1.1, 0.5, 0.5, 0.65, 10) for b in np.arange(5) * 2 * math.pi / 5]
    return U(parts) ^ box(-HX, HX, -HY, HY, 0, 60)


def _spalls(L, z0, z1, rng, n=9):
    """Face-local chips knocked off block arrises: small spheres centred just outside the face."""
    out = []
    for _ in range(n):
        u = rng.uniform(-L / 2 + 1.0, L / 2 - 1.0)
        z = rng.uniform(z0 + 0.6, z1 - 0.4)
        r = rng.uniform(0.35, 0.55)
        out.append(Manifold.sphere(r, 10).translate((u, -0.55 - r * 0.35, z)))
    return out


def _lichen(L, z0, rng, n=7):
    """Face-local damp lichen: clusters of flattened domes along the lowest course above the water."""
    out = []
    dr = fdm_pick(0.45, 0.7)
    for _ in range(n):
        u0 = rng.uniform(-L / 2 + 1.5, L / 2 - 1.5)
        zc = z0 + rng.uniform(0.5, 1.6)
        for _ in range(int(rng.integers(3, 6))):
            r = dr * rng.uniform(0.8, 1.3)
            out.append(Manifold.sphere(r, 10).scale((1.2, 0.6, 1.0))
                       .translate((u0 + rng.uniform(-1.2, 1.2), -0.15, zc + rng.uniform(-0.5, 0.5))))
    return U(out)


def _abutments(rng):
    za = _za()
    zt = _za_top()
    parts = []
    for s in (-1, 1):
        x0, x1 = sorted((s * XW, s * (HX - 0.4)))
        ab = box(x0, x1, -HY + 0.6, HY - 0.6, za - 0.6, zt)
        L = HX - 0.4 - XW
        # #553: quoins at both ends of the stream face; chipped arrises and lichen below
        tex_in = ashlar_texture(2 * (HY - 0.6), za - 0.6, zt, rng, quoins=True, drafted=False, course=fdm_pick((1.75, 1.8), (2.1, 2.2)),
                                length=(3.5, 5.5))
        tex_in = D(tex_in, _spalls(2 * (HY - 0.6), za - 0.6, zt, rng)) if not config.FDM else tex_in
        if not config.FDM:                                 # FDM: lichen is sub-line relief
            tex_in = U([tex_in, _lichen(2 * (HY - 0.6), za - 0.4, rng)])
        # inner face (toward the stream): the face-local front faces -Y, rotate so it faces -s*X
        tex_in = tex_in.rotate((0, 0, 90 if s < 0 else -90)).translate((s * XW, 0, 0))
        tex_side = []
        for sy in (-1, 1):
            t = ashlar_texture(L, za - 0.6, zt, rng, quoins=False, drafted=False, course=fdm_pick((1.75, 1.8), (2.1, 2.2)))
            t = t.translate((s * (XW + L / 2), -HY + 0.6, 0)) if sy < 0 else t.rotate((0, 0, 180)).translate((s * (XW + L / 2), HY - 0.6, 0))
            tex_side.append(t)
        coping = box(x0 - (0.5 if s > 0 else 0), x1 + (0.5 if s < 0 else 0), -HY + 0.3, HY - 0.3, zt - 0.6, zt + 0.4)
        # the end toward the road: coursed like the sides, with a flight of stone steps up between two cheek walls
        t = ashlar_texture(2 * (HY - 0.6), za - 0.6, zt, rng, quoins=True, drafted=False, course=fdm_pick((1.75, 1.8), (2.1, 2.2)))
        tex_side.append(t.rotate((0, 0, 90 if s > 0 else -90)).translate((s * (HX - 0.4), 0, 0)))
        well = box(*sorted((s * XD, s * (HX + 2))), -YS, YS, za, zt + 9)
        body = D(U([ab, tex_in, coping] + tex_side), [well])
        rise = (zt + TD - za) / 3
        tr = (HX - 0.4 - XD) / 2
        steps = []
        for k in (1, 2):
            xo = XD + tr * (3 - k)
            a, b = sorted((s * (XD - 0.2), s * xo))
            steps.append(box(a, b, -YS - 0.2, YS + 0.2, za - 0.3, za + k * rise))
            # worn hollow in the middle of each tread
            steps[-1] = steps[-1] - _ball(s * (xo - 0.2), rng.uniform(-1, 1), za + k * rise + 1.0, 1.6, 4.6, 1.3, 32)
        # deck sill: a stone beam under the last plank
        a, b = sorted((s * (XD - 1.8), s * (XD + 0.02)))
        steps.append(box(a, b, -DW, DW, zt - 0.2, zt + TD - 0.3))
        parts += [body] + steps
    return U(parts)


def jp_arched_bridge(seed=244):
    rng = np.random.default_rng(seed)
    return {"bridge": U([_base(rng), _abutments(rng), _under(), _deck(), _railings(), _stream_life(rng)])}


JP_ARCHED_BRIDGE = {
    "jp_arched_bridge": ("Arched Bridge", (3, 1), jp_arched_bridge),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_arched_bridge.py",
#  "items": [
#   {"id": "village:jp_arched_bridge", "name": "Arched Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/jp_arched_bridge.jpg", "function": "jp_arched_bridge",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///

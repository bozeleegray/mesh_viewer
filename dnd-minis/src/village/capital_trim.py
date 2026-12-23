"""Royal Capital (#209): trim kit for the arch, fountain, jail, mage tower and market hall
(#223-#226, #228): dressed limestone ashlar, round-tower ashlar cuts, slate cones with finials, a
carved royal crest (original design) and hanging banners. The wall pieces and their dog-bone clip
live in capital_kit.

Face-local frame as in vkit: x along the face, y = 0 on the surface with relief proud toward -y,
z up.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.vkit import D, U, box, cyl, prism

# (a, b, e) -> (x = a, y = -e, z = b): a polygon drawn in the face plane (x, z), extruded out of
# the face toward -y over e. Determinant +1.
XZ = np.array([[1, 0, 0], [0, 0, -1], [0, 1, 0]], float)

LIMESTONE = (196, 188, 170)


def relief(poly, p, back=0.3):
    """Face-local relief: polygon in (x, z) standing p proud of the face (y from -p to back)."""
    return prism(poly, -back, p, A=XZ)


def gap():
    return fdm_pick(0.35, 0.6)


def ashlar(L, z0, z1, rng, course=3.4, length=(5.6, 7.4), proud=None, x_margin=0.0):
    """Dressed limestone: regular courses, stretchers staggered half a block course to course,
    every stone proud of the face by the same small amount (so the face reads as ashlar, not
    rubble). Face-local; spans x from -L/2 + x_margin to L/2 - x_margin."""
    g = gap()
    p = proud if proud is not None else fdm_pick(0.3, 0.35)
    xa0, xb0 = -L / 2 + x_margin, L / 2 - x_margin
    stones = []
    z = z0
    row = 0
    n = max(1, int(round((z1 - z0) / course)))
    ch = (z1 - z0) / n
    for row in range(n):
        za = z0 + row * ch
        ln = rng.uniform(*length)
        x = xa0 - (ln / 2 if row % 2 else rng.uniform(0, ln * 0.3))
        while x < xb0:
            ln = rng.uniform(*length)
            a, b = max(x, xa0), min(x + ln, xb0)
            if b - a > 1.4:
                stones.append(box(a + g / 2, b - g / 2, -p, 0.3, za + g / 2, za + ch - g / 2))
            x += ln
    return U(stones)


def round_ashlar_cuts(cx, cy, r, z0, z1, rng, course=3.4, block=6.0, skip=None):
    """Joint grooves for a round tower: horizontal ring grooves every course and radial head
    joints staggered half a block course to course."""
    g = gap()
    dep = fdm_pick(0.35, 0.45)
    n = max(1, int(round((z1 - z0) / course)))
    ch = (z1 - z0) / n
    cuts = []
    ring_out = r + 1.0
    for i in range(1, n):
        z = z0 + i * ch
        cuts.append(cyl(cx, cy, z - g / 2, ring_out, g, config.seg(96)) - cyl(cx, cy, z - g, r - dep, g * 2 + 0.01, config.seg(96)))
    k = max(6, int(2 * math.pi * r / block))
    for i in range(n if not config.FDM else 0):     # FDM: course lines only
        za = z0 + i * ch
        off = (0.5 if i % 2 else 0.0) + rng.uniform(-0.08, 0.08)
        for j in range(k):
            a = 2 * math.pi * (j + off) / k
            slab = box(r - dep, r + 1.0, -g / 2, g / 2, za, za + ch).rotate((0, 0, math.degrees(a)))
            cuts.append(slab.translate((cx, cy, 0)))
    c = U(cuts)
    if skip is not None:
        c = c - skip
    return c


def slate_cone(cx, cy, z0, r, h, rng, row=2.6, finial=True):
    """Conical slate roof: stacked frustum tiers (each tier's butt stands proud of the one above)
    with staggered vertical slate joints on resin, a lead cap and a spire finial with a ball.
    Flat underside at z0."""
    seg = config.seg(96)
    eh = fdm_pick(0.9, 1.2)                        # square eave band: the cone never ends in a knife edge
    eave = cyl(cx, cy, z0, r + 0.3, eh, seg)
    z0 += eh - 0.01
    tiers = [eave]
    n = max(2, int(h * 0.82 / row))
    hs = h * 0.82
    for i in range(n):
        za = z0 + i * hs / n
        zb = za + hs / n + 0.6
        ra = r * (1 - (za - z0) / h)
        rb = r * (1 - (zb - z0) / h)
        butt = fdm_pick(0.45, 0.55)
        bh = fdm_pick(0.8, 1.1)                    # square butt edge: no knife-edged tier lips
        tiers.append(cyl(cx, cy, za, ra + butt, bh, seg))
        tiers.append(Manifold.cylinder(zb - za - bh, ra + butt, rb, seg).translate((cx, cy, za + bh - 0.01)))
    cone = Manifold.cylinder(h, r, 0.0, seg).translate((cx, cy, z0))
    m = U([cone] + tiers)
    if not config.FDM:
        slits = []
        for i in range(n):
            za = z0 + i * hs / n
            ra = r * (1 - (za - z0) / h) + 0.6
            k = max(8, int(2 * math.pi * ra / 3.6))
            off = 0.5 * (i % 2)
            for j in range(k):
                a = 360.0 * (j + off) / k
                s = box(ra - 0.6, ra + 1.0, -0.17, 0.17, za - 0.01, za + hs / n * 0.75).rotate((0, 0, a))
                slits.append(s.translate((cx, cy, 0)))
        m = D(m, slits)
    # lead cap where the slates stop, then the spire
    zc = z0 + hs
    rc = r * (1 - hs / h)
    cap = Manifold.cylinder(h - hs, rc + 0.3, 0.0, seg).translate((cx, cy, zc - 0.2))
    parts = [m, cap]
    if finial:
        rf = fdm_pick(0.55, 0.65)
        top = z0 + h
        parts.append(cyl(cx, cy, top - 1.0, rf, 5.5, 16))
        parts.append(Manifold.sphere(fdm_pick(1.0, 1.2), 24).translate((cx, cy, top + 1.2)))
        parts.append(Manifold.cylinder(1.2, rf + 0.4, rf, 16).translate((cx, cy, top + 3.0)))
        parts.append(Manifold.cylinder(1.6, rf, 0.15, 16).translate((cx, cy, top + 4.2)))
    return U(parts)


def crest(u, zc, s=1.0, p=0.7):
    """Carved royal crest of original design, face-local, centred at (u, zc): a heater shield with
    a raised border and a chevron, a five-point star in chief, and a three-tined crown with a band
    and a ball on each tine standing on the shield's top edge. s scales it (1.0 = 8 x 13 mm)."""
    w, h = 8.0 * s, 9.0 * s
    zt = zc + h / 2 - 2.0 * s
    zb = zt - h
    right = [(u + w / 2, zt - h * 0.45)] + [(u + w / 2 * math.cos(i / 8 * math.pi / 2),
                                             zt - h * 0.45 - h * 0.55 * math.sin(i / 8 * math.pi / 2)) for i in range(1, 9)]
    left = [(2 * u - x, z) for (x, z) in reversed(right)][1:]
    poly = [(u - w / 2, zt), (u + w / 2, zt)] + right + left
    shield = relief(poly, p * 0.6)
    bw = fdm_pick(0.7, 1.0)
    zm = zt - h / 2
    f = 1 - 2 * bw / w
    inner = relief([(u + (x - u) * f, zm + (z - zm) * (1 - 2 * bw / h)) for (x, z) in poly], p + 0.5)
    border = relief(poly, p) - inner                 # raised border ring proud of the field
    cw = fdm_pick(0.9, 1.1)
    zcv = zt - h * 0.55
    chev = U([relief([(u - w * 0.4, zcv - h * 0.15), (u, zcv + h * 0.12), (u, zcv + h * 0.12 + cw),
                      (u - w * 0.4, zcv - h * 0.15 + cw)], p + 0.25),
              relief([(u + w * 0.4, zcv - h * 0.15), (u + w * 0.4, zcv - h * 0.15 + cw), (u, zcv + h * 0.12 + cw),
                      (u, zcv + h * 0.12)], p + 0.25)]) ^ relief(poly, p + 1.0)
    star = []
    rs, ri = 1.5 * s, 0.65 * s
    zs = zt - h * 0.2
    pts = []
    for i in range(10):
        a = math.pi / 2 + i * math.pi / 5
        rr = rs if i % 2 == 0 else ri
        pts.append((u + rr * math.cos(a), zs + rr * math.sin(a)))
    star = relief(pts, p + 0.25)
    # crown on the top edge
    cb = 1.3 * s
    band = relief([(u - w * 0.38, zt - 0.2), (u + w * 0.38, zt - 0.2), (u + w * 0.38, zt + cb), (u - w * 0.38, zt + cb)], p + 0.2)
    tines = []
    for k, x in enumerate((-w * 0.3, 0.0, w * 0.3)):
        th = (2.6 if k == 1 else 2.0) * s
        tw = fdm_pick(0.9, 1.1) * max(s, 1.0)
        tines.append(relief([(u + x - tw, zt + cb - 0.1), (u + x + tw, zt + cb - 0.1), (u + x, zt + cb + th)], p + 0.2))
        tines.append(Manifold.sphere(fdm_pick(0.55, 0.65) * max(s, 1.0), 16).scale((1, 0.6, 1)).translate(
            (u + x, -p * 0.5, zt + cb + th + 0.2)))
    return U([shield, border, chev, star, band] + tines)


def banner(u, z_top, w, h, p_face=0.0, swallow=True, rng=None):
    """Hanging cloth banner, face-local: a rod on two brackets at z_top, the cloth hanging in two
    soft vertical folds, a swallowtail hem and a small crest on it. Proud of the face by up to
    p_face + 1.6."""
    t = fdm_pick(0.8, 1.1)
    y0 = -p_face - 0.25 - t
    folds = []
    n = 3
    for i in range(n):
        a = u - w / 2 + i * w / n
        b = a + w / n
        depth = 0.35 if i % 2 else 0.0
        folds.append(box(a, b + 0.01, y0 - depth, -p_face + 0.3, z_top - h, z_top - 0.6))
    cloth = U(folds)
    if swallow:
        notch = relief([(u - w * 0.28, z_top - h - 0.1), (u + w * 0.28, z_top - h - 0.1), (u, z_top - h + w * 0.42)], 6.0, back=2.0)
        cloth = cloth - notch
    rod = box(u - w / 2 - 1.0, u + w / 2 + 1.0, y0 - 0.6, y0 + 0.9, z_top - 0.6, z_top + 0.6)
    knobs = [Manifold.sphere(0.8, 16).translate((x, y0 + 0.15, z_top)) for x in (u - w / 2 - 1.2, u + w / 2 + 1.2)]
    br = [box(x - 0.5, x + 0.5, y0 - 0.2, 0.3, z_top - 0.6, z_top + 0.4) for x in (u - w / 2 + 0.6, u + w / 2 - 0.6)]
    # a gallows bracket under each end of the rod (45 degrees, prints from the wall)
    stays = [prism([(0.3, z_top - 2.2), (0.3, z_top - 0.5), (y0 - 0.2 + 0.0, z_top - 0.5)], x - 0.4, x + 0.4)
             for x in (u - w / 2 + 0.6, u + w / 2 - 0.6)]
    emb = crest(u, z_top - h * 0.42, s=min(0.62, w / 13.0), p=0.4).translate((0, y0 + p_face, 0))
    return U([cloth, rod, emb] + knobs + br + stays)


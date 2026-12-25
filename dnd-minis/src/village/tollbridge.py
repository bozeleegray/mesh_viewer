"""Rustic Town Toll Bridge (#164, set #146). A timber trestle bridge, 3x1 squares, laid along X. A
half-timber toll hut on a fieldstone abutment holds the west bank; a plank deck on stringers crosses a
clear span sized for a 1 in (25.4 mm) stream terrain piece to a trestle bent on the east bank, from where
a cleated plank ramp runs down to the ground. Handrails (posts, mid and top rails) line both sides, and a
lift barrier (a boom pivoted on a post, a counterweight stone hung at its butt, the tip resting in a
forked post) closes the deck in front of the hut door. Two pieces: bridge (abutment, hut walls, deck,
bents, ramp, rails, barrier) and the hut roof. Builder returns {piece_name: Manifold} in assembled
position and is registered in buildings.BUILDINGS."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.carpenter import _ell
from village.cooper import _wall
from village.vkit import (T, D, U, box, cyl, floorboards, gable_roof, on_face, prism, rod, stone_texture)

G = 25.4
XA, XB = -1.5 * G, 1.5 * G        # footprint -38.1 .. 38.1
YH = 0.5 * G                      # footprint half-width 12.7
ZD = 10.0                         # deck top (and hut floor) above the table
SPAN_X0, SPAN_X1 = -7.9, 20.9     # clear span between the bents: 28.8 mm for a 25.4 mm stream piece
CLEAR_Z = ZD - 3.4                # nothing hangs below this over the span (stream pieces up to 6 mm)

XZ = np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float)   # prism: profile in XZ, extruded along Y


def _hull(*parts):
    from manifold3d import Manifold
    return Manifold.batch_hull(list(parts))


# ------------------------------------------------------------------ abutment
def _abutment(x0, x1, y0, y1, z1, rng):
    """Fieldstone abutment block with coursed stones (and quoins) proud on all four faces."""
    core = box(x0, x1, y0, y1, 0, z1)
    L, W = x1 - x0, y1 - y0
    xc = (x0 + x1) / 2
    tex = [
        stone_texture(L, 0, z1, rng, proud=(0.3, 0.6)).translate((xc, y0, 0)),
        stone_texture(L, 0, z1, rng, parity=1, proud=(0.3, 0.6)).rotate((0, 0, 180)).translate((xc, y1, 0)),
        stone_texture(W, 0, z1, rng, parity=1, proud=(0.3, 0.6)).rotate((0, 0, 90)).translate((x1, 0, 0)),
        stone_texture(W, 0, z1, rng, proud=(0.3, 0.6)).rotate((0, 0, -90)).translate((x0, 0, 0)),
    ]
    return U([core] + [t ^ box(XA, XB, -YH, YH, 0, z1) for t in tex])


# ------------------------------------------------------------------ trestle bent
def _bent(xb, rng):
    """Trestle bent across the bridge at x = xb: mudsill on the ground, two plumb inner posts and two
    battered outer posts, a cap beam under the stringers and a diagonal sway brace on the stream face."""
    zc0, zc1 = ZD - 3.4 - 1.6, ZD - 3.4          # cap beam
    pw = 0.8                                      # half post width
    sill = box(xb - 1.3, xb + 1.3, -12.4, 12.4, 0, 1.0)
    cap = box(xb - 1.2, xb + 1.2, -12.4, 12.4, zc0, zc1)
    posts = [box(xb - pw, xb + pw, y - pw, y + pw, 0.8, zc0 + 0.2) for y in (-4.5, 4.5)]
    for s in (-1, 1):   # battered outer posts: feet splayed out to the sill ends
        posts.append(_hull(box(xb - pw, xb + pw, s * 11.6 - pw, s * 11.6 + pw, 0.8, 0.81),
                           box(xb - pw, xb + pw, s * 10.2 - pw, s * 10.2 + pw, zc0 + 0.19, zc0 + 0.2)))
    face = xb + 1.2 if xb < 0 else xb - 1.2 - 0.9    # stream-facing side of the bent
    bt = fdm_min(0.9, 1.1)
    brace = _hull(box(face, face + bt, -11.0, -9.8, 1.0, 2.2), box(face, face + bt, 9.8, 11.0, zc0 - 1.2, zc0))
    return U([sill, cap, brace] + posts)


# ------------------------------------------------------------------ deck and ramp
def _deck(x0, x1, rng):
    """Plank deck from x0 to x1: a sub-floor slab with individual planks across it (ends staggered,
    seams between them, nail heads at the stringers) and four stringers beneath."""
    planks = []
    pitch = 2.6
    gap = 0.0 if config.FDM else 0.3       # seams between the planks (resin only)
    for k, xp in enumerate(np.arange(x0, x1 - 0.5, pitch)):
        xq = min(xp + pitch - gap, x1)
        ya = -12.0 - rng.uniform(0.0, 0.5)
        yb = 12.0 + rng.uniform(0.0, 0.5)
        planks.append(box(xp, xq, ya, yb, ZD - 1.4, ZD))
    nails = []
    if not config.FDM:
        for xp in np.arange(x0, x1 - 0.5, pitch):
            for y in (-9.5, 9.5):
                for dx in (0.7, pitch - 1.0):
                    nails.append(cyl(xp + dx, y, ZD - 0.05, 0.35, 0.18, 8))
    stringers = [box(x0 + 0.6, x1, y - 0.9, y + 0.9, ZD - 3.4, ZD - 1.35) for y in (-9.5, -3.2, 3.2, 9.5)]
    return U(planks + nails + stringers)


def _ramp_z(x, x0, x1, z_end):
    return ZD + (x - x0) * (z_end - ZD) / (x1 - x0)


def _ramp(x0, x1, z_end, rng):
    """Plank ramp from the deck end (x0, deck height) down to a log sill on the ground at x1, with
    stringers beneath and cleats nailed across it for footing."""
    th = 1.4
    slab = prism([(x0, ZD - th), (x0, ZD), (x1, z_end), (x1, z_end - th)], -12.0, 12.0, A=XZ)
    # stringers: a 2 mm band under the slab, clipped at the ground; the foot rests on a log sill
    zr = lambda x: _ramp_z(x, x0, x1, z_end)
    stringers = [prism([(x0 - 1.2, ZD - 3.4), (x0 - 1.2, ZD - th + 0.05), (x1 - 0.5, z_end - th + 0.05), (x1 - 0.5, zr(x1 - 0.5) - th - 2.0)],
                       y - 0.9, y + 0.9, A=XZ) ^ box(x0 - 2, x1, -YH, YH, 0, ZD) for y in (-9.5, -3.2, 3.2, 9.5)]
    sill = box(x1 - 3.4, XB - 0.3, -12.4, 12.4, 0, 1.2)
    cleats = []
    cw = fdm_min(1.0, 1.2)
    ang = float(np.degrees(np.arctan2(ZD - z_end, x1 - x0)))
    for xc in np.arange(x0 + 2.0, x1 - 1.0, 2.8):   # square to the slope: no acute edges
        cleats.append(box(-cw / 2, cw / 2, -11.0, 11.0, -0.6, 0.8).rotate((0, ang, 0)).translate((xc, 0, zr(xc))))
    seams = []
    if not config.FDM:   # board seams along the ramp
        for y in np.arange(-12.0 + 3.0, 12.0, 3.0):
            seams.append(prism([(x0 + 0.3, ZD - 0.25), (x0 + 0.3, ZD + 0.1), (x1 - 0.3, z_end + 0.1), (x1 - 0.3, z_end - 0.25)],
                               y - 0.17, y + 0.17, A=XZ))
    return U([D(slab, seams), sill] + stringers + cleats)


# ------------------------------------------------------------------ handrails
def _rails(posts, zfun):
    """Handrails on both sides: square posts with chamfered caps at the given x positions, a mid rail and
    a top rail between consecutive posts following the deck/ramp height zfun(x)."""
    parts = []
    pw = 0.8
    rh = fdm_min(1.2, 1.3)
    for s in (-1, 1):
        yo = s * (YH - 0.9)
        for x in posts:
            z0 = zfun(x)
            top = z0 + 13.0
            parts.append(box(x - pw, x + pw, yo - pw, yo + pw, z0 - 1.4, top))
            parts.append(_hull(box(x - pw, x + pw, yo - pw, yo + pw, top - 0.01, top),
                               box(x - 0.4, x + 0.4, yo - 0.4, yo + 0.4, top + 0.6, top + 0.61)))
        for xa, xb in zip(posts[:-1], posts[1:]):
            for dz in (5.6, 11.2):
                za, zb = zfun(xa) + dz, zfun(xb) + dz
                parts.append(_hull(box(xa, xa + 0.01, yo - 0.6, yo + 0.6, za, za + rh),
                                   box(xb - 0.01, xb, yo - 0.6, yo + 0.6, zb, zb + rh)))
    return U(parts)


# ------------------------------------------------------------------ lift barrier
def _barrier(xb):
    """Lift barrier across the deck at x = xb: a boom pinned to a pivot post on the north rail line, its
    butt weighted with a lashed stone, its tip lying in the fork of a rest post on the south side."""
    rb = config.r_haft(0.85)
    zb = ZD + 12.2
    yp = YH - 0.9
    piv = box(xb - 2.4, xb - 0.8, yp - 0.8, yp + 0.8, ZD - 1.2, zb + 2.6)
    cap = _hull(box(xb - 2.4, xb - 0.8, yp - 0.8, yp + 0.8, zb + 2.59, zb + 2.6),
                box(xb - 2.0, xb - 1.2, yp - 0.4, yp + 0.4, zb + 3.2, zb + 3.21))
    pin = rod((xb - 3.0, yp, zb + 0.6), (xb + 1.0, yp, zb + 0.6), config.r_haft(0.45))
    boom = rod((xb, YH - 0.5, zb + 0.6), (xb, -YH + 1.0, zb), rb, 16)
    tip = _ell(xb, -YH + 1.2, zb, rb, 0.8, rb, 12)
    # counterweight: a rough stone lashed under the butt, between the pivot post and the hut side
    stone = _ell(xb + 0.4, yp - 0.6, zb - 3.4, 1.7, 1.3, 1.6, 16)
    rope = rod((xb + 0.4, yp - 0.6, zb - 2.2), (xb, yp - 0.4, zb + 0.6), config.r_haft(0.45))
    # banding stripes on the boom (raised iron hoops)
    bands = [cyl(0, 0, 0, rb + 0.25, fdm_min(0.6, 1.0), 16).rotate((90, 0, 0)).translate((xb, y, zb + 0.6 - 0.6 * (YH - y) / (2 * YH)))
             for y in (5.0, -2.0, -9.0)]
    # rest post with a fork on the south rail line
    yr = -YH + 0.9
    rest = box(xb - 0.8, xb + 0.8, yr - 0.8, yr + 0.8, ZD - 1.2, zb - rb)
    fw = fdm_min(0.7, 1.0)
    fork = [box(xb - rb - fw, xb - rb, yr - 0.8, yr + 0.8, zb - rb - 0.05, zb + rb + 0.4),
            box(xb + rb, xb + rb + fw, yr - 0.8, yr + 0.8, zb - rb - 0.05, zb + rb + 0.4),
            box(xb - rb - fw, xb + rb + fw, yr - 0.8, yr + 0.8, zb - rb - 0.8, zb - rb + 0.05)]
    return U([piv, cap, pin, boom, tip, stone, rope, rest] + bands + fork)


# ------------------------------------------------------------------ toll hut interior
def _strongbox(x, y, z0):
    b = box(x - 2.4, x + 2.4, y - 1.7, y + 1.7, z0, z0 + 3.0)
    lid = _hull(box(x - 2.5, x + 2.5, y - 1.8, y + 1.8, z0 + 3.0, z0 + 3.3), box(x - 2.5, x + 2.5, y - 1.0, y + 1.0, z0 + 3.9, z0 + 4.0))
    bands = [box(xx - 0.4, xx + 0.4, y - 1.95, y + 1.95, z0 - 0.0, z0 + 3.9) for xx in (x - 1.4, x + 1.4)]
    hasp = box(x - 0.5, x + 0.5, y - 2.2, y - 1.6, z0 + 1.8, z0 + 3.4)
    return U([b, lid, hasp] + bands)


def _stool(x, y, z0):
    seat = cyl(x, y, z0 + 5.6, 1.9, 1.0, config.seg(24))
    legs = [rod((x + 1.1 * np.cos(a), y + 1.1 * np.sin(a), z0 + 5.8), (x + 1.9 * np.cos(a), y + 1.9 * np.sin(a), z0 - 0.2),
                config.r_haft(0.5)) for a in (0.4, 2.5, 4.6)]
    return U([seat] + legs)


def _desk(x0, x1, y0, y1, z0, rng):
    """Toll keeper's counter under the hatch: a plank top on two trestle ends, a ledger, a coin bowl and
    a stack of coins."""
    zt = z0 + 11.0
    top = box(x0, x1, y0, y1, zt - 1.2, zt)
    ends = [box(x - 0.7, x + 0.7, y0 + 0.4, y1 - 0.4, z0 - 0.1, zt - 1.1) for x in (x0 + 1.2, x1 - 1.2)]
    stretch = box(x0 + 1.0, x1 - 1.0, (y0 + y1) / 2 - 0.5, (y0 + y1) / 2 + 0.5, z0 + 2.5, z0 + 3.5)
    xm = (x0 + x1) / 2
    ledger = box(xm - 2.6, xm + 0.4, y0 + 0.8, y1 - 0.8, zt - 0.05, zt + 0.9)
    spine = cyl(0, 0, 0, 0.5, 3.0, 12).rotate((0, 90, 0)).translate((xm - 2.6, y0 + 0.8, zt + 0.45))
    bowl = cyl(x1 - 2.6, (y0 + y1) / 2, zt - 0.05, 1.5, 1.0, 20, r2=1.9) - \
        _ell(x1 - 2.6, (y0 + y1) / 2, zt + 1.0, 1.9 - fdm_min(0.8, 1.1), 1.9 - fdm_min(0.8, 1.1), 0.5, 16)
    coins = [cyl(x1 - 5.2, y0 + 1.6, zt - 0.05 + k * 0.45, 0.9, 0.5, 16) for k in range(3)]
    return U([top, stretch, ledger, spine, bowl] + ends + coins)


def _peg_lantern(x, yw, z):
    """Lantern hung on a peg from the wall y = yw (toward -y): peg, ring, lantern body with a
    pyramid cap and a foot."""
    peg = box(x - 0.45, x + 0.45, yw - 2.2, yw + 0.3, z - 0.45, z + 0.45)
    ring = rod((x, yw - 1.8, z + 0.3), (x, yw - 1.8, z - 1.2), config.r_haft(0.4), 12)
    body = box(x - 1.0, x + 1.0, yw - 2.8, yw - 0.8, z - 4.4, z - 1.6)
    if not config.FDM:
        body = D(body, [box(x - 0.6, x + 0.6, yw - 3.0, yw - 0.6, z - 4.0, z - 2.0)]) + box(x - 0.7, x + 0.7, yw - 2.5, yw - 1.1, z - 4.2, z - 1.8)
    cap = _hull(box(x - 1.2, x + 1.2, yw - 3.0, yw - 0.6, z - 1.61, z - 1.2), box(x - 0.3, x + 0.3, yw - 2.1, yw - 1.5, z - 0.5, z - 0.49))
    foot = box(x - 1.2, x + 1.2, yw - 3.0, yw - 0.6, z - 4.8, z - 4.39)
    return U([peg, ring, body, cap, foot])


def _wall_bench(xw, y0, y1, z0, h=4.6, d=2.4):
    """Plank bench along the wall x = xw (bench toward +x) on two slab ends."""
    st = config.fdm_pick(0.9, 1.2)
    seat = box(xw - 0.01, xw + d, y0, y1, z0 + h - st, z0 + h)
    ends = [box(xw - 0.01, xw + d - 0.3, y, y + config.fdm_pick(1.0, 1.2), z0 - 0.1, z0 + h - st + 0.01) for y in (y0 + 0.6, y1 - 1.8)]
    return U([seat] + ends)


def _water_barrel(x, y, z0, r=1.9, h=5.0):
    """Water barrel with a dished water surface, two hoops (resin) and a dipper hooked on the rim."""
    body = cyl(x, y, z0 - 0.1, r * 0.9, h / 2, config.seg(24), r2=r) + cyl(x, y, z0 + h / 2 - 0.11, r, h / 2, config.seg(24), r2=r * 0.9)
    body = body - cyl(x, y, z0 + h - 0.6, r * 0.9 - config.fdm_pick(0.6, 0.9), 1, config.seg(24))
    parts = [body]
    if not config.FDM:
        parts += [cyl(x, y, zz, r * 0.95 + 0.2, 0.5, config.seg(24)) for zz in (z0 + 0.8, z0 + h - 1.4)]
    hr = config.r_haft(0.4)
    parts.append(rod((x + r * 0.6, y, z0 + h - 0.4), (x + r * 0.9 + 0.3, y, z0 + h + 2.0), hr, 12))      # dipper handle
    parts.append(cyl(x + r * 0.2, y, z0 + h - 0.8, 0.7, 0.8, 16))                                     # dipper bowl in the water
    return U(parts)


def _sign(u0, u1, z0, z1):
    """Toll board for the south wall (face-local, outer face at y = 0): a plank board fixed over the
    framing with a raised frame, a raised coin and three tally strokes."""
    fy = config.fdm_pick(-1.1, -1.3)
    board = box(u0, u1, fy, 0.05, z0, z1)
    fw = fdm_min(0.7, 1.0)
    frame = board - box(u0 + fw, u1 - fw, -3, 1, z0 + fw, z1 - fw)
    frame = frame.translate((0, -0.3, 0))
    uc, zc = (u0 + u1) / 2, z0 + (z1 - z0) * 0.62
    coin = cyl(0, 0, 0, 1.3, 0.6, 20).rotate((90, 0, 0)).translate((uc, fy + 0.3, zc))
    tallies = [box(u - 0.3, u + 0.3, fy - 0.3, fy + 0.05, z0 + 1.2, z0 + 2.6) for u in (uc - 1.1, uc, uc + 1.1)]
    return U([board, frame, coin] + tallies)


# ------------------------------------------------------------------ detail pass
def _ivy(x0, x1, yw, z0, z1, rng, n=3):
    """Ivy climbing the south face of the abutment (outer face at y = yw, proud toward -y): n stems
    snaking up from the ground with side shoots, leaves as flattened lumps on resin."""
    rs = fdm_pick(0.45, 0.6)
    parts = []
    for k in range(n):
        x = x0 + (x1 - x0) * (k + 0.5) / n + rng.uniform(-1.5, 1.5)
        pts = []
        for j, z in enumerate(np.linspace(z0, z1, 7)):
            pts.append((x + 1.2 * math.sin(j * 1.3 + k), yw + rs - 0.6, z))     # stems stand 0.6 mm proud (footprint)
        for a, b in zip(pts[:-1], pts[1:]):
            parts.append(_hull(Manifold.sphere(rs, 10).translate(a), Manifold.sphere(rs, 10).translate(b)))
        for j in (2, 4):
            a = pts[j]
            b = (a[0] + rng.choice([-1, 1]) * 2.4, a[1], a[2] + 1.6)
            parts.append(_hull(Manifold.sphere(rs * 0.9, 10).translate(a), Manifold.sphere(rs * 0.9, 10).translate(b)))
        if not config.FDM:
            for p in pts[1:]:
                for sx in (-1, 1):
                    parts.append(Manifold.sphere(1.0, 12).scale((0.85, 0.4, 0.7)).rotate((0, sx * 35, 0))
                                 .translate((p[0] + sx * 0.8, yw - 0.15, p[2] + 0.3)))
    return U(parts)


def _post_lamp(x, y, z_top):
    """Small lamp standing on a rail-post cap: a base plate, a box lantern with recessed panes (resin) and
    a pyramid roof with a ring."""
    zb = z_top + 0.4
    parts = [box(x - 0.85, x + 0.85, y - 0.85, y + 0.85, z_top - 0.2, zb + fdm_pick(0.6, 1.0))]
    zl = zb + fdm_pick(0.6, 1.0) - 0.05
    lan = box(x - 0.75, x + 0.75, y - 0.75, y + 0.75, zl, zl + 2.4)
    if not config.FDM:
        lan = D(lan, [box(x - 0.3, x + 0.3, y - 1.2, y - 0.5, zl + 0.4, zl + 2.0), box(x - 0.3, x + 0.3, y + 0.5, y + 1.2, zl + 0.4, zl + 2.0),
                      box(x - 1.2, x - 0.5, y - 0.3, y + 0.3, zl + 0.4, zl + 2.0), box(x + 0.5, x + 1.2, y - 0.3, y + 0.3, zl + 0.4, zl + 2.0)])
    roof = _hull(box(x - 0.88, x + 0.88, y - 0.88, y + 0.88, zl + 2.35, zl + 2.35 + fdm_pick(0.6, 1.0)),
                 box(x - 0.2, x + 0.2, y - 0.2, y + 0.2, zl + 3.6, zl + 3.65))
    ring = Manifold.sphere(fdm_pick(0.45, 0.6), 12).translate((x, y, zl + 3.9))
    return U(parts + [lan, roof, ring])


def _crow(x, y, z, rot=0.0):
    """A crow perched on a post top, facing rot degrees from +X: plump body, head, heavy beak and a
    wedge tail; feet tucked under (no thin legs)."""
    k = fdm_pick(1.0, 1.25)
    body = Manifold.sphere(1.0, 16).scale((1.4, 0.85, 0.95)).translate((0, 0, 1.0))
    head = Manifold.sphere(0.65, 14).translate((1.25, 0, 1.75))
    beak = _hull(Manifold.sphere(0.3, 8).translate((1.75, 0, 1.7)), Manifold.sphere(fdm_pick(0.12, 0.3), 6).translate((2.45, 0, 1.6)))
    tw = fdm_pick(0.35, 0.5)
    tail = _hull(box(-1.2, -1.1, -0.45, 0.45, 0.8, 0.8 + 2 * tw), box(-2.5, -2.45, -0.55, 0.55, 0.5, 0.5 + 2 * tw))
    feet = box(-0.4, 0.4, -0.45, 0.45, -0.1, 0.4)
    return U([body, head, beak, tail, feet]).scale((k, k, k)).rotate((0, 0, rot)).translate((x, y, z))


# ------------------------------------------------------------------ builder
def toll_bridge(seed=164):
    """Toll bridge, 3x1 squares (76.2 x 25.4 mm). West: half-timber toll hut (door onto the deck, hatch
    window with a counter, north and west windows, toll board; inside a stool, a strongbox, a wall bench, a
    water barrel and a lantern on a peg) on a fieldstone abutment. Middle: plank
    deck on four stringers across a 28.8 mm clear span (bents on both banks; clear height under the
    stringers 6.6 mm). East: trestle bent and a cleated plank ramp down to the ground. Handrails both
    sides with posts 13.5 mm apart or more, so a 25 mm base fits between them under the rails. Lift
    barrier across the deck by the hut door. Two pieces: bridge and roof (the hut roof)."""
    rng = np.random.default_rng(seed)

    # ---- toll hut: walls in hut-local coordinates (z = 0 at the abutment top), centred at xh
    w, d = 22.0, 22.0          # roof overhang: 2.0 at the gables (to x = -38.1), 1.7 at the eaves (to y = +-12.7)
    xh = XA + 2.0 + w / 2      # -25.1
    hw = 35.0
    zp = 5.0
    hut = [
        on_face(_wall("front", w, hw, zp, [{"kind": "window", "u": -3.0, "z0": 12.5, "w": 8.0, "h": 8.0}], rng), "front", w, d),
        on_face(_wall("back", w, hw, zp, [{"kind": "window", "u": 3.0, "z0": 14.0, "w": 8.0, "h": 9.0}], rng), "back", w, d),
        on_face(_wall("left", d, hw, zp, [{"kind": "window", "u": 0.0, "z0": 15.0, "w": 7.0, "h": 8.0}], rng), "left", w, d),
        on_face(_wall("right", d, hw, zp, [{"kind": "door", "u": 0.0, "z0": 0.0, "w": 10.0, "h": 30.5}], rng), "right", w, d),
    ]
    # door leaf swung inward against the north jamb
    leaf_t = config.fdm_pick(1.0, 1.3)
    hut.append(D(box(w / 2 - T - 10.0, w / 2 - T, 5.0, 5.0 + leaf_t, 0.3, 30.2),
                 [box(x - 0.17, x + 0.17, 5.0 - 0.1, 5.0 + 0.3, 0.2, 30.4) for x in np.arange(w / 2 - T - 10.0 + 2.5, w / 2 - T, 2.5)]))
    hut.append(U([box(w / 2 - T - 9.6, w / 2 - T - 0.4, 5.0 + leaf_t - 0.05, 5.0 + leaf_t + config.fdm_pick(0.5, 1.0), z, z + fdm_min(0.9, 1.1))
                  for z in (4.0, 25.0)]))
    # toll board on the south wall, east of the hatch
    hut.append(on_face(_sign(6.0, 10.4, 12.5, 20.0), "front", w, d))
    # interior: counter under the hatch, stool, strongbox (lantern, bench and water barrel below)
    iy0 = -d / 2 + T
    hut.append(_desk(-9.0, 1.0, iy0, iy0 + 4.6, 0.0, rng))
    hut.append(_stool(-4.0, iy0 + 8.0, 0.0))
    hut.append(_strongbox(-6.0, d / 2 - T - 2.2, 0.0))
    ix = w / 2 - T
    hut.append(_peg_lantern(4.5, d / 2 - T, 18.0))
    hut.append(_wall_bench(-ix, -3.4, 5.0, 0.0))
    hut.append(_water_barrel(5.0, -6.4, 0.0))
    hut = U(hut).translate((xh, 0, ZD))

    # ---- abutment under the hut, with floorboards cut into its top
    ab_x0, ab_x1 = XA + 0.7, -12.6
    abut = _abutment(ab_x0, ab_x1, -YH + 0.7, YH - 0.7, ZD, rng)
    abut = D(abut, [floorboards(w, d, 0.0).translate((xh, 0, ZD))])

    # ---- deck, bents, ramp
    xb1, xb2 = SPAN_X0 - 1.2, SPAN_X1 + 1.2       # bent centres -9.1 and 22.1
    deck = _deck(xh + w / 2, xb2 + 1.2, rng)
    bents = [_bent(xb1, rng), _bent(xb2, rng)]
    z_end = 2.2
    ramp = _ramp(xb2 + 1.2, XB - 0.6, z_end, rng)

    def zfun(x):
        if x <= xb2 + 1.2:
            return ZD
        return _ramp_z(x, xb2 + 1.2, XB - 0.6, z_end)

    rails = _rails([xh + w / 2 + 0.8, -0.2, 13.4, 27.0, XB - 1.5], zfun)
    barrier = _barrier(-7.0)
    # detail pass: ivy on the abutment's south face, a lamp on a rail post, a crow on another post
    yo = YH - 0.9
    extras = [_ivy(ab_x0 + 1.5, ab_x1 - 1.0, -YH + 0.7, 0.4, ZD - 1.0, np.random.default_rng(seed + 5)),
              _post_lamp(-0.2, -yo, ZD + 13.0), _crow(13.4, yo - fdm_pick(0.15, 0.4), ZD + 13.3, rot=180.0)]
    bridge = U([abut, hut, deck, ramp, rails, barrier] + bents + extras) ^ box(-50, 50, -50, 50, 0, 200)

    # ---- roof
    roof, _ = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=50, kind="shingle", oe=1.7, og=2.0,
                         gable="timber")
    roof = roof.translate((xh, 0, ZD))
    return {"bridge": bridge, "roof": roof}


toll_bridge.open_view = (("roof",),)


TOLL_BRIDGE = {
    "rustic_toll_bridge": ("Toll Bridge", (3, 1), toll_bridge),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/tollbridge.py",
#  "items": [
#   {"id": "village:rustic_toll_bridge", "name": "Toll Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/rustic_toll_bridge.jpg", "function": "toll_bridge",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///

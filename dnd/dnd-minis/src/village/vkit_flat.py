"""Flat walkable roof kit (#138) for village buildings on vkit wall shells (w x d, centred on the origin, front = -Y). The parapet is part of the wall shell; the roof deck is a separate flat slab that drops inside the parapet and seats on a 45-degree ledge round the inside of the walls, so it doubles as the removable lid and prints flat on its underside without supports. Also: crenellated or plain parapets, an open roof hatch with its lid, a ladder up to it, a stair head with a stair flight, protruding beam ends (vigas) and rain spouts. Face-local functions use the vkit face frame: x along the face, y depth into the wall (0 = outer surface), z up. Units mm, Z up."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.stilts import ladder
from village.vkit import CLEAR, T, D, U, box, cyl, floor_flags, prism

# vkit.prism axis map for a profile in the XZ plane extruded along y: (a, b, e) -> (x = a, y = e, z = b)
XZ = [[1, 0, 0], [0, 0, 1], [0, 1, 0]]


def parapet(w, d, z, h=5.0, pt=None, style="crenel", crenel_w=2.6, pitch=6.0, dep=1.8,
            faces=("front", "right", "back", "left")):
    """Parapet walls on the wall-top outline of a w x d shell, from z up to z + h, flush with the
    outer faces. style 'crenel' cuts merlon gaps; 'plain' adds a 45-degree-undercut coping."""
    pt = pt if pt is not None else fdm_pick(2.0, 2.0)
    z0, z1 = z - 0.01, z + h
    walls = {
        "front": box(-w / 2, w / 2, -d / 2, -d / 2 + pt, z0, z1),
        "back": box(-w / 2, w / 2, d / 2 - pt, d / 2, z0, z1),
        "left": box(-w / 2, -w / 2 + pt, -d / 2, d / 2, z0, z1),
        "right": box(w / 2 - pt, w / 2, -d / 2, d / 2, z0, z1),
    }
    p = U([walls[f] for f in ("front", "back", "left", "right") if f in faces])
    if style == "crenel":
        cuts = []
        if "front" in faces or "back" in faces:
            n = int((w - 4.0) // pitch)
            for k in range(n):
                u = (k + 0.5) * pitch - n * pitch / 2
                cuts.append(box(u - crenel_w / 2, u + crenel_w / 2, -d / 2 - 1, d / 2 + 1, z + h - dep, z + h + 1))
        if "left" in faces or "right" in faces:
            n = int((d - 4.0) // pitch)
            for k in range(n):
                v = (k + 0.5) * pitch - n * pitch / 2
                cuts.append(box(-w / 2 - 1, w / 2 + 1, v - crenel_w / 2, v + crenel_w / 2, z + h - dep, z + h + 1))
        p = D(p, cuts)
    elif style == "plain":
        copings = []
        zb, zt = z + h - 1.2, z + h
        if "front" in faces:
            copings.append(Manifold.batch_hull([
                box(-w / 2, w / 2, -d / 2, -d / 2 + pt, zb, zb + 0.01),
                box(-w / 2 - 0.4, w / 2 + 0.4, -d / 2 - 0.4, -d / 2 + pt + 0.4, z + h - 0.8, zt)]))
        if "back" in faces:
            copings.append(Manifold.batch_hull([
                box(-w / 2, w / 2, d / 2 - pt, d / 2, zb, zb + 0.01),
                box(-w / 2 - 0.4, w / 2 + 0.4, d / 2 - pt - 0.4, d / 2 + 0.4, z + h - 0.8, zt)]))
        if "left" in faces:
            copings.append(Manifold.batch_hull([
                box(-w / 2, -w / 2 + pt, -d / 2, d / 2, zb, zb + 0.01),
                box(-w / 2 - 0.4, -w / 2 + pt + 0.4, -d / 2 - 0.4, d / 2 + 0.4, z + h - 0.8, zt)]))
        if "right" in faces:
            copings.append(Manifold.batch_hull([
                box(w / 2 - pt, w / 2, -d / 2, d / 2, zb, zb + 0.01),
                box(w / 2 - pt - 0.4, w / 2 + 0.4, -d / 2 - 0.4, d / 2 + 0.4, z + h - 0.8, zt)]))
        p = U([p] + copings)
    else:
        raise ValueError(style)
    return p


def deck_ledge(w, d, z, t=T, width=1.4):
    """45-degree ledge round the inside of a w x d shell with walls t thick; its top face is at z
    (the deck underside rests on it)."""
    ix, iy = w / 2 - t, d / 2 - t
    e = 0.01
    k = fdm_pick(0.6, 1.0)                    # vertical land on the ledge's free edge (no knife edge)

    def prof(a, s):                           # a: inner wall face coordinate, s: +1 toward the room
        return [(a - s * e, z), (a + s * width, z), (a + s * width, z - k), (a - s * e, z - k - width - e)]
    front = prism(prof(-iy, 1), -ix, ix)
    back = prism(prof(iy, -1), -ix, ix)
    left = prism(prof(-ix, 1), -iy, iy, A=XZ)
    right = prism(prof(ix, -1), -iy, iy, A=XZ)
    return U([front, back, left, right])


def roof_deck(w, d, z_top, rng, deck=2.4, t=T, flags=True, skip=(), extras=()):
    """Removable flat deck slab that drops inside the parapet and rests on the deck ledge, with
    flagstone joints on resin. skip cutters keep areas free of joints; extras are unioned on."""
    slab = box(-(w / 2 - t - CLEAR), w / 2 - t - CLEAR, -(d / 2 - t - CLEAR), d / 2 - t - CLEAR, z_top - deck, z_top)
    if flags and not config.FDM:
        joints = floor_flags(w, d, z_top, rng, t=t + CLEAR + 0.4, size=5.0)
        if skip:
            joints = D(joints, list(skip))
        slab = D(slab, [joints])
    return U([slab] + list(extras))


def roof_hatch(x0, x1, y0, y1, z, lid_side, rng, depth=2.0):
    """Open hatch through a floor whose top is z: returns (hole cutter, lid). The plank lid lies
    flipped back on the floor on lid_side ('+x' or '-y'), with two straps and a ring.
    Returns (hole cutter, lid). Shared from the Stone Guard Tower (#175)."""
    hole = box(x0, x1, y0, y1, z - depth - 1, z + 1)
    th = fdm_min(0.9, 1.0)
    if lid_side == "+x":
        lx0, lx1, ly0, ly1 = x1 + 0.4, x1 + 0.4 + (x1 - x0), y0, y1
    else:
        lx0, lx1, ly0, ly1 = x0, x1, y0 - 0.4 - (y1 - y0), y0 - 0.4
    lid = box(lx0, lx1, ly0, ly1, z - 0.05, z + th)
    gw = fdm_pick(0.34, 0.55)
    along_x = lid_side == "+x"
    if along_x:
        g = [box(lx0 - 1, lx1 + 1, y - gw / 2, y + gw / 2, z + th - 0.3, z + th + 1) for y in np.linspace(ly0, ly1, 4)[1:-1]]
        st = [box(x - 0.5, x + 0.5, ly0 - 0.15, ly1 + 0.15, z - 0.05, z + th + 0.3) for x in (lx0 + 1.3, lx1 - 1.3)]
        ring = cyl(lx1 - 1.4, (ly0 + ly1) / 2, z + th - 0.05, 0.8, 0.45, 16)
    else:
        g = [box(x - gw / 2, x + gw / 2, ly0 - 1, ly1 + 1, z + th - 0.3, z + th + 1) for x in np.linspace(lx0, lx1, 4)[1:-1]]
        st = [box(lx0 - 0.15, lx1 + 0.15, y - 0.5, y + 0.5, z - 0.05, z + th + 0.3) for y in (ly0 + 1.3, ly1 - 1.3)]
        ring = cyl((lx0 + lx1) / 2, ly0 + 1.4, z + th - 0.05, 0.8, 0.45, 16)
    return hole, U([D(lid, g)] + st + [ring])


def hatch_ladder(x, y_wall, z_floor, z_top, width=5.0, sgn=1):
    """Pole ladder leaning on an inner wall face at y = y_wall (sgn = +1 for a back wall, the
    ladder standing in front of it; sgn = -1 for a front wall), from the floor at z_floor up to
    just below a hatch at z_top."""
    return ladder((x, y_wall - sgn * 4.5, z_floor), (x, y_wall - sgn * 1.2, z_top - 1.0), width,
                  rungs=max(3, int((z_top - z_floor) // 4.5)))


def stair_head(x0, x1, y0, y1, z, h=39.0, t=1.8, door_w=11.0, door_spring=30.0, steps=3, rise=2.4):
    """Stair head standing on a deck whose top is z, door on the front (-Y) face. Returns
    (housing, well_cut, flight): subtract well_cut from the deck, then union housing and flight."""
    if h < door_spring + door_w / 2 + t + 1.0:
        raise ValueError("stair head too low for its door")
    outer = box(x0, x1, y0, y1, z - 0.01, z + h)
    ix0, ix1, iy0, iy1 = x0 + t, x1 - t, y0 + t, y1 - t
    half = min(ix1 - ix0, iy1 - iy0) / 2
    zc = z + h - t - half
    cx, cy = (ix0 + ix1) / 2, (iy0 + iy1) / 2
    hollow = U([
        box(ix0, ix1, iy0, iy1, z - 0.02, zc),
        Manifold.batch_hull([
            box(ix0, ix1, iy0, iy1, zc - 0.01, zc),
            box(cx - 0.01, cx + 0.01, cy - 0.01, cy + 0.01, zc + half - 0.01, zc + half)]),
    ])
    u = (x0 + x1) / 2
    door = U([
        box(u - door_w / 2, u + door_w / 2, y0 - 1, y0 + t + 1, z - 0.02, z + door_spring),
        prism([(u - door_w / 2, z + door_spring - 0.01), (u + door_w / 2, z + door_spring - 0.01),
               (u, z + door_spring + door_w / 2)], y0 - 1, y0 + t + 1, A=XZ),
    ])
    cap = Manifold.batch_hull([
        box(x0, x1, y0, y1, z + h - 0.01, z + h),
        box(x0 - 0.8, x1 + 0.8, y0 - 0.8, y1 + 0.8, z + h + 0.8, z + h + 1.6)])
    housing = U([D(outer, [hollow, door]), cap])
    run = rise
    ya = iy0
    if ya + (steps + 1) * run > iy1:
        raise ValueError("stair flight does not fit the stair head")
    well_cut = box(ix0, ix1, ya + run, iy1, z - 60.0, z + 0.01)
    if steps == 0:
        flight = Manifold()
    else:
        pts = [(ya + run, z)]
        for k in range(1, steps + 1):
            pts.append((ya + k * run, z - k * rise))
            pts.append((ya + (k + 1) * run, z - k * rise))
        so = rise + 1.2                       # soffit offset below the tread line: clears the riser corners
        pts.append((ya + (steps + 1) * run, z - steps * rise - so))
        pts.append((ya + run, z - so))
        flight = prism(pts, ix0, ix1)
    return housing, well_cut, flight


def vigas(us, z, protrude=2.4, t=T, r=1.0):
    """Face-local protruding beam ends with a teardrop section (45-degree underside, prints
    without supports), centred on each u at height z."""
    beams = []
    for u in us:
        poly = [(u + r * math.cos(a), z + r * math.sin(a)) for a in np.radians(np.linspace(-45, 225, 19))]
        zb = z - r * math.sqrt(2) + 0.4          # blunt 0.8 mm flat at the teardrop tip
        poly += [(u + 0.4, zb), (u - 0.4, zb)]
        beams.append(prism(poly, -protrude, t - 0.3, A=XZ))
    return U(beams)


def spout(u, z, L=2.6, pt=None):
    """Face-local rain spout (canale) leaving the foot of a parapet at the deck top z. Returns
    (add, cut); the caller subtracts cut from the parapet to open a drain slot."""
    pt = pt if pt is not None else fdm_pick(1.8, 2.0)
    hw = fdm_pick(1.2, 1.4)
    cw = fdm_pick(0.5, 0.4)
    body = prism([(u - hw, z + 0.4), (u + hw, z + 0.4), (u + hw, z - 0.4), (u + 0.6, z - 0.4 - (hw - 0.6)),
                  (u - 0.6, z - 0.4 - (hw - 0.6)), (u - hw, z - 0.4)],
                 -L, 0.2, A=XZ)
    channel = box(u - cw, u + cw, -L - 1, pt + 1, z - 0.1, z + 1.0)
    return D(body, [channel]), channel

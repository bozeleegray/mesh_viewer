"""Fallen City and Sewers (#211), batch 4: public works. Broken Aqueduct (#219), Collapsed Bridge (#220) and Ruined City
Wall (#222). The breached city gate (#221) has to match the wall joint below. Shared helpers: ruin_kit.py.

Every module is one square (25.4 mm) deep, runs along X and butts on the next one at the grid line. The outer courses
are dressed ashlar over a rubble core; where a module is broken, `broken` takes the facings and the core back course by
course by different amounts, so the core shows behind a stepped edge.

Wall joint (city wall and bridge; WALK_Z, WALL_B, JOINT_Y): the walk is 38 mm up, the wall body runs from y = -11.2 to
11.2 with the parapet on the outer side (-Y), and each end has one half dog-bone socket (vkit_join defaults) in the walk
at y = 1. The clip is `ruin_wall_segments_clip`. The bridge deck has the same height and joint, so a bridge continues a wall walk.
Aqueduct joint: two half sockets per end in the channel kerbs at y = +-RIM_Y, with the sewer clip (ruin_kit.SEWER_CLIP).

`ruin_aqueduct`                - 3x1: two arches 30 mm wide and 38 mm high under a water channel; and one clip.
`ruin_aqueduct_broken`         - 3x1: one arch stands; the second is a springer over its own rubble, and the channel spills.
`ruin_collapsed_bridge`        - 3x1: two abutments with the broken ends of an arch, one square apart, over a stream with the
                                 fallen stones; `planks` lifts off.
`ruin_wall_segments`           - 2x1 straight run; and one clip.
`ruin_wall_segments_corner`    - 1x1 corner, joints at +X and +Y, parapet on -X and -Y.
`ruin_wall_segments_breach`    - 2x1 run breached down to a rubble saddle with a level standing spot.

A 25 mm base is as wide as a square, so it stands on the aqueduct with its rim on both kerbs, over the channel, and on a
walk or deck it stands against the parapet and overhangs the open side by up to 7 mm.

Frame: front = -Y (the outer side of a wall), z up. Units mm."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from detailkit.sdf import Cone, Ellipsoid
from village.desert_ruin import halfspace_cut
from village.hell_kit import bone, skull
from village.ruin_houses import _barrel, _campfire, _crate
from village.ruin_kit import (PH, SEWER_CLIP, STOREY, block, crack, creeper, flags, gap, hfield, mound, rubble, tuft)
from village.ruin_sacred import _field, _fracture, _largest, hull, inscription
from village.vkit import G, D, U, _ccw, box, cyl, cyl_y, prism, rod
from village.vkit_arch import voussoirs
from village.vkit_join import dogbone_clip, dogbone_socket
from village.vkit_masonry import ashlar_texture

XZ = [[1, 0, 0], [0, 0, -1], [0, 1, 0]]       # profile (x, z), extruded along -y
WALK_Z = PH + STOREY         # wall walk and bridge deck
WALL_B = 11.2                # half depth of the wall body
JOINT_Y = 1.0                # socket line of the wall walk
EDGE = 12.3                  # outer faces of parapet and walk edge (blocks stand up to 0.4 mm proud)
PT = 2.4                     # parapet thickness
FT = 3.0                     # depth of the facing courses in front of the core


# ------------------------------------------------------------------ masonry
def face(m, side, b, xc=0.0):
    """Face-local solid onto the front (side -1, outer face y = -b) or the back (side 1, y = b; mirrored in x)."""
    return m.translate((xc, -b, 0)) if side < 0 else m.rotate((0, 0, 180)).translate((xc, b, 0))


def _arch(u, w, zs, z0, y0, y1, grow=0.0):
    """Round arch opening: half width w, springing zs, from z0 up."""
    return U([box(u - w - grow, u + w + grow, y0, y1, z0, zs), cyl_y(u, zs, w + grow, y0, y1, config.seg(128))])


def mass(L, b, z0, h, n, rng, arches=(), ring=2.6, clear=(), xc=0.0, top=0.0):
    """Solid wall, length L centred on xc, faces at y = -b and b, n ashlar courses from z0 over the height h. arches: (x, w, zs)
    round arches of half width w springing at zs, with a voussoir ring on both faces and jointed reveals.
    clear: face-local (u0, u1, z0, z1, side) windows kept free of blocks. top: height left off for a paving."""
    c = h / n
    m = box(-L / 2, L / 2, -b, b, z0, z0 + h)
    adds, cuts = [], []
    for s in (-1, 1):
        t = ashlar_texture(L, z0, z0 + h, rng, parity=0, quoins=False, course=(c, c), length=fdm_pick((6.0, 9.0), (8.5, 12.0)))
        ar = [(-s * (x - xc), w, zs) for x, w, zs in arches]
        t = D(t, [_arch(u, w, zs, z0 - 1, -3, 3, ring + 0.25) for u, w, zs in ar] + [box(a, q, -3, 3, zc, zd) for a, q, zc, zd, sd in clear if sd == s])
        for u, w, zs in ar:
            jamb = _arch(u, w, zs, z0, -0.45, 0.3, ring) - box(-99, 99, -9, 9, zs, 99)
            jamb = D(jamb, [box(-99, 99, -9, -0.05, z - gap() / 2, z + gap() / 2) for z in np.arange(z0 + c, zs - 1, c)])
            t = U([t, jamb, voussoirs("round", u, z0, 2 * w, zs + w - z0, ring=ring, y0=-0.55, y1=0.3, imposts=False,
                                      n=int(round(math.pi * (w + ring / 2) / 3.6)) | 1)])
        adds.append(face(t, s, b))
    m = U([m] + adds)
    for x, w, zs in arches:
        x -= xc
        cuts.append(_arch(x, w, zs, z0 - 5, -30, 30))
        if not config.FDM:                                    # joints of the reveals and of the soffit
            g, k = gap(), int(round(math.pi * (w + ring / 2) / 3.6)) | 1
            js = [box(x - w - 9, x + w + 9, -b + 0.8, b - 0.8, z - g / 2, z + g / 2) for z in np.arange(z0 + c, zs + 0.1, c)]
            js += [box(0, w + 9, -b + 0.8, b - 0.8, -g / 2, g / 2).rotate((0, -180.0 * i / k, 0)).translate((x, 0, zs)) for i in range(1, k)]
            js += [box(x - w - 9, x + w + 9, y - g / 2, y + g / 2, z0 + i * c, z0 + (i + 1) * c) for i in range(int((zs - z0) / c)) for y in ((-4.2, 4.2) if i % 2 else (0.0,))]
            cuts.append(U(js) ^ _arch(x, w, zs, z0, -30, 30, 0.3))
    if top:                                                   # room for the paving, which has open joints
        cuts.append(box(-L, L, -b - 3, b + 3, z0 + h - top, z0 + h + 1))
    return D(m, cuts).translate((xc, 0, 0))


def broken(prof, xlim, sgn, zs, b, rng, amp=1.3):
    """Broken end of a `mass`: (cutter, core stones). Material beyond the line prof [(z, x), ...] is taken away toward xlim
    (sgn 1: x > line). zs: course heights. The two facings and the core, in strips, step back by different
    amounts in every course; loose core stones stick out between them."""
    z_, x_ = zip(*sorted(prof))
    nc = fdm_pick(4, 2)
    ys = [-b - 6, -b + FT] + list(np.linspace(-b + FT, b - FT, nc + 1)[1:]) + [b + 6]
    cuts, stones = [], []
    for za, zb in zip(zs[:-1], zs[1:]):
        x = float(np.interp((za + zb) / 2, z_, x_))
        for k, (ya, yb) in enumerate(zip(ys[:-1], ys[1:])):
            core = 0 < k < len(ys) - 2
            q = x + (rng.uniform(-amp, amp) if not core else -sgn * rng.uniform(0.2, 2.0))
            cuts.append(box(min(q, xlim), max(q, xlim), ya - 0.01, yb + 0.01, za - (0.01 if za > zs[0] else 0), zb + (30 if zb == zs[-1] else 0.01)))
            if core and zb < zs[-1] and rng.uniform() < 0.8:
                stones.append(block(q - sgn * 0.5, (ya + yb) / 2 + rng.uniform(-0.8, 0.8), (za + zb) / 2, rng.uniform(2.6, 3.8), rng, 35.0))
    return U(cuts), U(stones)


def robbed(u, k, w, side, b, z0, c, rng):
    """Missing facing stone, w wide in course k at u: (cutter, rubble core in the pocket). World frame."""
    za, zb = z0 + k * c, z0 + (k + 1) * c
    x = -side * u
    cut = box(x - w / 2, x + w / 2, min(side * (b - 1.5), side * (b + 3)), max(side * (b - 1.5), side * (b + 3)), za, zb)
    n = max(2, int(w / 2.2))
    core = U([block(x + (i + 0.5) * w / n - w / 2, side * (b - 1.7), (za + zb) / 2 + rng.uniform(-0.3, 0.3), min(2.6, c * 0.62), rng, 40.0) for i in range(n)])
    return cut, core ^ box(x - w / 2, x + w / 2, -b, b, za - 0.1, zb + 0.1)


def rob(m, spots, b, z0, c, rng):
    ps = [robbed(*s, b, z0, c, rng) for s in spots]
    return U([D(m, [p[0] for p in ps])] + [p[1] for p in ps])


def plate(x0, x1, rng, size=6.4, h=PH):
    """Paved ground strip one square deep, bevelled in front and behind and flat at the joints."""
    y = G / 2 - 0.1
    return U([prism([(-y, 0), (y, 0), (y, h - 0.9), (y - 0.7, h - 0.2), (-y + 0.7, h - 0.2), (-y, h - 0.9)], x0, x1),
              flags(x0, x1, -y + 0.8, y - 0.8, h - 1.0, h, rng, size)])


def stones(pts, rng, z=PH, s=(1.8, 3.0), tilt=15.0):
    return [block(x, y, z + 0.2, rng.uniform(*s), rng, tilt=tilt) for x, y in pts]


def ivy(path, side, b, rng, **kw):
    return face(creeper(path, rng, **kw), side, b)


def spill(cx, cy, rx, ry, h, rng, n=14, spots=(), lim=(-99, 99), z=PH, size=(1.8, 3.4)):
    y = G / 2 - 0.2
    b = (max(cx - rx, lim[0]), min(cx + rx, lim[1]), max(cy - ry, -y), min(cy + ry, y))
    return rubble(mound(cx, cy, rx, ry, h), b, rng, n=n, size=size, z=z, spots=spots)


# ------------------------------------------------------------------ city wall (#222)


def _wn():
    return fdm_pick(10, 8)


def parapet(x0, x1, rng, merlons):
    """Parapet along the front edge of a walk, with a crenel on every 12.7 mm grid line. merlons: (x, state), state =
    'whole', 'low' (half of its top course gone), 'gone' (breast only), 'out' (breast gone too) or 'left' / 'right' (whole,
    and closed on that side, where it turns the corner)."""
    zw = WALK_Z
    c, n = fdm_pick((3.6, 3), (4.5, 2))
    zb, zt = zw + c, zw + n * c
    tex = ashlar_texture(x1 - x0, zw, zt, rng, parity=0, quoins=False, drafted=False, course=(c, c), length=fdm_pick((5.0, 7.5), (8.5, 12.0)))
    xm = (x0 + x1) / 2
    par = U([box(x0, x1, -EDGE, -EDGE + PT, zw - 0.5, zt), face(tex, -1, EDGE, xm), tex.rotate((0, 0, 180)).translate((xm, -EDGE + PT, 0))])
    cuts = []
    for x, st in merlons:
        cuts += [box(x + s * 6.36 - (3.0 if s > 0 else 0), x + s * 6.36 + (0 if s > 0 else 3.0), -20, -8, zb, 80) for s in (-1, 1) if st != ("right" if s > 0 else "left")]
        if st in ("left", "right"):
            continue
        s = rng.choice((-1, 1))
        if st == "low":
            q = x + s * rng.uniform(-0.8, 0.8)
            cuts.append(box(min(q, x + s * 7), max(q, x + s * 7), -20, -8, zt - c, 80))
            cuts.append(chip((x - s * 2.9, -EDGE, zt - 0.6), (-s * 0.8, -0.7, 1.0)))
        elif st == "gone":
            cuts.append(box(x - 7, x + 7, -20, -8, zb, 80))
        elif st == "out":
            q = rng.uniform(4.4, 5.6)
            cuts += [box(x - 7, x + 7, -20, -8, zb, 80), box(x - q, x + q, -20, -8, zw + 0.02, 80)]
        else:
            cuts.append(chip((x + s * 2.6, -EDGE, zt - 0.5), (s * 0.7, -0.7, 1.0)))
    return D(par, cuts)


def wall_top(x0, x1, rng, merlons):
    """Walk and parapet of a wall run x0..x1: a corbelled string course on both sides, flags, and the parapet."""
    zw = WALK_Z
    lip = [(-WALL_B + 0.5, zw - 3.2), (-WALL_B, zw - 3.2), (-EDGE, zw - 2.1), (-EDGE, zw), (EDGE, zw), (EDGE, zw - 2.1), (WALL_B, zw - 3.2), (WALL_B - 0.5, zw - 3.2)]
    slab = prism(lip, x0, x1) - box(x0 - 1, x1 + 1, -EDGE + PT - 0.2, EDGE + 1, zw - 1.0, zw + 1)
    return U([slab, flags(x0, x1, -EDGE + PT - 0.3, EDGE, zw - 1.6, zw, rng, 6.0), parapet(x0, x1, rng, merlons)])


def chip(p, n, r=3.4):
    """Corner knocked off: the half-space above the plane through p with normal n, within r of p."""
    return halfspace_cut(p, n, 8.0) ^ box(p[0] - r, p[0] + r, p[1] - r, p[1] + r, p[2] - r, p[2] + r)


def wall_sockets(ends):
    return U([dogbone_socket(e, WALK_Z) for e in ends])


def _slit(u, z):
    """Blind cross arrow loop in a dressed frame, face-local: (frame, cutter)."""
    w = fdm_pick(1.3, 1.6)
    fr = box(u - 3.6, u + 3.6, -0.75, 0.4, z - 2.0, z + 11.6)
    return D(fr, [hull(box(u - 2.0, u + 2.0, -2, -0.74, z - 0.6, z + 10.0), box(u - w / 2, u + w / 2, -0.1, 0.0, z, z + 9.4))]), \
        U([box(u - w / 2, u + w / 2, -2, 2.6, z, z + 9.4), box(u - 2.1, u + 2.1, -2, 2.6, z + 4.2, z + 4.2 + w)])


def wall_straight(seed=222):
    rng = np.random.default_rng(seed)
    L, n = 2 * G, _wn()
    c = STOREY / n
    m = mass(L, WALL_B, PH, STOREY, n, rng, clear=[(-3.9, 3.9, 14.0, 28.6, -1), (-2.3 - 8.6, -2.3 + 8.6, 0, 27.0, 1)], top=1.4)
    fr, sl = _slit(0.0, 16.6)
    m = rob(m, [(-17.5, 6, 6.4, -1), (-13.0, 5, 5.0, -1), (12.0, 2, 7.0, -1), (18.6, 3, 5.4, -1), (17.4, 5, 6.6, 1), (11.0, 3, 5.0, 1), (-18.0, 7, 6.0, 1)], WALL_B, PH, c, rng)
    # a relieving arch at the back: a scavenger's store, 6.6 mm deep
    nu, nw, nh = -2.3, 6.6, 23.0
    ring = voussoirs("round", nu, PH, 2 * nw, nh, ring=1.9, y0=-0.55, y1=0.3, imposts=False, n=9)
    jamb = U([box(nu + s * nw - (1.9 if s < 0 else 0), nu + s * nw + (1.9 if s > 0 else 0), -0.4, 0.3, PH, PH + nh - nw) for s in (-1, 1)])
    niche = _arch(nu, nw, PH + nh - nw, PH, -3, 6.6)
    m = D(U([m, face(fr, -1, WALL_B), face(U([ring, jamb]), 1, WALL_B)]),
          [face(U([sl, crack([(-9, 37), (-7.2, 31), (-9.6, 25), (-7.4, 19), (-8.8, 14)]), crack([(20, 30), (22, 24), (19.6, 18)])]), -1, WALL_B),
           face(U([niche, crack([(nu, PH + nh + 1.8), (nu + 1.6, 30), (nu - 0.6, 35)]), crack([(-21, 20), (-19, 13), (-21.6, 7)])]), 1, WALL_B)])
    bx = -nu
    m = U([m, plate(-L / 2, L / 2, rng), wall_top(-L / 2, L / 2, rng, [(-19.05, "whole"), (-6.35, "low"), (6.35, "out"), (19.05, "whole")])])
    m = U([m, _barrel(bx - 3.4, 8.2, PH), _crate(bx + 3.0, 8.0, PH, 8, 4.4), skull(bx + 3.0, 8.0, PH + 3.7, 1.5, 180, horns=False),
           spill(13.5, -9.6, 7.5, 3.6, 4.4, rng, 9, lim=(-25, 25), size=(1.6, 2.4)), spill(-18.4, 9.6, 6.4, 3.6, 4.2, rng, 7, lim=(-25.2, 25), size=(1.6, 2.4))]
          + stones([(-0.6, 10.6), (1.2, -8.4), (24.0, -8.6)], rng, WALK_Z, (1.6, 2.2)) + [block(-1.6, -7.8, WALK_Z + 0.9, 3.0, rng)]
          + [tuft(1.6, 11.4, WALK_Z, rng, 2.2), tuft(-3.0, -11.6, PH, rng, 2.6), tuft(17.8, 11.6, PH, rng, 2.4), tuft(-20.0, -11.6, PH, rng, 2.2),
             ivy([(-23, PH), (-21.5, 9), (-23, 16), (-20.4, 23), (-21.6, 30)], -1, WALL_B, rng), ivy([(-21.5, 9), (-17.0, 14), (-15.8, 19)], -1, WALL_B, rng),
             ivy([(8.0, 38), (7.0, 32), (8.6, 26), (7.0, 21)], -1, WALL_B + 0.3, rng), ivy([(22.4, PH), (20.0, 9), (22.0, 17), (20.4, 25), (21.6, 33)], 1, WALL_B, rng)])
    m = D(m ^ box(-L / 2, L / 2, -G / 2, G / 2, 0, 99), [wall_sockets([(L / 2, JOINT_Y, 0), (-L / 2, JOINT_Y, 180)])])
    return {"wall": m, "clip": dogbone_clip(-9.0, 4.0, WALK_Z + 0.01, 25)}


def wall_corner(seed=2221):
    """Outer corner of the wall: the front run turns to the left run; joints at +X and +Y."""
    rng = np.random.default_rng(seed)
    e, n = G / 2, _wn()
    c = STOREY / n
    b = WALL_B
    L = e + b
    tex = [ashlar_texture(L, PH, WALK_Z, rng, parity=p, quoins=False, course=(c, c), length=fdm_pick((6.0, 9.0), (8.5, 12.0))) for p in (0, 1)]
    q = []
    for k in range(n):                                         # quoins: long and short by turns on the two faces
        a, d = ((7.0, 4.2) if k % 2 else (4.2, 7.0))
        g = gap() / 2
        q.append(box(-b - 0.55, -b + a, -b - 0.55, -b + d, PH + k * c + g, PH + (k + 1) * c - g))
    zone = [box(-b - 2, -b + (7.0 if k % 2 else 4.2) + gap(), -b - 2, -b + (4.2 if k % 2 else 7.0) + gap(), PH + k * c, PH + (k + 1) * c) for k in range(n)]
    xm = (e - b) / 2
    skin = D(U([tex[0].translate((xm, -b, 0)), tex[1].rotate((0, 0, -90)).translate((-b, xm, 0))]), zone)
    m = U([box(-b, e, -b, e, PH, WALK_Z), skin] + q)
    fr, sl = _slit(0.0, 14.6)
    m = D(m, [box(-b - 3, -b + 0.01, -0.5, 7.5, 12.4, 26.4)])
    m = D(U([m, fr.rotate((0, 0, -90)).translate((-b, 3.5, 0))]), [sl.rotate((0, 0, -90)).translate((-b, 3.5, 0))])
    m = rob(m, [(3.4, 6, 5.6, -1), (7.6, 5, 4.6, -1), (-1.0, 2, 5.0, -1)], b, PH, c, rng)
    m = D(m, [crack([(9, 36), (7.4, 31), (9.6, 27)]).translate((0, -b, 0)), crack([(2, 14.5), (0.6, 9), (2.6, 4)]).translate((0, -b, 0))])
    m = D(m, [box(-99, 99, -99, 99, WALK_Z - 1.4, 99)])
    lip = hull(box(-b, e, -b, e, WALK_Z - 3.2, WALK_Z - 3.1), box(-EDGE, e, -EDGE, e, WALK_Z - 2.1, WALK_Z))
    lip = D(lip, [box(-EDGE + PT - 0.2, 99, -EDGE + PT - 0.2, 99, WALK_Z - 1.0, 99)])
    q = -EDGE + PT - 0.3
    m = U([m, lip, flags(q, e, q, e, WALK_Z - 1.6, WALK_Z, rng, 6.0), parapet(-EDGE, e, rng, [(6.35, "low"), (-6.35, "left")]),
           parapet(-e, EDGE, rng, [(-6.35, "gone"), (6.35, "right")]).rotate((0, 0, -90))])
    m = D(m, [chip((-EDGE, -EDGE, WALK_Z + fdm_pick(3 * 3.6, 9.0) - 1.6), (-0.8, -0.6, 1.0), 4.0)])
    m = U([m, _corner_plate(rng), spill(7.0, -9.6, 5.4, 3.6, 4.0, rng, 6, lim=(-12.6, 12.6), size=(1.6, 2.4)),
           block(-8.3, -8.3, WALK_Z + 0.5, 2.2, rng)]
          + [tuft(-11.6, 10.4, PH, rng, 2.4), tuft(-4.4, -11.6, PH, rng, 2.4),
             ivy([(-7.4, PH), (-5.4, 9), (-7.2, 16), (-5.2, 23), (-6.6, 29)], -1, b + 0.2, rng),
             creeper([(9.4, PH), (8.4, 8), (10.2, 15), (9.0, 22), (10.2, 30)], rng).rotate((0, 0, -90)).translate((-b, 0, 0))])
    m = D(m ^ box(-e, e, -e, e, 0, 99), [wall_sockets([(e, JOINT_Y, 0), (JOINT_Y, e, 90)])])
    return {"wall": m}


def _tri(p):
    return CrossSection([_ccw(p)])


def _corner_plate(rng):
    e = G / 2
    b = e - 0.1
    sl = hull(box(-b, e, -b, e, 0, PH - 0.9), box(-b + 0.7, e, -b + 0.7, e, PH - 0.3, PH - 0.2))
    return U([sl, flags(-b + 0.8, e, -b + 0.8, e, PH - 1.0, PH, rng, 6.0)])


def wall_breach(seed=2222):
    rng = np.random.default_rng(seed)
    L, n = 2 * G, _wn()
    c = STOREY / n
    m = mass(L, WALL_B, PH, STOREY, n, rng, top=1.4)
    m = rob(m, [(-20.0, 5, 6.0, -1), (22.2, 4, 4.8, -1), (20.0, 7, 5.6, -1), (-20.6, 4, 5.4, 1), (20.0, 6, 5.6, 1)], WALL_B, PH, c, rng)
    m = U([m, wall_top(-L / 2, L / 2, rng, [(-19.05, "low"), (-6.35, "gone"), (6.35, "gone"), (19.05, "whole")])])
    zs = [PH + k * c for k in range(n)] + [WALK_Z - 1.7, WALK_Z + 20]
    cl, sl = broken([(PH, -12.4), (8, -14.4), (24, -14.6), (38, -15.4)], 0.2, 1, zs, WALL_B, rng)
    cr, sr = broken([(PH, 12.4), (8, 14.4), (26, 14.4), (38, 15.2)], -0.2, -1, zs, WALL_B, rng)
    m = _solid(D(m, [cl, cr]))
    y = G / 2 - 0.15
    heap = rubble(lambda x, yy: 9.0 * (1 - (yy / 13.0) ** 2) * (0.62 + 0.38 * (abs(x) / 14) ** 2) - (max(0.0, abs(x) - 11.0) * 0.8 if abs(yy) > WALL_B - 0.8 else 0.0), (-16.4, 16.4, -y, y), rng, n=fdm_pick(46, 30), size=(2.0, 4.0),
                  spots=((0.0, 0.0, 10.2, 4.4),))
    big = [block(-10.4, -9.0, PH + 2.6, 4.4, rng, 18), block(10.6, -8.8, PH + 2.8, 4.6, rng, 18), block(10.0, 9.2, PH + 2.6, 4.2, rng, 18)]
    m = U([m, plate(-L / 2, L / 2, rng), D(U([sl, sr, heap] + big), [cyl(0, 0, PH + 4.42, 12.8, 9.0, config.seg(96))])]      # room for a 25 mm base
          + [tuft(-21.0, -11.6, PH, rng, 2.4), tuft(21.0, 11.6, PH, rng, 2.4), tuft(-19.4, 9.8, WALK_Z, rng, 2.2), tuft(-11.4, 10.6, PH + 1.4, rng, 2.8), tuft(5.0, -11.9, PH + 0.6, rng, 2.2),
             ivy([(-22.4, PH), (-20.6, 10), (-22.6, 18), (-20.0, 27), (-21.4, 33)], -1, WALL_B, rng), ivy([(17.0, PH + 3), (18.4, 13), (16.6, 21), (18.2, 28)], -1, WALL_B, rng),
             ivy([(-18.0, PH), (-19.6, 11), (-17.6, 19), (-19.0, 28)], 1, WALL_B, rng), ivy([(22.0, PH), (20.4, 10), (22.2, 19), (20.4, 26)], 1, WALL_B, rng)])
    m = D(m ^ box(-L / 2, L / 2, -G / 2, G / 2, 0, 99), [wall_sockets([(L / 2, JOINT_Y, 0), (-L / 2, JOINT_Y, 180)])])
    return {"wall": m}


# ------------------------------------------------------------------ aqueduct (#219)
AL = 3 * G
AB = 10.4                    # half depth of piers and arches
AX, AW = 19.05, 15.0         # arch centres and half width: piers 8.1 mm, half piers at the joints
AZS = PH + 23.0              # springing: the crown is 38 mm above the paving
AH = 41.4                    # height of the ashlar body
AZC = PH + AH                # foot of the corbelled string course
ABED = AZC + 3.2             # channel bed
RIM = ABED + 5.4             # top of the channel kerbs
CHW = 6.3                    # half width of the channel (that of the sewer tiles)
RIM_Y = 9.4                  # socket lines in the kerbs
AE = 12.2                    # outer faces of the channel


def _an():
    return fdm_pick(12, 9)


def _buttress(x0, x1, rng):
    """Battered buttress on both faces of a pier: courses that step back upward, and an impost block."""
    n = fdm_pick(6, 5)
    z1 = AZS - 1.8
    c, g = (z1 - PH) / n, gap() / 2
    out = []
    for k in range(n):
        y = AE + 0.3 - 0.95 * k / (n - 1)
        out += [box(x0, x1, min(s * (AB - 0.4), s * (y - 0.35)), max(s * (AB - 0.4), s * (y - 0.35)), PH + k * c - 0.01, PH + (k + 1) * c) for s in (-1, 1)]
        xs = [x0, (x0 + x1) / 2 + rng.uniform(-0.8, 0.8), x1] if x1 - x0 > 6 and k % 2 else [x0, x1]
        out += [box(a + (g if a > x0 else 0), b - (g if b < x1 else 0), min(s * (AB - 0.4), s * y), max(s * (AB - 0.4), s * y), PH + k * c + g, PH + (k + 1) * c - g)
                for a, b in zip(xs[:-1], xs[1:]) for s in (-1, 1)]
    y = AE + 0.3
    imp = hull(box(x0, x1, -y + 0.9, y - 0.9, z1 - 0.01, z1 + 0.1), box(x0, x1, -y, y, z1 + 0.9, z1 + 1.8), box(x0, x1, -AB, AB, z1 + 1.8, z1 + 3.4))
    return U(out + [imp])


def _channel(rng, x0=-AL / 2, x1=AL / 2, slabs=()):
    """Water channel on the arches: string course, coursed kerbs, plastered bed with water, and cover slabs let in
    flush with the kerbs at the places in slabs."""
    g = gap()
    L, xm = x1 - x0, (x0 + x1) / 2
    prof = [(-AB, AZC - 0.01), (AB, AZC - 0.01), (AE, AZC + 1.8), (AE, RIM), (-AE, RIM), (-AE, AZC + 1.8)]
    m = prism(prof, x0, x1)
    for s in (-1, 1):
        c = (RIM - AZC - 2.4) / 2
        t = ashlar_texture(L, AZC + 2.4, RIM, rng, parity=1, quoins=False, drafted=False, course=(c, c), length=fdm_pick((7.0, 10.0), (9.0, 13.0)))
        m = U([m, face(t, s, AE, xm)])
    cuts = [box(x0 - 1, x1 + 1, -CHW, CHW, ABED, RIM + 1)]
    x = x0 + rng.uniform(4.0, 7.0)
    while x < x1 - 3.0:
        cuts.append(box(x - g / 2, x + g / 2, -20, 20, RIM - 0.4, RIM + 1))
        x += rng.uniform(6.0, 9.0)
    m = D(m, cuts)
    st = 1.2 if config.QUALITY == "draft" else 0.5
    xs, ys = np.linspace(x0, x1, int(L / st) + 1), np.linspace(-CHW - 0.4, CHW + 0.4, int(13.4 / st) + 1)
    X, Y = np.meshgrid(xs, ys, indexing="ij")
    env = np.clip((L / 2 - np.abs(X - xm)) / 2.0, 0, 1)
    Z = ABED + 1.7 + env * fdm_pick(0.2, 0.28) * np.sin(Y * 1.7 + np.sin(X * 0.8)) * np.cos(X * 1.1 + 0.6 * np.sin(Y * 0.7))
    m = U([m, hfield(xs, ys, Z, ABED - 0.5)])
    th = fdm_pick(1.8, 2.0)
    for x, w in slabs:
        m = D(m, [box(x - w / 2 - g, x + w / 2 + g, -CHW - 2.2 - g, CHW + 2.2 + g, RIM - 0.5, RIM + 1)])
        m = U([m, box(x - w / 2, x + w / 2, -CHW - 2.2, CHW + 2.2, RIM - th, RIM)])
    return m


def _aq_sockets(ends):
    out = []
    for x, ang in ends:
        out += [dogbone_socket((x, s * RIM_Y, ang), RIM, **SEWER_CLIP) for s in (-1, 1)]
    return U(out)


def _flow(pts):
    """Water or lime running along pts [(x, y, z, half width, half depth), ...]: hulls of flattened balls."""
    b = [Manifold.sphere(1.0, 20).scale((w, d, max(w, d) * 0.8)).translate((x, y, z)) for x, y, z, w, d in pts]
    return U([hull(p, q) for p, q in zip(b[:-1], b[1:])])


def _stains(side, u, z0, ln, rng, b=AB):
    """Lime crust where the channel leaks: a run of thin drips down a face, thickest under the string course."""
    out = []
    for o, f in ((-2.9, 0.4), (-1.7, 0.8), (-0.4, 0.55), (0.8, 1.0), (2.1, 0.5)):
        x, y, z1 = -side * (u + o), side * (b + 0.1), z0 - ln * f * rng.uniform(0.9, 1.1)
        out.append(_flow([(x, y, z0, 1.05, 0.75), (x + rng.uniform(-0.3, 0.3), y, (2 * z0 + z1) / 3, 0.8, 0.65), (x, y, z1, fdm_pick(0.45, 0.6), 0.55)]))
    return U(out)


def aqueduct(seed=219):
    rng = np.random.default_rng(seed)
    n = _an()
    c = AH / n
    e = AL / 2
    m = mass(AL, AB, PH, AH, n, rng, arches=[(-AX, AW, AZS), (AX, AW, AZS)])
    m = rob(m, [(-2.0, 9, 5.0, -1), (3.0, 8, 4.0, -1), (-35.0, 8, 4.6, -1), (-35.2, 8, 4.4, 1), (34.6, 9, 5.0, 1)] if not config.FDM else [(0.0, 7, 5.0, -1), (0.0, 6, 5.0, 1)], AB, PH, c, rng)
    m = D(m, [face(crack([(-22, 43), (-19.6, 41.5), (-20.6, 38)]), -1, AB), face(crack([(27, 43), (29.5, 38.5), (28.2, 34.6), (31.5, 30)]), -1, AB), face(crack([(-29, 43), (-31.4, 38), (-30, 33.5)]), 1, AB)])
    m = U([m, plate(-e, e, rng), _buttress(-4.05, 4.05, rng), _buttress(-e, -e + 4.05, rng), _buttress(e - 4.05, e, rng),
           _channel(rng, slabs=((-15.6, 6.4), (-8.6, 6.6), (-1.4, 6.8), (19.0, 6.6)))])
    m = D(m, [crack([(-1.4, -8.0), (-0.2, -3.0), (-2.4, 1.5), (-0.6, 8.0)]).rotate((-90, 0, 0)).scale((1, -1, 1)).translate((0, 0, RIM))])
    # a cover slab has dropped into the channel
    drop = box(-3.2, 3.2, -5.4, 5.4, -0.9, 0.9).rotate((10, 14, 8)).translate((9.4, 0.2, ABED + 2.2))
    y = G / 2
    m = U([m, drop, _stains(-1, 6.0, AZC + 0.4, 9.0, rng), _stains(1, -29.0, AZC + 0.4, 6.5, rng),
           _campfire(28.4, 7.6, PH, rng), bone((22.6, 9.6, PH + 0.6), (25.0, 6.6, PH + 0.6), 0.6), _bedroll(11.6, 8.6, PH),
           spill(-32.6, -10.0, 4.4, 3.8, 3.4, rng, 9, lim=(-e, e), size=(1.6, 2.4)), spill(7.6, -8.4, 5.0, 4.4, 3.0, rng, 7)]
          + stones([(-32.4, 10.8), (-6.0, -10.6), (14.4, -10.0), (30.8, -10.6)], rng)
          + [tuft(-30.6, 11.4, PH, rng, 2.6), tuft(-6.4, 11.0, PH, rng, 2.6), tuft(33.0, -11.4, PH, rng, 2.6), tuft(-30.0, 3.8, ABED + 1.7, rng, 3.2), tuft(29.0, -4.2, ABED + 1.7, rng, 3.2),
             tuft(2.4, 11.8, AZS + 1.0, rng, 2.4), tuft(-36.6, -11.6, AZS + 0.6, rng, 2.2),
             ivy([(-36.4, 28), (-35.0, 33), (-36.6, 38.5), (-34.6, 42)], -1, AB, rng), ivy([(-2.6, PH), (-0.8, 8), (-2.6, 14), (-0.6, 20)], -1, AE, rng),
             ivy([(1.8, 27), (0.0, 32), (2.0, 38), (0.6, 42)], 1, AB, rng), ivy([(37.0, PH), (36.2, 9), (37.2, 16), (36.4, 21)], 1, AE - 0.1, rng)])
    m = D(m ^ box(-e, e, -y, y, 0, 99), [_aq_sockets([(e, 0), (-e, 180)])])
    return {"aqueduct": m, "clip": dogbone_clip(-8.0, 4.0, RIM + 0.01, 12, **SEWER_CLIP)}


def _bedroll(x, y, z):
    s = config.seg(32)
    r = 1.5
    roll = U([cyl_y(0, r - 0.2, r, -3.2, 3.2, s)] + [cyl_y(0, r - 0.2, r + 0.25, q - 0.5, q + 0.5, s) for q in (-1.8, 1.8)])
    if not config.FDM:
        roll = D(roll, [cyl_y(0, r - 0.2, 0.95, q, q + 3, s) - cyl_y(0, r - 0.2, 0.6, q - 1, q + 4, s) for q in (-5.8, 2.8)])
    return roll.rotate((0, 0, 78)).translate((x, y, z))


def aqueduct_broken(seed=2191):
    rng = np.random.default_rng(seed)
    n = _an()
    c = AH / n
    e, y = AL / 2, G / 2
    m = mass(AL, AB, PH, AH, n, rng, arches=[(-AX, AW, AZS), (AX, AW, AZS)])
    m = rob(m, [(-1.0, 9, 5.0, -1), (-34.8, 9, 5.0, -1), (1.0, 8, 5.0, 1), (35.0, 8, 4.4, 1)] if not config.FDM else [(0.0, 7, 5.0, -1), (0.0, 6, 5.0, 1)], AB, PH, c, rng)
    m = D(m, [face(crack([(-13, 43), (-14.6, 39.4), (-12.4, 36)]), -1, AB), face(crack([(-28, 43), (-30.4, 38), (-29.4, 34)]), -1, AB), face(crack([(8, 43), (10.4, 38), (9, 34)]), 1, AB)])
    m = U([m, _buttress(-4.05, 4.05, rng), _buttress(-e, -e + 4.05, rng), _buttress(e - 4.05, e, rng), _channel(rng, slabs=((-27.0, 6.6), (-20.0, 6.4)))])
    # the second arch: a springer of about 50 degrees stands, stepped back above it; the far half pier is a stump
    a = math.radians(50)
    w = 40.0
    wedge = Manifold.extrude(_tri([(0, 0), (w * math.cos(math.pi - a), w * math.sin(math.pi - a)), (0, 60), (60, 60), (60, 0)]), 80).rotate((90, 0, 0)).translate((AX, 40, AZS))
    ringout = AW + 2.6
    zq = AZS + ringout * math.sin(a)
    low = wedge ^ box(0, 99, -40, 40, AZS - 0.01, zq)
    zs = [zq] + [z for z in np.arange(PH, AZC + 0.1, c) if z > zq + 1.0] + [AZC + 2.4, RIM - 2.4, RIM + 5]
    cut, core = broken([(zq, AX - ringout * math.cos(a) + 0.6), (AZC, 7.6), (ABED, 6.6), (RIM, 3.6)], e + 1, 1, zs, AB + 0.8, rng, amp=1.0)
    # stump
    zt = [PH + 3 * c, PH + 4 * c, PH + 5 * c]
    st = [box(e - 9, e + 1, ya, yb, zt[k], 99) for k, (ya, yb) in enumerate(((-20, -4.6), (3.6, 20), (-4.61, 3.61)))]
    m = D(m, [low, box(AX + 2, e + 1, -40, 40, AZS - 2, 99), cut] + st)
    m = _solid(m)
    heap = rubble(lambda x, yy: 8.6 * (1 - ((x - 26.5) / 12.5) ** 2 - (yy / 15.5) ** 2) , (12.6, e - 0.1, -y + 0.2, y - 0.2), rng, n=fdm_pick(40, 26), size=(2.0, 4.0), spots=((21.2, 0.2, 5.6, 4.6),))
    # a length of the channel lies on the rubble: bed and both kerbs
    piece = U([box(-4.6, 4.6, -11.2, 11.2, 0, 3.0)] + [box(-4.6, 4.6, min(k * CHW, k * 11.2), max(k * CHW, k * 11.2), 2.9, 8.2) for k in (-1, 1)])
    g = gap() / 2
    piece = D(piece, [box(-9, 9, k * 11.2 - 0.35, k * 11.2 + 0.35, 4.9 - g, 4.9 + g) for k in (-1, 1)] + [box(-1.4 - g, -1.4 + g, -20, 20, 7.8, 9)]
              + _fracture((4.4, -9, 5), (1, -0.3, 0.3), rng, k=2, spread=0.25) + _fracture((-4.4, 8, 5), (-1, 0.2, 0.3), rng, k=2, spread=0.25))
    piece = piece.rotate((3, -24, 7)).translate((29.6, 0.2, PH + 4.4))
    vous = [_voussoir(rng).rotate((78, 0, 25)).translate((15.8, -8.6, PH + 1.4)), _voussoir(rng).rotate((95, 10, -40)).translate((33.6, -9.0, PH + 2.4)), _voussoir(rng).rotate((84, 0, 70)).translate((16.8, 9.2, PH + 1.6))]
    # the channel spills over the break: a ragged sheet of strands that thins out and parts on the way down
    d = fdm_pick(0.8, 0.95)
    xs, strands = 9.4, []
    for yy, w, drop, dx in ((-2.6, 1.0, 0.45, 0.0), (-1.5, 1.2, 1.0, 0.5), (-0.2, 1.2, 1.0, 0.1), (1.1, 1.1, 1.0, 0.6), (2.3, 1.0, 0.62, 0.2), (3.3, 0.9, 0.3, 0.4)):
        zl = AZS + 13.0 - drop * (AZS + 13.0 - PH - 0.4)
        zm = (AZS + 11.0 + zl) / 2
        strands.append(_flow([(2.4, yy * 1.5, ABED + 1.3, 1.6, 1.0), (6.6, yy * 1.35, ABED + 0.9, w * 1.2, 1.0), (xs - 0.6 + dx * 0.5, yy * 1.2, ABED - 4.0, d, w),
                              (xs + 0.5 + dx, yy, AZS + 11.0, d, w * 0.95), (xs + 1.1 + dx, yy * 0.85, zm, d, w * 0.9), (xs + 1.5 + dx, yy * 0.75, zl, d, w * (1.2 if drop == 1.0 else 0.75))]))
    foam = [Manifold.sphere(1.0, 14).scale((q, q, 0.7 * q)).translate((xs + 1.8 + 2.3 * math.cos(t), 2.4 * math.sin(t), PH + 0.7)) for t, q in ((0.2, 1.0), (1.2, 1.2), (2.4, 0.9), (3.3, 1.2), (4.3, 1.0), (5.4, 1.1))]
    water = U(strands + foam)
    pool = _pool(xs + 1.6, 0.2, 5.6, 6.4)
    m = U([m, plate(-e, e, rng), core, heap, piece, water, pool] + vous
          + [spill(-32.6, 10.0, 4.4, 3.8, 3.2, rng, 8, lim=(-e, e), size=(1.6, 2.4)), tuft(-31.4, -11.2, PH, rng, 2.6), tuft(-6.4, 11.2, PH, rng, 2.6), tuft(-6.2, -11.4, PH, rng, 2.4), tuft(12.6, 11.4, PH, rng, 3.0), tuft(9.0, -11.2, PH, rng, 3.0),
             tuft(-33.0, 4.0, ABED + 1.7, rng, 3.2), tuft(-9.4, -4.2, ABED + 1.7, rng, 3.2), tuft(36.4, -8.4, zt[0], rng, 2.2),
             ivy([(-36.4, PH), (-35.2, 9), (-36.6, 15), (-35.4, 21)], -1, AE - 0.1, rng), ivy([(2.4, 27), (0.4, 32), (2.4, 38), (0.6, 42)], -1, AB, rng),
             ivy([(-2.4, PH), (-0.6, 8), (-2.4, 14), (-0.8, 20)], 1, AE - 0.1, rng), ivy([(35.0, 28), (36.6, 33), (34.8, 39)], 1, AB, rng), _stains(1, 5.4, AZC + 0.4, 9.0, rng)]
          + stones([(-33.0, -9.4), (-7.6, -10.4), (-7.0, 9.4)], rng))
    m = D(m ^ box(-e, e, -y, y, 0, 99), [_aq_sockets([(-e, 180)])])
    return {"aqueduct": m}


def _solid(m):
    """Drop crumbs that a break leaves in the air: keep the bodies over 50 mm3."""
    return U([p for p in m.decompose() if p.volume() > 50.0])


def _voussoir(rng, s=1.0):
    """Fallen arch stone: a wedge, 7 mm deep, tooled on its face."""
    p = [(-1.6, 0), (1.6, 0), (2.2, 5.0), (-2.2, 5.0)]
    m = prism([(x * s, z * s) for x, z in p], -3.5, 3.5, A=XZ)
    return D(m, _fracture((1.8, -3.2, 4.6), (1, -1, 1), rng, k=1))


def _pool(cx, cy, rx, ry):
    """Puddle with rings on the paving."""
    st = 1.2 if config.QUALITY == "draft" else 0.45
    xs, ys = np.linspace(cx - rx, cx + rx, int(2 * rx / st) + 1), np.linspace(cy - ry, cy + ry, int(2 * ry / st) + 1)
    X, Y = np.meshgrid(xs, ys, indexing="ij")
    r = np.hypot(X - cx, Y - cy)
    Z = PH + 0.55 + 0.3 * np.cos(r * 1.9) * np.exp(-r / 6.0)
    an = np.linspace(0, 2 * math.pi, 64, endpoint=False)
    out = Manifold.extrude(_tri([(cx + rx * math.cos(a) * (0.93 + 0.06 * math.sin(3 * a)), cy + ry * math.sin(a) * (0.93 + 0.06 * math.cos(2 * a))) for a in an]), 9)
    return hfield(xs, ys, Z, PH - 0.8) ^ out


# ------------------------------------------------------------------ collapsed bridge (#220)
BR = 19.0                    # arch radius
BZS = WALK_Z - 3.2 - 2.6 - BR - 0.2      # springing
BW = 3.0                     # water level


def _stream(rng):
    """Ground strip: paving-high banks under the abutments and a stream bed between them, with water and its ripples round the stones."""
    e, y = 1.5 * G, G / 2 - 0.1
    st = 1.2 if config.QUALITY == "draft" else 0.5
    xs, ys = np.linspace(-e, e, int(2 * e / st) + 1), np.linspace(-y, y, int(2 * y / st) + 1)
    X, Y = np.meshgrid(xs, ys, indexing="ij")
    edge = 13.6 + 1.2 * np.sin(Y * 0.42 + 0.6) + 0.5 * np.sin(Y * 1.3)
    bank = np.clip((np.abs(X) - edge) / 2.6, 0, 1)
    bank = bank * bank * (3 - 2 * bank)
    f = fdm_pick(0.2, 0.28)
    wav = f * np.sin(X * 1.5 + 0.9 * np.sin(Y * 0.55)) * np.cos(Y * 0.9 + 0.5 * np.sin(X * 0.6))
    for sx, sy in ((-5.6, -5.4), (6.0, 3.6)):
        r = np.hypot(X - sx, Y - sy)
        wav = wav + 0.25 * np.cos(r * 1.8) * np.exp(-r / 5.0)
    Z = BW + wav * (1 - bank) + bank * (1.7 + 0.25 * np.sin(X * 1.7) * np.sin(Y * 1.4))
    return hfield(xs, ys, Z, 0.0)


def _lion(rng):
    """Sitting stone lion on z = 0 looking along -X, 13 mm high, one forepaw on a boss; the crown of the mane is chipped."""
    E = lambda c, r: ("add", Ellipsoid(c, r), 0.7)
    ops = [E((2.6, 0, 2.6), (3.2, 2.5, 2.6)), ("add", Cone((2.4, 0, 3.2), (-0.8, 0, 7.4), 2.4, 2.1), 0.9), E((-1.0, 0, 6.6), (1.9, 2.1, 2.5)),
           E((-1.6, 0, 9.6), (2.3, 2.6, 2.7)), ("add", Ellipsoid((-2.9, 0, 10.3), (1.9, 1.6, 1.6)), 0.4), ("add", Ellipsoid((-4.5, 0, 9.7), (1.2, 1.05, 0.95)), 0.35),
           ("add", Ellipsoid((-4.3, 0, 8.8), (0.95, 0.85, 0.6)), 0.2)]
    for s in (-1, 1):
        ops += [("add", Ellipsoid((2.3, s * 1.7, 2.2), (2.6, 1.3, 2.2)), 0.4), ("add", Ellipsoid((-0.6, s * 2.0, 0.6), (1.7, 0.95, 0.75)), 0.3),
                ("add", Ellipsoid((-1.9, s * 1.6, 12.0), (0.75, 0.8, 0.95)), 0.25)]
    ops += [("add", Cone((-1.4, -1.2, 6.2), (-2.6, -1.3, 0.9), 1.05, 0.9), 0.4), ("add", Ellipsoid((-3.3, -1.3, 0.55), (1.35, 1.0, 0.7)), 0.3),
            ("add", Cone((-1.4, 1.2, 6.2), (-3.0, 1.2, 3.6), 1.05, 0.9), 0.4), ("add", Ellipsoid((-3.6, 1.2, 3.3), (1.2, 0.95, 0.7)), 0.3), ("add", Ellipsoid((-3.5, 1.2, 1.4), (1.6, 1.4, 1.5)), 0.2)]
    w = fdm_pick(0.5, 0.75)
    for k in range(9):                                         # locks of the mane, falling back from the face
        a = math.radians(-120 + 30 * k)
        cy, cz = 2.2 * math.sin(a), 10.0 + 2.2 * math.cos(a)
        ops.append(("add", Cone((-2.6, cy * 0.85, 10.0 + (cz - 10.0) * 0.85), (0.4, cy * 1.12, 9.6 + (cz - 10.0) * 1.05 - 1.0), w, w * 1.2), 0.2))
    ops += [("add", Cone((5.2, 0.4, 0.9), (4.6, 2.3, 0.8), 0.75), 0.3), ("add", Cone((4.6, 2.3, 0.8), (2.4, 2.9, 0.9), 0.75, 0.9), 0.3)]
    for s in (-1, 1):
        ops.append(("sub", Ellipsoid((-4.35, s * 0.85, 10.75), (0.5, 0.4, 0.38)), 0.1))
    m = _largest(_field(ops, 0.2).to_manifold())
    return D(m, _fracture((-0.6, 1.9, 12.0), (0.3, 1.0, 0.9), rng, k=2, spread=0.3)) ^ box(-9, 9, -9, 9, 0.0, 40)


def _pedestal(x0, x1, y0, y1, z, h, rng, text=True):
    """Parapet pier with a base step and a cap; a line of worn marks on the side toward -Y."""
    q = 0.6
    m = U([box(x0, x1, y0, y1, z - 0.4, z + 1.1), box(x0 + q, x1 - q, y0 + q, y1 - q, z, z + h), hull(box(x0 + q, x1 - q, y0 + q, y1 - q, z + h - 1.5, z + h - 1.4), box(x0, x1, y0, y1, z + h - 0.8, z + h))])
    if text and not config.FDM:
        m = D(m, [inscription(x0 + 1.4, x1 - 1.4, z + 1.7, 1, rng, h=2.2, y=y0 + q)])
    return m


def _low_wall(x0, x1, y0, y1, z, tops, rng):
    """Remains of a parapet: blocks (a, b, height) between x0 and x1."""
    g = gap() / 2
    out = [box(x0, x1, y0 + 0.2, y1 - 0.2, z - 0.4, z + 0.8)]
    for a, b, h in tops:
        c = fdm_pick(2.7, 3.2)
        for k in range(max(1, int(round(h / c)))):
            out.append(box(a + g, b - g, y0, y1, z + k * c - 0.02, z + (k + 1) * c - g))
        out.append(box(a, b, y0 + 0.25, y1 - 0.25, z - 0.1, z + h - 0.5))
    return U(out)


def bridge(seed=220):
    rng = np.random.default_rng(seed)
    n = _wn()
    c = STOREY / n
    e, y = 1.5 * G, G / 2
    zw = WALK_Z
    m = mass(2 * e, WALL_B, PH, STOREY, n, rng, arches=[(0.0, BR, BZS)], top=1.1)
    m = rob(m, [(-31.0, 4, 6.0, -1), (-27.0, 3, 5.0, -1), (30.0, 6, 6.4, -1), (32.6, 2, 5.4, -1), (-30.0, 6, 6.0, 1), (29.0, 3, 6.0, 1), (33.0, 4, 5.0, 1)], WALL_B, PH, c, rng)
    m = D(m, [face(U([crack([(-34, 36), (-32.4, 31), (-34.6, 26), (-33, 21)]), crack([(24, 24), (26.4, 18), (24.6, 12), (26, 7)])]), -1, WALL_B), face(crack([(23, 26), (25.4, 20), (23.6, 13)]), 1, WALL_B)])
    prof = [(-WALL_B + 0.5, zw - 3.2), (-WALL_B, zw - 3.2), (-EDGE, zw - 2.1), (-EDGE, zw - 1.0), (EDGE, zw - 1.0), (EDGE, zw - 2.1), (WALL_B, zw - 3.2), (WALL_B - 0.5, zw - 3.2)]
    m = U([m, prism(prof, -e, e), flags(-e, e, -EDGE, EDGE, zw - 1.2, zw, rng, 6.0, sunk=0.0)])
    # broken ends: the ring breaks on a joint, about 42 degrees up on the left and 47 on the right
    adds = []
    for s, a, xt in ((-1, 45.0, 12.9), (1, 48.0, 12.5)):
        t = math.radians(a)
        ro = BR + 2.6
        zq = BZS + ro * math.sin(t)
        w = 60.0
        p = [(0, 0), (s * w * math.cos(t), w * math.sin(t)), (0, 60)]
        wedge = Manifold.extrude(_tri(p if s > 0 else p[::-1]), 80).rotate((90, 0, 0)).translate((0, 40, BZS))
        zs = [zq] + [z for z in np.arange(PH, zw - 3.3, c) if z > zq + 1.0] + [zw - 1.4, zw + 9]
        cut, core = broken([(zq, s * (ro * math.cos(t) - 0.2)), ((zq + zw) / 2, s * (xt + 1.0)), (zw - 1.4, s * (xt + 0.4)), (zw + 5, s * xt)], 0.0, -s, zs, WALL_B, rng, amp=0.8)
        m = D(m, [wedge ^ box(-60, 60, -40, 40, 0, zq), cut])
        adds.append(core)
    m = _solid(m)
    # deck: parapet remains and the lion at the back; an empty pedestal in front of the left end
    ped = 4.6
    adds += [_pedestal(14.6, 25.6, 6.0, EDGE + 0.2, zw, ped, rng), _lion(rng).translate((20.6, 9.2, zw + ped - 0.05)),
             _low_wall(25.6, e, EDGE - PT + 0.2, EDGE + 0.2, zw, ((25.6, 30.4, 5.4), (30.4, 34.0, 2.7), (34.0, e, 5.4)), rng),
             D(_pedestal(-25.4, -15.0, -EDGE - 0.2, -6.4, zw, 3.4, rng, text=False), _fracture((-16.0, -9, zw + 3.0), (0.6, 0.2, 1), rng, spread=0.35)),
             _low_wall(-e, -25.4, -EDGE - 0.2, -EDGE + PT - 0.2, zw, ((-e, -33.0, 5.4), (-33.0, -29.4, 2.7), (-29.4, -25.4, 2.7)), rng)]
    # two broken paws are left on the empty pedestal
    for k in (-1, 1):
        q = Manifold.sphere(1.0, 24)
        paw = U([q.scale((1.7, 1.0, 0.95)).translate((0, 0, 0.3)), D(q.scale((1.0, 0.95, 2.2)).translate((-0.8, 0, 0.8)), _fracture((-0.8, 0, 1.9 + 0.3 * k), (0.3, 0.2, 1), rng, k=2))])
        adds.append(paw.translate((-22.8, -9.5 + k * 1.35, zw + 3.4)))
    # stream: fallen voussoirs, blocks with level tops, the head of the other lion
    fallen = [_voussoir(rng, 1.25).rotate((86, 4, 20)).translate((-5.6, -5.4, BW + 0.9)), _voussoir(rng, 1.25).rotate((82, -6, -65)).translate((6.0, 3.6, BW + 0.7)), _voussoir(rng, 1.2).rotate((15, 28, 40)).translate((1.4, 9.0, BW - 1.6)),
              _voussoir(rng, 1.2).rotate((-20, -35, 10)).translate((10.4, -7.2, BW - 1.2)), _voussoir(rng, 1.1).rotate((70, 20, 100)).translate((-10.6, 4.4, BW + 0.6))]
    head = _lion(rng) ^ box(-9, 0.6, -9, 9, 7.6, 40)
    head = head.translate((1.6, 0, -10.0)).scale((1.15, 1.15, 1.15)).rotate((0, -24, 62)).translate((0.8, -8.4, BW + 1.9))
    adds += fallen + [head, block(-1.2, 1.6, BW + 0.3, 4.6, rng, 12), block(-7.4, 9.6, BW + 0.2, 3.8, rng, 25), block(4.4, -2.4, BW + 0.1, 3.2, rng, 25), block(12.4, 10.0, BW + 0.8, 3.6, rng, 25),
                      spill(-17.2, 0.0, 4.6, 12.0, 3.6, rng, 12, z=BW + 0.4), spill(17.4, 1.0, 4.4, 12.0, 3.2, rng, 12, z=BW + 0.4)]
    reeds = [_reeds(-12.6, -9.8, rng), _reeds(12.8, -1.0, rng), _reeds(-12.0, 10.4, rng)]
    adds += reeds + stones([(-35.0, -8.0), (36.2, 6.4)], rng, zw, (1.6, 2.2))
    adds += [tuft(-28.0, -8.4, zw, rng, 2.2), tuft(28.4, 8.6, zw, rng, 2.4), tuft(-29.0, -11.6, BW + 1.4, rng, 2.6), tuft(30.0, -11.6, BW + 1.4, rng, 2.6), tuft(-26.0, 11.6, BW + 1.4, rng, 2.6), tuft(33.0, 11.6, BW + 1.4, rng, 2.6),
             ivy([(-36.0, 5), (-34.6, 11), (-36.4, 17), (-34.4, 23)], -1, WALL_B, rng), ivy([(24.0, 37), (22.6, 32), (24.6, 27)], -1, WALL_B + 0.3, rng), ivy([(36.0, 5), (34.6, 12), (36.4, 19), (34.8, 27)], -1, WALL_B, rng),
             ivy([(-36.0, 5), (-34.4, 12), (-36.0, 20), (-34.8, 27)], 1, WALL_B, rng), ivy([(22.6, 36), (24.0, 31), (22.4, 27)], 1, WALL_B + 0.3, rng)]
    m = U([m, _stream(rng)] + adds + [_rungs(-BR, -5.0, rng)])
    m = D(m ^ box(-e, e, -y, y, 0, 99), [wall_sockets([(e, JOINT_Y, 0), (-e, JOINT_Y, 180)])])
    # loose planks across the gap; stones and pedestals stay clear of them
    return {"bridge": m, "planks": _planks(-0.6, -0.3, zw + 0.05, rng)}


def _rungs(x, yc, rng):
    """Iron staples up the left abutment, from the stream to the springing."""
    r = fdm_pick(0.55, 0.7)
    out = []
    for z in np.arange(BW + 3.6, BZS + 3.0, 3.6):
        out += [rod((x + 1.6, yc - 3, z), (x + 1.6, yc + 3, z), r, 12)]
        out += [rod((x + 1.6, yc + s * 3, z), (x - 0.8, yc + s * 3, z - 0.6), r, 12) for s in (-1, 1)]
        out += [Manifold.sphere(r * 1.02, 12).translate((x + 1.6, yc + s * 3, z)) for s in (-1, 1)]
    return U(out)


def _reeds(x, y, rng):
    r0, r1 = fdm_pick((0.55, 0.4), (0.9, 0.7))
    out = [Manifold.sphere(1.0, 14).scale((1.9, 1.7, 0.8)).translate((x, y, BW))]
    for k in range(fdm_pick(6, 4)):
        a = 2 * math.pi * k / fdm_pick(6, 4) + rng.uniform(-0.3, 0.3)
        h = rng.uniform(5.0, 8.5)
        p = np.array((x + 0.9 * math.cos(a), y + 0.8 * math.sin(a), BW))
        q = p + np.array((1.1 * math.cos(a), 0.9 * math.sin(a), h))
        q[1] = np.clip(q[1], -G / 2 + 1.2, G / 2 - 1.2)
        out.append(hull(Manifold.sphere(r0, 10).translate(tuple(p)), Manifold.sphere(r1, 10).translate(tuple(q))))
        if k % 2:
            t = (q - p) / np.linalg.norm(q - p)
            out.append(hull(Manifold.sphere(r1 + 0.35, 12).translate(tuple(q - t * 2.2)), Manifold.sphere(r1 + 0.3, 12).translate(tuple(q))))
    return U(out)


def _planks(x, y, z, rng, ln=17.6):
    """Three boards held by battens nailed on top; the underside is flat."""
    th, w, g = fdm_pick(1.5, 1.7), 3.5, gap()
    out = []
    for k in range(3):
        u = (k - 1) * w
        a, b = -ln + rng.uniform(-0.8, 0.8), ln + rng.uniform(-0.8, 0.8)
        brd = box(a, b, u - w / 2 + g / 2, u + w / 2 - g / 2, 0, th)
        gr = [] if config.FDM else [box(a - 1, b + 1, u + o - 0.15, u + o + 0.15, th - 0.35, th + 1) for o in (-0.8, 0.55)]
        end = [chip((b - 0.6, u + 0.6, th), (1.0, 0.8, 0.4))] if k == 0 else []
        out.append(D(brd, gr + end))
    for q in (-13.6, 0.4, 13.2):
        out.append(box(q - 1.1, q + 1.1, -1.5 * w + 0.4, 1.5 * w - 0.4, 0.3, th + 0.9))
        out += [Manifold.sphere(0.5, 24).translate((q, (k - 1) * w, th + 0.85)) for k in range(3)]
    return U(out).rotate((0, 0, 2.5)).translate((x, y, z))


wall_straight.open_view = ((),)
wall_corner.open_view = ((),)
wall_breach.open_view = ((),)
aqueduct.open_view = ((),)
aqueduct_broken.open_view = ((),)
bridge.open_view = ((), ("planks",))


RUIN_WORKS = {
    "ruin_aqueduct": ("Broken Aqueduct: Whole Segment", (3, 1), aqueduct),
    "ruin_aqueduct_broken": ("Broken Aqueduct: Broken Segment", (3, 1), aqueduct_broken),
    "ruin_collapsed_bridge": ("Collapsed Bridge", (3, 1), bridge),
    "ruin_wall_segments": ("Ruined City Wall: Straight", (2, 1), wall_straight),
    "ruin_wall_segments_corner": ("Ruined City Wall: Corner", (1, 1), wall_corner),
    "ruin_wall_segments_breach": ("Ruined City Wall: Breach", (2, 1), wall_breach),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ruin_works.py",
#  "items": [
#   {"id": "village:ruin_aqueduct", "name": "Broken Aqueduct: Whole Segment", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/ruin_aqueduct.jpg", "function": "aqueduct",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_aqueduct_broken", "name": "Broken Aqueduct: Broken Segment", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/ruin_aqueduct_broken.jpg", "function": "aqueduct_broken",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_collapsed_bridge", "name": "Collapsed Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/ruin_collapsed_bridge.jpg", "function": "bridge",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_wall_segments", "name": "Ruined City Wall: Straight", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/ruin_wall_segments.jpg", "function": "wall_straight",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_wall_segments_breach", "name": "Ruined City Wall: Breach", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/ruin_wall_segments_breach.jpg", "function": "wall_breach",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_wall_segments_corner", "name": "Ruined City Wall: Corner", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/ruin_wall_segments_corner.jpg", "function": "wall_corner",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}}
#  ]}
# ///

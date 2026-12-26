"""Infernal Citadel (#229), batch 1, on the set kit (village/hell_kit.py): the walls and the ruler's hall.

  hell_gatehouse    Fanged Gatehouse (#230, 3x2). The gate passage (26 x 40 mm pointed arch, wide enough for a 25 mm base)
                    is the maw of a devil's face between two octagonal towers. The citadel wall joins the back half: its walk
                    (WALK = 36 mm) runs over both wings, and steps lead up to the deck over the passage, where a horned
                    windlass stands behind the portcullis slot. Pieces: gate, portcullis, spire_left, spire_right, clip.
  hell_wall         Citadel Wall (#231, 2x1), straight; hell_wall_corner and hell_wall_tower (1x1 each). Outer face -Y;
                    walk 21.5 mm wide behind a parapet of horned merlons. Ends lock with vkit_join dog-bone clips.
  hell_throne_hall  Archdevil's Throne Hall (#232, 3x3). Pieces: hall, throne, roof. The round dais takes a 50 mm base
                    when the loose throne is lifted off.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from detailkit.sdf import Box, Cone, Ellipsoid
from village.hell_kit import (C8, PH, WALK, arch_point, basalt_face, basalt_joints, basalt_plate, bone, brazier, chain, claw_buttress, columns, crack, extrude,
                              fang, fanged_arch, flame, horn, horned_merlon, horned_parapet, horned_spire, jag, lava_pool, mark, oct_faces, octagon,
                              pave, rect, ring_bolt, sinew, skull, spike)
from village.ud_deepworks import hull
from village.ud_kit import ball, lathe, polar, rock, turn
from village.vkit import CLEAR, T, D, U, _slope_xf, box, cyl, cyl_x, cyl_y, pointed_shape, rod, roof_rows
from village.vkit_fit import make_room
from village.vkit_join import dogbone_clip, dogbone_socket

HY = 12.5              # half depth of a wall module
BED = 0.7              # the masonry stops this far below a paved walk, so that the paving joints show
YW = -9.0              # outer face of the wall body
YS = 1.6               # sockets: offset of the joint from the module's centre line, on the middle of the walk


def _clip(x, y):
    return dogbone_clip(x=x, y=y, z=WALK + 0.3)      # shown lying on the walk


def _rack(x, y, z, w=9.0, n=3, h=21.0):
    """Polearm rack against a back wall (wall at +y): rail, foot block and n glaives."""
    out = [box(x - w / 2, x + w / 2, y - 1.8, y + 0.4, z - 0.3, z + 1.4), box(x - w / 2, x + w / 2, y - 1.4, y + 0.4, z + h * 0.56, z + h * 0.56 + 1.4)]
    r = fdm_pick(0.5, 0.6)
    for i in range(n):
        u = x + (i - (n - 1) / 2) * (w - 2.4) / max(1, n - 1)
        out.append(cyl(u, y - 0.9, z, r, h * 0.8, 12))
        out.append(hull([(u + a, y + b, z + c) for b in (-1.35, -0.45) for a, c in ((-0.5, h * 0.74), (0.5, h * 0.74), (1.3, h * 0.84), (0.9, h * 0.93), (0.0, h), (-0.5, h * 0.9))]))
    return U(out)


def _shield(x, y, z, k, r=3.0):
    """Horned heater shield with a mark, hung on a back wall (wall at +y)."""
    s = [(-0.9, 0.7), (-0.75, 1.15), (-0.3, 0.85), (0, 1.0), (0.3, 0.85), (0.75, 1.15), (0.9, 0.7), (0.7, -0.4), (0, -1.3), (-0.7, -0.4)]
    cs = CrossSection([[(a * r, b * r) for a, b in s[::-1]]])
    m = Manifold.extrude(cs, 1.3).rotate((90, 0, 0)).translate((x, y + 0.4, z))
    return U([m, mark(k, r * 0.62, y - 1.4, y, ring=False).translate((x, 0, z))])


def _niche(u, z0, w, h, y, dep):
    """Pointed alcove in a front (-Y) face at y: (frame, cutter)."""
    b = 1.4                                                    # the sill reaches down into the ground plate
    f = U([pointed_shape(u, z0 - b, w, h + b, y - 0.9, y + 1, grow=1.4), pointed_shape(u, z0 - b, w, h + b, y - 0.5, y + 1, grow=2.6)])
    return f, pointed_shape(u, z0, w, h, y - 5, y + dep)


def _ends(x, y0, y1, z1, rng, sides=(-1, 1)):
    """Cutters: basalt joints in the flush end faces at x = +-x, from y0 to y1."""
    yc = (y0 + y1) / 2
    return U([turn(basalt_joints(y1 - y0, PH + 1.0, z1, rng).translate((s * yc, -x, 0)), 0, 0, 90 * s) for s in sides])


# ------------------------------------------------------------------ wall modules
def _outer_dress(x0, x1, rng, seed, claws=(), spikes=(), bolts=()):
    """Outer face of a wall run on the plane YW: claws at x, impaling spikes (x, z, skull) and a chain hung over bolts."""
    out = [claw_buttress(24.0, HY + YW - 0.1, 4.0).translate((x, YW, 0)) for x in claws]
    for x, z, sk in spikes:
        p, q = (x, YW + 0.3, z), (x, YW - 2.4, z + 8.5)
        out.append(spike(p, q, 1.0))
        if sk:
            out.append(skull(x, YW - 1.5, z + 3.8, sk, horns=False))
    if bolts:
        P = [(x, YW - 0.9, z) for x, z in bolts]
        out += [ring_bolt(x, YW + 0.1, z + 1.2) for x, z in bolts]
        out += [chain(a, b, 3.4, 1.25) for a, b in zip(P[:-1], P[1:])]
    return U(out)


def wall_straight(seed=231):
    """Citadel Wall, straight module (#231), 2x1. Pieces: wall, clip."""
    rng = np.random.default_rng(seed)
    L = 25.2
    plate = basalt_plate(2, 1, rng, cracks=[jag((-23, -10.6), (-15.5, -10.4), rng, 4, 0.4), jag((-9.6, -10.6), (9.6, -10.6), rng, 7, 0.4), jag((15.4, -10.4), (23, -10.6), rng, 4, 0.4)], skip=rect(-26, 26, YW, 13))
    plate = plate ^ box(-L, L, -HY, HY, 0, 9)
    body = box(-L, L, YW, HY - 0.9, 0, WALK - BED)
    face = basalt_face(2 * L, PH, WALK - 5.4, rng).translate((0, YW, 0))
    back = turn(basalt_face(2 * L, PH, WALK - 0.8, rng, proud=(0.1, 0.5)).translate((0, -HY + 0.9, 0)), 0, 0, 180)
    fr, cu, inn = [], [], []
    for u in (-12.0, 12.0):                                    # casemates at the back
        f, c = _niche(u, PH + 0.6, 14.0, 27.0, -HY + 1.0, 10.5)
        fr.append(turn(f, 0, 0, 180))
        cu.append(turn(c, 0, 0, 180))
    yb = 12.5 - 1.0 - 10.5                                     # back wall of the casemates, facing +Y
    inn.append(turn(U([_rack(12.0, -yb - 0.1, PH + 0.5), _shield(12.0, -yb, PH + 23.0, 2, 2.4)]), 0, 0, 180))
    inn.append(turn(U([brazier(-12.0, -yb - 5.0, PH + 0.5, rng, 7.0, 2.7, 6.5), _shield(-12.0, -yb, PH + 20.5, 0, 3.4), bone((-16.6, -yb - 2.0, PH + 1.2), (-16.4, -yb - 6.5, PH + 1.2), 0.7), skull(-7.6, -yb - 3.0, PH + 0.4, 1.7, 20)]), 0, 0, 180))
    m = D(U([plate, body, face, back] + fr), cu)
    walk = pave(rect(-L, L, YW + 0.6, HY - 1.0), WALK - 0.25, rng, 5.0)
    top = [horned_parapet(-L, L, YW, WALK, 4, 2.4, 3.2, 1.6, 2.6)]
    dress = _outer_dress(-L, L, rng, seed, (-12.6, 12.6), ((-20.4, 12.0, 0), (-5.2, 14.5, 1.8), (5.2, 11.5, 0), (20.4, 13.5, 1.8)), ((-24.0, 26.0), (-12.6, 26.0), (0.0, 26.0), (12.6, 26.0), (24.0, 26.0)))
    marks = [mark(k, 2.7, YW - 1.3, YW + 0.3).translate((u, 0, 19.0 if abs(u) < 1 else 18.0)) for k, u in ((3, 0.0),)]
    m = U([m, walk] + top + [dress] + marks + inn)
    m = D(m, [dogbone_socket((25.4, YS, 0), WALK), dogbone_socket((-25.4, YS, 180), WALK), _ends(L, YW, HY - 0.9, WALK - 4.5, rng)])
    return {"wall": m ^ box(-L, L, -HY, HY, 0, 90), "clip": _clip(0.0, 3.0)}


def wall_corner(seed=2312):
    """Citadel Wall, corner module (#231), 1x1. Outer faces -Y and -X; ends at +X and +Y. Pieces: corner, clip."""
    rng = np.random.default_rng(seed)
    plate = basalt_plate(1, 1, rng, cracks=[jag((-3, -10.5), (6.5, -10.6), rng, 4, 0.4), jag((-10.5, -3), (-10.6, 6.5), rng, 4, 0.4)], skip=rect(YW, 13, YW, 13))
    body = box(YW, HY, YW, HY, 0, WALK - BED)
    f1 = basalt_face(HY - YW, PH, WALK - 5.4, rng).translate(((HY + YW) / 2, YW, 0))
    f2 = turn(basalt_face(HY - YW, PH, WALK - 5.4, rng).translate((-(HY + YW) / 2, YW, 0)), 0, 0, -90)
    # both inner faces butt the next module, so their joints are cut in, not proud
    ends = [turn(basalt_joints(HY - YW, PH + 1.0, WALK - 4.5, rng).translate((k * (HY + YW) / 2, -HY, 0)), 0, 0, a) for k, a in ((1, 90), (-1, 180))]
    walk = pave(rect(YW + 0.6, HY, YW + 0.6, HY), WALK - 0.25, rng, 5.0)
    par = horned_parapet(-HY + 0.9, HY, YW, WALK, 2, 2.4, 3.2, 1.6, 2.6)
    par2 = turn(horned_parapet(-HY, HY - 0.9, YW, WALK, 2, 2.4, 3.2, 1.6, 2.6), 0, 0, -90)
    # corner bastion: a basalt column that rises past the walk and ends in a great horn
    cx = cy = -8.6
    bast = [octagon(cx, cy, 0, WALK - 4.0, 3.3), octagon(cx, cy, WALK - 4.01, WALK - 3.4, 3.3, 3.9), octagon(cx, cy, WALK - 3.41, WALK + 7.0, 3.9), octagon(cx, cy, WALK + 6.99, WALK + 9.0, 3.9, 2.4)]
    bast += [oct_faces(cx, cy, 3.3, PH, WALK - 5.0, rng, skip=(3, 4, 5), width=(2.7, 3.4), proud=(0.05, 0.3))]
    bast += [horn([(cx, cy, WALK + 8.0), (cx - 0.4, cy - 0.4, WALK + 12), (cx + 0.6, cy + 0.6, WALK + 17), (cx + 2.8, cy + 2.8, WALK + 21)], 2.3, 0.6, rings=5)]
    bast += [horn([(*polar(cx, cy, 3.0, a), WALK + 5.6), (*polar(cx, cy, 3.8, a), WALK + 8.6), (*polar(cx, cy, 2.7, a), WALK + 12.0)], 1.1, fdm_pick(0.4, 0.55), seg=12) for a in (-90, 0, 90, 180)]
    dress = [spike((2.4, YW + 0.3, 13), (2.4, YW - 2.4, 21.5), 1.0), skull(2.4, YW - 1.5, 16.8, 1.8, horns=False), ring_bolt(-3.6, YW + 0.1, 27.2), ring_bolt(9.6, YW + 0.1, 27.2),
             chain((-3.6, YW - 0.9, 26), (9.6, YW - 0.9, 26), 3.4, 1.25), claw_buttress(20, HY + YW - 0.1, 3.6).translate((9.4, YW, 0))]
    side = [spike((-2.0, YW + 0.3, 13), (-2.0, YW - 2.4, 21.5), 1.0), mark(2, 2.5, YW - 1.3, YW + 0.3).translate((-2.0, 0, 26.0)), claw_buttress(20, HY + YW - 0.1, 3.6).translate((-9.4, YW, 0))]
    m = U([plate, body, f1, f2, walk, par, par2] + bast + dress + [turn(U(side), 0, 0, -90)])
    m = D(m, [dogbone_socket((12.7, YS, 0), WALK), dogbone_socket((YS, 12.7, 90), WALK)] + ends)
    return {"corner": m ^ box(-HY, HY, -HY, HY, 0, 90), "clip": _clip(3.0, 6.6)}


@make_room(("tower", "spire"))
def wall_tower(seed=2313):
    """Citadel Wall, tower module (#231), 1x1. The walk runs through the upper storey (20 mm wide, 30 mm arches at both
    ends); the spire lifts off the open top. Pieces: tower, spire, clip."""
    rng = np.random.default_rng(seed)
    h = HY
    t = 2.5
    yo = -h + 0.4                                              # outer face of the storey over the walk
    ZT = WALK + 34.0
    plate = basalt_plate(1, 1, rng, cracks=[jag((-9, -11.0), (9, -11.0), rng, 8, 0.5)], skip=rect(-13, 13, YW, 13))
    low = [box(-h, h, YW, h - 0.6, 0, WALK - BED), hull([(x, y, z) for x in (-h, h) for y, z in ((YW + 0.5, WALK - 8.0), (YW, WALK - 8.0), (yo, WALK - 4.6), (yo, WALK - BED), (YW + 0.5, WALK - BED))])]
    y1 = h - 0.6
    up = D(box(-h, h, yo, y1, WALK - BED - 0.1, ZT), [box(-h + t, h - t, yo + t, y1 - t, WALK - BED, ZT + 1)])
    yc = (yo + y1) / 2
    w = y1 - yo - 2 * t                                        # clear width of the passage
    arch = turn(pointed_shape(0, WALK - BED, w, 30.0 + BED, -40, 40), 0, 0, 90).translate((0, yc, 0))
    f1 = basalt_face(2 * h, PH, WALK - 9.0, rng).translate((0, YW, 0))
    f2 = basalt_face(2 * h, WALK - 3.0, ZT - 1.4, rng, proud=(0.05, 0.38)).translate((0, yo, 0))
    f3 = turn(basalt_face(2 * h, PH, ZT - 1.4, rng, proud=(0.05, 0.55)).translate((0, -y1, 0)), 0, 0, 180)
    # arrow loops with a stepped surround on the outer and inner faces
    fr, cu = [], []
    for a, y in ((0, yo), (180, -y1)):
        fr.append(turn(U([pointed_shape(0, WALK + 8.0, 3.2, 14.0, y - 0.6, y + 1, grow=1.3), hull([(s * q, y + b, z) for s in (-1, 1) for q, b, z in ((3.4, -0.6, WALK + 6.6), (3.4, -0.6, WALK + 8.0), (3.4, 1, WALK + 8.0), (2.6, 0.2, WALK + 5.0))])]), 0, 0, a))
        cu.append(turn(pointed_shape(0, WALK + 8.0, 3.2, 14.0, y - 5, y + t + 1), 0, 0, a))
    f, c = _niche(0, PH + 0.6, 13.0, 26.0, -y1 + 0.1, 9.0)     # guard alcove at the back of the foot
    fr.append(turn(f, 0, 0, 180))
    cu.append(turn(c, 0, 0, 180))
    yb = y1 - 0.1 - 9.0
    inn = [turn(U([_shield(0, -yb, PH + 19.5, 1, 3.2), hull([(x, -yb - b, z) for x in (-6, 6) for b, z in ((-0.5, PH), (3.6, PH), (3.6, PH + 4.6), (-0.5, PH + 4.6))]), skull(3.2, -yb - 1.8, PH + 4.4, 1.6, horns=False), lathe([(0, -0.3), (1.1, -0.3), (1.3, 2.0), (0.7, 2.6), (0.9, 3.2), (0, 3.2)], -3.0, -yb - 1.8, PH + 4.6, 20)]), 0, 0, 180)]
    rim = D(box(-h, h, yo, y1, ZT - 1.4, ZT), [box(-h + t, h - t, yo + t, y1 - t, ZT - 5, ZT + 1)])
    m = D(U([plate] + low + [up, f1, f2, f3, rim] + fr), [arch] + cu)
    walk = pave(rect(-h, h, yo + t, y1 - t), WALK - 0.25, rng, 5.0)
    dress = [claw_buttress(24, HY + YW - 0.1, 3.8).translate((x, YW, 0)) for x in (-9.8, 9.8)] + [spike((x, YW + 0.3, z), (x, YW - 2.4, z + 8.0), 1.0) for x, z in ((-4.0, 12.5), (4.0, 12.5))]
    dress += [mark(1, 2.6, YW - 1.3, YW + 0.3).translate((0, 0, 9.4)), skull(-4.0, YW - 1.5, 16.0, 1.7, horns=False)]
    m = U([m, walk] + inn + dress)
    m = D(m, [dogbone_socket((12.7, YS, 0), WALK), dogbone_socket((-12.7, YS, 180), WALK), box(-h - 1, h + 1, yo + t - 0.4, y1 - t + 0.4, ZT, ZT + 9), _ends(h, YW, y1, WALK - 4.5, rng)])
    # spire: a square foot turning into the octagon, on a plug that drops into the open top
    c = CLEAR
    sq = lambda q, z: [(a * (h - 0.05 - q), (yc + b * ((y1 - yo) / 2 - 0.05 - q)), z) for a in (-1, 1) for b in (-1, 1)]
    a8 = 9.0
    octp = lambda a, z: [(*polar(0, yc, a / C8, 45 * k + 22.5), z) for k in range(8)]
    base = [hull(sq(0, ZT) + sq(0, ZT + 1.6)), hull(sq(0, ZT + 1.59) + octp(a8, ZT + 6.0)), horned_spire(0, yc, ZT + 5.99, a8, 24.0, over=0.9, horns=8, rows=5)]
    plug = [box(-h + t + c, h - t - c, yo + t + c, y1 - t - c, ZT - 3.0, ZT + 0.01)]
    base += [horned_merlon(0, yo + 1.45, ZT + 1.5, 6.4, 2.2, 3.4, 4.8), turn(horned_merlon(0, -y1 + 1.45, ZT + 1.5, 6.4, 2.2, 3.4, 4.8), 0, 0, 180)]
    base += [horn([(sx * (h - 2.0), yc + sy * ((y1 - yo) / 2 - 2.0), ZT + 1.2), (sx * (h - 1.5), yc + sy * ((y1 - yo) / 2 - 1.5), ZT + 5.0), (sx * (h - 2.0), yc + sy * ((y1 - yo) / 2 - 2.0), ZT + 9.0)], 1.35, fdm_pick(0.45, 0.55), seg=14) for sx in (-1, 1) for sy in (-1, 1)]
    hol = hull([(sx * (h - t - c - 1.6), yc + sy * (w / 2 - c - 1.6), ZT - 3.01) for sx in (-1, 1) for sy in (-1, 1)] + [(0, yc, ZT - 3.0 + 7.0)])
    spire = D(U(base + plug), [hol]) ^ box(-h, h, -h, h, 0, 200)
    lim = box(-h, h, -h, h, 0, 200)
    return {"tower": m ^ lim, "spire": spire, "clip": _clip(0.0, 2.0)}


wall_tower.open_view = (("spire",),)


# ------------------------------------------------------------------ Fanged Gatehouse
W, HP = 26.0, 40.0                 # gate passage
YF = -17.5                         # front plane of the face
ZD = 48.0                          # deck over the passage
TX, TY, TA = 26.4, -13.6, 9.7      # towers: centre and apothem
ZTW = 60.0                         # tower top


def devil_face():
    """Devil's face over the maw: lips along the arch, cheeks, flared nose, slit eyes under heavy brows, brow horns."""
    e = lambda c, r, k=0.9: ("add", Ellipsoid(c, r), k)
    k = lambda a, b, ra, rb, q=0.8: ("add", Cone(a, b, ra, rb), q)
    y = YF
    ops = [("add", Box((0, y + 1.6, 52.5), (14.4, 2.4, 11.0), 1.0), 0.0)]
    pts = [arch_point(W, PH, HP, t) for t in (0, 12, 24, 36, 48, 59.5)]
    for s in (-1, 1):
        P = [(s * (W / 2 + 1.5), y - 0.3, 10.0)] + [(s * (x + 1.5 * math.cos(math.radians(t))), y - 0.6 - 0.25 * i, z + 1.5 * math.sin(math.radians(t))) for i, ((x, z), t) in enumerate(zip(pts, (0, 12, 24, 36, 48, 59.5)))]
        ops += [k(p, q, 1.5 + 0.1 * i, 1.6 + 0.1 * i, 0.5) for i, (p, q) in enumerate(zip(P[:-1], P[1:]))]           # lips
        ops += [e((s * 9.4, y - 0.6, 46.4), (4.6, 3.0, 4.2)), e((s * 11.0, y, 40.5), (3.4, 2.4, 5.0))]                   # cheeks
        ops += [k((s * 4.6, y - 2.0, 43.4), (s * 10.6, y - 1.6, 37.5), 1.0, 0.8, 0.5)]                                   # fold beside the snarl
        ops += [e((s * 2.7, y - 3.6, 47.0), (2.1, 2.0, 1.8), 0.6)]                                                       # nose wings
        ops += [k((s * 1.6, y - 3.8, 53.4), (s * 6.6, y - 3.4, 56.4), 1.7, 1.9, 0.7), k((s * 6.6, y - 3.4, 56.4), (s * 12.4, y - 1.8, 61.2), 1.9, 1.2, 0.7)]     # brows
        ops += [e((s * 6.8, y - 1.4, 49.8), (3.6, 1.6, 1.1), 0.4)]                                                       # lower lids
        ops += [k((s * 13.2, y - 0.6, 44.0), (s * 13.6, y - 0.4, 57.0), 1.6, 1.2, 0.6)]                                  # temples
    ops += [k((0, y - 2.0, 54.0), (0, y - 4.6, 47.4), 1.4, 2.0, 0.7), k((0, y - 1.8, 55.0), (0, y - 0.6, 63.0), 1.3, 1.0, 0.6)]     # nose bridge and crest
    ops += [k((q * 1.2, y - 2.6, 57.2 + 0.3 * abs(q)), (q * 4.6, y - 1.7, 60.4), 0.6, 0.5, 0.4) for q in (-1, 1)]       # frown
    ops += [("sub", Ellipsoid((s * 2.4, y - 5.6, 46.2), (0.95, 1.6, 0.8)), 0.3) for s in (-1, 1)]                       # nostrils
    ops += [("sub", Ellipsoid((s * 6.6, y - 3.4, 52.2), (3.1, 2.3, 1.55)), 0.4) for s in (-1, 1)]                       # sockets
    m = rock(ops, fdm_pick(0.25, 0.3))
    out = [m]
    for s in (-1, 1):
        eye = ball(s * 6.4, y - 0.8, 52.2, 1.95, (1.25, 0.9, 0.85), 24)
        slit = hull([(s * 6.4 + a, y - q, 52.2 + z) for q in (2.0, 4.0) for a, z in ((-0.35, 0), (0.35, 0), (0, 1.3), (0, -1.3))])
        out.append(D(eye, [slit]))
        out.append(horn([(s * 9.4, y - 0.6, 60.0), (s * 12.6, y - 2.6, 64.5), (s * 14.0, y - 3.4, 71.0), (s * 11.6, y - 2.6, 77.5), (s * 8.4, y - 1.6, 81.5)], 3.0, 0.6, rings=8, seg=22))
        out.append(horn([(s * 4.6, y + 0.4, 62.0), (s * 5.4, y - 0.8, 65.4), (s * 5.0, y - 1.0, 69.0), (s * 3.8, y - 0.6, 72.0)], 1.7, 0.55, rings=3, seg=16))
        # fangs of the upper jaw, the second pair as canines
        for t, L in ((20, 4.6), (31, 9.0), (41, 5.0), (50, 3.6)):
            x, z = arch_point(W, PH, HP, t)
            out.append(fang(s * (x + 0.5), y + 0.6, z + 0.8, L, 1.25 + 0.06 * L, (-s * 0.6, -0.5)))
        # tusks of the lower jaw
        out.append(horn([(s * 15.3, y + 0.2, PH - 0.3), (s * 16.1, y - 2.2, PH + 4), (s * 15.7, y - 3.0, PH + 9.5), (s * 14.4, y - 2.2, PH + 14.5)], 2.0, 0.5, rings=3, seg=18))
    return U(out)


def _spire():
    """Removable spire of a gate tower with its octagonal plug, at the origin with its seat at z = 0."""
    p = octagon(0, 0, -3.0, 0.01, TA - 2.4 - CLEAR)
    return U([horned_spire(0, 0, 0, TA + 0.9, 30.0, over=0.6), D(p, [octagon(0, 0, -3.01, 1.8, 5.2, 0.4)])])


def _portcullis(pw, pt, yp, up):
    b = fdm_pick(1.6, 1.8)
    z0, H = PH + up, 44.0
    out = []
    xs = np.linspace(-pw / 2 + b / 2, pw / 2 - b / 2, 7)
    for x in xs:
        out += [box(x - b / 2, x + b / 2, yp - pt / 2, yp + pt / 2, z0 + 3.4, z0 + H), hull([(x + s * q, yp + t * w, z) for s in (-1, 1) for t in (-1, 1) for q, w, z in ((b / 2, pt / 2, z0 + 3.41), (b / 2 + 0.4, pt / 2, z0 + 2.6), (0.4, 0.45, z0))])]
    for z in np.linspace(z0 + 5.4, z0 + H - 1.0, 8):
        out.append(box(-pw / 2, pw / 2, yp - pt / 2 + 0.6, yp + pt / 2 - 0.6, z - b / 2, z + b / 2))
        out += [ball(x, yp + q * (pt / 2 - 0.55), z, 0.75, (1, 0.9, 1), 14) for x in (xs[:-1] + xs[1:]) / 2 for q in (-1, 1)]
    out += [box(-pw / 2, pw / 2, yp - pt / 2, yp + pt / 2, z0 + H - 2.0, z0 + H + 0.8)]
    out = [U(out) ^ box(-pw / 2, pw / 2, yp - pt / 2, yp + pt / 2, 0, 200)]
    return U(out)


@make_room(("gate", "spire_left"), ("gate", "spire_right"))
def gatehouse(seed=230):
    """Fanged Gatehouse (#230), 3x2. See the module docstring."""
    rng = np.random.default_rng(seed)
    X, Y = 37.9, 25.2
    y0, y1 = 0.6, Y - 0.6                                       # wings: the back half
    xc = 15.6                                                   # half width of the gate block
    # ground
    tw = [octagon(s * TX, TY, 0, 9, TA + 0.4).slice(1.0) for s in (-1, 1)]
    skip = tw[0] + tw[1] + rect(-X - 1, -13.4, y0, 30) + rect(13.4, X + 1, y0, 30)
    cracks = [jag((-3.5, -24.4), (2.5, 24.4), rng, 13, 2.4), jag((2.0, -12.0), (10.5, -23.8), rng, 6, 1.0), jag((-1.6, 6.0), (-10.4, 18.0), rng, 6, 1.0)]
    plate = basalt_plate(3, 2, rng, skip=skip + rect(-W / 2, W / 2, -24.4, 24.4), cracks=cracks)
    # masonry
    body = [box(s * (xc + X) / 2 - (X - xc) / 2 - 0.3, s * (xc + X) / 2 + (X - xc) / 2 + 0.3, y0, y1, 0, WALK - BED) for s in (-1, 1)]
    body += [box(-xc, xc, YF, y1, 0, ZD - BED), box(-xc + 0.6, xc - 0.6, YF, YF + 4.6, ZD - 1, 62.5)]
    body = [U(body) ^ box(-X, X, -Y, Y, 0, 200)]
    faces = [turn(basalt_face(X - xc - 0.2, PH, WALK - 0.8, rng, proud=(0.1, 0.55)).translate((s * (X + xc) / 2, -y1, 0)), 0, 0, 180) for s in (-1, 1)]
    faces += [turn(basalt_face(2 * xc - 0.4, PH, ZD - 0.8, rng, proud=(0.1, 0.55)).translate((0, -y1, 0)), 0, 0, 180)]
    faces += [basalt_face(8.0, PH, WALK - 5.4, rng, proud=(0.1, 0.5)).translate((s * 33.8, y0, 0)) for s in (-1, 1)]
    faces += [turn(basalt_face(y1 - y0 - 0.4, WALK + 0.4, ZD - 0.4, rng, proud=(0.1, 0.45), seg=(4.0, 7.0)).translate((s * (y0 + y1) / 2, -xc, 0)), 0, 0, s * 90) for s in (-1, 1)]
    tow = []
    for s in (-1, 1):
        x = s * TX
        tow += [octagon(x, TY, 0, 5.0, TA + 0.9), octagon(x, TY, 4.99, 6.6, TA + 0.9, TA), octagon(x, TY, 5, ZTW - 5.4, TA), octagon(x, TY, ZTW - 5.41, ZTW - 4.5, TA, TA + 0.9), octagon(x, TY, ZTW - 4.51, ZTW, TA + 0.9)]
        inner = (2, 3) if s > 0 else (5, 6)
        tow.append(oct_faces(x, TY, TA, 7.0, ZTW - 6.0, rng, proud=(0.1, 0.5), width=(2.6, 4.0)))
        for i in range(8):                                      # teeth under the corbel ring
            tow.append(turn(hull([(q, -TA + yy, ZTW - 5.0 + zz) for q in (-0.8, 0.8) for yy, zz in ((-0.85, 0.4), (0.4, 0.4))] + [(q, -TA + yy, ZTW - 9.2) for q in (-0.45, 0.45) for yy in (-0.35, 0.4)]), x, TY, 45 * i))
        for a in (-45 * s, 0, 45 * s, 90 * s):                  # talons at the foot
            tow.append(turn(claw_buttress(17.0, 1.35, 4.0).translate((0, -TA, 0)), x, TY, a))
        for a, z in ((0, 24.0), (45 * s, 40.0), (0, 42.0), (90 * s, 27.0), (-45 * s, 47.0)):
            tow.append(turn(U([pointed_shape(0, z, 2.4, 9.0, -TA - 1.0, -TA + 1, grow=1.2), hull([(q * g, -TA + yy, zz) for q in (-1, 1) for g, yy, zz in ((3.1, -1.2, z - 1.0), (3.1, -1.2, z + 0.1), (3.1, 1, z + 0.1), (2.2, 0.1, z - 2.8))])]), x, TY, a))
    gate = U([plate] + body + faces + tow)
    cut = []
    for s in (-1, 1):
        x = s * TX
        cut.append(octagon(x, TY, ZTW - 12.0, ZTW + 1, TA - 2.4))                                    # tower chamber under the spire
        for a, z in ((0, 24.0), (45 * s, 40.0), (0, 42.0), (90 * s, 27.0), (-45 * s, 47.0)):
            deep = 3.2 if z + 9.0 > ZTW - 12.0 else 2.0                                              # loops at chamber height go through
            cut.append(turn(pointed_shape(0, z, 2.4, 9.0, -TA - 5, -TA + deep), x, TY, a))
    cut.append(pointed_shape(0, PH - 0.45, W, HP + 0.45, -40, 40))
    cut.append(_ends(X, y0, y1, WALK - 4.5, rng))
    zs = PH + HP - W * math.sqrt(3) / 2                         # joints in the straight sides of the passage
    cut += [turn(basalt_joints(y1 - YF - 4.0, PH, zs + 2.0, rng).translate((-s * (y1 + YF) / 2, -W / 2, 0)), 0, 0, -90 * s).mirror((1, 0, 0)) - box(-20, 20, -11.8, -6.2, 0, 60) for s in (-1, 1)]     # none beside the portcullis slot
    # guard alcoves at the back of the wings
    fr, inn = [], []
    yb = y1 - 0.1 - 13.0
    for s in (-1, 1):
        f, c = _niche(s * 26.0, PH + 0.6, 15.0, 29.0, -y1 + 0.1, 13.0)
        fr.append(turn(f, 0, 0, 180))
        cut.append(turn(c, 0, 0, 180))
    inn.append(turn(U([_rack(26.0, -yb, PH + 0.5, 11.0, 4, 23.0)]), 0, 0, 180))
    inn.append(turn(U([_shield(-26.0, -yb, PH + 21.0, 1, 3.6), hull([(-26.0 + x, -yb - b, z) for x in (-7, 7) for b, z in ((-0.5, PH), (4.0, PH), (4.0, PH + 5.0), (-0.5, PH + 5.0))]), skull(-29.0, -yb - 2.0, PH + 4.8, 1.8), brazier(-23.6, -yb - 8.0, PH + 0.5, rng, 6.0, 2.4, 5.5)]), 0, 0, 180))
    # rear arch: stepped ring with a horned skull on the keystone
    ring = [turn(pointed_shape(0, PH - 0.3, W, HP + 0.3, -y, -y1 + 2, grow=g), 0, 0, 180) for y, g in ((Y - 0.05, 1.3), (Y - 0.45, 2.5))]
    # portcullis slot between the passage and the deck
    c = fdm_pick(0.35, 0.45)
    pw, pt, yp = 28.6, 2.6, -9.0
    slot = box(-pw / 2 - c, pw / 2 + c, yp - pt / 2 - c, yp + pt / 2 + c, PH - 0.4, 90)
    holes = [hull([(x + q * a, y + t * a, z) for q in (-1, 1) for t in (-1, 1) for a, z in ((1.0, PH + 25), (1.0, ZD - 1.5), (1.5, ZD + 1.0))]) for x, y in ((-7, 2), (0, 2), (7, 2), (-3.5, 9), (3.5, 9), (-7, 16), (0, 16), (7, 16))]
    gate = D(U([gate] + fr + ring), cut + [slot] + holes)
    gate = D(gate + pave(rect(-W / 2, W / 2, -24.4, 24.4), PH, rng), [slot] + [crack(q, PH + 0.1) for q in cracks])
    # floors of the walks and the deck
    walk = [D(pave(rect(*sorted((s * (xc + 0.4), s * (X - 0.05))), y0 + 0.4, y1 - 0.3), WALK - 0.25, rng, 5.0), []) for s in (-1, 1)]
    deck = D(pave(rect(-xc + 0.3, xc - 0.3, YF + 5.0, y1 - 0.3), ZD - 0.25, rng, 5.0), [slot] + holes)
    # steps from the wall walk up to the deck, along the back edge
    st = []
    for s in (-1, 1):
        for i in range(4):
            st.append(box(*sorted((s * (xc - 0.4), s * (xc + 11.6 - 2.9 * i))), y1 - 9.0, y1 - 0.2, WALK - 0.3, WALK + 2.4 * (i + 1)))
        st.append(horn([(s * (xc + 12.0), y1 - 9.4, WALK - 0.4), (s * (xc + 12.2), y1 - 9.6, WALK + 4.0), (s * (xc + 11.4), y1 - 9.4, WALK + 8.0)], 1.2, 0.5, seg=14))
    # battlements: wings between tower and end, rear corners of the deck
    par = []
    for s in (-1, 1):
        a, b = sorted((s * 17.6, s * X))
        par.append(horned_parapet(a, b, y0 + 0.2, WALK, 3, 2.4, 3.2, 1.6, 0.0, 5.0, 4.0))
        par += [box(*sorted((s * (xc - 2.2), s * (xc - 0.1))), -5.5, y1 - 9.4, ZD - 0.3, ZD + 3.0)]
        par += [horned_merlon(s * (xc - 1.15), yy, ZD + 2.9, 6.4, 2.1, 3.6, 4.6, 90) for yy in (-1.0, 8.5)]
    par.append(box(-xc + 0.4, xc - 0.4, y1 - 2.3, y1 - 0.2, ZD - 0.3, ZD + 3.0))
    par += [horned_merlon(xx, y1 - 1.25, ZD + 2.9, 6.6, 2.1, 3.6, 4.6) for xx in (-10.4, 0, 10.4)]
    # windlass: two horned posts, a drum and chains down to the portcullis
    wl = []
    yd = yp + 6.6
    for s in (-1, 1):
        wl += [hull([(s * x, y, z) for x in (10.4, 12.6) for y, z in ((yd - 2.6, ZD - 0.3), (yd + 2.6, ZD - 0.3), (yd - 1.2, ZD + 9.0), (yd + 1.2, ZD + 9.0))]), horn([(s * 11.5, yd, ZD + 8.4), (s * 12.4, yd, ZD + 11.4), (s * 11.6, yd, ZD + 14.6)], 1.15, 0.5, seg=14)]
    zd = ZD + 6.6
    wl += [cyl_x(yd, zd, 1.6, -10.8, 10.8, config.seg(24))] + [cyl_x(yd, zd, 2.5, q - 0.6, q + 0.6, config.seg(24)) for q in (-7.6, -4.6, 4.6, 7.6)]
    for a in (0, 60, 120):                                      # capstan spokes on the middle of the drum
        wl.append(rod((0, yd - 4.0 * math.cos(math.radians(a)), zd - 4.0 * math.sin(math.radians(a))), (0, yd + 4.0 * math.cos(math.radians(a)), zd + 4.0 * math.sin(math.radians(a))), fdm_pick(0.6, 0.7), 12))
    # the face, chains from its horns to rings on the towers, fires in the tower chambers
    face = D(devil_face(), [pointed_shape(0, PH - 1, W - 0.02, HP + 1, YF + 2.6, 40), slot])
    deco = []
    for s in (-1, 1):
        deco += [chain((s * 14.0, YF - 3.2, 66.5), (s * 21.6, TY - 9.6, 55.6), 2.4, 1.35), ball(s * 21.7, TY - 9.6, 55.4, 1.3, seg=14)]
        deco += [turn(mark(k, 2.6, -TA - 1.0, -TA + 0.6).translate((0, 0, z)), s * TX, TY, a) for k, a, z in ((3, 0, 36.6), (0, 45 * s, 33.0), (2, -45 * s, 36.0))]
        deco += [flame(s * TX, TY, ZTW - 12.2, 7.5, 2.4, rng)]
        deco += [spike((s * 34.0, y0 + 0.2, 17.0), (s * 34.0, y0 - 3.0, 26.0), 1.0), skull(s * 34.0, y0 - 1.9, 21.2, 1.8, horns=False)]
    deco += [turn(skull(0, -y1 - 0.0, 42.9, 2.5), 0, 0, 180) ^ box(-9, 9, 0, Y, 0, 90)]
    lim = box(-X, X, -Y, Y, 0, 200)
    gate = D(U([gate] + walk + [deck] + st + par + wl + [face] + deco + inn), [dogbone_socket((38.1, 12.7 + YS, 0), WALK), dogbone_socket((-38.1, 12.7 + YS, 180), WALK)]) ^ lim
    sp = _spire()
    out = {"gate": gate, "portcullis": _portcullis(pw, pt, yp, 13.0)}
    out["spire_left"] = sp.translate((-TX, TY, ZTW)) ^ lim
    out["spire_right"] = sp.translate((TX, TY, ZTW)) ^ lim
    out["clip"] = _clip(31.6, 12.7 - 3.6)
    return out


gatehouse.open_view = (("spire_left", "spire_right", "portcullis"),)


# ------------------------------------------------------------------ Archdevil's Throne Hall
HX, HY0, HY1 = 36.0, -33.4, 36.0    # outer faces of the hall
HW = 43.0                           # wall top
FZ = 3.6                            # hall floor
DC, DR = 7.9, 25.5                  # dais: centre (0, DC) and radius
DZ = FZ + 5.1                       # dais top
LX0, LX1 = 26.0, 30.2               # lava channels


def _claw_column(s, y):
    """Column on the side wall shaped as a claw: a knuckled finger that grips the wall head with three talons over the
    lava, on a clawed foot."""
    X = 32.2
    P = [(s * X, y, FZ - 0.3), (s * (X - 0.5), y, FZ + 7), (s * (X + 0.1), y, FZ + 14), (s * (X - 0.5), y, FZ + 21), (s * (X - 0.2), y, FZ + 28)]
    out = [horn(P, 2.1, 1.7, seg=18)] + [ball(*p, 2.45, (1, 1, 0.8), 18) for p in P[1:]]
    out += [lathe([(0, 0), (3.0, 0), (2.6, 1.0), (2.0, 2.2), (0, 2.2)], s * X, y, FZ - 0.3, 20) ^ box(-HX + 1, HX - 1, -60, 60, 0, 99)]
    for q in (-1, 0, 1):
        out.append(horn([(s * (X - 0.4), y + q * 0.8, FZ + 27), (s * (X - 1.4), y + q * 3.4, FZ + 31), (s * (X - 2.6), y + q * 4.4, FZ + 35), (s * (X - 4.6), y + q * 3.4, FZ + 38.4)], 1.5, 0.5, seg=14))
        out.append(horn([(s * (X - 0.8), y + q * 1.0, FZ + 1.8), (s * (X - 1.6), y + q * 2.6, FZ + 1.5), (s * (X - 2.3), y + q * 3.4, FZ + 0.2)], 1.0, 0.5, seg=12))
    return U(out)


def _throne():
    """Loose throne on the dais top, facing the door: seat between skull-ended arms, tall back with a mark, a crest of
    horns and a fan of spikes behind it."""
    y0, y1, z = 19.6, 32.6, DZ
    out = [box(-10, 10, y0, y1, z, z + 1.6), box(-8.6, 8.6, y0 + 1.6, y1, z + 1.5, z + 3.2)]
    out += [hull([(a * q, y, zz) for a in (-1, 1) for q, y, zz in ((6.4, y0 + 3.2, z + 3.0), (6.4, y1 - 1, z + 3.0), (6.0, y0 + 3.6, z + 9.0), (6.0, y1 - 1, z + 9.0))])]
    out += [D(hull([(a * 5.6, y, zz) for a in (-1, 1) for y in (y0 + 3.9, y1 - 4) for zz in (z + 8.9, z + 10.0)]), [box(-9, 9, y0 + 7.0, y0 + 7.4, z + 9.7, z + 11)])]
    back = [(-6.6, 3), (6.6, 3), (7.4, 22), (5.2, 27), (2.6, 24.5), (0, 31), (-2.6, 24.5), (-5.2, 27), (-7.4, 22)]
    b = Manifold.extrude(CrossSection([back]), 3.0).rotate((90, 0, 0)).translate((0, y1, z))
    pan = Manifold.extrude(CrossSection([[(-4.8, 12), (4.8, 12), (5.4, 21.5), (0, 25.5), (-5.4, 21.5)]]), 2.0).rotate((90, 0, 0)).translate((0, y1 - 2.4, z))
    out += [D(b, [pan]), mark(2, 3.7, y1 - 3.2, y1 - 2.0, ring=False).translate((0, 0, z + 18.4))]
    for s in (-1, 1):
        out += [hull([(s * x, y, zz) for x in (6.0, 8.6) for y, zz in ((y0 + 3.0, z + 3.0), (y1 - 1, z + 3.0), (y0 + 3.0, z + 13.0), (y1 - 1, z + 14.2))]), skull(s * 7.3, y0 + 3.6, z + 12.6, 1.8, horns=False)]
        out += [horn([(s * 6.4, y1 - 1.5, z + 24), (s * 9.0, y1 - 2.0, z + 27), (s * 9.6, y1 - 2.6, z + 31), (s * 7.6, y1 - 3.0, z + 35)], 1.7, 0.5, rings=4, seg=16)]
        out += [spike((s * 4.6 * q, y1 - 1.3, z + 22 + 4 * (1 - q)), (s * (8.6 * q + 0.6), y1 - 1.3, z + 38 - 7 * q), 0.95) for q in (0.35, 0.75)]
        out += [horn([(s * 8.4, y0 + 1.2, z + 1.2), (s * 9.0, y0 + 0.9, z + 4.0), (s * 8.2, y0 + 1.1, z + 6.6)], 1.1, 0.5, seg=12), bone((s * 9.3, y0 + 4.5, z + 2.1), (s * 9.3, y1 - 1.6, z + 2.1), 0.65)]
        out += [turn(mark(k, 2.2, -8.6 - 0.7, -8.6 + 0.4), 0, 0, 90 * s).translate((0, (y0 + y1) / 2 + 1.0, z + 8.2)) for k in (3,)]
    out += [turn(mark(0, 4.2, -y1 - 0.8, -y1 + 0.4), 0, 0, 180).translate((0, 0, z + 14.5)), spike((0, y1 - 1.4, z + 28), (0, y1 - 1.4, z + 41), 1.1)]
    return U(out) ^ box(-13, 13, 0, 33.3, z, 200)


def _hall_roof(rng):
    """Ribbed pyramid roof with a central horned spire; the hollow under it is steeper than 45 degrees."""
    yc = (HY0 + HY1) / 2
    hx, hy = HX, (HY1 - HY0) / 2
    ov, z1 = 1.6, HW + 1.6
    top, zt = 6.2, HW + 36.0
    R = lambda ax, ay, z: [(a * ax, yc + b * ay, z) for a in (-1, 1) for b in (-1, 1)]
    ze = z1 + 1.2
    shape = [hull(R(hx - 0.1, hy - 0.1, HW) + R(hx + ov, hy + ov, z1)), hull(R(hx + ov, hy + ov, z1 - 0.01) + R(hx + ov, hy + ov, ze)), hull(R(hx + ov, hy + ov, ze - 0.01) + R(top, top, zt))]
    c = CLEAR
    ix, iy = hx - T - c, hy - T - c
    lip = D(box(-ix, ix, yc - iy, yc + iy, HW - 3.0, HW + 0.1), [box(-ix + 1.8, ix - 1.8, yc - iy + 1.8, yc + iy - 1.8, HW - 4, HW + 1)])
    hollow = [box(-ix + 1.8, ix - 1.8, yc - iy + 1.8, yc + iy - 1.8, HW - 1, HW + 0.8), hull(R(ix - 1.8, iy - 1.8, HW + 0.79) + R(1.2, 1.2, HW + 0.8 + (ix - 3.0) * 1.03))]
    # slabs on the four faces
    clip = hull([(x, y, z + dz) for dz in (-3.0, 1.5) for x, y, z in R(hx + ov, hy + ov, ze) + R(top, top, zt)])
    tiles = []
    for k, (run, half) in enumerate(((hy, hx), (hx, hy), (hy, hx), (hx, hy))):
        e = run + ov
        P = math.atan2(zt - ze, e - top)
        Dir, N = np.array([0, math.cos(P), math.sin(P)]), np.array([0, -math.sin(P), math.cos(P)])
        rows = roof_rows(2 * (half + ov), (e - top) / math.cos(P), "slab", rng, row=6.6)
        m = _slope_xf(rows, np.array([0, -e, ze]), np.cross(Dir, N), Dir, N)
        wedge = hull([(0, 0, HW - 5), (0, 0, zt + 9)] + [(a * (half + ov + 0.6) * 1.0, -(e + 0.6), z) for a in (-1, 1) for z in (HW - 5, zt + 9)])
        tiles.append(turn(m ^ wedge, 0, 0, 90 * k).translate((0, yc, 0)))
    body = U(shape + [U(tiles) ^ clip])
    # ribs: on the hips and three to a face, each hooked over the eave and ending against the spire drum
    ribs = []
    for k, (run, half) in enumerate(((hy, hx), (hx, hy), (hy, hx), (hx, hy))):
        e = run + ov
        for q in (-0.98, -0.52, 0.0, 0.52):
            a, b = np.array([q * (half + ov), -e, ze]), np.array([q * top, -top, zt])
            P = [a + (b - a) * f + np.array([0, -0.2, 0.5]) for f in np.linspace(0.02, 1, 7)]
            r = 1.35 if abs(q) > 0.9 else 1.1
            bl = [ball(*p, r * (1.0 - 0.25 * i / 6), seg=12) for i, p in enumerate(P)]
            m = [Manifold.batch_hull([u, v]) for u, v in zip(bl[:-1], bl[1:])]
            for i in (1, 3, 5):                                  # hooked crockets
                p = P[i]
                m.append(horn([p, p + (0, -0.6, 1.9), p + (0, -0.2, 4.6 - 0.4 * i)], r * 0.85, fdm_pick(0.4, 0.55), seg=12))
            ribs.append(turn(U(m), 0, 0, 90 * k).translate((0, yc, 0)))
        for q in (-0.98, -0.52, 0.0, 0.52):                      # horns standing on the eave at the foot of each rib
            x = q * (half + ov - 1.2)
            ribs.append(turn(horn([(x, -e + 1.6, ze - 0.4), (x, -e + 1.35, ze + 3.0), (x * 0.985, -e + 1.7, ze + 6.0), (x * 0.96, -e + 2.8, ze + 8.4)], 1.4, 0.5, seg=14), 0, 0, 90 * k).translate((0, yc, 0)))
    drum = [octagon(0, yc, zt - 4.0, zt + 3.0, 6.6), oct_faces(0, yc, 6.6, zt - 1.0, zt + 2.6, rng, proud=(0.1, 0.4), seg=(3.0, 4.0), width=(2.4, 3.2)), horned_spire(0, yc, zt + 2.99, 6.6, 27.0, over=1.0)]
    m = D(U([body] + ribs + drum), hollow)
    m = U([m, lip])
    # ribs on the underside, seen when the roof is lifted
    zi = HW + 0.8 + (ix - 3.0) * 1.03
    inner = [Manifold.batch_hull([ball(sx * (ix - 2.4), yc + sy * (iy - 2.4), HW + 1.4, 1.1, seg=12), ball(sx * 1.2, yc + sy * 1.2, zi - 0.6, 1.1, seg=12)]) for sx in (-1, 1) for sy in (-1, 1)]
    return U([m] + inner) ^ box(-37.9, 37.9, -37.9, 37.9, 0, 300)


@make_room(("hall", "throne"), ("hall", "roof"), ("roof", "throne"))
def throne_hall(seed=232):
    """Archdevil's Throne Hall (#232), 3x3. See the module docstring."""
    rng = np.random.default_rng(seed)
    yc = (HY0 + HY1) / 2
    ix, iy0, iy1 = HX - T, HY0 + T, HY1 - T
    plate = basalt_plate(3, 3, rng, skip=rect(-HX, HX, HY0, HY1), size=4.2, cracks=[jag((-36, -36.0), (-12, -35.4), rng, 9, 0.6), jag((12, -35.4), (36, -36.0), rng, 9, 0.6)])
    shell = D(box(-HX, HX, HY0, HY1, 0, HW), [box(-ix, ix, iy0, iy1, FZ - 0.45, HW + 1)])
    # wall faces, outside and inside
    dx, dy = 2 * HX, HY1 - HY0
    tex = [basalt_face(dx - 0.6, PH, HW - 0.5, rng, proud=(0.1, 0.6)).translate((0, HY0, 0)), turn(basalt_face(dx - 0.6, PH, HW - 0.5, rng, proud=(0.1, 0.6)).translate((0, -HY1, 0)), 0, 0, 180)]
    tex += [turn(basalt_face(dy - 0.6, PH, HW - 0.5, rng, proud=(0.1, 0.6)).translate((s * yc, -HX, 0)), 0, 0, 90 * s) for s in (-1, 1)]
    tex += [basalt_face(2 * ix - 0.6, FZ, HW - 3.6, rng, proud=(0.08, 0.35)).mirror((0, 1, 0)).translate((0, iy0, 0)), basalt_face(2 * ix - 0.6, FZ, HW - 3.6, rng, proud=(0.08, 0.35)).translate((0, iy1, 0))]
    tex += [turn(basalt_face(iy1 - iy0 - 0.6, FZ, HW - 3.6, rng, proud=(0.08, 0.35)).translate((s * yc, ix, 0)), 0, 0, -90 * s) for s in (-1, 1)]
    # openings
    fr, cu = [], []
    dw, dh = 16.0, 32.0
    door, dcut = fanged_arch(dw, dh, -37.0, HY0 + 0.6, z0=FZ, teeth=((20, 3.6), (33, 6.4), (45, 4.0), (54, 2.6)), rings=(1.6, 3.2, 4.6))
    dcut = pointed_shape(0, FZ, dw, dh, -45, iy0 + 1)
    bars = []
    mb = fdm_pick(0.9, 1.1)

    def window(u, a, off, z0, w, h):
        """Barred pointed window in the wall whose outer face lies `off` from the axis on side a."""
        fr.append(turn(U([pointed_shape(u, z0, w, h, -off - 0.9, -off + 0.3, grow=1.5), hull([(u + s * q, y, z) for s in (-1, 1) for q, y, z in ((w / 2 + 2.0, -off - 1.4, z0 - 1.2), (w / 2 + 2.0, -off - 1.4, z0 + 0.1), (w / 2 + 2.0, -off + 1, z0 + 0.1), (w / 2 + 1.0, -off, z0 - 3.2))])]), 0, 0, a))
        cu.append(turn(pointed_shape(u, z0, w, h, -off - 4, -off + T + 1.2), 0, 0, a))
        bars.append(turn(U([box(u - mb / 2, u + mb / 2, -off + 0.7, -off + 1.7, z0 - 0.3, z0 + h), box(u - w / 2 - 0.3, u + w / 2 + 0.3, -off + 0.7, -off + 1.7, z0 + h * 0.4 - mb / 2, z0 + h * 0.4 + mb / 2)]) ^ pointed_shape(u, z0 - 0.3, w, h + 0.5, -off - 1, -off + 3, grow=0.3), 0, 0, a))
    for s in (-1, 1):
        for y in (-20.4, 1.3, 23.0):
            window(s * y, 90 * s, HX, 13.0, 6.0, 20.0)
        window(s * 24.0, 0, -HY0, 13.0, 5.0, 18.0)
        window(s * 21.0, 180, HY1, 15.0, 5.0, 18.0)
    hall = D(U([plate, shell] + tex + fr), cu + [dcut])
    # floor with the lava channels, and the round dais
    ch = [rect(*sorted((s * LX0, s * LX1)), iy0 + 1.4, iy1 - 0.4) for s in (-1, 1)]
    chan = ch[0] + ch[1]
    fl = rect(-ix, ix, iy0, iy1)
    hall = U([D(U([hall, pave(fl - chan, FZ, rng, 5.0)]), [extrude(chan, 1.2, FZ + 2)]), lava_pool(chan, FZ - 2.0, rng, 0.9) ^ extrude(chan.offset(0.05), 0, FZ + 0.5)])
    hall = U([hall] + [box(*sorted((s * (LX1 - 0.1), s * (LX1 + 1.0))), iy0 + 0.8, iy1, FZ - 0.5, FZ + 0.9) for s in (-1, 1)] + [box(*sorted((s * (LX0 - 1.0), s * LX0)), iy0 + 0.8, DC - 10, FZ - 0.5, FZ + 0.9) for s in (-1, 1)])     # kerbs
    kx = LX0 - 0.3
    disc = lambda r: (CrossSection.circle(r, config.seg(128)).translate((0, DC)) + rect(-r, r, DC, 60)) ^ rect(-kx, kx, -60, iy1 + 0.1)
    dais = [extrude(disc(DR + 2.6 * (2 - i)), FZ - 0.4, FZ + 1.7 * (i + 1) - (0.45 if i == 2 else 0)) for i in range(3)]
    ring = CrossSection.circle(13.6, config.seg(96)).translate((0, 5.0))
    top = [pave(disc(DR - 0.3) - ring, DZ - 0.25, rng, 5.0), extrude(ring.offset(-0.4), DZ - 0.6, DZ - 0.05)]
    flat = lambda m, z: m.rotate((-90, 0, 0)).translate((0, 5.0, z))           # face-local relief laid on the floor
    seal = [flat(mark(0, 12.0, -1, 1, w=1.5), DZ + 0.3)]
    ray = [crack(jag((13.9 * math.sin(a), 5.0 - 13.9 * math.cos(a)), (24.0 * math.sin(a), 5.0 - 21.5 * math.cos(a)), rng, 5, 0.8), DZ) for a in np.radians((-70, -25, 25, 70))]
    hall = U([hall, D(U(dais + top), seal + ray)] + bars)
    # the door: surround, step, horned skull over the apex, chains to ring bolts, spikes and marks
    deco = [door - box(-HX, HX, iy0 + 0.01, 0, 0, 99), hull([(s * q, y, z) for s in (-1, 1) for q, y, z in ((11.5, -37.7, PH - 0.5), (11.5, -37.7, PH + 0.6), (10.5, HY0 + 1, PH + 0.6), (10.5, HY0 + 1, PH - 0.5))]), box(-dw / 2 - 0.2, dw / 2 + 0.2, -36.6, HY0 + T, PH - 0.5, FZ)]
    deco += [skull(0, -34.4, FZ + dh + 1.6, 2.7)]
    for s in (-1, 1):
        deco += [ring_bolt(s * 32.6, HY0 + 0.1, 40.0), chain((s * 10.4, -35.2, 32.0), (s * 32.6, HY0 - 1.0, 38.6), 4.2, 1.35)]
        deco += [claw_buttress(27.0, 3.6, 4.6).translate((s * 33.2, HY0, 0)), claw_buttress(27.0, 3.6, 4.6).translate((s * 14.8, HY0, 0))]
        deco += [mark(k, 2.6, HY0 - 1.2, HY0 + 0.3).translate((s * 24.0, 0, 8.2)) for k in (1,)]
        deco += [turn(claw_buttress(30.0, 1.85, 4.8).translate((s * y, -HX, 0)), 0, 0, 90 * s) for y in (-31.0, -9.6, 12.2, 33.6)]
        deco += [turn(mark(k, 2.7, -HX - 1.2, -HX + 0.3).translate((s * y, 0, z)), 0, 0, 90 * s) for k, y, z in ((3, -20.4, 38.4), (2, 1.3, 38.4), (3, 23.0, 38.4))]
        deco += [turn(claw_buttress(30.0, 1.85, 4.8).translate((s * x, -HY1, 0)), 0, 0, 180) for x in (33.2, 12.6)]
        deco += [turn(U([spike((s * 27.6, -HY1 + 0.3, 14.0), (s * 27.6, -HY1 - 1.7, 23.0), 1.0), mark(1, 2.7, -HY1 - 1.2, -HY1 + 0.3).translate((s * 21.0, 0, 38.0))]), 0, 0, 180)]
        deco += [columns(s * 36.2, -36.2, PH, rng, 3, 5.0, 0.9)]
    deco += [turn(mark(2, 7.6, -HY1 - 1.6, -HY1 + 0.3), 0, 0, 180).translate((0, 0, 27.0)), turn(chain((-10.2, -HY1 - 1.0, 17.5), (10.2, -HY1 - 1.0, 17.5), 4.0, 1.35), 0, 0, 180)]
    deco += [turn(ring_bolt(s * 10.4, -HY1 + 0.1, 19.0), 0, 0, 180) for s in (-1, 1)]
    # inside: claw columns with chains, fires by the door, banners and a great mark behind the throne
    ins = []
    for s in (-1, 1):
        ins += [_claw_column(s, y) for y in (-28.4, -9.6, 12.2, 31.0)]
        ins += [chain((s * 30.4, a, FZ + 24.0), (s * 30.4, b, FZ + 24.0), 4.0, 1.3) for a, b in ((-28.4, -9.6), (-9.6, 12.2), (12.2, 31.0))]
        ins += [brazier(s * 20.6, -25.8, FZ, rng, 9.0, 3.0, 7.5)]
    ins += [mark(3, 5.4, iy1 - 1.2, iy1 + 0.3).translate((s * 11.8, 0, 30.0)) for s in (-1, 1)]
    ins += [sinew([(s * 7.0, iy1 - 0.2, HW - 3.6), (s * 5.4, iy1 - 0.4, 32.0), (s * 6.8, iy1 - 0.4, 22.0), (s * 5.8, iy1 - 0.2, DZ - 0.3)], 0.9, 4) for s in (-1, 1)]
    hall = U([hall] + deco + ins) ^ box(-37.9, 37.9, -37.9, 37.9, 0, HW)
    return {"hall": hall, "throne": _throne(), "roof": _hall_roof(rng)}


throne_hall.open_view = (("roof",), ("roof", "throne"))


HELL_CITADEL = {
    "hell_gatehouse": ("Fanged Gatehouse", (3, 2), gatehouse),
    "hell_throne_hall": ("Archdevil's Throne Hall", (3, 3), throne_hall),
    "hell_wall": ("Citadel Wall, straight", (2, 1), wall_straight),
    "hell_wall_corner": ("Citadel Wall, corner", (1, 1), wall_corner),
    "hell_wall_tower": ("Citadel Wall, tower", (1, 1), wall_tower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/hell_citadel.py",
#  "items": [
#   {"id": "village:hell_gatehouse", "name": "Fanged Gatehouse", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_gatehouse.jpg", "function": "gatehouse",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_throne_hall", "name": "Archdevil's Throne Hall", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/hell_throne_hall.jpg", "function": "throne_hall",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_wall", "name": "Citadel Wall, straight", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/hell_wall.jpg", "function": "wall_straight",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_wall_corner", "name": "Citadel Wall, corner", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/hell_wall_corner.jpg", "function": "wall_corner",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_wall_tower", "name": "Citadel Wall, tower", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/hell_wall_tower.jpg", "function": "wall_tower",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}}
#  ]}
# ///

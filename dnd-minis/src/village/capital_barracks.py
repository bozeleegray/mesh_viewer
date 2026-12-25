"""Royal Capital (#209): City Barracks (`capital_barracks`, #220).

A garrison barracks with its drill yard, 3x2 squares, two prints:

    barracks - flagstone plate (76.2 x 50.8 mm). On the left, a dressed-ashlar barracks block
               (48 x 40 mm, 38 mm high) with an arched, iron-bound entrance (plank leaf standing
               open), a wall-mounted weapon rack of spears and round shields left of the door, a
               free-standing sword rack on the apron in front of the open leaf, and a crested banner
               over the rack. Barred windows on the back and sides; a side doorway opens onto the
               yard. Inside, the bunk room: three two-tier bunks along the back wall (mattresses,
               pillows, folded blankets, the upper berths carried on 45-degree back boards), a
               footlocker before each bunk, a stone hearth with a mantel on the left wall, and a
               mess table between two benches.
               On the right, the drill yard: a sanded yard behind an L-shaped run of dressed-stone
               drill-yard wall (back and right, chamfered coping, a capped gate pier at the open
               end), a straw practice dummy on a post with raised arms, a plain pell post, and an
               archery butt with target rings on a raking back leg.
    roof     - removable 40-degree slate gable roof with stone gables and a chimney over the hearth,
               on the kit's locating lip.

Frame: front = -Y, z up; everything inside 76.2 x 50.8 mm.
"""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_trim import ashlar, banner
from village.mtn_gatehouse import face_xf, flag_joints
from village.vkit import CLEAR, FLOOR, T, D, U, box, cyl, cyl_y, floor_flags, gable_roof, on_face, rod
from village.vkit_masonry import masonry_walls

G = 25.4
HX, HY = 1.5 * G, G          # plate half extents (38.1 x 25.4)
ZG = 2.0
W, Dp, HW = 48.0, 40.0, 38.0
BX, DY = -12.0, 2.0          # barracks block centre
X0, X1 = BX - W / 2, BX + W / 2              # -36 .. 12
YF, YB = DY - Dp / 2, DY + Dp / 2            # -18 .. 22
XI0, XI1 = X0 + T, X1 - T                    # inner x -33.6 .. 9.6
YI0, YI1 = YF + T, YB - T                    # inner y -15.6 .. 19.6
ZW = 16.0                                    # yard wall top (under the coping)
RW0, RW1 = HX - 1.0 - T, HX - 1.0            # right yard wall x range
RWY0 = -12.0                                 # front end of the right yard wall


def place(m):
    """Face-local building part -> world (the block is centred at (BX, DY))."""
    return m.translate((BX, DY, 0))


# ------------------------------------------------------------------ bunk room
def bunk(x0, x1, rng):
    """Two-tier bunk against the back wall: a lower bed on a box frame, four corner posts, an upper
    berth whose underside is a 45-degree back board into the wall, mattresses, pillows and a folded
    blanket at each foot."""
    y0, y1 = YI1 - 6.0, YI1 + 0.01
    pr = fdm_pick(0.6, 0.6)
    parts = [box(x0, x1, y0, y1, FLOOR - 0.01, FLOOR + 3.0)]                        # lower frame
    parts.append(box(x0 + 0.6, x1 - 0.6, y0 + 0.5, y1, FLOOR + 2.99, FLOOR + 4.2))   # mattress
    zu = FLOOR + 12.0
    parts.append(box(x0, x1, y0, y1, zu, zu + 1.4))                                   # upper frame
    parts.append(Manifold.batch_hull([box(x0, x1, y0, y1, zu, zu + 0.01),             # 45-degree back board
                                      box(x0, x1, y1 - 0.01, y1, zu - 6.0, zu - 5.99)]))
    parts.append(box(x0 + 0.6, x1 - 0.6, y0 + 0.5, y1, zu + 1.39, zu + 2.6))          # upper mattress
    for xp in (x0, x1 - 2 * pr):                                                      # corner posts
        for yp in (y0, y1 - 2 * pr - 0.01):
            parts.append(box(xp, xp + 2 * pr, yp, yp + 2 * pr, FLOOR - 0.01, zu + 5.0))
    # end rails on the upper berth
    for xp in (x0, x1 - 2 * pr):
        parts.append(box(xp, xp + 2 * pr, y0, y1, zu + 3.6, zu + 3.6 + fdm_pick(0.8, 1.2)))
    for z in (FLOOR + 4.2, zu + 2.6):
        # pillow at the head (left end), blanket folded across the foot (right end)
        parts.append(Manifold.batch_hull([box(x0 + 1.2, x0 + 3.8, y0 + 1.2, y1 - 0.8, z - 0.01, z),
                                          box(x0 + 1.6, x0 + 3.4, y0 + 1.6, y1 - 1.2, z + 0.9, z + 1.0)]))
        parts.append(box(x1 - 4.2, x1 - 1.0, y0 + 0.3, y1 - 0.3, z - 0.01, z + fdm_pick(0.7, 1.1)))
    # footlocker before the bunk: lid band and a hasp
    lx = (x0 + x1) / 2
    lk = box(lx - 3.2, lx + 3.2, y0 - 3.4, y0 - 0.4, FLOOR - 0.01, FLOOR + 3.0)
    lk = U([lk, box(lx - 3.4, lx + 3.4, y0 - 3.6, y0 - 0.2, FLOOR + 2.2, FLOOR + 3.0),
            box(lx - 0.6, lx + 0.6, y0 - 3.4 - fdm_pick(0.5, 1.0), y0 - 3.3, FLOOR + 1.0, FLOOR + 2.6)])
    parts.append(lk)
    return U(parts)


def hearth():
    """Stone hearth on the left wall with an arched firebox, a mantel on a 45-degree corbel and a
    raised hearth stone."""
    y0, y1 = 3.0, 13.0
    xa, xb = XI0 - 0.01, XI0 + 3.2
    ch = box(xa, xb, y0, y1, FLOOR - 0.01, 24.0)
    fb = U([box(xa + 1.0, xb + 1, y0 + 2.0, y1 - 2.0, FLOOR + 0.8, FLOOR + 6.0),
            cyl(0, 0, 0, 3.0, 4.0).rotate((0, 90, 0)).translate((xa + 1.0, (y0 + y1) / 2, FLOOR + 6.0))])
    ch = D(ch, [fb])
    mant = Manifold.batch_hull([box(xb - 0.01, xb + 1.4, y0 - 0.6, y1 + 0.6, 13.6, 14.6),
                                box(xb - 0.01, xb, y0 - 0.6, y1 + 0.6, 12.2, 12.21)])
    stone = box(xb - 0.01, xb + 3.0, y0 + 1.0, y1 - 1.0, FLOOR - 0.01, FLOOR + 0.8)
    logs = U([cyl(0, 0, 0, 0.9, 5.0).rotate((90, 0, 0)).translate((xa + 2.4, (y0 + y1) / 2 + 2.5, FLOOR + 1.7)),
              cyl(0, 0, 0, 0.9, 5.0).rotate((90, 0, 0)).translate((xa + 3.6, (y0 + y1) / 2 + 2.5, FLOOR + 1.7))])
    return U([ch, mant, stone, logs])


def mess_table():
    x0, x1, y0, y1 = -29.0, -17.0, -5.0, -1.0
    top = box(x0, x1, y0, y1, FLOOR + 6.2, FLOOR + 6.2 + fdm_pick(0.8, 1.2))
    legs = [Manifold.batch_hull([box(x - 0.6, x + 0.6, y0 + 0.6, y1 - 0.6, FLOOR - 0.01, FLOOR),
                                 box(x - 0.6, x + 0.6, y0 + 0.2, y1 - 0.2, FLOOR + 6.2, FLOOR + 6.21)]) for x in (x0 + 1.4, x1 - 1.4)]
    benches = [box(x0 + 0.5, x1 - 0.5, y - 0.9, y + 0.9, FLOOR - 0.01, FLOOR + 3.8) for y in (y0 - 2.4, y1 + 2.4)]
    mugs = [cyl(x, (y0 + y1) / 2 + dy, FLOOR + 6.99, 0.7, 1.4, 16) for x, dy in ((-26.0, -0.8), (-22.5, 0.9), (-19.5, -0.6))]
    return U([top] + legs + benches + mugs)


# ------------------------------------------------------------------ weapon racks (by the entrance)
def spear(x, y, z0, z1):
    r = fdm_pick(0.45, 0.55)
    head = Manifold.cylinder(2.4, r + 0.5, 0.0, 12).translate((x, y, z1))
    return U([cyl(x, y, z0, r, z1 - z0 + 0.01, 12), head])


def wall_rack(u0, u1):
    """Wall-mounted weapon rack, face-local on the front face: two posts, two rails, four spears
    standing on a foot rail and two round shields hung on the wall between them."""
    yo = -2.6
    parts = [box(u, u + 1.2, yo - 0.6, 0.3, ZG - 0.01, 21.0) for u in (u0, u1 - 1.2)]
    parts += [box(u0, u1, yo - 0.6, 0.3, z, z + 1.2) for z in (7.0, 18.0)]
    parts.append(box(u0, u1, yo - 0.9, 0.3, ZG - 0.01, ZG + 1.4))                    # foot rail
    for u in np.linspace(u0 + 2.4, u1 - 2.4, 4):
        parts.append(spear(u, yo + 0.2, ZG + 1.3, 22.0))
    # round shields hung above the foot rail, behind the spears (bosses toward the viewer)
    for uc in ((u0 + u1) / 2 - 3.0, (u0 + u1) / 2 + 3.0):
        sh = cyl_y(uc, 11.5, 2.8, -1.0, 0.3, 32)
        sh = U([sh, cyl_y(uc, 11.5, 0.9, -1.6, -0.9, 16)])
        parts.append(sh)
    return U(parts)


def sword_rack(x0, x1, y0, y1):
    """Free-standing sword rack: a sill on two trestle feet, a notched top rail on two posts and
    four swords standing point-down in the sill."""
    yc = (y0 + y1) / 2
    parts = [box(x0, x1, yc - 1.0, yc + 1.0, ZG - 0.01, ZG + 1.6)]
    for x in (x0, x1 - 1.2):
        parts.append(Manifold.batch_hull([box(x, x + 1.2, y0, y1, ZG - 0.01, ZG + 0.4),
                                          box(x, x + 1.2, yc - 0.6, yc + 0.6, ZG + 2.0, ZG + 2.01)]))
        parts.append(box(x, x + 1.2, yc - 0.6, yc + 0.6, ZG - 0.01, ZG + 13.0))
    rail = box(x0, x1, yc - 0.7, yc + 0.7, ZG + 11.0, ZG + 12.2)
    parts.append(rail)
    bt = fdm_pick(0.6, 1.0)
    g2 = fdm_pick(0.45, 0.6)
    for x in np.linspace(x0 + 2.4, x1 - 2.4, 4):
        parts += [box(x - 0.6, x + 0.6, yc - bt / 2, yc + bt / 2, ZG + 1.5, ZG + 12.0),     # blade
                  box(x - 1.6, x + 1.6, yc - 0.5, yc + 0.5, ZG + 12.0, ZG + 12.8),          # cross guard
                  box(x - g2, x + g2, yc - g2, yc + g2, ZG + 12.7, ZG + 15.0),      # grip
                  Manifold.sphere(0.75, 16).translate((x, yc, ZG + 15.4))]                   # pommel
    return U(parts)


# ------------------------------------------------------------------ drill yard
def coping(x0, x1, y0, y1, z):
    """Chamfered coping on a wall top: 45-degree flare 0.6 mm each side, then a ridged cap."""
    o = 0.6
    return U([Manifold.batch_hull([box(x0, x1, y0, y1, z - 0.01, z), box(x0 - o, x1 + o, y0 - o, y1 + o, z + o, z + o + 0.01)]),
              box(x0 - o, x1 + o, y0 - o, y1 + o, z + o, z + 1.4),
              Manifold.batch_hull([box(x0 - o, x1 + o, y0 - o, y1 + o, z + 1.39, z + 1.4),
                                   box(x0, x1, (y0 + y1) / 2 - 0.3, (y0 + y1) / 2 + 0.3, z + 2.2, z + 2.21)]
                                  if (x1 - x0) > (y1 - y0) else
                                  [box(x0 - o, x1 + o, y0 - o, y1 + o, z + 1.39, z + 1.4),
                                   box((x0 + x1) / 2 - 0.3, (x0 + x1) / 2 + 0.3, y0, y1, z + 2.2, z + 2.21)])])


def yard_walls(rng):
    """L-shaped drill-yard wall: a back run from the barracks to the plate corner and a right run
    to a capped gate pier, dressed ashlar on both faces."""
    bx0, bx1, by0, by1 = X1 - 0.5, RW1, YI1, YB       # back run
    rx0, rx1, ry0, ry1 = RW0, RW1, RWY0, YB           # right run
    parts = [box(bx0, bx1, by0, by1, ZG - 0.01, ZG + ZW), box(rx0, rx1, ry0, ry1, ZG - 0.01, ZG + ZW)]
    # ashlar on the faces (the back run's yard face, its outer face, both faces of the right run)
    parts.append(face_xf(ashlar(bx1 - X1, ZG + 0.2, ZG + ZW - 0.2, rng), "front", X1, bx1 - T, by0, by1))
    parts.append(face_xf(ashlar(bx1 - X1, ZG + 0.2, ZG + ZW - 0.2, rng), "back", X1, bx1, by0, by1))
    parts.append(face_xf(ashlar(ry1 - ry0 - T, ZG + 0.2, ZG + ZW - 0.2, rng), "left", rx0, rx1, ry0, ry1 - T))
    parts.append(face_xf(ashlar(ry1 - ry0, ZG + 0.2, ZG + ZW - 0.2, rng), "right", rx0, rx1, ry0, ry1))
    zc = ZG + ZW
    parts += [coping(bx0 + 0.6, bx1 - 0.6, by0, by1, zc), coping(rx0, rx1, ry0 + 0.6, ry1 - 0.6, zc)]
    # gate pier at the open end: a square shaft, a 45-degree cap and a ball finial
    px0, px1, py0, py1 = rx0 - 0.8, rx1, ry0 - 3.6, ry0 + 0.4
    pier = box(px0, px1, py0, py1, ZG - 0.01, zc + 3.0)
    pc = Manifold.batch_hull([box(px0 - 0.5, px1 + 0.5 - 0.5, py0 - 0.5, py1 + 0.5, zc + 3.0, zc + 3.8),
                              box((px0 + px1) / 2 - 0.2, (px0 + px1) / 2 + 0.2, (py0 + py1) / 2 - 0.2, (py0 + py1) / 2 + 0.2, zc + 6.0, zc + 6.01)])
    ball = Manifold.sphere(1.3, 24).translate(((px0 + px1) / 2, (py0 + py1) / 2, zc + 6.8))
    parts += [pier, box(px0 - 0.5, px1, py0 - 0.5, py1 + 0.5, zc + 2.2, zc + 3.01), pc, ball]
    return U(parts)


def practice_dummy(x, y):
    """#1051: straw practice dummy: a post on a cross foot; a straw-sack torso (a hull of a waist, a
    chest and shoulders) bound with two cords; a shoulder bar carrying a stuffed straw arm on each side,
    the left one strapped to a round wooden shield with a boss; a sacking head tied off at the neck."""
    pr = 0.9
    parts = [cyl(x, y, ZG - 0.01, pr, 21.0, 24)]
    for a in (0, 90):
        parts.append(Manifold.batch_hull([box(-3.5, 3.5, -0.7, 0.7, ZG - 0.01, ZG + 0.6),
                                          box(-1.0, 1.0, -0.6, 0.6, ZG + 2.0, ZG + 2.01)]).rotate((0, 0, a)).translate((x, y, 0)))
    torso = Manifold.batch_hull([Manifold.sphere(1.0, 24).scale((1.8, 1.5, 1.0)).translate((x, y, ZG + 9.6)),
                                 Manifold.sphere(1.0, 24).scale((2.6, 1.9, 1.6)).translate((x, y, ZG + 13.6)),
                                 Manifold.sphere(1.0, 24).scale((3.0, 1.7, 1.0)).translate((x, y, ZG + 16.2))])
    cords = [Manifold.sphere(1.0, 24).scale((2.5 + 0.3 * k, 2.1, fdm_pick(0.35, 0.55))).translate((x, y, z))
             for k, z in enumerate((ZG + 11.2, ZG + 14.6))]
    zs = ZG + 16.4
    bar = box(x - 4.2, x + 4.2, y - 0.6, y + 0.6, zs - 0.6, zs + 0.6)
    arms = [Manifold.batch_hull([Manifold.sphere(1.0, 16).translate((x + sx * 3.9, y, zs)),
                                 Manifold.sphere(0.8, 16).translate((x + sx * 5.6, y - 0.6, zs - 4.6))]) for sx in (-1, 1)]
    sh = cyl_y(x - 5.8, zs - 3.6, 2.6, y - 1.9, y - 1.9 + fdm_pick(0.7, 1.1), 32)
    boss = Manifold.sphere(0.8, 16).scale((1, 0.6, 1)).translate((x - 5.8, y - 1.9, zs - 3.6))
    strap = box(x - 6.4, x - 5.2, y - 1.3, y - 0.2, zs - 4.4, zs - 2.8)
    neck = cyl(x, y, zs + 0.5, 0.9, 1.0, 16)
    tie = cyl(x, y, zs + 1.3, 1.2, fdm_pick(0.5, 0.8), 16)
    head = Manifold.sphere(1.0, 32).scale((1.9, 1.7, 2.1)).translate((x, y, zs + 3.6))
    tuft = cyl(x, y, zs + 5.5, 0.5, 1.2, 12, r2=0.9)
    return U(parts + [torso, bar, sh, boss, strap, neck, tie, head] + ([] if config.FDM else [tuft]) + cords + arms)


def water_trough(x0, x1, y0, y1):
    """#1051: a plank water trough on two trestles against the yard wall, water a little below the rim."""
    wt = fdm_pick(0.8, 1.2)
    t = box(x0, x1, y0, y1, ZG + 2.6, ZG + 6.0) - box(x0 + wt, x1 - wt, y0 + wt, y1 - wt, ZG + 2.6 + wt, ZG + 7)
    water = box(x0 + wt - 0.01, x1 - wt + 0.01, y0 + wt - 0.01, y1 - wt + 0.01, ZG + 2.6 + wt - 0.01, ZG + 5.2)
    legs = [box(x0 + 0.2, x1 - 0.2, y - 0.6, y + 0.6, ZG - 0.01, ZG + 2.61) for y in (y0 + 1.2, y1 - 1.2)]
    bucket = cyl(x0 - 2.2, y0 + 2.0, ZG - 0.01, 1.3, 2.8, 20, r2=1.6) - cyl(x0 - 2.2, y0 + 2.0, ZG + 1.0, fdm_pick(1.1, 0.8), 3, 20)
    return U([t, water, bucket] + legs)


def weapon_stand(x, y):
    """#1051: a stand of practice weapons: a base board with a rail on two posts, two wooden swords and
    two quarterstaves upright in it."""
    parts = [box(x - 3.6, x + 3.6, y - 1.2, y + 1.2, ZG - 0.01, ZG + 1.0)]
    parts += [box(xx - 0.6, xx + 0.6, y - 0.6, y + 0.6, ZG + 0.9, ZG + 9.0) for xx in (x - 3.0, x + 3.0)]
    parts.append(box(x - 3.6, x + 3.6, y - 0.6, y + 0.6, ZG + 8.0, ZG + 8.0 + fdm_pick(0.8, 1.2)))
    rs = fdm_pick(0.45, 0.6)
    for xx in (x - 1.6, x + 1.6):                            # quarterstaves
        parts.append(cyl(xx, y, ZG + 0.9, rs, 14.0, 12))
    for xx in ((x - 0.5, x + 0.5) if not config.FDM else (x,)):   # wooden swords, hilt up, with a guard (one in FDM)
        parts.append(box(xx - fdm_pick(0.35, 0.5), xx + fdm_pick(0.35, 0.5), y - 0.6, y + 0.6, ZG + 0.9, ZG + 10.5))
        parts.append(box(xx - fdm_pick(0.2, 0.5), xx + fdm_pick(0.2, 0.5), y - 1.3, y + 1.3, ZG + 10.4, ZG + 10.4 + fdm_pick(0.6, 1.0)))
        parts.append(cyl(xx, y, ZG + 10.9, fdm_pick(0.4, 0.55), 2.2, 12))
    return U(parts)


def armour_stand(x, y):
    """#1051: an armour stand: a post on a cross foot with a shoulder bar carrying a breastplate, a
    helmet on top and a sword belt hung from one end."""
    parts = [cyl(x, y, FLOOR - 0.01, 0.6, 16.6, 16)]
    for a in (0, 90):
        fw_ = fdm_pick(0.5, 0.65)
        parts.append(box(-2.2, 2.2, -fw_, fw_, FLOOR - 0.01, FLOOR + fdm_pick(0.7, 1.2)).rotate((0, 0, a)).translate((x, y, 0)))
    parts.append(box(x - 3.2, x + 3.2, y - 0.5, y + 0.5, FLOOR + 14.0, FLOOR + 15.0))
    plate = Manifold.batch_hull([Manifold.sphere(1.0, 20).scale((2.8, 1.6, 1.2)).translate((x, y, FLOOR + 13.4)),
                                 Manifold.sphere(1.0, 20).scale((2.2, 1.4, 1.0)).translate((x, y, FLOOR + 9.0))])
    helm = U([Manifold.sphere(1.8, 24).translate((x, y, FLOOR + 17.4)) ^ box(x - 3, x + 3, y - 3, y + 3, FLOOR + 16.0, FLOOR + 20),
              cyl(x, y, FLOOR + 16.0, 2.2, fdm_pick(0.5, 1.0), 24)])
    bw_ = fdm_pick(0.3, 0.55)
    belt = box(x + 2.9 - bw_, x + 2.9 + bw_, y - bw_ - 0.1, y + bw_ + 0.1, FLOOR + 6.0, FLOOR + 14.1)
    return U(parts + [plate, helm, belt])


def cloak_pegs(x0, x1, y, z):
    """#1051: a peg rail on the inside of the front wall with two cloaks hanging flat against it."""
    st = fdm_pick(1.0, 1.2)
    parts = [box(x0, x1, y - 0.01, y + st, z, z + 1.2)]
    for xp in (x0 + 2.0, x1 - 2.0):
        parts.append(cyl_y(xp, z + 0.6, 0.5, y + st - 0.1, y + st + 1.4, 10))
        parts.append(Manifold.batch_hull([box(xp - 1.0, xp + 1.0, y - 0.01, y + 1.0, z - 0.6, z + 0.6),
                                          box(xp - 2.0, xp + 2.0, y - 0.01, y + fdm_pick(0.9, 1.2), z - 12.0, z - 11.0)]))
    return U(parts)


def pell(x, y, rng):
    """Plain pell: a squared post with sword notches, set in a square footing stone."""
    parts = [box(x - 2.4, x + 2.4, y - 2.4, y + 2.4, ZG - 0.01, ZG + 1.2),
             box(x - 1.3, x + 1.3, y - 1.3, y + 1.3, ZG - 0.01, ZG + 15.0)]
    post = U(parts)
    gw = fdm_pick(0.35, 0.6)
    nicks = [box(x - 2.0, x + 2.0, y - 2.0, y - 1.0, z, z + gw).rotate((0, 0, 0)) for z in rng.uniform(ZG + 5, ZG + 13, 4)]
    nicks += [box(x - 2.0, x - 1.0, y - 2.0, y + 2.0, z, z + gw) for z in rng.uniform(ZG + 5, ZG + 13, 3)]
    cap = Manifold.batch_hull([box(x - 1.3, x + 1.3, y - 1.3, y + 1.3, ZG + 14.99, ZG + 15.0),
                               box(x - 0.2, x + 0.2, y - 0.2, y + 0.2, ZG + 16.2, ZG + 16.21)])
    return U([D(post, nicks), cap])


def archery_butt(x, y_face):
    """Straw archery butt standing on its rim: a disc with three target rings and a bull, a binding
    band round the rim and a raking back leg."""
    r, th = 5.4, 2.4
    zc = ZG + r - 0.4
    disc = cyl_y(x, zc, r, y_face, y_face + th, 48)
    gw = fdm_pick(0.35, 0.6)
    rings = [cyl_y(x, zc, rr + gw / 2, y_face - 1, y_face + 0.3, 48) - cyl_y(x, zc, rr - gw / 2, y_face - 2, y_face + 1, 48)
             for rr in (1.4, 2.8, 4.1)]
    disc = D(disc, rings)
    bull = cyl_y(x, zc, 0.8, y_face - 0.3, y_face + 0.1, 24)
    bh = fdm_pick(0.4, 0.6)
    band = cyl_y(x, zc, r + 0.3, y_face + th / 2 - bh, y_face + th / 2 + bh, 48) - cyl_y(x, zc, r - 0.1, y_face, y_face + th, 48)
    leg = rod((x, y_face + th - 0.4, zc + 2.0), (x, y_face + th + 5.0, ZG + 0.3), fdm_pick(0.7, 0.8), 16)
    foot = box(x - 1.2, x + 1.2, y_face + th + 3.8, y_face + th + 6.2, ZG - 0.01, ZG + 0.8)
    return U([disc, bull, band, leg, foot])


# ------------------------------------------------------------------ assembly
def barracks(seed=220):
    rng = np.random.default_rng(seed)
    door = {"kind": "arch_door", "u": 0.0, "z0": FLOOR, "w": 12.0, "h": 30.0, "leaf": "right"}
    win_b = [{"kind": "window", "u": u, "z0": 23.0, "w": 4.6, "h": 6.0} for u in (-14.0, 0.0, 14.0)]
    win_l = [{"kind": "window", "u": 9.0, "z0": 18.0, "w": 4.6, "h": 7.0}]
    side_door = {"kind": "door", "u": -6.0, "z0": FLOOR, "w": 10.0, "h": 29.0}
    win_r = [{"kind": "window", "u": 10.0, "z0": 21.0, "w": 4.6, "h": 6.0}]
    faces = {"front": [door], "back": win_b, "left": win_l, "right": [side_door] + win_r}
    body = place(masonry_walls(W, Dp, HW, faces, "ashlar", rng))
    plate = Manifold.batch_hull([box(-HX, HX, -HY, HY, 0, ZG - 0.6), box(-HX + 0.6, HX - 0.6, -HY + 0.6, HY - 0.6, ZG - 0.01, ZG)])
    yard = box(X1, RW0, RWY0 - 4.0, YI1, -1, 10)                     # sanded yard: no flag joints
    plate = D(plate, flag_joints(-HX + 0.8, HX - 0.8, -HY + 0.8, HY - 0.8, ZG, rng, size=5.0,
                                 skip=[box(X0 - 0.3, X1 + 0.3, YF - 0.3, HY, -1, 10), yard]))
    shell = D(U([plate, body]), [place(floor_flags(W, Dp, FLOOR, rng, size=4.6))])
    parts = [shell]
    # sand stipple in the yard
    sr = fdm_pick(0.45, 0.6)
    n = 0 if config.FDM else 60              # sand stipple is resin-only
    for _ in range(n):
        x, y = rng.uniform(X1 + 1.5, RW0 - 1.5), rng.uniform(RWY0 - 3.0, YI1 - 1.5)
        parts.append(Manifold.sphere(sr, 10).translate((x, y, ZG - sr * 0.3)))
    # bunk room
    for x0, x1 in ((-32.8, -19.8), (-18.5, -5.5), (-4.2, 8.8)):
        parts.append(bunk(x0, x1, rng))
    parts += [hearth(), mess_table(), armour_stand(-29.0, -10.5), cloak_pegs(-32.8, -22.0, YI0, FLOOR + 20.0)]
    # weapon racks by the entrance, crested banner over the wall rack
    parts.append(place(on_face(wall_rack(-21.0, -9.0), "front", W, Dp)))
    parts.append(place(on_face(banner(-15.0, 35.0, 6.0, 11.0, p_face=fdm_pick(0.3, 0.35)), "front", W, Dp)))
    parts.append(sword_rack(-2.0, 8.0, YF - 6.0, YF - 3.0))
    # drill yard
    parts += [yard_walls(rng), practice_dummy(24.0, 2.0), pell(19.0, -6.0, rng), archery_butt(28.0, YI1 - 6.5),
              water_trough(RW0 - 3.2, RW0 + 0.01, -8.5, -1.0), weapon_stand(17.0, 15.0)]
    m = U(parts)
    hx = -W / 2 + T + CLEAR + 1.6 + 2.8                      # chimney over the hearth (roof-local)
    roof, _ = gable_roof(W, Dp, HW, np.random.default_rng(seed + 1), pitch=40, kind="slate", gable="stone",
                         chimney=(hx, 8.0 - DY, 5.0))
    # #1051: a garrison flag on a pole at the east gable apex, a swallow-tailed pennant
    zr = (roof ^ box(-1.0, 1.0, -0.3, 0.3, 0, 200)).bounding_box()[5]
    gx = W / 2 - 0.6
    ft = fdm_pick(0.7, 1.1)
    flag = [cyl(gx, 0, zr - 1.5, 0.9, 1.5, 16), cyl(gx, 0, zr - 0.1, fdm_pick(0.5, 0.65), 12.0, 12),
            Manifold.sphere(0.8, 12).translate((gx, 0, zr + 12.2)),
            Manifold.batch_hull([box(gx + 0.3, gx + 0.31, -ft / 2, ft / 2, zr + 7.4, zr + 11.4), box(gx + 6.0, gx + 6.01, -ft / 2, ft / 2, zr + 8.6, zr + 10.2)])]
    roof = U([roof] + flag)
    return {"barracks": m, "roof": place(roof)}


barracks.open_view = (("roof",),)
barracks.open_el = 62.0

CAPITAL_BARRACKS = {
    "capital_barracks": ("City Barracks", (3, 2), barracks),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_barracks.py",
#  "items": [
#   {"id": "village:capital_barracks", "name": "City Barracks", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_barracks.jpg", "function": "barracks",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///

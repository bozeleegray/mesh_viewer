"""Royal Capital (#209): Grand Inn (`capital_grand_inn`, #229).

A high-class coaching inn, 3x2 squares (76.2 x 50.8 mm), three prints:

    ground - flagstone plate and the dressed-ashlar ground storey (quoins), 64 x 35.6 mm, 38 mm to
             the wall top. A columned porch over the arched double door carries the balcony: two
             free-standing columns and two wall pilasters under a slab with a 45-degree cove, a
             turned-baluster balustrade with newel posts and ball finials, and two entrance steps.
             Large mullioned windows either side of the door; a carved signboard (a tankard in
             relief inside a moulded border, both faces) on a scrolled iron bracket at the right
             corner. Inside, the common room: flagstones, a fireplace on the left wall, two long
             tables with benches and tankards, a bar counter with a foot rail and three casks on
             cradles behind it, and a straight stair along the back wall climbing to the upper floor.
    upper  - the removable upper floor: ashlar storey on a floor slab with a locating lip, a French
             door onto the balcony under a carved crest board, mullioned windows, a moulded string
             course and cornice. Inside, floorboards, a stairwell with a railing over the stair head,
             a partition between two guest rooms, a bed and chest in each, a writing table and stool.
    roof   - removable 45-degree slate gable roof with stone gables, three gabled dormers on the
             street slope and a chimney over the fireplace.

Frame: front = -Y, z up; everything inside 76.2 x 50.8 mm.
"""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_houses import _dormer, bed, chest, cornice, cove, plate, stool, table
from village.capital_kit import ZG, ashlar_face
from village.capital_trim import crest
from village.coast_trade import _hanging_sign
from village.mtn_gatehouse import face_xf, flag_joints
from village.vkit import (FLOOR, T, D, U, box, cyl, cyl_x, cyl_y, floorboards, gable_roof, lip_frame,
                          opening_cut, opening_dress, prism, rod)
from village.vkit_fit import make_room
from village.vkit_arch import column
from village.vkit_masonry import masonry_walls

G = 25.4
HX, HY = 1.5 * G, G
W = 64.0
X0, X1 = -W / 2, W / 2
YF, YB = -12.6, 23.0
DP = YB - YF
YC = (YF + YB) / 2
XI0, XI1, YI0, YI1 = X0 + T, X1 - T, YF + T, YB - T
TZ1, TZ2 = 38.0, 66.0                    # ground and upper storey tops
YP = -22.4                               # porch / balcony front
PX = 11.0                                # porch half width


def win(kind, u, z0, w, h, **kw):
    o = {"kind": kind, "u": u, "z0": z0, "w": w, "h": h}
    o.update(kw)
    return o


def _clear(o):
    u, z0, w, h = o["u"], o["z0"], o["w"], o["h"]
    return box(u - w / 2 - 2.6, u + w / 2 + 2.6, -2, 1, z0 - 1.4, z0 + h + 2.6)


def _drop(tex, clears):
    """Drop every whole stone touching a clear zone (keeps the FDM minimum; see capital_houses.drop)."""
    bbs = [c.bounding_box() for c in clears]
    keep = []
    for p in tex.decompose():
        a = p.bounding_box()
        if not any(a[0] < b[3] and a[3] > b[0] and a[2] < b[5] and a[5] > b[2] for b in bbs):
            keep.append(p)
    return U(keep)


# ------------------------------------------------------------------ ground storey
GROUND_OPS = {
    "front": [win("arch_door", 0.0, ZG, 11.0, 31.0, leaf="both"),
              win("window", -21.0, ZG + 10.0, 9.0, 16.0), win("window", 21.0, ZG + 10.0, 9.0, 16.0)],
    "back": [win("window", -18.0, ZG + 14.0, 6.0, 11.0), win("door", 20.0, ZG, 9.0, 30.0)],
    "left": [win("window", -6.0, ZG + 14.0, 6.0, 11.0)],
    "right": [win("window", -8.0, ZG + 14.0, 6.0, 11.0)],
}


def ground_shell(rng):
    s = box(X0, X1, YF, YB, ZG - 0.4, TZ1) - box(XI0, XI1, YI0, YI1, ZG, TZ1 + 1)
    texs, cuts, dress = [], [], []
    for i, f in enumerate(("front", "right", "back", "left")):
        L = W if f in ("front", "back") else DP
        ops = GROUND_OPS.get(f, [])
        t = ashlar_face(L, ZG, TZ1 - 0.2, rng, parity=i % 2, quoins=True)
        clears = [_clear(o) for o in ops]
        if f == "front":                                     # pilasters behind the porch columns
            clears += [box(s * PX - 2.4, s * PX + 2.4, -2, 1, ZG - 1, TZ1 + 1) for s in (-1, 1)]
        texs.append(face_xf(_drop(t, clears), f, X0, X1, YF, YB))
        for o in ops:
            cuts.append(face_xf(opening_cut(o), f, X0, X1, YF, YB))
            dress.append(face_xf(opening_dress(o, "stone"), f, X0, X1, YF, YB))
    return U([D(U([s] + texs), cuts)] + dress)


def porch(rng):
    """Two columns and two wall pilasters carrying the balcony slab over the entrance; the slab has a
    45-degree cove on its front and sides, a balustrade of turned balusters between newel posts with
    ball finials, and two entrance steps under it."""
    zs = TZ1 - 1.6                                         # slab underside
    parts = []
    # steps
    parts.append(box(-PX + 1.0, PX - 1.0, YP + 0.6, YF + 0.01, ZG - 0.4, ZG + 1.0))
    parts.append(box(-PX + 2.4, PX - 2.4, YP + 3.2, YF + 0.01, ZG - 0.4, ZG + 2.0))
    # columns and pilasters (#599: the columns stop under an architrave beam)
    za = zs - 1.8                                          # architrave / soffit beam underside
    for s in (-1, 1):
        parts.append(column(s * (PX - 2.0), YP + 2.2, ZG + 0.99, za + 0.01, 1.3, cap_out=0.6))
        parts.append(box(s * PX - 2.0, s * PX + 2.0, YF - 1.2, YF + 0.01, ZG - 0.4, zs + 0.01))
        parts.append(box(s * PX - 2.4, s * PX + 2.4, YF - 1.6, YF + 0.01, ZG - 0.4, ZG + 1.4))
    # slab with a 45-degree cove under its front and side edges
    slab = box(-PX, PX, YP, YF + 0.01, zs, TZ1)
    cv = 1.4
    under = Manifold.batch_hull([box(-PX, PX, YP, YF + 0.01, zs - 0.01, zs),
                                 box(-PX + cv, PX - cv, YP + cv, YF + 0.01, zs - cv, zs - cv + 0.01)])
    parts += [slab, under]
    # coffered soffit (#599: the slab was flat underneath, a 22 x 10 mm bridge): an architrave over the
    # columns, beams front to back on the column lines and the centre line and one cross beam, all
    # 1.8 mm deep, so the largest flat ceiling left is a 4.4 x 3.4 mm coffer; 45-degree haunches carry
    # the architrave off each column's inner face
    parts.append(box(-PX + 0.6, PX - 0.6, YP + 1.0, YP + 3.4, za, zs + 0.01))
    bw = fdm_pick(1.0, 1.2)
    yb0, yb1 = YP + 3.39, YF + 0.01
    for x in (-(PX - 2.0), -(PX - 2.0) / 3, (PX - 2.0) / 3, PX - 2.0):
        parts.append(box(x - bw / 2, x + bw / 2, yb0, yb1, za, zs + 0.01))
    parts.append(box(-PX + 0.6, PX - 0.6, (yb0 + yb1) / 2 - bw / 2, (yb0 + yb1) / 2 + bw / 2, za, zs + 0.01))
    for s in (-1, 1):
        xc = s * (PX - 2.0)
        tri = [(xc - s * 1.2, za - 2.6), (xc - s * 1.2, za + 0.01), (xc - s * 3.8, za + 0.01)]
        parts.append(prism(tri if s < 0 else tri[::-1], -(YP + 3.0), -(YP + 1.4), A=[[1, 0, 0], [0, 0, -1], [0, 1, 0]]))
    # balustrade: front run and two side runs back to the wall
    zr0, zr1 = TZ1 - 0.01, TZ1 + 6.0
    rail = fdm_pick(1.0, 1.2)
    br = fdm_pick(0.5, 0.6)
    yb = YP + 1.0
    runs = [(-PX + 1.0, PX - 1.0, yb, yb), (-PX + 1.0, -PX + 1.0, yb, YF - 0.4), (PX - 1.0, PX - 1.0, yb, YF - 0.4)]
    for xa, xb, ya, yb2 in runs:
        L = max(abs(xb - xa), abs(yb2 - ya))
        n = max(2, int(L / 1.9))
        for k in range(1, n):
            f = k / n
            x, y = xa + (xb - xa) * f, ya + (yb2 - ya) * f
            parts.append(cyl(x, y, zr0, br, zr1 - zr0 - rail + 0.02, config.seg(16)))
            parts.append(Manifold.sphere(br + 0.3, config.seg(16)).translate((x, y, zr0 + 2.2)))
        parts.append(box(min(xa, xb) - 0.7, max(xa, xb) + 0.7, min(ya, yb2) - 0.7, max(ya, yb2) + 0.7,
                         zr1 - rail, zr1))
        parts.append(box(min(xa, xb) - 0.6, max(xa, xb) + 0.6, min(ya, yb2) - 0.6, max(ya, yb2) + 0.6,
                         zr0, zr0 + 0.8))
    for x in (-PX + 1.0, PX - 1.0):                       # newel posts with ball finials
        parts.append(box(x - 1.1, x + 1.1, yb - 1.1, yb + 1.1, zr0, zr1 + 1.0))
        parts.append(Manifold.sphere(1.2, config.seg(24)).translate((x, yb, zr1 + 2.0)))
    return U(parts)


def tankard(xa, xb, yc, zc):
    """Tankard emblem in relief on a sign face (plane YZ, relief between xa and xb): body with
    hoops, a domed lid with a thumb-piece, a handle loop and a foam head."""
    mf = fdm_pick(0.7, 1.0)
    body = box(xa, xb, yc - 1.2, yc + 1.2, zc - 2.0, zc + 1.2)
    hoops = [box(xa - 0.15 if xa < 0 else xa, xb + 0.15 if xa < 0 else xb, yc - 1.4, yc + 1.4, z, z + mf * 0.6)
             for z in (zc - 1.6, zc + 0.4)]
    lid = box(xa, xb, yc - 1.5, yc + 1.5, zc + 1.2, zc + 1.2 + mf)
    handle = (cyl_x(yc + 1.2, zc - 0.4, 1.2 + mf / 2, xa, xb, config.seg(24))
              - cyl_x(yc + 1.2, zc - 0.4, 1.2 - mf / 2, xa - 1, xb + 1, config.seg(24))) ^ box(xa - 1, xb + 1, yc + 1.2, yc + 3, zc - 3, zc + 2)
    foam = cyl_x(yc - 0.4, zc + 1.2 + mf, 0.9, xa, xb, config.seg(16)) + cyl_x(yc + 0.7, zc + 1.2 + mf, 0.7, xa, xb, config.seg(16))
    return U([body, lid, handle, foam] + hoops)


def counter():
    """Bar counter in the front-right corner with a top overhanging on a 45-degree cove, a raised
    panel front and a foot rail; three casks on cradles behind it along the right wall."""
    x0, x1, y0, y1 = 12.0, XI1 + 0.01, YI0 + 4.6, YI0 + 7.6   # #599: along the front (was mid-room)
    zt = ZG + 9.0
    parts = [box(x0, x1, y0, y1, ZG - 0.01, zt - 1.0),
             box(x0 - 0.8, x1, y0 - 0.8, y1 + 0.4, zt - 1.0, zt)]
    parts.append(Manifold.batch_hull([box(x0, x1, y0, y1, zt - 1.8, zt - 1.79),
                                      box(x0 - 0.8, x1, y0 - 0.8, y1, zt - 1.01, zt - 1.0)]))
    for x in np.arange(x0 + 1.0, x1 - 2.5, 4.0):          # raised panels on the room side
        parts.append(box(x, x + 3.0, y1 - 0.01, y1 + 0.4, ZG + 1.6, zt - 2.8))
    parts.append(box(x0 - 0.01, x1, y1 + 0.6, y1 + 1.6, ZG + 1.0, ZG + 2.0))       # foot rail
    parts.append(box(x0 + 0.4, x0 + 1.4, y1 - 0.01, y1 + 1.6, ZG - 0.01, ZG + 2.0))
    # tankards on the bar
    for x in (15.0, 19.0, 23.5):
        parts.append(cyl(x, y0 + 1.4, zt - 0.01, 0.9, 1.8, config.seg(16)))
    # casks on cradles against the right wall behind the bar, axis along x
    for yc in (YI0 + 11.0, YI0 + 15.8):
        r = 2.4
        xc0, xc1 = XI1 - 7.0, XI1 - 0.6
        zc = ZG + 1.4 + r
        cask = cyl_x(yc, zc, r, xc0, xc1, config.seg(32)) + cyl_x(yc, zc, r + 0.3, (xc0 + xc1) / 2 - 0.6, (xc0 + xc1) / 2 + 0.6, config.seg(32))
        hoops = [cyl_x(yc, zc, r + 0.25, x, x + fdm_pick(0.6, 1.0), config.seg(32)) for x in (xc0 + 0.8, xc1 - 1.6)]
        tap = cyl_x(yc, zc - 1.0, 0.5, xc0 - 1.2, xc0 + 0.1, config.seg(12))
        cradle = [prism([(yc - r - 0.4, ZG - 0.01), (yc + r + 0.4, ZG - 0.01), (yc + 1.2, zc - 1.2), (yc - 1.2, zc - 1.2)],
                        x, x + 1.2) for x in (xc0 + 0.6, xc1 - 1.8)]
        parts += [cask, tap] + hoops + cradle
    # a third cask standing on end in the back corner of the bar
    parts.append(cyl(XI1 - 3.2, YI0 + 2.4, ZG - 0.01, 2.0, 5.0, config.seg(32)))     # behind the bar
    parts.append(cyl(XI1 - 3.2, YI0 + 2.4, ZG + 3.6, 2.25, fdm_pick(0.6, 1.0), config.seg(32)))
    return U(parts)


def stair():
    """Straight stair along the back wall rising toward +x into the stairwell of the upper floor:
    solid stepped stone under the treads (no overhangs) and a newel post at the foot."""
    y0, y1 = YI1 - 6.0, YI1 + 0.01
    xs, xe = -6.0, XI1 + 0.01
    n = 12
    rise = (TZ1 - ZG) / n
    run = (xe - xs) / n
    parts = []
    for k in range(n):
        xa = xs + k * run
        parts.append(box(xa, xe, y0, y1, ZG - 0.01, ZG + (k + 1) * rise))
    parts.append(box(xs - 1.2, xs + 0.2, y0 - 0.2, y0 + 1.2, ZG - 0.01, ZG + rise + 7.0))
    parts.append(Manifold.sphere(1.0, config.seg(16)).translate((xs - 0.5, y0 + 0.5, ZG + rise + 7.6)))
    # handrail on the open side of the stair, from the newel to the top
    hr = fdm_pick(0.55, 0.6)
    parts.append(rod((xs - 0.5, y0 + 0.5, ZG + rise + 7.0), (xe - 4.0, y0 + 0.5, TZ1 - 0.6), hr, config.seg(12)))
    for k in range(2, n - 1, 3):
        x = xs + (k + 0.5) * run
        parts.append(cyl(x, y0 + 0.5, ZG + (k + 1) * rise - 0.01, hr, 6.6, config.seg(12)))
    return U(parts)


def fireplace():
    """Fireplace on the left wall: a stone breast with an arched firebox, logs, a mantel on two
    45-degree corbels and a hearth stone."""
    y0, y1 = 4.0, 14.0                                     # #599: back half of the left wall (was -2 to 8)
    xa, xb = XI0 - 0.01, XI0 + 3.0
    zf = ZG
    body = box(xa, xb, y0, y1, zf - 0.01, zf + 16.0)
    fire = box(xa + 1.0, xb + 1, y0 + 2.0, y1 - 2.0, zf + 0.6, zf + 5.4) + \
        Manifold.cylinder(xb - xa, 3.0, 3.0, config.seg(32)).rotate((0, 90, 0)).translate((xa + 1.0, (y0 + y1) / 2, zf + 5.4))
    body = D(body, [fire])
    mantel = Manifold.batch_hull([box(xb - 0.01, xb + 1.6, y0 - 0.8, y1 + 0.8, zf + 10.4, zf + 11.4),
                                  box(xb - 0.01, xb, y0 - 0.8, y1 + 0.8, zf + 8.8, zf + 8.81)])
    stone = box(xb - 0.01, xb + 3.0, y0 + 0.6, y1 - 0.6, zf - 0.01, zf + 0.8)
    logs = [cyl_y(xa + 2.2 + 1.1 * i, zf + 1.4, 0.8, (y0 + y1) / 2 - 2.0, (y0 + y1) / 2 + 2.0, config.seg(16)) for i in range(2)]
    return U([body, mantel, stone] + logs)


def tables():
    parts = []
    for x, y in ((-14.0, 2.0), (3.0, 7.0)):                # #599: further back, clear of the front wall
        w, d = 14.0, 4.0
        parts.append(table(x, y, ZG, w, d, 6.6))
        for s in (-1, 1):
            parts.append(box(x - w / 2 + 0.6, x + w / 2 - 0.6, y + s * 3.6 - 0.9, y + s * 3.6 + 0.9, ZG - 0.01, ZG + 3.8))
        for dx in (-4.0, 0.5, 4.0):
            parts.append(cyl(x + dx, y + (0.8 if dx > 0 else -0.8), ZG + 6.59, 0.8, 1.6, config.seg(16)))
    parts.append(chest(-4.0, 2.0, YI0 + 0.4, YI0 + 3.6, ZG, h=3.4))         # luggage by the door
    return U(parts)


def ground(rng):
    plate_ = plate(HX, HY, rng, size=4.6)
    floor = box(XI0, XI1, YI0, YI1, ZG - 0.4, ZG)            # keeps the interior flush with the plate
    parts = [plate_, ground_shell(rng), floor, porch(rng), counter(), stair(), fireplace(), tables()]
    # carved signboard on a scrolled bracket at the right corner of the front
    # #599: 1.5x larger (the tankard read small; the board rim then measures 0.9 mm) and moved 1.5 mm toward the corner
    us, zsg, k = W / 2 - 3.0, TZ1 - 3.0, 1.5
    sign = _hanging_sign(us, zsg, tankard)
    scroll = (cyl_x(0, 0, 1.6, -0.6, 0.6, config.seg(24)) - cyl_x(0, 0, 1.6 - fdm_pick(0.6, 0.9), -1, 1, config.seg(24)))
    sign = U([sign, scroll.translate((us, -5.0, zsg + 2.0))])
    sign = sign.translate((-us, 0, -zsg)).scale((k, k, k)).translate((us, 0.3 * (k - 1), zsg))
    parts.append(face_xf(sign, "front", X0, X1, YF, YB))
    return U(parts)


# ------------------------------------------------------------------ guest-room furniture
def _washstand(x0, x1, y0, y1, z, h=6.0):
    """Washstand: a top on four legs with a shelf, a basin and a jug on the top."""
    lg = fdm_pick(0.9, 1.2)
    tt = fdm_pick(0.9, 1.1)
    parts = [box(x0, x1, y0, y1, z + h - tt, z + h), box(x0 + 0.3, x1 - 0.3, y0 + 0.3, y1 - 0.3, z + 1.4, z + 1.4 + tt)]
    parts += [box(x - lg / 2, x + lg / 2, y - lg / 2, y + lg / 2, z - 0.4, z + h - tt + 0.01)
              for x in (x0 + lg / 2, x1 - lg / 2) for y in (y0 + lg / 2, y1 - lg / 2)]
    cx, cy = (x0 + x1) / 2 - 0.6, (y0 + y1) / 2
    rb = min(1.9, (x1 - x0) / 2 - 0.8)         # the basin stays on the top
    basin = cyl(cx, cy, z + h - 0.05, rb - 0.4, 1.1, config.seg(32), r2=rb)
    if not config.FDM:                         # FDM: a solid basin (its 0.6 mm wall is under two lines)
        basin = D(basin, [cyl(cx, cy, z + h + 0.5, max(rb - 1.0, 0.3), 1.0, config.seg(32), r2=rb - 0.6)])
    jug = U([cyl(x1 - 0.9, cy, z + h - 0.05, 0.6, 1.6, config.seg(20), r2=0.75), cyl(x1 - 0.9, cy, z + h + 1.5, 0.75, 0.6, config.seg(20), r2=0.55)])
    return U(parts + [basin, jug])


def _wardrobe(x0, x1, y0, y1, z, h, front):
    """Wardrobe standing on a plinth with a cornice; two doors with knobs on the face that looks along
    `front` ('+x' or '-x'); door panel grooves resin only."""
    body = box(x0, x1, y0, y1, z - 0.4, z + h)
    o = fdm_pick(0.3, 0.0)                     # FDM: cornice and plinth flush (a 0.3 mm ledge is a feather edge)
    top = box(x0 - o, x1 + o, y0 - o, y1 + o, z + h - 0.01, z + h + 1.0)
    plinth = box(x0 - o, x1 + o, y0 - o, y1 + o, z - 0.4, z + 0.9)
    xf, sgn = (x1, 1) if front == "+x" else (x0, -1)
    knobs = [Manifold.sphere(0.45, config.seg(12)).translate((xf + sgn * 0.2, (y0 + y1) / 2 + dy, z + h * 0.5)) for dy in (-0.7, 0.7)]
    cuts = []
    if not config.FDM:
        ym = (y0 + y1) / 2
        for ya, yb in ((y0 + 0.8, ym - 0.4), (ym + 0.4, y1 - 0.8)):
            cuts.append(box(xf - 0.25, xf + 0.25, ya, yb, z + 1.8, z + h - 1.2) - box(xf - 1, xf + 1, ya + 0.3, yb - 0.3, z + 2.1, z + h - 1.5))
    return U([D(body, cuts), top, plinth] + knobs)


def _armchair(x, y, z, back):
    """Upholstered armchair: a seat block on short legs, a back on the `back` side ('+y', '-y', '+x'
    or '-x') and two arms."""
    s = 2.2
    lg = fdm_pick(0.9, 1.1)
    parts = [box(x - s, x + s, y - s, y + s, z + 1.6, z + 3.6)]
    parts += [box(x + dx - lg / 2, x + dx + lg / 2, y + dy - lg / 2, y + dy + lg / 2, z - 0.4, z + 1.61)
              for dx in (-s + 0.6, s - 0.6) for dy in (-s + 0.6, s - 0.6)]
    bt = fdm_pick(1.0, 1.2)
    if back in ("+y", "-y"):
        yb = y + s - bt if back == "+y" else y - s
        parts.append(Manifold.batch_hull([box(x - s, x + s, yb, yb + bt, z + 3.59, z + 7.0), box(x - s + 0.6, x + s - 0.6, yb, yb + bt, z + 8.0, z + 8.01)]))
        parts += [box(xa, xa + bt, y - s, y + s, z + 3.59, z + 5.2) for xa in (x - s, x + s - bt)]
    else:
        xb = x + s - bt if back == "+x" else x - s
        parts.append(Manifold.batch_hull([box(xb, xb + bt, y - s, y + s, z + 3.59, z + 7.0), box(xb, xb + bt, y - s + 0.6, y + s - 0.6, z + 8.0, z + 8.01)]))
        parts += [box(x - s, x + s, ya, ya + bt, z + 3.59, z + 5.2) for ya in (y - s, y + s - bt)]
    return U(parts)


def _round_table(x, y, z, r=2.6, h=5.6):
    """Pedestal side table with a candlestick."""
    return U([cyl(x, y, z + h - 0.9, r, 0.9, config.seg(32)), cyl(x, y, z - 0.4, fdm_pick(0.7, 0.9), h - 0.4, config.seg(16)),
              cyl(x, y, z - 0.4, 1.6, 0.9, config.seg(24)), cyl(x, y, z + h - 0.05, 0.7, 0.5, config.seg(16)),
              cyl(x, y, z + h + 0.4, fdm_pick(0.35, 0.55), 1.8, config.seg(12))])


def _rug(x0, x1, y0, y1, z):
    """Rug sunk below the floorboard grooves, with a border groove on resin."""
    rt = fdm_pick(0.5, 1.1)
    rug = box(x0, x1, y0, y1, z - 0.9, z + rt)
    if config.FDM:
        return rug
    return D(rug, [box(x0 + 0.8, x1 - 0.8, y0 + 0.8, y1 - 0.8, z + rt - 0.25, z + 1) - box(x0 + 1.4, x1 - 1.4, y0 + 1.4, y1 - 1.4, z, z + 2)])


def _bench(x0, x1, y0, y1, z, h=4.2):
    """Plain bench: a seat plank on two slab ends."""
    st = fdm_pick(0.9, 1.1)
    et = fdm_pick(0.9, 1.2)
    return U([box(x0, x1, y0, y1, z + h - st, z + h)] + [box(x, x + et, y0 + 0.3, y1 - 0.3, z - 0.4, z + h - st + 0.01) for x in (x0 + 0.8, x1 - 0.8 - et)])


def _candle_stand(x, y, z, h=10.0):
    """Floor candle stand: a domed foot, a shaft, a drip pan and a candle."""
    return U([cyl(x, y, z - 0.4, 1.4, 1.0, config.seg(24), r2=0.8), cyl(x, y, z - 0.4, fdm_pick(0.45, 0.6), h + 0.4, config.seg(12)),
              cyl(x, y, z + h - 0.05, 1.1, 0.5, config.seg(20)), cyl(x, y, z + h + 0.4, fdm_pick(0.4, 0.55), 1.8, config.seg(12))])


# ------------------------------------------------------------------ upper storey
def upper(rng):
    h = TZ2 - TZ1
    faces = {"front": [win("door", 0.0, FLOOR, 8.0, 19.0), win("window", -21.0, 8.0, 6.0, 12.0),
                       win("window", 21.0, 8.0, 6.0, 12.0)],
             "back": [win("window", u, 8.0, 6.0, 12.0) for u in (-18.0, 2.0)],
             "left": [win("window", 0.0, 8.0, 6.0, 12.0)], "right": [win("window", -6.0, 8.0, 6.0, 12.0)]}
    w = masonry_walls(W, DP, h, faces, "ashlar", rng).translate((0, YC, TZ1))
    zf = TZ1 + FLOOR
    # stairwell over the stair head
    well = box(XI1 - 11.0, XI1 - 0.01, YI1 - 6.3, YI1 - 0.01, TZ1 - 1, zf + 0.01)
    w = D(w, [floorboards(W, DP, FLOOR).translate((0, YC, TZ1)), well])
    lip = lip_frame(W, DP, TZ1 + 0.01, 3.01).translate((0, YC, 0))
    lip = D(lip, [box(XI1 - 11.5, XI1 + 1, YI1 - 7.0, YI1 + 1, TZ1 - 5, TZ1 + 1)])
    parts = [w, lip]
    # railing round the open side of the stairwell
    pr = fdm_pick(0.6, 0.7)
    yr = YI1 - 6.8
    for x in np.linspace(XI1 - 11.0, XI1 - 1.0, 5):
        parts.append(box(x - pr, x + pr, yr - pr, yr + pr, zf - 0.01, zf + 6.0))
    parts.append(box(XI1 - 11.6, XI1, yr - 0.7, yr + 0.7, zf + 5.0, zf + 6.2))
    parts.append(box(XI1 - 11.6 - pr, XI1 - 11.6 + 2 * pr, yr, YI1, zf - 0.01, zf + 6.2))
    # string course and cornice on all four faces
    for f, L in (("front", W), ("back", W), ("left", DP), ("right", DP)):
        parts.append(face_xf(cornice(-L / 2, L / 2, TZ2, out=1.2, h=1.4), f, X0, X1, YF, YB))
        sc = box(-L / 2, L / 2, -0.8, 0.3, TZ1 + 1.6, TZ1 + 2.8) + cove(-L / 2, L / 2, TZ1 + 1.6, 0.8)
        parts.append(face_xf(sc, f, X0, X1, YF, YB))
    # #599: architraves with pediments over the upper windows, and a carved rosette frieze under the cornice
    af = fdm_pick(0.9, 1.2)
    for f, ops in faces.items():
        for o in ops:
            if o["kind"] != "window":
                continue
            u, z0, ww, hh = o["u"], TZ1 + o["z0"], o["w"], o["h"]
            arch = box(u - ww / 2 - af, u + ww / 2 + af, -0.6, 0.3, z0 - 0.2, z0 + hh + af) - box(u - ww / 2, u + ww / 2, -1, 1, z0 - 1, z0 + hh)
            ledge = box(u - ww / 2 - af - 0.6, u + ww / 2 + af + 0.6, -1.1, 0.3, z0 + hh + af - 0.01, z0 + hh + af + 0.8)
            ped = prism([(u - ww / 2 - af - 0.4, z0 + hh + af + 0.79), (u + ww / 2 + af + 0.4, z0 + hh + af + 0.79),
                         (u, z0 + hh + af + 2.6)], -0.9, 0.3, A=[[1, 0, 0], [0, 0, -1], [0, 1, 0]])
            parts.append(face_xf(U([arch, ledge, ped]), f, X0, X1, YF, YB))
    zf0, zf1 = TZ2 - 3.2, TZ2 - 1.39
    for f, L in (("front", W), ("back", W), ("left", DP), ("right", DP)):
        band = box(-L / 2 + 1.0, L / 2 - 1.0, -0.5, 0.3, zf0, zf1)
        ros = []
        for u in np.arange(-L / 2 + 3.0, L / 2 - 2.5, 3.6):
            if f == "front" and abs(u) < 11.6:              # the crest board sits here
                continue
            ros.append(cyl_y(u, (zf0 + zf1) / 2, fdm_pick(0.65, 0.8), -fdm_pick(0.9, 1.1), 0.0, config.seg(16)))
            if not config.FDM:
                ros.append(Manifold.sphere(0.35, 10).translate((u, -0.9, (zf0 + zf1) / 2)))
        if f == "front":
            band = D(band, [box(-11.6, 11.6, -2, 2, zf0 - 1, zf1 + 1)])
        parts.append(face_xf(U([band] + ros), f, X0, X1, YF, YB))
    # carved crest board over the balcony door
    zb = TZ1 + FLOOR + 19.0 + 2.6
    board = box(-6.0, 6.0, -0.8, 0.3, zb, zb + 3.6)
    board = D(board, [box(-5.2, 5.2, -1.0, -0.4, zb + 0.6, zb + 3.0)])
    parts.append(face_xf(board, "front", X0, X1, YF, YB))
    parts.append(face_xf(crest(-9.4, zb + 1.8, s=0.32, p=0.6), "front", X0, X1, YF, YB))
    parts.append(face_xf(crest(9.4, zb + 1.8, s=0.32, p=0.6), "front", X0, X1, YF, YB))
    parts.append(face_xf(cyl_y(0, zb + 1.8, 1.0, -0.9, 0.0, config.seg(24)), "front", X0, X1, YF, YB))
    # partition between the two guest rooms, with a doorway
    xp = -8.0
    part_ = box(xp - 0.9, xp + 0.9, 4.0, YI1 + 0.01, zf - 0.01, TZ2 - 0.6)
    part_ = D(part_, [box(xp - 2, xp + 2, 5.0, 12.0, zf, zf + 20.0)])
    parts.append(part_)
    parts.append(bed(-27.0, -17.0, 6.0, YI1, zf))
    parts.append(chest(-15.0, -10.0, YI1 - 3.4, YI1, zf, h=3.2))
    parts.append(bed(-4.0, 6.0, 6.0, YI1, zf))
    parts.append(chest(8.0, 13.0, YI1 - 3.4, YI1, zf, h=3.2))
    parts.append(table(-22.0, -6.0, zf, 7.0, 4.0, 6.4))
    parts.append(stool(-22.0, -1.0, zf))
    # west room: wardrobe on the partition beside the doorway, rug at the bed foot, washstand on the
    # west wall in front of the side window; east room: washstand by the stairwell rail, rug, armchair
    # with a side table; landing: a bench under the front-east window and a candle stand
    parts.append(_wardrobe(xp - 0.9 - 3.6, xp - 0.89, 12.4, 16.9, zf, 15.0, "-x"))
    parts.append(_rug(-18.0, -10.0, -3.0, 4.6, zf))
    parts.append(_washstand(XI0 + 0.01, XI0 + 3.4, -9.6, -5.2, zf))
    parts.append(_washstand(13.6, 17.6, YI1 - 3.0, YI1 + 0.01, zf))
    parts.append(_rug(-3.0, 7.0, -4.0, 4.6, zf))
    parts.append(_armchair(12.0, -2.0, zf, "+x"))
    parts.append(_round_table(12.0, 3.6, zf))
    parts.append(_bench(15.0, 27.0, YI0 + 0.01, YI0 + 2.6, zf))
    parts.append(_candle_stand(-6.0, 1.0, zf))
    return U(parts)


# ------------------------------------------------------------------ roof
def roof(rng):
    hx = XI0 + 1.5 - 0.0                               # chimney over the fireplace (roof-local)
    r, _ = gable_roof(W, DP, TZ2, rng, pitch=45.0, kind="slate", oe=2.2, gable="stone",
                      chimney=(hx, 9.0 - YC, 5.0))           # over the moved fireplace
    dorms = [_dormer(e, TZ2, half=DP / 2) for e in (-16.0, 0.0, 16.0)]
    # #599: spire finials on the gable apexes and a scalloped cresting along the ridge
    zr = (r ^ box(-1.0, 1.0, -0.3, 0.3, 0, 200)).bounding_box()[5]   # top of the ridge roll (the chimney is higher)
    fin = []
    for s in (-1, 1):
        x = s * (W / 2 + 0.4)
        fin += [cyl(x, 0, zr - 1.6, 1.2, 1.8, config.seg(20)), Manifold.sphere(1.1, config.seg(20)).translate((x, 0, zr + 0.9)),
                cyl(x, 0, zr + 1.6, 0.8, 3.4, config.seg(20), r2=0.15 if not config.FDM else 0.4)]
    ct = fdm_pick(0.8, 1.2)
    crest_ = [box(-W / 2 + 3.0, W / 2 - 3.0, -ct / 2, ct / 2, zr - 0.8, zr + 0.6)]
    for x in np.arange(-W / 2 + 4.0, W / 2 - 3.5, 2.4):
        crest_.append(cyl_y(x, zr + 0.6, 0.9, -ct / 2, ct / 2, config.seg(16)))
    return U([r] + dorms + fin + crest_).translate((0, YC, 0))


@make_room(("ground", "upper"), ("upper", "roof"))
def grand_inn(seed=229):
    rng = np.random.default_rng(seed)
    return {"ground": ground(rng), "upper": upper(rng), "roof": roof(rng)}


grand_inn.open_view = (("roof",), ("upper", "roof"))
grand_inn.open_el = 60.0

CAPITAL_GRAND_INN = {
    "capital_grand_inn": ("Grand Inn", (3, 2), grand_inn),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_grand_inn.py",
#  "items": [
#   {"id": "village:capital_grand_inn", "name": "Grand Inn", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_grand_inn.jpg", "function": "grand_inn",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///

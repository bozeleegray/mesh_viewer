"""Arctic Village (#188): Kayak Boathouse, Ice Wall Gate (with a matching straight wall segment) and
Sauna Hut, built on the shared kit (village/arctic_kit.py).

  arctic_boathouse  Kayak Boathouse (#203, 3x1): a long round-log shed, open along the front, on a
                    snow plate. Two kayaks rest on 45-degree wall brackets on the back wall, a large
                    open hide boat (umiak: flared hull, inner ribs, thwarts, raised bow and stern)
                    sits on two trestles, and three paddles hang on the walls. The low plank gable
                    roof carries a snow layer and lifts off locating rails on the three wall tops.
                    Pieces: base, roof.
  arctic_ice_gate   Ice Wall Gate (#204, 3x1): a 14 mm wall of packed snow laid in ice-block courses
                    (staggered head joints, some glassy proud blocks) that corbels out at 45 degrees
                    on both sides to a 25.2 mm plank walkway with a crenellated ice-block parapet on
                    the outer (front) side. The passage (18 mm wide, 30 mm clear under a timber
                    lintel) has a 45-degree corbelled head and a timber frame; two plank gate leaves
                    stand open against the inner face; sled ruts run through it. One piece.
  arctic_ice_wall   Ice Wall Segment (#204, 1x1): the same wall section without the gate. Block
                    joints, plank seams and crenels repeat every 12.7 mm from x = 0, and every piece
                    ends 0.15 mm short of its grid edges with a half crenel, so gate and segments
                    butt end to end on the grid. One piece.
  arctic_sauna      Sauna Hut (#205, 2x1): a round-log hut with notched corners on a snow plate. A
                    plank floor, a door with a timber frame and a plank leaf standing open inward,
                    a vent in the right end wall; inside, a two-tier plank bench with a birch whisk,
                    a fieldstone stove with a fire mouth, logs and a heap of sauna stones, and a
                    water bucket with a ladle. The snow-covered plank gable roof with a smoke vent
                    lifts off a locating lip. Pieces: base, roof.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.arctic_kit import SP, flat_rod, snow_cap, snow_plate
from village.desert_kit import lip, lip_gap, xprism
from village.vkit import D, U, box, cyl, cyl_x, cyl_y, rod
from village.arctic_halls import _icicle

G = 25.4
H = G / 2
TW = 2.4                   # wall thickness
LR, LP = 1.3, 2.5          # wall log radius and course pitch
LX = 1.4                   # log ends run this far past the corners


# ================================================================== shared details
def _drift(x, y, z, a, b, h, yaw):
    """Elongated snow drift (flattened half-ellipsoid) lying at z, long axis at yaw degrees."""
    e = Manifold.sphere(1.0, config.seg(24)).scale((a, b, h)).rotate((0, 0, yaw)).translate((x, y, z))
    return e ^ box(x - a - b - 1, x + a + b + 1, y - a - b - 1, y + a + b + 1, z - 0.1, z + h + 1)


def _logs_x(x0, x1, y_face, sgn, z0, z1, offset=0.0):
    """Horizontal round-log courses along X on the wall face at y_face (sgn = outward direction): log
    axes 0.4 mm inside the face, so each log stands LR - 0.4 proud."""
    parts, z = [], z0 + LR + offset
    while z + LR <= z1 + 0.01:
        parts.append(cyl_x(y_face - sgn * 0.4, z, LR, x0, x1, config.seg(20)))
        z += LP
    return U(parts)


def _logs_y(y0, y1, x_face, sgn, z0, z1, offset=0.0):
    parts, z = [], z0 + LR + offset
    while z + LR <= z1 + 0.01:
        parts.append(cyl_y(x_face - sgn * 0.4, z, LR, y0, y1, config.seg(20)))
        z += LP
    return U(parts)


def _log_ring(hx, hy, z0, z1):
    """Log courses on all four outer faces of a hx x hy rectangle, notched corners: long-wall and
    end-wall courses are offset half a pitch so the log ends interleave, and run LX past the corners."""
    return U([_logs_x(-hx - LX, hx + LX, -hy, -1, z0, z1), _logs_x(-hx - LX, hx + LX, hy, 1, z0, z1),
              _logs_y(-hy - LX, hy + LX, -hx, -1, z0, z1, LP / 2), _logs_y(-hy - LX, hy + LX, hx, 1, z0, z1, LP / 2)])


def _inner_log_lines(cuts_faces, z0, z1):
    """Resin only: shallow horizontal grooves on inner wall faces suggesting the log courses.
    cuts_faces: list of (axis, coord, sgn, a0, a1) with axis 'x' (face normal along Y) or 'y'."""
    if config.FDM:
        return []
    cuts = []
    for z in np.arange(z0 + LP, z1 - 1.0, LP):
        for axis, c, sgn, a0, a1 in cuts_faces:
            if axis == "x":
                cuts.append(box(a0, a1, min(c, c - sgn * 0.3), max(c, c - sgn * 0.3), z - 0.17, z + 0.17))
            else:
                cuts.append(box(min(c, c - sgn * 0.3), max(c, c - sgn * 0.3), a0, a1, z - 0.17, z + 0.17))
    return cuts


def _snow_roof(rx, ry, zt, rise, rng, e=2.0, cuts=(), extra=()):
    """Low plank gable roof (ridge along X) with a flat underside at zt, eave thickness e and the given
    rise, under a snow layer with rounded eave and verge edges and drift lumps; the ridge-pole ends
    stand 0.7 mm out of both gables. cuts: locating grooves etc. cut from the roof slab first."""
    top = lambda y: zt + e + rise * (1 - abs(y) / ry)
    cs = CrossSection([[(-ry, zt), (ry, zt), (ry, zt + e), (0.0, zt + e + rise), (-ry, zt + e)]])
    roof = xprism(cs, -rx, rx)
    gr = list(cuts)
    if not config.FDM:
        for x in np.arange(-rx + 2.4, rx - 0.5, 2.4):           # plank ends on the eave fascias
            for yf in (-ry, ry):
                gr.append(box(x - 0.17, x + 0.17, yf - 0.3, yf + 0.3, zt - 0.1, zt + e + 0.6))
        for xf in (-rx, rx):                                    # gable-end boards
            for y in np.arange(-ry + 2.4, ry - 0.5, 2.4):
                gr.append(box(xf - 0.3, xf + 0.3, y - 0.17, y + 0.17, zt - 0.1, zt + e + rise + 1))
    roof = D(roof, gr)
    s = fdm_min(0.9, 1.1)
    sy, sx = ry - 1.4, rx - 1.2
    zs = top(sy)
    snow = xprism(CrossSection([[(-sy, zs - 0.4), (sy, zs - 0.4), (sy, zs + s), (0.0, zt + e + rise + s), (-sy, zs + s)]]), -sx, sx)
    parts = [roof, snow]
    rr = s * 0.75
    for yo in (-sy, sy):                                        # rounded snow edge along both eaves
        parts.append(rod((-sx, yo, zs + s - rr), (sx, yo, zs + s - rr), rr, config.seg(20)))
    for xo in (-sx, sx):                                        # and down both verges
        for yo in (-sy, sy):
            parts.append(rod((xo, yo, zs + s - rr), (xo, 0.0, zt + e + rise + s - rr), rr, config.seg(20)))
        parts.append(Manifold.sphere(rr, config.seg(20)).translate((xo, 0.0, zt + e + rise + s - rr)))
    parts.append(rod((-rx - 0.7, 0.0, zt + e + rise - 0.6), (rx + 0.7, 0.0, zt + e + rise - 0.6), fdm_pick(0.9, 1.0), config.seg(24)))
    beta = math.degrees(math.atan2(rise, ry))
    n = max(4, int(2 * sx / 4.5))
    for i in range(n):                                          # drift lumps on both slopes
        x = -sx + 2.5 + (2 * sx - 5.0) * (i + rng.uniform(0.2, 0.8)) / n
        yo = (1 if i % 2 else -1) * rng.uniform(1.5, sy - 2.2)
        a, b = rng.uniform(1.8, 2.8), rng.uniform(1.1, 1.4)
        tilt = beta if yo > 0 else -beta
        parts.append(Manifold.sphere(1.0, config.seg(32)).scale((a, b, 0.6)).rotate((tilt, 0, 0)).translate((x, yo, top(yo) + s - 0.2)))
    return U(parts + list(extra))


# ================================================================== #203 Kayak Boathouse
BX, BYB, BYF = 36.0, 11.0, -11.0   # end-wall outer x, back-wall outer y, front ends of the end walls
BIX, BIY = BX - TW, BYB - TW       # inner faces (x = +/-33.6, y = 8.6)
BZT = SP + 31.0                    # wall top = roof underside (31 mm clear inside)
KZ = (SP + 14.0, SP + 23.0)        # kayak bracket tops (lower, upper)
KX = 9.0                           # bracket x positions (+/-)
UY = -3.0                          # umiak centre line
UL, UW, UD = 56.0, 13.0, 5.2       # umiak length, beam, depth
TZ = SP + 3.2                      # trestle bar centre height


def _kayak(L=48.0, w=4.6, h=3.2):
    """Kayak along X, keel at z = 0: an ellipsoid hull with upturned pointed ends, a recessed
    cockpit with a raised coaming and two deck straps."""
    s = Manifold.sphere(1.0, config.seg(32))
    tip = Manifold.sphere(1.0, config.seg(16)).scale((0.7, 0.55, 0.65))
    hull = Manifold.batch_hull([s.scale((L * 0.3, w / 2, h / 2)).translate((0, 0, h / 2)),
                                tip.translate((L / 2 - 0.7, 0, h / 2 + 0.5)), tip.translate((-L / 2 + 0.7, 0, h / 2 + 0.5))])
    cw = fdm_pick(0.7, 1.1)
    ca, cb = 2.6, 1.4
    pit = Manifold.sphere(1.0, config.seg(32)).scale((ca, cb, 1.0)).translate((0, 0, h))
    coam = (cyl(0, 0, h - 0.6, 1.0, 1.1, config.seg(32)).scale((ca + cw, cb + cw, 1.0))
            - cyl(0, 0, h - 1.0, 1.0, 2.0, config.seg(32)).scale((ca, cb, 1.0)))
    coam = coam.translate((0, 0, 0)) ^ box(-ca - cw - 1, ca + cw + 1, -cb - cw - 1, cb + cw + 1, h * 0.55, h + 0.5)
    parts = [hull - pit, coam]
    sw, sp = fdm_pick(0.9, 1.1), fdm_pick(0.35, 0.45)
    big = hull.scale((1.0, (w / 2 + sp) / (w / 2), (h + sp) / h))
    for x in (-9.0, 8.5):                                       # deck straps
        parts.append(big ^ box(x - sw / 2, x + sw / 2, -w, w, h * 0.6, h + 2))
    return U(parts)


def _wall_bracket(x, z):
    """Kayak bracket on the back wall: a 45-degree triangular knee with a stop lip at its tip."""
    bt = fdm_pick(1.2, 1.4)
    tri = CrossSection([[(BIY + 0.3, z - 6.3), (BIY + 0.3, z), (BIY - 6.0, z)]])
    knee = xprism(tri, x - bt / 2, x + bt / 2)
    stop = box(x - bt / 2, x + bt / 2, BIY - 6.0, BIY - 5.2, z - 0.5, z + 1.3)
    return U([knee, stop])


def _paddle(p0, p1, double=True):
    """Paddle lying flat against a wall: shaft p0-p1 and flat blades (normal along the wall normal,
    taken as the axis in which p0 and p1 agree) at one or both ends."""
    p0, p1 = np.asarray(p0, float), np.asarray(p1, float)
    sr = config.r_haft(0.45)
    bt = fdm_pick(0.8, 1.1)
    d = (p1 - p0) / np.linalg.norm(p1 - p0)
    nrm = np.array([0.0, 1.0, 0.0]) if abs(p1[1] - p0[1]) < 1e-6 else np.array([1.0, 0.0, 0.0])
    side = np.cross(d, nrm)
    mat = np.column_stack([side, d, nrm])
    blade = (Manifold.cylinder(bt, 1.0, 1.0, config.seg(24)).translate((0, 0, -bt / 2)).scale((1.5, 3.6, 1.0))
             .transform(np.hstack([mat, np.zeros((3, 1))])))                      # flat blade of constant thickness
    parts = [rod(p0, p1, sr, config.seg(12)), blade.translate(tuple(p0 + d * 2.8))]
    if double:
        parts.append(blade.translate(tuple(p1 - d * 2.8)))
    else:
        parts.append(rod(p1 - d * 0.1, p1 + side * 1.2 - d * 0.6, sr, config.seg(12)))   # T grip
    return U(parts)


def _umiak():
    """Open hide boat along X, keel at z = 0: flat-bottomed hull with straight flared sides (ruled
    between elliptic outlines, so the shell keeps an even thickness), raised bow and stern, a
    vertical-faced gunwale rail, inner ribs and three thwarts."""
    t = fdm_pick(1.0, 1.4)
    bx, by, tx, ty = UL * 0.36, UW * 0.28, UL * 0.46, UW / 2
    sx_, sy_ = (tx - bx) / UD, (ty - by) / UD          # flare per mm of height

    def ell(ax, ay, z, h=0.01):
        return cyl(0, 0, z, 1.0, h, config.seg(64)).scale((ax, ay, 1.0))

    def hull(i, up=3.0):
        """i = 0: outer hull; i > 0: hull inset by i, run up past the gunwale to cut it open."""
        if i == 0:
            end = Manifold.sphere(1.0, config.seg(16)).scale((1.2, 1.1, 0.7))
            return Manifold.batch_hull([ell(bx, by, 0.0), ell(tx, ty, UD - 0.01),
                                        end.translate((UL / 2 - 1.2, 0, UD + 0.4)), end.translate((-UL / 2 + 1.2, 0, UD + 0.4))])
        return Manifold.batch_hull([ell(bx - i + sx_ * i, by - i + sy_ * i, i), ell(tx - i + sx_ * up, ty - i + sy_ * up, UD + up)])

    outer = hull(0)
    shell = outer - hull(t)
    rw = fdm_pick(0.8, 1.1)
    zr = UD - 1.6                                       # gunwale rail bottom
    rib_in = hull(t + fdm_pick(0.5, 0.6))
    ribs = [((box(x - rw / 2, x + rw / 2, -UW, UW, 0.0, zr) ^ outer) - rib_in) for x in np.arange(-UL * 0.36, UL * 0.36 + 0.1, 4.0)]
    th = fdm_pick(0.8, 1.1)
    thwarts = [box(x - 1.0, x + 1.0, -UW / 2, UW / 2, zr - th, zr) ^ outer for x in (-12.0, 0.0, 12.0)]
    k = 0.4
    rail = (ell(tx + k, ty + k, zr, 1.6) - hull(t)) ^ box(-UL * 0.42, UL * 0.42, -UW, UW, zr, UD)
    rim = box(-UL * 0.42, UL * 0.42, -UW, UW, UD - 0.4, UD + 3)         # flat gunwale; bow and stern stay raised
    return U([shell, rail] + ribs + thwarts) - rim


def _trestle(x):
    """Low trestle across the boat: a round cross bar on two splayed leg pairs."""
    br = 0.9
    lr = config.r_haft(0.55)
    parts = [rod((x, UY - 6.0, TZ), (x, UY + 6.0, TZ), br, config.seg(16))]
    for yy in (UY - 5.2, UY + 5.2):
        for sx in (-1, 1):
            parts.append(rod((x + sx * 2.0, yy, SP - 0.3), (x, yy, TZ), lr, config.seg(12)))
    return U(parts)


def _boathouse_base(rng):
    walls_keep = U([box(-BX - LX, BX + LX, BIY - 0.2, H, 0, 50), box(-BX - LX, -BIX + 0.2, -H, H, 0, 50),
                    box(BIX - 0.2, BX + LX, -H, H, 0, 50)])
    keep = U([walls_keep, box(-UL / 2 - 0.5, UL / 2 + 0.5, UY - 8.0, UY + 8.0, 0, 50)])
    parts = [snow_plate(G * 1.5, rng, keep, drifts=3, rocks=0, hy=H)]
    z0 = SP - 0.4
    wl = U([box(-BX, BX, BIY, BYB, z0, BZT), box(-BX, -BIX, BYF, BYB, z0, BZT), box(BIX, BX, BYF, BYB, z0, BZT)])
    wl = D(wl, _inner_log_lines([("x", BIY, -1, -BIX, BIX), ("y", -BIX, 1, BYF, BIY), ("y", BIX, -1, BYF, BIY)], SP, BZT))
    parts.append(wl)
    parts.append(_logs_x(-BX - LX, BX + LX, BYB, 1, z0, BZT))
    parts.append(_logs_y(BYF - LX, BYB + LX, -BX, -1, z0, BZT, LP / 2))
    parts.append(_logs_y(BYF - LX, BYB + LX, BX, 1, z0, BZT, LP / 2))
    # locating rails on the three wall tops (inner edge); the front of the ring is dropped
    parts.append(lip(-BIX, BIX, BYF - 2.0, BIY, BZT) ^ box(-BX, BX, BYF, BYB, 0, 100))
    # kayaks on brackets
    kc = BIY - 2.95
    for z in KZ:
        for x in (-KX, KX):
            parts.append(_wall_bracket(x, z))
        parts.append(_kayak().translate((0.0, kc, z - 0.7)))
    # paddles on the back wall and the left end wall
    py = BIY - fdm_pick(0.4, 0.55) + 0.1
    parts.append(_paddle((-29.8, py, SP + 2.5), (-28.6, py, SP + 28.0)))
    parts.append(_paddle((29.8, py, SP + 2.5), (28.6, py, SP + 28.0)))
    px = -BIX + fdm_pick(0.4, 0.55) - 0.1
    parts.append(_paddle((px, -8.5, SP + 2.5), (px, 2.5, SP + 24.0), double=False))
    # umiak on two trestles
    parts += [_trestle(-15.0), _trestle(15.0)]
    parts.append(_umiak().translate((0.0, UY, TZ + 0.9 - 0.3)))
    # snow drifts against the front ends of the end walls
    for sx in (-1, 1):
        parts.append(_drift(sx * (BX - 1.0), BYF - 0.4, SP - 0.1, 2.4, 1.2, fdm_pick(1.6, 1.6), 0.0))
    return U(parts) ^ box(-G * 1.5, G * 1.5, -H, H, 0, 200)


def boathouse(seed=203):
    rng = np.random.default_rng(seed)
    base = _boathouse_base(rng)
    g = lip_gap()
    groove = lip(-BIX, BIX, BYF - 2.0, BIY, BZT, grow=g) ^ box(-50, 50, BYF - 0.5, 50, 0, 100)
    roof = _snow_roof(G * 1.5 - 0.85, H - 0.2, BZT, 5.0, rng, cuts=[groove])
    return {"base": base, "roof": roof}


boathouse.open_view = (("roof",),)


# ================================================================== #204 Ice Wall Gate and segment
WY = 7.0                   # wall half-depth (14 mm wall)
ZW = SP + 34.0             # wall face top = start of the 45-degree corbel
DY = H - 0.1               # walkway half-depth
ZC = ZW + (DY - WY)        # corbel top
ZD = ZC + 1.6              # walkway top
PT, PH = 2.4, 7.0          # parapet thickness and height
CP = 12.7                  # crenel pitch (crenels centred on multiples of CP)
AW, AZ = 18.0, SP + 30.0   # passage width and clear height (under the lintel)
CH = SP + 30.0             # passage head springing (45-degree corbelled head above)


def _wall_section(x0, x1):
    """Solid wall body: 14 mm faces up to ZW, 45-degree corbels out to DY, slab to ZD."""
    cs = CrossSection([[(-WY, SP - 0.4), (WY, SP - 0.4), (WY, ZW), (DY, ZC), (DY, ZD),
                        (-DY, ZD), (-DY, ZC), (-WY, ZW)]])
    return xprism(cs, x0, x1)


def _block_cuts(x0, x1, rng, gap=()):
    """Ice-block course grooves on both wall faces (and course lines on the corbels): courses 4 mm,
    head joints every 6.35 mm, staggered half a block on alternate courses (resin only), on a
    pattern fixed to x = 0 so segments line up. Returns (cuts, proud glassy block faces)."""
    gw = fdm_pick(0.4, 0.7)
    dep = fdm_pick(0.3, 0.45)
    cuts, glass = [], []
    zs = np.arange(SP + 4.0, ZW - 0.5, 4.0)
    for sgn in (-1, 1):
        yf = sgn * WY
        yy = (min(yf, yf - sgn * dep), max(yf, yf - sgn * dep))
        for z in zs:
            cuts.append(box(x0 - 1, x1 + 1, yy[0], yy[1], z - gw / 2, z + gw / 2))
        zc = [SP] + list(zs) + [ZW]
        for k in range(len(zc) - 1):
            off = 3.175 * (k % 2)
            xs = np.arange(math.floor((x0 - off) / 6.35) * 6.35 + off, x1 + 0.01, 6.35)
            for x in xs:
                if x0 + 0.3 < x < x1 - 0.3 and not any(a - 0.5 < x < b + 0.5 for a, b in gap):
                    cuts.append(box(x - gw / 2, x + gw / 2, yy[0], yy[1], zc[k] + 0.1, zc[k + 1] - 0.1))
            for x in xs:                                         # glassy proud faces on a few blocks
                xa, xb = x + 0.5, x + 6.35 - 0.5
                if xb > x1 - 0.3 or xa < x0 + 0.3 or any(xa < b + 0.5 and xb > a - 0.5 for a, b in gap):
                    continue
                if rng.uniform() < 0.18 and not (config.FDM and k % 2):
                    za, zb = zc[k] + 0.5, zc[k + 1] - 0.5
                    if zb - za > 1.5:
                        glass.append(box(xa, xb, min(yf, yf + sgn * 0.25), max(yf, yf + sgn * 0.25), za, zb))
    if not config.FDM:                                           # course lines on the corbel slopes
        for sgn in (-1, 1):
            for f in (0.35, 0.7):
                y = sgn * (WY + f * (DY - WY))
                z = ZW + f * (DY - WY)
                cuts.append(rod((x0 - 1, y, z), (x1 + 1, y, z), gw * 0.6, config.seg(8)))
    return cuts, glass


def _walkway(x0, x1):
    """Plank walkway (planks across the wall, seams every 2.54 mm from x = 0) and the crenellated
    ice-block parapet on the outer side, merlons centred on CP/2 + k CP."""
    parts = []
    deck = box(x0, x1, -DY + PT - 0.1, DY, ZD - 0.4, ZD + 0.4)
    if not config.FDM:
        cuts = [box(x - 0.17, x + 0.17, -DY + PT - 0.2, DY + 0.1, ZD - 0.05, ZD + 1)
                for x in np.arange(math.ceil(x0 / 2.54) * 2.54, x1, 2.54) if x0 + 0.4 < x < x1 - 0.4]
        cuts += [box(x0 - 1, x1 + 1, y - 0.17, y + 0.17, ZD - 0.05, ZD + 1) for y in (-1.5, 6.0)]   # plank butt lines
        deck = D(deck, cuts)
    parts.append(deck)
    zp = ZD + PH
    par = box(x0, x1, -DY, -DY + PT, ZD - 0.4, zp)
    cw = 5.0
    cren = [box(k * CP - cw / 2, k * CP + cw / 2, -DY - 1, -DY + PT + 1, zp - 3.0, zp + 1)
            for k in range(math.floor(x0 / CP) - 1, math.ceil(x1 / CP) + 2)]
    gw = fdm_pick(0.4, 0.7)
    if not config.FDM:                                           # block joints on the parapet faces
        for yf, sg in ((-DY, -1), (-DY + PT, 1)):
            yy = (min(yf, yf - sg * 0.3), max(yf, yf - sg * 0.3))
            cren.append(box(x0 - 1, x1 + 1, yy[0], yy[1], ZD + 2.0 - gw / 2, ZD + 2.0 + gw / 2))
            for k in range(math.floor(x0 / CP) - 1, math.ceil(x1 / CP) + 2):
                xm = k * CP + CP / 2
                cren.append(box(xm - gw / 2, xm + gw / 2, yy[0], yy[1], ZD + 2.0, zp - 0.4))
    parts.append(D(par, cren))
    for k in range(math.floor(x0 / CP) - 1, math.ceil(x1 / CP) + 2):   # snow caps on the merlons
        xm = k * CP + CP / 2
        if x0 + 1.5 < xm < x1 - 1.5:
            parts.append(snow_cap(xm, -DY + PT / 2, zp - 0.1, (CP - cw) / 2 - 0.6, PT / 2 + 0.2, fdm_pick(0.7, 0.9))
                         ^ box(x0, x1, -DY - 0.3, -DY + PT + 0.3, zp - 1, zp + 3))
    return U(parts)


def _wall_drifts(x0, x1, rng, gap=()):
    parts = []
    for sgn in (-1, 1):
        x = x0 + 4.0
        while x < x1 - 4.0:
            a = rng.uniform(3.0, 5.0)
            xc = x + a
            if xc + a < x1 - 0.6 and not any(xc + a > g0 - 1.0 and xc - a < g1 + 1.0 for g0, g1 in gap):
                parts.append(_drift(xc, sgn * (WY + 0.6), SP - 0.1, a, rng.uniform(1.6, 2.4), rng.uniform(1.2, 2.2), 0.0)
                             ^ box(x0, x1, -H + 0.3, H - 0.3, 0, 20))
            x += 2 * a + rng.uniform(2.0, 6.0)
    return parts


def _gate_leaf(sx):
    """Plank gate leaf standing open against the inner (+Y) face, hinged at the passage jamb."""
    lt = fdm_pick(1.2, 1.4)
    xa, xb = sorted((sx * AW / 2, sx * (AW / 2 + 9.6)))
    z0, z1 = SP - 0.2, AZ - 0.6
    leaf = box(xa, xb, WY - 0.05, WY + lt, z0, z1)
    cuts = []
    if not config.FDM:
        cuts = [box(x - 0.17, x + 0.17, WY + lt - 0.3, WY + lt + 0.1, z0 + 0.4, z1 - 0.4) for x in np.arange(xa + 2.4, xb - 0.5, 2.4)]
    leaf = D(leaf, cuts)
    bw = fdm_min(1.4, 1.4)
    bp = fdm_pick(0.6, 0.9)
    parts = [leaf]
    for z in (z0 + 4.0, (z0 + z1) / 2, z1 - 5.0):                # battens with iron straps
        parts.append(box(xa + 0.4, xb - 0.4, WY + lt - 0.05, WY + lt + bp, z, z + bw))
    br = fdm_pick(0.55, 0.65)                                    # ring handle
    ring = Manifold.revolve(CrossSection.circle(br, config.seg(12)).translate((1.2, 0)), config.seg(24))
    ring = ring.rotate((90, 0, 0)).translate(((xa + xb) / 2 + sx * 2.5, WY + lt + bp + br - 0.1, (z0 + z1) / 2 - 1.4))
    parts.append(ring)
    return U(parts)


def _gate_frame():
    """Timber jambs and lintel on the outer face of the passage."""
    jw = 1.6
    jd = fdm_pick(1.0, 1.2)
    y0, y1 = -WY - jd, -WY + 0.3
    parts = [box(sx * AW / 2 - (jw if sx < 0 else 0), sx * AW / 2 + (jw if sx > 0 else 0), y0, y1, SP - 0.3, AZ + 1.6)
             for sx in (-1, 1)]
    parts.append(box(-AW / 2 - jw, AW / 2 + jw, y0, y1, AZ, AZ + 1.6))
    return U(parts)


def _passage_cut():
    """Passage through the whole wall: vertical jambs to CH, then a 45-degree corbelled head to a
    6 mm flat top."""
    hw = AW / 2
    ht = 3.0
    cs = CrossSection([[(-hw, SP - 1.0), (hw, SP - 1.0), (hw, CH), (ht, CH + hw - ht), (-ht, CH + hw - ht), (-hw, CH)]])
    m = Manifold.extrude(cs, 2 * H + 2).translate((0, 0, -H - 1))       # (x, z) section along Y
    return m.rotate((90, 0, 0)).rotate((0, 0, 0))


# ------------------------------------------------------------------ detail pass (ice gate)
def _lamp_post(x, y):
    """Stone lamp post flanking the gate: a squared post on a plinth carrying a shallow oil-lamp bowl with
    a low flame and a snow cap on its rim."""
    parts = [box(x - 1.8, x + 1.8, y - 1.8, y + 1.8, SP - 0.3, SP + 1.4),
             box(x - 1.1, x + 1.1, y - 1.1, y + 1.1, SP + 1.3, SP + 11.0)]
    zb = SP + 10.9
    w = fdm_pick(0.8, 1.1)
    bowl = cyl(x, y, zb, 1.4, 1.4, 24, r2=2.2) - cyl(x, y, zb + 0.7, 2.2 - w, 2, 24, r2=2.2 - w)
    flame = Manifold.batch_hull([Manifold.sphere(0.9, 12).translate((x, y, zb + 1.5)),
                                 Manifold.sphere(fdm_pick(0.25, 0.5), 8).translate((x + 0.2, y, zb + 3.4))])
    oil = cyl(x, y, zb + 0.65, 2.2 - w + 0.05, 0.5, 24)
    return U(parts + [bowl, flame, oil])


def _spear_rack(x, y_wall):
    """Spear rack against the inner (+Y) wall face: two uprights, two cross rails and four bone-tipped
    spears leaning in it."""
    pr = config.r_haft(0.55)
    yr = y_wall + 1.4
    parts = []
    for dx in (-3.0, 3.0):
        parts.append(box(x + dx - 0.6, x + dx + 0.6, y_wall - 0.2, yr + 0.6, SP - 0.3, SP + 10.0))
    for z in (SP + 3.0, SP + 9.0):
        parts.append(box(x - 3.6, x + 3.6, yr - 0.4, yr + 0.6, z - 0.5, z + 0.5))
    for k, dx in enumerate((-2.2, -0.8, 0.8, 2.2)):
        foot = (x + dx, yr + 0.9, SP - 0.1)
        top = (x + dx * 0.9, yr, SP + 17.0 - 0.6 * k)
        parts.append(rod(foot, top, config.r_haft(0.45), 10))
        parts.append(Manifold.batch_hull([Manifold.sphere(0.5, 10).translate(top),
                                          Manifold.sphere(fdm_pick(0.2, 0.4), 8).translate((top[0], top[1] - 0.1, top[2] + 2.0))]))
    return U(parts)


def _ice_wall(x0, x1, rng, gate):
    gap = ((-AW / 2 - 1.6, AW / 2 + 1.6),) if gate else ()
    keep = U([box(x0 - 1, x1 + 1, -WY - 0.5, WY + 0.5, 0, 60)] + ([box(-AW / 2 - 12, AW / 2 + 12, -H - 1, H + 1, 0, 60)] if gate else []))
    plate = snow_plate((x1 - x0) / 2 + 0.15, rng, keep, drifts=2, rocks=1, hy=H)
    cuts, glass = _block_cuts(x0, x1, rng, gap)
    body = _wall_section(x0, x1)
    parts = []
    if gate:
        pc = _passage_cut()
        if not config.FDM:                                       # sled ruts through the passage
            plate = D(plate, [box(sx * 3.2 - 0.45, sx * 3.2 + 0.45, -H - 1, H + 1, SP - 0.3, SP + 1) for sx in (-1, 1)])
        body = D(body, cuts + [pc])
        glass = [g - pc for g in glass]
        parts += [_gate_frame(), _gate_leaf(-1), _gate_leaf(1)]
        # detail pass: lamp posts flanking the gate, a spear rack inside, icicles under the outer corbel
        parts += [_lamp_post(sx * (AW / 2 + 4.6), -WY - 3.0) for sx in (-1, 1)] + [_spear_rack(27.0, WY)]
        if not config.FDM:
            r5 = np.random.default_rng(2045)
            for x in np.arange(x0 + 3.0, x1 - 2.0, 3.1):
                if abs(x) < AW / 2 + 1.0:
                    continue
                yy = -WY - float(r5.uniform(1.0, 2.6))
                parts.append(_icicle(float(x), yy, ZW + (-yy - WY) + 0.3, float(r5.uniform(1.6, 3.4))))
    else:
        body = D(body, cuts)
    parts += [plate, body] + glass + [_walkway(x0, x1)] + _wall_drifts(x0, x1, rng, gap)
    return U(parts) ^ box(x0, x1, -H, H, 0, 200)


def ice_gate(seed=204):
    rng = np.random.default_rng(seed)
    return {"base": _ice_wall(-G * 1.5 + 0.15, G * 1.5 - 0.15, rng, gate=True)}


def ice_wall(seed=2041):
    rng = np.random.default_rng(seed)
    return {"base": _ice_wall(-H + 0.15, H - 0.15, rng, gate=False)}  # noqa: E501


# ================================================================== #205 Sauna Hut
SX, SY = 23.6, 10.4                # outer wall half sizes
SIX, SIY = SX - TW, SY - TW        # inner faces (21.2, 8.0)
FL = SP + 0.8                      # floor top
SZT = FL + 33.0                    # wall top
DX0, DX1, DZ = -19.0, -10.0, FL + 30.5   # door opening
BX0, BX1 = -17.0, 6.0              # bench x range
STX0, STX1, STY0 = 9.6, SIX, 1.6   # stove footprint (to the back and right walls)


def _stone(x, y, z, r, rng):
    pts = [Manifold.sphere(r * rng.uniform(0.6, 0.85), config.seg(16)).translate((x + o[0], y + o[1], z + o[2]))
           for o in rng.normal(0, r * 0.25, (4, 3))]
    return Manifold.batch_hull(pts)


def _stove(rng):
    """Fieldstone stove in the back-right corner: a rubble core with fitted stones on the free faces,
    a fire mouth with two logs, and a heap of sauna stones on top."""
    z1 = FL + 8.5
    core = box(STX0 + 0.6, STX1 + 0.2, STY0 + 0.6, SIY + 0.2, FL - 0.2, z1)
    parts = []
    for z in np.arange(FL + 1.2, z1 - 0.6, 2.4):                  # coursed stones on the front and left faces
        for x in np.arange(STX0 + 1.4 + rng.uniform(-0.3, 0.3), STX1 - 0.8, 2.6):
            parts.append(_stone(x, STY0 + 1.1, z, 1.35, rng))
        for y in np.arange(STY0 + 2.4 + rng.uniform(-0.3, 0.3), SIY - 0.6, 2.6):
            parts.append(_stone(STX0 + 1.1, y, z, 1.35, rng))
    stove = U([core] + parts)
    mx = (STX0 + STX1) / 2
    mouth = box(mx - 2.0, mx + 2.0, STY0 - 2, STY0 + 3.6, FL + 0.1, FL + 3.6)
    stove = stove - mouth
    adds = [stove]
    lr = fdm_pick(0.6, 0.7)
    for dx, dz in ((-0.8, 0.0), (0.9, 0.0)):                      # logs in the fire mouth
        adds.append(rod((mx + dx, STY0 + 0.8, FL + lr - 0.05 + dz), (mx + dx * 0.6, STY0 + 3.6, FL + lr - 0.05 + dz), lr, config.seg(12)))
    adds.append(box(mx - 2.6, mx + 2.6, STY0 - 0.2, STY0 + 0.9, FL + 3.6, FL + 4.6))   # lintel stone
    hx, hy = (STX1 - STX0) / 2 - 1.2, (SIY - STY0) / 2 - 1.2
    adds.append(Manifold.sphere(1.0, config.seg(32)).scale((hx, hy, 1.6)).translate(((STX0 + STX1) / 2, (STY0 + SIY) / 2, z1 - 0.1))
                ^ box(STX0, STX1, STY0, SIY, z1 - 0.2, z1 + 3))
    for _ in range(16):                                           # sauna stones heaped on top
        x = rng.uniform(STX0 + 1.8, STX1 - 1.4)
        y = rng.uniform(STY0 + 1.8, SIY - 1.4)
        r = rng.uniform(0.9, 1.3)
        dome = 1.6 * (1 - ((x - (STX0 + STX1) / 2) / 7) ** 2 - ((y - (STY0 + SIY) / 2) / 5) ** 2)
        adds.append(Manifold.sphere(r, config.seg(14)).scale((1, 1, 0.8)).translate((x, y, z1 + max(0.0, dome) * 0.8 + r * 0.1)))
    return U(adds)


def _benches():
    """Two-tier plank bench along the back wall, skirted to the floor, with a birch whisk."""
    lo = box(BX0, BX1, SIY - 7.6, SIY + 0.1, FL - 0.2, FL + 7.0)
    hi = box(BX0, BX1, SIY - 3.6, SIY + 0.1, FL - 0.2, FL + 13.0)
    cuts = []
    if not config.FDM:
        for y in np.arange(SIY - 7.6 + 1.3, SIY - 3.7, 1.3):      # seat planks
            cuts.append(box(BX0 - 0.1, BX1 + 0.1, y - 0.15, y + 0.15, FL + 6.7, FL + 7.5))
        for y in np.arange(SIY - 3.6 + 1.2, SIY - 0.1, 1.2):
            cuts.append(box(BX0 - 0.1, BX1 + 0.1, y - 0.15, y + 0.15, FL + 12.7, FL + 13.5))
        for x in np.arange(BX0 + 2.6, BX1 - 0.5, 2.6):           # vertical skirt boards
            cuts.append(box(x - 0.15, x + 0.15, SIY - 7.9, SIY - 7.3, FL + 0.4, FL + 6.6))
            cuts.append(box(x - 0.15, x + 0.15, SIY - 3.9, SIY - 3.3, FL + 7.4, FL + 12.6))
    parts = [D(U([lo, hi]), cuts)]
    # nosing strips along both bench fronts
    nw = fdm_min(1.0, 1.1)
    parts.append(box(BX0, BX1, SIY - 7.6 - 0.5, SIY - 7.6 + 0.6, FL + 7.0 - nw, FL + 7.0 + 0.2))
    parts.append(box(BX0, BX1, SIY - 3.6 - 0.5, SIY - 3.6 + 0.6, FL + 13.0 - nw, FL + 13.0 + 0.2))
    # birch whisk on the upper bench: a twig bundle with a bound handle and a leafy head
    z = FL + 13.0
    hr = fdm_pick(0.55, 0.6)
    parts.append(rod((-12.0, SIY - 1.8, z + hr - 0.1), (-8.4, SIY - 1.8, z + hr - 0.1), hr, config.seg(12)))
    parts.append(cyl_x(SIY - 1.8, z + hr - 0.1, hr + 0.35, -9.6, -8.8, config.seg(16)))
    head = Manifold.sphere(1.0, config.seg(24)).scale((3.4, 1.6, 0.9)).translate((-5.6, SIY - 1.8, z + 0.7))
    parts.append(head)
    if not config.FDM:
        for dy in (-0.9, 0.0, 0.9):
            parts.append(Manifold.sphere(1.0, config.seg(16)).scale((1.1, 0.7, 0.45)).translate((-3.4, SIY - 1.8 + dy, z + 1.0)))
    return U(parts)


def _bucket_ladle(x, y):
    """Stave bucket of water with two hoops and a ladle resting in it, handle over the rim."""
    r, h = 2.2, 3.6
    wt = fdm_pick(0.7, 1.1)
    tub = cyl(x, y, FL - 0.1, r * 0.85, h, config.seg(32), r2=r) - cyl(x, y, FL + 0.7, r * 0.85 - wt, h, config.seg(32), r2=r - wt)
    water = cyl(x, y, FL + 0.5, r * 0.85 - wt + 0.05, h - 1.3, config.seg(32), r2=r - wt - 0.15)
    bh = fdm_min(0.6, 1.1)
    hoops = [cyl(x, y, FL + hh, r * (0.85 + 0.15 * hh / h) + 0.25, bh, config.seg(32)) -
             cyl(x, y, FL + hh - 1, r * 0.85 - wt + 0.1, bh + 2, config.seg(32)) for hh in (0.5, h - bh - 0.4)]
    zw = FL + h - 0.8
    cup_r = 0.95
    cup = Manifold.sphere(cup_r, config.seg(20)).scale((1, 1, 0.8)).translate((x - 0.5, y + 0.3, zw))
    hr = config.r_haft(0.45)
    handle = rod((x - 0.5, y + 0.3, zw + 0.3), (x + 3.6, y - 1.0, FL + h + 2.6), hr, config.seg(12))
    return U([tub, water, cup, handle] + hoops)


def _door_leaf():
    """Plank door standing open inward, hinged at the left jamb, flat against nothing: it stands at
    right angles to the front wall."""
    lt = fdm_pick(1.2, 1.4)
    x0 = DX0 + 0.2
    y0, y1 = -SIY - 0.1, -SIY + (DX1 - DX0) - 0.4
    leaf = box(x0, x0 + lt, y0, y1, FL - 0.2, DZ - 0.6)
    if not config.FDM:
        leaf = D(leaf, [box(x0 + lt - 0.3, x0 + lt + 0.1, y - 0.17, y + 0.17, FL + 0.3, DZ - 1.0) for y in np.arange(y0 + 2.2, y1 - 0.5, 2.2)])
    bw = fdm_min(1.2, 1.2)
    parts = [leaf]
    for z in (FL + 4.0, DZ - 6.0):                                # ledges on the inner face
        parts.append(box(x0 + lt - 0.05, x0 + lt + fdm_pick(0.6, 0.9), y0 + 0.6, y1 - 0.6, z, z + bw))
    parts.append(rod((x0 + lt + 0.6, y1 - 1.6, FL + 14.0), (x0 + lt + 0.6, y1 - 1.6, FL + 17.0), config.r_haft(0.45), config.seg(12)))
    parts.append(box(x0 + lt - 0.05, x0 + lt + 0.7, y1 - 2.1, y1 - 1.1, FL + 13.6, FL + 14.4))
    parts.append(box(x0 + lt - 0.05, x0 + lt + 0.7, y1 - 2.1, y1 - 1.1, FL + 16.6, FL + 17.4))
    return U(parts)


def _sauna_base(rng):
    keep = box(-SX - LX - 0.3, SX + LX + 0.3, -SY - 2.0, SY + LX + 0.3, 0, 60)
    parts = [snow_plate(G, rng, keep, drifts=2, rocks=0, hy=H)]
    z0 = SP - 0.4
    shell = box(-SX, SX, -SY, SY, z0, SZT) - box(-SIX, SIX, -SIY, SIY, FL, SZT + 1)
    logs = _log_ring(SX, SY, z0, SZT)
    door = box(DX0, DX1, -SY - 2, -SIY + 0.5, FL, DZ)
    vent = box(SX - 4, SX + 3, -2.0, 2.0, FL + 19.0, FL + 23.0)
    lines = _inner_log_lines([("x", -SIY, 1, -SIX, SIX), ("x", SIY, -1, -SIX, SIX), ("y", -SIX, 1, -SIY, SIY), ("y", SIX, -1, -SIY, SIY)], FL, SZT)
    walls = D(U([shell, logs]), [door, vent] + lines)
    parts.append(walls)
    # floor planks
    if not config.FDM:
        parts[-1] = D(parts[-1], [box(-SIX, SIX, y - 0.15, y + 0.15, FL - 0.3, FL + 0.1) for y in np.arange(-SIY + 2.6, SIY - 0.5, 2.6)])
    # door frame (jambs and lintel cover the log ends) and a step log
    jw = 1.2
    jy0, jy1 = -SY - 1.0, -SIY
    parts += [box(DX0 - jw, DX0, jy0, jy1, FL - 0.4, DZ + 1.4), box(DX1, DX1 + jw, jy0, jy1, FL - 0.4, DZ + 1.4),
              box(DX0 - jw, DX1 + jw, jy0, jy1, DZ, DZ + 1.4)]
    parts.append(cyl_x(-SY - 1.2, SP + 0.5, 0.9, DX0 - 0.6, DX1 + 0.6, config.seg(16)))
    parts.append(snow_cap(DX1 + 0.2, -SY - 1.2, SP + 1.2, 1.4, 0.6, 0.5))
    # vent frame
    vw = fdm_min(0.8, 1.0)
    parts.append(box(SX - 0.4, SX + 1.0, -2.0 - vw, 2.0 + vw, FL + 19.0 - vw, FL + 23.0 + vw) - box(SX - 1, SX + 2, -2.0, 2.0, FL + 19.0, FL + 23.0))
    parts += [_door_leaf(), _benches(), _stove(rng), _bucket_ladle(4.0, -3.2)]
    # snow caps on the projecting log ends at the four corners (top course)
    zc = z0 + LR + LP * math.floor((SZT - z0 - 2 * LR) / LP) + LR
    for sx in (-1, 1):
        for sy in (-1, 1):
            parts.append(snow_cap(sx * (SX + 0.6), sy * (SY - 0.4), zc - 0.4, 0.9, 1.2, 0.6))
    # lip for the roof
    parts.append(lip(-SIX, SIX, -SIY, SIY, SZT))
    return U(parts) ^ box(-G, G, -H, H, 0, 200)


def sauna(seed=205):
    rng = np.random.default_rng(seed)
    base = _sauna_base(rng)
    rise, e = 6.0, 2.0
    ry = H - 0.2
    top = lambda y: SZT + e + rise * (1 - abs(y) / ry)
    vx, vy, vw = 15.0, 4.6, 4.4
    zv = top(vy + vw / 2) - 0.5
    vent = box(vx - vw / 2, vx + vw / 2, vy - vw / 2, vy + vw / 2, zv, top(vy - vw / 2) + 3.6)
    if not config.FDM:
        vent = D(vent, [box(vx - vw / 2 - 0.1, vx + vw / 2 + 0.1, vy - vw / 2 - 0.1, vy + vw / 2 + 0.1, z - 0.17, z + 0.17)
                        - box(vx - vw / 2 + 0.3, vx + vw / 2 - 0.3, vy - vw / 2 + 0.3, vy + vw / 2 - 0.3, z - 1, z + 1)
                        for z in np.arange(zv + 1.4, top(vy - vw / 2) + 3.2, 1.3)])
    vent = D(vent, [box(vx - 1.0, vx + 1.0, vy - 1.0, vy + 1.0, top(vy - vw / 2) + 1.6, top(vy - vw / 2) + 5)])
    cap = snow_cap(vx, vy, top(vy - vw / 2) + 3.5, vw / 2 + 0.3, vw / 2 + 0.3, 0.8) - cyl(vx, vy, 0, 1.0, 100, config.seg(16))
    roof = _snow_roof(G - 0.85, ry, SZT, rise, rng, e=e, cuts=[lip(-SIX, SIX, -SIY, SIY, SZT, grow=lip_gap())], extra=[vent, cap])
    return {"base": base, "roof": roof}


sauna.open_view = (("roof",),)
sauna.open_el = 80.0


ARCTIC_WORKS = {
    "arctic_boathouse": ("Kayak Boathouse", (3, 1), boathouse),
    "arctic_ice_gate": ("Ice Wall Gate", (3, 1), ice_gate),
    "arctic_ice_wall": ("Ice Wall Segment", (1, 1), ice_wall),
    "arctic_sauna": ("Sauna Hut", (2, 1), sauna),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/arctic_works.py",
#  "items": [
#   {"id": "village:arctic_boathouse", "name": "Kayak Boathouse", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/arctic_boathouse.jpg", "function": "boathouse",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_ice_gate", "name": "Ice Wall Gate", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/arctic_ice_gate.jpg", "function": "ice_gate",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_ice_wall", "name": "Ice Wall Segment", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/arctic_ice_wall.jpg", "function": "ice_wall",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_sauna", "name": "Sauna Hut", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/arctic_sauna.jpg", "function": "sauna",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}}
#  ]}
# ///

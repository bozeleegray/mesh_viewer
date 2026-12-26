"""Coastal Fishing Village (#251): Harbor Master's Office (#254), Lighthouse (#255) and Stone Quay (#256).
Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Water base from swamp.py; shingle plate, rubble walls, lobster pots and floats from coast_kit.py;
wall shells, openings and gable roofs from vkit.py. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.coast_kit import SH, glass_float as _kit_float, pot_stack, rubble_walls, shingle_plate
from village.swamp import WATER, water_plate
from village.swamp_walks import _coil
from village.vkit import (CLEAR, FLOOR, G, T, D, U, box, cyl, cyl_x, cyl_y, floorboards, gable_roof, on_face,
                          prism, rod, stone_texture)
from village.vkit_fit import make_room


def glass_float(x, y, z):
    """The kit's glass float in its rope cage (resin only: in FDM the 0.6 mm cage bands are too thin)."""
    return None if config.FDM else _kit_float(x, y, z)


def _hull(*parts):
    return Manifold.batch_hull(list(parts))


# ------------------------------------------------------------------ Stone Quay (#256)
QZ = 16.0       # quay deck top (about 0.9 m above the water at heroic scale)
QF = -2.7       # quay face line, tile-local: deck behind it (+Y), water in front (-Y)
COPE = 3.0      # coping course height; it stands 0.6 mm proud of the face on a 45-degree weathering


def _quay_block(x0, x1, y0, y1, grow_x1=False):
    """Solid ashlar quay block over the rectangle x0..x1, y0..y1 from the plate to QZ. The coping
    course at the top stands 0.6 mm proud of the front face (y0) and, with grow_x1, of the side face
    (x1), on a 45-degree weathering so it prints without support."""
    g = 0.6
    lo = box(x0, x1, y0, y1, 0.0, QZ - COPE)
    hi = box(x0, x1 + (g if grow_x1 else 0.0), y0 - g, y1, QZ - COPE + g, QZ)
    return _hull(lo, hi)


def _ashlar(L, rng):
    """Coursed ashlar face texture in face-local coords (u along the face, y < 0 outward), from the
    water line up to the coping."""
    return stone_texture(L, WATER - 0.4, QZ - COPE - 0.4, rng, course=(3.2, 3.6), length=(5.5, 8.5), gap=0.4,
                         proud=fdm_pick((0.35, 0.6), (0.45, 0.7)), quoins=False)


def _coping_joints(xs, y0):
    """Joints across the coping at x in xs: a groove on the deck top and down the proud face."""
    out = []
    for x in xs:
        out.append(box(x - 0.17, x + 0.17, y0 - 1.0, y0 + COPE, QZ - 0.35, QZ + 1))
        out.append(box(x - 0.17, x + 0.17, y0 - 1.0, y0 - 0.25, QZ - COPE, QZ + 1))
    return out


def _deck_flags(x0, x1, y0, y1, rng, size=None):
    """Flagstone joints on the deck top over x0..x1, y0..y1 (courses along X, staggered cross joints).
    FDM: larger flags, so fewer shallow groove walls."""
    size = size or fdm_pick(4.8, 7.0)
    g = []
    for k, y in enumerate(np.arange(y0, y1 - 1.0, size)):
        if y > y0:
            g.append(box(x0, x1, y - 0.18, y + 0.18, QZ - 0.3, QZ + 1))
        for x in np.arange(x0 + rng.uniform(1.0, size), x1 - 1.0, size * 1.3):
            g.append(box(x - 0.18, x + 0.18, y, min(y + size, y1), QZ - 0.3, QZ + 1))
    return g


def _bollard(x, y, z=QZ):
    """Cast-iron bollard: a footing flange, a waisted post and a domed head whose 45-degree flare
    prints without support."""
    r = 1.6
    seg = config.seg(32)
    foot = cyl(x, y, z - 0.1, 2.1, 0.7, seg)
    post = cyl(x, y, z + 0.5, r, 3.4, seg, r2=r * 0.92)
    flare = _hull(cyl(x, y, z + 3.8, r * 0.92, 0.01, seg), cyl(x, y, z + 4.4, r * 0.92 + 0.6, 0.6, seg))
    dome = Manifold.sphere(r * 0.92 + 0.6, seg).scale((1, 1, 0.45)).translate((x, y, z + 5.0))
    return U([foot, post, flare, dome])


def _mooring_ring(u, zc, y_face, along="x"):
    """Iron mooring ring hanging flat against a quay face from a staple plate. along: 'x' for a face
    on the plane y = y_face (outward -Y), 'y' for a face on the plane x = y_face (outward +X)."""
    t = fdm_min(0.7, 1.1)
    ro, rw = 2.1, fdm_min(0.7, 1.1)
    ring = cyl_y(0, zc - ro + 0.3, ro, -t, 0.2, config.seg(32)) - cyl_y(0, zc - ro + 0.3, ro - rw, -t - 1, 1, config.seg(32))
    plate = box(-1.3, 1.3, -fdm_min(0.6, 1.1), 0.2, zc - 0.4, zc + 2.0)
    m = U([ring, plate])
    if along == "x":
        return m.translate((u, y_face, 0))
    return m.rotate((0, 0, 90)).translate((y_face, u, 0))


def _quay_straight(rng, L=2 * G):
    """Straight quay piece (L long, 1 square deep) centred on the origin: deck, coping, ashlar face,
    a flight of steps down to the water along the face, two bollards and two mooring rings."""
    hx, hy = L / 2, G / 2 - 0.2
    plate = water_plate(L / G, 1, rng)
    block = _quay_block(-hx, hx, QF, hy)
    face = _ashlar(L, rng).translate((0, QF, 0))
    # steps along the face, landing at the deck edge on the left and running down to the water
    n, tread, sw = 6, 3.2, 6.2
    rise = (QZ - WATER - 0.6) / n
    xs = -hx + 13.0
    steps = []
    for k in range(n):
        zt = QZ - (k + 1) * rise
        steps.append(box(xs + k * tread, xs + (k + 1) * tread + (0.0 if k < n - 1 else 0.6), QF - sw, QF + 0.1, 0.0, zt))
    # a 45-degree weathered cheek along the outer edge of the flight keeps the steps from looking pasted on
    steps.append(box(xs - 0.6, xs, QF - sw, QF + 0.1, 0.0, QZ - COPE + 0.6))
    flight = U(steps)
    # tread joints: a shallow groove at the nosing of each step
    nose = [box(xs + k * tread - 0.17, xs + k * tread + 0.17, QF - sw - 1, QF, QZ - (k + 1) * rise - 0.3, QZ)
            for k in range(1, n)]
    flight = D(flight, nose)
    cuts = _coping_joints(np.arange(-hx + 5.5, hx - 1.0, 6.4), QF)
    cuts += _deck_flags(-hx, hx, QF + COPE, hy, rng)
    body = D(U([block, face]), cuts)
    adds = [_bollard(-hx + 6.5, QF + 3.8), _bollard(hx - 9.0, QF + 3.8),
            _mooring_ring(-hx + 4.0, QZ - COPE - 2.4, QF - 0.3), _mooring_ring(hx - 6.0, QZ - COPE - 2.4, QF - 0.3)]
    # cargo on the deck: lobster pots, a rope coil and a glass float
    adds.append(pot_stack(4.0, 6.5, yaw=-6.0, z=QZ))
    adds.append(_coil(13.0, 6.0, QZ - 0.1, 3.2, turns=3))
    adds.append(glass_float(-4.0, 8.0, QZ))
    return U([plate, body, flight] + adds)


def _quay_corner(rng):
    """Outer corner piece (1 square) centred on the origin: the deck turns the corner at (-QF, QF), so
    a straight piece fits on its west side and a straight piece turned 90 degrees on its north side.
    Ashlar on both faces with long quoins at the arris, a bollard on the corner and a ring on the east face."""
    h = G / 2 - 0.2
    xf = -QF
    plate = water_plate(1, 1, rng)
    block = _quay_block(-h, xf, QF, h, grow_x1=True)
    front = _ashlar(xf + h, rng).translate(((xf - h) / 2, QF, 0))
    side = _ashlar(h - QF, rng).rotate((0, 0, 90)).translate((xf, (h + QF) / 2, 0))
    # quoins: long and short dressed blocks alternating on the arris
    quoins = []
    gap = 0.4
    for k, z in enumerate(np.arange(WATER - 0.4, QZ - COPE - 1.0, 3.4)):
        zt = min(z + 3.4, QZ - COPE - 0.4)
        lf, ls = (6.0, 3.0) if k % 2 == 0 else (3.0, 6.0)
        quoins.append(box(xf - lf, xf + 0.5, QF - 0.5, QF + 0.3, z + gap / 2, zt - gap / 2))
        quoins.append(box(xf - 0.3, xf + 0.5, QF - 0.5, QF + ls, z + gap / 2, zt - gap / 2))
    cuts = _coping_joints(np.arange(-h + 4.0, xf - 2.0, 6.4), QF)
    cuts += [box(xf - 1.0, xf + 1.0 + 0.6, y - 0.17, y + 0.17, QZ - 0.35, QZ + 1) for y in np.arange(QF + 6.0, h - 1.0, 6.4)]
    cuts += [box(xf + 0.25, xf + 1.6, y - 0.17, y + 0.17, QZ - COPE, QZ + 1) for y in np.arange(QF + 6.0, h - 1.0, 6.4)]
    cuts += _deck_flags(-h, xf - COPE, QF + COPE, h, rng)
    body = D(U([block, front, side] + quoins), cuts)
    adds = [_bollard(xf - 4.0, QF + 4.0), _mooring_ring(-1.0, QZ - COPE - 2.4, xf + 0.3, along="y")]
    adds.append(_iron_ladder(xf + 0.3, 7.0))
    adds.append(_coil(-6.0, 6.5, QZ - 0.1, 3.2, turns=3))
    adds.append(glass_float(-1.5, 9.5, QZ))
    return U([plate, body] + adds)


def _iron_ladder(x_face, yc, w=5.0):
    """Iron ladder on an east-facing quay face (plane x = x_face) from the water to the deck: two
    stiles stood off the face on stays and rungs every 2.6 mm, the stiles bent over the coping."""
    rs, rr = config.r_haft(0.5), config.r_haft(0.45)
    xo = x_face + 1.4
    parts = []
    for y in (yc - w / 2, yc + w / 2):
        parts.append(rod((xo, y, WATER - 0.4), (xo, y, QZ + 1.6), rs, config.seg(12)))
        parts.append(rod((xo, y, QZ + 1.6), (x_face - 1.5, y, QZ + 1.6), rs, config.seg(12)))
        parts.append(rod((x_face - 1.5, y, QZ + 1.6), (x_face - 1.5, y, QZ - 0.2), rs, config.seg(12)))
        for z in (WATER + 3.0, QZ - COPE - 1.5):
            parts.append(rod((x_face - 0.2, y, z), (xo, y, z), rr, config.seg(12)))
    for z in np.arange(WATER + 1.6, QZ, 2.6):
        parts.append(rod((xo, yc - w / 2, z), (xo, yc + w / 2, z), rr, config.seg(12)))
    return U(parts)


def coast_quay(seed=256):
    """Modular stone harbor quay, 3x1 in two pieces: a 2-square straight with a flight of steps down to
    the water and a 1-square outer corner. The deck stands 16 mm above the water base on a coursed
    ashlar face with a proud coping, iron bollards on the deck and mooring rings on the face. Every
    piece meets its neighbours at the same deck height and face line, so straights and corners chain
    into any length of quay or a pier head."""
    rng = np.random.default_rng(seed)
    straight = _quay_straight(rng).translate((-G / 2, 0, 0))
    corner = _quay_corner(np.random.default_rng(seed + 1)).translate((G, 0, 0))
    return {"straight": straight, "corner": corner}


# ------------------------------------------------------------------ Harbor Master's Office (#254)
PZ = 6.0        # top of the low harbor-side hardstanding the office stands on
HF = -17.0      # hardstanding face line: the harbor water lies in front of it


def _bay_window(cx, cy, p0, p1, z0, z1, w):
    """Window in a straight bay face running p0 -> p1 (plan, outer face) of a bay centred at (cx, cy):
    (through-cut, mullion and transom bars) in world. The bars stand in the middle of the wall."""
    p0, p1 = np.asarray(p0, float), np.asarray(p1, float)
    c = (p0 + p1) / 2
    t = (p1 - p0) / np.linalg.norm(p1 - p0)
    n = np.array([-t[1], t[0]])
    s = 1.0 if np.dot(n, c - np.array([cx, cy])) > 0 else -1.0       # +1: local +y points outward
    ang = math.degrees(math.atan2(t[1], t[0]))
    ya, yb = sorted((-s * (T + 1.5), s * 1.5))
    cut = box(-w / 2, w / 2, ya, yb, z0, z1)
    mf = max(1.0, config.min_feature())
    bd = fdm_pick(0.5, 0.7)
    yb0, yb1 = sorted((-s * (T / 2 - bd), -s * (T / 2 + bd)))
    zt_ = (z0 + z1) / 2 + 1.5
    bars = [box(-w / 2, w / 2, yb0, yb1, zt_ - mf / 2, zt_ + mf / 2)]
    if w >= 4.0:          # a narrow light keeps only its transom
        bars.append(box(-mf / 2, mf / 2, yb0, yb1, z0, z1))
    bars = U(bars)
    xf = lambda m: m.rotate((0, 0, ang)).translate((c[0], c[1], 0))
    return xf(cut), xf(bars ^ cut)


def _signal_mast(x, y, z):
    """Signal mast standing on a stone footing at (x, y, z): a square plinth with a locating peg
    below, a tapering pole held by two stays, a yard (along Y) near the top with two signal hoists of
    two flags each hanging from its arms, and a truck ball with a finial."""
    hm = 64.0
    r0, r1 = fdm_pick(1.4, 1.5), fdm_pick(0.9, 1.0)
    seg = config.seg(40)
    parts = [box(x - 3.2, x + 3.2, y - 3.2, y + 3.2, z, z + 2.0),
             cyl(x, y, z - 3.0, 1.6, 3.1, seg),                                           # peg
             cyl(x, y, z + 1.9, r0, hm - 1.9, seg, r2=r1)]
    zy = z + hm - 7.0
    rr = config.r_haft(0.55)
    parts.append(rod((x, y - 9.0, zy), (x, y + 9.0, zy), rr, config.seg(12)))            # yard
    for sy in (-1, 1):                                                                  # stays to the plinth
        parts.append(rod((x, y + sy * 2.6, z + 1.9), (x, y, z + 30.0), config.r_haft(0.5), config.seg(12)))
    parts.append(Manifold.sphere(1.5, seg).translate((x, y, z + hm + 0.6)))             # truck
    parts.append(cyl(x, y, z + hm + 1.8, fdm_pick(0.5, 0.6), 2.2, 12))
    tf = fdm_min(0.7, 1.1)
    for k, ya in enumerate((-8.0, 8.0)):
        zl = zy
        parts.append(rod((x, y + ya, zy), (x, y + ya, zy - 1.6), config.r_haft(0.45), config.seg(10)))
        zl = zy - 1.6
        for j in range(2):
            fw, fh = 5.0, 4.0
            flag = box(x - tf / 2, x + tf / 2, y + ya - fw / 2, y + ya + fw / 2, zl - fh, zl)
            pat = (k + j) % 3
            if pat == 0:      # a cross on the flag, standing proud on both faces
                flag = U([flag, box(x - tf / 2 - 0.4, x + tf / 2 + 0.4, y + ya - 0.6, y + ya + 0.6, zl - fh, zl),
                          box(x - tf / 2 - 0.4, x + tf / 2 + 0.4, y + ya - fw / 2, y + ya + fw / 2, zl - fh / 2 - 0.6, zl - fh / 2 + 0.6)])
            elif pat == 1:    # halved flag: the fly half stands proud
                flag = U([flag, box(x - tf / 2 - 0.4, x + tf / 2 + 0.4, y + ya, y + ya + fw / 2, zl - fh, zl)])
            else:             # bordered flag
                flag = U([flag, D(box(x - tf / 2 - 0.4, x + tf / 2 + 0.4, y + ya - fw / 2, y + ya + fw / 2, zl - fh, zl),
                                  [box(x - 2, x + 2, y + ya - fw / 2 + 1.0, y + ya + fw / 2 - 1.0, zl - fh + 1.0, zl - 1.0)])])
            parts.append(flag)
            zl -= fh + 0.8
            if j == 0:
                parts.append(rod((x, y + ya, zl + 0.9), (x, y + ya, zl - 0.1), config.r_haft(0.45), config.seg(10)))
        # halyard from the foot of the hoist down to a cleat on the mast
        parts.append(rod((x, y + ya, zl + 0.9), (x, y + np.sign(ya) * 1.2, z + 12.0), config.r_haft(0.45), config.seg(10)))
    for sy in (-1, 1):   # cleats
        ya0, ya1 = sorted((y + sy * (r0 - 0.3), y + sy * (r0 + 0.9)))
        yb0, yb1 = sorted((y + sy * (r0 - 0.3), y + sy * (r0 + 0.4)))
        parts.append(_hull(box(x - 0.6, x + 0.6, ya0, ya1, z + 11.0, z + 13.0), box(x - 0.6, x + 0.6, yb0, yb1, z + 10.3, z + 13.7)))
    # iron bands where the stays and the yard meet the mast
    for zb, rb in ((z + 29.0, r0 * 0.75 + 0.6), (zy - 1.2, r1 + 0.75)):
        parts.append(cyl(x, y, zb, rb, fdm_min(0.9, 1.1), seg))
    # pennant streaming from the truck: a thin tapering triangle with a slight wave
    tp = fdm_min(0.7, 1.1)
    zt = z + hm - 1.2
    pen = []
    for k in range(3):
        y0, y1 = 0.6 + k * 3.0, 0.6 + (k + 1) * 3.0
        h0, h1 = 2.4 * (1 - k / 3) + 0.4, 2.4 * (1 - (k + 1) / 3) + 0.4
        dx = 0.4 * (1 if k % 2 else -1)
        pen.append(_hull(box(x - tp / 2, x + tp / 2, y + y0, y + y0 + 0.01, zt - h0, zt),
                         box(x - tp / 2 + dx, x + tp / 2 + dx, y + y1, y + y1 + 0.01, zt - h1, zt)))
    parts += pen
    return U(parts)


def _tide_board(x, y_face, z_top):
    """Tide board on the hardstanding face (plane y = y_face): a plank from the plate to above the
    coping, graduated with long and short notches, standing on two iron straps."""
    tb = fdm_min(1.0, 1.2)
    b = box(x - 1.8, x + 1.8, y_face - tb, y_face + 0.2, 0.6, z_top)
    notches = []
    for k, z in enumerate(np.arange(1.6, z_top - 1.0, 1.2)):
        L = 2.6 if k % 4 == 0 else 1.3
        notches.append(box(x - 1.8 - 0.1, x - 1.8 + L, y_face - tb - 0.5, y_face - tb + 0.3, z - 0.2, z + 0.2))
    straps = [box(x - 2.4, x + 2.4, y_face - tb - fdm_pick(0.5, 1.0), y_face, z, z + fdm_min(0.8, 1.2)) for z in (3.0, z_top - 2.5)]
    cap = _hull(box(x - 1.8, x + 1.8, y_face - tb, y_face + 0.2, z_top - 0.01, z_top),
                box(x - 2.4, x + 2.4, y_face - tb - 0.6, y_face + 0.2, z_top + 0.6, z_top + 1.4))
    return U([D(b, notches), cap] + straps)


def _chart_rack(xw, y0, y1, z, h, depth=3.0):
    """Chart rack against the wall x = xw (rack toward +x): a carcass of 3 x 2 pigeonholes, each
    holding two or three rolled charts lying along x."""
    ft = fdm_pick(0.6, 1.3)
    r = fdm_pick(0.45, 0.6)
    case = box(xw - 0.01, xw + depth, y0, y1, z - 0.1, z + h)
    rows, cols = 3, 2
    ph, pw = (h - ft) / rows, (y1 - y0 - ft) / cols
    cuts, rolls = [], []
    for i in range(rows):
        for j in range(cols):
            za, zb = z + ft + i * ph, z + (i + 1) * ph
            ya, yb = y0 + ft + j * pw, y0 + (j + 1) * pw
            cuts.append(box(xw + 0.6, xw + depth + 1, ya, yb, za, zb))
            if config.FDM:             # FDM: one thicker roll per hole (adjacent rolls would leave crevices)
                rolls.append(cyl_x((ya + yb) / 2, za + 0.7, 0.75, xw + 0.5, xw + depth + 0.6, config.seg(12)))
                continue
            n = 3 if (i + j) % 2 == 0 else 2
            for k in range(n):
                yy = ya + r + 0.1 + k * (yb - ya - 2 * r - 0.2) / max(n - 1, 1)
                rolls.append(cyl_x(yy, za + r - 0.05, r, xw + 0.5, xw + depth + 0.6, config.seg(12)))
    return U([D(case, cuts)] + rolls)


def _framed_chart(x0, x1, yw, z0, z1):
    """Framed harbour chart on the wall y = yw (proud toward -y): a frame, the sheet sunk inside it,
    and raised coast lines and a compass rose."""
    fw, ft = fdm_pick(0.8, 1.3), fdm_pick(0.8, 1.1)
    frame = box(x0, x1, yw - ft, yw + 0.01, z0, z1) - box(x0 + fw, x1 - fw, yw - ft - 1, yw - 0.4, z0 + fw, z1 - fw)
    if config.FDM:                     # FDM: frame and sheet only (the sub-line coast relief is left out)
        return frame
    lw = fdm_pick(0.5, 0.8)
    coast = [box(x0 + fw, x0 + fw + 3.4, yw - 0.75, yw - 0.39, z0 + fw, z1 - fw),                 # land
             box(x0 + fw + 3.39, x0 + fw + 5.6, yw - 0.75, yw - 0.39, z0 + fw, z0 + fw + 2.6),
             box(x0 + fw + 5.0, x1 - fw, yw - 0.75, yw - 0.39, z1 - fw - lw, z1 - fw)]
    xc, zc = x1 - fw - 2.0, z0 + fw + 2.0
    rose = [box(xc - lw / 2, xc + lw / 2, yw - 0.75, yw - 0.39, zc - 1.4, zc + 1.4),
            box(xc - 1.4, xc + 1.4, yw - 0.75, yw - 0.39, zc - lw / 2, zc + lw / 2)]
    return U([frame] + coast + rose)


def _oilskin_pegs(xw, y, z):
    """Peg rail on the wall x = xw (toward -x) with an oilskin coat hanging from one peg and a
    sou'wester hat on the other."""
    rail = box(xw - fdm_pick(0.8, 1.2), xw + 0.01, y - 3.4, y + 3.4, z, z + 1.2)
    ct = fdm_pick(1.2, 1.5)
    pegs = [box(xw - 2.0, xw, yy - 0.4, yy + 0.4, z + 0.2, z + 1.0) for yy in (y - 1.8, y + 1.8)]
    coat = _hull(box(xw - ct, xw + 0.01, y - 2.8, y - 0.8, z - 0.01, z + 0.6),
                 box(xw - ct - 0.4, xw + 0.01, y - 3.6, y + 0.0, z - 9.5, z - 9.0))
    bt = fdm_pick(0.6, 1.1)
    hat = U([cyl_x(y + 1.8, z + 0.6, 1.7, xw - 0.4 - bt, xw - 0.4, config.seg(24)),
             cyl_x(y + 1.8, z + 0.9, 1.1, xw - 2.4 - fdm_pick(0, 0.5), xw - 0.4 - bt + 0.01, config.seg(24))])
    return U([rail, coat, hat] + pegs)


def _desk_lantern(x, y, z):
    """Hurricane lantern standing on a desk: foot, glass body, cap and a ring handle stub."""
    if config.FDM:                     # FDM: one turned body (foot and cap rims are below the line width)
        return U([cyl(x, y, z - 0.01, 0.9, 2.3, config.seg(16)), cyl(x, y, z + 2.28, 0.9, 0.9, config.seg(16), r2=0.45)])
    return U([cyl(x, y, z - 0.01, 0.9, 0.5, config.seg(16)), cyl(x, y, z + 0.49, 0.7, 1.8, config.seg(16)),
              cyl(x, y, z + 2.28, 0.9, 0.5, config.seg(16), r2=0.4), cyl(x, y, z + 2.77, 0.3, 0.6, config.seg(12))])


@make_room(("mast", "office"))
def coast_harbormaster(seed=254):
    """Harbor master's office, 2x2, on a low ashlar hardstanding above a strip of harbor water. Rubble
    walls with a canted stone bay window facing the harbor (three glazed lights under a lead-roofed
    lean-to), a stone-dressed door and small windows. On the hardstanding: a signal mast (separate
    print on a pegged plinth) with a yard and two hoists of signal flags; on the quay face a graduated
    tide board. Inside: floorboards, a desk with a ledger and a lantern, a stool, a chart chest, a
    telescope on a stand in the bay, a chart rack of rolled charts, a framed harbour chart over the desk
    and an oilskin and a sou'wester on pegs by the door. Pieces: office, mast and a removable 45-degree slate roof with a chimney."""
    rng = np.random.default_rng(seed)
    hx = G - 0.2
    # ---- base: water strip in front of a low ashlar hardstanding
    plate = water_plate(2, 2, rng)
    g = 0.6
    hard = _hull(box(-hx, hx, HF, hx, 0.0, PZ - 1.8), box(-hx, hx, HF - g, hx, PZ - 1.8 + g, PZ))
    # one course of ashlar under the coping (resin); in FDM that 1.4 mm band would be all thin edges,
    # so the face is left plain with only the coping joints
    face = None if config.FDM else stone_texture(2 * hx, WATER - 0.4, PZ - 2.2, rng, course=(1.6, 1.8), length=(5.0, 8.0),
                                                  gap=0.4, proud=(0.35, 0.55), quoins=False).translate((0, HF, 0))
    cuts = _coping_joints(np.arange(-hx + 4.0, hx - 1.0, 6.4), HF)
    cuts = [c.translate((0, 0, PZ - QZ)) for c in cuts]
    # cobbles on the hardstanding: joints in staggered courses
    cy_, cx_ = fdm_pick((2.4, 3.0), (4.8, 6.0))     # FDM: larger setts, fewer shallow groove walls
    for k, y in enumerate(np.arange(HF + 1.8 + cy_, hx - 0.5, cy_)):
        cuts.append(box(-hx, hx, y - 0.17, y + 0.17, PZ - 0.3, PZ + 1))
        for xx in np.arange(-hx + (k % 2) * cx_ / 2, hx, cx_):
            cuts.append(box(xx - 0.17, xx + 0.17, y - cy_, y, PZ - 0.3, PZ + 1))
    base = D(U([plate, hard, face]), cuts)

    # ---- office
    w, d, hw = 34.0, 22.0, 36.0
    bx, by = -5.0, 3.0
    yf = -d / 2
    faces = {"front": [{"kind": "door", "u": 10.5, "z0": FLOOR, "w": 9.0, "h": 31.0}],
             "back": [{"kind": "window", "u": -5.0, "z0": 17.0, "w": 6.0, "h": 9.0, "shutters": False}],
             "left": [{"kind": "window", "u": 0.0, "z0": 17.0, "w": 6.0, "h": 9.0, "shutters": False}],
             "right": [{"kind": "window", "u": -1.0, "z0": 17.0, "w": 5.0, "h": 8.0, "shutters": False}]}
    body = rubble_walls(w, d, hw, faces, rng) - floorboards(w, d, FLOOR, pitch=2.8)
    # canted bay window on the front wall
    u0, zs, zb = -6.0, 13.0, 29.0
    outer = [(u0 - 8.0, yf + 0.5), (u0 + 8.0, yf + 0.5), (u0 + 4.5, yf - 5.0), (u0 - 4.5, yf - 5.0)]
    inner = [(u0 - 5.6, yf + T + 0.5), (u0 + 5.6, yf + T + 0.5), (u0 + 2.6, yf - 5.0 + T), (u0 - 2.6, yf - 5.0 + T)]
    Az = np.eye(3)
    bay = prism(outer, 0.0, zb, A=Az)
    plinth = _hull(prism(outer, 0.0, zs - 1.6, A=Az),
                   prism([(a, b + (0.0 if b > yf else -0.6)) for a, b in [(u0 - 8.6, yf + 0.5), (u0 + 8.6, yf + 0.5),
                                                                         (u0 + 4.8, yf - 5.0), (u0 - 4.8, yf - 5.0)]],
                         zs - 1.0, zs, A=Az))                                               # sill band, 45-degree under
    hollow = prism(inner, zs, zb - 1.8, A=Az)
    through = box(u0 - 5.6, u0 + 5.6, yf - 1.0, yf + T + 1.0, zs, zb - 1.8)
    # lights kept inside the hollow's faces, so no sliver of wall is left beside a jamb
    wins = [_bay_window(u0, yf - 1.0, outer[3], outer[2], zs + 1.2, zb - 3.4, 4.8),
            _bay_window(u0, yf - 1.0, outer[0], outer[3], zs + 1.2, zb - 3.4, 2.4),
            _bay_window(u0, yf - 1.0, outer[2], outer[1], zs + 1.2, zb - 3.4, 2.4)]
    lead = _hull(prism(outer, zb - 0.6, zb - 0.59, A=Az),
                 prism([(u0 - 8.6, yf + 0.5), (u0 + 8.6, yf + 0.5), (u0 + 5.0, yf - 5.6), (u0 - 5.0, yf - 5.6)], zb, zb + 0.01, A=Az),
                 box(u0 - 8.6, u0 + 8.6, yf + 0.2, yf + 0.5, zb + 5.2, zb + 5.21))
    rolls = [rod((u0 + du, yf - 5.6 + 0.2, zb + 0.3), (u0 + du * 1.6, yf + 0.3, zb + 5.3), fdm_pick(0.45, 0.6), config.seg(10))
             for du in (-3.0, 3.0)]
    body = D(U([body, bay, plinth]), [hollow, through] + [c for c, _ in wins])
    body = U([body, lead] + rolls + [b for _, b in wins])
    # interior
    F = FLOOR
    ix, iy = w / 2 - T, d / 2 - T
    tt = fdm_min(1.2, 1.4)
    inside = []
    # desk against the back wall with a ledger and an inkpot, a stool before it
    inside.append(box(-ix + 2.0, -ix + 14.0, iy - 6.0, iy, F + 9.0 - tt, F + 9.0))
    inside.append(box(-ix + 2.0, -ix + 6.0, iy - 6.0, iy, F - 0.1, F + 9.0))               # drawer pedestal
    inside.append(box(-ix + 12.6, -ix + 14.0, iy - 6.0, iy - 4.6, F - 0.1, F + 9.0))
    inside.append(box(-ix + 7.0, -ix + 11.6, iy - 4.6, iy - 1.6, F + 9.0, F + 9.8))          # open ledger
    inside.append(cyl(-ix + 12.6, iy - 1.4, F + 9.0, 0.7, 1.4, 16))                          # inkpot
    inside.append(cyl(-ix + 9.0, iy - 9.5, F - 0.1, 2.0, 5.6, config.seg(24)))               # stool seat
    # chart chest by the east wall
    inside.append(box(ix - 7.0, ix, iy - 9.0, iy, F - 0.1, F + 7.0))
    inside.append(D(box(ix - 7.2, ix, iy - 9.2, iy, F + 6.6, F + 7.6), []))
    # telescope on a stand in the bay
    tx, ty = u0, yf - 1.2
    inside.append(cyl(tx, ty + 2.0, F - 0.1, 1.6, 0.8, 16))
    inside.append(cyl(tx, ty + 2.0, F + 0.6, config.r_haft(0.55), zs + 4.0 - F, 12))
    inside.append(rod((tx - 0.5, ty + 4.5, zs + 5.4), (tx + 0.5, ty - 2.0, zs + 4.2), fdm_pick(0.9, 1.0), 16))
    inside.append(rod((tx + 0.5, ty - 2.0, zs + 4.2), (tx + 0.9, ty - 3.6, zs + 3.9), fdm_pick(1.15, 1.2), 16))
    # chart rack on the west wall under the window, a framed chart over the desk, an oilskin and a
    # sou'wester on pegs by the door, a lantern on the desk
    inside.append(_chart_rack(-ix, -8.2, -1.8, F, 12.0))
    inside.append(_framed_chart(-12.0, -2.0, iy, F + 13.0, F + 21.0))
    inside.append(_oilskin_pegs(ix, -8.4, F + 19.0))
    inside.append(_desk_lantern(-ix + 4.0, iy - 2.0, F + 9.0))
    office = U([body] + inside).translate((bx, by, PZ))
    # tide board on the quay face, and a coil and pots by the door
    tide = _tide_board(12.0, HF - 0.6, PZ + 6.0)
    coil = _coil(bx + 10.5 + 9.0, by + yf - 5.0, PZ - 0.1, 3.0, turns=3)
    pots = pot_stack(-17.5, -10.5, yaw=4.0, z=PZ)
    flt = glass_float(bx - 16.0, by + yf - 3.0, PZ)
    # stone footing for the mast, with the peg socket
    mx, my = 18.5, -8.0
    foot = D(box(mx - 4.0, mx + 4.0, my - 4.0, my + 4.0, PZ - 0.2, PZ + 1.2), [cyl(mx, my, PZ - 3.2, 1.6 + CLEAR, 5.0, config.seg(24))])
    office_piece = U([base, office, tide, coil, pots, flt, foot])
    mast = _signal_mast(mx, my, PZ + 1.2)
    roof, _ = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=45, kind="slate", gable="stone",
                         chimney=(w / 2 - T - 5.0, 3.0, 5.0))
    return {"office": office_piece, "mast": mast, "roof": roof.translate((bx, by, PZ))}


coast_harbormaster.open_view = (("roof",),)
coast_harbormaster.open_el = 70.0


# ------------------------------------------------------------------ Lighthouse (#255)
LH_R0, LH_K = 17.0, 0.075      # tower outer radius at z = 0 and its taper (mm per mm of height)
LH_SPLIT, LH_TOP = 40.0, 80.0  # ground floor / watch room split, gallery deck underside
LH_DECK = 1.8                  # gallery deck thickness
LH_HOLE = 7.0                  # radius of the hatch in the deck the lantern's plug drops into


def _lr(z):
    return LH_R0 - LH_K * z


def _lf(z0, z1, dr=0.0, seg=None):
    return cyl(0, 0, z0, _lr(z0) + dr, z1 - z0, seg or config.seg(128), r2=_lr(z1) + dr)


def _lplace(m, az, z):
    """Face-local geometry (y = 0 on the tower's outer surface at height z, -y outward) onto the tower
    at azimuth az (0 = front / -Y, 90 = east / +X)."""
    return m.translate((0, -_lr(z), 0)).rotate((0, 0, az))


def _lskin(m, z0, z1, proud):
    return m ^ (_lf(z0, z1, proud) - _lf(z0 - 1, z1 + 1, -T + 0.6))


def _lstones(z0, z1, rng, clear):
    """Coursed whitewashed ashlar on the tapering tower: rings standing a little proud with a vertical
    face, split by staggered joints; `clear` lists (azimuth, zc, half-width, z_lo, z_hi) areas kept
    free for an opening's dressing (the course is cut back on a radial wedge there)."""
    g = fdm_pick(0.35, 0.6)
    pr = fdm_pick((0.35, 0.55), (0.3, 0.5))
    sl = fdm_pick((6.0, 9.0), (9.0, 13.0))
    rings, z = [], z0
    while z < z1 - 0.8:
        ch = min(rng.uniform(3.4, 3.8), z1 - z)
        if z1 - z - ch < 2.4:
            ch = z1 - z
        za, zb = z + g / 2, z + ch - g / 2
        ring = cyl(0, 0, za, _lr(zb) + rng.uniform(*pr), zb - za, config.seg(128)) - _lf(za - 1, zb + 1, -1.0)
        r = _lr(z)
        slits, a = [], rng.uniform(0, 360)
        a_end = a + 360 - math.degrees(sl[0] / r)
        while a < a_end:
            slits.append(box(-g / 2, g / 2, -r - 3, -r + 1.3, z - 1, z + ch + 1).rotate((0, 0, a)))
            a += math.degrees(rng.uniform(*sl) / r)
        cuts = []
        for az, zc, hw, lo, hi in clear:
            if lo < zb and hi > za:
                f = 40.0 / _lr(zc)
                cuts.append(_hull(box(-0.05, 0.05, -0.1, 0.1, za - 1, zb + 1),
                                  box(-hw * f, hw * f, -40.0, -39.9, za - 1, zb + 1)).rotate((0, 0, az)))
        stones = D(ring, slits + cuts).decompose()
        vmin = fdm_pick(2.5, 6.0) * (zb - za)       # FDM: drop the short end stones beside openings
        rings += [st for st in stones if st.volume() > vmin]
        z += ch
    return U(rings)


def _lopening(az, zc, w, h, arch=False):
    top = zc + h / 2 - (w / 2 if arch else 0)
    c = box(-w / 2, w / 2, -6, T + 6, zc - h / 2, top)
    if arch:
        c = c + cyl_y(0, top, w / 2, -6, T + 6)
    return _lplace(c, az, zc)


def _lwindow(az, z0, w, h):
    """Small window on the tower: (cut, dressing with a bar, clearance tuple) in world."""
    zc = z0 + h / 2
    cut = _lopening(az, zc, w, h)
    mf = max(1.0, config.min_feature())
    dress = [box(-w / 2 - 1.4, w / 2 + 1.4, -1.0, 3.0, z0 - 1.4, z0),
             box(-w / 2 - 2.0, w / 2 + 2.0, -0.8, 3.0, z0 + h, z0 + h + 2.4)]
    for sd in (-1, 1):
        for k, zz in enumerate(np.arange(z0, z0 + h - 0.1, 3.0)):
            wide = 2.0 if k % 2 == 0 else 1.3
            xa, xb = sorted((sd * w / 2, sd * (w / 2 + wide)))
            dress.append(box(xa, xb, -0.7, 3.0, zz + 0.2, min(zz + 2.8, z0 + h)))
    dress = _lskin(_lplace(U(dress), az, zc), z0 - 2, z0 + h + 3, 1.0)
    bar = _lplace(box(-mf / 2, mf / 2, -3, T + 3, z0 - 0.5, z0 + h + 0.5), az, zc) ^ cut
    return cut, U([dress, bar]), (az, zc, w / 2 + 2.4, z0 - 1.6, z0 + h + 2.6)


def _stair_tread(az, z_top, width=5.2, depth=6.0):
    """Stone stair tread corbelled out of the tower wall at azimuth az, top at z_top: its underside
    runs back into the wall at 45 degrees, so the spiral prints without support."""
    ri = _lr(z_top) - T
    t = fdm_min(1.4, 1.6)
    top = box(-width / 2, width / 2, -ri - 0.8, -ri + depth, z_top - t, z_top)
    foot = box(-width / 2, width / 2, -ri - 0.8, -ri + 0.1, z_top - t - depth, z_top - t - depth + 0.01)
    return _hull(top, foot).rotate((0, 0, az))


def _lh_tower(rng):
    """Ground floor: shingle plate with rocks, battered footing, tower walls with the arched keeper's
    door and an east window, flagstone floor, door leaf, a corbelled spiral stair, oil casks and a coil."""
    from village.rustic import _wm_door_leaf
    from village.swamp_water import _barrel
    zt = LH_SPLIT
    s = _lf(0, zt) - _lf(FLOOR, zt + 1, -T)
    foot = _hull(cyl(0, 0, 0, LH_R0 + 1.2, 2.0, config.seg(128)), cyl(0, 0, 2.0, _lr(3.2) + 0.01, 1.2, config.seg(128)))
    fg = fdm_pick(0.17, 0.3)
    foot = D(foot, [box(-fg, fg, -LH_R0 - 3, -LH_R0 + 2, -1, 2.0).rotate((0, 0, a)) for a in np.arange(5, 365, 360 / 28)])
    dw, dh = 12.0, 31.0
    zc = FLOOR + dh / 2
    door_cut = _lopening(0, zc, dw, dh, arch=True)
    at = FLOOR + dh - dw / 2
    dress = []
    for sd in (-1, 1):
        for k, zz in enumerate(np.arange(FLOOR, at, 3.4)):
            wide = 2.6 if k % 2 == 0 else 1.6
            xa, xb = sorted((sd * dw / 2, sd * (dw / 2 + wide)))
            dress.append(box(xa, xb, -0.8, 3.0, zz + 0.2, min(zz + 3.2, at)))
    vr = D(cyl_y(0, at, dw / 2 + 2.6, -0.8, 3.0), [cyl_y(0, at, dw / 2, -2, 4), box(-20, 20, -2, 4, at - 20, at)])
    vj = [box(-0.17, 0.17, -2, 4, 0, dw).rotate((0, a, 0)).translate((0, 0, at)) for a in np.arange(-67.5, 70, 22.5)]
    dress.append(D(vr, vj))
    dress.append(box(-1.3, 1.3, -1.3, 3.0, at + dw / 2 - 0.4, at + dw / 2 + 3.0))
    dress = _lskin(_lplace(U(dress), 0, zc), 0, zt, 1.4)
    door_clear = (0, zc, dw / 2 + 3.0, 0, at + dw / 2 + 3.2)
    step = box(-dw / 2 - 1.0, dw / 2 + 1.0, -_lr(0) - 3.4, -_lr(0) + 1.0, 0, FLOOR - 0.2)
    w_cut, w_dress, w_clear = _lwindow(90, 19.0, 5.0, 8.0)
    stones = _lstones(3.2, zt, rng, [door_clear, w_clear])
    body = U([D(U([s, foot, stones]), [door_cut, w_cut]), dress, w_dress, step])
    ri = _lr(FLOOR) - T
    flags = []
    for y in np.arange(-ri + 4.6, ri, 4.6):
        flags.append(box(-ri, ri, y - 0.2, y + 0.2, FLOOR - 0.3, FLOOR + 0.1))
        flags += [box(x - 0.2, x + 0.2, y - 4.6, y, FLOOR - 0.3, FLOOR + 0.1) for x in np.arange(-ri + rng.uniform(1, 4.6), ri, 4.6)]
    body = body - (U(flags) ^ cyl(0, 0, -1, ri - 0.05, 5, config.seg(96)))
    xh = -dw / 2
    y_h = -math.sqrt(max(0.0, (_lr(zc) - T) ** 2 - xh * xh)) - 0.3
    body = body + _wm_door_leaf(y_h, FLOOR, dw, dh)
    # spiral stair: treads climbing clockwise seen from above, from beside the door to the split
    rise = 2.6
    treads = [_stair_tread(-(45.0 + 24.0 * k), FLOOR + rise * (k + 1)) for k in range(int((zt - FLOOR - 1.0) // rise))]
    casks = [_barrel(6.5, 3.5, FLOOR - 0.2, 2.4, 6.0), _barrel(9.5, -1.0, FLOOR - 0.2, 2.4, 6.0),
             _barrel(7.8, 1.2, FLOOR + 5.7, 2.2, 5.4)]
    coil = _coil(-3.0, 6.0, FLOOR - 0.1, 3.0, turns=3)
    # plate: shingle and a few rounded rocks
    rocks = []
    for (x, y, r) in ((-19.0, -18.0, 3.4), (-21.0, 14.0, 2.8), (19.5, 17.5, 3.6), (20.5, -19.0, 2.6)):
        rocks.append(Manifold.sphere(1.0, config.seg(24)).scale((r, r * 0.8, r * 0.6)).rotate((0, 0, float(rng.uniform(0, 180))))
                     .translate((x, y, SH - 0.3)))
    rocks = U(rocks) ^ box(-G + 0.4, G - 0.4, -G + 0.4, G - 0.4, 0, 20)
    pots = pot_stack(15.5, -13.0, yaw=-40.0)
    keep = U([cyl(0, 0, -1, LH_R0 + 2.0, 50, config.seg(64)), rocks.hull() if False else rocks, pots,
              box(-dw / 2 - 2, dw / 2 + 2, -LH_R0 - 5, -LH_R0, -1, 20)])
    plate = shingle_plate(G - 0.2, G - 0.2, rng, keep)
    extra = _lh_dressing()
    # the corbel of the lowest stair tread would reach through the plate: keep the underside flat
    return U([plate, body, rocks, pots, coil, extra] + treads + casks) ^ box(-G, G, -G, G, 0, 200)


def _lh_dressing():
    """Detail pass: the keeper's lantern on an iron bracket beside the door, an oar leaning against the
    tower, and a small anchor lying on the shingle."""
    parts = []
    # wall lantern right of the door: a wall plate, a scrolled arm and a hooded lantern hanging from it
    zl = FLOOR + 24.0
    xl = 9.6
    yl = -math.sqrt(_lr(zl) ** 2 - xl * xl)
    nrm = np.array([xl, yl, 0.0]) / math.hypot(xl, yl)
    parts.append(box(-0.9, 0.9, -0.6, 0.4, -1.6, 1.6).rotate((0, 0, math.degrees(math.atan2(nrm[1], nrm[0])) + 90))
                 .translate((xl, yl, zl)))                                                   # wall plate
    tip = np.array([xl, yl, zl]) + nrm * 3.6 + np.array([0, 0, 0.6])
    ar = fdm_pick(0.4, 0.5)
    parts.append(rod((xl, yl, zl + 0.4), tuple(tip), ar))                                    # arm
    parts.append(rod((xl, yl, zl - 1.4), tuple(np.array([xl, yl, zl]) + nrm * 2.2 + np.array([0, 0, 0.4])), ar))  # brace
    lc = tip + np.array([0, 0, -3.4])
    parts.append(rod(tuple(tip), tuple(lc + np.array([0, 0, 1.6])), ar))                        # hanger
    parts.append(cyl(lc[0], lc[1], lc[2] - 1.4, 1.1, 2.6, config.seg(8)))                     # glazed body
    parts.append(cyl(lc[0], lc[1], lc[2] + 1.2, 1.4, 0.9, config.seg(8), r2=0.4))           # hood
    parts.append(cyl(lc[0], lc[1], lc[2] - 1.8, 1.3, 0.5, config.seg(8)))                     # base
    # an oar leaning against the tower on the left of the door
    ob = np.array([-12.6, -15.2, SH - 0.1])
    ot = np.array([-9.2, -11.4, SH + 21.0])
    od = (ot - ob) / np.linalg.norm(ot - ob)
    parts.append(rod(tuple(ob + od * 5.0), tuple(ot), fdm_pick(0.55, 0.6)))
    blade = box(-1.3, 1.3, -fdm_pick(0.35, 0.5), fdm_pick(0.35, 0.5), 0.0, 6.0)
    yaw = math.degrees(math.atan2(od[1], od[0]))
    tilt = math.degrees(math.acos(od[2]))
    parts.append(blade.rotate((0, tilt, yaw)).translate(tuple(ob)))
    # a small anchor lying flat on the shingle at the front left
    ac = np.array([-16.5, -5.5, SH + 0.5])
    th = math.radians(-35.0)
    u = np.array([math.cos(th), math.sin(th), 0.0])
    v = np.array([-u[1], u[0], 0.0])
    sr = 0.6
    parts.append(rod(tuple(ac - u * 4.0), tuple(ac + u * 4.0), sr))                          # shank
    parts.append(rod(tuple(ac + u * 3.2 - v * 2.6), tuple(ac + u * 3.2 + v * 2.6), sr * 0.9))  # stock
    parts.append(cyl(*(ac + u * 4.6)[:2], ac[2] - 0.5, 1.0, 1.0, config.seg(16)) - cyl(*(ac + u * 4.6)[:2], ac[2] - 1, 0.45, 3, config.seg(16)))  # ring
    for sd in (-1, 1):
        a0 = ac - u * 4.0
        a1 = a0 + u * 1.2 + v * sd * 2.4
        a2 = a1 + u * 1.6 + v * sd * 0.6
        parts += [rod(tuple(a0), tuple(a1), sr), rod(tuple(a1), tuple(a2), sr * 0.85),
                  Manifold.sphere(sr, config.seg(12)).translate(tuple(a1))]
        parts.append(_hull(Manifold.sphere(0.5, config.seg(10)).translate(tuple(a2)),
                           Manifold.sphere(0.5, config.seg(10)).translate(tuple(a2 - u * 1.4 + v * sd * 0.3))))  # fluke
    return U(parts)


def _lh_upper(rng):
    """Watch room and gallery, returned as (upper, gallery). Watch room: walls from the split to the
    gallery seat, floor slab with a locating lip and a trap over the stair head, three windows, a ladder,
    a table and stool. Gallery: corbelled deck with its railing and the hatch the lantern drops into."""
    z0, zt = LH_SPLIT, LH_TOP
    zf = z0 + FLOOR
    zs = zt - 5.5                     # watch room wall top: the gallery piece seats here
    s = _lf(z0, zs) - _lf(zf, zs + 1, -T)
    ri0 = _lr(z0) - T - CLEAR
    lip = cyl(0, 0, z0 - 3.0, ri0, 3.01, config.seg(96)) - cyl(0, 0, z0 - 4, ri0 - 1.6, 5, config.seg(96))
    # trap over the head of the stair (the last tread ends at about azimuth -333)
    # trap over the head of the stair; a radial wedge, so it leaves no sliver of the lip at its sides
    rt_ = _lr(zf) - T
    trap = (box(-3.6, 3.6, -rt_ - 0.5, -rt_ + 7.0, zf - 4, zf + 1) +
            _hull(box(-0.05, 0.05, -0.1, 0.1, z0 - 4, zf - 3.9), box(-6.0, 6.0, -rt_ - 2.0, -rt_ - 1.9, z0 - 4, zf - 3.9)) ^
            box(-20, 20, -rt_ - 2.0, -rt_ + 7.0, z0 - 4, zf + 1)).rotate((0, 0, -350.0))
    wins = [_lwindow(180, 50.0, 5.0, 8.0), _lwindow(300, 62.0, 4.5, 7.0), _lwindow(40, 56.0, 4.5, 7.0)]
    stones = _lstones(z0 - fdm_pick(0.17, 0.3), zs, rng, [w[2] for w in wins])
    body = D(U([s, stones, lip]), [trap] + [w[0] for w in wins])
    body = U([body] + [w[1] for w in wins])
    ri = _lr(zf) - T
    fb = U([box(-ri, ri, y - 0.15, y + 0.15, zf - 0.3, zf + 0.1) for y in np.arange(-ri + 2.8, ri, 2.8)])
    body = body - (fb ^ cyl(0, 0, zf - 1, ri - 0.05, 2, config.seg(96)))
    # gallery (separate print): corbel ring with a steeper-than-45-degree underside, deck slab, hatch,
    # railing; inside, a 45-degree cone up to the hatch (no flat ceiling) and a locating lip below
    rd = _lr(zt) + 5.0
    ri_s = _lr(zs) - T
    corbel = _hull(cyl(0, 0, zs, _lr(zs), 0.01, config.seg(128)), cyl(0, 0, zt, rd, LH_DECK, config.seg(128)))
    corbel = corbel - U([cyl(0, 0, zs - 0.01, ri_s, ri_s - LH_HOLE + 0.01, config.seg(96), r2=LH_HOLE),
                         cyl(0, 0, zs + ri_s - LH_HOLE, LH_HOLE, zt - zs, config.seg(96))])
    rl = ri_s - CLEAR
    # the lip runs 1 mm up into the ceiling cone so it joins the gallery
    glip = cyl(0, 0, zs - 3.0, rl, 4.0, config.seg(96)) - cyl(0, 0, zs - 4, rl - 1.6, 6, config.seg(96))
    corbel = D(corbel, [box(-0.2, 0.2, -rd - 1, -rd + 4.5, zs + 0.6, zt + 0.6).rotate((0, 0, a)) for a in np.arange(0, 360, 20.0)])
    hatch = _hull(cyl(0, 0, zt - 0.01, LH_HOLE, 0.01, config.seg(96)), cyl(0, 0, zt + LH_DECK, LH_HOLE + LH_DECK, 0.01, config.seg(96)))
    deck_j = [box(-0.17, 0.17, -rd - 1, -LH_HOLE - LH_DECK, zt + LH_DECK - 0.3, zt + LH_DECK + 1).rotate((0, 0, a))
              for a in np.arange(10, 370, 30.0)]
    zd = zt + LH_DECK
    rr = rd - 1.0
    rp = config.r_haft(0.5)
    rail = [cyl(0, 0, zd - 0.1, rd, fdm_min(0.6, 1.0), config.seg(128)) - cyl(0, 0, zd - 1, rd - 1.6, 3, config.seg(128))]  # kerb
    for a in np.arange(0, 360, 360 / 20):
        rail.append(cyl(0, 0, zd - 0.1, rp, 6.8, 12).translate((0, -rr, 0)).rotate((0, 0, a)))
    rt = fdm_min(0.9, 1.1)
    for zr, hgt in ((zd + 6.0, rt + 0.3), (zd + 3.2, rt)):
        rail.append(cyl(0, 0, zr, rr + rt / 2 + 0.1, hgt, config.seg(128)) - cyl(0, 0, zr - 1, rr - rt / 2 - 0.1, hgt + 2, config.seg(128)))
    deck = D(U([corbel, glip]), [hatch] + deck_j)
    # ladder to the hatch, table, stool and a lamp-oil can
    lad = []
    lr_ = config.r_haft(0.55)
    for x in (-2.4, 2.4):
        lad.append(rod((x, 4.5, zf - 0.2), (x, _lr(zf + 24) - T - 0.4, zf + 24.0), lr_, config.seg(12)))
    for zz in np.arange(zf + 3.0, zf + 22.5, 3.2):
        f = (zz - zf) / 24.0
        yy = 4.5 + f * (_lr(zf + 24) - T - 0.4 - 4.5)
        lad.append(rod((-2.4, yy, zz), (2.4, yy, zz), config.r_haft(0.45), config.seg(12)))
    lad = [m.rotate((0, 0, 90)) for m in lad]       # against the west wall
    tt = fdm_min(1.2, 1.4)
    furn = [cyl(2.5, -4.0, zf + 8.0 - tt, 3.6, tt, config.seg(32)), cyl(2.5, -4.0, zf - 0.1, 0.9, 8.0, 16),
            cyl(2.5, -4.0, zf - 0.1, 2.2, fdm_min(0.9, 1.3), 16), cyl(-2.5, -6.5, zf - 0.1, 1.8, 5.0, config.seg(24)),
            cyl(5.5, 3.0, zf - 0.1, 1.6, 4.0, config.seg(24)), cyl(5.5, 3.0, zf + 3.9, 0.6, 1.4, 12),
            cyl(2.0, -3.5, zf + 8.0, 1.0, 1.8, 16), cyl(2.0, -3.5, zf + 9.8, 0.6, 1.0, 16)]   # lamp on the table
    return U([body] + lad + furn), U([deck] + rail)


def _lh_lantern():
    """Lantern room (separate print): a plug with 45-degree flanks that seats in the deck hatch over a
    locating ring, a low iron parapet drum, eight mullions with diagonal glazing bars across every
    pane, the lens on its pedestal, and a 45-degree conical roof with a ventilator ball and vane."""
    zb = LH_TOP
    zd = zb + LH_DECK
    rp = LH_HOLE - CLEAR
    seg = config.seg(96)
    plug = _hull(cyl(0, 0, zb, rp, 0.01, seg), cyl(0, 0, zd + 0.7, rp + LH_DECK + 0.7, 0.01, seg))
    floor = cyl(0, 0, zd + 0.7, 9.6, 1.2, seg)
    plug = U([plug, _hull(cyl(0, 0, zd + 0.7, rp + LH_DECK + 0.7, 0.01, seg), cyl(0, 0, zd + 0.7 + (9.6 - rp - LH_DECK - 0.7), 9.6, 0.01, seg)), floor])
    lip = cyl(0, 0, zb - 2.5, rp, 2.51, seg) - cyl(0, 0, zb - 3, rp - 1.6, 4, seg)
    zf = zd + 0.7 + (9.6 - rp - LH_DECK - 0.7)
    zf = max(zf, zd + 1.9)
    drum_h = 4.0
    drum = cyl(0, 0, zf - 0.1, 9.3, drum_h + 0.1, seg) - cyl(0, 0, zf, 9.3 - T, drum_h + 1, seg)
    drum = D(drum, [box(-0.17, 0.17, -10, -8.6, zf + 0.6, zf + drum_h + 1).rotate((0, 0, a)) for a in np.arange(22.5, 382, 45)])
    zg0, zg1 = zf + drum_h, zf + drum_h + 11.0
    rm = 8.4
    mw = fdm_min(1.0, 1.2)
    mull, bars = [], []
    rb = config.r_haft(0.4) if config.FDM else 0.4
    pts = []
    for k in range(8):
        a = math.radians(45.0 * k)
        pts.append((rm * math.sin(a), -rm * math.cos(a)))
        mull.append(box(-mw / 2, mw / 2, -rm - mw / 2, -rm + mw / 2, zg0 - 0.2, zg1 + 0.2).rotate((0, 0, 45.0 * k)))
    for k in range(8):
        (xa, ya), (xb, yb) = pts[k], pts[(k + 1) % 8]
        bars.append(rod((xa, ya, zg0), (xb, yb, zg1), rb, config.seg(10)))
        bars.append(rod((xb, yb, zg0), (xa, ya, zg1), rb, config.seg(10)))
    ent = cyl(0, 0, zg1, 9.4, 1.6, seg) - cyl(0, 0, zg1 - 1, rm - mw / 2 - 0.4, 4, seg)
    # roof: 45-degree flare off the entablature, then a 45-degree cone; hollow cone underside
    zr = zg1 + 1.6
    rr0, rr1 = 10.6, 1.6
    roof = U([_hull(cyl(0, 0, zr - 0.01, 9.4, 0.01, seg), cyl(0, 0, zr + 1.2, rr0, 0.4, seg)),
              cyl(0, 0, zr + 1.6, rr0, rr0 - rr1, seg, r2=rr1)])
    roof = roof - cyl(0, 0, zr - 0.02, rm - mw / 2 - 0.4, rm - mw / 2 - 0.4, seg, r2=0.01)
    rw_ = fdm_min(0.6, 1.0) / 2
    rib_band = cyl(0, 0, zr + 1.6, rr0 + 0.4, rr0 - rr1 + 0.4, seg, r2=rr1 + 0.4) - cyl(0, 0, zr + 1.5, rr0 - 0.05, rr0 - rr1 + 0.1, seg, r2=rr1 - 0.05)
    ribs = [box(-rw_, rw_, -rr0 + 0.6, -rr1 - 1.0, zr + 2.2, zr + 1.6 + rr0 - rr1 - 1.0).rotate((0, 0, a)) ^ rib_band
            for a in np.arange(0, 360, 45)]
    zt = zr + 1.6 + rr0 - rr1
    ball = Manifold.sphere(2.2, config.seg(32)).translate((0, 0, zt + 1.8))
    spike = cyl(0, 0, zt + 3.6, fdm_pick(0.5, 0.6), 4.6, 12)
    vt = fdm_min(0.6, 1.0)
    vane = _hull(box(-3.0, -2.2, -vt / 2, vt / 2, zt + 6.0, zt + 7.6), box(1.6, 2.5, -vt / 2, vt / 2, zt + 6.4, zt + 7.2))
    vane = U([vane, box(1.8, 3.2, -vt / 2, vt / 2, zt + 5.8, zt + 7.8)])
    # lens: pedestal, a cylinder ringed with prism bands, domed top
    ped = cyl(0, 0, zf - 0.1, 1.6, 2.6, 24) + _hull(cyl(0, 0, zf + 2.4, 1.6, 0.01, 24), cyl(0, 0, zf + 4.0, 3.2, 0.01, seg))
    lens = cyl(0, 0, zf + 4.0, 3.2, 6.8, seg)
    bands = [_hull(cyl(0, 0, z, 3.2, 0.01, seg), cyl(0, 0, z + 0.45, 3.65, 0.3, seg), cyl(0, 0, z + 1.2, 3.2, 0.01, seg))
             for z in np.arange(zf + 4.3, zf + 10.0, 1.3)]
    dome = Manifold.sphere(3.2, seg).scale((1, 1, 0.6)).translate((0, 0, zf + 10.8))
    return U([plug, lip, drum, ent, roof, ball, spike, vane, ped, lens, dome] + mull + bars + ribs + bands)


@make_room(("tower", "upper"))
def coast_lighthouse(seed=255):
    """Tall stone lighthouse, 2x2: a tapering round tower of whitewashed ashlar on a battered footing
    over a shingle plot with rocks and lobster pots. Ground floor (keeper's arched door with its leaf,
    an east window, flagstones, a corbelled spiral stair, oil casks, the keeper's lantern on a bracket by
    the door, an oar against the wall and an anchor on the shingle) and a watch room that lifts off it
    (three windows, a ladder, table and lamp), topped by a corbelled gallery with a railing.
    The lantern room is a separate print: parapet drum, mullions with diagonal glazing bars, the lens,
    and a conical roof with ventilator ball and vane. Pieces: tower, upper (watch room), gallery (deck
    and railing, lifts off the watch room) and lantern."""
    rng = np.random.default_rng(seed)
    upper, gallery = _lh_upper(np.random.default_rng(seed + 1))
    return {"tower": _lh_tower(rng), "upper": upper, "gallery": gallery, "lantern": _lh_lantern()}


coast_lighthouse.open_view = (("upper", "gallery", "lantern"), ("gallery", "lantern"))
coast_lighthouse.open_el = 70.0


COAST_HARBOR = {
    "coast_harbormaster": ("Harbor Master's Office", (2, 2), coast_harbormaster),
    "coast_lighthouse": ("Lighthouse", (2, 2), coast_lighthouse),
    "coast_quay": ("Stone Quay", (3, 1), coast_quay),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/coast_harbor.py",
#  "items": [
#   {"id": "village:coast_harbormaster", "name": "Harbor Master's Office", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/coast_harbormaster.jpg", "function": "coast_harbormaster",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_lighthouse", "name": "Lighthouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/coast_lighthouse.jpg", "function": "coast_lighthouse",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_quay", "name": "Stone Quay", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/coast_quay.jpg", "function": "coast_quay",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}}
#  ]}
# ///

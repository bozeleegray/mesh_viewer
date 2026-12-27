"""Mountain Stone Town (#167): Mead Hall (`mtn_mead_hall`, #177).

A low, thick-walled stone feasting hall with carved timber beams, 3x2 squares. Two prints:

    hall  - dry-stone rubble walls with big long-and-short corner quoins on a flagstone floor.
            The front has a wide double door in a heavy carved timber frame (posts and a lintel
            beam incised with a chevron band) with both plank leaves folded back against the wall,
            a worn threshold step outside. The roof's tie beams run through the long walls: outside,
            eight carved beam ends project under the eaves (a ringed neck, an eye on each cheek and
            a notched snout, the underside cut back at 45 degrees so they print without supports);
            inside, each beam stub rests on the wall at the same height. Three small high windows in
            the back wall, one in each end wall.
            Inside: a long stone-kerbed hearth down the middle of the floor with logs, embers and a
            cauldron on three stones; a long table with two benches along the back, two shorter
            tables with benches along the front either side of the door path, set with tankards and
            platters; a raised dais at the west end carrying a carved high seat; ale casks (two
            standing, one on a cradle with a spigot) at the east end; round shields hung on the walls.
            Detail pass: a boar roasting on a spit (forked posts, crank) over the west end of the hearth;
            a stag's antlers on a plaque over the door; two spears crossed behind a round shield hung
            on the front wall either side of the door.
    roof  - removable 45-degree stone-slab roof with a deep eave overhang that shades the beam
            ends, dry-stone gables, joined ridge stones, crossed barge boards at both gables that rise
            above the ridge in carved horns, and a small slab-capped smoke louvre over the hearth;
            it drops in on a locating lip

Frame: front = -Y, x along the front, z up.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.mountain import _stone, drystone_walls, rune_band, slate_roof
from village.vkit import FLOOR, G, T, D, U, box, cyl, cyl_x, cyl_y, door_leaf, floor_flags, on_face, prism, rod
from village.vkit_fit import make_room

W_, D_ = 3 * G - 6.2, 2 * G - 10.0      # 70.0 x 40.8 outer walls
HW = 44.0                               # wall height
OE = 4.6                                # eave overhang (inside the 2-square footprint)
XI, YI = W_ / 2 - T, D_ / 2 - T         # inner half-extents (32.6, 18.0)
ZB = HW - 5.6                           # top of the tie beams, under the eave soffit
BEAM_U = (-24.5, -15.5, 15.5, 24.5)     # beam positions along the long walls

DW, DH = 20.0, 30.0                     # double door opening
DP = 2.2                                # door post width


# ------------------------------------------------------------------ carved timber
def beam_end(u, carve=True):
    """One tie beam in face-local coords (y < 0 outside): a carved end projecting 4.6 mm under the
    eaves and a stub resting inside on the wall. Both undersides rise at 45 degrees to the wall face."""
    bw = 2.8
    hb = 2.6
    p = 4.0
    x0, x1 = u - bw / 2, u + bw / 2
    # outside: square top, a notched snout, 45-degree underside back to the wall
    out = prism([(0.4, ZB), (-p, ZB), (-p, ZB - 1.1), (-p + 0.6, ZB - 1.4), (-p + 0.8, ZB - hb),
                 (0.4, ZB - hb - (p - 0.8) - 0.4)], x0, x1)
    # inside: stub with a 45-degree underside
    stub = prism([(T - 0.4, ZB), (T + 2.6, ZB), (T + 2.6, ZB - hb), (T - 0.4, ZB - hb - 3.0)], x0, x1)
    parts = [out, stub]
    if carve and not config.FDM:
        g = 0.35
        # ringed neck: a groove round the top and both cheeks
        ring = box(x0 - 1, x1 + 1, -p + 1.6 - g / 2, -p + 1.6 + g / 2, ZB - 0.35, ZB + 1)
        ring = ring + box(x0 - 1, x0 + 0.35, -p + 1.6 - g / 2, -p + 1.6 + g / 2, ZB - hb, ZB + 1)
        ring = ring + box(x1 - 0.35, x1 + 1, -p + 1.6 - g / 2, -p + 1.6 + g / 2, ZB - hb, ZB + 1)
        # an eye on each cheek, a notch across the snout
        eyes = cyl_x(-p + 0.75, ZB - 0.9, 0.45, x0 - 1, x0 + 0.35, 16) + cyl_x(-p + 0.75, ZB - 0.9, 0.45, x1 - 0.35, x1 + 1, 16)
        notch = box(x0 - 1, x1 + 1, -p - 1, -p + 0.35, ZB - 0.75 - g / 2, ZB - 0.75 + g / 2)
        parts[0] = D(out, [ring, eyes, notch])
    return U(parts)


def door_frame():
    """Heavy timber door frame in face-local coords: two posts and a lintel beam over the door,
    the lintel carved with a chevron band and its ends cut back as small scrolls."""
    yf = -1.8
    posts = [box(s * DW / 2 + (0 if s > 0 else -DP), s * DW / 2 + (DP if s > 0 else 0), yf, 0.6, FLOOR, FLOOR + DH)
             for s in (-1, 1)]
    zl0, zl1 = FLOOR + DH, FLOOR + DH + 3.6
    xl = DW / 2 + DP + 2.4
    lint = prism([(0.6, zl0), (yf, zl0), (yf, zl1), (0.6, zl1)], -xl, xl)
    # scrolled ends: the bottom corners rounded off
    for s in (-1, 1):
        lint = D(lint, [box(s * xl - 1.4 * (s > 0), s * xl + 1.4 * (s < 0), yf - 1, 1, zl0 - 1, zl0 + 1.2)])
        lint = lint + cyl_y(s * (xl - 1.4), zl0 + 1.2, 1.2, yf, 0.6, 24)
    if not config.FDM:
        lint = D(lint, [rune_band(-xl + 1.8, xl - 1.8, zl0 + 0.1, zl1 - 0.1, yf, pitch=2.8)])
        # a groove down each post face
        lint = U([lint] + [D(p, [box(-50, 50, yf - 1, yf + 0.35, FLOOR + 2, FLOOR + DH - 2) ^
                                 box(c - 0.17, c + 0.17, -5, 5, 0, 60)])
                           for p, c in zip(posts, (-DW / 2 - DP / 2, DW / 2 + DP / 2))])
        posts = []
    step = _stone(-DW / 2 - 3.0, DW / 2 + 3.0, 0.0, FLOOR, 3.2, y_back=T)
    if not config.FDM:
        step = D(step, [box(-DW / 2 - 4, DW / 2 + 4, -1.8 - 0.17, -1.8 + 0.17, FLOOR - 0.3, FLOOR + 1)])
    leaves = []
    lw = DW / 2
    for s in (-1, 1):  # both leaves folded back against the wall, clear of the posts
        xa = DW / 2 + DP + 0.4
        if s > 0:
            leaves.append(door_leaf(xa, xa + lw, FLOOR, FLOOR + DH))
        else:
            leaves.append(door_leaf(-xa - lw, -xa, FLOOR, FLOOR + DH))
    return U(posts + [lint, step] + leaves)


# ------------------------------------------------------------------ interior
def long_hearth(rng):
    """Long hearth down the middle of the floor: a kerb of dressed stones round a bed of ash, logs
    laid along it, embers, and a cauldron standing on three stones at the east end."""
    x0, x1, y0, y1 = -17.0, 17.0, -3.6, 3.6
    kw = fdm_min(1.4, 1.6)
    zk = FLOOR + 2.2
    kerb = D(box(x0, x1, y0, y1, FLOOR - 0.3, zk), [box(x0 + kw, x1 - kw, y0 + kw, y1 - kw, FLOOR + 0.5, zk + 1)])
    if not config.FDM:
        joints = [box(x - 0.17, x + 0.17, y0 - 1, y1 + 1, FLOOR + 0.6, zk + 1) for x in np.arange(x0 + 4.2, x1 - 2, 4.4)]
        joints += [box(x0 - 1, x1 + 1, y - 0.17, y + 0.17, FLOOR + 0.6, zk + 1) for y in (0.0,)]
        kerb = D(kerb, [j - box(x0 + kw, x1 - kw, y0 + kw, y1 - kw, 0, 9) for j in joints])
    out = [kerb]
    # logs along the hearth, embers between them
    for xa, xb, yc, zc in ((-14.5, -3.0, -1.0, 1.4), (-12.0, -1.5, 1.1, 1.3), (-8.0, 2.5, 0.0, 2.6),
                           (1.0, 8.5, -0.8, 1.4)):
        out.append(cyl_x(yc, FLOOR + 0.5 + zc - 0.6, 1.0, xa, xb, config.seg(24)))
    for _ in range(22):
        x, y = rng.uniform(x0 + kw + 0.8, 9.0), rng.uniform(y0 + kw + 0.6, y1 - kw - 0.6)
        out.append(Manifold.sphere(rng.uniform(0.5, 0.8), 10).translate((x, y, FLOOR + 0.6)))
    # cauldron on three stones
    cx = 12.6
    for a in (90, 210, 330):
        out.append(_stone(-0.8, 0.8, FLOOR + 0.4, FLOOR + 2.0, 0.8, y_back=0.8).translate(
            (cx + 1.5 * math.cos(math.radians(a)), 1.5 * math.sin(math.radians(a)), 0)))
    pot = cyl(cx, 0, FLOOR + 1.9, 1.9, 3.8, config.seg(40), r2=2.5)
    pot = D(pot, [cyl(cx, 0, FLOOR + 3.4, 2.5 - fdm_pick(0.7, 1.1), 3, config.seg(40))])
    pot = pot + (cyl(cx, 0, FLOOR + 5.3, 2.75, fdm_min(0.6, 1.1), config.seg(40)) - cyl(cx, 0, FLOOR + 5, 2.0, 2, config.seg(40)))
    out.append(pot)
    out.append(cyl(cx, 0, FLOOR + 3.4, 1.9, 1.2, config.seg(40)))     # stew
    return U(out)


def table_set(x0, x1, y0, y1, rng, bench_front=True, bench_back=True):
    """Trestle table with a bench along each long side; tankards and platters on the top."""
    tt = fdm_min(1.2, 1.4)
    tz = FLOOR + 9.5
    out = [box(x0, x1, y0, y1, tz - tt, tz)]
    for x in (x0 + 1.6, x1 - 1.6):  # trestle ends with a foot bar
        out.append(box(x - 0.7, x + 0.7, (y0 + y1) / 2 - 0.7, (y0 + y1) / 2 + 0.7, FLOOR - 0.3, tz - tt + 0.05))
        out.append(box(x - 0.8, x + 0.8, y0 + 0.4, y1 - 0.4, FLOOR - 0.3, FLOOR + 1.0))
    bz = FLOOR + 5.5
    for side, on in ((-1, bench_front), (1, bench_back)):
        if not on:
            continue
        yb0, yb1 = (y0 - 3.8, y0 - 1.4) if side < 0 else (y1 + 1.4, y1 + 3.8)
        out.append(box(x0 + 1.0, x1 - 1.0, yb0, yb1, bz - tt, bz))
        out += [box(x - 0.6, x + 0.6, yb0 + 0.3, yb1 - 0.3, FLOOR - 0.3, bz - tt + 0.05) for x in (x0 + 2.4, x1 - 2.4)]
    n = int((x1 - x0) // 5.5)
    for i in range(n):
        x = x0 + (i + 0.5) * (x1 - x0) / n + rng.uniform(-0.6, 0.6)
        for s, yy in ((-1, y0 + 1.1), (1, y1 - 1.1)):
            if rng.uniform() < 0.55:      # tankard with a handle
                tk = cyl(x, yy, tz - 0.05, 0.85, 2.2, 20, r2=0.75)
                hd = cyl_x(yy, tz + 1.1, 0.75, x + 0.55, x + fdm_pick(1.15, 1.6), 16)
                if not config.FDM:
                    hd = hd - cyl_x(yy, tz + 1.1, 0.3, x, x + 2, 12)
                out += [tk, hd]
            else:                          # platter with a loaf
                out.append(cyl(x, yy, tz - 0.05, 1.5, fdm_min(0.5, 1.1), 24, r2=1.7))
                out.append(Manifold.sphere(1.0, 16).scale((1.0, 0.8, 0.6)).translate((x, yy, tz + 0.4)))
    return U(out)


def high_seat(rng):
    """Raised dais against the west wall with a carved high seat facing down the hall."""
    xd = -XI + 7.0
    dais = box(-XI - 0.1, xd, -9.0, 9.0, FLOOR - 0.3, FLOOR + 1.8)
    if not config.FDM:
        dais = D(dais, [box(xd - 0.6, xd + 1, -10, 10, FLOOR + 1.45, FLOOR + 1.9),
                        box(-XI, xd + 1, -0.17, 0.17, FLOOR + 1.45, FLOOR + 1.9)])
    out = [dais]
    zs = FLOOR + 1.8
    sx0, sx1 = -XI + 0.8, -XI + 6.0
    seat = box(sx0, sx1, -2.8, 2.8, zs + 4.6, zs + 5.8)
    sw = fdm_min(0.6, 1.2)
    sides = [box(sx0, sx1, s * 2.8 - sw * (s < 0), s * 2.8 + sw * (s > 0), zs - 0.1, zs + 9.0) for s in (-1, 1)]
    sides = [D(p, [box(sx0 + 1.0, sx1 - 1.0, -5, 5, zs - 0.5, zs + 3.6)]) for p in sides]  # open into legs
    back = box(sx0 - 0.1, sx0 + 1.2, -3.4, 3.4, zs - 0.1, zs + 18.0)
    if not config.FDM:
        back = D(back, [rune_band(-3.0, 3.0, zs + 10.0, zs + 15.0, 0.0, pitch=2.2).rotate((0, 0, 90)).translate((sx0 + 1.2, 0, 0))])
    posts = [cyl(sx0 + 0.6, s * 3.4, zs - 0.1, 0.9, 19.0, 20) + Manifold.sphere(1.3, 20).translate((sx0 + 0.6, s * 3.4, zs + 19.6))
             for s in (-1, 1)]
    out += [seat, back] + sides + posts
    # a fur draped over the seat
    out.append(Manifold.batch_hull([box(sx0 + 1.2, sx1 + 0.3, -2.2, 2.2, zs + 5.7, zs + 5.8),
                                    box(sx0 + 1.4, sx1 - 0.2, -1.9, 1.9, zs + 6.4, zs + 6.5)]))
    return U(out)


def barrel(x, y, r=2.7, h=8.0, rot=None):
    """Standing cask with two hoops (rot=None) or one lying along Y on a cradle (rot='y')."""
    body = cyl(0, 0, 0, r, h / 2, 40, r2=r + 0.3) + cyl(0, 0, h / 2, r + 0.3, h / 2, 40, r2=r)
    hoops = [cyl(0, 0, z - 0.3, r + 0.25, fdm_min(0.6, 1.0), 40) for z in (h * 0.2, h * 0.8 - 0.3)]
    b = U([body] + hoops)
    if rot == "y":
        b = b.translate((0, 0, -h / 2)).rotate((90, 0, 0))
        spig = cyl_y(0, -r * 0.5, 0.45 if not config.FDM else 0.55, -h / 2 - 1.2, -h / 2 + 0.2, 12)
        b = b + spig
        zc = FLOOR + 2.2 + r
        chocks = [box(-r - 0.4, r + 0.4, yc - 0.7, yc + 0.7, FLOOR - 0.3, FLOOR + 2.4) -
                  cyl_y(0, zc, r - 0.1, yc - 1, yc + 1, 32) for yc in (-h / 4, h / 4)]
        return U([b.translate((0, 0, zc))] + chocks).translate((x, y, 0))
    return b.translate((x, y, FLOOR - 0.3))


def shield(face_y, x, z, rng, inward):
    """Round shield hung flat on an inner wall face (inward = +1 hangs on the front wall facing +Y)."""
    r = 3.0
    th = fdm_min(0.7, 1.0)
    y0 = face_y - inward * 0.1
    disc = cyl_y(x, z, r, min(y0, y0 + inward * th), max(y0, y0 + inward * th), config.seg(40))
    rim = cyl_y(x, z, r, min(y0, y0 + inward * (th + 0.3)), max(y0, y0 + inward * (th + 0.3)), config.seg(40)) - \
        cyl_y(x, z, r - fdm_pick(0.5, 1.1), y0 - 3, y0 + 3, config.seg(40))
    boss = Manifold.sphere(0.9, 20).scale((1, 0.7, 1)).translate((x, y0 + inward * th, z))
    parts = [disc, rim, boss]
    if not config.FDM:  # painted-board division lines: two grooves crossing at the boss
        a = rng.uniform(0, 90)
        for k in (0, 90):
            g = box(-r + 0.5, r - 0.5, -0.2, 0.2, -0.17, 0.17).rotate((0, a + k, 0))
            parts[0] = parts[0] - g.translate((x, y0 + inward * th, z))
    return U(parts)


# ------------------------------------------------------------------ builder
def roast_spit(x0=-15.0, x1=-3.0, zs=FLOOR + 8.5):
    """Detail pass: a boar roasting on a spit over the west end of the long hearth: two forked posts
    standing in the ash, the spit rod with a crank handle, and the carcass (body, haunches, head with
    a snout and ears, trussed legs)."""
    pr = fdm_pick(0.5, 0.6)
    parts = []
    for x in (x0, x1):
        parts.append(rod((x, 0.0, FLOOR + 0.3), (x, 0.0, zs - 0.6), pr))
        for sy in (-1, 1):  # the fork
            parts.append(rod((x, 0.0, zs - 0.9), (x, sy * 0.9, zs + 0.7), pr * 0.85))
    parts.append(rod((x0 - 1.4, 0.0, zs), (x1 + 0.6, 0.0, zs), fdm_pick(0.35, 0.5)))           # spit
    parts += [rod((x0 - 1.4, 0.0, zs), (x0 - 1.4, 0.0, zs - 2.2), fdm_pick(0.35, 0.5)),       # crank
              rod((x0 - 1.4, 0.0, zs - 2.2), (x0 - 2.6, 0.0, zs - 2.2), fdm_pick(0.35, 0.5))]
    xc = (x0 + x1) / 2
    E = lambda c, r: Manifold.sphere(1.0, config.seg(24)).scale(r).translate(c)  # noqa: E731
    parts += [E((xc, 0.0, zs), (3.6, 1.7, 1.6)), E((xc + 2.6, 0.0, zs - 0.1), (1.6, 1.6, 1.5)),   # body, haunch
              E((xc - 3.4, 0.0, zs + 0.1), (1.4, 1.2, 1.2)), E((xc - 4.8, 0.0, zs - 0.1), (0.8, 0.65, 0.6))]  # head, snout
    for sy in (-1, 1):
        parts.append(Manifold.cylinder(0.9, 0.45, 0.12, 12).rotate((0, -20, 0)).translate((xc - 3.0, sy * 0.6, zs + 1.0)))  # ears
        for xx in (xc - 1.8, xc + 2.4):
            parts.append(rod((xx, sy * 0.9, zs - 0.6), (xx + 0.6 * (1 if xx > xc else -1), sy * 0.5, zs - 2.2), fdm_pick(0.35, 0.5)))  # trussed legs
    return U(parts)


def antlers(u=0.0, z=FLOOR + DH + 3.0, span=7.5):
    """Detail pass: a stag's antlers mounted over the door on a carved wooden plaque (face-local frame:
    u along the face, y < 0 outward), each beam curving out and up with three tines."""
    rr = fdm_pick(0.45, 0.6)
    yo = -0.6
    parts = [box(u - 1.8, u + 1.8, -1.0, 0.2, z - 2.4, z + 1.2),                                # plaque
             Manifold.sphere(1.0, config.seg(20)).scale((1.2, 0.9, 1.3)).translate((u, -1.2, z - 0.4))]  # skull boss
    for sx in (-1, 1):
        pts = [(u + sx * 0.8, yo - 0.8, z + 0.4), (u + sx * span * 0.45, yo - 1.4, z + 1.8),
               (u + sx * span * 0.8, yo - 1.2, z + 3.4), (u + sx * span, yo - 0.8, z + 5.2)]  # tips stay under the eave
        parts += [rod(a, b, rr) for a, b in zip(pts[:-1], pts[1:])] + [Manifold.sphere(rr, 12).translate(q) for q in pts]
        for k, (t, du, dz) in enumerate(((0, -0.8, 2.2), (1, -0.3, 2.4), (2, 0.5, 1.8))):  # tines
            a = np.asarray(pts[t]) + (np.asarray(pts[t + 1]) - np.asarray(pts[t])) * 0.55
            parts.append(rod(tuple(a), tuple(a + np.array([sx * du, -0.4, dz])), rr * 0.85))
    return U(parts)


def spears_and_shield(u, z, rng):
    """Detail pass: two spears crossed behind a round shield, hung on the outside of the front wall
    (face-local frame, y < 0 outward)."""
    rr = fdm_pick(0.45, 0.6)
    ys = -rr * 0.7
    parts = []
    for sx in (-1, 1):
        a = np.array([u - sx * 6.5, ys, z - 7.0])
        b = np.array([u + sx * 6.5, ys, z + 7.5])
        parts.append(rod(tuple(a), tuple(b), rr))
        d = (b - a) / np.linalg.norm(b - a)
        head = Manifold.cylinder(2.6, 0.95, 0.15, 4).scale((1.0, fdm_pick(0.5, 0.75), 1.0))
        tilt = math.degrees(math.acos(d[2]))
        parts.append(head.rotate((0, tilt, math.degrees(math.atan2(d[1], d[0])))).translate(tuple(b)))
    th = fdm_min(0.8, 1.1)
    parts.append(cyl_y(u, z, 4.0, ys - rr - th, ys, config.seg(40)))                            # the shield
    parts.append(cyl_y(u, z, 1.2, ys - rr - th - 0.8, ys - rr - th + 0.1, config.seg(24)))     # boss
    if not config.FDM:
        parts.append(cyl_y(u, z, 4.0, ys - rr - th - 0.3, ys - rr - th + 0.1, config.seg(40)) -
                     cyl_y(u, z, 3.5, ys - rr - th - 1, ys, config.seg(40)))                   # rim
    return U(parts)


@make_room(("hall", "roof"))
def mead_hall(seed=177):
    """Mead Hall (#177), 3x2. See the module docstring."""
    rng = np.random.default_rng(seed)
    qseed = seed + 11
    door = {"kind": "door", "u": 0.0, "z0": FLOOR, "w": DW, "h": DH}
    faces = {"front": [door],
             "back": [{"kind": "window", "u": u, "z0": 20.0, "w": 5.6, "h": 8.0} for u in (-20.0, 0.0, 20.0)],
             "left": [{"kind": "window", "u": 0.0, "z0": 24.0, "w": 5.6, "h": 7.5}],
             "right": [{"kind": "window", "u": 0.0, "z0": 24.0, "w": 5.6, "h": 7.5}]}
    body = drystone_walls(W_, D_, HW, faces, rng, qseed=qseed, win_style="drystone")
    body = body - floor_flags(W_, D_, FLOOR, rng, size=5.0)
    body = body + on_face(door_frame(), "front", W_, D_)
    beams = U([beam_end(u) for u in BEAM_U])
    body = U([body, on_face(beams, "front", W_, D_), on_face(beams, "back", W_, D_)])
    deco = U([antlers(), spears_and_shield(-27.0, FLOOR + 22.0, rng), spears_and_shield(27.0, FLOOR + 22.0, rng)])
    body = body + on_face(deco, "front", W_, D_)

    furn = [long_hearth(np.random.default_rng(seed + 3)),
            table_set(-22.0, 22.0, 7.4, 11.4, np.random.default_rng(seed + 4)),
            table_set(-24.0, -8.5, -11.4, -7.4, np.random.default_rng(seed + 5)),
            table_set(8.5, 24.0, -11.4, -7.4, np.random.default_rng(seed + 6)),
            high_seat(np.random.default_rng(seed + 7)), roast_spit(),
            barrel(XI - 3.2, -YI + 3.4), barrel(XI - 3.4, -YI + 9.6, r=2.4, h=7.0),
            barrel(XI - 3.6, 7.0, r=2.5, h=7.6, rot="y")]
    srng = np.random.default_rng(seed + 8)
    furn += [shield(YI, x, FLOOR + 22.0, srng, -1) for x in (-10.0, 10.0, -28.0)]
    furn += [shield(-YI, x, FLOOR + 21.0, srng, 1) for x in (-18.0, 18.0, -27.0, 27.0)]
    hall = U([body] + furn)

    # ---- removable stone-slab roof with a deep eave, crossed barge boards and a smoke louvre
    roof = slate_roof(W_, D_, HW, seed, oe=OE, row=4.6, ridge_joined=True)
    zu = lambda y: HW + D_ / 2 - abs(y)                 # underside of the slab
    tv = T / math.cos(math.radians(45))
    r_top = zu(0) + tv
    Xe = W_ / 2 + 2.0
    Ye = D_ / 2 + OE
    bt = fdm_min(1.2, 1.4)
    extra = []
    for sx in (-1, 1):
        xa, xb = sorted((sx * Xe, sx * (Xe - bt)))
        for s in (-1, 1):
            # board s follows the underside of slope s and runs on past the ridge as a horn
            yt = -s * 6.5                                  # horn tip
            ya = s * (Ye - 0.2)
            L = lambda y: HW + D_ / 2 - s * y
            prof = [(ya, L(ya) - 1.8), (ya, L(ya) + 0.6), (yt, L(yt) + 0.6), (yt, L(yt) - 1.8)]
            board = prism(prof, xa, xb)
            knob = Manifold.sphere(1.3, 20).scale((bt / 2.6 + 0.2, 1, 1)).translate(((xa + xb) / 2, yt + s * 0.4, L(yt) - 0.6))
            if not config.FDM:  # a row of drilled dots along the outer face
                dots = []
                for k in range(1, 9):
                    y = ya - s * k * 2.8
                    if s * y < 1.0:
                        break
                    dots.append(cyl_x(y, L(y) - 0.6, 0.35, sx * Xe - 0.35 if sx > 0 else sx * Xe - 1,
                                      sx * Xe + 1 if sx > 0 else sx * Xe + 0.35, 12))
                board = D(board, dots)
            extra += [board, knob]
    # smoke louvre on the ridge over the hearth: a slab box with slots under a small gabled cap
    lx, ly = 5.0, 3.0
    louv = box(-lx, lx, -ly, ly, r_top - 2.0, r_top + 3.2)
    louv = D(louv, [box(-lx + 1.4 + k * 2.4, -lx + 2.6 + k * 2.4, -ly - 1, ly + 1, r_top + 0.6, r_top + 2.4)
                    for k in range(4)])
    cap = prism([(-ly - 1.2, r_top + 3.0), (ly + 1.2, r_top + 3.0), (0, r_top + 3.0 + ly + 1.2)], -lx - 0.8, lx + 0.8)
    extra += [louv, cap]
    roof = U([roof] + extra)
    return {"hall": hall, "roof": roof}


mead_hall.open_view = (("roof",),)
mead_hall.open_el = 72.0

MEAD_HALL = {
    "mtn_mead_hall": ("Mead Hall", (3, 2), mead_hall),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_mead_hall.py",
#  "items": [
#   {"id": "village:mtn_mead_hall", "name": "Mead Hall", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_mead_hall.jpg", "function": "mead_hall",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///

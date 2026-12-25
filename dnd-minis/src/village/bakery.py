"""Rustic Town Bakery (#152, set #146). Bakehouse with a domed bread oven built out from the back wall.
Builder returns {piece_name: Manifold} in assembled position and is registered in buildings.BUILDINGS."""
import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import (FLOOR, G, T, D, U, box, cyl, cyl_y, floor_flags, gable_roof, on_face, prism, rod,
                          stone_texture, walls)


def _loaf(x, y, z, length, width, height, along_x=True, scores=3):
    """Long loaf resting on z: a squashed half-ellipsoid with diagonal score cuts (resin only)."""
    sx, sy = (length / 2, width / 2) if along_x else (width / 2, length / 2)
    b = Manifold.sphere(1.0, config.seg(40)).scale((sx, sy, height)).translate((x, y, z - 0.25))
    b = b ^ box(x - sx - 1, x + sx + 1, y - sy - 1, y + sy + 1, z, z + height + 1)
    if config.FDM or scores == 0:
        return b
    cuts = []
    for k in range(scores):
        f = (k + 0.5) / scores - 0.5
        c = box(-0.17, 0.17, -width, width, -0.4, 0.4).rotate((0, 0, 35))
        c = c.translate((f * length * 0.8, 0, height - 0.15))
        if not along_x:
            c = c.rotate((0, 0, 90))
        cuts.append(c.translate((x, y, z)))
    return D(b, cuts)


def _cob(x, y, z, r, h):
    """Round loaf with a cross score on top."""
    b = Manifold.sphere(1.0, config.seg(40)).scale((r, r, h)).translate((x, y, z - 0.2)) ^ box(x - r - 1, x + r + 1, y - r - 1, y + r + 1, z, z + h + 1)
    if config.FDM:
        return b
    g = fdm_pick(0.17, 0.3)
    return D(b, [box(x - r, x + r, y - g, y + g, z + h - 0.35, z + h + 1), box(x - g, x + g, y - r, y + r, z + h - 0.35, z + h + 1)])


def _bakers_sign(x, z):
    """Bracket arm off the front wall (face-local, wall at y = 0, outside at -y) with a board hung
    perpendicular to the wall and a loaf emblem in relief on both faces."""
    rh = config.r_haft(0.5)
    arm = box(x - 0.6, x + 0.6, -7.2, 0.3, z - 0.6, z + 0.6)
    scroll = cyl_y(x, z + 1.5, 1.3, -7.2, -6.0, 32) - cyl_y(x, z + 1.5, fdm_pick(0.55, 0.3), -8, -5, 16)  # curled arm tip
    brace = rod((x, -0.2, z - 4.5), (x, -4.5, z - 0.3), rh)
    plate = box(x - 1.6, x + 1.6, -0.6, 0.3, z - 5.5, z + 1.2)
    hooks = [rod((x, y, z - 0.5), (x, y, z - 2.4), rh) for y in (-6.2, -2.4)]
    board = box(x - 0.6, x + 0.6, -6.9, -1.6, z - 8.6, z - 2.2)
    rim = D(box(x - 0.9, x + 0.9, -6.9, -1.6, z - 8.6, z - 2.2), [box(x - 2, x + 2, -6.3, -2.2, z - 8.0, z - 2.8)])
    emblem = []
    rel = fdm_pick(0.45, 0.6)
    for s in (-1, 1):  # loaf in relief on both faces: an elongated dome with three slashes
        xa = x + s * 0.6
        lo = Manifold.sphere(1.0, config.seg(40)).scale((rel * 2, 1.9, 1.15)).translate((xa, -4.25, z - 5.4))
        lo = lo ^ (box(xa, xa + 2, -8, 0, z - 9, z) if s > 0 else box(xa - 2, xa, -8, 0, z - 9, z))
        if not config.FDM:
            for k in (-1, 0, 1):
                c = box(-2, 2, -0.16, 0.16, -0.45, 0.45).rotate((50, 0, 0)).translate((xa + s * rel, -4.25 + k * 0.95, z - 5.3))
                lo = lo - c
        emblem.append(lo)
    return U([arm, scroll, brace, plate, board, rim] + hooks + emblem)


def _counter(u, w, z0):
    """Counter shelf under the serving hatch (face-local): a plank ledge 4.5 mm proud of the wall on a
    45-degree wedge, continuing through the wall as a narrow inner shelf, also on a 45-degree wedge."""
    x0, x1 = u - w / 2 - 1.4, u + w / 2 + 1.4
    out = prism([(0.3, z0), (-4.5, z0), (-4.5, z0 - 1.2), (0.3, z0 - 6.0)], x0, x1)
    inn = prism([(T - 0.1, z0), (T + 3.5, z0), (T + 3.5, z0 - 1.2), (T - 0.1, z0 - 4.8)], u - w / 2, u + w / 2)
    deck = box(u - w / 2, u + w / 2, -0.1, T + 0.1, z0 - 1.2, z0)   # fills the hatch opening's sill
    grooves = [box(x0 - 1, x1 + 1, y - 0.17, y + 0.17, z0 - 0.3, z0 + 1) for y in (-3.0, -1.5)]
    return D(U([out, inn, deck]), grooves)


def _logs(x0, y0, y1, rng):
    """Firewood stack (logs along Y) against the oven plinth: 3-2-1 rows with end-grain rings."""
    r = 1.6
    logs = []
    rows = [(0, 3), (1, 2), (2, 1)]
    for row, n in rows:
        zc = 1.35 + row * (2 * r - 0.9)
        for k in range(n):
            xc = x0 + r + row * (r - 0.15) + k * (2 * r - 0.3)
            ya, yb = y0 + rng.uniform(0, 0.8), y1 - rng.uniform(0, 0.8)
            lg = cyl_y(xc, zc, r * rng.uniform(0.97, 1.0), ya, yb, config.seg(32))
            if not config.FDM:  # one growth ring on each end
                ring = cyl_y(xc, zc, r * 0.55, ya - 1, ya + 0.25, 24) - cyl_y(xc, zc, r * 0.55 - 0.3, ya - 2, ya + 1, 24)
                lg = lg - ring
            logs.append(lg)
    return U(logs) ^ box(-100, 100, -100, 100, 0, 100)


def _bread_rack(x0, x1, yw, rng):
    """Three-shelf bread rack against the back wall (inner face at y = yw, room at -y): two pairs of
    posts, plank shelves let into the wall, long loaves and cobs on each shelf."""
    dp = 2.8
    pt = fdm_pick(1.0, 1.2)
    bt = fdm_pick(0.8, 1.2)
    ya = yw - dp
    parts = [box(x - pt / 2, x + pt / 2, ya, ya + pt, FLOOR - 0.4, FLOOR + 18.6) for x in (x0 + pt / 2, x1 - pt / 2)]
    parts += [box(x - pt / 2, x + pt / 2, yw - pt, yw + 0.3, FLOOR - 0.4, FLOOR + 18.6) for x in (x0 + pt / 2, x1 - pt / 2)]
    loaves = []
    for k, zs in enumerate((FLOOR + 3.0, FLOOR + 9.5, FLOOR + 16.0)):
        parts.append(box(x0, x1, ya, yw + 0.3, zs - bt, zs))
        x = x0 + 1.6
        while x < x1 - 2.4:
            if (k + int(x)) % 3 == 0:
                loaves.append(_cob(x + 0.8, ya + dp / 2, zs - 0.05, 1.1, 1.1))
                x += 2.6
            else:
                loaves.append(_loaf(x + 0.9, ya + dp / 2, zs - 0.05, 3.6, 1.8, 1.2, along_x=False, scores=2))
                x += 2.3
    return U(parts + loaves)


def _bread_basket(x, y, r, h):
    """Round wicker basket on the floor heaped with cobs: a solid body with weave grooves (resin only),
    a proud rim and three cobs sitting in the top."""
    body = cyl(x, y, FLOOR - 0.4, r, h + 0.4, config.seg(40), r2=r + 0.4)
    rim = cyl(x, y, FLOOR + h - 0.9, r + 1.0, 0.9, config.seg(40))   # a 0.6 mm roll proud of the body top
    if not config.FDM:
        body = D(body, [cyl(x, y, z, r + 1.0, 0.3, config.seg(40)) - cyl(x, y, z - 0.5, r + 0.1 + 0.4 * (z - FLOOR) / h - 0.3, 1.3, config.seg(40))
                        for z in np.arange(FLOOR + 0.8, FLOOR + h - 1.0, 1.0)])
    cobs = [_cob(x + 0.9 * r * np.cos(a), y + 0.9 * r * np.sin(a) * 0.6, FLOOR + h - 0.4, 0.45 * r + 0.3, 0.5 * r + 0.3) for a in (0.3, 2.4, 4.4)]
    return U([body, rim] + cobs)


def _flour_bin(x, y, lx, ly, h):
    """Lidded plank flour bin on two skids, with a strap across the lid and a scoop on top."""
    bin_ = box(x - lx / 2, x + lx / 2, y - ly / 2, y + ly / 2, FLOOR + 0.6, FLOOR + h)
    skids = [box(x - lx / 2 + 0.3, x + lx / 2 - 0.3, yy - 0.6, yy + 0.6, FLOOR - 0.4, FLOOR + 0.7) for yy in (y - ly / 2 + 0.9, y + ly / 2 - 0.9)]
    lo = fdm_pick(0.4, 1.0)
    lid = box(x - lx / 2 - lo, x + lx / 2 + lo, y - ly / 2 - lo, y + ly / 2 + lo, FLOOR + h - 0.01, FLOOR + h + fdm_pick(0.8, 1.0))
    zl = FLOOR + h + fdm_pick(0.8, 1.0)
    strap = box(x - 0.6, x + 0.6, y - ly / 2 - 0.6, y + ly / 2 + 0.6, FLOOR + h - 1.2, zl + 0.2)
    planks = [box(x - lx / 2 - 0.1, x + lx / 2 + 0.1, y - ly / 2 - 0.1, y + ly / 2 + 0.1, z - 0.15, z + 0.15) -
              box(x - lx / 2 + 0.3, x + lx / 2 - 0.3, y - ly / 2 + 0.3, y + ly / 2 - 0.3, z - 1, z + 1)
              for z in ((FLOOR + 2.4, FLOOR + 4.2) if not config.FDM else ())]
    scoop = cyl(x + lx / 4, y, zl - 0.2, 0.9, 1.0, 24) + box(x + lx / 4 - 0.4, x + lx / 4 + 0.4, y - 0.9 - 2.2, y - 0.6, zl - 0.2, zl + fdm_pick(0.6, 1.2))
    return D(U([bin_, lid, strap, scoop] + skids), planks)


def _oven_rake(x, yw, rr):
    """Oven rake (ash scraper) leaning on the back wall: a haft from the floor to a short cross blade
    resting against the wall."""
    handle = rod((x, yw - 2.4, FLOOR - 0.3), (x, yw - 0.8, FLOOR + 22.0), rr)
    head = box(x - 1.8, x + 1.8, yw - 1.0 - fdm_pick(0.8, 1.0), yw + 0.1, FLOOR + 21.0, FLOOR + 23.2)
    return handle + head


def bakery(seed=152):
    """Half-timber bakehouse on a fieldstone plinth. A domed clay oven on a stone base is built out from
    the back wall, with its own small stone chimney rising clear of the roof's back eave; the oven mouth
    opens into the room over a stone apron. The street front has a serving hatch with shutters folded
    open and a counter shelf (loaves on it) and a hanging sign with a loaf emblem. The door is in the
    east end wall. Inside: a kneading table, flour sacks and bin, a bread rack, bread baskets, a peel and an
    oven rake. Two pieces: walls (with the oven) and a removable thatched roof."""
    rng = np.random.default_rng(seed)
    w, d = 2 * G - 8.0, 30.0                 # 42.8 x 30; the oven takes the back of the footprint
    yc = -2.5                                # body centre: front at -17.5, back at +12.5 (world)
    hw = 36.0
    plinth = 6.0

    hatch_u, hatch_w, hatch_z = -6.0, 14.0, 15.0
    faces = {"front": [{"kind": "window", "u": hatch_u, "z0": hatch_z, "w": hatch_w, "h": 10.0, "shutters": True}],
             "right": [{"kind": "door", "u": 4.0, "z0": FLOOR, "w": 11.0, "h": 31.0, "leaf": "left"}],
             "left": [{"kind": "window", "u": 0.0, "z0": 15.0, "w": 8.0, "h": 10.0, "shutters": True}],
             "back": [{"kind": "window", "u": -15.5, "z0": 17.0, "w": 6.0, "h": 8.0, "shutters": False}]}
    body = walls(w, d, hw, faces, "timber", rng, plinth=plinth)
    flags = floor_flags(w, d, FLOOR, rng, size=4.6)   # always drawn: keeps the rng sequence
    if not config.FDM:  # FDM: the 0.4 mm joints are below one extrusion line
        body = body - flags
    # a serving hatch has no glazing bars: clear the window's mullion and transom out of the opening
    body = body - on_face(box(hatch_u - hatch_w / 2, hatch_u + hatch_w / 2, -0.1, T + 0.1, hatch_z, hatch_z + 10.0), "front", w, d)
    body = body + on_face(_counter(hatch_u, hatch_w, hatch_z), "front", w, d)
    rng_b = np.random.default_rng(seed + 3)
    loaves = [_loaf(hatch_u - 4.0, -2.4, hatch_z, 5.2, 2.2, 1.5), _loaf(hatch_u + 1.5, -2.6, hatch_z, 4.6, 2.0, 1.4),
              _cob(hatch_u + 6.5, -2.4, hatch_z, 1.7, 1.5)]
    body = body + on_face(U(loaves), "front", w, d)
    body = body + on_face(_bakers_sign(15.0, 31.0), "front", w, d)

    # ---- oven: stone base, clay dome with coursing, arched mouth into the room, chimney
    yb = d / 2                               # back wall outer face (centred coords)
    ox, oy1 = 11.0, yb + 11.3                # base half-width, base back face
    zb = 8.0                                 # oven floor / base top
    R = 10.0
    base = box(-ox, ox, yb - 0.3, oy1, 0, zb)
    tex = []
    kw = dict(quoins=True, proud=(0.2, 0.45))
    tex.append(stone_texture(2 * ox, 0, zb, rng, **kw).rotate((0, 0, 180)).translate((0, oy1, 0)))
    ly = oy1 - yb
    tex.append(stone_texture(ly, 0, zb, rng, quoins=False, proud=(0.2, 0.45)).rotate((0, 0, -90)).translate((-ox, yb + ly / 2, 0)))
    tex.append(stone_texture(ly, 0, zb, rng, quoins=False, proud=(0.2, 0.45)).rotate((0, 0, 90)).translate((ox, yb + ly / 2, 0)))
    cap = box(-ox - 0.5, ox + 0.5, yb - 0.3, oy1 + 0.5, zb - 0.01, zb + 0.9)   # flat coping on the base
    keep = box(-50, 50, yb - 0.3, 50, zb, 50)
    dome = Manifold.sphere(R, config.seg(96)).translate((0, yb, zb + 0.5)) ^ keep
    # clay coursing: V grooves round the dome, cut along the surface normal so neither edge leaves a
    # feather lip (a horizontal slab cut leaves a thin wedge over each groove where the dome is flat)
    gw, gd = fdm_pick(0.5, 0.8), fdm_pick(0.3, 0.45)
    grooves = []
    for zr in ((2.5, 5.3, 7.7) if not config.FDM else (2.5, 5.3)):      # heights above the dome centre
        a = np.arcsin(zr / R)
        n, t = np.array([np.cos(a), np.sin(a)]), np.array([-np.sin(a), np.cos(a)])
        c = R * n
        prof = [c + t * gw / 2 + n * 1.0, c - t * gw / 2 + n * 1.0, c - t * gw / 2, c - n * gd, c + t * gw / 2]
        cs = CrossSection([[(float(px), float(py)) for px, py in prof[::-1]]])   # counter-clockwise
        grooves.append(Manifold.revolve(cs, config.seg(96)).translate((0, yb, zb + 0.5)) ^ box(-50, 50, yb + 0.6, 50, -50, 50))
    dome = D(dome, grooves)
    # chimney: square stone flue rising from the dome, clear of the back eave (eave at yb + 2.6)
    cx, cy, cw = -4.5, yb + 7.0, 4.2
    ctop = hw + 5.0
    chim = box(cx - cw / 2, cx + cw / 2, cy - cw / 2, cy + cw / 2, zb + 2.0, ctop)
    ctex = [box(cx - cw / 2 - 0.1, cx + cw / 2 + 0.1, cy - cw / 2 - 0.1, cy + cw / 2 + 0.1, z, z + 0.3) -
            box(cx - cw / 2 + 0.3, cx + cw / 2 - 0.3, cy - cw / 2 + 0.3, cy + cw / 2 - 0.3, z - 1, z + 1)
            for z in (np.arange(zb + R * 0.9, ctop - 1.5, 2.4) if not config.FDM else ())]   # FDM: no 0.3 mm courses
    chim = D(chim, ctex)
    ccap = box(cx - cw / 2 - 0.6, cx + cw / 2 + 0.6, cy - cw / 2 - 0.6, cy + cw / 2 + 0.6, ctop, ctop + 1.2)
    ccap = Manifold.batch_hull([box(cx - cw / 2, cx + cw / 2, cy - cw / 2, cy + cw / 2, ctop - 0.6, ctop - 0.59), ccap])
    flue = box(cx - 1.0, cx + 1.0, cy - 1.0, cy + 1.0, ctop - 4, ctop + 2)
    oven = U([base, U(tex), cap, dome, D(U([chim, ccap]), [flue])])
    body = body + oven

    # oven mouth: arched opening through the back wall into a hollow in the dome, over a stone apron
    mw, mh = 7.0, 6.0
    mz = zb + 0.9
    mouth = box(-mw / 2, mw / 2, yb - T - 1, yb + 5.5, mz, mz + mh - mw / 2) + cyl_y(0, mz + mh - mw / 2, mw / 2, yb - T - 1, yb + 5.5, 48)
    body = body - mouth
    yi = yb - T
    apron = box(-6.5, 6.5, yi - 4.0, yi + 0.1, FLOOR - 0.3, mz)
    ap_tex = [box(x - 0.17, x + 0.17, yi - 4.1, yi, mz - 0.3, mz + 0.1) for x in (-3.3, 0.0, 3.3)]
    ad = fdm_pick(0.6, 1.0)                  # arch ring and jambs stand proud of the wall face
    arch = cyl_y(0, mz + mh - mw / 2, mw / 2 + 1.6, yi - ad, yi + 0.1, 48) - cyl_y(0, mz + mh - mw / 2, mw / 2, yi - 1, yi + 1, 48)
    arch = arch - box(-20, 20, yi - 1, yi + 1, 0, mz + mh - mw / 2)
    jambs = [box(-mw / 2 - 1.6, -mw / 2, yi - ad, yi + 0.1, mz, mz + mh - mw / 2),
             box(mw / 2, mw / 2 + 1.6, yi - ad, yi + 0.1, mz, mz + mh - mw / 2)]
    body = body + D(apron, ap_tex) + U([arch] + jambs)

    # firewood stack against the east side of the oven base
    body = body + _logs(ox - 0.3, yb + 1.5, oy1 - 0.5, rng_b)

    # ---- interior: kneading table, flour sacks, bread peel leaning by the oven
    ix0 = -w / 2 + T
    tt = fdm_min(1.2, 1.4)
    tz = FLOOR + 10.0
    tx0, tx1, ty0, ty1 = ix0 + 1.0, ix0 + 7.5, -9.0, 6.0
    table = [box(tx0, tx1, ty0, ty1, tz - tt, tz)]
    table += [box(x - 0.7, x + 0.7, y - 0.7, y + 0.7, FLOOR - 0.3, tz - tt + 0.05)
              for x in (tx0 + 1.0, tx1 - 1.0) for y in (ty0 + 1.0, ty1 - 1.0)]
    trough = D(box(tx0 + 0.6, tx1 - 0.6, ty0 + 2.0, ty0 + 9.0, tz - 0.05, tz + 2.4),
               [box(tx0 + 0.6 + fdm_min(0.8, 1.1), tx1 - 0.6 - fdm_min(0.8, 1.1), ty0 + 2.0 + fdm_min(0.8, 1.1),
                    ty0 + 9.0 - fdm_min(0.8, 1.1), tz + 0.8, tz + 3)])
    dough = Manifold.sphere(1.0, 32).scale((1.8, 2.4, 1.0)).translate(((tx0 + tx1) / 2, ty0 + 5.5, tz + 0.8)) ^ box(-50, 50, -50, 50, tz + 0.8, 50)
    cobs = [_cob((tx0 + tx1) / 2, ty1 - 2.5, tz, 1.6, 1.4)]
    sacks = []
    for sx_, sy_, h_ in ((w / 2 - T - 3.2, -d / 2 + T + 3.2, 7.0), (w / 2 - T - 3.0, -d / 2 + T + 9.6, 6.0)):
        sk = Manifold.sphere(1.0, 40).scale((2.8, 2.8, h_ / 2)).translate((sx_, sy_, FLOOR + h_ / 2 - 0.6)) ^ box(-50, 50, -50, 50, FLOOR - 0.3, 50)
        neck = cyl(sx_, sy_, FLOOR + h_ - 1.4, 1.2, 2.4, 24, r2=0.8)
        tie = cyl(sx_, sy_, FLOOR + h_ - 0.4, 1.35, fdm_min(0.6, 1.0), 24)
        sacks.append(U([sk, neck, tie]))
    # sacks sit on the right half, clear of the door swing (the door is in the right wall toward the back)
    peel_x = 10.5
    rr = config.r_haft(0.5)
    pt = fdm_min(0.8, 1.1)
    handle = rod((peel_x, yi - 2.6, FLOOR - 0.2), (peel_x, yi - 0.9, FLOOR + 20.0), rr)
    blade = prism([(yi - 0.9 - pt, FLOOR + 19.5), (yi - 0.9, FLOOR + 19.5), (yi - 0.2, FLOOR + 27.5), (yi - 0.2 - pt, FLOOR + 27.5)],
                  peel_x - 2.6, peel_x + 2.6)
    blade = blade + box(peel_x - 2.6, peel_x + 2.6, yi - 0.25, yi + 0.1, FLOOR + 26.0, FLOOR + 27.5)
    # bread rack west of the oven mouth, baskets along the front wall east of the hatch, a flour bin
    # beside the kneading table and an oven rake leaning beside the peel (the door swing stays clear)
    kit = [_bread_rack(-16.5, -6.6, yi, rng_b),
           _bread_basket(4.5, -d / 2 + T + 2.8, 2.2, 3.0), _bread_basket(9.6, -d / 2 + T + 2.6, 1.9, 2.6),
           _flour_bin(-8.0, -2.0, 5.0, 4.0, 5.0), _oven_rake(13.6, yi, rr)]
    inside = U(table + [trough, dough, handle, blade] + cobs + sacks + kit)
    walls_piece = U([body, inside]).translate((0, yc, 0))

    # ---- roof: steep thatch, timber gables
    rng_r = np.random.default_rng(seed + 1)
    roof, _ = gable_roof(w, d, hw, rng_r, pitch=50, kind="thatch", gable="timber")
    return {"walls": walls_piece, "roof": roof.translate((0, yc, 0))}


bakery.open_view = (("roof",),)
bakery.open_el = 72.0


BAKERY = {
    "rustic_bakery": ("Bakery", (2, 2), bakery),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/bakery.py",
#  "items": [
#   {"id": "village:rustic_bakery", "name": "Bakery", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_bakery.jpg", "function": "bakery",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///

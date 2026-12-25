"""Japan-Inspired Village (#230): Training Hall (#247, `jp_dojo`, 3x2).

A long timber-and-plaster martial training hall on a dressed-stone footing, under a removable tiled
hip-and-gable roof with lifted corners (curved roof kit, vkit_hip.hip_roof, #136). The front opens
through a wide doorway whose two sliding lattice panels stand slid aside, under a name board; a plank
veranda with a stone step runs along the front. Inside: a polished plank floor, a raised dais across
the back with an edge beam, a small wall shrine shelf, a hanging scroll, a drum on a stand and two
cushions; a rack of practice spears standing on the left wall, a wall rack of wooden practice swords
on three levels on the right wall, and a low bench. Outside: packed-earth yard, a training post
bound with rope and a water barrel. Two pieces: walls (with plate, veranda and interior) and roof.
Original design; not a copy of a specific building."""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import FLOOR, T, D, U, box, cyl, cyl_x, cyl_y, floorboards, on_face, prism, rod, shell
from village.vkit_hip import gable_outline, hip_roof
from village.vkit_masonry import lattice_screen, plaster_timber_texture, shoji_panel

W_, D_, HW = 58.0, 32.0, 42.0          # hall shell
OE = 4.0
CX, CY = 0.0, 3.0                      # hall centre (veranda and yard to the front)
HX, HY = 38.1 - 0.3, 25.4 - 0.3        # plate half sizes
DW = 22.0                              # front doorway width
DAIS = 7.0                             # dais depth at the back
Z_DAIS = 2.6                           # dais height above the floor


def _za():
    return fdm_pick(1.0, 1.6)


def _panels(z0, z1):
    """Face-local doorway screens (detail pass #563): four narrower lattice panels, two each side, slid
    aside and stacked face to face on an inner and an outer track
    so together they cover 6.6 mm of wall each side instead of 11.5 mm."""
    pw = DW / 4 + 0.5
    x0 = DW / 2 + 1.7
    inner = shoji_panel(x0, x0 + pw, z0, z1, rail=pw + 2.0)
    outer = shoji_panel(x0 - 0.6, x0 - 0.6 + pw, z0, z1, rail=0.5).translate((0, fdm_pick(-1.15, -1.45), 0))  # face to face
    right = U([inner, outer, box(x0 - 0.6, x0 + pw, fdm_pick(-2.4, -3.0), 0.05, z0, z0 + 1.0)])   # shared sill
    left = right.mirror((1, 0, 0))
    return U([left, right])


def _name_board(z):
    """Face-local plank name board over the doorway with a raised frame and four raised marks."""
    st = fdm_min(1.0, 1.2)
    b = box(-7.0, 7.0, -st - 0.6, -0.6 + 0.05, z, z + 4.2)
    b = b + box(-7.0, 7.0, -0.65, 0.05, z + 0.6, z + 3.6)
    inset = box(-6.2, 6.2, -st - 0.7, -st - 0.6 + fdm_pick(0.3, 0.45), z + 0.7, z + 3.5)
    marks = [box(-5.0 + 2.8 * k, -3.6 + 2.8 * k, -st - 0.7, -st - 0.6 + fdm_pick(0.3, 0.45) + 0.05, z + 1.1, z + 3.1) for k in range(4)]
    if config.FDM:                                        # #563: no inset frame in FDM (its 0.8 mm border read thin)
        marks = [box(-5.0 + 2.8 * k, -3.6 + 2.8 * k, -st - 1.2, -st - 0.6 + 0.05, z + 1.1, z + 3.1) for k in range(4)]
        return U([b] + marks)
    return U([b - inset] + marks)


def _spear_rack(x, y0, y1, z0):
    """Free-standing rack against the left wall (x = wall inner face): base board with sockets,
    top rail on two posts, five practice spears standing in it."""
    xr = x + 2.0
    base = box(x, x + 3.6, y0, y1, z0 - 0.1, z0 + 1.4)
    posts = [box(x, x + 1.4, y - 0.7, y + 0.7, z0, z0 + 25.0) for y in (y0 + 0.7, y1 - 0.7)]
    rail = box(x, x + 3.6, y0, y1, z0 + 21.0, z0 + 22.4)
    rs = config.r_haft(0.5)
    spears = []
    n = 5
    for k in range(n):
        y = y0 + 2.2 + k * (y1 - y0 - 4.4) / (n - 1)
        spears.append(cyl(xr, y, z0 + 1.0, rs, 28.0, 12))
        spears.append(cyl(xr, y, z0 + 29.0, rs, 2.6, 12, r2=0.25 if not config.FDM else 0.65))   # blunt wooden tip (FDM 0.65, #563)
        spears.append(cyl(xr, y, z0 + 24.0, rs + fdm_pick(0.35, 0.3), 1.0, 12))                     # binding
    return U([base, rail] + posts + spears)


def _sword_rack(x, y0, y1, z0):
    """Wall rack on the right wall (x = wall inner face): two uprights with pegs on three levels,
    a wooden practice sword (grip, guard, curved-back blade) lying across each pair of pegs."""
    ups = [box(x - 1.4, x, y - 0.8, y + 0.8, z0 + 4.0, z0 + 26.0) for y in (y0 + 1.5, y1 - 1.5)]
    parts = list(ups)
    rs = config.r_haft(0.55)
    for lvl, z in enumerate((z0 + 8.0, z0 + 14.5, z0 + 21.0)):
        for y in (y0 + 1.5, y1 - 1.5):
            parts.append(box(x - 3.2, x - 1.3, y - 0.5, y + 0.5, z - 1.4, z - 0.4))           # peg
            parts.append(box(x - 3.2, x - 2.4, y - 0.5, y + 0.5, z - 0.5, z + 0.6))           # peg lip
        xs = x - 2.2
        g0, g1 = y0 - 0.5, y0 + 4.0                                                          # grip
        parts.append(cyl_y(xs, z, rs + 0.15, g0, g1, 16))
        parts.append(cyl_y(xs, z, 1.3, g1, g1 + fdm_min(0.6, 1.0), 24))                      # guard
        blade = cyl_y(xs, z, rs, g1, y1 + 0.5, 16)
        tip = Manifold.sphere(rs, 16).translate((xs, y1 + 0.5, z))
        parts += [blade, tip]
    return U(parts)


def _drum(x, y, z0):
    """Barrel drum on a low wooden stand with a stick resting on top."""
    legs = [box(x + sx * 2.6 - 0.5, x + sx * 2.6 + 0.5, y - 2.2, y + 2.2, z0 - 0.1, z0 + 3.8) for sx in (-1, 1)]
    cradle = box(x - 3.1, x + 3.1, y - 2.2, y + 2.2, z0 + 2.4, z0 + 3.4)
    body = cyl_y(x, z0 + 6.2, 3.0, y - 2.0, y + 2.0, config.seg(40)) + cyl_y(x, z0 + 6.2, 3.3, y - 0.8, y + 0.8, config.seg(40))
    heads = [cyl_y(x, z0 + 6.2, 3.15, yy - 0.3, yy + 0.3, config.seg(40)) for yy in (y - 2.0, y + 2.0)]
    studs = [Manifold.sphere(0.4 if not config.FDM else 0.55, 12).translate((x + 3.15 * np.cos(a), yy, z0 + 6.2 + 3.15 * np.sin(a)))
             for yy in (y - 1.6, y + 1.6) for a in np.linspace(0, 2 * np.pi, 10, endpoint=False)]
    stick = rod((x - 2.0, y - 0.3, z0 + 9.6), (x + 2.6, y + 0.4, z0 + 9.3), config.r_haft(0.45))
    return U(legs + [cradle, body, stick] + heads + studs)


def _interior(rng):
    w, d = W_, D_
    ix0, ix1, iy0, iy1 = -w / 2 + T, w / 2 - T, -d / 2 + T, d / 2 - T
    zf = FLOOR
    parts = []
    # dais across the back: raised plank platform with an edge beam and a front step
    yd = iy1 - DAIS
    dais = box(ix0 - 0.1, ix1 + 0.1, yd, iy1 + 0.1, zf - 0.1, zf + Z_DAIS)
    g = fdm_pick(0.3, 0.6)
    dais = D(dais, [box(x - g / 2, x + g / 2, yd - 1, iy1 + 1, zf + Z_DAIS - 0.3, zf + Z_DAIS + 1) for x in np.arange(ix0 + 3.0, ix1, 3.0)])
    beam = box(ix0 - 0.1, ix1 + 0.1, yd - 0.4, yd + fdm_min(1.0, 1.2), zf, zf + Z_DAIS + 0.3)
    step = box(-5.0, 5.0, yd - 2.4, yd, zf - 0.1, zf + Z_DAIS / 2)
    parts += [dais, beam, step]
    zd = zf + Z_DAIS
    # wall shrine shelf on two brackets with a small gabled shrine, and a hanging scroll
    sh = box(-5.5, 5.5, iy1 - 3.6, iy1 + 0.1, zd + 20.0, zd + 21.0)
    brk = [prism([(iy1 + 0.1, zd + 20.05), (iy1 - 3.0, zd + 20.05), (iy1 + 0.1, zd + 17.0)], x - 0.5, x + 0.5) for x in (-4.0, 4.0)]
    shrine = box(-2.0, 2.0, iy1 - 3.0, iy1 - 0.4, zd + 20.9, zd + 24.0)
    sroof = prism([(iy1 - 3.6, zd + 24.0), (iy1 + 0.1, zd + 24.0), (iy1 + 0.1, zd + 26.2), (iy1 - 1.7, zd + 26.2)], -2.6, 2.6)
    doors = box(-1.2, 1.2, iy1 - 3.2, iy1 - 2.8, zd + 21.3, zd + 23.6)
    st = fdm_min(0.6, 1.0)
    scroll = box(-14.0, -9.0, iy1 - st, iy1 + 0.1, zd + 4.0, zd + 18.0)
    rr = fdm_min(0.6, 0.8)
    rollers = [cyl_x(iy1 - rr, z, rr, -14.6, -8.4) for z in (zd + 4.0, zd + 18.0)]
    strokes = [box(-12.0, -11.0, iy1 - st - 0.3, iy1 - st + 0.1, zd + 6.0 + 3.0 * k, zd + 7.8 + 3.0 * k) for k in range(4)]
    parts += [sh, shrine, sroof, doors, scroll] + brk + rollers + strokes
    parts.append(_drum(13.0, iy1 - 3.4, zd))
    for x in (-3.5, 3.5):
        parts.append(box(x - 2.0, x + 2.0, yd + 1.2, yd + 4.4, zd - 0.1, zd + 0.9))     # cushions
    # weapon racks
    parts.append(_spear_rack(ix0, iy0 + 4.0, iy0 + 17.0, zf))
    parts.append(_sword_rack(ix1, iy0 + 2.0, iy0 + 18.0, zf))
    # low bench along the front wall to the left of the doorway, with a folded towel
    bench = box(-22.0, -14.0, iy0 + 0.0, iy0 + 3.0, zf + 3.0, zf + 4.2)
    blegs = [box(x - 0.6, x + 0.6, iy0 + 0.2, iy0 + 2.8, zf - 0.1, zf + 3.1) for x in (-21.0, -15.0)]
    towel = box(-20.0, -17.0, iy0 + 0.5, iy0 + 2.5, zf + 4.1, zf + 5.0)
    parts += [bench, towel] + blegs
    parts += [_plaques(ix0, iy0 + 17.4, iy1 - 0.6, zd + 9.0), _target(17.5, yd - 4.5, zf), _clothes_pegs(13.5, 25.5, iy0, zf + 19.0)]
    return U(parts)


def _plaques(x, y0, y1, z0):
    """Name plaques (#563) on the left wall over the dais: a moulded board hung with a row of
    narrow wooden tags, each with a raised name stroke, the last few hung a step lower."""
    st = fdm_min(0.6, 1.2)
    board = box(x - 0.05, x + st, y0, y1, z0 + 7.0, z0 + 8.4)
    parts = [board]
    n = fdm_pick(6, 5)
    gp = 0.5
    tw = (y1 - y0 - gp * (n + 1)) / n
    for k in range(n):
        ya = y0 + gp + k * (tw + gp)
        dz = 0.8 if k >= n - 2 else 0.0
        tag = box(x - 0.05, x + st, ya, ya + tw, z0 + 0.6 - dz, z0 + 6.6 - dz)
        stroke = box(x + st - 0.05, x + st + fdm_pick(0.3, 0.45), ya + tw / 2 - 0.25, ya + tw / 2 + 0.25, z0 + 1.6 - dz, z0 + 5.6 - dz)
        parts += [tag] if config.FDM else [tag, stroke]          # FDM: no name strokes
    return U(parts)


def _target(x, y, z0):
    """Straw archery target (#563): a bound straw boss (cylinder facing -X) with two ring grooves and
    a centre dot, on an A-frame stand of two splayed legs and a cross bar."""
    zc = z0 + 6.4
    r = 3.4
    boss = cyl_x(y, zc, r, x - 1.2, x + 1.2, config.seg(40))
    g = fdm_pick(0.35, 0.6)
    for rr in ((2.0,) if config.FDM else (1.3, 2.5)):
        boss = boss - (cyl_x(y, zc, rr + g / 2, x - 1.4, x - 0.9, config.seg(40)) - cyl_x(y, zc, rr - g / 2, x - 1.5, x - 0.8, config.seg(40)))
    dot = cyl_x(y, zc, 0.6, x - 1.5, x - 1.0, 16)
    bh = fdm_pick(0.3, 0.55)
    binds = [cyl_x(y, zc, r + fdm_pick(0.25, 0.4), xx - bh, xx + bh, config.seg(40)) for xx in ((x - 0.5, x + 0.5) if not config.FDM else (x,))]
    rl = config.r_haft(0.55)
    legs = [rod((x + 0.6, y + s * 3.6, z0 - 0.1), (x + 0.6, y + s * 1.6, zc - 1.0), rl, seg=10) for s in (-1, 1)]
    back = rod((x + 3.4, y, z0 - 0.1), (x + 1.0, y, zc), rl, seg=10)
    bar = cyl_y(x + 0.6, z0 + 2.4, rl, y - 3.0, y + 3.0, 10)
    feet = [cyl(x + 0.6, y + s * 3.6, z0 - 0.1, 0.9, 0.5, 12) for s in (-1, 1)] + [cyl(x + 3.4, y, z0 - 0.1, 0.9, 0.5, 12)]
    return U([boss, dot, back, bar] + binds + legs + feet)


def _clothes_pegs(x0, x1, y, z):
    """Peg rail (#563) on the inner face of the front wall (y = inner face) with three pegs; a training
    jacket hangs from the outer two (torso, sleeves falling straight, collar band) and a belt from the
    middle one."""
    st = fdm_min(1.0, 1.2)
    parts = [box(x0, x1, y - 0.05, y + st, z, z + 1.2)]
    xs = (x0 + 1.8, (x0 + x1) / 2, x1 - 1.8)
    for xp in xs:
        parts.append(cyl_y(xp, z + 0.6, config.r_haft(0.5), y + st - 0.1, y + st + 1.8, 10))
    jt = fdm_min(0.8, 1.2)
    for xp in (xs[0], xs[2]):
        yb = y - 0.05                                           # hanging flat against the wall
        torso = box(xp - 1.4, xp + 1.4, yb, yb + jt, z - 7.5, z + 0.2)
        sleeves = [box(min(xp + sx * 1.3, xp + sx * 2.5), max(xp + sx * 1.3, xp + sx * 2.5), yb, yb + jt, z - 5.6, z - 0.4) for sx in (-1, 1)]
        collar = box(xp - 0.3, xp + 0.3, yb + jt - 0.05, yb + jt + fdm_pick(0.3, 0.45), z - 3.2, z + 0.2)
        parts += [torso, collar] + sleeves
    belt = box(xs[1] - fdm_pick(0.45, 0.6), xs[1] + fdm_pick(0.45, 0.6), y - 0.05, y - 0.05 + jt, z - 9.0, z + 0.2)
    return U(parts + [belt])


def _yard_lantern(x, y):
    """Round stone yard lantern (#563), after `jp_teahouse._lantern` but with 1 mm vertical lands on
    the platform and the cap rim (the borrowed lantern's 0.6 mm platform and knife-edged cap measured
    thin in FDM): footing, post, platform, firebox with four recessed light openings, cap, finial."""
    base = cyl(x, y, 0, 2.4, 1.4, r2=2.0)
    post = cyl(x, y, 1.3, 1.1, 5.2)
    plat = cyl(x, y, 6.3, 1.1, 1.3, r2=2.4) + cyl(x, y, 7.55, 2.4, 1.0)
    fb = cyl(x, y, 8.5, 1.8, 3.2)
    win, dep = fdm_pick((0.8, 0.9), (1.0, 0.8))
    fb = D(fb, [box(x - win, x + win, y - 3, y - 1.8 + dep, 9.2, 11.0), box(x - win, x + win, y + 1.8 - dep, y + 3, 9.2, 11.0),
                box(x - 3, x - 1.8 + dep, y - win, y + win, 9.2, 11.0), box(x + 1.8 - dep, x + 3, y - win, y + win, 9.2, 11.0)])
    cap = cyl(x, y, 11.6, 1.8, 1.2, r2=3.2) + cyl(x, y, 12.75, 3.2, 1.0) + cyl(x, y, 13.7, 3.2, 1.8, r2=0.7)
    fin = Manifold.sphere(0.9, config.seg(24)).translate((x, y, 15.9)) + cyl(x, y, 15.3, 0.6, 0.8)
    return U([base, post, plat, fb, cap, fin])


def _walls(rng):
    w, d = W_, D_
    za = _za()
    plate = box(-HX, HX, -HY, HY, 0, za)                     # #563: raked gravel replaces the earth pits
    zf0 = za + 2.0 - FLOOR                                     # hall base: its floor top sits on the footing
    footing = box(-w / 2 - 0.7, w / 2 + 0.7, -d / 2 - 0.7, d / 2 + 0.7, 0.4, za + 2.0).translate((CX, CY, 0))
    body = shell(w, d, HW, floor=FLOOR)
    door = box(-DW / 2, DW / 2, -0.1, T + 0.1, FLOOR, FLOOR + 30.5)
    wins = {"front": [], "back": [(-21.0, 7.0), (-11.5, 6.0), (11.5, 6.0), (21.0, 7.0)],
            "left": [(0.0, 10.0)], "right": [(0.0, 10.0)]}
    # high clerestory strip (#563): small lattice vents between the posts above the tie beam
    clr = {"front": [], "back": [(u, 4.4) for u in (-24.0, -14.5, 0.0, 14.5, 24.0)],
           "left": [(u, 4.4) for u in (-10.7, 0.0, 10.7)], "right": [(u, 4.4) for u in (-10.7, 0.0, 10.7)]}
    ZC0, ZC1 = 32.5, 36.5
    adds = []
    for face in ("front", "right", "back", "left"):
        L = w if face in ("front", "back") else d
        cuts = [box(u - ww / 2, u + ww / 2, -0.1, T + 0.1, 22.0, 30.0) for u, ww in wins[face]]
        cuts += [box(u - ww / 2, u + ww / 2, -0.1, T + 0.1, ZC0, ZC1) for u, ww in clr[face]]
        if face == "front":
            cuts.append(door)
        for c in cuts:
            body = body - on_face(c, face, w, d)
        adds.append(on_face(plaster_timber_texture(L, FLOOR, HW, cuts=cuts, post_pitch=9.7, tie=0.6), face, w, d))
        for u, ww in wins[face]:
            fr = box(u - ww / 2 - 1.0, u + ww / 2 + 1.0, -fdm_min(0.8, 1.2), 0.05, 21.0, 31.0) - box(u - ww / 2, u + ww / 2, -2, 1, 22.0, 30.0)
            adds += [on_face(lattice_screen(u, 22.0, ww, 8.0), face, w, d), on_face(fr, face, w, d)]
        for u, ww in clr[face]:
            fw = fdm_pick(0.8, 1.2)
            fr = box(u - ww / 2 - fw, u + ww / 2 + fw, -fdm_min(0.6, 1.0), 0.05, ZC0 - fw, ZC1 + fw) - box(u - ww / 2, u + ww / 2, -2, 1, ZC0, ZC1)
            # FDM: a single 1.2 mm mullion (a lattice in a 4.4 mm vent leaves sub-line slivers)
            vent = box(u - 0.6, u + 0.6, T * 0.3, T * 0.3 + 1.2, ZC0 - 0.05, ZC1 + 0.05) if config.FDM else lattice_screen(u, ZC0, ww, ZC1 - ZC0)
            adds += [on_face(vent, face, w, d), on_face(fr, face, w, d)]
    bw = fdm_pick(1.6, 1.8)
    front = [box(-DW / 2 - 1.2, DW / 2 + 1.2, -0.9, T, FLOOR + 30.5, FLOOR + 33.0)]          # heavy lintel
    front += [box(s * (DW / 2 + bw / 2) - bw / 2 - 0.2, s * (DW / 2 + bw / 2) + bw / 2 + 0.2, -0.9, T, FLOOR, FLOOR + 30.6) for s in (-1, 1)]
    front += [_panels(FLOOR + 0.2, FLOOR + 30.4), _name_board(FLOOR + 33.0)]
    adds.append(on_face(U(front), "front", w, d))
    body = U([body] + adds)
    body = D(body, [floorboards(w, d, FLOOR, pitch=2.6)])
    body = U([body, _interior(rng)])
    hall = body.translate((CX, CY, zf0))

    # veranda along the front on stone footings, with a stone step at the doorway (world coordinates)
    zv = zf0 + FLOOR
    yfw = CY - d / 2
    vy0 = yfw - 6.0
    x0w, x1w = CX - w / 2, CX + w / 2
    deck = box(x0w, x1w, vy0, yfw + 0.1, 0, zv)
    g = fdm_pick(0.34, 0.6)
    deck = D(deck, [box(x - g / 2, x + g / 2, vy0 - 1, yfw, zv - 0.3, zv + 1) for x in np.arange(x0w + 2.4, x1w - 0.5, 2.4)])
    nosing = box(x0w, x1w, vy0 - 0.5, vy0 + 1.2, zv - 1.4, zv)
    step = box(CX - 6.0, CX + 6.0, vy0 - 3.6, vy0 - 0.3, 0, za + 1.6)
    # yard: a training post bound with rope, a water barrel with a ladle
    px, py = -33.5, -20.5
    post = cyl(px, py, 0, 1.6, 17.0, config.seg(24)) + cyl(px, py, 0, 2.6, za + 0.8, config.seg(24))
    binds = [cyl(px, py, z, 2.0, fdm_min(0.8, 1.0), config.seg(24)) for z in np.arange(6.0, 15.0, 1.6)]
    bx, by = 33.6, -20.8
    barrel = cyl(bx, by, 0, 2.8, 7.0, config.seg(40)) - cyl(bx, by, 6.0, 2.0, 2, config.seg(32))
    water = cyl(bx, by, 5.9, 2.05, 0.4, config.seg(32))
    hoops = [cyl(bx, by, z, 3.1, fdm_min(0.6, 1.0), config.seg(40)) for z in (1.2, 5.4)]
    ladle = rod((bx - 1.0, by, 6.2), (bx - 4.6, by - 1.2, 8.8), config.r_haft(0.45))
    # #563: a second training post on the left, a stone lantern on the right, raked gravel in the yard
    px2, py2 = -33.5, -6.0
    post2 = cyl(px2, py2, 0, 1.4, 14.0, config.seg(24)) + cyl(px2, py2, 0, 2.4, za + 0.8, config.seg(24))
    binds += [cyl(px2, py2, z, 1.8, fdm_min(0.8, 1.0), config.seg(24)) for z in np.arange(5.0, 12.5, 1.6)]
    lantern = _yard_lantern(33.6, -7.0)
    gw, pitch, dep = fdm_pick((0.4, 1.1, 0.3), (0.8, 2.6, 0.3))
    keep = [(px, py, 2.6), (bx, by, 3.1), (px2, py2, 2.4), (33.6, -7.0, 2.4)]
    clear = [cyl(x, y, za - 1, r + 1.2, 2, 32) for x, y, r in keep]
    clear.append(box(CX - 7.0, CX + 7.0, vy0 - 4.4, HY, za - 1, za + 1))            # step
    xg = w / 2 + 1.4                                                                # gravel clear of the footing
    furrows = [box(-HX + 1.6, HX - 1.6, y - gw / 2, y + gw / 2, za - dep, za + 0.1)
               for y in np.arange(-HY + 1.8, vy0 - 0.6, pitch)]                    # along X in front
    furrows += [box(x - gw / 2, x + gw / 2, vy0 - 0.6, HY - 1.6, za - dep, za + 0.1)
                for sx in (-1, 1) for x in np.arange(sx * xg, sx * (HX - 1.6), sx * pitch)]  # along Y at the sides
    rings = []
    for x, y, r in keep:
        rr = r + 0.6
        rings.append(cyl(x, y, za - dep, rr + gw / 2, dep + 0.2, 32) - cyl(x, y, za - dep - 0.1, rr - gw / 2, dep + 0.4, 32))
    plate_rake = D(U(furrows), clear)
    return D(U([plate, footing, hall, deck, nosing, step, post, post2, barrel, water, ladle, lantern] + binds + hoops),
             [plate_rake] + rings)


def _roof(seed):
    rng = np.random.default_rng(seed + 1)
    zt = _za() + 2.0 - FLOOR + HW
    roof, info = hip_roof(W_, D_, zt, rng, kind="tile", gable=8.0, oe=OE, s0=0.5, s1=1.5, p=1.6,
                          lift=1.8, ridge_rise=2.0)
    Xg, B = info["gable_x"], info["B"]
    outline = gable_outline(info)
    zg = outline[0][1]
    tri = [(float(np.sign(y)) * max(0.0, abs(y) - 1.0), z - 1.0) for y, z in outline]
    gw = fdm_pick(0.34, 0.6)
    cuts = []
    for s in (-1, 1):
        xo = s * Xg
        gp = prism(tri, xo - 1.0, xo + 1.0)
        for y in np.arange(-B + 2.4, B - 1.0, 2.4):
            gx0, gx1 = sorted((xo, xo - s * 0.3))
            cuts.append(box(gx0 - 0.01, gx1 + 0.01, y - gw / 2, y + gw / 2, zg - 1, zg + 40) ^ gp)
    return D(roof, cuts).translate((CX, CY, 0))


def jp_dojo(seed=247):
    rng = np.random.default_rng(seed)
    return {"walls": _walls(rng), "roof": _roof(seed)}


jp_dojo.open_view = (("roof",),)
jp_dojo.open_el = 66.0                 # #563: steeper, so the props along the walls show

JP_DOJO = {
    "jp_dojo": ("Training Hall", (3, 2), jp_dojo),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_dojo.py",
#  "items": [
#   {"id": "village:jp_dojo", "name": "Training Hall", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_dojo.jpg", "function": "jp_dojo",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///

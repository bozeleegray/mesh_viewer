"""Forest Treetop Village (#314): Waterfall Bathhouse (`forest_waterfall_bath`, #327).

An open-air bath under a small waterfall, 2x2 squares (50.8 x 50.8 mm), two prints:

    bath - moss plate. Along the back, a mossy rock cliff of stacked boulders with a notch at its top
           from which a waterfall drops (a streaked sheet of water, a stream channel feeding it and a
           ring of splash foam where it plunges) into the pool: an oval of rippled water inside a rim
           of rounded stones, with two stepping stones down into it. Wooden screen walls (plank
           panels with a top rail) run along both sides from the front to the cliff for privacy,
           between living-wood posts with bark ridges and buttress roots. At the front, the changing
           pavilion: four living-wood posts, plank screens either side of a 12 mm wide, 32 mm tall
           doorway under a lintel beam, and inside a bench, a towel rail with a towel, a stool and a
           bucket. Each post ends in a locating pin.
    roof - the removable pavilion roof: a 45-degree hip roof clad in overlapping leaf-shaped shingles
           with raised midribs, a fascia band at the eaves, a ridge roll with a leaf cluster at each
           end, and four socket blocks underneath that take the post pins.

Detail pass (#51): bedding grooves, joints, moss cushions, vines and ferns on the cliff; a deck strip and
a ladle by the pool; woven bamboo lattice windows in the front screens; a deeper FDM fascia under the
eave-row shingles.

Frame: front = -Y, z up; everything inside 50.8 x 50.8 mm.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_fountain import ripples
from village.forest_grove import PH, _leaf_shingle, _moss_plate
from village.forest_small import _bark_trunk, _roots
from village.vkit import CLEAR, D, U, _planks, box, cyl, rod

G = 25.4
H = G
ZE = PH + 34.0                     # eave / post-top height
PX, PY0, PY1 = 19.5, -21.0, -7.0   # pavilion post grid
PR = 1.8                           # post radius
SX = 21.6                          # side screens (outer face at +/- SX)
CLIFF_Y = 8.5                      # cliff face
ZW = PH + 1.6                      # pool water surface
POOL = (0.0, 0.0, 13.5, 7.6)       # cx, cy, rx, ry


def ellipse_cyl(cx, cy, rx, ry, z0, z1):
    return cyl(0, 0, z0, 1.0, z1 - z0, config.seg(64)).scale((rx, ry, 1.0)).translate((cx, cy, 0))


# ------------------------------------------------------------------ cliff and waterfall
def cliff(rng):
    """Stacked boulders along the back edge, highest behind the waterfall notch."""
    parts = []
    tops = []
    for k in range(24):
        x = rng.uniform(-H + 4, H - 4)
        y = rng.uniform(CLIFF_Y + 3.0, H - 3.5)
        hmax = 36.0 - 0.35 * abs(x)
        z = rng.uniform(8.0, hmax)
        r = rng.uniform(4.5, 7.5)
        b = Manifold.sphere(1.0, config.seg(24)).scale((r * rng.uniform(1.0, 1.4), r * rng.uniform(0.8, 1.0), r * rng.uniform(0.7, 0.9)))
        parts.append(Manifold.batch_hull([b.translate((x, y, z)), box(x - r, x + r, y - r * 0.8, y + r * 0.8, PH - 0.3, PH)]))
        tops.append((x, y, z, r))
    # a continuous rock face so nothing overhangs the plate: a battered wall behind the boulders
    face = Manifold.batch_hull([box(-H, H, CLIFF_Y + 2.5, H, PH - 0.3, PH), box(-H + 3, H - 3, CLIFF_Y + 6.0, H - 3.0, 18.0, 18.01),
                                box(-8.0, 8.0, CLIFF_Y + 7.5, H - 7.0, 31.0, 31.01)])
    rock = U(parts + [face]) ^ box(-H, H, CLIFF_Y, H, PH - 0.3, 60)
    # notch and channel at the top for the stream
    notch = box(-3.8, 3.8, CLIFF_Y - 1, H - 6.0, 31.5, 60)
    rock = D(rock, [notch])
    # bedding: shallow horizontal grooves across the cut rock face (not behind the fall), and a few
    # vertical joints cracking down between them
    gw, gd = fdm_pick(0.5, 0.7), fdm_pick(0.5, 0.6)
    cuts = []
    for z in np.arange(PH + 4.5, 31.0, 3.8):
        wob = rng.uniform(-0.6, 0.6)
        for xa, xb in ((-H - 1, -5.2), (5.2, H + 1)):
            cuts.append(box(xa, xb, CLIFF_Y - 1, CLIFF_Y + gd, z + wob, z + wob + gw).rotate((0, rng.uniform(-3, 3), 0)))
    for x in (-15.5, -10.0, 9.0, 14.5, 19.0):
        z0 = rng.uniform(PH + 3.0, 14.0)
        cuts.append(box(x - gw / 2, x + gw / 2, CLIFF_Y - 1, CLIFF_Y + gd, z0, z0 + rng.uniform(6.0, 11.0)).rotate((0, rng.uniform(-8, 8), 0), ))
    rock = D(rock, cuts)
    # moss cushions on the boulder tops (only where they show above the front of the rock)
    moss = []
    for x, y, z, r in tops:
        if z + 0.6 * r > 12.0:
            mr = r * rng.uniform(0.45, 0.65)
            moss.append(Manifold.sphere(1.0, config.seg(20)).scale((mr * 1.2, mr, mr * 0.45))
                        .translate((x, y, z + r * 0.62)))
    rock = U([rock] + moss) ^ box(-H, H, CLIFF_Y, H, PH - 0.3, 60)
    return rock


def vines_and_ferns(rng):
    """Vines trailing down the rock face either side of the fall, and fern clumps at the cliff foot."""
    parts = []
    vr = fdm_pick(0.45, 0.6)
    lt = fdm_pick(0.7, 1.0)
    for x0, L in ((-5.4, 17.0), (5.6, 13.0), (11.5, 11.0)):
        y = CLIFF_Y - vr * 0.3  # half sunk in the face
        z0 = 31.0 if abs(x0) < 7 else 24.0
        pts = [(x0 + 0.7 * math.sin(t * 2.6 + x0), y, z0 - L * t) for t in np.linspace(0, 1, 9)]
        for a, b in zip(pts[:-1], pts[1:]):
            parts.append(rod(a, b, vr, config.seg(10)))
        for k, q in enumerate(pts[1::1]):  # leaves alternating either side, lying against the rock
            sgn = 1 if k % 2 else -1
            leaf = Manifold.sphere(1.0, config.seg(12)).scale((1.0, lt / 2, 0.6)).rotate((0, sgn * 35, 0))
            parts.append(leaf.translate((q[0] + sgn * 0.9, y - 0.1, q[2] + 0.2)))
    for cx in (-10.5, 10.5):  # ferns: fans of arching fronds at the cliff foot
        cy = CLIFF_Y - 1.2
        for k in range(6):
            a = math.radians(-160 + 140 * k / 5) if cx < 0 else math.radians(-20 - 140 * k / 5)
            d = np.array([math.cos(a), math.sin(a), 0.0])
            P = [np.array([cx, cy, PH + 0.2]) + d * (3.4 * t) + np.array([0, 0, 3.2 * math.sin(math.pi * 0.8 * t)])
                 for t in np.linspace(0, 1, 6)]
            for i, (p0, p1) in enumerate(zip(P[:-1], P[1:])):
                w = 0.9 * (1 - i / 6) + 0.35
                blade = Manifold.sphere(1.0, config.seg(12)).scale((w, lt / 2, 1.0))
                ang = math.degrees(math.atan2(d[1], d[0]))
                parts.append(Manifold.batch_hull([blade.rotate((0, 0, ang + 90)).translate(tuple(p0)),
                                                  blade.rotate((0, 0, ang + 90)).translate(tuple(p1))]))
    return U(parts)


def waterfall(rng):
    """Water sheet from the notch to the pool, its top fed by a stream in the channel; vertical streak
    grooves on the face and splash foam at the plunge point."""
    zt = 32.0
    sheet = Manifold.batch_hull([box(-3.6, 3.6, CLIFF_Y + 1.4, CLIFF_Y + 3.4, zt - 0.01, zt + 0.2),
                                 box(-4.2, 4.2, CLIFF_Y - 2.4, CLIFF_Y + 0.2, ZW - 0.3, ZW)])
    gw = fdm_pick(0.35, 0.55)
    streaks = [Manifold.batch_hull([box(x - gw / 2, x + gw / 2, CLIFF_Y + 1.4 - 0.4, CLIFF_Y + 1.4, zt - 1.5, zt - 1.49),
                                    box(x * 1.15 - gw / 2, x * 1.15 + gw / 2, CLIFF_Y - 2.4 - 0.4, CLIFF_Y - 2.4 + 0.4, ZW + 2.0, ZW + 2.01)])
               for x in np.arange(-2.8, 2.9, 1.4)]
    sheet = D(sheet, streaks)
    stream = box(-3.6, 3.6, CLIFF_Y + 1.4, H - 6.5, 31.4, zt + 0.2)
    foam = [Manifold.sphere(rng.uniform(0.9, 1.5), config.seg(16)).scale((1, 1, 0.7))
            .translate((rng.uniform(-4.5, 4.5), CLIFF_Y - 3.0 + rng.uniform(-1.4, 1.4), ZW)) for _ in range(12)]
    return U([sheet, stream] + foam)


# ------------------------------------------------------------------ pool
def pool(rng):
    cx, cy, rx, ry = POOL
    basin = ellipse_cyl(cx, cy, rx + 1.5, ry + 1.5, PH - 0.3, ZW)
    basin = D(basin, [ripples(cx, cy, ZW, 2.0, ry + 0.5, extra=((0.0, CLIFF_Y - 3.0, 2.2),)).scale((rx / ry, 1, 1))])
    stones = []
    n = 26
    for k in range(n):
        a = 2 * math.pi * k / n
        x, y = cx + (rx + 1.6) * math.cos(a), cy + (ry + 1.6) * math.sin(a)
        if y > cy + ry * 0.6 and abs(x) < 6.0:
            continue                                  # the plunge: no rim stones under the fall
        r = rng.uniform(1.6, 2.3)
        stones.append(Manifold.sphere(r, config.seg(16)).scale((1.2, 1.0, 0.75)).rotate((0, 0, math.degrees(a)))
                      .translate((x, y, ZW - 0.3)))
    steps = [Manifold.sphere(1.0, config.seg(20)).scale((2.6, 2.0, 0.9)).translate((x, y, z))
             for x, y, z in ((-4.0, -ry - 3.2, PH + 0.4), (-3.0, -ry - 0.6, ZW + 0.1))]
    # a timber deck strip along the left side of the pool, on two bearers, its boards butted
    dx0, dx1, dy0, dy1 = -SX + 1.4, -rx - 1.6, -3.5, 6.0
    deck = box(dx0, dx1, dy0, dy1, PH + 0.8, PH + 1.9)
    gaps = [box(dx0 - 1, dx1 + 1, y - 0.15, y + 0.15, PH + 1.6, PH + 2.0) for y in np.arange(dy0 + 1.6, dy1 - 0.5, 1.6)]
    deck = D(deck, gaps) if not config.FDM else deck
    bearers = [box(dx0 + 0.3, dx1 - 0.3, y - 0.6, y + 0.6, PH - 0.3, PH + 0.81) for y in (dy0 + 1.0, dy1 - 1.0)]
    # a wooden ladle resting across a rim rock on the right
    lx, ly = rx + 2.6, -1.5
    lrock = Manifold.sphere(1.0, config.seg(20)).scale((2.2, 1.9, 1.4)).translate((lx, ly, PH + 0.3))
    bowl = (Manifold.sphere(1.2, config.seg(20)) - Manifold.sphere(0.9 if not config.FDM else 0.7, config.seg(20)).translate((0, 0, 0.35))) ^ box(-2, 2, -2, 2, -2, 0.35)
    bowl = bowl.translate((lx - 0.6, ly - 1.0, PH + 2.1))
    handle = rod((lx - 0.2, ly - 0.2, PH + 2.2), (lx + 1.4, ly + 3.4, PH + 1.6), fdm_pick(0.4, 0.55), config.seg(10))
    return U([basin] + stones + steps + [deck] + bearers + [lrock, bowl, handle])


# ------------------------------------------------------------------ screens and pavilion
def post(x, y, rng):
    t = _bark_trunk(x, y, PH - 0.3, ZE, lambda z: PR + 0.5 * max(0.0, 1.0 - (z - PH) / 6.0), rng, n_ridge=7)
    pin = cyl(x, y, ZE - 0.01, 0.9, 1.8, config.seg(16))
    return U([t, pin, _roots(x, y, PR, [rng.uniform(0, 360) + 120 * k for k in range(3)], rng, z_top=PH + 3.0, reach=2.6)])


def screen_x(x0, x1, y, z0, z1):
    """Plank screen along x (face toward -y), with a top rail."""
    t = 1.4
    p = _planks(x0, x1, z0, z1, y - t / 2, y + t / 2, pitch=2.4)
    rail = box(x0, x1, y - t / 2 - 0.4, y + t / 2 + 0.4, z1 - 0.01, z1 + 1.2)
    return U([p, rail])


def screen_y(y0, y1, x, z0, z1, outer):
    """Plank screen along y with its grooved face outward (outer = -1: face toward -x)."""
    if outer > 0:
        return screen_x(y0, y1, 0.0, z0, z1).rotate((0, 0, 90)).translate((x, 0, 0))
    return screen_x(-y1, -y0, 0.0, z0, z1).rotate((0, 0, -90)).translate((x, 0, 0))


def pavilion(rng):
    parts = []
    for x in (-PX, PX):
        for y in (PY0, PY1):
            parts.append(post(x, y, rng))
    zt = PH + 24.0
    # side screens from the front posts to the cliff
    for s in (-1, 1):
        parts.append(screen_y(PY0, CLIFF_Y + 3.0, s * (SX - 0.7), PH - 0.3, zt, s))
        parts.append(post(s * PX, CLIFF_Y - 0.8, rng))
    # front screens either side of the doorway, lintel beam over the doorway
    bw = fdm_pick(0.7, 1.0)
    for xa, xb in ((-PX, -6.0), (6.0, PX)):
        scr = screen_x(xa, xb, PY0, PH - 0.3, zt)
        # an upper window of woven bamboo lattice: horizontal and vertical canes, alternately proud
        wx0, wx1, wz0, wz1 = min(xa, xb) + 2.6, max(xa, xb) - 2.6, PH + 14.0, zt - 2.0
        scr = D(scr, [box(wx0, wx1, PY0 - 2, PY0 + 2, wz0, wz1)])
        canes = [box(wx0 - 0.2, wx1 + 0.2, PY0 - 0.3, PY0 + 0.3 + bw * 0.4, z - bw / 2, z + bw / 2)
                 for z in np.arange(wz0 + 1.4, wz1 - 0.6, 1.9)]
        canes += [box(x - bw / 2, x + bw / 2, PY0 - 0.3 - bw * 0.4, PY0 + 0.3, wz0 - 0.2, wz1 + 0.2)
                  for x in np.arange(wx0 + 1.4, wx1 - 0.6, 1.9)]
        frame = box(wx0 - 0.9, wx1 + 0.9, PY0 - 0.95, PY0 + 0.95, wz0 - 0.9, wz1 + 0.9) - box(wx0, wx1, PY0 - 2, PY0 + 2, wz0, wz1)
        parts += [scr, frame] + canes
    parts.append(box(-PX, PX, PY0 - 1.0, PY0 + 1.0, ZE - 2.0, ZE))
    parts.append(box(-PX, PX, PY1 - 1.0, PY1 + 1.0, ZE - 2.0, ZE))
    for s in (-1, 1):
        parts.append(box(s * PX - 1.0, s * PX + 1.0, PY0, PY1, ZE - 2.0, ZE))
    # bench, towel rail with a towel, stool, bucket
    parts.append(box(-SX + 1.4, -SX + 4.6, PY0 + 2.0, PY1 - 0.5, PH - 0.3, PH + 3.2))
    parts.append(box(-SX + 1.2, -SX + 4.8, PY0 + 1.8, PY1 - 0.3, PH + 3.2, PH + 4.0))
    tr = fdm_pick(0.6, 0.7)
    for y in (PY0 + 3.0, PY1 - 2.0):
        parts.append(box(SX - 3.2 - tr, SX - 3.2 + tr, y - tr, y + tr, PH - 0.3, PH + 12.0))
    parts.append(box(SX - 3.2 - tr, SX - 3.2 + tr, PY0 + 3.0, PY1 - 2.0, PH + 11.0, PH + 12.0))
    tw = fdm_pick(0.8, 1.1)
    parts.append(box(SX - 3.2 - tw - tr, SX - 3.2 + tw + tr, PY0 + 5.0, PY1 - 4.5, PH + 6.0, PH + 12.4))
    parts.append(cyl(8.0, PY1 - 4.0, PH - 0.3, 1.8, 4.6, config.seg(24)))
    parts.append(cyl(8.0, PY1 - 4.0, PH + 3.6, 2.0, 0.8, config.seg(24)))
    bucket = cyl(-8.0, PY1 + 1.0, PH - 0.3, 2.0, 4.0, config.seg(24))
    bucket = D(bucket, [cyl(-8.0, PY1 + 1.0, PH + 2.6, 1.3, 3, config.seg(24))])
    hoops = [cyl(-8.0, PY1 + 1.0, z, 2.2, fdm_pick(0.5, 0.8), config.seg(24)) for z in (PH + 0.4, PH + 2.6)]
    parts += [bucket] + hoops
    return U(parts)


def bath(seed=327):
    rng = np.random.default_rng(seed)
    keep = [(x, y, 3.0) for x in (-PX, PX) for y in (PY0, PY1)] + [(0, 0, 16.0)]
    plate = _moss_plate(H, H, rng, keep)
    parts = [plate, cliff(rng), waterfall(rng), pool(rng), pavilion(rng), vines_and_ferns(rng)]
    return U(parts) ^ box(-H, H, -H, H, -1, 100)          # roots trimmed at the plate edge


# ------------------------------------------------------------------ roof
def roof(rng):
    x0, x1 = -PX - 3.2, PX + 3.2
    y0, y1 = PY0 - 3.2, PY1 + 3.2
    d = (y1 - y0) / 2
    yc = (y0 + y1) / 2
    zb = ZE + 0.2
    outer = Manifold.batch_hull([box(x0, x1, y0, y1, zb, zb + 0.01), box(x0 + d, x1 - d, yc - 0.01, yc + 0.01, zb + d, zb + d + 0.01)])
    th = 2.4
    inner = outer.translate((0, 0, -th))
    shell = (outer - inner) ^ box(x0 - 1, x1 + 1, y0 - 1, y1 + 1, zb, zb + d + 1)
    fh, fi = fdm_pick(1.2, 2.0), fdm_pick(2.0, 2.8)  # FDM: a deeper fascia backs the eave-row shingle tips (#612)
    fas = box(x0, x1, y0, y1, zb, zb + fh) - box(x0 + fi, x1 - fi, y0 + fi, y1 - fi, zb - 1, zb + 3)
    parts = [shell, fas]
    # leaf shingles in rows, bottom row first, on all four slopes
    L, Wd = 3.6, 2.6
    t = fdm_pick(0.7, 1.7)                                  # FDM: thick blunt-tipped shingles (#612: 1.0 mm rims were unprintable)
    s2 = 1.0 / math.sqrt(2)
    rows = np.arange(0.4, d - 0.8, 2.2)
    for face in range(4):
        for k, h in enumerate(rows):                          # h: height above the eave of the row's base line
            z = zb + h + 2.0
            if face in (0, 1):                                # front (-y) and back (+y) slopes
                sy = -1 if face == 0 else 1
                y = yc + sy * (d - (h + 2.0))
                half = (x1 - x0) / 2 - (h + 2.0)
                xs = np.arange(-half + 1.2 + (k % 2) * Wd / 2, half - 0.8, Wd)
                for x in xs:
                    p = (x, y, z + 0.15)
                    dvec = (0.0, sy * s2, -s2)
                    n = (0.0, sy * s2, s2)
                    parts.append(_leaf_shingle(p, dvec, n, L, Wd, t))
            else:                                             # hip ends (-x, +x)
                sx = -1 if face == 2 else 1
                x = sx * ((x1 - x0) / 2 - (h + 2.0))
                half = d - (h + 2.0)
                ys = np.arange(-half + 1.2 + (k % 2) * Wd / 2, half - 0.8, Wd)
                for y in ys:
                    p = (x, yc + y, z + 0.15)
                    parts.append(_leaf_shingle(p, (sx * s2, 0.0, -s2), (sx * s2, 0.0, s2), L, Wd, t))
    roof_ = U(parts) ^ box(-H, H, -H, H, zb, 80)
    # ridge roll with a leaf cluster at each end
    zr = zb + d + 0.6
    ridge = rod((x0 + d, yc, zr), (x1 - d, yc, zr), 1.3, config.seg(16))
    knobs = [Manifold.sphere(2.0, config.seg(20)).scale((1.0, 1.0, 0.8)).translate((x, yc, zr + 0.4)) for x in (x0 + d, x1 - d)]
    # sockets for the post pins
    socks, holes = [], []
    for x in (-PX, PX):
        for y in (PY0, PY1):
            socks.append(cyl(x, y, zb - 0.01, fdm_pick(2.6, 3.2), 3.4, config.seg(24)))
            holes.append(cyl(x, y, zb - 0.5, 0.9 + CLEAR, 1.8 + 0.1 + 0.5, config.seg(16)))
    m = D(U([roof_, ridge] + knobs + socks), holes)
    return m


def waterfall_bath(seed=327):
    rng = np.random.default_rng(seed)
    return {"bath": bath(seed), "roof": roof(rng)}


waterfall_bath.open_view = (("roof",),)
waterfall_bath.open_el = 60.0

FOREST_WATERFALL = {
    "forest_waterfall_bath": ("Waterfall Bathhouse", (2, 2), waterfall_bath),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_waterfall.py",
#  "items": [
#   {"id": "village:forest_waterfall_bath", "name": "Waterfall Bathhouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/forest_waterfall_bath.jpg", "function": "waterfall_bath",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}}
#  ]}
# ///

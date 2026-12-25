"""Mountain Stone Town (#167): Ore Smelter (`mtn_smelter`, #171).

A stone smelting furnace with a bellows house, 2x2 squares. Two prints:

    works  - gravel yard plate carrying everything fixed: the tapering dry-stone furnace stack
             (east), the dry-stone bellows house (west) with a pair of treadle bellows feeding a
             clay tuyere through the shared gap into the stack, the tap arch with a stone spout
             and runner to an ingot-mould bed in front, and a slag heap in the back corner
    roof   - the bellows house's removable 45-degree slate roof with dry-stone gables and ridge
             stones, dropping in on a locating lip

Frame: front = -Y, x along the front, z up. Everything stays inside the 50.8 mm footprint.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.mountain import _stone, drystone_texture, drystone_walls, ridge_stones, rune_band
from village.vkit import CLEAR, FLOOR, G, T, D, U, box, door_leaf, cyl, cyl_x, cyl_y, floor_flags, gable_roof, on_face, prism, rod

HALF = G - 0.6                      # usable half-extent of the 2x2 footprint
PLATE = 1.4                         # gravel yard plate thickness

# bellows house (centre HX, HY; outer size HW x HD; wall height HH)
HW, HD, HH = 23.6, 28.4, 36.0
HX, HY = -HALF + 1.6 + HW / 2, -6.0 + HD / 2       # west edge clears the roof's gable overhang
HX1 = HX + HW / 2                                   # east wall outer face

# furnace stack: square, tapering, centre (FX, FY); half-size S0 at the foot, S1 at the top
FX0 = HX1 + 2.2                     # west face of the stack at its foot
S0, S1, FZ = 10.8, 6.6, 70.0
FX, FY = FX0 + S0, 4.6
TUY_Y, TUY_Z = 13.0, FLOOR + 4.0    # tuyere (blast pipe) line


def s_at(z):
    return S0 + (S1 - S0) * z / FZ


# ------------------------------------------------------------------ yard
def gravel_plate(rng, holes=()):
    """Yard plate over the whole footprint with a bevelled edge and scattered gravel and small
    stones on top (skipped over the boxes in holes, which are built on)."""
    base = Manifold.batch_hull([box(-HALF, HALF, -HALF, HALF, 0, PLATE - 0.5),
                                box(-HALF + 0.5, HALF - 0.5, -HALF + 0.5, HALF - 0.5, PLATE - 0.01, PLATE)])
    stones = []
    n = 90 if config.QUALITY == "print" else 40
    tries = 0
    while len(stones) < n and tries < 2000:
        tries += 1
        x, y = rng.uniform(-HALF + 2, HALF - 2), rng.uniform(-HALF + 2, HALF - 2)
        if any(a - 1.5 < x < b + 1.5 and c - 1.5 < y < e + 1.5 for a, b, c, e in holes):
            continue
        r = rng.uniform(fdm_pick(0.6, 0.9), fdm_pick(1.4, 1.7))
        h = rng.uniform(0.45, 0.8) * r
        st = Manifold.sphere(1.0, 12).scale((r * rng.uniform(0.8, 1.3), r, h)).rotate((0, 0, rng.uniform(0, 180)))
        stones.append(st.translate((x, y, PLATE - 0.15)))
    return U([base] + stones)


# ------------------------------------------------------------------ furnace stack
def furnace_stack(rng):
    """Tapering square stack of dry-laid courses: each course steps in a little (corbelled
    inwards, so it prints without supports), its stones proud of a plain core with staggered
    vertical joints and large corner blocks. Three iron binding bands, a corbelled cap course
    round an open throat, an arched tap hole on the front (with a spout) and the tuyere
    pipe collar on the west face."""
    parts = []
    z = 0.0
    k = 0
    while z < FZ - 0.5:
        ch = min(rng.uniform(3.4, 4.6), FZ - z)
        if FZ - z - ch < 2.0:
            ch = FZ - z
        s = s_at(z + ch)                      # course size at its top: inner core
        core = box(FX - s, FX + s, FY - s, FY + s, z, z + ch)
        parts.append(core)
        gap = 0.45
        p = 0.55
        for side in range(4):
            L = 2 * s
            x = -s - rng.uniform(0, 3.0) + (k % 2) * 2.0
            while x < s:
                ln = rng.uniform(3.2, 6.8)
                xa, xb = max(x, -s - p), min(x + ln, s + p)
                if xb - xa > 1.6:
                    pp = p + rng.uniform(-0.2, 0.15)
                    st = _stone(xa + gap / 2, xb - gap / 2, z + gap / 2 + rng.uniform(0, 0.25),
                                z + ch - gap / 2 - rng.uniform(0, 0.2), pp, y_back=1.0)
                    # face-local (x along face, y into face) -> world, face 'side' of the stack
                    st = st.translate((0, -s, 0)).rotate((0, 0, 90 * side)).translate((FX, FY, 0))
                    parts.append(st)
                x += ln
        z += ch
        k += 1
    stack = U(parts)

    # binding bands: flat iron straps round the stack
    bands = []
    bt = fdm_min(1.0, 1.2)
    for zb in (16.0, 38.0, 58.0):
        s = s_at(zb) + 0.95
        ring = box(FX - s, FX + s, FY - s, FY + s, zb, zb + bt) - box(FX - s + 1.6, FX + s - 1.6, FY - s + 1.6,
                                                                       FY + s - 1.6, zb - 1, zb + 2)
        bands.append(ring)
        if not config.FDM:  # rivet heads at the corners
            for sx in (-1, 1):
                for sy in (-1, 1):
                    bands.append(Manifold.sphere(0.5, 12).translate((FX + sx * (s - 0.9), FY + sy * (s + 0.05), zb + bt / 2)))
                    bands.append(Manifold.sphere(0.5, 12).translate((FX + sx * (s + 0.05), FY + sy * (s - 0.9), zb + bt / 2)))
    # cap: corbelled course on a 45-degree underside, and the open throat
    o = 1.4
    cap = Manifold.batch_hull([box(FX - S1, FX + S1, FY - S1, FY + S1, FZ - o, FZ - o + 0.01),
                               box(FX - S1 - o, FX + S1 + o, FY - S1 - o, FY + S1 + o, FZ, FZ + 2.2)])
    throat = box(FX - S1 + 2.4, FX + S1 - 2.4, FY - S1 + 2.4, FY + S1 - 2.4, FZ - 9.0, FZ + 3)
    stack = U([stack, cap] + bands)
    # rune band carved on the cap course front
    if not config.FDM:
        rb = rune_band(-S1 - o + 0.4, S1 + o - 0.4, FZ + 0.1, FZ + 2.1, 0.0, pitch=2.6)
        stack = stack - rb.translate((FX, FY - S1 - o, 0))
    # glowing charge in the throat: a few lumps sitting on the throat floor
    charge = [Manifold.sphere(1.0, 16).scale((1.4, 1.2, 0.9)).translate((FX + dx, FY + dy, FZ - 9.0 + 0.4))
              for dx, dy in ((-1.0, -0.6), (0.9, 0.4), (-0.2, 1.1))]

    # tap arch on the front face, low down, with a brick-red clay bung half drawn
    tw, th = 6.0, 8.0
    yf = FY - S0 - 1.0
    tap = box(FX - tw / 2, FX + tw / 2, yf - 1, FY - S0 + 4.5, PLATE, PLATE + th - tw / 2) + \
        cyl_y(FX, PLATE + th - tw / 2, tw / 2, yf - 1, FY - S0 + 4.5, config.seg(48))
    # dressed voussoir ring round the tap arch
    zc = PLATE + th - tw / 2
    ring = (cyl_y(FX, zc, tw / 2 + 2.0, yf - 0.6, FY - S0 + 1.0, config.seg(48)) -
            cyl_y(FX, zc, tw / 2, yf - 2, FY - S0 + 2, config.seg(48)) - box(FX - 10, FX + 10, yf - 2, FY, -5, zc))
    vjoints = [] if config.FDM else [box(-0.2, 0.2, yf - 1, FY, tw / 2 - 0.2, tw / 2 + 2.4).rotate((0, a, 0)).translate((FX, 0, zc))
                                     for a in (-60, -30, 0, 30, 60)]
    ring = D(ring, vjoints)
    jambs = [box(FX + sx * tw / 2 + (0 if sx > 0 else -2.0), FX + sx * tw / 2 + (2.0 if sx > 0 else 0), yf - 0.6,
                 FY - S0 + 1.0, PLATE, zc) for sx in (-1, 1)]
    # no eye; it leaves a 0.15 mm skin to the stack's back face, and the pipe collar covers it anyway (#506, #511)
    stack = D(U([stack, ring] + jambs), [throat, tap])
    stack = U([stack] + charge)
    return stack, yf, zc


def spout_and_moulds(yf, rng):
    """Stone spout from the tap arch, a runner channel down to a mould bed with six ingot
    moulds (three cast ingots still in them), and a short stack of finished ingots."""
    out = []
    # spout slab leaving the tap, its runner groove continuing down the bed
    sy0, sy1 = yf - 5.0, FY - S0 + 2.0
    spout = box(FX - 2.6, FX + 2.6, sy0, sy1, PLATE - 0.2, PLATE + 1.6)
    out_cut = [box(FX - 1.0, FX + 1.0, sy0 - 1, sy1 + 1, PLATE + 0.8, PLATE + 3)]
    # mould bed
    bx0, bx1 = FX - 9.5, FX + 9.5
    by0, by1 = -HALF + 0.4, sy0 + 0.2
    bh = PLATE + 2.6
    bed = Manifold.batch_hull([box(bx0, bx1, by0, by1, PLATE - 0.2, bh - 0.5), box(bx0 + 0.5, bx1 - 0.5, by0 + 0.5, by1 - 0.5, bh - 0.01, bh)])
    cuts = []
    # runner: along the bed's centre, then side channels to each mould
    cuts.append(box(FX - 0.9, FX + 0.9, by0 + 2.0, by1 + 1, bh - 0.9, bh + 1))
    mw, ml = 3.0, 7.0
    centres = [(FX + sx * 5.2, y) for sx in (-1, 1) for y in (by1 - 5.0, by1 - 9.4, by1 - 13.8)]
    centres = [(x, y) for x, y in centres if y - mw / 2 > by0 + 0.9]
    ingots = []
    for i, (x, y) in enumerate(centres):
        xa, xb = (x - ml / 2, x + ml / 2)
        cuts.append(box(xa, xb, y - mw / 2, y + mw / 2, bh - 1.4, bh + 1))
        cuts.append(box(min(FX, x), max(FX, x), y - 0.5, y + 0.5, bh - 0.7, bh + 1))   # feeder
        if i % 2 == 0:  # a cast ingot sitting in this mould, domed top
            ingots.append(Manifold.batch_hull([box(xa + 0.4, xb - 0.4, y - mw / 2 + 0.4, y + mw / 2 - 0.4, bh - 1.4, bh - 0.8),
                                               box(xa + 0.9, xb - 0.9, y - mw / 2 + 0.8, y + mw / 2 - 0.8, bh - 0.3, bh - 0.29)]))
    bed = D(bed, cuts)
    out += [D(spout, out_cut), bed] + ingots
    # finished ingots stacked crosswise beside the bed (east), two layers
    ix, iy = bx0 - 4.4, by0 + 4.6
    for layer in range(3):
        for k in range(2 - (layer == 2)):
            if layer % 2 == 0:
                g = Manifold.batch_hull([box(-3.4, 3.4, -1.3, 1.3, 0, 0.1), box(-2.9, 2.9, -0.9, 0.9, 1.3, 1.4)])
                g = g.translate((ix, iy - 1.5 + 3.0 * k + (layer == 2) * 1.5, PLATE - 0.1 + layer * 1.35))
            else:
                g = Manifold.batch_hull([box(-1.3, 1.3, -3.4, 3.4, 0, 0.1), box(-0.9, 0.9, -2.9, 2.9, 1.3, 1.4)])
                g = g.translate((ix - 1.5 + 3.0 * k, iy, PLATE - 0.1 + layer * 1.35))
            out.append(g)
    return U(out), (bx0, bx1, by0, by1)


def slag_heap(rng):
    """Heap of glassy slag lumps and broken cakes in the back-east corner, tipped against the
    stack's back face."""
    lumps = []
    cx, cy = FX + 3.0, HALF - 4.2
    for i in range(34):
        a = rng.uniform(0, 2 * math.pi)
        rr = rng.uniform(0, 1) ** 0.6 * 5.5
        x, y = cx + rr * math.cos(a) * 1.25, cy + rr * math.sin(a) * 0.7
        hz = max(0.0, 6.5 * (1 - rr / 6.2)) + PLATE
        r = rng.uniform(1.2, 2.4)
        st = Manifold.sphere(1.0, 14).scale((r * rng.uniform(0.9, 1.4), r * rng.uniform(0.8, 1.2), r * rng.uniform(0.6, 0.9)))
        st = st.rotate((rng.uniform(-30, 30), rng.uniform(-30, 30), rng.uniform(0, 180)))
        lumps.append(st.translate((x, y, hz - r * 0.5)))
    # broken furnace bottoms (slag cakes): flat discs leaning on the heap
    for x, y, tilt in ((cx - 6.2, cy + 1.0, 25), (cx + 5.6, cy - 1.0, -30)):
        disc = cyl(0, 0, -0.8, 2.8, 1.6, config.seg(32), r2=2.4).rotate((tilt, 0, 0)).rotate((0, 0, 90 if x > cx else -90))
        lumps.append(disc.translate((x, y, PLATE + 1.6)))
    heap = U(lumps) ^ box(-HALF + 0.2, HALF - 0.2, -HALF + 0.2, HALF - 0.2, PLATE - 0.3, 50)
    return heap


# ------------------------------------------------------------------ bellows house interior
def foot_bellows(x0, x1, yc, z0, rng):
    """One foot bellows along X, nozzle at x1: a fixed bottom board, a top board hinged at the
    nozzle end and raised at the back, the leather between them gathered in pleats, a foot cleat
    on the top board and a tapered iron nozzle."""
    wb = 5.2
    hb = fdm_min(0.9, 1.2)
    bot = box(x0, x1, yc - wb / 2, yc + wb / 2, z0, z0 + hb)
    lift = 4.6                                       # back end of the top board above the bottom one
    top = prism([(x0, z0 + hb + lift), (x1, z0 + hb + 0.4), (x1, z0 + 2 * hb + 0.4), (x0, z0 + 2 * hb + lift)],
                yc - wb / 2, yc + wb / 2, A=np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float))
    # leather: a wedge slightly inset from the boards, with horizontal pleat grooves
    leather = prism([(x0 + 0.8, z0 + hb - 0.05), (x1 - 0.3, z0 + hb - 0.05), (x1 - 0.3, z0 + hb + 0.45),
                     (x0 + 0.8, z0 + hb + lift + 0.05)], yc - wb / 2 + 0.6, yc + wb / 2 - 0.6,
                    A=np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float))
    if not config.FDM:
        pleats = []
        for f in (0.33, 0.66):
            zc = z0 + hb + f * lift
            pleats.append(box(x0 + 0.6, x1 - 4.0, yc - wb / 2, yc + wb / 2, zc - 0.17, zc + 0.17) -
                          box(x0 + 0.6 + 0.5, x1 - 4.0 + 1, yc - wb / 2 + 0.95, yc + wb / 2 - 0.95, zc - 1, zc + 1))
        leather = D(leather, pleats)
    cleat = box(x0 + 1.0, x0 + 2.4, yc - wb / 2 + 0.6, yc + wb / 2 - 0.6, z0 + 2 * hb + lift - 1.0, z0 + 2 * hb + lift + 0.9)
    # r 0.85: the two nozzles sit 1.6 mm apart, so at r 0.8 they touched along a line (#511)
    nozzle = rod((x1 - 0.5, yc, z0 + hb + 0.6), (x1 + 2.4, yc, z0 + hb + 0.6), fdm_min(0.85, 1.0), 16)
    return U([bot, top, leather, cleat, nozzle])


def bellows_interior(rng):
    z = FLOOR
    out = []
    xi1 = HX1 - T                                     # inner face of the east wall
    yi1 = HY + HD / 2 - T                             # inner face of the back wall
    # clay tuyere block against the east wall, taking both nozzles; the pipe runs on through the wall
    blk = box(xi1 - 2.6, xi1 + 0.1, TUY_Y - 1.0, yi1 + 0.1, z - 0.3, z + 6.2)
    out.append(blk)
    # pair of foot bellows on a low plank stand
    stand = box(xi1 - 17.6, xi1 - 2.4, TUY_Y - 0.6, yi1 - 0.3, z - 0.3, z + 1.4)
    out.append(stand)
    for yc in (TUY_Y + 2.4, yi1 - 3.0):
        out.append(foot_bellows(xi1 - 17.0, xi1 - 5.0, yc, z + 1.4, rng))
    # handrail for the operator: a post by the stand and a rail into the back wall
    rr = config.r_haft(0.7)
    px, py = xi1 - 19.0, TUY_Y - 1.4
    out.append(cyl(px, py, z - 0.3, fdm_min(0.9, 1.0), 22.0, 16))
    out.append(rod((px, py, z + 21.0), (px, yi1 + 0.2, z + 21.0), rr, 16))
    # charcoal basket by the door and a heap of ore lumps in the front corner
    bx, by = HX - HW / 2 + T + 3.4, yi1 - 3.4
    bsk = cyl(bx, by, z - 0.3, 2.6, 5.8, config.seg(40), r2=3.0)
    bsk = D(bsk, [cyl(bx, by, z + 4.2, fdm_pick(2.3, 1.9), 3, config.seg(40))])  # FDM: rim 1.0 mm, not 0.6 (#506)
    weave = [] if config.FDM else [cyl(bx, by, zz, 3.2, 0.35, config.seg(40)) - cyl(bx, by, zz - 1, 2.55, 3, config.seg(40))
                                   for zz in (z + 1.2, z + 2.6)]
    bsk = D(bsk, weave)
    coal = [Manifold.sphere(0.75, 10).translate((bx + 1.2 * math.cos(a), by + 1.2 * math.sin(a), z + 4.4)) for a in np.linspace(0, 6, 5)]
    coal.append(Manifold.sphere(0.9, 10).translate((bx, by, z + 4.6)))
    out += [bsk] + coal
    ox, oy = xi1 - 3.2, HY - HD / 2 + T + 3.6
    for i in range(10):
        a, rr2 = rng.uniform(0, 2 * math.pi), rng.uniform(0, 2.4)
        r = rng.uniform(0.9, 1.5)
        out.append(Manifold.sphere(r, 12).scale((1.1, 1.0, 0.8)).translate((ox + rr2 * math.cos(a), oy + rr2 * math.sin(a),
                                                                              z + max(0.2, 2.6 - rr2))))
    # a shovel leaning in the corner
    out.append(rod((ox + 3.0 - 0.6, oy - 2.2, z + 0.2), (ox + 3.0 - 0.6, oy + 1.6, z + 16.0), config.r_haft(0.5), 12))
    out.append(box(ox + 2.4 - 1.4, ox + 2.4 + 1.4, oy - fdm_pick(2.9, 3.3), oy - 2.2, z - 0.3, z + 3.2))  # FDM blade 1.1 mm
    return U(out)


# ------------------------------------------------------------------ builder
def smelter(seed=171):
    """Ore Smelter (#171), 2x2. See the module docstring."""
    rng = np.random.default_rng(seed)
    qseed = seed + 11
    # ---- bellows house shell (built at the origin, then moved)
    door = {"kind": "door", "u": -2.0, "z0": FLOOR, "w": 11.0, "h": 30.5, "leaf": None}
    faces = {"front": [door], "left": [{"kind": "window", "u": -3.0, "z0": 15.0, "w": 6.0, "h": 8.0}],
             "back": [{"kind": "window", "u": -4.0, "z0": 17.0, "w": 5.5, "h": 7.0}]}
    house = drystone_walls(HW, HD, HH, faces, rng, qseed=qseed)
    house = house - floor_flags(HW, HD, FLOOR, rng, size=4.6)
    u, dw, ztop = door["u"], door["w"], door["z0"] + door["h"]
    lint = _stone(u - dw / 2 - 3.2, u + dw / 2 + 3.2, ztop, ztop + 3.4, 1.2)
    if not config.FDM:
        lint = D(lint, [rune_band(u - dw / 2 - 2.6, u + dw / 2 + 2.6, ztop + 0.2, ztop + 3.2, -1.2, pitch=2.8)])
    step = _stone(u - dw / 2 - 2.0, u + dw / 2 + 2.0, 0.0, FLOOR, 2.6, y_back=T)
    house = house + on_face(U([lint, step]), "front", HW, HD)
    house = house.translate((HX, HY, 0))
    # door leaf swung open into the room against the west jamb
    yin = HY - HD / 2 + T
    leaf = door_leaf(-(dw - 1.2), 0.0, FLOOR - 0.2, FLOOR + 30.0).rotate((0, 0, -90)).translate((HX + u - dw / 2 + 1.1, yin, 0))
    house = house + leaf
    house = D(house, [cyl_x(TUY_Y, TUY_Z, 1.5, HX1 - T - 1.0, HX1 + 1.0, config.seg(32))])  # pipe hole

    stack, yf, zc = furnace_stack(np.random.default_rng(seed + 3))
    moulds, bed = spout_and_moulds(yf, np.random.default_rng(seed + 4))
    heap = slag_heap(np.random.default_rng(seed + 5))
    # clay tuyere pipe across the gap, with a collar where it meets the stack
    pipe = cyl_x(TUY_Y, TUY_Z, 1.5, HX1 - T - 0.6, FX0 + 2.0, config.seg(32))
    collar = cyl_x(TUY_Y, TUY_Z, 2.3, FX0 - 1.4, FX0 - 0.2, config.seg(32))
    pipe_hole = cyl_x(TUY_Y, TUY_Z, fdm_pick(0.6, 0.7), HX1 - T - 3.5, FX0 + 3.0, 16)
    # yard: gravel plate, a heap of ore by the bellows house's front-west corner, a rake
    yard_holes = [(HX - HW / 2, HX1, HY - HD / 2 - 3.5, HY + HD / 2), (FX - S0 - 1, FX + S0 + 1, FY - S0 - 6, FY + S0 + 1),
                  (bed[0], bed[1] + 6.0, bed[2], bed[3])]
    plate = gravel_plate(np.random.default_rng(seed + 6), yard_holes)
    ore = []
    orng = np.random.default_rng(seed + 7)
    ox, oy = HX - HW / 2 + 4.0, -HALF + 5.0
    for i in range(16):
        a, rr = orng.uniform(0, 2 * math.pi), orng.uniform(0, 3.6) ** 1.0
        r = orng.uniform(1.0, 1.7)
        ore.append(Manifold.sphere(r, 12).scale((1.15, 1.0, 0.75)).rotate((0, 0, orng.uniform(0, 180)))
                   .translate((ox + rr * math.cos(a) * 1.3, oy + rr * math.sin(a), PLATE + max(0.0, 3.4 - rr))))
    # a long-handled rake leaning on the stack's front
    rake = [rod((FX - S0 - 3.5, yf - 3.0, PLATE + 0.3), (FX - S0 + 0.4, yf + 0.3, PLATE + 26.0), config.r_haft(0.5), 12),
            box(FX - S0 - 6.2, FX - S0 - 1.0, yf - 3.8, yf - 2.6, PLATE - 0.2, PLATE + 1.2)]
    ore = [U(ore) ^ box(-HALF + 0.3, HALF, -HALF + 0.3, HALF, 0, 20)]
    works = U([plate, house, stack, moulds, heap, pipe, collar, bellows_interior(np.random.default_rng(seed + 8))]
              + ore + rake)
    works = D(works, [pipe_hole])

    # ---- removable slate roof: dry-stone gables and ridge stones
    roof, info = gable_roof(HW, HD, HH, np.random.default_rng(seed + 1), pitch=45, kind="slate", gable="none",
                            oe=2.0, og=1.4)
    r_und, r_top = info["ridge_under"], info["ridge_top"]
    tri = [(-HD / 2, HH), (HD / 2, HH), (0, r_und + 0.2)]
    gst = []
    for s in (-1, 1):
        xo = s * HW / 2
        st = drystone_texture(HD, HH, r_und, np.random.default_rng(seed + 20 + s), quoins=False, proud=(0.3, 0.7))
        st = st.rotate((0, 0, -90 if s < 0 else 90)).translate((xo, 0, 0))
        gst.append(st ^ prism(tri, xo - 1.2, xo + 1.2))
    ridge = ridge_stones(-HW / 2 - 1.4, HW / 2 + 1.4, r_top + 0.4)
    # smoke louvre on the ridge: a small stone vent hood
    vx = -4.0
    vent = box(vx - 2.6, vx + 2.6, -2.2, 2.2, r_top - 1.0, r_top + 4.6)
    vcap = Manifold.batch_hull([box(vx - 2.6, vx + 2.6, -2.2, 2.2, r_top + 4.0, r_top + 4.01),
                                box(vx - 3.4, vx + 3.4, -3.0, 3.0, r_top + 4.8, r_top + 6.0)])
    vents = [box(vx - 1.6, vx + 1.6, -3, 3, r_top + 1.6, r_top + 3.4)]
    vent = D(U([vent, vcap]), vents + [box(vx - 1.0, vx + 1.0, -1.2, 1.2, r_top - 2, r_top + 3.4)])
    roof = U([roof, ridge, D(vent, [])] + gst).translate((HX, HY, 0))
    return {"works": works, "roof": roof}


smelter.open_view = (("roof",),)

SMELTER = {
    "mtn_smelter": ("Ore Smelter", (2, 2), smelter),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_smelter.py",
#  "items": [
#   {"id": "village:mtn_smelter", "name": "Ore Smelter", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_smelter.jpg", "function": "smelter",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///

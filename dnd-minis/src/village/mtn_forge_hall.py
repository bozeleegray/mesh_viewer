"""Mountain Stone Town (#167): Forge Hall (`mtn_forge_hall`, #172).

A large stone smithy with twin hearths, 3x2 squares. Two prints:

    hall  - thick dry-stone walls with big corner quoins on a flagstone floor; a large arched
            double door with a dressed voussoir ring and a carved chevron lintel in the front,
            two small windows each side of it and two high in the back wall. Inside, a forge
            hearth at each end: a waist-high stone hearth table with a firepot of coals, set
            against a chimney breast with an arched fire recess and a corbelled smoke hood, and
            a foot bellows feeding the firepot. Each hearth has its own anvil on a stone block and
            a stone quench trough. A tool rack with hanging tongs and hammers on the back wall,
            a coal bin and a stack of bar iron complete the room; the middle of the floor is left
            clear for figures.
    roof  - removable 45-degree slate roof with dry-stone gables, dressed ridge stones and the two
            stone chimney stacks that continue the breasts, dropping in on a locating lip

Frame: front = -Y, x along the front, z up. The west half is built and mirrored to the east.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.buildings import anvil
from village.mountain import _stone, drystone_texture, drystone_walls, ridge_stones, rune_band, stone_chimney
from village.mtn_smelter import foot_bellows
from village.vkit import CLEAR, FLOOR, G, T, D, U, box, cyl, cyl_x, cyl_y, floor_flags, gable_roof, on_face, prism, rod

W_, D_ = 3 * G - 6.2, 2 * G - 10.0      # 70.0 x 40.8 outer walls
HW = 42.0                               # wall height: the arched door is 36 mm tall
XI = -W_ / 2 + T                        # inner face of the west wall
YI0, YI1 = -D_ / 2 + T, D_ / 2 - T      # inner faces of the front and back walls
ZTB = HW - 3.0 - 0.5                    # breast top, clear of the roof's locating lip

# west hearth
BX1 = XI + 8.0                          # chimney breast face
BY = 6.4                                # breast half-width
TX1 = XI + 16.0                         # hearth table east face
TY = 7.2                                # hearth table half-width
ZT = FLOOR + 9.0                        # hearth table top
FPX = XI + 11.6                         # firepot centre


# ------------------------------------------------------------------ one hearth (west)
def hearth(rng):
    """Forge hearth against the west wall: a dry-stone hearth table with a dressed cap slab and a
    firepot of coals; behind it a chimney breast with an arched fire recess over the table, a
    corbelled smoke hood above the recess, and a foot bellows whose nozzle enters the table's
    back face at the firepot."""
    out = []
    # hearth table: plain core, dry-stone faces, cap slab with a 45-degree chamfered underside
    core = box(XI - 0.1, TX1, -TY, TY, FLOOR - 0.3, ZT - 1.2)
    kw = dict(quoins=True, q_long=3.6, q_short=2.4, proud=(0.2, 0.5), length=(2.4, 4.6), course=(2.0, 3.0), gap=0.45)
    tex = [drystone_texture(2 * TY, FLOOR, ZT - 1.6, rng, qseed=31, **kw).rotate((0, 0, 90)).translate((TX1, 0, 0)),
           drystone_texture(TX1 - XI, FLOOR, ZT - 1.6, rng, qseed=31, parity=1, **kw).translate(((XI + TX1) / 2, -TY, 0)),
           drystone_texture(TX1 - XI, FLOOR, ZT - 1.6, rng, qseed=31, parity=1, **kw).rotate((0, 0, 180)).translate(((XI + TX1) / 2, TY, 0))]
    tex = [t ^ box(XI, TX1 + 2, -TY - 2, TY + 2, 0, ZT) for t in tex]
    o = 0.8
    cap = Manifold.batch_hull([box(XI - 0.1, TX1, -TY, TY, ZT - 1.2 - o, ZT - 1.2 - o + 0.01),
                               box(XI - 0.1, TX1 + o, -TY - o, TY + o, ZT - 1.2, ZT)])
    pot = cyl(FPX, 0, ZT - 1.6, 3.2, 3, config.seg(48), r2=3.8)
    table = D(U([core, cap] + tex), [pot])
    if not config.FDM:  # joints between the cap slabs
        table = D(table, [box(XI + 6.0 - 0.17, XI + 6.0 + 0.17, -TY - 2, TY + 2, ZT - 1.0, ZT + 1)])
    out.append(table)
    crng = np.random.default_rng(int(rng.integers(1 << 30)))
    # a low mound of fuel filling the firepot, with coals half bedded on its surface
    mound = Manifold.sphere(1.0, 32).scale((3.4, 3.4, 1.5)).translate((FPX, 0, ZT - 1.6))
    out.append(mound ^ box(FPX - 4, FPX + 4, -4, 4, ZT - 1.7, ZT + 2))
    for i in range(16):
        a, rr = crng.uniform(0, 2 * math.pi), crng.uniform(0, 2.6)
        r = crng.uniform(0.6, 0.95)
        zs = ZT - 1.6 + 1.5 * math.sqrt(max(0.0, 1 - (rr / 3.4) ** 2))
        out.append(Manifold.sphere(r, 12).translate((FPX + rr * math.cos(a), rr * math.sin(a), zs)))

    # chimney breast with an arched recess over the table, the throat rising behind it
    breast = box(XI - 0.1, BX1, -BY, BY, ZT - 0.3, ZTB)
    rw, rh = 7.6, 11.0
    zr = ZT + rh - rw / 2                   # arch springing
    recess = box(BX1 - 5.0, BX1 + 1, -rw / 2, rw / 2, ZT - 0.2, zr) + \
        cyl_x(0, zr, rw / 2, BX1 - 5.0, BX1 + 1, config.seg(48))
    throat = box(BX1 - 4.6, BX1 - 1.6, -1.8, 1.8, ZT + 2.0, ZTB + 1)
    breast = D(breast, [recess, throat])
    btex = drystone_texture(2 * BY, ZT, ZTB, rng, quoins=True, q_long=3.6, q_short=2.4, qseed=33,
                            proud=(0.2, 0.5), length=(2.4, 4.6), course=(2.0, 3.2), gap=0.45)
    btex = btex.rotate((0, 0, 90)).translate((BX1, 0, 0))
    zh = ZT + rh + 2.6                      # smoke hood springs above the voussoir ring
    btex = D(btex, [box(BX1 - 1, BX1 + 2, -rw / 2 - 1.8, rw / 2 + 1.8, ZT - 1, zr + rw / 2 + 2.0),
                    box(BX1 - 1, BX1 + 6, -BY - 1, BY + 1, zh - 0.2, zh + 6.4)])
    ring = (cyl_x(0, zr, rw / 2 + 1.8, BX1 - 0.1, BX1 + 0.7, config.seg(48)) -
            cyl_x(0, zr, rw / 2, BX1 - 1, BX1 + 2, config.seg(48)) - box(BX1 - 1, BX1 + 2, -10, 10, 0, zr))
    if not config.FDM:
        ring = D(ring, [box(-0.2, 0.2, -0.2, 0.2, 0, rw / 2 + 2.4).rotate((a, 0, 0)).translate((BX1 + 0.5, 0, zr))
                        for a in (-60, -30, 0, 30, 60)])
    jambs = [box(BX1 - 0.1, BX1 + 0.7, min(s * rw / 2, s * (rw / 2 + 1.8)), max(s * rw / 2, s * (rw / 2 + 1.8)),
                 ZT - 0.2, zr) for s in (-1, 1)]
    # corbelled hood: a 45-degree underside rising off the breast face, a carved band on its face
    hp = 3.6
    hood = Manifold.batch_hull([box(BX1 - 0.1, BX1, -BY, BY, zh, zh + 6.0),
                                box(BX1 - 0.1, BX1 + hp, -BY - 0.6, BY + 0.6, zh + hp, zh + 6.0)])
    if not config.FDM:
        rb = rune_band(-BY + 0.2, BY + 0.2, zh + hp + 0.1, zh + 5.9, 0.0, pitch=2.6)
        hood = hood - rb.rotate((0, 0, 90)).translate((BX1 + hp, 0, 0))
    out += [breast, btex, ring, hood] + jambs
    # coals glowing in the recess, a poker leaning on the breast
    out += [Manifold.sphere(0.8, 12).translate((BX1 - 3.0 + 0.9 * k, -1.4 + 1.3 * (k % 3), ZT - 0.2)) for k in range(4)]
    out.append(rod((TX1 - 0.4, -TY - 0.6, FLOOR + 0.2), (BX1 + 0.8, -BY - 0.8, ZT + 11.0), config.r_haft(0.45), 12))

    # foot bellows between the table and the back wall, nozzle into the table's back face
    # built along +X with the nozzle tip at x = +2; turned so it points -Y, the body runs from
    # y = 0.4 to 9 and the nozzle tip reaches y = -2, then moved so the nozzle buries in the table
    bl = foot_bellows(-9.0, -0.4, 0.0, FLOOR - 0.3, rng)
    out.append(bl.rotate((0, 0, -90)).translate((FPX, TY + 0.6, 0)))
    return U(out)


def anvil_block(x, y, rng, rot=0.0):
    """Anvil on a squat dressed stone block, scaled up to suit the hall."""
    s = 1.35
    bh = 5.6
    block = Manifold.batch_hull([box(-3.6, 3.6, -2.6, 2.6, 0, bh - 0.6), box(-3.2, 3.2, -2.2, 2.2, bh, bh + 0.01)])
    if not config.FDM:
        block = D(block, [box(-4, 4, -3, 3, z - 0.17, z + 0.17) - box(-3.2, 3.2, -2.2, 2.2, -1, 9) for z in (1.8, 3.6)])
    a = anvil(0, 0, 0).scale((s, s, s)).translate((0, 0, bh - 0.05))
    return U([block, a]).rotate((0, 0, rot)).translate((x, y, FLOOR - 0.3))


def quench_trough(x0, x1, y0, y1, rng):
    """Stone quench trough: a chamfered block hollowed to a water surface 1 mm below the rim,
    ripple rings on the water and a pair of tongs resting across the rim."""
    zt = FLOOR + 7.0
    rim = fdm_min(1.2, 1.5)
    body = Manifold.batch_hull([box(x0, x1, y0, y1, FLOOR - 0.3, zt - 0.5), box(x0 + 0.4, x1 - 0.4, y0 + 0.4, y1 - 0.4, zt, zt + 0.01)])
    water = box(x0 + rim, x1 - rim, y0 + rim, y1 - rim, zt - 1.0, zt + 1)
    trough = D(body, [water])
    if not config.FDM:
        cx, cy = (x0 + x1) / 2 + 1.5, (y0 + y1) / 2
        trough = D(trough, [cyl(cx, cy, zt - 1.25, r, 0.5, config.seg(40)) - cyl(cx, cy, zt - 2, r - 0.3, 2, config.seg(40))
                            for r in (0.9, 1.7)])
        trough = D(trough, [box(x0 - 1, x1 + 1, y0 - 1, y0 + 0.17, z - 0.17, z + 0.17) for z in (FLOOR + 3.0,)])
    rr = config.r_haft(0.45)
    xm = (x0 + x1) / 2 - 2.0
    tongs = [rod((xm - 1.0, y0 - 0.6, zt + rr), (xm + 1.4, y1 + 0.6, zt + rr), rr, 12),
             rod((xm + 1.0, y0 - 0.6, zt + rr), (xm - 0.8, y1 + 0.6, zt + 2.2 * rr), rr, 12)]
    return U([trough] + tongs)


# ------------------------------------------------------------------ shared furnishings
def tool_rack(rng):
    """Plank rack on the back wall between the windows: pegs with hanging tongs and hammers."""
    y = YI1
    z0, z1 = FLOOR + 20.0, FLOOR + 24.0
    x0, x1 = -9.0, 9.0
    board = box(x0, x1, y - 1.2, y + 0.1, z0, z1)
    if not config.FDM:
        board = D(board, [box(x0 - 1, x1 + 1, y - 1.5, y - 0.9, (z0 + z1) / 2 - 0.17, (z0 + z1) / 2 + 0.17)])
    out = [board]
    rr = config.r_haft(0.45)
    for i, x in enumerate(np.linspace(x0 + 2.0, x1 - 2.0, 5)):
        out.append(rod((x, y - 1.0, z0 + 1.6), (x, y - 2.4, z0 + 2.0), fdm_min(0.5, 0.6), 12))   # peg
        if i % 2 == 0:  # hammer hanging head down
            out.append(box(x - 0.6, x + 0.6, y - 2.4, y - 1.1, z0 - 9.0, z0 + 2.4))
            out.append(box(x - 1.8, x + 1.8, y - 2.9, y - 1.2, z0 - 10.6, z0 - 8.4))
        else:          # tongs: two jaws hanging in a narrow V
            out.append(rod((x, y - 2.0, z0 + 2.2), (x - 0.9, y - 2.0, z0 - 10.0), rr, 12))
            out.append(rod((x, y - 2.0, z0 + 2.2), (x + 0.9, y - 2.0, z0 - 10.0), rr, 12))
    return U(out)


def coal_bin(x0, x1, y0, y1, rng):
    """Low dry-stone kerbed bin heaped with coal."""
    kerb = fdm_min(1.4, 1.6)
    zk = FLOOR + 3.4
    b = D(box(x0, x1, y0, y1, FLOOR - 0.3, zk), [box(x0 + kerb, x1 - kerb, y0 + kerb, y1 - kerb, FLOOR + 0.6, zk + 1)])
    lumps = []
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    for i in range(26):
        a, rr = rng.uniform(0, 2 * math.pi), rng.uniform(0, 1) ** 0.7
        x = cx + rr * math.cos(a) * ((x1 - x0) / 2 - kerb - 0.6)
        y = cy + rr * math.sin(a) * ((y1 - y0) / 2 - kerb - 0.6)
        r = rng.uniform(0.7, 1.1)
        lumps.append(Manifold.sphere(r, 10).translate((x, y, FLOOR + 0.6 + (1 - rr) * 3.6)))
    return U([b] + lumps)


def bar_stack(x0, x1, y, rng):
    """Bundle of square bar iron on two timber bearers against the front wall."""
    out = [box(x, x + 1.4, y, y + 6.0, FLOOR - 0.3, FLOOR + 1.0) for x in (x0 + 1.5, x1 - 2.9)]
    bs = fdm_min(1.0, 1.2)
    for row in range(2):
        for k in range(4 - row):
            yy = y + 0.6 + row * (bs / 2 + 0.05) + k * (bs + 0.1)
            out.append(box(x0 + rng.uniform(0, 0.8), x1 - rng.uniform(0, 0.8), yy, yy + bs,
                           FLOOR + 1.0 + row * (bs - 0.05), FLOOR + 1.0 + row * (bs - 0.05) + bs))
    return U(out)


# ------------------------------------------------------------------ builder
def forge_hall(seed=172):
    """Forge Hall (#172), 3x2. See the module docstring."""
    rng = np.random.default_rng(seed)
    qseed = seed + 11
    dw, dh = 18.0, 36.0
    door = {"kind": "arch_door", "u": 0.0, "z0": FLOOR, "w": dw, "h": dh, "leaf": "both"}
    faces = {"front": [{"kind": "window", "u": -25.0, "z0": 15.0, "w": 6.0, "h": 8.5}, door,
                       {"kind": "window", "u": 25.0, "z0": 15.0, "w": 6.0, "h": 8.5}],
             "back": [{"kind": "window", "u": -16.0, "z0": 22.0, "w": 6.0, "h": 8.0},
                      {"kind": "window", "u": 16.0, "z0": 22.0, "w": 6.0, "h": 8.0}]}
    body = drystone_walls(W_, D_, HW, faces, rng, qseed=qseed)
    body = body - floor_flags(W_, D_, FLOOR, rng, size=5.0)
    # keystone with a carved chevron band over the arch, threshold slab and worn step outside
    ztop = FLOOR + dh
    key = _stone(-2.6, 2.6, ztop - 1.2, ztop + 3.0, 1.3)
    lint = _stone(-dw / 2 - 2.4, dw / 2 + 2.4, ztop + 2.2, HW - 0.4, 0.9)
    if not config.FDM:
        lint = D(lint, [rune_band(-dw / 2 - 1.8, dw / 2 + 1.8, ztop + 2.4, HW - 0.6, -0.9, pitch=2.8)])
    step = _stone(-dw / 2 - 2.5, dw / 2 + 2.5, 0.0, FLOOR, 2.8, y_back=T)
    if not config.FDM:
        step = D(step, [box(-dw / 2 - 3, dw / 2 + 3, -1.6 - 0.17, -1.6 + 0.17, FLOOR - 0.3, FLOOR + 1)])
    body = body + on_face(U([lint, key, step]), "front", W_, D_)

    # twin hearths: build the west one, mirror it to the east wall
    west = U([hearth(np.random.default_rng(seed + 3)),
              anvil_block(XI + 20.0, -3.0, np.random.default_rng(seed + 4), rot=10.0),
              quench_trough(XI + 17.0, XI + 28.0, YI1 - 5.6, YI1 - 0.05, np.random.default_rng(seed + 5))])
    east = U([hearth(np.random.default_rng(seed + 13)),
              anvil_block(XI + 20.0, -3.0, np.random.default_rng(seed + 14), rot=-15.0),
              quench_trough(XI + 17.0, XI + 28.0, YI1 - 5.6, YI1 - 0.05, np.random.default_rng(seed + 15))]).mirror((1, 0, 0))
    furn = [tool_rack(np.random.default_rng(seed + 6)),
            coal_bin(XI + 0.2, XI + 11.0, YI0 + 0.2, YI0 + 8.0, np.random.default_rng(seed + 7)),
            bar_stack(-XI - 14.0, -XI - 1.0, YI0 + 0.2, np.random.default_rng(seed + 8))]
    hall = U([body, west, east] + furn)

    # ---- removable slate roof: dry-stone gables, ridge stones, two chimney stacks
    roof, info = gable_roof(W_, D_, HW, np.random.default_rng(seed + 1), pitch=45, kind="slate", gable="none",
                            oe=2.6, og=2.0)
    r_und, r_top = info["ridge_under"], info["ridge_top"]
    tri = [(-D_ / 2, HW), (D_ / 2, HW), (0, r_und + 0.2)]
    gst = []
    for s in (-1, 1):
        xo = s * W_ / 2
        st = drystone_texture(D_, HW, r_und, np.random.default_rng(seed + 20 + s), quoins=False, proud=(0.3, 0.7))
        st = st.rotate((0, 0, -90 if s < 0 else 90)).translate((xo, 0, 0))
        gst.append(st ^ prism(tri, xo - 1.2, xo + 1.2))
    ridge = ridge_stones(-W_ / 2 - 2.0, W_ / 2 + 2.0, r_top + 0.4)
    cx0 = XI + CLEAR
    chims = []
    for s, sd in ((1, 30), (-1, 31)):
        c = stone_chimney(cx0, BX1 - CLEAR, -BY + 0.6, BY - 0.6, HW - 3.0, r_top - 5.0, r_top + 6.5,
                          np.random.default_rng(seed + sd))
        chims.append(c if s > 0 else c.mirror((1, 0, 0)))
    roof = U([roof, ridge] + chims + gst)
    return {"hall": hall, "roof": roof}


forge_hall.open_view = (("roof",),)

FORGE_HALL = {
    "mtn_forge_hall": ("Forge Hall", (3, 2), forge_hall),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_forge_hall.py",
#  "items": [
#   {"id": "village:mtn_forge_hall", "name": "Forge Hall", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_forge_hall.jpg", "function": "forge_hall",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///

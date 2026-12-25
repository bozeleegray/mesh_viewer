"""Mountain Stone Town (#167): Stonemason's Yard (`mtn_masons_yard`, #178).

A quarry yard with a lifting crane, 2x2 squares. Two prints:

    yard       - gravel yard plate carrying everything fixed: a timber jib crane (mast on a
                 cross-foot with raking struts, a boom pivoted at the mast foot, topping and hoist
                 ropes) lifting a dressed block in iron tongs off a sledge; the treadwheel that
                 winds it (two spoked rims joined by tread slats, on A-frame trestles, with a rope
                 drum on the axle); a stack of cut ashlar blocks with mason's marks and a block
                 being split with iron wedges; a half-dressed statue on a stone banker (carved
                 robed figure above, still rough quarry block below, chisel marks and chips); a
                 dry-stone lean-to tool shed in the back-west corner (bench with mallet, chisels
                 and square, frame saw, grindstone, water bucket); a rubble pile of broken stone
                 against a low dry-stone boundary wall
    shed_roof  - the lean-to's removable 45-degree mono-pitch slate roof, located by two sloped
                 rails inside the shed's side walls

Frame: front = -Y, x along the front, z up. Everything stays inside the 50.8 mm footprint.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.mountain import _stone, drystone_texture, rune_band
from village.mtn_smelter import PLATE, gravel_plate
from village.vkit import CLEAR, G, T, D, U, box, cyl, cyl_x, cyl_y, prism, rod, roof_rows, _slope_xf

HALF = G - 0.6                      # usable half-extent of the 2x2 footprint

# lean-to tool shed (back-west corner), open to the front
SX0, SX1 = -HALF + 0.9, -5.0            # outer faces of the west and east side walls
SY0, SY1 = 11.0, HALF - 0.9           # front of the side walls, outer face of the back wall
HF = 31.0                           # roof underside at the shed front (y = SY0)


def z_u(y):
    """Underside of the 45-degree lean-to roof."""
    return HF + (y - SY0)


# treadwheel: axis along X
WX, WY, WR, WW = 17.6, -0.5, 12.6, 7.6
WZ = PLATE + WR + 1.0
# crane mast, and the boom tip above the hoisted block
MX, MY, MZ = 5.4, 3.0, 43.0
BX, BY = -4.6, -8.6
TIPZ = 40.0
def rope_r():
    """Rope radius, read at build time (the print target is set after import)."""
    return fdm_pick(0.45, 0.55)


def angular_stone(rng, r, flat=0.7):
    """Broken stone: convex hull of jittered points, so the faces are flat and the edges sharp."""
    n = 9
    pts = rng.normal(size=(n, 3))
    pts /= np.linalg.norm(pts, axis=1, keepdims=True)
    pts *= rng.uniform(0.7, 1.0, size=(n, 1)) * r
    pts[:, 2] *= flat
    return Manifold.hull_points(pts.astype(np.float64))


def ashlar(x0, x1, y0, y1, z0, z1, mark=None, draft=True):
    """Dressed block with chamfered edges, a tooled draft margin round the top face and an
    optional incised mason's mark on top (an original sign: 'arrow', 'tri', 'cross')."""
    c = min(0.45, (x1 - x0) * 0.1, (z1 - z0) * 0.1)
    b = Manifold.batch_hull([box(x0 + c, x1 - c, y0 + c, y1 - c, z0, z1),
                             box(x0, x1, y0, y1, z0 + c, z1 - c)])
    if config.FDM:
        return b
    cuts = []
    gw, dep = 0.35, 0.3
    if draft and x1 - x0 > 4.0 and y1 - y0 > 3.0:
        m = 0.9
        cuts.append(box(x0 + m, x1 - m, y0 + m, y1 - m, z1 - dep, z1 + 1) -
                    box(x0 + m + gw, x1 - m - gw, y0 + m + gw, y1 - m - gw, z1 - 2, z1 + 2))
    if mark:
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        L = min(x1 - x0, y1 - y0) * 0.28
        seg = lambda a, l: box(-l / 2, l / 2, -gw / 2, gw / 2, z1 - dep, z1 + 1).rotate((0, 0, a)).translate((cx, cy, 0))
        if mark == "arrow":
            cuts += [seg(0, 2 * L), seg(35, L).translate((L * 0.6, L * 0.3, 0)), seg(-35, L).translate((L * 0.6, -L * 0.3, 0))]
        elif mark == "tri":
            for a in (0, 60, 120):
                v = math.radians(a + 90)
                cuts.append(seg(a, 1.6 * L).translate((-0.45 * L * math.cos(v), -0.45 * L * math.sin(v), 0)))
        else:
            cuts += [seg(45, 2 * L), seg(-45, 2 * L)]
    return D(b, cuts)


# ------------------------------------------------------------------ treadwheel
def treadwheel():
    """Two rims (annuli in YZ planes) joined by tread slats round the inside, six spokes per rim
    to a hub, an axle on two A-frame trestles, and a rope drum on the west end of the axle."""
    seg = config.seg(96)
    rw = fdm_min(1.4, 1.6)                       # radial width of a rim
    rt = fdm_min(1.0, 1.2)                       # rim thickness along X
    xa, xb = WX - WW / 2, WX + WW / 2
    parts = []
    for x in (xa, xb - rt):
        ring = cyl_x(WY, WZ, WR, x, x + rt, seg) - cyl_x(WY, WZ, WR - rw, x - 1, x + rt + 1, seg)
        parts.append(ring)
        for k in range(6):
            a = k * 60 + 15
            sp = box(x, x + rt, -fdm_min(0.5, 0.6), fdm_min(0.5, 0.6), 0, WR - rw + 0.3).rotate((a, 0, 0))
            parts.append(sp.translate((0, WY, WZ)))
    # tread slats on the inside of the rims
    st = fdm_min(0.8, 1.1)
    for k in range(24):
        a = k * 15
        sl = box(xa + 0.2, xb - 0.2, -0.7, 0.7, WR - rw - st, WR - rw + 0.2).rotate((a, 0, 0))
        parts.append(sl.translate((0, WY, WZ)))
    # hub and axle
    parts.append(cyl_x(WY, WZ, 2.0, xa - 0.4, xb + 0.4, config.seg(40)))
    tx0, tx1 = xa - 2.4, xb + 1.0                # trestle planes (west, east)
    ax0 = tx0 - 4.2                              # axle runs on west past the trestle to the drum
    parts.append(cyl_x(WY, WZ, fdm_pick(0.9, 1.0), ax0, tx1 + 1.6, config.seg(32)))
    # A-frame trestles: two raking legs, a cross bar and a sill on the plate
    lt = 1.2
    for x in (tx0, tx1):
        for s in (-1, 1):
            parts.append(rod((x + lt / 2, WY + s * 7.5, PLATE - 0.2), (x + lt / 2, WY + s * 0.7, WZ + 1.6), fdm_pick(0.65, 0.7), 16))
        parts.append(box(x, x + lt, WY - 8.6, WY + 8.6, PLATE - 0.2, PLATE + 1.0))
        parts.append(box(x, x + lt, WY - 4.6, WY + 4.6, PLATE + 6.2, PLATE + 7.4))
        parts.append(cyl_x(WY, WZ, 1.7, x - 0.2, x + lt + 0.2, config.seg(32)))  # bearing block
    # rope drum with flanges; the hoist rope leaves its top
    dx0, dx1 = ax0 + 0.2, tx0 - 0.6
    parts.append(cyl_x(WY, WZ, 2.0, dx0, dx1, config.seg(40)))
    fl = fdm_min(0.9, 1.3)
    for x in (dx0, dx1 - fl):
        parts.append(cyl_x(WY, WZ, 2.9, x, x + fl, config.seg(40)))
    if not config.FDM:                            # rope turns wound on the drum
        for x in np.arange(dx0 + 1.0, dx1 - 1.0, 0.75):
            parts.append(cyl_x(WY, WZ, 2.25, x, x + 0.45, config.seg(40)))
    drum = ((dx0 + dx1) / 2, WY, WZ + 2.2)
    return U(parts), drum


# ------------------------------------------------------------------ jib crane
def crane(drum):
    """Square mast on a cross-foot with four raking struts and a cap block carrying a sheave; a
    boom pivoted at the mast foot, held up by a topping rope from the mast head; the hoist rope
    runs from the drum up to the mast-head sheave, along to the boom tip and down to the tongs."""
    out = []
    m = 1.0                                      # half-size of the mast
    out.append(box(MX - m, MX + m, MY - m, MY + m, PLATE - 0.2, MZ))
    out.append(box(MX - 1.6, MX + 1.6, MY - 1.6, MY + 1.6, MZ, MZ + 2.0))     # cap block
    out.append(cyl_x(MY, MZ + 1.0, 1.4, MX - 0.4, MX + 0.4, config.seg(32)))  # sheave
    # cross-foot: two beams on the plate, with four struts up to the mast
    L = 7.0
    out.append(box(MX - L, MX + L, MY - 0.8, MY + 0.8, PLATE - 0.2, PLATE + 1.4))
    out.append(box(MX - 0.8, MX + 0.8, MY - L, MY + L, PLATE - 0.2, PLATE + 1.4))
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        out.append(rod((MX + dx * (L - 1.0), MY + dy * (L - 1.0), PLATE + 1.0), (MX + dx * 0.6, MY + dy * 0.6, PLATE + 13.0),
                       fdm_pick(0.6, 0.65), 16))
    # weight stones on the cross-foot arms
    rng = np.random.default_rng(1781)
    for dx, dy in ((1, 0), (-1, 0), (0, 1)):
        out.append(Manifold.sphere(1.0, config.seg(24)).scale((1.9, 1.6, 1.3)).rotate((0, 0, rng.uniform(0, 180)))
                   .translate((MX + dx * (L - 2.2), MY + dy * (L - 2.2), PLATE + 1.9)))
    # boom from a pivot at the mast foot to the tip over the block
    p0 = np.array([MX - 1.2, MY - 1.2, PLATE + 4.0])
    tip = np.array([BX, BY, TIPZ])
    out.append(rod(p0, tip, fdm_pick(0.85, 0.9), 20))
    out.append(cyl_y(MX - 1.2, PLATE + 4.0, 1.2, MY - 2.4, MY + 0.2, config.seg(24)))   # pivot pin block
    out.append(Manifold.sphere(1.3, 20).translate(tuple(tip)))                           # tip block (pulley)
    # ropes: topping (mast head to tip), hoist (drum -> mast-head sheave -> tip -> tongs)
    head = np.array([MX, MY, MZ + 1.0])
    out.append(rod(head, tip, rope_r(), 12))
    out.append(rod(np.array(drum), head + (0, 0, -1.4), rope_r(), 12))
    return U(out), tip


def hoisted_block(tip):
    """Dressed block on a timber sledge, gripped by scissor tongs whose ring hangs on the rope."""
    out = []
    bw, bd, bh = 7.0, 5.4, 4.4
    # sledge: two runners with upturned fronts and three cross bearers
    sz = PLATE - 0.2
    for s in (-1, 1):
        y = BY + s * 2.0
        out.append(prism([(BX - 5.0, sz), (BX + 4.0, sz), (BX + 5.2, sz + 1.0), (BX + 5.2, sz + 2.2), (BX + 3.6, sz + 2.2), (BX + 3.6, sz + 1.2), (BX - 5.0, sz + 1.2)],
                         y - 0.6, y + 0.6, A=np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float)))
    for x in (BX - 3.6, BX, BX + 3.0):
        out.append(box(x - 0.7, x + 0.7, BY - 2.6, BY + 2.6, sz + 0.8, sz + 2.0))
    zb = sz + 2.0
    out.append(ashlar(BX - bw / 2, BX + bw / 2, BY - bd / 2, BY + bd / 2, zb, zb + bh, mark="cross"))
    # tongs: two arms from a ring above the block down into dimples on its ends
    ring_z = zb + bh + 6.0
    ring = np.array([BX, BY, ring_z])
    rt = fdm_pick(0.5, 0.6)
    for s in (-1, 1):
        foot = np.array([BX + s * (bw / 2 + 0.3), BY, zb + bh * 0.55])
        knee = np.array([BX + s * (bw / 2 + 1.0), BY, zb + bh + 1.2])
        out.append(rod(ring, knee, rt, 12))
        out.append(rod(knee, foot, rt, 12))
        out.append(Manifold.sphere(rt * 1.4, 12).translate(tuple(knee)))
        out.append(Manifold.sphere(rt * 1.3, 12).translate(tuple(foot)))
    out.append(Manifold.sphere(1.0, 16).translate(tuple(ring)))
    out.append(rod(tip, ring + (0, 0, 0.6), rope_r(), 12))
    return U(out)


# ------------------------------------------------------------------ cut blocks
def block_stack(rng):
    """Stack of cut ashlar along the front, three courses, and a rough block beside it being split
    along a line of iron wedges."""
    out = []
    z = PLATE - 0.2
    y0, y1 = -HALF + 0.8, -HALF + 6.6
    marks = ["arrow", None, "tri", None, "cross", None]
    k = 0
    for course, (xs, h) in enumerate((((3.0, 9.6, 16.2), 4.2), ((6.3, 12.9), 4.0), ((9.6,), 3.8))):
        for x in xs:
            w = 6.2 - rng.uniform(0, 0.4)
            j = rng.uniform(-0.3, 0.3)
            out.append(ashlar(x + j, x + w + j, y0 + rng.uniform(0, 0.3), y1 - rng.uniform(0, 0.3), z, z + h + 0.01,
                              mark=marks[k % len(marks)]))
            k += 1
        z += h
    # rough block being split: hull of a jittered box, with a wedge line across the top
    rx0, rx1, ry0, ry1 = 13.4, 22.8, -HALF + 8.4, -HALF + 14.0
    pts = []
    for x in (rx0, rx1):
        for y in (ry0, ry1):
            for zz in (PLATE - 0.2, PLATE + 5.0):
                pts.append((x + rng.uniform(-0.5, 0.5), y + rng.uniform(-0.5, 0.5), zz + (rng.uniform(-0.6, 0.6) if zz > 2 else 0)))
    rough = Manifold.hull_points(np.array(pts, float))
    xm = (rx0 + rx1) / 2
    split = box(xm - fdm_pick(0.25, 0.5), xm + fdm_pick(0.25, 0.5), ry0 - 1, ry1 + 1, PLATE + 3.6, PLATE + 8)
    rough = rough - split
    wedges = []
    for y in np.linspace(ry0 + 1.0, ry1 - 1.0, 3):
        wedges.append(Manifold.batch_hull([box(xm - 0.35, xm + 0.35, y - 0.6, y + 0.6, PLATE + 3.7, PLATE + 3.8),
                                           box(xm - 0.8, xm + 0.8, y - 0.7, y + 0.7, PLATE + 6.1, PLATE + 6.6)]))
    # sledgehammer leaning on it
    out.append(rod((rx1 + 1.2, ry0 - 2.0, PLATE), (rx1 - 0.2, ry1 - 0.6, PLATE + 11.0), config.r_haft(0.5), 12))
    out.append(box(rx1 + 0.2, rx1 + 2.2, ry0 - 3.4, ry0 - 1.0, PLATE - 0.2, PLATE + 1.6))
    out += [rough] + wedges
    return U(out)


# ------------------------------------------------------------------ statue on the banker
def statue(rng):
    """A stone banker (work block) with a half-dressed statue: the carved upper half of a robed
    figure, hands folded on a hammer, rising from a still-rough quarry block covered in chisel
    marks. Chips and a mallet lie at the foot."""
    cx, cy = -16.4, -16.6
    out = []
    bz = PLATE + 4.0
    out.append(ashlar(cx - 5.0, cx + 5.0, cy - 4.6, cy + 4.6, PLATE - 0.2, bz, draft=False))
    # rough lower block: hull of jittered points, top uneven
    pts = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            pts.append((cx + sx * 3.4 + rng.uniform(-0.3, 0.3), cy + sy * 3.0 + rng.uniform(-0.3, 0.3), bz - 0.1))
            pts.append((cx + sx * 3.1 + rng.uniform(-0.4, 0.2), cy + sy * 2.7 + rng.uniform(-0.4, 0.2), bz + 9.0 + rng.uniform(-1.5, 0.8)))
    pts.append((cx + 0.6, cy - 0.4, bz + 10.6))
    rough = Manifold.hull_points(np.array(pts, float))
    if not config.FDM:   # chisel marks: short diagonal grooves on the front and sides
        marks = []
        for i in range(26):
            face = i % 3
            zc = bz + rng.uniform(1.0, 8.0)
            u = rng.uniform(-2.4, 2.4)
            g = box(-0.9, 0.9, -0.3, 0.3, -0.18, 0.18).rotate((0, rng.choice([-35, 35]), 0))
            if face == 0:
                marks.append(g.translate((cx + u, cy - 3.0, zc)))
            else:
                s = 1 if face == 1 else -1
                marks.append(g.rotate((0, 0, 90)).translate((cx + s * 3.3, cy + u, zc)))
        rough = D(rough, marks)
    out.append(rough)
    # carved figure: robe, shoulders, hooded head, folded arms over a hammer
    fz = bz + 8.0
    out.append(cyl(cx, cy, fz - 1.0, 2.9, 7.6, config.seg(40), r2=2.1))           # robe
    out.append(Manifold.sphere(1.0, 24).scale((2.8, 1.8, 1.4)).translate((cx, cy, fz + 6.6)))   # shoulders
    out.append(Manifold.sphere(1.45, 24).translate((cx, cy - 0.1, fz + 9.0)))        # head
    hood = Manifold.sphere(1.85, 24).scale((1, 1, 1.15)).translate((cx, cy + 0.4, fz + 9.3)) - \
        box(cx - 3, cx + 3, cy - 4, cy - 0.6, fz + 7.6, fz + 9.9)
    out.append(hood)
    for s in (-1, 1):                                                                 # forearms
        out.append(rod((cx + s * 2.2, cy - 0.2, fz + 6.0), (cx + s * 0.5, cy - 1.9, fz + 3.6), 0.75, 16))
    out.append(Manifold.sphere(0.9, 16).translate((cx, cy - 2.0, fz + 3.5)))         # hands
    out.append(rod((cx, cy - 2.2, fz - 0.6), (cx, cy - 2.2, fz + 5.0), config.r_haft(0.45), 12))   # hammer haft
    out.append(box(cx - 1.4, cx + 1.4, cy - 2.9, cy - 1.5, fz + 4.4, fz + 5.8))     # hammer head
    if not config.FDM:                                                              # robe folds
        folds = [box(-0.18, 0.18, -0.4, 0.4, 0, 6.0).rotate((0, 0, a)).translate(
            (cx + 2.75 * math.cos(math.radians(a - 90)) * 0.92, cy + 2.75 * math.sin(math.radians(a - 90)) * 0.92, fz))
            for a in (-50, -20, 20, 50, 140, 220)]
        out[2] = D(out[2], folds)
    # chips round the banker, a mallet and a chisel on the banker top
    for i in range(14):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(5.6, 8.0)
        x, y = cx + r * math.cos(a), cy + r * math.sin(a) * 0.9
        if abs(x) > HALF - 1.2 or abs(y) > HALF - 1.2:
            continue
        ch = rng.uniform(*fdm_pick((0.75, 1.05), (1.0, 1.3)))
        chip = angular_stone(rng, ch, flat=0.75)
        if config.FDM:  # cut the hull's apex flat: a spike up to 1.0 mm tall can stand above the plate (#506)
            chip = chip ^ box(-5, 5, -5, 5, -5, 0.4 * ch)
        out.append(chip.translate((x, y, PLATE + 0.1)))
    mx, my = cx + 3.4, cy - 3.6
    out.append(cyl(mx, my, bz - 0.1, 1.1, 2.0, config.seg(24)).rotate((0, 0, 0)))
    out.append(rod((mx, my, bz + 0.6), (mx - 3.4, my + 0.6, bz + 0.6), config.r_haft(0.45), 12))
    out.append(rod((cx - 4.2, cy - 3.8, bz + 0.25), (cx - 1.0, cy - 3.6, bz + 0.25), fdm_pick(0.4, 0.5), 12))
    return U(out)


# ------------------------------------------------------------------ tool shed
def tool_shed(rng):
    """Dry-stone lean-to: side walls with sloped tops on the roof line, the back wall running on
    east as the low yard boundary wall, a timber lintel across the open front; inside, a bench
    with tools, a frame saw, a grindstone and a bucket."""
    wx0, wx1 = SX0 + T, SX1 - T                 # inner faces
    yb = SY1 - T                                # back wall inner face
    roofcut = prism([(SY0 - 5, z_u(SY0 - 5)), (SY1 + 5, z_u(SY1 + 5)), (SY1 + 5, 200), (SY0 - 5, 200)], -200, 200)
    zb = z_u(yb)                                # walls are level over the back wall (roof filler sits there)
    core = U([box(SX0, wx0, SY0, SY1, 0, 100), box(wx1, SX1, SY0, SY1, 0, 100), box(SX0, SX1, yb, SY1, 0, 100)])
    core = core - roofcut - box(SX0 - 5, SX1 + 5, yb, SY1 + 5, zb, 200)
    tex = []
    kw = dict(quoins=True, proud=(0.3, 0.7))
    # west outer face (facing -X), east outer face, back outer face, and the side walls' front ends
    d = SY1 - SY0
    tex.append(drystone_texture(d, 0, z_u(SY1), rng, parity=0, qseed=178, **kw).rotate((0, 0, -90)).translate((SX0, (SY0 + SY1) / 2, 0)))
    tex.append(drystone_texture(d, 0, z_u(SY1), rng, parity=1, qseed=178, **kw).rotate((0, 0, 90)).translate((SX1, (SY0 + SY1) / 2, 0)))
    tex = U(tex) - roofcut.translate((0, 0, -1.0)) - box(SX0 - 5, SX1 + 5, yb - 0.5, SY1 + 5, zb - 1.0, 200)
    # back face: courses stop at a level line under the roof (a sloped clip would undercut them)
    zb_top = zb - 1.0
    tex = tex + drystone_texture(SX1 - SX0, 0, zb_top, rng, parity=1, qseed=178, **kw).rotate((0, 0, 180)).translate(
        ((SX0 + SX1) / 2, SY1, 0))
    tex = tex ^ box(-HALF, HALF, -HALF, HALF, PLATE - 0.3, 100)
    # timber lintel across the front, under the roof line, with a rune-cut stone kneeler each side
    lint = box(wx0 - 0.4, wx1 + 0.4, SY0, SY0 + 1.8, HF - 3.4, HF)
    shed = U([core, tex, lint])
    # floor: flagstones inside
    flags = []
    y = SY0 + 0.3
    while y < yb - 1.0:
        h = min(rng.uniform(3.4, 5.0), yb - y)
        x = wx0 + 0.2
        while x < wx1 - 1.0:
            w = min(rng.uniform(3.6, 6.0), wx1 - 0.2 - x)
            if w > 1.2:
                flags.append(box(x + 0.2, x + w - 0.2, y + 0.2, y + h - 0.2, PLATE - 0.3, PLATE + 0.35))
            x += w
        y += h
    shed = U([shed] + flags)
    # bench along the back wall
    bz = PLATE + 11.0
    bx0, bx1 = wx0 + 1.0, wx1 - 1.4
    items = [box(bx0, bx1, yb - 4.6, yb + 0.1, bz, bz + 1.2)]
    for x in (bx0 + 0.4, bx1 - 1.6):
        items.append(box(x, x + 1.2, yb - 4.2, yb - 3.0, PLATE, bz))
        items.append(box(x, x + 1.2, yb - 1.2, yb + 0.1, PLATE, bz))
    items.append(box(bx0 + 0.4, bx1 - 0.4, yb - 4.2, yb - 3.0, PLATE + 2.0, PLATE + 3.0))   # stretcher
    t = bz + 1.2
    # mallet (round wooden head) lying on the bench, chisels, set square
    items.append(cyl_x(yb - 2.6, t + 1.3, 1.3, bx0 + 1.6, bx0 + 4.4, config.seg(24)))
    items.append(rod((bx0 + 4.2, yb - 2.6, t + 1.3), (bx0 + 8.2, yb - 3.2, t + 0.5), config.r_haft(0.45), 12))
    for i, x in enumerate((bx0 + 9.4, bx0 + 10.8)):
        items.append(rod((x, yb - 4.0, t + 0.35), (x + 0.6, yb - 0.8, t + 0.35), fdm_pick(0.35, 0.5), 10))
        items.append(cyl_y(x + 0.6, t + 0.5, 0.55, yb - 1.4, yb - 0.4, 12))
    sq = box(bx1 - 4.4, bx1 - 0.6, yb - 4.2, yb - 3.3, t, t + fdm_min(0.6, 1.0))
    sq = U([sq, box(bx1 - 1.5, bx1 - 0.6, yb - 4.2, yb - 0.6, t, t + fdm_min(0.6, 1.0))])
    items.append(sq)
    # tools hanging on pegs in the back wall above the bench: a pick and a mason's level (A-frame)
    pz = bz + 9.0
    for x in (bx0 + 3.0, bx0 + 9.0):
        items.append(cyl_y(x, pz, 0.55, yb - 1.4, yb + 0.2, 12))
    px = bx0 + 3.0
    items.append(rod((px, yb - 0.9, pz + 0.3), (px, yb - 0.9, pz - 5.6), config.r_haft(0.45), 12))       # pick haft
    tip = fdm_pick(0.7, 1.1)
    items.append(Manifold.batch_hull([box(px - 3.4, px - 3.4 + tip, yb - 1.4, yb - 0.4, pz - 6.2, pz - 6.2 + tip),
                                      box(px - 0.7, px + 0.7, yb - 1.5, yb - 0.3, pz - 6.4, pz - 4.4),
                                      box(px + 3.4 - tip, px + 3.4, yb - 1.4, yb - 0.4, pz - 6.2, pz - 6.2 + tip)]))
    lx = bx0 + 9.0
    lw = fdm_pick(0.6, 1.0)
    for s in (-1, 1):
        items.append(rod((lx, yb - 0.9, pz + 0.2), (lx + s * 2.6, yb - 0.9, pz - 6.0), lw / 2 + 0.05, 10))
    items.append(box(lx - 1.8, lx + 1.8, yb - 1.2, yb - 0.6, pz - 4.0, pz - 4.0 + lw))
    items.append(rod((lx, yb - 0.75, pz - 0.2), (lx, yb - 0.75, pz - 4.6), fdm_pick(0.3, 0.5), 8))    # plumb line
    # frame saw leaning on the east wall inside
    sx = wx1 - 0.9
    fr = config.r_haft(0.45)
    a, b = (sx - 0.4, SY0 + 2.6, PLATE + 0.2), (sx, SY0 + 7.4, PLATE + 17.0)
    c, d2 = (sx - 0.4, SY0 + 7.6, PLATE + 0.2), (sx, SY0 + 12.0, PLATE + 17.0)
    items += [rod(a, b, fr, 12), rod(c, d2, fr, 12), rod((sx - 0.2, SY0 + 5.0, PLATE + 8.4), (sx - 0.2, SY0 + 9.8, PLATE + 8.4), fr, 12)]
    items.append(rod((sx - 0.1, SY0 + 4.6, PLATE + 15.0), (sx - 0.1, SY0 + 11.6, PLATE + 15.0), fr, 12))
    # grindstone on a trough frame by the west wall, and a water bucket
    gx, gy = wx0 + 2.6, SY0 + 4.6
    tw = fdm_pick(1.0, 1.3)
    items.append(box(gx - 1.9, gx + 1.9, gy - 3.6, gy + 3.6, PLATE, PLATE + 2.6) -
                 box(gx - 1.9 + tw, gx + 1.9 - tw, gy - 3.6 + tw, gy + 3.6 - tw, PLATE + 1.2, PLATE + 3))
    items.append(cyl_x(gy, PLATE + 5.2, 3.6, gx - 0.7, gx + 0.7, config.seg(48)))
    items.append(cyl_x(gy, PLATE + 5.2, 0.6, gx - 2.2, gx + 2.2, 16))
    for s in (-1, 1):
        items.append(box(gx + s * 1.6 - 0.5, gx + s * 1.6 + 0.5, gy - 0.5, gy + 0.5, PLATE + 2.0, PLATE + 5.6))
    items.append(rod((gx + 2.2, gy, PLATE + 5.2), (gx + 2.2, gy - 2.6, PLATE + 6.4), 0.5, 10))         # crank
    kx, ky = wx0 + 7.6, SY0 + 2.6
    bw = fdm_pick(0.9, 1.25)
    bucket = cyl(kx, ky, PLATE, 1.8, 3.2, config.seg(32), r2=2.1) - cyl(kx, ky, PLATE + 0.9, 1.8 - bw + 0.15, 3, config.seg(32), r2=2.1 - bw)
    items.append(bucket)
    if not config.FDM:
        items.append(cyl(kx, ky, PLATE + 0.8, 2.1, 0.6, config.seg(32)) - cyl(kx, ky, PLATE, 1.7, 2, config.seg(32)))
    return U([shed] + items)


def shed_roof(seed):
    """Removable mono-pitch slate roof: a 45-degree slab over the shed with a blunt front eave and
    slate rows, two sloped locating rails inside the side walls."""
    rng = np.random.default_rng(seed)
    P = math.radians(45)
    tv = T / math.cos(P)
    oe = 2.4
    ye0, ye1 = SY0 - oe, SY1                       # eave (front) and back edge
    xe0, xe1 = SX0 - 0.0, SX1 + 1.2
    sf = fdm_pick(0.9, 1.4)
    slab = prism([(ye0, z_u(ye0)), (ye1, z_u(ye1)), (ye1, z_u(ye1) + tv), (ye0, z_u(ye0) + tv)], xe0, xe1)
    slab = slab - prism([(ye0 - 1, z_u(ye0) - 1), (ye0 + sf, z_u(ye0 + sf)), (ye0 - 1, z_u(ye0 + sf))], xe0 - 1, xe1 + 1)
    # slate rows up the slope (slope-local: a up-slope, b normal, e along X)
    Dir = np.array([0, math.cos(P), math.sin(P)])
    N = np.array([0, -math.sin(P), math.cos(P)])
    X = np.cross(Dir, N)
    sl = (ye1 - ye0) / math.cos(P)
    rows = roof_rows(xe1 - xe0, sl, "slate", rng)
    O = np.array([(xe0 + xe1) / 2, ye0, z_u(ye0) + tv])
    rows = _slope_xf(rows, O, X, Dir, N) ^ box(xe0, xe1, ye0, ye1, 0, 100)
    # capping stones along the top edge, over the back wall
    cap = box(xe0, xe1, ye1 - 2.4, ye1, z_u(ye1) + tv - 0.6, z_u(ye1) + tv + 1.6)
    capj = [] if config.FDM else [box(x - 0.2, x + 0.2, ye1 - 3, ye1 + 1, z_u(ye1) + tv, z_u(ye1) + tv + 2)
                                  for x in np.arange(xe0 + 4.6, xe1 - 2, 4.8)]
    cap = D(cap, capj)
    # locating rails, sloped, just inside the side walls, stopping short of lintel and back wall
    rails = []
    ra, rb = SY0 + 1.8 + CLEAR, SY1 - T - CLEAR
    for x0 in (SX0 + T + CLEAR, SX1 - T - CLEAR - 1.6):
        rails.append(prism([(ra, z_u(ra) - 3.0), (rb, z_u(rb) - 3.0), (rb, z_u(rb) + 0.2), (ra, z_u(ra) + 0.2)], x0, x0 + 1.6))
    # weight stones holding the slates down against mountain winds, two rows across the slope
    wst = []
    for f in (0.35, 0.68):
        y = ye0 + f * (ye1 - ye0)
        for x in np.linspace(xe0 + 3.0, xe1 - 3.0, 4):
            r = rng.uniform(1.3, 1.6)
            st = Manifold.sphere(r, config.seg(20)).scale((rng.uniform(1.1, 1.4), 1.0, 0.75)).rotate((-45, 0, rng.uniform(-30, 30)))
            wst.append(st.translate((x + rng.uniform(-0.8, 0.8), y - 0.3, z_u(y) + tv + 0.3)))
    # filler over the back wall, whose top is level: sits on it under the slab
    fill = prism([(SY1 - T + CLEAR, z_u(SY1 - T)), (SY1, z_u(SY1 - T)), (SY1, z_u(SY1) + 0.1), (SY1 - T + CLEAR, z_u(SY1 - T + CLEAR) + 0.1)],
                 SX0, SX1)
    return U([slab, rows, cap, fill] + rails + wst)


# ------------------------------------------------------------------ rubble and boundary wall
def boundary_and_rubble(rng):
    """Low dry-stone boundary wall from the shed along the back to the east corner, and a pile of
    broken stone and spalls heaped against it."""
    x0, x1 = SX1 - 0.5, HALF - 0.9
    yo = HALF - 0.9
    yb = yo - T
    wh = 8.0
    core = box(x0, x1, yb, yo, 0, wh)
    tex = U([drystone_texture(x1 - x0, 0, wh, rng, quoins=False, proud=(0.3, 0.7)).translate(((x0 + x1) / 2, yb, 0)),
             drystone_texture(x1 - x0, 0, wh, rng, quoins=False, proud=(0.3, 0.7)).rotate((0, 0, 180)).translate(((x0 + x1) / 2, yo, 0)),
             drystone_texture(T, 0, wh, rng, quoins=False, proud=(0.3, 0.6), length=(1.8, 2.4)).rotate((0, 0, 90)).translate((x1, (yb + yo) / 2, 0))])
    tex = tex ^ box(x0 - 0.5, HALF, -HALF, HALF, PLATE - 0.3, 50)
    tops = []
    x = x0 + 0.3
    while x < x1 - 1.0:                             # coping: stones set on edge along the top
        w = min(rng.uniform(1.6, 2.6), x1 - 0.2 - x)
        if w > 1.0:
            tops.append(_stone(x, x + w - 0.3, wh - 0.2, wh + rng.uniform(1.4, 2.2), 0.2, y_back=T - 0.2).translate((0, yb + 0.2, 0)))
        x += w
    wall = U([core, tex] + tops)
    # rubble pile
    lumps = []
    cx, cy = 13.4, HALF - 6.4
    mound = lambda x, y: PLATE - 0.4 + 5.6 * math.sqrt(max(0.0, 1 - ((x - cx) / 8.0) ** 2 - ((y - cy) / 4.2) ** 2))
    for i in range(46):
        a = rng.uniform(0, 2 * math.pi)
        rr = rng.uniform(0, 1) ** 0.6 * 6.4
        x, y = cx + rr * math.cos(a) * 1.4, cy + rr * math.sin(a) * 0.7
        hz = max(0.0, 7.0 * (1 - rr / 7.0)) + PLATE
        r = rng.uniform(*fdm_pick((1.3, 2.3), (1.7, 2.6)))
        lumps.append(angular_stone(rng, r, flat=fdm_pick(0.7, 0.85)).rotate((0, 0, rng.uniform(0, 180))).translate((x, y, min(hz, mound(x, y)) - r * 0.15)))
    lumps.append(Manifold.sphere(1.0, 32).scale((8.0, 4.2, 5.6)).translate((cx, cy, PLATE - 0.4)))
    heap = U(lumps) ^ box(-HALF + 0.2, HALF - 0.2, -HALF + 0.2, HALF - 0.2, PLATE - 0.3, 50)
    # a hand barrow (two poles under a plank bed) set down beside the pile
    hx, hy = 3.4, HALF - 7.0
    barrow = [box(hx - 2.2, hx + 2.2, hy - 3.0, hy + 3.0, PLATE + 1.0, PLATE + 1.0 + fdm_pick(0.9, 1.2))]
    for s in (-1, 1):
        xp = hx + s * 2.2
        pw = fdm_pick(1.0, 1.3)
        barrow.append(box(min(xp, xp + s * pw), max(xp, xp + s * pw), hy - 5.6, hy + 5.6, PLATE + 1.0, PLATE + 1.0 + pw))
        for y in (hy - 2.4, hy + 2.4):
            barrow.append(box(hx + s * 1.6 - 0.5, hx + s * 1.6 + 0.5, y - 0.5, y + 0.5, PLATE - 0.2, PLATE + 1.2))
    barrow.append(angular_stone(rng, 1.6).translate((hx, hy, PLATE + 1.0 + fdm_pick(0.9, 1.2) + 0.4)))
    return U([wall, heap] + barrow)


# ------------------------------------------------------------------ builder
def masons_yard(seed=178):
    """Stonemason's Yard (#178), 2x2. See the module docstring."""
    holes = [(SX0, SX1, SY0, SY1), (WX - WW / 2 - 7, WX + WW / 2 + 2, WY - 9, WY + 9), (MX - 7, MX + 7, MY - 7, MY + 7),
             (BX - 5.6, BX + 5.6, BY - 3.4, BY + 3.4), (2.0, HALF, -HALF, -HALF + 14.6), (-22, -11, -22, -11),
             (-6, HALF, HALF - 13, HALF)]
    plate = gravel_plate(np.random.default_rng(seed + 6), holes)
    wheel, drum = treadwheel()
    cr, tip = crane(drum)
    parts = [plate, wheel, cr, hoisted_block(tip), block_stack(np.random.default_rng(seed + 2)),
             statue(np.random.default_rng(seed + 3)), tool_shed(np.random.default_rng(seed + 4)),
             boundary_and_rubble(np.random.default_rng(seed + 5))]
    yard = U(parts)
    if not config.FDM:  # rune band on the banker's front
        yard = D(yard, [rune_band(-21.0, -11.8, PLATE + 0.6, PLATE + 3.4, -16.6 - 4.6, pitch=2.6)])
    return {"yard": yard, "shed_roof": shed_roof(seed + 1)}


masons_yard.open_view = (("shed_roof",),)

MTN_MASONS_YARD = {
    "mtn_masons_yard": ("Stonemason's Yard", (2, 2), masons_yard),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_masons_yard.py",
#  "items": [
#   {"id": "village:mtn_masons_yard", "name": "Stonemason's Yard", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_masons_yard.jpg", "function": "masons_yard",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///

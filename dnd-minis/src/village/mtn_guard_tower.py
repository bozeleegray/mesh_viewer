"""Mountain Stone Town (#167): Stone Guard Tower (`mtn_guard_tower`, #175, 2x2).

A square ashlar tower in three stacked prints, so each level's floor lifts off with the storey
above it and figures can be placed on every level:

    ground   - a gravel plate with boulders and stepping flags up to the door. A 40 mm square tower
               on a battered plinth with 3.2 mm walls, corner quoins, an arched doorway 11 x 31 mm
               (stone jambs and arch ring, iron-strapped plank leaf standing open against the front
               wall) and through arrow slits (cross loops in dressed frames, splayed inside). Inside:
               a flagstone floor 33.6 mm square, a pole ladder up the back wall, barrels and a crate.
    level2   - the upper storey with its own plank floor. An open hatch sits over the ground-floor
               ladder with its lid flipped back. A string course carved with a chevron band runs
               round the foot. Inside: arrow slits on all four walls, a second ladder to the roof
               hatch, a spear rack with three spears, a round shield on the wall, barrels and a
               crate. At the top a machicolation gallery: corbels on 45-degree undersides carry a
               crenellated parapet 4 mm out from the wall, with small pointed arches between them
               and open drop holes behind the parapet between every pair of corbels.
    roof     - the roof platform, a 3 mm flagstone slab 40 x 40 mm that drops in inside the parapet
               (a 25 mm base stands on it with room to spare), with an open hatch and its lid, a
               heap of drop-stones and a cauldron on a fire ring. The open hatches come from the flat-roof kit (`vkit_flat.roof_hatch`, #138).

Each print locates on the one below with a lip on the wall tops (flush with the inner wall face,
45-degree outer flank) and a matching groove in the underside of the next piece, so every piece prints flat on its floor without supports.
Frame: front = -Y, z up; everything stays inside 50.8 x 50.8 mm.
"""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.mountain import _stone, rune_band
from village.mtn_beacon import _plate_boulder
from village.mtn_cliff import barrel
from village.mtn_gatehouse import arrow_loop, face_xf, flag_joints
from village.props import crate
from village.stilts import ladder
from village.vkit import CLEAR, G, D, U, box, cyl, cyl_y, door_leaf, opening_cut, opening_dress, rod, stone_texture
from village.vkit_flat import roof_hatch as hatch

H = G                       # footprint half-size (2x2)
ZG = 2.0                    # plate top
S = 20.0                    # tower outer half-size
TW = 3.2                    # wall thickness
IS = S - TW                 # interior half-size (33.6 mm across)
BAT = 1.5                   # plinth batter
ZF0 = ZG + 0.4              # ground floor
Z1 = 40.0                   # ground walls top = level2 underside
FL = 2.0                    # floor slab thickness
FR = 3.0                    # roof slab thickness
Z2 = 76.0                   # level2 walls top = roof slab underside
OV = 4.0                    # machicolation projection
PT = 1.8                    # parapet thickness
BREAST, MERLON = 9.0, 5.5   # parapet breast (from Z2) and merlon height above it
CW = 4.0                    # crenel width
FACES = ("front", "right", "back", "left")


def _gap():
    return fdm_pick(0.35, 0.7)


def _frustum(a0, a1, z0, z1):
    """Square frustum, half-size a0 at z0 to a1 at z1."""
    return Manifold.batch_hull([box(-a0, a0, -a0, a0, z0, z0 + 0.001), box(-a1, a1, -a1, a1, z1 - 0.001, z1)])


def _ring(z, w, h, grow=0.0, below=0.0):
    """Square ring on the wall line: its inner face continues the interior wall face (half-size IS),
    its outer flank slopes at 45 degrees from IS + w at z to IS + w - h at z + h. grow offsets it
    outward all round; below extends it under z along the same flank."""
    hh = h + grow
    outer = _frustum(IS + w + grow + below, IS + w - h, z - below, z + hh)
    return outer - box(-(IS - grow), IS - grow, -(IS - grow), IS - grow, z - below - 1, z + hh + 1)


LIP_W, LIP_H = 1.8, 0.7


def lip(z):
    """Locating lip on a wall top at z: flush with the inner wall face, 45-degree outer flank."""
    return _ring(z, LIP_W, LIP_H)


def groove(z):
    """Matching groove in the underside of the next piece (the lip plus CLEAR all round). Its
    45-degree flank and 1.5 mm ceiling print without supports with the piece on its floor, and it
    leaves a 1.1 mm solid rim outside it."""
    return _ring(z, LIP_W, LIP_H, grow=CLEAR, below=0.6)


def wall_box(xa, xb, z0, z1):
    """Hollow square wall from half-size xb outside to xa inside."""
    return box(-xb, xb, -xb, xb, z0, z1) - box(-xa, xa, -xa, xa, z0 - 1, z1 + 1)


# ------------------------------------------------------------------ openings
def slit(u, z0, h=10.0):
    """Arrow slit through the wall: dressed frame and cross loop outside, splayed embrasure inside
    whose head rises at 45 degrees. Face-local; returns (frame, cut, clear)."""
    frame, _, clear = arrow_loop(u, z0, h)
    w = fdm_pick(1.2, 1.5)
    zc = z0 + h * 0.55
    cut = U([box(u - w / 2, u + w / 2, -2, TW + 1, z0, z0 + h),
             box(u - 1.9, u + 1.9, -2, TW + 1, zc - w / 2, zc + w / 2),
             box(u - w, u + w, -2, TW + 1, z0, z0 + fdm_pick(1.2, 1.5)),
             Manifold.batch_hull([box(u - w / 2, u + w / 2, TW * 0.45, TW * 0.45 + 0.01, z0, z0 + h),
                                  box(u - 2.6, u + 2.6, TW + 0.5, TW + 0.51, z0 - 0.6, z0 + h + 1.7)])])
    return frame, cut, clear


def textured_faces(z0, z1, rng, openings, quoins=True):
    """Ashlar on the four outer faces of the +-S box from z0 to z1. openings maps face -> list of
    (frame, cut, clear) face-local tuples. Returns (adds, cuts)."""
    adds, cuts = [], []
    for i, f in enumerate(FACES):
        t = stone_texture(2 * S, z0, z1, rng, parity=i % 2, proud=fdm_pick((0.15, 0.4), (0.1, 0.25)), gap=_gap(),
                          quoins=quoins and not config.FDM)
        clears = [o[2] for o in openings.get(f, [])]
        adds.append(face_xf(D(t, clears) if clears else t, f, -S, S, -S, S))
        for fr, ct, _ in openings.get(f, []):
            if fr is not None:
                adds.append(face_xf(fr, f, -S, S, -S, S))
            cuts.append(face_xf(ct, f, -S, S, -S, S))
    return adds, cuts


def doorway():
    """Front doorway, face-local: arched opening 11 x 31 mm with stone jambs, arch ring and the
    plank leaf standing open against the wall to the left; a threshold stone. (frame, cut, clear)"""
    o = {"kind": "arch_door", "u": 0.0, "z0": ZF0, "w": 11.0, "h": 31.0}
    cut = opening_cut(o, TW)
    dress = opening_dress(o, "stone", TW)
    step = _stone(-7.4, 7.4, ZG - 0.6, ZF0, BAT + 1.6, y_back=0.3)
    clear = box(-21, 8.2, -3, 0.0, ZG, ZF0 + 31.0 + 2.6)
    leaf = door_leaf(-19.6, -8.9, ZF0, ZF0 + 31.0)        # stands open against the wall, clear of the jamb
    return U([dress, step, leaf]), cut, clear


# ------------------------------------------------------------------ hatches and interiors
def plank_grooves(z, skip):
    gw = fdm_pick(0.34, 0.55)
    g = [box(x - gw / 2, x + gw / 2, -IS + 0.01, IS - 0.01, z - 0.3, z + 1) for x in np.arange(-IS + 3.0, IS - 1.0, 3.0)]
    # staggered butt joints
    for k, x in enumerate(np.arange(-IS, IS - 1.0, 3.0)):
        y = -6.0 + 9.0 * ((k * 7) % 3) - 4.0
        g.append(box(x, x + 3.0, y - gw / 2, y + gw / 2, z - 0.3, z + 1))
    return [D(c, skip) for c in g]


def spear_rack(z, rng):
    """Spear rack on the back wall: a peg board with three spears standing against it."""
    y = IS
    board = box(-13.0, -3.0, y - 1.4, y + 0.1, z + 15.0, z + 17.2)
    pegs = [box(x - 0.5, x + 0.5, y - 2.6, y - 1.3, z + 15.4, z + 16.6) for x in (-12.0, -8.0, -4.0)]
    rs = config.r_haft(0.5)
    spears = []
    for x in (-10.5, -8.0, -5.5):
        top = z + 25.0 + rng.uniform(-0.8, 0.8)
        spears.append(rod((x, y - 2.0, z - 0.2), (x, y - 1.4, top), rs, 12))
        spears.append(cyl(x, y - 1.4, top - 0.1, fdm_pick(0.8, 0.9), 2.8, 12, r2=fdm_pick(0.3, 0.65)))
        spears.append(cyl(x, y - 1.95, z + 13.6, rs + 0.25, 1.0, 12))           # binding
    # a bottom rail keeps the butts in line
    rail = box(-12.0, -4.0, y - 2.8, y + 0.1, z - 0.2, z + 1.4)
    return U([board, rail] + pegs + spears)


def shield(x, z):
    """Round shield hung on the right wall (inner face x = IS)."""
    disc = cyl(0, 0, 0, 3.4, 0.8, config.seg(40)).rotate((0, -90, 0)).translate((IS + 0.05, 0, 0))
    rim = (cyl(0, 0, 0, 3.4, 1.2, config.seg(40)) - cyl(0, 0, -1, 2.8, 4, config.seg(40))).rotate((0, -90, 0)).translate((IS + 0.05, 0, 0))
    boss = Manifold.sphere(1.1, config.seg(24)).translate((IS - 0.8, 0, 0))
    return U([disc, rim, boss]).translate((0, x, z))


def ground_interior(rng):
    out = [ladder((9.0, IS - 4.6, ZF0 - 0.3), (9.0, IS - 0.5, Z1 - 1.4), 6.0, rungs=9, extend=0.0)]
    out += [barrel(-IS + 3.2, -IS + 3.2, ZF0 - 0.3, r=2.7, h=8.4), barrel(-IS + 3.0, -IS + 9.2, ZF0 - 0.3)]
    out.append(crate(6.0, rng).rotate((0, 0, 8)).translate((-IS + 4.8, IS - 4.8, ZF0 - 0.3)))
    out.append(crate(4.6, rng).rotate((0, 0, -15)).translate((-IS + 4.8, IS - 4.8, ZF0 + 5.7)))
    out.append(barrel(IS - 3.2, -IS + 3.2, ZF0 - 0.3, r=2.6, h=8.0))
    return U(out)


def level2_interior(z, rng):
    out = [ladder((-IS + 4.6, -6.0, z - 0.3), (-IS + 0.5, -6.0, Z2 - 1.4), 6.0, rungs=9, extend=0.0)]
    out.append(spear_rack(z, rng))
    out.append(shield(-1.0, z + 18.0))
    out += [barrel(IS - 3.2, -IS + 3.2, z - 0.3, r=2.6, h=8.0), barrel(IS - 8.8, -IS + 3.0, z - 0.3, r=2.4, h=7.6)]
    out.append(crate(5.4, rng).rotate((0, 0, -6)).translate((IS - 3.6, -4.5, z - 0.3)))
    return U(out)


def drop_stones(cx, cy, z, rng):
    """Heap of rounded stones kept on the roof for dropping through the machicolations."""
    out = []
    for k in range(16):
        a, r = rng.uniform(0, 2 * np.pi), rng.uniform(0, 3.6) if k > 3 else rng.uniform(0, 1.2)
        rs = rng.uniform(1.0, 1.5)
        zc = z + rs * 0.6 + (1.4 if k < 4 else 0.0) + (1.0 if k < 1 else 0.0)
        if k >= 4:
            zc = z + rs * 0.55
        out.append(Manifold.sphere(rs, config.seg(20)).scale((1.15, 1.0, 0.8))
                   .rotate((0, 0, float(rng.uniform(0, 180)))).translate((cx + r * np.cos(a), cy + r * np.sin(a), zc)))
    out.append(cyl(cx, cy, z - 0.05, 1.6, 2.2, config.seg(20), r2=1.0))     # core of the heap
    return U(out)


def cauldron(cx, cy, z):
    """Iron cauldron (for boiling water or pitch) standing on a stone fire ring."""
    ring = cyl(cx, cy, z - 0.05, 4.2, 1.4, config.seg(40)) - cyl(cx, cy, z - 1, 3.0, 4, config.seg(40))
    joints = [] if config.FDM else [box(cx - 0.17, cx + 0.17, cy - 5, cy + 5, z + 0.5, z + 2),
                                    box(cx - 5, cx + 5, cy - 0.17, cy + 0.17, z + 0.5, z + 2)]
    ring = D(ring, joints)
    logs = [cyl(0, 0, 0, 0.6, 5.0, 16).rotate((0, 90, a)).translate((cx - 2.5 * np.cos(np.radians(a)),
                                                                    cy - 2.5 * np.sin(np.radians(a)), z + 0.6))
            for a in (20, 140, 260)]
    pot = Manifold.sphere(3.0, config.seg(40)).scale((1, 1, 0.85)).translate((cx, cy, z + 3.6))
    pot = pot ^ box(cx - 5, cx + 5, cy - 5, cy + 5, z + 0.8, z + 5.4)
    rim = cyl(cx, cy, z + 5.0, 2.7, 0.8, config.seg(40))
    pot = D(U([pot, rim]), [cyl(cx, cy, z + 4.6, fdm_pick(2.1, 1.8), 3, config.seg(40))])
    legs = [cyl(cx + 1.8 * np.cos(np.radians(a)), cy + 1.8 * np.sin(np.radians(a)), z - 0.05, fdm_pick(0.6, 0.7), 1.6, 12)
            for a in (90, 210, 330)]
    ears = [box(cx + 2.4, cx + 3.4, cy - 0.5, cy + 0.5, z + 4.4, z + 5.6),
            box(cx - 3.4, cx - 2.4, cy - 0.5, cy + 0.5, z + 4.4, z + 5.6)]
    return U([ring, pot] + logs + legs + ears)


# ------------------------------------------------------------------ machicolation gallery
def corbels():
    """Corbels under the parapet: seven per side on 45-degree undersides, plus corner blocks.
    Returns (corbels, arch notches for the parapet underside)."""
    cw = 2.2
    n = 7
    span = 2 * (S - 2.0)
    g = (span - n * cw) / (n + 1)
    parts, notches = [], []
    for f in FACES:
        for k in range(n):
            u = -S + 2.0 + g + cw / 2 + k * (cw + g)
            c = Manifold.batch_hull([box(u - cw / 2, u + cw / 2, -0.01, 0.3, Z2 - OV - 1.0, Z2 - OV - 0.99),
                                     box(u - cw / 2, u + cw / 2, -OV, 0.3, Z2 - 1.0, Z2)])
            parts.append(face_xf(c, f, -S, S, -S, S))
        for k in range(n + 1):
            u = -S + 2.0 + g / 2 + k * (cw + g)
            a = Manifold.batch_hull([box(u - g / 2, u + g / 2, -OV - 1, -OV + PT + 0.5, Z2 - 0.5, Z2),
                                     box(u - 0.01, u + 0.01, -OV - 1, -OV + PT + 0.5, Z2 + g / 2, Z2 + g / 2 + 0.01)])
            notches.append(face_xf(a, f, -S, S, -S, S))
    blk = Manifold.batch_hull([box(S - 2.0, S, S - 2.0, S, Z2 - OV - 1.0, Z2 - OV - 0.99),
                               box(S - 2.0, S + OV, S - 2.0, S + OV, Z2 - 1.0, Z2)])
    parts += [blk.rotate((0, 0, 90 * k)) for k in range(4)]
    return U(parts), notches


def crenel_cuts():
    """Crenels: five per side, evenly spaced so each side ends in half-merlons that meet at the
    corners as solid corner merlons; a blind loop in the middle of each merlon."""
    A = S + OV
    zm, zt = Z2 + BREAST, Z2 + BREAST + MERLON
    cuts = []
    k = 5
    for i in range(k):
        c = -A + (i + 0.5) * 2 * A / k
        cuts.append(box(c - CW / 2, c + CW / 2, -A - 1, A + 1, zm, zt + 1))
        cuts.append(box(-A - 1, A + 1, c - CW / 2, c + CW / 2, zm, zt + 1))
    return cuts


def merlon_loops():
    A = S + OV
    w = fdm_pick(0.9, 1.0)
    zm = Z2 + BREAST
    cuts = []
    for i in range(1, 5):
        u = -A + i * 2 * A / 5
        lp = box(u - w / 2, u + w / 2, -1, 0.8, zm + 1.0, zm + MERLON - 1.0)
        cuts += [face_xf(lp, f, -A, A, -A, A) for f in FACES]
    return cuts


def parapet(rng):
    A = S + OV
    zt = Z2 + BREAST + MERLON
    ring = wall_box(A - PT, A, Z2, zt)
    cr = crenel_cuts()
    tex = []
    for i, f in enumerate(FACES):
        t = stone_texture(2 * A, Z2 + 3.6, Z2 + BREAST - 0.4 if config.FDM else zt - 0.3, rng, parity=i % 2, quoins=False,
                          proud=(0.15, 0.35), gap=_gap())
        tex.append(face_xf(t, f, -A, A, -A, A))
    tex = D(U(tex), cr)
    # carved chevron band round the foot of the parapet (resin only), with a bead course under it
    bands = [] if config.FDM else [face_xf(rune_band(-A + 0.6, A - 0.6, Z2 + 0.2, Z2 + 3.4, 0.0, pitch=2.6), f, -A, A, -A, A)
                                    for f in FACES]
    return D(U([ring, tex]), cr + ([] if config.FDM else merlon_loops()) + bands)


# ------------------------------------------------------------------ plate
def plate(rng):
    base = Manifold.batch_hull([box(-H, H, -H, H, 0, ZG - 0.6), box(-H + 0.6, H - 0.6, -H + 0.6, H - 0.6, ZG - 0.01, ZG)])
    parts = [base]
    for _ in range(110):
        x, y = rng.uniform(-H + 1.2, H - 1.2), rng.uniform(-H + 1.2, H - 1.2)
        if max(abs(x), abs(y)) < S + BAT + 0.6 or (abs(x) < 6.0 and y < -S):
            continue
        r = rng.uniform(0.45, 0.85)
        parts.append(Manifold.sphere(r, 12).scale((1.2, 1.0, 0.6)).translate((x, y, ZG - 0.1)))
    rb = np.random.default_rng(int(rng.integers(1 << 30)))
    for x, y, r in ((22.6, 22.4, 1.8), (-22.8, 22.6, 1.5), (22.8, -22.6, 1.4), (-23.0, -22.9, 1.2), (12.0, 23.4, 1.0)):
        parts.append(_plate_boulder(x, y, r, ZG, rb))
    # stepping flags up to the door
    for y, w, dx in ((-24.2, 4.6, -0.6), (-23.0, 5.2, 0.7)):
        if y < -S - BAT - 0.2:
            parts.append(Manifold.batch_hull([box(dx - w / 2, dx + w / 2, y - 0.2, y + 1.6, ZG - 0.2, ZG + 0.2),
                                              box(dx - w / 2 + 0.3, dx + w / 2 - 0.3, y + 0.1, y + 1.3, ZG + 0.45, ZG + 0.5)]))
    return U(parts)


# ------------------------------------------------------------------ pieces
def ground_piece(rng):
    body = box(-S, S, -S, S, 0, Z1)
    plinth = Manifold.batch_hull([box(-S - BAT, S + BAT, -S - BAT, S + BAT, 0, ZG + 0.6), box(-S, S, -S, S, ZG + 6.0, ZG + 6.01)])
    openings = {"front": [doorway(), slit(13.0, 15.0)],
                "right": [slit(-4.0, 16.0)],
                "back": [slit(5.0, 18.0)],
                "left": [slit(3.0, 14.0)]}
    adds, cuts = textured_faces(ZG + 6.0, Z1, rng, openings)
    interior = box(-IS, IS, -IS, IS, ZF0, Z1 + 1)
    floor = flag_joints(-IS - 0.3, IS + 0.3, -IS - 0.3, IS + 0.3, ZF0, rng, size=5.2)
    tower = D(U([body, plinth] + adds), cuts + [interior] + floor)
    tower = U([tower, lip(Z1), ground_interior(rng)])
    return U([plate(np.random.default_rng(int(rng.integers(1 << 30)))), tower])


def level2_piece(rng):
    zf = Z1 + FL
    slab = box(-S, S, -S, S, Z1, zf)
    walls = wall_box(IS, S, zf - 0.01, Z2)
    sc_p = fdm_pick(0.8, 1.2)
    course = wall_box(S - 0.1, S + sc_p, Z1, Z1 + 3.2)
    openings = {"front": [slit(-8.0, 51.0), slit(8.0, 51.0)],
                "right": [slit(9.0, 53.0)],
                "back": [slit(-4.0, 52.0), slit(-12.0, 58.0)],
                "left": [slit(-7.0, 54.0)]}
    adds, cuts = textured_faces(Z1 + 3.2, Z2, rng, openings, quoins=True)
    bands = [] if config.FDM else [face_xf(rune_band(-S - 0.5, S + 0.5, Z1 + 0.1, Z1 + 3.1, -sc_p, pitch=2.6), f, -S, S, -S, S)
                                    for f in FACES]
    hole, lid = hatch(5.0, 13.0, IS - 8.0, IS - 1.6, zf, "-y", rng)
    hole_ext = box(5.0 - 0.8, 13.0 + 0.8, IS - 8.0 - 0.8, IS - 1.6 + 0.8, 0, 200)
    floor = plank_grooves(zf, [hole_ext, box(5.0, 13.0, IS - 16.0, IS - 7.0, 0, 200)])
    cb, notches = corbels()
    par = parapet(rng)
    m = D(U([slab, walls, course] + adds), cuts + bands + [hole, groove(Z1)] + floor)
    m = U([m, lid, lip(Z2), level2_interior(zf, rng), cb, D(par, notches)])
    return m


def roof_piece(rng):
    zt = Z2 + FR
    slab = box(-S, S, -S, S, Z2, zt)
    hole, lid = hatch(-IS + 1.6, -IS + 8.0, -9.5, -2.5, zt, "+x", rng, depth=FR)
    skip = box(-IS + 0.4, -IS + 8.4 + 7.2, -10.3, -1.7, 0, 200)
    flags = flag_joints(-S + 0.6, S - 0.6, -S + 0.6, S - 0.6, zt, rng, size=5.6, skip=[skip])
    m = D(slab, [hole, groove(Z2)] + flags)
    return U([m, lid, drop_stones(10.5, 11.0, zt, rng), cauldron(11.0, -10.5, zt)])


def guard_tower(seed=175):
    """Stone Guard Tower (#175), 2x2. See the module docstring."""
    return {"ground": ground_piece(np.random.default_rng(seed)),
            "level2": level2_piece(np.random.default_rng(seed + 1)),
            "roof": roof_piece(np.random.default_rng(seed + 2))}


guard_tower.open_view = (("roof",), ("roof", "level2"))
guard_tower.open_el = 62.0

MTN_GUARD_TOWER = {
    "mtn_guard_tower": ("Stone Guard Tower", (2, 2), guard_tower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_guard_tower.py",
#  "items": [
#   {"id": "village:mtn_guard_tower", "name": "Stone Guard Tower", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_guard_tower.jpg", "function": "guard_tower",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///

"""Japan-Inspired Village (#230): Merchant Townhouse (#232, `jp_townhouse`, 1x3).

A narrow, deep town house filling a 1x3 strip, street to the front (-Y). Three parts in a row on one
packed-earth plate:

* Shop block at the street (21 x 21 mm, two storeys). Ground storey: timber frame with white plaster
  panels on a stone plinth; the right of the street front is a full-height wooden lattice of close
  vertical slats on a plank sill, the left is the entrance with a two-panel split curtain and a
  lattice transom; a small tiled pent roof runs across the front between the storeys and a sign
  board hangs beside the door. Inside: an earth-floor passage down the left side running from the
  street door to the back, and on the right a raised plank shop floor with a low counter, an abacus,
  a cash box, bolts of cloth and jars by the lattice, and a chest staircase (stepped drawers with
  pulls) climbing along the right wall. Upper storey (removable, low): plaster with a slatted
  plaster window on the street, a lattice window to the courtyard, floorboards, a hatch over the
  stair and two bedding rolls. Roof (removable): round-tile hip-and-gable (`vkit_hip.hip_roof`).
* Inner courtyard (14 x 21 mm) between tall plastered garden walls with tile copings: raked gravel,
  a stepping-stone path from the passage to the back, a stone lantern, a water basin, a small
  cloud-pruned tree and a shoe stone at the veranda.
* Living block at the back (21 x 29.6 mm, one storey): the earth passage continues down the left
  side to a kitchen stove, a water jar and a rear door; on the right, a raised tatami floor of two
  rooms divided by a partition with a lattice transom and a wide opening. The courtyard face opens
  across a plank veranda with two lattice screens slid aside. Front room: low table, cushions,
  brazier. Back room: alcove with a hanging scroll and vase, and a clothes chest. Roof (removable):
  round-tile hip-and-gable with the ridge running front to back.
* Rear yard: a well with a curb, posts, crossbeam, pulley and bucket, and a wash tub.

Four pieces: walls (plate, both ground storeys, courtyard and yard), upper, front_roof, back_roof.
Original design inspired by traditional town houses; not a copy of a specific building."""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.jp_farmhouse import _pits, _stove
from village.jp_lantern_garden import _pad, rock
from village.jp_shop import _curtain
from village.jp_teahouse import _basin, _lantern, _pent, _stone
from village.vkit import FLOOR, T, D, U, box, cyl, cyl_x, floorboards, lip_frame, on_face, prism, rod, shell
from village.vkit_fit import make_room
from village.vkit_hip import gable_outline, hip_roof
from village.vkit_masonry import lattice_screen, plaster_timber_texture, shoji_panel

W_ = 21.0                               # width of both blocks (x); eaves add OE each side
OE = 2.0
PX, PY = 12.6, 38.0                     # plate half sizes
# shop block (street side)
DF = 21.0
YF = -24.5                              # centre: walls from y -35.0 to -14.0
H1 = 39.0                               # ground storey wall height
H2 = 14.0                               # low upper storey
# living block (back)
DB = 29.6
YB = 13.8                               # centre: walls from y -1.0 to 28.6
HB = 37.0
Z_RAISED = FLOOR + 3.0                  # raised plank / tatami floors
X_EARTH = -2.5                          # earth passage to the left of this x (block-local), raised floor right
DU, DWD = -4.0, 8.0                     # street doorway: centre, width (front face u)
KU, KW = 4.9, 6.6                       # street lattice: centre, width


def _za():
    return fdm_pick(1.2, 1.8)


def _zf():
    """Base of both houses: the house floor top sits on the stone plinth 1.6 mm above the plate."""
    return _za() + 1.6 - FLOOR


# ------------------------------------------------------------------ small furnishings
def _tatami(x0, x1, y0, y1, z, mat=9.0):
    """Groove cutters for tatami seams over a raised floor top at z: rows of mats `mat` mm long across
    y, every other row split along x so the seams stagger."""
    g = fdm_pick(0.4, 0.6)
    cuts = []
    ys = np.arange(y0 + mat, y1 - 1.0, mat)
    for y in ys:
        cuts.append(box(x0 - 0.1, x1 + 0.1, y - g / 2, y + g / 2, z - 0.3, z + 1))
    edges = [y0] + list(ys) + [y1]
    for k in range(len(edges) - 1):
        xm = (x0 + x1) / 2 + (1.5 if k % 2 else -1.5)
        cuts.append(box(xm - g / 2, xm + g / 2, edges[k], edges[k + 1], z - 0.3, z + 1))
    return cuts


def _cushion(x, y, z):
    c = box(x - 2.0, x + 2.0, y - 2.0, y + 2.0, z - 0.1, z + 0.9)
    tuft = cyl(x, y, z + 0.8, 0.5, 0.4)
    return c + tuft


def _chest_stair(x0, x1, y0, y1, z0, z_top, n=5):
    """Chest staircase: n stacked drawer boxes stepping up from y0 to y1 (toward +y) against a wall,
    with drawer fronts (grooves) and round pulls on the -x side."""
    run = (y1 - y0) / n
    rise = (z_top - z0) / n
    parts, cuts = [], []
    g = fdm_pick(0.34, 0.6)
    for k in range(n):
        ya = y0 + k * run
        zt = z0 + (k + 1) * rise
        parts.append(box(x0, x1, ya, y1, z0 - 0.1, zt))
        # one drawer per step on the -x face, a groove round it and a pull
        cuts.append(box(x0 - 0.1, x0 + 0.3, ya + 0.4, ya + run - 0.4, zt - rise + 0.6, zt - rise + 0.6 + g))
        cuts.append(box(x0 - 0.1, x0 + 0.3, ya + 0.4, ya + run - 0.4, zt - 0.6 - g, zt - 0.6))
        pull = Manifold.cylinder(0.6, fdm_pick(0.45, 0.6), fdm_pick(0.45, 0.6), config.seg(20)).rotate((0, -90, 0))
        parts.append(pull.translate((x0 + 0.05, ya + run / 2, zt - rise / 2)))
    return D(U(parts[:n]), cuts) + U(parts[n:])


def _plaster_slats(u, z0, w, h):
    """Face-local slatted plaster window: thick vertical plaster bars set in the wall opening."""
    bw = fdm_min(1.0, 1.2)
    pitch = fdm_pick(2.0, 2.4)
    bars = [box(x - bw / 2, x + bw / 2, 0.3, T - 0.3, z0 - 0.1, z0 + h + 0.1)
            for x in np.arange(u - w / 2 + pitch / 2 + 0.3, u + w / 2 - 0.3, pitch)]
    fr = fdm_min(0.8, 1.2)
    frame = box(u - w / 2 - fr, u + w / 2 + fr, -fdm_min(0.6, 1.0), 0.05, z0 - fr, z0 + h + fr) - \
        box(u - w / 2, u + w / 2, -1, 1, z0, z0 + h)
    return U(bars + [frame])


def _street_lattice(u, z0, w, h):
    """Face-local wooden street lattice: close vertical slats (alternating long and short heads)
    across the opening, two rails behind, and a plank sill."""
    bw = fdm_min(0.7, 1.0)
    pitch = fdm_pick(1.5, 2.1)
    slats = []
    for i, x in enumerate(np.arange(u - w / 2 + pitch / 2, u + w / 2, pitch)):
        top = z0 + h + 0.1 if i % 2 == 0 else z0 + h - 2.0
        slats.append(box(x - bw / 2, x + bw / 2, -0.5, T * 0.3 + 0.05, z0 - 0.1, top))
    rails = [box(u - w / 2 - 0.1, u + w / 2 + 0.1, T * 0.3, T * 0.3 + fdm_min(0.8, 1.1), z - bw / 2, z + bw / 2)
             for z in (z0 + h * 0.3, z0 + h - 2.0 - bw / 2)]
    sill = box(u - w / 2 - 0.8, u + w / 2 + 0.8, -1.2, T, z0 - 1.4, z0)
    return U(slats + rails + [sill])


def _sign(u, z, st=None):
    """Face-local hanging sign board on a bracket arm, standing out from the wall face."""
    st = st or fdm_min(1.0, 1.2)
    arm = box(u - 0.5, u + 0.5, -2.2, 0.05, z + 7.0, z + 7.0 + fdm_min(0.9, 1.1))
    board = box(u - st / 2, u + st / 2, -2.0, -0.3, z, z + 6.6)
    face = board
    marks = [box(u - st / 2 - 0.25, u + st / 2 + 0.25, -1.5, -0.8, z + 1.2 + 1.8 * k, z + 2.2 + 1.8 * k) for k in range(3)]
    hang = box(u - 0.4, u + 0.4, -1.4, -0.9, z + 6.5, z + 7.1)
    return U([arm, face, hang] + marks)


def _coping(x0, x1, y0, y1, z):
    """Small tiled coping along the top of a garden wall running along y: a ridge prism with 45-degree
    undersides overhanging 0.8 mm each side, with tile grooves across it."""
    cx, hw = (x0 + x1) / 2, (x1 - x0) / 2 + 0.8
    e = fdm_pick(0.4, 1.0)
    prof = [(cx - hw + 0.8, z - 0.8), (cx - hw, z), (cx - hw, z + e), (cx, z + e + 1.2), (cx + hw, z + e),
            (cx + hw, z), (cx + hw - 0.8, z - 0.8)]
    A = np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float)        # (a, b, e) -> (a, e, b): profile in (x, z), extruded along y
    cop = prism(prof, y0, y1, A=A)
    g = fdm_pick(0.34, 0.6)
    grooves = [box(cx - hw - 1, cx + hw + 1, y - g / 2, y + g / 2, z + e + 0.2, z + 4) for y in np.arange(y0 + 1.6, y1 - 0.8, 1.6)]
    return D(cop, grooves)


def _tree(x, y, z, rng):
    """Small cloud-pruned courtyard tree: a leaning trunk on a root flare with two branch pads and a crown."""
    pts = [np.array([x + 1.2 * np.sin(2.6 * f) + 1.0 * f, y - 0.8 * f, z - 0.3 + 19.0 * f]) for f in np.linspace(0, 1, 7)]
    rad = [1.2 - 0.5 * f for f in np.linspace(0, 1, 7)]
    parts = [cyl(x, y, z - 0.3, 2.0, 0.9, 20, r2=1.2)]
    for i in range(6):
        parts.append(rod(pts[i], pts[i + 1], rad[i], seg=12))
        parts.append(Manifold.sphere(rad[i + 1], 12).translate(tuple(pts[i + 1])))
    for i, (dx, dy, dz), (rx, ry, h) in ((3, (-3.2, 1.0, 1.6), (3.0, 2.4, 1.5)), (4, (3.0, 1.2, 1.8), (2.8, 2.2, 1.4))):
        a = pts[i]
        b = a + np.array([dx, dy, dz])
        parts.append(rod(a, b, rad[i] * 0.6, seg=10))
        parts.append(_pad(b[0], b[1], b[2] - 0.2, rx, ry, h, rng))
    top = pts[-1]
    parts.append(_pad(top[0], top[1], top[2] - 0.4, 3.4, 2.8, 1.8, rng))
    return U(parts)


def _well(x, y, za):
    """Well: stone curb with a hollow and water, two posts, a crossbeam, a pulley wheel and a bucket
    standing on the curb."""
    curb = cyl(x, y, 0, 3.0, za + 5.0, config.seg(40))
    curb = D(curb, [cyl(x, y, za + 1.5, fdm_pick(2.0, 1.6), 6.0, config.seg(40))])
    g = fdm_pick(0.34, 0.6)
    curb = D(curb, [cyl(x, y, za + z, 3.4, g, config.seg(40)) - cyl(x, y, za + z - 1, 2.8, 3, config.seg(40))
                    for z in (1.6, 3.3)])
    water = cyl(x, y, za + 1.4, fdm_pick(2.05, 1.65), 0.6, config.seg(40))
    pw = fdm_min(1.0, 1.2)
    posts = [box(x + s * 3.0 - pw / 2, x + s * 3.0 + pw / 2, y - pw / 2, y + pw / 2, za - 0.2, za + 15.0) for s in (-1, 1)]
    beam = box(x - 3.8, x + 3.8, y - pw / 2, y + pw / 2, za + 14.0, za + 15.6)
    wheel = Manifold.cylinder(fdm_min(0.8, 1.0), 1.3, 1.3, config.seg(24)).rotate((0, 90, 0)).translate((x - 0.4, y, za + 12.6))
    groove = Manifold.cylinder(fdm_pick(0.3, 0.4), 1.6, 1.6, config.seg(24)).rotate((0, 90, 0)) - \
        Manifold.cylinder(1.0, 1.0, 1.0, config.seg(24)).rotate((0, 90, 0)).translate((-0.3, 0, 0))
    wheel = wheel - groove.translate((x - 0.15, y, za + 12.6))
    hh = fdm_pick(0.3, 0.5)
    hanger = box(x - hh, x + hh, y - hh, y + hh, za + 13.4, za + 14.1)
    rope = cyl(x + 1.0, y, za + 6.0, config.r_haft(0.3), 6.7, 8)
    bucket = cyl(x + 1.0, y + 1.1, za + 4.9, 0.9, 1.8, 20, r2=1.1)
    if not config.FDM:
        bucket = bucket - cyl(x + 1.0, y + 1.1, za + 5.6, 0.6, 2, 16)
    rope2 = rod((x + 1.0, y, za + 6.1), (x + 1.0, y + 1.1, za + 6.6), config.r_haft(0.3), 8)
    return U([curb, water, beam, wheel, hanger, rope, bucket, rope2] + posts)


def _tub(x, y, za):
    t = cyl(x, y, za - 0.1, 2.2, 2.4, config.seg(32)) - cyl(x, y, za + 0.8, fdm_pick(1.6, 1.1), 3, config.seg(32))
    hoops = [cyl(x, y, za + z, 2.45, fdm_min(0.6, 1.0), config.seg(32)) - cyl(x, y, za + z - 1, 2.1, 3, config.seg(32))
             for z in (0.4, 1.6)]
    board = box(x - 0.6, x + 0.6, y - 2.0, y + 2.6, za + 2.2, za + 2.2 + fdm_min(0.8, 1.0))
    return U([t, board] + hoops)


# ------------------------------------------------------------------ shop block (street)
def _shop_interior(rng):
    ix, iy = W_ / 2 - T, DF / 2 - T
    raised = box(X_EARTH, ix + 0.01, -iy - 0.01, iy + 0.01, FLOOR - 0.1, Z_RAISED)
    g = fdm_pick(0.34, 0.6)
    raised = D(raised, [box(X_EARTH - 1, ix + 1, y - g / 2, y + g / 2, Z_RAISED - 0.3, Z_RAISED + 1)
                        for y in np.arange(-iy + 2.6, iy, 2.6)])
    edge = box(X_EARTH - 0.6, X_EARTH + 0.8, -iy - 0.01, iy + 0.01, FLOOR - 0.1, Z_RAISED + 0.2)   # edge beam
    step = box(X_EARTH - 2.4, X_EARTH, -3.0, 2.0, FLOOR - 0.1, FLOOR + 1.6)                  # shoe stone
    # counter and goods facing the lattice
    counter = box(X_EARTH + 1.5, X_EARTH + 3.5, -iy + 3.0, -iy + 9.0, Z_RAISED - 0.1, Z_RAISED + 5.5)
    abacus = box(X_EARTH + 1.8, X_EARTH + 3.2, -iy + 4.0, -iy + 7.5, Z_RAISED + 5.4, Z_RAISED + 6.0)
    beads = [box(X_EARTH + 1.9 + 0.35 * k, X_EARTH + 2.1 + 0.35 * k, -iy + 4.2, -iy + 7.3, Z_RAISED + 5.9, Z_RAISED + 6.35)
             for k in range(4)] if not config.FDM else []
    cash = box(X_EARTH + 4.5, X_EARTH + 7.5, -iy + 6.0, -iy + 8.5, Z_RAISED - 0.1, Z_RAISED + 2.4)
    lid = box(X_EARTH + 4.3, X_EARTH + 7.7, -iy + 5.8, -iy + 8.7, Z_RAISED + 2.3, Z_RAISED + 2.9)
    goods = []
    for k, x in enumerate(np.linspace(X_EARTH + 5.0, ix - 1.4, 3)):
        goods.append(cyl(x, -iy + 1.6, Z_RAISED - 0.05, 1.1, 2.6, 18, r2=0.8) + cyl(x, -iy + 1.6, Z_RAISED + 2.5, 0.9, 0.5, 14))
    bolts = [Manifold.cylinder(4.0, 1.1, 1.1, 18).rotate((-90, 0, 0)).translate((ix - 1.2 - 2.3 * k, -iy + 3.0, Z_RAISED + 1.0))
             for k in range(2)]
    # chest staircase along the right wall, climbing toward the back
    stair = _chest_stair(ix - 4.6, ix + 0.01, -1.0, iy + 0.01, Z_RAISED, H1 - 1.0, n=6)
    return U([raised, edge, step, counter, abacus, cash, lid, stair] + beads + goods + bolts)


def _shop_ground(rng):
    w, d = W_, DF
    body = shell(w, d, H1, floor=FLOOR)
    door = box(DU - DWD / 2, DU + DWD / 2, -0.1, T + 0.1, FLOOR, FLOOR + 30.5)
    lat = box(KU - KW / 2, KU + KW / 2, -0.1, T + 0.1, FLOOR + 3.0, FLOOR + 27.0)
    transom = box(DU - DWD / 2 + 0.6, DU + DWD / 2 - 0.6, -0.1, T + 0.1, FLOOR + 32.0, H1 - 1.2)
    back_door = box(0.2, 8.0, -0.1, T + 0.1, FLOOR, FLOOR + 30.5)          # back face u: world x -8.0 .. -0.2
    back_win = box(-7.4, -2.2, -0.1, T + 0.1, Z_RAISED + 12.0, Z_RAISED + 20.0)
    cuts = {"front": [door, lat, transom], "back": [back_door, back_win], "left": [], "right": []}
    adds = []
    for face in ("front", "right", "back", "left"):
        L = w if face in ("front", "back") else d
        texcuts = [c for c in cuts[face] if c is not transom]
        adds.append(on_face(plaster_timber_texture(L, FLOOR, H1, cuts=texcuts, post_pitch=7.0, tie=0.62), face, w, d))
        for c in cuts[face]:
            body = body - on_face(c, face, w, d)
    # street front: lattice, lintel and posts, transom lattice, split curtain, sign, pent roof
    bw = fdm_pick(1.6, 1.8)
    front = [_street_lattice(KU, FLOOR + 3.0, KW, 24.0),
             box(DU - DWD / 2 - 0.8, DU + DWD / 2 + 0.8, -0.8, T, FLOOR + 30.5, FLOOR + 32.0),
             lattice_screen(DU, FLOOR + 32.0, DWD - 1.2, H1 - 1.2 - FLOOR - 32.0)]
    for u in (DU - DWD / 2 - bw / 2, DU + DWD / 2 + bw / 2):
        front.append(box(u - bw / 2, u + bw / 2, -0.8, T, FLOOR, FLOOR + 30.6))
    front.append(_curtain(DU - DWD / 2 + 0.3, DU + DWD / 2 - 0.3, FLOOR + 29.0, drop=9.0, panels=2))
    front.append(_sign(DU + DWD / 2 + bw + 0.6, FLOOR + 17.0))
    front.append(_pent(-w / 2 + 0.4, w / 2 - 0.4, H1 - 0.3, out=2.0, drop=1.2))
    adds.append(on_face(U(front), "front", w, d))
    # courtyard face: lattice window into the shop room; a plank door slid open on the passage
    adds.append(on_face(lattice_screen(-4.8, Z_RAISED + 12.0, 5.2, 8.0), "back", w, d))
    adds.append(on_face(_plank_slid(-8.8, -1.0, FLOOR + 0.2, FLOOR + 30.4), "back", w, d))
    body = U([body] + adds)
    body = D(body, [box(X_EARTH, w / 2 - T, -d / 2 + T, d / 2 - T, FLOOR - 0.3, FLOOR + 0.1)])
    body = body - _pits(-w / 2 + T, X_EARTH - 0.6, -d / 2 + T, d / 2 - T, FLOOR, rng, density=0.3)
    return U([body, _shop_interior(rng)])


def _plank_slid(x0, x1, z0, z1):
    """Face-local plank door slid aside over the plastered wall (with its rail running back over the
    opening), standing in front of the wall at the far left of the face."""
    y0 = fdm_pick(-1.0, -1.3)
    panel = box(x0, x1, y0, 0.05, z0, z1)
    g = fdm_pick(0.34, 0.6)
    grooves = [box(x - g / 2, x + g / 2, y0 - 0.1, y0 + 0.3, z0 - 0.1, z1 + 0.1) for x in np.arange(x0 + 2.2, x1 - 1.0, 2.2)]
    battens = [box(x0 + 0.5, x1 - 0.5, y0 - 0.5, y0 + 0.1, z, z + fdm_min(1.0, 1.2)) for z in (z0 + 5.0, z1 - 6.0)]
    rail = box(x0, x1 + 9.0, y0 - 0.6, 0.05, z1 - 0.1, z1 + 1.6)
    return U([D(panel, grooves)] + battens + [rail])


def _shop_upper():
    w, d = W_, DF
    up = shell(w, d, H2, floor=FLOOR)
    fw = box(-6.0, 6.0, -0.1, T + 0.1, FLOOR + 3.0, FLOOR + 9.5)
    bwin = box(-3.5, 3.5, -0.1, T + 0.1, FLOOR + 3.5, FLOOR + 9.5)
    adds = []
    for face, cs in (("front", [fw]), ("back", [bwin]), ("left", []), ("right", [])):
        L = w if face in ("front", "back") else d
        adds.append(on_face(plaster_timber_texture(L, 0.0, H2, cuts=cs, post_pitch=10.5, tie=0.85), face, w, d))
        for c in cs:
            up = up - on_face(c, face, w, d)
    adds.append(on_face(_plaster_slats(0.0, FLOOR + 3.0, 12.0, 6.5), "front", w, d))
    adds.append(on_face(lattice_screen(0.0, FLOOR + 3.5, 7.0, 6.0), "back", w, d))
    up = U([up] + adds)
    up = D(up, [floorboards(w, d, FLOOR)])
    ix, iy = w / 2 - T, d / 2 - T
    # hatch over the chest staircase, kept clear of the locating lip
    hx0, hx1, hy0, hy1 = ix - 6.0, ix - 2.3, iy - 6.0, iy - 2.3
    up = up - box(hx0, hx1, hy0, hy1, -1, FLOOR + 0.5)
    fr = fdm_min(0.8, 1.0)
    hatch_rim = box(hx0 - fr, hx1 + fr, hy0 - fr, hy1 + fr, FLOOR - 0.1, FLOOR + 0.6) - box(hx0, hx1, hy0, hy1, -1, 5)
    rolls = [cyl_x(-iy + 2.2 + 3.4 * k, FLOOR + 1.6, 1.8, -ix + 0.5, -ix + 10.0, config.seg(40)) for k in range(2)]
    ties = [cyl_x(-iy + 2.2 + 3.4 * k, FLOOR + 1.6, 2.0, x - 0.4, x + 0.4, config.seg(40)) for k in range(2) for x in (-ix + 2.6, -ix + 7.8)]
    # paper floor lamp: a square frame with recessed paper panes, on a base, and a lid
    lamp = box(-2.5, 0.5, iy - 3.5, iy - 0.5, FLOOR - 0.1, FLOOR + 4.5)
    dep, pw = fdm_pick(0.4, 0.5), fdm_pick(0.8, 0.5)
    lamp = D(lamp, [box(-1.0 - pw, -1.0 + pw, iy - 3.6, iy - 3.5 + dep, FLOOR + 1.0, FLOOR + 4.0),
                    box(-2.6, -2.5 + dep, iy - 2.0 - pw, iy - 2.0 + pw, FLOOR + 1.0, FLOOR + 4.0),
                    box(0.5 - dep, 0.6, iy - 2.0 - pw, iy - 2.0 + pw, FLOOR + 1.0, FLOOR + 4.0)])
    lamp = lamp + box(-2.8, 0.8, iy - 3.8, iy - 0.3, FLOOR + 4.4, FLOOR + 4.4 + fdm_min(0.6, 1.0))
    lip = lip_frame(w, d, 0.01, 2.5)
    return U([up, hatch_rim, lamp, lip] + rolls + ties)


def _hipgable_roof(w, d, hw, seed, gable, lift, ridge_rise):
    rng = np.random.default_rng(seed)
    roof, info = hip_roof(w, d, hw, rng, kind="tile", gable=gable, oe=OE, s0=0.5, s1=1.4, p=1.6,
                          lift=lift, ridge_rise=ridge_rise)
    Xg, B = info["gable_x"], info["B"]
    outline = gable_outline(info)
    zg = outline[0][1]
    tri = [(float(np.sign(y)) * max(0.0, abs(y) - 1.0), z - 1.0) for y, z in outline]
    gw = fdm_pick(0.34, 0.6)
    cuts = []
    for s in (-1, 1):
        xo = s * Xg
        gp = prism(tri, xo - 1.0, xo + 1.0)
        for y in np.arange(-B + 2.2, B - 1.0, 2.2):
            gx0, gx1 = sorted((xo, xo - s * 0.3))
            cuts.append(box(gx0 - 0.01, gx1 + 0.01, y - gw / 2, y + gw / 2, zg - 1, zg + 40) ^ gp)
    return D(roof, cuts)


# ------------------------------------------------------------------ living block (back)
def _living_interior(rng):
    ix, iy = W_ / 2 - T, DB / 2 - T
    xr0 = X_EARTH
    raised = box(xr0, ix + 0.01, -iy - 0.01, iy + 0.01, FLOOR - 0.1, Z_RAISED)
    raised = D(raised, _tatami(xr0 + 0.8, ix, -iy, iy, Z_RAISED))
    edge = box(xr0 - 0.6, xr0 + 0.8, -iy - 0.01, iy + 0.01, FLOOR - 0.1, Z_RAISED + 0.2)
    steps = [box(xr0 - 2.4, xr0, y - 2.5, y + 2.5, FLOOR - 0.1, FLOOR + 1.6) for y in (-iy + 4.0, 3.5)]
    # partition between the two rooms: posts, a wide opening, a lattice transom and a head beam
    yp = 1.0
    pt = fdm_min(1.2, 1.4)
    part = box(xr0 + 0.8, ix + 0.01, yp - pt / 2, yp + pt / 2, Z_RAISED - 0.1, HB)
    op = box(xr0 + 2.4, ix - 1.6, yp - 2, yp + 2, Z_RAISED, Z_RAISED + 25.0)
    tr = box(xr0 + 2.4, ix - 1.6, yp - 2, yp + 2, Z_RAISED + 27.0, HB - 2.2)
    part = D(part, [op, tr])
    bw = fdm_min(0.6, 1.0)
    tt = fdm_pick(0.3, 0.5)
    trl = [box(x - bw / 2, x + bw / 2, yp - tt, yp + tt, Z_RAISED + 26.9, HB - 2.1)
           for x in np.arange(xr0 + 3.6, ix - 2.0, 1.8)]
    trl.append(box(xr0 + 2.3, ix - 1.5, yp - tt, yp + tt, (Z_RAISED + 27.0 + HB - 2.2) / 2 - bw / 2, (Z_RAISED + 27.0 + HB - 2.2) / 2 + bw / 2))
    # front room: low table, two cushions, a brazier
    tx, ty = (xr0 + ix) / 2 + 0.5, -iy + 7.0
    table = box(tx - 3.0, tx + 3.0, ty - 2.2, ty + 2.2, Z_RAISED + 2.6, Z_RAISED + 2.6 + fdm_pick(1.0, 1.3))
    lg = fdm_pick(0.5, 0.65)
    legs = [box(tx + sx * 2.4 - lg, tx + sx * 2.4 + lg, ty + sy * 1.6 - lg, ty + sy * 1.6 + lg, Z_RAISED - 0.1, Z_RAISED + 2.7)
            for sx in (-1, 1) for sy in (-1, 1)]
    cushions = [_cushion(tx, ty - 4.6, Z_RAISED), _cushion(tx, ty + 4.6, Z_RAISED)]
    bx, by = ix - 2.2, -2.6
    bi = fdm_pick(1.4, 1.0)
    brazier = cyl(bx, by, Z_RAISED - 0.1, 1.8, 3.2, config.seg(32), r2=2.0) - cyl(bx, by, Z_RAISED + 2.2, bi, 2, config.seg(32))
    ash = cyl(bx, by, Z_RAISED + 2.0, bi + 0.05, 0.5, config.seg(32))
    kettle = Manifold.sphere(1.0, config.seg(24)).scale((1.1, 1.1, 0.9)).translate((bx, by, Z_RAISED + 3.0))
    # back room: alcove (dais, post, scroll, vase) and a clothes chest
    ay0 = iy - 4.6
    ax0 = xr0 + 6.0
    dais = box(ax0, ix + 0.01, ay0, iy + 0.01, Z_RAISED - 0.1, Z_RAISED + 1.6)
    dbeam = box(ax0 - 0.3, ix + 0.01, ay0 - 0.3, ay0 + fdm_min(1.0, 1.2), Z_RAISED, Z_RAISED + 1.9)
    apost = box(ax0 - 0.4, ax0 + 1.2, ay0 - 0.4, iy + 0.01, Z_RAISED - 0.1, HB)
    st = fdm_min(0.6, 1.0)
    scx = (ax0 + 1.2 + ix) / 2
    scroll = box(scx - 1.8, scx + 1.8, iy - st, iy + 0.01, Z_RAISED + 6.0, Z_RAISED + 21.0)
    rr = fdm_min(0.6, 0.8)
    rollers = [cyl_x(iy - rr, z, rr, scx - 2.3, scx + 2.3) for z in (Z_RAISED + 6.0, Z_RAISED + 21.0)]
    vase = cyl(scx, ay0 + 2.0, Z_RAISED + 1.5, 1.0, 2.8, 20, r2=0.6) + cyl(scx, ay0 + 2.0, Z_RAISED + 4.2, 0.7, 0.7, 16)
    stem = rod((scx, ay0 + 2.0, Z_RAISED + 4.6), (scx - 0.6, ay0 + 1.6, Z_RAISED + 7.6), config.r_haft(0.45))
    chest = box(xr0 + 0.9, xr0 + 5.0, iy - 6.5, iy + 0.01, Z_RAISED - 0.1, Z_RAISED + 7.0)
    pulls = [Manifold.cylinder(0.6, 0.55, 0.55, config.seg(20)).rotate((0, 90, 0)).translate((xr0 + 5.0 - 0.05, y, z))
             for y in (iy - 4.8, iy - 1.8) for z in (Z_RAISED + 2.0, Z_RAISED + 5.0)]
    # earth passage: stove, water jar, shelf with pots on the left wall
    stove = _stove(-ix - 0.01, -ix + 4.6, 5.0, 11.5, FLOOR, 5.0, rng)
    jar = cyl(-ix + 2.4, -2.0, FLOOR - 0.1, 2.0, 5.0, config.seg(32), r2=1.6)
    jar = jar + cyl(-ix + 2.4, -2.0, FLOOR + 4.9, 1.8, fdm_min(0.6, 1.0), config.seg(32))            # wooden lid
    jar = jar + box(-ix + 2.0, -ix + 2.8, -3.0, -1.0, FLOOR + 4.8, FLOOR + 5.6 + fdm_pick(0.3, 0.6))   # lid handle
    pt2 = fdm_min(1.0, 1.2)
    shelf = box(-ix - 0.01, -ix + 2.4, -8.0, 3.0, FLOOR + 15.0 - pt2, FLOOR + 15.0)
    brk = [box(-ix - 0.01, -ix + 2.0, y - 0.5, y + 0.5, FLOOR + 12.6, FLOOR + 15.0 - pt2 + 0.05) for y in (-7.2, 2.2)]
    pots = [cyl(-ix + 1.2, y, FLOOR + 14.95, 0.9, 1.6, 16, r2=0.7) for y in (-6.0, -3.4, -0.8, 1.6)]
    return U([raised, edge, part, table, brazier, ash, kettle, dais, dbeam, apost, scroll, vase, stem, chest,
              stove, jar, shelf] + steps + trl + legs + cushions + rollers + pulls + brk + pots)


def _living(rng):
    w, d = W_, DB
    body = shell(w, d, HB, floor=FLOOR)
    zt = Z_RAISED + 30.5
    front_op = box(-7.0, 8.1, -0.1, T + 0.1, FLOOR, zt)                      # passage and room both open to the courtyard
    rear_door = box(1.4, 8.0, -0.1, T + 0.1, FLOOR, FLOOR + 30.5)          # back face u: world x -8.0 .. -1.4
    rear_win = box(-7.0, -2.0, -0.1, T + 0.1, Z_RAISED + 13.0, Z_RAISED + 20.0)
    side_win = box(-5.3, -2.1, -0.1, T + 0.1, Z_RAISED + 19.0, Z_RAISED + 26.0)    # right face, high, between two posts
    cuts = {"front": [front_op], "back": [rear_door, rear_win], "right": [side_win], "left": []}
    adds = []
    for face in ("front", "right", "back", "left"):
        L = w if face in ("front", "back") else d
        adds.append(on_face(plaster_timber_texture(L, FLOOR, HB, cuts=cuts[face], post_pitch=7.5, tie=0.64), face, w, d))
        for c in cuts[face]:
            body = body - on_face(c, face, w, d)
    bw = fdm_pick(1.6, 1.8)
    # courtyard face: lintel, a post between passage and room, two lattice screens slid to the sides
    front = [box(-7.8, 8.9, -0.8, T, zt, zt + 1.6),
             box(X_EARTH - bw / 2, X_EARTH + bw / 2, -0.8, T, FLOOR, zt + 0.1),
             shoji_panel(3.0, 8.6, Z_RAISED + 0.2, zt - 0.2, rail=0.5),
             shoji_panel(X_EARTH + bw / 2 + 0.1, X_EARTH + bw / 2 + 5.0, Z_RAISED + 0.2, zt - 0.2, rail=0.5)]
    adds.append(on_face(U(front), "front", w, d))
    adds.append(on_face(lattice_screen(-4.5, Z_RAISED + 13.0, 5.0, 7.0), "back", w, d))
    adds.append(on_face(lattice_screen(-3.7, Z_RAISED + 19.0, 3.2, 7.0), "right", w, d))
    adds.append(on_face(_plank_slid(-8.8, -1.6, FLOOR + 0.2, FLOOR + 30.4), "back", w, d))
    body = U([body] + adds)
    body = body - _pits(-w / 2 + T, X_EARTH - 0.6, -d / 2 + T, d / 2 - T, FLOOR, rng, density=0.3)
    return U([body, _living_interior(rng)])


# ------------------------------------------------------------------ plate, courtyard and assembly
def _walls(rng):
    za = _za()
    zf = _zf()
    zt = za + 1.6                                              # plinth top = house floor top
    plate = box(-PX, PX, -PY, PY, 0, za)
    # street gutter: a stone kerb strip with a drain channel along the front edge
    kerb = box(-PX, PX, -PY, -35.3, 0, za + 0.8)
    chan = box(-PX - 1, PX + 1, -36.9, -36.1, za - 0.2, za + 1.0)
    joints = [box(x - 0.2, x + 0.2, -PY - 1, -35.5, za + 0.5, za + 1) for x in np.arange(-PX + 4.2, PX, 4.2)]
    kerb = D(kerb, [chan] + joints)
    # courtyard and yard ground: raked gravel between the blocks, packed earth behind
    yc0, yc1 = YF + DF / 2, YB - DB / 2
    rp, rw, rd = fdm_pick(1.6, 2.4), fdm_pick(0.6, 1.0), fdm_pick(0.4, 0.5)
    rakes = U([box(-W_ / 2 + T, W_ / 2 - T, y - rw / 2, y + rw / 2, za - rd, za + 1)
               for y in np.arange(yc0 + 1.6, yc1 - 0.8, rp)])
    path_keep = box(-W_ / 2 + T - 0.1, -1.8, yc0 - 1, yc1 + 1, -1, 5)
    plate = D(plate, [rakes - path_keep])
    yard0 = YB + DB / 2
    plate = plate - _pits(-PX + 0.5, PX - 0.5, yard0 + 0.5, PY - 0.5, za, rng, density=0.25)
    plate = plate - _pits(-W_ / 2 + T, -2.0, yc0 + 0.5, yc1 - 0.5, za, rng, density=0.25)
    plinths = [box(-W_ / 2 - 0.5, W_ / 2 + 0.5, y - dd / 2 - 0.5, y + dd / 2 + 0.5, 0.4, zt) for y, dd in ((YF, DF), (YB, DB))]
    # tall plastered garden walls along both sides of the courtyard, with tile copings
    hwall = za + 12.0
    gwalls = []
    for s in (-1, 1):
        x0, x1 = (W_ / 2 - T, W_ / 2) if s > 0 else (-W_ / 2, -W_ / 2 + T)
        gw = box(x0, x1, yc0 - 0.5, yc1 + 0.5, 0, hwall)
        L = yc1 - yc0
        tex = plaster_timber_texture(L, za, hwall - 0.4, post_pitch=7.0, tie=0.5, ends=False)
        tex = tex.rotate((0, 0, -90 if s < 0 else 90)).translate((s * W_ / 2, (yc0 + yc1) / 2, 0))
        cop = _coping(x0, x1, yc0 - 0.5, yc1 + 0.5, hwall)
        gwalls += [gw, cop, tex]
    # courtyard: stepping stones from the passage door to the back block, lantern, basin, tree, shoe stone
    stones = [_stone(-5.2 + 0.6 * ((k % 2) * 2 - 1), yc0 + 1.8 + 2.6 * k, 1.8, 1.5, za + 0.9, rng) for k in range(5)]
    lantern = _lantern(5.6, yc0 + 3.6).translate((0, 0, za - 0.2))
    basin = _basin(0.0, 0.0).scale((0.8, 0.8, 0.8)).translate((-0.6, yc1 - 6.2, za - 0.2))
    tree = _tree(4.2, yc0 + 8.4, za, rng)
    moss = [rock(7.2, yc0 + 7.0, za, 1.4, 1.1, 1.4, rng), rock(1.2, yc0 + 3.0, za, 1.2, 1.0, 1.1, rng)]
    veranda_y0 = yc1 - 3.2
    xv0 = X_EARTH + 1.0
    deck = box(xv0, W_ / 2 - T, veranda_y0, yc1 + 0.1, 0, zt + 3.0)
    g = fdm_pick(0.34, 0.6)
    deck = D(deck, [box(x - g / 2, x + g / 2, veranda_y0 - 1, yc1 - 0.2, zt + 2.7, zt + 4) for x in np.arange(xv0 + 2.2, W_ / 2 - T, 2.2)])
    nosing = box(xv0, W_ / 2 - T, veranda_y0 - 0.4, veranda_y0 + 1.0, zt + 1.6, zt + 3.0)
    shoe = box(1.2, 5.6, veranda_y0 - 2.6, veranda_y0 + 0.1, 0, zt + 1.0)
    # rear yard: well and wash tub
    well = _well(-5.0, yard0 + 5.0, za)
    tub = _tub(5.6, yard0 + 4.6, za)
    yard_stone = box(-7.0, -1.8, yard0 - 0.1, yard0 + 1.6, 0, za + 1.2)
    shop = _shop_ground(rng).translate((0, YF, zf))
    living = _living(rng).translate((0, YB, zf))
    return U([plate, kerb, shop, living, lantern, basin, tree, deck, nosing, shoe, well, tub, yard_stone]
             + plinths + gwalls + stones + moss)


@make_room(("walls", "upper"), ("walls", "back_roof"))
def jp_townhouse(seed=232):
    rng = np.random.default_rng(seed)
    zf = _zf()
    walls_ = _walls(rng)
    upper = _shop_upper().translate((0, YF, zf + H1))
    front_roof = _hipgable_roof(W_, DF, H2, seed + 1, gable=8.0, lift=1.0, ridge_rise=1.4).translate((0, YF, zf + H1))
    back_roof = _hipgable_roof(DB, W_, HB, seed + 2, gable=6.0, lift=1.0, ridge_rise=1.4) \
        .rotate((0, 0, 90)).translate((0, YB, zf))
    return {"walls": walls_, "upper": upper, "front_roof": front_roof, "back_roof": back_roof}


jp_townhouse.open_view = (("front_roof", "back_roof"), ("front_roof", "back_roof", "upper"))
jp_townhouse.open_el = 68.0

JP_TOWNHOUSE = {
    "jp_townhouse": ("Merchant Townhouse", (1, 3), jp_townhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_townhouse.py",
#  "items": [
#   {"id": "village:jp_townhouse", "name": "Merchant Townhouse", "kind": "building", "grid_w": 1, "grid_h": 3, "preview": "dnd-minis/previews/village/jp_townhouse.jpg", "function": "jp_townhouse",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///

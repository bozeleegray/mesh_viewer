"""Mountain Stone Town Terrace Farm Storehouse (#180, set #167, `mtn_terrace_store`, 2x2).
Builder returns {piece_name: Manifold} in assembled position and is registered in buildings.BUILDINGS.

Three farm terraces climb from front to back behind two dry-stone retaining walls (6 mm each).
The store hut stands on the top terrace; stone stairs connect the terraces, one rising to the hut
door. Planted rows: turnips on the bottom terrace, barley on the middle, cabbages on the top.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.mountain import _stone, drystone_texture, drystone_walls, rune_band, slate_roof
from village.vkit import FLOOR, G, T, D, U, _planks, box, cyl, floor_flags, on_face, prism, rod

HALF = G - 0.8                 # base plate half-size (49.2 mm plate)
XS, YB = 23.8, 23.6            # terrace blocks: side faces at +-XS, back face at YB (texture stays in the footprint)
ZA, ZB, ZC = 2.5, 8.5, 14.5    # terrace levels: bottom (front), middle, top (back)
Y1, Y2 = -10.0, 2.0            # retaining wall faces: bottom/middle and middle/top
HW, HD, HH = 26.0, 18.0, 37.0  # store hut: width, depth, wall height
HX, HY = -10.2, 14.0           # hut centre on the top terrace
DOOR_U = -3.0                  # door offset along the hut front
S1X = HX + DOOR_U              # middle-to-top stair centre (rises to the hut door)
S2X = 15.5                     # bottom-to-middle stair centre


# ------------------------------------------------------------------ terraces
def _face_tex(L, z0, z1, rng):
    return drystone_texture(L, z0, z1, rng, quoins=False, proud=(0.3, 0.8), course=(1.8, 3.0), length=(3.0, 7.0))


def _coping(x0, x1, yw, zt, rng, skip=()):
    """Capstones along the top of a retaining wall whose face is at y = yw: flat slabs 0.8 mm
    proud of the face on a 45-degree underside, laid with open joints."""
    out = []
    x = x0
    while x < x1 - 1.0:
        ln = rng.uniform(3.5, 6.5)
        xa, xb = x + 0.2, min(x + ln, x1) - 0.2
        x += ln
        if xb - xa < 1.6 or any(xa < sb and xb > sa for sa, sb in skip):
            continue
        h = rng.uniform(0.6, 0.9)
        bev = 0.3
        out.append(Manifold.batch_hull([box(xa, xb, yw, yw + 2.2, zt - 0.8, zt - 0.79),
                                        box(xa + bev, xb - bev, yw - 0.8, yw + 2.2 - bev, zt + h - 0.01, zt + h),
                                        box(xa, xb, yw - 0.8, yw + 2.2, zt, zt + h - bev)]))
    return U(out)


def _stair(xc, yw, z_lo, rng, width=10.0, rise=2.0, tread=2.6, n=2):
    """Stone stair against a retaining wall face at y = yw: n steps of laid stone slabs (two per
    tread, bevelled top edges), the top tread one rise below the upper terrace."""
    out = []
    for k in range(1, n + 1):
        zt = z_lo + rise * k
        y0 = yw - tread * (n + 1 - k)
        split = xc + rng.uniform(-1.5, 1.5)
        for xa, xb in ((xc - width / 2, split - 0.2), (split + 0.2, xc + width / 2)):
            out.append(Manifold.batch_hull([box(xa, xb, y0, yw + 0.3, z_lo - 0.1, zt - 0.4),
                                            box(xa + 0.3, xb - 0.3, y0 + 0.3, yw + 0.3, zt - 0.01, zt)]))
    # cheek stones flanking the flight
    for s in (-1, 1):
        xe = xc + s * (width / 2 + 0.9)
        out.append(Manifold.batch_hull([box(xe - 0.9, xe + 0.9, yw - tread * n - 0.2, yw + 0.3, z_lo - 0.1, z_lo + 1.0),
                                        box(xe - 0.9, xe + 0.9, yw - 0.6, yw + 0.3, z_lo - 0.1, z_lo + rise * (n + 1) + 0.6)]))
    return U(out)


def terraces(rng):
    """Base plate and the two stepped terrace blocks with dry-stone faces, coping and stairs."""
    h = HALF
    plate = Manifold.batch_hull([box(-h, h, -h, h, 0, ZA - 0.8), box(-h + 0.8, h - 0.8, -h + 0.8, h - 0.8, 0, ZA)])
    blk_b = box(-XS, XS, Y1, YB, ZA - 0.1, ZB)
    blk_c = box(-XS, XS, Y2, YB, ZB - 0.1, ZC)
    s1 = (S1X - 6.0, S1X + 6.0)
    s2 = (S2X - 6.0, S2X + 6.0)
    tex = []
    # retaining wall faces (front), cut back where the stairs stand
    for yw, z0, z1, sk in ((Y1, ZA, ZB, s2), (Y2, ZB, ZC, s1)):
        t = _face_tex(2 * XS, z0, z1, rng).translate((0, yw, 0))
        tex.append(D(t, [box(sk[0] + 0.1, sk[1] - 0.1, yw - 3, yw + 1, z0 - 1, z1 + 1)]))
    # side faces of each block, and the shared back face
    for ya, yb, z0, z1 in ((Y1, Y2, ZA, ZB), (Y2, YB, ZA, ZC)):
        L, yc = yb - ya, (ya + yb) / 2
        tex.append(_face_tex(L, z0, z1, rng).rotate((0, 0, 90)).translate((XS, yc, 0)))
        tex.append(_face_tex(L, z0, z1, rng).rotate((0, 0, -90)).translate((-XS, yc, 0)))
    tex.append(_face_tex(2 * XS, ZA, ZC, rng).rotate((0, 0, 180)).translate((0, YB, 0)))
    tex = [t ^ box(-XS - 2, XS + 2, -HALF, YB + 2, ZA - 0.5, ZC) for t in tex]
    hut_front = HY - HD / 2
    coping = [_coping(-XS, XS, Y1, ZB, rng, skip=[s2]),
              _coping(-XS, XS, Y2, ZC, rng, skip=[s1]) - box(HX - HW / 2 - 0.5, HX + HW / 2 + 0.5, hut_front - 0.4, YB, 0, 60)]
    stairs = [_stair(S2X, Y1, ZA, rng), _stair(S1X, Y2, ZB, rng)]
    return U([plate, blk_b, blk_c] + tex + coping + stairs)


# ------------------------------------------------------------------ crops
def soil_ridge(x0, x1, y, z):
    """Hoed ridge along X: a low rounded mound with sloped ends."""
    prof = [(y - 1.9, z - 0.2), (y + 1.9, z - 0.2), (y + 1.3, z + 0.7), (y + 0.5, z + 1.0), (y - 0.5, z + 1.0), (y - 1.3, z + 0.7)]
    m = prism(prof, x0, x1)
    return m ^ Manifold.batch_hull([box(x0, x1, y - 2, y + 2, z - 0.2, z - 0.19), box(x0 + 1.2, x1 - 1.2, y - 2, y + 2, z + 1.0, z + 1.01)])


def _leaf(x, y, z, az, tilt, ln, wd, th):
    """Flattened ellipsoid leaf, its base at (x, y, z), leaning out along azimuth az by tilt
    degrees from vertical."""
    e = Manifold.sphere(1.0, config.seg(16)).scale((wd / 2, th / 2, ln / 2)).translate((0, 0, ln / 2))
    return e.rotate((0, tilt, 0)).rotate((0, 0, az)).translate((x, y, z))


def cabbage(x, y, z, rng, r=1.9):
    """Cabbage: a round head wrapped by five flared outer leaves (thick enough that their
    rounded edges stay above the minimum feature)."""
    th = fdm_pick(1.2, 1.7)
    parts = [Manifold.sphere(r * 0.72, config.seg(24)).scale((1, 1, 0.85)).translate((x, y, z + r * 0.75))]
    a0 = rng.uniform(0, 72)
    for k in range(5):
        az = a0 + 72 * k + rng.uniform(-10, 10)
        parts.append(_leaf(x, y, z + 0.2, az, rng.uniform(50, 62), r * 1.6, r * 1.3, th))
    return U(parts)


def turnip(x, y, z, rng):
    """Turnip: a shoulder of root showing above the soil and a rosette of four upright leaves."""
    th = fdm_pick(1.2, 1.7)
    parts = [Manifold.sphere(0.95, config.seg(16)).scale((1, 1, 0.8)).translate((x, y, z + 0.3))]
    a0 = rng.uniform(0, 90)
    for k in range(4):
        parts.append(_leaf(x, y, z + 0.6, a0 + 90 * k + rng.uniform(-15, 15), rng.uniform(22, 35),
                           rng.uniform(3.4, 4.2), 1.6, th))
    return U(parts)


def barley(x, y, z, rng):
    """Barley clump: six to eight splayed stalks, each with a bearded ear at the tip."""
    rs = config.r_haft(0.45)
    parts = [cyl(x, y, z - 0.3, 1.0, 1.0, 16)]
    for _ in range(int(rng.integers(6, 9))):
        az = rng.uniform(0, 2 * math.pi)
        lean = rng.uniform(0.05, 0.3)
        ln = rng.uniform(5.0, 7.0)
        top = np.array([x + math.cos(az) * ln * lean, y + math.sin(az) * ln * lean, z + ln])
        parts.append(rod((x, y, z + 0.3), top, rs, 10))
        dv = (top - np.array([x, y, z])) / np.linalg.norm(top - np.array([x, y, z]))
        parts.append(rod(top - dv * 0.3, top + dv * 1.8, fdm_pick(0.6, 0.75), 10))
    return U(parts)


def crop_rows(rng):
    """Planted rows on all three terraces: a hoed ridge per row with its plants."""
    parts = []
    # bottom terrace: turnips, three rows left of the lower stair
    for y in (-21.0, -17.2, -13.4):
        x0, x1 = -22.5, 8.0
        parts.append(soil_ridge(x0, x1, y, ZA))
        for x in np.arange(x0 + 1.8, x1 - 1.0, 3.3):
            parts.append(turnip(x + rng.uniform(-0.3, 0.3), y + rng.uniform(-0.3, 0.3), ZA + 0.8, rng))
    # middle terrace: barley, either side of the upper stair
    for y in (-7.2, -3.4, -0.2):
        for x0, x1 in ((-22.5, S1X - 7.2), (S1X + 7.2, 22.5)):
            if x1 - x0 > 6.0 and (y < -4 or x0 > S1X):              # leave the stair foot clear
                parts.append(soil_ridge(x0, x1, y, ZB))
                for x in np.arange(x0 + 1.6, x1 - 1.0, 2.9):
                    parts.append(barley(x + rng.uniform(-0.3, 0.3), y + rng.uniform(-0.2, 0.2), ZB + 0.8, rng))
    # top terrace: cabbages beside the hut
    for y in (8.0, 13.0, 18.0):
        x0, x1 = 6.0, 22.5
        parts.append(soil_ridge(x0, x1, y, ZC))
        for x in np.arange(x0 + 2.3, x1 - 1.5, 4.0):
            parts.append(cabbage(x + rng.uniform(-0.3, 0.3), y + rng.uniform(-0.3, 0.3), ZC + 0.7, rng))
    return U(parts)


# ------------------------------------------------------------------ props
def sack(x, y, z, rng, sx=4.6, sy=3.8, h=6.5):
    """Grain sack: a soft rounded body, a gathered neck with a tie and a tuft."""
    body = Manifold.batch_hull([
        Manifold.sphere(1.0, config.seg(20)).scale((sx / 2, sy / 2, 1.4)).translate((x, y, z + 1.3)),
        Manifold.sphere(1.0, config.seg(20)).scale((sx / 2 * 0.85, sy / 2 * 0.85, 1.2)).translate((x, y, z + h - 2.4))])
    neck = cyl(x, y, z + h - 1.6, 1.0, 1.4, 16, r2=0.8)
    tie = cyl(x, y, z + h - 1.2, 1.25, fdm_min(0.6, 1.0), 16)
    tuft = Manifold.sphere(1.0, 16).scale((1.3, 1.1, 0.8)).translate((x, y, z + h))
    return U([body, neck, tie, tuft])


def jar(x, y, z, r=1.8, h=5.6):
    """Clay storage jar: swelling body, rolled rim, open mouth."""
    seg = config.seg(32)
    body = Manifold.batch_hull([cyl(x, y, z, r * 0.7, 0.5, seg),
                                Manifold.sphere(r, seg).scale((1, 1, 0.9)).translate((x, y, z + h * 0.45)),
                                cyl(x, y, z + h - 1.0, r * 0.6, 0.5, seg)])
    rim = cyl(x, y, z + h - 0.9, r * 0.72, 1.0, seg)
    mouth = cyl(x, y, z + h - 2.6, r * 0.72 - fdm_min(0.7, 1.0), 4.0, seg)
    return D(U([body, rim]), [mouth])


def basket(x, y, z, rng, r=2.8, h=3.2, fill=None):
    """Woven basket: tapered tub with weave grooves and a rim band, optionally heaped with produce."""
    seg = config.seg(40)
    wall = fdm_pick(0.9, 1.4)           # stays above the minimum feature under the weave grooves
    tub = D(cyl(x, y, z, r * 0.82, h, seg, r2=r), [cyl(x, y, z + wall, r * 0.82 - wall, h + 1, seg, r2=r - wall)])
    gw = fdm_pick(0.3, 0.5)
    grooves = [cyl(x, y, zz, r + 1, gw, seg) - cyl(x, y, zz - 1, r * 0.82 + (r - r * 0.82) * (zz - z) / h - 0.25, 3, seg)
               for zz in np.arange(z + 0.9, z + h - 0.6, fdm_pick(0.9, 1.6))]
    tub = D(tub, grooves)
    rh = fdm_pick(0.8, 1.3)
    rim = D(cyl(x, y, z + h - rh + 0.2, r + 0.25, rh, seg), [cyl(x, y, z + h - 2, r - wall, 4, seg)])
    parts = [tub, rim]
    if fill:
        parts.append(cyl(x, y, z + wall - 0.1, r * 0.82 - wall + 0.2, h - wall - 0.4, seg, r2=r - wall + 0.2))
        for k in range(3):
            a = math.radians(120 * k + 30)
            parts.append(fill(x + math.cos(a) * r * 0.42, y + math.sin(a) * r * 0.42, z + h - 1.8, rng))
    return U(parts)


def hoe(foot, top):
    """Field hoe leaning on a wall: a haft from foot to top and an iron blade at the foot."""
    foot, top = np.array(foot, float), np.array(top, float)
    rh = config.r_haft(0.5)
    dv = (top - foot) / np.linalg.norm(top - foot)
    haft = rod(foot + dv * 1.2, top, rh, 12)
    blade = box(-1.6, 1.6, -0.5, -0.5 + fdm_min(0.6, 1.0), 0, 3.2).translate((float(foot[0]), float(foot[1]), float(foot[2])))
    socket = rod(foot + dv * 0.6, foot + dv * 2.0, rh + 0.35, 12)
    return U([haft, blade, socket])


# ------------------------------------------------------------------ store hut
def store_hut(seed, rng):
    """Small dry-stone store with a plank door (leaf open), a carved lintel, a dressed window on
    the east side and a slit on the west. Inside: flagged floor, grain sacks along the back wall,
    storage jars and a basket of turnips. Built in hut-local coords (floor at z = 0)."""
    door = {"kind": "door", "u": DOOR_U, "z0": FLOOR, "w": 12.0, "h": 30.0, "leaf": "right"}
    faces = {"front": [door],
             "right": [{"kind": "window", "u": 0.0, "z0": 17.0, "w": 5.0, "h": 6.5}],
             "left": [{"kind": "slit", "u": 1.5, "z0": 17.0, "w": 1.6, "h": 8.0}]}
    body = drystone_walls(HW, HD, HH, faces, rng, qseed=seed + 11)
    body = body - floor_flags(HW, HD, FLOOR, rng)
    u = DOOR_U
    zl = FLOOR + door["h"] + 1.4
    lint = _stone(u - 8.5, u + 8.5, zl, zl + 3.2, 1.1)
    lint = D(lint, [rune_band(u - 7.8, u + 7.8, zl + 0.2, zl + 3.0, -1.1)])
    sill = _stone(u - 7.0, u + 7.0, 0.0, FLOOR, 2.0, y_back=T)
    body = body + on_face(U([lint, sill]), "front", HW, HD)
    ix, iy = HW / 2 - T, HD / 2 - T
    inner = []
    for k, sx in enumerate(np.arange(-ix + 3.0, ix - 6.0, 4.4)):
        inner.append(sack(sx, iy - 2.2 - (k % 2) * 0.4, FLOOR - 0.2, rng, h=rng.uniform(6.0, 7.0)))
    inner.append(sack(ix - 3.0, iy - 6.6, FLOOR - 0.2, rng, h=6.2))
    inner += [jar(-ix + 2.3, -iy + 2.3, FLOOR - 0.2), jar(-ix + 2.3, -iy + 6.4, FLOOR - 0.2, r=1.5, h=4.6),
              jar(-ix + 5.9, -iy + 2.2, FLOOR - 0.2, r=1.4, h=4.4)]
    inner.append(basket(ix - 3.4, -iy + 3.4, FLOOR - 0.2, rng, fill=turnip_head))
    return U([body] + inner)


def turnip_head(x, y, z, rng):
    """Pulled turnip lying in a basket: a round root with a tuft of cut stalks."""
    r = 1.1
    root = Manifold.sphere(r, config.seg(16)).scale((1, 1, 0.9)).translate((x, y, z + r * 0.8))
    tuft = rod((x, y, z + r * 1.4), (x + rng.uniform(-0.6, 0.6), y + rng.uniform(-0.6, 0.6), z + r * 1.4 + 1.4),
               config.r_haft(0.5), 10)
    return U([root, tuft])


# ------------------------------------------------------------------ gravel
def gravel(zones, rng, n):
    out = []
    zt = sum((z[1] - z[0]) * (z[3] - z[2]) for z in zones)
    for x0, x1, y0, y1, zg in zones:
        k = int(n * (x1 - x0) * (y1 - y0) / zt)
        for _ in range(k):
            gx, gy = rng.uniform(x0, x1), rng.uniform(y0, y1)
            r = rng.uniform(fdm_pick(0.5, 0.8), fdm_pick(1.0, 1.3))
            st = Manifold.sphere(1.0, 10).scale((r * rng.uniform(0.8, 1.3), r, r * rng.uniform(0.4, 0.6)))
            out.append(st.rotate((0, 0, rng.uniform(0, 180))).translate((gx, gy, zg - 0.15)))
    return U(out)


# ------------------------------------------------------------------ builder
def terrace_store(seed=180):
    """Terrace Farm Storehouse: three terraces behind two dry-stone retaining walls (coped, with
    stone stairs between them), planted rows on every level, and a dry-stone store hut on the top
    terrace with a removable 45-degree stone-slab roof. Two pieces: terraces (with the hut walls)
    and roof."""
    rng = np.random.default_rng(seed)
    ground = terraces(rng)
    crops = crop_rows(np.random.default_rng(seed + 3))
    hut = store_hut(seed, np.random.default_rng(seed + 5)).translate((HX, HY, ZC))
    rng_p = np.random.default_rng(seed + 7)
    props = [hoe((5.4, 22.0, ZC), (HX + HW / 2 + 0.5, 22.0, ZC + 17.0)),
             basket(20.0, -20.5, ZA, rng_p, r=2.6, fill=lambda x, y, z, r: cabbage(x, y, z, r, r=1.3)),
             sack(9.0, -22.5, ZA - 0.1, rng_p, sx=4.0, sy=3.4, h=5.4)]
    zones = [(S2X - 5.0, S2X + 5.0, -HALF + 1.2, Y1 - 5.6, ZA), (10.2, 22.6, -HALF + 1.2, -15.6, ZA),
             (S1X - 5.0, S1X + 5.0, Y1 + 1.6, Y2 - 5.6, ZB), (HX - HW / 2 + 1, HX + HW / 2, Y2 + 2.0, HY - HD / 2 - 0.2, ZC)]
    grit = gravel(zones, np.random.default_rng(seed + 9), 130 if config.QUALITY == "print" else 50)
    keep = box(-HALF, HALF, -HALF, HALF, 0, 200)
    piece = U([ground, crops, hut, grit] + props) ^ keep
    roof = slate_roof(HW, HD, HH, seed, kind="slab", row=4.6, oe=2.0, og=1.6).translate((HX, HY, ZC))
    return {"terraces": piece, "roof": roof}


terrace_store.open_view = (("roof",),)

MTN_TERRACE = {
    "mtn_terrace_store": ("Terrace Farm Storehouse", (2, 2), terrace_store),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_terrace.py",
#  "items": [
#   {"id": "village:mtn_terrace_store", "name": "Terrace Farm Storehouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_terrace_store.jpg", "function": "terrace_store",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///

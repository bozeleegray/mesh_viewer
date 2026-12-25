"""Japan-Inspired Village (#230): Thatched Farmhouse (#231, `jp_farmhouse`, 3x2).

Large farmhouse under a very steep, thick thatched hip-and-gable roof built with the curved roof kit
(vkit_hip.hip_roof, #136). Timber post-and-beam walls with plaster panels on a stone footing, latticed
windows and a sliding plank door. Inside, an earth-floor work area (stone cooking stove, water jar) and
a raised wooden floor with a sunken hearth (kettle on a trivet over the ash). A raised plank veranda runs
along the front. Two pieces: walls (with base, interior and veranda) and the removable roof; latticed
smoke vents are set in both gable triangles. Original design; not a copy of a specific building."""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from village.vkit_masonry import lattice_screen as _lattice
from detailkit.config import fdm_min, fdm_pick
from village.vkit import FLOOR, T, D, U, box, cyl, on_face, prism, rod, stone_texture, walls
from village.vkit_hip import gable_outline, hip_roof

W_, D_, HW = 64.0, 34.0, 36.0          # wall shell; the roof adds a 5 mm eave all round
OE = 5.0
X_SPLIT = -8.0                          # earth floor (doma) to the left, raised floor to the right
Z_RAISED = FLOOR + 5.0


def _pits(x0, x1, y0, y1, z, rng, density=0.35):
    """Packed-earth texture: shallow round pits scattered over a horizontal surface at height z."""
    r0, r1 = fdm_pick((0.35, 0.6), (0.6, 0.85))
    dep = fdm_pick(0.3, 0.45)
    n = int((x1 - x0) * (y1 - y0) * density / 4.0)
    pts = rng.uniform((x0 + 1, y0 + 1), (x1 - 1, y1 - 1), (n, 2))
    return U([cyl(x, y, z - dep, rng.uniform(r0, r1), dep + 1, 12) for x, y in pts])


def _sliding_door(x0, x1, z0, z1):
    """Face-local plank door slid open along the outer wall face, with its rail above."""
    y0 = fdm_pick(-1.0, -1.3)
    panel = box(x0, x1, y0, 0.05, z0, z1)
    g = fdm_pick(0.34, 0.6)
    grooves = [box(x - g / 2, x + g / 2, y0 - 0.1, y0 + 0.3, z0 - 0.1, z1 + 0.1) for x in np.arange(x0 + 2.4, x1 - 1.0, 2.4)]
    battens = [box(x0 + 0.5, x1 - 0.5, y0 - 0.5, y0 + 0.1, z, z + fdm_min(1.0, 1.2)) for z in (z0 + 5.0, z1 - 6.0)]
    rail = box(x0 - 14.0, x1 + 0.5, y0 - 0.6, 0.05, z1 + 0.3, z1 + 1.8)
    return U([D(panel, grooves)] + battens + [rail])


def _stove(x0, x1, y0, y1, z0, h, rng):
    """Clay-and-stone cooking stove with two pot holes and a firebox mouth on the front."""
    s = box(x0, x1, y0, y1, z0 - 0.2, z0 + h)
    cx = [x0 + (x1 - x0) * f for f in (0.28, 0.72)]
    cy = (y0 + y1) / 2
    holes = [cyl(x, cy, z0 + h - 1.6, 1.7, 3, 32) for x in cx]
    mouths = [box(x - 1.1, x + 1.1, y0 - 1, y0 + 1.5, z0 + 0.8, z0 + 2.8) for x in cx]
    pots = [cyl(x, cy, z0 + h - 1.6, 1.5, 2.3, 32) for x in cx]       # pots sitting in the holes
    rims = [cyl(x, cy, z0 + h + 0.5, 1.8, fdm_min(0.6, 1.0), 32) - cyl(x, cy, z0 + h, fdm_pick(1.1, 0.6), 3, 24) for x in cx]
    return U([D(s, holes + mouths)] + pots + rims)


def _hearth(cx, cy, rng):
    """Sunken hearth in the raised floor: a square pit with a wooden frame, ash bed, crossed firewood
    and an iron kettle on a three-legged trivet. Returns (cut, add)."""
    a = 5.0
    zb = Z_RAISED - 3.0
    cut = box(cx - a, cx + a, cy - a, cy + a, zb, Z_RAISED + 1)
    fw = fdm_min(1.0, 1.2)
    frame = box(cx - a - fw, cx + a + fw, cy - a - fw, cy + a + fw, Z_RAISED - 0.5, Z_RAISED + 0.4) - \
        box(cx - a, cx + a, cy - a, cy + a, zb, Z_RAISED + 2)
    ash = Manifold.sphere(1.0, 48).scale((a * 0.8, a * 0.8, 1.0)).translate((cx, cy, zb)) ^ box(cx - a, cx + a, cy - a, cy + a, zb - 0.1, zb + 2)
    rr = config.r_haft(0.55)
    logs = [rod((cx - 3.2, cy - 2.0, zb + 0.7), (cx + 3.2, cy + 2.0, zb + 0.9), rr),
            rod((cx - 3.0, cy + 2.2, zb + 0.9), (cx + 3.0, cy - 2.2, zb + 0.7), rr)]
    zt = zb + 3.6
    legs = [rod((cx + 2.6 * np.cos(t), cy + 2.6 * np.sin(t), zb + 0.2), (cx + 1.6 * np.cos(t), cy + 1.6 * np.sin(t), zt), rr)
            for t in np.radians([90, 210, 330])]
    ring = cyl(cx, cy, zt - 0.6, 2.1, fdm_min(0.6, 1.0), 32) - cyl(cx, cy, zt - 1, fdm_pick(1.2, 0.9), 3, 24)
    kettle = Manifold.sphere(1.0, 48).scale((2.4, 2.4, 1.9)).translate((cx, cy, zt + 1.0)) ^ box(cx - 3, cx + 3, cy - 3, cy + 3, zt - 0.3, zt + 4)
    lid = cyl(cx, cy, zt + 2.6, 1.3, 0.6, 32) + cyl(cx, cy, zt + 3.1, 0.6, 0.8, 16)
    spout = rod((cx + 1.8, cy, zt + 1.2), (cx + 3.4, cy, zt + 2.3), config.r_haft(0.5))
    return cut, U([frame, ash, ring, kettle, lid, spout] + logs + legs)


# ------------------------------------------------------------------ detail pass
def _chest(x0, x1, y0, y1, z0, h):
    """Wooden drawer chest against a wall: stacked drawers (grooved fronts on resin), drawer pulls and
    iron corner plates, on a plinth."""
    parts = [box(x0, x1, y0, y1, z0 - 0.1, z0 + h)]
    n = 3
    dh = (h - 0.6) / n
    ry = y0                                                     # drawers face -y
    if not config.FDM:
        parts = [D(parts[0], [box(x0 + 0.3, x1 - 0.3, ry - 0.1, ry + 0.25, z0 + 0.6 + k * dh - 0.12, z0 + 0.6 + k * dh + 0.12)
                              for k in range(1, n)] + [box((x0 + x1) / 2 - 0.12, (x0 + x1) / 2 + 0.12, ry - 0.1, ry + 0.25,
                                                           z0 + 0.6, z0 + 0.6 + dh)])]
    pr = fdm_pick(0.35, 0.5)
    for k in range(n):
        zc = z0 + 0.6 + (k + 0.5) * dh
        for xc in ((x0 * 3 + x1) / 4, (x0 + 3 * x1) / 4):
            parts.append(Manifold.sphere(pr, 10).translate((xc, ry - 0.05, zc)))
    cp = fdm_min(0.3, 0.5)
    for xc in (x0, x1):
        parts.append(box(xc - 0.6, xc + 0.6, ry - cp, ry + 0.6, z0 + h - 1.4, z0 + h + 0.05))
    return U(parts)


def _bedding(x, y, z):
    """Rolled futon and a folded quilt stacked on it, lying along X."""
    roll = rod((x - 3.2, y, z + 1.4), (x + 3.2, y, z + 1.4), 1.5, 24)
    ends = [Manifold.sphere(1.0, 20).scale((0.4, 1.5, 1.5)).translate((x + s_ * 3.2, y, z + 1.4)) for s_ in (-1, 1)]
    quilt = box(x - 2.8, x + 2.8, y - 1.6, y + 1.6, z + 2.6, z + 3.8)
    tie = box(x - 0.35, x + 0.35, y - 1.65, y + 1.65, z + 0.2, z + 2.8)
    return U([roll, quilt, tie] + ends)


def _low_table(x, y, z):
    """Low table with four cushions round it, a teapot and two cups."""
    parts = [box(x - 3.0, x + 3.0, y - 2.0, y + 2.0, z + 2.4, z + 3.2)]
    for dx in (-2.5, 2.5):
        for dy in (-1.5, 1.5):
            parts.append(box(x + dx - 0.4, x + dx + 0.4, y + dy - 0.4, y + dy + 0.4, z - 0.1, z + 2.5))
    for cx, cy in ((x - 4.8, y), (x + 4.8, y), (x, y + 3.8)):
        parts.append(Manifold.batch_hull([Manifold.sphere(0.5, 12).translate((cx + a, cy + b, z + 0.45))
                                          for a in (-1.4, 1.4) for b in (-1.4, 1.4)]))
    parts.append(Manifold.sphere(1.0, 16).scale((1.0, 1.0, 0.8)).translate((x - 0.6, y, z + 3.9)))
    parts.append(rod((x + 0.2, y, z + 3.9), (x + 1.0, y, z + 4.5), config.r_haft(0.4), 8))
    for cx in (x + 1.6, x - 2.2):
        parts.append(cyl(cx, y - 1.0, z + 3.15, 0.55, 0.9, 12))
    return U(parts)


def _rice_bale(x, y, z, L=6.0, r=1.9):
    """Straw rice bale lying along Y: a barrel of straw with three rope bands and flat ends."""
    b = rod((x, y - L / 2, z + r), (x, y + L / 2, z + r), r, 24)
    bands = [rod((x, yy - 0.3, z + r), (x, yy + 0.3, z + r), r + 0.3, 24) for yy in (y - L / 3, y, y + L / 3)]
    return U([b] + bands)


def _mortar(x, y, z):
    """Wooden rice mortar (a waisted log) with a long pestle leaning in it."""
    m = U([cyl(x, y, z - 0.1, 2.4, 2.0, 32, r2=2.0), cyl(x, y, z + 1.9, 2.0, 2.2, 32, r2=2.5)])
    m = m - cyl(x, y, z + 2.8, 1.5, 3, 32, r2=1.7)
    pestle = rod((x, y, z + 2.9), (x + 3.0, y + 1.6, z + 14.0), config.r_haft(0.6), 12)
    return U([m, pestle])


def _firewood(x0, x1, y0, z0):
    """Split firewood stacked against the back wall outside, under the eaves: three rows along X."""
    parts = []
    r = 0.85
    for row in range(3):
        for k, y in enumerate(np.arange(y0 + r, y0 + 4.2, 1.6)):
            parts.append(rod((x0, y, z0 + r + row * 1.5), (x1, y, z0 + r + row * 1.5), r, 10))
    for x in (x0 + 0.2, x1 - 0.2):
        parts.append(box(x - 0.5, x + 0.5, y0, y0 + 4.4, z0 - 0.1, z0 + 5.2))
    return U(parts)


def jp_farmhouse(seed=231):
    rng = np.random.default_rng(seed)
    w, d, hw = W_, D_, HW
    dz, dw = -18.0, 13.0                                         # doma door: centre (face-local u), width
    win = dict(kind="window", z0=15.0, w=9.0, h=10.0, shutters=False)
    faces = {"front": [{"kind": "door", "u": dz, "z0": FLOOR, "w": dw, "h": 31.0}, {**win, "u": 6.0}, {**win, "u": 21.0}],
             "back": [{**win, "u": -14.0}, {**win, "u": 12.0}],
             "left": [{**win, "u": 0.0}],
             "right": [{**win, "u": 0.0}]}
    body = walls(w, d, hw, faces, "timber", rng, plinth=4.0)
    # latticed windows: clear the default glazing bars, fill the opening with a lattice screen
    for face, ops in faces.items():
        for o in ops:
            if o["kind"] != "window":
                continue
            body = body - on_face(box(o["u"] - o["w"] / 2, o["u"] + o["w"] / 2, -0.1, T + 0.1, o["z0"], o["z0"] + o["h"]), face, w, d)
            body = body + on_face(_lattice(o["u"], o["z0"], o["w"], o["h"]), face, w, d)
    body = body + on_face(_sliding_door(dz + dw / 2 + 0.3, dz + dw / 2 + 0.3 + dw, FLOOR + 0.2, FLOOR + 31.0), "front", w, d)

    ix0, ix1, iy0, iy1 = -w / 2 + T, w / 2 - T, -d / 2 + T, d / 2 - T
    # ---- earth-floor work area (doma): packed earth, stove against the back wall, water jar, step up
    body = body - _pits(ix0, X_SPLIT - 2.6, iy0, iy1, FLOOR, rng)
    stove = _stove(ix0 + 1.0, ix0 + 11.0, iy1 - 5.5, iy1 + 0.1, FLOOR, 6.0, rng)
    jar = cyl(ix0 + 3.2, iy0 + 3.5, FLOOR - 0.2, 2.4, 5.0, 40, r2=2.0)
    jar = D(jar + cyl(ix0 + 3.2, iy0 + 3.5, FLOOR + 4.6, 2.3, fdm_min(0.8, 1.0), 40), [cyl(ix0 + 3.2, iy0 + 3.5, FLOOR + 2.5, fdm_pick(1.5, 0.9), 5, 32)])
    step = box(X_SPLIT - 2.6, X_SPLIT + 0.1, -6.0, 6.0, FLOOR - 0.2, FLOOR + 2.4)
    # ---- raised wooden floor with a sunken hearth
    floor = box(X_SPLIT, ix1 + 0.1, iy0 - 0.1, iy1 + 0.1, FLOOR - 0.2, Z_RAISED)
    g = fdm_pick(0.34, 0.6)
    grooves = [box(X_SPLIT - 1, ix1, y - g / 2, y + g / 2, Z_RAISED - 0.3, Z_RAISED + 1) for y in np.arange(iy0 + 3.0, iy1 - 0.5, 3.0)]
    hcut, hearth = _hearth(12.0, 0.0, rng)
    floor = D(floor, grooves + [hcut])
    edge = box(X_SPLIT - 0.6, X_SPLIT + 0.4, iy0 - 0.1, iy1 + 0.1, FLOOR - 0.2, Z_RAISED + 0.3)   # edge beam
    body = U([body, stove, jar, step, floor, edge, hearth])
    # detail pass: chest, bedding and a low table on the raised floor; rice bales and a mortar in the doma
    body = U([body, _chest(20.0, 28.6, iy1 - 4.2, iy1 + 0.1, Z_RAISED, 8.0), _bedding(24.0, iy0 + 3.4, Z_RAISED),
              _low_table(1.0, 7.0, Z_RAISED), _rice_bale(ix0 + 2.6, 4.2, FLOOR - 0.1), _rice_bale(ix0 + 6.7, 4.2, FLOOR - 0.1),
              _rice_bale(ix0 + 4.65, 4.2, FLOOR + 3.3), _mortar(-15.0, -6.5, FLOOR)])

    # ---- veranda along the front (raised plank deck on a stone footing) and step stones
    vx0, vx1 = -6.0, w / 2
    vy0, vy1 = -d / 2 - 6.5, -d / 2 + 0.1
    deck = box(vx0, vx1, vy0, vy1, 0, Z_RAISED)
    dg = [box(vx0 - 1, vx1 + 1, y - g / 2, y + g / 2, Z_RAISED - 0.3, Z_RAISED + 1) for y in np.arange(vy0 + 2.2, vy1 - 0.5, 2.2)]
    deck = D(deck, dg)
    foot = stone_texture(vx1 - vx0, 0, 3.0, rng, quoins=False, proud=(0.25, 0.5)).translate(((vx0 + vx1) / 2, vy0, 0))
    nosing = box(vx0, vx1, vy0 - 0.5, vy0 + 1.2, Z_RAISED - 1.4, Z_RAISED)
    ends = [stone_texture(vy1 - vy0, 0, 3.0, rng, quoins=False, proud=(0.25, 0.5)).rotate((0, 0, -90)).translate((vx0, (vy0 + vy1) / 2, 0))]
    stones = [box(8.0, 16.0, -25.0, vy0 + 0.1, 0, 3.5), box(dz - 6.0, dz + 6.0, -21.5, -d / 2 + 0.1, 0, FLOOR - 0.2)]
    # ---- ground: packed-earth apron over the footprint
    za = fdm_pick(1.0, 1.6)                                    # FDM: pits leave >= 1.1 mm under them
    apron = box(-37.6, 37.6, -24.9, 24.9, 0, za)
    apron = D(apron, [_pits(-37.6, 37.6, -24.9, 24.9, za, rng, density=0.2) - box(-w / 2, w / 2, -d / 2 - 6.6, d / 2, -1, 5)])
    walls_piece = U([body, deck, foot, nosing] + ends + stones + [apron, _firewood(-24.0, -4.0, d / 2 + 0.1, za)])

    # ---- roof: steep thick thatch, hip-and-gable, raised ridge ends, latticed smoke vents in the gables
    rng_r = np.random.default_rng(seed + 1)
    roof, info = hip_roof(w, d, hw, rng_r, kind="thatch", gable=10.0, oe=OE, s0=0.6, s1=2.1, p=1.5, ridge_rise=3.0)
    Xg, B = info["gable_x"], info["B"]
    outline = gable_outline(info)
    zg = outline[0][1]
    prof = info["profile"]
    z0 = info["eave_z"] + info["fascia"]
    vh = 4.5                                               # vent half-width
    v_top = B - (vh + 1.6)
    zv0, zv1 = zg + 2.5, z0 + float(prof.F(v_top)) - 1.0
    rc = fdm_pick(1.0, 1.2)
    bw = fdm_min(0.7, 1.1)
    cuts, adds = [], []
    gw = fdm_pick(0.34, 0.6)
    # gable outline shrunk by 1 mm: board grooves stay inside the gable face
    tri = [(float(np.sign(y)) * max(0.0, abs(y) - 1.0), z - 1.0) for y, z in outline]
    for s in (-1, 1):
        xo = s * Xg
        xa, xb = sorted((xo, xo - s * rc))
        cuts.append(box(xa, xb + 0.01 * s, -vh, vh, zv0, zv1))
        for y in np.arange(-vh + 1.5, vh - 0.7, 1.5):
            adds.append(box(xa, xb, y - bw / 2, y + bw / 2, zv0 - 0.1, zv1 + 0.1))
        fx0, fx1 = sorted((xo - s * 0.1, xo + s * 0.6))
        frame = box(fx0, fx1, -vh - 1.0, vh + 1.0, zv0 - 1.0, zv1 + 1.0) - box(fx0 - 1, fx1 + 1, -vh, vh, zv0, zv1)
        adds.append(frame)
        gp = prism(tri, xo - 1.0, xo + 1.0)
        for y in np.arange(-B + 2.6, B - 1.0, 2.6):
            if abs(y) < vh + 1.4:
                continue
            gx0, gx1 = sorted((xo, xo - s * 0.3))
            cuts.append(box(gx0 - 0.01, gx1 + 0.01, y - gw / 2, y + gw / 2, zg - 1, zv1 + 30) ^ gp)
    roof = U([D(roof, cuts)] + adds)
    return {"walls": walls_piece, "roof": roof}


jp_farmhouse.open_view = (("roof",),)

JP_FARMHOUSE = {
    "jp_farmhouse": ("Thatched Farmhouse", (3, 2), jp_farmhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_farmhouse.py",
#  "items": [
#   {"id": "village:jp_farmhouse", "name": "Thatched Farmhouse", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_farmhouse.jpg", "function": "jp_farmhouse",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///

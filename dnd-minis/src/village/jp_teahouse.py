"""Japan-Inspired Village (#230): Teahouse (#238, `jp_teahouse`, 2x2).

A small timber-and-plaster teahouse set in the back right of its square, under a removable tiled
hip-and-gable roof with lifted corners (curved roof kit, vkit_hip.hip_roof, #136). Guests come up a
stepping-stone path through a raked-gravel garden, past a stone lantern, rinse at a low stone basin
fed by a bamboo spout, and crawl in through a low guest entrance under its own small pent roof. A
plank veranda runs along the front with a full-height sliding lattice screen (the doorway a Medium
mini fits through). Inside: a tatami floor with a sunken hearth and kettle, and a raised alcove with a
hanging scroll and a vase. Two pieces: walls (with base, garden and interior) and the roof.
Original design; not a copy of a specific building."""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from village.vkit_masonry import shoji_panel
from detailkit.config import fdm_min, fdm_pick
from village.jp_farmhouse import _lattice, _pits
from village.vkit import FLOOR, T, D, U, box, cyl, cyl_x, on_face, prism, rod, walls
from village.vkit_fit import make_room
from village.vkit_hip import gable_outline, hip_roof

W_, D_, HW = 30.0, 24.0, 37.0          # wall shell; the roof adds a 4 mm eave all round
OE = 4.0
CX, CY = 5.0, 5.0                      # house centre in the 2x2 square (garden to the front and left)
Z_IN = FLOOR + 2.5                     # tatami floor and veranda deck


def _shutter(x0, x1, z0, z1):
    """Face-local plank shutter of the crawl-through entrance, slid aside on a short rail."""
    y0 = fdm_pick(-1.0, -1.3)
    panel = box(x0, x1, y0, 0.05, z0, z1)
    g = fdm_pick(0.34, 0.6)
    grooves = [box(x - g / 2, x + g / 2, y0 - 0.1, y0 + 0.3, z0 - 0.1, z1 + 0.1) for x in np.arange(x0 + 2.2, x1 - 1.0, 2.2)]
    batten = box(x0 + 0.5, x1 - 0.5, y0 - 0.5, y0 + 0.1, z0 + 4.0, z0 + 4.0 + fdm_min(1.0, 1.2))
    rail = box(x0 - 11.0, x1 + 0.5, y0 - 0.6, 0.05, z1 + 0.3, z1 + 1.6)
    return U([D(panel, grooves), batten, rail])


def _pent(u0, u1, z_top, out=5.0, drop=2.5):
    """Face-local small pent roof (lean-to board roof) projecting from the wall face. The underside
    runs back to the wall at 45 degrees, so it prints upright without supports."""
    th = fdm_min(1.6, 1.8)
    prof = [(0.05, z_top), (-out, z_top - drop), (-out, z_top - drop - th), (0.05, z_top - drop - th - out)]
    slab = prism(prof, u0, u1)                                 # profile in (y, z), extruded along x
    g = fdm_pick(0.34, 0.6)
    k = drop / out
    grooves = [rod((x, 0.0, z_top + 0.05), (x, -out - 0.5, z_top - drop - 0.5 * k + 0.05), g / 2, 8)
               for x in np.arange(u0 + 1.8, u1 - 1.0, 1.8)]
    return D(slab, grooves)


def _stone(x, y, rx, ry, h, rng, seg=None):
    """Rounded, slightly irregular stepping stone sitting on the ground."""
    seg = seg or config.seg(28)
    s = Manifold.cylinder(h, 1.0, 1.0, seg).scale((rx, ry, 1.0))
    s = s.rotate((0, 0, float(rng.uniform(0, 180))))
    bev = Manifold.sphere(1.0, seg).scale((rx + 0.3, ry + 0.3, h * 1.6)).rotate((0, 0, 0))
    return (s ^ bev.translate((0, 0, -h * 0.35))).translate((x, y, 0))


def _lantern(x, y):
    """Round stone garden lantern: footing, post, 45-degree platform, firebox with light openings,
    45-degree cap and finial."""
    base = cyl(x, y, 0, 2.4, 1.4, r2=2.0)
    post = cyl(x, y, 1.3, 1.1, 5.2)
    plat = cyl(x, y, 6.3, 1.1, 1.3, r2=2.4) + cyl(x, y, 7.55, 2.4, 0.6)
    fb = cyl(x, y, 8.1, 1.8, 3.4)
    win = fdm_pick(0.8, 1.0)
    fb = D(fb, [box(x - win, x + win, y - 3, y + 3, 8.9, 10.9), box(x - 3, x + 3, y - win, y + win, 8.9, 10.9)])
    core = cyl(x, y, 8.0, 1.0, 3.6)                            # keeps the firebox one body
    cap = cyl(x, y, 11.4, 1.8, 1.4, r2=3.2) + cyl(x, y, 12.75, 3.2, 2.2, r2=0.7)
    fin = Manifold.sphere(0.9, config.seg(24)).translate((x, y, 15.2)) + cyl(x, y, 14.8, 0.6, 0.6)
    return U([base, post, plat, fb, core, cap, fin])


def _basin(x, y):
    """Low stone water basin with a hollow, fed by a bamboo spout on a post."""
    bowl = cyl(x, y, 0, 3.2, 4.0, r2=2.9)
    hollow = cyl(x, y, 2.4, 1.9, 3.0)
    water = cyl(x, y, 2.3, 1.95, 0.5)                          # still water a little below the rim
    rb = config.r_haft(0.7)
    post = cyl(x - 3.6, y + 3.0, 0, 0.9, 7.4)
    spout = rod((x - 3.8, y + 3.2, 6.8), (x - 0.6, y + 0.5, 5.6), rb)
    ladle = rod((x - 1.6, y - 2.6, 4.05), (x + 1.6, y - 2.6, 4.05), config.r_haft(0.45)) + \
        cyl(x + 2.0, y - 2.6, 3.4, 0.9, 1.2)
    return U([D(bowl, [hollow]), water, post, spout, ladle])


@make_room(("roof", "walls"))
def jp_teahouse(seed=238):
    rng = np.random.default_rng(seed)
    w, d, hw = W_, D_, HW
    du, dw = -5.0, 11.0                                         # front doorway: centre, width
    cu, cw, ch = -5.0, 9.0, 12.0                                 # crawl entrance on the left face
    win = dict(kind="window", z0=16.0, w=9.0, h=9.0, shutters=False)
    faces = {"front": [{"kind": "door", "u": du, "z0": Z_IN, "w": dw, "h": 30.0}],
             "left": [{"kind": "door", "u": cu, "z0": Z_IN, "w": cw, "h": ch}, {**win, "u": 6.0, "w": 6.0}],
             "right": [{**win, "u": 0.0}],
             "back": [{"kind": "round", "u": 6.0, "z0": 14.0, "w": 9.0, "h": 9.0}]}
    body = walls(w, d, hw, faces, "timber", rng, plinth=3.0)
    for face, ops in faces.items():
        for o in ops:
            if o["kind"] != "window":
                continue
            body = body - on_face(box(o["u"] - o["w"] / 2, o["u"] + o["w"] / 2, -0.1, T + 0.1, o["z0"], o["z0"] + o["h"]), face, w, d)
            body = body + on_face(_lattice(o["u"], o["z0"], o["w"], o["h"]), face, w, d)
    sx0 = du + dw / 2 + 1.7
    body = body + on_face(shoji_panel(sx0, sx0 + dw, Z_IN + 0.2, Z_IN + 30.0), "front", w, d)
    kx0 = cu + cw / 2 + 1.7
    body = body + on_face(_shutter(kx0, kx0 + cw, Z_IN + 0.2, Z_IN + ch), "left", w, d)
    body = body + on_face(_pent(cu - cw / 2 - 3.0, cu + cw / 2 + 3.0, Z_IN + ch + 12.0), "left", w, d)

    ix0, ix1, iy0, iy1 = -w / 2 + T, w / 2 - T, -d / 2 + T, d / 2 - T
    # ---- tatami floor: mat seams as grooves, a sunken hearth with an iron kettle
    floor = box(ix0 - 0.1, ix1 + 0.1, iy0 - 0.1, iy1 + 0.1, FLOOR - 0.2, Z_IN)
    g = fdm_pick(0.4, 0.6)
    xm = ix0 + 9.0
    seams = [box(xm - g / 2, xm + g / 2, iy0 - 1, iy1 + 1, Z_IN - 0.3, Z_IN + 1),
             box(ix0 - 1, xm, -g / 2, g / 2, Z_IN - 0.3, Z_IN + 1),
             box(xm, ix1 + 1, iy0 + 9.0 - g / 2, iy0 + 9.0 + g / 2, Z_IN - 0.3, Z_IN + 1),
             box(xm + 9.0 - g / 2, xm + 9.0 + g / 2, iy0 - 1, iy0 + 9.0, Z_IN - 0.3, Z_IN + 1)]
    hx, hy, a = xm + 4.5, iy0 + 4.5, 2.8
    zb = Z_IN - 1.8
    pit = box(hx - a, hx + a, hy - a, hy + a, zb, Z_IN + 1)
    floor = D(floor, seams + [pit])
    fw = fdm_min(0.8, 1.1)
    frame = box(hx - a - fw, hx + a + fw, hy - a - fw, hy + a + fw, Z_IN - 0.4, Z_IN + 0.3) - \
        box(hx - a, hx + a, hy - a, hy + a, zb, Z_IN + 2)
    ash = Manifold.sphere(1.0, config.seg(40)).scale((a * 0.85, a * 0.85, 0.8)).translate((hx, hy, zb)) ^ \
        box(hx - a, hx + a, hy - a, hy + a, zb - 0.1, zb + 2)
    kettle = Manifold.sphere(1.0, config.seg(40)).scale((2.0, 2.0, 1.7)).translate((hx, hy, zb + 1.6)) ^ \
        box(hx - 3, hx + 3, hy - 3, hy + 3, zb + 0.4, zb + 4)
    lid = cyl(hx, hy, zb + 3.1, 1.1, 0.5) + cyl(hx, hy, zb + 3.5, 0.55, 0.7)
    lugs = [box(hx + s * 2.0 - 0.5, hx + s * 2.0 + 0.5, hy - 0.5, hy + 0.5, zb + 1.2, zb + 2.6) for s in (-1, 1)]
    # ---- alcove: a raised dais at the back right with an edge beam, a hanging scroll and a vase
    ax0, ay0 = 3.0, iy1 - 5.0
    dais = box(ax0, ix1 + 0.1, ay0, iy1 + 0.1, FLOOR - 0.2, Z_IN + 1.6)
    beam = box(ax0 - 0.3, ix1 + 0.1, ay0 - 0.3, ay0 + fdm_min(1.0, 1.2), Z_IN, Z_IN + 1.9)
    post = box(ax0 - 0.3, ax0 + 1.4, ay0 - 0.3, iy1 + 0.1, Z_IN, hw)            # alcove post
    st = fdm_min(0.6, 1.0)
    scx = (ax0 + 1.4 + ix1) / 2
    scroll = box(scx - 2.4, scx + 2.4, iy1 - st, iy1 + 0.1, Z_IN + 5.0, Z_IN + 22.0)
    rr = fdm_min(0.6, 0.8)
    rollers = [cyl_x(iy1 - rr, z, rr, scx - 3.0, scx + 3.0) for z in (Z_IN + 5.0, Z_IN + 22.0)]
    vase = cyl(ax0 + 3.2, ay0 + 2.4, Z_IN + 1.5, 1.2, 3.2, r2=0.7) + cyl(ax0 + 3.2, ay0 + 2.4, Z_IN + 4.5, 0.8, 0.8)
    stem = rod((ax0 + 3.2, ay0 + 2.4, Z_IN + 5.0), (ax0 + 3.9, ay0 + 2.0, Z_IN + 8.0), config.r_haft(0.45))
    body = U([body, floor, frame, ash, kettle, lid] + lugs + [dais, beam, post, scroll] + rollers + [vase, stem])
    house = body.translate((CX, CY, 0))

    # ---- veranda along the front, on a stone footing (world coordinates from here on)
    x0w, x1w, yfw = CX - w / 2, CX + w / 2, CY - d / 2
    vy0 = yfw - 6.0
    deck = box(x0w, x1w, vy0, yfw + 0.1, 0, Z_IN)
    dg = [box(x - g / 2, x + g / 2, vy0 - 1, yfw, Z_IN - 0.3, Z_IN + 1) for x in np.arange(x0w + 2.4, x1w - 0.5, 2.4)]
    deck = D(deck, dg)
    nosing = box(x0w, x1w, vy0 - 0.5, vy0 + 1.2, Z_IN - 1.4, Z_IN)
    footing = [box(xa, min(xa + 5.6, x1w), vy0 - 0.4, vy0 + 1.0, 0, 2.2) for xa in np.arange(x0w, x1w - 0.5, 6.0)]

    # ---- garden: raked gravel, stepping-stone path, crawl-entrance step stones, lantern, basin
    za = fdm_pick(1.0, 1.6)
    apron = box(-25.3, 25.3, -25.3, 25.3, 0, za)
    rp, rw, rd = fdm_pick(1.6, 2.4), fdm_pick(0.6, 1.0), fdm_pick(0.4, 0.5)
    rakes = [box(-25.4, 25.4, y - rw / 2, y + rw / 2, za - rd, za + 1) for y in np.arange(-24.0, 25.0, rp)]
    keep = box(x0w - 0.5, 26, vy0 - 1.0, 26, -1, 5)                             # no raking under the house
    apron = D(apron, [U(rakes) - keep])
    zcr = CY + (-cu)                                                             # crawl entrance centre (world y)
    stones = [
        _stone(-20.5, -21.0, 2.6, 2.1, za + 1.2, rng),
        _stone(-15.8, -16.4, 2.4, 2.0, za + 1.2, rng),
        _stone(-13.6, -10.2, 2.5, 2.1, za + 1.2, rng),
        _stone(-15.4, -4.2, 2.3, 2.0, za + 1.2, rng),
        _stone(-15.0, 2.0, 2.4, 2.1, za + 1.4, rng),
        _stone(-8.6, -20.0, 2.3, 1.9, za + 1.2, rng),                            # branch to the veranda
        _stone(-2.4, -21.3, 2.2, 1.9, za + 1.2, rng),
        _stone(-17.3, 15.6, 2.0, 1.8, za + 1.2, rng),                            # front stone at the basin
    ]
    step_hi = box(x0w - 4.6, x0w + 0.1, zcr - 3.2, zcr + 3.2, 0, Z_IN - 1.0)        # tall shoe stone at the crawl entrance
    step_lo = _stone(x0w - 8.4, zcr - 0.6, 2.3, 2.5, za + 1.4, rng)
    door_step = box(CX + du - 4.0, CX + du + 4.0, vy0 - 3.8, vy0 - 0.3, 0, 3.0)    # step up to the veranda
    lantern = _lantern(-21.0, -9.0)
    basin = _basin(-20.6, 19.8)
    moss = _pits(-25.3, -12.0, 10.0, 25.3, za + 0.01, rng, density=0.15)
    walls_piece = U([D(apron, [moss]), house, deck, nosing] + footing + stones + [step_hi, step_lo, door_step, lantern, basin])

    # ---- roof: tiled hip-and-gable with lifted corners; board grooves in the gable triangles
    rng_r = np.random.default_rng(seed + 1)
    roof, info = hip_roof(w, d, hw, rng_r, kind="tile", gable=7.0, oe=OE, s0=0.5, s1=1.5, p=1.6,
                          lift=1.6, ridge_rise=2.0)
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
    roof = D(roof, cuts).translate((CX, CY, 0))
    return {"walls": walls_piece, "roof": roof}


jp_teahouse.open_view = (("roof",),)

JP_TEAHOUSE = {
    "jp_teahouse": ("Teahouse", (2, 2), jp_teahouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_teahouse.py",
#  "items": [
#   {"id": "village:jp_teahouse", "name": "Teahouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_teahouse.jpg", "function": "jp_teahouse",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///

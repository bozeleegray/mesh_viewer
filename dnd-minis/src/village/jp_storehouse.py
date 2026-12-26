"""Japan-Inspired Village (#230): Plastered Storehouse (#241, `jp_storehouse`, 2x2).

A fireproof storehouse: thick (3.2 mm) white plaster walls on a dressed-stone plinth, with a dark
tiled lower band in which square tiles are set diagonally between raised plaster joints, a moulded
plaster band above it and a stepped plaster cornice under the eaves. The heavy door sits in a
three-step plaster surround; its two thick stepped-edge plaster leaves stand open flat against the
wall and a plank inner door is slid half aside. Small barred windows with plaster shutters on the side and back walls. Inside: floorboards, stacked chests, rice bales
and storage jars. A removable round-tile hip-and-gable roof with a near-full gable (curved roof kit,
vkit_hip.hip_roof, #136) carries a raised crest disc on each gable. Two pieces: walls (with base
plate and interior) and roof. Original design; not a copy of a specific building."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.jp_farmhouse import _pits
from village.vkit import DRESS, FLOOR, D, U, box, cyl, cyl_x, floorboards, on_face, prism, rod, shell
from village.vkit_hip import gable_outline, hip_roof
from village.vkit_masonry import ashlar_texture

W_, D_, HW = 32.0, 26.0, 36.0          # wall shell
TK = 3.2                               # thick plaster walls
CX, CY = 1.0, 2.5                      # house centre on the plate (yard to the front)
ZP = 3.2                               # top of the stone plinth (walls start here)
ZT = 13.0                              # top of the tiled lower band
OE = 3.6
DW, DH = 12.0, 31.0                    # door opening (front)
LEAF_OPEN = 40.0                       # door leaves: degrees off the wall plane


def _tile_band(L, z0, z1):
    """Face-local diagonal tile band: a proud slab carrying raised plaster joints at +-45 degrees."""
    pr = fdm_pick(0.5, 0.6)
    slab = box(-L / 2, L / 2, -pr, 0.05, z0, z1)
    jr = fdm_pick(0.35, 0.55)                      # joint radius (half round)
    pitch = fdm_pick(3.0, 3.6)
    joints = []
    h = z1 - z0
    for s in (-1, 1):
        for c in np.arange(-L / 2 - h, L / 2 + h, pitch):
            a = np.array([c, -pr, z0])
            b = np.array([c + s * h, -pr, z1])
            joints.append(rod(a, b, jr, seg=8))
    joints = U(joints) ^ box(-L / 2, L / 2, -pr - 1, 0.05, z0, z1)
    cap = box(-L / 2, L / 2, -pr - fdm_pick(0.5, 0.7), 0.05, z1, z1 + fdm_min(0.9, 1.2))   # moulded band
    return U([slab, joints, cap])


def _cornice(L, z):
    """Stepped plaster cornice under a wall top at z: three courses each 0.6 mm further out, set low enough to
    clear the falling underside of the roof (#1649)."""
    st = fdm_pick(0.6, 0.8)
    z -= 3 * st + 0.2
    return U([box(-L / 2 - k * st, L / 2 + k * st, -(k + 1) * st, 0.05, z - 3.6 + k * 1.2, z) for k in range(3)])


def _barred_window(u, z0, w=5.0, h=4.0, side=1):
    """Face-local small window: plaster frame, three square bars, a thick plaster shutter standing
    open square to the wall on the `side` (+1 / -1 along the face) edge of the frame, its stepped
    inner face (the face that closes over the window) turned toward the opening (detail pass #551:
    flat shutters crowded the paired windows). Returns (cut, add)."""
    cut = box(u - w / 2, u + w / 2, -0.1, TK + 0.1, z0, z0 + h)
    fr = fdm_pick(0.8, 1.1)
    frame = box(u - w / 2 - fr, u + w / 2 + fr, -0.7, 0.05, z0 - fr, z0 + h + fr) - box(u - w / 2, u + w / 2, -1, 1, z0, z0 + h)
    bw = fdm_pick(0.7, 1.0)
    bars = [box(x - bw / 2, x + bw / 2, 0.6, 0.6 + bw, z0 - 0.05, z0 + h + 0.05) for x in np.linspace(u - w / 2 + 1.25, u + w / 2 - 1.25, 3)]
    st = fdm_pick(1.0, 1.3)
    xh = u + side * (w / 2 + fr)                          # hinge line: the frame's outer edge
    x0, x1 = sorted((xh, xh + side * st))
    shutter = box(x0, x1, -0.7 - w - 0.3, -0.65, z0 - 0.5, z0 + h + 0.5)
    lp = fdm_pick(0.5, 0.7)
    lx0, lx1 = sorted((xh - side * lp, xh + side * 0.05))
    lip = box(lx0, lx1, -0.7 - w + 0.3, -1.3, z0 + 0.1, z0 + h - 0.1)
    return cut, U([frame, shutter, lip] + bars)


def _door(u):
    """Face-local stepped door surround, two open plaster leaves, a half-slid plank inner door.
    The roof's eave shelters it: a hood of its own would stand in the roof (#1649). Returns (cut, add)."""
    z0 = FLOOR
    cut = box(u - DW / 2, u + DW / 2, -0.1, TK + 0.1, z0, z0 + DH)
    st = fdm_pick(1.0, 1.2)
    sp = fdm_pick(0.6, 0.8)
    rings = []
    for k in range(3):
        g = (3 - k) * st
        out = (k + 1) * sp
        top = min(z0 + DH + g, HW if out <= DRESS else HW - out - 0.2)      # below the underside of the roof
        rings.append(box(u - DW / 2 - g, u + DW / 2 + g, -out, 0.05, ZP - 0.1, top)
                     - box(u - DW / 2, u + DW / 2, -5, 1, z0 - 1, z0 + DH))
    # two thick leaves swung open 40 degrees off the wall (detail pass #551: standing flat against
    # the wall they read as pilasters), hinged at the outer edge of the front surround ring, standing
    # on the stone landing; each carries a two-step raised panel and a handle on its outer face
    lt = fdm_pick(1.6, 1.8)
    wl = DW / 2 - 0.5
    zb = 2 * FLOOR - ZP                                    # landing top (world FLOOR) in local z
    leaves = []
    for s in (-1, 1):
        leaf = box(0, wl, -lt, 0, zb - 0.2, z0 + DH - 0.5)
        step1 = box(0.8, wl - 0.8, -lt - sp, -lt + 0.05, zb + 1.6, z0 + DH - 1.6)
        step2 = box(1.6, wl - 1.6, -lt - 2 * sp, -lt - sp + 0.05, zb + 3.0, z0 + DH - 3.0)
        hx = wl - 1.4
        handle = box(hx - 0.6, hx + 0.6, -lt - 2 * sp - fdm_pick(0.8, 1.0), -lt - 2 * sp + 0.05, z0 + 13.0, z0 + 15.5)
        lf = U([leaf, step1, step2, handle])
        if s < 0:
            lf = lf.mirror((1, 0, 0)).rotate((0, 0, LEAF_OPEN))
        else:
            lf = lf.rotate((0, 0, -LEAF_OPEN))
        # hinge set 0.4 mm into the surround ring: a leaf edge that only touches the ring's corner
        # along a line slices into false layers (see the FDM thin-feature audit notes)
        leaves.append(lf.translate((u + s * (DW / 2 + st - 0.4), -3 * sp + 0.4, 0)))
    # inner plank door, slid half aside inside the opening, recessed from the outer face
    yi = TK - fdm_pick(1.0, 1.3)
    plank = box(u, u + DW / 2 + 0.6, yi, TK + 0.05, z0, z0 + DH - 0.1)
    g = fdm_pick(0.34, 0.6)
    plank = D(plank, [box(x - g / 2, x + g / 2, yi - 0.1, yi + 0.3, z0 - 0.1, z0 + DH) for x in np.arange(u + 1.8, u + DW / 2, 1.8)])
    return cut, U([*rings, *leaves, plank])


def _interior(rng):
    ix, iy = W_ / 2 - TK, D_ / 2 - TK
    parts = []
    # stacked chests along the back wall: lid seam, iron corner plates and a lock plate (#551)
    fo = fdm_pick(0.25, 0.5)
    for i, (x, n) in enumerate(((-ix + 4.0, 2), (-ix + 11.0, 1), (ix - 4.5, 3))):
        for k in range(n):
            z = FLOOR + k * 3.95
            c = box(x - 3.0, x + 3.0, iy - 5.0, iy - 0.2, z, z + 4.0)
            seam = box(x - 3.1, x + 3.1, iy - 5.1, iy - 0.2, z + 3.0, z + 3.0 + fdm_pick(0.25, 0.4))
            c = c if config.FDM else D(c, [seam])     # FDM: no seam or corner plates (sub-line relief)
            bo = fdm_pick(0.2, 0.5)
            band = box(x - 3.0 - bo, x + 3.0 + bo, iy - 5.0 - bo, iy - 0.2, z + 1.4, z + 2.6)
            corners = [box(x + sx * 3.0 - 0.8, x + sx * 3.0 + 0.8, iy - 5.0 - fo, iy - 4.0, z + 0.1, z + 3.9)
                       for sx in (() if config.FDM else (-1, 1))]
            lock = box(x - 0.7, x + 0.7, iy - 5.0 - bo - fo, iy - 4.5, z + 2.2, z + 3.6)
            parts += [c, band, lock] + corners
    # rice bales (bound straw cylinders) on the left
    for y, z in ((-2.0, FLOOR + 1.9), (2.4, FLOOR + 1.9), (0.2, FLOOR + 5.4)):
        bale = cyl_x(y, z, 2.0, -ix + 0.4, -ix + 7.0)
        ties = [cyl_x(y, z, 2.3, xx - 0.4, xx + 0.4) for xx in (-ix + 1.8, -ix + 5.6)]
        # straw: shallow lengthwise grooves round the bale, and a domed straw cap at the open end
        gr = fdm_pick(0.25, 0.45)
        straw = [cyl_x(y + 2.0 * math.cos(t), z + 2.0 * math.sin(t), gr, -ix + 0.6, -ix + 6.8, seg=8)
                 for t in np.linspace(0, 2 * math.pi, 0 if config.FDM else 14, endpoint=False)]
        cap = Manifold.sphere(1.0, 16).scale((0.6, 1.8, 1.8)).translate((-ix + 7.0, y, z))
        parts += [D(bale, straw) if straw else bale, cap] + ties
    # storage jars on the right, clear of the door path
    for x, y in ((ix - 3.0, -4.0), (ix - 3.2, 0.2), (ix - 7.0, -5.2)):
        jar = Manifold.sphere(1.0, config.seg(32)).scale((2.2, 2.2, 2.6)).translate((x, y, FLOOR + 2.5)) ^ box(x - 3, x + 3, y - 3, y + 3, FLOOR - 0.1, FLOOR + 4.6)
        parts += [jar, cyl(x, y, FLOOR + 4.4, 1.2, 0.9), cyl(x, y, FLOOR + 5.2, 1.5, 0.6)]
    return U(parts)


def _walls(rng):
    w, d = W_, D_
    # base plate: packed earth yard, a stone path to the door, the stone plinth under the walls
    za = fdm_pick(1.2, 1.8)
    plate = box(-25.3, 25.3, -25.3, 25.3, 0, za) - _pits(-25.0, 25.0, -25.0, 25.0, za, rng, density=0.18)
    path = [box(CX - 4.5 + 0.8 * (k % 2), CX + 4.5 - 0.8 * (k % 2), -24.6 + 3.8 * k, -24.6 + 3.8 * k + 3.3, 0, za + 0.4)
            for k in range(2)]
    # stone landing in front of the door, wide enough for the swung leaves to stand on (#551): three
    # dressed slabs split by joint grooves, one step below the threshold
    lw = DW / 2 + 1.0 + DW / 2 + 0.3
    ly0 = CY - d / 2 - 7.6
    step = box(CX - lw, CX + lw, ly0, CY - d / 2 + 0.1, 0, FLOOR)
    jg = fdm_pick(0.4, 0.6)
    step = D(step, [box(CX + xj - jg / 2, CX + xj + jg / 2, ly0 - 1, CY - d / 2 + 1, FLOOR - 0.4, FLOOR + 1)
                    for xj in (-lw / 3, lw / 3)])
    plinth = box(-w / 2 - 0.8, w / 2 + 0.8, -d / 2 - 0.8, d / 2 + 0.8, 0.6, ZP)
    texs = []
    for i, face in enumerate(("front", "right", "back", "left")):
        L = w + 1.6 if face in ("front", "back") else d + 1.6
        tex = ashlar_texture(L, 0.6, ZP, rng, parity=i % 2, quoins=False, drafted=False, course=(2.6, 2.7))
        texs.append(on_face(tex, face, w + 1.6, d + 1.6))
    plinth = U([plinth] + texs)

    body = shell(w, d, HW, t=TK, floor=FLOOR)
    body = U([body, box(-w / 2 + 0.01, w / 2 - 0.01, -d / 2 + 0.01, d / 2 - 0.01, 0, FLOOR)])
    cuts, adds = [], []
    dcut, dadd = _door(0.0)
    for face in ("front", "right", "back", "left"):
        L = w if face in ("front", "back") else d
        band = _tile_band(L, ZP, ZT)
        cor = _cornice(L, HW)
        fc, fa = [], [band, cor]
        if face == "front":
            fc.append(dcut)
            band_cut = box(-DW / 2 - 3.4, DW / 2 + 3.4, -5, 1, ZP - 1, ZT + 2)
            fa = [D(band, [band_cut]), cor, dadd]
        else:
            wins = {"right": [(-4.75, 24.0, -1), (4.75, 24.0, 1)], "back": [(-7.0, 24.0, -1), (7.0, 24.0, 1)],
                    "left": [(0.0, 24.0, 1)]}[face]
            for u, z, sd in wins:
                c, a = _barred_window(u, z, side=sd)
                fc.append(c)
                fa.append(a)
        cuts += [on_face(c, face, w, d) for c in fc]
        adds += [on_face(a, face, w, d) for a in fa]
    body = D(body, cuts)
    body = U([body] + adds)
    body = D(body, [floorboards(w, d, FLOOR, t=TK)])
    body = U([body, _interior(rng)])
    house = body.translate((CX, CY, ZP - FLOOR))
    plinth = plinth.translate((CX, CY, 0))
    return U([plate, plinth, house, step] + path)


def _roof(seed):
    rng = np.random.default_rng(seed + 1)
    roof, info = hip_roof(W_, D_, HW, rng, kind="tile", gable=OE + TK + 1.0, oe=OE, t=TK, s0=0.55, s1=1.3, p=1.6,
                          lift=0.8, ridge_rise=1.6)
    Xg = info["gable_x"]
    outline = gable_outline(info)
    zs = [z for _, z in outline]
    zc = min(zs) + 0.42 * (max(zs) - min(zs))
    pr = fdm_pick(0.5, 0.7)
    crest = []
    gd = fdm_pick(0.3, 0.45)
    for sg in (-1, 1):
        xo = sg * Xg
        x0, x1 = (xo - 0.5, xo + pr) if sg > 0 else (xo - pr, xo + 0.5)
        disc = cyl_x(0, zc, 2.4, x0, x1)
        xf = x1 if sg > 0 else x0                       # outer face of the disc
        ring = cyl_x(0, zc, 1.6, xf - gd, xf + gd) - cyl_x(0, zc, 1.6 - fdm_pick(0.4, 0.6), xf - 1, xf + 1)
        crest.append(disc - ring)
    roof = U([roof] + crest)
    return roof.translate((CX, CY, ZP - FLOOR))


def jp_storehouse(seed=241):
    rng = np.random.default_rng(seed)
    return {"walls": _walls(rng), "roof": _roof(seed)}


jp_storehouse.open_view = (("roof",),)
jp_storehouse.open_el = 70.0           # look down past the 36 mm walls onto the floor (#551)

JP_STOREHOUSE = {
    "jp_storehouse": ("Plastered Storehouse", (2, 2), jp_storehouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_storehouse.py",
#  "items": [
#   {"id": "village:jp_storehouse", "name": "Plastered Storehouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_storehouse.jpg", "function": "jp_storehouse",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///

"""Japan-Inspired Village (#230): Plastered Storehouse (#241, `jp_storehouse`, 2x2).

A fireproof storehouse: thick (3.2 mm) white plaster walls on a dressed-stone plinth, with a dark
tiled lower band in which square tiles are set diagonally between raised plaster joints, a moulded
plaster band above it and a stepped plaster cornice under the eaves. The heavy door sits in a
three-step plaster surround; its two thick stepped-edge plaster leaves stand open flat against the
wall and a plank inner door is slid half aside. Small barred windows with plaster shutters on the side and back walls. Inside: floorboards, stacked chests, rice bales
and storage jars. A removable round-tile hip-and-gable roof with a near-full gable (curved roof kit,
vkit_hip.hip_roof, #136) covers it. Two pieces: walls (with base
plate and interior) and roof. Original design; not a copy of a specific building.

Detail pass 2 (#21): the roof's blank fascia carries a row of rafter ends under a moulded band and a disc on the end of
every tile column; ridge-end tiles with a boss and scrolls, bargeboards and a carved pendant on the gables. On the walls
iron hooks on plaster bosses, a fire ladder hung along the back, and a patch on the right where the plaster has fallen off
the bamboo lath. In the yard a staved rain butt with a pyramid of fire buckets, a stack of rice bales waiting to go in,
a pebble drip line under the eaves and moss at the plinth."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.jp_farmhouse import _pits
from village.vkit import DRESS, FLOOR, D, U, box, cyl, cyl_x, floorboards, on_face, prism, rod, shell
from village.jp_gate import _ball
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


def _bale(y, z, x0, x1):
    """Straw rice bale lying along X, open end toward +X: lengthwise straw grooves, two rope ties, a domed end."""
    gr = 0.25
    m = cyl_x(y, z, 2.0, x0, x1)
    if not config.FDM:
        m = D(m, [cyl_x(y + 2.0 * math.cos(t), z + 2.0 * math.sin(t), gr, x0 + 0.2, x1 - 0.2, seg=8)
                  for t in np.linspace(0, 2 * math.pi, 14, endpoint=False)])
    return U([m, _ball(x1, y, z, 0.6, 1.8, 1.8)] + [cyl_x(y, z, fdm_pick(2.3, 2.45), xx - fdm_pick(0.4, 0.65), xx + fdm_pick(0.4, 0.65)) for xx in (x0 + 1.4, x1 - 1.4)])


def _hook(u, z):
    """Face-local iron hook on a round plaster boss, where ladders and wet matting are hung against fire."""
    boss = Manifold.cylinder(0.75, fdm_pick(1.3, 1.5), fdm_pick(0.85, 1.0), 20).rotate((90, 0, 0)).translate((u, 0.05, z))
    if config.FDM:
        return boss
    return U([boss, rod((u, -0.5, z), (u, -1.7, z), 0.4, 10), rod((u, -1.7, z), (u, -1.7, z + 1.3), 0.4, 10), _ball(u, -1.7, z, 0.4, seg=10)])


def _ladder(u0, u1, z):
    """Face-local ladder hung on its side along the wall, half sunk in the plaster so it prints as relief."""
    q = fdm_pick(0.55, 0.75)
    rails = [cyl_x(-0.35, zz, q, u0, u1, 12) for zz in (z, z + 3.8)]
    return U(rails + [box(u - q * 0.8, u + q * 0.8, -0.7, 0.05, z, z + 3.8) for u in np.arange(u0 + 1.6, u1 - 0.8, fdm_pick(2.6, 3.2))])


def _fallen_plaster(u, z, rng):
    """Face-local patch where the plaster has dropped off, the bamboo lath showing, with cracks running out of it.
    Returns (cut, add)."""
    dp = 1.1
    lobes = [(0, 0, 3.0, 2.3), (-2.0, 1.4, 2.0, 1.7), (1.9, -1.3, 2.3, 1.6), (1.2, 1.7, 1.6, 1.3)]
    hole = U([Manifold.cylinder(dp + 1, 1.0, 1.0, 9).rotate((90, 0, 0)).scale((a, 1, b)).translate((u + du, dp, z + dz)) for du, dz, a, b in lobes])
    lr, pv, ph = fdm_pick((0.4, 1.25, 1.9), (0.6, 2.1, 2.6))
    lath = [cyl(x, dp - 0.05, z - 5, lr, 10, 10) for x in np.arange(u - 5, u + 5, pv)]
    lath += [cyl_x(dp - 0.3, zz, lr, u - 6, u + 6, 10) for zz in np.arange(z - 4, z + 4, ph)]
    add = U(lath) ^ hole ^ box(u - 9, u + 9, 0.05, 3, z - 9, z + 9)
    cuts = [hole]
    if not config.FDM:
        for du, dz, ang in ((-3.4, 2.4, 140), (3.8, -1.6, -25), (1.6, 2.6, 70), (-2.0, -1.8, 215)):
            p = np.array([u + du, z + dz])
            a = math.radians(ang)
            for _ in range(4):
                q = p + rng.uniform(0.9, 1.5) * np.array([math.cos(a), math.sin(a)])
                cuts.append(rod((p[0], -0.05, p[1]), (q[0], -0.05, q[1]), 0.24, 6))
                p, a = q, a + rng.uniform(-0.8, 0.8)
    return U(cuts), add


def _rain_butt(x, y, z):
    """Staved rain butt with a plank lid carrying a pyramid of fire buckets."""
    R, h = 3.2, 5.6
    tub = cyl(x, y, z - 0.3, R - 0.3, h + 0.3, 40, r2=R)
    if not config.FDM:
        tub = D(tub, [cyl(x + R * math.cos(t), y + R * math.sin(t), z + 0.3, 0.22, h, 6) for t in np.linspace(0, 2 * math.pi, 18, endpoint=False)])
    hp = fdm_pick(0.3, 0.45)
    parts = [tub] + [cyl(x, y, z + zz, R - 0.3 + 0.3 * zz / h + hp, fdm_pick(0.8, 1.1), 40) for zz in (0.9, 3.9)]
    parts.append(box(x - 3.3, x + 3.3, y - 2.6, y + 2.6, z + h - fdm_pick(0.05, 0.5), z + h + 1.0))

    def bucket(bx, by, bz):
        """Bucket standing upside down, so that it stays dry and prints without a hollow."""
        return U([cyl(bx, by, bz - 0.1, 1.45, 2.3, 24, r2=1.15), cyl(bx, by, bz - 0.1, 1.45 + fdm_pick(0.25, 0.4), 0.8, 24)])
    z1 = z + h + 1.0
    parts += [bucket(x + dx, y + dy, z1) for dx in (-1.5, 1.5) for dy in (-1.35, 1.35)]
    parts += [box(x - 1.5, x + 1.5, y - 1.35, y + 1.35, z1 - 0.1, z1 + 2.2), bucket(x, y, z1 + 2.2)]
    return U(parts)


def _yard(rng, za):
    """Rain butt, waiting rice bales, the pebble drip line under the eaves and moss at the plinth."""
    parts = [_rain_butt(-20.3, -18.6, za)]
    parts += [_bale(y, za + z, 17.0, 23.6) for y, z in ((-20.6, 1.8), (-16.4, 1.8), (-18.5, 5.2))]
    parts.append(box(17.6, 23.0, -20.0, -17.0, za - 0.1, za + 3.6))          # no slot between the bales
    hx, hy = W_ / 2 + 2.6, D_ / 2 + 2.6
    line = [(CX + s * hx, v) for s in (-1, 1) for v in np.arange(CY - hy + 2.0, CY + hy, 1.55)]
    line += [(v, CY + hy) for v in np.arange(CX - hx, CX + hx + 0.1, 1.55)]
    for x, y in line:
        q = rng.uniform(0.75, 1.15)
        parts.append(_ball(x + rng.uniform(-0.25, 0.25), y + rng.uniform(-0.25, 0.25), za, q, q * rng.uniform(0.7, 1.0), 0.6, seg=12).rotate((0, 0, 0)))
    for x, y in ((CX - 17.0, CY - 14.0), (CX + 17.0, CY - 13.8), (CX - 17.2, CY + 6.0), (CX + 17.0, CY + 9.0), (-22.0, 14.0), (22.5, 3.0), (-23.0, -3.0)):
        for _ in range(4):
            q = rng.uniform(0.9, 1.7)
            parts.append(_ball(x + rng.uniform(-1.2, 1.2), y + rng.uniform(-1.2, 1.2), za - 0.1, q, q, q * 0.6, seg=14))
    return U(parts) ^ box(-25.0, 25.0, -25.0, 25.0, za - 0.4, 60)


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
        parts.append(_bale(y, z, -ix + 0.4, -ix + 7.0))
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
            if face == "back":
                fa.append(_ladder(-12.5, 11.0, 15.4))
                fa += [_hook(u, 20.6) for u in (-10.0, 0.0, 10.0)]
            elif face == "right":
                c, a = _fallen_plaster(5.2, 18.6, rng)
                fc.append(c)
                fa.append(a)
                fa += [_hook(u, 18.6) for u in (-9.6, -3.6)]
            else:
                fa += [_hook(u, 18.6) for u in (-9.6, -3.2, 3.2, 9.6)]
        cuts += [on_face(c, face, w, d) for c in fc]
        adds += [on_face(a, face, w, d) for a in fa]
    body = D(body, cuts)
    body = U([body] + adds)
    body = D(body, [floorboards(w, d, FLOOR, t=TK)])
    body = U([body, _interior(rng)])
    house = body.translate((CX, CY, ZP - FLOOR))
    plinth = plinth.translate((CX, CY, 0))
    return U([plate, plinth, house, step, _yard(rng, za)] + path)


def _eaves(info):
    """Dressing of the deep fascia: a row of rafter ends on 45-degree feet, a moulded band above them and a round
    end disc on every tile column (the columns and the corner lift are laid out as in vkit_hip.hip_roof)."""
    A, B, z0, zt = info["A"], info["B"], info["eave_z"], info["eave_z"] + info["fascia"]
    pr, pitch, wr = fdm_pick((0.7, 2.45, 1.3), (0.9, 3.2, 1.7))
    zr, zb = z0 + 0.5, z0 + 3.0
    pc, rd, dl = fdm_pick(2.2, 2.6), fdm_pick(0.9, 1.1), 3.0 * OE
    parts = []
    for face, half in (("front", A), ("back", A), ("right", B), ("left", B)):
        n = int((2 * half - 1.6) // pitch)
        fs = []
        for x in (np.arange(n) - (n - 1) / 2) * pitch:
            fs.append(prism([(0.3, zr - 0.3), (-pr, zr + pr), (-pr, zb + 0.1), (0.3, zb + 0.1)], x - wr / 2, x + wr / 2))
        q = pr + 0.3
        fs.append(prism([(0.3, zb - 0.3), (0.0, zb), (-q, zb + 0.3), (-q, zb + 1.2), (0.0, zb + 1.2 + q * 0.6), (0.3, zb + 1.2 + q * 0.6)], -half - q, half + q))
        for c in np.arange(-half + pc / 2, half - pc / 4, pc):
            z = float(info["H"](0.0)) + 0.8 * max(0.0, 1 - (half - abs(c)) / dl) ** 2
            fs.append(Manifold.cylinder(fdm_pick(0.9, 1.5), rd, rd, 20).rotate((90, 0, 0)).translate((c, fdm_pick(0.4, 0.9), z)))
        parts.append(on_face(U(fs), face, 2 * A, 2 * B))
    return U(parts)


def _gable_trim(info, outline):
    """Bargeboards following the curved gable, a carved pendant at the apex, and ridge-end tiles with boss and scrolls."""
    Xg, zr = info["gable_x"], info["ridge_under"]
    n = len(outline) // 2
    side = [(y, z) for y, z in outline[:n + 1]]                 # one side, eave to ridge (y falls to 0)
    bw, pr = fdm_pick(1.4, 1.8), fdm_pick(0.7, 0.9)
    parts = []
    for sg in (-1, 1):
        def slab(poly, e0, e1):
            return prism(poly, *sorted((sg * (Xg + e0), sg * (Xg + e1))))
        for m in (1, -1):
            for (ya, za), (yb, zb) in zip(side[:-1], side[1:]):
                parts.append(Manifold.batch_hull([slab([(m * y - 0.02, z - bw), (m * y + 0.02, z - bw), (m * y + 0.02, z), (m * y - 0.02, z)], -0.4, pr)
                                                  for y, z in ((ya, za), (yb, zb))]))
        def disc(y, z, q, e):
            return cyl_x(y, z, q, *sorted((sg * (Xg - 0.4), sg * (Xg + e))), 24)
        # pendant under the apex: two lobes and a drop
        z = zr - 2.6
        parts += [disc(-0.75, z, 0.95, pr + 0.4), disc(0.75, z, 0.95, pr + 0.4), disc(0, z - 1.0, 0.85, pr + 0.4)]
        # ridge-end tile: a shield with a boss, a scroll at each foot
        parts.append(Manifold.batch_hull([disc(0, zr + 0.9, 1.7, 1.1), disc(-1.3, zr - 0.4, 0.8, 1.1), disc(1.3, zr - 0.4, 0.8, 1.1)]))
        parts += [disc(0, zr + 0.9, 0.9, 1.6), disc(-2.0, zr - 0.7, 0.85, 1.4), disc(2.0, zr - 0.7, 0.85, 1.4)]
    # a raised fillet along each side of the ridge
    q = fdm_pick(1.2, 1.4) + fdm_pick(0.35, 0.5)
    parts.append(prism([(-q + 0.5, zr - 0.5), (q - 0.5, zr - 0.5), (q, zr), (q, zr + fdm_pick(0.6, 0.8)), (-q, zr + fdm_pick(0.6, 0.8)), (-q, zr)], -Xg, Xg))
    return U(parts)


def _roof(seed):
    rng = np.random.default_rng(seed + 1)
    roof, info = hip_roof(W_, D_, HW, rng, kind="tile", gable=OE + TK + 1.0, oe=OE, t=TK, s0=0.55, s1=1.3, p=1.6,
                          lift=0.8, ridge_rise=1.6)
    roof = U([roof, _eaves(info), _gable_trim(info, gable_outline(info))])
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

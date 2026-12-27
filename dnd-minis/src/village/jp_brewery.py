"""Japan-Inspired Village (#230): Rice-Wine Brewery (#242, `jp_brewery`, 3x2).

A long brewery hall: white plaster walls over a dark board-clad lower band on a stone footing, under
a removable round-tile hip-and-gable roof with lifted corners (curved roof kit, vkit_hip.hip_roof,
#136). A cedar-ball sign (a shaggy sphere of clipped needles, dimpled all over) hangs from a bracket
arm by the entrance, where a wide plank door stands slid open under a heavy lintel. Inside, on a
packed-earth floor: three large hooped wooden vats with lids along the back wall, a plank walkway on
posts behind them with a ladder up to it, a pressing box with a long lever beam weighted by stones,
a row of small casks on a rack and a ladle on a vat lid. Outside: a pyramid of stacked barrels lying
on chocks, two upright barrels and a handcart. Two pieces: walls (plate, yard, hall and interior)
and roof. Original design; not a copy of a specific building."""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.jp_farmhouse import _pits, _sliding_door
from village.vkit import FLOOR, T, D, U, box, cyl, cyl_x, cyl_y, on_face, prism, rod, shell
from village.vkit_fit import make_room
from village.vkit_hip import gable_outline, hip_roof
from village.vkit_masonry import lattice_screen, plaster_timber_texture

HX, HY = 38.1 - 0.3, 25.4 - 0.3
W_, D_, HW = 58.0, 30.0, 40.0
CX, CY = 0.0, 4.5
OE = 4.0
DU, DW = -10.0, 14.0                   # entrance (front face): centre, width
ZB = 12.0                              # top of the board-clad lower band


def _za():
    return fdm_pick(1.2, 1.8)


def _board_band(L, z0, z1):
    """Face-local dark board cladding: vertical boards with grooves and a capping batten."""
    pr = fdm_pick(0.5, 0.6)
    slab = box(-L / 2, L / 2, -pr, 0.05, z0, z1)
    g = fdm_pick(0.34, 0.6)
    grooves = [box(x - g / 2, x + g / 2, -pr - 0.1, -pr + 0.3, z0 - 0.1, z1 + 0.1) for x in np.arange(-L / 2 + 2.0, L / 2 - 0.5, 2.0)]
    cap = box(-L / 2, L / 2, -pr - 0.5, 0.05, z1 - 0.1, z1 + fdm_min(1.0, 1.2))
    return U([D(slab, grooves), cap])


def _cedar_ball(x, y, z, r, rng):
    """Shaggy ball of clipped cedar needles: a core sphere bristling with tapered needle tufts
    (rounded bumps in `--fdm`), its underside a 45-degree cone so it prints hanging without support."""
    sg = config.seg(48)
    core = Manifold.sphere(r * 0.88, sg)
    tip = Manifold.sphere(0.4, 12).translate((0, 0, -r * 1.36))
    core = Manifold.batch_hull([core, tip])
    tufts = []
    n = 150 if not config.FDM else 46
    k = 0
    while len(tufts) < n and k < 4000:
        k += 1
        v = rng.normal(size=3)
        v /= np.linalg.norm(v)
        if v[2] < -0.55:
            continue                                        # the cone underside stays smooth
        if config.FDM:
            tufts.append(Manifold.sphere(0.9, 12).translate(tuple(v * (r * 0.9))))
            continue
        h = rng.uniform(0.9, 1.4)
        th = np.degrees(np.arccos(np.clip(v[2], -1, 1)))
        ph = np.degrees(np.arctan2(v[1], v[0]))
        cone = Manifold.cylinder(h + 0.4, 0.65, 0.3, 8).translate((0, 0, r * 0.88 - 0.4)).rotate((0, th, ph))
        tufts.append(cone)
    return U([core] + tufts).translate((x, y, z))


def _barrel_lying(x, y, z, r, L, along="x"):
    """Barrel lying on its side (bulged staves, two hoops, flat heads) with its axis along x or y."""
    sg = config.seg(40)
    body = Manifold.sphere(1.0, sg).scale((L / 2 * 1.25, r * 1.1, r * 1.1)) ^ box(-L / 2, L / 2, -r * 1.3, r * 1.3, -r * 1.3, r * 1.3)
    body = body ^ Manifold.cylinder(L, r, r, sg).rotate((0, 90, 0)).translate((-L / 2, 0, 0))
    hp = fdm_pick(0.25, 0.35)
    hoops = [Manifold.cylinder(fdm_min(0.6, 1.0), r - 0.2 + hp, r - 0.2 + hp, sg).rotate((0, 90, 0)).translate((xx, 0, 0))
             for xx in (-L / 2 + 0.8, L / 2 - 0.8 - fdm_min(0.6, 1.0))]
    b = U([body] + hoops)
    if along == "y":
        b = b.rotate((0, 0, 90))
    return b.translate((x, y, z))


def _vat(x, y, z0, r, h):
    """Large hooped wooden vat with stave grooves, three hoops and a plank lid with a ladle."""
    sg = config.seg(64)
    body = cyl(x, y, z0 - 0.1, r, h + 0.1, sg, r2=r * 0.94)
    g = fdm_pick(0.34, 0.6)
    n = 28 if not config.FDM else 20
    staves = [rod((x + (r + 0.05) * np.cos(a), y + (r + 0.05) * np.sin(a), z0 + 0.3),
                  (x + (r * 0.94 + 0.05) * np.cos(a), y + (r * 0.94 + 0.05) * np.sin(a), z0 + h - 0.3), g / 2, 6)
              for a in np.linspace(0, 2 * np.pi, n, endpoint=False)]
    body = body if config.FDM else D(body, staves)
    hp = fdm_pick(0.3, 0.4)
    hoops = []
    for f in (0.12, 0.5, 0.86):
        rr = r + (r * 0.94 - r) * f
        hoops.append(cyl(x, y, z0 + h * f, rr + hp, fdm_min(0.8, 1.0), sg))
    lid = cyl(x, y, z0 + h - 0.05, r * 0.94 + 0.3, fdm_min(0.8, 1.2), sg)
    lg = [box(x - r, x + r, yy - g / 2, yy + g / 2, z0 + h + 0.3, z0 + h + 2) for yy in np.arange(y - r + 2.0, y + r - 1.0, 2.0)]
    lid = (lid if config.FDM else D(lid, lg)) ^ cyl(x, y, z0 + h - 0.1, r * 0.94 + 0.3, 3, sg)
    batten = box(x - 0.6, x + 0.6, y - r * 0.8, y + r * 0.8, z0 + h + 0.7, z0 + h + 1.5)
    # wooden spigot near the foot on the front, with a tap handle
    sr = fdm_pick(0.6, 0.75)
    spigot = cyl_y(x, z0 + 2.4, sr, y - r - 1.8, y - r + 1.0, 16) + cyl_y(x, z0 + 2.4, sr + 0.35, y - r - 2.4, y - r - 1.8, 16)
    tap = box(x - fdm_min(0.4, 0.6), x + fdm_min(0.4, 0.6), y - r - 1.3 - fdm_min(0.4, 0.6), y - r - 1.3 + fdm_min(0.4, 0.6), z0 + 2.4, z0 + 4.2)
    return U([body, lid, batten, spigot, tap] + hoops)


def _glyphs(u0, u1, z0, z1, y_face, n=3):
    """Face-local raised abstract brush marks (not real characters) in a column of n cells on a surface
    at depth y_face facing -y: each cell a short vertical stroke and two offset bars, reaching 1 mm
    into the surface behind them."""
    sw = fdm_min(0.45, 1.0)
    rel = fdm_pick(0.3, 0.5)
    hc = (z1 - z0) / n
    uc, wu = (u0 + u1) / 2, u1 - u0
    out = []
    for i in range(n):
        zc = z1 - (i + 0.5) * hc
        du = 0.12 * wu * (-1) ** i
        out.append(box(uc + du - sw / 2, uc + du + sw / 2, y_face - rel, y_face + 1.0, zc - 0.38 * hc, zc + 0.38 * hc))
        out.append(box(u0 + 0.15 * wu, u1 - 0.25 * wu, y_face - rel, y_face + 1.0, zc + 0.15 * hc, zc + 0.15 * hc + sw))
        out.append(box(u0 + 0.3 * wu, u1 - 0.12 * wu, y_face - rel, y_face + 1.0, zc - 0.25 * hc, zc - 0.25 * hc + sw))
    return U(out)


def _straw_cask(x, y, z0, r, h):
    """Straw-wrapped cask standing upright: straw grooves, two rope rings and six rope ties up the side,
    a lid, and a lettered label panel on the front (-y)."""
    sg = config.seg(40)
    body = cyl(x, y, z0 - 0.1, r * 0.92, h / 2 + 0.1, sg, r2=r) + cyl(x, y, z0 + h / 2, r, h / 2, sg, r2=r * 0.92)
    g = fdm_pick(0.3, 0.6)
    ng = 28 if not config.FDM else 14
    body = D(body, [rod((x + (r * 0.92 + 0.1) * np.cos(a), y + (r * 0.92 + 0.1) * np.sin(a), z0 + 0.4),
                        (x + (r + 0.1) * np.cos(a), y + (r + 0.1) * np.sin(a), z0 + h / 2), g / 2, 6)
                    for a in np.linspace(0, 2 * np.pi, ng, endpoint=False)] +
             [rod((x + (r + 0.1) * np.cos(a), y + (r + 0.1) * np.sin(a), z0 + h / 2),
                  (x + (r * 0.92 + 0.1) * np.cos(a), y + (r * 0.92 + 0.1) * np.sin(a), z0 + h - 0.4), g / 2, 6)
              for a in np.linspace(0, 2 * np.pi, ng, endpoint=False)])
    rr = fdm_pick(0.3, 0.45)
    rings = [cyl(x, y, z, r * 0.94 + rr, fdm_min(0.6, 1.0), sg) for z in (z0 + 0.7, z0 + h - 1.5)]
    ties = []
    for a in np.linspace(0, 2 * np.pi, 6, endpoint=False) + np.pi / 6:
        c, s_ = np.cos(a), np.sin(a)
        ties += [rod((x + r * 0.94 * c, y + r * 0.94 * s_, z0 + 1.0), (x + r * c, y + r * s_, z0 + h / 2), rr, 8),
                 rod((x + r * c, y + r * s_, z0 + h / 2), (x + r * 0.94 * c, y + r * 0.94 * s_, z0 + h - 1.2), rr, 8)]
    lid = cyl(x, y, z0 + h - 0.05, r * 0.85, fdm_min(0.6, 1.0), sg)
    label = (cyl(x, y, z0 + 2.0, r + 0.25, h - 4.0, sg) ^ box(x - 1.5, x + 1.5, y - r - 1, y, z0 + 2.0, z0 + h - 2.0))
    marks = _glyphs(x - 1.1, x + 1.1, z0 + 2.4, z0 + h - 2.4, y - r - 0.25, n=fdm_pick(2, 1))
    return U([body, lid, label, marks] + rings + ties)


def _rice_bale(x, y, z, r, L):
    """Straw rice bale lying with its axis along y: a rounded bundle with flattened ends and three rope bands."""
    sg = config.seg(32)
    bale = Manifold.sphere(1.0, sg).scale((r, L / 2 * 1.1, r)) ^ box(-r - 1, r + 1, -L / 2, L / 2, -r - 1, r + 1)
    bale = bale ^ cyl_y(0, 0, r, -L / 2, L / 2, sg)
    bands = [cyl_y(0, 0, r * 0.95 + fdm_pick(0.25, 0.35), yy - fdm_min(0.25, 0.5), yy + fdm_min(0.25, 0.5), sg) ^ Manifold.sphere(1.0, sg).scale((r + 0.5, L / 2 * 1.1 + 0.5, r + 0.5))
             for yy in (-L / 3, 0.0, L / 3)]
    return U([bale] + bands).translate((x, y, z))


def _steamer(x, y, zf):
    """Brick stove with a fire mouth, a cauldron rim and a two-tier round wooden rice steamer with a lid."""
    sg = config.seg(40)
    stove = box(x - 4.0, x + 4.0, y - 2.75, y + 2.75, zf - 0.1, zf + 5.0)
    g = fdm_pick(0.3, 0.6)
    stove = D(stove, [box(x - 5, x + 5, y - 3, y + 3, z - g / 2, z + g / 2) - box(x - 3.7, x + 3.7, y - 2.45, y + 2.45, z - 1, z + 1) for z in (() if config.FDM else (zf + 1.6, zf + 3.3))] +
              [box(x - 1.5, x + 1.5, y + 2.2, y + 3.0, zf + 0.5, zf + 2.8)])
    parts = [stove, cyl(x, y, zf + 5.0 - 0.05, 2.9, 0.8, sg)]
    z = zf + 5.7
    for _ in range(2):
        parts.append(cyl(x, y, z, 2.6, 2.4, sg))
        parts.append(cyl(x, y, z + 0.4, 2.6 + fdm_pick(0.25, 0.35), fdm_min(0.6, 1.0), sg))
        z += 2.4
    parts += [cyl(x, y, z - 0.05, 2.8, 0.8, sg), cyl(x, y, z + 0.7, 0.6, 0.8, 16)]
    return U(parts)


def _koji_rack(x0, x1, y0, y1, zf):
    """Rack of shallow koji trays on four corner posts."""
    pw = fdm_min(0.8, 1.0)
    posts = [box(x - pw / 2, x + pw / 2, yy - pw / 2, yy + pw / 2, zf - 0.1, zf + 12.6)
             for x in (x0 + pw / 2, x1 - pw / 2) for yy in (y0 + pw / 2, y1 - pw / 2)]
    tw = fdm_min(0.6, 1.0)
    tb = fdm_min(0.6, 1.0)
    trays = [box(x0 + 0.2, x1 - 0.2, y0 + 0.2, y1 - 0.2, z, z + tb + 0.6) - box(x0 + 0.2 + tw, x1 - 0.2 - tw, y0 + 0.2 + tw, y1 - 0.2 - tw, z + tb, z + 2)
             for z in (zf + 2.0, zf + 5.0, zf + 8.0, zf + 11.0)]
    return U(posts + trays)


def _press(x0, y0, zf, rng):
    """Pressing box with a long lever beam pivoted on a post, weighted by a hanging bundle of stones."""
    bx = box(x0, x0 + 7.0, y0, y0 + 6.0, zf - 0.1, zf + 5.0)
    g = fdm_pick(0.34, 0.6)
    bx = D(bx, [box(x0 - 0.1, x0 + 7.1, y0 - 0.2, y0 + 0.3, z - g / 2, z + g / 2) for z in (zf + 1.6, zf + 3.3)])
    spout = box(x0 + 3.0, x0 + 4.0, y0 - 1.6, y0 + 0.1, zf + 0.8, zf + 1.6)
    tub = cyl(x0 + 3.5, y0 - 2.8, zf - 0.1, 1.5, 1.8, config.seg(32)) - cyl(x0 + 3.5, y0 - 2.8, zf + 0.7, fdm_pick(1.0, 0.6), 2, config.seg(24))
    post = box(x0 - 3.0, x0 - 1.6, y0 + 2.3, y0 + 3.7, zf - 0.1, zf + 10.0)
    beam = rod((x0 - 2.6, y0 + 3.0, zf + 9.2), (x0 + 16.0, y0 + 3.0, zf + 7.0), 0.8, 12)
    block = box(x0 + 1.5, x0 + 5.5, y0 + 1.5, y0 + 4.5, zf + 5.0, zf + 7.6)
    rope = cyl(x0 + 14.5, y0 + 3.0, zf + 3.6, config.r_haft(0.45), 3.8, 10)
    stones = U([Manifold.sphere(1.0, 16).scale((1.4, 1.2, 1.1)).translate((x0 + 14.5 + dx, y0 + 3.0 + dy, zf + 1.3 + dz))
                for dx, dy, dz in ((0, 0, 0), (0.9, 0.5, 1.4), (-0.8, -0.4, 1.2), (0.2, 0.2, 2.6))])
    stones = stones + cyl(x0 + 14.5, y0 + 3.0, zf - 0.1, 1.4, 1.0, 16)
    return U([bx, spout, tub, post, beam, block, rope, stones])


def _interior(rng):
    w, d = W_, D_
    ix0, ix1, iy0, iy1 = -w / 2 + T, w / 2 - T, -d / 2 + T, d / 2 - T
    zf = FLOOR
    parts = []
    r, h = 5.6, 17.0
    vy = iy1 - 1.2 - r - 3.6
    for vx in (-14.0, 0.0, 14.0):
        parts.append(_vat(vx, vy, zf, r, h))
    # walkway on posts behind the vats with a ladder up to it
    zw = zf + h - 2.0
    walk = box(ix0 + 4.0, ix1 - 4.0, iy1 - 3.6, iy1 + 0.01, zw, zw + fdm_min(1.0, 1.2))
    g = fdm_pick(0.34, 0.6)
    walk = walk if config.FDM else D(walk, [box(x - g / 2, x + g / 2, iy1 - 4, iy1 + 1, zw + fdm_min(1.0, 1.2) - 0.3, zw + 2) for x in np.arange(ix0 + 6.0, ix1 - 4.0, 2.4)])
    posts = [box(x - 0.6, x + 0.6, iy1 - 3.4, iy1 - 2.2, zf - 0.1, zw + 0.05) for x in np.arange(ix0 + 4.6, ix1 - 3.9, 7.0)]
    rail = box(ix0 + 4.0, ix1 - 4.0, iy1 - 3.6, iy1 - 3.6 + fdm_min(0.8, 1.2), zw + 5.6 - fdm_min(0.8, 1.2), zw + 5.6)
    rposts = [box(x - fdm_min(0.4, 0.6), x + fdm_min(0.4, 0.6), iy1 - 3.6, iy1 - 3.6 + fdm_min(0.8, 1.2), zw, zw + 5.0) for x in np.arange(ix0 + 4.4, ix1 - 3.9, 5.0)]
    parts += [walk, rail] + posts + rposts
    lx = ix1 - 3.0
    rails = [rod((lx + s * 1.4, iy1 - 10.0, zf - 0.1), (lx + s * 1.4, iy1 - 4.0, zw + 1.0), 0.5, 8) for s in (-1, 1)]
    rungs = []
    for k in range(1, 6):
        f = k / 6.0
        yy, zz = iy1 - 10.0 + 6.0 * f, zf + (zw + 1.0 - zf) * f
        rungs.append(cyl_x(yy, zz, 0.45 if not config.FDM else 0.55, lx - 1.6, lx + 1.6, 10))
    parts += rails + rungs
    # second ladder at the left end of the walkway
    lx2 = ix0 + 4.6
    parts += [rod((lx2 + s * 1.4, iy1 - 10.0, zf - 0.1), (lx2 + s * 1.4, iy1 - 4.0, zw + 1.0), 0.5, 8) for s in (-1, 1)]
    for k in range(1, 6):
        f = k / 6.0
        parts.append(cyl_x(iy1 - 10.0 + 6.0 * f, zf + (zw + 1.0 - zf) * f, 0.45 if not config.FDM else 0.55, lx2 - 1.6, lx2 + 1.6, 10))
    # rice steaming: brick stove with a steamer, a koji tray rack and straw rice bales by the stove
    parts.append(_steamer(7.0, iy0 + 3.75, zf))
    parts.append(_koji_rack(13.0, 19.0, iy0 + 1.0, iy0 + 6.0, zf))
    parts += [_rice_bale(1.2, iy0 + 3.75, zf + 1.4, 1.5, 4.5), _rice_bale(1.2, iy0 + 3.75, zf + 1.4 + 2.8, 1.5, 4.5)]
    # pressing box near the front left, cask rack along the right wall, ladle on the middle vat
    parts.append(_press(ix0 + 4.0, iy0 + 3.0, zf, rng))
    rk = box(ix1 - 3.6, ix1 + 0.01, iy0 + 1.0, iy0 + 12.0, zf - 0.1, zf + 1.4)
    chocks = [box(ix1 - 3.4, ix1 - 0.2, y - 0.5, y + 0.5, zf + 1.3, zf + 2.0) for y in (iy0 + 2.0, iy0 + 11.0)]
    casks = [_barrel_lying(ix1 - 1.8, iy0 + 6.5, zf + 1.4 + 1.5 + k * 2.6, 1.5, 10.0, along="y") for k in range(2)]
    parts += [rk] + chocks + casks
    parts.append(rod((-3.0, vy - 1.0, zf + h + 1.4), (3.5, vy + 1.0, zf + h + 1.0), config.r_haft(0.5), 10))
    parts.append(cyl(-3.4, vy - 1.1, zf + h + 0.8, 1.0, 1.2, config.seg(24)))
    return U(parts)


def _walls(rng):
    w, d = W_, D_
    za = _za()
    plate = box(-HX, HX, -HY, HY, 0, za) - _pits(-HX + 0.5, HX - 0.5, -HY + 0.5, HY - 0.5, za, rng, density=0.12)
    zf0 = za + 2.0 - FLOOR
    footing = box(-w / 2 - 0.7, w / 2 + 0.7, -d / 2 - 0.7, d / 2 + 0.7, 0.4, za + 2.0).translate((CX, CY, 0))
    body = shell(w, d, HW, floor=FLOOR)
    door = box(DU - DW / 2, DU + DW / 2, -0.1, T + 0.1, FLOOR, FLOOR + 31.0)
    wins = {"front": [(12.0, 10.0)], "back": [(-16.0, 8.0), (16.0, 8.0)], "left": [(0.0, 8.0)], "right": [(0.0, 8.0)]}
    adds = []
    for face in ("front", "right", "back", "left"):
        L = w if face in ("front", "back") else d
        cuts = [box(u - ww / 2, u + ww / 2, -0.1, T + 0.1, 26.0, 33.0) for u, ww in wins[face]]
        if face == "front":
            cuts.append(door)
        for c in cuts:
            body = body - on_face(c, face, w, d)
        band = _board_band(L, FLOOR, ZB)
        if face == "front":
            band = band - box(DU - DW / 2 - 1.3, DU + DW / 2 + 1.3, -5, 5, 0, ZB + 3)
        adds.append(on_face(band, face, w, d))
        adds.append(on_face(plaster_timber_texture(L, ZB + fdm_min(1.0, 1.2), HW, cuts=cuts, post_pitch=9.7, tie=0.45), face, w, d))
        if face in ("left", "right"):
            # framed sign board under the side window, with raised abstract marks and a small cap
            bf = -fdm_pick(1.0, 1.4)
            fw_ = fdm_min(0.6, 1.0)
            sign = [box(-6.0, 6.0, bf, 0.05, 15.0, 22.0),
                    box(-6.0, 6.0, bf - 0.4, bf + 0.05, 15.0, 22.0) - box(-6.0 + fw_, 6.0 - fw_, bf - 1, bf + 1, 15.0 + fw_, 22.0 - fw_),
                    box(-6.6, 6.6, bf - 0.9, 0.05, 22.0, 22.0 + fdm_min(0.8, 1.2))]
            sign += [_glyphs(u - 1.2, u + 1.2, 16.0, 21.0, bf, n=fdm_pick(2, 1)) for u in (-3.6, 0.0, 3.6)]
            adds.append(on_face(U(sign), face, w, d))
        for u, ww in wins[face]:
            fr = box(u - ww / 2 - 1.0, u + ww / 2 + 1.0, -fdm_min(0.8, 1.2), 0.05, 25.0, 34.0) - box(u - ww / 2, u + ww / 2, -2, 1, 26.0, 33.0)
            adds += [on_face(lattice_screen(u, 26.0, ww, 7.0), face, w, d), on_face(fr, face, w, d)]
    bw = fdm_pick(1.6, 1.8)
    front = [box(DU - DW / 2 - 1.4, DU + DW / 2 + 1.4, -0.9, T, FLOOR + 31.0, FLOOR + 33.6)]
    front += [box(DU + s * (DW / 2 + bw / 2) - bw / 2 - 0.2, DU + s * (DW / 2 + bw / 2) + bw / 2 + 0.2, -0.9, T, FLOOR, FLOOR + 31.1) for s in (-1, 1)]
    front.append(_sliding_door(DU + DW / 2 + 2.0, DU + DW / 2 + 2.0 + DW, FLOOR + 0.2, FLOOR + 30.8))
    # cedar ball on a bracket arm to the left of the entrance
    bx = DU - DW / 2 - 6.0
    arm = box(bx - 0.6, bx + 0.6, -7.0, 0.05, FLOOR + 34.0, FLOOR + 35.2)
    brace = rod((bx, -0.2, FLOOR + 30.0), (bx, -5.0, FLOOR + 34.2), config.r_haft(0.5), 10)
    cord = cyl(bx, -6.0, FLOOR + 30.6, config.r_haft(0.45), 3.6, 10)
    ball = _cedar_ball(bx, -6.0, FLOOR + 26.8, 4.0, rng)
    front += [arm, brace, cord, ball]
    adds.append(on_face(U(front), "front", w, d))
    body = U([body] + adds)
    body = body - _pits(-w / 2 + T + 13.0, w / 2 - T - 4.0, -d / 2 + T, -d / 2 + T + 6.0, FLOOR, rng, density=0.15)
    body = U([body, _interior(rng)])
    hall = body.translate((CX, CY, zf0))

    yf = CY - d / 2
    # stacked barrels on chocks in the yard, right of the entrance
    sx, sy, r, L = 13.0, yf - 7.0, 2.4, 9.0
    yard = [box(sx - 2.0 * r - 1.0, sx + 2.0 * r + 1.0, sy - L / 2 + 1.0, sy - L / 2 + 2.2, 0, za + 0.9),
            box(sx - 2.0 * r - 1.0, sx + 2.0 * r + 1.0, sy + L / 2 - 2.2, sy + L / 2 - 1.0, 0, za + 0.9)]
    zc = za + 0.5 + r
    for i in range(3):
        yard.append(_barrel_lying(sx + (i - 1) * (2.0 * r - 0.4), sy, zc, r, L, along="y"))
    for i in range(2):
        yard.append(_barrel_lying(sx + (i - 0.5) * (2.0 * r - 0.4), sy, zc + r * 1.6, r, L, along="y"))
    yard.append(_barrel_lying(sx, sy, zc + 2 * r * 1.6, r, L, along="y"))
    yard += [_straw_cask(27.0, yf - 4.0, za, 2.6, 7.0), _straw_cask(31.5, yf - 6.5, za, 2.6, 7.0),
             _straw_cask(34.2, yf - 1.9, za, 2.3, 6.2)]
    # handcart on the left: bed, two wheels, handles
    cx0, cy0 = -30.0, yf - 6.5
    bed = box(cx0 - 4.0, cx0 + 4.0, cy0 - 3.0, cy0 + 3.0, 4.0, 5.2)
    sides = [box(cx0 - 4.0, cx0 + 4.0, cy0 + s * 3.0 - 0.6, cy0 + s * 3.0 + 0.6, 4.0, 6.4) for s in (-1, 1)]
    wheels = [cyl_y(cx0, 3.4, 3.4, cy0 + s * 3.6 - 0.7, cy0 + s * 3.6 + 0.7) - cyl_y(cx0, 3.4, 2.4, cy0 + s * 3.6 - 1, cy0 + s * 3.6 + 1)
              + cyl_y(cx0, 3.4, 0.9, cy0 + s * 3.6 - 0.7, cy0 + s * 3.6 + 0.7) for s in (-1, 1)]
    spokes = [rod((cx0 + 2.9 * np.cos(a), cy0 + s * 3.6, 3.4 + 2.9 * np.sin(a)), (cx0 - 2.9 * np.cos(a), cy0 + s * 3.6, 3.4 - 2.9 * np.sin(a)), 0.5, 8)
              for s in (-1, 1) for a in (0.3, 0.3 + np.pi / 2)]
    axle = cyl_y(cx0, 3.4, 0.8, cy0 - 3.0, cy0 + 3.0)
    handles = [rod((cx0 + 4.0, cy0 + s * 2.4, 4.6), (cx0 + 9.0, cy0 + s * 2.4, 0.9), 0.6, 8) for s in (-1, 1)]
    foot = box(cx0 + 8.2, cx0 + 9.4, cy0 - 3.0, cy0 + 3.0, 0, 1.2)
    sack = Manifold.sphere(1.0, 24).scale((3.0, 2.2, 1.6)).translate((cx0, cy0, 5.8))
    cart = U([bed, axle, foot, sack] + sides + wheels + spokes + handles)
    return U([plate, footing, hall, cart] + yard)


def _roof(seed):
    rng = np.random.default_rng(seed + 1)
    zt = _za() + 2.0 - FLOOR + HW
    roof, info = hip_roof(W_, D_, zt, rng, kind="tile", gable=8.0, oe=OE, s0=0.5, s1=1.5, p=1.6,
                          lift=1.8, ridge_rise=2.0)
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
    return D(roof, cuts).translate((CX, CY, 0))


@make_room(("walls", "roof"))
def jp_brewery(seed=242):
    rng = np.random.default_rng(seed)
    return {"walls": _walls(rng), "roof": _roof(seed)}


jp_brewery.open_view = (("roof",),)

JP_BREWERY = {
    "jp_brewery": ("Rice-Wine Brewery", (3, 2), jp_brewery),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_brewery.py",
#  "items": [
#   {"id": "village:jp_brewery", "name": "Rice-Wine Brewery", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_brewery.jpg", "function": "jp_brewery",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///

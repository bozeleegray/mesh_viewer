"""Japan-Inspired Village (#230): Arched Bridge (#244, `jp_arched_bridge`, 3x1).

A high arched timber footbridge over a stream: the plank deck follows a circular arc (10 mm rise over
a 58 mm span) with raised cleats across it for footing, carried on two curved stringers and two
timber pile bents standing in the water (posts, cap beam, cross brace). Railings on both sides:
square posts following the curve with a top and a middle rail, every post capped with a small
onion-bulb cap and the four end posts with larger ones. The deck ends rest on dressed-stone
abutments on packed-earth banks; the stream bed between them is recessed water with flow ripples
and reed clumps along the banks. One piece. Original design; not a copy of a specific bridge."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.jp_farmhouse import _pits
from village.vkit import G, D, U, box, cyl, on_face, prism, rod
from village.vkit_masonry import ashlar_texture

HX, HY = 1.5 * G - 0.3, G / 2 - 0.3      # plate half extents
XE = 29.0                                # deck springing |x|
XW = XE - 3.0                            # abutment inner faces / water edge
H = 9.0                                  # deck rise (#553: 10 mm on a circular arc gave 38-degree ends)
DW = 8.4                                 # deck half width
RY = 9.4                                 # railing line |y|
TD = 1.6                                 # deck thickness
XZ = [[1, 0, 0], [0, 0, -1], [0, 1, 0]]  # (a, b, e) -> (a, -e, b): XZ profile extruded along Y


def _za():
    return fdm_pick(1.8, 2.2)


def _zw():
    return _za() - 1.0


def _za_top():
    return _za() + 3.6                   # abutment top


def _arc():
    """Deck-top height along X. Detail pass #553: a half-cosine profile, z = za + H cos(pi x / 2 XE),
    instead of a circular arc. Its steepest pitch (at the ends) is atan(pi H / 2 XE) = 26 degrees for
    the 9 mm rise over the 58 mm span; the circular arc with a 10 mm rise reached 38 degrees."""
    za = _za_top() + TD                  # deck top at the springing
    return lambda x: za + H * math.cos(math.pi * x / (2 * XE)) if abs(x) <= XE else za


def _xz(poly, y0, y1):
    return prism(poly, -y1, -y0, A=XZ)


def _deck():
    z = _arc()
    xs = np.linspace(-HX + 1.2, HX - 1.2, 81)
    xs = np.unique(np.concatenate([xs, np.linspace(-XE, XE, 61)]))
    top = [(float(x), z(x)) for x in xs]
    bot = [(float(x), z(x) - TD) for x in xs[::-1]]
    deck = _xz(top + bot, -DW, DW)
    # plank joints across the deck and raised cleats on the slopes
    g = fdm_pick(0.3, 0.5)
    cuts, cleats = [], []
    cw, ch = fdm_pick((0.9, 0.8), (1.2, 1.0))            # #553: 0.5 mm resin cleats were shallow
    for x in np.arange(-HX + 2.4, HX - 1.5, 2.4):
        a = math.atan2(z(x + 0.01) - z(x - 0.01), 0.02)
        nz = z(x)
        j = box(-g / 2, g / 2, -DW - 1, DW + 1, -0.4, 0.4).rotate((0, -math.degrees(a), 0)).translate((x, 0, nz))
        cuts.append(j)
    deck = D(deck, cuts)
    for x in np.arange(-XE + 1.0, XE - 1.0, 2.4):
        if abs(x + 1.2) < 5.0:                             # crown (under 10 degrees) left smooth
            continue
        a = math.atan2(z(x + 0.01) - z(x - 0.01), 0.02)
        c = box(-cw / 2, cw / 2, -DW + 0.8, DW - 0.8, -0.2, ch).rotate((0, -math.degrees(a), 0)).translate((x + 1.2, 0, z(x + 1.2)))
        cleats.append(c)
    return U([deck] + cleats)


def _under():
    z = _arc()
    zw = _zw()
    parts = []
    sd = 2.4
    xs = np.linspace(-XE, XE, 61)
    for y in (-DW + 1.0, DW - 1.0):
        top = [(float(x), z(x) - TD + 0.05) for x in xs]
        bot = [(float(x), z(x) - TD - sd) for x in xs[::-1]]
        parts.append(_xz(top + bot, y - 0.8, y + 0.8))
    # two pile bents in the water
    pr = fdm_pick(0.9, 1.0)
    for xb in (-12.5, 12.5):
        zt = z(xb) - TD - sd + 0.3
        for y in (-DW + 1.0, DW - 1.0):
            parts.append(cyl(xb, y, zw - 0.2, pr, zt - zw + 0.2, 16))
            parts.append(cyl(xb, y, zw - 0.2, pr + 0.5, 0.9, 16))                    # stone pad
        parts.append(box(xb - 1.0, xb + 1.0, -DW - 0.4, DW + 0.4, zt - 1.8, zt + 0.1))  # cap beam
        parts.append(rod((xb, -DW + 1.0, zw + 1.0), (xb, DW - 1.0, zt - 1.8), config.r_haft(0.6), seg=10))
        parts.append(box(xb - 0.7, xb + 0.7, -DW + 1.0, DW - 1.0, zw + 3.0, zw + 3.0 + fdm_min(1.0, 1.2)))  # tie
    return U(parts)


def _cap(x, y, z, r):
    """Onion-bulb post cap: neck, bulb and point."""
    s = config.seg(20)
    return U([cyl(x, y, z - 0.1, r * 0.75, r * 0.6, s),
              Manifold.sphere(r, s).scale((1, 1, 0.9)).translate((x, y, z + r * 0.9)),
              cyl(x, y, z + r * 1.5, r * 0.55, r * 1.1, s, r2=0.05)])


def _railings():
    z = _arc()
    pw = fdm_pick(1.3, 1.5)
    ph = 6.0
    rr = fdm_pick(0.6, 0.7)
    xs = list(np.linspace(-XE + 1.0, XE - 1.0, 9))
    ends = [-HX + 2.0, HX - 2.0]
    allx = [ends[0]] + xs + [ends[1]]
    parts = []
    for y in (-RY, RY):
        for i, x in enumerate(allx):
            zb = z(x) - TD - 0.4
            top = z(x) + ph
            parts.append(box(x - pw / 2, x + pw / 2, y - pw / 2, y + pw / 2, zb, top))
            big = i in (0, len(allx) - 1)
            parts.append(_cap(x, y, top, 1.3 if big else 0.9))
        # rails: chains of rods through the posts (top and middle)
        for dz in (ph - 0.9, ph / 2):
            pts = []
            for x in np.linspace(allx[0], allx[-1], 41):
                pts.append(np.array([x, y, z(x) + dz]))
            for a, b in zip(pts[:-1], pts[1:]):
                parts.append(rod(a, b, rr, seg=10))
            parts += [Manifold.sphere(rr, 10).translate(tuple(p)) for p in pts[1:-1]]
    # outriggers joining each post foot to the deck edge
    parts.append(U([box(x - pw / 2, x + pw / 2, -RY, -DW + 0.1, z(x) - TD - 0.4, z(x) - 0.2) for x in allx]))
    parts.append(U([box(x - pw / 2, x + pw / 2, DW - 0.1, RY, z(x) - TD - 0.4, z(x) - 0.2) for x in allx]))
    return U(parts)


def _base(rng):
    za, zw = _za(), _zw()
    plate = box(-HX, HX, -HY, HY, 0, za)
    plate = plate - _pits(-HX, HX, -HY, HY, za, rng, density=0.18)
    # stream bed: wavy banks, recessed water with flow ripples
    n = 40
    ys = np.linspace(-HY - 1, HY + 1, n)
    bank = [(XW - 0.6 + 1.2 * math.sin(1.7 * y / HY + 0.5) + 0.8 * math.sin(3.1 * y / HY), float(y)) for y in ys]
    poly = [(x, y) for x, y in bank] + [(-(XW - 0.6 + 1.0 * math.sin(1.3 * y / HY + 2.0) + 0.7 * math.sin(2.6 * y / HY + 1.0)), float(y)) for y in ys[::-1]]
    water_cut = Manifold.extrude(CrossSection([poly]), 5.0).translate((0, 0, zw))
    plate = plate - water_cut
    rw, rh = fdm_pick((0.6, 0.2), (1.3, 0.35))             # FDM strokes widened from 1.1 mm (#553)
    rip = []
    for k, x0 in enumerate(np.arange(-XW + 4.0, XW - 3.0, 4.6)):
        pts = [np.array([x0 + 0.8 * math.sin(0.5 * y + k), y, zw]) for y in np.linspace(-HY + 2.0, -HY + 2.0 + rng.uniform(5, 9), 6)]
        pts2 = [np.array([x0 + 1.4 + 0.8 * math.sin(0.5 * y + k), y, zw]) for y in np.linspace(HY - 2.0 - rng.uniform(5, 9), HY - 2.0, 6)]
        for chain in (pts, pts2):
            for a, b in zip(chain[:-1], chain[1:]):
                rip.append(box(-rw / 2, rw / 2, 0, float(np.linalg.norm(b - a)), -0.1, rh).rotate(
                    (0, 0, -math.degrees(math.atan2(b[0] - a[0], b[1] - a[1])))).translate(tuple(a)))
    # #553: a bow wave curling round the upstream (-Y) side of each pile and a V wake trailing downstream
    def _stroke(a, b):
        return box(-rw / 2, rw / 2, 0, float(np.linalg.norm(b - a)), -0.1, rh).rotate(
            (0, 0, -math.degrees(math.atan2(b[0] - a[0], b[1] - a[1])))).translate(tuple(a))
    pr = fdm_pick(0.9, 1.0)
    for xb in (-12.5, 12.5):
        for yb in (-DW + 1.0, DW - 1.0):
            rb = pr + 0.5 + 0.9
            arc = [np.array([xb + rb * math.cos(t), yb + rb * math.sin(t), zw]) for t in np.linspace(math.pi * 1.05, math.pi * 1.95, 6)]
            rip += [_stroke(a, b) for a, b in zip(arc[:-1], arc[1:])]
            for sgn in (-1, 1):
                a = np.array([xb + sgn * rb * 0.9, yb + 0.8, zw])
                L = min(4.5, HY - 1.2 - (yb + 0.8))
                if L > 1.5:
                    b = a + np.array([sgn * L * math.sin(math.radians(22)), L * math.cos(math.radians(22)), 0])
                    rip.append(_stroke(a, b))
    water_clip = Manifold.extrude(CrossSection([poly]), 2.0).translate((0, 0, zw - 0.5))
    rip = [r ^ water_clip for r in rip]
    # reed clumps along the banks
    reeds = []
    rr = config.r_haft(0.4)
    for x, y in ((-XW + 1.2, -7.5), (XW - 1.0, 8.0), (-XW + 0.8, 9.0), (XW - 1.4, -9.5)):
        for k in range(5):
            a = rng.uniform(0, 2 * math.pi)
            top = (x + 1.3 * math.cos(a), y + 1.3 * math.sin(a), zw + rng.uniform(5.0, 8.0))
            reeds.append(rod((x, y, zw - 0.2), top, rr, seg=6))
            reeds.append(Manifold.sphere(rr * 1.4, 8).scale((1, 1, 2.2)).translate(top))
        reeds.append(cyl(x, y, zw - 0.2, 1.4, 0.8, 12))
    return U([plate] + rip + reeds)


def _spalls(L, z0, z1, rng, n=9):
    """Face-local chips knocked off block arrises: small spheres centred just outside the face."""
    out = []
    for _ in range(n):
        u = rng.uniform(-L / 2 + 1.0, L / 2 - 1.0)
        z = rng.uniform(z0 + 0.6, z1 - 0.4)
        r = rng.uniform(0.35, 0.55)
        out.append(Manifold.sphere(r, 10).translate((u, -0.55 - r * 0.35, z)))
    return out


def _lichen(L, z0, rng, n=7):
    """Face-local damp lichen: clusters of flattened domes along the lowest course above the water."""
    out = []
    dr = fdm_pick(0.45, 0.7)
    for _ in range(n):
        u0 = rng.uniform(-L / 2 + 1.5, L / 2 - 1.5)
        zc = z0 + rng.uniform(0.5, 1.6)
        for _ in range(int(rng.integers(3, 6))):
            r = dr * rng.uniform(0.8, 1.3)
            out.append(Manifold.sphere(r, 10).scale((1.2, 0.6, 1.0))
                       .translate((u0 + rng.uniform(-1.2, 1.2), -0.15, zc + rng.uniform(-0.5, 0.5))))
    return U(out)


def _abutments(rng):
    za = _za()
    zt = _za_top()
    parts = []
    for s in (-1, 1):
        x0, x1 = sorted((s * XW, s * (HX - 0.4)))
        ab = box(x0, x1, -HY + 0.6, HY - 0.6, za - 0.6, zt)
        L = HX - 0.4 - XW
        # #553: quoins at both ends of the stream face; chipped arrises and lichen below
        tex_in = ashlar_texture(2 * (HY - 0.6), za - 0.6, zt, rng, quoins=True, drafted=False, course=fdm_pick((1.75, 1.8), (2.1, 2.2)),
                                length=(3.5, 5.5))
        tex_in = D(tex_in, _spalls(2 * (HY - 0.6), za - 0.6, zt, rng)) if not config.FDM else tex_in
        if not config.FDM:                                 # FDM: lichen is sub-line relief
            tex_in = U([tex_in, _lichen(2 * (HY - 0.6), za - 0.4, rng)])
        # inner face (toward the stream): the face-local front faces -Y, rotate so it faces -s*X
        tex_in = tex_in.rotate((0, 0, 90 if s < 0 else -90)).translate((s * XW, 0, 0))
        tex_side = []
        for sy in (-1, 1):
            t = ashlar_texture(L, za - 0.6, zt, rng, quoins=False, drafted=False, course=fdm_pick((1.75, 1.8), (2.1, 2.2)))
            t = t.translate((s * (XW + L / 2), -HY + 0.6, 0)) if sy < 0 else t.rotate((0, 0, 180)).translate((s * (XW + L / 2), HY - 0.6, 0))
            tex_side.append(t)
        coping = box(x0 - (0.5 if s > 0 else 0), x1 + (0.5 if s < 0 else 0), -HY + 0.3, HY - 0.3, zt - 0.6, zt + 0.4)
        parts += [ab, tex_in, coping] + tex_side
    return U(parts)


def jp_arched_bridge(seed=244):
    rng = np.random.default_rng(seed)
    return {"bridge": U([_base(rng), _abutments(rng), _under(), _deck(), _railings()])}


JP_ARCHED_BRIDGE = {
    "jp_arched_bridge": ("Arched Bridge", (3, 1), jp_arched_bridge),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_arched_bridge.py",
#  "items": [
#   {"id": "village:jp_arched_bridge", "name": "Arched Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/jp_arched_bridge.jpg", "function": "jp_arched_bridge",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///

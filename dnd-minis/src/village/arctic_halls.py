"""Arctic Village (#188): three larger buildings on snow plates, built on the shared kit
(village/arctic_kit.py) and the dome-house helpers (village/arctic_dome.py).

  arctic_great_dome      Communal Snow Dome (#190, 3x3): a snow-block ring wall under a removable
                         spiral-coursed dome with two ice-pane skylights, reached by two connected
                         entrance tunnels (an outer tunnel into a small porch dome, an inner tunnel
                         from the porch into the hall). Inside: a raised sleeping platform with furs,
                         two lower work platforms and five lamp ledges with stone lamps.
                         Pieces: base, dome (lifts off the ring lip).
  arctic_turf_longhouse  Turf Longhouse (#191, 3x2): layered turf walls (plain and herringbone courses)
                         on a coursed stone footing, a planked timber gable end with a framed door,
                         an inward-swung door leaf and blunt icicles; inside, a long hearth, two
                         fur-covered side benches, roof posts with tie beams and hanging fish, a pot
                         on a tripod over the hearth and a warp-weighted loom. The removable roof is a grass-sod roof with a turf
                         eave roll, sod lumps, a snow blanket with a ragged lower edge and a rounded
                         ridge drift, a timber front gable with crossed bargeboards and a diamond vent,
                         a turf back gable and a smoke louvre. Pieces: base, roof.
  arctic_bone_hut        Whalebone Hut (#193, 2x2): a rubble-stone base wall (straight sides, round
                         back), a free-standing jawbone arch with lashed crossed tips over the
                         entrance, and inside a hearth, a raised back sleeping platform with furs, a
                         stone lamp and a vertebra stool. The removable cover is a pointed hide vault
                         with a round apse, whale-rib arches standing proud of the hide, stitched
                         seams, a pointed door and snow on the ridge. Pieces: base, cover.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, JoinType, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.arctic_dome import _ext_y, _vault_cs
from village.arctic_kit import SP, fur, snow_cap, snow_plate, stitch_seam
from village.desert_kit import dome_cavity, lip_dims, lip_gap, place, ring_lip, xprism
from village.desert_water import _course_grooves
from village.vkit import CLEAR, D, U, _ccw, _planks, _slope_xf, box, cyl, cyl_x, cyl_y, prism, rod, stone_texture
from village.vkit_fit import make_room

G = 25.4


def _stone_lamp(x, y, z):
    """Shallow stone oil lamp: a low disc with a cupped top."""
    R = fdm_pick(1.9, 2.2)
    lamp = cyl(x, y, z - 0.1, R, 1.1, config.seg(24))
    return lamp - cyl(x, y, z + 0.6, R - fdm_pick(0.7, 1.0), 1.0, config.seg(20))


def _pot(x, y, z, r=1.8, h=2.3):
    return cyl(x, y, z - 0.1, r, h, config.seg(32)) - cyl(x, y, z + h - 0.7, r - fdm_pick(0.6, 0.9), 1.0, config.seg(24))


def _hearth_ring(x, y, z, r, n, rng):
    hs = fdm_pick(0.8, 1.0)
    parts = [cyl(x, y, z - 0.1, r - 0.6, 0.5, config.seg(24))]
    for k in range(n):
        a = 2 * math.pi * k / n + rng.uniform(-0.1, 0.1)
        parts.append(Manifold.sphere(hs * rng.uniform(1.0, 1.25), config.seg(14)).scale((1, 1, 0.8)).translate(
            (x + r * math.cos(a), y + r * math.sin(a), z + 0.3)))
    return U(parts)


# ================================================================== #190 Communal Snow Dome
GX, GY = 3.0, 10.0
G_RO, G_RI = 24.0, 21.2
G_RD = G_RO + 1.0
G_ZS = SP + 8.0
G_CZ = 18.0
VX, VY = 3.0, -29.0        # porch dome centre
V_R, V_H = 8.0, 12.0
T_O, T_I = 6.0, 4.0        # tunnel outer / inner half-widths
T_ZO = SP + 11.0 - T_O
T_ZI = SP + 8.6 - T_I


def _g_ell(ro, cz):
    e = Manifold.sphere(1, config.seg(128)).scale((ro, ro, cz)).translate((GX, GY, G_ZS))
    return e ^ box(GX - ro - 1, GX + ro + 1, GY - ro - 1, GY + ro + 1, G_ZS, G_ZS + cz + 1)


def _tunnel_shell(L):
    """Snow-block vault from local y = -L (open end) to y = 0, with ring and arc block joints."""
    ocs = _vault_cs(T_O, T_ZO, SP - 0.3)
    outer = _ext_y(ocs, -L, 0.0)
    gw, d, rr = fdm_pick(0.5, 0.8), fdm_pick(0.35, 0.6), fdm_pick(0.3, 0.45)
    cuts = []
    for k, y in enumerate(np.arange(-L + 3.0, -2.0, 3.0)):
        cuts.append(_ext_y(ocs.offset(1.0) - ocs.offset(-d), y, y + gw))
        for a in ((22.5, 67.5, 112.5, 157.5) if k % 2 == 0 else (45.0, 90.0, 135.0)):
            px = T_O * math.cos(math.radians(a))
            pz = T_ZO + T_O * math.sin(math.radians(a))
            cuts.append(rod((px, y + gw, pz), (px, y + 3.0, pz), rr, config.seg(8)))
    return D(outer, cuts)


def _porch():
    """Small solid snow dome over the tunnel junction, with horizontal course grooves."""
    e = Manifold.sphere(1, config.seg(64)).scale((V_R, V_R, V_H)).translate((VX, VY, SP - 0.3))
    e = e ^ box(VX - V_R - 1, VX + V_R + 1, VY - V_R - 1, VY + V_R + 1, SP - 0.3, SP + V_H)
    gw, d = fdm_pick(0.5, 0.8), fdm_pick(0.35, 0.6)
    inner = Manifold.sphere(1, config.seg(64)).scale((V_R - d, V_R - d, V_H - d)).translate((VX, VY, SP - 0.3))
    cuts = [box(VX - 20, VX + 20, VY - 20, VY + 20, z, z + gw) - inner for z in np.arange(SP + 2.6, SP + V_H - 2.5, 2.6)]
    return D(e, cuts)


def _ledge(az, z0):
    """Snow-block lamp ledge standing out of the inner ring wall, with a 45-degree underside."""
    top = box(G_RI - 2.6, G_RI + 0.6, -2.6, 2.6, z0 - 0.7, z0)
    foot = box(G_RI + 0.1, G_RI + 0.6, -2.6, 2.6, z0 - 3.6, z0 - 3.5)
    return Manifold.batch_hull([top, foot]).rotate((0, 0, az)).translate((GX, GY, 0))


def _platform(x0, x1, y0, y1, h, inset):
    """Raised snow platform with a 45-degree chamfer on the edges named in inset ('x0', 'x1', 'y0', 'y1')."""
    c = 1.4
    top = box(x0 + c * ("x0" in inset), x1 - c * ("x1" in inset), y0 + c * ("y0" in inset), y1 - c * ("y1" in inset),
              SP + h - 0.01, SP + h)
    return Manifold.batch_hull([box(x0, x1, y0, y1, SP - 0.1, SP + h - c), top])


def _g_interior(rng):
    clip = cyl(GX, GY, SP - 0.2, G_RI + 0.2, 20, config.seg(128))
    zb = SP + 5.0
    sleep = _platform(GX - 30, GX + 30, GY + 1.0, GY + 30, 5.0, ("y0",)) ^ clip
    zw = SP + 3.0
    work_l = _platform(GX - 30, GX - 7.0, GY - 30, GY - 5.0, 3.0, ("x1", "y1")) ^ clip
    work_r = _platform(GX + 7.0, GX + 30, GY - 30, GY - 5.0, 3.0, ("x0", "y1")) ^ clip
    parts = [sleep, work_l, work_r,
             fur(GX - 14, GX - 5, GY + 5, GY + 13, zb, rng), fur(GX - 3.5, GX + 5.5, GY + 6, GY + 14, zb, rng),
             fur(GX + 7, GX + 15, GY + 4, GY + 11, zb, rng),
             cyl_x(GY + 16.5, zb + 1.3, 1.4, GX - 8.0, GX + 8.0, config.seg(20))]
    # work platforms: a cooking pot, a scraped hide and a bowl
    parts += [_pot(GX - 12.0, GY - 9.0, zw), fur(GX - 18.5, GX - 12.5, GY - 15, GY - 10.5, zw, rng),
              _pot(GX + 13.0, GY - 8.5, zw, r=1.6, h=1.4), fur(GX + 10.5, GX + 17.0, GY - 15.5, GY - 11.0, zw, rng)]
    # five lamp ledges with stone lamps (none over the entrance)
    for az in (0.0, 90.0, 180.0, 220.0, 320.0):
        z0 = SP + (7.0 if az == 90.0 else 6.4)
        parts.append(_ledge(az, z0))
        r = G_RI - 1.3
        parts.append(_stone_lamp(GX + r * math.cos(math.radians(az)), GY + r * math.sin(math.radians(az)), z0))
    return U(parts)


def _g_helix_cuts():
    rr = fdm_pick(0.3, 0.55)
    dep = fdm_pick(0.15, 0.25)
    pitch = fdm_pick(2.6, 4.0)

    def rad(h):
        return G_RD * math.sqrt(max(0.0, 1 - (h / G_CZ) ** 2))

    def surf(h, t):
        r = rad(h)
        n = np.array([r / G_RD ** 2 * math.cos(t), r / G_RD ** 2 * math.sin(t), h / G_CZ ** 2])
        n /= np.linalg.norm(n)
        return tuple(np.array([GX + r * math.cos(t), GY + r * math.sin(t), G_ZS + h]) + n * (rr - dep))
    pts, t, dt = [], 0.0, 2 * math.pi / 72
    while True:
        h = pitch * t / (2 * math.pi)
        if h >= G_CZ or rad(h) < 3.0:
            break
        pts.append(surf(h, t))
        t += dt
    cuts = [rod(a, b, rr, config.seg(8)) for a, b in zip(pts[:-1], pts[1:])]
    cuts += [Manifold.sphere(rr, config.seg(8)).translate(a) for a in pts]
    if config.FDM:
        return cuts
    k = 0
    while True:
        hk = pitch * k
        if hk + pitch >= G_CZ or rad(hk + pitch) < 7.0:
            break
        n = max(3, int(2 * math.pi * rad(hk + pitch / 2) / 5.5))
        for j in range(n):
            a = 2 * math.pi * (j + 0.5 * (k % 2)) / n
            cuts.append(rod(surf(hk + 0.35, a), surf(hk + pitch - 0.35, a), rr, config.seg(8)))
        k += 1
    return cuts


def _g_skylight(dome, az, h):
    """Recessed ice pane in a four-block frame on the dome at azimuth az (degrees) and height h."""
    r = G_RD * math.sqrt(1 - (h / G_CZ) ** 2)
    th = math.degrees(math.atan2(h / G_CZ ** 2, r / G_RD ** 2))

    def put(m):
        return m.rotate((-th, 0, 0)).translate((0, -r, G_ZS + h)).rotate((0, 0, az + 90)).translate((GX, GY, 0))
    pw, ph_ = 6.5, 5.5
    tp = fdm_pick(1.2, 1.4)
    pocket = box(-pw / 2, pw / 2, -4.0, 0.8 + tp, -ph_ / 2, ph_ / 2)
    pane = box(-pw / 2 - 0.3, pw / 2 + 0.3, 0.8, 0.8 + tp + 0.4, -ph_ / 2 - 0.3, ph_ / 2 + 0.3)
    bw = 1.5
    frame = [box(-pw / 2 - bw, -pw / 2 + 0.01, -0.6, 2.6, -ph_ / 2 - bw, ph_ / 2 + bw),
             box(pw / 2 - 0.01, pw / 2 + bw, -0.6, 2.6, -ph_ / 2 - bw, ph_ / 2 + bw),
             box(-pw / 2, pw / 2, -0.6, 2.6, ph_ / 2 - 0.01, ph_ / 2 + bw),
             box(-pw / 2, pw / 2, -0.6, 2.6, -ph_ / 2 - bw, -ph_ / 2 + 0.01)]
    return U([D(dome, [put(pocket)]), put(pane)] + [put(f) for f in frame])


def _g_dome():
    outer = _g_ell(G_RD, G_CZ)
    cav = dome_cavity(GX, GY, G_ZS, G_CZ - 3.0)
    groove = ring_lip(G_RI, G_ZS, grow=lip_gap(), seg=config.seg(128)).translate((GX, GY, 0))
    d = D(outer, [cav, groove] + _g_helix_cuts())
    d = _g_skylight(d, -90.0, 6.5)
    d = _g_skylight(d, 35.0, 7.5)
    key = (Manifold.sphere(1, config.seg(128)).scale((G_RD + 0.3, G_RD + 0.3, G_CZ + 0.3)).translate((GX, GY, G_ZS))
           ^ cyl(GX, GY, G_ZS + G_CZ - 2.0, 6.5, 5.0, config.seg(48)))
    return U([d, key])


@make_room(("base", "dome"))
def great_dome(seed=190):
    rng = np.random.default_rng(seed)
    hp = 1.5 * G
    keep = U([cyl(GX, GY, 0, G_RD + 1.5, 40, config.seg(64)), cyl(VX, VY, 0, V_R + 1.5, 40, config.seg(48)),
              box(GX - 8.0, GX + 8.0, VY, GY - 10.0, 0, 40), box(-hp, VX, VY - 8.0, VY + 8.0, 0, 40)])
    plate = snow_plate(hp, rng, keep, drifts=6, rocks=4)
    sg = config.seg(128)
    ring = cyl(GX, GY, SP - 0.3, G_RO, G_ZS - SP + 0.3, sg) - cyl(GX, GY, SP - 1, G_RI, G_ZS - SP + 3, sg)
    ring = D(ring, [c.translate((GX, GY, 0)) for c in _course_grooves(G_RO, SP - 0.6, G_ZS, rng)])
    y_in = GY - G_RI - 0.4                                   # inner tunnel shell end, inside the ring wall
    inner_t = _tunnel_shell(y_in - VY).translate((GX, y_in, 0)) - _g_ell(G_RD + 0.4, G_CZ + 0.4)
    outer_t = _tunnel_shell(VX + hp - 13.0).rotate((0, 0, -90)).translate((VX, VY, 0))
    house = U([ring, inner_t, outer_t, _porch()])
    ics = _vault_cs(T_I, T_ZI, SP)
    icut = _ext_y(ics, VY, GY).translate((GX, 0, 0))
    clip = icut ^ box(-50, 50, -50, 50, 0, G_ZS - 1.4)
    outside = icut - cyl(GX, GY, 0, G_RO, 40, sg)
    ocut = _ext_y(ics, -45.0, 0.0).rotate((0, 0, -90)).translate((VX, VY, 0))
    pcav = U([cyl(VX, VY, SP, 5.8, 3.01, config.seg(48)), cyl(VX, VY, SP + 3.0, 5.8, 5.8, config.seg(48), r2=0.0)])
    house = D(house, [clip, outside, ocut, pcav])
    lip = ring_lip(G_RI, G_ZS, seg=sg).translate((GX, GY, 0))
    drifts = [snow_cap(VX - 22.0, VY + sy * 6.8, SP - 0.1, 2.6, 1.6, 1.4) for sy in (-1, 1)]
    drifts += [snow_cap(GX + sx * 6.9, VY + 9.5, SP - 0.1, 1.5, 2.2, 1.2) for sx in (-1, 1)]
    base = U([plate, house, lip, _g_interior(rng)] + drifts)
    base = base ^ box(-hp, hp, -hp, hp, 0, 200)
    return {"base": base, "dome": _g_dome() ^ box(-hp, hp, -hp, hp, 0, 200)}


# ================================================================== #191 Turf Longhouse
L_X0, L_X1, L_Y = -30.0, 30.0, 15.5     # turf wall outer extents
L_T = 3.2                               # turf wall thickness
L_TO, L_TI = -28.6, -26.2               # timber end wall outer and inner faces
L_IY = L_Y - L_T                        # interior half-width
L_IX1 = L_X1 - L_T                      # interior back face
L_FT = SP + 4.0                         # stone footing top
L_ZW = SP + 34.0                        # wall top
L_P = math.radians(45.0)
L_TS = 3.0                              # roof slab thickness
L_OE = 1.6                              # eave overhang
L_XE = 31.0                             # roof half-length


def _turf_cuts(L, z0, z1, rng):
    """Face-local turf coursing: horizontal strip joints and, in resin, a herringbone course every
    fourth course (alternating lean; shallow, so the groove flanks stay a small share of the surface)."""
    pitch, gw, d = fdm_pick((2.6, 0.5, 0.4), (3.4, 0.9, 0.5))
    cuts = []
    for k, z in enumerate(np.arange(z0, z1 - 1.0, pitch)):
        cuts.append(box(-L / 2 - 1, L / 2 + 1, -1, d, z, z + gw))
        if config.FDM or k % 4 != 2 or z + pitch > z1 - 0.5:
            continue
        sgn = 1 if (k // 4) % 2 else -1
        band = box(-L / 2 + 1.0, L / 2 - 1.0, -1, 1, z + gw + 0.4, z + pitch - 0.4)   # stop short of the strip joints
        diag = U([box(-0.2, 0.2, -1, 0.22, -2.5, 2.5).rotate((0, sgn * 45, 0)).translate((u, 0, z + (gw + pitch) / 2))
                  for u in np.arange(-L / 2 + 1.0 + rng.uniform(0, 1), L / 2, 2.4)])
        cuts.append(diag ^ band)
    return cuts


def _icicle(x, y, ztop, L):
    r0, r1 = fdm_pick(0.75, 0.8), fdm_pick(0.35, 0.55)
    return U([cyl(x, y, ztop - L, r1, L, config.seg(12), r2=r0), Manifold.sphere(r1, config.seg(10)).translate((x, y, ztop - L))])


def _l_base(rng):
    hx, hy = 1.5 * G, G
    keep = U([box(L_X0 - 1.8, L_X1 + 1.8, -L_Y - 1.8, L_Y + 1.8, 0, 60), box(-hx, L_X0, -9, 9, 0, 60)])
    plate = snow_plate(hx, rng, keep, drifts=4, rocks=3, hy=hy)
    fo = 0.8
    footing = box(L_X0 - fo, L_X1 + fo, -L_Y - fo, L_Y + fo, SP - 0.1, L_FT)
    st = []
    for side, c, L in (("-y", -L_Y - fo, 2 * (L_X1 + fo)), ("+y", L_Y + fo, 2 * (L_X1 + fo)),
                       ("-x", L_X0 - fo, 2 * (L_Y + fo)), ("+x", L_X1 + fo, 2 * (L_Y + fo))):
        st.append(place(stone_texture(L, SP, L_FT, rng, course=(1.8, 2.2), length=(3.0, 5.0), quoins=True), side, c))
    turf = box(L_X0, L_X1, -L_Y, L_Y, SP - 0.1, L_ZW) - box(L_X0 - 1, L_IX1, -L_IY, L_IY, SP - 1, L_ZW + 1)
    cuts = []
    for side, c, L in (("-y", -L_Y, L_X1 - L_X0), ("+y", L_Y, L_X1 - L_X0), ("+x", L_X1, 2 * L_Y)):
        cuts += [place(m, side, c) for m in _turf_cuts(L, L_FT, L_ZW, rng)]
    turf = D(turf, cuts)
    # timber end wall: vertical planks, corner posts, wall plate
    timber = box(L_TO, L_TI, -L_IY - 0.01, L_IY + 0.01, SP - 0.1, L_ZW)
    pg = [box(L_TO - 0.1, L_TO + 0.3, y - 0.17, y + 0.17, SP, L_ZW) for y in np.arange(-L_IY + 2.6, L_IY - 1.0, 2.6)]
    timber = D(timber, pg)
    trim = [box(L_TO - 0.8, L_TO + 0.1, s * L_IY - 1.6 * (s > 0), s * L_IY + 1.6 * (s < 0), L_FT, L_ZW) for s in (-1, 1)]
    trim.append(box(L_TO - 0.8, L_TO + 0.1, -L_IY, L_IY, L_ZW - 2.0, L_ZW))
    # door: frame posts and a wide lintel; blunt icicles under the lintel where wall stands behind them
    dw, dh = 6.5, SP + 31.5
    trim += [box(L_TO - 0.8, L_TO + 0.1, s * dw - 1.5 * (s < 0), s * dw + 1.5 * (s > 0), SP, dh) for s in (-1, 1)]
    trim.append(box(L_TO - 1.0, L_TO + 0.1, -11.0, 11.0, dh, dh + 2.0))
    for y, Lc in ((-10.2, 3.6), (-9.0, 2.4), (9.1, 3.2), (10.3, 2.2)):
        trim.append(_icicle(L_TO - 0.5, y, dh + 0.2, Lc))
    body = U([footing] + st + [turf, timber] + trim)
    body = D(body, [box(L_X0 - 3, L_TI + 0.5, -dw, dw, SP, dh), box(L_X0 - 3, L_TO, -dw, dw, SP, L_FT + 1)])
    sill = box(L_X0 - fo + 0.2, L_TI, -dw, dw, SP - 0.1, SP + 0.6)
    # door leaf swung inward against the left jamb
    lt = fdm_pick(1.2, 1.4)
    leaf = _planks(L_TI, L_TI + 12.0, SP + 0.2, SP + 30.8, -dw + 0.1, -dw + 0.1 + lt)
    straps = [box(L_TI + 0.4, L_TI + 11.4, -dw - 0.3, -dw + 0.6, z, z + fdm_min(0.9, 1.1)) for z in (SP + 5.0, SP + 25.0)]
    # interior: long hearth and fur-covered side benches
    zb = SP + 4.0
    benches = [_platform(-12.0, L_IX1 + 0.1, L_IY - 5.4, L_IY + 0.1, 4.0, ("y0",)),
               _platform(-12.0, L_IX1 + 0.1, -L_IY - 0.1, -L_IY + 5.4, 4.0, ("y1",))]
    hs = fdm_pick(0.9, 1.1)
    kerb = []
    for x in np.arange(-8.0, 10.1, 2.25):
        for y in (-2.6, 2.6):
            kerb.append(Manifold.sphere(hs * rng.uniform(1.0, 1.2), config.seg(14)).scale((1.1, 1, 0.8)).translate((x, y, SP + 0.3)))
    for y in (-1.3, 0.0, 1.3):
        for x in (-9.2, 11.2):
            kerb.append(Manifold.sphere(hs, config.seg(14)).scale((1, 1, 0.8)).translate((x, y, SP + 0.3)))
    lr = fdm_pick(0.7, 0.75)
    hearth = [box(-8.0, 10.0, -1.8, 1.8, SP - 0.1, SP + 0.4),
              cyl_x(-0.6, SP + 0.4 + lr, lr, -3.0, 4.0, config.seg(12)),
              rod((-1.5, 0.9, SP + 0.4 + lr), (3.5, -0.4, SP + 0.4 + lr), lr, config.seg(12))]
    items = [fur(-6.0, 2.0, L_IY - 4.6, L_IY - 0.6, zb, rng), fur(8.0, 16.0, L_IY - 4.8, L_IY - 0.8, zb, rng),
             fur(-4.0, 4.0, -L_IY + 0.6, -L_IY + 4.6, zb, rng), fur(14.0, 22.0, -L_IY + 0.8, -L_IY + 4.8, zb, rng),
             _pot(20.0, 0.0, SP, r=2.0, h=2.6)]
    items += _l_fittings(rng)
    # snow: patches on the footing ledge and drifts against the walls
    snow = [snow_cap(x, s * (L_Y + 0.4), L_FT - 0.1, 2.6, 0.6, 0.5) for x in (-18.0, -4.0, 12.0, 24.0) for s in (-1, 1)]
    snow += [snow_cap(L_X1 + 0.6, y, SP - 0.1, 2.4, 4.0, 2.6) for y in (-9.0, 6.0)]
    snow += [snow_cap(x, s * (L_Y + 0.6), SP - 0.1, 4.5, 2.2, 2.2) for x, s in ((-20.0, 1), (16.0, -1), (4.0, 1))]
    # detail pass: a driftwood pile and a pelt frame along the -y wall, an upturned skin boat on trestles
    # along the +y wall, a chopping block with an axe by the door
    r4 = np.random.default_rng(191 + 13)
    yard = [_l_logpile(2.0, 16.0, -L_Y - 0.6, r4), _l_pelt_frame(-16.0, -21.0, r4), _l_boat(0.0, 20.8, r4),
            _l_chopping_block(-34.2, -13.0)]
    base = U([plate, body, sill, leaf] + straps + benches + kerb + hearth + items + snow + yard)
    return base ^ box(-hx, hx, -hy, hy, 0, 200)


# ------------------------------------------------------------------ detail pass (longhouse yard)
def _l_logpile(x0, x1, y_wall, rng):
    """Driftwood stacked against a long wall outside (wall face at y = y_wall, pile toward -y): three
    rows of crooked logs between two stakes, with a snow cap on top."""
    parts = []
    r = 1.0
    for row in range(3):
        for k in range(3 - row):
            y = y_wall - r - k * 1.9 - row * 0.95
            z = SP - 0.45 + r + row * 1.65
            a = (x0 + rng.uniform(-0.6, 0.4), y + rng.uniform(-0.2, 0.2), z)
            b = (x1 + rng.uniform(-0.4, 0.6), y + rng.uniform(-0.2, 0.2), z + rng.uniform(-0.2, 0.2))
            parts.append(rod(a, b, r * rng.uniform(0.85, 1.1), config.seg(12)))
    for x in (x0 - 0.6, x1 + 0.6):
        parts.append(rod((x, y_wall - 3.0, SP - 0.3), (x, y_wall - 3.2, SP + 6.4), config.r_haft(0.55), config.seg(10)))
    parts.append(snow_cap((x0 + x1) / 2, y_wall - 1.6, SP + 4.6, (x1 - x0) / 2, 1.4, 0.9))
    return U(parts)


def _l_pelt_frame(xc, y, rng):
    """Pelt stretched in a pole frame standing on the snow: two uprights, top and bottom bars and a
    pelt panel (plane XZ) laced into the opening."""
    pr = config.r_haft(0.55)
    parts = []
    for x in (xc - 4.2, xc + 4.2):
        parts.append(rod((x, y, SP - 0.3), (x, y, SP + 13.0), pr, config.seg(10)))
    for z in (SP + 2.4, SP + 12.0):
        parts.append(rod((xc - 5.0, y, z), (xc + 5.0, y, z), pr, config.seg(10)))
    t = fdm_pick(0.8, 1.1)
    pelt = Manifold.batch_hull([cyl_y(xc + sx * 2.2, SP + 7.2 + sz * 3.0, 0.8, y - t / 2, y + t / 2, 16)
                                for sx in (-1, 1) for sz in (-1, 1)] +
                               [cyl_y(xc + sx * 3.0, SP + 7.2, 0.6, y - t / 2, y + t / 2, 16) for sx in (-1, 1)])
    parts.append(pelt)
    lr = config.r_haft(0.4)
    zc = SP + 7.2
    for dz in (-2.4, 0.0, 2.4):                                  # lacing to the uprights
        xe = 3.0 * math.sqrt(max(0.0, 1 - (dz / 4.0) ** 2)) - 0.3
        for s_ in (-1, 1):
            parts.append(rod((xc + s_ * xe, y, zc + dz), (xc + s_ * 4.2, y, zc + dz), lr, config.seg(8)))
    for zb, ze in ((SP + 2.4, zc - 3.7), (SP + 12.0, zc + 3.7)):     # and to the bars
        parts.append(rod((xc, y, zb), (xc, y, ze), lr, config.seg(8)))
    return U(parts)


def _l_boat(xc, y, rng):
    """Small skin boat turned upside down on two trestles to keep it off the snow: a hull of an
    ellipsoid half with gunwale rim and frame ribs (resin), on X-legged trestles, with snow on the keel."""
    L, W = 20.0, 6.0
    zt = SP + 4.6
    hull = Manifold.sphere(1.0, config.seg(40)).scale((L / 2, W / 2, 3.2)).translate((xc, y, zt)) ^ \
        box(xc - L, xc + L, y - W, y + W, zt, zt + 5)
    rim = Manifold.sphere(1.0, config.seg(40)).scale((L / 2 + 0.3, W / 2 + 0.3, 0.9)).translate((xc, y, zt + 0.45)) ^ \
        box(xc - L, xc + L, y - W, y + W, zt, zt + 0.9)
    parts = [hull, rim]
    if not config.FDM:
        parts[0] = D(hull, [box(x - 0.15, x + 0.15, y - W, y + W, zt + 0.6, zt + 5) - Manifold.sphere(1.0, config.seg(40))
                            .scale((L / 2 - 0.35, W / 2 - 0.35, 2.85)).translate((xc, y, zt)) for x in np.arange(xc - 7.5, xc + 7.6, 2.5)])
    lr = config.r_haft(0.55)
    for x in (xc - 5.5, xc + 5.5):
        for s_ in (-1, 1):
            parts.append(rod((x, y - s_ * 2.4, SP - 0.3), (x, y + s_ * 1.6, zt + 0.2), lr, config.seg(10)))
        parts.append(rod((x, y - 2.8, zt + 0.1), (x, y + 2.8, zt + 0.1), lr, config.seg(10)))
    parts.append(snow_cap(xc + 1.0, y, zt + 3.0, 5.5, 1.6, 0.7))
    return U(parts)


def _l_chopping_block(x, y):
    """Chopping block by the door with an axe stuck in it."""
    blk = cyl(x, y, SP - 0.1, 1.9, 3.4, config.seg(20))
    zt = SP + 3.3
    handle = rod((x + 0.2, y, zt + 0.6), (x + 1.0, y + 2.6, zt + 4.0), config.r_haft(0.45), config.seg(10))
    hb = fdm_pick(0.6, 1.0)
    head = Manifold.batch_hull([box(x - 0.4, x + 0.8, y - hb / 2, y + hb / 2, zt - 0.4, zt + 1.0),
                                box(x - 1.1, x - 0.9, y - hb / 2, y + hb / 2, zt - 0.9, zt + 1.4)])
    return U([blk, handle, head])


def _l_fittings(rng):
    """Roof posts in pairs at the bench edges with tie beams (dried fish hanging from the middle
    one), a cooking pot hung from a tripod over the hearth, and a warp-weighted loom against the
    back wall."""
    out = []
    pr = fdm_pick(1.0, 1.1)
    yp = L_IY - 5.6
    zt = L_ZW - 4.5                          # clear of the roof's locating lip
    for x in (-8.0, 6.0, 20.0):
        for s in (-1, 1):
            out.append(cyl(x, s * yp, SP - 0.1, pr, zt - SP + 0.1, config.seg(16)))
        out.append(cyl_y(x, zt - 0.9, fdm_pick(0.9, 1.0), -yp - pr, yp + pr, config.seg(16)))
    cr = config.r_haft(0.4)
    for y, L in ((-3.0, 5.0), (0.0, 6.0), (3.0, 4.6)):                    # dried fish on cords
        zf = zt - 1.8 - 2.0
        out.append(rod((6.0, y, zt - 1.6), (6.0, y, zf + 0.4), cr, config.seg(10)))
        out.append(Manifold.sphere(1.0, config.seg(16)).scale((0.55, 0.9, L / 2)).translate((6.0, y, zf - L / 2 + 0.6)))
        tt = fdm_pick(0.35, 0.6)
        out.append(Manifold.batch_hull([box(6.0 - tt, 6.0 + tt, y - 0.3, y + 0.3, zf - L + 0.9, zf - L + 1.0),
                                        box(6.0 - tt, 6.0 + tt, y - 1.0, y + 1.0, zf - L - 0.4, zf - L - 0.2)]))     # tail
    # tripod over the hearth with a hung pot
    lr = config.r_haft(0.5)
    apex = (1.0, 0.0, SP + 11.0)
    for a in (0.0, 120.0, 240.0):
        fx, fy = 1.0 + 3.4 * math.cos(math.radians(a)), 3.4 * math.sin(math.radians(a))
        out.append(rod((fx, fy, SP - 0.1), apex, lr, config.seg(10)))
    out.append(rod(apex, (1.0, 0.0, SP + 5.6), config.r_haft(0.4), config.seg(10)))
    pot = cyl(1.0, 0.0, SP + 2.4, 1.8, 3.0, config.seg(24), r2=1.5) - cyl(1.0, 0.0, SP + 4.4, 0.8, 2, config.seg(24))
    out += [pot, cyl(1.0, 0.0, SP + 5.3, 0.6, 0.4, config.seg(12))]
    # warp-weighted loom leaning on the back wall: uprights, top beam, cloth panel, weights
    xw = L_IX1
    ct = fdm_pick(0.8, 1.2)
    for s in (-1, 1):
        out.append(rod((xw - 2.4, s * 4.4, SP - 0.1), (xw - 0.5, s * 4.4, SP + 21.0), pr, config.seg(12)))
    out.append(cyl_y(xw - 0.8, SP + 19.8, pr, -5.4, 5.4, config.seg(16)))
    cloth = Manifold.batch_hull([box(xw - 1.0 - ct, xw - 1.0, -3.4, 3.4, SP + 19.0, SP + 19.1),
                                 box(xw - 1.9 - ct, xw - 1.9, -3.4, 3.4, SP + 8.0, SP + 8.1)])
    out.append(cloth)
    out += [Manifold.sphere(0.8, config.seg(12)).translate((xw - 2.0 - ct / 2, y, SP + 7.3)) for y in np.arange(-3.0, 3.1, 1.5)]
    out.append(cyl_y(xw - 2.0 - ct / 2, SP + 8.0, 0.5 if not config.FDM else 0.6, -3.6, 3.6, config.seg(12)))  # shed rod
    return out


def _l_roof(rng):
    tp = math.tan(L_P)
    tv = L_TS / math.cos(L_P)
    Ye = L_Y + L_OE

    def zU(y):
        return L_ZW + (L_Y - abs(y)) * tp
    r_und, r_top = zU(0), zU(0) + tv
    sf = fdm_pick(0.9, 1.4)
    slab = prism([(-Ye, zU(Ye) + sf), (-Ye + sf / tp, zU(Ye) + sf), (0, r_und), (Ye - sf / tp, zU(Ye) + sf),
                  (Ye, zU(Ye) + sf), (Ye, zU(Ye) + tv), (0, r_top), (-Ye, zU(Ye) + tv)], -L_XE, L_XE)
    under_top = prism([(-Ye, L_ZW - 4.0), (Ye, L_ZW - 4.0), (Ye, zU(Ye) + tv), (0, r_top), (-Ye, zU(Ye) + tv)],
                      -L_XE, L_XE)
    tri = [(-L_Y, L_ZW), (L_Y, L_ZW), (0, r_und + 0.2)]
    back = prism(tri, L_IX1, L_X1)
    back = D(back, [place(m, "+x", L_X1) for m in _turf_cuts(2 * L_Y, L_ZW + 0.6, r_und, rng)])
    front = prism(tri, L_TO, L_TI)
    pg = [box(L_TO - 0.1, L_TO + 0.3, y - 0.17, y + 0.17, L_ZW - 0.1, r_und + 1) for y in np.arange(-L_IY + 2.6, L_IY - 1.0, 2.6)]
    zc = L_ZW + 8.0
    vent = xprism(CrossSection([[(0, zc - 2.8), (2.8, zc), (0, zc + 2.8), (-2.8, zc)]]), L_TO - 1, L_TI + 1)
    vframe = xprism(CrossSection([[(0, zc - 4.2), (4.2, zc), (0, zc + 4.2), (-4.2, zc)]]), L_TO - 0.8, L_TO + 0.1)
    front = D(U([D(front, pg), vframe]), [vent])
    parts = [slab, back, front]
    # crossed bargeboards over the front end of the slab
    bt = fdm_pick(1.2, 1.4)
    for s in (-1, 1):
        E = np.array([s * Ye, zU(Ye) + tv])
        A = np.array([0.0, r_top])
        u = (A - E) / np.linalg.norm(A - E)
        n = np.array([-u[1], u[0]]) * (-s)         # outward (upward) normal of this slope
        Bx = A + u * 4.0
        poly = [tuple(E + n * 0.6), tuple(Bx + n * 0.6), tuple(Bx - n * 2.0), tuple(E - n * 2.0)]
        parts.append(xprism(CrossSection([_ccw(poly)]), -L_XE - 0.6, -L_XE - 0.6 + bt))
    # sod and snow on each slope (slope-local: a up-slope from the eave, b out of the surface, e along the ridge)
    sl = Ye / math.cos(L_P)
    for s in (-1, 1):
        Dir = np.array([0, -s * math.cos(L_P), math.sin(L_P)])
        N = np.array([0, s * math.sin(L_P), math.cos(L_P)])
        X = np.cross(Dir, N)
        O = np.array([0, s * Ye, zU(Ye) + tv])
        loc = [cyl(1.6, 0.0, -L_XE, 1.4, 2 * L_XE, config.seg(20))]       # turf eave roll
        aS = 9.0 + rng.uniform(-0.5, 0.5)
        sph = Manifold.sphere(1.0, config.seg(16))
        for _ in range(48):
            a = rng.uniform(3.0, aS + 0.5)
            e = rng.uniform(-L_XE + 2.5, L_XE - 2.5)
            loc.append(sph.scale((rng.uniform(1.4, 2.2), 0.7, rng.uniform(1.8, 3.2))).translate((a, 0.0, e)))
        loc.append(box(aS, sl + 3.0, -0.5, 1.4, -L_XE, L_XE))
        for e in np.arange(-L_XE + 2.0, L_XE - 1.0, 4.5):
            ra = rng.uniform(1.2, 3.2)
            lobe = sph.scale((ra, 1.4, rng.uniform(2.4, 3.4))).translate((aS + rng.uniform(-0.4, 0.4), 0.0, e))
            loc.append(lobe ^ box(-5, sl + 5, -0.5, 3, -L_XE, L_XE))
        m = _slope_xf(U(loc) ^ box(0.0, sl + 5, -1.0, 4.0, -L_XE, L_XE), O, X, Dir, N)
        big = 500
        half = box(-big, big, 0, big, -big, big) if s > 0 else box(-big, big, -big, 0, -big, big)
        parts.append(m ^ half ^ box(-L_XE, L_XE, -Ye - 1, Ye + 1, L_ZW - 5, r_top + 5))
    parts.append(cyl_x(0, r_top + 0.2, 2.6, -L_XE, L_XE, config.seg(32)))
    # smoke louvre on the ridge with a snow cap
    lx = 8.0
    louv = box(lx - 2.2, lx + 2.2, -2.2, 2.2, r_top - 1.0, r_top + 4.5)
    louv = D(louv, [box(lx - 1.4, lx + 1.4, -3, 3, z, z + 0.5) for z in (r_top + 1.6, r_top + 3.0)])
    parts += [louv, box(lx - 2.8, lx + 2.8, -2.8, 2.8, r_top + 4.5, r_top + 5.3),
              snow_cap(lx, 0, r_top + 5.2, 2.6, 2.6, 0.9)]
    # locating rails dropping inside the walls
    ix0, ix1, iy = L_TI + CLEAR, L_IX1 - CLEAR, L_IY - CLEAR
    rails = [box(ix0, ix1, -iy, -iy + 1.6, L_ZW - 3.0, r_top), box(ix0, ix1, iy - 1.6, iy, L_ZW - 3.0, r_top),
             box(ix0, ix0 + 1.6, -iy, iy, L_ZW - 3.0, L_ZW + 0.2), box(ix1 - 1.6, ix1, -iy, iy, L_ZW - 3.0, L_ZW + 0.2),
             box(L_TI - 0.1, ix0 + 1.6, -iy, iy, L_ZW, L_ZW + 2.0), box(ix1 - 1.6, L_IX1 + 0.1, -iy, iy, L_ZW, L_ZW + 2.0)]
    parts.append(U(rails) ^ under_top)
    return U(parts)


def turf_longhouse(seed=191):
    rng = np.random.default_rng(seed)
    hx, hy = 1.5 * G, G
    # built with the timber gable at -X, then mirrored so the door end faces +X (the side and 3/4 views)
    return {"base": _l_base(rng).mirror((1, 0, 0)),
            "roof": (_l_roof(rng) ^ box(-hx, hx, -hy, hy, 0, 200)).mirror((1, 0, 0))}


# ================================================================== #193 Whalebone Hut
B_WI = 12.6               # interior half-width
B_YF, B_YB = -12.0, 6.0   # interior front face; apse centre
B_ZB = SP + 5.0           # stone base top
B_HT = 31.0               # vault apex above the base top
B_TC = 2.4                # hide thickness
B_WO = B_WI + B_TC
B_C = (B_HT ** 2 - B_WO ** 2) / (2 * B_WO)    # pointed-arch arc centre offset
B_R = B_WO + B_C
B_DW = 7.0                # doorway half-width
B_JY = -18.5              # jawbone arch plane


def _b_plan():
    return (CrossSection.square((2 * B_WI, B_YB - B_YF)).translate((-B_WI, B_YF)) +
            CrossSection.circle(B_WI, config.seg(96)).translate((0, B_YB)))


def _ext_z(cs, z0, z1):
    return Manifold.extrude(cs, z1 - z0).translate((0, 0, z0))


def _arch_cs(off):
    """Pointed-arch vault section (x, z) offset by off from the outer hide surface, from z = B_ZB - 1 up."""
    r = B_R + off
    disc = CrossSection.circle(r, config.seg(256))
    a = disc.translate((B_C, B_ZB)) ^ disc.translate((-B_C, B_ZB))
    return a ^ CrossSection.square((80, 80)).translate((-40, B_ZB - 1.0))


def _cavity_cs():
    zi = B_ZB + math.sqrt((B_R - B_TC) ** 2 - B_C ** 2)
    tri = CrossSection([[(-60.0, zi - 60.0), (60.0, zi - 60.0), (0.0, zi)]])
    return _arch_cs(-B_TC) ^ tri


def _half(cs):
    return cs ^ CrossSection.square((80, 80)).translate((0, -10))


def _vault(cs, y0):
    """Straight vault from y0 to the apse centre plus the half-revolved apse behind it."""
    return U([_ext_y(cs, y0, B_YB + 0.01), Manifold.revolve(_half(cs), config.seg(128), 180).translate((0, B_YB, 0))])


def _door_cs(grow=0.0):
    zs, za = SP + 24.0, SP + 32.0
    w = B_DW + grow
    return CrossSection([[(-w, SP - 1.0), (w, SP - 1.0), (w, zs), (0, za + grow), (-w, zs)]])


def _b_surf(z, side):
    """Point and outward normal (x, z) on the outer vault surface at height z, side -1 left / +1 right."""
    h = z - B_ZB
    x = side * (math.sqrt(B_R ** 2 - h ** 2) - B_C)
    nx, nz = x + side * B_C, h
    n = math.hypot(nx, nz)
    return x, nx / n, nz / n


def _b_cover(rng):
    yf = B_YF - B_TC
    shell = D(_vault(_arch_cs(0.0), yf), [_vault(_cavity_cs(), B_YF)])
    shell = shell ^ box(-40, 40, -40, 40, B_ZB, 80)
    plan = _b_plan()
    hem = _ext_z(plan.offset(3.6, JoinType.Round, 2.0, config.seg(64)) - plan, B_ZB, B_ZB + 2.5)
    hem = hem ^ box(-40, 40, yf - 1.2, 40, 0, 80)
    lw, lh = lip_dims()
    g = lip_gap()
    za = B_ZB + lh + g
    grv = [_ext_z(plan.offset(lw + g, JoinType.Round, 2.0, config.seg(64)) - plan.offset(-g, JoinType.Round, 2.0, config.seg(64)),
                  B_ZB - 1.0, za)]
    k, s = 1, 0.2
    while lw + g - k * s > 0.05:
        band = (plan.offset(lw + g - k * s, JoinType.Round, 2.0, config.seg(64)) -
                plan.offset(-g, JoinType.Round, 2.0, config.seg(64)))
        grv.append(_ext_z(band, za + (k - 1) * s - 0.01, za + k * s))
        k += 1
    parts = [D(U([shell, hem]), grv)]
    # whale ribs standing proud of the hide: three across the vault, three radial on the apse
    rib = _arch_cs(fdm_pick(1.2, 1.4)) - _arch_cs(-0.5)
    rib = rib ^ CrossSection.square((80, B_HT + 0.9)).translate((-40, B_ZB))      # blunt the pointed tip
    rt = 1.0
    for y in (yf + rt, -4.0, 2.5):
        parts.append(_ext_y(rib, y - rt, y + rt))
    for az in (40.0, 90.0, 140.0):
        parts.append(_ext_y(_half(rib), -rt, rt).rotate((0, 0, az)).translate((0, B_YB, 0)))
    # rib feet: knuckled bone ends on the hem
    for x, y in ((-1, yf + rt), (1, yf + rt), (-1, -4.0), (1, -4.0), (-1, 2.5), (1, 2.5)):
        parts.append(Manifold.sphere(1.6, config.seg(16)).scale((1.0, 0.9, 1.1)).translate((x * (B_WO + 0.5), y, B_ZB + 1.8)))
    for az in (40.0, 90.0, 140.0):
        a = math.radians(az)
        parts.append(Manifold.sphere(1.6, config.seg(16)).scale((1.0, 0.9, 1.1)).translate(
            ((B_WO + 0.5) * math.cos(a), B_YB + (B_WO + 0.5) * math.sin(a), B_ZB + 1.8)))
    # stitched hide seams at two heights between the ribs
    rs = fdm_pick(0.6, 1.0)
    for z in (B_ZB + 9.0, B_ZB + 19.0):
        for side in (-1, 1):
            x, nx, nz = _b_surf(z, side)
            for y0, y1 in ((yf + 2 * rt + 0.6, -4.0 - rt - 0.6), (-4.0 + rt + 0.6, 2.5 - rt - 0.6), (2.5 + rt + 0.6, B_YB)):
                parts.append(stitch_seam((x, y0, z), (x, y1, z), rs, max(2, int((y1 - y0) / 1.6)), normal=(nx, 0, nz)))
        x, nx, nz = _b_surf(z, 1)
        r = x
        for a0, a1 in ((0.0, 40.0), (40.0, 90.0), (90.0, 140.0), (140.0, 180.0)):
            for t0, t1 in zip(np.linspace(a0, a1, 4)[:-1], np.linspace(a0, a1, 4)[1:]):
                if t0 in (a0,) and a0 > 0:
                    t0 += 4.0
                if t1 == a1 and a1 < 180:
                    t1 -= 4.0
                p0 = (r * math.cos(math.radians(t0)), B_YB + r * math.sin(math.radians(t0)), z)
                p1 = (r * math.cos(math.radians(t1)), B_YB + r * math.sin(math.radians(t1)), z)
                tm = math.radians((t0 + t1) / 2)
                parts.append(stitch_seam(p0, p1, rs, 3, normal=(nx * math.cos(tm), nx * math.sin(tm), nz)))
    # snow lying along the ridge between the ribs
    zt = B_ZB + B_HT
    for y0, y1 in ((-11.0, -5.4), (-2.6, 1.2)):
        parts.append(Manifold.sphere(1.0, config.seg(20)).scale((2.2, (y1 - y0) / 2, 1.4)).translate((0, (y0 + y1) / 2, zt - 0.6)))
    body = U(parts)
    return D(body, [_ext_y(_door_cs(), yf - 3.0, B_YF + 0.5)])


def _rubble(rng):
    """Lumpy stones over the outer face of the base wall, in two courses."""
    out = _b_plan().offset(3.2, JoinType.Round, 2.0, config.seg(64))
    poly = np.asarray(out.to_polygons()[0], float)
    seglen = np.linalg.norm(np.roll(poly, -1, 0) - poly, axis=1)
    cum = np.concatenate([[0], np.cumsum(seglen)])
    stones = []
    for k, z in enumerate((SP + 1.3, SP + 3.7)):
        s = rng.uniform(0, 2.0) + 1.8 * (k % 2)
        while s < cum[-1]:
            i = int(np.searchsorted(cum, s) - 1)
            i = max(0, min(i, len(poly) - 1))
            t = (s - cum[i]) / max(seglen[i], 1e-9)
            p = poly[i] + (poly[(i + 1) % len(poly)] - poly[i]) * t
            if abs(p[0]) > B_DW + 1.0 or p[1] > B_YF:
                d = poly[(i + 1) % len(poly)] - poly[i]
                ang = math.degrees(math.atan2(d[1], d[0]))
                r = rng.uniform(1.5, 2.0)
                stones.append(Manifold.sphere(1.0, config.seg(14)).scale((r * 1.1, 0.9, r * 0.62)).rotate((0, 0, ang)).translate(
                    (p[0], p[1], z)))
            s += rng.uniform(3.3, 4.2)
    return stones


def _jaw_arch(rng):
    xf, zt = 9.5, SP + 37.0
    Rj = (xf ** 2 + (zt - SP) ** 2) / (2 * xf)
    th1 = math.degrees(math.asin((zt - SP) / Rj)) + 2.8
    parts = []
    for s in (-1, 1):
        pts = []
        for t in np.linspace(0, th1, 26):
            a = math.radians(t)
            pts.append((s * (xf - Rj + Rj * math.cos(a)), B_JY, SP - 0.2 + Rj * math.sin(a)))
        radii = np.linspace(1.8, fdm_pick(0.95, 1.0), len(pts))
        for (p, q), r in zip(zip(pts[:-1], pts[1:]), radii):
            parts.append(rod(p, q, r, config.seg(16)))
            parts.append(Manifold.sphere(r, config.seg(16)).translate(q))
        parts.append(Manifold.sphere(2.1, config.seg(16)).scale((1, 0.8, 1)).translate((s * xf, B_JY, SP + 0.8)))
        for k in range(3):
            a = math.radians(120 * k + 30 + rng.uniform(-15, 15))
            rr = rng.uniform(1.4, 1.9)
            bx, by = s * xf + 3.0 * math.cos(a), B_JY + 2.6 * math.sin(a)
            parts.append(Manifold.sphere(rr, config.seg(16)).scale((1, 1, 0.65)).translate((bx, by, SP + 0.2)))
            parts.append(snow_cap(bx, by, SP + 0.2 + 0.6 * rr, rr * 0.6, rr * 0.6, 0.45))
    lr = fdm_pick(1.4, 1.5)
    parts.append(cyl(0, B_JY, zt - 2.6, lr, 3.4, config.seg(20)))
    parts.append(cyl(0, B_JY, zt - 1.6, lr + 0.4, 0.8, config.seg(20)))
    return U(parts)


def _b_base(rng):
    hp = G
    keep = U([_ext_z(_b_plan().offset(5.5, JoinType.Round, 2.0, config.seg(48)), 0, 60),
              box(-12.5, 12.5, -hp, B_YF, 0, 60)])
    plate = snow_plate(hp, rng, keep, drifts=3, rocks=1)
    plan = _b_plan()
    wall = _ext_z(plan.offset(3.2, JoinType.Round, 2.0, config.seg(64)) - plan, SP - 0.3, B_ZB)
    lw, lh = lip_dims()
    lip = _ext_z(plan.offset(lw, JoinType.Round, 2.0, config.seg(64)) - plan, B_ZB - 0.3, B_ZB + lh)
    gap = box(-B_DW, B_DW, B_YF - 10, B_YF + 0.5, SP, B_ZB + 3)
    body = D(U([wall, lip] + _rubble(rng)), [gap])
    zb = SP + 4.0
    plat = xprism(CrossSection([[(B_YB - 3.0, SP - 0.1), (B_YB + 20.0, SP - 0.1), (B_YB + 20.0, zb),
                                 (B_YB - 1.0, zb), (B_YB - 3.0, zb - 2.0)]]), -20, 20)
    plat = plat ^ cyl(0, B_YB, SP - 0.2, B_WI + 0.2, 6, config.seg(96))
    items = [plat, fur(-8.0, -0.5, B_YB + 1.0, B_YB + 8.5, zb, rng), fur(1.0, 8.5, B_YB + 0.5, B_YB + 7.5, zb, rng),
             cyl_x(B_YB + 10.0, zb + 1.2, 1.3, -4.5, 4.5, config.seg(20)),
             _hearth_ring(0.0, -2.0, SP, 3.0, 7, rng)]
    # stone lamp on a flat stone, and a whale-vertebra stool
    items += [box(-9.5, -6.5, -8.5, -5.5, SP - 0.1, SP + 1.2), _stone_lamp(-8.0, -7.0, SP + 1.2)]
    vx, vy = 7.5, -6.5
    vert = cyl(vx, vy, SP - 0.1, 2.5, 2.4, config.seg(32)) - cyl(vx, vy, SP + 2.0, 1.6, 1.0, config.seg(24), r2=2.2)
    vert = U([vert, box(vx - 4.2, vx + 4.2, vy - 0.7, vy + 0.7, SP - 0.1, SP + 1.4), box(vx - 0.7, vx + 0.7, vy, vy + 4.0, SP - 0.1, SP + 1.6)])
    items.append(vert)
    snow = [snow_cap(x, y, SP - 0.1, 2.8, 2.0, 1.6) for x, y in ((-17.5, 4.0), (16.5, -6.0), (9.0, 21.0))]
    base = U([plate, body, _jaw_arch(rng)] + items + snow)
    return base ^ box(-hp, hp, -hp, hp, 0, 200)


def bone_hut(seed=193):
    rng = np.random.default_rng(seed)
    return {"base": _b_base(rng), "cover": _b_cover(rng) ^ box(-G, G, -G, G, 0, 200)}


ARCTIC_HALLS = {
    "arctic_great_dome": ("Communal Snow Dome", (3, 3), great_dome),
    "arctic_turf_longhouse": ("Turf Longhouse", (3, 2), turf_longhouse),
    "arctic_bone_hut": ("Whalebone Hut", (2, 2), bone_hut),
}

great_dome.open_view = (("dome",),)
turf_longhouse.open_view = (("roof",),)
bone_hut.open_view = (("cover",),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/arctic_halls.py",
#  "items": [
#   {"id": "village:arctic_bone_hut", "name": "Whalebone Hut", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/arctic_bone_hut.jpg", "function": "bone_hut",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_great_dome", "name": "Communal Snow Dome", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/arctic_great_dome.jpg", "function": "great_dome",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_turf_longhouse", "name": "Turf Longhouse", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/arctic_turf_longhouse.jpg", "function": "turf_longhouse",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}}
#  ]}
# ///

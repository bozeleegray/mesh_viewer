"""Japan-Inspired Village (#230): Temple Main Hall (#235, `jp_temple_hall`, 3x3).

A large timber-and-plaster temple hall on a dressed-stone platform in a raked-gravel square. A plank
veranda with a railing runs round all four sides, reached by a broad flight of steps at the front
between two stone lanterns. Stepped bracket clusters stand on the wall heads under the eaves. The
two-tier roof is one removable piece: a wide round-tile hip roof with lifted corners over the hall
and veranda, a plaster-and-timber clerestory band standing on it, and an upper round-tile
hip-and-gable roof with raised ridge ends (curved roof kit, vkit_hip.hip_roof, #136). The front
opens across three bays whose lattice doors stand slid aside. Inside: floorboards, four round
interior columns, and at the back an altar dais with a canopy on posts, a lotus-shaped (stepped)
pedestal carrying a gilded orb, two candle stands, two vases of branches, an offering table, a
large incense burner, a drum on a stand and a row of cushions. Two pieces: walls and roof.
Original design; not a copy of a specific building."""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.jp_teahouse import _lantern
from village.vkit import CLEAR, FLOOR, T, D, U, box, cyl, cyl_x, cyl_y, floorboards, on_face, prism, rod, shell
from village.vkit_fit import make_room
from village.vkit_hip import gable_outline, hip_roof
from village.vkit_masonry import ashlar_texture, lattice_screen, plaster_timber_texture, shoji_panel

H3 = 38.1 - 0.3                        # plate half size
W_, D_, HW = 44.0, 34.0, 33.0          # hall shell
CY = 3.0
ZP = 4.0                               # platform top
PX, PY = 30.0, 25.0                    # platform half sizes
VER = 5.0                              # veranda width
ZV = ZP + 1.6                          # veranda deck top
OE1, OE2 = 7.0, 4.0                    # lower and upper eaves
UW, UD, UH = 30.0, 22.0, 9.5           # clerestory band (upper block) size and height (7.0 before #573)
LIP = 3.0


def _brackets(L, hw):
    """Face-local stepped bracket clusters on the wall head under the 45-degree roof soffit: three
    stacked blocks widening upward and stepping out, each 0.3 mm clear of the soffit."""
    parts = []
    n = max(2, int(round(L / 7.0)))
    for k in range(n + 1):
        u = -L / 2 + 2.0 + (L - 4.0) * k / n
        for i, (dd, ww) in enumerate(((1.0, fdm_pick(1.4, 2.2)), (2.0, fdm_pick(2.2, 2.8)), (3.0, fdm_pick(3.0, 3.4)))):
            z1 = hw - dd - 0.3
            z0 = z1 - fdm_pick(1.3, 2.4)
            parts.append(box(u - ww / 2, u + ww / 2, -dd, 0.05, z0, z1))
        parts.append(box(u - 0.9, u + 0.9, -1.4, 0.05, hw - 6.6, hw - 4.6))     # bearing block
        # #573: a projecting arm across the middle tier with a bearing block on each end
        ah = fdm_pick(0.8, 1.2)
        parts.append(box(u - 3.4, u + 3.4, -1.8, 0.05, hw - 2.3 - ah, hw - 2.3))
        for su in (-1, 1):
            parts.append(box(u + su * 3.0 - 0.7, u + su * 3.0 + 0.7, -1.0, 0.05, hw - 2.31, hw - 1.4))
    # #573: rafter ends between the clusters, running down parallel to the 45-degree soffit
    rr = fdm_pick(0.5, 0.6)
    us = [-L / 2 + 2.0 + (L - 4.0) * k / n for k in range(n + 1)]
    for u in np.arange(-L / 2 + 1.2, L / 2 - 1.0, 1.8):
        if min(abs(u - c) for c in us) < 4.4:
            continue
        parts.append(rod((u, 0.05, hw - 1.0), (u, -2.2, hw - 3.25), rr, 8))
    return U(parts)


def _interior(rng):
    w, d = W_, D_
    ix0, ix1, iy0, iy1 = -w / 2 + T, w / 2 - T, -d / 2 + T, d / 2 - T
    zf = FLOOR
    parts = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            parts.append(cyl(sx * 10.0, sy * 6.0 + 1.0, zf - 0.1, 1.5, HW - zf + 0.05, config.seg(32)))
            parts.append(cyl(sx * 10.0, sy * 6.0 + 1.0, zf - 0.1, 2.2, 0.9, config.seg(32)))
    # altar dais at the back with a canopy on four posts
    ay0 = iy1 - 9.0
    dais = box(-12.0, 12.0, ay0, iy1 + 0.01, zf - 0.1, zf + 2.4) + box(-9.0, 9.0, ay0 + 1.5, iy1 + 0.01, zf + 2.3, zf + 4.0)
    step = box(-4.0, 4.0, ay0 - 2.0, ay0 + 0.1, zf - 0.1, zf + 1.2)
    za = zf + 4.0
    posts = [box(x - 0.6, x + 0.6, y - 0.6, y + 0.6, za - 0.1, za + 18.0) for x in (-7.5, 7.5) for y in (ay0 + 2.5, iy1 - 0.7)]
    canopy = box(-8.4, 8.4, ay0 + 1.6, iy1 + 0.01, za + 18.0, za + 19.2)
    valance = box(-8.4, 8.4, ay0 + 1.6, ay0 + 1.6 + fdm_min(0.8, 1.2), za + 16.6, za + 18.05)
    # stepped lotus pedestal with an orb
    ped = [cyl(0, iy1 - 4.0, za - 0.1, 3.2, 1.2, config.seg(40)), cyl(0, iy1 - 4.0, za + 1.0, 2.4, 1.2, config.seg(40)),
           cyl(0, iy1 - 4.0, za + 2.1, 2.4, 1.4, config.seg(40), r2=3.2)]
    petals = [Manifold.sphere(1.0, 16).scale((0.9, 0.9, 1.3)).translate((2.6 * np.cos(a), iy1 - 4.0 + 2.6 * np.sin(a), za + 3.6))
              for a in np.linspace(0, 2 * np.pi, 10, endpoint=False)]
    orb = Manifold.sphere(2.4, config.seg(40)).translate((0, iy1 - 4.0, za + 6.2)) + cyl(0, iy1 - 4.0, za + 3.3, 1.4, 2.0, config.seg(24))
    halo = cyl_y(0, za + 7.0, 4.2, iy1 - 1.2, iy1 - 0.4, config.seg(48)) - cyl_y(0, za + 7.0, 3.2, iy1 - 2, iy1 + 1, config.seg(48))
    halo = halo + box(-0.6, 0.6, iy1 - 1.2, iy1 + 0.01, za - 0.1, za + 3.2)
    parts += [dais, step, canopy, valance, orb, halo] + posts + ped + petals
    # candle stands and vases on the dais, offering table and incense burner in front
    for sx in (-1, 1):
        x = sx * 5.0
        parts.append(cyl(x, ay0 + 3.4, za - 0.1, 1.0, fdm_min(0.6, 1.0), config.seg(24)) + cyl(x, ay0 + 3.4, za, fdm_pick(0.4, 0.55), 4.6, 12) +
                     cyl(x, ay0 + 3.4, za + 4.5, 0.8, fdm_min(0.5, 1.0), config.seg(24)) + cyl(x, ay0 + 3.4, za + 5.0, fdm_pick(0.45, 0.55), 1.4, 12))
        vx = sx * 9.5
        parts.append(cyl(vx, ay0 + 1.2, zf + 2.3, 1.1, 3.0, config.seg(24), r2=0.6) + cyl(vx, ay0 + 1.2, zf + 5.2, 0.8, 0.8, config.seg(24)))
        parts.append(rod((vx, ay0 + 1.2, zf + 5.8), (vx + sx * 0.8, ay0 + 0.6, zf + 9.4), config.r_haft(0.45), 8))
    tbl = box(-5.0, 5.0, ay0 - 6.0, ay0 - 3.0, zf + 3.0, zf + 3.0 + fdm_min(0.8, 1.2))
    tlegs = [box(x - 0.5, x + 0.5, ay0 - 5.6, ay0 - 3.4, zf - 0.1, zf + 3.1) for x in (-4.4, 4.4)]
    fruit = [Manifold.sphere(0.8, 16).translate((x, ay0 - 4.5, zf + 4.4)) for x in (-2.5, -1.2, 2.0)]
    burner = cyl(0, ay0 - 10.0, zf - 0.1, 1.6, 1.2, config.seg(32)) + cyl(0, ay0 - 10.0, zf + 1.0, 1.2, 1.0, config.seg(32), r2=2.6) + \
        cyl(0, ay0 - 10.0, zf + 2.0, 2.6, 1.6, config.seg(40))
    burner = burner - cyl(0, ay0 - 10.0, zf + 2.8, fdm_pick(1.9, 1.5), 2, config.seg(32))
    ears = [box(sx * 2.4 - fdm_min(0.4, 0.55), sx * 2.4 + fdm_min(0.4, 0.55), ay0 - 10.5, ay0 - 9.5, zf + 3.4, zf + 4.8) for sx in (-1, 1)]
    parts += [tbl, burner] + tlegs + fruit + ears
    # drum on a stand to the right, cushions in a row
    dx, dy = 16.0, iy0 + 9.0
    parts += [box(dx - 2.6, dx + 2.6, dy - 0.6, dy + 0.6, zf - 0.1, zf + 7.0) - box(dx - 1.8, dx + 1.8, dy - 1, dy + 1, zf + 1.2, zf + 6.3),
              cyl_y(dx, zf + 4.0, 2.6, dy - 1.4, dy + 1.4, config.seg(40))]
    parts += [box(x - 1.6, x + 1.6, ay0 - 15.0, ay0 - 12.0, zf - 0.1, zf + 0.9) for x in (-6.0, -2.0, 2.0, 6.0)]
    return U(parts)


def _walls(rng):
    za = fdm_pick(1.0, 1.6)
    plate = box(-H3, H3, -H3, H3, 0, za)
    rp, rw, rd = fdm_pick(1.6, 2.4), fdm_pick(0.6, 1.0), fdm_pick(0.4, 0.5)
    rakes = [box(-H3 - 0.1, H3 + 0.1, y - rw / 2, y + rw / 2, za - rd, za + 1) for y in np.arange(-H3 + 2.2, H3 - 1.8, rp)]
    keep = box(-PX - 0.5, PX + 0.5, CY - PY - 9.0, CY + PY + 0.5, -1, 5)
    plate = D(plate, [U(rakes) - keep])
    platform = box(-PX, PX, CY - PY, CY + PY, 0, ZP)
    texs = []
    for i, face in enumerate(("front", "right", "back", "left")):
        L = 2 * PX if face in ("front", "back") else 2 * PY
        tex = ashlar_texture(L, 0.0, ZP, rng, parity=i % 2, quoins=False, drafted=False, course=(1.9, 2.1))
        texs.append(on_face(tex, face, 2 * PX, 2 * PY).translate((0, CY, 0)))
    coping = box(-PX - 0.4, PX + 0.4, CY - PY - 0.4, CY + PY + 0.4, ZP - fdm_min(0.8, 1.4), ZP)
    yf = CY - PY
    steps = [box(-9, 9, yf - 7.2 + 1.8 * k, yf + 0.1, 0, ZP * (k + 1) / 4) for k in range(4)]
    cheeks = [box(sx * 9 - 1.2, sx * 9 + 1.2, yf - 7.6, yf + 0.1, 0, ZP + 0.6) for sx in (-1, 1)]
    lanterns = [_lantern(sx * 16.0, yf - 6.0) for sx in (-1, 1)]

    # veranda deck round the hall with a railing; open at the front stair
    w, d = W_, D_
    vx, vy = w / 2 + VER, d / 2 + VER
    deck = box(-vx, vx, -vy, vy, ZP - 0.1, ZV) - box(-w / 2 + 0.5, w / 2 - 0.5, -d / 2 + 0.5, d / 2 - 0.5, ZP - 1, ZV + 1)
    g = fdm_pick(0.34, 0.6)
    if not config.FDM:
        rings = []
        for k in np.arange(w / 2 + 1.2, vx - 0.3, 1.2):
            kk = k - w / 2 + d / 2
            rings.append(box(-k - g / 2, k + g / 2, -kk - g / 2, kk + g / 2, ZV - 0.3, ZV + 1) - box(-k + g / 2, k - g / 2, -kk + g / 2, kk - g / 2, ZV - 1, ZV + 2))
        deck = D(deck, rings)
    vstep = box(-7.0, 7.0, -vy - 0.1, -vy + 1.4, ZP - 0.1, ZV)
    pw = fdm_min(0.9, 1.1)
    rx, ry = vx - 0.7, vy - 0.7
    posts, rails = [], []
    gap = 7.5                                                        # half-width of the front opening
    for x in np.linspace(-rx, rx, 13):
        if abs(x) < gap:
            continue
        posts.append(box(x - pw / 2, x + pw / 2, -ry - pw / 2, -ry + pw / 2, ZV - 0.1, ZV + 6.0))
    for x in np.linspace(-rx, rx, 13):
        posts.append(box(x - pw / 2, x + pw / 2, ry - pw / 2, ry + pw / 2, ZV - 0.1, ZV + 6.0))
    for y in np.linspace(-ry, ry, 9):
        posts += [box(sx * rx - pw / 2, sx * rx + pw / 2, y - pw / 2, y + pw / 2, ZV - 0.1, ZV + 6.0) for sx in (-1, 1)]
    for z, rh in ((ZV + 6.0, fdm_min(0.9, 1.1)), (ZV + 3.4, fdm_min(0.7, 1.0))):
        ring = box(-rx - pw / 2, rx + pw / 2, -ry - pw / 2, ry + pw / 2, z - rh, z) - box(-rx + pw / 2, rx - pw / 2, -ry + pw / 2, ry - pw / 2, z - 2, z + 1)
        ring = ring - box(-gap + 0.6, gap - 0.6, -ry - 2, -ry + 2, z - 2, z + 1)
        rails.append(ring)
    caps = [Manifold.sphere(0.8 if not config.FDM else 1.0, 16).translate((sx * x, -ry, ZV + 6.3)) for sx in (-1, 1) for x in (rx, rx * 5 / 6 if rx * 5 / 6 > gap else rx)]
    # #573: balusters under the lower rail, and heavier corner posts with onion-shaped metal caps
    bb, bpit = fdm_pick((0.55, 1.3), (1.0, 2.0))
    zb_top = ZV + 3.4 - fdm_min(0.7, 1.0) + 0.05
    for x in np.arange(-rx + bpit, rx - bpit / 2, bpit):
        if abs(x) >= gap:
            posts.append(box(x - bb / 2, x + bb / 2, -ry - bb / 2, -ry + bb / 2, ZV - 0.1, zb_top))
        posts.append(box(x - bb / 2, x + bb / 2, ry - bb / 2, ry + bb / 2, ZV - 0.1, zb_top))
    for y in np.arange(-ry + bpit, ry - bpit / 2, bpit):
        posts += [box(sx * rx - bb / 2, sx * rx + bb / 2, y - bb / 2, y + bb / 2, ZV - 0.1, zb_top) for sx in (-1, 1)]
    for sx in (-1, 1):
        for sy in (-1, 1):
            cx_, cy_ = sx * rx, sy * ry
            posts.append(box(cx_ - 0.9, cx_ + 0.9, cy_ - 0.9, cy_ + 0.9, ZV - 0.1, ZV + 6.6))
            caps += [cyl(cx_, cy_, ZV + 6.55, 0.6, 0.4, 12), Manifold.sphere(0.95, 16).scale((1, 1, 0.9)).translate((cx_, cy_, ZV + 7.6)),
                     cyl(cx_, cy_, ZV + 8.3, 0.6, 1.0, 12, r2=fdm_pick(0.1, 0.35))]
    ver = U([deck, vstep] + posts + rails + caps).translate((0, CY, 0))

    # hall shell
    body = shell(w, d, HW, floor=FLOOR)
    bays = [(-13.0, 10.0), (0.0, 12.0), (13.0, 10.0)]
    door_cuts = [box(u - bw / 2, u + bw / 2, -0.1, T + 0.1, FLOOR, FLOOR + 27.0) for u, bw in bays]
    wins = {"front": [], "back": [(-12.0, 9.0), (12.0, 9.0)], "left": [(-6.0, 8.0), (6.0, 8.0)], "right": [(-6.0, 8.0), (6.0, 8.0)]}
    adds = []
    for face in ("front", "right", "back", "left"):
        L = w if face in ("front", "back") else d
        cuts = [box(u - ww / 2, u + ww / 2, -0.1, T + 0.1, 14.0, 24.0) for u, ww in wins[face]]
        if face == "front":
            cuts += door_cuts
        for c in cuts:
            body = body - on_face(c, face, w, d)
        adds.append(on_face(plaster_timber_texture(L, FLOOR, HW - 6.8, cuts=cuts, post_pitch=L / 4 + 0.1, tie=0.5), face, w, d))
        tie = box(-L / 2, L / 2, -0.7, 0.05, HW - 6.6 - fdm_min(0.8, 1.2), HW - 6.6)                       # head tie beam
        if face == "front":
            # #573: stop the tie beam at the door bays. Added after the door cuts, it spanned all three
            # open bays as a free 0.75 x 1.2 mm bar: the FDM audit's fragile cluster
            tie = D(tie, [box(u - bw / 2 - 1.0, u + bw / 2 + 1.0, -2, 2, 0, 100) for u, bw in bays])
        adds.append(on_face(tie, face, w, d))
        adds.append(on_face(_brackets(L, HW), face, w, d))
        for u, ww in wins[face]:
            fr = box(u - ww / 2 - 1.0, u + ww / 2 + 1.0, -fdm_min(0.8, 1.2), 0.05, 13.0, 25.0) - box(u - ww / 2, u + ww / 2, -2, 1, 14.0, 24.0)
            adds += [on_face(lattice_screen(u, 14.0, ww, 10.0), face, w, d), on_face(fr, face, w, d)]
    front = []
    for u, bw in bays:
        front.append(box(u - bw / 2 - 1.0, u + bw / 2 + 1.0, -0.9, T, FLOOR + 27.0, FLOOR + 29.0))
    # lattice doors slid aside behind the posts between the bays (outer bays slide outward)
    front.append(shoji_panel(-21.8, -16.8, FLOOR + 0.2, FLOOR + 26.8, rail=0.0))
    front.append(shoji_panel(16.8, 21.8, FLOOR + 0.2, FLOOR + 26.8, rail=0.0))
    adds.append(on_face(U(front), "front", w, d))
    body = U([body] + adds)
    body = D(body, [floorboards(w, d, FLOOR, pitch=2.6)])
    body = U([body, _interior(rng)])
    hall = body.translate((0, CY, ZP))
    return U([plate, platform, coping, hall, ver] + texs + steps + cheeks + lanterns)


def _cavity(w, d, z_wall, cap=None):
    """45-degree hip-shaped cavity under the clerestory core, on the lip plane (at most `cap` half sizes)."""
    hx, hy = w / 2 - T - CLEAR - 1.6, d / 2 - T - CLEAR - 1.6
    if cap is not None:
        hx, hy = min(hx, cap[0]), min(hy, cap[1])
    z0 = z_wall - LIP - 0.01
    top = box(-(hx - hy) - 0.01, (hx - hy) + 0.01, -0.01, 0.01, z0 + hy, z0 + hy + 0.01)
    return Manifold.batch_hull([box(-hx, hx, -hy, hy, z0, z0 + 0.01), top]), z0 + hy


def _gable_grooves(roof, info):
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
    return D(roof, cuts)


def _roof(seed):
    zw = ZP + HW
    lower, info = hip_roof(W_, D_, zw, np.random.default_rng(seed + 1), kind="tile", gable=None, oe=OE1,
                           s0=0.7, s1=1.4, p=1.2, lift=2.2, ridge_rise=0.0, lip_depth=LIP)
    H, A, B = info["H"], info["A"], info["B"]
    ax, ay = UW / 2, UD / 2
    z_f = max(float(H(A - ax)), float(H(B - ay))) + 0.6
    cav, ridge = _cavity(W_, D_, zw, cap=(ax - 1.5, ay - 1.5))
    z_f = max(z_f, ridge + 2.4)
    core = box(-ax, ax, -ay, ay, zw - LIP, z_f) - cav
    band = box(-ax, ax, -ay, ay, z_f - 0.1, z_f + UH)
    texs = []
    for face in ("front", "right", "back", "left"):
        L = UW if face in ("front", "back") else UD
        cuts = [box(u - 2.2, u + 2.2, -0.1, 0.4, 1.6, UH - 1.6) for u in np.linspace(-L / 2 + 4.0, L / 2 - 4.0, int(L // 6))]
        t = plaster_timber_texture(L, 0.0, UH, post_pitch=L / 4 + 0.1, tie=0.5)
        vents = [box(u - 2.2, u + 2.2, -0.9, 0.05, 1.6, UH - 1.6) - box(u - 1.6, u + 1.6, -1.0, -0.3, 2.2, UH - 2.2) for u in np.linspace(-L / 2 + 4.0, L / 2 - 4.0, int(L // 6))]
        # #573: vertical lattice bars in each vent
        bw_, bp_ = fdm_pick((0.5, 1.0), (1.0, 1.6))
        for u in np.linspace(-L / 2 + 4.0, L / 2 - 4.0, int(L // 6)):
            vents += [box(x - bw_ / 2, x + bw_ / 2, -0.8, -0.25, 2.15, UH - 2.15) for x in np.arange(u - 1.6 + bp_ / 2, u + 1.6, bp_)]
        texs.append(on_face(D(t, cuts), face, UW, UD).translate((0, 0, z_f)))
        texs += [on_face(v, face, UW, UD).translate((0, 0, z_f)) for v in vents]
        texs.append(on_face(_brackets(L, UH + 0.0), face, UW, UD).translate((0, 0, z_f)))
    upper, info2 = hip_roof(UW, UD, z_f + UH, np.random.default_rng(seed + 2), kind="tile", gable=6.0, oe=OE2,
                            s0=0.5, s1=1.5, p=1.6, lift=1.8, ridge_rise=2.2, lip_depth=LIP)
    upper = _gable_grooves(upper, info2)
    roof = U([lower, core, band, upper] + texs)
    return roof.translate((0, CY, 0))


@make_room(("walls", "roof"))
def jp_temple_hall(seed=235):
    rng = np.random.default_rng(seed)
    return {"walls": _walls(rng), "roof": _roof(seed)}


jp_temple_hall.open_view = (("roof",),)

JP_TEMPLE_HALL = {
    "jp_temple_hall": ("Temple Main Hall", (3, 3), jp_temple_hall),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_temple_hall.py",
#  "items": [
#   {"id": "village:jp_temple_hall", "name": "Temple Main Hall", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/jp_temple_hall.jpg", "function": "jp_temple_hall",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///

"""Japan-Inspired Village (#230): Fishing Hut and Net Racks (#248, `jp_fishing_hut`, 2x1).

A shore hut with net-drying racks on a sand-and-water base: a small thatched hut with a hip-and-gable
thatch roof stands on the sand bank at the back right, bamboo racks with draped nets and hanging fish
dry on the left, and a small boat is pulled up on the shore, moored to a stake at the water's edge
(the front, -Y, is the water side). Two pieces: base (with hut walls, racks and boat) and the
removable roof. Detail pass: a plank jetty with a bucket and a basket of fish by the door. Original design; not a copy of a specific building."""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.coast_kit import hanging_fish, wall_net
from village.jp_farmhouse import _lattice, _pits
from village.swamp_walks import _net
from village.vkit import FLOOR, T, D, U, bevel_plate, box, cyl, cyl_x, on_face, prism, rod, walls
from village.vkit_fit import make_room
from village.vkit_hip import hip_roof

ZW, ZS, SHORE = 1.2, 2.4, -6.0         # water surface, sand top, sand front edge (y)
HX, HY = 12.0, 2.5                     # hut centre
HWID, HDEP, HH = 21.0, 15.0, 33.0      # wall shell
OE = 2.4                               # thatch eave


def _pole(x, y, z0, h):
    """Bamboo pole with node rings."""
    r = config.r_haft(0.7)
    parts = [rod((x, y, z0), (x, y, z0 + h), r, seg=8)]
    for dz in (4.0, 9.0, 14.0, 19.0):
        if dz < h - 1.0:
            parts.append(cyl(x, y, z0 + dz, r + fdm_pick(0.25, 0.35), fdm_min(0.6, 1.0), seg=8))
    return U(parts)


def _panel(xa, xb, y, h, L, side):
    """Net panel hanging over the top bar, leaning 12 degrees away from it (side -1 front, +1 back)."""
    a = np.radians(12.0)
    m = _net(xa, xb, 0.0, 0.0, L).rotate((-12.0 * side, 0, 0))
    m = m.translate((0, y + 0.4 * side - side * L * np.sin(a), ZS + h - 1.0 - L * np.cos(a)))
    zb, yb = ZS + h - 1.0 - L * np.cos(a), y + 0.4 * side - side * L * np.sin(a)
    s = Manifold.sphere(1.0, config.seg(12)).scale((0.9, 0.72, 0.72))
    floats = [s.translate((x, yb, zb + 0.3)) for x in np.arange(xa + 0.8, xb - 0.5, 3.2)]
    return U([m] + floats)


def _skiff(L, W, h=3.2):
    """Small open boat with a pointed bow (+X) and a square stern, bottom at z = 0: thick-walled hull
    (1.2 mm, 1.5 mm FDM) flaring outward, one thwart and an oar lying inside."""
    wt = fdm_pick(1.2, 1.5)

    def plan(L_, W_, z):
        pts = [(-L_ / 2, -W_ / 2 * 0.8), (L_ / 6, -W_ / 2), (L_ / 2, 0.0), (L_ / 6, W_ / 2), (-L_ / 2, W_ / 2 * 0.8)]
        return [box(x - 0.01, x + 0.01, y - 0.01, y + 0.01, z, z + 0.01) for x, y in pts]

    hull = Manifold.batch_hull(plan(L - 3.0, W - 2.0, 0.0) + plan(L, W, h))
    inner = Manifold.batch_hull(plan(L - 3.0 - 2 * wt, W - 2.0 - 2 * wt, wt) + plan(L - 2.4 * wt, W - 2 * wt, h + 0.5))
    thwart = box(-1.0, 1.0, -W / 2 + 0.5, W / 2 - 0.5, h - 1.2, h - 0.3)
    oar = rod((-L / 2 + 2.0, -0.8, wt + 0.5), (L / 2 - 3.5, 0.6, wt + 0.5), config.r_haft(0.55), seg=8)
    blade = box(-L / 2 + 1.2, -L / 2 + 4.2, -1.6, 0.0, wt - 0.1, wt + fdm_min(0.7, 1.1))
    return U([hull - inner, thwart, oar, blade])


def _rack(x0, x1, y, h):
    """Bamboo net-drying rack: three poles, a top bar and a lower bar, nets draped over the top bar."""
    xm = (x0 + x1) / 2
    parts = [_pole(x, y, ZS - 0.3, h) for x in (x0, xm, x1)]
    rb = config.r_haft(0.6)
    parts.append(rod((x0 - 1.0, y, ZS + h - 1.0), (x1 + 1.0, y, ZS + h - 1.0), rb, seg=8))
    parts.append(rod((x0 - 1.0, y, ZS + h - 9.0), (x1 + 1.0, y, ZS + h - 9.0), rb, seg=8))
    L = h - 7.0
    for a, b in ((x0, xm), (xm, x1)):
        for side in (-1, 1):
            parts.append(_panel(a + 1.4, b - 1.4, y, h, L, side))
    return U(parts)


def _jetty(x0, x1, y0, y1):
    """Short plank jetty from the sand bank out over the water: a deck resting on the sand at its back
    end (y1), plank joints along X on resin, four posts down into the water (the front pair stand 1.2 mm
    proud as bollards) and a hooped bucket near the end."""
    dt = fdm_pick(1.0, 1.3)
    z0, z1 = ZS - 0.1, ZS - 0.1 + dt
    deck = box(x0, x1, y0, y1, z0, z1)
    if not config.FDM:
        deck = D(deck, [box(x0 - 1, x1 + 1, y - 0.15, y + 0.15, z1 - 0.3, z1 + 0.1) for y in np.arange(y0 + 1.25, y1 - 0.5, 1.25)])
    parts = [deck]
    rp = config.r_haft(0.8)
    for x in (x0 + 0.5, x1 - 0.5):
        for y, top in ((y0 + 0.5, z1 + 1.2), (y0 + 3.6, z1 - 0.05)):
            parts.append(cyl(x, y, ZW - 0.2, rp, top - ZW + 0.2, 10))
    bx, by = x1 - 1.9, y0 + 2.3
    w = fdm_pick(0.6, 1.0)
    bucket = cyl(bx, by, z1 - 0.05, 1.0, 2.0, 20, r2=1.2) - cyl(bx, by, z1 + 0.6, 1.2 - w, 2, 20)
    hoops = [cyl(bx, by, z1 + z, 1.08 + z * 0.1 + 0.15, fdm_min(0.4, 0.7), 20) for z in (0.3, 1.3)]
    handle = rod((bx - 1.0, by, z1 + 1.9), (bx + 1.0, by, z1 + 1.9), config.r_haft(0.35), seg=8)
    return U(parts + [bucket, handle] + hoops)


def _fish_basket(x, y, rng):
    """Round woven basket of the catch beside the door: tapering body with weave rings (resin), a rim,
    and fish heads and tails poking up out of it."""
    w = fdm_pick(0.7, 1.0)
    body = cyl(x, y, ZS - 0.1, 1.6, 3.0, 24, r2=2.1)
    body = body - cyl(x, y, ZS + 1.6, 2.1 - w, 3, 24)
    if not config.FDM:
        body = D(body, [cyl(x, y, ZS + z, 2.5, 0.25, 24) - cyl(x, y, ZS + z - 1, 1.55 + z * 0.17, 3, 24) for z in (0.7, 1.5, 2.3)])
    parts = [body, cyl(x, y, ZS + 2.85, 2.25, fdm_min(0.5, 0.8), 24) - cyl(x, y, ZS + 2.0, 2.1 - w, 3, 24)]
    parts.append(cyl(x, y, ZS + 1.5, 2.1 - w + 0.05, 0.9, 24))                  # the catch filling it
    for a, tilt in ((20, 25), (140, -20), (260, 15)):
        ar = np.radians(a)
        fx, fy = x + 0.6 * np.cos(ar), y + 0.6 * np.sin(ar)
        f = Manifold.sphere(1.0, 12).scale((fdm_pick(0.45, 0.6), fdm_pick(0.35, 0.6), 1.4)).rotate((tilt, 0, a)).translate((fx, fy, ZS + 3.0))
        parts.append(f)
    return U(parts)


@make_room(("walls", "roof"))
def jp_fishing_hut(seed=248):
    rng = np.random.default_rng(seed)
    # ---- water plate with drifting ripples
    # FDM: a 0.3 mm bevel keeps the 1.2 mm plate's rim at least 0.9 mm thick (0.6 mm with the default)
    plate = bevel_plate(-25.2, 25.2, -12.5, 12.5, ZW, bev=fdm_pick(0.6, 0.3))
    rh = fdm_min(0.25, 0.45)
    rw = fdm_min(0.7, 1.1)
    adds = []
    for _ in range(10):
        ln = rng.uniform(5, 9)
        x, y = rng.uniform(-20, 20), rng.uniform(-11.0, SHORE - 1.0)
        adds.append(Manifold.cylinder(ln, rw / 2, rw / 2, 12).rotate((0, 90, 0)).scale((1, 1, rh / (rw / 2)))
                    .translate((-ln / 2, 0, 0)).rotate((0, 0, float(rng.uniform(-25, 25))))
                    .translate((x, y, ZW - 0.05)))
    ripples = U(adds) ^ box(-24.4, 24.4, -11.8, SHORE - 0.3, 0, 5)

    # ---- sand bank sloping into the water at 45 degrees, pitted
    bank = prism([(SHORE - 1.2, ZW - 0.1), (12.5, ZW - 0.1), (12.5, ZS), (SHORE, ZS)], -25.2, 25.2)
    bank = bank ^ box(-25.2, 25.2, -12.5, 12.5, 0, 10) ^ bevel_plate(-25.2, 25.2, -12.5, 12.5, ZS)
    bank = D(bank, [_pits(-24.5, 24.5, SHORE + 0.5, 12.0, ZS, rng, density=0.18)])

    # ---- hut walls with lattice windows, packed-earth floor, rope coil and barrel
    faces = {"left": [{"kind": "door", "u": 0.0, "z0": FLOOR, "w": 10.0, "h": 30.0}],
             "back": [{"kind": "window", "u": 0.0, "z0": 16.0, "w": 7.0, "h": 7.0, "shutters": False}],
             "front": [{"kind": "window", "u": 4.0, "z0": 16.0, "w": 7.0, "h": 7.0, "shutters": False}]}
    body = walls(HWID, HDEP, HH, faces, "timber", rng, plinth=3.0)
    for face, ops in faces.items():
        for o in ops:
            if o["kind"] != "window":
                continue
            body = body - on_face(box(o["u"] - o["w"] / 2, o["u"] + o["w"] / 2, -0.1, T + 0.1, o["z0"], o["z0"] + o["h"]), face, HWID, HDEP)
            body = body + on_face(_lattice(o["u"], o["z0"], o["w"], o["h"]), face, HWID, HDEP)
    body = body.translate((HX, HY, 0))
    fx0, fx1, fy0, fy1 = HX - HWID / 2 + T, HX + HWID / 2 - T, HY - HDEP / 2 + T, HY + HDEP / 2 - T
    floor = box(fx0, fx1, fy0, fy1, 0, ZS + 0.4) - _pits(fx0, fx1, fy0, fy1, ZS + 0.4, rng, density=0.3)
    rope = cyl(HX + 5.0, HY + 3.0, ZS + 0.4, 2.2, 1.4) - cyl(HX + 5.0, HY + 3.0, ZS, 1.0, 3)
    barrel = cyl(HX + 5.5, HY - 2.5, ZS + 0.4, 1.9, 4.5, r2=1.7)
    net = on_face(wall_net(-8.0, 0.0, 8.0, 24.0, rng), "front", HWID, HDEP).translate((HX, HY, 0))

    # ---- net racks with draped nets and drying fish
    r1y, r2y = 8.0, 0.5
    racks = [_rack(-23.0, -3.0, r1y, 22.0), _rack(-14.0, -3.0, r2y, 18.0)]
    fish = [hanging_fish(x, r1y, ZS + 22.0 - 9.0) for x in (-18.0, -8.0)]

    # ---- beached boat, mooring stake and rope
    boat = _skiff(15.0, 5.8).rotate((0, 0, 78.0)).translate((-17.5, -4.5, ZW - 0.2))
    bb = boat.bounding_box()
    dx = max(0.0, -25.2 + 0.3 - bb[0]) - max(0.0, bb[3] - 25.2 + 0.3)
    dy = max(0.0, -12.5 + 0.3 - bb[1]) - max(0.0, bb[4] - 12.5 + 0.3)
    boat = boat.translate((dx, dy, 0))
    c = np.array([-17.5 + dx, -4.5 + dy])
    ends = [c + 7.0 * np.array([np.cos(np.radians(78)), np.sin(np.radians(78))]) * s for s in (-1, 1)]
    sx, sy = -15.5, -11.0
    end = min(ends, key=lambda e: (e[0] - sx) ** 2 + (e[1] - sy) ** 2)
    stake = rod((sx, sy, ZW - 0.2), (sx, sy, ZW + 6.0), config.r_haft(0.8), seg=8)
    line = rod((sx, sy, ZW + 5.6), (float(end[0]), float(end[1]), ZW + 4.8), config.r_haft(0.4), seg=8)

    # ---- detail pass: jetty with a bucket, a basket of fish by the door
    extras = [_jetty(7.2, 12.6, -11.9, -5.2), _fish_basket(-0.4, -2.6, rng)]
    walls_piece = U([plate, ripples, bank, body, floor, rope, barrel, net] + racks + fish + [boat, stake, line] + extras)

    # ---- thatched hip-and-gable roof with a ridge log
    roof, info = hip_roof(HWID, HDEP, HH, np.random.default_rng(seed + 1), kind="thatch", gable=7.5, oe=OE,
                          s0=0.6, s1=1.5, p=1.5, lift=0.0)
    px = 25.2 - HX
    pole = cyl_x(0, roof.bounding_box()[5] - 0.8, config.r_haft(1.1), -px, px)
    roof = U([roof, pole]).translate((HX, HY, 0))
    return {"walls": walls_piece, "roof": roof}


jp_fishing_hut.open_view = (("roof",),)

JP_FISHING_HUT = {
    "jp_fishing_hut": ("Fishing Hut and Net Racks", (2, 1), jp_fishing_hut),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_fishing_hut.py",
#  "items": [
#   {"id": "village:jp_fishing_hut", "name": "Fishing Hut and Net Racks", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/jp_fishing_hut.jpg", "function": "jp_fishing_hut",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///

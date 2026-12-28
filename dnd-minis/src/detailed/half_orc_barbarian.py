"""Half-Orc Barbarian (#25), Medium, 25 mm base: a muscular half-orc in a wide, aggressive stance (left foot
forward), a double-bitted greataxe raised overhead in both hands mid-swing: the left hand low near the butt,
the right hand above it, the haft rising over the right shoulder with the head poised to come down.

Head: the orc kit's prognathous face (heavy bossed brow with frown furrows, deep-set hooded eyes, broad flat
nose, massive jaw with a jutting lower lip) with two lower tusks; shorter, half-orc ears (a hollowed bowl,
a rolled rim, two notches, iron rings in the left ear). Mohawk: a crest of swept-back locks in strand groups
from the hairline to the crown, with a bound, twisted queue hanging onto the upper back. Scars as 0.15 mm
grooves: across the brow and cheek, the chest, the right upper arm and the left thigh.

Body: the orc kit's modelled musculature (trapezius, sternocleidomastoids, three-headed deltoids, pectorals
with a lower border and sternal furrow, serratus fingers, obliques, a rectus abdominis cut by tendinous
grooves and the linea alba, scapulae, erector spinae, lats; biceps, triceps, brachioradialis and flexor
mass); veins over the forearms and biceps; skin with low lumps and pores. The shoulders are lifted for the
raised arms.

Gear: a fur loincloth (front, back and side flaps of fur-textured hide with ragged hems) on a broad belt
with a skull buckle; a fur mantle over the left shoulder (a pelt dome over the deltoid and trapezius,
hanging fore and aft, a dangling paw with three claws on the chest) held by a strap across the chest to the
right hip; leather wraps spiralling round both forearms from the wrist toward the elbow; hide boots with
crossed bindings and rolled cuffs.

Greataxe: a double-bitted head (two symmetric crescent blades, lens-section with ground bevels, a few nicks)
on an oval socket with forged lips, short riveted langets, a long spiral leather grip under both hands and
an iron ferrule at the butt. The blades face forward and back, in the plane of the swing, inside the 25 mm
base disk. Rocky base.

Realism pass: the loincloth and mantle fur, ridged noise stretched downward that read as dripping wax, is the
Bugbear's strand fur (`StrandFur`): tiers of pointed locks lying down the hide, streaked with fine hair
strands along their lie (on FDM, the plain locks, lower). The skin's lumps and pores are halved, as the skin
read as warty rather than weathered.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailed.biped import lerp, rays_points, strap, tube
from detailed.bugbear import StrandFur, _perp
from detailed.canine import _n
from detailed.canine import fur_pass
from detailed.orc_warrior import AxeBlade
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Box, Cone, Sphere, frame

META = {"name": "Half-Orc Barbarian", "diam": 25.0, "size": "M", "height": 33.0, "color": (126, 134, 108)}
TAGS = {"category": "hero", "race": "half-orc", "creature_type": "humanoid", "role": "barbarian",
        "weapons": ["greataxe"], "gear": ["belt", "forearm wraps"], "armor": "none", "features": ["mohawk", "tusks",
        "scars", "loincloth", "boots", "muscular"], "pose": "mid-swing"}
INFO = {}


def build():
    return rustmodel.build("half_orc_barbarian", INFO)  # dnd-models/src/models/half_orc_barbarian.rs


# used by other Python models
CRESCENT = [(0.95, 0.6), (1.25, 1.6), (2.05, 2.85), (3.05, 4.1), (3.6, 4.85), (2.7, 5.2), (1.35, 5.4), (0.0, 5.45),
            (-1.35, 5.4), (-2.7, 5.2), (-3.6, 4.85), (-3.05, 4.1), (-2.05, 2.85), (-1.25, 1.6), (-0.95, 0.6)]


class _Bare:
    """Default region for canine.fur_pass that leaves the surface alone."""

    def value(self, P):
        return np.zeros(len(P))


def strand_fur(f, caps, flow, seed, width, length, amp, quiet=()):
    """Strand fur (realism pass): lock tiers along `flow`, streaked with fine hair strands, where the
    capsules apply; elsewhere the surface is left as it is."""
    fur_pass(f, [StrandFur(caps, flow, width, length, amp, seed, strand=0.24)], _Bare(), quiet=quiet, band=0.7)


def groove_scar(f, rays, r=0.15):
    """Scar cut as a groove of radius r along surface points hit by rays."""
    pts = []
    for p, nn in rays_points(f, rays, t_max=6.0):
        if not pts or np.linalg.norm(p - pts[-1]) < 2.2:
            pts.append(p)
    if len(pts) >= 2:
        tube(f, pts, r, k=0.04, op="sub")


def double_greataxe(f, B, T, fwd_hint, seed):
    """Haft from butt B to the eye centre T; two crescent blades along +-e, e being fwd_hint made
    perpendicular to the haft. Returns e."""
    B, T = np.asarray(B, float), np.asarray(T, float)
    d = _n(T - B)
    e = _perp(fwd_hint, d)
    nrm = np.cross(d, e)
    rh = config.r_haft(0.55)
    rf = config.r_feature
    L = float(np.linalg.norm(T - B))
    tube(f, [B, T + d * 1.45], [rh * 1.06, rh], k=0.05)  # haft
    f.add(Cone(T + d * 1.4, T + d * 1.65, rh * 0.95, rh * 0.75), k=0.06)  # haft end, proud of the eye
    f.add(Cone(B - d * 0.15, B + d * 0.9, rh + 0.2, rh + 0.16), k=0.05)  # iron ferrule
    f.add(Sphere(B - d * 0.25, rh + 0.12), k=0.1)
    for t in (0.25, 0.75):
        f.add(Cone(B + d * (0.9 * t - 0.06), B + d * (0.9 * t + 0.06), rh + 0.26), k=0.03)
    u_, v_, _w = frame(d)
    t0, t1 = 0.1, 0.55  # one long spiral leather grip under both hands
    n_turn = (t1 - t0) * L / 0.42
    ts = np.linspace(t0, t1, int(n_turn * 10) + 2)
    pts = [B + (T - B) * t + (rh + 0.02) * (math.cos(2 * math.pi * n_turn * (t - t0) / (t1 - t0)) * u_ +
                                             math.sin(2 * math.pi * n_turn * (t - t0) / (t1 - t0)) * v_) for t in ts]
    tube(f, pts, rf(0.17), k=0.04)
    for t in (t0, t1):
        p = B + (T - B) * t
        f.add(Cone(p - d * 0.12, p + d * 0.12, rh + 0.2), k=0.04)
    Mh = np.stack([e, nrm, d], 1)
    f.add(Box(T, (0.9, 0.8, 1.45), 0.35, Mh), k=0.12)  # oval socket
    for a in (-1.5, 1.4):
        f.add(Box(T + d * a, (0.98, 0.88, config.fdm_pick(0.3, 0.5)), 0.12, Mh), k=0.06)  # forged lips
    for s in (-1, 1):  # short riveted langets down the haft
        a0, a1 = T - d * 1.55 + nrm * s * rh * 0.9, T - d * 3.0 + nrm * s * rh * 0.9
        f.add(Box((a0 + a1) / 2, (0.36, config.fdm_pick(0.32, 0.55), 0.78), 0.12, np.stack([e, nrm * s, d], 1)), k=0.06)
        f.add(Sphere(lerp(a0, a1, 0.6) + nrm * s * 0.25, rf(0.2)), k=0.03)
    te = config.fdm_pick(0.62, 1.02)
    rng = np.random.default_rng(seed)
    for sg in (-1, 1):
        es = e * sg
        f.add(AxeBlade(T, d, es, np.cross(d, es), CRESCENT, config.fdm_pick(1.6, 1.75), config.fdm_pick(1.05, 1.25),
                       3.0, te, 0.22, seed + (sg > 0)), k=0.18)
        for a, b, r in ((1.9 * sg, 5.25, 0.24), (-0.5 * sg, 5.47, 0.28), (-2.4 * sg, 5.12, 0.2)):  # nicks
            f.sub(Sphere(T + d * a + es * (b + 0.12), r), k=0.04)
        if not config.FDM:  # forge scale pits
            for _ in range(6):
                a, b = rng.uniform(-2.0, 2.0), rng.uniform(1.6, 3.8)
                f.sub(Sphere(T + d * a + es * b + nrm * rng.choice((-1, 1)) * 0.78, 0.22), k=0.05)
    return e


def forearm_wrap(f, el, wr, seed, turns=3.0):
    """Leather strip spiralling round the forearm from the wrist toward the elbow, with a binding at each end."""
    ax = _n(wr - el)
    u = _n(np.cross(ax, (0.3, 0.2, 1.0)))
    v = np.cross(ax, u)
    rays = []
    for t in np.linspace(0, 1, int(turns * 10) + 1):
        a = 2 * math.pi * turns * t + seed
        rays.append((lerp(wr, el, 0.05 + 0.55 * t), math.cos(a) * u + math.sin(a) * v))
    strap(f, rays_points(f, rays, off=0.0, t_max=3.5), 0.62, 0.28)
    for t in (0.05, 0.62):
        c0 = lerp(wr, el, t)
        ring = rays_points(f, [(c0, math.cos(a) * u + math.sin(a) * v) for a in np.radians(np.arange(0, 360, 30))], t_max=3.5)
        strap(f, ring, 0.5, 0.3, closed=True)


def measure_height(m):
    """Crown of the head (below the mohawk) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/half_orc_barbarian.py",
#  "items": [
#   {"id": "detail:half_orc_barbarian", "name": "Half-Orc Barbarian", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/half_orc_barbarian.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["boots", "loincloth", "mohawk", "muscular", "scars", "tusks"],
#     "gear": ["belt", "forearm wraps"],
#     "pose": ["mid-swing"],
#     "race": ["half-orc"],
#     "role": ["barbarian"],
#     "weapons": ["greataxe"]}}
#  ]}
# ///

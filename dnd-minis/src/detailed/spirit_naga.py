"""Spirit Naga, Large, 50 mm base: a great serpent with a cruel, human-like face, its body coiled in a
spiral and its forepart rearing high in a pronounced S-curve, the head striking forward, a fan of ribbed
crest fins flared behind the head, the mouth open to cast a spell, a necrotic orb floating at the tip of
its tail.

Body: a tapering tube along a spiral on the ground (`salamander.tail_curve`-style, a 1.4-turn coil) that
rises from the centre into a reared S-curve neck. Overlapping scales cover it (`_scales`, a displacement
round the body polyline), crossed by raised chevron bands every 5.5 mm; broad overlapping ventral scutes
run up the front of the reared part and a ridge of small dorsal spines down the back. Head (scaled 1.12):
a human-like face set in a serpent's head: arched, scowling brows over a high brow ridge, deep-set eyes
with slit pupils (resin), a long straight nose with flared nostrils, high cheekbones, nasolabial folds
cut into the cheeks, the upper lip drawn up on one side in a sneer, a pointed chin, the jaw dropped open
on two long fangs and a forked tongue; long hair hanging down the neck in clumped locks (a core and three
twisting strands each). Crest: a fan of seven ribbed fins round the back of the head, a thin webbed
membrane between the ribs with a minor ray in each panel, a fin spine at each rib tip. Tail tip raised,
holding a necrotic orb wreathed in a band and three spiralling wisps of energy.

Base (flagstone): a cracked altar stone clear of the coil, carved with runes on its front and topped by
a skull, and scattered bones.

Engraved HP 75 (SRD 5.1 Spirit Naga).

Conventions: millimetres, Z up, the naga faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import rustmodel

META = {"name": "Spirit Naga", "diam": 50.0, "size": "L", "height": 50.0, "color": (92, 104, 120)}
TAGS = {"category": "monster", "race": "naga", "creature_type": "monstrosity", "role": "spellcaster",
        "weapons": ["bite", "spells"], "gear": ["orb", "altar"], "armor": "none",
        "features": ["serpent body", "human face", "crest fins", "fangs", "coils"], "pose": "rearing from its coils"}
INFO = {}


def _ss(x):
    x = np.clip(x, 0.0, 1.0)
    return x * x * (3.0 - 2.0 * x)


def _scales(f, pts, rads, amp, L0, ncol=16, sl=0.9, band=None):
    """Overlapping scales as a displacement of the surface band round the body polyline: rows of `ncol`
    scales, alternate rows offset by half a scale, each rising from its overlapped root to a curved free
    edge facing the tail. band = (period, half width, rise): smooth raised chevron bands across the back
    every `period` mm along the body, the scales flattened inside them. The relief fades on thin parts."""
    pts = np.asarray(pts, float)
    idx = np.nonzero(np.abs(f.d) < 0.6)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    seg = np.diff(pts, axis=0)
    ln = np.linalg.norm(seg, axis=1)
    cum = np.r_[0.0, np.cumsum(ln)]
    best = np.full(len(P), np.inf)
    L = np.zeros(len(P))
    si = np.zeros(len(P), int)
    rad = np.zeros_like(P)
    for i in range(len(seg)):
        t = np.clip(((P - pts[i]) @ seg[i]) / (ln[i] ** 2), 0.0, 1.0)
        v = P - (pts[i] + t[:, None] * seg[i])
        d = np.linalg.norm(v, axis=1)
        m = d < best
        best[m], L[m], si[m], rad[m] = d[m], cum[i] + t[m] * ln[i], i, v[m]
    rr = np.interp(L, cum, rads)
    w = _ss((rr + 0.4 - best) / 0.3) * _ss((L - L0) / 1.0) * _ss((cum[-1] - 0.6 - L) / 0.6) * np.clip(rr / 1.6, 0.0, 1.0)
    T = seg[si] / ln[si][:, None]
    S = np.cross(T, np.array([0.0, 0.0, 1.0]))
    S /= np.maximum(np.linalg.norm(S, axis=1), 1e-9)[:, None]
    U = np.cross(S, T)
    th = np.arctan2(np.einsum("ij,ij->i", rad, U), np.einsum("ij,ij->i", rad, S))
    a = L / sl
    row = np.floor(a)
    b = th / (2 * math.pi) * ncol + 0.5 * row
    fb = b - np.floor(b) - 0.5
    saw = a + 1.1 * fb * fb
    saw = saw - np.floor(saw)
    disp = amp * (0.45 - saw ** 1.3)
    if band is not None:
        per, half, rise = band
        ph = (L + 0.8 * rr * np.cos(th) ** 2) / per  # chevrons pointing to the head along the spine
        bnd = _ss((half - np.abs(ph - np.round(ph)) * per) / 0.2)
        disp = disp * (1.0 - 0.75 * bnd) - rise * bnd
    f.d[idx] = (f.d[idx] + w * disp).astype(np.float32)


def build():
    return rustmodel.build("spirit_naga", INFO)  # dnd-models/src/models/spirit_naga.rs


def measure_height(m):
    """Top of the head above the base top (crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/spirit_naga.py",
#  "items": [
#   {"id": "detail:spirit_naga", "name": "Spirit Naga", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/spirit_naga.jpg", "hp": 75, "armor_class": 15, "challenge": 8.0, "stat_block": "Spirit Naga (SRD 5.1)", "engraved": "HP 75",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["astral-plane", "caves", "desert", "forest", "jungle", "mountain", "ruins", "temple", "underdark"],
#     "features": ["coils", "crest fins", "fangs", "human face", "serpent body"],
#     "gear": ["altar", "orb"],
#     "immunity": ["poison"],
#     "pose": ["rearing from its coils"],
#     "race": ["naga"],
#     "role": ["spellcaster"],
#     "weapons": ["bite", "spells"]}}
#  ]}
# ///

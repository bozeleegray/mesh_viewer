"""Sobek, Medium, 25 mm base: the crocodile-headed god of the Nile in Egyptian myth, crowned with ram
horns, a sun disc and tall ostrich plumes. He strides along the reedy bank of the river, the was-sceptre
planted in his right hand and an ankh held out by its loop in his left, a sacred crocodile at his side.

Detail pass: his own body instead of the Anubis's (`anubis.god_build`), which was a smooth mannequin.
- Body: broad chest and shoulders with pectorals, a six-part belly, flanks, shoulder blades and a spine furrow;
  deltoids, biceps and forearms; thighs, kneecaps, shins and calves.
- Head: a long, heavy crocodile head with raised eyes and nostrils, a waved lip line, teeth that interlock outside
  it, and rows of keeled scutes from the brow to the nape. It rises out of a striped, three-part wig.
- Crown: a drum with a rearing cobra, waved and twisted ram horns, a rimmed sun disc and two feathered plumes.
- Dress: a broad collar of bead rows, a finely pleated kilt with a banded apron, arm bands and wristlets.

Base (earth): the river bank. Water laps at the front in ripples with a lily pad; papyrus grows behind; a small
crocodile has hauled itself out beside him.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import rustmodel
from detailkit import config
from detailkit.sdf import Func, Noise3, smax
from detailed.undead import Tube, spline

META = {"name": "Sobek", "diam": 25.0, "size": "M", "height": 34.0, "color": (96, 110, 80)}
TAGS = {"category": "monster", "race": "sobek", "creature_type": "celestial", "role": "river god",
        "weapons": ["was-sceptre", "bite"], "gear": ["ankh", "crown", "kilt", "broad collar"], "armor": "none",
        "features": ["crocodile head", "teeth", "ram horns", "sun disc", "plumes"], "pose": "striding, sceptre planted, ankh held out"}
INFO = {}


def _limb(pts, rs, n=6):
    Q = np.array(spline(pts, n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


class Flat(Func):
    """A primitive given in a local frame (columns of M), stretched by `sc` along the local axes."""

    def __init__(self, prim, c, M, sc):
        self.p, self.c, self.M, self.sc = prim, np.asarray(c, float), np.asarray(M, float), np.asarray(sc, float)
        lo, hi = prim.bbox()
        cs = np.array([[(lo, hi)[i][0], (lo, hi)[j][1], (lo, hi)[k][2]] for i in (0, 1) for j in (0, 1) for k in (0, 1)]) * self.sc
        w = cs @ self.M.T + self.c
        super().__init__(self._d, w.min(0), w.max(0))

    def _d(self, X, Y, Z):
        d = [X - self.c[0], Y - self.c[1], Z - self.c[2]]
        q = [sum(self.M[a, i] * d[a] for a in range(3)) / self.sc[i] for i in range(3)]
        return self.p(*q) * float(self.sc.min())


def _hammered(f, box, fn):
    """Displace the band of the field inside box (lo, hi) by fn(X, Y, Z)."""
    i0, i1 = f._window(np.asarray(box[0], float), np.asarray(box[1], float))
    sl = tuple(slice(a, b) for a, b in zip(i0, i1))
    X, Y, Z = f.grid(i0, i1)
    cur = f.d[sl]
    b = np.abs(cur) < 0.8
    Xb, Yb, Zb = (np.broadcast_to(A, cur.shape)[b] for A in (X, Y, Z))
    cur[b] = (cur[b] + fn(Xb, Yb, Zb)).astype(np.float32)


def _kilt(H, J):
    """Finely pleated kilt wrapped to the front, with a stiff banded apron panel."""
    z0, z1 = H + 9.2, H + 15.7
    ns = Noise3(2.0, 5)

    def fn(X, Y, Z):
        q = np.clip((z1 - Z) / (z1 - z0), 0, 1.05)
        cy = -0.1 - 0.42 * q
        rx, ry = 2.5 + 0.98 * q ** 0.7, 1.95 + 1.75 * q ** 0.62
        x, y = X, Y - cy
        r = (np.abs(x / rx) ** 2.6 + np.abs(y / ry) ** 2.6) ** (1 / 2.6) + 1e-6
        a = np.arctan2(x, -y)
        pl = 0.13 * np.abs(np.sin(17 * a + 0.35 * ns(X, Y, Z))) * np.clip(q * 5, 0.2, 1)
        d = (r - 1) * np.minimum(rx, ry) * 0.92 + pl
        hem = z0 + 0.55 * np.clip(np.cos(a), -0.6, 0) * -1.0
        # hollow under the hem
        return smax(smax(d, np.maximum(Z - z1, hem - Z), 0.12), -np.maximum(Z - hem - 1.0, d + config.fdm_pick(0.7, 1.1)), 0.2)
    return Func(fn, (-3.8, -4.6, z0 - 0.1), (3.8, 3.5, z1 + 0.1))


def build():
    return rustmodel.build("sobek", INFO)  # dnd-models/src/models/sobek.rs


def measure_height(m):
    """Top of the skull above the base top (crown excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sobek.py",
#  "items": [
#   {"id": "detail:sobek", "name": "Sobek", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 34.0, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["temple", "water"],
#     "features": ["crocodile head", "plumes", "ram horns", "sun disc", "teeth"],
#     "gear": ["ankh", "broad collar", "crown", "kilt"],
#     "origin": ["egyptian"],
#     "pose": ["striding, sceptre planted, ankh held out"],
#     "race": ["sobek"],
#     "role": ["river god"],
#     "weapons": ["bite", "was-sceptre"]}}
#  ]}
# ///

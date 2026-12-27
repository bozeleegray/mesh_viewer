"""Royal Capital (#209): trim kit for the arch, fountain, jail, mage tower and market hall
(#223-#226, #228): dressed limestone ashlar, round-tower ashlar cuts, slate cones with finials, a
carved royal crest (original design) and hanging banners. The wall pieces and their dog-bone clip
live in capital_kit.

Face-local frame as in vkit: x along the face, y = 0 on the surface with relief proud toward -y,
z up.
"""
import numpy as np

from village.vkit import prism

# (a, b, e) -> (x = a, y = -e, z = b): a polygon drawn in the face plane (x, z), extruded out of
# the face toward -y over e. Determinant +1.
XZ = np.array([[1, 0, 0], [0, 0, -1], [0, 1, 0]], float)

LIMESTONE = (196, 188, 170)


def relief(poly, p, back=0.3):
    """Face-local relief: polygon in (x, z) standing p proud of the face (y from -p to back)."""
    return prism(poly, -back, p, A=XZ)


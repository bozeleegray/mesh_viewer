"""Arthropod anatomy helpers: podomeres (leg segments) and jointed limbs without ball joints.

A real arthropod leg is a chain of hollow cuticle tubes. Each segment (podomere) is narrow at its base,
where it is tucked into the rim of the segment before it, swells to a belly and ends in a slightly flared
rim; consecutive segments meet at a narrow articular membrane, not a sphere. Segments are rarely round in
section: femora are flattened side to side or top to bottom, and scorpion and beetle segments carry
lengthwise keels (carinae).

Podomere is one primitive per segment with an elliptical section (flat < 1 flattens it along `up`), a
smooth radius profile and optional keels; jointed_ops chains them, hard-unioning the distal segments into
one primitive so no joint bulges, and putting a small membrane sphere (narrower than both rims) at each
articulation to close the wedge on the outside of the bend.

With --fdm, sections stay near round and no radius drops below 0.5 mm (1.0 mm across), so legs, necks and
antennae print with a 0.4 mm nozzle.

Conventions: millimetres, Z up.
"""

import numpy as np


def curve(p0, p1, p2, n):
    """n + 1 points on the quadratic Bezier p0, p1, p2."""
    p0, p1, p2 = (np.asarray(p, float) for p in (p0, p1, p2))
    return [(1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t ** 2 * p2 for t in np.linspace(0, 1, n + 1)]

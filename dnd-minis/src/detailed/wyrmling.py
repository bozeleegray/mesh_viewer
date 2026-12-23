"""Wyrmling kit (not a figure by itself): builds a dragon wyrmling on a 25 mm base from the Young Dragon.

`build_wyrmling(style, seed)` runs `young_dragon.build` in its own 50 mm frame with the colour's head from
`dragon_heads.make_head(style)`, or the original head for "green". The 50 mm base is swapped out, and
the voxel field is made coarser so the scaled-down model keeps a sensible triangle count. Before
meshing, the whole field is grown outward by OFFSET, so membranes, teeth, spines and claws stay printable
once halved. The result is scaled x0.5 onto a 25 mm rocky base. A wyrmling is thus a chubbier, softer
version of the young dragon: same pose, same boulder, rounder features.
"""
from manifold3d import Manifold

from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Field
import detailed.young_dragon as yd
from detailed.dragon_heads import make_head

SCALE = 0.5
OFFSET = 0.32 / SCALE  # 50 mm-frame units: 0.32 mm on every surface after scaling
COARSEN = 1.42


class _GrownField(Field):
    def __init__(self, lo, hi, h):
        super().__init__(lo, hi, h * COARSEN)

    def to_manifold(self):
        self.d -= OFFSET
        return super().to_manifold()


def build_wyrmling(style, seed):
    old_head, old_field, old_base = yd.head_ops, yd.Field, yd.textured_base
    if style != "green":
        yd.head_ops = make_head(style)
    yd.Field = _GrownField
    yd.textured_base = lambda D, st, seed=0: (Manifold(), None)
    try:
        body = yd.build(seed)
    finally:
        yd.head_ops, yd.Field, yd.textured_base = old_head, old_field, old_base
    _, H50, _ = base_dims(50.0)
    _, H25, _ = base_dims(25.0)
    body = body.scale((SCALE, SCALE, SCALE)).translate((0.0, 0.0, H25 - SCALE * H50))
    base, _ = textured_base(25.0, "rocky", seed=seed)
    return base + body


def head_top():
    return yd.HEAD_TOP * SCALE if yd.HEAD_TOP is not None else None

"""Rustic Town Palisade (#166, set #146). A log palisade in three modular pieces: a gate with two log
towers carrying removable plank walkways with log parapets, a lintel between the towers, a double gate (west
leaf closed, east leaf swung open into the village) and ladders up the inner faces; a straight 2x1 wall segment
with a fire-step behind it; and a 1x1 corner segment with a taller corner post and a corner brace. All logs
are sharpened, vertical, slightly overlapping and tied with horizontal rails on the inner side. Detail pass on the
gate: strap hinges, a horned skull on the lintel, two bracket torches and a drop bar with staples. The three
builders are Rust models (`dnd-models/src/models/rustic_palisade_*.rs`, parts in `kits/palisade.rs`); this file keeps
`_log`, which `swamp_palisade.py` uses. Each builder returns {piece_name: Manifold} in assembled position and is
registered in buildings.BUILDINGS."""
from manifold3d import Manifold

from detailkit import config, rustmodel
from village.vkit import D, U, box, cyl


def _hull(*parts):
    return Manifold.batch_hull(list(parts))


def _log(x, y, z0, h, r, rng, point=True, vary=True, tip=0.55, tl=2.4):
    """Vertical log, optionally sharpened; resin gets a bark groove."""
    if vary:
        r = r + rng.uniform(-0.15, 0.15)
        h = h + (rng.uniform(-1.2, 1.2) if point else -rng.uniform(0.0, 1.2))
    sg = config.seg(20)
    body = cyl(x, y, z0, r, h, sg)
    if not config.FDM and r >= 1.5:
        cuts = []
        for a in rng.uniform(250, 290, 1):
            g = _hull(box(r - 0.3, r - 0.29, -0.02, 0.02, z0 + 3.0, z0 + h * 0.6),         # V-section groove
                      box(r + 0.5, r + 0.51, -0.6, 0.6, z0 + 3.0, z0 + h * 0.6)).rotate((0, 0, a))
            cuts.append(g.translate((x, y, 0)))
        body = D(body, cuts)
    parts = [body]
    if point:
        parts.append(cyl(x, y, z0 + h - 0.05, r, tl * r + 0.05, sg, r2=config.r_feature(tip)))
    return U(parts)


def palisade_gate():
    return rustmodel.pieces("rustic_palisade_gate")


palisade_gate.open_view = (("walk_w", "walk_e"),)


def palisade_straight():
    return rustmodel.pieces("rustic_palisade_straight")


def palisade_corner():
    return rustmodel.pieces("rustic_palisade_corner")


PALISADE = {
    "rustic_palisade_gate": ("Palisade Gate", (3, 1), palisade_gate),
    "rustic_palisade_straight": ("Palisade Segment (straight)", (2, 1), palisade_straight),
    "rustic_palisade_corner": ("Palisade Segment (corner)", (1, 1), palisade_corner),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/palisade.py",
#  "items": [
#   {"id": "village:rustic_palisade_corner", "name": "Palisade Segment (corner)", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "palisade_corner",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:rustic_palisade_gate", "name": "Palisade Gate", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "palisade_gate",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:rustic_palisade_straight", "name": "Palisade Segment (straight)", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "palisade_straight",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///

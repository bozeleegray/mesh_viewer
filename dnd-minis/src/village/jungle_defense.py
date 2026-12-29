"""Jungle Temple City (#120), batch 6: Jaguar Gate (#136), Jungle Watch Platform (#137), Spirit-Healer's Hut (#138).

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def watch_platform():
    """Jungle Watch Platform (#137), 1x1. Pieces: tower (plate, four poles with X braces and vine lashings, plank deck,
    railing, ladder, signal drum), roof (square palm thatch resting on the pole tops).
    Detail pass (#2421): the lookout at the front rail searches the jungle for the jaguar, a hand over his eyes. The jaguar
    sits right behind him and looks the same way, a paw over its eyes. A monkey on the drum beats the alarm. Muddy paw prints
    lead from the ladder to the jaguar (resin only)."""
    return rustmodel.pieces("jungle_watch_platform")


watch_platform.open_view = (("roof",),)


def healer_hut():
    """Spirit-Healer's Hut (#138), 2x2. Pieces: base (plate, platform, round pole-and-daub hut, totems, healing mat,
    smoking brazier, hanging herbs, gourds and masks), roof (conical palm thatch with a carved finial)."""
    return rustmodel.pieces("jungle_shaman_hut")


healer_hut.open_view = (("roof",),)
healer_hut.open_el = 72.0                                            # steep views over the tall wall


def jaguar_gate():
    """Jaguar Gate (#136), 3x1. Pieces: gate (plate, gate block whose front is a jaguar face with the corbelled passage
    as its open jaws, two guard ledges, wall sockets at both ends), clip (dog-bone clip for the wall joint)."""
    return rustmodel.pieces("jungle_stone_gate")


jaguar_gate.loose = ("clip",)       # only laid there for the picture, and it overlaps the gate


JUNGLE_DEFENSE = {"jungle_stone_gate": ("Jaguar Gate", (3, 1), jaguar_gate),
                  "jungle_watch_platform": ("Jungle Watch Platform", (1, 1), watch_platform),
                  "jungle_shaman_hut": ("Spirit-Healer's Hut", (2, 2), healer_hut)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jungle_defense.py",
#  "items": [
#   {"id": "village:jungle_shaman_hut", "name": "Spirit-Healer's Hut", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "healer_hut",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_stone_gate", "name": "Jaguar Gate", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "jaguar_gate",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_watch_platform", "name": "Jungle Watch Platform", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "watch_platform",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}}
#  ]}
# ///

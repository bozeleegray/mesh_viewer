"""Infernal Citadel (#229), batch 4: where the citadel makes its weapons, its engines and its bargains.

  hell_hell_forge       Soul Forge (#240, 3x2): a furnace in the shape of a horned head, whose mouth pours lava into a
                        casting channel; giant anvil under a chain hoist; the roof lifts off.
  hell_war_machine      War Machine Yard (#241, 3x3): armored war wagon on two trackways over an inspection pit, gantry,
                        fuel tanks, pipe rack and workbench. The wagon is a piece of its own.
  hell_contract_office  Contract Archive (#242, 2x2): tall desk with scale and seals, scroll cases up to the roof, queue rail
                        and waiting bench, vault door; the roof lifts off and carries a balance.

Shared parts come from `hell_kit.py` and `hell_punishment.py`. Face-local frame: x along the face, y = 0 on the surface with
-y outward, z up. Units mm, Z up, front = -Y."""
from detailkit import rustmodel
AROUND = (("from SE", -35.0), ("from SW", 35.0), ("from NW", 145.0), ("from NE", -145.0))       # interior sheets: every wall


def soul_forge():
    """Soul Forge (#240), 3x2. Pieces: base, roof."""
    return rustmodel.pieces("hell_hell_forge")


soul_forge.open_view = (("roof",),)
soul_forge.open_el = 58.0
soul_forge.open_az = AROUND


def war_yard():
    """War Machine Yard (#241), 3x3. Pieces: yard, wagon."""
    return rustmodel.pieces("hell_war_machine")


war_yard.open_view = (("wagon",), ())
war_yard.open_el = 40.0


def contract_archive():
    """Contract Archive (#242), 2x2. Pieces: base, roof."""
    return rustmodel.pieces("hell_contract_office")


contract_archive.open_view = (("roof",),)
contract_archive.open_el = 57.0
contract_archive.open_az = (("from S", 0.0), ("from E", -90.0), ("from N", 180.0), ("from W", 90.0))


HELL_INDUSTRY = {
    "hell_hell_forge": ("Soul Forge", (3, 2), soul_forge),
    "hell_war_machine": ("War Machine Yard", (3, 3), war_yard),
    "hell_contract_office": ("Contract Archive", (2, 2), contract_archive),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/hell_industry.py",
#  "items": [
#   {"id": "village:hell_contract_office", "name": "Contract Archive", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_contract_office.jpg", "function": "contract_archive",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_hell_forge", "name": "Soul Forge", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_hell_forge.jpg", "function": "soul_forge",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_war_machine", "name": "War Machine Yard", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/hell_war_machine.jpg", "function": "war_yard",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}}
#  ]}
# ///

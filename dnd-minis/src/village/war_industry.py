"""Goblinoid War Camp (#189), batch 4: workshops and drink. Modeled in Rust (dnd-models), on the set kit kits::war.

`war_siege_yard` - Siege Workshop (#200, 3x3): open yard with a part-built catapult (three wheels on, the fourth leaning
                   on the frame, its throwing arm on a hoist of poles), a battering ram on rollers, a beam on sawhorses
                   with a saw in it, timber, rope coils and a pyramid of stone shot. A goblin with wings of hide sits in
                   the spoon, its mate has its fingers in its ears. One piece: `base`.
`war_brew_pit`   - Grog Pit (#201, 2x2): open drinking den round a fermenting vat with a ladder, a plank bar with casks
                   behind it, log benches and a gambling hide with dice and coins. A toad in a goblin's helmet has won them all and
                   turns a die over with its tongue; the goblin has only a cask on two straps left to wear. Pieces: `base`,
                   and `awning`, stitched hides over the bar, on pins on four posts.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def siege_yard():
    """Siege Workshop (3x3): a muddy yard with a part-built catapult, a battering ram on rollers, a beam on sawhorses, timber,
    rope and stone shot. The camp has found its first pilot: a goblin in cap and goggles sits in the spoon of the throwing
    arm with wings of hide strapped to its arms, and begins to have doubts. Its mate stands beside the hoist with its eyes
    shut and its fingers in its ears. Pieces: base (one print; solid scenery)."""
    return rustmodel.pieces("war_siege_yard")


def brew_pit():
    return rustmodel.pieces("war_brew_pit")


brew_pit.open_view = (("awning",),)


WAR_INDUSTRY = {
    "war_siege_yard": ("Siege Workshop", (3, 3), siege_yard),
    "war_brew_pit": ("Grog Pit", (2, 2), brew_pit),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/war_industry.py",
#  "items": [
#   {"id": "village:war_brew_pit", "name": "Grog Pit", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "brew_pit",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}},
#   {"id": "village:war_siege_yard", "name": "Siege Workshop", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "siege_yard",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}}
#  ]}
# ///

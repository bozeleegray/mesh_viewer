"""Artificer: an inventor standing easy, a heavy adjustable wrench hanging in the right hand, the left hand
held out palm up beneath a hovering clockwork drone tethered to it by three arcing arcane threads, the head
turned to watch it (original design for #1320, built on the shared skeleton).

Outfit: a tunic with a short skirt under a leather work apron (a bib over the chest on a neck strap, waist
ties, a stitched border, two front pockets holding a screwdriver, a pencil and a pair of tongs); sleeves
rolled to the elbow over bare forearms; a heavy work glove on the right hand; on the left forearm a
mechanical gauntlet (a riveted bracer with two toothed gears, a coiled feed pipe and a pressure dial). A
belt with a buckle and two pouches; a bandolier of five corked vials across the chest. On the back a
riveted pack carrying a small boiler tank with domed ends, a valve wheel and a pipe curving forward over the
left shoulder. Trousers and soft boots. Headgear: brass goggles pushed up on the brow (a strap round the
head, two lens cups with rims and glass). Drone: a sphere with an equatorial toothed ring, a lens eye, two
rotor blades on posts and three dangling claw legs. Base: a dropped cog and two bolts on the cobbles.
"""
from heroes.core import ClassKit


class Artificer(ClassKit):
    KEY = "artificer"
    NAME = "Artificer"
    RUST = True  # dnd-models/src/heroes/classes/artificer.rs
    TAGS = {"role": "artificer", "weapons": ["wrench"], "gear": ["clockwork drone", "vials", "boiler pack", "tools", "pouches"],
            "armor": "leather", "features": ["goggles", "work apron", "mechanical gauntlet", "glove", "boots", "magic effect"],
            "pose": "standing"}


KIT = Artificer()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/artificer.py", "class": {"key": "artificer", "name": "Artificer"}}
# ///

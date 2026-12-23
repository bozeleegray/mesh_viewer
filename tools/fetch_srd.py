#!/usr/bin/env python3
"""Write dnd/srd_monsters.json: the stat-block numbers the catalog index uses, from the System Reference Document.

    python3 tools/fetch_srd.py

Source: 5e-bits/5e-database (MIT), src/2014/en/5e-SRD-Monsters.json (SRD 5.1) and
src/2024/en/5e-SRD-Monsters.json (SRD 5.2). Both SRDs are by Wizards of the Coast LLC under CC-BY-4.0.
These are the same files dnd-minis/src/detailkit/engrave.py takes its hit points from.
Only what the index needs is kept: hit points, armor class, challenge rating and damage types.
Standard library only.
"""
import json
import os
import re
import urllib.request

URL = "https://raw.githubusercontent.com/5e-bits/5e-database/main/src/{year}/en/5e-SRD-Monsters.json"
EDITIONS = (("2014", "5.1"), ("2024", "5.2"))
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "dnd", "srd_monsters.json")
DAMAGE_TYPES = ("acid", "bludgeoning", "cold", "fire", "force", "lightning", "necrotic", "piercing", "poison",
                "psychic", "radiant", "slashing", "thunder")


def dealt(node, found):
    """Every damage_type index below `node` (actions, their options, special abilities)."""
    if isinstance(node, dict):
        dt = node.get("damage_type")
        if isinstance(dt, dict) and dt.get("index") in DAMAGE_TYPES:
            found.add(dt["index"])
        for v in node.values():
            dealt(v, found)
    elif isinstance(node, list):
        for v in node:
            dealt(v, found)
    return found


def damage_words(entries):
    """Damage types named in resistance / immunity / vulnerability entries.

    5.1 lists text ("bludgeoning, piercing, and slashing from nonmagical attacks"), 5.2 lists objects or text."""
    found = set()
    for e in entries or []:
        text = e if isinstance(e, str) else json.dumps(e)
        found.update(t for t in DAMAGE_TYPES if re.search(rf"\b{t}\b", text, re.I))
    return sorted(found)


def armor_class(m):
    ac = m.get("armor_class")
    if isinstance(ac, list) and ac:
        ac = ac[0].get("value")
    return ac if isinstance(ac, int) else None


def main():
    out = []
    for year, edition in EDITIONS:
        with urllib.request.urlopen(URL.format(year=year), timeout=60) as r:
            monsters = json.load(r)
        for m in monsters:
            out.append({
                "name": m["name"],
                "edition": edition,
                "hp": m.get("hit_points"),
                "ac": armor_class(m),
                "cr": m.get("challenge_rating"),
                "deals": sorted(dealt([m.get("actions"), m.get("special_abilities"), m.get("legendary_actions"),
                                      m.get("reactions")], set())),
                "resistance": damage_words(m.get("damage_resistances")),
                "immunity": damage_words(m.get("damage_immunities")),
                "vulnerability": damage_words(m.get("damage_vulnerabilities")),
            })
        print(f"SRD {edition}: {len(monsters)} stat blocks")
    with open(OUT, "w", encoding="utf-8") as f:
        json.dump({"source": "5e-bits/5e-database src/{2014,2024}/en/5e-SRD-Monsters.json (MIT); "
                             "System Reference Document 5.1 and 5.2 by Wizards of the Coast LLC, CC-BY-4.0",
                   "monsters": out}, f, indent=0, sort_keys=True)
        f.write("\n")
    print(f"wrote {os.path.normpath(OUT)}")


if __name__ == "__main__":
    main()

"""python export.py  ->  checks every set and writes the pack the engine uses: ../../assets/pack/pack.png + pack.json"""
import os, json, sys
import check, kit
import numpy as np
from PIL import Image
out = os.path.join(check.here, "..", "..", "assets", "pack")
# How monsters fight when they are put on a map: how they move, health, damage, speed, sight.
# Monsters that are not in the list get numbers that fit their size.
FLY, CHASE, SHOOT, STILL = "Fly (bat)", "Wander and chase", "Shoot rocks", "Stand still"
FIGHT = {
    "Meadow Slime": (CHASE, 2, 1, 1.8, 4), "Ember Slime": (CHASE, 3, 1, 2.6, 5), "Slime King": (CHASE, 8, 2, 1.6, 6), "Cave Bat": (FLY, 1, 1, 3, 5),
    "Shore Crab": (CHASE, 2, 1, 2.2, 3.5), "Snoutbloom": (SHOOT, 2, 1, 1, 6), "Skeleton Warrior": (CHASE, 4, 2, 2, 5), "Ghost Wisp": (FLY, 2, 1, 2.2, 6),
    "Stag Beetle": (CHASE, 3, 1, 1.4, 4), "Dune Scorpion": (CHASE, 3, 2, 2.4, 4), "Web Spider": (CHASE, 2, 1, 3, 5), "Hooded Viper": (SHOOT, 2, 1, 1.2, 5),
    "Goblin Clubber": (CHASE, 2, 1, 2.8, 6), "Orc Axeman": (CHASE, 6, 2, 1.8, 5), "Grey Wolf": (CHASE, 3, 2, 3.4, 7), "Tusk Boar": (CHASE, 4, 2, 3.2, 5),
    "Mushroom Brute": (CHASE, 5, 2, 1.4, 4), "Candle Creep": (CHASE, 2, 1, 1.6, 4), "Lizard Guard": (CHASE, 5, 2, 2.4, 6), "Storm Harpy": (FLY, 3, 2, 3.4, 7),
    "Tomb Mummy": (CHASE, 6, 2, 1.2, 5), "Hollow Armor": (CHASE, 7, 2, 1.6, 5), "Mimic Chest": ("Chase", 5, 2, 3, 2.5), "Winged Gazer": (FLY, 3, 1, 2.4, 7),
    "Rubble Golem": (CHASE, 8, 3, 1.2, 5), "Icicle Crawler": (CHASE, 4, 2, 2, 5), "Blaze Spirit": (FLY, 3, 2, 2.6, 6), "Prickle Brute": (SHOOT, 4, 2, 1, 6),
    "Drift Jelly": (FLY, 2, 1, 1.6, 5), "Ember Imp": (FLY, 2, 1, 3.6, 6), "Moor Zombie": (CHASE, 4, 1, 1.2, 6), "Mask Shaman": (SHOOT, 4, 2, 1.4, 7), "Burrow Worm": (CHASE, 4, 2, 2.2, 4),
    "Bog Toad": ("Charge (boss)", 10, 2, 4.5, 8), "Fog Wraith": (SHOOT, 12, 2, 2.6, 9), "Stone Colossus": ("Charge (boss)", 24, 3, 2.5, 8), "Cinder Dragon": (SHOOT, 24, 3, 2, 10),
    "Spider Queen": ("Charge (boss)", 16, 2, 4, 9), "Skeleton King": (CHASE, 18, 3, 2.4, 10), "Bull Warrior": ("Charge (boss)", 18, 3, 5, 9), "Kraken": (SHOOT, 20, 2, 0.5, 10),
    "Dark Sorcerer": (SHOOT, 16, 3, 2.2, 10), "Ancient Tree": (SHOOT, 20, 2, 0.5, 9), "Frost Giant": ("Charge (boss)", 22, 3, 3, 8), "Demon Knight": (CHASE, 26, 4, 2.6, 10),
    "Grumpy Snowman": (SHOOT, 3, 1, 1.2, 6), "Frost Bat": (FLY, 1, 1, 3, 5), "Ice Slime": (CHASE, 2, 1, 1.8, 4), "Naughty Gingerbread": (CHASE, 2, 1, 2.8, 5),
    "Icicle Imp": (CHASE, 3, 1, 3, 6), "Snow Wolf": (CHASE, 4, 2, 3.2, 7), "Windup Nutcracker": (CHASE, 5, 2, 2, 6), "Living Present": ("Chase", 4, 2, 2.8, 2.5),
    "Frozen Ghost": (FLY, 3, 1, 2.2, 6), "Snow Yeti": ("Charge (boss)", 9, 2, 3.4, 6), "Nutcracker General": ("Charge (boss)", 22, 2, 4.5, 10), "Candy Witch": (SHOOT, 14, 2, 2, 10),
}
# What a monster throws (the name of an item). The others throw rocks.
SHOTS = {"Grumpy Snowman": "Snowball", "Candy Witch": "Candy Cane"}
# What a hit of theirs also does, and how many seconds.
EFFECTS = {
    "Hooded Viper": "poison 4", "Dune Scorpion": "poison 4", "Web Spider": "slow 2", "Spider Queen": "poison 4", "Drift Jelly": "slow 2",
    "Moor Zombie": "poison 3", "Ember Slime": "burn 1", "Ember Imp": "burn 1", "Blaze Spirit": "burn 2", "Candle Creep": "burn 1",
    "Cinder Dragon": "burn 2", "Icicle Crawler": "slow 2", "Frozen Ghost": "slow 2", "Ghost Wisp": "slow 2", "Ice Slime": "slow 1.5",
    "Grumpy Snowman": "slow 1.5", "Frost Giant": "slow 3", "Mask Shaman": "poison 3",
}
# What shines at night in pieces that do not say it themselves: (x, y, radius) in dots.
LIGHT = {
    "Cottage": [(66, 64, 24), (33, 43, 14)], "Town House": [(31, 73, 20), (48, 73, 20), (31, 103, 22)], "Smithy": [(52, 66, 34)], "General Shop": [(42, 78, 34)],
    "Two-Floor Inn": [(44, 43, 18), (94, 43, 18), (55, 70, 20), (112, 70, 20), (33, 105, 26), (102, 105, 26), (59, 106, 16), (85, 106, 16)],
    "Chapel": [(72, 86, 26), (52, 113, 18), (93, 113, 18)], "Round Watchtower": [(39, 47, 26)], "Leaning Wizard Tower": [(47, 72, 24)],
    "Street Lamp": [(16, 15, 44)], "Lantern": [(8, 9, 30)], "Campfire": [(7, 8, 46)], "Standing Torch": [(6, 10, 38)], "Torch Wall": [(16, 16, 40)], "Crypt Torch Wall": [(8, 6, 36)],
    "Tower Lamp Wall": [(8, 7, 34)], "Fireplace": [(24, 33, 46)], "Forge": [(24, 28, 42)], "Candle Stand": [(8, 6, 26)], "Brazier": [(16, 8, 44)], "Glowing Mushrooms": [(16, 16, 26)],
}
def fight(q):
    boss = q["group"] == "Bosses"; big = q["frames"][0].w // 16
    ai, hp, damage, speed, sight = FIGHT.get(q["name"], ("Charge (boss)", 16, 2, 2.5, 8) if boss else (CHASE, 5, 2, 2, 5) if big > 1 else (CHASE, 2, 1, 2, 5))
    return dict(ai=ai, hp=hp, damage=damage, speed=speed, sight=sight, boss=boss, **(dict(shot=SHOTS[q["name"]]) if q["name"] in SHOTS else {}), **(dict(effect=EFFECTS[q["name"]]) if q["name"] in EFFECTS else {}))
def main():
    check.main()
    pieces = [q for q in kit.PIECES if not q.get("recolor")]
    frames = [(q, f) for q in pieces for f in q["frames"]]
    W = 128                                            # squares per row of the big picture (2048 dots: what every graphics card can show)
    used = [[False] * W]; at = {}
    for q, f in sorted(frames, key=lambda t: (-t[1].h, -t[1].w)):      # tall ones first, then fill the gaps
        w, h = f.w // 16, f.h // 16; y = 0
        while True:
            while len(used) < y + h: used.append([False] * W)
            x = next((x for x in range(W - w + 1) if not any(used[y + j][x + i] for j in range(h) for i in range(w))), None)
            if x is not None: break
            y += 1
        for j in range(h):
            for i in range(w): used[y + j][x + i] = True
        at[id(f)] = (x, y)
    big = np.zeros((len(used) * 16, W * 16, 4), np.uint8)
    for q, f in frames:
        x, y = at[id(f)]; big[y * 16:y * 16 + f.h, x * 16:x * 16 + f.w] = f.a
    os.makedirs(out, exist_ok=True)
    Image.fromarray(big, "RGBA").save(os.path.join(out, "pack.png"), optimize=True)
    data = [dict(name=q["name"], kind=q["kind"], group=q["group"], w=q["frames"][0].w // 16, h=q["frames"][0].h // 16, fps=q["fps"], blend=q["blend"],
                 solid=q["solid"], door=list(q["door"]) if q["door"] else None, at=[list(at[id(f)]) for f in q["frames"]],
                 **(dict(fight=fight(q)) if q["kind"] == "monster" else {}), **(dict(light=q["light"] or LIGHT[q["name"]]) if q["light"] or q["name"] in LIGHT else {})) for q in pieces]
    with open(os.path.join(out, "pack.json"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("[\n" + ",\n".join(json.dumps(d, separators=(",", ":")) for d in data) + "\n]\n")
    print("pack.png", big.shape[1], "x", big.shape[0], os.path.getsize(os.path.join(out, "pack.png")) // 1024, "KB")
if __name__ == "__main__": main()

"""Gear the player wears: helmets, armor, shields and held weapons, drawn over the 16x16 hero.

Every piece has a front, back and left view (right is the left one mirrored). A view is (x, y, rows):
its top left pixel counted from the hero's square, so it can stick out on all sides (horns, capes).
Frames are 32x32 with the hero's square at (8, 16); order: down, down, up, up, left, left, right, right.
Letters: 0-5 first ramp, a-f second ramp, u-z third ramp, o outline, k black slit, s s2 = 'm','n' skin.
"""
from kit import *

def worn(name, slot, ramps, down, up, left, walk=None):
    leg = {"o": "ink", "k": "dark0", "m": "skin4", "n": "skin3", "i": "iron5"}
    for r, letters in zip(ramps, ("012345", "abcdef", "uvwxyz")):
        for k, ch in enumerate(letters): leg[ch] = f"{r}{k}"
    def view(v, dy=0, flip=False):
        p = Pic(32, 32)
        if v:
            for x, y, rows in (v if isinstance(v, list) else [v]): p.grid(8 + x, 16 + y + dy, rows, leg)
        if flip: p.a = p.a[:, ::-1].copy()
        return p
    bob = 1 if slot in ("weapon", "shield") else 0      # what is held swings a little with each step
    fr = [view(down), view(down, bob), view(up), view(up, bob), view(left), view(left, bob), view(left, 0, True), view(left, bob, True)]
    add(name + " (worn)", fr, "worn", "Worn " + slot)

# ---------------------------------------------------------------------------
# Helmets
# ---------------------------------------------------------------------------
worn("Leather Cap", "head", ["wood", "gold", "dark"],
 (1, 0, ["....oooooo....", "..oo445433oo..", ".o4554433322o.", ".o5544433322o.", "o444443333221o", "owxwdwwxwwdvuo", "o32o......o21o", "o32o......o21o", "o2o........o1o", ".d..........c."]),
 (1, 0, ["....oooooo....", "..oo445433oo..", ".o4554433322o.", ".o5544433322o.", "o444433332221o", "owxwdwwxwwdvuo", "o433333222221o", "o433332222211o", ".o2222222111o.", "..oooooooooo.."]),
 (1, 0, ["....oooooo....", "..oo445433oo..", ".o4554433322o.", ".o5544433322o.", "o444443333221o", "owxwdwwxwwdvuo", ".....o3332221o", ".....o332221o.", ".....o32111o..", "......od.oo..."]))

worn("Iron Helmet", "head", ["iron", "gold", "red"],
 (1, -5, ["......ww......", ".....wyxw.....", "....wyyxv.....", "....wxyxvw....", "....uxxvvu....", "....oodcoo....", "..oo55d433oo..", ".o5544d43322o.", ".o5544d33322o.", "o55444d333221o", "offeeeddddccbo", "o4kkkkdckkkk1o", "o4kikkdckkik1o", "o44433d332211o", ".o4k3kdck2k1o.", "..oo33d322oo..", "....oooooo...."]),
 (1, -5, ["......ww......", ".....wyxw.....", "....wyyxxv....", "....wyxxvv....", "....uxyxvu....", "....oxyxvo....", "..oo5xyxv3oo..", ".o554xyxv322o.", ".o554wxxv322o.", "o5544wxxv3221o", "offeewxwvdccbo", "o44443xwv3221o", "o44333wv33221o", "o443333322211o", ".o4333332221o.", "..oo333322oo..", "....oooooo...."]),
 (1, -5, [".......www....", ".....wwyxxww..", "....wyyyxxxvw.", "....wyxxxvvvv.", "....uoxxvvouu.", "....oooooo.vu.", "..oo554433oo..", ".o5544433322o.", "o55444333322o.", "o554443333221o", "ofeeeddddcccbo", "okkkkk3333221o", "okikkk3d32221o", "o44433d3d2211o", ".o4k3k3d3221o.", "..oo433322oo..", "....ooooo....."]))

worn("Horned Helmet", "head", ["iron", "bone", "dark"],
 (-1, -4, [".od............do.", "oeo............odo", "ofeo..........odco", "ofeo..oooooo..odco", "oeedoo554433ooddco", ".oedo55444332oddo.", "..odo54443332ocoo.", "...o5544433322oo..", "...o44vvvvvv22o...", "..o4vwxwwwwwvu1o..", "..o43o..55..o21o..", "..o43o..44..o21o..", "..o3o...33...o1o..", "...o..........o..."]),
 (-1, -4, [".od............do.", "oeo............odo", "ofeo..........odco", "ofeo..oooooo..odco", "oeedoo554433ooddco", ".oedo55444332oddo.", "..odo54443332ocoo.", "...o5544433322oo..", "...o44vvvvvv22o...", "..o4vwxwwwwwvu1o..", "..o44333333221 1o.".replace(" ", ""), "..o43333332211o...".replace("...", ".."), "...o333322211o....", "....oooooooo......"]),
 (-1, -4, ["....oo............", "...oeo............", "..ofeo............", "..ofeo.ooooo......", "..oeeooo54433oo...", "...oeeedo443322o..", "....oeedo4433322o.".replace("22o.", "2o.."), "...o5oo54433322o..", "..o54vvvvvvvv221o.", "..ovwxwwwwwwwvu1o.", "..o5o..o4333221o..", "...4o..o433221o...", ".......o33211o....", "........ooooo....."]))

worn("Crown", "head", ["gold", "red", "blue"],
 (1, -2, ["..o...oo...o..", ".o5o.o55o.o4o.", ".o54oo5do4o3o.", ".o554454443 2o".replace(" ", ""), ".o5d5wx44d3 2o".replace(" ", ""), ".o54444433322o", "..oooooooooo.."]),
 (1, -2, ["..o...oo...o..", ".o5o.o54o.o4o.", ".o54oo54oo43o.", ".o5544544433 o".replace(" ", "2"), ".o5444444333 o".replace(" ", "2"), ".o54444433322o", "..oooooooooo.."]),
 (1, -2, ["..o...oo...o..", ".o5o.o54o.o4o.", ".o54oo5wo4o3o.", ".o5544544433 o".replace(" ", "2"), ".o5d544d4433 o".replace(" ", "2"), ".o54444433322o", "..oooooooooo.."]))

worn("Wizard Hat", "head", ["purple", "gold", "teal"],
 (-1, -11, ["..........oo......", ".........o43oo....", "........o54322o...", ".......o5432oo....", ".......o5443o.....", "......o54433o.....", "......o5e4332o....", ".....o54fe332o....", ".....o5ee43322o...", "....o5544433221o..", "....oedeeddddcbo..", "..oooeddddddccbooo", ".o554444433333221o", "o55444433333322211", ".oo4333333322221oo".replace("1oo", "oo."), "...oooo....oooo...."[:18]]),
 (-1, -11, ["......oo..........", "....oo43o.........", "...o54432o........", "....oo5432o.......", ".....o5443o.......", ".....o54433o......", "....o5443332o.....", "....o54443d2o.....", "...o544433dc2o....", "..o55444333221o...".replace("..o5", "...o5")[:18], "....oedeeddddcbo..", "..oooeddddddccbooo", ".o554444433333221o", "o55444433333322211", ".o433333333222221o", "..oooooooooooooo.."]),
 (-1, -11, ["............ooo...", ".........ooo432o..", "........o544322o..", ".......o5443oo....", ".......o5443o.....", "......o54433o.....", "......o54e33o.....", ".....o544fe32o....", ".....o54ee332o....", "....o5544433221o..", "....oedeeddddcbo..", "..oooeddddddccbooo", ".o554444433333221o", "o55444433333322211", ".oooo..o33322221o."[:18], "........oooooooo.."]))

worn("Fox Hood", "head", ["autumn", "bone", "dark"],
 (0, -4, [".oo..........oo.", "o54oo......oo32o", "o5ed4ooooooo4d2o", "o5ed445544433d2o", ".o554444443332o.", "..o55444333322o.", ".o5544433333221o"[:16], ".o544o111111o21o", ".o54o1......1o1o", ".o54o........o1o", ".o44o........o1o", ".o443o......o21o", "..ofeeoooodcco..", "...offeeeddco...", ".....oooooo....."]),
 (0, -4, [".oo..........oo.", "o54oo......oo32o", "o544oooooooo332o", "o5444455444333 o".replace(" ", "2"), ".o554444443332o.", "..o55444333322o.", ".o5544433333221o"[:16], ".o5444433333221o", ".o5444333333221o", ".o4443333332211o", ".o4443333322211o", ".o4433333222211o", "..o44333222211o.", "...oo43322211o..", ".....oo322oo....", ".......oo......."]),
 (0, -4, ["....oo....oo....", "...o54o..o43o...", "...o5edooo4do...", "...o5ed55443oo..", "...o5544433322o.", "..o554443333221o", ".oo544433333221o", ".o1o44333333221o", "...o54433332221o", "...o5443333222o.", "...o444333222oo.", "...o44333322o...", "....o4333221o...", ".....oo3322oo...", ".......ooo......"]))

# ---------------------------------------------------------------------------
# Armor
# ---------------------------------------------------------------------------
worn("Leather Tunic", "body", ["wood", "straw", "iron"],
 (2, 9, ["..o........o", ".o44333333 2o".replace(" ", "")[:12], "o4e43e32e32o"[:12], "o3o4bbbb2o1o", ".o.o4zx32o..", "...o43221o..", "...o3oo21o.."]),
 (2, 9, ["............", ".o44333332o.", "o4443333222o", "o3o4bbbb2o1o", ".o.o43332o..", "...o43221o..", "...o32221o.."]),
 (3, 9, ["............", ".o44332o....", ".o4e432o....", ".obbbbbo....", ".o43322o....", ".o43221o....", "............"]))

worn("Chest Plate", "body", ["iron", "gold", "blue"],
 (1, 9, [".ooo......ooo.", "o554oooooo432o", "o44e5544333d1o"[:14], ".oo5545433 2oo".replace(" ", ""), "..o.e4d3dc.o..", "...o5o33o2o...", "...o4o..o2o...", "............. "[:14]]),
 (1, 9, [".ooo......ooo.", "o554oooooo432o", "o44e5444332d1o", ".oo4554332 2oo".replace(" ", "")[:14], "..o.eeddcc.o..", "...o44o322o...", "...o4o..o2o..."]),
 (2, 9, ["...ooooo....", "..o55443o...", "..o54432o...", "..o4ooo2o...", "..oeeddco...", "...o4432o...", "...o4o32o..."]))

worn("Wizard Robe", "body", ["purple", "gold", "teal"],
 (1, 9, ["..o........o..", ".o54433333 2o.".replace(" ", "")[:14], "o5544edc3322o."[:14], "o4ood3edc2oo1o"[:14], "oeeo4edc32occo", "..o54edc3321o.", "..oeeeedddcco."]),
 (1, 9, ["..............", ".o544333332o..", "o54443333322o.", "o4o4444332o21o"[:14], "oeeo443332occo", "..o544333221o.", "..oeeeedddcco."]),
 (2, 9, ["............", "..o544332o..", "..o4o54332o.", "..o4oo4332o.", "..oeeo4332o.", "..o54433321o", "..oeeeeddcco"]))

worn("Fox Cloak", "body", ["autumn", "bone", "gold"],
 (1, 9, [".o..........o.", "o54o4yx3o 33o.".replace(" ", "2"), "o544o43o3322o.", "o4443oo33221o.", "o4o4cccc3o21o.", "o4.ocddbo.o1o.", "oo.o3oo2o..oo."]),
 (1, 9, ["......yx......", ".o5443333322o.", "o554443333221o", "o544443333221o", "o544433332221o", "o4433oo3323211", "o4o3offo2o22o1", ".o.oofeo.oo.o."]),
 (2, 9, [".....oo.....", "..oc54433o..", "..oc544332o.", "..o45443321o", "..ocd443321o", "..oo5433221o", "...o4o32o21o", "....o.oo.oo."]))

worn("Royal Armor", "body", ["gold", "red", "iron"],
 (0, 9, ["...oo......oo...", "..o55ooooo443o..".replace("ooooo4", "oooooo")[:16], ".o554zyyxx4432o.", ".occozy5yxwoccbo"[:16], ".oddo44d433ocbo.", ".odoo5dd32ooobo."[:16], ".ocbo5dd3oo2cbo."[:16], "..oo.oooo..oooo."[:16]]),
 (0, 9, ["...oo......oo...", "..o55444433 43o.".replace(" ", "")[:16], ".oeeddddddddccbo"[:16], ".oeedddddddccbbo"[:16], ".oedddddcccccbbo"[:16], "oeeddd5dcccccbbo"[:16], "offeeeeddddddcco"[:16]]),
 (1, 9, ["...oooo.....", "..o55443oo..", "..o5yx3odco.", "..o4oo3oddbo", "..o44d3oddbo", "...o5d3odcbo", "...o5o3oddbo", "....o.ooooo."]))

worn("Dragon Scale", "body", ["red", "bone", "dark"],
 (0, 8, [".e............d.", ".oeo........odo.", ".o54oooooooo32o.", "o5544v4v3v3v221o", ".o43o4v4v3v2o2o.", "..oooeeedddcoo..", "...oo4v43v2oo...", "....o5oooo2o....", "....ooo..ooo...."]),
 (0, 8, [".e............d.", ".oeo........odo.", ".o54444e3333 2o.".replace(" ", "")[:16], "o5544v4v3v3v221o", ".o43o4ve3v2o21o.", "..oooeeedddcoo..", "...oo4v43v2oo...", "....o54e321o....", ".....oo43oo....."]),
 (2, 8, ["...e........", "...oeooo....", "...o54432oe.", "..o5ov4v32o.", "...o4ov3v2od", "...oeeddco..", "...o4v4v2oc.", "...o4oo32o..", "....o..oo..."]))

# ---------------------------------------------------------------------------
# Shields: front view on the arm, edge from the side, back with the strap
# ---------------------------------------------------------------------------
worn("Wooden Shield", "shield", ["wood", "iron", "gold"],
 (9, 9, ["..oooo..", ".o5443o.", "o54ed32o", "o4edcb2o", "o43cb21o", ".o3221o.", "..oooo.."]),
 (-1, 9, ["..ooo", ".o122", "o1bb2", "o2112", "o1221", ".o211", "..ooo"]),
 (0, 9, [".oooo.", "o5443o", "oeedco", "o4332o", "odccbo", "o3221o", ".oooo."]))

worn("Knight Shield", "shield", ["blue", "gold", "iron"],
 (8, 8, ["ofeeeeddo", "oe5zz43co", "oe5zz43co", "oezzzzyco", "oe4zy32co", "od4zy32bo", ".od4y2bo.", "..odcbo..", "...ooo..."]),
 (-1, 8, ["obbbb", "ob112", "ob112", "ovvvv", "ob112", "ob122", ".ob12", "..oob", "....o"]),
 (-1, 8, ["offeedo", "oe5z3co", "oezzyco", "oe5z3co", "oe4y2co", "od4y2bo", ".odybo.", "..obo..", "...o..."]))

worn("Round Iron Shield", "shield", ["iron", "gold", "red"],
 (8, 8, ["..ooooo..", ".o55443o.", "o5wxxv32o", "o5xfed32o"[:9], "o4xedcv2o", "o4vdcbv1o", "o33vvv21o", ".o32211o.", "..ooooo.."]),
 (-1, 8, ["..oo", ".o12", "o122", "ovbb", "ob22", "o212", "o121", ".o21", "..oo"]),
 (-1, 8, [".oooo.", "o5443o", "o5xv3o", "oxfdvo", "oxdbvo", "o4vv2o", "o3221o", "o3211o", ".oooo."]))

# ---------------------------------------------------------------------------
# Weapons in the hand (the swing uses the item's own picture)
# ---------------------------------------------------------------------------
def held(name, ramps, rows, hand, up=None):
    """`rows`: the weapon upright, leaning a little outwards to the left. `hand`: the pixel in `rows` the hand holds."""
    hx, hy = hand
    back = [r[::-1] for r in rows]
    worn(name, "weapon", ramps, (3 - hx, 12 - hy, rows), (12 - (len(rows[0]) - 1 - hx), 12 - hy, back), (6 - hx, 12 - hy, rows))

held("Short Sword", ["iron", "gold", "wood"], ["oo.....", "o5o....", "o54o...", ".o54o..", ".o543o.", "..o53o.", "..o543o", "...o53o", "..oeedo", "...oxoc", "....owo", "....odo"], (5, 10))
held("Notched Broadsword", ["iron", "gold", "wood"], [".ooo....", "o555o...", "o5543o..", "o55432o.", ".o5432o.", ".o554o..", ".o55432o", "..o5432o", "..o5543o", ".oeeddco", "..ooxooo", "....owo.", "....odo."], (5, 11))
held("Hand Axe", ["iron", "wood", "gold"], ["..oooo.", ".o54eo.", "o5544eo", "o5543do", "o543odo", ".ooo.do", "....odo", "....oco", "....oco", ".....oo"], (5, 7))
held("Spear", ["iron", "wood", "red"], [".o....", "o5o...", "o54o..", "o543o.", ".o43o.", ".yxxo.", "..ee..", "..od..", "..oeo.", "..odo.", "...do.", "...do.", "...eo.", "...do.", "...odo", "....co", "....co", "....oo"], (4, 12))
held("Crystal Staff", ["crystal", "gold", "wood"], ["..oo...", ".o54o..", "o5543o.", "o5432o.", "oe32do.", ".oedo..", "..oxo..", "..oyo..", "..oxo..", "...oxo.", "...oyo.", "...oxo.", "...owo.", "....owo", "....oo."], (4, 11))
held("War Hammer", ["iron", "gold", "wood"], [".ooooo..", "o55443o.", "o54ed32o", "o44dc32o", ".o3332o.", "..oyoo..", "...oxo..", "...oyo..", "...oxo..", "....oxo.", "....owo.", "....odo."], (5, 9))

held("Curved Saber", ["iron", "red", "gold"], ["..ooo..", ".o554o.", "o5543o.", "o543o..", "o543o..", "o5432o.", ".o543o.", ".o5432o", "..o543o", ".oyyxwo", "..oobbo", "....oco", "....oo."], (5, 10))
held("Rapier", ["iron", "gold", "red"], ["o.....", "5o....", "o5o...", ".5o...", ".o5o..", "..5o..", "..o5o.", "...5o.", "...o5o", ".oeedo", "od.ocb", ".ocwbo", "...owo"], (4, 11))
held("Dagger", ["iron", "dark", "gold"], [".oo...", "o54o..", "o554o.", ".o543o", "..o53o", ".oyxwo", "...oco", "...obo"], (4, 6))
held("Bone Knife", ["bone", "brick", "dark"], ["..oo..", ".o54o.", "o5543o", "o554oo", "o5o43o", ".o443o", "..ocbo", "..ocbo", "..o44o", "...oo."], (3, 7))
held("Double Axe", ["iron", "wood", "gold"], [".oo.eo.oo.", "o54oeo43o.", "o554xo432o", "o544xo332o", "o543wo322o", ".oo.do.oo.", "....do....", "....odo...", "....oco...", ".....co...", ".....oo..."], (5, 8))
held("Spiked Club", ["iron", "wood", "dark"], ["..o5o...", "5oeedo..", "oeeddco5", ".oeddcbo", "5oedccbo", ".oddcbo5", "..odcbo.", "..5dcbo.", "...odbo.", "...odbo.", "....oco.", "....obo."], (5, 10))
held("Trident", ["iron", "teal", "gold"], ["5o.5o.4o", "4o.5o.3o", "4o.4o.3o", "o44433o.", ".oyxxwo.", "...eo...", "...eo...", "...ddo..", "...odo..", "....do..", "....do..", "....dco.", "....oco.", "....oco.", ".....bo.", ".....oo."], (5, 10))
held("Halberd", ["iron", "wood", "red"], ["...o...", "..o5o..", "..o54o.", ".oo54oo", "o55eo4o", "o554eo.", "o543do.", ".o3odo.", "..ozyo.", "...odo.", "....do.", "....dco", "....oco", "....oco", ".....bo", ".....oo"], (5, 11))
held("Gnarled Staff", ["wood", "leaf", "dark"], ["..ooo..", ".o443o.", "o4oo3o.", "o4o.oo.", "o34ode.", ".o43cd.", "..o43o.", "...o3o.", "..o43o.", "..o4o..", "...43o.", "...o3o.", "...o32o", "....o2o", "....oo."], (4, 11))
held("Star Wand", ["gold", "purple", "bone"], ["..o5o...", ".oo5oo..", "o55554o.", ".o554o..", ".o543o..", "o54o43o.", ".oo.oeo.", "....odo.", "....oeo.", ".....do.", ".....cdo", ".....ooo"], (5, 8))

worn("Tower Shield", "shield", ["green", "iron", "gold"],
 (8, 6, [".ooooooo.", "offeeeddo", "oe54443co", "oe5zz43co", "oezz4z3co", "oezz43zco", "oe5zzz2co", "od44322bo", "od43322bo", "oddcccbbo", ".ooooooo."]),
 (-1, 6, [".oooo", "occbb", "ob111", "ob122", "ovvvv", "ob122", "ob112", "ob111", "ob111", "obbbb", ".oooo"]),
 (-1, 6, [".ooooo.", "offeedo", "oe543co", "oe5z3co", "oez4zco", "oezz2co", "oe4z2co", "od432bo", "od432bo", "odccbbo", ".ooooo."]))
worn("Shell Shield", "shield", ["sand", "autumn", "dark"],
 (8, 8, ["..ooooo..", ".o5o4o3o.", "o55o4o32o", "o545o3o2o", "oe5454321", ".oe5443do", "..oe43do.", "...oeco..", "...oooo.."]),
 (-1, 8, ["..oo", ".o21", "o221", "o212", "o111", ".oc1", "..oc", "...o", "...o"]),
 (-1, 8, [".ooooo.", "o5o4o2o", "o5o4o2o", "o545o2o", "oe5432o", ".oe42do", "..oedo.", "..ooo..", "......."]))
worn("Sun Shield", "shield", ["gold", "lava", "wood"],
 (8, 8, ["..o.5.o..", ".o54443o.", "o5oeeo32o", ".4effdc3.", "54eeddc35", ".4eddcb2.", "o4odcco2o", ".o33322o.", "..o.3.o.."]),
 (-1, 8, ["..oo", ".o21", "o221", ".112", "o112", ".121", "o211", ".o11", "..oo"]),
 (-1, 8, ["..o5o..", ".o543o.", "o5oeo3o", ".4efdc.", "54edc35", ".4ddcb.", "o4oco2o", ".o332o.", "..o3o.."]))

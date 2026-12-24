# How to draw for the PixelQuest texture pack

Look first at `out/a_reference.png` (the look to match) and read `kit.py` and `sets/a_reference.py` (how it is drawn).

## The look
- View: from above and in front, like classic 16-bit RPGs. You see the top AND the front of things.
- Light from the top left. Tops light, fronts middle, right sides and undersides dark. Overhangs throw a shadow on what is below them.
- Every thing on the ground gets a soft shadow, a bit to the right (`ground_shadow`, `poly_shadow`), as the LAST step, after `outline()`.
- Use only colors from RAMPS ("stone3"). No pure black or white. Outlines: `outline()` picks the dark end of each material.
- Shapes are not squares: roofs overhang, stones stick out, plants lean, broken edges are ragged. Leave empty pixels around a thing.
- Solid things must LOOK solid: height, a front face, a shadow.
- Readable at 1x: one clear silhouette, 3-5 tones per material, clusters of pixels instead of noise or single dots.
- The hero is 16x16 pixels, a door about 13x19.

## The rules
- Design every piece: its own silhouette and details. A recolor, a flip, or the same function with another seed or color is NOT a new piece.
  Shared helpers (a window, a wheel) are fine; what they build must differ in shape.
- Original designs only. Nothing copied from an existing game: no known characters, logos or signature items.
- Small things (16x16) are drawn by hand with `grid(...)`, pixel by pixel, then touched up. Big things are composed from shapes and materials, with hand-made details.
- Things that shine (lamps, windows with light, fires, fairy lights) get `light=[(x, y, radius), ...]` in pixels: they glow at night. A lamp has a radius of about 40, a candle 18, a window 22.
- Register with `add(name, pic, kind, group, ...)`. Unique, plain English names. Sizes are multiples of 16.

## People (`person(...)` in kit.py, examples in `sets/a_reference.py`)
- 8 pictures: front, back, side, two steps each (right is the mirrored left). `person()` adds the outline, the mirror and, with `pants=`, the walking legs.
- The person stands in a 16x16 square. Adults: head x 2-13, y 1-9, eyes at y 7-8 (x 5 and 10), body x 4-11, hands at x 3 and 12 around y 12, feet at y 14-15. Then helmets, shields and swords of `e_gear.py` fit on them.
  Children are 2-3 pixels shorter, big people wider. Hats, hair, wings, capes, staffs and tools may stick out of the square (x from -7, y from -15).
- Each one needs a job you can see at 1x: silhouette first (hat, hair shape, beard, cape, apron, tool, posture), then color. Front, back and side must show the same clothes.

## Monsters (`monster(...)`)
- 2 pictures when it looks the same from all sides, or 6 (front, back, side, two steps each). 16x16, 32x32 (strong ones) or 48x48 (bosses).
- The two pictures must really move: squash, wing beat, step, swaying arms. A clear, dangerous silhouette, one bright accent (eyes, core, weapon).

## Floors, walls and blocks
- `ground` pieces repeat in both directions without a visible pattern or seam; calm enough to walk on. Where a floor has a big pattern, make it 32x32 or 48x48.
- `wall` pieces repeat sideways: a lit top edge (cap), then the darker front face. Blocks (kind `big`) show a top AND a front, and stop the player.

## How to work
- Write only your own file `sets/<your set>.py` (start with `from kit import *`; you may also import helpers from `a_reference`). Change no other file.
- `python preview.py <your set> 4` makes `out/<your set>.png`. Look at it with Read, fix what is weak, look again. Draw in groups; look about once per group, not after every piece.
- A piece that looks bad after two tries is dropped, not kept.
- At the end `python check.py <your set>` must report 0 problems.
- This PC is busy training an AI: one Python at a time, no cargo, no other programs, no downloads. Start no other agents.
- Keep usage low: no long explanations, no extra files.
- Report back in under 120 words: the number of pieces per group, and anything weak or left out.

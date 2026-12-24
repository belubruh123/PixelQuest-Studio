# PixelQuest Studio

PixelQuest Studio is a small, simple engine and editor for making Game Boy style pixel art RPGs. Think Link's Awakening or classic Pokémon: walk around a town, talk to people, open chests, go through doors.

You can make a whole game without writing code. When you want more, you put **blocks** together: "When the player talks to it → The player gets 1 × Apple". Every number says in plain words what it does. If you like to type, one switch shows the same thing as JavaScript.

A finished game runs as a Windows or Mac program, on a **website**, and as an app on **Android** and **iPhone**. Keyboard, gamepad and touch all work.

![Drawing a map with the texture pack](docs/editor-map.png)

| Scripts made of blocks | Items in a few words | The example game Snowlight Eve |
|---|---|---|
| ![Blocks](docs/editor-blocks.png) | ![Items](docs/editor-items.png) | ![Snowlight Eve](docs/snowlight-eve.png) |

## Run it

You need [Rust](https://rustup.rs) and, on Windows, the C++ build tools that its installer offers. Download or clone this folder, open a terminal in it, and type:

```powershell
cargo run --release
```

On a Mac the same command works. There is also a zip for people who don't use terminals much: unzip it and follow `START HERE.txt`. One start file gets what is needed, builds **PixelQuest Studio.app** and opens it. To make that zip from this folder:

```powershell
python tools/mac/make_zip.py
```

The first time it starts, it creates a `projects` folder with:

- **My First Game**: a small starter town you can play and change right away.
- **Mossbrook (sample game)**: a complete little adventure made with the editor. Open it to see how everything works.
- **Ember of Saltmere (adventure sample)**: an action adventure with a sword, monsters, cliffs, two dungeons and bosses. See [The adventure sample](#the-adventure-sample).
- **Snowlight Eve**: a Christmas adventure in the snow. See [The winter sample](#the-winter-sample). It is also in the `examples` folder.

A Quick Start window explains the basics. You can open it again any time with **❓ Help**.

## Your first game in 10 minutes

1. **Press ▶ Play** (top right, or F5). Use the arrow keys to walk, **Z** to talk, and **X** for the menu. Press F5 to come back.
2. **Paint the map.** In the **🗺 Map** tab, pick a tile on the left and drag on the map. Right-click erases. Scroll to zoom, and hold the middle mouse button (or Space) to move the view.
3. **Add a person.** Choose the **🧍 Objects** tool, click **Person (talks)**, and click on the map. On the right, type what they say. Each line is one message box.
4. **Add a house.** Click **+ New map** to make the inside of a house. Back in the town, place a **Door**, choose the map it leads to, and click **📍 Pick on map** to choose where the player arrives.
5. **Walls.** The **🧱 Walls** tool shows where the player can't walk (in red). Click to switch a spot between blocked and walkable. Trees, water, rocks and house walls are already solid.
6. **Draw.** In the **🎨 Sprites** tab you can draw tiles, characters (4 directions × 2 walking frames) and items.
7. **Compose.** In the **🎵 Music** tab, click on the grid to add notes. Then choose the song for a map in the Map tab. See [Making music](#making-music).
8. **Share.** In the **⚙ Game** tab, choose **📦 Program**, **🌐 Website**, **📱 Android app** or **🍏 iPhone app**. See [Share your game](#share-your-game).
9. **Tell a story.** In the **🎬 Story** tab, make cutscenes, dialogs with choices and events (see below). In the **🖼 Screens** tab, draw your own Esc menu and HUD.

Turn on **Advanced** (top right) to see extra options: drawing layers, map scripts, the game script, screen size, dialog colors, PNG import and export, and more.

## Ready-made objects

Pick one of these in the Objects tool and fill in the boxes. No code needed.

| Object | What it does |
|---|---|
| Person (talks) | Says some lines. It can say something different after the first time. |
| Sign | Shows a message when checked. |
| Door | Takes the player to another map, by walking into it or checking it. |
| Chest | Gives an item once, then stays open. |
| Bed | Asks to rest, then heals the player. |
| Item | An item lying on the ground. Walk over it to pick it up. |
| Shop | Sells up to 3 items for Gold. |
| Quest | Asks for an item and gives a reward for it. |
| Gift | Says something and gives an item once. |
| Locked door | Needs a key item to pass. |
| Trigger | An invisible spot that shows a message when stepped on. |
| Dialog with choices | Plays a dialog from the Story tab when the player talks to it. |
| Switch | Flips when used and fires an event. |
| Cutscene Trigger | An invisible spot that plays a scene when stepped on. |
| Open a Screen | Opens a screen from the Screens tab, like a notice board or a shop menu. |
| Enemy (monster) | Fights by itself: pick how it moves, its health, damage, speed, how far it sees and what it drops. |
| Pot | Lift it with Z, throw it with Z. It breaks and may hide a heart, gold or an item. |
| Bush | Blocks the way until the sword cuts it. Grows back when you come back to the map. |
| Shutter Door | Slams shut while you are in a room with monsters and opens by itself when they are all beaten (or when an event fires). |
| Custom Script | Your own code. |

People can **stand still**, **look around**, **wander**, or **walk back and forth**.

Any ready-made object can be changed into code: click **📜 See its script**, then **✏ Change this code**. You get a script that does exactly the same thing, ready for you to change. This is a good way to learn.

## Items

Everything the player can carry, eat, use or wear is in the **🎒 Items** tab: one list, one page for each item.

1. Click **🎒 From the texture pack** and pick a picture. The item is finished: it has its picture, its kind and good numbers. (**New item** starts with nothing.)
2. Say what it is: **Thing**, **Food**, **Tool**, **Weapon**, **Shield**, **Clothes** or **Hat**. That decides what happens when the player uses it.
3. Change the one number that counts (how much it heals, how hard it hits, how much it stops), the price and the text.
4. Click **📍 Put it on the map** and click the place.

| Kind | In the game |
|---|---|
| Thing | To keep: a key, a gem, a letter |
| Food | Heals and is used up |
| Tool | Can be used again and again. **V** uses the last one again |
| Weapon | The player holds it. **Z** swings it |
| Shield, Clothes, Hat | The player wears it, and it stops some of the hits |

Change an item's name and it changes everywhere: in chests, shops, quests, dialogs and scripts.

### An item in a few words

The first lines of an item say what it is. That is not code, only a description:

```js
type: "weapon"
damage: 3
swing: "spin"
effect: { freeze: 2 }        // everything it hits is frozen for 2 seconds
bonus: { speed: 1 }          // and you walk faster with it
price: 50
text: "So cold that it burns."
```

These lines and the sliders above them are the same thing. Change either one and the other follows.

| Line | For | What it means |
|---|---|---|
| `type` | all | `weapon` `shield` `clothes` `hat` `food` `tool` `thing` |
| `damage` `swing` `pace` | weapons | How hard, how (`slash` `stab` `chop` `spin` `throw`) and how fast |
| `armor` | shields, clothes, hats | How many hits out of 100 miss |
| `heals` | food | Half hearts |
| `effect` | all | What a hit or a bite also does: `{ poison: 4 }` |
| `bonus` | all | `attack` `defense` `speed` `maxHealth` while the player has it |
| `price` `text` | all | For shops, and what the player reads |

### An item with a script

(As JavaScript. With blocks, you put the same thing together with the mouse.) Below those lines you can say what happens when the player uses it:

```js
type: "tool"
text: "It opens the old well."

interact() {
  if (player.has("Rope")) {
    player.take("Rope")
    say("You climb down...")
    player.go("Cave", "Entrance")
  } else {
    say("Too deep. A rope would help.")
  }
}
```

There are three moments, and you only write the ones you need:

| Function | Runs when |
|---|---|
| `interact()` | The player uses it: in the bag, or with V |
| `got()` | The player gets it, from a chest, a shop, a monster or anywhere |
| `hit(target)` | A weapon hits something. `target.freeze(2)` freezes it |

**💡 Ideas** has finished scripts to start from: it shines in the dark, it freezes monsters, it brings you home, a present with a surprise...

## Moving pictures: walk, swing, loop

No drawing and no code: click the style you like. The small pictures show how it looks, with your own sprite.

| What | Where | Styles |
|---|---|---|
| A thing that moves all the time | Items tab, or **Look** on the Map tab | Still, Float, Bounce, Spin, Sway, Pulse, Jelly, Shake, Twinkle |
| How somebody walks | **Look** on the Map tab, Game tab for the player | Steps, Bouncy, Waddle, Hop, Glide |
| How a weapon is used | Items tab | Slash, Stab, Chop, Spin, Throw |

Each one can be slow, normal or fast. In a script: `anim("spin")`, `anim("waddle", "Penguin")`, `anim("stop")`.

## Snow, rain and night

On the Map tab, under **Map settings → Sky**, pick the weather (snow, blizzard, rain, leaves, sparkles, fireworks) and the light (day, evening, night, dark). Lamps, windows and fires from the texture pack shine by themselves in the evening and at night. In a script: `sky("snow")`, `sky("night")`, and `sky()` for what the map had before. `glow(5)` makes the player shine.

## Blocks: say what happens

Open **📜 Scripts**, or the lower part of an item in the **Items** tab. A script is a pile of blocks:

- The yellow block on top says **when**: "When the player talks to it", "When this weapon hits somebody", "When it has no health left".
- Below it are the blocks that say **what** happens, from top to bottom.
- Drag blocks out of the box on the side, or click them. Drag them up and down to change the order. Drop one on the box to throw it away.
- The dark fields in a block can be changed: pick the item, the sound, the person or the map from a list. Next to numbers of health, speed and luck you can read what they mean, like "3 = one and a half hearts".
- Not sure which block? Type what should happen, for example `give item` or `poison`.
- Undo and redo work here, too.

**Blocks or JavaScript?** The switch **▣ Blocks | JS JavaScript** is above every script. Both show the same script: change it in one, and it is changed in the other. If a line has no block of its own, it stands in a grey block as code and still works.

### What the numbers mean

You never have to guess. Below each setting of an item, a monster or the player stands a sentence that is worked out with your own numbers, for example:

- a weapon with damage 3: how many hits each kind of monster in your game takes
- a monster with strength 2: how many hearts one hit costs, and how many hits the player can take
- armor: how many hits out of 100 it stops

## Things that fall, snow and ice

- What a monster, a pot or a chest leaves behind flies up, bounces, and rolls to the player who comes close. `drop("Gold", 5)` does that in a script, and `drop("Heart", 1, player)` lets it fall out of the sky.
- What somebody gives the player flies over to them and shows above their head.
- On snow, sand and other soft ground everybody leaves footprints. On a frozen lake the player slides. Both are checkboxes of a tile, in the Sprites tab. Shoes with **No sliding on ice** help.

## Scripting (JavaScript)

This is for people who like to type. Everything here can be done with [blocks](#blocks-say-what-happens), too.

Scripts use JavaScript. For a person or a thing, just write what happens when the player talks to it:

```js
if (once()) {
  say("Hi! Take this.")
  player.give("Apple")
} else {
  say("Was it good?")
}
```

`once()` is true the first time only. That is all you need for a person with two things to say.

When more than one thing can happen, give each its own function. You can leave out the word `function`:

```js
interact() {                 // the player talks to me
  const color = ask("Which one?", "Red", "Blue")
  say(`You like ${color}!`)
}

hit() {                      // something hits me
  me.hop()
  say("Ouch!")
}
```

What you write outside of the functions, like `say("Hi!")`, also happens when the player talks to it. So a script can start as one line and grow.

### A few words that do nearly everything

| Word | What it is | For example |
|---|---|---|
| `player` | The player | `player.has("Key")` `player.give("Gold", 5)` `player.health` `player.attack += 1` |
| `me` | The thing this script belongs to | `me.walk("up", 3)` `me.hide()` `me.health` |
| `find("Nell")` | Anybody else on the map | `find("Nell").walk("Well")` |
| `monsters()` | All monsters on the screen | `for (const m of monsters()) m.freeze(3)` |
| `spawn("Bat")` | A new one, like the Bat you made | `spawn("Bat").health = 1` |
| `say` `ask` | Talking | `if (ask("Do you want it?")) ...` |
| `after` | Later | `after(2, () => sound("secret"))` |

You can keep your own values, and they are saved with the game: `player.apples = 3`, `game.night = true`.

You don't need to remember these. Type what you want to do (for example "give item" or "walk") in the **Function Library**. It explains each word and puts an example into your code. Click a word in your code to read about it. **⭐ The easy ones** are all you need for most games. The **All** button next to it shows the rest.

`me.walk("Well")` walks to the well, around walls. `me.walk("up", 3)` takes three steps. `player.go("Town", "Gate")` brings the player to another map, to the [spot](#spots-places-with-names) with that name.

`say`, `ask`, `walk` and `wait` pause the script until they finish, so you can write a cutscene from top to bottom, step by step. You don't need `await`.

**Mistakes show up while you type**, in plain words: *line 3: player has no function called "tkae". Did you mean player.take()?*

**What works:** `let` `const` `if` `for` `while` `switch` `try`, functions and arrow functions, lists and objects with their usual functions (`map` `filter` `push` `sort`...), `` `text ${like} this` ``, `...spread`, `{ a, b } = thing`, `?.` and `??`, `Math`, `JSON.stringify`, `console.log`. **What doesn't:** `class`, `import`, regular expressions, `async`, generators, `Map` and `Set`.

The scripts are compiled when the game starts, and a built game has them inside. Projects from older versions (their scripts were Lua) are turned into JavaScript when you open them.

### Health, effects and levels

The first lines of the **Player** script say what the player can do. The same settings are in the Game tab:

```js
health: 6                    // half hearts
attack: 1
defense: 0
speed: 5
levels: true                 // monsters give XP, and the player gets stronger
xpNeeded: 10
```

In a script you read and change them: `player.health`, `player.maxHealth`, `player.attack`, `player.defense`, `player.speed`, `player.level`, `player.xp`.

| Effect | What it does |
|---|---|
| `poison` `burn` | Loses health, slowly or fast |
| `freeze` `slow` | Can't move, or only half as fast |
| `fast` `strong` `shield` | Faster, hits twice as hard, can't be hurt |
| `regen` | Gets health back |

`player.status("fast", 10)` starts one for 10 seconds, `player.is("poison")` asks for it. Items (`effect: { poison: 4 }`) and monsters use the same words. You can also make up your own word and ask for it with `is`.

The player's health shows as hearts or as a bar, and a menu or HUD can show `{level}`, `{xp}`, `{attack}` and the others as text.

### The Player script

Open **📜 Scripts → Player**. This is the code behind the buttons, and the game really runs it: Z talks, lifts, throws or swings the sword, and C jumps. Click **✏ Change this code** to make it yours.

| Function | Runs when |
|---|---|
| `pressZ()` `pressC()` | Z or C is pressed |
| `pressV()` `pressF()` | V or F is pressed. V uses the last item again; both are free for your own moves |
| `hurt(amount, effect)` | A monster or a rock hits the player (in half hearts) |
| `levelUp()` | There is enough XP for the next level |

You only need to write the functions you want to change. The others keep their ready-made code. For example, a strong swing on V:

```js
pressV() {
  if (player.has("Ruby")) swing(3)      // hits 3 times as hard
}
```

### Monsters

The **Monsters** list in the Scripts tab shows every kind of monster in the game. The first lines say how it fights, just like the settings in the Map tab:

```js
moves: "Chase"
health: 8
damage: 2
drops: { Heart: 50, Gold: [100, 5], "Small Key": 10 }
effect: { poison: 4 }
bar: "Boss"
xp: 10
```

- `drops` is what it leaves behind, and how often out of 100 times. `Gold: [100, 5]` is always, and 5 of them. Every item has its own chance.
- `effect` is what its hit also does to the player.
- `bar` is its health bar: `"When hurt"`, `"Always"`, `"Never"` or `"Boss"` (a big one with its name).

Below them you can write code. Click **✏ Change this code** to start with a copy of what it does now. With **Change all of them together** ticked, every monster of that kind changes. A ✏ in the list marks your own code. **Back to the ready-made code** undoes it.

| Function | Runs when |
|---|---|
| `update(dt)` | All the time while the monster is on the screen. This is how it moves |
| `touchPlayer()` | It bumps into the player |
| `hit(strength)` | The sword or a thrown pot hits it |
| `defeated()` | Its health is at 0 |

Pots, bushes and shutter doors have scripts too. If your code has a mistake, the game tells you and the ready-made code keeps working. The Fog Wraith in the adventure sample has its own `update()`, as an example.

## Spots: places with names

Nobody likes typing positions. With the **📍 Spots** tool in the Map tab, click to put a named pin on the map and drag it to move it. Scenes, door arrivals and code all use spots by name:

```js
me.walk("Well")              // walk there, around walls
find("Bob").go("Gate")       // put Bob there
cameraTo("Hill", 2)          // slide the camera there in 2 seconds
player.go("Town", "Gate")    // go to another map, arrive at its Gate spot
```

## Story tab

### Scenes (cutscenes)

A scene is a little movie: the camera moves, people walk, talk and show emotes. You set it up on a map by dragging, not by typing numbers:

- **🏁 Start**: drag the yellow **camera frame** to where the camera starts, and drag people to where they stand.
- **Steps** play from top to bottom: *Move the camera*, *Walk*, *Say*, *Dialog*, *Emote*, *Show / Hide*, *Fade*, *Title text*, *Shake*, *Music*, *Fire an event*, *Code* and more.
- With a step selected, drag the camera frame or a person on the stage. Dragging a person adds a *Walk* step; dragging the camera adds a *Move the camera* step.
- Untick **Wait for it to finish** to run two steps at once (the camera slides while someone walks).
- A scene can play on **any map**. **+ Make a big map for this scene** makes a tall map and a camera move from its top to its bottom. That is the easy way to make an opening: the camera itself moves, and nothing needs to be shifted around.
- When it ends, the player goes back to where they were (or stays on the scene's map).

Play a scene with **Opening scene** in the Game tab (it plays on New Game), a **Cutscene Trigger** object, a dialog answer, a screen button, or `playScene("Name")`.

### Dialogs with choices

A dialog is a conversation made of parts. Each part has some text and either a list of answers or a "then go to". The last line of a part with answers is the question, and the answers pop up in a box, Pokémon style. The player picks with the arrows or the mouse.

Each answer can:

- **do things**: give or take items, fire an event, play a scene, open a screen, heal, save, warp, change a memory, or **run a function** you wrote in the Game script (`openGate() { ... }`). **+ Write it** creates the function for you.
- **go to** another part, so the talk can branch.
- **show only if** an event happened, the player has an item, and so on.

Give a person a dialog with the **Dialog with choices** object, or use `talk("Name")` in code. The preview shows exactly what the game will draw.

### Events

An event is a signal with a name, like `bridge_built`. Nothing to program:

- In the Map tab, every object has an **⚡ Events** section: **Appear only after** an event, **Disappear after** an event, and **When checked (or stepped on), fire** an event.
- Switches, dialog answers, screen buttons and scene steps can fire events too, and so can `fire("name")` in code.
- The game remembers events (they are saved). Click an event in the Story tab to read **It happens when...** and **Then...**. Every line is a link to the thing it talks about.

**Link two things by dragging.** Select a monster, switch or person on the map and drag its ⚡ onto a door. Choose *opens*, *appears* or *disappears*. The event is made for you.

**See what opens a door.** Click a door: **How does it open?** lists the monsters, switches or keys. Lines on the map show the same thing, and the **⚡ Links** button shows the lines of the whole map.

In code: `fire`, `unfire`, `happened("name")`, and `onEvent(name) { ... }` in any script.

## Screens tab: menus and HUD

Draw your own menus by dragging parts on a game-sized canvas. It uses the game's own renderer, so it looks exactly like the game.

- **Parts**: Box, Text, Button, Picture, Bar, Hearts and Item list. Drag to move, drag the little squares to resize, arrows to nudge, Delete to remove, Ctrl+D to copy.
- **Text** can show values that change: `{hp}`, `{max_hp}`, `{item:Gold}`, `{map}`, `{title}`, or any memory like `{score}`.
- **Buttons** run actions (the same list as dialog answers, including **Run a function**) and can close the screen. Players choose them with the arrows or by clicking.
- A **Menu** screen pauses the game. Use one as the **Esc menu** (Game tab, or the checkbox on the screen), open one from an object (**Open a Screen**), or call `open_screen("Name")`.
- A **HUD** screen is drawn on top of the game while playing, like a gold counter.
- From code: `game.text("HUD", "Quest", "Find the Moonstone")` changes a named part, and `game.close()`, `showHud()` and `hideHud()` do what they say.

New projects come with a ready-made pause menu (items, Resume, Save, Quit) and a gold counter HUD. The sample game Mossbrook shows all of this: an opening scene on a tall stage map, Zola's dialog (an answer runs a function, another plays a town tour scene), and a lever that makes a hidden chest appear.

**The title screen** shows your game behind the title. Choose the place in the **Game** tab (**Behind it**): any map, or any [spot](#spots-places-with-names) on it. **Music** next to it picks the song of the title.

## Soft edges: ground that joins up

Paint dirt next to grass and the grass spills over it with a soft, bumpy edge and a little shadow. You don't need to draw edge tiles, and the map never looks like a grid of separate squares. The editor shows the same edges as the game.

Each tile has a **Soft edges** level in the 🎨 Sprites tab. A tile with a higher level spills over its lower neighbors:

| Level | Built-in tiles |
|---|---|
| 1 | Deep water, sea |
| 2 | Shallow water |
| 3 | Wet sand |
| 4 | Sand |
| 5 | Dirt, path, mud, stone ruins |
| 6 | Forest floor |
| 7 | Grass, flowers |
| 8 | Meadow, tall grass, clover |
| Off | Floors, walls, roofs: hard square edges |

**🔀 Mix it up** mirrors a tile by where it is on the map, so grass or sand doesn't repeat the same pattern in every square. Use it for textures with no light direction.

Projects made before soft edges get them on their built-in ground tiles the first time they are opened.

## Heights: cliffs, ledges, stairs and holes

The **🗻 Height** tool (key **L**) in the Map tab raises the ground, like in Link's Awakening. Pick a level (0 to 3) and drag a box on the map. A cliff appears below raised ground by itself, one row for each level. Right-click puts ground back to level 0.

- **Stairs**: put them in the cliff row to walk up and down.
- **Ledge**: put it on the edge of raised ground. The player hops down it but can't climb back up.
- **Hole**: the player falls in. Choose where holes lead with **Holes lead to** (a map below, like a cave). With no map chosen, the player loses some health and comes back where they last stood safely.
- **Cliff style**: Rock, Stone or Earth. Turn off **Auto cliffs** to draw your own.

**Jumping**: turn it on in **⚙ Game → Action**. The player jumps with **C** (or L) and can jump over a one-tile hole. It can need an item first (like a feather). In code: `jump()` and `heightAt(x, y)`.

## Action: sword and monsters

Give the player a weapon (see [Items](#items)). **Z** talks when someone is in front of you, lifts or throws a pot, and swings the weapon when there is nothing to talk to. All of this is in [the Player script](#the-player-script), so you can change it.

Monsters are ready-made **Enemy** objects. Each way of moving is a short script that you can [read and change](#monsters):

| How it moves | What it does |
|---|---|
| Wander and chase | Walks around, chases you when it sees you |
| Chase | Only moves to chase you |
| Wander | Walks around, never chases |
| Shoot rocks | Stops now and then to throw rocks at you |
| Fly (bat) | Flies over walls and holes |
| Charge (boss) | Waits, then charges at you fast |
| Stand still | Never moves |

- A hit knocks the monster back. When it is beaten it can leave things behind, each with its own chance.
- Turn on **Stays defeated** for bosses, so they don't come back.
- A "Heart" item heals one heart. A "Heart Container" adds one heart for good.
- When the last monster on a map is beaten, the event "*Map name* cleared" fires.
- With the screen-by-screen camera, monsters only move on the screen you are on. They wait at home when you leave.
- **It throws** is the picture of what it shoots: a snowball, a candy cane, any item.
- Its health bar shows when it is hurt, or always, or as a big bar for a boss.
- In code: `monsters().length` is how many are left on the screen.

## Armor, shields and weapons on the player

Weapons, shields, clothes and hats are [items](#items). They show on the player from every side, and a swing shows the weapon in the hand. The Items tab shows the player with everything on.

- **In the game:** open the bag (X or Esc), choose the item and press Z. A green tick shows what is on. New things go on by themselves when that place is still free (you can turn that off).
- **What it does:** clothes, hats and shields stop some of the hits (added up, at most 90 out of 100). Weapons make hits stronger.
- **Your own:** its look is a sprite of 8 frames, 32×32, drawn over the player. Copy a "(worn)" sprite to start.
- On the Screens tab, the part **Player** shows the player with what they wear.

| Function | What it does |
|---|---|
| `player.wear("Iron Helmet")` | Puts it on. The player must have it |
| `player.takeOff("Iron Helmet")` | Takes it off |
| `player.wearing("Crown")` | true if it is on |
| `player.weapon` | The name of the weapon in the hand |
| `armor()` | How many hits out of 100 everything stops |

## The texture pack

On the Map tab, switch from **My tiles** to **🎨 Texture pack**. Grounds, floors, walls, blocks, doors, houses, furniture, trees, plants, people, monsters and items are placed as whole pieces with one click.

- **People** (19 heroes, 22 villagers, a cat and a dog) talk when you place them. Select one to write what it says.
- **Monsters** (33 and 12 bosses) fight right away. Each comes with its own way of moving, health, damage and speed, and you can change all of it on the right.
- **Winter** has snowy houses, pines, ice, a candy wood, a great Christmas tree and more.
- **Rooms** has walls, floors and doorways that belong together: Home, Crypt, Tower, Grotto and Frost. Use *Wall Top* for the thick wall seen from above, *Wall Face* for the front of a wall at the back of a room, and *Room Shadow* on the floor below it.
- To play as somebody from the pack, click a picture in the **Game tab → Player**.

- A piece covers as many 16×16 squares as it needs: a tree 4×4, an inn 9×8. All have the same dot size, so everything fits together.
- Right-click takes a whole piece away again, and what was behind it comes back.
- You can walk behind roofs and treetops. Walls and trunks stop the player. A house comes with its door: tell it where it leads.
- Esc puts the chosen piece away.

## Camera modes

Each map has its own camera mode:

- **Screen by screen**: the view stays still. When you walk off the edge, it slides to the next screen, like Link's Awakening. Blue lines in the editor show each screen.
- **Follow the player**: the camera stays centered on the player.

Movement is chosen per game: **tile by tile** (like Pokémon) or **smooth, any direction** (like Zelda).

You never have to stop the player yourself. Dialogs, menus, screens and scenes all block movement on their own.

## The adventure sample

**Ember of Saltmere** is an original action adventure made only with the editor's pieces. Open it in the editor to see how each part is made.

- A big overworld: 60 × 45 tiles (30 screens) with cliffs, stairs, ledges and a chasm.
- A village with three houses, the Mossy Crypt dungeon, the Beacon Tower dungeon and a hidden cave under the chasm.
- Built with the texture pack: houses with real roofs, big trees, a windmill, a well, a market stall. Inside are furnished huts, a crypt, a tower and a cave. Plus beach, sea, marsh, woods, people, 7 monsters and 2 bosses.
- Gear to find: a shield in Wren's hut, a helmet in the hills, armor in the crypt and the tower, and a better shield at the smith's.
- The story is told with scenes (an opening and an ending), checks in scripts such as "does the player have the Feather yet?", events (a lost cat) and a dialog with choices (the hermit).

How it plays: get the sword on Gull Beach and cut the bushes north of the village. In the crypt, find the key and the Gull Feather, then beat the Bog Toad. Jump the Misty Pass chasm, climb the Beacon Tower, beat the Fog Wraith and put the Sun Ember back in the lens.

The overworld map is written by `tools/gen_world.py` (one character per tile, plus a second picture for the heights).

## Controls: keyboard, gamepad, touch

| Gamepad | Keyboard | What it does |
|---|---|---|
| Stick or D-pad | Arrow keys | Walk |
| A (✕ on PlayStation) | Z | Talk, use, hit |
| B (○) or Start | X | Menu, back, run |
| X (□) | C | Jump |
| Y (△) | V | Use the item again |
| Shoulder buttons | F | Your own move |

Gamepads work right away, in the editor and in every finished game. On phones and tablets the game shows a stick and buttons, and only the buttons it uses. In the **⚙ Game** tab, under **Controls**, is a picture of a phone: drag the buttons to where you want them, and give them another name or size.

## The winter sample

**Snowlight Eve** is a Christmas adventure in the snow, and the best one to learn from: its items are described in a few words, and its scripts are short.

- The storm blew the three Star Lights off the Great Snowlight Tree of Pinebell. Holly brings them back.
- 11 maps: the village in the evening, the Gingerbread Wood, the Frozen Lake, the Castle Road, the Ice Castle with 9 rooms, and 6 houses.
- Items with scripts: a snow globe that freezes every monster, mittens that make snowballs, a sleigh bell that brings you home, skates that make you fast, a pudding that gives a heart, an icicle blade that freezes what it hits.
- Two bosses that call for help when they get weak, a snowman to put together, three presents to deliver, a snowball fight.
- A small game with Jingle the elf: catch the presents that fall out of the sky. The more, the better the prize.
- Slippery ice, footprints in the snow, and fireworks at the end.
- 14 songs for an orchestra: every place, both bosses, the storm and the ending have their own. Holly's waltz hides in several of them.

How it plays: open your present, see Father Winter at the tree, and get a sword from Nib in the Toy Workshop. Then west to the Candy Witch (red star) and east to the snowman on the ice (gold star). Both together melt the gate of the Ice Castle in the north (blue star).

## Making music

The **🎵 Music** tab has an orchestra: violins, horns, flute, harp, piano, harpsichord, music box, choir, church bells, plucked strings and kettledrums. The sounds of an **old console** are there too.

- **One song for every place.** Choose it for each map in the **Map** tab. A script can change it: `music("The Candy Witch")` when a boss wakes up, `music("By the Fire")` when it is beaten.
- **Echo** is the room the music plays in, from *none* to *a great hall*. An orchestra likes a hall.
- **L and R** next to each instrument put it on the left or on the right. Violins left and horns right sounds like a real orchestra.
- **Drums** have twelve sounds, from kick and hi-hat to big drum, march snare, cymbal, sleigh bells and triangle.
- A house visit doesn't start the village song over: it goes on where it was.

Want an example? Open **Snowlight Eve** and look at *Snowlight Waltz*. A waltz counts **one**-two-three: the bass plays on *one*, the plucked strings on *two* and *three*.

## Import and export

Use **📥 Import** and **📦 Export** in the top bar. You can also drag a file onto the window.

### Pictures (PNG, JPG, BMP)

The import window shows a preview with a 16×16 grid over it. Pick what the picture becomes:

- **Tiles**: cuts the picture into 16×16 squares. Each new square becomes a tile. Empty squares and squares you already have are skipped.
- **A character**: a walking sprite. It reads an 8-frame strip, or a sheet with one row per direction (1, 2 or 3 columns). Choose the row order your sheet uses.
- **A thing**: one sprite from the picture.
- **A whole map**: rebuilds a map drawn in another program, and makes only the tiles it needs.
- **Shrink into one sprite**: shrinks a large picture to fit one sprite.

The window finds the pixel size by itself (for example, art drawn at 3× is shrunk back to 1×). It can also:

- turn the top-left color see-through
- shrink a picture to a number of tiles wide
- match colors to the palette

For sheets with a border or space between squares, set **Grid starts at x / y** and **gap**.

#### Texture sheets: one big picture with many textures

Use **📥 Import → ✂ Texture sheet**, or the **✂** button in the Sprites tab. Then cut out the textures:

- **Drag a box** around a texture. A click cuts out one square. Turn **Snap** off for boxes of any size.
- **# Cut all** cuts the whole sheet into squares of the size you pick (8 to 64).
- **✨ Find pieces** finds every texture that has empty space around it, whatever its size.
- **📐 Cut all like this one**: cut out one texture, and the whole sheet is cut the same way. This also works for sheets with a border, without typing numbers.

Drag a piece to move it, or pull its corners. Delete removes it. Each piece can have its own name in the list on the right.

Then select pieces and choose what they become: **Tiles**, **Things**, **One animation** (each piece is a frame) or **A character** (one box around a whole walking sheet). With nothing selected, all new pieces are used. Pieces you already added get a ✔, so you can make some tiles and others things.

Tiles and things are 16×16. A bigger piece can shrink into one tile, or keep every pixel and become several tiles.

The Map tab has a **📥 Map from a picture** button. The Sprites tab has a 📥 button above the list, and **Save as picture** under Pictures.

### Music

- **MIDI (.mid)**: becomes notes you can edit, played by the orchestra that fits best. Channel 10 becomes the drum track. Up to 7 other tracks are kept, and the speed comes from the file.
- **WAV, MP3, OGG, FLAC**: becomes a song with **recorded audio**. The Music tab shows its waveform, a volume slider and **Remove audio**. Notes you add play on top of the recording.
  - Recordings are stored in mono at 22 kHz, up to 5 minutes, inside the project file.
- **Export → This song as MIDI** saves the notes. Recorded audio is not included in the MIDI.

### Other projects

**Import → From another project** copies maps, sprites, tiles and songs from another `.rpgproj` file. Tick what you want.

- A map brings the tiles, sprites and songs it uses.
- Items you already have are reused, and clashing names get a number added.

### Share your game

In the **⚙ Game** tab under **Share your game**, or in the **📦 Export** menu.

| | What you get | How others play it |
|---|---|---|
| **📦 Program** | One `.exe` (on a Mac: an `.app`) | Double-click |
| **🌐 Website** | One page (`.html`) and a zip | Double-click the page to try it. Upload the zip to itch.io (as an HTML game), Netlify, GitHub Pages or your own web space. |
| **📱 Android app** | One `.apk` | Copy it to the phone, tap it, and allow "unknown apps" once |
| **🍏 iPhone app** | A zip with an Xcode project | Apple only lets a Mac finish it: the steps are in `START HERE.txt`. Without a Mac, open the website on the iPhone, tap Share, then **Add to Home Screen**. |

- PixelQuest makes all of these by itself. You don't need to install anything.
- The website works offline after the first visit when it is on a server with https. The game is saved in the browser.
- Phones only take an update of an Android app that is signed with the same key. The key is `android-key.bin` next to PixelQuest: **keep a copy, and don't give it away**.
- The `.apk` is for giving to people directly. The Google Play store wants another kind of file (`.aab`), which PixelQuest doesn't make.

### Export

- **Game as a program (.exe)**: builds one `.exe` file that starts your game right away, with no editor. Send that single file to your friends.
  - Its icon is the sprite chosen in **Game → Share your game** (the player sprite if none is chosen).
  - Players' saves go to `%APPDATA%\PixelQuest Games\<game title>\`.
- On a Mac, **Game as a program (.app)** makes a Mac app instead. Saves go to `Library/Application Support/PixelQuest Games`. Each computer builds games for its own system: copy the `.rpgproj` file to the other one to build there.
- **This map as a picture**: a PNG of the whole map at 2×.
- **All tiles as a picture**: a PNG sheet of all the tiles.
- **A copy of the project**: a second `.rpgproj` in the projects folder.

## Shortcuts

On a Mac, Cmd works like Ctrl. On a trackpad, two fingers move the view and a pinch zooms.

| Key | Action |
|---|---|
| F5 | Play / stop |
| Ctrl+R | Play / stop (same as F5) |
| Ctrl+S | Save |
| Ctrl+Z / Ctrl+Y | Undo / redo (map, sprite and music editors) |
| B, G, E, C, O, H | Map tools: paint, fill, erase, walls, objects, move view |
| Alt+click | Pick the tile under the mouse |
| Del | Delete the selected object |
| Space | Play / stop the song (Music tab) |
| Z, C (in the game) | Action and jump |
| V, F (in the game) | Your own moves, from the Player script |

## Files

- `projects/*.rpgproj`: your projects. Each project is one JSON file that holds all its art, maps, music and scripts.
- `pixelquest_prefs.json`: editor preferences.
- `export/`: the default folder for pictures, MIDI files and game `.exe` files you export.

## For developers

```powershell
cargo run -- --selftest
```

Names after it run only a part, like `--selftest js describe`. Several parts can run next to each other.

The self-test checks every script in the sample games (including the code made from scenes, dialogs and screen buttons), then plays every map with random inputs and reports any script errors. It also plays the opening scene, a switch event, a choice dialog, the pause screen and a camera pan for real.

```powershell
cargo run -- --ui-smoke
```

This runs the Story, Screens, Items and Map tabs without a window, with fake mouse drags, and checks that nothing crashes and that dragging moves things. It also drags the Height tool on the adventure's overworld.

The self-test also tests soft edges, heights (cliffs, ledges, stairs, holes, jumping), combat (sword, monsters, rocks, pots, bushes, drops, bosses) and the adventure sample. For the adventure it checks that every person and chest can be reached in story order, and that nothing stands inside a wall. It also plays the opening, takes the sword, tests the shutter doors and falls into the chasm. The winter game is played from the storm to the shining tree.

```powershell
cargo run -- --map-shot map.png winter Pinebell
```

This saves a picture of a whole map.

```powershell
cargo run -- --shot shot.png sample Town
```

This saves a screenshot of a map.

```powershell
cargo run -- --play-shot some-folder winter list.txt
```

This saves pictures of moments in a game: a talk, a fight, an open menu. Each line of the list says where to start and what to press (see `play_shot` in `main.rs`).

```powershell
cargo run -- --export-art art.png
```

This saves a sheet of all the built-in tiles and sprites. `--export-adv-art` does the same for the adventure art.

```powershell
cargo run -- --import picture.png
```

This opens the editor with the import window already open for that file.

```powershell
cargo run -- --ui-shot some-folder
```

This draws pictures of the Scripts, Items, Map and Events pages without opening a window.

The self-test also checks the Player script, monster and door scripts, links, and what the editor says about each door.

```powershell
cargo run -- --play-through some-folder
```

This plays Snowlight Eve from the first present to the fireworks with the arrow keys and Z (see `playtest.rs`). It finds its way, fights, reads every text, and saves pictures on the way. It says what it could not do.

```powershell
cargo run -- --export site projects/MyGame.rpgproj out/MyGame.html
```

Makes a website without opening the editor. Also: `android`, `ios` and `game`.

The self-test also checks picture, MIDI and audio import, project merging, texture sheets, the `.exe` build and the files of the Mac app.

**Game file format**: a built game is the engine `.exe`, followed by the game as JSON, its length (8 bytes, little-endian) and the text `PQGAME01`. When the engine starts, it looks for that ending and plays the game inside. A `game.rpgdata` file next to the engine also works.

The compiler is tested against Node.js: `tests/js/*.txt` is what Node.js prints for the scripts next to it. `--js file.js` runs a script that needs no game, and `--js-lua file.js` shows what it is compiled to.

**How scripts run**: `js.rs` reads JavaScript and turns it into code for the Lua virtual machine that is built into the engine. `js_runtime.lua` is what lists, objects, texts and `player`, `me`, `game` can do there.

**Websites and phones**: `web/player.html` is the page: buttons, gamepad, sound and saving. The engine inside is `src/` compiled for browsers with Emscripten. The finished files are in `assets/web` and `assets/android`, so exporting needs no tools. After a change of the engine, build them again with `web/build.ps1` and `tools/android/build.ps1`. The first one needs Emscripten 3.1.68 and `rustup target add wasm32-unknown-emscripten`, the second one a JDK and `r8.jar`.

**Blocks**: `blocks.rs` turns a script into blocks and back. A script is only shown as blocks when nothing gets lost that way: the self-test does it with every script of the samples.

### Source layout

The engine (`lib.rs`: everything except the editor) and the program with the editor (`main.rs`, `editor/`) are compiled one after the other. That takes less memory, and a change in the editor doesn't compile the engine again.

| Module | Contents |
|---|---|
| `project.rs` | Data model and saving |
| `game.rs` | Game runtime: movement, camera, dialog, menus, rendering |
| `script.rs` | Runs the scripts, and the functions they can use |
| `js.rs`, `js_runtime.lua` | The JavaScript compiler, and what it needs while a game runs |
| `blocks.rs` | Scripts as blocks: all blocks, reading and writing |
| `cards.rs` | Descriptions: the first lines of items, monsters and the player |
| `game/stats.rs` | Values and effects of the player and monsters, health bars |
| `upgrade.rs`, `lua_to_js.rs` | Projects from older versions: new names, and Lua scripts as JavaScript |
| `web_export.rs` | Websites, Android apps and iPhone projects |
| `apk.rs`, `sign.rs` | Writes and signs the Android app |
| `editor/blocks_ui.rs`, `editor/explain.rs` | Blocks on the screen, and what numbers mean in words |
| `editor/gamepad.rs` | Gamepads on a computer |
| `behaviors.rs` | Ready-made objects |
| `actions.rs` | The ready-made code of the player, monsters, pots, bushes and shutter doors |
| `links.rs` | What opens each door and fires each event, in words and lines |
| `story.rs` | Scenes, dialogs, events, and the code made from them |
| `screens.rs` | Screens (menus and HUD): data, drawing and button navigation |
| `api_docs.rs` | Function Library text |
| `audio.rs` | Plays the songs and sound effects (waveOut on Windows, AudioToolbox on macOS) |
| `instruments.rs` | The orchestra: violins, horns, harp, music box and the hall they play in |
| `gfx.rs` | Software framebuffer and pixel font |
| `art.rs` | Built-in pixel art |
| `art_adv.rs` | The adventure art (drawn in code) |
| `height.rs` | Heights: levels, cliffs, ledges, stairs, holes, and how they are drawn |
| `blend.rs` | Soft edges between ground tiles, and mirrored ("mix it up") tiles |
| `items.rs` | Items: kinds, the ready-made code of each kind, items from the texture pack |
| `gear.rs` | Armor, shields and weapons shown on the player |
| `anim.rs` | Loop, walk and swing styles, weather and light |
| `pack.rs` | The texture pack: whole pieces on the map (drawn by the scripts in `tools/art`, see `STYLE.md` there) |
| `game/combat.rs` | The moves the scripts use: sword, chasing, shooting, pots, shutter doors, drops |
| `media.rs` | Picture, MIDI and audio import and export |
| `editor/sheet_slicer.rs` | Texture sheets: cutting a picture into pieces |
| `exe_build.rs` | Builds the game: one `.exe` with its icon, or a Mac app |
| `filedlg.rs` | Open and Save windows (Windows and macOS) |
| `sample.rs` | Starter and sample projects and songs |
| `sample_adv.rs` | The adventure sample, Ember of Saltmere |
| `sample_winter.rs` | The winter sample, Snowlight Eve |
| `winter_music.rs` | The 14 songs of Snowlight Eve |
| `editor/` | The editor UI (egui) |

## License

PixelQuest Studio, its art, its music and the example games are free to use, change and share under the [MIT License](LICENSE). Games you make with it are yours.

It is built with open source parts that have their own licenses, among them [egui](https://github.com/emilk/egui), [Lua](https://www.lua.org) through [mlua](https://github.com/mlua-rs/mlua), [Symphonia](https://github.com/pdeljanov/Symphonia) (MPL-2.0) and [gilrs](https://gitlab.com/gilrs-project/gilrs). The website player is made with [Emscripten](https://emscripten.org). `Cargo.lock` lists all of them.

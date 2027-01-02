# Files and Saving

No save changed by this editor has been loaded in the game yet. Work on a copy, change a little at a time, and keep your original.

## Opening

- Open detected saves folder goes straight to the game's saves. The button only shows if the editor found that folder.
- You can also drop a file on the window, except on Linux with Wayland.
- If the editor says that the checksum is wrong, the file may be damaged. You can still open it, unless nothing in it looks like a save.

## Saving

- Save writes the changes of every tab and window at once.
- A yellow warning asks first. The ⚠ list has the details and a Fix for each. Grey ones never ask.
- A changed file asks first. If the game wrote the file while you had it open, Save asks before it replaces that version.
- The first time you save over a file, the original is kept beside it with `.bak` at the end of its name.
- Save As keeps your original as it is and suggests the next free number. After that you are editing the new file.
- Export makes a copy for the other platform. The open file stays as it is.

## The Autosave

`ffx2_000` in the game's saves folder is the autosave. The game writes it by itself, so it can overwrite what you change there.

- When you open it, a pop-up offers Save As… to go on under another name, or Keep Editing Anyway.
- A grey warning stays while it is open.
- A copy of it in any other folder is a save like any other.

## Taking Changes Back

- Undo and Redo are the two arrows at the top right, or Ctrl+Z and Ctrl+Y. One action is one step.
- Discard All reads the file again and drops everything you haven't saved, in every tab and window. Undo brings it back.
- Discard in the other windows takes back the unsaved changes that were made in that window, with all that came along with them. Nothing from elsewhere.
- Unsaved at the bottom sums up what Save would write. Click it for the full list, where you can take back single changes.

# New Saves

New at the top makes a new file and never replaces one.

- New Game is a Steam save at the first place where the game lets you save. It is put together from known values, not copied from anyone's save.
- New Game+ asks for a save and makes a copy of it that is back at the start. That save stays as it is.

## New Game Plus

- You keep dresspheres, garment grids, abilities, gil, items, accessories and the completion percentage.
- You lose levels, key items and the choices of the story. The greens for the chocobos go too.
- Key items stay if an ability you have learned needs them.

This follows what guides say about the game's own New Game Plus.

# Warnings

A ⚠ button at the right end of the file's row lists everything the editor finds odd. Click a line to go to the value, or Fix to put it right.

- Yellow can break something in the game, such as a dressphere that isn't on the garment grid, or more HP than the maximum.
- Grey does no harm, but the game wouldn't give it, such as a permanent bonus.

Point at a line to see how the editor knows.

# Characters

- Level and Experience go together. Change one and the other follows, and so do the stats.
- A stat is level, gear and bonus together. Level and dressphere give the first part, accessories and garment grid the second. You can only edit the bonus, which is 0 in a normal game.
- The (?) beside a stat shows how it is worked out, with the numbers of this save. Every division in it is rounded down.
- The (?) beside a garment grid or an accessory says what it does. The accessories in the list do too when you point at them.
- Accessories come out of the party's bag, and what they replace goes back there.
- Party order only swaps places, because the party is always the same three.
- Actions changes all three characters at once: level 99, full HP and MP, or every ability of the dresspheres you have.

# Items

- Actions above each list has everything that changes many at once: ready-made sets, 99 of each, sorting and clearing.
- Add Suggested Missing Items finds where the save is in the story and adds what you have less of than the developers had there. Point at it to see the list.
- The (?) behind a name says what it does.
- The game holds up to 99 of each item.
- **Al Bhed primers** are given in a fixed order in the game. A grey warning shows if one is missing in between.

# Dresspheres

A **dressphere** is what a character wears to fight in a certain way, such as Gunner or Thief, with its own stats and abilities. A **garment grid** holds the dresspheres that she can change between in a fight.

- This tab is the place to add or remove what the party owns. The numbers say how many of each dressphere you own, and the checkboxes which garment grids.
- A grid that somebody wears can't be removed.
- Click a name to see that dressphere or grid in the Garment Grid window.

# Garment Grid

A window with two pages. Garment Grid… at the right of the tabs opens it.

## Garment Grids

- A grid can have **gates** between its places. Passing one by changing dresspheres gives a bonus for the fight.
- Pick a grid to see its places, and pick a dressphere for each. A grid can't have the same one twice.
- Worn By puts the grid on a character. The first dressphere there that they can wear becomes theirs.
- A grid that the party doesn't own has to be added on the Dresspheres tab first.
- The editor also moves the place where each character stands on the grid, so that it fits.

## Abilities

- Point at an ability to see what it does.
- The abilities stand in tiers. What needs another ability first is further to the right.
- Click one to learn it. That also learns what it needs. Click it again to forget it, along with what needs it.
- The three dots on an ability have the same choices and more. Right-clicking it opens the same menu.
- Special dresspheres have two parts beside them, and each part learns its own abilities.

# Story

- Pick a page on the left. The search box looks through that page only.
- Scenes has those that count towards completion. Ticking one changes the percentage at once.
- Story Paths has the choices that decide how each place ends, and the last chapter for each.
- Monsters keeps what the party has met and defeated. In **Oversoul**, a monster is stronger and fights in another way.
- Side Content lists what can be missed. Goals has the counts that give a prize. Those of the minigames are on the Misc tab.
- Chests: marking one as opened doesn't give you what is in it.
- Texts and names that would give the story away are hidden until you tick Show spoilers. The box is on every page that needs it, and ticking one ticks all of them.

# Misc

- General has gil, play time, the two ATB settings, and the faction that the party sided with.
- Minigames has points, credits, greens, chocobos and the Experiment. Goals below them shows how far each count is from its next prize.
- Settings has those of the game's own menu.
- Advanced has the exact place of the save, and the unmapped values.

# Chapter Skip

Moves the save to one of 152 points of the story, forward or back. They come from the developers' own saves.

- Changes: where you are, the chapter, and everything that the game remembers about places.
- Keeps: the party, items, gil and play time. Choices you made earlier stay if you go forward.
- Chests you haven't opened stay closed. Going back closes those of later chapters.

## Auto-Build

If the party is behind, Auto-Build catches it up to what the developers had at that point. It never takes anything away.

- It raises levels, ability points, gil and healing items.
- It adds dresspheres and garment grids that you would have by then, and puts accessories in empty slots.
- The points go to the abilities that guides advise first, then to the cheapest.
- The window lists what it would add before you choose.

Use Save As afterwards, so that your original stays.

# File Details

Details… above the tabs opens this window.

- Summary shows what is in the save at a glance.
- Compare shows what differs between the open file and another save, from the one with less play time to the one with more. + went up, − went down, ~ is simply different.
- Copy takes one thing over from the other save. ✔ marks what the open save has already.
- Level, stats and equipment of a character only go together, with the button below them.
- The story can't be copied. Use Chapter Skip for that.
- Unsaved Changes lists what Save would write, and Take Back undoes single lines.
- Discard All takes back everything, as in the main window.

This is also how to find out what an unknown value does: save in the game, do one thing, save in another slot, and compare the two.

# Blitzball

Blitzball… at the right of the tabs opens a window for your team. It is empty until you have opened the blitzball menu in the game once.

- Attributes stop at the limit of each player. Intensive training doubles that limit. Training in each row lists which attributes had it, and right-clicking an attribute switches it too.
- FTG is fatigue, OUT the matches until an injury has healed, and CNT the matches left in the contract.
- Wins decide the team level, the scout level and how many command points you can have.
- Sign takes on a player without a team, and Release lets one go. A team has 8 to 12 players.

# Creatures

Creatures… at the right of the tabs opens a window for the creatures that you caught.

- Level and Experience go together, and the stats follow, as the game's tables say.
- Added is what a stat has gained for good. In the game that comes from feeding.
- The (?) beside a stat, ability, garment grid or accessory explains it, as on the Characters tab.
- In Use has the four commands and four auto-abilities that a creature fights with. It has to know them first.
- Equipment is what the party has: dresspheres, garment grids, and accessories from the bag. Which of them the game allows for each creature is not known.
- Name takes up to 16 letters. Original Name brings back the one it came with.
- Add a Creature… puts a new one in an empty place, like one that was just caught. There is room for eight. The list also has bosses and people from the story, who don't come in traps. The people show as Somebody until you tick Show spoilers.
- Release… makes room. The accessories go back to the bag. Players report that somebody from the story can't be recruited again after that.

# Unmapped Values

For experiments. Unmapped Values… on the Advanced page of the Misc tab lists the parts of the save that have no field of their own.

- Someone has an idea: the name is a lead that nobody has confirmed yet.
- Nobody knows: not even that.
- Greyed-out bits have a proper field elsewhere in the editor.

A wrong value can break the save, so try it on a copy.

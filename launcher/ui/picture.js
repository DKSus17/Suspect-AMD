// SPDX-License-Identifier: GPL-3.0-or-later
// What a picture mode does with the player's resolution, said where the mode is chosen and before it is applied: the
// launcher (settings/picture.rs) says which size there is and which one there will be.
'use strict';

const PICTURE_MODE = 'suspect.picture_mode';

/** The sizes the game has of its own, all 16:9 (`TITLE_SIZES` of the engine's `engine_map.rs`). */
const GAME_SIZES = [[3840, 2160], [2560, 1440], [1920, 1080], [1664, 936], [1280, 720]];

/**
 * A size of the output in pixels, "1920 × 1080", as the engine takes it (`output` of `engine_map.rs`): of the main
 * screen for "Same as the monitor", and with the ultrawide sizes off the largest of the game's that fits in it.
 */
function outputSize(word) {
  const screen = [S.view.monitors.find((m) => m.primary), S.boot.screen].find((m) => m?.width);
  const size = word === 'match_monitor' ? screen && [screen.width, screen.height] : word.split('x').map(Number);
  if (!size) return wordOf(optionById('display.resolution') || { id: 'display.resolution' }, word);
  const own = optionById('suspect.ultrawide')?.value !== 'off';
  return (own ? size : GAME_SIZES.find(([w, h]) => w <= size[0] && h <= size[1]) ?? GAME_SIZES.at(-1)).join(' × ');
}

/** [text, whether the size changes] of a mode; nothing for one that leaves it as it is and the player chose none. */
function modeSize(mode) {
  const size = S.view.picture_sizes?.find((s) => s.mode === mode);
  if (!size) return null;
  const [now, then] = [size.now, size.then].map(outputSize);
  if (now !== then) return [say('p_size', now, then), true];
  return size.kept ? [say('p_size_own', then), false] : null;
}

/** The same for every mode, those that say the same together: beside the list of all the options. */
function modeSizes() {
  const said = new Map();
  for (const { mode } of S.view.picture_sizes ?? []) {
    const [text, changes] = modeSize(mode) ?? [];
    if (text) said.set(text, [[...(said.get(text)?.[0] ?? []), say(`p_${mode}`)], changes]);
  }
  return [...said].map(([text, [modes, changes]]) => [`${modes.join(' · ')}. ${text}`, changes]);
}
//! The keyboard and mouse of `suspect.toml` in the words of the engine's `bindings.ini`, and back.
//!
//! The settings file names what the player does (`jump`, `reload`) and stays the only truth. The engine names the pad's
//! buttons (`X`, `B`). [`bindings_text`] says the file in the engine's words and [`take_change`] puts a change made in
//! the F10 menu back into the file. The engine refuses a text with a key it does not know, so only names it has are
//! written: its own parser reads this text in the tests of `gameinput/mnk.rs`.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::own;
use crate::toml::{UnifiedDoc, UnifiedValue, parse_tolerant_bool};

const CONTROLS: &str = "controls";
const KEYS: &str = "controls.bindings";
/// The `bindings_rev` from which the keys beside a named preset are the player's own; before it they were left over
/// from an older layout.
const REV: i64 = 2;
/// The key [`take_change`] takes for "everything back to its default".
pub const RESET: &str = "Reset";

/// Radians for each count of the mouse, and the mouse as a right stick, at `sensitivity = 1`.
const AIM: f64 = 0.0015;
const STICK: f64 = 0.135;

const MOUSE1: u8 = 0x01;
const MOUSE2: u8 = 0x02;
const MOUSE3: u8 = 0x04;
const MOUSE4: u8 = 0x05;
const MOUSE5: u8 = 0x06;

/// The names of the keys in the settings file, letters and digits aside, and their virtual keys. The first one of a key
/// is the one written.
pub const KEY_NAMES: &[(u8, &[&str])] = &[
    (MOUSE1, &["Mouse1", "LMB", "LeftMouse"]),
    (MOUSE2, &["Mouse2", "RMB", "RightMouse"]),
    (MOUSE3, &["Mouse3", "MMB"]),
    (MOUSE4, &["Mouse4", "XButton1"]),
    (MOUSE5, &["Mouse5", "XButton2"]),
    (0x20, &["Space", "Spacebar"]),
    (0x10, &["Shift"]),
    (0xA0, &["LShift", "Left_Shift", "LeftShift"]),
    (0xA1, &["RShift", "Right_Shift", "RightShift"]),
    (0x11, &["Ctrl", "Control"]),
    (0xA2, &["LCtrl", "LControl", "Left_Ctrl", "LeftCtrl"]),
    (0xA3, &["RCtrl", "RControl", "Right_Ctrl", "RightCtrl"]),
    (0x12, &["Alt", "Menu"]),
    (0xA4, &["LAlt", "LMenu", "Left_Alt", "LeftAlt"]),
    (0xA5, &["RAlt", "RMenu", "Right_Alt", "RightAlt"]),
    (0x09, &["Tab"]),
    (0x0D, &["Enter", "Return"]),
    (0x1B, &["Esc", "Escape"]),
    (0x08, &["Backspace", "Back"]),
    (0x26, &["Up", "Arrow_Up"]),
    (0x28, &["Down", "Arrow_Down"]),
    (0x25, &["Left", "Arrow_Left"]),
    (0x27, &["Right", "Arrow_Right"]),
    (0x14, &["CapsLock", "Caps"]),
    (0x2D, &["Insert", "Ins"]),
    (0x2E, &["Delete", "Del"]),
    (0x24, &["Home"]),
    (0x23, &["End"]),
    (0x21, &["PageUp", "PgUp"]),
    (0x22, &["PageDown", "PgDn"]),
    (0x70, &["F1"]),
    (0x71, &["F2"]),
    (0x72, &["F3"]),
    (0x73, &["F4"]),
    (0x74, &["F5"]),
    (0x75, &["F6"]),
    (0x76, &["F7"]),
    (0x77, &["F8"]),
    (0x78, &["F9"]),
    (0x79, &["F10"]),
    (0x7A, &["F11"]),
    (0x7B, &["F12"]),
    (0x60, &["Num0", "Numpad0"]),
    (0x61, &["Num1", "Numpad1"]),
    (0x62, &["Num2", "Numpad2"]),
    (0x63, &["Num3", "Numpad3"]),
    (0x64, &["Num4", "Numpad4"]),
    (0x65, &["Num5", "Numpad5"]),
    (0x66, &["Num6", "Numpad6"]),
    (0x67, &["Num7", "Numpad7"]),
    (0x68, &["Num8", "Numpad8"]),
    (0x69, &["Num9", "Numpad9"]),
    (0x6A, &["NumMultiply", "NumpadMultiply", "Num*"]),
    (0x6B, &["NumAdd", "NumpadAdd", "NumPlus", "Num+"]),
    (0x6D, &["NumSubtract", "NumpadSubtract", "NumMinus", "Num-"]),
    (0x6E, &["NumDecimal", "NumpadDecimal", "Num."]),
    (0x6F, &["NumDivide", "NumpadDivide", "Num/"]),
    (0xBD, &["Minus", "-"]),
    (0xBB, &["Equals", "Plus", "="]),
    (0xBC, &["Comma"]),
    (0xBE, &["Period", "Dot", "."]),
    (0xBF, &["Slash", "/"]),
    (0xBA, &["Semicolon"]),
    (0xDB, &["LBracket", "["]),
    (0xDD, &["RBracket", "]"]),
    (0xDC, &["Backslash", "\\"]),
    (0xC0, &["Grave", "Tilde", "`"]),
    (0xDE, &["Quote", "'"]),
];

/// The key a name of the settings file stands for.
pub fn key(name: &str) -> Option<u8> {
    let name = name.trim();
    if let [only] = name.as_bytes()
        && only.is_ascii_alphanumeric()
    {
        return Some(only.to_ascii_uppercase());
    }
    let hex = name.strip_prefix("0x").or_else(|| name.strip_prefix("0X"));
    if let Some(vk) = hex.and_then(|digits| u8::from_str_radix(digits, 16).ok()) {
        return Some(vk);
    }
    KEY_NAMES.iter().find(|(_, names)| names.iter().any(|n| n.eq_ignore_ascii_case(name))).map(|(vk, _)| *vk)
}

/// The name the settings file has for a key.
fn name(vk: u8) -> String {
    if vk.is_ascii_uppercase() || vk.is_ascii_digit() {
        return char::from(vk).into();
    }
    KEY_NAMES.iter().find(|(k, _)| *k == vk).map_or_else(|| format!("0x{vk:02X}"), |(_, names)| names[0].into())
}

/// The name the engine has for a key: it knows the operators of the number pad by their numbers only.
fn name_there(vk: u8) -> String {
    if (0x6A..=0x6F).contains(&vk) { format!("0x{vk:02X}") } else { name(vk) }
}

/// Whether the engine can have the key: 0x0E and 0x0F are the turns of the wheel there.
fn usable(vk: u8) -> bool {
    !matches!(vk, 0 | 0x0E | 0x0F | 0xFF)
}

fn is_mouse(vk: u8) -> bool {
    matches!(vk, MOUSE1 | MOUSE2 | MOUSE3 | MOUSE4 | MOUSE5)
}

/// Shift, Ctrl and Alt for the ones of either side.
fn either_side(vk: u8) -> u8 {
    match vk {
        0xA0 | 0xA1 => 0x10,
        0xA2 | 0xA3 => 0x11,
        0xA4 | 0xA5 => 0x12,
        other => other,
    }
}

/// Whether pressing one key can be pressing the other.
fn meet(a: u8, b: u8) -> bool {
    a == b || (either_side(a) == either_side(b) && (a == either_side(a) || b == either_side(b)))
}

/// The keys of a list, each once; names that are no key are passed over.
fn keys_in(text: &str) -> Vec<u8> {
    let mut keys = Vec::new();
    for vk in text.split(',').filter_map(key) {
        if !keys.contains(&vk) {
            keys.push(vk);
        }
    }
    keys
}

/// A list of the settings file.
fn list(keys: &[u8]) -> String {
    if keys.is_empty() { NONE.into() } else { keys.iter().map(|&vk| name(vk)).collect::<Vec<_>>().join(", ") }
}

const NONE: &str = "none";

fn unbound(text: &str) -> bool {
    text.trim().eq_ignore_ascii_case(NONE) || text.trim().eq_ignore_ascii_case("unbound")
}

/// Something the settings file gives keys to.
struct Action {
    name: &'static str,
    aliases: &'static [&'static str],
    /// The game's names for it. Their keys go beside the ones of the names above.
    game: &'static [&'static str],
    /// The line of `bindings.ini` it is; `None` for what the engine does not do.
    line: Option<&'static str>,
    default: &'static str,
}

const fn action(
    name: &'static str,
    line: &'static str,
    default: &'static str,
    aliases: &'static [&'static str],
    game: &'static [&'static str],
) -> Action {
    Action { name, aliases, game, line: Some(line), default }
}

const fn gone(
    name: &'static str,
    default: &'static str,
    aliases: &'static [&'static str],
    game: &'static [&'static str],
) -> Action {
    Action { name, aliases, game, line: None, default }
}

/// In the order their keys go on a line. The first action of a line is the one a change of the line goes to.
const ACTIONS: &[Action] = &[
    action("move_up", "MoveUp", "W", &["moveup"], &["input_move_up_only"]),
    action("move_down", "MoveDown", "S", &["movedown"], &["input_move_down_only"]),
    action("move_left", "MoveLeft", "A", &["moveleft"], &["input_move_left_only"]),
    action("move_right", "MoveRight", "D", &["moveright"], &["input_move_right_only"]),
    action("shoot_key", "RT", "X", &["rt"], &["input_attack", "input_attack2"]),
    action("aim_key", "LT", "Z", &["lt"], &["input_aim"]),
    action("sprint", "A", "Shift", &["a"], &["input_sprint"]),
    action("confirm", "A", "Enter", &[], &[]),
    action("reload", "B", "R", &["b"], &["input_reload"]),
    action("cancel", "B", "Backspace", &[], &[]),
    action("jump", "X", "Space", &["x"], &["input_jump"]),
    action(
        "melee",
        "X",
        NONE,
        &[],
        &["input_melee_attack_light", "input_melee_attack_heavy", "input_melee_attack_alternate"],
    ),
    action("enter_vehicle", "Y", "F", &["y"], &["input_enter", "input_veh_exit"]),
    action("weapon_wheel", "LB", "Tab", &["lb"], &["input_select_weapon"]),
    action("cover", "RB", "Q", &["rb"], &["input_cover"]),
    action("crouch", "LS", "Ctrl", &["ls", "walkrunsprint", "walk_run_sprint"], &["input_duck"]),
    action("look_behind", "RS", "C", &["rs"], &["input_look_behind"]),
    action("menu", "Menu", "Esc", &["start"], &["input_frontend_pause", "input_frontend_pause_alternate"]),
    action("pause", "Menu", "P", &[], &[]),
    action("map", "Menu", "M", &[], &[]),
    action(
        "view",
        "View",
        "V",
        &["back", "select"],
        &["input_next_camera", "input_switch_camera", "input_veh_cin_cam"],
    ),
    action("dpad_up", "DpadUp", "Up", &["dpadup"], &["input_phone"]),
    action("dpad_down", "DpadDown", "Down", &["dpaddown"], &["input_character_wheel"]),
    action("dpad_left", "DpadLeft", "Left", &["dpadleft"], &[]),
    action("interact", "DpadRight", "E", &[], &["input_interact", "input_context"]),
    action("dpad_right", "DpadRight", "Right", &["dpadright"], &["input_detonate"]),
    action("focus", "Focus", "CapsLock", &[], &["input_special_ability", "input_special_ability_secondary"]),
    action("handbrake", "Handbrake", "Space", &[], &["input_veh_handbrake"]),
    action("flight_yaw_left", "AircraftYawLeft", NONE, &[], &[]),
    action("flight_yaw_right", "AircraftYawRight", NONE, &[], &[]),
    action("right_stick_mouse", "RightStickMouse", "Alt", &["rightstickmouse"], &[]),
    action("headlights", "Headlights", NONE, &[], &["input_veh_headlight_next"]),
    gone("walk", NONE, &[], &[]),
    gone("partial_trigger", "N", &["half_trigger", "halftrigger"], &[]),
    gone("horn", NONE, &[], &["input_veh_horn"]),
    gone("radio_wheel", NONE, &[], &["input_veh_radio_wheel"]),
    // The keys of `move_up` and `move_down` when nothing else is said.
    gone(
        "vehicle_throttle",
        NONE,
        &["input_veh_accelerate", "input_veh_car_accelerate"],
        &["input_veh_boat_accelerate", "input_veh_oar_driven_boat_accelerate", "input_veh_undock_from_accelerate"],
    ),
    gone(
        "vehicle_brake",
        NONE,
        &["input_veh_brake", "input_veh_car_brake"],
        &["input_veh_boat_brake", "input_veh_undock_from_reverse"],
    ),
    gone("left_stick_drag", NONE, &[], &[]),
    gone("right_stick_drag", NONE, &[], &[]),
    gone("flight_throttle_up", NONE, &[], &[]),
    gone("flight_throttle_down", NONE, &[], &[]),
    gone("flight_pitch_down", NONE, &[], &[]),
    gone("flight_pitch_up", NONE, &[], &[]),
    gone("flight_roll_left", NONE, &[], &[]),
    gone("flight_roll_right", NONE, &[], &[]),
    gone("flight_fire", NONE, &[], &[]),
    gone("flight_gear", NONE, &[], &[]),
];

/// The pad's buttons on `bindings.ini`.
const BUTTONS: &[&str] =
    &["A", "B", "X", "Y", "LB", "RB", "LS", "RS", "Menu", "View", "DpadUp", "DpadDown", "DpadLeft", "DpadRight"];
/// The lines with room for one key.
const ONE_KEY: &[&str] = &[
    "MoveUp",
    "MoveDown",
    "MoveLeft",
    "MoveRight",
    "RT",
    "LT",
    "Handbrake",
    "AircraftYawLeft",
    "AircraftYawRight",
    "RightStickMouse",
    "Headlights",
];
/// Actions of the wheel alone, and the ones on foot that a vehicle has too: the handbrake leaves them its key, the
/// second ones only Space.
const AT_THE_WHEEL: &[&str] = &["horn", "radio_wheel", "headlights", "vehicle_throttle", "vehicle_brake"];
const ON_FOOT_AND_AT_THE_WHEEL: &[&str] = &[
    "interact",
    "enter_vehicle",
    "look_behind",
    "weapon_wheel",
    "cover",
    "reload",
    "crouch",
    "view",
    "dpad_up",
    "dpad_down",
    "dpad_left",
    "dpad_right",
];

/// The keys the two PC layouts have in common.
const PC_KEYS: &[(&str, &str)] = &[
    ("move_up", "W"),
    ("move_down", "S"),
    ("move_left", "A"),
    ("move_right", "D"),
    ("walk", "G"),
    ("sprint", "Space"),
    ("crouch", "Shift"),
    ("interact", NONE),
    ("weapon_wheel", "Tab"),
    ("cover", "Q"),
    ("look_behind", "C"),
    ("focus", "CapsLock"),
    ("confirm", "Enter"),
    ("cancel", "Backspace"),
    ("view", "V, M"),
    ("menu", "Esc"),
    ("pause", "P"),
    ("map", NONE),
    ("dpad_up", "Up, T"),
    ("dpad_down", "Down"),
    ("dpad_left", "Left"),
    ("dpad_right", "Right"),
    ("aim_key", "Z"),
    ("shoot_key", "X"),
    ("handbrake", "Space"),
    ("horn", "G"),
    ("radio_wheel", "Q"),
    ("headlights", "H"),
    ("left_stick_drag", "Mouse4"),
    ("right_stick_drag", "Mouse5"),
    ("flight_throttle_up", "NumAdd"),
    ("flight_throttle_down", "NumSubtract"),
    ("flight_yaw_left", "Q, Num7"),
    ("flight_yaw_right", "E, Num9"),
    ("flight_pitch_down", "W, Num8"),
    ("flight_pitch_up", "S, Num5"),
    ("flight_roll_left", "A, Num4"),
    ("flight_roll_right", "D, Num6"),
    ("flight_fire", "Space, Num0"),
    ("flight_gear", "G"),
];
const VODKA_KEYS: &[(&str, &str)] = &[
    ("jump", "E"),
    ("reload", "Ctrl, Backspace"),
    ("enter_vehicle", "F"),
    ("partial_trigger", "Alt"),
    ("right_stick_mouse", NONE),
];
const CLASSIC_KEYS: &[(&str, &str)] =
    &[("jump", CLASSIC_JUMP), ("reload", "Ctrl"), ("enter_vehicle", "F, E"), ("right_stick_mouse", "Alt")];
const CLASSIC_JUMP: &str = "R, Mouse3, B";
/// The keys of [`CLASSIC_JUMP`] in files from before it had one to reload.
const CLASSIC_JUMP_BEFORE: [u8; 2] = [MOUSE3, b'B'];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Preset {
    Default,
    Classic,
    Vodka,
    Custom,
}

impl Preset {
    /// The layout the file names.
    fn of(doc: &UnifiedDoc) -> Option<Self> {
        Some(match doc.get(CONTROLS, "preset")?.as_str()?.trim().to_ascii_lowercase().as_str() {
            "default" | "modern" => Self::Default,
            "classic" => Self::Classic,
            "vodka" => Self::Vodka,
            "custom" => Self::Custom,
            _ => return None,
        })
    }

    fn keys(self) -> impl Iterator<Item = &'static (&'static str, &'static str)> {
        let (shared, own) = match self {
            Self::Classic => (PC_KEYS, CLASSIC_KEYS),
            Self::Vodka => (PC_KEYS, VODKA_KEYS),
            Self::Default | Self::Custom => (&[][..], &[][..]),
        };
        shared.iter().chain(own)
    }
}

/// What the file says for each action, by the action's name.
struct Layout(BTreeMap<&'static str, String>);

impl Layout {
    /// The player's keys and, for the actions they leave out, the ones of the preset.
    fn of(doc: &UnifiedDoc) -> Self {
        let preset = Preset::of(doc);
        let rev = doc
            .get(CONTROLS, "bindings_rev")
            .and_then(UnifiedValue::scalar_text)
            .and_then(|rev| rev.trim().parse::<i64>().ok());
        let stale = preset.is_some_and(|preset| preset != Preset::Custom) && rev.unwrap_or(0) < REV;
        let mut layout = if stale { Self(BTreeMap::new()) } else { Self::own(doc) };
        for &(name, keys) in preset.into_iter().flat_map(Preset::keys) {
            layout.0.entry(name).or_insert_with(|| keys.into());
        }
        if preset == Some(Preset::Classic) && layout.keys("jump") == CLASSIC_JUMP_BEFORE {
            layout.0.insert("jump", CLASSIC_JUMP.into());
        }
        layout
    }

    /// `[controls.bindings]`: an action's own name goes before its other ones.
    fn own(doc: &UnifiedDoc) -> Self {
        let rows: Vec<(String, String)> = doc
            .section(KEYS)
            .filter_map(|(name, value)| Some((name.trim().to_ascii_lowercase(), clean(&value.scalar_text()?)?)))
            .collect();
        let mut keys = BTreeMap::new();
        for (name, text) in &rows {
            if let Some(action) = ACTIONS.iter().find(|a| a.aliases.contains(&name.as_str())) {
                keys.insert(action.name, text.clone());
            }
        }
        for (name, text) in &rows {
            if let Some(action) = ACTIONS.iter().find(|a| a.name == name) {
                keys.insert(action.name, text.clone());
            }
        }
        for (name, text) in &rows {
            let Some(action) = ACTIONS.iter().find(|a| a.game.contains(&name.as_str())) else { continue };
            let has_key = !keys_in(text).is_empty();
            if !has_key && !unbound(text) {
                continue;
            }
            match keys.get_mut(action.name) {
                None => {
                    keys.insert(action.name, text.clone());
                }
                Some(now) if has_key && !action.has_one_key() => {
                    *now = if unbound(now) { text.clone() } else { format!("{now}, {text}") };
                }
                Some(_) => {}
            }
        }
        Self(keys)
    }

    /// The keys of an action. A text without any key it knows leaves the default.
    fn keys(&self, name: &str) -> Vec<u8> {
        let text = self.0.get(name).map_or("", String::as_str);
        if unbound(text) {
            return Vec::new();
        }
        let keys = keys_in(text);
        if keys.is_empty() { self.default_keys(name) } else { keys }
    }

    fn default_keys(&self, name: &str) -> Vec<u8> {
        match name {
            "vehicle_throttle" => self.keys("move_up"),
            "vehicle_brake" => self.keys("move_down"),
            _ => ACTIONS.iter().find(|a| a.name == name).map_or_else(Vec::new, |a| keys_in(a.default)),
        }
    }

    /// Writes it whole as the player's own keys, in the names of the actions.
    fn save(&self, doc: &mut UnifiedDoc) -> bool {
        let old: Vec<String> = doc.section(KEYS).map(|(name, _)| name.to_owned()).collect();
        for name in old {
            let lower = name.trim().to_ascii_lowercase();
            if ACTIONS
                .iter()
                .any(|a| a.name == lower || a.aliases.contains(&lower.as_str()) || a.game.contains(&lower.as_str()))
            {
                doc.remove(KEYS, &name);
            }
        }
        // Each of them, also after one with no place.
        let kept = self.0.iter().filter(|(name, keys)| doc.put(KEYS, name, keys.as_str())).count();
        kept == self.0.len()
            && doc.put(CONTROLS, "preset", "custom")
            && doc.put(CONTROLS, "bindings_rev", UnifiedValue::Int(REV))
    }
}

impl Action {
    fn has_one_key(&self) -> bool {
        self.line.is_some_and(|line| ONE_KEY.contains(&line))
    }
}

/// A row's text without its remark, its `@` and a "none" beside other keys; `None` when nothing is left.
fn clean(text: &str) -> Option<String> {
    let text = text.split([';', '#', '@']).next().unwrap_or("");
    let parts: Vec<&str> = text.split(',').map(str::trim).filter(|part| !part.is_empty()).collect();
    let keys: Vec<&str> = parts.iter().copied().filter(|part| !unbound(part)).collect();
    match (parts.is_empty(), keys.is_empty()) {
        (true, _) => None,
        (false, true) => Some(NONE.into()),
        _ => Some(keys.join(", ")),
    }
}

/// A number or switch that the file can also have among the keys, by these names.
fn among_keys(doc: &UnifiedDoc, names: &[&str]) -> Option<String> {
    let (_, value) = doc.section(KEYS).find(|(name, _)| names.iter().any(|n| n.eq_ignore_ascii_case(name.trim())))?;
    Some(value.scalar_text()?.split([';', '#']).next().unwrap_or("").trim().to_owned())
}

/// A switch of `[controls]`, else the one among the keys.
fn switch(doc: &UnifiedDoc, key: &str, others: &[&str], default: bool) -> bool {
    let main = doc.get(CONTROLS, key).and_then(UnifiedValue::as_bool);
    main.or_else(|| parse_tolerant_bool(&among_keys(doc, others)?)).unwrap_or(default)
}

fn sensitivity(doc: &UnifiedDoc) -> f64 {
    let main = doc.get(CONTROLS, "sensitivity").and_then(UnifiedValue::scalar_text);
    main.or_else(|| among_keys(doc, &["sensitivity"]))
        .or_else(|| among_keys(doc, &["mouse_sensitivity"]))
        .and_then(|text| text.trim().parse::<f64>().ok())
        .filter(|sens| sens.is_finite() && *sens >= 0.01)
        .unwrap_or(1.0)
}

fn auto_center(doc: &UnifiedDoc) -> &'static str {
    let main = doc.get(CONTROLS, "vehicle_auto_center").and_then(UnifiedValue::scalar_text);
    let word =
        main.or_else(|| among_keys(doc, &["vehicle_auto_center"])).unwrap_or_default().trim().to_ascii_lowercase();
    match word.as_str() {
        "auto" | "delay" | "pc" => "auto",
        word => {
            if parse_tolerant_bool(word) == Some(false) {
                "off"
            } else {
                "on"
            }
        }
    }
}

fn keyboard_driving(doc: &UnifiedDoc) -> bool {
    switch(doc, "keyboard_driving", &["keyboard_driving"], false)
}

fn wheel_invert(doc: &UnifiedDoc) -> bool {
    switch(doc, "wheel_invert", &["wheel_invert"], false)
}

/// The switches with a line of their own, and their keys in `[controls]`.
const SWITCHES: &[(&str, &str)] = &[
    ("InvertY", "invert_y"),
    ("KeyboardDriving", "keyboard_driving"),
    ("NativeAim", "native_aim"),
    ("MenuMouse", "menu_mouse"),
];
/// The styles of prompts the engine has.
const PROMPTS: &[&str] = &["auto", "keys", "xbox", "playstation"];
/// The lines with the keys of the native actions, and their options.
const NATIVE_KEYS: &[(&str, &str)] = &[
    ("QuickThrow", "native_throw_key"),
    ("SwitchShoulder", "native_shoulder_key"),
    ("Dive", "native_dive_key"),
    ("VehicleAim", "native_vehicle_aim_key"),
];

fn own_word(doc: &UnifiedDoc, key: &str) -> &'static str {
    own::find(key).map_or("off", |def| def.read(doc))
}

fn own_key(doc: &UnifiedDoc, key: &str) -> u8 {
    own::find(key).and_then(|def| def.number(def.read(doc))).unwrap_or(0.0) as u8
}

fn native_actions(doc: &UnifiedDoc) -> bool {
    own_word(doc, "native_actions") == "on"
}

/// The engine has the headlights among its native actions. With those off and a key for the headlights they are on
/// there with nothing else in them.
fn headlights_alone(doc: &UnifiedDoc, layout: &Layout) -> bool {
    !native_actions(doc) && !layout.keys("headlights").is_empty()
}

/// The lines of `bindings.ini` with keys.
struct Lines(Vec<(&'static str, Vec<u8>)>);

impl Lines {
    fn of(doc: &UnifiedDoc, layout: &Layout) -> Self {
        let mut lines = Self(Vec::new());
        for action in ACTIONS {
            let Some(line) = action.line else { continue };
            let most = if action.has_one_key() { 1 } else { usize::MAX };
            let keys: Vec<u8> = layout.keys(action.name).into_iter().filter(|&vk| usable(vk)).take(most).collect();
            lines.add(line, &keys);
        }
        lines.leave_the_handbrake_key(layout);
        // The number row is the d-pad where no button has it.
        for (vk, line) in [(b'1', "DpadUp"), (b'2', "DpadDown"), (b'3', "DpadLeft"), (b'4', "DpadRight")] {
            if !lines.uses(BUTTONS, vk) {
                lines.add(line, &[vk]);
            }
        }
        // The mouse shoots and aims beside the keys, not beside another of its buttons.
        for (vk, line) in [(MOUSE1, "RT"), (MOUSE2, "LT")] {
            let keys = lines.on(line);
            if !keys.iter().copied().any(is_mouse) {
                keys.insert(0, vk);
            }
        }
        // Its other buttons have a use when nothing else has them.
        for (vk, line) in [(MOUSE3, "RS"), (MOUSE4, "LB"), (MOUSE5, "RB")] {
            let claimed = lines.uses(BUTTONS, vk)
                || lines.uses(&["RT", "LT", "Focus", "RightStickMouse"], vk)
                || ["walk", "left_stick_drag", "right_stick_drag"].iter().any(|name| layout.keys(name).contains(&vk));
            if !claimed {
                lines.add(line, &[vk]);
            }
        }
        lines.add_native(doc, layout);
        lines
    }

    fn on(&mut self, line: &'static str) -> &mut Vec<u8> {
        let at = self.0.iter().position(|(name, _)| *name == line).unwrap_or_else(|| {
            self.0.push((line, Vec::new()));
            self.0.len() - 1
        });
        &mut self.0[at].1
    }

    fn add(&mut self, line: &'static str, keys: &[u8]) {
        let now = self.on(line);
        for &vk in keys {
            if !now.contains(&vk) {
                now.push(vk);
            }
        }
    }

    /// Whether one of these lines has the key.
    fn uses(&self, lines: &[&str], vk: u8) -> bool {
        self.0.iter().any(|(line, keys)| lines.contains(line) && keys.iter().any(|&k| meet(k, vk)))
    }

    /// An action of the vehicle that has the handbrake's key keeps it.
    fn leave_the_handbrake_key(&mut self, layout: &Layout) {
        let Some(&handbrake) = self.on("Handbrake").first() else { return };
        let handbrake = either_side(handbrake);
        let has_it = |name: &&str| {
            layout.0.contains_key(*name) && layout.keys(name).into_iter().any(|vk| either_side(vk) == handbrake)
        };
        if AT_THE_WHEEL.iter().any(has_it) || (handbrake == 0x20 && ON_FOOT_AND_AT_THE_WHEEL.iter().any(has_it)) {
            self.on("Handbrake").clear();
        }
    }

    /// The native actions, with the keys the lines before leave free.
    fn add_native(&mut self, doc: &UnifiedDoc, layout: &Layout) {
        let others = !headlights_alone(doc, layout);
        for &(line, option) in NATIVE_KEYS {
            let vk = own_key(doc, option);
            let taken = match (line, vk) {
                // The right button only aims on foot.
                ("VehicleAim", MOUSE2) => self.0.iter().any(|(line, keys)| *line != "LT" && keys.contains(&vk)),
                // Shift and Ctrl lean at the wheel.
                ("VehicleAim", 0x10 | 0x11) => true,
                _ => {
                    is_mouse(vk)
                        || b"IJKL".contains(&vk)
                        || self.0.iter().any(|(_, keys)| keys.iter().any(|&k| meet(k, vk)))
                }
            };
            let keys = if others && vk != 0 && !taken { vec![vk] } else { Vec::new() };
            self.0.push((line, keys));
        }
    }
}

/// The `bindings.ini` with which the engine does what the settings file says. Every line is written, whatever the
/// engine's own default is.
pub fn bindings_text(doc: &UnifiedDoc) -> String {
    let layout = Layout::of(doc);
    let on_off = |on: bool| if on { "1" } else { "0" }.to_owned();
    let mut rows: Vec<(&str, String)> = vec![("Enabled", on_off(switch(doc, "kbm_enabled", &["enabled"], true)))];
    let sensitivity = sensitivity(doc);
    rows.push(("Sensitivity", format!("{:.6}", STICK * sensitivity)));
    rows.push(("AimSensitivity", format!("{:.6}", AIM * sensitivity)));
    rows.push(("InvertY", on_off(switch(doc, "invert_y", &["invert_y", "inverty"], false))));
    rows.push(("NativeAim", on_off(switch(doc, "native_aim", &[], true))));
    rows.push(("MenuMouse", on_off(switch(doc, "menu_mouse", &[], true))));
    let prompts = doc.get(CONTROLS, "prompts").and_then(UnifiedValue::as_str).unwrap_or("").trim();
    let prompts = PROMPTS.iter().find(|word| word.eq_ignore_ascii_case(prompts)).unwrap_or(&PROMPTS[0]);
    rows.push(("Prompts", (*prompts).into()));
    rows.push(("KeyboardDriving", on_off(keyboard_driving(doc))));
    rows.push(("VehicleAutoCenter", auto_center(doc).into()));
    let alone = headlights_alone(doc, &layout);
    rows.push(("NativeActions", on_off(native_actions(doc) || alone)));
    rows.push(("WheelWeaponSwitch", on_off(own_word(doc, "native_wheel") == "on" && !alone)));
    // The engine's own way to sprint: here that is the button of `sprint`.
    rows.push(("Sprint", NONE.into()));
    rows.push(("SprintMode", "tap".into()));
    for (line, look) in [("LookUp", "I"), ("LookDown", "K"), ("LookLeft", "J"), ("LookRight", "L")] {
        rows.push((line, look.into()));
    }
    let (up, down) = if wheel_invert(doc) { ("DpadRight", "DpadLeft") } else { ("DpadLeft", "DpadRight") };
    for (line, keys) in Lines::of(doc, &layout).0 {
        let mut names: Vec<String> = keys.iter().map(|&vk| name_there(vk)).collect();
        names.extend((line == up).then(|| "WheelUp".into()));
        names.extend((line == down).then(|| "WheelDown".into()));
        rows.push((line, if names.is_empty() { NONE.into() } else { names.join(", ") }));
    }
    rows.iter().fold(String::new(), |mut text, (line, value)| {
        let _ = writeln!(text, "{line} = {value}");
        text
    })
}

/// The engine's own ways to move the stick and to sprint: [`bindings_text`] says them itself, so a change of one would
/// last until the game closes. The F10 menu leaves their rows out.
pub const NOT_KEPT: &[&str] = &["Sensitivity", "Sprint", "SprintMode", "LookUp", "LookDown", "LookLeft", "LookRight"];

/// Puts a line changed in the F10 menu into the settings file, in the file's own names. `false`, with the file as it
/// was, for one that has no place there.
///
/// A change of a key makes the layout the player's own: the whole of it is written, as the preset's keys would go.
pub fn take_change(doc: &mut UnifiedDoc, key: &str, value: &str) -> bool {
    let is = |line: &str| line.eq_ignore_ascii_case(key.trim());
    let value = value.trim();
    if is(RESET) {
        reset(doc);
        return true;
    }
    if let Some((_, to)) = SWITCHES.iter().find(|(line, _)| is(line)) {
        return parse_tolerant_bool(value).is_some_and(|on| doc.put(CONTROLS, to, UnifiedValue::Bool(on)));
    }
    if is("AimSensitivity") {
        let radians = value.parse::<f64>().ok().filter(|radians| radians.is_finite() && *radians > 0.0);
        let Some(radians) = radians else { return false };
        return doc.put(CONTROLS, "sensitivity", UnifiedValue::Float((radians / AIM * 1e4).round().max(100.0) / 1e4));
    }
    if is("VehicleAutoCenter") {
        let word = match (value.eq_ignore_ascii_case("auto"), parse_tolerant_bool(value)) {
            (true, _) => "auto",
            (_, Some(true)) => "1",
            (_, Some(false)) => "0",
            _ => return false,
        };
        return doc.put(CONTROLS, "vehicle_auto_center", word);
    }
    if is("Prompts") {
        let word = PROMPTS.iter().find(|word| word.eq_ignore_ascii_case(value));
        return word.is_some_and(|word| doc.put(CONTROLS, "prompts", *word));
    }
    if is("NativeActions") {
        let Some(on) = parse_tolerant_bool(value) else { return false };
        if headlights_alone(doc, &Layout::of(doc)) {
            // They are on for the headlights, and are again at the next start.
            return on;
        }
        return doc.put(own::SECTION, "native_actions", if on { "on" } else { "off" });
    }
    if is("WheelWeaponSwitch") {
        return parse_tolerant_bool(value)
            .is_some_and(|on| set_native(doc, "native_wheel", if on { "on" } else { "off" }));
    }
    if let Some((_, option)) = NATIVE_KEYS.iter().find(|(line, _)| is(line)) {
        let vk = if unbound(value) { Some(0) } else { keys_in(value).first().map(|&vk| either_side(vk)) };
        let words = own::find(option).map(|def| def.kind);
        let Some(crate::registry::Kind::Enum(words)) = words else { return false };
        let word = vk.and_then(|vk| words.iter().find(|word| word.value == f64::from(vk)));
        return word.is_some_and(|word| set_native(doc, option, word.text));
    }
    take_keys(doc, key.trim(), value)
}

/// Sets an option of the native actions. If they were on for the headlights alone, the others stay without use.
fn set_native(doc: &mut UnifiedDoc, option: &str, word: &str) -> bool {
    let was = doc.clone();
    if headlights_alone(doc, &Layout::of(doc)) && !matches!(word, NONE | "off") {
        doc.set(own::SECTION, "native_actions", "on");
        doc.set(own::SECTION, "native_wheel", "off");
        for (_, other) in NATIVE_KEYS {
            doc.set(own::SECTION, other, NONE);
        }
    }
    let kept = doc.put(own::SECTION, option, word);
    if !kept {
        *doc = was;
    }
    kept
}

fn take_keys(doc: &mut UnifiedDoc, line: &str, value: &str) -> bool {
    let mut actions = ACTIONS.iter().filter(|a| a.line.is_some_and(|l| l.eq_ignore_ascii_case(line)));
    let Some(first) = actions.next() else { return false };
    let mut keys = keys_in(value);
    keys.retain(|&vk| usable(vk));
    if keys.is_empty() && !unbound(value) {
        return false;
    }
    if first.has_one_key() && keys.len() > 1 {
        // The mouse's own button of a trigger comes by itself beside a key.
        let by_itself = match first.name {
            "shoot_key" => MOUSE1,
            "aim_key" => MOUSE2,
            _ => 0,
        };
        let main = keys.iter().copied().find(|&vk| vk != by_itself).unwrap_or(keys[0]);
        keys = vec![main];
    }
    let mut layout = Layout::of(doc);
    layout.0.insert(first.name, list(&keys));
    for other in actions {
        if !layout.keys(other.name).is_empty() {
            layout.0.insert(other.name, NONE.into());
        }
    }
    let mut changed = doc.clone();
    let kept = layout.save(&mut changed);
    if kept {
        *doc = changed;
    }
    kept
}

/// Everything the F10 menu's page has, back to its default. Whether the keyboard and mouse play at all stays.
fn reset(doc: &mut UnifiedDoc) {
    let rows: Vec<String> = doc.section(KEYS).map(|(name, _)| name.to_owned()).collect();
    for name in rows {
        doc.remove(KEYS, &name);
    }
    doc.remove_empty_section(KEYS);
    for key in [
        "preset",
        "bindings_rev",
        "sensitivity",
        "wheel_invert",
        "vehicle_auto_center",
        "shift_sprint_toggle",
        "prompts",
    ]
    .into_iter()
    .chain(SWITCHES.iter().map(|(_, key)| *key))
    {
        doc.remove(CONTROLS, key);
    }
    for key in ["native_actions", "native_wheel"].into_iter().chain(NATIVE_KEYS.iter().map(|(_, key)| *key)) {
        doc.remove(own::SECTION, key);
    }
}

macro_rules! not_there {
    ($($section:literal $key:literal,)*) => {
        /// `(section, key)` of the options of the keyboard and mouse that the engine has nothing for: not to be offered.
        pub const NOT_THERE: &[(&str, &str)] = &[$(($section, $key)),*];
        const NOT_THERE_IDS: &[&str] = &[$(concat!($section, ".", $key)),*];
    };
}

not_there! {
    // The keyboard and mouse always play beside the pad.
    "controls" "mixed_input",
    "controls" "shift_sprint_toggle",
    "controls.bindings" "walk",
    "controls.bindings" "partial_trigger",
    "controls.bindings" "horn",
    "controls.bindings" "radio_wheel",
    // W and S, or what walks, are the pedals.
    "controls.bindings" "vehicle_throttle",
    "controls.bindings" "vehicle_brake",
    "controls.bindings" "left_stick_drag",
    "controls.bindings" "right_stick_drag",
    // The pilot has the keys on foot and two to turn.
    "controls.bindings" "flight_throttle_up",
    "controls.bindings" "flight_throttle_down",
    "controls.bindings" "flight_pitch_down",
    "controls.bindings" "flight_pitch_up",
    "controls.bindings" "flight_roll_left",
    "controls.bindings" "flight_roll_right",
    "controls.bindings" "flight_fire",
    "controls.bindings" "flight_gear",
    // Numbers and switches written by hand among the keys.
    "controls.bindings" "lmb_melee",
    "controls.bindings" "ads_sensitivity",
    "controls.bindings" "walk_scale",
    "controls.bindings" "flight_mouse",
    "controls.bindings" "stick_drag_range",
    "controls.bindings" "partial_trigger_level",
}

/// What the file sets apart from the default and the engine cannot do, as `section.key`.
pub fn lost(doc: &UnifiedDoc) -> Vec<&'static str> {
    let layout = Layout::of(doc);
    let ids = NOT_THERE.iter().zip(NOT_THERE_IDS);
    let mut lost: Vec<&str> = ids.filter(|((_, key), _)| is_set(doc, &layout, key)).map(|(_, id)| *id).collect();
    if doc
        .get(CONTROLS, "prompts")
        .and_then(UnifiedValue::as_str)
        .is_some_and(|word| word.trim().eq_ignore_ascii_case("steam"))
    {
        lost.push("controls.prompts");
    }
    // The engine's change of weapon does not turn round.
    if wheel_invert(doc) && native_actions(doc) && own_word(doc, "native_wheel") == "on" {
        lost.push("controls.wheel_invert");
    }
    // It looks at the seat only with keyboard driving.
    if !keyboard_driving(doc) {
        let turns = [
            ("flight_yaw_left", "controls.bindings.flight_yaw_left"),
            ("flight_yaw_right", "controls.bindings.flight_yaw_right"),
        ];
        lost.extend(turns.iter().filter(|(name, _)| !layout.keys(name).is_empty()).map(|(_, id)| *id));
    }
    lost
}

/// What [`lost`] says of the rows the file itself has, for a line to the player. The keys that only come with the name
/// of a layout are not theirs, and those that turn an aircraft are there as soon as the keyboard drives.
pub fn lost_rows(doc: &UnifiedDoc) -> Vec<&'static str> {
    let mut rows = lost(doc);
    rows.retain(|id| {
        let key = id.rsplit('.').next().unwrap_or(id);
        let action = ACTIONS.iter().find(|a| a.name == key);
        let is = |name: &str| {
            let name = name.trim().to_ascii_lowercase();
            name == key || action.is_some_and(|a| a.aliases.contains(&name.as_str()) || a.game.contains(&name.as_str()))
        };
        action.is_none_or(|a| a.line.is_none())
            && (doc.get(CONTROLS, key).is_some() || doc.section(KEYS).any(|(name, _)| is(name)))
    });
    rows
}

/// Whether an option of [`NOT_THERE`] asks for something else than its default.
fn is_set(doc: &UnifiedDoc, layout: &Layout, key: &str) -> bool {
    let number =
        |default: f64| among_keys(doc, &[key]).and_then(|text| text.parse::<f64>().ok()).is_some_and(|n| n != default);
    match key {
        "mixed_input" => !switch(doc, key, &[], true),
        "shift_sprint_toggle" => switch(doc, key, &[key], Preset::of(doc) == Some(Preset::Vodka)),
        "lmb_melee" | "flight_mouse" => among_keys(doc, &[key]).as_deref().and_then(parse_tolerant_bool) == Some(true),
        "ads_sensitivity" => number(1.0),
        "walk_scale" => number(0.4),
        "stick_drag_range" => number(400.0),
        "partial_trigger_level" => number(0.5),
        _ => {
            let keys = layout.keys(key);
            // Up, down and to the sides, the keys that walk also fly.
            let walks = match key {
                "flight_pitch_down" => "move_up",
                "flight_pitch_up" => "move_down",
                "flight_roll_left" => "move_left",
                "flight_roll_right" => "move_right",
                _ => "",
            };
            !keys.is_empty() && keys != layout.default_keys(key) && keys.first() != layout.keys(walks).first()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line of the text for a file.
    fn line(file: &str, line: &str) -> String {
        line_of(&UnifiedDoc::parse(file), line)
    }

    fn line_of(doc: &UnifiedDoc, line: &str) -> String {
        let text = bindings_text(doc);
        let mut found = text.lines().filter_map(|row| row.strip_prefix(line)?.strip_prefix(" = "));
        let value = found.next().unwrap_or_else(|| panic!("no {line} in\n{text}")).to_owned();
        assert_eq!(found.next(), None, "{line} twice");
        value
    }

    fn keys(rows: &str) -> String {
        format!("[controls]\npreset = \"custom\"\nbindings_rev = 2\n[controls.bindings]\n{rows}")
    }

    fn doc(file: &str) -> UnifiedDoc {
        UnifiedDoc::parse(file)
    }

    fn bound(doc: &UnifiedDoc, action: &str) -> Option<String> {
        doc.get(KEYS, action).and_then(UnifiedValue::scalar_text)
    }

    #[test]
    fn a_file_with_nothing_has_every_line_and_the_keys_of_the_default_layout() {
        let expected = "Enabled = 1\nSensitivity = 0.135000\nAimSensitivity = 0.001500\nInvertY = 0\nNativeAim = 1\nMenuMouse = 1\n\
            Prompts = auto\nKeyboardDriving = 0\nVehicleAutoCenter = on\nNativeActions = 0\nWheelWeaponSwitch = 1\nSprint = none\n\
            SprintMode = tap\nLookUp = I\nLookDown = K\nLookLeft = J\nLookRight = L\nMoveUp = W\nMoveDown = S\nMoveLeft = A\n\
            MoveRight = D\nRT = Mouse1, X\nLT = Mouse2, Z\nA = Shift, Enter\nB = R, Backspace\nX = Space\nY = F\nLB = Tab, Mouse4\n\
            RB = Q, Mouse5\nLS = Ctrl\nRS = C, Mouse3\nMenu = Esc, P, M\nView = V\nDpadUp = Up, 1\nDpadDown = Down, 2\n\
            DpadLeft = Left, 3, WheelUp\nDpadRight = E, Right, 4, WheelDown\nFocus = CapsLock\nHandbrake = Space\n\
            AircraftYawLeft = none\nAircraftYawRight = none\nRightStickMouse = Alt\nHeadlights = none\nQuickThrow = 6\n\
            SwitchShoulder = 5\nDive = Y\nVehicleAim = Mouse2\n";
        assert_eq!(bindings_text(&UnifiedDoc::new()), expected);
        assert_eq!(bindings_text(&doc("[controls]\npreset = \"default\"\n")), expected);
        assert_eq!(bindings_text(&doc("[controls]\npreset = \"custom\"\n")), expected, "custom with no keys");
        assert!(lost(&UnifiedDoc::new()).is_empty());
    }

    #[test]
    fn a_name_is_one_key_and_a_key_is_written_with_a_name_that_is_read() {
        for vk in 1..=0xFE_u8 {
            assert_eq!(key(&name(vk)), Some(vk), "{}", name(vk));
        }
        let mut seen = Vec::new();
        for (vk, names) in KEY_NAMES {
            for name in *names {
                assert_eq!(key(name), Some(*vk), "{name}");
                assert_eq!(key(&name.to_ascii_uppercase()), Some(*vk), "{name}");
                assert!(!seen.contains(&name.to_ascii_lowercase()), "{name} twice");
                seen.push(name.to_ascii_lowercase());
            }
        }
        assert_eq!((key("g"), key("0x6b"), key("WheelUp"), key("")), (Some(b'G'), Some(0x6B), None, None));
    }

    #[test]
    fn actions_and_presets_name_each_other() {
        let mut names: Vec<&str> = ACTIONS
            .iter()
            .flat_map(|a| [a.name].into_iter().chain(a.aliases.iter().copied()).chain(a.game.iter().copied()))
            .collect();
        let all = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all, "a name is of one action");
        for preset in [Preset::Classic, Preset::Vodka] {
            for (i, (name, keys)) in preset.keys().enumerate() {
                assert!(ACTIONS.iter().any(|a| a.name == *name), "{name}");
                assert!(*keys == NONE || keys.split(',').all(|k| key(k).is_some()), "{name} = {keys}");
                assert!(!preset.keys().take(i).any(|(other, _)| other == name), "{name} twice");
            }
        }
        for list in [AT_THE_WHEEL, ON_FOOT_AND_AT_THE_WHEEL] {
            assert!(list.iter().all(|name| ACTIONS.iter().any(|a| a.name == *name)));
        }
    }

    #[test]
    fn keys_beside_a_named_preset_count_from_the_second_revision_on() {
        let file = |head: &str| format!("[controls]\n{head}\n[controls.bindings]\njump = \"G\"\nX = \"T\"\n");
        for preset in ["default", "modern", "classic", "vodka"] {
            let stale = line(&file(&format!("preset = \"{preset}\"")), "X");
            assert!(!stale.contains('G'), "{preset}: {stale}");
            assert_eq!(line(&file(&format!("preset = \"{preset}\"\nbindings_rev = 2")), "X"), "G", "{preset}");
        }
        assert_eq!(line(&file("preset = \"custom\""), "X"), "G");
        assert_eq!(line(&file(""), "X"), "G", "no preset named");
        // The numbers and switches among the keys are no part of a layout.
        let sens = "[controls]\npreset = \"vodka\"\n[controls.bindings]\nmouse_sensitivity = \"2\"\ninverty = \"1\"\n";
        assert_eq!((line(sens, "AimSensitivity"), line(sens, "InvertY")), ("0.003000".into(), "1".into()));
    }

    #[test]
    fn other_names_of_an_action_are_read_and_its_own_goes_first() {
        let file = keys("X = \"G\"\nstart = \"F1\"\nWalkRunSprint = \"LeftShift\"\nY = \"T\"\nenter_vehicle = \"B\"\n");
        assert_eq!(line(&file, "X"), "G");
        assert_eq!(line(&file, "Menu"), "F1, P, M");
        assert_eq!(line(&file, "LS"), "LShift");
        assert_eq!(line(&file, "Y"), "B");
        // The game's names add their keys, and never take one away.
        let file = keys(
            "reload = \"F\"\nINPUT_RELOAD = \"R\"\ncover = \"none\"\nINPUT_COVER = \"G\"\njump = \"T\"\nINPUT_JUMP = \"none\"\nINPUT_AIM = \"B\"\nlt = \"N\"\n",
        );
        assert_eq!(line(&file, "B"), "F, R, Backspace");
        assert_eq!(line(&file, "RB"), "G, Mouse5");
        assert_eq!(line(&file, "X"), "T");
        assert_eq!(line(&file, "LT"), "Mouse2, N");
    }

    #[test]
    fn a_value_is_read_past_what_is_no_key() {
        let file = keys(
            "jump = \"none, G, nonsense, G\"\nreload = \"nonsense\"\ncancel = \"\"\ncover = \"T @ FOOT\"\nview = 5\nfocus = \"0x0E, 0x00\"\n",
        );
        assert_eq!(line(&file, "X"), "G");
        assert_eq!(line(&file, "B"), "R, Backspace", "no key at all leaves the default");
        assert_eq!(line(&file, "RB"), "T, Mouse5");
        assert_eq!(line(&file, "View"), "5");
        assert_eq!(line(&file, "Focus"), "none", "the engine's own names of the wheel are not keys");
        assert_eq!(line(&keys("move_up = \"T, Y\"\n"), "MoveUp"), "T", "one key only");
        assert_eq!(line(&keys("jump = \"NumAdd, Num/\"\n"), "X"), "0x6B, 0x6F");
    }

    #[test]
    fn the_mouse_and_the_number_row_step_back_for_the_players_keys() {
        let file = keys("shoot_key = \"Mouse5\"\naim_key = \"none\"\njump = \"1, Mouse4\"\nwalk = \"Mouse3\"\n");
        assert_eq!(line(&file, "RT"), "Mouse5");
        assert_eq!(line(&file, "LT"), "Mouse2", "the mouse aims without a key too");
        assert_eq!(line(&file, "RB"), "Q");
        assert_eq!(line(&file, "LB"), "Tab");
        assert_eq!(line(&file, "RS"), "C", "a button the player gave to something this engine lacks does nothing");
        assert_eq!(line(&file, "DpadUp"), "Up");
        assert_eq!(line(&file, "DpadDown"), "Down, 2");
        let turned = "[controls]\nwheel_invert = true\n";
        assert_eq!(line(turned, "DpadLeft"), "Left, 3, WheelDown");
        assert_eq!(line(turned, "DpadRight"), "E, Right, 4, WheelUp");
    }

    #[test]
    fn the_handbrake_leaves_its_key_to_what_a_vehicle_does_with_it() {
        assert_eq!(line(&keys("horn = \"Space\"\n"), "Handbrake"), "none");
        assert_eq!(line(&keys("interact = \"Space\"\n"), "Handbrake"), "none");
        assert_eq!(line(&keys("jump = \"Space\"\nsprint = \"Space\"\n"), "Handbrake"), "Space");
        assert_eq!(line(&keys("handbrake = \"G\"\ninteract = \"G\"\n"), "Handbrake"), "G");
        assert_eq!(line(&keys("handbrake = \"LShift\"\nhorn = \"Shift\"\n"), "Handbrake"), "none");
        assert_eq!(line(&keys("handbrake = \"W\"\n"), "Handbrake"), "W");
    }

    #[test]
    fn the_classic_layout_from_before_it_reloaded_gets_the_key() {
        let old = "[controls]\npreset = \"classic\"\nbindings_rev = 2\n[controls.bindings]\njump = \"MOUSE3, B\"\n";
        assert_eq!(line(old, "X"), "R, Mouse3, B");
        assert_eq!(line(&old.replace("classic", "custom"), "X"), "Mouse3, B");
    }

    #[test]
    fn numbers_and_switches_say_what_the_file_says() {
        let file = "[controls]\nkbm_enabled = false\nsensitivity = 2.0\ninvert_y = true\nnative_aim = false\nmenu_mouse = \"off\"\n\
            keyboard_driving = \"on\"\nprompts = \"PlayStation\"\nvehicle_auto_center = \"auto\"\n";
        for (name, value) in [
            ("Enabled", "0"),
            ("Sensitivity", "0.270000"),
            ("AimSensitivity", "0.003000"),
            ("InvertY", "1"),
            ("NativeAim", "0"),
            ("MenuMouse", "0"),
            ("KeyboardDriving", "1"),
            ("Prompts", "playstation"),
            ("VehicleAutoCenter", "auto"),
        ] {
            assert_eq!(line(file, name), value, "{name}");
        }
        assert!(lost(&doc(file)).iter().all(|id| *id != "controls.prompts"));
        for (written, read) in
            [("\"0\"", "off"), ("\"1\"", "on"), ("false", "off"), ("\"PC\"", "auto"), ("\"?\"", "on")]
        {
            assert_eq!(line(&format!("[controls]\nvehicle_auto_center = {written}\n"), "VehicleAutoCenter"), read);
        }
        for none in ["0", "-1.0", "\"fast\"", "nan"] {
            assert_eq!(line(&format!("[controls]\nsensitivity = {none}\n"), "AimSensitivity"), "0.001500", "{none}");
        }
    }

    #[test]
    fn a_native_action_has_its_key_when_nothing_else_does() {
        let on = |rows: &str| format!("[suspect]\nnative_actions = \"on\"\n{rows}");
        assert_eq!(line(&on(""), "NativeActions"), "1");
        assert_eq!(line(&on("native_wheel = \"off\"\n"), "WheelWeaponSwitch"), "0");
        for (key, word, free) in [
            ("native_dive_key", "Ctrl", false),
            ("native_dive_key", "Mouse2", false),
            ("native_dive_key", "T", true),
            ("native_dive_key", "none", false),
        ] {
            let file = on(&format!("{key} = \"{word}\"\n"));
            assert_eq!(line(&file, "Dive"), if free { word } else { "none" }, "{word}");
        }
        assert_eq!(line(&on("native_vehicle_aim_key = \"Ctrl\"\n"), "VehicleAim"), "none");
        let jump = format!("{}{}", keys("jump = \"Mouse2\"\nreload = \"LCtrl\"\ncrouch = \"5\"\n"), on(""));
        assert_eq!(line(&jump, "VehicleAim"), "none");
        assert_eq!(line(&jump, "SwitchShoulder"), "none");
    }

    #[test]
    fn a_key_for_the_headlights_turns_on_nothing_else() {
        let file = keys("headlights = \"H, U\"\n");
        assert_eq!((line(&file, "Headlights"), line(&file, "NativeActions")), ("H".into(), "1".into()));
        for name in ["QuickThrow", "SwitchShoulder", "Dive", "VehicleAim"] {
            assert_eq!(line(&file, name), "none", "{name}");
        }
        assert_eq!(line(&file, "WheelWeaponSwitch"), "0");

        // Another one given a key joins them, and only that one.
        let mut doc = doc(&file);
        assert!(!take_change(&mut doc, "NativeActions", "0"), "the headlights need them at the next start");
        assert!(take_change(&mut doc, "Dive", "T"));
        assert_eq!(
            (line_of(&doc, "Dive"), line_of(&doc, "QuickThrow"), line_of(&doc, "WheelWeaponSwitch")),
            ("T".into(), "none".into(), "0".into())
        );
        assert_eq!(own_word(&doc, "native_actions"), "on");
        assert!(take_change(&mut doc, "NativeActions", "0"));
        assert_eq!((line_of(&doc, "Headlights"), line_of(&doc, "Dive")), ("H".into(), "none".into()));
    }

    #[test]
    fn a_changed_key_takes_the_place_of_all_the_buttons_keys() {
        let mut doc = UnifiedDoc::new();
        assert!(take_change(&mut doc, "Menu", "F1"));
        assert_eq!(line_of(&doc, "Menu"), "F1");
        assert_eq!(
            [bound(&doc, "menu"), bound(&doc, "pause"), bound(&doc, "map")],
            [Some("F1".into()), Some("none".into()), Some("none".into())]
        );
        assert_eq!(doc.get(CONTROLS, "preset").and_then(UnifiedValue::as_str), Some("custom"));
        assert_eq!(doc.get(CONTROLS, "bindings_rev"), Some(&UnifiedValue::Int(2)));
        assert_eq!(bound(&doc, "jump"), None, "what was not touched stays the default");

        assert!(take_change(&mut doc, "X", "none"));
        assert_eq!(line_of(&doc, "X"), "none");
        assert!(take_change(&mut doc, "A", "Shift, Enter"));
        assert_eq!(line_of(&doc, "A"), "Shift, Enter");
        assert!(take_change(&mut doc, "RT", "Mouse1, 0x6B"));
        assert_eq!((bound(&doc, "shoot_key"), line_of(&doc, "RT")), (Some("NumAdd".into()), "Mouse1, 0x6B".into()));
        assert_eq!(bindings_text(&UnifiedDoc::parse(&doc.to_toml())), bindings_text(&doc), "a save keeps it");
    }

    #[test]
    fn a_changed_key_keeps_the_rest_of_the_preset_it_was_made_on() {
        for preset in ["classic", "vodka"] {
            let mut doc = doc(&format!(
                "[controls]\npreset = \"{preset}\"\nsensitivity = 1.5\n[controls.bindings]\nreload = \"T\"\nX = \"U\"\nstick_drag_range = \"300\"\n"
            ));
            let before = bindings_text(&doc);
            assert!(take_change(&mut doc, "RS", "T"));
            let after = bindings_text(&doc);
            for (was, is) in before.lines().zip(after.lines()) {
                // Mouse3 is of `look_behind` unless a key of the layout has it.
                assert!(was == is || is.starts_with("RS = T"), "{preset}: {was} -> {is}");
            }
            assert_eq!(bound(&doc, "walk").as_deref(), Some("G"), "what the engine lacks stays in the file");
            assert_eq!((bound(&doc, "X"), bound(&doc, "stick_drag_range").as_deref()), (None, Some("300")));
        }
    }

    #[test]
    fn a_change_that_is_no_key_goes_to_its_option() {
        let mut doc = UnifiedDoc::new();
        for (line, value, section, key, saved) in [
            ("InvertY", "1", CONTROLS, "invert_y", UnifiedValue::Bool(true)),
            ("KeyboardDriving", "1", CONTROLS, "keyboard_driving", UnifiedValue::Bool(true)),
            ("AimSensitivity", "0.0030", CONTROLS, "sensitivity", UnifiedValue::Float(2.0)),
            ("VehicleAutoCenter", "off", CONTROLS, "vehicle_auto_center", "0".into()),
            ("VehicleAutoCenter", "auto", CONTROLS, "vehicle_auto_center", "auto".into()),
            ("Prompts", "keys", CONTROLS, "prompts", "keys".into()),
            ("NativeActions", "1", own::SECTION, "native_actions", "on".into()),
            ("WheelWeaponSwitch", "0", own::SECTION, "native_wheel", "off".into()),
            ("QuickThrow", "G", own::SECTION, "native_throw_key", "G".into()),
            ("SwitchShoulder", "none", own::SECTION, "native_shoulder_key", "none".into()),
            ("Dive", "RAlt", own::SECTION, "native_dive_key", "Alt".into()),
        ] {
            assert!(take_change(&mut doc, line, value), "{line} = {value}");
            assert_eq!(doc.get(section, key), Some(&saved), "{line} = {value}");
        }
        assert_eq!(doc.get(CONTROLS, "preset"), None, "none of them is a layout");
        // Each step of the menu's slider comes back as it was.
        for step in [
            "0.0004", "0.0006", "0.0008", "0.0010", "0.0012", "0.0015", "0.0018", "0.0022", "0.0026", "0.0030",
            "0.0040", "0.0050", "0.0060",
        ] {
            assert!(take_change(&mut doc, "AimSensitivity", step));
            assert_eq!(line_of(&doc, "AimSensitivity"), format!("{step}00"));
        }
    }

    #[test]
    fn a_change_without_a_place_leaves_the_file_as_it_was() {
        let file = doc("[controls]\npreset = \"classic\"\n");
        for (line, value) in [
            ("Sensitivity", "0.2"),
            ("Sprint", "G"),
            ("SprintMode", "hold"),
            ("LookUp", "G"),
            ("Dive", "F5"),
            ("X", "WheelUp"),
            ("X", ""),
            ("InvertY", "maybe"),
            ("AimSensitivity", "0"),
            ("VehicleAutoCenter", "later"),
            ("Prompts", "steam"),
            ("Anything", "1"),
        ] {
            let mut doc = file.clone();
            assert!(!take_change(&mut doc, line, value), "{line} = {value}");
            assert_eq!(doc, file, "{line} = {value}");
        }
    }

    #[test]
    fn a_reset_is_the_default_layout_and_leaves_the_other_settings() {
        let mut doc = doc(
            "[controls]\nkbm_enabled = false\npreset = \"vodka\"\nbindings_rev = 2\nsensitivity = 3.0\ninvert_y = true\nds_haptics = false\n\
            [controls.bindings]\njump = \"G\"\nlmb_melee = \"1\"\n[suspect]\nnative_actions = \"on\"\nnative_dive_key = \"T\"\nmonitor = \"compact\"\n",
        );
        assert!(take_change(&mut doc, RESET, ""));
        assert_eq!(
            doc,
            UnifiedDoc::parse(
                "[controls]\nkbm_enabled = false\nds_haptics = false\n[suspect]\nmonitor = \"compact\"\n"
            )
        );
    }

    #[test]
    fn what_the_engine_lacks_is_told_only_when_the_file_asks_for_it() {
        let gone: Vec<&str> = ACTIONS.iter().filter(|a| a.line.is_none()).map(|a| a.name).collect();
        let listed: Vec<&str> =
            NOT_THERE.iter().map(|(_, key)| *key).filter(|key| ACTIONS.iter().any(|a| a.name == *key)).collect();
        assert!(gone.iter().all(|name| listed.contains(name)) && gone.len() == listed.len());

        assert!(
            lost(&doc(&keys("partial_trigger = \"N\"\nwalk = \"none\"\nvehicle_throttle = \"W\"\n"))).is_empty(),
            "the defaults, said"
        );
        assert!(lost(&doc(&keys("stick_drag_range = \"400\"\nlmb_melee = \"0\"\n"))).is_empty());
        assert_eq!(
            lost(&doc(&keys(
                "walk = \"G\"\nvehicle_brake = \"T\"\nflight_pitch_down = \"W\"\nflight_pitch_up = \"Num5\"\nwalk_scale = \"0.6\"\nlmb_melee = \"on\"\n"
            ))),
            ["walk", "vehicle_brake", "flight_pitch_up", "lmb_melee", "walk_scale"]
                .map(|key| format!("controls.bindings.{key}"))
        );
        assert_eq!(
            lost(&doc("[controls]\nmixed_input = false\nshift_sprint_toggle = true\nprompts = \"steam\"\n")),
            ["controls.mixed_input", "controls.shift_sprint_toggle", "controls.prompts"]
        );
        let turned = "[controls]\nwheel_invert = true\n";
        assert!(lost(&doc(turned)).is_empty());
        assert_eq!(lost(&doc(&format!("{turned}[suspect]\nnative_actions = \"on\"\n"))), ["controls.wheel_invert"]);
        let yaw = keys("flight_yaw_left = \"Q\"\n");
        assert_eq!(lost(&doc(&yaw)), ["controls.bindings.flight_yaw_left"]);
        assert!(lost(&doc(&yaw.replace("[controls]\n", "[controls]\nkeyboard_driving = true\n"))).is_empty());

        let vodka = lost(&doc("[controls]\npreset = \"vodka\"\nkeyboard_driving = true\n"));
        assert!(
            vodka.contains(&"controls.shift_sprint_toggle") && vodka.contains(&"controls.bindings.partial_trigger")
        );
        assert!(!lost(&doc("[controls]\npreset = \"classic\"\n")).contains(&"controls.shift_sprint_toggle"));
    }

    /// The rows of a layout's own are not keys the player chose.
    #[test]
    fn only_the_rows_of_the_file_itself_are_said() {
        assert!(lost_rows(&doc("[controls]\npreset = \"vodka\"\nkeyboard_driving = true\n")).is_empty());
        assert!(lost_rows(&UnifiedDoc::new()).is_empty());
        let own = "[controls]\npreset = \"custom\"\nprompts = \"steam\"\nmixed_input = false\n\
                   [controls.bindings]\nWalk = \"L\"\nHalf_Trigger = \"K\"\ninput_veh_horn = \"H\"\njump = \"J\"\nflight_yaw_left = \"Q\"\n";
        let mut rows = lost_rows(&doc(own));
        rows.sort_unstable();
        assert_eq!(
            rows,
            [
                "controls.bindings.horn",
                "controls.bindings.partial_trigger",
                "controls.bindings.walk",
                "controls.mixed_input",
                "controls.prompts",
            ]
        );
    }

    #[test]
    fn a_table_or_a_value_in_the_place_of_an_option_is_no_change() {
        let file = "controls = 1\n[suspect]\nnative_dive_key = { a = 1 }\n[suspect.native_actions]\nx = 1\n";
        for (line, value) in [("AimSensitivity", "0.002"), ("Prompts", "xbox"), ("VehicleAutoCenter", "1"), ("KeyboardDriving", "1"), ("X", "K"), ("NativeActions", "1"), ("Dive", "K")] {
            let mut doc = UnifiedDoc::parse(file);
            assert!(!take_change(&mut doc, line, value) && doc == UnifiedDoc::parse(file), "{line}: {}", doc.to_toml());
        }
    }

    #[test]
    fn what_is_not_kept_has_no_place_in_the_file() {
        for line in NOT_KEPT {
            for value in ["0.2", "hold", "K", "none"] {
                let mut doc = UnifiedDoc::new();
                assert!(!take_change(&mut doc, line, value) && doc == UnifiedDoc::new(), "{line} = {value}");
            }
        }
    }
}

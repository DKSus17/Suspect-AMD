//! VIctory Adaptive Graphics: what the menu recommends for a PC. A pure
//! function of the hardware, the chosen output size and what the player
//! prefers; it changes nothing by itself. The menu shows the list, the player
//! reviews it, applies it and can undo it.
//!
//! Two things are looked at apart, because a card can have one and not the
//! other (an RX 7600 XT has 16 GB and is slower than an RX 7700 XT with 12):
//!
//! - the memory's class ([`Tier`]), by what the card has and what Windows
//!   lets the game use of it: it decides textures, ray tracing's structures
//!   and caches;
//! - the card's speed ([`speed`]), by its place in AMD's own line-up: it
//!   decides the upscaler's mode, distances and ray tracing.
//!
//! They are starting points from those two facts, not measurements, and the
//! menu says so. The output size is the player's: it is never changed, only
//! taken into account.
//!
//! The F10 menu and the launcher use this same file: one recommendation in
//! both, in the settings file's own keys and words ([`Advice`]).

use crate::own;

/// A class of card by its memory. The physical ones: a card whose driver
/// declares a little less than its name is still of its class, one between
/// two is of the lower.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    Essential,
    Performance,
    Balanced,
    BalancedPlus,
    Quality,
    HighQuality,
    Enthusiast,
    Ultra,
    UltraPlus,
}

/// Each class with its gigabytes, its name's text key and English, and the
/// lines of output it is comfortable at.
pub const TIERS: [(Tier, u32, &str, &str, u32); 9] = [
    (Tier::Essential, 4, "tier.essential", "Essential", 900),
    (Tier::Performance, 6, "tier.performance", "Performance", 1080),
    (Tier::Balanced, 8, "tier.balanced", "Balanced", 1080),
    (Tier::BalancedPlus, 10, "tier.balanced_plus", "Balanced Plus", 1440),
    (Tier::Quality, 12, "tier.quality", "Quality", 1440),
    (Tier::HighQuality, 16, "tier.high_quality", "High Quality", 1440),
    (Tier::Enthusiast, 20, "tier.enthusiast", "Enthusiast", 2160),
    (Tier::Ultra, 24, "tier.ultra", "Ultra", 2160),
    (Tier::UltraPlus, 32, "tier.ultra", "Ultra", 2160),
];

/// The share of its class's memory a card may fall short by: drivers declare
/// 2 to 4% less than the name.
const SHORT_BY: f64 = 0.92;
/// The share of the card Windows usually leaves a game. With less than this
/// of a class's memory, another program holds the rest.
const USUAL_BUDGET: f64 = 0.80;

impl Tier {
    /// The class of `mb` of memory.
    pub fn of(mb: u64) -> Tier {
        let gb = mb as f64 / 1024.0;
        TIERS.iter().rev().find(|t| gb >= f64::from(t.1) * SHORT_BY).map_or(Tier::Essential, |t| t.0)
    }

    /// The class the settings go by: the card's, or a lower one while other
    /// programs hold so much of it that Windows gives the game less. `budget`
    /// 0: not known.
    pub fn effective(vram_mb: u64, budget_mb: u64) -> Tier {
        let own = Tier::of(vram_mb);
        if budget_mb == 0 { own } else { own.min(Tier::of((budget_mb as f64 / USUAL_BUDGET) as u64)) }
    }

    fn row(self) -> &'static (Tier, u32, &'static str, &'static str, u32) {
        TIERS.iter().find(|t| t.0 == self).expect("every class is in the table")
    }

    pub fn gigabytes(self) -> u32 {
        self.row().1
    }

    /// The name's text key and its English.
    pub fn name(self) -> (&'static str, &'static str) {
        (self.row().2, self.row().3)
    }

    /// The most output lines the class is comfortable at.
    pub fn lines(self) -> u32 {
        self.row().4
    }
}

/// A card's place in AMD's line-up, 0 (RX 6400, the graphics of a processor) to
/// 5 (RX 7900 XTX, 9070 XT), by its name; `None` for a name that does not say.
/// An order, not a measurement, that counts ray tracing: a card of a newer
/// family goes before an older one that draws as much without it. A laptop card
/// is one step under the desktop one of its name.
pub fn speed(name: &str, laptop: bool) -> Option<u8> {
    let upper = name.to_ascii_uppercase();
    let words: Vec<&str> = upper.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| !word.is_empty()).collect();
    let after = words.iter().position(|word| *word == "RX").map(|at| &words[at + 1..]);
    let model = after.and_then(|rest| rest.first()).map(|word| word.trim_end_matches(|c: char| c.is_ascii_alphabetic()));
    let Some(n) = model.filter(|digits| digits.len() == 4).and_then(|digits| digits.parse::<u32>().ok()) else {
        // "Radeon Graphics", "Radeon 780M": the graphics of a processor.
        let of_processor = words.contains(&"RADEON")
            && (words.contains(&"GRAPHICS") || words.iter().any(|w| w.len() == 4 && w.ends_with('M') && w[..3].bytes().all(|b| b.is_ascii_digit())));
        return of_processor.then_some(0);
    };
    let has = |wanted: &str| after.is_some_and(|rest| rest.contains(&wanted));
    let (xt, xtx) = (has("XT"), has("XTX"));
    // The place in the family: the hundreds up to the RX 7000, the tens in the RX 9000 (9060, 9070).
    let base = match (n / 1000, if n >= 9000 { n % 100 } else { n % 1000 / 10 }) {
        (..=5, _) => 0,
        (6, ..=59) => 0,
        (6, 60..=69) => 1,
        (6, 70..=79) => 1 + u8::from(xt),
        (6, 80..=89) => 2 + u8::from(xt),
        (6, _) => 3,
        (7, ..=69) => 1,
        (7, 70..=79) => 2,
        (7, 80..=89) => 3,
        (7, _) if xtx => 5,
        (7, _) => 3 + u8::from(xt),
        (9, ..=69) => 2,
        (9, _) if xt => 5,
        (9, _) => 4 - u8::from(has("GRE")),
        // A family not known yet: in the middle of the last one's.
        _ => 4,
    };
    Some(base.saturating_sub(u8::from(laptop)))
}

/// What the player prefers: the named profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preference {
    Competitive,
    Performance,
    Balanced,
    Quality,
    Ultra,
}

pub const PREFERENCES: [Preference; 5] =
    [Preference::Competitive, Preference::Performance, Preference::Balanced, Preference::Quality, Preference::Ultra];

impl Preference {
    /// The word of its files and text keys.
    pub fn key(self) -> &'static str {
        match self {
            Preference::Competitive => "competitive",
            Preference::Performance => "performance",
            Preference::Balanced => "balanced",
            Preference::Quality => "quality",
            Preference::Ultra => "ultra",
        }
    }

    fn step(self) -> i32 {
        match self {
            Preference::Competitive => -2,
            Preference::Performance => -1,
            Preference::Balanced => 0,
            Preference::Quality => 1,
            Preference::Ultra => 2,
        }
    }
}

/// The PC as the recommendations see it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Machine {
    pub gpu: String,
    /// The memory on the card, and what Windows lets the game use (0: not known).
    pub vram_mb: u64,
    pub budget_mb: u64,
    pub laptop: bool,
    pub on_battery: bool,
    pub threads: u32,
    /// The output size chosen by the player (0: not known).
    pub width: u32,
    pub height: u32,
}

/// Why a value is recommended ([`Why::key`] is its text key).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// The card's memory.
    Memory,
    /// The card's speed at this output size.
    Speed,
    /// The processor: fewer people, cars and objects to prepare.
    Processor,
    /// Time from the input to the picture.
    Latency,
}

impl Why {
    pub fn key(self) -> &'static str {
        match self {
            Why::Memory => "adapt.why.memory",
            Why::Speed => "adapt.why.speed",
            Why::Processor => "adapt.why.processor",
            Why::Latency => "adapt.why.latency",
        }
    }
}

/// One value recommended for one option of [`crate::registry::REGISTRY`] or
/// [`own::OWN`], as the settings file holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Advice {
    pub section: &'static str,
    pub key: &'static str,
    pub value: &'static str,
    pub why: Why,
}

/// Something worth saying beside the list ([`Note::key`] is its text key).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
    /// The output has more lines than the class is comfortable at.
    HighOutput,
    /// Other programs hold so much of the card that a lower class is used.
    BudgetTaken,
    /// Windows reported no budget: the card's own memory was used.
    NoBudget,
    OnBattery,
    /// The card's name says nothing of its speed: its memory was used.
    UnknownCard,
}

impl Note {
    pub fn key(self) -> &'static str {
        match self {
            Note::HighOutput => "adapt.note.high_output",
            Note::BudgetTaken => "adapt.note.budget_taken",
            Note::NoBudget => "adapt.note.no_budget",
            Note::OnBattery => "adapt.note.on_battery",
            Note::UnknownCard => "adapt.note.unknown_card",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub tier: Tier,
    pub advice: Vec<Advice>,
    pub notes: Vec<Note>,
}

/// The upscaler's modes from the fastest, with the part of each side that is
/// drawn.
pub const MODES: [(&str, f32); 5] =
    [("perf", 0.5), ("balanced", 0.58), ("quality", 2.0 / 3.0), ("ultra-quality", 0.77), ("native", 1.0)];
/// No recommendation draws fewer lines than this: past it the picture falls
/// apart sooner than the rate grows.
pub const LEAST_LINES: f32 = 540.0;

/// What is recommended for `pc` and `preference`.
pub fn plan(pc: &Machine, preference: Preference) -> Plan {
    let tier = Tier::effective(pc.vram_mb, pc.budget_mb);
    let mut notes = Vec::new();
    if tier < Tier::of(pc.vram_mb) {
        notes.push(Note::BudgetTaken);
    }
    if pc.budget_mb == 0 {
        notes.push(Note::NoBudget);
    }
    let lines = if pc.height == 0 { tier.lines() } else { pc.height };
    if lines > tier.lines() {
        notes.push(Note::HighOutput);
    }
    let fast = speed(&pc.gpu, pc.laptop).unwrap_or_else(|| {
        notes.push(Note::UnknownCard);
        // By its memory: 4 GB the slowest, 24 the fastest.
        [0, 1, 2, 3, 3, 4, 5, 6, 6][tier as usize]
    });
    if pc.on_battery {
        notes.push(Note::OnBattery);
    }
    // The pixels of the output against 1080p's, in steps of the card's speed.
    let load = match lines {
        0..=900 => -1,
        901..=1200 => 0,
        1201..=1600 => 1,
        _ => 2,
    };
    let wide = i32::from(pc.height > 0 && pc.width * 9 > pc.height * 20);
    let q = (i32::from(fast) - load - wide - i32::from(pc.on_battery) + preference.step()).clamp(0, 8);

    let mut advice = Vec::new();
    let mut say = |section, key, value, why| advice.push(Advice { section, key, value, why });

    say("graphics", "upscaler", "fsr", Why::Speed);
    let wished = [0, 0, 1, 2, 2, 3, 4, 4, 4][q as usize];
    let mode = MODES[wished..].iter().find(|m| m.1 * lines as f32 >= LEAST_LINES).unwrap_or(&MODES[4]);
    say("graphics", "upscaler_mode", mode.0, Why::Speed);

    let full_textures = match tier {
        Tier::Essential | Tier::Performance => false,
        // 8 GB fills at 1080p with everything on: whole only for who asks for quality.
        Tier::Balanced => preference.step() > 0 && lines <= 1080,
        _ => true,
    };
    let textures = if tier == Tier::Essential { "2 levels down" } else if full_textures { "full" } else { "1 level down" };
    say("graphics", "texture_detail", textures, Why::Memory);

    // Ray tracing: the card's speed and the room for its structures.
    let room = match tier {
        Tier::Essential | Tier::Performance | Tier::Balanced => 0,
        Tier::BalancedPlus | Tier::Quality => 1,
        _ => 2,
    };
    let quick = match q {
        0..=3 => 0,
        4..=5 => 1,
        _ => 2,
    };
    say(own::SECTION, "ray_tracing", ["off", "lite", "full"][room.min(quick)], if room < quick { Why::Memory } else { Why::Speed });

    say(own::SECTION, "draw_scale", ["40%", "50%", "60%", "80%", "100%", "100%", "100%", "125%", "125%"][q as usize], Why::Processor);
    say(own::SECTION, "fps_mode", if q <= 2 { "on" } else { "off" }, Why::Processor);
    if preference == Preference::Competitive {
        say("graphics", "fg_multiplier", "off", Why::Latency);
        say("graphics", "motion_blur", "off", Why::Latency);
    } else if tier <= Tier::Performance {
        say("graphics", "fg_multiplier", "off", Why::Memory);
    }
    Plan { tier, advice, notes }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::REGISTRY;

    /// Whether the settings file takes `a` as it is.
    fn real(a: &Advice) -> bool {
        if a.section == own::SECTION {
            return own::find(a.key).is_some_and(|def| def.word(a.value) == Some(a.value));
        }
        REGISTRY.iter().any(|def| def.section == a.section && def.key == a.key && def.accepts(a.value))
    }

    fn pc(gpu: &str, vram_mb: u64, height: u32) -> Machine {
        Machine {
            gpu: format!("AMD Radeon {gpu}"),
            vram_mb,
            budget_mb: vram_mb * 9 / 10,
            laptop: gpu.ends_with('M'),
            threads: 12,
            width: height * 16 / 9,
            height,
            ..Machine::default()
        }
    }

    fn value(p: &Plan, key: &str) -> &'static str {
        p.advice.iter().find(|a| a.key == key).map_or("", |a| a.value)
    }

    fn part(p: &Plan) -> f32 {
        MODES.iter().find(|m| m.0 == value(p, "upscaler_mode")).unwrap().1
    }

    #[test]
    fn should_put_each_card_in_its_physical_class() {
        use Tier::*;
        for (mb, tier) in [
            (2048, Essential),
            (3962, Essential),
            (5980, Performance),
            (7000, Performance),
            (8018, Balanced),
            (8192, Balanced),
            (10_053, BalancedPlus),
            (11_053, BalancedPlus),
            (12_072, Quality),
            (16_048, HighQuality),
            (20_470, Enthusiast),
            (24_142, Ultra),
            (32_000, UltraPlus),
            (48_000, UltraPlus),
        ] {
            assert_eq!(Tier::of(mb), tier, "{mb} MB");
        }
    }

    #[test]
    fn should_go_by_the_budget_when_other_programs_hold_the_card() {
        assert_eq!(Tier::effective(8018, 7250), Tier::Balanced);
        assert_eq!(Tier::effective(8018, 0), Tier::Balanced);
        assert_eq!(Tier::effective(8018, 5200), Tier::Performance);
        assert_eq!(Tier::effective(16_048, 13_279), Tier::HighQuality);
        assert_eq!(Tier::effective(5980, 5155), Tier::Performance);
        let mut m = pc("RX 6600", 8018, 1080);
        m.budget_mb = 5200;
        assert!(plan(&m, Preference::Balanced).notes.contains(&Note::BudgetTaken));
        m.budget_mb = 0;
        assert!(plan(&m, Preference::Balanced).notes.contains(&Note::NoBudget));
    }

    /// Memory and speed are two things: the RX 7600 XT with 16 GB keeps its textures and is not asked for the
    /// distances and the rays of a faster card.
    #[test]
    fn should_tell_an_rx_7600_xt_with_16_gb_from_a_faster_card() {
        let slow = plan(&pc("RX 7600 XT", 16_048, 1080), Preference::Balanced);
        let fast = plan(&pc("RX 9070 XT", 16_048, 1080), Preference::Balanced);
        assert_eq!((slow.tier, fast.tier), (Tier::HighQuality, Tier::HighQuality));
        assert_eq!((value(&slow, "texture_detail"), value(&fast, "texture_detail")), ("full", "full"));
        assert_eq!((value(&slow, "ray_tracing"), value(&fast, "ray_tracing")), ("off", "lite"));
    }

    #[test]
    fn should_put_each_radeon_in_its_place_by_name() {
        for (name, laptop, place) in [
            ("AMD Radeon RX 6400", false, Some(0)),
            ("AMD Radeon RX 6600", false, Some(1)),
            ("AMD Radeon RX 6650 XT", false, Some(1)),
            ("AMD Radeon RX 6700", false, Some(1)),
            ("AMD Radeon RX 6750 XT", false, Some(2)),
            ("AMD Radeon RX 6800", false, Some(2)),
            ("AMD Radeon RX 6800 XT", false, Some(3)),
            ("AMD Radeon RX 6950 XT", false, Some(3)),
            ("AMD Radeon RX 7600 XT", false, Some(1)),
            ("AMD Radeon RX 7700 XT", false, Some(2)),
            ("AMD Radeon RX 7800 XT", false, Some(3)),
            ("AMD Radeon RX 7900 GRE", false, Some(3)),
            ("AMD Radeon RX 7900 XT", false, Some(4)),
            ("AMD Radeon RX 7900 XTX", false, Some(5)),
            ("AMD Radeon RX 9060 XT", false, Some(2)),
            ("AMD Radeon RX 9070 GRE", false, Some(3)),
            ("AMD Radeon RX 9070", false, Some(4)),
            ("AMD Radeon RX 9070 XT", false, Some(5)),
            // A laptop card, one step under; the slowest has none.
            ("AMD Radeon RX 6800M", true, Some(1)),
            ("AMD Radeon RX 7600M XT", true, Some(0)),
            ("AMD Radeon RX 6500M", true, Some(0)),
            // Older than the engine asks for.
            ("AMD Radeon RX 5700 XT", false, Some(0)),
            // The graphics of a processor, however the driver writes them.
            ("AMD Radeon(TM) Graphics", false, Some(0)),
            ("AMD Radeon 780M Graphics", true, Some(0)),
            ("AMD Radeon(TM) 890M", true, Some(0)),
            // These say nothing: its memory is used.
            ("AMD Radeon PRO W7900", false, None),
            ("Intel(R) Arc(TM) B580 Graphics", false, None),
            ("", false, None),
        ] {
            assert_eq!(speed(name, laptop), place, "{name}");
        }
    }

    #[test]
    fn should_fit_a_card_of_each_class() {
        let p = plan(&pc("RX 6600", 8018, 1080), Preference::Balanced);
        assert_eq!((p.tier, value(&p, "upscaler_mode"), value(&p, "texture_detail")), (Tier::Balanced, "perf", "1 level down"));
        let p = plan(&pc("RX 6750 XT", 12_072, 1080), Preference::Balanced);
        assert_eq!((p.tier, value(&p, "upscaler_mode"), value(&p, "ray_tracing")), (Tier::Quality, "balanced", "off"));
        let p = plan(&pc("RX 9070 XT", 16_048, 1440), Preference::Balanced);
        assert_eq!((p.tier, value(&p, "upscaler_mode"), value(&p, "texture_detail")), (Tier::HighQuality, "quality", "full"));
        let p = plan(&pc("RX 7900 XTX", 24_142, 1440), Preference::Ultra);
        assert_eq!((p.tier, value(&p, "ray_tracing")), (Tier::Ultra, "full"));
    }

    /// Nothing it recommends is left out of what there is to choose.
    #[test]
    fn should_recommend_only_what_is_offered() {
        for (gpu, mb) in [("RX 6600", 8018), ("RX 7900 XTX", 24_142)] {
            for preference in PREFERENCES {
                let p = plan(&pc(gpu, mb, 1440), preference);
                assert_eq!(value(&p, "upscaler"), "fsr");
                for a in p.advice {
                    assert!(crate::offered::option(a.section, a.key) && crate::offered::word(a.section, a.key, a.value), "{a:?}");
                }
            }
        }
    }

    /// Every card, output and preference: values the tables have, each option once,
    /// nothing of the output size, and enough lines drawn.
    #[test]
    fn should_recommend_only_real_values_and_never_the_output_size() {
        let cards = [
            ("RX 6400", 3962),
            ("RX 5600 XT", 5980),
            ("RX 6600", 8018),
            ("RX 6700", 10_053),
            ("RX 6750 XT", 12_072),
            ("RX 6800M", 12_072),
            ("RX 9070 XT", 16_048),
            ("RX 7900 XT", 20_470),
            ("RX 7900 XTX", 24_142),
            ("PRO W7900", 48_000),
        ];
        for (gpu, mb) in cards {
            for height in [0, 720, 900, 1080, 1440, 1600, 2160] {
                let mut before = None;
                for preference in PREFERENCES {
                    let p = plan(&pc(gpu, mb, height), preference);
                    for (i, a) in p.advice.iter().enumerate() {
                        assert!(real(a), "{gpu}: [{}] {}={}", a.section, a.key, a.value);
                        assert!(p.advice[i + 1..].iter().all(|b| b.key != a.key), "{} twice", a.key);
                        assert!(!["resolution", "console", "window_mode", "scaling_mode"].contains(&a.key));
                    }
                    let drawn = if height == 0 { p.tier.lines() } else { height } as f32 * part(&p);
                    assert!(drawn >= LEAST_LINES, "{gpu} at {height}: {drawn}");
                    // A preference for quality never draws less than the one before it.
                    assert!(before.is_none_or(|b| part(&p) >= b), "{gpu} at {height}: {preference:?}");
                    before = Some(part(&p));
                }
            }
        }
    }

    #[test]
    fn should_ask_less_of_a_card_at_a_larger_output_and_on_battery() {
        let small = plan(&pc("RX 7800 XT", 8018, 1080), Preference::Quality);
        let large = plan(&pc("RX 7800 XT", 8018, 2160), Preference::Quality);
        assert!(part(&large) < part(&small));
        assert!(large.notes.contains(&Note::HighOutput) && !small.notes.contains(&Note::HighOutput));
        let mut laptop = pc("RX 7900M", 16_048, 1080);
        let mains = plan(&laptop, Preference::Balanced);
        laptop.on_battery = true;
        let battery = plan(&laptop, Preference::Balanced);
        assert!(part(&battery) <= part(&mains) && battery.notes.contains(&Note::OnBattery));
    }

    #[test]
    fn should_leave_frame_generation_to_the_player_unless_it_hurts() {
        assert_eq!(value(&plan(&pc("RX 9070 XT", 16_048, 1440), Preference::Balanced), "fg_multiplier"), "");
        assert_eq!(value(&plan(&pc("RX 9070 XT", 16_048, 1440), Preference::Competitive), "fg_multiplier"), "off");
        assert_eq!(value(&plan(&pc("RX 5600 XT", 5980, 1080), Preference::Quality), "fg_multiplier"), "off");
    }
}
//! The card the title runs on, asked of DXGI alone: before the host's device, whose choices some of it decides.
//!
//! `SUSPECT_ADAPTER=<number|name>` names one on a PC with several (a Ryzen's own graphics beside a Radeon): its place
//! in DXGI's list, its whole name, or a part of it, in any case. Unset, or naming none, `SUSPECT_GPU=high` takes the
//! card with the most memory (with no display on, Windows puts the processor's graphics first even where high
//! performance is asked for), and without it Windows' own choice stands.

use windows::Win32::Graphics::Dxgi::*;

/// A graphics card as DXGI describes it.
#[derive(Clone, Debug)]
pub struct Card {
    pub vendor: u32,
    pub device: u32,
    pub name: String,
    /// Its own memory.
    pub memory_mb: u64,
}

impl Card {
    /// A Radeon of the RX 9000 series (RDNA 4).
    pub fn is_rx_9000(&self) -> bool {
        self.vendor == 0x1002 && suspect_shader::emit::rdna4_device(self.device)
    }
}

/// Which of `cards` (its name, whether it is a software one) `asked` names. The whole name goes first: "RX 7900 XT"
/// is also the start of "RX 7900 XTX". A number of one or two figures is a place, "7900" part of a name.
fn named(cards: &[(String, bool)], asked: &str) -> Option<usize> {
    let asked = asked.trim().to_lowercase();
    if asked.is_empty() {
        return None;
    }
    if let Some(at) = asked.parse::<usize>().ok().filter(|_| asked.len() <= 2) {
        return cards.get(at).filter(|(_, software)| !software).map(|_| at);
    }
    let find = |fits: &dyn Fn(&str) -> bool| cards.iter().position(|(name, software)| !software && fits(&name.to_lowercase()));
    find(&|name| name == asked).or_else(|| find(&|name| name.contains(&asked)))
}

fn about(adapter: &IDXGIAdapter1) -> Option<(Card, bool)> {
    // SAFETY: a live adapter.
    let about = unsafe { adapter.GetDesc1() }.ok()?;
    let end = about.Description.iter().position(|&unit| unit == 0).unwrap_or(about.Description.len());
    let flags = (DXGI_ADAPTER_FLAG_SOFTWARE.0 | DXGI_ADAPTER_FLAG_REMOTE.0) as u32;
    let card = Card {
        vendor: about.VendorId,
        device: about.DeviceId,
        name: String::from_utf16_lossy(&about.Description[..end]).trim().to_owned(),
        memory_mb: about.DedicatedVideoMemory as u64 >> 20,
    };
    // The Basic Render Driver, also where it is not flagged.
    let software = about.Flags & flags != 0 || (card.vendor, card.device) == (0x1414, 0x8c);
    Some((card, software))
}

/// The cards of this PC in DXGI's order, and whether each is a software one.
fn listed() -> Vec<(IDXGIAdapter1, (Card, bool))> {
    // SAFETY: DXGI calls on interfaces we own.
    unsafe {
        let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else { return Vec::new() };
        (0..).map_while(|at| factory.EnumAdapters1(at).ok()).map_while(|card| Some((card.clone(), about(&card)?))).collect()
    }
}

/// The place of the card with the most memory of its own among `cards` (its memory, whether it is a software one).
fn roomiest(cards: &[(u64, bool)]) -> Option<usize> {
    (0..cards.len()).filter(|&at| !cards[at].1).max_by_key(|&at| cards[at].0)
}

/// The card the player asked for, by `SUSPECT_ADAPTER` or `SUSPECT_GPU=high`. `None`: Windows chooses.
pub(crate) fn chosen() -> Option<IDXGIAdapter1> {
    named_one().or_else(|| {
        std::env::var("SUSPECT_GPU").ok().filter(|text| text.trim().eq_ignore_ascii_case("high"))?;
        let cards = listed();
        let at = roomiest(&cards.iter().map(|(_, (card, software))| (card.memory_mb, *software)).collect::<Vec<_>>())?;
        tracing::info!(card = cards[at].1.0.name, "SUSPECT_GPU=high: the card with the most memory");
        Some(cards[at].0.clone())
    })
}

/// The card `SUSPECT_ADAPTER` names.
fn named_one() -> Option<IDXGIAdapter1> {
    let text = std::env::var("SUSPECT_ADAPTER").ok().filter(|text| !text.trim().is_empty())?;
    let cards = listed();
    let names: Vec<(String, bool)> = cards.iter().map(|(_, (card, software))| (card.name.clone(), *software)).collect();
    match named(&names, &text) {
        Some(at) => Some(cards[at].0.clone()),
        None => {
            tracing::warn!(asked = %text, listed = ?names, "SUSPECT_ADAPTER names no card of this PC: Windows chooses");
            None
        }
    }
}

/// The card the host's device is made on: the one chosen, else the first adapter, the one `D3D12CreateDevice` takes with
/// none given. The launcher has Windows put the fastest there.
pub fn first() -> Option<Card> {
    let adapter = chosen().or_else(|| {
        // SAFETY: as above.
        unsafe { CreateDXGIFactory1::<IDXGIFactory1>().and_then(|factory| factory.EnumAdapters1(0)) }.ok()
    })?;
    about(&adapter).map(|(card, _)| card)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_is_named_by_its_place_or_its_name() {
        let cards = [("AMD Radeon(TM) Graphics", false), ("AMD Radeon RX 7900 XTX", false), ("AMD Radeon RX 7900 XT", false), ("Microsoft Basic Render Driver", true)]
            .map(|(name, software)| (name.to_owned(), software));
        for (asked, at) in [
            ("0", Some(0)), (" 1 ", Some(1)), ("3", None), ("9", None), ("", None), ("Arc", None), ("basic render", None),
            ("AMD Radeon RX 7900 XT", Some(2)), ("amd radeon rx 7900 xtx", Some(1)), ("7900", Some(1)), ("radeon(tm)", Some(0)),
        ] {
            assert_eq!(named(&cards, asked), at, "{asked}");
        }
    }

    #[test]
    fn the_roomiest_card_is_the_one_with_the_most_memory_of_its_own() {
        // As Windows lists them with no display on: the processor's graphics first.
        let (software, card) = (true, false);
        assert_eq!(roomiest(&[(485, card), (24516, card), (0, software)]), Some(1));
        assert_eq!(roomiest(&[(99999, software), (485, card)]), Some(1));
        assert_eq!(roomiest(&[(0, software)]), None);
    }

    #[test]
    fn only_a_radeon_of_the_9000_series_is_one() {
        let card = |vendor, device| Card { vendor, device, name: String::new(), memory_mb: 0 };
        assert!(card(0x1002, 0x7550).is_rx_9000(), "RX 9070 XT");
        assert!(!card(0x1002, 0x744c).is_rx_9000(), "RX 7900 XTX");
        assert!(!card(0x8086, 0x7550).is_rx_9000());
    }
}

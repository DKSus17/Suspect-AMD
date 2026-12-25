// SPDX-License-Identifier: GPL-3.0-or-later
//! The PC's facts this edition decides by: the Radeon the engine will use (never the processor's own
//! graphics where there is a card), its family, what it can really do, its memory and the budget Windows
//! gives, the driver, the screen, the processor and the RAM. Read with Windows' own APIs, read-only;
//! nothing is sent anywhere.

use serde::Serialize;
use windows::core::{Interface, HSTRING, PCWSTR};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::{EnumDisplaySettingsW, DEVMODEW, ENUM_CURRENT_SETTINGS};
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::Registry::{RegGetValueW, HKEY, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ};
use windows::Win32::System::SystemInformation::{
    GetLogicalProcessorInformation, GlobalMemoryStatusEx, RelationProcessorCore, MEMORYSTATUSEX, SYSTEM_LOGICAL_PROCESSOR_INFORMATION,
};

pub const AMD: u32 = 0x1002;
/// Only to tell a player with one of its cards which edition is theirs.
pub const NVIDIA: u32 = 0x10DE;
const MICROSOFT: u32 = 0x1414;

/// A Radeon family, as far as what is said and offered here depends on it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Arch {
    #[default]
    Unknown,
    /// Before RDNA 2 (RX 5000 and older): no mesh shaders, the engine does not run.
    Older,
    /// RX 6000.
    Rdna2,
    /// RX 7000.
    Rdna3,
    /// The graphics of the Ryzen AI processors.
    Rdna35,
    /// RX 9000.
    Rdna4,
}

impl Arch {
    pub fn name(self) -> &'static str {
        match self {
            Arch::Unknown => "",
            Arch::Older => "GCN / Vega / RDNA 1",
            Arch::Rdna2 => "RDNA 2",
            Arch::Rdna3 => "RDNA 3",
            Arch::Rdna35 => "RDNA 3.5",
            Arch::Rdna4 => "RDNA 4",
        }
    }
}

/// The family and whether it is a processor's own graphics, by PCI device id (the public list, pci-ids.ucw.cz) and
/// by the name for what the ids leave open. The ids between these ranges are AMD's cards without a picture (Instinct).
pub fn family_of(device_id: u32, name: &str) -> (Arch, bool) {
    match device_id {
        // An RX 7600M XT in the middle of the RX 6000's ids.
        0x73F0 | 0x7440..=0x749F => (Arch::Rdna3, false),
        0x73A0..=0x73FF | 0x7420..=0x743F => (Arch::Rdna2, false),
        0x7550..=0x759F => (Arch::Rdna4, false),
        0x7310..=0x736F | 0x6600..=0x6FFF => (Arch::Older, false),
        0x13C0 | 0x1435 | 0x1506 | 0x163F | 0x164D | 0x164E | 0x1681 => (Arch::Rdna2, true),
        0x15BF | 0x15C8 | 0x1900 | 0x1901 => (Arch::Rdna3, true),
        0x1114 | 0x150E | 0x1586 | 0x1902 => (Arch::Rdna35, true),
        0x15D8 | 0x15DD | 0x1636 | 0x1638 | 0x164C => (Arch::Older, true),
        _ => by_name(name),
    }
}

fn by_name(name: &str) -> (Arch, bool) {
    let upper = name.to_ascii_uppercase();
    let words: Vec<&str> = upper.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let digits = |w: &str| w.chars().take_while(char::is_ascii_digit).collect::<String>();
    if let Some(model) = words.iter().position(|w| *w == "RX").and_then(|at| words.get(at + 1)) {
        let n = digits(model);
        let family = match (n.len(), n.as_bytes().first()) {
            (4, Some(b'6')) => Arch::Rdna2,
            (4, Some(b'7')) => Arch::Rdna3,
            (4, Some(b'9')) => Arch::Rdna4,
            (4, Some(b'5')) | (3, _) => Arch::Older,
            _ if *model == "VEGA" => Arch::Older,
            _ => Arch::Unknown,
        };
        return (family, false);
    }
    if !words.contains(&"RADEON") {
        return (Arch::Unknown, false);
    }
    // "Radeon 780M Graphics", "Radeon 8060S Graphics": the processors' own say their generation.
    let own = words.iter().find_map(|w| {
        let n = digits(w);
        let family = match (n.len(), &w[n.len()..], n.as_bytes().first()) {
            (3, "M", Some(b'6')) => Arch::Rdna2,
            (3, "M", Some(b'7')) => Arch::Rdna3,
            (3, "M", Some(b'8')) | (4, "S", Some(b'8')) => Arch::Rdna35,
            _ => return None,
        };
        Some((family, true))
    });
    // "Radeon(TM) Graphics" is any of several generations: what Direct3D says of it decides.
    own.unwrap_or((Arch::Unknown, words.contains(&"GRAPHICS")))
}

/// One graphics card of the PC.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Card {
    pub index: u32,
    pub name: String,
    pub vendor: u32,
    pub device: u32,
    pub vram_mb: u64,
    pub shared_mb: u64,
    /// What Windows lets a program use of the card now (0: not known).
    pub budget_mb: u64,
    /// Windows' own number for the driver, `32.0.21045.35002`.
    pub driver: String,
    /// The release of AMD Software the driver came in, `26.12.1`, as its installer notes it; "" where it says none.
    /// The number above does not tell it: AMD numbers its branches apart.
    pub release: String,
    pub arch: Arch,
    pub arch_name: &'static str,
    /// The processor's own graphics.
    pub integrated: bool,
    pub feature_level_12: bool,
    pub mesh_shaders: bool,
    /// 10 or 11 for DXR 1.0/1.1, 0 without ray tracing.
    pub ray_tracing: u32,
    pub shader_model: String,
    /// The processor sees all of the card's memory (Resizable BAR, AMD's Smart Access Memory).
    pub rebar: bool,
}

/// What the player can be offered: only what this card and this system really do.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Features {
    /// "ok"; "unsupported" (a Radeon without what the engine needs, before the RX 6000); "nvidia" (the PC's card is
    /// NVIDIA's: that edition is another download) or "no_radeon".
    pub verdict: &'static str,
    pub ray_tracing: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Pc {
    /// The card the engine will use: the Radeon with the most memory, a card before the processor's own graphics.
    pub card: Option<Card>,
    pub others: Vec<Card>,
    pub hybrid: bool,
    pub features: Features,
    pub width: u32,
    pub height: u32,
    pub refresh: u32,
    pub cpu: String,
    pub cores: u32,
    pub threads: u32,
    pub ram_mb: u64,
    pub free_ram_mb: u64,
    pub commit_free_mb: u64,
    pub windows: String,
}

/// The card this edition runs on. A processor's own Radeon graphics count only where there is no card at all: not
/// beside another Radeon, whatever memory they are given, nor beside an NVIDIA card, whose edition is the other one.
pub fn pick(cards: &[Card]) -> Option<usize> {
    let other_maker = cards.iter().any(|c| c.vendor == NVIDIA);
    let fits = |c: &Card| c.vendor == AMD && !(c.integrated && other_maker);
    cards.iter().enumerate().filter(|(_, c)| fits(c)).max_by_key(|(i, c)| (!c.integrated, c.vram_mb, std::cmp::Reverse(*i))).map(|(i, _)| i)
}

/// `others`: the cards that are not the one picked.
pub fn features(card: Option<&Card>, others: &[Card]) -> Features {
    let Some(c) = card else {
        let verdict = if others.iter().any(|o| o.vendor == NVIDIA) { "nvidia" } else { "no_radeon" };
        return Features { verdict, ..Features::default() };
    };
    let runs = c.feature_level_12 && c.mesh_shaders && c.arch != Arch::Older;
    Features { verdict: if runs { "ok" } else { "unsupported" }, ray_tracing: runs && c.ray_tracing >= 10 }
}

/// The release of AMD Software this edition recommends (16 December 2026).
pub const RECOMMENDED: &str = "26.12.1";

/// `26.12.1` in its three numbers, whatever follows them.
fn release_key(text: &str) -> Option<[u32; 3]> {
    let mut parts = text.trim().split(|c: char| !c.is_ascii_digit()).map(|n| n.parse().ok());
    Some([parts.next()??, parts.next()??, parts.next()??])
}

/// How the driver stands against [`RECOMMENDED`]: "ok", "old", or "unknown" where the release is not noted. Two
/// numbers of Windows' are never compared: AMD's branches (one for RDNA 1 and 2, one from RDNA 3) count apart.
pub fn driver_state(card: &Card) -> &'static str {
    match (release_key(&card.release), release_key(RECOMMENDED)) {
        (Some(has), Some(wanted)) => {
            if has >= wanted {
                "ok"
            } else {
                "old"
            }
        }
        _ => "unknown",
    }
}

/// Where Windows keeps what each display driver's installer noted, one numbered key a card.
const DISPLAY_CLASS: &str = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";

/// The release AMD's installer noted for this card.
fn release_of(device_id: u32) -> String {
    let wanted = format!("ven_{AMD:04x}&dev_{device_id:04x}");
    (0..32)
        .map(|n| format!(r"{DISPLAY_CLASS}\{n:04}"))
        .find(|key| reg_string(HKEY_LOCAL_MACHINE, key, "MatchingDeviceId").is_some_and(|id| id.to_ascii_lowercase().contains(&wanted)))
        .and_then(|key| reg_string(HKEY_LOCAL_MACHINE, &key, "RadeonSoftwareVersion"))
        .filter(|text| release_key(text).is_some())
        .unwrap_or_default()
}

pub(crate) fn reg_string(key: HKEY, sub: &str, value: &str) -> Option<String> {
    let (sub, value) = (HSTRING::from(sub), HSTRING::from(value));
    let mut buf = [0u16; 512];
    let mut size = (buf.len() * 2) as u32;
    // SAFETY: the buffer and its size in bytes are ours and live through the call.
    let r = unsafe { RegGetValueW(key, &sub, &value, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut size)) };
    if r != ERROR_SUCCESS {
        return None;
    }
    let len = (size as usize / 2).min(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]).trim_end_matches('\0').trim().to_string())
}

pub(crate) fn reg_dword(key: HKEY, sub: &str, value: &str) -> Option<u32> {
    let (sub, value) = (HSTRING::from(sub), HSTRING::from(value));
    let (mut v, mut size) = (0u32, 4u32);
    // SAFETY: a u32 and its size in bytes, ours for the call.
    let r = unsafe { RegGetValueW(key, &sub, &value, RRF_RT_REG_DWORD, None, Some((&mut v as *mut u32).cast()), Some(&mut size)) };
    (r == ERROR_SUCCESS).then_some(v)
}

/// Asks a D3D12 device for one feature structure.
///
/// # Safety
/// `T` is the structure `feature` documents.
unsafe fn ask<T: Copy>(device: &ID3D12Device, feature: D3D12_FEATURE, mut data: T) -> Option<T> {
    // SAFETY: the caller's contract; the structure and its size are ours.
    unsafe { device.CheckFeatureSupport(feature, (&mut data as *mut T).cast(), std::mem::size_of::<T>() as u32) }.ok().map(|()| data)
}

/// Fills in what Direct3D 12 says of the card (a device is made and dropped at once).
fn capabilities(adapter: &IDXGIAdapter1, card: &mut Card) {
    let mut device: Option<ID3D12Device> = None;
    // SAFETY: plain COM calls with owned results; each structure is the one its feature takes.
    unsafe {
        if D3D12CreateDevice(adapter, D3D_FEATURE_LEVEL_12_0, &mut device).is_err() {
            return;
        }
        let Some(device) = device else { return };
        card.feature_level_12 = true;
        if let Some(o) = ask(&device, D3D12_FEATURE_D3D12_OPTIONS7, D3D12_FEATURE_DATA_D3D12_OPTIONS7::default()) {
            card.mesh_shaders = o.MeshShaderTier != D3D12_MESH_SHADER_TIER_NOT_SUPPORTED;
        }
        if let Some(o) = ask(&device, D3D12_FEATURE_D3D12_OPTIONS5, D3D12_FEATURE_DATA_D3D12_OPTIONS5::default()) {
            card.ray_tracing = o.RaytracingTier.0 as u32;
        }
        // Windows' own word for graphics that share the PC's memory.
        if let Some(o) = ask(&device, D3D12_FEATURE_ARCHITECTURE, D3D12_FEATURE_DATA_ARCHITECTURE::default()) {
            card.integrated = o.UMA.as_bool();
        }
        if let Some(o) = ask(&device, D3D12_FEATURE_D3D12_OPTIONS16, D3D12_FEATURE_DATA_D3D12_OPTIONS16::default()) {
            card.rebar = o.GPUUploadHeapSupported.as_bool();
        }
        // A runtime that does not know a model refuses the question: asked from the highest down.
        for model in [0x69, 0x68, 0x67, 0x66, 0x65, 0x60] {
            let asked = D3D12_FEATURE_DATA_SHADER_MODEL { HighestShaderModel: D3D_SHADER_MODEL(model) };
            if let Some(m) = ask(&device, D3D12_FEATURE_SHADER_MODEL, asked) {
                card.shader_model = format!("{}.{}", m.HighestShaderModel.0 >> 4, m.HighestShaderModel.0 & 0xf);
                break;
            }
        }
    }
}

/// Every graphics card with a driver of its own, in DXGI's order. `deep`: also ask Direct3D 12.
pub fn cards(deep: bool) -> Vec<Card> {
    let mut out: Vec<Card> = Vec::new();
    // SAFETY: plain COM calls on interfaces we own; descriptions are copied out.
    unsafe {
        let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else { return out };
        for i in 0.. {
            let Ok(adapter) = factory.EnumAdapters1(i) else { break };
            let Ok(desc) = adapter.GetDesc1() else { continue };
            if desc.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 || desc.VendorId == MICROSOFT {
                continue;
            }
            let end = desc.Description.iter().position(|&c| c == 0).unwrap_or(desc.Description.len());
            let mut card = Card {
                index: i,
                name: String::from_utf16_lossy(&desc.Description[..end]).trim().to_string(),
                vendor: desc.VendorId,
                device: desc.DeviceId,
                vram_mb: desc.DedicatedVideoMemory as u64 >> 20,
                shared_mb: desc.SharedSystemMemory as u64 >> 20,
                ..Card::default()
            };
            if out.iter().any(|o| o.vendor == card.vendor && o.device == card.device && o.name == card.name) {
                continue;
            }
            if let Ok(v) = adapter.CheckInterfaceSupport(&IDXGIDevice::IID) {
                let v = v as u64;
                let parts = [(v >> 48) as u16, (v >> 32) as u16, (v >> 16) as u16, v as u16];
                card.driver = parts.map(|p| p.to_string()).join(".");
            }
            if card.vendor == AMD {
                (card.arch, card.integrated) = family_of(card.device, &card.name);
                card.arch_name = card.arch.name();
                card.release = release_of(card.device);
            }
            if let Ok(a3) = adapter.cast::<IDXGIAdapter3>() {
                let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
                if a3.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut info).is_ok() {
                    card.budget_mb = info.Budget >> 20;
                }
            }
            if deep && card.vendor == AMD {
                capabilities(&adapter, &mut card);
            }
            out.push(card);
        }
    }
    out
}

fn cores_threads() -> (u32, u32) {
    let threads = std::thread::available_parallelism().map_or(0, |n| n.get() as u32);
    let mut len = 0u32;
    // SAFETY: the first call only asks for the size.
    let _ = unsafe { GetLogicalProcessorInformation(None, &mut len) };
    let item = std::mem::size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION>() as u32;
    let mut items = vec![SYSTEM_LOGICAL_PROCESSOR_INFORMATION::default(); (len / item) as usize + 1];
    // SAFETY: `items` holds at least `len` bytes.
    if len == 0 || unsafe { GetLogicalProcessorInformation(Some(items.as_mut_ptr()), &mut len) }.is_err() {
        return (0, threads);
    }
    let used = ((len / item) as usize).min(items.len());
    (items[..used].iter().filter(|i| i.Relationship == RelationProcessorCore).count() as u32, threads)
}

/// Total RAM, free RAM and what the system still lets programs commit, in MiB.
pub fn memory_now() -> Option<(u64, u64, u64)> {
    let mut mem = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: our structure with its length set.
    unsafe { GlobalMemoryStatusEx(&mut mem) }.ok()?;
    Some((mem.ullTotalPhys >> 20, mem.ullAvailPhys >> 20, mem.ullAvailPageFile >> 20))
}

/// The bytes free for this user and the size of the disk `path` is or would be on.
pub fn disk(path: &std::path::Path) -> Option<(u64, u64)> {
    let mut at = path;
    while !at.exists() {
        at = at.parent()?;
    }
    let p = HSTRING::from(at.as_os_str());
    let (mut free, mut total) = (0u64, 0u64);
    // SAFETY: a path string and two out values, ours for the call.
    unsafe { GetDiskFreeSpaceExW(&p, Some(&mut free), Some(&mut total), None) }.ok()?;
    Some((free, total))
}

pub fn free_gb(path: &std::path::Path) -> Option<u64> {
    disk(path).map(|(free, _)| free >> 30)
}

pub fn read() -> Pc {
    let mut cards = cards(true);
    let mut pc = Pc::default();
    let picked = pick(&cards).map(|i| cards.remove(i));
    pc.hybrid = picked.is_some() && !cards.is_empty();
    pc.others = cards;
    pc.features = features(picked.as_ref(), &pc.others);
    pc.card = picked;
    let mut mode = DEVMODEW { dmSize: std::mem::size_of::<DEVMODEW>() as u16, ..Default::default() };
    // SAFETY: the primary display's current mode into our structure.
    if unsafe { EnumDisplaySettingsW(PCWSTR::null(), ENUM_CURRENT_SETTINGS, &mut mode) }.as_bool() {
        (pc.width, pc.height, pc.refresh) = (mode.dmPelsWidth, mode.dmPelsHeight, mode.dmDisplayFrequency);
    }
    pc.cpu = reg_string(HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString").unwrap_or_default();
    (pc.cores, pc.threads) = cores_threads();
    if let Some((total, free, commit)) = memory_now() {
        (pc.ram_mb, pc.free_ram_mb, pc.commit_free_mb) = (total, free, commit);
    }
    let nt = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let build = reg_string(HKEY_LOCAL_MACHINE, nt, "CurrentBuild").unwrap_or_default();
    pc.windows = match reg_dword(HKEY_LOCAL_MACHINE, nt, "UBR") {
        Some(ubr) if !build.is_empty() => format!("{build}.{ubr}"),
        _ => build,
    };
    pc
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A card as Direct3D describes one of its family.
    pub(crate) fn card(name: &str, device: u32, vram_mb: u64) -> Card {
        let (arch, integrated) = family_of(device, name);
        let runs = arch >= Arch::Rdna2;
        Card { name: name.into(), vendor: AMD, device, vram_mb, arch, arch_name: arch.name(), integrated, feature_level_12: true, mesh_shaders: runs, ray_tracing: if runs { 11 } else { 0 }, ..Card::default() }
    }

    /// The PC with that card alone.
    pub(crate) fn pc(card: Card) -> Pc {
        Pc { features: features(Some(&card), &[]), card: Some(card), width: 1920, height: 1080, threads: 12, ram_mb: 32_000, ..Pc::default() }
    }

    fn nvidia(name: &str) -> Card {
        Card { name: name.into(), vendor: NVIDIA, vram_mb: 8192, feature_level_12: true, mesh_shaders: true, ray_tracing: 11, ..Card::default() }
    }

    #[test]
    fn should_tell_the_family_by_device_id_and_then_by_name() {
        for (id, name, want) in [
            (0x73BF, "AMD Radeon RX 6800 XT", (Arch::Rdna2, false)),
            (0x73FF, "AMD Radeon RX 6600", (Arch::Rdna2, false)),
            (0x743F, "AMD Radeon RX 6400", (Arch::Rdna2, false)),
            (0x73F0, "AMD Radeon RX 7600M XT", (Arch::Rdna3, false)),
            (0x744C, "AMD Radeon RX 7900 XTX", (Arch::Rdna3, false)),
            (0x747E, "AMD Radeon RX 7800 XT", (Arch::Rdna3, false)),
            (0x7480, "AMD Radeon RX 7600", (Arch::Rdna3, false)),
            (0x7550, "AMD Radeon RX 9070 XT", (Arch::Rdna4, false)),
            (0x7590, "AMD Radeon RX 9060 XT", (Arch::Rdna4, false)),
            (0x731F, "AMD Radeon RX 5700 XT", (Arch::Older, false)),
            (0x67DF, "Radeon RX 580 Series", (Arch::Older, false)),
            (0x164E, "AMD Radeon(TM) Graphics", (Arch::Rdna2, true)),
            (0x15BF, "AMD Radeon 780M Graphics", (Arch::Rdna3, true)),
            (0x1586, "AMD Radeon(TM) 8060S Graphics", (Arch::Rdna35, true)),
            (0x1638, "AMD Radeon(TM) Graphics", (Arch::Older, true)),
            // Ids not in the list: by the name.
            (0x9999, "AMD Radeon RX 6950 XT", (Arch::Rdna2, false)),
            (0x9999, "AMD Radeon RX 7700", (Arch::Rdna3, false)),
            (0x9999, "AMD Radeon RX 9080 XT", (Arch::Rdna4, false)),
            (0x9999, "AMD Radeon RX 5500M", (Arch::Older, false)),
            (0x9999, "Radeon RX Vega 64", (Arch::Older, false)),
            (0x9999, "AMD Radeon 680M", (Arch::Rdna2, true)),
            (0x9999, "AMD Radeon(TM) 890M Graphics", (Arch::Rdna35, true)),
            (0x9999, "AMD Radeon(TM) Graphics", (Arch::Unknown, true)),
            (0x9999, "AMD Radeon RX 10900", (Arch::Unknown, false)),
            // No picture comes out of these.
            (0x74A1, "AMD Instinct MI300X", (Arch::Unknown, false)),
        ] {
            assert_eq!(family_of(id, name), want, "{id:x} {name}");
        }
    }

    #[test]
    fn should_take_a_card_before_the_processors_own_graphics() {
        let own = card("AMD Radeon(TM) Graphics", 0x164E, 512);
        let cards = [own.clone(), card("AMD Radeon RX 7800 XT", 0x747E, 16_368)];
        assert_eq!(pick(&cards), Some(1));
        // A Ryzen AI Max may be given more memory than the card beside it has.
        let cards = [card("AMD Radeon RX 7600", 0x7480, 8176), card("AMD Radeon(TM) 8060S Graphics", 0x1586, 65_536)];
        assert_eq!(pick(&cards), Some(0));
        let two = [card("AMD Radeon RX 6600", 0x73FF, 8176), card("AMD Radeon RX 9070", 0x7550, 16_304)];
        assert_eq!(pick(&two), Some(1), "of two cards the one with more memory");
        assert_eq!(pick(std::slice::from_ref(&own)), Some(0), "alone they are what there is");
        // With a Radeon card beside it, NVIDIA's is not this edition's.
        assert_eq!(pick(&[nvidia("NVIDIA GeForce RTX 3070"), card("AMD Radeon RX 6600", 0x73FF, 8176)]), Some(1));
    }

    #[test]
    fn should_say_which_edition_is_for_a_pc_without_a_radeon_card() {
        let laptop = [card("AMD Radeon(TM) Graphics", 0x1638, 512), nvidia("NVIDIA GeForce RTX 3060 Laptop GPU")];
        for cards in [&laptop[..], &laptop[1..]] {
            assert_eq!(pick(cards), None);
            assert_eq!(features(None, cards).verdict, "nvidia");
        }
        assert_eq!(features(None, &[]).verdict, "no_radeon");
        assert_eq!(features(None, &[Card { vendor: 0x8086, ..Card::default() }]).verdict, "no_radeon");
    }

    #[test]
    fn should_run_from_the_rx_6000_on() {
        let of = |name: &str, id: u32| features(Some(&card(name, id, 8192)), &[]);
        for (name, id) in [("AMD Radeon RX 6600", 0x73FF), ("AMD Radeon RX 7900 XTX", 0x744C), ("AMD Radeon RX 9070 XT", 0x7550), ("AMD Radeon 780M Graphics", 0x15BF)] {
            assert_eq!(of(name, id), Features { verdict: "ok", ray_tracing: true }, "{name}");
        }
        assert_eq!(of("AMD Radeon RX 5700 XT", 0x731F), Features { verdict: "unsupported", ray_tracing: false });
        // A family not known yet goes by what Direct3D says of it.
        let mut new = card("AMD Radeon RX 10900", 0x9999, 24_000);
        assert_eq!(features(Some(&new), &[]).verdict, "unsupported");
        (new.mesh_shaders, new.ray_tracing) = (true, 11);
        assert_eq!(features(Some(&new), &[]), Features { verdict: "ok", ray_tracing: true });
    }

    #[test]
    fn should_compare_the_driver_only_by_its_release() {
        let of = |release: &str, driver: &str| driver_state(&Card { release: release.into(), driver: driver.into(), ..Card::default() });
        for (release, want) in [("26.12.1", "ok"), ("26.12.2", "ok"), ("27.1.1", "ok"), ("26.11.2", "old"), ("25.12.1", "old"), ("26.12.1 (WHQL)", "ok"), ("", "unknown"), ("Adrenalin", "unknown"), ("26.12", "unknown")] {
            assert_eq!(of(release, "32.0.21045.35002"), want, "{release}");
        }
        assert_eq!((of("", "32.0.21045.35002"), of("", "32.0.32031.5009")), ("unknown", "unknown"), "a number of Windows' tells no release");
        assert!(release_key(RECOMMENDED).is_some());
    }

    /// Reads this PC (run with --ignored).
    #[test]
    #[ignore]
    fn reads_this_pc() {
        println!("{:#?}", read());
    }
}

use super::layout::*;
use super::*;
use crate::scene::{Area, Item, Part, Weight, measure};
use crate::theme;

fn setting(label: &str, control: Control) -> Row {
    Row::Setting(Setting { label: label.into(), control, changed: false, tag: None })
}

fn page() -> SettingsView {
    let mut rows = vec![
        Row::Heading { title: "Image quality".into(), note: None, major: false },
        setting("Upscaling", Control::Stepper { value: "FSR".into(), index: 1, count: 4 }),
        setting("HDR", Control::Switch(true)),
        setting("Peak brightness", Control::Slider { value: "1000 nits".into(), fraction: 0.5 }),
        setting("Special ability", Control::Key { text: "CapsLock, Mouse4".into(), listening: false }),
        setting("Reset mouse and keyboard", Control::Button("Reset".into())),
        setting("Resolution", Control::Fixed("1920\u{00D7}1080".into())),
    ];
    rows.extend(vec![setting("Shadows", Control::Switch(false)); 10]);
    rows.push(Row::Heading {
        title: "Engine overrides".into(),
        note: Some("Some settings can break the picture. ".repeat(3)),
        major: true,
    });
    rows.extend(vec![setting("Sun shadows", Control::Switch(true)); 12]);
    SettingsView {
        version: "0.7.8".into(),
        percent: 100,
        tabs: ["Graphics", "Display", "Controls", "Key bindings", "Advanced"].map(|name| Tab { name: name.into(), icon: '\u{E713}' }).into(),
        tab: 0,
        limiter: None,
        fps: None,
        vram: Some(Vram::default()),
        rows,
        selected: 1,
        scroll: 0.0,
        info: Info {
            title: "Resolution of the upscaling's input".into(),
            notice: None,
            about: "A long description of how the picture changes. ".repeat(12),
            facts: vec![("Applies".into(), "Next start".into()), ("Default".into(), "On".into())],
            reset: true,
        },
        status: None,
        hints: vec![],
        hover: None,
    }
}

fn place(view: &SettingsView, index: usize) -> Area {
    let list = List::new(view);
    let (_, row, _) = list.visible_rows().find(|(i, _, _)| *i == index).unwrap();
    let Row::Setting(setting) = &view.rows[index] else { panic!("expected setting") };
    control(&setting.control, row.center().y)
}

fn inside(a: Area, b: Area) -> bool {
    a.x >= b.x && a.y >= b.y && a.right() <= b.right() && a.bottom() <= b.bottom()
}

#[test]
fn the_drawer_is_as_high_as_the_picture_at_every_size() {
    let mut view = page();
    assert_eq!(view.size(), Size::new(950.0, 1080.0));
    for percent in [75, 90, 100, 115] {
        view.percent = percent;
        let (size, room) = (view.size(), list(&view));
        assert!((size.height * percent as f32 / 100.0 - 1080.0).abs() < 0.01);
        assert!(room.h > 440.0 && room.right() < edge(room.bottom(), size.height), "{percent}: {}", room.h);
        let help = Help::new(&view);
        assert!(help.area.y > room.bottom() && help.area.right() < edge(help.area.bottom(), size.height));
        assert!(bar(&view).right() < edge(room.bottom(), size.height));
        let p = view.draw(1080.0 / size.height);
        assert_eq!(p.height, 1080);
        assert_eq!((p.alpha[p.alpha.len() - 1], p.alpha[0]), (0, 255), "the cut side and the picture's corner");
    }
    // An option read from a file by hand.
    view.percent = 0;
    assert_eq!(view.size().height, 1440.0);
}

#[test]
fn pointer_hits_controls_before_their_rows() {
    let view = page();
    let mut below = LOGO.bottom();
    for (i, name) in view.tabs.iter().enumerate() {
        let a = tab(&view, i);
        assert!(a.y >= below && a.right() < LEFT);
        assert!(measure(&name.name, 14.5, Weight::Bold) <= a.w - 85.0);
        assert_eq!(view.target(a.center()), Some(Target::Tab(i)));
        below = a.bottom();
    }
    let field = place(&view, 1);
    let [previous, next] = arrows(field);
    let help = Help::new(&view);
    assert_eq!(help.facts.len(), view.info.facts.len());
    assert_eq!(help.about.len(), 7);
    assert!(help.about.last().unwrap().ends_with('\u{2026}'));
    assert!(help.fact(0) + 8.0 < note(&view) - 8.0);
    assert!(inside(help.reset.unwrap(), Area { y: help.area.y - 4.0, ..help.area }));
    for (bounds, expected) in [
        (CLOSE, Target::Close),
        (previous, Target::Previous(1)),
        (next, Target::Next(1)),
        (field, Target::Row(1)),
        (place(&view, 2), Target::Switch(2)),
        (place(&view, 3), Target::Slider(3, 0.5)),
        (place(&view, 4), Target::Press(4)),
        (place(&view, 5), Target::Press(5)),
        (place(&view, 6), Target::Row(6)),
        (help.reset.unwrap(), Target::Reset),
        (List::new(&view).thumb().unwrap(), Target::Scrollbar(0.0)),
    ] {
        assert!(bounds.h >= 24.0, "{expected:?}");
        assert_eq!(view.target(bounds.center()), Some(expected));
    }
    let room = list(&view);
    assert_eq!(view.target(Point::new(-1.0, room.y)), None);
    assert_eq!(view.target(Point::new(LEFT, room.y + 16.0)), None, "a heading");
    assert_eq!(view.target(LOGO.center()), None);
}

/// The first choice has nothing before it, the last nothing after it.
#[test]
fn a_stepper_offers_only_what_there_is() {
    let mut view = page();
    let field = place(&view, 1);
    for (index, count) in [(0, 4), (3, 4), (0, 1), (0, 0)] {
        if let Row::Setting(s) = &mut view.rows[1] {
            s.control = Control::Stepper { value: "FSR".into(), index, count };
        }
        let [previous, next] = arrows(field).map(|a| view.target(a.center()));
        assert_eq!(previous, Some(if index > 0 { Target::Previous(1) } else { Target::Row(1) }));
        assert_eq!(next, Some(if index + 1 < count { Target::Next(1) } else { Target::Row(1) }));
    }
}

#[test]
fn long_values_leave_room_for_the_label_tag_and_mark() {
    let mut setting = Setting {
        label: "Texture distance, medium mat.".into(),
        control: Control::Fixed("1920\u{00D7}1080".into()),
        changed: true,
        tag: Some("Next start".into()),
    };
    let bounds = control(&setting.control, 0.0);
    assert_eq!(label(&setting, bounds, Weight::Semibold).text, setting.label);
    let tag = measure(&tag_text(&setting).unwrap(), TAG, Weight::Bold);
    for value in ["Match the game's own", "On, as the game asks for it, always"] {
        for value in [
            Control::Stepper { value: value.into(), index: 1, count: 3 }, Control::Fixed(value.into()),
            Control::Button(value.repeat(3)), Control::Key { text: value.into(), listening: false },
        ] {
            setting.control = value;
            setting.label = "Texture distance, medium mat.".repeat(4);
            let bounds = control(&setting.control, 0.0);
            let short = label(&setting, bounds, Weight::Semibold);
            assert!(short.text.ends_with('\u{2026}'));
            assert!(short.mark.unwrap() + MARK < bounds.x);
            assert!(short.under && short.tag.unwrap() + tag < bounds.x);
            // Beside a short name.
            setting.label = "HDR".into();
            let short = label(&setting, bounds, Weight::Semibold);
            assert!(!short.under && short.mark.unwrap() + MARK < short.tag.unwrap() && short.tag.unwrap() + tag < bounds.x);
        }
    }
    // The name comes before the tag: that goes under it, and the name stays whole.
    let setting = Setting {
        label: "Frame generation type".into(),
        control: Control::Stepper { value: "FSR".into(), index: 0, count: 3 },
        changed: true,
        tag: Some("Restart required".into()),
    };
    let named = label(&setting, control(&setting.control, 0.0), Weight::Semibold);
    assert!(named.under && named.text == setting.label);
    let mut view = page();
    let track = place(&view, 3);
    if let Row::Setting(s) = &mut view.rows[3] {
        s.control = Control::Slider { value: "400 nits".into(), fraction: 0.0 };
    }
    assert_eq!(place(&view, 3), track);
}

#[test]
fn a_notice_stays_whole_and_never_pushes_the_facts_or_reset_out() {
    let mut view = page();
    let notice = "Frame generation was not loaded when the game started. Turn on Unlock frame generation in the \
                  launcher, then restart the game. To use frame generation now, pick FSR.";
    view.info.title = "Frame generation type".into();
    view.info.notice = Some(notice.into());
    view.info.facts = ["Applies", "Generating now", "Ready now", "Default"].map(|f| (f.into(), "FSR".into())).into();
    for (about, shown) in [("Short.".to_owned(), true), ("A long description. ".repeat(18), false)] {
        view.info.about = about;
        let help = Help::new(&view);
        assert_eq!(help.notice.join(" "), notice);
        assert_eq!(!help.about.is_empty(), shown);
        assert_eq!(help.facts.len(), 4);
        let last = help.facts.last().unwrap().2;
        assert!(help.fact(last) + 8.0 < note(&view) - 8.0);
        assert_eq!(view.target(help.reset.unwrap().center()), Some(Target::Reset));
    }
    // A warning tag uses the warning colour, and only then.
    view.info = Info::default();
    for warn in [false, true] {
        if let Row::Setting(s) = &mut view.rows[1] {
            s.tag = Some(Tag { text: "Restart required".into(), warn });
        }
        assert_eq!(view.draw(1.0).pixels.contains(&theme::WRONG), warn);
    }
}

#[test]
fn partial_rows_only_receive_hits_inside_the_clip() {
    let mut view = page();
    let room = list(&view);
    let switch = place(&view, 2).center();
    view.scroll = switch.y - room.y;
    assert_eq!(view.target(Point::new(switch.x, room.y - 1.0)), None);
    assert_eq!(view.target(Point::new(switch.x, room.y + 1.0)), Some(Target::Switch(2)));
    let bottom = place(&view, 14).center();
    view.scroll += bottom.y - room.bottom();
    assert_eq!(view.target(Point::new(bottom.x, room.bottom() - 1.0)), Some(Target::Switch(14)));
    assert_eq!(view.target(Point::new(bottom.x, room.bottom())), None);
}

/// The rows' room ends where it is said to, whatever is scrolled over its ends.
#[test]
fn nothing_of_the_list_is_drawn_outside_its_room() {
    let mut view = page();
    view.info = Info::default();
    let room = list(&view);
    let before = view.draw(1.0);
    for scroll in [17.0, 60.0, view.scroll_most() - 21.0] {
        view.scroll = scroll;
        let p = view.draw(1.0);
        for y in 0..p.height {
            let row = |p: &Picture| p.pixels[(y * p.width) as usize..((y + 1) * p.width) as usize].to_vec();
            let within = (room.y..room.bottom()).contains(&(y as f32));
            assert!(within || row(&p) == row(&before), "line {y} at {scroll}");
        }
    }
}

#[test]
fn drag_continues_outside_the_control_and_clamps_at_either_end() {
    let mut view = page();
    let x = place(&view, 3).center().x;
    let size = view.size();
    let before = Point::new(-100.0, -100.0);
    let after = Point::new(size.width + 100.0, size.height + 100.0);
    view.scroll = view.scroll_most();
    assert_eq!(view.slider_fraction(3, before), 0.0);
    assert_eq!(view.slider_fraction(3, Point::new(x, after.y)), 0.5);
    assert_eq!(view.slider_fraction(3, after), 1.0);
    assert_eq!(view.scroll_at(before), 0.0);
    assert_eq!(view.scroll_at(after), view.scroll);
    view.scroll *= 0.4;
    let thumb = List::new(&view).thumb().unwrap();
    assert!((view.scroll_at(thumb.center()) - view.scroll).abs() < 0.001);
    assert!(matches!(view.target(Point::new(bar(&view).x + 0.5, thumb.y)), Some(Target::Scrollbar(_))));
}

#[test]
fn navigation_keeps_each_row_and_its_heading_visible() {
    let mut view = page();
    let (most, room) = (view.scroll_most(), list(&view));
    for start in [0.0, most * 0.5, most] {
        for i in 0..view.rows.len() {
            view.scroll = start;
            view.scroll = view.scroll_to(i);
            let list = List::new(&view);
            let (_, row, _) = list.visible_rows().find(|(n, _, _)| *n == i).unwrap();
            assert!(row.y >= room.y && row.bottom() <= room.bottom());
            if i > 0 && matches!(view.rows[i - 1], Row::Heading { .. }) {
                let (_, heading, _) = list.visible_rows().find(|(n, _, _)| *n == i - 1).unwrap();
                assert!(heading.y >= room.y);
            }
            assert_eq!(view.scroll_to(i), view.scroll);
        }
    }
    assert_eq!(view.scroll_to(1), 0.0);
    view.scroll = 0.0;
    assert_eq!(view.scroll_to(view.rows.len() - 1), most);
}

#[test]
fn empty_page_has_no_scroll_or_row_targets() {
    let mut view = page();
    view.rows.clear();
    view.tabs.clear();
    view.info = Info::default();
    view.vram = None;
    view.scroll = 100.0;
    let (room, bar) = (list(&view), bar(&view));
    assert_eq!(view.scroll_most(), 0.0);
    assert_eq!(view.scroll_at(bar.center()), 0.0);
    assert_eq!(view.scroll_to(0), 0.0);
    assert_eq!(view.slider_fraction(0, room.center()), 0.0);
    for at in [room, bar, LOGO] {
        assert_eq!(view.target(at.center()), None);
    }
    assert_eq!(view.draw(1.0).width, view.size().width as u32);
}

/// What was just done is told whole on two lines where one is too short for it, clear of the help and of the keys.
#[test]
fn a_long_status_has_a_second_line() {
    let of = |text: &str| {
        let mut view = page();
        view.info.about = "What it does.".into();
        view.status = Some(Status { text: text.into(), problem: true });
        let scene = draw::panel(&view, 100);
        let lines: Vec<(f32, String)> = scene.items.iter().filter_map(|item| match item {
            Item::Text { y, text, .. } => Some((*y, text.clone())),
            Item::Flow { y, parts, .. } => parts.iter().find_map(|part| match part {
                Part::Text { text, .. } => Some((*y, text.clone())),
                _ => None,
            }),
            _ => None,
        }).filter(|(y, _)| *y > Help::new(&view).area.bottom() && *y < keys(&view)).collect();
        (lines, view.cut_words())
    };
    let (short, cut) = of("Upscaling: saved.");
    assert_eq!((short, cut), (vec![(note(&page()), "Upscaling: saved.".to_owned())], vec![]));
    let long = "No se pudieron guardar los ajustes. Comprueba el acceso al archivo e int\u{E9}ntalo de nuevo.";
    let (lines, cut) = of(long);
    assert_eq!((lines.len(), cut), (2, vec![]), "{lines:?}");
    assert_eq!(format!("{} {}", lines[0].1, lines[1].1), long);
    let (first, second) = (lines[0].0, lines[1].0);
    assert!(first - 7.0 > Help::new(&page()).area.bottom() - 4.0 && second - first >= 15.0 && second + 7.0 < keys(&page()) - 10.0);
    assert_eq!(of(&long.repeat(3)).1.len(), 1, "what is longer still ends in an ellipsis");
}

/// The header says whose engine this is, and each text has its place.
#[test]
fn the_header_names_the_edition_and_its_figures() {
    let mut view = page();
    view.fps = Some(62.0);
    view.vram = Some(Vram { used: 6 << 30, target: Some(7 << 30), budget: 8 << 30, pools: vec![] });
    let texts = |view: &SettingsView| draw::panel(view, 100).texts();
    let said = texts(&view);
    for text in ["VICTORY SUSPECT", "AMD Edition v0.7.8", "62", "FPS", "16.1", "6.0", "/ 7.0 GB", "Graphics", "Key bindings", "IMAGE QUALITY"] {
        assert!(said.lines().any(|line| line == text), "{text} in {said}");
    }
    for word in crate::OTHERS {
        assert!(!said.to_lowercase().contains(word), "{word}");
    }
    for fps in [None, Some(0.0), Some(f32::NAN), Some(f32::INFINITY)] {
        view.fps = fps;
        assert!(!texts(&view).contains("FPS"));
    }
}

#[test]
fn menu_hud_and_notices_share_background_opacity() {
    use crate::{Notice, PerfView};
    let progress = Notice::Progress {
        headline: "Preparing shaders".into(), detail: None, done: Some((1, 2)), warning: None,
    };
    let strip = PerfView { fps: Some(60.0), frames_ms: vec![16.7; 120], ..Default::default() };
    let sheet = PerfView { full: Some(Box::default()), ..strip.clone() };
    for (opacity, alpha) in [(40, 102), (80, 204), (100, 255)] {
        for p in [strip.draw_with_opacity(1.0, opacity), sheet.draw_with_opacity(1.0, opacity), progress.draw_with_opacity(1.0, 520.0, opacity)] {
            assert_eq!(p.alpha[p.alpha.len() - 1], 0);
            assert!(p.alpha.iter().filter(|&&a| a == alpha).count() > p.alpha.len() / 4);
            for ink in [&[theme::WHITE][..], &[theme::ACCENT, theme::ACCENT_MARK]] {
                assert!(p.pixels.iter().zip(&p.alpha).any(|(rgb, &a)| a == 255 && ink.contains(rgb)),
                    "{opacity}, width {}, ink {ink:?}", p.width);
            }
        }
        // The menu lets more of the game through at its cut side than where the words are.
        let p = page().draw_with_opacity(1.0, opacity);
        let (left, right) = (p.alpha[(p.width * 1000 + 4) as usize], p.alpha[(p.width * 10 + 925) as usize]);
        assert!(left >= alpha && right <= alpha && (opacity == 100) == ((left, right) == (255, 255)), "{opacity}: {left}, {right}");
        assert!(p.pixels.iter().zip(&p.alpha).any(|(&rgb, &a)| a == 255 && rgb == theme::WHITE));
    }
}

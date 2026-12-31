use super::{app::App, comparison::comparison_terms, layout::draw, result::format_rate};
use crate::calculator::Inputs;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend, style::Color};

fn enter(app: &mut App, keys: impl IntoIterator<Item = KeyCode>) {
    for code in keys {
        assert!(!app.key(KeyEvent::new(code, KeyModifiers::NONE)));
    }
}

fn screen(app: &App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| draw(frame, app)).unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .chunks(usize::from(width))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn both_rates_cross_zero_but_stop_before_minus_one_hundred() {
    let mut app = App::new(None);
    enter(&mut app, [KeyCode::Char('6')]);
    for index in [1, 2] {
        enter(&mut app, [KeyCode::Tab, KeyCode::Char('0'), KeyCode::Down]);
        assert_eq!(app.value(index), Some(-0.1));
        enter(&mut app, [KeyCode::Up]);
        assert_eq!(app.fields[index], "0");
        enter(&mut app, "-99.9".chars().map(KeyCode::Char));
        enter(&mut app, [KeyCode::Down]);
        assert_eq!(app.value(index), Some(-99.9));
    }
    assert!(screen(&app, 79, 25).contains("6.0000"));
    enter(&mut app, "-100".chars().map(KeyCode::Char));
    assert!(app.inputs().is_none());
    assert!(screen(&app, 79, 25).contains("-100%"));
}

#[test]
fn aligned_inputs_keep_the_cursor_on_the_edited_digit() {
    let mut terminal = Terminal::new(TestBackend::new(79, 25)).unwrap();
    let mut app = App::new(None);
    app.fields[1] = "3.3".into();
    enter(&mut app, "6.72".chars().map(KeyCode::Char));
    enter(&mut app, [KeyCode::Left]);
    terminal.draw(|frame| draw(frame, &app)).unwrap();
    let cursor = terminal.get_cursor_position().unwrap();
    let buf = terminal.backend().buffer();
    assert_eq!(buf[cursor].symbol(), "2");
    assert_eq!(buf[(cursor.x, 6)].symbol(), "1");
    let legend = &buf.content[12 * 79..12 * 79 + 40];
    assert!(
        legend[..20]
            .iter()
            .any(|cell| cell.symbol() == "高" && cell.fg == Color::LightBlue)
    );
    assert!(
        legend[20..]
            .iter()
            .any(|cell| cell.symbol() == "高" && cell.fg == Color::LightRed)
    );
}

#[test]
fn curve_colors_follow_the_rate_above_and_below_the_selected_point() {
    for (fx, left, right) in [
        (3.3, Color::LightBlue, Color::LightRed),
        (1.0, Color::LightRed, Color::LightBlue),
        (1.7, Color::Cyan, Color::Cyan),
    ] {
        let app = App::new(Some(Inputs {
            current_rate: 6.72,
            fx_rate_percent: fx,
            cny_rate_percent: 1.7,
            years: 2.67,
        }));
        let mut terminal = Terminal::new(TestBackend::new(79, 25)).unwrap();
        terminal.draw(|frame| draw(frame, &app)).unwrap();
        let cells = &terminal.backend().buffer().content;
        let marker = cells.iter().position(|cell| cell.symbol() == "●").unwrap();
        assert_eq!(cells[marker].fg, Color::LightYellow);
        let mut counts = [0, 0];
        for (index, cell) in cells.iter().enumerate() {
            if ('\u{2801}'..='\u{28ff}').contains(&cell.symbol().chars().next().unwrap()) {
                let side = usize::from(index % 79 >= marker % 79);
                assert_eq!(cell.fg, [left, right][side]);
                counts[side] += 1;
            }
        }
        assert!(counts.iter().all(|&count| count > 0));
    }
}

#[test]
fn curve_tracks_actual_years_while_table_highlights_nearest_term() {
    let mut terminal = Terminal::new(TestBackend::new(79, 25)).unwrap();
    for (years, nearest) in [
        (0.25, 0.5),
        (1.5, 1.0),
        (1.75, 2.0),
        (2.0, 2.0),
        (2.5, 2.0),
        (2.75, 3.0),
        (3.0, 3.0),
        (3.25, 3.0),
        (4.0, 3.0),
        (4.25, 5.0),
        (5.0, 5.0),
        (5.25, 5.0),
        (5.5, 5.0),
        (5.75, 6.0),
        (8.0, 8.0),
        (10.0, 10.0),
        (10.25, 10.0),
        (20.0, 20.0),
    ] {
        let inputs = Inputs {
            current_rate: 6.72,
            fx_rate_percent: 3.3,
            cny_rate_percent: 1.7,
            years,
        };
        let app = App::new(Some(inputs));
        terminal.draw(|frame| draw(frame, &app)).unwrap();
        let buf = terminal.backend().buffer();
        let rows: Vec<_> = buf.content.chunks(79).collect();
        assert_eq!(rows[3][23].bg, Color::Cyan);
        for (i, term) in comparison_terms(years).into_iter().enumerate() {
            let label = if term == 0.5 {
                "半年".to_string()
            } else {
                format!("{term}年")
            };
            let tick = rows[12]
                .windows(label.chars().count() + 1)
                .find(|cells| {
                    cells[0].symbol() != " "
                        && cells
                            .iter()
                            .map(|c| c.symbol())
                            .collect::<String>()
                            .replace(' ', "")
                            == label
                })
                .unwrap();
            assert_eq!(tick[0].fg == Color::LightYellow, term == years);
            let row = rows[16 + i]
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>();
            assert!(row.starts_with(&format!("│ {term} 年")));
            assert!(row.contains(&format_rate(inputs.break_even_rate(term))));
            assert_eq!(rows[16 + i][2].fg == Color::LightYellow, term == nearest);
        }
        let marker = buf
            .content
            .iter()
            .position(|cell| cell.symbol() == "●")
            .unwrap();
        let tick_x = |digit: &str| {
            rows[12]
                .iter()
                .position(|cell| cell.symbol() == digit)
                .unwrap()
                + 1
        };
        if years == 2.5 || years == 4.0 {
            let (left, right) = if years == 2.5 { ("2", "3") } else { ("3", "5") };
            assert!((2 * (marker % 79)).abs_diff(tick_x(left) + tick_x(right)) <= 1);
        }
        if years == 8.0 {
            assert_eq!(marker % 79, tick_x("8"));
        }
        let result = rows[10]
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(result.contains(&format_rate(inputs.break_even_rate(years))));
    }
}

#[test]
fn wide_layout_shows_a_live_curve_and_term_bars() {
    let mut app = App::new(Some(Inputs {
        current_rate: 6.67,
        fx_rate_percent: 3.3,
        cny_rate_percent: 2.0,
        years: 2.0,
    }));
    let wide = screen(&app, 79, 25);
    assert!(
        wide.chars()
            .any(|ch| ('\u{2801}'..='\u{28ff}').contains(&ch))
    );
    assert!(wide.contains("6.6700"));
    assert_eq!(wide.matches("6.5032").count(), 2);
    assert_eq!(wide.matches("6.4213").count(), 2);
    assert!(wide.contains("━━"));
    assert_eq!(screen(&app, 75, 25).matches("6.5032").count(), 2);
    enter(&mut app, [KeyCode::Tab, KeyCode::Char('2')]);
    let flat = screen(&app, 76, 16);
    assert_eq!(flat.matches("6.6700").count(), 2);
    enter(&mut app, [KeyCode::Down]);
    let rising = screen(&app, 76, 23);
    assert!(rising.contains("+0.10%"));
    enter(&mut app, [KeyCode::Backspace]);
    let empty = screen(&app, 79, 25);
    assert!(!empty.contains("6.6700") && !empty.contains("━━"));
}

#[test]
fn editing_updates_results_and_clearing_invalidates_them() {
    let mut app = App::new(None);
    for (field, value) in ["6.70", "3.3", "2.0", "3"].into_iter().enumerate() {
        if field > 0 {
            enter(&mut app, [KeyCode::Tab]);
        }
        enter(&mut app, value.chars().map(KeyCode::Char));
    }
    let full_screen = screen(&app, 60, 24);
    assert!(full_screen.contains("6.4502"));
    assert!(full_screen.contains("3.73%"));
    assert!(full_screen.contains("6.6157"));
    let compact_screen = screen(&app, 44, 16);
    assert!(compact_screen.contains("6.4502"));
    assert!(compact_screen.contains("Esc / Q"));
    enter(&mut app, [KeyCode::Backspace]);
    let invalid_screen = screen(&app, 60, 24);
    assert!(invalid_screen.contains("须") && !invalid_screen.contains("6.4502"));
    assert!(app.key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)));
}

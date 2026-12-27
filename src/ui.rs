//! Draws the interactive view.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Cell, Clear, Paragraph, Row, Table, Wrap},
};

use crate::{
    app::{App, Level, Mode, Sort},
    kill::Target,
    list::{UNKNOWN, cells},
};

const HELP: [(&str, &str); 10] = [
    ("↑/↓ or k/j", "move"),
    ("PgUp/PgDn, g/G", "jump"),
    ("/", "filter by port, process, user…"),
    ("s", "change sort order"),
    ("p", "show TCP, UDP or both"),
    ("x or Enter", "kill process (asks first)"),
    ("X", "force kill (asks first)"),
    ("r", "refresh now"),
    ("Esc", "clear filter, or quit"),
    ("q", "quit"),
];

const HAT: Color = Color::Indexed(130);
const FUR: Color = Color::Indexed(104);
const SKIN: Color = Color::Indexed(211);
const GLASS: Color = Color::Indexed(153);
const DIRT: Color = Color::Indexed(173);

/// The mole from `artwork/logo.png`: hat, magnifying glass and molehill.
const LOGO: [&[(&str, Color)]; 7] = [
    &[("        _____", HAT)],
    &[("     __|_____|__", HAT)],
    &[("    '-._______.-'", HAT)],
    &[
        (" .-.", GLASS),
        ("  / ", FUR),
        ("o   o", Color::Reset),
        (" \\", FUR),
    ],
    &[
        ("(   )", GLASS),
        ("=", Color::Reset),
        ("(  ", FUR),
        ("(_)", SKIN),
        ("  )", FUR),
        ("=", Color::Reset),
    ],
    &[
        (" '-'", GLASS),
        ("\\", HAT),
        ("  \\  ", FUR),
        ("v", SKIN),
        ("  /", FUR),
    ],
    &[
        ("~~^~~", DIRT),
        ("\\", HAT),
        ("(\")", SKIN),
        ("~~~", DIRT),
        ("(\")", SKIN),
        ("~^~~", DIRT),
    ],
];
const LOGO_WIDTH: u16 = 19;
/// Smaller terminals need the space for the ports.
const MIN_SIZE_FOR_LOGO: (u16, u16) = (60, 22);

pub fn draw(frame: &mut Frame, app: &mut App) {
    let (min_width, min_height) = MIN_SIZE_FOR_LOGO;
    let show_logo = frame.area().width >= min_width && frame.area().height >= min_height;
    let [header, table, detail, footer] = Layout::vertical([
        Constraint::Length(if show_logo { LOGO.len() as u16 } else { 0 }),
        Constraint::Min(4),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    if show_logo {
        draw_header(frame, app, header);
    }
    draw_table(frame, app, table);
    draw_detail(frame, app, detail);
    draw_footer(frame, app, footer);
    match &app.mode {
        Mode::Confirm { target, force } => draw_confirm(frame, target, *force),
        Mode::Help => draw_help(frame),
        Mode::Normal | Mode::Filter => {}
    }
}

fn draw_header(frame: &mut Frame, app: &App, area: Rect) {
    let [logo, _, about] = Layout::horizontal([
        Constraint::Length(LOGO_WIDTH),
        Constraint::Length(3),
        Constraint::Min(0),
    ])
    .areas(area);
    let lines = LOGO
        .map(|line| Line::from_iter(line.iter().map(|&(text, color)| Span::from(text).fg(color))));
    frame.render_widget(Text::from_iter(lines), logo);

    let exposed = app.count(|entry| entry.is_exposed());
    let about_lines = Text::from(vec![
        Line::default(),
        Line::default(),
        Line::from(vec![
            "portmole".bold().cyan(),
            concat!(" ", env!("CARGO_PKG_VERSION")).dark_gray(),
        ]),
        Line::from(env!("CARGO_PKG_DESCRIPTION")),
        Line::default(),
        Line::from(vec![
            exposed.to_string().yellow().bold(),
            " listening on the network, ".into(),
            (app.total() - exposed).to_string().green().bold(),
            " local only".into(),
        ]),
    ]);
    frame.render_widget(about_lines, about);
}

fn draw_table(frame: &mut Frame, app: &mut App, area: Rect) {
    let count = if app.visible.len() == app.total() {
        format!(" {} ", app.total())
    } else {
        format!(" {} of {} ", app.visible.len(), app.total())
    };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Color::DarkGray)
        .title(Line::from(vec![
            " Occupied Ports".bold().cyan(),
            count.into(),
        ]))
        .title(
            Line::from(format!(
                " {} · by {} ",
                app.protocol.label(),
                app.sort.label()
            ))
            .right_aligned(),
        );

    if app.visible.is_empty() {
        let text = if app.total() == 0 {
            "No occupied ports"
        } else {
            "Nothing matches the filter"
        };
        frame.render_widget(Paragraph::new(text).centered().block(block), area);
        return;
    }

    let sorted = match app.sort {
        Sort::Port => 0,
        Sort::Pid => 3,
        Sort::Process => 4,
        Sort::User => 5,
    };
    let headers = [
        "PORT", "PROTO", "ADDRESS", "PID", "PROCESS", "USER", "COMMAND",
    ];
    let header = Row::new(headers.iter().enumerate().map(|(column, title)| {
        if column == sorted {
            Cell::from(format!("{title}▾")).cyan()
        } else {
            Cell::from(*title)
        }
    }))
    .bold();

    let rows: Vec<_> = app
        .visible
        .iter()
        .map(|entry| (entry, cells(entry)))
        .collect();
    let width = |column: usize, max: usize| {
        let widest = rows
            .iter()
            .map(|(_, cells)| cells[column].chars().count())
            .max()
            .unwrap_or(0);
        // Leaves room for the title and its sort marker.
        Constraint::Length(widest.max(headers[column].len() + 1).min(max) as u16)
    };
    let widths = [
        width(0, 6),
        width(1, 6),
        width(2, 39),
        width(3, 10),
        width(4, 24),
        width(5, 16),
        Constraint::Min(10),
    ];
    let rows = rows.iter().map(|(entry, cells)| {
        Row::new(cells.iter().enumerate().map(|(column, text)| {
            let style = match column {
                _ if text == UNKNOWN => Color::DarkGray.into(),
                0 => Style::from(Color::Cyan).bold(),
                2 if entry.is_exposed() => Color::Yellow.into(),
                2 => Color::Green.into(),
                4 => Color::Magenta.into(),
                6 => Color::DarkGray.into(),
                _ => Style::new(),
            };
            Cell::from(text.as_str()).style(style)
        }))
    });
    let table = Table::new(rows, widths)
        .header(header)
        .column_spacing(2)
        .row_highlight_style(Modifier::REVERSED)
        .block(block);
    frame.render_stateful_widget(table, area, &mut app.table);
}

/// One line about the selected row: who can reach it, and the full command.
fn draw_detail(frame: &mut Frame, app: &App, area: Rect) {
    let Some(entry) = app.selected() else {
        return;
    };
    let reach = if entry.is_exposed() {
        "listening on the network".yellow()
    } else {
        "this machine only".green()
    };
    let command = match &entry.command {
        Some(command) => command.as_str().into(),
        None => "process hidden, needs elevated privileges".dark_gray(),
    };
    let socket = format!(" {} ", entry.socket());
    let line = Line::from(vec![socket.bold(), reach, "  ".into(), command]);
    frame.render_widget(line, area);
}

fn draw_footer(frame: &mut Frame, app: &App, area: Rect) {
    if app.mode == Mode::Filter {
        let line = Line::from(vec![" /".cyan().bold(), app.filter.as_str().into()]);
        let cursor = area.x + (line.width() as u16).min(area.width.saturating_sub(1));
        frame.render_widget(line, area);
        frame.set_cursor_position((cursor, area.y));
        return;
    }
    if let Some(status) = &app.status {
        let color = match status.level {
            Level::Info => Color::Yellow,
            Level::Success => Color::Green,
            Level::Error => Color::Red,
        };
        frame.render_widget(Line::from(format!(" {}", status.text)).fg(color), area);
        return;
    }

    let mut spans = vec![Span::from(" ")];
    if !app.filter.is_empty() {
        spans.extend([
            "filter: ".dark_gray(),
            app.filter.as_str().yellow(),
            "  Esc".cyan(),
            " clear  ".into(),
        ]);
    }
    for (key, action) in [
        ("x", "kill"),
        ("/", "filter"),
        ("s", "sort"),
        ("p", "protocol"),
        ("?", "help"),
        ("q", "quit"),
    ] {
        spans.extend([key.cyan(), format!(" {action}  ").into()]);
    }
    frame.render_widget(Line::from(spans), area);
}

fn draw_confirm(frame: &mut Frame, target: &Target, force: bool) {
    let text = Text::from(vec![
        Line::from(vec![
            if force { "Force kill " } else { "Kill " }.into(),
            target.name.as_str().magenta().bold(),
            format!(" (PID {})?", target.pid).into(),
        ]),
        Line::from(format!("Frees {}", target.ports.join(", "))),
        Line::default(),
        Line::from(vec![
            "y".red().bold(),
            " yes   ".into(),
            "n".cyan().bold(),
            " no".into(),
        ]),
    ]);
    popup(frame, " Confirm ", Color::Red, text, 56);
}

fn draw_help(frame: &mut Frame) {
    let lines =
        HELP.map(|(key, action)| Line::from(vec![format!("{key:<16}").cyan(), action.into()]));
    popup(frame, " Keys ", Color::Cyan, Text::from(lines.to_vec()), 52);
}

fn popup(frame: &mut Frame, title: &str, color: Color, text: Text, width: u16) {
    let width = width.min(frame.area().width);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(color)
        .title(title.bold());
    let inner = width.saturating_sub(2).max(1) as usize;
    // Wrapping at words can need one more line than the character count says.
    let height: usize = text
        .lines
        .iter()
        .map(|line| match line.width() {
            width if width <= inner => 1,
            width => width.div_ceil(inner) + 1,
        })
        .sum();
    let area = frame.area().centered(
        Constraint::Length(width),
        Constraint::Length((height as u16).saturating_add(2)),
    );
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(text).wrap(Wrap { trim: false }).block(block),
        area,
    );
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend};

    use super::*;
    use crate::app::tests::{app, press};

    fn render(app: &mut App, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| draw(frame, app)).unwrap();
        terminal.backend().to_string()
    }

    #[test]
    fn shows_ports_and_details() {
        let screen = render(&mut app(), 100, 12);
        for text in [
            "Occupied Ports 3",
            "PORT▾",
            "3000",
            "avahi",
            "this machine only",
        ] {
            assert!(screen.contains(text), "missing {text:?} in\n{screen}");
        }
    }

    #[test]
    fn shows_filter_and_dialogs() {
        let mut app = app();
        press(&mut app, "/node");
        assert!(render(&mut app, 100, 12).contains("1 of 3"));
        press(&mut app, "\nx");
        let screen = render(&mut app, 100, 12);
        assert!(screen.contains("Kill node (PID 30)?"), "{screen}");
        assert!(screen.contains("Frees TCP 3000"), "{screen}");
        press(&mut app, "n?");
        assert!(render(&mut app, 100, 14).contains("force kill"));
    }

    #[test]
    fn shows_the_logo_only_where_there_is_room() {
        for line in LOGO {
            let width: usize = line.iter().map(|(text, _)| text.len()).sum();
            assert!(width <= LOGO_WIDTH as usize);
        }
        let screen = render(&mut app(), 80, 24);
        assert!(screen.contains("(   )=(  (_)  )="), "{screen}");
        assert!(screen.contains("0 listening on the network, 3 local only"));
        assert!(!render(&mut app(), 80, 21).contains("(_)"));
        assert!(!render(&mut app(), 59, 24).contains("(_)"));
    }

    #[test]
    fn survives_tiny_terminals() {
        for (width, height) in [(1, 1), (5, 3), (20, 5)] {
            for keys in ["", "/x", "\x1bx", "n?"] {
                let mut app = app();
                press(&mut app, keys);
                render(&mut app, width, height);
            }
        }
    }
}

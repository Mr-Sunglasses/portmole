//! State and key handling of the interactive view. Drawing lives in `ui`.

use std::time::{Duration, Instant};

use anyhow::Result;
use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    widgets::TableState,
};

use crate::{
    kill::{GRACE_PERIOD, Target},
    logo::{self, Mood},
    ports::{PortEntry, ProtocolFilter, Scanner},
    ui,
};

const STATUS_DURATION: Duration = Duration::from_secs(5);
/// How often to check on a process that was asked to exit.
const KILL_POLL: Duration = Duration::from_millis(100);
const PAGE: u16 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Port,
    Process,
    Pid,
    User,
}

impl Sort {
    fn next(self) -> Self {
        match self {
            Self::Port => Self::Process,
            Self::Process => Self::Pid,
            Self::Pid => Self::User,
            Self::User => Self::Port,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Port => "port",
            Self::Process => "process",
            Self::Pid => "PID",
            Self::User => "user",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Mode {
    Normal,
    /// Typing into the filter.
    Filter,
    Confirm {
        target: Target,
        force: bool,
    },
    Help,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Info,
    Success,
    Error,
}

pub struct Status {
    pub text: String,
    pub level: Level,
    since: Instant,
}

/// What the event loop has to do after a key press.
#[derive(Debug, PartialEq)]
pub enum Action {
    None,
    Quit,
    Refresh,
    Kill { target: Target, force: bool },
}

pub struct App {
    entries: Vec<PortEntry>,
    /// The filtered and sorted rows on screen.
    pub visible: Vec<PortEntry>,
    pub table: TableState,
    pub filter: String,
    pub protocol: ProtocolFilter,
    pub sort: Sort,
    pub mode: Mode,
    pub status: Option<Status>,
    /// A process we signalled and are waiting on.
    dying: Option<(Target, Instant)>,
    /// Set by `ui`, because there is nothing to animate without the logo.
    pub logo_visible: bool,
    /// When the animation started, unless it is turned off.
    animation: Option<Instant>,
}

impl App {
    pub fn new(filter: String, protocol: ProtocolFilter, animate: bool) -> Self {
        Self {
            entries: Vec::new(),
            visible: Vec::new(),
            table: TableState::default(),
            filter,
            protocol,
            sort: Sort::Port,
            mode: Mode::Normal,
            status: None,
            dying: None,
            logo_visible: false,
            animation: animate.then(Instant::now),
        }
    }

    pub fn run(
        mut self,
        terminal: &mut DefaultTerminal,
        scanner: &mut Scanner,
        interval: Duration,
    ) -> Result<()> {
        self.set_entries(scanner.scan()?);
        let mut last_scan = Instant::now();
        loop {
            if self
                .status
                .as_ref()
                .is_some_and(|status| status.since.elapsed() >= STATUS_DURATION)
            {
                self.status = None;
            }
            terminal.draw(|frame| ui::draw(frame, &mut self))?;

            let mut timeout = interval.saturating_sub(last_scan.elapsed());
            if self.dying.is_some() {
                timeout = timeout.min(KILL_POLL);
            }
            if self.logo_visible
                && let Some(elapsed) = self.animation_time()
            {
                timeout = timeout.min(logo::until_next_frame(elapsed));
            }
            let mut refresh = false;
            if event::poll(timeout)?
                && let Event::Key(key) = event::read()?
                && key.kind != KeyEventKind::Release
            {
                match self.on_key(key) {
                    Action::None => {}
                    Action::Quit => return Ok(()),
                    Action::Refresh => refresh = true,
                    Action::Kill { target, force } => self.kill(scanner, target, force),
                }
            }

            refresh |= self.check_dying(scanner);
            if refresh || last_scan.elapsed() >= interval {
                match scanner.scan() {
                    Ok(entries) => self.set_entries(entries),
                    Err(error) => self.set_status(Level::Error, format!("{error:#}")),
                }
                last_scan = Instant::now();
            }
        }
    }

    fn kill(&mut self, scanner: &mut Scanner, target: Target, force: bool) {
        match scanner.kill(&target, force) {
            Ok(()) => {
                self.set_status(
                    Level::Info,
                    format!("Waiting for {} (PID {}) to exit…", target.name, target.pid),
                );
                self.dying = Some((target, Instant::now()));
            }
            Err(error) => self.set_status(Level::Error, error.to_string()),
        }
    }

    /// Follows up on a kill; returns whether the port list is now out of date.
    fn check_dying(&mut self, scanner: &mut Scanner) -> bool {
        let Some((target, since)) = &self.dying else {
            return false;
        };
        let (level, text) = if !scanner.is_alive(target) {
            let text = format!(
                "Killed {} (PID {}), freed {}",
                target.name,
                target.pid,
                target.ports.join(", ")
            );
            (Level::Success, text)
        } else if since.elapsed() >= GRACE_PERIOD {
            let text = format!(
                "{} (PID {}) is still running, press X to force kill",
                target.name, target.pid
            );
            (Level::Error, text)
        } else {
            return false;
        };
        self.dying = None;
        self.set_status(level, text);
        true
    }

    fn set_status(&mut self, level: Level, text: String) {
        self.status = Some(Status {
            text,
            level,
            since: Instant::now(),
        });
    }

    pub fn set_entries(&mut self, entries: Vec<PortEntry>) {
        self.entries = entries;
        self.update_visible();
    }

    pub fn selected(&self) -> Option<&PortEntry> {
        self.visible.get(self.table.selected()?)
    }

    pub fn animation_time(&self) -> Option<Duration> {
        self.animation.map(|started| started.elapsed())
    }

    pub fn mood(&self) -> Mood {
        match &self.status {
            _ if self.dying.is_some() => Mood::Busy,
            Some(status) if status.level == Level::Success => Mood::Happy,
            Some(status) if status.level == Level::Error => Mood::Upset,
            _ => Mood::Idle,
        }
    }

    pub fn total(&self) -> usize {
        self.entries.len()
    }

    /// Counts all ports, whether or not the filter shows them.
    pub fn count(&self, predicate: impl Fn(&PortEntry) -> bool) -> usize {
        self.entries.iter().filter(|entry| predicate(entry)).count()
    }

    /// Reapplies filter and sort, keeping the same port selected if it is
    /// still there.
    fn update_visible(&mut self) {
        let selected = self.selected().map(PortEntry::key);
        self.visible = self
            .entries
            .iter()
            .filter(|entry| self.protocol.matches(entry.protocol) && entry.matches(&self.filter))
            .cloned()
            .collect();

        // Entries arrive sorted by port and these sorts are stable. Unknown
        // values go last.
        let name =
            |name: &Option<String>| (name.is_none(), name.as_ref().map(|n| n.to_lowercase()));
        match self.sort {
            Sort::Port => {}
            Sort::Process => self
                .visible
                .sort_by_cached_key(|entry| name(&entry.process)),
            Sort::Pid => self
                .visible
                .sort_by_key(|entry| (entry.pid.is_none(), entry.pid)),
            Sort::User => self.visible.sort_by_cached_key(|entry| name(&entry.user)),
        }

        let index = selected
            .and_then(|key| self.visible.iter().position(|entry| entry.key() == key))
            .or(self.table.selected())
            .unwrap_or(0);
        self.table.select(match self.visible.len() {
            0 => None,
            len => Some(index.min(len - 1)),
        });
    }

    pub fn on_key(&mut self, key: KeyEvent) -> Action {
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            return match key.code {
                KeyCode::Char('c') => Action::Quit,
                _ => Action::None,
            };
        }
        match self.mode.clone() {
            Mode::Normal => return self.on_normal_key(key.code),
            Mode::Filter => match key.code {
                KeyCode::Enter => self.mode = Mode::Normal,
                KeyCode::Esc => {
                    self.mode = Mode::Normal;
                    self.set_filter(String::new());
                }
                KeyCode::Backspace => {
                    let mut filter = self.filter.clone();
                    filter.pop();
                    self.set_filter(filter);
                }
                KeyCode::Up => self.move_by(-1),
                KeyCode::Down => self.move_by(1),
                KeyCode::Char(c) => self.set_filter(format!("{}{c}", self.filter)),
                _ => {}
            },
            // Enter does not confirm: it opens this dialog, so a double press
            // would kill something by accident.
            Mode::Confirm { target, force } => match key.code {
                KeyCode::Char('y' | 'Y') => {
                    self.mode = Mode::Normal;
                    return Action::Kill { target, force };
                }
                KeyCode::Char('n' | 'N' | 'q') | KeyCode::Esc => self.mode = Mode::Normal,
                _ => {}
            },
            Mode::Help => self.mode = Mode::Normal,
        }
        Action::None
    }

    fn on_normal_key(&mut self, code: KeyCode) -> Action {
        match code {
            KeyCode::Char('q') => return Action::Quit,
            KeyCode::Esc if self.filter.is_empty() => return Action::Quit,
            KeyCode::Esc => self.set_filter(String::new()),
            KeyCode::Char('r') => return Action::Refresh,
            KeyCode::Char('j') | KeyCode::Down => self.move_by(1),
            KeyCode::Char('k') | KeyCode::Up => self.move_by(-1),
            KeyCode::PageDown => self.move_by(PAGE as isize),
            KeyCode::PageUp => self.move_by(-(PAGE as isize)),
            KeyCode::Char('g') | KeyCode::Home => self.move_by(isize::MIN),
            KeyCode::Char('G') | KeyCode::End => self.move_by(isize::MAX),
            KeyCode::Char('/') => self.mode = Mode::Filter,
            KeyCode::Char('?') => self.mode = Mode::Help,
            KeyCode::Char('s') => {
                self.sort = self.sort.next();
                self.update_visible();
            }
            KeyCode::Char('p') => {
                self.protocol = self.protocol.next();
                self.update_visible();
            }
            KeyCode::Char('x') | KeyCode::Enter | KeyCode::Delete => self.ask_to_kill(false),
            KeyCode::Char('X') => self.ask_to_kill(true),
            _ => {}
        }
        Action::None
    }

    fn set_filter(&mut self, filter: String) {
        self.filter = filter;
        self.update_visible();
    }

    fn move_by(&mut self, delta: isize) {
        if let Some(last) = self.visible.len().checked_sub(1) {
            let current = self.table.selected().unwrap_or(0);
            self.table
                .select(Some(current.saturating_add_signed(delta).min(last)));
        }
    }

    fn ask_to_kill(&mut self, force: bool) {
        let Some(entry) = self.selected() else {
            return;
        };
        match Target::new(entry, &self.entries) {
            Some(target) => self.mode = Mode::Confirm { target, force },
            None => {
                let owner = entry.user.as_deref().unwrap_or("another user");
                let text = format!(
                    "Port {} belongs to {owner}, run mole with elevated privileges to kill it",
                    entry.port
                );
                self.set_status(Level::Error, text);
            }
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::ports::{Protocol, tests::entry};

    pub fn app() -> App {
        let mut app = App::new(String::new(), ProtocolFilter::All, false);
        let mut dns = entry(5353, "avahi", 9);
        dns.protocol = Protocol::Udp;
        app.set_entries(vec![
            entry(3000, "node", 30),
            dns,
            entry(5432, "postgres", 20),
        ]);
        app
    }

    pub fn press(app: &mut App, keys: &str) -> Action {
        keys.chars().fold(Action::None, |_, c| {
            let code = match c {
                '\n' => KeyCode::Enter,
                '\x1b' => KeyCode::Esc,
                c => KeyCode::Char(c),
            };
            app.on_key(code.into())
        })
    }

    fn ports(app: &App) -> Vec<u16> {
        app.visible.iter().map(|entry| entry.port).collect()
    }

    #[test]
    fn moves_within_bounds() {
        let mut app = app();
        press(&mut app, "k");
        assert_eq!(app.selected().unwrap().port, 3000);
        press(&mut app, "jjjjj");
        assert_eq!(app.selected().unwrap().port, 5432);
        press(&mut app, "g");
        assert_eq!(app.selected().unwrap().port, 3000);
        press(&mut app, "G");
        assert_eq!(app.selected().unwrap().port, 5432);
    }

    #[test]
    fn filters_as_you_type_and_escape_clears() {
        let mut app = app();
        press(&mut app, "/post");
        assert_eq!(ports(&app), [5432]);
        // Letters that are shortcuts elsewhere are just text here.
        press(&mut app, "q");
        assert!(ports(&app).is_empty() && app.selected().is_none());
        assert_eq!(press(&mut app, "\n\x1b"), Action::None);
        assert_eq!(ports(&app).len(), 3);
        assert_eq!(press(&mut app, "\x1b"), Action::Quit);
    }

    #[test]
    fn sorts_and_filters_by_protocol() {
        let mut app = app();
        press(&mut app, "s");
        assert_eq!(ports(&app), [5353, 3000, 5432]);
        press(&mut app, "s");
        assert_eq!(ports(&app), [5353, 5432, 3000]);
        press(&mut app, "pp");
        assert_eq!(ports(&app), [5353]);
    }

    #[test]
    fn selection_follows_the_port_across_refreshes() {
        let mut app = app();
        press(&mut app, "G");
        let mut entries = app.entries.clone();
        entries.insert(0, entry(80, "nginx", 5));
        app.set_entries(entries);
        assert_eq!(app.selected().unwrap().port, 5432);
    }

    #[test]
    fn killing_needs_an_explicit_yes() {
        let mut app = app();
        assert_eq!(press(&mut app, "\n\n"), Action::None);
        assert!(matches!(app.mode, Mode::Confirm { force: false, .. }));
        assert_eq!(press(&mut app, "n"), Action::None);
        assert_eq!(app.mode, Mode::Normal);

        let Action::Kill { target, force } = press(&mut app, "Xy") else {
            panic!("expected a kill");
        };
        assert_eq!((target.pid, force), (30, true));
    }

    #[test]
    fn hidden_process_explains_itself_instead_of_killing() {
        let mut app = app();
        let mut hidden = entry(80, "nginx", 1);
        hidden.pid = None;
        app.set_entries(vec![hidden]);
        assert_eq!(press(&mut app, "x"), Action::None);
        assert_eq!(app.mode, Mode::Normal);
        assert_eq!(app.mood(), Mood::Upset);
        assert_eq!(app.status.unwrap().level, Level::Error);
    }
}

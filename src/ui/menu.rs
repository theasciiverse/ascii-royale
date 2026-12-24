//! The start screen: what `ascii-royale` shows when it is started without a
//! command. Nothing here touches the network until a networked line is
//! picked.

use std::time::Duration;

use anyhow::Result;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph, Wrap};
use ratatui::Frame;
use tokio::runtime::Runtime;
use tokio::task::JoinHandle;

use super::profile::{sanitize_name, Profile};
use super::tui::{centered, rgb, TITLE};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    Solo,
    Host,
    Join(String),
    Arena,
    Quit,
}

const LINES: [(&str, &str); 6] = [
    ("play here", "you against the bots, no network"),
    ("host a match", "you get a ticket to give to friends"),
    ("join a match", "with the ticket a friend gave you"),
    ("public arena", "strangers from everywhere, over the internet"),
    ("your name", ""),
    ("quit", ""),
];
const JOIN: usize = 2;
const NAME: usize = 4;

/// Kept between visits, so the menu comes back as it was.
pub struct Menu {
    selected: usize,
    pub bots: u8,
    /// What is being typed: a ticket on JOIN, a name on NAME.
    typing: Option<String>,
    /// Why the last attempt failed.
    pub notice: Option<String>,
}

impl Default for Menu {
    fn default() -> Self {
        Menu { selected: 0, bots: 9, typing: None, notice: None }
    }
}

impl Menu {
    pub fn run(&mut self, profile: &mut Profile) -> Result<Choice> {
        let mut terminal = ratatui::init();
        let choice = loop {
            if let Err(e) = terminal.draw(|f| self.draw(f, profile)) {
                break Err(e.into());
            }
            match event::read() {
                Ok(Event::Key(key)) if key.kind != KeyEventKind::Release => {
                    if key.code == KeyCode::Char('c')
                        && key.modifiers.contains(KeyModifiers::CONTROL)
                    {
                        break Ok(Choice::Quit);
                    }
                    if let Some(choice) = self.on_key(key.code, profile) {
                        break Ok(choice);
                    }
                }
                Ok(Event::Paste(text)) => {
                    if let Some(t) = &mut self.typing {
                        t.push_str(text.trim());
                    }
                }
                Ok(_) => {}
                Err(e) => break Err(e.into()),
            }
        };
        ratatui::restore();
        choice
    }

    fn on_key(&mut self, code: KeyCode, profile: &mut Profile) -> Option<Choice> {
        self.notice = None;
        if let Some(text) = &mut self.typing {
            match code {
                KeyCode::Esc => self.typing = None,
                KeyCode::Backspace => {
                    text.pop();
                }
                KeyCode::Char(c) if !c.is_whitespace() => {
                    if self.selected == JOIN || text.chars().count() < 12 {
                        text.push(c);
                    }
                }
                KeyCode::Enter => {
                    let text = self.typing.take().unwrap_or_default();
                    if text.is_empty() {
                        return None;
                    }
                    if self.selected == JOIN {
                        return Some(Choice::Join(text));
                    }
                    profile.name = sanitize_name(&text);
                    let _ = profile.save();
                }
                _ => {}
            }
            return None;
        }
        match code {
            KeyCode::Char('q') | KeyCode::Esc => return Some(Choice::Quit),
            KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('k') => {
                self.selected = (self.selected + LINES.len() - 1) % LINES.len();
            }
            KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('j') | KeyCode::Tab => {
                self.selected = (self.selected + 1) % LINES.len();
            }
            KeyCode::Left | KeyCode::Char('a') => self.bots = self.bots.saturating_sub(1).max(1),
            KeyCode::Right | KeyCode::Char('d') => self.bots = (self.bots + 1).min(15),
            KeyCode::Char(c @ '1'..='6') => {
                self.selected = c as usize - '1' as usize;
                return self.pick();
            }
            KeyCode::Enter | KeyCode::Char(' ') => return self.pick(),
            _ => {}
        }
        None
    }

    fn pick(&mut self) -> Option<Choice> {
        match self.selected {
            0 => Some(Choice::Solo),
            1 => Some(Choice::Host),
            JOIN | NAME => {
                self.typing = Some(String::new());
                None
            }
            3 => Some(Choice::Arena),
            _ => Some(Choice::Quit),
        }
    }

    fn draw(&self, f: &mut Frame, profile: &Profile) {
        let mut lines: Vec<Line> = vec![Line::raw("")];
        for row in TITLE {
            lines.push(Line::from(format!("{row:^66}").yellow().bold()));
        }
        lines.push(Line::raw(""));
        for (i, (name, about)) in LINES.iter().enumerate() {
            let on = i == self.selected;
            let head = format!("  {} {} {name:<14}", if on { ">" } else { " " }, i + 1);
            let mut row = vec![if on { head.yellow().bold() } else { head.into() }];
            match (&self.typing, i) {
                (Some(text), _) if on => {
                    // a ticket is 64 characters: show its end
                    let skip = text.chars().count().saturating_sub(42);
                    let tail: String = text.chars().skip(skip).collect();
                    row.push(format!("{tail}_").cyan());
                }
                (_, NAME) => row.push(Span::styled(
                    format!("@ {}", profile.name),
                    Style::new().fg(rgb(profile.color)).add_modifier(Modifier::BOLD),
                )),
                _ => row.push((*about).dark_gray()),
            }
            lines.push(Line::from(row));
        }
        lines.push(Line::raw(""));
        let bots = format!("{} bot{}", self.bots, if self.bots == 1 { "" } else { "s" });
        lines.push(Line::from(vec![
            "      bots when you play or host   ".dark_gray(),
            "< ".dark_gray(),
            bots.white().bold(),
            " >".dark_gray(),
        ]));
        lines.push(Line::raw(""));
        lines.push(match (&self.notice, &self.typing) {
            (Some(n), _) => Line::from(format!("  {n}").red()),
            (_, Some(_)) => Line::from("  enter to go on, esc to go back".dark_gray()),
            _ => Line::from("  up/down choose, enter go, left/right bots, q quit".dark_gray()),
        });
        let h = lines.len() as u16 + 3;
        let area = centered(f.area(), 70, h);
        f.render_widget(Clear, f.area());
        let p = Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(Block::bordered().title(" ascii-royale "));
        f.render_widget(p, area);
    }
}

/// Wait for a connection with something to look at, and a way out. None
/// when the player gives up.
pub fn wait<T: Send + 'static>(
    rt: &Runtime,
    what: &str,
    mut task: JoinHandle<Result<T>>,
) -> Result<Option<T>> {
    let mut terminal = ratatui::init();
    let mut tick = 0usize;
    let result = loop {
        if task.is_finished() {
            break match rt.block_on(&mut task) {
                Ok(r) => r.map(Some),
                Err(e) => Err(e.into()),
            };
        }
        let drawn = terminal.draw(|f| {
            let area = centered(f.area(), 50, 7);
            let p = Paragraph::new(vec![
                Line::raw(""),
                Line::from(what.to_string().fg(Color::Cyan)),
                Line::from(".".repeat(tick / 3 % 12 + 1).dark_gray()),
                Line::raw(""),
                Line::from("q to give up".dark_gray()),
            ])
            .centered()
            .block(Block::bordered().title(" ascii-royale "));
            f.render_widget(Clear, f.area());
            f.render_widget(p, area);
        });
        if let Err(e) = drawn {
            break Err(e.into());
        }
        tick += 1;
        match event::poll(Duration::from_millis(100)) {
            Ok(true) => {
                if let Ok(Event::Key(key)) = event::read() {
                    if key.kind == KeyEventKind::Press
                        && matches!(key.code, KeyCode::Char('q' | 'c') | KeyCode::Esc)
                    {
                        task.abort();
                        break Ok(None);
                    }
                }
            }
            Ok(false) => {}
            Err(e) => break Err(e.into()),
        }
    };
    ratatui::restore();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(m: &mut Menu, code: KeyCode) -> Option<Choice> {
        m.on_key(code, &mut Profile { name: "ann".into(), color: 0xffffff })
    }

    #[test]
    fn enter_plays_against_bots_first() {
        assert_eq!(press(&mut Menu::default(), KeyCode::Enter), Some(Choice::Solo));
    }

    #[test]
    fn a_ticket_is_typed_and_joined() {
        let mut m = Menu::default();
        assert_eq!(press(&mut m, KeyCode::Char('3')), None);
        for c in "abcq1".chars() {
            assert_eq!(press(&mut m, KeyCode::Char(c)), None);
        }
        assert_eq!(press(&mut m, KeyCode::Enter), Some(Choice::Join("abcq1".into())));
    }

    #[test]
    fn bots_stay_between_one_and_fifteen() {
        let mut m = Menu::default();
        (0..20).for_each(|_| assert_eq!(press(&mut m, KeyCode::Right), None));
        assert_eq!(m.bots, 15);
        (0..20).for_each(|_| assert_eq!(press(&mut m, KeyCode::Left), None));
        assert_eq!(m.bots, 1);
    }

    #[test]
    fn the_whole_menu_fits_80_by_24() {
        let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        let p = Profile { name: "ann".into(), color: 0xffffff };
        t.draw(|f| Menu::default().draw(f, &p)).unwrap();
        let text: String = t.backend().buffer().content().iter().map(|c| c.symbol()).collect();
        for want in ["play here", "public arena", "@ ann", "9 bots", "q quit"] {
            assert!(text.contains(want), "missing {want}");
        }
    }
}

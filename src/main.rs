// use ratatui;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::text::Text;
use ratatui::widgets::{Block, Borders, Paragraph};

mod styles;
use std::process::Command;
use styles::{ACTIVE_PANE_STYLE, DEFAULT_PANE_STYLE, DEFAULT_TEXT_STYLE, STATUS_BAR_STYLE};

mod diff;
use diff::get_changed_files;

mod layout;
use layout::LeftPane;

#[derive(PartialEq, Debug)]
enum Panel {
    LEFT,
    RIGHT,
}

struct AppState<'a> {
    active_panel: Panel,
    full_git_diff: String,
    // file_view: String,
    left_pane: LeftPane<'a>,
}

impl<'a> AppState<'a> {
    fn new(git_diff: String) -> Self {
        AppState {
            active_panel: Panel::LEFT,
            full_git_diff: git_diff,
            // file_view: get_changed_files(),
            left_pane: LeftPane::new(get_changed_files()),
        }
    }

    fn cycle_tru_panes(&mut self) {
        self.active_panel = match self.active_panel {
            Panel::LEFT => Panel::RIGHT,
            Panel::RIGHT => Panel::LEFT,
        };
    }

    fn handle_down(&mut self) {
        if self.active_panel == Panel::LEFT {
            self.left_pane.handle_down();
        }
    }

    fn handle_up(&mut self) {
        if self.active_panel == Panel::LEFT {
            self.left_pane.handle_up();
        }
    }
}

fn handle_events(app_state: &mut AppState) -> std::io::Result<bool> {
    match event::read()? {
        Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
            KeyCode::Tab => app_state.cycle_tru_panes(),
            KeyCode::Char('j') => app_state.handle_down(),
            KeyCode::Char('k') => app_state.handle_up(),
            KeyCode::Char('q') => return Ok(true),
            // handle other key events
            _ => {}
        },
        // handle other events
        _ => {}
    }
    Ok(false)
}

fn draw(frame: &mut Frame, app_state: &mut AppState) {
    use Constraint::{Length, Min};

    let vertical = Layout::vertical([Min(1), Length(1)]);
    let [main_area, status_area] = vertical.areas(frame.area());

    let horizontal = Layout::horizontal([Constraint::Percentage(22), Constraint::Percentage(78)]);
    let [left_area, right_area] = horizontal.areas(main_area);

    frame.render_widget(
        Paragraph::new(Text::styled(
            format!(" {:?}", app_state.active_panel),
            DEFAULT_TEXT_STYLE,
        ))
        .block(Block::new().borders(Borders::NONE).style(STATUS_BAR_STYLE)),
        status_area,
    );

    // left pane
    frame.render_widget(
        // Paragraph::new(Text::styled(
        //     format!("{}", app_state.file_view),
        //     DEFAULT_TEXT_STYLE,
        // ))
        Paragraph::new(app_state.left_pane.get_lines())
            .block(Block::bordered())
            .style(if app_state.active_panel == Panel::LEFT {
                ACTIVE_PANE_STYLE
            } else {
                DEFAULT_PANE_STYLE
            }),
        left_area,
    );
    // right pane
    frame.render_widget(
        Paragraph::new(Text::styled(
            format!("{}", app_state.full_git_diff),
            DEFAULT_TEXT_STYLE,
        ))
        .block(Block::new().borders(Borders::ALL).style(
            if app_state.active_panel == Panel::RIGHT {
                ACTIVE_PANE_STYLE
            } else {
                DEFAULT_PANE_STYLE
            },
        )),
        right_area,
    );
}

fn main() -> std::io::Result<()> {
    let output = Command::new("git")
        .arg("diff")
        .output()
        .expect("error: no git");

    if !output.status.success() {
        eprintln!("{:?}", output.stderr);
        return Ok(());
    }

    let git_diff = String::from_utf8_lossy(&output.stdout).into_owned();
    let mut app_state = AppState::new(git_diff);

    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| draw(frame, &mut app_state))?;
            if handle_events(&mut app_state)? {
                break Ok(());
            }
        }
    })
}

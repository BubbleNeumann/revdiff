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
use diff::{get_changed_files, get_diff_by_filepath};

mod layout;
use layout::{LeftPane, RightPane};

#[derive(PartialEq, Debug)]
enum Panel {
    Left,
    Right,
}

struct AppState<'a> {
    active_panel: Panel,
    // full_git_diff: String,
    // file_view: String,
    left_pane: LeftPane<'a>,
    right_pane: RightPane<'a>,
    cur_file_path: String,
}

impl<'a> AppState<'a> {
    fn new() -> Self {
        let left_pane = LeftPane::new(get_changed_files());
        let cur_file_path = left_pane.get_cur_file_path();
        let diff = get_diff_by_filepath(&cur_file_path);

        let right_pane = RightPane::new(diff);
        AppState {
            active_panel: Panel::Left,
            // full_git_diff: git_diff,
            // file_view: get_changed_files(),
            left_pane: left_pane,
            right_pane: right_pane,
            cur_file_path: cur_file_path,
        }
    }

    // fn pane(pane: Panel) {}

    fn left_panel_active(&mut self) {
        self.active_panel = Panel::Left
    }

    fn right_panel_active(&mut self) {
        self.active_panel = Panel::Right
    }

    fn cycle_tru_panes(&mut self) {
        match self.active_panel {
            Panel::Left => self.right_panel_active(),
            Panel::Right => self.left_panel_active(),
        };
    }

    fn handle_down(&mut self) {
        if self.active_panel == Panel::Left {
            self.left_pane.handle_down();
            self.cur_file_path = self.left_pane.get_cur_file_path();
            let new_diff = get_diff_by_filepath(&self.cur_file_path);
            self.right_pane.update_lines(new_diff);
        }
    }

    fn handle_up(&mut self) {
        if self.active_panel == Panel::Left {
            self.left_pane.handle_up();
            self.cur_file_path = self.left_pane.get_cur_file_path();
            let new_diff = get_diff_by_filepath(&self.cur_file_path);
            self.right_pane.update_lines(new_diff);
        }
    }

    fn enter_key_event(&mut self) {
        if self.active_panel == Panel::Left {
            self.right_panel_active();
        }
    }
}

fn handle_events(app_state: &mut AppState) -> std::io::Result<bool> {
    match event::read()? {
        Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
            KeyCode::Tab => app_state.cycle_tru_panes(),
            KeyCode::Enter => app_state.enter_key_event(),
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
            format!(
                " {} {}",
                app_state.cur_file_path, app_state.left_pane.cur_line
            ),
            DEFAULT_TEXT_STYLE,
        ))
        .block(Block::new().borders(Borders::NONE).style(STATUS_BAR_STYLE)),
        status_area,
    );

    // left pane
    let left_block =
        Block::new()
            .borders(Borders::ALL)
            .style(if app_state.active_panel == Panel::Left {
                ACTIVE_PANE_STYLE
            } else {
                DEFAULT_PANE_STYLE
            });

    let mut constraints = vec![Constraint::Length(1); app_state.left_pane.total_entries];
    constraints.push(Constraint::Min(0));

    let l_chunks = Layout::vertical(constraints).split(left_block.inner(left_area));
    frame.render_widget(left_block, left_area);
    for (i, paragraph) in app_state.left_pane.get_pane_content().iter().enumerate() {
        frame.render_widget(paragraph, l_chunks[i]);
    }

    // right pane

    let right_block =
        Block::new()
            .borders(Borders::ALL)
            .style(if app_state.active_panel == Panel::Right {
                ACTIVE_PANE_STYLE
            } else {
                DEFAULT_PANE_STYLE
            });

    let mut constraints = vec![Constraint::Length(1); app_state.right_pane.total_entries];
    constraints.push(Constraint::Min(0));

    let r_chunks = Layout::vertical(constraints).split(right_block.inner(right_area));
    frame.render_widget(right_block, right_area);
    for (i, paragraph) in app_state.right_pane.get_pane_content().iter().enumerate() {
        frame.render_widget(paragraph, r_chunks[i]);
    }
}

fn main() -> std::io::Result<()> {
    let mut app_state = AppState::new();

    ratatui::run(|terminal| {
        loop {
            // TODO dont redraw unless user input
            terminal.draw(|frame| draw(frame, &mut app_state))?;
            if handle_events(&mut app_state)? {
                break Ok(());
            }
        }
    })
}

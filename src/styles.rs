use ratatui_core::style::{Color, Style};

const MAIN_COLOR: Color = Color::LightBlue;

pub const ACTIVE_PANE_STYLE: Style = Style::new().fg(MAIN_COLOR);
pub const DEFAULT_PANE_STYLE: Style = Style::new();
pub const STATUS_BAR_STYLE: Style = Style::new().fg(MAIN_COLOR).bg(MAIN_COLOR);
// pub const STATUS_BAR_STYLE: Style = Style::new().fg(MAIN_COLOR);

pub const DEFAULT_TEXT_STYLE: Style = Style::new().fg(Color::Reset);

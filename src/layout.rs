use crate::styles::MAIN_COLOR;
use ratatui::{
    style::{Color, Style},
    text::Line,
};

const CURSOR_LINE_STYLE: Style = Style::new().bg(MAIN_COLOR).fg(Color::Reset);
const DEFAULT_LINE_STYLE: Style = Style::new();

pub struct LeftPane<'a> {
    lines: Vec<Line<'a>>,
    cur_line: usize,
    total_entries: usize,
}

// struct RightPane<'a> {
//     lines: Vec<Line<'a>>,
//     cur_line: usize,
// }

impl<'a> LeftPane<'a> {
    pub fn new(lines: String) -> Self {
        let cur_line: usize = 0;

        let lines: Vec<Line> = lines
            .split('\n')
            .enumerate()
            .map(|(i, l)| {
                let line = Line::from(l.to_string());
                if i == cur_line {
                    line.style(CURSOR_LINE_STYLE) // style consumes self
                } else {
                    line
                }
            })
            .collect();

        let total_entries = lines.len() - 1; // new line in the end it seems

        LeftPane {
            lines,
            cur_line,
            total_entries,
        }
    }

    pub fn get_lines(&mut self) -> Vec<Line<'a>> {
        self.lines.clone()
    }

    pub fn handle_down(&mut self) {
        if self.cur_line + 1 == self.total_entries {
            return;
        }

        self.lines = self
            .lines
            .iter()
            .enumerate()
            .map(|(i, l)| {
                if i == self.cur_line {
                    l.clone().style(DEFAULT_LINE_STYLE)
                } else if i == self.cur_line + 1 {
                    l.clone().style(CURSOR_LINE_STYLE)
                } else {
                    l.clone()
                }
            })
            .collect();

        self.cur_line += 1;
    }

    pub fn handle_up(&mut self) {
        if self.cur_line == 0 {
            return;
        }

        self.lines = self
            .lines
            .iter()
            .enumerate()
            .map(|(i, l)| {
                if i == self.cur_line {
                    l.clone().style(DEFAULT_LINE_STYLE)
                } else if i == self.cur_line - 1 {
                    l.clone().style(CURSOR_LINE_STYLE)
                } else {
                    l.clone()
                }
            })
            .collect();

        self.cur_line -= 1;
    }
}

// impl<'a> RightPane<'a> {}

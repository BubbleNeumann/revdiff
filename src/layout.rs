use crate::styles::MAIN_COLOR;
use ratatui::{
    style::{Color, Style},
    text::{Line, ToText},
    widgets::Paragraph,
};

const CURSOR_LINE_STYLE: Style = Style::new().bg(MAIN_COLOR).fg(Color::Reset);
const DEFAULT_LINE_STYLE: Style = Style::new();

pub struct LeftPane<'a> {
    raw_lines: Vec<String>,
    paragraphs: Vec<Paragraph<'a>>, // TODO: maybe
    pub cur_line: usize,
    pub total_entries: usize,
}

pub struct RightPane<'a> {
    raw_lines: Vec<String>,
    paragraphs: Vec<Paragraph<'a>>,
    cur_line: usize,
    pub total_entries: usize,
    // content_to_show: String,
}

// fileview on the left
impl<'a> LeftPane<'a> {
    pub fn new(lines: String) -> Self {
        let cur_line: usize = 0;
        let raw_lines: Vec<String> = lines.split('\n').map(|s| s.to_string()).collect();

        let mut paragraphs: Vec<Paragraph> = raw_lines
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let line = Paragraph::new(format!(" {}", s));
                if i == cur_line {
                    line.style(CURSOR_LINE_STYLE) // style consumes self
                } else {
                    line
                }
            })
            .collect();

        let mut total_entries = paragraphs.len() - 1; // new line in the end it seems
        paragraphs.remove(total_entries);

        LeftPane {
            raw_lines,
            paragraphs,
            cur_line,
            total_entries,
        }
    }

    pub fn get_pane_content(&self) -> Vec<Paragraph<'a>> {
        self.paragraphs.clone()
    }

    pub fn get_cur_file_path(&self) -> String {
        self.raw_lines[self.cur_line].to_string()
    }

    pub fn handle_down(&mut self) {
        if self.cur_line + 1 == self.total_entries {
            return;
        }

        self.paragraphs = self
            .paragraphs
            .iter()
            .enumerate()
            .map(|(i, l)| {
                if i == self.cur_line + 1 {
                    l.clone().style(CURSOR_LINE_STYLE)
                } else {
                    l.clone().style(DEFAULT_LINE_STYLE)
                }
            })
            .collect();

        self.cur_line += 1;
    }

    pub fn handle_up(&mut self) {
        if self.cur_line == 0 {
            return;
        }

        self.paragraphs = self
            .paragraphs
            .iter()
            .enumerate()
            .map(|(i, l)| {
                if i == self.cur_line - 1 {
                    l.clone().style(CURSOR_LINE_STYLE)
                } else {
                    l.clone().style(DEFAULT_LINE_STYLE)
                }
            })
            .collect();

        self.cur_line -= 1;
    }
}

impl<'a> RightPane<'a> {
    pub fn new(lines: String) -> Self {
        let cur_line: usize = 0;
        let raw_lines: Vec<String> = lines.split('\n').map(|s| s.to_string()).collect();

        let mut paragraphs: Vec<Paragraph> = raw_lines
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let line = Paragraph::new(l.to_string());
                if i == cur_line {
                    line.style(CURSOR_LINE_STYLE) // style consumes self
                } else {
                    line
                }
            })
            .collect();

        let mut total_entries = paragraphs.len() - 1; // new line in the end it seems
        paragraphs.remove(total_entries);
        total_entries -= 1;

        RightPane {
            raw_lines,
            paragraphs,
            cur_line,
            total_entries,
        }
    }

    pub fn get_pane_content(&self) -> Vec<Paragraph<'a>> {
        self.paragraphs.clone()
    }

    pub fn update_lines(&mut self, lines: String) {
        self.paragraphs = lines
            .split('\n')
            .enumerate()
            .map(|(i, l)| {
                let paragraph = Paragraph::new(l.to_string());
                if i == 0 {
                    // TODO make it dynamic
                    paragraph.style(CURSOR_LINE_STYLE) // style consumes self
                } else {
                    paragraph
                }
            })
            .collect();
        self.total_entries = self.paragraphs.len();
    }
}

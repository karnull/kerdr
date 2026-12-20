use ratatui::style::Color;

use super::render::{display_width, put_text};
use super::*;

/// How long the numbers stay up without a key press.
const PANE_NUMBERS_DURATION: std::time::Duration = std::time::Duration::from_secs(2);

/// Each digit as three columns by five rows, drawn with full blocks.
const DIGIT_GLYPHS: [[&str; 5]; 10] = [
    ["███", "█ █", "█ █", "█ █", "███"],
    ["  █", "  █", "  █", "  █", "  █"],
    ["███", "  █", "███", "█  ", "███"],
    ["███", "  █", "███", "  █", "███"],
    ["█ █", "█ █", "███", "  █", "  █"],
    ["███", "█  ", "███", "  █", "███"],
    ["███", "█  ", "███", "█ █", "███"],
    ["███", "  █", "  █", "  █", "  █"],
    ["███", "█ █", "███", "█ █", "███"],
    ["███", "█ █", "███", "  █", "███"],
];
const GLYPH_WIDTH: u16 = 3;
const GLYPH_HEIGHT: u16 = 5;

/// The tab's panes numbered in reading order, as tmux's display-panes shows them.
#[derive(Debug)]
pub(super) struct ClientPaneNumbers {
    pane_ids: Vec<String>,
    expires_at: std::time::Instant,
}

impl ClientPaneNumbers {
    fn number_of(&self, pane_id: &str) -> Option<usize> {
        self.pane_ids
            .iter()
            .position(|candidate| candidate == pane_id)
            .map(|index| index + 1)
    }
}

impl ClientShellState {
    pub(super) fn open_pane_numbers(&mut self, now: std::time::Instant) {
        let mut panes = self
            .hits
            .panes
            .iter()
            .filter(|hit| !hit.popup)
            .collect::<Vec<_>>();
        if panes.is_empty() {
            return;
        }
        panes.sort_by_key(|hit| (hit.rect.y, hit.rect.x));
        self.pane_numbers = Some(ClientPaneNumbers {
            pane_ids: panes.iter().map(|hit| hit.pane_id.clone()).collect(),
            expires_at: now + PANE_NUMBERS_DURATION,
        });
    }

    /// Takes the key pressed while the numbers are up: a digit focuses that pane,
    /// and any other key only puts the numbers away.
    pub(super) fn choose_numbered_pane(
        &mut self,
        key: &crate::input::TerminalKey,
        outcome: &mut ClientShellInput,
    ) {
        let Some(numbers) = self.pane_numbers.take() else {
            return;
        };
        outcome.repaint = true;
        let KeyCode::Char(digit) = key.code else {
            return;
        };
        let Some(number) = digit.to_digit(10).filter(|number| *number > 0) else {
            return;
        };
        if let Some(pane_id) = numbers.pane_ids.get(number as usize - 1) {
            self.push_endpoint_method(
                crate::api::schema::Method::PaneFocus(crate::api::schema::PaneTarget {
                    pane_id: pane_id.clone(),
                }),
                outcome,
            );
        }
    }

    pub(crate) fn tick_pane_numbers(&mut self, now: std::time::Instant) -> bool {
        if self
            .pane_numbers
            .as_ref()
            .is_some_and(|numbers| now >= numbers.expires_at)
        {
            self.pane_numbers = None;
            return true;
        }
        false
    }
}

pub(super) fn render_pane_numbers(
    buffer: &mut Buffer,
    panes: &[PaneHit],
    numbers: &ClientPaneNumbers,
    focused_pane_id: Option<&str>,
    palette: &Palette,
) {
    for hit in panes.iter().filter(|hit| !hit.popup) {
        let Some(number) = numbers.number_of(&hit.pane_id) else {
            continue;
        };
        let colour = if focused_pane_id == Some(hit.pane_id.as_str()) {
            palette.accent
        } else {
            palette.overlay1
        };
        render_number(buffer, hit.inner_rect, number, colour);
    }
}

fn render_number(buffer: &mut Buffer, area: Rect, number: usize, colour: Color) {
    let digits = number
        .to_string()
        .chars()
        .filter_map(|digit| digit.to_digit(10))
        .collect::<Vec<_>>();
    let count = digits.len() as u16;
    let width = count * GLYPH_WIDTH + count.saturating_sub(1);
    if area.width < width || area.height < GLYPH_HEIGHT {
        let text = number.to_string();
        let x = area.x + area.width.saturating_sub(display_width(&text)) / 2;
        let y = area.y + area.height / 2;
        put_text(
            buffer,
            x,
            y,
            area.width,
            &text,
            Style::default().fg(colour).add_modifier(Modifier::BOLD),
        );
        return;
    }
    let left = area.x + (area.width - width) / 2;
    let top = area.y + (area.height - GLYPH_HEIGHT) / 2;
    let style = Style::default().fg(colour);
    for (index, digit) in digits.iter().enumerate() {
        let x = left + index as u16 * (GLYPH_WIDTH + 1);
        for (row, line) in DIGIT_GLYPHS[*digit as usize].iter().enumerate() {
            for (column, cell) in line.chars().enumerate() {
                if cell != ' ' {
                    put_text(buffer, x + column as u16, top + row as u16, 1, "█", style);
                }
            }
        }
    }
}

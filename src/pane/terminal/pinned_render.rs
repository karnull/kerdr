use super::*;
use crate::pane::pinned_prompt::{self, BlockRows, PinnedLayoutInput, PinnedLine, PinnedView};

/// Whether the pane is drawn as a pinned prompt rather than as its terminal grid.
pub(super) fn pinned_view_active(core: &GhosttyPaneCore) -> bool {
    pinned_prompt::is_enabled()
        && core.command_history.is_active()
        && matches!(
            core.terminal.active_screen(),
            Ok(crate::ghostty::ActiveScreen::Primary)
        )
}

/// Draws the pane as a pinned prompt. Returns false when the pane should be
/// drawn as usual: pinned prompt is off, the shell sends no prompt marks, or a
/// full-screen program owns the alternate screen.
pub(super) fn render_pinned(
    core: &mut GhosttyPaneCore,
    frame: &mut Frame,
    area: Rect,
    show_cursor: bool,
) -> bool {
    if !pinned_view_active(core) {
        return false;
    }
    let Some(view) = pinned_view(core, area.height) else {
        return false;
    };
    let host_theme = core.host_terminal_theme;
    let initial_default_foreground = core.initial_default_foreground;
    let initial_default_background = core.initial_default_background;
    let GhosttyPaneCore {
        terminal,
        render_state,
        decscusr_tracker,
        command_history,
        ..
    } = &mut *core;
    if render_state.update(terminal).is_err() {
        return false;
    }
    let colors = render_state.colors().ok();
    let default_bg = colors
        .and_then(|c| ghostty_default_bg(c.background, host_theme, initial_default_background));
    let default_fg = colors
        .and_then(|c| ghostty_default_fg(c.foreground, host_theme, initial_default_foreground));
    let resolved_fg = colors.map(|c| ghostty_color(c.foreground));
    let resolved_bg = colors.map(|c| ghostty_color(c.background));
    let palette_overrides = colors
        .zip(terminal.default_palette().ok())
        .and_then(|(colors, default)| PaletteOverrides::new(&colors.palette, &default));
    let colours = RowColours {
        default_fg,
        default_bg,
        resolved_fg,
        resolved_bg,
        palette_overrides: palette_overrides.as_ref(),
    };

    let buf = frame.buffer_mut();
    let mut cells = Vec::new();
    for y in 0..area.height {
        let row_area = Rect::new(area.x, area.y + y, area.width, 1);
        match view.lines.get(usize::from(y)) {
            Some(PinnedLine::Row(row)) => {
                draw_row(buf, row_area, terminal, *row, &mut cells, &colours);
            }
            Some(PinnedLine::Header(record)) => {
                if let Some(record) = command_history.records().get(*record) {
                    draw_header(buf, row_area, record, &colours);
                }
            }
            Some(PinnedLine::Gap) | None => {
                for x in 0..area.width {
                    ghostty_reset_cell(&mut buf[(area.x + x, area.y + y)], default_fg, default_bg);
                }
            }
        }
    }

    ghostty_clear_render_dirty(render_state, area.height);
    let current_cursor = cursor_state_from_render_state(render_state, decscusr_tracker);
    if show_cursor {
        if let Some(cursor) =
            effective_cursor_state(core, current_cursor).filter(|cursor| cursor.visible)
        {
            if let Some(line) = cursor_line(&core.terminal, &view, cursor.y) {
                if cursor.x < area.width && line < area.height {
                    frame.set_cursor_position((area.x + cursor.x, area.y + line));
                }
            }
        }
    }
    true
}

/// The line a cursor on screen row `cursor_y` is drawn on, if it is drawn.
fn cursor_line(
    terminal: &crate::ghostty::Terminal,
    view: &PinnedView,
    cursor_y: u16,
) -> Option<u16> {
    let rows = usize::from(terminal.rows().ok()?);
    let screen_top = terminal.total_rows().ok()?.saturating_sub(rows);
    let line = view.line_of_row(screen_top + usize::from(cursor_y))?;
    u16::try_from(line).ok()
}

/// Reads a selection made over the pinned view. The client places selections
/// in terminal rows below the viewport top; those positions are mapped back
/// through the pinned layout so the copied text is what was highlighted.
pub(super) fn extract_selection(
    core: &GhosttyPaneCore,
    selection: &crate::selection::Selection,
) -> Option<Result<String, crate::ghostty::Error>> {
    if !pinned_view_active(core) {
        return None;
    }
    let terminal = &core.terminal;
    let height = terminal.rows().ok()?;
    let view = pinned_view(core, height)?;
    let scrollbar = terminal.scrollbar().ok()?;
    let viewport_top = scrollbar.offset;
    let ((start_row, start_col), (end_row, end_col)) = selection.ordered_cells();
    let first = (start_row as usize).checked_sub(viewport_top)?;
    let last = (end_row as usize).checked_sub(viewport_top)?;
    let cols = terminal.cols().ok()?;
    let mut lines = Vec::new();
    for index in first..=last.min(view.lines.len().saturating_sub(1)) {
        let from = if index == first { start_col } else { 0 };
        let to = if index == last {
            end_col
        } else {
            cols.saturating_sub(1)
        };
        let text = match view.lines[index] {
            PinnedLine::Row(row) => {
                match terminal.read_text_screen((from, row as u32), (to, row as u32), false) {
                    Ok(text) => text,
                    Err(err) => return Some(Err(err)),
                }
            }
            PinnedLine::Header(record) => core
                .command_history
                .records()
                .get(record)
                .map(|record| header_parts(record).plain_text())
                .unwrap_or_default(),
            PinnedLine::Gap => String::new(),
        };
        lines.push(text);
    }
    Some(Ok(lines.join("\n")))
}

/// Moves a mouse position on the pinned view to the terminal row drawn there,
/// so programs that read the mouse, such as `fzf --height`, get the row they
/// wrote. `None` when the pane is drawn as usual. A position on a line the
/// program did not draw, such as a header, gives `Some(None)`, unless
/// `nearest` asks for the closest row instead, so a release or drag that ends
/// there still reaches the program.
pub(super) fn terminal_mouse_position(
    core: &GhosttyPaneCore,
    position: crate::input::mouse::Position,
    nearest: bool,
) -> Option<Option<crate::input::mouse::Position>> {
    use crate::input::mouse::Position;
    if !pinned_view_active(core) {
        return None;
    }
    let terminal = &core.terminal;
    let rows = terminal.rows().ok()?;
    let view = pinned_view(core, rows)?;
    let screen_top = terminal
        .total_rows()
        .ok()?
        .saturating_sub(usize::from(rows));
    let row_height = match position {
        Position::Cell { .. } => 1,
        Position::Pixels { .. } => terminal.height_px().ok()? / u32::from(rows.max(1)),
    };
    if row_height == 0 {
        return Some(None);
    }
    let drawn_line = match position {
        Position::Cell { row, .. } => u32::from(row),
        Position::Pixels { y, .. } => y / row_height,
    };
    // Rows above the newest prompt belong to earlier commands, not the program now running.
    let program_top = core
        .command_history
        .records()
        .back()
        .and_then(|record| terminal.tracked_screen_row(&record.prompt_row))?
        .max(screen_top);
    let screen_line = |index: usize| match view.lines.get(index) {
        Some(PinnedLine::Row(row)) => row
            .checked_sub(program_top)
            .map(|_| row - screen_top)
            .and_then(|line| u32::try_from(line).ok())
            .filter(|line| *line < u32::from(rows)),
        _ => None,
    };
    let drawn_line = drawn_line as usize;
    let terminal_line = screen_line(drawn_line).or_else(|| {
        nearest
            .then(|| {
                (1..view.lines.len()).find_map(|distance| {
                    drawn_line
                        .checked_sub(distance)
                        .and_then(screen_line)
                        .or_else(|| screen_line(drawn_line + distance))
                })
            })
            .flatten()
    });
    let Some(terminal_line) = terminal_line else {
        return Some(None);
    };
    Some(Some(match position {
        Position::Cell { column, .. } => Position::Cell {
            column,
            row: terminal_line as u16,
        },
        Position::Pixels { x, y } => Position::Pixels {
            x,
            y: terminal_line * row_height + y % row_height,
        },
    }))
}

/// The line a cursor on screen row `cursor_y` is drawn on, for a pane drawn as
/// a pinned prompt: `None` when the pane is drawn as usual, `Some(None)` when
/// the cursor is off screen.
pub(super) fn pinned_cursor_line(core: &GhosttyPaneCore, cursor_y: u16) -> Option<Option<u16>> {
    if !pinned_view_active(core) {
        return None;
    }
    let view = pinned_view(core, core.terminal.rows().ok()?)?;
    Some(cursor_line(&core.terminal, &view, cursor_y))
}

/// Scrolls a pane drawn as a pinned prompt through its own lines, `back` lines
/// further back, rather than through the terminal's scrollback. False when the
/// pane is drawn as usual.
pub(super) fn scroll_pinned(core: &mut GhosttyPaneCore, back: isize) -> bool {
    if !pinned_view_active(core) {
        return false;
    }
    let Some(view) = core
        .terminal
        .rows()
        .ok()
        .and_then(|rows| pinned_view(core, rows))
    else {
        return false;
    };
    core.pinned_scroll = view.scroll.saturating_add_signed(back).min(view.max_scroll);
    core.terminal.scroll_viewport_bottom();
    true
}

fn pinned_view(core: &GhosttyPaneCore, height: u16) -> Option<PinnedView> {
    let terminal = &core.terminal;
    let total_rows = terminal.total_rows().ok()?;
    let cursor_row = pinned_prompt::cursor_screen_row(terminal)?;
    let scroll = core.pinned_scroll;

    // Rows further back than this cannot reach the screen, so their prompts are not resolved.
    let reach = usize::from(height).saturating_mul(2).saturating_add(scroll);
    let records = core.command_history.records();
    let mut blocks = Vec::new();
    let mut newest_prompt = None;
    for (index, record) in records.iter().enumerate().rev() {
        let Some(prompt_row) = terminal.tracked_screen_row(&record.prompt_row) else {
            break;
        };
        let newest = *newest_prompt.get_or_insert(prompt_row);
        blocks.push(BlockRows {
            record: index,
            prompt_row,
            output_row: record
                .output_row
                .as_ref()
                .and_then(|row| terminal.tracked_screen_row(row)),
        });
        if newest.saturating_sub(prompt_row) > reach {
            break;
        }
    }
    blocks.reverse();
    // Rows erased by a clear make a prompt row jump; keep only rows still in order,
    // and of two marks on one row the newer, which holds the command.
    let mut ordered: Vec<BlockRows> = Vec::with_capacity(blocks.len());
    for block in blocks {
        match ordered.last_mut() {
            Some(older) if older.prompt_row == block.prompt_row => *older = block,
            Some(older) if older.prompt_row > block.prompt_row => {}
            _ => ordered.push(block),
        }
    }

    pinned_prompt::layout(
        &PinnedLayoutInput {
            blocks: &ordered,
            total_rows,
            cursor_row,
            height: usize::from(height),
            scroll,
            running: core.command_history.command_running(),
        },
        |row| row_is_blank(terminal, row),
    )
}

fn row_is_blank(terminal: &crate::ghostty::Terminal, row: usize) -> bool {
    let Ok(row) = u32::try_from(row) else {
        return true;
    };
    let mut blank = true;
    let _ = terminal.for_each_screen_row_cell(row, |_, graphemes| {
        if graphemes
            .iter()
            .any(|codepoint| *codepoint != u32::from(' '))
        {
            blank = false;
        }
    });
    blank
}

struct RowColours<'a> {
    default_fg: Option<Color>,
    default_bg: Option<Color>,
    resolved_fg: Option<Color>,
    resolved_bg: Option<Color>,
    palette_overrides: Option<&'a PaletteOverrides>,
}

fn draw_row(
    buf: &mut ratatui::buffer::Buffer,
    area: Rect,
    terminal: &crate::ghostty::Terminal,
    row: usize,
    cells: &mut Vec<crate::ghostty::StyledScreenCell>,
    colours: &RowColours<'_>,
) {
    let read = u32::try_from(row)
        .ok()
        .and_then(|row| terminal.screen_row_styled_cells(row, cells).ok());
    if read.is_none() {
        cells.clear();
    }
    let mut symbol = String::new();
    for x in 0..area.width {
        let cell = &mut buf[(area.x + x, area.y)];
        let Some(source) = cells.get(usize::from(x)) else {
            ghostty_reset_cell(cell, colours.default_fg, colours.default_bg);
            continue;
        };
        symbol.clear();
        match source.wide {
            crate::ghostty::CellWide::SpacerTail => {}
            crate::ghostty::CellWide::SpacerHead => symbol.push(' '),
            crate::ghostty::CellWide::Narrow | crate::ghostty::CellWide::Wide => {
                symbol.extend(source.graphemes.iter().filter_map(|cp| char::from_u32(*cp)));
                if symbol.is_empty() {
                    symbol.push_str(ghostty_blank_symbol_for_width(source.wide));
                }
            }
        }
        cell.reset();
        cell.set_symbol(&symbol);
        cell.set_style(styled_cell_style(&source.style, colours));
    }
}

fn styled_cell_style(style: &crate::ghostty::CellStyle, colours: &RowColours<'_>) -> Style {
    let colour = |colour| ghostty_cell_color(colour, colours.palette_overrides);
    let mut fg = style.fg_color.map(colour).or(colours.default_fg);
    let mut bg = style.bg_color.map(colour).or(colours.default_bg);
    if style.invisible {
        fg = bg.or(colours.default_bg);
    }
    if style.inverse {
        fg = fg.or(colours.resolved_fg);
        bg = bg.or(colours.resolved_bg);
        std::mem::swap(&mut fg, &mut bg);
    }
    let mut result = ghostty_default_style(fg, bg);
    if let Some(underline) = style.underline_color.map(colour) {
        result = result.underline_color(underline);
    }
    result.add_modifier(ghostty_modifiers(style))
}

/// The line above a finished command: when it finished, coloured by whether it
/// worked, then the command.
fn draw_header(
    buf: &mut ratatui::buffer::Buffer,
    area: Rect,
    record: &pinned_prompt::CommandRecord,
    colours: &RowColours<'_>,
) {
    let base = ghostty_default_style(colours.default_fg, colours.default_bg);
    for x in 0..area.width {
        ghostty_reset_cell(
            &mut buf[(area.x + x, area.y)],
            colours.default_fg,
            colours.default_bg,
        );
    }
    let parts = header_parts(record);
    let time_style = match parts.exit {
        HeaderExit::Succeeded => base.fg(Color::Indexed(2)),
        HeaderExit::Failed => base.fg(Color::Indexed(1)),
        HeaderExit::Unknown => base.add_modifier(Modifier::DIM),
    };
    let right = area.right();
    let mut x = put_header_text(buf, area.x, area.y, right, &parts.time, time_style);
    x = put_header_text(buf, x, area.y, right, " $ ", base);
    put_header_text(
        buf,
        x,
        area.y,
        right,
        &parts.command,
        base.add_modifier(Modifier::BOLD),
    );
}

enum HeaderExit {
    Succeeded,
    Failed,
    Unknown,
}

struct HeaderParts {
    exit: HeaderExit,
    time: String,
    command: String,
}

impl HeaderParts {
    fn plain_text(&self) -> String {
        format!("{} $ {}", self.time, self.command)
    }
}

fn header_parts(record: &pinned_prompt::CommandRecord) -> HeaderParts {
    let outcome = record.outcome.as_ref();
    let exit = match outcome.map(|outcome| outcome.exit_code) {
        Some(Some(code)) if code != 0 => HeaderExit::Failed,
        Some(_) => HeaderExit::Succeeded,
        None => HeaderExit::Unknown,
    };
    HeaderParts {
        exit,
        time: outcome
            .and_then(|outcome| outcome.finished_at.clone())
            .unwrap_or_else(|| "--:--:--".to_owned()),
        command: record.command.clone().unwrap_or_default(),
    }
}

fn put_header_text(
    buf: &mut ratatui::buffer::Buffer,
    x: u16,
    y: u16,
    right: u16,
    text: &str,
    style: Style,
) -> u16 {
    let width = right.saturating_sub(x);
    if width == 0 {
        return x;
    }
    let (end, _) = buf.set_stringn(x, y, text, usize::from(width), style);
    end
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROMPT: &[u8] = b"\x1b]133;A\x07$ ";

    fn run(command: &str, output: &str, exit: u8) -> Vec<u8> {
        let mut bytes = format!("{command}\r\n\x1b]633;E;{command}\x07\x1b]133;C\x07").into_bytes();
        bytes.extend(output.as_bytes());
        bytes.extend(format!("\x1b]133;D;{exit}\x07").as_bytes());
        bytes.extend(PROMPT);
        bytes
    }

    fn rendered(pane: &GhosttyPaneTerminal, cols: u16, rows: u16) -> (Vec<String>, (u16, u16)) {
        let backend = ratatui::backend::TestBackend::new(cols, rows);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| pane.render(frame, Rect::new(0, 0, cols, rows), true))
            .unwrap();
        let buffer = terminal.backend().buffer().clone();
        let lines = (0..rows)
            .map(|y| {
                (0..cols)
                    .map(|x| buffer[(x, y)].symbol().to_owned())
                    .collect::<String>()
                    .trim_end()
                    .to_owned()
            })
            .collect();
        let cursor = terminal.get_cursor_position().unwrap();
        (lines, (cursor.x, cursor.y))
    }

    fn pane(cols: u16, rows: u16, bytes: &[u8]) -> GhosttyPaneTerminal {
        let (tx, _rx) = mpsc::channel(4);
        let terminal = crate::ghostty::Terminal::new(cols, rows, 10_000).unwrap();
        let pane = GhosttyPaneTerminal::new(terminal, tx.clone()).unwrap();
        pane.process_pty_bytes(PaneId::from_raw(1), 0, bytes, &tx);
        pane
    }

    #[test]
    fn prompt_is_drawn_on_top_with_each_command_below_it_newest_first() {
        pinned_prompt::set_enabled(true);
        let mut bytes = PROMPT.to_vec();
        bytes.extend(run("echo one", "one\r\n", 0));
        bytes.extend(run("false", "", 1));
        let pane = pane(40, 8, &bytes);

        let (lines, cursor) = rendered(&pane, 40, 8);
        assert_eq!(lines[0], "$");
        assert_eq!(lines[1], "");
        assert!(lines[2].ends_with(" $ false"), "{lines:?}");
        assert_eq!(lines[3], "");
        assert!(lines[4].ends_with(" $ echo one"), "{lines:?}");
        assert_eq!(lines[5], "one");
        assert!(lines[6..].iter().all(String::is_empty), "{lines:?}");
        assert_eq!(cursor, (2, 0));
    }

    #[test]
    fn cursor_reported_to_clients_sits_on_the_pinned_prompt() {
        pinned_prompt::set_enabled(true);
        let mut bytes = PROMPT.to_vec();
        for command in 0..6 {
            bytes.extend(run(&format!("echo {command}"), "out\r\n", 0));
        }
        bytes.extend(b"ls");
        let pane = pane(40, 8, &bytes);

        let (_, drawn) = rendered(&pane, 40, 8);
        let reported = pane.cursor_state().unwrap();
        assert_eq!(drawn, (4, 0));
        assert_eq!((reported.x, reported.y), drawn);
    }

    #[test]
    fn clear_leaves_only_the_new_prompt() {
        pinned_prompt::set_enabled(true);
        let mut bytes = PROMPT.to_vec();
        bytes.extend(run("echo one", "one\r\n", 0));
        bytes.extend(b"clear\r\n\x1b]633;E;clear\x07\x1b]133;C\x07\x1b[H\x1b[2J\x1b[3J");
        bytes.extend(b"\x1b]133;D;0\x07");
        bytes.extend(PROMPT);
        let pane = pane(40, 6, &bytes);

        let (lines, cursor) = rendered(&pane, 40, 6);
        assert_eq!(lines[0], "$");
        assert!(lines[1..].iter().all(String::is_empty), "{lines:?}");
        assert_eq!(cursor, (2, 0));
    }

    #[test]
    fn clearing_at_the_prompt_keeps_pinning_the_next_command() {
        pinned_prompt::set_enabled(true);
        let mut bytes = PROMPT.to_vec();
        bytes.extend(run("echo one", "one\r\n", 0));
        bytes.extend(b"\x1b[H\x1b[2J$ ");
        bytes.extend(run("echo two", "two\r\n", 0));
        let pane = pane(40, 6, &bytes);

        let (lines, _) = rendered(&pane, 40, 6);
        assert_eq!(lines[0], "$");
        assert!(lines[2].ends_with(" $ echo two"), "{lines:?}");
        assert_eq!(lines[3], "two");
        assert!(lines[4..].iter().all(String::is_empty), "{lines:?}");
    }

    #[test]
    fn running_command_shows_its_output_under_its_prompt() {
        pinned_prompt::set_enabled(true);
        let mut bytes = PROMPT.to_vec();
        bytes.extend(run("echo old", "old\r\n", 0));
        bytes.extend(b"make\r\n\x1b]633;E;make\x07\x1b]133;C\x07building\r\n");
        let pane = pane(40, 8, &bytes);

        let (lines, _) = rendered(&pane, 40, 8);
        assert_eq!(lines[0], "$ make");
        assert_eq!(lines[1], "building");
        assert!(lines[4].ends_with(" $ echo old"), "{lines:?}");
        assert_eq!(lines[5], "old");
    }

    #[test]
    fn older_output_scrolls_back_into_view() {
        pinned_prompt::set_enabled(true);
        let mut bytes = PROMPT.to_vec();
        for command in 0..5 {
            bytes.extend(run(
                &format!("echo {command}"),
                &format!("{command}\r\n"),
                0,
            ));
        }
        // Eleven terminal rows, so the terminal has no scrollback, but sixteen pinned lines.
        let pane = pane(40, 12, &bytes);

        pane.scroll_up(100);
        let (lines, _) = rendered(&pane, 40, 12);
        assert_eq!(lines[0], "$");
        assert!(lines[10].ends_with(" $ echo 0"), "{lines:?}");
        assert_eq!(lines[11], "0");

        pane.scroll_down(1);
        let (lines, _) = rendered(&pane, 40, 12);
        assert!(lines[11].ends_with(" $ echo 0"), "{lines:?}");
        pane.scroll_reset();
        let (lines, _) = rendered(&pane, 40, 12);
        assert!(lines[2].ends_with(" $ echo 4"), "{lines:?}");
    }

    #[test]
    fn a_shell_marking_its_own_prompts_keeps_every_command() {
        pinned_prompt::set_enabled(true);
        let mut bytes = b"\x1b]133;A\x07".to_vec();
        bytes.extend(PROMPT);
        let mut command = run("echo one", "one\r\n", 0);
        command.splice(
            command.len() - PROMPT.len()..command.len() - PROMPT.len(),
            *b"\x1b]133;A\x07",
        );
        bytes.extend(command);
        let pane = pane(40, 6, &bytes);

        let (lines, _) = rendered(&pane, 40, 6);
        assert_eq!(lines[0], "$");
        assert!(lines[2].ends_with(" $ echo one"), "{lines:?}");
        assert_eq!(lines[3], "one");
    }

    #[test]
    fn a_pager_filling_the_pane_is_drawn_as_usual() {
        pinned_prompt::set_enabled(true);
        let mut bytes = PROMPT.to_vec();
        bytes.extend(b"git log\r\n\x1b]633;E;git log\x07\x1b]133;C\x07");
        let page = (1..=5)
            .map(|line| format!("commit {line}"))
            .collect::<Vec<_>>();
        bytes.extend(page.join("\r\n").as_bytes());
        bytes.extend(b"\r\n:");
        let pane = pane(40, 6, &bytes);

        let (lines, cursor) = rendered(&pane, 40, 6);
        assert_eq!(lines[0], "commit 1");
        assert_eq!(lines[5], ":");
        assert_eq!(cursor, (1, 5));
        assert_eq!(pane.cursor_state().map(|cursor| cursor.y), Some(5));
    }

    #[test]
    fn an_erase_carried_in_a_passthrough_string_clears_the_terminal_and_history() {
        pinned_prompt::set_enabled(true);
        let mut bytes = PROMPT.to_vec();
        bytes.extend(run("echo one", "one\r\n", 0));
        // The ESC inside the DCS ends it, so the terminal acts on the CSI 2 J that follows.
        bytes.extend(b"\x1bPtmux;\x1b\x1b[2J\x1b\\");
        let pane = pane(40, 6, &bytes);

        let (lines, _) = rendered(&pane, 40, 6);
        assert!(lines.iter().all(String::is_empty), "{lines:?}");
    }

    #[test]
    fn alternate_screen_and_unmarked_shells_draw_as_usual() {
        pinned_prompt::set_enabled(true);
        let plain = pane(20, 4, b"$ ls\r\nfile\r\n$ ");
        assert_eq!(rendered(&plain, 20, 4).0[0], "$ ls");

        let mut bytes = PROMPT.to_vec();
        bytes.extend(b"vim\r\n\x1b]133;C\x07\x1b[?1049h\x1b[Hediting");
        let full_screen = pane(20, 4, &bytes);
        assert_eq!(rendered(&full_screen, 20, 4).0[0], "editing");
    }

    #[test]
    fn full_screen_programs_stay_in_the_history() {
        pinned_prompt::set_enabled(true);
        let mut bytes = PROMPT.to_vec();
        bytes.extend(run("echo one", "one\r\n", 0));
        bytes.extend(run("vim", "\x1b[?1049h\x1b[H\x1b[2Jediting\x1b[?1049l", 0));
        let pane = pane(40, 8, &bytes);

        let (lines, _) = rendered(&pane, 40, 8);
        assert_eq!(lines[0], "$");
        assert!(lines[2].ends_with(" $ vim"), "{lines:?}");
        assert!(
            lines.iter().any(|line| line.ends_with(" $ echo one")),
            "{lines:?}"
        );
        assert!(lines.contains(&"one".to_owned()), "{lines:?}");
        assert!(
            !lines.iter().any(|line| line.contains("editing")),
            "{lines:?}"
        );
    }

    #[test]
    fn programs_reading_the_mouse_stay_pinned_and_get_the_row_they_wrote() {
        pinned_prompt::set_enabled(true);
        let mut bytes = PROMPT.to_vec();
        bytes.extend(run("echo one", "one\r\n", 0));
        // History search at the prompt, as fzf --height draws it below the line being edited.
        bytes.extend(b"\r\n\x1b[?1000h\x1b[?1006h> item");
        let pane = pane(20, 8, &bytes);

        let lines = rendered(&pane, 20, 8).0;
        assert_eq!(lines[0], "$", "{lines:?}");
        assert_eq!(lines[1], "> item", "{lines:?}");
        assert!(lines[3].ends_with(" $ echo one"), "{lines:?}");

        let click = |row| {
            pane.encode_mouse_button(
                crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left),
                crate::input::mouse::Position::Cell { column: 2, row },
                crossterm::event::KeyModifiers::NONE,
            )
        };
        assert_eq!(click(1).as_deref(), Some(&b"\x1b[<0;3;4M"[..]));
        assert_eq!(
            click(3),
            None,
            "a header has no row of the program's screen"
        );
        assert_eq!(
            click(4),
            None,
            "an earlier command's output is not the program's"
        );

        let release = pane.encode_mouse_button(
            crossterm::event::MouseEventKind::Up(crossterm::event::MouseButton::Left),
            crate::input::mouse::Position::Cell { column: 2, row: 3 },
            crossterm::event::KeyModifiers::NONE,
        );
        assert_eq!(
            release.as_deref(),
            Some(&b"\x1b[<0;3;4m"[..]),
            "a release over a header goes to the nearest row the program drew"
        );
    }

    #[test]
    #[ignore = "non-gating release render scaling profile"]
    fn render_scale_profile_pinned_prompt() {
        let mut bytes = PROMPT.to_vec();
        for command in 0..30 {
            bytes.extend(run(
                &format!("echo {command}"),
                "populated 界 terminal row\r\nsecond row\r\n",
                0,
            ));
        }
        for count in [1, 15] {
            let panes = (0..count).map(|_| pane(80, 24, &bytes)).collect::<Vec<_>>();
            for pinned in [false, true] {
                pinned_prompt::set_enabled(pinned);
                let backend = ratatui::backend::TestBackend::new(80, 24);
                let mut terminal = ratatui::Terminal::new(backend).unwrap();
                let mut samples = Vec::new();
                for sample in 0..35 {
                    let start = std::time::Instant::now();
                    for _ in 0..20 {
                        for pane in &panes {
                            terminal
                                .draw(|frame| pane.render(frame, Rect::new(0, 0, 80, 24), true))
                                .unwrap();
                            // Clients ask for the cursor with every frame, which lays the view out again.
                            std::hint::black_box(pane.cursor_state());
                        }
                    }
                    if sample >= 5 {
                        samples.push(start.elapsed().as_nanos() / 20);
                    }
                }
                samples.sort_unstable();
                eprintln!(
                    "pinned_prompt_render_scale panes={count} pinned={pinned} median_ns={} p95_ns={}",
                    samples[samples.len() / 2],
                    samples[samples.len() * 95 / 100]
                );
            }
        }
        pinned_prompt::set_enabled(true);
    }

    #[test]
    fn selections_copy_the_rows_as_drawn() {
        pinned_prompt::set_enabled(true);
        let mut bytes = PROMPT.to_vec();
        bytes.extend(run("echo one", "one\r\n", 0));
        bytes.extend(run("echo two", "two\r\n", 0));
        let pane = pane(40, 8, &bytes);
        let (lines, _) = rendered(&pane, 40, 8);
        assert_eq!(lines[3], "two");

        let selection =
            crate::selection::Selection::absolute_range(PaneId::from_raw(1), (3, 0), (6, 2));
        let text = pane.extract_selection(&selection).unwrap();
        assert_eq!(text.lines().next(), Some("two"));
        assert!(text.contains("echo one"), "{text:?}");
    }
}

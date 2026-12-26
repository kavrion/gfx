//! Pure text grid, ANSI subset and the console surface seam.
//!
//! [`TextGrid`] owns a bounded static cell matrix and performs no drawing by
//! itself. Control bytes update cells and cursor state; [`ConsoleSurface`]
//! lets a framebuffer surface (or a test double) consume the grid. The grid
//! never allocates and is safe to place in a kernel static.
//!
//! Supported ANSI subset (ESC = `0x1b`):
//!
//! - `ESC[2J`/`ESC[3J` clear the screen, `ESC[0J`/`ESC[J` erase from the
//!   cursor to the end of the screen and `ESC[1J` from the start;
//! - `ESC[H` / `ESC[f` cursor home and `ESC[r;cH` cursor position (clamped);
//! - `ESC[A`..`ESC[D` cursor movement, `ESC[E`/`ESC[F` next/previous line,
//!   `ESC[G` column and `ESC[d` row;
//! - `ESC[K` erase from the cursor to the end of the line (`0K` default);
//!   `1K` erases from the start of the line and `2K` the whole line;
//! - `ESC[?25l`/`ESC[?25h` hide/show the cursor;
//! - `ESC 7`/`ESC 8` save/restore the cursor;
//! - OSC/DCS/APC/PM strings (`ESC ]`, `ESC P`, `ESC ^`, `ESC _`) are
//!   consumed through BEL or ST, as are SGR sequences and unknown finals.
//!
//! Printable UTF-8 is decoded and transliterated to the ASCII font where a
//! glyph exists (Latin-1 accents, arrows, bullets, dashes and quotes);
//! unsupported code points become [`FALLBACK_CHAR`].
//!
//! The parser state, parameter buffer and pending wrap flag survive split
//! writes: a sequence may be delivered one byte at a time.

use crate::font::{self, FALLBACK_CHAR};
use crate::framebuffer::GfxError;

/// Maximum supported columns.
pub const MAX_COLS: u32 = 512;
/// Maximum supported rows.
pub const MAX_ROWS: u32 = 64;
/// Maximum supported cells (`MAX_COLS * MAX_ROWS`).
pub const MAX_CELLS: usize = (MAX_COLS * MAX_ROWS) as usize;
/// Horizontal tab stop interval.
pub const TAB_WIDTH: u32 = 8;

/// Errors returned when a grid geometry exceeds the static limits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridError {
    /// A grid needs at least one column.
    ZeroColumns,
    /// A grid needs at least one row.
    ZeroRows,
    /// Requested columns exceed [`MAX_COLS`].
    ColumnsAboveLimit,
    /// Requested rows exceed [`MAX_ROWS`].
    RowsAboveLimit,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ParserState {
    #[default]
    Ground,
    Escape,
    Csi,
    String,
    StringEscape,
}

/// A bounded, allocation-free character grid.
///
/// Cells store bytes exactly as printed; bytes outside printable ASCII are
/// stored as [`FALLBACK_CHAR`] (`?`). The font layer maps out-of-range bytes to
/// the same fallback glyph.
pub struct TextGrid {
    columns: u32,
    rows: u32,
    cells: [u8; MAX_CELLS],
    cursor_col: u32,
    cursor_row: u32,
    pending_wrap: bool,
    cursor_visible: bool,
    state: ParserState,
    params: [u16; 2],
    param_index: usize,
    private: bool,
    saved_col: u32,
    saved_row: u32,
    utf8_remaining: u8,
    utf8_codepoint: u32,
}

impl TextGrid {
    /// Creates a grid with `columns × rows` cells.
    pub fn new(columns: u32, rows: u32) -> Result<Self, GridError> {
        if columns == 0 {
            return Err(GridError::ZeroColumns);
        }
        if rows == 0 {
            return Err(GridError::ZeroRows);
        }
        if columns > MAX_COLS {
            return Err(GridError::ColumnsAboveLimit);
        }
        if rows > MAX_ROWS {
            return Err(GridError::RowsAboveLimit);
        }
        Ok(Self {
            columns,
            rows,
            cells: [b' '; MAX_CELLS],
            cursor_col: 0,
            cursor_row: 0,
            pending_wrap: false,
            cursor_visible: true,
            state: ParserState::Ground,
            params: [0; 2],
            param_index: 0,
            private: false,
            saved_col: 0,
            saved_row: 0,
            utf8_remaining: 0,
            utf8_codepoint: 0,
        })
    }

    /// Number of columns.
    pub const fn columns(&self) -> u32 {
        self.columns
    }

    /// Number of rows.
    pub const fn rows(&self) -> u32 {
        self.rows
    }

    /// Cursor position as `(column, row)`, both zero-based.
    pub const fn cursor(&self) -> (u32, u32) {
        (self.cursor_col, self.cursor_row)
    }

    /// Whether the cursor is rendered by [`Self::render`].
    pub const fn cursor_visible(&self) -> bool {
        self.cursor_visible
    }

    /// Enables or disables cursor rendering.
    pub const fn set_cursor_visible(&mut self, visible: bool) {
        self.cursor_visible = visible;
    }

    /// Returns one cell, or `None` when out of bounds.
    pub fn cell(&self, column: u32, row: u32) -> Option<u8> {
        if column >= self.columns || row >= self.rows {
            return None;
        }
        Some(self.cells[self.index(column, row)])
    }

    /// Returns the active row as a byte slice.
    pub fn row_cells(&self, row: u32) -> Option<&[u8]> {
        if row >= self.rows {
            return None;
        }
        let start = self.index(0, row);
        let end = start + self.columns as usize;
        Some(&self.cells[start..end])
    }

    /// Returns the active cells in row-major order.
    pub fn cells(&self) -> &[u8] {
        &self.cells[..self.active_len()]
    }

    /// Writes a byte string, interpreting control and escape sequences.
    pub fn print(&mut self, text: &str) {
        self.write_bytes(text.as_bytes());
    }

    /// Writes raw bytes, interpreting control and escape sequences.
    pub fn write_bytes(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.put_byte(byte);
        }
    }

    /// Processes a single byte, preserving parser state between calls.
    pub fn put_byte(&mut self, byte: u8) {
        match self.state {
            ParserState::Ground => self.ground(byte),
            ParserState::Escape => self.escape(byte),
            ParserState::Csi => self.csi(byte),
            ParserState::String => self.string(byte),
            ParserState::StringEscape => self.string_escape(byte),
        }
    }

    /// Clears all cells without moving the cursor.
    pub fn clear(&mut self) {
        let active = self.active_len();
        self.cells[..active].fill(b' ');
        self.pending_wrap = false;
    }

    /// Moves the cursor to the top-left cell.
    pub fn home(&mut self) {
        self.cursor_col = 0;
        self.cursor_row = 0;
        self.pending_wrap = false;
    }

    /// Moves the cursor, clamping both coordinates to the grid.
    pub fn set_cursor(&mut self, column: u32, row: u32) {
        self.cursor_col = column.min(self.columns - 1);
        self.cursor_row = row.min(self.rows - 1);
        self.pending_wrap = false;
    }

    /// Erases from the cursor to the end of the current line.
    pub fn erase_to_eol(&mut self) {
        let start = self.index(self.cursor_col, self.cursor_row);
        let end = self.index(0, self.cursor_row) + self.columns as usize;
        self.cells[start..end].fill(b' ');
        self.pending_wrap = false;
    }

    /// Erases from the start of the current line through the cursor.
    pub fn erase_from_start(&mut self) {
        let end = self.index(self.cursor_col, self.cursor_row) + 1;
        let start = self.index(0, self.cursor_row);
        self.cells[start..end].fill(b' ');
        self.pending_wrap = false;
    }

    /// Erases the whole current line.
    pub fn erase_line(&mut self) {
        let start = self.index(0, self.cursor_row);
        let end = start + self.columns as usize;
        self.cells[start..end].fill(b' ');
        self.pending_wrap = false;
    }

    /// Scrolls the grid contents up by `lines`, blanking the exposed rows.
    ///
    /// The cursor column is preserved and the cursor row is clamped to the
    /// last row. The newline path uses the same primitive and then pins the
    /// cursor to the bottom row.
    pub fn scroll_up(&mut self, lines: u32) {
        self.scroll_lines(lines);
        self.cursor_row = self.cursor_row.min(self.rows - 1);
        self.pending_wrap = false;
    }

    /// Draws every cell of the grid, then the cursor underline when visible.
    ///
    /// Returns [`GfxError::OutOfBounds`] when the surface has fewer columns or
    /// rows than the grid; no cell is drawn in that case.
    pub fn render(
        &self,
        surface: &mut impl ConsoleSurface,
        foreground: u32,
        background: u32,
        cursor_foreground: u32,
    ) -> Result<(), GfxError> {
        if surface.columns() < self.columns || surface.rows() < self.rows {
            return Err(GfxError::OutOfBounds);
        }
        let active = self.active_len();
        for (row, cells) in self.cells[..active]
            .chunks_exact(self.columns as usize)
            .enumerate()
        {
            for (column, &cell) in cells.iter().enumerate() {
                surface.draw_cell(column as u32, row as u32, cell, foreground, background)?;
            }
        }
        if self.cursor_visible {
            surface.draw_cursor(self.cursor_col, self.cursor_row, cursor_foreground)?;
        }
        Ok(())
    }

    fn active_len(&self) -> usize {
        self.columns as usize * self.rows as usize
    }

    fn index(&self, column: u32, row: u32) -> usize {
        row as usize * self.columns as usize + column as usize
    }

    fn ground(&mut self, byte: u8) {
        if self.utf8_remaining != 0 {
            if byte & 0xC0 == 0x80 {
                self.utf8_codepoint = (self.utf8_codepoint << 6) | u32::from(byte & 0x3F);
                self.utf8_remaining -= 1;
                if self.utf8_remaining == 0 {
                    let mapped = unicode_to_ascii(self.utf8_codepoint).unwrap_or(FALLBACK_CHAR);
                    self.put_printable(mapped);
                }
                return;
            }
            self.utf8_remaining = 0;
            self.put_printable(FALLBACK_CHAR);
        }
        match byte {
            0x08 => {
                self.cursor_col = self.cursor_col.saturating_sub(1);
                self.pending_wrap = false;
            }
            0x09 => self.tab(),
            0x0A => {
                self.cursor_col = 0;
                self.line_feed();
            }
            0x0D => {
                self.cursor_col = 0;
                self.pending_wrap = false;
            }
            0x1B => {
                self.state = ParserState::Escape;
                self.reset_params();
            }
            0x20..=0x7E => self.put_printable(byte),
            0xC2..=0xDF => {
                self.utf8_codepoint = u32::from(byte & 0x1F);
                self.utf8_remaining = 1;
            }
            0xE0..=0xEF => {
                self.utf8_codepoint = u32::from(byte & 0x0F);
                self.utf8_remaining = 2;
            }
            0xF0..=0xF4 => {
                self.utf8_codepoint = u32::from(byte & 0x07);
                self.utf8_remaining = 3;
            }
            0x00..=0x07 | 0x0B | 0x0C | 0x0E..=0x1A | 0x1C..=0x1F => {}
            _ => self.put_printable(FALLBACK_CHAR),
        }
    }

    fn tab(&mut self) {
        self.pending_wrap = false;
        let stop = (self.cursor_col / TAB_WIDTH + 1) * TAB_WIDTH;
        if stop < self.columns {
            self.cursor_col = stop;
        } else {
            self.cursor_col = 0;
            self.line_feed();
        }
    }

    fn put_printable(&mut self, byte: u8) {
        if self.pending_wrap {
            self.cursor_col = 0;
            self.line_feed();
        }
        let index = self.index(self.cursor_col, self.cursor_row);
        self.cells[index] = byte;
        if self.cursor_col + 1 < self.columns {
            self.cursor_col += 1;
        } else {
            self.pending_wrap = true;
        }
    }

    fn line_feed(&mut self) {
        self.pending_wrap = false;
        if self.cursor_row + 1 < self.rows {
            self.cursor_row += 1;
        } else {
            self.scroll_lines(1);
            self.cursor_row = self.rows - 1;
        }
    }

    fn scroll_lines(&mut self, lines: u32) {
        let lines = lines.min(self.rows);
        if lines == 0 {
            return;
        }
        let columns = self.columns as usize;
        let rows = self.rows as usize;
        let shift = lines as usize * columns;
        let active = rows * columns;
        self.cells.copy_within(shift..active, 0);
        self.cells[active - shift..active].fill(b' ');
        self.pending_wrap = false;
    }

    fn reset_params(&mut self) {
        self.params = [0; 2];
        self.param_index = 0;
        self.private = false;
    }

    fn escape(&mut self, byte: u8) {
        match byte {
            b'[' => {
                self.state = ParserState::Csi;
                self.reset_params();
            }
            b']' | b'P' | b'^' | b'_' => {
                self.state = ParserState::String;
            }
            b'7' => {
                self.saved_col = self.cursor_col;
                self.saved_row = self.cursor_row;
                self.state = ParserState::Ground;
            }
            b'8' => {
                self.set_cursor(self.saved_col, self.saved_row);
                self.state = ParserState::Ground;
            }
            b'M' => {
                self.cursor_row = self.cursor_row.saturating_sub(1);
                self.pending_wrap = false;
                self.state = ParserState::Ground;
            }
            b'D' => {
                self.line_feed();
                self.state = ParserState::Ground;
            }
            b'E' => {
                self.cursor_col = 0;
                self.line_feed();
                self.state = ParserState::Ground;
            }
            b'\\' => self.state = ParserState::Ground,
            0x1B => {}
            _ => self.state = ParserState::Ground,
        }
    }

    fn string(&mut self, byte: u8) {
        if byte == 0x07 {
            self.state = ParserState::Ground;
        } else if byte == 0x1B {
            self.state = ParserState::StringEscape;
        }
    }

    fn string_escape(&mut self, byte: u8) {
        if byte == b'\\' {
            self.state = ParserState::Ground;
        } else if byte != 0x1B {
            self.state = ParserState::String;
        }
    }

    fn csi(&mut self, byte: u8) {
        match byte {
            0x1B => {
                self.state = ParserState::Escape;
                self.reset_params();
            }
            b'0'..=b'9' => {
                let digit = (byte - b'0') as u16;
                let index = self.param_index;
                self.params[index] = self.params[index].saturating_mul(10).saturating_add(digit);
            }
            b';' => {
                if self.param_index + 1 < self.params.len() {
                    self.param_index += 1;
                }
            }
            b'?' | b'>' | b'<' | b'!' | b'=' => {
                if self.param_index == 0 && self.params == [0; 2] {
                    self.private = true;
                }
            }
            0x40..=0x7E => {
                self.apply_csi(byte);
                self.state = ParserState::Ground;
            }
            _ => {}
        }
    }

    fn apply_csi(&mut self, final_byte: u8) {
        let first = self.params[0];
        let second = self.params[1];
        if self.private {
            match (final_byte, first) {
                (b'l', 25) => self.cursor_visible = false,
                (b'h', 25) => self.cursor_visible = true,
                _ => {}
            }
            return;
        }
        let count = u32::from(first.max(1));
        match final_byte {
            b'J' => match first {
                0 => self.erase_to_end_of_screen(),
                1 => self.erase_from_start_of_screen(),
                _ => self.clear(),
            },
            b'H' | b'f' => {
                let row = u32::from(first.max(1) - 1);
                let column = u32::from(second.max(1) - 1);
                self.set_cursor(column, row);
            }
            b'A' => self.cursor_up(count),
            b'B' => self.cursor_down(count),
            b'C' => self.cursor_col = (self.cursor_col.saturating_add(count)).min(self.columns - 1),
            b'D' => self.cursor_col = self.cursor_col.saturating_sub(count),
            b'E' => {
                self.cursor_down(count);
                self.cursor_col = 0;
            }
            b'F' => {
                self.cursor_up(count);
                self.cursor_col = 0;
            }
            b'G' => self.cursor_col = u32::from(first.max(1) - 1).min(self.columns - 1),
            b'd' => self.cursor_row = u32::from(first.max(1) - 1).min(self.rows - 1),
            b'K' => match first {
                1 => self.erase_from_start(),
                2 => self.erase_line(),
                _ => self.erase_to_eol(),
            },
            b'm' => {}
            _ => {}
        }
        self.pending_wrap = false;
    }

    fn cursor_up(&mut self, count: u32) {
        self.cursor_row = self.cursor_row.saturating_sub(count);
    }

    fn cursor_down(&mut self, count: u32) {
        self.cursor_row = self.cursor_row.saturating_add(count).min(self.rows - 1);
    }

    fn erase_to_end_of_screen(&mut self) {
        let start = self.index(self.cursor_col, self.cursor_row);
        let active = self.active_len();
        self.cells[start..active].fill(b' ');
        self.pending_wrap = false;
    }

    fn erase_from_start_of_screen(&mut self) {
        let end = self.index(self.cursor_col, self.cursor_row) + 1;
        self.cells[..end].fill(b' ');
        self.pending_wrap = false;
    }
}

/// Transliterate common printable Unicode code points to the ASCII font.
fn unicode_to_ascii(code: u32) -> Option<u8> {
    match code {
        0x2190 | 0x25C0 => Some(b'<'),
        0x2191 | 0x25B2 => Some(b'^'),
        0x2192 | 0x25B6 => Some(b'>'),
        0x2193 | 0x25BC => Some(b'v'),
        0x2022 | 0x00B7 | 0x2219 => Some(b'*'),
        0x2026 => Some(b'.'),
        0x2013 | 0x2014 => Some(b'-'),
        0x2018 | 0x2019 => Some(b'\''),
        0x201C | 0x201D => Some(b'"'),
        0x00A0 => Some(b' '),
        0x00DF => Some(b's'),
        0x00C0..=0x00C5 => Some(b'A'),
        0x00C7 => Some(b'C'),
        0x00C8..=0x00CB => Some(b'E'),
        0x00CC..=0x00CF => Some(b'I'),
        0x00D1 => Some(b'N'),
        0x00D2..=0x00D6 | 0x00D8 => Some(b'O'),
        0x00D9..=0x00DC => Some(b'U'),
        0x00DD => Some(b'Y'),
        0x00E0..=0x00E5 => Some(b'a'),
        0x00E7 => Some(b'c'),
        0x00E8..=0x00EB => Some(b'e'),
        0x00EC..=0x00EF => Some(b'i'),
        0x00F1 => Some(b'n'),
        0x00F2..=0x00F6 | 0x00F8 => Some(b'o'),
        0x00F9..=0x00FC => Some(b'u'),
        0x00FD | 0x00FF => Some(b'y'),
        0x20AC => Some(b'E'),
        0x00..=0x7F => Some(code as u8),
        _ => None,
    }
}

/// A drawable cell surface used by [`TextGrid::render`].
///
/// Coordinates are cell coordinates; the implementation maps them to pixels.
/// This is the seam that keeps `TextGrid` independent from the framebuffer.
pub trait ConsoleSurface {
    /// Cell width in pixels.
    fn cell_width(&self) -> u32;
    /// Cell height in pixels.
    fn cell_height(&self) -> u32;
    /// Number of text columns.
    fn columns(&self) -> u32;
    /// Number of text rows.
    fn rows(&self) -> u32;
    /// Draws one glyph cell with foreground and background pixel words.
    fn draw_cell(
        &mut self,
        column: u32,
        row: u32,
        glyph: u8,
        foreground: u32,
        background: u32,
    ) -> Result<(), GfxError>;
    /// Erases one cell to the background word.
    fn erase_cell(&mut self, column: u32, row: u32, background: u32) -> Result<(), GfxError>;
    /// Draws the cursor underline for one cell.
    fn draw_cursor(&mut self, column: u32, row: u32, foreground: u32) -> Result<(), GfxError>;
    /// Clears the whole surface to the background word.
    fn clear_all(&mut self, background: u32) -> Result<(), GfxError>;
    /// Scrolls a band of rows up, blanking the exposed bottom rows.
    fn scroll_up(
        &mut self,
        top: u32,
        bottom: u32,
        lines: u32,
        background: u32,
    ) -> Result<(), GfxError>;
}

/// Returns the fallback glyph used for non-ASCII bytes.
pub fn fallback_glyph() -> &'static font::Glyph {
    font::glyph(FALLBACK_CHAR)
}

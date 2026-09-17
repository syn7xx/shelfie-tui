//! Text layout and editing helpers shared by the item form and detail views.

/// A single displayed line produced by wrapping, with the char range of the
/// source text it covers. Indices are in `char`s, not bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayLine {
    pub text: String,
    /// Inclusive char index where this line starts in the source.
    pub start: usize,
    /// Exclusive char index where this line ends. For a paragraph that ends in
    /// an explicit `\n`, this includes the newline so a caret before it maps here.
    pub end: usize,
}

/// Byte index of the next char boundary strictly after `pos`.
pub fn next_char_boundary(s: &str, pos: usize) -> usize {
    s[pos..]
        .chars()
        .next()
        .map(|c| pos + c.len_utf8())
        .unwrap_or(pos)
}

/// Byte index of the previous char boundary strictly before `pos`.
pub fn prev_char_boundary(s: &str, mut pos: usize) -> usize {
    if pos == 0 {
        return 0;
    }
    pos -= 1;
    while pos > 0 && !s.is_char_boundary(pos) {
        pos -= 1;
    }
    pos
}

/// Number of chars in `s[..byte]`. `byte` must be on a char boundary.
pub fn byte_to_char(s: &str, byte: usize) -> usize {
    s[..byte.min(s.len())].chars().count()
}

/// Wrap `text` at `width` display chars, preserving every char (including
/// spaces) so a caret can be mapped back to the source. Explicit `\n`s always
/// start a new line; a paragraph longer than `width` is word-wrapped, falling
/// back to a hard break for words longer than the width.
pub fn wrap_positions(text: &str, width: usize) -> Vec<DisplayLine> {
    let width = width.max(1);
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let mut out = Vec::new();
    let mut para_start = 0usize;
    loop {
        let mut nl = para_start;
        while nl < n && chars[nl] != '\n' {
            nl += 1;
        }
        let has_newline = nl < n;
        wrap_paragraph(&chars, para_start, nl, has_newline, width, &mut out);
        if !has_newline {
            break;
        }
        para_start = nl + 1;
    }
    if out.is_empty() {
        out.push(DisplayLine {
            text: String::new(),
            start: 0,
            end: 0,
        });
    }
    out
}

fn wrap_paragraph(
    chars: &[char],
    ps: usize,
    pe: usize,
    has_newline: bool,
    width: usize,
    out: &mut Vec<DisplayLine>,
) {
    let mut row_start = ps;
    let mut last_space: Option<usize> = None;
    let mut idx = ps;
    while idx < pe {
        if chars[idx] == ' ' {
            last_space = Some(idx);
        }
        if idx - row_start + 1 > width {
            let brk = match last_space {
                Some(s) if s > row_start => s + 1,
                _ => idx,
            };
            out.push(make_line(chars, row_start, brk, None));
            row_start = brk;
            last_space = None;
            if row_start > idx {
                idx = row_start;
            }
            continue;
        }
        idx += 1;
    }
    let end = if has_newline { pe + 1 } else { pe };
    out.push(make_line(chars, row_start, pe, Some(end)));
}

fn make_line(chars: &[char], start: usize, end: usize, forced_end: Option<usize>) -> DisplayLine {
    DisplayLine {
        text: chars[start..end].iter().collect(),
        start,
        end: forced_end.unwrap_or(end),
    }
}

/// Wrap `text` into plain display lines (see [`wrap_positions`]).
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    wrap_positions(text, width)
        .into_iter()
        .map(|l| l.text)
        .collect()
}

/// Map a caret char index to `(display row, column)` for wrapped `lines`.
pub fn locate(lines: &[DisplayLine], cursor_char: usize) -> (usize, usize) {
    let last = lines.len().saturating_sub(1);
    for (i, line) in lines.iter().enumerate() {
        if cursor_char < line.end || i == last {
            let col = cursor_char.saturating_sub(line.start);
            return (i, col.min(line.text.chars().count()));
        }
    }
    (last, 0)
}

fn line_start_byte(s: &str, pos: usize) -> usize {
    s[..pos].rfind('\n').map(|i| i + 1).unwrap_or(0)
}

fn line_end_byte(s: &str, pos: usize) -> usize {
    s[pos..].find('\n').map(|i| pos + i).unwrap_or(s.len())
}

/// Move the caret one char to the left.
pub fn move_left(s: &str, pos: usize) -> usize {
    prev_char_boundary(s, pos)
}

/// Move the caret one char to the right.
pub fn move_right(s: &str, pos: usize) -> usize {
    next_char_boundary(s, pos)
}

/// Move the caret to the start of its logical line.
pub fn move_home(s: &str, pos: usize) -> usize {
    line_start_byte(s, pos)
}

/// Move the caret to the end of its logical line.
pub fn move_end(s: &str, pos: usize) -> usize {
    line_end_byte(s, pos)
}

/// Move the caret up one logical line, preserving the column where possible.
pub fn move_up(s: &str, pos: usize) -> usize {
    let ls = line_start_byte(s, pos);
    if ls == 0 {
        return 0;
    }
    let col = s[ls..pos].chars().count();
    let prev_ls = line_start_byte(s, ls - 1);
    let prev_end = ls - 1;
    let mut p = prev_ls;
    for _ in 0..col {
        if p < prev_end {
            p = next_char_boundary(s, p);
        } else {
            break;
        }
    }
    p
}

/// Move the caret down one logical line, preserving the column where possible.
pub fn move_down(s: &str, pos: usize) -> usize {
    let le = line_end_byte(s, pos);
    if le >= s.len() {
        return s.len();
    }
    let col = s[line_start_byte(s, pos)..pos].chars().count();
    let next_ls = le + 1;
    let next_end = line_end_byte(s, next_ls);
    let mut p = next_ls;
    for _ in 0..col {
        if p < next_end {
            p = next_char_boundary(s, p);
        } else {
            break;
        }
    }
    p
}

/// Insert `c` at `pos`, advancing it past the inserted char.
pub fn insert_char(s: &mut String, pos: &mut usize, c: char) {
    s.insert(*pos, c);
    *pos += c.len_utf8();
}

/// Delete the char before `pos`, moving it back.
pub fn backspace(s: &mut String, pos: &mut usize) {
    let prev = prev_char_boundary(s, *pos);
    if prev < *pos {
        s.remove(prev);
        *pos = prev;
    }
}

/// Delete the char after `pos`; the caret does not move.
pub fn delete_next(s: &mut String, pos: usize) {
    let next = next_char_boundary(s, pos);
    if next > pos {
        s.remove(pos);
    }
}

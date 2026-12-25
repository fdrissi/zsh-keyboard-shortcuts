//! Lays a sheet out as text for zsh to show below the prompt. The colors are zsh prompt escapes
//! (`%B` bold, `%F` color), so they follow the terminal's own theme.

use crate::shortcuts::{CONTROL, Column, OPTION};
use crate::trigger::Modifier;

// Distances, in characters.
const MARGIN: usize = 2;
const KEY_TO_LABEL: usize = 2;
const BETWEEN_COLUMNS: usize = 4;

/// What the terminal still needs before the keys work: a sentence, then the setting.
pub type Setup = [&'static str; 2];

/// The sheet for a terminal this many characters wide, or `None` if it is too narrow for one.
pub fn sheet(modifier: Modifier, setup: Option<Setup>, columns: usize) -> Option<String> {
    let (symbol, list) = match modifier {
        Modifier::Control => ("⌃", CONTROL),
        Modifier::Option => ("⌥", OPTION),
    };
    layout(symbol, list, setup, columns)
}

fn layout(symbol: &str, list: &[Column], setup: Option<Setup>, columns: usize) -> Option<String> {
    // The last character stays free, because writing there can make the terminal start a new line.
    let room = columns.checked_sub(MARGIN + 1)?;
    // Side by side as far as they fit, the rest below.
    let mut bands: Vec<Vec<Column>> = Vec::new();
    let mut used = 0;
    for column in list {
        let width = width(column);
        used += BETWEEN_COLUMNS + width;
        match bands.last_mut() {
            Some(band) if used <= room => band.push(column),
            _ if width <= room => {
                bands.push(vec![column]);
                used = width;
            }
            _ => return None,
        }
    }

    let mut lines = vec![String::new()];
    for band in bands {
        for row in 0..band.iter().map(|c| c.len()).max().unwrap_or(0) {
            lines.push(line(symbol, &band, row, setup.is_some()));
        }
    }
    if let Some([why, setting]) = setup {
        lines.extend([String::new(), format!("  %B{why}%b"), format!("  {setting}")]);
    }
    Some(lines.join("\n"))
}

/// One row across a band of columns. Keys that do not work yet are dimmed.
fn line(symbol: &str, band: &[Column], row: usize, off: bool) -> String {
    let mut line = String::new();
    let mut space = MARGIN;
    for column in band {
        let mut width = width(column);
        if let Some((key, label)) = column.get(row) {
            line += &" ".repeat(space);
            line += &match (off, escape(key), escape(label)) {
                (false, key, label) => format!("%B%F{{cyan}}{symbol}{key}%f%b  {label}"),
                (true, key, label) => format!("%{{\x1b[2m%}}{symbol}{key}  {label}%{{\x1b[22m%}}"),
            };
            width -= cell(key, label);
            space = 0;
        }
        space += width + BETWEEN_COLUMNS;
    }
    line
}

fn width(column: Column) -> usize {
    column.iter().map(|(key, label)| cell(key, label)).max().unwrap_or(0)
}

/// Characters taken by a key with its modifier, and its label.
fn cell(key: &str, label: &str) -> usize {
    1 + key.chars().count() + KEY_TO_LABEL + label.chars().count()
}

fn escape(text: &str) -> String {
    text.replace('%', "%%")
}

#[cfg(test)]
mod tests {
    use super::*;

    const HINT: Setup = ["These keys are off.", "Settings › Keys"];

    /// The text as it looks on screen, without colors.
    fn plain(sheet: &str) -> String {
        let mut out = String::new();
        let mut rest = sheet.chars();
        while let Some(c) = rest.next() {
            match c {
                '%' => match rest.next() {
                    Some('%') => out.push('%'),
                    Some('F') => while rest.next() != Some('}') {},
                    Some('{') => while rest.next() != Some('}') {},
                    Some('B' | 'b' | 'f') => {}
                    other => panic!("unexpected escape {other:?}"),
                },
                c => out.push(c),
            }
        }
        out
    }

    #[test]
    fn three_columns_in_a_normal_terminal() {
        let text = plain(&sheet(Modifier::Control, None, 80).unwrap());
        assert_eq!(
            text,
            [
                "",
                "  ⌃A  Start of line     ⌃W  Delete word              ⌃C  Stop command",
                "  ⌃E  End of line       ⌃U  Delete line              ⌃Z  Pause (fg to resume)",
                "  ⌃R  Search history    ⌃K  Delete to end of line    ⌃L  Clear screen",
                "  ⌃_  Undo              ⌃Y  Paste deleted text       ⌃D  Close shell",
            ]
            .join("\n")
        );
    }

    #[test]
    fn columns_wrap_in_a_narrow_terminal_and_nothing_is_lost() {
        for modifier in [Modifier::Control, Modifier::Option] {
            for columns in 30..200 {
                let text = plain(&sheet(modifier, Some(HINT), columns).unwrap());
                assert!(text.lines().all(|l| l.chars().count() < columns), "too wide for {columns}:\n{text}");
                let list = if modifier == Modifier::Control { CONTROL } else { OPTION };
                for (key, label) in list.iter().copied().flatten() {
                    assert_eq!(text.matches(&format!("{key}  {label}")).count(), 1, "{label} at {columns}:\n{text}");
                }
            }
        }
    }

    #[test]
    fn stays_away_when_the_terminal_is_too_narrow() {
        assert_eq!(sheet(Modifier::Control, None, 27), None);
        assert!(sheet(Modifier::Control, None, 28).is_some());
    }

    #[test]
    fn says_what_to_set_up_when_the_keys_are_off() {
        let text = plain(&sheet(Modifier::Option, Some(HINT), 80).unwrap());
        assert!(text.ends_with("\n\n  These keys are off.\n  Settings › Keys"), "{text}");
    }

    #[test]
    fn percent_signs_in_a_label_are_shown_as_typed() {
        let text = layout("⌃", &[&[("P", "Show 50% more")]], None, 80).unwrap();
        assert!(text.contains("Show 50%% more"));
        assert!(plain(&text).contains("Show 50% more"));
    }
}

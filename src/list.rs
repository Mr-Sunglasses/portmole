//! Non-interactive output: a table for people, JSON for scripts.

use std::{
    fmt::Write as _,
    io::{self, Write as _},
};

use anstyle::{AnsiColor, Style};
use anyhow::Result;

use crate::ports::PortEntry;

const HEADERS: [&str; 7] = [
    "PORT", "PROTO", "ADDRESS", "PID", "PROCESS", "USER", "COMMAND",
];
/// Shown where a value is not available to us.
pub const UNKNOWN: &str = "-";

pub fn print_table(entries: &[PortEntry]) -> Result<()> {
    print(&table(entries))
}

pub fn print_json(entries: &[PortEntry]) -> Result<()> {
    print(&(serde_json::to_string_pretty(entries)? + "\n"))
}

/// Writes to stdout, dropping colors when it is not a terminal and treating a
/// closed pipe (`portmole list | head`) as success.
fn print(text: &str) -> Result<()> {
    let mut stdout = anstream::stdout().lock();
    match stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => Err(error.into()),
        _ => Ok(()),
    }
}

pub fn cells(entry: &PortEntry) -> [String; 7] {
    let or_unknown = |value: &Option<String>| value.clone().unwrap_or_else(|| UNKNOWN.into());
    [
        entry.port.to_string(),
        entry.protocol.to_string(),
        entry.address.to_string(),
        or_unknown(&entry.pid.map(|pid| pid.to_string())),
        or_unknown(&entry.process),
        or_unknown(&entry.user),
        or_unknown(&entry.command),
    ]
}

fn table(entries: &[PortEntry]) -> String {
    let rows: Vec<_> = entries.iter().map(cells).collect();
    let widths: [usize; 7] = std::array::from_fn(|column| {
        rows.iter()
            .map(|row| row[column].chars().count())
            .chain([HEADERS[column].len()])
            .max()
            .unwrap_or_default()
    });

    let header = Style::new().bold();
    let mut out = String::new();
    write_row(&mut out, &HEADERS.map(String::from), &widths, |_| header);
    for (entry, row) in entries.iter().zip(&rows) {
        write_row(&mut out, row, &widths, |column| {
            let color = match column {
                0 => AnsiColor::Cyan,
                2 if entry.is_exposed() => AnsiColor::Yellow,
                2 => AnsiColor::Green,
                4 => AnsiColor::Magenta,
                _ => return Style::new(),
            };
            color.on_default()
        });
    }
    out
}

fn write_row(
    out: &mut String,
    row: &[String; 7],
    widths: &[usize; 7],
    style: impl Fn(usize) -> Style,
) {
    for (column, (cell, &width)) in row.iter().zip(widths).enumerate() {
        let style = style(column);
        // The last column is not padded, to avoid trailing whitespace.
        let width = if column == row.len() - 1 { 0 } else { width };
        let separator = if column == 0 { "" } else { "  " };
        write!(out, "{separator}{style}{cell:<width$}{style:#}")
            .expect("writing to a String cannot fail");
    }
    out.push('\n');
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::tests::entry;

    #[test]
    fn columns_line_up() {
        let mut hidden = entry(80, "nginx", 1);
        hidden.pid = None;
        hidden.process = None;
        hidden.command = None;
        let table = table(&[hidden, entry(30000, "postgres", 4242)]);
        let plain = anstream::adapter::strip_str(&table).to_string();
        assert_eq!(
            plain,
            "PORT   PROTO  ADDRESS    PID   PROCESS   USER  COMMAND\n\
             80     TCP    127.0.0.1  -     -         mole  -\n\
             30000  TCP    127.0.0.1  4242  postgres  mole  /usr/bin/postgres --serve\n"
        );
    }
}

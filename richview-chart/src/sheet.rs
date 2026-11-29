//! A table's rows as the two files a reader downloads, CSV and Excel (`.xlsx`). It performs no
//! I/O: the host reads the rows from the page and hands over the bytes it gets back.
//!
//! Both files hold the same sheet. The CSV follows the chart CSV's rules (FEA-CH-48): UTF-8, a
//! header line, one line per row, standard quoting, numbers as plain digits and never more of
//! them than the table shows. The workbook has one worksheet in which a number is a number at
//! the precision the table shows, a date column holds real dates, and everything else is text
//! exactly as the table has it; no value is ever more precise than the author made it.

use crate::numbers;

/// One CSV field with standard quoting: a field holding a comma, a quote, a line break or an
/// edge space is quoted, with its quotes doubled. The chart CSV uses this one function too, so
/// both downloads quote alike.
pub fn csv_field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) || text.starts_with(' ') || text.ends_with(' ') {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}

/// One cell of a table body, as the table shows it.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    /// A missing value.
    Empty,
    /// A number at the precision the table shows, how many decimals it shows, and whether it
    /// shows as a percentage (a share of 0.452 shown as `45.2%`). A number with more digits than
    /// a double holds is not one: it arrives as text, with every digit.
    Number { value: f64, decimals: usize, percent: bool },
    /// Text as the source wrote it, an ISO date included.
    Text(String),
}

/// A table's header and rows in the author's order, every row the data has.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sheet {
    /// The worksheet's name; made fit for Excel when written.
    pub name: String,
    pub header: Vec<String>,
    pub rows: Vec<Vec<Cell>>,
}

impl Cell {
    /// A number as a table cell shows it: the value, and the decimals and the percent sign of
    /// its shown text (`1.50` shows two decimals where 1.5 has one). A number whose shown text
    /// has more than 15 significant digits is more than a double holds, so it becomes the text
    /// of its digits, every one kept (FEA-CH-37).
    pub fn shown(value: f64, text: &str, comma: bool) -> Cell {
        match scan(text, comma) {
            Some(wide) if wide.significant() > 15 => Cell::Text(wide.plain),
            Some(shown) => Cell::Number {
                value,
                decimals: shown.decimals,
                percent: shown.percent,
            },
            None => Cell::Number {
                value,
                decimals: decimals_of(value),
                percent: false,
            },
        }
    }
}

/// The first number in a cell's shown text.
struct Shown {
    /// Its digits with a `.` for a decimal point and a `-` for a minus, no grouping.
    plain: String,
    /// The digits after its decimal point, `0` for a figure with a letter on its digits (`1.2k`).
    decimals: usize,
    /// Whether a percent sign follows it.
    percent: bool,
}

impl Shown {
    /// The digits that carry the number: all but the leading zeros.
    fn significant(&self) -> usize {
        let digits: Vec<char> = self.plain.chars().filter(char::is_ascii_digit).collect();
        let zeros = digits.iter().take_while(|c| **c == '0').count();
        digits.len() - zeros
    }
}

/// Read the first number of a cell's shown text. `comma` says the page's language writes its
/// decimals with a comma; every other separator inside the number is then a grouping.
fn scan(text: &str, comma: bool) -> Option<Shown> {
    let decimal = if comma { ',' } else { '.' };
    let chars: Vec<char> = text.chars().collect();
    let start = chars.iter().position(char::is_ascii_digit)?;
    let mut plain = String::new();
    if start > 0 && matches!(chars[start - 1], '-' | '\u{2212}') {
        plain.push('-');
    }
    let (mut at, mut end) = (start, start);
    let mut fraction: Option<usize> = None;
    while at < chars.len() {
        let c = chars[at];
        if c.is_ascii_digit() {
            plain.push(c);
            if let Some(n) = fraction.as_mut() {
                *n += 1;
            }
            at += 1;
            end = at;
        } else if c == decimal {
            if fraction.is_some() {
                return None;
            }
            fraction = Some(0);
            plain.push('.');
            at += 1;
        } else if matches!(c, ',' | '.' | ' ' | '\u{a0}' | '\u{202f}')
            && fraction.is_none()
            && chars.get(at + 1).is_some_and(char::is_ascii_digit)
        {
            at += 1;
        } else {
            break;
        }
    }
    if plain.ends_with('.') {
        plain.pop();
    }
    let lettered = chars.get(end).is_some_and(|c| c.is_alphabetic());
    let percent = chars[end..].iter().find(|c| !c.is_whitespace()) == Some(&'%');
    Some(Shown {
        plain,
        decimals: if lettered { 0 } else { fraction.unwrap_or(0).min(10) },
        percent,
    })
}

/// The decimals of the first number in a cell's shown text.
pub fn shown_decimals(text: &str, comma: bool) -> usize {
    scan(text, comma).map_or(0, |s| s.decimals)
}

impl Sheet {
    /// The CSV file: a header line, then one line per row, each ending in CRLF as the chart CSV's
    /// do. A number is written as `numbers::csv_number` writes the chart's.
    pub fn csv(&self) -> String {
        let mut out = String::new();
        let header: Vec<String> = self.header.iter().map(|h| csv_field(h)).collect();
        out.push_str(&header.join(","));
        out.push_str("\r\n");
        for row in &self.rows {
            let fields: Vec<String> = row
                .iter()
                .map(|cell| match cell {
                    Cell::Empty => String::new(),
                    Cell::Number { value, .. } => numbers::csv_number(*value),
                    Cell::Text(text) => csv_field(text),
                })
                .collect();
            out.push_str(&fields.join(","));
            out.push_str("\r\n");
        }
        out
    }

    /// The Excel workbook: one worksheet, the header in bold above the frozen first row, numbers
    /// as numbers in the table's number of decimals, the dates of a date column as dates, and
    /// the rest as text. A cell holds at most 32,767 characters, as a worksheet does.
    pub fn xlsx(&self) -> Vec<u8> {
        let columns = self.header.len().max(self.rows.iter().map(Vec::len).max().unwrap_or(0));
        let kinds: Vec<Column> = (0..columns).map(|c| self.column(c)).collect();
        let mut styles = Styles::default();
        let mut data = String::new();
        data.push_str("<sheetData>");
        if columns > 0 {
            data.push_str("<row r=\"1\">");
            for (c, text) in self.header.iter().enumerate() {
                push_text(&mut data, &cell_ref(c, 1), text, Some(1));
            }
            data.push_str("</row>");
        }
        for (r, row) in self.rows.iter().enumerate() {
            let number = r + 2;
            data.push_str(&format!("<row r=\"{number}\">"));
            for (c, cell) in row.iter().enumerate() {
                let at = cell_ref(c, number);
                match cell {
                    Cell::Empty => {}
                    Cell::Number { value, percent, .. } => {
                        let style = styles.number(kinds[c].decimals, *percent);
                        data.push_str(&format!("<c r=\"{at}\" s=\"{style}\"><v>{value}</v></c>"));
                    }
                    Cell::Text(text) => match kinds[c].date.then(|| excel_date(text)).flatten() {
                        Some((serial, true)) => data.push_str(&format!("<c r=\"{at}\" s=\"3\"><v>{serial}</v></c>")),
                        Some((serial, false)) => data.push_str(&format!("<c r=\"{at}\" s=\"2\"><v>{serial}</v></c>")),
                        None => push_text(&mut data, &at, text, None),
                    },
                }
            }
            data.push_str("</row>");
        }
        data.push_str("</sheetData>");
        let widths = self.widths(columns);
        let mut sheet = String::from(concat!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>",
            "<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">",
            "<sheetViews><sheetView workbookViewId=\"0\">",
            "<pane ySplit=\"1\" topLeftCell=\"A2\" activePane=\"bottomLeft\" state=\"frozen\"/>",
            "<selection pane=\"bottomLeft\"/></sheetView></sheetViews>",
            "<sheetFormatPr defaultRowHeight=\"15\"/>"
        ));
        if columns > 0 {
            sheet.push_str("<cols>");
            for (c, width) in widths.iter().enumerate() {
                sheet.push_str(&format!(
                    "<col min=\"{n}\" max=\"{n}\" width=\"{width}\" customWidth=\"1\"/>",
                    n = c + 1
                ));
            }
            sheet.push_str("</cols>");
        }
        sheet.push_str(&data);
        sheet.push_str("</worksheet>");
        let workbook = format!(
            concat!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>",
                "<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" ",
                "xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">",
                "<sheets><sheet name=\"{}\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>"
            ),
            xml_text(&sheet_name(&self.name))
        );
        let mut zip = Zip::default();
        zip.add("[Content_Types].xml", CONTENT_TYPES.as_bytes());
        zip.add("_rels/.rels", ROOT_RELS.as_bytes());
        zip.add("xl/workbook.xml", workbook.as_bytes());
        zip.add("xl/_rels/workbook.xml.rels", WORKBOOK_RELS.as_bytes());
        zip.add("xl/styles.xml", styles.xml().as_bytes());
        zip.add("xl/worksheets/sheet1.xml", sheet.as_bytes());
        zip.finish()
    }

    /// What a column holds: the most decimals its numbers have, and whether it is a date column:
    /// every cell it has is the text of an ISO date.
    fn column(&self, c: usize) -> Column {
        let mut decimals = 0;
        let mut dates = 0;
        let mut others = 0;
        for cell in self.rows.iter().filter_map(|row| row.get(c)) {
            match cell {
                Cell::Empty => {}
                Cell::Number { decimals: shown, .. } => {
                    decimals = decimals.max(*shown);
                    others += 1;
                }
                Cell::Text(text) if looks_like_iso_date(text) => dates += 1,
                Cell::Text(_) => others += 1,
            }
        }
        Column {
            decimals,
            date: dates > 0 && others == 0,
        }
    }

    /// Each column's width in characters: its longest text among the header and the first rows,
    /// with a little room, between 8 and 60.
    fn widths(&self, columns: usize) -> Vec<f64> {
        (0..columns)
            .map(|c| {
                let header = self.header.get(c).map_or(0, |h| h.chars().count());
                let body = self
                    .rows
                    .iter()
                    .take(200)
                    .filter_map(|row| row.get(c))
                    .map(|cell| match cell {
                        Cell::Empty => 0,
                        Cell::Number { value, decimals, .. } => format!("{:.*}", *decimals, value).chars().count(),
                        Cell::Text(text) => text.lines().map(|l| l.chars().count()).max().unwrap_or(0),
                    })
                    .max()
                    .unwrap_or(0);
                (header.max(body) as f64 + 2.0).clamp(8.0, 60.0)
            })
            .collect()
    }
}

/// What the cells of one column share.
struct Column {
    decimals: usize,
    date: bool,
}

/// The decimals a number is written with: as many as its shortest exact text has, at most ten.
fn decimals_of(n: f64) -> usize {
    let text = format!("{n}");
    text.split_once('.').map_or(0, |(_, fraction)| fraction.len()).min(10)
}

/// The file name a table downloads under, without its extension: its title with the characters
/// a file name cannot hold made spaces, at most 80 characters, and `table` for a table with no
/// title.
pub fn file_stem(title: &str) -> String {
    let spaced: String = title
        .chars()
        .map(|c| {
            if c.is_control() || "\\/:*?\"<>|".contains(c) {
                ' '
            } else {
                c
            }
        })
        .collect();
    let words: Vec<&str> = spaced.split_whitespace().collect();
    let stem: String = words.join(" ").chars().take(80).collect();
    let stem = stem.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if stem.is_empty() {
        "table".to_owned()
    } else {
        stem.to_owned()
    }
}

/// A worksheet name Excel accepts: at most 31 characters, none of `[ ] : * ? / \`, not starting
/// or ending in an apostrophe, and `Table` when nothing is left.
fn sheet_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "[]:*?/\\".contains(c) {
                ' '
            } else {
                c
            }
        })
        .collect();
    let words: Vec<&str> = cleaned.split_whitespace().collect();
    let joined: String = words.join(" ").chars().take(31).collect();
    let trimmed = joined.trim_matches(|c: char| c == '\'' || c.is_whitespace());
    if trimmed.is_empty() {
        "Table".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// Whether the text is an ISO date or date and time as a table shows them: `2024-03`,
/// `2024-03-05`, with a time `2024-03-05T14:30[:00[.5]]` and a zone `Z` or `+01:00`.
pub fn looks_like_iso_date(text: &str) -> bool {
    let b = text.as_bytes();
    let digits = |from: usize, n: usize| b.len() >= from + n && b[from..from + n].iter().all(u8::is_ascii_digit);
    if !(digits(0, 4) && b.get(4) == Some(&b'-') && digits(5, 2)) {
        return false;
    }
    let mut at = 7;
    if at == b.len() {
        return true;
    }
    if !(b[at] == b'-' && digits(at + 1, 2)) {
        return false;
    }
    at += 3;
    if at == b.len() {
        return true;
    }
    if !((b[at] == b'T' || b[at] == b' ') && digits(at + 1, 2) && b.get(at + 3) == Some(&b':') && digits(at + 4, 2)) {
        return false;
    }
    at += 6;
    if at < b.len() && b[at] == b':' {
        if !digits(at + 1, 2) {
            return false;
        }
        at += 3;
        if at < b.len() && b[at] == b'.' {
            let fraction = b[at + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
            if fraction == 0 {
                return false;
            }
            at += 1 + fraction;
        }
    }
    if at == b.len() {
        return true;
    }
    match b[at] {
        b'Z' => at + 1 == b.len(),
        b'+' | b'-' => {
            let rest = &b[at + 1..];
            (rest.len() == 5
                && rest[..2].iter().all(u8::is_ascii_digit)
                && rest[2] == b':'
                && rest[3..].iter().all(u8::is_ascii_digit))
                || (rest.len() == 4 && rest.iter().all(u8::is_ascii_digit))
        }
        _ => false,
    }
}

/// An Excel date serial for a date or a date and time with no zone and no fraction of a second,
/// and whether it has a time. Excel counts days from 1900 and thinks 1900 had a 29th of
/// February, so nothing before the first of March 1900 is a date here; a date Excel cannot hold
/// as itself stays text, as does a time with a zone.
fn excel_date(text: &str) -> Option<(f64, bool)> {
    if !looks_like_iso_date(text) {
        return None;
    }
    let number = |range: std::ops::Range<usize>| text.get(range)?.parse::<i64>().ok();
    let (year, month, day) = (number(0..4)?, number(5..7)?, number(8..10)?);
    if !(1..=12).contains(&month) || !(1..=days_in_month(year, month)).contains(&day) {
        return None;
    }
    let days = days_from_civil(year, month, day) + 25569;
    if days < 61 {
        return None;
    }
    if text.len() == 10 {
        return Some((days as f64, false));
    }
    // A time with a zone or a fraction of a second is not a plain Excel time.
    if text.len() != 16 && text.len() != 19 {
        return None;
    }
    let (hour, minute) = (number(11..13)?, number(14..16)?);
    let second = if text.len() == 19 { number(17..19)? } else { 0 };
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let seconds = hour * 3600 + minute * 60 + second;
    Some((days as f64 + seconds as f64 / 86400.0, true))
}

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days from 1970-01-01 to a date of the proleptic Gregorian calendar.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let shifted = (month + 9) % 12;
    let day_of_year = (153 * shifted + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146097 + day_of_era - 719468
}

/// The cell styles a worksheet uses: the header's bold, a date, a date and time and one for
/// each number format its numbers have, in the order they were asked for.
#[derive(Default)]
struct Styles {
    /// Each number format as its decimals and whether it is a percentage.
    numbers: Vec<(usize, bool)>,
}

/// Where the styles of numbers begin among the cell formats: after the default, the header,
/// the date and the date with a time.
const FIRST_NUMBER_STYLE: usize = 4;

impl Styles {
    /// The style of a number with this many decimals, as a percentage or not.
    fn number(&mut self, decimals: usize, percent: bool) -> usize {
        let at = self
            .numbers
            .iter()
            .position(|n| *n == (decimals, percent))
            .unwrap_or_else(|| {
                self.numbers.push((decimals, percent));
                self.numbers.len() - 1
            });
        FIRST_NUMBER_STYLE + at
    }

    fn xml(&self) -> String {
        let mut formats = String::from(
            "<numFmt numFmtId=\"164\" formatCode=\"yyyy-mm-dd\"/><numFmt numFmtId=\"165\" formatCode=\"yyyy-mm-dd hh:mm:ss\"/>",
        );
        let mut cells = String::from(concat!(
            "<xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/>",
            "<xf numFmtId=\"0\" fontId=\"1\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\"/>",
            "<xf numFmtId=\"164\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/>",
            "<xf numFmtId=\"165\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/>"
        ));
        let mut custom = 166;
        for &(decimals, percent) in &self.numbers {
            // Whole numbers and whole percentages use Excel's own `0` and `0%`; the others a
            // format of their own.
            let id = match (decimals, percent) {
                (0, false) => 1,
                (0, true) => 9,
                _ => {
                    let sign = if percent { "%" } else { "" };
                    formats.push_str(&format!(
                        "<numFmt numFmtId=\"{custom}\" formatCode=\"0.{}{sign}\"/>",
                        "0".repeat(decimals)
                    ));
                    custom += 1;
                    custom - 1
                }
            };
            cells.push_str(&format!(
                "<xf numFmtId=\"{id}\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/>"
            ));
        }
        let format_count = formats.matches("<numFmt ").count();
        let cell_count = cells.matches("<xf ").count();
        format!(
            concat!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>",
                "<styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">",
                "<numFmts count=\"{}\">{}</numFmts>",
                "<fonts count=\"2\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font>",
                "<font><b/><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts>",
                "<fills count=\"2\"><fill><patternFill patternType=\"none\"/></fill>",
                "<fill><patternFill patternType=\"gray125\"/></fill></fills>",
                "<borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders>",
                "<cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs>",
                "<cellXfs count=\"{}\">{}</cellXfs>",
                "<cellStyles count=\"1\"><cellStyle name=\"Normal\" xfId=\"0\" builtinId=\"0\"/></cellStyles>",
                "</styleSheet>"
            ),
            format_count, formats, cell_count, cells
        )
    }
}

const CONTENT_TYPES: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>",
    "<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">",
    "<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>",
    "<Default Extension=\"xml\" ContentType=\"application/xml\"/>",
    "<Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>",
    "<Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>",
    "<Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/>",
    "</Types>"
);

const ROOT_RELS: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>",
    "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
    "<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/>",
    "</Relationships>"
);

const WORKBOOK_RELS: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>",
    "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
    "<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet1.xml\"/>",
    "<Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>",
    "</Relationships>"
);

/// A text cell: an inline string, with its spaces and line breaks kept.
fn push_text(out: &mut String, at: &str, text: &str, style: Option<usize>) {
    let style = style.map(|s| format!(" s=\"{s}\"")).unwrap_or_default();
    let text: String = text.chars().take(32767).collect();
    out.push_str(&format!(
        "<c r=\"{at}\" t=\"inlineStr\"{style}><is><t xml:space=\"preserve\">{}</t></is></c>",
        xml_text(&text)
    ));
}

/// Text for an XML element or attribute: its markup characters escaped and the characters XML 1.0
/// cannot hold (most control characters) dropped.
fn xml_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' | '\n' | '\r' => out.push(c),
            c if (c as u32) < 0x20 || c == '\u{fffe}' || c == '\u{ffff}' => {}
            c => out.push(c),
        }
    }
    out
}

/// A cell's address: its column's letters and its row, `A1`, `AB12`.
fn cell_ref(column: usize, row: usize) -> String {
    let mut letters = Vec::new();
    let mut n = column + 1;
    while n > 0 {
        n -= 1;
        letters.push(b'A' + (n % 26) as u8);
        n /= 26;
    }
    letters.reverse();
    format!("{}{row}", String::from_utf8(letters).unwrap_or_default())
}

const CRC_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
};

/// The CRC-32 of the bytes that a ZIP file records for each of its entries.
fn crc32(data: &[u8]) -> u32 {
    let mut c = !0u32;
    for &byte in data {
        c = CRC_TABLE[((c ^ u32::from(byte)) & 0xff) as usize] ^ (c >> 8);
    }
    !c
}

/// A ZIP file of stored (uncompressed) entries, which every spreadsheet program reads. Names are
/// ASCII, and the time stamp is fixed, so the same sheet always makes the same bytes.
#[derive(Default)]
struct Zip {
    out: Vec<u8>,
    entries: Vec<(String, u32, u32, u32)>,
}

/// 1 January 1980, 00:00, in the DOS date and time a ZIP entry records.
const DOS_DATE: u16 = 0x0021;

impl Zip {
    fn add(&mut self, name: &str, data: &[u8]) {
        let crc = crc32(data);
        let offset = self.out.len() as u32;
        let size = data.len() as u32;
        self.out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        self.out.extend_from_slice(&20u16.to_le_bytes());
        self.out.extend_from_slice(&0u16.to_le_bytes());
        self.out.extend_from_slice(&0u16.to_le_bytes());
        self.out.extend_from_slice(&0u16.to_le_bytes());
        self.out.extend_from_slice(&DOS_DATE.to_le_bytes());
        self.out.extend_from_slice(&crc.to_le_bytes());
        self.out.extend_from_slice(&size.to_le_bytes());
        self.out.extend_from_slice(&size.to_le_bytes());
        self.out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        self.out.extend_from_slice(&0u16.to_le_bytes());
        self.out.extend_from_slice(name.as_bytes());
        self.out.extend_from_slice(data);
        self.entries.push((name.to_owned(), crc, size, offset));
    }

    fn finish(mut self) -> Vec<u8> {
        let directory = self.out.len() as u32;
        for (name, crc, size, offset) in &self.entries {
            self.out.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
            self.out.extend_from_slice(&20u16.to_le_bytes());
            self.out.extend_from_slice(&20u16.to_le_bytes());
            self.out.extend_from_slice(&0u16.to_le_bytes());
            self.out.extend_from_slice(&0u16.to_le_bytes());
            self.out.extend_from_slice(&0u16.to_le_bytes());
            self.out.extend_from_slice(&DOS_DATE.to_le_bytes());
            self.out.extend_from_slice(&crc.to_le_bytes());
            self.out.extend_from_slice(&size.to_le_bytes());
            self.out.extend_from_slice(&size.to_le_bytes());
            self.out.extend_from_slice(&(name.len() as u16).to_le_bytes());
            self.out.extend_from_slice(&0u16.to_le_bytes());
            self.out.extend_from_slice(&0u16.to_le_bytes());
            self.out.extend_from_slice(&0u16.to_le_bytes());
            self.out.extend_from_slice(&0u16.to_le_bytes());
            self.out.extend_from_slice(&0u32.to_le_bytes());
            self.out.extend_from_slice(&offset.to_le_bytes());
            self.out.extend_from_slice(name.as_bytes());
        }
        let size = self.out.len() as u32 - directory;
        let count = self.entries.len() as u16;
        self.out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        self.out.extend_from_slice(&0u16.to_le_bytes());
        self.out.extend_from_slice(&0u16.to_le_bytes());
        self.out.extend_from_slice(&count.to_le_bytes());
        self.out.extend_from_slice(&count.to_le_bytes());
        self.out.extend_from_slice(&size.to_le_bytes());
        self.out.extend_from_slice(&directory.to_le_bytes());
        self.out.extend_from_slice(&0u16.to_le_bytes());
        self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn num(value: f64) -> Cell {
        Cell::shown(value, &value.to_string(), false)
    }

    fn sheet() -> Sheet {
        Sheet {
            name: "Fuel, 2024".into(),
            header: vec!["Region".into(), "Revenue".into(), "Day".into(), "Note".into()],
            rows: vec![
                vec![
                    Cell::Text("North".into()),
                    num(1200.5),
                    Cell::Text("2024-03-05".into()),
                    Cell::Text("says \"hi\", twice".into()),
                ],
                vec![
                    Cell::Text("South & east".into()),
                    num(980.0),
                    Cell::Text("2024-03-06".into()),
                    Cell::Empty,
                ],
                vec![
                    Cell::Text("West".into()),
                    Cell::Empty,
                    Cell::Text("2024-03-07T14:30:00".into()),
                    Cell::Text(" padded ".into()),
                ],
            ],
        }
    }

    /// The entries of a stored ZIP, by name, with their recorded and recomputed CRC.
    fn entries(zip: &[u8]) -> Vec<(String, Vec<u8>)> {
        let u16_at = |at: usize| u16::from_le_bytes([zip[at], zip[at + 1]]) as usize;
        let u32_at = |at: usize| u32::from_le_bytes([zip[at], zip[at + 1], zip[at + 2], zip[at + 3]]);
        let end = zip.len() - 22;
        assert_eq!(u32_at(end), 0x0605_4b50, "end of central directory");
        let count = u16_at(end + 10);
        let mut at = u32_at(end + 16) as usize;
        let mut out = Vec::new();
        for _ in 0..count {
            assert_eq!(u32_at(at), 0x0201_4b50, "central directory entry");
            let (crc, size) = (u32_at(at + 16), u32_at(at + 24) as usize);
            let (name_len, extra, comment) = (u16_at(at + 28), u16_at(at + 30), u16_at(at + 32));
            let local = u32_at(at + 42) as usize;
            let name = String::from_utf8(zip[at + 46..at + 46 + name_len].to_vec()).unwrap();
            assert_eq!(u32_at(local), 0x0403_4b50, "local header of {name}");
            assert_eq!(u16_at(local + 8), 0, "{name} is stored");
            let body = local + 30 + u16_at(local + 26) + u16_at(local + 28);
            let data = zip[body..body + size].to_vec();
            assert_eq!(crc32(&data), crc, "crc of {name}");
            out.push((name, data));
            at += 46 + name_len + extra + comment;
        }
        out
    }

    fn part(zip: &[u8], name: &str) -> String {
        let (_, data) = entries(zip)
            .into_iter()
            .find(|(n, _)| n == name)
            .unwrap_or_else(|| panic!("no {name}"));
        String::from_utf8(data).unwrap()
    }

    #[test]
    fn the_checksum_is_the_one_zip_records() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn the_csv_quotes_as_the_chart_csv_does() {
        assert_eq!(csv_field("plain"), "plain");
        assert_eq!(csv_field("a,b"), "\"a,b\"");
        assert_eq!(csv_field("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(csv_field("two\nlines"), "\"two\nlines\"");
        assert_eq!(csv_field(" padded"), "\" padded\"");
        assert_eq!(csv_field(""), "");
        assert_eq!(
            sheet().csv(),
            "Region,Revenue,Day,Note\r\nNorth,1200.5,2024-03-05,\"says \"\"hi\"\", twice\"\r\nSouth & east,980,2024-03-06,\r\nWest,,2024-03-07T14:30:00,\" padded \"\r\n"
        );
    }

    #[test]
    fn a_csv_number_is_written_as_the_chart_csv_writes_it() {
        let numbers = [0.0, -3.0, 0.1, 1200.5, 1e21, 0.000_000_1, 123_456_789.123];
        let sheet = Sheet {
            header: vec!["n".into()],
            rows: numbers.iter().map(|n| vec![num(*n)]).collect(),
            ..Default::default()
        };
        let lines: Vec<String> = sheet.csv().lines().skip(1).map(str::to_owned).collect();
        let expected: Vec<String> = numbers.iter().map(|n| numbers::csv_number(*n)).collect();
        assert_eq!(lines, expected);
        assert!(lines.iter().all(|l| !l.contains('e')), "plain digits: {lines:?}");
    }

    #[test]
    fn the_workbook_is_a_zip_of_the_parts_excel_needs() {
        let xlsx = sheet().xlsx();
        let names: Vec<String> = entries(&xlsx).into_iter().map(|(n, _)| n).collect();
        assert_eq!(
            names,
            [
                "[Content_Types].xml",
                "_rels/.rels",
                "xl/workbook.xml",
                "xl/_rels/workbook.xml.rels",
                "xl/styles.xml",
                "xl/worksheets/sheet1.xml"
            ]
        );
        assert_eq!(xlsx, sheet().xlsx(), "the same sheet makes the same bytes");
        assert!(
            part(&xlsx, "xl/workbook.xml").contains("<sheet name=\"Fuel, 2024\""),
            "{}",
            part(&xlsx, "xl/workbook.xml")
        );
    }

    #[test]
    fn a_number_is_a_number_a_date_column_holds_dates_and_the_rest_is_text() {
        let sheet = sheet();
        let xlsx = sheet.xlsx();
        let xml = part(&xlsx, "xl/worksheets/sheet1.xml");
        // Numbers: no type attribute, so a number, in the style of the column's one decimal.
        assert!(xml.contains("<c r=\"B2\" s=\"4\"><v>1200.5</v></c>"), "{xml}");
        assert!(xml.contains("<c r=\"B3\" s=\"4\"><v>980</v></c>"), "{xml}");
        assert!(!xml.contains("r=\"B4\""), "a missing value has no cell: {xml}");
        // Dates: 5 March 2024 is serial 45356; the time is a fraction of a day.
        assert!(xml.contains("<c r=\"C2\" s=\"2\"><v>45356</v></c>"), "{xml}");
        assert!(xml.contains("<c r=\"C3\" s=\"2\"><v>45357</v></c>"), "{xml}");
        let (serial, time) = excel_date("2024-03-07T14:30:00").unwrap();
        assert!(time);
        assert!((serial - (45358.0 + 14.5 / 24.0)).abs() < 1e-9, "{serial}");
        assert!(xml.contains("<c r=\"C4\" s=\"3\"><v>"), "{xml}");
        // Text: inline strings, escaped, with their spaces.
        assert!(
            xml.contains("<c r=\"A3\" t=\"inlineStr\"><is><t xml:space=\"preserve\">South &amp; east</t></is></c>"),
            "{xml}"
        );
        assert!(xml.contains("says &quot;hi&quot;, twice"), "{xml}");
        assert!(xml.contains("> padded <"), "{xml}");
        // The header is bold text.
        assert!(
            xml.contains("<c r=\"A1\" t=\"inlineStr\" s=\"1\"><is><t xml:space=\"preserve\">Region</t></is></c>"),
            "{xml}"
        );
        // The first row stays in view.
        assert!(xml.contains("state=\"frozen\""));
    }

    #[test]
    fn a_number_keeps_the_decimals_its_column_shows() {
        let sheet = Sheet {
            header: vec!["whole".into(), "money".into()],
            rows: vec![
                vec![num(3.0), Cell::shown(1.5, "1.50", false)],
                vec![num(40.0), Cell::shown(2.25, "2.25", false)],
            ],
            ..Default::default()
        };
        let xlsx = sheet.xlsx();
        let xml = part(&xlsx, "xl/worksheets/sheet1.xml");
        let styles = part(&xlsx, "xl/styles.xml");
        assert!(xml.contains("<c r=\"A2\" s=\"4\"><v>3</v></c>"), "{xml}");
        assert!(xml.contains("<c r=\"B2\" s=\"5\"><v>1.5</v></c>"), "{xml}");
        assert!(
            styles.contains("<numFmt numFmtId=\"166\" formatCode=\"0.00\"/>"),
            "{styles}"
        );
        assert!(styles.contains("<cellXfs count=\"6\">"), "{styles}");
        assert!(styles.contains("<numFmts count=\"3\">"), "{styles}");
    }

    #[test]
    fn the_decimals_a_cell_shows_are_read_from_its_text() {
        for (text, comma, want) in [
            ("1.50", false, 2),
            ("1,234.5", false, 1),
            ("1,234", false, 0),
            ("1 234,50", true, 2),
            ("1.234,5", true, 1),
            ("45.0 %", false, 1),
            ("\u{2212}3.25 kg", false, 2),
            ("$12.30", false, 2),
            ("1.2k", false, 0),
            ("3,5M", true, 0),
            ("1.2.3", false, 0),
            ("n/a", false, 0),
            ("", false, 0),
        ] {
            assert_eq!(shown_decimals(text, comma), want, "{text:?}");
        }
        // More digits than a double holds stay whole, as the text of their digits.
        assert_eq!(
            Cell::shown(9_007_199_254_740_992.0, "9,007,199,254,740,993", false),
            Cell::Text("9007199254740993".into())
        );
        assert_eq!(
            Cell::shown(-0.000_123, "\u{2212}0.000123", false),
            Cell::Number {
                value: -0.000_123,
                decimals: 6,
                percent: false
            }
        );
        assert_eq!(
            scan("\u{2212}1 234,5 kg", true).map(|s| s.plain),
            Some("-1234.5".to_owned())
        );
        // A percentage keeps its source value and shows its decimals as a percentage.
        assert_eq!(
            Cell::shown(0.452, "45.2%", false),
            Cell::Number {
                value: 0.452,
                decimals: 1,
                percent: true
            }
        );
        assert_eq!(
            Cell::shown(0.5, "50 %", false),
            Cell::Number {
                value: 0.5,
                decimals: 0,
                percent: true
            }
        );
        // A compact figure is whole in its own units.
        assert_eq!(
            Cell::shown(1200.0, "1.2k", false),
            Cell::Number {
                value: 1200.0,
                decimals: 0,
                percent: false
            }
        );
    }

    #[test]
    fn a_percentage_is_a_number_with_a_percent_format() {
        let sheet = Sheet {
            header: vec!["share".into(), "whole".into()],
            rows: vec![
                vec![Cell::shown(0.452, "45.2%", false), Cell::shown(0.5, "50 %", false)],
                vec![Cell::shown(0.5, "50.0%", false), Cell::shown(0.25, "25 %", false)],
            ],
            ..Default::default()
        };
        let xlsx = sheet.xlsx();
        let xml = part(&xlsx, "xl/worksheets/sheet1.xml");
        let styles = part(&xlsx, "xl/styles.xml");
        assert!(xml.contains("<c r=\"A2\" s=\"4\"><v>0.452</v></c>"), "{xml}");
        assert!(xml.contains("<c r=\"B2\" s=\"5\"><v>0.5</v></c>"), "{xml}");
        assert!(
            styles.contains("<numFmt numFmtId=\"166\" formatCode=\"0.0%\"/>"),
            "{styles}"
        );
        // Whole percentages are Excel's own `0%`.
        assert!(styles.contains("<xf numFmtId=\"9\" "), "{styles}");
        assert_eq!(sheet.csv(), "share,whole\r\n0.452,0.5\r\n0.5,0.25\r\n");
    }

    #[test]
    fn a_column_of_numbers_and_text_is_not_a_date_column() {
        let sheet = Sheet {
            header: vec!["when".into()],
            rows: vec![vec![Cell::Text("2024-03-05".into())], vec![Cell::Text("n/a".into())]],
            ..Default::default()
        };
        let xml = part(&sheet.xlsx(), "xl/worksheets/sheet1.xml");
        assert!(
            xml.contains("<c r=\"A2\" t=\"inlineStr\"><is><t xml:space=\"preserve\">2024-03-05</t></is></c>"),
            "{xml}"
        );
    }

    #[test]
    fn a_date_excel_cannot_hold_as_itself_stays_text() {
        for text in [
            "2024-03",
            "2024-03-07T14:30:00Z",
            "2024-03-07T14:30:00.5",
            "2024-03-07T14:30+01:00",
            "1900-02-28",
            "1899-12-31",
            "2023-02-29",
            "2024-13-01",
            "2024-03-07T24:00",
        ] {
            assert_eq!(excel_date(text), None, "{text}");
        }
        assert_eq!(excel_date("1900-03-01"), Some((61.0, false)));
        assert_eq!(excel_date("1970-01-01"), Some((25569.0, false)));
        assert_eq!(excel_date("2024-02-29"), Some((45351.0, false)));
        assert_eq!(excel_date("9999-12-31"), Some((2958465.0, false)));
        assert_eq!(excel_date("2024-03-05 08:00").map(|(_, time)| time), Some(true));
    }

    #[test]
    fn iso_dates_are_the_ones_the_table_marks_as_dates() {
        for text in [
            "2024-03",
            "2024-03-05",
            "2024-03-05T14:30",
            "2024-03-05 14:30:59",
            "2024-03-05T14:30:59.123Z",
            "2024-03-05T14:30:59+0100",
            "2024-03-05T14:30+01:00",
        ] {
            assert!(looks_like_iso_date(text), "{text}");
        }
        for text in [
            "",
            "2024",
            "24-03-05",
            "2024-3-5",
            "2024-03-05T",
            "2024-03-05T14",
            "2024-03-05T14:30:",
            "2024-03-05T14:30:59.",
            "5 March 2024",
            "2024-03-05x",
            "2024-03-05T14:30Z5",
        ] {
            assert!(!looks_like_iso_date(text), "{text}");
        }
    }

    #[test]
    fn markup_and_control_characters_never_break_the_xml() {
        let sheet = Sheet {
            name: "A<B>".into(),
            header: vec!["x".into()],
            rows: vec![vec![Cell::Text("a<b>&\u{1}c\u{b}d\te".into())]],
        };
        let xlsx = sheet.xlsx();
        let xml = part(&xlsx, "xl/worksheets/sheet1.xml");
        assert!(xml.contains(">a&lt;b&gt;&amp;cd\te<"), "{xml}");
        assert!(!xml.contains('\u{1}') && !xml.contains('\u{b}'));
        assert!(part(&xlsx, "xl/workbook.xml").contains("name=\"A&lt;B&gt;\""));
    }

    #[test]
    fn cells_have_the_addresses_a_spreadsheet_gives_them() {
        assert_eq!(cell_ref(0, 1), "A1");
        assert_eq!(cell_ref(25, 2), "Z2");
        assert_eq!(cell_ref(26, 3), "AA3");
        assert_eq!(cell_ref(701, 9), "ZZ9");
        assert_eq!(cell_ref(702, 9), "AAA9");
    }

    #[test]
    fn names_are_fit_for_a_file_and_a_worksheet() {
        assert_eq!(file_stem("Sales: Q1/Q2 \"final\"?"), "Sales Q1 Q2 final");
        assert_eq!(file_stem("  ..  "), "table");
        assert_eq!(file_stem(""), "table");
        assert_eq!(file_stem(&"x".repeat(200)).chars().count(), 80);
        assert_eq!(sheet_name("Sales: Q1"), "Sales Q1");
        assert_eq!(sheet_name("'quoted'"), "quoted");
        assert_eq!(sheet_name(""), "Table");
        assert_eq!(sheet_name(&"y".repeat(40)).chars().count(), 31);
    }

    #[test]
    fn an_empty_sheet_is_still_a_workbook() {
        let xlsx = Sheet::default().xlsx();
        let xml = part(&xlsx, "xl/worksheets/sheet1.xml");
        assert!(xml.contains("<sheetData></sheetData>"), "{xml}");
        assert_eq!(Sheet::default().csv(), "\r\n");
    }
}

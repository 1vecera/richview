//! Mark the docs tables whose rows read as entries, so that a phone shows each row as one entry
//! with its description at the page's full width, not as a strip that scrolls sideways.

use std::collections::BTreeMap;

/// The shortest text that reads as a sentence, not as a value.
const PROSE: usize = 40;

/// How the Markdown renderer opens a docs table.
const OPEN: &str = "<div class=\"rv-table-scroll\"><table>";
const TABLE: &str = "<table>";

struct Table<'a> {
    /// Where its `<table>` starts and where its `</table>` starts.
    start: usize,
    end: usize,
    /// The heading row as written, which names the kind of table.
    head: &'a str,
    /// The longest text of each column, in characters a reader sees.
    widest: Vec<usize>,
}

/// Marks each table that describes its rows in its last column with `data-stack`, and names the
/// cells between the first and the last with their headings in `data-label`. Such a table has
/// three or more columns, and its last column runs to a sentence and is its longest. The tables
/// of a page that share their headings are judged together, so a short one follows the others of
/// its kind. A row that holds a second sentence labels its last cell as well. A table of values
/// stays as it is.
pub(super) fn stacked(html: &str) -> String {
    let tables = tables(html);
    let mut kinds: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for table in &tables {
        let widest = kinds
            .entry(table.head)
            .or_insert_with(|| vec![0; table.widest.len()]);
        for (all, own) in widest.iter_mut().zip(&table.widest) {
            *all = (*all).max(*own);
        }
    }
    let mut out = String::with_capacity(html.len() + html.len() / 32);
    let mut done = 0;
    for table in &tables {
        let Some((last, others)) = kinds[table.head].split_last() else {
            continue;
        };
        if others.len() < 2 || *last < PROSE || others.iter().any(|other| other > last) {
            continue;
        }
        let labels: Vec<String> = cells(table.head, "<th").map(text).collect();
        let label_last = others[1..].iter().any(|other| *other >= PROSE);
        out.push_str(&html[done..table.start]);
        out.push_str("<table data-stack>");
        label_cells(
            &html[table.start + TABLE.len()..table.end],
            &labels,
            label_last,
            &mut out,
        );
        done = table.end;
    }
    out.push_str(&html[done..]);
    out
}

fn tables(html: &str) -> Vec<Table<'_>> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = html[from..].find(OPEN) {
        let start = from + at + OPEN.len() - TABLE.len();
        let Some(end) = html[start..].find("</table>").map(|n| start + n) else {
            break;
        };
        let table = &html[start..end];
        let (head, body) = table.split_once("</thead>").unwrap_or(("", table));
        let mut widest = vec![0; cells(head, "<th").count()];
        for row in body.split("<tr").skip(1) {
            for (longest, cell) in widest.iter_mut().zip(cells(row, "<td")) {
                *longest = (*longest).max(super::code_length(cell));
            }
        }
        found.push(Table {
            start,
            end,
            head,
            widest,
        });
        from = end;
    }
    found
}

/// The contents of the cells that open with `open`, `<th` or `<td`, in their order.
fn cells<'a>(row: &'a str, open: &'a str) -> impl Iterator<Item = &'a str> {
    let close = if open == "<th" { "</th>" } else { "</td>" };
    row.split(open).skip(1).filter_map(move |part| {
        // `<thead` opens with the same letters as a heading cell.
        if !part.starts_with(['>', ' ']) {
            return None;
        }
        let inner = &part[part.find('>')? + 1..];
        Some(inner.split(close).next().unwrap_or(inner))
    })
}

/// A heading's words without its tags, as the value of an attribute.
fn text(inner: &str) -> String {
    let mut out = String::with_capacity(inner.len());
    let mut in_tag = false;
    for c in inner.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if in_tag => {}
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

/// Copies a table's rows to `out`, naming each cell after the first with its heading. The last
/// cell is named only when `label_last` says the row holds another sentence beside it.
fn label_cells(rows: &str, labels: &[String], label_last: bool, out: &mut String) {
    let mut rest = rows;
    let mut column = 0;
    while let Some(at) = rest.find("<t") {
        let tag = &rest[at..];
        if tag.starts_with("<tr>") || tag.starts_with("<tr ") {
            column = 0;
        }
        if !(tag.starts_with("<td>") || tag.starts_with("<td ")) {
            out.push_str(&rest[..at + 2]);
            rest = &rest[at + 2..];
            continue;
        }
        out.push_str(&rest[..at + 3]);
        let last = column + 1 == labels.len();
        if column > 0 && column < labels.len() && (!last || label_last) {
            out.push_str(" data-label=\"");
            out.push_str(&labels[column]);
            out.push('"');
        }
        column += 1;
        rest = &rest[at + 3..];
    }
    out.push_str(rest);
}

#[cfg(test)]
mod tests {
    use super::stacked;

    const SENTENCE: &str = "Draws the chart at the full width of the report.";

    fn table(head: &[&str], rows: &[&[&str]]) -> String {
        let head: String = head
            .iter()
            .map(|cell| format!("<th scope=\"col\">{cell}</th>"))
            .collect();
        let rows: String = rows
            .iter()
            .map(|row| {
                let cells: String = row.iter().map(|cell| format!("<td>{cell}</td>")).collect();
                format!("<tr>{cells}</tr>")
            })
            .collect();
        format!(
            "<div class=\"rv-table-scroll\"><table><thead><tr>{head}</tr></thead><tbody>{rows}</tbody></table></div>"
        )
    }

    #[test]
    fn a_table_that_describes_its_rows_is_stacked_with_its_middle_cells_named() {
        let fields = table(
            &["Field", "Type", "Required", "Default", "Meaning"],
            &[&[
                "<code data-short>wide</code>",
                "<code>true</code> or <code>false</code>",
                "",
                "<code>false</code>",
                SENTENCE,
            ]],
        );
        let html = stacked(&format!("<p>Before</p>{fields}<p>After</p>"));
        assert!(
            html.starts_with(
                "<p>Before</p><div class=\"rv-table-scroll\"><table data-stack><thead>"
            )
        );
        assert!(html.ends_with("</table></div><p>After</p>"));
        // The name leads the entry and the description closes it, so neither needs its heading.
        assert!(html.contains(&format!(
            "<tr><td><code data-short>wide</code></td><td data-label=\"Type\"><code>true</code> or <code>false</code></td><td data-label=\"Required\"></td><td data-label=\"Default\"><code>false</code></td><td>{SENTENCE}</td></tr>"
        )));
        // The headings stay as they were.
        assert!(html.contains("<th scope=\"col\">Meaning</th>"));
    }

    #[test]
    fn the_tables_of_one_kind_on_a_page_are_judged_together() {
        let long = table(
            &["Argument", "Required", "Description"],
            &[&["<code>--style</code>", "no", SENTENCE]],
        );
        let short = table(
            &["Argument", "Required", "Description"],
            &[&["<code>--help</code>", "no", "Print help"]],
        );
        let html = stacked(&format!("{short}{long}"));
        assert_eq!(html.matches("<table data-stack>").count(), 2);
        assert_eq!(
            html.matches("<td data-label=\"Required\">no</td>").count(),
            2
        );
        // Alone on a page, the short one has no sentence to make room for.
        assert_eq!(stacked(&short), short);
    }

    #[test]
    fn a_table_of_values_stays_a_table() {
        let values = table(
            &["Statistic", "Set I", "Set II", "Set III"],
            &[
                &["Mean of x", "9", "9", "9"],
                &["Correlation", "0.82", "0.82", "0.82"],
            ],
        );
        assert_eq!(stacked(&values), values);
        // Two columns fit a phone side by side.
        let pairs = table(&["Symptom", "Next action"], &[&["Blank chart", SENTENCE]]);
        assert_eq!(stacked(&pairs), pairs);
        // The sentence has to be the last column: a middle one would be squeezed either way.
        let middle = table(
            &["Layout", "Slots in reading order", "Cuts"],
            &[&["<code>split</code>", SENTENCE, "<code>cols</code>"]],
        );
        assert_eq!(stacked(&middle), middle);
        // A report's own table on a docs page is not a docs table.
        let report = format!(
            "<div class=\"rv-table\"><table><thead><tr><th>A</th><th>B</th><th>C</th></tr></thead><tbody><tr><td>a</td><td>b</td><td>{SENTENCE}</td></tr></tbody></table></div>"
        );
        assert_eq!(stacked(&report), report);
    }

    #[test]
    fn a_row_with_two_sentences_names_both() {
        let codes = table(
            &["Code", "Level", "Meaning", "Fix"],
            &[&[
                "<code>report.source.size</code>",
                "error",
                "The source exceeds the 16 MiB limit of a report.",
                "Split the report in two, or move its data to a file beside it.",
            ]],
        );
        let html = stacked(&codes);
        assert!(html.contains("<td data-label=\"Meaning\">The source exceeds"));
        assert!(html.contains("<td data-label=\"Fix\">Split the report"));
    }

    #[test]
    fn a_heading_with_markup_names_its_cells_in_plain_words() {
        let cuts = table(
            &["Layout", "<code>cols</code> cuts", "Draws"],
            &[&["<code>split</code>", "<code>1/2</code>", SENTENCE]],
        );
        assert!(stacked(&cuts).contains("<td data-label=\"cols cuts\"><code>1/2</code></td>"));
    }
}

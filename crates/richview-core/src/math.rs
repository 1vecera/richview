//! TeX math to MathML for `$…$` and `$$…$$` (FEA-RP-11). Core stays pure (ARC-02): this reads
//! text and returns text.
//!
//! The output is MathML Core, which Chromium, Firefox and WebKit draw alike, and it follows
//! TeX's own rules where an engine would not:
//!
//! - `\text{…}` keeps its spaces and takes ordinary punctuation; a word set by `\mathit`,
//!   `\mathrm`, `\operatorname` and the other font commands is one `<mi>` (`average_precision`).
//! - A plain `(`, `[` or `|` keeps the size of its text; only `\left`/`\right` and `\big…` grow.
//! - `\underbrace` and `\overbrace` span their argument, with the label under or over the brace;
//!   the page draws the brace itself, since no engine's stretched glyph can be trusted to span.
//! - A minus or plus that opens a group or follows an operator is a sign, not a binary operator.
//! - A function name takes the thin space TeX gives it before an ordinary atom.
//! - A matrix sets between delimiters that grow to it, a thin space from a matrix beside it; each
//!   row opens with a strut, so rows stand a line apart in every engine; an `array` aligns its
//!   columns and draws its `|` and `\hline` rules. A matrix whose entry carries a note keeps its
//!   rows evenly apart, with room between them for the notes, and the noted entry claims no more
//!   than its row's height.
//! - A colour is a name the style draws (`\textcolor{up}{…}`), never a value of the author's, and
//!   no element carries an inline style: what the page must draw is a class (`report.css`).
//! - What cannot be set is an error that names the TeX, never a silently wrong picture.
//!
//! A display formula is one `<math>` that never breaks inside the expression; the page scales a
//! wide one to fit its column (`fit_class`). A formula inside a line of text too long for it is
//! cut into several `<math>` elements after its top-level relations and binary operators and its
//! wide spaces, where TeX itself breaks a line, so the paragraph wraps it between them.

type Res<T> = Result<T, String>;

/// How wide a formula inside a paragraph may be, in em, before it is cut where it may break.
const INLINE_LIMIT: f32 = 14.0;
/// A piece of a cut formula is closed at the first break once it is this wide, in em.
const INLINE_PIECE: f32 = 5.0;
/// The deepest nesting, counted in rows and commands inside each other, so that hostile input
/// cannot overflow the stack. A fraction in a fraction is two (the command and the row of its
/// argument), so 24 of them nest; a written formula reaches 6 or 8. In a debug build a level
/// costs 13 to 20 KB of stack, so 48 stay under 1 MB where a test thread has 2 MB and a Wasm
/// build has 1 MB with far smaller frames.
const MAX_DEPTH: usize = 48;
/// The longest TeX the converter reads, in bytes.
const MAX_BYTES: usize = 64 * 1024;

/// Convert `tex` to MathML. `display` is a `$$…$$` formula. An error says what cannot be set.
pub(crate) fn to_mathml(tex: &str, display: bool) -> Res<String> {
    if tex.len() > MAX_BYTES {
        return Err("the formula is longer than 64 KiB".to_owned());
    }
    let mut parser = Parser {
        src: tex,
        pos: 0,
        depth: 0,
    };
    let (atoms, stop) = parser.row(Font::Auto)?;
    let body = match stop {
        Stop::End => atoms,
        Stop::Row => {
            // Rows with no environment are one column, as `gathered`.
            let mut rows = vec![vec![atoms]];
            loop {
                let (cell, stop) = parser.row(Font::Auto)?;
                match stop {
                    Stop::End => {
                        if !cell.is_empty() {
                            rows.push(vec![cell]);
                        }
                        break;
                    }
                    Stop::Row => rows.push(vec![cell]),
                    other => return Err(other.misplaced()),
                }
            }
            let rows = Rows {
                cells: rows,
                rules: vec![],
            };
            vec![Atom::plain(Class::Ord, table(&rows, &Layout::Lines))]
        }
        other => return Err(other.misplaced()),
    };
    let pieces = pieces(&body);
    let width: f32 = pieces.iter().map(|p| p.w).sum();
    let whole = || pieces.iter().map(|p| p.s.as_str()).collect::<String>();
    if display {
        // A display formula is one `<math>` that never breaks inside the expression, in any
        // engine: the page scales a wide one down to its column and lets it scroll below a floor
        // (see `fit_class`), and on paper only scales it.
        return Ok(format!(
            "<math xmlns=\"http://www.w3.org/1998/Math/MathML\" display=\"block\"{}>{}</math>",
            fit_class(width),
            whole()
        ));
    }
    // A formula in a line of text may break after a relation or an operator, as TeX allows, and
    // after a comma between values.
    let breaks = pieces.iter().any(|p| p.brk);
    if width <= INLINE_LIMIT || !breaks {
        return Ok(segment(&whole()));
    }
    // Cut after a break once the piece is wide enough; the rest is the last piece.
    let mut out = String::new();
    let mut current = String::new();
    let mut current_width = 0.0f32;
    let last = pieces.len() - 1;
    for (i, p) in pieces.iter().enumerate() {
        let mut s = p.s.clone();
        let cut = p.brk && current_width + p.w >= INLINE_PIECE && i < last;
        if cut && p.class != Class::Ord && s.starts_with("<mo>") {
            // The operator ends its piece, so it is an infix one, not a postfix one.
            s = format!("<mo form=\"infix\">{}", &s["<mo>".len()..]);
        }
        current.push_str(&s);
        current_width += p.w;
        if cut || i == last {
            out.push_str(&segment(&current));
            current.clear();
            current_width = 0.0;
        }
    }
    Ok(out)
}

/// The class that names how wide a display formula is, in em rounded up to one of `STEPS`, or
/// none when it fits the narrowest column (a phone's, about 16 em at the formula's size). The
/// page sets the formula's type so that its width fills most of its column (`report.css`): a
/// formula wider than the column would otherwise overflow, and on paper nothing scrolls.
fn fit_class(width: f32) -> String {
    const FITS: f32 = 15.0;
    const STEPS: [u32; 20] = [
        16, 18, 20, 22, 24, 27, 30, 34, 38, 43, 48, 54, 60, 68, 76, 86, 96, 112, 128, 160,
    ];
    if width <= FITS {
        return String::new();
    }
    let step = STEPS
        .iter()
        .copied()
        .find(|s| width <= *s as f32)
        .unwrap_or(STEPS[STEPS.len() - 1]);
    format!(" class=\"rv-math-w{step}\"")
}

/// One piece of a formula in a line of text: its own `<math>`, which may end a line.
fn segment(inner: &str) -> String {
    format!("<math xmlns=\"http://www.w3.org/1998/Math/MathML\" display=\"inline\">{inner}</math>")
}

// ---------------------------------------------------------------------------------------------
// Atoms
// ---------------------------------------------------------------------------------------------

/// MathML and about how wide it sets, in em: enough to know when a formula is too long for a
/// line, not to lay it out.
#[derive(Clone, Default)]
struct Ml {
    s: String,
    w: f32,
}

impl Ml {
    fn new(s: String, w: f32) -> Self {
        Ml { s, w }
    }
}

/// TeX's atom classes that matter here: how an atom sits among its neighbours.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Class {
    Ord,
    Op,
    Bin,
    Rel,
    Open,
    Close,
    Punct,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Plain,
    /// An explicit space; a wide one is a place to break a line.
    Space {
        wide: bool,
    },
    /// `\sin`, `\operatorname{name}`: a thin space follows before an ordinary atom.
    Function,
    /// An operator whose scripts stand under and over it in display style (`\lim`, `\sum`).
    Limits,
    /// An operator whose scripts stand at its side (`\int`).
    Side,
    /// `\overbrace` and `\underbrace`.
    Brace {
        over: bool,
    },
    /// A table with no delimiters of its own: `matrix`, `array`, `aligned`.
    Table,
    /// A table between delimiters that grow to it (`bmatrix`, or `\left[` around an `array`):
    /// TeX sets a thin space between it and an ordinary neighbour, so a product of two matrices
    /// does not run their brackets together.
    Matrix,
}

#[derive(Clone)]
struct Atom {
    class: Class,
    kind: Kind,
    ml: Ml,
    /// The text of an identifier or digit, so a font command can set a run as one word.
    word: Option<String>,
    /// `\limits` (true) or `\nolimits` (false) after the operator.
    limits: Option<bool>,
}

impl Atom {
    fn plain(class: Class, ml: Ml) -> Atom {
        Atom {
            class,
            kind: Kind::Plain,
            ml,
            word: None,
            limits: None,
        }
    }

    fn of(class: Class, kind: Kind, ml: Ml) -> Atom {
        Atom {
            class,
            kind,
            ml,
            word: None,
            limits: None,
        }
    }

    fn spaced(em: f32) -> Atom {
        let ml = Ml::new(
            format!("<mspace width=\"{}em\"></mspace>", trim(em)),
            em.max(0.0),
        );
        Atom::of(Class::Ord, Kind::Space { wide: em >= 0.2 }, ml)
    }
}

fn trim(value: f32) -> String {
    let text = format!("{value:.4}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    text.to_owned()
}

fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(c),
        }
    }
    out
}

fn chars_of(text: &str) -> f32 {
    text.chars().count() as f32
}

/// `<mi>`: an identifier. A single letter is slanted by the engine; `upright` stops that.
fn mi(text: &str, upright: bool) -> Ml {
    let attr = if upright && text.chars().count() == 1 {
        " mathvariant=\"normal\""
    } else {
        ""
    };
    // A letter is wide; a name of several is set tighter (measured in Chromium, 0.44 to 0.47 em a character).
    let per_char = if text.chars().count() > 2 { 0.46 } else { 0.6 };
    Ml::new(
        format!("<mi{attr}>{}</mi>", esc(text)),
        chars_of(text) * per_char,
    )
}

fn mn(text: &str) -> Ml {
    Ml::new(format!("<mn>{}</mn>", esc(text)), chars_of(text) * 0.5)
}

/// A script, a fraction's part or a root's index that is one number, in a row of its own. The
/// page sets numbers in the style's text face (`report.css`), and Firefox sets a script at its
/// smaller size only when the script itself names no face.
fn own_row(ml: Ml) -> Ml {
    if ml.s.starts_with("<mn>") && ml.s.ends_with("</mn>") && ml.s.matches("<mn>").count() == 1 {
        Ml::new(format!("<mrow>{}</mrow>", ml.s), ml.w)
    } else {
        ml
    }
}

/// `<mo>` with attributes already written as ` name="value"`.
fn mo(text: &str, attrs: &str, width: f32) -> Ml {
    Ml::new(format!("<mo{attrs}>{}</mo>", esc(text)), width)
}

fn mtext(text: &str) -> Ml {
    Ml::new(
        format!("<mtext>{}</mtext>", esc(text)),
        chars_of(text) * 0.48,
    )
}

/// The one-child form of a row: the child itself, or an `<mrow>` of several.
fn row_ml(atoms: &[Atom]) -> Ml {
    let pieces = pieces(atoms);
    match pieces.len() {
        0 => Ml::new("<mrow></mrow>".to_owned(), 0.0),
        1 => Ml::new(pieces[0].s.clone(), pieces[0].w),
        _ => {
            let w = pieces.iter().map(|p| p.w).sum();
            let inner: String = pieces.iter().map(|p| p.s.as_str()).collect();
            Ml::new(format!("<mrow>{inner}</mrow>"), w)
        }
    }
}

/// A row's children, with no `<mrow>` around them.
fn children(atoms: &[Atom]) -> Ml {
    let pieces = pieces(atoms);
    let w = pieces.iter().map(|p| p.w).sum();
    Ml::new(pieces.iter().map(|p| p.s.as_str()).collect(), w)
}

/// The text of an `<mo>` that holds a single operator, so a group of only that stays an
/// ordinary atom (`{,}`).
fn lone_operator(ml: &str) -> Option<&str> {
    ml.strip_prefix("<mo>")?.strip_suffix("</mo>")
}

/// A markup piece of a finished row, as the page will break it.
struct Piece {
    s: String,
    w: f32,
    class: Class,
    /// A line may end after this piece.
    brk: bool,
}

/// Set a row's spacing the way TeX does: a binary operator that opens a group or follows an
/// operator is a sign, a function name takes thin spaces beside an ordinary atom, and the pieces
/// after which a line may break are marked.
fn pieces(atoms: &[Atom]) -> Vec<Piece> {
    pieces_after(None, atoms)
}

/// `pieces` for atoms that follow `before` in their row, as the rest of a group does after a
/// colour switch: the first of them is spaced as the neighbour of `before`, not as an opening.
fn pieces_after(before: Option<&Atom>, atoms: &[Atom]) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::with_capacity(atoms.len());
    let n = atoms.len();
    let thin = || Piece {
        s: "<mspace width=\"0.1667em\"></mspace>".to_owned(),
        w: 0.17,
        class: Class::Ord,
        brk: false,
    };
    let mut prev: Option<&Atom> = before;
    // A thin space already stands after the previous atom.
    let mut gap = false;
    for (i, atom) in atoms.iter().enumerate() {
        let mut class = atom.class;
        let mut s = atom.ml.s.clone();
        if class == Class::Bin {
            let sign = match prev {
                None => true,
                Some(p) => matches!(
                    p.class,
                    Class::Bin | Class::Rel | Class::Open | Class::Punct | Class::Op
                ),
            };
            if sign {
                s = add_attr(&s, "form=\"prefix\"");
                class = Class::Ord;
            }
        }
        let named = matches!(atom.kind, Kind::Function | Kind::Limits);
        let matrix = atom.kind == Kind::Matrix;
        if let Some(p) = prev
            && !gap
            && !matches!(p.kind, Kind::Space { .. })
            && ((named && p.class == Class::Ord)
                || (matrix && matches!(p.class, Class::Ord | Class::Op | Class::Close)))
        {
            out.push(thin());
        }
        let wide = matches!(atom.kind, Kind::Space { wide: true });
        // A list of values breaks after its commas too, so a long vector in a line of text wraps
        // as the line does instead of running out of the column.
        let brk = (matches!(class, Class::Rel | Class::Bin | Class::Punct) || wide) && i + 1 < n;
        out.push(Piece {
            s,
            w: atom.ml.w,
            class,
            brk,
        });
        gap = false;
        if let Some(next) = atoms.get(i + 1)
            && !matches!(next.kind, Kind::Space { .. })
            && ((named && matches!(next.class, Class::Ord | Class::Op))
                || (matrix
                    && next.kind != Kind::Matrix
                    && matches!(next.class, Class::Ord | Class::Op | Class::Open)))
        {
            out.push(thin());
            gap = true;
        }
        prev = Some(atom);
    }
    out
}

/// `markup` with `attr` added to its leading `<mo>`; anything else is returned as it is.
fn add_attr(markup: &str, attr: &str) -> String {
    const COLOURED: &str = "<mrow class=\"rv-math-";
    if let Some(rest) = markup.strip_prefix(COLOURED)
        && let Some(end) = rest.find("\">")
        && COLOURS.contains(&&rest[..end])
    {
        // A coloured operator is still the operator.
        let (open, inner) = markup.split_at(COLOURED.len() + end + 2);
        return format!("{open}{}", add_attr(inner, attr));
    }
    if let Some(rest) = markup.strip_prefix("<mo>") {
        format!("<mo {attr}>{rest}")
    } else if let Some(rest) = markup.strip_prefix("<mo ") {
        format!("<mo {attr} {rest}")
    } else {
        markup.to_owned()
    }
}

// ---------------------------------------------------------------------------------------------
// Fonts
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Font {
    /// No font command: the engine slants a single Latin or Greek letter.
    Auto,
    Normal,
    Italic,
    Bold,
    BoldItalic,
    Script,
    Fraktur,
    DoubleStruck,
    SansSerif,
    Monospace,
}

impl Font {
    /// The command that selects this font, for a message.
    fn command(self) -> &'static str {
        match self {
            Font::Auto | Font::Normal => "\\mathrm",
            Font::Italic => "\\mathit",
            Font::Bold => "\\mathbf",
            Font::BoldItalic => "\\boldsymbol",
            Font::Script => "\\mathcal",
            Font::Fraktur => "\\mathfrak",
            Font::DoubleStruck => "\\mathbb",
            Font::SansSerif => "\\mathsf",
            Font::Monospace => "\\mathtt",
        }
    }
}

/// `c` in the alphabet of `font`, or an error that names the command when the alphabet has no
/// such letter: a font command never draws a letter in another alphabet than the one it names.
/// Digits and symbols are not letters, so they keep their form, as in TeX.
fn form(c: char, font: Font) -> Res<char> {
    let styled = styled(c, font);
    let greek = ('\u{0391}'..='\u{03C9}').contains(&c);
    let missing = match font {
        Font::Auto | Font::Normal => false,
        Font::Italic | Font::Bold | Font::BoldItalic => {
            c.is_alphabetic() && !c.is_ascii_alphabetic() && !greek
        }
        Font::Script | Font::Fraktur | Font::DoubleStruck | Font::SansSerif | Font::Monospace => {
            c.is_alphabetic() && styled == c
        }
    };
    if missing {
        return Err(format!(
            "`{}` has no form of the letter `{c}`; write that letter outside the command",
            font.command()
        ));
    }
    Ok(styled)
}

/// `c` in the math alphabet of `font`, from Unicode's mathematical letters, which STIX Two Math
/// carries and every engine draws (MathML Core has no `mathvariant` beyond `normal`).
fn styled(c: char, font: Font) -> char {
    let upper = c.is_ascii_uppercase();
    let lower = c.is_ascii_lowercase();
    let digit = c.is_ascii_digit();
    let up = (c as u32).wrapping_sub('A' as u32);
    let lo = (c as u32).wrapping_sub('a' as u32);
    let di = (c as u32).wrapping_sub('0' as u32);
    let at = |base: u32| char::from_u32(base).unwrap_or(c);
    match font {
        Font::Auto | Font::Normal => c,
        Font::Italic => {
            if c == 'h' {
                '\u{210E}'
            } else if upper {
                at(0x1D434 + up)
            } else if lower {
                at(0x1D44E + lo)
            } else {
                c
            }
        }
        Font::Bold => {
            if upper {
                at(0x1D400 + up)
            } else if lower {
                at(0x1D41A + lo)
            } else if digit {
                at(0x1D7CE + di)
            } else if ('\u{0391}'..='\u{03A9}').contains(&c) && c != '\u{03A2}' {
                at(0x1D6A8 + (c as u32 - 0x0391))
            } else if ('\u{03B1}'..='\u{03C9}').contains(&c) {
                at(0x1D6C2 + (c as u32 - 0x03B1))
            } else {
                c
            }
        }
        Font::BoldItalic => {
            if upper {
                at(0x1D468 + up)
            } else if lower {
                at(0x1D482 + lo)
            } else if ('\u{0391}'..='\u{03A9}').contains(&c) && c != '\u{03A2}' {
                at(0x1D71C + (c as u32 - 0x0391))
            } else if ('\u{03B1}'..='\u{03C9}').contains(&c) {
                at(0x1D736 + (c as u32 - 0x03B1))
            } else {
                c
            }
        }
        Font::Script => {
            let hole = match c {
                'B' => Some('\u{212C}'),
                'E' => Some('\u{2130}'),
                'F' => Some('\u{2131}'),
                'H' => Some('\u{210B}'),
                'I' => Some('\u{2110}'),
                'L' => Some('\u{2112}'),
                'M' => Some('\u{2133}'),
                'R' => Some('\u{211B}'),
                'e' => Some('\u{212F}'),
                'g' => Some('\u{210A}'),
                'o' => Some('\u{2134}'),
                _ => None,
            };
            match hole {
                Some(h) => h,
                None if upper => at(0x1D49C + up),
                None if lower => at(0x1D4B6 + lo),
                None => c,
            }
        }
        Font::Fraktur => {
            let hole = match c {
                'C' => Some('\u{212D}'),
                'H' => Some('\u{210C}'),
                'I' => Some('\u{2111}'),
                'R' => Some('\u{211C}'),
                'Z' => Some('\u{2128}'),
                _ => None,
            };
            match hole {
                Some(h) => h,
                None if upper => at(0x1D504 + up),
                None if lower => at(0x1D51E + lo),
                None => c,
            }
        }
        Font::DoubleStruck => {
            let hole = match c {
                'C' => Some('\u{2102}'),
                'H' => Some('\u{210D}'),
                'N' => Some('\u{2115}'),
                'P' => Some('\u{2119}'),
                'Q' => Some('\u{211A}'),
                'R' => Some('\u{211D}'),
                'Z' => Some('\u{2124}'),
                _ => None,
            };
            match hole {
                Some(h) => h,
                None if upper => at(0x1D538 + up),
                None if lower => at(0x1D552 + lo),
                None if digit => at(0x1D7D8 + di),
                None => c,
            }
        }
        Font::SansSerif => {
            if upper {
                at(0x1D5A0 + up)
            } else if lower {
                at(0x1D5BA + lo)
            } else if digit {
                at(0x1D7E2 + di)
            } else {
                c
            }
        }
        Font::Monospace => {
            if upper {
                at(0x1D670 + up)
            } else if lower {
                at(0x1D68A + lo)
            } else if digit {
                at(0x1D7F6 + di)
            } else {
                c
            }
        }
    }
}

fn font_of(name: &str) -> Option<Font> {
    Some(match name {
        "mathrm" | "rm" | "mathnormal" => Font::Normal,
        "mathit" => Font::Italic,
        "mathbf" | "symbf" => Font::Bold,
        "boldsymbol" | "bm" | "symbfit" => Font::BoldItalic,
        "mathbb" | "Bbb" => Font::DoubleStruck,
        "mathcal" | "mathscr" => Font::Script,
        "mathfrak" => Font::Fraktur,
        "mathsf" => Font::SansSerif,
        "mathtt" => Font::Monospace,
        _ => return None,
    })
}

// ---------------------------------------------------------------------------------------------
// Symbols
// ---------------------------------------------------------------------------------------------

/// A Greek letter by command name; capitals stand upright, as in TeX.
fn greek(name: &str) -> Option<(char, bool)> {
    let (c, upright) = match name {
        "alpha" => ('α', false),
        "beta" => ('β', false),
        "gamma" => ('γ', false),
        "delta" => ('δ', false),
        "epsilon" => ('ϵ', false),
        "varepsilon" => ('ε', false),
        "zeta" => ('ζ', false),
        "eta" => ('η', false),
        "theta" => ('θ', false),
        "vartheta" => ('ϑ', false),
        "iota" => ('ι', false),
        "kappa" => ('κ', false),
        "varkappa" => ('ϰ', false),
        "lambda" => ('λ', false),
        "mu" => ('μ', false),
        "nu" => ('ν', false),
        "xi" => ('ξ', false),
        "omicron" => ('ο', false),
        "pi" => ('π', false),
        "varpi" => ('ϖ', false),
        "rho" => ('ρ', false),
        "varrho" => ('ϱ', false),
        "sigma" => ('σ', false),
        "varsigma" => ('ς', false),
        "tau" => ('τ', false),
        "upsilon" => ('υ', false),
        "phi" => ('ϕ', false),
        "varphi" => ('φ', false),
        "chi" => ('χ', false),
        "psi" => ('ψ', false),
        "omega" => ('ω', false),
        "Gamma" => ('Γ', true),
        "Delta" => ('Δ', true),
        "Theta" => ('Θ', true),
        "Lambda" => ('Λ', true),
        "Xi" => ('Ξ', true),
        "Pi" => ('Π', true),
        "Sigma" => ('Σ', true),
        "Upsilon" => ('Υ', true),
        "Phi" => ('Φ', true),
        "Psi" => ('Ψ', true),
        "Omega" => ('Ω', true),
        _ => return None,
    };
    Some((c, upright))
}

/// An ordinary symbol by command name, and whether it stands upright.
fn ordinary(name: &str) -> Option<(&'static str, bool)> {
    Some(match name {
        "infty" => ("∞", true),
        "partial" => ("∂", false),
        "nabla" => ("∇", true),
        "ell" => ("ℓ", true),
        "hbar" | "hslash" => ("ℏ", true),
        "emptyset" | "varnothing" => ("∅", true),
        "forall" => ("∀", true),
        "exists" => ("∃", true),
        "nexists" => ("∄", true),
        "neg" | "lnot" => ("¬", true),
        "angle" => ("∠", true),
        "prime" => ("′", true),
        "top" => ("⊤", true),
        "bot" => ("⊥", true),
        "aleph" => ("ℵ", true),
        "Re" => ("ℜ", true),
        "Im" => ("ℑ", true),
        "wp" => ("℘", true),
        "imath" => ("ı", false),
        "jmath" => ("ȷ", false),
        "degree" => ("°", true),
        "ldots" | "dots" | "dotsc" | "dotsb" | "dotsm" | "dotsi" | "mathellipsis" => ("…", true),
        "cdots" => ("⋯", true),
        "vdots" => ("⋮", true),
        "ddots" => ("⋱", true),
        "dag" => ("†", true),
        "ddag" => ("‡", true),
        "S" => ("§", true),
        "P" => ("¶", true),
        "copyright" => ("©", true),
        "pounds" => ("£", true),
        "flat" => ("♭", true),
        "natural" => ("♮", true),
        "sharp" => ("♯", true),
        "triangle" => ("△", true),
        "Box" | "square" => ("□", true),
        "blacksquare" => ("■", true),
        "checkmark" => ("✓", true),
        "backslash" => ("\\", true),
        _ => return None,
    })
}

fn binary(name: &str) -> Option<&'static str> {
    Some(match name {
        "pm" => "±",
        "mp" => "∓",
        "times" => "×",
        "div" => "÷",
        "cdot" | "cdotp" => "⋅",
        "ast" => "∗",
        "star" => "⋆",
        "circ" => "∘",
        "bullet" => "∙",
        "cap" => "∩",
        "cup" => "∪",
        "wedge" | "land" => "∧",
        "vee" | "lor" => "∨",
        "oplus" => "⊕",
        "ominus" => "⊖",
        "otimes" => "⊗",
        "oslash" => "⊘",
        "odot" => "⊙",
        "setminus" => "∖",
        "uplus" => "⊎",
        "sqcap" => "⊓",
        "sqcup" => "⊔",
        "wr" => "≀",
        "diamond" => "⋄",
        "amalg" => "⨿",
        "triangleleft" => "◁",
        "triangleright" => "▷",
        "dagger" => "†",
        "ddagger" => "‡",
        _ => return None,
    })
}

fn relation(name: &str) -> Option<&'static str> {
    Some(match name {
        "leq" | "le" => "≤",
        "geq" | "ge" => "≥",
        "neq" | "ne" => "≠",
        "approx" => "≈",
        "equiv" => "≡",
        "sim" => "∼",
        "simeq" => "≃",
        "cong" => "≅",
        "propto" => "∝",
        "subset" => "⊂",
        "subseteq" => "⊆",
        "supset" => "⊃",
        "supseteq" => "⊇",
        "subsetneq" => "⊊",
        "supsetneq" => "⊋",
        "in" => "∈",
        "notin" => "∉",
        "ni" | "owns" => "∋",
        "ll" => "≪",
        "gg" => "≫",
        "prec" => "≺",
        "succ" => "≻",
        "preceq" => "⪯",
        "succeq" => "⪰",
        "to" | "rightarrow" => "→",
        "leftarrow" | "gets" => "←",
        "Rightarrow" => "⇒",
        "Leftarrow" => "⇐",
        "leftrightarrow" => "↔",
        "Leftrightarrow" => "⇔",
        "iff" | "Longleftrightarrow" => "⟺",
        "implies" | "Longrightarrow" => "⟹",
        "impliedby" | "Longleftarrow" => "⟸",
        "mapsto" => "↦",
        "longrightarrow" => "⟶",
        "longleftarrow" => "⟵",
        "longleftrightarrow" => "⟷",
        "longmapsto" => "⟼",
        "uparrow" => "↑",
        "downarrow" => "↓",
        "Uparrow" => "⇑",
        "Downarrow" => "⇓",
        "parallel" => "∥",
        "perp" => "⊥",
        "mid" => "∣",
        "nmid" => "∤",
        "vdash" => "⊢",
        "models" => "⊨",
        "asymp" => "≍",
        "doteq" => "≐",
        "coloneqq" => "≔",
        "approxeq" => "≊",
        "nless" => "≮",
        "ngtr" => "≯",
        "nleq" => "≰",
        "ngeq" => "≱",
        "lesssim" => "≲",
        "gtrsim" => "≳",
        "hookrightarrow" => "↪",
        "rightleftharpoons" => "⇌",
        "rightharpoonup" => "⇀",
        "triangleq" => "≜",
        _ => return None,
    })
}

/// A large operator whose limits stand above and below in display style.
fn big_operator(name: &str) -> Option<&'static str> {
    Some(match name {
        "sum" => "∑",
        "prod" => "∏",
        "coprod" => "∐",
        "bigcup" => "⋃",
        "bigcap" => "⋂",
        "bigvee" => "⋁",
        "bigwedge" => "⋀",
        "bigoplus" => "⨁",
        "bigotimes" => "⨂",
        "bigodot" => "⨀",
        "biguplus" => "⨄",
        "bigsqcup" => "⨆",
        _ => return None,
    })
}

/// A large operator whose scripts stand at its side.
fn integral(name: &str) -> Option<&'static str> {
    Some(match name {
        "int" => "∫",
        "iint" => "∬",
        "iiint" => "∭",
        "oint" => "∮",
        _ => return None,
    })
}

/// A function name by command, and whether its limits stand under it in display style.
fn function(name: &str) -> Option<(&'static str, bool)> {
    Some(match name {
        "sin" => ("sin", false),
        "cos" => ("cos", false),
        "tan" => ("tan", false),
        "cot" => ("cot", false),
        "sec" => ("sec", false),
        "csc" => ("csc", false),
        "arcsin" => ("arcsin", false),
        "arccos" => ("arccos", false),
        "arctan" => ("arctan", false),
        "sinh" => ("sinh", false),
        "cosh" => ("cosh", false),
        "tanh" => ("tanh", false),
        "coth" => ("coth", false),
        "exp" => ("exp", false),
        "ln" => ("ln", false),
        "log" => ("log", false),
        "lg" => ("lg", false),
        "arg" => ("arg", false),
        "deg" => ("deg", false),
        "dim" => ("dim", false),
        "hom" => ("hom", false),
        "ker" => ("ker", false),
        "lim" => ("lim", true),
        "liminf" => ("lim\u{a0}inf", true),
        "limsup" => ("lim\u{a0}sup", true),
        "max" => ("max", true),
        "min" => ("min", true),
        "sup" => ("sup", true),
        "inf" => ("inf", true),
        "det" => ("det", true),
        "gcd" => ("gcd", true),
        "Pr" => ("Pr", true),
        "argmax" => ("arg\u{a0}max", true),
        "argmin" => ("arg\u{a0}min", true),
        _ => return None,
    })
}

/// A delimiter by its TeX spelling after `\left`, `\right`, `\middle` and `\big`.
fn delimiter_glyph(name: &str) -> Option<&'static str> {
    Some(match name {
        "(" => "(",
        ")" => ")",
        "[" | "lbrack" => "[",
        "]" | "rbrack" => "]",
        "{" | "lbrace" => "{",
        "}" | "rbrace" => "}",
        "langle" | "<" => "⟨",
        "rangle" | ">" => "⟩",
        "|" | "vert" | "lvert" | "rvert" => "|",
        "\\" | "Vert" | "lVert" | "rVert" => "‖",
        "lfloor" => "⌊",
        "rfloor" => "⌋",
        "lceil" => "⌈",
        "rceil" => "⌉",
        "/" => "/",
        "backslash" => "\\",
        "uparrow" => "↑",
        "downarrow" => "↓",
        "Uparrow" => "⇑",
        "Downarrow" => "⇓",
        _ => return None,
    })
}

/// A combining mark by accent command: its glyph, and whether it goes over (or under).
fn accent(name: &str) -> Option<(&'static str, bool)> {
    Some(match name {
        "hat" => ("ˆ", true),
        // The combining mark has the font's wide variants, so Chromium stretches it over the whole
        // argument; the spacing mark that `\hat` uses stays the width of one letter there.
        "widehat" => ("\u{302}", true),
        "check" => ("ˇ", true),
        "tilde" | "widetilde" => ("˜", true),
        "acute" => ("´", true),
        "grave" => ("`", true),
        "dot" => ("˙", true),
        "ddot" => ("¨", true),
        "breve" => ("˘", true),
        "mathring" => ("˚", true),
        "bar" => ("¯", true),
        "vec" | "overrightarrow" => ("→", true),
        "overleftarrow" => ("←", true),
        "underrightarrow" => ("→", false),
        "underleftarrow" => ("←", false),
        _ => return None,
    })
}

// ---------------------------------------------------------------------------------------------
// Parser
// ---------------------------------------------------------------------------------------------

/// Why a row ended.
enum Stop {
    End,
    /// A closing `}`.
    Brace,
    /// A cell separator `&`.
    Amp,
    /// A row separator `\\`.
    Row,
    Right(Option<&'static str>),
    Middle(Option<&'static str>),
    EndEnv(String),
}

impl Stop {
    /// The error for a row that ended where it should not have.
    fn misplaced(&self) -> String {
        match self {
            Stop::End => "the formula ends early".to_owned(),
            Stop::Brace => "a `}` closes nothing".to_owned(),
            Stop::Amp => "`&` belongs in an environment such as `aligned` or `matrix`".to_owned(),
            Stop::Row => "`\\\\` is misplaced".to_owned(),
            Stop::Right(_) => "`\\right` has no `\\left`".to_owned(),
            Stop::Middle(_) => "`\\middle` has no `\\left`".to_owned(),
            Stop::EndEnv(name) => format!("`\\end{{{name}}}` has no `\\begin`"),
        }
    }
}

struct Parser<'a> {
    src: &'a str,
    pos: usize,
    depth: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    fn peek_second(&self) -> Option<char> {
        let mut it = self.src[self.pos..].chars();
        it.next();
        it.next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    /// White space, and a `%` comment, which runs to the end of its line and hides what it holds.
    fn skip_space(&mut self) {
        loop {
            while self.peek().is_some_and(char::is_whitespace) {
                self.bump();
            }
            if self.peek() != Some('%') {
                break;
            }
            while let Some(c) = self.bump() {
                if c == '\n' {
                    break;
                }
            }
        }
    }

    /// The name after a backslash: a run of letters, or one other character.
    fn command_name(&mut self) -> Res<String> {
        let Some(first) = self.bump() else {
            return Err("the formula ends after a `\\`".to_owned());
        };
        if !first.is_ascii_alphabetic() {
            return Ok(first.to_string());
        }
        let mut name = first.to_string();
        while let Some(c) = self.peek() {
            if c.is_ascii_alphabetic() {
                name.push(c);
                self.bump();
            } else {
                break;
            }
        }
        Ok(name)
    }

    /// The atoms up to the next closing brace, `&`, `\\`, `\right`, `\middle`, `\end` or the end.
    fn row(&mut self, font: Font) -> Res<(Vec<Atom>, Stop)> {
        self.nested(|parser| parser.row_inner(font))
    }

    /// Runs `inside` one level deeper, or refuses once formulas nest past `MAX_DEPTH`. Every way
    /// of nesting (a group, an argument, an environment, a delimiter pair, a script) goes through
    /// `row` or `command`, so those two are where the depth is counted: a formula from any source
    /// returns an error instead of overflowing the stack.
    fn nested<T>(&mut self, inside: impl FnOnce(&mut Self) -> Res<T>) -> Res<T> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            self.depth -= 1;
            return Err(format!(
                "the formula nests too deep (more than {MAX_DEPTH} levels of groups and commands inside each other)"
            ));
        }
        let result = inside(self);
        self.depth -= 1;
        result
    }

    fn row_inner(&mut self, font: Font) -> Res<(Vec<Atom>, Stop)> {
        let mut atoms: Vec<Atom> = vec![];
        loop {
            self.skip_space();
            let Some(c) = self.peek() else {
                return Ok((atoms, Stop::End));
            };
            match c {
                '}' => {
                    self.bump();
                    return Ok((atoms, Stop::Brace));
                }
                '&' => {
                    self.bump();
                    return Ok((atoms, Stop::Amp));
                }
                '^' | '_' | '\'' => {
                    let base = Atom::plain(Class::Ord, Ml::new("<mrow></mrow>".to_owned(), 0.0));
                    atoms.push(self.scripts(base, font)?);
                }
                '\\' => {
                    self.bump();
                    let name = self.command_name()?;
                    match name.as_str() {
                        "\\" => {
                            // `\\*` and `\\[6pt]` ask TeX to keep a page together and to add
                            // room under a row; the page sets both, so they are read and dropped
                            // and never set as the first cell of the next row.
                            if self.peek() == Some('*') {
                                self.bump();
                            }
                            let mark = self.pos;
                            match self.bracketed() {
                                Ok(Some(gap)) if length_parts(&gap).is_some() => {}
                                _ => self.pos = mark,
                            }
                            return Ok((atoms, Stop::Row));
                        }
                        "right" => {
                            let d = self.delimiter()?;
                            return Ok((atoms, Stop::Right(d)));
                        }
                        "middle" => {
                            let d = self.delimiter()?;
                            return Ok((atoms, Stop::Middle(d)));
                        }
                        "end" => {
                            let env = self.environment_name()?;
                            return Ok((atoms, Stop::EndEnv(env)));
                        }
                        "displaystyle" | "textstyle" | "scriptstyle" | "scriptscriptstyle" => {
                            // The style holds for the rest of the group.
                            let (attrs, scale) = match name.as_str() {
                                "displaystyle" => ("displaystyle=\"true\"", 1.0),
                                "textstyle" => ("displaystyle=\"false\"", 1.0),
                                "scriptstyle" => ("displaystyle=\"false\" scriptlevel=\"1\"", 0.7),
                                _ => ("displaystyle=\"false\" scriptlevel=\"2\"", 0.5),
                            };
                            let (rest, stop) = self.row(font)?;
                            let inner = row_ml(&rest);
                            let ml = Ml::new(
                                format!("<mstyle {attrs}>{}</mstyle>", inner.s),
                                inner.w * scale,
                            );
                            atoms.push(Atom::plain(Class::Ord, ml));
                            return Ok((atoms, stop));
                        }
                        "color" | "small" | "footnotesize" | "scriptsize" => {
                            // A colour or a smaller size holds for the rest of the group, as in
                            // LaTeX: `{\small …}` sets a wide matrix smaller than its text.
                            let (class, scale) = match name.as_str() {
                                "color" => (self.colour(&name)?, 1.0),
                                "small" => ("rv-math-small", 0.9),
                                "footnotesize" => ("rv-math-footnotesize", 0.8),
                                _ => ("rv-math-scriptsize", 0.7),
                            };
                            let before = atoms.last().cloned();
                            let (rest, stop) = self.row(font)?;
                            if !rest.is_empty() {
                                let ps = pieces_after(before.as_ref(), &rest);
                                let w: f32 = ps.iter().map(|p| p.w).sum();
                                let inner: String = ps.iter().map(|p| p.s.as_str()).collect();
                                atoms.push(Atom::plain(
                                    Class::Ord,
                                    classed(&inner, w * scale, class),
                                ));
                            }
                            return Ok((atoms, stop));
                        }
                        "nonumber" | "notag" => {}
                        "limits" | "nolimits" => {
                            return Err(format!(
                                "`\\{name}` must follow an operator such as `\\sum`"
                            ));
                        }
                        _ => {
                            let atom = self.command(&name, font)?;
                            atoms.push(self.scripts(atom, font)?);
                        }
                    }
                }
                _ => {
                    let atom = self.unit(font, false)?;
                    atoms.push(self.scripts(atom, font)?);
                }
            }
        }
    }

    /// One atom that is not a command: a group, a number, a letter or a symbol character.
    /// `one` takes a single digit, as the argument of `\frac12` does.
    fn unit(&mut self, font: Font, one: bool) -> Res<Atom> {
        let Some(c) = self.peek() else {
            return Err("a command is missing its argument".to_owned());
        };
        if c == '{' {
            self.bump();
            let (atoms, stop) = self.row(font)?;
            if !matches!(stop, Stop::Brace) {
                return Err("a `{` is never closed".to_owned());
            }
            return Ok(group(&atoms));
        }
        self.bump();
        Ok(match c {
            '0'..='9' | '.' => {
                let starts_number =
                    c.is_ascii_digit() || (!one && self.peek().is_some_and(|d| d.is_ascii_digit()));
                if !starts_number {
                    let mut atom = Atom::plain(Class::Ord, mi(".", false));
                    atom.word = Some(".".to_owned());
                    atom
                } else {
                    let mut text = c.to_string();
                    while !one && let Some(d) = self.peek() {
                        if d.is_ascii_digit()
                            || (d == '.'
                                && self.peek_second().is_some_and(|e| e.is_ascii_digit())
                                && !text.contains('.'))
                        {
                            text.push(d);
                            self.bump();
                        } else {
                            break;
                        }
                    }
                    let text: String = text.chars().map(|d| styled(d, font)).collect();
                    let mut atom = Atom::plain(Class::Ord, mn(&text));
                    atom.word = Some(text);
                    atom
                }
            }
            '+' => Atom::plain(Class::Bin, mo("+", "", 1.1)),
            '-' => Atom::plain(Class::Bin, mo("−", "", 1.1)),
            '*' => Atom::plain(Class::Bin, mo("∗", "", 1.1)),
            '=' | '<' | '>' | ':' => Atom::plain(Class::Rel, mo(&c.to_string(), "", 1.1)),
            '(' | '[' => Atom::plain(Class::Open, open_delim(&c.to_string())),
            ')' | ']' => Atom::plain(Class::Close, close_delim(&c.to_string())),
            ',' | ';' => Atom::plain(Class::Punct, mo(&c.to_string(), "", 0.7)),
            '|' => Atom::plain(Class::Ord, bar("|")),
            '!' | '/' | '?' | '@' | '#' | '"' | '%' | '$' | '`' => {
                Atom::plain(Class::Ord, mi(&c.to_string(), false))
            }
            '~' => Atom::spaced(0.3333),
            c if c.is_alphabetic() => letter(c, font)?,
            c => classify(c),
        })
    }

    /// The scripts after `base`: `^`, `_`, primes, and `\limits` or `\nolimits`.
    fn scripts(&mut self, mut base: Atom, font: Font) -> Res<Atom> {
        let mut sub: Option<Ml> = None;
        let mut sup: Option<Ml> = None;
        let mut primes = 0usize;
        loop {
            self.skip_space();
            match self.peek() {
                Some('^') => {
                    self.bump();
                    if sup.is_some() {
                        return Err("a double superscript (`^` twice on one base)".to_owned());
                    }
                    let atoms = self.argument(font)?;
                    sup = Some(row_ml(&atoms));
                }
                Some('_') => {
                    self.bump();
                    if sub.is_some() {
                        return Err("a double subscript (`_` twice on one base)".to_owned());
                    }
                    let atoms = self.argument(font)?;
                    sub = Some(row_ml(&atoms));
                }
                Some('\'') => {
                    self.bump();
                    primes += 1;
                }
                Some('\\') => {
                    let rest = &self.src[self.pos + 1..];
                    let limits = if let Some(after) = rest.strip_prefix("limits") {
                        Some((true, "limits", after))
                    } else {
                        rest.strip_prefix("nolimits")
                            .map(|after| (false, "nolimits", after))
                    };
                    match limits {
                        Some((flag, word, after))
                            if !after
                                .chars()
                                .next()
                                .is_some_and(|c| c.is_ascii_alphabetic()) =>
                        {
                            self.pos += 1 + word.len();
                            base.limits = Some(flag);
                        }
                        _ => break,
                    }
                }
                _ => break,
            }
        }
        if primes > 0 {
            let marks = match primes {
                1 => "′".to_owned(),
                2 => "″".to_owned(),
                3 => "‴".to_owned(),
                n => "′".repeat(n),
            };
            let mark = mo(&marks, "", 0.3);
            sup = Some(match sup {
                Some(s) => Ml::new(format!("<mrow>{}{}</mrow>", mark.s, s.s), mark.w + s.w),
                None => mark,
            });
        }
        Ok(scripted(base, sub, sup))
    }

    /// A command's argument: a braced group, or the next single token.
    fn argument(&mut self, font: Font) -> Res<Vec<Atom>> {
        self.skip_space();
        match self.peek() {
            None => Err("a command is missing its argument".to_owned()),
            Some('}') => Err("a command is missing its argument before `}`".to_owned()),
            Some('{') => {
                self.bump();
                let (atoms, stop) = self.row(font)?;
                if !matches!(stop, Stop::Brace) {
                    return Err("a `{` is never closed".to_owned());
                }
                Ok(atoms)
            }
            Some('\\') => {
                self.bump();
                let name = self.command_name()?;
                if matches!(
                    name.as_str(),
                    "\\" | "right" | "middle" | "end" | "limits" | "nolimits"
                ) {
                    return Err(format!("`\\{name}` cannot be an argument"));
                }
                Ok(vec![self.command(&name, font)?])
            }
            Some('^' | '_' | '&') => Err("a script or `&` cannot be an argument".to_owned()),
            Some(_) => Ok(vec![self.unit(font, true)?]),
        }
    }

    /// A braced argument as raw text, with its inner braces and escapes kept.
    fn raw_group(&mut self) -> Res<String> {
        self.skip_space();
        match self.peek() {
            Some('{') => {
                self.bump();
            }
            Some(_) => {
                // A single character, as `\text x`.
                let c = self.bump().unwrap_or(' ');
                return Ok(c.to_string());
            }
            None => return Err("a command is missing its argument".to_owned()),
        }
        let start = self.pos;
        let mut depth = 1usize;
        while let Some(c) = self.bump() {
            match c {
                '\\' => {
                    self.bump();
                }
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(self.src[start..self.pos - 1].to_owned());
                    }
                }
                _ => {}
            }
        }
        Err("a `{` is never closed".to_owned())
    }

    fn environment_name(&mut self) -> Res<String> {
        self.skip_space();
        if self.peek() != Some('{') {
            return Err("`\\begin` and `\\end` need an environment name in braces".to_owned());
        }
        let name = self.raw_group()?;
        Ok(name.trim().to_owned())
    }

    /// A delimiter after `\left`, `\right`, `\middle` and `\big`: `None` for `.`.
    fn delimiter(&mut self) -> Res<Option<&'static str>> {
        self.skip_space();
        let Some(c) = self.bump() else {
            return Err("a delimiter is missing after `\\left`, `\\right` or `\\big`".to_owned());
        };
        if c == '.' {
            return Ok(None);
        }
        let name = if c == '\\' {
            self.command_name()?
        } else {
            c.to_string()
        };
        delimiter_glyph(&name)
            .map(Some)
            .ok_or_else(|| format!("`{}` is not a delimiter", show(c, &name)))
    }

    /// An optional argument in square brackets, as raw text: `\sqrt[3]`, `\begin{bmatrix*}[r]`.
    fn bracketed(&mut self) -> Res<Option<String>> {
        self.skip_space();
        if self.peek() != Some('[') {
            return Ok(None);
        }
        let start = self.pos + 1;
        let Some(len) = self.src[start..].find(']') else {
            return Err("a `[` is never closed".to_owned());
        };
        self.pos = start + len + 1;
        Ok(Some(self.src[start..start + len].to_owned()))
    }

    /// An optional argument in square brackets, set as a row.
    fn optional_row(&mut self, font: Font) -> Res<Option<Vec<Atom>>> {
        let Some(inner) = self.bracketed()? else {
            return Ok(None);
        };
        let mut sub = Parser {
            src: &inner,
            pos: 0,
            depth: self.depth,
        };
        let (atoms, stop) = sub.row(font)?;
        if !matches!(stop, Stop::End) {
            return Err(stop.misplaced());
        }
        Ok(Some(atoms))
    }

    /// The class of the colour named after `\color` or `\textcolor`. An author names a colour
    /// by its meaning, in the words a callout's kind takes, and the style draws it (INT-28); a
    /// value of the author's own, or any other name, is refused with the names to write instead.
    fn colour(&mut self, command: &str) -> Res<&'static str> {
        let model = self.bracketed()?;
        self.skip_space();
        if self.peek() != Some('{') {
            return Err(format!(
                "`\\{command}` needs a colour in braces: {COLOUR_NAMES}"
            ));
        }
        let raw = self.raw_group()?;
        let name = raw.trim();
        if model.is_none()
            && let Some(known) = COLOURS.iter().find(|c| **c == name)
        {
            return Ok(match *known {
                "up" => "rv-math-up",
                "down" => "rv-math-down",
                "hold" => "rv-math-hold",
                _ => "rv-math-neutral",
            });
        }
        let shown: String = name
            .chars()
            .filter(|c| *c != '`' && !c.is_control())
            .take(24)
            .collect();
        let word = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphabetic());
        if model.is_some() || !word {
            return Err(format!(
                "`\\{command}` takes a colour by its meaning, not a value such as `{shown}`: write {COLOUR_NAMES}, which the style draws in its own colours"
            ));
        }
        let near = match name.to_ascii_lowercase().as_str() {
            "red" | "crimson" | "maroon" => " (`down` is the style's red)",
            "green" | "olive" | "teal" | "lime" => " (`up` is the style's green)",
            "orange" | "yellow" | "amber" | "brown" => " (`hold` is the style's amber)",
            "black" | "gray" | "grey" | "darkgray" => " (`neutral` is the text's own colour)",
            _ => "",
        };
        Err(format!(
            "`{shown}` is not a colour a formula can name: write {COLOUR_NAMES}, which the style draws in its own colours{near}"
        ))
    }

    /// A command and the atom it makes.
    fn command(&mut self, name: &str, font: Font) -> Res<Atom> {
        self.nested(|parser| parser.command_inner(name, font))
    }

    fn command_inner(&mut self, name: &str, font: Font) -> Res<Atom> {
        if let Some((c, upright)) = greek(name) {
            let c = form(c, font)?;
            let upright = upright || font == Font::Normal;
            let mut atom = Atom::plain(Class::Ord, mi(&c.to_string(), upright));
            atom.word = None;
            return Ok(atom);
        }
        if let Some((glyph, upright)) = ordinary(name) {
            return Ok(Atom::plain(
                Class::Ord,
                mi(glyph, upright && glyph.chars().count() == 1),
            ));
        }
        if let Some(glyph) = binary(name) {
            return Ok(Atom::plain(Class::Bin, mo(glyph, "", 1.1)));
        }
        if let Some(glyph) = relation(name) {
            return Ok(Atom::plain(Class::Rel, mo(glyph, "", 1.1)));
        }
        if let Some(glyph) = big_operator(name) {
            return Ok(Atom::of(Class::Op, Kind::Limits, mo(glyph, "", 1.2)));
        }
        if let Some(glyph) = integral(name) {
            return Ok(Atom::of(Class::Op, Kind::Side, mo(glyph, "", 1.2)));
        }
        if let Some((text, limits)) = function(name) {
            return Ok(named_function(text, limits));
        }
        if let Some((glyph, over)) = accent(name) {
            let base = self.argument(font)?;
            return Ok(accented(&row_ml(&base), glyph, over));
        }
        if let Some(variant) = font_of(name) {
            let atoms = self.argument(variant)?;
            return Ok(worded(&atoms, variant == Font::Normal));
        }
        if let Some(spacing) = space_width(name) {
            return Ok(Atom::spaced(spacing));
        }
        match name {
            // Single-character escapes.
            "_" | "%" | "&" | "#" | "$" => {
                let c = name.to_string();
                let mut atom = Atom::plain(Class::Ord, mi(&c, false));
                atom.word = Some(c);
                Ok(atom)
            }
            "{" | "lbrace" => Ok(Atom::plain(Class::Open, open_delim("{"))),
            "}" | "rbrace" => Ok(Atom::plain(Class::Close, close_delim("}"))),
            "langle" => Ok(Atom::plain(Class::Open, open_delim("⟨"))),
            "rangle" => Ok(Atom::plain(Class::Close, close_delim("⟩"))),
            "lfloor" => Ok(Atom::plain(Class::Open, open_delim("⌊"))),
            "rfloor" => Ok(Atom::plain(Class::Close, close_delim("⌋"))),
            "lceil" => Ok(Atom::plain(Class::Open, open_delim("⌈"))),
            "rceil" => Ok(Atom::plain(Class::Close, close_delim("⌉"))),
            "lvert" | "rvert" | "vert" | "|" if name != "|" => {
                Ok(Atom::plain(Class::Ord, bar("|")))
            }
            "|" | "Vert" | "lVert" | "rVert" => Ok(Atom::plain(Class::Ord, bar("‖"))),
            "frac" | "dfrac" | "tfrac" | "cfrac" => {
                let num = self.argument(font)?;
                let den = self.argument(font)?;
                let (n, d) = (own_row(row_ml(&num)), own_row(row_ml(&den)));
                let w = n.w.max(d.w) + 0.3;
                let s = format!("<mfrac>{}{}</mfrac>", n.s, d.s);
                let s = match name {
                    "dfrac" | "cfrac" => format!("<mstyle displaystyle=\"true\">{s}</mstyle>"),
                    "tfrac" => format!("<mstyle displaystyle=\"false\">{s}</mstyle>"),
                    _ => s,
                };
                Ok(Atom::plain(Class::Ord, Ml::new(s, w)))
            }
            "binom" | "dbinom" | "tbinom" => {
                let top = self.argument(font)?;
                let bottom = self.argument(font)?;
                let (t, b) = (own_row(row_ml(&top)), own_row(row_ml(&bottom)));
                let w = t.w.max(b.w) + 1.0;
                let s = format!(
                    "<mrow>{}<mfrac linethickness=\"0\">{}{}</mfrac>{}</mrow>",
                    stretchy("(", "prefix", None).s,
                    t.s,
                    b.s,
                    stretchy(")", "postfix", None).s
                );
                Ok(Atom::plain(Class::Ord, Ml::new(s, w)))
            }
            "sqrt" => {
                let index = self
                    .optional_row(font)?
                    .map(|atoms| own_row(row_ml(&atoms)));
                let body = row_ml(&self.argument(font)?);
                let (s, w) = match index {
                    Some(i) => (
                        format!("<mroot>{}{}</mroot>", body.s, i.s),
                        body.w + i.w * 0.5 + 0.8,
                    ),
                    None => (format!("<msqrt>{}</msqrt>", body.s), body.w + 0.8),
                };
                Ok(Atom::plain(Class::Ord, Ml::new(s, w)))
            }
            "text" | "textrm" | "textnormal" | "mbox" | "hbox" | "textsf" | "texttt" | "textbf"
            | "textit" => {
                let raw = self.raw_group()?;
                let variant = match name {
                    "textbf" => Font::Bold,
                    "textit" => Font::Italic,
                    "textsf" => Font::SansSerif,
                    "texttt" => Font::Monospace,
                    _ => Font::Auto,
                };
                let text = text_mode(&raw, variant)?;
                Ok(Atom::plain(Class::Ord, mtext(&text)))
            }
            // Equation labels and numbering switches: a report numbers no equation, so they set nothing.
            "label" => {
                self.raw_group()?;
                Ok(Atom::spaced(0.0))
            }
            "nonumber" | "notag" => Ok(Atom::spaced(0.0)),
            // `\tag{1}` prints its label after the formula, in parentheses; `\tag*{…}` without them.
            "tag" => {
                let star = self.peek() == Some('*');
                if star {
                    self.bump();
                }
                let raw = self.raw_group()?;
                let label = text_mode(&raw, Font::Auto)?;
                let label = if star { label } else { format!("({label})") };
                let text = mtext(&label);
                Ok(Atom::plain(
                    Class::Ord,
                    Ml::new(
                        format!("<mrow><mspace width=\"2em\"></mspace>{}</mrow>", text.s),
                        text.w + 2.0,
                    ),
                ))
            }
            "bmod" => Ok(Atom::plain(Class::Bin, mo("mod", "", 1.1))),
            "pmod" | "mod" => {
                let arg = row_ml(&self.argument(font)?);
                let (open, close) = if name == "pmod" {
                    (
                        "<mo stretchy=\"false\">(</mo>",
                        "<mo stretchy=\"false\">)</mo>",
                    )
                } else {
                    ("", "")
                };
                Ok(Atom::plain(
                    Class::Ord,
                    Ml::new(
                        format!(
                            "<mrow><mspace width=\"1em\"></mspace>{open}<mi>mod</mi><mspace width=\"0.3333em\"></mspace>{}{close}</mrow>",
                            arg.s
                        ),
                        arg.w + 3.5,
                    ),
                ))
            }
            "operatorname" => {
                let star = self.peek() == Some('*');
                if star {
                    self.bump();
                }
                let atoms = self.argument(Font::Normal)?;
                Ok(operator_name(&atoms, star))
            }
            // An operator made of the argument: TeX gives it limits above and below in display
            // style, like `\operatorname*`.
            "mathop" => {
                let atoms = self.argument(font)?;
                Ok(operator_name(&atoms, true))
            }
            "mathrel" | "mathbin" | "mathord" | "mathpunct" | "mathopen" | "mathclose"
            | "mathinner" => {
                let atoms = self.argument(font)?;
                let inner = row_ml(&atoms);
                let (class, gap) = match name {
                    "mathrel" => (Class::Rel, 0.2778),
                    "mathbin" => (Class::Bin, 0.2222),
                    "mathpunct" => (Class::Punct, 0.0),
                    "mathopen" => (Class::Open, 0.0),
                    "mathclose" => (Class::Close, 0.0),
                    _ => (Class::Ord, 0.0),
                };
                let ml = if gap > 0.0 {
                    let space = format!("<mspace width=\"{}em\"></mspace>", trim(gap));
                    Ml::new(
                        format!("<mrow>{space}{}{space}</mrow>", inner.s),
                        inner.w + gap * 2.0,
                    )
                } else {
                    inner
                };
                Ok(Atom::plain(class, ml))
            }
            "overbrace" => {
                let base = row_ml(&self.argument(font)?);
                Ok(brace(&base, true))
            }
            "underbrace" => {
                let base = row_ml(&self.argument(font)?);
                Ok(brace(&base, false))
            }
            "overline" | "underline" => {
                let base = row_ml(&self.argument(font)?);
                let class = if name == "overline" {
                    "rv-math-overline"
                } else {
                    "rv-math-underline"
                };
                Ok(Atom::plain(
                    Class::Ord,
                    Ml::new(format!("<mrow class=\"{class}\">{}</mrow>", base.s), base.w),
                ))
            }
            "overset" | "stackrel" | "underset" => {
                let note = row_ml(&self.argument(font)?);
                let base = row_ml(&self.argument(font)?);
                let tag = if name == "underset" {
                    "munder"
                } else {
                    "mover"
                };
                Ok(Atom::plain(
                    Class::Ord,
                    Ml::new(
                        format!("<{tag}>{}{}</{tag}>", base.s, note.s),
                        base.w.max(note.w * 0.7),
                    ),
                ))
            }
            "left" => {
                let open = self.delimiter()?;
                self.delimited(open, font)
            }
            "big" | "Big" | "bigg" | "Bigg" | "bigl" | "Bigl" | "biggl" | "Biggl" | "bigr"
            | "Bigr" | "biggr" | "Biggr" | "bigm" | "Bigm" | "biggm" | "Biggm" => {
                let size = match name.trim_end_matches(['l', 'r', 'm']) {
                    "big" => "1.2em",
                    "Big" => "1.8em",
                    "bigg" => "2.4em",
                    _ => "3em",
                };
                let (class, form) = match name.chars().last() {
                    Some('l') => (Class::Open, "prefix"),
                    Some('r') => (Class::Close, "postfix"),
                    _ => (Class::Ord, "infix"),
                };
                let Some(glyph) = self.delimiter()? else {
                    return Ok(Atom::plain(
                        Class::Ord,
                        Ml::new("<mrow></mrow>".to_owned(), 0.0),
                    ));
                };
                Ok(Atom::plain(class, stretchy(glyph, form, Some(size))))
            }
            "begin" => {
                let env = self.environment_name()?;
                self.environment(&env, font)
            }
            "substack" => {
                self.skip_space();
                if self.peek() != Some('{') {
                    return Err("`\\substack` needs its rows in braces".to_owned());
                }
                self.bump();
                let rows = self.table_rows(font, None)?;
                Ok(Atom::plain(Class::Ord, table(&rows, &Layout::Stack)))
            }
            "\\" => Err("`\\\\` is misplaced".to_owned()),
            // A space of a written length, and a term that takes its room without being drawn
            // (`\phantom{-}1` lines a column of signed numbers up).
            "hspace" | "hskip" | "mspace" | "kern" | "mkern" => {
                if self.peek() == Some('*') {
                    self.bump();
                }
                let raw = self.raw_group()?;
                Ok(Atom::spaced(length_em(name, &raw)?))
            }
            "phantom" => {
                let inner = row_ml(&self.argument(font)?);
                Ok(Atom::plain(
                    Class::Ord,
                    Ml::new(format!("<mphantom>{}</mphantom>", inner.s), inner.w),
                ))
            }
            // A box around a term, drawn by the page: MathML Core has no `menclose`.
            "boxed" | "fbox" => {
                let inner = children(&self.argument(font)?);
                Ok(Atom::plain(
                    Class::Ord,
                    Ml::new(
                        format!("<mrow class=\"rv-math-boxed\">{}</mrow>", inner.s),
                        inner.w + 0.8,
                    ),
                ))
            }
            "tiny" | "normalsize" | "large" | "Large" | "LARGE" | "huge" | "Huge" => Err(format!(
                "`\\{name}` is a size a formula does not take: a formula is set at the size of its page, and `\\small`, `\\footnotesize` or `\\scriptsize` sets the rest of a group smaller"
            )),
            "small" | "footnotesize" | "scriptsize" | "scriptscriptstyle" | "displaystyle"
            | "textstyle" | "scriptstyle" => Err(format!(
                "`\\{name}` sets the rest of a group, so it cannot be an argument: write it inside braces, as `{{\\{name} …}}`"
            )),
            "hline" => {
                Err("`\\hline` belongs where a row of an `array` or a matrix starts".to_owned())
            }
            "textcolor" | "color" => {
                // `\color` as an argument (`x^\color{up}2`) colours that one argument.
                let class = self.colour(name)?;
                let atoms = self.argument(font)?;
                Ok(coloured(&atoms, class))
            }
            // An arrow as long as its label: `\xrightarrow{R_2 - 2R_1}`, with `[…]` under it.
            "xrightarrow" | "xleftarrow" | "xmapsto" | "xleftrightarrow" | "xRightarrow"
            | "xLeftarrow" => {
                let under = self.optional_row(font)?;
                let over = self.argument(font)?;
                let glyph = match name {
                    "xrightarrow" => "→",
                    "xleftarrow" => "←",
                    "xmapsto" => "↦",
                    "xleftrightarrow" => "↔",
                    "xRightarrow" => "⇒",
                    _ => "⇐",
                };
                Ok(long_arrow(glyph, &over, under.as_deref()))
            }
            // A fill or a colour defined by the author is raw styling, which no report takes
            // (INT-28), and the style's status colours are never fills (STY-24).
            "colorbox" | "fcolorbox" | "pagecolor" | "definecolor" => Err(format!(
                "`\\{name}` fills a box or defines a colour of the author's own, which a report does not take; mark a term with `\\boxed{{…}}`, or colour it by its meaning with `\\textcolor{{up}}{{…}}` ({COLOUR_NAMES})"
            )),
            _ => Err(format!("`\\{name}` is not supported")),
        }
    }

    /// `\left… \right…`: the group's contents between delimiters that grow to fit them.
    fn delimited(&mut self, open: Option<&'static str>, font: Font) -> Res<Atom> {
        let mut inner = String::new();
        let mut w = 0.8;
        if let Some(glyph) = open {
            inner.push_str(&stretchy(glyph, "prefix", None).s);
        }
        let mut parts = 0usize;
        let mut lone_table;
        loop {
            let (atoms, stop) = self.row(font)?;
            parts += 1;
            let mut set = atoms
                .iter()
                .filter(|a| !matches!(a.kind, Kind::Space { .. }));
            lone_table = parts == 1
                && set.next().is_some_and(|a| a.kind == Kind::Table)
                && set.next().is_none();
            let part = children(&atoms);
            inner.push_str(&part.s);
            w += part.w;
            match stop {
                Stop::Right(close) => {
                    if let Some(glyph) = close {
                        inner.push_str(&stretchy(glyph, "postfix", None).s);
                    }
                    break;
                }
                Stop::Middle(mid) => {
                    if let Some(glyph) = mid {
                        inner.push_str(&stretchy(glyph, "infix", None).s);
                        w += 0.4;
                    }
                }
                Stop::End => return Err("`\\left` has no matching `\\right`".to_owned()),
                other => return Err(other.misplaced()),
            }
        }
        let kind = if lone_table {
            Kind::Matrix
        } else {
            Kind::Plain
        };
        Ok(Atom::of(
            Class::Ord,
            kind,
            Ml::new(format!("<mrow>{inner}</mrow>"), w),
        ))
    }

    /// `\hline` where a row starts: a rule across the table.
    fn rule_line(&mut self) -> bool {
        self.skip_space();
        let Some(after) = self.src[self.pos..].strip_prefix("\\hline") else {
            return false;
        };
        if after
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic())
        {
            return false;
        }
        self.pos += "\\hline".len();
        true
    }

    /// The rows of a table: cells split by `&`, rows by `\\`, up to the matching `\end` of
    /// `env`, or the closing brace when `env` is `None`.
    fn table_rows(&mut self, font: Font, env: Option<&str>) -> Res<Rows> {
        let mut rows: Vec<Vec<Vec<Atom>>> = vec![];
        let mut cells: Vec<Vec<Atom>> = vec![];
        let mut rules: Vec<usize> = vec![];
        loop {
            if cells.is_empty() {
                while self.rule_line() {
                    if !rules.contains(&rows.len()) {
                        rules.push(rows.len());
                    }
                }
            }
            let (atoms, stop) = self.row(font)?;
            cells.push(atoms);
            match (stop, env) {
                (Stop::Amp, _) => {}
                (Stop::Row, _) => rows.push(std::mem::take(&mut cells)),
                (Stop::EndEnv(name), Some(want)) if name == want => {
                    // A trailing `\\` leaves an empty last row, which is not a row.
                    if !(cells.len() == 1 && cells[0].is_empty() && !rows.is_empty()) {
                        rows.push(std::mem::take(&mut cells));
                    }
                    return Ok(Rows { cells: rows, rules });
                }
                (Stop::Brace, None) => {
                    if !(cells.len() == 1 && cells[0].is_empty() && !rows.is_empty()) {
                        rows.push(std::mem::take(&mut cells));
                    }
                    return Ok(Rows { cells: rows, rules });
                }
                (Stop::End, Some(want)) => {
                    return Err(format!("`\\begin{{{want}}}` has no `\\end{{{want}}}`"));
                }
                (Stop::End, None) => return Err("a `{` is never closed".to_owned()),
                (other, _) => return Err(other.misplaced()),
            }
        }
    }

    fn environment(&mut self, name: &str, font: Font) -> Res<Atom> {
        // `\begin{bmatrix*}[r]` (mathtools): the matrix with one alignment for every column.
        let starred = name
            .strip_suffix('*')
            .filter(|plain| matrix_fences(plain).is_some());
        let every = match starred {
            Some(_) => match self.bracketed()?.as_deref().map(str::trim) {
                None | Some("c") => Some('c'),
                Some("l") => Some('l'),
                Some("r") => Some('r'),
                Some(other) => {
                    return Err(format!(
                        "`\\begin{{{name}}}[{other}]` is not supported: the alignment is `l`, `c` or `r`"
                    ));
                }
            },
            None => None,
        };
        // These take a column format or a column count in braces before their rows.
        let columns = if matches!(
            name,
            "array" | "subarray" | "alignedat" | "alignat" | "alignat*"
        ) {
            Some(self.raw_group()?)
        } else {
            None
        };
        // The format is read before the rows, so a format that cannot be set is the finding.
        let format = match (name, &columns) {
            ("array", Some(spec)) => Some(column_format(spec)?),
            _ => None,
        };
        let rows = self.table_rows(font, Some(name))?;
        let (open, close, layout) =
            if let Some((open, close)) = matrix_fences(starred.unwrap_or(name)) {
                let layout = match every {
                    Some(align @ ('l' | 'r')) => Layout::Every(align),
                    _ => Layout::Centered,
                };
                (open, close, layout)
            } else {
                match name {
                    "cases" => (Some("{"), None, Layout::Cases),
                    "aligned" | "align" | "align*" | "alignedat" | "alignat" | "alignat*"
                    | "flalign" | "flalign*" | "split" | "eqnarray" | "eqnarray*" => {
                        (None, None, Layout::Aligned)
                    }
                    "gathered" | "gather" | "gather*" | "multline" | "multline*" | "equation"
                    | "equation*" => (None, None, Layout::Lines),
                    "subarray" => (None, None, Layout::Stack),
                    "array" => (None, None, Layout::Columns(format.unwrap_or_default())),
                    _ => return Err(format!("the `{name}` environment is not supported")),
                }
            };
        let mut body = table(&rows, &layout);
        if starred.unwrap_or(name) == "smallmatrix" {
            // A matrix for a line of text, at the size of a script.
            body = Ml::new(
                format!(
                    "<mstyle displaystyle=\"false\" scriptlevel=\"1\">{}</mstyle>",
                    body.s
                ),
                body.w * 0.7,
            );
        }
        if open.is_none() && close.is_none() {
            return Ok(Atom::of(Class::Ord, Kind::Table, body));
        }
        let mut s = String::from("<mrow>");
        if let Some(glyph) = open {
            s.push_str(&stretchy(glyph, "prefix", None).s);
        }
        s.push_str(&body.s);
        if let Some(glyph) = close {
            s.push_str(&stretchy(glyph, "postfix", None).s);
        }
        s.push_str("</mrow>");
        // `cases` opens a definition, which is no matrix beside its neighbours.
        let kind = if close.is_some() {
            Kind::Matrix
        } else {
            Kind::Plain
        };
        Ok(Atom::of(Class::Ord, kind, Ml::new(s, body.w + 1.0)))
    }
}

/// The delimiters of a matrix environment, or `None` for any other environment.
fn matrix_fences(name: &str) -> Option<(Option<&'static str>, Option<&'static str>)> {
    Some(match name {
        "matrix" | "smallmatrix" => (None, None),
        "pmatrix" => (Some("("), Some(")")),
        "bmatrix" => (Some("["), Some("]")),
        "Bmatrix" => (Some("{"), Some("}")),
        "vmatrix" => (Some("|"), Some("|")),
        "Vmatrix" => (Some("‖"), Some("‖")),
        _ => return None,
    })
}

/// The column format of an `array`: `l`, `c` and `r` columns, and `|` for a rule between two of
/// them or at an edge. Anything else (`p{…}`, `@{…}`, a double rule) would be set wrongly, so it
/// is refused.
fn column_format(spec: &str) -> Res<Columns> {
    let mut columns = Columns::default();
    for c in spec.chars() {
        match c {
            'l' | 'c' | 'r' => columns.align.push(c),
            '|' => {
                let at = columns.align.len();
                if columns.rules.contains(&at) {
                    return Err(format!(
                        "the `array` column format `{}` is not supported: a double rule `||` is not drawn, write one `|`",
                        spec.trim()
                    ));
                }
                columns.rules.push(at);
            }
            c if c.is_whitespace() => {}
            other => {
                return Err(format!(
                    "the `array` column format `{}` is not supported: `{other}` is not an `l`, `c` or `r` column or a `|` rule",
                    spec.trim()
                ));
            }
        }
    }
    Ok(columns)
}

fn show(c: char, name: &str) -> String {
    if c == '\\' {
        format!("\\{name}")
    } else {
        name.to_owned()
    }
}

/// The width of a spacing command in em.
fn space_width(name: &str) -> Option<f32> {
    Some(match name {
        "," | "thinspace" => 0.1667,
        ":" | "medspace" => 0.2222,
        ";" | "thickspace" => 0.2778,
        "!" | "negthinspace" => -0.1667,
        " " => 0.3333,
        "enspace" => 0.5,
        "quad" => 1.0,
        "qquad" => 2.0,
        _ => return None,
    })
}

/// The length of `\hspace{…}` in em: a number and one of TeX's units. A length outside a line's
/// own scale is refused, so a space can never push a formula off the page.
fn length_em(command: &str, raw: &str) -> Res<f32> {
    let text = raw.trim();
    match length_parts(text) {
        Some(em) if (-2.0..=20.0).contains(&em) => Ok(em),
        _ => Err(format!(
            "`\\{command}{{{}}}` is not a length this can set: write a number and a unit such as `2em` or `18mu`, between -2em and 20em",
            text.chars().take(24).collect::<String>()
        )),
    }
}

/// A TeX length (`2em`, `18mu`, `6pt`) in em, or `None` for anything else.
fn length_parts(text: &str) -> Option<f32> {
    let text = text.trim();
    let split = text
        .find(|c: char| c.is_ascii_alphabetic())
        .unwrap_or(text.len());
    let (number, unit) = text.split_at(split);
    let per_unit = match unit.trim() {
        "em" => 1.0,
        "ex" => 0.45,
        "mu" => 1.0 / 18.0,
        "pt" => 0.1,
        "px" => 0.0625,
        "mm" => 0.2845,
        "cm" => 2.845,
        "in" => 7.227,
        _ => return None,
    };
    let number = number.trim().parse::<f32>().ok()?;
    number.is_finite().then_some(number * per_unit)
}

/// A character that is no ASCII symbol: Unicode math signs keep their class, letters are
/// identifiers, anything else is an ordinary symbol.
fn classify(c: char) -> Atom {
    let text = c.to_string();
    if "±∓×÷⋅∗⋆∘∙∩∪∧∨⊕⊖⊗⊘⊙∖⊎⊓⊔−".contains(c) {
        Atom::plain(Class::Bin, mo(&text, "", 1.1))
    } else if "≤≥≠≈≡∼≃≅∝⊂⊆⊃⊇∈∉∋≪≫≺≻→←⇒⇐↔⇔↦∥⊥∣⊢⊨≍≐≜↑↓⇑⇓⟶⟵⟷⟹⟸⟺".contains(c)
    {
        Atom::plain(Class::Rel, mo(&text, "", 1.1))
    } else if "⟨⌈⌊".contains(c) {
        Atom::plain(Class::Open, open_delim(&text))
    } else if "⟩⌉⌋".contains(c) {
        Atom::plain(Class::Close, close_delim(&text))
    } else if "∑∏∐⋃⋂⋁⋀⨁⨂⨀⨄⨆".contains(c) {
        Atom::of(Class::Op, Kind::Limits, mo(&text, "", 1.2))
    } else if "∫∬∭∮".contains(c) {
        Atom::of(Class::Op, Kind::Side, mo(&text, "", 1.2))
    } else {
        Atom::plain(Class::Ord, mi(&text, false))
    }
}

/// A letter: an identifier in the current font. An uppercase Greek letter or a letter the
/// engine does not slant stays upright.
fn letter(c: char, font: Font) -> Res<Atom> {
    let s = form(c, font)?;
    let upright = font == Font::Normal
        || (c.is_alphabetic()
            && !c.is_ascii_alphabetic()
            && !('\u{3b1}'..='\u{3c9}').contains(&c)
            && font == Font::Auto);
    let text = s.to_string();
    let mut atom = Atom::plain(Class::Ord, mi(&text, upright));
    atom.word = Some(text);
    Ok(atom)
}

/// A braced group: one ordinary atom. A group of a lone comma or semicolon sets with no space
/// after it (`1{,}000`), as in TeX.
fn group(atoms: &[Atom]) -> Atom {
    if atoms.len() == 1
        && atoms[0].class == Class::Punct
        && let Some(glyph) = lone_operator(&atoms[0].ml.s)
    {
        return Atom::plain(Class::Ord, Ml::new(format!("<mi>{glyph}</mi>"), 0.4));
    }
    Atom::plain(Class::Ord, row_ml(atoms))
}

fn open_delim(glyph: &str) -> Ml {
    mo(glyph, " form=\"prefix\" stretchy=\"false\"", 0.4)
}

fn close_delim(glyph: &str) -> Ml {
    mo(glyph, " form=\"postfix\" stretchy=\"false\"", 0.4)
}

/// A bar that is an ordinary symbol: no space beside it, and the height of its text.
fn bar(glyph: &str) -> Ml {
    mo(glyph, " stretchy=\"false\" lspace=\"0\" rspace=\"0\"", 0.3)
}

/// A delimiter that grows to its neighbours (`\left`) or to a set size (`\big`).
fn stretchy(glyph: &str, form: &str, size: Option<&str>) -> Ml {
    let size = size.map_or(String::new(), |s| {
        format!(" minsize=\"{s}\" maxsize=\"{s}\"")
    });
    mo(
        glyph,
        &format!(" form=\"{form}\" fence=\"true\" stretchy=\"true\" symmetric=\"true\"{size}"),
        0.5,
    )
}

fn named_function(text: &str, limits: bool) -> Atom {
    if limits {
        // An `<mo>` carries `movablelimits`, so the limits go under it in display style only.
        let ml = mo(
            text,
            " movablelimits=\"true\" lspace=\"0\" rspace=\"0\"",
            chars_of(text) * 0.5,
        );
        Atom::of(Class::Op, Kind::Limits, ml)
    } else {
        let mut ml = mi(text, false);
        ml.w = chars_of(text) * 0.5;
        Atom::of(Class::Op, Kind::Function, ml)
    }
}

/// `\operatorname{name}`: the argument's letters and `\_` set as one upright word. A space
/// written inside the name stays in it (`arg\,min`).
fn operator_name(atoms: &[Atom], star: bool) -> Atom {
    let spaced: Option<String> = atoms
        .iter()
        .map(|atom| match (atom.word.as_deref(), atom.kind) {
            (Some(word), _) => Some(word.to_owned()),
            (None, Kind::Space { wide: false }) => Some("\u{2009}".to_owned()),
            (None, Kind::Space { wide: true }) => Some("\u{a0}".to_owned()),
            _ => None,
        })
        .collect();
    let named = spaced.filter(|text| text.chars().any(char::is_alphanumeric));
    match named.or_else(|| word_of(atoms)) {
        Some(text) if star => named_function(&text, true),
        Some(text) => named_function(&text, false),
        None => {
            let ml = row_ml(atoms);
            Atom::of(
                Class::Op,
                if star { Kind::Limits } else { Kind::Function },
                ml,
            )
        }
    }
}

/// The text of `atoms` when each is a letter, digit or `\_`, so they are one word.
fn word_of(atoms: &[Atom]) -> Option<String> {
    if atoms.is_empty() {
        return None;
    }
    let mut text = String::new();
    for atom in atoms {
        text.push_str(atom.word.as_deref()?);
    }
    Some(text)
}

/// A font command's result: one word when its argument is only letters and digits, else the
/// group of atoms already set in that font.
fn worded(atoms: &[Atom], upright: bool) -> Atom {
    match word_of(atoms) {
        Some(text) => {
            let numeric = text.chars().all(|c| c.is_ascii_digit() || c == '.');
            let ml = if numeric {
                mn(&text)
            } else {
                mi(&text, upright)
            };
            let mut atom = Atom::plain(Class::Ord, ml);
            atom.word = Some(text);
            atom
        }
        None => Atom::plain(Class::Ord, row_ml(atoms)),
    }
}

/// An accent over or under `base`.
fn accented(base: &Ml, glyph: &str, over: bool) -> Atom {
    let (tag, attr) = if over {
        ("mover", "accent")
    } else {
        ("munder", "accentunder")
    };
    let s = format!(
        "<{tag} {attr}=\"true\">{}<mo stretchy=\"true\">{}</mo></{tag}>",
        base.s,
        esc(glyph)
    );
    Atom::plain(Class::Ord, Ml::new(s, base.w))
}

/// The box the page draws a brace in: a .08em gap from its term and the mark's .14em turned ends
/// (`math-brace.css`).
const BRACE_STRIP: &str = "0.22em";

/// A brace that spans `base`; its label is the script after it.
///
/// Chromium assembles the font's stretchy brace only part of the way across a long term, with its
/// cusp off centre, so the page draws the mark instead: an empty strip as wide as the term, in
/// which `math-brace.css` draws a hairline with softly turned ends in the formula's soft ink. The
/// strip gets the term's width from a hidden copy of it, at least 1em, as TeX's narrowest brace.
/// It stands over or under that copy as an accent, which keeps it at the term's size and its gap
/// the same in every engine; the visible term follows a zero-width overlay holding the two, so it
/// is never an accent's base, where Firefox would draw its `i` and `j` without dots.
fn brace(base: &Ml, over: bool) -> Atom {
    let centred = |s: &str| {
        format!("<munder accentunder=\"true\">{s}<mspace width=\"1em\"></mspace></munder>")
    };
    let ghost = format!(
        "<mphantom>{}</mphantom>",
        centred(&without_brace_overlays(&base.s))
    );
    let (tag, accent, class, box_size) = if over {
        (
            "mover",
            "accent",
            "rv-math-obrace",
            format!("height=\"{BRACE_STRIP}\" depth=\"0\""),
        )
    } else {
        (
            "munder",
            "accentunder",
            "rv-math-ubrace",
            format!("height=\"0\" depth=\"{BRACE_STRIP}\""),
        )
    };
    let s = format!(
        "<mrow><mpadded class=\"rv-math-brace\" width=\"0\"><{tag} {accent}=\"true\">{ghost}<mpadded class=\"{class}\" {box_size}>{ghost}</mpadded></{tag}></mpadded>{}</mrow>",
        centred(&base.s)
    );
    Atom::of(
        Class::Ord,
        Kind::Brace { over },
        Ml::new(s, base.w.max(1.0)),
    )
}

/// `s` without the overlays that draw its braces (`brace`), which take no width: what a hidden
/// copy of a term needs, so braces nested inside each other copy each term once per level.
fn without_brace_overlays(s: &str) -> String {
    const OPEN: &str = "<mpadded class=\"rv-math-brace\"";
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find(OPEN) {
        out.push_str(&rest[..at]);
        // Skip to the `</mpadded>` that closes this overlay, past the ones nested inside it.
        let mut depth = 0usize;
        let mut cursor = at;
        loop {
            let tail = &rest[cursor..];
            let next_open = tail.find("<mpadded");
            let Some(close) = tail.find("</mpadded>") else {
                // Unbalanced markup is never produced; keep the rest as it is.
                out.push_str(&rest[at..]);
                return out;
            };
            match next_open {
                Some(open) if open < close => {
                    depth += 1;
                    cursor += open + "<mpadded".len();
                }
                _ => {
                    depth -= 1;
                    cursor += close + "</mpadded>".len();
                    if depth == 0 {
                        break;
                    }
                }
            }
        }
        rest = &rest[cursor..];
    }
    out.push_str(rest);
    out
}

/// The colours an author may name in a formula: the kinds of a callout (TYP-28). The page draws
/// each in the style's status colour, which holds the text floor on every surface, on paper and
/// in a dark style (STY-24, STY-25); `neutral` is the text's own ink.
const COLOURS: [&str; 4] = ["up", "down", "hold", "neutral"];
const COLOUR_NAMES: &str = "`up`, `down`, `hold` or `neutral`";

/// `inner` under `class`, which the page's CSS draws: a colour, or a smaller size.
fn classed(inner: &str, w: f32, class: &str) -> Ml {
    Ml::new(format!("<mrow class=\"{class}\">{inner}</mrow>"), w)
}

/// `\textcolor{name}{…}`: its argument in a colour. One atom stays the kind of atom it is, so a
/// coloured operator keeps its spacing and a coloured sum its limits.
fn coloured(atoms: &[Atom], class: &str) -> Atom {
    if let [one] = atoms {
        let mut atom = one.clone();
        atom.ml = classed(&one.ml.s, one.ml.w, class);
        atom.word = None;
        return atom;
    }
    let inner = children(atoms);
    Atom::plain(Class::Ord, classed(&inner.s, inner.w, class))
}

/// `\xrightarrow{over}` and its family: an arrow that grows to its labels, a relation. Firefox
/// and WebKit stretch the arrow; Chromium has no wide arrow in the font, so there a label wider
/// than the arrow overhangs it.
fn long_arrow(glyph: &str, over: &[Atom], under: Option<&[Atom]>) -> Atom {
    let pad = "<mspace width=\"0.5em\"></mspace>";
    let label = |atoms: &[Atom]| {
        let ml = children(atoms);
        Ml::new(format!("<mrow>{pad}{}{pad}</mrow>", ml.s), ml.w * 0.7 + 1.0)
    };
    let arrow = format!("<mo stretchy=\"true\">{glyph}</mo>");
    let over = label(over);
    let (s, w) = match under.filter(|atoms| !atoms.is_empty()) {
        Some(under) => {
            let under = label(under);
            (
                format!("<munderover>{arrow}{}{}</munderover>", under.s, over.s),
                over.w.max(under.w),
            )
        }
        None => (format!("<mover>{arrow}{}</mover>", over.s), over.w),
    };
    Atom::plain(Class::Rel, Ml::new(s, w.max(1.2) + 0.56))
}

/// `base` with its subscript and superscript.
fn scripted(mut atom: Atom, sub: Option<Ml>, sup: Option<Ml>) -> Atom {
    let (sub, sup) = (sub.map(own_row), sup.map(own_row));
    if sub.is_none() && sup.is_none() {
        return atom;
    }
    let script_width = sub
        .as_ref()
        .map_or(0.0, |m| m.w)
        .max(sup.as_ref().map_or(0.0, |m| m.w))
        * 0.7;
    let base = atom.ml.clone();
    let (s, w) = match atom.kind {
        Kind::Brace { over } => {
            let (first, second, outer, inner) = if over {
                (sup, sub, "mover", "munder")
            } else {
                (sub, sup, "munder", "mover")
            };
            // Each label is marked so the page can set it a little larger than script size. The
            // mark is on a row inside the script, since Firefox keeps a script itself at script
            // size whatever the page says.
            let label =
                |ml: &Ml| format!("<mrow><mrow class=\"rv-math-label\">{}</mrow></mrow>", ml.s);
            let mut s = base.s;
            let mut w = base.w;
            if let Some(first) = first {
                s = format!("<{outer}>{s}{}</{outer}>", label(&first));
                w = w.max(first.w * 0.7);
            }
            if let Some(other) = second {
                s = format!("<{inner}>{s}{}</{inner}>", label(&other));
                w = w.max(other.w * 0.7);
            }
            (s, w)
        }
        _ => {
            let forced = atom.limits == Some(true);
            let limits = match atom.kind {
                Kind::Limits => atom.limits != Some(false),
                Kind::Side => forced,
                _ => false,
            };
            let mut head = base.s;
            if forced && matches!(atom.kind, Kind::Limits | Kind::Side) {
                head = force_limits(&head);
            }
            let tag = match (limits, sub.is_some(), sup.is_some()) {
                (true, true, true) => "munderover",
                (true, true, false) => "munder",
                (true, false, true) => "mover",
                (false, true, true) => "msubsup",
                (false, true, false) => "msub",
                _ => "msup",
            };
            let mut s = format!("<{tag}>{head}");
            if let Some(m) = &sub {
                s.push_str(&m.s);
            }
            if let Some(m) = &sup {
                s.push_str(&m.s);
            }
            s.push_str(&format!("</{tag}>"));
            let w = if limits {
                base.w.max(script_width)
            } else {
                base.w + script_width
            };
            (s, w)
        }
    };
    atom.ml = Ml::new(s, w);
    atom.word = None;
    atom
}

/// An operator with `movablelimits` turned off, so its limits stand under and over it inline too.
fn force_limits(markup: &str) -> String {
    if markup.contains("movablelimits=\"true\"") {
        markup.replacen("movablelimits=\"true\"", "movablelimits=\"false\"", 1)
    } else {
        add_attr(markup, "movablelimits=\"false\"")
    }
}

// ---------------------------------------------------------------------------------------------
// Text
// ---------------------------------------------------------------------------------------------

/// The text of `\text{…}`: spaces kept as no-break spaces, TeX's text ligatures and escapes,
/// and any punctuation. Math inside the text is not set.
fn text_mode(raw: &str, font: Font) -> Res<String> {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some(e @ ('&' | '%' | '$' | '#' | '_' | '{' | '}')) => out.push(e),
                Some(',') => out.push('\u{2009}'),
                Some(' ' | ';' | ':') => out.push('\u{a0}'),
                Some('\\') => out.push('\u{a0}'),
                Some('-') => {}
                Some(other) => {
                    return Err(format!(
                        "`\\{other}` inside `\\text{{…}}` is not supported; end the text and write it as math"
                    ));
                }
                None => return Err("a `\\` ends the text".to_owned()),
            },
            '{' | '}' => {}
            '$' => {
                return Err(
                    "math inside `\\text{…}` is not supported; end the text and write the math outside it"
                        .to_owned(),
                );
            }
            '~' | ' ' | '\t' | '\n' | '\r' => out.push('\u{a0}'),
            '-' => {
                if chars.peek() == Some(&'-') {
                    chars.next();
                    if chars.peek() == Some(&'-') {
                        chars.next();
                        out.push('—');
                    } else {
                        out.push('–');
                    }
                } else {
                    out.push('-');
                }
            }
            '`' => {
                if chars.peek() == Some(&'`') {
                    chars.next();
                    out.push('“');
                } else {
                    out.push('‘');
                }
            }
            '\'' => {
                if chars.peek() == Some(&'\'') {
                    chars.next();
                    out.push('”');
                } else {
                    out.push('’');
                }
            }
            c => out.push(styled(c, font)),
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------
// Tables
// ---------------------------------------------------------------------------------------------

enum Layout {
    /// A matrix: centred cells, rows a line apart.
    Centered,
    /// `gathered`, and rows with no environment: centred lines of a derivation, set apart as
    /// `aligned` sets them.
    Lines,
    /// `\substack`: centred rows close together under an operator.
    Stack,
    /// `cases`: left-aligned cells.
    Cases,
    /// `aligned`: right-aligned, then left-aligned, columns in pairs.
    Aligned,
    /// `array`: the alignment of each column, and the rules between them.
    Columns(Columns),
    /// `bmatrix*` with `[l]` or `[r]`: that alignment in every column.
    Every(char),
}

/// The columns of an `array`.
#[derive(Default)]
struct Columns {
    /// `l`, `c` or `r` for each column.
    align: Vec<char>,
    /// The columns with a rule on their left; the number of columns stands for a rule after the
    /// last one.
    rules: Vec<usize>,
}

/// The rows of a table.
struct Rows {
    cells: Vec<Vec<Vec<Atom>>>,
    /// The rows with a rule above them (`\hline`); the number of rows stands for a rule below
    /// the last one.
    rules: Vec<usize>,
}

/// The strut that opens each row of a table, as TeX's `\strut` does: an unseen space of no
/// width with the height and depth of a line. Chromium and WebKit give a row the height of its
/// ink and Firefox the height of its font, so without it the same matrix has rows 1.1em apart in
/// one engine and 1.6em in another; with it a row of numbers is one line high in all three.
/// With the cells' own room above and below (`report.css`), the rows of a matrix stand 1.26em
/// apart, where TeX sets them 1.2em, and the lines of a derivation 1.5em.
///
/// A row of a matrix that holds a fraction opens with a strut as high as a fraction: the engines
/// measure a fraction differently too, and at their ink two fractions over each other in a
/// column almost touch.
fn strut(layout: &Layout, fraction: bool) -> (f32, f32) {
    match layout {
        Layout::Aligned | Layout::Lines | Layout::Cases => (0.8, 0.3),
        Layout::Stack => (0.72, 0.24),
        _ if fraction => (1.2, 0.7),
        _ => (0.78, 0.3),
    }
}

/// The room a note on a table's entry stands in, in em of the formula: between two rows, the
/// strut's own room below a row and above the next one already holds part of a note.
const NOTE_LANE: f32 = 0.8;
/// The room a note takes above a table's first row or below its last, inside its delimiters.
const NOTE_EDGE_ABOVE: f32 = 0.95;
const NOTE_EDGE_BELOW: f32 = 0.75;
/// A lane that holds a note under one row and a note over the next takes this much more.
const NOTE_SECOND: f32 = 0.9;
/// A note on a matrix nested in an entry, a row or a column that one note spans, stands this
/// much further out: the nested matrix's box reaches below its figures by its rows' strut.
const NOTE_NESTED: f32 = 0.35;

/// The notes of one entry outside the tables nested in it: whether one stands over the entry
/// and whether one stands under it. A note in a nested table stands in that table's own lanes.
fn entry_notes(s: &str) -> (bool, bool) {
    let outside = outside_tables(s);
    (
        outside.contains("rv-math-obrace"),
        outside.contains("rv-math-ubrace"),
    )
}

/// `s` without the tables nested in it.
fn outside_tables(s: &str) -> String {
    without_elements(s, "<mtable", "mtable")
}

/// `s` without every element that opens with `open`, a tag named `name`, and its contents.
fn without_elements(s: &str, open: &str, name: &str) -> String {
    let start = format!("<{name}");
    let end = format!("</{name}>");
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find(open) {
        out.push_str(&rest[..at]);
        let mut depth = 0usize;
        let mut cursor = at;
        loop {
            let tail = &rest[cursor..];
            let next_open = tail.find(&start);
            let Some(close) = tail.find(&end) else {
                out.push_str(&rest[at..]);
                return out;
            };
            match next_open {
                Some(o) if o < close => {
                    depth += 1;
                    cursor += o + start.len();
                }
                _ => {
                    depth -= 1;
                    cursor += close + end.len();
                    if depth == 0 {
                        break;
                    }
                }
            }
        }
        rest = &rest[cursor..];
    }
    out.push_str(rest);
    out
}

/// Whether an entry is no taller than a row of numbers: no fraction and no nested table of more
/// than one row in its term, marks and notes aside.
fn row_high(s: &str) -> bool {
    let term = without_elements(
        &without_brace_overlays(s),
        "<mrow class=\"rv-math-label\"",
        "mrow",
    );
    !term.contains("<mfrac") && term.matches("<mtr>").count() <= 1
}

/// An entry that carries a note, set so that its notes take no room in its row: it claims the
/// row's own height and depth (`table`), and its marks and notes stand in the room between the
/// rows. Each size is on a wrapper of its own: WebKit draws nothing inside an `mpadded` that
/// sets its width and its height, or no height and no depth.
fn noted_entry(s: &str, height: f32, depth: f32) -> String {
    format!(
        "<mpadded height=\"{}em\"><mpadded depth=\"{}em\">{s}</mpadded></mpadded>",
        trim(height),
        trim(depth)
    )
}

/// A table. MathML Core has no `columnalign` and no `rowlines`, so a cell's alignment and the
/// rules beside it are classes that the page's CSS draws (`report.css`).
fn table(rows: &Rows, layout: &Layout) -> Ml {
    let class = match layout {
        Layout::Cases => " class=\"rv-math-cases\"",
        Layout::Aligned => " class=\"rv-math-aligned\"",
        Layout::Lines => " class=\"rv-math-lines\"",
        Layout::Stack => " class=\"rv-math-stack\"",
        _ => "",
    };
    let mut s = format!("<mtable{class}>");
    let format = match layout {
        Layout::Columns(columns) => Some(columns),
        _ => None,
    };
    let widest = rows.cells.iter().map(Vec::len).max().unwrap_or(0);
    let columns = widest.max(format.map_or(0, |f| f.align.len()));
    // A rule runs the whole table, so a short row is filled with empty cells under one.
    let ruled = !rows.rules.is_empty() || format.is_some_and(|f| !f.rules.is_empty());
    let last_row = rows.cells.len().saturating_sub(1);
    let mut widths = vec![0.0f32; columns];
    let empty: Vec<Atom> = vec![];
    let sets: Vec<Vec<Ml>> = rows
        .cells
        .iter()
        .map(|row| {
            let cells = if ruled { columns } else { row.len().max(1) };
            (0..cells)
                .map(|j| children(row.get(j).unwrap_or(&empty)))
                .collect()
        })
        .collect();
    // Which rows carry a note over or under an entry. A table that carries one keeps every row
    // the same distance apart: each lane between two rows holds a note, the edges hold one when
    // the first row has one over it or the last one under it, and a lane with a note from each
    // side holds two.
    let entries: Vec<Vec<(bool, bool)>> = sets
        .iter()
        .map(|set| set.iter().map(|ml| entry_notes(&ml.s)).collect())
        .collect();
    let notes: Vec<(bool, bool)> = entries
        .iter()
        .map(|row| {
            row.iter().fold((false, false), |(over, under), (o, u)| {
                (over || *o, under || *u)
            })
        })
        .collect();
    let noted = notes.iter().any(|(over, under)| *over || *under);
    let further = if sets.iter().zip(&entries).any(|(set, row)| {
        set.iter()
            .zip(row)
            .any(|(ml, (over, under))| (*over || *under) && ml.s.contains("<mtable"))
    }) {
        NOTE_NESTED
    } else {
        0.0
    };
    for (i, set) in sets.iter().enumerate() {
        s.push_str("<mtr>");
        let fraction = set.iter().any(|ml| ml.s.contains("<mfrac"));
        let (mut height, mut depth) = strut(layout, fraction);
        if noted {
            let lane = (NOTE_LANE + further) / 2.0;
            height += if i == 0 {
                if notes[0].0 {
                    NOTE_EDGE_ABOVE + further
                } else {
                    0.0
                }
            } else {
                lane
            };
            depth += if i == last_row {
                if notes[i].1 {
                    NOTE_EDGE_BELOW + further
                } else {
                    0.0
                }
            } else if notes[i].1 && notes[i + 1].0 {
                lane + NOTE_SECOND
            } else {
                lane
            };
        }
        for (j, ml) in set.iter().enumerate() {
            widths[j] = widths[j].max(ml.w);
            let mut classes: Vec<&str> = vec![];
            let align = match layout {
                Layout::Columns(format) => format.align.get(j).copied(),
                Layout::Every(align) => Some(*align),
                _ => None,
            };
            match align {
                Some('l') => classes.push("rv-math-l"),
                Some('r') => classes.push("rv-math-r"),
                _ => {}
            }
            if let Some(format) = format {
                if format.rules.contains(&j) {
                    classes.push("rv-math-vl");
                }
                if j + 1 == columns && format.rules.contains(&columns) {
                    classes.push("rv-math-vr");
                }
            }
            if rows.rules.contains(&i) {
                classes.push("rv-math-ht");
            }
            if i == last_row && rows.rules.contains(&rows.cells.len()) {
                classes.push("rv-math-hb");
            }
            let cell_class = if classes.is_empty() {
                String::new()
            } else {
                format!(" class=\"{}\"", classes.join(" "))
            };
            let strut = if j == 0 {
                format!(
                    "<mspace width=\"0em\" height=\"{}em\" depth=\"{}em\"></mspace>",
                    trim(height),
                    trim(depth)
                )
            } else {
                String::new()
            };
            let (over, under) = entries[i][j];
            let entry = if (over || under) && row_high(&ml.s) {
                noted_entry(&ml.s, height, depth)
            } else {
                ml.s.clone()
            };
            s.push_str(&format!("<mtd{cell_class}>{strut}{entry}</mtd>"));
        }
        s.push_str("</mtr>");
    }
    s.push_str("</mtable>");
    let w = widths.iter().sum::<f32>() + 0.8 * columns as f32;
    Ml::new(s, w)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(tex: &str) -> String {
        to_mathml(tex, true).unwrap_or_else(|e| panic!("{tex}: {e}"))
    }

    #[test]
    fn text_keeps_its_spaces_and_punctuation() {
        let ml = ok(r"\text{sum over the ranking, (per query)!}");
        assert!(
            ml.contains(
                "<mtext>sum\u{a0}over\u{a0}the\u{a0}ranking,\u{a0}(per\u{a0}query)!</mtext>"
            ),
            "{ml}"
        );
    }

    #[test]
    fn a_named_variable_is_one_word() {
        let ml = ok(r"\mathit{average\_precision} + \operatorname{recall\_at\_k}");
        assert!(ml.contains("𝑎𝑣𝑒𝑟𝑎𝑔𝑒_𝑝𝑟𝑒𝑐𝑖𝑠𝑖𝑜𝑛"), "{ml}");
        assert!(ml.contains("<mi>recall_at_k</mi>"), "{ml}");
    }

    #[test]
    fn braces_span_their_argument_and_carry_the_label() {
        let ml = ok(r"\underbrace{a+b}_{\text{two terms}}");
        // A zero-width overlay holds the strip the page draws, over a hidden copy of the term;
        // the term follows, at least 1em wide, and the label is the outer script.
        assert!(
            ml.contains("display=\"block\"><munder><mrow><mpadded class=\"rv-math-brace\" width=\"0\"><munder accentunder=\"true\"><mphantom>"),
            "{ml}"
        );
        assert!(
            ml.contains("<mpadded class=\"rv-math-ubrace\" height=\"0\" depth=\"0.22em\"><mphantom><munder accentunder=\"true\"><mrow><mi>a</mi>"),
            "{ml}"
        );
        assert!(
            ml.contains("</mpadded><munder accentunder=\"true\"><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mspace width=\"1em\"></mspace></munder></mrow><mrow><mrow class=\"rv-math-label\"><mtext>two\u{a0}terms</mtext></mrow></mrow></munder>"),
            "{ml}"
        );
        // No glyph stretches, so no engine can draw it short.
        assert!(!ml.contains('\u{23DE}') && !ml.contains('\u{23DF}'));
    }

    #[test]
    fn a_nested_brace_copies_each_term_once_per_level() {
        let one = ok(r"\underbrace{x}_{a}");
        let two = ok(r"\underbrace{\underbrace{x}_{a}}_{b}");
        let three = ok(r"\underbrace{\underbrace{\underbrace{x}_{a}}_{b}}_{c}");
        // The hidden copies leave the inner overlays out, so the markup grows by about one
        // term's worth per level instead of doubling.
        assert_eq!(one.matches("rv-math-brace").count(), 1);
        assert_eq!(two.matches("rv-math-brace").count(), 2);
        assert_eq!(three.matches("rv-math-brace").count(), 3);
        assert!(
            three.len() < one.len() * 6,
            "{} then {}",
            one.len(),
            three.len()
        );
        let mut deep = String::from("x");
        for _ in 0..20 {
            deep = format!(r"\underbrace{{{deep}}}_{{y}}");
        }
        assert!(ok(&deep).len() < 2_000_000);
    }

    #[test]
    fn a_plain_parenthesis_does_not_grow() {
        let ml = ok(r"P(k) \left( \frac{a}{b} \right)");
        assert!(ml.contains("stretchy=\"false\">(</mo>"), "{ml}");
        assert!(ml.contains("fence=\"true\" stretchy=\"true\""), "{ml}");
    }

    #[test]
    fn a_minus_after_an_operator_is_a_sign() {
        let ml = ok(r"x = -1 + (-2)");
        assert_eq!(ml.matches("form=\"prefix\">−").count(), 2, "{ml}");
    }

    #[test]
    fn unsupported_tex_is_an_error_that_names_it() {
        for (tex, part) in [
            (r"\href{x}{y}", r"\href"),
            (r"\frac{1", "never closed"),
            (r"\begin{foo}x\end{foo}", "foo"),
            (r"a^1^2", "double superscript"),
            (r"\text{a $b$ c}", "math inside"),
        ] {
            let err = to_mathml(tex, true).unwrap_err();
            assert!(err.contains(part), "{tex}: {err}");
        }
    }

    #[test]
    fn a_comment_runs_to_the_end_of_its_line_and_hides_its_braces() {
        let with = ok("a + b % hide { this\n + c");
        assert_eq!(with, ok("a + b + c"));
        assert!(!with.contains("hide"), "{with}");
        // An escaped percent sign is a symbol, not a comment.
        assert!(ok(r"5\% + x").contains("%"));
    }

    #[test]
    fn a_long_formula_in_text_is_cut_after_its_relations_and_a_display_one_stays_whole() {
        let tex = r"\mathit{average\_precision} = \mathit{relevant\_items} + \mathit{retrieved\_items} - \mathit{ranked\_items}";
        let inline = to_mathml(tex, false).unwrap();
        assert!(inline.matches("<math ").count() > 1, "{inline}");
        assert!(inline.contains("<mo form=\"infix\">="), "{inline}");
        let display = ok(tex);
        assert_eq!(display.matches("<math ").count(), 1, "{display}");
        assert!(display.contains(" class=\"rv-math-w"), "{display}");
        assert_eq!(ok(r"x^2 + y^2 = z^2").matches("<math ").count(), 1);
    }
}

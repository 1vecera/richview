---
title: Footers
description: Every report ends with a small footer; a company can add a big one with its address, contacts and links, in one style file.
styles: [scientific]
---

A report ends the way a page does: with a footer that scrolls with it. Every report has a small one. A company that wants its reports to look official can ask for a big one: its name or logo, address, contact lines and its own sections of links, then the small line under them.

{{footer-comparison}}

## The small footer

Every report ends with one line on the text's measure, under a hairline: the owner on the left, when there is one, and "Made with RichView" on the right. It is part of the page. Nothing is fixed to the bottom of the window, and a reader sees how far they are by scrolling.

To put your own name there, with a link, write `footer` in the frontmatter:

```yaml frontmatter context=examples/first-report
title: Orders doubled
footer:
  name: Ada Marlow
  link: https://marlow.example/
```

To leave the RichView mark out, for example in a house style for client work, write `colophon: hide` in a style file. A name you set stays, so the line then carries only the name; with no name and no mark the report has no footer.

## The big footer

A big footer is a band after the report, edge to edge. Its first column is the company: the name, then the address and the contact lines. Next to it stand your own sections, each a heading and a list of links. Under them, past a hairline, stand your legal line on the left and the RichView mark on the right; on a phone the mark moves under the legal line, at the same left edge.

Write it in a style file, so every report in the house carries it:

```yaml style context=examples/company-style
preset: air
company:
  name: Larkfield Harbour Co.
  logo: logo.png
  logo-dark: logo-dark.png
footer:
  name: Larkfield Harbour Co.
  link: https://larkfield.example/
  address:
    - 4 Quayside Row
    - Larkfield LK1 9ZZ
  contact:
    - text: hello@larkfield.example
      link: mailto:hello@larkfield.example
    - text: +00 000 000 0000
      link: tel:+000000000000
  sections:
    - heading: Customers
      links:
        - text: Help centre
          link: https://larkfield.example/help
        - text: Track a parcel
          link: https://larkfield.example/track
    - heading: Legal
      links:
        - text: Terms
          link: https://larkfield.example/terms
        - text: Privacy
          link: https://larkfield.example/privacy
  legal: Larkfield Harbour Co. Ltd is registered in Exampleland, company no. 000000.
```

An address, contact lines or sections make the footer big. A style file can also say it in one word, `footer: big`, or keep a small footer despite the rest with `size: small`.

| Field | What it holds | Limit |
| --- | --- | --- |
| `name` | The owner's name, plain text. | 120 characters |
| `link` | Where the name leads. | An `http`, `https`, `mailto` or `tel` address |
| `size` | The word small or big, to choose a footer whatever else is set. | |
| `address` | Lines of plain text. | 6 lines |
| `contact` | Lines of text; give a line a `link` to make it a link. | 6 lines |
| `sections` | Your own sections: a `heading` and its `links`, each with `text` and a `link`. | 6 sections of 12 links |
| `legal` | One line under the columns. | 300 characters |

Everything is plain text: no HTML, CSS or script goes in. A link must be an absolute `http`, `https`, `mailto` or `tel` address without a password in it, and passes the same test as any link in your text. A link that fails is left out, its text stays and `richview check` names the field with `security.link`.

## Your company's logo

When the style gives the company a logo for the report's header, the big footer shows that logo where the name would stand, smaller than in the header, and keeps the name as its alternative text. With no logo it shows the name. A dark style uses `company.logo-dark` as the header does, and a light logo on a dark page stands on its own plate. The [styles guide](https://richview.ai/docs/styles) describes the logo files.

## Change it for one report

The same `footer` in a report's frontmatter replaces the style's footer field by field. A report can say another name, drop the sections by setting `size: small`, or add its own legal line, and keep everything else the house gave it:

```yaml frontmatter context=examples/first-report
title: Orders doubled
footer:
  legal: Figures are provisional until the audit closes.
```

A list replaces the style's list as a whole: a report that sets `contact` gives all of its contact lines.

## Where it stands, on screen and on paper

- The footer is the last thing in a report, and it holds in every built-in style, light or dark, from a phone to a wide screen. The band's text starts at the same left edge as the pinned header's, so a company's name stands under its name.
- On a phone the columns stack and everything shares one left edge, the mark under the legal line.
- Paper and PDF print the footer under the last block, without the band's fill, and keep it whole on one page.
- A report shown inside another page, such as an online editor preview, a published page or a docs page, has one footer: the page that wraps it keeps its own, and the report's is left out.

## The reading-progress bar is gone

Older reports drew a thin bar along the bottom of the window that showed how far the reader had scrolled. It is gone from every report, and the `progress` key in the frontmatter is now an error that says so. Remove the line; nothing else changes.

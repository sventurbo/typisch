//! Built-in project templates (all self-contained, no downloads needed).

use crate::i18n::Lang;

pub struct Template {
    pub name: &'static str,
    pub description: &'static str,
    pub category: &'static str,
    /// The English document; [`Template::document`] picks the interface language's version.
    pub source: &'static str,
}

impl Template {
    /// The document in the interface language.
    pub fn document(&self) -> &'static str {
        self.document_in(crate::i18n::lang())
    }

    pub fn document_in(&self, lang: Lang) -> &'static str {
        crate::i18n::template_source(lang, self.name).unwrap_or(self.source)
    }
}

/// The invoice in the interface language: the document in the check pictures.
pub fn invoice() -> &'static str {
    TEMPLATES.iter().find(|t| t.name == "Invoice").map_or("", Template::document)
}

pub const CATEGORIES: [&str; 11] = [
    "Book",
    "Cv",
    "Flyer",
    "Fun",
    "Integration",
    "Layout",
    "Office",
    "Paper",
    "Presentation",
    "Report",
    "Utility",
];

pub const SIGNATURE_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 70" width="240" height="70">
<path d="M8 48 C 20 10, 34 8, 30 40 S 44 62, 56 34 S 70 18, 74 44 C 78 58, 92 30, 100 36 C 108 42, 104 56, 118 46 C 130 36, 134 22, 146 40 C 152 50, 162 52, 172 38 C 180 28, 188 34, 196 42 C 206 52, 220 40, 232 30" fill="none" stroke="#1d2433" stroke-width="2.4" stroke-linecap="round"/>
<path d="M60 58 C 110 54, 170 52, 226 50" fill="none" stroke="#1d2433" stroke-width="1.4" stroke-linecap="round"/>
</svg>"##;

pub const TEMPLATES: &[Template] = &[
    Template {
        name: "Empty document",
        description: "An empty main.typ to start from scratch.",
        category: "Utility",
        source: "",
    },
    Template {
        name: "Invoice",
        description: "A simple invoice with items, total and bank details.",
        category: "Office",
        source: r##"// Invoice – an example project
#let invoice = (
  number: "2026-001",
  date: datetime(year: 2026, month: 11, day: 7),
  items: (
    (
      description: "Concept and design of the new brochure, including two rounds of revisions",
      price: 480,
    ),
    (
      description: "Typesetting and print preparation",
      price: 220.5,
    ),
  ),
)
// Sender
#let sender = (
  name: "Mara Example",
  street: "4 Linden Lane",
  postcode: "10115",
  city: "Berlin",
  tax-number: "12/345/67890",
)
// Recipient
#let recipient = (
  name: "Erika Sample",
  street: "1 Sample Avenue",
  postcode: "12345",
  city: "Sampletown",
)
// Bank details
#let bank = (
  holder: "Mara Example",
  name: "Example Bank",
  iban: "DE00 1234 5678 9012 3456 78",
  bic: "BEISDEXX",
)

#set page(paper: "a4", margin: (x: 2.4cm, top: 3.2cm, bottom: 2.5cm))
#set text(font: "Libertinus Serif", size: 11pt, lang: "en")
#show heading: set text(size: 16pt)

#let euro(x) = {
  let cents = int(calc.round(x * 100))
  let c = calc.rem(cents, 100)
  "€" + str(calc.quo(cents, 100)) + "." + (if c < 10 { "0" } else { "" }) + str(c)
}
#let total = invoice.items.map(i => i.price).sum()

#text(size: 9pt, smallcaps[*#sender.name* • #sender.street • #sender.postcode #sender.city])

#recipient.name \
#recipient.street \
#recipient.postcode #recipient.city

#v(3.5em)
#grid(
  columns: (1fr, auto),
  align: (left + bottom, right + bottom),
  heading[Invoice \##invoice.number],
  [#sender.city, *#invoice.date.display("[day padding:none] [month repr:long] [year]")*],
)

#table(
  columns: (auto, 1fr, auto),
  stroke: none,
  align: (right, left, right),
  table.hline(stroke: 0.6pt),
  [*No.*], [*Description*], [*Price*],
  table.hline(stroke: 0.4pt),
  ..invoice.items.enumerate().map(((i, item)) => ([#(i + 1).], item.description, euro(item.price))).flatten(),
  table.hline(stroke: 0.6pt),
)
#align(right)[Subtotal: #box(stroke: (bottom: 0.5pt), inset: (bottom: 3pt), euro(total))]
#v(0.6em)
#align(right)[*Total:* #box(stroke: (bottom: 0.8pt), inset: (bottom: 3pt), strong(euro(total)))]

#v(2em)
#text(size: 9.5pt)[
  Thank you for working with me. Please transfer the invoice amount in full
  to the account below within 14 days. No VAT is charged.
]

#v(1em)
Account holder: #bank.holder \
Bank: #bank.name \
IBAN: *#bank.iban* \
BIC: #bank.bic

Tax number: #sender.tax-number

Kind regards \
#image("signature.svg", width: 4.5cm) \
#sender.name
"##,
    },
    Template {
        name: "Letter",
        description: "A business letter with sender, address and subject line.",
        category: "Office",
        source: r##"#set page(paper: "a4", margin: (x: 2.5cm, y: 2.5cm))
#set text(font: "Libertinus Serif", size: 11pt, lang: "en")

#align(right)[
  *Max Sample* \
  12 Main Street \
  12345 Sampletown
]

#v(2em)
Example Ltd \
PO Box 100 \
54321 Exampleville

#v(2em)
#align(right)[Sampletown, #datetime.today().display("[day padding:none] [month repr:long] [year]")]

*Subject: Your inquiry*

Dear Sir or Madam,

Thank you for your message. The text of your letter goes here. Typst
breaks the lines automatically and sets clean paragraphs.

Yours faithfully

#v(2em)
Max Sample
"##,
    },
    Template {
        name: "CV",
        description: "A clean, single-column CV.",
        category: "Cv",
        source: r##"#set page(paper: "a4", margin: 2cm)
#set text(font: "Libertinus Serif", size: 10.5pt, lang: "en")
#show heading.where(level: 2): it => [
  #v(0.6em)
  #text(fill: rgb("#1f5aa6"), smallcaps(it.body))
  #v(-0.6em)
  #line(length: 100%, stroke: 0.5pt + rgb("#1f5aa6"))
]
#let entry(title, place, time, body) = [
  #grid(columns: (1fr, auto), [*#title*], [#time])
  #emph(place) \
  #body
]

#text(size: 22pt, fill: rgb("#1f5aa6"))[*Alex Example*] \
alex\@example.com • +49 123 456789 • Berlin

== Experience
#entry("Software engineer", "Example Inc., Berlin", "2022 – today")[
  - Developed a platform for documents
  - Led a team of four people
]
#entry("Working student", "Sample Ltd, Hamburg", "2019 – 2022")[
  - Automated tests
]

== Education
#entry("M.Sc. Computer Science", "University of Sampletown", "2017 – 2022")[]

== Skills
Rust, Python, Typst, databases, teamwork
"##,
    },
    Template {
        name: "Academic paper",
        description: "Two-column paper with title, abstract and sections.",
        category: "Paper",
        source: r##"#set page(paper: "a4", margin: (x: 1.8cm, y: 2cm), columns: 2)
#set text(font: "New Computer Modern", size: 10pt, lang: "en")
#set par(justify: true)
#set heading(numbering: "1.")

#place(top + center, float: true, scope: "parent")[
  #text(size: 17pt)[*An Example of a Paper*]
  #v(0.5em)
  Erika Sample #h(2em) Max Example \
  #text(size: 9pt)[University of Sampletown]
  #v(1em)
  #block(width: 85%)[#align(left)[*Abstract* — #lorem(50)]]
  #v(1em)
]

= Introduction
#lorem(80)

= Method
#lorem(60)
$ E = m c^2 $
#lorem(40)

= Results
#lorem(90)
"##,
    },
    Template {
        name: "Presentation",
        description: "16:9 slides with a large title.",
        category: "Presentation",
        source: r##"#set page(width: 25.4cm, height: 14.29cm, margin: 1.6cm, fill: rgb("#14213d"))
#set text(font: "New Computer Modern", size: 22pt, fill: white, lang: "en")
#let slide(title, body) = {
  pagebreak(weak: true)
  text(size: 30pt, fill: rgb("#fca311"))[*#title*]
  v(0.8em)
  body
}

#align(center + horizon)[
  #text(size: 40pt)[*My Talk*] \
  #text(size: 20pt)[A short subtitle]
]

#slide("Overview")[
  - First point
  - Second point
  - Third point
]

#slide("Formulas")[
  $ integral_0^1 x^2 dif x = 1/3 $
]
"##,
    },
    Template {
        name: "Report",
        description: "Report with title page, table of contents and chapters.",
        category: "Report",
        source: r##"#set page(paper: "a4", margin: 2.5cm, numbering: "1")
#set text(font: "Libertinus Serif", size: 11pt, lang: "en")
#set heading(numbering: "1.1")
#set par(justify: true)

#align(center + horizon)[
  #text(size: 26pt)[*Project Report*] \
  #v(0.5em)
  #text(size: 14pt)[Final report 2026]
]
#pagebreak()
#outline()
#pagebreak()

= Introduction
#lorem(120)

== Goals
#lorem(60)

= Implementation
#lorem(150)

= Conclusion
#lorem(80)
"##,
    },
    Template {
        name: "Checklist",
        description: "A checklist with boxes to tick off.",
        category: "Utility",
        source: r##"#set page(paper: "a5", margin: 1.5cm)
#set text(font: "DejaVu Sans Mono", size: 10pt)
#let item(what, status) = grid(
  columns: (auto, 1fr, auto),
  column-gutter: 4pt,
  what, box(width: 1fr, repeat[.]), status,
)

#align(center, block(stroke: 1pt, inset: 6pt, width: 100%)[*CHECKLIST*])
#align(center, block(stroke: 1pt, inset: 6pt, width: 100%)[BEFORE YOU LEAVE])

#item[Windows][CLOSED]
#item[Stove][OFF]
#item[Plants][WATERED]
#item[Keys][PACKED]
#item[Passport][PACKED]
"##,
    },
    Template {
        name: "Flyer",
        description: "A colorful flyer for events.",
        category: "Flyer",
        source: r##"#set page(paper: "a5", margin: 0pt, fill: gradient.linear(rgb("#0f766e"), rgb("#164e63"), angle: 90deg))
#set text(font: "New Computer Modern", fill: white, lang: "en")

#pad(2cm)[
  #text(size: 14pt)[SATURDAY · 14 MARCH]
  #v(1cm)
  #text(size: 44pt)[*Summer\ Party*]
  #v(1cm)
  #text(size: 13pt)[Music, food and good company in the courtyard of the old factory.]
  #v(1fr)
  #line(length: 100%, stroke: white)
  from 4 pm · free entry
]
"##,
    },
    Template {
        name: "Book",
        description: "A book with chapters and a running header.",
        category: "Book",
        source: r##"#set page(width: 13cm, height: 20cm, margin: (inside: 2cm, outside: 1.5cm, y: 2cm), numbering: "1")
#set text(font: "Libertinus Serif", size: 10.5pt, lang: "en")
#set par(justify: true, first-line-indent: 1em)
#show heading.where(level: 1): it => {
  pagebreak(weak: true)
  v(3cm)
  text(size: 20pt, it.body)
  v(1cm)
}

#align(center + horizon)[#text(size: 28pt)[*The Title*] \ #v(1em) A story]

= Chapter One
#lorem(200)

#lorem(150)

= Chapter Two
#lorem(220)
"##,
    },
    Template {
        name: "Formula collection",
        description: "Mathematical formulas, beautifully typeset.",
        category: "Fun",
        source: r##"#set page(paper: "a5", margin: 1.5cm)
#set text(font: "New Computer Modern", lang: "en")
#set heading(numbering: "1.")

= Calculus
$ f'(x) = lim_(h -> 0) (f(x + h) - f(x)) / h $
$ integral_a^b f(x) dif x = F(b) - F(a) $

= Series
$ sum_(k=1)^n k = (n(n+1)) / 2 $
$ e^x = sum_(n=0)^oo x^n / n! $

= Linear algebra
$ mat(a, b; c, d)^(-1) = 1 / (a d - b c) mat(d, -b; -c, a) $
"##,
    },
];

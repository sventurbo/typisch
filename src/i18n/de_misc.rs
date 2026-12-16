//! German translations for the language setting, the compiler and the templates.

/// English UI string → German text.
pub const DE: &[(&str, &str)] = &[
    ("Appearance", "Darstellung"),
    ("Language", "Sprache"),
    ("Like the system", "Wie das System"),
    (
        "The language of the interface. “Like the system” follows the language your system is set to.",
        "Die Sprache der Oberfläche. „Wie das System“ folgt der Sprache, die im System eingestellt ist.",
    ),
    ("Light/dark like the system", "Hell/Dunkel wie das System"),
    // Compiler
    ("unknown error", "unbekannter Fehler"),
    ("Internal compiler error: {panic}", "Interner Compilerfehler: {panic}"),
    (
        "An error in Typst or in a package, not in your document.",
        "Ein Fehler in Typst oder in einem Paket, nicht in deinem Dokument.",
    ),
    (
        "The document contains errors and cannot be exported.",
        "Das Dokument enthält Fehler und kann nicht exportiert werden.",
    ),
    // Template names
    ("Empty document", "Leeres Dokument"),
    ("Invoice", "Rechnung"),
    ("Letter", "Brief"),
    ("CV", "Lebenslauf"),
    ("Academic paper", "Wissenschaftlicher Artikel"),
    ("Presentation", "Präsentation"),
    ("Report", "Bericht"),
    ("Checklist", "Checkliste"),
    ("Book", "Buch"),
    ("Formula collection", "Formelsammlung"),
    // Template descriptions
    (
        "An empty main.typ to start from scratch.",
        "Eine leere main.typ, um bei null anzufangen.",
    ),
    (
        "A simple invoice with items, total and bank details.",
        "Eine schlichte Rechnung mit Posten, Summe und Bankverbindung.",
    ),
    (
        "A business letter with sender, address and subject line.",
        "Ein Geschäftsbrief mit Absender, Anschrift und Betreff.",
    ),
    ("A clean, single-column CV.", "Ein klarer, einspaltiger Lebenslauf."),
    (
        "Two-column paper with title, abstract and sections.",
        "Zweispaltiger Artikel mit Titel, Zusammenfassung und Abschnitten.",
    ),
    ("16:9 slides with a large title.", "Folien im 16:9-Format mit großem Titel."),
    (
        "Report with title page, table of contents and chapters.",
        "Bericht mit Titelseite, Inhaltsverzeichnis und Kapiteln.",
    ),
    ("A checklist with boxes to tick off.", "Eine Checkliste mit Kästchen zum Abhaken."),
    ("A colorful flyer for events.", "Ein farbiger Flyer für Veranstaltungen."),
    ("A book with chapters and a running header.", "Ein Buch mit Kapiteln und Kopfzeile."),
    (
        "Mathematical formulas, beautifully typeset.",
        "Mathematische Formeln, schön gesetzt.",
    ),
];

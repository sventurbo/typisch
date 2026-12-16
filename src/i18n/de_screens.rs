//! German translations for the start screen, the template picker and the settings (screens.rs, theme.rs, widgets.rs).

/// English UI string → German text.
pub const DE: &[(&str, &str)] = &[
    // Start screen
    ("Recent projects", "Letzte Projekte"),
    ("No projects yet", "Noch keine Projekte"),
    ("Open", "Öffnen"),
    ("Show in Finder", "Im Finder zeigen"),
    ("Show in file manager", "Im Dateimanager zeigen"),
    ("Remove from list", "Aus der Liste entfernen"),
    ("Typst editor with live preview", "Typst-Editor mit Live-Vorschau"),
    (
        "Opening a file opens its folder as the project.",
        "Beim Öffnen einer Datei wird ihr Ordner als Projekt geöffnet.",
    ),
    // Template picker
    ("Close (Esc)", "Schließen (Esc)"),
    ("Choose a template", "Template auswählen"),
    ("Search templates", "Templates suchen"),
    ("All", "Alle"),
    ("Create…", "Erstellen …"),
    ("Cancel", "Abbrechen"),
    ("No templates found", "Keine Templates gefunden"),
    // Settings: tabs
    ("General", "Allgemein"),
    ("Packages", "Pakete"),
    ("Accounts", "Konten"),
    // Settings: general
    (
        "Switches automatically between your light and your dark theme when the system does.",
        "Wechselt automatisch zwischen deinem hellen und deinem dunklen Theme, wenn das System umschaltet.",
    ),
    ("Interface size", "Oberflächengröße"),
    (
        "Makes the whole interface larger or smaller ({bigger} / {smaller}). The system's display scaling is already taken into account.",
        "Vergrößert oder verkleinert die ganze Oberfläche ({bigger} / {smaller}). Die Bildschirmskalierung des Systems wird schon berücksichtigt.",
    ),
    ("Live preview", "Live-Vorschau"),
    ("Editor position", "Editor-Position"),
    ("Left", "Links"),
    ("Right", "Rechts"),
    (
        "Which side of the window the editor is on – the live preview takes the other side.",
        "Auf welcher Seite des Fensters der Editor liegt – die Live-Vorschau nimmt die andere Seite ein.",
    ),
    ("Ripple on click", "Welle beim Klicken"),
    (
        "Sends a gentle ripple out from the point you click in the preview.",
        "Lässt eine sanfte Welle vom angeklickten Punkt in der Vorschau ausgehen.",
    ),
    ("Diagnostics", "Diagnose"),
    ("Ignore library warnings", "Bibliothekswarnungen ignorieren"),
    (
        "Hides warnings from imported packages (e.g. @preview/…). Warnings in your own files and all errors are still shown.",
        "Blendet Warnungen aus importierten Paketen aus (z. B. @preview/…). Warnungen in eigenen Dateien und alle Fehler werden weiterhin angezeigt.",
    ),
    ("Typst compiler", "Typst-Compiler"),
    ("Built in", "Integriert"),
    ("Selected", "Ausgewählt"),
    (
        "The built-in Typst compiler (version 0.15). It runs entirely on this computer.",
        "Der eingebaute Typst-Compiler (Version 0.15). Er läuft vollständig auf diesem Rechner.",
    ),
    ("Last run: {ms} ms", "Letzter Durchlauf: {ms} ms"),
    // Settings: editor
    ("Editor typography", "Editor-Typografie"),
    ("Font", "Schrift"),
    ("Size", "Größe"),
    (
        "#let answer = 42\n_Typst_ is *awesome*!",
        "#let answer = 42\n_Typst_ ist *großartig*!",
    ),
    ("Blinking cursor", "Blinkende Einfügemarke"),
    ("Line numbers", "Zeilennummern"),
    ("Show word count", "Wortanzahl anzeigen"),
    ("Relative line numbers", "Relative Zeilennummern"),
    ("Auto-close", "Automatisch schließen"),
    ("Close immediately", "Sofort schließen"),
    ("Only before whitespace", "Nur vor Leerraum"),
    ("Never", "Nie"),
    (
        "Brackets, quotation marks and $ are closed automatically as you type.",
        "Klammern, Anführungszeichen und $ werden beim Tippen automatisch geschlossen.",
    ),
    ("Suggestions while typing", "Vorschläge beim Tippen"),
    (
        "Functions, parameters, symbols and references, as in the Typst web app. Any time with {keys}.",
        "Funktionen, Parameter, Symbole und Verweise, wie in der Typst-Web-App. Mit {keys} jederzeit.",
    ),
    // Settings: packages
    ("Online packages", "Online-Pakete"),
    (
        "Downloaded automatically when you use #import \"@preview/…\". Download one in advance by its name:",
        "Werden automatisch geladen, wenn Sie #import \"@preview/…\" verwenden. Laden Sie eines vorab per Angabe:",
    ),
    ("Download", "Laden"),
    ("Downloading…", "Wird geladen …"),
    ("No packages downloaded yet", "Noch keine Pakete geladen"),
    ("Delete from the cache", "Aus dem Zwischenspeicher löschen"),
    ("Local packages", "Lokale Pakete"),
    (
        "Register a folder as a namespace. A folder containing my_lib/<version>/, registered as “private”, is imported as @private/my_lib:<version>. Removing it only forgets the link – your files stay untouched.",
        "Registrieren Sie einen Ordner als Namespace. Ein Ordner mit meine_lib/<version>/, registriert als „privat“, wird als @privat/meine_lib:<version> importiert. Beim Entfernen wird nur die Zuordnung vergessen – Ihre Dateien bleiben unangetastet.",
    ),
    ("Link folder…", "Ordner verknüpfen …"),
    ("No namespaces registered yet", "Noch keine Namespaces registriert"),
    ("Remove link", "Zuordnung entfernen"),
    ("No data folder found", "Kein Datenordner gefunden"),
    (
        "The namespace “{ns}” already is a real folder.",
        "Der Namespace „{ns}“ ist bereits ein echter Ordner.",
    ),
    (
        "Local packages are not supported on this system.",
        "Lokale Pakete werden auf diesem System nicht unterstützt.",
    ),
    // Widgets
    ("Clear", "Leeren"),
];

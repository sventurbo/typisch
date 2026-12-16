//! German translations for app.

/// English UI string → German text.
pub const DE: &[(&str, &str)] = &[
    ("Ctrl+", "Strg+"),
    ("Shift+", "Umschalt+"),
    ("Connected to Zotero as {name}.", "Mit Zotero verbunden als {name}."),
    (
        "Connected to Zotero as {name}. Files from the previous account's library can no longer be synced.",
        "Mit Zotero verbunden als {name}. Dateien aus der Bibliothek des vorigen Kontos lassen sich damit nicht mehr synchronisieren.",
    ),
    ("This file is not a text file.", "Diese Datei ist keine Textdatei."),
    ("Could not open {rel}: {e}", "Konnte {rel} nicht öffnen: {e}"),
    ("Choose a Location for the New Project", "Speicherort für das neue Projekt wählen"),
    ("Could not create the folder: {e}", "Ordner konnte nicht angelegt werden: {e}"),
    ("PDF saved: {p}", "PDF gespeichert: {p}"),
    ("Export failed: {e}", "Export fehlgeschlagen: {e}"),
    ("{s} was loaded.", "{s} wurde geladen."),
    ("Export the Current Document as PDF", "Das aktuelle Dokument als PDF exportieren"),
    ("Open Folder", "Ordner öffnen"),
    ("Open File", "Datei öffnen"),
    (
        "Typisch {VERSION} ({RELEASE_DATE}) – Typst editor with live preview (Typst 0.15)",
        "Typisch {VERSION} ({RELEASE_DATE}) – Typst-Editor mit Live-Vorschau (Typst 0.15)",
    ),
    ("This folder no longer exists.", "Dieser Ordner existiert nicht mehr."),
    ("Choose Template – Typisch", "Template auswählen – Typisch"),
    (
        "Drop a folder or .typ file here.",
        "Bitte einen Ordner oder eine .typ-Datei hierher ziehen.",
    ),
    // Saving, and files changed by another program (saving.rs)
    ("“{rel}” could not be saved: {e}", "„{rel}“ konnte nicht gespeichert werden: {e}"),
    (
        " Closing again quits Typisch without these changes.",
        " Noch einmal schließen beendet Typisch ohne diese Änderungen.",
    ),
    ("“{rel}” could not be reloaded.", "„{rel}“ ließ sich nicht neu laden."),
    ("Reload", "Neu laden"),
    ("Overwrite", "Überschreiben"),
    ("Create again", "Wieder anlegen"),
    (
        "“{rel}” was changed outside Typisch",
        "„{rel}“ wurde außerhalb von Typisch geändert",
    ),
    (
        "Another program changed the file while you were editing it here. “Reload” shows the file as it now is on disk and discards your unsaved changes. “Overwrite” saves your version and replaces the other program's change.",
        "Ein anderes Programm hat die Datei geändert, während du sie hier bearbeitet hast. „Neu laden“ zeigt die Datei, wie sie jetzt auf der Festplatte liegt, und verwirft deine ungespeicherten Änderungen. „Überschreiben“ speichert deinen Stand und ersetzt damit die Änderung des anderen Programms.",
    ),
    ("“{rel}” no longer exists", "„{rel}“ gibt es nicht mehr"),
    (
        "The file was deleted, renamed or moved while you were editing it here. “Create again” saves your version under the old name. “Close Tab” discards your unsaved changes.",
        "Die Datei wurde gelöscht, umbenannt oder verschoben, während du sie hier bearbeitet hast. „Wieder anlegen“ speichert deinen Stand unter dem alten Namen. „Tab schließen“ verwirft deine ungespeicherten Änderungen.",
    ),
];

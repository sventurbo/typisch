//! German translations for Zotero's error messages (zotero.rs).

/// English UI string → German text.
pub const DE: &[(&str, &str)] = &[
    (
        "Zotero denies access. The API key is invalid, was revoked or may not read this library.",
        "Zotero verweigert den Zugriff. Der API-Schlüssel ist ungültig, wurde widerrufen oder darf diese Bibliothek nicht lesen.",
    ),
    (
        "The library or collection was not found in Zotero (deleted or no longer accessible).",
        "Die Bibliothek oder Sammlung wurde in Zotero nicht gefunden (gelöscht oder kein Zugriff mehr).",
    ),
    (
        "Zotero is currently overloaded or under maintenance. Try again later.",
        "Zotero ist gerade überlastet oder wird gewartet. Später erneut versuchen.",
    ),
    ("Zotero answers with error {s}.", "Zotero antwortet mit Fehler {s}."),
    ("Could not connect to Zotero: {e}", "Keine Verbindung zu Zotero: {e}"),
    ("Unexpected answer from Zotero: {e}", "Unerwartete Antwort von Zotero: {e}"),
    ("Invalid characters in the request", "Ungültige Zeichen in der Anfrage"),
];

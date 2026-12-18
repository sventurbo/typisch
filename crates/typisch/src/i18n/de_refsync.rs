//! German translations for the Zotero sync and its settings (refsync.rs, refsync_ui.rs).

/// English UI string → German text.
pub const DE: &[(&str, &str)] = &[
    // Sync
    // The suggested name of a new synced file
    ("references.bib", "literatur.bib"),
    ("My Library", "Meine Bibliothek"),
    ("Zotero is not connected.", "Zotero ist nicht verbunden."),
    ("No configuration folder found", "Kein Konfigurationsordner gefunden"),
    (
        "No Zotero key stored. Please enter a key in the settings under “Accounts”.",
        "Kein Zotero-Schlüssel gespeichert. Bitte in den Einstellungen unter „Konten“ einen Schlüssel eintragen.",
    ),
    (
        "The Zotero key could not be read from the keychain: {e}",
        "Der Zotero-Schlüssel konnte nicht aus dem Schlüsselbund gelesen werden: {e}",
    ),
    (
        "The key can be replaced under Settings › Accounts.",
        "Unter Einstellungen › Konten lässt sich der Schlüssel ersetzen.",
    ),
    (
        "This key may read neither your library nor your groups. Please create a key with read access.",
        "Dieser Schlüssel darf weder deine Bibliothek noch deine Gruppen lesen. Bitte einen Schlüssel mit Lesezugriff erstellen.",
    ),
    (
        "Zotero does not know this API key. Please check that it was pasted completely.",
        "Zotero kennt diesen API-Schlüssel nicht. Bitte prüfen, ob er vollständig eingefügt wurde.",
    ),
    ("No read access with this key", "Kein Lesezugriff mit diesem Schlüssel"),
    (
        "% Synced automatically from Zotero by Typisch. Changes to this file will be overwritten.\n% Source: {source}\n",
        "% Automatisch aus Zotero synchronisiert von Typisch. Änderungen in dieser Datei werden überschrieben.\n% Quelle: {source}\n",
    ),
    ("% Syncing…", "% Wird gerade synchronisiert …"),
    ("Please enter a file name.", "Bitte einen Dateinamen eingeben."),
    (
        "Please enter a file name inside the project.",
        "Bitte einen Dateinamen innerhalb des Projekts angeben.",
    ),
    (
        "Hidden files and folders (starting with a dot) are not possible.",
        "Versteckte Dateien und Ordner (mit Punkt am Anfang) sind nicht möglich.",
    ),
    (
        "The key contains invalid characters. Please paste only the key from zotero.org.",
        "Der Schlüssel enthält ungültige Zeichen. Bitte nur den Schlüssel von zotero.org einfügen.",
    ),
    (
        "Zotero is not available in this session.",
        "Zotero ist in dieser Sitzung nicht verfügbar.",
    ),
    (
        "The key could not be deleted: {e}",
        "Der Schlüssel konnte nicht gelöscht werden: {e}",
    ),
    (
        "The key could not be saved: {e}",
        "Der Schlüssel konnte nicht gespeichert werden: {e}",
    ),
    ("Group {id}", "Gruppe {id}"),
    ("Please choose what to sync.", "Bitte auswählen, was synchronisiert werden soll."),
    (
        "“{rel}” already exists. Please choose a different name.",
        "„{rel}“ gibt es schon. Bitte einen anderen Namen wählen.",
    ),
    (
        "“{rel}” lies outside the project through a linked folder.",
        "„{rel}“ liegt über einen verknüpften Ordner außerhalb des Projekts.",
    ),
    (
        "The folder could not be created: {e}",
        "Der Ordner konnte nicht angelegt werden: {e}",
    ),
    ("The file could not be created: {e}", "Die Datei konnte nicht angelegt werden: {e}"),
    ("The path leads out of the project.", "Der Pfad führt aus dem Projekt hinaus."),
    (
        "The file could not be written: {e}",
        "Die Datei konnte nicht geschrieben werden: {e}",
    ),
    // Settings: accounts
    ("Connections to other services", "Verbindungen zu anderen Diensten"),
    ("Connected as {name}", "Verbunden als {name}"),
    ("Not connected", "Nicht verbunden"),
    (
        "Typisch reads the library and the groups of {name} ({username}) and uses them to keep bibliography files in your projects up to date. Create new files in the file list with “Sync from Zotero…”.",
        "Typisch liest die Bibliothek und die Gruppen von {name} ({username}) und hält damit Literaturdateien in deinen Projekten aktuell. Neue Dateien legst du in der Dateiliste über „Aus Zotero synchronisieren …“ an.",
    ),
    ("1 file is synced from Zotero.", "1 Datei wird aus Zotero synchronisiert."),
    ("{n} files are synced from Zotero.", "{n} Dateien werden aus Zotero synchronisiert."),
    ("Disconnect [Zotero]", "Verbindung trennen"),
    ("Don't replace", "Nicht ersetzen"),
    ("Replace key…", "Schlüssel ersetzen …"),
    ("Manage keys at Zotero…", "Schlüssel bei Zotero verwalten …"),
    (
        "A new key, for example when the old one was revoked. All synced files stay connected.",
        "Ein neuer Schlüssel, etwa wenn der alte widerrufen wurde. Alle synchronisierten Dateien bleiben verbunden.",
    ),
    (
        "Disconnecting deletes the key from this computer, and all synced bibliography files become normal text files that you can edit yourself.",
        "Beim Trennen wird der Schlüssel von diesem Rechner gelöscht, und alle synchronisierten Literaturdateien werden zu normalen Textdateien, die du selbst bearbeiten kannst.",
    ),
    ("Zotero was disconnected.", "Die Verbindung zu Zotero wurde getrennt."),
    (
        "Connect your Zotero account to bring bibliographies from your library, a collection or a group into your projects as a BibLaTeX file. Typisch then keeps them up to date automatically.",
        "Verbinde dein Zotero-Konto, um Literaturverzeichnisse aus deiner Bibliothek, einer Sammlung oder einer Gruppe als BibLaTeX-Datei in deine Projekte zu übernehmen. Typisch hält sie danach automatisch aktuell.",
    ),
    (
        "Create a key with read access at Zotero:",
        "Einen Schlüssel mit Lesezugriff bei Zotero erstellen:",
    ),
    ("Create key at Zotero…", "Schlüssel bei Zotero erstellen …"),
    (
        "The page opens in the browser with the permissions (read only) already set. Click “Save Key” at the bottom and copy the key that is shown.",
        "Die Seite öffnet sich im Browser, die Rechte (nur lesen) sind schon gesetzt. Unten auf „Save Key“ klicken und den angezeigten Schlüssel kopieren.",
    ),
    ("Paste the key here:", "Den Schlüssel hier einfügen:"),
    ("API key", "API-Schlüssel"),
    ("Checking with Zotero…", "Wird bei Zotero geprüft …"),
    (
        "The key is stored in the macOS keychain and only sent to api.zotero.org.",
        "Der Schlüssel wird im Schlüsselbund von macOS gespeichert und nur an api.zotero.org gesendet.",
    ),
    (
        "The key is stored in your configuration folder, readable only by you, and only sent to api.zotero.org.",
        "Der Schlüssel wird nur für dich lesbar in deinem Konfigurationsordner gespeichert und nur an api.zotero.org gesendet.",
    ),
    // Dialog: sync from Zotero
    ("Sync from Zotero", "Aus Zotero synchronisieren"),
    (
        "“{rel}” is synced from Zotero. Include it with #bibliography(\"{path}\").",
        "„{rel}“ wird aus Zotero synchronisiert. Einbinden mit #bibliography(\"{path}\").",
    ),
    ("File name", "Dateiname"),
    (
        "A BibLaTeX file in the project, read-only and kept up to date automatically. Include it with #bibliography(\"{shown}\").",
        "Eine BibLaTeX-Datei im Projekt, schreibgeschützt und automatisch aktuell. Einbinden mit #bibliography(\"{shown}\").",
    ),
    ("What should be synced?", "Was soll synchronisiert werden?"),
    ("Include entries from subcollections", "Einträge aus Unter-Sammlungen einbeziehen"),
    ("Create & sync", "Erstellen & synchronisieren"),
    ("Try again", "Erneut versuchen"),
    ("Loading libraries from Zotero…", "Bibliotheken werden von Zotero geladen …"),
    ("entire library", "ganze Bibliothek"),
    ("1 entry", "1 Eintrag"),
    ("{n} entries", "{n} Einträge"),
    // Banner of a synced file
    (
        "Zotero is not connected – the file is not being updated.",
        "Zotero ist nicht verbunden – die Datei wird nicht aktualisiert.",
    ),
    ("Syncing…", "Wird synchronisiert …"),
    ("Last synced {ago}", "Zuletzt synchronisiert {ago}"),
    ("Not synced yet", "Noch nicht synchronisiert"),
    ("Read-only · from Zotero: {source}", "Schreibgeschützt · aus Zotero: {source}"),
    (
        "This file is synced from Zotero ({source}) and cannot be edited here.\n{entries}. Stop syncing to edit it.",
        "Diese Datei wird aus Zotero synchronisiert ({source}) und kann hier nicht bearbeitet werden.\n{entries}. Zum Bearbeiten die Synchronisierung trennen.",
    ),
    (
        "Stop syncing – the file becomes a normal, editable file",
        "Synchronisierung trennen – die Datei wird zu einer normalen, bearbeitbaren Datei",
    ),
    ("Syncing right now", "Wird gerade synchronisiert"),
    ("Sync now", "Jetzt synchronisieren"),
    ("Connect…", "Verbinden …"),
    ("last {ago}", "zuletzt {ago}"),
    ("not synced yet", "noch nicht synchronisiert"),
    ("Synced from Zotero ({when})", "Aus Zotero synchronisiert ({when})"),
];

//! German translations for Git Sync's messages (git.rs).

/// English UI string → German text.
pub const DE: &[(&str, &str)] = &[
    // Errors
    (
        "Git is not available. Install the Xcode Command Line Tools (xcode-select --install).",
        "Git ist nicht verfügbar. Installiere die Xcode Command Line Tools (xcode-select --install).",
    ),
    ("Git is not installed.", "Git ist nicht installiert."),
    ("This folder is not a Git repository.", "Dieser Ordner ist kein Git-Repository."),
    (
        "The project is not connected to a repository.",
        "Das Projekt ist mit keinem Repository verbunden.",
    ),
    (
        "No branch is checked out (detached HEAD).",
        "Es ist kein Branch ausgecheckt (losgelöster HEAD).",
    ),
    (
        "The repository has an unfinished {op}. Finish it in the terminal first.",
        "Im Repository ist ein {op} nicht abgeschlossen. Schließe ihn zuerst im Terminal ab.",
    ),
    ("Sign-in required.", "Anmeldung erforderlich."),
    ("Sign-in to {host} required.", "Anmeldung bei {host} erforderlich."),
    ("Repository not found: {url}", "Repository nicht gefunden: {url}"),
    (
        "The repository has new changes. Pull them first, then push again.",
        "Im Repository gibt es neue Änderungen. Hole sie zuerst mit Pull und pushe dann erneut.",
    ),
    (
        "The branch “{branch}” contains a different history. Choose a new or empty branch – or clone the repository as a new project.",
        "Der Branch „{branch}“ enthält eine andere Versionsgeschichte. Wähle einen neuen oder leeren Branch – oder klone das Repository als neues Projekt.",
    ),
    (
        "These files exist here and in the repository with different content: {files}. Choose a new branch or clone the repository.",
        "Diese Dateien gibt es hier und im Repository mit unterschiedlichem Inhalt: {files}. Wähle einen neuen Branch oder klone das Repository.",
    ),
    (
        "The folder {path} already exists and is not empty.",
        "Der Ordner {path} existiert bereits und ist nicht leer.",
    ),
    ("Git took too long to respond.", "Git hat zu lange nicht geantwortet."),
    ("Please enter a repository address.", "Bitte eine Repository-Adresse angeben."),
    ("Internal error in Git Sync.", "Interner Fehler bei Git Sync."),
    ("Git could not be started: {e}", "Git ließ sich nicht starten: {e}"),
    (
        "The sign-in could not be passed to Git: {e}",
        "Die Anmeldung ließ sich nicht an Git übergeben: {e}",
    ),
    ("Git could not be run: {e}", "Git ließ sich nicht ausführen: {e}"),
    (
        "Git does not trust this folder because it belongs to another user. Allow it in the terminal with: git config --global --add safe.directory {path}",
        "Git vertraut diesem Ordner nicht, weil er einem anderen Benutzer gehört. Erlaube ihn im Terminal mit: git config --global --add safe.directory {path}",
    ),
    (
        "This branch does not exist in the repository.",
        "Diesen Branch gibt es im Repository nicht.",
    ),
    (
        "Could not connect to the Git server. Check your internet connection.",
        "Keine Verbindung zum Git-Server. Prüfe die Internetverbindung.",
    ),
    (
        "Could not connect to {host}. Check your internet connection.",
        "Keine Verbindung zu {host}. Prüfe die Internetverbindung.",
    ),
    ("Git stopped with error {code}.", "Git ist mit Fehler {code} abgebrochen."),
    ("Git was interrupted.", "Git wurde abgebrochen."),
    ("File error: {e}", "Dateifehler: {e}"),
    (
        "Git gave an unexpected answer (rev-parse).",
        "Git hat unerwartet geantwortet (rev-parse).",
    ),
    ("Git gave an unexpected answer: {text}", "Git hat unerwartet geantwortet: {text}"),
    (
        "This repository points to a different folder through core.worktree ({path}). Remove the setting in the terminal.",
        "Dieses Repository verweist über core.worktree auf einen anderen Ordner ({path}). Entferne die Einstellung im Terminal.",
    ),
    ("Git does not know “{rev}”.", "Git kennt „{rev}“ nicht."),
    (
        "The branch “{branch}” was deleted or renamed in the repository. Connect the project to the new branch in the terminal.",
        "Der Branch „{branch}“ wurde im Repository gelöscht oder umbenannt. Verbinde das Projekt im Terminal mit dem neuen Branch.",
    ),
    ("Name and email address are missing.", "Name und E-Mail-Adresse fehlen."),
    (
        "The branch “{local}” tracks “{remote}/{branch}”. A push would write to “{target}”. Rename the branch or reconnect it in the terminal.",
        "Der Branch „{local}“ verfolgt „{remote}/{branch}“. Ein Push würde nach „{target}“ schreiben. Benenne den Branch um oder verbinde ihn im Terminal neu.",
    ),
    ("Please enter a branch.", "Bitte einen Branch angeben."),
    ("Invalid destination folder: {path}", "Ungültiger Zielordner: {path}"),
    (
        "File and folder names collide between the folder and the repository: {files}. Rename them and try again.",
        "Datei- und Ordnernamen kollidieren zwischen Ordner und Repository: {files}. Benenne sie um und versuche es erneut.",
    ),
    (
        "The backup of the local changes could not be created.",
        "Die Sicherung der lokalen Änderungen ließ sich nicht anlegen.",
    ),
    (
        "The pull would overwrite these files: {files}. Move or delete them first.",
        "Der Pull würde diese Dateien überschreiben: {files}. Verschiebe oder lösche sie zuerst.",
    ),
    (
        "File and folder names collide ({path}). Rename one of them and try again.",
        "Datei- und Ordnernamen kollidieren ({path}). Benenne einen davon um und versuche es erneut.",
    ),
    (
        "The file {path} exists here only with different upper/lower case. Rename it and try again.",
        "Die Datei {path} gibt es hier nur in anderer Groß-/Kleinschreibung. Benenne sie um und versuche es erneut.",
    ),
    (
        "{error}\nYour local changes are backed up: git stash apply {name} (restoring: {restore})",
        "{error}\nDeine lokalen Änderungen sind gesichert: git stash apply {name} (Wiederherstellen: {restore})",
    ),
    (
        "\nYour local changes are backed up: git stash apply {name}",
        "\nDeine lokalen Änderungen sind gesichert: git stash apply {name}",
    ),
    (
        "An interrupted pull could not be restored: {e}{hint}",
        "Ein unterbrochener Pull ließ sich nicht wiederherstellen: {e}{hint}",
    ),
    (
        "The folder contains a damaged .git folder.",
        "Der Ordner enthält einen beschädigten .git-Ordner.",
    ),
    (
        "The project folder lies inside the Git repository {path}. Open that folder as the project or clone the repository as a new project.",
        "Der Projektordner liegt innerhalb des Git-Repositories {path}. Öffne diesen Ordner als Projekt oder klone das Repository als neues Projekt.",
    ),
    (
        "“{branch}” is not a valid branch name.",
        "„{branch}“ ist kein gültiger Branch-Name.",
    ),
    (
        "The branch “{wanted}” does not exist in the repository.",
        "Den Branch „{wanted}“ gibt es im Repository nicht.",
    ),
    // Reset
    (
        "The branch “{branch}” does not exist in the repository yet.",
        "Den Branch „{branch}“ gibt es im Repository noch nicht.",
    ),
    (
        "The branch has no commits here yet. Pull the changes first.",
        "Der Branch hat hier noch keine Commits. Hole die Änderungen zuerst mit Pull.",
    ),
    (
        "The repository has changes outside the project folder: {files}. Commit or discard them in the terminal first.",
        "Im Repository gibt es Änderungen außerhalb des Projektordners: {files}. Sichere oder verwirf sie zuerst im Terminal.",
    ),
    // Defaults and short ages
    ("Changes from Typisch", "Änderungen aus Typisch"),
    ("Project", "Projekt"),
    ("now", "jetzt"),
    ("{n} d", "{n} T"),
    ("{n} w", "{n} W"),
];

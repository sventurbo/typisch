//! Application state, project handling and the frame loop.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, TextStyle};

use crate::compiler::{self, Compiler, Diag, Job, OutlineItem, PageLink, Reply};
use crate::theme::Settings;
use crate::tr;
use crate::wake::Waker;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Welcome,
    Templates,
    Ide,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SideTab {
    Files,
    Search,
    Outline,
    Symbols,
    Problems,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    General,
    Editor,
    Packages,
    Accounts,
    Git,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SearchMode {
    Containing,
    WholeWord,
    StartsWith,
}

#[derive(Clone)]
pub struct FileEntry {
    pub rel: String,
    pub name: String,
    pub depth: usize,
    pub is_dir: bool,
}

pub struct Project {
    pub root: PathBuf,
    pub files: Vec<FileEntry>,
    pub collapsed: HashSet<String>,
    pub main_rel: String,
}

pub struct OpenDoc {
    pub rel: String,
    pub text: String,
    pub saved: String,
    pub edited_at: Option<Instant>,
    /// Cursor, selection and undo history of this tab while another tab is showing.
    pub state: Option<egui::text_edit::TextEditState>,
    /// The file on disk as it was last read or written here; a save compares against it, so
    /// that changes made by another program are noticed instead of overwritten.
    pub disk: Option<crate::files::Stamp>,
}

impl OpenDoc {
    /// A document just read from disk: nothing to save yet.
    pub fn new(rel: &str, text: String, disk: Option<crate::files::Stamp>) -> Self {
        Self {
            rel: rel.to_string(),
            saved: text.clone(),
            text,
            edited_at: None,
            state: None,
            disk,
        }
    }

    pub fn unsaved(&self) -> bool {
        self.text != self.saved
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuAction {
    NewFromTemplate,
    OpenFolder,
    OpenFile,
    Save,
    ExportPdf,
    SyncFromZotero,
    CloseProject,
    Settings,
    ToggleSidebar,
    TogglePreview,
    SearchProject,
    PreviewZoomIn,
    PreviewZoomOut,
    PreviewFit,
    UiBigger,
    UiSmaller,
    UiReset,
    Fullscreen,
    About,
    Quit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Bold,
    Italic,
    Underline,
    Formula,
    Complete,
    ShowProblems,
    Documentation,
    OpenRecent(usize),
    CloseTab,
    NextTab,
    PrevTab,
    GitClone,
    GitPull,
    GitPush,
    GitReset,
    GitSettings,
}

/// The app's version and release date (both set in Cargo.toml).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASE_DATE: &str = env!("TYPISCH_RELEASE_DATE");

/// The release date in the interface language ("December 2026" is "Dezember 2026" in German).
pub fn release_date() -> String {
    match RELEASE_DATE.split_once(' ') {
        Some((month, year)) => format!("{} {year}", crate::i18n::month(month)),
        None => RELEASE_DATE.to_string(),
    }
}

/// "Version 0.1.0 · November 2026"
pub fn version_line() -> String {
    format!("Version {VERSION} · {}", release_date())
}

/// Resize the window, never beyond what fits on the screen it is on.
pub fn resize_window(ctx: &egui::Context, want: egui::Vec2) {
    let monitor = ctx.input(|i| i.viewport().monitor_size);
    let size = match monitor {
        Some(m) if m.x > 100.0 && m.y > 100.0 => want.min(m * 0.92),
        _ => want,
    };
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
}

/// Shortcut text in the platform's own words ("Ctrl+S" on Linux, "⌘S" on macOS).
pub fn shortcut_label(s: &str) -> String {
    if s.is_empty() {
        return String::new();
    }
    if cfg!(target_os = "macos") {
        s.replace("Mod+Shift+", "⇧⌘").replace("Mod+", "⌘")
    } else {
        s.replace("Mod+", tr!("Ctrl+")).replace("Shift+", tr!("Shift+"))
    }
}

/// Background threads wake the window: it redraws and reads their replies.
pub fn waker(ctx: &egui::Context) -> Waker {
    let ctx = ctx.clone();
    Waker::new(move || ctx.request_repaint())
}

fn color_image(image: compiler::Image) -> egui::ColorImage {
    egui::ColorImage::from_rgba_premultiplied(image.size, &image.rgba)
}

/// One page of the preview. Pixels are only kept for pages near the visible area.
pub struct PreviewPage {
    pub size_pt: egui::Vec2,
    pub hash: u128,
    /// Clickable links on this page, in points.
    pub links: Vec<PageLink>,
    /// The texture currently shown, with the content fingerprint and scale it was rendered at.
    pub tex: Option<(egui::TextureHandle, u128, f32)>,
    /// A render already asked for: (hash, scale).
    pub pending: Option<(u128, f32)>,
}

/// A place in the preview the reader left by following a link, so they can jump back to it.
#[derive(Clone, Copy)]
pub struct PreviewSpot {
    /// Scroll target: page (1-based) and offset from its top, in points.
    pub page: usize,
    pub y_pt: f32,
    /// The page shown as current at that moment, for the button label.
    pub shown: usize,
}

pub struct SearchHit {
    pub rel: String,
    pub line: usize,
    pub text: String,
    pub start: usize,
    pub len: usize,
}

pub struct App {
    pub settings: Settings,
    pub screen: Screen,
    pub compiler: Compiler,
    pub project: Option<Project>,
    /// The file in the active editor tab.
    pub doc: Option<OpenDoc>,
    /// The other open tabs (kept in memory; saved, unless saving them failed).
    pub tabs: Vec<OpenDoc>,
    /// All open tabs, left to right (relative paths).
    pub tab_order: Vec<String>,
    /// Which tab the editor widget currently shows (to swap cursor and undo state).
    pub editor_shown_rel: Option<String>,

    // Preview state
    pub pages: Vec<PreviewPage>,
    pub diags: Vec<Diag>,
    pub outline: Vec<OutlineItem>,
    pub words: usize,
    pub compile_tag: u64,
    pub compiled_tag: u64,
    pub compile_due: Option<Instant>,
    pub compiling: bool,
    pub last_compile_ms: u128,
    pub zoom: f32,
    pub fit_width: bool,
    pub preview_visible: bool,
    pub preview_scroll_to: Option<(usize, f32)>,
    /// Where followed links were clicked, newest last; the back button returns there.
    pub preview_back: Vec<PreviewSpot>,
    pub preview_page_now: usize,
    pub ripple: Option<(egui::Pos2, Instant)>,

    // Sidebar
    pub side_tab: SideTab,
    pub search_query: String,
    pub search_mode: SearchMode,
    pub search_hits: Vec<SearchHit>,
    pub search_for: String,
    pub symbol_query: String,
    pub symbol_draw: bool,
    pub strokes: Vec<Vec<egui::Pos2>>,

    // Editor
    pub jump_to: Option<(usize, usize)>,
    pub row_y: Vec<f32>,
    pub cursor_line: usize,
    pub pending_op: Option<crate::ide::EditOp>,
    /// Suggestions while typing and the fields of an inserted snippet.
    pub complete: crate::complete_ui::Completion,
    pub two_pages: bool,

    // Screens
    pub settings_open: bool,
    /// Where the settings window opens (centred over the main window), fixed while it is open.
    pub settings_pos: Option<egui::Pos2>,
    pub settings_tab: SettingsTab,
    pub template_category: Option<&'static str>,
    pub template_query: String,
    pub template_selected: usize,
    pub thumbs: HashMap<String, egui::TextureHandle>,
    pub thumbs_requested: bool,
    pub pkg_spec: String,
    pub pkg_message: Option<(bool, String)>,
    pub namespace_input: String,
    pub toast: Option<(String, Instant, bool)>,
    /// A file that another program changed while it had unsaved changes here: the open question
    /// what to keep (see saving.rs).
    pub save_conflict: Option<crate::saving::SaveConflict>,
    /// The tab whose question was put off ("Cancel"): autosave leaves it alone until then.
    pub conflict_postponed: Option<String>,
    /// Closing the window was held back once because a file could not be saved.
    pub close_warned: bool,
    pub window_title: String,
    pub size_checked: bool,
    /// The system menu bar (macOS); elsewhere the menu bar is drawn in the window.
    pub native_menu: Option<crate::menu::NativeMenu>,
    /// Text-editing commands from a menu, applied at the start of the next frame.
    pub pending_edit: Option<MenuAction>,
    /// Zotero account and the project files kept in sync with it.
    pub refsync: crate::refsync::RefSync,
    /// The settings window (its own window on macOS) has the keyboard.
    pub settings_focused: bool,
    /// A menu edit (paste, copy …) for the settings window, delivered when it is drawn.
    pub settings_edit: Option<egui::Event>,
    /// Git Sync: status, Pull/Push and their dialogs.
    pub git: crate::gitui::GitUi,

    // Screenshot mode
    pub screenshot: Option<PathBuf>,
    pub frames: u32,
    pub shot_requested: bool,
    pub started: Instant,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, screenshot: Option<PathBuf>, open: Option<PathBuf>) -> Self {
        install_fonts(&cc.egui_ctx);
        egui_extras_style(&cc.egui_ctx);
        let compiler = Compiler::spawn(waker(&cc.egui_ctx));
        let settings = if screenshot.is_some() {
            // Screenshots always use the same, fixed look.
            Settings {
                follow_system: false,
                ..Settings::default()
            }
        } else {
            Settings::load()
        };
        // Screenshots keep the fixed English look unless TYPISCH_LANG asks for another language;
        // otherwise the language is chosen at startup already.
        if screenshot.is_some() {
            crate::i18n::set(crate::i18n::env_lang().unwrap_or(crate::i18n::Lang::En));
        }
        // Desktop-app behaviour: Ctrl/Cmd +/- zoom the preview, not the whole interface.
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
        // TYPISCH_WINDOW_MENU shows the in-window menu bar (as on Linux) for testing.
        let native_menu = if std::env::var("TYPISCH_WINDOW_MENU").is_ok() {
            None
        } else {
            crate::menu::NativeMenu::install(&cc.egui_ctx)
        };
        // The check picture never touches the network, the Keychain or saved sync state.
        let refsync = if screenshot.is_some() {
            crate::refsync::RefSync::offline()
        } else {
            crate::refsync::RefSync::new(&cc.egui_ctx)
        };
        let mut app = Self::with_parts(settings, compiler, native_menu, refsync, screenshot.clone());

        if let (Some(_), Some(p)) = (&screenshot, &open) {
            app.open_path(p, &cc.egui_ctx);
        } else if screenshot.is_some() {
            let dir = std::env::temp_dir().join("typisch-demo").join(tr!("Invoice"));
            let _ = std::fs::remove_dir_all(&dir);
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(dir.join("main.typ"), crate::templates::invoice());
            let _ = std::fs::write(dir.join("signature.svg"), crate::templates::SIGNATURE_SVG);
            app.open_path(&dir.join("main.typ"), &cc.egui_ctx);
            // Optional view for testing other parts of the window in screenshot mode.
            match std::env::var("TYPISCH_SHOT_VIEW").unwrap_or_default().as_str() {
                "welcome" => app.screen = Screen::Welcome,
                "templates" => app.screen = Screen::Templates,
                "settings" => app.settings_open = true,
                "settings-editor" => {
                    app.settings_open = true;
                    app.settings_tab = SettingsTab::Editor;
                }
                "settings-packages" => {
                    app.settings_open = true;
                    app.settings_tab = SettingsTab::Packages;
                }
                "settings-accounts" => {
                    app.settings_open = true;
                    app.settings_tab = SettingsTab::Accounts;
                }
                v if v.starts_with("zotero-") => app.demo_reference_sync(v, &cc.egui_ctx),
                "search" => {
                    app.side_tab = SideTab::Search;
                    app.search_query = tr!("Invoice").to_lowercase();
                }
                "outline" => app.side_tab = SideTab::Outline,
                v if v.starts_with("theme-") => {
                    // theme-<n>[-settings|-welcome|-templates|-search|-git…]
                    let mut parts = v.splitn(3, '-').skip(1);
                    if let Some(n) = parts.next().and_then(|n| n.parse::<usize>().ok()) {
                        app.settings.choose_theme(n);
                    }
                    match parts.next() {
                        Some("settings") => {
                            app.settings_open = true;
                            app.settings_tab = SettingsTab::Editor;
                        }
                        Some("welcome") => app.screen = Screen::Welcome,
                        Some("templates") => app.screen = Screen::Templates,
                        Some("search") => {
                            app.side_tab = SideTab::Search;
                            app.search_query = tr!("Invoice").to_lowercase();
                        }
                        Some(git_view) => {
                            crate::gitui::demo(&mut app, git_view);
                        }
                        _ => {}
                    }
                }
                "symbols" => app.side_tab = SideTab::Symbols,
                v if v.starts_with("complete") => crate::complete_ui::demo(&mut app, v),
                "problems" => {
                    app.side_tab = SideTab::Problems;
                    if let Some(d) = app.doc.as_mut() {
                        d.text = d.text.replacen("\"2026-001\",", "\"2026-001\"", 1);
                    }
                }
                // git, git-pull, git-push, … (made-up Git Sync state; git itself never runs here).
                v => {
                    crate::gitui::demo(&mut app, v);
                }
            }
        } else if let Some(p) = open {
            app.open_path(&p, &cc.egui_ctx);
        } else {
            crate::app::resize_window(&cc.egui_ctx, egui::vec2(820.0, 500.0));
        }
        app
    }

    /// Every field at its starting value: no project, the welcome screen.
    fn with_parts(
        settings: Settings,
        compiler: Compiler,
        native_menu: Option<crate::menu::NativeMenu>,
        refsync: crate::refsync::RefSync,
        screenshot: Option<PathBuf>,
    ) -> Self {
        Self {
            settings,
            screen: Screen::Welcome,
            compiler,
            project: None,
            doc: None,
            tabs: Vec::new(),
            tab_order: Vec::new(),
            editor_shown_rel: None,
            pages: Vec::new(),
            diags: Vec::new(),
            outline: Vec::new(),
            words: 0,
            compile_tag: 0,
            compiled_tag: 0,
            compile_due: None,
            compiling: false,
            last_compile_ms: 0,
            zoom: 1.16,
            fit_width: true,
            preview_visible: true,
            preview_scroll_to: None,
            preview_back: Vec::new(),
            preview_page_now: 1,
            ripple: None,
            side_tab: SideTab::Files,
            search_query: String::new(),
            search_mode: SearchMode::Containing,
            search_hits: Vec::new(),
            search_for: String::new(),
            symbol_query: String::new(),
            symbol_draw: false,
            strokes: Vec::new(),
            jump_to: None,
            row_y: Vec::new(),
            cursor_line: 0,
            pending_op: None,
            complete: Default::default(),
            two_pages: false,
            settings_open: false,
            settings_pos: None,
            settings_tab: SettingsTab::General,
            template_category: None,
            template_query: String::new(),
            template_selected: 0,
            thumbs: HashMap::new(),
            thumbs_requested: false,
            pkg_spec: String::new(),
            pkg_message: None,
            namespace_input: String::new(),
            toast: None,
            save_conflict: None,
            conflict_postponed: None,
            close_warned: false,
            window_title: String::new(),
            size_checked: false,
            native_menu,
            pending_edit: None,
            refsync,
            settings_focused: false,
            settings_edit: None,
            git: crate::gitui::GitUi::new(screenshot.is_some()),
            screenshot,
            frames: 0,
            shot_requested: false,
            started: Instant::now(),
        }
    }

    /// An app for the end-to-end tests: like [`App::new`] without eframe (no menu bar, no
    /// check picture, default settings that are never written to disk).
    #[cfg(test)]
    pub fn for_tests(ctx: &egui::Context) -> Self {
        install_fonts(ctx);
        egui_extras_style(ctx);
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        Self::with_parts(
            Settings::default(),
            Compiler::spawn(waker(ctx)),
            None,
            crate::refsync::RefSync::offline(),
            None,
        )
    }

    pub fn toast(&mut self, msg: impl Into<String>, ok: bool) {
        self.toast = Some((msg.into(), Instant::now(), ok));
    }

    // ---------------------------------------------------------------- projects

    pub fn open_path(&mut self, path: &Path, ctx: &egui::Context) {
        let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        if path.is_dir() {
            self.open_project(path, None, ctx);
        } else if let Some(dir) = path.parent() {
            let rel = path.file_name().map(|n| n.to_string_lossy().to_string());
            self.open_project(dir.to_path_buf(), rel, ctx);
        }
    }

    pub fn open_project(&mut self, root: PathBuf, file: Option<String>, ctx: &egui::Context) {
        // One spelling per folder, so per-project state (such as synced files) is found again.
        let root = root.canonicalize().unwrap_or(root);
        // The open tabs are dropped below: stay in this project while one of them is unsaved.
        if !self.save_all() {
            return;
        }
        self.refsync.dialog = None;
        self.complete.forget();
        let files = scan_files(&root);
        let main_rel = if let Some(f) = file.as_ref().filter(|f| f.ends_with(".typ")) {
            f.clone()
        } else if files.iter().any(|f| f.rel == "main.typ") {
            "main.typ".to_string()
        } else if let Some(f) = files.iter().find(|f| !f.is_dir && f.rel.ends_with(".typ")) {
            f.rel.clone()
        } else {
            let _ = std::fs::write(root.join("main.typ"), "");
            "main.typ".to_string()
        };
        let files = scan_files(&root);
        self.project = Some(Project {
            root: root.clone(),
            files,
            collapsed: HashSet::new(),
            main_rel: main_rel.clone(),
        });
        self.pages.clear();
        self.preview_back.clear();
        self.diags.clear();
        self.outline.clear();
        self.search_hits.clear();
        self.doc = None;
        self.tabs.clear();
        self.tab_order.clear();
        self.editor_shown_rel = None;
        self.conflict_postponed = None;
        self.open_file(&file.unwrap_or(main_rel));
        self.settings.add_recent(root);
        if self.screenshot.is_none() {
            self.settings.save();
        }
        if self.screen != Screen::Ide && self.screenshot.is_none() {
            crate::app::resize_window(ctx, self.ide_size());
        }
        self.screen = Screen::Ide;
        self.schedule_compile(Duration::ZERO);
    }

    pub fn close_project(&mut self, ctx: &egui::Context) {
        if !self.save_all() {
            return;
        }
        self.complete.forget();
        self.refsync.dialog = None;
        self.project = None;
        self.doc = None;
        self.tabs.clear();
        self.tab_order.clear();
        self.conflict_postponed = None;
        self.pages.clear();
        self.preview_back.clear();
        self.screen = Screen::Welcome;
        crate::app::resize_window(ctx, egui::vec2(820.0, 500.0));
    }

    pub fn refresh_files(&mut self) {
        if let Some(p) = self.project.as_mut() {
            p.files = scan_files(&p.root);
            // Synced files deleted or renamed outside Typisch are ordinary files from now on.
            self.refsync.prune(&p.root);
        }
    }

    /// Whether a file of the open project is kept in sync with Zotero (and so read-only).
    pub fn is_synced(&self, rel: &str) -> bool {
        self.project.as_ref().map(|p| self.refsync.is_synced(&p.root, rel)).unwrap_or(false)
    }

    /// "Sync from Zotero…"
    pub fn open_zotero_dialog(&mut self) {
        if let Some(root) = self.project.as_ref().map(|p| p.root.clone()) {
            self.refsync.open_dialog(&root);
        }
    }

    /// Takes in finished syncs: open tabs show the new content, and the preview is rebuilt.
    fn poll_refsync(&mut self, ctx: &egui::Context) {
        for event in self.refsync.poll() {
            match event {
                crate::refsync::Event::Written((root, rel)) => {
                    if self.project.as_ref().map(|p| p.root == root).unwrap_or(false) {
                        self.reload_from_disk(&rel, ctx);
                        self.schedule_compile(Duration::ZERO);
                    }
                }
                crate::refsync::Event::Failed((_, rel), msg) => self.toast(format!("{rel}: {msg}"), false),
                crate::refsync::Event::Connected(name, false) => self.toast(tr!("Connected to Zotero as {name}.", name: name), true),
                crate::refsync::Event::Connected(name, true) => self.toast(
                    tr!("Connected to Zotero as {name}. Files from the previous account's library can no longer be synced.", name: name),
                    true,
                ),
            }
        }
        let root = if self.screen == Screen::Ide {
            self.project.as_ref().map(|p| p.root.clone())
        } else {
            None
        };
        if let Some(wait) = self.refsync.tick(root.as_deref()) {
            ctx.request_repaint_after(wait.max(Duration::from_millis(200)));
        }
    }

    /// Replaces the text of open tabs showing `rel` with what is on disk now: a synced file that
    /// was updated (such tabs are read-only, so nothing typed is lost), or a file changed by
    /// another program that the user chose to load again. False when it cannot be read as text.
    pub fn reload_from_disk(&mut self, rel: &str, ctx: &egui::Context) -> bool {
        let Some(p) = self.project.as_ref() else { return false };
        let path = p.root.join(rel);
        let Ok(text) = std::fs::read_to_string(&path) else {
            return false;
        };
        let disk = crate::files::Stamp::of(&path).ok();
        let chars = text.chars().count();
        let clamp = |state: &mut egui::text_edit::TextEditState| {
            if let Some(r) = state.cursor.char_range() {
                let fix = |c: egui::text::CCursor| egui::text::CCursor::new(c.index.min(egui::text::CharIndex(chars)));
                state
                    .cursor
                    .set_char_range(Some(egui::text::CCursorRange::two(fix(r.secondary), fix(r.primary))));
            }
        };
        if let Some(d) = self.doc.as_mut().filter(|d| d.rel == rel) {
            d.text = text.clone();
            d.saved = text.clone();
            d.edited_at = None;
            d.disk = disk;
            if let Some(mut state) = egui::TextEdit::load_state(ctx, crate::ide::editor_id()) {
                clamp(&mut state);
                state.store(ctx, crate::ide::editor_id());
            }
        }
        for d in self.tabs.iter_mut().filter(|d| d.rel == rel) {
            d.text = text.clone();
            d.saved = text.clone();
            d.edited_at = None;
            d.disk = disk;
            if let Some(state) = d.state.as_mut() {
                clamp(state);
            }
        }
        true
    }

    /// Example states of the reference sync for the check pictures.
    fn demo_reference_sync(&mut self, view: &str, ctx: &egui::Context) {
        let Some(root) = self.project.as_ref().map(|p| p.root.clone()) else {
            return;
        };
        let header = crate::refsync::header(&format!("{} › Thesis", crate::refsync::my_library()));
        let _ = std::fs::write(root.join("references.bib"), header + DEMO_BIB);
        self.refresh_files();
        self.refsync.demo(&root, "references.bib");
        match view {
            "zotero-dialog" => self.open_zotero_dialog_demo(&root),
            "zotero-dialog-connect" => {
                self.refsync.store.account = None;
                self.open_zotero_dialog_demo(&root);
            }
            "zotero-settings" => {
                self.settings_open = true;
                self.settings_tab = SettingsTab::Accounts;
            }
            "zotero-error" => {
                if let Some(f) = self.refsync.store.files.first_mut() {
                    f.error = Some(crate::zotero::Error::Forbidden.to_string());
                }
                self.open_file("references.bib");
            }
            _ => self.open_file("references.bib"),
        }
        let _ = ctx;
    }

    fn open_zotero_dialog_demo(&mut self, root: &Path) {
        let libs = self.refsync.libraries.take();
        self.refsync.open_dialog(root);
        self.refsync.libraries = libs;
        if let Some(d) = self.refsync.dialog.as_mut() {
            d.choice = Some((crate::zotero::LibraryRef::User(1), Some("THESIS".into())));
        }
    }

    /// Shows a file in the editor: switches to its tab, or opens a new tab next to the current one.
    pub fn open_file(&mut self, rel: &str) {
        if self.doc.as_ref().map(|d| d.rel == rel).unwrap_or(false) {
            return;
        }
        if let Some(i) = self.tabs.iter().position(|d| d.rel == rel) {
            self.stash_active();
            self.doc = Some(self.tabs.remove(i));
            return;
        }
        let Some(project) = self.project.as_ref() else { return };
        let path = project.root.join(rel);
        match std::fs::read(&path) {
            Ok(bytes) => match String::from_utf8(bytes) {
                Ok(text) => {
                    let after = self.doc.as_ref().and_then(|d| self.tab_order.iter().position(|r| *r == d.rel));
                    self.stash_active();
                    let at = after.map(|i| i + 1).unwrap_or(self.tab_order.len());
                    self.tab_order.insert(at.min(self.tab_order.len()), rel.to_string());
                    self.doc = Some(OpenDoc::new(rel, text, crate::files::Stamp::of(&path).ok()));
                    self.jump_to = Some((0, 0));
                }
                Err(_) => self.toast(tr!("This file is not a text file."), false),
            },
            Err(e) => self.toast(tr!("Could not open {rel}: {e}", rel: rel, e: e), false),
        }
    }

    /// Switches to the tab `step` places to the right (negative: left), wrapping around.
    pub fn cycle_tab(&mut self, step: i32) {
        let n = self.tab_order.len() as i32;
        if n < 2 {
            return;
        }
        let cur = self
            .doc
            .as_ref()
            .and_then(|d| self.tab_order.iter().position(|r| *r == d.rel))
            .unwrap_or(0) as i32;
        let next = self.tab_order[((cur + step).rem_euclid(n)) as usize].clone();
        self.open_file(&next);
    }

    pub fn create_from_template(&mut self, index: usize, ctx: &egui::Context) {
        let t = &crate::templates::TEMPLATES[index];
        let Some(parent) = rfd::FileDialog::new()
            .set_title(tr!("Choose a Location for the New Project"))
            .pick_folder()
        else {
            return;
        };
        let source = t.document();
        let base = if source.is_empty() {
            "Untitled".to_string()
        } else {
            crate::i18n::t(t.name).to_string()
        };
        let mut dir = parent.join(&base);
        let mut n = 2;
        while dir.exists() {
            dir = parent.join(format!("{base} {n}"));
            n += 1;
        }
        if let Err(e) = std::fs::create_dir_all(&dir) {
            self.toast(tr!("Could not create the folder: {e}", e: e), false);
            return;
        }
        let _ = std::fs::write(dir.join("main.typ"), source);
        if source.contains("signature.svg") {
            let _ = std::fs::write(dir.join("signature.svg"), crate::templates::SIGNATURE_SVG);
        }
        self.open_project(dir, Some("main.typ".into()), ctx);
    }

    // ---------------------------------------------------------------- compile

    pub fn schedule_compile(&mut self, delay: Duration) {
        self.compile_due = Some(Instant::now() + delay);
    }

    fn send_compile(&mut self) {
        let Some(project) = self.project.as_ref() else { return };
        let mut overlays = Vec::new();
        if let Some(doc) = self.doc.as_ref() {
            overlays.push((doc.rel.clone(), doc.text.clone()));
        }
        self.compile_tag += 1;
        self.compiling = true;
        self.compiler.send(Job::Compile {
            tag: self.compile_tag,
            root: project.root.clone(),
            main_rel: project.main_rel.clone(),
            overlays,
        });
    }

    fn poll_compiler(&mut self, ctx: &egui::Context) {
        while let Ok(reply) = self.compiler.rx.try_recv() {
            match reply {
                Reply::Compiled {
                    tag,
                    pages,
                    diags,
                    outline,
                    words,
                    millis,
                } => {
                    self.compiled_tag = tag;
                    if tag == self.compile_tag {
                        self.compiling = false;
                    }
                    self.last_compile_ms = millis;
                    self.diags = diags;
                    if let Some(pages) = pages {
                        // Keep the old pictures on screen until the changed pages are re-rendered.
                        let mut old = std::mem::take(&mut self.pages).into_iter();
                        self.pages = pages
                            .into_iter()
                            .map(|p| {
                                let tex = old.next().and_then(|o| o.tex);
                                PreviewPage {
                                    size_pt: egui::vec2(p.size_pt.x, p.size_pt.y),
                                    hash: p.hash,
                                    links: p.links,
                                    tex,
                                    pending: None,
                                }
                            })
                            .collect();
                        self.outline = outline;
                        self.words = words;
                    }
                }
                Reply::Rendered { index, hash, scale, image } => {
                    let image = color_image(image);
                    if let Some(page) = self.pages.get_mut(index)
                        && page.hash == hash
                    {
                        match page.tex.as_mut() {
                            Some((tex, h, s)) => {
                                tex.set(image, egui::TextureOptions::LINEAR);
                                *h = hash;
                                *s = scale;
                            }
                            None => {
                                let tex = ctx.load_texture(format!("page-{index}"), image, egui::TextureOptions::LINEAR);
                                page.tex = Some((tex, hash, scale));
                            }
                        }
                        if page.pending.map(|(h, _)| h == hash).unwrap_or(false) {
                            page.pending = None;
                        }
                    }
                }
                // The page keeps its old picture and stays `pending`, so it is not asked for again.
                Reply::RenderFailed { .. } => {}
                Reply::Exported(res) => match res {
                    Ok(p) => self.toast(tr!("PDF saved: {p}", p: p.display()), true),
                    Err(e) => self.toast(tr!("Export failed: {e}", e: e), false),
                },
                Reply::Thumbnail { key, image } => {
                    if let Some(img) = image {
                        let tex = ctx.load_texture(format!("thumb-{key}"), color_image(img), egui::TextureOptions::LINEAR);
                        self.thumbs.insert(key, tex);
                    }
                }
                Reply::Completions(resp) => {
                    crate::complete_ui::receive(&mut self.complete, resp, self.doc.as_ref().map(|d| d.rel.as_str()));
                }
                Reply::Package(res) => {
                    self.pkg_message = Some(match res {
                        Ok(s) => (true, tr!("{s} was loaded.", s: s)),
                        Err(e) => (false, e),
                    });
                }
            }
        }
    }

    pub fn export_pdf(&mut self) {
        let Some(project) = self.project.as_ref() else { return };
        let stem = Path::new(&project.main_rel)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "main".into());
        if let Some(path) = rfd::FileDialog::new()
            .set_title(tr!("Export the Current Document as PDF"))
            .set_directory(&project.root)
            .set_file_name(format!("{stem}.pdf"))
            .add_filter("PDF", &["pdf"])
            .save_file()
        {
            self.compiler.send(Job::ExportPdf { path, follow_link: true });
        }
    }

    /// One place for everything the app menu, shortcuts and buttons can do.
    pub fn run(&mut self, action: MenuAction, ctx: &egui::Context) {
        // While the Zotero dialog is open, formatting must not change the file behind it.
        let formatting = matches!(
            action,
            MenuAction::Bold | MenuAction::Italic | MenuAction::Underline | MenuAction::Formula
        );
        if formatting && self.refsync.dialog.is_some() {
            return;
        }
        match action {
            MenuAction::NewFromTemplate => {
                self.screen = Screen::Templates;
            }
            MenuAction::OpenFolder => {
                if let Some(dir) = rfd::FileDialog::new().set_title(tr!("Open Folder")).pick_folder() {
                    self.open_path(&dir, ctx);
                }
            }
            MenuAction::OpenFile => {
                if let Some(file) = rfd::FileDialog::new()
                    .set_title(tr!("Open File"))
                    .add_filter("Typst", &["typ"])
                    .pick_file()
                {
                    self.open_path(&file, ctx);
                }
            }
            MenuAction::Save => {
                // Asked for by hand: a question put off earlier is asked again.
                self.conflict_postponed = None;
                self.save_now();
            }
            MenuAction::ExportPdf => self.export_pdf(),
            MenuAction::SyncFromZotero => self.open_zotero_dialog(),
            MenuAction::CloseProject => self.close_project(ctx),
            MenuAction::CloseTab => {
                // ⌘W closes what is in front: the settings window, else the current tab,
                // and with no tabs left the project.
                let settings = self.settings_open && self.screenshot.is_none();
                if settings && (self.settings_focused || self.refsync.dialog.is_none()) {
                    self.settings_open = false;
                } else if self.refsync.dialog.is_some() {
                    self.refsync.dialog = None;
                } else if let Some(rel) = self.doc.as_ref().map(|d| d.rel.clone()) {
                    self.close_tab(&rel);
                } else if self.project.is_some() {
                    self.close_project(ctx);
                }
            }
            MenuAction::NextTab => self.cycle_tab(1),
            MenuAction::PrevTab => self.cycle_tab(-1),
            MenuAction::Settings => {
                if self.settings_open && self.screenshot.is_none() {
                    ctx.send_viewport_cmd_to(egui::ViewportId::from_hash_of("typisch-settings"), egui::ViewportCommand::Focus);
                } else {
                    self.settings_open = !self.settings_open;
                    self.settings_pos = None;
                }
            }
            MenuAction::ToggleSidebar => self.settings.sidebar_visible = !self.settings.sidebar_visible,
            MenuAction::TogglePreview => self.preview_visible = !self.preview_visible,
            MenuAction::SearchProject => {
                self.side_tab = SideTab::Search;
                self.settings.sidebar_visible = true;
            }
            MenuAction::PreviewZoomIn => {
                self.fit_width = false;
                self.zoom = (self.zoom * 1.15).min(5.0);
            }
            MenuAction::PreviewZoomOut => {
                self.fit_width = false;
                self.zoom = (self.zoom / 1.15).max(0.25);
            }
            MenuAction::PreviewFit => self.fit_width = true,
            MenuAction::UiBigger => self.settings.ui_scale = (self.settings.ui_scale + 0.1).min(2.0),
            MenuAction::UiSmaller => self.settings.ui_scale = (self.settings.ui_scale - 0.1).max(0.6),
            MenuAction::UiReset => self.settings.ui_scale = 1.0,
            MenuAction::Fullscreen => {
                let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));
            }
            MenuAction::About => {
                self.toast(tr!("Typisch {VERSION} ({RELEASE_DATE}) – Typst editor with live preview (Typst 0.15)", VERSION: VERSION, RELEASE_DATE: release_date()), true);
            }
            MenuAction::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            MenuAction::Undo | MenuAction::Redo | MenuAction::Cut | MenuAction::Copy | MenuAction::Paste | MenuAction::SelectAll => {
                self.pending_edit = Some(action);
                ctx.request_repaint();
            }
            MenuAction::Bold => self.pending_op = Some(crate::ide::EditOp::Wrap("*".into(), "*".into())),
            MenuAction::Italic => self.pending_op = Some(crate::ide::EditOp::Wrap("_".into(), "_".into())),
            MenuAction::Underline => self.pending_op = Some(crate::ide::EditOp::Wrap("#underline[".into(), "]".into())),
            MenuAction::Formula => self.pending_op = Some(crate::ide::EditOp::Wrap("$ ".into(), " $".into())),
            MenuAction::Complete => {
                self.complete.explicit_pending = true;
                crate::complete_ui::focus_editor(ctx);
                ctx.request_repaint();
            }
            MenuAction::ShowProblems => {
                self.side_tab = SideTab::Problems;
                self.settings.sidebar_visible = true;
            }
            MenuAction::Documentation => ctx.open_url(egui::OpenUrl::new_tab("https://typst.app/docs/")),
            MenuAction::GitClone => crate::gitui::open_clone(self),
            MenuAction::GitPull => crate::gitui::start_pull(self),
            MenuAction::GitPush => crate::gitui::open_push(self),
            MenuAction::GitReset => crate::gitui::open_reset(self),
            MenuAction::GitSettings => {
                self.settings_tab = SettingsTab::Git;
                if self.settings_open && self.screenshot.is_none() {
                    ctx.send_viewport_cmd_to(egui::ViewportId::from_hash_of("typisch-settings"), egui::ViewportCommand::Focus);
                } else {
                    self.settings_open = true;
                    self.settings_pos = None;
                }
            }
            MenuAction::OpenRecent(i) => {
                if let Some(p) = self.settings.recent.get(i).cloned() {
                    if p.exists() {
                        self.open_path(&p, ctx);
                    } else {
                        self.toast(tr!("This folder no longer exists."), false);
                    }
                }
            }
        }
        if matches!(
            action,
            MenuAction::UiBigger | MenuAction::UiSmaller | MenuAction::UiReset | MenuAction::ToggleSidebar
        ) && self.screenshot.is_none()
        {
            self.settings.save();
        }
    }

    /// Undo, cut, copy, paste … from a menu act on the focused text field (the editor by default),
    /// exactly as if the keys had been pressed there.
    fn apply_pending_edit(&mut self, ctx: &egui::Context) {
        let Some(action) = self.pending_edit.take() else { return };
        // The menu's edit commands belong to the window in front: with the settings window
        // there (e.g. pasting the Zotero key), they go to it, never to the document behind.
        let to_settings = self.settings_open && self.settings_focused && self.screenshot.is_none();
        // Only fall back to the editor when it is in front, and not behind the Zotero dialog.
        let main_in_front = ctx.input(|i| i.focused) || self.native_menu.is_none();
        if !to_settings && main_in_front && ctx.memory(|m| m.focused().is_none()) && self.doc.is_some() && self.refsync.dialog.is_none() {
            ctx.memory_mut(|m| m.request_focus(crate::ide::editor_id()));
        }
        let key = |key: egui::Key, modifiers: egui::Modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let event = match action {
            MenuAction::Undo => Some(key(egui::Key::Z, egui::Modifiers::COMMAND)),
            MenuAction::Redo => Some(key(egui::Key::Z, egui::Modifiers::COMMAND | egui::Modifiers::SHIFT)),
            MenuAction::SelectAll => Some(key(egui::Key::A, egui::Modifiers::COMMAND)),
            MenuAction::Cut => Some(egui::Event::Cut),
            MenuAction::Copy => Some(egui::Event::Copy),
            MenuAction::Paste => arboard::Clipboard::new()
                .ok()
                .and_then(|mut c| c.get_text().ok())
                .map(egui::Event::Paste),
            _ => None,
        };
        match event {
            Some(e) if to_settings => self.settings_edit = Some(e),
            Some(e) => ctx.input_mut(|i| i.events.push(e)),
            None => {}
        }
    }

    /// Keyboard shortcuts when there is no system menu bar to deliver them (Linux, Windows).
    fn global_shortcuts(&mut self, ctx: &egui::Context) {
        let shift_cmd = egui::Modifiers::COMMAND | egui::Modifiers::SHIFT;
        let pressed = |m: egui::Modifiers, k: egui::Key| ctx.input_mut(|i| i.consume_key(m, k));
        let cmd = |k: egui::Key| pressed(egui::Modifiers::COMMAND, k);
        if pressed(shift_cmd, egui::Key::Plus) || pressed(shift_cmd, egui::Key::Equals) {
            self.run(MenuAction::UiBigger, ctx);
        }
        if pressed(shift_cmd, egui::Key::Minus) {
            self.run(MenuAction::UiSmaller, ctx);
        }
        if pressed(shift_cmd, egui::Key::Num0) {
            self.run(MenuAction::UiReset, ctx);
        }
        if pressed(shift_cmd, egui::Key::F) {
            self.run(MenuAction::SearchProject, ctx);
        }
        if cmd(egui::Key::Comma) {
            self.run(MenuAction::Settings, ctx);
        }
        if cmd(egui::Key::O) {
            self.run(MenuAction::OpenFolder, ctx);
        }
        if cmd(egui::Key::N) {
            self.run(MenuAction::NewFromTemplate, ctx);
        }
        if cmd(egui::Key::Q) {
            self.run(MenuAction::Quit, ctx);
        }
        if pressed(egui::Modifiers::NONE, egui::Key::F11) {
            self.run(MenuAction::Fullscreen, ctx);
        }
        if self.screen == Screen::Ide {
            if cmd(egui::Key::S) {
                self.run(MenuAction::Save, ctx);
            }
            if cmd(egui::Key::E) {
                self.run(MenuAction::ExportPdf, ctx);
            }
            if pressed(shift_cmd, egui::Key::W) {
                self.run(MenuAction::CloseProject, ctx);
            }
            if cmd(egui::Key::W) {
                self.run(MenuAction::CloseTab, ctx);
            }
            if pressed(egui::Modifiers::CTRL | egui::Modifiers::SHIFT, egui::Key::Tab) {
                self.run(MenuAction::PrevTab, ctx);
            }
            if pressed(egui::Modifiers::CTRL, egui::Key::Tab) {
                self.run(MenuAction::NextTab, ctx);
            }
            if pressed(egui::Modifiers::COMMAND | egui::Modifiers::ALT, egui::Key::S) {
                self.run(MenuAction::ToggleSidebar, ctx);
            }
            if cmd(egui::Key::Plus) || cmd(egui::Key::Equals) {
                self.run(MenuAction::PreviewZoomIn, ctx);
            }
            if cmd(egui::Key::Minus) {
                self.run(MenuAction::PreviewZoomOut, ctx);
            }
            if cmd(egui::Key::Num0) {
                self.run(MenuAction::PreviewFit, ctx);
            }
            if pressed(egui::Modifiers::COMMAND | egui::Modifiers::ALT, egui::Key::P) {
                self.run(MenuAction::TogglePreview, ctx);
            }
            if pressed(shift_cmd, egui::Key::M) {
                self.run(MenuAction::ShowProblems, ctx);
            }
        }
        if pressed(shift_cmd, egui::Key::O) {
            self.run(MenuAction::OpenFile, ctx);
        }
    }

    /// Size of the editor window: as the person last left it, else the designed size.
    pub fn ide_size(&self) -> egui::Vec2 {
        self.settings
            .window_size
            .map(|[w, h]| egui::vec2(w, h))
            .unwrap_or(egui::vec2(1600.0, 968.0))
    }

    /// Keep the first window inside the screen and remember the editor window's size.
    fn track_window(&mut self, ctx: &egui::Context) {
        if self.screenshot.is_some() {
            return;
        }
        let (inner, monitor) = ctx.input(|i| (i.viewport().inner_rect, i.viewport().monitor_size));
        let zoom = ctx.zoom_factor();
        if !self.size_checked
            && let (Some(r), Some(m)) = (inner, monitor)
        {
            self.size_checked = true;
            let max = m * 0.92 / zoom;
            if r.width() > max.x || r.height() > max.y {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(r.size().min(max)));
            }
        }
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false) || i.viewport().fullscreen.unwrap_or(false));
        if self.screen == Screen::Ide
            && !maximized
            && let Some(r) = inner
        {
            self.settings.window_size = Some([(r.width() * zoom).round(), (r.height() * zoom).round()]);
        }
    }

    fn update_window_title(&mut self, ctx: &egui::Context) {
        let title = match (self.screen, self.project.as_ref(), self.doc.as_ref()) {
            (Screen::Ide, Some(p), Some(d)) => {
                let project = p.root.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                let dirty = if d.text != d.saved { "• " } else { "" };
                format!("{dirty}{} – {project} – Typisch", d.rel)
            }
            (Screen::Templates, _, _) => tr!("Choose Template – Typisch").to_string(),
            _ => "Typisch".to_string(),
        };
        if title != self.window_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.window_title = title;
        }
    }

    pub fn error_count(&self) -> usize {
        self.visible_diags().filter(|d| d.error).count()
    }

    pub fn visible_diags(&self) -> impl Iterator<Item = &Diag> {
        let ignore = self.settings.ignore_library_warnings;
        self.diags.iter().filter(move |d| d.error || !(ignore && d.in_package))
    }

    pub fn run_search(&mut self) {
        self.search_hits.clear();
        self.search_for = self.search_query.clone();
        let q = self.search_query.to_lowercase();
        let Some(project) = self.project.as_ref() else { return };
        if q.is_empty() {
            return;
        }
        for f in project.files.iter().filter(|f| !f.is_dir) {
            let text = if self.doc.as_ref().map(|d| d.rel == f.rel).unwrap_or(false) {
                self.doc.as_ref().unwrap().text.clone()
            } else {
                match std::fs::read_to_string(project.root.join(&f.rel)) {
                    Ok(t) => t,
                    Err(_) => continue,
                }
            };
            for (i, line) in text.lines().enumerate() {
                let lower = line.to_lowercase();
                let mut from = 0;
                while let Some(pos) = lower[from..].find(&q) {
                    let start = from + pos;
                    let end = start + q.len();
                    from = end;
                    let before = lower[..start].chars().next_back();
                    let after = lower[end..].chars().next();
                    let is_word = |c: Option<char>| c.map(|c| c.is_alphanumeric() || c == '_').unwrap_or(false);
                    let ok = match self.search_mode {
                        SearchMode::Containing => true,
                        SearchMode::WholeWord => !is_word(before) && !is_word(after),
                        SearchMode::StartsWith => !is_word(before),
                    };
                    if ok && line.is_char_boundary(start) && line.is_char_boundary(end.min(line.len())) {
                        self.search_hits.push(SearchHit {
                            rel: f.rel.clone(),
                            line: i,
                            text: line.to_string(),
                            start,
                            len: q.len(),
                        });
                    }
                    if from >= lower.len() {
                        break;
                    }
                }
            }
        }
    }

    // ---------------------------------------------------------------- screenshot

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        let Some(path) = self.screenshot.clone() else { return };
        // Wait for the first preview (or give up after a while), then draw ~120 frames.
        let first_page_drawn = self.pages.first().map(|p| p.tex.is_some()).unwrap_or(false);
        let failed = self.compiled_tag > 0 && self.pages.is_empty();
        let ready = first_page_drawn || failed || self.screen != Screen::Ide || self.started.elapsed() > Duration::from_secs(40);
        if ready {
            self.frames += 1;
        }
        if self.frames >= 120 && !self.shot_requested {
            self.shot_requested = true;
            let shot_ctx = ctx.clone();
            ctx.request_screenshot(move |image| {
                let [w, h] = image.resolution();
                let mut buf = image::RgbaImage::new(w as u32, h as u32);
                for (i, px) in image.pixels().iter().enumerate() {
                    let [r, g, b, a] = px.to_srgba_unmultiplied();
                    buf.put_pixel((i % w) as u32, (i / w) as u32, image::Rgba([r, g, b, a]));
                }
                if let Some(dir) = path.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                if let Err(e) = buf.save(&path) {
                    eprintln!("could not save screenshot: {e}");
                }
                shot_ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            });
        }
        ctx.request_repaint();
    }
}

impl App {
    /// One frame of the whole window: menus, timers, worker replies, the screens and dialogs.
    /// (The end-to-end tests drive the app through this, headless.)
    pub fn frame(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let ctx = &ctx;
        let system_dark = ctx.system_theme().map(|t| t == egui::Theme::Dark);
        let theme = self.settings.effective_theme(system_dark);
        if crate::theme::use_theme(ctx, theme) {
            ctx.request_repaint();
        }
        let zoom = if self.screenshot.is_some() {
            // Fixed for screenshots; TYPISCH_SHOT_SCALE tries other interface sizes.
            std::env::var("TYPISCH_SHOT_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0)
        } else {
            (self.settings.ui_scale * system_text_scale()).clamp(0.6, 3.0)
        };
        if (ctx.zoom_factor() - zoom).abs() > 0.001 {
            ctx.set_zoom_factor(zoom);
        }
        self.update_window_title(ctx);
        self.track_window(ctx);
        // Menu choices: the macOS menu bar reports them here; elsewhere the bar is drawn below.
        let has_project = self.screen == Screen::Ide && self.project.is_some();
        let recent = self.settings.recent.clone();
        // The system menu bar is built once; a new language in the settings needs a new one.
        if self.native_menu.as_ref().is_some_and(|m| m.outdated()) {
            self.native_menu = crate::menu::NativeMenu::install(ctx);
        }
        let chosen = self.native_menu.as_mut().map(|m| m.poll(&recent, has_project)).unwrap_or_default();
        for action in chosen {
            self.run(action, ctx);
        }
        self.apply_pending_edit(ctx);
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if let Some(path) = dropped.into_iter().next() {
            if path.is_dir() || path.extension().map(|e| e == "typ").unwrap_or(false) {
                self.open_path(&path, ctx);
            } else {
                self.toast(tr!("Drop a folder or .typ file here."), false);
            }
        }
        self.poll_compiler(ctx);
        self.poll_refsync(ctx);
        crate::gitui::poll(self, ctx);
        if self.screenshot.is_none() && ctx.input(|i| i.viewport().close_requested()) {
            self.before_close(ctx);
        }

        // Debounced compile & autosave.
        if let Some(due) = self.compile_due {
            if Instant::now() >= due {
                self.compile_due = None;
                self.send_compile();
            } else {
                ctx.request_repaint_after(due - Instant::now());
            }
        }
        if let Some(t) = self.doc.as_ref().and_then(|d| d.edited_at) {
            let wait = Duration::from_millis(1200);
            if t.elapsed() >= wait {
                if self.screenshot.is_none() {
                    self.autosave();
                }
                if let Some(d) = self.doc.as_mut() {
                    d.edited_at = None;
                }
            } else {
                ctx.request_repaint_after(wait - t.elapsed());
            }
        }

        // Without a system menu bar the window gets its own, and handles the shortcuts itself
        // (with the macOS menu bar, the system delivers them as menu choices).
        if self.native_menu.is_none() {
            crate::menu::window_menu_bar(self, ui);
            self.global_shortcuts(ctx);
        }

        match self.screen {
            Screen::Welcome => crate::screens::welcome(self, ui),
            Screen::Templates => crate::screens::templates(self, ui),
            Screen::Ide => crate::ide::show(self, ui),
        }
        if self.screen == Screen::Ide && self.refsync.dialog.is_some() {
            crate::refsync_ui::create_dialog(self, ctx);
        }
        #[cfg(not(target_os = "macos"))]
        crate::menu::draw_fallback_popup(ctx);
        if self.settings_open {
            crate::screens::settings_window(self, ctx);
        }
        crate::gitui::dialogs(self, ctx);
        crate::saving::conflict_dialog(self, ctx);

        show_toast(self, ctx);
        self.handle_screenshot(ctx);
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.frame(ui);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.screenshot.is_none() {
            // The last chance: whatever can still be written is (see `before_close`).
            self.save_all();
            self.settings.save();
        }
    }
}

fn show_toast(app: &mut App, ctx: &egui::Context) {
    let Some((msg, at, ok)) = app.toast.clone() else { return };
    if at.elapsed() > Duration::from_secs(5) {
        app.toast = None;
        return;
    }
    ctx.request_repaint_after(Duration::from_millis(250));
    egui::Area::new(egui::Id::unique("toast"))
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -48.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(if ok {
                    Color32::from_rgb(38, 64, 46)
                } else {
                    Color32::from_rgb(90, 32, 34)
                })
                .corner_radius(crate::widgets::RADIUS_L)
                .inner_margin(egui::Margin::symmetric(14, 9))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(msg).color(Color32::WHITE));
                });
        });
}

/// The entries of the synced bibliography shown in the check pictures.
const DEMO_BIB: &str = "
@book{bringhurstElementsTypographicStyle2004,
\ttitle = {The Elements of Typographic Style},
\tedition = {3},
\tpublisher = {Hartley \\& Marks},
\tauthor = {Bringhurst, Robert},
\tdate = {2004},
\tlocation = {Vancouver},
}

@article{knuthBreakingParagraphsLines1981,
\ttitle = {Breaking Paragraphs into Lines},
\tvolume = {11},
\tpages = {1119--1184},
\tjournaltitle = {Software: Practice and Experience},
\tauthor = {Knuth, Donald E. and Plass, Michael F.},
\tdate = {1981},
}
";

pub fn scan_files(root: &Path) -> Vec<FileEntry> {
    fn walk(root: &Path, dir: &Path, depth: usize, out: &mut Vec<FileEntry>) {
        if depth > 6 || out.len() > 2000 {
            return;
        }
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut entries: Vec<_> = rd.flatten().collect();
        entries.sort_by_key(|e| (!e.path().is_dir(), e.file_name().to_string_lossy().to_lowercase()));
        for e in entries {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || name == "target" || name == "node_modules" {
                continue;
            }
            let path = e.path();
            let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
            let is_dir = path.is_dir();
            out.push(FileEntry { rel, name, depth, is_dir });
            if is_dir {
                walk(root, &path, depth + 1, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, 0, &mut out);
    out
}

pub fn tilde(path: &Path) -> String {
    if let Some(home) = dirs::home_dir()
        && let Ok(rest) = path.strip_prefix(&home)
    {
        return format!("~/{}", rest.display());
    }
    path.display().to_string()
}

// ---------------------------------------------------------------- look & feel

/// A font file (and face index) the desktop uses for `pattern`, asked from fontconfig.
#[cfg(all(unix, not(target_os = "macos")))]
fn fontconfig_file(pattern: &str) -> Option<(String, u32)> {
    let out = std::process::Command::new("fc-match")
        .args(["-f", "%{file}\n%{index}", pattern])
        .output()
        .ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let mut lines = text.lines();
    let file = lines.next()?.trim().to_string();
    let index = lines.next().and_then(|i| i.trim().parse().ok()).unwrap_or(0);
    let lower = file.to_lowercase();
    (lower.ends_with(".ttf") || lower.ends_with(".otf") || lower.ends_with(".ttc")).then_some((file, index))
}

/// The GNOME/GTK interface font family names, when the desktop has them configured.
#[cfg(all(unix, not(target_os = "macos")))]
fn gsettings_string(key: &str) -> Option<String> {
    let out = std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", key])
        .output()
        .ok()?;
    let v = String::from_utf8(out.stdout).ok()?;
    let v = v.trim().trim_matches('\'').to_string();
    (!v.is_empty()).then_some(v)
}

/// The desktop's "large text" factor (GNOME accessibility setting); 1.0 elsewhere.
pub fn system_text_scale() -> f32 {
    static SCALE: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *SCALE.get_or_init(|| {
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            if let Some(v) = gsettings_string("text-scaling-factor").and_then(|v| v.parse::<f32>().ok()) {
                return v.clamp(0.5, 3.0);
            }
        }
        1.0
    })
}

/// A font file's bytes and the face index inside it.
type FontFile = Option<(Vec<u8>, u32)>;

/// (regular, bold, monospace) system fonts.
fn system_fonts() -> (FontFile, FontFile, FontFile) {
    let load = |p: &str, i: u32| std::fs::read(p).ok().map(|b| (b, i));
    #[cfg(target_os = "macos")]
    {
        return (
            load("/System/Library/Fonts/SFNS.ttf", 0),
            load("/System/Library/Fonts/HelveticaNeue.ttc", 1),
            load("/System/Library/Fonts/SFNSMono.ttf", 0),
        );
    }
    #[cfg(target_os = "windows")]
    {
        let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
        return (
            load(&format!("{dir}\\Fonts\\segoeui.ttf"), 0),
            load(&format!("{dir}\\Fonts\\segoeuisb.ttf"), 0).or_else(|| load(&format!("{dir}\\Fonts\\segoeuib.ttf"), 0)),
            load(&format!("{dir}\\Fonts\\consola.ttf"), 0),
        );
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        // Strip the size from GNOME's "Cantarell 11" style names.
        let family = |key: &str, fallback: &str| {
            gsettings_string(key)
                .map(|v| {
                    v.rsplit_once(' ')
                        .map(|(f, size)| if size.parse::<f32>().is_ok() { f.to_string() } else { v.clone() })
                        .unwrap_or(v)
                })
                .unwrap_or_else(|| fallback.to_string())
        };
        let ui = family("font-name", "sans-serif");
        let mono = family("monospace-font-name", "monospace");
        let get = |pat: String| fontconfig_file(&pat).and_then(|(f, i)| load(&f, i));
        let regular = get(ui.clone());
        let bold = get(format!("{ui}:weight=200")).filter(|b| regular.as_ref().map(|r| r.0.len() != b.0.len()).unwrap_or(true));
        return (regular, bold, get(mono));
    }
    #[allow(unreachable_code)]
    (None, None, None)
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let try_load = |paths: &[&str]| -> Option<Vec<u8>> { paths.iter().find_map(|p| std::fs::read(p).ok()) };
    let (sys_ui, sys_bold, sys_mono) = system_fonts();

    let ui_font = sys_ui.or_else(|| {
        try_load(&[
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
        ])
        .map(|b| (b, 0))
    });
    let ui_bold = sys_bold.or_else(|| {
        try_load(&[
            "/usr/share/fonts/truetype/noto/NotoSans-SemiBold.ttf",
            "/usr/share/fonts/noto/NotoSans-SemiBold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        ])
        .map(|b| (b, 0))
    });
    let mono = sys_mono;

    if let Some((bytes, index)) = ui_font {
        let mut data = FontData::from_owned(bytes);
        data.index = index;
        fonts.font_data.insert("ui".into(), data.into());
        fonts.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "ui".into());
    }
    let bold_family = FontFamily::Name("bold".into());
    let mut bold_list = Vec::new();
    if let Some((bytes, index)) = ui_bold {
        let mut data = FontData::from_owned(bytes);
        data.index = index;
        fonts.font_data.insert("ui-bold".into(), data.into());
        bold_list.push("ui-bold".to_string());
    }
    // Bundled Typst fonts: DejaVu Sans Mono (code), New Computer Modern Math (symbols).
    let bundled: Vec<&'static [u8]> = typst_assets::fonts().collect();
    for (name, file_index) in [("newcm-math", 8usize), ("dejavu-mono", 16usize)] {
        if let Some(bytes) = bundled.get(file_index) {
            fonts.font_data.insert(name.into(), FontData::from_static(bytes).into());
        }
    }
    let mono_list = fonts.families.get_mut(&FontFamily::Monospace).unwrap();
    if let Some((bytes, index)) = mono {
        let mut data = FontData::from_owned(bytes);
        data.index = index;
        fonts.font_data.insert("sf-mono".into(), data.into());
        mono_list.insert(0, "sf-mono".into());
    } else if fonts.font_data.contains_key("dejavu-mono") {
        mono_list.insert(0, "dejavu-mono".into());
    }
    let mut dejavu_family = vec!["dejavu-mono".to_string()];
    for fam in [FontFamily::Proportional, FontFamily::Monospace] {
        let list = fonts.families.get_mut(&fam).unwrap();
        for f in ["dejavu-mono", "newcm-math"] {
            if fonts.font_data.contains_key(f) && !list.iter().any(|x| x == f) {
                list.push(f.into());
            }
        }
    }
    if fonts.font_data.contains_key("newcm-math") {
        dejavu_family.push("newcm-math".into());
    }
    fonts.families.insert(FontFamily::Name("dejavu".into()), dejavu_family);
    let prop = fonts.families[&FontFamily::Proportional].clone();
    bold_list.extend(prop);
    fonts.families.insert(bold_family, bold_list);
    ctx.set_fonts(fonts);
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

fn egui_extras_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Small, FontId::proportional(11.0)),
            (TextStyle::Body, FontId::proportional(13.5)),
            (TextStyle::Button, FontId::proportional(13.5)),
            (TextStyle::Heading, FontId::proportional(20.0)),
            (TextStyle::Monospace, FontId::monospace(13.0)),
        ]
        .into();
        // Colours and corners come from theme::Palette::apply, whenever the theme changes.
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 4.0);
        style.spacing.interact_size.y = 24.0;
        style.spacing.scroll = egui::style::ScrollStyle::floating();
        style.spacing.scroll.floating_width = 3.0;
        style.spacing.scroll.bar_width = 8.0;
        style.spacing.menu_margin = egui::Margin::symmetric(6, 6);
        style.interaction.selectable_labels = false;
        style.interaction.tooltip_delay = 0.6;
        style.animation_time = 0.12;
    });
}

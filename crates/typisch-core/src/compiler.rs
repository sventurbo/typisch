//! Typst compilation in a background thread: a `World` that serves the files
//! being edited from memory and everything else from disk / package cache.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, OnceLock};

use typst::diag::{FileError, FileResult, Severity};
use typst::ecow::EcoString;
use typst::foundations::{Bytes, Datetime, Duration, Selector};
use typst::layout::{Frame, FrameItem};
use typst::model::Destination;
use typst::syntax::package::PackageSpec;
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World, WorldExt};
use typst_kit::datetime::Time;
use typst_kit::downloader::SystemDownloader;
use typst_kit::files::{FileStore, FsRoot, SystemFiles};
use typst_kit::fonts::FontStore;
use typst_kit::packages::SystemPackages;
use typst_layout::{Page, PagedDocument, PagedIntrospector};

use crate::tr;
use crate::wake::Waker;

/// Fonts are expensive to discover, so do it once for the whole program.
pub fn fonts() -> &'static FontStore {
    static FONTS: OnceLock<FontStore> = OnceLock::new();
    FONTS.get_or_init(|| {
        let mut store = FontStore::new();
        store.extend(typst_kit::fonts::embedded());
        store.extend(typst_kit::fonts::system());
        store
    })
}

fn library() -> &'static LazyHash<Library> {
    static LIB: OnceLock<LazyHash<Library>> = OnceLock::new();
    LIB.get_or_init(|| LazyHash::new(Library::default()))
}

/// Packages known for autocompletion, each with a short description when there is one.
pub type PackageList = Arc<Vec<(PackageSpec, Option<EcoString>)>>;

pub struct EditorWorld {
    root: PathBuf,
    main: FileId,
    store: FileStore<SystemFiles>,
    overlays: HashMap<FileId, Source>,
    time: Time,
    /// The project's files and the known packages, for path and package suggestions.
    files: Vec<FileId>,
    packages: PackageList,
}

/// The version of the built-in Typst compiler, such as "0.15.1". The desktop app and the
/// server show it, so a difference between the two is easy to see.
pub fn typst_version() -> &'static str {
    typst::utils::version().raw()
}

/// The id Typst knows the project file `rel` by (a path relative to the project folder).
pub fn virtual_id(rel: &str) -> FileId {
    let vpath = VirtualPath::new(rel).unwrap_or_else(|_| VirtualPath::new("main.typ").unwrap());
    RootedPath::new(VirtualRoot::Project, vpath).intern()
}

/// Where Typst reads the project file `rel` of the project in `root`, or None when `rel` leads
/// out of the project, also through a symlink, or is no path Typst accepts ([`virtual_id`] then
/// means main.typ). As in Typst documents, a leading slash stands for the project folder.
pub fn project_file(root: &Path, rel: &str) -> Option<PathBuf> {
    let path = VirtualPath::new(rel).ok()?.realize(root).ok()?;
    match (root.canonicalize(), path.canonicalize()) {
        (Ok(root), Ok(target)) if !target.starts_with(&root) => None,
        // A file that is missing or out of reach leads nowhere; reading it says what is wrong.
        _ => Some(path),
    }
}

impl EditorWorld {
    pub fn new(root: PathBuf, main: FileId) -> Self {
        let packages = SystemPackages::new(SystemDownloader::new("typisch/1.0"));
        let files = SystemFiles::new(FsRoot::new(root.clone()), packages);
        Self {
            root,
            main,
            store: FileStore::new(files),
            overlays: HashMap::new(),
            time: Time::system(),
            files: Vec::new(),
            packages: Arc::new(Vec::new()),
        }
    }

    pub fn root(&self) -> &std::path::Path {
        &self.root
    }

    pub fn set_main(&mut self, main: FileId) {
        self.main = main;
    }

    pub fn set_overlay(&mut self, id: FileId, text: &str) {
        match self.overlays.get_mut(&id) {
            Some(src) => {
                if src.text() != text {
                    src.replace(text);
                }
            }
            None => {
                self.overlays.insert(id, Source::new(id, text.to_string()));
            }
        }
    }

    /// Serves only `text` for `id` from memory; every other file comes from disk.
    pub fn set_only_overlay(&mut self, id: FileId, text: &str) {
        self.overlays.retain(|other, _| *other == id);
        self.set_overlay(id, text);
    }

    pub fn set_files(&mut self, files: Vec<FileId>) {
        self.files = files;
    }

    pub fn set_packages(&mut self, packages: PackageList) {
        self.packages = packages;
    }

    pub fn reset(&mut self) {
        self.store.reset();
        self.time.reset();
    }

    fn rel_path(&self, id: FileId) -> String {
        let rp = id.get();
        match rp.root() {
            VirtualRoot::Project => rp.vpath().get_without_slash().to_string(),
            VirtualRoot::Package(spec) => format!("{spec}/{}", rp.vpath().get_without_slash()),
        }
    }
}

impl World for EditorWorld {
    fn library(&self) -> &LazyHash<Library> {
        library()
    }
    fn book(&self) -> &LazyHash<FontBook> {
        fonts().book()
    }
    fn main(&self) -> FileId {
        self.main
    }
    fn source(&self, id: FileId) -> FileResult<Source> {
        if let Some(src) = self.overlays.get(&id) {
            return Ok(src.clone());
        }
        self.store.source(id)
    }
    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if let Some(src) = self.overlays.get(&id) {
            return Ok(Bytes::from_string(src.text().to_string()));
        }
        self.store.file(id)
    }
    fn font(&self, index: usize) -> Option<Font> {
        fonts().font(index)
    }
    fn today(&self, offset: Option<Duration>) -> Option<Datetime> {
        self.time.today(offset)
    }
}

/// What autocompletion needs beyond a plain `World` (see complete.rs).
impl typst_ide::IdeWorld for EditorWorld {
    fn upcast(&self) -> &dyn World {
        self
    }

    fn packages(&self) -> &[(PackageSpec, Option<EcoString>)] {
        &self.packages
    }

    fn files(&self) -> Vec<FileId> {
        self.files.clone()
    }
}

#[derive(Clone, Debug)]
pub struct Diag {
    pub error: bool,
    pub message: String,
    /// Path relative to the project root (or package path).
    pub file: String,
    pub in_package: bool,
    /// 0-based line and column, when known.
    pub line: Option<usize>,
    pub col: Option<usize>,
    pub hints: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct OutlineItem {
    pub level: usize,
    pub title: String,
    pub page: usize,
    pub y_pt: f32,
}

/// Where a link in the preview leads to.
#[derive(Clone, Debug)]
pub enum LinkTarget {
    /// A place in this document: 1-based page and y position in points.
    Page { page: usize, y_pt: f32 },
    /// An external URL, opened in the browser.
    Url(String),
}

/// A point, or a size, in points (from the page's top-left corner, y pointing down).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
}

/// A rectangle in points, from its top-left to its bottom-right corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectPt {
    pub min: Pt,
    pub max: Pt,
}

impl RectPt {
    /// The smallest rectangle that holds all the points.
    fn around(points: &[Pt]) -> Self {
        let mut r = Self {
            min: Pt {
                x: f32::INFINITY,
                y: f32::INFINITY,
            },
            max: Pt {
                x: f32::NEG_INFINITY,
                y: f32::NEG_INFINITY,
            },
        };
        for p in points {
            r.min = Pt {
                x: r.min.x.min(p.x),
                y: r.min.y.min(p.y),
            };
            r.max = Pt {
                x: r.max.x.max(p.x),
                y: r.max.y.max(p.y),
            };
        }
        r
    }

    pub fn size(&self) -> Pt {
        Pt {
            x: self.max.x - self.min.x,
            y: self.max.y - self.min.y,
        }
    }

    /// Wider and taller than nothing.
    pub fn is_positive(&self) -> bool {
        self.min.x < self.max.x && self.min.y < self.max.y
    }
}

/// A rendered picture: premultiplied RGBA, four bytes per pixel, row by row from the top.
#[derive(Clone, Debug)]
pub struct Image {
    /// Width and height in pixels.
    pub size: [usize; 2],
    pub rgba: Vec<u8>,
}

/// A clickable link area on a page, in points from the page's top-left corner.
#[derive(Clone, Debug)]
pub struct PageLink {
    pub rect_pt: RectPt,
    pub target: LinkTarget,
}

/// Size, content fingerprint and links of one laid-out page (pixels are rendered on demand).
#[derive(Clone, Debug)]
pub struct PageInfo {
    pub size_pt: Pt,
    pub hash: u128,
    pub links: Vec<PageLink>,
}

pub enum Job {
    Compile {
        tag: u64,
        root: PathBuf,
        main_rel: String,
        overlays: Vec<(String, String)>,
    },
    /// Render these pages of the last compiled document: (index, hash, pixels per pt).
    Render {
        requests: Vec<(usize, u128, f32)>,
    },
    ExportPdf {
        path: PathBuf,
        /// Save as a user's own file ([`crate::files::replace_file`]): a symlink at `path` stays
        /// and the file it points to is replaced. Otherwise `path` itself is replaced, always in
        /// one step ([`crate::files::atomic_write`]).
        follow_link: bool,
    },
    /// Render the first page of a standalone source (template thumbnails).
    Thumbnail {
        key: String,
        source: String,
    },
    FetchPackage {
        spec: String,
    },
    /// Panics inside the worker, as a bug in Typst would.
    #[cfg(test)]
    Crash,
}

pub enum Reply {
    Compiled {
        tag: u64,
        pages: Option<Vec<PageInfo>>,
        diags: Vec<Diag>,
        outline: Vec<OutlineItem>,
        words: usize,
        millis: u128,
    },
    Rendered {
        index: usize,
        hash: u128,
        scale: f32,
        image: Image,
    },
    /// The page could not be drawn; the other requested pages still are.
    RenderFailed {
        index: usize,
        error: String,
    },
    Exported(Result<PathBuf, String>),
    Thumbnail {
        key: String,
        image: Option<Image>,
    },
    Package(Result<String, String>),
    /// Suggestions for the editor's cursor (see complete.rs).
    Completions(crate::complete::Response),
}

pub struct Compiler {
    tx: Sender<Job>,
    complete_tx: Sender<crate::complete::Request>,
    pub rx: Receiver<Reply>,
}

impl Compiler {
    /// `waker` is called whenever a reply is waiting in `rx`.
    pub fn spawn(waker: Waker) -> Self {
        let (tx, job_rx) = channel::<Job>();
        let (reply_tx, rx) = channel::<Reply>();
        // The last good document, shared with the completion thread (labels for `@`).
        let shared: crate::complete::DocSlot = Arc::new(Mutex::new(None));
        let (complete_tx, complete_rx) = channel();
        {
            let (reply_tx, waker, shared) = (reply_tx.clone(), waker.clone(), shared.clone());
            // Its own thread, so suggestions never wait for a compile to finish.
            std::thread::Builder::new()
                .name("typst-complete".into())
                .stack_size(64 * 1024 * 1024)
                .spawn(move || crate::complete::worker(complete_rx, reply_tx, shared, waker))
                .expect("spawn completion thread");
        }
        std::thread::Builder::new()
            .name("typst".into())
            .stack_size(64 * 1024 * 1024)
            .spawn(move || worker(job_rx, reply_tx, shared, waker))
            .expect("spawn compiler thread");
        Self { tx, complete_tx, rx }
    }

    pub fn send(&self, job: Job) {
        let _ = self.tx.send(job);
    }

    /// Asks for suggestions at the editor's cursor; the answer comes back as `Reply::Completions`.
    pub fn complete(&self, request: crate::complete::Request) {
        let _ = self.complete_tx.send(request);
    }
}

fn worker(rx: Receiver<Job>, tx: Sender<Reply>, shared: crate::complete::DocSlot, waker: Waker) {
    let mut world: Option<EditorWorld> = None;
    let mut last_doc: Option<Arc<PagedDocument>> = None;
    let mut hashes: Vec<u128> = Vec::new();
    let mut queue: std::collections::VecDeque<Job> = std::collections::VecDeque::new();
    // Warm up the font list straight away.
    let _ = fonts();

    loop {
        if queue.is_empty() {
            match rx.recv() {
                Ok(j) => queue.push_back(j),
                Err(_) => break,
            }
        }
        while let Ok(j) = rx.try_recv() {
            queue.push_back(j);
        }
        // Only the newest compile matters; render requests made before it are stale.
        let job = match queue.iter().rposition(|j| matches!(j, Job::Compile { .. })) {
            Some(pos) => {
                let mut kept = std::collections::VecDeque::new();
                let mut newest = None;
                for (i, j) in std::mem::take(&mut queue).into_iter().enumerate() {
                    match j {
                        Job::Compile { .. } if i == pos => newest = Some(j),
                        Job::Compile { .. } => {}
                        Job::Render { .. } if i < pos => {}
                        other => kept.push_back(other),
                    }
                }
                queue = kept;
                newest.unwrap()
            }
            None => queue.pop_front().unwrap(),
        };
        match job {
            Job::Render { requests } => {
                for (index, hash, scale) in requests {
                    // Stop early when a newer compile arrived; the UI asks again afterwards.
                    while let Ok(j) = rx.try_recv() {
                        queue.push_back(j);
                    }
                    if queue.iter().any(|j| matches!(j, Job::Compile { .. })) {
                        break;
                    }
                    let (Some(doc), Some(h)) = (last_doc.as_ref(), hashes.get(index)) else {
                        continue;
                    };
                    if *h != hash {
                        continue;
                    }
                    let opts = typst_render::RenderOptions {
                        pixel_per_pt: typst::utils::Scalar::new(scale as f64),
                        render_bleed: false,
                    };
                    // A page that cannot be drawn keeps its old picture; the others still get theirs.
                    let drawn = guarded(|| {
                        doc.pages()
                            .get(index)
                            .map(|page| pixmap_to_image(&typst_render::render(page, &opts)))
                    });
                    let reply = match drawn {
                        Ok(Some(image)) => Reply::Rendered { index, hash, scale, image },
                        Ok(None) => continue,
                        Err(error) => Reply::RenderFailed { index, error },
                    };
                    let _ = tx.send(reply);
                    waker.wake();
                }
            }
            other => {
                let after_panic = panic_reply(&other);
                if let Err(panic) = guarded(|| handle(&mut world, &mut last_doc, &mut hashes, other, &tx)) {
                    // Whatever the job was in the middle of is thrown away, so the next one
                    // starts from the files again instead of from a half-updated state.
                    world = None;
                    last_doc = None;
                    hashes.clear();
                    comemo::evict(0);
                    if let Some(reply) = after_panic {
                        let _ = tx.send(reply(panic));
                    }
                }
                if let Ok(mut slot) = shared.lock() {
                    slot.clone_from(&last_doc);
                }
            }
        }
        waker.wake();
    }
}

/// Runs a piece of a job; a panic in it (a bug in Typst, in a package's plugin or in the
/// renderer) comes back as its message instead of ending the thread, which would leave the
/// preview and the export dead until the app is restarted.
fn guarded<R>(work: impl FnOnce() -> R) -> Result<R, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).map_err(|panic| {
        let text = panic
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| panic.downcast_ref::<String>().cloned());
        text.unwrap_or_else(|| tr!("unknown error").into())
    })
}

/// The answer to a job that panicked, so that the window does not wait for it forever
/// (the compile spinner, the export message, the package download).
fn panic_reply(job: &Job) -> Option<Box<dyn FnOnce(String) -> Reply>> {
    let said = |panic: String| tr!("Internal compiler error: {panic}", panic: panic);
    match job {
        Job::Compile { tag, main_rel, .. } => {
            let (tag, file) = (*tag, main_rel.clone());
            Some(Box::new(move |panic| Reply::Compiled {
                tag,
                pages: None,
                diags: vec![Diag {
                    error: true,
                    message: said(panic),
                    file,
                    in_package: false,
                    line: None,
                    col: None,
                    hints: vec![tr!("An error in Typst or in a package, not in your document.").into()],
                }],
                outline: Vec::new(),
                words: 0,
                millis: 0,
            }))
        }
        Job::ExportPdf { .. } => Some(Box::new(move |panic| Reply::Exported(Err(said(panic))))),
        Job::Thumbnail { key, .. } => {
            let key = key.clone();
            Some(Box::new(move |_| Reply::Thumbnail { key, image: None }))
        }
        Job::FetchPackage { .. } => Some(Box::new(move |panic| Reply::Package(Err(said(panic))))),
        Job::Render { .. } => None,
        #[cfg(test)]
        Job::Crash => None,
    }
}

/// Typst caches the results of its incremental computation (parsing, evaluation,
/// layout) in a cache that is global to the process, so this thread's compiles and
/// the completion thread's suggestions fill the same one. Nothing removes entries
/// from it during a session, so memory use slowly grows while editing. The Typst
/// command-line tool evicts the cache after every compile in watch mode; the same
/// here: entries used during the last ten rounds stay, which keeps recompiles
/// incremental while the rest is thrown away.
fn evict_compile_cache() {
    comemo::evict(10);
}

fn handle(
    world: &mut Option<EditorWorld>,
    last_doc: &mut Option<Arc<PagedDocument>>,
    hashes: &mut Vec<u128>,
    job: Job,
    tx: &Sender<Reply>,
) {
    match job {
        Job::Render { .. } => {}
        #[cfg(test)]
        Job::Crash => panic!("crash on purpose"),
        Job::Compile {
            tag,
            root,
            main_rel,
            overlays,
        } => {
            let start = std::time::Instant::now();
            let main = virtual_id(&main_rel);
            if world.as_ref().map(|w| w.root != root).unwrap_or(true) {
                *world = Some(EditorWorld::new(root.clone(), main));
                *last_doc = None;
                hashes.clear();
            }
            let w = world.as_mut().unwrap();
            w.set_main(main);
            w.reset();
            // Only this job's texts come from memory. A tab that is no longer active was saved
            // (or, for a synced bibliography, rewritten by the sync), so it is read from disk.
            let current: std::collections::HashSet<FileId> = overlays.iter().map(|(rel, _)| virtual_id(rel)).collect();
            w.overlays.retain(|id, _| current.contains(id));
            for (rel, text) in &overlays {
                w.set_overlay(virtual_id(rel), text);
            }
            let result = typst::compile::<PagedDocument>(&*w);
            let mut diags: Vec<Diag> = Vec::new();
            let to_diag = |d: &typst::diag::SourceDiagnostic, w: &EditorWorld| {
                let id = d.span.id();
                let (mut line, mut col, mut file, mut in_package) = (None, None, String::new(), false);
                if let Some(id) = id {
                    file = w.rel_path(id);
                    in_package = matches!(id.get().root(), VirtualRoot::Package(_));
                    if let (Some(range), Ok(src)) = (w.range(d.span), w.source(id))
                        && let Some((l, c)) = src.lines().byte_to_line_column(range.start)
                    {
                        line = Some(l);
                        col = Some(c);
                    }
                }
                Diag {
                    error: d.severity == Severity::Error,
                    message: d.message.to_string(),
                    file,
                    in_package,
                    line,
                    col,
                    hints: d.hints.iter().map(|h| h.v.to_string()).collect(),
                }
            };
            for warn in result.warnings.iter() {
                diags.push(to_diag(warn, w));
            }
            let (pages, outline, words) = match result.output {
                Ok(doc) => {
                    // Only sizes, fingerprints and link areas here; pixels are rendered for
                    // visible pages on request.
                    let intro = doc.introspector();
                    let pages: Vec<PageInfo> = doc
                        .pages()
                        .iter()
                        .map(|page| {
                            let size = page.frame.size();
                            PageInfo {
                                size_pt: Pt {
                                    x: size.x.to_pt() as f32,
                                    y: size.y.to_pt() as f32,
                                },
                                hash: typst::utils::hash128(page),
                                links: links_of(page, intro),
                            }
                        })
                        .collect();
                    *hashes = pages.iter().map(|p| p.hash).collect();
                    let outline = outline_of(&doc);
                    let mut words = 0;
                    for page in doc.pages() {
                        words += count_words(&page.frame);
                    }
                    *last_doc = Some(Arc::new(doc));
                    (Some(pages), outline, words)
                }
                Err(errors) => {
                    for e in errors.iter() {
                        diags.insert(0, to_diag(e, w));
                    }
                    (None, Vec::new(), 0)
                }
            };
            let _ = tx.send(Reply::Compiled {
                tag,
                pages,
                diags,
                outline,
                words,
                millis: start.elapsed().as_millis(),
            });
            evict_compile_cache();
        }
        Job::ExportPdf { path, follow_link } => {
            let res = match last_doc.as_ref() {
                None => Err(tr!("The document contains errors and cannot be exported.").to_string()),
                Some(doc) => match typst_pdf::pdf(doc, &typst_pdf::PdfOptions::default()) {
                    // In one step: a failed export leaves an earlier PDF of that name intact.
                    Ok(bytes) => {
                        let write = if follow_link {
                            crate::files::replace_file
                        } else {
                            crate::files::atomic_write
                        };
                        write(&path, &bytes).map(|_| path.clone()).map_err(|e| e.to_string())
                    }
                    Err(errs) => Err(errs.iter().map(|e| e.message.to_string()).collect::<Vec<_>>().join("\n")),
                },
            };
            let _ = tx.send(Reply::Exported(res));
        }
        Job::Thumbnail { key, source } => {
            let dir = std::env::temp_dir().join("typisch-thumbs");
            let _ = std::fs::create_dir_all(&dir);
            let main = virtual_id("main.typ");
            let mut tw = EditorWorld::new(dir, main);
            tw.set_overlay(main, &source);
            let image = typst::compile::<PagedDocument>(&tw).output.ok().and_then(|doc| {
                doc.pages().first().map(|p| {
                    let opts = typst_render::RenderOptions {
                        pixel_per_pt: typst::utils::Scalar::new(0.9),
                        render_bleed: false,
                    };
                    pixmap_to_image(&typst_render::render(p, &opts))
                })
            });
            let _ = tx.send(Reply::Thumbnail { key, image });
            // A thumbnail is a one-off compile whose cache entries are never needed again.
            evict_compile_cache();
        }
        Job::FetchPackage { spec } => {
            let res = spec
                .trim()
                .parse::<typst::syntax::package::PackageSpec>()
                .map_err(|e| e.to_string())
                .and_then(|s| {
                    let packages = SystemPackages::new(SystemDownloader::new("typisch/1.0"));
                    packages.obtain(&s).map(|_| s.to_string()).map_err(|e| e.to_string())
                });
            let _ = tx.send(Reply::Package(res));
        }
    }
}

fn pixmap_to_image(pix: &tiny_skia::Pixmap) -> Image {
    // tiny-skia stores premultiplied RGBA.
    Image {
        size: [pix.width() as usize, pix.height() as usize],
        rgba: pix.data().to_vec(),
    }
}

fn count_words(frame: &Frame) -> usize {
    let mut n = 0;
    let mut in_word = false;
    let mut text = String::new();
    collect_text(frame, &mut text);
    for c in text.chars() {
        if c.is_alphanumeric() {
            if !in_word {
                n += 1;
                in_word = true;
            }
        } else if c != '\'' && c != '-' {
            in_word = false;
        }
    }
    n
}

fn collect_text(frame: &Frame, out: &mut String) {
    for (_, item) in frame.items() {
        match item {
            FrameItem::Group(g) => collect_text(&g.frame, out),
            FrameItem::Text(t) => {
                out.push_str(&t.text);
                out.push(' ');
            }
            _ => {}
        }
    }
}

/// Maps coordinates inside a frame to points on the page.
#[derive(Clone, Copy)]
struct Affine {
    sx: f32,
    kx: f32,
    tx: f32,
    ky: f32,
    sy: f32,
    ty: f32,
}

impl Affine {
    const IDENTITY: Self = Self {
        sx: 1.0,
        kx: 0.0,
        tx: 0.0,
        ky: 0.0,
        sy: 1.0,
        ty: 0.0,
    };

    fn translate(x: f32, y: f32) -> Self {
        Self {
            tx: x,
            ty: y,
            ..Self::IDENTITY
        }
    }

    /// The transform that applies `self` after `prev`.
    fn pre_concat(self, prev: Self) -> Self {
        Self {
            sx: self.sx * prev.sx + self.kx * prev.ky,
            ky: self.ky * prev.sx + self.sy * prev.ky,
            kx: self.sx * prev.kx + self.kx * prev.sy,
            sy: self.ky * prev.kx + self.sy * prev.sy,
            tx: self.sx * prev.tx + self.kx * prev.ty + self.tx,
            ty: self.ky * prev.tx + self.sy * prev.ty + self.ty,
        }
    }

    fn apply(self, x: f32, y: f32) -> Pt {
        Pt {
            x: self.sx * x + self.kx * y + self.tx,
            y: self.ky * x + self.sy * y + self.ty,
        }
    }

    fn from_transform(t: &typst::layout::Transform) -> Self {
        Self {
            sx: t.sx.get() as f32,
            kx: t.kx.get() as f32,
            tx: t.tx.to_pt() as f32,
            ky: t.ky.get() as f32,
            sy: t.sy.get() as f32,
            ty: t.ty.to_pt() as f32,
        }
    }
}

fn links_of(page: &Page, intro: &PagedIntrospector) -> Vec<PageLink> {
    let mut links = Vec::new();
    collect_links(&page.frame, Affine::IDENTITY, intro, &mut links);
    links
}

fn collect_links(frame: &Frame, ts: Affine, intro: &PagedIntrospector, out: &mut Vec<PageLink>) {
    for (pos, item) in frame.items() {
        match item {
            FrameItem::Link(dest, size) => {
                let target = match dest {
                    Destination::Url(url) => LinkTarget::Url(url.as_str().to_string()),
                    Destination::Position(p) => LinkTarget::Page {
                        page: p.page.get(),
                        y_pt: p.point.y.to_pt() as f32,
                    },
                    Destination::Location(loc) => match intro.position(*loc) {
                        Some(p) => LinkTarget::Page {
                            page: p.page.get(),
                            y_pt: p.point.y.to_pt() as f32,
                        },
                        None => LinkTarget::Page { page: 1, y_pt: 0.0 },
                    },
                };
                let ts = ts.pre_concat(Affine::translate(pos.x.to_pt() as f32, pos.y.to_pt() as f32));
                let w = size.x.to_pt() as f32;
                let h = size.y.to_pt() as f32;
                let corners = [ts.apply(0.0, 0.0), ts.apply(w, 0.0), ts.apply(0.0, h), ts.apply(w, h)];
                out.push(PageLink {
                    rect_pt: RectPt::around(&corners),
                    target,
                });
            }
            FrameItem::Group(group) => {
                let ts = ts
                    .pre_concat(Affine::translate(pos.x.to_pt() as f32, pos.y.to_pt() as f32))
                    .pre_concat(Affine::from_transform(&group.transform));
                collect_links(&group.frame, ts, intro, out);
            }
            _ => {}
        }
    }
}

fn outline_of(doc: &PagedDocument) -> Vec<OutlineItem> {
    use typst::introspection::Introspector;
    use typst::model::HeadingElem;
    let intro = doc.introspector();
    let sel = Selector::Elem(typst::foundations::Element::of::<HeadingElem>(), None);
    intro
        .query(&sel)
        .iter()
        .map(|c| {
            let level = match c.get_by_name("level") {
                Ok(typst::foundations::Value::Int(i)) => i.max(1) as usize,
                _ => 1,
            };
            let title = c
                .get_by_name("body")
                .ok()
                .and_then(|v| match v {
                    typst::foundations::Value::Content(b) => Some(b.plain_text().to_string()),
                    _ => None,
                })
                .unwrap_or_else(|| c.plain_text().to_string());
            let (page, y_pt) = c
                .location()
                .and_then(|loc| intro.position(loc))
                .map(|pos| (pos.page.get(), pos.point.y.to_pt() as f32))
                .unwrap_or((1, 0.0));
            OutlineItem { level, title, page, y_pt }
        })
        .collect()
}

#[allow(dead_code)]
pub fn file_error_text(e: &FileError) -> String {
    e.to_string()
}

#[cfg(test)]
mod tests {

    use super::*;

    /// `comemo::evict` only clears Typst's cache when both use the same version of comemo.
    #[test]
    fn comemo_is_the_one_typst_uses() {
        let lock = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock")).unwrap();
        assert_eq!(lock.lines().filter(|l| *l == "name = \"comemo\"").count(), 1);
    }

    #[test]
    fn links_are_collected() {
        let dir = std::env::temp_dir().join(format!("typisch-link-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = "\
#outline(title: none)

= Kapitel Eins

Text

#pagebreak()

= Kapitel Zwei

Text und #link(\"https://typst.app\")[ein Link].
";
        std::fs::write(dir.join("main.typ"), source).unwrap();

        let main = virtual_id("main.typ");
        let mut world = EditorWorld::new(dir.clone(), main);
        world.set_overlay(main, source);
        let doc = typst::compile::<PagedDocument>(&world).output.unwrap();
        let intro = doc.introspector();
        let links: Vec<_> = doc.pages().iter().flat_map(|p| links_of(p, intro)).collect();

        assert!(links.iter().any(|l| matches!(l.target, LinkTarget::Page { page, .. } if page > 1)));
        assert!(
            links
                .iter()
                .any(|l| matches!(&l.target, LinkTarget::Url(u) if u == "https://typst.app"))
        );
        assert!(links.iter().all(|l| l.rect_pt.is_positive()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A project folder with one file, and a compiler thread to send jobs to.
    fn compiler_for(name: &str, source: &str) -> (Compiler, PathBuf) {
        let dir = std::env::temp_dir().join(format!("typisch-compiler-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.typ"), source).unwrap();
        (Compiler::spawn(Waker::none()), dir)
    }

    fn compile(root: &Path, tag: u64) -> Job {
        Job::Compile {
            tag,
            root: root.to_path_buf(),
            main_rel: "main.typ".into(),
            overlays: Vec::new(),
        }
    }

    fn next_reply(compiler: &Compiler) -> Reply {
        compiler
            .rx
            .recv_timeout(std::time::Duration::from_secs(60))
            .expect("the compiler thread answers")
    }

    #[test]
    fn project_files_stay_in_the_project() {
        let root = Path::new("/project");
        for (rel, path) in [
            ("main.typ", "/project/main.typ"),
            ("chapters/main.typ", "/project/chapters/main.typ"),
            ("/main.typ", "/project/main.typ"),
        ] {
            assert_eq!(project_file(root, rel), Some(PathBuf::from(path)));
        }
        assert_eq!(project_file(root, "../other.typ"), None);
        assert_eq!(project_file(root, "chapters/../../other.typ"), None);
    }

    #[cfg(unix)]
    #[test]
    fn links_out_of_the_project_are_no_project_files() {
        use std::os::unix::fs::symlink;
        let dir = std::env::temp_dir().join(format!("typisch-project-links-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let root = dir.join("project");
        std::fs::create_dir_all(root.join("chapters")).unwrap();
        for file in ["other.typ", "project/chapters/one.typ"] {
            std::fs::write(dir.join(file), "= Text").unwrap();
        }
        symlink("../other.typ", root.join("main.typ")).unwrap();
        symlink("..", root.join("up")).unwrap();
        symlink("chapters/one.typ", root.join("inside.typ")).unwrap();
        // The project folder itself may be reached through a link.
        symlink("project", dir.join("link")).unwrap();
        for root in [root, dir.join("link")] {
            assert_eq!(project_file(&root, "main.typ"), None);
            assert_eq!(project_file(&root, "up/other.typ"), None);
            assert_eq!(project_file(&root, "inside.typ"), Some(root.join("inside.typ")));
            assert_eq!(project_file(&root, "missing.typ"), Some(root.join("missing.typ")));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_page_that_cannot_be_drawn_is_reported() {
        let (compiler, dir) = compiler_for("render-failed", "= Titel");
        compiler.send(compile(&dir, 1));
        let Reply::Compiled { pages: Some(pages), .. } = next_reply(&compiler) else {
            panic!("the document compiles");
        };
        // Larger than any picture can be.
        let requests = vec![(0, pages[0].hash, 1e18), (0, pages[0].hash, 1.0)];
        compiler.send(Job::Render { requests });
        assert!(matches!(next_reply(&compiler), Reply::RenderFailed { index: 0, .. }));
        assert!(matches!(next_reply(&compiler), Reply::Rendered { index: 0, .. }));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_panic_does_not_end_the_compiler_thread() {
        let (compiler, dir) = compiler_for("panic", "= Titel\n\nEin Satz.");
        compiler.send(compile(&dir, 1));
        let Reply::Compiled { pages: Some(pages), .. } = next_reply(&compiler) else {
            panic!("the document compiles");
        };
        let pdf = dir.join("aus.pdf");
        compiler.send(Job::Crash);
        // The thread lives on, and has dropped the document the panic may have left half done.
        compiler.send(Job::ExportPdf {
            path: pdf.clone(),
            follow_link: true,
        });
        assert!(matches!(next_reply(&compiler), Reply::Exported(Err(_))));
        assert!(!pdf.exists());
        // Everything works again: compiling, drawing a page, exporting.
        compiler.send(compile(&dir, 2));
        match next_reply(&compiler) {
            Reply::Compiled {
                tag: 2,
                pages: Some(again),
                diags,
                ..
            } => {
                assert!(diags.is_empty());
                assert_eq!(again[0].hash, pages[0].hash);
            }
            _ => panic!("the compile after the panic answers"),
        }
        compiler.send(Job::Render {
            requests: vec![(0, pages[0].hash, 1.0)],
        });
        assert!(matches!(next_reply(&compiler), Reply::Rendered { index: 0, .. }));
        compiler.send(Job::ExportPdf {
            path: pdf.clone(),
            follow_link: true,
        });
        assert!(matches!(next_reply(&compiler), Reply::Exported(Ok(_))));
        assert!(std::fs::read(&pdf).unwrap().starts_with(b"%PDF"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_job_that_panics_is_answered() {
        let waiting = |job: &Job| panic_reply(job).map(|reply| reply("kaputt".into()));
        match waiting(&compile(Path::new("/tmp"), 7)) {
            Some(Reply::Compiled {
                tag: 7,
                pages: None,
                diags,
                ..
            }) => {
                assert!(diags[0].error && diags[0].message.contains("kaputt"), "{:?}", diags[0].message);
                assert_eq!(diags[0].file, "main.typ");
            }
            _ => panic!("a compile that panicked reports an error"),
        }
        assert!(matches!(
            waiting(&Job::ExportPdf { path: "x.pdf".into(), follow_link: true }),
            Some(Reply::Exported(Err(e))) if e.contains("kaputt")
        ));
        assert!(matches!(
            waiting(&Job::FetchPackage {
                spec: "@preview/x:0.1.0".into()
            }),
            Some(Reply::Package(Err(_)))
        ));
        assert!(matches!(
            waiting(&Job::Thumbnail {
                key: "k".into(),
                source: String::new()
            }),
            Some(Reply::Thumbnail { image: None, .. })
        ));
        assert_eq!(guarded(|| 1 + 1), Ok(2));
        assert_eq!(guarded(|| -> u8 { panic!("mit {}", "Text") }), Err("mit Text".to_string()));
    }

    /// Guards dependency updates: a new Typst version must still compile every built-in template.
    #[test]
    fn every_template_compiles() {
        use crate::i18n::Lang;
        let mut failures = Vec::new();
        let documents = crate::templates::TEMPLATES
            .iter()
            .flat_map(|t| [Lang::En, Lang::De].map(|lang| (format!("{} ({})", t.name, lang.name()), t.document_in(lang))));
        for (i, (name, source)) in documents.enumerate() {
            let dir = std::env::temp_dir().join(format!("typisch-template-test-{}-{i}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("main.typ"), source).unwrap();
            if source.contains("signature.svg") {
                std::fs::write(dir.join("signature.svg"), crate::templates::SIGNATURE_SVG).unwrap();
            }

            let main = virtual_id("main.typ");
            let mut world = EditorWorld::new(dir.clone(), main);
            world.set_overlay(main, source);
            match typst::compile::<PagedDocument>(&world).output {
                Ok(doc) if doc.pages().is_empty() => failures.push(format!("{}: no pages", name)),
                Ok(_) => {}
                Err(errors) => {
                    let messages: Vec<_> = errors.iter().map(|e| e.message.to_string()).collect();
                    failures.push(format!("{}: {}", name, messages.join("; ")));
                }
            }
            let _ = std::fs::remove_dir_all(&dir);
        }
        assert!(failures.is_empty(), "templates that do not compile:\n{}", failures.join("\n"));
    }
}

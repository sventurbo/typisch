//! Typisch's server. It will show on any device what was written in the desktop app (see
//! ROADMAP.md). For now it compiles a project folder without a window, the same way the desktop
//! app does, which also proves that the shared core needs no window code.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use typisch_core::compiler::{self, Compiler, Diag, Image, Job, PageInfo, Reply};
use typisch_core::wake::Waker;

const USAGE: &str = "\
Usage:
  typisch-server compile <project-folder> [--main <file.typ>] [--pdf <out.pdf>] [--png <folder>] [--ppi <n>]
  typisch-server --version

compile   Compiles the project and lists its errors and warnings. --pdf writes the document as a
          PDF, --png writes every page as a PNG (page-1.png, …) at --ppi pixels per inch (144).
          --main is the file to compile, relative to the folder (main.typ).";

/// How long one answer from the compiler thread may take.
const PATIENCE: Duration = Duration::from_secs(300);

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--version" | "-V") => {
            println!("{}", version());
            ExitCode::SUCCESS
        }
        Some("-h" | "--help") => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some("compile") => match Options::parse(&args[1..]).and_then(|o| run(&o)) {
            Ok(outcome) => {
                for diag in &outcome.diags {
                    eprintln!("{}", describe(diag));
                }
                println!("{}", outcome.summary());
                if outcome.failed() { ExitCode::FAILURE } else { ExitCode::SUCCESS }
            }
            Err(e) => {
                eprintln!("typisch-server: {e}");
                ExitCode::from(2)
            }
        },
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// The server's version and the version of the Typst compiler built into it.
fn version() -> String {
    format!("typisch-server {} (Typst {})", env!("CARGO_PKG_VERSION"), compiler::typst_version())
}

#[derive(Debug, PartialEq)]
struct Options {
    root: PathBuf,
    main: String,
    pdf: Option<PathBuf>,
    png: Option<PathBuf>,
    ppi: f32,
}

impl Options {
    fn parse(args: &[String]) -> Result<Self, String> {
        let mut root = None;
        let mut main = "main.typ".to_string();
        let (mut pdf, mut png, mut ppi) = (None, None, 144.0);
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            let mut value = || args.next().cloned().ok_or_else(|| format!("{arg} needs a value"));
            match arg.as_str() {
                "--main" => main = value()?,
                "--pdf" => pdf = Some(PathBuf::from(value()?)),
                "--png" => png = Some(PathBuf::from(value()?)),
                "--ppi" => {
                    ppi = value()?
                        .parse()
                        .ok()
                        .filter(|p: &f32| p.is_finite() && *p > 0.0)
                        .ok_or("--ppi needs a positive number")?
                }
                flag if flag.starts_with('-') => return Err(format!("unknown option {flag}")),
                _ if root.is_some() => return Err(format!("more than one project folder: {arg}")),
                _ => root = Some(PathBuf::from(arg)),
            }
        }
        let root = root.ok_or("no project folder given")?;
        Ok(Self { root, main, pdf, png, ppi })
    }
}

/// What a compile brought.
#[derive(Debug)]
struct Outcome {
    diags: Vec<Diag>,
    /// None: the document has errors.
    pages: Option<usize>,
    written: Vec<PathBuf>,
}

impl Outcome {
    fn failed(&self) -> bool {
        self.pages.is_none()
    }

    fn summary(&self) -> String {
        let count = |error| self.diags.iter().filter(|d| d.error == error).count();
        let mut s = match self.pages {
            Some(n) => format!("{n} page(s)"),
            None => "not compiled".to_string(),
        };
        s += &format!(", {} error(s), {} warning(s)", count(true), count(false));
        for path in &self.written {
            s += &format!("\nwrote {}", path.display());
        }
        s
    }
}

/// Compiles the project on the core's compiler thread, as the desktop app does, and writes
/// what the options ask for.
fn run(o: &Options) -> Result<Outcome, String> {
    let root = o.root.canonicalize().map_err(|e| format!("{}: {e}", o.root.display()))?;
    if !root.join(&o.main).is_file() {
        return Err(format!("{} has no file {}", root.display(), o.main));
    }
    let compiler = Compiler::spawn(Waker::none());
    compiler.send(Job::Compile {
        tag: 1,
        root: root.clone(),
        main_rel: o.main.clone(),
        overlays: Vec::new(),
    });
    let (pages, diags) = loop {
        if let Reply::Compiled { pages, diags, .. } = receive(&compiler)? {
            break (pages, diags);
        }
    };
    let Some(pages) = pages else {
        return Ok(Outcome {
            diags,
            pages: None,
            written: Vec::new(),
        });
    };
    let mut written = Vec::new();
    if let Some(path) = &o.pdf {
        compiler.send(Job::ExportPdf { path: path.clone() });
        loop {
            if let Reply::Exported(res) = receive(&compiler)? {
                written.push(res?);
                break;
            }
        }
    }
    if let Some(dir) = &o.png {
        written.extend(write_pngs(&compiler, &pages, dir, o.ppi)?);
    }
    Ok(Outcome {
        diags,
        pages: Some(pages.len()),
        written,
    })
}

fn receive(compiler: &Compiler) -> Result<Reply, String> {
    compiler.rx.recv_timeout(PATIENCE).map_err(|e| match e {
        RecvTimeoutError::Timeout => "the compiler did not answer in time".to_string(),
        RecvTimeoutError::Disconnected => "the compiler stopped".to_string(),
    })
}

/// Renders every page and writes it as `page-<number>.png` into `dir`.
fn write_pngs(compiler: &Compiler, pages: &[PageInfo], dir: &Path, ppi: f32) -> Result<Vec<PathBuf>, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let scale = ppi / 72.0;
    let requests = pages.iter().enumerate().map(|(i, p)| (i, p.hash, scale)).collect();
    compiler.send(Job::Render { requests });
    let mut written = vec![None; pages.len()];
    // A page that cannot be drawn sends nothing: the wait for it runs out.
    while written.iter().any(Option::is_none) {
        if let Reply::Rendered { index, image, .. } = receive(compiler)? {
            let path = dir.join(format!("page-{}.png", index + 1));
            to_png(image)?.save(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            written[index] = Some(path);
        }
    }
    Ok(written.into_iter().flatten().collect())
}

/// The compiler's premultiplied pixels as a PNG picture, which stores straight alpha.
fn to_png(image: Image) -> Result<image::RgbaImage, String> {
    let [w, h] = image.size;
    let mut rgba = image.rgba;
    for px in rgba.as_chunks_mut::<4>().0 {
        let a = u16::from(px[3]);
        if a != 0 && a != 255 {
            for c in &mut px[..3] {
                *c = ((u16::from(*c) * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    let size = |n: usize| u32::try_from(n).map_err(|_| "page too large".to_string());
    image::RgbaImage::from_raw(size(w)?, size(h)?, rgba).ok_or_else(|| "page pixels do not fit".to_string())
}

/// One line per diagnostic, as compilers print them: `error: main.typ:3:5: message`.
fn describe(d: &Diag) -> String {
    let mut s = format!("{}: {}", if d.error { "error" } else { "warning" }, d.file);
    if let Some(line) = d.line {
        s += &format!(":{}", line + 1);
        if let Some(col) = d.col {
            s += &format!(":{}", col + 1);
        }
    }
    s += &format!(": {}", d.message);
    for hint in &d.hints {
        s += &format!("\n  hint: {hint}");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One test's own folder, removed afterwards.
    struct Dir(PathBuf);

    impl Dir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("typisch-server-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn options(args: &[&str]) -> Result<Options, String> {
        Options::parse(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn options_are_read() {
        let o = options(&["proj", "--pdf", "out.pdf", "--ppi", "300", "--main", "a/b.typ"]).unwrap();
        assert_eq!(
            o,
            Options {
                root: "proj".into(),
                main: "a/b.typ".into(),
                pdf: Some("out.pdf".into()),
                png: None,
                ppi: 300.0,
            }
        );
        assert!(options(&[]).is_err(), "no folder");
        assert!(options(&["a", "b"]).is_err(), "two folders");
        assert!(options(&["a", "--ppi", "0"]).is_err());
        assert!(options(&["a", "--pdf"]).is_err(), "no value");
        assert!(options(&["a", "--frobnicate"]).is_err());
    }

    #[test]
    fn the_version_names_typst() {
        assert!(version().contains(&format!("Typst {}", compiler::typst_version())));
        assert!(compiler::typst_version().starts_with("0."), "{}", compiler::typst_version());
    }

    #[test]
    fn a_project_is_compiled_to_pdf_and_png() {
        let dir = Dir::new("compile");
        let project = dir.0.join("project");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(project.join("main.typ"), "= One\n#pagebreak()\n= Two\n").unwrap();
        let o = Options {
            root: project,
            main: "main.typ".into(),
            pdf: Some(dir.0.join("out.pdf")),
            png: Some(dir.0.join("pages")),
            ppi: 36.0,
        };
        let outcome = run(&o).unwrap();
        assert_eq!(outcome.pages, Some(2));
        assert!(!outcome.failed());
        assert!(std::fs::read(dir.0.join("out.pdf")).unwrap().starts_with(b"%PDF"));
        for n in [1, 2] {
            let png = image::open(dir.0.join(format!("pages/page-{n}.png"))).unwrap();
            // A4 at 36 pixels per inch: half a pixel per point.
            assert_eq!((png.width(), png.height()), (298, 421));
        }
        assert_eq!(outcome.written.len(), 3);
    }

    #[test]
    fn errors_are_reported_and_nothing_is_written() {
        let dir = Dir::new("errors");
        std::fs::write(dir.0.join("main.typ"), "#unknown-function()\n").unwrap();
        let o = Options {
            root: dir.0.clone(),
            main: "main.typ".into(),
            pdf: Some(dir.0.join("out.pdf")),
            png: None,
            ppi: 144.0,
        };
        let outcome = run(&o).unwrap();
        assert!(outcome.failed());
        let error = outcome.diags.iter().find(|d| d.error).expect("an error");
        assert!(describe(error).starts_with("error: main.typ:1:2: "), "{}", describe(error));
        assert!(!dir.0.join("out.pdf").exists());
    }

    #[test]
    fn a_missing_main_file_is_an_error() {
        let dir = Dir::new("missing");
        let o = options(&[dir.0.to_str().unwrap()]).unwrap();
        assert!(run(&o).unwrap_err().contains("main.typ"));
    }

    #[test]
    fn premultiplied_pixels_become_straight() {
        let png = to_png(Image {
            size: [2, 1],
            rgba: vec![255, 255, 255, 255, 64, 0, 0, 128],
        })
        .unwrap();
        assert_eq!(png.as_raw(), &[255, 255, 255, 255, 128, 0, 0, 128]);
    }

    /// The server must build without the desktop app's window code: no egui (eframe, winit, …)
    /// in what it depends on, according to Cargo.lock.
    #[test]
    fn no_window_code_is_built_in() {
        let lock = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock")).unwrap();
        let mut deps: std::collections::HashMap<String, Vec<String>> = Default::default();
        for package in lock.split("[[package]]").skip(1) {
            let name = package.lines().find_map(|l| l.strip_prefix("name = \"")).unwrap();
            let name = name.trim_end_matches('"').to_string();
            let list = package
                .split_once("dependencies = [")
                .map_or("", |(_, rest)| rest.split(']').next().unwrap());
            // Entries are "name" or "name version" when several versions are locked.
            let list = list
                .split(',')
                .filter_map(|d| d.trim().trim_matches('"').split(' ').next())
                .filter(|d| !d.is_empty())
                .map(str::to_string);
            deps.entry(name).or_default().extend(list);
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut todo = vec!["typisch-server".to_string()];
        while let Some(name) = todo.pop() {
            if seen.insert(name.clone()) {
                todo.extend(deps.get(&name).into_iter().flatten().cloned());
            }
        }
        assert!(seen.contains("typisch-core") && seen.contains("typst"), "{seen:?}");
        for window in ["eframe", "egui", "winit", "glow", "rfd"] {
            assert!(!seen.contains(window), "the server depends on {window}");
        }
    }
}

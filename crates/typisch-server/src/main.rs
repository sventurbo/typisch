//! Typisch's server. It will show on any device what was written in the desktop app (see
//! ROADMAP.md). For now it compiles a project folder without a window, the same way the desktop
//! app does, which also proves that the shared core needs no window code.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use typisch_core::compiler::{self, Compiler, Diag, Image, Job, PageInfo, Reply};
use typisch_core::files;
use typisch_core::wake::Waker;

const USAGE: &str = "\
Usage:
  typisch-server compile <project-folder> [--main <file.typ>] [--pdf <out.pdf>] [--png <folder>] [--ppi <n>]
  typisch-server --version

compile   Compiles the project and lists its errors and warnings. --pdf writes the document as a
          PDF, --png writes every page as a PNG (page-1.png, …) at --ppi pixels per inch (144).
          --main is the file to compile, relative to the folder (main.typ).
          Give every run its own --png folder: pages from an earlier run are not removed.
          Existing files of the same name are replaced, even write-protected ones; a link is
          replaced, not followed. Write only into folders that nobody untrusted can change.

Exit code: 0 compiled, 1 the document has errors, such as an included file that cannot be read,
2 wrong arguments, a main file that cannot be read or an export that failed.";

/// How long one answer from the compiler thread may take.
const PATIENCE: Duration = Duration::from_secs(300);

fn main() -> ExitCode {
    // Not `args`, which panics on a path that is not UTF-8.
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match args.first().and_then(|a| a.to_str()) {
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
                if let Some(e) = &outcome.export_error {
                    eprintln!("typisch-server: {e}");
                }
                ExitCode::from(outcome.exit_code())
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
    fn parse(args: &[OsString]) -> Result<Self, String> {
        let mut root = None;
        let mut main = "main.typ".to_string();
        let (mut pdf, mut png, mut ppi) = (None, None, 144.0);
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            let mut value = || args.next().cloned().ok_or_else(|| format!("{} needs a value", arg.display()));
            match arg.to_str() {
                Some("--main") => main = value()?.into_string().map_err(|_| "--main needs a UTF-8 path")?,
                Some("--pdf") => pdf = Some(PathBuf::from(value()?)),
                Some("--png") => png = Some(PathBuf::from(value()?)),
                Some("--ppi") => {
                    ppi = value()?
                        .to_str()
                        .and_then(|p| p.parse().ok())
                        .filter(|p: &f32| p.is_finite() && *p > 0.0)
                        .ok_or("--ppi needs a positive number")?
                }
                Some(flag) if flag.starts_with('-') => return Err(format!("unknown option {flag}")),
                _ if root.is_some() => return Err(format!("more than one project folder: {}", arg.display())),
                _ => root = Some(PathBuf::from(arg)),
            }
        }
        let root = root.ok_or("no project folder given")?;
        // By name alone, wherever it lies: the folder may have several names.
        if png.is_some() && pdf.as_deref().is_some_and(is_page_name) {
            return Err("--pdf has the name of a page that --png writes".to_string());
        }
        Ok(Self { root, main, pdf, png, ppi })
    }
}

/// Whether the file is called like a page that `--png` writes: `page-<number>.png`, in any
/// case, because some file systems ignore it.
fn is_page_name(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    let number = name.strip_prefix("page-").and_then(|n| n.strip_suffix(".png"));
    number.is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// What a compile brought.
#[derive(Debug)]
struct Outcome {
    diags: Vec<Diag>,
    /// None: the document has errors.
    pages: Option<usize>,
    /// The files that were written, also when a later one failed.
    written: Vec<PathBuf>,
    /// Why the PDF or the pages could not all be written.
    export_error: Option<String>,
}

impl Outcome {
    fn exit_code(&self) -> u8 {
        match (self.pages, &self.export_error) {
            (_, Some(_)) => 2,
            (None, None) => 1,
            (Some(_), None) => 0,
        }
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
    let main = compiler::project_file(&root, &o.main).ok_or_else(|| format!("--main {} is not in the project folder", o.main))?;
    // A main file that cannot be read is no error in the document. Only a regular file is
    // opened: reading a named pipe would wait forever.
    let readable = std::fs::metadata(&main).and_then(|m| match m.is_file() {
        true => std::fs::read(&main).map(drop),
        false => Err(std::io::Error::other("not a regular file")),
    });
    readable.map_err(|e| format!("{}: {e}", main.display()))?;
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
            export_error: None,
        });
    };
    let mut written = Vec::new();
    let export_error = export(&compiler, &pages, o, &mut written).err();
    Ok(Outcome {
        diags,
        pages: Some(pages.len()),
        written,
        export_error,
    })
}

/// Writes the PDF and the pages the options ask for, and adds each finished file to `written`.
fn export(compiler: &Compiler, pages: &[PageInfo], o: &Options, written: &mut Vec<PathBuf>) -> Result<(), String> {
    if let Some(path) = &o.pdf {
        // Like the pages, the PDF never goes through a link to another file.
        compiler.send(Job::ExportPdf {
            path: path.clone(),
            follow_link: false,
        });
        loop {
            // Without an answer, the compiler may have replaced the file or still do so.
            let reply = receive(compiler).map_err(|e| format!("{e}; {} may have been written", path.display()))?;
            if let Reply::Exported(res) = reply {
                written.push(res.map_err(|e| format!("{}: {e}", path.display()))?);
                break;
            }
        }
    }
    if let Some(dir) = &o.png {
        write_pngs(compiler, pages, dir, o.ppi, written)?;
    }
    Ok(())
}

fn receive(compiler: &Compiler) -> Result<Reply, String> {
    compiler.rx.recv_timeout(PATIENCE).map_err(|e| match e {
        RecvTimeoutError::Timeout => "the compiler did not answer in time".to_string(),
        RecvTimeoutError::Disconnected => "the compiler stopped".to_string(),
    })
}

/// Renders every page and writes it as `page-<number>.png` into `dir`.
fn write_pngs(compiler: &Compiler, pages: &[PageInfo], dir: &Path, ppi: f32, written: &mut Vec<PathBuf>) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let scale = ppi / 72.0;
    // One page at a time, so that not all pictures wait in memory to be written.
    let request = |index: usize| {
        if let Some(page) = pages.get(index) {
            compiler.send(Job::Render {
                requests: vec![(index, page.hash, scale)],
            });
        }
    };
    request(0);
    let mut left = pages.len();
    while left > 0 {
        match receive(compiler)? {
            Reply::Rendered { index, image, .. } => {
                let path = dir.join(format!("page-{}.png", index + 1));
                let failed = |e: String| format!("{}: {e}", path.display());
                let mut png = std::io::Cursor::new(Vec::new());
                to_png(image)
                    .and_then(|p| p.write_to(&mut png, image::ImageFormat::Png).map_err(|e| e.to_string()))
                    .map_err(failed)?;
                // In one step, and never through a link to another file, such as the PDF:
                // `replace_file` would follow it.
                files::atomic_write(&path, png.get_ref()).map_err(|e| failed(e.to_string()))?;
                written.push(path);
                left -= 1;
                request(index + 1);
            }
            Reply::RenderFailed { index, error } => return Err(format!("page {} cannot be drawn: {error}", index + 1)),
            _ => {}
        }
    }
    Ok(())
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
        Options::parse(&args.iter().map(OsString::from).collect::<Vec<_>>())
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
        assert_eq!(outcome.exit_code(), 0);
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
        assert_eq!(outcome.exit_code(), 1);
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
    fn a_main_file_outside_the_project_is_refused() {
        let dir = Dir::new("outside");
        let project = dir.0.join("project");
        std::fs::create_dir_all(project.join("chapters")).unwrap();
        for file in ["other.typ", "project/main.typ", "project/chapters/one.typ"] {
            std::fs::write(dir.0.join(file), "= Text").unwrap();
        }
        let compile = |main: &str| run(&options(&[project.to_str().unwrap(), "--main", main]).unwrap());
        assert!(compile("../other.typ").is_err());
        assert!(compile(dir.0.join("other.typ").to_str().unwrap()).is_err());
        assert_eq!(compile("chapters/one.typ").unwrap().exit_code(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn an_unreadable_main_file_is_no_error_in_the_document() {
        use std::os::unix::fs::PermissionsExt;
        let dir = Dir::new("unreadable");
        let main = dir.0.join("main.typ");
        std::fs::write(&main, "= Text").unwrap();
        std::fs::set_permissions(&main, std::fs::Permissions::from_mode(0o000)).unwrap();
        // Root may read anything; the test says nothing then.
        if std::fs::read(&main).is_ok() {
            return;
        }
        assert!(run(&options(&[dir.0.to_str().unwrap()]).unwrap()).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn a_main_file_that_is_a_pipe_is_refused() {
        let dir = Dir::new("pipe");
        let made = std::process::Command::new("mkfifo").arg(dir.0.join("main.typ")).status().unwrap();
        assert!(made.success());
        let error = run(&options(&[dir.0.to_str().unwrap()]).unwrap()).unwrap_err();
        assert!(error.contains("not a regular file"), "{error}");
    }

    #[cfg(unix)]
    #[test]
    fn a_page_replaces_a_link_and_not_the_file_it_points_to() {
        let dir = Dir::new("page-link");
        std::fs::write(dir.0.join("main.typ"), "= Text").unwrap();
        std::fs::create_dir(dir.0.join("pages")).unwrap();
        let page = dir.0.join("pages/page-1.png");
        std::os::unix::fs::symlink("../out.pdf", &page).unwrap();
        let o = Options {
            root: dir.0.clone(),
            main: "main.typ".into(),
            pdf: Some(dir.0.join("out.pdf")),
            png: Some(dir.0.join("pages")),
            ppi: 36.0,
        };
        assert_eq!(run(&o).unwrap().exit_code(), 0);
        assert!(std::fs::read(dir.0.join("out.pdf")).unwrap().starts_with(b"%PDF"));
        assert!(page.symlink_metadata().unwrap().is_file());
        assert!(image::open(&page).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn the_pdf_replaces_a_link_and_not_the_file_it_points_to() {
        let dir = Dir::new("pdf-link");
        std::fs::write(dir.0.join("main.typ"), "= Text").unwrap();
        std::fs::create_dir(dir.0.join("pages")).unwrap();
        std::fs::write(dir.0.join("pages/page-1.png"), "old").unwrap();
        let pdf = dir.0.join("out.pdf");
        std::os::unix::fs::symlink("pages/page-1.png", &pdf).unwrap();
        let mut o = Options {
            root: dir.0.clone(),
            main: "main.typ".into(),
            pdf: Some(pdf.clone()),
            png: None,
            ppi: 36.0,
        };
        assert_eq!(run(&o).unwrap().exit_code(), 0);
        assert!(pdf.symlink_metadata().unwrap().is_file());
        assert_eq!(std::fs::read(dir.0.join("pages/page-1.png")).unwrap(), b"old");

        std::fs::remove_file(&pdf).unwrap();
        std::os::unix::fs::symlink("pages/page-1.png", &pdf).unwrap();
        o.png = Some(dir.0.join("pages"));
        assert_eq!(run(&o).unwrap().exit_code(), 0);
        assert!(std::fs::read(&pdf).unwrap().starts_with(b"%PDF"));
        assert!(image::open(dir.0.join("pages/page-1.png")).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn paths_need_not_be_utf_8() {
        use std::os::unix::ffi::OsStringExt;
        let odd = OsString::from_vec(b"caf\xe9".to_vec());
        assert_eq!(Options::parse(std::slice::from_ref(&odd)).unwrap().root, PathBuf::from(&odd));
        assert!(Options::parse(&["a".into(), "--main".into(), odd]).is_err());
    }

    #[test]
    fn the_pdf_is_not_replaced_by_a_page() {
        assert!(options(&["a", "--png", "out", "--pdf", "out/page-1.png"]).is_err());
        assert!(options(&["a", "--png", "out", "--pdf", "elsewhere/Page-12.PNG"]).is_err());
        assert!(options(&["a", "--png", "out", "--pdf", "out/page-1.pdf"]).is_ok());
        assert!(options(&["a", "--pdf", "page-1.png"]).is_ok(), "no pages are written");
    }

    #[test]
    fn a_failed_export_keeps_the_warnings_and_names_what_was_written() {
        let dir = Dir::new("export-fails");
        // An unknown font is a warning.
        std::fs::write(dir.0.join("main.typ"), "#set text(font: \"No Such Font\")\nText").unwrap();
        let mut o = Options {
            root: dir.0.clone(),
            main: "main.typ".into(),
            pdf: Some(dir.0.join("out.pdf")),
            png: Some(dir.0.join("pages")),
            // Larger than any picture can be.
            ppi: 1e20,
        };
        let outcome = run(&o).unwrap();
        assert_eq!(outcome.exit_code(), 2);
        assert!(outcome.export_error.as_ref().unwrap().contains("page 1"), "{outcome:?}");
        assert_eq!(outcome.written, [dir.0.join("out.pdf")]);
        assert!(outcome.diags.iter().any(|d| !d.error), "{outcome:?}");

        o.pdf = Some(dir.0.join("no/such/folder.pdf"));
        let outcome = run(&o).unwrap();
        assert_eq!((outcome.exit_code(), outcome.written.len()), (2, 0));
        assert!(outcome.diags.iter().any(|d| !d.error), "{outcome:?}");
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

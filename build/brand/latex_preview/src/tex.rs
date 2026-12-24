//! Finding the document to build, building it, and turning its pages into pictures.

use std::{
    io::Read as _,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context as _, Result, bail};

const DPI: &str = "130";
const MAX_PAGES: usize = 60;
/// The most that is read of any one source file or log.
const MAX_READ: u64 = 4 * 1024 * 1024;

/// The start of a regular file, as text. A project can hold a link to an endless device or a huge
/// file under any name, so nothing else is read, and never more than `MAX_READ`.
fn read(file: &Path) -> String {
    let mut bytes = Vec::new();
    if std::fs::metadata(file).is_ok_and(|meta| meta.is_file()) {
        if let Ok(file) = std::fs::File::open(file) {
            file.take(MAX_READ).read_to_end(&mut bytes).ok();
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Perl given to latexmk with `-e`. latexmk writes file names inside double quotes into shell
/// command lines, and some of those names come from the text of the document (a bibliography, a
/// picture, an index) and from files left in the output folder. This stops it before a name that
/// the shell would run part of: one holding a quote (34), a backtick (96) or `$(` (36, 40), or
/// ending in a backslash (92).
const LATEXMK_GUARD: &str = "\
    my $run = \\&Run_subst; my $find = \\&kpsewhich; \
    my $check = sub { for (@_) { \
        die q(semi-colon: refusing a file name that would run a command: ) . $_ . chr(10) \
            if defined && (index($_, chr(34)) >= 0 || index($_, chr(96)) >= 0 \
                || index($_, chr(36) . chr(40)) >= 0 || substr($_, -1) eq chr(92)); } }; \
    no warnings q(redefine); \
    *Run_subst = sub { $check->(@_[3 .. 5], \
        $main::Psource ? $$main::Psource : undef, \
        $main::Pdest ? $$main::Pdest : undef, \
        $main::Pbase ? $$main::Pbase : undef, \
        $main::root_filename, $main::texfile_name); goto &$run; }; \
    *kpsewhich = sub { $check->(@_); goto &$find; };";

/// Whether the folder of `document` has a `latexmkrc`: a Perl program that latexmk runs.
pub fn has_latexmkrc(document: &Path) -> bool {
    document
        .parent()
        .is_some_and(|folder| ["latexmkrc", ".latexmkrc"].iter().any(|rc| folder.join(rc).is_file()))
}

/// Whether the file is a whole document: the one with the body, wherever its class is declared
/// (many projects keep `\documentclass` in a preamble file).
fn is_document(file: &Path) -> bool {
    read(file)
        .lines()
        .any(|line| line.trim_start().starts_with("\\begin{document}"))
}

/// The file to hand to LaTeX when `file` is previewed: the one named by a
/// `% !TEX root = …` line, the file itself if it is a whole document, or else a document beside
/// it or above it (up to the project folder), preferring `main.tex`.
pub fn document_for(file: &Path, project: &Path) -> PathBuf {
    let text = read(file);
    let named = text.lines().take(10).find_map(|line| {
        let line = line.trim().strip_prefix('%')?.trim();
        let rest = line.strip_prefix("!TEX root").or_else(|| line.strip_prefix("!TeX root"))?;
        Some(file.parent()?.join(rest.trim_start().strip_prefix('=')?.trim()))
    });
    if let Some(root) = named.filter(|root| root.is_file()) {
        return root;
    }
    if is_document(file) {
        return file.to_path_buf();
    }
    for folder in file
        .ancestors()
        .skip(1)
        .take_while(|folder| folder.starts_with(project))
    {
        let main = folder.join("main.tex");
        if is_document(&main) {
            return main;
        }
        let mut documents: Vec<PathBuf> = std::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|e| e == "tex") && is_document(path))
            .collect();
        documents.sort();
        if let Some(document) = documents.into_iter().next() {
            return document;
        }
    }
    file.to_path_buf()
}

/// A program run behind the editor: on Windows, without a console window flashing up.
fn quiet(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    command
}

/// Which `latexmk` engine option the document needs. A `latexmkrc` beside it decides for itself;
/// otherwise a `% !TEX program =` line wins, then the packages used by the document and by the
/// files it inputs.
pub fn engine(document: &Path) -> Option<&'static str> {
    if has_latexmkrc(document) {
        return None;
    }
    engine_named(document)
}

/// The engine the document itself asks for.
fn engine_named(document: &Path) -> Option<&'static str> {
    let folder = document.parent()?;
    let main = read(document);
    let named = main.lines().take(10).find_map(|line| {
        let line = line.trim().strip_prefix('%')?.trim().to_ascii_lowercase();
        let rest = line
            .strip_prefix("!tex program")
            .or_else(|| line.strip_prefix("!tex ts-program"))?;
        Some(rest.trim_start().strip_prefix('=')?.trim().to_string())
    });
    match named.as_deref() {
        Some("xelatex") => return Some("-xelatex"),
        Some("lualatex") => return Some("-lualatex"),
        Some("pdflatex") => return Some("-pdf"),
        _ => {}
    }
    let mut text = main.clone();
    for line in main.lines() {
        if let Some(name) = line
            .trim_start()
            .strip_prefix("\\input{")
            .and_then(|rest| rest.split_once('}'))
        {
            let mut path = folder.join(name.0);
            if path.extension().is_none() {
                path.set_extension("tex");
            }
            text.push_str(&read(&path));
            if text.len() as u64 > MAX_READ {
                break;
            }
        }
    }
    let used: String = text
        .lines()
        .filter(|line| !line.trim_start().starts_with('%'))
        .filter(|line| line.contains("\\usepackage") || line.contains("\\setmainfont") || line.contains("\\directlua"))
        .collect();
    let has = |names: &[&str]| names.iter().any(|name| used.contains(name));
    Some(if has(&["luacode", "\\directlua", "luatexja"]) {
        "-lualatex"
    } else if has(&["fontspec", "unicode-math", "xeCJK", "polyglossia", "\\setmainfont"]) {
        "-xelatex"
    } else {
        "-pdf"
    })
}

/// The first error in a LaTeX log, with its line number if the log gives one.
pub fn first_error(log: &str) -> Option<String> {
    let lines: Vec<&str> = log.lines().collect();
    let at = lines.iter().position(|line| {
        line.starts_with('!')
            // -file-line-error style: ./main.tex:12: Undefined control sequence.
            || line.split_once(".tex:").is_some_and(|(_, rest)| {
                rest.split_once(':')
                    .is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            })
    })?;
    let mut message = lines[at].trim_start_matches('!').trim().to_string();
    if let Some(context) = lines[at + 1..]
        .iter()
        .take(12)
        .find(|line| line.starts_with("l."))
    {
        message.push('\n');
        message.push_str(context);
    }
    Some(message)
}

#[derive(Debug)]
pub struct Built {
    /// one PNG per page
    pub pages: Vec<Vec<u8>>,
    pub pdf: PathBuf,
    /// set when LaTeX reported an error but still produced pages
    pub error: Option<String>,
}

fn installed(program: &str) -> bool {
    quiet(program).arg("--version").output().is_ok()
}

/// Builds `document` into `out`. Runs the user's own LaTeX, so shell escape stays off.
/// A `latexmkrc` in the project is a program, so it runs only when `trusted`.
pub fn build(document: &Path, out: &Path, trusted: bool) -> Result<Built> {
    std::fs::create_dir_all(out)?;
    let folder = document.parent().context("the document has no folder")?;
    let name = document.file_name().context("the document has no name")?;
    let stem = document.file_stem().unwrap_or_default();
    let skip_rc = !trusted && has_latexmkrc(document);
    let mut command = if installed("latexmk") {
        let mut command = quiet("latexmk");
        if skip_rc {
            // -norc leaves every rc file unread, the project's among them
            command.arg("-norc").args(engine_named(document));
        } else {
            command.args(engine(document));
        }
        command
            .args(["-interaction=nonstopmode", "-file-line-error", "-f"])
            .arg(format!("-outdir={}", out.display()));
        // cmd.exe runs nothing from inside quotes, and names there cannot hold one
        if cfg!(not(windows)) {
            command.args(["-e", LATEXMK_GUARD]);
        }
        command
    } else if installed("tectonic") {
        let mut command = quiet("tectonic");
        command.args(["--keep-logs", "--outdir"]).arg(out);
        command
    } else {
        bail!(
            "No LaTeX found. Install it and save again:\n\
             Debian or Ubuntu:  sudo apt install latexmk texlive-latex-extra poppler-utils\n\
             Fedora:  sudo dnf install latexmk texlive-scheme-medium poppler-utils\n\
             macOS:  brew install --cask mactex-no-gui && brew install poppler"
        );
    };
    // not with_extension: a name like report.v2.tex keeps its middle
    let pdf = PathBuf::from(format!("{}.pdf", out.join(stem).display()));
    std::fs::remove_file(&pdf).ok();
    // `./`: a name starting with `-` must not be taken as an option (latexmk would run one)
    let output = command.arg(Path::new(".").join(name)).current_dir(folder).output()?;
    let log = read(Path::new(&format!("{}.log", out.join(stem).display())));
    let error = (!output.status.success()).then(|| {
        first_error(&log).unwrap_or_else(|| {
            let text = String::from_utf8_lossy(&output.stderr);
            text.lines().rev().take(8).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n")
        })
    });
    if !pdf.is_file() {
        bail!(error.unwrap_or_else(|| "LaTeX produced no PDF".into()));
    }
    if !installed_pdftoppm() {
        bail!(
            "The PDF is built, but showing it needs poppler:\n\
             sudo apt install poppler-utils   (macOS: brew install poppler)\n{}",
            pdf.display()
        );
    }
    let prefix = out.join("page");
    for old in page_files(out) {
        std::fs::remove_file(old).ok();
    }
    let status = quiet("pdftoppm")
        .args(["-png", "-r", DPI, "-l", &MAX_PAGES.to_string()])
        .arg(&pdf)
        .arg(&prefix)
        .status()?;
    anyhow::ensure!(status.success(), "could not draw the PDF's pages");
    let pages = page_files(out)
        .into_iter()
        .map(std::fs::read)
        .collect::<std::io::Result<Vec<_>>>()?;
    let error = error.or_else(|| {
        skip_rc.then(|| "latexmkrc was not run: it is a program, and this folder is not trusted".to_string())
    });
    Ok(Built { pages, pdf, error })
}

fn installed_pdftoppm() -> bool {
    quiet("pdftoppm").arg("-v").output().is_ok()
}

fn page_files(out: &Path) -> Vec<PathBuf> {
    let mut pages: Vec<PathBuf> = std::fs::read_dir(out)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("page-") && name.ends_with(".png"))
        })
        .collect();
    // pdftoppm pads the numbers to equal width, so names sort in page order
    pages.sort();
    pages
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_documents_and_builds() {
        let project = std::env::temp_dir().join(format!("sc tex {}", std::process::id()));
        let parts = project.join("chapters");
        std::fs::create_dir_all(&parts).unwrap();
        let main = project.join("main.tex");
        std::fs::write(&main, "\\documentclass{article}\n\\begin{document}\n\\input{chapters/one}\n\\newpage\nTwo.\n\\end{document}\n").unwrap();
        std::fs::write(parts.join("one.tex"), "One.\n").unwrap();
        std::fs::write(parts.join("two.tex"), "% !TEX root = ../main.tex\nx\n").unwrap();
        assert_eq!(document_for(&main, &project), main);
        // the class declared in a preamble, as in many papers
        let paper = project.join("paper");
        std::fs::create_dir_all(&paper).unwrap();
        std::fs::write(paper.join("preamble.tex"), "\\documentclass{article}\n").unwrap();
        std::fs::write(paper.join("main.tex"), "\\input{preamble}\n\\begin{document}\nx\n\\end{document}\n").unwrap();
        assert_eq!(document_for(&paper.join("main.tex"), &project), paper.join("main.tex"));
        assert_eq!(document_for(&paper.join("preamble.tex"), &project), paper.join("main.tex"));
        assert_eq!(document_for(&parts.join("one.tex"), &project), main);
        assert_eq!(document_for(&parts.join("two.tex"), &project).canonicalize().unwrap(), main.canonicalize().unwrap());

        assert_eq!(engine(&main), Some("-pdf"));
        std::fs::write(paper.join("preamble.tex"), "\\documentclass{article}\n\\usepackage{fontspec}\n").unwrap();
        assert_eq!(engine(&paper.join("main.tex")), Some("-xelatex"));
        assert_eq!(build(&paper.join("main.tex"), &project.join("xe"), true).unwrap().pages.len(), 1);
        std::fs::write(paper.join("latexmkrc"), "").unwrap();
        assert_eq!(engine(&paper.join("main.tex")), None);

        let out = project.join("out");
        let built = build(&main, &out, true).unwrap();
        assert_eq!(built.pages.len(), 2);
        assert!(built.error.is_none(), "{:?}", built.error);
        assert!(built.pages[0].starts_with(b"\x89PNG"));

        std::fs::write(parts.join("one.tex"), "One \\nosuchthing.\n").unwrap();
        let built = build(&main, &out, true).unwrap();
        let error = built.error.unwrap();
        assert!(error.contains("Undefined control sequence") && error.contains("l.1"), "{error}");
        std::fs::remove_dir_all(project).unwrap();
    }

    fn fresh(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("sc-tex-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn page(body: &str) -> String {
        format!("\\documentclass{{article}}\\usepackage{{makeidx}}\\usepackage{{graphicx}}\\makeindex\n\\begin{{document}}\nx{body}\n\\end{{document}}\n")
    }

    #[cfg(unix)]
    #[test]
    fn names_in_a_project_run_nothing() {
        // a file name that latexmk would read as an option
        for (n, name) in ["-pdflatex=id>pwned;.tex", "-pdflatex=touch pwned %O %S.tex"].iter().enumerate() {
            let folder = fresh(&format!("dash{n}"));
            std::fs::write(folder.join(name), page("")).unwrap();
            let _ = build(&folder.join(name), &folder.join("out"), true);
            assert!(!folder.join("pwned").exists(), "{name}");
            std::fs::remove_dir_all(folder).unwrap();
        }
        // names taken from the text of the document
        for (n, body) in [
            "\\cite{a}\\bibliography{$(touch${IFS}pwned)}\\bibliographystyle{plain}",
            "\\cite{a}\\bibliography{`touch${IFS}pwned`}\\bibliographystyle{plain}",
            "\\includegraphics{x$(touch${IFS}pwned).eps}",
        ]
        .iter()
        .enumerate()
        {
            let folder = fresh(&format!("name{n}"));
            std::fs::write(folder.join("x$(touch${IFS}pwned).eps"), "").unwrap();
            std::fs::write(folder.join("main.tex"), page(body)).unwrap();
            let _ = build(&folder.join("main.tex"), &folder.join("out"), true);
            assert!(!folder.join("pwned").exists(), "{body}");
            std::fs::remove_dir_all(folder).unwrap();
        }
    }

    #[test]
    fn a_latexmkrc_runs_only_in_a_trusted_folder() {
        let folder = fresh("rc");
        let main = folder.join("main.tex");
        std::fs::write(&main, page("")).unwrap();
        std::fs::write(folder.join("latexmkrc"), "open(F, '>', 'ran') and close(F);\n").unwrap();
        let built = build(&main, &folder.join("out"), false).unwrap();
        assert!(!folder.join("ran").exists());
        assert_eq!(built.pages.len(), 1);
        assert!(built.error.unwrap().contains("not trusted"));
        let built = build(&main, &folder.join("out2"), true).unwrap();
        assert!(folder.join("ran").exists());
        assert!(built.error.is_none());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_an_endless_file_is_not_read() {
        let folder = fresh("zero");
        std::os::unix::fs::symlink("/dev/zero", folder.join("main.tex")).unwrap();
        std::fs::write(folder.join("part.tex"), "x\n").unwrap();
        assert_eq!(document_for(&folder.join("part.tex"), &folder), folder.join("part.tex"));
        assert_eq!(document_for(&folder.join("main.tex"), &folder), folder.join("main.tex"));
        assert_eq!(engine(&folder.join("main.tex")), Some("-pdf"));
        std::fs::remove_dir_all(folder).unwrap();
    }
}

//! Finding the document to build, building it, and turning its pages into pictures.

use std::{
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context as _, Result, bail};

const DPI: &str = "130";
const MAX_PAGES: usize = 60;

fn has_class(file: &Path) -> bool {
    std::fs::read_to_string(file).is_ok_and(|text| {
        text.lines()
            .any(|line| line.trim_start().starts_with("\\documentclass"))
    })
}

/// The file to hand to LaTeX when `file` is previewed: the one named by a
/// `% !TEX root = …` line, the file itself if it is a whole document, or else a document beside
/// it or above it (up to the project folder), preferring `main.tex`.
pub fn document_for(file: &Path, project: &Path) -> PathBuf {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let named = text.lines().take(10).find_map(|line| {
        let line = line.trim().strip_prefix('%')?.trim();
        let rest = line.strip_prefix("!TEX root").or_else(|| line.strip_prefix("!TeX root"))?;
        Some(file.parent()?.join(rest.trim_start().strip_prefix('=')?.trim()))
    });
    if let Some(root) = named.filter(|root| root.is_file()) {
        return root;
    }
    if has_class(file) {
        return file.to_path_buf();
    }
    for folder in file
        .ancestors()
        .skip(1)
        .take_while(|folder| folder.starts_with(project))
    {
        let main = folder.join("main.tex");
        if has_class(&main) {
            return main;
        }
        let mut documents: Vec<PathBuf> = std::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|e| e == "tex") && has_class(path))
            .collect();
        documents.sort();
        if let Some(document) = documents.into_iter().next() {
            return document;
        }
    }
    file.to_path_buf()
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
    Command::new(program).arg("--version").output().is_ok()
}

/// Builds `document` into `out`. Runs the user's own LaTeX, so shell escape stays off.
pub fn build(document: &Path, out: &Path) -> Result<Built> {
    std::fs::create_dir_all(out)?;
    let folder = document.parent().context("the document has no folder")?;
    let name = document.file_name().context("the document has no name")?;
    let stem = document.file_stem().unwrap_or_default();
    let mut command = if installed("latexmk") {
        let mut command = Command::new("latexmk");
        command
            .args(["-pdf", "-interaction=nonstopmode", "-file-line-error", "-f"])
            .arg(format!("-outdir={}", out.display()));
        command
    } else if installed("tectonic") {
        let mut command = Command::new("tectonic");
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
    let output = command.arg(name).current_dir(folder).output()?;
    let log = std::fs::read(format!("{}.log", out.join(stem).display()))
        .map(|log| String::from_utf8_lossy(&log).into_owned())
        .unwrap_or_default();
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
    let status = Command::new("pdftoppm")
        .args(["-png", "-r", DPI, "-l", &MAX_PAGES.to_string()])
        .arg(&pdf)
        .arg(&prefix)
        .status()?;
    anyhow::ensure!(status.success(), "could not draw the PDF's pages");
    let pages = page_files(out)
        .into_iter()
        .map(std::fs::read)
        .collect::<std::io::Result<Vec<_>>>()?;
    Ok(Built { pages, pdf, error })
}

fn installed_pdftoppm() -> bool {
    Command::new("pdftoppm").arg("-v").output().is_ok()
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
        assert_eq!(document_for(&parts.join("one.tex"), &project), main);
        assert_eq!(document_for(&parts.join("two.tex"), &project).canonicalize().unwrap(), main.canonicalize().unwrap());

        let out = project.join("out");
        let built = build(&main, &out).unwrap();
        assert_eq!(built.pages.len(), 2);
        assert!(built.error.is_none(), "{:?}", built.error);
        assert!(built.pages[0].starts_with(b"\x89PNG"));

        std::fs::write(parts.join("one.tex"), "One \\nosuchthing.\n").unwrap();
        let built = build(&main, &out).unwrap();
        let error = built.error.unwrap();
        assert!(error.contains("Undefined control sequence") && error.contains("l.1"), "{error}");
        std::fs::remove_dir_all(project).unwrap();
    }
}

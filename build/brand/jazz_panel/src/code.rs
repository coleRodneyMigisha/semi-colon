//! The text side of the Jazz panel, with no editor in it: what to show, what changed, and what
//! kind of word each piece of a line is, for colours.

use std::{io::Read as _, path::Path};

/// Jazz's first line in the Python file: "# Made by Jazz from age.jazz. Changes here are replaced; ...".
const HEADER: &str = "# Made by Jazz from ";

/// The most that is read of the Python file: far more than a spoken program comes to.
const MAX_BYTES: u64 = 256 * 1024;

/// The Python file's text. Only a regular file is read (a project can hold a link to an endless
/// device, or a pipe that never answers), and only its first `MAX_BYTES`.
pub fn read_python(path: &Path) -> Option<String> {
    if !std::fs::metadata(path).ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path).ok()?.take(MAX_BYTES).read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// The lines to show: the file without Jazz's header line, which the panel does not need.
pub fn shown_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    if lines.first().is_some_and(|first| first.starts_with(HEADER)) {
        lines.remove(0);
    }
    lines
}

/// Which lines of `new` are new or different from the same line of `old`.
pub fn changed_lines(old: &[String], new: &[String]) -> Vec<bool> {
    new.iter()
        .enumerate()
        .map(|(index, line)| old.get(index) != Some(line))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Plain,
    Keyword,
    Builtin,
    Text,
    Number,
    Note,
}

const KEYWORDS: &[&str] = &[
    "and", "as", "break", "class", "continue", "def", "elif", "else", "False", "for", "from", "if",
    "import", "in", "is", "lambda", "None", "not", "or", "pass", "return", "True", "while", "with",
];
const BUILTINS: &[&str] = &["print", "range", "len", "input", "int", "float", "str", "list"];

/// A line cut into pieces of one kind each. Joined back together they give the line exactly.
pub fn pieces(line: &str) -> Vec<(Kind, String)> {
    let chars: Vec<char> = line.chars().collect();
    let mut out: Vec<(Kind, String)> = Vec::new();
    let mut push = |kind: Kind, text: String| match out.last_mut() {
        Some((last, so_far)) if *last == kind && kind == Kind::Plain => so_far.push_str(&text),
        _ => out.push((kind, text)),
    };
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        let start = at;
        if c == '#' {
            push(Kind::Note, chars[at..].iter().collect());
            break;
        } else if c == '\'' || c == '"' {
            at += 1;
            while at < chars.len() && chars[at] != c {
                at += if chars[at] == '\\' { 2 } else { 1 };
            }
            at = (at + 1).min(chars.len());
            push(Kind::Text, chars[start..at].iter().collect());
        } else if c.is_ascii_digit() {
            while at < chars.len() && (chars[at].is_ascii_alphanumeric() || chars[at] == '.') {
                at += 1;
            }
            push(Kind::Number, chars[start..at].iter().collect());
        } else if c.is_alphabetic() || c == '_' {
            while at < chars.len() && (chars[at].is_alphanumeric() || chars[at] == '_') {
                at += 1;
            }
            let word: String = chars[start..at].iter().collect();
            let kind = if KEYWORDS.contains(&word.as_str()) {
                Kind::Keyword
            } else if BUILTINS.contains(&word.as_str()) {
                Kind::Builtin
            } else {
                Kind::Plain
            };
            push(kind, word);
        } else {
            at += 1;
            push(Kind::Plain, c.to_string());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &[&str]) -> Vec<String> {
        text.iter().map(|line| line.to_string()).collect()
    }

    #[test]
    fn the_header_line_is_hidden_and_nothing_else() {
        let file = "# Made by Jazz from age.jazz. Changes here are replaced; change the Jazz program instead.\nage = 17\n# my note\n";
        assert_eq!(shown_lines(file), lines(&["age = 17", "# my note"]));
        assert_eq!(shown_lines("# my note\nx = 1\n"), lines(&["# my note", "x = 1"]));
        assert!(shown_lines("").is_empty());
    }

    #[test]
    fn new_and_different_lines_are_marked() {
        let old = lines(&["age = 17", "if age < 18:", "    print('child')"]);
        let new = lines(&["age = 17", "if age < 18:", "    print('child')", "else:", "    print('adult')"]);
        assert_eq!(changed_lines(&old, &new), vec![false, false, false, true, true]);
        assert_eq!(changed_lines(&new, &new), vec![false; 5]);
        assert_eq!(changed_lines(&[], &lines(&["x = 1"])), vec![true]);
        let edited = lines(&["age = 9", "if age < 18:"]);
        assert_eq!(changed_lines(&old, &edited), vec![true, false]);
    }

    #[test]
    fn pieces_give_the_line_back_and_name_each_kind() {
        let line = "    if age < 18: print('child, # not a note') # a note";
        let cut = pieces(line);
        assert_eq!(cut.iter().map(|(_, text)| text.as_str()).collect::<String>(), line);
        let kinds: Vec<(Kind, &str)> = cut.iter().map(|(kind, text)| (*kind, text.as_str())).collect();
        assert!(kinds.contains(&(Kind::Keyword, "if")));
        assert!(kinds.contains(&(Kind::Number, "18")));
        assert!(kinds.contains(&(Kind::Builtin, "print")));
        assert!(kinds.contains(&(Kind::Text, "'child, # not a note'")));
        assert_eq!(kinds.last(), Some(&(Kind::Note, "# a note")));
        assert!(kinds.contains(&(Kind::Plain, " age < ")));
    }

    #[cfg(unix)]
    #[test]
    fn only_a_real_file_is_read_and_not_all_of_a_huge_one() {
        let folder = std::env::temp_dir().join(format!("sc-jazz-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::os::unix::fs::symlink("/dev/zero", folder.join("zero.py")).unwrap();
        assert!(std::process::Command::new("mkfifo").arg(folder.join("pipe.py")).status().unwrap().success());
        std::fs::write(folder.join("big.py"), "x = 1\n".repeat(200_000)).unwrap();
        std::fs::write(folder.join("age.py"), "age = 17\n").unwrap();
        assert_eq!(read_python(&folder.join("zero.py")), None);
        assert_eq!(read_python(&folder.join("pipe.py")), None);
        assert_eq!(read_python(&folder.join("big.py")).unwrap().len(), MAX_BYTES as usize);
        assert_eq!(read_python(&folder.join("age.py")).as_deref(), Some("age = 17\n"));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn odd_lines_do_not_break_it() {
        for line in ["print('unclosed", "x = 'a\\'b'", "", "    ", "ünïcode = 'ü'", "2.5e3", "\"", "\\"] {
            assert_eq!(pieces(line).iter().map(|(_, t)| t.as_str()).collect::<String>(), line);
        }
        assert_eq!(pieces("total_2 = 0")[0], (Kind::Plain, "total_2 = ".to_string()));
    }
}

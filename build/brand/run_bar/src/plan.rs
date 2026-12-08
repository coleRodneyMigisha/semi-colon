//! How to run and debug a file. Paths reach the shell through environment variables, so spaces
//! and quotes in names need no escaping.

use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash as _, Hasher as _},
    path::{Path, PathBuf},
};

#[derive(Debug, PartialEq)]
pub struct Command {
    pub line: &'static str,
    pub env: Vec<(&'static str, String)>,
    pub cwd: PathBuf,
}

#[derive(Debug, PartialEq)]
pub enum Debug {
    /// debug this file with an adapter that reads source
    Script { adapter: &'static str, program: PathBuf },
    /// compile first, then debug the program that makes
    Compiled { build: Command, program: PathBuf },
    /// the cargo project: the editor works out which program was built
    Cargo { dir: PathBuf },
    /// the Java adapter finds the main class itself
    Java,
}

#[derive(Debug)]
pub struct Plan {
    pub run: Command,
    pub debug: Option<Debug>,
}

/// The nearest folder at or above the file, up to the project root, that holds `name`.
fn find_up(file: &Path, root: &Path, name: &str) -> Option<PathBuf> {
    file.ancestors()
        .skip(1)
        .take_while(|folder| folder.starts_with(root))
        .find(|folder| folder.join(name).exists())
        .map(Path::to_path_buf)
}

fn program_for(file: &Path, scratch: &Path) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    file.hash(&mut hasher);
    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
    scratch.join(format!("{stem}-{:x}", hasher.finish()))
}

/// `root` is the project folder; `scratch` is where compiled programs go.
pub fn plan(file: &Path, root: &Path, scratch: &Path) -> Option<Plan> {
    let folder = file.parent()?.to_path_buf();
    let path = |path: &Path| path.to_string_lossy().into_owned();
    let here = |line: &'static str, mut env: Vec<(&'static str, String)>| {
        env.push(("SC_FILE", path(file)));
        Command {
            line,
            env,
            cwd: folder.clone(),
        }
    };
    let script = |adapter| {
        Some(Debug::Script {
            adapter,
            program: file.to_path_buf(),
        })
    };
    let compiled = |compile: &'static str, run: &'static str| {
        let program = program_for(file, scratch);
        let env = vec![("SC_OUT", path(&program))];
        Plan {
            run: here(run, env.clone()),
            debug: Some(Debug::Compiled {
                build: here(compile, env),
                program,
            }),
        }
    };
    let extension = file.extension()?.to_str()?.to_ascii_lowercase();
    Some(match extension.as_str() {
        "py" => {
            let python = [".venv", "venv", "env"]
                .iter()
                .find_map(|name| {
                    let found = find_up(file, root, name)?.join(name).join("bin/python");
                    found.exists().then(|| path(&found))
                })
                .unwrap_or_else(|| "python3".to_string());
            Plan {
                run: here("\"$SC_PYTHON\" \"$SC_FILE\"", vec![("SC_PYTHON", python)]),
                debug: script("Debugpy"),
            }
        }
        "js" | "mjs" | "cjs" => Plan {
            run: here("node \"$SC_FILE\"", Vec::new()),
            debug: script("JavaScript"),
        },
        "ts" | "mts" | "cts" => {
            let tsx = find_up(file, root, "node_modules/.bin/tsx")
                .map(|folder| path(&folder.join("node_modules/.bin/tsx")));
            Plan {
                run: match tsx {
                    Some(tsx) => here("\"$SC_TSX\" \"$SC_FILE\"", vec![("SC_TSX", tsx)]),
                    None => here("node --experimental-strip-types \"$SC_FILE\"", Vec::new()),
                },
                debug: script("JavaScript"),
            }
        }
        "c" => compiled(
            "mkdir -p \"$(dirname \"$SC_OUT\")\" && cc -g \"$SC_FILE\" -o \"$SC_OUT\" -lm",
            "mkdir -p \"$(dirname \"$SC_OUT\")\" && cc -g \"$SC_FILE\" -o \"$SC_OUT\" -lm && \"$SC_OUT\"",
        ),
        "cpp" | "cc" | "cxx" => compiled(
            "mkdir -p \"$(dirname \"$SC_OUT\")\" && c++ -std=c++20 -g \"$SC_FILE\" -o \"$SC_OUT\"",
            "mkdir -p \"$(dirname \"$SC_OUT\")\" && c++ -std=c++20 -g \"$SC_FILE\" -o \"$SC_OUT\" && \"$SC_OUT\"",
        ),
        "rs" => match find_up(file, root, "Cargo.toml") {
            Some(dir) => Plan {
                run: Command {
                    line: "cargo run",
                    env: Vec::new(),
                    cwd: dir.clone(),
                },
                debug: Some(Debug::Cargo { dir }),
            },
            None => compiled(
                "mkdir -p \"$(dirname \"$SC_OUT\")\" && rustc -g \"$SC_FILE\" -o \"$SC_OUT\"",
                "mkdir -p \"$(dirname \"$SC_OUT\")\" && rustc -g \"$SC_FILE\" -o \"$SC_OUT\" && \"$SC_OUT\"",
            ),
        },
        "java" => Plan {
            run: match find_up(file, root, "pom.xml") {
                Some(dir) => Command {
                    line: "mvn -q compile exec:java",
                    env: Vec::new(),
                    cwd: dir,
                },
                None => here("java \"$SC_FILE\"", Vec::new()),
            },
            debug: Some(Debug::Java),
        },
        "r" => Plan {
            run: here("Rscript \"$SC_FILE\"", Vec::new()),
            debug: None,
        },
        "sh" | "bash" => Plan {
            run: here("bash \"$SC_FILE\"", Vec::new()),
            debug: None,
        },
        "go" => Plan {
            run: here("go run \"$SC_FILE\"", Vec::new()),
            debug: script("Delve"),
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans() {
        let root = std::env::temp_dir().join(format!("sc-plan-{}", std::process::id()));
        let scratch = root.join("out");
        std::fs::create_dir_all(root.join("app/src")).unwrap();
        std::fs::create_dir_all(root.join(".venv/bin")).unwrap();
        std::fs::write(root.join(".venv/bin/python"), "").unwrap();
        std::fs::write(root.join("app/Cargo.toml"), "").unwrap();

        let python = plan(&root.join("app/main.py"), &root, &scratch).unwrap();
        assert!(python.run.env.iter().any(|(k, v)| *k == "SC_PYTHON" && v.ends_with(".venv/bin/python")));
        assert_eq!(python.run.cwd, root.join("app"));

        let rust = plan(&root.join("app/src/main.rs"), &root, &scratch).unwrap();
        assert_eq!((rust.run.line, rust.run.cwd), ("cargo run", root.join("app")));

        let loose = plan(&root.join("a b.c"), &root, &scratch).unwrap();
        let Some(Debug::Compiled { program, build }) = loose.debug else { panic!() };
        assert!(program.starts_with(&scratch));
        assert!(build.line.contains("cc -g"));
        assert_ne!(program_for(&root.join("x/a.c"), &scratch), program_for(&root.join("y/a.c"), &scratch));

        // the commands really do run, spaces and all
        std::fs::write(root.join("a b.c"), "#include <stdio.h>\nint main(void){puts(\"hi from c\");return 0;}\n").unwrap();
        std::fs::write(root.join("s t.sh"), "echo hi from sh\n").unwrap();
        for (name, expected) in [("a b.c", "hi from c\n"), ("s t.sh", "hi from sh\n")] {
            let command = plan(&root.join(name), &root, &scratch).unwrap().run;
            let output = std::process::Command::new("sh")
                .arg("-c")
                .arg(command.line)
                .envs(command.env)
                .current_dir(command.cwd)
                .output()
                .unwrap();
            assert_eq!(String::from_utf8_lossy(&output.stdout), expected, "{output:?}");
        }
        assert!(plan(&root.join("notes.txt"), &root, &scratch).is_none());
        // nothing above the project is considered
        assert_eq!(find_up(&root.join("app/main.py"), &root.join("app"), ".venv"), None);
        std::fs::remove_dir_all(root).unwrap();
    }
}

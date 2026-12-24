//! How to run and debug a file. Paths reach the shell through environment variables, so spaces
//! and quotes in names need no escaping. Commands are for the user's shell on Linux and macOS,
//! and for PowerShell on Windows.

use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash as _, Hasher as _},
    io::Read as _,
    path::{Path, PathBuf},
};

const WINDOWS: bool = cfg!(windows);

/// The Unix command, or its PowerShell equivalent on Windows.
fn shell(unix: &str, windows: &str) -> String {
    if WINDOWS { windows } else { unix }.to_string()
}

/// PowerShell has no `&&` in the version every Windows ships with.
fn then(first: &str, next: &str) -> String {
    if WINDOWS {
        format!("{first}; if ($LASTEXITCODE -eq 0) {{ {next} }}")
    } else {
        format!("{first} && {next}")
    }
}

/// Make the folder the program goes in, then compile with the first compiler found.
fn with_compiler(names: &[&str], arguments: &str) -> String {
    let list = names.join(", ");
    format!(
        "$null = New-Item -ItemType Directory -Force (Split-Path $env:SC_OUT); \
         $compiler = Get-Command {list} -ErrorAction SilentlyContinue | Select-Object -First 1; \
         if (-not $compiler) {{ Write-Host 'No compiler found. Install one with: winget install -e --id BrechtSanders.WinLibs.POSIX.UCRT  (then restart semi-colon)'; exit 1 }}; \
         & $compiler.Source {arguments}"
    )
}

#[derive(Debug, PartialEq)]
pub struct Command {
    pub line: String,
    pub env: Vec<(String, String)>,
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
    /// a .NET project: the C# extension works out which program was built
    DotNet { dir: PathBuf, project: PathBuf },
    /// the Java adapter finds the main class itself
    Java,
}

#[derive(Debug)]
pub struct Plan {
    pub run: Command,
    pub debug: Option<Debug>,
}

/// The start of a regular file (at most 4 MB), or nothing. A project can hold a link to an endless
/// device under any name, and ▶ looks inside the files beside the one you run.
fn read(file: &Path) -> Option<String> {
    if !std::fs::metadata(file).ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    std::fs::File::open(file).ok()?.take(4 * 1024 * 1024).read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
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
    let suffix = std::env::consts::EXE_SUFFIX;
    scratch.join(format!("{stem}-{:x}{suffix}", hasher.finish()))
}

/// The outermost folder at or above the file that holds `name`: where a CMake project starts.
fn find_top(file: &Path, root: &Path, name: &str) -> Option<PathBuf> {
    file.ancestors()
        .skip(1)
        .take_while(|folder| folder.starts_with(root))
        .filter(|folder| folder.join(name).is_file())
        .last()
        .map(Path::to_path_buf)
}

fn files_in(folder: &Path, extensions: &[&str]) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| extensions.contains(&e.to_ascii_lowercase().as_str()))
        })
        .collect();
    found.sort();
    found
}

/// Whether a C or C++ source file defines `main` (comments and strings do not count).
fn has_main(file: &Path) -> bool {
    let Some(text) = read(file) else {
        return false;
    };
    let mut code = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '/' if chars.peek() == Some(&'/') => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
                code.push(' ');
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut last = ' ';
                for c in chars.by_ref() {
                    if last == '*' && c == '/' {
                        break;
                    }
                    last = c;
                }
                code.push(' ');
            }
            '"' | '\'' => {
                while let Some(next) = chars.next() {
                    if next == '\\' {
                        chars.next();
                    } else if next == c || next == '\n' {
                        break;
                    }
                }
                code.push(' ');
            }
            _ => code.push(c),
        }
    }
    let word = |c: char| c.is_alphanumeric() || c == '_';
    code.match_indices("main").any(|(at, _)| {
        let before = code[..at].trim_end();
        let after = code[at + 4..].trim_start();
        after.starts_with('(')
            && before.len() < at
            && ["int", "void", "auto"].iter().any(|kind| {
                before
                    .strip_suffix(kind)
                    .is_some_and(|rest| !rest.ends_with(word))
            })
    })
}

/// The files that make up the program the open file belongs to, the one with `main` first:
/// that file and every file beside it which has no `main` of its own.
fn program_sources(file: &Path, extensions: &[&str]) -> Vec<PathBuf> {
    let Some(folder) = file.parent() else {
        return vec![file.to_path_buf()];
    };
    let (mains, others): (Vec<_>, Vec<_>) = files_in(folder, extensions)
        .into_iter()
        .partition(|path| has_main(path));
    let main = if has_main(file) {
        file.to_path_buf()
    } else if let [only] = mains.as_slice() {
        only.clone()
    } else {
        return vec![file.to_path_buf()];
    };
    std::iter::once(main)
        .chain(others.into_iter().filter(|path| path != file || !has_main(file)))
        .collect()
}

/// The programs named by `add_executable` in a CMake file.
fn cmake_programs(list: &str) -> Vec<String> {
    let text: String = list
        .lines()
        .map(|line| line.split('#').next().unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n");
    let first_word = |command: &str| {
        let lower = text.to_ascii_lowercase();
        lower
            .match_indices(command)
            .filter_map(|(at, _)| {
                let rest = text[at + command.len()..].trim_start().strip_prefix('(')?;
                rest.split(|c: char| c.is_whitespace() || c == ')')
                    .find(|word| !word.is_empty())
                    .map(str::to_string)
            })
            .collect::<Vec<_>>()
    };
    let project = first_word("project").into_iter().next().unwrap_or_default();
    first_word("add_executable")
        .into_iter()
        .map(|name| name.replace("${PROJECT_NAME}", &project))
        .filter(|name| !name.is_empty() && !name.contains('$'))
        .collect()
}

const MAKE: &str = r#"sh -c 'make && if grep -qs "^run[ ]*:" Makefile makefile GNUmakefile; then make run; else p=$(find . -maxdepth 2 -type f -perm -u+x ! -name "*.*" -exec ls -t {} + | head -n 1); if [ -n "$p" ]; then "$p"; else echo "make finished; no program to run was found"; fi; fi'"#;

const MAKE_WINDOWS: &str = r#"$make = Get-Command make, mingw32-make -ErrorAction SilentlyContinue | Select-Object -First 1; if (-not $make) { Write-Host 'make was not found'; exit 1 }; & $make.Source; if ($LASTEXITCODE -eq 0) { $files = Get-ChildItem -File | Where-Object { $_.Name -in 'Makefile', 'GNUmakefile' }; if ($files | Select-String -Quiet -Pattern '^run[ ]*:') { & $make.Source run } else { $program = Get-ChildItem -Recurse -Depth 1 -Filter *.exe | Sort-Object LastWriteTime -Descending | Select-Object -First 1; if ($program) { & $program.FullName } else { Write-Host 'make finished; no program to run was found' } } }"#;

/// A C or C++ file: its CMake project, its Makefile, or the sources beside it.
fn native(file: &Path, root: &Path, scratch: &Path, cpp: bool) -> Option<Plan> {
    let path = |path: &Path| path.to_string_lossy().into_owned();
    let stem = file.file_stem()?.to_string_lossy().into_owned();

    if let Some(project) = find_top(file, root, "CMakeLists.txt") {
        let build = program_for(&project, scratch);
        let mut names = Vec::new();
        for folder in file.ancestors().skip(1).take_while(|f| f.starts_with(&project)) {
            if let Some(list) = read(&folder.join("CMakeLists.txt")) {
                names.extend(cmake_programs(&list));
            }
        }
        let name = names.iter().find(|name| **name == stem).or(names.first());
        let program = name.map(|name| {
            build
                .join("bin")
                .join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
        });
        let compile = then(
            &shell(
                "cmake -S \"$SC_PROJECT\" -B \"$SC_BUILD\" -DCMAKE_BUILD_TYPE=Debug -DCMAKE_EXPORT_COMPILE_COMMANDS=ON -DCMAKE_RUNTIME_OUTPUT_DIRECTORY=\"$SC_BUILD/bin\"",
                "cmake -S $env:SC_PROJECT -B $env:SC_BUILD -DCMAKE_BUILD_TYPE=Debug \"-DCMAKE_RUNTIME_OUTPUT_DIRECTORY=$env:SC_BUILD/bin\" \"-DCMAKE_RUNTIME_OUTPUT_DIRECTORY_DEBUG=$env:SC_BUILD/bin\"",
            ),
            &shell("cmake --build \"$SC_BUILD\"", "cmake --build $env:SC_BUILD"),
        );
        // Without Visual Studio, CMake on Windows needs to be told to use the MinGW compiler.
        let compile = if WINDOWS {
            format!(
                "if (-not $env:CMAKE_GENERATOR -and -not (Test-Path \"${{env:ProgramFiles(x86)}}\\Microsoft Visual Studio\\Installer\\vswhere.exe\") -and (Get-Command mingw32-make -ErrorAction SilentlyContinue)) {{ $env:CMAKE_GENERATOR = 'MinGW Makefiles' }}; {compile}"
            )
        } else {
            compile
        };
        // The editor reads `build/compile_commands.json` to understand the project's include
        // folders and C++ standard. Give it one, unless the project has a build of its own there.
        // (Visual Studio's generator, CMake's default on Windows, does not write one.)
        let compile = if WINDOWS || project.join("build/CMakeCache.txt").exists() {
            compile
        } else {
            then(
                &compile,
                "cmake -E copy_if_different \"$SC_BUILD/compile_commands.json\" \"$SC_PROJECT/build/compile_commands.json\"",
            )
        };
        let mut env = vec![
            ("SC_PROJECT".to_string(), path(&project)),
            ("SC_BUILD".to_string(), path(&build)),
        ];
        if let Some(program) = &program {
            env.push(("SC_OUT".to_string(), path(program)));
        }
        let command = |line: String| Command {
            line,
            env: env.clone(),
            cwd: project.clone(),
        };
        let next = if program.is_some() {
            shell("\"$SC_OUT\"", "& $env:SC_OUT")
        } else {
            "echo \"built; no program is named in CMakeLists.txt\"".to_string()
        };
        return Some(Plan {
            run: command(then(&compile, &next)),
            debug: program.map(|program| Debug::Compiled {
                build: command(compile.clone()),
                program,
            }),
        });
    }

    if let Some(folder) = ["Makefile", "makefile", "GNUmakefile"]
        .iter()
        .find_map(|name| find_up(file, root, name))
    {
        return Some(Plan {
            run: Command {
                line: shell(MAKE, MAKE_WINDOWS),
                env: Vec::new(),
                cwd: folder,
            },
            debug: None,
        });
    }

    let extensions: &[&str] = if cpp { &["cpp", "cc", "cxx"] } else { &["c"] };
    let sources = program_sources(file, extensions);
    let program = program_for(sources.first()?, scratch);
    let mut env = vec![("SC_OUT".to_string(), path(&program))];
    let mut quoted = String::new();
    for (index, source) in sources.iter().enumerate() {
        env.push((format!("SC_SRC{index}"), path(source)));
        quoted.push_str(&if WINDOWS {
            format!(" $env:SC_SRC{index}")
        } else {
            format!(" \"$SC_SRC{index}\"")
        });
    }
    let compile = if WINDOWS {
        let (names, standard): (&[&str], &str) = if cpp {
            (&["g++", "clang++"], "-std=c++20 ")
        } else {
            (&["gcc", "clang"], "")
        };
        with_compiler(names, &format!("{standard}-g{quoted} -o $env:SC_OUT"))
    } else {
        let (compiler, libraries) = if cpp {
            ("c++ -std=c++20", "-pthread")
        } else {
            ("cc", "-lm -pthread")
        };
        format!(
            "mkdir -p \"$(dirname \"$SC_OUT\")\" && {compiler} -g{quoted} -o \"$SC_OUT\" {libraries}"
        )
    };
    let command = |line: String| Command {
        line,
        env: env.clone(),
        cwd: file.parent().map(Path::to_path_buf).unwrap_or_default(),
    };
    Some(Plan {
        run: command(then(&compile, &shell("\"$SC_OUT\"", "& $env:SC_OUT"))),
        debug: Some(Debug::Compiled {
            build: command(compile),
            program,
        }),
    })
}

/// A C# file: its project, or on its own (.NET 10 and newer).
fn csharp(file: &Path, root: &Path) -> Option<Plan> {
    let project = file
        .ancestors()
        .skip(1)
        .take_while(|folder| folder.starts_with(root))
        .find_map(|folder| Some((folder.to_path_buf(), files_in(folder, &["csproj"]).into_iter().next()?)));
    Some(match project {
        Some((dir, project)) => Plan {
            run: Command {
                line: shell("dotnet run --project \"$SC_PROJECT\"", "dotnet run --project $env:SC_PROJECT"),
                env: vec![("SC_PROJECT".to_string(), project.to_string_lossy().into_owned())],
                cwd: dir.clone(),
            },
            debug: Some(Debug::DotNet { dir, project }),
        },
        None => Plan {
            run: Command {
                line: shell("dotnet run \"$SC_FILE\"", "dotnet run $env:SC_FILE"),
                env: vec![("SC_FILE".to_string(), file.to_string_lossy().into_owned())],
                cwd: file.parent()?.to_path_buf(),
            },
            debug: None,
        },
    })
}

/// `root` is the project folder; `scratch` is where compiled programs go.
pub fn plan(file: &Path, root: &Path, scratch: &Path) -> Option<Plan> {
    let folder = file.parent()?.to_path_buf();
    let path = |path: &Path| path.to_string_lossy().into_owned();
    let here = |line: &str, mut env: Vec<(String, String)>| {
        env.push(("SC_FILE".to_string(), path(file)));
        Command {
            line: line.to_string(),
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
    let compiled = |compile: String| {
        let program = program_for(file, scratch);
        let env = vec![("SC_OUT".to_string(), path(&program))];
        let run = then(&compile, &shell("\"$SC_OUT\"", "& $env:SC_OUT"));
        Plan {
            run: here(&run, env.clone()),
            debug: Some(Debug::Compiled {
                build: here(&compile, env),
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
                    let found = find_up(file, root, name)?
                        .join(name)
                        .join(if WINDOWS { "Scripts/python.exe" } else { "bin/python" });
                    found.exists().then(|| path(&found))
                })
                .unwrap_or_else(|| shell("python3", "python"));
            Plan {
                run: here(
                    &shell("\"$SC_PYTHON\" \"$SC_FILE\"", "& $env:SC_PYTHON $env:SC_FILE"),
                    vec![("SC_PYTHON".to_string(), python)],
                ),
                debug: script("Debugpy"),
            }
        }
        "js" | "mjs" | "cjs" => Plan {
            run: here(&shell("node \"$SC_FILE\"", "node $env:SC_FILE"), Vec::new()),
            debug: script("JavaScript"),
        },
        "ts" | "mts" | "cts" => {
            let local = if WINDOWS { "node_modules/.bin/tsx.cmd" } else { "node_modules/.bin/tsx" };
            let tsx = find_up(file, root, local).map(|folder| path(&folder.join(local)));
            Plan {
                run: match tsx {
                    Some(tsx) => here(
                        &shell("\"$SC_TSX\" \"$SC_FILE\"", "& $env:SC_TSX $env:SC_FILE"),
                        vec![("SC_TSX".to_string(), tsx)],
                    ),
                    None => here(
                        &shell(
                            "node --experimental-strip-types \"$SC_FILE\"",
                            "node --experimental-strip-types $env:SC_FILE",
                        ),
                        Vec::new(),
                    ),
                },
                debug: script("JavaScript"),
            }
        }
        "c" => native(file, root, scratch, false)?,
        "cpp" | "cc" | "cxx" => native(file, root, scratch, true)?,
        "cs" => csharp(file, root)?,
        "rs" => match find_up(file, root, "Cargo.toml") {
            Some(dir) => Plan {
                run: Command {
                    line: "cargo run".into(),
                    env: Vec::new(),
                    cwd: dir.clone(),
                },
                debug: Some(Debug::Cargo { dir }),
            },
            None => compiled(shell(
                "mkdir -p \"$(dirname \"$SC_OUT\")\" && rustc -g \"$SC_FILE\" -o \"$SC_OUT\"",
                "$null = New-Item -ItemType Directory -Force (Split-Path $env:SC_OUT); rustc -g $env:SC_FILE -o $env:SC_OUT",
            )),
        },
        "java" => Plan {
            run: match find_up(file, root, "pom.xml") {
                Some(dir) => Command {
                    line: "mvn -q compile exec:java".into(),
                    env: Vec::new(),
                    cwd: dir,
                },
                None => here(&shell("java \"$SC_FILE\"", "java $env:SC_FILE"), Vec::new()),
            },
            debug: Some(Debug::Java),
        },
        "r" => Plan {
            run: here(&shell("Rscript \"$SC_FILE\"", "Rscript $env:SC_FILE"), Vec::new()),
            debug: None,
        },
        "sh" | "bash" => Plan {
            run: here(&shell("bash \"$SC_FILE\"", "bash $env:SC_FILE"), Vec::new()),
            debug: None,
        },
        "go" => Plan {
            run: here(&shell("go run \"$SC_FILE\"", "go run $env:SC_FILE"), Vec::new()),
            debug: script("Delve"),
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn a_link_to_an_endless_file_is_not_read() {
        let root = std::env::temp_dir().join(format!("sc-plan-zero-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("main.c"), "int main(void){return 0;}\n").unwrap();
        for name in ["endless.c", "CMakeLists.txt"] {
            std::os::unix::fs::symlink("/dev/zero", root.join(name)).unwrap();
        }
        assert!(!has_main(&root.join("endless.c")));
        assert!(plan(&root.join("main.c"), &root, &root.join("out")).is_some());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn plans() {
        let root = std::env::temp_dir().join(format!("sc-plan-{}", std::process::id()));
        let scratch = root.join("out");
        std::fs::create_dir_all(root.join("app/src")).unwrap();
        let venv = if WINDOWS { ".venv/Scripts/python.exe" } else { ".venv/bin/python" };
        std::fs::create_dir_all(root.join(venv).parent().unwrap()).unwrap();
        std::fs::write(root.join(venv), "").unwrap();
        std::fs::write(root.join("app/Cargo.toml"), "").unwrap();

        let python = plan(&root.join("app/main.py"), &root, &scratch).unwrap();
        assert!(python.run.env.iter().any(|(k, v)| k == "SC_PYTHON" && Path::new(v).ends_with(venv)));
        assert_eq!(python.run.cwd, root.join("app"));

        let rust = plan(&root.join("app/src/main.rs"), &root, &scratch).unwrap();
        assert_eq!((rust.run.line.as_str(), rust.run.cwd), ("cargo run", root.join("app")));

        let loose = plan(&root.join("a b.c"), &root, &scratch).unwrap();
        let Some(Debug::Compiled { program, build }) = loose.debug else { panic!() };
        assert!(program.starts_with(&scratch));
        assert!(build.line.contains("-g "));

        // several files make one program, and the run starts from any of them
        let run = |command: Command| {
            let (program, flags): (&str, &[&str]) = if WINDOWS {
                ("powershell", &["-NoProfile", "-Command"])
            } else {
                ("sh", &["-c"])
            };
            let output = std::process::Command::new(program)
                .args(flags)
                .arg(&command.line)
                .envs(command.env)
                .current_dir(command.cwd)
                .output()
                .unwrap();
            let text = String::from_utf8_lossy(&output.stdout).replace('\r', "");
            assert!(output.status.success(), "{text}{}", String::from_utf8_lossy(&output.stderr));
            text
        };
        let write = |name: &str, text: &str| {
            let file = root.join(name);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        };
        for (folder, extension) in [("multi c", "c"), ("multicpp", "cpp")] {
            write(&format!("{folder}/util.h"), "int twice(int);\n");
            write(&format!("{folder}/util.{extension}"), "// int main() is elsewhere\n#include \"util.h\"\nint twice(int n){return 2*n;}\n");
            write(&format!("{folder}/main.{extension}"), "#include <stdio.h>\n#include \"util.h\"\nint main(void){printf(\"%d\\n\", twice(21));return 0;}\n");
            write(&format!("{folder}/other.{extension}"), "int main(void){return 1;}\n");
            let from_main = plan(&root.join(format!("{folder}/main.{extension}")), &root, &scratch).unwrap();
            assert_eq!(run(from_main.run), "42\n");
            std::fs::remove_file(root.join(format!("{folder}/other.{extension}"))).unwrap();
            let from_util = plan(&root.join(format!("{folder}/util.{extension}")), &root, &scratch).unwrap();
            assert_eq!(run(from_util.run), "42\n");
        }

        // the commands really do run, spaces and all
        write("a b.c", "#include <stdio.h>\nint main(void){puts(\"hi from c\");return 0;}\n");
        assert_eq!(run(plan(&root.join("a b.c"), &root, &scratch).unwrap().run), "hi from c\n");
        write("p y/hello world.py", "print('hi from python')\n");
        std::fs::remove_file(root.join(venv)).unwrap();
        assert_eq!(run(plan(&root.join("p y/hello world.py"), &root, &scratch).unwrap().run), "hi from python\n");
        write("j s/hello.js", "console.log('hi from node')\n");
        assert_eq!(run(plan(&root.join("j s/hello.js"), &root, &scratch).unwrap().run), "hi from node\n");
        if std::process::Command::new("dotnet").arg("--version").output().is_ok_and(|o| o.stdout.starts_with(b"1")) {
            write("so lo/solo.cs", "System.Console.WriteLine(\"hi from csharp\");\n");
            assert!(run(plan(&root.join("so lo/solo.cs"), &root, &scratch).unwrap().run).ends_with("hi from csharp\n"));
        }

        // CMake and make projects
        write("cm/CMakeLists.txt", "cmake_minimum_required(VERSION 3.16)\nproject(hello CXX)\nadd_executable(${PROJECT_NAME} src/main.cpp)\n");
        write("cm/src/main.cpp", "#include <iostream>\nint main(){std::cout<<\"from cmake\\n\";}\n");
        let cmake = plan(&root.join("cm/src/main.cpp"), &root, &scratch).unwrap();
        assert!(run(cmake.run).ends_with("from cmake\n"));
        assert!(WINDOWS || root.join("cm/build/compile_commands.json").is_file());
        assert!(matches!(cmake.debug, Some(Debug::Compiled { program, .. }) if program.ends_with(format!("bin/hello{}", std::env::consts::EXE_SUFFIX)) && program.exists()));
        write("mk/Makefile", &format!("app{0}: src/main.c\n\tgcc src/main.c -o app{0}\n", std::env::consts::EXE_SUFFIX));
        write("mk/src/main.c", "#include <stdio.h>\nint main(void){puts(\"from make\");return 0;}\n");
        let make = plan(&root.join("mk/src/main.c"), &root, &scratch).unwrap();
        assert!(run(make.run).ends_with("from make\n"));
        write("mk2/a.c", "int main(void){return 0;}\n");
        write("mk2/Makefile", "all:\n\t@echo building\nrun:\n\t@echo from the run target\n");
        assert!(run(plan(&root.join("mk2/a.c"), &root, &scratch).unwrap().run).ends_with("from the run target\n"));

        // C#: a project, or a file on its own
        write("cs/App/App.csproj", "<Project/>");
        let project = plan(&root.join("cs/App/Program.cs"), &root, &scratch).unwrap();
        assert_eq!(project.run.cwd, root.join("cs/App"));
        assert!(matches!(project.debug, Some(Debug::DotNet { .. })));
        assert!(plan(&root.join("cs/loose.cs"), &root, &scratch).unwrap().debug.is_none());
        assert_ne!(program_for(&root.join("x/a.c"), &scratch), program_for(&root.join("y/a.c"), &scratch));

        assert!(plan(&root.join("notes.txt"), &root, &scratch).is_none());
        // nothing above the project is considered
        assert_eq!(find_up(&root.join("app/main.py"), &root.join("app"), ".venv"), None);
        std::fs::remove_dir_all(root).unwrap();
    }
}

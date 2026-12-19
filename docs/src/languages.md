# Languages

> What each language needs, and where to read more.

Language servers are downloaded by the editor the first time you open a file, so you need a network connection once. Some also need the language itself installed:

| Language | You also need |
|---|---|
| [Python](python), [JavaScript and TypeScript](javascript), [C and C++](cpp) | nothing |
| [C#](csharp) | the .NET SDK |
| [Java](java) | nothing for completion and errors (a JDK is fetched for the server); a JDK to run code |
| [Rust](rust) | a current Rust from [rustup](https://rustup.rs), plus `rustup component add rust-src` (distro packages are often too old) |
| [R](r) | R with the `languageserver` and `lintr` packages |
| [SQL](sql) | nothing: errors use the PostgreSQL dialect; keywords complete offline; table and column names need a [database connection](https://pg-language-server.com/) |

## Running code

Every language that runs from the ▶ button is listed in [Run and debug](run-debug). Install commands for each language are in [Tools for running your code](tools-to-install).

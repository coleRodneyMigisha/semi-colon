//! Talking to PostgreSQL, MySQL and SQLite. Every call opens its own connection, so a session
//! setting made by one query cannot affect the next.

use std::str::FromStr as _;

use anyhow::{Result, bail};
use futures::TryStreamExt as _;
use sqlx::{
    Column as _, Connection as _, Either, MySqlConnection, PgConnection, Row as _,
    SqliteConnection, sqlite::SqliteConnectOptions,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Postgres,
    MySql,
    Sqlite,
}

pub fn kind(url: &str) -> Result<Kind> {
    match url.split(':').next().unwrap_or_default() {
        "postgres" | "postgresql" => Ok(Kind::Postgres),
        "mysql" | "mariadb" => Ok(Kind::MySql),
        "sqlite" => Ok(Kind::Sqlite),
        _ => bail!("use postgres://, mysql:// or the path of an SQLite file"),
    }
}

#[derive(Default, Debug)]
pub struct Grid {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Option<String>>>,
    pub affected: u64,
    /// there were more rows than were fetched
    pub truncated: bool,
}

macro_rules! collect {
    ($connection:ident, $sql:expr, $limit:expr) => {{
        let mut grid = Grid::default();
        let mut results = sqlx::raw_sql($sql).fetch_many(&mut $connection);
        while let Some(result) = results.try_next().await? {
            match result {
                Either::Left(done) => grid.affected += done.rows_affected(),
                Either::Right(row) => {
                    if grid.columns.is_empty() {
                        grid.columns = row
                            .columns()
                            .iter()
                            .map(|column| column.name().to_string())
                            .collect();
                    }
                    if grid.rows.len() == $limit {
                        grid.truncated = true;
                        break;
                    }
                    let cells = (0..row.columns().len()).map(|index| {
                        row.try_get_unchecked::<Option<String>, _>(index)
                            .unwrap_or_else(|_| Some("<binary>".to_string()))
                    });
                    grid.rows.push(cells.collect());
                }
            }
        }
        drop(results);
        grid
    }};
}

/// Runs `sql`. A read-only connection is guarded by the server (or by SQLite itself) and takes
/// one statement at a time. This guards against mistakes; it is not a security boundary.
///
/// sqlx's futures cannot be proven `Send`, so each query is driven on a blocking thread.
pub async fn query(url: String, read_only: bool, sql: String, limit: usize) -> Result<Grid> {
    let runtime = tokio::runtime::Handle::current();
    tokio::task::spawn_blocking(move || runtime.block_on(connect_and_run(url, read_only, sql, limit)))
        .await?
}

async fn connect_and_run(url: String, read_only: bool, sql: String, limit: usize) -> Result<Grid> {
    let kind = kind(&url)?;
    if read_only && kind != Kind::Sqlite && statements(&sql).len() > 1 {
        bail!("this connection is read-only: run one statement at a time");
    }
    let sql = sql.as_str();
    Ok(match kind {
        Kind::Postgres => {
            let mut connection = PgConnection::connect(&url).await?;
            if read_only {
                sqlx::raw_sql("SET default_transaction_read_only = on")
                    .execute(&mut connection)
                    .await?;
            }
            collect!(connection, sql, limit)
        }
        Kind::MySql => {
            let url = url.replacen("mariadb:", "mysql:", 1);
            let mut connection = MySqlConnection::connect(&url).await?;
            if read_only {
                sqlx::raw_sql("SET SESSION TRANSACTION READ ONLY")
                    .execute(&mut connection)
                    .await?;
            }
            collect!(connection, sql, limit)
        }
        Kind::Sqlite => {
            let options = SqliteConnectOptions::from_str(&url)?
                .read_only(read_only)
                .create_if_missing(false);
            let mut connection = SqliteConnection::connect_with(&options).await?;
            collect!(connection, sql, limit)
        }
    })
}

pub async fn tables(url: String) -> Result<Vec<String>> {
    let sql = match kind(&url)? {
        Kind::Postgres => {
            "SELECT table_schema || '.' || table_name FROM information_schema.tables \
             WHERE table_schema NOT IN ('pg_catalog', 'information_schema') ORDER BY 1"
        }
        Kind::MySql => "SHOW TABLES",
        Kind::Sqlite => {
            "SELECT name FROM sqlite_master WHERE type IN ('table', 'view') \
             AND name NOT LIKE 'sqlite_%' ORDER BY 1"
        }
    };
    let grid = query(url, true, sql.to_string(), 5000).await?;
    Ok(grid
        .rows
        .into_iter()
        .filter_map(|row| row.into_iter().next().flatten())
        .collect())
}

/// The query that shows a table's first rows.
pub fn preview(kind: Kind, table: &str) -> String {
    let quote = if kind == Kind::MySql { '`' } else { '"' };
    let quoted = |name: &str| {
        let doubled = format!("{quote}{quote}");
        format!("{quote}{}{quote}", name.replace(quote, &doubled))
    };
    let name = match table.split_once('.') {
        Some((schema, name)) if kind == Kind::Postgres => {
            format!("{}.{}", quoted(schema), quoted(name))
        }
        _ => quoted(table),
    };
    format!("SELECT * FROM {name} LIMIT 200")
}

/// Byte ranges of the statements in `sql`, ignoring semicolons inside strings, quoted names,
/// comments and dollar-quoted bodies. Ranges holding only comments or space are left out.
pub fn statements(sql: &str) -> Vec<std::ops::Range<usize>> {
    let bytes = sql.as_bytes();
    let mut found = Vec::new();
    let (mut start, mut at, mut has_code) = (0, 0, false);
    let find = |from: usize, needle: &str| {
        sql[from..]
            .find(needle)
            .map_or(sql.len(), |offset| from + offset + needle.len())
    };
    while at < bytes.len() {
        match bytes[at] {
            b'-' if bytes.get(at + 1) == Some(&b'-') => at = find(at, "\n"),
            b'/' if bytes.get(at + 1) == Some(&b'*') => at = find(at + 2, "*/"),
            quote @ (b'\'' | b'"' | b'`') => {
                has_code = true;
                at = find(at + 1, (quote as char).encode_utf8(&mut [0; 4]));
            }
            b'$' => {
                has_code = true;
                let tag_length = sql[at + 1..]
                    .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .unwrap_or(0);
                if bytes.get(at + 1 + tag_length) == Some(&b'$') {
                    let tag = &sql[at..at + tag_length + 2];
                    at = find(at + tag.len(), tag);
                } else {
                    at += 1;
                }
            }
            b';' => {
                at += 1;
                if has_code {
                    found.push(start..at);
                }
                (start, has_code) = (at, false);
            }
            byte => {
                has_code |= !byte.is_ascii_whitespace();
                at += 1;
            }
        }
    }
    if has_code {
        found.push(start..sql.len());
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split(sql: &str) -> Vec<&str> {
        statements(sql).into_iter().map(|range| sql[range].trim()).collect()
    }

    #[test]
    fn splits_only_real_statements() {
        assert_eq!(split("select 1; select 2"), ["select 1;", "select 2"]);
        assert_eq!(split("select ';'; -- a; b\n"), ["select ';';"]);
        assert_eq!(split("select \"a;b\" /* ; */ from t;"), ["select \"a;b\" /* ; */ from t;"]);
        assert_eq!(split("do $$ begin; end $$; select $1").len(), 2);
        assert_eq!(split("  ;; -- nothing").len(), 0);
        assert_eq!(split("select 'é;'; select 2").len(), 2);
    }

    #[test]
    fn quotes_table_names() {
        assert_eq!(preview(Kind::Postgres, "public.a\"b"), "SELECT * FROM \"public\".\"a\"\"b\" LIMIT 200");
        assert_eq!(preview(Kind::MySql, "orders"), "SELECT * FROM `orders` LIMIT 200");
    }
}

# Databases

> A side panel for PostgreSQL, MySQL and SQLite.

## Connect

Open the panel with the database button in the left strip and press **+**. Type a URL such as `postgres://user:password@host/database` or `mysql://user:password@host/database`, or the path of an SQLite file, then press Enter.

## Browse and query

- Click a connection to list its tables, and a table to see its first 200 rows.
- In a `.sql` file, **Ctrl+Enter** (**⌘+Enter** on macOS) runs the selection, or the statement the cursor is in, on the connection you used last. Results show below, up to 1000 rows.

## Safety

- Connections are **read-only** unless you untick the box. This stops accidents; for real protection give semi-colon a database account that cannot write.
- Passwords are kept in your system keychain, not in a settings file. Without a keychain they are kept only until you quit.

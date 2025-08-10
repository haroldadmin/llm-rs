use rusqlite::Connection;

pub fn init_db() -> Result<rusqlite::Connection, rusqlite::Error> {
    let conn = Connection::open("./db.sqlite")?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS messages (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        role TEXT NOT NULL,
        content TEXT NOT NULL
    )",
        [],
    )?;

    Ok(conn)
}

use rusqlite::Connection;

#[derive(Debug)]
pub struct Message {
    pub id: i64,
    pub role: String,
    pub content: String,
}

pub fn load_messages(conn: &Connection) -> Result<(), rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT id, role, content FROM messages")?;
    let messages = stmt.query_map([], |row| {
        Ok(Message {
            id: row.get(0)?,
            role: row.get(1)?,
            content: row.get(2)?,
        })
    })?;

    for message in messages {
        println!("{:?}", message.unwrap());
    }

    Ok(())
}

pub fn insert_message(
    conn: &Connection,
    role: &str,
    content: &str,
) -> Result<i64, rusqlite::Error> {
    let mut stmt = conn.prepare("INSERT INTO messages (role, content) VALUES (?, ?)")?;
    stmt.execute((role, content))?;

    Ok(conn.last_insert_rowid())
}

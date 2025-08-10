use rusqlite::Connection;

#[derive(Debug)]
pub struct Message {
    pub id: i64,
    pub role: String,
    pub content: String,
}

pub fn fetch_messages(conn: &Connection) -> Result<Vec<Message>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT id, role, content FROM messages")?;
    let messages = stmt.query_map([], |row| {
        Ok(Message {
            id: row.get(0)?,
            role: row.get(1)?,
            content: row.get(2)?,
        })
    })?;

    let mut loaded_messages: Vec<Message> = vec![];
    for message in messages {
        loaded_messages.push(message?);
    }

    Ok(loaded_messages)
}

pub fn find_message(conn: &Connection, id: i64) -> Result<Option<Message>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT id, role, content FROM messages WHERE id = ?")?;
    let message = stmt.query_row([id], |row| {
        Ok(Message {
            id: row.get(0)?,
            role: row.get(1)?,
            content: row.get(2)?,
        })
    });

    Ok(message.ok())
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

pub fn delete_message(conn: &Connection, id: i64) -> Result<(), rusqlite::Error> {
    let mut stmt = conn.prepare("DELETE FROM messages WHERE id = ?")?;
    stmt.execute([id])?;

    Ok(())
}

pub fn delete_all_messages(conn: &Connection) -> Result<(), rusqlite::Error> {
    let mut stmt = conn.prepare("DELETE FROM messages")?;
    stmt.execute([])?;

    Ok(())
}

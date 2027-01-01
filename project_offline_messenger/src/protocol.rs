use std::io::{Error, ErrorKind, Read, Result, Write};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

const MAX_FRAME_SIZE: usize = 1024 * 1024; // mesaj maxim

#[derive(Debug, Serialize, Deserialize)]
pub enum ClientMessage {
    Login { username: String },
    Send { to: String, text: String },
    ListOnline,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ServerMessage {
    LoginOk,
    Error { message: String },
    NewMessage { from: String, text: String },
    OnlineUsers { users: Vec<String> },
}

//scrie lungimea, apoi datele
pub fn write_frame(writer: &mut impl Write, data: &[u8]) -> Result<()> {
    if data.len() > MAX_FRAME_SIZE {
        return Err(Error::new(ErrorKind::InvalidInput, "mesaj prea mare"));
    }
    let len = u32::try_from(data.len()).map_err(Error::other)?;
    writer.write_all(&len.to_be_bytes())?;
    writer.write_all(data)
}

//citeste lungimea, apoi datele
pub fn read_frame(reader: &mut impl Read) -> Result<Vec<u8>> {
    let mut len_bytes = [0u8; 4];
    reader.read_exact(&mut len_bytes)?;

    let len = usize::try_from(u32::from_be_bytes(len_bytes)).map_err(Error::other)?;
    if len > MAX_FRAME_SIZE {
        return Err(Error::new(ErrorKind::InvalidData, "mesaj prea mare"));
    }

    let mut data = vec![0u8; len];
    reader.read_exact(&mut data)?; // umple bufferul   
    Ok(data)
}

//transformă mesajul în JSON și îl trimite.
pub fn send(writer: &mut impl Write, message: &impl Serialize) -> Result<()> {
    let data = serde_json::to_vec(message)?;
    write_frame(writer, &data)
}

//primește un cadru și îl transformă înapoi în mesaj.
pub fn receive<T: DeserializeOwned>(reader: &mut impl Read) -> Result<T> {
    let data = read_frame(reader)?;
    Ok(serde_json::from_slice(&data)?)
}

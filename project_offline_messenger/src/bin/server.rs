use project_offline_messenger::protocol::{ClientMessage, ServerMessage, receive, send};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};

fn handle_client(mut stream: TcpStream) -> std::io::Result<()> {
    let mut buffer = [0u8; 1024];
    loop {
        let n = stream.read(&mut buffer)?; // citim mesajul
        if n == 0 {
            return Ok(());
        }
        stream.write_all(&buffer[..n])?; // primele n caractere
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server_address: SocketAddr = "127.0.0.1:3015".parse()?;
    let listener = TcpListener::bind(server_address)?; // socket + bind + listen ; eroare in main?
    println!("Waiting for clients! ");
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(e) = handle_client(stream) {
                    eprintln!("Eroare la client: {e}");
                }
            }
            Err(e) => eprintln!("Eroare la accept: {e}"),
        }
    }

    Ok(())
}

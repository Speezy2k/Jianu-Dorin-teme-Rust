use project_offline_messenger::protocol::{ClientMessage, ServerMessage, receive, send};
//use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};

fn handle_client(mut stream: TcpStream) -> std::io::Result<()> {
    let mut current_user: Option<String> = None;
    loop {
        let message: ClientMessage = receive(&mut stream)?;
        match message {
            ClientMessage::Login { username } => {
                println!("S-a logat: {username}");
                current_user = Some(username);
                send(&mut stream, &ServerMessage::LoginOk)?;
            }
            ClientMessage::Send { to, text } => {
                println!("Mesajul se trimite catre : {to}");
                match &current_user {
                    Some(name) => {
                        send(
                            &mut stream,
                            &ServerMessage::NewMessage {
                                from: name.clone(),
                                text,
                            },
                        )?;
                    }
                    None => {
                        send(
                            &mut stream,
                            &ServerMessage::Error {
                                message: "Nu esti logat".to_string(),
                            },
                        )?;
                    }
                }
            }
        }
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

use project_offline_messenger::protocol::{ClientMessage, ServerMessage, receive, send};
use std::io::ErrorKind;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread;

fn handle_client(mut stream: TcpStream) -> std::io::Result<()> {
    let mut current_user: Option<String> = None;
    loop {
        let message: ClientMessage = match receive(&mut stream) {
            Ok(message) => message,
            // clientul a inchis conexiunea (sau a dat Ctrl+C)
            Err(e)
                if matches!(
                    e.kind(),
                    ErrorKind::UnexpectedEof | ErrorKind::ConnectionReset
                ) =>
            {
                match &current_user {
                    Some(name) => println!("S-a deconectat: {name}"),
                    None => println!("S-a deconectat un client nelogat"),
                }
                return Ok(());
            }
            Err(e) => return Err(e),
        };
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
                // fiecare client are thread-ul lui
                thread::spawn(move || {
                    if let Err(e) = handle_client(stream) {
                        eprintln!("Eroare la client: {e}");
                    }
                });
            }
            Err(e) => eprintln!("Eroare la accept: {e}"),
        }
    }

    Ok(())
}

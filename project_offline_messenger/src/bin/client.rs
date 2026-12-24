use project_offline_messenger::protocol::{ClientMessage, ServerMessage, receive, send};
use std::net::TcpStream;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stream = TcpStream::connect("127.0.0.1:3015")?;
    println!("Connectat cu succes!");

    println!("Cine se conecteaza?");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    send(
        &mut stream,
        &ClientMessage::Login {
            username: input.trim().to_string(),
        },
    )?;
    let response: ServerMessage = receive(&mut stream)?;
    println!("{response:?}");
    loop {
        let mut message = String::new();
        let bytes_read = std::io::stdin().read_line(&mut message)?;
        if bytes_read == 0 {
            return Ok(());
        }
        let Some((to, text)) = message.trim().split_once(' ') else {
            println!("Scrie: nume mesaj");
            continue;
        };
        send(
            &mut stream,
            &ClientMessage::Send {
                to: to.to_string(),
                text: text.to_string(),
            },
        )?;
        let response: ServerMessage = receive(&mut stream)?;
        println!("{response:?}");
    }
}

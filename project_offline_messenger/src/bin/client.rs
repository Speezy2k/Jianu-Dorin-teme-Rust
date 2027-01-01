use project_offline_messenger::protocol::{ClientMessage, ServerMessage, receive, send};
use std::io::ErrorKind;
use std::net::{Shutdown, TcpStream};
use std::thread;

// ruleaza in thread-ul ei: citeste de la tastatura si trimite la server
fn read_keyboard(stream: &mut TcpStream) -> std::io::Result<()> {
    loop {
        let mut message = String::new();
        let bytes_read = std::io::stdin().read_line(&mut message)?;
        if bytes_read == 0 {
            return Ok(());
        }
        if message.trim() == "/online" {
            send(stream, &ClientMessage::ListOnline)?;
            continue;
        }
        let Some((to, text)) = message.trim().split_once(' ') else {
            println!("Scrie: nume mesaj");
            continue;
        };
        send(
            stream,
            &ClientMessage::Send {
                to: to.to_string(),
                text: text.to_string(),
            },
        )?;
    }
}

// cere numele pana cand serverul il accepta; false daca s-a inchis tastatura
fn login(stream: &mut TcpStream) -> std::io::Result<bool> {
    loop {
        println!("Cine se conecteaza?");
        let mut input = String::new();
        if std::io::stdin().read_line(&mut input)? == 0 {
            return Ok(false);
        }
        send(
            stream,
            &ClientMessage::Login {
                username: input.trim().to_string(),
            },
        )?;
        match receive(stream)? {
            ServerMessage::LoginOk => return Ok(true),
            ServerMessage::Error { message } => println!("Eroare: {message}"),
            other => println!("Raspuns neasteptat: {other:?}"),
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stream = TcpStream::connect("127.0.0.1:3015")?;
    println!("Conectat cu succes!");

    if !login(&mut stream)? {
        return Ok(());
    }
    println!("Te-ai logat! Scrie: nume mesaj, sau /online");

    // acelasi socket, doua thread-uri: unul scrie, celalalt citeste
    let mut writer = stream.try_clone()?;
    thread::spawn(move || {
        if let Err(e) = read_keyboard(&mut writer) {
            eprintln!("Eroare la trimitere: {e}");
        }
        // anuntam serverul ca nu mai trimitem nimic
        if let Err(e) = writer.shutdown(Shutdown::Write) {
            eprintln!("Eroare la inchidere: {e}");
        }
    });

    loop {
        match receive::<ServerMessage>(&mut stream) {
            Ok(ServerMessage::LoginOk) => println!("Te-ai logat!"),
            Ok(ServerMessage::Error { message }) => println!("Eroare: {message}"),
            Ok(ServerMessage::NewMessage { from, text }) => println!("{from}: {text}"),
            Ok(ServerMessage::OnlineUsers { users }) => println!("Online: {}", users.join(", ")),
            Err(e) if e.kind() == ErrorKind::UnexpectedEof => {
                println!("Conexiunea s-a inchis");
                return Ok(());
            }
            Err(e) => return Err(e.into()),
        }
    }
}

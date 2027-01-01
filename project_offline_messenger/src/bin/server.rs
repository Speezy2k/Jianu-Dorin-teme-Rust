use project_offline_messenger::protocol::{ClientMessage, ServerMessage, receive, send};
use std::collections::HashSet;
use std::io::{Error, ErrorKind};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;

// numele userilor conectati acum, comune tuturor thread-urilor
type OnlineUsers = Arc<Mutex<HashSet<String>>>;

// blocheaza lista; se deblocheaza singura cand rezultatul iese din scope
fn lock_users(online: &OnlineUsers) -> std::io::Result<MutexGuard<'_, HashSet<String>>> {
    online
        .lock()
        .map_err(|_| Error::other("lista de useri online nu mai poate fi folosita"))
}

// verifica numele si il adauga in lista; intoarce motivul daca nu se poate
fn try_login(online: &OnlineUsers, username: &str) -> std::io::Result<Result<(), String>> {
    if username.is_empty() || username.contains(char::is_whitespace) {
        return Ok(Err("Numele nu poate fi gol sau cu spatii".to_string()));
    }
    // insert intoarce false daca numele era deja in lista
    if lock_users(online)?.insert(username.to_string()) {
        Ok(Ok(()))
    } else {
        Ok(Err(format!("{username} este deja conectat")))
    }
}

// raspunde la mesajele unui client pana cand acesta se deconecteaza
fn client_loop(
    stream: &mut TcpStream,
    online: &OnlineUsers,
    current_user: &mut Option<String>,
) -> std::io::Result<()> {
    loop {
        let message: ClientMessage = match receive(stream) {
            Ok(message) => message,
            // clientul a inchis conexiunea (sau a dat Ctrl+C)
            Err(e)
                if matches!(
                    e.kind(),
                    ErrorKind::UnexpectedEof | ErrorKind::ConnectionReset
                ) =>
            {
                return Ok(());
            }
            Err(e) => return Err(e),
        };

        let response = match (message, current_user.as_ref()) {
            (ClientMessage::Login { .. }, Some(name)) => ServerMessage::Error {
                message: format!("Esti deja logat ca {name}"),
            },
            (ClientMessage::Login { username }, None) => match try_login(online, &username)? {
                Ok(()) => {
                    println!("S-a logat: {username}");
                    *current_user = Some(username);
                    ServerMessage::LoginOk
                }
                Err(message) => ServerMessage::Error { message },
            },
            // de aici in jos trebuie sa fii logat
            (_, None) => ServerMessage::Error {
                message: "Nu esti logat".to_string(),
            },
            (ClientMessage::Send { to, text }, Some(name)) => {
                println!("Mesajul se trimite catre : {to}");
                ServerMessage::NewMessage {
                    from: name.clone(),
                    text,
                }
            }
            (ClientMessage::ListOnline, Some(_)) => {
                let mut users: Vec<String> = lock_users(online)?.iter().cloned().collect();
                users.sort();
                ServerMessage::OnlineUsers { users }
            }
        };
        send(stream, &response)?;
    }
}

fn handle_client(mut stream: TcpStream, online: &OnlineUsers) -> std::io::Result<()> {
    let mut current_user: Option<String> = None;
    let result = client_loop(&mut stream, online, &mut current_user);

    // ajungem aici si la deconectare normala, si la eroare, deci numele se sterge mereu
    match current_user {
        Some(name) => {
            lock_users(online)?.remove(&name);
            println!("S-a deconectat: {name}");
        }
        None => println!("S-a deconectat un client nelogat"),
    }
    result
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server_address: SocketAddr = "127.0.0.1:3015".parse()?;
    let listener = TcpListener::bind(server_address)?; // socket + bind + listen ; eroare in main?
    let online: OnlineUsers = Arc::new(Mutex::new(HashSet::new()));
    println!("Waiting for clients! ");
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                // clone pe Arc nu copiaza lista, doar inca un pointer catre ea
                let online = Arc::clone(&online);
                // fiecare client are thread-ul lui
                thread::spawn(move || {
                    if let Err(e) = handle_client(stream, &online) {
                        eprintln!("Eroare la client: {e}");
                    }
                });
            }
            Err(e) => eprintln!("Eroare la accept: {e}"),
        }
    }

    Ok(())
}

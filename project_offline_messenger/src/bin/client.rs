use std::io::{Read, Write};
use std::net::TcpStream;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stream = TcpStream::connect("127.0.0.1:3015")?;
    println!("Connectat cu succes!");

    loop {
        let mut message = String::new();
        let bytes_read = std::io::stdin().read_line(&mut message)?;
        if bytes_read == 0 {
            return Ok(());
        }
        stream.write_all(message.as_bytes())?;
        let mut buffer = [0u8; 1024];
        let n = stream.read(&mut buffer)?;
        if n == 0 {
            return Ok(());
        }
        print!("{}", String::from_utf8_lossy(&buffer[..n]));
    }
}

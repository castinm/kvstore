use std::{io::{BufRead, BufReader, Write}, net::TcpStream};
use thiserror::Error;

#[derive(Error, Debug)]
enum Error {
  #[error("A")]
  IOError
}

struct Client {
  stream: Option<TcpStream>
}

fn info() {
  println!("KVStore -- Castin Masika");
}

fn prompt() -> std::io::Result<String> {
  let mut input = String::new();
  print!(">");
  std::io::stdout().flush()?;
  BufReader::new(&std::io::stdin()).read_line(&mut input)?;
  Ok(input)
}

impl Client {
  fn new() -> Self {
    Client { stream: None }
  }

  fn connect(&mut self, addr: &str) -> Result<(), Error> {
    self.stream = Some(TcpStream::connect(addr).map_err(|_| Error::IOError)?);
    Ok(())
  }

  fn send(&mut self, msg: &str) -> Result<(), Error> {
    if let Some(stream) = &mut self.stream {
      stream.write_all(msg.as_bytes()).map_err(|_| Error::IOError)?;
    }
    Ok(())
  }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let mut client = Client::new();
  if let Ok(_) = client.connect("127.0.0.1:9999") {
    info();
    loop {
      let input = prompt()?;
      client.send(&input)?;
      let Some(stream) = &client.stream  else { return Err(Box::new(Error::IOError)); };
      let mut buffer = String::new();
      if BufReader::new(stream).read_line(&mut buffer)? == 0 {
        break;
      }
      println!("{}", buffer.trim());
    }
  }
  Ok(())
}

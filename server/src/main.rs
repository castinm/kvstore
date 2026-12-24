use std::{
  collections::HashMap,
  io::{BufRead, BufReader, Write},
  net::{TcpListener, TcpStream},
  sync::{Arc, Mutex},
  thread::{self, JoinHandle}, time::{Duration, Instant}
};
use thiserror::Error;

const ORIGIN:&'static str = "127.0.0.1";
const PORT:u16 = 9999;

#[derive(Error, Debug)]
enum Error {
  #[error("Connection error")]
  ConnectionError,
  #[error("Poisoning error")]
  PoisoningError,
  #[error("IO error")]
  IOError,
  #[error("Thread error")]
  ThreadError,
  #[error("Store error: {0}")]
  StoreError(String)
}

struct Entry {
  value: String,
  expires_at: Option<Instant>
}

impl Entry {
  fn new(value: String, expires_at: Option<Instant>) -> Self {
    Entry { value, expires_at }
  }
}

type Store = Arc<Mutex<HashMap<String, Entry>>>;

/// Our KVStore
struct KVStore {
  listener: Arc<Mutex<Option<TcpListener>>>,
  store: Store
}

fn write_line(mut w: impl Write, msg: &str) -> std::io::Result<()> {
    w.write_all(format!("{msg}\r\n").as_bytes())
}

impl KVStore {
  /// Create a new store
  fn new() -> Self {
    KVStore {
      store: Arc::new(Mutex::new(HashMap::new())),
      listener: Arc::new(Mutex::new(None))
    }
  }

  /// Bind to the server
  fn bind(&mut self, addr: &str) -> Result<(), Error> {
    // let mut listener = Arc::clone(&self.listener).lock().map_err(|_| Error::PoisoningError)?;
    let listener = TcpListener::bind(addr).map_err(|_| Error::IOError)?;
    *self.listener.lock().map_err(|_| Error::PoisoningError)? = Some(listener);
    println!("Listening on {addr}");
    Ok(())
  }

  /// Handle an incoming request
  fn handle(store: &Store, stream: &mut TcpStream, message: &str) -> Result<(), Error> {
    let mut store = store.lock().map_err(|_| Error::PoisoningError)?;
    let (cmd, rest) = message.split_once(' ').unwrap_or((message, ""));
    let (cmd, rest) = (cmd.trim().to_ascii_lowercase(), rest.trim());
    let response: &str = match cmd.as_str() {
      "get" => {
        match store.get(rest) {
          Some(e) => {
            if let Some(expires_at) = e.expires_at {
              if Instant::now() < expires_at {
                store.remove(rest);
                "ERR not found"
              } else {
                &format!("{}", e.value)
              }
            } else {
              &format!("{}", e.value)
            }
          },
          _ => "ERR not found"
        }
      },
      "set" => {
        let (key, value) = rest.split_once(' ').unwrap_or(("", ""));
        store.insert(key.into(), Entry::new(value.into(), None));
        "Ok set"
      },
      "del" => {
        match store.remove(rest) {
          Some(_) => "OK removed",
          _ => "ERR not deleted"
        }
      },
      "keys" => &store.keys().map(String::as_str).collect::<Vec<_>>().join(","),
      "clear" => { store.clear(); "OK cleared" },
      "ping" => "PONG",
      "exists" => &format!("OK {}", store.contains_key(rest)),
      "expire" => {
        let (key, value) = rest.split_once(' ').unwrap_or(("", ""));
        let ttl = value.parse::<u64>().map_err(|_| Error::IOError)?;
        if let Some(v) = store.get_mut(key) {
          v.expires_at = Some(Instant::now() + Duration::from_millis(ttl));
          "OK ttl set"
        } else {
          "ERR ttl not set"
        }
      },
      _ => "ERR unknown command".into()
    };
    write_line(stream, response).map_err(|_| Error::IOError)
  }

  /// Start accepting incoming connections
  fn accept(&mut self) -> Result<JoinHandle<Result<(), Error>>, Error> {
    self.bind(format!("{ORIGIN}:{PORT}").as_str())?;
    let listener = Arc::clone(&self.listener);
    let store = Arc::clone(&self.store);
    let handle = thread::spawn(move || -> Result<(), Error> {
      let mut listener = listener.lock().map_err(|_| Error::PoisoningError)?;
      // let mut store = store.lock().map_err(|_| Error::PoisoningError)?;
      let Some(listener) = listener.as_mut() else { return Err(Error::ThreadError)};

      for stream in listener.incoming() {
        let stream = stream.map_err(|_| Error::ConnectionError)?;
        let store = Arc::clone(&store);
        let _ = thread::spawn(move || -> Result<(), Error> {
          let mut buffer = String::new();
          let mut reader = BufReader::new(&stream);
          loop {
            let mut stream = stream.try_clone().map_err(|_| Error::ConnectionError)?;
            buffer.clear();
            reader.read_line(&mut buffer).map_err(|_| Error::IOError)?;
            KVStore::handle(&store, &mut stream, &buffer)?;
          }
        });
      }
      Ok(())
    });
    Ok(handle)
  }

  /// Start the service
  fn start(&mut self) -> Result<(), Error> {
    let accept = self.accept()?;
    accept.join().map_err(|_| Error::ThreadError)??;
    Ok(())
  }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let mut store: KVStore= KVStore::new();
  store.start()?;
  Ok(())
}

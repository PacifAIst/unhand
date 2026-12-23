//! Plays the scam against the finished program, on a real Windows.
//!
//! `cargo xtask rehearse` opens the program that `cargo xtask package` built, then
//! scrolls the way mouse software does, which has to leave everything as it is, and
//! moves the mouse the way a remote tool does. The internet has to be gone after
//! that, also for a connection that was open before, because a stranger's would be.
//! It has to be back as soon as Unhand ends.
//!
//! It takes the PC offline for some seconds, so it is meant for a test machine. Run
//! it as administrator.

use std::error::Error;
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::process::{Child, Command};
use std::thread::sleep;
use std::time::Duration;

use crate::run;

/// A web server that everybody may knock on.
const OUTSIDE: &str = "example.com";
/// Nothing on the way to it takes longer than this.
const PATIENCE: Duration = Duration::from_secs(5);

pub fn play() -> Result<(), Box<dyn Error>> {
    // The address is looked up while there is still somebody to ask.
    let outside = (OUTSIDE, 80)
        .to_socket_addrs()?
        .find(SocketAddr::is_ipv4)
        .ok_or("there is no internet to cut")?;
    let mut unhand = Running(Command::new("target/release/unhand.exe").spawn()?);
    sleep(PATIENCE);
    if let Some(end) = unhand.0.try_wait()? {
        return Err(format!("Unhand closed by itself: {end}").into());
    }
    let mut line = knock(outside)?;
    println!("Unhand is on guard, and a connection to {OUTSIDE} is open.");

    somebody("scrolls")?;
    ask(&mut line).map_err(|error| format!("a scroll set off the alarm: {error}"))?;
    println!("Mouse software scrolled, and nothing happened.");

    somebody("moves")?;
    let Err(open) = ask(&mut line) else {
        return Err("a stranger moved the mouse, and his connection is still open".into());
    };
    let Err(new) = knock(outside) else {
        return Err("a stranger moved the mouse, and he can still connect".into());
    };
    println!("A stranger moved the mouse, and the internet is gone.");
    println!("  The open connection: {open}");
    println!("  A new one: {new}");
    let inside = TcpListener::bind("127.0.0.1:0")?;
    TcpStream::connect_timeout(&inside.local_addr()?, PATIENCE)
        .map_err(|error| format!("this PC can't talk to itself any more: {error}"))?;
    println!("This PC can still talk to itself.");

    drop(unhand);
    sleep(Duration::from_secs(1));
    knock(outside).map_err(|error| format!("Unhand ended, and it is still gone: {error}"))?;
    println!("Unhand ended, and the internet is back.");
    Ok(())
}

/// Opens a connection to the outside and sees that it answers.
fn knock(outside: SocketAddr) -> io::Result<TcpStream> {
    let mut line = TcpStream::connect_timeout(&outside, PATIENCE)?;
    line.set_read_timeout(Some(PATIENCE))?;
    ask(&mut line)?;
    Ok(line)
}

/// Asks the web server at the other end for its headers, and waits for the answer.
fn ask(line: &mut TcpStream) -> io::Result<()> {
    write!(line, "HEAD / HTTP/1.1\r\nHost: {OUTSIDE}\r\n\r\n")?;
    let mut answer = [0; 4096];
    match line.read(&mut answer)? {
        0 => Err(io::ErrorKind::ConnectionAborted.into()),
        _ => Ok(()),
    }
}

/// Uses the mouse without having a hand on it.
fn somebody(does: &str) -> Result<(), Box<dyn Error>> {
    let stranger = ["run", "--quiet", "--locked", "--package", "unhand-eye"];
    run(
        "cargo",
        &[&stranger[..], &["--example", "stranger", does]].concat(),
    )?;
    sleep(Duration::from_secs(2));
    Ok(())
}

/// A program that ends together with this value.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

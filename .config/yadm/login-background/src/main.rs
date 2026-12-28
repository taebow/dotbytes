//! Background of the login screen and of the lock screen: a swarm of characters on a water surface.
//!
//! Waves cross it now and then, and at each key. The mouse makes smaller ones.
//!
//! - `login-background KEY_LOG` draws in the terminal. KEY_LOG is the file with the output of the login box.
//! - `login-background --pictures FOLDER` makes pictures for the lock screen.

mod glyph;
mod key_log;
mod lock;
mod login;
mod picture;
mod random;
mod screen;
mod swarm;
mod terminal;

use std::env;
use std::error::Error;
use std::path::Path;

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    match arguments.as_slice() {
        [option, folder] if option == "--pictures" => lock::run(Path::new(folder)),
        [key_log] => login::run(Path::new(key_log)),
        _ => Err("usage: login-background KEY_LOG | --pictures FOLDER".into()),
    }
}

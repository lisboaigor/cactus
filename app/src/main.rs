//! Binário `mandacaru`: sobe a API e roda os comandos de console.

use std::process::ExitCode;

fn main() -> ExitCode {
    app::configure().run()
}

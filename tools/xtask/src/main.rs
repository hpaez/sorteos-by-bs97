//! Commands for developing Sorteos by BS97. `cargo setup` is an alias, in `.cargo/config.toml`.

use std::env;
use std::process::{Command, ExitCode, Stdio};

/// What the hooks need from this computer, and how to get it.
struct Step {
    title: &'static str,
    /// Succeeds when there is nothing to do.
    check: Option<&'static [&'static str]>,
    run: &'static [&'static str],
    help: &'static str,
}

const SETUP: [Step; 3] = [
    Step {
        title: "Git hooks",
        check: None,
        run: &["git", "config", "core.hooksPath", ".githooks"],
        help: "Run it inside a clone of the repository",
    },
    Step {
        title: "mise, which runs the checks of the window and the bot server",
        check: None,
        run: &["mise", "--version"],
        help: "Install it from https://mise.jdx.dev and run this again",
    },
    Step {
        title: "cargo-audit, which looks for known vulnerabilities",
        check: Some(&["cargo", "audit", "--version"]),
        run: &["cargo", "install", "cargo-audit", "--locked"],
        help: "Install it by hand with: cargo install cargo-audit --locked",
    },
];

fn main() -> ExitCode {
    if env::args().nth(1).as_deref() != Some("setup") {
        eprintln!("Usage: cargo setup");
        return ExitCode::from(2);
    }
    // One that fails doesn't stop the rest.
    let failed = SETUP.iter().filter(|step| !step.complete()).count();
    if failed > 0 {
        return ExitCode::FAILURE;
    }
    println!("Ready: each commit and each push is checked from now on.");
    ExitCode::SUCCESS
}

impl Step {
    fn complete(&self) -> bool {
        println!("==> {}", self.title);
        if self.check.is_some_and(|check| succeeds(check, Stdio::null)) {
            println!("Already installed");
            return true;
        }
        let done = succeeds(self.run, Stdio::inherit);
        if !done {
            eprintln!("Failed. {}", self.help);
        }
        done
    }
}

fn succeeds(command: &[&str], output: fn() -> Stdio) -> bool {
    Command::new(command[0])
        .args(&command[1..])
        .stdout(output())
        .stderr(output())
        .status()
        .is_ok_and(|status| status.success())
}

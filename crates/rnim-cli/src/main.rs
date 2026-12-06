//! The `rnim` binary: `rnim render [-s -q.. ] <example>` forwards to `cargo run --example`.

use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((cmd, rest)) = args.split_first() else {
        eprintln!(
            "usage: rnim render [FLAGS] <example>\n  e.g. rnim render -s -ql square_to_circle"
        );
        return ExitCode::FAILURE;
    };
    if cmd != "render" {
        eprintln!("unknown command `{cmd}`; available: render");
        return ExitCode::FAILURE;
    }
    // The last non-flag argument is the example name; everything else is passed to the scene.
    let Some(pos) = rest.iter().rposition(|a| !a.starts_with('-')) else {
        eprintln!("rnim render: missing example name");
        return ExitCode::FAILURE;
    };
    let mut flags = rest.to_vec();
    let name = flags.remove(pos);
    let status = Command::new("cargo")
        .args(["run", "--quiet", "--example", &name, "--"])
        .args(&flags)
        .status();
    match status {
        Ok(s) if s.success() => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("rnim: failed to run cargo: {e}");
            ExitCode::FAILURE
        }
    }
}

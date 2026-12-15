#![forbid(unsafe_code)]
use sigmaos_base32::{run, BaseKind};
use std::process::ExitCode;

fn main() -> ExitCode {
    let code = run(BaseKind::Base32, false, "base32");
    ExitCode::from(code as u8)
}

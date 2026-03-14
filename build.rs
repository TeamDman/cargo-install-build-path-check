use std::env;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=PATH");

    let path = env::var_os("PATH").unwrap_or_default();
    let path = path.to_string_lossy();

    println!("cargo:rustc-env=BUILD_TIME_PATH={path}");

    let node_check = Command::new("cmd.exe")
        .args(["/c", "node", "--version"])
        .output();

    match node_check {
        Ok(output) if output.status.success() => {
            let version = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            println!("cargo:rustc-env=BUILD_TIME_NODE_RESULT=found: {version}");
        }
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            println!(
                "cargo:rustc-env=BUILD_TIME_NODE_RESULT=not found or failed (status {}): {}",
                output.status,
                stderr
            );
        }
        Err(error) => {
            println!("cargo:rustc-env=BUILD_TIME_NODE_RESULT=failed to launch cmd.exe: {error}");
        }
    }
}

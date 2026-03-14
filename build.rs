use std::env;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=PATH");

    let path = env::var_os("PATH").unwrap_or_default();
    let path = path.to_string_lossy();

    set_build_env("BUILD_TIME_PATH", &path);

    let node_check = Command::new("cmd.exe")
        .args(["/c", "node", "--version"])
        .output();

    match node_check {
        Ok(output) if output.status.success() => {
            let version = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            set_build_env("BUILD_TIME_NODE_RESULT", &format!("found: {version}"));
        }
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            set_build_env(
                "BUILD_TIME_NODE_RESULT",
                &format!(
                    "not found or failed (status {}): {}",
                    output.status,
                    stderr
                ),
            );
        }
        Err(error) => {
            set_build_env(
                "BUILD_TIME_NODE_RESULT",
                &format!("failed to launch cmd.exe: {error}"),
            );
        }
    }

    set_build_env(
        "BUILD_TIME_DIRECT_NODE_RESULT",
        &describe_command(Command::new("node").arg("--version").output()),
    );

    set_build_env(
        "BUILD_TIME_WHICH_NODE",
        &describe_which(which::which("node")),
    );
    set_build_env(
        "BUILD_TIME_WHICH_PNPM",
        &describe_which(which::which("pnpm")),
    );
    set_build_env(
        "BUILD_TIME_WHICH_PNPM_CMD",
        &describe_which(which::which("pnpm.cmd")),
    );

    let resolved_pnpm_cmd = which::which("pnpm.cmd").ok();
    let resolved_pnpm_result = resolved_pnpm_cmd.as_ref().map_or_else(
        || "pnpm.cmd not resolved".to_owned(),
        |path| {
            describe_command(
                Command::new("cmd.exe")
                    .args(["/d", "/c"])
                    .arg(path)
                    .arg("version")
                    .output(),
            )
        },
    );
    set_build_env("BUILD_TIME_RESOLVED_PNPM_CMD_RESULT", &resolved_pnpm_result);
}

fn set_build_env(key: &str, value: &str) {
    let sanitized = value.replace('\r', " ").replace('\n', " | ");
    println!("cargo:rustc-env={key}={sanitized}");
}

fn describe_command(result: std::io::Result<std::process::Output>) -> String {
    match result {
        Ok(output) if output.status.success() => {
            let stdout = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            if stdout.is_empty() {
                format!("success (status {})", output.status)
            } else {
                format!("success (status {}): {stdout}", output.status)
            }
        }
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            format!(
                "failure (status {}): stdout={:?}, stderr={:?}",
                output.status,
                stdout,
                stderr
            )
        }
        Err(error) => format!("spawn error: {error}"),
    }
}

fn describe_which(result: Result<std::path::PathBuf, which::Error>) -> String {
    match result {
        Ok(path) => path.display().to_string(),
        Err(error) => format!("not found: {error}"),
    }
}

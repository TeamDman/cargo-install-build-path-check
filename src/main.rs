fn main() {
    let build_time_path = option_env!("BUILD_TIME_PATH")
        .unwrap_or("<PATH was not captured by the build script>");
    let build_time_node_result = option_env!("BUILD_TIME_NODE_RESULT")
        .unwrap_or("<node check was not captured by the build script>");
    let build_time_direct_node_result = option_env!("BUILD_TIME_DIRECT_NODE_RESULT")
        .unwrap_or("<direct node check was not captured by the build script>");
    let build_time_which_node = option_env!("BUILD_TIME_WHICH_NODE")
        .unwrap_or("<which node was not captured by the build script>");
    let build_time_which_pnpm = option_env!("BUILD_TIME_WHICH_PNPM")
        .unwrap_or("<which pnpm was not captured by the build script>");
    let build_time_which_pnpm_cmd = option_env!("BUILD_TIME_WHICH_PNPM_CMD")
        .unwrap_or("<which pnpm.cmd was not captured by the build script>");
    let build_time_resolved_pnpm_cmd_result = option_env!("BUILD_TIME_RESOLVED_PNPM_CMD_RESULT")
        .unwrap_or("<resolved pnpm.cmd result was not captured by the build script>");

    println!("Build-time PATH:\n{build_time_path}");
    println!("\nBuild-time node check:\n{build_time_node_result}");
    println!("\nBuild-time direct node check:\n{build_time_direct_node_result}");
    println!("\nBuild-time which node:\n{build_time_which_node}");
    println!("\nBuild-time which pnpm:\n{build_time_which_pnpm}");
    println!("\nBuild-time which pnpm.cmd:\n{build_time_which_pnpm_cmd}");
    println!(
        "\nBuild-time resolved pnpm.cmd check:\n{build_time_resolved_pnpm_cmd_result}"
    );

    if let Ok(runtime_path) = std::env::var("PATH") {
        println!("\nRuntime PATH:\n{runtime_path}");
    }
}

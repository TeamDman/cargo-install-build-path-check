fn main() {
    let build_time_path = option_env!("BUILD_TIME_PATH")
        .unwrap_or("<PATH was not captured by the build script>");
    let build_time_node_result = option_env!("BUILD_TIME_NODE_RESULT")
        .unwrap_or("<node check was not captured by the build script>");

    println!("Build-time PATH:\n{build_time_path}");
    println!("\nBuild-time node check:\n{build_time_node_result}");

    if let Ok(runtime_path) = std::env::var("PATH") {
        println!("\nRuntime PATH:\n{runtime_path}");
    }
}

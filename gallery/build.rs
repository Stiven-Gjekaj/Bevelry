fn main() {
    let config =
        slint_build::CompilerConfiguration::new().with_library_paths(bevelry::library_paths());
    slint_build::compile_with_config("ui/main.slint", config).expect("the .slint files compile");
}

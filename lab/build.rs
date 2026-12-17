fn main() {
    slint_build::compile_with_config("ui/lab.slint", slint_build::CompilerConfiguration::new().with_style("fluent".into()))
        .expect("lab.slint failed to compile");
}

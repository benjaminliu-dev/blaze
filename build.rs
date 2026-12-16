use std::env;

fn main() {
    // cbindgen reads these files itself, outside Cargo's normal Rust dependency
    // tracking. Tell Cargo to rerun this build script when its inputs change.
    println!("cargo:rerun-if-changed=src/lib.rs");
    println!("cargo:rerun-if-changed=src/command.rs");
    println!("cargo:rerun-if-changed=src/executor.rs");
    println!("cargo:rerun-if-changed=src/hardware.rs");
    println!("cargo:rerun-if-changed=src/utils.rs");
    println!("cargo:rerun-if-changed=cbindgen.toml");

    let crate_dir = env::var("CARGO_MANIFEST_DIR").unwrap();

    cbindgen::Builder::new()
        .with_crate(crate_dir)
        .with_language(cbindgen::Language::Cxx)
        .with_include_guard("BLAZE_BINDINGS_HPP")
        .with_cpp_compat(true)
        .include_item("init_command_set")
        .include_item("initialize_executor")
        .include_item("executor_cycle")
        .include_item("executor_start")
        .include_item("executor_stop")
        .include_item("executor_reset")
        .with_config(cbindgen::Config {
            export: cbindgen::ExportConfig {
                include: vec![
                    "CommandSet".into(),
                    "HardwareState".into(),
                    "Executor".into(),
                    "init_command_set".into(),
                    "initialize_executor".into(),
                    "executor_cycle".into(),
                    "executor_start".into(),
                    "executor_stop".into(),
                    "executor_reset".into(),
                ],
                ..Default::default()
            },
            ..Default::default()
        })
        .generate()
        .expect("Unable to generate bindings")
        .write_to_file("target/blaze-bindings.hpp");
}

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    // Load configuration from cfg.toml
    load_config();

    embuild::espidf::sysenv::output();
}

fn load_config() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let config_path = PathBuf::from(&manifest_dir).join("cfg.toml");

    if !config_path.exists() {
        eprintln!("WARNING: cfg.toml not found!");
        eprintln!("Please create cfg.toml from cfg.toml.example:");
        eprintln!("  cp cfg.toml.example cfg.toml");
        eprintln!("Then edit cfg.toml with your WiFi credentials and server URL.");
        std::process::exit(1);
    }

    let config_content = fs::read_to_string(&config_path).expect("Failed to read cfg.toml");

    let config: toml::Value = toml::from_str(&config_content).expect("Failed to parse cfg.toml");

    // Extract environment variables from [env] section
    if let Some(env_table) = config.get("env").and_then(|v| v.as_table()) {
        for (key, value) in env_table {
            if let Some(val_str) = value.as_str() {
                println!("cargo:rustc-env={}={}", key, val_str);
            }
        }
    } else {
        eprintln!("ERROR: cfg.toml must have an [env] section");
        std::process::exit(1);
    }

    // Re-run build script if cfg.toml changes
    println!("cargo:rerun-if-changed=cfg.toml");
}

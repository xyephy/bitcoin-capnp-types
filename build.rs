use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=capnp/");

    // Find Cap'n Proto include directory
    let capnp_include_path = find_capnp_include_path()
        .expect("Could not find Cap'n Proto installation. See error message above.");

    println!(
        "cargo:warning=Using Cap'n Proto includes from: {}",
        capnp_include_path.display()
    );

    // Compile all schema files
    let mut compiler = capnpc::CompilerCommand::new();
    compiler
        .src_prefix("capnp")
        .import_path(&capnp_include_path); // KEY FIX: Tell capnpc where to find system schemas

    // Add all schema files
    for schema in &["common", "proxy", "echo", "init", "mining"] {
        let file = format!("capnp/{}.capnp", schema);
        compiler.file(&file);
        println!("cargo:rerun-if-changed={}", file);
    }

    compiler
        .run()
        .expect("Failed to compile Cap'n Proto schemas");
}

/// Find the Cap'n Proto system include directory
fn find_capnp_include_path() -> Result<PathBuf, String> {
    // Method 1: Check environment variable (allows user override)
    if let Ok(path) = env::var("CAPNP_INCLUDE_PATH") {
        let p = PathBuf::from(path);
        if verify_capnp_path(&p) {
            return Ok(p);
        } else {
            eprintln!(
                "Warning: CAPNP_INCLUDE_PATH set but invalid: {}",
                p.display()
            );
        }
    }

    // Method 2: Try pkg-config (most reliable on Linux)
    if let Ok(path) = try_pkg_config() {
        if verify_capnp_path(&path) {
            return Ok(path);
        }
    }

    // Method 3: Try common installation paths
    let common_paths = vec![
        "/usr/include",                 // Ubuntu/Debian default
        "/usr/local/include",           // macOS Homebrew Intel
        "/opt/homebrew/include",        // macOS Homebrew ARM
        "/usr/include/capnproto",       // Some Linux distros
        "/opt/local/include",           // MacPorts
        "/usr/local/opt/capnp/include", // Alternative Homebrew path
    ];

    for path_str in common_paths {
        let path = PathBuf::from(path_str);
        if verify_capnp_path(&path) {
            return Ok(path);
        }
    }

    // Method 4: Try to find capnp binary and derive include path
    if let Ok(capnp_bin_path) = which::which("capnp") {
        if let Some(bin_dir) = capnp_bin_path.parent() {
            if let Some(prefix) = bin_dir.parent() {
                let include_path = prefix.join("include");
                if verify_capnp_path(&include_path) {
                    return Ok(include_path);
                }
            }
        }
    }

    Err(create_installation_help())
}

/// Verify that a path contains Cap'n Proto schema files
fn verify_capnp_path(path: &PathBuf) -> bool {
    path.join("capnp/c++.capnp").exists()
}

/// Try to use pkg-config to find Cap'n Proto
fn try_pkg_config() -> Result<PathBuf, ()> {
    let output = std::process::Command::new("pkg-config")
        .args(&["--variable=includedir", "capnp"])
        .output();

    if let Ok(output) = output {
        if output.status.success() {
            let path_str = String::from_utf8_lossy(&output.stdout);
            return Ok(PathBuf::from(path_str.trim()));
        }
    }
    Err(())
}

/// Create helpful installation instructions
fn create_installation_help() -> String {
    format!(
        "\n\
        ╔════════════════════════════════════════════════════════════════╗\n\
        ║  Cap'n Proto not found!                                        ║\n\
        ╚════════════════════════════════════════════════════════════════╝\n\
        \n\
        This crate requires Cap'n Proto to be installed on your system.\n\
        \n\
        📦 INSTALLATION INSTRUCTIONS:\n\
        \n\
        Ubuntu/Debian:\n\
          sudo apt-get update\n\
          sudo apt-get install -y capnproto libcapnp-dev\n\
        \n\
        Fedora/RHEL:\n\
          sudo dnf install capnproto capnproto-devel\n\
        \n\
        Arch Linux:\n\
          sudo pacman -S capnproto\n\
        \n\
        macOS (Homebrew):\n\
          brew install capnproto\n\
        \n\
        macOS (MacPorts):\n\
          sudo port install capnproto\n\
        \n\
        From source:\n\
          https://capnproto.org/install.html\n\
        \n\
        🔧 ALTERNATIVE: Set CAPNP_INCLUDE_PATH environment variable:\n\
          export CAPNP_INCLUDE_PATH=/path/to/capnp/include\n\
          cargo build\n\
        \n\
        ════════════════════════════════════════════════════════════════\n\
        "
    )
}

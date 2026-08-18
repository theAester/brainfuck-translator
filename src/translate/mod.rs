//mod extended;
//mod extended_opt;
mod ordinary;
mod ordinary_opt;

use std::path::{Path, PathBuf};

use crate::cmd::Config;

pub type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

pub fn generate_asm_file<F>(file: F, config: &Config) -> Result<PathBuf>
where
    F: AsRef<Path>,
{
    match config.target.as_str() {
        "x64-linux" | "x64-windows-gnu" | "x64-windows-msvc" | "x64-macos" => {
            generate_asm_file_x64(file, config)
        }
        "aarch64-macos" => generate_asm_file_aarch(file, config),
        _ => unreachable!(),
    }
}

fn generate_asm_file_x64<F>(file: F, config: &Config) -> Result<PathBuf>
where
    F: AsRef<Path>,
{
    match (config.support_ext, config.asm_opt) {
        (true, true) => unimplemented!("extended_opt::generate_asm_file_x64(file, config)"),
        (true, false) => unimplemented!("extended::generate_asm_file_x64(file, config)"),
        (false, true) => ordinary_opt::generate_asm_file_x64(file, config),
        (false, false) => ordinary::generate_asm_file_x64(file, config),
    }
}

fn generate_asm_file_aarch<F>(file: F, config: &Config) -> Result<PathBuf>
where
    F: AsRef<Path>,
{
    match (config.support_ext, config.asm_opt) {
        (true, true) => unimplemented!("extended_opt::generate_asm_file_aarch(file, config)"),
        (true, false) => unimplemented!("extended::generate_asm_file_aarch(file, config)"),
        (false, true) => ordinary_opt::generate_asm_file_aarch(file, config),
        (false, false) => ordinary::generate_asm_file_aarch(file, config),
    }
}

mod charstream;
mod cmd;
mod helpers;
mod translate;

use cmd::{Mode, parse_args};
use helpers::*;
use translate::generate_asm_file;

pub type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

const LIB_BF_LINUX_X64: &'static str = include_str!("../resources/libbf-linux-x64.s");
const LIB_BF_WINDOWS_X64_MSCV: &'static str = include_str!("../resources/libbf-windows-x64-mscv.s");
const LIB_BF_WINDOWS_X64_GNU: &'static str = include_str!("../resources/libbf-windows-x64-gnu.s");
const LIB_BF_MACOS_AARCH64: &'static str = include_str!("../resources/libbf-macos-aarch64.s");
const LIB_BF_MACOS_X64: &'static str = include_str!("../resources/libbf-macos-x64.s");
const BOOTSTRAPPER_X64: &'static str = include_str!("../resources/bootstrapper-x64.s");
const BOOTSTRAPPER_MACOS_X64: &'static str = include_str!("../resources/bootstrapper-macos-x64.s");
const BOOTSTRAPPER_AARCH64: &'static str = include_str!("../resources/bootstrapper-aarch64.s");

fn main() -> Result<()> {
    let mut config = parse_args()?;
    // translate brainfuck files into individual assembly files
    let mut temp_files = vec![];
    let files = std::mem::replace(&mut config.files, vec![]);
    for file in files.into_iter() {
        temp_files.push(generate_asm_file(file, &config)?);
    }

    // combine the translated files according to mode:
    let cat_file = create_temp_file("cat.s")?;
    let output_module_name = temp_files[0]
        .file_stem()
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    for file in temp_files {
        concat_file(&file, &cat_file)?
    }

    // determine platform for libbf
    let libbf_data = match config.target.as_str() {
        "x64-linux" => LIB_BF_LINUX_X64,
        "x64-windows-msvc" => LIB_BF_WINDOWS_X64_MSCV,
        "x64-windows-gnu" => LIB_BF_WINDOWS_X64_GNU,
        "x64-macos" => LIB_BF_MACOS_X64,
        "aarch64-macos" => LIB_BF_MACOS_AARCH64,
        _ => {
            eprintln!("Unsuported platform {}", config.target);
            std::process::exit(1);
        }
    };

    // set initial ribbon length
    let libbf_data = libbf_data.replacen("{%%}", &config.init_ribbon_len.to_string(), 1);
    let libbf_data = libbf_data.replacen("{%%}", &(config.init_ribbon_len - 1).to_string(), 1);

    // get bootstrapper
    let bootstrapper_data = match config.target.as_str() {
        "aarch64-macos" => BOOTSTRAPPER_AARCH64,
        "x64-linux" | "x64-windows-gnu" | "x64-windows-msvc" => BOOTSTRAPPER_X64,
        "x64-macos" => BOOTSTRAPPER_MACOS_X64,
        _ => unreachable!(),
    };
    // set executable module name
    let bootstrapper_data = bootstrapper_data.replace("{%%}", &output_module_name);

    // append libraries according to mode
    match config.mode {
        Mode::Raw => {} // do nothing
        Mode::Lib | Mode::Shared => {
            // only append functions from libbf
            concat_text_beginning_file(libbf_data, &cat_file)?;
        }
        Mode::Exec => {
            // append functionf from libbf AND append the bootstrapper
            concat_text_file(bootstrapper_data, &cat_file)?;
            concat_text_beginning_file(libbf_data, &cat_file)?;
        }
    }

    // assemble?
    let out_file = if config.assemble {
        assemble_file(cat_file, &config.mode, &config.target)?
    } else {
        cat_file
    };

    copy_file(out_file, config.output)?;
    Ok(())
}

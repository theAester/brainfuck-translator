use clap::{Parser, ValueEnum};
use std::path::{Path, PathBuf};

use crate::helpers::platform_id;

pub type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

#[derive(Debug, Clone, ValueEnum, PartialEq, Eq)]
pub enum Mode {
    #[value(alias = "e")]
    Exec,
    #[value(alias = "l")]
    Lib,
    #[value(alias = "s")]
    Shared,
    #[value(alias = "r")]
    Raw,
}

pub struct Config {
    pub mode: Mode,
    pub output: PathBuf,
    pub assemble: bool,
    pub target: String,
    pub files: Vec<PathBuf>,
    pub init_ribbon_len: usize,
    pub lower_check: bool,
    pub upper_grow: bool,
    pub asm_opt: bool,
    pub support_ext: bool,
}

#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Cli {
    /// Mode selection: exec | lib | shared | raw
    /// You can also use -e/-l/-s/-r as shorthand.
    #[arg(short = 'm', long = "mode", value_enum, default_value_t = Mode::Exec)]
    mode: Mode,

    /// Mode selection: linux-x64 | windows-x64-gnu | windows-x64-mscv | macos-x64 | macos-aarch64
    #[arg(short = 't', long = "target", value_enum, default_value = "auto")]
    target: String,

    /// Select exec mode (same as --mode=exec)
    #[arg(short = 'e', long = "exec", conflicts_with = "mode")]
    _exec: bool,

    /// Select shared mode (same as --mode=shared)
    #[arg(short = 's', long = "shared", conflicts_with = "mode")]
    _shared: bool,

    /// Select lib mode (same as --mode=lib)
    #[arg(short = 'l', long = "lib", conflicts_with = "mode")]
    _lib: bool,

    /// Select raw mode (same as --mode=raw)
    #[arg(short = 'r', long = "raw", conflicts_with = "mode")]
    _raw: bool,

    /// Output filename
    #[arg(short = 'o', long = "output", default_value = "")]
    output: String,

    /// If present, don't assemble; otherwise assemble
    #[arg(short = 'n', long = "no-assemble")]
    no_assemble: bool,

    /// Input files (positional arguments)
    #[arg(required = true)]
    files: Vec<String>,

    /// Set the initial size of the memory ribbon in bytes
    #[arg(short = 'S', long = "ribbon-len", default_value = "1024")]
    init_ribbon_len: usize,

    /// Disable ribbon upper bound auto growing
    #[arg(required = false, short = 'G', long = "no-upper-grow")]
    upper_grow: bool,

    /// Disable ribbon lower bound check
    #[arg(required = false, short = 'g', long = "no-lower-check")]
    lower_check: bool,

    /// Enable assembly level optimization
    #[arg(required = false, short = 'O', long = "asm-opt")]
    asm_opt: bool,

    #[arg(required = false, short = 'E', long = "extended")]
    support_ext: bool,
}

impl Config {
    pub fn set_files(&mut self, files: &Vec<String>) -> Result<()> {
        for file in files {
            let path = Path::new(file);
            if !path.exists() {
                return Err(format!("Cannot find file {}", file).into());
            }
            if !path.is_file() {
                return Err(format!("Cannot work with {}. Not a regular file", file).into());
            }
            self.files.push(path.to_owned());
        }
        Ok(())
    }
}

pub fn parse_args() -> Result<Config> {
    let cli = Cli::parse();
    let mut config = Config {
        // defaults
        mode: Mode::Exec,
        output: "".into(),
        assemble: true,
        target: cli.target,
        files: vec![],
        init_ribbon_len: 1024,
        upper_grow: true,
        lower_check: true,
        asm_opt: false,
        support_ext: false,
    };

    // Apply shorthand flags if they were used.
    // (We keep this explicit so behavior is clear.)
    config.mode = if cli._exec {
        Mode::Exec
    } else if cli._shared {
        Mode::Shared
    } else if cli._lib {
        Mode::Lib
    } else if cli._raw {
        Mode::Raw
    } else {
        cli.mode
    };

    println!("{:?}", config.mode);
    config.lower_check = !cli.lower_check;
    config.upper_grow = !cli.upper_grow;
    config.assemble = !cli.no_assemble;
    config.asm_opt = cli.asm_opt;
    config.init_ribbon_len = cli.init_ribbon_len;
    config.set_files(&cli.files)?;
    config.support_ext = cli.support_ext;
    if &config.target == "auto" {
        config.target = platform_id().into();
    }
    if config.target.find("other").is_some() {
        return Err(format!(
            "Unrecognized target {}. see -h for more info.",
            config.target
        )
        .into());
    }
    if config.files.len() == 0 {
        return Err("No input files specified".into());
    }
    if cli.output == "" {
        if config.files.len() != 1 {
            return Err("Output file name not specified".into());
        }

        config.output = config.files[0].with_extension("");
    } else {
        config.output = PathBuf::from(cli.output);
    }

    // set output extension
    let extension = config.output.extension();
    if extension.is_none() {
        if !config.assemble {
            config.output.set_extension("s");
        } else {
            config.output.set_extension(match config.mode {
                Mode::Exec => {
                    if config.target.contains("windows") {
                        "exe"
                    } else {
                        ""
                    }
                }
                Mode::Raw => {
                    if config.assemble {
                        "o"
                    } else {
                        "s"
                    }
                }
                Mode::Lib => {
                    if config.assemble {
                        "o"
                    } else {
                        "s"
                    }
                }
                Mode::Shared => {
                    if config.assemble {
                        "so"
                    } else {
                        "s"
                    }
                }
            });
        }
    }

    //if config.mode == Mode::Exec && !config.assemble {
    //return Err("Cannot output an executable without assembly".into());
    //}
    Ok(config)
}

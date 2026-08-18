use std::{
    collections::VecDeque,
    fs::File,
    io::Write,
    path::{Path, PathBuf},
};

use crate::charstream::{CharStream, Encoding};
use crate::cmd::{Config, Mode};
use crate::helpers::create_temp_file;

pub type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

pub fn generate_asm_file<F>(file: F, config: &Config) -> Result<PathBuf>
where
    F: AsRef<Path>,
{
    if config.asm_opt {
        match config.target.as_str() {
            "x64-linux" | "x64-windows-gnu" | "x64-windows-msvc" | "x64-macos" => {
                generate_asm_file_x64_opt(file, config)
            }
            "aarch64-macos" => generate_asm_file_aarch_opt(file, config),
            _ => unreachable!(),
        }
    } else {
        match config.target.as_str() {
            "x64-linux" | "x64-windows-gnu" | "x64-windows-msvc" | "x64-macos" => {
                generate_asm_file_x64(file, config)
            }
            "aarch64-macos" => generate_asm_file_aarch(file, config),
            _ => unreachable!(),
        }
    }
}

pub fn generate_asm_file_x64<F>(file: F, config: &Config) -> Result<PathBuf>
where
    F: AsRef<Path>,
{
    let file = file.as_ref();
    let out_file_path = create_temp_file(
        file.with_extension("s")
            .file_name()
            .expect("checked in cmd"),
    )?;
    let in_file = CharStream::open_detected(file, Encoding::Utf16LE)?;
    let mut out_file = File::create(&out_file_path)?;

    let mut instruction_list: VecDeque<String> = VecDeque::new();
    //let mut bracket_stack: Vec<usize> = Vec::new();
    let mut bracket_depth: i64 = 0;

    let func_name = file.file_stem().unwrap().to_str().unwrap();
    instruction_list.push_back(format!(".globl {}", func_name));
    if !config.target.contains("macos") {
        instruction_list.push_back(format!(".type {}, @function", func_name));
    }
    instruction_list.push_back(format!("{}:", func_name));

    if config.mode == Mode::Lib || config.mode == Mode::Shared {
        instruction_list.push_back("\t\tcall init_ribbon".into());
    }

    let mut first_time = true;
    let mut skip = 0;
    for ch in in_file {
        let ch = ch?;
        if skip > 0 {
            if ch == '[' {
                skip += 1;
            }
            if ch == ']' {
                skip -= 1;
            }
            continue;
        }
        if first_time && ch == '[' {
            // loop right at the beginning never executes! it's just a comment
            first_time = false;
            skip = 1;
            continue;
        }
        first_time = false;
        //instruction_list.push_back("".into());
        match ch {
            '>' => {
                // first check if we're falling out of the ribbon to the right
                instruction_list.push_back("\t\tincq %rdi".into());
                if config.upper_grow {
                    instruction_list.push_back("\t\tcmpq %rdi, %rbx".into());
                    instruction_list.push_back("\t\tja 1f".into());
                    // grow the ribbon from the right
                    instruction_list.push_back("\t\tcall grow_ribbon".into());
                    instruction_list.push_back("\t1:".into());
                }
            }
            '<' => {
                // first check if we're falling out of the ribbon to the left
                instruction_list.push_back("\t\tdecq %rdi".into());
                if config.lower_check {
                    instruction_list.push_back("\t\tcmpq ribbon_addr(%rip), %rdi".into());
                    instruction_list.push_back("\t\tjae 1f".into());
                    // uh ohhhh!! illegal move. close program immediate;y
                    instruction_list.push_back("\t\tcall crash_out_of_bound".into());
                    instruction_list.push_back("\t1:".into());
                }
            }
            '+' => {
                instruction_list.push_back("\t\tincb (%rdi)".into());
            }
            '-' => {
                instruction_list.push_back("\t\tdecb (%rdi)".into());
            }
            '.' => {
                // write character from position
                instruction_list.push_back("\t\tcall write_byte".into());
            }
            ',' => {
                // write character into position
                instruction_list.push_back("\t\tcall read_byte".into());
            }
            '[' => {
                // first add the label and the compare instruction
                instruction_list.push_back(format!("\t{}:", 10 + bracket_depth));
                instruction_list.push_back("\t\tcmpb $0, (%rdi)".into());
                instruction_list.push_back(format!("\t\tje {}f", 10 + bracket_depth));
                // but add this empty instruction's index to the stack
                bracket_depth += 1;
            }
            ']' => {
                bracket_depth -= 1;
                if bracket_depth < 0 {
                    return Err("Error while parsing brainfuck code: unmatched ] in code".into());
                }
                instruction_list.push_back(format!("\t\tjmp {}b", 10 + bracket_depth));
                instruction_list.push_back(format!("\t{}:", 10 + bracket_depth));
            }
            _ => {} //ignore character
        }
    }

    if bracket_depth != 0 {
        return Err("Error while parsing brainfuck code: unmatched [ in code".into());
    }

    instruction_list.push_back("ret".into());

    for line in instruction_list {
        let _ = writeln!(out_file, "{}", line);
    }

    return Ok(out_file_path);
}

pub fn generate_asm_file_x64_opt<F>(file: F, config: &Config) -> Result<PathBuf>
where
    F: AsRef<Path>,
{
    let file = file.as_ref();
    let out_file_path = create_temp_file(
        file.with_extension("s")
            .file_name()
            .expect("checked in cmd"),
    )?;
    let mut in_file = CharStream::open_detected(file, Encoding::Utf16LE)?;
    let mut out_file = File::create(&out_file_path)?;

    let mut instruction_list: VecDeque<String> = VecDeque::new();
    //let mut bracket_stack: Vec<usize> = Vec::new();
    let mut bracket_depth: i64 = 0;

    let func_name = file.file_stem().unwrap().to_str().unwrap();
    instruction_list.push_back(format!(".globl {}", func_name));
    if !config.target.contains("macos") {
        instruction_list.push_back(format!(".type {}, @function", func_name));
    }
    instruction_list.push_back(format!("{}:", func_name));

    if config.mode == Mode::Lib || config.mode == Mode::Shared {
        instruction_list.push_back("\t\tcall init_ribbon".into());
    }

    let mut first_time = true;
    let mut counter: usize;
    let mut should_read = true;
    let mut skip = 0;
    let mut ch = ' ';
    loop {
        if should_read {
            ch = match in_file.next() {
                None => break,
                Some(c) => c?,
            };
        }
        if skip > 0 {
            if ch == '[' {
                skip += 1;
            }
            if ch == ']' {
                skip -= 1;
            }
            continue;
        }
        if first_time && ch == '[' {
            // loop right at the beginning never executes! it's just a comment
            first_time = false;
            skip = 1;
            continue;
        }
        first_time = false;
        //instruction_list.push_back("".into());
        counter = 0;
        match ch {
            '>' => {
                should_read = false;
                // check if there are more > after
                while ch == '>' {
                    counter += 1;
                    ch = match in_file.next() {
                        None => {
                            should_read = true;
                            break;
                        }
                        Some(c) => c?,
                    };
                }
                // first check if we're falling out of the ribbon to the right
                if counter == 1 {
                    instruction_list.push_back("\t\tincq %rdi".into());
                } else {
                    instruction_list.push_back(format!("\t\taddq ${}, %rdi", counter));
                }
                if config.upper_grow {
                    instruction_list.push_back("\t\tcmpq %rdi, %rbx".into());
                    instruction_list.push_back("\t\tja 1f".into());
                    // grow the ribbon from the right
                    instruction_list.push_back("\t\tcall grow_ribbon".into());
                    instruction_list.push_back("\t1:".into());
                }
            }
            '<' => {
                should_read = false;
                while ch == '<' {
                    counter += 1;
                    ch = match in_file.next() {
                        None => {
                            should_read = true;
                            break;
                        }
                        Some(c) => c?,
                    };
                }
                if counter == 1 {
                    instruction_list.push_back("\t\tdecq %rdi".into());
                } else {
                    instruction_list.push_back(format!("\t\tsubq ${}, %rdi", counter));
                }
                if config.lower_check {
                    instruction_list.push_back("\t\tcmpq ribbon_addr(%rip), %rdi".into());
                    instruction_list.push_back("\t\tjae 1f".into());
                    // uh ohhhh!! illegal move. close program immediate;y
                    instruction_list.push_back("\t\tcall crash_out_of_bound".into());
                    instruction_list.push_back("\t1:".into());
                }
            }
            '+' => {
                should_read = false;
                while ch == '+' {
                    counter += 1;
                    ch = match in_file.next() {
                        None => {
                            should_read = true;
                            break;
                        }
                        Some(c) => c?,
                    };
                }
                if counter == 1 {
                    instruction_list.push_back("\t\tincb (%rdi)".into());
                } else {
                    instruction_list.push_back(format!("\t\taddq ${}, (%rdi)", counter));
                }
            }
            '-' => {
                should_read = false;
                while ch == '-' {
                    counter += 1;
                    ch = match in_file.next() {
                        None => {
                            should_read = true;
                            break;
                        }
                        Some(c) => c?,
                    };
                }
                if counter == 1 {
                    instruction_list.push_back("\t\tdecb (%rdi)".into());
                } else {
                    instruction_list.push_back(format!("\t\tsubq ${}, (%rdi)", counter));
                }
            }
            '.' => {
                // write character from position
                instruction_list.push_back("\t\tcall write_byte".into());
                should_read = true;
            }
            ',' => {
                // write character into position
                instruction_list.push_back("\t\tcall read_byte".into());
                should_read = true;
            }
            '[' => {
                // first add the label and the compare instruction
                instruction_list.push_back(format!("\t{}:", 10 + bracket_depth));
                instruction_list.push_back("\t\tcmpb $0, (%rdi)".into());
                instruction_list.push_back(format!("\t\tje {}f", 10 + bracket_depth));
                // but add this empty instruction's index to the stack
                bracket_depth += 1;
                should_read = true;
            }
            ']' => {
                bracket_depth -= 1;
                if bracket_depth < 0 {
                    return Err("Error while parsing brainfuck code: unmatched ] in code".into());
                }
                instruction_list.push_back(format!("\t\tjmp {}b", 10 + bracket_depth));
                instruction_list.push_back(format!("\t{}:", 10 + bracket_depth));
                should_read = true;
            }
            _ => {} //ignore character
        }
    }

    if bracket_depth != 0 {
        return Err("Error while parsing brainfuck code: unmatched [ in code".into());
    }

    instruction_list.push_back("ret".into());

    for line in instruction_list {
        let _ = writeln!(out_file, "{}", line);
    }

    return Ok(out_file_path);
}

pub fn generate_asm_file_aarch<F>(file: F, config: &Config) -> Result<PathBuf>
where
    F: AsRef<Path>,
{
    let file = file.as_ref();
    let out_file_path = create_temp_file(
        file.with_extension("s")
            .file_name()
            .expect("checked in cmd"),
    )?;
    let in_file = CharStream::open_detected(file, Encoding::Utf16LE)?;
    let mut out_file = File::create(&out_file_path)?;

    let mut instruction_list: VecDeque<String> = VecDeque::new();
    //let mut bracket_stack: Vec<usize> = Vec::new();
    let mut bracket_depth: i64 = 0;

    let func_name = file.file_stem().unwrap().to_str().unwrap();
    instruction_list.push_back(format!(".globl {}", func_name));
    instruction_list.push_back(format!("{}:", func_name));
    // prologue
    instruction_list.push_back("\t\tstp x29, x30, [sp, #-0x10]!".into());
    instruction_list.push_back("\t\tmov x29, sp".into());
    instruction_list.push_back("".into());

    if config.mode == Mode::Lib || config.mode == Mode::Shared {
        instruction_list.push_back("\t\tbl init_ribbon".into());
    }

    let mut first_time = true;
    let mut skip = 0;
    for ch in in_file {
        let ch = ch?;
        if skip > 0 {
            if ch == '[' {
                skip += 1;
            }
            if ch == ']' {
                skip -= 1;
            }
            continue;
        }
        if first_time && ch == '[' {
            // loop right at the beginning never executes! it's just a comment
            first_time = false;
            skip = 1;
            continue;
        }
        first_time = false;
        //instruction_list.push_back("".into());
        match ch {
            '>' => {
                // first check if we're falling out of the ribbon to the right
                instruction_list.push_back("\t\tadd x0, x0, #1".into());
                if config.upper_grow {
                    instruction_list.push_back("\t\tcmp x1, x0".into());
                    instruction_list.push_back("\t\tbhi 1f".into());
                    // grow the ribbon from the right
                    instruction_list.push_back("\t\tbl grow_ribbon".into());
                    instruction_list.push_back("\t1:".into());
                }
            }
            '<' => {
                // first check if we're falling out of the ribbon to the left
                instruction_list.push_back("\t\tsub x0, x0, #1".into());
                if config.lower_check {
                    //instruction_list.push_back("ldr x2, =ribbon_addr".into());
                    //instruction_list.push_back("ldr x2, [x2]".into());
                    instruction_list.push_back("\t\tadrp x2, ribbon_addr@PAGE".into());
                    instruction_list.push_back("\t\tadd x2, x2, ribbon_addr@PAGEOFF".into());
                    instruction_list.push_back("\t\tldr x2, [x2]".into());
                    instruction_list.push_back("\t\tcmp x0, x2".into());
                    instruction_list.push_back("\t\tbhs 1f".into());
                    // uh ohhhh!! illegal move. close program immediate;y
                    instruction_list.push_back("\t\tbl crash_out_of_bound".into());
                    instruction_list.push_back("\t1:".into());
                }
            }
            '+' => {
                instruction_list.push_back("\t\tldrb w2, [x0]".into());
                instruction_list.push_back("\t\tadd w2, w2, #1".into());
                instruction_list.push_back("\t\tstrb w2, [x0]".into());
            }
            '-' => {
                instruction_list.push_back("\t\tldrb w2, [x0]".into());
                instruction_list.push_back("\t\tsub w2, w2, #1".into());
                instruction_list.push_back("\t\tstrb w2, [x0]".into());
            }
            '.' => {
                // write character from position
                instruction_list.push_back("\t\tbl write_byte".into());
            }
            ',' => {
                // write character into position
                instruction_list.push_back("\t\tbl read_byte".into());
            }
            '[' => {
                // first add the label and the compare instruction
                instruction_list.push_back(format!("\t{}:", 10 + bracket_depth));
                instruction_list.push_back("\t\tldrb w2, [x0]".into());
                instruction_list.push_back("\t\tcmp w2, #0".into());
                instruction_list.push_back(format!("\t\tbeq {}f", 10 + bracket_depth));
                // but add this empty instruction's index to the stack
                bracket_depth += 1;
            }
            ']' => {
                bracket_depth -= 1;
                if bracket_depth < 0 {
                    return Err("Error while parsing brainfuck code: unmatched ] in code".into());
                }
                instruction_list.push_back(format!("\t\tb {}b", 10 + bracket_depth));
                instruction_list.push_back(format!("\t{}:", 10 + bracket_depth));
            }
            _ => {} //ignore character
        }
    }

    if bracket_depth != 0 {
        return Err("Error while parsing brainfuck code: unmatched [ in code".into());
    }

    // epilogue
    instruction_list.push_back("".into());
    instruction_list.push_back("\t\tmov sp, x29".into());
    instruction_list.push_back("\t\tldp x29, x30, [sp], #0x10".into());
    instruction_list.push_back("\t\tret".into());

    for line in instruction_list {
        let _ = writeln!(out_file, "{}", line);
    }

    return Ok(out_file_path);
}

pub fn generate_asm_file_aarch_opt<F>(file: F, config: &Config) -> Result<PathBuf>
where
    F: AsRef<Path>,
{
    let file = file.as_ref();
    let out_file_path = create_temp_file(
        file.with_extension("s")
            .file_name()
            .expect("checked in cmd"),
    )?;
    let mut in_file = CharStream::open_detected(file, Encoding::Utf16LE)?;
    let mut out_file = File::create(&out_file_path)?;

    let mut instruction_list: VecDeque<String> = VecDeque::new();
    //let mut bracket_stack: Vec<usize> = Vec::new();
    let mut bracket_depth: i64 = 0;

    let func_name = file.file_stem().unwrap().to_str().unwrap();
    instruction_list.push_back(format!(".globl {}", func_name));
    instruction_list.push_back(format!("{}:", func_name));
    // prologue
    instruction_list.push_back("\t\tstp x29, x30, [sp, #-0x10]!".into());
    instruction_list.push_back("\t\tmov x29, sp".into());
    instruction_list.push_back("".into());

    if config.mode == Mode::Lib || config.mode == Mode::Shared {
        instruction_list.push_back("\t\tbl init_ribbon".into());
    }

    let mut first_time = true;
    let mut skip = 0;
    let mut should_read = true;
    let mut counter: usize;
    let mut ch = ' ';
    loop {
        if should_read {
            ch = match in_file.next() {
                None => break,
                Some(c) => c?,
            };
        }
        if skip > 0 {
            if ch == '[' {
                skip += 1;
            }
            if ch == ']' {
                skip -= 1;
            }
            continue;
        }
        if first_time && ch == '[' {
            // loop right at the beginning never executes! it's just a comment
            first_time = false;
            skip = 1;
            continue;
        }
        first_time = false;
        //instruction_list.push_back("".into());
        counter = 0;
        match ch {
            '>' => {
                should_read = false;
                // check if there are more > after
                while ch == '>' {
                    counter += 1;
                    ch = match in_file.next() {
                        None => {
                            should_read = true;
                            break;
                        }
                        Some(c) => c?,
                    };
                }
                // first check if we're falling out of the ribbon to the right
                instruction_list.push_back(format!("\t\tadd x0, x0, #{}", counter));
                if config.upper_grow {
                    instruction_list.push_back("\t\tcmp x1, x0".into());
                    instruction_list.push_back("\t\tbhi 1f".into());
                    // grow the ribbon from the right
                    instruction_list.push_back("\t\tbl grow_ribbon".into());
                    instruction_list.push_back("\t1:".into());
                }
            }
            '<' => {
                should_read = false;
                // check if there are more > after
                while ch == '<' {
                    counter += 1;
                    ch = match in_file.next() {
                        None => {
                            should_read = true;
                            break;
                        }
                        Some(c) => c?,
                    };
                }
                // first check if we're falling out of the ribbon to the left
                instruction_list.push_back(format!("\t\tsub x0, x0, #{}", counter));
                if config.lower_check {
                    //instruction_list.push_back("ldr x2, =ribbon_addr".into());
                    //instruction_list.push_back("ldr x2, [x2]".into());
                    instruction_list.push_back("\t\tadrp x2, ribbon_addr@PAGE".into());
                    instruction_list.push_back("\t\tadd x2, x2, ribbon_addr@PAGEOFF".into());
                    instruction_list.push_back("\t\tldr x2, [x2]".into());
                    instruction_list.push_back("\t\tcmp x0, x2".into());
                    instruction_list.push_back("\t\tbhs 1f".into());
                    // uh ohhhh!! illegal move. close program immediate;y
                    instruction_list.push_back("\t\tbl crash_out_of_bound".into());
                    instruction_list.push_back("\t1:".into());
                }
            }
            '+' => {
                should_read = false;
                // check if there are more > after
                while ch == '+' {
                    counter += 1;
                    ch = match in_file.next() {
                        None => {
                            should_read = true;
                            break;
                        }
                        Some(c) => c?,
                    };
                }
                instruction_list.push_back("\t\tldrb w2, [x0]".into());
                instruction_list.push_back(format!("\t\tadd w2, w2, #{}", counter));
                instruction_list.push_back("\t\tstrb w2, [x0]".into());
            }
            '-' => {
                should_read = false;
                // check if there are more > after
                while ch == '-' {
                    counter += 1;
                    ch = match in_file.next() {
                        None => {
                            should_read = true;
                            break;
                        }
                        Some(c) => c?,
                    };
                }
                instruction_list.push_back("\t\tldrb w2, [x0]".into());
                instruction_list.push_back(format!("\t\tsub w2, w2, #{}", counter));
                instruction_list.push_back("\t\tstrb w2, [x0]".into());
            }
            '.' => {
                // write character from position
                instruction_list.push_back("\t\tbl write_byte".into());
                should_read = true;
            }
            ',' => {
                // write character into position
                instruction_list.push_back("\t\tbl read_byte".into());
                should_read = true;
            }
            '[' => {
                // first add the label and the compare instruction
                instruction_list.push_back(format!("\t{}:", 10 + bracket_depth));
                instruction_list.push_back("\t\tldrb w2, [x0]".into());
                instruction_list.push_back("\t\tcmp w2, #0".into());
                instruction_list.push_back(format!("\t\tbeq {}f", 10 + bracket_depth));
                // but add this empty instruction's index to the stack
                bracket_depth += 1;
                should_read = true;
            }
            ']' => {
                bracket_depth -= 1;
                if bracket_depth < 0 {
                    return Err("Error while parsing brainfuck code: unmatched ] in code".into());
                }
                instruction_list.push_back(format!("\t\tb {}b", 10 + bracket_depth));
                instruction_list.push_back(format!("\t{}:", 10 + bracket_depth));
                should_read = true;
            }
            _ => {} //ignore character
        }
    }

    if bracket_depth != 0 {
        return Err("Error while parsing brainfuck code: unmatched [ in code".into());
    }

    // epilogue
    instruction_list.push_back("".into());
    instruction_list.push_back("\t\tmov sp, x29".into());
    instruction_list.push_back("\t\tldp x29, x30, [sp], #0x10".into());
    instruction_list.push_back("\t\tret".into());

    for line in instruction_list {
        let _ = writeln!(out_file, "{}", line);
    }

    return Ok(out_file_path);
}

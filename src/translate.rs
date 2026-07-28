use std::{
    collections::VecDeque,
    fs::File,
    io::Write,
    path::{Path, PathBuf},
};

use crate::charstream::{CharStream, Encoding};
use crate::helpers::create_temp_file;

pub type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

pub fn generate_asm_file<F>(file: F, setup: bool, target: &str) -> Result<PathBuf>
where
    F: AsRef<Path>,
{
    match target {
        "x64-linux" | "x64-windows-gnu" | "x64-windows-msvc" | "x64-macos" => {
            generate_asm_file_x64(file, setup, target)
        }
        "aarch64-macos" => generate_asm_file_aarch(file, setup, target),
        _ => unreachable!(),
    }
}

pub fn generate_asm_file_x64<F>(file: F, setup: bool, target: &str) -> Result<PathBuf>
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
    if !target.contains("macos") {
        instruction_list.push_back(format!(".type {}, @function", func_name));
    }
    instruction_list.push_back(format!("{}:", func_name));

    if setup {
        instruction_list.push_back("call grow_ribbon".into());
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
                instruction_list.push_back("incq %rdi".into());
                instruction_list.push_back("cmpq %rdi, %rbx".into());
                instruction_list.push_back("ja 1f".into());
                // grow the ribbon from the right
                instruction_list.push_back("call grow_ribbon".into());
                instruction_list.push_back("1:".into());
            }
            '<' => {
                // first check if we're falling out of the ribbon to the left
                instruction_list.push_back("decq %rdi".into());
                instruction_list.push_back("cmpq ribbon_addr(%rip), %rdi".into());
                instruction_list.push_back("jae 1f".into());
                // uh ohhhh!! illegal move. close program immediate;y
                instruction_list.push_back("call crash_out_of_bound".into());
                instruction_list.push_back("1:".into());
            }
            '+' => {
                instruction_list.push_back("incb (%rdi)".into());
            }
            '-' => {
                instruction_list.push_back("decb (%rdi)".into());
            }
            '.' => {
                // write character from position
                instruction_list.push_back("call write_byte".into());
            }
            ',' => {
                // write character into position
                instruction_list.push_back("call read_byte".into());
            }
            '[' => {
                // first add the label and the compare instruction
                instruction_list.push_back(format!("{}:", 10 + bracket_depth));
                instruction_list.push_back("cmpb $0, (%rdi)".into());
                instruction_list.push_back(format!("je {}f", 10 + bracket_depth));
                // but add this empty instruction's index to the stack
                bracket_depth += 1;
            }
            ']' => {
                bracket_depth -= 1;
                if bracket_depth < 0 {
                    return Err("Error while parsing brainfuck code: unmatched ] in code".into());
                }
                instruction_list.push_back(format!("jmp {}b", 10 + bracket_depth));
                instruction_list.push_back(format!("{}:", 10 + bracket_depth));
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

pub fn generate_asm_file_aarch<F>(file: F, setup: bool, _target: &str) -> Result<PathBuf>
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
    instruction_list.push_back("stp x29, x30, [sp, #-0x10]!".into());
    instruction_list.push_back("mov x29, sp".into());

    if setup {
        instruction_list.push_back("bl grow_ribbon".into());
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
                instruction_list.push_back("add x0, x0, #1".into());
                instruction_list.push_back("cmp x1, x0".into());
                instruction_list.push_back("bhi 1f".into());
                // grow the ribbon from the right
                instruction_list.push_back("bl grow_ribbon".into());
                instruction_list.push_back("1:".into());
            }
            '<' => {
                // first check if we're falling out of the ribbon to the left
                instruction_list.push_back("sub x0, x0, #1".into());
                //instruction_list.push_back("ldr x2, =ribbon_addr".into());
                //instruction_list.push_back("ldr x2, [x2]".into());
                instruction_list.push_back("adrp x2, ribbon_addr@PAGE".into());
                instruction_list.push_back("add x2, x2, ribbon_addr@PAGEOFF".into());
                instruction_list.push_back("ldr x2, [x2]".into());
                instruction_list.push_back("cmp x0, x2".into());
                instruction_list.push_back("bhs 1f".into());
                // uh ohhhh!! illegal move. close program immediate;y
                instruction_list.push_back("bl crash_out_of_bound".into());
                instruction_list.push_back("1:".into());
            }
            '+' => {
                instruction_list.push_back("ldrb w2, [x0]".into());
                instruction_list.push_back("add w2, w2, #1".into());
                instruction_list.push_back("strb w2, [x0]".into());
            }
            '-' => {
                instruction_list.push_back("ldrb w2, [x0]".into());
                instruction_list.push_back("sub w2, w2, #1".into());
                instruction_list.push_back("strb w2, [x0]".into());
            }
            '.' => {
                // write character from position
                instruction_list.push_back("bl write_byte".into());
            }
            ',' => {
                // write character into position
                instruction_list.push_back("bl read_byte".into());
            }
            '[' => {
                // first add the label and the compare instruction
                instruction_list.push_back(format!("{}:", 10 + bracket_depth));
                instruction_list.push_back("ldrb w2, [x0]".into());
                instruction_list.push_back("cmp w2, #0".into());
                instruction_list.push_back(format!("beq {}f", 10 + bracket_depth));
                // but add this empty instruction's index to the stack
                bracket_depth += 1;
            }
            ']' => {
                bracket_depth -= 1;
                if bracket_depth < 0 {
                    return Err("Error while parsing brainfuck code: unmatched ] in code".into());
                }
                instruction_list.push_back(format!("b {}b", 10 + bracket_depth));
                instruction_list.push_back(format!("{}:", 10 + bracket_depth));
            }
            _ => {} //ignore character
        }
    }

    if bracket_depth != 0 {
        return Err("Error while parsing brainfuck code: unmatched [ in code".into());
    }

    // epilogue
    instruction_list.push_back("mov sp, x29".into());
    instruction_list.push_back("ldp x29, x30, [sp], #0x10".into());
    instruction_list.push_back("ret".into());

    for line in instruction_list {
        let _ = writeln!(out_file, "{}", line);
    }

    return Ok(out_file_path);
}

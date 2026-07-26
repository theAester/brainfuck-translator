use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::cmd::Mode;

pub type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

pub fn create_temp_file(name: impl AsRef<Path>) -> Result<PathBuf> {
    let mut p = std::env::temp_dir();
    // Put it in the temp dir, with whatever name the caller provides.
    // (No extension mangling here.)
    p.push(name);
    let _ = File::create(&p);
    Ok(p)
}

pub fn concat_file(from: impl AsRef<Path>, into: impl AsRef<Path>) -> Result<()> {
    // "concat_file" here is implemented as: read `from` and append it to `into`.
    use std::fs::OpenOptions;
    use std::io::{Read, Write};

    let from = from.as_ref();
    let into = into.as_ref();

    let mut input = Vec::new();
    std::fs::File::open(from)?.read_to_end(&mut input)?;

    let mut out = OpenOptions::new().create(true).append(true).open(into)?;
    out.write_all(&input)?;
    out.flush()?;
    Ok(())
}

pub fn concat_text_file(from: impl AsRef<str>, into: impl AsRef<Path>) -> Result<()> {
    // "concat_file" here is implemented as: read `from` and append it to `into`.

    let from = from.as_ref();
    let into = into.as_ref();

    let mut out = OpenOptions::new().create(true).append(true).open(into)?;
    let _ = out.write_all(from.as_bytes());
    out.flush()?;
    Ok(())
}

pub fn concat_text_beginning_file(from: impl AsRef<str>, into: impl AsRef<Path>) -> Result<()> {
    // "concat_file" here is implemented as: read `from` and append it to `into`.
    use std::fs::OpenOptions;
    use std::io::{Read, Write};

    let from = from.as_ref();
    let into = into.as_ref();

    let mut input = Vec::new();
    std::fs::File::open(into)?.read_to_end(&mut input)?;

    let mut out = OpenOptions::new()
        .create(true)
        .write(true)
        .append(false)
        .open(into)?;
    out.write_all(from.as_bytes())?;
    out.write_all(&input)?;
    out.flush()?;
    Ok(())
}

pub fn assemble_file(
    file: impl AsRef<Path>,
    mode: &Mode,
    target: &String,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let file = file.as_ref();
    let out: PathBuf = match mode {
        Mode::Exec => file.with_file_name("a.exe"), // on macOS this is really just an executable
        Mode::Lib => file.with_file_name("liba.o"), // relocatable
        Mode::Shared => file.with_file_name("liba.so"),
        Mode::Raw => file.with_file_name("a.o"), // relocatable
    };

    let mut gcc = Command::new("gcc");

    // macOS arm64: make the intent explicit
    if target == "aarch64-macos" {
        gcc.arg("-arch").arg("arm64");
    } else if target == "x64-macos" {
        println!("YESSSSSS");
        gcc.arg("-arch").arg("x86_64");
    } else {
        gcc.args(["-no-pie", "-fno-pie"]);
    }

    match mode {
        Mode::Exec => {
            // assemble + link with libc/startup (DO NOT use -nostdlib)
            gcc.args(["-O0", "-g"]);
            gcc.arg(file);
            gcc.arg("-o").arg(&out);
            // If you get PIC/PIE weirdness, you can force non-PIE:
            // gcc.args(["-no-pie", "-fno-pie"]);
        }
        Mode::Raw | Mode::Lib => {
            // relocatable object only; do NOT link/start libc here
            // (and therefore your libc calls would require an eventual final link step)
            gcc.args(["-O0", "-g", "-c"]);
            gcc.arg(file);
            gcc.arg("-o").arg(&out);

            // If you specifically want a relocatable "single .o" style output, -c is the right tool.
        }
        Mode::Shared => {
            // shared object build
            gcc.args(["-O0", "-g", "-shared"]);
            gcc.arg(file);
            gcc.arg("-o").arg(&out);

            // Note: your assembly must be PIC-compatible for shared libs.
            // (If you see relocation errors, you'll need to assemble with PIC instructions.)
        }
    }

    let status = gcc.status()?;
    if !status.success() {
        return Err(format!("gcc failed for {}", file.display()).into());
    }

    Ok(out)
}

/*

pub fn assemble_file(file: impl AsRef<Path>, mode: &Mode) -> Result<PathBuf> {
    let file = file.as_ref();

    let assembled = file.with_file_name("a.out");

    // Assemble input into a.out using `as` (unchanged)
    let status = Command::new("as")
        .arg(file)
        .arg("-g")
        .arg("-o")
        .arg(&assembled)
        .status()?;
    if !status.success() {
        return Err(format!("`as` failed for {}", file.display()).into());
    }

    // Final output name
    let out: PathBuf = match mode {
        Mode::Exec => file.with_file_name("a.exe"),
        Mode::Lib => file.with_file_name("liba.o"),
        Mode::Shared => file.with_file_name("liba.so"),
        Mode::Raw => file.with_file_name("a.o"),
    };

    // Link using gcc instead of ld, so the ELF interpreter is correct.
    // Keep it minimal (no PIE) by default.
    let mut gcc = Command::new("gcc");

    // We link the already-assembled file.
    gcc.arg(&assembled).arg("-o").arg(&out);

    // Avoid PIE (so it behaves like a straightforward ld-linked binary)
    gcc.args(["-no-pie", "-fno-pie", "-g"]);

    match mode {
        Mode::Exec => {
            // Minimal exec: do not force libc unless your asm needs it.
            // If your asm uses syscalls and has its own _start, this is usually best.
        }
        Mode::Raw => {
            // Your "raw" mode currently calls ld without -shared; gcc will do the same
            // (still no PIE) but we likely want no stdlib unless you need it.
            gcc.arg("-nostdlib");
        }
        Mode::Lib => {
            // For a static-ish "library output", gcc doesn't produce .o "libs" by itself
            // via linking; it typically creates executables/shared objects.
            // If your goal is just "object file", you should use -r instead of linking.
            // Here we mirror your old behavior as closely as possible: make a relocatable.
            //
            // IMPORTANT: This changes semantics vs your prior `ld` approach that named it liba.o.
            // If you truly want a relocatable object, do:
            // gcc -nostdlib -c -o liba.o a.out
            //
            // But since you want linking behavior, we’ll use -r to keep it relocatable.
            gcc.args(["-nostdlib", "-r"]);
            // Note: -r ignores -shared; it makes a single relocatable.
        }
        Mode::Shared => {
            // Shared library: needs -shared (and generally -fPIC at compile time, but
            // your flow is assembly -> link; many assemblers let you set PIC in asm).
            gcc.args(["-shared"]);
            // If your asm is not PIC, the link may fail; you'd need to assemble with PIC.
            // Example: gcc also can't retroactively fix non-PIC code.
        }
    }

    // If you really need libc (e.g., your asm expects it), remove -nostdlib from Exec/Raw
    // and add -lc like you did with ld. For most syscalls/standalone asm, -nostdlib is correct.
    //
    // gcc.arg("-lc"); // only if needed

    let status = gcc.status()?;
    if !status.success() {
        return Err(format!("`gcc` failed for input {}", assembled.display()).into());
    }

    Ok(out)
}
*/

/*
pub fn assemble_file(file: impl AsRef<Path>, mode: &Mode) -> Result<PathBuf> {
    let file = file.as_ref();

    // Assemble input into a.out
    // NOTE: this assumes `as` is in PATH and output name is a.out.
    let assembled = file.with_file_name("a.out");
    let status = Command::new("as")
        .arg(file)
        .arg("-g")
        .arg("-o")
        .arg(&assembled)
        .status()?;
    if !status.success() {
        return Err(format!("`as` failed for {}", file.display()).into());
    }

    // Link a.out into the final output based on mode
    let out: PathBuf = match mode {
        Mode::Exec => file.with_file_name("a.exe"),
        Mode::Lib => file.with_file_name("liba.o"),
        Mode::Shared => file.with_file_name("liba.so"),
        Mode::Raw => file.with_file_name("a.o"),
    };

    // For Lib/Shared you said: link into "lib", "sharedlib" or executable.
    // We'll model:
    // - Exec: produce an executable (no special flags)
    // - Lib/Shared: produce a shared library (using -shared -fPIC style flags would
    //   normally be part of compilation; here we just do linking flags).
    let mut ld = Command::new("ld");
    ld.arg(&assembled);
    ld.arg("-lc");

    match mode {
        Mode::Exec => {
            // executable
        }
        Mode::Lib | Mode::Shared => {
            ld.arg("-shared");
        }
        Mode::Raw => {
            // For Raw, you might want to just copy/return a.out; but your spec says ld links it.
            // We'll still link without shared flag, into the raw output name.
        }
    }

    ld.arg("-o").arg(&out);

    let status = ld.status()?;
    if !status.success() {
        return Err(format!("`ld` failed for input {}", assembled.display()).into());
    }

    Ok(out)
}
*/
pub fn copy_file(from: impl AsRef<Path>, to: impl AsRef<Path>) -> Result<()> {
    std::fs::copy(from.as_ref(), to.as_ref())?;
    Ok(())
}

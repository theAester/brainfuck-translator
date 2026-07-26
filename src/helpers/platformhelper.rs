#[allow(unreachable_code)]
pub fn platform_id() -> &'static str {
    // 1) x64 linux (any)
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        return "x64-linux";
    }

    // 2) x64 windows (gnu)
    #[cfg(all(windows, target_arch = "x86_64", target_env = "gnu"))]
    {
        return "x64-windows-gnu";
    }

    // 3) x64 windows (msvc)
    #[cfg(all(windows, target_arch = "x86_64", target_env = "msvc"))]
    {
        return "x64-windows-msvc";
    }

    // 4) x64 macos
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        return "x64-macos";
    }

    // 5) aarch64 macos (Series M)
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        return "aarch64-macos";
    }

    // Fallback (compile-time)
    "unsupported-target"
}

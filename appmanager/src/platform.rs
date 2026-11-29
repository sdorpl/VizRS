//! System, procesor i sposób instalacji na Linuksie (deb / rpm / AppImage).

use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Linux,
    Windows,
    Macos,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch {
    X86_64,
    Aarch64,
}

/// Menedżer paczek Linuksa, którym instalujemy `.deb` / `.rpm`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxPkg {
    /// Debian, Ubuntu, Mint… – `apt-get install ./paczka.deb`
    Apt,
    /// Fedora, RHEL – `dnf install ./paczka.rpm`
    Dnf,
    /// openSUSE – `zypper install ./paczka.rpm`
    Zypper,
    /// bez apt / dnf / zypper – tylko AppImage
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Platform {
    pub os: Os,
    pub arch: Arch,
    pub pkg: LinuxPkg,
}

impl Platform {
    pub fn current() -> Option<Platform> {
        let os = if cfg!(target_os = "linux") {
            Os::Linux
        } else if cfg!(windows) {
            Os::Windows
        } else if cfg!(target_os = "macos") {
            Os::Macos
        } else {
            return None;
        };
        let arch = match std::env::consts::ARCH {
            "x86_64" => Arch::X86_64,
            "aarch64" => Arch::Aarch64,
            _ => return None,
        };
        let pkg = if os == Os::Linux {
            linux_pkg(|p| Path::new(p).exists())
        } else {
            LinuxPkg::None
        };
        Some(Platform { os, arch, pkg })
    }

    pub fn label(&self) -> String {
        let os = match self.os {
            Os::Linux => match self.pkg {
                LinuxPkg::Apt => "Linux (deb)",
                LinuxPkg::Dnf | LinuxPkg::Zypper => "Linux (rpm)",
                LinuxPkg::None => "Linux",
            },
            Os::Windows => "Windows",
            Os::Macos => "macOS",
        };
        let arch = match self.arch {
            Arch::X86_64 => "x86_64",
            Arch::Aarch64 => {
                if self.os == Os::Macos {
                    "Apple Silicon"
                } else {
                    "arm64"
                }
            }
        };
        format!("{os} · {arch}")
    }
}

fn linux_pkg(exists: impl Fn(&str) -> bool) -> LinuxPkg {
    let any = |names: &[&str]| {
        names.iter().any(|n| {
            ["/usr/bin/", "/bin/", "/usr/sbin/"]
                .iter()
                .any(|d| exists(&format!("{d}{n}")))
        })
    };
    if any(&["apt-get"]) && any(&["dpkg"]) {
        LinuxPkg::Apt
    } else if any(&["dnf", "dnf5"]) && any(&["rpm"]) {
        LinuxPkg::Dnf
    } else if any(&["zypper"]) && any(&["rpm"]) {
        LinuxPkg::Zypper
    } else {
        LinuxPkg::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_package_manager() {
        let has = |set: &'static [&'static str]| move |p: &str| set.contains(&p);
        assert_eq!(linux_pkg(has(&["/usr/bin/apt-get", "/usr/bin/dpkg"])), LinuxPkg::Apt);
        assert_eq!(linux_pkg(has(&["/usr/bin/dnf", "/usr/bin/rpm"])), LinuxPkg::Dnf);
        assert_eq!(linux_pkg(has(&["/usr/bin/zypper", "/bin/rpm"])), LinuxPkg::Zypper);
        // samo rpm (np. Arch z rpm-tools) – bez menedżera, tylko AppImage
        assert_eq!(linux_pkg(has(&["/usr/bin/rpm"])), LinuxPkg::None);
        assert_eq!(linux_pkg(has(&[])), LinuxPkg::None);
    }
}

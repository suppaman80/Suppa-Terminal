// SPDX-License-Identifier: GPL-3.0-or-later
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Distro {
    UbuntuDebian,
    FedoraNobara,
    Bazzite,
    Arch,
    OpenSuse,
    Alpine,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShellChoice {
    UserDefault,
    CleanBash,
}

pub(crate) fn bash_path() -> Option<String> {
    ["/bin/bash", "/usr/bin/bash"]
        .into_iter()
        .find(|path| is_executable(Path::new(path)))
        .map(str::to_owned)
        .or_else(|| executable_from_path("bash"))
}

fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    fs::metadata(path)
        .map(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

fn executable_from_path(name: &str) -> Option<String> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).find_map(|directory| {
        let candidate = directory.join(name);
        is_executable(&candidate).then(|| candidate.to_string_lossy().into_owned())
    })
}

pub(crate) fn command_exists(name: &str) -> bool {
    executable_from_path(name).is_some()
}

pub(crate) fn default_shell_path() -> String {
    std::env::var("SHELL")
        .ok()
        .filter(|path| is_executable(Path::new(path)))
        .or_else(bash_path)
        .or_else(|| {
            ["/bin/sh", "/usr/bin/sh"]
                .into_iter()
                .find(|path| is_executable(Path::new(path)))
                .map(str::to_owned)
        })
        .or_else(|| executable_from_path("sh"))
        .unwrap_or_else(|| "/bin/sh".to_owned())
}

impl Distro {
    pub(crate) const ALL: [Self; 7] = [
        Self::UbuntuDebian,
        Self::FedoraNobara,
        Self::Bazzite,
        Self::Arch,
        Self::OpenSuse,
        Self::Alpine,
        Self::Other,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::UbuntuDebian => "Ubuntu / Debian / Mint",
            Self::FedoraNobara => "Fedora / Nobara",
            Self::Bazzite => "Bazzite",
            Self::Arch => "Arch / Manjaro",
            Self::OpenSuse => "openSUSE",
            Self::Alpine => "Alpine",
            Self::Other => "Altra distribuzione",
        }
    }

    pub(crate) fn package_manager(self) -> &'static str {
        match self {
            Self::UbuntuDebian => "APT",
            Self::FedoraNobara => "DNF",
            Self::Bazzite => "rpm-ostree e Flatpak",
            Self::Arch => "pacman",
            Self::OpenSuse => "zypper",
            Self::Alpine => "apk",
            Self::Other => "comandi generali",
        }
    }

    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::UbuntuDebian => "ubuntu-debian",
            Self::FedoraNobara => "fedora-nobara",
            Self::Bazzite => "bazzite",
            Self::Arch => "arch",
            Self::OpenSuse => "opensuse",
            Self::Alpine => "alpine",
            Self::Other => "other",
        }
    }

    #[cfg(test)]
    pub(crate) fn from_key(key: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|distro| distro.key() == key)
    }

    pub(crate) fn detect() -> Self {
        fs::read_to_string("/etc/os-release")
            .map(|contents| from_os_release(&contents))
            .unwrap_or(Self::Other)
    }
}

fn os_release_value(contents: &str, key: &str) -> String {
    contents
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(name, _)| name.trim() == key)
        .map(|(_, value)| value.trim().trim_matches('"').to_ascii_lowercase())
        .unwrap_or_default()
}

pub(crate) fn from_os_release(contents: &str) -> Distro {
    let id = os_release_value(contents, "ID");
    let like = os_release_value(contents, "ID_LIKE");

    if id.contains("bazzite") {
        return Distro::Bazzite;
    }
    if id.contains("nobara")
        || id.contains("fedora")
        || like.contains("fedora")
        || like.contains("rhel")
        || matches!(
            id.as_str(),
            "rhel" | "centos" | "rocky" | "almalinux" | "ol" | "oracle" | "scientific"
        )
    {
        return Distro::FedoraNobara;
    }
    if like.contains("debian")
        || like.contains("ubuntu")
        || matches!(
            id.as_str(),
            "ubuntu"
                | "debian"
                | "linuxmint"
                | "mint"
                | "pop"
                | "elementary"
                | "kali"
                | "raspbian"
                | "devuan"
                | "zorin"
                | "parrot"
                | "neon"
                | "deepin"
                | "mx"
        )
    {
        return Distro::UbuntuDebian;
    }
    if id.contains("arch")
        || id == "manjaro"
        || like.contains("arch")
        || matches!(
            id.as_str(),
            "endeavouros" | "cachyos" | "garuda" | "artix" | "arcolinux" | "blackarch" | "steamos"
        )
    {
        return Distro::Arch;
    }
    if id.contains("opensuse") || id.contains("suse") || like.contains("suse") {
        return Distro::OpenSuse;
    }
    if id == "alpine" || like.contains("alpine") {
        return Distro::Alpine;
    }
    Distro::Other
}

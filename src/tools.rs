// SPDX-License-Identifier: GPL-3.0-or-later
use crate::distro::command_exists;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Tool {
    Flatpak,
    Docker,
    Podman,
    Ufw,
    Firewalld,
    Nft,
    Iptables,
    Iproute2,
    Systemd,
    RpmOstree,
    Smartctl,
    Tcpdump,
    Jq,
    Rsync,
    Curl,
    Nmcli,
}

impl Tool {
    pub(crate) const ALL: [Tool; 16] = [
        Tool::Flatpak,
        Tool::Docker,
        Tool::Podman,
        Tool::Ufw,
        Tool::Firewalld,
        Tool::Nft,
        Tool::Iptables,
        Tool::Iproute2,
        Tool::Systemd,
        Tool::RpmOstree,
        Tool::Smartctl,
        Tool::Tcpdump,
        Tool::Jq,
        Tool::Rsync,
        Tool::Curl,
        Tool::Nmcli,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Tool::Flatpak => "Flatpak",
            Tool::Docker => "Docker",
            Tool::Podman => "Podman",
            Tool::Ufw => "ufw",
            Tool::Firewalld => "firewalld (firewall-cmd)",
            Tool::Nft => "nftables (nft)",
            Tool::Iptables => "iptables",
            Tool::Iproute2 => "iproute2 (ip / ss)",
            Tool::Systemd => "systemd (systemctl)",
            Tool::RpmOstree => "rpm-ostree",
            Tool::Smartctl => "smartmontools (smartctl)",
            Tool::Tcpdump => "tcpdump",
            Tool::Jq => "jq",
            Tool::Rsync => "rsync",
            Tool::Curl => "curl",
            Tool::Nmcli => "NetworkManager (nmcli)",
        }
    }

    fn binaries(self) -> &'static [&'static str] {
        match self {
            Tool::Flatpak => &["flatpak"],
            Tool::Docker => &["docker"],
            Tool::Podman => &["podman"],
            Tool::Ufw => &["ufw"],
            Tool::Firewalld => &["firewall-cmd"],
            Tool::Nft => &["nft"],
            Tool::Iptables => &["iptables"],
            Tool::Iproute2 => &["ip", "ss"],
            Tool::Systemd => &["systemctl"],
            Tool::RpmOstree => &["rpm-ostree"],
            Tool::Smartctl => &["smartctl"],
            Tool::Tcpdump => &["tcpdump"],
            Tool::Jq => &["jq"],
            Tool::Rsync => &["rsync"],
            Tool::Curl => &["curl"],
            Tool::Nmcli => &["nmcli"],
        }
    }

    pub(crate) fn for_command(command: &str) -> Option<Tool> {
        let command = command.trim();
        let command = command.strip_prefix("sudo ").unwrap_or(command).trim();
        let first = command
            .split(|character: char| character == ' ' || character == '\t')
            .next()
            .unwrap_or_default();
        let tool = match first {
            "flatpak" => Tool::Flatpak,
            "docker" => Tool::Docker,
            "podman" => Tool::Podman,
            "ufw" => Tool::Ufw,
            "firewall-cmd" => Tool::Firewalld,
            "nft" => Tool::Nft,
            "iptables" => Tool::Iptables,
            "ip" | "ss" => Tool::Iproute2,
            "systemctl" | "journalctl" => Tool::Systemd,
            "rpm-ostree" => Tool::RpmOstree,
            "smartctl" => Tool::Smartctl,
            "tcpdump" => Tool::Tcpdump,
            "jq" => Tool::Jq,
            "rsync" => Tool::Rsync,
            "curl" => Tool::Curl,
            "nmcli" => Tool::Nmcli,
            _ => return None,
        };
        Some(tool)
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Tools {
    installed: HashSet<Tool>,
}

impl Tools {
    pub(crate) fn detect() -> Self {
        let installed = Tool::ALL
            .into_iter()
            .filter(|tool| tool.binaries().iter().any(|name| command_exists(name)))
            .collect();
        Self { installed }
    }

    pub(crate) fn has(&self, tool: Tool) -> bool {
        self.installed.contains(&tool)
    }
}

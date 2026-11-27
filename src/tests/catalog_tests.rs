// SPDX-License-Identifier: GPL-3.0-or-later
use crate::catalog::{Risk, command_catalog, command_example, command_explanation, risk_for};
use crate::distro::Distro;
use crate::theme::COMMAND_CATEGORIES;

#[test]
fn ubuntu_catalog_has_apt_commands() {
    let catalog = command_catalog(Distro::UbuntuDebian);
    assert!(
        catalog
            .iter()
            .any(|entry| entry.command == "sudo apt update")
    );
    assert!(
        catalog
            .iter()
            .any(|entry| entry.command == "sudo apt install <pacchetto>" && entry.needs_edit)
    );
    assert!(
        !catalog
            .iter()
            .any(|entry| entry.command == "sudo dnf upgrade --refresh")
    );
}

#[test]
fn fedora_and_bazzite_do_not_show_apt_commands() {
    for distro in [Distro::FedoraNobara, Distro::Bazzite] {
        let catalog = command_catalog(distro);
        assert!(
            !catalog
                .iter()
                .any(|entry| entry.command == "sudo apt update")
        );
    }
    assert!(
        command_catalog(Distro::FedoraNobara)
            .iter()
            .any(|entry| entry.command == "sudo dnf upgrade --refresh")
    );
    assert!(
        command_catalog(Distro::Bazzite)
            .iter()
            .any(|entry| entry.command == "rpm-ostree status")
    );
}

#[test]
fn unknown_distribution_does_not_suggest_package_manager_commands() {
    let catalog = command_catalog(Distro::Other);
    assert!(!catalog.iter().any(|entry| {
        entry.command.starts_with("sudo apt")
            || entry.command.starts_with("sudo dnf")
            || entry.command.starts_with("sudo pacman")
    }));
    assert!(
        catalog
            .iter()
            .any(|entry| entry.command == "cat /etc/os-release")
    );
}

#[test]
fn commands_with_parameters_are_marked_for_editing() {
    let catalog = command_catalog(Distro::UbuntuDebian);
    let grep = catalog
        .iter()
        .find(|entry| entry.command.starts_with("grep "))
        .expect("grep command should be available");
    assert!(grep.needs_edit);
}

#[test]
fn command_details_include_specific_explanation_and_example() {
    let catalog = command_catalog(Distro::UbuntuDebian);
    let grep = catalog
        .iter()
        .find(|entry| entry.command.starts_with("grep "))
        .expect("grep command should be available");
    assert!(command_explanation(grep).contains("numero di riga"));
    assert_eq!(
        command_example(grep),
        "grep -Rni --include='*.log' \"connection refused\" /var/log"
    );
}

#[test]
fn ping_guide_explains_linux_l_and_s_options() {
    let catalog = command_catalog(Distro::FedoraNobara);
    let ping = catalog
        .iter()
        .find(|entry| entry.command == "ping -c 4 1.1.1.1")
        .expect("ping command should be available");
    let guide = command_explanation(ping);
    assert!(guide.contains("-l NUMERO"));
    assert!(guide.contains("-s BYTE"));
    assert!(guide.contains("non imposta la dimensione"));
}

#[test]
fn fedora_catalog_has_extended_firewall_and_service_guides() {
    let fedora = command_catalog(Distro::FedoraNobara);
    assert!(fedora.len() >= 40);
    assert!(fedora.iter().any(|entry| entry.category == "Servizi e log"));

    let iptables = fedora
        .iter()
        .find(|entry| entry.command.starts_with("sudo iptables -A INPUT"))
        .expect("iptables allow-rule guide should be available");
    assert!(iptables.needs_edit);
    assert!(command_explanation(iptables).contains("preferisci firewalld"));

    let bazzite = command_catalog(Distro::Bazzite);
    assert!(
        !bazzite
            .iter()
            .any(|entry| entry.command.starts_with("sudo iptables -A INPUT"))
    );
    assert!(
        bazzite
            .iter()
            .any(|entry| entry.command == "sudo rpm-ostree install <pacchetto>")
    );
}

#[test]
fn package_manager_guides_are_adapted_for_supported_distributions() {
    let cases = [
        (
            Distro::UbuntuDebian,
            "sudo apt full-upgrade",
            "rimozione di pacchetti",
        ),
        (Distro::Bazzite, "rpm-ostree upgrade", "immutabile"),
        (Distro::Arch, "sudo pacman -Syu", "aggiornamenti parziali"),
        (Distro::OpenSuse, "sudo zypper dup", "Tumbleweed"),
        (Distro::Alpine, "sudo apk upgrade", "stable o edge"),
    ];

    for (distro, command, expected_note) in cases {
        let entry = command_catalog(distro)
            .into_iter()
            .find(|entry| entry.command == command)
            .unwrap_or_else(|| panic!("missing guide command: {command}"));
        assert!(
            command_explanation(&entry).contains(expected_note),
            "guide for {command} should mention {expected_note}"
        );
    }
}

#[test]
fn firewall_guides_use_distribution_specific_frontends() {
    let ubuntu = command_catalog(Distro::UbuntuDebian);
    assert!(
        ubuntu
            .iter()
            .any(|entry| entry.command == "sudo ufw status verbose")
    );

    let opensuse = command_catalog(Distro::OpenSuse);
    assert!(
        opensuse
            .iter()
            .any(|entry| entry.command == "sudo firewall-cmd --state")
    );

    let arch = command_catalog(Distro::Arch);
    assert!(
        arch.iter()
            .any(|entry| entry.command == "sudo nft list ruleset")
    );
}

#[test]
fn service_guides_match_the_distribution_init_system() {
    let alpine = command_catalog(Distro::Alpine);
    assert!(
        alpine
            .iter()
            .any(|entry| entry.command == "rc-service <servizio> status")
    );
    assert!(
        !alpine
            .iter()
            .any(|entry| entry.command.starts_with("systemctl"))
    );

    let ubuntu = command_catalog(Distro::UbuntuDebian);
    assert!(
        ubuntu
            .iter()
            .any(|entry| entry.command == "systemctl --failed")
    );
}

#[test]
fn every_command_template_requires_editing_before_execution() {
    for distro in Distro::ALL {
        for entry in command_catalog(distro) {
            if entry.command.contains('<') {
                assert!(
                    entry.needs_edit,
                    "template should open the editor: {}",
                    entry.command
                );
            }
        }
    }
}

#[test]
fn advanced_diagnostic_and_text_guides_are_available() {
    let catalog = command_catalog(Distro::FedoraNobara);
    for command in [
        "sudo smartctl -a <dispositivo>",
        "systemd-analyze blame",
        "sudo lsof -iTCP:<porta> -sTCP:LISTEN -n -P",
        "setfacl -m u:<utente>:r-- <file>",
        "podman ps -a",
        "jq '.[] | {name, state}' <file.json>",
    ] {
        assert!(
            catalog.iter().any(|entry| entry.command == command),
            "missing advanced guide: {command}"
        );
    }

    let capture = catalog
        .iter()
        .find(|entry| entry.command.starts_with("sudo tcpdump"))
        .expect("packet capture guide should be available");
    assert!(command_explanation(capture).contains("PRIVACY"));
}

#[test]
fn docker_guides_cover_all_distributions_and_warn_before_changes() {
    for distro in Distro::ALL {
        let catalog = command_catalog(distro);
        let docker: Vec<_> = catalog
            .iter()
            .filter(|entry| entry.category == "Docker")
            .collect();
        assert!(docker.len() >= 45, "missing Docker guides for {distro:?}");
        assert!(
            docker
                .iter()
                .all(|entry| !entry.guide.is_empty() && !entry.example.is_empty())
        );
        for command in [
            "docker version",
            "docker ps -a",
            "docker run --name <nome> -d -p <porta_host>:<porta_container> <immagine>:<tag>",
            "docker volume ls",
            "docker network ls",
            "docker compose config",
            "docker compose down",
            "docker system prune",
            "docker volume prune",
        ] {
            assert!(
                docker.iter().any(|entry| entry.command == command),
                "missing {command} for {distro:?}"
            );
        }
        for command in [
            "docker compose down",
            "docker system prune",
            "docker volume prune",
        ] {
            let entry = docker
                .iter()
                .find(|entry| entry.command == command)
                .unwrap();
            assert!(entry.needs_edit);
            assert!(entry.guide.contains("ATTENZIONE"));
        }
        let version = docker
            .iter()
            .find(|entry| entry.command == "docker version")
            .unwrap();
        assert!(version.guide.contains("non essere installati"));
        assert!(version.guide.contains("privilegi amministrativi"));
    }
}

#[test]
fn portable_fedora_guides_are_available_across_distributions() {
    for distro in Distro::ALL {
        let catalog = command_catalog(distro);
        for command in [
            "nmcli device status",
            "nmcli connection show",
            "ip route get <indirizzo>",
            "sudo ss -tulpn",
            "curl -I <url>",
            "flatpak list --app",
            "flatpak search <testo>",
            "sudo iptables -S",
        ] {
            assert!(
                catalog.iter().any(|entry| entry.command == command),
                "missing {command} for {distro:?}"
            );
        }
    }
}

#[test]
fn distribution_equivalents_and_alpine_shell_variants_are_available() {
    for (distro, commands) in [
        (
            Distro::UbuntuDebian,
            &[
                "apt list --installed",
                "dpkg -S <percorso>",
                "sudo apt clean",
            ][..],
        ),
        (
            Distro::Arch,
            &[
                "pacman -Q",
                "pacman -Qo <percorso>",
                "pacman -Sg",
                "sudo pacman -Sc",
            ],
        ),
        (
            Distro::OpenSuse,
            &[
                "zypper search --installed-only",
                "rpm -qf <percorso>",
                "zypper patterns",
                "sudo zypper clean",
            ],
        ),
        (
            Distro::Alpine,
            &[
                "apk info -W <percorso>",
                "sudo rc-service <servizio> restart",
                "dmesg",
                "top",
                "umask",
            ],
        ),
        (Distro::Bazzite, &["rpm -qa", "rpm -qf <percorso>"]),
    ] {
        let catalog = command_catalog(distro);
        for command in commands {
            assert!(
                catalog.iter().any(|entry| entry.command == *command),
                "missing {command} for {distro:?}"
            );
        }
    }
    let alpine = command_catalog(Distro::Alpine);
    for command in ["dmesg -T", "top -o %CPU", "umask -S"] {
        assert!(!alpine.iter().any(|entry| entry.command == command));
    }
}

#[test]
fn docker_installation_is_first_and_matches_distribution() {
    for (distro, command, installs) in [
        (Distro::UbuntuDebian, "sudo apt install docker.io", true),
        (
            Distro::FedoraNobara,
            "sudo dnf install moby-engine docker-cli",
            true,
        ),
        (Distro::Arch, "sudo pacman -S docker docker-compose", true),
        (
            Distro::OpenSuse,
            "sudo zypper install docker docker-compose",
            true,
        ),
        (
            Distro::Alpine,
            "sudo apk add docker docker-cli-compose",
            true,
        ),
        (Distro::Bazzite, "command -v docker", false),
        (Distro::Other, "command -v docker", false),
    ] {
        let catalog = command_catalog(distro);
        let first = catalog
            .iter()
            .find(|entry| entry.category == "Docker")
            .unwrap();
        assert_eq!(first.command, command, "wrong install guide for {distro:?}");
        assert_eq!(first.needs_edit, installs);
        if !installs {
            assert!(first.guide.contains("non installa Docker"));
        }
    }
}

#[test]
fn security_guides_match_supported_security_frameworks() {
    let fedora = command_catalog(Distro::FedoraNobara);
    assert!(fedora.iter().any(|entry| entry.command == "getenforce"));
    assert!(
        fedora
            .iter()
            .any(|entry| entry.command == "sudo restorecon -n -Rv <percorso>")
    );

    let ubuntu = command_catalog(Distro::UbuntuDebian);
    assert!(ubuntu.iter().any(|entry| entry.command == "sudo aa-status"));
}

#[test]
fn every_catalog_entry_has_a_visible_category_and_unique_command() {
    for distro in Distro::ALL {
        let catalog = command_catalog(distro);
        for (index, entry) in catalog.iter().enumerate() {
            assert!(
                COMMAND_CATEGORIES.contains(&entry.category),
                "unrendered category {} for {}",
                entry.category,
                entry.command
            );
            assert!(
                catalog[..index]
                    .iter()
                    .all(|previous| previous.command != entry.command),
                "duplicate command {} for {:?}",
                entry.command,
                distro
            );
        }
    }
}

#[test]
fn risk_classification_matches_destructive_commands() {
    assert_eq!(risk_for("sudo rm -rf /var/cache"), Risk::Dangerous);
    assert_eq!(risk_for("docker system prune -a"), Risk::Dangerous);
    assert_eq!(risk_for("sudo dnf install htop"), Risk::Caution);
    assert_eq!(risk_for("systemctl restart sshd"), Risk::Caution);
    assert_eq!(risk_for("ls -lah"), Risk::Safe);
    assert_eq!(risk_for("ss -tulpn"), Risk::Safe);
}

#[test]
fn catalog_entries_expose_all_risk_levels() {
    let entries = command_catalog(Distro::FedoraNobara);
    assert!(entries.iter().any(|entry| entry.risk == Risk::Dangerous));
    assert!(entries.iter().any(|entry| entry.risk == Risk::Caution));
    assert!(entries.iter().any(|entry| entry.risk == Risk::Safe));
}

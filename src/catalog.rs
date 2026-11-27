// SPDX-License-Identifier: GPL-3.0-or-later
use crate::distro::Distro;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Risk {
    Safe,
    Caution,
    Dangerous,
}

impl Risk {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Risk::Safe => "BASSO",
            Risk::Caution => "MEDIO",
            Risk::Dangerous => "ALTO",
        }
    }
}

#[derive(Clone)]
pub(crate) struct CommandEntry {
    pub(crate) title: &'static str,
    pub(crate) command: &'static str,
    pub(crate) description: &'static str,
    pub(crate) category: &'static str,
    pub(crate) needs_edit: bool,
    pub(crate) guide: &'static str,
    pub(crate) example: &'static str,
    pub(crate) risk: Risk,
}

#[derive(Deserialize)]
struct RawCommand {
    title: String,
    command: String,
    description: String,
    category: String,
    #[serde(default)]
    needs_edit: bool,
    #[serde(default)]
    guide: String,
    #[serde(default)]
    example: String,
    risk: Risk,
    distros: Vec<String>,
}

#[derive(Deserialize)]
struct CatalogFile {
    command: Vec<RawCommand>,
}

struct CatalogItem {
    entry: CommandEntry,
    distros: Vec<String>,
}

fn leak(value: String) -> &'static str {
    Box::leak(value.into_boxed_str())
}

static CATALOG_ITEMS: OnceLock<Vec<CatalogItem>> = OnceLock::new();

fn all_items() -> &'static Vec<CatalogItem> {
    CATALOG_ITEMS.get_or_init(|| {
        let file: CatalogFile = toml::from_str(include_str!("../commands/catalog.toml"))
            .expect("bundled command catalog must be valid TOML");
        file.command
            .into_iter()
            .map(|raw| CatalogItem {
                entry: CommandEntry {
                    title: leak(raw.title),
                    command: leak(raw.command),
                    description: leak(raw.description),
                    category: leak(raw.category),
                    needs_edit: raw.needs_edit,
                    guide: leak(raw.guide),
                    example: leak(raw.example),
                    risk: raw.risk,
                },
                distros: raw.distros,
            })
            .collect()
    })
}

pub(crate) fn command_catalog(distro: Distro) -> Vec<CommandEntry> {
    let key = distro.key();
    all_items()
        .iter()
        .filter(|item| item.distros.iter().any(|d| d.as_str() == key))
        .map(|item| item.entry.clone())
        .collect()
}

const DANGEROUS_MARKERS: &[&str] = &[
    "rm -rf",
    "rm -fr",
    "rm -r",
    "rm -f",
    "of=/dev/",
    "> /dev/sd",
    "> /dev/nvme",
    "> /dev/vd",
    "> /dev/mmcblk",
    "> /etc/",
    "mkfs",
    "wipefs",
    "sgdisk",
    "fdisk",
    "parted",
    "badblocks -w",
    "blkdiscard",
    "shred",
    "truncate",
    "iptables -F",
    "iptables -X",
    "nft flush",
    "nft delete",
    "prune",
    "docker rm",
    "docker rmi",
    "docker volume rm",
    "docker network rm",
    "swapoff",
    "poweroff",
    "shutdown",
    "reboot",
    "userdel",
    "groupdel",
    "systemctl mask",
    "chmod -R 777",
    "chown -R",
];

const CAUTION_MARKERS: &[&str] = &[
    "install",
    "remove",
    "purge",
    "upgrade",
    "downgrade",
    "reinstall",
    "autoremove",
    "autoclean",
    "clean",
    "restart",
    "stop ",
    "start ",
    "enable",
    "disable",
    "unmask",
    "mask",
    "mount",
    "umount",
    "sysctl -w",
    "setenforce",
    "iptables -A",
    "iptables -I",
    "iptables -D",
    "nft add",
    "ufw allow",
    "ufw deny",
    "ufw enable",
    "ufw disable",
    "firewall-cmd --add",
    "firewall-cmd --remove",
    "firewall-cmd --reload",
    "modprobe",
    "kill",
    "chmod",
    "chown",
    "swapon",
    "grub",
    "update-grub",
    "relabel",
    "flush",
    "reload",
    "reset",
    "vacuum",
    "docker run",
    "docker exec",
    "docker start",
    "docker stop",
    "docker restart",
    "docker kill",
    "docker build",
    "docker push",
    "docker pull",
    "docker compose up",
    "docker compose down",
    "docker compose restart",
    "docker compose build",
    "rpm-ostree",
    "fstrim",
    "hostnamectl set",
    "timedatectl set",
    "useradd",
    "user mod",
    "usermod",
    "groupadd",
    "passwd",
];

pub(crate) fn risk_for(command: &str) -> Risk {
    let command = command.trim();
    if DANGEROUS_MARKERS
        .iter()
        .any(|marker| command.contains(marker))
    {
        return Risk::Dangerous;
    }
    if CAUTION_MARKERS
        .iter()
        .any(|marker| command.contains(marker))
    {
        return Risk::Caution;
    }
    Risk::Safe
}

pub(crate) fn command_explanation(entry: &CommandEntry) -> &'static str {
    if !entry.guide.is_empty() {
        return entry.guide;
    }

    match entry.command {
        "pwd" => {
            "Stampa il percorso assoluto della directory in cui si trova la shell. E' utile per orientarsi prima di cercare o modificare file."
        }
        "ls -lah" => {
            "Mostra file normali e nascosti, con permessi, proprietario, dimensione leggibile e data di modifica."
        }
        "grep -Rni \"<testo>\" <percorso>" => {
            "Cerca una parola o una frase nei file contenuti in una directory. -R include le sottodirectory, -n mostra il numero di riga e -i ignora maiuscole e minuscole."
        }
        "find <percorso> -iname \"<nome>\"" => {
            "Esplora una directory e le sue sottodirectory per trovare file il cui nome corrisponde al modello indicato. -iname ignora maiuscole e minuscole."
        }
        "df -h" => {
            "Mostra la capacita', lo spazio occupato e quello disponibile per ogni filesystem montato. L'opzione -h rende le dimensioni leggibili."
        }
        "free -h" => {
            "Riassume RAM e swap totali, usate e disponibili. La visualizzazione human-readable esprime i valori in unita' comprensibili."
        }
        "ps aux" => {
            "Elenca i processi attualmente visibili, includendo utente, utilizzo CPU e memoria e comando avviato."
        }
        "du -sh ." => {
            "Calcola la dimensione complessiva della directory corrente. -s produce un riepilogo e -h formatta la dimensione in modo leggibile."
        }
        "ip address" => {
            "Mostra le interfacce di rete e gli indirizzi IPv4/IPv6 assegnati, compreso lo stato delle interfacce."
        }
        "ping -c 4 1.1.1.1" => {
            "Invia quattro richieste ICMP all'indirizzo indicato e riporta tempi di risposta e pacchetti persi. La rete o il firewall possono bloccare le risposte."
        }
        "ip route" => {
            "Mostra le rotte di rete e il gateway predefinito usato per raggiungere reti esterne."
        }
        "sudo apt update" => {
            "Scarica gli indici aggiornati dei repository APT. Non installa aggiornamenti: rende disponibili le versioni piu' recenti per le successive operazioni."
        }
        "sudo apt upgrade" => {
            "Installa gli aggiornamenti disponibili per i pacchetti gia' presenti. APT mostra un riepilogo e puo' chiedere conferma nella shell."
        }
        "sudo apt autoremove" => {
            "Rimuove le dipendenze installate automaticamente che non sono piu' richieste da altri pacchetti."
        }
        _ if entry.command.starts_with("sudo apt install") => {
            "Installa uno o piu' pacchetti dai repository configurati. Sostituisci il segnaposto con il nome esatto del pacchetto."
        }
        _ if entry.command.starts_with("apt search") => {
            "Cerca nei nomi e nelle descrizioni dei pacchetti disponibili tramite gli indici APT locali."
        }
        "sudo dnf upgrade --refresh" => {
            "Aggiorna i metadati dei repository e installa gli aggiornamenti disponibili con DNF."
        }
        _ if entry.command.starts_with("sudo dnf install") => {
            "Installa il pacchetto indicato dai repository DNF configurati. DNF risolve automaticamente le dipendenze."
        }
        _ if entry.command.starts_with("dnf search") => {
            "Cerca pacchetti nei repository configurati per DNF."
        }
        "flatpak update" => {
            "Controlla gli aggiornamenti disponibili e aggiorna le applicazioni Flatpak installate."
        }
        "rpm-ostree status" => {
            "Mostra il deployment attivo e gli eventuali deployment in attesa sui sistemi immutabili basati su rpm-ostree."
        }
        "rpm-ostree upgrade" => {
            "Prepara un nuovo deployment del sistema immutabile. Le modifiche diventano attive dopo il riavvio."
        }
        "distrobox list" => "Elenca i container Distrobox disponibili e indica quali sono attivi.",
        "flatpak install flathub <app_id>" => {
            "Installa l'app Flatpak identificata dall'ID indicato, usando Flathub come remota."
        }
        "sudo pacman -Syu" => {
            "Sincronizza i database dei repository e aggiorna i pacchetti installati. Su Arch e' consigliato eseguire gli aggiornamenti di sistema completi."
        }
        _ if entry.command.starts_with("sudo pacman -S ") => {
            "Installa il pacchetto richiesto e le sue dipendenze dai repository configurati per pacman."
        }
        _ if entry.command.starts_with("pacman -Ss") => {
            "Cerca pacchetti nei database sincronizzati di pacman."
        }
        "sudo zypper refresh" => "Aggiorna i metadati dei repository configurati per zypper.",
        "sudo zypper update" => {
            "Installa gli aggiornamenti disponibili per i pacchetti installati."
        }
        _ if entry.command.starts_with("sudo zypper install") => {
            "Installa il pacchetto richiesto e le dipendenze risolte da zypper."
        }
        _ if entry.command.starts_with("zypper search") => {
            "Cerca pacchetti nei repository e nel catalogo locale di zypper."
        }
        "sudo apk update" => {
            "Aggiorna l'indice dei pacchetti dai repository configurati per Alpine."
        }
        "sudo apk upgrade" => {
            "Aggiorna i pacchetti installati alle versioni presenti nei repository."
        }
        _ if entry.command.starts_with("sudo apk add") => {
            "Installa il pacchetto indicato e le relative dipendenze con il package manager apk."
        }
        _ if entry.command.starts_with("apk search") => {
            "Cerca pacchetti nell'indice locale di apk."
        }
        "cat /etc/os-release" => {
            "Legge il file standard che contiene nome, versione e identificativo della distribuzione Linux."
        }
        _ => entry.description,
    }
}

pub(crate) fn command_example(entry: &CommandEntry) -> &'static str {
    if !entry.example.is_empty() {
        return entry.example;
    }

    match entry.command {
        "grep -Rni \"<testo>\" <percorso>" => "grep -Rni \"errore\" /var/log",
        "find <percorso> -iname \"<nome>\"" => "find ~/Documenti -iname \"*.pdf\"",
        "sudo apt install <pacchetto>" => "sudo apt install vlc",
        "apt search <testo>" => "apt search editor",
        "sudo dnf install <pacchetto>" => "sudo dnf install vlc",
        "dnf search <testo>" => "dnf search editor",
        "flatpak install flathub <app_id>" => "flatpak install flathub org.videolan.VLC",
        "sudo pacman -S <pacchetto>" => "sudo pacman -S vlc",
        "pacman -Ss <testo>" => "pacman -Ss editor",
        "sudo zypper install <pacchetto>" => "sudo zypper install vlc",
        "zypper search <testo>" => "zypper search editor",
        "sudo apk add <pacchetto>" => "sudo apk add curl",
        _ => entry.command,
    }
}

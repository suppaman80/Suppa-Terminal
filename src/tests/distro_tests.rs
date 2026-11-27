// SPDX-License-Identifier: GPL-3.0-or-later
use crate::distro::{Distro, from_os_release};

#[test]
fn os_release_detection_covers_common_distributions() {
    assert_eq!(from_os_release("ID=fedora\n"), Distro::FedoraNobara);
    assert_eq!(
        from_os_release("ID=nobara\nID_LIKE=\"fedora\"\n"),
        Distro::FedoraNobara
    );
    assert_eq!(
        from_os_release("ID=bazzite\nID_LIKE=\"fedora\"\n"),
        Distro::Bazzite
    );
    assert_eq!(
        from_os_release("ID=rocky\nID_LIKE=\"rhel centos fedora\"\n"),
        Distro::FedoraNobara
    );
    assert_eq!(
        from_os_release("ID=ubuntu\nID_LIKE=debian\n"),
        Distro::UbuntuDebian
    );
    assert_eq!(
        from_os_release("ID=kali\nID_LIKE=debian\n"),
        Distro::UbuntuDebian
    );
    assert_eq!(
        from_os_release("ID=endeavouros\nID_LIKE=arch\n"),
        Distro::Arch
    );
    assert_eq!(
        from_os_release("ID=opensuse-leap\nID_LIKE=\"suse opensuse\"\n"),
        Distro::OpenSuse
    );
    assert_eq!(from_os_release("ID=alpine\n"), Distro::Alpine);
    assert_eq!(from_os_release("ID=void\n"), Distro::Other);
}

#[test]
fn distro_key_round_trips() {
    for distro in Distro::ALL {
        assert_eq!(Distro::from_key(distro.key()), Some(distro));
    }
}

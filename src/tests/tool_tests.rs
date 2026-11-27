// SPDX-License-Identifier: GPL-3.0-or-later
use crate::tools::Tool;

#[test]
fn tool_mapping_matches_common_commands() {
    assert_eq!(Tool::for_command("docker ps"), Some(Tool::Docker));
    assert_eq!(Tool::for_command("sudo ufw allow 22"), Some(Tool::Ufw));
    assert_eq!(Tool::for_command("sudo ss -tulpn"), Some(Tool::Iproute2));
    assert_eq!(Tool::for_command("ls -lah"), None);
}

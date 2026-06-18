use crate::tools::types::{Category, InputKind, Mode, OutputFormat, Tool};

pub const SHARES_CAT: Category = Category {
    name: "Share Enumeration",
    tools: &[SMBCLIENT, SMBMAP, CRACKMAPEXEC, NETEXEC, RPCCLIENT, SMBGET, MOUNT_CIFS],
};

const SMBCLIENT: Tool = Tool {
    name: "smbclient",
    binary: "smbclient",
    modes: &[
        Mode {
            name: "List Shares (Null)",
            cmd_template: "smbclient -U \"\" -N -L //{dc_ip} > {output_file}",
            inputs: &[InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "List Shares (Auth)",
            cmd_template: "smbclient -U \"{domain}\\{username}%{password}\" -L //{dc_ip} > {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "List Shares (Pass-The-Hash)",
            cmd_template: "smbclient -U \"{domain}\\{username}\" --pw-nt-hash {hash} -L //{dc_ip} > {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Hash, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Connect to IPC$",
            cmd_template: "smbclient -U \"{domain}\\{username}%{password}\" //{dc_ip}/IPC$ -c \"dir\" > {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
    ],
};

const SMBMAP: Tool = Tool {
    name: "SMBMap",
    binary: "smbmap",
    modes: &[
        Mode {
            name: "List All Shares",
            cmd_template: "smbmap -H {dc_ip} -d {domain} -u {username} -p {password} > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Domain, InputKind::Username, InputKind::Password],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "List with Disk Content",
            cmd_template: "smbmap -H {dc_ip} -d {domain} -u {username} -p {password} -r > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Domain, InputKind::Username, InputKind::Password],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Search for Files (Regex)",
            cmd_template: "smbmap -H {dc_ip} -d {domain} -u {username} -p {password} --search {value} > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::FreeText],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Execute Command",
            cmd_template: "smbmap -H {dc_ip} -d {domain} -u {username} -p {password} -x \"{value}\" > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::FreeText],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
    ],
};

const CRACKMAPEXEC: Tool = Tool {
    name: "CrackMapExec",
    binary: "crackmapexec",
    modes: &[
        Mode {
            name: "Spider Shares",
            cmd_template: "crackmapexec smb {dc_ip} -u {username} -p {password} --spider {value} > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Username, InputKind::Password, InputKind::FreeText],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Check Write Access",
            cmd_template: "crackmapexec smb {dc_ip} -u {username} -p {password} --shares > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Username, InputKind::Password],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Find Passwords in Files",
            cmd_template: "crackmapexec smb {dc_ip} -u {username} -p {password} --spider {value} --regex \"password=\" > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Username, InputKind::Password, InputKind::FreeText],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Dump SAM Hashes",
            cmd_template: "crackmapexec smb {dc_ip} -u {username} -p {password} --sam > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Username, InputKind::Password],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
    ],
};

const NETEXEC: Tool = Tool {
    name: "NetExec",
    binary: "netexec",
    modes: &[
        Mode {
            name: "Check Read/Write",
            cmd_template: "netexec smb {dc_ip} -u {username} -p {password} --shares > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Username, InputKind::Password],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Spider Shares",
            cmd_template: "netexec smb {dc_ip} -u {username} -p {password} --spider {value} > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Username, InputKind::Password, InputKind::FreeText],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Execute Command",
            cmd_template: "netexec smb {dc_ip} -u {username} -p {password} -x \"{value}\" > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Username, InputKind::Password, InputKind::FreeText],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "LSA Secrets Dump",
            cmd_template: "netexec smb {dc_ip} -u {username} -p {password} --lsa > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Username, InputKind::Password],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
    ],
};

const RPCCLIENT: Tool = Tool {
    name: "rpcclient",
    binary: "rpcclient",
    modes: &[
        Mode {
            name: "Enum Shares (netshareenum)",
            cmd_template: "rpcclient -U \"{domain}\\{username}%{password}\" {dc_ip} -c \"netshareenum\" > {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Enum Shares All (netshareenumall)",
            cmd_template: "rpcclient -U \"{domain}\\{username}%{password}\" {dc_ip} -c \"netshareenumall\" > {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Share Info (netsharegetinfo)",
            cmd_template: "rpcclient -U \"{domain}\\{username}%{password}\" {dc_ip} -c \"netsharegetinfo {value}\" > {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp, InputKind::FreeText],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Enum Trusted Domains",
            cmd_template: "rpcclient -U \"{domain}\\{username}%{password}\" {dc_ip} -c \"enumtrust\" > {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
    ],
};

const SMBGET: Tool = Tool {
    name: "smbget",
    binary: "smbget",
    modes: &[
        Mode {
            name: "Download File",
            cmd_template: "smbget -u {username} -p {password} smb://{dc_ip}/{value} -o {output_file}",
            inputs: &[InputKind::Username, InputKind::Password, InputKind::DomainControllerIp, InputKind::FreeText],
            output_format: OutputFormat::Raw,
            file_ext: "bin",
        },
        Mode {
            name: "Download Recursive",
            cmd_template: "smbget -R -u {username} -p {password} smb://{dc_ip}/{value} -o {output_file}_dir",
            inputs: &[InputKind::Username, InputKind::Password, InputKind::DomainControllerIp, InputKind::FreeText],
            output_format: OutputFormat::Lines,
            file_ext: "log",
        },
        Mode {
            name: "Download Anonymous",
            cmd_template: "smbget -a smb://{dc_ip}/{value} -o {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::FreeText],
            output_format: OutputFormat::Raw,
            file_ext: "bin",
        },
        Mode {
            name: "Download Resume",
            cmd_template: "smbget -r -u {username} -p {password} smb://{dc_ip}/{value} -o {output_file}",
            inputs: &[InputKind::Username, InputKind::Password, InputKind::DomainControllerIp, InputKind::FreeText],
            output_format: OutputFormat::Raw,
            file_ext: "bin",
        },
    ],
};

const MOUNT_CIFS: Tool = Tool {
    name: "mount.cifs",
    binary: "mount.cifs",
    modes: &[
        Mode {
            name: "Mount Share (Auth)",
            cmd_template: "mkdir -p /mnt/ada45_share && mount -t cifs //{dc_ip}/{value} /mnt/ada45_share -o username={username},password={password},domain={domain} && echo \"Mounted to /mnt/ada45_share\" > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::FreeText, InputKind::Username, InputKind::Password, InputKind::Domain],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Mount Share (Null)",
            cmd_template: "mkdir -p /mnt/ada45_share && mount -t cifs //{dc_ip}/{value} /mnt/ada45_share -o guest && echo \"Mounted guest to /mnt/ada45_share\" > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::FreeText],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Unmount Share",
            cmd_template: "umount /mnt/ada45_share && rmdir /mnt/ada45_share && echo \"Unmounted /mnt/ada45_share\" > {output_file}",
            inputs: &[],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "List Mounts",
            cmd_template: "mount | grep cifs > {output_file}",
            inputs: &[],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
    ],
};

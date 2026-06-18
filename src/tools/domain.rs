use crate::tools::types::{Category, InputKind, Mode, OutputFormat, Tool};

pub const DOMAIN_CAT: Category = Category {
    name: "Domain Enumeration",
    tools: &[LDAPSEARCH, RPCCLIENT, ENUM4LINUX, ENUM4LINUX_NG, NETEXEC, CRACKMAPEXEC, SMBMAP, ADIDNSDUMP, WINDAPSEARCH],
};

const LDAPSEARCH: Tool = Tool {
    name: "ldapsearch",
    binary: "ldapsearch",
    modes: &[
        Mode {
            name: "Domain Dump (Anonymous)",
            cmd_template: "ldapsearch -x -H ldap://{dc_ip} -b \"dc={domain}\" \"(objectClass=*)\" > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Domain],
            output_format: OutputFormat::Ldap,
            file_ext: "ldif",
        },
        Mode {
            name: "Domain Dump (Authenticated)",
            cmd_template: "ldapsearch -x -H ldap://{dc_ip} -D \"{username}@{domain}\" -w \"{password}\" -b \"dc={domain}\" \"(objectClass=*)\" > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Domain, InputKind::Username, InputKind::Password],
            output_format: OutputFormat::Ldap,
            file_ext: "ldif",
        },
        Mode {
            name: "Find Users",
            cmd_template: "ldapsearch -x -H ldap://{dc_ip} -b \"dc={domain}\" \"(objectClass=user)\" sAMAccountName > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Domain],
            output_format: OutputFormat::Ldap,
            file_ext: "ldif",
        },
        Mode {
            name: "Find Domain Admins",
            cmd_template: "ldapsearch -x -H ldap://{dc_ip} -D \"{username}@{domain}\" -w \"{password}\" -b \"dc={domain}\" \"(&(objectCategory=group)(cn=Domain Admins))\" > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Domain, InputKind::Username, InputKind::Password],
            output_format: OutputFormat::Ldap,
            file_ext: "ldif",
        },
    ],
};

const RPCCLIENT: Tool = Tool {
    name: "rpcclient",
    binary: "rpcclient",
    modes: &[
        Mode {
            name: "Null Session",
            cmd_template: "rpcclient -U \"\" -N {dc_ip} -c \"enumdomusers\" > {output_file}",
            inputs: &[InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Enum Users (Auth)",
            cmd_template: "rpcclient -U \"{domain}\\{username}%{password}\" {dc_ip} -c \"enumdomusers\" > {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Enum Groups (Auth)",
            cmd_template: "rpcclient -U \"{domain}\\{username}%{password}\" {dc_ip} -c \"enumdomgroups\" > {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Query User (Auth)",
            cmd_template: "rpcclient -U \"{domain}\\{username}%{password}\" {dc_ip} -c \"queryuser {value}\" > {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp, InputKind::FreeText],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
    ],
};

const ENUM4LINUX: Tool = Tool {
    name: "enum4linux",
    binary: "enum4linux",
    modes: &[
        Mode {
            name: "Basic Enum (Null)",
            cmd_template: "enum4linux -a {dc_ip} > {output_file}",
            inputs: &[InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Basic Enum (Auth)",
            cmd_template: "enum4linux -u {username} -p {password} -a {dc_ip} > {output_file}",
            inputs: &[InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Share Enum (Auth)",
            cmd_template: "enum4linux -u {username} -p {password} -S {dc_ip} > {output_file}",
            inputs: &[InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "User Enum (Auth)",
            cmd_template: "enum4linux -u {username} -p {password} -U {dc_ip} > {output_file}",
            inputs: &[InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
    ],
};

const ENUM4LINUX_NG: Tool = Tool {
    name: "enum4linux-ng",
    binary: "enum4linux-ng",
    modes: &[
        Mode {
            name: "Full Enum (Null)",
            cmd_template: "enum4linux-ng -A {dc_ip} > {output_file}",
            inputs: &[InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Full Enum (Auth)",
            cmd_template: "enum4linux-ng -u {username} -p {password} -A {dc_ip} > {output_file}",
            inputs: &[InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Full Enum (Pass-The-Hash)",
            cmd_template: "enum4linux-ng -u {username} -H {hash} -A {dc_ip} > {output_file}",
            inputs: &[InputKind::Username, InputKind::Hash, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "JSON Output (Auth)",
            cmd_template: "enum4linux-ng -u {username} -p {password} -A -oJ {output_file} {dc_ip}",
            inputs: &[InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Json,
            file_ext: "json",
        },
    ],
};

const NETEXEC: Tool = Tool {
    name: "NetExec",
    binary: "netexec",
    modes: &[
        Mode {
            name: "SMB Enum Users",
            cmd_template: "netexec smb {dc_ip} -u {username} -p {password} --users > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Username, InputKind::Password],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "SMB Enum Groups",
            cmd_template: "netexec smb {dc_ip} -u {username} -p {password} --groups > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Username, InputKind::Password],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "LDAP Password Policy",
            cmd_template: "netexec ldap {dc_ip} -u {username} -p {password} --pass-pol > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Username, InputKind::Password],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "WMI Local Admins",
            cmd_template: "netexec wmi {dc_ip} -u {username} -p {password} --local-auth > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Username, InputKind::Password],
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
            name: "SMB Enum Users",
            cmd_template: "crackmapexec smb {dc_ip} -u {username} -p {password} --users > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Username, InputKind::Password],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "SMB Enum Shares",
            cmd_template: "crackmapexec smb {dc_ip} -u {username} -p {password} --shares > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Username, InputKind::Password],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "SMB Pass-The-Hash",
            cmd_template: "crackmapexec smb {dc_ip} -u {username} -H {hash} --shares > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Username, InputKind::Hash],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "LDAP BloodHound Data",
            cmd_template: "crackmapexec ldap {dc_ip} -u {username} -p {password} --bloodhound --collection All > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Username, InputKind::Password],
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
            name: "List Shares (Null)",
            cmd_template: "smbmap -H {dc_ip} > {output_file}",
            inputs: &[InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "List Shares (Auth)",
            cmd_template: "smbmap -H {dc_ip} -d {domain} -u {username} -p {password} > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Domain, InputKind::Username, InputKind::Password],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "List Shares (Pass-The-Hash)",
            cmd_template: "smbmap -H {dc_ip} -d {domain} -u {username} -p {hash} > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Domain, InputKind::Username, InputKind::Hash],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Recursive List (Auth)",
            cmd_template: "smbmap -H {dc_ip} -d {domain} -u {username} -p {password} -R > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Domain, InputKind::Username, InputKind::Password],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
    ],
};

const ADIDNSDUMP: Tool = Tool {
    name: "adidnsdump",
    binary: "adidnsdump",
    modes: &[
        Mode {
            name: "Dump DNS (Auth)",
            cmd_template: "adidnsdump -u \"{domain}\\{username}\" -p {password} ldap://{dc_ip} > {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Dump DNS (Include Dead)",
            cmd_template: "adidnsdump -u \"{domain}\\{username}\" -p {password} --include-tombstoned ldap://{dc_ip} > {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Dump DNS (Pass-The-Hash)",
            cmd_template: "adidnsdump -u \"{domain}\\{username}\" --hashes {hash} ldap://{dc_ip} > {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Hash, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Print Zones",
            cmd_template: "adidnsdump -u \"{domain}\\{username}\" -p {password} --print-zones ldap://{dc_ip} > {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
    ],
};

const WINDAPSEARCH: Tool = Tool {
    name: "windapsearch",
    binary: "windapsearch-linux-amd64",
    modes: &[
        Mode {
            name: "Enum Users",
            cmd_template: "windapsearch-linux-amd64 -d {domain} --dc-ip {dc_ip} -U > {output_file}",
            inputs: &[InputKind::Domain, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Enum Groups",
            cmd_template: "windapsearch-linux-amd64 -d {domain} --dc-ip {dc_ip} -G > {output_file}",
            inputs: &[InputKind::Domain, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Enum Computers",
            cmd_template: "windapsearch-linux-amd64 -d {domain} --dc-ip {dc_ip} -C > {output_file}",
            inputs: &[InputKind::Domain, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Full JSON Dump",
            cmd_template: "windapsearch-linux-amd64 -d {domain} --dc-ip {dc_ip} --full -j > {output_file}",
            inputs: &[InputKind::Domain, InputKind::DomainControllerIp],
            output_format: OutputFormat::Json,
            file_ext: "json",
        },
    ],
};

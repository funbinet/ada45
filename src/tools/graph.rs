use crate::tools::types::{Category, InputKind, Mode, OutputFormat, Tool};

pub const GRAPH_CAT: Category = Category {
    name: "AD Graph & Relational Mapping",
    tools: &[BLOODHOUND_PYTHON, PINGCASTLE, LDAPDOMAINDUMP, ADALANCHE],
};

const BLOODHOUND_PYTHON: Tool = Tool {
    name: "bloodhound-python",
    binary: "bloodhound-python",
    modes: &[
        Mode {
            name: "Collect All (Auth)",
            cmd_template: "bloodhound-python -u {username} -p {password} -d {domain} -dc {dc_ip} -c All --zip -ns {dc_ip} && mv *.zip {output_file}",
            inputs: &[InputKind::Username, InputKind::Password, InputKind::Domain, InputKind::DomainControllerIp],
            output_format: OutputFormat::Raw,
            file_ext: "zip",
        },
        Mode {
            name: "Collect DCOnly (Auth)",
            cmd_template: "bloodhound-python -u {username} -p {password} -d {domain} -dc {dc_ip} -c DCOnly --zip -ns {dc_ip} && mv *.zip {output_file}",
            inputs: &[InputKind::Username, InputKind::Password, InputKind::Domain, InputKind::DomainControllerIp],
            output_format: OutputFormat::Raw,
            file_ext: "zip",
        },
        Mode {
            name: "Collect All (Pass-The-Hash)",
            cmd_template: "bloodhound-python -u {username} --hashes {hash} -d {domain} -dc {dc_ip} -c All --zip -ns {dc_ip} && mv *.zip {output_file}",
            inputs: &[InputKind::Username, InputKind::Hash, InputKind::Domain, InputKind::DomainControllerIp],
            output_format: OutputFormat::Raw,
            file_ext: "zip",
        },
        Mode {
            name: "Collect Session (Auth)",
            cmd_template: "bloodhound-python -u {username} -p {password} -d {domain} -dc {dc_ip} -c Session --zip -ns {dc_ip} && mv *.zip {output_file}",
            inputs: &[InputKind::Username, InputKind::Password, InputKind::Domain, InputKind::DomainControllerIp],
            output_format: OutputFormat::Raw,
            file_ext: "zip",
        },
    ],
};

const PINGCASTLE: Tool = Tool {
    name: "PingCastle",
    binary: "PingCastle.exe", // Note: Often run via mono on linux
    modes: &[
        Mode {
            name: "Healthcheck",
            cmd_template: "mono PingCastle.exe --healthcheck --server {dc_ip} > {output_file}",
            inputs: &[InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Generate HTML Report",
            cmd_template: "mono PingCastle.exe --healthcheck --server {dc_ip} && mv *.html {output_file}",
            inputs: &[InputKind::DomainControllerIp],
            output_format: OutputFormat::Raw,
            file_ext: "html",
        },
        Mode {
            name: "Scanner (ACL)",
            cmd_template: "mono PingCastle.exe --scanner acl --server {dc_ip} > {output_file}",
            inputs: &[InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Scanner (SMB)",
            cmd_template: "mono PingCastle.exe --scanner smb --server {dc_ip} > {output_file}",
            inputs: &[InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
    ],
};

const LDAPDOMAINDUMP: Tool = Tool {
    name: "ldapdomaindump",
    binary: "ldapdomaindump",
    modes: &[
        Mode {
            name: "HTML Dump (Auth)",
            cmd_template: "ldapdomaindump -u \"{domain}\\{username}\" -p {password} ldap://{dc_ip} -o /tmp/ldd && tar -czf {output_file} -C /tmp/ldd .",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Raw,
            file_ext: "tar.gz",
        },
        Mode {
            name: "JSON Dump (Auth)",
            cmd_template: "ldapdomaindump -u \"{domain}\\{username}\" -p {password} --no-html --no-grep ldap://{dc_ip} -o /tmp/ldd && tar -czf {output_file} -C /tmp/ldd .",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Raw,
            file_ext: "tar.gz",
        },
        Mode {
            name: "HTML Dump (Pass-The-Hash)",
            cmd_template: "ldapdomaindump -u \"{domain}\\{username}\" --no-pass --hashes {hash} ldap://{dc_ip} -o /tmp/ldd && tar -czf {output_file} -C /tmp/ldd .",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Hash, InputKind::DomainControllerIp],
            output_format: OutputFormat::Raw,
            file_ext: "tar.gz",
        },
        Mode {
            name: "Dump Domain Trusts",
            cmd_template: "ldapdomaindump -u \"{domain}\\{username}\" -p {password} ldap://{dc_ip} -o /tmp/ldd && cat /tmp/ldd/domain_trusts.grep > {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
    ],
};

const ADALANCHE: Tool = Tool {
    name: "adalanche",
    binary: "adalanche-linux-x64",
    modes: &[
        Mode {
            name: "Analyze Domain (Auth)",
            cmd_template: "adalanche-linux-x64 analyze --domain {domain} --username {username} --password {password} --dc {dc_ip} > {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Analyze Domain (Hash)",
            cmd_template: "adalanche-linux-x64 analyze --domain {domain} --username {username} --hash {hash} --dc {dc_ip} > {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Hash, InputKind::DomainControllerIp],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Dump Active Directory",
            cmd_template: "adalanche-linux-x64 dump --domain {domain} --username {username} --password {password} --dc {dc_ip} --out {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Raw,
            file_ext: "db",
        },
        Mode {
            name: "Export BloodHound",
            cmd_template: "adalanche-linux-x64 export-bloodhound --domain {domain} --username {username} --password {password} --dc {dc_ip} --out-zip {output_file}",
            inputs: &[InputKind::Domain, InputKind::Username, InputKind::Password, InputKind::DomainControllerIp],
            output_format: OutputFormat::Raw,
            file_ext: "zip",
        },
    ],
};

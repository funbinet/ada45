use crate::tools::types::{Category, InputKind, Mode, OutputFormat, Tool};

pub const VALIDATION_CAT: Category = Category {
    name: "Validation & Network",
    tools: &[NMAP, RUSTSCAN, NAABU, TCPDUMP, TSHARK, KERBRUTE],
};

const NMAP: Tool = Tool {
    name: "Nmap",
    binary: "nmap",
    modes: &[
        Mode {
            name: "Quick AD Scan",
            cmd_template: "nmap -T4 -p 53,88,135,139,389,445,464,636,3268,3269,3389 -sV {ip} -oN {output_file}",
            inputs: &[InputKind::Ip],
            output_format: OutputFormat::Nmap,
            file_ext: "nmap",
        },
        Mode {
            name: "SMB Scripts",
            cmd_template: "nmap -p 139,445 --script smb-os-discovery,smb-security-mode,smb-protocols {ip} -oN {output_file}",
            inputs: &[InputKind::Ip],
            output_format: OutputFormat::Nmap,
            file_ext: "nmap",
        },
        Mode {
            name: "LDAP Scripts",
            cmd_template: "nmap -p 389,636 --script ldap-search,ldap-rootdse {ip} -oN {output_file}",
            inputs: &[InputKind::Ip],
            output_format: OutputFormat::Nmap,
            file_ext: "nmap",
        },
        Mode {
            name: "Kerberos Scripts",
            cmd_template: "nmap -p 88 --script krb5-enum-users --script-args krb5-enum-users.realm='{domain}' {ip} -oN {output_file}",
            inputs: &[InputKind::Domain, InputKind::Ip],
            output_format: OutputFormat::Nmap,
            file_ext: "nmap",
        },
    ],
};

const RUSTSCAN: Tool = Tool {
    name: "RustScan",
    binary: "rustscan",
    modes: &[
        Mode {
            name: "Fast AD Port Scan",
            cmd_template: "rustscan -a {ip} --ulimit 5000 -p 53,88,135,139,389,445,464,636,3268,3269,3389 > {output_file}",
            inputs: &[InputKind::Ip],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Full Port Scan",
            cmd_template: "rustscan -a {ip} --ulimit 5000 -p 1-65535 > {output_file}",
            inputs: &[InputKind::Ip],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Scan & Pipe to Nmap",
            cmd_template: "rustscan -a {ip} --ulimit 5000 -- -A -Pn > {output_file}",
            inputs: &[InputKind::Ip],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Scan Subnet",
            cmd_template: "rustscan -a {ip} --ulimit 5000 -p 445,3389 > {output_file}",
            inputs: &[InputKind::Ip], // e.g. 192.168.1.0/24
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
    ],
};

const NAABU: Tool = Tool {
    name: "Naabu",
    binary: "naabu",
    modes: &[
        Mode {
            name: "AD Ports",
            cmd_template: "naabu -host {ip} -p 53,88,135,139,389,445,464,636,3268,3269,3389 -silent > {output_file}",
            inputs: &[InputKind::Ip],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Top 1000 Ports",
            cmd_template: "naabu -host {ip} -top-ports 1000 -silent > {output_file}",
            inputs: &[InputKind::Ip],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "All Ports",
            cmd_template: "naabu -host {ip} -p - -silent > {output_file}",
            inputs: &[InputKind::Ip],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "JSON Output",
            cmd_template: "naabu -host {ip} -p 88,139,445,389 -json -silent > {output_file}",
            inputs: &[InputKind::Ip],
            output_format: OutputFormat::Json,
            file_ext: "json",
        },
    ],
};

const KERBRUTE: Tool = Tool {
    name: "Kerbrute",
    binary: "kerbrute",
    modes: &[
        Mode {
            name: "User Enumeration",
            cmd_template: "kerbrute userenum --dc {dc_ip} -d {domain} {wordlist} > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Domain, InputKind::Wordlist],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Password Spraying",
            cmd_template: "kerbrute passwordspray --dc {dc_ip} -d {domain} {wordlist} {password} > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Domain, InputKind::Wordlist, InputKind::Password],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Bruteforce User",
            cmd_template: "kerbrute bruteforce --dc {dc_ip} -d {domain} {wordlist} {username} > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Domain, InputKind::Wordlist, InputKind::Username],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Bruteforce User/Pass Combos",
            cmd_template: "kerbrute bruteforce --dc {dc_ip} -d {domain} {wordlist} > {output_file}",
            inputs: &[InputKind::DomainControllerIp, InputKind::Domain, InputKind::Wordlist], // List should be user:pass format
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
    ],
};

const TCPDUMP: Tool = Tool {
    name: "tcpdump",
    binary: "tcpdump",
    modes: &[
        Mode {
            name: "Capture SMB (Port 445)",
            cmd_template: "tcpdump -i any port 445 -w {output_file}",
            inputs: &[],
            output_format: OutputFormat::Raw,
            file_ext: "pcap",
        },
        Mode {
            name: "Capture LDAP (Port 389)",
            cmd_template: "tcpdump -i any port 389 -w {output_file}",
            inputs: &[],
            output_format: OutputFormat::Raw,
            file_ext: "pcap",
        },
        Mode {
            name: "Capture Kerberos (Port 88)",
            cmd_template: "tcpdump -i any port 88 -w {output_file}",
            inputs: &[],
            output_format: OutputFormat::Raw,
            file_ext: "pcap",
        },
        Mode {
            name: "Capture Host",
            cmd_template: "tcpdump -i any host {dc_ip} -w {output_file}",
            inputs: &[InputKind::DomainControllerIp],
            output_format: OutputFormat::Raw,
            file_ext: "pcap",
        },
    ],
};

const TSHARK: Tool = Tool {
    name: "tshark",
    binary: "tshark",
    modes: &[
        Mode {
            name: "Analyze SMB PCAP",
            cmd_template: "tshark -r {file} -Y 'smb or smb2' > {output_file}",
            inputs: &[InputKind::File],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Extract NTLM SSP",
            cmd_template: "tshark -r {file} -Y ntlmssp -T fields -e ntlmssp.auth.username -e ntlmssp.auth.domain -e ntlmssp.ntlmv2_response > {output_file}",
            inputs: &[InputKind::File],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Extract Kerberos Tickets",
            cmd_template: "tshark -r {file} -Y 'kerberos' > {output_file}",
            inputs: &[InputKind::File],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
        Mode {
            name: "Extract LDAP Cleartext",
            cmd_template: "tshark -r {file} -Y 'ldap' -T fields -e ldap.name -e ldap.authentication > {output_file}",
            inputs: &[InputKind::File],
            output_format: OutputFormat::Lines,
            file_ext: "txt",
        },
    ],
};

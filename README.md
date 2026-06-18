# ADA#45
**Active Directory Assessment Framework**

A fast, interactive, fully menu-driven terminal framework for Active Directory penetration testing and auditing. Written in pure Rust, ADA#45 wraps 30+ powerful AD security tools into a single, beautifully styled CLI environment with a hacker aesthetic (Green & Black theme).

## 🎯 Purpose

ADA#45 is built specifically for **Active Directory assessment workflows** — from initial domain enumeration through Kerberos attacks, share auditing, graph-based attack path mapping, and full network validation. Every command is pre-wired with the right flags for real-world engagements.

## 🚀 Features

- **Zero Config Menu System**: No memorizing flags. Arrow keys and structured prompts handle everything.
- **AD-Smart Input Prompts**: Inputs are validated for your context — NTLM Hashes (LM:NTLM format), Domain Controller IPs, SPNs, Usernames, and Passwords with invisible echo.
- **Pass-The-Hash Ready**: Every tool that supports PTH has a dedicated mode with `{hash}` prompting built in.
- **Unified Outputs**: Parsed LDAP entries, JSON records, Nmap results, raw captures — all displayed cleanly and saved automatically.
- **Perfect Aesthetic**: Clean ASCII boxes, pure green-on-black interface, intuitive indicators.

## 📦 Installation

### Prerequisites
- `cargo` (Rust toolchain via `rustup`)
- AD assessment tools depending on what you use. ADA#45 will tell you the exact install command if a tool is missing.

### Quick Install
```bash
git clone https://github.com/funbinet/ada45.git
# OR
git clone https://codeberg.org/funbinet/ada45.git

cd ada45
chmod +x install.sh
sudo ./install.sh
```

## 🎮 Usage

```bash
sudo ada45
```

> Most AD tools require elevated privileges for raw socket access, interface manipulation, or mounting shares — so running with `sudo` is recommended.

Navigate with **Arrow keys** or **j/k**, confirm with **Enter**, go back with **q/Esc**, jump to main menu with **[#] Home**.

## 📂 Tool Categories

### 1. Domain Enumeration
Full-spectrum domain intelligence gathering using LDAP, RPC, and SMB channels.

| Tool | Key Capabilities |
|------|-----------------|
| `ldapsearch` | Anonymous and authenticated LDAP dumps, user/group/admin queries |
| `rpcclient` | Null session enumeration, user/group/share enumeration via RPC |
| `enum4linux` | Quick all-in-one domain enumeration (null and authenticated) |
| `enum4linux-ng` | Modern enum4linux with JSON output and Pass-The-Hash support |
| `NetExec` | SMB user/group enum, LDAP password policy, WMI local admins |
| `CrackMapExec` | SMB shares, Pass-The-Hash, BloodHound data collection |
| `SMBMap` | Share listing, recursive content listing, file search by regex |
| `adidnsdump` | DNS zone dump via LDAP — exposes all internal hostnames |
| `windapsearch` | Fast LDAP-based user/group/computer/full domain dump |

### 2. Kerberos Attacks
Ticket-based attacks targeting the Kerberos authentication protocol.

| Tool | Key Capabilities |
|------|-----------------|
| `impacket-GetUserSPNs` | Kerberoasting — request ST tickets for cracking offline |
| `impacket-GetNPUsers` | AS-REP Roasting — attack accounts without pre-auth |
| `impacket-ticketer` | Forge Golden Tickets, Silver Tickets (requires krbtgt hash) |
| `kinit` | Request real TGTs, manage Kerberos cache, keytab support |
| `kvno` | Request service tickets for specific SPNs |

### 3. Share Enumeration
Deep SMB share auditing and data extraction.

| Tool | Key Capabilities |
|------|-----------------|
| `smbclient` | List shares (null/auth/PTH), connect to IPC$ |
| `SMBMap` | Full share listing with read/write flags, recursive list, file search |
| `CrackMapExec` | Spider shares, search for password files, SAM hash dump |
| `NetExec` | SMB share check, command execution, LSA secrets dump |
| `rpcclient` | netshareenum, netshareenumall, domain trust enumeration |
| `smbget` | Download individual files or entire shares recursively |
| `mount.cifs` | Mount SMB shares to the filesystem for offline analysis |

### 4. AD Graph & Relational Mapping
Visualise attack paths and identify privilege escalation vectors.

| Tool | Key Capabilities |
|------|-----------------|
| `bloodhound-python` | Collect All/DCOnly/Session data for BloodHound CE ingestion |
| `PingCastle` | AD risk scoring, ACL scan, SMB scan, HTML health report |
| `ldapdomaindump` | HTML/JSON dump of all domain objects for offline browsing |
| `adalanche` | AD object analysis, attack path mapping, BloodHound export |

### 5. Validation & Network
Confirm exposure, capture traffic, and validate findings.

| Tool | Key Capabilities |
|------|-----------------|
| `Nmap` | AD-specific port scan, SMB/LDAP/Kerberos script execution |
| `RustScan` | Ultra-fast AD port sweep with Nmap pipe |
| `Naabu` | Silent JSON-output port scan |
| `Kerbrute` | Username enumeration, password spraying, brute force via Kerberos |
| `tcpdump` | Capture SMB/LDAP/Kerberos/host traffic to PCAP |
| `tshark` | Analyze PCAPs — extract NTLM hashes, Kerberos tickets, LDAP creds |

## ⚙️ Configuration
Configuration is saved to `/opt/ada45/config/config.toml` and can be edited from the `[*] Settings` menu.

## 📜 Outputs
- **Saved outputs**: `/opt/ada45/output/` — files are automatically named with tool, mode, and timestamp.
- **Session log**: `/opt/ada45/logs/ada45.log`

## Navigation Reference

| Key | Action |
|-----|--------|
| `j` / Down | Move selection down |
| `k` / Up | Move selection up |
| `Enter` | Confirm selection |
| `q` / `Esc` | Go Back |
| `[#] Home` | Jump to Main Menu |
| `[<] Back` | Return to previous menu |
| `[x] Exit` | Quit the framework |

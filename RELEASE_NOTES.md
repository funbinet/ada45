# ADA#45 Release Notes

## v1.0.0 — Initial Release (Active Directory Assessment)

**ADA#45** is a fast, interactive, beautifully styled terminal framework designed specifically for **Active Directory penetration testing and auditing**.

### Highlights

**5 Focused AD Categories — 30+ Tools**

Every tool is carefully selected for real-world AD engagements:

- **Domain Enumeration**: ldapsearch, rpcclient, enum4linux, enum4linux-ng, NetExec, CrackMapExec, SMBMap, adidnsdump, windapsearch
- **Kerberos Attacks**: impacket-GetUserSPNs (Kerberoasting), impacket-GetNPUsers (AS-REP Roasting), impacket-ticketer (Golden/Silver Tickets), kinit, kvno
- **Share Enumeration**: smbclient, SMBMap, CrackMapExec, NetExec, rpcclient, smbget, mount.cifs
- **AD Graph & Relational Mapping**: bloodhound-python, PingCastle, ldapdomaindump, adalanche
- **Validation & Network**: Nmap (AD scripts), RustScan, Naabu, Kerbrute, tcpdump, tshark

**AD-Intelligent Input Prompts**
- Secure **password input** with invisible echo (no terminal history leakage).
- **NTLM Hash validation** — enforces 32-char hex, optionally LM:NTLM format.
- **Domain Controller IP validation** — full CIDR format support.
- **SPN**, **Username**, **Domain**, and **Wordlist** inputs with context-specific validation.

**Pass-The-Hash Support Throughout**
Every tool that supports PTH has a dedicated mode — no flag memorization required.

**Smart Dependency Hints**
If a binary isn't installed, ADA#45 tells you the exact command to install it — whether that's `apt`, `pipx`, `pip`, or a `wget` from the tool's release page.

**Automatic Output Management**
All outputs are saved to `/opt/ada45/output/` with structured filenames (`ldapsearch_Domain_Dump_Authenticated_20241201_143022.ldif`).

---

### Installation

```bash
git clone https://github.com/funbinet/ada45.git
# OR
git clone https://codeberg.org/funbinet/ada45.git

cd ada45
chmod +x install.sh
sudo ./install.sh
```

**Requirements:** Rust stable toolchain (`rustup` — https://rustup.rs)

---

### Files in this release

| File | Description |
|------|-------------|
| `install.sh` | Automated installer — compiles and installs to `/usr/bin/ada45` |
| `README.md` | Full project documentation |

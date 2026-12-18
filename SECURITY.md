# Security policy

ProZipHL processes untrusted archives, so security reports are taken seriously.

## Supported versions

| Version | Supported |
| --- | --- |
| 1.0.x (latest) | Yes |
| older | No |

## Reporting a vulnerability

Please **do not open a public issue** for security problems. Instead use
GitHub's private reporting: **Security → Report a vulnerability** on
<https://github.com/hackinglabs-stack/proziphl/security/advisories/new>.

If private reporting is unavailable, open a public issue that only says you
have a security report and asks for a private contact, without any details.

Please include the ProZipHL version, the operating system, a description of
the impact and, if possible, a minimal archive or steps that reproduce it.

We aim to acknowledge reports within 7 days and to publish a fix and an
advisory as soon as a fix is available. Reporters are credited unless they
prefer otherwise.

## Scope

Examples of issues we consider security vulnerabilities:

- writing outside the chosen extraction directory (path traversal, absolute
  paths, drive prefixes, symbolic or hard links);
- overwriting existing files when *Skip* was selected;
- decompression bombs or inputs that cause unbounded memory or disk use;
- crashes or memory-safety problems while parsing archives;
- passwords leaked to logs, temporary files or the network;
- any network access (ProZipHL is designed to work fully offline).

Vulnerabilities in libarchive itself should also be reported upstream to
<https://github.com/libarchive/libarchive/security>.

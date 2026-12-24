#!/usr/bin/env python3
"""Deterministic release manifest, licence inventory and CycloneDX SBOM.

Stdlib only. Reads Cargo metadata/lockfile and a built binary; never performs a
network call. Unknown/missing dependency licences fail the run.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import pathlib
import re
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]


def run(argv: list[str], cwd: pathlib.Path = ROOT) -> str:
    completed = subprocess.run(argv, cwd=cwd, text=True, capture_output=True, check=False)
    if completed.returncode != 0:
        raise SystemExit(completed.stderr.strip() or f"command failed: {' '.join(argv)}")
    return completed.stdout.strip()


def sha256_file(path: pathlib.Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def uuid_from_text(text: str) -> str:
    hexdigest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    return f"{hexdigest[:8]}-{hexdigest[8:12]}-{hexdigest[12:16]}-{hexdigest[16:20]}-{hexdigest[20:32]}"


def cargo_metadata() -> dict:
    return json.loads(run(["cargo", "metadata", "--locked", "--format-version", "1"]))


def toolchain() -> str:
    return run(["rustc", "-Vv"]).splitlines()[0]


def commit() -> str:
    return run(["git", "rev-parse", "HEAD"])


def packages(metadata: dict, exclude_id: str | None = None) -> list[dict]:
    rows = []
    for package in metadata["packages"]:
        if exclude_id is not None and package.get("id") == exclude_id:
            continue
        rows.append(
            {
                "name": package["name"],
                "version": package["version"],
                "license": package.get("license"),
                "license_file": package.get("license_file"),
                "source": package.get("source"),
            }
        )
    rows.sort(key=lambda row: (row["name"], row["version"]))
    return rows


def license_inventory(rows: list[dict]) -> list[dict]:
    inventory = []
    for row in rows:
        license_value = row["license"]
        if not license_value and row.get("license_file"):
            license_value = f"file:{row['license_file']}"
        inventory.append(
            {
                "name": row["name"],
                "version": row["version"],
                "license": license_value,
            }
        )
    return inventory


def unknown_licenses(rows: list[dict]) -> list[str]:
    return [f"{row['name']} {row['version']}" for row in rows if not row["license"] and not row.get("license_file")]


# Official SPDX license/exception lists (license-list-data release 2026-11-25).
SPDX_LICENSE_IDS = frozenset(
    """
0BSD 3D-Slicer-1.0 AAL ADSL AFL-1.1 AFL-1.2 AFL-2.0 AFL-2.1 AFL-3.0 AGPL-1.0
    AGPL-1.0-only AGPL-1.0-or-later AGPL-3.0 AGPL-3.0-only AGPL-3.0-or-later
    ALGLIB-Documentation AMD-newlib AMDPLPA AML AML-glslang AMPAS ANTLR-PD ANTLR-PD-fallback
    APAFML APL-1.0 APSL-1.0 APSL-1.1 APSL-1.2 APSL-2.0 ASWF-Digital-Assets-1.0
    ASWF-Digital-Assets-1.1 Abstyles AdaCore-doc Adobe-2006 Adobe-Display-PostScript
    Adobe-Glyph Adobe-Utopia Advanced-Cryptics-Dictionary Afmparse Aladdin Apache-1.0
    Apache-1.1 Apache-2.0 App-s2p Arphic-1999 Artistic-1.0 Artistic-1.0-Perl
    Artistic-1.0-cl8 Artistic-2.0 Artistic-dist Aspell-RU BOLA-1.1 BSD-1-Clause BSD-2-Clause
    BSD-2-Clause-Darwin BSD-2-Clause-FreeBSD BSD-2-Clause-NetBSD BSD-2-Clause-Patent
    BSD-2-Clause-Views BSD-2-Clause-first-lines BSD-2-Clause-pkgconf-disclaimer
    BSD-2-Clause-pos-unchanged BSD-3-Clause BSD-3-Clause-Attribution BSD-3-Clause-Clear
    BSD-3-Clause-HP BSD-3-Clause-LBNL BSD-3-Clause-Modification
    BSD-3-Clause-No-Military-License BSD-3-Clause-No-Nuclear-License
    BSD-3-Clause-No-Nuclear-License-2014 BSD-3-Clause-No-Nuclear-Warranty
    BSD-3-Clause-Open-MPI BSD-3-Clause-OpenWebUI BSD-3-Clause-Sun BSD-3-Clause-Tso
    BSD-3-Clause-acpica BSD-3-Clause-flex BSD-3-Clause-pos-unchanged BSD-4-Clause
    BSD-4-Clause-Shortened BSD-4-Clause-UC BSD-4.3RENO BSD-4.3TAHOE
    BSD-Advertising-Acknowledgement BSD-Attribution-HPND-disclaimer BSD-Inferno-Nettverk
    BSD-Mark-Modifications BSD-Protection BSD-Source-Code BSD-Source-Code-no-disclaimer
    BSD-Source-alt-GPL BSD-Source-beginning-file BSD-Systemics BSD-Systemics-W3Works
    BSD-ask-to-endorse BSL-1.0 BUSL-1.1 BaKoMa Baekmuk Bahyph Barr Beerware BitTorrent-1.0
    BitTorrent-1.1 Bitstream-Charter Bitstream-Vera BlueOak-1.0.0 Boehm-GC
    Boehm-GC-without-fee Borceux Brian-Gladman-2-Clause Brian-Gladman-3-Clause
    Brian-Gladman-3-Clause-no-conversion Buddy Bugroff C-UDA-1.0 CAL-1.0
    CAL-1.0-Combined-Work-Exception CAPEC-tou CATOSL-1.1 CC-BY-1.0 CC-BY-2.0 CC-BY-2.5
    CC-BY-2.5-AU CC-BY-3.0 CC-BY-3.0-AT CC-BY-3.0-AU CC-BY-3.0-DE CC-BY-3.0-IGO CC-BY-3.0-NL
    CC-BY-3.0-US CC-BY-4.0 CC-BY-NC-1.0 CC-BY-NC-2.0 CC-BY-NC-2.5 CC-BY-NC-3.0
    CC-BY-NC-3.0-DE CC-BY-NC-3.0-IGO CC-BY-NC-4.0 CC-BY-NC-ND-1.0 CC-BY-NC-ND-2.0
    CC-BY-NC-ND-2.5 CC-BY-NC-ND-3.0 CC-BY-NC-ND-3.0-DE CC-BY-NC-ND-3.0-IGO CC-BY-NC-ND-4.0
    CC-BY-NC-SA-1.0 CC-BY-NC-SA-2.0 CC-BY-NC-SA-2.0-DE CC-BY-NC-SA-2.0-FR CC-BY-NC-SA-2.0-UK
    CC-BY-NC-SA-2.5 CC-BY-NC-SA-3.0 CC-BY-NC-SA-3.0-DE CC-BY-NC-SA-3.0-IGO CC-BY-NC-SA-4.0
    CC-BY-ND-1.0 CC-BY-ND-2.0 CC-BY-ND-2.5 CC-BY-ND-3.0 CC-BY-ND-3.0-DE CC-BY-ND-4.0
    CC-BY-SA-1.0 CC-BY-SA-2.0 CC-BY-SA-2.0-UK CC-BY-SA-2.1-JP CC-BY-SA-2.5 CC-BY-SA-3.0
    CC-BY-SA-3.0-AT CC-BY-SA-3.0-DE CC-BY-SA-3.0-IGO CC-BY-SA-4.0 CC-PDDC CC-PDM-1.0
    CC-SA-1.0 CC0-1.0 CDDL-1.0 CDDL-1.1 CDL-1.0 CDLA-Permissive-1.0 CDLA-Permissive-2.0
    CDLA-Sharing-1.0 CECILL-1.0 CECILL-1.1 CECILL-2.0 CECILL-2.1 CECILL-B CECILL-C
    CERN-OHL-1.1 CERN-OHL-1.2 CERN-OHL-P-2.0 CERN-OHL-S-2.0 CERN-OHL-W-2.0 CFITSIO CMU-Mach
    CMU-Mach-nodoc CNRI-Jython CNRI-Python CNRI-Python-GPL-Compatible COIL-1.0 CPAL-1.0
    CPL-1.0 CPOL-1.02 CUA-OPL-1.0 Caldera Caldera-no-preamble Catharon ClArtistic Clips
    Community-Spec-1.0 Condor-1.1 Cornell-Lossless-JPEG Cronyx Crossword CryptoSwift
    CrystalStacker Cube D-FSL-1.0 DEC-3-Clause DL-DE-BY-2.0 DL-DE-ZERO-2.0 DOC DRL-1.0
    DRL-1.1 DSDP DocBook-DTD DocBook-Schema DocBook-Stylesheet DocBook-XML Dotseqn ECL-1.0
    ECL-2.0 EFL-1.0 EFL-2.0 EPICS EPL-1.0 EPL-2.0 ESA-PL-permissive-2.4
    ESA-PL-strong-copyleft-2.4 ESA-PL-weak-copyleft-2.4 EUDatagrid EUPL-1.0 EUPL-1.1
    EUPL-1.2 Elastic-2.0 Entessa ErlPL-1.1 Eurosym FBM FDK-AAC FDK-MPEG-H FSFAP
    FSFAP-no-warranty-disclaimer FSFUL FSFULLR FSFULLRSD FSFULLRWD FSL-1.1-ALv2 FSL-1.1-MIT
    FTL Fair Ferguson-Twofish Frameworx-1.0 FreeBSD-DOC FreeImage Furuseth GCR-docs GD
    GFDL-1.1 GFDL-1.1-invariants-only GFDL-1.1-invariants-or-later
    GFDL-1.1-no-invariants-only GFDL-1.1-no-invariants-or-later GFDL-1.1-only
    GFDL-1.1-or-later GFDL-1.2 GFDL-1.2-invariants-only GFDL-1.2-invariants-or-later
    GFDL-1.2-no-invariants-only GFDL-1.2-no-invariants-or-later GFDL-1.2-only
    GFDL-1.2-or-later GFDL-1.3 GFDL-1.3-invariants-only GFDL-1.3-invariants-or-later
    GFDL-1.3-no-invariants-only GFDL-1.3-no-invariants-or-later GFDL-1.3-only
    GFDL-1.3-or-later GL2PS GLWTPL GPL-1.0 GPL-1.0+ GPL-1.0-only GPL-1.0-or-later GPL-2.0
    GPL-2.0+ GPL-2.0-only GPL-2.0-or-later GPL-2.0-with-GCC-exception
    GPL-2.0-with-autoconf-exception GPL-2.0-with-bison-exception
    GPL-2.0-with-classpath-exception GPL-2.0-with-font-exception GPL-3.0 GPL-3.0+
    GPL-3.0-only GPL-3.0-or-later GPL-3.0-with-GCC-exception GPL-3.0-with-autoconf-exception
    Game-Programming-Gems Giftware Glide Glulxe Graphics-Gems Gutmann HDF5 HIDAPI HP-1986
    HP-1989 HPND HPND-DEC HPND-Fenneberg-Livingston HPND-INRIA-IMAG HPND-Intel
    HPND-Kevlin-Henney HPND-MIT-disclaimer HPND-Markus-Kuhn HPND-Netrek HPND-Pbmplus
    HPND-SMC HPND-UC HPND-UC-export-US HPND-X11 HPND-doc HPND-doc-sell HPND-export-US
    HPND-export-US-acknowledgement HPND-export-US-modify HPND-export2-US
    HPND-merchantability-variant HPND-sell-MIT-disclaimer-xserver HPND-sell-regexpr
    HPND-sell-variant HPND-sell-variant-MIT-disclaimer HPND-sell-variant-MIT-disclaimer-rev
    HPND-sell-variant-critical-systems HTMLTIDY HaskellReport Hippocratic-2.1
    Hippocratic-3.0-core IBM-pibs ICU IEC-Code-Components-EULA IJG IJG-short IPA IPL-1.0 ISC
    ISC-Veillard ISO-permission ImageMagick Imlib2 Info-ZIP Informatica Inner-Net-2.0
    InnoSetup Intel Intel-ACPI Interbase-1.0 JPL-image JPNIC JSON Jam JasPer-2.0 Kastrup
    Kazlib Knuth-CTAN LAL-1.2 LAL-1.3 LGPL-2.0 LGPL-2.0+ LGPL-2.0-only LGPL-2.0-or-later
    LGPL-2.1 LGPL-2.1+ LGPL-2.1-only LGPL-2.1-or-later LGPL-3.0 LGPL-3.0+ LGPL-3.0-only
    LGPL-3.0-or-later LGPLLR LOOP LPD-document LPL-1.0 LPL-1.02 LPPL-1.0 LPPL-1.1 LPPL-1.2
    LPPL-1.3a LPPL-1.3c LZMA-SDK-9.11-to-9.20 LZMA-SDK-9.22 Latex2e
    Latex2e-translated-notice Leptonica LiLiQ-P-1.1 LiLiQ-R-1.1 LiLiQ-Rplus-1.1 Libpng
    Linux-OpenIB Linux-man-pages-1-para Linux-man-pages-copyleft
    Linux-man-pages-copyleft-2-para Linux-man-pages-copyleft-var Lucida-Bitmap-Fonts MIPS
    MIT MIT-0 MIT-CMU MIT-Click MIT-Festival MIT-Khronos-old MIT-Modern-Variant MIT-STK
    MIT-Wu MIT-advertising MIT-enna MIT-feh MIT-kdevelop-ideal MIT-open-group MIT-testregex
    MITNFA MMIXware MMPL-1.0.1 MPEG-SSG MPL-1.0 MPL-1.1 MPL-2.0
    MPL-2.0-no-copyleft-exception MS-LPL MS-PL MS-RL MTLL MVT-1.1 Mackerras-3-Clause
    Mackerras-3-Clause-acknowledgment MakeIndex Martin-Birgmeier McPhee-slideshow Minpack
    MirOS Motosoto MulanPSL-1.0 MulanPSL-2.0 Multics Mup NAIST-2003 NASA-1.3 NBPL-1.0
    NCBI-PD NCGL-UK-2.0 NCL NCSA NGPL NICTA-1.0 NIST-PD NIST-PD-TNT NIST-PD-fallback
    NIST-Software NLOD-1.0 NLOD-2.0 NLPL NOSL NPL-1.0 NPL-1.1 NPOSL-3.0 NRL NTIA-PD NTP
    NTP-0 Naumen Net-SNMP NetCDF Newsletr Nokia Noweb Nunit O-UDA-1.0 OAR OCCT-PL OCLC-2.0
    ODC-By-1.0 ODbL-1.0 OFFIS OFL-1.0 OFL-1.0-RFN OFL-1.0-no-RFN OFL-1.1 OFL-1.1-RFN
    OFL-1.1-no-RFN OGC-1.0 OGDL-Taiwan-1.0 OGL-Canada-2.0 OGL-UK-1.0 OGL-UK-2.0 OGL-UK-3.0
    OGTSL OLDAP-1.1 OLDAP-1.2 OLDAP-1.3 OLDAP-1.4 OLDAP-2.0 OLDAP-2.0.1 OLDAP-2.1 OLDAP-2.2
    OLDAP-2.2.1 OLDAP-2.2.2 OLDAP-2.3 OLDAP-2.4 OLDAP-2.5 OLDAP-2.6 OLDAP-2.7 OLDAP-2.8
    OLFL-1.3 OML OPL-1.0 OPL-UK-3.0 OPUBL-1.0 OSC-1.0 OSET-PL-2.1 OSL-1.0 OSL-1.1 OSL-2.0
    OSL-2.1 OSL-3.0 OSSP OpenMDW-1.0 OpenPBS-2.3 OpenSSL OpenSSL-standalone OpenVision PADL
    PDDL-1.0 PDL-Japan-1.0 PHP-3.0 PHP-3.01 PPL PSF-2.0 ParaType-Free-Font-1.3 Parity-6.0.0
    Parity-7.0.0 Pixar Plexus PolyForm-Noncommercial-1.0.0 PolyForm-Small-Business-1.0.0
    PostgreSQL Python-2.0 Python-2.0.1 QPL-1.0 QPL-1.0-INRIA-2004 Qhull RHeCos-1.1 RPL-1.1
    RPL-1.5 RPSL-1.0 RSA-MD RSCPL Rdisc Ruby Ruby-pty SAX-PD SAX-PD-2.0 SCEA SGI-B-1.0
    SGI-B-1.1 SGI-B-2.0 SGI-OpenGL SGMLUG-PM SGP4 SHL-0.5 SHL-0.51 SISSL SISSL-1.2 SL
    SMAIL-GPL SMLNJ SMPPL SNIA SOFA SPL-1.0 SSH-OpenSSH SSH-short SSLeay-standalone SSPL-1.0
    SUL-1.0 SWL Saxpath SchemeReport Sendmail Sendmail-8.23 Sendmail-Open-Source-1.1
    SimPL-2.0 Sleepycat Soundex Spencer-86 Spencer-94 Spencer-99 StandardML-NJ
    SugarCRM-1.1.3 Sun-PPP Sun-PPP-2000 SunPro Symlinks TAPR-OHL-1.0 TCL TCP-wrappers
    TGPPL-1.0 TMate TORQUE-1.1 TOSL TPDL TPL-1.0 TTWL TTYP0 TU-Berlin-1.0 TU-Berlin-2.0
    TekHVC TermReadKey ThirdEye TrustedQSL UCAR UCL-1.0 UMich-Merit UPL-1.0 URT-RLE
    Ubuntu-font-1.0 UnRAR Unicode-3.0 Unicode-DFS-2015 Unicode-DFS-2016 Unicode-TOU
    UnixCrypt Unlicense Unlicense-libtelnet Unlicense-libwhirlpool VOSTROM VSL-1.0 Vim
    Vixie-Cron W3C W3C-19980720 W3C-20150513 WTFNMFPL WTFPL Watcom-1.0 Widget-Workshop
    WordNet Wsuipa X11 X11-distribute-modifications-variant X11-no-permit-persons
    X11-swapped XFree86-1.1 XSkat Xdebug-1.03 Xerox Xfig Xnet YPL-1.0 YPL-1.1 ZPL-1.1
    ZPL-2.0 ZPL-2.1 Zed Zeeff Zend-2.0 Zimbra-1.3 Zimbra-1.4 Zlib any-OSI
    any-OSI-perl-modules atc-game bcrypt-Solar-Designer blessing bzip2-1.0.5 bzip2-1.0.6
    check-cvs checkmk copyleft-next-0.3.0 copyleft-next-0.3.1 curl cve-tou diffmark dtoa
    dvipdfm eCos-2.0 eGenix etalab-2.0 fwlw gSOAP-1.3b generic-xts gnuplot gtkbook hdparm
    hyphen-bulgarian iMatix jove libpng-1.6.35 libpng-2.0 libselinux-1.0 libtiff
    libutil-David-Nugent lsof magaz mailprio man2html metamail mpi-permissive mpich2 mplus
    ngrep pkgconf pnmstitch psfrag psutils python-ldap radvd snprintf softSurfer ssh-keyscan
    swrule threeparttable ulem w3m wwl wxWindows xinetd xkeyboard-config-Zinoviev xlock xpp
    xzoom zlib-acknowledgement
    """.split()
)

SPDX_EXCEPTION_IDS = frozenset(
    """
389-exception Asterisk-exception Asterisk-linking-protocols-exception
    Autoconf-exception-2.0 Autoconf-exception-3.0 Autoconf-exception-generic
    Autoconf-exception-generic-3.0 Autoconf-exception-macro Bison-exception-1.24
    Bison-exception-2.2 Bootloader-exception CGAL-linking-exception CLISP-exception-2.0
    Classpath-exception-2.0 Classpath-exception-2.0-short DigiRule-FOSS-exception
    Digia-Qt-LGPL-exception-1.1 FLTK-exception Fawkes-Runtime-exception Font-exception-2.0
    GCC-exception-2.0 GCC-exception-2.0-note GCC-exception-3.1 GNAT-exception
    GNOME-examples-exception GNU-compiler-exception GPL-3.0-389-ds-base-exception
    GPL-3.0-interface-exception GPL-3.0-linking-exception GPL-3.0-linking-source-exception
    GPL-CC-1.0 GStreamer-exception-2005 GStreamer-exception-2008 Gmsh-exception
    Google-Patent-WebM Independent-modules-exception KiCad-libraries-exception
    LGPL-3.0-linking-exception LLGPL LLVM-exception LZMA-exception Libtool-exception
    Linux-syscall-note Nokia-Qt-exception-1.1 OCCT-exception-1.0
    OCaml-LGPL-linking-exception OpenJDK-assembly-exception-1.0 PCRE2-exception
    PS-or-PDF-font-exception-20170817 QPL-1.0-INRIA-2004-exception Qt-GPL-exception-1.0
    Qt-LGPL-exception-1.1 Qwt-exception-1.0 RRDtool-FLOSS-exception-2.0 SANE-exception
    SHL-2.0 SHL-2.1 SWI-exception Simple-Library-Usage-exception
    Spelling-Provider-LGPL-exception Swift-exception Texinfo-exception UBDL-exception
    Universal-FOSS-exception-1.0 WxWindows-exception-3.1 cryptsetup-OpenSSL-exception
    eCos-exception-2.0 erlang-otp-linking-exception fmt-exception freertos-exception-2.0
    gnu-javamail-exception harbour-exception i2p-gpl-java-exception kvirc-openssl-exception
    libpri-OpenH323-exception mif-exception mxml-exception openvpn-openssl-exception
    polyparse-exception romic-exception rsync-linking-exception
    sqlitestudio-OpenSSL-exception stunnel-exception u-boot-exception-2.0
    vsftpd-openssl-exception x11vnc-openssl-exception
    """.split()
)


def spdx_identifier(token: str) -> bool:
    if token in SPDX_LICENSE_IDS:
        return True
    if token.endswith("+") and not token.endswith("++") and token[:-1] in SPDX_LICENSE_IDS:
        return True
    if re.fullmatch(r"LicenseRef-[A-Za-z0-9.-]+", token):
        return True
    return bool(
        re.fullmatch(r"DocumentRef-[A-Za-z0-9.-]+:LicenseRef-[A-Za-z0-9.-]+", token)
    )


def valid_spdx_expression(normalized: str) -> bool:
    tokens = re.findall(r"\(|\)|[A-Za-z0-9][A-Za-z0-9.+:-]*", normalized)
    if not tokens or re.sub(r"\(|\)|[A-Za-z0-9][A-Za-z0-9.+:-]*", "", normalized).strip():
        return False
    position = 0

    def peek() -> str | None:
        return tokens[position] if position < len(tokens) else None

    def consume() -> str:
        nonlocal position
        token = tokens[position]
        position += 1
        return token

    def primary() -> bool:
        token = peek()
        if token is None or token in {"AND", "OR", "WITH", ")"}:
            return False
        if token == "(":
            consume()
            return expression_or() and peek() == ")" and consume() == ")"
        if not spdx_identifier(token):
            return False
        consume()
        return True

    def with_expression() -> bool:
        if not primary():
            return False
        if peek() == "WITH":
            consume()
            token = peek()
            if token is None or token not in SPDX_EXCEPTION_IDS:
                return False
            consume()
        return True

    def expression_and() -> bool:
        if not with_expression():
            return False
        while peek() == "AND":
            consume()
            if not with_expression():
                return False
        return True

    def expression_or() -> bool:
        if not expression_and():
            return False
        while peek() == "OR":
            consume()
            if not expression_and():
                return False
        return True

    return expression_or() and position == len(tokens)


def cyclonedx_license(value: str) -> dict:
    text = value.strip()
    if re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9.+:-]*", text) and spdx_identifier(text):
        return {"license": {"id": text}}
    normalized = " ".join(re.sub(r"\s*/\s*", " OR ", text).split())
    if (
        re.search(r"\b(?:AND|OR|WITH)\b", normalized)
        and re.fullmatch(r"[A-Za-z0-9.+():\-/\s]+", text)
        and valid_spdx_expression(normalized)
    ):
        return {"expression": normalized}
    return {"license": {"name": text}}


def component(row: dict) -> dict:
    value = {
        "type": "library",
        "name": row["name"],
        "version": row["version"],
    }
    license_value = row["license"]
    if license_value:
        value["licenses"] = [cyclonedx_license(license_value)]
    elif row.get("license_file"):
        value["licenses"] = [{"license": {"name": row["license_file"]}}]
    return value


def cyclonedx(version: str, commit_sha: str, rows: list[dict], binary_sha: str) -> dict:
    components = [component(row) for row in rows]
    components.sort(key=lambda item: (item["name"], item["version"]))
    return {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "serialNumber": f"urn:uuid:{uuid_from_text(f'{version}:{commit_sha}')}",
        "version": 1,
        "metadata": {
            "component": {
                "type": "application",
                "name": "pro5",
                "version": version,
                "licenses": [{"license": {"id": "MIT"}}],
                "hashes": [{"alg": "SHA-256", "content": binary_sha}],
            }
        },
        "components": components,
    }


def third_party_notices(rows: list[dict]) -> str:
    lines = [
        "# Third-party notices",
        "",
        "Pro5 is MIT-licensed. Its distributed artifacts include the",
        "following third-party Rust crates, generated from `cargo metadata --locked`.",
        "This inventory is not a legal compatibility ruling; the full license text",
        "for each crate ships with its Cargo package source.",
        "",
        "| Crate | Version | License |",
        "| --- | --- | --- |",
    ]
    for row in rows:
        license_value = row["license"]
        if not license_value and row.get("license_file"):
            license_value = f"file:{row['license_file']}"
        lines.append(
            f"| {row['name']} | {row['version']} | {license_value or 'unrecorded'} |"
        )
    lines.append("")
    return "\n".join(lines)


def write_json(path: pathlib.Path, value: dict) -> None:
    path.write_text(json.dumps(value, indent=2, sort_keys=False) + "\n", encoding="utf-8")


def build_artifacts(
    output: pathlib.Path,
    binary: pathlib.Path,
    version: str,
    commit_sha: str,
    target: str,
    profile: str,
    rows: list[dict],
) -> dict:
    output.mkdir(parents=True, exist_ok=True)
    if not binary.is_file():
        raise SystemExit(f"binary not found: {binary}")
    binary_destination = output / binary.name
    shutil.copy2(binary, binary_destination)
    binary_sha = sha256_file(binary_destination)
    inventory = license_inventory(rows)
    sbom = cyclonedx(version, commit_sha, rows, binary_sha)
    manifest = {
        "schema_version": 1,
        "engine": {"name": "pro5", "version": version},
        "source": {
            "commit": commit_sha,
            "repository": "https://github.com/teknolista/pentapro",
        },
        "build": {"target": target, "profile": profile, "toolchain": toolchain()},
        "dependency_licenses": inventory,
        "sbom": "sbom.cdx.json",
    }
    write_json(output / "dependency-licenses.json", {"dependencies": inventory})
    write_json(output / "sbom.cdx.json", sbom)
    (output / "THIRD-PARTY-NOTICES.md").write_text(
        third_party_notices(rows), encoding="utf-8"
    )
    for name in ("LICENSE", "src/OPENSPEC-LICENSE"):
        source = ROOT / name
        if source.is_file():
            shutil.copy2(source, output / pathlib.Path(name).name)
    artifact_paths = sorted(
        path
        for path in output.iterdir()
        if path.is_file() and path.name not in {"SHA256SUMS", "manifest.json"}
    )
    manifest["artifacts"] = [
        {"name": path.name, "sha256": sha256_file(path)} for path in artifact_paths
    ]
    write_json(output / "manifest.json", manifest)
    all_files = sorted(
        path for path in output.iterdir() if path.is_file() and path.name != "SHA256SUMS"
    )
    lines = [f"{sha256_file(path)}  {path.name}" for path in all_files]
    (output / "SHA256SUMS").write_text("\n".join(lines) + "\n", encoding="utf-8")
    return manifest


def provenance_rows(metadata: dict) -> list[dict]:
    root_package = next(
        package for package in metadata["packages"] if package["name"] == "pro5"
    )
    return packages(metadata, exclude_id=root_package["id"])


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=pathlib.Path)
    parser.add_argument("--binary", type=pathlib.Path)
    parser.add_argument("--target")
    parser.add_argument("--profile", default="release")
    parser.add_argument("--version")
    parser.add_argument("--commit")
    args = parser.parse_args(argv)
    metadata = cargo_metadata()
    root_package = next(
        package for package in metadata["packages"] if package["name"] == "pro5"
    )
    version = args.version or root_package["version"]
    commit_sha = args.commit or commit()
    target = args.target or run(["rustc", "-vV"]).split("host: ", 1)[1].splitlines()[0]
    binary = args.binary or ROOT / "target" / "release" / "pro5"
    rows = provenance_rows(metadata)
    missing = unknown_licenses(rows)
    if missing:
        print("unknown or missing dependency licences:", file=sys.stderr)
        for item in missing:
            print(f"  - {item}", file=sys.stderr)
        print("Record an explicit developer disposition before release.", file=sys.stderr)
        return 1
    manifest = build_artifacts(args.output, binary, version, commit_sha, target, args.profile, rows)
    print(json.dumps({"output": str(args.output), "artifacts": manifest["artifacts"]}, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

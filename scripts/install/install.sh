#!/bin/sh
# Installs the standalone Pro5 binary and sibling openspec shim on Linux x86_64.
#
#   curl -fsSL https://raw.githubusercontent.com/teknolista/pentapro/main/scripts/install/install.sh | sh
#
# PRO5_VERSION       release tag/version to install (default: latest complete release)
# PRO5_INSTALL_DIR   directory to install into (default: ~/.local/bin)
# PRO5_RELEASES_URL  releases page to read (default: teknolista/pentapro on GitHub)
# PRO5_DOWNLOAD_URL  one folder holding the release files (mirrors, testing)
#
# Release channel: Linux x86_64 glibc only; checksums verify integrity, not
# signatures. The script prints a PATH hint instead of editing shell profiles.
# See README.md for limits.
set -eu

fail() { echo "pro5 install: $*" >&2; exit 1; }

NEWLINE='
'
TAB=$(printf '\t')
CR=$(printf '\r')

check_source() {
  case "$2" in
    https://*) scheme=https authority=${2#https://} ;;
    http://*) scheme=http authority=${2#http://} ;;
    *) fail "$1 must use https (or http to localhost): $2" ;;
  esac
  case "$2" in
    *" "* | *"$TAB"* | *"$NEWLINE"* | *"$CR"*)
      fail "$1 must not contain whitespace or control characters: $2"
      ;;
  esac
  if [ -n "$(printf '%s' "$2" | LC_ALL=C tr -d '\040-\176')" ]; then
    fail "$1 must not contain non-printable characters: $2"
  fi
  authority=${authority%%/*}
  authority=${authority%%\?*}
  authority=${authority%%#*}
  case "$authority" in *@*) fail "$1 must use https (or http to localhost): $2" ;; esac
  host=""
  port=""
  case "$authority" in
    \[*\]:*)
      host=${authority%%]:*}
      host=${host#\[}
      port=${authority##*]:}
      ;;
    \[*\])
      host=${authority#\[}
      host=${host%\]}
      ;;
    *:*)
      host=${authority%%:*}
      port=${authority#*:}
      case "$port" in *:*) fail "$1 has an invalid authority: $2" ;; esac
      ;;
    *)
      host=$authority
      ;;
  esac
  host=$(printf '%s' "$host" | tr 'A-Z' 'a-z')
  [ -n "$host" ] || fail "$1 is missing a host: $2"
  if [ -n "$port" ]; then
    case "$port" in *[!0-9]*) fail "$1 has an invalid port: $2" ;; esac
    case "$port" in 0) fail "$1 has an invalid port: $2" ;; esac
    if [ "${#port}" -gt 5 ] || [ "$port" -gt 65535 ]; then
      fail "$1 has an invalid port: $2"
    fi
  fi
  if [ "$scheme" = https ]; then
    return 0
  fi
  case "$host" in
    localhost | 127.0.0.1 | ::1) return 0 ;;
    *) fail "$1 must use https (or http to localhost): $2" ;;
  esac
}

valid_tag() {
  case "$1" in
    "" | *" "* | *"$TAB"* | *"$NEWLINE"* | *"$CR"* | *[!0-9A-Za-z.-]*) return 1 ;;
  esac
  printf '%s\n' "$1" |
    LC_ALL=C grep -Eq '^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-[0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*)?$'
}

http_status() {
  if [ "$have_curl" -eq 1 ]; then
    if [ "${1#https://}" != "$1" ]; then
      code=$(curl -sS -L --max-redirs 3 --proto-redir "=https" -o /dev/null -w '%{http_code}' "$1" 2>/dev/null) || code="000"
    else
      code=$(curl -sS -L --max-redirs 3 --proto-redir "=https,http" -o /dev/null -w '%{http_code}' "$1" 2>/dev/null) || code="000"
    fi
    printf '%s\n' "${code:-000}"
  else
    headers=$(wget -S -O /dev/null "$1" 2>&1) || true
    code=$(printf '%s\n' "$headers" | awk '/^[[:space:]]*HTTP\// { found=$2 } END { print found }')
    printf '%s\n' "${code:-000}"
  fi
}

main() {
  version="${PRO5_VERSION:-latest}"
  if [ "$version" != latest ]; then
    case "$version" in v*) ;; *) version="v$version" ;; esac
    valid_tag "$version" || fail "not a release version: ${PRO5_VERSION:-}. Use latest or a tag like v1.1.0 or v1.0.0-test.1."
  fi

  releases="${PRO5_RELEASES_URL:-https://github.com/teknolista/pentapro/releases}"
  releases=${releases%/}
  check_source PRO5_RELEASES_URL "$releases"
  download_url="${PRO5_DOWNLOAD_URL:-}"
  if [ -n "$download_url" ]; then
    download_url=${download_url%/}
    check_source PRO5_DOWNLOAD_URL "$download_url"
  fi

  os=$(uname -s 2>/dev/null) || fail "could not detect operating system"
  case "$os" in
    Linux) ;;
    *) fail "unsupported OS $os; this installer currently supports Linux x86_64 only" ;;
  esac
  arch=$(uname -m 2>/dev/null) || fail "could not detect CPU architecture"
  case "$arch" in
    x86_64 | amd64) ;;
    *) fail "unsupported CPU $arch; this installer currently supports Linux x86_64 only" ;;
  esac
  if ! getconf GNU_LIBC_VERSION >/dev/null 2>&1; then
    if ldd --version 2>&1 | grep -qi musl || ls /lib/ld-musl-* >/dev/null 2>&1; then
      fail "unsupported Linux libc (musl); this installer currently supports glibc x86_64 only"
    fi
    fail "unsupported Linux libc; this installer requires glibc x86_64"
  fi

  if command -v curl >/dev/null 2>&1; then have_curl=1; else have_curl=0; fi
  if command -v wget >/dev/null 2>&1; then have_wget=1; else have_wget=0; fi
  { [ "$have_curl" -eq 1 ] || [ "$have_wget" -eq 1 ]; } ||
    fail "curl or wget is required"
  if command -v sha256sum >/dev/null 2>&1; then checksum_tool=sha256sum
  elif command -v shasum >/dev/null 2>&1; then checksum_tool=shasum
  else fail "sha256sum or shasum is required"
  fi
  command -v tar >/dev/null 2>&1 || fail "tar is required"

  if [ -n "${PRO5_INSTALL_DIR:-}" ]; then
    dir="$PRO5_INSTALL_DIR"
  elif [ -n "${HOME:-}" ]; then
    dir="$HOME/.local/bin"
  else
    fail "HOME is not set; set PRO5_INSTALL_DIR to choose where to install"
  fi
  mkdir -p "$dir" 2>/dev/null || fail "cannot create $dir"
  [ -d "$dir" ] || fail "install path is not a directory: $dir"
  dir=$(cd "$dir" && pwd) || fail "cannot use $dir"

  for target in pro5 openspec; do
    if [ -L "$dir/$target" ] || { [ -e "$dir/$target" ] && [ ! -f "$dir/$target" ]; }; then
      fail "refusing to replace non-regular target: $dir/$target"
    fi
  done

  tmp=$(mktemp -d "$dir/.pro5-install.XXXXXX") || fail "cannot write to $dir"
  trap 'rm -rf "$tmp"' 0
  trap 'exit 1' HUP INT TERM
  sums="$tmp/SHA256SUMS"
  base=""

  download() {
    url="$1"
    dest="$2"
    if [ "$have_curl" -eq 1 ]; then
      if [ "${url#https://}" != "$url" ]; then
        curl -fsSL --max-redirs 3 --proto-redir "=https" --retry 3 -o "$dest" "$url"
      else
        curl -fsSL --max-redirs 3 --proto-redir "=https,http" --retry 3 -o "$dest" "$url"
      fi
    else
      wget -q -O "$dest" "$url"
    fi
  }

  fetch() {
    url="$1"
    if [ "$have_curl" -eq 1 ]; then
      if [ "${url#https://}" != "$url" ]; then
        curl -fsSL --max-redirs 3 --proto-redir "=https" --retry 3 "$url"
      else
        curl -fsSL --max-redirs 3 --proto-redir "=https,http" --retry 3 "$url"
      fi
    else
      wget -q -O - "$url"
    fi
  }

  probe_sums() {
    url="$releases/download/$1/SHA256SUMS"
    code=$(http_status "$url")
    case "$code" in
      200)
        download "$url" "$sums" || fail "could not download $url"
        return 0
        ;;
      404) return 2 ;;
      *) fail "could not probe $url (HTTP $code)" ;;
    esac
  }

  try_tier() {
    for tag in $1; do
      if probe_sums "$tag"; then
        version="$tag"
        base="$releases/download/$tag"
        return 0
      fi
    done
    return 1
  }

  if [ -n "$download_url" ]; then
    base="$download_url"
  elif [ "$version" = latest ]; then
    feed_url="$releases.atom"
    if ! feed=$(fetch "$feed_url" 2>/dev/null); then
      fail "could not read release feed at $feed_url"
    fi
    [ -n "$feed" ] || fail "release feed at $feed_url is empty"
    tags=$(printf '%s\n' "$feed" |
      grep -o '/releases/tag/[^"<]*' 2>/dev/null |
      sed 's#.*/releases/tag/##' |
      awk '!seen[$0]++' || true)
    stable=""
    prerelease=""
    valid_count=0
    for tag in $tags; do
      valid_tag "$tag" || continue
      valid_count=$((valid_count + 1))
      case "$tag" in
        *-*) prerelease="$prerelease $tag" ;;
        *) stable="$stable $tag" ;;
      esac
    done
    if [ "$valid_count" -eq 0 ]; then
      fail "no valid release tags in feed at $feed_url"
    fi
    if try_tier "$stable"; then
      :
    elif try_tier "$prerelease"; then
      :
    else
      fail "found no complete release with SHA256SUMS at $releases"
    fi
  else
    base="$releases/download/$version"
  fi

  asset="pro5-linux-x64.tar.gz"
  if [ ! -s "$sums" ]; then
    download "$base/SHA256SUMS" "$sums" || fail "could not download $base/SHA256SUMS"
  fi
  [ -s "$sums" ] || fail "empty SHA256SUMS from $base"

  if LC_ALL=C grep -Evq '^[0-9a-f]{64}  [^ ]+$' "$sums"; then
    fail "malformed SHA256SUMS from $base"
  fi
  duplicates=$(awk '{ if (seen[$2]++) print $2 }' "$sums")
  [ -z "$duplicates" ] || fail "duplicate SHA256SUMS entries: $duplicates"
  expected=$(awk -v f="$asset" '$2 == f { print $1 }' "$sums")
  [ -n "$expected" ] || fail "$asset is not listed in SHA256SUMS"

  archive="$tmp/$asset"
  download "$base/$asset" "$archive" || fail "could not download $base/$asset"
  if [ "$checksum_tool" = sha256sum ]; then
    actual=$(sha256sum "$archive" | awk '{ print $1 }')
  else
    actual=$(shasum -a 256 "$archive" | awk '{ print $1 }')
  fi
  [ "$actual" = "$expected" ] || fail "checksum mismatch for $asset; refusing to install"

  members=$(tar -tzf "$archive" 2>/dev/null) || fail "could not list archive $asset"
  if ! printf '%s\n' "$members" | awk '
    BEGIN { ok = 1; pro5 = 0; openspec = 0 }
    $0 == "pro5" { pro5++; next }
    $0 == "openspec" { openspec++; next }
    $0 == "" { next }
    { ok = 0 }
    END { exit !(ok && pro5 == 1 && openspec == 1) }
  '; then
    fail "archive $asset must contain exactly pro5 and openspec"
  fi
  mkdir "$tmp/unpacked" || fail "cannot create staging directory"
  tar -xzf "$archive" -C "$tmp/unpacked" pro5 openspec ||
    fail "could not extract $asset"
  for name in pro5 openspec; do
    path="$tmp/unpacked/$name"
    if [ -L "$path" ] || [ ! -f "$path" ]; then
      fail "archive member $name is not a regular file"
    fi
  done
  chmod 755 "$tmp/unpacked/pro5" "$tmp/unpacked/openspec" ||
    fail "cannot set executable mode on extracted files"

  installed=$(cd "$tmp/unpacked" && ./pro5 --version 2>/dev/null) ||
    fail "downloaded pro5 did not run on this machine"
  case "$installed" in
    "pro5 "?*) ;;
    *) fail "unexpected pro5 --version output: $installed" ;;
  esac
  shim_version=$(cd "$tmp/unpacked" && ./openspec --version 2>/dev/null) ||
    fail "downloaded openspec shim did not run on this machine"
  [ "$shim_version" = "2.4.1" ] ||
    fail "unexpected openspec --version output: $shim_version"

  mkdir "$tmp/backup" || fail "cannot create backup directory"
  had_pro5=0
  had_openspec=0
  if [ -f "$dir/pro5" ]; then
    had_pro5=1
    cp -p "$dir/pro5" "$tmp/backup/pro5" || fail "could not back up $dir/pro5"
  fi
  if [ -f "$dir/openspec" ]; then
    had_openspec=1
    cp -p "$dir/openspec" "$tmp/backup/openspec" || fail "could not back up $dir/openspec"
  fi

  restore_previous() {
    restore_ok=1
    if [ "$had_pro5" -eq 1 ]; then
      mv -f "$tmp/backup/pro5" "$dir/pro5" 2>/dev/null || restore_ok=0
    else
      rm -f "$dir/pro5" 2>/dev/null || restore_ok=0
    fi
    if [ "$had_openspec" -eq 1 ]; then
      mv -f "$tmp/backup/openspec" "$dir/openspec" 2>/dev/null || restore_ok=0
    else
      rm -f "$dir/openspec" 2>/dev/null || restore_ok=0
    fi
    [ "$restore_ok" -eq 1 ]
  }

  if ! mv -f "$tmp/unpacked/pro5" "$dir/pro5"; then
    if restore_previous; then
      fail "could not replace $dir/pro5; previous installation restored"
    fi
    fail "could not replace $dir/pro5; restoring previous installation failed"
  fi
  if ! mv -f "$tmp/unpacked/openspec" "$dir/openspec"; then
    if restore_previous; then
      fail "could not replace $dir/openspec; previous installation restored"
    fi
    fail "could not replace $dir/openspec; restoring previous installation failed"
  fi

  echo "Installed $installed to $dir/pro5 and openspec $shim_version to $dir/openspec"
  case ":$PATH:" in
    *":$dir:"*) ;;
    *) echo "Add $dir to your PATH to run pro5, e.g.: export PATH=\"$dir:\$PATH\"" ;;
  esac
}

main "$@"

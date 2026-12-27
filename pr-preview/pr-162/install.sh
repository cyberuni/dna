#!/bin/sh
# Installs DNA for the person who runs this, without the rights of an administrator.
# The program goes into ~/.local/share/dna, and ~/.local/bin/dna leads to it. `dna update` updates it later.
# https://github.com/cyberuni/dna

say() {
	printf '%s\n' "$*"
}

fail() {
	say "$*" >&2
	exit 1
}

# Without the lock, so that it is free as soon as this script ends, also when it is killed. A shell that waits for this
# in `$(...)` has to let go of it too.
get() (
	exec 9>&-
	secure=
	case $releases in https:*) secure='--proto =https' ;; esac
	# shellcheck disable=SC2086 # Two words, or none.
	exec curl --fail --silent --show-error --location --connect-timeout 20 --speed-limit 100 --speed-time 30 \
		$secure "$@" </dev/null
)

# Takes the lock on the file that is open as 9, and leaves it to this script. Fails with 1 when another one has it.
# Linux has flock, and macOS has perl. Without either, the program takes the lock, once it is here.
lock() {
	if command -v flock >/dev/null; then
		flock -n 9
	elif command -v perl >/dev/null; then
		# 6 is for a lock of one alone, without waiting.
		perl -e 'open(my $file, ">&=", 9) or exit 2; flock($file, 6) or exit($!{EWOULDBLOCK} ? 1 : 2)'
	fi
}

# Linux has the first one, and macOS the second one.
checksum() {
	if command -v sha256sum >/dev/null; then sha256sum; else shasum -a 256; fi
}

# Where a folder really is, also when its name goes through a link.
resolved() (
	CDPATH= cd "$1" 2>/dev/null && pwd -P
)

# Everything is in functions, and the last line calls this one. So a script that was cut short does nothing.
main() {
	set -eu
	# Another address is for tests, or for a copy of the releases.
	releases=${DNA_RELEASES:-https://github.com/cyberuni/dna/releases}
	[ -n "${HOME:-}" ] || fail 'HOME is not set, so it is not known where to install DNA.'
	# With sudo and the HOME of the person, all of it would belong to root, and neither DNA nor an update would work.
	[ -O "$HOME" ] || fail "The home folder $HOME does not belong to the user who runs this. Nothing was changed." \
		'Run it without sudo, as the person who is to use DNA.' \
		'Where it has to be so, as in some containers, set HOME to a folder of your own, which DNA then needs each time.'
	folder=${HOME%/}/.local/share/dna
	place=${HOME%/}/.local/bin/dna

	kernel=$(uname -r)
	case "$(uname -s) $(uname -m) $kernel" in
	# The first WSL has no kernel of Linux.
	*-Microsoft) system= ;;
	'Linux x86_64 '* | 'Linux amd64 '*) system=linux-x64 ;;
	'Linux aarch64 '* | 'Linux arm64 '*) system=linux-arm64 ;;
	'Darwin arm64 '*) system=macos-arm64 ;;
	'Darwin x86_64 '*)
		system=macos-x64
		# An Apple processor says so too, to a shell that was made for the other one.
		[ "$(sysctl -n hw.optional.arm64 2>/dev/null || true)" != 1 ] || system=macos-arm64
		;;
	*) system= ;;
	esac
	# macOS 15 has the kernel 24.
	case $system in macos-*) [ "${kernel%%.*}" -ge 24 ] || system= ;; esac
	name=$(uname -s)
	[ "$name" != Darwin ] || name="macOS $(sw_vers -productVersion 2>/dev/null || true)"
	[ -n "$system" ] || fail "DNA is not offered for this system, $name on $(uname -m)." \
		'It runs on Linux, also under WSL2, and on macOS 15 or later, on an x64 or an arm64 processor. Nothing was changed.'

	if [ -e "$place" ] || [ -L "$place" ]; then
		leads_to=$(readlink "$place" || true)
		owner=${leads_to%/versions/*}
		[ "$owner" != "$leads_to" ] && { [ "$owner" = "$folder" ] || [ "$(resolved "$owner")" = "$(resolved "$folder" || echo none)" ]; } ||
			fail "Another dna is at $place, and this command did not put it there. Nothing was changed." \
				'Move that one away first, or go on using it.'
	fi
	command -v curl >/dev/null || fail 'This needs curl, which is not on this machine. Nothing was installed.'
	command -v sha256sum >/dev/null || command -v shasum >/dev/null ||
		fail 'This needs sha256sum or shasum to check DNA, and neither is on this machine. Nothing was installed.'

	# Only DNA uses the folder of the versions. A person may have a store beside it, which has a lock of its own there.
	mkdir -p "$folder/versions" && (: >>"$folder/versions/.lock") ||
		fail "DNA cannot be written into $folder. Nothing was installed."
	exec 9>>"$folder/versions/.lock"
	lock || [ $? -ne 1 ] || fail 'An install or an update of DNA is running. Nothing was changed.'

	if installed=$("$place" --version 2>/dev/null 9>&-); then
		update="$place update"
		[ "$(command -v dna || true)" != "$place" ] || update='dna update'
		say "DNA ${installed#dna } is installed already, and works. To update it: $update"
		return
	fi

	newest=$(exec 9>&-; get --head --output /dev/null --write-out '%{url_effective}' "$releases/latest") ||
		fail 'It cannot be learned which version of DNA is the newest. Nothing was installed.'
	version=${newest##*/v}
	case $version in
	'' | [!0-9]* | *[!0-9A-Za-z.-]*) fail 'No version of DNA is offered. Nothing was installed.' ;;
	esac

	say "Getting DNA $version."
	new=$(mktemp -d "$folder/versions/.incoming.XXXXXX") || fail "DNA cannot be written into $folder. Nothing was installed."
	trap 'rm -f "$new/SHA256SUMS" "$new/dna-$system"; rmdir "$new" 2>/dev/null || true' EXIT
	trap 'exit 1' HUP INT TERM
	for file in SHA256SUMS "dna-$system"; do
		get --output "$new/$file" "$releases/download/v$version/$file" ||
			fail "DNA $version cannot be got whole. Nothing was installed."
	done
	published=
	while read -r sum name || [ -n "$sum" ]; do
		if [ "${name#\*}" = "dna-$system" ]; then published=$sum; fi
	done <"$new/SHA256SUMS"
	found=$(checksum <"$new/dna-$system") || fail 'DNA cannot be checked. Nothing was installed.'
	[ -n "$published" ] && [ "${found%% *}" = "$published" ] ||
		fail "DNA $version does not match the checksum published for it. Nothing was installed."

	chmod 755 "$new/dna-$system"
	"$new/dna-$system" speaks >/dev/null 9>&- || fail "DNA $version does not run on this machine. Nothing was installed."
	# It puts itself in place, and says how to use it.
	"$new/dna-$system" install-this "$version" <&9 9>&- || fail 'DNA was not installed.'
}

main "$@"

#!/usr/bin/env bash
# What each part of a release replaces, read from the release descriptor (D) in the release's working folder (L). Sourced by lib.sh; it only reads.
#
# The release replaces OLD (the commit private prod, the website, the Windows walk and the public repository come from) and its previous
# release is PREV. app.richview.ai can run an earlier candidate than that, because a release may leave a part out: the descriptor's `hosted`
# section then carries its own `old`, `oldCandidate` and `previous`, and the hosted steps read HOSTED_*. Without them HOSTED_* equal the release's.
[[ -n ${D:-} && -f $D && -n ${L:-} ]] || { echo 'bases.sh needs D (the release descriptor) and L (the release folder).' >&2; return 2 2>/dev/null || exit 2; }
type dget >/dev/null 2>&1 || dget() { jq -er "$1" "$D"; }

OLD=$(dget .old); BASE=$OLD; OLD_CANDIDATE=$(dget .oldCandidate)
PREV="$L/../$(dget .previous.release)" # the previous release's folder
OLD_JOURNAL="$PREV/$(dget .previous.journal)"; OLD_RETAINED="$PREV/$(dget .previous.retainedFull)"

HOSTED_OLD=$(dget '.hosted.old // .old'); HOSTED_OLD_CANDIDATE=$(dget '.hosted.oldCandidate // .oldCandidate')
HOSTED_PREV="$L/../$(dget '.hosted.previous.release // .previous.release')"
HOSTED_OLD_JOURNAL="$HOSTED_PREV/$(dget '.hosted.previous.journal // .previous.journal')"
# The snapshot the host's last update left, which the controller's state file names: it belongs to the release that last updated the host.
HOSTED_UPDATE_SNAPSHOT=$(jq -r '(if .hosted.previous then .hosted.previous else .previous end).updateSnapshot // empty' "$D")

# The wrapper on Lenovo is the one the last release that built there left; a release that built nothing on Lenovo (its public part left out) leaves none.
LENOVO_DOCKER_RELEASE=$(dget '.pins.dockerRelease // .previous.release')

# The scans of the public repository as it stands before this release (publicBefore) were made by the release that published it, or by the
# README route when public main carries README commits on that release's seed (publicBeforeScans names their record, lib/readme.mts).
SCANS="$L/../$(dget '.publicBeforeScans // .previous.release')"
# The seed the previous tag points at: public main itself, or the seed under its README commits.
PREV_SEED=$(dget '.previousSeed // .publicBefore')

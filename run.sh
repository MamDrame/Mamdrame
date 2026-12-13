#!/bin/sh
set -eu
cd "$(dirname "$0")"
out=$(mktemp -d)
trap 'rm -f "$out/departures"; rmdir "$out"' EXIT
java inscription/Registration.java
rustc --edition 2021 -D warnings --test transit/departures.rs -o "$out/departures"
"$out/departures"
go test -count=1 -v ordonnancement/plan.go ordonnancement/plan_test.go

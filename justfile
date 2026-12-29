# Gate driver. `just gate` = rust chain + corpus chain + emission certification;
# CI runs the same recipes. Every tool is sha256-pinned (rust/verus.lock,
# rust/tools.lock, the swipl recipe) and installed under .toolchain/ by
# `just tools` + `just swipl`; CKC_TOOLCHAIN relocates it.

set shell := ["bash", "-euo", "pipefail", "-c"]

ROOT := justfile_directory()
TOOLCHAIN := env("CKC_TOOLCHAIN", ROOT / ".toolchain")
export RUSTUP_HOME := TOOLCHAIN / "rustup"
export CARGO_HOME := TOOLCHAIN / "cargo"
# .toolchain/bin first: the swipl shim must shadow a system copy.
export PATH := (TOOLCHAIN / "bin") + ":" + (TOOLCHAIN / "verus-x86-linux") + ":" + (TOOLCHAIN / "cargo/bin") + ":" + env("PATH")

[doc("List the recipes.")]
default:
    @just --list --unsorted

RUST_STEPS := "fmt-check clippy verify build trust test deny secrets workflows shellcheck eslint"

# Full gate: rust chain, phone layout, corpus chain, emission certification.
gate: (_timed RUST_STEPS + " mobile check certify")

# Rust chain: format, lint, verify, build, trust-audit, test, dependency, secret, workflow, shell + JavaScript scans.
rust: (_timed RUST_STEPS)

# CI gate (.claude/rules/ops.md): the full gate as the ci.yml fan-out on HEAD, pushed to ci/<unit>.
# Green deletes the branch; red keeps it (fix, amend, rerun). A dirty tree is refused: CI grades HEAD alone.
[doc("Run the full gate in CI on HEAD (branch ci/<unit>); green deletes the branch.")]
ci unit:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    unit="{{ unit }}"
    [[ "$unit" =~ ^[A-Za-z0-9._-]+$ ]] || { echo "ci: unit must match [A-Za-z0-9._-]+" >&2; exit 2; }
    status=$(git status --porcelain --untracked-files=all)
    [ -z "$status" ] || { echo "ci: working tree differs from HEAD (commit first)" >&2; exit 2; }
    b="ci/{{ unit }}"; sha=$(git rev-parse HEAD); tree=$(git rev-parse "HEAD^{tree}")
    date=$(date -u +%Y-%m-%dT%H:%M:%SZ)
    git push -q -f origin "HEAD:refs/heads/$b"
    id=""
    for _ in $(seq 60); do
        # a refused read (GitHub's hourly API limit, below) → the next one a minute later
        id=$(gh run list --branch "$b" --commit "$sha" --workflow ci.yml --event push --json databaseId -q '.[0].databaseId') || { id=; sleep 55; }
        [ -n "$id" ] && break; sleep 5
    done
    [ -n "$id" ] || { echo "ci: no run for $sha on $b after 5 min" >&2; exit 2; }
    echo "ci: run $id, commit $sha, tree $tree"
    # Every process of the account shares GitHub's hourly API limit: past it each read is refused, and
    # a watch ends early. So a refused read is asked again each minute (<= 70: the limit's hour), and
    # the run's own record gives the verdict, never the watch.
    view() {
        local i; for i in $(seq 70); do gh run view "$id" "$@" && return; [ "$i" = 70 ] || sleep 60; done
        echo "ci: run $id: GitHub answered none of 70 reads" >&2; return 2
    }
    while :; do
        state=$(view --json status,conclusion -q '.status + " " + .conclusion')
        case "$state" in completed*) break ;; esac
        gh run watch "$id" -i 60 > /dev/null 2>&1 || sleep 60
    done
    rc=0; [ "$state" = "completed success" ] || rc=1
    # GitHub can still record a finished job's end as 0001-01-01 then (gh's jq refuses `fromdate`
    # on it): the jobs are re-read until each one holds its end, <= 5 min.
    for i in $(seq 31); do
        pending=$(view --json jobs -q '[.jobs[] | select(.conclusion != "skipped"
            and .conclusion != "cancelled") | select(.completedAt | startswith("0001-"))] | length')
        [ "$pending" = 0 ] && break
        [ "$i" -lt 31 ] || { echo "ci: run $id: $pending jobs without an end time after 5 min" >&2; exit 2; }
        sleep 10
    done
    # A skipped or missing job leaves a run green, so each expected one is named.
    shards=$(just ci-shards)
    jobs=$(view --json jobs -q '.jobs[] | select(.conclusion != "skipped") | [.name, .conclusion,
        if [.startedAt, .completedAt] | any(startswith("0001-")) then "-"
        else (.completedAt | fromdate) - (.startedAt | fromdate) end] | @tsv')
    # One step-ledger row per job (ops.md Step ledger), so a CI red is classified like a local one.
    l=${CKC_GATE_LEDGER:-}
    [ -n "$l" ] || l=$(git rev-parse --path-format=absolute --git-common-dir)/ckc-gate-ledger.tsv
    [ -s "$l" ] || printf 'date\ttree\tstep\tseconds\tverdict\tclass\tnote\n' > "$l"
    while IFS=$'\t' read -r job conclusion secs; do
        [ -n "$job" ] || continue
        echo "time: $job $conclusion $secs s"
        v=red c=unclassified; [ "$conclusion" != success ] || v=ok c=-
        row=$(printf '%s\t%s\tci:%s\t%s\t%s\t%s\t-' "$date" "$tree" "$job" "$secs" "$v" "$c")
        printf 'gate-ledger\t%s\n' "$row"
        { flock 9; printf '%s\n' "$row" >> "$l"; } 9>> "$l.lock"
    done <<< "$jobs"
    names=$(echo setup; jq -r '.[][].name' <<< "$shards")
    while read -r name; do
        n=$(awk -F'\t' -v name="$name" '$1 == name && $2 == "success"' <<< "$jobs" | wc -l)
        [ "$n" = 1 ] || { echo "ci: run $id: $n green jobs named \"$name\", 1 expected" >&2; rc=1; }
    done <<< "$names"
    if [ "$rc" -ne 0 ]; then
        gh run view "$id" --log-failed | tail -80
        echo "ci: run $id red, branch $b kept" >&2; exit 1
    fi
    git push -q origin --delete "$b"
    echo "gate: ci ok"

# The gate as ci.yml's parallel jobs. `rust`: {name, steps}, the steps of `just gate` before the
# corpus chain (the proofs apart: a third of their time). `corpus`: {name, run}, `check` + `certify` in
# parts; the combination part gets every guideline's name and refuses a list that differs from the
# directories. The jobs' names come from here alone, so `just ci` misses each one that did not run.
[doc("Print the gate's parallel CI jobs as JSON: the rust chain's parts, the corpus chain's parts.")]
ci-shards:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    steps=$(printf '%s\n' {{ RUST_STEPS }} mobile | grep -vx verify | paste -sd ' ')
    for g in guidelines/*/; do basename "$g"; done | jq -cnR --arg steps "$steps" '[inputs] as $ids | {
        rust: [{name: "rust", steps: $steps}, {name: "verify", steps: "verify"}],
        corpus: ([{name: "combination", run: ("combination " + ($ids | join(" ")))}]
            + ($ids | map({name: ("guideline " + .), run: ("guideline " + .)})))}'

# Each step's wall-clock + verdict follows its own output, a failed step's included, and lands as one
# row in the step ledger (.claude/rules/ops.md Step ledger: the record of which steps buy signal); the
# printed `gate-ledger` lines carry a pool run's rows home (`just ledger-import <log>`). Steps run in
# list order without their dependencies (trust's build precedes it) and stop at the first red: a later
# step would grade a stale ckc binary.
_timed steps:
    #!/usr/bin/env bash
    set -uo pipefail
    start=$SECONDS rc=0 verdict=ok kept=yes tree=- ledger=${CKC_GATE_LEDGER:-}
    date=$(date -u +%Y-%m-%dT%H:%M:%SZ)
    if [ -z "$ledger" ] && d=$(git -C "{{ ROOT }}" rev-parse --path-format=absolute --git-common-dir 2>/dev/null); then
        ledger=$d/ckc-gate-ledger.tsv
    fi
    # The graded tree = the working tree's own id (untracked files included), from a scratch copy of
    # the index: HEAD^{tree} when the tree is clean.
    if idx=$(git -C "{{ ROOT }}" rev-parse --path-format=absolute --git-path index 2>/dev/null); then
        tmp=$(mktemp -d)
        if [ ! -e "$idx" ] || cp "$idx" "$tmp/index"; then
            tree=$(GIT_INDEX_FILE=$tmp/index git -C "{{ ROOT }}" add -A 2>/dev/null &&
                GIT_INDEX_FILE=$tmp/index git -C "{{ ROOT }}" write-tree) || tree=-
        fi
        rm -rf "$tmp"
    fi
    if [ -z "$ledger" ]; then
        echo "ledger: off (no git repository; CKC_GATE_LEDGER names a ledger file)"
    elif [ ! -s "$ledger" ]; then
        printf 'date\ttree\tstep\tseconds\tverdict\tclass\tnote\n' > "$ledger" || kept=no
    fi
    steps=({{ steps }})
    for s in "${steps[@]}"; do
        t=$SECONDS
        just --justfile "{{ justfile() }}" --no-deps "$s"; rc=$?
        secs=$((SECONDS - t)) v=ok c=-
        [ "$rc" -eq 0 ] || v=red c=unclassified verdict=red
        echo "time: $s $v $secs s"
        row=$(printf '%s\t%s\t%s\t%s\t%s\t%s\t-' "$date" "$tree" "$s" "$secs" "$v" "$c")
        printf 'gate-ledger\t%s\n' "$row"
        if [ -n "$ledger" ]; then { flock 9 && printf '%s\n' "$row" >> "$ledger"; } 9>> "$ledger.lock" || kept=no; fi
        [ "$rc" -eq 0 ] || break
    done
    # A run without its rows is no record of its steps.
    if [ "$kept" = no ]; then
        echo "ledger: $ledger took no row" >&2; verdict=red; [ "$rc" -ne 0 ] || rc=2
    fi
    echo "time: total $verdict $((SECONDS - start)) s"
    if [ "$kept" = yes ] && [ -n "$ledger" ]; then
        n=$(awk -F'\t' '$5 == "red" && $6 == "unclassified"' "$ledger" | wc -l)
        [ "$n" -eq 0 ] || echo "ledger: $n unclassified red rows (just ledger)"
    fi
    exit "$rc"

# Step ledger (.claude/rules/ops.md Step ledger) = <git-common-dir>/ckc-gate-ledger.tsv (CKC_GATE_LEDGER
# overrides): one row per step of a `_timed` run (`just gate`, `just rust`) + per job of a `just ci`
# run — date, tree, step, seconds, verdict (ok | red), class (- | unclassified | product | gate |
# flake | planted), note. Shown: each unclassified red row by line number, then per step its runs,
# seconds, reds by class + `sole` (product reds no other step of the same run reported).
[doc("Show the gate step ledger: unclassified red rows, then each step's runs, seconds and reds by class.")]
ledger:
    #!/usr/bin/env bash
    set -euo pipefail
    l=${CKC_GATE_LEDGER:-}
    [ -n "$l" ] || l=$(git -C "{{ ROOT }}" rev-parse --path-format=absolute --git-common-dir)/ckc-gate-ledger.tsv
    [ -s "$l" ] || { echo "ledger: $l holds no rows"; exit 0; }
    echo "ledger: $l"
    awk -F'\t' 'NR > 1 && $5 == "red" && $6 == "unclassified" {print "unclassified: line " NR ": " $0}' "$l"
    awk -F'\t' 'NR == FNR {if (FNR > 1 && $6 == "product") p[$1 FS $2]++; next}
        FNR > 1 {s = $3; if (!(s in runs)) order[++k] = s; runs[s]++; secs[s] += ($4 == "-" ? 0 : $4)
            if ($5 == "red") {red[s]++; cls[s, $6]++; if ($6 == "product" && p[$1 FS $2] == 1) sole[s]++}}
        END {for (i = 1; i <= k; i++) {s = order[i]
            printf "step: %s runs %d, %d s, red %d (product %d, sole %d, gate %d, flake %d, planted %d, unclassified %d)\n",
                s, runs[s], secs[s], red[s], cls[s, "product"], sole[s], cls[s, "gate"], cls[s, "flake"],
                cls[s, "planted"], cls[s, "unclassified"]}}' "$l" "$l"

# Rules one red row on the spot (.agent/law/late.md `Gate` usefulness): a gate defect or flake is a
# gate bug, its fix queued as the next unit. The arguments arrive as environment variables (`$`),
# never spliced into the script; the note is free text, so a tab or newline in it is refused.
[doc("Classify red row <line> of the step ledger as product, gate, flake or planted, with a note.")]
ledger-classify $line $class $note:
    #!/usr/bin/env bash
    set -euo pipefail
    line="${line:?}" class="${class:?}" note="${note:?}"
    l=${CKC_GATE_LEDGER:-}
    [ -n "$l" ] || l=$(git -C "{{ ROOT }}" rev-parse --path-format=absolute --git-common-dir)/ckc-gate-ledger.tsv
    [[ "$class" =~ ^(product|gate|flake|planted)$ ]] || { echo "ledger-classify: class must be product, gate, flake or planted" >&2; exit 2; }
    [[ -n "$note" && "$note" != *$'\t'* && "$note" != *$'\n'* ]] || { echo "ledger-classify: the note must be one nonempty line without a tab" >&2; exit 2; }
    exec 9>> "$l.lock"; flock 9
    n=$(wc -l < "$l")
    [[ "$line" =~ ^[0-9]+$ && "$line" -ge 2 && "$line" -le "$n" ]] || { echo "ledger-classify: line must name a row (2..$n)" >&2; exit 2; }
    [ "$(awk -F'\t' -v n="$line" 'NR == n {print $5}' "$l")" = red ] || { echo "ledger-classify: line $line is not a red row" >&2; exit 2; }
    tmp=$(mktemp "$l.XXXXXX")
    trap 'rm -f "$tmp"' EXIT
    awk -F'\t' -v OFS='\t' -v n="$line" 'NR == n {$6 = ENVIRON["class"]; $7 = ENVIRON["note"]} {print}' "$l" > "$tmp"
    mv "$tmp" "$l"
    sed -n "${line}p" "$l"

# Appends the `gate-ledger` rows a log printed (a pool run's `_timed`, whose ledger stays on the pool
# host) that the ledger lacks, keyed on date + tree + step; a rerun of the import appends nothing.
# The log arrives on stdin: awk reads an operand shaped `name=value` as an assignment.
[doc("Append the step-ledger rows printed in <log> (a pool run's gate output) that the ledger lacks.")]
ledger-import $log:
    #!/usr/bin/env bash
    set -euo pipefail
    log="${log:?}"
    l=${CKC_GATE_LEDGER:-}
    [ -n "$l" ] || l=$(git -C "{{ ROOT }}" rev-parse --path-format=absolute --git-common-dir)/ckc-gate-ledger.tsv
    exec 9>> "$l.lock"; flock 9
    [ -s "$l" ] || printf 'date\ttree\tstep\tseconds\tverdict\tclass\tnote\n' > "$l"
    tmp=$(mktemp "$l.XXXXXX")
    trap 'rm -f "$tmp"' EXIT
    awk -F'\t' 'NR == FNR {seen[$1 FS $2 FS $3]; next}
        $1 == "gate-ledger" && NF == 8 && ($6 == "ok" || $6 == "red") && !(($2 FS $3 FS $4) in seen) {
            seen[$2 FS $3 FS $4]; sub(/^gate-ledger\t/, ""); print}' "$l" - < "$log" > "$tmp"
    n=$(wc -l < "$tmp")
    cat "$tmp" >> "$l"
    echo "ledger: imported $n rows"

# Install every pinned tool into the toolchain dir (idempotent, digest-verified).
tools:
    #!/usr/bin/env bash
    set -euo pipefail
    T="{{ TOOLCHAIN }}"; DL="$T/dl"; mkdir -p "$DL" "$T/bin"
    lock() { awk -F'\t' -v k="$1" '$1==k{print $2}' "{{ ROOT }}/rust/verus.lock"; }
    fetch() { # asset url sha256 → $DL/asset
        if [ ! -f "$DL/$1" ] || ! printf '%s  %s\n' "$3" "$DL/$1" | sha256sum -c --quiet >/dev/null 2>&1; then
            curl -sSL --retry 3 -o "$DL/$1" "$2"
        fi
        printf '%s  %s\n' "$3" "$DL/$1" | sha256sum -c --quiet
    }
    # $T/<tool>/.pin = the lock row's sha256 at install; any other value reinstalls.
    pinned() { [ "$(cat "$1/.pin" 2>/dev/null)" = "$2" ]; }
    # A last row without its line end counts too, here + at the lock's other readers.
    while IFS=$'\t' read -r tool _ asset sha url || [ -n "$tool" ]; do
        [ "$tool" = tool ] && continue
        if [ "$tool" = rustup-init ]; then
            [ -x "$T/cargo/bin/rustup" ] && pinned "$T/$tool" "$sha" && continue
            fetch "$asset" "$url" "$sha"; chmod +x "$DL/$asset"
            "$DL/$asset" -y -q --no-modify-path --default-toolchain none --profile minimal >/dev/null
            mkdir -p "$T/$tool"; printf '%s\n' "$sha" > "$T/$tool/.pin"
            continue
        fi
        [ -x "$T/bin/$tool" ] && pinned "$T/$tool" "$sha" && continue
        fetch "$asset" "$url" "$sha"
        rm -rf "${T:?}/$tool"; mkdir -p "$T/$tool"
        case "$asset" in
            *.tar.gz) tar -xzf "$DL/$asset" -C "$T/$tool" ;;
            *.tar.xz) tar -xJf "$DL/$asset" -C "$T/$tool" ;;
            *.zip) unzip -q "$DL/$asset" -d "$T/$tool" ;;
            *) cp "$DL/$asset" "$T/$tool/$tool"; chmod +x "$T/$tool/$tool" ;;
        esac
        bin=$(find "$T/$tool" -type f -name "$tool" -perm -u+x | head -1)
        ln -sfn "$bin" "$T/bin/$tool"
        printf '%s\n' "$sha" > "$T/$tool/.pin"
    done < "{{ ROOT }}/rust/tools.lock"
    # ESLint = tools/eslint/package-lock.json (an integrity hash per package) through the pinned node's npm.
    lockv=$(sha256sum < "{{ ROOT }}/tools/eslint/package-lock.json" | cut -d' ' -f1)
    if [ ! -x "$T/eslint/node_modules/eslint/bin/eslint.js" ] || ! pinned "$T/eslint" "$lockv"; then
        rm -rf "${T:?}/eslint"; mkdir -p "$T/eslint"
        cp "{{ ROOT }}/tools/eslint/package.json" "{{ ROOT }}/tools/eslint/package-lock.json" "$T/eslint/"
        npm=$(find "$T/node" -path '*lib/node_modules/npm/bin/npm-cli.js' | head -n 1)
        (cd "$T/eslint" && "$T/bin/node" "$npm" ci --ignore-scripts --no-audit --no-fund > /dev/null)
        printf '%s\n' "$lockv" > "$T/eslint/.pin"
    fi
    tc=$(lock rustc_toolchain)
    # rustup installs from a local mirror of digest-checked files, never from the network: the channel
    # manifest (verus.lock sha256) pins each component's hash, which rustup checks; the rust_component rows
    # name the files this install needs. Pin = those rows.
    rpin=$(awk -F'\t' '$1 == "rust_manifest_sha256" || $1 == "rust_component"' "{{ ROOT }}/rust/verus.lock" | sha256sum | cut -d' ' -f1)
    if [ ! -x "$RUSTUP_HOME/toolchains/$tc/bin/rustc" ] || ! pinned "$T/rust-toolchain" "$rpin"; then
        man=$(lock rust_manifest_url); m=${man##*/}
        fetch "$m" "$man" "$(lock rust_manifest_sha256)"
        mirror=$(mktemp -d); trap 'rm -rf "$mirror"' EXIT
        mkdir -p "$mirror/dist"; ln -s "$DL/$m" "$mirror/dist/$m"
        printf '%s  %s\n' "$(lock rust_manifest_sha256)" "$m" > "$mirror/dist/$m.sha256"
        while IFS=$'\t' read -r _ url sha; do
            fetch "${url##*/}" "$url" "$sha"
            p=${url#https://static.rust-lang.org/}; mkdir -p "$mirror/${p%/*}"; ln -s "$DL/${url##*/}" "$mirror/$p"
        done < <(awk -F'\t' '$1 == "rust_component"' "{{ ROOT }}/rust/verus.lock")
        # musl target = `just build-static` (the CI container jobs' binary).
        RUSTUP_DIST_SERVER="file://$mirror" "$T/cargo/bin/rustup" -q toolchain install "$tc" --profile minimal \
            --component clippy --component rustfmt --target x86_64-unknown-linux-musl
        mkdir -p "$T/rust-toolchain"; printf '%s\n' "$rpin" > "$T/rust-toolchain/.pin"
    fi
    if [ ! -x "$T/verus-x86-linux/verus" ] || ! pinned "$T/verus-x86-linux" "$(lock verus_asset_sha256)"; then
        fetch "$(lock verus_asset)" "$(lock verus_asset_url)" "$(lock verus_asset_sha256)"
        rm -rf "$T/verus-x86-linux"
        unzip -q -o "$DL/$(lock verus_asset)" -d "$T"
        printf '%s\n' "$(lock verus_asset_sha256)" > "$T/verus-x86-linux/.pin"
    fi
    echo "tools: ok rustc=$tc verus=$(lock verus_release) $(awk -F'\t' 'NR>1{printf "%s=%s ", $1, $2}' "{{ ROOT }}/rust/tools.lock")"

# The swipl shim shadows any system copy; CI's corpus jobs run the digest-pinned swipl:11.0.4 container,
# its rust job this recipe. Shims: swipl → this prefix, python3 → uv cpython 3.15 where uv supplies it
# (scratch + archived migration scripts only); .pin = tarball sha256. 10.0 names the xpce package set GUI.
# SWI-Prolog 11.0.4: digest-verified source build into the toolchain dir (idempotent).
swipl:
    #!/usr/bin/env bash
    set -euo pipefail
    T="{{ TOOLCHAIN }}"; v=11.0.4; sha=d25db049f58846c5c3faed19501c0c004d13c568ac5b6e1798357efac6690bb6
    P="$T/swipl-$v"; tgz="$T/dl/swipl-$v.tar.gz"; mkdir -p "$T/dl" "$T/bin"
    if [ ! -x "$P/bin/swipl" ] || [ "$(cat "$P/.pin" 2>/dev/null)" != "$sha" ]; then
        printf '%s  %s\n' "$sha" "$tgz" | sha256sum -c --quiet >/dev/null 2>&1 \
            || curl -sSL --fail --retry 3 -o "$tgz" "https://www.swi-prolog.org/download/stable/src/swipl-$v.tar.gz"
        printf '%s  %s\n' "$sha" "$tgz" | sha256sum -c --quiet
        b=$(mktemp -d "$T/swipl-build.XXXXXX"); trap 'rm -rf "$b"' EXIT
        tar -xzf "$tgz" -C "$b"
        step() { log=$1; shift; "$@" > "$b/$log" 2>&1 || { tail -n 30 "$b/$log" >&2; exit 1; }; }
        step cmake.log cmake -S "$b/swipl-$v" -B "$b/build" -G Ninja -DCMAKE_BUILD_TYPE=Release \
            -DCMAKE_INSTALL_PREFIX="$P" -DINSTALL_DOCUMENTATION=OFF \
            -DSWIPL_PACKAGES_JAVA=OFF -DSWIPL_PACKAGES_GUI=OFF -DSWIPL_PACKAGES_ODBC=OFF
        step build.log ninja -C "$b/build"
        rm -rf "$P"; step install.log ninja -C "$b/build" install
        printf '%s\n' "$sha" > "$P/.pin"
    fi
    ln -sfn "../swipl-$v/bin/swipl" "$T/bin/swipl"
    if py=$(uv python find 3.15 2>/dev/null); then ln -sfn "$py" "$T/bin/python3"; fi
    # Probes run as assignments: set -e ignores a failed command substitution inside an argument.
    ver=$("$T/bin/swipl" --version)
    echo "swipl: ok $ver"

# Crate bump: <crate> at <version> in every Cargo.lock holding it + rust/vendor/ + trust re-pin; then `just rust`.
bump-crate crate version: (_relock crate version)

# Cargo runs from cwd `/` (as in `outdated`), so the vendored-source and offline configs stay out
# without edits, under the pinned rustc whose cargo produced rust/vendor/ (one tree for the gate's
# two workspaces; rust/ckc-fuzz reads crates.io). Escape rows come from member sources, which a relock leaves alone. CKC_BIN = prebuilt binary.
# Relock <crate> at <version>, revendor, re-pin trust (deps-allowlist + spec-manifest).
_relock crate version:
    #!/usr/bin/env bash
    set -euo pipefail
    R="{{ ROOT }}/rust"
    tc=$(awk -F'\t' '$1 == "rustc_toolchain" {print $2}' "$R/verus.lock")
    [ -n "$tc" ] || { echo "bump: no rustc_toolchain in rust/verus.lock" >&2; exit 2; }
    export RUSTUP_TOOLCHAIN=$tc
    # Own pins follow upstream (user ruling): a member's `=` requirement on the crate moves with it.
    for toml in "$R/Cargo.toml" "$R"/*/Cargo.toml; do
        grep -qE '^{{ crate }} = (\{ *version = )?"=' "$toml" || continue
        sed -i -E 's/^({{ crate }} = (\{ *version = )?")=[^"]*"/\1={{ version }}"/' "$toml"
    done
    n=0
    for ws in "$R" "$R/ckc-kani-harness" "$R/ckc-fuzz"; do
        grep -qx 'name = "{{ crate }}"' "$ws/Cargo.lock" || continue
        (cd / && cargo update -q --manifest-path "$ws/Cargo.toml" -p "{{ crate }}" --precise "{{ version }}")
        n=$((n + 1))
    done
    [ "$n" -gt 0 ] || { echo "bump: {{ crate }} is in no Cargo.lock" >&2; exit 2; }
    (cd / && cargo vendor -q --locked --manifest-path "$R/Cargo.toml" --sync "$R/ckc-kani-harness/Cargo.toml" "$R/vendor" > /dev/null)
    escape=$(sha256sum < "$R/trust/escape-allowlist.tsv")
    cd "{{ ROOT }}"
    bin="${CKC_BIN:-}"
    if [ -z "$bin" ]; then just build > /dev/null; bin="$R/target/release/ckc"; fi
    "$bin" trust-audit --write rust
    [ "$(sha256sum < "$R/trust/escape-allowlist.tsv")" = "$escape" ] || { echo "bump: escape-allowlist changed" >&2; exit 1; }

# A pin = a stable `release/<version>` tag: the Monday cron rebuilds the rolling tag into one, and every
# push to verus main deletes the rolling assets. Rows: GitHub release asset name + `digest` + URL, the tag
# commit's rust-toolchain.toml channel + source/vstd version, that channel's manifest sha256 (its published
# .sha256, checked against the download) + each installed component's xz_url + xz_hash, Z3 = the bundled z3's
# version; rust-toolchain.toml, the vstd pin + kani.lock bootstrap rows follow; `just tools` installs the
# release; the vstd family relocks.
# Verus bump: repin to the stable release <tag> (e.g. release/0.2026.10.04.426d8b0); then `just rust`.
bump-verus tag:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    fail() { echo "bump-verus: $*" >&2; exit 1; }
    tag="{{ tag }}"; enc=${tag//\//%2F}; api=https://api.github.com/repos/verus-lang/verus
    [[ "$tag" =~ ^release/0\.[0-9]{4}\.[0-9]{2}\.[0-9]{2}\.[0-9a-f]{7}$ ]] || fail "not a stable release tag: $tag"
    tok="${GITHUB_TOKEN:-${GH_TOKEN:-}}"
    get() { curl -sSfL --retry 3 --max-time 60 --proto '=https' -A lock-bump \
        ${tok:+-H "Authorization: Bearer $tok"} "$@"; }
    rel=$(get "$api/releases/tags/$enc")
    [ "$(jq -r .prerelease <<< "$rel")" = false ] || fail "$tag is a prerelease"
    asset=$(jq -r '[.assets[] | select(.name | endswith("-x86-linux.zip"))][0].name // empty' <<< "$rel")
    sha=$(jq -r --arg a "$asset" '.assets[] | select(.name == $a) | .digest // empty' <<< "$rel" | sed -n 's/^sha256://p')
    ref=$(get "$api/git/ref/tags/$tag" | jq -r '.object.type + " " + .object.sha')
    case "$ref" in "tag "*) commit=$(get "$api/git/tags/${ref#tag }" | jq -r .object.sha) ;; *) commit=${ref#commit } ;; esac
    file() { get "$api/contents/$1?ref=$commit" | jq -r .content | base64 -d; }
    channel=$(file rust-toolchain.toml | sed -n 's/^channel = "\(.*\)"$/\1/p')
    vstd=$(file source/vstd/Cargo.toml | sed -n '0,/^version = /s/^version = "\(.*\)"$/\1/p')
    for x in asset sha commit channel vstd; do [ -n "${!x}" ] || fail "no $x for $tag"; done
    # Upstream strings reach sed + the lock rows: each must match its strict shape before any write.
    [[ "$asset" =~ ^verus-[0-9a-z.]+-x86-linux\.zip$ ]] || fail "unexpected asset name: $asset"
    [[ "$sha" =~ ^[0-9a-f]{64}$ ]] || fail "unexpected asset digest: $sha"
    [[ "$commit" =~ ^[0-9a-f]{40}$ ]] || fail "unexpected tag commit: $commit"
    [[ "$channel" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "unexpected rust-toolchain channel: $channel"
    [[ "$vstd" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z]+)*$ ]] || fail "unexpected vstd version: $vstd"
    tc="$channel-x86_64-unknown-linux-gnu"
    # The channel manifest pins each component's hash (rustup checks every file against it): its sha256 +
    # the xz_url + xz_hash of each component `just tools` installs = verus.lock rows.
    man_url="https://static.rust-lang.org/dist/channel-rust-$channel.toml"
    man_sha=$(get "$man_url.sha256" | cut -d' ' -f1)
    [[ "$man_sha" =~ ^[0-9a-f]{64}$ ]] || fail "unexpected manifest digest: $man_sha"
    w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
    get -o "$w/manifest.toml" "$man_url"
    [ "$(sha256sum < "$w/manifest.toml" | cut -d' ' -f1)" = "$man_sha" ] || fail "manifest digest mismatch: $man_url"
    g=${tc#*-}; rows=""
    for c in "rustc $g" "rust-std $g" "rust-std x86_64-unknown-linux-musl" "cargo $g" "clippy-preview $g" "rustfmt-preview $g"; do
        row=$(awk -v s="[pkg.${c% *}.target.${c#* }]" '$0 == s {f = 1; next} /^\[/ {f = 0}
            f && /^xz_url = / {u = $3} f && /^xz_hash = / {h = $3} END {gsub(/"/, "", u); gsub(/"/, "", h); print u "\t" h}' "$w/manifest.toml")
        [[ "$row" =~ ^https://static\.rust-lang\.org/dist/[0-9]{4}-[0-9]{2}-[0-9]{2}/[A-Za-z0-9._-]+\.tar\.xz$'\t'[0-9a-f]{64}$ ]] \
            || fail "unexpected manifest entry for $c: $row"
        rows+="rust_component"$'\t'"$row"$'\n'
    done
    set_row() { # lock key value: replace the value of an existing key row
        [ -n "$3" ] || fail "empty $2"
        grep -q "^$2"$'\t' "$1" || fail "$1 has no $2 row"
        K="$2" V="$3" awk -F'\t' -v OFS='\t' '$1 == ENVIRON["K"] {$2 = ENVIRON["V"]} 1' "$1" > "$1.new"; mv "$1.new" "$1"
    }
    set_row rust/verus.lock verus_release "$tag"
    set_row rust/verus.lock verus_asset "$asset"
    set_row rust/verus.lock verus_asset_sha256 "$sha"
    set_row rust/verus.lock verus_asset_url "https://github.com/verus-lang/verus/releases/download/$enc/$asset"
    set_row rust/verus.lock rustc_toolchain "$tc"
    set_row rust/verus.lock rust_manifest_url "$man_url"
    set_row rust/verus.lock rust_manifest_sha256 "$man_sha"
    R="$rows" awk '$1 == "rust_component" {next} {print} $1 == "rust_manifest_sha256" {printf "%s", ENVIRON["R"]}' \
        rust/verus.lock > rust/verus.lock.new; mv rust/verus.lock.new rust/verus.lock
    sed -i "s/^channel = \".*\"$/channel = \"$channel\"/" rust/rust-toolchain.toml
    sed -i "s/^vstd = \"=.*\"$/vstd = \"=$vstd\"/" rust/Cargo.toml
    just tools > /dev/null
    # Probes run as assignments: set -e ignores a failed command substitution inside an argument.
    z3=$("{{ TOOLCHAIN }}/verus-x86-linux/z3" --version | awk '{print $3}')
    brv=$("$RUSTUP_HOME/toolchains/$tc/bin/rustc" --version)
    set_row rust/verus.lock z3_version "$z3"
    set_row rust/kani.lock bootstrap_rustc_toolchain "$tc"
    set_row rust/kani.lock bootstrap_rustc_version "$brv"
    just _relock vstd "$vstd"
    echo "bump-verus: $tag commit=${commit:0:10} rustc=$channel vstd=$vstd"

# kani.lock rows: tag commit (GitHub ref API), bundle = release asset `digest`, installer crate checksum
# (crates.io) + its Cargo.lock sha256 + one vendor_crate row per registry package (lock order), the
# nightly or beta its rust-toolchain.toml names (channel manifest sha256 = the published .sha256; component
# xz_hash; rustc version), CBMC + Kissat = the bundle binaries' --version, bootstrap rows = the
# verus.lock rustc as installed. Downloads land in the toolchain's kani/dl, which bootstrap.sh reuses.
# Kani bump: rewrite rust/kani.lock for Kani <version> (e.g. 0.68.0); then `just kani` + the Q1 trigger rerun.
bump-kani version:
    #!/usr/bin/env bash
    set -euo pipefail
    fail() { echo "bump-kani: $*" >&2; exit 1; }
    v="{{ version }}"; tag="kani-$v"; L="{{ ROOT }}/rust/kani.lock"; DL="{{ TOOLCHAIN }}/kani/dl"; host=x86_64-unknown-linux-gnu
    mkdir -p "$DL"; w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
    tok="${GITHUB_TOKEN:-${GH_TOKEN:-}}"; api=https://api.github.com/repos/model-checking/kani
    get() { curl -sSfL --retry 3 --max-time 600 --proto '=https' -A lock-bump "$@"; }
    hub() { get ${tok:+-H "Authorization: Bearer $tok"} "$api/$1"; }
    fetch() { # asset url sha256 → $DL/asset, digest-verified
        [ -f "$DL/$1" ] && [ "$(sha256sum < "$DL/$1" | cut -d' ' -f1)" = "$3" ] && return
        get -o "$w/$1" "$2"; [ "$(sha256sum < "$w/$1" | cut -d' ' -f1)" = "$3" ] || fail "digest mismatch: $1"
        mv "$w/$1" "$DL/$1"
    }
    ref=$(hub "git/ref/tags/$tag" | jq -r '.object.type + " " + .object.sha')
    case "$ref" in "tag "*) commit=$(hub "git/tags/${ref#tag }" | jq -r .object.sha) ;; *) commit=${ref#commit } ;; esac
    bundle="kani-$v-$host.tar.gz"; rel=$(hub "releases/tags/$tag")
    bundle_url=$(jq -r --arg a "$bundle" '.assets[] | select(.name == $a) | .browser_download_url' <<< "$rel")
    bundle_sha=$(jq -r --arg a "$bundle" '.assets[] | select(.name == $a) | .digest // empty' <<< "$rel" | sed -n 's/^sha256://p')
    inst="kani-verifier-$v.crate"; inst_url="https://static.crates.io/crates/kani-verifier/$inst"
    inst_sha=$(get "https://crates.io/api/v1/crates/kani-verifier/$v" | jq -r '.version.checksum // empty')
    for x in commit bundle_url bundle_sha inst_sha; do [ -n "${!x}" ] || fail "no $x for $tag"; done
    fetch "$inst" "$inst_url" "$inst_sha"
    tar -xzf "$DL/$inst" -C "$w"; src="$w/kani-verifier-$v"
    channel=$(sed -n 's/^channel = "\(.*\)"$/\1/p' "$src/rust-toolchain.toml")
    [[ "$channel" =~ ^(nightly|beta)-([0-9]{4}-[0-9]{2}-[0-9]{2})$ ]] || fail "channel '$channel' of $tag"
    manifest="channel-rust-${BASH_REMATCH[1]}.toml"; man_url="https://static.rust-lang.org/dist/${BASH_REMATCH[2]}/$manifest"
    man_sha=$(get "$man_url.sha256" | cut -d' ' -f1)
    fetch "$manifest" "$man_url" "$man_sha"
    section() { # TOML table header → its `key = "value"` lines as key<TAB>value
        awk -v s="[$1]" '$0 == s {f = 1; next} /^\[/ {f = 0} f && / = "/ {k = $1; sub(/^[^"]*"/, ""); sub(/"$/, ""); print k "\t" $0}' \
            "$DL/$manifest"
    }
    fetch "$bundle" "$bundle_url" "$bundle_sha"
    tar -xzf "$DL/$bundle" -C "$w" "kani-$v/bin/cbmc" "kani-$v/bin/kissat"
    # Probes run as assignments: set -e ignores a failed command substitution inside an argument.
    cbmc=$("$w/kani-$v/bin/cbmc" --version | awk '{print $1}')
    kissat=$("$w/kani-$v/bin/kissat" --version)
    rustc_v=$(section pkg.rustc | awk -F'\t' '$1 == "version" {print $2}')
    lock_sha=$(sha256sum < "$src/Cargo.lock" | cut -d' ' -f1)
    tc=$(awk -F'\t' '$1 == "rustc_toolchain" {print $2}' "{{ ROOT }}/rust/verus.lock")
    brv=$("$RUSTUP_HOME/toolchains/$tc/bin/rustc" --version) || fail "rustc $tc missing: run just tools"
    for x in cbmc kissat rustc_v tc; do [ -n "${!x}" ] || fail "no $x for $tag"; done
    {
        sed -n '/^#/p' "$L"
        printf '%s\t%s\n' kani_version "$v" kani_tag "$tag" kani_commit "$commit" host "$host" \
            bootstrap_rustc_toolchain "$tc" bootstrap_rustc_version "$brv" \
            installer_asset "$inst" installer_url "$inst_url" installer_sha256 "$inst_sha" installer_cargo_lock_sha256 "$lock_sha" \
            bundle_asset "$bundle" bundle_url "$bundle_url" bundle_sha256 "$bundle_sha" \
            rust_channel "$channel" rustc_version "rustc $rustc_v" \
            rust_manifest_asset "$manifest" rust_manifest_url "$man_url" rust_manifest_sha256 "$man_sha"
        for c in rustc rust-std cargo; do
            u=$(section "pkg.$c.target.$host" | awk -F'\t' '$1 == "xz_url" {print $2}')
            h=$(section "pkg.$c.target.$host" | awk -F'\t' '$1 == "xz_hash" {print $2}')
            printf '%s\t%s\n' "${c//-/_}_component_asset" "${u##*/}" "${c//-/_}_component_url" "$u" "${c//-/_}_component_sha256" "$h"
        done
        printf '%s\t%s\n' cbmc_version "$cbmc" kissat_version "$kissat"
        awk '/^\[\[package\]\]/ {n = v = ""} /^name = / {n = $3} /^version = / {v = $3}
            /^checksum = / {s = $3; gsub(/"/, "", n); gsub(/"/, "", v); gsub(/"/, "", s); print "vendor_crate\t" n "\t" v "\t" s}' "$src/Cargo.lock"
    } > "$w/kani.lock"
    empty=$(awk -F'\t' '!/^#/ && ($2 == "" || $NF == "")' "$w/kani.lock")
    [ -z "$empty" ] || fail "empty field in generated lock: $empty"
    mv "$w/kani.lock" "$L"
    echo "bump-kani: $tag commit=${commit:0:10} $channel"

# tools.lock row from the release: GitHub → the row's tag + asset name with the version swapped,
# sha256 = the release asset `digest`, URL = its download URL; rustup-init → the archive URL for the
# version + its published .sha256; node → the version swapped + nodejs.org's SHASUMS256.txt;
# chrome-headless-shell (Chrome for Testing publishes no sha256) → the version swapped, the GCS
# object md5 checks the download, whose sha256 becomes the row's. The asset downloads into the
# toolchain's dl/ (the cache `just tools` reuses) and must match before the row changes.
# Tool bump: rewrite the rust/tools.lock row of <tool> for <version> (e.g. zizmor 1.31.0); then `just rust`.
bump-tool tool version:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    fail() { echo "bump-tool: $*" >&2; exit 1; }
    L=rust/tools.lock t="{{ tool }}" v="{{ version }}" DL="{{ TOOLCHAIN }}/dl" sha='' md5=''
    row=$(awk -F'\t' -v t="$t" 'NR > 1 && $1 == t' "$L")
    [ -n "$row" ] || fail "no $t row in $L"
    IFS=$'\t' read -r _ old asset _ url <<< "$row"
    tok="${GITHUB_TOKEN:-${GH_TOKEN:-}}"
    get() { curl -sSfL --retry 3 --max-time 300 --proto '=https' -A lock-bump "$@"; }
    case "$url" in
        https://github.com/*/releases/download/*)
            repo=$(cut -d/ -f4-5 <<< "$url") tag=$(cut -d/ -f8 <<< "$url")
            [[ "$tag" == *"$old" ]] || fail "tag $tag does not end in $old"
            tag=${tag%"$old"}$v asset=${asset//"$old"/$v}
            rel=$(get ${tok:+-H "Authorization: Bearer $tok"} "https://api.github.com/repos/$repo/releases/tags/$tag")
            sha=$(jq -r --arg a "$asset" '.assets[] | select(.name == $a) | .digest // empty' <<< "$rel" | sed -n 's/^sha256://p')
            url=$(jq -r --arg a "$asset" '.assets[] | select(.name == $a) | .browser_download_url // empty' <<< "$rel") ;;
        https://static.rust-lang.org/rustup/archive/*)
            url=${url/"/archive/$old/"/"/archive/$v/"}
            sha=$(get "$url.sha256" | cut -d' ' -f1) ;;
        https://nodejs.org/dist/*)
            url=${url//"$old"/$v} asset=${asset//"$old"/$v}
            sha=$(get "${url%/*}/SHASUMS256.txt" | awk -v a="$asset" '$2 == a {print $1}') ;;
        https://storage.googleapis.com/chrome-for-testing-public/*)
            url=${url//"$old"/$v} obj=${url#https://storage.googleapis.com/chrome-for-testing-public/}
            md5=$(get "https://storage.googleapis.com/storage/v1/b/chrome-for-testing-public/o/${obj//\//%2F}" \
                | jq -r '.md5Hash // empty' | base64 -d | od -An -tx1 | tr -d ' \n') ;;
        *) fail "no release source for $url" ;;
    esac
    if ! { [[ -n "$url" ]] && { [[ "$sha" =~ ^[0-9a-f]{64}$ ]] || [[ "$md5" =~ ^[0-9a-f]{32}$ ]]; }; }; then
        fail "no $asset with a digest for $t $v"
    fi
    mkdir -p "$DL"; w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
    get -o "$w/$asset" "$url"
    got=$(sha256sum < "$w/$asset" | cut -d' ' -f1)
    if [ -n "$md5" ]; then
        [ "$(md5sum < "$w/$asset" | cut -d' ' -f1)" = "$md5" ] || fail "digest mismatch: $asset"
        sha=$got
    fi
    [ "$got" = "$sha" ] || fail "digest mismatch: $asset"
    mv "$w/$asset" "$DL/$asset"
    T="$t" V="$v" A="$asset" S="$sha" U="$url" awk -F'\t' -v OFS='\t' \
        '$1 == ENVIRON["T"] {$2 = ENVIRON["V"]; $3 = ENVIRON["A"]; $4 = ENVIRON["S"]; $5 = ENVIRON["U"]} 1' "$L" > "$w/tools.lock"
    mv "$w/tools.lock" "$L"
    just tools > /dev/null
    echo "bump-tool: $t $old → $v"

# Reformat the workspace (verusfmt inside verus!, rustfmt outside).
fmt:
    cd "{{ ROOT }}/rust" && find ckc-spec/src ckc-kernel/src ckc/src ckc/tests -name '*.rs' -print0 | sort -z | xargs -0 verusfmt --edition 2024

[doc("Check the workspace format (verusfmt inside verus!, rustfmt outside).")]
fmt-check:
    cd "{{ ROOT }}/rust" && find ckc-spec/src ckc-kernel/src ckc/src ckc/tests -name '*.rs' -print0 | sort -z | xargs -0 verusfmt --edition 2024 --check
    @echo "gate: fmt ok"

[doc("Lint every workspace target; a warning fails the step.")]
clippy:
    cd "{{ ROOT }}/rust" && cargo clippy --workspace --locked --offline --all-targets -q -- -D warnings
    @echo "gate: clippy ok"

# Verus gate: verifier canary, then every first-party crate verified under --no-cheating.
verify:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}/rust"
    # The pinned verifier must reject every known false proof first.
    bash "{{ ROOT }}/rust/verus-canary/run.sh" "{{ TOOLCHAIN }}/verus-x86-linux/verus"
    # The verifier flag goes to the workspace's crates alone (`roots`): vstd axiomatizes std and cannot
    # take --no-cheating. Cargo can keep an unchanged crate's result from a run under other flags, so
    # the first-party crates are cleaned to force the check.
    cargo clean -p ckc-spec -p ckc-kernel --locked --offline
    # Verus-pass lints reach no other gate (clippy builds with ghost code
    # erased), so any first-party warning line fails here; color stays off so
    # each diagnostic line starts with its `warning` prefix.
    log="{{ ROOT }}/rust/target/verify.log"
    mkdir -p "${log%/*}"
    CARGO_TERM_COLOR=never cargo verus verify --workspace --locked --offline --fwd-verus-args-to roots -- --no-cheating 2>&1 | tee "$log"
    n=$(grep -c '^warning' "$log") || [ $? -eq 1 ]
    if [ "$n" != 0 ]; then echo "verify: $n warning lines" >&2; exit 1; fi
    echo "gate: verify ok"

[doc("Build the release ckc program.")]
build:
    cd "{{ ROOT }}/rust" && cargo build --release --locked --offline -q
    @echo "gate: build ok"

# The swipl:11.0.4 image (Debian glibc 2.41) cannot load the runner's glibc-2.43 build.
# Static musl ckc = the binary of the CI container jobs.
# Panic locations name the vendored crates by absolute path; remapping the checkout path keeps
# it out of the binary, and the pinned toolchain's rust-lld links it (the host `cc` adds its
# own build-id + layout), so every checkout of a commit builds the same bytes on any host.
[doc("Build the static ckc program for the CI containers.")]
build-static:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}/rust"
    sysroot=$(rustc --print sysroot)
    CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER="$sysroot/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld" \
    CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_RUSTFLAGS="--remap-path-prefix={{ ROOT }}=cnl-ckc -C linker-flavor=ld.lld" \
        cargo build --release --locked --offline -q -p ckc --target x86_64-unknown-linux-musl
    bin=target/x86_64-unknown-linux-musl/release/ckc
    # Each inspection is a checked assignment: inside an `if`, a failed readelf (or a
    # grep -q that quits early, SIGPIPE under pipefail) reads as "no match" = green.
    prog=$(readelf -lW "$bin"); dyn=$(readelf -dW "$bin")
    if grep -q INTERP <<< "$prog" || grep -q NEEDED <<< "$dyn"; then
        echo "build-static: $bin is dynamically linked" >&2; exit 1
    fi
    rc=0; grep -qF "{{ ROOT }}" "$bin" || rc=$?
    case $rc in
        0) echo "build-static: $bin holds the checkout path {{ ROOT }}" >&2; exit 1 ;;
        1) ;;
        *) echo "build-static: cannot search $bin for the checkout path (grep rc $rc)" >&2; exit 1 ;;
    esac
    echo "gate: build-static ok"

# The published files of a candidate or release (docs/REFERENCE.md § Releasing; user rulings in
# spec Decisions Publication scope): `ckc dist build` names the archive, its bag + its sidecar
# after the source commit; the published copy carries the tag identifier ⇒ its sidecar is written
# anew for that name (ckc's names the bag file, which `sha256sum -c` beside the download misses).
# Both arguments arrive as environment variables (`$`), never spliced into the script; the
# identifier reaches a file name ⇒ its shape is checked first. Sidecar staged in $work, then
# installed (never written through a link in dest). CKC_BIN names a prebuilt binary. Prints the
# sidecar line `<sha256>  <file>` for the notes. The archive holds HEAD's bytes ⇒ a tree that differs
# from HEAD is refused: `ckc check` counts the decisions of the tree, an uncommitted one among them.
[doc("Write the knowledge-base archive of tag <identifier> as <dest>/cnl-ckc-kb-only-<date>[-rc.<n>].tar.gz, with its .sha256 file.")]
release-kb $identifier $dest="dist":
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    id="${identifier:?}" out="${dest:?}"
    [[ "$id" =~ ^kb-[0-9]{4}-[0-9]{2}-[0-9]{2}(\.[0-9]+)?(-rc\.[0-9]+)?$ ]] || { echo "release-kb: identifier must be kb-YYYY-MM-DD[.<n>][-rc.<n>]" >&2; exit 2; }
    status=$(git status --porcelain --untracked-files=all)
    [ -z "$status" ] || { echo "release-kb: working tree differs from HEAD (commit first)" >&2; exit 2; }
    bin="${CKC_BIN:-}"
    if [ -z "$bin" ]; then just build >/dev/null; bin="{{ ROOT }}/rust/target/release/ckc"; fi
    work=$(mktemp -d)
    trap 'rm -rf "$work"' EXIT
    "$bin" dist build "$work" >&2
    shopt -s nullglob
    bags=("$work"/cnl-ckc-kb-g*.tar.gz)
    [ "${#bags[@]}" -eq 1 ] || { echo "release-kb: ckc dist build wrote ${#bags[@]} archives, expected 1" >&2; exit 2; }
    name="cnl-ckc-kb-only-${id#kb-}.tar.gz"
    mkdir -p "$out"
    install -m 0644 "${bags[0]}" "$out/$name"
    (cd "$out" && sha256sum "$name") > "$work/$name.sha256"
    install -m 0644 "$work/$name.sha256" "$out/$name.sha256"
    cat "$out/$name.sha256"

[doc("Run the trust audit: escape tokens, dependency set, trusted-surface pins.")]
trust: build
    cd "{{ ROOT }}" && rust/target/release/ckc trust-audit

# Summary lines only: totals + the 5 slowest test binaries; a failing run also prints each failed
# binary, each binary that started without a result line, its panics + failure lists and cargo's
# own error lines: a binary killed by a signal or a harness error prints no panic and no `test
# result` line, so cargo's lines hold its cause. Every binary runs (`--no-fail-fast`), so one run
# reports every failing binary. Every run leaves its log in rust/target/test.log.
[doc("Run every test binary and report each failing one.")]
test:
    #!/usr/bin/env bash
    set -uo pipefail
    cd "{{ ROOT }}/rust" || exit 2
    mkdir -p target; log=target/test.log
    # cargo's status lines stay on, uncolored: each `Running` | `Doc-tests` line names the binary
    # whose `test result` line follows; libtest stays terse. No suite repeats a run from the memo.
    CKC_MEMO='' CARGO_TERM_COLOR=never cargo test --workspace --locked --offline --no-fail-fast -- --quiet > "$log" 2>&1; rc=$?
    awk '/^ +Running /{n=$NF; gsub(/[()]/, "", n); sub(/.*\//, "", n); sub(/-[0-9a-f]+$/, "", n); print "start", n}
        /^ +Doc-tests /{n="doc:" $2; print "start", n}
        /^test result/{t=$NF; sub(/s$/, "", t); printf "%s %s %s %s %s\n", t, n, $4, $6, $8}' "$log" > "$log.t"
    grep -v '^start ' "$log.t" | awk '{b++; p+=$3; f+=$4; i+=$5} END {printf "test: %d binaries, %d passed, %d failed, %d ignored\n", b, p, f, i}'
    grep -v '^start ' "$log.t" | sort -rn | head -5 | awk '{printf "test: slowest %s s %s (%d tests)\n", $1, $2, $3 + $4 + $5}'
    # A binary that ended without its result line ran no test that counts, whatever status it gave.
    lost=$(awk '$1 == "start" {if (n != "" && !d) print "test: no result line: " n; n = $2; d = 0; next} {d = 1}
        END {if (n != "" && !d) print "test: no result line: " n}' "$log.t")
    if [ "$rc" -eq 0 ] && [ -n "$lost" ]; then rc=1; fi
    if [ "$rc" -ne 0 ]; then
        awk '$1 != "start" && $4 > 0 {print "test: failed: " $2 " (" $4 " failed)"}' "$log.t"
        [ -z "$lost" ] || printf '%s\n' "$lost"
        grep -E -B2 -A12 'panicked|^failures:' "$log" | head -200
        grep -E "^error|process didn't exit successfully" "$log" | head -40
        echo "test: rc $rc, log kept at rust/$log"
    fi
    rm -f "$log.t"
    [ "$rc" -eq 0 ] && echo "gate: test ok"
    exit "$rc"

# Dependency audit: RustSec advisories, license allowlist, bans, sources (rust/deny.toml).
deny:
    cd "{{ ROOT }}/rust" && cargo-deny -L warn check
    @echo "gate: deny ok"

# Secret scan: full history, then unstaged and staged changes (.gitleaks.toml). Red input first: a made-up
# access token, written into a scratch repository alone, that each of the three scans must report.
[doc("Scan the history, the working files and the index for secrets.")]
secrets:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    scan() { gitleaks git --no-banner --redact -c "{{ ROOT }}/.gitleaks.toml" "$@" > /dev/null; }
    w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
    fixture() { GIT_CONFIG_GLOBAL=/dev/null git -C "$w" -c user.name=fixture -c user.email=fixture@localhost "$@"; }
    token() { printf 'token = "ghp_%s"\n' "$(printf '%s' "$1" | sha256sum | cut -c1-36)"; }
    fixture init -q; echo x > "$w/kept"; fixture add kept; fixture commit -q -m base
    red() { # name scan-option...: the scan reports the token that stands there
        local rc=0; scan "${@:2}" "$w" 2> /dev/null || rc=$?
        [ "$rc" = 1 ] || { echo "secrets: the red input passed: $1 (rc $rc)" >&2; exit 2; }
    }
    token working > "$w/kept"; red working --pre-commit
    fixture add kept; red index --staged
    fixture commit -q -m token; echo x > "$w/kept"; red history
    scan .; scan --pre-commit .; scan --staged .
    echo "gate: secrets ok"

# Workflow scan: zizmor's auditor persona over .github/ (offline audits; online audits too when GH_TOKEN is
# set). Red input first: a workflow that splices an issue's title into its shell.
[doc("Scan the workflows with zizmor (its online audits too when GH_TOKEN is set).")]
workflows:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    scan() { zizmor --no-progress --color never --persona auditor "$@"; }
    w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
    mkdir -p "$w/.github/workflows"
    # shellcheck disable=SC2016 # the red input's expression stays literal on purpose
    printf '%s\n' 'on: issues' 'jobs: {red: {runs-on: ubuntu-latest, steps: [{run: "echo ${{{{ github.event.issue.title }}"}]}}' > "$w/.github/workflows/red.yml"
    if out=$(scan --offline "$w/.github" 2>&1) || ! grep -q 'template-injection' <<< "$out"; then
        printf '%s\n' "$out" >&2; echo "workflows: the red input passed" >&2; exit 2
    fi
    if [ -n "${GH_TOKEN:-}" ]; then scan .github; else scan --offline .github; fi
    echo "gate: workflows ok"

# Shell scan: ShellCheck over every recipe body (tools/shell-recipes.awk renders `just --dump`; an
# interpolation renders as one word) + the repository's shell scripts = each tracked file that opens with a
# shell's `#!`, the archive + vendored sources apart; its own red input runs every time: an unquoted
# expansion must be flagged.
[doc("Check the recipe bodies and the shell scripts with ShellCheck.")]
shellcheck:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
    mkdir "$w/recipes"
    just --justfile "{{ justfile() }}" --dump | awk -v DIR="$w/recipes" -f tools/shell-recipes.awk
    git ls-files -z -- ':!.agent/archive' ':!vendor' ':!rust/vendor' > "$w/files"
    xargs -0 awk 'FNR == 1 && /^#!.*[\/ ](ba)?sh$/ {print FILENAME} {nextfile}' < "$w/files" > "$w/scripts"
    mapfile -t scripts < "$w/scripts"
    [ "${#scripts[@]}" -gt 0 ] || { echo "shellcheck: no tracked script" >&2; exit 2; }
    shellcheck "$w"/recipes/*.sh "${scripts[@]}"
    # shellcheck disable=SC2016 # the red input's `$x` stays literal on purpose
    printf '#!/usr/bin/env bash\nx="a b"\nrm -- $x\n' > "$w/red.sh"
    if shellcheck "$w/red.sh" > /dev/null; then echo "shellcheck: the unquoted red input passed" >&2; exit 2; fi
    echo "gate: shellcheck ok"

# JavaScript scan: ESLint (dynamic-code + DOM-sink rules, tools/eslint/eslint.config.mjs) over the
# review page's script (rust/ckc-spec/src/ui.rs script_html) + the browser probes, inside a scratch
# dir beside the pinned node_modules; its own red input runs every time: an innerHTML sink.
[doc("Check the review page script and the browser probes with ESLint.")]
eslint:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
    ln -s "{{ TOOLCHAIN }}/eslint/node_modules" "$w/node_modules"
    cp tools/eslint/eslint.config.mjs tools/*.mjs "$w/"
    awk '/^pub open spec fn script_html/ {f = 1} f && /^<\/script>"##@/ {exit} f && p {print} f && /r##"<script>$/ {p = 1}' \
        rust/ckc-spec/src/ui.rs > "$w/page.js"
    [ -s "$w/page.js" ] || { echo "eslint: no page script in rust/ckc-spec/src/ui.rs" >&2; exit 2; }
    lint() { (cd "$w" && "{{ TOOLCHAIN }}/bin/node" node_modules/eslint/bin/eslint.js --max-warnings 0 "$@"); }
    lint page.js ./*.mjs
    printf 'document.body.innerHTML = location.hash;\n' > "$w/red.js"
    if lint red.js > /dev/null 2>&1; then echo "eslint: the innerHTML red input passed" >&2; exit 2; fi
    echo "gate: eslint ok"

# Image scan (weekly, network): Trivy over the CI container image digest; a vulnerability with a
# fixed version at HIGH or CRITICAL fails it unless .trivyignore.yaml lists it (a reason + an
# expiry 30 days out; Trivy drops an expired entry, so the scan fails again). Red inputs first:
# alpine 3.9.6 by digest (known CVEs); the ignore list with every entry expired, which must
# report each listed CVE (an entry whose CVE no longer reaches the image = stale).
[doc("Scan the pinned CI container image with Trivy (network).")]
image-scan:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    img=$(grep -oE 'docker\.io/library/swipl:[0-9.]+@sha256:[0-9a-f]{64}' .github/workflows/ci.yml | sort -u)
    [ "$(printf '%s\n' "$img" | wc -l)" = 1 ] || { echo "image-scan: expected one container image in ci.yml" >&2; exit 2; }
    w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
    scan() { trivy image --quiet --cache-dir "$w" --image-src remote --scanners vuln --severity HIGH,CRITICAL --ignore-unfixed --exit-code 1 "$@"; }
    red=docker.io/library/alpine@sha256:65b3a80ebe7471beecbc090c5b2cdd0aafeaefa0715f8f12e40dc918a3a70e32
    if scan --format json --output "$w/red.json" "$red" 2> /dev/null || ! grep -q '"VulnerabilityID"' "$w/red.json"; then
        echo "image-scan: the known-vulnerable red input passed" >&2; exit 2
    fi
    # An entry names its purls + reason and expires at most 30 days from today; prints each that does not.
    short() {
        awk -v last="$(date -u -d '+30 days' +%F)" '
            function entry() { if (id != "" && !(purls && why && day != "" && day <= last)) print id }
            $1 == "-" { entry(); id = $3; if ($2 != "id:" || id == "") id = "(an entry without an id)"; purls = why = 0; day = "" }
            $1 == "purls:" { purls = 1 }
            $1 == "statement:" && NF > 1 { why = 1 }
            $1 == "expired_at:" { day = $2 }
            END { entry() }' "$1"
    }
    row() { printf -- '- id: %s\n  purls: [p]\n  statement:%s\n  expired_at:%s\n' "$@"; }
    { row good " why" " $(date -u +%F)"; row mute "" " $(date -u +%F)"; row late " why" " 9999-01-01"; row open " why" ""; } > "$w/short.yaml"
    [ "$(short "$w/short.yaml" | xargs)" = "mute late open" ] || { echo "image-scan: an ignore entry without a reason or an expiry passed" >&2; exit 2; }
    bad=$(short .trivyignore.yaml)
    [ -z "$bad" ] || { echo "image-scan: .trivyignore.yaml: no purls, reason or expiry within 30 days: ${bad//$'\n'/ }" >&2; exit 2; }
    ids=$(awk '$1 == "-" && $2 == "id:" {print $3}' .trivyignore.yaml)
    if [ -n "$ids" ]; then
        sed 's/^\( *expired_at:\).*/\1 2000-01-01/' .trivyignore.yaml > "$w/expired.yaml"
        if scan --ignorefile "$w/expired.yaml" --format json --output "$w/expired.json" "$img" 2> /dev/null; then
            echo "image-scan: the expired ignore list passed" >&2; exit 2
        fi
        for id in $ids; do
            grep -q "\"VulnerabilityID\": \"$id\"" "$w/expired.json" || { echo "image-scan: $id: its expired entry reports nothing (stale entry)" >&2; exit 2; }
        done
    fi
    scan --ignorefile .trivyignore.yaml "$img"
    echo "gate: image-scan ok"

# Advisories over the locks that `just deny` leaves out (weekly, network): cargo-deny (RustSec) over
# rust/ckc-fuzz + the Cargo.lock of the kani-verifier crate rust/kani.lock pins, npm audit (GitHub's
# advisories) over tools/eslint. Red inputs first, one per scanner: locks holding smallvec 0.6.13
# (RUSTSEC-2021-0003) + minimist 0.0.8 (GHSA-xvch-5gv4-984h; a development package, like every one
# tools/eslint locks, so a setting that leaves those out fails here).
[doc("Check the locked crates and npm packages outside rust/Cargo.lock for advisories (network).")]
lock-advisories:
    #!/usr/bin/env bash
    set -euo pipefail
    # cwd = the root: cargo reads .cargo/config.toml from there up, + rust/'s own points crates.io at rust/vendor.
    cd "{{ ROOT }}"
    row() { awk -F'\t' -v k="$1" '$1 == k {print $2}' rust/kani.lock; }
    # Outside rust/ no rust-toolchain.toml applies, and `just tools` installs rustup without a default.
    RUSTUP_TOOLCHAIN=$(awk -F'\t' '$1 == "rustc_toolchain" {print $2}' rust/verus.lock); export RUSTUP_TOOLCHAIN
    w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
    curl -sSfL --retry 3 --proto '=https' -o "$w/installer.crate" "$(row installer_url)"
    printf '%s  %s\n' "$(row installer_sha256)" "$w/installer.crate" | sha256sum -c --quiet
    tar -xzf "$w/installer.crate" -C "$w"
    src=$(find "$w" -maxdepth 1 -type d -name 'kani-verifier-*')
    printf '%s  %s\n' "$(row installer_cargo_lock_sha256)" "$src/Cargo.lock" | sha256sum -c --quiet
    crates() {
        cargo metadata --format-version 1 --locked --manifest-path "$1/Cargo.toml" > "$w/metadata.json"
        cargo-deny --manifest-path "$1/Cargo.toml" --metadata-path "$w/metadata.json" check advisories
    }
    npm=$(find "{{ TOOLCHAIN }}/node" -path '*lib/node_modules/npm/bin/npm-cli.js' | head -n 1)
    packages() { (cd "$1" && "{{ TOOLCHAIN }}/bin/node" "$npm" audit --package-lock-only); }
    red() { # scanner, its red input, the advisory it must name
        if ("$1" "$2") > "$w/red.log" 2>&1 || ! grep -q "$3" "$w/red.log"; then
            tail -n 5 "$w/red.log" >&2; echo "lock-advisories: $1: the vulnerable red input passed" >&2; exit 2
        fi
    }
    mkdir -p "$w/crates/src" "$w/packages"; : > "$w/crates/src/lib.rs"
    printf '[package]\nname = "red"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\nsmallvec = "=0.6.13"\n' > "$w/crates/Cargo.toml"
    cargo generate-lockfile -q --manifest-path "$w/crates/Cargo.toml"
    red crates "$w/crates" RUSTSEC-2021-0003
    printf '{"name":"red","version":"0.1.0","devDependencies":{"minimist":"0.0.8"}}\n' > "$w/packages/package.json"
    printf '{"name":"red","version":"0.1.0","lockfileVersion":3,"packages":{"":{"name":"red","version":"0.1.0","devDependencies":{"minimist":"0.0.8"}},"node_modules/minimist":{"version":"0.0.8","dev":true}}}\n' > "$w/packages/package-lock.json"
    red packages "$w/packages" GHSA-xvch-5gv4-984h
    crates "$src"
    crates rust/ckc-fuzz
    packages tools/eslint
    echo "gate: lock-advisories ok"

# Prints `pin current latest status [detail]`; rc 1 = drift (bump procedure: .claude/rules/toolchain.md),
# rc 2 = a failed or empty upstream answer or a failed dry run; CKC_OUTDATED_ROOT = tree holding rust/ (locks + manifests).
# held = a crate with a newer upstream version that cargo's resolver cannot select under the
# locked graph's requirements; `by` names its direct dependents in the locks.
# drift `pinned by` = a crate that only members' own `=` requirements hold (own pins follow upstream).
# Pin drift: every lock pin vs upstream latest (crates.io, GitHub releases, rustup).
outdated:
    #!/usr/bin/env bash
    set -uo pipefail
    O="{{ env('CKC_OUTDATED_ROOT', ROOT) }}"; R="$O/rust"
    pins=0 drift=0 held=0 errors=0
    for f in rust/{,ckc-kani-harness/,ckc-fuzz/}Cargo.{toml,lock} \
        rust/tools.lock rust/verus.lock rust/kani.lock justfile .github/workflows/ci.yml; do
        [ -s "$O/$f" ] || { echo "outdated: missing $O/$f" >&2; exit 2; }
    done
    tok="${GITHUB_TOKEN:-${GH_TOKEN:-}}"
    get() { curl -sSfL --retry 3 --max-time 60 -A lock-outdated "$@"; }
    latest_tag() { # owner/repo → tag of the latest GitHub release; nothing on a failed request
        local tag
        tag=$(if [ -n "$tok" ]; then get -H "Authorization: Bearer $tok" "https://api.github.com/repos/$1/releases/latest"
            else get "https://api.github.com/repos/$1/releases/latest"; fi | jq -r '.tag_name // empty') && printf '%s\n' "$tag"
    }
    tab=$'\t'
    report() { # pin current latest [status detail]
        pins=$((pins + 1))
        local latest=$3 status=${4:-drift} detail=${5:-}
        if [ -z "$latest" ]; then errors=$((errors + 1)) latest='?' status=error detail=
        elif [ "$2" = "$latest" ]; then status=ok detail=
        elif [ "$status" = held ]; then held=$((held + 1))
        else drift=$((drift + 1)); fi
        printf '%s\t%s\t%s\t%s%s\n' "$1" "$2" "$latest" "$status" "${detail:+$tab$detail}"
    }
    lockval() { awk -F'\t' -v k="$2" '$1==k{print $2}' "$R/$1"; }
    # Verifier family = one unit keyed on the Verus release: its rustc, Z3 and
    # vstd/verus_* crates move with it, never alone.
    report verus "$(lockval verus.lock verus_release)" "$(latest_tag verus-lang/verus)"
    for k in rustc_toolchain z3_version; do printf '%s\t%s\t-\tfollows verus\n' "$k" "$(lockval verus.lock "$k")"; done
    report kani "$(lockval kani.lock kani_version)" "$(latest_tag model-checking/kani | sed 's/^kani-//')"
    # SWI-Prolog (user ruling: drift tracked) = the swipl recipe's version vs swi-prolog.org's latest
    # stable (the 303 that `swipl-latest.tar.gz` answers), and the CI container's `version@digest` (one
    # value across its jobs) vs Docker Hub's digest of that latest version's tag.
    sv=$(grep -oE 'v=[0-9.]+; sha=[0-9a-f]{64}' "$O/justfile" | head -n 1 | sed 's/^v=//; s/;.*//')
    sl=$(get -I https://www.swi-prolog.org/download/stable/src/swipl-latest.tar.gz | tr -d '\r' \
        | sed -n 's|^[Ll]ocation: .*/swipl-\([0-9][0-9.]*\)\.tar\.gz$|\1|p' | tail -n 1) || sl=
    report swipl "${sv:-?}" "${sv:+$sl}"
    img=$(grep -oE 'docker\.io/library/swipl:[0-9.]+@sha256:[0-9a-f]{64}' "$O/.github/workflows/ci.yml" \
        | sed 's|^docker\.io/library/swipl:||' | sort -u | paste -sd' ' -)
    hub=
    if [ -n "$sl" ] && [[ "$img" =~ ^[0-9.]+@sha256:[0-9a-f]{64}$ ]]; then
        hub=$(get "https://hub.docker.com/v2/repositories/library/swipl/tags/$sl" | jq -r '.digest // empty') || hub=
    fi
    report swipl-image "${img:-?}" "${hub:+$sl@$hub}"
    while IFS=$'\t' read -r tool version _ _ url || [ -n "$tool" ]; do
        [ "$tool" = tool ] && continue
        case "$url" in
            https://github.com/*) latest=$(latest_tag "$(cut -d/ -f4-5 <<< "$url")" | sed 's/^v//') ;;
            https://static.rust-lang.org/rustup/*) latest=$(get https://static.rust-lang.org/rustup/release-stable.toml | sed -n "s/^version = '\(.*\)'$/\1/p") || latest= ;;
            https://nodejs.org/dist/*) latest=$(get https://nodejs.org/dist/index.json | jq -r '[.[].version | select(test("^v[0-9]+\\.[0-9]+\\.[0-9]+$")) | ltrimstr("v") | split(".") | map(tonumber)] | max | select(. != null) | map(tostring) | join(".")') || latest= ;;
            https://storage.googleapis.com/chrome-for-testing-public/*) latest=$(get https://googlechromelabs.github.io/chrome-for-testing/last-known-good-versions.json | jq -r '.channels.Stable.version // empty') || latest= ;;
            *) latest= ;;
        esac
        report "tool:$tool" "$version" "$latest"
    done < "$R/tools.lock"
    # Fixable = what `cargo update` would move: a dry run per workspace from cwd `/` with an
    # empty CARGO_HOME, so neither the vendored-source config nor a user config applies. Unpinned =
    # what it would move over a copy whose members' own `=` requirements are carets: a pin can hold a
    # crate that every other requirement would let go.
    tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
    mkdir "$tmp/free"
    if ! { tar -C "$R" --exclude=./target --exclude=./vendor --exclude='./*/target' -cf - . | tar -C "$tmp/free" -xf - &&
        find "$tmp/free" -name Cargo.toml -exec sed -i 's/"=\( *[0-9]\)/"^\1/g' {} +; }; then
        errors=$((errors + 1)); printf 'unpinned-copy\t-\t?\terror\n'
    fi
    fixable='' unpinned=''
    for tree in "$R" "$tmp/free"; do
        for m in {,ckc-kani-harness/,ckc-fuzz/}Cargo.toml; do
            if out=$(cd / && CARGO_HOME="$tmp/cargo" CARGO_TERM_COLOR=never RUSTUP_TOOLCHAIN="$(lockval verus.lock rustc_toolchain)" \
                cargo update --dry-run --manifest-path "$tree/$m" 2>&1); then
                # A row cargo would change: `name version to <v>` (Updating, Downgrading) or
                # `name version removed` (Removing = consolidated into another locked version).
                rows=$(sed -n -e 's/^ *\(Updating\|Downgrading\) \([^ ]*\) v\([^ ]*\) -> v\([^ ]*\).*/\2 \3 to \4/p' \
                    -e 's/^ *Removing \([^ ]*\) v\([^ ]*\).*/\1 \2 removed/p' <<< "$out")$'\n'
                if [ "$tree" = "$R" ]; then fixable+=$rows; else unpinned+=$rows; fi
            else
                errors=$((errors + 1)); printf 'cargo-update:%s\t-\t?\terror\n' "$m"
                # shellcheck disable=SC2001 # a per-line prefix has no parameter-expansion form
                sed 's/^/  /' <<< "$out" >&2
            fi
        done
    done
    # Requirements the workspace members declare (`member version crate req`, tab-separated, from
    # cargo metadata without resolution): own `=` pins follow upstream (user ruling), so a crate
    # held only by members pinning it with `=` reports drift.
    reqs=
    for m in {,ckc-kani-harness/,ckc-fuzz/}Cargo.toml; do
        if out=$(cd / && CARGO_HOME="$tmp/cargo" RUSTUP_TOOLCHAIN="$(lockval verus.lock rustc_toolchain)" \
            cargo metadata --format-version 1 --no-deps --offline --manifest-path "$R/$m" 2> "$tmp/err") &&
            rows=$(jq -r '.packages[] | .name as $p | .version as $v | .dependencies[] | [$p, $v, .name, .req] | @tsv' <<< "$out"); then
            reqs+=$rows$'\n'
        else
            errors=$((errors + 1)); printf 'cargo-metadata:%s\t-\t?\terror\n' "$m"; sed 's/^/  /' "$tmp/err" >&2
        fi
    done
    # Direct dependents per locked crate: `name version dependent`; an unqualified entry
    # names the one version of that crate in its own lock (pass 1 per lock).
    edges=$(for lock in "$R/"{,ckc-kani-harness/,ckc-fuzz/}Cargo.lock; do
        awk '
            /^\[\[package\]\]/ { n = ""; f = 0; next }
            /^name = / { n = $3; gsub(/"/, "", n); next }
            /^version = / { if (n != "") { v = $3; gsub(/"/, "", v); if (FNR == NR) only[n] = v }; next }
            FNR == NR { next }
            /^dependencies = \[/ { f = 1; next }
            f && /^\]/ { f = 0; next }
            f { d = $0; gsub(/^[ \t]*"|",?[ \t]*$/, "", d); split(d, a, " "); print a[1], (a[2] != "" ? a[2] : only[a[1]]), n " " v }
        ' "$lock" "$lock" || exit
    done | sort -u)
    while read -r name version; do
        case "$name" in
            vstd|verus_*) printf 'crate:%s\t%s\t-\tfollows verus\n' "$name" "$version"; continue ;;
        esac
        latest=$(get "https://crates.io/api/v1/crates/$name" | jq -r '.crate.max_stable_version // empty') || latest=
        moves() { awk -v n="$name" -v v="$version" '$1==n && $2==v {$1 = $2 = ""; sub(/^ +/, ""); print; exit}' <<< "$1"; }
        fix=$(moves "$fixable") free=$(moves "$unpinned")
        # Own pin = a member's requirement on the crate that starts `=`: it holds the crate where every
        # direct dependent is such a member, or where the unpinned run would move it.
        pin=$(awk -F'\t' -v n="$name" -v v="$version" -v free="$free" '
            FILENAME == ARGV[1] { if ($4 ~ /^=/) req[$1 " " $2 " " $3] = $4; next }
            { split($0, e, " ") }
            e[1] == n && e[2] == v { d++; r = req[e[3] " " e[4] " " n]; if (r != "") { k++; s = s (s != "" ? ", " : "") e[3] " " e[4] " (" r ")" } }
            END { if (k && (k == d || free != "")) print s }' <(printf '%s' "$reqs") <(printf '%s\n' "$edges"))
        if [ -n "$fix" ]; then report "crate:$name" "$version" "$latest" drift "$fix"
        elif [ -n "$pin" ]; then report "crate:$name" "$version" "$latest" drift "pinned by $pin"
        else
            by=$(awk -v n="$name" -v v="$version" '$1==n && $2==v {print $3 " " $4}' <<< "$edges" | paste -sd, - | sed 's/,/, /g')
            report "crate:$name" "$version" "$latest" held "by ${by:-the workspace}"
        fi
        sleep 1 # crates.io crawler policy: at most one request per second
    done < <(awk -F' = ' '$1=="name"{n=$2} $1=="version"{v=$2} $1=="source" && $2 ~ /crates\.io-index/{print n, v}' \
        "$R/"{,ckc-kani-harness/,ckc-fuzz/}Cargo.lock | tr -d '"' | sort -u)
    echo "outdated: $pins pins, $drift drift, $held held, $errors errors"
    [ "$errors" -eq 0 ] || exit 2
    [ "$drift" -eq 0 ] || exit 1

# Verifier canary: the Verus build rejects every known false proof + verifies every control
# (default = the pinned one, which `just verify` runs first).
[doc("Check that a Verus build rejects every known false proof (default: the pinned build).")]
canary verus=(TOOLCHAIN / "verus-x86-linux/verus"):
    bash "{{ ROOT }}/rust/verus-canary/run.sh" "{{ verus }}"

# Coverage-guided campaigns over the byte-level readers (contract fz; network: the crates of
# rust/ckc-fuzz's lock, checked against its checksums): <seconds> a target, one process a CPU, from the
# committed inputs. A reader's panic, a wrapped sum, an input of 10 s or of 2 GB = rc 1 + that input in
# base64 → its fix commits the input under rust/ckc-fuzz/corpus/<target>/, which `just test` replays.
# Control first: the `planted` target must be caught inside the same box, else rc 2. No sanitizer:
# the readers are safe Rust, + without one the pinned stable rustc builds the instrumentation.
[doc("Fuzz the byte-level readers for <seconds> a target (network).")]
fuzz seconds="300" *targets:
    #!/usr/bin/env bash
    set -euo pipefail
    # cwd = the root: cargo reads .cargo/config.toml from there up, + rust/'s own points crates.io at rust/vendor.
    cd "{{ ROOT }}"
    F=rust/ckc-fuzz T="{{ ROOT }}/rust/target/fuzz" H=x86_64-unknown-linux-gnu
    tc=$(awk -F'\t' '$1 == "rustc_toolchain" {print $2}' rust/verus.lock)
    export RUSTUP_TOOLCHAIN=$tc W="$T/runs" S="{{ seconds }}" C="$PWD/$F/corpus" B="$T/$H/release"
    [[ "$S" =~ ^[1-9][0-9]*$ ]] || { echo "fuzz: seconds: $S" >&2; exit 2; }
    read -ra targets <<< "{{ targets }}"
    [ "${#targets[@]}" -gt 0 ] || mapfile -t targets < <(ls "$C")
    cargo fmt --manifest-path "$F/Cargo.toml" --check
    cargo fetch -q --locked --manifest-path "$F/Cargo.toml"
    cargo fuzz build --fuzz-dir "$F" --sanitizer none --target "$H" --target-dir "$T"
    rm -rf "$W"
    campaign() { # target, its committed inputs, its directory $W/<name>/{log,crash-…}
        mkdir -p "$W/$3/new"
        exec "$B/$1" "$W/$3/new" "$C/$2" -max_total_time="$S" -timeout=10 -rss_limit_mb=2048 \
            -max_len=65536 -artifact_prefix="$W/$3/" > "$W/$3/log" 2>&1
    }
    # The control on every CPU: one run finds the plant after ~500,000 inputs, some only after 3,000,000.
    pids=() found=
    for i in $(seq "$(nproc)"); do campaign planted request "planted-$i" & pids+=($!); done
    while [ -z "$found" ] && [ -n "$(jobs -rp)" ]; do
        wait -n || true
        found=$(grep -l '^planted$' "$W"/planted-*/log | head -n 1) || true
    done
    kill "${pids[@]}" 2> /dev/null || true
    wait || true
    if [ -z "$found" ]; then
        tail -n 20 "$W/planted-1/log" >&2; echo "fuzz: no run of the planted target reached its panic (limit $S s)" >&2; exit 2
    fi
    for t in "${targets[@]}"; do
        # A `wait -n` can also return the status of a stopped control.
        while [ "$(jobs -rp | wc -l)" -ge "$(nproc)" ]; do wait -n || true; done
        { rc=0; (campaign "$t" "$t" "$t") || rc=$?; echo "$rc" > "$W/$t/rc"; } &
    done
    wait
    red=0
    for t in "${targets[@]}"; do
        echo "fuzz: $t rc $(cat "$W/$t/rc") $(grep '^#[0-9]' "$W/$t/log" | tail -n 1 | cut -c1-60)"
        [ "$(cat "$W/$t/rc")" != 0 ] || continue
        red=1; grep -v '^#[0-9]' "$W/$t/log" | tail -n 30
        for f in "$W/$t/"*-*; do [ ! -f "$f" ] || { echo "input $f:"; base64 -w 0 < "$f"; echo; }; done
    done
    [ "$red" = 0 ] || exit 1
    echo "gate: fuzz ok"

# Secondary bounded gate (Kani over the kernel's public exec surface;
# harnesses stay outside the Verus workspace). Bootstrap = rust/kani.lock.
[doc("Run the Kani harnesses over the kernel's public exec surface.")]
kani:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}/rust/ckc-kani-harness"
    cargo fmt --check
    cargo clippy --locked --offline --all-targets -q --target-dir "{{ ROOT }}/rust/target/kani-lint" -- -D warnings
    # Cargo reads .cargo/config.toml from cwd, not from --manifest-path; a failed
    # bootstrap must not hide behind `eval "$(...)"`.
    kani_env=$(CKC_TOOLCHAIN="{{ TOOLCHAIN }}" bash "{{ ROOT }}/rust/kani/bootstrap.sh" --env)
    eval "$kani_env"
    cargo metadata --locked --offline --format-version 1 --no-deps >/dev/null
    for harness in align_two_byte_domain reader_v1_check_small reader_v1_check_prefix_of_committed; do
        cargo-kani --manifest-path "{{ ROOT }}/rust/ckc-kani-harness/Cargo.toml" \
            --harness "harness::$harness" --exact --output-format terse \
            --target-dir "{{ ROOT }}/rust/target/kani"
    done
    echo "gate: kani ok"

# Late `ckc check` mutants (secondary gate; one full check each, so outside `just test`):
# sections after the SWI-Prolog stage. Each tests/check-mutants/late.tsv row mutates a
# fresh HEAD clone and must end on its pinned first violation (stderr when nonempty,
# else the last stdout line). CKC_BIN names a prebuilt binary.
[doc("Replay the late ckc check mutants (one full check each).")]
late-mutants:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    bin="${CKC_BIN:-}"
    if [ -z "$bin" ]; then just build >/dev/null; bin="{{ ROOT }}/rust/target/release/ckc"; fi
    bin=$(readlink -e "$bin")
    head=$(git rev-parse HEAD)
    table=tests/check-mutants/late.tsv
    [ "$(awk -F'\t' 'NR > 1 && NF == 2' "$table")" ] || { echo "late-mutants: no rows in $table" >&2; exit 2; }
    work=$(mktemp -d)
    trap 'rm -rf "$work"' EXIT
    fails=0 ran=0
    while IFS=$'\t' read -r name rc || [ -n "$name" ]; do
        [ "$name" = name ] && continue
        tree="$work/$name"
        git clone -q --shared --no-checkout "{{ ROOT }}" "$tree"
        git -C "$tree" checkout -q --detach "$head"
        case "$name" in
            nonfinite-anchor) sed -i 's/result(bogus)/result(other)/' \
                "$tree/tests/queries/green/trace-direct-rejects/trace-reject/result-shape.answers" ;;
            queries-fixture-pin) printf '\n' >> "$tree/tests/queries/red/bad-qid/expect" ;;
            red-expect-altered) printf '\n' >> "$tree/tests/red/ape_messages--definite-no-antecedent.expect" ;;
            red-ace-compiles) sed -i 's/^The doctor waits\.$/A doctor waits./' \
                "$tree/tests/red/ape_messages--definite-no-antecedent.ace" ;;
            *) echo "late-mutants: unknown row $name" >&2; exit 2 ;;
        esac
        changed=$(git -C "$tree" status --porcelain)
        [ -n "$changed" ] || { echo "late-mutants: $name mutation missed" >&2; exit 2; }
        got=0; (cd "$tree" && "$bin" check > "$work/$name.out" 2> "$work/$name.err") || got=$?
        if [ -s "$work/$name.err" ]; then first=$(cat "$work/$name.err"); else first=$(tail -n 1 "$work/$name.out"); fi
        ran=$((ran + 1))
        if [ "$got" = "$rc" ] && [ "$first" = "$(cat "tests/check-mutants/late/$name.expect")" ]; then
            echo "late-mutants: $name ok"
        else
            echo "late-mutants: $name rc $got first violation: $first" >&2
            fails=$((fails + 1))
        fi
    done < "$table"
    [ "$ran" -eq "$(awk 'NR > 1' "$table" | wc -l)" ] || { echo "late-mutants: ran $ran rows" >&2; exit 2; }
    [ "$fails" -eq 0 ] || exit 1
    echo "gate: late-mutants ok"

# A test that pins already-passing behavior earns credit once its run kills the mutants of the
# files it imports or calls (.agent/law/late.md `Engineering`). In place inside a disposable worktree
# of HEAD: copy mode would copy rust/ alone, while suites read repo fixtures outside it. Target
# words reach every cargo phase (the build phase otherwise compiles every test target);
# --no-config keeps the default operators; cargo metadata ignores --cargo-arg, so CARGO_NET_OFFLINE
# keeps it offline. `verus!` bodies yield no mutants (cargo-mutants skips macro calls). Positional
# arguments keep each file glob one argument: `{{ files }}` would re-split it at its spaces.
# Mutation run: <target> = cargo target selection [`-- <test-binary args>`], <files> rust/-relative;
# results → rust/target/mutants/<HEAD>/mutants.out/; rc = cargo-mutants' (2 = missed mutants).
[doc("Run cargo-mutants over <files> with the <target> tests.")]
[positional-arguments]
mutants target +files:
    #!/usr/bin/env bash
    set -euo pipefail
    sel=$1 filter=; shift
    cd "{{ ROOT }}"
    out="{{ ROOT }}/rust/target/mutants/$(git rev-parse --short HEAD)"
    git worktree remove --force "$out/tree" 2>/dev/null || true
    rm -rf "$out"; git worktree prune
    git worktree add -q --detach "$out/tree" HEAD
    trap 'git -C "{{ ROOT }}" worktree remove --force "$out/tree"' EXIT
    set -f # target words split unexpanded
    if [[ "$sel" == *" -- "* ]]; then filter=${sel#* -- } sel=${sel%% -- *}; fi
    args=()
    for a in $sel; do args+=("--cargo-arg=$a"); done
    for f in "$@"; do args+=(--file "$f"); done
    cd "$out/tree/rust"
    CARGO_NET_OFFLINE=true cargo mutants --in-place --no-config --cargo-arg=--locked --cargo-arg=--offline \
        "${args[@]}" --output "$out" ${filter:+-- -- $filter}

# Phone layout (n22): every `ckc ui render` page of HEAD, of the superseded-statement fixture
# tree tests/sup4-ui/mobile (contract sup4 D7) and of the green case
# tests/ui/green/superseded-spaceless-citation loads at 390 px in the pinned headless browser
# (tools/ui-mobile-probe.mjs under the pinned node). The recipe's own red inputs run every time:
# the render with its viewport meta stripped must fail on every page, with its narrow-screen
# table rule stripped, or that rule clipping its table, on at least one, the spaceless-citation pages
# without the notice wrap rule on at least one, and the records page of a decision whose name + comment
# are 120-character runs without its cells' wrap rule (contract rvk C5). Then the reading words (tools/ui-reading-probe.mjs, red
# without their handler and with their line hidden) + one decision that the
# browser submits to `ckc ui serve` (tools/ui-decision-probe.mjs, its red input inside). CKC_BIN names a
# prebuilt binary.
[doc("Check the phone layout, the reading words and the decision form in the pinned browser.")]
mobile:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    bin="${CKC_BIN:-}"
    if [ -z "$bin" ]; then just build >/dev/null; bin="{{ ROOT }}/rust/target/release/ckc"; fi
    w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
    "{{ TOOLCHAIN }}/bin/node" tools/cdp-pipe-test.mjs
    "{{ TOOLCHAIN }}/bin/node" tools/shards-test.mjs
    probe() { "{{ TOOLCHAIN }}/bin/node" tools/ui-mobile-probe.mjs "{{ TOOLCHAIN }}/bin/chrome-headless-shell" "$1"; }
    "$bin" ui render "$w/pages" >/dev/null
    probe "$w/pages"
    tree() { # copy + materialize a fixture tree (`.pl.in` → `.pl`, fresh review manifest)
        cp -a "$1" "$w/$2"
        while IFS= read -r -d '' input; do mv "$input" "${input%.in}"; done < <(find "$w/$2" -name '*.pl.in' -print0)
        "$bin" derive-review-manifest "$w/$2/guidelines/alpha" > "$w/$2/guidelines/alpha/audit/review-manifest.tsv"
    }
    tree tests/sup4-ui/mobile/tree superseded-tree
    "$bin" ui render "$w/superseded-pages" "$w/superseded-tree" >/dev/null
    probe "$w/superseded-pages"
    tree tests/ui/green/superseded-spaceless-citation/tree citation-tree
    "$bin" ui render "$w/citation-pages" "$w/citation-tree" >/dev/null
    probe "$w/citation-pages"
    tree tests/ui/green/verdicts/tree records-tree
    run=$(printf 'x%.0s' {1..120})
    printf 'stale\t%064d\t\trejected\t%s\t2026-03-01T00:00:00Z\t%s\n' 0 "$run" "$run" \
        >> "$w/records-tree/guidelines/alpha/audit/adjudication.tsv"
    "$bin" ui render "$w/records-pages" "$w/records-tree" >/dev/null
    probe "$w/records-pages"
    n=$(find "$w/pages" -name '*.html' | wc -l)
    red() { # name pages anchor min-bad [other]: the anchor sits on every page; stripped, or replaced, ≥ min-bad pages fail (rc 1)
        local m; m=$(find "$2" -name '*.html' | wc -l)
        cp -a "$2" "$w/$1"
        [ "$(grep -rlF -- "$3" "$w/$1" | wc -l)" = "$m" ] || { echo "mobile: $1: anchor missing from a page" >&2; exit 2; }
        find "$w/$1" -name '*.html' -exec sed -i "s|$3|${5:-}|" {} +
        ! grep -rqF -- "$3" "$w/$1" || { echo "mobile: $1: anchor left on a page" >&2; exit 2; }
        rc=0; out=$(probe "$w/$1") || rc=$?
        bad=$(sed -n 's/^ui-mobile: [0-9]* pages, \([0-9]*\) bad.*/\1/p' <<< "$out")
        if ! { [ "$rc" = 1 ] && [ "${bad:-0}" -ge "$4" ]; }; then
            printf '%s\n' "$out" >&2; echo "mobile: $1: rc $rc, $bad bad pages (≥ $4 expected)" >&2; exit 1
        fi
        echo "mobile: red input $1: $bad of $m pages bad"
    }
    red no-viewport-meta "$w/pages" '<meta name="viewport" content="width=device-width, initial-scale=1">' "$n"
    red no-narrow-table-rule "$w/pages" '@media screen and (max-width: 40rem) { table { display: block; overflow-x: auto; } }' 1
    # A script still scrolls a clipped table; a finger does not.
    red clipped-table "$w/pages" 'table { display: block; overflow-x: auto; }' 1 'table { display: block; overflow-x: hidden; }'
    # The green case's z page cites a 120-character run without a space (DQ10).
    red no-superseded-wrap "$w/citation-pages" 'section.superseded p { overflow-wrap: anywhere; }' 1
    red no-records-wrap "$w/records-pages" 'table.records { table-layout: fixed; overflow-wrap: anywhere; }' 1 'table.records { table-layout: fixed; }'
    tree tests/ur-ui/browser/tree reading-tree
    "$bin" ui render "$w/reading-pages" "$w/reading-tree" >/dev/null
    reading() { "{{ TOOLCHAIN }}/bin/node" tools/ui-reading-probe.mjs "{{ TOOLCHAIN }}/bin/chrome-headless-shell" "$1"; }
    reading "$w/reading-pages"
    red_reading() { # name: the pages of $w/<name> show no reading where one is due (rc 1)
        rc=0; out=$(reading "$w/$1") || rc=$?
        bad=$(sed -n 's/^ui-reading: [0-9]* transitions, \([0-9]*\) failures$/\1/p' <<< "$out")
        if ! { [ "$rc" = 1 ] && [ "${bad:-0}" -gt 0 ] && grep -qF 'visible reading' <<< "$out"; }; then
            printf '%s\n' "$out" >&2
            echo "mobile: $1: rc $rc, $bad failed transitions (rc 1 + reading failures expected)" >&2; exit 1
        fi
        echo "mobile: red input $1: $bad failed transitions"
    }
    "{{ TOOLCHAIN }}/bin/node" tools/ui-reading-probe.mjs --strip-handler "$w/reading-pages" "$w/no-reading-handler"
    red_reading no-reading-handler
    cp -a "$w/reading-pages" "$w/hidden-reading"
    find "$w/hidden-reading" -name '*.html' -exec sed -i 's|</style>|p.reading { display: none; }</style>|' {} +
    red_reading hidden-reading
    cp -a tests/ui/red/verdict-ok-create/tree "$w/decision-tree"
    fixture() { GIT_CONFIG_GLOBAL=/dev/null git -C "$w/decision-tree" -c user.name=fixture -c user.email=fixture@localhost "$@"; }
    fixture init -q; fixture add -A; fixture commit -q -m fixture
    "{{ TOOLCHAIN }}/bin/node" tools/ui-decision-probe.mjs "{{ TOOLCHAIN }}/bin/chrome-headless-shell" "$bin" "$w/decision-tree"
    echo "gate: mobile ok"

# Corpus chain: `.agent/spec-lint` (spec.md shape, the template's byte copy),
# `ckc check` (every custody, coverage, lexicon, fixture and release-manifest law),
# `ckc ui check`, then a fresh compile + queries per guideline must leave
# guidelines/ byte-identical. CKC_BIN names a prebuilt binary. Every run starts: no memo.
[doc("Run the corpus chain: spec shape, ckc check, ui check, fresh compile + queries.")]
check:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    unset CKC_MEMO
    .agent/spec-lint
    echo "spec-lint: ok"
    bin="${CKC_BIN:-}"
    if [ -z "$bin" ]; then just build >/dev/null; bin="{{ ROOT }}/rust/target/release/ckc"; fi
    "$bin" check
    "$bin" ui check
    for g in guidelines/*/; do
        "$bin" compile "$(basename "$g")"
        "$bin" queries "$(basename "$g")"
    done
    just _guidelines-unchanged
    echo "gate: check ok"

# A fresh compile + its queries wrote what the index holds: no tracked file changed, none came beside.
_guidelines-unchanged:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    changed=$(git diff --name-only -- guidelines/ && git ls-files --others --exclude-standard -- guidelines/)
    [ -z "$changed" ] || { printf 'guidelines/ differs from the index:\n%s\n' "$changed" >&2; exit 1; }

# Emission certification (M6, R83/R86): every committed document + query certifies
# against rust/ckc-spec/src/emit.rs through the upstream APE parser, then the
# tests/certify battery replays. CKC_BIN names a prebuilt binary (CI artifact). No memo.
[doc("Certify every committed document and question against the emission spec.")]
certify:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    unset CKC_MEMO
    bin="${CKC_BIN:-}"
    if [ -z "$bin" ]; then just build >/dev/null; bin="{{ ROOT }}/rust/target/release/ckc"; fi
    for g in guidelines/*/; do "$bin" certify "$(basename "$g")"; done
    "$bin" certify --cases tests/certify/cases.tsv
    echo "gate: certify ok"

# `check` + `certify` in parts (contract inc): one a guideline + one for all that spans them. Each is
# a job of ci.yml, which starts every run (CKC_MEMO empty). On a workstation the memo repeats the runs
# whose inputs are unchanged, so a changed document costs its own runs + its composition's.
MEMO := env("CKC_MEMO", ROOT / "rust/target/ckc-memo")

[doc("Check, recompile and certify one guideline; runs with unchanged inputs come from the memo.")]
guideline id:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    export CKC_MEMO="{{ MEMO }}"
    id={{ quote(id) }}
    bin="${CKC_BIN:-}"
    if [ -z "$bin" ]; then just build >/dev/null; bin="{{ ROOT }}/rust/target/release/ckc"; fi
    "$bin" check guideline "$id"
    "$bin" compile "$id"
    "$bin" queries "$id"
    just _guidelines-unchanged
    "$bin" certify "$id"
    echo "gate: guideline ok"

[doc("Check what spans the guidelines (every id named): laws, archive, pages, fixtures, probes.")]
[positional-arguments]
combination +ids:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    export CKC_MEMO="{{ MEMO }}"
    .agent/spec-lint
    echo "spec-lint: ok"
    bin="${CKC_BIN:-}"
    if [ -z "$bin" ]; then just build >/dev/null; bin="{{ ROOT }}/rust/target/release/ckc"; fi
    "$bin" check combination "$@"
    "$bin" ui check
    "$bin" certify --cases tests/certify/cases.tsv
    echo "gate: combination ok"

# `ckc release-manifest` digests HEAD's release inputs (guidelines/, the fork, clex, NOTICE, the
# REFERENCE schema section) without a commit id, so a commit touching them carries its own manifest.
# Release manifest (one file a shipped guideline): refresh it from HEAD, amend it into HEAD when it changed. CKC_BIN = prebuilt binary.
amend-manifest:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ ROOT }}"
    # The amend below takes the whole directory, so its working files and the index must match HEAD first:
    # a staged edit, an untracked file or a dirty one is its author's.
    changes() { git status --porcelain --untracked-files=all -- release-manifest; }
    before=$(changes)
    [ -z "$before" ] || { printf '%s\n' "amend-manifest: release-manifest differs from HEAD (working files or index); commit or restore it first" "$before" >&2; exit 2; }
    bin="${CKC_BIN:-}"
    if [ -z "$bin" ]; then just build >/dev/null; bin="{{ ROOT }}/rust/target/release/ckc"; fi
    "$bin" release-manifest
    after=$(changes)
    if [ -z "$after" ]; then echo "amend-manifest: current"; exit 0; fi
    git add -A -- release-manifest
    # The pathspec amends the manifest alone; other staged changes stay staged.
    git commit --amend --no-edit -q -- release-manifest
    echo "amend-manifest: amended $(git rev-parse --short HEAD)"

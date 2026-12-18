set windows-shell := ["powershell.exe", "-c"]

set dotenv-load

set unstable
set lists

capture_command := env("CAPTURE", "")

[group('project-agnostic')]
default:
    @just --list --justfile '{{justfile()}}'

[group("development")]
[arg("profile", pattern="release|debug")]
build package="" profile="debug":
    cargo build {{ if profile == "release" { "--release" } else { "" } }} {{ if package == "" { "" } else { f'-p demex_{{package}}' } }}

[group("development")]
[arg("profile", pattern="release|debug")]
[arg("capture", long="capture", short="c", value="true")]
run show profile="debug" capture="false":
    #!/usr/bin/env bash
    set -euo pipefail

    cargo build {{ if profile == "release" { "--release" } else { "" } }} --bin app

    APP_PID=""
    CAPTURE_PID=""
    cleanup() {
        trap - INT TERM EXIT
        # Kill child processes and main processes for both jobs
        for pid in $APP_PID $CAPTURE_PID; do
            if [[ -n "$pid" ]]; then
                pkill -TERM -P "$pid" 2>/dev/null || true
                kill -TERM "$pid" 2>/dev/null || true
            fi
        done
        wait 2>/dev/null || true
        exit 0
    }
    trap cleanup INT TERM EXIT

    # trap 'kill $(jobs -pr) 2>/dev/null || true' EXIT

    ./target/{{profile}}/app -s {{show}} -a 1 --no-autosave --backtrace &
    APP_PID=$!

    if [[ "{{capture}}" == "true" && -n "{{capture_command}}" ]]; then
        {{capture_command}} >/dev/null 2>&1 &
        CAPTURE_PID=$!
    fi

    wait || true

[group("development")]
[confirm("Are you sure you want to clean the cargo target directory? (y/N)")]
clean:
    cargo clean

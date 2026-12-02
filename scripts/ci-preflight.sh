#!/usr/bin/env bash
# Fast, dependency-free checks that should gate the expensive CI jobs.
#
# Every check that validates a committed generated artifact names the exact
# command that regenerates it, so a staleness failure is actionable from the log
# alone. Pass an empty regeneration command for checks that are not generated.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

run_preflight() {
    local description="$1"
    local regenerate="$2"
    shift 2

    printf '[preflight] %s\n' "$description"
    if "$@"; then
        return 0
    fi

    printf '[preflight] FAILED: %s\n' "$description" >&2
    if [ -n "$regenerate" ]; then
        printf '[preflight] Regenerate the committed artifact with:\n  %s\n' \
            "$regenerate" >&2
    fi
    return 1
}

inventory_command() {
    printf 'python3 scripts/%s.py --output %s' "$1" "$2"
}

run_preflight "Python runtime" "" python3 scripts/check-python-runtime.py
run_preflight "Dependency group alignment" "" python3 scripts/check-requirement-groups.py
run_preflight "Capability matrix integrity" "" python3 scripts/check-capability-matrix.py
run_preflight "Kernel release input lock" "" python3 scripts/check-kernel-release-inputs.py

run_preflight "Report-generator source inventory" \
    "$(inventory_command report_generator_inventory docs/refactor/report-generator-source-inventory.json)" \
    python3 scripts/report_generator_inventory.py --check docs/refactor/report-generator-source-inventory.json
run_preflight "Report-generator query-scope inventory" \
    "$(inventory_command report_generator_query_scope_inventory docs/refactor/report-generator-query-scope-inventory.json)" \
    python3 scripts/report_generator_query_scope_inventory.py --check docs/refactor/report-generator-query-scope-inventory.json
run_preflight "Report-generator helper-scope inventory" \
    "$(inventory_command report_generator_helper_scope_inventory docs/refactor/report-generator-helper-scope-inventory.json)" \
    python3 scripts/report_generator_helper_scope_inventory.py --check docs/refactor/report-generator-helper-scope-inventory.json
run_preflight "Runtime SQL inventory" \
    "$(inventory_command runtime_sql_inventory docs/refactor/runtime-sql-inventory.json)" \
    python3 scripts/runtime_sql_inventory.py --check docs/refactor/runtime-sql-inventory.json
run_preflight "Worker function reachability inventory" \
    "$(inventory_command worker_function_reachability docs/refactor/worker-function-reachability.json)" \
    python3 scripts/worker_function_reachability.py --check docs/refactor/worker-function-reachability.json
run_preflight "Worker SQL inventory" \
    "$(inventory_command worker_sql_inventory docs/refactor/worker-sql-inventory.json)" \
    python3 scripts/worker_sql_inventory.py --check docs/refactor/worker-sql-inventory.json
run_preflight "Worker SQL reachability inventory" \
    "$(inventory_command worker_sql_reachability docs/refactor/worker-sql-reachability.json)" \
    python3 scripts/worker_sql_reachability.py --check docs/refactor/worker-sql-reachability.json

echo 'CI preflight passed; starting source, integration, and image checks.'

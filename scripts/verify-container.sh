#!/usr/bin/env bash
# Requires an already built/loaded image; never starts a build on a shared host.
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
project="neurocore-lab-v01-check-$(date +%s)-$$"
trace_file=$(mktemp)
compose() { docker compose -f compose.yaml -p "$project" "$@"; }
cleanup() {
  compose rm --stop --force neurocore >/dev/null 2>&1 || true
  rm -f -- "$trace_file"
}
trap cleanup EXIT
compose config --quiet
compose create --no-build --pull never neurocore
container=$(compose ps --all --quiet neurocore)
test -n "$container"
expect() {
  local actual
  actual=$(docker inspect --format "$1" "$container")
  if [ "$actual" != "$2" ]; then
    printf 'FAIL: %s = %s (expected %s)\n' "$1" "$actual" "$2" >&2
    exit 1
  fi
}
expect '{{.HostConfig.NetworkMode}}' 'none'
expect '{{len .HostConfig.PortBindings}}' '0'
expect '{{len .Config.ExposedPorts}}' '0'
expect '{{len .Mounts}}' '0'
expect '{{.HostConfig.Privileged}}' 'false'
expect '{{.HostConfig.ReadonlyRootfs}}' 'true'
expect '{{.Config.User}}' '65532:65532'
expect '{{json .HostConfig.CapDrop}}' '["ALL"]'
expect '{{json .HostConfig.SecurityOpt}}' '["no-new-privileges:true"]'
expect '{{.HostConfig.NanoCpus}}' '500000000'
expect '{{.HostConfig.Memory}}' '134217728'
expect '{{.HostConfig.MemorySwap}}' '134217728'
expect '{{.HostConfig.PidsLimit}}' '32'
expect '{{.HostConfig.RestartPolicy.Name}}' 'no'
docker start --attach "$container" > "$trace_file"
expect '{{.State.ExitCode}}' '0'
expect '{{.State.OOMKilled}}' 'false'
diff -u fixtures/demo-20.jsonl "$trace_file"

# Verify kernel-enforced cgroups in a separate short-lived container using the
# exact same Compose settings. A missing controller is a failure, not a pass.
compose run --rm --no-deps --no-TTY --entrypoint /bin/sh neurocore -ec '
  if [ -f /sys/fs/cgroup/cgroup.controllers ]; then
    test "$(cat /sys/fs/cgroup/memory.max)" = 134217728
    test "$(cat /sys/fs/cgroup/memory.swap.max)" = 0
    test "$(cat /sys/fs/cgroup/pids.max)" = 32
    set -- $(cat /sys/fs/cgroup/cpu.max)
    test "$1" != max
    test "$(( $1 * 2 ))" -eq "$2"
  else
    test "$(cat /sys/fs/cgroup/memory/memory.limit_in_bytes)" = 134217728
    test "$(cat /sys/fs/cgroup/memory/memory.memsw.limit_in_bytes)" = 134217728
    test "$(cat /sys/fs/cgroup/pids/pids.max)" = 32
    quota=$(cat /sys/fs/cgroup/cpu/cpu.cfs_quota_us)
    period=$(cat /sys/fs/cgroup/cpu/cpu.cfs_period_us)
    test "$(( quota * 2 ))" -eq "$period"
  fi
  grep -Eq "^CapEff:[[:space:]]+0+$" /proc/self/status
  grep -Eq "^NoNewPrivs:[[:space:]]+1$" /proc/self/status
  test "$(id -u)" = 65532
  test ! -w /usr/local/bin
'
printf '%s\n' 'PASS: container trace, network isolation, runtime restrictions and kernel resource limits'

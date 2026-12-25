# Performance tuning

Status: draft

Measure first with `wpg bench`, then compare with the baseline in `docs/perf.md`. That baseline was measured on `lo`, `null` and a veth / dummy interface on WSL2, not on real NICs. afpacket reached 2-3 Mpps on one core on WSL2.

Unless noted, the options on this page exist on both `wpg send` and `wpg bench`. See the [CLI reference](../reference/cli.md).

## Where to start

Change one thing at a time. Measure each step with `wpg bench`, 64-byte frames and `--duration 10`.

1. **Know the ceiling**: `wpg bench --backend null` measures frame generation without any transmit path. If a real interface gets close to that figure, wpg is the limit.
2. **afpacket basics**: add `--qdisc-bypass` unless you need tc. Try `--batch` 64, 128, 256 and 512. Compare with `--no-tx-ring`.
3. **Pin cores**: use `--pin-core` for one worker, or `--auto-pin`. See [IRQ affinity and CPU governor](#irq-affinity-and-cpu-governor).
4. **Add workers**: `--workers 2`, `4` and so on, up to the number of queues, until the gain stops.
5. **Change the backend**: try `afxdp` with `--xdp-mode` and `--busy-poll`, then `dpdk`. See [DPDK and AF_XDP setup](dpdk-afxdp.md). On virtual NICs the gap is often small. See [Choosing a backend on CML2](cml2.md#choosing-a-backend-on-cml2).
6. **Tighten the rate**: run `wpg send` at the target rate and read the achieved rate and lateness in the final report. Then adjust `--wait` and `--clock`. See [Rate accuracy](#rate-accuracy-wait-mode---wait-and-clock---clock).
7. **Record the result**: keep the CPU, NIC and driver, kernel, command and `wpg bench --json` output. Use the checklist in `docs/perf.md`.

## Core pinning: `--pin-core`

`--pin-core <CORE>` pins the transmit thread to one CPU core (Linux).

- Choose a core that does not handle the NIC's interrupts.
- Prefer a core on the same NUMA node as the NIC. Check with `lscpu` and `/sys/class/net/<if>/device/numa_node`.
- Keep other work off the core with `isolcpus` or `taskset`.

## Batch size and ring depth

- `--batch <N>`: frames handed to the backend per call. The default is 64 for `wpg send` and 256 for `wpg bench`. Larger batches mean fewer system calls, but too large a batch makes rate pacing coarser.
- `--ring-depth <N>`: frame slots in the TX ring (afpacket, afxdp) or TX descriptors per queue (dpdk). The default is 4096. A deeper ring absorbs bursts but does not raise the sustained rate.
- `--burst <N>` (`wpg send`): frames sent back to back per rate-control grant.

The afpacket ring and the afxdp UMEM are capped at `--ring-bytes` in total (default 16 MiB). On `lo`, where a slot is 16 KiB, the effective depth is therefore 1024.

## Memory limits

The defaults suit most hosts. Each limit is a `wpg.toml` key; see the [configuration reference](../reference/config.md).

- `tx.prerender_max_bytes` (256 MiB) and `tx.prerender_max_packets` (100M), or `--prerender-max-bytes` and `--prerender-max-packets` on `wpg send`: with `--plan auto`, a stream within both limits is built in full before sending, and a larger stream is built on the fly. Pre-rendered streams reach higher rates when the template's fields cannot be patched in place. Raise the limits when such a stream slightly exceeds them and the host has memory to spare. Lower them on small hosts that run several jobs at once.
- `tx.ring_bytes` (16 MiB), or `--ring-bytes`: memory per worker for the afpacket TX ring or the afxdp UMEM. Raise it together with `--ring-depth` when jumbo frames or long bursts need a deeper ring. The memory is locked, so raise `ulimit -l` (systemd: `LimitMEMLOCK`) to match.
- `server.preview_max` (256): the most packets one preview request may render.
- `server.job_history` (100) and `server.job_history_db` (1000): finished jobs listed on the Jobs screen, and finished jobs kept in the database.

## TX ring or `sendmmsg`: `--no-tx-ring`

By default, afpacket uses the TPACKET_V3 TX ring. `--no-tx-ring` uses `sendmmsg` instead, and wpg falls back to `sendmmsg` automatically when the ring cannot be set up. On `lo` the two paths are within a few percent of each other. Other drivers can behave differently, so measure both. The bench header shows which path is active.

## `--qdisc-bypass`

`--qdisc-bypass` is about 30% faster on `lo`, but tc shaping and netem no longer apply to the traffic. See [`--qdisc-bypass` in the CML2 notes](cml2.md#--qdisc-bypass).

## Rate accuracy: wait mode (`--wait`) and clock (`--clock`)

`--wait` chooses how the rate limiter of `wpg send` waits between frames:

| `--wait` | Behaviour | CPU use |
|---|---|---|
| `hybrid` (default) | Sleeps while the deadline is far away, then busy-spins for the last 50 microseconds | A little |
| `sleep` | Sleeps only | Lowest |
| `spin` | Busy-spins only | A full core |
| `busy-poll` | Spins and services the backend meanwhile. This mode is the default with `--busy-poll` | A full core |

`--clock auto` (the default) reads the TSC on x86_64 CPUs with an invariant TSC, which roughly halves the lateness. Elsewhere wpg uses the monotonic clock. `--clock monotonic` forces the monotonic clock.

In a container on `lo` at 1 kpps, the mean lateness was 10-15 µs with `hybrid` and 2-44 µs with `sleep`. The spinning modes had a median of about 0.1 µs. See `docs/perf.md` for the full results. Spikes in the millisecond range occur when a shared host takes the vCPU away, and no wait mode removes them. For precision, combine `--pin-core` or `--auto-pin` with `isolcpus`.

- **Short intervals**: when the interval between frames is shorter than the wait resolution, the limiter grants several frames at once (`--burst`). The average rate follows the target, but the spacing of individual frames does not. `--rate ifg=<duration>` forces a burst of 1.
- **Rate below the target**: the path is the limit. After a stall, the catch-up burst is capped at 10 ms of traffic.
- **Report**: the final report of `wpg send` shows the achieved ratio and the lateness (max and mean). `--json` adds `p50_jitter`, `p99_jitter` and `tsc`, which tells whether the TSC was used.

## Multi-queue, multi-core sending: `--workers`

```sh
# 4 workers on a 4-queue NIC, pinned automatically to cores on the NIC's NUMA node
wpg bench --backend afxdp -i ens3 --workers 4 --auto-pin
wpg send tpl.wpg.yaml -i ens3 --backend afpacket --qdisc-bypass --workers 4 --pin-cores 2,3,4,5
```

`--workers N` starts N TX workers. Each worker has its own thread and backend instance, and gets 1/N of the stream and of the rate. For example, `--rate 1Mpps --workers 4` gives 250 kpps per worker. The final report lists every worker. `pcap` and `pcapfile` are limited to one worker.

- **afxdp**: worker `i` binds NIC queue `--queue` + `i`. Create the queues with `ethtool -L <if> combined N`. See [AF_XDP](dpdk-afxdp.md#af_xdp).
- **dpdk**: worker `i` sends on TX queue `--queue` + `i` of the shared port. See [DPDK](dpdk-afxdp.md#dpdk).
- **afpacket**: the kernel derives the queue from the sending CPU. With XPS configured (`/sys/class/net/<if>/queues/tx-<n>/xps_cpus`), the kernel follows that map. Otherwise, with `--qdisc-bypass`, the queue is the CPU number modulo the queue count. Pin the workers to different cores to spread them over different queues.

## NUMA placement: `--auto-pin`

- `--auto-pin` pins the workers, in order, to cores on the NIC's NUMA node. Without NUMA information, as on virtual NICs, wpg uses the allowed cores in order.
- wpg uses only the cores the process may use (`taskset`, cgroup cpuset). Core 0 comes last because it tends to collect interrupts.
- `--pin-cores` takes precedence over `--auto-pin`.
- Frame buffers and the afxdp UMEM are allocated on the same node. The backend line shows `NUMA node N`.

## IRQ affinity and CPU governor

- **Interrupts**: find the NIC's interrupts with `grep <if> /proc/interrupts`. Pin them with `echo <mask> | sudo tee /proc/irq/<n>/smp_affinity`. Stop `irqbalance` when you pin by hand. Keep the TX thread and the TX-completion IRQ on the same NUMA node. They do not need to share a core.
- **Governor**: use `performance`: `sudo cpupower frequency-set -g performance`. In a VM the host controls the governor, so ask the CML2 host admin.
- **Latency spikes**: disable deep C-states, and keep load off the SMT sibling of the pinned core.

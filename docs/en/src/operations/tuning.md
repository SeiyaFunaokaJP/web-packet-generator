# Performance tuning

Status: draft

```sh
wpg bench --backend null                                        # the ceiling: frame generation only
wpg bench --backend afpacket -i ens3 --duration 10              # baseline on the real interface
wpg bench --backend afpacket -i ens3 --duration 10 --qdisc-bypass --batch 256 --auto-pin
```

Measure first with `wpg bench`, then compare with the baseline in `docs/perf.md`. That baseline was measured on `lo`, `null` and a veth / dummy interface on WSL2, not on real NICs. afpacket reached 2-3 Mpps on one core on WSL2.

Unless noted, the options on this page exist on both `wpg send` and `wpg bench`. See the [CLI reference](../reference/cli.md).

## Where to start

Change one thing at a time. Measure each step with `wpg bench`, 64-byte frames and `--duration 10`.

1. **Know the ceiling**: `wpg bench --backend null` measures frame generation without any transmit path. If a real interface gets close to that figure, wpg is the limit.
2. **afpacket basics**: add `--qdisc-bypass` unless you need tc. Try `--batch` 64, 128, 256 and 512. Compare with `--no-tx-ring`.
3. **Pin cores**: use `--pin-core` for one worker, or `--auto-pin`. Keep the thread on the NIC's NUMA node and set the governor to `performance`. See [IRQ affinity and CPU governor](#irq-affinity-and-cpu-governor).
4. **Add workers**: `--workers 2`, `4` and so on, up to the number of queues, until the gain stops.
5. **Change the backend**: try `afxdp` with `--xdp-mode` and `--busy-poll`, then `dpdk`. See [DPDK and AF_XDP setup](dpdk-afxdp.md). On virtual NICs such as CML2 the gap is often small. See [Choosing a backend on CML2](cml2.md#choosing-a-backend-on-cml2).
6. **Tighten the rate**: run `wpg send` at the target rate and read the achieved rate and lateness in the final report. Then adjust `--wait` and `--clock`. See [Rate accuracy](#rate-accuracy-wait-mode---wait-and-clock---clock).
7. **Record the result**: keep the CPU, NIC and driver, kernel, command and `wpg bench --json` output. Use the checklist in `docs/perf.md`.

## Core pinning: `--pin-core`

`--pin-core <CORE>` pins the transmit thread to one CPU core (Linux). The scheduler can no longer migrate the thread, and the caches stay warm.

- Choose a core that does not handle the NIC's interrupts.
- Prefer a core on the same NUMA node as the NIC. Check with `lscpu` and `/sys/class/net/<if>/device/numa_node`.
- Keep other work off the core with `isolcpus`, or with `taskset` for the other processes.

## Batch size and ring depth

| Option | Default | Effect |
|---|---|---|
| `--batch <N>` | 64 for `wpg send`, 256 for `wpg bench` | Frames handed to the backend per `send_batch` call. Larger batches mean fewer system calls, but too large a batch makes rate pacing coarser. Try 64, 128, 256 and 512. |
| `--ring-depth <N>` | 4096 | Frame slots in the TX ring (afpacket, afxdp) or TX descriptors per queue (dpdk). A deeper ring absorbs bursts. It does not raise the sustained rate. |
| `--burst <N>` | | `wpg send` only. Frames sent back to back per rate-control grant. |

The afpacket ring and the afxdp UMEM are capped at `--ring-bytes` / `tx.ring_bytes` in total (default 16 MiB). On `lo`, where a slot is 16 KiB, the effective depth is therefore 1024.

## Memory limits

The defaults suit most hosts. Raise a limit only for the cases below. Each limit is a `wpg.toml` key; see the [configuration reference](../reference/config.md). `wpg send` can override the `tx.*` limits on the command line.

| Key (default) | Option | What the limit controls | When to change it |
|---|---|---|---|
| `tx.prerender_max_bytes` (256 MiB), `tx.prerender_max_packets` (100M) | `--prerender-max-bytes`, `--prerender-max-packets` | With `--plan auto`, a stream within both limits is built in full before sending. A larger stream is built on the fly. | Pre-rendered streams reach higher rates when the template's fields cannot be patched in place. Raise the limits when such a stream slightly exceeds them and the host has memory to spare. Lower them on small hosts that run several jobs at once. |
| `tx.ring_bytes` (16 MiB) | `--ring-bytes` | Memory per worker for the afpacket TX ring or the afxdp UMEM. | Raise it together with `--ring-depth` when jumbo frames or long bursts need a ring deeper than 16 MiB holds. The memory is locked, so raise `ulimit -l` (systemd: `LimitMEMLOCK`) to match. |
| `server.preview_max` (256) | | Most packets one preview request may render. | Raise it to see further into a stream in one request. The server renders that many packets per request. |
| `server.job_history` (100), `server.job_history_db` (1000) | | Finished jobs listed on the Jobs screen, and finished jobs kept in the database. | Raise them to keep a longer history. |

## TX ring or `sendmmsg`: `--no-tx-ring`

By default, afpacket uses the TPACKET_V3 TX ring: wpg copies frames into shared slots, and one `send()` per batch starts transmission. `--no-tx-ring` uses `sendmmsg` instead. wpg also falls back to `sendmmsg` automatically when the ring cannot be set up.

On `lo` the two paths are within a few percent of each other (release build: ring 1.44 Mpps, `sendmmsg` 1.50 Mpps). Other drivers can behave differently, so measure both. The bench header shows which path is active.

## `--qdisc-bypass`

`--qdisc-bypass` skips the qdisc layer and is about 30% faster on `lo`. tc shaping and netem no longer apply to the traffic. See [`--qdisc-bypass` in the CML2 notes](cml2.md#--qdisc-bypass).

## Rate accuracy: wait mode (`--wait`) and clock (`--clock`)

`wpg send` paces frames with a token bucket. `--wait` chooses how the rate limiter waits:

| `--wait` | Behaviour | CPU use |
|---|---|---|
| `hybrid` (default) | Sleeps while the deadline is far away, then busy-spins for the last 50 microseconds | A little, in proportion to the waiting |
| `sleep` | Sleeps only | Lowest |
| `spin` | Busy-spins only | A full core |
| `busy-poll` | Spins and services the backend meanwhile. With afxdp, the limiter reaps the completion ring and wakes the driver. This mode is the default with `--busy-poll` | A full core |

wpg improves precision in three ways:

- **Lower timer slack**: wpg lowers the TX thread's timer slack from 50 to 1 microsecond (`PR_SET_TIMERSLACK`, Linux) in the modes that sleep.
- **Oversleep correction**: wpg keeps a moving average of how late `sleep` woke up and subtracts it from the next sleep. The rest of the wait is spun away.
- **TSC clock**: with `--clock auto` (the default), the pacer reads `rdtsc` directly on x86_64 CPUs with an invariant TSC. wpg detects an invariant TSC from CPUID, or from the Linux flags `constant_tsc` and `nonstop_tsc`. A read costs a few nanoseconds, so each spin iteration is shorter and the lateness roughly halves. `--clock monotonic` switches back to the monotonic clock. Where the TSC is not usable, the pacer falls back to the monotonic clock automatically.

Results measured in a container on `lo`, from the rate-control precision section of `docs/perf.md`:

| Mode at 1 kpps | Mean lateness before | Mean lateness after |
|---|---|---|
| `hybrid` | 74.5 µs | 10-15 µs |
| `sleep` | 62-121 µs | 2-44 µs |

The median lateness of the spinning modes is about 0.1 µs, or 0.03-0.06 µs with the TSC. The maximum lateness is in the millisecond range. Such spikes occur when the shared host takes the vCPU away, and no wait mode removes them. For precision, combine `--pin-core` or `--auto-pin` with `isolcpus`.

What to expect from the limiter:

- **Short intervals**: when the interval between frames is shorter than the wait resolution, the limiter grants several frames at once (`--burst`). The average rate follows the target, but the spacing of individual frames does not. `--rate ifg=<duration>` forces a burst of 1.
- **Rate below the target**: the path is the limit. After a stall, the catch-up burst is capped at 10 ms of traffic, so wpg never floods the link.
- **Report**: the final report of `wpg send` shows the achieved ratio and the lateness (max and mean). `--json` adds `p50_jitter`, `p99_jitter` and `tsc`, which tells whether the TSC was used.

## Multi-queue, multi-core sending: `--workers`

```sh
# 4 workers on a 4-queue NIC, pinned automatically to cores on the NIC's NUMA node
wpg bench --backend afxdp -i ens3 --workers 4 --auto-pin
wpg send tpl.wpg.yaml -i ens3 --backend afpacket --qdisc-bypass --workers 4 --pin-cores 2,3,4,5
```

`--workers N` starts N TX workers. Each worker has its own thread and backend instance, and gets 1/N of the stream and of the rate. For example, `--rate 1Mpps --workers 4` gives 250 kpps per worker. The counters are summed, and the final report lists every worker. `pcap` and `pcapfile` are limited to one worker.

How each backend assigns workers to queues:

| Backend | Per worker | Queue assignment |
|---|---|---|
| `afxdp` | A socket and a UMEM | Worker `i` binds NIC queue `--queue` + `i`. Create the queues with `ethtool -L <if> combined N`. See [AF_XDP](dpdk-afxdp.md#af_xdp). |
| `dpdk` | A TX queue of the shared port | The port is configured with `--queue` + N TX queues, and worker `i` sends on TX queue `--queue` + `i`. The mbuf pool is on the NIC's NUMA socket. See [DPDK](dpdk-afxdp.md#dpdk). |
| `afpacket` | A socket and a TX ring | The queue cannot be chosen directly. The kernel derives the queue from the sending CPU. With XPS configured (`/sys/class/net/<if>/queues/tx-<n>/xps_cpus`), the kernel follows that map. Otherwise, with `--qdisc-bypass`, the queue is the CPU number modulo the queue count. Pin the workers to different cores to spread them over different queues. |

## NUMA placement: `--auto-pin`

- `--auto-pin` pins the workers, in order, to cores on the NIC's NUMA node (`/sys/class/net/<if>/device/numa_node`).
- wpg uses only the cores the process may use (`taskset`, cgroup cpuset). Core 0 comes last because it tends to collect interrupts and housekeeping.
- Without NUMA information, as on virtual NICs and single-node machines, wpg uses the allowed cores in order.
- `--pin-cores` takes precedence over `--auto-pin`.
- A worker allocates its frame buffers after it is pinned, so Linux's first-touch policy puts that memory on the core's node.
- The afxdp UMEM is allocated on the NIC's node (`mbind(MPOL_PREFERRED)`). The backend line shows `NUMA node N`.
- Keep the TX-completion interrupts on cores of the same node. See [IRQ affinity and CPU governor](#irq-affinity-and-cpu-governor).

## IRQ affinity and CPU governor

- **Interrupts**: find the NIC's interrupts with `grep <if> /proc/interrupts`. Pin them with `echo <mask> | sudo tee /proc/irq/<n>/smp_affinity`. Stop `irqbalance` when you pin by hand. Keep the TX thread and the TX-completion IRQ on the same NUMA node. They do not need to share a core.
- **Governor**: use `performance`: `sudo cpupower frequency-set -g performance`. In a VM the host controls the governor, so ask the CML2 host admin.
- **Latency spikes**: disable deep C-states, and keep load off the SMT sibling of the pinned core.

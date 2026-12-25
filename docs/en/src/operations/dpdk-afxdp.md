# DPDK and AF_XDP setup

Status: draft

`afxdp` and `dpdk` are optional transmit backends for rates that `afpacket` cannot reach. Each backend needs a build with its cargo feature.

| Backend | Build | Verified so far | Not verified |
|---|---|---|---|
| `afxdp` | `--features afxdp` | Copy mode on `lo` and `veth` | Zero-copy on physical NICs |
| `dpdk` | `--features dpdk` | DPDK virtual devices (`net_null`, `net_ring`, `net_pcap`) | Physical NICs, hugepages, the virtio PMD on CML2 |

## AF_XDP

```sh
cargo build --release -p wpg-cli --features afxdp
sudo setcap cap_net_raw,cap_net_admin,cap_bpf,cap_ipc_lock+ep "$(command -v wpg)"

ethtool -l ens3                      # current and maximum channels
sudo ethtool -L ens3 combined 4      # one queue per worker
wpg bench --backend afxdp -i ens3 --workers 4 --auto-pin
```

The backend line of `wpg bench` and `wpg send` shows `AF_XDP zero-copy` or `AF_XDP copy mode`.

### Requirements

- **Kernel**: Linux 5.10 or later (`wpg doctor` check `kernel.af_xdp`). `--busy-poll` needs 5.11.
- **Privileges**: copy mode needs `CAP_NET_RAW`. Zero-copy also needs `CAP_NET_ADMIN` and `CAP_BPF`. Kernels before 5.8 need `CAP_SYS_ADMIN` instead of `CAP_BPF`.
- **Locked memory**: before Linux 5.11, the UMEM counts against `RLIMIT_MEMLOCK`. If the limit is too low, set `ulimit -l unlimited`, or `LimitMEMLOCK=infinity` in a systemd unit.
- **Queues**: only one AF_XDP socket can be bound to a queue, so the NIC needs as many channels as you use workers. With too few queues, wpg fails with an `ethtool -L` hint.
- **Frame length**: a frame can be as long as one UMEM chunk. A chunk is 2048 bytes when the MTU is 2030 or less, and 4096 bytes otherwise. wpg counts longer frames as `dropped`.

### Copy or zero-copy: `--xdp-mode`

| Mode | Behaviour |
|---|---|
| `auto` (default) | Tries zero-copy first and falls back to copy mode |
| `copy` | Always uses copy mode (`XDP_COPY`). Works on any interface, including `lo` and `veth` |
| `zerocopy` | Uses zero-copy (`XDP_ZEROCOPY`) only, and fails if it is unavailable |

For zero-copy, `auto` and `zerocopy` attach a small `XDP_PASS` program to the interface, because many drivers need an attached XDP program. wpg detaches the program when the backend closes. If an XDP program is already attached, wpg uses that program as is. When `auto` falls back to copy mode, the backend line shows the reason.

> **Caution**: some drivers rebuild their queues when an XDP program is attached or detached, and the link goes down briefly. On a production interface, use `--xdp-mode copy` or check the effect beforehand.

### Main options

| Option | Meaning |
|---|---|
| `--backend afxdp` | Sends with AF_XDP |
| `--xdp-mode auto\|copy\|zerocopy` | Bind mode; see above |
| `--queue N` | First queue. Worker `i` uses queue N + `i`. The default is 0 |
| `--workers N` | Number of workers, which is also the number of queues used |
| `--auto-pin`, `--pin-cores 2,3` | Pins the workers to cores; see [Performance tuning](tuning.md) |
| `--ring-depth N` | TX ring slots. wpg rounds the value to a power of two and reduces it to fit the UMEM |
| `--ring-bytes BYTES` | UMEM size per worker. The default is 16 MiB (`tx.ring_bytes`) |
| `--busy-poll` | The sending thread busy-polls the driver. Needs kernel 5.11. `wpg send` then also waits in `busy-poll` mode |

### Supported NICs (zero-copy)

Copy mode works on every network device. Zero-copy needs driver support. The table lists the main mainline Linux drivers with AF_XDP zero-copy and the approximate kernel version that added it.

**None of these drivers has been verified with wpg on real hardware.** Distribution kernels can differ because of backports, so always check that `wpg bench` reports zero-copy.

| Driver | NIC | Zero-copy since (approx.) | Verified with wpg |
|---|---|---|---|
| `i40e` | Intel X710 / XL710 / XXV710 | 4.20 | no |
| `ixgbe` | Intel 82599 / X520 / X540 / X550 | 4.20 | no |
| `mlx5_core` | NVIDIA (Mellanox) ConnectX-4 Lx and later | 5.3 | no |
| `ice` | Intel E810 | 5.5 | no |
| `stmmac` | Synopsys DWMAC (embedded SoCs) | 5.13 | no |
| `igc` | Intel I225 / I226 | 5.14 | no |
| `virtio_net` | virtio-net in KVM / CML2 | Recent 6.x kernels; copy mode before | no |
| `veth` | Containers / netns | None. Native XDP works, but sending uses copy mode | **Copy mode verified** (4 queues, 2 workers) |
| `lo` | Loopback | None (copy mode) | **Copy mode verified** |

Verified in 2026-10, as root in a container on Linux 6.18: copy-mode transmission on `lo` and `veth`, the `auto` fallback to copy mode on veth, and two workers on two veth queues. For performance figures, see `docs/perf.md`.

## DPDK

```sh
# Debian 13 (DPDK 24.11) / Ubuntu 24.04 (DPDK 23.11)
sudo apt install dpdk-dev libclang-dev pkg-config
cargo build --release -p wpg-cli --features dpdk     # or: scripts/build.sh --release --dpdk

# Without a NIC: a TAP interface that you can watch with tcpdump (needs root)
sudo wpg send t.wpg.yaml --backend dpdk -i net_tap0,iface=dtap0 --count 10 &
sudo tcpdump -ni dtap0

# With a NIC bound to vfio-pci (see "Host setup")
sudo wpg bench --backend dpdk -i 0000:00:04.0 --eal-args "-a 0000:00:04.0" --workers 2 --auto-pin
sudo wpg send t.wpg.yaml --backend dpdk -i 0000:00:04.0 --eal-args "-a 0000:00:04.0" --rate 1Mpps
```

The `dpdk` backend sends through a DPDK poll-mode driver (PMD). DPDK takes the NIC away from the kernel, and wpg's own threads drive the NIC without a system call per batch.

Verified in 2026-10 on Ubuntu 24.04 with DPDK 23.11.4, in a container without hugepages or a NIC: EAL with `--no-huge`, and the virtual devices `net_null`, `net_ring` and `net_pcap`. **Physical NICs (`vfio-pci`), hugepages and the virtio PMD on CML2 have not been tried.**

### Host setup

`scripts/deploy.sh <host> --dpdk [--hugepages N]` does steps 1 and 2 for you: it reserves hugepages now and at boot, mounts `hugetlbfs`, loads `vfio-pci` and checks for an IOMMU. The script does not bind the NIC. See [`--dpdk`: host preparation only](deploy.md#--dpdk-host-preparation-only).

1. **Reserve hugepages.** `wpg doctor` warns in the `hugepages` check when there are none. The mbuf pool for one port with 4 workers and the default `--ring-depth 4096` takes about 70 MiB. The driver allocates more on top.

   ```sh
   echo 1024 | sudo tee /sys/kernel/mm/hugepages/hugepages-2048kB/nr_hugepages
   grep Huge /proc/meminfo
   ```

2. **Enable the IOMMU and load vfio.** On bare metal, add `intel_iommu=on iommu=pt` or `amd_iommu=on` to the kernel command line. Then run `sudo modprobe vfio-pci`.
3. **Bind the NIC.** The interface disappears from the kernel and from `wpg ifaces`. Never bind the interface that carries your ssh session.

   ```sh
   dpdk-devbind.py --status                      # PCI addresses and current drivers
   sudo ip link set ens4 down
   sudo dpdk-devbind.py --bind=vfio-pci 0000:00:04.0
   # back to the kernel: sudo dpdk-devbind.py --bind=virtio-pci 0000:00:04.0 (or ixgbe, i40e, ...)
   ```

   NVIDIA / Mellanox ConnectX (`mlx5`) is the exception. A ConnectX NIC stays on the kernel driver, and DPDK reaches the NIC through `rdma-core`. Do not rebind a ConnectX NIC.
4. **Run as root.** Running vfio as an ordinary user is not covered here. That setup needs permissions on `/dev/vfio/*`, `CAP_IPC_LOCK` or a large `RLIMIT_MEMLOCK`, and access to the hugepage mount.

### Choosing the port (`-i`)

The interface of a `dpdk` job is a DPDK port. Name it in one of three ways:

| Form | Example | Notes |
|---|---|---|
| Port number | `0` | |
| Device name | `0000:00:04.0` | The PCI address of a bound NIC |
| Virtual device | `net_tap0,iface=dtap0` | May carry devargs. wpg adds the device on first use |

Useful virtual devices:

- `net_tap0,iface=dtap0`: a kernel TAP interface, handy for testing;
- `net_pcap0,tx_pcap=/tmp/out.pcap`: writes a pcap file;
- `net_null0`: discards frames, for benchmarks.

An unknown name fails with a list of the ports that EAL found.

### EAL arguments

| Command | Where the arguments go |
|---|---|
| `wpg send`, `wpg bench` | `--eal-args`, one string that wpg splits on spaces |
| `wpg serve` | `tx.dpdk_eal_args` in `wpg.toml`, or `WPG_TX__DPDK_EAL_ARGS`; see the [configuration reference](../reference/config.md) |

```toml
# wpg.toml
[tx]
default_backend = "dpdk"
allowed_ifaces = ["0000:00:04.0"]
dpdk_eal_args = ["-a", "0000:00:04.0", "-l", "1"]
```

The most useful arguments:

| Argument | Meaning |
|---|---|
| `-a 0000:00:04.0` | Probes only this PCI device. Repeatable. Without it, EAL takes every NIC bound to a DPDK driver |
| `-l 2` | Main lcore. The default is the first CPU that wpg may use. Pin the TX workers with `--pin-cores` or `--auto-pin` as usual |
| `--socket-mem 512`, `-m 512` | Hugepage memory to reserve up front, in MiB |
| `--vdev net_tap0,iface=dtap0` | Creates a virtual device at start. You can also name the device as the interface instead |
| `--file-prefix wpg` | Uses shared runtime files instead of `--in-memory`, for `dpdk-proc-info` and the telemetry socket |
| `--log-level lib.eal:debug` | More EAL logging when something fails |
| `--no-huge -m 256` | Runs without hugepages. Virtual devices only; physical NICs need hugepages |

wpg adds two defaults that you can override: `-l <first CPU wpg may use>` and `--in-memory`. With `--no-huge`, wpg adds `--no-shconf` instead of `--in-memory`.

EAL starts once per wpg process, with the first `dpdk` job, and cannot be restarted inside the process. If EAL fails or you need other arguments, restart `wpg serve`. `wpg send` and `wpg bench` start a new process every time.

### CML2 and virtio

On a CML2 Ubuntu node the data interfaces are virtio-net devices. DPDK drives them with the virtio PMD (`net_virtio`), which is part of the standard DPDK packages.

- **Binding**: the guest normally has no IOMMU, so `vfio-pci` refuses to bind. Use `uio_pci_generic`, or enable vfio's no-IOMMU mode before binding:

  ```sh
  echo 1 | sudo tee /sys/module/vfio/parameters/enable_unsafe_noiommu_mode
  ```

  The mode is called "unsafe" because DMA is not isolated. That is acceptable in a lab VM.
- **Management interface**: keep it on the kernel (usually `ens2`). Bind only a data interface.
- **Queues**: the virtio PMD usually offers as many TX queues as the node has vCPUs or virtio queue pairs. A larger `--workers` fails with the queue count in the message.
- **Throughput**: the host's vhost path and the virtual link are the limit, not DPDK. Compare with `afpacket` on the same link before you rely on DPDK. On CML2 the gain is often small.
- **MAC address**: the NIC's MAC address does not matter for sending, because wpg sends the source MAC from the template. Transmitting does not need promiscuous mode.

### Limits

- Transmit only. `wpg capture` cannot receive through DPDK.
- Frames up to 2048 octets. wpg counts longer frames as `dropped`, so jumbo frames are not supported.
- When the TX ring is full, wpg retries for up to 10 ms, then counts the remaining frames as `dropped`.
- One job per port at a time. Workers share the port: worker `i` sends on TX queue `--queue` + `i`.
- EAL arguments are fixed for the life of the process.
- Shared DPDK libraries only. PMDs are loaded as plugins.

Expected performance on a physical NIC, from spec §2.2 (`docs/spec/03-tx-engine.md`), is several Mpps per core for AF_XDP and 10 Mpps or more per core for DPDK. Neither figure has been measured on hardware. Record your numbers with the checklist in `docs/perf.md`.

### Building the bindings (`dpdk-sys`)

```sh
cargo test -p dpdk-sys --features link     # bindings + EAL smoke test on a net_ring port
cargo build -p wpg-tx --features dpdk      # wpg-tx with the bindings linked
```

The bindings live in the `dpdk-sys` crate (ADR-0004) and are built only with the `dpdk` feature, so ordinary builds need no DPDK. The build finds DPDK with pkg-config (`libdpdk`, 23.11 or newer). Versions other than 24.11 and 23.11 build with a warning.

For DPDK built from source with meson and ninja, point pkg-config at that build and make the shared libraries findable:

```sh
export PKG_CONFIG_PATH=/opt/dpdk-24.11/lib/x86_64-linux-gnu/pkgconfig
export LD_LIBRARY_PATH=/opt/dpdk-24.11/lib/x86_64-linux-gnu
```

- DPDK 24.11 refuses to load PMD plugins from a directory with a world-writable parent, such as `/tmp`. Install DPDK under `/opt` or `/usr/local`.
- The smoke test and the backend's own tests (`cargo test -p wpg-tx --features dpdk --lib dpdk`) use virtual devices. They need no hugepages, no NIC and no root.

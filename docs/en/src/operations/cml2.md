# CML2 notes

Status: draft

This page shows how to run wpg on an Ubuntu node in Cisco CML2 and what to watch for. The node's interfaces are virtio-net devices, and `afpacket` is the backend to start with.

> **Verification status.** The statements about wpg's own behaviour (doctor checks, error messages, options) come from the code and from running `wpg` in a container. **Nothing has been measured on CML2 yet.** The figures in `docs/perf.md` come from the `lo` interface and the `null` backend, so they are only an upper bound for afpacket. The CML2-specific statements about bridges and MAC filtering are general Linux/KVM knowledge. Confirm them on your CML2 version.

## Prerequisites

- An Ubuntu node, 22.04 or later with kernel 5.15 or later, with at least one connected virtio-net interface. `wpg doctor` requires kernel 3.2 for TPACKET_V3 and 5.10 for AF_XDP.
- Two or more vCPUs. Sending keeps one thread busy, so leave a core for the OS.
- For the `pcap` backend only: a `wpg` binary built with `--features pcap`, and `libpcap0.8` on the node. `afpacket` needs no library.

## Building the lab

The smallest lab is one Ubuntu node running wpg and the device under test. To receive and verify as well, add a second Ubuntu node on the far side. See [Receive and verification](rx-verify.md).

```text
External Connector (NAT / bridge) ── ens2 [Ubuntu: wpg] ens3 ── device under test (IOSv, CSR1000v, XRv9k, FRR, ...) ── ens3 [Ubuntu: receiver (optional)]
```

1. **Management link**: connect the Ubuntu node's first interface (`ens2`) to an External Connector. Use this link only for deploying the binary, ssh and the web UI, never for test traffic.
2. **Data links**: connect the next interfaces (`ens3`, `ens4`, ...) to the device under test. An interface has no carrier until the nodes on both ends of the link are started.
3. **Node size**: give the node 2 or more vCPUs and 2 GiB of memory or more. With `--workers N`, the node needs N + 1 vCPUs or more. For DPDK, add the memory for the hugepages, which is 2 GiB for the default 1024 pages.
4. **Initial configuration**: in the Ubuntu node's Config (cloud-init user-data), add your ssh key. Add `ethtool`, `tcpdump` and `libpcap0.8` if you want them:

   ```yaml
   #cloud-config
   ssh_authorized_keys:
     - ssh-ed25519 AAAA... you@workstation
   packages: [ethtool, tcpdump]
   ```

5. **Deploy**: run `scripts/deploy.sh` from your workstation against the management address. Restrict sending to the data interfaces with `--iface`. See [Deploying](deploy.md).

   ```sh
   scripts/deploy.sh ubuntu@192.0.2.10 --service --iface ens3 --password-file ./wpg-password
   ```

6. **Web UI**: set a password and listen on `0.0.0.0:8080`. Alternatively, install the service with `--bind 127.0.0.1:8080` and open the web UI through an ssh tunnel (`ssh -L 8080:127.0.0.1:8080 ubuntu@192.0.2.10`). See [Authentication and TLS](security.md).

## Privileges: setcap or root

AF_PACKET sockets need `CAP_NET_RAW`. Run wpg as root, or grant the capabilities to the binary once:

```sh
sudo setcap cap_net_raw,cap_net_admin+eip /usr/local/bin/wpg
```

`wpg doctor` prints this command with the real path of the running binary. When the backend itself is refused, wpg prints: ``AF_PACKET needs CAP_NET_RAW: run as root or grant it with `sudo setcap cap_net_raw,cap_net_admin+ep $(command -v wpg)` ``.

- The capabilities are lost when the file is replaced. Run `setcap` again after every copy. `scripts/deploy.sh` does this for you.
- For a systemd service, use `AmbientCapabilities=CAP_NET_RAW CAP_NET_ADMIN` instead of file capabilities.
- File capabilities are ignored on filesystems mounted `nosuid`.

## Choosing the interface

```console
$ wpg ifaces
NAME  IDX  MAC                IPV4       IPV6  MTU    STATE         SPEED  DRIVER
lo    1    -                  127.0.0.1  -     65536  up, loopback  -      -
ifb0  2    66:00:97:e0:50:14  -          -     1500   down          -      -
ifb1  3    62:7f:e1:7b:e9:80  -          -     1500   down          -      -
eth0  4    02:fc:00:00:00:01  192.0.2.2  -     1400   up            -      virtio_net
```

This listing is from a development container, not from CML2.

- Pick the interface that is `up`, has the driver `virtio_net` and is wired to the link you want to test.
- Do not send on the management interface that carries your ssh session.
- Interface names on CML2 Ubuntu nodes are usually `ens2`, `ens3` and so on, in the order of the node's interfaces in the CML2 topology. Confirm the interface with the MAC address shown in the CML2 UI.
- Note the MTU. It sets the largest frame you can send. See [MTU and jumbo frames](#mtu-and-jumbo-frames).
- The interface must be `up` with carrier. An unconnected CML2 interface has no carrier.

## Walkthrough with `wpg doctor`

```console
$ wpg doctor
wpg doctor: environment check

✓ Raw sockets are available  [caps.raw_socket]
    euid/elevated=true CAP_NET_RAW=yes CAP_NET_ADMIN=yes bpf_writable=n/a
✓ At least one usable network interface is up  [iface.any_up]
    eth0
✓ Kernel supports AF_XDP (5.10 or newer)  [kernel.af_xdp]
    kernel 6.18.44-fc-v49 (need >= 5.10.0)
✓ Kernel supports TPACKET_V3  [kernel.tpacket_v3]
    kernel 6.18.44-fc-v49 (need >= 3.2.0)
! No hugepages configured (only needed for the DPDK backend)  [hugepages]
    0 x 2048 kB (0 free), 0 x 1048576 kB (0 free)
    → Reserve hugepages and bind the NIC to DPDK: echo 1024 | sudo tee /sys/kernel/mm/hugepages/hugepages-2048kB/nr_hugepages ; sudo dpdk-devbind.py --status (then: --bind=vfio-pci <PCI address>)
- Not applicable on this operating system  [npcap]
- Not applicable on this operating system  [backend.pcap]
✓ libpcap is available  [pcap_lib]
    /usr/lib/x86_64-linux-gnu/libpcap.so

5 ok, 1 warning(s), 0 failure(s)
```

The messages follow the CLI language. This output is in English.

- For afpacket, only three checks matter: `caps.raw_socket`, which fails when the privilege is missing, `iface.any_up` and `kernel.tpacket_v3`.
- The `hugepages` warning is expected unless you use DPDK.
- `wpg doctor --json` prints the same list for scripts.

Then test in three steps, from harmless to live traffic:

```sh
wpg send tpl.wpg.yaml --backend pcapfile -i /tmp/out.pcapng   # dry run: writes a pcapng, sends nothing
wpg send tpl.wpg.yaml -i eth0 --backend afpacket --rate 10kpps --count 1000
wpg bench --backend afpacket -i eth0 --duration 5             # 64-byte frames at an unlimited rate
```

Start with a low `--rate`. `wpg bench` sends into the CML2 link as fast as the link accepts.

## Promiscuous mode and MAC restrictions

**The sending node does not need promiscuous mode.** wpg's afpacket socket only transmits. wpg creates the socket with protocol 0, so the socket receives nothing. The restrictions are on the path:

- **Links between CML2 nodes**: the CML2 host implements these virtual links. A link may filter frames whose source MAC is not the MAC of the node interface, or may learn that MAC inconsistently. This matters for frames with spoofed source MACs, such as ARP sweeps and DHCP load with many client MACs. If the peer never sees such frames, test with the interface's real MAC as the source. If those frames arrive, the CML2 link is probably dropping the others. Confirm this on your CML2 version.
- **External Connector**: this is a bridge to the CML2 host network or to a physical NIC. The host bridge and any upstream switch may apply port security or MAC learning limits. High-rate traffic with many MACs can fill the CAM table of a physical switch, so send it only on an isolated segment.
- **Receiving side**: a CML2 router, or a second Ubuntu node running `tcpdump`, needs promiscuous mode only if the destination MAC is not its own: `sudo ip link set ens3 promisc on`.
- Use wpg only on lab networks you are authorised to test. See the [legal notice](../legal.md).

## MTU and jumbo frames

A frame can be at most MTU + 14 bytes long. The frame length is the Ethernet header plus the payload, without the FCS, so a 1514-byte frame needs an MTU of 1500.

- The `eth0` interface in the listing above has an MTU of 1400. The kernel rejects a 1514-byte frame on it with `EMSGSIZE`, and wpg counts the frame as `dropped`.
- Check the MTU with `wpg ifaces`. Keep template frames within MTU + 14, or raise the MTU on both ends: `sudo ip link set ens3 mtu 9000`.
- Jumbo frames also need every CML2 link and the peer node to allow them. Whether they do depends on the CML2 version and the node type.
- The afpacket ring sizes its slots from the interface MTU, up to 9216. wpg sends a frame larger than a slot through a second, plain socket.

## Expected afpacket performance on virtio

afpacket performance has not been measured on CML2. The only reference is the `lo` baseline in `docs/perf.md`: about 1.4–1.9 Mpps for 64-byte frames from one thread, limited by the loopback receive path.

On virtio-net, the path from the guest to the host is the limit: the virtio TX queue, the vhost thread on the CML2 host and the virtual link. Expect a rate below the `lo` figure that depends strongly on the host.

Try these options in order, and record your results with the checklist in `docs/perf.md`:

1. `--qdisc-bypass`
2. a larger `--batch`
3. `--pin-core`
4. `--no-tx-ring`, as a comparison

## `--qdisc-bypass`

`--qdisc-bypass` sets `PACKET_QDISC_BYPASS`, so frames skip the qdisc layer. On `lo`, this raised the 64-byte throughput by about 30%. In exchange:

- tc shaping, priorities and `netem` on the interface do not apply to the traffic;
- the qdisc statistics (`tc -s qdisc`) do not count the packets;
- a frame does not wait in the qdisc when the device queue is full. The kernel returns `ENOBUFS`, wpg retries for a short time and then counts the frame as `dropped`.

Leave the option off when you rely on `netem` for impairments.

## Receiving side: GRO, TSO and checksum offload

Offloads change what the receiver shows, not what wpg sent.

- **GRO and LRO**: with these enabled, `tcpdump` on a Linux receiver can show merged TCP frames larger than the MTU. Disable them for accurate captures: `sudo ethtool -K ens3 gro off lro off`.
- **Checksum offload on the sender** does not affect wpg frames. wpg builds the whole frame itself, including the checksums. A bad checksum that you asked for is sent as is.
- **"incorrect checksum" in a capture on the sender**: on virtio guests this appears only for packets from the kernel's own stack, not for wpg frames.
- `ethtool -k ens3` shows the current settings.

## Choosing a backend on CML2

| Backend | When to use it on CML2 (virtio-net) | Preparation |
|---|---|---|
| `afpacket` | **The default; start here.** Needs nothing extra and coexists with the management interface | `CAP_NET_RAW`; see [Privileges](#privileges-setcap-or-root) |
| `afxdp` | Worth comparing when `afpacket` tops out. virtio-net zero-copy needs a recent kernel. On most nodes you get copy mode, and the gap to `afpacket` is small | A build with `--features afxdp`, kernel 5.10+, enough queues (`ethtool -L`); see [AF_XDP](dpdk-afxdp.md#af_xdp) |
| `dpdk` | Takes the interface away from the kernel with the virtio PMD. The host's vhost path is the limit, so the gain depends on the host | A build with `--features dpdk`, hugepages, vfio no-IOMMU mode or `uio_pci_generic`; see [CML2 and virtio](dpdk-afxdp.md#cml2-and-virtio) |
| `pcap` | Only to follow the same procedure as on other operating systems | A build with `--features pcap`, `libpcap0.8` |

With any backend, check the frames with `--backend pcapfile` first and start with a low `--rate`. To compare performance, run `wpg bench` with each backend on the same link and record the results with the checklist in `docs/perf.md`. See [Performance tuning](tuning.md).

## Troubleshooting

| Symptom | Likely cause | Fix |
|---|---|---|
| `AF_PACKET needs CAP_NET_RAW ...`, EPERM, or `caps.raw_socket` fails | No privilege | Run as root, or run `sudo setcap cap_net_raw,cap_net_admin+eip $(command -v wpg)`. Run `setcap` again after replacing the binary. File capabilities do not work on `nosuid` mounts |
| ENOBUFS, or a non-zero `dropped` counter | The TX queue is full because the virtual link or vhost is slower than the send rate. wpg retries for about 100 ms, then drops the frames | Lower `--rate`, reduce `--batch`, try without `--qdisc-bypass`, check the peer and the link speed, compare with `--no-tx-ring` |
| Only frames of one size are `dropped` | The frame is larger than the MTU allows (`EMSGSIZE`) | Check the MTU with `wpg ifaces`. Shrink the frame, or raise the MTU on both ends |
| ``interface `ens3` is not available`` / `ENODEV` | Wrong name, or the interface was renamed | Run `wpg ifaces`. Names differ between the `eth0` and `ens3` styles |
| `iface.any_up` warns "No non-loopback interface is up with carrier" | The interface is down, or the CML2 link is not connected or not started | `sudo ip link set ens3 up`. Start the node and check the link in the CML2 topology |
| The sender counts packets but the peer sees none | Wrong link, MAC filtering on the CML2 link, VLAN mismatch, or a receiver that is not in promiscuous mode | Capture on the sending node's interface first, then on the peer. Try the real source MAC. Run `ip link set ... promisc on` on the receiver |
| Throughput far below the `lo` baseline | virtio/vhost limits, or one vCPU shared with other work | Give the node 2 or more vCPUs and use `--pin-core`. See [Performance tuning](tuning.md) |
| Rate lower than requested | The rate is above what the path sustains. The final report of `wpg send` shows the achieved rate | Lower the rate. See [Performance tuning](tuning.md) |

# Receive and verification

Status: draft

wpg can receive the frames it sends and check them. Stamp a signature into each frame on the sender, capture on the receiver, and wpg reports loss, reordering, duplicates and latency per stream.

```sh
# receiver: stop after 1000 matching frames
wpg capture -i eth1 -f "udp port 5001 and wpg" --count 1000 --verify -w rx.pcapng
# sender
wpg send templates/examples/eth-ipv4-udp-range.wpg.yaml -i eth0 --count 1000 --signature
```

A capture gives you:

- receive counters: frames, bytes, pps and bps, in total and for the frames that match a filter
- a tcpdump-style filter
- the first N matching frames, as hex and decoded
- the matching frames saved as pcapng
- per-stream loss, reordering, duplicates and latency from the signatures

| Interface | Where |
|---|---|
| CLI | [`wpg capture`](../reference/cli.md#wpg-capture) |
| Web UI | the **Receive** page, see [Web UI](#web-ui) |
| API | [`/api/captures`](../reference/api.md) |

For a one-screen send-and-measure workflow in the web UI, use the [Traffic test](traffic-test.md) page.

## Examples

### Same host over `lo` (Linux)

```sh
# terminal 1: receive (ends after 1000 frames)
wpg capture -i lo -f "udp port 5001 and wpg" --count 1000 --verify -w rx.pcapng
# terminal 2: send
wpg send templates/examples/eth-ipv4-udp-range.wpg.yaml -i lo --backend afpacket \
  --count 1000 --rate 50kpps --signature --stream-id 9
```

Receiver output:

```text
#   0  12:54:03.823537753    106 B  ethernet2 / ipv4 / udp / raw  [wpg stream 9 seq 0]
...
matched    1000 pkts  106000 bytes
saved      1000 pkts to rx.pcapng
signed     1000 with a signature, 0 without
stream 9     received 1000  seq 0-999  lost 0 (0.000%)  reordered 0  duplicates 0
             latency min 96.4 µs  avg 190.5 µs  max 829.9 µs  jitter 5.6 µs
```

### Two hosts

1. On the receiver, start `wpg capture -i eth1 --verify -f "udp and wpg"`.
2. On the sender, run `wpg send … --signature`.

Loss and ordering need no clock synchronisation. For latency, synchronise both clocks, for example with PTP.

### Without a NIC (every OS)

```sh
wpg send templates/examples/eth-ipv4-udp-range.wpg.yaml --backend pcapfile -i tx.pcapng \
  --count 500 --signature
wpg capture --backend pcapfile -i tx.pcapng --verify
```

A capture taken elsewhere, such as on a switch mirror port, can be verified offline the same way.

## Receive backends

Choose the backend with `--backend`.

| Backend | OS | Notes |
|---|---|---|
| `afpacket` | Linux | Receives through an `AF_PACKET` raw socket. `-i any` receives on every interface. Needs `CAP_NET_RAW`, see [Permissions](../getting-started/permissions.md). |
| `pcap` | all | libpcap or Npcap. Available only in builds with `--features pcap`. |
| `pcapfile` | all | Replays a pcap or pcapng file as if its frames had just been received, with their recorded timestamps. Give the file path instead of an interface. |
| `null` | all | Receives nothing. For tests. |

Details that affect the counters:

- **Frames this host sends**: `afpacket` does not count them by default, so a frame sent and received on `lo` counts once. `--include-outgoing` counts them too. With `pcap` on Windows, outgoing frames cannot be excluded.
- **Kernel drops**: `afpacket` shows them as `dropped`.
- **`pcapfile` rates**: replay is instant, so pps and bps show the processing speed, not the original rate.

## Filters

The filter syntax is a subset of tcpdump / BPF. wpg evaluates filters in user space, so they behave the same on every backend. An empty filter matches every frame. Keywords are case-insensitive.

| Syntax | Meaning |
|---|---|
| `and` / `&&`, `or` / `\|\|`, `not` / `!`, `( )` | Logic (precedence not > and > or) |
| `ether [src\|dst] host <MAC>`, `ether src <MAC>` | Source / destination MAC (`00:11:22:33:44:55`, `0011.2233.4455`) |
| `ether proto <number\|ip\|ip6\|arp\|vlan\|mpls\|lldp\|pppoe>` | EtherType (tag types count too) |
| `broadcast`, `multicast` (optionally after `ether`) | All-ones / multicast destination MAC |
| `vlan [<id>]` | Has an 802.1Q / 802.1ad tag (with an id: any tag with that id) |
| `mpls` | MPLS (0x8847 / 0x8848) |
| `ip`, `ip6`, `arp`, `rarp` | L3 type |
| `tcp`, `udp`, `sctp`, `icmp`, `icmp6` | Transport type |
| `ip proto <number\|name>`, `ip6 proto …`, `proto …` | IP protocol number (names such as `ospf`, `gre`, `pim`, `vrrp` work too) |
| `[src\|dst] host <address>`, `src <address>` | IPv4 / IPv6 address (also ARP sender / target addresses) |
| `[src\|dst] net <address/len>`, `net <address> mask <mask>` | Network |
| `[tcp\|udp\|sctp] [src\|dst] port <n>` | Port |
| `[tcp\|udp\|sctp] [src\|dst] portrange <low>-<high>` | Port range |
| `less <n>`, `greater <n>`, `len <\|<=\|>\|>=\|==\|!= <n>` | Frame length (without FCS) |
| `wpg` (`signature`) | Frames carrying a wpg signature |

Examples: `udp dst port 5001 and wpg`, `vlan 100 and not arp`, `ip6 and net 2001:db8::/32`.

Differences from tcpdump:

- `vlan` does not shift the offsets of later primitives. Every primitive looks inside the VLAN tags.
- `host` and `net` also match ARP addresses.
- Byte-offset expressions such as `ip[0] & 0xf` are not supported.
- Every received frame is copied to user space, because matching happens there.

A syntax error is reported with its position. `wpg capture` exits with status 2, the API answers 400, and the web UI shows the error below the filter field.

## Signatures

A signature lets the receiver identify each frame of a stream. Turn signatures on in one of these ways:

| Interface | Setting |
|---|---|
| CLI | `wpg send --signature` |
| API | `"signature": true` in the job |
| Web UI | **Stamp a verification signature** under **Advanced** in the **New job** form |

wpg writes the signature over the **last 24 octets** of every frame:

| Offset | Size | Content |
|---:|---:|---|
| 0 | 4 | magic `57 50 47 01` (`"WPG"` + version 1) |
| 4 | 4 | stream id (big endian) |
| 8 | 8 | sequence number within the stream (from 0) |
| 16 | 8 | TX time (nanoseconds since the Unix epoch) |

- **Give the template at least 24 octets of payload.** Only payload or Ethernet padding is overwritten. The sender skips the Ethernet, 802.1Q, 802.1ad, IPv4, IPv6 (with extension headers), UDP, TCP, ICMP and ICMPv6 headers. A frame with fewer than 24 octets after them is sent unchanged and counted as `unsigned` in the statistics.
- **Checksums stay valid.** UDP, TCP, ICMP and ICMPv6 checksums are updated incrementally (RFC 1624). An IPv4 UDP checksum of 0 (not computed) stays 0. Other checksums, such as OSPF or GRE, are not updated.
- **Stream ids**: the id is `--stream-id` (default 0) plus the stream index, so the streams of a mixed job get distinct ids.
- **Sequence numbers** count per stream from 0, across all workers.
- **TX time** is taken once per batch.

The receiver looks for the magic within the last 92 octets of a frame. Ethernet padding or an FCS added on the way therefore does not hide the signature.

## Reading the verification results

With `--verify` (`verify` in the API, **Verify signatures (loss, order, latency)** in the web UI), wpg aggregates the signatures of the matching frames per stream:

| Field | Meaning |
|---|---|
| received | Frames received with that stream id |
| seq first–last | Lowest and highest sequence number received |
| lost | `(highest − lowest + 1) − distinct sequence numbers received` |
| reordered | Frames that arrived after a higher sequence number |
| duplicates | Sequence numbers received twice within the last 65536 sequence numbers. Older repeats count as reordered |
| latency min / avg / max | Receive time − TX time |
| jitter | Mean absolute difference between consecutive latencies |

- **lost is an estimate.** Frames sent before the capture started are below the lowest sequence number and are not counted. Frames still in flight at the time of the snapshot are not counted either.
- **Latency needs a shared clock**: the same host, or hosts synchronised with PTP or NTP. Negative values mean the clocks disagree.
- Latency includes the kernel network stack and batching.

## Web UI

On the **Receive** page, fill in **New capture** and press **Start capture**.

| Field | Purpose |
|---|---|
| **Backend**, **Interface** | Where to receive. With the `pcapfile` backend the field becomes **Capture file** |
| **Filter** | Checked while you type |
| **Packet count**, **Duration** | When the capture stops |
| **Frames to keep** | How many of the first matching frames are kept for display |
| **Save as pcapng (file name)** | Also writes the matching frames to a file |
| **Verify signatures (loss, order, latency)** | Turns on the per-stream verification |

While the capture runs, the counters, rates and per-stream verification results update live. Select one of the kept frames to see its octets and decoded layers. After the capture ends, **Download pcapng** downloads the saved file.

![A pcapfile capture of a signed dry run: counters, per-stream verification and the first frames with one decoded](../images/receive.png)

**Capture file** and the save file are file names under `captures/` in the server's data directory. Job dry runs are written to the same directory.

## Limitations

- **Rate**: receiving more than a few hundred thousand pps is out of scope, because filters run in user space and `afpacket` calls `recvfrom` once per frame. At high rates, compare the receive counters with NIC or switch statistics.
- **Timestamps**: saved pcapng files have microsecond timestamps.
- **Capture features**: ring buffers, file rotation and kernel BPF are out of scope.

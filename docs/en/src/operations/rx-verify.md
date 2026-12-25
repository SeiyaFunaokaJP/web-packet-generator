# Receive and verification

Status: draft

wpg can receive the frames it sends and check them. The sender stamps a signature into each frame, and the receiver reports loss, reordering, duplicates and latency per stream.

A capture gives you:

- receive counters: frames, bytes, pps and bps, in total and for the frames that match a filter
- a tcpdump-style filter
- the first N matching frames, as hex and decoded
- the matching frames saved as pcapng
- per-stream verification from the signatures

Use the CLI ([`wpg capture`](../reference/cli.md#wpg-capture)), the **Receive** page of the web UI, or the API ([`/api/captures`](../reference/api.md)). To send and measure on one screen, use the [Traffic test](traffic-test.md) page.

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

Start `wpg capture -i eth1 --verify -f "udp and wpg"` on the receiver first, then run `wpg send … --signature` on the sender. To measure latency, synchronise both clocks, for example with PTP.

### Without a NIC (every OS)

```sh
wpg send templates/examples/eth-ipv4-udp-range.wpg.yaml --backend pcapfile -i tx.pcapng \
  --count 500 --signature
wpg capture --backend pcapfile -i tx.pcapng --verify
```

A capture taken elsewhere, such as on a switch mirror port, can be verified offline the same way.

## Receive backends

| Backend | OS | Notes |
|---|---|---|
| `afpacket` | Linux | `AF_PACKET` raw socket. `-i any` receives on every interface. Needs `CAP_NET_RAW`, see [Permissions](../getting-started/permissions.md). Kernel drops are shown as `dropped`. |
| `pcap` | all | libpcap or Npcap, only in builds with `--features pcap`. |
| `pcapfile` | all | Replays a pcap or pcapng file with its recorded timestamps. Give the file path instead of an interface. Replay is instant, so pps and bps show the processing speed. |
| `null` | all | Receives nothing. For tests. |

`afpacket` does not count frames this host sends, so a frame sent and received on `lo` counts once. `--include-outgoing` counts them too. With `pcap` on Windows, outgoing frames cannot be excluded.

## Filters

The filter syntax is a subset of tcpdump / BPF and behaves the same on every backend. An empty filter matches every frame. Keywords are case-insensitive.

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

A syntax error is reported with its position. `wpg capture` exits with status 2, the API answers 400, and the web UI shows the error at the filter field.

## Signatures

Turn signatures on with `wpg send --signature`, with `"signature": true` in an API job, or with **Stamp a verification signature** under **Advanced** in the **New job** form. wpg then writes a signature over the **last 24 octets** of every frame:

| Offset | Size | Content |
|---:|---:|---|
| 0 | 4 | magic `57 50 47 01` (`"WPG"` + version 1) |
| 4 | 4 | stream id (big endian) |
| 8 | 8 | sequence number within the stream (from 0) |
| 16 | 8 | TX time (nanoseconds since the Unix epoch) |

- **Give the template at least 24 octets of payload.** Only payload or Ethernet padding after the Ethernet, VLAN, IPv4, IPv6, UDP, TCP and ICMP / ICMPv6 headers is overwritten. A shorter frame is sent unchanged and counted as `unsigned`.
- UDP, TCP, ICMP and ICMPv6 checksums stay valid. Other checksums, such as OSPF or GRE, are not updated.
- The stream id is `--stream-id` (default 0) plus the stream index, so the streams of a mixed job get distinct ids.
- Sequence numbers count per stream from 0, across all workers. The TX time is taken once per batch.

Ethernet padding or an FCS added on the way does not hide the signature: the receiver looks for the magic within the last 92 octets.

## Reading the verification results

With `--verify` (`verify` in the API, **Verify signatures (loss, order, latency)** in the web UI), wpg aggregates the signatures of the matching frames per stream:

| Field | Meaning |
|---|---|
| received | Frames received with that stream id |
| seq first–last | Lowest and highest sequence number received |
| lost | `(highest − lowest + 1) − distinct sequence numbers received` |
| reordered | Frames that arrived after a higher sequence number |
| duplicates | Sequence numbers received twice within the last 65536 sequence numbers. Older repeats count as reordered |
| latency min / avg / max | Receive time − TX time, including the kernel network stack and batching |
| jitter | Mean absolute difference between consecutive latencies |

- **lost is an estimate.** Frames sent before the capture started and frames still in flight are not counted.
- **Latency needs a shared clock**: the same host, or hosts synchronised with PTP or NTP. Negative values mean the clocks disagree.

## Web UI

On the **Receive** page, fill in **New capture** and press **Start capture**. The form has the same settings as `wpg capture`: backend, interface, **Filter** (checked while you type), **Stop after (frames)**, **Stop after (time)**, **Frames to keep**, **Save as pcapng (file name)** and **Verify signatures (loss, order, latency)**.

While the capture runs, the counters, rates and per-stream results update live. Select a kept frame to see its octets and decoded layers. After the capture ends, **Download pcapng** downloads the saved file.

![A pcapfile capture of a signed dry run: counters, per-stream verification and the first frames with one decoded](../images/receive.png)

With the `pcapfile` backend, **Capture file** and the save file are file names under `captures/` in the server's data directory. Job dry runs are written there too.

## Limitations

- Receiving more than a few hundred thousand pps is out of scope: filters run in user space and `afpacket` calls `recvfrom` once per frame. At high rates, compare the receive counters with NIC or switch statistics.
- Saved pcapng files have microsecond timestamps.
- Ring buffers, file rotation and kernel BPF are out of scope.

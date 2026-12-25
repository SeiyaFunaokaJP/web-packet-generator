# SNMP tool

Status: draft

wpg includes an SNMP manager. Read a device's counters while you load a link, or check that a trap is sent, without a second tool. Open **SNMP** in the web UI, or use the API under [`/api/snmp`](../reference/api.md).

- Get, GetNext, GetBulk, Walk and Set over SNMPv1, v2c and v3
- SNMPv3 USM with authentication (MD5, SHA-1, SHA-224, SHA-256, SHA-384, SHA-512) and privacy (DES, AES-128, AES-192, AES-256). The agent's engine ID is discovered automatically
- Sending and receiving traps and informs
- MIB upload, with values shown by name, enumeration, display hint and unit
- pcap recording of the exchanged SNMP datagrams

The screen has three tabs. The **Record pcap** switch in the header applies to all of them.

## Query a device (Operations tab)

1. Fill in the **Target**: host, port and version, then the community (v1, v2c) or the user, security level, protocols and pass phrases (v3).
2. Under **OIDs / object names**, type names or OIDs separated by spaces, such as `ifDescr.1`, `IF-MIB::ifTable`, `sysUpTime.0` or `1.3.6.1.2.1.1`. Names from the loaded MIBs are completed.
3. Press a request button.

| Button | Returns |
|---|---|
| **Get** | The value of each instance. Give `sysDescr.0` for a scalar and `ifDescr.1`, with the INDEX, for a table column. `sysDescr` or `ifTable` alone returns `noSuchObject` |
| **GetNext** | The one instance after each OID |
| **GetBulk** (v2c / v3) | Up to **Max-repetitions** instances after each OID. GetBulk does not stop at the end of the subtree, so values outside the requested OIDs can be included |
| **Walk** | The whole subtree of each OID, with GetBulk on v2c / v3 and GetNext on v1. **Walk limit** counts all OIDs together |

- **Pick from the MIB tree** adds and removes OIDs with check boxes. Scalars get `.0`.
- **Save profile** keeps a target in the browser. **Communities and pass phrases are never stored, neither in profiles nor on the server.**
- **Auto refresh** repeats the last read operation at the chosen interval. Counter32 and Counter64 values then show a per-second rate and a sparkline.

### How results are shown

Each value is listed with its name and type, formatted with the MIBs:

| Raw | Shown |
|---|---|
| `ifOperStatus` 1 | `up(1)` |
| MacAddress (`1x:`) | `00:1b:21:aa:bb:cc` |
| DateAndTime | `2026-10-27,13:5:9.4,+9:0` |
| TimeTicks 12345678 | `1d 10:17:36.78 (12345678)` |
| `hrMemorySize` 8048 | `8048 KBytes` (UNITS) |
| OID value | `IF-MIB::ifIndex` |

**Raw values** turns the formatting off. **Table view** shows a table from a walk, such as ifTable, as rows and columns keyed by the INDEX. Values outside the tables are listed above them.

### Set values

**Set** takes rows of OID, type and value. Type `auto` takes the type from the MIB and accepts enumeration labels such as `down`. For an object that no loaded MIB knows, choose the type by its net-snmp letter: `i` `u` `c` `C` `t` `a` `o` `s` `x` `d` `n`. Agent errors such as `notWritable` are shown with the result.

## Receive and send traps (Traps tab)

**Receive**: set the **Listen address** (default `0.0.0.0:162`, see [Listen on UDP 162](#listen-on-udp-162)) and press **Start**. To restrict the senders, list the **Accepted communities** and add SNMPv3 users first.

Notifications appear as they arrive, with the trap OID and bindings named by the MIBs. Informs are acknowledged automatically. Messages with a wrong community or failed authentication are listed with the error.

**Send**: enter the trap OID, for example `linkDown`, and one binding per line as "object value" or "object type value". Then press **Send**. The trap goes to the target of the Operations tab. Tick **Inform (wait for the acknowledgement)** to send an inform instead. On v1, wpg converts the notification to a Trap-PDU (RFC 3584). For v3 traps, wpg is the authoritative engine.

## Load MIBs (MIBs tab)

Drop MIB files on the upload area, or press **Choose files**. Accepted extensions are `.mib`, `.txt`, `.my`, `.smi`, `.asn` and `.asn1`. The files are stored under `<data_dir>/mibs` and loaded at once.

| State | Meaning |
|---|---|
| **loaded** | Everything resolved |
| **loaded with problems** | Some definitions do not resolve, or an imported module is missing. Upload the missing modules that are named. Vendor MIBs usually need common modules such as `CISCO-SMI` |
| **not usable** | Nothing resolved |

Typical flaws of vendor MIBs, such as unknown macros or broken definitions, become warnings, and the rest of the module stays usable.

Deleting an uploaded module deletes its file, with every module in that file. Bundled modules cannot be deleted, but uploading a newer version with the same name replaces them.

In the **MIB tree**, **Module to show** narrows the tree to one module, and **Use in a request** copies an object's name to the Operations tab. The Get, GetNext and Walk buttons run the request there directly.

Bundled MIBs: SNMPv2-SMI, SNMPv2-TC, SNMPv2-CONF, SNMPv2-MIB, RFC1155-SMI, RFC-1212, RFC-1215, RFC1213-MIB, IANAifType-MIB, IF-MIB, INET-ADDRESS-MIB, IP-MIB, HOST-RESOURCES-MIB, SNMP-FRAMEWORK-MIB, SNMP-USER-BASED-SM-MIB, UUID-TC-MIB, IANA-ENTITY-MIB and ENTITY-MIB.

## Record the SNMP packets as pcap

Turn on **Record pcap** to record every SNMP datagram wpg sends or receives. Download the recording as `.pcap` or `.pcapng` and open it in Wireshark.

- IP addresses and ports are the real ones. The MAC addresses are placeholders: `02:00:00:00:00:01` for wpg and `02:00:00:00:00:02` for the peer.
- At most 100,000 frames are kept, in memory.

## Configuration

The SNMP tool is enabled by default.

```toml
[snmp]
enabled = true        # SNMP tool screen and API
trap_listen = ""      # e.g. "0.0.0.0:162"; empty = trap receiver not started at boot (can be started from the UI)
mib_dir = ""          # default <data_dir>/mibs
```

With `trap_listen` set, the trap receiver starts with the server. That receiver accepts any community and has no v3 users. To change that, restart the receiver from the Traps tab.

## Listen on UDP 162

Ports below 1024 need root or `CAP_NET_BIND_SERVICE`:

```sh
sudo setcap cap_net_bind_service=+ep "$(command -v wpg)"
```

Alternatively, listen on a port such as `0.0.0.0:1162` and point the devices' trap destination port there.

## Limits

- The trap receiver does not enforce the SNMPv3 time window, so late messages are still shown.
- The trap receiver accepts noAuthNoPriv v3 messages from any user name.
- v3 pass phrases need at least 8 characters.
- The MIB parser looks up names and types. It is not a strict SMI validator.

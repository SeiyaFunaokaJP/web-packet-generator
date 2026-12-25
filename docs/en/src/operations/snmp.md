# SNMP tool

Status: draft

wpg includes an SNMP manager. You can read a device's counters while you load a link, or check that a trap is sent, without a second tool. Open **SNMP** in the web UI, or use the API under [`/api/snmp`](../reference/api.md).

| Feature | Details |
|---|---|
| Requests | Get, GetNext, GetBulk, Walk and Set over SNMPv1, v2c and v3 |
| SNMPv3 USM | noAuthNoPriv, authNoPriv and authPriv. Authentication: MD5, SHA-1, SHA-224, SHA-256, SHA-384, SHA-512. Privacy: DES, AES-128, AES-192, AES-256. The agent's engine ID is discovered automatically |
| Notifications | Sending and receiving traps and informs |
| MIBs | Upload your own. Values are shown with names, enumerations, display hints and units |
| Recording | The exchanged SNMP datagrams as pcap or pcapng |

The screen has three tabs: **Operations**, **Traps** and **MIBs**. The **Record pcap** switch in the header applies to all of them. The design is described in [ADR-0010](https://github.com/SeiyaFunaokaJP/web-packet-generator/blob/main/docs/adr/0010-snmp-manager.md).

## Query a device (Operations tab)

1. Fill in the **Target**: host, port and version. For v1 and v2c, enter the community. For v3, enter the user, security level, protocols and pass phrases.
2. Under **OIDs / object names**, type object names or OIDs, separated by spaces. Names from the loaded MIBs are completed. Examples: `ifDescr.1`, `IF-MIB::ifTable`, `sysUpTime.0`, `1.3.6.1.2.1.1`.
3. Press **Get**, **GetNext**, **GetBulk** or **Walk**.

| Button | Returns |
|---|---|
| **Get** | The value of each given instance. Give `sysDescr.0` for a scalar and `ifDescr.1`, with the INDEX, for a table column. `sysDescr` or `ifTable` alone returns `noSuchObject`, and the result says so |
| **GetNext** | The one instance after each OID |
| **GetBulk** (v2c / v3) | Up to **Max-repetitions** instances after each OID, in one request. GetBulk does not stop at the end of the subtree, so the result can include values outside the requested OIDs |
| **Walk** | The whole subtree of each OID, in the order given. **Walk limit** counts all OIDs together |

Walk uses GetBulk on v2c and v3, and GetNext on v1. A walk stops at the end of the subtree, at `endOfMibView`, or at an OID that does not increase. For an instance such as `sysDescr.0`, Walk returns the Get result.

Other controls:

- **Pick from the MIB tree** opens the tree, either whole or for one module. Tick an object to add its OID to the field. Untick the object to remove the OID. Scalars get `.0`.
- **Save profile** keeps a target in the browser. **Communities and pass phrases are never stored, neither in profiles nor on the server.**
- **Auto refresh** repeats the last read operation at the chosen interval. Counter32 and Counter64 values then show a per-second rate, calculated from the previous poll, and a sparkline. Counter32 wraps are handled.

### How results are shown

The result names the OIDs that were requested and lists each value as name, type and value. Values are formatted with the MIBs:

| Raw | Shown |
|---|---|
| `ifOperStatus` 1 | `up(1)` |
| MacAddress (`1x:`) | `00:1b:21:aa:bb:cc` |
| DateAndTime | `2026-10-27,13:5:9.4,+9:0` |
| TimeTicks 12345678 | `1d 10:17:36.78 (12345678)` |
| `hrMemorySize` 8048 | `8048 KBytes` (UNITS) |
| OID value | `IF-MIB::ifIndex` |

- **Raw values** shows the values without MIB formatting.
- **Table view** shows a conceptual table from a walk, such as ifTable, as rows and columns keyed by the INDEX. Values outside the tables are listed above them, for example `ifNumber.0` when you walk `interfaces`.

### Set values

**Set** takes rows of OID, type and value.

- Type `auto` takes the type from the MIB and accepts enumeration labels such as `down`.
- For an object that no loaded MIB knows, choose the type. The letters are the same as in net-snmp: `i` `u` `c` `C` `t` `a` `o` `s` `x` `d` `n`.
- Agent errors such as `notWritable` or `wrongType` are shown with the result.

## Receive and send traps (Traps tab)

**Receive**

1. Set the **Listen address**. The default is `0.0.0.0:162`; see [Listen on UDP 162](#listen-on-udp-162) for the permission.
2. Optionally list the **Accepted communities** and add SNMPv3 users. An empty community list accepts any community.
3. Press **Start**.

Notifications appear as they arrive, with the trap OID and bindings named by the MIBs. Informs are acknowledged automatically. Messages with a wrong community or failed authentication are listed too, with the error. The API delivers notifications as WebSocket `snmp_trap` events.

**Send**

Traps are sent to the target of the Operations tab.

1. Enter the trap OID, for example `linkDown`.
2. Enter the bindings, one per line, as "object value" or "object type value".
3. To wait for an acknowledgement, tick **Inform (wait for the acknowledgement)**.
4. Press **Send**.

On v1, wpg converts the notification to a Trap-PDU (RFC 3584). For v3 traps, wpg is the authoritative engine.

## Load MIBs (MIBs tab)

Drop MIB files on the upload area, or press **Choose files**. Accepted extensions are `.mib`, `.txt`, `.my`, `.smi`, `.asn` and `.asn1`. The files are stored under `<data_dir>/mibs` (setting `snmp.mib_dir`) and loaded at once.

The module list shows the load state of each module:

| State | Meaning |
|---|---|
| **loaded** | Everything resolved |
| **loaded with problems** | Some definitions do not resolve, or an imported module is missing. The missing modules are named, so upload them too. Vendor MIBs usually need common modules such as `CISCO-SMI` |
| **not usable** | Nothing resolved |

- Typical flaws of vendor MIBs become warnings, and the rest of the module stays usable. Examples are comment banners, unknown macros, missing imports and broken definitions.
- Deleting an uploaded module deletes its file, with every module in that file.
- Bundled modules cannot be deleted. Uploading a newer version with the same name replaces a bundled module.

### Browse the MIB tree

The **MIB tree** shows the description, syntax, access, enumerations and INDEX of each object.

- **Module to show** narrows the tree to one uploaded or bundled module. The tree then starts at that module's top nodes instead of 1.3.6.1 and shows only the objects the module defines. The magnifier button in the module list does the same.
- **Use in a request** copies the name to the Operations tab. Scalars get `.0`.
- The Get, GetNext and Walk buttons switch to the Operations tab, run the request and scroll to the result. The Get button appears for scalars only.

### Bundled MIBs

SNMPv2-SMI, SNMPv2-TC, SNMPv2-CONF, SNMPv2-MIB, RFC1155-SMI, RFC-1212, RFC-1215, RFC1213-MIB, IANAifType-MIB, IF-MIB, INET-ADDRESS-MIB, IP-MIB, HOST-RESOURCES-MIB, SNMP-FRAMEWORK-MIB, SNMP-USER-BASED-SM-MIB, UUID-TC-MIB, IANA-ENTITY-MIB and ENTITY-MIB. These are IETF MIB modules extracted from the RFCs.

## Record the SNMP packets as pcap

Turn on **Record pcap** to record every SNMP datagram wpg sends or receives: requests, responses, traps and informs. Download the recording as `.pcap` or `.pcapng` and open it in Wireshark.

- The datagrams travel over ordinary UDP sockets, so wpg synthesises the Ethernet, IP and UDP headers. Addresses and ports are the real ones.
- The MAC addresses are placeholders: `02:00:00:00:00:01` for wpg and `02:00:00:00:00:02` for the peer.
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

Without the permission, the receiver fails to start and the error says why. As an alternative, listen on a port such as `0.0.0.0:1162` and point the devices' trap destination port there.

## Limits

- The trap receiver does not enforce the SNMPv3 time window (notInTimeWindow), so late messages are still shown.
- The trap receiver accepts noAuthNoPriv v3 messages from any user name.
- v3 pass phrases need at least 8 characters. RFC 3414 recommends this length and most devices enforce it.
- The MIB parser looks up names and types. It is not a strict SMI validator.

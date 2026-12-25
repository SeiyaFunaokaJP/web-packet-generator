# DHCP server

Status: draft

wpg includes a DHCP server for test networks. Connect the wpg host directly to the device under test, such as a router, CPE or host, and hand it addresses and prefixes. Open **DHCP** in the web UI, or use the API under [`/api/dhcp`](../reference/api.md).

| Feature | Details |
|---|---|
| DHCPv4 | Address pool, subnet mask, routers, DNS, domain name, NTP, reservations (MAC → IP), relays (giaddr / option 82) |
| DHCPv6 | Addresses (IA_NA), prefix delegation (IA_PD), DNS servers, domain search list, Rapid Commit |
| Router advertisements (RA) | The M and O flags that make hosts use DHCPv6, and an optional on-link prefix |
| Interface addresses | Static addresses, temporary from the screen or persistent with netplan at deploy time |
| Monitoring | The lease table and an activity log |

The DHCP server runs on Linux only. The design is in [ADR-0012](https://github.com/SeiyaFunaokaJP/web-packet-generator/blob/main/docs/adr/0012-dhcp-server.md) (Japanese).

## Choose the interface

The server answers on **one interface only**. The management interface never sees DHCP, because the server's sockets are bound to the chosen interface with `SO_BINDTODEVICE`.

### At deploy time (recommended)

```sh
scripts/deploy.sh user@host --service --iface ens3 \
    --dhcp-iface ens3 --dhcp-iface-addr 192.168.100.1/24,2001:db8:1::1/64
```

| Option | Effect |
|---|---|
| `--dhcp-iface ens3` | Writes `WPG_DHCP__IFACE=ens3` into `/etc/wpg/wpg.env`. The screen can then no longer change the interface. The service also gets a drop-in with `CAP_NET_BIND_SERVICE` for ports 67 and 547 |
| `--dhcp-iface-addr` | Gives the interface static addresses. The script writes `/etc/netplan/90-wpg-ens3.yaml` and runs `netplan apply`. The DHCP client and RA acceptance are turned off on the interface |

The script refuses to change an interface that carries the default route. To undo `--dhcp-iface-addr`, delete the netplan file and run `sudo netplan apply`.

From Windows, run `deploy.ps1 -DhcpIface ens3 -DhcpIfaceAddr 192.168.100.1/24`. In an answer file, set `dhcp_iface=` and `dhcp_iface_addr=`.

### In wpg.toml

```toml
[dhcp]
enabled = true
iface = "ens3"
```

With an empty `iface`, you choose the interface on the screen from the interfaces in `tx.allowed_ifaces`.

## Use the DHCP screen

Enter the settings and press **Save and start** in the header. The button saves the settings and starts the server, or restarts a running one. **Stop** stops the server. If the server is running when wpg stops, the server starts again with wpg.

Settings are kept in `<data_dir>/dhcp.json` and leases in `<data_dir>/dhcp-leases.json`.

### Status

Shows the interface, the DHCPv4 server identifier, the DHCPv6 server DUID, the addresses wpg added, and the packet counters.

### Settings

**Interface addresses (static IP)**

- Enter addresses such as `192.168.100.1/24, 2001:db8:1::1/64`. wpg adds them to the interface when the server starts and brings the link up.
- When the server stops, wpg removes the addresses it added.
- For addresses that survive a reboot, use `--dhcp-iface-addr` at deploy time.
- The first IPv4 address becomes the DHCPv4 server identifier. **Server identifier (empty: interface address)** overrides it.

**DHCPv4**

- Set the range start and end, subnet mask, lease time, routers, DNS servers, domain name and NTP servers. Separate list items with commas or spaces.
- T1 is 1/2 of the lease time and T2 is 7/8.
- Reservations take one `MAC IP` pair per line. A reserved address may be outside the range.

**DHCPv6**

- **Addresses (IA_NA)** hands out one address of the range per IA.
- **Prefix delegation (IA_PD)** cuts the pool prefix into prefixes of the delegated length. For example, a pool of `2001:db8:100::` / 40 with a delegated length of 56.
- Also set the preferred and valid lifetimes, DNS servers, domain search list, the ADVERTISE preference and Rapid Commit.
- T1 is 1/2 of the preferred lifetime and T2 is 4/5.

**Router advertisements**

Hosts use DHCPv6 only when an RA sets the M flag (addresses) or the O flag (other configuration). Turn on **Send router advertisements** when no router on the link sends RAs.

- wpg sets M when IA_NA is on, and always sets O.
- An on-link prefix adds a Prefix Information option. **SLAAC for the prefix (A flag)** sets the A flag in that option.
- With a router lifetime of 0, hosts do not use wpg as a default router.

### Leases

Lists the bound, offered and declined leases. A declined lease is an address that a client reported as already in use (DECLINE).

- Deleting a lease only removes wpg's record. The client keeps the address until it renews.
- Expired leases are removed automatically.

### Activity

Lists requests and replies, newest first, such as `DISCOVER → OFFER`, `SOLICIT → ADVERTISE` and the RAs sent. When wpg sends no reply, the log gives the reason: pool exhausted, another server selected, or unknown server identifier.

## Permissions

| Action | Needs |
|---|---|
| Listening on ports 67 / 547 | `CAP_NET_BIND_SERVICE` |
| Sending RAs (raw ICMPv6) | `CAP_NET_RAW` |
| Adding interface addresses | `CAP_NET_ADMIN` |

The systemd service installed by `deploy.sh` always has `CAP_NET_RAW` and `CAP_NET_ADMIN`. `CAP_NET_BIND_SERVICE` comes from the `bind-service.conf` drop-in. The script adds the drop-in only with `--dhcp-iface`, or when `snmp.trap_listen` is set in `wpg.toml`.

When you run wpg by hand, grant the capabilities to the binary:

```sh
sudo setcap cap_net_raw,cap_net_admin,cap_net_bind_service+eip /usr/local/bin/wpg
```

## Limitations

- Another DHCP server on the same link conflicts with wpg. Use the DHCP server on test interfaces only.
- DHCPv4 replies go to the relay when the request was relayed, by unicast to renewing clients, and by broadcast otherwise.
- DHCPv6 relay messages (RELAY-FORW) are not answered.
- Static DHCPv6 assignments (DUID → address) are not supported.

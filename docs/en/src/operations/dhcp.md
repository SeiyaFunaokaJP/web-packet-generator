# DHCP server

Status: draft

wpg includes a DHCP server for test networks. Connect the wpg host directly to the device under test, such as a router, CPE or host, and hand it addresses and prefixes. Open **DHCP** in the web UI, or use the API under [`/api/dhcp`](../reference/api.md). The server runs on Linux only.

- DHCPv4: address pool, subnet mask, routers, DNS, domain name, NTP, reservations (MAC → IP), relays (giaddr / option 82)
- DHCPv6: addresses (IA_NA), prefix delegation (IA_PD), DNS servers, domain search list, Rapid Commit
- Router advertisements (RA): the M and O flags that make hosts use DHCPv6, and an optional on-link prefix
- Static interface addresses, a lease table and an activity log

## Choose the interface

The server answers on **one interface only**, so the management interface never sees DHCP. Fix the interface at deploy time:

```sh
scripts/deploy.sh user@host --service --iface ens3 \
    --dhcp-iface ens3 --dhcp-iface-addr 192.168.100.1/24,2001:db8:1::1/64
```

- `--dhcp-iface ens3` writes `WPG_DHCP__IFACE=ens3` into `/etc/wpg/wpg.env`. The screen can then no longer change the interface.
- `--dhcp-iface-addr` gives the interface static addresses through `/etc/netplan/90-wpg-ens3.yaml`. The DHCP client and RA acceptance are turned off on the interface. To undo, delete the file and run `sudo netplan apply`.

The script refuses to change an interface that carries the default route.

From Windows, run `deploy.ps1 -DhcpIface ens3 -DhcpIfaceAddr 192.168.100.1/24`. In an answer file, set `dhcp_iface=` and `dhcp_iface_addr=`.

You can also set the interface in `wpg.toml`:

```toml
[dhcp]
enabled = true
iface = "ens3"
```

With an empty `iface`, choose the interface on the screen from those in `tx.allowed_ifaces`.

## Use the DHCP screen

**Save and start** in the header saves the settings and starts the server. While the server runs, the button reads **Save and restart**. **Stop** stops the server. A server that was running when wpg stopped restarts automatically with wpg.

### Status

Shows the interface, the DHCPv4 server identifier, the DHCPv6 server DUID, the addresses wpg added, and the packet counters.

### Settings

- **Interface addresses**: wpg adds addresses such as `192.168.100.1/24, 2001:db8:1::1/64` when the server starts, and removes them when the server stops. For addresses that survive a reboot, use `--dhcp-iface-addr`. The first IPv4 address becomes the DHCPv4 server identifier unless you set **Server identifier (blank: interface address)**.
- **DHCPv4**: the range, subnet mask, lease time, routers, DNS servers, domain name and NTP servers. Separate list items with commas or spaces. Reservations take one `MAC IP` pair per line, and the address may be outside the range. T1 is 1/2 of the lease time and T2 is 7/8.
- **DHCPv6**: **Addresses (IA_NA)** hands out one address of the range per IA. **Prefix delegation (IA_PD)** cuts the pool prefix, for example `2001:db8:100::` / 40, into prefixes of the delegated length, for example 56. T1 is 1/2 of the preferred lifetime and T2 is 4/5.
- **Router advertisements**: hosts use DHCPv6 only when an RA sets the M or O flag. Turn on **Send router advertisements** when no router on the link sends RAs. wpg sets M when IA_NA is on, and always sets O. **SLAAC for the prefix (A flag)** sets the A flag of the on-link prefix. With a router lifetime of 0, hosts do not use wpg as a default router.

### Leases

Lists the bound, offered and declined leases. A declined lease is an address that a client reported as in use. Deleting a lease only removes wpg's record, and the client keeps the address until it renews.

### Activity

Lists requests and replies, newest first, such as `DISCOVER → OFFER` or `SOLICIT → ADVERTISE`. When wpg sends no reply, the log gives the reason: pool exhausted, another server selected, or unknown server identifier.

## Permissions

| Action | Needs |
|---|---|
| Listening on ports 67 / 547 | `CAP_NET_BIND_SERVICE` |
| Sending RAs (raw ICMPv6) | `CAP_NET_RAW` |
| Adding interface addresses | `CAP_NET_ADMIN` |

The systemd service installed by `deploy.sh` always has `CAP_NET_RAW` and `CAP_NET_ADMIN`. `CAP_NET_BIND_SERVICE` is added only with `--dhcp-iface`, or when `snmp.trap_listen` is set in `wpg.toml`.

When you run wpg by hand:

```sh
sudo setcap cap_net_raw,cap_net_admin,cap_net_bind_service+eip /usr/local/bin/wpg
```

## Limitations

- Another DHCP server on the same link conflicts with wpg. Use the DHCP server on test interfaces only.
- DHCPv4 replies go to the relay when the request was relayed, by unicast to renewing clients, and by broadcast otherwise.
- DHCPv6 relay messages (RELAY-FORW) are not answered.
- Static DHCPv6 assignments (DUID → address) are not supported.

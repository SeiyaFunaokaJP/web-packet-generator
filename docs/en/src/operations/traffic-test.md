# Traffic test

The "Traffic test" page of the web UI lets you run a test and read the results on one screen. Choose the ports, add the streams and press "Start test". The page then shows sent and received frames, loss and latency for each stream.

Behind the scenes, the page creates an ordinary [job](../reference/api.md) and a [capture](rx-verify.md) on the receive port. Both appear on the "Jobs" and "Receive" pages, where you can view the details later.

## Steps

1. **Ports**: choose the transmit port. To measure loss and latency, choose a receive port as well. On Windows, the ports are listed by adapter name, such as "Ethernet".
2. **Streams**: choose the template to send. "Add stream" mixes several templates. With two or more streams, "Share" sets the proportion of frames each stream gets.
3. **Rate & limits**: set the rate, the duration and the packet count. The defaults are 1000 pps and 10 seconds.
4. Press "Start test". A dialog asks for confirmation before anything is sent on a real interface.

The settings and the last result are saved in the browser. A test runs to completion even if you leave the page.

## When a test ends

A test ends only when it reaches the duration or the packet count set on this page. The page ignores `tx.count` and `tx.duration` in a template. For example, with a duration of 10 seconds, a template with `tx.count: 1` is sent repeatedly for 10 seconds.

| Duration | Packet count | What happens |
|---|---|---|
| set | empty | sends for that long |
| empty | set | sends that many frames |
| set | set | stops at whichever comes first |
| empty | empty | sends until you press "Stop" |

In the API, set `"continuous": true` on a job to get the same behaviour.

## Reading the result

| Item | Meaning |
|---|---|
| Sent | Frames sent from the transmit port |
| Received | Frames of this test that reached the receive port |
| Lost | During the test: estimated from gaps in the sequence numbers. After the test: sent minus received |
| Out of order / Duplicates | Frames that arrived in the wrong order / twice |
| Latency / Jitter | Receive time minus transmit time, and how much it varies |

With the receive port set to "None", the page shows the transmit side only.

The receive side identifies the frames of a test by the [signature](rx-verify.md#signatures) written into the last 24 octets of every frame. Keep the following in mind:

- A frame with fewer than 24 octets of payload cannot carry a signature. The receive side does not count these frames. The page shows their number below the result.
- Latency is meaningful only when both ports are on the same host, or on hosts with synchronised clocks.
- The capture runs for one more second after the job ends, so late frames are still counted.

## Servers that cannot send

Some servers have no backend that can send on a real interface, for example a Windows build without Npcap. On such a server, a message at the top of the page says so, and the frames are discarded. The self-diagnosis on the "Settings" page shows the reason.

You can also choose the backend under "Advanced". "Automatic" works in most cases.

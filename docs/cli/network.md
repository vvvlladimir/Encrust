# Printers on the network

Part of [the command line](../cli.md).

`printer discover` broadcasts for Elegoo boards, both SDCP generations, and asks each
`--address` directly for a network the broadcast does not cross. `printer status` and
`printer send` take a board's IP address, which is asked who it is before anything else;
`--wait` is how long it is given, in seconds. `send --start` starts the file once the
board has checked it. On a terminal a board's transfer draws a bar over its bytes; Ctrl-C
stops it between packets and exits 130.

```sh
encrust printer discover --address 10.0.4.17
encrust printer status 192.168.1.42 --json
encrust printer send model.goo 192.168.1.42 --start
```

A file of a kind the printer does not print is refused before it is sent: an Elegoo board is
asked which it takes, and one that does not say takes `.goo`, `.ctb` and `.cbddlp`.

A Prusa machine answers no broadcast and takes only `.sl1` and `.sl1s`. It is named by host
with `--prusalink`, and lets in a `--key`, or a `--password` under `--user` (`maker` unless set). Pass
them as `ENCRUST_PRUSALINK_KEY` or `ENCRUST_PRUSALINK_PASSWORD` rather than as flags, so they
stay out of the shell's history. Its upload is one request, so it has no bar and Ctrl-C lands
only before it starts (ADR 0152).

```sh
ENCRUST_PRUSALINK_PASSWORD=… encrust printer send model.sl1 sl1.local --prusalink --start
```

`pause`, `resume` and `stop` act on the print under way, as the printer card's buttons do, and
fail where none is;
a stopped print cannot be resumed, and this asks nothing first. `history` lists the last
prints an Elegoo board remembers (`--count`, 10 by default); a Prusa machine keeps none.
`camera on` prints the RTSP address an Elegoo board streams to, for a video player; `camera
off` turns it off. `picture -o FILE` saves the picture of the plate the printer keeps for the
print under way.

```sh
encrust printer pause 192.168.1.42
encrust printer history 192.168.1.42 --count 5
encrust printer camera 192.168.1.42 on
```

Under `--json`, `status` prints `printer`, `protocol` (`sdcp-3`, `sdcp-1` or `prusalink`),
`state`, `file`, `progress` from 0 to 1, `remaining_s` and `error`; `send` prints
`printer`, `protocol`, `file` as it landed and `started`; `discover` prints `printers`;
`pause`, `resume` and `stop` print `command`; `history` prints `prints`, each with `file`,
`ending`, `begin_unix_s`, `end_unix_s`, `layers_printed` and `layer_count`; `camera` prints
`on` and `url`; `picture` prints `output`.

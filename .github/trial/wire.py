"""Which names and servers a computer asks for, read from packets that pktmon recorded (#1153).

    python wire.py FILE.pcapng

Every packet that leaves is looked at, so a program that looks names up by itself is seen too. Printed is each name asked for (DNS 53, mDNS 5353, LLMNR 5355, NetBIOS 137) and each server named in the first words of an encrypted connection. Checked by itself first, with packets whose names are known.
"""
import struct
import sys


def blocks(data):
    at = 0
    while at + 12 <= len(data):
        kind, size = struct.unpack_from("<II", data, at)
        if size < 12 or at + size > len(data):
            raise SystemExit(f"a broken block at {at}")
        if kind == 6:
            length = struct.unpack_from("<I", data, at + 20)[0]
            yield data[at + 28 : at + 28 + length]
        at += size


def name_in(dns):
    labels, at = [], 12
    while at < len(dns) and dns[at]:
        size = dns[at]
        labels.append(dns[at + 1 : at + 1 + size].decode("latin-1"))
        at += size + 1
    return ".".join(labels)


def server_in(hello):
    """The name in a ClientHello: RFC 8446, 4.1.2, and RFC 6066, 3."""
    if len(hello) < 44 or hello[0] != 0x16 or hello[5] != 1:
        return None
    at = 43 + 1 + hello[43]
    at += 2 + struct.unpack_from(">H", hello, at)[0]
    at += 1 + hello[at]
    end = min(at + 2 + struct.unpack_from(">H", hello, at)[0], len(hello))
    at += 2
    while at + 4 <= end:
        kind, size = struct.unpack_from(">HH", hello, at)
        if kind == 0:
            return hello[at + 9 : at + 4 + size].decode("latin-1")
        at += 4 + size
    return "(no name in its first packet)"


def said(frame):
    if len(frame) < 34:
        return None
    kind = struct.unpack_from(">H", frame, 12)[0]
    if kind == 0x0800:
        ip, protocol, rest = frame[14:], frame[23], 14 + (frame[14] & 15) * 4
        to = ".".join(map(str, ip[16:20]))
    elif kind == 0x86DD:
        protocol, rest = frame[20], 54
        to = frame[38:54].hex(":", 2)
    else:
        return None
    if protocol not in (6, 17) or len(frame) < rest + 8:
        return None
    port = struct.unpack_from(">H", frame, rest + 2)[0]
    if protocol == 17:
        if port in (53, 5353, 5355, 137):
            return f"asks for a name, port {port}: {name_in(frame[rest + 8:])}"
        return f"speaks to {to}, port 443, UDP" if port == 443 else None
    hello = frame[rest + (frame[rest + 12] >> 4) * 4 :]
    if port == 53 and len(hello) > 14:
        return f"asks for a name, port 53: {name_in(hello[2:])}"
    server = server_in(hello) if port != 53 else None
    return f"speaks to {server}, port {port}" if server else None


def check():
    dns = bytes(12) + b"\x04shop\x09localhost\x00\x00\x01\x00\x01"
    ip = b"\x45" + bytes(8) + b"\x11" + bytes(6) + bytes([9, 9, 9, 9])
    frame = bytes(12) + b"\x08\x00" + ip + struct.pack(">HHHH", 1, 53, 0, 0) + dns
    assert said(frame) == "asks for a name, port 53: shop.localhost", said(frame)
    host = b"a.example"
    ext = struct.pack(">HHHBH", 0, len(host) + 5, len(host) + 3, 0, len(host)) + host
    hello = b"\x16\x03\x01\x00\x00\x01" + bytes(3) + bytes(34) + b"\x00" + b"\x00\x02\x13\x01" + b"\x01\x00" + struct.pack(">H", len(ext)) + ext
    tcp = struct.pack(">HH", 1, 443) + bytes(8) + b"\x50" + bytes(7)
    frame = bytes(12) + b"\x08\x00" + ip[:9] + b"\x06" + ip[10:] + tcp + hello
    assert said(frame) == "speaks to a.example, port 443", said(frame)


check()
if len(sys.argv) > 1:
    frames = list(blocks(open(sys.argv[1], "rb").read()))
    print(f"  {len(frames)} packets")
    for line in sorted({s for f in frames if (s := said(f))}):
        print("  " + line)

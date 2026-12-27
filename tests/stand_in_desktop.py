#!/usr/bin/env python3
"""A stand-in for the service of the desktop, to test Wi-Fi, Bluetooth and updates.

    stand_in_desktop.py SOCKET LOG    answer on SOCKET and write each request to LOG

The password of every network is "correct horse". Any other one is refused, so
that the way the app tells it can be tested.
"""

from __future__ import annotations

import json
import os
import socket
import sys
import threading
from pathlib import Path

NETWORK = {
    "wifiDevice": "wlan0",
    "wifiEnabled": True,
    "isConnecting": False,
    "lastError": "",
    "wifiNetworks": [
        {"ssid": "Harbour", "signal": 82, "secured": True, "saved": True, "connected": True},
        {"ssid": "Harbour Guests", "signal": 64, "secured": True},
        {"ssid": "Corner Cafe", "signal": 41, "secured": False},
        {"ssid": "Campus", "signal": 22, "secured": True, "enterprise": True},
    ],
    "ethernetDevices": [{"name": "enp1s0", "connected": True, "ip": "192.168.1.20"}],
    "vpnProfiles": [{"name": "Office", "uuid": "u-1"}],
    "vpnActive": [],
}
BLUETOOTH = {
    "powered": True,
    "adapters": [{"name": "hci0"}],
    "devices": [
        {"path": "/dev_1", "alias": "Travel Headphones", "icon": "audio-headset", "paired": True, "connected": True},
        {"path": "/dev_2", "alias": "Desk Mouse", "icon": "input-mouse", "paired": True},
        {"path": "/dev_3", "alias": "Kitchen Speaker", "icon": "audio-card"},
    ],
}
UPDATES = {"phase": "idle", "count": 0, "lastSuccessUnix": 1, "error": None}


def find(ssid: str) -> dict | None:
    """Return the network of this name."""
    return next((n for n in NETWORK["wifiNetworks"] if n["ssid"] == ssid), None)


def join(wanted: dict) -> None:
    """Join a network, or say why not."""
    network = find(wanted["ssid"])
    NETWORK["lastError"] = ""
    if network is None:
        NETWORK["lastError"] = "no-such-ssid"
    elif network["secured"] and not network.get("saved") and wanted.get("password") != "correct horse":
        NETWORK["lastError"] = "bad-credentials"
    else:
        for other in NETWORK["wifiNetworks"]:
            other["connected"] = other is network
        network["saved"] = True


def carry_out(method: str, wanted: dict) -> None:
    """Carry out the requests whose effect a page shows."""
    if method == "network.wifi.connect":
        join(wanted)
    elif method in ("network.wifi.enable", "network.wifi.disable"):
        NETWORK["wifiEnabled"] = method.endswith("enable")
    elif method == "network.wifi.disconnect":
        for network in NETWORK["wifiNetworks"]:
            network["connected"] = False
    elif method == "network.vpn.connect":
        NETWORK["vpnActive"] = NETWORK["vpnProfiles"]
    elif method == "bluetooth.setPowered":
        BLUETOOTH["powered"] = wanted["powered"]
    elif method == "sysupdate.refresh":
        UPDATES["count"] = 1


def answer(request: dict) -> dict:
    """Answer one request."""
    states = {"network.getState": NETWORK, "bluetooth.getState": BLUETOOTH, "sysupdate.getState": UPDATES}
    method = request["method"]
    if "NO_BLUETOOTH" in os.environ and method.startswith("bluetooth."):
        return {"id": request["id"], "error": "bluetooth manager not initialized"}
    if method not in states:
        carry_out(method, request["params"])
    return {"id": request["id"], "result": states.get(method, {"success": True})}


def serve(client: socket.socket, log: Path) -> None:
    """Greet, read one request and answer it."""
    with client, client.makefile("rw", encoding="utf-8") as lines:
        lines.write(json.dumps({"apiVersion": 1, "capabilities": ["network"]}) + "\n")
        lines.flush()
        line = lines.readline()
        if not line:
            return
        request = json.loads(line)
        if not request["method"].endswith("getState"):
            with log.open("a", encoding="utf-8") as out:
                out.write(json.dumps(request) + "\n")
        lines.write(json.dumps(answer(request)) + "\n")


def main() -> None:
    """Serve until stopped."""
    path, log = Path(sys.argv[1]), Path(sys.argv[2])
    path.unlink(missing_ok=True)
    with socket.socket(socket.AF_UNIX) as server:
        server.bind(str(path))
        server.listen()
        while True:
            client, _ = server.accept()
            threading.Thread(target=serve, args=(client, log), daemon=True).start()


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""A stand-in for niri, so that System Settings can be tested without a desktop.

    stand_in_niri.py SOCKET LOG    answer on SOCKET and write each request to LOG

It keeps two displays and carries out the requests of the Displays page. It
refuses a scale of 3, to test what happens when a change fails halfway.
"""

from __future__ import annotations

import json
import socket
import sys
from pathlib import Path


def display(name: str, model: str, serial: str | None, left: int) -> dict:
    """Describe one display the way niri 26.04 does."""
    sizes = [(3840, 2160, 59997, True), (3840, 2160, 30000, False), (1920, 1080, 60000, False)]
    keys = ("width", "height", "refresh_rate", "is_preferred")
    return {
        "name": name,
        "make": "Example",
        "model": model,
        "serial": serial,
        "physical_size": [600, 340],
        "modes": [dict(zip(keys, size)) for size in sizes],
        "current_mode": 0,
        "is_custom_mode": False,
        "vrr_supported": False,
        "vrr_enabled": False,
        "logical": {"x": left, "y": 0, "width": 2560, "height": 1440, "scale": 1.5, "transform": "Normal"},
    }


def change_mode(output: dict, want: dict) -> str | None:
    """Take one of the modes of a display. Returns the reason of a refusal."""
    for place, mode in enumerate(output["modes"]):
        size = (mode["width"], mode["height"], mode["refresh_rate"])
        if size == (want["width"], want["height"], round(want["refresh"] * 1000)):
            output["current_mode"] = place
            return None
    return "no such mode"


def change(output: dict, action: object) -> str | None:
    """Carry out one action. Returns the reason of a refusal."""
    if action == "Off":
        output["current_mode"], output["logical"] = None, None
        return None
    if action == "On":
        output["logical"] = output["logical"] or display("", "", None, 0)["logical"]
        output["current_mode"] = output["current_mode"] or 0
        return None
    ((kind, values),) = action.items()
    if kind == "Mode":
        return change_mode(output, values["mode"]["Specific"])
    if kind == "Scale":
        if values["scale"]["Specific"] == 3:
            return "this scale is too large"
        output["logical"]["scale"] = values["scale"]["Specific"]
    elif kind == "Transform":
        output["logical"]["transform"] = values["transform"]
    elif kind == "Position":
        output["logical"].update(values["position"]["Specific"])
    return None


def answer(outputs: dict, request: object) -> dict:
    """Answer one request."""
    if request == "Outputs":
        return {"Ok": {"Outputs": outputs}}
    wanted = request["Output"]
    reason = change(outputs[wanted["output"]], wanted["action"])
    return {"Err": reason} if reason else {"Ok": {"OutputConfigChanged": "Applied"}}


def main() -> None:
    """Serve until stopped."""
    path, log = Path(sys.argv[1]), Path(sys.argv[2])
    outputs = {
        "HDMI-A-1": display("HDMI-A-1", "Studio 27", "A1", 0),
        "DP-2": display("DP-2", "Side 24", None, 2560),
    }
    path.unlink(missing_ok=True)
    with socket.socket(socket.AF_UNIX) as server, log.open("a", encoding="utf-8") as out:
        server.bind(str(path))
        server.listen()
        while True:
            client, _ = server.accept()
            with client, client.makefile("rw", encoding="utf-8") as lines:
                request = json.loads(lines.readline())
                out.write(json.dumps(request) + "\n")
                out.flush()
                lines.write(json.dumps(answer(outputs, request)) + "\n")


if __name__ == "__main__":
    main()

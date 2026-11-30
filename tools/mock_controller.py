#!/usr/bin/env python3
"""Simulierter Mitsubishi-M-NET-Zentralcontroller zum Testen ohne echte Anlage.

Start:  python3 tools/mock_controller.py [port]      (Standard: 8080)
In Climate-Tray als Controller-Adresse eintragen:  127.0.0.1:8080
Geräteadressen 1–3 existieren (Adresse N = Gruppe N).
"""
import random
import sys
import xml.etree.ElementTree as ET
from http.server import BaseHTTPRequestHandler, HTTPServer

UNITS = {
    "1": {"Address": "1", "Model": "PKFY-P25VBM", "Drive": "ON", "Mode": "COOL", "SetTemp": "22.0", "InletTemp": "24.5", "AirDirection": "SWING", "FanSpeed": "MID2"},
    "2": {"Address": "2", "Model": "PEFY-P40VMA", "Drive": "OFF", "Mode": "HEAT", "SetTemp": "21.0", "InletTemp": "20.0", "AirDirection": "HORIZONTAL", "FanSpeed": "LOW"},
    "3": {"Address": "3", "Model": "PLFY-P32VEM", "Drive": "ON", "Mode": "AUTO", "SetTemp": "23.0", "InletTemp": "23.5", "AirDirection": "MID1", "FanSpeed": "MID1"},
}
FIELDS = ["Drive", "Mode", "SetTemp", "InletTemp", "AirDirection", "FanSpeed", "Model"]


def respond(command, items, error=None):
    root = ET.Element("Packet")
    ET.SubElement(root, "Command").text = command.replace("Request", "Response")
    db = ET.SubElement(root, "DatabaseManager")
    if error:
        ET.SubElement(db, "ERROR", Point=error[0], Code=error[1], Message=error[2])
    for item in items:
        ET.SubElement(db, "Mnet", item)
    return b'<?xml version="1.0" encoding="UTF-8"?>' + ET.tostring(root)


class Handler(BaseHTTPRequestHandler):
    def do_POST(self):
        if self.path != "/servlet/MIMEReceiveServlet":
            self.send_response(404)
            self.end_headers()
            return
        body = self.rfile.read(int(self.headers.get("content-length", 0)))
        packet = ET.fromstring(body)
        command = packet.findtext("Command")
        out, error = [], None
        for mnet in packet.iter("Mnet"):
            req = dict(mnet.attrib)
            group = req.get("Group")
            if group in (None, "*"):
                group = next((g for g, u in UNITS.items() if u["Address"] == req.get("Address")), None)
            unit = UNITS.get(group or "")
            if unit is None:
                error = ("Mnet Group", "0201", "Invalid Group")
                break
            # Raumtemperatur leicht schwanken lassen
            unit["InletTemp"] = f"{float(unit['InletTemp']) + random.choice([-0.5, 0, 0, 0.5]):.1f}"
            resp = {"Group": group}
            if req.get("Ec"):
                resp["Ec"] = req["Ec"]
            for key, value in req.items():
                if key in ("Group", "Ec"):
                    continue
                if command == "setRequest" and key in FIELDS:
                    unit[key] = value
                resp[key] = unit.get(key, value) if value == "*" or command == "setRequest" else value
            out.append(resp)
        data = respond(command or "getRequest", [] if error else out, error)
        print(f"{command}: {body.decode()[:160]} -> {len(out)} Element(e){' FEHLER' if error else ''}")
        self.send_response(200)
        self.send_header("content-type", "text/xml")
        self.send_header("content-length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, *args):
        pass


if __name__ == "__main__":
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8080
    print(f"Mock-Controller läuft auf http://127.0.0.1:{port}/servlet/MIMEReceiveServlet")
    HTTPServer(("127.0.0.1", port), Handler).serve_forever()

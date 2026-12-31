#!/usr/bin/env python3
"""Une IA extérieure toute simple pour Lisière, à prendre comme point de départ.

Elle prend un objectif si elle peut, sinon le premier ordre proposé.
Lancer ce fichier, puis le jeu avec « --ia http://localhost:8099 ». Voir docs/API.md.
"""

import json
from http.server import BaseHTTPRequestHandler, HTTPServer

PORT = 8099


def decide(report: dict) -> list[int]:
    """Les numéros des ordres choisis. C'est ici que l'on branche sa propre IA."""
    for option in report["options"]:
        if "takes this objective" in option["text"]:
            return [option["number"]]
    return [report["options"][0]["number"]]


class Player(BaseHTTPRequestHandler):
    def do_POST(self) -> None:
        report = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        choices = decide(report)
        print(f"Tour {report['turn']}, {report['phase']} : {report['options'][choices[0]]['text']}")
        answer = json.dumps({"choices": choices}).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(answer)))
        self.end_headers()
        self.wfile.write(answer)

    def log_message(self, *_: object) -> None:
        """Le tour affiché plus haut suffit."""


if __name__ == "__main__":
    print(f"L'IA attend le jeu sur http://localhost:{PORT}")
    HTTPServer(("127.0.0.1", PORT), Player).serve_forever()

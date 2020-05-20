from pathlib import Path
import json
from functools import cached_property

SPICES_PATH = Path(__file__).parent / "spices_raw.json"


class SpiceProcessor:
    def run(self, gs):
        pass

    def enrich_proto(self, g, proto):
        proto.is_spice = g.title_norm in self.spices

    @cached_property
    def spices(self):
        spices = set()
        with open(SPICES_PATH, "r") as f:
            raw = json.load(f)
            for category in raw:
                raw_titles = category["title"].split("-")
                for raw in raw_titles:
                    spice = raw.strip().lower()
                    spices.add(spice)
        return spices

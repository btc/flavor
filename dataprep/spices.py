from pathlib import Path
import json
from functools import cached_property

SPICES_PATH = Path(__file__).parent / "spices_raw.json"


class SpiceProcessor:
    def run(self, gs):
        pass

    def enrich_proto(self, g, proto):
        if g.title_norm in self.spices:
            proto.is_spice = True

    @cached_property
    def spices(self):
        ret = set()
        with open(SPICES_PATH, "r") as f:
            raw = json.load(f)
            for category in raw:
                concatd = category["title"]
                for item in concatd.split(" "):
                    for x in concatd.split("-"):
                        x = x.strip()
                        x = x.lower()
                        ret.add(x)
        return ret


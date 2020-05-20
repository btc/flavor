from pathlib import Path
import json
from functools import cached_property
from . import ingredient_pb2

SPICES_PATH = Path(__file__).parent / "spices_raw.json"


class SpiceProcessor:
    def run(self, gs):
        for g in gs:
            self.enrich_proto(g, g.proto)

    def enrich_proto(self, _, proto: ingredient_pb2.Ingredient):
        proto.is_spice = proto.title_normalized in self.spices

    def enrich_container(self, container: ingredient_pb2.TransferContainer):
        pass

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

from pathlib import Path
import json
import re
from functools import cached_property

from . import ingredient_pb2
from . import assocs
from . import regexp
from . import processor

SPICES_PATH = Path(__file__).parent / "spices_raw.json"


class SpiceProcessor(processor.Processor):
    def __init__(self):
        self.timing_matcher = TimingStringMatcher()

    def run(self, gs):
        for g in gs:
            self.enrich_proto(g, g.proto)

    def enrich_proto(self, g, proto: ingredient_pb2.Ingredient):

        # TODO dont depend on title_normalized as it is just for vanity

        # TODO right now, "parsley, generally italian" should be reduced down
        # to parsley, so dropping what comes after the comma.

        # TODO also try reversing what's before and after the comma

        proto.is_spice = proto.title_normalized in self.spices

        self.add_timing_string(g, proto)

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

    def add_timing_string(self, g, proto: ingredient_pb2.Ingredient):
        for html in g.headnotes():
            matches = self.timing_matcher.execute(html)
            for timing_string in matches:
                proto.spice_timing_string = timing_string


class TimingStringMatcher(regexp.SearchMatcher):
    def pattern(self):
        return re.compile(r"(Add [^\.]+\.) ")

    def process_match(self, raw_match):
        return raw_match.group(1)

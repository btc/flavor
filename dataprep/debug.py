from collections import defaultdict
from pathlib import Path
from io import StringIO
import json

from . import ingredient_pb2
from . import processor
from . import parser

from jinja2 import Template
from parsec import ParseError
import numpy as np


class Writer(processor.Processor):
    def __init__(self, root: Path):
        self.root = root / "golden"
        self.assocs = set()
        self.affinities = set()
        self.assoc_to_gid = defaultdict(set)

        if not self.root.exists():
            self.root.mkdir()

    # TODO: write the inegredients by ID

    def did_visit_assoc(self, assoc):
        self.assocs.add(assoc)

    def did_visit_affinity(self, txt):
        self.affinities.add(txt)

    def did_link_assoc(self, gid, assoc):
        self.assoc_to_gid[assoc].add(gid)

    def did_compute_cliques(self, cliques):
        num_cliques = len(cliques)
        lens = list(map(len, cliques))
        largest = max(lens)
        (hist, bins) = np.histogram(lens, density=True, bins=np.arange(3 + largest))
        pcts = list(map(lambda x: "{:.3%}".format(x), hist))
        print(num_cliques, largest)
        print(list(zip(bins, pcts)))
        out = Template(
            """
count: {{count}}

{% for elem in histogram %}
{{ elem[0] }}: {{ elem[1] }}
{% endfor %}
        """
        ).render(count=num_cliques, histogram=list(zip(bins, pcts)))
        f = self.root / "cliques.txt"
        f.write_text(out)

    def write_sorted_iterable(self, iterable, name):
        f = self.root / (name + ".txt")
        f.touch(exist_ok=True)
        f.write_text("\n".join(sorted(iterable)))

    def did_visit_ingredients(self, gs):
        titles = sorted(map(lambda x: x.title_original, gs))
        self.write_sorted_iterable(titles, "ingredients.unique")

        self.try_parse(titles, "titles")

    def try_parse(self, iterable, title):
        unparsed = set()
        parsed = []
        for elem in iterable:
            d = {"elem": elem}
            try:
                got = parser.composite_parser().parse(elem)
                d["links"] = [got]
                parsed.append(d)
            except ParseError as e:
                unparsed.add(elem)
        self.write_linked_data(parsed, title + ".parsed")
        self.write_sorted_iterable(unparsed, title + ".unparsed")

    def run(self, gs):

        self.did_visit_ingredients(gs)

        id_to_g = dict()
        for g in gs:
            id_to_g[g.proto.id] = g.proto.title_original

        sorted_assocs = sorted(list(self.assocs))

        self.write_sorted_iterable(self.affinities, "affinities.unique")

        self.write_sorted_iterable(sorted_assocs, "assocs.unique")

        unlinked = set()
        data = []
        for assoc in sorted_assocs:
            d = {"elem": assoc}
            gids = sorted(self.assoc_to_gid[assoc])
            n = len(self.assoc_to_gid[assoc])
            if n == 0:
                unlinked.add(assoc)
            l = []
            for gid in gids:
                s = id_to_g[gid]
                l.append(s)
            d["links"] = l
            data.append(d)
        self.write_linked_data(data, "assocs.linked")
        self.write_sorted_iterable(unlinked, "assocs.unlinked")

        self.try_parse(sorted_assocs, "assocs")

    def write_linked_data(self, data, name):
        g = self.root / (name + ".txt")
        g.touch(exist_ok=True)
        buf = StringIO()
        unlinked = set()
        for d in data:
            elem = d["elem"]
            n = len(d["links"])
            if n == 0:
                continue
            buf.write(elem)
            buf.write("\n")
            for obj in d["links"]:
                if isinstance(obj, str):
                    s = obj
                else:
                    s = json.dumps(obj)
                buf.write("\t" + s)
                buf.write("\n")
            buf.write("\n")
        buf.seek(0)
        g.write_text(buf.read())

    def enrich_proto(self, g, proto: ingredient_pb2.Ingredient):
        pass

    def enrich_container(self, container: ingredient_pb2.TransferContainer):
        pass

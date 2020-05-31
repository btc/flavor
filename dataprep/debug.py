from collections import defaultdict
from pathlib import Path
from io import StringIO

from . import ingredient_pb2
from . import processor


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

    def write_sorted_iterable(self, iterable, name):
        f = self.root / (name + ".txt")
        f.touch(exist_ok=True)
        f.write_text("\n".join(sorted(iterable)))

    def did_visit_ingredients(self, gs):
        titles = map(lambda x: x.title_original, gs)
        self.write_sorted_iterable(titles, "ingredients.unique")

    def run(self, gs):

        self.did_visit_ingredients(gs)

        id_to_g = dict()
        for g in gs:
            id_to_g[g.proto.id] = g.proto.title_original

        sorted_assocs = sorted(list(self.assocs))

        for assoc in sorted_assocs:
            if "allspice" in assoc:
                print(len(assoc), assoc)

        self.write_sorted_iterable(self.affinities, "affinities.unique")

        self.write_sorted_iterable(sorted_assocs, "assocs.unique")

        g = self.root / "assocs.linked.txt"
        g.touch(exist_ok=True)
        buf = StringIO()
        unlinked = set()
        for assoc in sorted_assocs:
            gids = sorted(self.assoc_to_gid[assoc])
            n = len(self.assoc_to_gid[assoc])
            if n == 0:
                unlinked.add(assoc)
                continue
            buf.write(assoc)
            buf.write("\n")
            for gid in gids:
                buf.write("\t" + id_to_g[gid])
                buf.write("\n")
            buf.write("\n")
        buf.seek(0)
        g.write_text(buf.read())

        self.write_sorted_iterable(unlinked, "assocs.unlinked")

    def enrich_proto(self, g, proto: ingredient_pb2.Ingredient):
        pass

    def enrich_container(self, container: ingredient_pb2.TransferContainer):
        pass

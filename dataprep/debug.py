from collections import defaultdict
from pathlib import Path
from io import StringIO

from . import ingredient_pb2
from . import processor


class Writer(processor.Processor):
    def __init__(self, root: Path):
        self.root = root / "golden"
        self.assocs = set()
        self.assoc_links = defaultdict(set)

        if not self.root.exists():
            self.root.mkdir()

    # TODO: write the inegredients by ID
    # TODO: write the full list of unique assocs
    # TODO: write the assoc and what it maps to

    def accept_assoc(self, assoc):
        self.assocs.add(assoc)

    def link_assoc(self, gid, assoc):
        self.assoc_links[assoc].add(gid)

    def run(self, gs):

        id_to_g = dict()
        for g in gs:
            id_to_g[g.proto.id] = g.proto.title_original

        sorted_assocs = sorted(self.assocs)

        f = self.root / "assocs.unique.txt"
        f.touch(exist_ok=True)
        f.write_text("\n".join(sorted_assocs))

        g = self.root / "assocs.links.txt"
        g.touch(exist_ok=True)
        buf = StringIO()
        for assoc in sorted_assocs:
            buf.write(assoc)
            buf.write("\n")
            gids = sorted(self.assoc_links[assoc])
            for gid in gids:
                buf.write("\t" + id_to_g[gid])
                buf.write("\n")
            buf.write("\n")
        buf.seek(0)
        g.write_text(buf.read())

        # NB: it is now safe to write to disk, all other processors have run
        pass

    def enrich_proto(self, g, proto: ingredient_pb2.Ingredient):
        pass

    def enrich_container(self, container: ingredient_pb2.TransferContainer):
        pass

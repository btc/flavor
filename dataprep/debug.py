from pathlib import Path

from . import ingredient_pb2
from . import processor


class Writer(processor.Processor):
    def __init__(self, root: Path):
        self.root = root / "golden"
        self.assocs = set()

        if not self.root.exists():
            self.root.mkdir()

    # TODO: write the inegredients by ID
    # TODO: write the full list of unique assocs
    # TODO: write the assoc and what it maps to

    def accept_assoc(self, assoc):
        self.assocs.add(assoc)

    def run(self, gs):

        sorted_assocs = sorted(self.assocs)
        f = self.root / "assocs.unique.txt"
        f.touch(exist_ok=True)
        f.write_text("\n".join(sorted_assocs))

        # NB: it is now safe to write to disk, all other processors have run
        pass

    def enrich_proto(self, g, proto: ingredient_pb2.Ingredient):
        pass

    def enrich_container(self, container: ingredient_pb2.TransferContainer):
        pass

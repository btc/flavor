from . import search
from . import ingredient_pb2


class AssocProcessor:
    def __init__(self):
        self.search_index = search.SearchIndex()
        pass

    def run(self, gs):
        self.search_index.index(gs)
        for g in gs:
            self.process_ingredient(g)

    def process_ingredient(self, g):
        for html in g.assoc_htmls:
            self.process_assoc(g, html)

    def process_assoc(self, g, html: str):
        pass

    def enrich_proto(self, g, proto: ingredient_pb2.Ingredient) -> None:
        proto.assocs_ids.extend(g.assocs_by_id)


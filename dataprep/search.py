from typing import List

from . import ingredient

from whoosh.fields import SchemaClass, TEXT, NUMERIC
from whoosh.filedb.filestore import RamStorage
from whoosh.query import FuzzyTerm


class SearchIndex:
    class WhooshSchema(SchemaClass):
        title = TEXT(stored=True)
        ident = NUMERIC(stored=True)

    def __init__(self):
        self.storage = RamStorage()
        self.id_to_ingredient = {}
        self.idx = self.storage.create_index(SearchIndex.WhooshSchema)

    def index(self, ingredients: List[ingredient.Wrapper]):
        w = self.idx.writer()
        for g in ingredients:
            w.add_document(title=g.proto.title_normalized, ident=g.proto.id)
        w.commit()

        for g in ingredients:
            self.id_to_ingredient[g.proto.id] = g

    # returns top matches
    def search(self, item, limit=5):
        with self.idx.searcher() as s:
            q = FuzzyTerm("title", item, maxdist=2)
            results = s.search(q, limit=limit)
            ret = [self.id_to_ingredient[r["ident"]] for r in results]
            if limit == 1:
                if len(ret) > 0:
                    return ret[0]
                return None
            return ret


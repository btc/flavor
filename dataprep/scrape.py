from parsel import Selector
from dataprep.ingredient_pb2 import TransferContainer
import sys
import base64
import json
import re
import os
import lxml
import lxml.etree
from lxml import etree
from lxml.cssselect import CSSSelector
from functools import cached_property
from whoosh.filedb.filestore import RamStorage
from whoosh.query import FuzzyTerm
from whoosh.fields import SchemaClass, TEXT, NUMERIC

this_dir = os.path.dirname(__file__)

book_path = os.path.join(this_dir, "../book/OEBPS")
spices_path = os.path.join(this_dir, "./spices_raw.json")


class DB:
    class WhooshSchema(SchemaClass):
        title = TEXT(stored=True)
        ident = NUMERIC(stored=True)

    def __init__(self):

        self.ingredients = sorted(self._load_ingredients(), key=lambda x: x.title)
        self.id_to_ingredient = {}

        for i, g in enumerate(self.ingredients):
            g.id = i + 1

        for g in self.ingredients:
            self.id_to_ingredient[g.id] = g

        self.storage = RamStorage()
        self.idx = self.storage.create_index(DB.WhooshSchema)
        w = self.idx.writer()
        for g in self.ingredients:
            w.add_document(title=g.title_norm, ident=g.id)
        w.commit()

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

    @cached_property
    def spices(self):
        ret = set()
        with open(spices_path, "r") as f:
            raw = json.load(f)
            for category in raw:
                concatd = category["title"]
                for item in concatd.split(" "):
                    for x in concatd.split("-"):
                        x = x.strip()
                        x = x.lower()
                        ret.add(x)
        return ret

    def _load_ingredients(self):
        ingredients = []
        for root, dirs, files in os.walk(book_path):
            for name in files:
                if not name.endswith("xhtml"):
                    continue
                with open(os.path.join(root, name), "r") as f:
                    for recipe in Selector(f.read()).css(".recipe"):
                        ingredients.append(Ingredient(recipe))
        return ingredients

    @cached_property
    def _unique_assocs(self):
        ret = set()
        for ing in self.ingredients:
            for s in ing.assocs_strings:

                # TODO dirty data gets in system here
                # TODO fix html scraping and remove this hack
                # print(s, ing.title_norm)
                if len(s) == 1:
                    continue
                ret.add(s)
        return ret

    # returns a diagnostic
    def _match_assocs(self):
        diagnostic = {}
        assoc_str_to_id = {}

        starting_set = set(filtered_assocs(self._unique_assocs))

        # first try matching single word/token assocs
        single_words = set()
        for s in starting_set:
            if s.find(" ") != -1:
                continue
            single_words.add(s)

        unmatched_singles = set()
        for s in single_words:
            s = s.lower()
            result = self.search(s, 1)
            if result == None:
                unmatched_singles.add(s)
                continue
            assoc_str_to_id[s] = result.id

        diagnostic["unmatched_singles"] = unmatched_singles

        # finally, apply ids to relevant ingredients
        for g in self.ingredients:
            by_id = []
            for assoc_s, assoc_id in assoc_str_to_id.items():
                if assoc_s in set(g.assocs_strings):
                    by_id.append(assoc_id)
            g.assocs_by_id = by_id

        return diagnostic

    def _debug_ingreds_sorted_by_assoc_completeness(self):
        ret = []
        for g in self.ingredients:
            if len(g.assocs_strings) == 0:
                continue
            pct = len(g.assocs_by_id) * 100 / len(filtered_assocs(g.assocs_strings))
            x = (g, pct)
            ret.append(x)
        return sorted(ret, key=lambda x: x[1], reverse=True)


def filtered_assocs(assocs):
    ret = []
    for a in assocs:
        if a.startswith("“"):
            continue
        ret.append(a)
    return ret


def remove_imgtag(s):
    pat = "<img[^>]+>"
    s = re.sub(pat, "", s)
    return s


class Ingredient:
    def __init__(self, sel):
        self.sel = sel
        self.assocs_by_id = []

    @cached_property
    def title(self):
        return self.sel.css(".recipe-title span.b1::text").get()

    @cached_property
    def raw_html(self):
        s = self.sel.extract()
        s = remove_imgtag(s)
        if s.find("<img") != -1:
            print(s)
        return s

    @cached_property
    def title_norm(self):
        m = re.match("([^\(]+) \(", self.title)
        if m is not None:
            return m.group(1).lower()
        return self.title.lower()

    @cached_property
    def raw_assocs(self):
        return self.sel.css(".ingredient *::text").getall()

    @cached_property
    def assocs_strings(self):
        return list(filter(isnt_affinity, self.raw_assocs))

    @cached_property
    def affinities_strings(self):
        return list(filter(is_affinity, self.raw_assocs))

    @cached_property
    def timing(self):
        # TODO find in tips and use regexp/NLP method to identify phrases
        return None


def isnt_affinity(s):
    return not is_affinity(s)


def is_affinity(s):
    return s.find(" + ") != -1


def export_protodata(dest):
    db = DB()
    db._match_assocs()

    l = TransferContainer()
    for i, g in enumerate(db.ingredients):
        ing = l.ingredients.add()
        ing.id = g.id
        ing.title_original = g.title
        ing.title_normalized = g.title_norm
        ing.raw_html = g.raw_html
        ing.affinities.extend(g.affinities_strings)
        ing.assocs_raw.extend(g.assocs_strings)
        ing.assocs_ids.extend(g.assocs_by_id)

    serialized = l.SerializeToString()
    encoded = base64.b64encode(serialized).decode()
    wrapped = {"b64": encoded}
    stringd = json.dumps(wrapped)

    with open(dest, "w") as f:
        f.write(stringd)


if __name__ == "__main__":
    output = sys.argv[-1]
    if not output.endswith(".json"):
        print("output must end with suffix: json")
        sys.exit(1)
    export_protodata(output)

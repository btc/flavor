import base64
from pathlib import Path
from typing import Generator, List
import json
import os
import re
import sys
from itertools import chain, tee
from functools import cached_property

from . import search
from . import ingredient_pb2

from parsel import Selector, SelectorList

THIS_DIR = Path(__file__).parent
BOOK_PATH = THIS_DIR / "../book/OEBPS"
SPICES_PATH = THIS_DIR / "./spices_raw.json"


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

    def process_assoc(self, g, html):
        pass

    def enrich_proto(self, g, proto):
        proto.assocs_ids.extend(g.assocs_by_id)


class SpiceProcessor:
    def run(self, gs):
        pass

    def enrich_proto(self, g, proto):
        proto.is_spice = False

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


class BookProcessor:
    def __init__(self):
        self.delegates = [
            AssocProcessor(),
            SpiceProcessor(),
        ]

    def run(self, dest):
        files = read_flavorbible_files(BOOK_PATH)
        recipe_selectors = files_to_recipe_selectors(files)
        ingredients = sorted(map(Ingredient, recipe_selectors), key=lambda x: x.title)
        for gid, g in enumerate(ingredients):
            g.id = gid

        for d in self.delegates:
            d.run(ingredients)

        container = ingredient_pb2.TransferContainer()
        for g in ingredients:
            proto = container.ingredients.add()
            proto.id = g.id
            proto.title_original = g.title
            proto.title_normalized = g.title_norm
            proto.raw_html = g.raw_html

            for d in self.delegates:
                d.enrich_proto(g, proto)

        serialized = container.SerializeToString()
        encoded = base64.b64encode(serialized).decode()
        wrapped = {"b64": encoded}
        stringd = json.dumps(wrapped)

        with open(dest, "w") as f:
            f.write(stringd)
            print("\n")
            print("JSON size:", len(stringd) / 10 ** 6, "MB")
            print("\n")


def remove_imgtag(s):
    pat = "<img[^>]+>"
    s = re.sub(pat, "", s)
    return s


class Ingredient:
    def __init__(self, sel):
        self.sel = sel
        self.id = None
        self.assocs_by_id = []

    @cached_property
    def title(self):
        return self.sel.css(".recipe-title span.b1::text").get()

    @cached_property
    def raw_html(self):
        s = self.sel.extract()
        s = remove_imgtag(s)
        return s

    @cached_property
    def title_norm(self):
        m = re.match("([^\(]+) \(", self.title)
        if m is not None:
            return m.group(1).lower()
        return self.title.lower()

    @cached_property
    def assoc_htmls(self):
        return recipe_sel_to_assoc_htmlstrs(self.sel)


# extract timing info from relevant spice assocs
def isnt_affinity(s):
    return not is_affinity(s)


def is_affinity(s):
    return s.find(" + ") != -1


def read_flavorbible_files(book_path: str) -> Generator[str, None, None]:
    for root, dirs, files in os.walk(book_path):
        for name in files:
            if not name.endswith("xhtml"):
                continue
            with open(os.path.join(root, name), "r") as f:
                s = f.read()
                yield s


def files_to_recipe_selectors(files: List[str]) -> List[Selector]:
    return chain.from_iterable(map(file_htmlstr_to_recipe_sels, files))


def file_htmlstr_to_recipe_sels(htmlstr: str) -> SelectorList:
    return Selector(htmlstr).css(".recipe")


def recipe_sel_to_assoc_htmlstrs(sel):
    return sel.css(".ingredient").extract()


def assoc_htmlstr_to_assoc_text(html):
    patterns_to_remove: List[str] = ["<em>", "</em>"]
    for p in patterns_to_remove:
        html = html.replace(p, "")
    sel = Selector(html)
    return sel.css(".ingredient *::text").get()


if __name__ == "__main__":
    output = sys.argv[-1]
    if not output.endswith(".json"):
        print("output must end with suffix: json")
        sys.exit(1)

    p = BookProcessor()
    p.run(output)

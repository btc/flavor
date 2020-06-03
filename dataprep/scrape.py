import base64
from pathlib import Path
from typing import Generator, List
import json
import os
import re
import sys
from itertools import chain, tee
from functools import cached_property

from . import debug
from . import assocs
from . import cliques
from . import spices
from . import ingredient
from . import ingredient_pb2
from . import titles

from parsel import Selector, SelectorList
import flamegraph
import pickledb


class PickleCache:
    def __init__(self):
        f = Path(__file__).parent.parent / "build" / "cache.pickledb"
        self.db = pickledb.load(f, False)
        got = self.db.get("mem")
        if not got:
            self.mem = {}
        else:
            self.mem = got

    def close(self):
        self.db.set("mem", self.mem)
        self.db.dump()

    def assoc_txts(self, g, lamb):
        key = "assoc_txt/{}".format(g.id)
        val = self.mem.get(key, None)
        if val is None:
            val = lamb()
            self.mem[key] = val
        return val


class BookProcessor:
    def __init__(self):
        debugger = debug.Writer(Path(__file__).parent)
        self.delegates = [
            titles.TitleProcessor(),
            assocs.AssocProcessor(debugger),
            spices.SpiceProcessor(),
            cliques.Processor(debugger),  # depends on assocs
            debugger,
        ]

    def run(self, book_path, json_out):

        cache = PickleCache()

        files = read_flavorbible_files(book_path)

        recipe_selectors = sorted(
            files_to_recipe_selectors(files),
            key=lambda r: ingredient.ingredient_title(r),
        )

        ingredients = [
            ingredient.Wrapper(gid, sel, cache)
            for gid, sel in enumerate(recipe_selectors)
        ]

        for d in self.delegates:
            d.run(ingredients)

        container = ingredient_pb2.TransferContainer()
        for wrapper in ingredients:
            container.ingredients.append(wrapper.proto)

        for d in self.delegates:
            d.enrich_container(container)

        serialized = container.SerializeToString()
        encoded = base64.b64encode(serialized).decode()
        wrapped = {"b64": encoded}
        stringd = json.dumps(wrapped)

        with open(json_out, "w") as f:
            f.write(stringd)
            print("\n")
            print("JSON size:", len(stringd) / 10 ** 6, "MB")
            print("\n")

        cache.close()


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


def profile():
    f = Path("build") / "perf.log"
    fd = f.open(mode="w")
    interval = 0.001
    flamegraph.start_profile_thread(fd=fd, interval=interval)


if __name__ == "__main__":
    profile()

    book = sys.argv[-2]
    output = sys.argv[-1]
    if not output.endswith(".json"):
        print("output must end with suffix: json")
        sys.exit(1)

    p = BookProcessor()
    p.run(book, output)

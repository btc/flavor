import base64
from pathlib import Path
from typing import Generator, List
import json
import os
import re
import sys
from itertools import chain, tee
from functools import cached_property

from . import ingredient_pb2

from parsel import Selector, SelectorList


class Wrapper:
    def __init__(self, gid, sel, cache):
        self.__dict__["cache"] = cache
        self.__dict__["sel"] = sel
        self.__dict__["proto"] = ingredient_pb2.Ingredient()
        self.proto.id = gid
        self.proto.title_original = ingredient_title(sel)
        self.proto.raw_html = raw_html(sel)

    def __getattr__(self, attr):
        return getattr(self.proto, attr)

    def __setattr__(self, attr, value):
        return setattr(self.proto, attr, value)

    def headnotes(self):
        return self.sel.xpath(
            "div[@class='headnote' or @class='headnoteh']/p"
        ).extract()

    def assoc_txts(self):
        lamb = lambda: list(map(assoc_htmlstr_to_assoc_text, assoc_htmls(self.sel)))
        return self.cache.assoc_txts(self, lamb)


def raw_html(sel):
    s = sel.extract()
    s = remove_imgtag(s)
    return s


def remove_imgtag(s):
    pat = "<img[^>]+>"
    s = re.sub(pat, "", s)
    return s


def ingredient_title(sel):
    return sel.css(".recipe-title span.b1::text").get()


def assoc_htmls(sel):
    return recipe_sel_to_assoc_htmlstrs(sel)


def recipe_sel_to_assoc_htmlstrs(sel):
    return sel.css(".ingredient").extract()


patterns_to_remove: List[str] = ["<em>", "</em>", "<strong>", "</strong>"]
chars_to_strip: str = " *"


def assoc_htmlstr_to_assoc_text(html):
    for p in patterns_to_remove:
        html = html.replace(p, "")
    sel = Selector(html)
    ret = sel.css(".ingredient *::text").get()
    return ret.strip(chars_to_strip)

